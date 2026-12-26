//! What a verb gives when it fails: the code (one table row each), the text,
//! the output given before the failure, and the files, which stay as they were.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use speclink_checkout::{run, Checkout, Io, Specs};
use speclink_core::command::{CommandError, ErrorCode};
use speclink_core::workspace::Workspace;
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
        let result = run(&checkout, &Specs::Local, &verb, &io);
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
