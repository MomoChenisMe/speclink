//! `speclink review carry`：合併（rebase）後沿用品質章
//! （spec change-diff-scope「review carry 的指令契約」）。以真實的 git repo 走完
//! 蓋章 → 主分支前進 → rebase → 封存，確認封存守門在沿用前後的判定。

use std::io::Write;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use crate::remote_read_verbs::{json_of, stderr_of, stdout_of};

const ROUND: &str = "**Scope**: src/lib.rs, app.txt\n";
const BOTH: [&str; 2] = ["review", "verify"];

/// `app.txt` 的 40 行內容，`edits` 指定哪幾行換成什麼。
fn app(edits: &[(usize, &str)]) -> String {
    (1..=40)
        .map(|n| match edits.iter().find(|(line, _)| *line == n) {
            Some((_, text)) => format!("{text}\n"),
            None => format!("line {n}\n"),
        })
        .collect()
}

struct Repo {
    dir: PathBuf,
}

impl Repo {
    /// `main` 有 `app.txt`、`src/lib.rs`、`other.txt` 與任務全勾的變更 `demo`；
    /// 工作在分支 `work`。
    fn new(tag: &str) -> Repo {
        let dir = std::env::temp_dir().join(format!("speclink-cli-stamp-carry-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let repo = Repo { dir };
        repo.write(".speclink.yaml", "tools:\n  - claude\n");
        repo.write(".gitignore", ".speclink/\n");
        repo.write("speclink/changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n");
        repo.write("speclink/changes/demo/proposal.md", "## Why\n\nDemo.\n");
        repo.write("speclink/changes/demo/tasks.md", "- [x] 1.1 a\n");
        repo.write("app.txt", &app(&[]));
        repo.write("src/lib.rs", "fn demo() {}\n");
        repo.write("other.txt", "other\n");
        repo.git(&["init", "-q", "-b", "main"]);
        repo.commit("init");
        repo.git(&["checkout", "-q", "-b", "work"]);
        repo
    }

    /// 變更在 `work` 改 `app.txt` 第 5 行，`stations` 各蓋一枚章並提交；主分支接著
    /// 由 `on_main` 前進一個 commit，`work` 零衝突地 rebase 過去。回傳（主分支的
    /// commit、蓋章內容所在的 commit）。
    fn stamped_then_rebased(&self, stations: &[&str], on_main: impl FnOnce(&Repo)) -> (String, String) {
        self.write("app.txt", &app(&[(5, "ours")]));
        for station in stations {
            self.ok(&self.run_stdin(&[station, "add-round", "demo", "--stdin"], ROUND));
            self.ok(&self.run(&[station, "stamp", "demo"]));
        }
        let stamped = self.commit("work");
        self.git(&["checkout", "-q", "main"]);
        on_main(self);
        let base = self.commit("main moves on");
        self.git(&["checkout", "-q", "work"]);
        self.git(&["rebase", "-q", "main"]);
        (base, stamped)
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(["-c", "user.name=R", "-c", "user.email=r@example.com", "-c", "core.autocrlf=false"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {}", stderr_of(&out));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// 提交全部檔案，回傳 commit。
    fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
        cmd.args(args).current_dir(&self.dir).env_remove("SPECLINK_STORE_URL").env_remove("SPECLINK_TOKEN");
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().expect("run speclink binary")
    }

    fn run_stdin(&self, args: &[&str], input: &str) -> Output {
        let mut child = self
            .cmd(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn speclink binary");
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        child.wait_with_output().expect("wait speclink binary")
    }

    fn carry(&self, base: &str, stamped: &str, extra: &[&str]) -> Output {
        self.run(&[&["review", "carry", "demo", "--base", base, "--stamped", stamped], extra].concat())
    }

    fn ok(&self, out: &Output) {
        assert!(out.status.success(), "stdout: {}\nstderr: {}", stdout_of(out), stderr_of(out));
    }

    fn meta(&self) -> String {
        std::fs::read_to_string(self.dir.join("speclink/changes/demo/.meta.yaml")).unwrap()
    }

    fn has_ticket(&self, station: &str) -> bool {
        self.dir.join(format!("speclink/changes/demo/{station}.md")).is_file()
    }

    /// 非零結束、stdout 空、stderr 含 `named`，而且變更資料位元級不變。
    fn refuses(&self, args: &[&str], named: &[&str]) {
        let before = self.meta();
        let out = self.run(args);
        assert!(!out.status.success(), "{args:?} must be refused: {}", stdout_of(&out));
        assert_eq!(stdout_of(&out), "", "{args:?}");
        for piece in named {
            assert!(stderr_of(&out).contains(piece), "{args:?} must name {piece:?}: {}", stderr_of(&out));
        }
        assert_eq!(self.meta(), before, "{args:?} writes nothing");
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// 主分支改同一個檔的第 35 行。
fn line_35(repo: &Repo) {
    repo.write("app.txt", &app(&[(35, "theirs")]));
}

#[test]
fn a_change_that_main_edited_elsewhere_archives_after_the_carry() {
    // Scenario「沿用成功」：第 5 行與第 35 行的重現情境。
    let repo = Repo::new("line-5-35");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
    let refused = repo.run(&["archive", "demo"]);
    assert!(!refused.status.success(), "the rebase makes the stamps stale");
    assert!(stderr_of(&refused).contains("'app.txt' changed after the stamp"), "{}", stderr_of(&refused));

    let out = repo.carry(&base, &stamped, &["--json"]);
    repo.ok(&out);
    assert_eq!(stderr_of(&out), "");
    let files = serde_json::json!([
        { "path": "app.txt", "status": "sameEdit" },
        { "path": "src/lib.rs", "status": "unchanged" },
    ]);
    assert_eq!(
        json_of(&out),
        serde_json::json!({
            "change": "demo",
            "state": "carried",
            "stations": [{ "station": "review", "files": files }, { "station": "verify", "files": files }],
        })
    );
    let meta = repo.meta();
    let head = repo.git(&["rev-parse", "HEAD"]);
    for prefix in ["reviewed", "verified"] {
        assert!(meta.contains(&format!("{prefix}_carried_at: ")), "{meta}");
        assert!(meta.lines().any(|l| l.starts_with(&format!("{prefix}_commit:")) && l.contains(&head)), "{meta}");
    }
    repo.ok(&repo.run(&["archive", "demo"]));
}

#[test]
fn human_output_is_one_line_in_every_locale() {
    let repo = Repo::new("human");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
    // 需要複查的訊息不寫入，三種語系各跑一次比對。
    repo.write("app.txt", &app(&[(5, "rewritten"), (35, "theirs")]));
    repo.commit("rewrite");
    let messages: Vec<String> = ["tw", "ja", "en"]
        .iter()
        .map(|locale| {
            let args = ["review", "carry", "demo", "--base", &base, "--stamped", &stamped, "--no-color"];
            stderr_of(&repo.cmd(&args).env("SPECLINK_LOCALE", locale).output().unwrap())
        })
        .collect();
    assert!(messages[0].contains("app.txt") && !messages[0].contains('\u{1b}'), "{}", messages[0]);
    assert!(messages.iter().all(|m| *m == messages[0]), "{messages:?}");

    repo.write("app.txt", &app(&[(5, "ours"), (35, "theirs")]));
    repo.commit("back");
    let out = repo.carry(&base, &stamped, &["--no-color"]);
    repo.ok(&out);
    assert_eq!(stdout_of(&out), "✓ Carried the review and verify stamps of change 'demo' over — 1 file updated\n");
    assert_eq!(stderr_of(&out), "");
}

#[test]
fn a_rebase_that_touches_no_stamped_file_writes_nothing() {
    let repo = Repo::new("unchanged");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, |r| r.write("other.txt", "moved on\n"));
    let before = repo.meta();
    let out = repo.carry(&base, &stamped, &["--json"]);
    repo.ok(&out);
    assert_eq!(json_of(&out)["state"], "unchanged");
    let out = repo.carry(&base, &stamped, &[]);
    repo.ok(&out);
    assert_eq!(stdout_of(&out).lines().count(), 1, "{}", stdout_of(&out));
    assert_eq!(repo.meta(), before);
    repo.ok(&repo.run(&["archive", "demo"]));
}

#[test]
fn changed_content_needs_a_recheck_and_the_rounds_let_it_through() {
    // Scenario「需要複查時零寫入」，再補上兩站的複查輪。
    let repo = Repo::new("recheck");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
    repo.write("app.txt", &app(&[(5, "ours, reworded in the merge"), (35, "theirs")]));
    repo.commit("resolve");
    let carry = ["review", "carry", "demo", "--base", &base, "--stamped", &stamped];
    repo.refuses(&carry, &["review: app.txt", "verify: app.txt"]);
    assert_eq!(repo.run(&carry).status.code(), Some(1));
    let before = repo.meta();
    let out = repo.carry(&base, &stamped, &["--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json_of(&out)["state"], "needsRecheck");
    assert_eq!(json_of(&out)["stations"][0]["files"][0]["status"], "changed");
    assert_eq!(repo.meta(), before);

    // 只有一站複查過：仍然擋下，只點名另一站，工單保留。
    repo.ok(&repo.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: app.txt\n"));
    repo.refuses(&carry, &["verify: app.txt"]);
    assert!(!stderr_of(&repo.run(&carry)).contains("review: app.txt"));
    assert!(repo.has_ticket("review"));
    let snapshots = [".speclink/review-scopes/demo/snapshots", ".speclink/review-scopes/demo/verify-snapshots"];
    for dir in snapshots {
        repo.write(&format!("{dir}/x.json"), "{}");
    }

    repo.ok(&repo.run_stdin(&["verify", "add-round", "demo", "--stdin"], "**Scope**: app.txt\n"));
    let out = repo.carry(&base, &stamped, &["--json"]);
    repo.ok(&out);
    assert_eq!(json_of(&out)["stations"][1]["files"][0]["status"], "rechecked");
    assert!(!repo.has_ticket("review") && !repo.has_ticket("verify"), "the recheck tickets are consumed");
    for dir in snapshots {
        assert!(!repo.dir.join(dir).exists(), "{dir} ends with its ticket");
    }
    assert!(repo.meta().contains("reviewed_rounds: 2") && repo.meta().contains("verified_rounds: 2"), "{}", repo.meta());
    repo.ok(&repo.run(&["archive", "demo"]));
}

#[test]
fn a_file_the_stamps_do_not_cover_stops_the_carry() {
    // Scenario「列出章沒涵蓋的檔」。
    let repo = Repo::new("uncovered");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, |r| r.write("other.txt", "moved on\n"));
    repo.write("src/y.rs", "fn adapted() {}\n");
    repo.commit("adapt to main");
    let before = repo.meta();
    let out = repo.carry(&base, &stamped, &["--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr_of(&out));
    let payload = json_of(&out);
    assert_eq!(payload["state"], "needsRecheck");
    for station in 0..2 {
        assert_eq!(
            payload["stations"][station]["files"],
            serde_json::json!([
                { "path": "app.txt", "status": "unchanged" },
                { "path": "src/lib.rs", "status": "unchanged" },
                { "path": "src/y.rs", "status": "changed" },
            ])
        );
    }
    assert_eq!(repo.meta(), before);
    assert!(stderr_of(&out).contains("review: src/y.rs"), "{}", stderr_of(&out));
}

#[test]
fn a_file_the_main_branch_moved_enters_the_stamp_once_rechecked() {
    // Scenario「主分支把檔搬走」：複查兩個路徑之後，章涵蓋新路徑。
    let repo = Repo::new("moved");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, |r| {
        r.git(&["mv", "app.txt", "moved.txt"]);
    });
    let args = ["review", "carry", "demo", "--base", &base, "--stamped", &stamped];
    repo.refuses(&args, &["review: app.txt, moved.txt", "verify: app.txt, moved.txt"]);
    for station in BOTH {
        repo.ok(&repo.run_stdin(&[station, "add-round", "demo", "--stdin"], "**Scope**: app.txt, moved.txt\n"));
    }
    repo.ok(&repo.carry(&base, &stamped, &[]));
    let meta = repo.meta();
    assert!(meta.contains("reviewed_missing:\n  - app.txt\n"), "{meta}");
    assert_eq!(meta.matches("- path: moved.txt").count(), 2, "both stamps cover it: {meta}");
    repo.ok(&repo.run(&["archive", "demo"]));
}

#[test]
fn only_the_stamped_station_is_reported() {
    let repo = Repo::new("one-station");
    let (base, stamped) = repo.stamped_then_rebased(&["verify"], line_35);
    let out = repo.carry(&base, &stamped, &["--json"]);
    repo.ok(&out);
    let stations = json_of(&out)["stations"].as_array().unwrap().clone();
    assert_eq!(stations.len(), 1);
    assert_eq!(stations[0]["station"], "verify");
    assert!(!repo.meta().contains("reviewed_"), "{}", repo.meta());
}

#[test]
fn every_precondition_refuses_with_its_reason() {
    let repo = Repo::new("refusals");
    let (base, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
    let carry = |change: &'static str, base: &str, stamped: &str| -> Vec<String> {
        ["review", "carry", change, "--base", base, "--stamped", stamped].map(str::to_string).to_vec()
    };
    let refuses = |args: Vec<String>, named: &[&str]| {
        repo.refuses(&args.iter().map(String::as_str).collect::<Vec<_>>(), named)
    };

    // 1. 變更不存在；兩站都沒有章。
    refuses(carry("ghost", &base, &stamped), &["change not found: ghost"]);
    let stamps = repo.meta();
    repo.write("speclink/changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n");
    refuses(carry("demo", &base, &stamped), &["no quality stamp to carry"]);
    repo.write("speclink/changes/demo/.meta.yaml", &stamps);

    // 2. rev 解析不到、像旗標、不是 HEAD 的祖先。
    refuses(carry("demo", "no-such-ref", &stamped), &["--base", "no-such-ref"]);
    refuses(carry("demo", &base, "no-such-ref"), &["--stamped", "no-such-ref"]);
    refuses(carry("demo", "--output=pwned", &stamped), &["--output"]);
    repo.refuses(&["review", "carry", "demo", "--base=--output=pwned", "--stamped", &stamped], &["--base"]);
    assert!(!repo.dir.join("pwned").exists());
    refuses(carry("demo", &stamped, &stamped), &["--base", "HEAD"]);

    // 3. 蓋章內容不在 --stamped 上：點名第一個不符的檔。
    refuses(carry("demo", &base, &base), &["'app.txt'", "stamped"]);

    // 4. 章內的檔有未提交的修改。
    repo.write("app.txt", &app(&[(5, "ours"), (20, "not committed"), (35, "theirs")]));
    refuses(carry("demo", &base, &stamped), &["'app.txt'", "commit"]);
    repo.git(&["checkout", "-q", "--", "app.txt"]);

    // 5. 寫碼任務未全勾；任務總數和章不同。
    repo.write("speclink/changes/demo/tasks.md", "- [ ] 1.1 a\n");
    refuses(carry("demo", &base, &stamped), &["0/1 code tasks"]);
    repo.write("speclink/changes/demo/tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n");
    refuses(carry("demo", &base, &stamped), &["1 task(s)"]);
    repo.write("speclink/changes/demo/tasks.md", "- [x] 1.1 a\n");

    // 6. 複查工單的末輪還有必修；標為保留也算。
    let finding = "**Scope**: app.txt\n\n- [WARNING] app.txt — fragile (accepted)\n";
    repo.ok(&repo.run_stdin(&["verify", "add-round", "demo", "--stdin"], finding));
    refuses(carry("demo", &base, &stamped), &["verify", "must-fix"]);
    assert!(repo.has_ticket("verify"), "the ticket stays");
    repo.ok(&repo.run(&["verify", "discard", "demo"]));

    // 前面每一項都還原了，指令這時才通過。
    repo.ok(&repo.carry(&base, &stamped, &[]));
}

#[test]
fn a_remote_checkout_is_refused_without_a_request() {
    // Scenario「遠端 checkout 拒絕」：listener 開著，指令不得連線。
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let repo = Repo::new("remote");
    let port = listener.local_addr().unwrap().port();
    repo.write(
        ".speclink.yaml",
        &format!("remote:\n  url: http://127.0.0.1:{port}/api/speclink/v1/projects/demo\n  repo: backend\n"),
    );
    repo.refuses(
        &["review", "carry", "demo", "--base", "main", "--stamped", "work"],
        &["remote", "does not compare file content"],
    );
    assert!(listener.accept().is_err(), "no connection was made");
}
