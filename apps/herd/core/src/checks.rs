//! 手動驗收：哪些手動任務要使用者自己試，與今天在這裡通過了哪些。
//! 任務清單的文字由前端拆，和詳情頁同一份規則；這裡只決定要讀哪些、寫哪一行。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use speclink_core::tasks::{self, Task};
use speclink_desktop_core::query;

use crate::detail::if_there;
use crate::launch::Labels;
use crate::saved::Saved;
use crate::work::StepWork;
use crate::{link, Herd};

/// agent 在處理哪一項手動任務的標籤，寫法見 [`rows::Work::check`]。
pub(crate) const CHECK: &str = "speclink.check";
/// 代測的標籤值開頭。
pub(crate) const TEST: &str = "test:";

/// 手動驗收那一頁的內容。
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ManualChecks {
    pub changes: Vec<TaskText>,
    /// 任務清單讀不到的變更。
    pub failed: Vec<Failed>,
    /// 今天在這裡通過的。
    pub passed: Vec<Passed>,
}

/// 一個變更的任務清單。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskText {
    pub name: String,
    /// 原文。
    pub tasks: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Failed {
    pub name: String,
    pub reason: String,
}

/// 通過的一項手動任務。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passed {
    pub change: String,
    /// 任務的 ID。
    pub task: String,
    /// 什麼時候通過的，毫秒。
    pub at: i64,
}

/// `checks.json` 的內容：任務清單沒有記錄什麼時候勾的，所以由 app 記住。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Record {
    passed: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    project: PathBuf,
    #[serde(flatten)]
    passed: Passed,
}

/// 通過的紀錄。記不下時任務仍然算通過，只是不出現在「今天通過的」。
pub(crate) struct PassedFile(Mutex<Saved<Record>>);

impl PassedFile {
    pub(crate) fn open(file: PathBuf) -> Self {
        let (saved, kept) = Saved::open(file, "讀不出 checks.json");
        if let Some(kept) = kept {
            eprintln!("speclink-herd: 讀不出今天通過了哪些，從空的開始；原本的內容在 {}", kept.display());
        }
        PassedFile(Mutex::new(saved))
    }

    /// 這個專案今天通過的。
    fn today(&self, project: &Path) -> Vec<Passed> {
        let mut saved = self.0.lock().unwrap();
        // 開發版與安裝版共用它，另一邊可能剛記過。讀不出來時用記得的。
        let _ = saved.reload();
        let entries = saved.content().passed.iter().filter(|entry| entry.project == project && is_today(entry.passed.at));
        entries.map(|entry| entry.passed.clone()).collect()
    }

    /// 記下剛通過的，或拿掉取消的。以前的順便丟掉。
    fn set(&self, project: &Path, change: &str, task: &str, passed: bool) -> Result<(), String> {
        self.0.lock().unwrap().change(|record| {
            let same = |entry: &Entry| entry.project == project && entry.passed.change == change && entry.passed.task == task;
            record.passed.retain(|entry| is_today(entry.passed.at) && !same(entry));
            if passed {
                let passed = Passed { change: change.to_string(), task: task.to_string(), at: Local::now().timestamp_millis() };
                record.passed.push(Entry { project: project.to_path_buf(), passed });
            }
            Ok(())
        })
    }
}

/// 以電腦的時區為準。
fn is_today(at: i64) -> bool {
    Local.timestamp_millis_opt(at).single().is_some_and(|at| at.date_naive() == Local::now().date_naive())
}

/// 任務清單裡的這一項手動任務。`task` 是它的 ID；沒有 ID 的任務用它是第幾項，從 1 開始。
fn manual_task(text: &str, task: &str) -> Option<Task> {
    let is_it = |item: &Task| match &item.stable_id {
        Some(id) => id == task,
        None => item.id.to_string() == task,
    };
    tasks::parse(text).into_iter().find(|item| item.manual && is_it(item))
}

impl Herd {
    /// 進行中、有手動任務要試或今天通過過的變更，附任務清單的原文。有一份讀不到時，其他的照常回傳。
    pub fn read_manual_checks(&self, project: &Path) -> Result<ManualChecks, String> {
        self.local_specs(project)?;
        let today = self.0.passed.today(project);
        let mut checks = ManualChecks::default();
        for change in query::list_changes_at(project)["changes"].as_array().into_iter().flatten() {
            let name = change["name"].as_str().unwrap_or_default();
            let count = |key: &str| change[key].as_u64().unwrap_or_default();
            let left = count("totalTasks").saturating_sub(count("completedTasks"));
            // 讀不到任務清單時，看板的數量全是 0：要讀一次才知道是沒有任務，還是讀不到。
            let to_read = left > count("codeRemaining") || count("totalTasks") == 0 || today.iter().any(|one| one.change == name);
            if !to_read {
                continue;
            }
            match if_there(query::document_location_at(project, name, "tasks.md"), fs::read_to_string) {
                Ok(Some(tasks)) if tasks::parse(&tasks).iter().any(|task| task.manual) => {
                    checks.changes.push(TaskText { name: name.to_string(), tasks });
                }
                Ok(_) => {}
                Err(reason) => checks.failed.push(Failed { name: name.to_string(), reason }),
            }
        }
        // 可能在別的地方取消了，或變更已經封存。
        let is_done = |one: &Passed| {
            let text = checks.changes.iter().find(|change| change.name == one.change);
            text.and_then(|change| manual_task(&change.tasks, &one.task)).is_some_and(|task| task.done)
        };
        let still_done = today.into_iter().filter(is_done).collect();
        checks.passed = still_done;
        Ok(checks)
    }

    /// 把一項手動任務勾成通過，或取消。`task` 是任務的 ID；沒有 ID 的任務用它是第幾項，從 1 開始。
    pub fn pass_check(&self, project: &Path, change: &str, task: &str, passed: bool) -> Result<(), String> {
        let find = |task: &str| {
            let text = self.change_document(project, change, "tasks.md")?;
            Ok::<_, String>(text.and_then(|text| manual_task(&text, task)))
        };
        let found = find(task)?.ok_or("error.checkGone")?;
        // 寫入時只認得 `tsk_` 開頭的 ID，其他的會被當成第幾項。
        let address = if task.starts_with("tsk_") { task.to_string() } else { found.id.to_string() };
        self.set_task_done(project, change, &address, passed)?;
        let item = found.stable_id.clone().unwrap_or_else(|| format!("{change}#{task}"));
        // 沒有 ID 的任務在勾選時才有 ID，之後要靠它找回來。
        let id = match found.stable_id {
            Some(id) => id,
            None => self.id_of(project, change, found.id).unwrap_or_else(|| task.to_string()),
        };
        if let Err(reason) = self.0.passed.set(project, change, &id, passed) {
            eprintln!("speclink-herd: {change} 的手動任務沒有記進今天通過的：{reason}");
        }
        self.forget_check(project, &item, None);
        Ok(())
    }

    /// 這份工作的那一項手動任務只由 `address` 處理，其他的不再寫在那一項上。
    pub(crate) fn forget_others(&self, project: &Path, work: &StepWork, address: &str) {
        if let Some((_, item)) = work.check.as_deref().and_then(|check| check.split_once(':')) {
            self.forget_check(project, item, Some(address));
        }
    }

    /// 這一項有了結果，或換了 agent：清掉專案裡以前處理它的標籤，除了 `except`。
    fn forget_check(&self, project: &Path, item: &str, except: Option<&str>) {
        for terminal in self.terminals_of(project) {
            let check = terminal.labels.get(CHECK).map(String::as_str).unwrap_or_default();
            let is_on_it = check.split_once(':').is_some_and(|(_, on)| on == item);
            if !is_on_it || Some(&*terminal.address) == except {
                continue;
            }
            // 代測的留下 `test:`：它的資料夾可能在變更的 worktree 裡，拿掉就會算成在做那個變更。
            let left = if check.starts_with(TEST) { TEST } else { "" };
            let labels = Labels::from([(CHECK.to_string(), left.to_string())]);
            if let Err(reason) = link::label(&self.0.target, &terminal.address, &labels) {
                eprintln!("speclink-herd: {} 的標籤沒有清掉：{reason}", terminal.address);
            }
        }
    }

    /// 任務清單第 `ordinal` 項現在的 ID。
    fn id_of(&self, project: &Path, change: &str, ordinal: usize) -> Option<String> {
        let text = self.change_document(project, change, "tasks.md").ok()??;
        tasks::parse(&text).into_iter().find(|task| task.id == ordinal)?.stable_id
    }
}

#[cfg(all(test, unix))]
mod tests;
