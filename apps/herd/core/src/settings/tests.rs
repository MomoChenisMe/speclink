use std::fs;

use serde_json::{json, Value};

use super::*;

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn saved(folder: &Path) -> Value {
    serde_json::from_slice(&fs::read(folder.join("settings.json")).unwrap()).unwrap()
}

/// 記下使用者打開了這種 agent。
fn turn_on(settings: &SettingsFile, agent: &str) -> Result<(), String> {
    settings.change(|settings| settings.guide.entry(agent.to_string()).or_default().enabled = true)
}

fn chosen(settings: &SettingsFile) -> Vec<String> {
    settings.read().guide.into_keys().collect()
}

#[test]
fn the_first_time_everything_has_its_default_and_no_file_is_written() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view(), View { backup: None });
    assert_eq!(settings.read(), Settings::default());
    assert!(!folder.path().join("settings.json").exists());
}

#[test]
fn choices_are_saved_in_the_agreed_format_and_survive_a_restart() {
    let folder = folder();
    let inside = folder.path().join("還沒建立");
    let settings = SettingsFile::open(&inside);
    let path = "/home/me/.claude/CLAUDE.md";
    settings.change(|settings| settings.agree("claude", Path::new(path), |file| file.seen = true)).unwrap();
    let file = json!({ "agents": ["claude"], "seen": true, "createdFile": false, "skipVersion": null, "backup": null });
    let expected = json!({
        "version": 1,
        "guide": { "claude": { "enabled": true } },
        "guideFiles": { path: file },
    });
    assert_eq!(saved(&inside), expected);
    let reopened = SettingsFile::open(&inside);
    assert_eq!(reopened.view(), View { backup: None });
    assert_eq!(reopened.read(), settings.read());
}

/// 之後的版本會多出別的欄位，之前的版本會少。
#[test]
fn missing_and_unknown_fields_are_not_a_broken_file() {
    let folder = folder();
    let file = json!({ "version": 1, "agents": { "default": "claude" }, "guide": { "gemini": { "enabled": true } } });
    fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view(), View { backup: None });
    assert_eq!(settings.read().guide["gemini"], Choice { enabled: true });
}

/// 開發版與安裝版共用同一個檔案，較舊的那一個保存時不能弄丟較新的那一個寫的欄位。
#[test]
fn fields_from_a_newer_version_survive_a_save() {
    let folder = folder();
    let mut file = json!({
        "version": 1,
        "agents": { "default": "claude" },
        "guide": { "claude": { "enabled": true, "later": [1, 2] } },
        "guideFiles": {},
    });
    fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    settings.change(|settings| settings.guide.get_mut("claude").unwrap().enabled = false).unwrap();
    file["guide"]["claude"]["enabled"] = json!(false);
    assert_eq!(saved(folder.path()), file);
    // 看得懂的內容仍然可以移除。
    settings.change(|settings| settings.guide.clear()).unwrap();
    assert_eq!(saved(folder.path()), json!({ "version": 1, "agents": { "default": "claude" }, "guide": {}, "guideFiles": {} }));
}

#[test]
fn a_broken_file_is_backed_up_and_reported() {
    for broken in ["{ not json", r#"{ "version": 2 }"#, r#"{ "version": 1, "guide": { "claude": 1 } }"#] {
        let folder = folder();
        let file = folder.path().join("settings.json");
        fs::write(&file, broken).unwrap();
        let settings = SettingsFile::open(folder.path());
        let backup = folder.path().join("settings.json.bak");
        assert_eq!(settings.view(), View { backup: Some(backup.clone()) }, "{broken}");
        assert_eq!(fs::read_to_string(backup).unwrap(), broken);
        // 之後照常可以保存。
        turn_on(&settings, "claude").unwrap();
        assert_eq!(saved(folder.path())["guide"]["claude"]["enabled"], true);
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
    assert_eq!(settings.reload(), Err("error.settingsUnreadable".to_string()));
    assert_eq!(turn_on(&settings, "claude"), Err("error.settingsUnreadable".to_string()));
    assert_eq!(settings.read(), Settings::default());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ not json");
}

#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_settings_as_they_were() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    turn_on(&settings, "claude").unwrap();
    // 檔案換成資料夾之後，讀不到也寫不進去。
    let file = folder.path().join("settings.json");
    let aside = folder.path().join("aside.json");
    fs::rename(&file, &aside).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(turn_on(&settings, "codex").is_err());
    assert_eq!(chosen(&settings), ["claude"]);
    fs::remove_dir(&file).unwrap();
    fs::rename(&aside, &file).unwrap();
    assert_eq!(chosen(&settings), ["claude"]);
}

#[test]
fn two_apps_on_the_same_file_keep_each_others_changes() {
    let folder = folder();
    let (installed, dev) = (SettingsFile::open(folder.path()), SettingsFile::open(folder.path()));
    turn_on(&installed, "claude").unwrap();
    turn_on(&dev, "codex").unwrap();
    assert_eq!(chosen(&installed), ["claude", "codex"], "另一邊選過的也看得到");
}

/// 使用者把檔案搬進 dotfiles、原處改成連結，或從連結過來的資料夾找到它，仍是同一個檔案。
#[cfg(unix)]
#[test]
fn a_rules_file_is_recognized_through_links() {
    let folder = folder();
    let (rules, moved) = (folder.path().join("CLAUDE.md"), folder.path().join("dotfiles.md"));
    let linked = folder.path().join("linked");
    std::os::unix::fs::symlink(folder.path(), &linked).unwrap();
    let mut settings = Settings::default();
    settings.note(&linked.join("CLAUDE.md"), |file| file.seen = true);
    assert!(settings.file(&rules).is_some(), "檔案還不存在時也認得");
    fs::write(&rules, "x").unwrap();
    assert!(settings.file(&rules).is_some(), "檔案建立之後仍是同一個");
    fs::rename(&rules, &moved).unwrap();
    std::os::unix::fs::symlink("dotfiles.md", &rules).unwrap();
    settings.note(&moved, |file| file.skip_version = Some(2));
    for path in [&rules, &moved] {
        assert_eq!(settings.file(path), Some(&RulesFile { seen: true, skip_version: Some(2), ..RulesFile::default() }));
    }
    settings.forget(&moved);
    assert_eq!(settings.guide_files.len(), 0);
}

/// 換走的 agent 仍算在用；都不用了，只留下檔案是不是 app 建立的。
#[test]
fn a_file_is_remembered_as_long_as_an_agent_uses_it() {
    let folder = folder();
    let (mine, created) = (folder.path().join("mine.md"), folder.path().join("created.md"));
    let mut settings = Settings::default();
    for agent in ["claude", "codex"] {
        settings.agree(agent, &mine, |file| file.skip_version = Some(2));
        settings.agree(agent, &created, |file| (file.skip_version, file.created_file) = (Some(2), true));
    }
    settings.turn_off("claude");
    for path in [&mine, &created] {
        let file = settings.file(path).unwrap();
        assert_eq!((&file.agents, file.skip_version), (&["codex".to_string()].into(), Some(2)));
    }
    settings.turn_off("codex");
    assert_eq!(settings.file(&mine), None);
    assert_eq!(settings.file(&created), Some(&RulesFile { created_file: true, ..RulesFile::default() }));
    assert_eq!(settings.guide, ["claude", "codex"].map(|agent| (agent.to_string(), Choice { enabled: false })).into());
}

/// 改成連到另一個有自己紀錄的檔案：看那個檔案的，原本位置的紀錄從此不算。
#[cfg(unix)]
#[test]
fn a_path_linked_to_another_file_takes_the_record_of_that_file() {
    let folder = folder();
    let (own, other) = (folder.path().join("own.md"), folder.path().join("other.md"));
    let mut settings = Settings::default();
    for (path, version) in [(&own, Some(2)), (&other, None)] {
        fs::write(path, "x").unwrap();
        settings.note(path, |file| (file.seen, file.skip_version) = (true, version));
    }
    fs::remove_file(&own).unwrap();
    std::os::unix::fs::symlink(&other, &own).unwrap();
    assert_eq!(settings.file(&own).unwrap().skip_version, None);
    settings.note(&own, |file| file.created_file = true);
    fs::remove_file(&own).unwrap();
    fs::write(&own, "x").unwrap();
    assert_eq!(settings.file(&own), None, "又是自己的檔案時，重新開始");
}
