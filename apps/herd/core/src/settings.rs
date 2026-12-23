//! app 自己的設定，存在 app 設定資料夾的 `settings.json`。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::saved::Saved;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Appearance {
    /// 跟隨系統。
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub appearance: Appearance,
    /// 使用者對每種 agent 的「Herdr 用法」選過什麼；沒有的就是還沒選過。
    pub guide: BTreeMap<String, Choice>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Choice {
    pub enabled: bool,
    /// 規則檔裡最後一次看到的版本；還沒寫成功過時是 `None`。
    pub written: Option<u32>,
    /// 規則檔是 app 建立的。
    pub created_file: bool,
    /// 使用者還原或保留自己的內容時略過的版本。
    pub skip_version: Option<u32>,
}

/// 前端看到的設定。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    pub appearance: Appearance,
    /// 這次打開時設定檔讀不出來、以預設值開始：原本的內容留在哪裡。
    pub backup: Option<PathBuf>,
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
        View { appearance: self.read().appearance, backup: self.0.backup.clone() }
    }

    pub fn set_appearance(&self, appearance: Appearance) -> Result<(), String> {
        self.change(|settings| settings.appearance = appearance)
    }

    /// 目前的設定。開發版與安裝版共用同一個檔案，所以先重讀；讀不出來時用記得的內容。
    pub(crate) fn read(&self) -> Settings {
        let mut saved = self.0.saved.lock().unwrap();
        let _ = saved.change(|_| Ok(()));
        saved.content().clone()
    }

    pub(crate) fn change<R>(&self, change: impl FnOnce(&mut Settings) -> R) -> Result<R, String> {
        self.0.saved.lock().unwrap().change(|settings| Ok(change(settings)))
    }
}

#[cfg(test)]
mod tests;
