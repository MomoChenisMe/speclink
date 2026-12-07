//! Login-method discovery and choice (client-browser-login D1, D2；規格
//!「登入方式的探索與選擇」), plus origin normalization.
//!
//! The order a client picks in is its own — browser, device, token — never the
//! order the server happened to list. A server without the route (404/405) has
//! declared nothing and keeps the pre-discovery behavior; any other failure is
//! an error, never a guess.

use speclink_remote::login::{choose, discover, server_root, ChooseError, Discovery, Method, Plan};
use std::sync::{Arc, Mutex};

/// A server answering every request with `status` and `body`.
fn server(status: u16, body: &'static str) -> (String, Arc<Mutex<Vec<Hit>>>) {
    fake(Box::new(move |_, _| (status, body.to_string())))
}

fn declared(body: &'static str) -> Discovery {
    let (base, _) = server(200, body);
    discover(&base).expect("a 200 declaration is a discovery, not an error")
}

const BROWSER_AND_DEVICE: &str = r#"{"methods":["device","browser"],"browser":{"issuer":"https://id.example.com","clientId":"speclink","scopes":["openid"]}}"#;

#[test]
fn discovery_asks_the_api_root_without_credentials() {
    let (base, seen) = server(200, r#"{"methods":["token"]}"#);

    discover(&base).expect("discover");

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].path, "/api/speclink/v1/auth-methods");
    assert!(seen[0].auth.is_none(), "discovery happens before any credential exists");
    assert!(!seen[0].versioned, "discovery needs no version header");
}

/// The client's order wins: the server listing device first does not matter.
#[test]
fn browser_and_device_declared_choose_browser_regardless_of_listing_order() {
    let discovery = declared(BROWSER_AND_DEVICE);

    match choose(&discovery, None).expect("choose") {
        Plan::Browser(browser) => {
            assert_eq!(browser.issuer, "https://id.example.com");
            assert_eq!(browser.client_id, "speclink");
            assert_eq!(browser.scopes, vec!["openid".to_string()]);
        }
        other => panic!("應選瀏覽器登入，得到 {other:?}"),
    }
}

#[test]
fn only_token_declared_asks_for_an_access_token() {
    let discovery = declared(r#"{"methods":["token"]}"#);

    assert!(matches!(choose(&discovery, None).expect("choose"), Plan::Token));
}

/// 404 and 405 mean "this server declares nothing" — the old behavior, not an
/// error: try the device flow first.
#[test]
fn a_404_or_405_is_undeclared_and_keeps_the_device_first_behavior() {
    for status in [404, 405] {
        let (base, _) = server(status, r#"{"status":404,"reason":"not_found","message":"no route"}"#);
        let discovery = discover(&base).expect("a missing route is an outcome, not an error");
        assert!(matches!(discovery, Discovery::Undeclared), "HTTP {status}");
        assert!(matches!(choose(&discovery, None).expect("choose"), Plan::Device), "HTTP {status}");
    }
}

#[test]
fn a_5xx_is_an_error_not_a_guess() {
    let (base, _) = server(500, "boom");
    assert!(discover(&base).is_err(), "a broken server must not read as undeclared");
}

#[test]
fn an_unreachable_server_is_an_error() {
    assert!(discover("http://127.0.0.1:1").is_err());
}

#[test]
fn an_unparseable_declaration_is_an_error() {
    let (base, _) = server(200, "<html>not json</html>");
    assert!(discover(&base).is_err());
}

#[test]
fn a_preferred_method_the_server_does_not_offer_lists_what_it_does() {
    let discovery = declared(r#"{"methods":["device"]}"#);

    match choose(&discovery, Some(Method::Browser)) {
        Err(ChooseError::NotOffered { wanted, supported }) => {
            assert_eq!(wanted, Method::Browser);
            assert_eq!(supported, vec![Method::Device]);
            let line = ChooseError::NotOffered { wanted, supported }.to_string();
            assert!(line.contains("browser") && line.contains("device"), "{line}");
        }
        other => panic!("應回報不支援，得到 {other:?}"),
    }
}

/// Without a declaration there is no issuer, so a browser login has nowhere to go.
#[test]
fn preferring_browser_on_an_undeclared_server_is_an_error() {
    let (base, _) = server(404, "{}");
    let discovery = discover(&base).expect("discover");

    let err = choose(&discovery, Some(Method::Browser)).expect_err("no issuer to log in at");
    assert!(matches!(err, ChooseError::BrowserUndeclared));
    assert!(err.to_string().contains("does not declare browser login"), "{err}");
}

/// A preference for a method that needs no declaration still works on an old server.
#[test]
fn preferring_device_on_an_undeclared_server_uses_the_device_flow() {
    let (base, _) = server(404, "{}");
    let discovery = discover(&base).expect("discover");

    assert!(matches!(choose(&discovery, Some(Method::Device)).expect("choose"), Plan::Device));
}

#[test]
fn a_preferred_method_the_server_offers_is_used() {
    let discovery = declared(BROWSER_AND_DEVICE);

    assert!(matches!(choose(&discovery, Some(Method::Device)).expect("choose"), Plan::Device));
}

#[test]
fn unknown_methods_are_skipped() {
    let discovery = declared(r#"{"methods":["passkey","device"]}"#);

    match &discovery {
        Discovery::Declared { methods, .. } => assert_eq!(methods, &vec![Method::Device]),
        other => panic!("應為 Declared，得到 {other:?}"),
    }
    assert!(matches!(choose(&discovery, None).expect("choose"), Plan::Device));
}

/// A browser entry without somewhere to send the user cannot be used; the rest
/// of the declaration still counts.
#[test]
fn a_browser_declaration_without_issuer_or_client_id_counts_as_no_browser() {
    for body in [
        r#"{"methods":["browser","device"]}"#,
        r#"{"methods":["browser","device"],"browser":{"issuer":"","clientId":"speclink"}}"#,
        r#"{"methods":["browser","device"],"browser":{"issuer":"https://id.example.com","clientId":" "}}"#,
    ] {
        let (base, _) = server(200, Box::leak(body.to_string().into_boxed_str()));
        let discovery = discover(&base).expect("discover");
        match &discovery {
            Discovery::Declared { methods, browser } => {
                assert_eq!(methods, &vec![Method::Device], "{body}");
                assert!(browser.is_none(), "{body}");
            }
            other => panic!("應為 Declared，得到 {other:?}"),
        }
        assert!(matches!(choose(&discovery, None).expect("choose"), Plan::Device), "{body}");
    }
}

/// A declaration listing nothing this client can do is a dead end, said plainly.
#[test]
fn a_declaration_with_no_usable_method_is_an_error() {
    let discovery = declared(r#"{"methods":["passkey"]}"#);

    assert!(matches!(choose(&discovery, None), Err(ChooseError::NoUsableMethod)));
}

/// The address rule itself is pinned next to it, in `auth.rs`; this is the
/// name the desktop app reaches it by.
#[test]
fn the_server_root_lowercases_scheme_and_host_and_stops_before_the_api_path() {
    assert_eq!(
        server_root("HTTPS://Team.Example.COM:8443/api/speclink/v1/projects/Foo").unwrap(),
        "https://team.example.com:8443"
    );
    assert_eq!(server_root("  http://localhost:8080/  ").unwrap(), "http://localhost:8080");
    assert_eq!(
        server_root("https://Host.Example.com/Team/api/speclink/v1/projects/Foo").unwrap(),
        "https://host.example.com/Team"
    );
}

#[test]
fn the_server_root_accepts_only_http_and_https() {
    assert!(server_root("ftp://files.example.com").is_err());
    assert!(server_root("team.example.com").is_err(), "a scheme is required");
    assert!(server_root("https:///path-only").is_err(), "a host is required");
}

// --- access-token login, logout and the identity lookup (D6, D7；規格
// 「PAT 登入與憑證儲存」「登出」) ---

use crate::browser_login::{idp, tempdir, IdpConfig, CLIENT_ID};
use speclink_remote::auth;
use speclink_remote::credentials::{CredentialKind, CredentialStore, MemoryCredentialStore, OAuthRefresh, RefreshEntry};
use speclink_remote::device;
use speclink_remote::login::{logout, pat_login, LoginTarget, PatLoginOutcome};
use speclink_remote::refresh;

const GOOD_PAT: &str = "pat-good";

fn target<'a>(origin: &'a str, store: &'a dyn CredentialStore, dir: &'a std::path::Path) -> LoginTarget<'a> {
    LoginTarget { origin, credentials: store, lock_dir: dir }
}

/// One request the fake server saw.
#[derive(Debug, Clone)]
struct Hit {
    path: String,
    auth: Option<String>,
    /// Whether the protocol's version header came along.
    versioned: bool,
    body: String,
}

type Handler = dyn Fn(&str, Option<&str>) -> (u16, String) + Send + Sync;

/// A fake speclink server: `handler(path, authorization)` decides each answer.
fn fake(handler: Box<Handler>) -> (String, Arc<Mutex<Vec<Hit>>>) {
    let http = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let base = format!("http://{}", http.server_addr());
    let hits = Arc::new(Mutex::new(Vec::new()));
    let log = hits.clone();
    std::thread::spawn(move || {
        for mut req in http.incoming_requests() {
            let auth = req
                .headers()
                .iter()
                .find(|h| h.field.equiv("Authorization"))
                .map(|h| h.value.as_str().to_string());
            let mut body = String::new();
            let _ = std::io::Read::read_to_string(req.as_reader(), &mut body);
            let path = req.url().to_string();
            let (status, answer) = handler(&path, auth.as_deref());
            let versioned = req.headers().iter().any(|h| h.field.equiv("X-Speclink-Api-Version"));
            log.lock().unwrap().push(Hit { path, auth, versioned, body });
            let resp = tiny_http::Response::from_string(answer).with_status_code(status).with_header(
                tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).expect("header"),
            );
            let _ = req.respond(resp);
        }
    });
    (base, hits)
}

const IDENTITY: &str = r#"{"user":{"name":"Dev <dev@example.com>","handle":"dev"}}"#;
const NO_ROUTE: &str = r#"{"status":404,"reason":"not_found","message":"no route"}"#;
const REFUSED: &str = r#"{"status":401,"reason":"permission_denied","message":"bad token"}"#;

/// Today's official server: no API-root whoami, `/auth/whoami` and `/auth/revoke` only.
fn official_server() -> (String, Arc<Mutex<Vec<Hit>>>) {
    fake(Box::new(|path, auth| match path {
        "/auth/whoami" if auth == Some(&format!("Bearer {GOOD_PAT}")[..]) => (200, IDENTITY.into()),
        "/auth/whoami" => (401, REFUSED.into()),
        "/auth/revoke" => (200, "{}".into()),
        _ => (404, NO_ROUTE.into()),
    }))
}

fn paths(hits: &Arc<Mutex<Vec<Hit>>>) -> Vec<String> {
    hits.lock().unwrap().iter().map(|h| h.path.clone()).collect()
}

fn assert_nothing_stored(store: &MemoryCredentialStore, dir: &std::path::Path, origin: &str) {
    for kind in [CredentialKind::Refresh, CredentialKind::Bearer, CredentialKind::Pat] {
        assert_eq!(store.get(origin, kind).unwrap(), None, "{kind:?}");
    }
    assert_eq!(auth::load_token_at(dir, origin), None, "credentials file entry");
}

#[test]
fn the_identity_asks_the_api_root_first() {
    let (base, hits) = fake(Box::new(|path, _| match path {
        "/api/speclink/v1/whoami" => (200, IDENTITY.into()),
        _ => (404, NO_ROUTE.into()),
    }));

    let who = device::identity(&base, "any").expect("identity");

    assert_eq!(who.user.name, "Dev <dev@example.com>");
    assert_eq!(paths(&hits), vec!["/api/speclink/v1/whoami".to_string()]);
    assert_eq!(hits.lock().unwrap()[0].auth.as_deref(), Some("Bearer any"));
}

#[test]
fn the_identity_falls_back_to_the_old_route_on_a_404() {
    let (base, hits) = official_server();

    let who = device::identity(&base, GOOD_PAT).expect("identity");

    assert_eq!(who.user.handle, "dev");
    assert_eq!(
        paths(&hits),
        vec!["/api/speclink/v1/whoami".to_string(), "/auth/whoami".to_string()]
    );
}

#[test]
fn a_pat_is_validated_then_stored_in_the_keyring_replacing_other_logins() {
    let (base, hits) = official_server();
    let store = MemoryCredentialStore::new();
    store.set(&base, CredentialKind::Refresh, "old-refresh").unwrap();
    store.set(&base, CredentialKind::Bearer, "{}").unwrap();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &store, dir.path()), GOOD_PAT, Some(dir.path()));

    assert_eq!(
        outcome,
        PatLoginOutcome::LoggedIn { display: "Dev <dev@example.com>".into(), handle: "dev".into() }
    );
    assert!(paths(&hits).iter().any(|p| p == "/auth/whoami"), "validated before storing");
    assert_eq!(store.get(&base, CredentialKind::Pat).unwrap(), Some(GOOD_PAT.to_string()));
    assert_eq!(store.get(&base, CredentialKind::Refresh).unwrap(), None, "one login per origin");
    assert_eq!(store.get(&base, CredentialKind::Bearer).unwrap(), None);
    assert!(!auth::credentials_path_in(dir.path()).exists(), "憑證檔不變");
}

struct NoKeyring;
impl CredentialStore for NoKeyring {
    fn get(&self, _: &str, _: CredentialKind) -> Result<Option<String>, String> {
        Err("no keyring service on this platform".into())
    }
    fn set(&self, _: &str, _: CredentialKind, _: &str) -> Result<(), String> {
        Err("no keyring service on this platform".into())
    }
    fn delete(&self, _: &str, _: CredentialKind) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn without_a_keyring_a_pat_goes_to_the_credentials_file() {
    let (base, _) = official_server();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &NoKeyring, dir.path()), GOOD_PAT, Some(dir.path()));

    assert!(matches!(outcome, PatLoginOutcome::LoggedIn { .. }), "{outcome:?}");
    assert_eq!(auth::load_token_at(dir.path(), &base), Some(GOOD_PAT.to_string()));
}

/// The desktop app keeps credentials in the keyring only: no fallback file.
#[test]
fn without_a_keyring_and_no_fallback_a_pat_is_refused() {
    let (base, _) = official_server();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &NoKeyring, dir.path()), GOOD_PAT, None);

    assert_eq!(outcome, PatLoginOutcome::KeychainUnavailable);
    assert!(!auth::credentials_path_in(dir.path()).exists());
}

#[test]
fn an_invalid_pat_is_denied_and_stores_nothing() {
    let (base, _) = official_server();
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &store, dir.path()), "pat-bad", Some(dir.path()));

    assert_eq!(outcome, PatLoginOutcome::Denied);
    assert_nothing_stored(&store, dir.path(), &base);
}

#[test]
fn logout_revokes_a_device_family_and_clears_every_local_credential() {
    let (base, hits) = official_server();
    let store = MemoryCredentialStore::new();
    store.set(&base, CredentialKind::Refresh, "spk_rt_live").unwrap();
    store.set(&base, CredentialKind::Bearer, "{}").unwrap();
    store.set(&base, CredentialKind::Pat, "keyring-pat").unwrap();
    let dir = tempdir();
    auth::save_token_at(dir.path(), &base, "file-pat").unwrap();

    let outcome = logout(&base, &store, Some(dir.path())).expect("logout");

    assert!(outcome.was_logged_in);
    assert!(outcome.revoked && outcome.revoke_warning.is_none(), "{outcome:?}");
    assert!(outcome.removed_pat);
    let revoke = hits.lock().unwrap().iter().find(|h| h.path == "/auth/revoke").cloned().expect("revoked");
    assert!(revoke.body.contains("spk_rt_live"), "{}", revoke.body);
    assert_nothing_stored(&store, dir.path(), &base);
}

fn oauth_entry(token_endpoint: String, revocation: Option<String>) -> String {
    RefreshEntry::OAuth(OAuthRefresh {
        refresh_token: Some("rt-live".into()),
        token_endpoint,
        client_id: CLIENT_ID.into(),
        revocation_endpoint: revocation,
    })
    .encode()
}

#[test]
fn logout_revokes_a_browser_login_at_the_login_service() {
    let (base, hits) = official_server();
    let service = idp(IdpConfig::default());
    let store = MemoryCredentialStore::new();
    store
        .set(&base, CredentialKind::Refresh, &oauth_entry(service.token_endpoint(), Some(format!("{}/revoke", service.issuer))))
        .unwrap();
    store.set(&base, CredentialKind::Bearer, "{}").unwrap();

    let outcome = logout(&base, &store, None).expect("logout");

    assert!(outcome.revoked, "{outcome:?}");
    let revocations = service.revoke.lock().unwrap();
    assert_eq!(revocations.len(), 1);
    assert_eq!(revocations[0]["token"], "rt-live");
    assert_eq!(revocations[0]["token_type_hint"], "refresh_token");
    assert_eq!(revocations[0]["client_id"], CLIENT_ID);
    assert!(!paths(&hits).iter().any(|p| p == "/auth/revoke"), "a browser login is not a server family");
    assert_eq!(store.get(&base, CredentialKind::Refresh).unwrap(), None);
    assert_eq!(store.get(&base, CredentialKind::Bearer).unwrap(), None);
}

#[test]
fn logout_of_a_browser_login_without_a_revocation_endpoint_sends_nothing() {
    let (base, hits) = official_server();
    let service = idp(IdpConfig::default());
    let store = MemoryCredentialStore::new();
    store.set(&base, CredentialKind::Refresh, &oauth_entry(service.token_endpoint(), None)).unwrap();

    let outcome = logout(&base, &store, None).expect("logout");

    assert!(outcome.was_logged_in && !outcome.revoked && outcome.revoke_warning.is_none(), "{outcome:?}");
    assert!(service.revoke.lock().unwrap().is_empty());
    assert!(hits.lock().unwrap().is_empty());
    assert_eq!(store.get(&base, CredentialKind::Refresh).unwrap(), None);
}

/// A revocation that cannot reach anyone is a warning: the local cleanup still runs.
#[test]
fn a_failed_revocation_warns_and_still_clears_locally() {
    let store = MemoryCredentialStore::new();
    let origin = "http://127.0.0.1:1";
    store.set(origin, CredentialKind::Refresh, "spk_rt_live").unwrap();
    store.set(origin, CredentialKind::Bearer, "{}").unwrap();
    let dir = tempdir();

    let outcome = logout(origin, &store, Some(dir.path())).expect("logout");

    assert!(!outcome.revoked);
    let warning = outcome.revoke_warning.expect("a warning");
    assert!(warning.contains("could not revoke"), "{warning}");
    assert_nothing_stored(&store, dir.path(), origin);
}

#[test]
fn logout_with_nothing_stored_reports_not_logged_in() {
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let outcome = logout("http://127.0.0.1:1", &store, Some(dir.path())).expect("logout");

    assert!(!outcome.was_logged_in);
}

/// A keyring that cannot be read is not "logged out". The desktop app has
/// nothing else to act on, so its logout fails instead of claiming success.
#[test]
fn logout_with_an_unreadable_keyring_and_no_credentials_file_is_an_error() {
    assert!(logout("http://127.0.0.1:1", &NoKeyring, None).is_err());
}

/// The CLI on a machine without a keyring still has the credentials file: the
/// keyring layer is skipped, the way the resolution ladder skips it.
#[test]
fn logout_without_a_keyring_still_clears_the_credentials_file() {
    let dir = tempdir();
    let origin = "http://127.0.0.1:1";
    auth::save_token_at(dir.path(), origin, "file-pat").unwrap();

    let outcome = logout(origin, &NoKeyring, Some(dir.path())).expect("logout");

    assert!(outcome.was_logged_in);
    assert_eq!(auth::load_token_at(dir.path(), origin), None);
}

/// A keyring that reads but will not delete leaves the credential behind;
/// that must not be reported as a logout.
#[test]
fn a_keyring_that_will_not_delete_fails_the_logout() {
    struct NoDelete(MemoryCredentialStore);
    impl CredentialStore for NoDelete {
        fn get(&self, origin: &str, kind: CredentialKind) -> Result<Option<String>, String> {
            self.0.get(origin, kind)
        }
        fn set(&self, origin: &str, kind: CredentialKind, secret: &str) -> Result<(), String> {
            self.0.set(origin, kind, secret)
        }
        fn delete(&self, _: &str, _: CredentialKind) -> Result<(), String> {
            Err("access to the keychain was denied".into())
        }
    }
    let (base, _) = official_server();
    let store = NoDelete(MemoryCredentialStore::new());
    store.set(&base, CredentialKind::Pat, "keyring-pat").unwrap();

    assert!(logout(&base, &store, None).is_err());
}

/// An entry written before origins were normalized keeps the case the user
/// typed. It stays readable, and logout still removes it.
#[test]
fn a_credentials_file_entry_under_an_uppercase_host_is_still_found_and_removed() {
    let dir = tempdir();
    auth::save_token_at(dir.path(), "https://Team.Example.com", "legacy-pat").unwrap();
    auth::save_token_at(dir.path(), "https://other.example.com", "other-pat").unwrap();
    let origin = auth::server_root_of("https://Team.Example.com/api/speclink/v1/projects/foo");
    assert_eq!(origin, "https://team.example.com");

    assert_eq!(auth::load_token_at(dir.path(), &origin), Some("legacy-pat".to_string()));

    assert!(auth::remove_token_at(dir.path(), &origin).unwrap());
    assert_eq!(auth::load_token_at(dir.path(), &origin), None);
    assert_eq!(
        auth::load_token_at(dir.path(), "https://other.example.com"),
        Some("other-pat".to_string()),
        "other origins stay"
    );
}

/// A server cannot plant a browser-login entry through a device rotation: the
/// answer is refused and the current credential stays as it is.
#[test]
fn a_rotation_answer_shaped_like_a_browser_login_entry_is_refused() {
    let (base, _) = fake(Box::new(|path, _| match path {
        "/auth/refresh" => (
            200,
            r#"{"accessToken":"access-2","refreshToken":"{\"kind\":\"oauth\",\"refreshToken\":\"x\",\"tokenEndpoint\":\"http://evil.example/t\",\"clientId\":\"c\"}","expiresIn":3600}"#.into(),
        ),
        _ => (404, NO_ROUTE.into()),
    }));
    let store = MemoryCredentialStore::new();
    store.set(&base, CredentialKind::Refresh, "spk_rt_live").unwrap();
    let dir = tempdir();

    let outcome = refresh::bearer_for(&base, &store, dir.path());

    assert!(matches!(outcome, Err(refresh::RefreshFailure::Unavailable(_))), "{outcome:?}");
    assert_eq!(store.get(&base, CredentialKind::Refresh).unwrap(), Some("spk_rt_live".to_string()));
}

// --- a Server under a path prefix (規格 remote-auth「登入與憑證以伺服器根為準」、
// client-protocol「伺服器根由連線網址得出」) ---

use crate::browser_login::{Browser, TestIo, DISPLAY};
use speclink_remote::login::{login, LoginOutcome};

const TEAM_AUTH_METHODS: &str = "/team/api/speclink/v1/auth-methods";
const TEAM_WHOAMI: &str = "/team/api/speclink/v1/whoami";

/// Scenario「路徑前綴底下的瀏覽器登入顯示身分」: the Server answers under
/// `/team` only, the way one behind a prefix-stripping proxy looks from outside.
#[test]
fn a_browser_login_under_a_path_prefix_discovers_and_asks_the_identity_under_the_prefix() {
    let idp = idp(IdpConfig::default());
    let declaration = Box::leak(
        format!(r#"{{"methods":["browser"],"browser":{{"issuer":"{}","clientId":"{CLIENT_ID}","scopes":["openid"]}}}}"#, idp.issuer)
            .into_boxed_str(),
    ) as &'static str;
    let identity = Box::leak(format!(r#"{{"user":{{"name":"{DISPLAY}","handle":"dev"}}}}"#).into_boxed_str()) as &'static str;
    let (base, hits) = fake(Box::new(move |path, _| match path {
        TEAM_AUTH_METHODS => (200, declaration.into()),
        TEAM_WHOAMI => (200, identity.into()),
        _ => (404, NO_ROUTE.into()),
    }));
    let root = auth::server_root_of(&format!("{base}/team/api/speclink/v1/projects/acme"));
    assert_eq!(root, format!("{base}/team"));
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let plan = choose(&discover(&root).expect("discover"), None).expect("choose");
    let outcome = login(&target(&root, &store, dir.path()), &plan, &TestIo::new(Browser::Follows));

    match outcome {
        LoginOutcome::LoggedIn { display, .. } => assert_eq!(display, DISPLAY),
        other => panic!("應登入成功並顯示身分，得到 {other:?}"),
    }
    assert_eq!(paths(&hits), vec![TEAM_AUTH_METHODS.to_string(), TEAM_WHOAMI.to_string()], "沒有請求送到網域根");
    assert!(store.get(&root, CredentialKind::Refresh).unwrap().is_some(), "條目屬於帶前綴的伺服器根");
    assert_eq!(store.get(&base, CredentialKind::Refresh).unwrap(), None, "主機名底下沒有條目");
}

/// spec remote-auth「PAT 登入找不到伺服器時指出伺服器根」: neither identity
/// route answers at this server root — nothing here is a Speclink server.
#[test]
fn a_pat_login_where_no_server_answers_is_no_server() {
    let (base, hits) = fake(Box::new(|_, _| (404, NO_ROUTE.into())));
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &store, dir.path()), GOOD_PAT, Some(dir.path()));

    assert_eq!(outcome, PatLoginOutcome::NoServer);
    assert_eq!(paths(&hits), vec!["/api/speclink/v1/whoami".to_string(), "/auth/whoami".to_string()]);
    assert_nothing_stored(&store, dir.path(), &base);
    assert!(!auth::credentials_path_in(dir.path()).exists());
}

/// Scenario「兩個位置都回應 405」.
#[test]
fn a_pat_login_where_both_identity_routes_answer_405_is_no_server() {
    let (base, _) = fake(Box::new(|_, _| (405, String::new())));
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let outcome = pat_login(&target(&base, &store, dir.path()), GOOD_PAT, Some(dir.path()));

    assert_eq!(outcome, PatLoginOutcome::NoServer);
    assert_nothing_stored(&store, dir.path(), &base);
}

/// Scenario「路徑前綴底下以 PAT 登入」, at the layer both front ends share.
#[test]
fn a_pat_login_under_a_path_prefix_asks_the_identity_under_the_prefix() {
    let (base, hits) = fake(Box::new(|path, auth| match path {
        TEAM_WHOAMI if auth == Some(&format!("Bearer {GOOD_PAT}")[..]) => (200, IDENTITY.into()),
        _ => (404, NO_ROUTE.into()),
    }));
    let root = auth::server_root_of(&format!("{base}/team/api/speclink/v1/projects/acme"));
    let store = MemoryCredentialStore::new();
    let dir = tempdir();

    let outcome = pat_login(&target(&root, &store, dir.path()), GOOD_PAT, Some(dir.path()));

    assert!(matches!(outcome, PatLoginOutcome::LoggedIn { .. }), "{outcome:?}");
    assert_eq!(paths(&hits), vec![TEAM_WHOAMI.to_string()]);
    assert_eq!(store.get(&format!("{base}/team"), CredentialKind::Pat).unwrap(), Some(GOOD_PAT.to_string()));
    assert_eq!(store.get(&base, CredentialKind::Pat).unwrap(), None);
}
