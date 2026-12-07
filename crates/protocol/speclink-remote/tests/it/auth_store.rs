//! PAT storage in the credentials file.
//!
//! Pinned behavior: credentials live in a YAML map keyed by URL origin in
//! the user-level config directory (never inside a repo), and the file is
//! owner-only on Unix (0600). Which layer wins when several hold a credential
//! is the resolution ladder's contract, pinned in `credential_ladder.rs`.

use speclink_remote::auth;
use std::path::PathBuf;

/// Throwaway directory standing in for the user-level config dir.
struct TempDir {
    dir: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!(
            "speclink-remote-auth-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir { dir }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const ORIGIN: &str = "https://team.example.com";

#[test]
fn the_server_root_of_strips_the_project_path() {
    assert_eq!(
        auth::server_root_of("https://team.example.com/api/speclink/v1/projects/foo"),
        "https://team.example.com"
    );
    assert_eq!(
        auth::server_root_of("http://localhost:8080/api/speclink/v1/projects/foo"),
        "http://localhost:8080"
    );
}

// --- a Server under a path prefix (spec remote-auth「登入與憑證以伺服器根為準」) ---

const TEAM_URL: &str = "https://host.example.com/team/api/speclink/v1/projects/acme";
const OTHER_URL: &str = "https://host.example.com/other/api/speclink/v1/projects/acme";

#[test]
fn a_token_is_saved_and_read_under_the_prefixed_server_root() {
    let tmp = TempDir::new("prefix");
    let team = auth::server_root_of(TEAM_URL);
    assert_eq!(team, "https://host.example.com/team");

    auth::save_token_at(&tmp.dir, &team, "pat-team").unwrap();

    assert_eq!(auth::load_token_at(&tmp.dir, &team).as_deref(), Some("pat-team"));
    let text = std::fs::read_to_string(auth::credentials_path_in(&tmp.dir)).unwrap();
    assert!(text.contains("https://host.example.com/team: pat-team"), "{text}");
}

#[test]
fn two_prefixes_on_one_host_never_read_or_remove_each_other() {
    let tmp = TempDir::new("two-prefixes");
    let (team, other) = (auth::server_root_of(TEAM_URL), auth::server_root_of(OTHER_URL));
    auth::save_token_at(&tmp.dir, &team, "pat-team").unwrap();

    assert_eq!(auth::load_token_at(&tmp.dir, &other), None);
    assert!(!auth::remove_token_at(&tmp.dir, &other).unwrap(), "nothing of the other prefix to remove");

    auth::save_token_at(&tmp.dir, &other, "pat-other").unwrap();
    assert!(auth::remove_token_at(&tmp.dir, &other).unwrap());
    assert_eq!(auth::load_token_at(&tmp.dir, &team).as_deref(), Some("pat-team"));
}

/// No fall back in either direction: the entry of the host alone is another
/// Server's, and so is the entry of a prefix when the Server is at the root.
#[test]
fn the_host_entry_and_a_prefix_entry_are_two_servers() {
    let tmp = TempDir::new("no-fallback");
    let team = auth::server_root_of(TEAM_URL);
    let host = auth::server_root_of("https://host.example.com/api/speclink/v1/projects/acme");
    assert_eq!(host, "https://host.example.com");

    auth::save_token_at(&tmp.dir, &host, "pat-host").unwrap();
    assert_eq!(auth::load_token_at(&tmp.dir, &team), None);
    assert!(!auth::remove_token_at(&tmp.dir, &team).unwrap());
    assert_eq!(auth::load_token_at(&tmp.dir, &host).as_deref(), Some("pat-host"));

    let tmp = TempDir::new("no-fallback-up");
    auth::save_token_at(&tmp.dir, &team, "pat-team").unwrap();
    assert_eq!(auth::load_token_at(&tmp.dir, &host), None);
    assert!(!auth::remove_token_at(&tmp.dir, &host).unwrap());
    assert_eq!(auth::load_token_at(&tmp.dir, &team).as_deref(), Some("pat-team"));
}

/// A key written before keys were normalized keeps the case the user typed.
/// It stays readable and removable; the case of the path still tells two
/// Servers apart.
#[test]
fn a_key_that_differs_only_in_host_case_is_still_read_and_removed() {
    let tmp = TempDir::new("legacy-case");
    auth::save_token_at(&tmp.dir, "https://Host.Example.com/team", "legacy-pat").unwrap();
    let team = auth::server_root_of(TEAM_URL);

    assert_eq!(auth::load_token_at(&tmp.dir, &team).as_deref(), Some("legacy-pat"));
    assert_eq!(auth::load_token_at(&tmp.dir, "https://host.example.com/Team"), None);
    assert!(auth::remove_token_at(&tmp.dir, &team).unwrap());
    assert_eq!(auth::load_token_at(&tmp.dir, &team), None);
}

#[test]
fn save_token_writes_the_credentials_file_under_the_config_dir() {
    let tmp = TempDir::new("save");
    let path = auth::save_token_at(&tmp.dir, ORIGIN, "pat-abc").expect("save token");
    assert_eq!(path, auth::credentials_path_in(&tmp.dir));
    assert!(
        path.starts_with(&tmp.dir),
        "credentials must live in the user-level dir, got {}",
        path.display()
    );
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(ORIGIN), "file keys tokens by origin: {text}");
    assert!(text.contains("pat-abc"), "file holds the token: {text}");
}

#[cfg(unix)]
#[test]
fn credentials_file_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new("perm");
    let path = auth::save_token_at(&tmp.dir, ORIGIN, "pat-abc").expect("save token");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "expected 0600, got {:o}", mode & 0o777);
}

#[test]
fn load_returns_the_saved_token_per_origin() {
    let tmp = TempDir::new("load");
    auth::save_token_at(&tmp.dir, ORIGIN, "pat-abc").unwrap();
    auth::save_token_at(&tmp.dir, "https://other.example.com", "pat-xyz").unwrap();
    assert_eq!(auth::load_token_at(&tmp.dir, ORIGIN).as_deref(), Some("pat-abc"));
    assert_eq!(
        auth::load_token_at(&tmp.dir, "https://other.example.com").as_deref(),
        Some("pat-xyz")
    );
}

#[test]
fn missing_credentials_mean_not_logged_in() {
    let tmp = TempDir::new("missing");
    assert_eq!(auth::load_token_at(&tmp.dir, ORIGIN), None);
}

#[test]
fn saving_a_second_origin_keeps_the_first() {
    let tmp = TempDir::new("two-origins");
    auth::save_token_at(&tmp.dir, ORIGIN, "pat-abc").unwrap();
    auth::save_token_at(&tmp.dir, "https://other.example.com", "pat-xyz").unwrap();
    // Re-saving the first origin overwrites its token only.
    auth::save_token_at(&tmp.dir, ORIGIN, "pat-rotated").unwrap();
    assert_eq!(auth::load_token_at(&tmp.dir, ORIGIN).as_deref(), Some("pat-rotated"));
    assert_eq!(
        auth::load_token_at(&tmp.dir, "https://other.example.com").as_deref(),
        Some("pat-xyz")
    );
}
