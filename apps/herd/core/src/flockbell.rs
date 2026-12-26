//! 標記了變更的 agent 做到哪裡、下一步是什麼，寫進 flockbell 讀的共用文件。同一次讀取也看出哪些討論還有刀沒轉出。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{json, Value};
use speclink_desktop_core::query;
use speclink_desktop_core::watch::WatchSlot;

use crate::board::SETTLE;
use crate::hc::CallError;
use crate::link::ConnectionState;
use crate::rows::{Agent, Row};
use crate::{link, Data, Herd};

/// 名稱的後半和 agent 身上 `flockbell.source` 的標籤相同。
const DOCUMENT: &str = "flockbell-speclink-herd";
const COLOR: &str = "#4ab9b2";
/// 寫進去之後多久失效。app 當掉時，舊的進度與按鈕要在一分鐘內消失，而 flockbell 每 7 秒才看一次有沒有過期。
const LASTS: Duration = Duration::from_secs(50);
/// 讀寫一次最多等多久。app 結束前也要等它。
const WAIT: Duration = Duration::from_secs(2);

/// 卡片上的那一顆下一步，與算出它時變更的樣子。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct OfferedStep {
    pub address: String,
    pub change: String,
    pub stage: String,
    pub completed: u64,
    pub total: u64,
    /// 按鈕上的字。
    pub label: String,
    /// 按下之後送給 agent 的。
    pub text: String,
}

/// 共用文件現在的樣子。
#[derive(Default)]
pub(crate) struct Document {
    /// 最後一次寫進去的每一筆，不含失效的時間；沒有寫過、清掉了或沒寫成功時是空的。
    items: Vec<Value>,
    /// 寫進去的那一份什麼時候失效；沒有寫過或清掉了時是 `None`。
    until: Option<Instant>,
    /// app 要結束了，不再寫。
    closed: bool,
}

impl Document {
    /// flockbell 現在還看得到寫過的內容。
    fn is_shown(&self) -> bool {
        self.until.is_some_and(|until| Instant::now() < until)
    }
}

/// 在做標籤上的變更的 agent；算在討論上的不是。
#[derive(Debug, Clone, PartialEq)]
struct Marked {
    project: PathBuf,
    address: String,
    change: String,
}

/// 每個專案的 agent。一般終端機與代測中的不算在做標籤上的東西。
fn agents(data: &Data) -> impl Iterator<Item = (&PathBuf, &Row)> {
    let projects = data.shown.iter().flat_map(|state| &state.projects);
    let rows = projects.flat_map(|project| project.rows.iter().map(|row| (&project.path, row)));
    rows.filter(|(_, row)| row.agent != Agent::Terminal && !row.work.is_test())
}

fn marked(data: &Data) -> Vec<Marked> {
    let marked = |(project, row): (&PathBuf, &Row)| {
        Some(Marked { project: project.clone(), address: row.address.clone(), change: row.work.change.clone()? })
    };
    agents(data).filter_map(marked).collect()
}

/// 要監看的專案：有 agent 標記了變更或討論。左欄也要跟著寫出討論的回合數，雖然它不寫給 flockbell。
/// 斷線時看不到 agent，繼續看原本的 `last`：接回來的第一份內容就要用到它們現在的樣子。
fn followed(data: &Data, last: &BTreeSet<PathBuf>) -> BTreeSet<PathBuf> {
    if data.shown.as_ref().is_some_and(|state| state.connection.state != ConnectionState::Connected) {
        return last.iter().filter(|project| data.listed.contains(project)).cloned().collect();
    }
    let on_something = |(_, row): &(&PathBuf, &Row)| row.work.change.is_some() || row.work.discussion.is_some();
    agents(data).filter(on_something).map(|(project, _)| project.clone()).collect()
}

/// 變更的清單裡，還有刀沒轉出的討論。
fn with_cuts_left(listed: &Value) -> BTreeSet<String> {
    let cuts = listed["unpromotedCuts"].as_array().into_iter().flatten();
    cuts.filter_map(|cut| cut["discussion"].as_str().map(str::to_string)).collect()
}

/// 一個 agent 的那一筆。`change` 是看板資料裡的變更，已經封存或刪除時是 `None`。
fn item(Marked { address, change: name, .. }: &Marked, change: Option<&Value>, steps: &[OfferedStep]) -> Value {
    let mut item = json!({ "id": address, "terminal": address, "title": name });
    let Some(change) = change else { return item };
    let count = |key: &str| change[key].as_u64().unwrap_or_default();
    let (completed, total) = (count("completedTasks"), count("totalTasks"));
    if total > 0 {
        item["progress"] = json!(completed * 100 / total);
    }
    // 算出那一步之後又做完了任務，或換了階段：它可能已經不對，等前端給新的。
    let fits = |step: &&OfferedStep| {
        let same = (step.completed, step.total) == (completed, total) && change["stage"] == *step.stage;
        same && step.address == *address && step.change == *name
    };
    if let Some(OfferedStep { label, text, .. }) = steps.iter().find(fits) {
        item["actions"] = json!([{ "label": label, "send": text }]);
    }
    item
}

impl Herd {
    /// 開始把進度寫給 flockbell，並記下還有刀沒轉出的討論。有 agent 標記變更或討論的專案會一直監看，檔案改變時呼叫 `on_change`。
    pub fn share_progress(&self, on_change: impl Fn(&Path) + Clone + Send + 'static) {
        let herd = self.clone();
        thread::spawn(move || herd.keep_sharing(on_change));
    }

    /// 這個專案每張卡片上的下一步，取代上一次給的。
    pub fn offer_steps(&self, project: &Path, steps: Vec<OfferedStep>) {
        self.data().steps.insert(project.to_path_buf(), steps);
        self.recount();
    }

    /// app 要結束了：清掉寫過的內容，之後不再寫。
    pub fn stop_sharing(&self) {
        let mut document = self.0.document.lock().unwrap();
        document.closed = true;
        if document.is_shown() {
            let _ = self.write(&Value::Null);
        }
    }

    /// 進度或下一步可能不同了。
    fn recount(&self) {
        self.data().recount = true;
        self.0.known.notify_all();
    }

    fn keep_sharing(&self, on_change: impl Fn(&Path) + Clone + Send + 'static) {
        let every = self.0.target.timing.progress;
        let mut watched: BTreeMap<PathBuf, WatchSlot> = BTreeMap::new();
        let mut last = (Vec::new(), BTreeSet::new());
        let mut shared = Instant::now();
        let mut wait = every;
        loop {
            let nothing_new = |data: &mut Data| !data.recount && (marked(data), followed(data, &last.1)) == last;
            let left = wait.saturating_sub(shared.elapsed());
            let (mut data, _) = self.0.known.wait_timeout_while(self.data(), left, nothing_new).unwrap();
            data.recount = false;
            let (mut sharing, projects, steps) = (marked(&data), followed(&data, &last.1), data.steps.clone());
            drop(data);

            watched.retain(|project, _| projects.contains(project));
            let mut lists = BTreeMap::new();
            for project in &projects {
                let (herd, tell, changed) = (self.clone(), on_change.clone(), project.clone());
                let on_file = move || {
                    herd.recount();
                    tell(&changed);
                };
                let slot = watched.entry(project.clone()).or_insert_with(WatchSlot::new);
                // 掛不上時只是少了即時的更新，下一次還會再試。多了或少了 worktree 時也在這裡重掛。
                if slot.rearm(0, project, SETTLE, on_file) == Ok(true) {
                    on_change(project); // 掛好之前的改變沒有人看到
                }
                lists.insert(project.clone(), query::list_changes_at(project));
            }
            // 剛讀到還有刀沒轉出時，有的就改算在討論上，不再有變更可以寫。
            let read = lists.iter().map(|(project, listed)| (project.clone(), with_cuts_left(listed)));
            let still = self.remember_cuts_left(read);
            // 只比編號：讀的時候換了變更的，下一輪就會換成新的，這一輪不拿掉。
            sharing.retain(|agent| still.iter().any(|now| now.address == agent.address));
            let find = |agent: &Marked| {
                let changes = lists.get(&agent.project)?["changes"].as_array()?;
                changes.iter().find(|change| change["name"] == *agent.change)
            };
            let steps_of = |agent: &Marked| steps.get(&agent.project).map(Vec::as_slice).unwrap_or_default();
            let items = sharing.iter().map(|agent| item(agent, find(agent), steps_of(agent))).collect();
            if let Some(again) = self.share(items, shared.elapsed() >= wait) {
                (shared, wait) = (Instant::now(), again);
            }
            last = (sharing, projects);
        }
    }

    /// 記下這一輪讀到的，還有刀沒轉出的討論；不同了就重算每個 agent 在做哪一個。回傳這時算在做變更的。
    /// 這一輪沒有讀的專案留著上一次的：agent 離開專案一下子又回來時，馬上就要用到。
    fn remember_cuts_left(&self, read: impl Iterator<Item = (PathBuf, BTreeSet<String>)>) -> Vec<Marked> {
        let mut data = self.data();
        let mut known = data.with_cuts_left.clone();
        known.extend(read);
        known.retain(|project, _| data.listed.contains(project));
        if data.with_cuts_left != known {
            data.with_cuts_left = known;
            self.show_again(&mut data);
        }
        marked(&data)
    }

    /// 內容不同了，或該續的時候才寫。回傳多久之後要再寫一次；還沒輪到時是 `None`。
    fn share(&self, items: Vec<Value>, due: bool) -> Option<Duration> {
        let every = self.0.target.timing.progress;
        // 鎖著寫：app 結束時清掉之後，這裡不會再寫回去。
        let mut document = self.0.document.lock().unwrap();
        if document.closed || (document.items == items && !due) {
            return due.then_some(every);
        }
        if !document.is_shown() && items.is_empty() {
            return Some(every);
        }
        let until = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default() + LASTS;
        let dated = items.iter().cloned().map(|mut item| {
            item["until_ms"] = json!(until.as_millis() as u64);
            item
        });
        let value = match dated.collect::<Vec<_>>() {
            dated if dated.is_empty() => Value::Null,
            dated => json!({ "name": "Speclink Herd", "color": COLOR, "items": dated }),
        };
        // 舊版的 hc 沒有共用文件，斷線時也寫不進去：下一次再試，不影響其他功能。
        if self.write(&value).is_err() {
            document.items = Vec::new();
            // 舊的那一份還在時早一點再試，不讓它先失效。
            return Some(if document.is_shown() { every / 6 } else { every });
        }
        document.until = (!items.is_empty()).then(|| Instant::now() + LASTS);
        document.items = items;
        Some(every)
    }

    /// 換掉整份文件。讀完之後被別的程式搶先寫了，就重讀一次再寫。
    fn write(&self, value: &Value) -> Result<(), CallError> {
        let call = |method: &str, params: Value| link::call(&self.0.target, WAIT, method, params);
        let write = || {
            let version = call("doc.get", json!({ "name": DOCUMENT }))?["version"].take();
            call("doc.set", json!({ "name": DOCUMENT, "version": version, "value": value })).map(|_| ())
        };
        match write() {
            Err(CallError::Rejected { kind, .. }) if kind == "conflict" => write(),
            done => done,
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
