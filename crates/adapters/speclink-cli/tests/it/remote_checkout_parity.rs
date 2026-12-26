//! What a checkout on a Server does like a local project (change
//! remote-checkout-parity): the check before the first task, archiving from a
//! worktree and without a name, and the order of a change list.
//!
//! The two projects hold the same documents: the local one as files, the
//! remote one in the store of a real server (`door.rs`). A document the server
//! cannot be made to give comes from a fake with fixed answers.

use crate::change_landing::git;
use crate::door::{door_with_hooks, refusing, PROJECT};
use crate::fake_server::Fake;
use crate::remote_read_verbs::{json_of, pair, stderr_of, stdout_of, Pair, TempProject, BINDING};
use speclink_core::testkit::{days_ago, set_modified};
use speclink_host::kit::{BeforeCommand, Decision, Hooks, Reader};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const TASKS_OPEN: &str = "## 1. Work\n\n- [ ] 1.1 Do it\n";
const TASKS_DONE: &str = "## 1. Work\n\n- [x] 1.1 Do it\n";
const DELTA: &str = "## Purpose\n\nThe API keeps its capacity by turning away clients that use more than their share.\n\n\
## ADDED Requirements\n\n### Requirement: Quota\nThe API SHALL reject clients over quota.\n\n\
#### Scenario: over quota\n- **WHEN** a client is over its quota\n- **THEN** the request is rejected\n";

/// 2026-11-12T10:00:00Z, in seconds.
const TEN: u64 = 1_794_477_600;
const TWELVE: u64 = TEN + 2 * 60 * 60;

fn meta(created: &str) -> String {
    format!("schema: spec-driven\ncreated: {created}\n")
}

/// A proposal whose Impact lists `files`.
fn proposal(files: &[&str]) -> String {
    let refs: String = files.iter().map(|file| format!("  - `{file}`\n")).collect();
    format!("## Why\n\nClients can use up the API.\n\n## Impact\n\n- Affected code:\n{refs}")
}

/// The documents of one change: (store key, content).
fn change(name: &str, created: &str, proposal: &str, tasks: &str) -> Vec<(String, String)> {
    let doc = |rel: &str, content: &str| (format!("changes/{name}/{rel}"), content.to_string());
    vec![
        doc(".meta.yaml", &meta(created)),
        doc("proposal.md", proposal),
        doc("design.md", "## Context\n\nx\n"),
        doc("tasks.md", tasks),
        doc(&format!("specs/{name}-quota/spec.md"), DELTA),
    ]
}

fn pair_of(tag: &str, changes: &[Vec<(String, String)>]) -> Pair {
    let docs: Vec<(&str, &str)> =
        changes.iter().flatten().map(|(key, content)| (key.as_str(), content.as_str())).collect();
    pair(tag, &docs)
}

/// The same content was last written at `secs`, in both projects.
fn touched_at(p: &Pair, name: &str, tasks: &str, secs: u64) {
    p.door.put(&format!("changes/{name}/tasks.md"), tasks, secs * 1000);
    let dir = p.fs.spec_file(&format!("changes/{name}/tasks.md")).parent().unwrap().to_path_buf();
    set_modified(&dir, secs);
}

fn refused(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "stdout: {}\nstderr: {}", stdout_of(out), stderr_of(out));
    assert_eq!(stdout_of(out), "", "nothing on stdout");
    stderr_of(out)
}

fn succeeded(out: &Output) {
    assert!(out.status.success(), "stdout: {}\nstderr: {}", stdout_of(out), stderr_of(out));
}

// --- 連到遠端的 checkout 也有開工前檢查 ---

const APPLY: [&str; 5] = ["instructions", "apply", "--change", "demo", "--json"];

/// The code of a project: `src/here.rs`. `.speclink/` is ignored already, so
/// no run has anything to say about it.
fn with_code(project: &TempProject) {
    std::fs::create_dir_all(project.dir.join("src")).unwrap();
    std::fs::write(project.dir.join("src").join("here.rs"), "").unwrap();
    std::fs::write(project.dir.join(".gitignore"), ".speclink/\n").unwrap();
}

/// `preflight` of `instructions apply` in both projects, which have to agree;
/// both projects have `src/here.rs`.
fn preflight(tag: &str, created: &str, files: &[&str]) -> serde_json::Value {
    let p = pair_of(tag, &[change("demo", created, &proposal(files), TASKS_OPEN)]);
    with_code(&p.fs);
    with_code(&p.remote);
    let (fs, remote) = (p.fs.run(&APPLY), p.remote.run(&APPLY));
    succeeded(&fs);
    succeeded(&remote);
    assert_eq!(json_of(&remote)["preflight"], json_of(&fs)["preflight"], "the same check in both projects");
    assert_eq!(stderr_of(&remote), "");
    // Nobody prints the check to a person: the human form stays as it was.
    let human = p.remote.run(&["instructions", "apply", "--change", "demo", "--no-color"]);
    succeeded(&human);
    assert!(!stdout_of(&human).to_lowercase().contains("preflight"));
    json_of(&remote)["preflight"].clone()
}

#[test]
fn a_file_the_proposal_lists_and_the_checkout_lacks_is_missing() {
    let found = preflight("preflight-missing", &days_ago(0), &["src/gone.rs", "src/here.rs"]);
    assert_eq!(found["status"], "critical");
    assert_eq!(found["missingFiles"], serde_json::json!([{ "path": "src/gone.rs", "referencedIn": "proposal" }]));
}

#[test]
fn a_change_made_long_ago_is_a_warning() {
    let found = preflight("preflight-old", &days_ago(20), &["src/here.rs"]);
    assert_eq!(found["status"], "warnings");
    assert_eq!(found["staleness"], serde_json::json!({ "daysOld": 20, "isStale": true }));
}

#[test]
fn a_change_made_today_with_all_its_files_is_clean() {
    let found = preflight("preflight-clean", &days_ago(0), &["src/here.rs"]);
    assert_eq!(found["status"], "clean");
    assert_eq!(found["missingFiles"], serde_json::json!([]));
    assert_eq!(found["driftedFiles"], serde_json::json!([]));
}

/// The preflight of a remote run that has to succeed.
fn remote_preflight(remote: &TempProject, args: &[&str]) -> serde_json::Value {
    let out = remote.run(args);
    succeeded(&out);
    json_of(&out)["preflight"].clone()
}

#[test]
fn the_check_reads_the_servers_proposal_not_a_file_of_the_checkout() {
    let p = pair_of("preflight-source", &[change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN)]);
    with_code(&p.remote);
    // Left from before the project moved to the Server.
    let old = p.remote.spec_file("changes/demo/proposal.md");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, proposal(&["src/other.rs"])).unwrap();
    assert_eq!(remote_preflight(&p.remote, &APPLY)["missingFiles"][0]["path"], "src/gone.rs");
}

#[test]
fn a_second_run_on_an_unchanged_server_makes_the_same_check() {
    let p = pair_of("preflight-again", &[change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN)]);
    with_code(&p.remote);
    let first = remote_preflight(&p.remote, &APPLY);
    assert_eq!(first["missingFiles"][0]["path"], "src/gone.rs");
    let kept = p.remote.dir.join(".speclink").join("context").join("KEPT");
    std::fs::write(&kept, "").unwrap();
    assert_eq!(remote_preflight(&p.remote, &APPLY), first);
    assert!(kept.is_file(), "the synced specs were not written again");
}

#[test]
fn the_check_is_of_the_change_asked_for_when_another_one_was_synced_last() {
    // The Server's answer to "has anything moved" is about the whole scope, so
    // it is "no" although the synced files are the other change's.
    let p = pair_of(
        "preflight-other",
        &[
            change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN),
            change("next", &days_ago(0), &proposal(&["src/here.rs"]), TASKS_OPEN),
        ],
    );
    with_code(&p.remote);
    let next = ["instructions", "apply", "--change", "next", "--json"];
    assert_eq!(remote_preflight(&p.remote, &next)["status"], "clean");
    let out = p.remote.run(&APPLY);
    succeeded(&out);
    let payload = json_of(&out);
    assert_eq!(payload["preflight"]["missingFiles"][0]["path"], "src/gone.rs");
    assert_context_files_are_there(&payload, "demo");
}

/// Every file `contextFiles` names is there, and it is one of `change`.
fn assert_context_files_are_there(payload: &serde_json::Value, change: &str) {
    let files = payload["contextFiles"].as_object().unwrap();
    assert_eq!(files.keys().collect::<Vec<_>>(), ["design", "proposal", "specs", "tasks"]);
    for (key, file) in files {
        let file = file.as_str().unwrap();
        assert!(file.replace('\\', "/").contains(&format!("/changes/{change}/")), "{key}: {file}");
        // The specs are one pattern: `<folder>/**/*.md`.
        let there = match file.split_once("**") {
            Some((folder, _)) => {
                speclink_core::util::walk_files(Path::new(folder)).iter().any(|f| f.extension().is_some_and(|e| e == "md"))
            }
            None => Path::new(file).is_file(),
        };
        assert!(there, "{key}: {file}");
    }
}

#[test]
fn a_synced_proposal_that_was_edited_is_not_what_the_check_reads() {
    let p = pair_of("preflight-edited", &[change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN)]);
    with_code(&p.remote);
    let out = p.remote.run(&APPLY);
    succeeded(&out);
    let synced = PathBuf::from(json_of(&out)["contextFiles"]["proposal"].as_str().unwrap());
    // The file is read-only: take its place.
    std::fs::rename(&synced, synced.with_extension("old")).unwrap();
    std::fs::write(&synced, "## Why\n\nNothing.\n").unwrap();
    assert_eq!(remote_preflight(&p.remote, &APPLY)["missingFiles"][0]["path"], "src/gone.rs");
}

/// The path of a synced document, and `text` in its place: the file is read-only.
fn edit_synced(remote: &TempProject, key: &str, text: &str) -> PathBuf {
    let synced = remote.dir.join(".speclink").join("context").join("speclink");
    let path = key.split('/').fold(synced, |path, part| path.join(part));
    std::fs::rename(&path, path.with_extension("old")).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn a_synced_spec_that_was_edited_is_synced_again() {
    const CANON: &str = "# Quota\n\n## Purpose\n\nx\n\n## Requirements\n";
    let mut docs = change("demo", &days_ago(0), &proposal(&[]), TASKS_OPEN);
    docs.push(("specs/demo-quota/spec.md".to_string(), CANON.to_string()));
    let p = pair_of("preflight-spec-edited", &[docs]);
    with_code(&p.remote);
    remote_preflight(&p.remote, &APPLY);
    let spec = edit_synced(&p.remote, "specs/demo-quota/spec.md", "edited\n");
    remote_preflight(&p.remote, &APPLY);
    assert_eq!(std::fs::read_to_string(spec).unwrap(), CANON);
}

#[test]
fn specs_that_sync_again_after_a_failure_are_no_longer_marked_stale() {
    let docs = change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN);
    let docs: Vec<(&str, &str)> = docs.iter().map(|(key, content)| (key.as_str(), content.as_str())).collect();
    let failing = Arc::new(AtomicBool::new(false));
    let fails = failing.clone();
    let hooks = Hooks {
        before_command: Some(Box::new(move |info: &BeforeCommand, _: &Reader<'_>| {
            match info.command == "context-snapshot" && fails.load(Ordering::SeqCst) {
                true => Decision::Deny { reason: "暫時不同步".to_string() },
                false => Decision::Allow,
            }
        })),
        after_commit: None,
    };
    let door = door_with_hooks(&docs, TEN * 1000, hooks);
    let p = TempProject::remote("preflight-stale", &door.base);
    with_code(&p);
    let stale = p.dir.join(".speclink").join("context").join("STALE");
    let first = remote_preflight(&p, &APPLY);
    assert!(!stale.exists());
    failing.store(true, Ordering::SeqCst);
    assert_eq!(remote_preflight(&p, &APPLY), first);
    assert!(stale.is_file(), "the failure marks what is there");
    // Nothing was written on the Server in between: its version is the same.
    failing.store(false, Ordering::SeqCst);
    let out = p.run(&APPLY);
    succeeded(&out);
    assert_eq!(stderr_of(&out), "");
    assert!(!stale.exists(), "the way out the skills name: run it again");
    assert_context_files_are_there(&json_of(&out), "demo");
}

/// The project is connected to `url` from now on.
fn connect(project: &TempProject, url: &str) {
    std::fs::write(project.dir.join(".speclink.yaml"), format!("remote:\n  url: {url}\n  repo: backend\n")).unwrap();
}

#[test]
fn specs_synced_from_another_server_are_not_this_ones() {
    // Two servers with one commit each: their versions are the same number.
    let of = |tag: &str, file: &str| pair_of(tag, &[change("demo", &days_ago(0), &proposal(&[file]), TASKS_OPEN)]);
    let (before, now) = (of("preflight-before", "src/here.rs"), of("preflight-now", "src/gone.rs"));
    let p = &before.remote;
    with_code(p);
    let manifest = || {
        let text = std::fs::read(p.dir.join(".speclink").join("context").join("manifest.json")).unwrap();
        serde_json::from_slice::<serde_json::Value>(&text).unwrap()
    };
    assert_eq!(remote_preflight(p, &APPLY)["status"], "clean");
    let first = manifest();
    connect(p, &now.door.base);
    let out = p.run(&APPLY);
    succeeded(&out);
    let payload = json_of(&out);
    assert_eq!(payload["preflight"]["missingFiles"][0]["path"], "src/gone.rs");
    let synced = std::fs::read_to_string(payload["contextFiles"]["proposal"].as_str().unwrap()).unwrap();
    assert!(synced.contains("src/gone.rs"), "{synced}");
    assert_eq!(manifest()["snapshotId"], first["snapshotId"], "the number alone does not tell them apart");
    assert_ne!(manifest()["source"], first["source"]);
    assert!(first["source"].is_string());
}

#[test]
fn a_place_on_the_network_is_missing_and_is_not_looked_for() {
    let p = pair_of("preflight-network", &[change("demo", &days_ago(0), &proposal(&[]), TASKS_OPEN)]);
    with_code(&p.remote);
    let mut listed = vec!["//host/share/x.md".to_string()];
    if cfg!(unix) {
        // Here such a path also leads to a file on this machine. One that is
        // there and still counts as missing was not looked for.
        let there = p.remote.dir.join("there.md");
        std::fs::write(&there, "").unwrap();
        listed.push(format!("/{}", there.display()));
        assert!(Path::new(&listed[1]).is_file(), "looking for it would find it");
    }
    let files: Vec<&str> = listed.iter().map(String::as_str).chain(["src/here.rs"]).collect();
    p.door.put("changes/demo/proposal.md", &proposal(&files), TEN * 1000);
    let found = remote_preflight(&p.remote, &APPLY);
    let missing: Vec<&str> =
        found["missingFiles"].as_array().unwrap().iter().map(|file| file["path"].as_str().unwrap()).collect();
    assert_eq!(missing, listed);
    assert_eq!(found["status"], "critical");
}

#[test]
fn a_change_that_cannot_start_has_no_check_and_costs_no_request() {
    for (tag, state, tasks) in [("done", "all_done", TASKS_DONE), ("blocked", "blocked", "")] {
        let p = pair_of(&format!("preflight-{tag}"), &[change("demo", &days_ago(20), &proposal(&["src/gone.rs"]), tasks)]);
        for project in [&p.fs, &p.remote] {
            let out = project.run(&APPLY);
            succeeded(&out);
            assert_eq!(json_of(&out)["state"], state);
            assert_eq!(json_of(&out).get("preflight"), None, "{tag}");
        }
        assert_eq!(p.door.verb_calls(), ["GET /changes/demo/instructions/apply", "POST /context"], "{tag}");
    }
}

#[test]
fn a_change_that_cannot_be_read_fails_the_verb_instead_of_leaving_the_check_out() {
    let docs = change("demo", &days_ago(0), &proposal(&["src/gone.rs"]), TASKS_OPEN);
    let docs: Vec<(&str, &str)> = docs.iter().map(|(key, content)| (key.as_str(), content.as_str())).collect();
    let door = door_with_hooks(&docs, TEN * 1000, refusing("status", "你不能讀這個變更"));
    let p = TempProject::remote("preflight-refused", &door.base);
    with_code(&p);
    assert_eq!(refused(&p.run(&APPLY)), "Error: 你不能讀這個變更\n");
}

/// A server that answers `instructions apply` of `demo`, with `rest` for the
/// other routes of the run.
fn apply_server(rest: &[(&str, u16, serde_json::Value)]) -> Fake {
    let fake = Fake::new();
    let route = |path: &str, status, body: &str| {
        fake.route(&format!("{PROJECT}{path}"), status, body);
    };
    route("/binding", 200, BINDING);
    let ready = serde_json::json!({
        "changeName": "demo", "changeDir": "changes/demo", "schemaName": "spec-driven",
        "contextFiles": { "tasks": "changes/demo/tasks.md" },
        "progress": {
            "total": 1, "complete": 0, "remaining": 1, "codeTotal": 1, "codeComplete": 0, "codeRemaining": 1,
        },
        "tasks": [{ "id": "1", "description": "1.1 Do it", "done": false, "manual": false }],
        "state": "ready", "locale": "en", "tdd": false, "audit": false, "instruction": "Go.",
    });
    route("/changes/demo/instructions/apply", 200, &ready.to_string());
    for (path, status, body) in rest {
        route(path, *status, &body.to_string());
    }
    fake
}

/// `GET /changes/demo` of [`apply_server`].
fn demo_status() -> serde_json::Value {
    serde_json::json!({
        "changeName": "demo", "schemaName": "spec-driven", "isComplete": false, "applyRequires": ["tasks"],
        "artifacts": [], "created": days_ago(0),
    })
}

/// The body of an error answer.
fn refusal(status: u16) -> serde_json::Value {
    serde_json::json!({ "status": status, "reason": "permission_denied", "message": "over" })
}

#[test]
fn a_login_that_ends_during_the_run_fails_the_verb() {
    let empty = serde_json::json!({ "snapshotId": "s1", "policyRevision": 1, "digest": "sha256:00", "documents": [] });
    let fake = apply_server(&[("/context", 200, empty), ("/changes/demo", 401, refusal(401))]);
    let p = TempProject::remote("preflight-login", &fake.project_url());
    with_code(&p);
    let stderr = refused(&p.run(&APPLY));
    assert!(stderr.contains("speclink auth login"), "{stderr}");
}

/// The answer to a read of the proposal: one that lists `src/gone.rs`.
fn proposal_answer() -> serde_json::Value {
    serde_json::json!({ "artifact": "proposal", "content": proposal(&["src/gone.rs"]), "version": 1 })
}

#[test]
fn specs_that_cannot_be_synced_leave_the_check_right() {
    // The verb goes on without the sync (spec context-projection「API 失敗不阻斷
    // 動詞」), and a check of nothing would say that no file is missing. What an
    // earlier run synced says so too: that proposal lists a file that is here.
    let p = pair_of("preflight-no-sync", &[change("demo", &days_ago(0), &proposal(&["src/here.rs"]), TASKS_OPEN)]);
    with_code(&p.remote);
    assert_eq!(remote_preflight(&p.remote, &APPLY)["status"], "clean");
    let down = serde_json::json!({ "status": 503, "reason": "unavailable", "message": "down" });
    let fake = apply_server(&[
        ("/context", 503, down),
        ("/changes/demo", 200, demo_status()),
        ("/changes/demo/artifacts/proposal", 200, proposal_answer()),
    ]);
    connect(&p.remote, &fake.project_url());
    let out = p.remote.run(&APPLY);
    succeeded(&out);
    assert!(stderr_of(&out).contains("context projection not refreshed"), "{}", stderr_of(&out));
    assert_eq!(json_of(&out)["preflight"]["missingFiles"][0]["path"], "src/gone.rs");
}

#[test]
fn a_proposal_that_cannot_be_read_either_fails_the_verb() {
    let down = serde_json::json!({ "status": 503, "reason": "unavailable", "message": "down" });
    for status in [401, 403] {
        let fake = apply_server(&[
            ("/context", 503, down.clone()),
            ("/changes/demo", 200, demo_status()),
            ("/changes/demo/artifacts/proposal", status, refusal(status)),
        ]);
        let p = TempProject::remote(&format!("preflight-unread-{status}"), &fake.project_url());
        with_code(&p);
        let stderr = refused(&p.run(&APPLY));
        assert!(stderr.contains("\nError: "), "{status}: {stderr}");
    }
}

#[test]
fn unchanged_specs_that_are_not_here_are_asked_for() {
    // The answer "nothing has moved" with no synced proposal to read: another
    // run in this checkout can take the files away while this one waits.
    let fake = apply_server(&[
        ("/context", 304, serde_json::Value::Null),
        ("/changes/demo", 200, demo_status()),
        ("/changes/demo/artifacts/proposal", 200, proposal_answer()),
    ]);
    let p = TempProject::remote("preflight-unchanged-gone", &fake.project_url());
    with_code(&p);
    assert_eq!(remote_preflight(&p, &APPLY)["missingFiles"][0]["path"], "src/gone.rs");
}

// --- 連到遠端的 checkout 在 worktree 內拒絕封存 ---

/// The remote project as a git repo with one commit, and a worktree of it on
/// `branch`, which is a project of its own to run in.
fn worktree_of(remote: &TempProject, branch: &str) -> TempProject {
    crate::change_landing::init_repo(&remote.dir);
    git(&remote.dir, &["add", "-A"]);
    git(&remote.dir, &["commit", "-q", "-m", "first"]);
    let mut name = remote.dir.file_name().unwrap().to_os_string();
    name.push("-worktree");
    let dir = remote.dir.with_file_name(name);
    let _ = std::fs::remove_dir_all(&dir);
    git(&remote.dir, &["worktree", "add", "-q", "-b", branch, dir.to_str().expect("a UTF-8 path")]);
    TempProject { dir }
}

/// Whether `name` is still among the changes in progress on the server.
fn is_active(p: &Pair, name: &str) -> bool {
    let list = json_of(&p.remote.run(&["list", "--json"]));
    list["changes"].as_array().unwrap().iter().any(|change| change["name"] == name)
}

/// `name` is in the server's archive, and not in progress any more.
fn assert_archived(p: &Pair, name: &str) {
    let list = json_of(&p.remote.run(&["list", "--archived", "--json"]));
    assert_eq!(names(&list, "archived"), [name], "{list}");
    assert!(!is_active(p, name));
}

fn archive_requests(p: &Pair) -> Vec<String> {
    p.door.verb_calls().into_iter().filter(|call| call.starts_with("POST ")).collect()
}

#[test]
fn a_worktree_does_not_archive_its_change_on_the_server() {
    let p = pair_of("archive-worktree", &[change("demo", "2026-11-01", &proposal(&[]), TASKS_OPEN)]);
    let worktree = worktree_of(&p.remote, "speclink/demo");
    let tasks = p.remote.run(&["artifact", "cat", "tasks", "--change", "demo"]);
    let asked = p.door.verb_calls().len();
    for args in [&["archive", "demo"][..], &["archive", "demo", "--mark-tasks-complete"], &["archive"]] {
        let stderr = refused(&worktree.run(args));
        for part in ["linked worktree", "'speclink/demo'", "not on the main branch yet", "speclink-worktree-merge"] {
            assert!(stderr.contains(part), "{args:?} says {part:?}: {stderr}");
        }
        assert!(
            stderr.ends_with("land the branch first:  speclink-worktree-merge, then archive from the main checkout\n"),
            "the way out is the local one: {stderr}"
        );
    }
    // A name needs no request to refuse; without one the list is read.
    assert_eq!(p.door.verb_calls()[asked..], ["GET /changes"]);
    assert_eq!(p.remote.run(&["artifact", "cat", "tasks", "--change", "demo"]).stdout, tasks.stdout);
    assert!(is_active(&p, "demo"));
}

#[test]
fn the_main_checkout_and_other_worktrees_archive_as_before() {
    let done = change("demo", "2026-11-01", &proposal(&[]), TASKS_DONE);
    // `.git` is a folder, on a branch with the prefix too.
    let p = pair_of("archive-main", &[done.clone()]);
    worktree_of(&p.remote, "speclink/other");
    git(&p.remote.dir, &["switch", "-q", "-c", "speclink/demo"]);
    succeeded(&p.remote.run(&["archive", "demo"]));
    assert_archived(&p, "demo");

    let p = pair_of("archive-other-branch", &[done]);
    let worktree = worktree_of(&p.remote, "feature/anything");
    succeeded(&worktree.run(&["archive", "demo"]));
    assert_archived(&p, "demo");
}

// --- 遠端封存可以省略變更名稱 ---

#[test]
fn archive_without_a_name_takes_the_only_change() {
    // The same run with the name, on a server of its own.
    let docs = [change("demo", "2026-11-01", &proposal(&[]), TASKS_DONE)];
    let (named, p) = (pair_of("archive-named", &docs), pair_of("archive-only", &docs));
    let (want, out) = (named.remote.run(&["archive", "demo"]), p.remote.run(&["archive"]));
    succeeded(&out);
    assert_eq!((stdout_of(&out), stderr_of(&out)), (stdout_of(&want), stderr_of(&want)));
    assert!(stdout_of(&out).contains("Archived: demo"), "{}", stdout_of(&out));
    assert_archived(&p, "demo");
}

#[test]
fn archive_without_a_name_keeps_its_flags() {
    let p = pair_of("archive-only-flags", &[change("demo", "2026-11-01", &proposal(&[]), TASKS_OPEN)]);
    let stderr = refused(&p.same(&["archive"]));
    assert!(stderr.contains("task"), "an open task still refuses: {stderr}");
    p.same_ok(&["archive", "--mark-tasks-complete", "--skip-specs"]);
    assert_archived(&p, "demo");
}

#[test]
fn archive_without_a_name_and_with_several_changes_lists_them() {
    let docs = |name| change(name, "2026-11-01", &proposal(&[]), TASKS_DONE);
    let p = pair_of("archive-several", &[docs("a"), docs("b")]);
    touched_at(&p, "a", TASKS_DONE, TEN);
    touched_at(&p, "b", TASKS_DONE, TWELVE);
    let stderr = refused(&p.same(&["archive"]));
    assert_eq!(stderr, "Error: Multiple changes found. Use --change to specify one: b, a\n");
    assert_eq!(archive_requests(&p), Vec::<String>::new());
    assert!(is_active(&p, "a") && is_active(&p, "b"));
}

#[test]
fn archive_without_a_name_and_without_a_change_is_an_error() {
    let p = pair("archive-none", &[("config.yaml", "schema: spec-driven\n")]);
    let stderr = refused(&p.same(&["archive"]));
    assert!(stderr.contains("No active changes."), "{stderr}");
    assert_eq!(archive_requests(&p), Vec::<String>::new());
}

// --- 遠端沒有指定變更時的失敗和本機相同 ---

/// The Server is asked for the name as it was typed: a `#`, a `?` or a `/` in
/// it never makes the verb act on another document.
#[test]
fn a_name_that_is_no_name_finds_nothing() {
    let docs = [
        ("config.yaml", "schema: spec-driven\n"),
        ("changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n"),
        ("changes/demo/proposal.md", "## Why\n\nIt stays.\n"),
    ];
    let p = pair("no-name", &docs);
    for args in [
        &["discard", "demo#x", "--force"][..],
        &["discard", "demo?force=true#"],
        &["discard", "x/../demo", "--force"],
        &["status", "--change", "demo?x"],
        &["artifact", "cat", "proposal", "--change", "demo#x"],
    ] {
        refused(&p.same(args));
    }
    assert_eq!(stdout_of(&p.same(&["artifact", "cat", "proposal", "--change", "demo"])), docs[2].1);
}

#[test]
fn a_document_kind_is_checked_after_the_change_when_no_name_was_given() {
    let p = pair("kind-order", &[("config.yaml", "schema: spec-driven\n")]);
    for args in [&["artifact", "cat", "notes"][..], &["new", "artifact", "notes"], &["new", "artifact", "spec"]] {
        let stderr = refused(&p.same(args));
        assert!(stderr.contains("No active changes."), "{args:?}: {stderr}");
    }
    let one = pair("spec-without-a-name", &[("changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n")]);
    let stderr = refused(&one.same(&["new", "artifact", "spec"]));
    assert!(stderr.starts_with("Error: Capability name is required for spec type."), "{stderr}");
}

#[test]
fn a_verb_that_needs_a_change_fails_when_there_is_none() {
    let p = pair("none-to-act-on", &[("config.yaml", "schema: spec-driven\n")]);
    for args in [
        &["artifact", "cat", "proposal"][..],
        &["new", "artifact", "proposal"],
        &["new", "artifact", "design", "--json"],
        &["task", "done", "1"],
        &["task", "undone", "1", "--json"],
    ] {
        let stderr = refused(&p.same(args));
        assert_eq!(stderr, "Error: No active changes. Create one with: speclink new change <name>\n", "{args:?}");
    }
    assert_eq!(p.door.verb_calls(), vec!["GET /changes"; 5], "nothing is read or written past the list");
}

#[test]
fn a_verb_that_only_looks_still_gives_its_line_when_there_is_no_change() {
    let p = pair("none-to-look-at", &[("config.yaml", "schema: spec-driven\n")]);
    for args in [&["status"][..], &["analyze"], &["instructions", "proposal"], &["drift"]] {
        let out = p.same_ok(args);
        assert_eq!(stdout_of(&out), "No active changes. Create one with: speclink new change <name>\n", "{args:?}");
    }
}

#[test]
fn several_names_and_all_are_still_refused() {
    let p = pair_of("archive-bulk", &[change("demo", "2026-11-01", &proposal(&[]), TASKS_DONE)]);
    for args in [&["archive", "--all"][..], &["archive", "demo", "other"]] {
        let stderr = refused(&p.remote.run(args));
        assert_eq!(stderr, "Error: bulk archive is not supported in remote mode — archive changes one at a time\n");
    }
    assert_eq!(p.door.verb_calls(), Vec::<String>::new());
}

// --- 遠端變更的排列順序和本機相同 ---

/// `a` is a day newer than `b` and `c`; `b` was touched last, then `a`, then `c`.
fn three_changes(tag: &str) -> Pair {
    let docs = |name, created| change(name, created, &proposal(&[]), TASKS_OPEN);
    let p = pair_of(tag, &[docs("a", "2026-11-02"), docs("b", "2026-11-01"), docs("c", "2026-11-01")]);
    touched_at(&p, "c", TASKS_OPEN, TEN);
    touched_at(&p, "a", TASKS_OPEN, TEN + 60);
    touched_at(&p, "b", TASKS_OPEN, TWELVE);
    p
}

fn names(list: &serde_json::Value, key: &str) -> Vec<String> {
    list[key].as_array().unwrap().iter().map(|item| item["name"].as_str().unwrap().to_string()).collect()
}

#[test]
fn a_change_list_stands_in_the_local_order() {
    let p = three_changes("order-list");
    for (sort, want) in [
        (&[][..], ["b", "a", "c"]),
        (&["--sort", "modified"], ["b", "a", "c"]),
        (&["--sort", "created"], ["a", "b", "c"]),
        (&["--sort", "name"], ["a", "b", "c"]),
        (&["--sort", "no-such-order"], ["b", "a", "c"]),
    ] {
        let json = p.same_ok(&[&["list", "--json"], sort].concat());
        assert_eq!(names(&json_of(&json), "changes"), want, "{sort:?}");
        p.same_ok(&[&["list", "--json", "--detail"], sort].concat());
        p.same_ok(&[&["list", "--no-color"], sort].concat());
    }
    assert_eq!(p.door.verb_calls(), vec!["GET /changes"; 15], "one request a run, as before");
}

#[test]
fn several_changes_are_validated_in_the_local_order() {
    let p = three_changes("order-validate");
    for args in [&["validate", "--changes", "--json"][..], &["validate", "--all", "--json"], &["validate", "--json"]] {
        let out = p.same_ok(args);
        let ids: Vec<String> =
            json_of(&out).as_array().unwrap().iter().map(|r| r["change"].as_str().unwrap().to_string()).collect();
        assert_eq!(ids, ["b", "a", "c"], "{args:?}");
    }
    p.same_ok(&["validate", "--changes", "--no-color"]);
}

#[test]
fn the_names_to_choose_from_stand_in_the_local_order() {
    let p = three_changes("order-names");
    for args in [
        &["status"][..],
        &["instructions", "apply"],
        &["analyze"],
        &["drift"],
        &["task", "done", "1.1"],
        &["archive"],
    ] {
        let stderr = refused(&p.remote.run(args));
        assert!(stderr.ends_with(" b, a, c\n"), "{args:?}: {stderr}");
    }
    p.same(&["status"]);
    p.same(&["analyze"]);
}

#[test]
fn a_server_that_gives_no_modified_time_leaves_the_list_in_name_order() {
    let fake = Fake::new();
    let summary = |name: &str| {
        serde_json::json!({ "name": name, "status": "in-progress", "summary": "", "completedTasks": 0, "totalTasks": 1 })
    };
    fake.route(&format!("{PROJECT}/binding"), 200, BINDING);
    fake.route(
        &format!("{PROJECT}/changes"),
        200,
        &serde_json::json!({ "changes": [summary("b"), summary("a")] }).to_string(),
    );
    let p = TempProject::remote("order-old-server", &fake.project_url());
    for args in [&["list", "--json"][..], &["list", "--json", "--sort", "created"]] {
        let out = p.run(args);
        succeeded(&out);
        assert_eq!(names(&json_of(&out), "changes"), ["a", "b"], "{args:?}");
        assert_eq!(stderr_of(&out), "");
    }
    assert_eq!(stdout_of(&p.run(&["list", "--no-color"])), "Changes:\n  • a [0/1]\n  • b [0/1]\n");
}

// --- 每個 station 收尾後清掉自己的 snapshots（change-diff-scope「frozen snapshot
// 綁定 discovery 與 validation patch」）---

#[test]
fn a_stamp_and_a_discard_on_a_server_clear_that_stations_snapshots() {
    let (own, other) = ("snapshots", "verify-snapshots");
    for ends_with in ["stamp", "discard"] {
        let p = pair_of(&format!("snapshots-{ends_with}"), &[change("demo", "2026-11-01", &proposal(&[]), TASKS_DONE)]);
        with_code(&p.remote);
        let scopes = p.remote.dir.join(".speclink").join("review-scopes").join("demo");
        for dir in [own, other] {
            std::fs::create_dir_all(scopes.join(dir)).unwrap();
            std::fs::write(scopes.join(dir).join("a.json"), "{}").unwrap();
        }
        std::fs::write(scopes.join("baseline.json"), "{}").unwrap();
        succeeded(&p.remote.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: src/here.rs\n"));
        succeeded(&p.remote.run(&["review", ends_with, "demo"]));
        let left = |name: &str| scopes.join(name).exists();
        assert!(!left(own), "{ends_with}: the station's own snapshots are gone");
        assert!(left(other) && left("baseline.json"), "{ends_with}: the other station's and the baseline stay");
    }
}

// --- 沒有帶 --stdin 的 new artifact：範本取自這個變更的產出流程 ---

#[test]
fn a_document_made_without_content_starts_from_the_changes_own_workflow() {
    // The project's workflow is spec-driven; this change has another one.
    let docs = [("changes/demo/.meta.yaml", "schema: no-spec-change\ncreated: 2026-11-01\n")];
    let p = pair("template", &docs);
    let args = ["new", "artifact", "proposal", "--change", "demo"];
    succeeded(&p.fs.run(&args));
    succeeded(&p.remote.run(&args));
    let local = std::fs::read_to_string(p.fs.spec_file("changes/demo/proposal.md")).unwrap();
    assert!(!local.is_empty(), "the workflow has a template");
    let cat = p.remote.run(&["artifact", "cat", "proposal", "--change", "demo"]);
    assert_eq!(stdout_of(&cat), local);
    // Without the change, the refusal is the one a write with content gets.
    refused(&p.same(&["new", "artifact", "proposal", "--change", "nope"]));
}

#[test]
fn a_document_of_a_workflow_the_server_does_not_know_is_not_made() {
    let p = pair("template-unknown", &[("changes/demo/.meta.yaml", "schema: my-flow\ncreated: 2026-11-01\n")]);
    // It is not the content that is wrong: the user gave none.
    let stderr = refused(&p.remote.run(&["new", "artifact", "proposal", "--change", "demo"]));
    assert!(stderr.starts_with("Error: Schema not found: Schema 'my-flow' not found"), "{stderr}");
    assert!(!p.door.verb_calls().iter().any(|call| call.starts_with("PUT")), "{:?}", p.door.verb_calls());
}
