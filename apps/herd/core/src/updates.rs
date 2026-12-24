//! herdr-core 的新版：讀官方的版本檔、判斷使用者能不能更新，以及按下之後的更新。

use std::io::Read;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use semver::Version;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::hc::GENERATION;
use crate::link::{self, Connection, ConnectionState, CoreStatus, Target};
use crate::settings::{CoreUpdate, SettingsFile};

/// 官方的版本檔。
pub const LATEST: &str = "https://releases.herdr.dev/core/latest.json";
/// 版本檔的大小上限。
const MAX_SIZE: u64 = 256 << 10;
/// 同一個網站內最多轉幾次。
const MAX_REDIRECTS: usize = 3;
/// 隔多久檢查一次，毫秒。
const EVERY: u64 = 24 * 60 * 60 * 1000;

/// 各段等待的長度。測試會縮短，app 一律用預設值。
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// 讀版本檔最多等多久。
    pub fetch: Duration,
    /// 每隔多久看一次是不是該檢查了。
    pub tick: Duration,
    /// 更新最多等多久。
    pub update: Duration,
    /// `hc update` 結束之後，等多久讓核心與左欄接回來。
    pub settle: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            fetch: Duration::from_secs(10),
            tick: Duration::from_secs(60 * 60),
            update: Duration::from_secs(10 * 60),
            settle: Duration::from_secs(10),
        }
    }
}

/// 版本檔裡用得到的欄位。下載的網址不取：下載與驗證由 `hc update` 負責。
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Latest {
    version: String,
    generation: u32,
    #[serde(default)]
    notes: Option<String>,
}

/// 畫面要顯示哪一種情況。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    NotConnected,
    NotChecked,
    UpToDate,
    /// 新版換了溝通方式，要先更新 Speclink Herd。
    NeedsNewerHerd,
    /// 由套件管理程式安裝，只能用原本的方式更新。
    Managed,
    Available,
    Updating,
    /// 等太久，不再擋住畫面；更新的程序還在執行。
    Overdue,
}

/// 前端看到的內容。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub kind: Kind,
    /// 執行中的版本。
    pub current: Option<String>,
    pub latest: Option<String>,
    /// 官方的更新說明，Markdown。內容不可信。
    pub notes: Option<String>,
    pub installed_by: Option<String>,
    /// 用套件管理程式更新的指令。
    pub command: Option<&'static str>,
    /// 上次成功檢查的時間，1970 年起的毫秒數；0 是還沒有。
    pub checked_at: u64,
    /// 最近一次檢查失敗的原因；成功之後是 null。
    pub last_error: Option<String>,
    /// 使用者略過了目前的最新版。
    pub skipped: bool,
}

/// 檢查與更新的整體狀態。複製的是同一份的把手。
#[derive(Clone)]
pub struct Updates(Arc<Inner>);

struct Inner {
    target: Target,
    settings: SettingsFile,
    /// 版本檔的網址。
    url: String,
    timing: Timing,
    data: Mutex<Data>,
    /// 給前端看的內容變了。
    changed: Condvar,
    on_change: Box<dyn Fn(&State) + Send + Sync>,
}

#[derive(Default)]
struct Data {
    connection: Option<Connection>,
    /// 連線每次變化加一，用來發現問版本的期間又變了。
    changes: u64,
    running: Option<CoreStatus>,
    progress: Progress,
    last_error: Option<String>,
    /// 最後一次送給前端的內容。
    shown: Option<State>,
}

#[derive(Default, PartialEq)]
enum Progress {
    #[default]
    Idle,
    Updating,
    /// 見 `Kind::Overdue`。
    Overdue,
}

impl Updates {
    /// 開始定時檢查；連上之後才會查第一次。內容有變化時呼叫 `on_change`，它不能再呼叫 `Updates` 的方法。
    pub fn open(
        target: Target,
        settings: SettingsFile,
        url: &str,
        timing: Timing,
        on_change: impl Fn(&State) + Send + Sync + 'static,
    ) -> Self {
        let updates = Updates(Arc::new(Inner {
            target,
            settings,
            url: url.to_string(),
            timing,
            data: Mutex::default(),
            changed: Condvar::new(),
            on_change: Box::new(on_change),
        }));
        let checker = updates.clone();
        thread::spawn(move || checker.keep_checking());
        updates
    }

    /// 每隔一段時間看一次是不是滿一天了，而不是睡滿一天：電腦睡眠的時間不算在等待裡。
    fn keep_checking(&self) {
        loop {
            drop(self.0.changed.wait_while(self.data(), |data| data.running.is_none()).unwrap());
            if is_due(self.0.settings.read().core_update.checked_at, now()) {
                self.check();
            } else {
                self.show(&mut self.data()); // 開發版與安裝版共用設定檔，另一邊可能剛查過
            }
            thread::sleep(self.0.timing.tick);
        }
    }

    /// 和核心的連線現在是這樣。馬上返回，問版本在背景做；問不到時隔一會兒再問。
    pub fn connection(&self, connection: &Connection) {
        let mut data = self.data();
        if data.connection.as_ref() == Some(connection) {
            return;
        }
        data.connection = Some(connection.clone());
        data.changes += 1;
        if connection.state != ConnectionState::Connected {
            data.running = None;
            self.show(&mut data);
            return;
        }
        let changes = data.changes;
        drop(data);
        let updates = self.clone();
        thread::spawn(move || {
            while updates.data().changes == changes && updates.ask_running().is_none() {
                thread::sleep(updates.0.target.timing.retry);
            }
        });
    }

    /// 問執行中的是哪一版並記下來。問不到時，記得的不變。
    fn ask_running(&self) -> Option<CoreStatus> {
        let changes = self.data().changes;
        let running = link::core_status(&self.0.target).ok()?;
        let mut data = self.data();
        // 這段期間連線又變了時，由那一次的來記。
        if data.changes == changes {
            data.running = Some(running.clone());
            self.show(&mut data);
        }
        Some(running)
    }

    pub fn state(&self) -> State {
        self.state_of(&self.data())
    }

    /// 立刻檢查一次。失敗時留著上次的結果，原因寫在回傳的內容裡。
    pub fn check(&self) -> State {
        let found = fetch(&self.0.url, self.0.timing.fetch);
        let mut data = self.data();
        let saved = found.and_then(|latest| {
            self.0.settings.change(|settings| {
                let last = &mut settings.core_update;
                last.checked_at = now();
                last.version = Some(latest.version);
                last.generation = Some(latest.generation);
                last.notes = latest.notes;
            })
        });
        data.last_error = saved.err();
        self.show(&mut data)
    }

    /// 不再提示畫面上的這一版。這時已經查到更新的一版時，使用者還沒看過那一版，不略過。
    pub fn skip(&self, version: &str) -> Result<(), String> {
        self.0.settings.change(|settings| {
            let last = &mut settings.core_update;
            if last.version.as_deref() == Some(version) {
                last.skipped = last.version.clone();
            }
        })?;
        self.show(&mut self.data());
        Ok(())
    }

    /// 更新 herdr-core，等到有結果，回傳換成了哪一版。只有使用者按下「更新」才呼叫。
    pub fn update(&self) -> Result<String, String> {
        let mut data = self.data();
        if data.progress != Progress::Idle {
            return Err("error.updateRunning".to_string());
        }
        let State { kind: Kind::Available, latest: Some(wanted), .. } = self.state_of(&data) else {
            return Err("error.updateUnavailable".to_string());
        };
        let wait = link::start_update(&self.0.target)?;
        data.progress = Progress::Updating;
        self.show(&mut data);
        drop(data);

        let updates = self.clone();
        thread::spawn(move || updates.stop_blocking_when_overdue());
        let done = self.settle(&wanted, wait());
        let mut data = self.data();
        data.progress = Progress::Idle;
        self.show(&mut data);
        drop(data);
        // 上次檢查之後官方又出了一版，裝的是它：記得的最新版也要跟上。
        if done.as_ref().is_ok_and(|version| is_newer(version, &wanted)) {
            let updates = self.clone();
            thread::spawn(move || updates.check());
        }
        done
    }

    /// 更新太久時不再擋住畫面。更新的程序繼續做，`update` 也繼續等它的結果。
    fn stop_blocking_when_overdue(&self) {
        let updating = |data: &mut Data| data.progress == Progress::Updating;
        let (mut data, waited) =
            self.0.changed.wait_timeout_while(self.data(), self.0.timing.update, updating).unwrap();
        if waited.timed_out() {
            data.progress = Progress::Overdue;
            self.show(&mut data);
        }
    }

    /// `hc update` 結束之後，以執行中的版本判斷有沒有換成 `wanted`；換了就等左欄也接回新的核心。
    fn settle(&self, wanted: &str, said: Result<(), String>) -> Result<String, String> {
        let deadline = Instant::now() + self.0.timing.settle;
        loop {
            let running = self.ask_running().map(|running| running.version);
            let updated = running.as_ref().is_some_and(|running| !is_newer(wanted, running));
            let refused = said.is_err() && running.is_some() && !updated;
            let expected = Connection { state: ConnectionState::Connected, version: running.clone() };
            let back = updated && self.data().connection == Some(expected);
            if back || refused || Instant::now() >= deadline {
                return match running {
                    Some(version) if updated => Ok(version),
                    Some(_) => said.and(Err("error.updateNoChange".to_string())),
                    None => said.and(Err("error.updateNotBack".to_string())),
                };
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn state_of(&self, data: &Data) -> State {
        let last = self.0.settings.read().core_update;
        let running = data.running.as_ref();
        let installed_by = running.and_then(|running| running.installed_by.clone());
        State {
            kind: match data.progress {
                Progress::Idle => decide(running, &last),
                Progress::Updating => Kind::Updating,
                Progress::Overdue => Kind::Overdue,
            },
            current: running.map(|running| running.version.clone()),
            command: installed_by.as_deref().and_then(update_command),
            installed_by,
            skipped: is_skipped(&last),
            latest: last.version,
            notes: last.notes,
            checked_at: last.checked_at,
            last_error: data.last_error.clone(),
        }
    }

    /// 和上次不同才送出。鎖著送，前端收到的順序才和變化的順序相同。
    fn show(&self, data: &mut Data) -> State {
        let state = self.state_of(data);
        if data.shown.as_ref() != Some(&state) {
            (self.0.on_change)(&state);
            data.shown = Some(state.clone());
            self.0.changed.notify_all();
        }
        state
    }

    fn data(&self) -> MutexGuard<'_, Data> {
        self.0.data.lock().unwrap()
    }
}

/// 滿 24 小時，或上次的時間在未來（使用者改過時鐘）就該檢查。
fn is_due(checked_at: u64, now: u64) -> bool {
    now.checked_sub(checked_at).is_none_or(|passed| passed >= EVERY)
}

/// 系統時間，1970 年起的毫秒數。
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

/// 讀出官方的版本檔。失敗時是介面字典的鍵。
fn fetch(url: &str, wait: Duration) -> Result<Latest, String> {
    let deadline = Instant::now() + wait;
    // 轉址自己跟，才能先看要轉到哪裡。
    let agent = ureq::AgentBuilder::new().redirects(0).user_agent("speclink-herd").build();
    let mut url = Url::parse(url).map_err(|error| error.to_string())?;
    for _ in 0..=MAX_REDIRECTS {
        let left = deadline.saturating_duration_since(Instant::now());
        let answer = agent.request_url("GET", &url).timeout(left).call().map_err(|error| match error {
            ureq::Error::Status(..) => "error.releaseUnavailable",
            ureq::Error::Transport(_) => "error.releaseUnreachable",
        })?;
        match answer.header("Location") {
            Some(to) if (300..400).contains(&answer.status()) => url = same_site(&url, to).ok_or("error.releaseMoved")?,
            _ => return read(answer),
        }
    }
    Err("error.releaseMoved".to_string())
}

/// 導向的位置；換到別的網站，或從加密換成不加密時是 `None`。
fn same_site(from: &Url, to: &str) -> Option<Url> {
    from.join(to).ok().filter(|to| to.origin() == from.origin())
}

fn read(answer: ureq::Response) -> Result<Latest, String> {
    let mut body = Vec::new();
    // 多讀一個位元組，才分得出剛好到上限與超過。
    answer.into_reader().take(MAX_SIZE + 1).read_to_end(&mut body).map_err(|_| "error.releaseUnreachable")?;
    let latest = serde_json::from_slice::<Latest>(&body).ok();
    latest
        .filter(|latest| body.len() as u64 <= MAX_SIZE && Version::parse(&latest.version).is_ok())
        .ok_or_else(|| "error.releaseUnreadable".to_string())
}

/// 沒有在更新時，由執行中的核心與上次檢查的結果決定。
fn decide(running: Option<&CoreStatus>, last: &CoreUpdate) -> Kind {
    let Some(running) = running else { return Kind::NotConnected };
    let Some(latest) = &last.version else { return Kind::NotChecked };
    if !is_newer(latest, &running.version) {
        Kind::UpToDate
    } else if last.generation.is_some_and(|generation| generation > GENERATION) {
        Kind::NeedsNewerHerd
    } else if running.installed_by.is_some() {
        Kind::Managed
    } else {
        Kind::Available
    }
}

/// `version` 比 `than` 新。有一邊讀不懂時比不出來，當成沒有比較新。
fn is_newer(version: &str, than: &str) -> bool {
    match (Version::parse(version), Version::parse(than)) {
        (Ok(version), Ok(than)) => version.cmp_precedence(&than).is_gt(),
        _ => false,
    }
}

/// 使用者略過了目前的最新版。
fn is_skipped(last: &CoreUpdate) -> bool {
    last.version.is_some() && last.skipped == last.version
}

/// 套件管理程式更新 herdr-core 的指令，和 `hc update` 拒絕時給的說明相同；沒有固定指令時是 null。
fn update_command(installed_by: &str) -> Option<&'static str> {
    match installed_by {
        "homebrew" => Some("brew upgrade herdr-core"),
        "mise" => Some("mise upgrade herdr-core"),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
