//! 讀寫各 agent 的規則檔：啟動時的檢查、寫入、移除與還原，以及設定頁顯示的狀態。

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use speclink_core::util::resolve_symlink_target;

use super::{compare, put, put_back, read, remove, segment, text, Edition, Line, Reading, State, BOM};
use crate::agents::{AgentKind, Agents, Installed, Search};
use crate::link::{Connection, ConnectionState};
use crate::settings::{real_file, Choice, RulesFile, SettingsFile};

/// 「Herdr 用法」段落的管理者。複製的是同一份的把手。
#[derive(Clone)]
pub struct Guide(Arc<Inner>);

struct Inner {
    edition: Edition,
    search: Search,
    settings: SettingsFile,
    /// 一次只做一件事，讀到的狀態才不會是別的動作做到一半的。
    work: Mutex<Work>,
}

#[derive(Default)]
struct Work {
    agents: Option<Agents>,
    /// 啟動時的檢查做過了。
    started: bool,
    /// 每種 agent 上一次失敗的動作。
    failures: BTreeMap<AgentKind, Failure>,
}

struct Failure {
    reason: String,
    /// 失敗的時候看到的。之後不同了，就是有人處理過，不再顯示這個原因。
    seen: Surroundings,
}

/// 會讓動作失敗的東西：規則檔的內容、它和資料夾的權限，以及設定檔讀不讀得到。
#[derive(PartialEq)]
struct Surroundings {
    file: Result<Option<String>, String>,
    permissions: [Option<fs::Permissions>; 2],
    settings: Result<(), String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Status {
    pub version: u32,
    pub content: &'static str,
    /// 規則檔的位置確定沒錯。不確定時只是猜的，畫面不主動詢問要不要寫入。
    pub certain: bool,
    /// 已安裝的 agent。
    pub agents: Vec<AgentStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub id: AgentKind,
    pub path: PathBuf,
    /// 使用者還沒選過，檔案裡也沒有這一段時是 `None`。
    pub enabled: Option<bool>,
    pub state: State,
    /// 使用者改過這一段，不論是哪一版寫的：移除之前要先說明。
    pub edited: bool,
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
    pub fn open(edition: Edition, search: Search, settings: SettingsFile) -> Self {
        Guide(Arc::new(Inner { edition, search, settings, work: Mutex::default() }))
    }

    /// 啟動時的檢查：第一次連上 herdr-core 時做一次，回傳自動寫好的檔案。
    pub fn start(&self, connection: &Connection) -> Vec<Written> {
        if connection.state != ConnectionState::Connected {
            return Vec::new();
        }
        let mut work = self.work();
        // 設定檔壞掉時不知道使用者關過哪些，這次打開都不自動寫入。
        let settings = &self.0.settings;
        let unknown = settings.view().backup.is_some() || settings.reload().is_err();
        if std::mem::replace(&mut work.started, true) || unknown {
            return Vec::new();
        }
        let agents = self.agents(&mut work, false);
        let mut written = Vec::new();
        for agent in &agents.installed {
            let done = self.check(&agents, agent);
            written.extend(self.note(&mut work, agent.kind, done).ok().flatten());
        }
        written
    }

    /// 一種 agent 的啟動檢查。
    fn check(&self, agents: &Agents, agent: &Installed) -> Result<Option<Written>, String> {
        // 讀不到的檔案看不出使用者的意思，不動它，由設定頁說明。
        let Ok(reading) = self.reading(agent) else { return Ok(None) };
        let absent = reading.state == State::Absent;
        let known = self.known(agent);
        if absent && agents.certain && known.seen {
            // 使用者自己刪掉了這一段，不再寫回去，之前的備份與略過的版本也不算數。用這個檔案的其他 agent
            // 各自檢查；暫時換到別的資料夾的，換回來時才輪到它，所以紀錄還留著。
            self.0.settings.change(|settings| {
                settings.note(&agent.rules, |file| {
                    *file = RulesFile { agents: file.agents.clone(), seen: true, ..RulesFile::default() };
                });
                if known.agents.contains(agent.kind.id()) {
                    settings.turn_off(agent.kind.id());
                }
            })?;
            return Ok(None);
        }
        match self.choice(agent.kind) {
            Some(choice) if !choice.enabled => return Ok(None),
            // 還沒問過，由對話框詢問。
            None if absent => return Ok(None),
            // 檔案裡已經有這一段（例如從另一台電腦同步過來），視為同意過。
            _ => {}
        }
        if !absent {
            // 記下看過這一段：之後不見了，才知道是使用者自己刪掉的。
            self.saw(agent)?;
        }
        match reading.state {
            // 沒同意過寫進這個檔案，或這一段是 app 移除的，由對話框詢問。
            State::Absent if !agents.certain || !self.agreed(agent) => Ok(None),
            State::Outdated if self.skipped(agent) => Ok(None),
            State::Absent | State::Outdated => self.place(agent, |state| state == reading.state),
            _ => Ok(None),
        }
    }

    /// 每種 agent 目前的狀態。`recheck` 時重新找一次裝了哪些 agent。
    pub fn status(&self, recheck: bool) -> Status {
        let mut work = self.work();
        let agents = self.agents(&mut work, recheck);
        let Edition { version, text } = self.0.edition;
        let describe = |agent| self.describe(&agents, agent, work.failures.get(&agent.kind));
        let described = agents.installed.iter().map(describe).collect();
        Status { version, content: text, certain: agents.certain, agents: described }
    }

    fn describe(&self, agents: &Agents, agent: &Installed, failure: Option<&Failure>) -> AgentStatus {
        let unreadable = |reason| (Reading { state: State::Broken, version: None, edited: false, reason: None }, Some(reason));
        let (reading, unreadable) = self.reading(agent).map_or_else(unreadable, |reading| (reading, None));
        let failure = failure.filter(|failure| failure.seen == self.surroundings(agent)).map(|failure| failure.reason.clone());
        let state = reading.state;
        AgentStatus {
            id: agent.kind,
            path: agent.rules.clone(),
            enabled: self.enabled(agents, agent),
            state,
            edited: reading.edited,
            reason: reading.reason.map(str::to_string).or(unreadable).or(failure),
            shadowed_by: shadow(agent),
            can_restore: state == State::Current && self.backup(agents, agent).is_some(),
            kept: matches!(state, State::Edited | State::Outdated) && self.skipped(agent),
        }
    }

    /// 打開這幾種 agent 並寫入。使用者改過的段落只有 `replace_edited` 時才換掉。
    pub fn apply(&self, kinds: &[AgentKind], replace_edited: bool) -> Applied {
        let mut work = self.work();
        let mut applied = Applied::default();
        for &kind in kinds {
            let done = self.turn_on(&mut work, kind, replace_edited);
            match self.note(&mut work, kind, done) {
                Ok(written) => applied.written.extend(written),
                Err(reason) => applied.failed.push(Failed { id: kind, reason }),
            }
        }
        applied
    }

    fn turn_on(&self, work: &mut Work, kind: AgentKind, replace_edited: bool) -> Result<Option<Written>, String> {
        let agent = self.installed(work, kind)?;
        let absent = self.reading(&agent).is_ok_and(|reading| reading.state == State::Absent);
        // 先記下使用者同意了：這次寫入失敗的話，下次打開 app 會再試。
        self.0.settings.change(|settings| {
            settings.agree(kind.id(), &agent.rules, |file| {
                // 重新寫入，之前的備份與略過的版本不算數。
                if absent {
                    let (agents, created_file) = (file.agents.clone(), file.created_file);
                    *file = RulesFile { agents, created_file, ..RulesFile::default() };
                }
            })
        })?;
        let skipped = self.skipped(&agent);
        self.place(&agent, |state| match state {
            State::Absent => true,
            State::Outdated => replace_edited || !skipped,
            State::Edited => replace_edited,
            _ => false,
        })
    }

    /// 寫入或換新，並記下結果。檔案裡的狀態要符合 `when` 才動手，沒有動手時回傳 `None`。
    fn place(&self, agent: &Installed, when: impl Fn(State) -> bool) -> Result<Option<Written>, String> {
        let edition = &self.0.edition;
        let change = |file: &str| {
            let reading = read(file, edition);
            if let Some(reason) = reading.reason {
                return Err(reason.to_string());
            }
            if !when(reading.state) {
                return Ok(Change::Nothing);
            }
            // 先留下舊的內容，留不下來就不換。重新寫入時沒有更早的內容可以還原。
            let old = segment(file).map(str::to_string);
            self.0.settings.change(|settings| settings.note(&agent.rules, |file| file.backup = old))?;
            Ok(Change::Write(put(file, edition)?))
        };
        let outcome = rewrite(&agent.rules, change)?;
        if outcome == Outcome::Unchanged {
            self.saw(agent)?;
            return Ok(None);
        }
        // 檔案已經換好了，設定存不進去也要說寫了哪裡。沒記到的，下次打開時會從檔案看出來。
        let _ = self.0.settings.change(|settings| {
            settings.agree(agent.kind.id(), &agent.rules, |file| {
                (file.seen, file.skip_version) = (true, None);
                file.created_file |= outcome == Outcome::Created;
            })
        });
        let can_restore = self.known(agent).backup.is_some();
        Ok(Some(Written { id: agent.kind, path: agent.rules.clone(), can_restore }))
    }

    /// 關掉並移除段落；還沒寫過的就只記下不要寫。移除失敗時仍是開著的。
    pub fn disable(&self, kind: AgentKind) -> Result<(), String> {
        let mut work = self.work();
        let done = self.turn_off(&mut work, kind);
        self.note(&mut work, kind, done)
    }

    fn turn_off(&self, work: &mut Work, kind: AgentKind) -> Result<(), String> {
        let agent = self.installed(work, kind)?;
        // 設定檔讀不到時先停下來，免得段落移除了，開關卻還是開的。
        self.0.settings.reload()?;
        let known = self.known(&agent);
        // 其他 agent 用同一個檔案（連結過去的）時，這一段留給它們。
        let agents = self.agents(work, false);
        let others = self.others(&agents, &agent);
        let present = self.reading(&agent).is_ok_and(|reading| reading.state != State::Absent);
        // 從來沒寫成功過、又讀不到的檔案沒有東西要移除，開關不能因此卡住。
        let nothing_there = !known.seen && load(&agent.rules).is_err();
        if others.is_empty() && !nothing_there {
            let change = |file: &str| {
                let rest = remove(file)?;
                Ok(if rest == file {
                    Change::Nothing
                } else if known.created_file && rest.trim_matches(|c: char| c.is_whitespace() || c == BOM).is_empty() {
                    Change::Delete
                } else {
                    Change::Write(rest)
                })
            };
            rewrite(&agent.rules, change)?;
        }
        self.0.settings.change(|settings| {
            // 還沒選過、因為檔案裡有這一段才算開著的，從此記成開著。
            for other in others.iter().filter(|_| present) {
                settings.agree(other.kind.id(), &other.rules, |file| file.seen = true);
            }
            settings.turn_off(kind.id());
            if others.is_empty() {
                settings.forget(&agent.rules);
            }
        })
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
        let agents = self.agents(&mut work, false);
        let nothing = || "guide.nothingToRestore".to_string();
        let old = self.backup(&agents, &agent).ok_or_else(nothing)?;
        // 換新之後使用者又改過的話，還原會蓋掉那些修改。
        if self.reading(&agent)?.state != State::Current {
            return Err(nothing());
        }
        // 先記下略過這一版：反過來的話，還原到一半停下來時，下次打開又會換新。
        self.skip(&agent)?;
        let change = |file: &str| match read(file, &self.0.edition).state {
            State::Current => Ok(Change::Write(put_back(file, &old)?)),
            _ => Err(nothing()),
        };
        rewrite(&agent.rules, change)?;
        // 已經還原好了，備份沒清掉也不算失敗：段落不是最新時本來就不能還原。
        let _ = self.0.settings.change(|settings| settings.note(&agent.rules, |file| file.backup = None));
        Ok(())
    }

    /// 換新前後的差異；使用者改過或還沒換新時，是檔案裡的內容和 app 帶的這一版的差異。
    pub fn diff(&self, kind: AgentKind) -> Result<Vec<Line>, String> {
        let mut work = self.work();
        let agent = self.installed(&mut work, kind)?;
        let agents = self.agents(&mut work, false);
        let file = load(&agent.rules)?.unwrap_or_default();
        let old = match read(&file, &self.0.edition).state {
            State::Current => self.backup(&agents, &agent),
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

    /// 規則檔裡這一段現在的狀態；讀不到檔案時回傳原因。
    fn reading(&self, agent: &Installed) -> Result<Reading, String> {
        Ok(read(&load(&agent.rules)?.unwrap_or_default(), &self.0.edition))
    }

    /// 開著或關著。沒同意過寫進現在這個檔案時，看裡面有沒有這一段，也沒有的話是 `None`。
    fn enabled(&self, agents: &Agents, agent: &Installed) -> Option<bool> {
        let state = self.reading(agent).map(|reading| reading.state);
        match self.choice(agent.kind) {
            Some(choice) if !choice.enabled => Some(false),
            Some(_) if !agents.certain || state != Ok(State::Absent) || self.agreed(agent) => Some(true),
            None if state.is_ok_and(|state| state != State::Absent) => Some(true),
            _ => None,
        }
    }

    /// 其他開著、連結到同一個規則檔的 agent。
    fn others<'a>(&self, agents: &'a Agents, agent: &Installed) -> Vec<&'a Installed> {
        let file = real_file(&agent.rules);
        let shares = |other: &&Installed| {
            other.kind != agent.kind && real_file(&other.rules) == file && self.enabled(agents, other) == Some(true)
        };
        agents.installed.iter().filter(shares).collect()
    }

    /// 這個規則檔的紀錄。
    fn known(&self, agent: &Installed) -> RulesFile {
        self.0.settings.read().file(&agent.rules).cloned().unwrap_or_default()
    }

    /// 使用者同意過讓這種 agent 寫進這個檔案。
    fn agreed(&self, agent: &Installed) -> bool {
        self.known(agent).agents.contains(agent.kind.id())
    }

    /// 換新之前的內容。關著的 agent 不能還原。
    fn backup(&self, agents: &Agents, agent: &Installed) -> Option<String> {
        self.known(agent).backup.filter(|_| self.enabled(agents, agent) == Some(true))
    }

    /// 使用者選過不要把這個檔案換成 app 帶的這一版。
    fn skipped(&self, agent: &Installed) -> bool {
        self.known(agent).skip_version == Some(self.0.edition.version)
    }

    /// 記下一個動作的結果，設定頁才能說明上一次為什麼失敗。
    fn note<T>(&self, work: &mut Work, kind: AgentKind, done: Result<T, String>) -> Result<T, String> {
        work.failures.remove(&kind);
        if let (Err(reason), Ok(agent)) = (&done, self.installed(work, kind)) {
            work.failures.insert(kind, Failure { reason: reason.clone(), seen: self.surroundings(&agent) });
        }
        done
    }

    fn surroundings(&self, agent: &Installed) -> Surroundings {
        let file = resolve_symlink_target(&agent.rules);
        let permissions = |path: &Path| path.metadata().ok().map(|found| found.permissions());
        Surroundings {
            file: load(&file),
            permissions: [permissions(&file), file.parent().and_then(permissions)],
            settings: self.0.settings.reload(),
        }
    }

    fn choice(&self, kind: AgentKind) -> Option<Choice> {
        self.0.settings.read().guide.remove(kind.id())
    }

    /// 記下這個規則檔裡有這一段，這種 agent 是開著的。
    fn saw(&self, agent: &Installed) -> Result<(), String> {
        self.0.settings.change(|settings| settings.agree(agent.kind.id(), &agent.rules, |file| file.seen = true))
    }

    /// 記下不換成 app 帶的這一版。
    fn skip(&self, agent: &Installed) -> Result<(), String> {
        let version = Some(self.0.edition.version);
        let skip = |file: &mut RulesFile| (file.seen, file.skip_version) = (true, version);
        self.0.settings.change(|settings| settings.agree(agent.kind.id(), &agent.rules, skip))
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

/// 以 `change` 從目前的內容決定怎麼改，再換掉整個檔案。跟著連結改到真正的檔案。
fn rewrite(path: &Path, change: impl Fn(&str) -> Result<Change, String>) -> Result<Outcome, String> {
    rewrite_with(path, change, || {})
}

/// 同 `rewrite`；`before_swap` 讓測試在換掉之前插手。
fn rewrite_with(
    path: &Path,
    change: impl Fn(&str) -> Result<Change, String>,
    before_swap: impl Fn(),
) -> Result<Outcome, String> {
    let target = resolve_symlink_target(path);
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
        let ready = after.map(|content| write_temp_file(&target, &content)).transpose().map_err(failed)?;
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

/// 在同一個資料夾寫好的暫存檔，權限和原檔相同；沒有換上去就自動刪除。
fn write_temp_file(target: &Path, content: &str) -> io::Result<tempfile::NamedTempFile> {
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
