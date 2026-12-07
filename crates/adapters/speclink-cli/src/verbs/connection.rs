//! Connection management: link, unlink, auth.
//!
//! ModeFree by declaration — these verbs change the store mode rather than
//! consume it, so they resolve the connection themselves instead of going
//! through dispatch's mode shapes.

use anyhow::{anyhow, bail, Result};
use clap::{Args, Subcommand};
use speclink_core as core;
use speclink_protocol::query as protocol_query;
use speclink_remote::auth as remote_auth;
use speclink_remote::client::Client as RemoteClient;
use speclink_remote::credentials as remote_credentials;
use speclink_remote::credentials::CredentialStore;
use speclink_remote::login::{
    self as remote_login, LoginOutcome, LoginPhase, LoginTarget, Method, PatLoginOutcome, Plan,
};
use std::cell::RefCell;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::color;
use crate::remote_base::{check_repo, git_reference_warning};

#[derive(Args)]
pub(crate) struct LinkArgs {
    /// Project-scoped connection URL
    url: String,
    /// This repo's registered name in the remote project
    #[arg(long)]
    repo: Option<String>,
}
#[derive(Args)]
pub(crate) struct AuthArgs {
    #[command(subcommand)]
    command: AuthCommands,
}
#[derive(Subcommand)]
enum AuthCommands {
    /// Log in to the connected server (the first method it supports of: browser, device, token)
    Login {
        /// Sign in through the server's login service in a browser
        #[arg(long, conflicts_with_all = ["device", "pat", "token_stdin"])]
        browser: bool,
        /// Authorize this device with a code
        #[arg(long, conflicts_with_all = ["pat", "token_stdin"])]
        device: bool,
        /// Read a personal access token from stdin (CI/scripted use)
        #[arg(long = "token-stdin", conflicts_with = "pat")]
        token_stdin: bool,
        /// Paste a personal access token instead of authorizing this device
        #[arg(long = "pat")]
        pat: bool,
    },
    /// Show the current identity and repo validation result
    Status {
        /// Emit the identity and credential source as JSON
        #[arg(long)]
        json: bool,
    },
    /// Log out: revoke this device's credential family and clear local credentials
    Logout,
}
pub(crate) fn cmd_link(a: LinkArgs) -> Result<()> {
    let root = std::env::current_dir()?;
    let origin = remote_auth::server_root_of(&a.url);
    // The full ladder, not just the file: a desktop login already covers this
    // origin, and reporting "no credentials yet" at it would be a lie.
    match remote_auth::resolve_credential(&origin).ok().flatten() {
        Some(resolved) => {
            let token = resolved.token;
            let whoami = RemoteClient::new(&a.url, &token, None).whoami()?;
            // Before anything is written: a refused repo leaves the file as it was.
            check_repo(&whoami, &a.url, a.repo.as_deref())?;
            if let Some(repo) = a.repo.as_deref() {
                println!("{} Repo '{repo}' is registered in this project", color::green("✓"));
            }
            core::config::write_remote_section(&root, &a.url, a.repo.as_deref())?;
            println!("{} Linked to {}", color::green("✓"), a.url);
            git_reference_warning(&root, a.repo.as_deref(), &whoami);
            Ok(())
        }
        None => {
            core::config::write_remote_section(&root, &a.url, a.repo.as_deref())?;
            println!("{} Linked to {}", color::green("✓"), a.url);
            println!("  No credentials yet — run `speclink auth login` to connect");
            Ok(())
        }
    }
}
pub(crate) fn cmd_unlink() -> Result<()> {
    let root = core::workspace::Workspace::discover_cwd()?
        .map(|ws| ws.root)
        .unwrap_or(std::env::current_dir()?);
    if !core::config::remove_remote_section(&root)? {
        bail!("No remote connection to remove (no `remote:` section in .speclink.yaml)");
    }
    println!(
        "{} Removed the remote section from .speclink.yaml — back to the local fs store",
        color::green("✓")
    );
    Ok(())
}
pub(crate) fn cmd_auth(a: AuthArgs) -> Result<()> {
    // Every auth verb needs the connection (its server root keys the credentials).
    let Some(ws) = core::workspace::Workspace::discover_cwd()? else {
        bail!("Not connected to a remote store — run `speclink link <url>` first");
    };
    let conn = match speclink_host::context::resolve_store_mode(&ws)?.mode {
        core::workspace::StoreMode::Remote(conn) => conn,
        core::workspace::StoreMode::Fs => {
            bail!("Not connected to a remote store — run `speclink link <url>` first")
        }
    };
    let origin = remote_auth::server_root_of(&conn.url);
    let store = remote_credentials::KeyringCredentialStore;
    let mut stdout = std::io::stdout();
    let sleep_secs = |secs: u64| std::thread::sleep(std::time::Duration::from_secs(secs));
    let first_line_only = matches!(a.command, AuthCommands::Login { pat: true, .. });
    let read_token = || read_token_from(&mut std::io::stdin().lock(), first_line_only);
    let env = AuthEnv {
        store: &store,
        config_dir: remote_auth::speclink_config_dir(),
        env_token: std::env::var("SPECLINK_TOKEN").ok(),
        interactive: std::io::stdin().is_terminal(),
        read_token: &read_token,
        open_browser: &open_system_browser,
        sleep_secs: &sleep_secs,
        out: RefCell::new(&mut stdout),
    };
    match a.command {
        AuthCommands::Login { browser, device, token_stdin, pat } => {
            let request = if token_stdin || pat {
                LoginRequest::Pat { prompt: pat }
            } else if browser {
                LoginRequest::Browser
            } else if device {
                LoginRequest::Device
            } else {
                LoginRequest::Auto
            };
            auth_login(&conn, &origin, request, &env)
        }
        AuthCommands::Status { json } => auth_status(&ws.root, &conn, &origin, json, &env),
        AuthCommands::Logout => auth_logout(&origin, &env),
    }
}

/// What the auth verbs reach outside the process: the keyring, the user-level
/// config directory, `SPECLINK_TOKEN`, the terminal and the browser.
/// `cmd_auth` builds the real one; the tests build one around an in-memory
/// keyring and a captured stdout.
struct AuthEnv<'a> {
    store: &'a dyn CredentialStore,
    config_dir: PathBuf,
    env_token: Option<String>,
    interactive: bool,
    read_token: &'a dyn Fn() -> String,
    open_browser: &'a dyn Fn(&str) -> bool,
    sleep_secs: &'a dyn Fn(u64),
    out: RefCell<&'a mut dyn Write>,
}

impl AuthEnv<'_> {
    /// Where a login for `origin` acts: this env's keyring, with the rotation
    /// lock in the config directory.
    fn target<'a>(&'a self, origin: &'a str) -> LoginTarget<'a> {
        LoginTarget { origin, credentials: self.store, lock_dir: &self.config_dir }
    }
}

impl remote_login::LoginIo for AuthEnv<'_> {
    fn phase(&self, phase: LoginPhase) {
        let mut out = self.out.borrow_mut();
        match phase {
            LoginPhase::AwaitingDevice { verification_uri, user_code, .. } => {
                let _ = writeln!(out, "Open {verification_uri} and enter code: {user_code}");
                let _ = writeln!(out, "Waiting for approval…");
            }
            LoginPhase::AwaitingBrowser { url, .. } => {
                let _ = writeln!(out, "Open this URL to sign in:");
                let _ = writeln!(out, "  {url}");
                let _ = writeln!(out, "Waiting for the sign-in…");
            }
        }
    }

    fn open_browser(&self, url: &str) -> bool {
        (self.open_browser)(url)
    }

    fn sleep_secs(&self, secs: u64) {
        (self.sleep_secs)(secs)
    }

    /// Ctrl-C ends the process; there is nothing else to cancel with.
    fn cancelled(&self) -> bool {
        false
    }
}

/// Which login `auth login`'s flags asked for.
enum LoginRequest {
    /// No flag: the first method the server supports.
    Auto,
    Browser,
    Device,
    /// `--pat` (prompt for it) or `--token-stdin` (read it from stdin).
    Pat { prompt: bool },
}

fn auth_login(
    conn: &core::workspace::RemoteConnection,
    origin: &str,
    request: LoginRequest,
    env: &AuthEnv,
) -> Result<()> {
    let preference = match request {
        LoginRequest::Pat { prompt } => return login_with_pat(origin, prompt, env),
        // A flagless login needs a terminal to show a code or a URL in. In a
        // pipeline the form that works is the token one — never a silent
        // downgrade.
        LoginRequest::Auto if !env.interactive => bail!(
            "`speclink auth login` needs a terminal to authorize this device — use `--token-stdin` to pipe a personal access token instead"
        ),
        LoginRequest::Auto => None,
        LoginRequest::Browser => Some(Method::Browser),
        LoginRequest::Device => Some(Method::Device),
    };
    let discovery = remote_login::discover(origin).map_err(|e| anyhow!(e.message))?;
    let plan = remote_login::choose(&discovery, preference)?;
    let browser = matches!(plan, Plan::Browser(_));
    let kind = if browser { "browser" } else { "device" };

    match remote_login::login(&env.target(origin), &plan, env) {
        LoginOutcome::LoggedIn { display, .. } => {
            let mut out = env.out.borrow_mut();
            let _ = writeln!(out, "{} Logged in as {display}", color::green("✓"));
            if let Some(repo) = conn.repo.as_deref() {
                let _ = writeln!(out, "Connected to repo '{repo}'");
            }
            Ok(())
        }
        LoginOutcome::LoggedInWithoutIdentity { message } => {
            let _ = writeln!(env.out.borrow_mut(), "{} Logged in", color::green("✓"));
            eprintln!("speclink: warning: could not read the identity of this login ({message})");
            Ok(())
        }
        LoginOutcome::Denied if browser => {
            bail!("sign-in was denied at the login service — nothing was stored")
        }
        LoginOutcome::Denied => bail!("authorization denied — nothing was stored"),
        LoginOutcome::Expired if browser => bail!(
            "the sign-in timed out — nobody came back from the login service within {} minutes; run `speclink auth login` again",
            remote_login::BROWSER_LOGIN_WINDOW_SECS / 60
        ),
        LoginOutcome::Expired => {
            bail!("authorization expired before it was approved — run `speclink auth login` again")
        }
        LoginOutcome::Cancelled => bail!("login cancelled — nothing was stored"),
        LoginOutcome::Unsupported => {
            bail!("this server does not offer device authorization — use `speclink auth login --pat`")
        }
        LoginOutcome::TokenRequired => bail!(
            "this server only accepts personal access tokens — use `speclink auth login --pat`, or `--token-stdin` to pipe one in"
        ),
        LoginOutcome::KeychainUnavailable => bail!(
            "no system keychain available on this machine — a {kind} login's refresh credential is never written to a plain file; use `speclink auth login --pat` or set SPECLINK_TOKEN"
        ),
        LoginOutcome::Failed(message) => bail!("{message}"),
    }
}

/// Read a token from `input`. `--pat` stops at the end of the first line with
/// content: a person pastes the token and presses Enter, and nothing closes
/// stdin after that. Blank lines before it are skipped — a clipboard that
/// starts with one would otherwise leave the token in the terminal for the
/// shell to run. `--token-stdin` reads to the end, as a pipe feeds it. A
/// failed read gives what was read before it, as reading stdin always did.
fn read_token_from(input: &mut dyn BufRead, first_line_only: bool) -> String {
    let mut buf = String::new();
    if !first_line_only {
        let _ = input.read_to_string(&mut buf);
        return buf;
    }
    loop {
        buf.clear();
        match input.read_line(&mut buf) {
            Ok(read) if read > 0 && buf.trim().is_empty() => continue,
            // The token line, the end of the input, or a failed read.
            _ => return buf,
        }
    }
}

/// The PAT tracks: paste interactively, or pipe from stdin for CI. The token
/// is checked before it is stored, so a rejected one is never written; it goes
/// to the keyring, or to the credentials file when there is no keyring.
fn login_with_pat(origin: &str, prompt: bool, env: &AuthEnv) -> Result<()> {
    if prompt {
        eprint!("Paste your personal access token: ");
    }
    let token = (env.read_token)().trim().to_string();
    if token.is_empty() {
        bail!("empty token — nothing stored");
    }
    match remote_login::pat_login(&env.target(origin), &token, Some(&env.config_dir)) {
        PatLoginOutcome::LoggedIn { display, handle } => {
            print_identity(env, &display, &handle);
            Ok(())
        }
        PatLoginOutcome::Denied => bail!("authentication failed — run `speclink auth login`"),
        PatLoginOutcome::NoServer => {
            bail!("no Speclink server found at {origin} — check the server address in .speclink.yaml")
        }
        // Not reachable with a credentials file to fall back to; said plainly all the same.
        PatLoginOutcome::KeychainUnavailable => bail!("no system keychain available on this machine"),
        PatLoginOutcome::Failed(message) => bail!("{message}"),
    }
}

fn auth_status(
    root: &Path,
    conn: &core::workspace::RemoteConnection,
    origin: &str,
    json: bool,
    env: &AuthEnv,
) -> Result<()> {
    let resolved =
        remote_auth::resolve_credential_at(&env.config_dir, origin, env.store, env.env_token.clone())
            .map_err(|e| anyhow!(e.message()))?;
    let Some(resolved) = resolved else {
        bail!("Not logged in to {origin} — run `speclink auth login`");
    };
    let whoami = RemoteClient::new(&conn.url, &resolved.token, None).whoami()?;
    if json {
        let payload = serde_json::to_string_pretty(&status_json(&whoami, resolved.source))?;
        writeln!(env.out.borrow_mut(), "{payload}")?;
        return Ok(());
    }
    print_identity(env, &whoami.user.name, &whoami.user.handle);
    let mut out = env.out.borrow_mut();
    writeln!(out, "  Credential from: {}", resolved.source.describe())?;
    // A repo problem is a line of advice here, not a failure: the identity
    // and the credential are what this verb reports.
    match (check_repo(&whoami, &conn.url, conn.repo.as_deref()), conn.repo.as_deref()) {
        (Err(e), _) => writeln!(out, "! {e}")?,
        (Ok(()), Some(repo)) => writeln!(out, "Repo '{repo}' is registered in this project")?,
        (Ok(()), None) => {}
    }
    git_reference_warning(root, conn.repo.as_deref(), &whoami);
    Ok(())
}

/// `auth status --json`: the identity and the ladder layer it came from.
fn status_json(
    whoami: &protocol_query::WhoamiResponse,
    source: remote_auth::CredentialSource,
) -> impl serde::Serialize {
    serde_json::json!({
        "user": {
            "name": whoami.user.name,
            "handle": whoami.user.handle,
        },
        "credentialSource": source.as_str(),
    })
}

/// Logout revokes what can be revoked, then clears every local credential for
/// the origin. A device family is shared with the desktop app, so this logs the
/// whole machine out — the symmetric cost of one login covering both. The
/// server-side PAT is left alone: it is a separate credential the user manages,
/// possibly in use from another machine.
fn auth_logout(origin: &str, env: &AuthEnv) -> Result<()> {
    let outcome = remote_login::logout(origin, env.store, Some(&env.config_dir)).map_err(|e| anyhow!(e))?;
    if !outcome.was_logged_in {
        bail!("Not logged in to {origin}");
    }
    // A revoke that cannot reach anyone still leaves nothing usable here; the
    // credential outliving us is worth a warning, not a failed logout.
    if let Some(warning) = outcome.revoke_warning {
        eprintln!("speclink: warning: {warning}");
    }
    let _ = writeln!(env.out.borrow_mut(), "{} Logged out of {origin}", color::green("✓"));
    Ok(())
}

/// Best-effort launch of the system browser.
fn open_system_browser(url: &str) -> bool {
    browser_command(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// The platform's URL opener, with the URL as its last argument. No shell sees
/// the URL: on Windows `cmd /C start` would split an authorization URL at its
/// first `&` and run the rest as commands, so the URL goes to the shell's URL
/// handler directly.
fn browser_command(url: &str) -> std::process::Command {
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(url);
    cmd
}

fn print_identity(env: &AuthEnv, name: &str, handle: &str) {
    let mut out = env.out.borrow_mut();
    if handle.is_empty() {
        let _ = writeln!(out, "{} Logged in as {name}", color::green("✓"));
    } else {
        let _ = writeln!(out, "{} Logged in as {name} (@{handle})", color::green("✓"));
    }
}

/// The fake server the binary tests use, shared by path: unit tests and
/// integration tests are separate crates.
#[cfg(test)]
#[path = "../../tests/it/fake_server.rs"]
mod fake_server;

#[cfg(test)]
mod tests {
    //! `auth login` and `auth logout` at the function level
    //! (client-browser-login D8): a fake server, an in-memory keyring, captured
    //! stdout. The binary's own tests (`tests/it/auth_login_methods.rs`) cover
    //! only what needs no keyring.

    use super::fake_server::Fake;
    use super::*;
    use speclink_remote::credentials::{CredentialKind, MemoryCredentialStore};
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    const DISPLAY: &str = "Dev <dev@example.com>";

    /// Today's official server: a device flow, `/auth/whoami`, `/auth/revoke`.
    fn device_flow<'a>(fake: &'a Fake, verdict: &str) -> &'a Fake {
        fake.route(
            "/auth/device",
            200,
            r#"{"deviceCode":"dc_1","userCode":"WDJB-MJHT","verificationUri":"http://approve.example/activate","expiresIn":900,"interval":1}"#,
        )
        .route(
            "/auth/device/token",
            200,
            &format!(r#"{{"status":"{verdict}","accessToken":"access-1","refreshToken":"refresh-1","expiresIn":3600}}"#),
        )
        .route("/auth/whoami", 200, &format!(r#"{{"user":{{"name":"{DISPLAY}","handle":"dev"}}}}"#))
        .route("/auth/revoke", 200, "{}")
    }

    fn conn(fake: &Fake, repo: Option<&str>) -> core::workspace::RemoteConnection {
        core::workspace::RemoteConnection { url: fake.project_url(), repo: repo.map(str::to_string) }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("speclink-cli-auth-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Run `f` against an env with an in-memory keyring and a captured stdout.
    /// Nobody signs in at a browser, and time passes instantly.
    fn with_env<T>(
        store: &dyn CredentialStore,
        dir: &Path,
        interactive: bool,
        token: &str,
        f: impl FnOnce(&AuthEnv) -> T,
    ) -> (T, String) {
        let mut out = Vec::new();
        let read_token = || token.to_string();
        let open_browser = |_: &str| false;
        let sleep_secs = |_: u64| {};
        let result = {
            let env = AuthEnv {
                store,
                config_dir: dir.to_path_buf(),
                env_token: None,
                interactive,
                read_token: &read_token,
                open_browser: &open_browser,
                sleep_secs: &sleep_secs,
                out: RefCell::new(&mut out),
            };
            f(&env)
        };
        (result, String::from_utf8(out).unwrap())
    }

    /// The device login against a server that declares nothing prints what it
    /// printed before discovery existed, byte for byte. The expected text is
    /// the pre-change CLI's output.
    #[test]
    fn an_undeclared_server_keeps_the_device_login_output_byte_for_byte() {
        let fake = Fake::new();
        device_flow(&fake, "approved");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("undeclared-ok"));

        let (result, out) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, Some("backend")), &fake.origin, LoginRequest::Auto, env)
        });

        result.expect("login");
        assert_eq!(
            out,
            "Open http://approve.example/activate and enter code: WDJB-MJHT\nWaiting for approval…\n✓ Logged in as Dev <dev@example.com>\nConnected to repo 'backend'\n"
        );
        assert!(store.get(&fake.origin, CredentialKind::Refresh).unwrap().is_some());
    }

    #[test]
    fn an_undeclared_server_keeps_the_device_denial_message() {
        let fake = Fake::new();
        device_flow(&fake, "denied");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("undeclared-denied"));

        let (result, _) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Auto, env)
        });

        assert_eq!(result.unwrap_err().to_string(), "authorization denied — nothing was stored");
    }

    fn declare_browser_and_device(fake: &Fake) {
        let issuer = format!("{}/idp", fake.origin);
        fake.route(
            "/api/speclink/v1/auth-methods",
            200,
            &format!(r#"{{"methods":["device","browser"],"browser":{{"issuer":"{issuer}","clientId":"speclink","scopes":["openid"]}}}}"#),
        )
        .route(
            "/.well-known/oauth-authorization-server/idp",
            200,
            &format!(r#"{{"issuer":"{issuer}","authorization_endpoint":"{issuer}/authorize","token_endpoint":"{issuer}/token"}}"#),
        );
        device_flow(fake, "approved");
    }

    /// No flag on a server with both: the browser login, with its URL on stdout
    /// and no user code. Nobody signs in here, so it ends in a timeout that
    /// reads differently from a denial.
    #[test]
    fn browser_and_device_declared_go_to_the_browser_and_print_its_url() {
        let fake = Fake::new();
        declare_browser_and_device(&fake);
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("browser-auto"));

        let (result, out) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Auto, env)
        });

        assert!(out.contains("Open this URL to sign in:"), "{out}");
        assert!(out.contains(&format!("{}/idp/authorize?", fake.origin)), "{out}");
        assert!(!out.contains("enter code"), "{out}");
        assert!(!fake.paths().iter().any(|p| p.starts_with("/auth/device")), "{:?}", fake.paths());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("timed out"), "{err}");
        assert!(store.get(&fake.origin, CredentialKind::Refresh).unwrap().is_none());
    }

    #[test]
    fn device_flag_on_a_browser_and_device_server_prints_the_user_code() {
        let fake = Fake::new();
        declare_browser_and_device(&fake);
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("device-flag"));

        let (result, out) = with_env(&store, &dir, false, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Device, env)
        });

        result.expect("login");
        assert!(out.contains("enter code: WDJB-MJHT"), "{out}");
        assert!(!out.contains("Open this URL to sign in"), "{out}");
    }

    /// Without a keyring a device login never starts: its refresh credential
    /// has nowhere safe to go, and the message says which flags work instead.
    #[test]
    fn without_a_keyring_the_device_login_is_refused_before_it_starts() {
        struct NoKeyring;
        impl CredentialStore for NoKeyring {
            fn get(&self, _: &str, _: CredentialKind) -> std::result::Result<Option<String>, String> {
                Err("no keyring service on this platform".into())
            }
            fn set(&self, _: &str, _: CredentialKind, _: &str) -> std::result::Result<(), String> {
                Err("no keyring service on this platform".into())
            }
            fn delete(&self, _: &str, _: CredentialKind) -> std::result::Result<(), String> {
                Ok(())
            }
        }
        let fake = Fake::new();
        device_flow(&fake, "approved");
        let dir = temp_dir("no-keyring");

        let (result, out) = with_env(&NoKeyring, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Auto, env)
        });

        let err = result.unwrap_err().to_string();
        assert!(err.contains("a device login's refresh credential is never written to a plain file"), "{err}");
        assert!(err.contains("--pat") && err.contains("SPECLINK_TOKEN"), "{err}");
        assert!(out.is_empty(), "{out}");
        assert!(!fake.paths().iter().any(|p| p.starts_with("/auth/device")), "{:?}", fake.paths());
    }

    #[test]
    fn a_token_only_server_points_at_the_access_token_flags() {
        let fake = Fake::new();
        fake.route("/api/speclink/v1/auth-methods", 200, r#"{"methods":["token"]}"#);
        device_flow(&fake, "approved");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("token-only"));

        let (result, _) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Auto, env)
        });

        let err = result.unwrap_err().to_string();
        assert!(err.contains("--pat") && err.contains("--token-stdin"), "{err}");
        assert_eq!(fake.paths(), vec!["/api/speclink/v1/auth-methods".to_string()], "no device flow");
    }

    #[test]
    fn a_failing_discovery_stops_the_flagless_login() {
        let fake = Fake::new();
        fake.route("/api/speclink/v1/auth-methods", 500, "boom");
        device_flow(&fake, "approved");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("discovery-5xx"));

        let (result, _) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Auto, env)
        });

        assert!(result.unwrap_err().to_string().contains("server unavailable"));
        assert_eq!(fake.paths(), vec!["/api/speclink/v1/auth-methods".to_string()]);
    }

    /// spec remote-connection「Server 回 503 並說明原因」: the login-methods
    /// query gets a 503 whose envelope says why, and `auth login --browser`
    /// shows that reason, not the hint to check the url.
    #[test]
    fn a_server_that_says_why_it_is_unavailable_has_its_reason_shown_by_the_browser_login() {
        let fake = Fake::new();
        fake.route(
            "/api/speclink/v1/auth-methods",
            503,
            r#"{"status":503,"reason":"unavailable","message":"系統維護中，預計 10 分鐘後恢復"}"#,
        );
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("discovery-503-reason"));

        let (result, out) = with_env(&store, &dir, true, "", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Browser, env)
        });

        // The binary prints an error as `Error: <this text>` on stderr.
        let err = result.unwrap_err().to_string();
        assert_eq!(err, "server unavailable — 系統維護中，預計 10 分鐘後恢復");
        assert!(!err.contains("check the connection url"), "{err}");
        assert!(out.is_empty(), "{out}");
    }

    /// `--token-stdin` prints what it always printed, and the PAT now lives in
    /// the keyring: `auth status --json` reports it as `keychain_pat`.
    #[test]
    fn token_stdin_stores_a_keyring_pat_reported_as_keychain_pat() {
        let fake = Fake::new();
        device_flow(&fake, "approved");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("token-stdin"));

        let (result, out) = with_env(&store, &dir, false, "pat-abc\n", |env| {
            auth_login(&conn(&fake, None), &fake.origin, LoginRequest::Pat { prompt: false }, env)
        });

        result.expect("login");
        assert_eq!(out, "✓ Logged in as Dev <dev@example.com> (@dev)\n");
        assert_eq!(store.get(&fake.origin, CredentialKind::Pat).unwrap(), Some("pat-abc".to_string()));
        assert!(!speclink_remote::auth::credentials_path_in(&dir).exists(), "憑證檔不變");
        assert!(!fake.paths().iter().any(|p| p.ends_with("/auth-methods")), "a PAT login does not discover");

        let resolved = remote_auth::resolve_credential_at(&dir, &fake.origin, &store, None)
            .unwrap()
            .expect("a credential");
        let whoami: protocol_query::WhoamiResponse = serde_json::from_str(
            r#"{"user":{"name":"Dev","handle":"dev"},"project":"demo","repos":[]}"#,
        )
        .unwrap();
        let payload = serde_json::to_value(status_json(&whoami, resolved.source)).unwrap();
        assert_eq!(payload["credentialSource"], serde_json::json!("keychain_pat"));
        assert!(payload["credentialSource"].is_string());
        assert_eq!(payload["user"]["handle"], "dev");
    }

    // --- no server at the root (spec remote-auth「PAT 登入找不到伺服器時指出伺服器根」, design D9) ---

    /// `auth login --pat` for `conn`, with `token` as what the command read
    /// from stdin.
    fn pat_login(
        conn: &core::workspace::RemoteConnection,
        root: &str,
        store: &dyn CredentialStore,
        dir: &Path,
        token: &str,
    ) -> (Result<()>, String) {
        with_env(store, dir, false, token, |env| auth_login(conn, root, LoginRequest::Pat { prompt: false }, env))
    }

    fn pat_login_against(fake: &Fake, tag: &str) -> (Result<()>, String, MemoryCredentialStore, PathBuf) {
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir(tag));
        let (result, out) = pat_login(&conn(fake, None), &fake.origin, &store, &dir, "pat-abc\n");
        (result, out, store, dir)
    }

    fn assert_no_pat_stored(store: &MemoryCredentialStore, dir: &Path, root: &str) {
        assert_eq!(store.get(root, CredentialKind::Pat).unwrap(), None);
        assert!(!speclink_remote::auth::credentials_path_in(dir).exists(), "憑證檔不變");
    }

    /// Scenario「Server 掛在前綴底下而連接 url 少了前綴」: the domain root
    /// answers 404 at both identity routes.
    #[test]
    fn a_pat_login_where_no_server_answers_names_the_server_root() {
        let fake = Fake::new();

        let (result, out, store, dir) = pat_login_against(&fake, "no-server");

        let err = result.unwrap_err().to_string();
        assert_eq!(
            err,
            format!("no Speclink server found at {} — check the server address in .speclink.yaml", fake.origin)
        );
        assert!(!err.contains("speclink list"), "{err}");
        assert!(out.is_empty(), "{out}");
        assert_no_pat_stored(&store, &dir, &fake.origin);
    }

    /// Scenario「兩個位置都回應 405」.
    #[test]
    fn a_pat_login_where_both_identity_routes_answer_405_names_the_server_root() {
        let fake = Fake::new();
        fake.route("/api/speclink/v1/whoami", 405, "");
        fake.route("/auth/whoami", 405, "");

        let (result, _, store, dir) = pat_login_against(&fake, "no-server-405");

        let err = result.unwrap_err().to_string();
        assert!(err.contains("no Speclink server found at"), "{err}");
        assert!(err.contains(&fake.origin), "{err}");
        assert_no_pat_stored(&store, &dir, &fake.origin);
    }

    /// Scenario「被拒絕的 PAT 的訊息不變」.
    #[test]
    fn a_refused_pat_keeps_the_authentication_failed_message() {
        let fake = Fake::new();
        fake.route("/auth/whoami", 401, r#"{"status":401,"reason":"permission_denied","message":"bad token"}"#);

        let (result, _, store, dir) = pat_login_against(&fake, "refused-pat");

        let err = result.unwrap_err().to_string();
        assert_eq!(err, "authentication failed — run `speclink auth login`");
        assert!(!err.contains("no Speclink server found"), "{err}");
        assert_no_pat_stored(&store, &dir, &fake.origin);
    }

    // --- reading the token (spec remote-auth「--pat 的輸入以第一個非空白行為準」, design D8) ---

    /// A terminal whose user pasted `line` and pressed Enter, and never closed
    /// the input: a read past that line panics instead of waiting forever.
    struct PastedThenOpen {
        line: &'static [u8],
        given: bool,
    }

    impl std::io::Read for PastedThenOpen {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let line = std::io::BufRead::fill_buf(self)?;
            let n = line.len().min(buf.len());
            buf[..n].copy_from_slice(&line[..n]);
            std::io::BufRead::consume(self, n);
            Ok(n)
        }
    }

    impl std::io::BufRead for PastedThenOpen {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            assert!(!self.given, "read past the pasted line — still waiting for the end of stdin");
            Ok(self.line)
        }
        fn consume(&mut self, amt: usize) {
            self.line = &self.line[amt..];
            self.given = self.line.is_empty();
        }
    }

    #[test]
    fn read_token_from_stops_at_the_first_newline() {
        let mut terminal = PastedThenOpen { line: b"spk_pat_abc\n", given: false };
        assert_eq!(read_token_from(&mut terminal, true), "spk_pat_abc\n");
    }

    #[test]
    fn read_token_from_keeps_only_the_first_of_two_lines() {
        let mut input: &[u8] = b"spk_pat_first\r\nspk_pat_second\n";
        assert_eq!(read_token_from(&mut input, true), "spk_pat_first\r\n");
    }

    #[test]
    fn read_token_from_takes_what_came_before_the_end_of_input() {
        let mut input: &[u8] = b"spk_pat_no_newline";
        assert_eq!(read_token_from(&mut input, true), "spk_pat_no_newline");
    }

    /// Scenario「開頭的空白行被略過」: a clipboard that starts with an empty
    /// line. The token is the first line with content, and nothing after it
    /// is read.
    #[test]
    fn read_token_from_skips_blank_lines_before_the_token() {
        let mut terminal = PastedThenOpen { line: b"\n  \nspk_pat_abc\n", given: false };
        assert_eq!(read_token_from(&mut terminal, true), "spk_pat_abc\n");
    }

    #[test]
    fn read_token_from_skips_a_blank_line_that_ends_in_crlf() {
        let mut input: &[u8] = b"\r\nspk_pat_abc\r\n";
        assert_eq!(read_token_from(&mut input, true), "spk_pat_abc\r\n");
    }

    /// Scenario「stdin 結束前沒有非空白行時不留憑證」: there is no token.
    #[test]
    fn read_token_from_gives_nothing_when_the_input_ends_without_a_token() {
        let mut input: &[u8] = b"\n\n";
        assert_eq!(read_token_from(&mut input, true), "");
    }

    /// `--token-stdin` keeps reading to the end of stdin.
    #[test]
    fn read_token_from_reads_everything_outside_first_line_mode() {
        let mut input: &[u8] = b"spk_pat_first\nspk_pat_second\n";
        assert_eq!(read_token_from(&mut input, false), "spk_pat_first\nspk_pat_second\n");
    }

    // --- `auth status` (spec remote-auth「auth status 的憑證來源說明與多個 repo 的專案」) ---

    /// A project with the two repos `erp` and `crm`, and a keyring that holds a
    /// login (a refresh credential and a live access token), as after a
    /// browser or a device login.
    fn two_repos_and_a_keychain_login(fake: &Fake) -> MemoryCredentialStore {
        fake.route(
            "/api/speclink/v1/projects/demo/whoami",
            200,
            r#"{"user":{"name":"Dev","handle":"dev"},"repos":[{"name":"erp","gitUrl":""},{"name":"crm","gitUrl":""}]}"#,
        );
        let store = MemoryCredentialStore::new();
        store.set(&fake.origin, CredentialKind::Refresh, "spk_rt_live").unwrap();
        speclink_remote::refresh::store_cached_bearer(&fake.origin, &store, "access-1", 3600).unwrap();
        store
    }

    fn status(fake: &Fake, store: &MemoryCredentialStore, tag: &str, repo: Option<&str>, json: bool) -> (Result<()>, String) {
        let dir = temp_dir(tag);
        with_env(store, &dir, false, "", |env| auth_status(&dir, &conn(fake, repo), &fake.origin, json, env))
    }

    #[test]
    fn status_after_a_keychain_login_names_no_login_method_and_checks_the_repo() {
        let fake = Fake::new();
        let store = two_repos_and_a_keychain_login(&fake);

        let (result, out) = status(&fake, &store, "status-named", Some("crm"), false);

        result.expect("exit code 0");
        assert_eq!(
            out,
            "✓ Logged in as Dev (@dev)\n  Credential from: system keychain (login session, shared with the desktop app)\nRepo 'crm' is registered in this project\n"
        );
        assert!(!out.contains("device login"), "{out}");
    }

    #[test]
    fn status_with_a_repo_that_is_not_registered_says_so_and_still_exits_zero() {
        let fake = Fake::new();
        let store = two_repos_and_a_keychain_login(&fake);

        let (result, out) = status(&fake, &store, "status-unknown", Some("nope"), false);

        result.expect("exit code 0");
        let last = out.lines().last().unwrap();
        assert_eq!(last, "! repo 'nope' is not registered in this project (available: erp, crm)");
    }

    #[test]
    fn status_without_a_repo_in_a_project_of_several_adds_one_hint_line() {
        let fake = Fake::new();
        let store = two_repos_and_a_keychain_login(&fake);

        let (result, out) = status(&fake, &store, "status-unnamed", None, false);

        result.expect("exit code 0");
        assert_eq!(
            out,
            format!(
                "✓ Logged in as Dev (@dev)\n  Credential from: system keychain (login session, shared with the desktop app)\n! this project registers multiple repos — run `speclink link {} --repo <key>` with one of: erp, crm\n",
                fake.project_url()
            )
        );
    }

    #[test]
    fn status_json_has_the_three_fields_and_no_repo_hint() {
        let fake = Fake::new();
        let store = two_repos_and_a_keychain_login(&fake);

        let (result, out) = status(&fake, &store, "status-json", None, true);

        result.expect("exit code 0");
        // The whole of stdout is this one object: three string fields, no other
        // field, and no line about the repos.
        let payload = serde_json::json!({
            "user": { "name": "Dev", "handle": "dev" },
            "credentialSource": "keychain_refresh",
        });
        assert_eq!(out, format!("{}\n", serde_json::to_string_pretty(&payload).unwrap()));
    }

    #[test]
    fn status_of_a_user_who_is_not_a_member_fails_and_prints_no_identity() {
        let fake = Fake::new();
        let store = two_repos_and_a_keychain_login(&fake);
        fake.route(
            "/api/speclink/v1/projects/demo/whoami",
            403,
            r#"{"status":403,"reason":"permission_denied","message":"actor is not a member of project 'demo'"}"#,
        );

        let (result, out) = status(&fake, &store, "status-outsider", Some("crm"), false);

        assert_eq!(
            result.unwrap_err().to_string(),
            "access denied — actor is not a member of project 'demo'; ask a project admin"
        );
        assert!(out.is_empty(), "{out}");
    }

    /// The browser launch gets the URL as one argument and no shell parses it:
    /// an authorization URL always carries `&`, which `cmd.exe` would treat as
    /// a command separator.
    #[test]
    fn the_browser_launch_passes_the_url_untouched_and_without_a_shell() {
        let url = "https://id.example.com/authorize?a=1&b=2%20&c=%PATH%";
        let cmd = browser_command(url);
        assert_ne!(cmd.get_program(), "cmd", "no shell may parse the URL");
        assert_eq!(cmd.get_args().last().and_then(|a| a.to_str()), Some(url));
    }

    #[test]
    fn logout_clears_all_four_local_credentials() {
        let fake = Fake::new();
        device_flow(&fake, "approved");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("logout"));
        store.set(&fake.origin, CredentialKind::Refresh, "spk_rt_live").unwrap();
        store.set(&fake.origin, CredentialKind::Bearer, "{}").unwrap();
        store.set(&fake.origin, CredentialKind::Pat, "keyring-pat").unwrap();
        remote_auth::save_token_at(&dir, &fake.origin, "file-pat").unwrap();

        let (result, out) = with_env(&store, &dir, false, "", |env| auth_logout(&fake.origin, env));

        result.expect("logout");
        assert_eq!(out, format!("✓ Logged out of {}\n", fake.origin));
        for kind in [CredentialKind::Refresh, CredentialKind::Bearer, CredentialKind::Pat] {
            assert_eq!(store.get(&fake.origin, kind).unwrap(), None, "{kind:?}");
        }
        assert_eq!(remote_auth::load_token_at(&dir, &fake.origin), None);
        assert!(fake.paths().contains(&"/auth/revoke".to_string()));
    }

    // --- a Server under a path prefix (spec remote-auth「登入與憑證以伺服器根為準」) ---

    const IDENTITY: &str = r#"{"user":{"name":"Dev <dev@example.com>","handle":"dev"},"repos":[]}"#;

    /// A connection to project `acme` of the Server under `prefix`, and the
    /// key `cmd_auth` gives the auth verbs for it. The Server answers the
    /// identity lookup and the project's whoami under that prefix only, the
    /// way one behind a proxy that strips the prefix looks from outside.
    fn under(fake: &Fake, prefix: &str) -> (core::workspace::RemoteConnection, String) {
        fake.route(&format!("{prefix}/api/speclink/v1/whoami"), 200, IDENTITY)
            .route(&format!("{prefix}/api/speclink/v1/projects/acme/whoami"), 200, IDENTITY);
        let url = format!("{}{prefix}/api/speclink/v1/projects/acme", fake.origin);
        let root = remote_auth::server_root_of(&url);
        (core::workspace::RemoteConnection { url, repo: None }, root)
    }

    fn pat_login_at(conn: &core::workspace::RemoteConnection, root: &str, store: &dyn CredentialStore, dir: &Path) -> String {
        let (result, out) = pat_login(conn, root, store, dir, "pat-abc\n");
        result.expect("login");
        out
    }

    /// A remote verb with no login for `root`: the refusal it gets when it
    /// resolves its credential through `with_credential`, and how many times
    /// its request ran.
    fn refused_verb(root: &str, store: &dyn CredentialStore, dir: &Path) -> (remote_auth::CredentialError, u32) {
        let attempts = std::cell::Cell::new(0);
        let verb = remote_auth::with_credential(dir, root, store, None, |_| {
            attempts.set(attempts.get() + 1);
            Ok::<(), speclink_remote::RemoteError>(())
        });
        (verb.unwrap_err(), attempts.get())
    }

    fn status_at(conn: &core::workspace::RemoteConnection, root: &str, store: &dyn CredentialStore, dir: &Path) -> (Result<()>, String) {
        with_env(store, dir, false, "", |env| auth_status(dir, conn, root, false, env))
    }

    /// Scenario「路徑前綴底下以 PAT 登入」.
    #[test]
    fn a_pat_login_under_a_path_prefix_asks_the_identity_and_stores_under_the_prefix() {
        let fake = Fake::new();
        let (conn, root) = under(&fake, "/team");
        assert_eq!(root, format!("{}/team", fake.origin));
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("prefix-pat"));

        let out = pat_login_at(&conn, &root, &store, &dir);

        assert_eq!(out, "✓ Logged in as Dev <dev@example.com> (@dev)\n");
        assert_eq!(fake.paths(), vec!["/team/api/speclink/v1/whoami".to_string()], "nothing goes to the domain root");
        assert_eq!(store.get(&root, CredentialKind::Pat).unwrap(), Some("pat-abc".to_string()));
        assert_eq!(store.get(&fake.origin, CredentialKind::Pat).unwrap(), None, "no entry under the host alone");
    }

    /// The token `--pat` reads from `piped`, used to log in under `/team`:
    /// the login succeeds and stores `pat-abc`, with nothing else in it.
    fn assert_pat_read_from_logs_in_as_pat_abc(mut piped: &[u8], tag: &str) {
        let fake = Fake::new();
        let (conn, root) = under(&fake, "/team");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir(tag));
        let token = read_token_from(&mut piped, true);

        let (result, out) = pat_login(&conn, &root, &store, &dir, &token);

        result.expect("login");
        assert_eq!(out, "✓ Logged in as Dev <dev@example.com> (@dev)\n");
        assert_eq!(store.get(&root, CredentialKind::Pat).unwrap(), Some("pat-abc".to_string()));
    }

    /// Scenario「PAT 那一行之後的內容不算進 PAT」(spec remote-auth「--pat 的輸入以
    /// 第一個非空白行為準」), end to end: the login keeps the first line
    /// without its `\r`.
    #[test]
    fn a_pat_login_from_two_piped_lines_uses_the_first_line_only() {
        assert_pat_read_from_logs_in_as_pat_abc(b"pat-abc\r\nsecond\n", "pat-first-line");
    }

    /// Scenario「開頭的空白行被略過」of the same requirement, end to end: the
    /// blank lines are not the token, the line after them is.
    #[test]
    fn a_pat_login_after_blank_lines_uses_the_first_line_with_content() {
        assert_pat_read_from_logs_in_as_pat_abc(b"\n  \npat-abc\n", "pat-blank-lines");
    }

    /// Scenario「同主機的兩個前綴各自登入」.
    #[test]
    fn two_prefixes_on_one_host_log_in_and_out_on_their_own() {
        let fake = Fake::new();
        let (team, team_root) = under(&fake, "/team");
        let (other, other_root) = under(&fake, "/other");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("prefix-two"));

        pat_login_at(&team, &team_root, &store, &dir);

        let (result, out) = status_at(&other, &other_root, &store, &dir);
        assert_eq!(
            result.unwrap_err().to_string(),
            format!("Not logged in to {}/other — run `speclink auth login`", fake.origin)
        );
        assert!(out.is_empty(), "{out}");

        pat_login_at(&other, &other_root, &store, &dir);
        let (result, out) = with_env(&store, &dir, false, "", |env| auth_logout(&other_root, env));
        result.expect("logout");
        assert_eq!(out, format!("✓ Logged out of {}/other\n", fake.origin));

        let (result, out) = status_at(&team, &team_root, &store, &dir);
        result.expect("the other prefix's logout leaves this login alone");
        assert!(out.starts_with("✓ Logged in as Dev <dev@example.com> (@dev)\n"), "{out}");
    }

    /// Scenario「不改讀沒有前綴的憑證」: the host alone is another Server. Its
    /// credentials, in the keyring and in the credentials file, are not sent
    /// to the Server under `/team`. `speclink list` resolves its credential
    /// through `with_credential`, and stops with its message.
    #[test]
    fn a_credential_of_the_host_alone_is_not_used_under_a_path_prefix() {
        let fake = Fake::new();
        let (conn, root) = under(&fake, "/team");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("prefix-no-fallback"));
        store.set(&fake.origin, CredentialKind::Pat, "host-pat").unwrap();
        remote_auth::save_token_at(&dir, &fake.origin, "host-file-pat").unwrap();

        let (result, out) = status_at(&conn, &root, &store, &dir);

        assert_eq!(
            result.unwrap_err().to_string(),
            format!("Not logged in to {}/team — run `speclink auth login`", fake.origin)
        );
        assert!(out.is_empty(), "{out}");

        let (refusal, attempts) = refused_verb(&root, &store, &dir);
        assert_eq!(
            refusal.message(&root),
            format!("not logged in to {}/team — run `speclink auth login`", fake.origin)
        );
        assert_eq!(attempts, 0);
        assert!(fake.paths().is_empty(), "no request carries a credential: {:?}", fake.paths());
    }

    /// Scenario「連接 url 以 .. 離開伺服器根時不使用憑證」: the HTTP client
    /// resolves `..` before it sends, so this URL reaches the Server under
    /// `/other`. The login of `/team` is not its login.
    #[test]
    fn a_url_that_climbs_out_of_its_root_does_not_get_the_roots_credential() {
        let fake = Fake::new();
        let (_, team_root) = under(&fake, "/team");
        let (store, dir) = (MemoryCredentialStore::new(), temp_dir("prefix-climb"));
        store.set(&team_root, CredentialKind::Pat, "team-pat").unwrap();
        let url = format!(
            "{}/team/api/speclink/v1/projects/../../../../../other/api/speclink/v1/projects/x",
            fake.origin
        );
        let key = remote_auth::server_root_of(&url);
        assert_ne!(key, team_root);

        let (refusal, attempts) = refused_verb(&key, &store, &dir);

        assert!(refusal.message(&key).starts_with("not logged in to "));
        assert_eq!(attempts, 0);
        assert!(fake.paths().is_empty(), "{:?}", fake.paths());
    }

    /// A keyring that writes down every entry name it is asked about.
    struct Recording {
        inner: MemoryCredentialStore,
        names: std::sync::Mutex<Vec<String>>,
    }

    impl CredentialStore for Recording {
        fn get(&self, origin: &str, kind: CredentialKind) -> std::result::Result<Option<String>, String> {
            self.names.lock().unwrap().push(origin.to_string());
            self.inner.get(origin, kind)
        }
        fn set(&self, origin: &str, kind: CredentialKind, secret: &str) -> std::result::Result<(), String> {
            self.names.lock().unwrap().push(origin.to_string());
            self.inner.set(origin, kind, secret)
        }
        fn delete(&self, origin: &str, kind: CredentialKind) -> std::result::Result<(), String> {
            self.names.lock().unwrap().push(origin.to_string());
            self.inner.delete(origin, kind)
        }
    }

    /// Scenario「掛在網域根的既有憑證照常可用」: the login stored before this
    /// change sits under `scheme://host:port`. That is still the key, to the
    /// letter, and no entry of another name is read or written.
    #[test]
    fn a_login_stored_for_a_server_at_the_domain_root_is_still_the_one_used() {
        let fake = Fake::new();
        let inner = two_repos_and_a_keychain_login(&fake);
        let store = Recording { inner, names: Default::default() };
        let dir = temp_dir("root-unchanged");
        let conn = conn(&fake, Some("erp"));
        let root = remote_auth::server_root_of(&conn.url);
        assert_eq!(root, fake.origin);

        let (result, out) = with_env(&store, &dir, false, "", |env| auth_status(&dir, &conn, &root, true, env));

        result.expect("status");
        assert!(out.contains(r#""credentialSource": "keychain_refresh""#), "{out}");
        let names = store.names.lock().unwrap();
        assert!(!names.is_empty() && names.iter().all(|name| name == &fake.origin), "{names:?}");
        assert!(!fake.paths().iter().any(|p| p.starts_with("/auth/")), "no login and no rotation: {:?}", fake.paths());
    }
}
