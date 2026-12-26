use std::fs;
use std::time::Duration;

use serde_json::{json, Value};

use super::*;
use crate::agents::{Agents, Environment, Installed, Search};
use crate::guide::LineKind;
use crate::link::ConnectionState;

const V1: Edition = Edition { version: 1, files: &[("SKILL.md", "# 統籌\n第一條\n"), ("messages/rules.md", "規則\n")] };
const V2: Edition = Edition {
    version: 2,
    files: &[("SKILL.md", "# 統籌\n第一條\n第二條\n"), ("messages/rules.md", "規則\n"), ("messages/new.md", "新的\n")],
};
const V3: Edition = Edition { version: 3, files: &[("SKILL.md", "# 統籌\n只剩一條\n")] };

/// 一台假的電腦：暫存的家目錄與 app 設定資料夾，裝了 Claude Code。
struct Computer {
    dir: tempfile::TempDir,
}

impl Computer {
    fn new() -> Self {
        Computer { dir: tempfile::tempdir().unwrap() }
    }

    /// Claude Code 的設定資料夾。
    fn config(&self) -> PathBuf {
        self.dir.path().join("home").join(".claude")
    }

    fn skills(&self) -> PathBuf {
        self.config().join("skills")
    }

    fn folder(&self) -> PathBuf {
        self.skills().join("herdr-speclink-lead")
    }

    fn settings(&self) -> SettingsFile {
        SettingsFile::open(&self.dir.path().join("settings"))
    }

    /// `kinds` 是裝了的 agent，Claude Code 的設定資料夾在 `config`。
    fn open_with(&self, edition: Edition, kinds: &[AgentKind], config: &Path, certain: bool) -> LeadSkill {
        let search = Search { home: None, shell: None, timeout: Duration::ZERO, fallback: Environment::default() };
        let agents = Finder::new(search);
        let installed = kinds.iter().map(|&kind| Installed { kind, rules: config.join("CLAUDE.md") }).collect();
        agents.knows(Agents { installed, certain, path: Vec::new() });
        LeadSkill::open(edition, agents, self.settings())
    }

    /// 打開一次帶著這一版的 app。
    fn open(&self, edition: Edition) -> LeadSkill {
        self.open_with(edition, &[AgentKind::Claude], &self.config(), true)
    }

    fn status(&self, edition: Edition) -> Status {
        self.open(edition).status().unwrap()
    }

    fn state(&self, edition: Edition) -> (State, bool) {
        let Status { state, is_ours, .. } = self.status(edition);
        (state, is_ours)
    }

    /// 不經過 app 放好的檔案，例如用安裝腳本。
    fn copy(&self, edition: Edition) {
        for (name, text) in edition.files {
            self.write(name, text);
        }
    }

    fn write(&self, name: &str, text: impl AsRef<[u8]>) {
        let file = self.folder().join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// 資料夾裡有哪些檔案。
    fn files(&self) -> Files {
        read_files(&self.folder()).unwrap()
    }

    /// `skills` 裡有哪些資料夾，包括以 `.` 開頭的。
    fn all_skills(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.skills())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn record(&self) -> Option<SkillRecord> {
        self.settings().read().lead_skill
    }

    /// 打開帶著這一版的 app 並連上 herdr-core，回傳更新了哪裡。
    fn launch(&self, edition: Edition) -> Option<PathBuf> {
        self.open(edition).start(&connected(), false)
    }

    /// app 以前加入過這一版。
    fn added(&self, edition: Edition) {
        self.copy(edition);
        let digest = digest(&edition.contents());
        let record = SkillRecord { folder: self.folder(), version: edition.version, digest, ..SkillRecord::default() };
        self.settings().change(|settings| settings.lead_skill = Some(record)).unwrap();
    }
}

fn connected() -> Connection {
    Connection { state: ConnectionState::Connected, version: Some("0.1.23".to_string()) }
}

#[test]
fn a_folder_that_is_not_there_is_absent() {
    let computer = Computer::new();
    assert_eq!(computer.state(V2), (State::Absent, false));
    fs::create_dir_all(computer.skills().join("another-skill")).unwrap();
    assert_eq!(computer.state(V2), (State::Absent, false));
    assert!(!computer.status(V2).is_usable);
    assert!(!computer.folder().exists(), "看狀態不會建立資料夾");
}

#[test]
fn the_same_content_is_current_whoever_put_it_there() {
    let computer = Computer::new();
    computer.copy(V2);
    assert_eq!(computer.state(V2), (State::Current, false));
    computer.added(V2);
    assert_eq!(computer.state(V2), (State::Current, true));
    // Windows 上的 git 可能換掉了換行。
    computer.write("SKILL.md", V2.files[0].1.replace('\n', "\r\n"));
    assert_eq!(computer.state(V2), (State::Current, true));
}

#[test]
fn what_the_app_added_is_outdated_or_newer_by_its_version() {
    let computer = Computer::new();
    computer.added(V2);
    assert_eq!(computer.state(V3), (State::Outdated, true));
    assert_eq!(computer.state(V1), (State::Newer, true));
}

#[test]
fn any_other_content_was_changed() {
    let edits: [fn(&Computer); 3] = [
        |computer| computer.write("SKILL.md", "# 統籌\n第一條\n我自己加的\n"),
        |computer| computer.write("messages/own.md", "多一個檔案\n"),
        |computer| fs::remove_file(computer.folder().join("messages").join("rules.md")).unwrap(),
    ];
    for edit in edits {
        let computer = Computer::new();
        computer.added(V1);
        edit(&computer);
        assert_eq!(computer.state(V2), (State::Changed, true));
        assert_eq!(computer.state(V1), (State::Changed, true));
    }
    // 編輯器補上或拿掉最後的換行，看不出差別，不算改過。
    let computer = Computer::new();
    computer.added(V1);
    computer.write("SKILL.md", V1.files[0].1.trim_end());
    assert_eq!((computer.state(V1), computer.state(V2)), ((State::Current, true), (State::Outdated, true)));
    // 用腳本裝的舊版，看不出是哪一版。
    let computer = Computer::new();
    computer.copy(V1);
    assert_eq!(computer.state(V2), (State::Changed, false));
    assert!(computer.status(V2).is_usable);
}

#[test]
fn a_skill_without_its_main_file_cannot_be_used() {
    let computer = Computer::new();
    computer.write("messages/rules.md", "規則\n");
    let Status { state, is_usable, .. } = computer.status(V2);
    assert_eq!((state, is_usable), (State::Changed, false));
}

#[test]
fn what_cannot_be_read_as_a_skill_is_left_alone() {
    let computer = Computer::new();
    fs::create_dir_all(computer.skills()).unwrap();
    fs::write(computer.folder(), "是檔案\n").unwrap();
    let Status { state, is_usable, reason, .. } = computer.status(V2);
    assert_eq!((state, is_usable, reason.as_deref()), (State::Unmanaged, false, Some("leadSkill.notFolder")));

    let computer = Computer::new();
    computer.copy(V2);
    computer.write("messages/logo.png", [0xff, 0xfe, 0x00]);
    let Status { state, is_usable, reason, .. } = computer.status(V2);
    assert_eq!((state, is_usable, reason.as_deref()), (State::Unmanaged, true, Some("leadSkill.notText")));
}

/// 檔名不是 UTF-8 時不能照原樣放回去。macOS 與 Windows 沒有這種檔名。
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_not_text_is_left_alone() {
    use std::os::unix::ffi::OsStrExt;
    let computer = Computer::new();
    computer.copy(V2);
    fs::write(computer.folder().join(std::ffi::OsStr::from_bytes(b"own-\xff.md")), "我的\n").unwrap();
    let Status { state, reason, .. } = computer.status(V2);
    assert_eq!((state, reason.as_deref()), (State::Unmanaged, Some("leadSkill.notText")));
}

#[cfg(unix)]
#[test]
fn links_are_left_alone_but_can_still_be_used() {
    use std::os::unix::fs::symlink;
    let computer = Computer::new();
    computer.copy(V2);
    let own = computer.dir.path().join("dotfiles");
    fs::rename(computer.folder(), &own).unwrap();
    symlink(&own, computer.folder()).unwrap();
    let Status { state, is_usable, reason, .. } = computer.status(V2);
    assert_eq!((state, is_usable, reason.as_deref()), (State::Unmanaged, true, Some("leadSkill.linked")));
    // 連結指到的地方不見了。
    fs::remove_dir_all(&own).unwrap();
    let Status { state, is_usable, .. } = computer.status(V2);
    assert_eq!((state, is_usable), (State::Unmanaged, false));

    // 資料夾裡面的連結也不跟：換掉整個資料夾會弄丟它。
    let computer = Computer::new();
    computer.copy(V2);
    symlink(computer.skills(), computer.folder().join("messages").join("loop")).unwrap();
    let Status { state, reason, .. } = computer.status(V2);
    assert_eq!((state, reason.as_deref()), (State::Unmanaged, Some("leadSkill.linkInside")));

    // 上一層是連結時照常：使用者用 dotfiles 管理整個 skills。
    let computer = Computer::new();
    computer.copy(V2);
    let own = computer.dir.path().join("dotfiles");
    fs::rename(computer.skills(), &own).unwrap();
    symlink(&own, computer.skills()).unwrap();
    assert_eq!(computer.state(V2), (State::Current, false));
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_read_is_told_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let computer = Computer::new();
    computer.copy(V2);
    fs::set_permissions(computer.folder(), fs::Permissions::from_mode(0o000)).unwrap();
    let Status { state, is_usable, reason, .. } = computer.status(V2);
    fs::set_permissions(computer.folder(), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!((state, is_usable), (State::Unmanaged, false));
    assert!(reason.is_some_and(|reason| reason.contains("denied")));
}

#[test]
fn what_finder_leaves_behind_does_not_count() {
    let computer = Computer::new();
    computer.added(V2);
    computer.write(".DS_Store", [0xff, 0x00]);
    computer.write("messages/.DS_Store", [0xff, 0x00]);
    assert_eq!(computer.state(V2), (State::Current, true));
}

/// 換掉資料夾時，裡面隱藏的東西也會跟著不見。
#[test]
fn hidden_files_of_the_user_do_count() {
    for name in [".notes", ".git/HEAD"] {
        let computer = Computer::new();
        computer.added(V1);
        computer.write(name, "我的\n");
        assert_eq!(computer.state(V2), (State::Changed, true), "{name}");
        assert_eq!(computer.launch(V2), None, "{name}");
        assert!(computer.files().contains_key(name), "{name}");
    }
}

#[test]
fn a_record_of_another_folder_does_not_count() {
    let computer = Computer::new();
    computer.added(V1);
    let moved = computer.dir.path().join("moved");
    fs::create_dir_all(moved.join("skills")).unwrap();
    let there = || computer.open_with(V2, &[AgentKind::Claude], &moved, true).status().unwrap();
    assert_eq!((there().state, there().is_ours), (State::Absent, false));
    assert_eq!(there().path, moved.join("skills").join("herdr-speclink-lead"));
    fs::rename(computer.folder(), there().path).unwrap();
    assert_eq!((there().state, there().is_ours), (State::Changed, false));
}

#[test]
fn there_is_no_status_without_claude_code() {
    let computer = Computer::new();
    computer.copy(V2);
    assert_eq!(computer.open_with(V2, &[AgentKind::Codex], &computer.config(), true).status(), None);
}

/// 這個欄位是後來加的；讀不懂時只有它自己當成沒有紀錄。
#[test]
fn settings_without_a_readable_record_are_still_read() {
    for record in [None, Some(json!(null)), Some(json!("v1")), Some(json!({ "folder": 1 })), Some(json!({ "version": -1 }))] {
        let computer = Computer::new();
        computer.copy(V1);
        let mut file = json!({ "version": 1, "guide": { "claude": { "enabled": true } } });
        if let Some(record) = &record {
            file["leadSkill"] = record.clone();
        }
        fs::create_dir_all(computer.dir.path().join("settings")).unwrap();
        fs::write(computer.dir.path().join("settings").join("settings.json"), file.to_string()).unwrap();
        let settings = computer.settings();
        assert_eq!((settings.view().backup, settings.read().lead_skill), (None, None), "{record:?}");
        assert!(settings.read().guide["claude"].enabled, "{record:?}");
        assert_eq!(computer.state(V2), (State::Changed, false), "{record:?}");
    }
}

#[test]
fn the_status_has_the_shape_the_window_expects() {
    let computer = Computer::new();
    computer.added(V1);
    let status = serde_json::to_value(computer.status(V3)).unwrap();
    let expected = json!({
        "state": "outdated",
        "isOurs": true,
        "isUsable": true,
        "path": computer.folder(),
        "version": 3,
        "files": [{ "name": "SKILL.md", "text": "# 統籌\n只剩一條\n" }],
        "reason": null,
        "canRestore": false,
    });
    assert_eq!(status, expected);
}

/// 技能在 repo 裡的位置，用安裝腳本裝的也是這一份。
fn source() -> PathBuf {
    ["..", "..", "..", "integrations", "herdr", "skills", NAME].iter().fold(env!("CARGO_MANIFEST_DIR").into(), |path: PathBuf, part| path.join(part))
}

#[test]
fn the_app_carries_every_file_of_the_skill() {
    let source = read_files(&source()).unwrap();
    let carried = EDITION.contents();
    assert_eq!(carried.keys().collect::<Vec<_>>(), source.keys().collect::<Vec<_>>(), "檔案的清單要和技能的資料夾相同");
    assert_eq!(carried, source);
    assert_eq!(EDITION.files.len(), carried.len(), "同一個檔案列了兩次");
    assert_eq!(EDITION.files[0].0, "SKILL.md", "同意之前先看到主要的那一份");
}

/// 改了技能的內容，就要把 `VERSION` 加一，再換掉這裡的雜湊：裝過的人才會拿到新的。
#[test]
fn the_content_of_each_version_is_fixed() {
    assert_eq!((VERSION, digest(&EDITION.contents()).as_str()), (1, "sha256:25908ea2ce2d3d1d327bbc02202da80f57c62313098315cd054a1fa21e5b4a11"));
}

fn saved(computer: &Computer) -> Value {
    let file = computer.dir.path().join("settings").join("settings.json");
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}

#[test]
fn the_record_is_saved_under_its_own_name() {
    let computer = Computer::new();
    computer.added(V1);
    let digest = digest(&V1.contents());
    let expected = json!({ "folder": computer.folder(), "version": 1, "digest": digest, "skipVersion": null, "backup": null });
    assert_eq!(saved(&computer)["leadSkill"], expected);
}

/// 使用者自己的另一個技能，任何動作都不能碰到它。
fn with_another_skill() -> Computer {
    let computer = Computer::new();
    let other = computer.skills().join("another-skill");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("SKILL.md"), "別的技能\n").unwrap();
    computer
}

fn assert_another_skill(computer: &Computer) {
    let other = fs::read_to_string(computer.skills().join("another-skill").join("SKILL.md")).unwrap();
    assert_eq!(other, "別的技能\n");
}

#[test]
fn adding_writes_every_file_and_remembers_it() {
    let computer = with_another_skill();
    computer.open(V2).put(false).unwrap();
    assert_eq!(computer.files(), V2.contents());
    assert_eq!(computer.state(V2), (State::Current, true));
    assert_eq!(computer.all_skills(), ["another-skill", NAME]);
    assert_another_skill(&computer);
    assert!(!computer.status(V2).can_restore, "沒有換新之前的內容");
}

#[test]
fn the_folder_of_all_skills_is_made_when_it_is_missing() {
    let computer = Computer::new();
    computer.open(V2).put(false).unwrap();
    assert_eq!(computer.all_skills(), [NAME]);
    assert_eq!(computer.files(), V2.contents());
}

/// 腳本與以後的 app 都要能照一般的檔案處理它。
#[cfg(unix)]
#[test]
fn what_is_written_has_the_usual_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let computer = with_another_skill();
    computer.open(V2).put(false).unwrap();
    let mode = |path: PathBuf| path.metadata().unwrap().permissions().mode() & 0o777;
    let other = computer.skills().join("another-skill");
    assert_eq!(mode(computer.folder()), mode(other.clone()));
    assert_eq!(mode(computer.folder().join("messages").join("rules.md")), mode(other.join("SKILL.md")));
}

#[test]
fn changed_content_is_only_replaced_when_asked() {
    for ours in [true, false] {
        let computer = with_another_skill();
        if ours { computer.added(V1) } else { computer.copy(V1) }
        computer.write("SKILL.md", "我改過的\n");
        let before = computer.files();
        assert_eq!(computer.open(V2).put(false), Err("leadSkill.changedNow".to_string()));
        assert_eq!(computer.files(), before);
        assert_eq!(computer.record().is_some(), ours);

        computer.open(V2).put(true).unwrap();
        assert_eq!(computer.files(), V2.contents());
        assert_eq!(computer.state(V2), (State::Current, true));
        assert_another_skill(&computer);

        // 換掉之前的還留著。
        assert!(computer.status(V2).can_restore);
        computer.open(V2).restore().unwrap();
        assert_eq!(computer.files(), before);
        assert_eq!(computer.state(V2), (State::Changed, ours));
        assert!(!computer.status(V2).can_restore);
        assert_eq!(computer.launch(V3), None, "還原的是使用者改過的，之後的版本也不能自動換掉");
        assert_eq!(computer.files(), before);
    }
}

#[test]
fn a_newer_skill_is_never_replaced() {
    let computer = Computer::new();
    computer.added(V3);
    assert_eq!(computer.open(V2).put(true), Err("leadSkill.newer".to_string()));
    assert_eq!(computer.files(), V3.contents());
}

#[test]
fn putting_the_same_content_again_changes_nothing() {
    let computer = Computer::new();
    computer.copy(V2);
    computer.open(V2).put(true).unwrap();
    assert_eq!(computer.state(V2), (State::Current, false));
}

#[test]
fn removing_takes_only_this_skill_and_everything_remembered_about_it() {
    let computer = with_another_skill();
    computer.added(V1);
    computer.open(V2).put(false).unwrap();
    computer.write(".DS_Store", [0xff]);
    computer.open(V2).remove(false).unwrap();
    assert_eq!(computer.all_skills(), ["another-skill"]);
    assert_another_skill(&computer);
    assert_eq!(computer.record(), None);
    assert_eq!(computer.state(V2), (State::Absent, false));
    // 已經不在的時候再按一次。
    computer.open(V2).remove(false).unwrap();
    assert_eq!(computer.all_skills(), ["another-skill"]);
    // 不會自己又加回來。
    assert_eq!(computer.launch(V3), None);
    assert_eq!(computer.all_skills(), ["another-skill"]);
}

#[test]
fn removing_here_keeps_what_is_remembered_about_another_folder() {
    let computer = Computer::new();
    computer.added(V1);
    let moved = computer.dir.path().join("moved");
    let there = computer.open_with(V1, &[AgentKind::Claude], &moved, true);
    fs::create_dir_all(moved.join("skills").join(NAME)).unwrap();
    there.remove(true).unwrap();
    assert!(!moved.join("skills").join(NAME).exists());
    assert_eq!(computer.state(V2), (State::Outdated, true));
}

/// 換了設定資料夾之後在那裡失敗，原本那個資料夾的紀錄也要還在。
#[test]
fn a_failure_here_keeps_what_is_remembered_about_another_folder() {
    for step in [Step::Record, Step::SetAside, Step::Place] {
        for (files, next) in [(Some(V2.contents()), Some(SkillRecord::default())), (None, None)] {
            let computer = Computer::new();
            computer.added(V1);
            let record = computer.record();
            let moved = computer.dir.path().join("moved");
            let there = computer.open_with(V2, &[AgentKind::Claude], &moved, true);
            write_files(&moved.join("skills").join(NAME), &V1.contents()).unwrap();
            let fails = |now: Step| if now == step { Err("壞掉了".to_string()) } else { Ok(()) };
            assert!(there.swap_with(&there.find().unwrap(), files.as_ref(), next, fails).is_err());
            assert_eq!(computer.record(), record, "{step:?}");
        }
    }
}

/// 改過的，或不是 app 加入的，沒有先問過使用者就不移除。
#[test]
fn changed_content_is_only_removed_when_asked() {
    let changed: [fn(&Computer); 3] = [
        |computer| {
            computer.added(V1);
            computer.write("SKILL.md", "我改過的\n");
        },
        |computer| computer.copy(V1),
        |computer| computer.copy(V2),
    ];
    for put in changed {
        let computer = Computer::new();
        put(&computer);
        let before = computer.files();
        assert_eq!(computer.open(V2).remove(false), Err("leadSkill.changedNow".to_string()));
        assert_eq!(computer.files(), before);
        computer.open(V2).remove(true).unwrap();
        assert!(!computer.folder().exists());
    }
}

/// 移開之後刪不掉的，要說明留在哪裡；下次打開 app 再刪一次。
#[cfg(unix)]
#[test]
fn what_cannot_be_deleted_is_told_and_deleted_later() {
    use std::os::unix::fs::PermissionsExt;
    let computer = with_another_skill();
    computer.added(V1);
    fs::set_permissions(computer.folder().join("messages"), fs::Permissions::from_mode(0o555)).unwrap();
    let told = computer.open(V2).remove(false).unwrap_err();
    assert!(!computer.folder().exists());
    let left = computer.all_skills().into_iter().find(|name| name.starts_with(ASIDE)).unwrap();
    assert!(told.contains(&left), "{told}");
    fs::set_permissions(computer.skills().join(&left).join("done").join("messages"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(computer.launch(V2), None);
    assert_eq!(computer.all_skills(), ["another-skill"]);
}

#[test]
fn without_claude_code_nothing_is_written() {
    let computer = Computer::new();
    let skill = computer.open_with(V2, &[AgentKind::Codex], &computer.config(), true);
    for done in [skill.put(true), skill.remove(true), skill.restore(), skill.diff().map(drop)] {
        assert_eq!(done, Err("guide.notInstalled".to_string()));
    }
    assert!(!computer.config().exists());
}

#[test]
fn the_app_updates_what_it_added_itself() {
    let computer = with_another_skill();
    computer.added(V1);
    assert_eq!(computer.launch(V2), Some(computer.folder()));
    assert_eq!(computer.files(), V2.contents());
    assert_eq!(computer.state(V2), (State::Current, true));
    assert_eq!(computer.all_skills(), ["another-skill", NAME]);
    assert_another_skill(&computer);
    assert_eq!(computer.launch(V2), None, "已經是新的");

    // 還原之後，這一版不再自動換上；下一版才會。
    computer.open(V2).restore().unwrap();
    assert_eq!(computer.files(), V1.contents());
    assert_eq!(computer.state(V2), (State::Outdated, true));
    assert_eq!(computer.launch(V2), None);
    assert_eq!(computer.files(), V1.contents());
    assert_eq!(computer.launch(V3), Some(computer.folder()));
    assert_eq!(computer.files(), V3.contents());
}

/// 用安裝腳本換成和 app 相同的一版之後，仍然是 app 管的，之後照常更新。
#[test]
fn the_same_version_from_the_script_is_still_updated_later() {
    let computer = Computer::new();
    computer.added(V1);
    computer.launch(V2);
    fs::remove_dir_all(computer.folder()).unwrap();
    computer.copy(V3);
    assert_eq!(computer.launch(V3), None, "已經是新的");
    assert_eq!(computer.state(V3), (State::Current, true));
    assert!(!computer.status(V3).can_restore, "換新前的內容是更早以前的，不是腳本換掉的那一份");
    let digest = digest(&V3.contents());
    assert_eq!(computer.record(), Some(SkillRecord { folder: computer.folder(), version: 3, digest, ..SkillRecord::default() }));
    const V4: Edition = Edition { version: 4, files: &[("SKILL.md", "# 第四版\n")] };
    assert_eq!(computer.launch(V4), Some(computer.folder()));
}

/// 上次換到一半就被強制結束：紀錄已經是新的，資料夾還沒換，或舊的還在暫存的資料夾裡。
#[test]
fn a_replacement_cut_off_halfway_is_put_right_at_the_next_start() {
    for is_aside in [false, true] {
        for own_line in [false, true] {
            let computer = with_another_skill();
            computer.added(V1);
            if own_line {
                computer.write("messages/own.md", "我自己加的\n");
            }
            let before = computer.files();
            let backup = SkillBackup { version: 1, digest: digest(&V1.contents()), files: before.clone() };
            let record = SkillRecord {
                folder: computer.folder(),
                version: 2,
                digest: digest(&V2.contents()),
                skip_version: None,
                backup: Some(backup),
            };
            computer.settings().change(|settings| settings.lead_skill = Some(record)).unwrap();
            let aside = computer.skills().join(format!("{ASIDE}x"));
            write_files(&aside.join("new"), &V2.contents()).unwrap();
            if is_aside {
                fs::rename(computer.folder(), aside.join("old")).unwrap();
            }
            assert_eq!(computer.launch(V2), None);
            assert_eq!(computer.files(), before);
            assert_eq!(computer.all_skills(), ["another-skill", NAME]);
            assert_another_skill(&computer);
            // 和還原之後相同：這一版由使用者決定，下一版照常。
            assert_eq!(computer.state(V2), (if own_line { State::Changed } else { State::Outdated }, true));
            assert_eq!(computer.launch(V3).is_some(), !own_line);
        }
    }
}

/// 還原到一半就被強制結束：換新前的內容還記得，可以再還原一次。
#[test]
fn a_restore_cut_off_halfway_can_be_done_again() {
    for is_ours in [true, false] {
        for is_aside in [false, true] {
            let computer = with_another_skill();
            if is_ours {
                computer.added(V1);
            } else {
                computer.copy(V1);
            }
            computer.write("messages/own.md", "我自己加的\n");
            let before = computer.files();
            computer.open(V2).put(true).unwrap();
            let aside = computer.skills().join(format!("{ASIDE}x"));
            write_files(&aside.join("new"), &before).unwrap();
            if is_aside {
                fs::rename(computer.folder(), aside.join("old")).unwrap();
            }
            assert_eq!(computer.launch(V2), None);
            assert_eq!(computer.files(), V2.contents());
            assert_eq!(computer.all_skills(), ["another-skill", NAME]);
            // 放好之前的每一步都還記得，在哪裡中斷都一樣。
            let remembers = |step: Step| {
                assert!(computer.record().is_some_and(|record| record.backup.is_some()), "{step:?}");
                Ok(())
            };
            computer.open(V2).restore_with(remembers).unwrap();
            assert_eq!(computer.files(), before);
            assert_eq!(computer.state(V2), (State::Changed, is_ours));
            assert_eq!(computer.record().map(|record| record.backup), is_ours.then_some(None));
        }
    }
}

/// 統籌者正在做時不換新，但仍然收拾上次中斷的：技能不在的話，它就做不下去。
#[test]
fn what_was_cut_off_is_put_right_even_while_leading() {
    let computer = Computer::new();
    computer.added(V1);
    let aside = computer.skills().join(format!("{ASIDE}x"));
    write_files(&aside.join("new"), &V2.contents()).unwrap();
    fs::rename(computer.folder(), aside.join("old")).unwrap();
    let start = |certain| {
        computer.open_with(V2, &[AgentKind::Claude], &computer.config(), certain).start(&connected(), true)
    };
    assert_eq!(start(false), None);
    assert!(!computer.folder().exists(), "位置只是猜的，什麼都不動");
    assert_eq!(start(true), None);
    assert_eq!(computer.files(), V1.contents());
    assert_eq!(computer.all_skills(), [NAME]);
}

/// 設定檔壞掉時什麼都不動。之後以預設值開始，紀錄不在了，移開的那一份就留在原處。
#[test]
fn what_was_cut_off_is_kept_when_the_settings_are_broken() {
    let computer = Computer::new();
    computer.added(V1);
    let aside = computer.skills().join(format!("{ASIDE}x"));
    let (new, old) = (aside.join("new"), aside.join("old"));
    write_files(&new, &V2.contents()).unwrap();
    fs::rename(computer.folder(), &old).unwrap();
    let skill = computer.open(V2);
    fs::write(computer.dir.path().join("settings").join("settings.json"), "{ not json").unwrap();
    let is_untouched = || new.exists() && old.exists() && !computer.folder().exists();
    assert_eq!(skill.start(&connected(), false), None);
    assert!(is_untouched(), "打開之後才壞的");
    assert_eq!(computer.launch(V2), None);
    assert!(is_untouched(), "打開時就是壞的");
    assert_eq!(computer.launch(V2), None);
    assert!(!new.exists() && !computer.folder().exists());
    assert_eq!(read_files(&old).unwrap(), V1.contents());
}

/// 放不回去而留下的那一份是使用者的內容，技能又有了的時候也不能刪。
#[test]
fn what_was_kept_aside_is_not_deleted() {
    let computer = Computer::new();
    computer.added(V1);
    let kept = computer.skills().join(format!("{ASIDE}x")).join("old");
    write_files(&kept, &Files::from([("SKILL.md".to_string(), "我的\n".to_string())])).unwrap();
    assert!(computer.launch(V2).is_some());
    assert_eq!(read_files(&kept).unwrap()["SKILL.md"], "我的\n");
}

#[test]
fn a_skipped_version_can_still_be_put_by_hand() {
    let computer = Computer::new();
    computer.added(V1);
    computer.launch(V2);
    computer.open(V2).restore().unwrap();
    computer.open(V2).put(false).unwrap();
    assert_eq!(computer.state(V2), (State::Current, true));
}

/// 自動更新的六個例外，再加上位置只是猜的、設定檔壞掉，與還沒連上。
#[test]
fn the_app_does_not_update_by_itself_when() {
    let kept = |computer: &Computer, edition: Edition, launch: &dyn Fn() -> Option<PathBuf>| {
        assert_eq!(launch(), None);
        assert_eq!(computer.files(), edition.contents());
    };
    // 使用者改過。
    let computer = Computer::new();
    computer.added(V1);
    computer.write("SKILL.md", "我改過的\n");
    assert_eq!(computer.launch(V2), None);
    assert_eq!(computer.files()["SKILL.md"], "我改過的\n");
    // 不是 app 加入的。
    let computer = Computer::new();
    computer.copy(V1);
    kept(&computer, V1, &|| computer.launch(V2));
    // 比 app 帶的新。
    let computer = Computer::new();
    computer.added(V3);
    kept(&computer, V3, &|| computer.launch(V2));
    // 有統籌者正在做：這次打開都不換，下次才檢查。
    let computer = Computer::new();
    computer.added(V1);
    let skill = computer.open(V2);
    kept(&computer, V1, &|| skill.start(&connected(), true));
    kept(&computer, V1, &|| skill.start(&connected(), false));
    assert!(computer.launch(V2).is_some());
    // 位置只是猜的。
    let computer = Computer::new();
    computer.added(V1);
    kept(&computer, V1, &|| {
        computer.open_with(V2, &[AgentKind::Claude], &computer.config(), false).start(&connected(), false)
    });
    // 設定檔壞掉，不知道使用者略過了哪一版。
    let computer = Computer::new();
    computer.added(V1);
    let skill = computer.open(V2);
    fs::write(computer.dir.path().join("settings").join("settings.json"), "{ not json").unwrap();
    kept(&computer, V1, &|| skill.start(&connected(), false));
    // 沒有加入過，不會自己加入。
    let computer = Computer::new();
    assert_eq!(computer.launch(V2), None);
    assert!(!computer.folder().exists());
}

/// 還沒連上時不算檢查過。
#[test]
fn the_check_waits_for_the_connection() {
    let computer = Computer::new();
    computer.added(V1);
    let skill = computer.open(V2);
    let waiting = Connection { state: ConnectionState::NotRunning, version: None };
    assert_eq!(skill.start(&waiting, false), None);
    assert_eq!(skill.start(&connected(), false), Some(computer.folder()));
}

#[cfg(unix)]
#[test]
fn a_linked_skill_is_never_written() {
    let computer = Computer::new();
    computer.added(V1);
    let own = computer.dir.path().join("dotfiles");
    fs::rename(computer.folder(), &own).unwrap();
    std::os::unix::fs::symlink(&own, computer.folder()).unwrap();
    assert_eq!(computer.launch(V2), None);
    let skill = computer.open(V2);
    for done in [skill.put(true), skill.remove(true)] {
        assert_eq!(done, Err("leadSkill.linked".to_string()));
    }
    assert_eq!(read_files(&own).unwrap(), V1.contents());
    assert!(computer.folder().is_symlink());
}

/// 每一步各失敗一次：原本的資料夾、紀錄與其他技能都不變，也沒有留下暫存的資料夾。
#[test]
fn a_failure_at_any_step_leaves_everything_as_it_was() {
    const STEPS: [Step; 4] = [Step::Write, Step::Record, Step::SetAside, Step::Place];
    let fails_at = |failing: Step| move |step: Step| if step == failing { Err("壞掉了".to_string()) } else { Ok(()) };
    for step in STEPS {
        // 換新、換掉使用者改過的，與移除。
        for (own_line, files) in [(false, Some(V2.contents())), (true, Some(V2.contents())), (false, None)] {
            let computer = with_another_skill();
            computer.added(V1);
            if own_line {
                computer.write("messages/own.md", "我自己加的\n");
            }
            let (before, record) = (computer.files(), computer.record());
            let skill = computer.open(V2);
            let next = files.as_ref().map(|_| SkillRecord::default());
            let failed = skill.swap_with(&skill.find().unwrap(), files.as_ref(), next, fails_at(step));
            assert_eq!(failed, Err("壞掉了".to_string()), "{step:?}");
            assert_eq!(computer.files(), before, "{step:?}");
            assert_eq!(computer.record(), record, "{step:?}");
            assert_eq!(computer.all_skills(), ["another-skill", NAME], "{step:?}");
            assert_another_skill(&computer);
        }
        // 第一次加入。
        let computer = with_another_skill();
        let skill = computer.open(V2);
        let next = Some(SkillRecord::default());
        let failed = skill.swap_with(&skill.find().unwrap(), Some(&V2.contents()), next, fails_at(step));
        // 沒有舊的時不必移開。
        assert_eq!(failed.is_err(), step != Step::SetAside, "{step:?}");
        if failed.is_err() {
            assert_eq!(computer.all_skills(), ["another-skill"], "{step:?}");
            assert_eq!(computer.record(), None, "{step:?}");
        }
    }
}

#[test]
fn a_file_changed_at_the_last_moment_is_not_lost() {
    let computer = Computer::new();
    computer.added(V1);
    let skill = computer.open(V2);
    let edits = |step| {
        if step == Step::SetAside {
            computer.write("SKILL.md", "剛剛才改的\n");
        }
        Ok(())
    };
    let done = skill.swap_with(&skill.find().unwrap(), Some(&V2.contents()), None, edits);
    assert_eq!(done, Err("leadSkill.changedNow".to_string()));
    assert_eq!(computer.files()["SKILL.md"], "剛剛才改的\n");
    assert_eq!(computer.state(V2), (State::Changed, true));
    assert_eq!(computer.all_skills(), [NAME]);
}

#[cfg(unix)]
#[test]
fn a_read_only_folder_is_told_and_nothing_is_left_behind() {
    use std::os::unix::fs::PermissionsExt;
    let computer = with_another_skill();
    let set = |mode| fs::set_permissions(computer.skills(), fs::Permissions::from_mode(mode)).unwrap();
    set(0o555);
    let failed = computer.open(V2).put(false);
    set(0o755);
    assert!(failed.is_err_and(|reason| reason.contains("denied")));
    assert_eq!(computer.all_skills(), ["another-skill"]);
    assert_eq!(computer.record(), None);
}

#[test]
fn nothing_is_written_when_the_settings_cannot_be_saved() {
    let computer = Computer::new();
    computer.added(V1);
    let skill = computer.open(V2);
    fs::write(computer.dir.path().join("settings").join("settings.json"), "{ not json").unwrap();
    for done in [skill.put(true), skill.remove(true)] {
        assert_eq!(done, Err("error.settingsUnreadable".to_string()));
        assert_eq!(computer.files(), V1.contents());
        assert_eq!(computer.all_skills(), [NAME]);
    }
}

/// 不是 app 加入的沒有紀錄要存，但設定檔讀不到時一樣不動它。
#[test]
fn nothing_is_removed_when_the_settings_cannot_be_read() {
    let computer = Computer::new();
    computer.copy(V1);
    computer.settings().set_start_in(crate::settings::StartIn::Main).unwrap();
    let skill = computer.open(V2);
    fs::write(computer.dir.path().join("settings").join("settings.json"), "{ not json").unwrap();
    assert_eq!(skill.remove(true), Err("error.settingsUnreadable".to_string()));
    assert_eq!(computer.files(), V1.contents());
}

/// 設定檔是使用者改得到的檔案，裡面的檔名不能讓還原寫到別的地方。
#[test]
fn a_backup_cannot_be_written_outside_the_folder() {
    let outside = ["../outside.md", "messages/../../outside.md", "/tmp/speclink-outside.md", "", ".", "messages//..", "a/./b"];
    for name in outside {
        let computer = Computer::new();
        computer.open(V2).put(false).unwrap();
        let files = Files::from([(name.to_string(), "壞的\n".to_string())]);
        let backup = SkillBackup { version: 1, digest: "x".to_string(), files };
        let change = |settings: &mut crate::settings::Settings| settings.lead_skill.as_mut().unwrap().backup = Some(backup);
        computer.settings().change(change).unwrap();
        assert_eq!(computer.open(V2).restore(), Err("leadSkill.badBackup".to_string()), "{name:?}");
        assert_eq!(computer.files(), V2.contents(), "{name:?}");
        assert_eq!(computer.all_skills(), [NAME], "{name:?}");
    }
}

#[test]
fn there_is_nothing_to_restore_without_an_older_copy() {
    let nothing = Err("guide.nothingToRestore".to_string());
    let computer = Computer::new();
    assert_eq!(computer.open(V2).restore(), nothing);
    computer.open(V2).put(false).unwrap();
    assert_eq!(computer.open(V2).restore(), nothing);
    // 換新之後又改過，還原會蓋掉那些修改。
    let computer = Computer::new();
    computer.added(V1);
    computer.launch(V2);
    computer.write("SKILL.md", "又改了\n");
    assert!(!computer.status(V2).can_restore);
    assert_eq!(computer.open(V2).restore(), nothing);
    assert_eq!(computer.files()["SKILL.md"], "又改了\n");
}

#[test]
fn the_difference_lists_only_the_files_that_differ() {
    let shown = |computer: &Computer| -> Vec<(String, Vec<(LineKind, String)>)> {
        let diff = computer.open(V2).diff().unwrap();
        diff.into_iter().map(|file| (file.name, file.lines.into_iter().map(|line| (line.kind, line.text)).collect())).collect()
    };
    let line = |kind, text: &str| (kind, text.to_string());
    let expected = vec![
        (
            "SKILL.md".to_string(),
            vec![line(LineKind::Same, "# 統籌"), line(LineKind::Same, "第一條"), line(LineKind::New, "第二條")],
        ),
        ("messages/new.md".to_string(), vec![line(LineKind::New, "新的")]),
    ];
    // 還沒換新時是現在的和 app 帶的，換新之後是換掉的和現在的。
    let computer = Computer::new();
    computer.added(V1);
    assert_eq!(shown(&computer), expected);
    computer.launch(V2);
    assert_eq!(shown(&computer), expected);
    // 使用者多加的檔案，換新之後會不見。
    let computer = Computer::new();
    computer.copy(V2);
    computer.write("messages/own.md", "我的\n");
    assert_eq!(shown(&computer), [("messages/own.md".to_string(), vec![line(LineKind::Old, "我的")])]);

    // 空的檔案也會不見，所以也要列出來。
    let computer = Computer::new();
    computer.copy(V2);
    computer.write("messages/empty.md", "");
    assert_eq!(shown(&computer), [("messages/empty.md".to_string(), vec![])]);

    let nothing = |computer: &Computer| computer.open(V2).diff().map(drop) == Err("guide.nothingToCompare".to_string());
    assert!(nothing(&Computer::new()));
    let computer = Computer::new();
    computer.copy(V2);
    assert!(nothing(&computer));
    let computer = Computer::new();
    computer.added(V3);
    assert!(nothing(&computer));
}
