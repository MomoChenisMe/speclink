//! Remote verb parity (remote-verb-parity 刀): validate/analyze 的 remote 分流
//! 與 fs 模式同形輸出、discard 由拒絕改為實作且 guard 訊息與本地一致。
//! 沿 remote_write_path.rs 的 capturing mock server 模式。

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

// --- capturing mock verb-contract server（多一個 query 欄位供 force 斷言）---

#[derive(Clone, Debug)]
struct Captured {
    method: String,
    path: String,
    query: String,
    body: String,
}

struct MockServer {
    server: Arc<tiny_http::Server>,
    base: String,
    captured: Arc<Mutex<Vec<Captured>>>,
}

const BINDING_BODY: &str = r#"{"actor":{"id":"u_1","name":"Tester"},"project":{"id":"prj_1","key":"demo","name":"Demo"},"repo":{"id":"repo_1","key":"backend","name":"Backend"},"apiVersion":"1","engineVersion":"0.1.0","capabilities":{"events":{"transports":[],"polling":{"url":"/sync-state","etag":true}}}}"#;

fn mock_server(mut routes: Vec<(&'static str, &'static str, u16, String)>) -> MockServer {
    if !routes.iter().any(|(_, suffix, _, _)| *suffix == "/binding") {
        routes.push(("GET", "/binding", 200, BINDING_BODY.to_string()));
    }
    if let Some(route) = crate::remote_write_path::unstamped_change(&routes) {
        routes.push(route);
    }
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind mock server"));
    let port = server.server_addr().to_ip().expect("ip").port();
    let base = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let captured = Arc::new(Mutex::new(Vec::new()));
    let looper = Arc::clone(&server);
    let sink = Arc::clone(&captured);
    std::thread::spawn(move || {
        for mut req in looper.incoming_requests() {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let mut parts = req.url().splitn(2, '?');
            let path = parts.next().unwrap_or_default().to_string();
            let query = parts.next().unwrap_or_default().to_string();
            sink.lock().unwrap().push(Captured {
                method: req.method().to_string(),
                path: path.clone(),
                query,
                body: body.clone(),
            });
            let hit = routes.iter().find(|(m, suffix, _, _)| {
                req.method().to_string() == *m
                    && path == format!("/api/speclink/v1/projects/demo{suffix}")
            });
            let (status, body) = match hit {
                Some((_, _, status, body)) => (*status, body.clone()),
                None => (
                    404,
                    r#"{"reason":"not_found","message":"no route"}"#.to_string(),
                ),
            };
            let resp = tiny_http::Response::from_string(body)
                .with_status_code(status)
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
                        .unwrap(),
                );
            let _ = req.respond(resp);
        }
    });
    MockServer { server, base, captured }
}

impl MockServer {
    fn find(&self, method: &str, path_suffix: &str) -> Captured {
        let caps = self.captured.lock().unwrap();
        caps.iter()
            .find(|c| {
                c.method == method
                    && c.path == format!("/api/speclink/v1/projects/demo{path_suffix}")
            })
            .unwrap_or_else(|| panic!("no captured {method} {path_suffix}; got {caps:?}"))
            .clone()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

struct TempProject {
    dir: PathBuf,
}

impl TempProject {
    fn remote(tag: &str, url: &str, repo: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!(
            "speclink-cli-remote-parity-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".speclink.yaml"),
            format!("remote:\n  url: {url}\n  repo: {repo}\n"),
        )
        .unwrap();
        TempProject { dir }
    }

    /// 對照用 fs 沙盒：本機 openspec 樹、無 remote 連線。
    fn fs(tag: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!(
            "speclink-cli-remote-parity-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("speclink").join("changes")).unwrap();
        TempProject { dir }
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
        cmd.args(args)
            .current_dir(&self.dir)
            .env_remove("SPECLINK_LOCALE")
            .env_remove("SPECLINK_SPEC_LOCALE")
            .env_remove("SPECLINK_STORE_URL")
            .env("SPECLINK_TOKEN", "tok");
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().expect("run speclink binary")
    }

    fn run_stdin(&self, args: &[&str], input: &str) -> Output {
        use std::io::Write;
        let mut child = self
            .cmd(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn speclink binary");
        // 被測指令提早失敗時 stdin 是 broken pipe——吞掉它，讓斷言看到真正
        // 的 stderr 而不是 helper 的 panic。其他寫入錯誤照炸。
        if let Err(e) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
            assert!(
                e.kind() == std::io::ErrorKind::BrokenPipe,
                "write stdin failed: {e}"
            );
        }
        child.wait_with_output().expect("wait speclink binary")
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

// --- validate：無參數聚合由 client 以逐 change 端點組合（design 決策 2）---

#[test]
fn remote_validate_aggregates_per_change_endpoints_with_fs_parity_json() {
    const ERR: &str = "speclink/changes/beta/specs/auth/spec.md: Parse error: Invalid format: Delta spec must contain at least one operation (ADDED, MODIFIED, REMOVED, or RENAMED)";
    let mock = mock_server(vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"alpha","status":"in-progress","completedTasks":0,"totalTasks":2},{"name":"beta","status":"in-progress","completedTasks":0,"totalTasks":1}]}"#.into(),
        ),
        (
            "GET",
            "/changes/alpha/validate",
            200,
            r#"{"change":"alpha","valid":true,"errors":[],"warnings":[]}"#.into(),
        ),
        (
            "GET",
            "/changes/beta/validate",
            200,
            format!(r#"{{"change":"beta","valid":false,"errors":["{ERR}"],"warnings":["No delta specs found"]}}"#),
        ),
    ]);
    let p = TempProject::remote("validate-agg", &mock.base, "backend");
    let out = p.run(&["validate", "--json"]);
    assert!(!out.status.success(), "any invalid change must exit non-zero");
    assert!(
        stderr_of(&out).contains("Validation failed."),
        "fs-parity failure message: {}",
        stderr_of(&out)
    );

    // fs 模式 --json 形狀：頂層陣列、每筆 change/errors/valid/warnings。
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    assert_eq!(
        payload,
        serde_json::json!([
            { "change": "alpha", "errors": [], "valid": true, "warnings": [] },
            { "change": "beta", "errors": [ERR], "valid": false, "warnings": ["No delta specs found"] },
        ]),
        "aggregate output must match the fs-mode shape per change"
    );

    // client 組合語意：先 list，再逐 change 打單 change 端點。
    mock.find("GET", "/changes");
    mock.find("GET", "/changes/alpha/validate");
    mock.find("GET", "/changes/beta/validate");
}

#[test]
fn remote_validate_all_valid_exits_zero() {
    let mock = mock_server(vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"alpha","status":"in-progress","completedTasks":0,"totalTasks":2}]}"#.into(),
        ),
        (
            "GET",
            "/changes/alpha/validate",
            200,
            r#"{"change":"alpha","valid":true,"errors":[],"warnings":[]}"#.into(),
        ),
    ]);
    let p = TempProject::remote("validate-ok", &mock.base, "backend");
    let out = p.run(&["validate", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    assert_eq!(payload[0]["valid"], true);
}

// --- analyze：單 change 端點、輸出與 fs 模式同形（snake_case 的引擎序列化）---

#[test]
fn remote_analyze_prints_fs_parity_json() {
    let mock = mock_server(vec![(
        "GET",
        "/changes/demo/analyze",
        200,
        r#"{"changeId":"demo","dimensions":[{"dimension":"Coverage","status":"Clean","findingCount":0},{"dimension":"Ambiguity","status":"1 issue(s) found","findingCount":1}],"findings":[{"id":"AMB-1","dimension":"Ambiguity","severity":"Suggestion","location":"specs/auth/spec.md","summary":"Scenario 'X' has no concrete examples","recommendation":"Add ##### Example:","summaryMsg":{"key":"ambAbstractScenario.summary","params":{"scenario":"X"}},"recommendationMsg":{"key":"ambAbstractScenario.recommendation","params":{"scenario":"X"}}}],"artifactsAnalyzed":["proposal.md"],"artifactsMissing":["design.md"]}"#.into(),
    )]);
    let p = TempProject::remote("analyze", &mock.base, "backend");
    let out = p.run(&["analyze", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    // fs 模式 print_json(&AnalyzeReport)：snake_case 欄位的完整報告。
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    assert_eq!(
        payload,
        serde_json::json!({
            "change_id": "demo",
            "dimensions": [
                { "dimension": "Coverage", "status": "Clean", "finding_count": 0 },
                { "dimension": "Ambiguity", "status": "1 issue(s) found", "finding_count": 1 },
            ],
            "findings": [{
                "id": "AMB-1",
                "dimension": "Ambiguity",
                "severity": "Suggestion",
                "location": "specs/auth/spec.md",
                "summary": "Scenario 'X' has no concrete examples",
                "recommendation": "Add ##### Example:",
                "summary_msg": { "key": "ambAbstractScenario.summary", "params": { "scenario": "X" } },
                "recommendation_msg": { "key": "ambAbstractScenario.recommendation", "params": { "scenario": "X" } },
            }],
            "artifacts_analyzed": ["proposal.md"],
            "artifacts_missing": ["design.md"],
        }),
        "remote analyze --json must match the fs-mode engine serialization"
    );
}

// --- show：CLI 端讀取組合、與 fs 模式逐位元同形（design D4）---

const SHOW_META: &str = "schema: spec-driven\ncreated: 2026-07-29\nfrom_discussion: auth-scope\n";
const SHOW_PROPOSAL: &str = "## Why\n\n看板搜尋列需要入口。\n";
const SHOW_DESIGN: &str = "## Context\n\n設計內容。\n";
const SHOW_TASKS: &str = "- [ ] 1.1 第一項\n";
const SHOW_SPEC_DOC: &str = "# user-auth\n\n正典內容。\n";

/// 同一份 change 內容的 remote server 路由（wire 形狀 camelCase）。
fn show_change_routes() -> Vec<(&'static str, &'static str, u16, String)> {
    vec![
        ("GET", "/specs", 200, r#"{"specs":[]}"#.into()),
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":0,"totalTasks":1}]}"#.into(),
        ),
        (
            "GET",
            "/changes/demo",
            200,
            r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":false,"applyRequires":["tasks"],"artifacts":[],"created":"2026-07-29","fromDiscussions":["auth-scope"],"deltaCapabilities":["auth"]}"#.into(),
        ),
        (
            "GET",
            "/changes/demo/artifacts/proposal",
            200,
            serde_json::json!({ "artifact": "proposal", "content": SHOW_PROPOSAL, "version": 1 })
                .to_string(),
        ),
        (
            "GET",
            "/changes/demo/artifacts/design",
            200,
            serde_json::json!({ "artifact": "design", "content": SHOW_DESIGN, "version": 1 })
                .to_string(),
        ),
        (
            "GET",
            "/changes/demo/artifacts/tasks",
            200,
            serde_json::json!({ "artifact": "tasks", "content": SHOW_TASKS, "version": 1 })
                .to_string(),
        ),
    ]
}

/// 同一份內容的 fs 沙盒。
fn show_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write("speclink/changes/demo/.meta.yaml", SHOW_META);
    p.write("speclink/changes/demo/proposal.md", SHOW_PROPOSAL);
    p.write("speclink/changes/demo/design.md", SHOW_DESIGN);
    p.write("speclink/changes/demo/tasks.md", SHOW_TASKS);
    p.write("speclink/changes/demo/specs/auth/spec.md", "## ADDED Requirements\n");
    p
}

#[test]
fn remote_show_change_matches_fs_output_byte_for_byte() {
    let fs = show_fs_project("show-fs");
    let fs_human = fs.run(&["show", "demo"]);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    let fs_json = fs.run(&["show", "demo", "--json"]);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));

    let mock = mock_server(show_change_routes());
    let p = TempProject::remote("show-remote", &mock.base, "backend");
    assert!(!p.dir.join("speclink").exists(), "remote sandbox has no local store");

    let remote_human = p.run(&["show", "demo"]);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));
    assert_eq!(
        stdout_of(&remote_human),
        stdout_of(&fs_human),
        "human output is byte-identical to fs mode"
    );

    let remote_json = p.run(&["show", "demo", "--json"]);
    assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));
    assert_eq!(
        stdout_of(&remote_json),
        stdout_of(&fs_json),
        "--json output is byte-identical to fs mode (camelCase field parity)"
    );

    // link 鑄鏈可經 show 觀察（discussion-docs spec）：payload 帶 from_discussion 鏈。
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&remote_json).trim()).expect("stdout is JSON");
    assert_eq!(payload["fromDiscussions"][0], "auth-scope");
    assert_eq!(payload["deltaSpecs"][0], "auth/spec.md");
    assert!(
        !p.dir.join("speclink").exists(),
        "the remote run never created or read a local store"
    );
}

/// `show_change_routes` with the single change answering `body`.
fn status_routes(body: String) -> Vec<(&'static str, &'static str, u16, String)> {
    let mut routes = show_change_routes();
    for (_, path, _, answer) in routes.iter_mut() {
        if *path == "/changes/demo" {
            *answer = body.clone();
        }
    }
    routes
}

#[test]
fn remote_status_json_matches_fs_output_with_required() {
    // spec verb-contract「status 標示必要的文件」：本機與連到遠端的 `status --json`
    // 對相同的資料輸出相同的 required；舊版 Server 不回報時鍵不出現。
    let fs = show_fs_project("status-fs");
    let fs_json = fs.run(&["status", "--change", "demo", "--json"]);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));
    let report: serde_json::Value = serde_json::from_str(stdout_of(&fs_json).trim()).expect("stdout is JSON");
    let required: Vec<_> = report["artifacts"].as_array().unwrap().iter().map(|a| a["required"].clone()).collect();
    assert_eq!(required, [true, false, true, true].map(serde_json::Value::from), "{report}");

    let mock = mock_server(status_routes(report.to_string()));
    let p = TempProject::remote("status-remote", &mock.base, "backend");
    let remote_json = p.run(&["status", "--change", "demo", "--json"]);
    assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));
    assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "--json output is byte-identical to fs mode");

    let mut old = report.clone();
    for art in old["artifacts"].as_array_mut().unwrap() {
        art.as_object_mut().unwrap().remove("required");
    }
    let mock = mock_server(status_routes(old.to_string()));
    let p = TempProject::remote("status-remote-old", &mock.base, "backend");
    let old_json = p.run(&["status", "--change", "demo", "--json"]);
    assert!(old_json.status.success(), "remote stderr: {}", stderr_of(&old_json));
    let parsed: serde_json::Value = serde_json::from_str(stdout_of(&old_json).trim()).expect("stdout is JSON");
    assert_eq!(parsed, old, "an older server's artifacts carry no required key");
}

#[test]
fn status_json_of_a_change_that_does_not_exist_fails_with_no_json() {
    // spec verb-contract「status 標示必要的文件」Scenario「變更不存在」：exit code 非零、
    // 訊息與變更前相同、stdout 沒有 JSON。
    let fs = show_fs_project("status-ghost-fs");
    let out = fs.run(&["status", "--change", "ghost", "--json"]);
    assert!(!out.status.success(), "a change that does not exist fails");
    assert_eq!(stdout_of(&out), "", "stdout carries no JSON");
    assert!(stderr_of(&out).contains("Change 'ghost' not found."), "stderr: {}", stderr_of(&out));
}

#[test]
fn remote_show_spec_matches_fs_output_byte_for_byte() {
    let fs = TempProject::fs("show-spec-fs");
    fs.write("speclink/specs/user-auth/spec.md", SHOW_SPEC_DOC);
    let fs_human = fs.run(&["show", "user-auth"]);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    let fs_json = fs.run(&["show", "user-auth", "--json"]);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));

    let mock = mock_server(vec![
        (
            "GET",
            "/specs",
            200,
            r#"{"specs":[{"id":"user-auth","path":"specs/user-auth/spec.md"}]}"#.into(),
        ),
        (
            "GET",
            "/specs/user-auth/document",
            200,
            serde_json::json!({ "content": SHOW_SPEC_DOC }).to_string(),
        ),
    ]);
    let p = TempProject::remote("show-spec-remote", &mock.base, "backend");

    let remote_human = p.run(&["show", "user-auth"]);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));
    assert_eq!(stdout_of(&remote_human), stdout_of(&fs_human), "human output parity");

    let remote_json = p.run(&["show", "user-auth", "--json"]);
    assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));
    assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "--json output parity");
}

// --- validate --specs：規格內容由既有讀取端點取得、本地跑同一驗證器（design D4）---

/// 殘留佔位（warning）與缺 Purpose 區段（error）各一份，覆蓋兩種嚴重度。
const PARITY_SPEC_TBD: &str = "# alpha Specification\n\n## Purpose\n\nTBD - created by archiving change 'old'. Update Purpose after archive.\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n";
const PARITY_SPEC_BARE: &str =
    "# beta Specification\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n";

#[test]
fn remote_validate_specs_matches_fs_output_byte_for_byte() {
    let fs = TempProject::fs("validate-specs-fs");
    fs.write("speclink/specs/alpha/spec.md", PARITY_SPEC_TBD);
    fs.write("speclink/specs/beta/spec.md", PARITY_SPEC_BARE);
    let fs_human = fs.run(&["validate", "--specs"]);
    let fs_json = fs.run(&["validate", "--specs", "--json"]);
    assert!(!fs_human.status.success(), "缺 Purpose 的規格使 fs 模式非零收尾");

    let mock = mock_server(vec![
        (
            "GET",
            "/specs",
            200,
            r#"{"specs":[{"id":"beta","path":"specs/beta/spec.md"},{"id":"alpha","path":"specs/alpha/spec.md"}]}"#.into(),
        ),
        (
            "GET",
            "/specs/alpha/document",
            200,
            serde_json::json!({ "content": PARITY_SPEC_TBD }).to_string(),
        ),
        (
            "GET",
            "/specs/beta/document",
            200,
            serde_json::json!({ "content": PARITY_SPEC_BARE }).to_string(),
        ),
    ]);
    let p = TempProject::remote("validate-specs-remote", &mock.base, "backend");

    let remote_human = p.run(&["validate", "--specs"]);
    assert_eq!(stdout_of(&remote_human), stdout_of(&fs_human), "human output parity");
    assert_eq!(
        remote_human.status.success(),
        fs_human.status.success(),
        "exit code parity: {}",
        stderr_of(&remote_human)
    );
    let remote_json = p.run(&["validate", "--specs", "--json"]);
    assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "--json output parity");

    // 讀取走既有的規格端點，沒有新開 server 端驗證端點。
    mock.find("GET", "/specs");
    mock.find("GET", "/specs/alpha/document");
    assert!(
        !p.dir.join("speclink").exists(),
        "the remote run never created or read a local store"
    );
}

#[test]
fn remote_show_missing_item_is_a_semantic_error_with_engine_wording() {
    let mock = mock_server(vec![
        ("GET", "/specs", 200, r#"{"specs":[]}"#.into()),
        (
            "GET",
            "/changes/ghost",
            404,
            r#"{"status":404,"reason":"not_found","message":"Change 'ghost' not found."}"#.into(),
        ),
    ]);
    let p = TempProject::remote("show-missing", &mock.base, "backend");

    let out = p.run(&["show", "ghost"]);
    assert!(!out.status.success(), "a missing item must exit non-zero");
    assert!(
        stderr_of(&out).contains("Item 'ghost' not found as a change or spec."),
        "the engine's frozen wording: {}",
        stderr_of(&out)
    );

    let out = p.run(&["show", "ghost", "--item-type", "change"]);
    assert!(!out.status.success());
    assert!(
        stderr_of(&out).contains("Change 'ghost' not found."),
        "typed lookup names the type: {}",
        stderr_of(&out)
    );

    let out = p.run(&["show", "ghost", "--item-type", "spec"]);
    assert!(!out.status.success());
    assert!(
        stderr_of(&out).contains("Spec 'ghost' not found."),
        "typed lookup names the type: {}",
        stderr_of(&out)
    );
}

// --- show 讀取已封存的變更（show-task-counts-and-archived）---

const ARCHIVED_META: &str = "schema: spec-driven\ncreated: 2026-11-01\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n\
reviewed_at: 2026-11-20\nreviewed_tasks_total: 2\nreviewed_rounds: 2\nreviewed_scope:\n  - path: src/a.rs\n    hash: 0f9c\n\
fields:\n  archive-reason: elsewhere\narchived_at: 2026-11-30T10:20:00+08:00\narchived_by: Ann <ann@example.com>\n";
const ARCHIVED_PROPOSAL: &str = "## Why\n\nA reason.\n";
const ARCHIVED_TASKS: &str = "- [x] 1.1 a\n- [x] 1.2 b\n";
const ARCHIVED_VERIFY: &str = "# Verify — add-demo\n\n## Round 1\n\n**Scope**: src/a.rs\n";

/// add-demo archived as 2026-11-30-add-demo: a stamped review, an open verify
/// ticket, a free field and a delta spec.
fn archived_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    let dir = "speclink/changes/archive/2026-11-30-add-demo";
    p.write(&format!("{dir}/.meta.yaml"), ARCHIVED_META);
    p.write(&format!("{dir}/proposal.md"), ARCHIVED_PROPOSAL);
    p.write(&format!("{dir}/tasks.md"), ARCHIVED_TASKS);
    p.write(&format!("{dir}/verify.md"), ARCHIVED_VERIFY);
    p.write(&format!("{dir}/specs/auth/spec.md"), "## ADDED Requirements\n");
    p
}

/// The same archived change on the wire: no active change and no spec of the
/// name, the archived read, and its documents.
fn archived_routes(name: &'static str) -> Vec<(&'static str, &'static str, u16, String)> {
    let archived = serde_json::json!({
        "name": "add-demo",
        "archivedAs": "2026-11-30-add-demo",
        "archivedAt": "2026-11-30T10:20:00+08:00",
        "archivedBy": "Ann <ann@example.com>",
        "schemaName": "spec-driven",
        "created": "2026-11-01",
        "fromDiscussions": ["two"],
        "deltaCapabilities": ["auth"],
        "review": { "state": "stamped", "stampedAt": "2026-11-20", "rounds": 2, "tasksTotal": 2,
            "scope": [{ "path": "src/a.rs", "hash": "0f9c" }] },
        "verify": { "state": "notPassed", "rounds": 1 },
        "fields": { "archive-reason": "elsewhere" },
        "createdBy": "Ann <ann@example.com>",
    });
    let not_found = r#"{"status":404,"reason":"not_found","message":"Change not found."}"#;
    let (change, archived_path) = match name {
        "add-demo" => ("/changes/add-demo", "/archived/add-demo"),
        _ => ("/changes/2026-11-30-add-demo", "/archived/2026-11-30-add-demo"),
    };
    vec![
        ("GET", "/specs", 200, r#"{"specs":[]}"#.into()),
        ("GET", change, 404, not_found.into()),
        ("GET", archived_path, 200, archived.to_string()),
        (
            "GET",
            "/archived/2026-11-30-add-demo/artifacts/proposal.md",
            200,
            serde_json::json!({ "content": ARCHIVED_PROPOSAL }).to_string(),
        ),
        (
            "GET",
            "/archived/2026-11-30-add-demo/artifacts/tasks.md",
            200,
            serde_json::json!({ "content": ARCHIVED_TASKS }).to_string(),
        ),
    ]
}

#[test]
fn remote_show_of_an_archived_change_matches_fs_output_byte_for_byte() {
    let fs = archived_fs_project("show-archived-fs");
    for name in ["add-demo", "2026-11-30-add-demo"] {
        let mock = mock_server(archived_routes(name));
        let p = TempProject::remote(&format!("show-archived-remote-{name}"), &mock.base, "backend");
        for args in [vec!["show", name], vec!["show", name, "--json"], vec!["show", name, "--json", "--detail"]] {
            let local = fs.run(&args);
            assert!(local.status.success(), "fs {args:?}: {}", stderr_of(&local));
            let remote = p.run(&args);
            assert!(remote.status.success(), "remote {args:?}: {}", stderr_of(&remote));
            assert_eq!(stdout_of(&remote), stdout_of(&local), "{args:?}");
        }
        let shown: serde_json::Value = serde_json::from_str(stdout_of(&p.run(&["show", name, "--json"])).trim()).unwrap();
        assert_eq!(shown["archivedAs"], "2026-11-30-add-demo", "{name}");
        assert_eq!((shown["completedTasks"].clone(), shown["totalTasks"].clone()), (serde_json::json!(2), serde_json::json!(2)));
        assert_eq!(shown["verify"], serde_json::json!({ "state": "notPassed" }));
        assert!(shown.get("stage").is_none(), "{shown}");
        mock.find("GET", &format!("/archived/{name}"));
    }
}

#[test]
fn remote_show_of_an_archived_name_against_a_server_without_the_read_is_not_found() {
    // spec Scenario「舊版 Server 沒有讀取端點」：訊息與變更前相同。
    let not_found = r#"{"status":404,"reason":"not_found","message":"Change not found."}"#;
    let mock = mock_server(vec![
        ("GET", "/specs", 200, r#"{"specs":[]}"#.into()),
        ("GET", "/changes/2026-11-30-add-demo", 404, not_found.into()),
    ]);
    let p = TempProject::remote("show-archived-old-server", &mock.base, "backend");
    let out = p.run(&["show", "2026-11-30-add-demo", "--json"]);
    assert!(!out.status.success());
    assert!(stdout_of(&out).is_empty(), "{}", stdout_of(&out));
    assert!(
        stderr_of(&out).contains("Item '2026-11-30-add-demo' not found as a change or spec."),
        "{}",
        stderr_of(&out)
    );
    let out = p.run(&["show", "2026-11-30-add-demo", "--item-type", "change"]);
    assert!(stderr_of(&out).contains("Change '2026-11-30-add-demo' not found."), "{}", stderr_of(&out));
    // It asked the new path, and the server's 404 was the answer.
    mock.find("GET", "/archived/2026-11-30-add-demo");
}

// --- list：人眼渲染兩模式同形（invalid 標記一度只在 fs 側渲染）---

const LIST_GOOD_META: &str = "schema: spec-driven\ncreated: 2026-07-01\n";
const LIST_BAD_META: &str = ": : :\n\t bad yaml [unclosed\n";
const LIST_PROPOSAL: &str = "## Why\n\nDemo.\n";
const LIST_TASKS: &str = "- [ ] 1.1 Do the thing\n";

/// 一份含壞 metadata 的 fs 沙盒，與 list_routes 的 wire payload 同內容。
fn list_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    for (name, meta) in [("good-change", LIST_GOOD_META), ("broken-change", LIST_BAD_META)] {
        p.write(&format!("speclink/changes/{name}/.meta.yaml"), meta);
        p.write(&format!("speclink/changes/{name}/proposal.md"), LIST_PROPOSAL);
        p.write(&format!("speclink/changes/{name}/tasks.md"), LIST_TASKS);
    }
    p
}

/// server 依 fs 的 name 排序回傳，兩模式因此逐行對得上。
fn list_routes() -> Vec<(&'static str, &'static str, u16, String)> {
    vec![(
        "GET",
        "/changes",
        200,
        serde_json::json!({
            "changes": [
                {
                    "name": "broken-change",
                    "status": "in-progress",
                    "summary": "Demo.",
                    "completedTasks": 0,
                    "totalTasks": 1,
                    "metaError": "did not find expected key, while parsing a block mapping",
                },
                {
                    "name": "good-change",
                    "status": "in-progress",
                    "summary": "Demo.",
                    "completedTasks": 0,
                    "totalTasks": 1,
                },
            ]
        })
        .to_string(),
    )]
}

#[test]
fn remote_list_matches_fs_output_byte_for_byte_including_the_invalid_marker() {
    // wire 一直帶著 metaError，只有 fs 側渲染 `(invalid .meta.yaml)`——
    // 同一份事實兩種輸出，正是渲染寫兩份養出來的漂移。
    let fs = list_fs_project("list-fs");
    let args = ["list", "--sort", "name", "--no-color"];
    let fs_human = fs.run(&args);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));

    let mock = mock_server(list_routes());
    let p = TempProject::remote("list-remote", &mock.base, "backend");
    let remote_human = p.run(&args);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));

    assert_eq!(
        stdout_of(&remote_human),
        stdout_of(&fs_human),
        "human output is byte-identical to fs mode, invalid marker included"
    );
    assert!(
        !p.dir.join("speclink").exists(),
        "the remote run never created or read a local store"
    );
}

// --- list --json --detail：關卡、認領、分支與落地兩模式同鍵同值（verb-output-for-embedded D2）---

const DETAIL_KEYS: [&str; 7] = ["review", "verify", "claimed", "branch", "landed", "createdBy", "fromDiscussions"];
/// The keys change-and-discussion-list-fields and design-open-questions-count
/// add to the detailed list.
const LIST_FIELD_KEYS: [&str; 6] = ["whyExcerpt", "stage", "startedAt", "createdById", "readyAt", "openQuestions"];
const DETAIL_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const DETAIL_META: &str = "schema: spec-driven\ncreated: 2026-07-01\nreviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 1\nreviewed_scope:\n  - path: src/lib.rs\n    hash: 0f9c\nbranch: speclink/recorded\nlanded_commit: 0123456789abcdef0123456789abcdef01234567\nlanded_at: 2026-11-18T11:00:00+00:00\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n";

/// 兩個變更的 fs 沙盒：`plain` 什麼記錄都沒有；`recorded` 的審查已蓋章、驗證有未結
/// 的工單、記下分支、已落地。
fn detail_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    for (name, meta) in [("plain", LIST_GOOD_META), ("recorded", DETAIL_META)] {
        p.write(&format!("speclink/changes/{name}/.meta.yaml"), meta);
        p.write(&format!("speclink/changes/{name}/proposal.md"), LIST_PROPOSAL);
        p.write(&format!("speclink/changes/{name}/tasks.md"), LIST_TASKS);
    }
    p.write(
        "speclink/changes/recorded/verify.md",
        "# Verify — recorded\n\n## Round 1\n\n**Scope**: src/lib.rs\n",
    );
    p
}

/// server 對 `detail_fs_project` 的清單回應：每一項的既有欄位取自 fs 的
/// `list --json`（兩邊因此是同一份資料，含 modifiedAt），再加上 server 在清單裡
/// 補的欄位——每個變更都有兩個關卡物件，分支與落地有記錄才有。
fn detail_wire_changes(fs: &TempProject) -> String {
    let out = fs.run(&["list", "--json", "--sort", "name"]);
    assert!(out.status.success(), "fs stderr: {}", stderr_of(&out));
    let mut listed: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("fs list json");
    for item in listed["changes"].as_array_mut().expect("changes") {
        let extras = match item["name"].as_str() {
            Some("recorded") => serde_json::json!({
                "review": {
                    "state": "stamped",
                    "stampedAt": "2026-08-01",
                    "stampedBy": "Rev <r@example.com>",
                    "stampedWith": "claude",
                    "rounds": 0,
                    "tasksTotal": 1,
                },
                "verify": { "state": "inProgress", "rounds": 1 },
                "branch": "speclink/recorded",
                "landedCommit": DETAIL_COMMIT,
                "createdBy": "Ann <ann@example.com>",
                "fromDiscussions": ["two"],
            }),
            _ => serde_json::json!({ "review": { "state": "none" }, "verify": { "state": "none" } }),
        };
        item.as_object_mut().unwrap().extend(extras.as_object().unwrap().clone());
        // change-and-discussion-list-fields: the stage and the Why line of both.
        item["stage"] = serde_json::json!("proposed");
        item["whyExcerpt"] = serde_json::json!("Demo.");
    }
    listed.to_string()
}

fn changes_of(out: &Output) -> Vec<serde_json::Value> {
    let listed: serde_json::Value = serde_json::from_str(&stdout_of(out)).expect("list json");
    listed["changes"].as_array().expect("changes").clone()
}

fn detail_keys_of(item: &serde_json::Value) -> Vec<&'static str> {
    DETAIL_KEYS.into_iter().filter(|key| item.get(key).is_some()).collect()
}

#[test]
fn remote_list_detail_matches_fs_mode_key_for_key() {
    // spec verb-contract「清單的詳細輸出」Scenario「三種執行方式輸出相同」的 CLI 兩模式。
    let fs = detail_fs_project("list-detail-fs");
    let mock = mock_server(vec![("GET", "/changes", 200, detail_wire_changes(&fs))]);
    let p = TempProject::remote("list-detail-remote", &mock.base, "backend");

    let args = ["list", "--json", "--detail", "--sort", "name"];
    let fs_out = fs.run(&args);
    assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
    let remote_out = p.run(&args);
    assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));

    let (fs_changes, remote_changes) = (changes_of(&fs_out), changes_of(&remote_out));
    assert_eq!(remote_changes, fs_changes, "the same keys and values in both modes");
    assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "and the same bytes");

    // The records are there (fs is the reference), and only for the change that has them.
    let (plain, recorded) = (&fs_changes[0], &fs_changes[1]);
    assert_eq!(detail_keys_of(plain), Vec::<&str>::new(), "{plain}");
    assert_eq!(
        detail_keys_of(recorded),
        ["review", "verify", "branch", "landed", "createdBy", "fromDiscussions"],
        "{recorded}"
    );
    assert_eq!(recorded["createdBy"], "Ann <ann@example.com>");
    assert_eq!(recorded["fromDiscussions"], serde_json::json!(["two"]));
    assert_eq!(recorded["review"]["state"], "stamped");
    assert_eq!(recorded["review"]["stampedAt"], "2026-08-01");
    assert_eq!(recorded["review"]["tasksTotal"], 1);
    assert_eq!(recorded["verify"], serde_json::json!({ "state": "inProgress", "rounds": 1 }));
    assert_eq!(recorded["branch"], "speclink/recorded");
    assert_eq!(recorded["landed"], serde_json::json!({ "commit": DETAIL_COMMIT }));

    // One list request, and no request for a single change.
    let caps = mock.captured.lock().unwrap().clone();
    let change_requests: Vec<&Captured> = caps.iter().filter(|c| c.path.contains("/changes")).collect();
    assert_eq!(change_requests.len(), 1, "{change_requests:?}");
    assert!(change_requests[0].path.ends_with("/changes"), "{change_requests:?}");
}

#[test]
fn remote_list_detail_without_the_servers_rounds_prints_the_state_alone() {
    // verb-contract「清單的詳細輸出」Scenario「舊版 Server 沒有回報進行中的輪數」。
    let fs = detail_fs_project("list-detail-no-rounds-fs");
    let mut wire: serde_json::Value = serde_json::from_str(&detail_wire_changes(&fs)).unwrap();
    for item in wire["changes"].as_array_mut().unwrap() {
        if let Some(verify) = item["verify"].as_object_mut() {
            verify.remove("rounds");
        }
    }
    let mock = mock_server(vec![("GET", "/changes", 200, wire.to_string())]);
    let p = TempProject::remote("list-detail-no-rounds-remote", &mock.base, "backend");
    let out = p.run(&["list", "--json", "--detail", "--sort", "name"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(changes_of(&out)[1]["verify"], serde_json::json!({ "state": "inProgress" }));
}

#[test]
fn list_json_without_detail_is_unchanged_in_both_modes() {
    // Scenario「不帶 --detail 時輸出不變」：server 的回應帶著關卡、分支與落地，
    // 輸出仍然沒有任何一個新鍵，兩模式逐位元相同。
    let fs = detail_fs_project("list-plain-fs");
    let mock = mock_server(vec![("GET", "/changes", 200, detail_wire_changes(&fs))]);
    let p = TempProject::remote("list-plain-remote", &mock.base, "backend");

    let args = ["list", "--json", "--sort", "name"];
    let fs_out = fs.run(&args);
    let remote_out = p.run(&args);
    assert!(fs_out.status.success() && remote_out.status.success(), "{}{}", stderr_of(&fs_out), stderr_of(&remote_out));
    assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out));
    for item in changes_of(&fs_out) {
        assert_eq!(detail_keys_of(&item), Vec::<&str>::new(), "{item}");
        let mut keys: Vec<&str> = item.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["completedTasks", "created", "modifiedAt", "name", "status", "summary", "totalTasks"]);
    }
}

#[test]
fn remote_list_detail_prints_the_claim_of_a_claimed_change() {
    // 認領只在遠端專案有：claimedBy／claimedById／claimedAt 組成 claimed。
    let item = |name: &str, extras: serde_json::Value| {
        let mut item = serde_json::json!({
            "name": name, "status": "in-progress", "summary": "Demo.", "completedTasks": 0, "totalTasks": 1,
        });
        item.as_object_mut().unwrap().extend(extras.as_object().unwrap().clone());
        item
    };
    let body = serde_json::json!({
        "changes": [
            item("held", serde_json::json!({
                "claimedBy": "Alice", "claimedById": "u_1", "claimedAt": "2026-11-18T10:00:00+00:00",
            })),
            // An older server names the holder only.
            item("held-by-name", serde_json::json!({ "claimedBy": "Alice <a@example.com>" })),
            // No holder name is no claim, whatever else came.
            item("unheld", serde_json::json!({ "claimedById": "u_1", "claimedAt": "2026-11-18T10:00:00+00:00" })),
        ]
    })
    .to_string();
    let mock = mock_server(vec![("GET", "/changes", 200, body)]);
    let p = TempProject::remote("list-detail-claimed", &mock.base, "backend");

    let out = p.run(&["list", "--json", "--detail"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let changes = changes_of(&out);
    assert_eq!(
        changes[0]["claimed"],
        serde_json::json!({ "by": "Alice", "byId": "u_1", "at": "2026-11-18T10:00:00+00:00" })
    );
    assert_eq!(changes[1]["claimed"], serde_json::json!({ "by": "Alice <a@example.com>" }));
    assert_eq!(detail_keys_of(&changes[2]), Vec::<&str>::new(), "{}", changes[2]);

    let plain = p.run(&["list", "--json"]);
    assert!(plain.status.success(), "stderr: {}", stderr_of(&plain));
    for item in changes_of(&plain) {
        assert_eq!(detail_keys_of(&item), Vec::<&str>::new(), "{item}");
    }
}

#[test]
fn remote_list_detail_against_an_old_server_succeeds_with_no_new_key() {
    // Scenario「連到舊版 Server 時不失敗」：回應沒有關卡、分支與落地欄位。
    let mock = mock_server(list_routes());
    let p = TempProject::remote("list-detail-old-server", &mock.base, "backend");
    let detailed = p.run(&["list", "--json", "--detail", "--sort", "name"]);
    assert!(detailed.status.success(), "stderr: {}", stderr_of(&detailed));
    for item in changes_of(&detailed) {
        assert_eq!(detail_keys_of(&item), Vec::<&str>::new(), "{item}");
        // verb-contract Scenario「連到舊版 Server 時鍵缺席」。
        for key in LIST_FIELD_KEYS {
            assert!(item.get(key).is_none(), "{key}: {item}");
        }
    }
    let plain = p.run(&["list", "--json", "--sort", "name"]);
    assert_eq!(stdout_of(&detailed), stdout_of(&plain));
}

// --- the open questions of the design (design-open-questions-count) ---

const OQ_DESIGN: &str = "## Context\n\n設計內容。\n\n## Open Questions\n\n- 匯出要不要分頁？\n- 權限跟誰走？\n";

/// `show_fs_project` whose design leaves two questions open.
fn open_questions_fs_project(tag: &str) -> TempProject {
    let p = show_fs_project(tag);
    p.write("speclink/changes/demo/design.md", OQ_DESIGN);
    p
}

/// `show_change_routes` with the design of `open_questions_fs_project`, and a
/// change list that is fs mode's detailed list (its keys are the wire's keys
/// here): with `openQuestions`, or without it as an older server answers.
fn open_questions_routes(fs: &TempProject, server_counts: bool) -> Vec<(&'static str, &'static str, u16, String)> {
    let out = fs.run(&["list", "--json", "--detail"]);
    assert!(out.status.success(), "fs stderr: {}", stderr_of(&out));
    let mut listed: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("fs list json");
    if !server_counts {
        for item in listed["changes"].as_array_mut().expect("changes") {
            item.as_object_mut().unwrap().remove("openQuestions");
        }
    }
    let mut routes = show_change_routes();
    for (_, path, _, answer) in routes.iter_mut() {
        match *path {
            "/changes" => *answer = listed.to_string(),
            "/changes/demo/artifacts/design" => {
                *answer = serde_json::json!({ "artifact": "design", "content": OQ_DESIGN, "version": 1 }).to_string()
            }
            _ => {}
        }
    }
    routes
}

#[test]
fn local_and_remote_list_detail_and_show_give_the_same_open_questions() {
    // spec verb-contract Scenario「三種執行方式輸出相同」的 CLI 兩模式。
    let fs = open_questions_fs_project("oq-fs");
    let mock = mock_server(open_questions_routes(&fs, true));
    let p = TempProject::remote("oq-remote", &mock.base, "backend");
    for args in [&["list", "--json", "--detail"][..], &["show", "demo", "--json"]] {
        let (fs_out, remote_out) = (fs.run(args), p.run(args));
        assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
        assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "{args:?}: the same bytes in both modes");
    }
    assert_eq!(changes_of(&p.run(&["list", "--json", "--detail"]))[0]["openQuestions"], 2);
    let shown: serde_json::Value = serde_json::from_str(&stdout_of(&p.run(&["show", "demo", "--json"]))).unwrap();
    assert_eq!(shown["openQuestions"], 2);

    // Without --detail the key stays out, also when the server sends it.
    let (fs_plain, remote_plain) = (fs.run(&["list", "--json"]), p.run(&["list", "--json"]));
    assert!(remote_plain.status.success(), "remote stderr: {}", stderr_of(&remote_plain));
    assert_eq!(stdout_of(&remote_plain), stdout_of(&fs_plain), "the plain list: the same bytes in both modes");
    for item in changes_of(&remote_plain) {
        assert!(item.get("openQuestions").is_none(), "{item}");
    }
}

#[test]
fn remote_list_detail_offline_or_with_a_dead_key_fails_as_the_plain_list_does() {
    // spec verb-contract Scenario「找不到變更、離線與認證失效」與 client-protocol
    // Scenario「舊 Server、離線與認證失效」：`--detail` 的失敗和不帶它時相同。
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // the listener is dropped: the port now refuses connections
    let offline = TempProject::remote(
        "oq-offline",
        &format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo"),
        "backend",
    );
    let mock = mock_server(vec![(
        "GET",
        "/changes",
        401,
        r#"{"status":401,"reason":"unauthenticated","message":"token expired"}"#.into(),
    )]);
    let dead_key = TempProject::remote("oq-dead-key", &mock.base, "backend");
    for p in [&offline, &dead_key] {
        let detailed = p.run(&["list", "--json", "--detail"]);
        let plain = p.run(&["list", "--json"]);
        assert!(!detailed.status.success());
        assert_eq!(detailed.status.code(), plain.status.code());
        assert_eq!(stderr_of(&detailed), stderr_of(&plain));
        assert!(!stderr_of(&detailed).is_empty());
        assert!(detailed.stdout.is_empty(), "no output: {}", stdout_of(&detailed));
    }
}

#[test]
fn remote_list_without_the_servers_open_questions_leaves_the_key_out_and_show_still_counts() {
    // spec verb-contract Scenario「連到舊版 Server」。
    let fs = open_questions_fs_project("oq-old-fs");
    let mock = mock_server(open_questions_routes(&fs, false));
    let p = TempProject::remote("oq-old-remote", &mock.base, "backend");
    let listed = p.run(&["list", "--json", "--detail"]);
    assert!(listed.status.success(), "stderr: {}", stderr_of(&listed));
    let item = &changes_of(&listed)[0];
    assert!(item.get("openQuestions").is_none(), "{item}");
    assert_eq!(item["whyExcerpt"], "看板搜尋列需要入口。", "the other keys are there: {item}");
    let shown = p.run(&["show", "demo", "--json"]);
    assert!(shown.status.success(), "stderr: {}", stderr_of(&shown));
    let shown: serde_json::Value = serde_json::from_str(&stdout_of(&shown)).unwrap();
    assert_eq!(shown["openQuestions"], 2, "show counts from the design it reads");
}

#[test]
fn remote_list_archived_against_an_old_server_gives_no_delta_capabilities() {
    // verb-contract「已封存變更的清單」Scenario「連到舊版 Server 時不失敗」：項目沒有
    // `deltaCapabilities`（也沒有兩個結局）的回應照樣組出輸出，順序是帶日期的名稱由大到小。
    let archived = r#"{"archived":[{"datedName":"2026-11-10-old-one","date":"2026-11-10","name":"old-one","specCount":0,"fromDiscussions":[]},{"datedName":"2026-11-22-add-two","date":"2026-11-22","name":"add-two","tasksTotal":3,"tasksDone":3,"specCount":1,"createdBy":"Ann","fromDiscussions":["two"],"reviewOutcome":"stamped","verifyOutcome":"notPassed"}]}"#;
    let mock = mock_server(vec![("GET", "/archived", 200, archived.to_string())]);
    let p = TempProject::remote("list-archived-old-server", &mock.base, "backend");
    let out = p.run(&["list", "--archived", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let list: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        list,
        serde_json::json!({ "archived": [
            {
                "datedName": "2026-11-22-add-two", "date": "2026-11-22", "name": "add-two",
                "reviewOutcome": "stamped", "verifyOutcome": "notPassed", "tasksTotal": 3, "tasksDone": 3,
                "createdBy": "Ann", "fromDiscussions": ["two"],
            },
            {
                "datedName": "2026-11-10-old-one", "date": "2026-11-10", "name": "old-one",
                "reviewOutcome": "none", "verifyOutcome": "none",
            },
        ] })
    );
    let calls = mock.captured.lock().unwrap();
    assert_eq!(
        calls.iter().filter(|c| c.path.contains("/archived")).count(),
        1,
        "one request for the whole list: {calls:?}"
    );
    // verb-contract「已封存變更清單的說明那一行」Scenario「連到舊版 Server 時鍵不出現」。
    for item in list["archived"].as_array().unwrap() {
        assert!(item.get("whyExcerpt").is_none(), "{item}");
    }
}

const ARCHIVED_WHY: &str = "看板搜尋列缺席，跨卡找東西只能逐欄翻。";

#[test]
fn list_archived_gives_the_same_why_excerpt_in_both_modes() {
    // verb-contract「已封存變更清單的說明那一行」Scenario「三種執行方式輸出相同」的本機與遠端兩種：
    // 一個提案有 Why 內容的已封存變更，一個沒有提案的。
    use crate::remote_read_verbs::{json_of, pair};
    let proposal = format!("## Why\n\n{ARCHIVED_WHY}\n\n## What Changes\n\n- 加搜尋列。\n");
    let p = pair(
        "list-archived-why",
        &[
            ("archive/changes/2026-11-22-add-two/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-01\n"),
            ("archive/changes/2026-11-22-add-two/proposal.md", &proposal),
            ("archive/changes/2026-11-10-old-one/.meta.yaml", "schema: spec-driven\n"),
        ],
    );
    let args = ["list", "--archived", "--json"];
    let (fs, remote) = (p.fs.run(&args), p.remote.run(&args));
    assert!(fs.status.success() && remote.status.success(), "{}{}", stderr_of(&fs), stderr_of(&remote));
    let (fs, remote) = (json_of(&fs), json_of(&remote));
    assert_eq!(remote["archived"], fs["archived"]);
    assert_eq!(fs["archived"][0]["datedName"], "2026-11-22-add-two");
    assert_eq!(fs["archived"][0]["whyExcerpt"].as_str(), Some(ARCHIVED_WHY), "{fs}");
    assert!(fs["archived"][1].get("whyExcerpt").is_none(), "an item with no proposal has no key: {fs}");
}

#[test]
fn remote_list_archived_prints_the_why_excerpt_of_the_one_response() {
    // 連到遠端的 CLI 以既有的已封存清單回應取得 `whyExcerpt`，不對每個變更另外發請求。
    let archived = format!(
        r#"{{"archived":[{{"datedName":"2026-11-22-add-two","date":"2026-11-22","name":"add-two","specCount":0,"fromDiscussions":[],"reviewOutcome":"none","verifyOutcome":"none","whyExcerpt":"{ARCHIVED_WHY}"}},{{"datedName":"2026-11-10-old-one","date":"2026-11-10","name":"old-one","specCount":0,"fromDiscussions":[],"reviewOutcome":"none","verifyOutcome":"none"}}]}}"#
    );
    let mock = mock_server(vec![("GET", "/archived", 200, archived)]);
    let p = TempProject::remote("list-archived-why-one-request", &mock.base, "backend");
    let out = p.run(&["list", "--archived", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let list: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        list,
        serde_json::json!({ "archived": [
            {
                "datedName": "2026-11-22-add-two", "date": "2026-11-22", "name": "add-two",
                "reviewOutcome": "none", "verifyOutcome": "none", "whyExcerpt": ARCHIVED_WHY,
            },
            {
                "datedName": "2026-11-10-old-one", "date": "2026-11-10", "name": "old-one",
                "reviewOutcome": "none", "verifyOutcome": "none",
            },
        ] })
    );
    let calls = mock.captured.lock().unwrap();
    assert_eq!(
        calls.iter().filter(|c| c.path.contains("/archived")).count(),
        1,
        "one request for the whole list, none for a proposal: {calls:?}"
    );
}

#[test]
fn remote_list_archived_offline_fails_as_the_plain_list_does() {
    // verb-contract「已封存變更清單的說明那一行」Scenario「離線時與之前相同地失敗」。
    // The same check as `remote_list_archived_offline_fails_as_list_does` in
    // remote_read_verbs.rs, which is older than the `whyExcerpt` key: this one
    // keeps the scenario beside the other archived-list parity tests.
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // the listener is dropped: the port now refuses connections
    let url = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let p = TempProject::remote("list-archived-offline", &url, "backend");
    let archived = p.run(&["list", "--archived", "--json"]);
    let plain = p.run(&["list", "--json"]);
    assert!(!archived.status.success());
    assert_eq!(archived.status.code(), plain.status.code());
    assert_eq!(stderr_of(&archived), stderr_of(&plain));
    assert!(archived.stdout.is_empty(), "no output: {}", stdout_of(&archived));
}

#[test]
fn remote_list_detail_gives_no_key_for_a_change_with_corrupt_metadata() {
    // Scenario「metadata 損壞的變更不帶新鍵」在遠端：Server 是外部邊界，回應就算同時
    // 帶著 metaError 與關卡、認領、分支、落地欄位與待決問題數，CLI 也不輸出任何一個新鍵。
    let body = serde_json::json!({
        "changes": [{
            "name": "broken-change",
            "status": "in-progress",
            "summary": "Demo.",
            "completedTasks": 0,
            "totalTasks": 1,
            "metaError": "did not find expected key, while parsing a block mapping",
            "review": { "state": "inProgress" },
            "verify": { "state": "stamped", "stampedAt": "2026-08-01", "rounds": 1, "tasksTotal": 1 },
            "claimedBy": "Alice",
            "branch": "speclink/broken-change",
            "landedCommit": DETAIL_COMMIT,
            "openQuestions": 2,
        }]
    })
    .to_string();
    let mock = mock_server(vec![("GET", "/changes", 200, body)]);
    let p = TempProject::remote("list-detail-broken-meta", &mock.base, "backend");

    let out = p.run(&["list", "--json", "--detail"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let changes = changes_of(&out);
    assert_eq!(changes.len(), 1);
    assert!(changes[0].get("metaError").is_some(), "{}", changes[0]);
    assert_eq!(detail_keys_of(&changes[0]), Vec::<&str>::new(), "{}", changes[0]);
    assert!(changes[0].get("openQuestions").is_none(), "{}", changes[0]);
}

#[test]
fn list_detail_without_json_is_a_usage_error_in_both_modes() {
    // Scenario「--detail 不帶 --json 被拒絕」。
    let fs = detail_fs_project("list-detail-usage-fs");
    let mock = mock_server(list_routes());
    let remote = TempProject::remote("list-detail-usage-remote", &mock.base, "backend");
    for p in [&fs, &remote] {
        let alone = p.run(&["list", "--detail"]);
        assert!(!alone.status.success());
        assert_eq!(stdout_of(&alone), "", "no list on stdout");
        assert!(stderr_of(&alone).contains("--json"), "{}", stderr_of(&alone));
    }
    assert!(
        mock.captured.lock().unwrap().iter().all(|c| !c.path.ends_with("/changes")),
        "a refused argv asks the server for nothing"
    );
}

// --- list --specs --json --detail：正式規格的摘要鍵兩模式同鍵同值（spec-list-detail-fields D5）---

const SPEC_DETAIL_KEYS: [&str; 4] = ["purposeExcerpt", "requirementCount", "lastChange", "lastChangeDate"];
const SPEC_LIST_AUTH: &str = "# auth\n\n## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\nIt SHALL work.\n\n<!-- @trace\nsource: add-login\nupdated: 2026-08-22\n-->\n\n---\n### Requirement: 單一登入\n\nIt SHALL work.\n\n<!-- @trace\nsource: add-sso\nupdated: 2026-11-20T10:00:00+08:00\n-->\n";
const SPEC_LIST_SEARCH: &str = "# search\n\n## Requirements\n\n### Requirement: a\n\n### Requirement: b\n\n### Requirement: c\n";

fn spec_list_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write("speclink/specs/auth/spec.md", SPEC_LIST_AUTH);
    p.write("speclink/specs/search/spec.md", SPEC_LIST_SEARCH);
    p
}

/// What a server answers `GET /specs` with for `spec_list_fs_project`: the
/// summary fields of the engine's detailed list, and its own `path`.
const SPEC_LIST_WIRE: &str = r#"{"specs":[{"id":"auth","path":"specs/auth","purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":2,"lastChange":"add-sso","lastChangeDate":"2026-11-20"},{"id":"search","path":"specs/search","requirementCount":3}]}"#;
/// The same list from a server that does not have the summary fields.
const SPEC_LIST_OLD_WIRE: &str = r#"{"specs":[{"id":"auth","path":"specs/auth"},{"id":"search","path":"specs/search"}]}"#;

fn specs_of(out: &Output) -> Vec<serde_json::Value> {
    let listed: serde_json::Value = serde_json::from_str(&stdout_of(out)).expect("list json");
    assert!(listed.get("changes").is_none(), "--specs alone has no changes section");
    listed["specs"].as_array().expect("specs").clone()
}

/// An item with no `path`: the one key that differs between a local project
/// (its folder) and a server (the store's key).
fn without_path(mut item: serde_json::Value) -> serde_json::Value {
    item.as_object_mut().expect("an item").remove("path").expect("a path");
    item
}

fn spec_list_requests(mock: &MockServer) -> usize {
    mock.captured.lock().unwrap().iter().filter(|c| c.path.contains("/specs")).count()
}

#[test]
fn remote_spec_list_detail_matches_fs_mode_key_for_key() {
    // Scenario「三種執行方式輸出相同」：本機與連到 Server 的 `specs` 深度相等（`path` 除外）。
    let fs = spec_list_fs_project("spec-list-detail-fs");
    let mock = mock_server(vec![("GET", "/specs", 200, SPEC_LIST_WIRE.to_string())]);
    let p = TempProject::remote("spec-list-detail-remote", &mock.base, "backend");
    let args = ["list", "--specs", "--json", "--detail"];
    let (fs_out, remote_out) = (fs.run(&args), p.run(&args));
    assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
    assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));

    let fs_specs: Vec<_> = specs_of(&fs_out).into_iter().map(without_path).collect();
    let remote_specs: Vec<_> = specs_of(&remote_out).into_iter().map(without_path).collect();
    assert_eq!(remote_specs, fs_specs);
    assert_eq!(
        fs_specs,
        [
            serde_json::json!({
                "id": "auth",
                "lastChange": "add-sso",
                "lastChangeDate": "2026-11-20",
                "purposeExcerpt": "登入與工作階段的行為契約。",
                "requirementCount": 2,
            }),
            serde_json::json!({ "id": "search", "requirementCount": 3 }),
        ]
    );
    // The keys print in one order in both modes: alphabetical.
    let keys_in_order = |out: &Output| -> Vec<usize> {
        let text = stdout_of(out);
        ["\"id\"", "\"lastChange\"", "\"lastChangeDate\"", "\"path\"", "\"purposeExcerpt\"", "\"requirementCount\""]
            .map(|key| text.find(key).unwrap_or_else(|| panic!("{key} in {text}")))
            .to_vec()
    };
    for out in [&fs_out, &remote_out] {
        let at = keys_in_order(out);
        assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{}", stdout_of(out));
    }
    assert_eq!(spec_list_requests(&mock), 1, "one request for the spec list, none per spec");
}

#[test]
fn remote_spec_list_without_detail_has_only_the_id_and_the_path() {
    // 「連到遠端的 CLI 不帶 --detail 時 SHALL NOT 輸出這四個鍵」：Server 的回應帶著它們。
    let mock = mock_server(vec![("GET", "/specs", 200, SPEC_LIST_WIRE.to_string())]);
    let p = TempProject::remote("spec-list-plain-remote", &mock.base, "backend");
    let plain = p.run(&["list", "--specs", "--json"]);
    assert!(plain.status.success(), "stderr: {}", stderr_of(&plain));
    assert_eq!(
        specs_of(&plain),
        [
            serde_json::json!({ "id": "auth", "path": "specs/auth" }),
            serde_json::json!({ "id": "search", "path": "specs/search" }),
        ]
    );
    assert_eq!(spec_list_requests(&mock), 1);

    // The output is the one an older server's answer gives, byte for byte.
    let old = mock_server(vec![("GET", "/specs", 200, SPEC_LIST_OLD_WIRE.to_string())]);
    let before = TempProject::remote("spec-list-plain-old-remote", &old.base, "backend");
    for args in [&["list", "--specs", "--json"][..], &["list", "--specs", "--no-color"]] {
        let (new, old) = (p.run(args), before.run(args));
        assert!(new.status.success() && old.status.success(), "{args:?}: {}{}", stderr_of(&new), stderr_of(&old));
        assert_eq!(stdout_of(&new), stdout_of(&old), "{args:?}");
        assert!(stdout_of(&new).contains("auth"), "{args:?}: the list is there: {}", stdout_of(&new));
    }
}

#[test]
fn remote_spec_list_detail_against_an_old_server_succeeds_with_no_new_key() {
    // Scenario「連到舊版 Server 時不失敗」：回應的每一項只有 `id` 與 `path`。
    let mock = mock_server(vec![("GET", "/specs", 200, SPEC_LIST_OLD_WIRE.to_string())]);
    let p = TempProject::remote("spec-list-detail-old-server", &mock.base, "backend");
    let detailed = p.run(&["list", "--specs", "--json", "--detail"]);
    assert!(detailed.status.success(), "stderr: {}", stderr_of(&detailed));
    for item in specs_of(&detailed) {
        for key in SPEC_DETAIL_KEYS {
            assert!(item.get(key).is_none(), "{key}: {item}");
        }
    }
    assert_eq!(stdout_of(&detailed), stdout_of(&p.run(&["list", "--specs", "--json"])));
}

#[test]
fn remote_spec_list_detail_offline_fails_as_the_plain_spec_list_does() {
    // Scenario「離線時與不帶 --detail 相同地失敗」。
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // the listener is dropped: the port now refuses connections
    let url = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let p = TempProject::remote("spec-list-detail-offline", &url, "backend");
    let detailed = p.run(&["list", "--specs", "--json", "--detail"]);
    let plain = p.run(&["list", "--specs", "--json"]);
    assert!(!detailed.status.success());
    assert_eq!(detailed.status.code(), plain.status.code());
    assert_eq!(stderr_of(&detailed), stderr_of(&plain));
    assert_eq!(stdout_of(&detailed), stdout_of(&plain));
}

// --- discuss：全家的成功訊息兩模式同形（conclude 的重收清單曾只在 fs 側可見）---

const CONCLUSION: &str = "**Decision**: ship it\n";

/// 一份已轉出變更的討論——re-conclude 會把該變更打回重收。
fn conclude_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write(
        "speclink/discussions/auth-scope.md",
        "---\ntopic: Auth scope\nslug: auth-scope\nstatus: promoted\npromoted_to: add-auth\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\nold\n",
    );
    p.write(
        "speclink/changes/add-auth/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\nfrom_discussion: auth-scope\n",
    );
    p
}

#[test]
fn remote_discuss_conclude_matches_fs_output_byte_for_byte() {
    // 重收清單（restaleFlagged）一度只有 fs 端算得出來，remote 端整個回應被丟棄，
    // 於是「這次結論打回了哪些變更」在遠端完全看不到。
    let fs = conclude_fs_project("conclude-fs");
    let args = ["discuss", "conclude", "auth-scope", "--stdin"];
    let fs_human = fs.run_stdin(&args, CONCLUSION);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    assert!(
        stdout_of(&fs_human).contains("add-auth"),
        "the fs baseline names the flagged change: {}",
        stdout_of(&fs_human)
    );

    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/conclude",
        200,
        r#"{"restaleFlagged":["add-auth"]}"#.to_string(),
    )]);
    let p = TempProject::remote("conclude-remote", &mock.base, "backend");
    let remote_human = p.run_stdin(&args, CONCLUSION);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));

    assert_eq!(
        stdout_of(&remote_human),
        stdout_of(&fs_human),
        "human output is byte-identical to fs mode, flagged changes included"
    );

    let fs_json = fs.run_stdin(&["discuss", "conclude", "auth-scope", "--stdin", "--json"], CONCLUSION);
    let mock2 = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/conclude",
        200,
        r#"{"restaleFlagged":["add-auth"]}"#.to_string(),
    )]);
    let p2 = TempProject::remote("conclude-remote-json", &mock2.base, "backend");
    let remote_json =
        p2.run_stdin(&["discuss", "conclude", "auth-scope", "--stdin", "--json"], CONCLUSION);
    assert_eq!(
        stdout_of(&remote_json),
        stdout_of(&fs_json),
        "--json output is byte-identical to fs mode"
    );
}

#[test]
fn remote_discuss_conclude_hold_matches_fs_output_byte_for_byte() {
    // --hold 新增的保留行同時落在 fs 與 remote：remote 端由回應的 held 驅動同一
    // render 函式，人眼與 --json 都要與 fs 逐位元一致。
    let fs = conclude_fs_project("conclude-hold-fs");
    let args = ["discuss", "conclude", "auth-scope", "--stdin", "--hold"];
    let fs_human = fs.run_stdin(&args, CONCLUSION);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    assert!(
        stdout_of(&fs_human).contains("Held live"),
        "the fs baseline announces the hold: {}",
        stdout_of(&fs_human)
    );

    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/conclude",
        200,
        r#"{"restaleFlagged":["add-auth"],"held":true}"#.to_string(),
    )]);
    let p = TempProject::remote("conclude-hold-remote", &mock.base, "backend");
    let remote_human = p.run_stdin(&args, CONCLUSION);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));
    assert_eq!(
        stdout_of(&remote_human),
        stdout_of(&fs_human),
        "human output is byte-identical to fs mode, hold line included"
    );

    let json_args = ["discuss", "conclude", "auth-scope", "--stdin", "--hold", "--json"];
    let fs_json = fs.run_stdin(&json_args, CONCLUSION);
    let mock2 = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/conclude",
        200,
        r#"{"restaleFlagged":["add-auth"],"held":true}"#.to_string(),
    )]);
    let p2 = TempProject::remote("conclude-hold-remote-json", &mock2.base, "backend");
    let remote_json = p2.run_stdin(&json_args, CONCLUSION);
    assert_eq!(
        stdout_of(&remote_json),
        stdout_of(&fs_json),
        "--json output is byte-identical to fs mode, held key included"
    );
}

/// 兩份討論記錄（一份已結論、一份進行中）——fs 端寫成檔案，remote 端放進清單回應。
fn discuss_list_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write(
        "speclink/discussions/auth-scope.md",
        "---\ntopic: Auth scope\nslug: auth-scope\nstatus: concluded\ncreated: 2026-07-01\n---\n\n## Context\n\nx\n\n## Rounds\n\n### Round 1 — interview (2026-07-01)\n\n**Focus**: scope\n\n## Conclusion\n\n**Decision**: ship it\n",
    );
    p.write(
        "speclink/discussions/rate-limits.md",
        "---\ntopic: Rate limits\nslug: rate-limits\nstatus: open\ncreated: 2026-07-02\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n",
    );
    p
}

// --- 討論的 promotedTo（discussion-docs「討論的 JSON 輸出帶出轉出的變更」）---

const PROMOTED_TWO: &str = "---\ntopic: Two\nslug: two\nstatus: promoted\npromoted_to: add-two, add-three\ncreated: 2026-07-01\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: ship it\n";
const OPEN_IDEA: &str = "---\ntopic: Idea\nslug: idea\nstatus: open\ncreated: 2026-07-02\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n";
const ARCHIVED_OLD: &str = "---\ntopic: Old\nslug: old\nstatus: promoted\npromoted_to: first-cut\ncreated: 2026-06-01\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: done\n";

#[test]
fn discuss_promoted_to_is_the_same_in_both_modes() {
    // Scenario「已轉出的討論帶出變更名稱」「discuss show 的 info 帶出同一份清單」「搜尋的命中項帶出
    // 同一份清單」「沒有轉出的討論輸出不變」「已封存的討論也帶出」「人眼輸出不變」與「找不到討論」，
    // 本機與一台真的 Server。
    use crate::remote_read_verbs::{json_of, pair, stdout_of as out_of};
    let p = pair(
        "discuss-promoted",
        &[
            ("discussions/two.md", PROMOTED_TWO),
            ("discussions/idea.md", OPEN_IDEA),
            ("archive/discussions/2026-06-01-old.md", ARCHIVED_OLD),
        ],
    );
    // The two modes report a discussion's `path` each its own way (a file, a
    // store key); `promotedTo` is the same in both.
    let both = |args: &[&str]| -> [serde_json::Value; 2] {
        let (fs, remote) = (p.fs.run(args), p.remote.run(args));
        assert!(fs.status.success() && remote.status.success(), "{args:?}: {}{}", stderr_of(&fs), stderr_of(&remote));
        [json_of(&fs), json_of(&remote)]
    };
    let promoted = |items: &serde_json::Value, slug: &str| {
        let item = items.as_array().expect("discussions").iter().find(|d| d["slug"] == slug).cloned();
        item.unwrap_or_else(|| panic!("{slug}: {items}"))["promotedTo"].clone()
    };
    // The keys go out in alphabetical order: `promotedTo` between `path` and `rounds`.
    let text = out_of(&p.fs.run(&["discuss", "list", "--json"]));
    let key_at = text.find("\"promotedTo\"").unwrap_or_else(|| panic!("{text}"));
    let item = &text[text[..key_at].rfind('{').expect("the item opens")..];
    let at = |key: &str| item.find(&format!("\"{key}\"")).unwrap_or_else(|| panic!("{key}: {item}"));
    assert!(at("path") < at("promotedTo") && at("promotedTo") < at("rounds"), "{item}");
    for list in both(&["discuss", "list", "--json"]) {
        assert_eq!(promoted(&list["discussions"], "two"), serde_json::json!(["add-two", "add-three"]), "{list}");
        assert_eq!(promoted(&list["discussions"], "idea"), serde_json::Value::Null, "no key: {list}");
    }
    for archived in both(&["discuss", "list", "--archived", "--json"]) {
        assert_eq!(promoted(&archived["discussions"], "old"), serde_json::json!(["first-cut"]), "{archived}");
    }
    for shown in both(&["discuss", "show", "two", "--json"]) {
        assert_eq!(shown["info"]["promotedTo"], serde_json::json!(["add-two", "add-three"]));
        assert_eq!(shown["content"], PROMOTED_TWO);
    }
    for idea in both(&["discuss", "show", "idea", "--json"]) {
        assert!(idea["info"].get("promotedTo").is_none(), "{idea}");
    }
    // A search hit is the list item plus its matches; the search covers the archive too.
    for found in both(&["discuss", "search", "two", "idea", "old", "--json"]) {
        assert_eq!(promoted(&found["hits"], "two"), serde_json::json!(["add-two", "add-three"]), "{found}");
        assert_eq!(promoted(&found["hits"], "old"), serde_json::json!(["first-cut"]), "{found}");
        assert_eq!(promoted(&found["hits"], "idea"), serde_json::Value::Null, "no key: {found}");
    }

    for args in [
        &["discuss", "list", "--no-color"][..],
        &["discuss", "show", "two", "--no-color"],
        &["discuss", "search", "two", "--no-color"],
    ] {
        let human = out_of(&p.same_ok(args));
        assert!(!human.contains("promotedTo"), "{args:?}: {human}");
    }
    let ghost = p.same(&["discuss", "show", "ghost", "--json"]);
    assert!(!ghost.status.success());
    assert!(ghost.stdout.is_empty());
}

// --- 清單與單項的新鍵（change-and-discussion-list-fields；verb-contract「清單的詳細輸出與
//     show 帶說明、階段與時間」「建立者識別的輸出」、discussion-docs「討論的清單與單項輸出
//     最後修改時間」）---

const FIELDS_WHY: &str = "這個變更讓 Desktop Client Credentials 登入可以在沒有瀏覽器的機器上完成。";
const FIELDS_DEMO_META: &str = "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Ann\ncreated_by_id: u_1\nstarted_at: 2026-11-24T17:03:18+08:00\nready_at: 2026-11-25T09:00:00+08:00\n";
const FIELDS_TALK: &str = "---\ntopic: 登入流程\nslug: auth-flow\nstatus: open\ncreated: 2026-11-20\ncreated_by: Ann\ncreated_by_id: u_1\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n";

fn fields_docs() -> Vec<(&'static str, String)> {
    vec![
        ("changes/demo/.meta.yaml", FIELDS_DEMO_META.to_string()),
        ("changes/demo/proposal.md", format!("## Why\n\n{FIELDS_WHY}\n\n## What Changes\n\n- x\n")),
        ("changes/demo/tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n".to_string()),
        ("changes/plain/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Bob\n".to_string()),
        ("changes/plain/proposal.md", "## What Changes\n\n- y\n".to_string()),
        ("changes/plain/tasks.md", "- [ ] 1.1 a\n".to_string()),
        ("discussions/auth-flow.md", FIELDS_TALK.to_string()),
        ("archive/changes/2026-11-20-old/.meta.yaml", "schema: spec-driven\ncreated_by_id: u_1\n".to_string()),
    ]
}

#[test]
fn the_new_list_and_show_keys_are_the_same_in_both_modes() {
    use crate::remote_read_verbs::{json_of, pair};
    let docs = fields_docs();
    let refs: Vec<(&str, &str)> = docs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let p = pair("list-fields", &refs);
    let both = |args: &[&str]| -> [serde_json::Value; 2] {
        let (fs, remote) = (p.fs.run(args), p.remote.run(args));
        assert!(fs.status.success() && remote.status.success(), "{args:?}: {}{}", stderr_of(&fs), stderr_of(&remote));
        [json_of(&fs), json_of(&remote)]
    };
    // The modified time is a file time in one mode and a key time in the other:
    // each mode has one, and the rest is the same.
    let without_time = |mut item: serde_json::Value| {
        let at = item.as_object_mut().unwrap().remove("modifiedAt").unwrap_or_else(|| panic!("a modifiedAt: {item}"));
        assert!(at.as_str().is_some_and(|at| at.ends_with('Z')), "{at}");
        item
    };

    // list --json --detail: one request in remote mode, the same keys and values.
    let [fs, remote] = both(&["list", "--json", "--detail", "--sort", "name"]);
    let items = |list: &serde_json::Value| -> Vec<serde_json::Value> {
        list["changes"].as_array().expect("changes").iter().cloned().map(without_time).collect()
    };
    assert_eq!(items(&remote), items(&fs));
    let demo = &fs["changes"][0];
    assert_eq!(demo["stage"], "ready");
    assert_eq!(demo["whyExcerpt"], FIELDS_WHY);
    assert_eq!(demo["startedAt"], "2026-11-24");
    assert_eq!(demo["createdById"], "u_1");
    assert_eq!(demo["readyAt"], "2026-11-25");
    let plain = &fs["changes"][1];
    assert_eq!(plain["stage"], "proposed");
    for key in ["whyExcerpt", "startedAt", "createdById", "readyAt"] {
        assert!(plain.get(key).is_none(), "{key}: {plain}");
    }

    // show --json: the same bytes, the same values as the list.
    let shown = json_of(&p.same_ok(&["show", "demo", "--json"]));
    for key in ["stage", "whyExcerpt", "startedAt", "createdById", "readyAt"] {
        assert_eq!(shown[key], demo[key], "{key}");
    }
    assert_eq!(shown["createdBy"], "Ann");
    let plain_shown = json_of(&p.same_ok(&["show", "plain", "--json"]));
    assert_eq!((&plain_shown["stage"], &plain_shown["createdBy"]), (&serde_json::json!("proposed"), &serde_json::json!("Bob")));
    assert!(plain_shown.get("createdById").is_none(), "{plain_shown}");

    // The discussion list, its show and its search: each mode has its own `path`.
    let discussion = |item: &serde_json::Value| {
        let mut item = without_time(item.clone());
        item.as_object_mut().unwrap().remove("path");
        item
    };
    let [fs, remote] = both(&["discuss", "list", "--json"]);
    assert_eq!(discussion(&remote["discussions"][0]), discussion(&fs["discussions"][0]));
    assert_eq!(fs["discussions"][0]["createdById"], "u_1");
    let [fs, remote] = both(&["discuss", "show", "auth-flow", "--json"]);
    assert_eq!(discussion(&remote["info"]), discussion(&fs["info"]));
    let [fs, remote] = both(&["discuss", "search", "auth", "--json"]);
    assert_eq!(discussion(&remote["hits"][0]), discussion(&fs["hits"][0]));
    assert_eq!(fs["hits"][0]["createdById"], "u_1");

    // list --archived --json.
    let [fs, remote] = both(&["list", "--archived", "--json"]);
    assert_eq!(remote, fs);
    assert_eq!(fs["archived"][0]["createdById"], "u_1");

    // Without --detail the list has none of the new keys, in either mode.
    for list in both(&["list", "--json", "--sort", "name"]) {
        for item in list["changes"].as_array().unwrap() {
            for key in LIST_FIELD_KEYS {
                assert!(item.get(key).is_none(), "{key}: {item}");
            }
        }
    }
}

#[test]
fn remote_discuss_list_against_an_old_server_has_no_promoted_to() {
    // Scenario「連到舊版 Server 時不失敗」：清單回應沒有 `promotedTo`。
    let fs = TempProject::fs("discuss-old-server-fs");
    fs.write("speclink/discussions/two.md", PROMOTED_TWO);
    let out = fs.run(&["discuss", "list", "--json"]);
    assert!(out.status.success(), "fs stderr: {}", stderr_of(&out));
    let mut wire: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    for item in wire["discussions"].as_array_mut().unwrap() {
        for key in ["promotedTo", "modifiedAt", "createdById"] {
            item.as_object_mut().unwrap().remove(key);
        }
    }
    let mock = mock_server(vec![("GET", "/discussions", 200, wire.to_string())]);
    let p = TempProject::remote("discuss-old-server-remote", &mock.base, "backend");
    let remote = p.run(&["discuss", "list", "--json"]);
    assert!(remote.status.success(), "remote stderr: {}", stderr_of(&remote));
    let listed: serde_json::Value = serde_json::from_str(&stdout_of(&remote)).unwrap();
    for key in ["promotedTo", "modifiedAt", "createdById"] {
        assert!(listed["discussions"][0].get(key).is_none(), "{key}: {listed}");
    }
}

#[test]
fn remote_discuss_list_matches_fs_output_byte_for_byte() {
    // command-runtime spec scenario「兩種模式同一份輸出」：語意相同的內容，
    // speclink discuss list 在本機模式與遠端模式的 stdout 逐位元一致。
    let fs = discuss_list_fs_project("discuss-list-fs");
    let fs_json: serde_json::Value = {
        let out = fs.run(&["discuss", "list", "--json"]);
        assert!(out.status.success(), "fs stderr: {}", stderr_of(&out));
        serde_json::from_str(&stdout_of(&out)).expect("fs discuss list --json is JSON")
    };
    let discussions = fs_json["discussions"].as_array().expect("a discussions array");
    assert_eq!(discussions.len(), 2, "the fixture holds two live records: {fs_json}");

    // The server answers with the same records the fs store holds.
    let mock = mock_server(vec![("GET", "/discussions", 200, fs_json.to_string())]);
    let remote = TempProject::remote("discuss-list-remote", &mock.base, "backend");

    for args in [&["discuss", "list"][..], &["discuss", "list", "--no-color"]] {
        let fs_out = fs.run(args);
        assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
        let remote_out = remote.run(args);
        assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "{args:?}");
        assert_eq!(stderr_of(&remote_out), stderr_of(&fs_out), "{args:?}");
    }
    let human = stdout_of(&fs.run(&["discuss", "list"]));
    assert!(human.starts_with("Discussions:\n  • "), "{human}");
    assert!(human.contains("auth-scope [concluded]") && human.contains("rate-limits [open]"), "{human}");
    assert!(
        !remote.dir.join("speclink").exists(),
        "the remote run never created or read a local store"
    );
}

#[test]
fn remote_discuss_new_json_prints_the_wire_response_verbatim() {
    // remote 的 --json 契約是 wire 回應原樣（slug／topic／path 三欄）——組 core
    // 型別會捏造 server 沒說的欄位（status、rounds、空 created），形狀凍結不允許。
    let mock = mock_server(vec![(
        "POST",
        "/discussions",
        201,
        r#"{"slug":"auth-scope","topic":"Auth scope","path":"discussions/auth-scope.md"}"#
            .to_string(),
    )]);
    let p = TempProject::remote("discuss-new-json", &mock.base, "backend");
    let out = p.run(&["discuss", "new", "Auth scope", "--slug", "auth-scope", "--json"]);
    assert!(out.status.success(), "remote stderr: {}", stderr_of(&out));
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    let keys: Vec<&str> = payload.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["path", "slug", "topic"], "the wire three-field shape, nothing invented");
}

#[test]
fn remote_discuss_new_and_add_round_and_archive_match_fs_human_output() {
    // spec scenario「discuss 動詞成功訊息兩模式同形」點名的動詞逐位元對照。
    let fs = TempProject::fs("discuss-human-fs");
    let fs_new = fs.run(&["discuss", "new", "Auth scope", "--slug", "auth-scope"]);
    assert!(fs_new.status.success(), "fs stderr: {}", stderr_of(&fs_new));
    let fs_round = fs.run_stdin(
        &["discuss", "add-round", "auth-scope", "--mode", "assumptions", "--stdin"],
        "**Focus**: x\n**Position**: y\n",
    );
    assert!(fs_round.status.success(), "fs stderr: {}", stderr_of(&fs_round));
    let fs_conclude = fs.run_stdin(
        &["discuss", "conclude", "auth-scope", "--stdin"],
        "**Decision**: go\n",
    );
    assert!(fs_conclude.status.success(), "fs stderr: {}", stderr_of(&fs_conclude));
    let fs_archive = fs.run(&["discuss", "archive", "auth-scope"]);
    assert!(fs_archive.status.success(), "fs stderr: {}", stderr_of(&fs_archive));

    // discuss new 的 Path 行兩模式同為 store 相對路徑（引擎的 path 欄位）；
    // mock 回 fs 輸出裡的同一字串，兩模式即同文本。
    let fs_new_stdout = stdout_of(&fs_new);
    let fs_path_line = fs_new_stdout
        .lines()
        .find(|l| l.trim_start().starts_with("Path: "))
        .expect("fs discuss new prints a Path line");
    let wire_path = fs_path_line.trim_start().trim_start_matches("Path: ").to_string();
    // fs 的封存檔名帶日期前綴，wire 值取自 fs 實際輸出才對得起來。
    let wire_archived_to = stdout_of(&fs_archive)
        .lines()
        .next()
        .and_then(|l| l.rsplit(" → ").next().map(str::to_string))
        .expect("fs discuss archive names the destination");

    let mock = mock_server(vec![
        (
            "POST",
            "/discussions",
            201,
            serde_json::json!({
                "slug": "auth-scope",
                "topic": "Auth scope",
                "path": wire_path,
            })
            .to_string(),
        ),
        (
            "POST",
            "/discussions/auth-scope/rounds",
            200,
            r#"{"round":1}"#.to_string(),
        ),
        (
            "POST",
            "/discussions/auth-scope/archive",
            200,
            serde_json::json!({ "archivedTo": wire_archived_to }).to_string(),
        ),
    ]);
    let p = TempProject::remote("discuss-human-remote", &mock.base, "backend");

    let remote_new = p.run(&["discuss", "new", "Auth scope", "--slug", "auth-scope"]);
    assert!(remote_new.status.success(), "remote stderr: {}", stderr_of(&remote_new));
    assert_eq!(stdout_of(&remote_new), fs_new_stdout, "discuss new human parity");

    let remote_round = p.run_stdin(
        &["discuss", "add-round", "auth-scope", "--mode", "assumptions", "--stdin"],
        "**Focus**: x\n**Position**: y\n",
    );
    assert!(remote_round.status.success(), "remote stderr: {}", stderr_of(&remote_round));
    assert_eq!(stdout_of(&remote_round), stdout_of(&fs_round), "add-round human parity");

    let remote_archive = p.run(&["discuss", "archive", "auth-scope"]);
    assert!(remote_archive.status.success(), "remote stderr: {}", stderr_of(&remote_archive));
    assert_eq!(
        stdout_of(&remote_archive),
        stdout_of(&fs_archive),
        "discuss archive human parity"
    );
}

#[test]
fn remote_discuss_promote_prints_one_line_and_drops_the_path_pair() {
    // 明文分歧（design D5 第 5 項）：fs 印 Path 行＋propose 提示行，remote 兩行
    // 一起不印——首行則兩模式同文本。
    let fs = TempProject::fs("discuss-promote-fs");
    fs.write(
        "speclink/discussions/auth-scope.md",
        "---\ntopic: Auth scope\nslug: auth-scope\nstatus: concluded\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: go\n",
    );
    let fs_out = fs.run(&["discuss", "promote", "auth-scope"]);
    assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
    let fs_stdout = stdout_of(&fs_out);
    let fs_first = fs_stdout.lines().next().expect("fs prints the promoted line");
    assert!(fs_stdout.contains("  Path: "), "fs prints the Path line: {fs_stdout}");
    assert!(
        fs_stdout.contains("Proposal prefilled"),
        "fs prints the follow-up hint: {fs_stdout}"
    );

    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/promote",
        200,
        r#"{"change":"auth-scope"}"#.to_string(),
    )]);
    let p = TempProject::remote("discuss-promote-remote", &mock.base, "backend");
    let remote_out = p.run(&["discuss", "promote", "auth-scope"]);
    assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
    assert_eq!(
        stdout_of(&remote_out),
        format!("{fs_first}\n"),
        "remote prints the same first line and nothing else — the Path pair stays fs-only"
    );
}

#[test]
fn remote_discuss_promote_last_sends_the_flag_and_prints_like_fs_mode() {
    // 規格「conclude 以 --hold 保留討論在途」的 remote 面：--last 上 wire 是請求 body 的
    // `last: true`，人眼輸出與 fs 模式的首行同文本（旗標從不進輸出）。
    let fs = TempProject::fs("discuss-promote-last-fs");
    fs.write(
        "speclink/discussions/auth-scope.md",
        "---\ntopic: Auth scope\nslug: auth-scope\nstatus: concluded\nhold: true\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: go\n",
    );
    let fs_out = fs.run(&["discuss", "promote", "auth-scope", "--last"]);
    assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
    let fs_stdout = stdout_of(&fs_out);
    let fs_first = fs_stdout.lines().next().expect("fs prints the promoted line");
    assert!(
        !std::fs::read_to_string(fs.dir.join("speclink/discussions/auth-scope.md"))
            .unwrap()
            .contains("hold"),
        "fs 模式 --last 解除旗標"
    );

    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/promote",
        200,
        r#"{"change":"auth-scope"}"#.to_string(),
    )]);
    let p = TempProject::remote("discuss-promote-last-remote", &mock.base, "backend");
    let remote_out = p.run(&["discuss", "promote", "auth-scope", "--last"]);
    assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
    assert_eq!(stdout_of(&remote_out), format!("{fs_first}\n"), "remote 首行與 fs 同文本");
    let sent = mock.find("POST", "/discussions/auth-scope/promote");
    let body: serde_json::Value = serde_json::from_str(&sent.body).expect("JSON body");
    assert_eq!(body["last"], serde_json::json!(true), "--last 上 wire: {}", sent.body);

    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/promote",
        200,
        r#"{"change":"auth-scope"}"#.to_string(),
    )]);
    let p = TempProject::remote("discuss-promote-nolast-remote", &mock.base, "backend");
    assert!(p.run(&["discuss", "promote", "auth-scope"]).status.success());
    let sent = mock.find("POST", "/discussions/auth-scope/promote");
    assert!(!sent.body.contains("last"), "不帶 --last 的 body 逐位元不變: {}", sent.body);
}

#[test]
fn remote_in_progress_remove_reports_the_idempotent_noop_like_fs_mode() {
    // 未開工的 change 被要求退回時，fs 說「本來就沒開工」，remote 一度只會
    // 說「已移除」——同一個引擎結果，兩種說法。
    let fs = TempProject::fs("inprogress-fs");
    fs.write(
        "speclink/changes/add-auth/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\n",
    );
    let args = ["in-progress", "remove", "add-auth"];
    let fs_human = fs.run(&args);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    assert!(
        stdout_of(&fs_human).contains("already proposed"),
        "the fs baseline reports the no-op: {}",
        stdout_of(&fs_human)
    );

    let mock = mock_server(vec![(
        "DELETE",
        "/changes/add-auth/in-progress",
        200,
        r#"{"removed":false}"#.to_string(),
    )]);
    let p = TempProject::remote("inprogress-remote", &mock.base, "backend");
    let remote_human = p.run(&args);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));
    assert_eq!(
        stdout_of(&remote_human),
        stdout_of(&fs_human),
        "human output is byte-identical to fs mode"
    );
}

// --- archive：新 server 走 fs 同一支渲染，舊 server 整體退化 ---

/// 一份可封存的 fs 沙盒：任務全勾、一份 delta spec、一個來源討論。
fn archive_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write(
        "speclink/changes/add-auth/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\nfrom_discussion: auth-scope\n",
    );
    p.write("speclink/changes/add-auth/tasks.md", "- [x] 1.1 done\n");
    p.write(
        "speclink/changes/add-auth/specs/user-auth/spec.md",
        // 新開 capability 的 delta 自帶合格 Purpose，否則封存被 Purpose 守門擋下。
        "## Purpose\n\n本 capability 負責使用者登入與登出的可觀察行為，涵蓋工作階段的建立、續期與撤銷三段流程。\n\n## ADDED Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n",
    );
    p.write(
        "speclink/discussions/auth-scope.md",
        "---\ntopic: Auth scope\nslug: auth-scope\nstatus: promoted\npromoted_to: add-auth\n---\n\n## Conclusion\n\nGo.\n",
    );
    p
}

#[test]
fn remote_archive_matches_fs_output_byte_for_byte() {
    // 封存目的地、規格計數、封存的來源討論、零證據提示——fs 全印，remote 一度
    // 只有一行「Archived change」。
    let fs = archive_fs_project("archive-fs");
    let fs_out = fs.run(&["archive", "add-auth", "--no-color"]);
    assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
    let fs_stdout = stdout_of(&fs_out);
    assert!(fs_stdout.contains("Specs applied"), "fs baseline lists counts: {fs_stdout}");
    assert!(
        fs_stdout.contains("Discussion archived"),
        "fs baseline names the co-travelled discussion: {fs_stdout}"
    );

    // wire 回報同一份引擎結果。dated 名稱取自 fs 那一輪，兩邊才對得起來。
    let dated = fs_stdout
        .lines()
        .next()
        .and_then(|l| l.rsplit(" → ").next())
        .expect("the fs line names the destination")
        .to_string();
    let archived_file = format!("{}-auth-scope.md", &dated[..10]);
    let mock = mock_server(vec![(
        "POST",
        "/changes/add-auth/archive",
        200,
        serde_json::json!({
            "specs": [{ "capability": "user-auth", "added": 1, "modified": 0, "removed": 0, "renamed": 0 }],
            "datedName": dated,
            "snapshotCreated": true,
            "archivedDiscussions": [{ "slug": "auth-scope", "file": archived_file }],
            "evidenceRecorded": false,
        })
        .to_string(),
    )]);
    let p = TempProject::remote("archive-remote", &mock.base, "backend");
    let remote_out = p.run(&["archive", "add-auth", "--no-color"]);
    assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));

    assert_eq!(
        stdout_of(&remote_out),
        fs_stdout,
        "human output is byte-identical to fs mode"
    );
    assert_eq!(
        stderr_of(&remote_out),
        stderr_of(&fs_out),
        "the zero-evidence note travels too"
    );
}

#[test]
fn remote_archive_falls_back_whole_for_an_old_server() {
    // 舊 server 沒有哨兵：退回既有兩行輸出，不做半新半舊的混合渲染。
    let mock = mock_server(vec![(
        "POST",
        "/changes/add-auth/archive",
        200,
        r#"{"specs":[{"capability":"user-auth"}]}"#.to_string(),
    )]);
    let p = TempProject::remote("archive-legacy", &mock.base, "backend");
    let out = p.run(&["archive", "add-auth", "--no-color"]);
    assert!(out.status.success(), "remote stderr: {}", stderr_of(&out));
    assert_eq!(
        stdout_of(&out),
        "✓ Archived change: add-auth\n  Specs updated: user-auth\n",
        "the old-server output is unchanged"
    );
}

// --- 品質站工單閱讀：原文走人眼、--json 形狀不因原文上 wire 而變 ---

const TICKET_DOC: &str = "# Review — demo\n\n## Round 1\n\n**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs — possible Feature Envy\n";

fn ticket_routes(content: Option<&str>) -> Vec<(&'static str, &'static str, u16, String)> {
    let mut body = serde_json::json!({
        "change": "demo",
        "rounds": [{
            "index": 1, "phase": null, "patchHash": null,
            "scope": ["src/lib.rs"],
            "findings": [{ "severity": "WARNING", "path": "src/lib.rs", "text": "possible Feature Envy" }],
        }],
        "lastRound": {
            "index": 1, "phase": null, "patchHash": null,
            "scope": ["src/lib.rs"],
            "findings": [{ "severity": "WARNING", "path": "src/lib.rs", "text": "possible Feature Envy" }],
        },
    });
    if let Some(content) = content {
        body["content"] = serde_json::json!(content);
    }
    vec![("GET", "/changes/demo/review", 200, body.to_string())]
}

#[test]
fn remote_review_show_prints_the_document_and_keeps_json_free_of_it() {
    // 原文上 wire 是為了人眼路徑；`--json` 的欄位集合是對外契約，原文不屬於它。
    let mock = mock_server(ticket_routes(Some(TICKET_DOC)));
    let p = TempProject::remote("ticket-remote", &mock.base, "backend");

    let human = p.run(&["review", "show", "demo"]);
    assert!(human.status.success(), "remote stderr: {}", stderr_of(&human));
    assert_eq!(stdout_of(&human), TICKET_DOC, "the human path prints the ticket verbatim");

    let mock2 = mock_server(ticket_routes(Some(TICKET_DOC)));
    let p2 = TempProject::remote("ticket-remote-json", &mock2.base, "backend");
    let json = p2.run(&["review", "show", "demo", "--json"]);
    assert!(json.status.success(), "remote stderr: {}", stderr_of(&json));
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&json).trim()).expect("stdout is JSON");
    assert!(
        payload.get("content").is_none(),
        "the document body must not leak into the --json contract: {payload}"
    );
    assert_eq!(payload["change"], "demo");
    assert_eq!(payload["lastRound"]["findings"][0]["severity"], "WARNING");
}

#[test]
fn remote_review_show_falls_back_to_the_summary_without_a_document() {
    // 舊 server 不帶原文：印結構化摘要，不拿結構化欄位反推一份假原文。
    let mock = mock_server(ticket_routes(None));
    let p = TempProject::remote("ticket-legacy", &mock.base, "backend");
    let human = p.run(&["review", "show", "demo"]);
    assert!(human.status.success(), "remote stderr: {}", stderr_of(&human));
    let out = stdout_of(&human);
    assert!(out.starts_with("Review — demo"), "summary header: {out}");
    assert!(out.contains("[WARNING] src/lib.rs"), "summary lists findings: {out}");
}

// --- 品質站 add-round：finding 路徑檢查在送出前（spec「finding 路徑落在工單範圍內」）---

#[test]
fn remote_review_add_round_rejects_an_out_of_scope_path_before_sending() {
    // 同一套規則：CLI 先讀工單（Round 1 Scope 為 src/lib.rs）再檢查，違規時
    // 不送出寫入，server 端工單零寫入。
    let mut routes = ticket_routes(None);
    routes.push(("POST", "/changes/demo/review/rounds", 200, r#"{"round":2}"#.into()));
    let mock = mock_server(routes);
    let p = TempProject::remote("add-round-outscope", &mock.base, "backend");
    let out = p.run_stdin(
        &["review", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs\n\n- [WARNING] src/caller.rs — Correctness: caller breaks\n",
    );
    assert!(!out.status.success(), "violation → non-zero");
    assert!(stderr_of(&out).contains("src/caller.rs"), "{}", stderr_of(&out));
    let caps = mock.captured.lock().unwrap();
    assert!(
        caps.iter().all(|c| c.method != "POST"),
        "nothing may be sent to the server: {caps:?}"
    );
}

#[test]
fn remote_verify_add_round_checks_against_the_round_scope_without_a_ticket() {
    // 無工單（GET 404 not_found）：只以本輪 Scope 檢查；合法內容照常送出。
    let mock = mock_server(vec![
        (
            "GET",
            "/changes/demo/verify",
            404,
            r#"{"status":404,"reason":"not_found","message":"no verify ticket"}"#.into(),
        ),
        ("POST", "/changes/demo/verify/rounds", 200, r#"{"round":1}"#.into()),
    ]);
    let p = TempProject::remote("add-round-verify", &mock.base, "backend");
    let bad = p.run_stdin(
        &["verify", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs:7 — Correctness: x\n",
    );
    assert!(!bad.status.success(), "line-suffixed path → non-zero");
    assert!(stderr_of(&bad).contains("src/lib.rs:7"), "{}", stderr_of(&bad));
    assert!(mock.captured.lock().unwrap().iter().all(|c| c.method != "POST"), "not sent");

    let good = p.run_stdin(
        &["verify", "add-round", "demo", "--stdin"],
        "**Scope**: src/lib.rs\n\n- [CRITICAL] speclink/changes/demo/specs/a/spec.md — Completeness: missing\n",
    );
    assert!(good.status.success(), "stderr: {}", stderr_of(&good));
    let cap = mock.find("POST", "/changes/demo/verify/rounds");
    assert!(cap.body.contains("speclink/changes/demo/specs/a/spec.md"), "{}", cap.body);
}

#[test]
fn remote_review_show_refuses_an_unknown_round_phase() {
    // server 比 CLI 新：未知 phase 靜默當 legacy 會讓輸出宣稱錯誤的事實。
    let mut routes = ticket_routes(None);
    routes[0].3 = routes[0].3.replace("\"phase\":null", "\"phase\":\"triage\"");
    let mock = mock_server(routes);
    let p = TempProject::remote("ticket-phase", &mock.base, "backend");
    let out = p.run(&["review", "show", "demo"]);
    assert!(!out.status.success(), "an unknown phase token must fail loud");
    assert!(
        stderr_of(&out).contains("triage"),
        "the refusal names the token: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_review_show_refuses_an_unknown_finding_severity() {
    // phase 的對稱路徑：severity 也是 server 端詞彙，未知值不得靜默吞掉。
    let mut routes = ticket_routes(None);
    routes[0].3 = routes[0].3.replace("\"severity\":\"WARNING\"", "\"severity\":\"BLOCKER\"");
    let mock = mock_server(routes);
    let p = TempProject::remote("ticket-severity", &mock.base, "backend");
    let out = p.run(&["review", "show", "demo"]);
    assert!(!out.status.success(), "an unknown severity must fail loud");
    assert!(
        stderr_of(&out).contains("BLOCKER"),
        "the refusal names the token: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_review_show_refuses_an_empty_rounds_ticket() {
    // wire 允許 rounds:[] 搭配獨立 lastRound；核心工單不變量是至少一輪——空
    // 陣列必須是明確錯誤，不是 panic。
    let body = r#"{"change":"demo","rounds":[],"lastRound":{"index":1,"phase":null,"patchHash":null,"scope":[],"findings":[]}}"#;
    let mock = mock_server(vec![("GET", "/changes/demo/review", 200, body.to_string())]);
    let p = TempProject::remote("ticket-empty", &mock.base, "backend");
    let out = p.run(&["review", "show", "demo"]);
    assert!(!out.status.success(), "an empty rounds list must be a clean error");
    let err = stderr_of(&out);
    assert!(err.starts_with("Error:"), "a clean error, not a panic: {err}");
    assert!(err.contains("no rounds"), "the refusal explains the shape: {err}");
}

#[test]
fn remote_review_show_json_matches_fs_key_set() {
    // spec scenario「工單 --json 兩模式同形且無原文欄位」：payload 欄位集合對照
    // fs 模式逐 key 相等。
    let fs = TempProject::fs("ticket-json-fs");
    fs.write(
        "speclink/changes/demo/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\n",
    );
    fs.write("speclink/changes/demo/tasks.md", "- [x] 1.1 done\n");
    fs.write(
        "speclink/changes/demo/review.md",
        "# Review — demo\n\n## Round 1\n\n**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs — possible Feature Envy\n",
    );
    let fs_json = fs.run(&["review", "show", "demo", "--json"]);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));

    let mock = mock_server(ticket_routes(Some(TICKET_DOC)));
    let p = TempProject::remote("ticket-json-remote", &mock.base, "backend");
    let remote_json = p.run(&["review", "show", "demo", "--json"]);
    assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));

    let fs_payload: serde_json::Value =
        serde_json::from_str(stdout_of(&fs_json).trim()).expect("fs stdout is JSON");
    let remote_payload: serde_json::Value =
        serde_json::from_str(stdout_of(&remote_json).trim()).expect("remote stdout is JSON");
    let keys = |v: &serde_json::Value| -> Vec<String> {
        v.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(keys(&fs_payload), keys(&remote_payload), "top-level key sets match");
    assert_eq!(
        keys(&fs_payload["lastRound"]),
        keys(&remote_payload["lastRound"]),
        "round key sets match"
    );
    assert_eq!(
        keys(&fs_payload["lastRound"]["findings"][0]),
        keys(&remote_payload["lastRound"]["findings"][0]),
        "finding key sets match"
    );
}

#[test]
fn review_and_verify_show_json_detail_match_in_both_modes() {
    // verb-contract「關卡工單的詳細輸出」Scenario「三種執行方式輸出相同」的 CLI 兩模式：
    // server 回應的 `content` 是同一份原文，兩模式逐位元相同，且只發一個請求。
    let fs = TempProject::fs("ticket-detail-fs");
    fs.write("speclink/changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n");
    fs.write("speclink/changes/demo/tasks.md", "- [x] 1.1 done\n");
    fs.write("speclink/changes/demo/review.md", TICKET_DOC);
    let verify_doc = TICKET_DOC.replace("# Review", "# Verify");
    fs.write("speclink/changes/demo/verify.md", &verify_doc);

    let mut routes = ticket_routes(Some(TICKET_DOC));
    let mut verify = ticket_routes(Some(&verify_doc)).remove(0);
    verify.1 = "/changes/demo/verify";
    routes.push(verify);
    let mock = mock_server(routes);
    let p = TempProject::remote("ticket-detail-remote", &mock.base, "backend");
    for station in ["review", "verify"] {
        let args = [station, "show", "demo", "--json", "--detail"];
        let (fs_out, remote_out) = (fs.run(&args), p.run(&args));
        assert!(fs_out.status.success(), "{station} fs stderr: {}", stderr_of(&fs_out));
        assert!(remote_out.status.success(), "{station} remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "{station}");
        let value: serde_json::Value = serde_json::from_str(&stdout_of(&fs_out)).unwrap();
        assert!(value["content"].as_str().is_some_and(|text| text.ends_with("possible Feature Envy\n")), "{value}");
    }
    let calls = mock.captured.lock().unwrap();
    assert_eq!(calls.iter().filter(|c| c.path.ends_with("/review")).count(), 1, "{calls:?}");
}

#[test]
fn remote_review_show_json_detail_against_an_old_server_has_no_content() {
    // Scenario「連到舊版 Server 時不失敗」：工單回應沒有 `content`。
    let mock = mock_server(ticket_routes(None));
    let p = TempProject::remote("ticket-detail-old", &mock.base, "backend");
    let detailed = p.run(&["review", "show", "demo", "--json", "--detail"]);
    assert!(detailed.status.success(), "stderr: {}", stderr_of(&detailed));
    let value: serde_json::Value = serde_json::from_str(&stdout_of(&detailed)).unwrap();
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["change", "lastRound", "rounds"]);
    assert_eq!(stdout_of(&detailed), stdout_of(&p.run(&["review", "show", "demo", "--json"])));
}

#[test]
fn remote_review_show_json_rules_match_fs_mode() {
    // spec Scenario「local 與 remote payload 同構」的規則記錄面：server 回傳 fs 模式
    // 的同一份輪次，remote CLI 的 rounds／lastRound（含 rules 物件與 null）逐項相同。
    let fs = TempProject::fs("ticket-rules-fs");
    fs.write(
        "speclink/changes/demo/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\n",
    );
    fs.write("speclink/changes/demo/tasks.md", "- [x] 1.1 done\n");
    fs.write(
        "speclink/changes/demo/review.md",
        &format!(
            "# Review — demo\n\n## Round 1\n\n**Phase**: discovery\n**Patch**: sha256:{}\n\
             **Rules**: extend\n**Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接\n\
             **Rule**: SUGGESTION 偏好以提早返回取代深層巢狀\n**Scope**: src/lib.rs\n\n\
             - [WARNING] src/lib.rs — possible Feature Envy\n\n\
             ## Round 2\n\n**Phase**: validation\n**Patch**: sha256:{}\n**Scope**: src/lib.rs\n",
            "a".repeat(64),
            "b".repeat(64)
        ),
    );
    let fs_json = fs.run(&["review", "show", "demo", "--json"]);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));
    let fs_payload: serde_json::Value =
        serde_json::from_str(stdout_of(&fs_json).trim()).expect("fs stdout is JSON");
    assert!(fs_payload["rounds"][0]["rules"].is_object(), "fixture carries a record: {fs_payload}");

    let mock = mock_server(vec![("GET", "/changes/demo/review", 200, fs_payload.to_string())]);
    let p = TempProject::remote("ticket-rules-remote", &mock.base, "backend");
    let remote_json = p.run(&["review", "show", "demo", "--json"]);
    assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));
    let remote_payload: serde_json::Value =
        serde_json::from_str(stdout_of(&remote_json).trim()).expect("remote stdout is JSON");
    assert_eq!(remote_payload, fs_payload, "rounds and lastRound match field for field");
}

#[test]
fn remote_review_show_reads_a_missing_rules_field_as_null() {
    // spec Scenario「舊 server 沒有 rules 欄位」：exit 0，每輪 rules 為 null。
    let mock = mock_server(ticket_routes(None));
    let p = TempProject::remote("ticket-rules-old", &mock.base, "backend");
    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(out.status.success(), "remote stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    for round in [&v["rounds"][0], &v["lastRound"]] {
        assert!(
            round.as_object().unwrap().get("rules").is_some_and(serde_json::Value::is_null),
            "rules key present and null: {round}"
        );
    }
}

#[test]
fn remote_review_show_refuses_an_unknown_rules_baseline() {
    // spec Scenario「server 回傳不認得的 baseline」：非零、stderr 說明 CLI 比
    // server 的工單格式舊，stdout 不輸出 JSON。
    // rounds 與 lastRound 都帶（CLI 的末輪取自 rounds，不讀 lastRound）。
    let mut routes = ticket_routes(None);
    routes[0].3 = routes[0].3.replace(
        "\"patchHash\":null",
        r#""patchHash":null,"rules":{"baseline":"strict","critical":[],"warning":[],"suggestion":[]}"#,
    );
    assert_eq!(routes[0].3.matches("strict").count(), 2, "fixture injects the token: {}", routes[0].3);
    let mock = mock_server(routes);
    let p = TempProject::remote("ticket-rules-strict", &mock.base, "backend");
    let out = p.run(&["review", "show", "demo", "--json"]);
    assert!(!out.status.success(), "an unknown baseline token must fail loud");
    let err = stderr_of(&out);
    assert!(err.contains("strict") && err.contains("older than the server"), "{err}");
    assert!(stdout_of(&out).is_empty(), "no JSON on stdout: {}", stdout_of(&out));
}

// --- discard：由 remote 拒絕改為實作；guard 訊息與本地一致 ---

#[test]
fn remote_discard_without_force_translates_the_guard_message() {
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/demo",
        409,
        r#"{"status":409,"reason":"refused","message":"change 'demo' has started work (started_at set or tasks checked) — discard refuses to delete it; pass --force to discard anyway"}"#.into(),
    )]);
    let p = TempProject::remote("discard-guard", &mock.base, "backend");
    let out = p.run(&["discard", "demo"]);
    assert!(!out.status.success(), "guard refusal must exit non-zero");
    let stderr = stderr_of(&out);
    assert!(stderr.contains("started work"), "names the guard: {stderr}");
    assert!(stderr.contains("--force"), "points at --force like fs mode: {stderr}");
    assert!(!stderr.contains("409"), "no bare status: {stderr}");
    assert!(
        !stderr.contains("not available in remote mode"),
        "the remote refusal is gone: {stderr}"
    );

    let cap = mock.find("DELETE", "/changes/demo");
    assert!(
        !cap.query.contains("force=true"),
        "no --force must never send force=true: {}",
        cap.query
    );
}

#[test]
fn remote_discard_with_force_succeeds_with_fs_parity_json() {
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/demo",
        200,
        r#"{"change":"demo","unlinkedDiscussions":[{"slug":"auth","status":"concluded"}]}"#.into(),
    )]);
    let p = TempProject::remote("discard-force", &mock.base, "backend");
    let out = p.run(&["discard", "demo", "--force", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    // fs 模式 cmd_discard 的 --json 形狀。
    let payload: serde_json::Value =
        serde_json::from_str(stdout_of(&out).trim()).expect("stdout is JSON");
    assert_eq!(
        payload,
        serde_json::json!({
            "change": "demo",
            "unlinkedDiscussions": [{ "slug": "auth", "status": "concluded" }],
        })
    );

    let cap = mock.find("DELETE", "/changes/demo");
    assert!(cap.query.contains("force=true"), "--force rides the query: {}", cap.query);
}

// --- archive 的 wire 形狀（spec verify-evidence「archive trace 注入與零證據
// 提示」的介面面：封存不因 evidence 被擋，wire 上也就沒有放行參數）---

#[test]
fn remote_archive_query_carries_no_evidence_waiver() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/archive",
        200,
        r#"{"specs":[{"capability":"user-auth"}]}"#.to_string(),
    )]);
    let p = TempProject::remote("archive-no-waiver", &mock.base, "backend");
    assert!(p.run(&["archive", "demo"]).status.success());
    let cap = mock.find("POST", "/changes/demo/archive");
    assert!(
        !cap.query.contains("waive"),
        "the waiver parameter is gone from the wire: {}",
        cap.query
    );
    assert!(cap.query.contains("carryReview"), "carryReview still rides: {}", cap.query);
}

// --- review prepare／scope：remote workspace 使用同一 host resolver
//（change-diff-scope spec「remote workspace 使用同一 host resolver」）---

/// 在沙盒目錄跑 git（可帶固定日期 env，讓 commit SHA 決定性）。
fn run_git(dir: &std::path::Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z")
        .env("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    assert!(ok, "git {args:?} failed");
}

/// git init＋固定身分＋只 commit `src/`（兩個沙盒得到相同 SHA 的前提）。
fn seed_git_src(p: &TempProject) {
    p.write("src/lib.rs", "fn demo() {}\n");
    run_git(&p.dir, &["init", "-q"]);
    run_git(&p.dir, &["config", "user.name", "Sandbox Tester"]);
    run_git(&p.dir, &["config", "user.email", "sandbox@example.com"]);
    run_git(&p.dir, &["add", "src"]);
    run_git(&p.dir, &["commit", "-q", "-m", "init"]);
}

/// host-local touched record（v1 通道）。
fn write_touched(p: &TempProject, change: &str, files: &[&str]) {
    let list: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
    p.write(
        &format!(".speclink/touched/{change}.json"),
        &format!(
            "{{\"version\":2,\"change\":\"{change}\",\"touched\":[{{\"task_id\":\"1\",\"task_desc\":\"t\",\"files\":[{}]}}]}}",
            list.join(",")
        ),
    );
}

/// server change evidence 端點的單筆 entry（camelCase wire 形狀）。
fn evidence_entry(task_id: &str, actor: &str, files: &[&str]) -> String {
    let files: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
    format!(
        "{{\"taskId\":\"{task_id}\",\"taskDesc\":\"t\",\"actor\":\"{actor}\",\"touchedFiles\":[{}],\"recordedAt\":\"2026-01-02T03:04:05Z\"}}",
        files.join(",")
    )
}

/// evidence 端點回應體：entries 陣列（空集合＝從未記錄，仍是 200）。
fn evidence_response(entries: &[String]) -> String {
    format!("{{\"entries\":[{}]}}", entries.join(","))
}

/// 帶 headCommit 的 entry（D3：head commit 僅存證，scope 解析不消費）。
fn evidence_entry_with_head(task_id: &str, actor: &str, files: &[&str], head: &str) -> String {
    let entry = evidence_entry(task_id, actor, files);
    entry.replacen('{', &format!("{{\"headCommit\":\"{head}\","), 1)
}

/// review scope 基本路由＋demo 的 evidence 端點（entries 由呼叫端給）。
fn review_scope_routes_with_evidence(
    entries: &[String],
) -> Vec<(&'static str, &'static str, u16, String)> {
    let mut routes = review_scope_routes();
    routes.push(("GET", "/changes/demo/evidence", 200, evidence_response(entries)));
    routes
}

/// listing 的 `status` 只由任務完成度推導（未全完成即 `in-progress`），沒有
/// `proposed` 這個值；`startedAt` 才是「已開工」的事實來源。這裡刻意用未開工
/// 但任務未完成的真實形狀。
fn review_scope_routes() -> Vec<(&'static str, &'static str, u16, String)> {
    vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":0,"totalTasks":2}]}"#.into(),
        ),
        (
            "GET",
            "/changes/demo/review",
            404,
            r#"{"status":404,"reason":"not_found","message":"no review ticket for change 'demo'"}"#.into(),
        ),
    ]
}

#[test]
fn remote_review_prepare_writes_the_local_sidecar_and_posts_nothing() {
    // spec Scenario「remote scope 仍使用 local checkout」的 prepare 面：baseline
    // 建在本地 checkout 的 .speclink，server 只被讀、不收 sidecar。
    let mock = mock_server(review_scope_routes());
    let p = TempProject::remote("review-prepare", &mock.base, "backend");
    seed_git_src(&p);
    p.write("notes/local.txt", "scratch\n");
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty(), "initial capture is silent");
    let baseline = p.dir.join(".speclink").join("review-scopes").join("demo").join("baseline.json");
    let raw = std::fs::read_to_string(&baseline).expect("baseline written locally");
    assert!(raw.contains("\"confidence\": \"initial\""), "{raw}");
    let caps = mock.captured.lock().unwrap();
    assert!(
        caps.iter().all(|c| c.method == "GET"),
        "prepare must not upload anything: {caps:?}"
    );
}

#[test]
fn remote_review_prepare_base_reads_both_tickets_from_the_server() {
    // spec「以可信 commit 重設 Apply baseline 並承接快照」remote 面：基準仍寫在
    // 本機 checkout；「工單未結」由 server 回答——審查工單存在時拒絕改寫。
    let no_verify_ticket = (
        "GET",
        "/changes/demo/verify",
        404,
        r#"{"status":404,"reason":"not_found","message":"no verify ticket"}"#.to_string(),
    );
    let mut routes = review_scope_routes();
    routes.push(no_verify_ticket.clone());
    let mock = mock_server(routes);
    let p = TempProject::remote("review-prepare-base", &mock.base, "backend");
    seed_git_src(&p);
    let out = p.run(&["review", "prepare", "demo", "--base", "HEAD"]);
    assert!(out.status.success(), "no tickets → reset lands: {}", stderr_of(&out));
    assert!(stdout_of(&out).is_empty());
    let baseline = p.dir.join(".speclink/review-scopes/demo/baseline.json");
    let before = std::fs::read(&baseline).expect("baseline written locally");
    drop(mock);

    let mut routes = review_scope_routes();
    routes.retain(|(_, suffix, _, _)| *suffix != "/changes/demo/review");
    routes.extend(ticket_routes(None));
    routes.push(no_verify_ticket);
    let mock = mock_server(routes);
    p.write(".speclink.yaml", &format!("remote:\n  url: {}\n  repo: backend\n", mock.base));
    let out = p.run(&["review", "prepare", "demo", "--base", "HEAD"]);
    assert!(!out.status.success(), "open review ticket → non-zero");
    assert!(stderr_of(&out).contains("review ticket"), "{}", stderr_of(&out));
    assert_eq!(std::fs::read(&baseline).unwrap(), before, "baseline untouched");
    assert!(mock.captured.lock().unwrap().iter().all(|c| c.method == "GET"), "reads only");
}

#[test]
fn remote_review_prepare_reads_started_from_started_at_not_task_progress() {
    // listing 的 status 在任務未全完成時一律是 in-progress，拿它當「已開工」會
    // 讓 Apply 前的 prepare 永遠記成 late；已開工的事實只在 startedAt。
    let started = vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":0,"totalTasks":2,"startedAt":"2026-01-02"}]}"#.to_string(),
        ),
        (
            "GET",
            "/changes/demo/review",
            404,
            r#"{"status":404,"reason":"not_found","message":"no review ticket for change 'demo'"}"#.to_string(),
        ),
    ];
    let mock = mock_server(started);
    let p = TempProject::remote("review-prepare-started", &mock.base, "backend");
    seed_git_src(&p);
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let baseline = p.dir.join(".speclink").join("review-scopes").join("demo").join("baseline.json");
    let raw = std::fs::read_to_string(&baseline).expect("baseline written locally");
    assert!(raw.contains("\"confidence\": \"late\""), "startedAt present ⇒ late: {raw}");
    assert!(
        stderr_of(&out).contains("captured late"),
        "late capture warns: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_review_scope_uses_local_git_and_uploads_nothing() {
    // spec Scenario「remote scope 仍使用 local checkout」：resolved payload 用
    // local Git 產生、server 不收到 patch 或 snapshot；touched 認領來自 server
    // 的 change evidence，不再手塞本地檔。
    let mock = mock_server(review_scope_routes_with_evidence(&[evidence_entry(
        "1",
        "alice",
        &["src/lib.rs"],
    )]));
    let p = TempProject::remote("review-scope", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved");
    // baseCommit 是本地 checkout 的 HEAD。
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&p.dir)
        .output()
        .expect("git rev-parse");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    assert_eq!(v["baseCommit"].as_str(), Some(head.as_str()), "local Git is the source");
    // 本地 snapshot 凍結；server 全程只被 GET。
    let snapdir = p.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots");
    assert_eq!(std::fs::read_dir(&snapdir).map(|it| it.count()).unwrap_or(0), 1);
    let caps = mock.captured.lock().unwrap();
    assert!(
        caps.iter().all(|c| c.method == "GET"),
        "scope must not upload the patch or snapshot: {caps:?}"
    );
}

#[test]
fn remote_review_scope_json_matches_fs_mode_field_for_field() {
    // spec：local／remote resolved payload 欄位同構——同內容、決定性 commit 下
    // 逐位元相同。
    let fs = TempProject::fs("review-scope-fs");
    fs.write(
        "speclink/changes/demo/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\n",
    );
    fs.write("speclink/changes/demo/tasks.md", "- [x] 1.1 first\n");
    seed_git_src(&fs);
    let prepared = fs.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "fs prepare: {}", stderr_of(&prepared));
    fs.write("src/lib.rs", "fn demo() { changed(); }\n");
    write_touched(&fs, "demo", &["src/lib.rs"]);
    let fs_out = fs.run(&["review", "scope", "demo", "--json"]);
    assert!(fs_out.status.success(), "fs scope: {}", stderr_of(&fs_out));

    let mock = mock_server(review_scope_routes_with_evidence(&[evidence_entry(
        "1",
        "alice",
        &["src/lib.rs"],
    )]));
    let p = TempProject::remote("review-scope-parity", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "remote prepare: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let remote_out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(remote_out.status.success(), "remote scope: {}", stderr_of(&remote_out));

    assert_eq!(
        stdout_of(&remote_out),
        stdout_of(&fs_out),
        "resolved payload must be byte-identical across local and remote entry points"
    );
}

fn verify_scope_routes() -> Vec<(&'static str, &'static str, u16, String)> {
    vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":0,"totalTasks":2}]}"#.into(),
        ),
        (
            "GET",
            "/changes/demo/verify",
            404,
            r#"{"status":404,"reason":"not_found","message":"no verify ticket for change 'demo'"}"#.into(),
        ),
    ]
}

#[test]
fn remote_verify_scope_json_matches_fs_mode_field_for_field() {
    // spec verify-station Scenario「remote scope 仍使用 local checkout」＋
    // 「local 與 remote payload 同構」：同內容、決定性 commit 下逐位元相同，
    // 且 server 收不到 patch 或 snapshot。
    let fs = TempProject::fs("verify-scope-fs");
    fs.write(
        "speclink/changes/demo/.meta.yaml",
        "schema: spec-driven\ncreated: 2026-07-01\n",
    );
    fs.write("speclink/changes/demo/tasks.md", "- [x] 1.1 first\n");
    seed_git_src(&fs);
    let prepared = fs.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "fs prepare: {}", stderr_of(&prepared));
    fs.write("src/lib.rs", "fn demo() { changed(); }\n");
    write_touched(&fs, "demo", &["src/lib.rs"]);
    let fs_out = fs.run(&["verify", "scope", "demo", "--json"]);
    assert!(fs_out.status.success(), "fs scope: {}", stderr_of(&fs_out));

    let mut routes = verify_scope_routes();
    routes.push((
        "GET",
        "/changes/demo/evidence",
        200,
        evidence_response(&[evidence_entry("1", "alice", &["src/lib.rs"])]),
    ));
    let mock = mock_server(routes);
    let p = TempProject::remote("verify-scope-parity", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "remote prepare: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let remote_out = p.run(&["verify", "scope", "demo", "--json"]);
    assert!(remote_out.status.success(), "remote scope: {}", stderr_of(&remote_out));

    assert_eq!(
        stdout_of(&remote_out),
        stdout_of(&fs_out),
        "resolved payload must be byte-identical across local and remote entry points"
    );
    let caps = mock.captured.lock().unwrap();
    assert!(
        caps.iter().all(|c| c.method == "GET"),
        "verify scope must not upload the patch or snapshot: {caps:?}"
    );
}

#[test]
fn remote_verify_add_round_offline_changes_nothing() {
    // spec Scenario「離線時追加驗證輪」：連線錯誤 → 非零，遠端與本地投影皆不變。
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // listener dropped — the port now refuses connections
    let url = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let p = TempProject::remote("verify-offline", &url, "backend");
    seed_git_src(&p);
    let out = p.run(&["verify", "show", "demo", "--json"]);
    assert!(!out.status.success(), "offline read must be non-zero");
    assert!(
        !p.dir.join("speclink").join("changes").join("demo").join("verify.md").exists(),
        "no local projection effects on the offline path"
    );
    let out = p.run(&["verify", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "offline scope must be non-zero");
    assert!(
        !p.dir.join(".speclink").join("review-scopes").exists(),
        "no sidecar effects on the offline path"
    );
}

#[test]
fn remote_review_scope_offline_leaves_zero_sidecar_effects() {
    // spec Scenario「remote 離線時零 sidecar effects」：連線失敗 → 非零、
    // baseline 與 snapshots 內容不變。
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // listener dropped — the port now refuses connections
    let url = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let p = TempProject::remote("review-offline", &url, "backend");
    seed_git_src(&p);
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "offline must be non-zero");
    assert!(
        !p.dir.join(".speclink").join("review-scopes").exists(),
        "no sidecar effects on the offline path"
    );
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(!out.status.success(), "offline prepare must be non-zero");
    assert!(
        !p.dir.join(".speclink").join("review-scopes").exists(),
        "prepare writes nothing when the remote read fails"
    );
}

#[test]
fn remote_review_scope_auto_resolves_from_server_evidence() {
    // spec Scenario「remote task done 後 scope 自動解析」：touched 認領來自
    // server 的 change evidence，scope 不帶任何手動旗標即回 resolved payload。
    let mock = mock_server(review_scope_routes_with_evidence(&[evidence_entry(
        "1",
        "alice",
        &["src/lib.rs"],
    )]));
    let p = TempProject::remote("review-scope-evidence", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved", "server evidence supplies touched — no needsInput");
    assert_eq!(
        v["paths"],
        serde_json::json!(["src/lib.rs"]),
        "touched claim equals the evidence file set"
    );
    mock.find("GET", "/changes/demo/evidence");
}

#[test]
fn remote_review_scope_absent_evidence_keeps_the_empty_touched_fail_closed() {
    // spec Scenario「remote evidence 缺席維持 fail-closed」：server 回空 entries
    //（從未記錄＝正常狀態、200），scope 維持 EmptyTouched 的 needsInput 手動路徑。
    let mock = mock_server(review_scope_routes_with_evidence(&[]));
    let p = TempProject::remote("review-scope-no-evidence", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "empty touched must stay fail-closed");
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "needsInput");
    assert!(
        stderr_of(&out).contains("no touched files recorded"),
        "EmptyTouched reason is reported: {}",
        stderr_of(&out)
    );
    assert!(
        stderr_of(&out).contains("--base") && stderr_of(&out).contains("--include-hunk"),
        "the manual escape hatches stay documented: {}",
        stderr_of(&out)
    );
    // 手動跳脫閥實跑：以 needsInput 提供的 candidateHash 與 hunk id 續行，
    // 證明手動路徑不只被提及、而是真的可用。
    let ch = v["candidateHash"].as_str().expect("needsInput carries the candidate anchor");
    let hunk = v["files"][0]["hunks"][0]["id"].as_str().expect("selectable hunk id");
    let out = p.run(&[
        "review",
        "scope",
        "demo",
        "--json",
        "--candidate-hash",
        ch,
        "--include-hunk",
        hunk,
    ]);
    assert!(out.status.success(), "escape hatch stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved", "the hash-pinned selection resolves the scope");
}

#[test]
fn remote_review_scope_unions_touched_across_multi_actor_evidence_entries() {
    // spec Scenario「多 actor evidence 取聯集」：兩位 actor 的 entries 各認領
    // 不同檔案集合，scope 的 touched 認領為聯集（與 fs 模式 all_files 同語意）；
    // 其中一筆帶 headCommit，釘住 D3——head commit 僅存證，不參與 scope 解析。
    let mock = mock_server(review_scope_routes_with_evidence(&[
        evidence_entry_with_head(
            "1",
            "alice",
            &["src/lib.rs"],
            "1111111111111111111111111111111111111111",
        ),
        evidence_entry("2", "bob", &["src/other.rs"]),
    ]));
    let p = TempProject::remote("review-scope-union", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    p.write("src/other.rs", "fn other() {}\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved");
    let paths: Vec<&str> =
        v["paths"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    assert_eq!(paths.len(), 2, "the union of both actors' claims: {paths:?}");
    assert!(paths.contains(&"src/lib.rs") && paths.contains(&"src/other.rs"), "{paths:?}");
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&p.dir)
        .output()
        .expect("git rev-parse");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    assert_eq!(
        v["baseCommit"].as_str(),
        Some(head.as_str()),
        "the evidence headCommit must not leak into scope resolution"
    );
}

#[test]
fn remote_review_scope_overlapping_server_evidence_triggers_the_other_claims_guard() {
    // spec Scenario「併行認領守門於 remote 生效」：另一 active change 的 server
    // evidence 認領重疊檔案 → 守門結果與 fs 模式同形，不被靜默忽略。
    let mut routes = vec![
        (
            "GET",
            "/changes",
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":0,"totalTasks":2},{"name":"other","status":"in-progress","completedTasks":0,"totalTasks":1}]}"#.to_string(),
        ),
        (
            "GET",
            "/changes/demo/review",
            404,
            r#"{"status":404,"reason":"not_found","message":"no review ticket for change 'demo'"}"#.to_string(),
        ),
    ];
    routes.push((
        "GET",
        "/changes/demo/evidence",
        200,
        evidence_response(&[evidence_entry("1", "alice", &["src/lib.rs"])]),
    ));
    routes.push((
        "GET",
        "/changes/other/evidence",
        200,
        evidence_response(&[evidence_entry("1", "bob", &["src/lib.rs"])]),
    ));
    let mock = mock_server(routes);
    let p = TempProject::remote("review-scope-overlap", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "an overlapping claim must not resolve silently");
    assert!(
        stderr_of(&out).contains("active change 'other' also claims: src/lib.rs"),
        "the other-claims guard fires with the fs-mode wording: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_validation_scope_reads_no_evidence() {
    // validation 輪（ticket 已存在）由凍結快照鏈解析、不消費 touched 認領：
    // remote 臂不得為它讀 evidence——白發請求，且把不需要的失敗面帶進
    // 必然成功的路徑。
    // 第一階段：discovery（mock A 供應 evidence）→ 落 baseline 與 snapshot。
    let mock_a = mock_server(review_scope_routes_with_evidence(&[evidence_entry(
        "1",
        "alice",
        &["src/lib.rs"],
    )]));
    let p = TempProject::remote("validation-skip", &mock_a.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "discovery stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    let patch_hash = v["patchHash"].as_str().expect("frozen patch hash").to_string();
    // 第二階段：mock B 帶 round 1 的工單、完全沒有 evidence 路由——scope 走
    // validation 時不得碰它。
    let round = serde_json::json!({
        "index": 1, "phase": "discovery", "patchHash": patch_hash,
        "scope": ["src/lib.rs"], "findings": [],
    });
    let ticket = serde_json::json!({ "change": "demo", "rounds": [round], "lastRound": round })
        .to_string();
    // listing 沿用既有 builder；此測試的差異只在 review 端點回 round 1 的工單。
    let mut routes_b = review_scope_routes();
    routes_b.retain(|(_, suffix, _, _)| *suffix != "/changes/demo/review");
    routes_b.push(("GET", "/changes/demo/review", 200, ticket));
    let mock_b = mock_server(routes_b);
    p.write(".speclink.yaml", &format!("remote:\n  url: {}\n  repo: backend\n", mock_b.base));
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(out.status.success(), "validation stderr: {}", stderr_of(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).expect("valid JSON");
    assert_eq!(v["state"], "resolved");
    assert_eq!(v["phase"], "validation");
    let caps = mock_b.captured.lock().unwrap();
    assert!(
        caps.iter().all(|c| !c.path.ends_with("/evidence")),
        "a validation scope must not read evidence: {caps:?}"
    );
}

#[test]
fn remote_review_scope_evidence_read_failure_is_loud_and_leaves_zero_sidecar() {
    // spec：remote read 錯誤（含 evidence 讀取失敗）→ 非零、不寫 baseline／
    // snapshot，不得靜默降級成空認領；錯誤要指名是哪個 change 的 evidence。
    let mut routes = review_scope_routes();
    routes.push((
        "GET",
        "/changes/demo/evidence",
        500,
        r#"{"status":500,"reason":"internal","message":"evidence record is unreadable"}"#
            .to_string(),
    ));
    let mock = mock_server(routes);
    let p = TempProject::remote("review-scope-evidence-500", &mock.base, "backend");
    seed_git_src(&p);
    let prepared = p.run(&["review", "prepare", "demo"]);
    assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
    let baseline_path =
        p.dir.join(".speclink").join("review-scopes").join("demo").join("baseline.json");
    let baseline_before = std::fs::read_to_string(&baseline_path).expect("baseline exists");
    p.write("src/lib.rs", "fn demo() { changed(); }\n");
    let out = p.run(&["review", "scope", "demo", "--json"]);
    assert!(!out.status.success(), "an evidence read failure must be non-zero");
    assert!(
        stderr_of(&out).contains("evidence") && stderr_of(&out).contains("'demo'"),
        "the error names the change whose evidence read failed: {}",
        stderr_of(&out)
    );
    assert!(
        !p.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots").exists(),
        "no snapshot lands on the failure path"
    );
    let baseline_after = std::fs::read_to_string(&baseline_path).expect("baseline still there");
    assert_eq!(baseline_before, baseline_after, "the baseline stays untouched");
}

#[test]
fn remote_review_scope_rejects_hostile_evidence_paths() {
    // server 是外部邊界：evidence 認領的路徑要在進 git pathspec 前把關。
    // `..` 越界由 git 喊停（loud），但 `:(exclude)` 這類 magic 前綴會靜默
    // 縮小審查面——兩類都必須被指名拒絕，不得原樣送進 git。
    for (tag, hostile) in [("dotdot", "../outside.rs"), ("magic", ":(exclude)src/lib.rs")] {
        let mock = mock_server(review_scope_routes_with_evidence(&[evidence_entry(
            "1",
            "alice",
            &[hostile],
        )]));
        let p = TempProject::remote(&format!("review-scope-hostile-{tag}"), &mock.base, "backend");
        seed_git_src(&p);
        let prepared = p.run(&["review", "prepare", "demo"]);
        assert!(prepared.status.success(), "stderr: {}", stderr_of(&prepared));
        p.write("src/lib.rs", "fn demo() { changed(); }\n");
        let out = p.run(&["review", "scope", "demo", "--json"]);
        assert!(!out.status.success(), "'{hostile}' must be refused");
        assert!(
            stderr_of(&out).contains(hostile) && stderr_of(&out).contains("'demo'"),
            "the error names the offending path and change: {}",
            stderr_of(&out)
        );
        assert!(
            !p.dir.join(".speclink").join("review-scopes").join("demo").join("snapshots").exists(),
            "no snapshot lands on the refusal path"
        );
    }
}

#[test]
fn remote_review_prepare_auth_failure_leaves_zero_sidecar_effects() {
    // spec：認證失效 → 非零且不寫 baseline／snapshot。
    let mock = mock_server(vec![(
        "GET",
        "/changes",
        401,
        r#"{"status":401,"reason":"unauthenticated","message":"token expired"}"#.into(),
    )]);
    let p = TempProject::remote("review-auth", &mock.base, "backend");
    seed_git_src(&p);
    let out = p.run(&["review", "prepare", "demo"]);
    assert!(!out.status.success(), "auth failure must be non-zero");
    assert!(
        !p.dir.join(".speclink").join("review-scopes").exists(),
        "zero sidecar effects on auth failure"
    );
}

// --- workflow-config review：remote 讀-改-寫與 fs 同語意（review-rules-config）---

const REVIEW_BASE_YAML: &str = "schema: spec-driven\nlocale: tw\nreview:\n  critical:\n    - old rule\n";

fn review_config_response(content: &str, revision: u64) -> String {
    serde_json::json!({"schema": "spec-driven", "content": content, "revision": revision}).to_string()
}

#[test]
fn remote_review_write_round_trips_through_show_like_fs_mode() {
    // spec workflow-config「remote 寫入經版本檢查」：寫入帶讀得的 revision，寫入的文件
    // 再經 show --json 讀回同內容，且與 fs 模式對同一文件的輸出逐位元一致。
    let mock = mock_server(vec![
        ("GET", "/config", 200, review_config_response(REVIEW_BASE_YAML, 7)),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = TempProject::remote("review-write", &mock.base, "backend");
    let out = p.run_stdin(
        &["workflow-config", "review", "critical", "--stdin", "--no-color"],
        "rule one\nrule two\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ review.critical = 2 entries\n");
    let put = mock.find("PUT", "/config");
    let body: serde_json::Value = serde_json::from_str(&put.body).expect("PUT body is JSON");
    assert_eq!(body["expectedRevision"], 7, "the read revision guards the write");
    let written = body["content"].as_str().expect("content string").to_string();

    let reread = mock_server(vec![("GET", "/config", 200, review_config_response(&written, 8))]);
    let remote = TempProject::remote("review-reread", &reread.base, "backend");
    let shown = remote.run(&["workflow-config", "show", "--json"]);
    assert!(shown.status.success(), "stderr: {}", stderr_of(&shown));
    let payload: serde_json::Value = serde_json::from_slice(&shown.stdout).expect("JSON");
    assert_eq!(
        payload["review"],
        serde_json::json!({"baseline": "extend", "critical": ["rule one", "rule two"], "warning": [], "suggestion": []})
    );

    let fs = TempProject::fs("review-write-fs");
    fs.write("speclink/config.yaml", REVIEW_BASE_YAML);
    let fs_out = fs.run_stdin(
        &["workflow-config", "review", "critical", "--stdin", "--no-color"],
        "rule one\nrule two\n",
    );
    assert!(fs_out.status.success(), "stderr: {}", stderr_of(&fs_out));
    assert_eq!(stdout_of(&fs_out), stdout_of(&out), "same success line in both modes");
    let fs_written = std::fs::read_to_string(fs.dir.join("speclink/config.yaml")).unwrap();
    assert_eq!(fs_written, written, "both modes write the same document");
    let fs_shown = fs.run(&["workflow-config", "show", "--json"]);
    assert_eq!(stdout_of(&fs_shown), stdout_of(&shown), "show --json is identical");
}

#[test]
fn remote_review_revision_conflict_asks_for_a_rerun_without_overwriting() {
    // spec workflow-config「remote 版本衝突」：非零、提示重跑、不重試也不強寫。
    let mock = mock_server(vec![
        ("GET", "/config", 200, review_config_response(REVIEW_BASE_YAML, 7)),
        (
            "PUT",
            "/config",
            409,
            r#"{"status":409,"reason":"revision_conflict","message":"stale write"}"#.into(),
        ),
    ]);
    let p = TempProject::remote("review-conflict", &mock.base, "backend");
    let out = p.run(&["workflow-config", "review", "baseline", "replace", "--no-color"]);
    assert!(!out.status.success(), "a CAS refusal must exit non-zero");
    let err = stderr_of(&out);
    assert!(
        err.contains("updated by someone else") && err.contains("re-run"),
        "stderr explains the conflict and the fix: {err}"
    );
    assert!(stdout_of(&out).is_empty(), "no success line: {}", stdout_of(&out));
    let puts = mock
        .captured
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.method == "PUT")
        .count();
    assert_eq!(puts, 1, "exactly one guarded write attempt — no retry, no forced overwrite");
}

// --- change schema：兩模式同一支渲染、守門訊息逐字相同（change-schema-verb D4／D5）---

const SCHEMA_META: &str = "schema: spec-driven\ncreated: 2026-07-01\n\
verified_at: 2026-07-02T10:00:00+08:00\nverified_tasks_total: 1\nverified_rounds: 1\n";

fn schema_fs_project(tag: &str) -> TempProject {
    let p = TempProject::fs(tag);
    p.write("speclink/changes/add-auth/.meta.yaml", SCHEMA_META);
    p
}

#[test]
fn remote_change_schema_matches_fs_output_byte_for_byte() {
    // 清章行也在遠端印出：回應的 verifyStampCleared 帶回這個事實。
    let args = ["change", "schema", "add-auth", "no-spec-change"];
    let fs_human = schema_fs_project("schema-fs-human").run(&args);
    assert!(fs_human.status.success(), "fs stderr: {}", stderr_of(&fs_human));
    assert!(stdout_of(&fs_human).contains("verify stamp cleared"), "{}", stdout_of(&fs_human));
    let json_args = ["change", "schema", "add-auth", "no-spec-change", "--json"];
    let fs_json = schema_fs_project("schema-fs-json").run(&json_args);
    assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));

    let mock = mock_server(vec![(
        "POST",
        "/changes/add-auth/schema",
        200,
        r#"{"change":"add-auth","schema":"no-spec-change","previous":"spec-driven","changed":true,"verifyStampCleared":true}"#
            .to_string(),
    )]);
    let p = TempProject::remote("schema-remote", &mock.base, "backend");
    let remote_human = p.run(&args);
    assert!(remote_human.status.success(), "remote stderr: {}", stderr_of(&remote_human));
    assert_eq!(stdout_of(&remote_human), stdout_of(&fs_human), "human output matches fs mode");
    let remote_json = p.run(&json_args);
    assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "--json matches fs mode");
    assert_eq!(mock.find("POST", "/changes/add-auth/schema").body, r#"{"schema":"no-spec-change"}"#);
}

#[test]
fn remote_change_schema_refusal_prints_the_fs_stderr_verbatim() {
    let args = ["change", "schema", "add-auth", "no-such-flow"];
    let fs = schema_fs_project("schema-fs-refused").run(&args);
    assert!(!fs.status.success());
    let message = "Schema not found: Schema 'no-such-flow' not found in project, user, or built-in locations";
    assert_eq!(stderr_of(&fs), format!("Error: {message}\n"));

    let mock = mock_server(vec![(
        "POST",
        "/changes/add-auth/schema",
        409,
        format!(r#"{{"status":409,"reason":"refused","message":"{message}"}}"#),
    )]);
    let p = TempProject::remote("schema-remote-refused", &mock.base, "backend");
    let out = p.run(&args);
    assert!(!out.status.success());
    assert_eq!(stderr_of(&out), stderr_of(&fs), "stderr matches fs mode");
}

// --- claim --release、claim --json、show --json 的 claimed（claim-release-and-output）---
//
// 這一段連到真的 Server（宿主套件的 HTTP 入口，見 door.rs），所以認領與釋放的
// 語意是引擎的，不是寫死的回應。Server 給的身分固定是 Tester（u_1）。

use crate::door::door;
use crate::remote_read_verbs::{json_of, TempProject as DoorProject};

const NOV_18_MS: u64 = 1_794_996_000_000;
const CLAIM_TASKS: &str = "- [ ] 1.1 第一項\n";
const UNCLAIMED_META: &str = "schema: spec-driven\ncreated: 2026-11-01\n";
const HELD_BY_ALICE: &str =
    "schema: spec-driven\ncreated: 2026-11-01\nclaimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice\nclaimed_by_id: u_9\n";

fn claim_docs(meta: &'static str) -> [(&'static str, &'static str); 2] {
    [("changes/demo/.meta.yaml", meta), ("changes/demo/tasks.md", CLAIM_TASKS)]
}

#[test]
fn remote_claim_release_reports_the_previous_holder_then_nothing_to_release() {
    let server = door(&claim_docs(HELD_BY_ALICE), NOV_18_MS);
    let p = DoorProject::remote("claim-release", &server.base);

    // Tester 不是認領的人，照樣可以釋放。
    let out = p.run(&["claim", "demo", "--release"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ Released claim on change: demo (was claimed by Alice)\n");
    assert_eq!(stderr_of(&out), "");
    assert!(server.verb_calls().contains(&"DELETE /changes/demo/claim".to_string()), "{:?}", server.verb_calls());

    // 沒有被認領：成功、不是錯誤，`--no-color` 下文字相同。
    for argv in [&["claim", "demo", "--release"][..], &["claim", "demo", "--release", "--no-color"]] {
        let out = p.run(argv);
        assert!(out.status.success(), "{argv:?} stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "Change 'demo' is not claimed — nothing to release\n", "{argv:?}");
    }
    let out = p.run(&["claim", "demo", "--release", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(json_of(&out), serde_json::json!({ "change": "demo", "released": false }));

    // 釋放之後可以認領；再釋放一次，`--json` 帶出釋放前的持有人。
    assert!(p.run(&["claim", "demo"]).status.success());
    let out = p.run(&["claim", "demo", "--release", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(json_of(&out), serde_json::json!({ "change": "demo", "released": true, "previousHolder": "Tester" }));
}

#[test]
fn remote_claim_release_of_an_unknown_change_fails_on_stderr() {
    let server = door(&claim_docs(UNCLAIMED_META), NOV_18_MS);
    let p = DoorProject::remote("claim-release-ghost", &server.base);
    for argv in [&["claim", "ghost", "--release"][..], &["claim", "ghost", "--release", "--json"]] {
        let out = p.run(argv);
        assert!(!out.status.success(), "{argv:?}");
        assert!(stderr_of(&out).contains("ghost"), "{argv:?}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "", "{argv:?}: no output on a failure");
    }
}

#[test]
fn remote_claim_json_names_the_holder_and_the_plain_form_is_unchanged() {
    let server = door(&claim_docs(UNCLAIMED_META), NOV_18_MS);
    let p = DoorProject::remote("claim-json", &server.base);
    // 第一次認領與同一身分重複認領，輸出相同。
    for _ in 0..2 {
        let out = p.run(&["claim", "demo", "--json"]);
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        assert_eq!(json_of(&out), serde_json::json!({ "change": "demo", "claimedBy": "Tester" }));
    }
    let out = p.run(&["claim", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ Claimed change: demo\n", "the plain form is byte-identical to before");
}

#[test]
fn remote_claim_json_refused_prints_no_json() {
    let server = door(&claim_docs(HELD_BY_ALICE), NOV_18_MS);
    let p = DoorProject::remote("claim-json-held", &server.base);
    for argv in [&["claim", "demo", "--json"][..], &["claim", "demo"], &["claim", "ghost", "--json"]] {
        let out = p.run(argv);
        assert!(!out.status.success(), "{argv:?}");
        assert_eq!(stdout_of(&out), "", "{argv:?}: stdout stays empty");
    }
    let held = stderr_of(&p.run(&["claim", "demo", "--json"]));
    assert!(held.contains("Alice"), "the holder is named: {held}");
}

#[test]
fn remote_show_json_carries_the_claim_record_like_the_engine() {
    // 同一份文件放進本機專案與 Server：本機的 show 就是引擎（宿主套件也用它）的輸出。
    const NO_ID: &str =
        "schema: spec-driven\ncreated: 2026-11-01\nclaimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice <a@example.com>\n";
    let cases = [
        ("full", HELD_BY_ALICE, Some(serde_json::json!({ "by": "Alice", "byId": "u_9", "at": "2026-11-18T10:00:00+00:00" }))),
        ("no-id", NO_ID, Some(serde_json::json!({ "by": "Alice <a@example.com>", "at": "2026-11-18T10:00:00+00:00" }))),
        ("none", UNCLAIMED_META, None),
    ];
    let unclaimed_human = {
        let fs = DoorProject::local("show-claimed-base", &claim_docs(UNCLAIMED_META));
        stdout_of(&fs.run(&["show", "demo"]))
    };
    for (tag, meta, claimed) in cases {
        let docs = claim_docs(meta);
        let fs = DoorProject::local(&format!("show-claimed-{tag}"), &docs);
        let server = door(&docs, NOV_18_MS);
        let remote = DoorProject::remote(&format!("show-claimed-{tag}"), &server.base);

        let (fs_json, remote_json) = (fs.run(&["show", "demo", "--json"]), remote.run(&["show", "demo", "--json"]));
        assert!(fs_json.status.success() && remote_json.status.success(), "{tag}: {}", stderr_of(&remote_json));
        assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "{tag}: --json is byte-identical to the engine's");
        assert_eq!(json_of(&remote_json).get("claimed"), claimed.as_ref(), "{tag}");

        // 人眼輸出不因認領改變。
        let human = remote.run(&["show", "demo"]);
        assert!(human.status.success(), "{tag}: {}", stderr_of(&human));
        assert_eq!(stdout_of(&human), unclaimed_human, "{tag}");
        assert_eq!(stdout_of(&fs.run(&["show", "demo"])), unclaimed_human, "{tag}");
    }
}

#[test]
fn remote_show_detail_matches_the_engine_for_both_stations() {
    // spec verb-contract「單筆變更的詳細輸出」Scenario「三種執行方式輸出相同」的 CLI 兩模式：
    // 同一份文件放進本機專案與 Server，Server 自己算出關卡。兩個關卡都已蓋章，記錄的
    // 順序不是路徑順序（b 在 a 前）。
    const STAMPED: &str = "schema: spec-driven\ncreated: 2026-11-01\n\
reviewed_at: 2026-11-02\nreviewed_tasks_total: 1\nreviewed_rounds: 2\n\
reviewed_scope:\n  - path: src/b.rs\n    hash: bb01\n  - path: src/a.rs\n    hash: aa01\n\
verified_at: 2026-11-03\nverified_tasks_total: 1\nverified_rounds: 1\n\
verified_scope:\n  - path: src/a.rs\n    hash: aa02\n";
    let docs = claim_docs(STAMPED);
    let fs = DoorProject::local("show-detail-parity", &docs);
    let server = door(&docs, NOV_18_MS);
    let remote = DoorProject::remote("show-detail-parity", &server.base);

    let args = ["show", "demo", "--json", "--detail"];
    let (fs_out, remote_out) = (fs.run(&args), remote.run(&args));
    assert!(fs_out.status.success() && remote_out.status.success(), "{}", stderr_of(&remote_out));
    assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "--json --detail is byte-identical to the engine's");
    let (local, served) = (json_of(&fs_out), json_of(&remote_out));
    for station in ["review", "verify"] {
        assert_eq!(served[station], local[station], "{station}");
    }
    assert_eq!(
        local["review"]["scope"],
        serde_json::json!([{ "path": "src/b.rs", "hash": "bb01" }, { "path": "src/a.rs", "hash": "aa01" }])
    );
    assert_eq!(local["verify"]["scope"], serde_json::json!([{ "path": "src/a.rs", "hash": "aa02" }]));
}

#[test]
fn remote_show_json_from_an_older_server_carries_the_holder_only() {
    // 舊版 Server 只有 claimedBy：`claimed` 只含 by。
    let mut routes = show_change_routes();
    for route in &mut routes {
        if route.1 == "/changes/demo" {
            route.3 = r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":false,"applyRequires":["tasks"],"artifacts":[],"created":"2026-07-29","claimedBy":"Alice"}"#.into();
        }
    }
    let mock = mock_server(routes);
    let p = TempProject::remote("show-claimed-old", &mock.base, "backend");
    let out = p.run(&["show", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(json_of(&out)["claimed"], serde_json::json!({ "by": "Alice" }));
}

#[test]
fn remote_claim_release_against_an_older_server_says_to_update_the_server() {
    // 舊版 Server 沒有 DELETE 端點，回它自己的 404（不是引擎的錯誤外殼）：非零結束、
    // stdout 沒有 JSON，stderr 說要更新 Server，不叫使用者去查變更名稱。
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/demo/claim",
        404,
        r#"{"error":{"code":"not_found","message":"找不到該路徑"}}"#.into(),
    )]);
    let p = TempProject::remote("claim-release-old", &mock.base, "backend");
    let out = p.run(&["claim", "demo", "--release", "--json"]);
    assert!(!out.status.success());
    assert_eq!(stdout_of(&out), "");
    mock.find("DELETE", "/changes/demo/claim");
    let stderr = stderr_of(&out);
    assert!(
        stderr.contains("this server does not support claim --release — update the server"),
        "the message names the cause: {stderr}"
    );
    assert!(!stderr.contains("404") && !stderr.contains("speclink list"), "{stderr}");
}

#[test]
fn claim_release_on_a_local_project_refuses_with_the_text_of_claim() {
    let p = TempProject::fs("claim-release-fs");
    p.write("speclink/changes/demo/.meta.yaml", UNCLAIMED_META);
    let (claim, release) = (p.run(&["claim", "demo"]), p.run(&["claim", "demo", "--release"]));
    assert!(!claim.status.success() && !release.status.success());
    assert_eq!(stderr_of(&release), stderr_of(&claim), "the same refusal");
    assert!(stderr_of(&release).contains("claim requires a remote store"), "{}", stderr_of(&release));
    assert_eq!(stdout_of(&release), "");
    assert_eq!(
        std::fs::read_to_string(p.dir.join("speclink/changes/demo/.meta.yaml")).unwrap(),
        UNCLAIMED_META,
        "nothing was written"
    );
    // 帶不帶 `--json`、認領或釋放，本機專案都一樣：非零結束、stdout 沒有 JSON。
    assert_eq!(stdout_of(&claim), "");
    for argv in [&["claim", "demo", "--json"][..], &["claim", "demo", "--release", "--json"]] {
        let out = p.run(argv);
        assert!(!out.status.success(), "{argv:?}");
        assert_eq!(stdout_of(&out), "", "{argv:?}");
        assert_eq!(stderr_of(&out), stderr_of(&claim), "{argv:?}");
    }
}

// --- language replace／discuss restore：兩模式輸出逐位元相同
//     （spec verb-contract「詞彙文件的寫入動詞」、discussion-docs「討論以 restore 動詞搬回進行中」）---

const LANGUAGE_DOC: &str = "# Language\n\n## 詞彙\n";

#[test]
fn remote_language_replace_matches_fs_output_byte_for_byte() {
    // Scenario「三種執行方式結果相同」的本機與 remote 兩邊：取代與建立各一次。
    let replaced_fs = TempProject::fs("lang-replace-fs");
    replaced_fs.write("speclink/LANGUAGE.md", "# Old\n");
    let created_fs = TempProject::fs("lang-create-fs");

    for (fs, created, tag) in [(&replaced_fs, false, "lang-replace-remote"), (&created_fs, true, "lang-create-remote")] {
        let mock = mock_server(vec![("PUT", "/language", 200, serde_json::json!({ "created": created }).to_string())]);
        let remote = TempProject::remote(tag, &mock.base, "backend");

        let fs_json = fs.run_stdin(&["language", "replace", "--stdin", "--json"], LANGUAGE_DOC);
        let remote_json = remote.run_stdin(&["language", "replace", "--stdin", "--json"], LANGUAGE_DOC);
        assert!(fs_json.status.success(), "fs stderr: {}", stderr_of(&fs_json));
        assert!(remote_json.status.success(), "remote stderr: {}", stderr_of(&remote_json));
        assert_eq!(stdout_of(&remote_json), stdout_of(&fs_json), "--json parity (created: {created})");
        assert_eq!(json_of(&remote_json), serde_json::json!({ "created": created }));
        // The request carries the whole document, as given.
        let sent: serde_json::Value = serde_json::from_str(&mock.find("PUT", "/language").body).unwrap();
        assert_eq!(sent, serde_json::json!({ "content": LANGUAGE_DOC }));
    }

    // The human lines, one per outcome. (The fs documents exist by now, so
    // the fs side of "created" comes from a fresh project.)
    let fresh_fs = TempProject::fs("lang-create-fs-human");
    for (fs, created, tag) in [(&replaced_fs, false, "lang-replace-remote-h"), (&fresh_fs, true, "lang-create-remote-h")] {
        let mock = mock_server(vec![("PUT", "/language", 200, serde_json::json!({ "created": created }).to_string())]);
        let remote = TempProject::remote(tag, &mock.base, "backend");
        let fs_out = fs.run_stdin(&["language", "replace", "--stdin"], LANGUAGE_DOC);
        let remote_out = remote.run_stdin(&["language", "replace", "--stdin"], LANGUAGE_DOC);
        assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "human parity (created: {created})");
        assert_eq!(stderr_of(&remote_out), "");
    }
    assert_eq!(
        stdout_of(&replaced_fs.run_stdin(&["language", "replace", "--stdin"], LANGUAGE_DOC)),
        "✓ Replaced the LANGUAGE document\n"
    );
}

#[test]
fn remote_language_replace_refusals_end_non_zero_with_the_servers_line() {
    // 空內容（400）、沒有寫入權限（403）：非零結束、stdout 沒有輸出、訊息是 Server 給的。
    let rows: [(u16, &str, &str); 2] = [
        (400, "invalid_argument", "the LANGUAGE document content is empty — give the whole document on stdin"),
        (403, "permission_denied", "your role in project 'demo' is reader; this action needs the editor role"),
    ];
    for (status, reason, message) in rows {
        let body = serde_json::json!({ "status": status, "reason": reason, "message": message }).to_string();
        let mock = mock_server(vec![("PUT", "/language", status, body)]);
        let remote = TempProject::remote(&format!("lang-replace-{status}"), &mock.base, "backend");
        let stdin = if status == 400 { "   \n" } else { LANGUAGE_DOC };
        let out = remote.run_stdin(&["language", "replace", "--stdin"], stdin);
        assert!(!out.status.success(), "{status}");
        assert_eq!(stdout_of(&out), "", "{status}");
        assert!(stderr_of(&out).contains(message), "{status}: {}", stderr_of(&out));
    }
    // 本機的空內容同樣非零結束。
    let fs = TempProject::fs("lang-replace-empty-fs");
    let out = fs.run_stdin(&["language", "replace", "--stdin"], "   \n");
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("empty"), "{}", stderr_of(&out));
}

#[test]
fn remote_language_replace_against_an_older_server_says_to_update_the_server() {
    // 舊版 Server 沒有 PUT /language：回它自己的 404，不是引擎的錯誤外殼。
    let mock = mock_server(vec![("PUT", "/language", 404, r#"{"error":{"code":"not_found","message":"找不到該路徑"}}"#.into())]);
    let remote = TempProject::remote("lang-replace-old", &mock.base, "backend");
    let out = remote.run_stdin(&["language", "replace", "--stdin"], LANGUAGE_DOC);
    assert!(!out.status.success());
    assert_eq!(stdout_of(&out), "");
    assert!(
        stderr_of(&out).contains("this server does not support language replace — update the server"),
        "{}",
        stderr_of(&out)
    );
}

const RESTORE_RECORD: &str = "---\ntopic: Demo topic\nslug: demo-topic\nstatus: concluded\ncreated: 2026-11-10\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: ship it\n";

#[test]
fn remote_discuss_restore_matches_fs_output_byte_for_byte() {
    // Scenario「remote 模式與宿主套件同語意」的本機與 remote 兩邊。
    let restored = serde_json::json!({ "slug": "demo-topic", "restoredFrom": "2026-11-10-demo-topic.md" }).to_string();
    for (args, tag) in [
        (&["discuss", "restore", "demo-topic"][..], "restore-human"),
        (&["discuss", "restore", "demo-topic", "--json"][..], "restore-json"),
    ] {
        let fs = TempProject::fs(&format!("{tag}-fs"));
        fs.write("speclink/discussions/archive/2026-11-10-demo-topic.md", RESTORE_RECORD);
        let mock = mock_server(vec![("POST", "/discussions/demo-topic/restore", 200, restored.clone())]);
        let remote = TempProject::remote(&format!("{tag}-remote"), &mock.base, "backend");

        let fs_out = fs.run(args);
        let remote_out = remote.run(args);

        assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
        assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "{args:?}");
        assert_eq!(stderr_of(&remote_out), "");
        mock.find("POST", "/discussions/demo-topic/restore");
        if args.contains(&"--json") {
            assert_eq!(
                json_of(&remote_out),
                serde_json::json!({ "slug": "demo-topic", "restoredFrom": "2026-11-10-demo-topic.md" })
            );
        } else {
            assert_eq!(
                stdout_of(&remote_out),
                "✓ Restored discussion: demo-topic\n  From: 2026-11-10-demo-topic.md\n"
            );
        }
    }
}

#[test]
fn remote_discuss_restore_refusals_end_non_zero_like_fs_mode() {
    // 已有進行中的記錄（409 refused）與沒有封存的記錄（404 not_found）：兩模式都非零結束，
    // stdout 沒有輸出，stderr 是引擎的那一行。
    let fs = TempProject::fs("restore-refused-fs");
    fs.write("speclink/discussions/archive/2026-11-10-demo-topic.md", RESTORE_RECORD);
    fs.write("speclink/discussions/demo-topic.md", RESTORE_RECORD);
    for (slug, status, reason) in [("demo-topic", 409, "refused"), ("ghost", 404, "not_found")] {
        let fs_out = fs.run(&["discuss", "restore", slug]);
        assert!(!fs_out.status.success(), "{slug}");
        assert_eq!(stdout_of(&fs_out), "", "{slug}");
        // The server answers with the engine's own line; take it from fs mode.
        let line = stderr_of(&fs_out);
        let message = line.trim().trim_start_matches("Error: ").trim_start_matches("error: ").to_string();
        let body = serde_json::json!({ "status": status, "reason": reason, "message": message }).to_string();
        let path: &'static str = if slug == "ghost" { "/discussions/ghost/restore" } else { "/discussions/demo-topic/restore" };
        let mock = mock_server(vec![("POST", path, status, body)]);
        let remote = TempProject::remote(&format!("restore-refused-{slug}"), &mock.base, "backend");

        let remote_out = remote.run(&["discuss", "restore", slug]);

        assert!(!remote_out.status.success(), "{slug}");
        assert_eq!(stdout_of(&remote_out), "", "{slug}");
        assert!(stderr_of(&remote_out).contains(&message), "{slug}: {} vs {message}", stderr_of(&remote_out));
    }
}

#[test]
fn remote_discuss_restore_against_an_older_server_says_to_update_the_server() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions/demo-topic/restore",
        404,
        r#"{"error":{"code":"not_found","message":"找不到該路徑"}}"#.into(),
    )]);
    let remote = TempProject::remote("restore-old", &mock.base, "backend");
    let out = remote.run(&["discuss", "restore", "demo-topic", "--json"]);
    assert!(!out.status.success());
    assert_eq!(stdout_of(&out), "");
    assert!(
        stderr_of(&out).contains("this server does not support discuss restore — update the server"),
        "{}",
        stderr_of(&out)
    );
}

#[test]
fn remote_discuss_restore_of_a_dot_name_is_an_invalid_slug_and_sends_nothing() {
    // `.` 與 `..` 當不成路徑的一段：Server 對那條路徑回的是它自己的 404，會被讀成
    // 「這台 Server 不支援」。用戶端先擋，訊息和本機模式同一句。
    let mock = mock_server(vec![]);
    let remote = TempProject::remote("restore-dot", &mock.base, "backend");
    let fs = TempProject::fs("restore-dot-fs");
    for slug in [".", ".."] {
        let fs_out = fs.run(&["discuss", "restore", slug]);
        let remote_out = remote.run(&["discuss", "restore", slug]);
        assert!(!fs_out.status.success() && !remote_out.status.success(), "{slug}");
        assert_eq!(stdout_of(&remote_out), "", "{slug}");
        assert_eq!(stderr_of(&remote_out), stderr_of(&fs_out), "{slug}: the same line in both modes");
        assert!(stderr_of(&remote_out).contains("invalid slug"), "{slug}: {}", stderr_of(&remote_out));
    }
    let sent = mock.captured.lock().unwrap();
    assert!(sent.iter().all(|c| !c.path.contains("/discussions")), "no restore request went out: {sent:?}");
}

// --- discuss set-cut：兩模式輸出逐位元相同
//     （spec discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」、server-verb-api「改寫結論一刀變更名稱的端點」）---

const CUT_RECORD: &str = "---\ntopic: Talk\nslug: talk-a\nstatus: promoted\npromoted_to: b\ncreated: 2026-11-10\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: 分刀。\n\n- **cut 1 `a`**: 第一刀\n- **cut 3 `name-a`**: 第三刀\n";

#[test]
fn remote_discuss_set_cut_matches_fs_output_byte_for_byte() {
    // Scenario「remote 模式與宿主套件同語意」的本機與 remote 兩邊：寫入與沒有寫入各一次。
    let rows: [(&[&str], serde_json::Value, &str); 4] = [
        (
            &["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d"],
            serde_json::json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c", "d"], "previousChanges": ["name-a"], "unpromoted": ["c", "d"], "changed": true }),
            "set-cut-human",
        ),
        (
            &["discuss", "set-cut", "talk-a", "Cut 3", "b", "c", "d", "--json"],
            serde_json::json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c", "d"], "previousChanges": ["name-a"], "unpromoted": ["c", "d"], "changed": true }),
            "set-cut-json",
        ),
        (
            &["discuss", "set-cut", "talk-a", "cut 3", "name-a"],
            serde_json::json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["name-a"], "previousChanges": ["name-a"], "unpromoted": ["name-a"], "changed": false }),
            "set-cut-same",
        ),
        (
            &["discuss", "set-cut", "talk-a", "cut 1", "a", "--no-color"],
            serde_json::json!({ "slug": "talk-a", "cut": "cut 1", "changes": ["a"], "previousChanges": ["a"], "unpromoted": ["a"], "changed": false }),
            "set-cut-same-plain",
        ),
    ];
    for (args, response, tag) in rows {
        let fs = TempProject::fs(&format!("{tag}-fs"));
        fs.write("speclink/discussions/talk-a.md", CUT_RECORD);
        let mock = mock_server(vec![("POST", "/discussions/talk-a/set-cut", 200, response.to_string())]);
        let remote = TempProject::remote(&format!("{tag}-remote"), &mock.base, "backend");

        let fs_out = fs.run(args);
        let remote_out = remote.run(args);

        assert!(fs_out.status.success(), "fs stderr: {}", stderr_of(&fs_out));
        assert!(remote_out.status.success(), "remote stderr: {}", stderr_of(&remote_out));
        assert_eq!(stdout_of(&remote_out), stdout_of(&fs_out), "{args:?}");
        assert_eq!(stderr_of(&remote_out), "");
        if args.contains(&"--json") {
            assert_eq!(json_of(&remote_out), json_of(&fs_out), "{args:?}");
        }
        // The request carries the cut as given and the names in order.
        let sent: serde_json::Value = serde_json::from_str(&mock.find("POST", "/discussions/talk-a/set-cut").body).unwrap();
        let names: Vec<&str> = args[4..].iter().copied().filter(|a| !a.starts_with("--")).collect();
        assert_eq!(sent, serde_json::json!({ "cut": args[3], "changes": names }), "{args:?}");
    }
}

#[test]
fn remote_discuss_set_cut_refusals_end_non_zero_like_fs_mode() {
    // 找不到那一刀（404）、已封存（409）、名稱不合格（400）：兩模式都非零結束，
    // stdout 沒有輸出，stderr 是引擎的那一行。
    let fs = TempProject::fs("set-cut-refused-fs");
    fs.write("speclink/discussions/talk-a.md", CUT_RECORD);
    fs.write("speclink/discussions/archive/2026-11-10-old-talk.md", &CUT_RECORD.replace("talk-a", "old-talk"));
    let rows: [(&[&str], &'static str, u16, &str); 3] = [
        (&["discuss", "set-cut", "talk-a", "cut 9", "add-x"], "/discussions/talk-a/set-cut", 404, "not_found"),
        (&["discuss", "set-cut", "old-talk", "cut 1", "add-x"], "/discussions/old-talk/set-cut", 409, "refused"),
        (&["discuss", "set-cut", "talk-a", "cut 1", "Add X"], "/discussions/talk-a/set-cut", 400, "invalid_argument"),
    ];
    for (args, path, status, reason) in rows {
        let fs_out = fs.run(args);
        assert!(!fs_out.status.success(), "{args:?}");
        assert_eq!(stdout_of(&fs_out), "", "{args:?}");
        let line = stderr_of(&fs_out);
        let message = line.trim().trim_start_matches("Error: ").trim_start_matches("error: ").to_string();
        let body = serde_json::json!({ "status": status, "reason": reason, "message": message }).to_string();
        let mock = mock_server(vec![("POST", path, status, body)]);
        let remote = TempProject::remote(&format!("set-cut-refused-{status}"), &mock.base, "backend");

        let remote_out = remote.run(args);

        assert!(!remote_out.status.success(), "{args:?}");
        assert_eq!(stdout_of(&remote_out), "", "{args:?}");
        assert!(stderr_of(&remote_out).contains(&message), "{args:?}: {} vs {message}", stderr_of(&remote_out));
    }
}

#[test]
fn remote_discuss_set_cut_against_an_older_server_says_to_update_the_server() {
    // 舊版 Server 沒有這個端點：回沒有引擎 reason 的 404。
    let mock = mock_server(vec![(
        "POST",
        "/discussions/talk-a/set-cut",
        404,
        r#"{"error":{"code":"not_found","message":"找不到該路徑"}}"#.into(),
    )]);
    let remote = TempProject::remote("set-cut-old", &mock.base, "backend");
    let out = remote.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "--json"]);
    assert!(!out.status.success());
    assert_eq!(stdout_of(&out), "");
    assert!(
        stderr_of(&out).contains("this server does not support discuss set-cut — update the server"),
        "{}",
        stderr_of(&out)
    );
}

#[test]
fn remote_discuss_set_cut_of_a_dot_name_is_an_invalid_slug_and_sends_nothing() {
    let mock = mock_server(vec![]);
    let remote = TempProject::remote("set-cut-dot", &mock.base, "backend");
    let fs = TempProject::fs("set-cut-dot-fs");
    for slug in [".", ".."] {
        let fs_out = fs.run(&["discuss", "set-cut", slug, "cut 1", "b"]);
        let remote_out = remote.run(&["discuss", "set-cut", slug, "cut 1", "b"]);
        assert!(!fs_out.status.success() && !remote_out.status.success(), "{slug}");
        assert_eq!(stdout_of(&remote_out), "", "{slug}");
        assert_eq!(stderr_of(&remote_out), stderr_of(&fs_out), "{slug}: the same line in both modes");
        assert!(stderr_of(&remote_out).contains("invalid slug"), "{slug}: {}", stderr_of(&remote_out));
    }
    let caps = mock.captured.lock().unwrap();
    assert!(!caps.iter().any(|c| c.path.contains("set-cut")), "nothing was sent: {caps:?}");
}

#[test]
fn remote_discuss_set_cut_does_not_read_a_response_without_changed_as_nothing_written() {
    // `changed` 是必填（design D5）：回應少了它時不能印成「already lists」。
    let body = serde_json::json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["b"], "previousChanges": ["name-a"], "unpromoted": [] });
    let mock = mock_server(vec![("POST", "/discussions/talk-a/set-cut", 200, body.to_string())]);
    let remote = TempProject::remote("set-cut-no-changed", &mock.base, "backend");

    let out = remote.run(&["discuss", "set-cut", "talk-a", "cut 3", "b"]);

    assert!(!out.status.success(), "stdout: {}", stdout_of(&out));
    assert_eq!(stdout_of(&out), "");
    assert!(!stderr_of(&out).contains("already lists"), "{}", stderr_of(&out));
}
