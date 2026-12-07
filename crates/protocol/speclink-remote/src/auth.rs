//! Credential storage and the resolution ladder.
//!
//! PATs live in a YAML map (`<server root> → <token>`) in the user-level config
//! directory — never inside the repo. The device flow's refresh credential and
//! the cached access token live in the OS keyring, shared with the desktop app
//! so one login on a machine covers both.
//!
//! Resolution walks four layers in order: `SPECLINK_TOKEN` → keyring refresh
//! → keyring PAT → credentials file. A layer that cannot answer falls through
//! silently; that is what keeps a headless CI box (no keyring at all) working
//! exactly as it did before the keyring layers existed.

use crate::credentials::{CredentialKind, CredentialStore};
use speclink_host::http::API_ROOT;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The credentials file inside an explicit base directory (test seam).
pub fn credentials_path_in(dir: &Path) -> PathBuf {
    dir.join("credentials.yaml")
}

/// The credentials file in the user-level config directory.
pub fn credentials_path() -> PathBuf {
    credentials_path_in(&speclink_config_dir())
}

/// The user-level config directory (same base as the global CLI config).
pub fn speclink_config_dir() -> PathBuf {
    speclink_host::context::global_config_dir()
}

/// The server root of a connection URL — the address every request to that
/// Server starts with, and the key its credentials are filed under, so one
/// login covers every project on the same Server.
///
/// The key is [`server_root`]'s, the same one the desktop app files its
/// keyring entries under. A URL it rejects keeps its trimmed text as the key:
/// a request to such a URL fails on its own, with a clearer message. The key
/// is never cut down to the host: that one belongs to another Server.
pub fn server_root_of(url: &str) -> String {
    server_root(url).unwrap_or_else(|_| url.trim().trim_end_matches('/').to_string())
}

/// The server root of an address: the scheme, the host and the path that comes
/// before the API (`/api/speclink/v1`, ended by a `/` or by the end of the
/// address). A path without the API belongs to the root whole. Scheme and host
/// are lowercased; the path and the port keep their text; trailing slashes go.
/// Only http and https are accepted. A query, a fragment, and a path the HTTP
/// client would rewrite (`..` and the like) are refused.
///
/// A Server behind a proxy that strips a path prefix is reached at
/// `https://host/prefix`, and one at the domain root has its origin as its
/// root. Every keyring and credentials-file key goes through this, so
/// `https://Team.Example.com/api/speclink/v1/projects/x` and
/// `https://team.example.com` are one login, and `https://team.example.com/a`
/// is another.
pub fn server_root(address: &str) -> Result<String, String> {
    split_server_root(address).map(|(root, _)| root)
}

/// [`server_root`], and what the address says after the root: its text from
/// the API path on (`/api/speclink/v1/projects/…`), or nothing when the
/// address has no API path. The desktop app reads the project of a connection
/// URL from it, so the project is cut at the same place as the root.
pub fn split_server_root(address: &str) -> Result<(String, &str), String> {
    let (scheme, authority, rest) = split_url(address.trim())
        .ok_or_else(|| "伺服器位址需以 http:// 或 https:// 開頭".to_string())?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("不支援的協定「{scheme}」：僅接受 http 或 https"));
    }
    if authority.is_empty() {
        return Err("伺服器位址缺少主機名".to_string());
    }
    if rest.contains(['?', '#']) {
        return Err("伺服器位址不能帶查詢或片段（? 或 #）".to_string());
    }
    if is_rewritten_before_it_is_sent(rest) {
        return Err("伺服器位址的路徑不能含 . 或 .. 區段、反斜線或控制字元".to_string());
    }
    let api = rest
        .match_indices(API_ROOT)
        .find(|(at, _)| matches!(rest.as_bytes().get(at + API_ROOT.len()), None | Some(b'/')))
        .map_or(rest.len(), |(at, _)| at);
    let (prefix, after) = rest.split_at(api);
    Ok((format!("{scheme}://{}{}", authority.to_ascii_lowercase(), prefix.trim_end_matches('/')), after))
}

/// Whether the HTTP client changes `path` before it sends it: it resolves a
/// `.` or `..` segment (written out, or with `%2e` for a dot), reads a
/// backslash as a `/`, and drops tabs and line breaks. Such a path can leave
/// the root it starts under, so the request would carry the root's credential
/// to another Server on the same host.
fn is_rewritten_before_it_is_sent(path: &str) -> bool {
    path.contains(|c: char| c == '\\' || c.is_control())
        || path
            .split('/')
            .any(|segment| matches!(segment.to_ascii_lowercase().replace("%2e", ".").as_str(), "." | ".."))
}

/// Whether `text`, joined as it is after `…/projects/`, reaches the Server as
/// that one path segment. The desktop app decodes the project of a connection
/// URL and joins it into its request URLs, so the decoded text must not be
/// something the HTTP client rewrites, hold a `/`, cut the path short (`?`,
/// `#`), or still hold a `%` — a `%` left after one decoding is decoded again
/// on the way, and `%2e%2e` becomes `..`.
pub fn is_single_path_segment(text: &str) -> bool {
    !text.is_empty() && !is_rewritten_before_it_is_sent(text) && !text.contains(['/', '?', '#', '%'])
}

/// Split `scheme://authority[rest]` at its two seams: the authority ends at the
/// first `/`, `?` or `#`, and may be empty. `None` without a `://`.
pub(crate) fn split_url(url: &str) -> Option<(&str, &str, &str)> {
    let (scheme, after) = url.split_once("://")?;
    let (authority, rest) = after.split_at(after.find(['/', '?', '#']).unwrap_or(after.len()));
    Some((scheme, authority, rest))
}

/// Whether a credentials-file key names `origin`. Keys written before keys
/// were normalized keep the case the user typed, so a key also matches by its
/// normalized form — an entry saved for `https://Team.Example.com` stays
/// readable, and removable, as `https://team.example.com`. A key with another
/// path is another Server's.
fn names_origin(key: &str, origin: &str) -> bool {
    key == origin || server_root(key).is_ok_and(|normalized| normalized == origin)
}

fn read_map(path: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_yaml::from_str(&text).ok())
        .unwrap_or_default()
}

/// Store `token` for `origin` in the credentials file under `dir`,
/// creating the file with owner-only permissions (Unix 0600; Windows relies
/// on the user-profile directory ACL). Other origins in the file survive.
pub fn save_token_at(dir: &Path, origin: &str, token: &str) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = credentials_path_in(dir);
    let mut map = read_map(&path);
    map.insert(origin.to_string(), token.to_string());
    let yaml = serde_yaml::to_string(&map)?;

    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::fs::PermissionsExt;
        // Create with 0600 so the token is never world-readable, not even
        // briefly; tighten a pre-existing file's mode as well.
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)?;
        f.write_all(yaml.as_bytes())?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    std::fs::write(&path, yaml)?;

    Ok(path)
}

/// Read the token stored for `origin`, if any. A missing file or missing
/// entry is simply `None` (treated as "not logged in").
pub fn load_token_at(dir: &Path, origin: &str) -> Option<String> {
    let mut map = read_map(&credentials_path_in(dir));
    map.remove(origin)
        .or_else(|| map.into_iter().find(|(key, _)| names_origin(key, origin)).map(|(_, token)| token))
}

/// Drop `origin`'s entry from the credentials file, leaving other origins
/// alone. Returns whether an entry was actually removed. A missing file is not
/// an error — logout must never be blockable by an absent credential.
pub fn remove_token_at(dir: &Path, origin: &str) -> anyhow::Result<bool> {
    let path = credentials_path_in(dir);
    let mut map = read_map(&path);
    let before = map.len();
    map.retain(|key, _| !names_origin(key, origin));
    if map.len() == before {
        return Ok(false);
    }
    std::fs::write(&path, serde_yaml::to_string(&map)?)?;
    Ok(true)
}

/// Which layer of the ladder a credential came from. Surfaced by
/// `speclink auth status` — with four possible sources, "which credential am I
/// even using?" is the first question when a shared login misbehaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialSource {
    Env,
    KeychainRefresh,
    KeychainPat,
    CredentialsFile,
}

impl CredentialSource {
    /// The `credentialSource` value in `--json` output. These strings are an
    /// external contract.
    pub fn as_str(self) -> &'static str {
        match self {
            CredentialSource::Env => "env",
            CredentialSource::KeychainRefresh => "keychain_refresh",
            CredentialSource::KeychainPat => "keychain_pat",
            CredentialSource::CredentialsFile => "credentials_file",
        }
    }

    /// The human-readable line for `speclink auth status`.
    pub fn describe(self) -> &'static str {
        match self {
            CredentialSource::Env => "SPECLINK_TOKEN environment variable",
            // The entry does not record which login made it (browser or
            // device), so the text names neither.
            CredentialSource::KeychainRefresh => "system keychain (login session, shared with the desktop app)",
            CredentialSource::KeychainPat => "system keychain (personal access token)",
            CredentialSource::CredentialsFile => "credentials file",
        }
    }
}

/// A resolved credential: the bearer to send, and which layer produced it.
#[derive(Clone)]
pub struct ResolvedCredential {
    pub token: String,
    pub source: CredentialSource,
}

/// Printed without the bearer, so a `{:?}` in a log line cannot leak it.
impl std::fmt::Debug for ResolvedCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResolvedCredential")
            .field("token", &"<redacted>")
            .field("source", &self.source)
            .finish()
    }
}

/// Walk the ladder against an explicit config dir, credential store and
/// environment value (the test seam).
///
/// A keyring that cannot answer — no service on this platform, access denied,
/// no entry — is skipped silently, which is what keeps a headless CI box and a
/// macOS user who clicked Deny working exactly as before.
///
/// A keyring that *does* hold a refresh credential is a different matter: once
/// that layer owns the request, a failed rotation is an error, not a reason to
/// try the next layer. Falling through would swap identity mid-verb, and the
/// canonical contract forbids silently reaching for another credential source.
/// A revoked family is cleared on the way out so the next invocation resolves
/// to whatever layers remain.
pub fn resolve_credential_at(
    dir: &Path,
    origin: &str,
    credentials: &dyn CredentialStore,
    env_token: Option<String>,
) -> Result<Option<ResolvedCredential>, crate::refresh::RefreshFailure> {
    if let Some(token) = env_token.filter(|t| !t.trim().is_empty()) {
        return Ok(Some(ResolvedCredential { token, source: CredentialSource::Env }));
    }

    let has_refresh = matches!(credentials.get(origin, CredentialKind::Refresh), Ok(Some(_)));
    if has_refresh {
        return match crate::refresh::bearer_for(origin, credentials, dir) {
            Ok(token) => Ok(Some(ResolvedCredential {
                token,
                source: CredentialSource::KeychainRefresh,
            })),
            Err(crate::refresh::RefreshFailure::Rejected(msg)) => {
                clear_keychain_login(origin, credentials);
                Err(crate::refresh::RefreshFailure::Rejected(msg))
            }
            Err(transient) => Err(transient),
        };
    }

    if let Ok(Some(token)) = credentials.get(origin, CredentialKind::Pat) {
        return Ok(Some(ResolvedCredential { token, source: CredentialSource::KeychainPat }));
    }

    Ok(load_token_at(dir, origin).map(|token| ResolvedCredential {
        token,
        source: CredentialSource::CredentialsFile,
    }))
}

/// Drop the device-login credentials for `origin` — the refresh credential and
/// the cached access token. The PAT layers are left alone: they are separate
/// logins that a dead refresh family says nothing about.
pub fn clear_keychain_login(origin: &str, credentials: &dyn CredentialStore) {
    let _ = credentials.delete(origin, CredentialKind::Refresh);
    let _ = credentials.delete(origin, CredentialKind::Bearer);
}

/// Why an authenticated attempt could not be completed.
#[derive(Debug)]
pub enum CredentialError {
    /// No layer of the ladder holds a credential for this origin.
    NotLoggedIn,
    /// The refresh credential could not be rotated.
    Rotation(crate::refresh::RefreshFailure),
    /// The attempt itself failed — including a rejection that a rotation
    /// could not rescue.
    Remote(crate::RemoteError),
}

impl CredentialError {
    /// The single line a user sees.
    pub fn message(self, origin: &str) -> String {
        match self {
            CredentialError::NotLoggedIn => {
                format!("not logged in to {origin} — run `speclink auth login`")
            }
            CredentialError::Rotation(f) => f.message(),
            CredentialError::Remote(e) => e.message,
        }
    }
}

/// What an authenticated attempt produced, plus the layer that authenticated it.
#[derive(Debug)]
pub struct Authenticated<T> {
    pub value: T,
    pub source: CredentialSource,
}

/// Resolve a credential and run `attempt` with it.
///
/// A cached access token can be refused while the refresh credential behind it
/// is still good — it aged out, or the server restarted. That case is worth
/// exactly one rotation and one retry, and the user never sees it. Every other
/// refusal surfaces: a PAT cannot be rotated, and a 403 means the identity was
/// accepted and the permission was not, so rotating would burn a credential
/// for nothing.
pub fn with_credential<T, E>(
    dir: &Path,
    origin: &str,
    credentials: &dyn CredentialStore,
    env_token: Option<String>,
    attempt: impl Fn(&str) -> Result<T, E>,
) -> Result<Authenticated<T>, CredentialError>
where
    E: Into<crate::RemoteError>,
{
    let resolved = resolve_credential_at(dir, origin, credentials, env_token)
        .map_err(CredentialError::Rotation)?
        .ok_or(CredentialError::NotLoggedIn)?;
    let source = resolved.source;

    match attempt(&resolved.token) {
        Ok(value) => Ok(Authenticated { value, source }),
        Err(err) => {
            let err: crate::RemoteError = err.into();
            if source != CredentialSource::KeychainRefresh || err.status != Some(401) {
                return Err(CredentialError::Remote(err));
            }
            // The cached token is spent; a rotation is the one thing that can
            // rescue this verb.
            crate::refresh::clear_cached_bearer(origin, credentials);
            let token = crate::refresh::rotate(origin, credentials, dir).map_err(|failure| {
                if matches!(failure, crate::refresh::RefreshFailure::Rejected(_)) {
                    clear_keychain_login(origin, credentials);
                }
                CredentialError::Rotation(failure)
            })?;
            attempt(&token)
                .map(|value| Authenticated { value, source })
                .map_err(|e| CredentialError::Remote(e.into()))
        }
    }
}

/// [`with_credential`] against the real config dir, the OS keyring and the
/// process environment.
pub fn with_resolved_credential<T, E>(
    origin: &str,
    attempt: impl Fn(&str) -> Result<T, E>,
) -> Result<Authenticated<T>, CredentialError>
where
    E: Into<crate::RemoteError>,
{
    with_credential(
        &speclink_config_dir(),
        origin,
        &crate::credentials::KeyringCredentialStore,
        std::env::var("SPECLINK_TOKEN").ok(),
        attempt,
    )
}

/// [`resolve_credential_at`] against the real config dir, the OS keyring and
/// the process environment.
pub fn resolve_credential(
    origin: &str,
) -> Result<Option<ResolvedCredential>, crate::refresh::RefreshFailure> {
    resolve_credential_at(
        &speclink_config_dir(),
        origin,
        &crate::credentials::KeyringCredentialStore,
        std::env::var("SPECLINK_TOKEN").ok(),
    )
}

#[cfg(test)]
mod tests {
    use super::{is_single_path_segment, server_root, server_root_of, split_server_root, CredentialSource};

    /// What follows the root is the address's own text from the API path on,
    /// or nothing when the address has no API path.
    #[test]
    fn the_rest_after_the_server_root_starts_at_the_api_path() {
        for (url, root, rest) in [
            (
                "https://Host.Example.com/team/api/speclink/v1/projects/acme",
                "https://host.example.com/team",
                "/api/speclink/v1/projects/acme",
            ),
            (
                "https://host.example.com/team//api/speclink/v1/projects/a%20b/x",
                "https://host.example.com/team",
                "/api/speclink/v1/projects/a%20b/x",
            ),
            ("https://host.example.com/team/", "https://host.example.com/team", ""),
            ("https://team.example.com/api/speclink/v1", "https://team.example.com", "/api/speclink/v1"),
        ] {
            assert_eq!(split_server_root(url), Ok((root.to_string(), rest)), "{url}");
        }
        assert!(split_server_root("https://host.example.com/team?x=1").is_err());
    }

    /// spec client-protocol「伺服器根由連線網址得出」, Example「伺服器根的計算」:
    /// one assertion per row, with the row's values.
    #[test]
    fn the_server_root_of_each_row_of_the_spec_table() {
        for (url, root) in [
            ("https://Host.Example.com/team/api/speclink/v1/projects/acme", Some("https://host.example.com/team")),
            ("https://host.example.com/team/", Some("https://host.example.com/team")),
            ("https://host.example.com/Team", Some("https://host.example.com/Team")),
            ("https://host.example.com/team/api/speclink/v1", Some("https://host.example.com/team")),
            ("https://team.example.com/api/speclink/v1/projects/demo", Some("https://team.example.com")),
            ("http://localhost:8080", Some("http://localhost:8080")),
            ("https://host.example.com/team?x=1", None),
            ("https://host.example.com/team#top", None),
            ("ftp://host.example.com/team", None),
            ("https://host.example.com/team/api/speclink/v1/projects/../../../../../other", None),
        ] {
            assert_eq!(server_root(url).ok().as_deref(), root, "{url}");
        }
    }

    /// A Server at the domain root keeps the key it had when the key was the
    /// origin: host case, trailing slashes and the port come out as before, so
    /// no stored credential changes its name.
    #[test]
    fn a_server_at_the_domain_root_keeps_its_origin_as_the_server_root() {
        for (url, origin) in [
            ("https://team.example.com", "https://team.example.com"),
            ("https://team.example.com/", "https://team.example.com"),
            ("HTTPS://Team.Example.COM:8443/api/speclink/v1/projects/Foo", "https://team.example.com:8443"),
            ("  http://localhost:8080/  ", "http://localhost:8080"),
            ("https://Team.Example.com/api/speclink/v1", "https://team.example.com"),
            ("https://team.example.com/api/speclink/v1/", "https://team.example.com"),
            ("http://127.0.0.1:8787/api/speclink/v1/projects/demo", "http://127.0.0.1:8787"),
        ] {
            assert_eq!(server_root(url).as_deref(), Ok(origin), "{url}");
            assert_eq!(server_root_of(url), origin, "{url}");
        }
    }

    /// The marker is a whole path segment sequence: it ends at a `/` or at the
    /// end of the URL. The first one that does is where the root stops.
    #[test]
    fn the_marker_is_cut_at_its_first_whole_occurrence() {
        for (url, root) in [
            ("https://h.example.com/api/speclink/v1beta/x", "https://h.example.com/api/speclink/v1beta/x"),
            ("https://h.example.com/a/api/speclink/v1/projects/api/speclink/v1", "https://h.example.com/a"),
            ("https://h.example.com/api/speclink/v1x/api/speclink/v1/projects/p", "https://h.example.com/api/speclink/v1x"),
            ("https://h.example.com/team//", "https://h.example.com/team"),
            ("https://h.example.com//api/speclink/v1/projects/p", "https://h.example.com"),
        ] {
            assert_eq!(server_root(url).as_deref(), Ok(root), "{url}");
        }
    }

    #[test]
    fn an_address_without_a_server_root_says_why() {
        for (url, message) in [
            ("team.example.com", "伺服器位址需以 http:// 或 https:// 開頭"),
            ("ftp://files.example.com", "不支援的協定「ftp」：僅接受 http 或 https"),
            ("https:///path-only", "伺服器位址缺少主機名"),
            ("https://", "伺服器位址缺少主機名"),
            ("https://host.example.com/team?x=1", "伺服器位址不能帶查詢或片段（? 或 #）"),
            ("https://host.example.com#top", "伺服器位址不能帶查詢或片段（? 或 #）"),
            ("https://host.example.com/team/api/speclink/v1/projects/acme?x=1", "伺服器位址不能帶查詢或片段（? 或 #）"),
        ] {
            assert_eq!(server_root(url), Err(message.to_string()), "{url}");
        }
    }

    /// The HTTP client rewrites these paths before it sends them, so the
    /// request would land outside the root the credential belongs to: a URL
    /// in a cloned repository must not climb from `/team` to another Server
    /// on the same host with the login of `/team`.
    #[test]
    fn a_path_the_http_client_would_rewrite_has_no_server_root() {
        for url in [
            "https://host.example.com/team/api/speclink/v1/projects/../../../../../other",
            "https://host.example.com/team/api/speclink/v1/projects/%2e%2e/%2E%2e/x",
            "https://host.example.com/team/api/speclink/v1/projects/.%2E/x",
            "https://host.example.com/team/api/speclink/v1/projects/..\\..\\x",
            "https://host.example.com/team/./api/speclink/v1",
            "https://host.example.com/team/%2e/x",
            "https://host.example.com/team/..",
            "https://host.example.com/team/.\t./x",
            "https://host.example.com/te\nam",
        ] {
            assert_eq!(
                server_root(url),
                Err("伺服器位址的路徑不能含 . 或 .. 區段、反斜線或控制字元".to_string()),
                "{url:?}"
            );
            assert_eq!(server_root_of(url), url, "the key is the URL itself, never the root it climbs from");
        }
        // Dots inside a name, and an encoded slash, are sent as they are.
        for (url, root) in [
            ("https://host.example.com/team.v2/api/speclink/v1", "https://host.example.com/team.v2"),
            ("https://host.example.com/..team/x..", "https://host.example.com/..team/x.."),
            ("https://host.example.com/a%2F..%2Fb", "https://host.example.com/a%2F..%2Fb"),
        ] {
            assert_eq!(server_root(url).as_deref(), Ok(root), "{url}");
        }
    }

    /// The control characters are one set for an address and for a project
    /// code: every `char::is_control`, also the ones past ASCII.
    #[test]
    fn a_path_with_a_control_character_past_ascii_has_no_server_root() {
        assert_eq!(
            server_root("https://host.example.com/te\u{85}am"),
            Err("伺服器位址的路徑不能含 . 或 .. 區段、反斜線或控制字元".to_string())
        );
    }

    /// 規格 workspace-chooser 的範例表「專案代號的判定」, its「解碼後」column: a
    /// decoded project code that can be joined into a request path as it is.
    #[test]
    fn a_single_path_segment_is_text_that_reaches_the_server_as_it_is() {
        for text in ["acme", "café"] {
            assert!(is_single_path_segment(text), "{text:?}");
        }
        for text in ["../../other", "%2e%2e", "50%", "acme?x", "acme#x", "a\\b", "a\nb", ".", "..", ""] {
            assert!(!is_single_path_segment(text), "{text:?}");
        }
    }

    /// A URL with no server root keeps its trimmed text as the key. It is
    /// never cut down to the host: that key belongs to another Server.
    #[test]
    fn a_url_without_a_server_root_keeps_its_trimmed_text_as_the_key() {
        assert_eq!(server_root_of("  not a url/ "), "not a url");
        assert_eq!(server_root_of("https://host.example.com/team?x=1"), "https://host.example.com/team?x=1");
    }

    /// spec remote-auth「auth status 的憑證來源說明與多個 repo 的專案」: a keyring
    /// entry does not record which login made it, so the text names none.
    #[test]
    fn a_keychain_login_is_described_without_naming_the_login_method() {
        assert_eq!(
            CredentialSource::KeychainRefresh.describe(),
            "system keychain (login session, shared with the desktop app)"
        );
        assert_eq!(CredentialSource::KeychainRefresh.as_str(), "keychain_refresh");
    }

    #[test]
    fn the_other_three_sources_keep_their_text() {
        assert_eq!(CredentialSource::Env.describe(), "SPECLINK_TOKEN environment variable");
        assert_eq!(CredentialSource::KeychainPat.describe(), "system keychain (personal access token)");
        assert_eq!(CredentialSource::CredentialsFile.describe(), "credentials file");
    }
}
