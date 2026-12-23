//! 讀寫各 agent 的規則檔：啟動時的檢查、寫入、移除與還原，以及設定頁顯示的狀態。

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use speclink_core::util::write_file;

use super::{compare, put, put_back, read, remove, segment, text, Edition, Line, State};
use crate::agents::{AgentKind, Agents, Installed, Search};
use crate::link::{Connection, ConnectionState};
use crate::projects::real;
use crate::settings::{Choice, SettingsFile};

/// 「Herdr 用法」段落的管理者。複製的是同一份的把手。
#[derive(Clone)]
pub struct Guide(Arc<Inner>);

struct Inner {
    edition: Edition,
    search: Search,
    settings: SettingsFile,
    /// 換新之前的段落，每種 agent 只留最近一份。
    backups: PathBuf,
    /// 一次只做一件事，讀到的狀態才不會是別的動作做到一半的。
    work: Mutex<Work>,
}

#[derive(Default)]
struct Work {
    agents: Option<Agents>,
    /// 啟動時的檢查做過了。
    started: bool,
    /// 每種 agent 上一次動作失敗的原因。
    failures: BTreeMap<AgentKind, String>,
}

impl Work {
    fn note<T>(&mut self, kind: AgentKind, done: Result<T, String>) -> Result<T, String> {
        match &done {
            Ok(_) => self.failures.remove(&kind),
            Err(reason) => self.failures.insert(kind, reason.clone()),
        };
        done
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Status {
    pub version: u32,
    pub content: &'static str,
    /// 已安裝的 agent。
    pub agents: Vec<AgentStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub id: AgentKind,
    pub name: &'static str,
    pub path: PathBuf,
    /// 使用者還沒選過，檔案裡也沒有這一段時是 `None`。
    pub enabled: Option<bool>,
    pub state: State,
    /// 標記壞掉、檔案讀不到，或上一次動作失敗的原因：介面字典的鍵，或系統的原文。
    pub reason: Option<String>,
    /// 讓這個規則檔不生效的另一個檔案。
    pub shadowed_by: Option<PathBuf>,
    /// 可以還原成換新之前的內容。
    pub can_restore: bool,
    /// 使用者選了保留檔案裡的內容，不換成 app 帶的這一版。
    pub kept: bool,
}

/// 寫好的一個檔案。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Written {
    pub id: AgentKind,
    pub path: PathBuf,
    pub can_restore: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Failed {
    pub id: AgentKind,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Applied {
    pub written: Vec<Written>,
    pub failed: Vec<Failed>,
}

impl Guide {
    /// `folder` 是 app 的設定資料夾。
    pub fn open(edition: Edition, search: Search, settings: SettingsFile, folder: &Path) -> Self {
        let backups = folder.join("guide-backup");
        Guide(Arc::new(Inner { edition, search, settings, backups, work: Mutex::default() }))
    }

    /// 啟動時的檢查：第一次連上 herdr-core 時做一次，回傳自動寫好的檔案。
    pub fn start(&self, connection: &Connection) -> Vec<Written> {
        if connection.state != ConnectionState::Connected {
            return Vec::new();
        }
        let mut work = self.work();
        // 設定檔壞掉時不知道使用者關過哪些，這次打開都不自動寫入。
        if std::mem::replace(&mut work.started, true) || self.0.settings.view().backup.is_some() {
            return Vec::new();
        }
        let agents = self.agents(&mut work, false);
        let check = |agent: &Installed| {
            let done = self.check(agent, agents.certain);
            work.note(agent.kind, done).ok().flatten()
        };
        agents.installed.iter().filter_map(check).collect()
    }

    /// 一種 agent 的啟動檢查。`certain` 是規則檔的位置確定沒錯。
    fn check(&self, agent: &Installed, certain: bool) -> Result<Option<Written>, String> {
        // 讀不到的檔案看不出使用者的意思，不動它，由設定頁說明。
        let Ok(file) = load(&agent.rules) else { return Ok(None) };
        let reading = read(&file.unwrap_or_default(), &self.0.edition);
        let choice = match self.choice(agent.kind) {
            Some(choice) => choice,
            // 還沒問過，由對話框詢問。
            None if reading.state == State::Absent => return Ok(None),
            // 檔案裡已經有這一段（例如從另一台電腦同步過來），視為同意過。
            None => self.record(agent.kind, |choice| {
                choice.enabled = true;
                choice.written = Some(reading.version.unwrap_or_default());
            })?,
        };
        match reading.state {
            _ if !choice.enabled => Ok(None),
            State::Absent if !certain => Ok(None),
            // 使用者自己刪掉了這一段，不再寫回去。
            State::Absent if choice.written.is_some() => {
                self.record(agent.kind, |choice| *choice = Choice::default())?;
                Ok(None)
            }
            State::Outdated if choice.skip_version == Some(self.0.edition.version) => Ok(None),
            State::Absent | State::Outdated => self.place(agent, |state| state == reading.state),
            _ => Ok(None),
        }
    }

    /// 每種 agent 目前的狀態。`recheck` 時重新找一次裝了哪些 agent。
    pub fn status(&self, recheck: bool) -> Status {
        let mut work = self.work();
        let agents = self.agents(&mut work, recheck);
        let Edition { version, text } = self.0.edition;
        let agents = agents.installed.iter().map(|agent| self.describe(agent, work.failures.get(&agent.kind))).collect();
        Status { version, content: text, agents }
    }

    fn describe(&self, agent: &Installed, failure: Option<&String>) -> AgentStatus {
        let edition = &self.0.edition;
        let choice = self.choice(agent.kind);
        let (state, reason, found) = match load(&agent.rules) {
            Ok(file) => {
                let reading = read(&file.unwrap_or_default(), edition);
                (reading.state, reading.reason.map(str::to_string), reading.state != State::Absent)
            }
            Err(reason) => (State::Broken, Some(reason), false),
        };
        let skipped = choice.as_ref().is_some_and(|choice| choice.skip_version == Some(edition.version));
        AgentStatus {
            id: agent.kind,
            name: agent.kind.name(),
            path: agent.rules.clone(),
            enabled: choice.map(|choice| choice.enabled).or(found.then_some(true)),
            state,
            reason: reason.or(failure.cloned()),
            shadowed_by: shadow(agent),
            can_restore: state == State::Current && self.backup(agent.kind).exists(),
            kept: skipped && matches!(state, State::Edited | State::Outdated),
        }
    }

    /// 打開這幾種 agent 並寫入。使用者改過的段落只有 `replace_edited` 時才換掉。
    pub fn apply(&self, kinds: &[AgentKind], replace_edited: bool) -> Applied {
        let mut work = self.work();
        let mut applied = Applied::default();
        for &kind in kinds {
            let done = self.turn_on(&mut work, kind, replace_edited);
            match work.note(kind, done) {
                Ok(written) => applied.written.extend(written),
                Err(reason) => applied.failed.push(Failed { id: kind, reason }),
            }
        }
        applied
    }

    fn turn_on(&self, work: &mut Work, kind: AgentKind, replace_edited: bool) -> Result<Option<Written>, String> {
        let agent = self.installed(work, kind)?;
        // 先記下使用者同意了：這次寫入失敗的話，下次打開 app 會再試。
        self.record(kind, |choice| choice.enabled = true)?;
        self.place(&agent, |state| match state {
            State::Absent | State::Outdated => true,
            State::Edited => replace_edited,
            _ => false,
        })
    }

    /// 寫入或換新，並記下結果。檔案裡的狀態要符合 `when` 才動手，沒有動手時回傳 `None`。
    fn place(&self, agent: &Installed, when: impl Fn(State) -> bool) -> Result<Option<Written>, String> {
        let edition = &self.0.edition;
        let backup = self.backup(agent.kind);
        let version = Cell::new(None);
        let change = |file: &str| {
            let reading = read(file, edition);
            version.set(reading.version);
            if let Some(reason) = reading.reason {
                return Err(reason.to_string());
            }
            if !when(reading.state) {
                return Ok(Change::Nothing);
            }
            match segment(file) {
                Some(old) => write_file(&backup, old).map_err(|error| error.to_string())?,
                None => drop(fs::remove_file(&backup)),
            }
            Ok(Change::Write(put(file, edition)?))
        };
        let outcome = rewrite(&agent.rules, change, || {})?;
        let placed = outcome != Outcome::Unchanged;
        self.record(agent.kind, |choice| {
            if placed {
                choice.written = Some(edition.version);
                choice.created_file |= outcome == Outcome::Created;
                choice.skip_version = None;
            } else {
                choice.written = version.get().or(choice.written);
            }
        })?;
        Ok(placed.then(|| Written { id: agent.kind, path: agent.rules.clone(), can_restore: backup.exists() }))
    }

    /// 關掉並移除段落；還沒寫過的就只記下不要寫。移除失敗時仍是開著的。
    pub fn disable(&self, kind: AgentKind) -> Result<(), String> {
        let mut work = self.work();
        let done = self.turn_off(&mut work, kind);
        work.note(kind, done)
    }

    fn turn_off(&self, work: &mut Work, kind: AgentKind) -> Result<(), String> {
        let agent = self.installed(work, kind)?;
        let choice = self.choice(kind).unwrap_or_default();
        // 另一種開著的 agent 用同一個檔案（連結過去的）時，這一段留給它。
        let shared = self.agents(work, false).installed.iter().any(|other| {
            other.kind != kind
                && self.choice(other.kind).is_some_and(|choice| choice.enabled)
                && real(&other.rules) == real(&agent.rules)
        });
        // 從來沒寫成功過、又讀不到的檔案沒有東西要移除，開關不能因此卡住。
        let nothing_there = choice.written.is_none() && load(&agent.rules).is_err();
        if !shared && !nothing_there {
            let change = |file: &str| {
                let rest = remove(file)?;
                Ok(if rest == file {
                    Change::Nothing
                } else if choice.created_file && rest.trim().is_empty() {
                    Change::Delete
                } else {
                    Change::Write(rest)
                })
            };
            rewrite(&agent.rules, change, || {})?;
        }
        let _ = fs::remove_file(self.backup(kind));
        self.record(kind, |choice| *choice = Choice::default())?;
        Ok(())
    }

    /// 保留使用者改過的內容，app 帶著下一版之前不再問。
    pub fn keep_mine(&self, kind: AgentKind) -> Result<(), String> {
        let mut work = self.work();
        let agent = self.installed(&mut work, kind)?;
        self.skip(&agent)
    }

    /// 回到換新之前的內容，app 帶著下一版之前不再換新。
    pub fn restore(&self, kind: AgentKind) -> Result<(), String> {
        let mut work = self.work();
        let agent = self.installed(&mut work, kind)?;
        let nothing = || "guide.nothingToRestore".to_string();
        let old = fs::read_to_string(self.backup(kind)).map_err(|_| nothing())?;
        let current = |file: &str| read(file, &self.0.edition).state == State::Current;
        // 換新之後使用者又改過的話，還原會蓋掉那些修改。
        if !current(&load(&agent.rules)?.unwrap_or_default()) {
            return Err(nothing());
        }
        // 先記下略過這一版：反過來的話，還原到一半停下來時，下次打開又會換新。
        self.skip(&agent)?;
        let change = |file: &str| if current(file) { Ok(Change::Write(put_back(file, &old)?)) } else { Err(nothing()) };
        rewrite(&agent.rules, change, || {})?;
        let _ = fs::remove_file(self.backup(kind));
        Ok(())
    }

    /// 換新前後的差異；使用者改過或還沒換新時，是檔案裡的內容和 app 帶的這一版的差異。
    pub fn diff(&self, kind: AgentKind) -> Result<Vec<Line>, String> {
        let mut work = self.work();
        let agent = self.installed(&mut work, kind)?;
        let file = load(&agent.rules)?.unwrap_or_default();
        let old = match read(&file, &self.0.edition).state {
            State::Current => fs::read_to_string(self.backup(kind)).ok(),
            State::Edited | State::Outdated => Some(file),
            _ => None,
        };
        let old = old.as_deref().and_then(text).ok_or("guide.nothingToCompare")?;
        Ok(compare(old, self.0.edition.text.trim()))
    }

    fn work(&self) -> MutexGuard<'_, Work> {
        self.0.work.lock().unwrap()
    }

    /// 裝了哪些 agent，第一次問的時候才找。已經知道確定的位置時，不換成猜的。
    fn agents(&self, work: &mut Work, recheck: bool) -> Agents {
        match work.agents.take() {
            Some(known) if !recheck => work.agents.insert(known),
            Some(known) if known.certain => {
                let found = self.0.search.run();
                work.agents.insert(if found.certain { found } else { known })
            }
            _ => work.agents.insert(self.0.search.run()),
        }
        .clone()
    }

    fn installed(&self, work: &mut Work, kind: AgentKind) -> Result<Installed, String> {
        let agents = self.agents(work, false).installed;
        agents.into_iter().find(|agent| agent.kind == kind).ok_or_else(|| "guide.notInstalled".to_string())
    }

    fn choice(&self, kind: AgentKind) -> Option<Choice> {
        self.0.settings.read().guide.remove(kind.id())
    }

    /// 修改並保存使用者對這種 agent 的選擇，回傳修改後的。
    fn record(&self, kind: AgentKind, change: impl FnOnce(&mut Choice)) -> Result<Choice, String> {
        self.0.settings.change(|settings| {
            let choice = settings.guide.entry(kind.id().to_string()).or_default();
            change(choice);
            choice.clone()
        })
    }

    /// 記下不換成 app 帶的這一版。
    fn skip(&self, agent: &Installed) -> Result<(), String> {
        let version = read(&load(&agent.rules)?.unwrap_or_default(), &self.0.edition).version;
        self.record(agent.kind, |choice| {
            choice.enabled = true;
            choice.written = version.or(choice.written);
            choice.skip_version = Some(self.0.edition.version);
        })?;
        Ok(())
    }

    fn backup(&self, kind: AgentKind) -> PathBuf {
        self.0.backups.join(format!("{}.md", kind.id()))
    }
}

/// 規則檔現在的內容；檔案不存在時是 `None`。
fn load(path: &Path) -> Result<Option<String>, String> {
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| "guide.notText".to_string()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Codex 的資料夾裡有非空的 `AGENTS.override.md` 時，只讀它，不讀 `AGENTS.md`。
fn shadow(agent: &Installed) -> Option<PathBuf> {
    if agent.kind != AgentKind::Codex {
        return None;
    }
    let file = agent.rules.with_file_name("AGENTS.override.md");
    let content = fs::read(&file).ok()?;
    (!content.trim_ascii().is_empty()).then_some(file)
}

/// 規則檔要怎麼改。
enum Change {
    Nothing,
    Write(String),
    Delete,
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Unchanged,
    Created,
    Changed,
}

/// 檔案一直被別的程式改時，試幾次就放棄。
const TRIES: usize = 5;

/// 以 `change` 從目前的內容決定怎麼改，再換掉整個檔案。跟著連結改到真正的檔案；
/// `before_swap` 讓測試在換掉之前插手。
fn rewrite(
    path: &Path,
    change: impl Fn(&str) -> Result<Change, String>,
    before_swap: impl Fn(),
) -> Result<Outcome, String> {
    let target = follow(path);
    let failed = |error: io::Error| error.to_string();
    for _ in 0..TRIES {
        let before = load(&target)?;
        let after = match change(before.as_deref().unwrap_or_default())? {
            Change::Nothing => return Ok(Outcome::Unchanged),
            Change::Write(content) => Some(content),
            Change::Delete => None,
        };
        // 唯讀的檔案不要用改名繞過去。
        if before.is_some() {
            OpenOptions::new().write(true).open(&target).map_err(failed)?;
        }
        let ready = after.map(|content| beside(&target, &content)).transpose().map_err(failed)?;
        before_swap();
        // 準備的這段時間檔案被改過，以新的內容重來。
        if load(&target)? != before {
            continue;
        }
        match ready {
            Some(file) => drop(file.persist(&target).map_err(|error| failed(error.error))?),
            None => fs::remove_file(&target).map_err(failed)?,
        }
        return Ok(if before.is_some() { Outcome::Changed } else { Outcome::Created });
    }
    Err("guide.busy".to_string())
}

/// 連結指到的真正檔案；它還不存在時也一樣。
fn follow(path: &Path) -> PathBuf {
    let mut target = path.to_path_buf();
    for _ in 0..16 {
        let Ok(link) = fs::read_link(&target) else { break };
        target = target.parent().unwrap_or(Path::new("")).join(link);
    }
    target
}

/// 在同一個資料夾寫好的暫存檔，權限和原檔相同；沒有換上去就自動刪除。
fn beside(target: &Path, content: &str) -> io::Result<tempfile::NamedTempFile> {
    let folder = target.parent().unwrap_or(Path::new(""));
    fs::create_dir_all(folder)?;
    let mut builder = tempfile::Builder::new();
    builder.prefix(".speclink-herd-");
    // 新檔案的權限照系統的預設，不用暫存檔的 0600。
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    let mut file = builder.tempfile_in(folder)?;
    file.write_all(content.as_bytes())?;
    #[cfg(unix)]
    if let Ok(existing) = target.metadata() {
        file.as_file().set_permissions(existing.permissions())?;
    }
    file.as_file().sync_all()?;
    Ok(file)
}

#[cfg(all(test, unix))]
mod tests;
