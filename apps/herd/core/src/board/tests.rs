use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use serde_json::{json, Value};

use super::*;
use crate::branches::tests::{commit, git};
use crate::link::fake_core::FakeCore;
use crate::tests::{listed, open, Setup};

pub(crate) fn write(project: &Path, path: &str, text: &str) {
    let path = project.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// 規格在本機、開著 worktree 流程的專案。
pub(crate) fn project(root: &Path, name: &str) -> PathBuf {
    let project = root.join(name);
    write(&project, ".speclink.yaml", "tools:\n  - claude\n");
    write(&project, "speclink/config.yaml", "schema: spec-driven\nworktree: true\n");
    project
}

/// `done` 是每一項任務有沒有做完。
pub(crate) fn change(project: &Path, name: &str, meta: &str, done: &[bool]) {
    let tasks: String = (1..).zip(done).map(|(n, done)| format!("- [{}] 1.{n} 任務\n", if *done { "x" } else { " " })).collect();
    let folder = format!("speclink/changes/{name}");
    write(project, &format!("{folder}/.meta.yaml"), &format!("schema: spec-driven\ncreated: 2026-07-01\n{meta}"));
    write(project, &format!("{folder}/proposal.md"), "## Why\n\n客戶要整批匯出。\n");
    write(project, &format!("{folder}/tasks.md"), &format!("## 1. 匯出\n\n{tasks}"));
}

pub(crate) fn discussion(project: &Path, slug: &str) {
    let head = format!("---\ntopic: 匯出\nslug: {slug}\nstatus: open\ncreated: 2026-07-01\n---\n");
    write(project, &format!("speclink/discussions/{slug}.md"), &head);
}

/// 有結論的討論，分成 `add-export-page`、`add-export-history` 與 `add-export-mail` 三刀；`waits` 是第二刀的條目裡，註明它在等什麼的那一行。
pub(crate) fn concluded(project: &Path, slug: &str, waits: &str) {
    discussion(project, slug);
    let record = project.join(format!("speclink/discussions/{slug}.md"));
    let head = fs::read_to_string(&record).unwrap();
    let rounds = "## Rounds\n\n- **cut 1 `add-export-page`**\n  - **Waits for**: 還在談的時候寫的\n";
    let cuts = format!(
        "- **cut 1 `add-export-page`**：匯出頁\n  - 放在設定裡\n- **cut 2 `add-export-history`**：匯出紀錄\n  - 留 30 天\n\n{waits}  - 可以刪除\n- **cut 3 `add-export-mail`**：寄出\n"
    );
    let conclusion = format!("## Conclusion\n\n**Decision**: 分三刀。\n{cuts}**Rationale**: 先有頁面。\n");
    fs::write(record, format!("{head}\n{rounds}\n{conclusion}")).unwrap();
}

/// 清單上有 `acme-web` 的 app；`prepare` 在打開之前擺好它的檔案。
pub(crate) fn with_web(prepare: impl FnOnce(&FakeCore, &Path)) -> (Setup, PathBuf) {
    let setup = open(FakeCore::start(), |core, root| {
        let web = project(root, "acme-web");
        prepare(core, &web);
        listed(root, &[&web]);
    });
    setup.state();
    let web = setup.root.join("acme-web");
    (setup, web)
}

/// 把專案目前的檔案提交，再替這個變更開一個 worktree。
pub(crate) fn in_worktree(project: &Path, change: &str) {
    git(project, &["init", "--quiet"]);
    git(project, &["add", "."]);
    commit(project);
    let (branch, copy) = (format!("speclink/{change}"), format!("../acme-web.worktrees/{change}"));
    git(project, &["worktree", "add", "--quiet", "-b", &branch, &copy]);
}

/// `acme-web` 替這個變更開的 worktree。
pub(crate) fn worktree(project: &Path, change: &str) -> PathBuf {
    project.with_file_name("acme-web.worktrees").join(change)
}

fn read(setup: &Setup, project: &Path) -> Value {
    serde_json::to_value(setup.herd.board(project).unwrap()).unwrap()
}

fn names(board: &Value) -> Vec<&str> {
    board["changes"].as_array().unwrap().iter().map(|change| change["name"].as_str().unwrap()).collect()
}

#[test]
fn a_board_has_everything_the_desktop_board_has() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "started_at: 2026-07-02\n", &[true, false]);
        change(web, "add-team-invites", "depends_on: bulk-export\n", &[false]);
        change(web, "archive/2026-06-30-cleanup", "", &[true]);
        discussion(web, "export-format");
    });
    let board = read(&setup, &web);
    let keys: Vec<_> = board.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["archivedChanges", "changes", "discussions", "next", "planError", "specDir", "unpromotedCuts", "worktree"]
    );
    let desktop = query::list_changes_at(&web);
    for key in ["changes", "planError", "next", "unpromotedCuts"] {
        assert_eq!(board[key], desktop[key], "{key}");
    }
    assert_eq!(names(&board), ["bulk-export", "add-team-invites"]);
    assert_eq!(board["changes"][1]["blockedBy"], json!(["bulk-export"]));
    let discussions = discussions::list_discussions_at(&web);
    assert_eq!(board["discussions"], json!({ "active": discussions["active"], "archived": [] }));
    assert_eq!(board["discussions"]["active"][0]["slug"], "export-format");
    assert_eq!(board["archivedChanges"], cache::archived_changes_at(&web)["archived"]);
    assert_eq!(board["archivedChanges"][0]["name"], "cleanup");
    assert_eq!((&board["specDir"], &board["worktree"]), (&json!("speclink"), &json!(true)));
}

#[test]
fn a_search_finds_what_the_desktop_board_finds() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "add-team-invites", "", &[false]);
        write(web, "speclink/changes/bulk-export/design.md", "## Decisions\n\n匯出成 CSV 檔案。\n");
        discussion(web, "export-format");
        project(web.parent().unwrap(), "not-listed");
    });
    let hits = setup.herd.search_board(&web, "csv").unwrap();
    assert_eq!(hits, search::search_workspace_at(&web, "csv")["hits"]);
    let found: Vec<_> = hits.as_array().unwrap().iter().map(|hit| (&hit["id"], &hit["artifact"])).collect();
    assert_eq!(found, [(&json!("bulk-export"), &json!("design.md"))]);
    assert_eq!(setup.herd.search_board(&web, "  "), Ok(json!([])));
    let elsewhere = setup.herd.search_board(&setup.root.join("not-listed"), "csv");
    assert_eq!(elsewhere, Err("error.notFolder".to_string()));
}

#[test]
fn a_cut_that_has_to_wait_says_what_for() {
    let (setup, web) = with_web(|_, web| {
        concluded(web, "bulk-export-plan", "  - **Waits for**: 使用者試過 `add-export-page`\n");
        concluded(web, "other-colon", "\t- **Waits for**：試用之後\n");
        concluded(web, "no-reason", "  - **Waits for**:\n");
        concluded(web, "colon-in-bold", "  - **Waits for:** 試用之後\n");
        concluded(web, "star", "  * **Waits for**: 試用之後\n");
        concluded(web, "no-bullet", "  **Waits for**: 試用之後\n");
        concluded(web, "list-below", "  - **Waits for**:\n    - 試用之後\n\n    - 兩週後\n");
        concluded(web, "list-beside", "  - **Waits for**:\n  - 要能篩選\n");
        concluded(web, "no-condition", "");
        discussion(web, "still-open");
    });
    let waits = |slug: &str, cut: &str| setup.herd.cut_waits(&web, slug, cut);
    assert_eq!(waits("bulk-export-plan", "cut 2"), Ok(Some("使用者試過 `add-export-page`".to_string())));
    assert_eq!(waits("other-colon", "cut 2"), Ok(Some("試用之後".to_string())));
    // 註明了要等，只是沒有寫等什麼。
    assert_eq!(waits("no-reason", "cut 2"), Ok(Some(String::new())));
    // 別刀的條件，與討論當時寫的，都不算這一刀的。
    for (slug, cut) in [("bulk-export-plan", "cut 1"), ("bulk-export-plan", "cut 3"), ("no-condition", "cut 2")] {
        assert_eq!(waits(slug, cut), Ok(None), "{slug} {cut}");
    }
    // 結論由 agent 寫，不一定照範本。
    for (slug, wait) in [("colon-in-bold", "試用之後"), ("star", "試用之後"), ("no-bullet", "試用之後"), ("list-below", "試用之後；兩週後")] {
        assert_eq!(waits(slug, "cut 2"), Ok(Some(wait.to_string())), "{slug}");
    }
    assert_eq!(waits("list-beside", "cut 2"), Ok(Some(String::new())));
    // 看板讀過之後，結論可能又改了。
    assert_eq!(waits("bulk-export-plan", "cut 9"), Ok(None));
    assert_eq!(waits("still-open", "cut 1"), Ok(None));
}

#[test]
fn only_a_live_discussion_of_a_listed_project_can_be_read() {
    let (setup, web) = with_web(|_, web| {
        let away = project(web.parent().unwrap(), "not-listed");
        concluded(&away, "bulk-export-plan", "  - **Waits for**: 試用\n");
        write(web, "secret.md", "## Conclusion\n\n**Decision**: x\n- **cut 2 `a`**\n  - **Waits for**: 密碼\n");
    });
    let away = setup.root.join("not-listed");
    assert_eq!(setup.herd.cut_waits(&away, "bulk-export-plan", "cut 2"), Err("error.notFolder".to_string()));
    for slug in ["gone", "../../secret", ""] {
        assert_eq!(setup.herd.cut_waits(&web, slug, "cut 2"), Err("error.discussionGone".to_string()), "{slug}");
    }
}

#[test]
fn progress_comes_from_the_worktree_when_there_is_one() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false, false]);
        in_worktree(web, "bulk-export");
    });
    let copy = worktree(&web, "bulk-export");
    change(&copy, "bulk-export", "", &[true, false]);
    let board = read(&setup, &web);
    assert_eq!(board["changes"][0]["completedTasks"], 1);
    assert_eq!(board["changes"][0]["worktree"]["path"], json!(copy));
}

#[test]
fn only_projects_on_the_list_with_readable_local_specs_have_a_board() {
    let setup = open(FakeCore::start(), |_, root| {
        let docs = root.join("docs-site");
        fs::create_dir(&docs).unwrap();
        let api = project(root, "acme-api");
        listed(root, &[&docs, &project(root, "acme-web"), &api]);
        write(&api, ".speclink.yaml", "tools: [");
        project(root, "not-listed");
    });
    setup.state();
    let error = |name: &str| setup.herd.board(&setup.root.join(name)).err().unwrap();
    assert_eq!(error("not-listed"), "error.notFolder");
    assert_eq!(error("docs-site"), "error.noSpecs");
    assert!(error("acme-api").contains(".speclink.yaml"), "{}", error("acme-api"));
    assert!(setup.herd.board(&setup.root.join("acme-web")).is_ok());
}

#[test]
fn dragging_a_card_changes_the_order_on_disk() {
    let (setup, web) = with_web(|_, web| {
        change(web, "add-export-page", "", &[false]);
        change(web, "add-team-invites", "", &[false]);
        change(web, "bulk-export", "depends_on: add-export-page\n", &[false]);
        discussion(web, "export-format");
        discussion(web, "invite-links");
    });
    let herd = &setup.herd;
    let changes_before = names(&read(&setup, &web)).join(" ");
    assert_eq!(changes_before, "add-export-page add-team-invites bulk-export");
    herd.reorder_card(&web, "change", "add-team-invites", None, Some("add-export-page")).unwrap();
    assert_eq!(names(&read(&setup, &web)), ["add-team-invites", "add-export-page", "bulk-export"]);

    herd.reorder_card(&web, "discussion", "invite-links", None, Some("export-format")).unwrap();
    assert_eq!(read(&setup, &web)["discussions"]["active"][0]["slug"], "invite-links");

    // 拖到它依賴的變更前面。
    assert!(herd.reorder_card(&web, "change", "bulk-export", None, Some("add-team-invites")).is_err());
    assert_eq!(names(&read(&setup, &web)), ["add-team-invites", "add-export-page", "bulk-export"]);
    let elsewhere = herd.reorder_card(&setup.root, "change", "bulk-export", None, None);
    assert_eq!(elsewhere, Err("error.notFolder".to_string()));
}

#[test]
fn only_a_change_without_traces_goes_back_to_proposed() {
    let (setup, web) = with_web(|_, web| {
        change(web, "add-team-invites", "started_at: 2026-07-02\n", &[false, false]);
        change(web, "bulk-export", "started_at: 2026-07-02\n", &[true, true, true, false]);
    });
    setup.herd.revert_change(&web, "add-team-invites").unwrap();
    let blocked = setup.herd.revert_change(&web, "bulk-export").unwrap_err();
    let expected = json!({ "kind": "revertBlocked", "checkedTasks": 3, "touchedFiles": [] });
    assert_eq!(serde_json::from_str::<Value>(&blocked).unwrap(), expected);
    let board = read(&setup, &web);
    let started = |name: &str| {
        let changes = board["changes"].as_array().unwrap();
        !changes.iter().find(|change| change["name"] == name).unwrap()["startedAt"].is_null()
    };
    assert_eq!((started("add-team-invites"), started("bulk-export")), (false, true));
    assert_eq!(setup.herd.revert_change(&setup.root, "bulk-export"), Err("error.notFolder".to_string()));
}

#[test]
fn names_with_path_separators_never_reach_the_files() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "archive/2026-06-30-cleanup", "started_at: 2026-06-30\n", &[false]);
    });
    let archived = web.join("speclink/changes/archive/2026-06-30-cleanup/.meta.yaml");
    let before = fs::read_to_string(&archived).unwrap();
    let refused = Err("error.badName".to_string());
    for name in ["archive/2026-06-30-cleanup", "archive\\2026-06-30-cleanup", "../bulk-export", "..", "C:bulk-export", ""] {
        assert_eq!(setup.herd.revert_change(&web, name), refused, "{name}");
        assert_eq!(setup.herd.reorder_card(&web, "change", name, None, None), refused, "{name}");
        assert_eq!(setup.herd.reorder_card(&web, "change", "bulk-export", Some(name), None), refused, "{name}");
        assert_eq!(setup.herd.reorder_card(&web, "change", "bulk-export", None, Some(name)), refused, "{name}");
    }
    assert_eq!(fs::read_to_string(&archived).unwrap(), before);
}

/// 監看時收到的專案名稱。
struct Watch<'a> {
    setup: &'a Setup,
    told: Sender<String>,
    heard: Receiver<String>,
}

impl<'a> Watch<'a> {
    fn new(setup: &'a Setup) -> Self {
        let (told, heard) = channel();
        Watch { setup, told, heard }
    }

    fn on(&self, ticket: u64, project: Option<&str>) -> Result<(), String> {
        let (told, name) = (self.told.clone(), project.unwrap_or_default().to_string());
        let folder = project.map(|name| self.setup.root.join(name));
        self.setup.herd.watch_board(ticket, folder.as_deref(), move || {
            let _ = told.send(name.clone());
        })
    }

    /// 改這個專案的變更，回傳有沒有收到通知。
    fn hears(&self, project: &str) -> bool {
        self.hears_when(project, |folder| change(folder, "bulk-export", "", &[true, false]))
    }

    fn hears_when(&self, project: &str, change: impl FnOnce(&Path)) -> bool {
        // 換掉的監看可能還有剛剛才送出的通知。
        while self.heard.recv_timeout(Duration::from_millis(600)).is_ok() {}
        change(&self.setup.root.join(project));
        match self.heard.recv_timeout(Duration::from_millis(1500)) {
            Ok(name) => {
                assert_eq!(name, project);
                true
            }
            Err(_) => false,
        }
    }
}

fn two_projects() -> Setup {
    let setup = open(FakeCore::start(), |_, root| {
        let (web, api) = (project(root, "acme-web"), project(root, "acme-api"));
        change(&web, "bulk-export", "", &[false, false]);
        change(&api, "bulk-export", "", &[false, false]);
        listed(root, &[&web, &api]);
    });
    setup.state();
    setup
}

#[test]
fn only_the_project_on_screen_is_watched() {
    let setup = two_projects();
    let watch = Watch::new(&setup);
    let next = || setup.herd.watch_ticket();
    watch.on(next(), Some("acme-web")).unwrap();
    assert!(watch.hears("acme-web"));
    watch.on(next(), Some("acme-api")).unwrap();
    assert!(!watch.hears("acme-web"));
    assert!(watch.hears("acme-api"));
    watch.on(next(), None).unwrap();
    assert!(!watch.hears("acme-api"));
}

#[test]
fn a_slow_earlier_choice_never_replaces_the_last_one() {
    let setup = two_projects();
    let watch = Watch::new(&setup);
    let (first, second, last) = (setup.herd.watch_ticket(), setup.herd.watch_ticket(), setup.herd.watch_ticket());
    watch.on(last, Some("acme-api")).unwrap();
    watch.on(first, Some("acme-web")).unwrap();
    watch.on(second, None).unwrap();
    assert!(watch.hears("acme-api"));
    assert!(!watch.hears("acme-web"));
}

#[test]
fn a_project_off_the_list_is_not_watched() {
    let setup = two_projects();
    project(&setup.root, "not-listed");
    let watch = Watch::new(&setup);
    assert_eq!(watch.on(setup.herd.watch_ticket(), Some("not-listed")), Err("error.notFolder".to_string()));
    assert!(!watch.hears("not-listed"));
}

/// `acme-web` 有一個標記了討論的 agent `t18k`；`t30x` 不屬於清單上的任何專案。
fn with_agents() -> (Setup, PathBuf) {
    with_web(|core, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "archive/2026-06-30-cleanup", "", &[true]);
        let agent = |address: &str, folder: &Path| {
            let labels = json!({ "speclink.discussion": "export-format", "speclink.skill": "speclink-discuss" });
            json!({ "address": address, "cwd": folder, "created_ms": 1, "status": { "state": "working" }, "labels": labels })
        };
        core.answer("terminal.label", json!({}));
        core.set_terminals(json!([agent("t18k", web), agent("t30x", &web.with_file_name("elsewhere"))]));
    })
}

#[test]
fn choosing_a_change_only_changes_the_labels_that_place_it() {
    let (setup, web) = with_agents();
    let before = fs::read_to_string(web.join("speclink/changes/bulk-export/.meta.yaml")).unwrap();
    setup.herd.set_work_change("t18k", Some("bulk-export")).unwrap();
    setup.herd.set_work_change("t18k", None).unwrap();
    // 空字串是清掉標籤。不標記時連 focus 一起清，否則它會留在原本的卡片上。
    // agent 自己寫的那一句（`speclink-herd.task`）不清：使用者只說它不在做這個變更。
    assert_eq!(
        setup.core.calls("terminal.label"),
        [
            // 代測的 agent 改做這個變更之後，也要算在它的卡片上。
            json!({
                "terminal": "t18k",
                "labels": { "speclink.change": "bulk-export", "speclink.discussion": "", "speclink.check": "" },
            }),
            json!({
                "terminal": "t18k",
                "labels": { "speclink.change": "", "speclink.discussion": "", "speclink.focus": "" },
            }),
        ]
    );
    assert_eq!(fs::read_to_string(web.join("speclink/changes/bulk-export/.meta.yaml")).unwrap(), before);
}

#[test]
fn only_an_active_change_of_the_agents_own_project_can_be_chosen() {
    let (setup, _) = with_agents();
    for change in ["add-team-invites", "archive", "archive/2026-06-30-cleanup", "../changes/bulk-export", ""] {
        let chosen = setup.herd.set_work_change("t18k", Some(change));
        assert_eq!(chosen, Err("error.changeGone".to_string()), "{change}");
    }
    // `t30x` 還在執行，不能說它已經結束。
    for (address, reason) in [("t30x", "error.terminalUnlisted"), ("t99z", "error.terminalGone")] {
        let refused = Err(reason.to_string());
        assert_eq!(setup.herd.set_work_change(address, Some("bulk-export")), refused, "{address}");
        assert_eq!(setup.herd.set_work_change(address, None), refused, "{address}");
    }
    assert!(setup.core.calls("terminal.label").is_empty());
}

#[test]
fn a_refused_label_is_reported() {
    let (setup, _) = with_agents();
    setup.core.refuse("terminal.label");
    assert!(setup.herd.set_work_change("t18k", Some("bulk-export")).is_err());
}

#[test]
fn a_settings_file_that_breaks_and_is_repaired_is_noticed() {
    let setup = two_projects();
    let watch = Watch::new(&setup);
    let settings = |text: &'static str| move |folder: &Path| write(folder, ".speclink.yaml", text);
    watch.on(setup.herd.watch_ticket(), Some("acme-web")).unwrap();
    assert!(watch.hears_when("acme-web", settings("tools: [")));
    // 看板收到通知就會再監看一次；規格這時掛不起來，設定檔仍然看著。
    assert!(watch.on(setup.herd.watch_ticket(), Some("acme-web")).is_err());
    assert!(watch.hears_when("acme-web", settings("tools:\n  - claude\n")));
    watch.on(setup.herd.watch_ticket(), Some("acme-web")).unwrap();
    assert!(watch.hears("acme-web"));
}
