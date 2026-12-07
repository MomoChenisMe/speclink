//! `speclink auth login`'s method flags against a fake server
//! (client-browser-login D8；規格「登入方式的探索與選擇」).
//!
//! These runs drive the real binary, so every case here ends before a
//! credential could be stored: the binary would reach for the real OS keychain,
//! and on a developer's machine it would open a real browser. The flows that
//! do store a credential are pinned at the function level, in
//! `src/verbs/connection.rs`, against an in-memory keyring.

use crate::fake_server::Fake;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};

/// A server that answers `auth-methods` as told and 404s everything else.
fn fake(auth_methods: (u16, &'static str)) -> Fake {
    let server = Fake::new();
    server.route("/api/speclink/v1/auth-methods", auth_methods.0, auth_methods.1);
    server
}

/// A throwaway project connected to `url`, with a throwaway home.
struct Project {
    dir: PathBuf,
    home: PathBuf,
}

impl Project {
    fn new(tag: &str, url: &str) -> Project {
        let base = std::env::temp_dir().join(format!("speclink-cli-login-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (dir, home) = (base.join("project"), base.join("home"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(dir.join(".speclink.yaml"), format!("remote:\n  url: {url}\n")).unwrap();
        Project { dir, home }
    }

    /// Run with a piped (non-terminal) stdin.
    fn run(&self, args: &[&str], stdin: &str) -> Output {
        self.run_as(args, stdin, None)
    }

    /// [`Project::run`], with `SPECLINK_TOKEN` set to `token` when one is given.
    fn run_as(&self, args: &[&str], stdin: &str, token: Option<&str>) -> Output {
        let mut child = self.spawn(args, token);
        child.stdin.as_mut().unwrap().write_all(stdin.as_bytes()).unwrap();
        child.wait_with_output().expect("wait speclink")
    }

    /// Start the binary in this project with its three streams piped, and
    /// `SPECLINK_TOKEN` set to `token` when one is given. The caller owns
    /// stdin: it stays open until the caller drops it.
    fn spawn(&self, args: &[&str], token: Option<&str>) -> Child {
        let mut command = Command::new(env!("CARGO_BIN_EXE_speclink"));
        match token {
            Some(token) => command.env("SPECLINK_TOKEN", token),
            None => command.env_remove("SPECLINK_TOKEN"),
        };
        command
            .args(args)
            .current_dir(&self.dir)
            .env_remove("SPECLINK_STORE_URL")
            .env("USERPROFILE", &self.home)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn speclink")
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.dir.parent().unwrap());
    }
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

const DEVICE_ONLY: (u16, &str) = (200, r#"{"methods":["device"]}"#);

#[test]
fn any_two_login_flags_conflict_before_any_request() {
    let server = fake(DEVICE_ONLY);
    let project = Project::new("conflict", &server.project_url());
    let flags = ["--browser", "--device", "--pat", "--token-stdin"];

    for (i, a) in flags.iter().enumerate() {
        for b in &flags[i + 1..] {
            let out = project.run(&["auth", "login", a, b], "");
            assert!(!out.status.success(), "{a} {b} must be refused");
            assert!(stderr_of(&out).contains("cannot be used with"), "{a} {b}: {}", stderr_of(&out));
        }
    }
    assert!(server.paths().is_empty(), "a refused invocation sends nothing: {:?}", server.paths());
}

#[test]
fn browser_on_a_server_without_browser_login_lists_what_it_supports() {
    let server = fake(DEVICE_ONLY);
    let project = Project::new("browser-device-only", &server.project_url());

    let out = project.run(&["auth", "login", "--browser"], "");

    assert!(!out.status.success());
    let err = stderr_of(&out);
    assert!(err.contains("does not support browser login") && err.contains("device"), "{err}");
    assert_eq!(server.paths(), vec!["/api/speclink/v1/auth-methods".to_string()], "no login starts");
}

#[test]
fn browser_on_a_server_that_declares_nothing_says_so() {
    let server = fake((404, r#"{"status":404,"reason":"not_found","message":"no route"}"#));
    let project = Project::new("browser-undeclared", &server.project_url());

    let out = project.run(&["auth", "login", "--browser"], "");

    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("does not declare browser login"), "{}", stderr_of(&out));
    assert_eq!(server.paths(), vec!["/api/speclink/v1/auth-methods".to_string()]);
}

#[test]
fn device_on_a_token_only_server_lists_what_it_supports() {
    let server = fake((200, r#"{"methods":["token"]}"#));
    let project = Project::new("device-token-only", &server.project_url());

    let out = project.run(&["auth", "login", "--device"], "");

    assert!(!out.status.success());
    let err = stderr_of(&out);
    assert!(err.contains("does not support device login") && err.contains("token"), "{err}");
    assert_eq!(server.paths(), vec!["/api/speclink/v1/auth-methods".to_string()], "no device flow starts");
}

/// A broken server is a connection error, never a reason to try something else.
#[test]
fn a_failing_discovery_is_a_connection_error() {
    let server = fake((500, "boom"));
    let project = Project::new("discovery-5xx", &server.project_url());

    let out = project.run(&["auth", "login", "--browser"], "");

    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("server unavailable"), "{}", stderr_of(&out));
    assert_eq!(server.paths(), vec!["/api/speclink/v1/auth-methods".to_string()]);
}

/// spec remote-auth「--pat 的輸入以第一個非空白行為準」, scenario「開頭的空白行被略過」:
/// the user pastes a token whose clipboard starts with blank lines, presses
/// Enter, and keeps stdin open. No Server answers here, so the login stops at
/// the identity lookup, before the binary reads or writes a keyring.
#[test]
fn pat_skips_blank_lines_and_starts_at_the_token_without_waiting_for_the_end_of_stdin() {
    let server = Fake::new();
    let project = Project::new("pat-blank-lines", &server.project_url());
    let mut child = project.spawn(&["auth", "login", "--pat"], None);
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"\n  \nspk_pat_never_stored\n").unwrap();
    stdin.flush().unwrap();

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("`auth login --pat` was still waiting for the end of stdin after the token line");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    drop(stdin);
    let out = child.wait_with_output().expect("wait speclink");

    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("no Speclink server found at"), "{}", stderr_of(&out));
    assert_eq!(
        server.paths(),
        vec!["/api/speclink/v1/whoami".to_string(), "/auth/whoami".to_string()],
        "the token line started the login"
    );
}

/// Scenario「stdin 結束前沒有非空白行時不留憑證」: an empty token stores
/// nothing, so the binary reads no keyring here.
#[test]
fn pat_with_only_blank_lines_before_the_end_of_stdin_is_an_empty_token() {
    let server = Fake::new();
    let project = Project::new("pat-no-token", &server.project_url());

    let out = project.run(&["auth", "login", "--pat"], "\n\n");

    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("empty token"), "{}", stderr_of(&out));
    assert!(server.paths().is_empty(), "{:?}", server.paths());
}

#[test]
fn no_flag_without_a_terminal_sends_no_request() {
    let server = fake(DEVICE_ONLY);
    let project = Project::new("no-tty", &server.project_url());

    let out = project.run(&["auth", "login"], "");

    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("--token-stdin"), "{}", stderr_of(&out));
    assert!(server.paths().is_empty(), "{:?}", server.paths());
}

/// spec remote-auth「登入與憑證以伺服器根為準」, scenario「SPECLINK_TOKEN 在路徑
/// 前綴底下照常優先」: the environment token needs no stored credential, so the
/// binary reads no keyring here. The Server answers under `/team` only.
#[test]
fn speclink_token_under_a_path_prefix_is_the_env_source() {
    let server = Fake::new();
    server.route(
        "/team/api/speclink/v1/projects/acme/whoami",
        200,
        r#"{"user":{"name":"Dev <dev@example.com>","handle":"dev"},"repos":[]}"#,
    );
    let project = Project::new("env-prefix", &format!("{}/team/api/speclink/v1/projects/acme", server.origin));

    let out = project.run_as(&["auth", "status", "--json"], "", Some("env-token"));

    assert!(out.status.success(), "{}", stderr_of(&out));
    let payload: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a JSON payload");
    assert_eq!(payload["credentialSource"], serde_json::json!("env"));
    assert!(payload["credentialSource"].is_string());
    assert_eq!(payload["user"]["name"], "Dev <dev@example.com>");
    assert_eq!(payload["user"]["handle"], "dev");
    assert_eq!(server.paths(), vec!["/team/api/speclink/v1/projects/acme/whoami".to_string()]);
}
