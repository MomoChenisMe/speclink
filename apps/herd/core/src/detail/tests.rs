use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::{json, Value};

use super::*;
use crate::board::tests::{change, discussion, in_worktree, project, with_web, worktree, write};

const PROPOSAL: &str = "proposal.md";
const TASKS: &str = "tasks.md";

fn in_change(name: &str, artifact: &str) -> Document {
    Document::Change { name: name.to_string(), artifact: artifact.to_string() }
}

fn in_discussion(name: &str) -> Document {
    Document::Discussion { name: name.to_string() }
}

fn path_in(folder: &Path, change: &str, artifact: &str) -> PathBuf {
    folder.join("speclink/changes").join(change).join(artifact)
}

fn text_in(folder: &Path, change: &str, artifact: &str) -> String {
    fs::read_to_string(path_in(folder, change, artifact)).unwrap()
}

/// 每一項任務做完沒有。
fn done_in(folder: &Path, change: &str) -> Vec<bool> {
    let text = text_in(folder, change, TASKS);
    text.lines().filter_map(|line| line.strip_prefix("- [")).map(|line| line.starts_with('x')).collect()
}

const DONE: bool = true;

#[test]
fn every_part_of_a_change_reads_like_the_desktop_page() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "created_by: Mei\nstarted_at: 2026-07-02\n", &[true, false]);
        change(web, "add-sso-login", "", &[false]);
        write(web, "speclink/changes/bulk-export/specs/export-csv/spec.md", "## ADDED Requirements\n");
        let ticket = "# Review — bulk-export\n\n## Round 1\n\n**Scope**: src/csv.rs\n\n- [WARNING] src/csv.rs — 沒有測試\n";
        write(web, "speclink/changes/bulk-export/review.md", ticket);
        discussion(web, "export-format");
    });
    let herd = &setup.herd;
    let name = "bulk-export";
    for artifact in [PROPOSAL, TASKS, "specs/export-csv/spec.md"] {
        let text = herd.change_document(&web, name, artifact).unwrap();
        assert_eq!(text, Some(text_in(&web, name, artifact)), "{artifact}");
    }
    assert_eq!(herd.change_document(&web, name, "design.md"), Ok(None));
    assert_eq!(herd.change_capabilities(&web, name), Ok(vec!["export-csv".to_string()]));

    let meta = herd.change_meta(&web, name).unwrap();
    assert_eq!(meta, manage::change_meta_at(&web, name));
    assert_eq!(meta.unwrap()["startedAt"], "2026-07-02");
    for station in ["review", "verify", "elsewhere"] {
        let ticket = herd.station_ticket(&web, name, station).unwrap();
        assert_eq!(ticket, query::station_ticket_at(&web, name, station), "{station}");
        assert_eq!(ticket.is_some(), station == "review", "{station}");
    }

    let analysis = serde_json::to_value(herd.analyze_change(&web, name).unwrap()).unwrap();
    let expected = json!({
        "validate": verbs::validate_at(&web, name).unwrap(),
        "analyze": verbs::analyze_at(&web, name).unwrap(),
    });
    assert_eq!(analysis, expected);
    assert!(analysis["validate"]["valid"].is_boolean());
    assert_eq!(herd.depends_candidates(&web, name), Ok(vec!["add-sso-login".to_string()]));

    let record = herd.discussion_document(&web, "export-format").unwrap();
    assert_eq!(record, discussions::discussion_document_at(&web, "export-format"));
    assert!(record.unwrap().content.contains("topic: 匯出"));
}

#[test]
fn what_is_there_but_unreadable_is_not_reported_as_missing() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        write(web, "speclink/changes/bulk-export/specs/export-csv/spec.md", "## ADDED Requirements\n");
        write(web, "speclink/changes/bulk-export/review.md", "# Review — bulk-export\n");
    });
    let herd = &setup.herd;
    let name = "bulk-export";
    let locked = |artifact: &str, read: &dyn Fn() -> Option<String>| {
        let path = path_in(&web, name, artifact);
        let mode = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let error = read();
        fs::set_permissions(&path, mode).unwrap();
        assert!(error.is_some_and(|error| error.contains("denied")), "{artifact}");
    };
    locked(PROPOSAL, &|| herd.change_document(&web, name, PROPOSAL).err());
    locked("specs", &|| herd.change_capabilities(&web, name).err());
    locked("review.md", &|| herd.station_ticket(&web, name, "review").err());
    assert!(herd.change_document(&web, name, TASKS).unwrap().is_some());
}

#[test]
fn a_change_with_a_worktree_is_read_and_written_there() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false, false]);
        in_worktree(web, "bulk-export");
    });
    let copy = worktree(&web, "bulk-export");
    write(&copy, "speclink/changes/bulk-export/proposal.md", "## Why\n\n副本。\n");
    let herd = &setup.herd;
    let text = herd.change_document(&web, "bulk-export", PROPOSAL).unwrap().unwrap();
    assert!(text.contains("副本"), "{text}");

    herd.set_task_done(&web, "bulk-export", "2", DONE).unwrap();
    assert_eq!(done_in(&copy, "bulk-export"), [false, true]);
    assert_eq!(done_in(&web, "bulk-export"), [false, false]);

    let found = herd.document_location(&web, &in_change("bulk-export", PROPOSAL)).unwrap().unwrap();
    assert_eq!(Path::new(&found.path), path_in(&copy, "bulk-export", PROPOSAL));
    assert_eq!(found.relative, "speclink/changes/bulk-export/proposal.md");
}

const WITH_IDS: &str = "## 1. 匯出

- [ ] 1.1 讀設定 <!-- speclink-task:tsk_01MAMD0MDXA1NDTSN8150PN1HA -->
- [ ] 1.2 寫檔案 <!-- speclink-task:tsk_01MAMD0MDX5B2NDDNQAY3B5XTW -->
- [ ] 1.3 沒有 ID
";

#[test]
fn a_task_is_ticked_by_its_id_even_after_the_agent_moved_it() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[]);
        write(web, "speclink/changes/bulk-export/tasks.md", WITH_IDS);
    });
    let herd = &setup.herd;
    // 畫面還是舊的時候，agent 完成一項，又在最上面加了一項。
    let agents = WITH_IDS.replace("- [ ] 1.1", "- [ ] 1.0 新的\n- [x] 1.1");
    write(&web, "speclink/changes/bulk-export/tasks.md", &agents);
    herd.set_task_done(&web, "bulk-export", "tsk_01MAMD0MDX5B2NDDNQAY3B5XTW", DONE).unwrap();
    let done = || done_in(&web, "bulk-export");
    assert_eq!(done(), [false, true, true, false]);

    // 沒有 ID 的用序號。
    herd.set_task_done(&web, "bulk-export", "4", DONE).unwrap();
    herd.set_task_done(&web, "bulk-export", "tsk_01MAMD0MDX5B2NDDNQAY3B5XTW", !DONE).unwrap();
    assert_eq!(done(), [false, true, false, true]);
    assert!(herd.set_task_done(&web, "bulk-export", "tsk_01MAMD0MDX4CJ89RHQ5ZCR2H8B", DONE).is_err());
    assert_eq!(done(), [false, true, false, true]);
}

#[test]
fn all_tasks_are_ticked_reset_and_moved_like_on_the_desktop() {
    let (setup, web) = with_web(|_, web| change(web, "bulk-export", "", &[true, false, false]));
    let herd = &setup.herd;
    let done = || done_in(&web, "bulk-export");
    herd.set_all_tasks(&web, "bulk-export", DONE).unwrap();
    assert_eq!(done(), [true, true, true]);
    herd.set_all_tasks(&web, "bulk-export", !DONE).unwrap();
    assert_eq!(done(), [false, false, false]);

    herd.set_task_done(&web, "bulk-export", "3", DONE).unwrap();
    herd.move_task(&web, "bulk-export", 3, 1, Some(true)).unwrap();
    assert_eq!(done(), [true, false, false]);
}

#[test]
fn a_task_file_that_cannot_be_written_stays_as_it_was() {
    let (setup, web) = with_web(|_, web| change(web, "bulk-export", "", &[false]));
    let folder = path_in(&web, "bulk-export", "");
    let before = text_in(&web, "bulk-export", TASKS);
    for path in [&path_in(&web, "bulk-export", TASKS), &folder] {
        let writable = fs::metadata(path).unwrap().permissions();
        fs::set_permissions(path, fs::Permissions::from_mode(writable.mode() & !0o222)).unwrap();
    }
    let written = setup.herd.set_task_done(&web, "bulk-export", "1", DONE);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(written.is_err());
    assert_eq!(text_in(&web, "bulk-export", TASKS), before);
}

#[test]
fn changes_cannot_wait_for_each_other() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "add-export-page", "depends_on: bulk-export\n", &[false]);
    });
    let herd = &setup.herd;
    let waits_for = |name: &str| {
        let board = serde_json::to_value(herd.board(&web).unwrap()).unwrap();
        let changes = board["changes"].as_array().unwrap().clone();
        changes.into_iter().find(|one| one["name"] == name).unwrap()["blockedBy"].clone()
    };
    let on = |name: &str| vec![name.to_string()];
    assert!(herd.set_change_depends(&web, "bulk-export", &on("add-export-page"), false).is_err());
    assert_eq!(waits_for("bulk-export"), json!([]));
    herd.set_change_depends(&web, "add-export-page", &on("bulk-export"), true).unwrap();
    assert_eq!(waits_for("add-export-page"), json!([]));
    herd.set_change_depends(&web, "bulk-export", &on("add-export-page"), false).unwrap();
    assert_eq!(waits_for("bulk-export"), json!(["add-export-page"]));
}

#[test]
fn only_a_change_nobody_started_can_be_deleted() {
    let (setup, web) = with_web(|_, web| {
        change(web, "add-export-history", "", &[false]);
        change(web, "bulk-export", "started_at: 2026-07-02\n", &[true]);
    });
    setup.herd.delete_change(&web, "add-export-history").unwrap();
    assert!(!path_in(&web, "add-export-history", "").exists());
    assert!(setup.herd.delete_change(&web, "bulk-export").is_err());
    assert!(path_in(&web, "bulk-export", TASKS).exists());
}

/// 每一個讀寫的結果，只留下錯誤。
fn all(herd: &Herd, project: &Path, name: &str) -> Vec<(&'static str, Option<String>)> {
    let on = ["bulk-export".to_string()];
    let document = in_change(name, PROPOSAL);
    vec![
        ("document", herd.change_document(project, name, PROPOSAL).err()),
        ("capabilities", herd.change_capabilities(project, name).err()),
        ("meta", herd.change_meta(project, name).err()),
        ("ticket", herd.station_ticket(project, name, "review").err()),
        ("analyze", herd.analyze_change(project, name).err()),
        ("candidates", herd.depends_candidates(project, name).err()),
        ("task", herd.set_task_done(project, name, "1", DONE).err()),
        ("tasks", herd.set_all_tasks(project, name, DONE).err()),
        ("move", herd.move_task(project, name, 1, 1, None).err()),
        ("depends", herd.set_change_depends(project, name, &on, false).err()),
        ("delete", herd.delete_change(project, name).err()),
        ("location", herd.document_location(project, &document).err()),
        ("open", herd.document_to_open(project, &document).err()),
        ("reveal", herd.document_to_reveal(project, &document).err()),
    ]
}

#[test]
fn nothing_outside_the_list_or_the_active_changes_is_touched() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "archive/2026-06-30-cleanup", "", &[false]);
        change(&project(web.parent().unwrap(), "not-listed"), "bulk-export", "", &[false]);
    });
    let elsewhere = setup.root.join("not-listed");
    let archived = "archive/2026-06-30-cleanup";
    let before = [text_in(&elsewhere, "bulk-export", TASKS), text_in(&web, archived, TASKS)];
    for (what, error) in all(&setup.herd, &elsewhere, "bulk-export") {
        assert_eq!(error.as_deref(), Some("error.notFolder"), "{what}");
    }
    for name in ["add-sso-login", "archive", archived, "archive\\2026-06-30-cleanup", "../changes/bulk-export", "..", ""] {
        for (what, error) in all(&setup.herd, &web, name) {
            assert_eq!(error.as_deref(), Some("error.changeGone"), "{what} {name}");
        }
        let record = setup.herd.discussion_document(&web, name);
        assert_eq!(record, Err("error.discussionGone".to_string()), "{name}");
        let location = setup.herd.document_location(&web, &in_discussion(name));
        assert_eq!(location, Err("error.discussionGone".to_string()), "{name}");
    }
    assert_eq!([text_in(&elsewhere, "bulk-export", TASKS), text_in(&web, archived, TASKS)], before);
}

#[test]
fn a_document_is_opened_only_where_the_store_says_it_is() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "add-sso-login", "", &[false]);
        discussion(web, "export-format");
    });
    let herd = &setup.herd;
    let proposal = in_change("bulk-export", PROPOSAL);
    let path = path_in(&web, "bulk-export", PROPOSAL);
    assert_eq!(herd.document_to_open(&web, &proposal), Ok(path.clone()));
    assert_eq!(herd.document_to_reveal(&web, &proposal), Ok(path.clone()));
    let record = web.join("speclink/discussions/export-format.md");
    assert_eq!(herd.document_to_open(&web, &in_discussion("export-format")), Ok(record));

    // 還沒寫的、想指到別的地方的，都沒有位置。
    for artifact in ["design.md", "../add-sso-login/proposal.md", "/etc/hosts", ""] {
        let document = in_change("bulk-export", artifact);
        assert_eq!(herd.document_location(&web, &document), Ok(None), "{artifact}");
        let gone = Err("error.documentGone".to_string());
        assert_eq!(herd.document_to_open(&web, &document), gone, "{artifact}");
        assert_eq!(herd.document_to_reveal(&web, &document), gone, "{artifact}");
    }
    // 不是文件的不打開，只在 Finder 顯示。
    let settings = in_change("bulk-export", ".meta.yaml");
    assert_eq!(herd.document_to_open(&web, &settings), Err("fs.notDocument".to_string()));

    // 畫面上還看得到，檔案剛剛才刪掉。
    fs::remove_file(&path).unwrap();
    assert_eq!(herd.document_location(&web, &proposal), Ok(None));
    assert_eq!(herd.document_to_open(&web, &proposal), Err("error.documentGone".to_string()));
}

#[test]
fn a_document_is_named_by_its_kind() {
    let from = |value: Value| serde_json::from_value::<Document>(value).ok();
    let change = json!({ "kind": "change", "name": "bulk-export", "artifact": "proposal.md" });
    assert_eq!(from(change), Some(in_change("bulk-export", PROPOSAL)));
    assert_eq!(from(json!({ "kind": "discussion", "name": "export-format" })), Some(in_discussion("export-format")));
    let archived = json!({ "kind": "archived", "name": "2026-06-30-cleanup", "artifact": "tasks.md" });
    let expected = Document::Archived { name: "2026-06-30-cleanup".to_string(), artifact: TASKS.to_string() };
    assert_eq!(from(archived), Some(expected));
    assert_eq!(from(json!({ "kind": "spec", "name": "export-csv" })), Some(Document::Spec { name: "export-csv".to_string() }));
    assert_eq!(from(json!({ "kind": "manual", "name": "export" })), Some(Document::Manual { name: "export".to_string() }));
    assert_eq!(from(json!({ "kind": "change", "name": "bulk-export" })), None);
    assert_eq!(from(json!({ "kind": "path", "name": "/etc/hosts" })), None);
}
