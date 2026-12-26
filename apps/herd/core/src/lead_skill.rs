//! 統籌用的技能 `herdr-speclink-lead`：app 帶著它的檔案，加入 Claude Code 的個人技能資料夾，並管理之後的
//! 更新、還原與移除。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use speclink_core::init::skill_digest;

use crate::agents::{AgentKind, Finder};
use crate::guide::{compare, Line, LineKind};
use crate::link::{Connection, ConnectionState};
use crate::settings::{SettingsFile, SkillBackup, SkillRecord};

/// 技能的名稱，也是資料夾的名稱；統籌者的 `speclink.skill` 標籤寫的是它。
pub const NAME: &str = "herdr-speclink-lead";

/// 只有這個檔案時，Claude Code 才認得出是一個技能。
const MAIN_FILE: &str = "SKILL.md";

/// 內容不是預期的那一份，沒有更動它。
const CHANGED: &str = "leadSkill.changedNow";

/// app 帶的這一版。技能的內容改了，版本號就要加一。
const VERSION: u32 = 1;

/// 一版內容：檔案的名稱（以 `/` 分隔，相對於技能的資料夾）與文字。
#[derive(Debug, Clone, Copy)]
pub struct Edition {
    version: u32,
    files: &'static [(&'static str, &'static str)],
}

macro_rules! file {
    ($name:literal) => {
        ($name, include_str!(concat!("../../../../integrations/herdr/skills/herdr-speclink-lead/", $name)))
    };
}

pub const EDITION: Edition = Edition {
    version: VERSION,
    files: &[
        file!("SKILL.md"),
        file!("state.sh"),
        file!("messages/rules.md"),
        file!("messages/propose.md"),
        file!("messages/implement-worktree.md"),
        file!("messages/implement-main.md"),
        file!("messages/merge.md"),
        file!("messages/close.md"),
    ],
};

/// 技能的檔案：名稱與文字。
type Files = BTreeMap<String, String>;

impl Edition {
    fn contents(&self) -> Files {
        self.files.iter().map(|(name, text)| (name.to_string(), text.to_string())).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Absent,
    /// 和 app 帶的相同，不論是誰放的。
    Current,
    /// app 加入的舊版，使用者沒有改過。
    Outdated,
    /// 較新的 app 加入的，使用者沒有改過。
    Newer,
    /// 其他的內容：使用者改過，或不是 app 加入的。
    Changed,
    /// 資料夾是連結、是檔案，或讀不到；app 不動它。
    Unmanaged,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub state: State,
    /// app 加入過，之後也沒有移除。
    pub is_ours: bool,
    /// 讀得到主要的檔案，統籌者用得了。
    pub is_usable: bool,
    pub path: PathBuf,
    /// app 帶的這一版，與它的檔案。
    pub version: u32,
    pub files: Vec<SkillFile>,
    /// `Unmanaged` 的原因：介面字典的鍵，或系統的原文。
    pub reason: Option<String>,
    /// 可以還原成換新之前的內容。
    pub can_restore: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkillFile {
    pub name: String,
    pub text: String,
}

/// 一個檔案的差異。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileDiff {
    pub name: String,
    pub lines: Vec<Line>,
}

/// 統籌用的技能的管理者。複製的是同一份的把手。
#[derive(Clone)]
pub struct LeadSkill(Arc<Inner>);

struct Inner {
    edition: Edition,
    agents: Finder,
    settings: SettingsFile,
    /// 啟動時的檢查做過了。一次只做一件事，讀到的狀態才不會是別的動作做到一半的。
    started: Mutex<bool>,
}

/// 換掉資料夾的步驟，依這個順序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// 在旁邊寫好新的。
    Write,
    /// 存紀錄，裡面有換掉之前的內容。
    Record,
    /// 移開舊的。
    SetAside,
    /// 新的放到正式的位置。
    Place,
}

/// 技能現在的樣子。
struct Found {
    folder: PathBuf,
    state: State,
    /// 資料夾裡的檔案；沒有資料夾時是空的，讀不到時附原因。
    files: Result<Files, String>,
    /// 這個資料夾的紀錄。
    record: Option<SkillRecord>,
}

impl LeadSkill {
    pub fn open(edition: Edition, agents: Finder, settings: SettingsFile) -> Self {
        LeadSkill(Arc::new(Inner { edition, agents, settings, started: Mutex::default() }))
    }

    /// 啟動時的檢查：第一次連上 herdr-core 時做一次，自動換新時回傳技能的位置。`is_leading` 是有統籌者正在做：
    /// 做到一半換掉它的檔案，前後的規則會不一致。
    pub fn start(&self, connection: &Connection, is_leading: bool) -> Option<PathBuf> {
        if connection.state != ConnectionState::Connected {
            return None;
        }
        let mut started = self.0.started.lock().unwrap();
        // 設定檔壞掉時，不知道技能是不是 app 加入的、使用者略過了哪一版。
        let settings = &self.0.settings;
        let unknown = settings.view().backup.is_some() || settings.reload().is_err();
        if std::mem::replace(&mut *started, true) || unknown || is_leading || !self.0.agents.find(false).certain {
            return None;
        }
        let found = self.find().ok()?;
        let is_skipped = found.record.as_ref()?.skip_version == Some(self.0.edition.version);
        if found.state != State::Outdated || is_skipped {
            return None;
        }
        // 換不了時維持舊的，設定頁仍然可以換。
        self.replace(&found).inspect_err(|reason| eprintln!("speclink-herd: 沒有更新 {NAME}：{reason}")).ok()?;
        Some(found.folder)
    }

    /// 沒有安裝 Claude Code 時是 `None`。
    pub fn status(&self) -> Option<Status> {
        let _busy = self.0.started.lock().unwrap();
        let Found { folder, state, files, record } = self.find().ok()?;
        let Edition { version, files: carried } = self.0.edition;
        Some(Status {
            state,
            is_ours: record.is_some(),
            is_usable: fs::read(folder.join(MAIN_FILE)).is_ok(),
            path: folder,
            version,
            files: carried.iter().map(|(name, text)| SkillFile { name: name.to_string(), text: text.to_string() }).collect(),
            reason: files.err(),
            can_restore: state == State::Current && record.is_some_and(|record| record.backup.is_some()),
        })
    }

    /// 加入，或換成 app 帶的這一版。內容改過，或不是 app 加入的，只有 `replace_changed` 時才換掉。
    pub fn put(&self, replace_changed: bool) -> Result<(), String> {
        let _busy = self.0.started.lock().unwrap();
        let found = self.find()?;
        match found.state {
            State::Current => Ok(()),
            State::Newer => Err("leadSkill.newer".to_string()),
            State::Changed if !replace_changed => Err(CHANGED.to_string()),
            State::Absent | State::Outdated | State::Changed | State::Unmanaged => self.replace(&found),
        }
    }

    /// 移除整個資料夾，與記得的一切。
    pub fn remove(&self) -> Result<(), String> {
        let _busy = self.0.started.lock().unwrap();
        let found = self.find()?;
        if found.state == State::Absent {
            return Ok(());
        }
        self.swap_with(&found, None, None, |_| Ok(()))
    }

    /// 回到換新之前的內容，app 帶著下一版之前不再自動換新。
    pub fn restore(&self) -> Result<(), String> {
        let _busy = self.0.started.lock().unwrap();
        let found = self.find()?;
        // 換新之後使用者又改過的話，還原會蓋掉那些修改。
        let backup = found.record.as_ref().filter(|_| found.state == State::Current).and_then(|record| record.backup.clone());
        let SkillBackup { version, digest, files } = backup.ok_or("guide.nothingToRestore")?;
        // 本來就不是 app 加入的，回到沒有紀錄。
        let record = (!digest.is_empty()).then(|| SkillRecord {
            folder: found.folder.clone(),
            version,
            digest,
            skip_version: Some(self.0.edition.version),
            backup: None,
        });
        self.swap_with(&found, Some(&files), record, |_| Ok(()))
    }

    /// 換新前後的差異；還沒換新時，是現在的內容和 app 帶的這一版的差異。只列出有改變的檔案。
    pub fn diff(&self) -> Result<Vec<FileDiff>, String> {
        let _busy = self.0.started.lock().unwrap();
        let found = self.find()?;
        let old = match found.state {
            State::Current => found.record.and_then(|record| record.backup).map(|backup| backup.files),
            State::Outdated | State::Changed => Some(found.files?),
            State::Absent | State::Newer | State::Unmanaged => None,
        };
        let (old, new) = (old.ok_or("guide.nothingToCompare")?, self.0.edition.contents());
        let text = |files: &Files, name| files.get(name).cloned().unwrap_or_default();
        let names: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
        let diffs = names.into_iter().map(|name| FileDiff { name: name.clone(), lines: compare(&text(&old, name), &text(&new, name)) });
        Ok(diffs.filter(|file| file.lines.iter().any(|line| line.kind != LineKind::Same)).collect())
    }

    /// 換成 app 帶的這一版，留下換掉的內容。
    fn replace(&self, found: &Found) -> Result<(), String> {
        let files = self.0.edition.contents();
        let written = found.record.clone().unwrap_or_default();
        let backup = (found.state != State::Absent).then(|| SkillBackup {
            version: written.version,
            digest: written.digest,
            files: found.files.clone().unwrap_or_default(),
        });
        let (folder, version) = (found.folder.clone(), self.0.edition.version);
        let record = SkillRecord { folder, version, digest: digest(&files), skip_version: None, backup };
        self.swap_with(found, Some(&files), Some(record), |_| Ok(()))
    }

    /// 把整個資料夾換成 `files`（`None` 是移除），紀錄換成 `record`。任何一步失敗都回到原樣。`before` 讓測試在
    /// 每一步之前插手。
    fn swap_with(
        &self,
        found: &Found,
        files: Option<&Files>,
        record: Option<SkillRecord>,
        before: impl Fn(Step) -> Result<(), String>,
    ) -> Result<(), String> {
        let failed = |error: io::Error| error.to_string();
        let Found { folder, state, files: seen, record: known } = found;
        let seen = seen.as_ref().map_err(String::clone)?;
        let skills = folder.parent().unwrap_or(folder);
        fs::create_dir_all(skills).map_err(failed)?;
        // 新的與舊的都放在這裡，結束時一起刪掉。它不是一個技能：裡面沒有 `SKILL.md`。
        let aside = tempfile::Builder::new().prefix(".speclink-herd-").tempdir_in(skills).map_err(failed)?;
        let (new, old) = (aside.path().join("new"), aside.path().join("old"));
        before(Step::Write)?;
        if let Some(files) = files {
            write_files(&new, files)?;
        }
        before(Step::Record)?;
        // 先存紀錄：存不進去就不動資料夾。另一個資料夾的紀錄，移除這一個時留著。
        let settings = &self.0.settings;
        if record.is_some() || known.is_some() {
            settings.change(|settings| settings.lead_skill = record)?;
        }
        let place = || {
            if *state != State::Absent {
                before(Step::SetAside)?;
                fs::rename(folder, &old).map_err(failed)?;
                // 讀過之後又改了內容，換掉就找不回來。
                if read_files(&old)? != *seen {
                    return Err(CHANGED.to_string());
                }
            }
            before(Step::Place)?;
            if files.is_some() {
                fs::rename(&new, folder).map_err(failed)?;
            }
            Ok(())
        };
        let Err(reason) = place() else { return Ok(()) };
        let _ = settings.change(|settings| settings.lead_skill = known.clone());
        if old.exists() {
            if let Err(error) = fs::rename(&old, folder) {
                // 放不回去時留著它，並說明在哪裡。
                let kept = aside.keep().join("old");
                return Err(format!("{error}: {}", kept.display()));
            }
        }
        Err(reason)
    }

    fn find(&self) -> Result<Found, String> {
        let agents = self.0.agents.find(false).installed;
        let claude = agents.into_iter().find(|agent| agent.kind == AgentKind::Claude).ok_or("guide.notInstalled")?;
        let folder = claude.rules.with_file_name("skills").join(NAME);
        let record = self.0.settings.read().lead_skill.filter(|record| record.folder == folder);
        let (state, files) = match read_folder(&folder) {
            Ok(None) => (State::Absent, Ok(Files::new())),
            Ok(Some(files)) => (self.state_of(&files, record.as_ref()), Ok(files)),
            Err(reason) => (State::Unmanaged, Err(reason)),
        };
        Ok(Found { folder, state, files, record })
    }

    fn state_of(&self, files: &Files, record: Option<&SkillRecord>) -> State {
        let Edition { version, .. } = self.0.edition;
        let now = digest(files);
        if now == digest(&self.0.edition.contents()) {
            return State::Current;
        }
        match record.filter(|record| record.digest == now).map(|record| record.version) {
            Some(written) if written < version => State::Outdated,
            Some(written) if written > version => State::Newer,
            _ => State::Changed,
        }
    }
}

/// 技能的檔案；資料夾不存在時是 `None`。不是單純的資料夾，或裡面有不能照原樣放回去的東西時，回傳原因。
fn read_folder(folder: &Path) -> Result<Option<Files>, String> {
    let kind = match fs::symlink_metadata(folder) {
        Ok(found) => found.file_type(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if kind.is_symlink() {
        return Err("leadSkill.linked".to_string());
    }
    if !kind.is_dir() {
        return Err("leadSkill.notFolder".to_string());
    }
    read_files(folder).map(Some)
}

/// Finder 看過資料夾之後留下的，不是誰放的內容。
const FINDER_FILE: &str = ".DS_Store";

/// 資料夾裡全部的檔案，包括下一層的。使用者自己放的都算，隱藏的也是：換掉資料夾時會跟著不見。
fn read_files(folder: &Path) -> Result<Files, String> {
    let failed = |error: io::Error| error.to_string();
    let mut files = Files::new();
    for entry in fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let (kind, name) = (entry.file_type().map_err(failed)?, entry.file_name().to_string_lossy().into_owned());
        if kind.is_symlink() {
            return Err("leadSkill.linkInside".to_string());
        }
        if kind.is_dir() {
            files.extend(read_files(&entry.path())?.into_iter().map(|(file, text)| (format!("{name}/{file}"), text)));
        } else if name != FINDER_FILE {
            let text = String::from_utf8(fs::read(entry.path()).map_err(failed)?);
            files.insert(name, text.map_err(|_| "leadSkill.notText".to_string())?);
        }
    }
    Ok(files)
}

/// 在還不存在的 `folder` 寫好全部的檔案。
fn write_files(folder: &Path, files: &Files) -> Result<(), String> {
    let failed = |error: io::Error| error.to_string();
    for (name, text) in files {
        // 還原的檔名來自設定檔，不能讓它寫到別的地方。
        let inside = |part: &str| matches!(Path::new(part).components().collect::<Vec<_>>()[..], [Component::Normal(only)] if only == part);
        if !name.split('/').all(inside) {
            return Err("leadSkill.badBackup".to_string());
        }
        let file = name.split('/').fold(folder.to_path_buf(), |path, part| path.join(part));
        fs::create_dir_all(file.parent().unwrap_or(folder)).map_err(failed)?;
        fs::write(file, text).map_err(failed)?;
    }
    Ok(())
}

/// 全部檔案的名稱與內容的雜湊；換行方式不算在內。
fn digest(files: &Files) -> String {
    let each: String = files.iter().map(|(name, text)| format!("{} {name}\n", skill_digest(text))).collect();
    skill_digest(&each)
}

#[cfg(test)]
mod tests;
