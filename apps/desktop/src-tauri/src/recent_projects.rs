//! 最近開啟的本機資料夾，寫成 app 設定資料夾裡的 `recent-projects.json` 給 Speclink Herd 讀。
//! 只是副本：清單的來源在前端的 localStorage，這個 app 不從這裡讀回來。

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use speclink_core::util::write_file;

pub fn file_in(config_dir: &Path) -> PathBuf {
    config_dir.join("recent-projects.json")
}

/// 寫出這些資料夾，順序不變；內容和檔案裡的相同時不重寫。
pub fn save(file: &Path, folders: &[String]) -> Result<(), String> {
    let content = json!({ "version": 1, "projects": folders });
    let current = std::fs::read(file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    if current.as_ref() == Some(&content) {
        return Ok(());
    }
    write_file(file, &format!("{content:#}\n")).map_err(|e| format!("無法寫入 {}：{e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn read(file: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    #[test]
    fn writes_only_the_version_and_the_folders_in_the_given_order() {
        let config = tempfile::tempdir().unwrap();
        // 第一次打開時設定資料夾可能還不存在。
        let file = file_in(&config.path().join("app.speclink.desktop"));
        save(&file, &folders(&["/work/infra", "/work/mobile-app"])).unwrap();
        assert_eq!(read(&file), json!({ "version": 1, "projects": ["/work/infra", "/work/mobile-app"] }));
        save(&file, &folders(&["/work/mobile-app"])).unwrap();
        assert_eq!(read(&file), json!({ "version": 1, "projects": ["/work/mobile-app"] }));
        let names: Vec<_> = std::fs::read_dir(file.parent().unwrap()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, ["recent-projects.json"], "沒有留下暫存檔");
    }

    #[test]
    fn leaves_the_file_alone_when_nothing_changed() {
        let config = tempfile::tempdir().unwrap();
        let file = file_in(config.path());
        save(&file, &folders(&["/work/infra"])).unwrap();
        let long_ago = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(long_ago).unwrap();
        save(&file, &folders(&["/work/infra"])).unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), long_ago);
        save(&file, &[]).unwrap();
        assert_eq!(read(&file), json!({ "version": 1, "projects": [] }));
    }

    #[test]
    fn reports_why_it_could_not_be_written() {
        let config = tempfile::tempdir().unwrap();
        // 設定資料夾的位置上是一個檔案：寫不進去。
        let blocked = config.path().join("app.speclink.desktop");
        std::fs::write(&blocked, "").unwrap();
        assert!(save(&file_in(&blocked), &folders(&["/work/infra"])).is_err());
        assert!(blocked.is_file());
    }
}
