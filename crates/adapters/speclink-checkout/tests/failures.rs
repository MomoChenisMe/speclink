//! What a verb gives when it fails: the code (one table row each), the text,
//! the output given before the failure, and the files, which stay as they were.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use speclink_checkout::{code_of, never_runs, run, Checkout, Io, RemoteSpecs, Specs};
use speclink_core::command::{CommandError, ErrorCode};
use speclink_core::workspace::Workspace;
use speclink_remote::client::Client;
use speclink_remote::transport::{Request, Response, Transport};
use speclink_remote::RemoteError;
use speclink_verbs::render::Rendered;

const TASKS: &str = "- [x] 1.1 a\n";
/// Finds nothing that blocks a stamp.
const ROUND: &str = "**Scope**: src/lib.rs\n\n- [SUGGESTION] src/lib.rs — a thing\n";

/// A project in its own folder: change `demo` with its task done, `src/lib.rs`
/// committed. The process's current directory is never in it.
struct Project {
    base: PathBuf,
}

impl Project {
    fn new(tag: &str) -> Project {
        let base = std::env::temp_dir().join(format!("speclink-checkout-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let p = Project { base };
        p.write("src/lib.rs", "fn a() {}\n");
        p.write(".gitignore", ".speclink/\n");
        p.change("demo");
        p
    }

    /// The same as a git checkout.
    fn git_checkout(tag: &str) -> Project {
        let p = Project::new(tag);
        p.git(&["init", "-q", "-b", "main"]);
        p.git(&["config", "core.autocrlf", "false"]);
        p.git(&["config", "user.name", "Sandbox Tester"]);
        p.git(&["config", "user.email", "sandbox@example.com"]);
        p.commit();
        p
    }

    fn root(&self) -> PathBuf {
        self.base.join("repo")
    }

    fn write(&self, path: &str, text: &str) {
        let file = path.split('/').fold(self.root(), |dir, part| dir.join(part));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn change(&self, name: &str) {
        self.write(&format!("speclink/changes/{name}/.meta.yaml"), "schema: spec-driven\ncreated: 2026-07-01\n");
        self.write(&format!("speclink/changes/{name}/proposal.md"), "## Why\n\nDemo.\n");
        self.write(&format!("speclink/changes/{name}/tasks.md"), TASKS);
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git").args(args).current_dir(self.root()).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "x"]);
    }

    fn run(&self, argv: &[&str], stdin: Option<&str>) -> (Vec<Rendered>, Result<(), CommandError>) {
        self.run_with(&Specs::Local, argv, stdin)
    }

    fn run_with(&self, specs: &Specs, argv: &[&str], stdin: Option<&str>) -> (Vec<Rendered>, Result<(), CommandError>) {
        let given = RefCell::new(Vec::new());
        let checkout = Checkout {
            ws: Workspace { root: self.root(), spec_dir_name: "speclink".into() },
            actor: Some("Rev <rev@example.com>".into()),
            env: &|_| None,
            user_config_dir: self.base.join("home"),
            relative_to: self.root(),
        };
        let io = Io {
            stdin: &|_| stdin.map(str::to_string),
            color: false,
            out: &|rendered| given.borrow_mut().push(rendered),
        };
        let verb = speclink_verbs::parse(argv).unwrap_or_else(|e| panic!("{argv:?}: {}", e.message));
        let result = run(&checkout, specs, &verb, &io);
        (given.into_inner(), result)
    }

    fn ok(&self, argv: &[&str], stdin: Option<&str>) {
        let (_, result) = self.run(argv, stdin);
        result.unwrap_or_else(|e| panic!("{argv:?}: {}", e.message));
    }

    /// The verb fails with `code`, its text has `text`, and it wrote nothing.
    fn fails(&self, argv: &[&str], stdin: Option<&str>, code: ErrorCode, text: &str) {
        let before = files(&self.root());
        let (_, result) = self.run(argv, stdin);
        let e = result.expect_err(&format!("{argv:?} fails"));
        assert_eq!((e.code, e.message.contains(text)), (code, true), "{argv:?}: {}", e.message);
        assert_eq!(files(&self.root()), before, "{argv:?} wrote something");
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

/// Every file under `dir`, git's own left out.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else {
                let content = std::fs::read(&path).unwrap();
                found.insert(path, content);
            }
        }
    }
    found
}

#[test]
fn a_change_that_is_not_there_is_not_found() {
    let p = Project::git_checkout("ghost");
    for argv in [
        &["review", "scope", "ghost"][..],
        &["verify", "scope", "ghost"],
        &["review", "prepare", "ghost"],
        &["review", "carry", "ghost", "--base", "HEAD", "--stamped", "HEAD"],
    ] {
        p.fails(argv, None, ErrorCode::NotFound, "change not found: ghost");
    }
    for argv in [
        &["archive", "demo", "ghost"][..],
        &["change", "rank", "ghost", "--after", "demo"],
        &["change", "field", "set", "ghost", "a=b"],
        &["change", "landed", "ghost", "--commit", "abc1234"],
        &["show", "ghost"],
        &["discuss", "show", "ghost"],
    ] {
        p.fails(argv, None, ErrorCode::NotFound, "ghost");
    }
}

#[test]
fn a_round_the_ticket_cannot_take_is_invalid_argv() {
    let p = Project::git_checkout("round");
    let outside = "**Scope**: src/lib.rs\n\n- [WARNING] src/other.rs — a thing\n";
    p.fails(&["review", "add-round", "demo", "--stdin"], Some(outside), ErrorCode::InvalidArgv, "src/other.rs");
    p.fails(&["verify", "add-round", "demo", "--stdin"], Some("text"), ErrorCode::InvalidArgv, "**Scope**:");
}

#[test]
fn a_file_that_does_not_parse_is_invalid_config() {
    let p = Project::git_checkout("parse");
    p.write("speclink/changes/demo/.meta.yaml", "schema: [\n");
    p.fails(&["review", "prepare", "demo"], None, ErrorCode::InvalidConfig, "schema");
    p.fails(&["review", "carry", "demo", "--base", "HEAD", "--stamped", "HEAD"], None, ErrorCode::InvalidConfig, "schema");
    p.write("speclink/config.yaml", "tdd: [\n");
    p.fails(&["workflow-config", "set", "tdd", "true"], None, ErrorCode::InvalidConfig, "config.yaml");
}

#[test]
fn a_checkout_that_is_not_in_the_state_the_verb_needs_is_refused() {
    let no_git = Project::new("no-git");
    no_git.ok(&["review", "add-round", "demo", "--stdin"], Some(ROUND));
    no_git.ok(&["review", "stamp", "demo"], None);
    let carry = |base| ["review", "carry", "demo", "--base", base, "--stamped", "HEAD"];
    no_git.fails(&carry("HEAD"), None, ErrorCode::Refused, "git");

    let p = Project::git_checkout("refused");
    p.ok(&["review", "prepare", "demo"], None);
    p.ok(&["review", "add-round", "demo", "--stdin"], Some(ROUND));
    // The ticket is still open.
    p.fails(&["review", "prepare", "demo", "--base", "HEAD"], None, ErrorCode::Refused, "still open");
    p.ok(&["review", "stamp", "demo"], None);
    p.commit();
    p.fails(&carry("nope"), None, ErrorCode::Refused, "nope");
    p.fails(&["review", "prepare", "demo", "--base", "nope"], None, ErrorCode::Refused, "nope");
    p.write("src/lib.rs", "fn b() {}\n");
    p.fails(&carry("HEAD"), None, ErrorCode::Refused, "src/lib.rs");
    let pin = format!("sha256:{}", "a".repeat(64));
    p.ok(&["review", "prepare", "demo", "--base", "HEAD"], None);
    p.fails(
        &["review", "scope", "demo", "--candidate-hash", &pin, "--include-hunk", "x"],
        None,
        ErrorCode::Refused,
        "candidate",
    );
}

#[test]
fn turning_the_worktree_policy_off_with_a_worktree_open_is_refused() {
    let p = Project::git_checkout("teardown");
    p.write("speclink/config.yaml", "worktree: true\n");
    p.commit();
    let copy = p.base.join("repo.worktrees").join("demo");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    p.git(&["worktree", "add", "-q", "-b", "speclink/demo", copy.to_str().unwrap()]);
    p.fails(&["workflow-config", "set", "worktree", "false"], None, ErrorCode::Refused, "speclink/demo");
}

#[test]
fn a_verb_the_mode_does_not_have_is_an_error() {
    let p = Project::git_checkout("other");
    p.fails(&["claim", "demo"], None, ErrorCode::Error, "claim requires a remote store");
}

/// A name that is a path reaches a folder that is there, and the snapshot
/// would be written next to it, outside the project even. The empty name, `.`
/// and `archive` reach a folder too, and none of them is a change.
#[test]
fn a_change_name_that_is_no_change_name_writes_no_snapshot() {
    let p = Project::git_checkout("path-names");
    let outside = p.base.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    p.write("speclink/changes/archive/2026-01-01-old/.meta.yaml", "schema: spec-driven\n");
    let refused = |name: &str, code: ErrorCode, words: &str| {
        for argv in [
            &["review", "prepare", name][..],
            &["review", "prepare", name, "--base", "HEAD"],
            &["review", "scope", name],
            &["verify", "scope", name],
        ] {
            p.fails(argv, None, code, &format!("{words}: {name}"));
        }
    };
    for name in ["../../../outside", "../changes/demo", "..", "archive/2026-01-01-old"] {
        refused(name, ErrorCode::Error, "invalid change name");
    }
    for name in ["", ".", "archive"] {
        refused(name, ErrorCode::NotFound, "change not found");
        p.fails(&["review", "show", name], None, ErrorCode::NotFound, &format!("change not found: {name}"));
    }
    assert_eq!(files(&outside), BTreeMap::new());
    // A name that is no folder keeps its answer.
    p.fails(&["review", "prepare", "../ghost"], None, ErrorCode::NotFound, "change not found: ../ghost");
}

/// The other verbs that go straight to the documents under the name they get:
/// one that is a path would change the files of an archived change, or of a
/// folder outside the project.
#[test]
fn a_change_name_that_is_a_path_changes_no_document() {
    let p = Project::git_checkout("path-documents");
    p.ok(&["discuss", "new", "Topic", "--slug", "topic"], None);
    let meta = "schema: spec-driven\nfrom_discussion: topic\nrestale_from: topic\n";
    for folder in ["speclink/changes/archive/2026-01-01-old", "../outside"] {
        p.write(&format!("{folder}/.meta.yaml"), meta);
        p.write(&format!("{folder}/tasks.md"), "- [x] 1 a\n- [ ] 2 b\n");
    }
    let outside = files(&p.base.join("outside"));
    for name in ["archive/2026-01-01-old", "../../../outside"] {
        for argv in [
            &["task", "done", "2", "--change", name][..],
            &["task", "undone", "1", "--change", name],
            &["discuss", "link", "topic", name],
            &["discuss", "seal", "topic", name],
        ] {
            p.fails(argv, None, ErrorCode::Error, &format!("invalid change name: {name}"));
        }
    }
    assert_eq!(files(&p.base.join("outside")), outside);
    p.fails(&["task", "done", "1", "--change", "../ghost"], None, ErrorCode::NotFound, "tasks.md not found");
    p.fails(&["discuss", "link", "topic", "../ghost"], None, ErrorCode::Error, "Change '../ghost' not found.");
}

/// `--from` starts from the folder the caller names. The process's current
/// directory is another one here, as it is in a Node process.
#[test]
fn a_relative_from_does_not_start_from_the_current_directory() {
    let p = Project::git_checkout("relative-from");
    let source = p.base.join("wt");
    std::fs::create_dir_all(&source).unwrap();
    let prepare = ["review", "prepare", "demo", "--base", "HEAD", "--from", "../wt"];
    p.fails(&prepare, None, ErrorCode::Refused, "--from '../wt' is not a git checkout");
    std::fs::create_dir_all(source.join(".git")).unwrap();
    p.ok(&prepare, None);
    p.fails(&["review", "prepare", "demo", "--base", "HEAD", "--from", "../gone"], None, ErrorCode::Refused, "'../gone' does not exist");
}

/// A result the caller goes on with: the value has the failure's text, the
/// text for stdout does not.
#[test]
fn a_scope_that_needs_a_decision_gives_its_value_and_then_fails() {
    let p = Project::git_checkout("decide");
    for (argv, stdout) in [(&["review", "scope", "demo", "--json"][..], true), (&["review", "scope", "demo"], false)] {
        let (given, result) = p.run(argv, None);
        let e = result.expect_err("needs a decision");
        assert_eq!(e.code, ErrorCode::Refused);
        assert_eq!(given.len(), 1);
        let value = given[0].json.as_ref().expect("the value is given");
        assert_eq!((value["state"].as_str(), value["failure"].as_str()), (Some("needsInput"), Some(e.message.as_str())));
        assert_eq!((given[0].stdout.contains("needsInput"), given[0].stdout.contains("failure")), (stdout, false));
        assert_eq!(given[0].stderr, "", "the failure's text is the error's");
    }
}

/// What was archived before the failure has been given out, one piece per
/// change, and the report names the rest.
#[test]
fn a_bulk_archive_that_stops_has_given_what_came_before() {
    let p = Project::git_checkout("bulk");
    p.change("waits");
    p.change("stuck");
    p.ok(&["review", "add-round", "stuck", "--stdin"], Some(ROUND));

    let (given, result) = p.run(&["archive", "demo", "stuck", "waits", "--yes", "--skip-specs"], None);
    let e = result.expect_err("stuck has an open ticket");
    assert_eq!((e.code, e.message.as_str()), (ErrorCode::Refused, "bulk archive failed at 'stuck'"));
    assert_eq!(given.len(), 2, "{given:?}");
    assert!(given[0].stdout.contains("Archived: demo"), "{}", given[0].stdout);
    let report = &given[1].stdout;
    for line in ["Bulk archive aborted at 'stuck'", "Archived: demo", "Untouched: waits"] {
        assert!(report.contains(line), "{line} in {report}");
    }
    let changes = p.root().join("speclink").join("changes");
    assert_eq!(
        ["demo", "stuck", "waits"].map(|name| changes.join(name).is_dir()),
        [false, true, true],
        "what is archived stays archived, the rest is not touched"
    );
}

// --- the specs on a Server ---

/// A Server that answers every path of the `demo` project from `answers`
/// (`METHOD path`, status, content) and anything else with its own 404. It
/// keeps the requests that came.
#[derive(Clone)]
struct Server {
    answers: Arc<Vec<(&'static str, u16, String)>>,
    seen: Arc<Mutex<Vec<String>>>,
    down: bool,
}

impl Server {
    fn new(answers: &[(&'static str, u16, &str)]) -> Server {
        let answers = answers.iter().map(|(line, status, body)| (*line, *status, body.to_string())).collect();
        Server { answers: Arc::new(answers), seen: Arc::default(), down: false }
    }

    /// One path fails with `status` and `reason`; the rest is as `answers`.
    fn failing(line: &'static str, status: u16, reason: &str, answers: &[(&'static str, u16, &str)]) -> Server {
        let body = format!(r#"{{"status":{status},"reason":"{reason}","message":"the server's words"}}"#);
        Server::new(&[&[(line, status, body.as_str())], answers].concat())
    }
}

impl Transport for Server {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        let path = request.url.split_once("/projects/demo").expect("a request of the project").1;
        let line = format!("{} {path}", request.method);
        self.seen.lock().unwrap().push(line.clone());
        if self.down {
            return Err(RemoteError::unreachable("no route"));
        }
        let not_there = (404, r#"{"status":404,"reason":"not_found","message":"not there"}"#.to_string());
        let (status, body) = self
            .answers
            .iter()
            .find(|(known, ..)| *known == line)
            .map_or(not_there, |(_, status, body)| (*status, body.clone()));
        Ok(Response { status, body: body.into_bytes() })
    }
}

const NO_CHANGES: (&str, u16, &str) = ("GET /changes", 200, r#"{"changes":[]}"#);
const ONE_CHANGE: (&str, u16, &str) =
    ("GET /changes", 200, r#"{"changes":[{"name":"demo","status":"done","completedTasks":1,"totalTasks":1}]}"#);
const TWO_CHANGES: (&str, u16, &str) = (
    "GET /changes",
    200,
    r#"{"changes":[{"name":"a","status":"done","completedTasks":1,"totalTasks":1},{"name":"b","status":"done","completedTasks":1,"totalTasks":1}]}"#,
);
const NO_SPECS: (&str, u16, &str) = ("GET /specs", 200, r#"{"specs":[]}"#);

impl Project {
    fn run_on(&self, server: &Server, argv: &[&str], stdin: Option<&str>) -> (Vec<Rendered>, CommandError) {
        let binding = serde_json::from_str(
            r#"{"actor":{"id":"u","name":"U"},"project":{"id":"p","key":"demo","name":"Demo"},"repo":{"id":"r","key":"backend","name":"Backend"},"apiVersion":"1","engineVersion":"0.1.0","capabilities":{"skills":{"version":"0.0.1"}}}"#,
        )
        .unwrap();
        let base = "http://speclink.invalid/api/speclink/v1/projects/demo";
        let client = Client::with_transport(base, Some("backend"), Box::new(server.clone()));
        let specs = RemoteSpecs::new(client, &binding);
        let (given, result) = self.run_with(&Specs::Remote(&specs), argv, stdin);
        (given, result.expect_err(&format!("{argv:?} fails")))
    }
}

/// The two modes give one code and one text.
fn same_failure(p: &Project, server: &Server, argv: &[&str], code: &str) {
    let stdin = argv.contains(&"--stdin").then_some("text");
    let (given, remote) = p.run_on(server, argv, stdin);
    let local = p.run(argv, stdin).1.expect_err(&format!("{argv:?} fails here too"));
    assert_eq!((code_of(&remote), remote.message.as_str()), (code, local.message.as_str()), "{argv:?}");
    assert_eq!(code_of(&local), code, "{argv:?}");
    assert!(given.is_empty(), "{argv:?}: nothing was given: {given:?}");
}

#[test]
fn a_failure_the_engine_finds_itself_has_the_local_code() {
    let p = Project::new("same-code-none");
    std::fs::remove_dir_all(p.root().join("speclink/changes/demo")).unwrap();
    let none = Server::new(&[NO_CHANGES, NO_SPECS]);
    for argv in [
        &["archive"][..],
        &["artifact", "cat", "proposal"],
        &["new", "artifact", "proposal", "--stdin"],
        &["task", "done", "1"],
        &["task", "undone", "1", "--json"],
    ] {
        same_failure(&p, &none, argv, "not_found");
    }
    // With no name the change comes first, then the kind of document.
    for argv in [
        &["artifact", "cat", "notes"][..],
        &["new", "artifact", "notes", "--stdin"],
        &["new", "artifact", "spec", "--stdin"],
    ] {
        same_failure(&p, &none, argv, "not_found");
    }
    for argv in [&["show", "x"][..], &["show", "x", "--item-type", "spec"], &["show", "x", "--item-type", "change"]] {
        same_failure(&p, &none, argv, "not_found");
    }
    assert!(none.seen.lock().unwrap().iter().all(|line| line.starts_with("GET ")), "nothing is written");

    let p = Project::new("same-code-one");
    let one = Server::new(&[ONE_CHANGE, NO_SPECS]);
    for argv in [
        &["show"][..],
        &["show", "x", "--item-type", "task"],
        &["artifact", "cat", "notes"],
        &["new", "artifact", "notes", "--stdin"],
        &["validate", "x", "--specs"],
    ] {
        same_failure(&p, &one, argv, "invalid_argv");
    }
    same_failure(&p, &one, &["new", "artifact", "spec", "--stdin"], "error");
    // With a name the kind comes first.
    for argv in [
        &["artifact", "cat", "notes", "--change", "demo"][..],
        &["new", "artifact", "notes", "--change", "demo", "--stdin"],
    ] {
        same_failure(&p, &one, argv, "invalid_argv");
    }
    // Not a git checkout: there is no commit to report.
    same_failure(&p, &one, &["change", "landed", "demo"], "invalid_argv");

    let two = Server::new(&[TWO_CHANGES]);
    for argv in [
        &["status"][..],
        &["archive"],
        &["task", "done", "1"],
        &["analyze"],
        &["drift"],
        &["artifact", "cat", "notes"],
        &["new", "artifact", "notes", "--stdin"],
    ] {
        let (_, remote) = p.run_on(&two, argv, None);
        assert_eq!((code_of(&remote), remote.message.contains("a, b")), ("invalid_argv", true), "{argv:?}: {remote}");
    }
}

/// Every row of the code table of the spec 「規格在 Server 時的錯誤碼」 that a
/// verb can meet after the handshake.
#[test]
fn a_failure_of_the_server_has_its_code() {
    let p = Project::new("server-codes");
    for (status, reason, code) in [
        (404, "not_found", "not_found"),
        (400, "invalid_argument", "invalid_argv"),
        (422, "invalid_config", "invalid_config"),
        (409, "refused", "refused"),
        (409, "revision_conflict", "revision_conflict"),
        (401, "permission_denied", "permission_denied"),
        (403, "permission_denied", "permission_denied"),
        (500, "internal", "unavailable"),
        (503, "unavailable", "unavailable"),
        (418, "teapot", "error"),
    ] {
        let server = Server::failing("GET /changes/demo", status, reason, &[]);
        let (_, e) = p.run_on(&server, &["status", "--change", "demo"], None);
        assert_eq!(code_of(&e), code, "{status} {reason}: {e}");
    }
    let down = Server { down: true, ..Server::new(&[]) };
    let (_, e) = p.run_on(&down, &["list"], None);
    assert_eq!((code_of(&e), e.message.as_str()), ("unavailable", "server unreachable — no route"));

    // A 404 that says nothing is still a 404.
    let silent = Server::new(&[("GET /changes/demo", 404, "")]);
    assert_eq!(code_of(&p.run_on(&silent, &["status", "--change", "demo"], None).1), "not_found");

    // An answer that is not the Server's: another kind of page.
    let page = Server::new(&[("GET /changes", 200, "<html>")]);
    assert_eq!(code_of(&p.run_on(&page, &["list"], None).1), "error");
}

/// A failure that a verb says in its own words keeps the Server's code.
#[test]
fn a_reworded_failure_keeps_its_code() {
    let p = Project::git_checkout("reworded");
    let config = ("GET /config", 200, r#"{"content":"schema: spec-driven\n","revision":1}"#);
    let raced = Server::failing("PUT /config", 409, "revision_conflict", &[config]);
    let (_, e) = p.run_on(&raced, &["workflow-config", "set", "tdd", "true"], None);
    assert!(e.message.starts_with("the workflow config was updated by someone else"), "{e}");
    assert_eq!(code_of(&e), "revision_conflict");

    let no_evidence = Server::failing("GET /changes/a/evidence", 503, "unavailable", &[TWO_CHANGES]);
    let (_, e) = p.run_on(&no_evidence, &["review", "scope", "a"], None);
    assert!(e.message.starts_with("could not read change evidence for 'a': "), "{e}");
    assert_eq!(code_of(&e), "unavailable");
}

/// The setting stands and only the skill files are behind. The Server's code
/// would ask for the same call again, which finds nothing to change and never
/// gets to the skill files.
#[test]
fn skills_that_do_not_come_after_the_policy_is_written_are_an_error() {
    let p = Project::git_checkout("policy-written");
    p.write(".speclink.yaml", "tools: [claude]\n");
    let config = ("GET /config", 200, r#"{"content":"schema: spec-driven\n","revision":1}"#);
    let written = ("PUT /config", 200, r#"{"revision":2}"#);
    let server = Server::failing("POST /skills", 503, "unavailable", &[config, written]);
    let (_, e) = p.run_on(&server, &["workflow-config", "set", "worktree", "true"], None);
    assert_eq!(code_of(&e), "error", "{e}");
    for words in ["config.yaml written, but the skill footprint did not sync", "the server's words", "speclink update"] {
        assert!(e.message.contains(words), "{words}: {e}");
    }
}

/// What a Server cannot do is refused before the request that would do it.
#[test]
fn what_the_server_does_not_have_is_refused() {
    let p = Project::git_checkout("server-lacks");
    let old = Server::new(&[TWO_CHANGES, ("GET /plan?strictOverlap=true", 200, r#"{"waves":[],"changes":[],"next":null,"skipped":[]}"#)]);
    for (argv, text) in [
        (&["archive", "a", "--skip-specs"][..], "this server does not support archive --skip-specs"),
        (&["review", "carry", "a", "--base", "HEAD", "--stamped", "HEAD"], "does not support carrying quality stamps"),
        (&["plan", "--strict-overlap"], "this server does not support plan --strict-overlap"),
    ] {
        let (_, e) = p.run_on(&old, argv, None);
        assert_eq!((code_of(&e), e.message.contains(text)), ("refused", true), "{argv:?}: {e}");
    }
    assert_eq!(*old.seen.lock().unwrap(), ["GET /plan?strictOverlap=true"]);

    // A server from before the endpoint has no path for it.
    let pathless = Server::new(&[("POST /changes/a/claim/release", 404, ""), ("DELETE /changes/a/claim", 404, "")]);
    let (_, e) = p.run_on(&pathless, &["claim", "a", "--release"], None);
    assert_eq!((code_of(&e), e.message.contains("does not support claim --release")), ("refused", true), "{e}");
}

/// The flags a Server's specs do not take, which a caller can ask about before
/// it connects.
#[test]
fn a_flag_that_works_on_a_local_project_only_is_refused_without_a_request() {
    let p = Project::new("local-flags");
    let bulk = "bulk archive is not supported in remote mode — archive changes one at a time";
    let schema = "--schema is not supported in remote mode — the server's workflow config decides the schema";
    for (argv, text) in [
        (&["archive", "--all"][..], bulk),
        (&["archive", "a", "b"], bulk),
        (&["status", "--schema", "x"], schema),
        (&["instructions", "proposal", "--schema", "x"], schema),
    ] {
        let verb = speclink_verbs::parse(argv).unwrap();
        assert_eq!(never_runs(&verb, true), Some(text), "{argv:?}");
        let server = Server::new(&[]);
        let (_, e) = p.run_on(&server, argv, None);
        assert_eq!((code_of(&e), e.message.as_str()), ("refused", text), "{argv:?}");
        assert!(server.seen.lock().unwrap().is_empty(), "{argv:?}");
    }
    for argv in [&["archive", "a"][..], &["archive"], &["status"], &["instructions", "proposal"], &["list"]] {
        assert_eq!(never_runs(&speclink_verbs::parse(argv).unwrap(), true), None, "{argv:?}");
    }
}
