//! Remote write-path verbs against a capturing mock server: success shapes,
//! every 409 reason a write verb can hit, the repo-identity chain
//! (X-Speclink-Repo on every request, repo_mismatch naming both repos), and
//! change→repo attribution behaviors.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

// --- capturing mock verb-contract server ---

#[derive(Clone, Debug)]
struct Captured {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>, // lowercased names
    body: String,
}

impl Captured {
    fn header(&self, name: &str) -> Option<&str> {
        let want = name.to_ascii_lowercase();
        self.headers.iter().find(|(k, _)| *k == want).map(|(_, v)| v.as_str())
    }
}

struct MockServer {
    server: Arc<tiny_http::Server>,
    base: String,
    captured: Arc<Mutex<Vec<Captured>>>,
}

/// The compatible handshake every verb-focused test needs — the binding
/// precedes any verb, so the mock always serves it unless a test overrides
/// the route to probe handshake failures.
const BINDING_BODY: &str = r#"{"actor":{"id":"u_1","name":"Tester"},"project":{"id":"prj_1","key":"demo","name":"Demo"},"repo":{"id":"repo_1","key":"backend","name":"Backend"},"apiVersion":"1","engineVersion":"0.1.0","capabilities":{"events":{"transports":[],"polling":{"url":"/sync-state","etag":true}}}}"#;

/// `GET /changes/{name}` of a change without a stamp, which an archive reads first.
const UNSTAMPED: &str = r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":true,"applyRequires":[],"artifacts":[],"review":{"state":"none"},"verify":{"state":"none"}}"#;

/// Routes: (method, path after the project base — query ignored, status, body).
/// The binding handshake route and, for a test that archives, the change are
/// injected automatically unless the test declares its own.
fn mock_server(mut routes: Vec<(&'static str, &'static str, u16, String)>) -> MockServer {
    if !routes.iter().any(|(_, suffix, _, _)| *suffix == "/binding") {
        routes.push(("GET", "/binding", 200, BINDING_BODY.to_string()));
    }
    if let Some(route) = unstamped_change(&routes) {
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
            let cap = Captured {
                method: req.method().to_string(),
                path: path.clone(),
                query,
                headers: req
                    .headers()
                    .iter()
                    .map(|h| (h.field.to_string().to_ascii_lowercase(), h.value.to_string()))
                    .collect(),
                body,
            };
            sink.lock().unwrap().push(cap);
            let hit = routes.iter().find(|(m, suffix, _, _)| {
                req.method().to_string() == *m
                    && path == format!("/api/speclink/v1/projects/demo{suffix}")
            });
            let (status, body) = match hit {
                Some((_, _, status, body)) => (*status, body.clone()),
                None => (
                    404,
                    r#"{"reason":"not_found","message":"no route","resource":"route","name":"?"}"#
                        .to_string(),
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

/// The change that `routes` archive, without a stamp, when they do not give it.
pub(crate) fn unstamped_change(
    routes: &[(&'static str, &'static str, u16, String)],
) -> Option<(&'static str, &'static str, u16, String)> {
    let change = routes.iter().find_map(|(_, suffix, _, _)| suffix.strip_suffix("/archive"))?;
    let given = !change.starts_with("/changes/") || routes.iter().any(|(_, suffix, _, _)| *suffix == change);
    (!given).then(|| ("GET", change, 200, UNSTAMPED.to_string()))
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

// --- throwaway remote project ---

struct TempProject {
    dir: PathBuf,
}

impl TempProject {
    fn remote(tag: &str, url: &str, repo: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!(
            "speclink-cli-remote-write-{tag}-{}",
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

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
        cmd.args(args)
            .current_dir(&self.dir)
            .env_remove("SPECLINK_LOCALE")
            .env_remove("SPECLINK_SPEC_LOCALE")
            .env_remove("SPECLINK_TDD")
            .env_remove("SPECLINK_AUDIT")
            .env_remove("SPECLINK_STORE_URL")
            .env("SPECLINK_TOKEN", "tok");
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().expect("run speclink binary")
    }

    fn run_stdin(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = self
            .cmd(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn speclink binary");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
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

// --- new change: attribution to the current repo ---

#[test]
fn new_change_posts_with_repo_header_and_name() {
    let mock = mock_server(vec![(
        "POST",
        "/changes",
        201,
        r#"{"name":"demo","schema":"spec-driven","repo":"backend","lifecycle":"drafting"}"#.into(),
    )]);
    let p = TempProject::remote("new-change", &mock.base, "backend");
    let out = p.run(&["new", "change", "demo", "--agent", "claude"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("Created change: demo"), "stdout: {}", stdout_of(&out));

    let cap = mock.find("POST", "/changes");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"), "creation carries the repo identity");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["name"], "demo");
    assert_eq!(body["agent"], "claude");
    // No local spec tree appears — the change lives on the server.
    assert!(!p.dir.join("speclink").exists(), "no local speclink/ tree in remote mode");
}

#[test]
fn new_change_conflict_reports_already_exists() {
    let mock = mock_server(vec![(
        "POST",
        "/changes",
        409,
        r#"{"status":409,"reason":"refused","message":"name already in use — pick another"}"#.into(),
    )]);
    let p = TempProject::remote("new-change-conflict", &mock.base, "backend");
    let out = p.run(&["new", "change", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("already in use"), "stderr: {}", stderr_of(&out));
}

// --- list: repo filtering is server-side, keyed by the request header ---

#[test]
fn list_carries_repo_header_and_prints_only_the_servers_changes() {
    // The server (which filters by repo) returns only backend's change; the
    // CLI adds nothing of its own.
    let mock = mock_server(vec![(
        "GET",
        "/changes",
        200,
        r#"{"changes":[{"name":"backend-change","status":"in-progress","completedTasks":0,"totalTasks":2,"repo":"backend","lifecycle":"ready"}]}"#.into(),
    )]);
    let p = TempProject::remote("list-filter", &mock.base, "backend");
    let out = p.run(&["list", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    let names: Vec<&str> = payload["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["backend-change"], "another repo's change never appears");
    let cap = mock.find("GET", "/changes");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"), "list carries the repo for server-side filtering");
}

// --- new artifact: If-Match create-only write ---

#[test]
fn new_artifact_puts_content_with_if_match_zero() {
    let mock = mock_server(vec![(
        "PUT",
        "/changes/demo/artifacts/design",
        200,
        r#"{"artifact":"design","version":1}"#.into(),
    )]);
    let p = TempProject::remote("new-artifact", &mock.base, "backend");
    let out = p.run_stdin(
        &["new", "artifact", "design", "--change", "demo", "--stdin"],
        "## Context\n\nDesign body\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    let cap = mock.find("PUT", "/changes/demo/artifacts/design");
    assert_eq!(cap.header("if-match"), Some("0"), "creation asserts the artifact does not exist yet");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert!(
        body["content"].as_str().unwrap().contains("Design body"),
        "PUT carries the full document"
    );
}

#[test]
fn new_artifact_force_writes_back_the_whole_document_at_the_version_read() {
    // propose-skill「remote 模式下修正 artifact」、ingest-skill「remote 模式下更新提案」：
    // 整份寫回先讀出目前的版本，PUT 帶 If-Match 為那個版本、內容是完整的新全文。
    let mock = mock_server(vec![
        (
            "GET",
            "/changes/demo/artifacts/design",
            200,
            r###"{"artifact":"design","content":"## Context\n\nOld body\n","version":7}"###.into(),
        ),
        (
            "PUT",
            "/changes/demo/artifacts/design",
            200,
            r#"{"artifact":"design","version":8}"#.into(),
        ),
    ]);
    let p = TempProject::remote("new-artifact-force", &mock.base, "backend");
    let full = "## Context\n\nOld body\n\n## Decisions\n\nNew decision\n";
    let out = p.run_stdin(&["new", "artifact", "design", "--change", "demo", "--stdin", "--force"], full);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("✓ Created design"), "the fs-mode success line");

    let cap = mock.find("PUT", "/changes/demo/artifacts/design");
    assert_eq!(cap.header("if-match"), Some("7"), "the write asserts the version it replaces");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["content"].as_str(), Some(full), "PUT carries the whole new document");
}

#[test]
fn artifact_version_conflict_suggests_rereading() {
    let mock = mock_server(vec![(
        "PUT",
        "/changes/demo/artifacts/design",
        409,
        r#"{"status":409,"reason":"revision_conflict","message":"stale"}"#.into(),
    )]);
    let p = TempProject::remote("artifact-conflict", &mock.base, "backend");
    let out = p.run_stdin(
        &["new", "artifact", "design", "--change", "demo", "--stdin"],
        "content",
    );
    assert!(!out.status.success());
    let stderr = stderr_of(&out);
    assert!(stderr.contains("re-read"), "stderr: {stderr}");
    assert!(!stderr.contains("409"), "no bare status: {stderr}");
}

#[test]
fn artifact_write_by_non_owner_reports_ownership_lost() {
    let mock = mock_server(vec![(
        "PUT",
        "/changes/demo/artifacts/design",
        409,
        r#"{"status":409,"reason":"refused","message":"change is held by chiang — coordinate, or re-claim if it was released"}"#.into(),
    )]);
    let p = TempProject::remote("artifact-owner", &mock.base, "backend");
    let out = p.run_stdin(
        &["new", "artifact", "design", "--change", "demo", "--stdin"],
        "content",
    );
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("chiang"), "stderr: {}", stderr_of(&out));
}

// --- task done ---

#[test]
fn task_done_posts_and_prints_fs_parity_json() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/tasks/3/done",
        200,
        r#"{"change":"demo","taskId":"3","taskDesc":"1.3 Third","status":"done","alreadyDone":false,"tasksVersion":7}"#.into(),
    )]);
    let p = TempProject::remote("task-done", &mock.base, "backend");
    let out = p.run(&["task", "done", "3", "--change", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    // fs parity: compact single-line JSON with exactly these keys.
    let payload: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).unwrap();
    let keys: Vec<&str> = payload.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert_eq!(keys, vec!["change", "status", "task_desc", "task_id"]);
    assert_eq!(payload["task_desc"], "1.3 Third");

    let cap = mock.find("POST", "/changes/demo/tasks/3/done");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
}

#[test]
fn task_done_during_ingest_says_wait() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/tasks/3/done",
        409,
        r#"{"status":409,"reason":"refused","message":"change is busy — wait for the in-flight operation to finish, then retry"}"#.into(),
    )]);
    let p = TempProject::remote("task-busy", &mock.base, "backend");
    let out = p.run(&["task", "done", "3", "--change", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("wait"), "stderr: {}", stderr_of(&out));
}

// --- task undone ---

#[test]
fn task_undone_posts_empty_body_and_prints_fs_parity_json() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/tasks/3/undone",
        200,
        r#"{"change":"demo","taskId":"3","taskDesc":"1.3 Third","status":"undone","alreadyUndone":false,"tasksVersion":8}"#.into(),
    )]);
    let p = TempProject::remote("task-undone", &mock.base, "backend");
    let out = p.run(&["task", "undone", "3", "--change", "demo", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    // fs parity: byte-identical compact single-line payload (keys and order included).
    assert_eq!(
        stdout_of(&out),
        "{\"change\":\"demo\",\"status\":\"undone\",\"task_desc\":\"1.3 Third\",\"task_id\":\"3\"}\n"
    );

    let cap = mock.find("POST", "/changes/demo/tasks/3/undone");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
    // Unchecking records no touched files — the body is an empty JSON object.
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body, serde_json::json!({}), "request body must be an empty object: {}", cap.body);
}

#[test]
fn task_undone_human_output_matches_fs_mode() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/tasks/3/undone",
        200,
        r#"{"change":"demo","taskId":"3","taskDesc":"1.3 Third","status":"undone","alreadyUndone":false,"tasksVersion":8}"#.into(),
    )]);
    let p = TempProject::remote("task-undone-human", &mock.base, "backend");
    let out = p.run(&["task", "undone", "3", "--change", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ Task 3 marked as not done: 1.3 Third\n");
}

#[test]
fn task_undone_already_translates_to_already_not_done_error() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/tasks/3/undone",
        200,
        r#"{"change":"demo","taskId":"3","taskDesc":"1.3 Third","status":"undone","alreadyUndone":true,"tasksVersion":8}"#.into(),
    )]);
    let p = TempProject::remote("task-undone-already", &mock.base, "backend");
    let out = p.run(&["task", "undone", "3", "--change", "demo"]);
    assert!(!out.status.success(), "alreadyUndone must exit non-zero");
    assert_eq!(stderr_of(&out), "Error: Task 3 is already not done\n");
    assert_eq!(stdout_of(&out), "");
}

// --- claim: atomicity outcomes and the repo chain ---

#[test]
fn claim_success_reports_the_claim() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/claim",
        200,
        r#"{"claimed":true,"claimedBy":"me","statusVersion":5}"#.into(),
    )]);
    let p = TempProject::remote("claim-ok", &mock.base, "backend");
    let out = p.run(&["claim", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("demo"), "stdout: {}", stdout_of(&out));
    let cap = mock.find("POST", "/changes/demo/claim");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
}

#[test]
fn claim_preempted_names_the_holder() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/claim",
        409,
        r#"{"status":409,"reason":"refused","message":"change is held by chiang — coordinate, or re-claim if it was released"}"#.into(),
    )]);
    let p = TempProject::remote("claim-lost", &mock.base, "backend");
    let out = p.run(&["claim", "demo"]);
    assert!(!out.status.success());
    let stderr = stderr_of(&out);
    assert!(stderr.contains("chiang"), "holder named: {stderr}");
    assert!(!stderr.contains("409"), "no bare status: {stderr}");
}

#[test]
fn claim_in_wrong_repo_names_both_repos() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/add-rate-limit/claim",
        403,
        r#"{"status":409,"reason":"refused","message":"change belongs to repo 'backend' but you are 'frontend' — run this verb from the owning repo"}"#.into(),
    )]);
    let p = TempProject::remote("claim-mismatch", &mock.base, "frontend");
    let out = p.run(&["claim", "add-rate-limit"]);
    assert!(!out.status.success());
    let stderr = stderr_of(&out);
    assert!(stderr.contains("backend"), "owning repo named: {stderr}");
    assert!(stderr.contains("frontend"), "current repo named: {stderr}");
}

#[test]
fn claim_while_gate_pending_points_at_the_approver() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/claim",
        409,
        r#"{"status":409,"reason":"refused","message":"waiting for proposal approval in the team system — ask the approver"}"#.into(),
    )]);
    let p = TempProject::remote("claim-gate", &mock.base, "backend");
    let out = p.run(&["claim", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("approval"), "stderr: {}", stderr_of(&out));
}

// --- archive: check-all-then-apply outcomes ---

#[test]
fn archive_success_reports_archived() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/archive",
        200,
        r#"{"archived":true,"change":"demo","specs":[{"capability":"cap-a","version":6}]}"#.into(),
    )]);
    let p = TempProject::remote("archive-ok", &mock.base, "backend");
    let out = p.run(&["archive", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("demo"), "stdout: {}", stdout_of(&out));
}

#[test]
fn archive_with_open_tasks_counts_the_remainder() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/archive",
        409,
        r#"{"status":409,"reason":"refused","message":"3 task(s) still open — finish them before archiving"}"#.into(),
    )]);
    let p = TempProject::remote("archive-tasks", &mock.base, "backend");
    let out = p.run(&["archive", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains('3'), "stderr: {}", stderr_of(&out));
}

#[test]
fn archive_spec_conflict_names_the_capabilities() {
    let mock = mock_server(vec![(
        "POST",
        "/changes/demo/archive",
        409,
        r#"{"status":409,"reason":"refused","message":"canonical spec(s) cap-a moved since propose — resolve in the team system, then retry"}"#.into(),
    )]);
    let p = TempProject::remote("archive-conflict", &mock.base, "backend");
    let out = p.run(&["archive", "demo"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("cap-a"), "stderr: {}", stderr_of(&out));
}

// --- archive flags (remote-archive-flags) ---

/// The handshake of a server that does the archive flags.
fn binding_with_archive_flags() -> String {
    BINDING_BODY.replacen(r#""capabilities":{"#, r#""capabilities":{"archiveFlags":true,"#, 1)
}

const ARCHIVED: &str = r#"{"specs":[],"datedName":"2026-12-26-demo","snapshotCreated":false,"archivedDiscussions":[],"evidenceRecorded":true}"#;

const ARCHIVE_FLAGS: [(&str, &str); 3] = [
    ("--skip-specs", "skipSpecs=true"),
    ("--no-validate", "noValidate=true"),
    ("--mark-tasks-complete", "markTasksComplete=true"),
];

/// A mock that answers the archive, with this handshake.
fn archive_mock(binding: String) -> MockServer {
    mock_server(vec![("GET", "/binding", 200, binding), ("POST", "/changes/demo/archive", 200, ARCHIVED.into())])
}

#[test]
fn archive_flags_travel_to_a_server_that_declares_them() {
    for (flag, param) in ARCHIVE_FLAGS {
        let mock = archive_mock(binding_with_archive_flags());
        let p = TempProject::remote(&format!("archive-flag{flag}"), &mock.base, "backend");
        let out = p.run(&["archive", "demo", flag, "-y"]);
        assert!(out.status.success(), "{flag}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "✓ Archived: demo → 2026-12-26-demo\n", "the local mode's line");
        let query = mock.find("POST", "/changes/demo/archive").query;
        assert_eq!(query, format!("carryReview=false&carryVerify=false&{param}"), "{flag} and no other");
    }

    let mock = archive_mock(binding_with_archive_flags());
    let p = TempProject::remote("archive-flags-all", &mock.base, "backend");
    let mut args = vec!["archive", "demo", "--carry-review", "--carry-verify"];
    args.extend(ARCHIVE_FLAGS.map(|(flag, _)| flag));
    assert!(p.run(&args).status.success());
    assert_eq!(
        mock.find("POST", "/changes/demo/archive").query,
        "carryReview=true&carryVerify=true&skipSpecs=true&noValidate=true&markTasksComplete=true"
    );
}

#[test]
fn archive_flags_on_a_server_that_does_not_declare_them_archive_nothing() {
    // 「Server 太舊時不誤封存」：沒有宣告、或宣告 false，都在送出封存之前拒絕。
    let declares_false =
        binding_with_archive_flags().replace(r#""archiveFlags":true"#, r#""archiveFlags":false"#);
    for binding in [BINDING_BODY.to_string(), declares_false] {
        for asked in [
            vec!["--skip-specs"],
            vec!["--no-validate"],
            vec!["--mark-tasks-complete"],
            vec!["--skip-specs", "--mark-tasks-complete"],
        ] {
            let mock = archive_mock(binding.clone());
            let p = TempProject::remote(&format!("archive-old{}", asked.concat()), &mock.base, "backend");
            let mut args = vec!["archive", "demo", "-y", "--carry-review"];
            args.extend(&asked);

            let out = p.run(&args);

            assert_eq!(out.status.code(), Some(1));
            assert_eq!(stdout_of(&out), "");
            // One line that names the flags the user gave, and only those.
            assert_eq!(
                stderr_of(&out),
                format!(
                    "Error: this server does not support archive {} — nothing was archived; update the server first\n",
                    asked.join(" ")
                )
            );
            let sent: Vec<String> = mock.captured.lock().unwrap().iter().map(|c| c.path.clone()).collect();
            assert!(sent.iter().all(|path| path.ends_with("/binding")), "only the handshake left: {sent:?}");
        }
    }
}

#[test]
fn archive_without_the_flags_is_the_same_on_every_server() {
    // 「Server 太舊但沒有帶旗標」
    for (tag, binding) in [("old", BINDING_BODY.to_string()), ("new", binding_with_archive_flags())] {
        let mock = archive_mock(binding);
        let p = TempProject::remote(&format!("archive-no-flag-{tag}"), &mock.base, "backend");
        let out = p.run(&["archive", "demo", "-y"]);
        assert_eq!(out.status.code(), Some(0), "{}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "✓ Archived: demo → 2026-12-26-demo\n");
        assert_eq!(stderr_of(&out), "");
        assert_eq!(mock.find("POST", "/changes/demo/archive").query, "carryReview=false&carryVerify=false");
    }
}

#[test]
fn a_hosts_refusal_of_an_archive_flag_is_printed_as_it_is() {
    // 「宿主拒絕跳過檢查」
    let mock = mock_server(vec![
        ("GET", "/binding", 200, binding_with_archive_flags()),
        (
            "POST",
            "/changes/demo/archive",
            409,
            r#"{"status":409,"reason":"refused","message":"封存要套用規格"}"#.into(),
        ),
    ]);
    let p = TempProject::remote("archive-host-refusal", &mock.base, "backend");
    let out = p.run(&["archive", "demo", "--skip-specs", "-y"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!((stdout_of(&out).as_str(), stderr_of(&out).as_str()), ("", "Error: 封存要套用規格\n"));
}

// --- new artifact spec: the new-capability declaration (remote-archive-flags) ---

#[test]
fn new_artifact_spec_says_whether_the_user_declared_a_new_capability() {
    for (flags, declared) in [(vec![], false), (vec!["--new"], true)] {
        let mock = mock_server(vec![(
            "PUT",
            "/changes/demo/artifacts/specs/token-rotation",
            200,
            r#"{"artifact":"specs/token-rotation","version":1}"#.into(),
        )]);
        let p = TempProject::remote(&format!("spec-declares-{declared}"), &mock.base, "backend");
        let mut args = vec!["new", "artifact", "spec", "token-rotation", "--change", "demo", "--stdin"];
        args.extend(&flags);
        let out = p.run_stdin(&args, "## ADDED Requirements\n");
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "✓ Created spec: specs/token-rotation\n  Content validated ✓\n");
        let cap = mock.find("PUT", "/changes/demo/artifacts/specs/token-rotation");
        let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
        assert_eq!(body, serde_json::json!({ "content": "## ADDED Requirements\n", "newCapability": declared }));
    }
}

#[test]
fn the_naming_gates_refusal_is_printed_as_it_is() {
    let refusal = "Capability 'authentication' is not in the canonical specs.\nIf this really is a new capability, re-run with --new.";
    let mock = mock_server(vec![(
        "PUT",
        "/changes/demo/artifacts/specs/authentication",
        409,
        serde_json::json!({ "status": 409, "reason": "refused", "message": refusal }).to_string(),
    )]);
    for (tag, json) in [("human", vec![]), ("json", vec!["--json"])] {
        let p = TempProject::remote(&format!("naming-gate-{tag}"), &mock.base, "backend");
        let mut args = vec!["new", "artifact", "spec", "authentication", "--change", "demo", "--stdin"];
        args.extend(&json);
        let out = p.run_stdin(&args, "## ADDED Requirements\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!((stdout_of(&out), stderr_of(&out)), (String::new(), format!("Error: {refusal}\n")));
    }
}

#[test]
fn the_other_artifacts_carry_no_new_capability_declaration() {
    for (artifact, path) in [
        ("proposal", "/changes/demo/artifacts/proposal"),
        ("design", "/changes/demo/artifacts/design"),
        ("tasks", "/changes/demo/artifacts/tasks"),
    ] {
        let mock = mock_server(vec![("PUT", path, 200, format!(r#"{{"artifact":"{artifact}","version":1}}"#))]);
        let p = TempProject::remote(&format!("no-declaration-{artifact}"), &mock.base, "backend");
        let out = p.run_stdin(&["new", "artifact", artifact, "--change", "demo", "--new", "--stdin"], "x");
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        assert_eq!(mock.find("PUT", path).body, r#"{"content":"x"}"#);
    }
}

// --- discuss write verbs ---

#[test]
fn discuss_new_posts_the_topic() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions",
        201,
        r#"{"slug":"demo-topic","topic":"Demo topic","path":"discussions/demo-topic.md"}"#.into(),
    )]);
    let p = TempProject::remote("disc-new", &mock.base, "backend");
    let out = p.run(&["discuss", "new", "Demo topic"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("demo-topic"), "stdout: {}", stdout_of(&out));
    let cap = mock.find("POST", "/discussions");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["topic"], "Demo topic");
    assert!(body.get("kind").is_none(), "no kind key without the flag: {body}");
}

#[test]
fn discuss_new_with_kind_posts_the_kind() {
    // add-improve-flow risk：remote 模式建檔不得繞過 kind——旗標隨請求上 wire，
    // 驗證的單一事實來源仍在引擎（server 端）。
    let mock = mock_server(vec![(
        "POST",
        "/discussions",
        201,
        r#"{"slug":"improve-core","topic":"核心結構改進","path":"discussions/improve-core.md"}"#.into(),
    )]);
    let p = TempProject::remote("disc-new-kind", &mock.base, "backend");
    let out = p.run(&["discuss", "new", "核心結構改進", "--slug", "improve-core", "--kind", "improve"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let cap = mock.find("POST", "/discussions");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["kind"], "improve", "the flag rides the create request");
}

#[test]
fn discuss_context_puts_the_content() {
    let mock = mock_server(vec![(
        "PUT",
        "/discussions/demo-topic/context",
        200,
        r#"{"slug":"demo-topic","context":"set"}"#.into(),
    )]);
    let p = TempProject::remote("disc-context", &mock.base, "backend");
    let out = p.run_stdin(&["discuss", "context", "demo-topic", "--stdin"], "Some context\n");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let cap = mock.find("PUT", "/discussions/demo-topic/context");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert!(body["content"].as_str().unwrap().contains("Some context"));
}

#[test]
fn discuss_add_round_posts_mode_and_content() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions/demo-topic/rounds",
        200,
        r#"{"slug":"demo-topic","round":2,"mode":"assumptions"}"#.into(),
    )]);
    let p = TempProject::remote("disc-round", &mock.base, "backend");
    let out = p.run_stdin(
        &["discuss", "add-round", "demo-topic", "--mode", "assumptions", "--stdin"],
        "**Focus**: something\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).contains("round 2"), "stdout: {}", stdout_of(&out));
    let cap = mock.find("POST", "/discussions/demo-topic/rounds");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["mode"], "assumptions");
    assert!(body["content"].as_str().unwrap().contains("Focus"));
}

#[test]
fn discuss_conclude_posts_the_conclusion() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions/demo-topic/conclude",
        200,
        r#"{"slug":"demo-topic","status":"concluded"}"#.into(),
    )]);
    let p = TempProject::remote("disc-conclude", &mock.base, "backend");
    let out = p.run_stdin(&["discuss", "conclude", "demo-topic", "--stdin"], "**Decision**: do it\n");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let cap = mock.find("POST", "/discussions/demo-topic/conclude");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert!(body["content"].as_str().unwrap().contains("Decision"));
    assert!(body.get("hold").is_none(), "不帶 --hold 的 body 與舊 client 相同: {}", cap.body);
}

#[test]
fn discuss_conclude_hold_travels_on_the_wire_and_reports_back() {
    // --hold 進 request body；回應的 held 走同一 render 函式印出保留行。
    let mock = mock_server(vec![(
        "POST",
        "/discussions/demo-topic/conclude",
        200,
        r#"{"held":true}"#.into(),
    )]);
    let p = TempProject::remote("disc-conclude-hold", &mock.base, "backend");
    let out = p.run_stdin(
        &["discuss", "conclude", "demo-topic", "--stdin", "--hold"],
        "**Decision**: cut-b later\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    let cap = mock.find("POST", "/discussions/demo-topic/conclude");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body["hold"], serde_json::json!(true), "body: {}", cap.body);

    let text = stdout_of(&out);
    assert!(text.contains("Held live (a later spin-out is planned)"), "stdout: {text}");
}

// --- discuss discard / link / seal（spec「討論動詞於 remote 模式與本機同語意」）---

#[test]
fn discuss_discard_zero_rounds_deletes_with_fs_parity_output() {
    let mock = mock_server(vec![(
        "DELETE",
        "/discussions/scrap-idea",
        200,
        r#"{"slug":"scrap-idea"}"#.into(),
    )]);
    let p = TempProject::remote("disc-discard", &mock.base, "backend");
    let out = p.run(&["discuss", "discard", "scrap-idea"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(
        stdout_of(&out).contains("Discarded discussion: scrap-idea"),
        "fs-parity human output: {}",
        stdout_of(&out)
    );
    let cap = mock.find("DELETE", "/discussions/scrap-idea");
    assert!(cap.query.contains("force=false"), "no --force sends force=false: {}", cap.query);

    let out = p.run(&["discuss", "discard", "scrap-idea", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({ "slug": "scrap-idea", "status": "discarded" }),
        "--json matches the fs-mode shape"
    );
}

#[test]
fn discuss_discard_with_rounds_translates_the_guard_and_force_rides_the_query() {
    let mock = mock_server(vec![(
        "DELETE",
        "/discussions/real-tradeoffs",
        409,
        r#"{"status":409,"reason":"refused","message":"discussion 'real-tradeoffs' has 2 recorded round(s) — `conclude` + `archive` keeps the reasoning; pass --force to delete anyway"}"#.into(),
    )]);
    let p = TempProject::remote("disc-discard-guard", &mock.base, "backend");
    let out = p.run(&["discuss", "discard", "real-tradeoffs"]);
    assert!(!out.status.success(), "the rounds guard must exit non-zero");
    let stderr = stderr_of(&out);
    assert!(stderr.contains("2 recorded round"), "engine guard message relayed: {stderr}");
    assert!(stderr.contains("--force"), "points at --force like fs mode: {stderr}");
    assert!(!stderr.contains("409"), "no bare status: {stderr}");

    let mock2 = mock_server(vec![(
        "DELETE",
        "/discussions/real-tradeoffs",
        200,
        r#"{"slug":"real-tradeoffs"}"#.into(),
    )]);
    let p2 = TempProject::remote("disc-discard-force", &mock2.base, "backend");
    let out = p2.run(&["discuss", "discard", "real-tradeoffs", "--force"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let cap = mock2.find("DELETE", "/discussions/real-tradeoffs");
    assert!(cap.query.contains("force=true"), "--force rides the query: {}", cap.query);
}

#[test]
fn discuss_link_posts_the_change_with_fs_parity_output() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions/auth-scope/link",
        200,
        r#"{"slug":"auth-scope","change":"add-auth"}"#.into(),
    )]);
    let p = TempProject::remote("disc-link", &mock.base, "backend");
    let out = p.run(&["discuss", "link", "auth-scope", "add-auth"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(
        stdout_of(&out).contains("Linked discussion 'auth-scope' → change 'add-auth'"),
        "fs-parity human output: {}",
        stdout_of(&out)
    );
    let cap = mock.find("POST", "/discussions/auth-scope/link");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body, serde_json::json!({ "change": "add-auth" }));

    let out = p.run(&["discuss", "link", "auth-scope", "add-auth", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({ "change": "add-auth", "slug": "auth-scope", "status": "linked" }),
        "--json matches the fs-mode shape"
    );
}

#[test]
fn discuss_seal_posts_the_change_and_list_reflects_promoted() {
    let mock = mock_server(vec![
        (
            "POST",
            "/discussions/auth-scope/seal",
            200,
            r#"{"slug":"auth-scope","change":"add-auth"}"#.into(),
        ),
        (
            "GET",
            "/discussions",
            200,
            r#"{"discussions":[{"slug":"auth-scope","topic":"Auth scope","status":"promoted","rounds":2,"created":"2026-07-29","path":"discussions/auth-scope.md","archived":false}]}"#.into(),
        ),
    ]);
    let p = TempProject::remote("disc-seal", &mock.base, "backend");
    let out = p.run(&["discuss", "seal", "auth-scope", "add-auth"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(
        stdout_of(&out).contains("Sealed discussion 'auth-scope' → change 'add-auth' (marked promoted)"),
        "fs-parity human output: {}",
        stdout_of(&out)
    );
    let cap = mock.find("POST", "/discussions/auth-scope/seal");
    let body: serde_json::Value = serde_json::from_str(&cap.body).unwrap();
    assert_eq!(body, serde_json::json!({ "change": "add-auth" }));

    let out = p.run(&["discuss", "seal", "auth-scope", "add-auth", "--json"]);
    let payload: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({ "change": "add-auth", "slug": "auth-scope", "status": "sealed" }),
        "--json matches the fs-mode shape"
    );

    // seal 後 discuss list --json 反映 promoted（server 狀態經清單如實呈現）。
    let out = p.run(&["discuss", "list", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload: serde_json::Value = serde_json::from_str(stdout_of(&out).trim()).unwrap();
    assert_eq!(payload["discussions"][0]["status"], "promoted");
}

#[test]
fn discuss_parity_verbs_on_an_old_server_fail_with_a_semantic_error() {
    // 未升級的舊 server 沒有新端點：404 → 語義化錯誤、非零 exit、不 panic。
    let mock = mock_server(vec![]);
    let p = TempProject::remote("disc-old-server", &mock.base, "backend");
    for args in [
        vec!["discuss", "discard", "any-slug"],
        vec!["discuss", "link", "any-slug", "any-change"],
        vec!["discuss", "seal", "any-slug", "any-change"],
    ] {
        let out = p.run(&args);
        assert!(!out.status.success(), "{args:?} must exit non-zero");
        let stderr = stderr_of(&out);
        assert!(
            stderr.contains("resource not found"),
            "{args:?} presents the semantic not-found translation: {stderr}"
        );
        assert!(!stderr.contains("panicked"), "{args:?} never panics: {stderr}");
    }
}

// --- in-progress 與 demo（spec「in-progress 標記經 remote 通道寫入 server meta」、「demo 於 remote 明確拒絕」）---

#[test]
fn in_progress_add_posts_to_the_server_and_stays_silent() {
    let mock = mock_server(vec![
        ("POST", "/changes/demo/in-progress", 200, "{}".into()),
        ("POST", "/changes/no-such/in-progress", 200, "{}".into()),
    ]);
    let p = TempProject::remote("in-progress", &mock.base, "backend");

    // 存在的 change：靜默 exit 0，寫入發生在 server（server 端測試釘住 meta）。
    let out = p.run(&["in-progress", "add", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "", "in-progress add stays silent");
    assert_eq!(stderr_of(&out), "", "no stderr on success");
    let cap = mock.find("POST", "/changes/demo/in-progress");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
    assert_eq!(cap.body, "{}", "the marker request carries no payload");

    // 不存在的 change：server 靜默成功語意 → CLI 同樣靜默 exit 0。
    let out = p.run(&["in-progress", "add", "no-such"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "", "unknown names stay silent");
    assert_eq!(stderr_of(&out), "");
    mock.find("POST", "/changes/no-such/in-progress");
    assert!(!p.dir.join("speclink").exists(), "no local store is created or read");
}

#[test]
fn in_progress_remove_deletes_on_the_server_with_fs_parity_output() {
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/demo/in-progress",
        200,
        "{}".into(),
    )]);
    let p = TempProject::remote("in-progress-remove", &mock.base, "backend");

    let out = p.run(&["in-progress", "remove", "demo"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    // 200 Ack 涵蓋實際移除與未開工冪等(D4)——remote 一律印移除確認。
    assert_eq!(
        stdout_of(&out),
        "✓ Removed the in-progress marker from 'demo' — back to proposed\n"
    );
    let cap = mock.find("DELETE", "/changes/demo/in-progress");
    assert_eq!(cap.header("x-speclink-repo"), Some("backend"));
    assert!(!p.dir.join("speclink").exists(), "no local store is created or read");
}

#[test]
fn in_progress_remove_blocked_relays_the_evidence_stderr_verbatim() {
    // 守門 409:message 為引擎凍結文字,stderr 與 fs 模式逐位元一致。
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/demo/in-progress",
        409,
        r#"{"status":409,"reason":"refused","message":"cannot remove the in-progress marker for 'demo': work traces exist\n  checked tasks: 2 — uncheck them (speclink task undone) and retry","checkedTasks":2,"touchedFiles":[]}"#.into(),
    )]);
    let p = TempProject::remote("in-progress-remove-blocked", &mock.base, "backend");

    let out = p.run(&["in-progress", "remove", "demo"]);
    assert!(!out.status.success(), "a gate refusal must exit non-zero");
    assert_eq!(
        stderr_of(&out),
        "Error: cannot remove the in-progress marker for 'demo': work traces exist\n  checked tasks: 2 — uncheck them (speclink task undone) and retry\n"
    );
    assert_eq!(stdout_of(&out), "");
}

#[test]
fn in_progress_remove_unknown_change_relays_not_found() {
    let mock = mock_server(vec![(
        "DELETE",
        "/changes/ghost/in-progress",
        404,
        r#"{"status":404,"reason":"not_found","message":"Change 'ghost' not found."}"#.into(),
    )]);
    let p = TempProject::remote("in-progress-remove-404", &mock.base, "backend");

    let out = p.run(&["in-progress", "remove", "ghost"]);
    assert!(!out.status.success(), "an unknown change must exit non-zero");
    assert_eq!(stderr_of(&out), "Error: Change 'ghost' not found.\n");
}

#[test]
fn in_progress_add_fs_output_stays_frozen() {
    // fs 模式輸出逐位元不變：靜默、exit 0，標記落本機 meta。
    let dir = std::env::temp_dir()
        .join(format!("speclink-cli-remote-write-inprog-fs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("speclink/changes/demo")).unwrap();
    std::fs::write(
        dir.join("speclink/changes/demo/.meta.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_speclink"))
        .args(["in-progress", "add", "demo"])
        .current_dir(&dir)
        .env_remove("SPECLINK_STORE_URL")
        .env_remove("SPECLINK_TOKEN")
        .output()
        .expect("run speclink binary");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "", "fs mode stays byte-identically silent");
    assert_eq!(stderr_of(&out), "");
    let meta =
        std::fs::read_to_string(dir.join("speclink/changes/demo/.meta.yaml")).unwrap();
    assert!(meta.contains("started_at: "), "the fs marker still lands: {meta}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn demo_in_remote_mode_refuses_and_creates_nothing() {
    let mock = mock_server(vec![]);
    let p = TempProject::remote("demo-refused", &mock.base, "backend");
    let out = p.run(&["demo"]);
    assert!(!out.status.success(), "demo must refuse in remote mode");
    let stderr = stderr_of(&out);
    assert!(
        stderr.contains("not available in remote mode"),
        "stderr explains the local-only verb: {stderr}"
    );
    assert_eq!(stdout_of(&out), "", "no success output");
    assert!(!p.dir.join("speclink").exists(), "no local demo change is created");
    assert!(
        mock.captured.lock().unwrap().is_empty(),
        "no request reaches the server: {:?}",
        mock.captured.lock().unwrap()
    );
}

#[test]
fn discuss_round_on_archived_discussion_reports_it() {
    let mock = mock_server(vec![(
        "POST",
        "/discussions/old-topic/rounds",
        409,
        r#"{"status":409,"reason":"refused","message":"discussion 'old-topic' is archived — restore it in the team system first"}"#.into(),
    )]);
    let p = TempProject::remote("disc-archived", &mock.base, "backend");
    let out = p.run_stdin(
        &["discuss", "add-round", "old-topic", "--mode", "assumptions", "--stdin"],
        "content",
    );
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("old-topic"), "stderr: {}", stderr_of(&out));
}

// --- 封存前比對蓋章後的內容（change remote-stale-stamp-guard；spec change-lifecycle
// 「連到遠端的 checkout 封存前比對蓋章後的內容」） ---

/// The checkout is a real git repo and the server a real one (`door.rs`), which
/// keeps every request; a local project with the same documents and the same
/// code runs next to it, so its output is what the remote one is held to.
mod stamp_guard {
    use super::{mock_server, stderr_of as mock_stderr, ARCHIVED};
    use crate::change_landing::git;
    use crate::door::{door_with_hooks, refusing};
    use crate::remote_read_verbs::{json_of, pair, stderr_of, stdout_of, Pair, TempProject, BINDING};
    use speclink_core::station::content_fingerprint;
    use std::io::{Read as _, Write as _};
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
            git(&project.dir, &["init", "-q", "-b", "main"]);
            for (key, value) in
                [("user.name", "T"), ("user.email", "t@example.com"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")]
            {
                git(&project.dir, &["config", key, value]);
            }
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
        assert_eq!(p.door.verb_calls().len(), 2, "{:?}", p.door.verb_calls());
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
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/api/speclink/v1/projects/demo", listener.local_addr().unwrap());
        let served = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{BINDING}",
                BINDING.len()
            )
            .unwrap();
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        let project = TempProject::remote("stamp-guard-offline", &base);
        let out = project.run(&ARCHIVE);
        assert!(served.join().unwrap().starts_with("GET /api/speclink/v1/projects/demo/binding"));
        assert_eq!((out.status.code(), stdout_of(&out).as_str()), (Some(1), ""));
        assert!(stderr_of(&out).contains("server unreachable"), "{}", stderr_of(&out));
    }

    #[test]
    fn a_server_that_reports_no_stations_archives_with_a_line_about_it() {
        let bare = r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":true,"applyRequires":[],"artifacts":[]}"#;
        let mock = mock_server(vec![
            ("GET", "/changes/demo", 200, bare.into()),
            ("POST", "/changes/demo/archive", 200, ARCHIVED.into()),
        ]);
        let p = super::TempProject::remote("stamp-guard-old-server", &mock.base, "backend");
        let out = p.run(&ARCHIVE);
        assert_eq!(out.status.code(), Some(0), "{}", mock_stderr(&out));
        assert_eq!(super::stdout_of(&out), "✓ Archived: demo → 2026-12-26-demo\n");
        let stderr = mock_stderr(&out);
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.contains("does not report") && stderr.contains("not compared"), "{stderr}");
        mock.find("POST", "/changes/demo/archive");
    }
}
