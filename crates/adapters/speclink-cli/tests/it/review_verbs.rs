//! `speclink review` 子命令家族的整合覆蓋（design D4）：add-round／show／
//! show --json（camelCase payload 對外契約）／stamp [--accept]／discard 的
//! exit code 與 stdout/stderr 去向，以及 archive 的未結工單三處置與
//! `--carry-review`。

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct TempProject {
    dir: PathBuf,
}

const ROUND_WITH_FINDINGS: &str =
    "**Scope**: src/lib.rs\n\n- [CRITICAL] src/lib.rs — unwrap on user input\n";
const SUGGESTION_ROUND: &str =
    "**Scope**: src/lib.rs\n\n- [SUGGESTION] src/lib.rs — rename helper\n";
const CLEAN_ROUND: &str = "**Scope**: src/lib.rs\n";

impl TempProject {
    /// 一個含 change `demo` 的專案：meta＋tasks.md（依 `tasks` 內容）＋
    /// 工作樹檔 src/lib.rs（stamp 指紋的範圍檔）。
    fn with_change(tag: &str, tasks: &str) -> TempProject {
        let dir =
            std::env::temp_dir().join(format!("speclink-cli-review-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let change = dir.join("speclink").join("changes").join("demo");
        std::fs::create_dir_all(&change).unwrap();
        std::fs::write(change.join(".meta.yaml"), "schema: spec-driven\ncreated: 2026-07-01\n")
            .unwrap();
        std::fs::write(change.join("tasks.md"), tasks).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src").join("lib.rs"), "fn demo() {}\n").unwrap();
        TempProject { dir }
    }

    /// `with_change` 之上再 git init＋首次 commit：prepare／scope 的 Git 前提。
    fn with_git_change(tag: &str, tasks: &str) -> TempProject {
        let p = TempProject::with_change(tag, tasks);
        p.git(&["init", "-q"]);
        p.git(&["config", "user.name", "Sandbox Tester"]);
        p.git(&["config", "user.email", "sandbox@example.com"]);
        p.git(&["add", "-A"]);
        p.git(&["commit", "-q", "-m", "init"]);
        p
    }

    fn git(&self, args: &[&str]) {
        let ok = Command::new("git")
            .args(args)
            .current_dir(&self.dir)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        assert!(ok, "git {args:?} failed");
    }

    fn write(&self, rel: &str, content: &str) {
        let p = self.dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, content).unwrap();
    }

    fn baseline_path(&self) -> PathBuf {
        self.dir.join(".speclink").join("review-scopes").join("demo").join("baseline.json")
    }

    /// 寫 host-local touched record（v1 檔案清單通道）。
    fn touched(&self, change: &str, files: &[&str]) {
        let dir = self.dir.join(".speclink").join("touched");
        std::fs::create_dir_all(&dir).unwrap();
        let files_json: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
        std::fs::write(
            dir.join(format!("{change}.json")),
            format!(
                "{{\"version\":2,\"change\":\"{change}\",\"touched\":[{{\"task_id\":\"1\",\"task_desc\":\"t\",\"files\":[{}]}}]}}",
                files_json.join(",")
            ),
        )
        .unwrap();
    }

    fn snapshot_count(&self) -> usize {
        std::fs::read_dir(
            self.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots"),
        )
        .map(|it| it.count())
        .unwrap_or(0)
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_speclink"));
        c.args(args)
            .current_dir(&self.dir)
            .env_remove("SPECLINK_STORE_URL")
            .env_remove("SPECLINK_TOKEN");
        c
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

    fn ticket_path(&self) -> PathBuf {
        self.dir.join("speclink").join("changes").join("demo").join("review.md")
    }

    fn meta(&self) -> String {
        std::fs::read_to_string(
            self.dir.join("speclink").join("changes").join("demo").join(".meta.yaml"),
        )
        .unwrap()
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

const TASKS_DONE: &str = "- [x] 1.1 first\n- [x] 1.2 second\n";
const TASKS_PARTIAL: &str = "- [x] 1.1 first\n- [ ] 1.2 second\n";

// --- review add-round ---

#[test]
fn add_round_creates_the_ticket_and_reports_the_round() {
    // spec「審查工單的建立與追加」Scenario 首輪建立工單：exit 0、review.md 建立
    // 且含 Round 1、stdout 確認訊息。
    let p = TempProject::with_change("addround", TASKS_DONE);
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("Round 1"), "stdout confirms: {}", stdout_of(&out));
    let doc = std::fs::read_to_string(p.ticket_path()).expect("ticket created");
    assert!(doc.contains("## Round 1"), "{doc}");
}

#[test]
fn add_round_missing_change_fails_on_stderr() {
    // Scenario change 不存在：非零、stderr 說明找不到變更、無檔案建立。
    let p = TempProject::with_change("addround-ghost", TASKS_DONE);
    let out = p.run_stdin(&["review", "add-round", "ghost", "--stdin"], ROUND_WITH_FINDINGS);
    assert!(!out.status.success(), "missing change → non-zero");
    assert!(stderr_of(&out).contains("ghost"), "stderr names it: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "errors go to stderr only");
}

#[test]
fn add_round_without_scope_fails_and_writes_nothing() {
    // Scenario 內容缺少 Scope：非零、stderr 說明格式要求、工單不變。
    let p = TempProject::with_change("addround-noscope", TASKS_DONE);
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], "- just prose\n");
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("**Scope**:"), "stderr explains: {}", stderr_of(&out));
    assert!(!p.ticket_path().exists(), "refusal must not create the ticket");
}

#[test]
fn add_round_rejects_line_suffixed_and_out_of_scope_paths_byte_identically() {
    // spec「finding 路徑落在工單範圍內」：帶行號、範圍外的路徑逐一點名，
    // 非零結束，review.md 位元級不變。
    let p = TempProject::with_change("addround-paths", TASKS_DONE);
    let first = p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    assert!(first.status.success(), "stderr: {}", stderr_of(&first));
    let before = std::fs::read(p.ticket_path()).unwrap();
    let out = p.run_stdin(
        &["review", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs:42 — Correctness: edge\n\
         - [WARNING] src/caller.rs — Correctness: caller breaks\n",
    );
    assert!(!out.status.success(), "violations → non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("src/lib.rs:42") && err.contains("line number"), "{err}");
    assert!(err.contains("src/caller.rs") && err.contains("scope"), "{err}");
    assert!(stdout_of(&out).is_empty(), "errors go to stderr only");
    assert_eq!(std::fs::read(p.ticket_path()).unwrap(), before, "zero write");
}

#[test]
fn add_round_accepts_spec_dir_anchors_with_the_unchanged_stdout() {
    // 規格目錄下的路徑免除範圍檢查；合法內容的 stdout 與既有輸出相同。
    let p = TempProject::with_change("addround-specdir", TASKS_DONE);
    let out = p.run_stdin(
        &["review", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs\n\n- [WARNING] speclink/changes/demo/design.md — Correctness: drift\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(
        stdout_of(&out).trim_end(),
        "✓ Recorded review Round 1 for change 'demo'",
        "success output unchanged"
    );
    let doc = std::fs::read_to_string(p.ticket_path()).unwrap();
    assert!(doc.contains("speclink/changes/demo/design.md — Correctness: drift"), "{doc}");
}

#[test]
fn add_round_lets_a_verbatim_carry_over_through() {
    // 檢查上線前寫下的帶行號路徑：下一輪原文沿用不得被拒。
    let p = TempProject::with_change("addround-carry", TASKS_DONE);
    let legacy = "**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs:12 — Correctness: x\n";
    let tickets = p.ticket_path();
    std::fs::write(&tickets, format!("# Review — demo\n\n## Round 1\n\n{legacy}")).unwrap();
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], legacy);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(std::fs::read_to_string(&tickets).unwrap().contains("## Round 2"));
}

// --- review show ---

#[test]
fn show_prints_the_ticket_without_ansi_under_no_color() {
    let p = TempProject::with_change("show-human", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["--no-color", "review", "show", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let text = stdout_of(&out);
    assert!(text.contains("Round 1"), "{text}");
    assert!(text.contains("src/lib.rs"), "{text}");
    assert!(!text.contains('\u{1b}'), "--no-color must strip ANSI: {text:?}");
}

#[test]
fn show_json_payload_carries_the_camel_case_contract() {
    // design D4：`--json` 欄位 camelCase——change／rounds[].index／rounds[].scope
    // ／rounds[].findings[].severity／lastRound，含型別。
    let p = TempProject::with_change("show-json", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["change"], "demo");
    let rounds = v["rounds"].as_array().expect("rounds array");
    assert_eq!(rounds.len(), 2);
    assert_eq!(rounds[0]["index"], 1);
    assert_eq!(rounds[0]["scope"][0], "src/lib.rs");
    let finding = &rounds[0]["findings"][0];
    assert_eq!(finding["severity"], "CRITICAL");
    assert_eq!(finding["path"], "src/lib.rs");
    assert!(finding["text"].is_string());
    assert_eq!(v["lastRound"]["index"], 2);
    assert_eq!(v["lastRound"]["findings"].as_array().map(Vec::len), Some(0));
}

#[test]
fn show_json_detail_adds_the_ticket_text() {
    // spec verb-contract「關卡工單的詳細輸出」Scenario「帶出審查工單的全文」「驗證工單同樣帶出全文」
    // 「不帶 --detail 時輸出不變」。
    let p = TempProject::with_change("show-detail", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let text = stdout_of(&p.run(&["review", "show", "demo", "--no-color"]));
    let plain = p.run(&["review", "show", "demo", "--json"]);
    let out = p.run(&["review", "show", "demo", "--json", "--detail"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let mut v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["content"], text.as_str(), "the text the human form prints");
    assert_eq!(v["rounds"].as_array().map(Vec::len), Some(2));
    v.as_object_mut().unwrap().remove("content");
    let plain: serde_json::Value = serde_json::from_str(&stdout_of(&plain)).expect("valid JSON");
    assert_eq!(v, plain, "the other keys are the ones without --detail");
    assert!(plain.get("content").is_none());

    p.run_stdin(&["verify", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let verify = p.run(&["verify", "show", "demo", "--json", "--detail"]);
    assert!(verify.status.success(), "stderr: {}", stderr_of(&verify));
    let verify: serde_json::Value = serde_json::from_str(&stdout_of(&verify)).expect("valid JSON");
    assert_eq!(verify["content"], stdout_of(&p.run(&["verify", "show", "demo", "--no-color"])).as_str());
    assert_eq!(verify["rounds"].as_array().map(Vec::len), Some(1));
}

#[test]
fn show_detail_without_json_is_a_usage_error_and_no_ticket_fails_as_before() {
    // Scenario「--detail 不帶 --json 被拒絕」「沒有工單」。
    let p = TempProject::with_change("show-detail-usage", TASKS_DONE);
    for station in ["review", "verify"] {
        let out = p.run(&[station, "show", "demo", "--detail"]);
        assert!(!out.status.success(), "{station}");
        assert_eq!(stdout_of(&out), "", "{station}");
        assert!(stderr_of(&out).contains("--json"), "{station}: {}", stderr_of(&out));

        let detailed = p.run(&[station, "show", "demo", "--json", "--detail"]);
        let plain = p.run(&[station, "show", "demo", "--json"]);
        assert!(!detailed.status.success(), "{station}");
        assert_eq!(stdout_of(&detailed), "", "{station}");
        assert_eq!(detailed.status.code(), plain.status.code(), "{station}");
        assert_eq!(stderr_of(&detailed), stderr_of(&plain), "{station}");
    }
}

#[test]
fn show_without_ticket_fails_semantically() {
    // Scenario 無工單：非零、stderr 說明該 change 無審查工單。
    let p = TempProject::with_change("show-none", TASKS_DONE);
    let out = p.run(&["review", "show", "demo"]);
    assert!(!out.status.success());
    assert!(
        stderr_of(&out).contains("no review ticket"),
        "stderr explains: {}",
        stderr_of(&out)
    );
}

// --- review stamp ---

#[test]
fn stamp_refuses_incomplete_code_tasks() {
    // spec「蓋章守門與蓋章效果」Scenario 寫碼任務未全完成即拒絕。（`[M]` 未勾
    // 仍可蓋章的一面在 manual_task_gates 釘住。）
    let p = TempProject::with_change("stamp-tasks", TASKS_PARTIAL);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "stamp", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("1/2"), "counts named: {}", stderr_of(&out));
    assert!(stderr_of(&out).contains("code task"), "message names code tasks: {}", stderr_of(&out));
    assert!(p.ticket_path().exists(), "ticket survives refusal");
    assert!(!p.meta().contains("reviewed_at"), "no stamp on refusal");
}

#[test]
fn stamp_refuses_findings_without_accept_then_accepts() {
    // Scenario 末輪有未解 findings（無 --accept 拒絕、帶 --accept 放行）。
    let p = TempProject::with_change("stamp-accept", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let refused = p.run(&["review", "stamp", "demo"]);
    assert!(!refused.status.success());
    let err = stderr_of(&refused);
    assert!(err.contains("--accept"), "hint: {err}");
    assert!(err.contains("1 outstanding must-fix"), "stderr names the must-fix count: {err}");
    assert!(err.contains("CRITICAL/WARNING"), "stderr names the blocking severities: {err}");
    let accepted = p.run(&["review", "stamp", "demo", "--accept"]);
    assert!(accepted.status.success(), "stderr: {}", stderr_of(&accepted));
    assert!(!p.ticket_path().exists(), "ticket deleted by the stamp");
    assert!(p.meta().contains("reviewed_at: "), "meta: {}", p.meta());
}

#[test]
fn stamp_allows_a_suggestion_only_round() {
    // spec Scenario「僅 SUGGESTION 的末輪乾淨蓋章」：SUGGESTION 不是必修，
    // 無 --accept 也放行——exit 0、五欄寫入、工單刪除。
    let p = TempProject::with_change("stamp-suggestion", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], SUGGESTION_ROUND);
    let out = p.run(&["review", "stamp", "demo", "--agent", "claude"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(!p.ticket_path().exists(), "ticket deleted by the stamp");
    let meta = p.meta();
    for key in ["reviewed_at: ", "reviewed_tasks_total: ", "reviewed_scope:", "reviewed_with: "] {
        assert!(meta.contains(key), "missing {key}: {meta}");
    }
}

#[test]
fn stamp_clean_round_writes_the_anchors_and_deletes_the_ticket() {
    // Scenario 乾淨蓋章：meta 帶章（任務錨＋指紋錨）且 review.md 不存在。
    let p = TempProject::with_change("stamp-clean", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "stamp", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(!p.ticket_path().exists());
    let meta = p.meta();
    assert!(meta.contains("reviewed_at: "), "{meta}");
    assert!(meta.contains("reviewed_tasks_total: 2"), "{meta}");
    assert!(meta.contains("reviewed_scope:"), "{meta}");
    assert!(meta.contains("  - path: src/lib.rs"), "{meta}");
    // spec「蓋章記錄審查輪數」：一輪的工單蓋章寫入 reviewed_rounds: 1，蓋章時間是 RFC 3339。
    assert_eq!(meta.matches("reviewed_rounds: ").count(), 1, "{meta}");
    assert!(meta.contains("reviewed_rounds: 1\n"), "{meta}");
    let at = meta.lines().find_map(|l| l.strip_prefix("reviewed_at: ")).expect("reviewed_at");
    assert!(chrono::DateTime::parse_from_rfc3339(at).is_ok(), "reviewed_at is RFC 3339: {meta}");
    assert!(meta.contains("    hash: "), "{meta}");
}

#[test]
fn stamp_rejects_stdin_as_a_parse_error_and_writes_nothing() {
    // Scenario CLI 拒絕蓋章的 --stdin：--stdin 只有 dispatch 的解析接受；CLI 的蓋章沒有
    // 這個旗標，收到它時和變更前一樣是 clap 的解析錯誤，不做任何動作。
    let p = TempProject::with_change("stamp-stdin", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let meta_before = p.meta();
    for station in ["review", "verify"] {
        let out = p.run_stdin(&[station, "stamp", "demo", "--stdin"], "{}");
        assert_eq!(out.status.code(), Some(2), "{station}: {}", stderr_of(&out));
        assert!(stdout_of(&out).is_empty(), "{station}");
        assert_eq!(
            stderr_of(&out),
            format!(
                "error: unexpected argument '--stdin' found\n\n  tip: to pass '--stdin' as a value, use '-- --stdin'\n\nUsage: speclink {station} stamp <CHANGE>\n\nFor more information, try '--help'.\n"
            )
        );
        let help = p.run(&[station, "stamp", "--help"]);
        assert!(!stdout_of(&help).contains("--stdin"), "{station}: {}", stdout_of(&help));
    }
    assert!(p.ticket_path().exists(), "the review ticket stays");
    assert_eq!(p.meta(), meta_before, "no stamp was written");
}

#[test]
fn completion_leaves_out_the_stamps_hidden_stdin() {
    // 蓋章的 --stdin 只有 dispatch 的解析接受；CLI 的指令樹沒有它，補全也不列出。
    let p = TempProject::with_change("completion-stamp", TASKS_DONE);
    let bash = stdout_of(&p.run(&["completion", "generate", "bash"]));
    for station in ["review", "verify"] {
        let block = format!("speclink__subcmd__{station}__subcmd__stamp)");
        let opts = bash.lines().skip_while(|l| l.trim() != block).nth(1).expect("stamp block");
        assert_eq!(opts.trim(), r#"opts="-h --accept --agent --no-color --help <CHANGE>""#);
    }
    let fish = stdout_of(&p.run(&["completion", "generate", "fish"]));
    assert!(
        !fish.lines().any(|l| l.contains("seen_subcommand_from stamp") && l.contains("-l stdin")),
        "fish completion offers the stamps' --stdin"
    );
}

// --- review discard ---

#[test]
fn discard_deletes_the_ticket_and_leaves_meta() {
    // spec「放棄審查」：exit 0、review.md 不存在、.meta.yaml 不變。
    let p = TempProject::with_change("discard", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let before = p.meta();
    let out = p.run(&["review", "discard", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(!p.ticket_path().exists());
    assert_eq!(p.meta(), before, "metadata byte-identical");
}

#[test]
fn discard_without_ticket_fails_semantically() {
    let p = TempProject::with_change("discard-none", TASKS_DONE);
    let out = p.run(&["review", "discard", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("no review ticket"), "{}", stderr_of(&out));
}

// --- archive 未結工單三處置與 --carry-review ---

#[test]
fn archive_with_open_ticket_lists_three_disposals() {
    // spec「封存的未結工單守門」Scenario 有工單預設拒絕：stderr 同列三處置。
    let p = TempProject::with_change("archive-gate", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["archive", "demo", "--skip-specs", "--no-validate"]);
    assert!(!out.status.success());
    let stderr = stderr_of(&out);
    assert!(stderr.contains("review stamp"), "{stderr}");
    assert!(stderr.contains("review discard"), "{stderr}");
    assert!(stderr.contains("--carry-review"), "{stderr}");
    assert!(p.ticket_path().exists(), "change not moved");
}

#[test]
fn archive_carry_review_moves_the_ticket_into_the_archive() {
    // Scenario 明示帶走：封存成功、封存目錄內含 review.md。
    let p = TempProject::with_change("archive-carry", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["archive", "demo", "--skip-specs", "--no-validate", "--carry-review"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let archive_root = p.dir.join("speclink").join("changes").join("archive");
    let dated = std::fs::read_dir(&archive_root)
        .expect("archive dir exists")
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().ends_with("-demo"))
        .expect("archived change dir");
    assert!(dated.path().join("review.md").exists(), "fossil ticket travelled");
}

// --- review prepare（change-diff-scope spec「Apply 開始前記錄 host-local baseline」）---

#[test]
fn review_prepare_initial_capture_is_silent_and_writes_the_baseline() {
    // Scenario 首次 Apply 記錄乾淨 baseline：exit 0、stdout 為空，baseline 的
    // baseCommit 為 HEAD SHA、dirtyFilesAtStart 為 ["notes/local.txt"]、
    // confidence 為 initial，touched 記錄不存在。
    let p = TempProject::with_git_change("prepare-initial", TASKS_DONE);
    p.write("notes/local.txt", "scratch\n");
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "initial capture is silent: {}", stdout_of(&out));
    let raw = std::fs::read_to_string(p.baseline_path()).expect("baseline written");
    let v: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(v["change"], "demo");
    assert_eq!(v["confidence"], "initial");
    assert_eq!(v["dirtyFilesAtStart"], serde_json::json!(["notes/local.txt"]));
    assert_eq!(v["baseCommit"].as_str().map(str::len), Some(40), "full HEAD SHA: {v}");
    assert!(v["capturedAt"].is_string(), "camelCase capturedAt: {v}");
    assert!(
        !p.dir.join(".speclink").join("touched").join("demo.json").exists(),
        "prepare must not create a touched record"
    );
}

#[test]
fn review_prepare_late_warns_on_stderr_but_exits_zero() {
    // Scenario 已開始但 baseline 缺失：exit 0、stderr 說明 baseline 為 late、
    // 後續審查需明示 fixed point。
    let p = TempProject::with_git_change("prepare-late", TASKS_DONE);
    let meta = p.dir.join("speclink").join("changes").join("demo").join(".meta.yaml");
    std::fs::write(
        &meta,
        "schema: spec-driven\ncreated: 2026-07-01\nstarted_at: 2026-07-02\n",
    )
    .unwrap();
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(out.status.success(), "late is a warning, not a failure: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "stdout stays empty: {}", stdout_of(&out));
    assert!(stderr_of(&out).contains("late"), "stderr names late: {}", stderr_of(&out));
    let raw = std::fs::read_to_string(p.baseline_path()).expect("late baseline written");
    assert!(raw.contains("\"confidence\": \"late\""), "{raw}");
}

#[test]
fn review_prepare_without_git_warns_and_records_unavailable() {
    // spec：無 Git checkout → confidence=unavailable、baseCommit=null、
    // stderr 警告但 exit 0（apply 可繼續）。
    let p = TempProject::with_change("prepare-nogit", TASKS_DONE);
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(out.status.success(), "unavailable is a warning: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty());
    assert!(!stderr_of(&out).is_empty(), "stderr must warn about the missing fixed point");
    let raw = std::fs::read_to_string(p.baseline_path()).expect("baseline written");
    let v: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(v["confidence"], "unavailable");
    assert!(v["baseCommit"].is_null(), "{v}");
}

#[test]
fn review_prepare_write_failure_fails_nonzero_and_leaves_meta() {
    // Scenario baseline 寫入失敗停止 Apply 起點：非零、change metadata 原狀。
    let p = TempProject::with_git_change("prepare-fail", TASKS_DONE);
    std::fs::create_dir_all(p.dir.join(".speclink")).unwrap();
    std::fs::write(p.dir.join(".speclink").join("review-scopes"), "not a dir").unwrap();
    let before = p.meta();
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(!out.status.success(), "write failure must be non-zero");
    assert!(!stderr_of(&out).is_empty(), "stderr explains the failure");
    assert_eq!(p.meta(), before, "metadata must stay byte-identical");
}

#[test]
fn review_prepare_missing_change_fails_nonzero() {
    // spec：change 不存在 SHALL 非零結束，且不建立 sidecar。
    let p = TempProject::with_git_change("prepare-ghost", TASKS_DONE);
    let out = p.run(&["review", "prepare", "ghost"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("ghost"), "stderr names it: {}", stderr_of(&out));
    assert!(
        !p.dir.join(".speclink").join("review-scopes").join("ghost").exists(),
        "no sidecar for a missing change"
    );
}

// --- review prepare --base／--from（spec「以可信 commit 重設 Apply baseline 並承接快照」）---

#[test]
fn review_prepare_base_from_records_the_baseline_and_carries_snapshots() {
    // Scenario 合併後在主 checkout 寫入基準並承接快照。已提交變更的主
    // checkout：HEAD~1 是變更前的 commit。
    let main = TempProject::with_git_change("prepare-base-main", TASKS_DONE);
    main.write("src/lib.rs", "fn demo() { merged(); }\n");
    main.git(&["add", "src"]);
    main.git(&["commit", "-q", "-m", "the change"]);
    main.touched("demo", &["src/lib.rs"]);
    let missing = main.run(&["review", "scope", "demo", "--json"]);
    assert!(!missing.status.success(), "no baseline yet → needsInput");
    assert!(stderr_of(&missing).contains("no Apply baseline"), "{}", stderr_of(&missing));

    let src = TempProject::with_git_change("prepare-base-src", TASKS_DONE);
    src.write(".speclink/review-scopes/demo/snapshots/abc.json", "{\"review\":1}");
    src.write(".speclink/review-scopes/demo/verify-snapshots/def.json", "{\"verify\":1}");
    let from = src.dir.to_string_lossy().to_string();
    let out = main.run(&["review", "prepare", "demo", "--base", "HEAD~1", "--from", &from]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "stdout stays empty: {}", stdout_of(&out));
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(main.baseline_path()).unwrap()).unwrap();
    assert_eq!(v["confidence"], "initial");
    assert_eq!(v["baseCommit"].as_str().map(str::len), Some(40), "full SHA: {v}");
    let scopes = main.dir.join(".speclink/review-scopes/demo");
    assert!(scopes.join("snapshots/abc.json").is_file(), "review snapshot carried");
    assert!(scopes.join("verify-snapshots/def.json").is_file(), "verify snapshot carried");

    let resolved = main.run(&["review", "scope", "demo", "--json"]);
    assert!(resolved.status.success(), "stderr: {}", stderr_of(&resolved));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&resolved)).expect("JSON");
    assert_eq!(v["state"], "resolved", "{v}");
}

#[test]
fn review_prepare_from_without_base_is_rejected() {
    // Scenario --from 單獨使用被拒：非零、stderr 點名 --base、零寫入。
    let p = TempProject::with_git_change("prepare-from-alone", TASKS_DONE);
    let from = p.dir.to_string_lossy().to_string();
    let out = p.run(&["review", "prepare", "demo", "--from", &from]);
    assert!(!out.status.success(), "--from needs --base");
    assert!(stderr_of(&out).contains("--base"), "{}", stderr_of(&out));
    assert!(!p.baseline_path().exists(), "zero writes");
}

#[test]
fn review_prepare_base_rejects_unresolvable_and_non_ancestor_revs() {
    let p = TempProject::with_git_change("prepare-base-bad", TASKS_DONE);
    p.git(&["checkout", "-q", "-b", "side"]);
    p.write("src/side.rs", "fn side() {}\n");
    p.git(&["add", "src"]);
    p.git(&["commit", "-q", "-m", "side"]);
    p.git(&["checkout", "-q", "-"]);
    let out = p.run(&["review", "prepare", "demo", "--base", "no-such-ref"]);
    assert!(!out.status.success(), "unresolvable rev → non-zero");
    assert!(stderr_of(&out).contains("no-such-ref"), "{}", stderr_of(&out));
    let out = p.run(&["review", "prepare", "demo", "--base", "side"]);
    assert!(!out.status.success(), "non-ancestor → non-zero");
    assert!(stderr_of(&out).contains("not an ancestor"), "{}", stderr_of(&out));
    assert!(!p.baseline_path().exists(), "zero writes");
}

#[test]
fn review_prepare_base_rejects_a_rev_that_looks_like_an_option() {
    // sharp-edges：以 - 開頭的 rev 不得交給 git 當選項解讀，拒絕並說明。
    let p = TempProject::with_git_change("prepare-base-dash", TASKS_DONE);
    for rev in ["--base=--output=x", "--base=-q"] {
        let out = p.run(&["review", "prepare", "demo", rev]);
        assert!(!out.status.success(), "{rev} must be refused");
        assert!(stderr_of(&out).contains("starts with '-'"), "{rev}: {}", stderr_of(&out));
    }
    assert!(!p.baseline_path().exists(), "zero writes");
}

#[test]
fn review_prepare_from_must_name_an_existing_checkout() {
    // sharp-edges：--from 指向不存在或非 checkout 的路徑——不得靜默只寫基準，
    // 錯誤訊息指出正確用法。
    let p = TempProject::with_git_change("prepare-from-bad", TASKS_DONE);
    let gone = p.dir.join("no-such-worktree").to_string_lossy().to_string();
    let plain = TempProject::with_change("prepare-from-plain", TASKS_DONE);
    let plain_dir = plain.dir.to_string_lossy().to_string();
    for (from, reason) in [(&gone, "does not exist"), (&plain_dir, "not a git checkout")] {
        let out = p.run(&["review", "prepare", "demo", "--base", "HEAD", "--from", from]);
        assert!(!out.status.success(), "{from} must be refused");
        let err = stderr_of(&out);
        assert!(err.contains(reason) && err.contains("worktree folder"), "{from}: {err}");
    }
    assert!(!p.baseline_path().exists(), "zero writes");
}

#[test]
fn review_prepare_base_refuses_while_a_station_ticket_is_open() {
    // Scenario 有未結工單時拒絕改寫既有基準：stderr 點名哪一站，baseline 不變。
    let p = TempProject::with_git_change("prepare-base-open", TASKS_DONE);
    assert!(p.run(&["review", "prepare", "demo"]).status.success());
    let before = std::fs::read(p.baseline_path()).unwrap();
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["review", "prepare", "demo", "--base", "HEAD"]);
    assert!(!out.status.success(), "open review ticket → non-zero");
    assert!(stderr_of(&out).contains("review ticket"), "{}", stderr_of(&out));
    assert_eq!(std::fs::read(p.baseline_path()).unwrap(), before, "baseline untouched");

    assert!(p.run(&["review", "discard", "demo"]).status.success());
    p.run_stdin(&["verify", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["review", "prepare", "demo", "--base", "HEAD"]);
    assert!(!out.status.success(), "open verify ticket → non-zero");
    assert!(stderr_of(&out).contains("verify ticket"), "{}", stderr_of(&out));
    assert_eq!(std::fs::read(p.baseline_path()).unwrap(), before, "baseline untouched");
}

// --- review scope（change-diff-scope spec「review scope 的 human 與 JSON 契約」
// 「歧義 scope 必須 fail closed 並以 hash-pinned selection 解鎖」）---

/// 兩檔三 hunk 的可自動歸屬 fixture：乾淨 baseline 後修改 touched 檔。
fn scope_fixture(tag: &str) -> TempProject {
    let p = TempProject::with_change(tag, TASKS_DONE);
    let wide: String = (1..=20).map(|i| format!("line {i}\n")).collect();
    p.write("src/util.rs", &wide);
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "prepare: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() {}\nfn added() {}\n");
    let edited = wide
        .replace("line 2\n", "line 2 edited\n")
        .replace("line 18\n", "line 18 edited\n");
    p.write("src/util.rs", &edited);
    p.touched("demo", &["src/lib.rs", "src/util.rs"]);
    p
}

#[test]
fn review_scope_resolved_json_payload_is_camel_case() {
    // spec Scenario「JSON resolved payload 可供 reviewer 使用」：exit 0、合法
    // JSON、state=resolved、paths 兩項、hunks 合計三項、patchHash 以 sha256: 開頭。
    let p = scope_fixture("scope-json");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["change"], "demo");
    assert_eq!(v["phase"], "discovery");
    assert_eq!(v["state"], "resolved");
    assert_eq!(v["baseCommit"].as_str().map(str::len), Some(40), "{v}");
    assert!(v["candidateHash"].as_str().unwrap().starts_with("sha256:"), "{v}");
    assert!(v["patchHash"].as_str().unwrap().starts_with("sha256:"), "{v}");
    assert_eq!(v["paths"], serde_json::json!(["src/lib.rs", "src/util.rs"]));
    let files = v["files"].as_array().expect("files array");
    assert_eq!(files.len(), 2);
    let total_hunks: usize = files.iter().map(|f| f["hunks"].as_array().unwrap().len()).sum();
    assert_eq!(total_hunks, 3, "{v}");
    for f in files {
        assert!(f["oldPath"].is_string() || f["oldPath"].is_null(), "{f}");
        assert!(f["newPath"].is_string() || f["newPath"].is_null(), "{f}");
        assert!(f["kind"].is_string(), "{f}");
        assert!(f["beforeHash"].is_string() || f["beforeHash"].is_null(), "{f}");
        assert!(f["afterHash"].is_string() || f["afterHash"].is_null(), "{f}");
        for h in f["hunks"].as_array().unwrap() {
            assert!(h["id"].is_string(), "{h}");
            for k in ["oldStart", "oldLines", "newStart", "newLines"] {
                assert!(h[k].is_number(), "range {k} is a number: {h}");
            }
        }
    }
    assert!(v["patch"].as_str().unwrap().contains("+fn added() {}"), "{v}");
}

#[test]
fn review_scope_human_output_has_no_ansi_under_no_color() {
    // spec：human 成功路徑將 phase、patchHash、路徑數與 hunk 數寫至 stdout，
    // `--no-color` 下不含 ANSI。
    let p = scope_fixture("scope-human");
    let out = p.run(&["--no-color", "review", "scope", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let text = stdout_of(&out);
    assert!(text.contains("discovery"), "phase shown: {text}");
    assert!(text.contains("sha256:"), "patchHash shown: {text}");
    // 數字必須連著它的單位一起斷言：光找 '2'／'3' 會被 64 字元 hex digest 命中。
    assert!(text.contains("2 file(s)"), "path count shown: {text}");
    assert!(text.contains("3 hunk(s)"), "hunk count shown: {text}");
    assert!(!text.contains('\u{1b}'), "--no-color must strip ANSI: {text:?}");
}

#[test]
fn review_scope_dirty_at_start_needs_input_nonzero_with_zero_snapshot_effects() {
    // spec Scenario「開始前已髒的 touched file 不被靜默認領」：非零、JSON state
    // 為 needsInput、ambiguousPaths 含該檔、snapshots 目錄不新增檔案。
    let p = TempProject::with_change("scope-dirty", TASKS_DONE);
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    p.write("src/lib.rs", "fn demo() { dirty_before_start(); }\n");
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "prepare: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { dirty_before_start(); more(); }\n");
    p.touched("demo", &["src/lib.rs"]);
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "needsInput must exit non-zero");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("JSON on stdout");
    assert_eq!(v["state"], "needsInput");
    assert!(v["candidateHash"].is_string() || v["candidateHash"].is_null(), "{v}");
    assert_eq!(v["ambiguousPaths"], serde_json::json!(["src/lib.rs"]));
    assert!(v["files"].is_array(), "{v}");
    assert_eq!(p.snapshot_count(), 0, "zero snapshot effects");
    // human 路徑：stderr 列 ambiguous paths 與三種處置。
    let human = p.run(&["--no-color", "review", "scope", "demo"]);
    assert!(!human.status.success());
    let stderr = stderr_of(&human);
    assert!(stderr.contains("src/lib.rs"), "{stderr}");
    assert!(stderr.contains("--base"), "{stderr}");
    assert!(stderr.contains("--include-hunk"), "{stderr}");
    assert!(stderr.contains("worktree"), "{stderr}");
    assert!(!stderr.contains('\u{1b}'), "--no-color strips ANSI on stderr too: {stderr:?}");
}

#[test]
fn review_scope_empty_touched_needs_input_and_never_reviews_the_worktree() {
    // spec：touchedFiles 缺失或為空 SHALL NOT 自動審查全 worktree。
    let p = TempProject::with_git_change("scope-empty", TASKS_DONE);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "empty touched must fail closed");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("JSON on stdout");
    assert_eq!(v["state"], "needsInput");
    assert_eq!(p.snapshot_count(), 0);
}

#[test]
fn review_scope_active_overlap_needs_input() {
    // spec：另一 active change 的 touched record 認領同一路徑 → needsInput。
    let p = scope_fixture("scope-overlap");
    let other = p.dir.join("speclink").join("changes").join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join(".meta.yaml"), "schema: spec-driven\ncreated: 2026-07-01\n")
        .unwrap();
    p.touched("other", &["src/lib.rs"]);
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "active overlap must fail closed");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("JSON on stdout");
    assert_eq!(v["state"], "needsInput");
    assert!(
        v["ambiguousPaths"].as_array().unwrap().contains(&serde_json::json!("src/lib.rs")),
        "{v}"
    );
    assert_eq!(p.snapshot_count(), 0);
}

#[test]
fn review_scope_candidate_drift_rejects_the_stale_selection() {
    // spec Scenario「candidate 漂移拒絕舊選擇」：帶舊 candidateHash 重試 →
    // 非零、stderr 說明漂移、不建立 snapshot。
    let p = TempProject::with_change("scope-drift", TASKS_DONE);
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    p.write("src/lib.rs", "fn demo() { dirty_before_start(); }\n");
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    p.write("src/lib.rs", "fn demo() { dirty_before_start(); more(); }\n");
    p.touched("demo", &["src/lib.rs"]);
    let first = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!first.status.success(), "fixture must be ambiguous");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&first)).expect("JSON");
    let stale = v["candidateHash"].as_str().expect("candidate anchor").to_string();
    let hunk = v["files"][0]["hunks"][0]["id"].as_str().expect("hunk id").to_string();
    p.write("src/lib.rs", "fn demo() { dirty_before_start(); more(); drifted(); }\n");
    let out = p.run(&[
        "review",
        "scope",
        "demo",
        "--candidate-hash",
        &stale,
        "--include-hunk",
        &hunk,
    ]);
    assert!(!out.status.success(), "drifted candidate must be rejected");
    assert!(stderr_of(&out).contains("drift"), "{}", stderr_of(&out));
    assert_eq!(p.snapshot_count(), 0);
}

#[test]
fn review_scope_selection_without_candidate_hash_fails() {
    // spec：人工 selection SHALL 同時提供前次 candidateHash 與至少一個
    // include-hunk——單獨 --include-hunk 拒絕。
    let p = scope_fixture("scope-lonely-hunk");
    let out = p.run(&["review", "scope", "demo", "--include-hunk", &"a".repeat(64)]);
    assert!(!out.status.success(), "selection without --candidate-hash must be rejected");
    assert!(stderr_of(&out).contains("--candidate-hash"), "{}", stderr_of(&out));
    assert_eq!(p.snapshot_count(), 0);
}

#[test]
fn review_scope_missing_change_fails_nonzero() {
    // spec Scenario「找不到 change」：非零、stderr 說明、stdout 為空、不建立
    // baseline 或 snapshot。
    let p = TempProject::with_git_change("scope-ghost", TASKS_DONE);
    let out = p.run(&["review", "scope", "ghost", "--json"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("ghost"), "{}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "stdout stays empty on not-found");
    assert!(
        !p.dir.join(".speclink").join("review-scopes").join("ghost").exists(),
        "no sidecar for a missing change"
    );
}

// --- snapshot cleanup（change-diff-scope spec「frozen snapshot 綁定 discovery
// 與 validation patch」：stamp／discard 清 snapshots、保留 baseline）---

#[test]
fn stamp_clears_review_snapshots_and_keeps_the_baseline() {
    // spec Scenario「成功蓋章後清除 snapshots」。
    let p = TempProject::with_git_change("stamp-snapclean", TASKS_DONE);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    let snapdir = p.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots");
    std::fs::create_dir_all(&snapdir).unwrap();
    std::fs::write(snapdir.join(format!("{}.json", "a".repeat(64))), "{}").unwrap();
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "stamp", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(p.snapshot_count(), 0, "snapshots cleared by the stamp");
    assert!(p.baseline_path().exists(), "baseline survives the stamp");
    assert!(p.meta().contains("reviewed_at"), "canonical stamp landed");
}

#[test]
fn discard_clears_review_snapshots_and_keeps_the_baseline() {
    let p = TempProject::with_git_change("discard-snapclean", TASKS_DONE);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    let snapdir = p.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots");
    std::fs::create_dir_all(&snapdir).unwrap();
    std::fs::write(snapdir.join(format!("{}.json", "b".repeat(64))), "{}").unwrap();
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["review", "discard", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(p.snapshot_count(), 0, "snapshots cleared by the discard");
    assert!(p.baseline_path().exists(), "baseline survives the discard");
    assert!(!p.ticket_path().exists());
}

#[test]
fn stamp_warns_but_succeeds_when_snapshot_cleanup_fails() {
    // spec：清除失敗 SHALL 以 stderr warning 回報，且 SHALL NOT 回滾已完成的
    // canonical 工單／metadata mutation。
    let p = TempProject::with_git_change("stamp-snapwarn", TASKS_DONE);
    let scopes = p.dir.join(".speclink").join("review-scopes").join("demo");
    std::fs::create_dir_all(&scopes).unwrap();
    // snapshots 路徑是「檔案」：remove_dir_all 必然失敗。
    std::fs::write(scopes.join("snapshots"), "not a dir").unwrap();
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "stamp", "demo"]);
    assert!(out.status.success(), "cleanup failure must not fail the stamp: {}", stderr_of(&out));
    assert!(
        stderr_of(&out).to_lowercase().contains("snapshot"),
        "stderr warns about the cleanup: {}",
        stderr_of(&out)
    );
    assert!(p.meta().contains("reviewed_at"), "canonical stamp landed anyway");
}

// --- structured rounds（review-station spec「審查工單的建立與追加／讀取」）---

#[test]
fn show_json_carries_nullable_phase_and_patch_hash() {
    // spec Scenario「讀取 structured 兩輪 JSON」＋「legacy JSON 使用 null」：
    // rounds[].phase／patchHash 為 string|null，欄位集合 local 契約。
    let p = TempProject::with_change("show-structured", TASKS_DONE);
    let hex = "a".repeat(64);
    let structured = format!(
        "**Phase**: discovery\n**Patch**: sha256:{hex}\n**Scope**: src/lib.rs\n\n- [CRITICAL] src/lib.rs — unwrap on user input\n"
    );
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &structured);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let validation = format!(
        "**Phase**: validation\n**Patch**: sha256:{}\n**Scope**: src/lib.rs\n",
        "b".repeat(64)
    );
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &validation);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    let rounds = v["rounds"].as_array().expect("rounds");
    assert_eq!(rounds[0]["phase"], "discovery");
    assert_eq!(rounds[0]["patchHash"], format!("sha256:{hex}"));
    assert_eq!(v["lastRound"]["phase"], "validation");
    assert_eq!(v["lastRound"]["index"], 2);
    // 欄位集合釘死（local／remote 同構的 local 半邊）。
    let mut keys: Vec<&str> = rounds[0].as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["findings", "index", "patchHash", "phase", "rules", "scope"]);
}

#[test]
fn show_json_carries_the_applied_rules_record() {
    // spec Scenario「首輪記錄套用規則」＋「讀取帶規則記錄的工單」：rounds[0].rules 的
    // 鍵為 camelCase 的 baseline／critical／warning／suggestion，值為字串與字串
    // 陣列；複驗輪與 lastRound 為 null。
    let p = TempProject::with_change("show-rules", TASKS_DONE);
    let discovery = format!(
        "**Phase**: discovery\n**Patch**: sha256:{}\n**Rules**: extend\n\
         **Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接\n\
         **Rule**: WARNING 新增的公開 API 要有對應的測試\n\
         **Scope**: src/lib.rs\n\n- [CRITICAL] src/lib.rs — unwrap on user input\n",
        "a".repeat(64)
    );
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &discovery);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let validation =
        format!("**Phase**: validation\n**Patch**: sha256:{}\n**Scope**: src/lib.rs\n", "b".repeat(64));
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &validation);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    let rules = &v["rounds"][0]["rules"];
    let mut keys: Vec<&str> = rules.as_object().expect("rules object").keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["baseline", "critical", "suggestion", "warning"]);
    assert_eq!(
        *rules,
        serde_json::json!({
            "baseline": "extend",
            "critical": ["所有 SQL 一律用參數化查詢，不得用字串拼接"],
            "warning": ["新增的公開 API 要有對應的測試"],
            "suggestion": [],
        })
    );
    assert!(v["rounds"][1]["rules"].is_null(), "validation round: {v}");
    assert!(v["lastRound"]["rules"].is_null(), "lastRound: {v}");
}

#[test]
fn add_round_rejects_a_malformed_rule_record_and_writes_nothing() {
    // spec Scenario「規則記錄格式錯誤被拒絕」：非零、stderr 點名問題、工單零寫入。
    let p = TempProject::with_change("rules-bad", TASKS_DONE);
    let content = format!(
        "**Phase**: discovery\n**Patch**: sha256:{}\n**Rules**: extend\n**Rule**: NOTE 要有測試\n\
         **Scope**: src/lib.rs\n",
        "a".repeat(64)
    );
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &content);
    assert!(!out.status.success(), "malformed rule record → non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("NOTE") && err.contains("CRITICAL, WARNING, or SUGGESTION"), "{err}");
    assert!(!p.ticket_path().exists(), "refusal must not create the ticket");
}

#[test]
fn show_json_legacy_round_emits_explicit_nulls() {
    let p = TempProject::with_change("show-legacy-null", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], ROUND_WITH_FINDINGS);
    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    let round = v["rounds"][0].as_object().expect("round object");
    assert!(
        round.get("phase").is_some_and(serde_json::Value::is_null),
        "phase key present and null: {round:?}"
    );
    assert!(
        round.get("patchHash").is_some_and(serde_json::Value::is_null),
        "patchHash key present and null: {round:?}"
    );
    assert!(
        round.get("rules").is_some_and(serde_json::Value::is_null),
        "rules key present and null: {round:?}"
    );
}

// --- 6.1 完整 fixture：prepare → touched → discovery → structured Round 1 →
// remediation validation（2→1／1→1／1→0／accepted）＋ sharp-edges audit ---

/// 取 scope --json 的 resolved payload（斷言 state 並回傳）。
fn scope_json(p: &TempProject) -> serde_json::Value {
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "scope stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved");
    v
}

fn add_structured_round(p: &TempProject, phase: &str, patch_hash: &str, scope: &str, findings: &str) {
    let content = format!("**Phase**: {phase}\n**Patch**: {patch_hash}\n**Scope**: {scope}\n\n{findings}");
    let out = p.run_stdin(&["review", "add-round", "demo", "--stdin"], &content);
    assert!(out.status.success(), "add-round stderr: {}", stderr_of(&out));
}

/// 驗證輪 fixture：A（findings 點名）、B（未點名候選檔）、notes/d.txt（開工前
/// 就髒、從未進審查面）。回傳的專案停在「Round 1 已記錄、修復已完成」的狀態。
fn validation_fixture(tag: &str) -> TempProject {
    let p = TempProject::with_change(tag, TASKS_DONE);
    p.write("src/a.rs", "alpha\n");
    p.write("src/b.rs", "beta\n");
    p.write("notes/d.txt", "scratch\n");
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "src/a.rs", "src/b.rs"]);
    p.git(&["commit", "-q", "-m", "init"]);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "prepare: {}", stderr_of(&prepared));
    p.write("src/a.rs", "alpha\nbad_a\n");
    p.write("src/b.rs", "beta\nround_one_b\n");
    p.touched("demo", &["src/a.rs", "src/b.rs"]);
    let r1 = scope_json(&p);
    let p1 = r1["patchHash"].as_str().unwrap().to_string();
    add_structured_round(
        &p,
        "discovery",
        &p1,
        "src/a.rs, src/b.rs",
        "- [CRITICAL] src/a.rs — Correctness: bad_a breaks the invariant\n",
    );
    // 修復：點名的 A、未點名的鄰居 B，外加審查面外的 notes/d.txt 也動了。
    p.write("src/a.rs", "alpha\ngood_a\n");
    p.write("src/b.rs", "beta\nround_one_b\nneighbour_fix\n");
    p.write("notes/d.txt", "scratch changed\n");
    p
}

#[test]
fn review_scope_validation_payload_carries_attribution_and_out_of_scope() {
    // spec Scenario「validation payload 帶出身標記與範圍外註記」：files 分別帶
    // attribution "finding"／"adjacent"，outOfScopeChanged 含被排除檔的路徑且該
    // 檔不在 files 中；discovery payload 的 files 則缺席 attribution。
    let p = validation_fixture("scope-attribution");
    let v = scope_json(&p);
    assert_eq!(v["phase"], "validation");
    let attribution = |path: &str| {
        v["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["newPath"] == path)
            .map(|f| f["attribution"].clone())
    };
    assert_eq!(attribution("src/a.rs"), Some(serde_json::json!("finding")), "{v}");
    assert_eq!(attribution("src/b.rs"), Some(serde_json::json!("adjacent")), "{v}");
    assert_eq!(v["outOfScopeChanged"], serde_json::json!(["notes/d.txt"]), "{v}");
    assert_eq!(v["paths"], serde_json::json!(["src/a.rs", "src/b.rs"]), "{v}");
    assert!(!v["patch"].as_str().unwrap().contains("notes/d.txt"), "{v}");
    assert!(v["patch"].as_str().unwrap().contains("+neighbour_fix"), "{v}");

    // discovery：無上輪可歸因 → attribution 缺席，清單欄位仍恆存在。
    let d = scope_json(&scope_fixture("scope-attribution-discovery"));
    assert_eq!(d["phase"], "discovery");
    for f in d["files"].as_array().unwrap() {
        assert!(f.get("attribution").is_none(), "discovery 不帶出身標記: {f}");
    }
    assert_eq!(d["outOfScopeChanged"], serde_json::json!([]), "{d}");
}

#[test]
fn validation_annotates_out_of_scope_movement_instead_of_needing_input() {
    // spec Scenario「範圍外變動註記不擋凍結」＋「needsInput 僅發生於 discovery」：
    // 保存面外、開工前就髒的檔案又變了 → 照常 exit 0 resolved，human 多一行
    // 範圍外變動 FYI，該檔不進審查面。
    let p = validation_fixture("scope-validation-fyi");
    let human = p.run(&["--no-color", "review", "scope", "demo"]);
    assert!(human.status.success(), "validation must not need input: {}", stderr_of(&human));
    let text = stdout_of(&human);
    assert!(text.contains("validation"), "phase shown: {text}");
    assert!(text.contains("1 finding, 1 adjacent, 0 new"), "三類出身計數列出: {text}");
    assert!(text.contains("notes/d.txt"), "範圍外變動路徑列出: {text}");
    assert!(!text.contains('\u{1b}'), "--no-color must strip ANSI: {text:?}");
    assert!(!stderr_of(&human).contains("needs input"), "{}", stderr_of(&human));
    assert_eq!(p.snapshot_count(), 2, "驗證輪快照照常寫入");
}

#[test]
fn review_full_remediation_loop_end_to_end() {
    // 完整迴圈：discovery 兩筆必修 → 修一筆（2→1 驗證只出 remediation patch）
    // → 修最後一筆（1→0）→ 乾淨蓋章；snapshots 清除、baseline 保留。
    let p = TempProject::with_change("e2e-loop", TASKS_DONE);
    p.write("src/a.rs", "alpha\n");
    p.write("src/b.rs", "beta\n");
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "prepare: {}", stderr_of(&prepared));

    // Apply 期間的修改與 touched 記錄。
    p.write("src/a.rs", "alpha\nbad_a\n");
    p.write("src/b.rs", "beta\nbad_b\n");
    p.touched("demo", &["src/a.rs", "src/b.rs"]);

    // Round 1：discovery，兩筆必修。
    let r1 = scope_json(&p);
    assert_eq!(r1["phase"], "discovery");
    let p1 = r1["patchHash"].as_str().unwrap().to_string();
    add_structured_round(
        &p,
        "discovery",
        &p1,
        "src/a.rs, src/b.rs",
        "- [CRITICAL] src/a.rs — Correctness: bad_a breaks the invariant\n- [CRITICAL] src/b.rs — Correctness: bad_b breaks the invariant\n",
    );

    // Round 2（2→1）：只修 a；validation patch 只含 a 的 remediation，不重播
    // Round 1、不含未修改的 b。
    p.write("src/a.rs", "alpha\ngood_a\n");
    let r2 = scope_json(&p);
    assert_eq!(r2["phase"], "validation");
    let p2 = r2["patchHash"].as_str().unwrap().to_string();
    assert_ne!(p2, p1);
    let patch2 = r2["patch"].as_str().unwrap();
    assert!(patch2.contains("+good_a"), "remediation in: {patch2}");
    assert!(!patch2.contains("bad_b"), "unchanged finding file not re-emitted: {patch2}");
    assert_eq!(r2["paths"], serde_json::json!(["src/a.rs"]));
    add_structured_round(
        &p,
        "validation",
        &p2,
        "src/a.rs",
        "- [CRITICAL] src/b.rs — Correctness: bad_b breaks the invariant\n",
    );

    // Round 3（1→0）：修 b → 乾淨輪 → 蓋章。
    p.write("src/b.rs", "beta\ngood_b\n");
    let r3 = scope_json(&p);
    assert_eq!(r3["phase"], "validation");
    let p3 = r3["patchHash"].as_str().unwrap().to_string();
    let patch3 = r3["patch"].as_str().unwrap();
    assert!(patch3.contains("+good_b"), "final remediation in: {patch3}");
    assert!(!patch3.contains("good_a"), "resolved finding not re-validated: {patch3}");
    add_structured_round(&p, "validation", &p3, "src/b.rs", "");
    let stamped = p.run(&["review", "stamp", "demo"]);
    assert!(stamped.status.success(), "stamp: {}", stderr_of(&stamped));
    assert!(p.meta().contains("reviewed_at"), "canonical stamp landed");
    assert_eq!(p.snapshot_count(), 0, "snapshots cleared by the stamp");
    assert!(p.baseline_path().exists(), "baseline survives");
    assert!(!p.ticket_path().exists(), "ticket deleted by the stamp");
}

#[test]
fn review_no_progress_round_keeps_the_ticket_and_stamp_still_refuses() {
    // 1→1：remediation 什麼都沒修——validation 輪記錄原 finding 原文後，未帶
    // --accept 的 stamp 仍拒絕（工單保留；failed 是技能層決策，動詞不蓋章）。
    let p = TempProject::with_change("e2e-noprogress", TASKS_DONE);
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    p.write("src/lib.rs", "fn demo() { bad(); }\n");
    p.touched("demo", &["src/lib.rs"]);
    let r1 = scope_json(&p);
    let p1 = r1["patchHash"].as_str().unwrap().to_string();
    const FINDING: &str = "- [CRITICAL] src/lib.rs — Correctness: bad() panics on empty input\n";
    add_structured_round(&p, "discovery", &p1, "src/lib.rs", FINDING);
    // 無修改的 validation：空 remediation patch，原 finding 原文續記。
    let r2 = scope_json(&p);
    assert_eq!(r2["phase"], "validation");
    let p2 = r2["patchHash"].as_str().unwrap().to_string();
    assert_eq!(r2["patch"], "", "nothing was remediated");
    add_structured_round(&p, "validation", &p2, "src/lib.rs", FINDING);
    let refused = p.run(&["review", "stamp", "demo"]);
    assert!(!refused.status.success(), "unresolved finding must refuse the stamp");
    assert!(stderr_of(&refused).contains("--accept"), "{}", stderr_of(&refused));
    assert!(p.ticket_path().exists(), "ticket survives the refusal");

    // accepted 帶保留：使用者明示 --accept 才蓋章。
    let accepted = p.run(&["review", "stamp", "demo", "--accept"]);
    assert!(accepted.status.success(), "stderr: {}", stderr_of(&accepted));
    assert!(p.meta().contains("reviewed_at"));
    assert_eq!(p.snapshot_count(), 0, "snapshots cleared");
    assert!(p.baseline_path().exists(), "baseline survives");
}

#[test]
fn review_scope_flag_sharp_edges_fail_closed() {
    // sharp-edges audit：--base／--candidate-hash／--include-hunk 的空值、
    // 重複、漂移與路徑穿越全部 fail closed，零 snapshot effects。
    let p = TempProject::with_change("edges", TASKS_DONE);
    p.git(&["init", "-q"]);
    p.git(&["config", "user.name", "Sandbox Tester"]);
    p.git(&["config", "user.email", "sandbox@example.com"]);
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "-m", "init"]);
    // dirty-at-start 讓 scope 落在 needsInput，取得合法 candidate anchor。
    p.write("src/lib.rs", "fn demo() { dirty(); }\n");
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    p.write("src/lib.rs", "fn demo() { dirty(); more(); }\n");
    p.touched("demo", &["src/lib.rs"]);
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("JSON");
    let anchor = v["candidateHash"].as_str().expect("anchor").to_string();
    let hunk = v["files"][0]["hunks"][0]["id"].as_str().expect("hunk id").to_string();

    let cases: Vec<Vec<&str>> = vec![
        // 空 --base：無效 rev。
        vec!["review", "scope", "demo", "--base", ""],
        // 亂 --base。
        vec!["review", "scope", "demo", "--base", "not-a-rev"],
        // 空 candidate hash＋合法 hunk：anchor 不符。
        vec!["review", "scope", "demo", "--candidate-hash", "", "--include-hunk", &hunk],
        // 合法 anchor＋空 hunk id：不存在。
        vec!["review", "scope", "demo", "--candidate-hash", &anchor, "--include-hunk", ""],
        // 重複 hunk id。
        vec![
            "review", "scope", "demo", "--candidate-hash", &anchor, "--include-hunk", &hunk,
            "--include-hunk", &hunk,
        ],
    ];
    for args in cases {
        let out = p.run(&args);
        assert!(!out.status.success(), "args {args:?} must fail closed");
        assert!(!stderr_of(&out).is_empty(), "args {args:?} explain on stderr");
        assert_eq!(p.snapshot_count(), 0, "args {args:?} leave zero snapshot effects");
    }

    // 路徑穿越：touched 夾帶 repo 外路徑——git 拒絕、scope 非零、零 effects。
    for evil in ["../outside.txt", "/etc/passwd"] {
        let q = TempProject::with_git_change(&format!("edges-{}", evil.len()), TASKS_DONE);
        let prepared = q.run(&["review", "prepare", "demo"]);
        assert!(prepared.status.success());
        q.touched("demo", &[evil]);
        let out = q.run(&["review", "scope", "demo", "--json"]);
        assert!(!out.status.success(), "traversal {evil} must fail closed");
        assert_eq!(q.snapshot_count(), 0, "traversal {evil} leaves zero snapshot effects");
    }

    // binary：dirty-at-start 的 binary candidate 沒有可選 hunk，選擇一律拒絕。
    let b = TempProject::with_change("edges-bin", TASKS_DONE);
    b.git(&["init", "-q"]);
    b.git(&["config", "user.name", "Sandbox Tester"]);
    b.git(&["config", "user.email", "sandbox@example.com"]);
    b.git(&["add", "-A"]);
    b.git(&["commit", "-q", "-m", "init"]);
    std::fs::create_dir_all(b.dir.join("assets")).unwrap();
    std::fs::write(b.dir.join("assets/logo.bin"), [0u8, 1, 2]).unwrap();
    let prepared = b.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success());
    std::fs::write(b.dir.join("assets/logo.bin"), [0u8, 9, 9]).unwrap();
    b.touched("demo", &["assets/logo.bin"]);
    let out = b.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "dirty binary is ambiguous");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("JSON");
    let bin_anchor = v["candidateHash"].as_str().expect("anchor").to_string();
    assert_eq!(
        v["files"][0]["hunks"].as_array().map(Vec::len),
        Some(0),
        "binary exposes no selectable hunks: {v}"
    );
    let out = b.run(&[
        "review", "scope", "demo", "--candidate-hash", &bin_anchor, "--include-hunk",
        &"f".repeat(64),
    ]);
    assert!(!out.status.success(), "binary can never be hunk-selected");
    assert_eq!(b.snapshot_count(), 0);
}

// --- 章的 commit 只在 Scope 的內容和 HEAD 一致時記（stamp-recorded-facts）---

/// The commit the stamp of `p` recorded, read with the helpers the landing tests share.
fn stamp_commit(p: &TempProject) -> Option<String> {
    crate::change_landing::meta_value_in(&p.meta(), "reviewed_commit")
}

#[test]
fn stamp_records_head_when_the_scope_matches_it() {
    // Scenario「蓋章記下 HEAD」：Scope 聯集的檔都已提交，工作目錄沒有對它們的修改；
    // 工單與 metadata 不在 Scope 裡，它們沒提交不影響。
    let p = TempProject::with_git_change("stamp-commit-clean", TASKS_DONE);
    p.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let out = p.run(&["review", "stamp", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stamp_commit(&p), Some(crate::change_landing::git(&p.dir, &["rev-parse", "HEAD"])), "{}", p.meta());
}

#[test]
fn stamp_without_a_commit_when_the_scope_has_uncommitted_changes_prints_the_same() {
    // Scenario「Scope 的檔有未提交的修改時不記 commit」：src/lib.rs 有未提交的修改、
    // src/old.rs 已刪除但 HEAD 上還在；帶 --accept 蓋章，殘留一條 WARNING。
    let reference = TempProject::with_git_change("stamp-commit-ref", TASKS_DONE);
    reference.run_stdin(&["review", "add-round", "demo", "--stdin"], CLEAN_ROUND);
    let recorded = reference.run(&["review", "stamp", "demo", "--accept"]);
    assert!(stamp_commit(&reference).is_some(), "{}", reference.meta());

    let p = TempProject::with_git_change("stamp-commit-dirty", TASKS_DONE);
    p.write("src/old.rs", "fn old() {}\n");
    p.git(&["add", "src/old.rs"]);
    p.git(&["commit", "-q", "-m", "old"]);
    p.write("src/lib.rs", "fn demo() { changed() }\n");
    std::fs::remove_file(p.dir.join("src").join("old.rs")).unwrap();
    p.run_stdin(
        &["review", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs, src/old.rs\n\n- [WARNING] src/lib.rs — fragile\n",
    );
    let out = p.run(&["review", "stamp", "demo", "--accept"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), stdout_of(&recorded), "the same stdout with or without a commit");
    assert_eq!(stderr_of(&out), stderr_of(&recorded), "the same stderr with or without a commit");
    let meta = p.meta();
    assert!(meta.contains("reviewed_at: ") && meta.contains("reviewed_scope:"), "{meta}");
    assert!(stamp_commit(&p).is_none(), "{meta}");

    // show --json --detail 的三個新鍵（verb-contract「已蓋章關卡的殘留發現數、蓋章時間與已不在的檔」）。
    let shown = p.run(&["show", "demo", "--json", "--detail"]);
    assert!(shown.status.success(), "stderr: {}", stderr_of(&shown));
    let json: serde_json::Value = serde_json::from_slice(&shown.stdout).unwrap();
    let station = &json["review"];
    assert_eq!(station["outstanding"], serde_json::json!(1), "{station}");
    assert_eq!(station["missing"], serde_json::json!(["src/old.rs"]), "{station}");
    let time = station["stampedAtTime"].as_str().expect("stampedAtTime is a string");
    assert!(chrono::DateTime::parse_from_rfc3339(time).is_ok(), "{time}");
    assert_eq!(station["stampedAt"].as_str(), Some(&time[..10]), "{station}");
    assert!(station.get("commit").is_none(), "{station}");
}
