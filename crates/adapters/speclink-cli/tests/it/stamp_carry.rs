//! `speclink review carry`：合併（rebase）後沿用品質章
//! （spec change-diff-scope「review carry 的指令契約」）。以真實的 git repo 走完
//! 蓋章 → 主分支前進 → rebase → 封存，確認封存守門在沿用前後的判定。

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use crate::door::{door, Door};
use crate::remote_read_verbs::{json_of, stderr_of, stdout_of};

const ROUND: &str = "**Scope**: src/lib.rs, app.txt\n";
const BOTH: [&str; 2] = ["review", "verify"];

/// 變更 `demo` 的三份文件（檔名、內容）：任務全勾。
const DEMO: [(&str, &str); 3] = [
    (".meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n"),
    ("proposal.md", "## Why\n\nDemo.\n"),
    ("tasks.md", "- [x] 1.1 a\n"),
];
const AT_MS: u64 = 1_794_477_600_000;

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
    /// 連到遠端的 checkout 才有：變更的文件在這個 Server，不在 `dir`。
    server: Option<Door>,
}

impl Repo {
    /// `main` 有 `app.txt`、`src/lib.rs`、`other.txt` 與任務全勾的變更 `demo`；
    /// 工作在分支 `work`。
    fn new(tag: &str) -> Repo {
        Repo::with(tag, None)
    }

    /// 同一個 repo，變更 `demo` 在 Server 上。
    fn remote(tag: &str) -> Repo {
        let docs = DEMO.map(|(doc, content)| (format!("changes/demo/{doc}"), content));
        let docs = docs.each_ref().map(|(key, content)| (key.as_str(), *content));
        Repo::with(&format!("{tag}-remote"), Some(door(&docs, AT_MS)))
    }

    fn with(tag: &str, server: Option<Door>) -> Repo {
        let dir = std::env::temp_dir().join(format!("speclink-cli-stamp-carry-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let repo = Repo { dir, server };
        repo.write(".gitignore", ".speclink/\n");
        match &repo.server {
            Some(server) => {
                repo.write(".speclink.yaml", &format!("remote:\n  url: {}\n  repo: backend\n", server.base));
            }
            None => {
                repo.write(".speclink.yaml", "tools:\n  - claude\n");
                DEMO.iter().for_each(|(doc, content)| repo.put(doc, content));
            }
        }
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

    /// 改寫變更 `demo` 的一份文件。
    fn put(&self, doc: &str, content: &str) {
        match &self.server {
            Some(server) => server.put(&format!("changes/demo/{doc}"), content, AT_MS),
            None => self.write(&format!("speclink/changes/demo/{doc}"), content),
        }
    }

    /// 變更 `demo` 的一份文件；沒有就是 `None`。
    fn doc(&self, doc: &str) -> Option<String> {
        match &self.server {
            Some(server) => server.get(&format!("changes/demo/{doc}")),
            None => std::fs::read_to_string(self.dir.join("speclink/changes/demo").join(doc)).ok(),
        }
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
        if self.server.is_some() {
            cmd.env("SPECLINK_TOKEN", "tok");
        }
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
        self.doc(".meta.yaml").unwrap()
    }

    fn has_ticket(&self, station: &str) -> bool {
        self.doc(&format!("{station}.md")).is_some()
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

/// 連到遠端的 checkout（change remote-stale-stamp-guard）：章與工單在真的 Server
/// （`door.rs`），程式碼與 commit 在 checkout。旁邊有一個 git 歷史相同的本機專案，
/// 遠端的輸出以它為準。
mod remote {
    use super::*;
    use crate::fake_server::Fake;
    use crate::remote_fixtures::gone_after;
    use crate::remote_read_verbs::{assert_same_run, BINDING};

    const CARRY: [&str; 7] = ["review", "carry", "demo", "--base", "main", "--stamped", "stamped"];
    const JSON: [&str; 8] = ["review", "carry", "demo", "--base", "main", "--stamped", "stamped", "--json"];
    const READ: &str = "GET /changes/demo/stamps";
    const WRITE: &str = "POST /changes/demo/stamps/carry";

    struct Twins {
        local: Repo,
        remote: Repo,
    }

    impl Twins {
        /// 兩邊各走一次 [`Repo::stamped_then_rebased`]；蓋章的 commit 用 tag `stamped` 記著。
        fn new(tag: &str, stations: &[&str], on_main: impl Fn(&Repo)) -> Twins {
            let twins = Twins { local: Repo::new(&format!("{tag}-local")), remote: Repo::remote(tag) };
            twins.both(|repo| {
                let (_, stamped) = repo.stamped_then_rebased(stations, &on_main);
                repo.git(&["tag", "stamped", &stamped]);
            });
            twins
        }

        fn both(&self, act: impl Fn(&Repo)) {
            [&self.local, &self.remote].into_iter().for_each(act);
        }

        /// 兩邊的 stdout、stderr 與 exit code 相同；回傳遠端的。訊息裡的 commit 兩邊本來就不同。
        fn same(&self, args: &[&str]) -> Output {
            let (local, remote) = (self.local.run(args), self.remote.run(args));
            assert_same_run(args, &local, &remote, without_commits);
            remote
        }

        /// [`Twins::same`]，而且是零寫入的失敗。
        fn same_refusal(&self, args: &[&str]) -> String {
            let (meta, sent) = (self.remote.meta(), self.remote.asked(WRITE));
            let out = self.same(args);
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{args:?}: {}", stderr_of(&out));
            assert_eq!(self.remote.asked(WRITE), sent, "{args:?} sends no write");
            assert_eq!(self.remote.meta(), meta, "{args:?}");
            stderr_of(&out)
        }
    }

    impl Repo {
        /// Server 收到幾次 `call`。
        fn asked(&self, call: &str) -> usize {
            self.server.as_ref().unwrap().verb_calls().iter().filter(|asked| *asked == call).count()
        }
    }

    /// 40 個十六進位字元的字換成 `<commit>`。
    fn without_commits(text: &str) -> String {
        let is_commit = |word: &str| word.len() == 40 && word.bytes().all(|b| b.is_ascii_hexdigit());
        let mut out = String::new();
        for word in text.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
            let bare = word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            match is_commit(bare) {
                true => out.push_str(&word.replace(bare, "<commit>")),
                false => out.push_str(word),
            }
        }
        out
    }

    #[test]
    fn the_carry_prints_the_local_output_and_the_stamps_on_the_server_stand() {
        // Scenario「遠端的沿用」。
        let t = Twins::new("carried", &BOTH, line_35);
        let refused = t.same(&["archive", "demo"]);
        assert!(stderr_of(&refused).contains("'app.txt' changed after the stamp"), "{}", stderr_of(&refused));

        let out = t.same(&JSON);
        t.remote.ok(&out);
        assert_eq!(stderr_of(&out), "");
        assert_eq!(json_of(&out)["state"], "carried");
        assert_eq!(json_of(&out)["stations"][1]["files"][0]["status"], "sameEdit");
        assert_eq!((t.remote.asked(READ), t.remote.asked(WRITE)), (1, 1));

        let (meta, head) = (t.remote.meta(), t.remote.git(&["rev-parse", "HEAD"]));
        let app = speclink_core::station::content_fingerprint(&app(&[(5, "ours"), (35, "theirs")]));
        assert_eq!(meta.matches(&app).count(), 2, "both stamps have the content that is there now: {meta}");
        for prefix in ["reviewed", "verified"] {
            assert!(meta.contains(&format!("{prefix}_carried_at: ")), "{meta}");
            assert!(meta.lines().any(|l| l.starts_with(&format!("{prefix}_commit:")) && l.contains(&head)), "{meta}");
        }
        t.remote.ok(&t.remote.run(&["archive", "demo"]));
    }

    #[test]
    fn the_human_line_is_the_local_one() {
        let t = Twins::new("human", &["verify"], line_35);
        let out = t.same(&[&CARRY[..], &["--no-color"]].concat());
        t.remote.ok(&out);
        assert_eq!(stdout_of(&out), "✓ Carried the verify stamp of change 'demo' over — 1 file updated\n");
    }

    #[test]
    fn a_file_to_recheck_sends_no_write_and_the_rounds_let_it_through() {
        // Scenario「遠端需要複查時不寫入」，再補上兩站的複查輪。
        let t = Twins::new("recheck", &BOTH, line_35);
        t.both(|repo| {
            repo.write("app.txt", &app(&[(5, "ours, reworded in the merge"), (35, "theirs")]));
            repo.commit("resolve");
        });
        let stderr = t.same_refusal(&CARRY);
        assert!(stderr.contains("review: app.txt") && stderr.contains("verify: app.txt"), "{stderr}");
        let out = t.same(&JSON);
        assert_eq!((out.status.code(), json_of(&out)["state"].as_str()), (Some(1), Some("needsRecheck")));
        assert_eq!(t.remote.asked(WRITE), 0);

        let snapshots = [".speclink/review-scopes/demo/snapshots", ".speclink/review-scopes/demo/verify-snapshots"];
        t.both(|repo| {
            for station in BOTH {
                repo.ok(&repo.run_stdin(&[station, "add-round", "demo", "--stdin"], "**Scope**: app.txt\n"));
            }
            snapshots.iter().for_each(|dir| repo.write(&format!("{dir}/x.json"), "{}"));
        });
        let out = t.same(&JSON);
        t.remote.ok(&out);
        assert_eq!(json_of(&out)["stations"][0]["files"][0]["status"], "rechecked");
        assert!(!t.remote.has_ticket("review") && !t.remote.has_ticket("verify"), "the recheck tickets are consumed");
        for dir in snapshots {
            assert!(!t.remote.dir.join(dir).exists(), "{dir} ends with its ticket");
        }
        assert!(t.remote.meta().contains("reviewed_rounds: 2"), "{}", t.remote.meta());
        t.remote.ok(&t.remote.run(&["archive", "demo"]));
    }

    #[test]
    fn unchanged_files_send_no_write() {
        let t = Twins::new("unchanged", &BOTH, |r| r.write("other.txt", "moved on\n"));
        let before = t.remote.meta();
        for args in [&JSON[..], &CARRY] {
            t.remote.ok(&t.same(args));
        }
        assert_eq!(t.remote.asked(WRITE), 0);
        assert_eq!(t.remote.meta(), before);
    }

    #[test]
    fn every_precondition_refuses_as_in_a_local_project() {
        let t = Twins::new("refusals", &BOTH, line_35);
        let carry = |change: &'static str, base: &'static str, stamped: &'static str| {
            ["review", "carry", change, "--base", base, "--stamped", stamped]
        };
        assert!(t.same_refusal(&carry("ghost", "main", "stamped")).contains("change not found: ghost"));
        assert!(t.same_refusal(&carry("demo", "no-such-ref", "stamped")).contains("no-such-ref"));
        assert!(t.same_refusal(&carry("demo", "main", "no-such-ref")).contains("no-such-ref"));
        assert!(t.same_refusal(&carry("demo", "stamped", "stamped")).contains("--base"));
        assert!(t.same_refusal(&carry("demo", "main", "main")).contains("'app.txt'"));

        t.both(|repo| repo.write("app.txt", "not committed\n"));
        assert!(t.same_refusal(&CARRY).contains("'app.txt'"));
        t.both(|repo| {
            repo.git(&["checkout", "-q", "--", "app.txt"]);
        });

        t.both(|repo| repo.put("tasks.md", "- [ ] 1.1 a\n"));
        assert!(t.same_refusal(&CARRY).contains("0/1 code tasks"));
        t.both(|repo| repo.put("tasks.md", "- [x] 1.1 a\n"));

        let finding = "**Scope**: app.txt\n\n- [WARNING] app.txt — fragile (accepted)\n";
        t.both(|repo| repo.ok(&repo.run_stdin(&["verify", "add-round", "demo", "--stdin"], finding)));
        assert!(t.same_refusal(&CARRY).contains("must-fix"));
        assert!(t.remote.has_ticket("verify"), "the ticket stays");

        t.both(|repo| {
            repo.ok(&repo.run(&["verify", "discard", "demo"]));
            repo.put(".meta.yaml", DEMO[0].1);
        });
        assert!(t.same_refusal(&CARRY).contains("no quality stamp to carry"));
    }

    #[test]
    fn a_stamp_or_ticket_written_in_between_is_kept_and_the_carry_has_to_run_again() {
        // Scenario「遠端的章在途中被重蓋」；工單在途中多一輪也一樣。
        let repo = Repo::remote("raced");
        let (_, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
        repo.git(&["tag", "stamped", &stamped]);
        let read = repo.meta();
        let ours = speclink_core::station::content_fingerprint(&app(&[(5, "ours")]));
        let theirs = speclink_core::station::content_fingerprint("somebody else's\n");
        let restamped = read.replacen(&ours, &theirs, 1);
        assert_ne!(restamped, read);
        repo.ok(&repo.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: app.txt\n"));
        let ticket = repo.doc("review.md").unwrap();
        repo.ok(&repo.run(&["review", "discard", "demo"]));
        let server = repo.server.as_ref().unwrap();
        for (key, content) in [("changes/demo/.meta.yaml", &restamped), ("changes/demo/review.md", &ticket)] {
            server.put_before(WRITE, key, content.clone());
            let out = repo.run(&CARRY);
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{key}: {}", stderr_of(&out));
            assert!(stderr_of(&out).contains("run `speclink review carry` again"), "{key}: {}", stderr_of(&out));
            assert_eq!(server.get(key).as_ref(), Some(content), "{key} is what the other one wrote");
            repo.put(".meta.yaml", &read);
        }
        assert_eq!(repo.asked(WRITE), 2);
    }

    #[test]
    fn another_field_written_in_between_is_kept_and_does_not_stop_the_carry() {
        // Scenario「遠端的途中寫入沒有碰到章」。
        let repo = Repo::remote("raced-field");
        let (_, stamped) = repo.stamped_then_rebased(&BOTH, line_35);
        repo.git(&["tag", "stamped", &stamped]);
        let read = repo.meta();
        repo.ok(&repo.run(&["change", "field", "set", "demo", "ticket=PROJ-1"]));
        let with_field = repo.meta();
        assert_ne!(with_field, read);
        repo.put(".meta.yaml", &read);
        repo.server.as_ref().unwrap().put_before(WRITE, "changes/demo/.meta.yaml", with_field);
        repo.ok(&repo.run(&CARRY));
        let meta = repo.meta();
        assert!(meta.contains("PROJ-1") && meta.contains("verified_carried_at: "), "{meta}");
    }

    /// 只有審查站有章的 repo，Server 會回的讀章回應。
    fn review_stamp() -> String {
        let scope: Vec<_> = [("app.txt", app(&[(5, "ours")])), ("src/lib.rs", "fn demo() {}\n".to_string())]
            .iter()
            .map(|(path, text)| serde_json::json!({ "path": path, "hash": speclink_core::station::content_fingerprint(text) }))
            .collect();
        serde_json::json!({ "change": "demo", "stations": [{ "station": "review", "scope": scope }] }).to_string()
    }

    fn connect(repo: &Repo, url: &str) {
        repo.write(".speclink.yaml", &format!("remote:\n  url: {url}\n  repo: backend\n"));
    }

    /// 重蓋過的 repo 改連到固定回答的 Server：握手、讀章，寫入回 `write`。
    fn against(repo: &Repo, binding: &str, write: (u16, &str)) -> Fake {
        let fake = Fake::new();
        let base = "/api/speclink/v1/projects/demo";
        fake.route(&format!("{base}/binding"), 200, binding)
            .route(&format!("{base}/changes/demo/stamps"), 200, &review_stamp())
            .route(&format!("{base}/changes/demo/stamps/carry"), write.0, write.1);
        connect(repo, &fake.project_url());
        fake
    }

    fn declaring() -> String {
        let declared = BINDING.replace(r#""capabilities":{"#, r#""capabilities":{"stampCarry":true,"#);
        assert_ne!(declared, BINDING);
        declared
    }

    #[test]
    fn a_write_that_loses_a_race_on_the_server_asks_for_another_run() {
        let repo = Repo::remote("conflict");
        let (base, stamped) = repo.stamped_then_rebased(&["review"], line_35);
        for (status, body, wanted) in [
            (
                409,
                r#"{"status":409,"reason":"revision_conflict","message":"changes/demo/.meta.yaml: expected 3, actual 4"}"#,
                "run `speclink review carry` again",
            ),
            (403, r#"{"status":403,"reason":"permission_denied","message":"read only"}"#, "read only"),
        ] {
            let fake = against(&repo, &declaring(), (status, body));
            let out = repo.carry(&base, &stamped, &[]);
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{status}: {}", stderr_of(&out));
            assert!(stderr_of(&out).contains(wanted), "{status}: {}", stderr_of(&out));
            assert_eq!(fake.paths().len(), 3, "{:?}", fake.paths());
        }
    }

    #[test]
    fn a_write_without_an_answer_says_how_to_find_out_whether_it_landed() {
        // Scenario「寫入沒有收到回答」：Server 在寫入時斷線，或回 5xx。
        let repo = Repo::remote("no-answer");
        let (base, stamped) = repo.stamped_then_rebased(&["review"], line_35);
        let stamped_server = repo.server.as_ref().unwrap().base.clone();
        let (url, served) = gone_after(vec![declaring(), review_stamp()]);
        connect(&repo, &url);
        let cut_off = repo.carry(&base, &stamped, &[]);
        assert_eq!(served.join().unwrap().len(), 2);
        let _fake = against(&repo, &declaring(), (503, r#"{"status":503,"reason":"unavailable","message":"busy"}"#));
        let failed = repo.carry(&base, &stamped, &[]);
        for (out, why) in [(cut_off, "server unreachable"), (failed, "server unavailable")] {
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{}", stderr_of(&out));
            for part in [why, "may be carried over already", "`--stamped HEAD`: if it succeeds, they are"] {
                assert!(stderr_of(&out).contains(part), "{part:?}: {}", stderr_of(&out));
            }
        }

        // What the message says holds: before the write the command fails with HEAD, after it nothing is left to do.
        connect(&repo, &stamped_server);
        let out = repo.carry(&base, "HEAD", &["--json"]);
        assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{}", stderr_of(&out));
        repo.ok(&repo.carry(&base, &stamped, &[]));
        let out = repo.carry(&base, "HEAD", &["--json"]);
        repo.ok(&out);
        assert_eq!(json_of(&out)["state"], "unchanged");
    }

    #[test]
    fn asking_with_head_carries_what_only_a_recheck_waits_for() {
        // 同一個情境的第三種結果：章內的檔都沒變，工單複查的是章沒涵蓋的檔。
        let repo = Repo::remote("no-answer-recheck");
        let (base, _) = repo.stamped_then_rebased(&["review"], |r| r.write("other.txt", "moved on\n"));
        repo.write("src/y.rs", "fn adapted() {}\n");
        repo.commit("adapt to main");
        repo.ok(&repo.run_stdin(&["review", "add-round", "demo", "--stdin"], "**Scope**: src/y.rs\n"));
        let out = repo.carry(&base, "HEAD", &["--json"]);
        repo.ok(&out);
        assert_eq!(json_of(&out)["state"], "carried");
        assert!(!repo.has_ticket("review") && repo.meta().contains("src/y.rs"), "{}", repo.meta());
    }

    #[test]
    fn a_server_that_cannot_be_reached_or_refuses_the_login_leaves_everything_as_it_was() {
        // spec「review carry 的指令契約」：無法連線、登入失效。
        let repo = Repo::remote("no-server");
        let (base, stamped) = repo.stamped_then_rebased(&["review"], line_35);
        let before = repo.meta();
        let refused = Fake::new();
        let unauthorized = r#"{"status":401,"reason":"permission_denied","message":"no valid token"}"#;
        refused.route("/api/speclink/v1/projects/demo/binding", 401, unauthorized);
        let (gone, served) = gone_after(vec![]);
        served.join().unwrap();
        for (url, why) in [(gone, "server unreachable"), (refused.project_url(), "authentication failed")] {
            connect(&repo, &url);
            let out = repo.carry(&base, &stamped, &["--json"]);
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{why}: {}", stderr_of(&out));
            assert!(stderr_of(&out).contains(why), "{why}: {}", stderr_of(&out));
            assert!(!stderr_of(&out).contains("may be carried over"), "nothing was sent: {}", stderr_of(&out));
        }
        assert_eq!(repo.meta(), before);
    }

    #[test]
    fn a_server_that_does_not_declare_the_carry_is_asked_for_nothing_more() {
        // Scenario「Server 不支援沿用」：rev 不存在也不影響，因為還沒讀 git。
        let repo = Repo::remote("undeclared");
        let fake = against(&repo, BINDING, (200, "{}"));
        for args in [&["--no-color"][..], &["--json"]] {
            let out = repo.carry("no-such-ref", "no-such-ref", args);
            assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{}", stderr_of(&out));
            for part in ["this server does not support", "after the merge", "run the stamped stations again"] {
                assert!(stderr_of(&out).contains(part), "{part:?}: {}", stderr_of(&out));
            }
        }
        assert!(fake.paths().iter().all(|path| path.ends_with("/binding")), "{:?}", fake.paths());
    }

    #[test]
    fn a_path_that_leaves_the_checkout_is_refused_before_anything_is_read() {
        let repo = Repo::remote("outside");
        let (base, stamped) = repo.stamped_then_rebased(&["review"], line_35);
        let fake = against(&repo, &declaring(), (200, "{}"));
        for path in ["../outside.txt", "/etc/hosts"] {
            let hash = "0".repeat(64);
            for station in [
                serde_json::json!({ "station": "review", "scope": [{ "path": path, "hash": hash }] }),
                serde_json::json!({
                    "station": "review",
                    "scope": [{ "path": "app.txt", "hash": hash }],
                    "ticket": { "rounds": 1, "paths": [path] },
                }),
            ] {
                let stamps = serde_json::json!({ "change": "demo", "stations": [station] });
                fake.route("/api/speclink/v1/projects/demo/changes/demo/stamps", 200, &stamps.to_string());
                let out = repo.carry(&base, &stamped, &[]);
                assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""), "{path}");
                assert!(stderr_of(&out).contains("repo-root relative") && stderr_of(&out).contains(path), "{}", stderr_of(&out));
            }
        }
        assert!(fake.paths().iter().all(|asked| !asked.ends_with("/carry")), "{:?}", fake.paths());
    }
}
