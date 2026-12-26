//! app 自己的設定，存在 app 設定資料夾的 `settings.json`。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use speclink_core::util::resolve_symlink_target;
use uuid::Uuid;

use crate::agents::{AgentKind, Agents};
use crate::models::ModelChoice;
use crate::projects::real;
use crate::saved::Saved;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// 使用者對每種 agent 的「Herdr 用法」選過什麼；沒有的就是還沒選過。
    pub guide: BTreeMap<String, Choice>,
    /// 每個規則檔的紀錄，以連結指到的真正檔案為準。跟著檔案記，因為好幾種 agent 可以連到同一個，
    /// 也可以換到別的。
    pub guide_files: BTreeMap<PathBuf, RulesFile>,
    pub agents: AgentChoices,
    #[serde(deserialize_with = "or_default")]
    pub core_update: CoreUpdate,
    #[serde(deserialize_with = "or_default")]
    pub notify: Notify,
    #[serde(deserialize_with = "or_default")]
    pub start_in: StartIn,
    #[serde(deserialize_with = "or_default", skip_serializing_if = "Option::is_none")]
    pub lead_skill: Option<SkillRecord>,
}

/// app 加入的統籌技能。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillRecord {
    /// 技能的資料夾。Claude Code 的設定資料夾換了位置時，這份紀錄不算數。
    pub folder: PathBuf,
    /// app 寫的是哪一版與它的雜湊；和資料夾裡的不同時，是使用者改過。
    pub version: u32,
    pub digest: String,
    /// 使用者還原時略過的版本。
    pub skip_version: Option<u32>,
    /// 換新之前的內容，只留最近一份。
    pub backup: Option<SkillBackup>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillBackup {
    /// 那時的紀錄；不是 app 加入的，雜湊是空的。
    pub version: u32,
    pub digest: String,
    /// 檔案的名稱與文字。
    pub files: BTreeMap<String, String>,
}

/// 要收到哪些通知。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notify {
    /// agent 在等使用者時；也管 Dock 圖示的數字。
    pub waiting: bool,
    /// agent 做完或出錯時。
    pub done: bool,
}

impl Default for Notify {
    fn default() -> Self {
        Notify { waiting: true, done: true }
    }
}

/// `Notify` 的其中一個開關。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NotifyKind {
    Waiting,
    Done,
}

/// 按「開工」時在哪裡做。專案沒有開 worktree 流程時，一律是主資料夾。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartIn {
    #[default]
    Ask,
    Worktree,
    Main,
}

/// 要開哪一種 agent。代號以文字保存：較新的版本多了一種時，這一版仍讀得懂整個檔案。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentChoices {
    /// 按「＋」時開的。
    pub default: String,
    /// 使用者從選單拿掉的。
    pub hidden: BTreeSet<String>,
    pub custom: Vec<CustomAgent>,
    /// 每種 agent 用哪個模型與思考程度；沒有的就是照它自己的預設。
    #[serde(deserialize_with = "readable")]
    pub models: BTreeMap<String, ModelChoice>,
}

/// 讀不懂的那幾筆當成沒選，不讓整份設定跟著回到預設值；保存時它們仍留在檔案裡。
fn readable<'de, D: Deserializer<'de>>(saved: D) -> Result<BTreeMap<String, ModelChoice>, D::Error> {
    let all: BTreeMap<String, Value> = serde_json::from_value(Value::deserialize(saved)?).unwrap_or_default();
    Ok(all.into_iter().filter_map(|(id, choice)| Some((id, serde_json::from_value(choice).ok()?))).collect())
}

/// 使用者自己加的 agent。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomAgent {
    pub id: String,
    pub name: String,
    /// 交給 shell 的一行指令。
    pub command: String,
}

impl Default for AgentChoices {
    fn default() -> Self {
        AgentChoices {
            default: AgentKind::Claude.id().to_string(),
            hidden: BTreeSet::new(),
            custom: Vec::new(),
            models: BTreeMap::new(),
        }
    }
}

impl AgentChoices {
    /// 按「＋」時實際會開的：預設的沒有安裝時，是第一個裝了而且沒有拿掉的，再來才是自己加的。
    pub(crate) fn opens(&self, agents: &Agents) -> Option<String> {
        let installed = agents.installed.iter().map(|agent| agent.kind.id());
        let own = || self.custom.iter().map(|agent| &*agent.id);
        let mut first = installed.clone().filter(|id| !self.hidden.contains(*id));
        let chosen = installed.chain(own()).find(|id| *id == self.default);
        chosen.or_else(|| first.next()).or_else(|| own().next()).map(str::to_string)
    }

    pub(crate) fn set_default(&mut self, id: &str) -> Result<(), String> {
        if AgentKind::with_id(id).is_none() && !self.custom.iter().any(|agent| agent.id == id) {
            return Err("error.unknownAgent".to_string());
        }
        self.default = id.to_string();
        self.hidden.remove(id); // 預設的一定在選單上
        Ok(())
    }

    /// 從選單拿掉，或放回來。
    pub(crate) fn hide(&mut self, kind: AgentKind, hidden: bool, agents: &Agents) -> Result<(), String> {
        let id = kind.id();
        if !hidden {
            self.hidden.remove(id);
        } else if self.default == id || self.opens(agents).as_deref() == Some(id) {
            return Err("error.defaultStays".to_string());
        } else {
            self.hidden.insert(id.to_string());
        }
        Ok(())
    }

    /// 開這種 agent 時要用的。
    pub(crate) fn model(&self, kind: AgentKind) -> ModelChoice {
        self.models.get(kind.id()).map(|choice| choice.usable(kind)).unwrap_or_default()
    }

    /// 之後開的都用這個模型與思考程度；沒有的那一項照 agent 的預設，空白的模型名稱也是。
    pub(crate) fn choose_model(&mut self, kind: AgentKind, mut choice: ModelChoice) -> Result<(), String> {
        choice.model = choice.model.filter(|name| !name.trim().is_empty());
        let usable = choice.usable(kind);
        if usable.model != choice.model {
            return Err("error.modelName".to_string());
        }
        if usable.effort != choice.effort {
            return Err("error.effort".to_string());
        }
        if choice == ModelChoice::default() {
            self.models.remove(kind.id());
        } else {
            self.models.insert(kind.id().to_string(), choice);
        }
        Ok(())
    }

    pub(crate) fn add(&mut self, name: &str, command: &str) -> Result<(), String> {
        let (name, command) = (name.trim(), command.trim());
        if name.is_empty() {
            return Err("error.nameRequired".to_string());
        }
        if command.is_empty() {
            return Err("error.commandRequired".to_string());
        }
        let id = Uuid::new_v4().to_string();
        self.custom.push(CustomAgent { id, name: name.to_string(), command: command.to_string() });
        Ok(())
    }

    pub(crate) fn remove(&mut self, id: &str) {
        self.custom.retain(|agent| agent.id != id);
        if self.default == id {
            self.default = AgentChoices::default().default;
            self.hidden.remove(&self.default); // 預設的一定在選單上
        }
    }
}

/// 上次成功讀到的 herdr-core 最新版，與使用者略過的版本。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CoreUpdate {
    /// 系統時間，1970 年起的毫秒數；0 是還沒檢查過。
    pub checked_at: u64,
    pub version: Option<String>,
    pub generation: Option<u32>,
    pub notes: Option<String>,
    pub skipped: Option<String>,
}

/// 讀不懂的欄位只有它自己回到預設值，不讓整份設定跟著回去。
fn or_default<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(saved: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(saved)?).unwrap_or_default())
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Choice {
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RulesFile {
    /// 開著、使用者同意寫進這個檔案的 agent。暫時換到別的資料夾時也留著，換回來才和之前一樣。
    pub agents: BTreeSet<String>,
    /// 看過檔案裡有這一段。同意了但還沒寫成功時是 `false`。
    pub seen: bool,
    /// 檔案是 app 建立的。
    pub created_file: bool,
    /// 使用者還原或保留自己的內容時略過的版本。
    pub skip_version: Option<u32>,
    /// 換新之前的段落，只留最近一份。
    pub backup: Option<String>,
}

impl Settings {
    /// 開著這種 agent，寫進這個規則檔，並修改檔案的紀錄。
    pub(crate) fn agree(&mut self, agent: &str, file: &Path, change: impl FnOnce(&mut RulesFile)) {
        self.guide.insert(agent.to_string(), Choice { enabled: true });
        self.note(file, |known| {
            known.agents.insert(agent.to_string());
            change(known);
        });
    }

    /// 關掉這種 agent，它不再使用任何檔案。沒有 agent 用的檔案，只需要記得是不是 app 建立的。
    pub(crate) fn turn_off(&mut self, agent: &str) {
        self.guide.insert(agent.to_string(), Choice { enabled: false });
        self.guide_files.retain(|_, known| {
            known.agents.remove(agent);
            if known.agents.is_empty() {
                *known = RulesFile { created_file: known.created_file, ..RulesFile::default() };
            }
            *known != RulesFile::default()
        });
    }

    /// 這個檔案的紀錄。檔案搬走、原處改成連結之後，還記在原本的位置；好幾個檔案都改成連到同一個新的時，
    /// 看不出內容從哪裡來，選有略過版本的，免得蓋掉使用者要留的內容。
    pub(crate) fn file(&self, file: &Path) -> Option<&RulesFile> {
        let file = real_file(file);
        let moved = || self.guide_files.iter().filter(|(path, _)| real_file(path) == file).map(|(_, known)| known);
        self.guide_files.get(&file).or_else(|| moved().min_by_key(|known| known.skip_version.is_none()))
    }

    /// 修改這個檔案的紀錄，記在它現在的位置。
    pub(crate) fn note(&mut self, file: &Path, change: impl FnOnce(&mut RulesFile)) {
        let mut known = self.file(file).cloned().unwrap_or_default();
        change(&mut known);
        self.forget(file);
        self.guide_files.insert(real_file(file), known);
    }

    /// app 移除了檔案裡的這一段，和它有關的紀錄都不算數。
    pub(crate) fn forget(&mut self, file: &Path) {
        let file = real_file(file);
        self.guide_files.retain(|path, _| real_file(path) != file);
    }
}

/// 跟著連結找到真正的檔案；檔案還不存在時，是它會建立在哪裡。
pub(crate) fn real_file(path: &Path) -> PathBuf {
    let target = resolve_symlink_target(path);
    match (target.parent(), target.file_name()) {
        // 連結寫的大小寫可以和磁碟上的檔名不同。
        _ if target.exists() => real(&target),
        (Some(folder), Some(name)) => real(folder).join(name),
        _ => target,
    }
}

/// 前端看到的設定。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// 這次打開時設定檔讀不出來、以預設值開始：原本的內容留在哪裡。
    pub backup: Option<PathBuf>,
    pub notify: Notify,
    pub start_in: StartIn,
}

/// 設定檔。複製的是同一份的把手。
#[derive(Clone)]
pub struct SettingsFile(Arc<Inner>);

struct Inner {
    saved: Mutex<Saved<Settings>>,
    backup: Option<PathBuf>,
}

impl SettingsFile {
    pub fn open(folder: &Path) -> Self {
        let (saved, backup) = Saved::open(folder.join("settings.json"), "error.settingsUnreadable");
        SettingsFile(Arc::new(Inner { saved: Mutex::new(saved), backup }))
    }

    pub fn view(&self) -> View {
        let settings = self.read();
        View { backup: self.0.backup.clone(), notify: settings.notify, start_in: settings.start_in }
    }

    pub fn set_notify(&self, kind: NotifyKind, on: bool) -> Result<(), String> {
        self.change(|settings| match kind {
            NotifyKind::Waiting => settings.notify.waiting = on,
            NotifyKind::Done => settings.notify.done = on,
        })
    }

    pub fn set_start_in(&self, start_in: StartIn) -> Result<(), String> {
        self.change(|settings| settings.start_in = start_in)
    }

    /// 不知道使用者以前怎麼選：這次打開時檔案讀不出來，或現在讀不出來。這時不自動寫入任何東西。
    pub(crate) fn is_unknown(&self) -> bool {
        self.0.backup.is_some() || self.reload().is_err()
    }

    /// 重讀設定檔：開發版與安裝版共用它，另一邊可能剛改過。讀不出來時回傳原因，記得的內容不變。
    pub(crate) fn reload(&self) -> Result<(), String> {
        self.0.saved.lock().unwrap().reload()
    }

    /// 目前的設定；檔案讀不出來時是上次讀到的。
    pub(crate) fn read(&self) -> Settings {
        let _ = self.reload();
        self.0.saved.lock().unwrap().content().clone()
    }

    pub(crate) fn change<R>(&self, change: impl FnOnce(&mut Settings) -> R) -> Result<R, String> {
        self.0.saved.lock().unwrap().change(|settings| Ok(change(settings)))
    }
}

#[cfg(test)]
mod tests;
