use std::fs;

use serde_json::{json, Value};

use super::*;
use crate::agents::Installed;
use AgentKind::{Claude, Codex, Pi};

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn saved(folder: &Path) -> Value {
    serde_json::from_slice(&fs::read(folder.join("settings.json")).unwrap()).unwrap()
}

/// 還沒檢查過 herdr-core 的新版時，檔案裡的樣子。
fn never_checked() -> Value {
    json!({ "checkedAt": 0, "version": null, "generation": null, "notes": null, "skipped": null })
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
    assert_eq!(settings.view().backup, None);
    assert_eq!(settings.read(), Settings::default());
    assert!(!folder.path().join("settings.json").exists());
}

#[test]
fn choices_are_saved_in_the_agreed_format_and_survive_a_restart() {
    let folder = folder();
    let inside = folder.path().join("還沒建立");
    let settings = SettingsFile::open(&inside);
    let path = Path::new("/home/me/.claude").join("CLAUDE.md");
    settings.change(|settings| settings.agree("claude", &path, |file| file.seen = true)).unwrap();
    let file = json!({ "agents": ["claude"], "seen": true, "createdFile": false, "skipVersion": null, "backup": null });
    let expected = json!({
        "version": 1,
        "guide": { "claude": { "enabled": true } },
        "guideFiles": { path.display().to_string(): file },
        "agents": { "default": "claude", "hidden": [], "custom": [], "models": {} },
        "coreUpdate": never_checked(),
        "notify": { "waiting": true, "done": true },
        "startIn": "ask",
    });
    assert_eq!(saved(&inside), expected);
    let reopened = SettingsFile::open(&inside);
    assert_eq!(reopened.view().backup, None);
    assert_eq!(reopened.read(), settings.read());
}

/// 之後的版本會多出別的欄位，之前的版本會少。
#[test]
fn missing_and_unknown_fields_are_not_a_broken_file() {
    let folder = folder();
    let file = json!({ "version": 1, "later": { "default": "claude" }, "guide": { "gemini": { "enabled": true } } });
    fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view().backup, None);
    assert_eq!(settings.read().guide["gemini"], Choice { enabled: true });
}

/// 檢查的紀錄只是方便，讀不懂時當成還沒檢查過，其他設定照舊。
#[test]
fn an_unreadable_check_does_not_reset_the_other_settings() {
    for broken in [json!(null), json!("0.1.24"), json!({ "checkedAt": -1 }), json!({ "checkedAt": 5, "version": 24 })] {
        let folder = folder();
        let file = json!({ "version": 1, "guide": { "claude": { "enabled": true } }, "coreUpdate": broken });
        fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
        let settings = SettingsFile::open(folder.path());
        assert_eq!(settings.view().backup, None, "{broken}");
        assert_eq!(settings.read().core_update, CoreUpdate::default(), "{broken}");
        assert_eq!(settings.read().guide["claude"], Choice { enabled: true }, "{broken}");
        // 之後的檢查照常存得進去。
        let found = CoreUpdate { checked_at: 7, version: Some("0.1.24".into()), ..CoreUpdate::default() };
        settings.change(|settings| settings.core_update = found.clone()).unwrap();
        assert_eq!(SettingsFile::open(folder.path()).read().core_update, found, "{broken}");
    }
}

#[test]
fn where_to_start_is_asked_until_the_user_chooses() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    let shown = json!({ "backup": null, "notify": { "waiting": true, "done": true }, "startIn": "ask" });
    assert_eq!(serde_json::to_value(settings.view()).unwrap(), shown);
    turn_on(&settings, "claude").unwrap();
    for (choice, text) in [(StartIn::Worktree, "worktree"), (StartIn::Main, "main"), (StartIn::Ask, "ask")] {
        settings.set_start_in(choice).unwrap();
        assert_eq!(settings.view().start_in, choice);
        assert_eq!(saved(folder.path())["startIn"], text);
        let reopened = SettingsFile::open(folder.path());
        assert_eq!(reopened.view().start_in, choice);
        assert_eq!(reopened.read().guide["claude"], Choice { enabled: true });
    }
}

/// 沒有這個欄位，或是較新的版本才有的選項時，照預設詢問，其他設定照舊。
#[test]
fn an_unknown_place_to_start_is_asked_about() {
    for unknown in [None, Some(json!(null)), Some(json!("elsewhere")), Some(json!(1)), Some(json!({ "main": true }))] {
        let folder = folder();
        let mut file = json!({ "version": 1, "guide": { "claude": { "enabled": true } } });
        if let Some(unknown) = &unknown {
            file["startIn"] = unknown.clone();
        }
        fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
        let settings = SettingsFile::open(folder.path());
        assert_eq!(settings.view().start_in, StartIn::Ask, "{unknown:?}");
        assert_eq!(settings.view().backup, None, "{unknown:?}");
        assert_eq!(settings.read().guide["claude"], Choice { enabled: true }, "{unknown:?}");
    }
}

/// 開發版與安裝版共用同一個檔案，較舊的那一個保存時不能弄丟較新的那一個寫的欄位。
#[test]
fn fields_from_a_newer_version_survive_a_save() {
    let folder = folder();
    let mut file = json!({
        "version": 1,
        "later": { "default": "claude" },
        "guide": { "claude": { "enabled": true, "later": [1, 2] } },
        "guideFiles": {},
        "agents": { "default": "claude", "hidden": [], "custom": [], "models": {}, "later": true },
        "coreUpdate": never_checked(),
        "notify": { "waiting": true, "done": true },
        "startIn": "main",
    });
    file["coreUpdate"]["later"] = json!(true);
    fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    settings.change(|settings| settings.guide.get_mut("claude").unwrap().enabled = false).unwrap();
    file["guide"]["claude"]["enabled"] = json!(false);
    assert_eq!(saved(folder.path()), file);
    // 看得懂的內容仍然可以移除。
    settings.change(|settings| settings.guide.clear()).unwrap();
    file["guide"] = json!({});
    assert_eq!(saved(folder.path()), file);
}

#[test]
fn a_broken_file_is_backed_up_and_reported() {
    for broken in ["{ not json", r#"{ "version": 2 }"#, r#"{ "version": 1, "guide": { "claude": 1 } }"#] {
        let folder = folder();
        let file = folder.path().join("settings.json");
        fs::write(&file, broken).unwrap();
        let settings = SettingsFile::open(folder.path());
        let backup = folder.path().join("settings.json.bak");
        assert_eq!(settings.view().backup, Some(backup.clone()), "{broken}");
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

/// 裝了這幾種 agent 的電腦。
fn installed(kinds: &[AgentKind]) -> Agents {
    let installed = kinds.iter().map(|&kind| Installed { kind, rules: PathBuf::new() }).collect();
    Agents { installed, certain: true, path: Vec::new() }
}

fn hidden(ids: &[&str]) -> AgentChoices {
    AgentChoices { hidden: ids.iter().map(|id| id.to_string()).collect(), ..AgentChoices::default() }
}

#[test]
fn settings_from_before_agents_could_be_chosen_open_claude_code() {
    let folder = folder();
    fs::write(folder.path().join("settings.json"), json!({ "version": 1, "guide": {} }).to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view().backup, None);
    let choices = settings.read().agents;
    assert_eq!(choices, AgentChoices { default: "claude".to_string(), ..hidden(&[]) });
}

#[test]
fn the_button_opens_the_default_or_the_first_one_that_is_installed_and_not_hidden() {
    let own = |choices: AgentChoices| {
        let custom = vec![CustomAgent { id: "own".into(), name: "審查員".into(), command: "claude --model opus".into() }];
        AgentChoices { custom, ..choices }
    };
    let by_default = |id: &str, choices: AgentChoices| AgentChoices { default: id.to_string(), ..choices };
    let cases = [
        (hidden(&[]), vec![Claude, Codex], Some("claude")),
        (by_default("codex", hidden(&[])), vec![Claude, Codex], Some("codex")),
        // 預設的沒有安裝。
        (hidden(&[]), vec![Codex, Pi], Some("codex")),
        (hidden(&["codex"]), vec![Codex, Pi], Some("pi")),
        (hidden(&["codex", "pi"]), vec![Codex, Pi], None),
        (hidden(&[]), vec![], None),
        // 自己加的不必安裝，排在找到的後面。
        (by_default("own", own(hidden(&[]))), vec![Claude], Some("own")),
        (own(hidden(&[])), vec![Pi], Some("pi")),
        (own(hidden(&[])), vec![], Some("own")),
        // 預設的已經不在了。
        (by_default("gone", hidden(&[])), vec![Pi], Some("pi")),
    ];
    for (choices, kinds, expected) in cases {
        assert_eq!(choices.opens(&installed(&kinds)).as_deref(), expected, "{choices:?} {kinds:?}");
    }
}

#[test]
fn any_agent_that_is_known_can_be_the_default() {
    let mut choices = hidden(&["codex"]);
    assert_eq!(choices.set_default("codex"), Ok(()));
    // 預設的一定在選單上。
    assert_eq!(choices, AgentChoices { default: "codex".into(), ..hidden(&[]) });
    for unknown in ["", "terminal", "someone"] {
        assert_eq!(choices.set_default(unknown), Err("error.unknownAgent".to_string()));
    }
    assert_eq!(choices.default, "codex");
}

#[test]
fn an_agent_can_leave_the_menu_and_come_back_unless_it_is_the_default() {
    let mut choices = hidden(&[]);
    let both = installed(&[Claude, Pi]);
    assert_eq!(choices.hide(Pi, true, &both), Ok(()));
    assert_eq!(choices, hidden(&["pi"]));
    assert_eq!(choices.hide(Pi, false, &both), Ok(()));
    assert_eq!(choices, hidden(&[]));

    assert_eq!(choices.hide(Claude, true, &both), Err("error.defaultStays".to_string()));
    // 預設的沒有安裝時，實際會開的那一個也不能拿掉。
    assert_eq!(choices.hide(Pi, true, &installed(&[Pi])), Err("error.defaultStays".to_string()));
    assert_eq!(choices, hidden(&[]));
}

#[test]
fn an_own_agent_needs_a_name_and_a_command() {
    let mut choices = hidden(&[]);
    for (name, command, reason) in [("審查員", "  ", "error.commandRequired"), (" ", "claude", "error.nameRequired")] {
        assert_eq!(choices.add(name, command), Err(reason.to_string()));
    }
    assert_eq!(choices, hidden(&[]));

    choices.add(" 審查員 ", " claude --model opus ").unwrap();
    choices.add("審查員", "codex").unwrap();
    let [first, second] = &choices.custom[..] else { panic!("{choices:?}") };
    assert_eq!((&*first.name, &*first.command), ("審查員", "claude --model opus"));
    assert_ne!(first.id, second.id);

    let id = first.id.clone();
    choices.set_default(&id).unwrap();
    // 不是預設的時候可以拿掉；移除後它又成為預設，要回到選單上。
    choices.hide(Claude, true, &installed(&[Claude])).unwrap();
    choices.remove(&id);
    assert_eq!(choices.custom.len(), 1);
    assert_eq!((&*choices.default, choices.hidden.len()), ("claude", 0));
}

/// 從沒有通知設定的版本更新上來，或只寫了其中一項。
#[test]
fn both_kinds_of_notifications_are_on_until_they_are_turned_off() {
    for (saved, expected) in [
        (json!({ "version": 1 }), Notify { waiting: true, done: true }),
        (json!({ "version": 1, "notify": {} }), Notify { waiting: true, done: true }),
        (json!({ "version": 1, "notify": { "done": false } }), Notify { waiting: true, done: false }),
        (json!({ "version": 1, "notify": { "waiting": false } }), Notify { waiting: false, done: true }),
    ] {
        let folder = folder();
        fs::write(folder.path().join("settings.json"), saved.to_string()).unwrap();
        let view = SettingsFile::open(folder.path()).view();
        assert_eq!(view, View { backup: None, notify: expected, start_in: StartIn::Ask }, "{saved}");
    }
}

#[test]
fn turning_off_one_kind_is_kept_and_changes_nothing_else() {
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    turn_on(&settings, "claude").unwrap();
    let mut file = saved(folder.path());
    for (kind, on, expected) in [
        (NotifyKind::Done, false, json!({ "waiting": true, "done": false })),
        (NotifyKind::Waiting, false, json!({ "waiting": false, "done": false })),
        (NotifyKind::Done, true, json!({ "waiting": false, "done": true })),
    ] {
        settings.set_notify(kind, on).unwrap();
        file["notify"] = expected;
        assert_eq!(saved(folder.path()), file);
        assert_eq!(SettingsFile::open(folder.path()).view(), settings.view(), "重開之後");
    }
}

/// 檔案讀得到，但是寫不進去。
#[cfg(unix)]
#[test]
fn a_notification_choice_that_cannot_be_saved_is_not_taken() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder();
    let settings = SettingsFile::open(folder.path());
    settings.set_notify(NotifyKind::Done, false).unwrap();
    let allow = |file, inside| {
        let mode = fs::Permissions::from_mode;
        fs::set_permissions(folder.path().join("settings.json"), mode(file)).unwrap();
        fs::set_permissions(folder.path(), mode(inside)).unwrap();
    };
    allow(0o444, 0o555);
    let refused = settings.set_notify(NotifyKind::Waiting, false);
    // 直接看記得的內容：`view` 會重讀檔案。
    let kept = settings.0.saved.lock().unwrap().content().notify;
    allow(0o644, 0o755);
    assert!(refused.is_err());
    let expected = Notify { waiting: true, done: false };
    assert_eq!([kept, settings.view().notify], [expected; 2]);
}

/// 一個讀不懂的通知開關，不能讓其他設定跟著回到預設值。
#[test]
fn unreadable_notification_choices_do_not_reset_the_other_settings() {
    for broken in [json!(null), json!(true), json!({ "waiting": "yes", "done": false })] {
        let folder = folder();
        let file = json!({ "version": 1, "guide": { "claude": { "enabled": true } }, "notify": broken });
        fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
        let settings = SettingsFile::open(folder.path());
        assert_eq!(settings.view(), View { backup: None, notify: Notify::default(), start_in: StartIn::Ask }, "{broken}");
        assert_eq!(settings.read().guide["claude"], Choice { enabled: true }, "{broken}");
        // 之後的選擇照常存得進去。
        settings.set_notify(NotifyKind::Done, false).unwrap();
        let expected = Notify { waiting: true, done: false };
        assert_eq!(SettingsFile::open(folder.path()).view().notify, expected, "{broken}");
    }
}

/// 前端送來的兩種代號。
#[test]
fn the_kinds_have_the_names_the_window_sends() {
    let kind = |name: &str| serde_json::from_value::<NotifyKind>(json!(name)).ok();
    assert_eq!([kind("waiting"), kind("done"), kind("error")], [Some(NotifyKind::Waiting), Some(NotifyKind::Done), None]);
}
