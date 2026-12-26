//! End-to-end onboarding: the real CLI binary against the real server over
//! SQLite, driven from a fresh database through the whole /setup flow
//! (server-setup spec「setup 流程完成開箱四要素」/「完成 setup 即可邀請與連線」,
//! 決策 3/4/5). An operator takes the one-time token off the server's stdout and
//! completes /setup (first admin + first project/repo); mints an invitation with
//! the `invite` subcommand; the invitee walks the web forms to set a password,
//! log in and create a PAT; that PAT configures the real CLI, whose remote verbs
//! match fs mode; a restart confirms /setup is closed and the data persists; and
//! revoking the PAT makes the very next CLI call fail authentication.

use crate::common::git;
use speclink_core::testkit::{days_ago, set_modified};
use speclink_protocol::command::CreateChangeRequest;
use speclink_protocol::context::ContextSnapshotRequest;
use speclink_remote::client::{Client, ContextSnapshotOutcome};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

/// The file its Impact names is in neither project.
const PROPOSAL: &str =
    "## Why\n\nDemo change.\n\n## What Changes\n\n- a thing\n\n## Impact\n\n- Affected code:\n  - `src/gone.rs`\n";
const DESIGN: &str = "## Context\n\nDemo design.\n";
const TASKS: &str = "## 1. Work\n\n- [ ] 1.1 First\n- [ ] 1.2 Second\n";
const SPEC: &str = "## ADDED Requirements\n\n### Requirement: Demo\nDemo SHALL work.\n\n#### Scenario: works\n- **WHEN** run\n- **THEN** ok\n";
const CANON_SPEC: &str = "### Requirement: Cap A\nCap A SHALL work.\n";
const LANGUAGE_DOC: &str = "# Shared Vocabulary\n\n- Change: a proposed edit.\n";

const EMAIL: &str = "dev@example.com";
const DISPLAY: &str = "E2E <e2e@example.com>";
const PASSWORD: &str = "e2e-correct-horse";

// The first admin, created through /setup (not via invitation).
const ADMIN_EMAIL: &str = "root@example.com";
const ADMIN_DISPLAY: &str = "Root <root@example.com>";
const ADMIN_PASSWORD: &str = "root-correct-horse";

// --- binaries ---

static BUILD_CLI: Once = Once::new();

/// Build the CLI binary once, then return its path (a sibling of the server
/// binary in the same target profile).
fn cli_bin() -> PathBuf {
    BUILD_CLI.call_once(|| {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let status = Command::new(cargo)
            .args(["build", "-p", "speclink-cli", "--bin", "speclink"])
            .status()
            .expect("spawn cargo build for the CLI");
        assert!(status.success(), "building the speclink CLI failed");
    });
    let server = PathBuf::from(env!("CARGO_BIN_EXE_speclink-server"));
    let dir = server.parent().expect("target dir");
    let exe = if cfg!(windows) { "speclink.exe" } else { "speclink" };
    dir.join(exe)
}

fn server_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_speclink-server"))
}

// --- a running server child, killed on drop ---

struct Server {
    child: Child,
    addr: String,
    /// The server's captured stdout lines — where the one-time setup token
    /// appears on a fresh start.
    stdout: Arc<Mutex<Vec<String>>>,
}

impl Server {
    /// Start the server binary with `config` bound to a free loopback port,
    /// capturing stdout, and wait until `/healthz` answers.
    fn start(config: &Path) -> Server {
        let port = free_port();
        let addr = format!("127.0.0.1:{port}");
        let mut child = Command::new(server_bin())
            .args(["--config", config.to_str().unwrap(), "--addr", &addr])
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn speclink-server");
        let out = child.stdout.take().expect("piped stdout");
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let sink = stdout.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                sink.lock().expect("stdout lock").push(line);
            }
        });
        let server = Server { child, addr, stdout };
        server.wait_ready();
        server
    }

    fn base(&self) -> String {
        format!("http://{}", self.addr)
    }

    fn project_url(&self) -> String {
        format!("{}/api/speclink/v1/projects/demo", self.base())
    }

    fn wait_ready(&self) {
        let url = format!("{}/healthz", self.base());
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if ureq::get(&url).call().map(|r| r.status() == 200).unwrap_or(false) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("server did not become ready at {url}");
    }

    /// The one-time setup token parsed from the `/setup?token=…` guidance line
    /// the server prints on a fresh start.
    fn setup_token(&self) -> String {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(token) = self
                .stdout
                .lock()
                .expect("stdout lock")
                .iter()
                .find_map(|line| parse_setup_token(line))
            {
                return token;
            }
            if Instant::now() > deadline {
                panic!("no setup token on stdout: {:?}", self.stdout.lock().expect("stdout lock"));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Whether the server printed a setup-token line (a fresh start does; a
    /// restart over a completed database does not).
    fn printed_setup_token(&self) -> bool {
        self.stdout.lock().expect("stdout lock").iter().any(|l| parse_setup_token(l).is_some())
    }
}

/// Extract the `token=` value from a `/setup?token=…` guidance line.
fn parse_setup_token(line: &str) -> Option<String> {
    if !line.contains("/setup") {
        return None;
    }
    let token: String = line
        .split("token=")
        .nth(1)?
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!token.is_empty()).then_some(token)
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind free port")
        .local_addr()
        .unwrap()
        .port()
}

// --- config ---

/// Write a server config: SQLite store and SQLite identity in `dir`, a `demo`
/// project, and no bootstrap tokens (retired).
fn write_config(dir: &Path, db: &Path) -> PathBuf {
    let path = dir.join("server.yaml");
    let identity_db = dir.join("identity.db");
    let mut file = std::fs::File::create(&path).expect("create config");
    write!(
        file,
        "store:\n  driver: sqlite\n  path: {}\nidentity:\n  driver: sqlite\n  path: {}\n",
        db.display(),
        identity_db.display()
    )
    .expect("write config");
    path
}

// --- identity flow over the web (invite → accept → login → PAT) ---

/// A ureq agent that does not follow redirects.
fn agent() -> ureq::Agent {
    ureq::builder().redirects(0).build()
}

/// Run the `invite` subcommand against `config` for the default member and
/// return the one-time token parsed from the printed URL.
fn invite(config: &Path) -> String {
    invite_as(config, EMAIL, DISPLAY)
}

/// [`invite`] for an arbitrary member — a second identity is what makes an
/// ownership conflict reachable end to end.
fn invite_as(config: &Path, email: &str, display: &str) -> String {
    let out = Command::new(server_bin())
        .arg("invite")
        .args(["--config", config.to_str().unwrap()])
        .args(["--email", email, "--display", display, "--project", "demo"])
        .output()
        .expect("run invite subcommand");
    assert!(out.status.success(), "invite failed: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout
        .split_whitespace()
        .find(|w| w.contains("/invite/"))
        .and_then(|url| url.rsplit("/invite/").next())
        .unwrap_or_else(|| panic!("invite printed a URL: {stdout}"))
        .trim()
        .to_string()
}

/// Walk the web forms: accept the invitation, log in, create a PAT. Returns the
/// PAT plaintext and the session cookie value (for the later revoke).
fn create_pat_via_web(base: &str, token: &str) -> (String, String) {
    create_pat_via_web_as(base, token, EMAIL)
}

/// [`create_pat_via_web`] for an arbitrary invitee email.
fn create_pat_via_web_as(base: &str, token: &str, email: &str) -> (String, String) {
    let http = agent();

    // Accept the invitation (set the password) — creates the active user.
    let accept = http
        .post(&format!("{base}/api/speclink/v1/web/invite/{token}"))
        .send_json(serde_json::json!({ "password": PASSWORD }))
        .expect("accept invitation");
    assert_eq!(accept.status(), 200, "accepting the invitation succeeds");

    // Log in.
    let login = http
        .post(&format!("{base}/api/speclink/v1/web/login"))
        .send_json(serde_json::json!({ "email": email, "password": PASSWORD }))
        .expect("login");
    assert_eq!(login.status(), 200, "login succeeds");
    let session = login
        .header("set-cookie")
        .and_then(|c| c.split(';').next())
        .and_then(|c| c.trim().strip_prefix("speclink_session="))
        .expect("a session cookie")
        .to_string();

    // Create a PAT; the plaintext appears once in the JSON response.
    let created: serde_json::Value = http
        .post(&format!("{base}/api/speclink/v1/web/account/tokens"))
        .set("Cookie", &format!("speclink_session={session}"))
        .send_json(serde_json::json!({ "name": "cli" }))
        .expect("create PAT")
        .into_json()
        .expect("create PAT json");
    let pat = created["data"]["plaintext"]
        .as_str()
        .unwrap_or_else(|| panic!("PAT plaintext in response: {created}"))
        .to_string();
    (pat, session)
}

/// Revoke the (single) PAT via the account page.
fn revoke_pat(base: &str, session: &str) {
    let http = agent();
    let cookie = format!("speclink_session={session}");
    let account: serde_json::Value = http
        .get(&format!("{base}/api/speclink/v1/web/account"))
        .set("Cookie", &cookie)
        .call()
        .expect("load account")
        .into_json()
        .expect("account json");
    let pat_id = account["data"]["pats"][0]["id"]
        .as_str()
        .expect("a PAT id")
        .to_string();
    let resp = http
        .post(&format!("{base}/api/speclink/v1/web/account/tokens/{pat_id}/revoke"))
        .set("Cookie", &cookie)
        .call()
        .expect("revoke PAT");
    assert_eq!(resp.status(), 200, "revoke succeeds");
}

// --- store seeding, project layout ---

/// Seed change `demo` through the command routes with the typed client using
/// `pat`.
fn seed(project_url: &str, pat: &str) {
    let client = Client::new(project_url, pat, Some("backend"));
    client
        .create_change(CreateChangeRequest {
            name: "demo".to_string(),
            schema: Some("spec-driven".to_string()),
            description: None,
            agent: None,
            from_discussion: None,
            last: false,
            fields: Default::default(),
        })
        .expect("create change");
    for (artifact, content) in [
        ("proposal", PROPOSAL),
        ("design", DESIGN),
        ("tasks", TASKS),
        ("specs/cap-a", SPEC),
    ] {
        client
            .put_artifact("demo", artifact, content, 0)
            .unwrap_or_else(|e| panic!("put {artifact}: {e:?}"));
    }
    client
        .new_discussion("Rate limiting approach", None, None)
        .expect("seed discussion");
}

/// A CLI project directory in `remote` mode pointed at `project_url`.
fn remote_project(dir: &Path, project_url: &str) -> PathBuf {
    let project = dir.join("remote");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join(".speclink.yaml"),
        format!("remote:\n  url: {project_url}\n  repo: backend\n"),
    )
    .unwrap();
    project
}

/// An fs-mode project directory holding the same change content — the shape
/// authority the remote output is compared against.
fn fs_project(dir: &Path) -> PathBuf {
    let project = dir.join("fs");
    let change = project.join("openspec").join("changes").join("demo");
    std::fs::create_dir_all(change.join("specs").join("cap-a")).unwrap();
    let meta = format!("schema: spec-driven\ncreated: {}\n", days_ago(0));
    std::fs::write(change.join(".openspec.yaml"), meta).unwrap();
    std::fs::write(change.join("proposal.md"), PROPOSAL).unwrap();
    std::fs::write(change.join("design.md"), DESIGN).unwrap();
    std::fs::write(change.join("tasks.md"), TASKS).unwrap();
    std::fs::write(change.join("specs").join("cap-a").join("spec.md"), SPEC).unwrap();
    project
}

/// Parse apply-instructions JSON and drop the fields whose values differ by
/// mode (paths: one mode has the change's folder, the other the projection),
/// leaving the content both modes agree on, the `preflight` with it.
fn content_only(stdout: &[u8]) -> serde_json::Value {
    let mut value: serde_json::Value =
        serde_json::from_slice(stdout).expect("apply stdout is JSON");
    if let Some(obj) = value.as_object_mut() {
        obj.remove("changeDir");
        obj.remove("contextFiles");
    }
    value
}

fn run_cli(project: &Path, args: &[&str], token: Option<&str>) -> Output {
    let mut cmd = Command::new(cli_bin());
    cmd.args(args)
        .current_dir(project)
        .env_remove("SPECLINK_STORE_URL")
        .env_remove("SPECLINK_TOKEN");
    if let Some(t) = token {
        cmd.env("SPECLINK_TOKEN", t);
    }
    cmd.output().expect("run speclink CLI")
}

/// `run_cli` with a piped stdin payload (the `--stdin` verbs).
fn run_cli_stdin(project: &Path, args: &[&str], token: Option<&str>, stdin: &str) -> Output {
    let mut cmd = Command::new(cli_bin());
    cmd.args(args)
        .current_dir(project)
        .env_remove("SPECLINK_STORE_URL")
        .env_remove("SPECLINK_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(t) = token {
        cmd.env("SPECLINK_TOKEN", t);
    }
    let mut child = cmd.spawn().expect("spawn speclink CLI");
    child.stdin.as_mut().expect("stdin pipe").write_all(stdin.as_bytes()).expect("write stdin");
    child.wait_with_output().expect("run speclink CLI")
}

/// Walk the /setup flow with the one-time token: create the first admin, then
/// register the first project (`demo`) and repo (`backend`). After this the
/// token is consumed and /setup is closed.
fn complete_setup(base: &str, token: &str) {
    let http = agent();
    let admin = http
        .post(&format!("{base}/api/speclink/v1/web/setup/admin?token={token}"))
        .send_json(serde_json::json!({ "email": ADMIN_EMAIL, "display": ADMIN_DISPLAY, "password": ADMIN_PASSWORD }))
        .expect("setup: create the first admin");
    assert_eq!(admin.status(), 200, "the setup admin section succeeds");
    let project = http
        .post(&format!("{base}/api/speclink/v1/web/setup/registry?token={token}"))
        .send_json(serde_json::json!({
            "projectKey": "demo",
            "projectName": "Demo",
            "repoKey": "backend",
            "repoName": "Backend",
        }))
        .expect("setup: register the first project/repo");
    assert_eq!(project.status(), 200, "the setup project/repo section succeeds");
}

/// GET `url` and return its HTTP status, treating a protocol error as its code.
fn get_status(url: &str) -> u16 {
    match ureq::get(url).call() {
        Ok(resp) => resp.status(),
        Err(ureq::Error::Status(code, _)) => code,
        Err(e) => panic!("transport error for {url}: {e}"),
    }
}

// --- the e2e ---

#[test]
fn setup_flow_onboards_a_team_and_a_restart_closes_it() {
    let _gate = crate::common::acquire_process_gate();
    let workdir = tempfile::tempdir().expect("workdir");
    let db = workdir.path().join("store.db");
    let config = write_config(workdir.path(), &db);

    // A fresh server prints a one-time setup token; complete /setup to create the
    // first admin and register the first project/repo (開箱四要素).
    let server = Server::start(&config);
    let setup_token = server.setup_token();
    complete_setup(&server.base(), &setup_token);
    assert_eq!(
        get_status(&format!("{}/api/speclink/v1/web/setup?token={}", server.base(), setup_token)),
        404,
        "/setup closes once setup completes",
    );

    // Invite a member into the just-registered project, then walk the web flow to
    // a PAT (完成 setup 即可邀請與連線).
    let token = invite(&config);
    let (pat, session) = create_pat_via_web(&server.base(), &token);

    // Seed the store with that PAT, then run remote verbs with it.
    seed(&server.project_url(), &pat);
    let remote = remote_project(workdir.path(), &server.project_url());
    let fs = fs_project(workdir.path());

    let list = run_cli(&remote, &["list", "--json"], Some(&pat));
    assert!(list.status.success(), "remote list failed: {}", String::from_utf8_lossy(&list.stderr));
    assert!(
        String::from_utf8_lossy(&list.stdout).contains("demo"),
        "remote list names the seeded change: {}",
        String::from_utf8_lossy(&list.stdout)
    );

    // Byte-identical parity against fs mode (fs is the shape authority).
    let remote_status = run_cli(&remote, &["status", "--change", "demo", "--json"], Some(&pat));
    let fs_status = run_cli(&fs, &["status", "--change", "demo", "--json"], None);
    assert!(
        remote_status.status.success() && fs_status.status.success(),
        "status runs on both paths (remote stderr: {}) (fs stderr: {})",
        String::from_utf8_lossy(&remote_status.stderr),
        String::from_utf8_lossy(&fs_status.stderr),
    );
    assert_eq!(
        remote_status.stdout, fs_status.stdout,
        "remote status --json is byte-identical to fs mode",
    );

    let remote_apply = run_cli(&remote, &["instructions", "apply", "--change", "demo", "--json"], Some(&pat));
    let fs_apply = run_cli(&fs, &["instructions", "apply", "--change", "demo", "--json"], None);
    assert!(remote_apply.status.success() && fs_apply.status.success(), "apply runs on both paths");
    assert_eq!(
        content_only(&remote_apply.stdout),
        content_only(&fs_apply.stdout),
        "remote and fs apply agree on all but the paths",
    );
    let preflight = &content_only(&remote_apply.stdout)["preflight"];
    assert_eq!(preflight["missingFiles"][0]["path"], "src/gone.rs", "both made the check: {preflight}");

    // Discussions replay end to end.
    let discuss = run_cli(&remote, &["discuss", "list", "--json"], Some(&pat));
    assert!(discuss.status.success(), "remote discuss list failed: {}", String::from_utf8_lossy(&discuss.stderr));
    assert!(
        String::from_utf8_lossy(&discuss.stdout).contains("Rate limiting approach"),
        "remote discuss list names the seeded discussion",
    );

    // Review verbs ride the store document pipeline end to end (design D4a /
    // spec「remote 模式下的動詞行為」): the ticket and the stamp live in the
    // remote store, the fingerprints come from this checkout's work tree.
    for task in ["1", "2"] {
        let done = run_cli(&remote, &["task", "done", "--change", "demo", task], Some(&pat));
        assert!(done.status.success(), "task {task}: {}", String::from_utf8_lossy(&done.stderr));
    }
    std::fs::create_dir_all(remote.join("src")).unwrap();
    std::fs::write(remote.join("src").join("demo.rs"), "fn demo() {}\n").unwrap();
    let round = run_cli_stdin(
        &remote,
        &["review", "add-round", "demo", "--stdin"],
        Some(&pat),
        "**Scope**: src/demo.rs\n\n- [WARNING] src/demo.rs — possible Mysterious Name\n",
    );
    assert!(round.status.success(), "add-round: {}", String::from_utf8_lossy(&round.stderr));
    let shown = run_cli(&remote, &["review", "show", "demo", "--json"], Some(&pat));
    assert!(shown.status.success(), "show: {}", String::from_utf8_lossy(&shown.stderr));
    let ticket: serde_json::Value = serde_json::from_slice(&shown.stdout).expect("ticket JSON");
    assert_eq!(ticket["lastRound"]["scope"][0], "src/demo.rs");
    assert_eq!(ticket["lastRound"]["findings"][0]["severity"], "WARNING");
    let refused = run_cli(&remote, &["review", "stamp", "demo"], Some(&pat));
    assert!(!refused.status.success(), "findings without --accept must refuse");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("--accept"),
        "the refusal offers --accept: {}",
        String::from_utf8_lossy(&refused.stderr)
    );
    let stamped = run_cli(
        &remote,
        &["review", "stamp", "demo", "--accept", "--agent", "claude"],
        Some(&pat),
    );
    assert!(stamped.status.success(), "stamp: {}", String::from_utf8_lossy(&stamped.stderr));
    let gone = run_cli(&remote, &["review", "show", "demo"], Some(&pat));
    assert!(!gone.status.success(), "the ticket is deleted with the stamp");
    assert!(
        String::from_utf8_lossy(&gone.stderr).contains("no review ticket"),
        "show reports the missing ticket: {}",
        String::from_utf8_lossy(&gone.stderr)
    );

    // claim end to end (verb-contract「認領被搶佔」): the first claimant takes
    // `demo`, a second member's CLI hits the engine's real ownership refusal —
    // the path that was unreachable while the endpoint was an echo stub.
    let claimed = run_cli(&remote, &["claim", "demo"], Some(&pat));
    assert!(
        claimed.status.success(),
        "the first claim succeeds: {}",
        String::from_utf8_lossy(&claimed.stderr)
    );
    let second_token = invite_as(&config, "second@example.com", "Second <second@example.com>");
    let (second_pat, _) =
        create_pat_via_web_as(&server.base(), &second_token, "second@example.com");
    let preempted = run_cli(&remote, &["claim", "demo"], Some(&second_pat));
    assert!(!preempted.status.success(), "a held change refuses the second claimant");
    let stderr = String::from_utf8_lossy(&preempted.stderr);
    assert!(stderr.contains(DISPLAY), "the refusal names the current holder: {stderr}");
    assert!(stderr.contains("coordinate"), "the refusal states the next move: {stderr}");
    assert!(!stderr.contains("409"), "no bare status code reaches the user: {stderr}");

    // Restart over the same database: /setup stays closed (no token printed, 404)
    // and the seeded data persists — the member's PAT still lists the change
    // (重啟確認關門且資料完整).
    drop(server);

    // The server-down window doubles as the offline scenario (spec「remote 模式
    // 下的動詞行為」Scenario「離線時追加輪次」): a review verb exits non-zero
    // with a connection error and writes nothing anywhere.
    let offline = run_cli_stdin(
        &remote,
        &["review", "add-round", "demo", "--stdin"],
        Some(&pat),
        "**Scope**: src/demo.rs\n",
    );
    assert!(!offline.status.success(), "offline add-round must fail");
    assert!(
        String::from_utf8_lossy(&offline.stderr).contains("server unreachable"),
        "stderr names the connection failure: {}",
        String::from_utf8_lossy(&offline.stderr)
    );
    assert!(
        !remote.join("openspec").exists(),
        "an offline verb never falls back to local writes"
    );
    // Same window, store truth: the stamp landed the five reviewed_* fields with
    // the checkout-computed fingerprint, atomically with the ticket delete.
    {
        let store = crate::common::TestStore::sqlite(&db);
        let meta = store.content("demo", "backend", "changes/demo/.meta.yaml").expect("meta exists");
        assert!(meta.contains("reviewed_at:"), "the stamp persisted: {meta}");
        assert!(meta.contains("reviewed_with: claude"), "agent recorded: {meta}");
        assert!(meta.contains("- path: src/demo.rs"), "work-tree fingerprint recorded: {meta}");
        assert!(
            store.content("demo", "backend", "changes/demo/review.md").is_none(),
            "the ticket is gone from the store"
        );
    }

    let restarted = Server::start(&config);
    assert!(!restarted.printed_setup_token(), "a restart over a completed database prints no setup token");
    assert_eq!(get_status(&format!("{}/api/speclink/v1/web/setup", restarted.base())), 404, "/setup stays closed after restart");
    let restarted_remote = remote_project(workdir.path(), &restarted.project_url());
    let after_restart = run_cli(&restarted_remote, &["list", "--json"], Some(&pat));
    assert!(
        after_restart.status.success(),
        "the PAT still authenticates after restart: {}",
        String::from_utf8_lossy(&after_restart.stderr),
    );
    assert!(
        String::from_utf8_lossy(&after_restart.stdout).contains("demo"),
        "the seeded change persists across the restart",
    );

    // Revoke the PAT: the very next CLI call fails authentication (401).
    revoke_pat(&restarted.base(), &session);
    let after = run_cli(&restarted_remote, &["list", "--json"], Some(&pat));
    assert!(!after.status.success(), "the revoked PAT no longer authorizes CLI calls");
    let stderr = String::from_utf8_lossy(&after.stderr);
    assert!(
        stderr.contains("authentication failed"),
        "the revoked call maps to the 401 authentication message: {stderr}"
    );
}

// --- Context API projection e2e (server-context-api / context-projection) ---

/// Seed the store scope directly, before the server opens it, with documents
/// the command routes cannot create: a canonical spec, the workflow config, and
/// the LANGUAGE document (the store's new shared-vocabulary kind). Dropping the
/// store closes the connection before the server starts.
fn preseed_scope(db: &Path) {
    let store = crate::common::TestStore::sqlite(db);
    store.put(
        "demo",
        "backend",
        &[
            ("specs/cap-a/spec.md", CANON_SPEC),
            ("config.yaml", "schema: spec-driven\n"),
            ("LANGUAGE.md", LANGUAGE_DOC),
        ],
    );
}

/// The snapshot id recorded in a projection's manifest.
fn manifest_snapshot_id(projection: &Path) -> String {
    let text = std::fs::read_to_string(projection.join("manifest.json")).expect("manifest.json");
    let json: serde_json::Value = serde_json::from_str(&text).expect("manifest json");
    json["snapshotId"].as_str().expect("snapshotId string").to_string()
}

#[test]
fn remote_apply_materializes_a_consistent_context_projection_from_the_real_server() {
    let _gate = crate::common::acquire_process_gate();
    let workdir = tempfile::tempdir().expect("workdir");
    let db = workdir.path().join("store.db");

    // Seed the scope with the canonical spec / config / LANGUAGE the command
    // routes cannot create, then bring the server up over the same database.
    preseed_scope(&db);
    let config = write_config(workdir.path(), &db);
    let server = Server::start(&config);
    complete_setup(&server.base(), &server.setup_token());
    let (pat, _session) = create_pat_via_web(&server.base(), &invite(&config));

    // Seed the change (artifacts + a delta spec on cap-a) through the API.
    seed(&server.project_url(), &pat);
    let remote = remote_project(workdir.path(), &server.project_url());
    // macOS 的 temp_dir 在 /var → /private/var symlink 下，CLI 由 getcwd 回報實體
    // 路徑，故非 Windows 平台需解析才能與 CLI 輸出同底比對；Windows 的 canonicalize
    // 會加 \\?\ 前綴並展開 8.3 短名（RUNNER~1 → runneradmin），兩者 CLI 輸出都沒有，
    // 反而讓同一個目錄變成兩種拼法。與 discuss_promote_snapshot.rs 同一處理。
    let projection_root = if cfg!(windows) {
        remote.clone()
    } else {
        remote.canonicalize().expect("canonicalize remote dir")
    };
    let projection = projection_root.join(".speclink").join("context");

    // Run the apply-stage verb: it materializes the projection from one Context
    // API snapshot.
    let apply = run_cli(&remote, &["instructions", "apply", "--change", "demo", "--json"], Some(&pat));
    assert!(apply.status.success(), "remote apply failed: {}", String::from_utf8_lossy(&apply.stderr));

    // The projection mirrors the change's artifacts, its delta spec, and the
    // matching canonical spec (apply flow narrows to the delta's capability),
    // plus INDEX and manifest.
    for rel in [
        "speclink/changes/demo/proposal.md",
        "speclink/changes/demo/design.md",
        "speclink/changes/demo/tasks.md",
        "speclink/changes/demo/specs/cap-a/spec.md",
        "speclink/specs/cap-a/spec.md",
        "INDEX.md",
        "manifest.json",
    ] {
        assert!(projection.join(rel).is_file(), "{rel} is in the projection");
    }

    // The manifest snapshot id is the server's real scope token, and the whole
    // projection verifies fail-closed.
    let ws = speclink_core::workspace::Workspace {
        root: remote.canonicalize().expect("canonicalize remote dir"),
        spec_dir_name: "openspec".to_string(),
    };
    speclink_host::projection::verify_projection(&ws).expect("the projection verifies");

    // The server's change-narrowed snapshot carries config and LANGUAGE (the new
    // store kind), and its id matches the materialized manifest.
    let client = Client::new(&server.project_url(), &pat, Some("backend"));
    let request = ContextSnapshotRequest { change: Some("demo".to_string()), flow: None };
    let snapshot = match client.context_snapshot(&request, None).expect("context snapshot") {
        ContextSnapshotOutcome::Fresh(s) => s,
        ContextSnapshotOutcome::Unchanged => panic!("a fresh request is never unchanged"),
    };
    let doc_paths: Vec<&str> = snapshot.documents.iter().map(|d| d.path.as_str()).collect();
    assert!(doc_paths.contains(&"speclink/config.yaml"), "server response carries config: {doc_paths:?}");
    assert!(doc_paths.contains(&"speclink/LANGUAGE.md"), "server response carries LANGUAGE: {doc_paths:?}");
    let id_before = manifest_snapshot_id(&projection);
    assert_eq!(id_before, snapshot.snapshot_id, "the manifest id is the server's snapshot id");

    // contextFiles: every value is a path under the projection that exists (glob
    // values excluded — they are patterns, not single files).
    let payload: serde_json::Value = serde_json::from_slice(&apply.stdout).expect("apply json");
    let files = payload["contextFiles"].as_object().expect("contextFiles object");
    for (key, value) in files {
        let value = value.as_str().unwrap();
        assert!(PathBuf::from(value).starts_with(&projection), "{key} points into the projection: {value}");
        if !value.contains('*') {
            assert!(PathBuf::from(value).is_file(), "{key} exists under the projection: {value}");
        }
    }

    // Repeating the same verb with no commit in between does not rewrite the
    // projection: a sentinel dropped into the directory survives (免重寫).
    let sentinel = projection.join("SENTINEL");
    std::fs::write(&sentinel, "probe").unwrap();
    let again = run_cli(&remote, &["instructions", "apply", "--change", "demo", "--json"], Some(&pat));
    assert!(again.status.success(), "second apply failed: {}", String::from_utf8_lossy(&again.stderr));
    assert!(sentinel.is_file(), "an unchanged scope skips the rewrite");
    assert_eq!(manifest_snapshot_id(&projection), id_before, "the snapshot id is unchanged");

    // Another write advances the scope; the next apply updates the projection to
    // the new snapshot (and the rewrite removes the sentinel).
    let proposal = client.get_artifact("demo", "proposal").expect("read proposal");
    client
        .put_artifact("demo", "proposal", "## Why\n\nEdited.\n", proposal.version)
        .expect("edit proposal");
    let after = run_cli(&remote, &["instructions", "apply", "--change", "demo", "--json"], Some(&pat));
    assert!(after.status.success(), "third apply failed: {}", String::from_utf8_lossy(&after.stderr));
    assert!(!sentinel.exists(), "a fresh snapshot rewrites the projection");
    assert_ne!(
        manifest_snapshot_id(&projection),
        id_before,
        "the projection updated to the new scope snapshot",
    );
    speclink_host::projection::verify_projection(&ws).expect("the refreshed projection verifies");
}

// --- archive flags and `new artifact spec` in the two modes (remote-archive-flags) ---

const AUTH_CANON: &str = "# auth Specification\n\n## Purpose\n\nThis capability covers how a user signs in, from the first form to the open session.\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";
const FRESH_DELTA: &str = "## Purpose\n\nThis capability covers how a token is issued, rotated and revoked, and what a client sees.\n\n## ADDED Requirements\n\n### Requirement: Fresh\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";

/// A delta of auth with one requirement under `operation`.
fn auth_delta(operation: &str, requirement: &str, says: &str) -> String {
    format!(
        "## {operation} Requirements\n\n### Requirement: {requirement}\n\nIt SHALL {says}.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n"
    )
}

/// The documents both modes start from, by store key.
fn flag_documents() -> Vec<(String, String)> {
    let mut docs = vec![
        ("config.yaml".to_string(), "schema: spec-driven\n".to_string()),
        ("specs/auth/spec.md".to_string(), AUTH_CANON.to_string()),
        ("changes/demo/.meta.yaml".to_string(), "schema: spec-driven\ncreated: 2026-07-01\n".to_string()),
    ];
    for (change, tasks, delta) in [
        ("skip", "- [x] 1.1 done\n", auth_delta("MODIFIED", "R1", "work as the skipped delta says")),
        // The marker after the task number is a structural error.
        ("invalid", "- [x] 1.1 [M] done\n", auth_delta("MODIFIED", "R1", "work better")),
        ("open", "- [x] 1.1 a\n- [ ] 1.2 b\n- [ ] 1.3 c\n", auth_delta("ADDED", "R2", "also work")),
        ("stale", "- [x] 1.1 done\n", auth_delta("MODIFIED", "R9", "work")),
    ] {
        docs.push((format!("changes/{change}/.meta.yaml"), "schema: spec-driven\ncreated: 2026-07-01\n".to_string()));
        docs.push((format!("changes/{change}/tasks.md"), tasks.to_string()));
        docs.push((format!("changes/{change}/specs/auth/spec.md"), delta));
    }
    docs
}

/// `stdout` of `new artifact` without the path it names: a local path in one
/// mode, the artifact id in the other.
fn without_path(stdout: &str) -> String {
    if let Ok(mut json) = serde_json::from_str::<serde_json::Value>(stdout) {
        json.as_object_mut().expect("an object").remove("path").expect("the path key");
        return json.to_string();
    }
    let line = |line: &str| line.split_once("Created spec: ").map_or(line, |(before, _)| before).to_string();
    stdout.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// `stdout` of `archive` without the date in the archived name: each mode reads
/// its own clock, and midnight can fall between the two.
fn without_date(stdout: &str) -> String {
    let line = |line: &str| match line.split_once(" → ") {
        Some((before, dated)) if before.contains("Archived: ") => {
            format!("{before} → {}", dated.get("2026-12-26-".len()..).expect("a dated name"))
        }
        _ => line.to_string(),
    };
    stdout.split_inclusive('\n').map(line).collect()
}

/// A spec without the second its archive landed at.
fn without_stamp(spec: &str) -> String {
    spec.lines().filter(|line| !line.starts_with("updated: ")).collect::<Vec<_>>().join("\n")
}

#[test]
fn archive_flags_and_new_capabilities_do_the_same_in_both_modes() {
    const BACKUP_LINE: &str = "Snapshot created for unarchive support.\n";
    let _gate = crate::common::acquire_process_gate();
    let workdir = tempfile::tempdir().expect("workdir");
    let db = workdir.path().join("store.db");
    let documents = flag_documents();
    let by_key: Vec<(&str, &str)> = documents.iter().map(|(key, text)| (key.as_str(), text.as_str())).collect();
    crate::common::TestStore::sqlite(&db).put("demo", "backend", &by_key);
    let local = workdir.path().join("local");
    for (key, text) in &documents {
        let path = key.split('/').fold(local.join("speclink"), |path, part| path.join(part));
        std::fs::create_dir_all(path.parent().expect("a parent")).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let config = write_config(workdir.path(), &db);
    let server = Server::start(&config);
    complete_setup(&server.base(), &server.setup_token());
    let (pat, _session) = create_pat_via_web(&server.base(), &invite(&config));
    let remote = remote_project(workdir.path(), &server.project_url());

    // The local mode names a document by its absolute path, the remote one from
    // the spec folder on. The CLI prints the resolved path, except on Windows
    // (see the projection test above).
    let root = if cfg!(windows) { local.clone() } else { local.canonicalize().expect("canonicalize") };
    let local_prefix = format!("{}/", root.to_string_lossy().replace('\\', "/"));

    // One command in both modes: the exit code it must have, and the stdout
    // and stderr that must be the same.
    let same = |args: &[&str], stdin: &str, code: i32| -> String {
        // The two projects share nothing, so the two runs go side by side.
        let (here, there) = std::thread::scope(|scope| {
            let here = scope.spawn(|| run_cli_stdin(&local, args, None, stdin));
            let there = run_cli_stdin(&remote, args, Some(&pat), stdin);
            (here.join().expect("the local run"), there)
        });
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("UTF-8 output");
        assert_eq!(text(&there.stderr), text(&here.stderr).replace(&local_prefix, ""), "stderr of {args:?}");
        assert_eq!((there.status.code(), here.status.code()), (Some(code), Some(code)), "{args:?}: {}", text(&here.stderr));
        // The one line a remote archive does not have: it keeps no local backup.
        let (here_out, there_out) = (text(&here.stdout).replace(BACKUP_LINE, ""), text(&there.stdout));
        match args[0] {
            "new" if code == 0 => assert_eq!(without_path(&there_out), without_path(&here_out), "stdout of {args:?}"),
            _ => assert_eq!(without_date(&there_out), without_date(&here_out), "stdout of {args:?}"),
        }
        text(&there.stdout) + &text(&there.stderr)
    };

    let refused = same(&["archive", "stale", "--no-validate", "-y"], "", 1);
    assert!(refused.contains("auth / MODIFIED / R9"), "the merge check stays: {refused}");
    let skipped = same(&["archive", "skip", "--skip-specs", "-y"], "", 0);
    assert!(skipped.contains("Archived: skip →") && !skipped.contains("Specs applied"), "{skipped}");
    let refused = same(&["archive", "invalid", "-y"], "", 1);
    assert!(refused.contains("Validation failed:\n"), "the reason reaches the user: {refused}");
    same(&["archive", "invalid", "--no-validate", "-y", "--no-color"], "", 0);
    let refused = same(&["archive", "open", "-y"], "", 1);
    assert!(refused.contains("1/3 tasks complete"), "{refused}");
    same(&["archive", "open", "--mark-tasks-complete", "-y"], "", 0);

    let spec = |capability, rest: &[&'static str]| {
        let mut args = vec!["new", "artifact", "spec", capability, "--change", "demo", "--stdin"];
        args.extend(rest);
        args
    };
    for json in [&[][..], &["--json"]] {
        let refused = same(&spec("authentication", json), FRESH_DELTA, 1);
        assert!(refused.contains("Similar existing names:\n  - auth (canonical): "), "{refused}");
        assert!(refused.contains("re-run with --new."), "{refused}");
    }
    same(&spec("token-rotation", &["--new"]), FRESH_DELTA, 0);
    // A rewrite needs no `--new`, but it needs `--force`. The remote mode says
    // so by the version it did not read, not in the local mode's words.
    let rewritten = FRESH_DELTA.replace("It SHALL work.", "It SHALL work after the rewrite.");
    let unread = run_cli_stdin(&remote, &spec("token-rotation", &[]), Some(&pat), &rewritten);
    assert_eq!((unread.status.code(), unread.stdout.as_slice()), (Some(1), &b""[..]));
    assert_eq!(
        String::from_utf8_lossy(&unread.stderr),
        "Error: content changed since you read it — re-read it and re-apply your edit\n"
    );
    let token = "changes/demo/specs/token-rotation/spec.md";
    let read = |key: &str| crate::common::TestStore::sqlite(&db).content("demo", "backend", key);
    assert_eq!(read(token).as_deref(), Some(FRESH_DELTA), "the refused rewrite left it alone");
    same(&spec("token-rotation", &["--force"]), &rewritten, 0);
    assert_eq!(read(token), Some(rewritten), "the forced one replaced it");
    same(&spec("auth", &["--json"]), &auth_delta("MODIFIED", "R2", "keep working"), 0);
    same(&["new", "artifact", "spec", "brand-new", "--change", "no-such-change", "--stdin"], FRESH_DELTA, 1);

    // What the commands left behind.
    drop(server);
    let store = crate::common::TestStore::sqlite(&db);
    let stored = |key: &str| store.content("demo", "backend", key).unwrap_or_else(|| panic!("no document at {key}"));
    let auth = stored("specs/auth/spec.md");
    assert!(auth.contains("work better") && auth.contains("also work"), "two deltas landed: {auth}");
    assert!(!auth.contains("the skipped delta"), "the skipped one did not: {auth}");
    let here = std::fs::read_to_string(local.join("speclink").join("specs").join("auth").join("spec.md")).unwrap();
    assert_eq!(without_stamp(&auth), without_stamp(&here), "the same spec in both modes");

    let keys = store.keys("demo", "backend");
    let archived_tasks = keys.iter().find(|key| key.ends_with("-open/tasks.md")).expect("open is archived");
    assert_eq!(stored(archived_tasks), "- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n");
    let active = |name: &str| keys.iter().any(|key| key.starts_with(&format!("changes/{name}/")));
    assert_eq!(["stale", "demo", "skip", "invalid", "open"].map(active), [true, true, false, false, false], "{keys:?}");
    assert!(!keys.iter().any(|key| key.contains("authentication") || key.contains("brand-new")), "{keys:?}");
}

// --- a checkout on a server does what a local project does (change
// remote-checkout-parity) ---

/// The skill files of a project, by path from its skills folder.
fn skill_files(project: &Path) -> std::collections::BTreeMap<String, String> {
    let root = project.join(".claude").join("skills");
    let folders = std::fs::read_dir(&root).expect("the skills folder").flatten();
    folders
        .map(|folder| {
            let text = std::fs::read_to_string(folder.path().join("SKILL.md")).expect("a skill file");
            (folder.file_name().to_string_lossy().into_owned(), text)
        })
        .collect()
}

#[test]
fn a_checkout_on_a_server_does_what_a_local_project_does() {
    let _gate = crate::common::acquire_process_gate();
    let workdir = tempfile::tempdir().expect("workdir");
    let db = workdir.path().join("store.db");
    let (local, remote) = (workdir.path().join("main-local"), workdir.path().join("main-remote"));

    // The same documents, written at the same times: `later` was made first
    // and touched last; `demo` names a file no project has.
    const NOON: u64 = 1_794_484_800;
    let store = crate::common::TestStore::sqlite(&db);
    let put = |key: &str, text: &str, secs: u64| {
        store.put_at("demo", "backend", &[(key, text)], secs * 1000);
        let path = key.split('/').fold(local.join("speclink"), |path, part| path.join(part));
        std::fs::create_dir_all(path.parent().expect("a parent")).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put("config.yaml", "schema: spec-driven\nworktree: true\n", NOON);
    for (name, created, tasks, files, secs) in [
        ("later", days_ago(20), TASKS, "  - `src/here.rs`\n", NOON),
        ("demo", days_ago(3), TASKS, "  - `src/gone.rs`\n  - `src/here.rs`\n", NOON - 3600),
        ("add-auth", days_ago(2), "- [x] 1.1 done\n", "  - `src/here.rs`\n", NOON - 7200),
    ] {
        let change = |rel: &str| format!("changes/{name}/{rel}");
        put(&change(".meta.yaml"), &format!("schema: spec-driven\ncreated: {created}\n"), secs);
        put(&change("proposal.md"), &format!("## Why\n\nFor {name}.\n\n## Impact\n\n- Affected code:\n{files}"), secs);
        put(&change("design.md"), DESIGN, secs);
        put(&change("tasks.md"), tasks, secs);
        put(&change(&format!("specs/{name}-use/spec.md")), FRESH_DELTA, secs);
        set_modified(&local.join("speclink").join("changes").join(name), secs);
    }

    let config = write_config(workdir.path(), &db);
    let server = Server::start(&config);
    complete_setup(&server.base(), &server.setup_token());
    let (pat, _session) = create_pat_via_web(&server.base(), &invite(&config));
    let connection = format!("remote:\n  url: {}\n  repo: backend\n", server.project_url());
    for (project, connection) in [(&local, ""), (&remote, connection.as_str())] {
        std::fs::create_dir_all(project.join("src")).unwrap();
        std::fs::write(project.join("src").join("here.rs"), "").unwrap();
        std::fs::write(project.join(".gitignore"), ".speclink/\n").unwrap();
        std::fs::write(project.join(".speclink.yaml"), format!("tools:\n  - claude\n{connection}")).unwrap();
        git(project, &["init", "-q", "-b", "main"]);
        git(project, &["add", "-A"]);
        git(project, &["commit", "-q", "-m", "first"]);
    }

    // One command in both projects: (local, remote), with the exit code both
    // must have. The two projects' own names are the only path difference.
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("UTF-8 output").replace("-remote", "-local");
    let both_in = |here: &Path, there: &Path, args: &[&str], code: i32| -> [(String, String); 2] {
        let runs = [run_cli(here, args, None), run_cli(there, args, Some(&pat))];
        runs.map(|run| {
            assert_eq!(run.status.code(), Some(code), "{args:?}: {}{}", text(&run.stdout), text(&run.stderr));
            (text(&run.stdout), text(&run.stderr))
        })
    };
    let same = |args: &[&str], code: i32| -> String {
        let [here, there] = both_in(&local, &remote, args, code);
        assert_eq!(there, here, "{args:?}");
        there.0 + &there.1
    };

    // The order of the changes, and the names to choose from.
    for args in [
        &["list"][..],
        &["list", "--json"],
        &["list", "--sort", "created"],
        &["list", "--sort", "created", "--json"],
        &["list", "--sort", "name"],
        &["validate", "--changes"],
        &["validate", "--changes", "--json"],
    ] {
        same(args, 0);
    }
    assert!(same(&["list", "--no-color"], 0).find("later") < same(&["list", "--no-color"], 0).find("demo"));
    let several = same(&["archive"], 1);
    assert!(several.ends_with("Use --change to specify one: later, demo, add-auth\n"), "{several}");
    same(&["status"], 1);

    // The check before the first task: a missing file, an old change, and a
    // change with nothing left to do.
    let checks = |here: &Path, there: &Path, change: &str| -> serde_json::Value {
        let args = ["instructions", "apply", "--change", change, "--json"];
        let [here, there] = both_in(here, there, &args, 0);
        assert_eq!(there.1, "", "{change}: nothing on stderr");
        let (here, there) = (content_only(here.0.as_bytes()), content_only(there.0.as_bytes()));
        assert_eq!(there, here, "{change}");
        there["preflight"].clone()
    };
    let critical = checks(&local, &remote, "demo");
    assert_eq!(critical["status"], "critical");
    assert_eq!(critical["missingFiles"], serde_json::json!([{ "path": "src/gone.rs", "referencedIn": "proposal" }]));
    let old = checks(&local, &remote, "later");
    assert_eq!((&old["status"], &old["staleness"]["daysOld"]), (&"warnings".into(), &20.into()));
    assert_eq!(checks(&local, &remote, "add-auth"), serde_json::Value::Null, "all its tasks are done");

    // The skills, with the policy on. A worktree of each project: its own
    // files are what the check looks at, and it does not archive.
    both_in(&local, &remote, &["update"], 0);
    const WORKTREE_SKILLS: [&str; 2] = ["speclink-apply-with-worktree", "speclink-worktree-merge"];
    let worktree_skills = |project: &Path| WORKTREE_SKILLS.map(|skill| skill_files(project).contains_key(skill));
    assert_eq!([&local, &remote].map(|project| worktree_skills(project)), [[true; 2]; 2]);
    let worktrees = [&local, &remote].map(|project| {
        let mut name = project.file_name().unwrap().to_os_string();
        name.push("-add-auth");
        let path = project.with_file_name(name);
        git(project, &["worktree", "add", "-q", "-b", "speclink/add-auth", path.to_str().expect("a UTF-8 path")]);
        std::fs::write(path.join("src").join("gone.rs"), "").unwrap();
        path
    });
    assert_eq!(checks(&worktrees[0], &worktrees[1], "demo")["status"], "clean", "the worktree has the file");
    assert_eq!(checks(&local, &remote, "demo")["status"], "critical", "the main checkout still has not");
    let version = store.version("demo", "backend");
    for args in [&["archive", "add-auth"][..], &["archive", "add-auth", "--mark-tasks-complete"]] {
        let [here, there] = both_in(&worktrees[0], &worktrees[1], args, 1);
        assert_eq!((here.0.as_str(), there.0.as_str()), ("", ""), "{args:?}: nothing on stdout");
        assert!(there.1.contains("on branch 'speclink/add-auth'") && there.1.contains("not on the main branch"), "{}", there.1);
        assert_eq!(there.1.lines().last(), here.1.lines().last(), "the same way out");
    }
    assert_eq!(store.version("demo", "backend"), version, "the refused archives wrote nothing");

    // The policy stays on while the worktree is open, and takes the skills
    // with it when it goes and when it comes back.
    let skills = [&local, &remote].map(|project| skill_files(project));
    let refused = same(&["workflow-config", "set", "worktree", "false"], 1);
    assert!(refused.contains("add-auth (speclink/add-auth) at "), "{refused}");
    assert_eq!([&local, &remote].map(|project| skill_files(project)), skills);
    assert_eq!(store.version("demo", "backend"), version, "the refused write wrote nothing");
    for (project, worktree) in [&local, &remote].into_iter().zip(&worktrees) {
        git(project, &["worktree", "remove", "--force", worktree.to_str().expect("a UTF-8 path")]);
    }
    for (value, on) in [("false", false), ("true", true)] {
        let [here, there] = both_in(&local, &remote, &["workflow-config", "set", "worktree", value], 0);
        // Each mode names its own document: a path in the project, or the Server's.
        assert_eq!(there.0, here.0.replace("speclink/config.yaml", "config.yaml"), "{value}");
        assert_eq!(there.1, here.1, "{value}");
        assert_eq!([&local, &remote].map(|project| worktree_skills(project)), [[on; 2]; 2], "{value}");
        let synced = skill_files(&remote);
        both_in(&local, &remote, &["update"], 0);
        assert_eq!(skill_files(&remote), synced, "{value}: `speclink update` has nothing to add");
    }

    // Archiving in the main checkout, down to the change that needs no name.
    let archived = |args: &[&str]| {
        let [here, there] = both_in(&local, &remote, args, 0);
        // The one line a remote archive does not have: it keeps no local backup.
        let here = here.0.replace("Snapshot created for unarchive support.\n", "");
        assert_eq!(without_date(&there.0), without_date(&here), "{args:?}");
        there.0
    };
    archived(&["archive", "add-auth", "--no-color"]);
    archived(&["archive", "later", "--mark-tasks-complete", "--no-color"]);
    same(&["archive", "--no-color"], 1);
    let only = archived(&["archive", "--mark-tasks-complete", "--no-color"]);
    assert!(only.contains("Archived: demo →"), "{only}");
    let none = same(&["archive"], 1);
    assert!(none.contains("No active changes."), "{none}");
    // What the three archives wrote.
    for spec in ["add-auth-use", "later-use", "demo-use"] {
        let here = std::fs::read_to_string(local.join("speclink").join("specs").join(spec).join("spec.md")).unwrap();
        let there = store.content("demo", "backend", &format!("specs/{spec}/spec.md")).expect("the spec is on the server");
        assert_eq!(without_stamp(&there), without_stamp(&here), "{spec}");
    }
}

// --- quality stamps in the two modes (change remote-stale-stamp-guard) ---

/// The lines of a change's metadata that belong to the two stamps. What the
/// modes may differ in is replaced, and nothing else: each time, once it reads
/// as one, and the commit, once it is `head` of the checkout it was made in.
fn stamps_of(meta: &str, head: &str) -> String {
    let mut in_stamp = false;
    let mut out = String::new();
    for line in meta.lines() {
        // A list under a key is indented, or starts with its dash.
        if !line.starts_with([' ', '-']) {
            in_stamp = line.starts_with("reviewed_") || line.starts_with("verified_");
        }
        if !in_stamp {
            continue;
        }
        let line = match line.split_once(": ") {
            Some((key, time)) if key.ends_with("ed_at") => {
                let time = time.trim_matches(['"', '\'']);
                let digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
                let clock = time.split_once('T').map(|(_, clock)| clock).unwrap_or_default();
                assert!(clock.get(..8).is_some_and(|hms| hms.split(':').all(digits)), "{line}");
                format!("{key}: <time>")
            }
            Some((key, commit)) if key.ends_with("_commit") => {
                assert_eq!(commit.trim_matches(['"', '\'']), head, "{line}");
                format!("{key}: <HEAD>")
            }
            _ => line.to_string(),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[test]
fn stamps_are_carried_and_guard_the_archive_the_same_in_both_modes() {
    const NOT_IN_HISTORY: &str = "not in the history of this checkout";
    let _gate = crate::common::acquire_process_gate();
    let workdir = tempfile::tempdir().expect("workdir");
    let db = workdir.path().join("store.db");
    let (local, remote) = (workdir.path().join("main-local"), workdir.path().join("main-remote"));
    let store = crate::common::TestStore::sqlite(&db);
    let mut documents = vec![("config.yaml".to_string(), "schema: spec-driven\n".to_string())];
    for name in ["carried", "edited"] {
        documents.push((format!("changes/{name}/.meta.yaml"), "schema: spec-driven\ncreated: 2026-11-01\n".to_string()));
        documents.push((format!("changes/{name}/proposal.md"), PROPOSAL.to_string()));
        documents.push((format!("changes/{name}/tasks.md"), "- [x] 1.1 done\n".to_string()));
        documents.push((format!("changes/{name}/specs/{name}-use/spec.md"), FRESH_DELTA.to_string()));
    }
    let by_key: Vec<(&str, &str)> = documents.iter().map(|(key, text)| (key.as_str(), text.as_str())).collect();
    store.put("demo", "backend", &by_key);
    for (key, text) in &documents {
        let path = key.split('/').fold(local.join("speclink"), |path, part| path.join(part));
        std::fs::create_dir_all(path.parent().expect("a parent")).unwrap();
        std::fs::write(path, text).unwrap();
    }

    let config = write_config(workdir.path(), &db);
    let server = Server::start(&config);
    complete_setup(&server.base(), &server.setup_token());
    let (pat, _session) = create_pat_via_web(&server.base(), &invite(&config));
    let projects = [&local, &remote];
    let app = |edits: &[(usize, &str)]| -> String {
        let line = |n: usize| edits.iter().find(|(at, _)| *at == n).map_or(format!("line {n}"), |(_, text)| text.to_string());
        (1..=40).map(|n| line(n) + "\n").collect()
    };
    let write = |rel: &str, text: &str| {
        projects.iter().for_each(|project| std::fs::write(project.join(rel), text).unwrap());
    };
    let git_both = |args: &[&str]| projects.map(|project| git(project, args));
    let commit_both = |message: &str| {
        git_both(&["add", "-A"]);
        // The stamps are files of the local project only.
        git_both(&["commit", "-q", "--allow-empty", "-m", message]);
        git_both(&["rev-parse", "HEAD"])
    };
    let connection = format!("remote:\n  url: {}\n  repo: backend\n", server.project_url());
    std::fs::create_dir_all(&remote).unwrap();
    std::fs::write(local.join(".speclink.yaml"), "tools:\n  - claude\n").unwrap();
    std::fs::write(remote.join(".speclink.yaml"), format!("tools:\n  - claude\n{connection}")).unwrap();
    write(".gitignore", ".speclink/\n");
    write("app.txt", &app(&[]));
    write("lib.rs", "fn demo() {}\n");
    git_both(&["init", "-q", "-b", "main"]);
    // The same person in both modes: git says who it is in one of them.
    git_both(&["config", "user.name", DISPLAY]);
    git_both(&["config", "user.email", EMAIL]);
    commit_both("first");

    // One command in both projects, with the exit code both must have.
    let same = |args: &[&str], stdin: &str, code: i32| -> (String, String) {
        let (here, there) = std::thread::scope(|scope| {
            let here = scope.spawn(|| run_cli_stdin(&local, args, None, stdin));
            let there = run_cli_stdin(&remote, args, Some(&pat), stdin);
            (here.join().expect("the local run"), there)
        });
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("UTF-8 output");
        assert_eq!((there.status.code(), here.status.code()), (Some(code), Some(code)), "{args:?}: {}", text(&there.stderr));
        // The one line only a remote archive has: its checkout can be behind the
        // code somebody else stamped. Each caller says whether it is there.
        let there_err = text(&there.stderr);
        let common: String = there_err.split_inclusive('\n').filter(|line| !line.contains(NOT_IN_HISTORY)).collect();
        assert_eq!(common, text(&here.stderr), "stderr of {args:?}");
        // The one line a remote archive does not have: it keeps no local backup.
        let here_out = text(&here.stdout).replace("Snapshot created for unarchive support.\n", "");
        assert_eq!(without_date(&text(&there.stdout)), without_date(&here_out), "stdout of {args:?}");
        (text(&there.stdout), there_err)
    };
    // The stamps of a change in both modes, which have to agree.
    let key = |name: &str| format!("changes/{name}/.meta.yaml");
    let stamps = |name: &str| -> String {
        let [here_head, there_head] = git_both(&["rev-parse", "HEAD"]);
        let here = std::fs::read_to_string(local.join("speclink").join("changes").join(name).join(".meta.yaml")).unwrap();
        let there = store.content("demo", "backend", &key(name)).expect("the change is on the server");
        let (here, there) = (stamps_of(&here, &here_head), stamps_of(&there, &there_head));
        assert_eq!(there, here, "{name}");
        there
    };
    let stamp = |name: &str, scope: &str| {
        for station in ["review", "verify"] {
            same(&[station, "add-round", name, "--stdin"], &format!("**Scope**: {scope}\n"), 0);
            same(&[station, "stamp", name], "", 0);
        }
    };

    // Stamped on a branch; the main branch edits another line of the same file.
    git_both(&["switch", "-q", "-c", "speclink/carried"]);
    write("app.txt", &app(&[(5, "ours")]));
    let [_, stamped_at] = commit_both("work");
    stamp("carried", "app.txt, lib.rs");
    let stamped = stamps("carried");
    assert!(stamped.contains("reviewed_commit") && stamped.contains("verified_commit"), "{stamped}");
    commit_both("stamps");
    git_both(&["tag", "stamped"]);
    git_both(&["switch", "-q", "main"]);
    write("app.txt", &app(&[(35, "theirs")]));
    commit_both("main moves on");
    git_both(&["switch", "-q", "speclink/carried"]);
    git_both(&["rebase", "-q", "main"]);

    // Nothing vouches for the merged file until the stamps are carried over.
    let version = store.version("demo", "backend");
    let (_, stale) = same(&["archive", "carried"], "", 1);
    assert_eq!(stale.matches("'app.txt' changed after the stamp").count(), 2, "{stale}");
    let behind: Vec<&str> = stale.lines().filter(|line| line.contains(NOT_IN_HISTORY)).collect();
    assert!(behind.len() == 1 && behind[0].contains(&stamped_at), "the rebase rewrote that commit: {stale}");
    assert_eq!(store.version("demo", "backend"), version, "the refused archive wrote nothing");
    let carry = ["review", "carry", "carried", "--base", "main", "--stamped", "stamped", "--json"];
    let (carried, _) = same(&carry, "", 0);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&carried).unwrap()["state"], "carried", "{carried}");
    let after = stamps("carried");
    assert_ne!(after, stamped);
    assert!(after.contains("reviewed_carried_at") && after.contains("verified_carried_at"), "{after}");
    let version = store.version("demo", "backend");
    let again = ["review", "carry", "carried", "--base", "main", "--stamped", "HEAD", "--json"];
    let (again, _) = same(&again, "", 0);
    assert!(again.contains("\"unchanged\""), "{again}");
    assert_eq!(store.version("demo", "backend"), version, "there was nothing left to write");

    commit_both("carried stamps");
    git_both(&["switch", "-q", "main"]);
    git_both(&["merge", "-q", "--ff-only", "speclink/carried"]);
    let (archived, _) = same(&["archive", "carried", "--no-color"], "", 0);
    assert!(archived.contains("Archived: carried →"), "{archived}");

    // Code that changed after the stamp, committed or not.
    stamp("edited", "lib.rs");
    stamps("edited");
    let version = store.version("demo", "backend");
    write("lib.rs", "fn demo() { edited() }\n");
    for args in [&["archive", "edited"][..], &["archive", "edited", "--mark-tasks-complete", "--no-color"]] {
        let (_, stale) = same(args, "", 1);
        assert_eq!(stale.matches("'lib.rs' changed after the stamp").count(), 2, "{stale}");
        assert!(!stale.contains(NOT_IN_HISTORY), "{stale}");
    }
    commit_both("edited after the stamp");
    same(&["archive", "edited"], "", 1);
    assert_eq!(store.version("demo", "backend"), version, "the refused archives wrote nothing");
    write("lib.rs", "fn demo() {}\n");
    same(&["archive", "edited", "--no-color"], "", 0);
}
