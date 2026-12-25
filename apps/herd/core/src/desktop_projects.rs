//! Speclink Desktop 最近開啟過的本機專案，由它寫在自己設定資料夾裡的 `recent-projects.json`。
//! 沒有安裝 Desktop、讀不到、看不懂或是別的版本時都當成沒有，不說明原因。

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
struct Recent {
    version: u32,
    projects: Vec<PathBuf>,
}

/// `config_dir` 是 Speclink Herd 自己的設定資料夾；Speclink Desktop 的在同一層。
pub fn file_beside(config_dir: &Path) -> PathBuf {
    config_dir.with_file_name("app.speclink.desktop").join("recent-projects.json")
}

/// 最近開啟的在前。
pub fn read(file: &Path) -> Vec<PathBuf> {
    let recent = fs::read(file).ok().and_then(|bytes| serde_json::from_slice::<Recent>(&bytes).ok());
    recent.filter(|recent| recent.version == 1).map(|recent| recent.projects).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn the_file_is_in_the_config_folder_next_to_its_own() {
        let config = Path::new("config").join("app.speclink.herd");
        assert_eq!(file_beside(&config), Path::new("config").join("app.speclink.desktop").join("recent-projects.json"));
    }

    #[test]
    fn reads_the_folders_in_the_order_they_were_written() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("recent-projects.json");
        assert_eq!(read(&file), paths(&[]), "還沒有這個檔案");
        fs::write(&file, r#"{ "version": 1, "projects": ["/work/infra", "/work/mobile-app"] }"#).unwrap();
        assert_eq!(read(&file), paths(&["/work/infra", "/work/mobile-app"]));
        fs::write(&file, r#"{ "version": 1, "projects": [] }"#).unwrap();
        assert_eq!(read(&file), paths(&[]), "在 Desktop 移除之後");
    }

    #[test]
    fn anything_it_does_not_understand_counts_as_none() {
        for content in [
            "",
            "{",
            "[]",
            r#"{ "projects": ["/work/infra"] }"#,
            r#"{ "version": 2, "projects": ["/work/infra"] }"#,
            r#"{ "version": 1, "projects": [{ "path": "/work/infra" }] }"#,
            r#"{ "version": 1 }"#,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("recent-projects.json");
            fs::write(&file, content).unwrap();
            assert_eq!(read(&file), paths(&[]), "{content}");
        }
    }
}
