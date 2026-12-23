use std::fs;

use serde_json::{json, Value};

use super::*;

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn saved(folder: &Path) -> Value {
    serde_json::from_slice(&fs::read(folder.join("settings.json")).unwrap()).unwrap()
}

/// 使用者對 Claude Code 選過的內容。
fn choose_claude(settings: &SettingsFile) -> Result<(), String> {
    settings.change(|settings| {
        let choice = Choice { enabled: true, written: Some(1), created_file: false, skip_version: None };
        settings.guide.insert("claude".to_string(), choice);
    })
}

#[test]
fn the_first_time_everything_has_its_default_and_no_file_is_written() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view(), View { appearance: Appearance::System, backup: None });
    assert_eq!(settings.read(), Settings::default());
    assert!(!folder.path().join("settings.json").exists());
}

#[test]
fn choices_are_saved_in_the_agreed_format_and_survive_a_restart() {
    let folder = folder();
    let inside = folder.path().join("還沒建立");
    let settings = SettingsFile::open(&inside);
    settings.set_appearance(Appearance::Light).unwrap();
    choose_claude(&settings).unwrap();
    assert_eq!(
        saved(&inside),
        json!({
            "version": 1,
            "appearance": "light",
            "guide": { "claude": { "enabled": true, "written": 1, "createdFile": false, "skipVersion": null } },
        })
    );
    let reopened = SettingsFile::open(&inside);
    assert_eq!(reopened.view(), View { appearance: Appearance::Light, backup: None });
    assert_eq!(reopened.read(), settings.read());
}

/// 之後的版本會多出別的欄位，之前的版本會少。
#[test]
fn missing_and_unknown_fields_are_not_a_broken_file() {
    let folder = folder();
    let file = json!({ "version": 1, "agents": { "default": "claude" }, "guide": { "gemini": { "enabled": true } } });
    fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view(), View { appearance: Appearance::System, backup: None });
    assert_eq!(settings.read().guide["gemini"], Choice { enabled: true, ..Choice::default() });
}

#[test]
fn a_broken_file_is_backed_up_and_reported() {
    for broken in ["{ not json", r#"{ "version": 2 }"#, r#"{ "version": 1, "appearance": "sepia" }"#] {
        let folder = folder();
        let file = folder.path().join("settings.json");
        fs::write(&file, broken).unwrap();
        let settings = SettingsFile::open(folder.path());
        let backup = folder.path().join("settings.json.bak");
        assert_eq!(settings.view(), View { appearance: Appearance::System, backup: Some(backup.clone()) }, "{broken}");
        assert_eq!(fs::read_to_string(backup).unwrap(), broken);
        // 之後照常可以保存。
        settings.set_appearance(Appearance::Dark).unwrap();
        assert_eq!(saved(folder.path())["appearance"], "dark");
    }
}

#[test]
fn a_broken_file_that_cannot_be_moved_is_never_overwritten() {
    let folder = folder();
    let file = folder.path().join("settings.json");
    fs::write(&file, "{ not json").unwrap();
    fs::create_dir_all(folder.path().join("settings.json.bak/占住備份的位置")).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view().backup, Some(file.clone()));
    assert_eq!(settings.set_appearance(Appearance::Dark), Err("error.settingsUnreadable".to_string()));
    assert_eq!(settings.view().appearance, Appearance::System);
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ not json");
}

#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_settings_as_they_were() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    settings.set_appearance(Appearance::Light).unwrap();
    // 檔案換成資料夾之後，讀不到也寫不進去。
    let file = folder.path().join("settings.json");
    let aside = folder.path().join("aside.json");
    fs::rename(&file, &aside).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(settings.set_appearance(Appearance::Dark).is_err());
    assert!(choose_claude(&settings).is_err());
    assert_eq!(settings.view().appearance, Appearance::Light);
    fs::remove_dir(&file).unwrap();
    fs::rename(&aside, &file).unwrap();
    assert_eq!(saved(folder.path())["appearance"], "light");
}

#[test]
fn two_apps_on_the_same_file_keep_each_others_changes() {
    let folder = folder();
    let (installed, dev) = (SettingsFile::open(folder.path()), SettingsFile::open(folder.path()));
    installed.set_appearance(Appearance::Light).unwrap();
    choose_claude(&dev).unwrap();
    assert_eq!(saved(folder.path())["appearance"], "light");
    assert!(installed.read().guide.contains_key("claude"), "另一邊選過的也看得到");
}
