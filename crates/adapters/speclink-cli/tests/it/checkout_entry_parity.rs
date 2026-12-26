//! The CLI and the Node SDK's `createEngine` run the same verbs (spec
//! command-runtime「有 checkout 時執行動詞的程式只有一份」): one list of verbs
//! on two copies of one project, the CLI binary on the first and the shared
//! entry on the second with the inputs `createEngine` gives it — a workspace
//! from a folder path, no color, no terminal, the environment as a function.
//! The structured values, the texts and the files have to be the same.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use speclink_checkout::{run, Checkout, Io, Specs};
use speclink_core::workspace::Workspace;
use speclink_verbs::render::Rendered;

const DELTA: &str = "## Purpose\n\nThe API keeps its capacity by turning away clients that use more than their share.\n\n\
## ADDED Requirements\n\n### Requirement: Quota\nThe API SHALL reject clients over quota.\n\n\
#### Scenario: over quota\n- **WHEN** a client is over its quota\n- **THEN** the request is rejected\n";

/// The task has its stable ID already: the engine gives one that is random.
const TASKS: &str = "- [ ] 1. Limit the clients <!-- speclink-task:tsk_01MAQF6YS92EXKDC5S565BS7PH -->\n";

/// A git checkout with change `demo` and change `other`, which has a worktree
/// where one more task is done.
struct Project {
    base: PathBuf,
    /// The end of the folder's name: the one part the two projects' paths
    /// differ in, whatever form a path is printed in.
    mark: String,
}

impl Project {
    fn new(side: &str) -> Project {
        let mark = format!("{}-{side}", std::process::id());
        let base = std::env::temp_dir().join(format!("speclink-entry-parity-{mark}"));
        let _ = std::fs::remove_dir_all(&base);
        let p = Project { base, mark };
        p.write("src/lib.rs", "fn a() {}\n");
        p.write(".gitignore", ".speclink/\n");
        p.write("speclink/config.yaml", "schema: spec-driven\nworktree: true\n");
        for change in ["demo", "other"] {
            let dir = format!("speclink/changes/{change}");
            p.write(&format!("{dir}/.meta.yaml"), "schema: spec-driven\ncreated: 2026-07-01\n");
            p.write(&format!("{dir}/proposal.md"), "## Why\n\nClients can use up the API.\n");
            p.write(&format!("{dir}/tasks.md"), TASKS);
        }
        p.write("speclink/changes/demo/specs/quota/spec.md", DELTA);
        p.git(&["init", "-q", "-b", "main"]);
        p.git(&["config", "core.autocrlf", "false"]);
        p.git(&["config", "user.name", "Sandbox Tester"]);
        p.git(&["config", "user.email", "sandbox@example.com"]);
        p.git(&["add", "-A"]);
        p.git(&["commit", "-q", "-m", "init"]);
        let copy = p.base.join("repo.worktrees").join("other");
        p.git(&["worktree", "add", "-q", "-b", "speclink/other", copy.to_str().unwrap()]);
        let tasks = copy.join("speclink").join("changes").join("other").join("tasks.md");
        std::fs::write(tasks, TASKS.replace("[ ]", "[x]")).unwrap();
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

    /// The same author and date in both projects, so the commits are the same.
    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .env("GIT_AUTHOR_DATE", "2026-07-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-07-01T00:00:00Z")
            .current_dir(self.root())
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// `text` with this project's folder name and every point in time masked.
    fn masked(&self, text: &str) -> String {
        mask_times(&text.replace(&self.mark, "<side>"))
    }

    /// Every file of the project and its worktree, git's own left out.
    fn files(&self) -> BTreeMap<PathBuf, String> {
        let mut found = BTreeMap::new();
        let mut folders = vec![self.base.clone()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().is_some_and(|name| name == ".git") {
                    continue;
                }
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
                    found.insert(path.strip_prefix(&self.base).unwrap().to_path_buf(), self.masked(&text));
                }
            }
        }
        found
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

/// `2026-07-01T00:00:00…` → `<time>`, up to the end of the time's own signs.
fn mask_times(text: &str) -> String {
    const SHAPE: &[u8] = b"0000-00-00T00:00:00";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let head = rest.as_bytes().get(..SHAPE.len()).unwrap_or_default();
        let is_time = head.len() == SHAPE.len()
            && head.iter().zip(SHAPE).all(|(c, s)| if *s == b'0' { c.is_ascii_digit() } else { c == s });
        if is_time {
            out.push_str("<time>");
            rest = rest[SHAPE.len()..].trim_start_matches(|c: char| c.is_ascii_digit() || ".:+-Z".contains(c));
        } else {
            out.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    out
}

/// What a verb gave: its stdout, its stderr and its structured value.
#[derive(Debug, PartialEq)]
struct Given {
    stdout: String,
    stderr: String,
    value: Option<Value>,
}

fn cli(p: &Project, argv: &[&str], stdin: Option<&str>) -> (String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
    cmd.args(argv).arg("--no-color").current_dir(p.root());
    for (key, _) in std::env::vars().filter(|(key, _)| key.starts_with("SPECLINK_") || key.starts_with("CLICOLOR")) {
        cmd.env_remove(key);
    }
    // The one setting that stays: the verbs of these made-up changes do not
    // label the terminal the tests run in.
    cmd.env("SPECLINK_TERMINAL_REPORT", "false");
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.unwrap_or_default().as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let text = |bytes: &[u8]| p.masked(&String::from_utf8_lossy(bytes));
    assert!(out.status.success(), "speclink {argv:?}: {}", text(&out.stderr));
    (text(&out.stdout), text(&out.stderr))
}

fn entry(p: &Project, argv: &[&str], stdin: Option<&str>) -> Given {
    let pieces: RefCell<Vec<Rendered>> = RefCell::default();
    let checkout = Checkout {
        ws: Workspace { root: p.root(), spec_dir_name: "speclink".into() },
        actor: None,
        env: &|_| None,
        user_config_dir: speclink_host::context::global_config_dir(),
        relative_to: p.root(),
    };
    let io = Io {
        stdin: &|policy| policy.reads(stdin.is_some()).then(|| stdin.map(str::to_string)).flatten(),
        color: false,
        out: &|piece| pieces.borrow_mut().push(piece),
    };
    let verb = speclink_verbs::parse(argv).unwrap_or_else(|e| panic!("{argv:?}: {}", e.message));
    run(&checkout, &Specs::Local, &verb, &io).unwrap_or_else(|e| panic!("{argv:?}: {}", e.message));
    let mut given = Given { stdout: String::new(), stderr: String::new(), value: None };
    for piece in pieces.into_inner() {
        given.stdout.push_str(&p.masked(&piece.stdout));
        given.stderr.push_str(&p.masked(&piece.stderr));
        given.value = piece.json.map(|v| masked_json(p, &v)).or(given.value);
    }
    given
}

fn masked_json(p: &Project, value: &Value) -> Value {
    serde_json::from_str(&p.masked(&value.to_string())).unwrap()
}

/// How a verb is compared: the CLI gives one form for each run, and a verb
/// that writes can run once.
enum Form {
    /// It reads: both forms, one run each.
    Reads,
    /// It has a `--json` form.
    Json,
    /// It has text only.
    Text,
}

#[test]
fn the_cli_and_the_shared_entry_give_the_same_for_a_whole_change() {
    let (a, b) = (Project::new("cli"), Project::new("lib"));
    let same = |argv: &[&str], stdin: Option<&str>, form: Form| -> Given {
        let given = entry(&b, argv, stdin);
        if !matches!(form, Form::Json) {
            assert_eq!((given.stdout.clone(), given.stderr.clone()), cli(&a, argv, stdin), "{argv:?}");
        }
        if !matches!(form, Form::Text) {
            let (stdout, _) = cli(&a, &[argv, &["--json"]].concat(), stdin);
            let value: Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(given.value.as_ref(), Some(&value), "{argv:?} --json");
        }
        let (files_a, files_b) = (a.files(), b.files());
        assert_eq!(files_b.keys().collect::<Vec<_>>(), files_a.keys().collect::<Vec<_>>(), "files after {argv:?}");
        for (path, text) in &files_a {
            assert_eq!(&files_b[path], text, "{} after {argv:?}", path.display());
        }
        given
    };

    let listed = same(&["list", "--sort", "name"], None, Form::Reads).value.unwrap();
    let other = listed["changes"].as_array().unwrap().iter().find(|c| c["name"] == "other").unwrap();
    assert_eq!(other["completedTasks"], 1, "read from the worktree: {other}");
    assert_eq!(other["worktree"]["branch"], "speclink/other");
    assert!(Path::new(other["worktree"]["path"].as_str().unwrap()).ends_with("other"));

    same(&["show", "demo"], None, Form::Reads);
    same(&["drift", "demo"], None, Form::Reads);
    same(&["review", "prepare", "demo"], None, Form::Text);
    for p in [&a, &b] {
        p.write("src/lib.rs", "fn a() {}\nfn limit() {}\n");
    }
    same(&["task", "done", "1", "--change", "demo"], None, Form::Json);
    let scope = same(&["review", "scope", "demo"], None, Form::Reads).value.unwrap();
    assert_eq!((&scope["state"], &scope["paths"][0]), (&Value::from("resolved"), &Value::from("src/lib.rs")));
    let round = format!(
        "**Phase**: discovery\n**Patch**: {}\n**Scope**: src/lib.rs\n\n- [SUGGESTION] src/lib.rs — a name\n",
        scope["patchHash"].as_str().unwrap()
    );
    same(&["review", "add-round", "demo", "--stdin"], Some(&round), Form::Text);
    // The code only: the change's files have points in time in them, and the
    // stamp records the commit, which has to be the same in both projects.
    for p in [&a, &b] {
        p.git(&["add", "src"]);
        p.git(&["commit", "-q", "-m", "work"]);
    }
    same(&["review", "stamp", "demo"], None, Form::Text);
    same(&["archive", "demo"], None, Form::Text);
}

/// A verb that fails gives the same text in both, on stderr alone, and writes
/// nothing, in the project or next to it.
#[test]
fn a_name_that_is_no_change_fails_alike_and_writes_nothing() {
    let (a, b) = (Project::new("cli-fails"), Project::new("lib-fails"));
    for p in [&a, &b] {
        p.write("../outside/tasks.md", TASKS);
        p.write("speclink/changes/archive/2026-01-01-old/tasks.md", TASKS);
    }
    let (before_a, before_b) = (a.files(), b.files());
    for (argv, code, message) in [
        (&["review", "scope", "ghost"][..], "not_found", "change not found: ghost"),
        (&["review", "prepare", "../../../outside"], "error", "invalid change name: ../../../outside"),
        (&["review", "prepare", ""], "not_found", "change not found: "),
        (&["review", "prepare", "."], "not_found", "change not found: ."),
        (&["review", "prepare", "archive"], "not_found", "change not found: archive"),
        (&["task", "done", "1", "--change", "../../../outside"], "error", "invalid change name: ../../../outside"),
        (
            &["task", "done", "1", "--change", "archive/2026-01-01-old"],
            "error",
            "invalid change name: archive/2026-01-01-old",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_speclink")).args(argv).current_dir(a.root()).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{argv:?}");
        assert_eq!(String::from_utf8_lossy(&out.stderr), format!("Error: {message}\n"), "{argv:?}");
        assert!(out.stdout.is_empty(), "{argv:?}");

        let checkout = Checkout {
            ws: Workspace { root: b.root(), spec_dir_name: "speclink".into() },
            actor: None,
            env: &|_| None,
            user_config_dir: b.base.join("home"),
            relative_to: b.root(),
        };
        let io = Io { stdin: &|_| None, color: false, out: &|piece| panic!("no output, got {piece:?}") };
        let verb = speclink_verbs::parse(argv).unwrap_or_else(|e| panic!("{}", e.message));
        let e = run(&checkout, &Specs::Local, &verb, &io).expect_err(message);
        assert_eq!((e.code.as_str(), e.message.as_str()), (code, message), "{argv:?}");
        assert_eq!((a.files(), b.files()), (before_a.clone(), before_b.clone()), "{argv:?}");
    }
}
