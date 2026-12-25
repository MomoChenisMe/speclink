use std::cell::Cell;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::agents::{Environment, Search};
use crate::guide::tests::{with_own_line, V1, V2, V3};
use crate::guide::LineKind;
use crate::settings::Settings;
use AgentKind::{Antigravity, Claude, Codex, Pi};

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

    fn known(&self, kind: AgentKind) -> Option<RulesFile> {
        self.settings().read().file(&self.rules(kind)).cloned()
    }

    /// 這種 agent 的規則檔換成連到這個檔案。
    fn link(&self, kind: AgentKind, to: &Path) {
        fs::remove_file(self.rules(kind)).unwrap();
        symlink(to, self.rules(kind)).unwrap();
    }

    /// 兩種各有自己的規則檔，都由 app 更新過一次，可以還原。
    fn both_updated() -> Self {
        let computer = Computer::with(&[Claude, Codex]);
        for kind in [Claude, Codex] {
            computer.write(kind, put(OWN, &V1).unwrap());
        }
        assert_eq!(computer.launch(V2).1.len(), 2);
        computer
    }

    /// 記下同意過寫進這個規則檔。
    fn agree(&self, kind: AgentKind, path: &Path, file: RulesFile) {
        self.settings().change(|settings| settings.agree(kind.id(), path, |known| *known = used_by(&[kind], file))).unwrap();
    }

    /// 讓 Codex 的規則檔連到 Claude Code 的同一個檔案。
    fn link_codex_to_claude(&self) {
        fs::create_dir_all(self.at("home/.codex")).unwrap();
        fs::create_dir_all(self.at("home/.claude")).unwrap();
        symlink(self.rules(Claude), self.rules(Codex)).unwrap();
    }

    /// 打開一次帶著這一版的 app，還沒連上 herdr-core。
    fn open(&self, edition: Edition) -> Guide {
        let guide = self.open_uncertain(edition);
        guide.0.agents.knows(self.agents(true));
        guide
    }

    /// 登入 shell 沒有回答，不確定規則檔的位置。
    fn open_uncertain(&self, edition: Edition) -> Guide {
        let fallback = Environment { path: vec![self.at("bin")], ..Environment::default() };
        let search = Search { home: Some(self.at("home")), shell: None, timeout: Duration::ZERO, fallback };
        let guide = Guide::open(edition, Finder::new(search), self.settings());
        guide.0.agents.knows(self.agents(false));
        guide
    }

    fn agents(&self, certain: bool) -> Agents {
        let installed = self.installed.iter().map(|&kind| Installed { kind, rules: self.rules(kind) }).collect();
        Agents { installed, certain, path: vec![self.at("bin")] }
    }

    /// 這一次打開 app 時，這幾種的設定資料夾換到別的地方。
    fn launch_moved(&self, edition: Edition, kinds: &[AgentKind], file: &str) -> (Guide, Vec<Written>) {
        let guide = self.open(edition);
        let mut agents = self.agents(true);
        for agent in agents.installed.iter_mut().filter(|agent| kinds.contains(&agent.kind)) {
            agent.rules = self.at(file);
        }
        guide.0.agents.knows(agents);
        let written = guide.start(&connected());
        (guide, written)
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

/// 看過檔案裡有這一段。
fn seen() -> RulesFile {
    RulesFile { seen: true, ..RulesFile::default() }
}

/// 這幾種 agent 在用這個檔案。
fn used_by(kinds: &[AgentKind], file: RulesFile) -> RulesFile {
    RulesFile { agents: kinds.iter().map(|kind| kind.id().to_string()).collect(), ..file }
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
    assert_eq!(computer.known(Claude), Some(used_by(&[Claude], RulesFile { created_file: true, ..seen() })));
    assert_eq!(computer.known(Codex), Some(used_by(&[Codex], seen())));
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

/// 和「＋」的選單不同，這裡 Pi 在 Antigravity 前面。
#[test]
fn the_rules_files_keep_their_own_order() {
    let guide = Computer::with(&AgentKind::ALL).open(V1);
    let order: Vec<AgentKind> = guide.status(false).agents.into_iter().map(|agent| agent.id).collect();
    assert_eq!(order, [Claude, Codex, Pi, Antigravity]);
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
    let computer = Computer::with(&[Claude]);
    let on_with = |kinds: &[AgentKind], file| (Some(Choice { enabled: true }), Some(used_by(kinds, file)));
    let noted = |file| on_with(&[Claude], file);
    let never = || (None, None);
    let off = || (Some(Choice::default()), None);
    let agreed = || noted(RulesFile::default());
    let on = || noted(seen());
    let can_restore = || RulesFile { backup: segment(&v1).map(str::to_string), ..seen() };
    let updated = || noted(can_restore());
    let kept = || noted(RulesFile { skip_version: Some(2), ..seen() });
    // 沒同意過寫進這個檔案，或這一段是 app 移除的。
    let not_agreed = || (Some(Choice { enabled: true }), None);
    // Codex 也用這個檔案，但暫時換到別的資料夾。
    let codex_away = |file| Some(used_by(&[Codex], file));
    // 記得的、檔案的內容、檢查後的內容、檢查後記得的。app 帶的是第 2 版。
    let table = [
        ("沒選過、沒有", never(), OWN, OWN, never()),
        ("沒選過、最新", never(), &v2, &v2, on()),
        ("沒選過、舊的", never(), &v1, &v2, updated()),
        ("沒選過、更新", never(), &v3, &v3, on()),
        ("沒選過、改過", never(), &edited, &edited, on()),
        ("沒選過、壞掉", never(), &broken, &broken, on()),
        ("開、沒寫成功過", agreed(), OWN, &v2, on()),
        ("開、沒寫成功過，但檔案裡有", agreed(), &v2, &v2, on()),
        ("開、沒寫成功過，但檔案裡有改過的", agreed(), &edited, &edited, on()),
        ("開、自己刪掉了", on(), OWN, OWN, off()),
        ("開、自己刪掉了，Codex 還沒換回來", on_with(&[Claude, Codex], can_restore()), OWN, OWN, (off().0, codex_away(seen()))),
        ("開、沒同意過這個檔案：重新詢問", not_agreed(), OWN, OWN, not_agreed()),
        ("開、沒同意過這個檔案，使用者刪掉了", on_with(&[Codex], can_restore()), OWN, OWN, on_with(&[Codex], seen())),
        ("開、沒同意過這個檔案，但裡面有", not_agreed(), &v1, &v2, updated()),
        ("開、舊的", on(), &v1, &v2, updated()),
        ("開、舊的但略過這一版", kept(), &v1, &v1, kept()),
        ("開、最新", on(), &v2, &v2, on()),
        ("開、更新", on(), &v3, &v3, on()),
        ("開、改過", on(), &edited, &edited, on()),
        ("開、壞掉", on(), &broken, &broken, on()),
        ("關、沒有", off(), OWN, OWN, off()),
        ("關、舊的", off(), &v1, &v1, off()),
        ("關、使用者刪掉了，Codex 還沒換回來", (off().0, codex_away(can_restore())), OWN, OWN, (off().0, codex_away(seen()))),
    ];
    for (case, (choice, file), before, after, noted) in table {
        computer.write(Claude, before);
        let settings = |settings: &mut Settings| {
            settings.guide = choice.map(|choice| ("claude".to_string(), choice)).into_iter().collect();
            settings.guide_files = file.map(|file| (computer.rules(Claude), file)).into_iter().collect();
        };
        computer.settings().change(settings).unwrap();
        let (_, written) = computer.launch(V2);
        assert_eq!(computer.content(Claude), after, "{case}");
        assert_eq!(written.len(), usize::from(before != after), "{case}：寫了才通知");
        assert_eq!((computer.choice(Claude), computer.known(Claude)), noted, "{case}");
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

/// 設定檔在打開 app 之後、連上之前才變得讀不到，一樣不知道使用者關過哪些。
#[test]
fn settings_that_break_after_opening_also_stop_the_automatic_writes() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, put("", &V1).unwrap());
    computer.agree(Claude, &computer.rules(Claude), seen());
    let guide = computer.open(V2);
    fs::write(computer.at("settings/settings.json"), "{ not json").unwrap();
    let before = files(&computer.at("home"));
    assert_eq!(guide.start(&connected()), []);
    assert_eq!(files(&computer.at("home")), before);
}

/// 設定存不進去：檔案已經寫好了就要讓使用者知道；要換掉舊的內容時，備份留不下來就不換。
#[test]
fn settings_that_cannot_be_saved_never_hide_a_write_or_lose_the_old_segment() {
    let old = put("", &V1).unwrap();
    for (before, file, after) in [("", RulesFile::default(), put("", &V2).unwrap()), (&old, seen(), old.clone())] {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, before);
        computer.agree(Claude, &computer.rules(Claude), file.clone());
        let guide = computer.open(V2);
        let folder = computer.at("settings");
        fs::set_permissions(folder.join("settings.json"), fs::Permissions::from_mode(0o444)).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
        let written = guide.start(&connected());
        let reason = status_of(&guide, Claude).reason;
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(computer.content(Claude), after);
        assert_eq!((written.len(), reason.is_some()), if after == old { (0, true) } else { (1, false) });
        assert_eq!(computer.known(Claude), Some(used_by(&[Claude], file)), "設定真的沒有存進去");
    }
}

/// 登入 shell 沒有回答時，規則檔可能在別的資料夾：找不到這一段不代表使用者刪掉了。
#[test]
fn an_uncertain_location_is_never_taken_for_a_deleted_segment() {
    let computer = Computer::with(&[Claude, Codex, Pi]);
    for (kind, file) in [(Claude, seen()), (Codex, RulesFile::default()), (Pi, seen())] {
        computer.agree(kind, &computer.rules(kind), file);
    }
    computer.write(Pi, put(OWN, &V1).unwrap());
    let guide = computer.open_uncertain(V2);
    let written = guide.start(&connected());
    assert!(!guide.status(false).certain, "畫面要知道位置只是猜的");
    assert_eq!(written.iter().map(|file| file.id).collect::<Vec<_>>(), [Pi], "看得到舊的那一段就照常換新");
    let noted = (Some(used_by(&[Claude], seen())), Some(used_by(&[Codex], RulesFile::default())));
    assert_eq!((computer.known(Claude), computer.known(Codex)), noted);
    assert_eq!((status_of(&guide, Claude).enabled, status_of(&guide, Codex).enabled), (Some(true), Some(true)));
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

    assert_eq!(guide.apply(&[Claude], false).written, [], "原本就開著，再打開一次不算改變主意");
    assert_eq!(computer.launch(V2).1, []);
    assert_eq!(computer.content(Claude), before);
    // 從別處同步成最新的，不是 app 換新的，沒有東西要還原。
    computer.write(Claude, put(OWN, &V2).unwrap());
    assert!(!status_of(&guide, Claude).can_restore);
    computer.write(Claude, &before);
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

/// 段落曾經被移除過，之前留下的備份不再是「換新之前的內容」。
#[test]
fn a_backup_from_before_is_dropped_when_there_was_nothing_to_replace() {
    let computer = Computer::with(&[Claude]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    let (guide, _) = computer.launch(V2);
    computer.write(Claude, OWN);
    assert_eq!(guide.apply(&[Claude], false).written, [Written { id: Claude, path: computer.rules(Claude), can_restore: false }]);
    assert!(!status_of(&guide, Claude).can_restore);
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

/// 打開開關時檔案裡已經有這一段：沒有東西要寫，但之後刪掉就是使用者不要了。
#[test]
fn a_segment_that_was_already_there_counts_as_seen() {
    let computer = Computer::with(&[Claude]);
    let guide = computer.open(V1);
    computer.write(Claude, put(OWN, &V1).unwrap());
    assert_eq!(guide.apply(&[Claude], false), Applied::default());
    computer.write(Claude, OWN);
    let (guide, written) = computer.launch(V1);
    assert_eq!((written, status_of(&guide, Claude).enabled), (vec![], Some(false)));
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
fn a_reason_that_was_fixed_is_no_longer_shown() {
    let computer = Computer::with(&[Claude]);
    let good = put(OWN, &V1).unwrap();
    let broken = good.replace("<!-- SPECLINK-HERD:END -->", "");
    let set_mode = |mode| fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(mode)).unwrap();
    let guide = computer.open(V1);
    let reason = || status_of(&guide, Claude).reason;

    computer.write(Claude, &broken);
    assert_eq!(guide.disable(Claude), Err("guide.noEnd".to_string()));
    computer.write(Claude, &good);
    assert_eq!(reason(), None, "標記補回來了");

    set_mode(0o444);
    assert!(guide.disable(Claude).is_err());
    assert!(reason().is_some(), "還沒處理之前一直看得到");
    assert!(reason().is_some());
    set_mode(0o644);
    assert_eq!(reason(), None, "權限改好了");

    let settings = computer.at("settings/settings.json");
    fs::create_dir_all(&settings).unwrap();
    assert_eq!(guide.disable(Claude), Err("error.settingsUnreadable".to_string()));
    assert_eq!(reason().as_deref(), Some("error.settingsUnreadable"));
    fs::remove_dir(&settings).unwrap();
    assert_eq!(reason(), None, "設定檔讀得到了");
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
    assert_eq!(computer.known(Claude), None);
}

/// 設定檔讀不到時先停下來：先移除再說失敗的話，畫面說的和檔案不同。
#[test]
fn turning_off_touches_nothing_when_the_settings_cannot_be_read() {
    let computer = Computer::with(&[Claude]);
    let guide = computer.open(V1);
    guide.apply(&[Claude], false);
    let before = files(&computer.at("home"));
    fs::write(computer.at("settings/settings.json"), "{ not json").unwrap();
    assert_eq!(guide.disable(Claude), Err("error.settingsUnreadable".to_string()));
    assert_eq!(files(&computer.at("home")), before);
}

/// 刪掉這一段又在設定頁打開，這次卻寫不進去：下次再試，也仍記得檔案是 app 建立的。
#[test]
fn turning_on_again_after_deleting_the_segment_is_retried() {
    let computer = Computer::with(&[Claude]);
    let guide = computer.open(V1);
    guide.apply(&[Claude], false);
    computer.write(Claude, "");
    let set_mode = |mode| fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o444);
    assert_eq!(guide.apply(&[Claude], false).failed.len(), 1);
    set_mode(0o644);
    let (guide, written) = computer.launch(V1);
    assert_eq!(written.len(), 1);
    guide.disable(Claude).unwrap();
    assert!(!computer.rules(Claude).exists());
}

/// 更新過一次之後，仍記得檔案是 app 建立的。
#[test]
fn a_file_the_app_made_is_still_deleted_after_an_update() {
    let computer = Computer::with(&[Claude]);
    computer.open(V1).apply(&[Claude], false);
    let (guide, written) = computer.launch(V2);
    assert_eq!(written.len(), 1);
    guide.disable(Claude).unwrap();
    assert!(!computer.rules(Claude).exists());
}

// 使用者以 CLAUDE_CONFIG_DIR 或 CODEX_HOME 換了資料夾。

impl Computer {
    /// 同意過，寫在現在用的資料夾以外的地方，那個檔案是 app 建立的。
    fn moved(&self, kind: AgentKind) {
        self.agree(kind, &self.at("moved/rules.md"), RulesFile { created_file: true, ..seen() });
    }
}

/// 使用者沒看過新的位置，先問過才寫。
#[test]
fn a_new_place_is_asked_about_before_anything_is_written() {
    let computer = Computer::with(&[Claude]);
    computer.moved(Claude);
    let before = files(&computer.at("home"));
    let (guide, written) = computer.launch(V1);
    assert_eq!((written, files(&computer.at("home"))), (vec![], before));
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.state), (None, State::Absent));
    assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
    assert_eq!(computer.launch(V1).1, []);
}

/// 兩種連到同一個檔案又一起換了位置：先關掉一種，不表示另一種同意寫到新的位置。
#[test]
fn turning_one_off_in_a_new_place_does_not_agree_for_the_other() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.link_codex_to_claude();
    computer.moved(Claude);
    computer.moved(Codex);
    computer.open(V1).disable(Claude).unwrap();
    let (guide, written) = computer.launch(V1);
    assert_eq!((written, status_of(&guide, Codex).enabled), (vec![], None));
}

/// 新的位置已經有這一段，或只是猜的位置，都不算換過：開關仍是開著的。
#[test]
fn an_agent_stays_on_when_the_new_place_has_the_segment_or_is_only_a_guess() {
    for (content, certain) in [(put(OWN, &V1).unwrap(), true), (OWN.to_string(), false)] {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, content);
        computer.moved(Claude);
        let guide = if certain { computer.open(V1) } else { computer.open_uncertain(V1) };
        assert_eq!(status_of(&guide, Claude).enabled, Some(true), "{certain}");
    }
}

/// 只是暫時換到別的資料夾，還沒回答就換回來：和沒換過一樣。
#[test]
fn moving_away_and_back_without_answering_changes_nothing() {
    let away = |computer: &Computer| {
        let (guide, written) = computer.launch_moved(V2, &[Claude], "away/CLAUDE.md");
        assert_eq!(written, []);
        assert_eq!(status_of(&guide, Claude).enabled, None);
        assert!(!computer.at("away").exists());
    };
    // 更新過、可以還原；檔案是 app 建立的。
    let computer = Computer::with(&[Claude]);
    computer.open(V1).apply(&[Claude], false);
    assert_eq!(computer.launch(V2).1.len(), 1);
    away(&computer);
    let (guide, written) = computer.launch(V2);
    assert_eq!((written, status_of(&guide, Claude).can_restore), (vec![], true));
    // 還原過，不要再換成這一版。
    guide.restore(Claude).unwrap();
    away(&computer);
    let (guide, written) = computer.launch(V2);
    assert_eq!((written, status_of(&guide, Claude).kept), (vec![], true));
    guide.disable(Claude).unwrap();
    assert!(!computer.rules(Claude).exists());
}

/// 「檔案是 app 建立的」說的是舊的那一個。
#[test]
fn a_file_in_a_new_place_is_not_taken_for_one_the_app_made() {
    // 新的位置原本就有一個空檔案，在設定頁打開；或已經有這一段。
    for (content, turn_on) in [(String::new(), true), (put("", &V1).unwrap(), false)] {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, content);
        computer.moved(Claude);
        let guide = computer.open(V1);
        if turn_on {
            assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
        }
        guide.disable(Claude).unwrap();
        assert_eq!(computer.content(Claude), "", "{turn_on}");
    }
}

/// 同意寫在新的位置但沒寫成功：下次再試，不是使用者刪掉的，也不用再問。
#[test]
fn a_failed_write_in_a_new_place_is_tried_again() {
    let computer = Computer::with(&[Claude]);
    computer.moved(Claude);
    computer.write(Claude, b"\xff\xfe\x00");
    assert_eq!(computer.open(V1).apply(&[Claude], false).failed.len(), 1);
    computer.write(Claude, OWN);
    assert_eq!(computer.launch(V1).1.len(), 1);
    assert_eq!(computer.content(Claude), put(OWN, &V1).unwrap());
}

// 有些人讓 Codex 的規則檔連到 Claude Code 的同一個檔案。

#[test]
fn turning_one_off_keeps_a_segment_another_agent_shares() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    computer.link_codex_to_claude();
    let guide = computer.open(V1);
    assert_eq!(guide.apply(&[Claude, Codex], false).written.len(), 1, "同一個檔案只寫一次");
    guide.disable(Codex).unwrap();
    assert_eq!(status_of(&guide, Claude).state, State::Current);
    assert_eq!(status_of(&guide, Codex).enabled, Some(false));
    guide.disable(Claude).unwrap();
    assert_eq!(computer.content(Claude), OWN);
}

/// 兩種都同意了但還沒寫成功：關掉一種，另一種下次仍會再試。
#[test]
fn turning_one_off_does_not_stop_the_other_from_trying_again() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    computer.link_codex_to_claude();
    let set_mode = |mode| fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o444);
    let guide = computer.open(V1);
    assert_eq!(guide.apply(&[Claude, Codex], false).failed.len(), 2);
    guide.disable(Claude).unwrap();
    set_mode(0o644);
    let written: Vec<_> = computer.launch(V1).1.iter().map(|file| file.id).collect();
    assert_eq!(written, [Codex]);
}

/// 從另一台電腦同步過來、還沒連上 herdr-core：沒選過但檔案裡有，也算開著。
#[test]
fn a_shared_segment_stays_for_an_agent_that_only_looks_turned_on() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    let guide = computer.open(V1);
    guide.disable(Codex).unwrap();
    assert_eq!(computer.content(Claude), put(OWN, &V1).unwrap());
    let claude = status_of(&guide, Claude);
    assert_eq!((claude.enabled, claude.state), (Some(true), State::Current));
}

#[test]
fn a_shared_file_the_app_made_is_deleted_when_the_last_one_is_turned_off() {
    for order in [[Claude, Codex], [Codex, Claude]] {
        // 兩種都選過，或只選過先關掉的那一種：另一種因為檔案裡有這一段，也算開著。
        for chosen in [&order[..], &order[..1]] {
            let computer = Computer::with(&[Claude, Codex]);
            computer.link_codex_to_claude();
            let guide = computer.open(V1);
            guide.apply(chosen, false);
            guide.disable(order[0]).unwrap();
            assert!(computer.rules(Claude).exists(), "{order:?} {chosen:?}");
            assert_eq!(status_of(&guide, order[1]).enabled, Some(true));
            guide.disable(order[1]).unwrap();
            assert!(!computer.rules(Claude).exists(), "{order:?} {chosen:?}");
        }
    }
}

/// 交給還沒選過的那一種之後，它和自己選過的一樣：略過的版本仍然略過，使用者刪掉的也不會寫回去。
#[test]
fn an_agent_that_only_looks_turned_on_takes_over_what_is_known_about_the_file() {
    let computer = Computer::with(&[Claude, Codex]);
    let old = put(OWN, &V1).unwrap();
    computer.write(Claude, &old);
    computer.link_codex_to_claude();
    let kept = RulesFile { skip_version: Some(2), ..seen() };
    computer.agree(Claude, &computer.rules(Claude), kept.clone());
    computer.open(V2).disable(Claude).unwrap();
    assert_eq!((computer.choice(Codex), computer.known(Codex)), (Some(Choice { enabled: true }), Some(used_by(&[Codex], kept))));
    assert_eq!(computer.launch(V2).1, []);
    assert_eq!(computer.content(Claude), old);

    computer.write(Claude, OWN);
    assert_eq!(computer.launch(V3).1, []);
    assert_eq!(computer.content(Claude), OWN);
}

#[test]
fn restoring_a_shared_file_holds_for_every_agent_that_uses_it() {
    let before = put(OWN, &V1).unwrap();
    for kind in [Claude, Codex] {
        let computer = Computer::with(&[Claude, Codex]);
        computer.write(Claude, &before);
        computer.link_codex_to_claude();
        let (guide, written) = computer.launch(V2);
        assert_eq!(written.len(), 1, "同一個檔案只換一次");
        guide.restore(kind).unwrap();
        for kind in [Claude, Codex] {
            let status = status_of(&guide, kind);
            assert_eq!((status.state, status.kept, status.can_restore), (State::Outdated, true, false), "{kind:?}");
        }
        assert_eq!(computer.launch(V2).1, [], "重開後不再換成同一版");
        assert_eq!(computer.content(Claude), before);

        // 關掉按還原的那一個，或重新打開另一個，都不會讓這一版又寫進去。
        let guide = computer.open(V2);
        guide.disable(kind).unwrap();
        assert_eq!(computer.launch(V2).1, []);
        assert_eq!(guide.apply(&[kind], false).written, []);
        assert_eq!(computer.content(Claude), before);
        assert_eq!(computer.launch(V3).1.len(), 1);
    }
}

#[test]
fn keeping_a_shared_segment_holds_for_every_agent_that_uses_it() {
    let computer = Computer::with(&[Claude, Codex]);
    let edited = with_own_line(&put(OWN, &V1).unwrap());
    computer.write(Claude, &edited);
    computer.link_codex_to_claude();
    let (guide, _) = computer.launch(V2);
    guide.keep_mine(Codex).unwrap();
    assert!(status_of(&guide, Claude).kept && status_of(&guide, Codex).kept);
    // 改變主意換成新的，兩種都不再是保留。
    guide.apply(&[Claude], true);
    computer.write(Claude, with_own_line(&computer.content(Claude)));
    assert!(!status_of(&guide, Claude).kept && !status_of(&guide, Codex).kept);
}

/// 只開 Codex 的時候更新過一次，之後兩種都開著又更新：還原要回到最近的那一版。
#[test]
fn a_shared_file_is_restored_to_the_latest_backup() {
    for kind in [Claude, Codex] {
        let computer = Computer::with(&[Claude, Codex]);
        computer.write(Claude, put(OWN, &V1).unwrap());
        computer.link_codex_to_claude();
        computer.open(V1).disable(Claude).unwrap();
        computer.launch(V2).0.apply(&[Claude], false);
        let (guide, written) = computer.launch(V3);
        assert_eq!(written.len(), 1);
        guide.restore(kind).unwrap();
        assert_eq!(computer.content(Claude), put(OWN, &V2).unwrap(), "{kind:?}");
    }
}

/// 更新過之後自己刪掉了這一段：再打開時是重新寫入，沒有更早的內容可以還原。
#[test]
fn nothing_can_be_restored_after_the_user_deleted_the_segment() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    let (guide, _) = computer.launch(V2);
    assert!(status_of(&guide, Claude).can_restore && status_of(&guide, Codex).can_restore);
    computer.write(Claude, OWN);
    let (guide, _) = computer.launch(V2);
    for kind in [Claude, Codex] {
        assert_eq!(status_of(&guide, kind).enabled, Some(false));
    }
    guide.apply(&[Claude], false);
    guide.apply(&[Codex], false);
    for kind in [Claude, Codex] {
        assert!(!status_of(&guide, kind).can_restore, "{kind:?}");
    }
}

/// 整個檔案都刪掉了，由連結過來的那一種重新打開：也是重新寫入。
#[test]
fn nothing_can_be_restored_after_the_whole_file_was_deleted() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    let (guide, _) = computer.launch(V2);
    fs::remove_file(computer.rules(Claude)).unwrap();
    assert_eq!(guide.apply(&[Codex], false).written.len(), 1);
    assert!(!status_of(&guide, Claude).can_restore && !status_of(&guide, Codex).can_restore);
}

/// 刪掉其中一種的段落，不影響有自己檔案的另一種。
#[test]
fn deleting_one_segment_leaves_the_other_agent_alone() {
    let computer = Computer::both_updated();
    computer.write(Claude, OWN);
    let (guide, _) = computer.launch(V2);
    let (claude, codex) = (status_of(&guide, Claude), status_of(&guide, Codex));
    assert_eq!((claude.enabled, codex.enabled, codex.can_restore), (Some(false), Some(true), true));
}

/// 兩種都還沒選過，舊的段落在 app 打開之後才從別處同步進來：替另一種留的備份也要一起丟掉。
#[test]
fn nothing_can_be_restored_for_an_agent_that_was_never_chosen() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.link_codex_to_claude();
    let (guide, _) = computer.launch(V2);
    computer.write(Claude, put(OWN, &V1).unwrap());
    assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
    computer.write(Claude, OWN);
    let (guide, _) = computer.launch(V2);
    guide.apply(&[Claude], false);
    assert!(!status_of(&guide, Claude).can_restore && !status_of(&guide, Codex).can_restore);
}

/// 刪掉的段落之後又從別處回來（例如同步）：備份不再是「換新之前的內容」，打開開關也一樣。
#[test]
fn a_deleted_segment_that_comes_back_cannot_be_restored() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    computer.launch(V2);
    computer.write(Claude, OWN);
    computer.launch(V2);
    computer.write(Claude, put(OWN, &V2).unwrap());
    let (guide, _) = computer.launch(V2);
    for on in [false, true] {
        if on {
            guide.apply(&[Claude, Codex], false);
        }
        for kind in [Claude, Codex] {
            let status = status_of(&guide, kind);
            assert_eq!((status.enabled, status.can_restore), (Some(on), false), "{kind:?}");
            assert_eq!(guide.restore(kind), Err("guide.nothingToRestore".to_string()));
        }
    }
}

/// 一種關著，另一種用同一個檔案更新過：關著的那一種沒有東西要比較或還原，還原也不能把它打開。
#[test]
fn an_agent_that_is_off_has_nothing_to_restore() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    computer.open(V1).disable(Codex).unwrap();
    let (guide, _) = computer.launch(V2);
    assert!(status_of(&guide, Claude).can_restore);
    assert!(!status_of(&guide, Codex).can_restore);
    assert_eq!(guide.diff(Codex), Err("guide.nothingToCompare".to_string()));
    assert_eq!(guide.restore(Codex), Err("guide.nothingToRestore".to_string()));
    assert_eq!(status_of(&guide, Codex).enabled, Some(false));
}

/// 「還原」與「保留我的」說的是舊的那個檔案，不跟到新的位置；段落在還沒回答時才出現也一樣。
#[test]
fn what_was_decided_about_a_file_does_not_follow_to_another() {
    let computer = Computer::with(&[Claude, Codex]);
    for kind in [Claude, Codex] {
        computer.write(kind, put(OWN, &V1).unwrap());
    }
    let (guide, _) = computer.launch(V2);
    guide.restore(Codex).unwrap();
    let (guide, _) = computer.launch_moved(V2, &[Claude, Codex], "shared/rules.md");
    assert_eq!(guide.apply(&[Claude, Codex], false).written.len(), 1);
    let file = computer.at("shared/rules.md");
    fs::write(&file, with_own_line(&fs::read_to_string(&file).unwrap())).unwrap();
    assert!(!status_of(&guide, Claude).kept && !status_of(&guide, Codex).kept);
    fs::write(&file, put(OWN, &V1).unwrap()).unwrap();
    assert_eq!(computer.launch_moved(V2, &[Claude, Codex], "shared/rules.md").1.len(), 1, "舊的照常換新");

    computer.launch_moved(V2, &[Claude], "later/CLAUDE.md");
    fs::create_dir_all(computer.at("later")).unwrap();
    fs::write(computer.at("later/CLAUDE.md"), put(OWN, &V2).unwrap()).unwrap();
    let (guide, _) = computer.launch_moved(V2, &[Claude], "later/CLAUDE.md");
    let status = status_of(&guide, Claude);
    assert_eq!((status.enabled, status.can_restore), (Some(true), false));
}

/// 共用檔案的兩種只有一種暫時換走，這段期間檔案又更新了：換回來時兩種看到的一樣。
#[test]
fn an_agent_that_was_away_restores_to_the_latest_backup() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    computer.launch(V2);
    assert_eq!(computer.launch_moved(V3, &[Codex], "away/AGENTS.md").1.len(), 1);
    let (guide, _) = computer.launch(V3);
    assert!(status_of(&guide, Claude).can_restore && status_of(&guide, Codex).can_restore);
    guide.restore(Codex).unwrap();
    assert_eq!(computer.content(Claude), put(OWN, &V2).unwrap());

    // 換走的時候關掉再打開：是重新寫入的，沒有更早的內容。
    let (guide, _) = computer.launch_moved(V3, &[Codex], "away/AGENTS.md");
    guide.disable(Claude).unwrap();
    assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
    let (guide, _) = computer.launch(V3);
    assert!(!status_of(&guide, Claude).can_restore && !status_of(&guide, Codex).can_restore);
}

/// 兩種原本各有自己的規則檔，在其中一種按過「還原」或「保留我的」之後連成同一個：選擇仍然有效。
#[test]
fn a_choice_about_a_file_holds_after_another_agent_is_linked_to_it() {
    for (chosen, other) in [(Codex, Claude), (Claude, Codex)] {
        for (restored, moved) in [(true, false), (true, true), (false, false), (false, true)] {
            let computer = Computer::both_updated();
            let guide = computer.open(V2);
            if restored {
                guide.restore(chosen).unwrap();
            } else {
                computer.write(chosen, with_own_line(&computer.content(chosen)));
                guide.keep_mine(chosen).unwrap();
            }
            let content = computer.content(chosen);
            let mut file = computer.rules(chosen);
            if moved {
                // 搬到別的地方，兩種都連過去。
                fs::copy(&file, computer.at("dotfiles.md")).unwrap();
                file = computer.at("dotfiles.md");
                computer.link(chosen, &file);
            }
            computer.link(other, &file);
            let (guide, written) = computer.launch(V2);
            assert_eq!((written, computer.content(chosen)), (vec![], content), "{chosen:?} {restored} {moved}");
            assert!(status_of(&guide, Claude).kept && status_of(&guide, Codex).kept, "{chosen:?} {restored} {moved}");
        }
    }
}

/// 連到另一種的檔案之後，看的是那個檔案的紀錄，不是自己原本那個檔案的。
#[test]
fn an_agent_linked_to_another_file_sees_what_is_known_about_that_file() {
    for (link, file) in [(Codex, Claude), (Claude, Codex)] {
        let computer = Computer::both_updated();
        computer.open(V2).restore(link).unwrap();
        computer.link(link, &computer.rules(file));
        let (guide, _) = computer.launch(V2);
        for kind in [Claude, Codex] {
            assert!(status_of(&guide, kind).can_restore, "{link:?} {kind:?}");
        }
        computer.write(file, with_own_line(&computer.content(file)));
        assert!(!status_of(&guide, Claude).kept && !status_of(&guide, Codex).kept, "{link:?}");
    }
}

/// 有些編輯器存檔時會把連結換成一般的檔案：那是另一個檔案了，照常換新，舊的內容可以還原。
#[test]
fn a_link_that_became_a_copy_is_another_file() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    computer.launch(V2).0.restore(Claude).unwrap();
    fs::remove_file(computer.rules(Codex)).unwrap();
    fs::copy(computer.rules(Claude), computer.rules(Codex)).unwrap();
    let (guide, written) = computer.launch(V2);
    assert_eq!(written, [Written { id: Codex, path: computer.rules(Codex), can_restore: true }]);
    assert!(status_of(&guide, Claude).kept, "原本的檔案不受影響");
}

/// 規則檔是連結，之後改指到另一個檔案（例如換一份 dotfiles）：舊檔案的紀錄不跟過去，改回來時還在。
#[test]
fn a_link_that_points_to_another_file_starts_over() {
    // 一開始就是連結，或原本是一般的檔案、搬走之後才改成連結。
    for linked_from_the_start in [true, false] {
        let computer = Computer::with(&[Claude]);
        let (work, personal) = (computer.at("work.md"), computer.at("personal.md"));
        computer.write(Claude, "");
        fs::remove_file(computer.rules(Claude)).unwrap();
        if linked_from_the_start {
            symlink(&work, computer.rules(Claude)).unwrap();
        }
        computer.open(V1).apply(&[Claude], false);
        if !linked_from_the_start {
            fs::rename(computer.rules(Claude), &work).unwrap();
            symlink(&work, computer.rules(Claude)).unwrap();
        }
        computer.launch(V2).0.restore(Claude).unwrap();
        let restored = fs::read_to_string(&work).unwrap();

        // 沒有這一段：先問。
        fs::write(&personal, OWN).unwrap();
        computer.link(Claude, &personal);
        let (guide, written) = computer.launch(V2);
        assert_eq!((written, status_of(&guide, Claude).enabled), (vec![], None));
        // 最新的，但不是 app 換新的：沒有東西要還原。
        fs::write(&personal, put("", &V2).unwrap()).unwrap();
        let status = status_of(&computer.launch(V2).0, Claude);
        assert_eq!((status.enabled, status.can_restore), (Some(true), false));
        // 舊的：照常換新。
        fs::write(&personal, put("", &V1).unwrap()).unwrap();
        assert_eq!(computer.launch(V2).1.len(), 1);

        computer.link(Claude, &work);
        let (guide, written) = computer.launch(V2);
        assert_eq!((written, status_of(&guide, Claude).kept), (vec![], true));
        assert_eq!(fs::read_to_string(&work).unwrap(), restored);

        // 不是 app 建立的檔案，關掉時留著。
        computer.link(Claude, &personal);
        computer.launch(V2).0.disable(Claude).unwrap();
        assert_eq!(fs::read_to_string(&personal).unwrap(), "");
    }
}

/// 換掉的是整個設定資料夾（連到新的資料夾）：看的是新資料夾裡那個檔案的紀錄。
#[test]
fn a_folder_that_became_a_link_shows_what_is_known_about_the_new_file() {
    let computer = Computer::with(&[Codex]);
    computer.write(Codex, put(OWN, &V1).unwrap());
    computer.launch(V2).0.restore(Codex).unwrap();
    fs::create_dir_all(computer.at("new")).unwrap();
    fs::write(computer.at("new/AGENTS.md"), put(OWN, &V1).unwrap()).unwrap();
    assert_eq!(computer.launch_moved(V2, &[Codex], "new/AGENTS.md").1.len(), 1);
    fs::remove_dir_all(computer.at("home/.codex")).unwrap();
    symlink(computer.at("new"), computer.at("home/.codex")).unwrap();
    assert!(status_of(&computer.launch(V2).0, Codex).can_restore);
}

/// 各有自己的規則檔之後才連成同一個：段落不在了之後，兩種原本的備份與紀錄都不算數。
#[test]
fn nothing_is_left_of_either_record_after_two_files_became_one() {
    for (link, file) in [(Codex, Claude), (Claude, Codex)] {
        for turned_off in [true, false] {
            let computer = Computer::both_updated();
            computer.link(link, &computer.rules(file));
            let (guide, _) = computer.launch(V2);
            if turned_off {
                guide.disable(link).unwrap();
                guide.disable(file).unwrap();
            }
            computer.write(file, OWN);
            computer.launch(V2);
            computer.write(file, put(OWN, &V2).unwrap());
            let (guide, _) = computer.launch(V2);
            guide.apply(&[Claude, Codex], false);
            for kind in [Claude, Codex] {
                let status = status_of(&guide, kind);
                assert_eq!((status.enabled, status.can_restore), (Some(true), false), "{link:?} {turned_off} {kind:?}");
            }
        }
        // 換走的時候另一種關掉了：換回來要先問。
        let computer = Computer::both_updated();
        computer.link(link, &computer.rules(file));
        computer.launch(V2);
        computer.launch_moved(V2, &[link], "away/rules.md").0.disable(file).unwrap();
        assert_eq!(status_of(&computer.launch(V2).0, link).enabled, None, "{link:?}");
    }
}

/// 換到別的資料夾之後，舊檔案裡的段落刪掉又回來：不論那時是關著還是同意了新的位置，都不能還原。
#[test]
fn a_backup_in_an_old_place_does_not_outlive_its_segment() {
    for (agreed, opened) in [(true, true), (false, true), (false, false)] {
        let computer = Computer::with(&[Claude]);
        computer.write(Claude, put(OWN, &V1).unwrap());
        computer.launch(V2);
        let (guide, _) = computer.launch_moved(V2, &[Claude], "away/CLAUDE.md");
        if agreed {
            guide.apply(&[Claude], false);
        } else {
            guide.disable(Claude).unwrap();
        }
        computer.write(Claude, OWN);
        if opened {
            let status = status_of(&computer.launch(V2).0, Claude);
            assert_eq!(status.enabled, Some(false), "{agreed}：使用者自己刪掉的，不再問");
        }
        computer.write(Claude, put(OWN, &V2).unwrap());
        let (guide, _) = computer.launch(V2);
        guide.apply(&[Claude], false);
        let status = status_of(&guide, Claude);
        assert_eq!((status.enabled, status.can_restore), (Some(true), false), "{agreed} {opened}");
    }
}

/// 在別的資料夾關掉之後換回來：app 建立的檔案，移除後沒有內容時照樣刪除。
#[test]
fn a_file_the_app_created_is_still_deleted_after_being_turned_off_elsewhere() {
    let computer = Computer::with(&[Claude]);
    computer.open(V1).apply(&[Claude], false);
    computer.launch_moved(V1, &[Claude], "away/CLAUDE.md").0.disable(Claude).unwrap();
    let (guide, _) = computer.launch(V1);
    guide.apply(&[Claude], false);
    guide.disable(Claude).unwrap();
    assert!(!computer.rules(Claude).exists());
}

/// 不分大小寫的磁碟上，連結的大小寫可以和真正的檔名不同，仍是同一個檔案。
#[test]
fn a_link_written_in_another_case_still_shares_the_file() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    let other_case = computer.at("home/.claude/claude.md");
    if !other_case.exists() {
        return; // 分大小寫的磁碟沒有這種情況。
    }
    fs::create_dir_all(computer.at("home/.codex")).unwrap();
    symlink(other_case, computer.rules(Codex)).unwrap();
    let guide = computer.open(V1);
    guide.apply(&[Claude, Codex], false);
    guide.disable(Claude).unwrap();
    assert_eq!(status_of(&guide, Codex).state, State::Current);
}

/// 還原過之後換走，這段期間另一種關掉又打開：換回來時仍然是還原過的內容。
#[test]
fn a_choice_holds_while_the_agent_that_made_it_is_away() {
    let computer = Computer::with(&[Claude, Codex]);
    let old = put(OWN, &V1).unwrap();
    computer.write(Claude, &old);
    computer.link_codex_to_claude();
    let (guide, _) = computer.launch(V2);
    guide.restore(Claude).unwrap();
    guide.disable(Codex).unwrap();
    let (guide, _) = computer.launch_moved(V2, &[Claude], "away/CLAUDE.md");
    assert_eq!(guide.apply(&[Codex], false).written, []);
    let (guide, written) = computer.launch(V2);
    assert_eq!((written, status_of(&guide, Claude).kept), (vec![], true));
    assert_eq!(computer.content(Claude), old);
}

/// 換走的時候，使用者刪掉了這一段：不論另一種那時是開是關，換回來都是關的，不再問。
#[test]
fn a_segment_deleted_while_an_agent_is_away_turns_it_off_when_it_comes_back() {
    for other_is_on in [true, false] {
        let computer = Computer::with(&[Claude, Codex]);
        computer.write(Claude, put(OWN, &V1).unwrap());
        computer.link_codex_to_claude();
        let (guide, _) = computer.launch(V2);
        if !other_is_on {
            guide.disable(Codex).unwrap();
        }
        computer.write(Claude, OWN);
        computer.launch_moved(V2, &[Claude], "away/CLAUDE.md");
        let (guide, _) = computer.launch(V2);
        for kind in [Claude, Codex] {
            assert_eq!(status_of(&guide, kind).enabled, Some(false), "{other_is_on} {kind:?}");
        }
    }
}

/// 換走的那一種仍算在用：另一種重新寫入之後使用者又刪掉，它換回來時也是關的。
#[test]
fn writing_again_keeps_the_agent_that_is_away() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, put(OWN, &V1).unwrap());
    computer.link_codex_to_claude();
    computer.launch(V1);
    computer.write(Claude, OWN);
    let (guide, _) = computer.launch_moved(V1, &[Codex], "away/AGENTS.md");
    assert_eq!(guide.apply(&[Claude], false).written.len(), 1);
    computer.write(Claude, OWN);
    computer.launch_moved(V1, &[Codex], "away/AGENTS.md");
    assert_eq!(status_of(&computer.launch(V1).0, Codex).enabled, Some(false));
}

/// 同上，但換走的方式是把設定資料夾改名搬走，之後又搬回來。
#[test]
fn a_folder_that_was_renamed_and_back_is_asked_about_when_the_app_removed_the_segment() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    computer.link_codex_to_claude();
    computer.open(V1).apply(&[Claude, Codex], false);
    fs::rename(computer.at("home/.codex"), computer.at("aside")).unwrap();
    computer.launch_moved(V1, &[Codex], "away/AGENTS.md").0.disable(Claude).unwrap();
    fs::rename(computer.at("aside"), computer.at("home/.codex")).unwrap();
    assert_eq!(status_of(&computer.launch(V1).0, Codex).enabled, None);
}

/// 換走的時候，另一種關掉了：段落是 app 移除的，不是使用者刪的，換回來要先問。
#[test]
fn a_segment_the_app_removed_is_not_taken_for_one_the_user_deleted() {
    let computer = Computer::with(&[Claude, Codex]);
    computer.write(Claude, OWN);
    computer.link_codex_to_claude();
    computer.open(V1).apply(&[Claude, Codex], false);
    let (guide, _) = computer.launch_moved(V1, &[Codex], "away/AGENTS.md");
    guide.disable(Claude).unwrap();
    let (guide, written) = computer.launch(V1);
    assert_eq!((written, computer.content(Claude).as_str()), (vec![], OWN));
    let enabled = |kind| status_of(&guide, kind).enabled;
    assert_eq!((enabled(Claude), enabled(Codex)), (Some(false), None));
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
            "certain": true,
            "agents": [{
                "id": "claude",
                "path": computer.rules(Claude),
                "enabled": null,
                "state": "absent",
                "edited": false,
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
    assert_eq!(rewrite(&link, add_segment), Ok(Outcome::Created));
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("../../dotfiles/CLAUDE.md"));
    assert_eq!(fs::read_to_string(&real).unwrap(), put("", &V1).unwrap());

    fs::write(&real, OWN).unwrap();
    assert_eq!(rewrite(&link, add_segment), Ok(Outcome::Changed));
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), put(OWN, &V1).unwrap());
}

#[test]
fn permissions_are_kept_and_nothing_is_left_behind() {
    let computer = Computer::with(&[]);
    for mode in [0o600, 0o664] {
        computer.write(Claude, OWN);
        fs::set_permissions(computer.rules(Claude), fs::Permissions::from_mode(mode)).unwrap();
        rewrite(&computer.rules(Claude), add_segment).unwrap();
        assert_eq!(fs::metadata(computer.rules(Claude)).unwrap().permissions().mode() & 0o777, mode);
    }
    assert_eq!(files(&computer.at("home")).len(), 1, "沒有留下暫存檔");
}

/// 新檔案和一般程式建立的一樣，不是暫存檔的 0600。
#[test]
fn a_new_file_has_the_usual_permissions() {
    let computer = Computer::with(&[]);
    let usual = computer.at("home/.claude/usual");
    rewrite(&computer.rules(Claude), add_segment).unwrap();
    fs::write(&usual, "").unwrap();
    let mode = |file: &Path| fs::metadata(file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&computer.rules(Claude)), mode(&usual));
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
    assert_eq!(rewrite_with(&computer.rules(Claude), add_segment, meanwhile), Ok(Outcome::Changed));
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
    assert_eq!(rewrite_with(&computer.rules(Claude), add_segment, always), Err("guide.busy".to_string()));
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
    let outcome = rewrite_with(&computer.rules(Claude), only_outdated, || computer.write(Claude, &edited));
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
    let result = rewrite(&computer.rules(Claude), add_segment);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err());
    assert_eq!(computer.content(Claude), OWN);
}
