//! app 設定資料夾裡的 JSON 檔（`projects.json`、`settings.json`）：讀出、保存，內容壞掉時備份。

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use speclink_core::util::write_file;

/// 檔案的格式版本。
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Versioned<T> {
    version: u32,
    #[serde(flatten)]
    content: T,
}

#[derive(Debug)]
pub struct Saved<T> {
    file: PathBuf,
    /// 檔案讀不出來時的說明，是介面字典的鍵。
    unreadable: &'static str,
    content: T,
}

impl<T: Clone + Default + PartialEq + Serialize + DeserializeOwned> Saved<T> {
    /// 讀出保存的內容。讀不出來時以預設值開始，第二個值是原本的內容留在哪裡：
    /// 看不懂的改名成 `.bak`，讀不到的留在原處。
    pub fn open(file: PathBuf, unreadable: &'static str) -> (Self, Option<PathBuf>) {
        let error = match load(&file) {
            Ok(content) => return (Saved { file, unreadable, content }, None),
            Err(error) => error.kind(),
        };
        let kept = (error != ErrorKind::NotFound).then(|| {
            let backup = beside(&file, ".bak");
            // 讀不到不等於壞掉，檔案留在原處；留著的原檔由 `current` 擋住，不會被之後的保存蓋掉。
            let moved = error == ErrorKind::InvalidData && fs::rename(&file, &backup).is_ok();
            if moved { backup } else { file.clone() }
        });
        (Saved { file, unreadable, content: T::default() }, kept)
    }

    pub fn content(&self) -> &T {
        &self.content
    }

    /// 修改並保存。寫入失敗，或 `change` 回傳錯誤時，記憶體與檔案裡的內容都不變。
    pub fn change<R>(&mut self, change: impl FnOnce(&mut T) -> Result<R, String>) -> Result<R, String> {
        let current = self.current()?;
        let mut content = current.clone();
        let done = change(&mut content)?;
        if content != current {
            let saved = Versioned { version: VERSION, content: &content };
            let text = serde_json::to_string_pretty(&saved).map_err(|error| error.to_string())?;
            write_file(&self.file, &text).map_err(|error| error.to_string())?;
        }
        self.content = content;
        Ok(done)
    }

    /// 修改之前重讀檔案：開發版與安裝版共用它，另一邊可能剛改過。讀不出來時不往下做，免得蓋掉原本的內容。
    fn current(&self) -> Result<T, String> {
        match load(&self.file) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(self.content.clone()),
            loaded => loaded.map_err(|_| self.unreadable.to_string()),
        }
    }
}

/// 檔案現在的內容。讀得到但看不懂時，錯誤的種類是 `InvalidData`。
fn load<T: DeserializeOwned>(file: &Path) -> io::Result<T> {
    let saved: Option<Versioned<T>> = serde_json::from_slice(&fs::read(file)?).ok();
    let saved = saved.filter(|saved| saved.version == VERSION).ok_or(ErrorKind::InvalidData)?;
    Ok(saved.content)
}

/// 同一個資料夾裡、檔名後面多一段的檔案。
fn beside(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}
