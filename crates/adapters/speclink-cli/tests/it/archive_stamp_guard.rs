//! `speclink archive` of a checkout on a server compares the stamped code
//! before it sends the request (change remote-stale-stamp-guard; spec
//! change-lifecycle「連到遠端的 checkout 封存前比對蓋章後的內容」).
//!
//! The checkout is a real git repo and the server a real one (`door.rs`), which
//! keeps every request; a local project with the same documents and the same
//! code runs next to it, so its output is what the remote one is held to.

use crate::change_landing::{git, init_repo};
use crate::door::{door_with_hooks, refusing, PROJECT};
use crate::fake_server::Fake;
use crate::remote_fixtures::gone_after;
use crate::remote_read_verbs::{json_of, pair, stderr_of, stdout_of, Pair, TempProject, BINDING};
use speclink_core::station::content_fingerprint;
use std::process::Output;

const META_KEY: &str = "changes/demo/.meta.yaml";
const TASKS_KEY: &str = "changes/demo/tasks.md";
const DONE: &str = "- [x] 1.1 a\n";
const AT_MS: u64 = 1_794_477_600_000;
const ARCHIVE: [&str; 3] = ["archive", "demo", "-y"];

fn write(project: &TempProject, rel: &str, content: &str) {
    let path = rel.split('/').fold(project.dir.clone(), |path, part| path.join(part));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn write_both(p: &Pair, rel: &str, content: &str) {
    [&p.fs, &p.remote].iter().for_each(|project| write(project, rel, content));
}

/// Commit everything; the new commit.
fn commit(project: &TempProject, message: &str) -> String {
    git(&project.dir, &["add", "-A"]);
    git(&project.dir, &["commit", "-q", "-m", message]);
    git(&project.dir, &["rev-parse", "HEAD"])
}

fn ok(out: &Output) {
    assert!(out.status.success(), "stdout: {}\nstderr: {}", stdout_of(out), stderr_of(out));
}

fn stamp(project: &TempProject, station: &str, scope: &str) {
    ok(&project.run_stdin(&[station, "add-round", "demo", "--stdin"], &format!("**Scope**: {scope}\n")));
    ok(&project.run(&[station, "stamp", "demo"]));
}

/// Change demo with `tasks`, in a local project and on a server, each with
/// the code `src/a.rs` and `src/b.rs` in a git repo; `stamps` are the
/// stations and the files each of them covers.
fn stamped(tag: &str, tasks: &str, stamps: &[(&str, &str)]) -> Pair {
    let meta = "schema: spec-driven\ncreated: 2026-11-01\n";
    let p = pair(
        &format!("stamp-guard-{tag}"),
        &[(META_KEY, meta), ("changes/demo/proposal.md", "## Why\n\nx\n"), (TASKS_KEY, tasks)],
    );
    write_both(&p, ".gitignore", ".speclink/\n");
    write_both(&p, "src/a.rs", "fn a() {}\n");
    write_both(&p, "src/b.rs", "fn b() {}\n");
    for project in [&p.fs, &p.remote] {
        init_repo(&project.dir);
        commit(project, "code");
        stamps.iter().for_each(|(station, scope)| stamp(project, station, scope));
    }
    p
}

fn archives_sent(p: &Pair) -> usize {
    p.door.verb_calls().iter().filter(|call| call.contains("/archive")).count()
}

/// The remote archive fails with nothing on stdout, and the server got no archive request.
fn refused(p: &Pair, args: &[&str]) -> String {
    let before = (p.door.get(META_KEY), p.door.get(TASKS_KEY));
    let out = p.remote.run(args);
    assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{args:?}: {}", stderr_of(&out));
    assert_eq!(archives_sent(p), 0, "{args:?}: {:?}", p.door.verb_calls());
    assert_eq!((p.door.get(META_KEY), p.door.get(TASKS_KEY)), before, "{args:?}");
    stderr_of(&out)
}

#[test]
fn code_that_changed_after_the_stamp_is_not_archived() {
    // Scenario「蓋章後改過程式碼」。
    for stations in [&[("review", "src/a.rs, src/b.rs")][..], &[("review", "src/a.rs"), ("verify", "src/a.rs")]] {
        let p = stamped(&format!("edited-{}", stations.len()), DONE, stations);
        write_both(&p, "src/a.rs", "fn a() { edited() }\n");
        let stderr = refused(&p, &ARCHIVE);
        assert!(stderr.contains("'src/a.rs' changed after the stamp"), "{stderr}");
        for (station, _) in stations {
            assert!(stderr.contains(&format!("{station} stamp")), "{station}: {stderr}");
        }
        p.same(&ARCHIVE);
        // The same text in every language, with and without color.
        for locale in ["tw", "ja", "en"] {
            p.door.put("config.yaml", &format!("schema: spec-driven\nlocale: {locale}\n"), AT_MS);
            assert_eq!(refused(&p, &["archive", "demo", "-y", "--no-color"]), stderr, "{locale}");
        }
    }
}

#[test]
fn a_file_that_is_gone_counts_as_changed() {
    let p = stamped("gone", DONE, &[("verify", "src/a.rs")]);
    for project in [&p.fs, &p.remote] {
        std::fs::remove_file(project.dir.join("src").join("a.rs")).unwrap();
    }
    assert!(refused(&p, &ARCHIVE).contains("'src/a.rs'"));
    p.same(&ARCHIVE);
}

#[test]
fn the_same_content_is_archived_as_before() {
    // Scenario「內容相同時照常封存」。
    let p = stamped("same", DONE, &[("review", "src/a.rs, src/b.rs"), ("verify", "src/a.rs")]);
    let out = p.same_ok(&ARCHIVE);
    assert!(stdout_of(&out).starts_with("✓ Archived: demo → "), "{}", stdout_of(&out));
    assert_eq!(archives_sent(&p), 1);
    assert_eq!(p.door.get(META_KEY), None, "it left the changes in progress");
}

#[test]
fn line_endings_do_not_make_a_file_another_one() {
    let p = stamped("crlf", DONE, &[("review", "src/a.rs")]);
    write_both(&p, "src/a.rs", "fn a() {}\r\n");
    p.same_ok(&ARCHIVE);
}

#[test]
fn a_checkout_without_the_stamped_commit_is_told_to_update() {
    // Scenario「checkout 還沒有拿到蓋章的 commit」：commit 在這個 repo 的另一個分支上，或根本沒有。
    let p = stamped("behind", DONE, &[]);
    let dir = &p.remote.dir;
    git(dir, &["switch", "-q", "-c", "colleague"]);
    write(&p.remote, "src/a.rs", "fn a() { newer() }\n");
    let ahead = commit(&p.remote, "newer code");
    stamp(&p.remote, "review", "src/a.rs");
    stamp(&p.remote, "verify", "src/a.rs");
    git(dir, &["switch", "-q", "main"]);
    let recorded = p.door.get(META_KEY).unwrap();
    assert!(recorded.contains(&ahead), "{recorded}");

    for sha in [ahead.as_str(), "0123abc"] {
        p.door.put(META_KEY, &recorded.replace(&ahead, sha), AT_MS);
        let stderr = refused(&p, &ARCHIVE);
        let named: Vec<&str> = stderr.lines().filter(|line| line.contains(sha)).collect();
        assert_eq!(named.len(), 1, "one line for both stations: {stderr}");
        assert!(named[0].contains("this checkout") && named[0].contains("update"), "{stderr}");
        assert_eq!(stderr.matches("'src/a.rs' changed after the stamp").count(), 2, "{stderr}");
    }

    // The checkout catches up: the same archive goes through.
    p.door.put(META_KEY, &recorded, AT_MS);
    git(dir, &["merge", "-q", "--ff-only", "colleague"]);
    ok(&p.remote.run(&ARCHIVE));
}

#[test]
fn a_commit_that_is_not_known_or_cannot_be_looked_up_adds_no_line() {
    // 章沒有記下 commit、記下的不是 commit、git 不可用：都只有引擎的訊息。
    let p = stamped("no-line", DONE, &[("review", "src/a.rs")]);
    write_both(&p, "src/a.rs", "edited\n");
    let engine = stderr_of(&p.fs.run(&ARCHIVE));
    let recorded = p.door.get(META_KEY).unwrap();
    let commit_line = recorded.lines().find(|line| line.starts_with("reviewed_commit:")).expect("a commit");
    let not_a_commit = recorded.replace(commit_line, "reviewed_commit: --output=x");
    for meta in [recorded.replace(&format!("{commit_line}\n"), ""), not_a_commit] {
        p.door.put(META_KEY, &meta, AT_MS);
        assert_eq!(refused(&p, &ARCHIVE), engine);
    }
    p.door.put(META_KEY, &recorded.replace(commit_line, "reviewed_commit: 0123abc"), AT_MS);
    assert_ne!(refused(&p, &ARCHIVE), engine, "with git the line is there");
    std::fs::rename(p.remote.dir.join(".git"), p.remote.dir.join("no-git")).unwrap();
    assert_eq!(refused(&p, &ARCHIVE), engine);
}

#[test]
fn a_reopened_ticket_goes_along_with_its_flag() {
    // Scenario「帶旗標封存未結工單」。
    let p = stamped("carry", DONE, &[("review", "src/a.rs"), ("verify", "src/b.rs")]);
    write_both(&p, "src/a.rs", "edited\n");
    for project in [&p.fs, &p.remote] {
        ok(&project.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: src/a.rs\n"));
    }
    // Without the flag the open ticket is the reason, as in a local project.
    assert!(refused(&p, &ARCHIVE).contains("has an open review ticket"));
    p.same(&ARCHIVE);
    p.same_ok(&["archive", "demo", "-y", "--carry-review"]);
    let archived = json_of(&p.remote.run(&["list", "--archived", "--json"]));
    assert_eq!(archived["archived"][0]["reviewOutcome"], "notPassed", "{archived}");
}

#[test]
fn a_stale_stamp_stops_the_flag_that_checks_the_tasks() {
    // Scenario「帶 --mark-tasks-complete 而章已失效」。
    let tasks = "- [x] 1.1 a\n- [ ] [M] 1.2 try it by hand\n";
    let p = stamped("mark", tasks, &[("review", "src/a.rs")]);
    write_both(&p, "src/a.rs", "edited\n");
    let args = ["archive", "demo", "-y", "--mark-tasks-complete"];
    assert!(refused(&p, &args).contains("'src/a.rs' changed after the stamp"));
    assert_eq!(p.door.get(TASKS_KEY).as_deref(), Some(tasks));
    p.same(&args);
    // The open task alone is the reason without the flag, before the stamp.
    assert!(refused(&p, &ARCHIVE).contains("1/2 tasks complete"));
    p.same(&ARCHIVE);
}

#[test]
fn tasks_that_moved_after_the_stamp_are_named_and_not_the_checkout() {
    let p = stamped("tasks", DONE, &[("review", "src/a.rs")]);
    let more = "- [x] 1.1 a\n- [x] 1.2 b\n";
    p.door.put(TASKS_KEY, more, AT_MS);
    std::fs::write(p.fs.spec_file(TASKS_KEY), more).unwrap();
    let recorded = p.door.get(META_KEY).unwrap();
    let commit = git(&p.remote.dir, &["rev-parse", "HEAD"]);
    p.door.put(META_KEY, &recorded.replace(&commit, "0123abc"), AT_MS);
    let stderr = refused(&p, &ARCHIVE);
    assert!(stderr.contains("tasks moved after the stamp") && !stderr.contains("0123abc"), "{stderr}");
    p.same(&ARCHIVE);
}

#[test]
fn a_change_without_a_stamp_costs_one_read() {
    // Scenario「沒有章」：只多讀變更一次，不讀任務清單。
    let p = stamped("none", DONE, &[]);
    write_both(&p, "src/a.rs", "edited\n");
    p.same_ok(&ARCHIVE);
    assert_eq!(
        p.door.verb_calls(),
        ["GET /changes/demo", "POST /changes/demo/archive?carryReview=false&carryVerify=false"]
    );
}

#[test]
fn a_change_the_server_does_not_have_gets_the_archives_own_answer() {
    let p = stamped("ghost", DONE, &[]);
    p.same(&["archive", "ghost", "-y"]);
    let asked = p.door.verb_calls();
    assert_eq!(asked[..2], ["GET /changes/ghost", "GET /changes"], "{asked:?}");
    assert!(asked.len() == 3 && asked[2].starts_with("POST /changes/ghost/archive"), "{asked:?}");
}

#[test]
fn a_stamp_the_server_cannot_show_is_not_passed_over() {
    // Scenario「Server 不認得變更的流程」：讀變更回的是 not_found，和變更不存在一樣。
    let p = stamped("schema", DONE, &[("review", "src/a.rs")]);
    let recorded = p.door.get(META_KEY).unwrap();
    let of_schema = |meta: &str| meta.replace("schema: spec-driven", "schema: my-flow");
    p.door.put(META_KEY, &of_schema(&recorded), AT_MS);
    write(&p.remote, "src/a.rs", "fn a() { edited() }\n");
    let stderr = refused(&p, &ARCHIVE);
    for part in ["Schema 'my-flow' not found", "nothing was archived", "`speclink change schema demo <schema>`"] {
        assert!(stderr.contains(part), "{part:?}: {stderr}");
    }

    // The way out it names: with a schema the server knows, the code is compared.
    ok(&p.remote.run(&["change", "schema", "demo", "spec-driven"]));
    assert!(refused(&p, &ARCHIVE).contains("'src/a.rs' changed after the stamp"));
    write(&p.remote, "src/a.rs", "fn a() {}\n");
    ok(&p.remote.run(&ARCHIVE));

    // Without a stamp the schema is no reason to stop.
    let p = stamped("schema-unstamped", DONE, &[]);
    p.door.put(META_KEY, &of_schema(&p.door.get(META_KEY).unwrap()), AT_MS);
    ok(&p.remote.run(&ARCHIVE));
}

#[test]
fn the_server_refuses_the_only_stamp_when_a_ticket_is_open() {
    // Scenario「唯一的章有未結工單」：工單開著時那一站沒有章可比對，請求照樣送出。
    let p = stamped("covered", DONE, &[("review", "src/a.rs")]);
    write_both(&p, "src/a.rs", "edited\n");
    for project in [&p.fs, &p.remote] {
        ok(&project.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: src/a.rs\n"));
    }
    let before = p.door.get(META_KEY);
    let out = p.same(&ARCHIVE);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr_of(&out).contains("has an open review ticket"), "{}", stderr_of(&out));
    assert_eq!((archives_sent(&p), p.door.get(META_KEY)), (1, before));
}

#[test]
fn a_stamped_path_that_leaves_the_checkout_is_not_read() {
    // 檔案在而且內容相符：照讀就會放行，所以放行代表讀過它。
    let p = stamped("outside", DONE, &[("review", "src/a.rs")]);
    let outside = p.remote.dir.with_file_name(format!("stamp-guard-outside-{}.txt", std::process::id()));
    std::fs::write(&outside, "outside\n").unwrap();
    let recorded = p.door.get(META_KEY).unwrap();
    let (hash, theirs) = (content_fingerprint("fn a() {}\n"), content_fingerprint("outside\n"));
    let absolute = outside.to_str().unwrap().to_string();
    let up = format!("../{}", outside.file_name().unwrap().to_str().unwrap());
    for path in [up, absolute] {
        let meta = recorded.replace("src/a.rs", &format!("'{path}'")).replace(&hash, &theirs);
        assert!(meta.contains(&path) && meta.contains(&theirs), "{meta}");
        p.door.put(META_KEY, &meta, AT_MS);
        assert!(refused(&p, &ARCHIVE).contains("changed after the stamp"), "{path}");
    }
    std::fs::remove_file(outside).unwrap();
}

#[test]
fn a_read_the_server_refuses_is_no_reason_to_skip_the_check() {
    for command in ["status", "artifact-cat"] {
        let docs = {
            let p = stamped(&format!("denied-{command}"), DONE, &[("review", "src/a.rs")]);
            [META_KEY, TASKS_KEY].map(|key| (key, p.door.get(key).unwrap()))
        };
        let docs: Vec<(&str, &str)> = docs.iter().map(|(key, text)| (*key, text.as_str())).collect();
        let door = door_with_hooks(&docs, AT_MS, refusing(command, "只有管理員能讀"));
        let project = TempProject::remote(&format!("stamp-guard-denied-{command}"), &door.base);
        write(&project, "src/a.rs", "fn a() {}\n");
        let out = project.run(&ARCHIVE);
        assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{command}");
        assert_eq!(stderr_of(&out), "Error: 只有管理員能讀\n", "{command}");
        assert!(door.verb_calls().iter().all(|call| !call.contains("/archive")), "{:?}", door.verb_calls());
    }
}

#[test]
fn a_connection_that_breaks_before_the_check_archives_nothing() {
    // Scenario「途中離線」：握手之後就再也連不上。
    let (base, served) = gone_after(vec![BINDING.to_string()]);
    let project = TempProject::remote("stamp-guard-offline", &base);
    let out = project.run(&ARCHIVE);
    assert!(served.join().unwrap()[0].contains("/binding "));
    assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""));
    assert!(stderr_of(&out).contains("server unreachable"), "{}", stderr_of(&out));
}

#[test]
fn a_server_that_reports_no_stations_archives_with_a_line_about_it() {
    let bare = r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":true,"applyRequires":[],"artifacts":[]}"#;
    let archived = r#"{"specs":[],"datedName":"2026-12-26-demo","snapshotCreated":false,"archivedDiscussions":[],"evidenceRecorded":true}"#;
    let fake = Fake::new();
    fake.route(&format!("{PROJECT}/binding"), 200, BINDING)
        .route(&format!("{PROJECT}/changes/demo"), 200, bare)
        .route(&format!("{PROJECT}/changes/demo/archive"), 200, archived);
    let out = TempProject::remote("stamp-guard-old-server", &fake.project_url()).run(&ARCHIVE);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ Archived: demo → 2026-12-26-demo\n");
    let stderr = stderr_of(&out);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("does not report") && stderr.contains("not compared"), "{stderr}");
    assert_eq!(fake.paths().last(), Some(&format!("{PROJECT}/changes/demo/archive")));
}
