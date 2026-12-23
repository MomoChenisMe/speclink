use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::agents::Environment;
use crate::guide::LineKind;
use AgentKind::{Claude, Codex, Pi};

const V1: Edition = Edition { version: 1, text: "## 在 Herdr 終端機裡工作\n- 第一條\n" };
const V2: Edition = Edition { version: 2, text: "## 在 Herdr 終端機裡工作\n- 第一條\n- 第二條\n" };
const V3: Edition = Edition { version: 3, text: "## 在 Herdr 終端機裡工作\n- 只剩一條\n" };

/// 使用者自己的規則。
const OWN: &str = "# 我的規則\n- 用繁體中文\n";

/// 一台假的電腦：暫存的家目錄與 app 設定資料夾。
struct Computer {
    dir: tempfile::TempDir,
    installed: Vec<AgentKind>,
}

impl Computer {
    fn with(installed: &[AgentKind]) -> Self {
        Computer { dir: tempfile::tempdir().unwrap(), installed: installed.to_vec() }
    }

    fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }

    fn rules(&self, kind: AgentKind) -> PathBuf {
        self.at(match kind {
            Claude => "home/.claude/CLAUDE.md",
            Codex => "home/.codex/AGENTS.md",
            Pi => "home/.pi/agent/AGENTS.md",
            AgentKind::Antigravity => "home/.gemini/config/AGENTS.md",
        })
    }

    fn write(&self, kind: AgentKind, content: impl AsRef<[u8]>) {
        let file = self.rules(kind);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }

    fn content(&self, kind: AgentKind) -> String {
        fs::read_to_string(self.rules(kind)).unwrap()
    }

    fn settings(&self) -> SettingsFile {
        SettingsFile::open(&self.at("settings"))
    }

    fn choice(&self, kind: AgentKind) -> Option<Choice> {
        self.settings().read().guide.get(kind.id()).cloned()
    }

    fn choose(&self, kind: AgentKind, choice: Choice) {
        self.settings().change(|settings| drop(settings.guide.insert(kind.id().to_string(), choice))).unwrap();
    }

    /// 打開一次帶著這一版的 app，還沒連上 herdr-core。
    fn open(&self, edition: Edition) -> Guide {
        let guide = self.open_uncertain(edition);
        guide.0.work.lock().unwrap().agents = Some(self.agents(true));
        guide
    }

    /// 登入 shell 沒有回答，不確定規則檔的位置。
    fn open_uncertain(&self, edition: Edition) -> Guide {
        let fallback = Environment { path: vec![self.at("bin")], ..Environment::default() };
        let search = Search { home: Some(self.at("home")), shell: None, timeout: Duration::ZERO, fallback };
        let guide = Guide::open(edition, search, self.settings(), &self.at("settings"));
        guide.0.work.lock().unwrap().agents = Some(self.agents(false));
        guide
    }

    fn agents(&self, certain: bool) -> Agents {
        let installed = self.installed.iter().map(|&kind| Installed { kind, rules: self.rules(kind) }).collect();
        Agents { installed, certain }
    }

    /// 打開 app 並連上 herdr-core，回傳自動寫好的檔案。
    fn launch(&self, edition: Edition) -> (Guide, Vec<Written>) {
        let guide = self.open(edition);
        let written = guide.start(&connected());
        (guide, written)
    }
}

fn connected() -> Connection {
    Connection { state: ConnectionState::Connected, version: Some("0.1.23".to_string()) }
}

fn on(written: Option<u32>) -> Choice {
    Choice { enabled: true, written, ..Choice::default() }
}

fn status_of(guide: &Guide, kind: AgentKind) -> AgentStatus {
    guide.status(false).agents.into_iter().find(|agent| agent.id == kind).unwrap()
}

/// 資料夾底下每個檔案的路徑與內容。
fn files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(dir) = folders.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap_or_default());
            }
        }
    }
    found
}

fn with_own_line(file: &str) -> String {
    file.replace("- 第一條", "- 第一條\n- 我自己加的")
}

// 第一次寫入前先取得同意

#[test]
fn nothing_is_written_before_the_user_agrees() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    let (guide, written) = computer.launch(V1);
    assert_eq!(written, []);
    for kind in [Claude, Codex] {
        let status = status_of(&guide, kind);
        assert_eq!((status.enabled, status.state), (None, State::Absent), "{kind:?}");
    }
    assert_eq!(files(&computer.at("home")).len(), 1);
    assert_eq!(computer.content(Claude), OWN);
}

#[test]
fn agreeing_writes_every_chosen_file_and_says_which() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Codex, OWN);
    let (guide, _) = computer.launch(V1);
    let applied = guide.apply(&[Claude, Codex], false);
    let written = |id| Written { id, path: computer.rules(id), can_restore: false };
    assert_eq!(applied, Applied { written: vec![written(Claude), written(Codex)], failed: vec![] });
    assert_eq!(computer.content(Claude), put("", &V1).unwrap(), "檔案不存在時建立，內容只有這一段");
    assert_eq!(computer.content(Codex), put(OWN, &V1).unwrap());
    let status = status_of(&guide, Codex);
    assert_eq!((status.enabled, status.state, status.can_restore), (Some(true), State::Current, false));
    assert_eq!(computer.choice(Claude), Some(Choice { created_file: true, ..on(Some(1)) }));
    assert_eq!(computer.choice(Codex), Some(on(Some(1))));
    assert_eq!(computer.launch(V1).1, [], "內容沒有變，重開後不通知");
}

#[test]
fn not_now_is_remembered_and_leaves_no_trace() {
    let computer = Computer::with(&[Claude]);
    computer.launch(V1).0.disable(Claude).unwrap();
    for _ in 0..3 {
        let (guide, written) = computer.launch(V2);
        assert_eq!(written, []);
        assert_eq!(status_of(&guide, Claude).enabled, Some(false));
    }
    assert!(!computer.at("home").exists());
    // 之後仍可以從設定頁打開。
    assert_eq!(computer.open(V2).apply(&[Claude], false).written.len(), 1);
}

#[test]
fn an_agent_installed_later_is_the_only_one_left_to_ask_about() {
    let mut computer = Computer::with(&[Claude]);
    computer.launch(V1).0.apply(&[Claude], false);
    computer.installed.push(Pi);
    let status = computer.launch(V1).0.status(false);
    let enabled: Vec<_> = status.agents.iter().map(|agent| (agent.id, agent.enabled)).collect();
    assert_eq!(enabled, [(Claude, Some(true)), (Pi, None)]);
    assert!(!computer.at("home/.pi").exists());
}

// 啟動時的決策表

#[test]
fn the_startup_check_follows_the_table() {
    let segment_of = |edition: &Edition| put(OWN, edition).unwrap();
    let (v1, v2, v3) = (segment_of(&V1), segment_of(&V2), segment_of(&V3));
    let edited = with_own_line(&v1);
    let broken = v1.replace("<!-- SPECLINK-HERD:END -->", "");
    let off = Choice::default();
    let kept = Choice { skip_version: Some(2), ..on(Some(1)) };
    let unchanged = |file: &str| file.to_string();
    // 使用者的選擇、檔案的內容、檢查後的內容、檢查後的選擇。app 帶的是第 2 版。
    let table: [(&str, Option<Choice>, String, String, Option<Choice>); 16] = [
        ("沒選過、沒有", None, unchanged(OWN), unchanged(OWN), None),
        ("沒選過、最新", None, unchanged(&v2), unchanged(&v2), Some(on(Some(2)))),
        ("沒選過、舊的", None, unchanged(&v1), unchanged(&v2), Some(on(Some(2)))),
        ("沒選過、更新", None, unchanged(&v3), unchanged(&v3), Some(on(Some(3)))),
        ("沒選過、改過", None, unchanged(&edited), unchanged(&edited), Some(on(Some(1)))),
        ("沒選過、壞掉", None, unchanged(&broken), unchanged(&broken), Some(on(Some(0)))),
        ("開、沒寫成功過", Some(on(None)), unchanged(OWN), unchanged(&v2), Some(on(Some(2)))),
        ("開、自己刪掉了", Some(on(Some(1))), unchanged(OWN), unchanged(OWN), Some(off.clone())),
        ("開、舊的", Some(on(Some(1))), unchanged(&v1), unchanged(&v2), Some(on(Some(2)))),
        ("開、舊的但略過這一版", Some(kept.clone()), unchanged(&v1), unchanged(&v1), Some(kept)),
        ("開、最新", Some(on(Some(2))), unchanged(&v2), unchanged(&v2), Some(on(Some(2)))),
        ("開、更新", Some(on(Some(3))), unchanged(&v3), unchanged(&v3), Some(on(Some(3)))),
        ("開、改過", Some(on(Some(1))), unchanged(&edited), unchanged(&edited), Some(on(Some(1)))),
        ("開、壞掉", Some(on(Some(1))), unchanged(&broken), unchanged(&broken), Some(on(Some(1)))),
        ("關、沒有", Some(off.clone()), unchanged(OWN), unchanged(OWN), Some(off.clone())),
        ("關、舊的", Some(off.clone()), unchanged(&v1), unchanged(&v1), Some(off)),
    ];
    for (case, choice, before, after, chosen) in table {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, &before);
        if let Some(choice) = choice {
            computer.choose(Claude, choice);
        }
        let (_, written) = computer.launch(V2);
        assert_eq!(computer.content(Claude), after, "{case}");
        assert_eq!(written.len(), usize::from(before != after), "{case}：寫了才通知");
        assert_eq!(computer.choice(Claude), chosen, "{case}");
    }
}

#[test]
fn the_check_waits_for_the_connection_and_runs_once() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, put("", &V1).unwrap());
    let guide = computer.open(V2);
    let offline = Connection { state: ConnectionState::NotRunning, version: None };
    assert_eq!(guide.start(&offline), []);
    assert_eq!(status_of(&guide, Claude).state, State::Outdated);
    assert_eq!(guide.start(&connected()).len(), 1);
    computer.write(Claude, put("", &V1).unwrap());
    assert_eq!(guide.start(&connected()), [], "斷線後接回來不再檢查");
}

#[test]
fn with_a_broken_settings_file_nothing_is_written_on_its_own() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put("", &V1).unwrap());
    fs::create_dir_all(computer.at("settings")).unwrap();
    fs::write(computer.at("settings/settings.json"), "{ not json").unwrap();
    let before = files(&computer.at("home"));
    let (guide, written) = computer.launch(V2);
    assert_eq!(written, []);
    assert_eq!(files(&computer.at("home")), before);
    assert_eq!(computer.choice(Claude), None);
    // 使用者自己按的仍然有效。
    assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
}

/// 登入 shell 沒有回答時，規則檔可能在別的資料夾：找不到這一段不代表使用者刪掉了。
#[test]
fn an_uncertain_location_is_never_taken_for_a_deleted_segment() {
    let computer = Computer::with(&[Claude, Codex, Pi]);
    computer.choose(Claude, on(Some(1)));
    computer.choose(Codex, on(None));
    computer.choose(Pi, on(Some(1)));
    computer.write(Pi, put(OWN, &V1).unwrap());
    let written = computer.open_uncertain(V2).start(&connected());
    assert_eq!(written.iter().map(|file| file.id).collect::<Vec<_>>(), [Pi], "看得到舊的那一段就照常換新");
    assert_eq!((computer.choice(Claude), computer.choice(Codex)), (Some(on(Some(1))), Some(on(None))));
    assert!(!computer.rules(Claude).exists() && !computer.rules(Codex).exists());
}

#[test]
fn a_file_that_cannot_be_read_does_not_count_as_agreeing() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, b"\xff\xfe\x00");
    let (guide, written) = computer.launch(V1);
    assert_eq!((written, computer.choice(Claude)), (vec![], None));
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.state, status.reason.as_deref()), (None, State::Broken, Some("guide.notText")));
}

// 自動更新、差異與還原

#[test]
fn an_update_can_be_compared_and_restored_until_the_next_version() {
    let computer = Computer::with(&[Claude]);
    let before = put(OWN, &V1).unwrap();
    computer.write(Claude, &before);
    computer.choose(Claude, on(Some(1)));

    let (guide, written) = computer.launch(V2);
    assert_eq!(written, [Written { id: Claude, path: computer.rules(Claude), can_restore: true }]);
    assert!(status_of(&guide, Claude).can_restore);
    let line = |kind, text: &str| Line { kind, text: text.to_string() };
    let changes = [
        line(LineKind::Same, "## 在 Herdr 終端機裡工作"),
        line(LineKind::Same, "- 第一條"),
        line(LineKind::New, "- 第二條"),
    ];
    assert_eq!(guide.diff(Claude).unwrap(), changes);

    guide.restore(Claude).unwrap();
    assert_eq!(computer.content(Claude), before);
    let status = status_of(&guide, Claude);
    assert_eq!((status.state, status.kept, status.can_restore), (State::Outdated, true, false));
    assert_eq!(guide.diff(Claude).unwrap(), changes, "還原後仍看得到這一版改了什麼");
    assert_eq!(guide.restore(Claude), Err("guide.nothingToRestore".to_string()));

    assert_eq!(computer.launch(V2).1, []);
    assert_eq!(computer.content(Claude), before);
    assert_eq!(computer.launch(V3).1.len(), 1);
    assert_eq!(computer.content(Claude), put(OWN, &V3).unwrap());
}

/// 更新之後使用者又改過，還原會蓋掉那些修改。
#[test]
fn an_update_that_was_edited_afterwards_cannot_be_restored() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    let (guide, _) = computer.launch(V2);
    let edited = with_own_line(&computer.content(Claude));
    computer.write(Claude, &edited);
    assert!(!status_of(&guide, Claude).can_restore);
    assert_eq!(guide.restore(Claude), Err("guide.nothingToRestore".to_string()));
    assert_eq!(computer.content(Claude), edited);
    assert!(!status_of(&guide, Claude).kept, "沒有還原，也就沒有略過這一版");
}

// 不覆蓋不該動的段落

#[test]
fn keeping_an_edited_segment_holds_until_the_next_version() {
    let computer = Computer::with(&[Claude]);
    let edited = with_own_line(&put(OWN, &V1).unwrap());
    computer.write(Claude, &edited);
    let (guide, _) = computer.launch(V2);
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.state, status.kept), (Some(true), State::Edited, false));
    guide.keep_mine(Claude).unwrap();
    assert!(status_of(&guide, Claude).kept);

    let kept = |edition| status_of(&computer.launch(edition).0, Claude).kept;
    assert_eq!((kept(V2), kept(V3)), (true, false));
    assert_eq!(computer.content(Claude), edited);
}

#[test]
fn an_edited_segment_is_replaced_only_when_asked_and_can_come_back() {
    let computer = Computer::with(&[Claude]);
    let edited = with_own_line(&put(OWN, &V1).unwrap());
    computer.write(Claude, &edited);
    let guide = computer.open(V2);
    // 只是打開開關，不算同意換掉使用者改過的內容。
    assert_eq!(guide.apply(&[Claude], false), Applied::default());
    assert_eq!(computer.content(Claude), edited);
    let changes = guide.diff(Claude).unwrap();
    let of = |kind| changes.iter().filter(|line| line.kind == kind).map(|line| line.text.as_str()).collect::<Vec<_>>();
    assert_eq!((of(LineKind::Old), of(LineKind::New)), (vec!["- 我自己加的"], vec!["- 第二條"]));

    assert_eq!(guide.apply(&[Claude], true).written.len(), 1);
    assert_eq!(computer.content(Claude), put(OWN, &V2).unwrap());
    guide.restore(Claude).unwrap();
    assert_eq!(computer.content(Claude), edited);
    assert!(status_of(&guide, Claude).kept);
}

#[test]
fn newer_and_broken_segments_are_never_written_over() {
    let newer = put(OWN, &V3).unwrap();
    let broken = put(OWN, &V1).unwrap().replace("<!-- SPECLINK-HERD:END -->", "");
    for (file, reason) in [(newer, None), (broken, Some("guide.noEnd"))] {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, &file);
        let guide = computer.open(V2);
        let applied = guide.apply(&[Claude], true);
        assert_eq!(applied.written, []);
        assert_eq!(applied.failed.first().map(|failed| failed.reason.as_str()), reason);
        assert_eq!(status_of(&guide, Claude).reason.as_deref(), reason);
        assert_eq!(computer.content(Claude), file);
    }
}

#[test]
fn one_failing_agent_does_not_stop_the_others_and_can_be_retried() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    let read_only = fs::Permissions::from_mode(0o444);
    fs::set_permissions(computer.rules(Claude), read_only).unwrap();
    let (guide, _) = computer.launch(V1);
    let applied = guide.apply(&[Claude, Codex], false);
    assert_eq!(applied.written.iter().map(|file| file.id).collect::<Vec<_>>(), [Codex]);
    assert_eq!(applied.failed.len(), 1);
    assert_eq!(computer.content(Claude), OWN, "唯讀的檔案不繞過去改");
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.state), (Some(true), State::Absent));
    assert_eq!(status.reason.as_ref(), Some(&applied.failed[0].reason));

    // 已經同意過，之後打開 app 時自動再試。
    fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(0o644)).unwrap();
    let (guide, written) = computer.launch(V1);
    assert_eq!(written.len(), 1);
    assert_eq!(status_of(&guide, Claude).reason, None);
}

#[test]
fn an_agent_that_is_not_installed_is_refused() {
    let computer = Computer::with(&[Claude]);
    let guide = computer.open(V1);
    let refused = "guide.notInstalled".to_string();
    assert_eq!(guide.apply(&[Pi], false).failed, [Failed { id: Pi, reason: refused.clone() }]);
    assert_eq!(guide.disable(Pi), Err(refused.clone()));
    assert_eq!(guide.keep_mine(Pi), Err(refused.clone()));
    assert_eq!(guide.restore(Pi), Err(refused.clone()));
    assert_eq!(guide.diff(Pi), Err(refused));
    assert!(!computer.at("home").exists());
}

// 關掉

#[test]
fn turning_one_off_removes_only_its_segment() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Codex, OWN);
    let guide = computer.open(V1);
    guide.apply(&[Claude, Codex], false);
    let claude = computer.content(Claude);
    guide.disable(Codex).unwrap();
    assert_eq!((computer.content(Codex).as_str(), computer.content(Claude)), (OWN, claude));
    let status = status_of(&guide, Codex);
    assert_eq!((status.enabled, status.state), (Some(false), State::Absent));
    assert_eq!(computer.launch(V2).1.len(), 1, "只有還開著的 Claude Code 會更新");
    assert_eq!(computer.content(Codex), OWN);
}

#[test]
fn turning_off_deletes_a_file_only_when_the_app_made_it_and_nothing_else_is_in_it() {
    let made_by_app = Computer::with(&[Claude]);
    let guide = made_by_app.open(V1);
    guide.apply(&[Claude], false);
    guide.disable(Claude).unwrap();
    assert!(!made_by_app.rules(Claude).exists());

    let used_since = Computer::with(&[Claude]);
    let guide = used_since.open(V1);
    guide.apply(&[Claude], false);
    used_since.write(Claude, format!("{}\n{OWN}", used_since.content(Claude)));
    guide.disable(Claude).unwrap();
    assert_eq!(used_since.content(Claude), format!("\n{OWN}"));

    let empty_before = Computer::with(&[Claude]);
    empty_before.write(Claude, "");
    let guide = empty_before.open(V1);
    guide.apply(&[Claude], false);
    guide.disable(Claude).unwrap();
    assert_eq!(empty_before.content(Claude), "");
}

#[test]
fn turning_off_an_edited_segment_removes_it_and_its_backup() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    let (guide, _) = computer.launch(V2);
    computer.write(Claude, with_own_line(&computer.content(Claude)));
    guide.disable(Claude).unwrap();
    assert_eq!(computer.content(Claude), OWN);
    assert_eq!(files(&computer.at("settings/guide-backup")).len(), 0);
}

/// 有些人讓 Codex 的規則檔連到 Claude Code 的同一個檔案。
#[test]
fn turning_one_off_keeps_a_segment_another_agent_shares() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    fs::create_dir_all(computer.at("home/.codex")).unwrap();
    symlink(computer.rules(Claude), computer.rules(Codex)).unwrap();
    let guide = computer.open(V1);
    assert_eq!(guide.apply(&[Claude, Codex], false).written.len(), 1, "同一個檔案只寫一次");
    guide.disable(Codex).unwrap();
    assert_eq!(status_of(&guide, Claude).state, State::Current);
    assert_eq!(status_of(&guide, Codex).enabled, Some(false));
    guide.disable(Claude).unwrap();
    assert_eq!(computer.content(Claude), OWN);
}

#[test]
fn a_segment_that_cannot_be_removed_stays_on() {
    let computer = Computer::with(&[Claude]);
    let broken = put(OWN, &V1).unwrap().replace("<!-- SPECLINK-HERD:END -->", "");
    computer.write(Claude, &broken);
    let (guide, _) = computer.launch(V1);
    assert_eq!(guide.disable(Claude), Err("guide.noEnd".to_string()));
    assert_eq!(status_of(&guide, Claude).enabled, Some(true));
    assert_eq!(computer.content(Claude), broken);
}

/// 從來沒寫成功過的檔案讀不到時，沒有東西要移除，開關不能卡在開。
#[test]
fn an_unreadable_file_that_was_never_written_can_be_turned_off() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, b"\xff\xfe\x00");
    let guide = computer.open(V1);
    assert_eq!(guide.apply(&[Claude], false).failed.len(), 1);
    guide.disable(Claude).unwrap();
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.reason.as_deref()), (Some(false), Some("guide.notText")));
}

// 狀態

#[test]
fn an_override_file_with_content_shadows_the_codex_rules() {
    let computer = Computer::with(&[Claude, Codex]);
    let guide = computer.open(V1);
    guide.apply(&[Claude, Codex], false);
    let override_file = computer.at("home/.codex/AGENTS.override.md");
    fs::write(&override_file, " \n").unwrap();
    fs::write(computer.at("home/.claude/AGENTS.override.md"), "x").unwrap();
    assert_eq!(status_of(&guide, Codex).shadowed_by, None);
    fs::write(&override_file, "只讀這個").unwrap();
    assert_eq!(status_of(&guide, Codex).shadowed_by, Some(override_file));
    assert_eq!(status_of(&guide, Claude).shadowed_by, None);
}

#[test]
fn the_status_has_the_shape_the_window_expects() {
    let computer = Computer::with(&[Claude]);
    let guide = computer.open(V1);
    assert_eq!(
        serde_json::to_value(guide.status(false)).unwrap(),
        json!({
            "version": 1,
            "content": V1.text,
            "agents": [{
                "id": "claude",
                "name": "Claude Code",
                "path": computer.rules(Claude),
                "enabled": null,
                "state": "absent",
                "reason": null,
                "shadowedBy": null,
                "canRestore": false,
                "kept": false,
            }],
        })
    );
}

#[test]
fn a_recheck_finds_new_agents_but_never_trades_a_sure_answer_for_a_guess() {
    let computer = Computer::with(&[Claude]);
    fs::create_dir_all(computer.at("bin")).unwrap();
    fs::write(computer.at("bin/codex"), "").unwrap();
    fs::set_permissions(computer.at("bin/codex"), fs::Permissions::from_mode(0o755)).unwrap();
    let found = |guide: Guide| guide.status(true).agents.iter().map(|agent| agent.id).collect::<Vec<_>>();
    assert_eq!(found(computer.open_uncertain(V1)), [Codex]);
    assert_eq!(found(computer.open(V1)), [Claude], "登入 shell 這次沒有回答，沿用上次的結果");
}

// 換掉整個檔案

fn add_segment(file: &str) -> Result<Change, String> {
    Ok(Change::Write(put(file, &V1)?))
}

#[test]
fn a_linked_rules_file_stays_a_link() {
    let computer = Computer::with(&[]);
    let (link, real) = (computer.rules(Claude), computer.at("dotfiles/CLAUDE.md"));
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("../../dotfiles/CLAUDE.md", &link).unwrap();
    // 連結指到的檔案還不存在時，也是建立在連結指的地方。
    assert_eq!(rewrite(&link, add_segment, || {}), Ok(Outcome::Created));
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("../../dotfiles/CLAUDE.md"));
    assert_eq!(fs::read_to_string(&real).unwrap(), put("", &V1).unwrap());

    fs::write(&real, OWN).unwrap();
    assert_eq!(rewrite(&link, add_segment, || {}), Ok(Outcome::Changed));
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), put(OWN, &V1).unwrap());
}

#[test]
fn permissions_are_kept_and_nothing_is_left_behind() {
    let computer = Computer::with(&[]);
    for mode in [0o600, 0o664] {
        computer.write(Claude, OWN);
        fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(mode)).unwrap();
        rewrite(&computer.rules(Claude), add_segment, || {}).unwrap();
        assert_eq!(fs::metadata(computer.rules(Claude)).unwrap().permissions().mode() & 0o777, mode);
    }
    assert_eq!(files(&computer.at("home")).len(), 1, "沒有留下暫存檔");
}

#[test]
fn what_someone_else_wrote_in_the_meantime_is_kept() {
    let computer = Computer::with(&[]);
    computer.write(Claude, OWN);
    let first = Cell::new(true);
    let meanwhile = || {
        if first.replace(false) {
            computer.write(Claude, format!("{OWN}- 剛剛加的\n"));
        }
    };
    assert_eq!(rewrite(&computer.rules(Claude), add_segment, meanwhile), Ok(Outcome::Changed));
    assert_eq!(computer.content(Claude), put(&format!("{OWN}- 剛剛加的\n"), &V1).unwrap());
}

#[test]
fn a_file_that_keeps_changing_is_left_alone() {
    let computer = Computer::with(&[]);
    computer.write(Claude, OWN);
    let count = Cell::new(0);
    let always = || {
        count.set(count.get() + 1);
        computer.write(Claude, format!("{OWN}{}", count.get()));
    };
    assert_eq!(rewrite(&computer.rules(Claude), add_segment, always), Err("guide.busy".to_string()));
    assert_eq!(computer.content(Claude), format!("{OWN}{}", count.get()));
    assert_eq!(files(&computer.at("home")).len(), 1, "沒有留下暫存檔");
}

/// 決定換新之後、換掉之前，使用者自己改了那一段：不能再照原本的決定蓋過去。
#[test]
fn an_edit_made_while_updating_is_not_overwritten() {
    let computer = Computer::with(&[]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    let edited = with_own_line(&put(OWN, &V1).unwrap());
    let only_outdated = |file: &str| {
        let outdated = read(file, &V2).state == State::Outdated;
        Ok(if outdated { Change::Write(put(file, &V2)?) } else { Change::Nothing })
    };
    let outcome = rewrite(&computer.rules(Claude), only_outdated, || computer.write(Claude, &edited));
    assert_eq!(outcome, Ok(Outcome::Unchanged));
    assert_eq!(computer.content(Claude), edited);
    assert!(segment(&edited).is_some());
}

#[test]
fn a_failed_swap_leaves_the_file_as_it_was() {
    let computer = Computer::with(&[]);
    computer.write(Claude, OWN);
    let folder = computer.at("home/.claude");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let result = rewrite(&computer.rules(Claude), add_segment, || {});
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err());
    assert_eq!(computer.content(Claude), OWN);
}
