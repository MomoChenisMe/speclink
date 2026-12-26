//! The HTTP door of the host kit (spec host-kit「HTTP 入口處理原版用戶端的請求」
//! and the requirements after it): a request with the host's identity goes in,
//! a response — or "not the door's path" — comes out, with no HTTP framework.
//! Every scenario runs on the in-memory store port behind the shared recorder,
//! so a test can say what the store received.

use speclink_host::http::{match_route, HttpRequest, HttpResponse, Method};
use speclink_host::kit::{Hooks, HostKit, HostKitOptions, Identity, ProjectEntry, RepoEntry};
use speclink_store_port::{MemoryStorePort, ScopeId};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

mod common;

const API: &str = "/api/speclink/v1";

// --- what the host gives the door ---

fn scope_of(id: &str) -> ScopeId {
    ScopeId::new(id).unwrap()
}

fn alice() -> Identity {
    Identity::new("u_42", "Alice").unwrap()
}

fn repo(key: &str, scope: &str) -> RepoEntry {
    RepoEntry {
        key: key.to_string(),
        name: key.to_uppercase(),
        scope: scope_of(scope),
        can_write: true,
        can_write_policy: true,
    }
}

fn project(key: &str, repos: Vec<RepoEntry>) -> ProjectEntry {
    ProjectEntry { key: key.to_string(), name: format!("Project {key}"), repos }
}

/// Options whose scope function answers `projects` for every identity.
fn scopes(projects: Vec<ProjectEntry>) -> HostKitOptions {
    HostKitOptions {
        scopes: Some(Box::new(move |_identity: &Identity| Ok(projects.clone()))),
        ..Default::default()
    }
}

/// Project alpha with one repo, web, on scope s1.
fn one_repo() -> HostKitOptions {
    scopes(vec![project("alpha", vec![repo("web", "s1")])])
}

/// Project alpha with two repos: web on s1, api on s2.
fn two_repos() -> HostKitOptions {
    scopes(vec![project("alpha", vec![repo("web", "s1"), repo("api", "s2")])])
}

struct Door {
    kit: HostKit,
    store: Arc<common::Recorder>,
}

fn door(options: HostKitOptions) -> Door {
    door_with(options, Hooks::default())
}

fn door_with(options: HostKitOptions, hooks: Hooks) -> Door {
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()));
    let kit = HostKit::with_options(store.clone(), hooks, options).expect("the options name no unknown skill");
    Door { kit, store }
}

// --- requests and responses ---

fn request(method: Method, path: &str) -> HttpRequest {
    HttpRequest {
        method,
        path: path.to_string(),
        query: None,
        headers: vec![("x-speclink-api-version".to_string(), speclink_protocol::API_VERSION.to_string())],
        body: Vec::new(),
    }
}

fn get(path: &str) -> HttpRequest {
    request(Method::Get, path)
}

/// `path` under project alpha.
fn alpha(tail: &str) -> String {
    format!("{API}/projects/alpha/{tail}")
}

trait With {
    fn header(self, name: &str, value: &str) -> Self;
    fn without(self, name: &str) -> Self;
}

impl With for HttpRequest {
    fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    fn without(mut self, name: &str) -> Self {
        self.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self
    }
}

fn answer(door: &Door, req: &HttpRequest, identity: Option<&Identity>) -> HttpResponse {
    door.kit
        .handle(req, identity)
        .unwrap_or_else(|| panic!("{} {} is the door's path", req.method.as_str(), req.path))
}

fn json(response: &HttpResponse) -> serde_json::Value {
    serde_json::from_slice(&response.body)
        .unwrap_or_else(|e| panic!("a JSON body ({e}): {:?}", String::from_utf8_lossy(&response.body)))
}

/// The status, the reason and the message of an error response.
fn error(response: &HttpResponse) -> (u16, String, String) {
    let body = json(response);
    assert_eq!(body["status"], response.status, "the envelope repeats the status: {body}");
    (
        response.status,
        body["reason"].as_str().expect("a reason").to_string(),
        body["message"].as_str().expect("a message").to_string(),
    )
}

fn header<'r>(response: &'r HttpResponse, name: &str) -> Option<&'r str> {
    response.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

// --- 需要身分的路徑沒有身分時回 401 ---

#[test]
fn without_an_identity_a_project_request_is_401_and_the_store_sees_nothing() {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let options = HostKitOptions {
        scopes: Some(Box::new(move |_: &Identity| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(vec![project("alpha", vec![repo("web", "s1")])])
        })),
        ..Default::default()
    };
    let door = door(options);

    let response = answer(&door, &get(&alpha("changes")), None);

    let (status, reason, _) = error(&response);
    assert_eq!((status, reason.as_str()), (401, "permission_denied"));
    assert!(door.store.calls().is_empty(), "the store was not called: {:?}", door.store.calls());
    assert_eq!(asked.load(Ordering::SeqCst), 0, "the scope function was not asked");
}

#[test]
fn without_an_identity_the_api_root_paths_that_need_one_are_401() {
    let door = door(one_repo());
    for path in [format!("{API}/scopes"), format!("{API}/whoami")] {
        let (status, reason, _) = error(&answer(&door, &get(&path), None));
        assert_eq!((status, reason.as_str()), (401, "permission_denied"), "{path}");
    }
}

// --- API 版本不符 ---

#[test]
fn a_wrong_or_missing_api_version_is_refused_before_the_store() {
    let door = door(one_repo());

    let wrong = answer(&door, &get(&alpha("changes")).header("x-speclink-api-version", "0"), Some(&alice()));
    let (status, reason, message) = error(&wrong);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(message, "incompatible api version — this server speaks version '1', client sent '0'");

    let missing = answer(&door, &get(&alpha("changes")).without("x-speclink-api-version"), Some(&alice()));
    let (status, reason, message) = error(&missing);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(message, "incompatible api version — this server speaks version '1'");

    assert!(door.store.calls().is_empty(), "the store was not called");
}

// --- 範圍由宿主的函式決定 ---

#[test]
fn a_project_not_in_the_callers_list_is_404_before_the_store() {
    let door = door(one_repo());

    let response = answer(&door, &get(&format!("{API}/projects/beta/changes")), Some(&alice()));

    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert_eq!(message, "project 'beta' not found");
    assert!(door.store.calls().is_empty(), "the store was not called");
}

#[test]
fn a_named_repo_not_in_the_projects_list_is_404() {
    let door = door(two_repos());

    let response = answer(&door, &get(&alpha("changes")).header("x-speclink-repo", "mobile"), Some(&alice()));

    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert_eq!(message, "repo 'mobile' is not registered in project 'alpha'");
    assert!(door.store.calls().is_empty(), "the store was not called");
}

#[test]
fn several_repos_without_a_named_one_are_refused_and_listed() {
    let door = door(two_repos());

    let response = answer(&door, &get(&alpha("changes")), Some(&alice()));

    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(
        message,
        "project 'alpha' registers multiple repos — name one with the X-Speclink-Repo header, or set `remote.repo` in .speclink.yaml (candidates: alpha/web, alpha/api)"
    );
    assert!(door.store.calls().is_empty(), "no scope was read");
}

#[test]
fn a_project_without_repos_is_404() {
    let door = door(scopes(vec![project("alpha", Vec::new())]));

    let (status, reason, message) = error(&answer(&door, &get(&alpha("changes")), Some(&alice())));

    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert_eq!(message, "project 'alpha' has no registered repo");
}

#[test]
fn without_a_scope_function_the_scope_list_and_every_project_path_are_404() {
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()));
    let kit = HostKit::new(store.clone(), Hooks::default());

    for path in [format!("{API}/scopes"), alpha("changes"), alpha("binding")] {
        let response = kit.handle(&get(&path), Some(&alice())).expect("the door's path");
        let (status, reason, _) = error(&response);
        assert_eq!((status, reason.as_str()), (404, "not_found"), "{path}");
    }
    assert!(store.calls().is_empty(), "the store was not called");
}

#[test]
fn a_failing_scope_function_is_503_and_names_no_host_detail() {
    let options = HostKitOptions {
        scopes: Some(Box::new(|_: &Identity| Err("db at 10.0.0.7 refused the connection".to_string()))),
        ..Default::default()
    };
    let door = door(options);

    for path in [alpha("changes"), format!("{API}/scopes")] {
        let (status, reason, message) = error(&answer(&door, &get(&path), Some(&alice())));
        assert_eq!((status, reason.as_str()), (503, "unavailable"), "{path}");
        assert!(!message.contains("10.0.0.7"), "the host's text stays inside: {message}");
    }
    assert!(door.store.calls().is_empty(), "the store was not called");
}

// --- 入口不認得的路徑交還宿主 ---

#[test]
fn a_path_the_door_does_not_know_goes_back_to_the_host() {
    let door = door(one_repo());
    let unknown = [
        get(&alpha("nonsense")),
        get(&alpha("changes/demo/nonsense")),
        // The route the demo server keeps for itself.
        get(&alpha("events")),
        // A known path with a method it does not have.
        request(Method::Post, &alpha("changes/demo/drift")),
        get("/healthz"),
        get("/auth/device"),
        get(&format!("{API}/web/session")),
        get(&format!("{API}/admin/users")),
        get(&format!("{API}/projects/alpha")),
    ];
    for req in unknown {
        assert!(
            door.kit.handle(&req, Some(&alice())).is_none(),
            "{} {} is not the door's path",
            req.method.as_str(),
            req.path
        );
    }
    // A path outside the door needs no identity to be handed back.
    assert!(door.kit.handle(&get("/healthz"), None).is_none());
    assert!(door.store.calls().is_empty(), "the store was not called");
}

// --- 標頭名稱不分大小寫 ---

#[test]
fn header_names_match_in_any_case() {
    let door = door(two_repos());

    let repo_named = get(&alpha("changes"))
        .without("x-speclink-api-version")
        .header("X-Speclink-Api-Version", speclink_protocol::API_VERSION)
        .header("X-SPECLINK-REPO", "mobile");
    let (status, _, message) = error(&answer(&door, &repo_named, Some(&alice())));
    assert_eq!(status, 404, "the version and the repo header were both read: {message}");
    assert!(message.contains("'mobile'"), "{message}");
}

// --- 路徑比對與今天示範 server 的行為相同 ---

/// The pattern and the params (still percent-encoded) `path` matches for
/// `method`, or none.
fn matched(method: Method, path: &str) -> Option<(&'static str, Vec<String>)> {
    match_route(method, path).map(|m| (m.pattern, m.params))
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

#[test]
fn a_path_matches_one_route_with_its_params() {
    assert_eq!(matched(Method::Get, &alpha("changes")), Some(("/changes", strings(&["alpha"]))));
    assert_eq!(matched(Method::Post, &alpha("changes")), Some(("/changes", strings(&["alpha"]))));
    assert_eq!(
        matched(Method::Get, &alpha("changes/demo/drift")),
        Some(("/changes/{name}/drift", strings(&["alpha", "demo"])))
    );
    assert_eq!(
        matched(Method::Post, &alpha("changes/demo/tasks/1.1/done")),
        Some(("/changes/{name}/tasks/{task_id}/done", strings(&["alpha", "demo", "1.1"])))
    );
}

#[test]
fn a_trailing_slash_or_an_empty_segment_matches_nothing() {
    for path in [
        alpha("changes/"),
        alpha("changes/demo/"),
        alpha("changes//drift"),
        alpha("changes/demo/artifacts/"),
        format!("{API}/projects//changes"),
        format!("{API}/projects/alpha/"),
    ] {
        assert_eq!(matched(Method::Get, &path), None, "{path}");
    }
}

#[test]
fn an_encoded_slash_stays_inside_its_segment() {
    assert_eq!(
        matched(Method::Get, &alpha("changes/a%2Fb/drift")),
        Some(("/changes/{name}/drift", strings(&["alpha", "a%2Fb"])))
    );
    assert_eq!(matched(Method::Get, &alpha("changes/a%2Fb%2Fdrift")), Some(("/changes/{name}", strings(&["alpha", "a%2Fb%2Fdrift"]))));
}

#[test]
fn the_rest_of_the_path_segment_takes_every_segment_after_it() {
    assert_eq!(
        matched(Method::Get, &alpha("changes/demo/artifacts/specs/auth")),
        Some(("/changes/{name}/artifacts/{*artifact}", strings(&["alpha", "demo", "specs/auth"])))
    );
    assert_eq!(
        matched(Method::Put, &alpha("changes/demo/artifacts/proposal")),
        Some(("/changes/{name}/artifacts/{*artifact}", strings(&["alpha", "demo", "proposal"])))
    );
    assert_eq!(
        matched(Method::Get, &alpha("changes/demo/instructions/apply")),
        Some(("/changes/{name}/instructions/{*artifact}", strings(&["alpha", "demo", "apply"])))
    );
    assert_eq!(
        matched(Method::Get, &alpha("archived/2026-01-01-demo/artifacts/specs/auth/spec.md")),
        Some((
            "/archived/{dated_name}/artifacts/{*artifact}",
            strings(&["alpha", "2026-01-01-demo", "specs/auth/spec.md"])
        ))
    );
}

#[test]
fn a_fixed_segment_wins_over_a_named_one_without_falling_back() {
    assert_eq!(matched(Method::Get, &alpha("discussions/search")), Some(("/discussions/search", strings(&["alpha"]))));
    // DELETE is not a method of the fixed route: no fall back to {slug}.
    assert_eq!(matched(Method::Delete, &alpha("discussions/search")), None);
    assert_eq!(
        matched(Method::Delete, &alpha("discussions/talk")),
        Some(("/discussions/{slug}", strings(&["alpha", "talk"])))
    );
    assert_eq!(
        matched(Method::Post, &alpha("changes/demo/tasks/move")),
        Some(("/changes/{name}/tasks/move", strings(&["alpha", "demo"])))
    );
}

#[test]
fn head_matches_the_get_routes() {
    assert_eq!(matched(Method::Head, &alpha("changes")), Some(("/changes", strings(&["alpha"]))));
    assert_eq!(matched(Method::Head, &alpha("changes/demo/archive")), None);
}

#[test]
fn the_method_names_are_the_five_the_door_takes() {
    for (name, method) in [
        ("GET", Method::Get),
        ("HEAD", Method::Head),
        ("POST", Method::Post),
        ("PUT", Method::Put),
        ("DELETE", Method::Delete),
    ] {
        assert_eq!(Method::from_name(name), Some(method));
        assert_eq!(method.as_str(), name);
    }
    for other in ["PATCH", "OPTIONS", "get", ""] {
        assert_eq!(Method::from_name(other), None, "{other:?}");
    }
}

// ======================================================================
// The routes (design D4, D5): handshake, polling, identity, scope list,
// login methods, hooks and the two capability switches.
// ======================================================================

use serde_json::{json, Value};
use speclink_host::kit::{AfterCommit, BeforeCommand, Decision, Reader};
use speclink_protocol::auth::{AuthMethodsResponse, BrowserLogin};
use speclink_protocol::events::{EventTransport, TransportKind};
use std::sync::Mutex;

const META: &str = "schema: spec-driven\n";
const OPEN_TASKS: &str = "## 1. Section\n\n- [ ] 1.1 first task\n";
const CONFIG: &str = "schema: spec-driven\ntdd: false\n";

/// Seed `docs` into scope `scope` of the door's store, then forget the calls.
fn seed(door: &Door, scope: &str, docs: &[(&str, &str)]) {
    common::write_in(&door.store.inner, &scope_of(scope), docs);
    door.store.take();
}

/// A store with change `demo` (one open task) and a config, on scope s1.
fn with_demo(door: &Door) {
    seed(
        door,
        "s1",
        &[("changes/demo/.meta.yaml", META), ("changes/demo/tasks.md", OPEN_TASKS), ("config.yaml", CONFIG)],
    );
}

fn content(door: &Door, scope: &str, key: &str) -> Option<String> {
    use speclink_store_port::{DocKey, StorePort};
    door.store.inner.read(&scope_of(scope), &[DocKey::new(key).unwrap()]).unwrap().remove(0).map(|d| d.content)
}

fn send(method: Method, path: &str, body: Value) -> HttpRequest {
    let mut req = request(method, path);
    req.body = serde_json::to_vec(&body).unwrap();
    req
}

fn etag_of(response: &HttpResponse) -> u64 {
    header(response, "etag")
        .unwrap_or_else(|| panic!("an ETag on {}", response.status))
        .trim_matches('"')
        .parse()
        .expect("the ETag is a quoted number")
}

/// A JSON object's keys, sorted.
fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value.as_object().unwrap_or_else(|| panic!("an object: {value}")).keys().cloned().collect();
    keys.sort();
    keys
}

/// What the hooks saw: (command, params) asked before, and (command, event
/// names) watched after.
#[derive(Default)]
struct Seen {
    asked: Mutex<Vec<(String, Value)>>,
    watched: Mutex<Vec<(String, Vec<String>)>>,
}

/// Hooks that record into `seen` and answer the before hook with `decide`.
fn recording(seen: &Arc<Seen>, decide: impl Fn(&BeforeCommand) -> Decision + Send + Sync + 'static) -> Hooks {
    let (before, after) = (seen.clone(), seen.clone());
    Hooks {
        before_command: Some(Box::new(move |info: &BeforeCommand, _: &Reader<'_>| {
            before.asked.lock().unwrap().push((info.command.to_string(), info.params.clone()));
            decide(info)
        })),
        after_commit: Some(Box::new(move |info: &AfterCommit| {
            let events = info.events.iter().map(|e| e.name().to_string()).collect();
            after.watched.lock().unwrap().push((info.command.to_string(), events));
        })),
    }
}

fn deny(command: &'static str, reason: &'static str) -> impl Fn(&BeforeCommand) -> Decision + Send + Sync {
    move |info: &BeforeCommand| match info.command == command {
        true => Decision::Deny { reason: reason.to_string() },
        false => Decision::Allow,
    }
}

fn allow(_: &BeforeCommand) -> Decision {
    Decision::Allow
}

/// Options with project alpha, one repo web on s1, with these switches.
fn switches(can_write: bool, can_write_policy: bool) -> HostKitOptions {
    let mut web = repo("web", "s1");
    web.can_write = can_write;
    web.can_write_policy = can_write_policy;
    scopes(vec![project("alpha", vec![web])])
}

// --- 不用 HTTP 框架完成一次握手與寫入 ---

#[test]
fn a_handshake_a_create_and_a_list_need_no_framework() {
    let door = door(one_repo());
    let me = alice();

    let handshake = answer(&door, &get(&alpha("binding")), Some(&me));
    assert_eq!(handshake.status, 200);
    assert_eq!(header(&handshake, "content-type"), Some("application/json"));
    let body = json(&handshake);
    assert_eq!(keys(&body), ["actor", "apiVersion", "capabilities", "engineVersion", "project", "repo"]);
    assert_eq!(body["actor"], json!({ "id": "u_42", "name": "Alice" }));
    assert_eq!(body["project"], json!({ "id": "prj_alpha", "key": "alpha", "name": "Project alpha" }));
    assert_eq!(body["repo"], json!({ "id": "repo_web", "key": "web", "name": "WEB" }));
    assert_eq!(body["apiVersion"], speclink_protocol::API_VERSION);
    assert!(body["engineVersion"].as_str().is_some_and(|v| !v.is_empty()), "{body}");
    let at_handshake = etag_of(&answer(&door, &get(&alpha("sync-state")), Some(&me)));

    let created = answer(&door, &send(Method::Post, &alpha("changes"), json!({ "name": "demo" })), Some(&me));
    assert_eq!(created.status, 200, "{:?}", String::from_utf8_lossy(&created.body));
    let body = json(&created);
    assert_eq!(body["name"], "demo");
    assert_eq!(body["repo"], "web");
    assert!(body["schema"].is_string(), "{body}");
    assert!(etag_of(&created) > at_handshake, "the create's ETag is past the handshake's version");

    let listed = answer(&door, &get(&alpha("changes")), Some(&me));
    assert_eq!(listed.status, 200);
    let body = json(&listed);
    let names: Vec<&str> = body["changes"].as_array().expect("changes").iter().filter_map(|c| c["name"].as_str()).collect();
    assert_eq!(names, ["demo"]);
    let first = &body["changes"][0];
    assert!(first["completedTasks"].is_u64() && first["totalTasks"].is_u64(), "camelCase counts: {first}");
    assert_eq!(etag_of(&listed), etag_of(&created), "no commit between the two");
}

#[test]
fn an_archive_through_the_door_moves_the_change_and_reports_it() {
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n"),
            ("changes/demo/tasks.md", "- [x] 1.1 done\n"),
            (
                "changes/demo/specs/user-auth/spec.md",
                "## Purpose\n\n本 capability 是測試用的示範能力，涵蓋一個可觀察行為與其成功路徑，專供 HTTP 入口的測試取用。\n\n## ADDED Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n",
            ),
        ],
    );

    let response = answer(&door, &request(Method::Post, &alpha("changes/demo/archive")), Some(&alice()));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert!(body["datedName"].as_str().is_some_and(|name| name.ends_with("-demo")), "{body}");
    assert_eq!(body["specs"][0]["capability"], "user-auth");
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml"), None, "the change left the active changes");
    assert!(content(&door, "s1", "specs/user-auth/spec.md").is_some(), "the delta landed in the specs");
}

// --- 封存端點接受封存旗標（remote-archive-flags） ---

const AUTH_CANON: &str = "# auth Specification\n\n## Purpose\n\nAuth.\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";
const AUTH_CHANGED: &str = "## MODIFIED Requirements\n\n### Requirement: R1\n\nIt SHALL work better.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";
/// Changes a requirement the canonical spec does not have: the merge check refuses.
const AUTH_STALE: &str = "## MODIFIED Requirements\n\n### Requirement: R9\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";

/// A marker after the task number: the structural check refuses the change.
const MISPLACED_MARKER: &str = "- [x] 1.1 [M] try it\n";

/// A scope with the canonical spec auth and change demo, with these tasks
/// and this delta for auth.
fn with_auth_change(door: &Door, tasks: &str, delta: &str) {
    seed(
        door,
        "s1",
        &[
            ("changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-07-01\n"),
            ("changes/demo/tasks.md", tasks),
            ("changes/demo/specs/auth/spec.md", delta),
            ("specs/auth/spec.md", AUTH_CANON),
        ],
    );
}

fn archive_with(door: &Door, query: &str) -> HttpResponse {
    let mut req = request(Method::Post, &alpha("changes/demo/archive"));
    req.query = Some(query.to_string());
    answer(door, &req, Some(&alice()))
}

/// demo is where it was, and the store took no commit.
fn assert_not_archived(door: &Door, tasks: &str) {
    assert!(content(door, "s1", "changes/demo/.meta.yaml").is_some(), "demo is still active");
    assert_eq!(content(door, "s1", "changes/demo/tasks.md").as_deref(), Some(tasks), "the task list is unchanged");
    assert_eq!(content(door, "s1", "specs/auth/spec.md").as_deref(), Some(AUTH_CANON), "the spec is unchanged");
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

/// The text of an archived document of demo, by the dated name the archive answered.
fn archived_content(door: &Door, archived: &HttpResponse, rel: &str) -> String {
    assert_eq!(archived.status, 200, "{:?}", String::from_utf8_lossy(&archived.body));
    assert_eq!(content(door, "s1", "changes/demo/.meta.yaml"), None, "demo left the active changes");
    let dated = json(archived)["datedName"].as_str().expect("the dated name").to_string();
    let key = format!("archive/changes/{dated}/{rel}");
    content(door, "s1", &key).unwrap_or_else(|| panic!("no document at {key}"))
}

#[test]
fn an_archive_with_the_three_flags_does_all_three() {
    // 「三個參數都交給引擎」：這個變更三道檢查都過不了，少一個旗標就封存不了。
    let open_and_misplaced = MISPLACED_MARKER.replace("[x]", "[ ]");
    for two in ["noValidate=true&markTasksComplete=true", "skipSpecs=true&markTasksComplete=true", "skipSpecs=true&noValidate=true"] {
        let door = door(one_repo());
        with_auth_change(&door, &open_and_misplaced, AUTH_STALE);
        assert_ne!(archive_with(&door, two).status, 200, "{two}");
        assert_not_archived(&door, &open_and_misplaced);
    }
    let door = door(one_repo());
    with_auth_change(&door, &open_and_misplaced, AUTH_STALE);

    let response = archive_with(&door, "skipSpecs=true&noValidate=true&markTasksComplete=true");

    assert_eq!(archived_content(&door, &response, "tasks.md"), MISPLACED_MARKER, "every task is checked");
    assert_eq!(json(&response)["specs"], json!([]), "no spec was applied");
    assert_eq!(content(&door, "s1", "specs/auth/spec.md").as_deref(), Some(AUTH_CANON), "the spec is unchanged");
    assert_eq!(door.store.calls().commits.len(), 1, "the check marks and the move are one commit");
}

#[test]
fn each_archive_flag_lifts_its_own_check_and_no_other() {
    const DONE: &str = "- [x] 1.1 done\n";
    // (the tasks, the delta, the one flag that lets this change through)
    let cases = [
        (DONE, AUTH_STALE, "skipSpecs"),
        (MISPLACED_MARKER, AUTH_CHANGED, "noValidate"),
        (OPEN_TASKS, AUTH_CHANGED, "markTasksComplete"),
    ];
    for (tasks, delta, lifts) in cases {
        for flag in ["skipSpecs", "noValidate", "markTasksComplete"] {
            let door = door(one_repo());
            with_auth_change(&door, tasks, delta);

            let response = archive_with(&door, &format!("{flag}=true"));

            if flag != lifts {
                assert_ne!(response.status, 200, "{flag} does not lift the check of {lifts}");
                assert_not_archived(&door, tasks);
                continue;
            }
            assert!(!archived_content(&door, &response, "tasks.md").contains("[ ]"), "{flag}");
            let applied = content(&door, "s1", "specs/auth/spec.md").unwrap() != AUTH_CANON;
            assert_eq!(applied, flag != "skipSpecs", "only skipSpecs leaves the spec alone: {flag}");
        }
    }
}

#[test]
fn an_absent_or_false_archive_flag_is_the_archive_as_it_was() {
    // 「缺席讀作 false」
    for query in ["", "markTasksComplete=false", "skipSpecs=false&noValidate=false&markTasksComplete=false"] {
        let door = door(one_repo());
        with_auth_change(&door, OPEN_TASKS, AUTH_CHANGED);

        let (status, reason, message) = error(&archive_with(&door, query));

        assert_eq!((status, reason.as_str()), (409, "refused"), "{query}");
        assert!(message.starts_with("change 'demo' has 0/1 tasks complete — archive refuses"), "{message}");
        assert_not_archived(&door, OPEN_TASKS);
    }
}

#[test]
fn an_archive_flag_that_is_not_a_boolean_is_400_and_archives_nothing() {
    // 「值不是布林」
    for flag in ["skipSpecs", "noValidate", "markTasksComplete"] {
        for value in ["maybe", "1", "TRUE", ""] {
            let door = door(one_repo());
            with_auth_change(&door, "- [x] 1.1 done\n", AUTH_CHANGED);
            let (status, reason, _) = error(&archive_with(&door, &format!("{flag}={value}")));
            assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{flag}={value}");
            assert_not_archived(&door, "- [x] 1.1 done\n");
        }
    }
}

#[test]
fn the_before_hook_sees_the_archive_flags_the_request_has() {
    // 「掛鉤收到旗標」；每個旗標各自對到自己的鍵。
    let all = ["skipSpecs", "noValidate", "markTasksComplete", "carryReview", "carryVerify"];
    for on in all {
        let seen = Arc::new(Seen::default());
        let door = door_with(one_repo(), recording(&seen, deny("archive", "封存要套用規格")));
        with_auth_change(&door, OPEN_TASKS, AUTH_CHANGED);

        let (status, reason, message) = error(&archive_with(&door, &format!("{on}=true")));

        assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "封存要套用規格"));
        assert_not_archived(&door, OPEN_TASKS);
        let asked = seen.asked.lock().unwrap().clone();
        assert_eq!(asked.len(), 1, "asked once: {asked:?}");
        assert_eq!(asked[0].0, "archive");
        for flag in all {
            assert_eq!(asked[0].1[flag], flag == on, "{flag} of {}", asked[0].1);
        }
    }
}

#[test]
fn a_refused_archive_that_marks_the_tasks_leaves_them_open() {
    // 「封存被拒絕時任務不會被勾選」
    let door = door(one_repo());
    with_auth_change(&door, OPEN_TASKS, AUTH_STALE);

    let (status, reason, message) = error(&archive_with(&door, "markTasksComplete=true"));

    assert_eq!((status, reason.as_str()), (409, "refused"), "{message}");
    assert_not_archived(&door, OPEN_TASKS);
}

#[test]
fn a_change_whose_documents_cannot_be_archived_is_refused_with_the_reason() {
    // 「文件不合格的拒絕也是 409」：訊息是引擎的原文，用戶端才印得出原因。
    let empty_delta = "## MODIFIED Requirements\n";
    let cases = [
        (MISPLACED_MARKER, AUTH_CHANGED, "", "Validation failed:\n"),
        ("- [x] 1.1 done\n", empty_delta, "", "Validation failed:\n"),
        ("- [x] 1.1 done\n", empty_delta, "noValidate=true", "Failed to parse delta spec: "),
    ];
    for (tasks, delta, query, starts) in cases {
        let door = door(one_repo());
        with_auth_change(&door, tasks, delta);

        let (status, reason, message) = error(&archive_with(&door, query));

        assert_eq!((status, reason.as_str()), (409, "refused"), "{message}");
        assert!(message.starts_with(starts), "{message}");
        assert_not_archived(&door, tasks);
    }

    // A change of the same name that was archived today already. Tomorrow's
    // name is taken too, for a midnight between here and the archive.
    let door = door(one_repo());
    for days in [0, 1] {
        let date = (chrono::Local::now() + chrono::Duration::days(days)).format("%Y-%m-%d");
        seed(&door, "s1", &[(&format!("archive/changes/{date}-demo/.meta.yaml"), META)]);
    }
    with_auth_change(&door, "- [x] 1.1 done\n", AUTH_CHANGED);
    let (status, reason, message) = error(&archive_with(&door, ""));
    assert_eq!((status, reason.as_str()), (409, "refused"), "{message}");
    assert!(message.starts_with("Archived change '") && message.ends_with("-demo' already exists"), "{message}");
    assert_not_archived(&door, "- [x] 1.1 done\n");
}

#[test]
fn the_archive_flags_give_a_caller_no_way_around_the_other_answers() {
    const ALL: &str = "skipSpecs=true&noValidate=true&markTasksComplete=true";
    let reader = door(switches(false, false));
    with_auth_change(&reader, OPEN_TASKS, AUTH_CHANGED);
    let (status, reason, _) = error(&archive_with(&reader, ALL));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_not_archived(&reader, OPEN_TASKS);

    // An open ticket has flags of its own: these three do not carry it along.
    let ticketed = door(one_repo());
    with_auth_change(&ticketed, OPEN_TASKS, AUTH_CHANGED);
    seed(&ticketed, "s1", &[("changes/demo/review.md", "# Review: demo\n")]);
    let (status, reason, message) = error(&archive_with(&ticketed, ALL));
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("--carry-review"), "{message}");
    assert_not_archived(&ticketed, OPEN_TASKS);

    let empty = door(one_repo());
    let (status, reason, _) = error(&archive_with(&empty, ALL));
    assert_eq!((status, reason.as_str()), (404, "not_found"));

    let mut req = request(Method::Post, &alpha("changes/demo/archive"));
    req.query = Some(ALL.to_string());
    assert_eq!(error(&answer(&empty, &req, None)).0, 401);
}

#[test]
fn head_answers_like_get_without_a_body() {
    let door = door(one_repo());
    with_demo(&door);
    let got = answer(&door, &get(&alpha("changes")), Some(&alice()));
    let head = answer(&door, &request(Method::Head, &alpha("changes")), Some(&alice()));
    assert_eq!(head.status, got.status);
    assert_eq!(header(&head, "etag"), header(&got, "etag"));
    assert!(head.body.is_empty());
}

#[test]
fn a_body_that_is_not_json_is_400_and_nothing_is_committed() {
    let door = door(one_repo());
    let mut req = request(Method::Post, &alpha("changes"));
    req.body = b"{name: demo".to_vec();

    let (status, reason, _) = error(&answer(&door, &req, Some(&alice())));

    assert_eq!((status, reason.as_str()), (400, "invalid_argument"));
    assert!(door.store.calls().commits.is_empty(), "no commit");

    let missing = answer(&door, &send(Method::Post, &alpha("changes"), json!({ "description": "x" })), Some(&alice()));
    assert_eq!(error(&missing).0, 400, "a missing field is the same 400");
}

#[test]
fn a_path_param_reaches_the_command_decoded() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, |_| Decision::Deny { reason: "no".into() }));

    answer(&door, &request(Method::Post, &alpha("changes/a%20b/claim")), Some(&alice()));

    let asked = seen.asked.lock().unwrap().clone();
    assert_eq!(asked, vec![("claim".to_string(), json!({ "name": "a b" }))]);
}

// --- 掛鉤經入口照樣生效 ---

#[test]
fn a_hook_refusal_through_the_door_is_409_with_the_hosts_reason() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("archive", "程式碼還沒合併")));
    with_demo(&door);

    let response = answer(&door, &request(Method::Post, &alpha("changes/demo/archive")), Some(&alice()));

    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(message, "程式碼還沒合併");
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml").as_deref(), Some(META), "the change is still active");
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_hook_reads_through_the_door_and_refuses_the_archive() {
    // 「HTTP 入口進來的呼叫也拿得到讀取器」
    let hooks = Hooks {
        before_command: Some(Box::new(|info: &BeforeCommand, reader: &Reader<'_>| {
            if info.command != "archive" {
                return Decision::Allow;
            }
            match common::shown(reader, "demo").expect("demo is shown").landed {
                Some(_) => Decision::Allow,
                None => Decision::Deny { reason: "程式碼還沒落地".to_string() },
            }
        })),
        after_commit: None,
    };
    let door = door_with(one_repo(), hooks);
    with_demo(&door);

    let response = answer(&door, &request(Method::Post, &alpha("changes/demo/archive")), Some(&alice()));

    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(message, "程式碼還沒落地");
    assert!(door.store.calls().commits.is_empty(), "no commit");
    assert!(!door.store.calls().reads.is_empty(), "the hook's own read reached the store");
}

#[test]
fn a_board_order_write_goes_through_the_hooks() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("put-board-order", "看板凍結中")));
    with_demo(&door);
    let revision = etag_of(&answer(&door, &get(&alpha("board-order")), Some(&alice())));
    // The read asked as get-board-order; only the write is looked at here.
    seen.asked.lock().unwrap().clear();

    let put = send(Method::Put, &alpha("board-order"), json!({ "content": "{\"changes\":{}}" }))
        .header("if-match", &format!("\"{revision}\""));
    let (status, reason, message) = error(&answer(&door, &put, Some(&alice())));

    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "看板凍結中"));
    assert_eq!(content(&door, "s1", "board/order"), None, "the board order is unchanged");
    assert_eq!(seen.asked.lock().unwrap().clone(), vec![("put-board-order".to_string(), json!({}))]);
    assert!(seen.watched.lock().unwrap().is_empty());

    // Allowed, the write lands and the after hook watches it.
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    let put = send(Method::Put, &alpha("board-order"), json!({ "content": "{\"changes\":{}}" })).header("if-match", "\"0\"");
    let response = answer(&door, &put, Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response)["revision"], etag_of(&response));
    assert_eq!(
        seen.watched.lock().unwrap().clone(),
        vec![("put-board-order".to_string(), vec!["board-order-updated".to_string()])]
    );
}

#[test]
fn the_after_hook_watches_a_commit_through_the_door() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_demo(&door);

    let response = answer(&door, &send(Method::Post, &alpha("changes/demo/tasks/1/done"), json!({})), Some(&alice()));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response)["alreadyDone"], false);
    assert_eq!(
        seen.watched.lock().unwrap().clone(),
        vec![("task-done".to_string(), vec!["task-completed".to_string()])]
    );
}

// --- 能力開關的把關 ---

#[test]
fn without_write_a_write_is_403_and_a_read_and_a_context_snapshot_still_work() {
    let door = door(switches(false, false));
    with_demo(&door);

    let (status, reason, message) =
        error(&answer(&door, &send(Method::Post, &alpha("changes"), json!({ "name": "other" })), Some(&alice())));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(message, "your role in project 'alpha' is reader; this action needs the editor role");
    assert!(door.store.calls().commits.is_empty(), "no commit");

    assert_eq!(answer(&door, &get(&alpha("changes")), Some(&alice())).status, 200);
    let snapshot = answer(&door, &send(Method::Post, &alpha("context"), json!({})), Some(&alice()));
    assert_eq!(snapshot.status, 200, "{:?}", String::from_utf8_lossy(&snapshot.body));
    assert!(json(&snapshot)["snapshotId"].is_string());
}

#[test]
fn without_policy_write_a_policy_key_change_is_403_and_a_context_change_lands() {
    let door = door(switches(true, false));
    with_demo(&door);
    let revision = json(&answer(&door, &get(&alpha("config")), Some(&alice())))["revision"].as_u64().unwrap();

    let tdd = send(
        Method::Put,
        &alpha("config"),
        json!({ "content": "schema: spec-driven\ntdd: true\n", "expectedRevision": revision }),
    );
    let (status, reason, _) = error(&answer(&door, &tdd, Some(&alice())));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some(CONFIG), "the config is unchanged");

    let context = send(
        Method::Put,
        &alpha("config"),
        json!({ "content": "schema: spec-driven\ntdd: false\ncontext: our stack\n", "expectedRevision": revision }),
    );
    let response = answer(&door, &context, Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert!(json(&response)["revision"].as_u64().unwrap() > revision);
}

#[test]
fn without_policy_write_a_conversation_change_is_403() {
    // conversation is a policy key like the other five: the same refusal, the config unchanged.
    let door = door(switches(true, false));
    with_demo(&door);
    let revision = json(&answer(&door, &get(&alpha("config")), Some(&alice())))["revision"].as_u64().unwrap();
    let conversation = send(
        Method::Put,
        &alpha("config"),
        json!({ "content": format!("{CONFIG}conversation: technical\n"), "expectedRevision": revision }),
    );
    let (status, reason, _) = error(&answer(&door, &conversation, Some(&alice())));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some(CONFIG), "the config is unchanged");
}

#[test]
fn the_handshake_declares_what_the_switches_allow() {
    let caps = |options| {
        let door = door(options);
        json(&answer(&door, &get(&alpha("binding")), Some(&alice())))["capabilities"].clone()
    };

    let reader = caps(switches(false, true));
    for field in ["policyWrite", "deleteChange", "moveTask"] {
        assert_eq!(reader[field], false, "{field}: {reader}");
    }
    for field in ["archiveFlags", "contextSnapshots", "stampCarry", "validate", "analyze"] {
        assert_eq!(reader[field], true, "{field}: {reader}");
    }

    let writer = caps(switches(true, false));
    assert_eq!((writer["policyWrite"].clone(), writer["deleteChange"].clone()), (json!(false), json!(true)));

    let editor = caps(switches(true, true));
    assert_eq!(keys(&editor), [
        "analyze", "archiveFlags", "authentication", "contextSnapshots", "deleteChange", "events", "fields", "moveTask",
        "policyWrite", "skills", "stampCarry", "validate"
    ]);
    assert_eq!(editor["policyWrite"], true);
}

// --- 握手、輪詢與範圍清單 ---

#[test]
fn by_default_the_handshake_declares_polling_only() {
    let door = door(one_repo());
    let events = &json(&answer(&door, &get(&alpha("binding")), Some(&alice())))["capabilities"]["events"];
    assert_eq!(events["transports"], json!([]));
    assert_eq!(events["polling"], json!({ "url": "/sync-state", "etag": true }));
}

#[test]
fn a_push_stream_the_host_declares_is_in_the_handshake() {
    let mut options = one_repo();
    options.push_transports =
        vec![EventTransport { kind: TransportKind::Sse, url: "https://host.example/events".into(), resume: true }];
    let door = door(options);
    let events = &json(&answer(&door, &get(&alpha("binding")), Some(&alice())))["capabilities"]["events"];
    assert_eq!(events["transports"], json!([{ "type": "sse", "url": "https://host.example/events", "resume": true }]));
    assert_eq!(events["polling"]["url"], "/sync-state");
}

#[test]
fn polling_an_unchanged_scope_is_304_and_reads_no_document() {
    let door = door(one_repo());
    with_demo(&door);
    let tag = header(&answer(&door, &get(&alpha("changes")), Some(&alice())), "etag").unwrap().to_string();
    door.store.take();

    let poll = answer(&door, &get(&alpha("sync-state")).header("if-none-match", &tag), Some(&alice()));

    assert_eq!(poll.status, 304);
    assert_eq!(header(&poll, "etag"), Some(tag.as_str()));
    assert!(poll.body.is_empty());
    assert!(door.store.calls().reads.is_empty(), "no document was read: {:?}", door.store.calls().reads);
}

#[test]
fn polling_after_a_commit_is_200_with_the_new_etag() {
    let door = door(one_repo());
    with_demo(&door);
    let old = header(&answer(&door, &get(&alpha("changes")), Some(&alice())), "etag").unwrap().to_string();
    answer(&door, &send(Method::Post, &alpha("changes"), json!({ "name": "next" })), Some(&alice()));

    let poll = answer(&door, &get(&alpha("sync-state")).header("if-none-match", &old), Some(&alice()));

    assert_eq!(poll.status, 200);
    assert_ne!(header(&poll, "etag"), Some(old.as_str()));
    assert_eq!(json(&poll), json!({}));
}

#[test]
fn the_scope_list_has_the_projects_and_repos_without_scope_ids_or_switches() {
    let door = door(two_repos());

    let response = answer(&door, &get(&format!("{API}/scopes")), Some(&alice()));

    assert_eq!(response.status, 200);
    assert_eq!(
        json(&response),
        json!({ "projects": [{
            "id": "prj_alpha", "key": "alpha", "name": "Project alpha",
            "repos": [
                { "id": "repo_web", "key": "web", "name": "WEB" },
                { "id": "repo_api", "key": "api", "name": "API" },
            ],
        }] })
    );
}

#[test]
fn the_project_whoami_names_the_identity_and_the_projects_repos() {
    let door = door(two_repos());

    let response = answer(&door, &get(&alpha("whoami")).header("x-speclink-repo", "api"), Some(&alice()));

    assert_eq!(response.status, 200);
    assert_eq!(
        json(&response),
        json!({
            "user": { "name": "Alice", "handle": "u_42" },
            "repos": [{ "name": "web", "gitUrl": "" }, { "name": "api", "gitUrl": "" }],
        })
    );
}

// --- 專案底下的身分查詢不選 repo ---

fn both_repos() -> serde_json::Value {
    json!({
        "user": { "name": "Alice", "handle": "u_42" },
        "repos": [{ "name": "web", "gitUrl": "" }, { "name": "api", "gitUrl": "" }],
    })
}

#[test]
fn the_project_whoami_of_several_repos_needs_no_named_repo_and_has_no_etag() {
    let door = door(two_repos());

    let response = answer(&door, &get(&alpha("whoami")), Some(&alice()));

    assert_eq!(response.status, 200);
    assert_eq!(json(&response), both_repos());
    assert_eq!(header(&response, "etag"), None, "the answer comes from no scope, so it has no version");
    assert!(door.store.calls().is_empty(), "no scope was read: {:?}", door.store.calls());

    // The same request for another route is still refused, and says both ways to name a repo.
    let (status, reason, message) = error(&answer(&door, &get(&alpha("changes")), Some(&alice())));
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("X-Speclink-Repo") && message.contains("remote.repo"), "{message}");
}

#[test]
fn the_project_whoami_does_not_look_at_the_named_repo() {
    let door = door(two_repos());
    let named = |tail: &str| get(&alpha(tail)).header("x-speclink-repo", "nope");

    let response = answer(&door, &named("whoami"), Some(&alice()));

    assert_eq!(response.status, 200);
    assert_eq!(json(&response), both_repos());
    assert_eq!(header(&response, "etag"), None);

    let (status, reason, _) = error(&answer(&door, &named("changes"), Some(&alice())));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
}

#[test]
fn the_project_whoami_still_checks_the_identity_the_project_and_the_version() {
    let door = door(two_repos());

    let (status, reason, _) = error(&answer(&door, &get(&alpha("whoami")), None));
    assert_eq!((status, reason.as_str()), (401, "permission_denied"));

    let (status, reason, message) = error(&answer(&door, &get(&format!("{API}/projects/beta/whoami")), Some(&alice())));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert_eq!(message, "project 'beta' not found");

    let wrong = get(&alpha("whoami")).header("x-speclink-api-version", "0");
    let (status, reason, _) = error(&answer(&door, &wrong, Some(&alice())));
    assert_eq!((status, reason.as_str()), (409, "refused"));
}

#[test]
fn the_api_root_whoami_names_the_identity_and_needs_no_project_or_version() {
    // A user in no project: the scope function lists nothing.
    let door = door(scopes(Vec::new()));
    let req = get(&format!("{API}/whoami")).without("x-speclink-api-version");

    let response = answer(&door, &req, Some(&alice()));

    assert_eq!(response.status, 200);
    assert_eq!(json(&response), json!({ "user": { "name": "Alice", "handle": "u_42" } }));
}

// --- 登入方式由宿主宣告 ---

#[test]
fn declared_login_methods_are_answered_without_an_identity_or_a_version() {
    let mut options = one_repo();
    options.auth_methods = Some(AuthMethodsResponse {
        methods: vec!["browser".into(), "token".into()],
        browser: Some(BrowserLogin {
            issuer: "https://id.example.com".into(),
            client_id: "speclink".into(),
            scopes: Vec::new(),
        }),
    });
    let door = door(options);
    let req = get(&format!("{API}/auth-methods")).without("x-speclink-api-version");

    let response = answer(&door, &req, None);

    assert_eq!(response.status, 200);
    let body = json(&response);
    assert_eq!(body["methods"], json!(["browser", "token"]));
    assert_eq!(body["browser"]["issuer"], "https://id.example.com");
    assert_eq!(body["browser"]["clientId"], "speclink");
}

#[test]
fn without_a_declaration_auth_methods_is_404() {
    let door = door(one_repo());
    let (status, reason, _) = error(&answer(&door, &get(&format!("{API}/auth-methods")), None));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
}

// ======================================================================
// 每個引擎命令都有線上的歸屬 (design D6). Run with the `coverage` filter.
// ======================================================================

use common::every_command;
use speclink_core::command::Command;
use speclink_host::http::{routes, wire_coverage, WireCoverage};

/// A request to `pattern` that gets as far as the route's handler: the
/// params filled in, a body of the route's shape, and the headers it needs.
fn sample_request(method: Method, pattern: &str) -> HttpRequest {
    let path = pattern
        .replace("{name}", "demo")
        .replace("{task_id}", "1")
        .replace("{slug}", "talk")
        .replace("{capability}", "auth")
        .replace("{dated_name}", "2026-01-01-demo")
        .replace("{*artifact}", "proposal");
    let body = match (method, pattern) {
        (Method::Post, "/changes") => json!({ "name": "demo" }),
        (Method::Post, "/changes/{name}/tasks/move") => json!({ "from": 1, "to": 2 }),
        (Method::Put, "/changes/{name}/artifacts/{*artifact}") => json!({ "content": "## Why\n" }),
        (Method::Post, "/changes/{name}/review/rounds" | "/changes/{name}/verify/rounds") => json!({ "content": "x" }),
        (Method::Post, "/changes/{name}/review/stamp" | "/changes/{name}/verify/stamp") => json!({ "scope": [] }),
        (Method::Post, "/changes/{name}/stamps/carry") => json!({ "headCommit": "0123456789ab", "stations": [] }),
        (Method::Post, "/changes/{name}/depends") => json!({ "on": ["base"] }),
        (Method::Post, "/changes/{name}/schema") => json!({ "schema": "spec-driven" }),
        (Method::Post, "/changes/{name}/rank") => json!({ "anchor": "base", "position": "before" }),
        (Method::Post, "/changes/{name}/landed") => json!({ "commit": "0123456789ab" }),
        (Method::Post, "/discussions") => json!({ "topic": "Talk" }),
        (Method::Post, "/discussions/{slug}/link" | "/discussions/{slug}/seal") => json!({ "change": "demo" }),
        (Method::Put, "/discussions/{slug}/context") => json!({ "content": "x" }),
        (Method::Put, "/changes/{name}/fields" | "/discussions/{slug}/fields") => json!({ "set": { "ticket": "PROJ-1" } }),
        (Method::Post, "/discussions/{slug}/rounds") => json!({ "mode": "round", "content": "x" }),
        (Method::Post, "/discussions/{slug}/conclude") => json!({ "content": "x" }),
        (Method::Post, "/discussions/{slug}/set-cut") => json!({ "cut": "cut 1", "changes": ["demo"] }),
        (Method::Post, "/discussions/{slug}/promote") => json!({}),
        (Method::Put, "/config") => json!({ "content": "schema: spec-driven\ntdd: true\n", "expectedRevision": 0 }),
        (Method::Put, "/board-order") => json!({ "content": "{}" }),
        (Method::Put, "/language") => json!({ "content": "# Language\n" }),
        (Method::Post, _) => json!({}),
        _ => Value::Null,
    };
    let mut req = request(method, &format!("{API}/projects/alpha{path}"));
    if !body.is_null() {
        req.body = serde_json::to_vec(&body).unwrap();
    }
    req.header("if-match", "0")
}

/// The command names the hook was asked about for one request to `route`.
fn asked_by(method: Method, pattern: &str) -> Vec<String> {
    asked_with(sample_request(method, pattern))
}

/// The command names the hook was asked about for `req`.
fn asked_with(req: HttpRequest) -> Vec<String> {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, |_| Decision::Deny { reason: "watching".into() }));
    answer(&door, &req, Some(&alice()));
    let asked = seen.asked.lock().unwrap().iter().map(|(command, _)| command.clone()).collect();
    asked
}

/// The sample request that runs `cmd` on its route: the route's sample, with
/// the query that picks the command where one route runs two.
fn request_for(cmd: &Command, method: Method, pattern: &str) -> HttpRequest {
    let mut req = sample_request(method, pattern);
    if matches!(cmd, Command::PlanStrict) {
        req.query = Some("strictOverlap=true".to_string());
    }
    req
}

#[test]
fn coverage_answers_every_command_with_a_route_or_a_reason() {
    for cmd in every_command() {
        match wire_coverage(&cmd) {
            WireCoverage::Route { .. } => {}
            WireCoverage::NotOnWire { reason } => assert!(!reason.trim().is_empty(), "{}: an empty reason", cmd.name()),
        }
    }
}

#[test]
fn coverage_routes_are_in_the_table_and_run_their_command() {
    let table: Vec<(Method, &str)> = routes().collect();
    for cmd in every_command() {
        let WireCoverage::Route { method, pattern } = wire_coverage(&cmd) else {
            continue;
        };
        assert!(table.contains(&(method, pattern)), "{}: {} {pattern} is not a route", cmd.name(), method.as_str());
        let asked = asked_with(request_for(&cmd, method, pattern));
        assert_eq!(asked, [cmd.name()], "{} {pattern} runs {}", method.as_str(), cmd.name());
    }
}

/// The reads the door answers from the store itself that ask the before
/// hook by an Engine command's name and params, and do not run it (spec
/// host-kit「入口的文件讀取先問執行前掛鉤」). The command's place on the
/// wire is not one of them.
const ASKED_AS_A_COMMAND: [&str; 7] = [
    "/changes/{name}/stamps",
    "/config",
    "/specs/{capability}/document",
    "/archived/{name}",
    "/archived/{dated_name}/artifacts/{*artifact}",
    "/archived",
    "/archived/{dated_name}/capabilities",
];

#[test]
fn coverage_points_at_every_route_that_runs_a_command() {
    let commands = every_command();
    let names: Vec<&str> = commands.iter().map(Command::name).collect();
    let pointed: Vec<(Method, &str)> = commands
        .iter()
        .filter_map(|cmd| match wire_coverage(cmd) {
            WireCoverage::Route { method, pattern } => Some((method, pattern)),
            WireCoverage::NotOnWire { .. } => None,
        })
        .collect();
    let mut running = 0;
    for (method, pattern) in routes() {
        if method == Method::Get && ASKED_AS_A_COMMAND.contains(&pattern) {
            continue;
        }
        let asked = asked_by(method, pattern);
        if asked.iter().any(|name| names.contains(&name.as_str())) {
            running += 1;
            assert!(pointed.contains(&(method, pattern)), "no command points at {} {pattern}", method.as_str());
        }
    }
    assert!(running >= 40, "the sample requests reach the commands: {running}");
}

#[test]
fn coverage_puts_create_change_on_the_post_of_changes() {
    let create = Command::NewChange {
        name: "demo".into(),
        description: None,
        schema: None,
        agent: None,
        from_discussion: None,
        last: false,
        fields: Default::default(),
    };
    assert_eq!(wire_coverage(&create), WireCoverage::Route { method: Method::Post, pattern: "/changes" });
}

// --- 顯示用名稱只用在入口回給用戶端的名稱 ---

#[test]
fn a_shown_name_is_what_the_door_shows_and_the_display_name_is_what_it_stamps() {
    let door = door(one_repo());
    let bob = Identity::new("u_7", "Bob <bob@example.com>").unwrap().shown_as("Bob").unwrap();

    let handshake = json(&answer(&door, &get(&alpha("binding")), Some(&bob)));
    assert_eq!(handshake["actor"], json!({ "id": "u_7", "name": "Bob" }));
    let whoami = json(&answer(&door, &get(&alpha("whoami")), Some(&bob)));
    assert_eq!(whoami["user"], json!({ "name": "Bob", "handle": "u_7" }));
    let root = json(&answer(&door, &get(&format!("{API}/whoami")), Some(&bob)));
    assert_eq!(root["user"], json!({ "name": "Bob", "handle": "u_7" }));

    answer(&door, &send(Method::Post, &alpha("changes"), json!({ "name": "demo" })), Some(&bob));
    let meta = content(&door, "s1", "changes/demo/.meta.yaml").expect("the change's meta");
    assert!(meta.contains("created_by: Bob <bob@example.com>"), "{meta}");
    let commits = door.store.calls().commits;
    assert_eq!(commits[0].actor().display_name(), "Bob <bob@example.com>");
}

#[test]
fn a_blank_shown_name_is_refused() {
    for blank in ["", "  "] {
        let err = Identity::new("u_7", "Bob").unwrap().shown_as(blank).unwrap_err();
        assert_eq!(err.field(), "shown name");
    }
}

// ======================================================================
// 稽核 (task 6.1): the sharp edges of the door, route by route.
// ======================================================================

use speclink_store_port::{Commit, DocKey, Document, KeyPrefix, Listing, PortError, StorePort, Version as PortVersion};

#[test]
fn audit_without_an_identity_every_route_is_401_and_nothing_is_read() {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let options = HostKitOptions {
        scopes: Some(Box::new(move |_: &Identity| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(vec![project("alpha", vec![repo("web", "s1")])])
        })),
        ..Default::default()
    };
    let door = door(options);
    for (method, pattern) in routes() {
        let response = answer(&door, &sample_request(method, pattern), None);
        assert_eq!(response.status, 401, "{} {pattern}", method.as_str());
    }
    assert!(door.store.calls().is_empty(), "the store was not called");
    assert_eq!(asked.load(Ordering::SeqCst), 0, "the scope function was not asked");
}

#[test]
fn audit_a_request_cannot_name_a_scope_itself() {
    let door = door(two_repos());
    // A scope id where a repo key belongs is no repo of the project.
    for named in ["s1", "s2", "alpha/web"] {
        let (status, _, _) = error(&answer(&door, &get(&alpha("changes")).header("x-speclink-repo", named), Some(&alice())));
        assert_eq!(status, 404, "{named}");
    }
    assert!(door.store.calls().is_empty(), "no scope was reached");
}

#[test]
fn audit_names_from_the_url_reach_no_other_kind_of_document() {
    let door = door(one_repo());
    with_demo(&door);
    seed(&door, "s1", &[("discussions/secret.md", "# SECRET-TALK\n"), ("specs/auth/spec.md", "# Auth\n")]);
    let before = door.store.inner.list(&scope_of("s1"), &KeyPrefix::new("").unwrap()).unwrap();

    let crafted = [
        "changes/..%2Fdiscussions%2Fsecret.md/evidence",
        "changes/..%2F..%2Fconfig.yaml/evidence",
        "changes/demo/artifacts/..%2F..%2Fdiscussions%2Fsecret.md",
        "changes/demo/artifacts/specs%2F..%2F..%2F..%2Fdiscussions%2Fsecret",
        "changes/demo/artifacts/specs/..%2F..%2F..%2Fdiscussions%2Fsecret",
        "changes/%2E%2E/artifacts/proposal",
        "specs/..%2F..%2Fdiscussions%2Fsecret.md/document",
        "specs/auth%2F..%2F..%2Fdiscussions%2Fsecret/document",
        "archived/..%2F..%2Fdiscussions/artifacts/secret.md",
        "archived/x/artifacts/..%2F..%2F..%2Fdiscussions%2Fsecret.md",
        "archived/..%2Fdiscussions/capabilities",
        "changes/..%2Fdiscussions%2Fsecret.md",
    ];
    for tail in crafted {
        let response = answer(&door, &get(&alpha(tail)), Some(&alice()));
        let body = String::from_utf8_lossy(&response.body);
        assert!(!body.contains("SECRET-TALK"), "GET {tail} read the discussion: {body}");
    }
    let writes = [
        send(Method::Put, &alpha("changes/..%2Fdiscussions/artifacts/proposal"), json!({ "content": "## Why\n" })),
        send(Method::Put, &alpha("changes/demo/artifacts/specs%2F..%2F..%2Fconfig"), json!({ "content": "x" })),
        send(Method::Put, &alpha("changes/demo/artifacts/..%2F..%2Fconfig.yaml"), json!({ "content": "x" })),
        send(Method::Post, &alpha("changes/..%2F..%2Fconfig.yaml/tasks/1/done"), json!({})),
        send(Method::Delete, &alpha("discussions/..%2Fsecret"), json!(null)),
        send(Method::Delete, &alpha("changes/..%2Fdiscussions%2Fsecret.md"), json!(null)),
    ];
    for req in writes {
        let req = req.header("if-match", "0");
        let response = answer(&door, &req, Some(&alice()));
        assert!(response.status >= 400, "{} {} wrote: {}", req.method.as_str(), req.path, response.status);
    }
    let after = door.store.inner.list(&scope_of("s1"), &KeyPrefix::new("").unwrap()).unwrap();
    assert_eq!(after.entries, before.entries, "no document was written or removed");
}

#[test]
fn audit_every_route_that_writes_needs_can_write_and_no_read_commits() {
    let door = door(switches(false, false));
    with_demo(&door);
    for (method, pattern) in routes() {
        let response = answer(&door, &sample_request(method, pattern), Some(&alice()));
        // The export only reads, and hands out the whole scope: it needs
        // the write switch too.
        let needs_write = match method {
            Method::Get | Method::Head => pattern == "/export",
            _ => !matches!(pattern, "/context" | "/skills"),
        };
        if needs_write {
            assert_eq!(response.status, 403, "{} {pattern}", method.as_str());
        } else {
            assert_ne!(response.status, 403, "{} {pattern} only reads", method.as_str());
        }
    }
    assert!(door.store.calls().commits.is_empty(), "no route committed: {:?}", door.store.calls().commits);
}

#[test]
fn audit_a_refused_hook_leaves_no_commit_on_any_route() {
    let door = door_with(one_repo(), recording(&Arc::new(Seen::default()), |_| Decision::Deny { reason: "no".into() }));
    with_demo(&door);
    for (method, pattern) in routes() {
        answer(&door, &sample_request(method, pattern), Some(&alice()));
    }
    assert!(door.store.calls().commits.is_empty(), "nothing was committed: {:?}", door.store.calls().commits);
}

#[test]
fn audit_the_door_reads_no_authorization_header() {
    let door = door(one_repo());
    let with_token = get(&alpha("changes")).header("authorization", "Bearer spk_pat_anything");
    assert_eq!(answer(&door, &with_token, None).status, 401, "a token is not an identity");
    let garbage = get(&alpha("changes")).header("authorization", "garbage");
    assert_eq!(answer(&door, &garbage, Some(&alice())).status, 200, "the host's identity decides");
}

/// A store whose every call fails the way a host's database driver would
/// report it.
struct Failing(PortError);

impl StorePort for Failing {
    fn list(&self, _: &ScopeId, _: &KeyPrefix) -> Result<Listing, PortError> {
        Err(self.0.clone())
    }
    fn read(&self, _: &ScopeId, _: &[DocKey]) -> Result<Vec<Option<Document>>, PortError> {
        Err(self.0.clone())
    }
    fn commit(&self, _: &ScopeId, _: &Commit) -> Result<PortVersion, PortError> {
        Err(self.0.clone())
    }
}

#[test]
fn audit_a_store_failure_names_no_host_detail() {
    let detail = "connect ECONNREFUSED 10.0.0.7:5432 (/var/lib/host/db.sock)";
    for (failure, status) in [
        (PortError::Backend { message: detail.to_string() }, 500),
        (PortError::Unavailable { message: detail.to_string() }, 503),
    ] {
        let kit = HostKit::with_options(Arc::new(Failing(failure)), Hooks::default(), one_repo()).unwrap();
        for path in [alpha("changes"), alpha("config"), alpha("sync-state")] {
            let response = kit.handle(&get(&path), Some(&alice())).expect("the door's path");
            let (got, _, message) = error(&response);
            assert_eq!(got, status, "{path}");
            assert!(!message.contains("10.0.0.7") && !message.contains("/var/lib"), "{path}: {message}");
        }
    }
}

// ======================================================================
// 品質關卡第 1 輪的修正：競態、版本與掛鉤的次數。
// ======================================================================

/// A memory store where another writer lands just before the `nth` read
/// that names `key` (every read when `key` is empty).
struct Meddled {
    inner: MemoryStorePort,
    key: &'static str,
    reads_left: AtomicUsize,
    meddle: Mutex<Option<Box<dyn FnOnce(&MemoryStorePort) + Send>>>,
}

impl Meddled {
    fn new(key: &'static str, nth: usize, meddle: impl FnOnce(&MemoryStorePort) + Send + 'static) -> Meddled {
        Meddled {
            inner: MemoryStorePort::new(),
            key,
            reads_left: AtomicUsize::new(nth),
            meddle: Mutex::new(Some(Box::new(meddle))),
        }
    }
}

impl StorePort for Meddled {
    fn list(&self, scope: &ScopeId, prefix: &KeyPrefix) -> Result<Listing, PortError> {
        self.inner.list(scope, prefix)
    }
    fn read(&self, scope: &ScopeId, keys: &[DocKey]) -> Result<Vec<Option<Document>>, PortError> {
        if (self.key.is_empty() || keys.iter().any(|k| k.as_str() == self.key))
            && self.reads_left.fetch_sub(1, Ordering::SeqCst) == 1
        {
            if let Some(meddle) = self.meddle.lock().unwrap().take() {
                meddle(&self.inner);
            }
        }
        self.inner.read(scope, keys)
    }
    fn commit(&self, scope: &ScopeId, commit: &Commit) -> Result<PortVersion, PortError> {
        self.inner.commit(scope, commit)
    }
}

fn version_of(port: &MemoryStorePort, scope: &str) -> u64 {
    port.list(&scope_of(scope), &KeyPrefix::new("").unwrap()).unwrap().version.get()
}

#[test]
fn a_named_repo_decides_the_scope_a_write_lands_in() {
    let door = door(two_repos());

    let create = send(Method::Post, &alpha("changes"), json!({ "name": "demo" })).header("x-speclink-repo", "api");
    assert_eq!(answer(&door, &create, Some(&alice())).status, 200);

    assert!(content(&door, "s2", "changes/demo/.meta.yaml").is_some(), "demo is in the scope of api");
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml"), None, "and not in the scope of web");
}

#[test]
fn a_stale_revision_through_the_door_is_409_revision_conflict() {
    let door = door(one_repo());
    with_demo(&door);
    let revision = json(&answer(&door, &get(&alpha("config")), Some(&alice())))["revision"].as_u64().unwrap();
    answer(&door, &send(Method::Post, &alpha("changes"), json!({ "name": "other" })), Some(&alice()));

    let stale = send(
        Method::Put,
        &alpha("config"),
        json!({ "content": "schema: spec-driven\ntdd: true\n", "expectedRevision": revision }),
    );
    let (status, reason, message) = error(&answer(&door, &stale, Some(&alice())));

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    assert!(message.contains(&format!("expected scope revision {revision}")), "{message}");
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some(CONFIG), "the config is unchanged");
}

#[test]
fn a_stale_config_write_still_asks_the_hook_exactly_once() {
    for refuse in [false, true] {
        let seen = Arc::new(Seen::default());
        let hooks = recording(&seen, move |_| match refuse {
            true => Decision::Deny { reason: "frozen".into() },
            false => Decision::Allow,
        });
        let door = door_with(one_repo(), hooks);
        with_demo(&door);
        let stale = send(
            Method::Put,
            &alpha("config"),
            json!({ "content": "schema: spec-driven\ntdd: true\n", "expectedRevision": 0 }),
        );

        let (status, reason, _) = error(&answer(&door, &stale, Some(&alice())));

        let asked: Vec<String> = seen.asked.lock().unwrap().iter().map(|(command, _)| command.clone()).collect();
        assert_eq!(asked, ["workflow-config-replace"], "asked once (refuse: {refuse})");
        // A refusal wins over the stale revision.
        let expected = if refuse { "refused" } else { "revision_conflict" };
        assert_eq!((status, reason.as_str()), (409, expected));
    }
}

#[test]
fn an_artifact_write_never_lands_over_a_version_the_client_did_not_see() {
    const KEY: &str = "changes/demo/proposal.md";
    // The first read of the artifact is the If-Match check; the second is
    // the command's own. Another writer lands in between.
    let store = Arc::new(Meddled::new(KEY, 2, |port| {
        common::write_in(port, &scope_of("s1"), &[(KEY, "## Why\n\nthe other writer's text\n")]);
    }));
    common::write_in(
        &store.inner,
        &scope_of("s1"),
        &[("changes/demo/.meta.yaml", META), (KEY, "## Why\n\nthe text the client read\n")],
    );
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).unwrap();
    use speclink_store_port::StorePort as _;
    // The version the client read, taken beside the door so the door's own
    // reads start with the write.
    let seen = store.inner.read(&scope_of("s1"), &[DocKey::new(KEY).unwrap()]).unwrap().remove(0).unwrap().version;

    let put = send(Method::Put, &alpha("changes/demo/artifacts/proposal"), json!({ "content": "## Why\n\nmine\n" }))
        .header("if-match", &seen.get().to_string());
    let response = kit.handle(&put, Some(&alice())).unwrap();

    let (status, reason, _) = error(&response);
    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    let kept = store.inner.read(&scope_of("s1"), &[DocKey::new(KEY).unwrap()]).unwrap().remove(0).unwrap();
    assert_eq!(kept.content, "## Why\n\nthe other writer's text\n", "the other writer's text is not overwritten");
}

#[test]
fn a_create_only_artifact_write_does_not_replace_a_document_that_just_appeared() {
    const KEY: &str = "changes/demo/design.md";
    // The If-Match check reads nothing there; the document appears before
    // the command reads it.
    let store = Arc::new(Meddled::new(KEY, 2, |port| {
        common::write_in(port, &scope_of("s1"), &[(KEY, "## Context\n\nfirst writer\n")]);
    }));
    common::write_in(&store.inner, &scope_of("s1"), &[("changes/demo/.meta.yaml", META)]);
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).unwrap();

    let put = send(Method::Put, &alpha("changes/demo/artifacts/design"), json!({ "content": "## Context\n\nsecond\n" }))
        .header("if-match", "0");
    let (status, reason, _) = error(&kit.handle(&put, Some(&alice())).unwrap());

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    use speclink_store_port::StorePort as _;
    let kept = store.inner.read(&scope_of("s1"), &[DocKey::new(KEY).unwrap()]).unwrap().remove(0).unwrap();
    assert_eq!(kept.content, "## Context\n\nfirst writer\n");
}

// --- 文件寫入請求帶新 capability 的確認（remote-archive-flags） ---

const NEW_DELTA: &str = "## Purpose\n\n這個能力管理權杖的輪替與撤銷，涵蓋簽發、驗證與失效三段生命週期的可觀察行為與清理時機。\n\n## ADDED Requirements\n\n### Requirement: Fresh\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n";

/// A create-only write of `artifact` in demo with this body.
fn put_new(door: &Door, artifact: &str, body: Value) -> HttpResponse {
    let put = send(Method::Put, &alpha(&format!("changes/demo/artifacts/{artifact}")), body).header("if-match", "0");
    answer(door, &put, Some(&alice()))
}

#[test]
fn a_write_that_does_not_declare_a_new_capability_meets_the_naming_gate() {
    const KEY: &str = "changes/demo/specs/authentication/spec.md";
    // (the declaration, whether the write lands)
    let cases = [(None, true), (Some(true), true), (Some(false), false)];
    for (declared, lands) in cases {
        let door = door(one_repo());
        with_auth_change(&door, OPEN_TASKS, AUTH_CHANGED);
        let mut body = json!({ "content": NEW_DELTA });
        if let Some(declared) = declared {
            body["newCapability"] = json!(declared);
        }

        let response = put_new(&door, "specs/authentication", body);

        if lands {
            assert_eq!(response.status, 200, "{declared:?}: {:?}", String::from_utf8_lossy(&response.body));
            assert_eq!(keys(&json(&response)), ["artifact", "version"], "the response keeps its shape");
            assert_eq!(content(&door, "s1", KEY).as_deref(), Some(NEW_DELTA));
            continue;
        }
        let (status, reason, message) = error(&response);
        assert_eq!((status, reason.as_str()), (409, "refused"));
        assert!(message.starts_with("Capability 'authentication' is not in the canonical specs.\n"), "{message}");
        assert!(message.contains("Similar existing names:\n  - auth (canonical): "), "{message}");
        assert!(message.ends_with("re-run with --new."), "{message}");
        assert_eq!(content(&door, "s1", KEY), None);
        assert!(door.store.calls().commits.is_empty(), "no commit");
    }
}

#[test]
fn a_known_or_declared_name_passes_the_naming_gate() {
    let door = door(one_repo());
    seed(&door, "s1", &[("changes/demo/.meta.yaml", META), ("specs/auth/spec.md", AUTH_CANON)]);
    // In the canonical specs.
    let known = put_new(&door, "specs/auth", json!({ "content": AUTH_CHANGED, "newCapability": false }));
    assert_eq!(known.status, 200, "{:?}", String::from_utf8_lossy(&known.body));
    // Declared before by this change: a rewrite does not declare it again.
    let first = put_new(&door, "specs/token", json!({ "content": NEW_DELTA, "newCapability": true }));
    let version = json(&first)["version"].as_u64().expect("the version").to_string();
    let rewrite = send(
        Method::Put,
        &alpha("changes/demo/artifacts/specs/token"),
        json!({ "content": NEW_DELTA.replace("work", "work well"), "newCapability": false }),
    )
    .header("if-match", &version);
    let response = answer(&door, &rewrite, Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
}

#[test]
fn the_other_artifacts_do_not_read_the_new_capability_declaration() {
    for (artifact, text) in [("proposal", "## Why\n\nBecause.\n"), ("design", "## Context\n\nHere.\n"), ("tasks", OPEN_TASKS)] {
        for declared in [true, false] {
            let seen = Arc::new(Seen::default());
            let door = door_with(one_repo(), recording(&seen, allow));
            seed(&door, "s1", &[("changes/demo/.meta.yaml", META)]);
            let response = put_new(&door, artifact, json!({ "content": text, "newCapability": declared }));
            assert_eq!(response.status, 200, "{artifact} {declared}: {:?}", String::from_utf8_lossy(&response.body));
            // The host's hook reads what it read before, too.
            assert_eq!(seen.asked.lock().unwrap()[0].1["newCapability"], true, "{artifact} {declared}");
        }
    }
}

#[test]
fn a_new_capability_declaration_that_is_not_a_boolean_is_400_and_writes_nothing() {
    for wrong in [json!("no"), json!(0), Value::Null] {
        let door = door(one_repo());
        seed(&door, "s1", &[("changes/demo/.meta.yaml", META)]);
        let response = put_new(&door, "specs/brand-new", json!({ "content": NEW_DELTA, "newCapability": wrong }));
        let (status, reason, message) = error(&response);
        assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{message}");
        assert_eq!(content(&door, "s1", "changes/demo/specs/brand-new/spec.md"), None);
        assert!(door.store.calls().commits.is_empty(), "no commit");
    }
}

#[test]
fn the_before_hook_sees_the_new_capability_declaration() {
    // 沒有宣告時，掛鉤看到的值和之前相同。
    for (declared, asked_as) in [(None, true), (Some(true), true), (Some(false), false)] {
        let seen = Arc::new(Seen::default());
        let door = door_with(one_repo(), recording(&seen, deny("new-artifact", "文件凍結中")));
        seed(&door, "s1", &[("changes/demo/.meta.yaml", META)]);
        let mut body = json!({ "content": NEW_DELTA });
        if let Some(declared) = declared {
            body["newCapability"] = json!(declared);
        }

        let (status, _, message) = error(&put_new(&door, "specs/brand-new", body));

        assert_eq!((status, message.as_str()), (409, "文件凍結中"), "the hook is asked before the gate");
        let asked = seen.asked.lock().unwrap().clone();
        assert_eq!(asked.len(), 1);
        assert_eq!((asked[0].0.as_str(), &asked[0].1["newCapability"]), ("new-artifact", &json!(asked_as)));
    }
}

#[test]
fn a_reads_etag_is_never_newer_than_what_it_read() {
    // Another writer lands when the command starts to read.
    let store = Arc::new(Meddled::new("", 1, |port| {
        common::write_in(port, &scope_of("s1"), &[("changes/late/.meta.yaml", META)]);
    }));
    common::write_in(&store.inner, &scope_of("s1"), &[("changes/demo/.meta.yaml", META), ("config.yaml", CONFIG)]);
    let before = version_of(&store.inner, "s1");
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).unwrap();

    let response = kit.handle(&get(&alpha("changes/demo")), Some(&alice())).unwrap();

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert!(version_of(&store.inner, "s1") > before, "the other writer landed during the request");
    assert_eq!(etag_of(&response), before, "the ETag is the version taken before the reads");
}

#[test]
fn a_refused_discussion_write_gets_its_status_from_the_kind_of_refusal() {
    let door = door(one_repo());
    let me = alice();
    let create = |body: Value| answer(&door, &send(Method::Post, &alpha("discussions"), body), Some(&me));

    assert_eq!(create(json!({ "topic": "Scope talk", "slug": "talk" })).status, 200);
    let (status, reason, message) = error(&create(json!({ "topic": "Scope talk", "slug": "talk" })));
    assert_eq!((status, reason.as_str()), (409, "refused"), "it exists already: {message}");
    let (status, reason, message) = error(&create(json!({ "topic": "x", "slug": "Not Kebab" })));
    assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{message}");
    assert!(message.starts_with("invalid slug 'Not Kebab'"), "the Engine's text travels as it is: {message}");
    // A topic that quotes another refusal's words stays what it is.
    let (status, _, _) = error(&create(json!({ "topic": "it's ' not found\nkind: x" })));
    assert_eq!(status, 400);

    let missing = answer(&door, &request(Method::Delete, &alpha("discussions/nowhere")), Some(&me));
    let (status, reason, message) = error(&missing);
    assert_eq!((status, reason.as_str(), message.as_str()), (404, "not_found", "discussion 'nowhere' not found"));
    let unlinked = send(Method::Post, &alpha("discussions/talk/link"), json!({ "change": "ghost" }));
    let (status, reason, _) = error(&answer(&door, &unlinked, Some(&me)));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
}

// ======================================================================
// Change remote-read-verbs: the reads that need no checkout.
// ======================================================================

// --- artifact cat 讀取已封存變更的文件（經儲存接口） ---

const ARCHIVED_PROPOSAL: &str = "## Why\n\nArchived.\n";

/// `demo` archived as 2026-11-12-demo with a proposal and a delta spec for auth.
fn with_archived_demo(door: &Door) {
    seed(
        door,
        "s1",
        &[
            ("archive/changes/2026-11-12-demo/.meta.yaml", META),
            ("archive/changes/2026-11-12-demo/proposal.md", ARCHIVED_PROPOSAL),
            ("archive/changes/2026-11-12-demo/specs/auth/spec.md", "## ADDED Requirements\n"),
            ("config.yaml", CONFIG),
        ],
    );
}

#[test]
fn an_artifact_of_an_archived_change_reads_by_either_name() {
    let door = door(one_repo());
    with_archived_demo(&door);
    let me = alice();
    for name in ["demo", "2026-11-12-demo"] {
        let proposal = answer(&door, &get(&alpha(&format!("changes/{name}/artifacts/proposal"))), Some(&me));
        assert_eq!(proposal.status, 200, "{name}: {:?}", String::from_utf8_lossy(&proposal.body));
        let body = json(&proposal);
        assert_eq!(body["content"], ARCHIVED_PROPOSAL, "{name}");
        assert_eq!(body["artifact"], "proposal", "{name}");
        // The version is the archived document's own.
        assert!(body["version"].as_u64().unwrap() > 0, "{name}: {body}");
        let spec = answer(&door, &get(&alpha(&format!("changes/{name}/artifacts/specs/auth"))), Some(&me));
        assert_eq!(json(&spec)["content"], "## ADDED Requirements\n", "{name}");
    }
    assert!(door.store.calls().commits.is_empty(), "a read commits nothing");
}

#[test]
fn an_archived_artifacts_version_is_that_documents_own() {
    let door = door(one_repo());
    with_archived_demo(&door);
    // A later write to another document moves the scope, not this document.
    let proposal = json(&answer(&door, &get(&alpha("changes/demo/artifacts/proposal")), Some(&alice())));
    seed(&door, "s1", &[("archive/changes/2026-11-12-demo/design.md", "## Context\n")]);
    let again = json(&answer(&door, &get(&alpha("changes/demo/artifacts/proposal")), Some(&alice())));
    assert_eq!(again["version"], proposal["version"]);
    let design = json(&answer(&door, &get(&alpha("changes/demo/artifacts/design")), Some(&alice())));
    assert!(design["version"].as_u64().unwrap() > proposal["version"].as_u64().unwrap(), "{design} vs {proposal}");
    // The read asks the store for the archive's names once, for the command.
    door.store.take();
    answer(&door, &get(&alpha("changes/demo/artifacts/proposal")), Some(&alice()));
    let archive_lists = door.store.calls().lists.iter().filter(|prefix| prefix.starts_with("archive/changes")).count();
    assert_eq!(archive_lists, 1, "{:?}", door.store.calls().lists);
}

#[test]
fn an_artifact_of_an_active_change_wins_over_an_archived_one_of_its_name() {
    let door = door(one_repo());
    with_archived_demo(&door);
    seed(&door, "s1", &[("changes/demo/.meta.yaml", META), ("changes/demo/proposal.md", "## Why\n\nActive.\n")]);
    let me = alice();
    let proposal = answer(&door, &get(&alpha("changes/demo/artifacts/proposal")), Some(&me));
    assert_eq!(json(&proposal)["content"], "## Why\n\nActive.\n");
    // The active change has no delta spec: the archive is not a second chance.
    let spec = answer(&door, &get(&alpha("changes/demo/artifacts/specs/auth")), Some(&me));
    assert_eq!(
        error(&spec),
        (404, "not_found".to_string(), "artifact 'specs/auth' not found for change 'demo'".to_string())
    );
}

#[test]
fn an_artifact_of_a_name_in_neither_place_keeps_its_message() {
    let door = door(one_repo());
    with_archived_demo(&door);
    let me = alice();
    let ghost = answer(&door, &get(&alpha("changes/ghost/artifacts/proposal")), Some(&me));
    assert_eq!(error(&ghost), (404, "not_found".to_string(), "Change 'ghost' not found.".to_string()));
    let design = answer(&door, &get(&alpha("changes/demo/artifacts/design")), Some(&me));
    assert_eq!(
        error(&design),
        (404, "not_found".to_string(), "artifact 'design' not found for change 'demo'".to_string())
    );
}

// --- 已封存變更的單筆讀取端點（show-task-counts-and-archived） ---

const ARCHIVED_ADD_DEMO_META: &str = "schema: spec-driven\ncreated: 2026-11-01\n\
reviewed_at: 2026-11-20\nreviewed_tasks_total: 1\nreviewed_scope:\n  - path: src/a.rs\n    hash: 0f9c\n\
fields:\n  archive-reason: elsewhere\narchived_at: 2026-11-30T10:20:00+08:00\narchived_by: Ann <ann@example.com>\n";

/// add-demo archived twice: an older 2026-11-01 one and the newest
/// 2026-11-30 one, with a stamped review and an open verify ticket.
fn with_archived_add_demo(door: &Door) {
    seed(
        door,
        "s1",
        &[
            ("archive/changes/2026-11-01-add-demo/.meta.yaml", META),
            ("archive/changes/2026-11-30-add-demo/.meta.yaml", ARCHIVED_ADD_DEMO_META),
            ("archive/changes/2026-11-30-add-demo/tasks.md", "- [x] 1.1 a\n"),
            ("archive/changes/2026-11-30-add-demo/verify.md", "# Verify — add-demo\n\n## Round 1\n\n**Scope**: src/a.rs\n"),
            ("archive/changes/2026-11-30-add-demo/specs/auth/spec.md", "## ADDED Requirements\n"),
            ("config.yaml", CONFIG),
        ],
    );
}

#[test]
fn an_archived_change_reads_by_its_archived_name_with_its_fields_and_stations() {
    // spec server-verb-api Scenario「以封存名稱讀取」。
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_archived_add_demo(&door);
    let response = answer(&door, &get(&alpha("archived/2026-11-30-add-demo")), Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert_eq!(body["name"], "add-demo");
    assert_eq!(body["archivedAs"], "2026-11-30-add-demo");
    assert_eq!(body["archivedAt"], "2026-11-30T10:20:00+08:00");
    assert_eq!(body["archivedBy"], "Ann <ann@example.com>");
    assert_eq!(body["fields"], json!({ "archive-reason": "elsewhere" }));
    assert_eq!(body["deltaCapabilities"], json!(["auth"]));
    assert_eq!(body["review"]["state"], "stamped");
    assert_eq!(body["review"]["scope"], json!([{ "path": "src/a.rs", "hash": "0f9c" }]));
    assert_eq!(body["verify"], json!({ "state": "notPassed", "rounds": 1 }));
    for document in ["proposal", "design", "tasks", "content"] {
        assert!(body.get(document).is_none(), "no document content: {body}");
    }
    assert!(header(&response, "etag").is_some());
    // The before hook is asked once, as `show`, and the read commits nothing.
    let asked: Vec<String> = seen.asked.lock().unwrap().iter().map(|(command, _)| command.clone()).collect();
    assert_eq!(asked, ["show"]);
    assert!(door.store.calls().commits.is_empty(), "a read commits nothing");
}

#[test]
fn an_archived_change_reads_by_its_own_name_as_the_newest_archive() {
    // spec Scenario「以原本的名稱讀取最新的一筆」。
    let door = door(one_repo());
    with_archived_add_demo(&door);
    let response = answer(&door, &get(&alpha("archived/add-demo")), Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response)["archivedAs"], "2026-11-30-add-demo");
}

#[test]
fn an_archived_read_is_not_hidden_by_an_active_change_of_the_name() {
    // spec「`{name}` 用已封存名稱解析」：同名的進行中變更存在時，照樣回已封存的最新一筆。
    let door = door(one_repo());
    with_archived_add_demo(&door);
    seed(&door, "s1", &[("changes/add-demo/.meta.yaml", META), ("changes/add-demo/tasks.md", OPEN_TASKS)]);
    for name in ["add-demo", "2026-11-30-add-demo"] {
        let response = answer(&door, &get(&alpha(&format!("archived/{name}"))), Some(&alice()));
        assert_eq!(response.status, 200, "{name}: {:?}", String::from_utf8_lossy(&response.body));
        assert_eq!(json(&response)["archivedAs"], "2026-11-30-add-demo", "{name}");
    }
    // The single-change route still answers the active one.
    let active = answer(&door, &get(&alpha("changes/add-demo")), Some(&alice()));
    assert_eq!(active.status, 200, "{:?}", String::from_utf8_lossy(&active.body));
}

#[test]
fn an_archived_read_of_a_name_with_no_archive_is_404() {
    // spec Scenario「找不到」與「進行中的變更不由這條端點回應」。
    let door = door(one_repo());
    with_archived_add_demo(&door);
    with_demo(&door);
    // A name that is not one path segment never reaches the archive, also
    // when it is encoded: `archive`, `..`, and a slash inside the segment.
    for name in ["ghost", "demo", "archive", "%2E%2E", "archive%2F2026-11-30-add-demo", "x%2Fadd-demo"] {
        let response = answer(&door, &get(&alpha(&format!("archived/{name}"))), Some(&alice()));
        let (status, reason, _) = error(&response);
        assert_eq!((status, reason.as_str()), (404, "not_found"), "{name}");
    }
}

#[test]
fn a_hook_refusal_of_show_refuses_the_archived_read() {
    // spec Scenario「掛鉤拒絕」：409、refused、掛鉤給的原因；儲存沒有被讀。
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("show", "封存的內容不公開")));
    with_archived_add_demo(&door);
    let response = answer(&door, &get(&alpha("archived/2026-11-30-add-demo")), Some(&alice()));
    assert_eq!(error(&response), (409, "refused".to_string(), "封存的內容不公開".to_string()));
    assert_eq!(seen.asked.lock().unwrap().len(), 1);
    assert!(door.store.calls().is_empty(), "the store was not called: {:?}", door.store.calls());
}

#[test]
fn an_archived_change_whose_metadata_does_not_parse_says_so_and_has_no_station() {
    // client-protocol Scenario「metadata 無法解析的已封存變更」。
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("archive/changes/2026-11-30-broken/.meta.yaml", "schema: [unclosed\n"),
            ("archive/changes/2026-11-30-broken/verify.md", "# Verify — broken\n\n## Round 1\n"),
            ("config.yaml", CONFIG),
        ],
    );
    let response = answer(&door, &get(&alpha("archived/broken")), Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert_eq!(body["metaUnreadable"], true);
    for key in ["review", "verify", "readyAt"] {
        assert!(body.get(key).is_none(), "{key}: {body}");
    }
    // A readable one does not send the key.
    with_archived_add_demo(&door);
    let readable = json(&answer(&door, &get(&alpha("archived/add-demo")), Some(&alice())));
    assert!(readable.get("metaUnreadable").is_none(), "{readable}");
}

#[test]
fn the_single_change_route_still_has_no_archived_change() {
    // spec Scenario「單筆變更端點不變」。
    let door = door(one_repo());
    with_archived_add_demo(&door);
    let response = answer(&door, &get(&alpha("changes/2026-11-30-add-demo")), Some(&alice()));
    assert_eq!(error(&response).0, 404);
}

// --- 溯源與嚴格重疊的唯讀端點 ---

fn get_with(path: &str, query: &str) -> HttpRequest {
    let mut req = get(path);
    req.query = Some(query.to_string());
    req
}

const AUTH_SPEC: &str = "# auth Specification\n\n## Purpose\n\nAuth.\n\n## Requirements\n\n### Requirement: Session\n\nIt SHALL work.\n\n<!-- @trace\nsource: beta\nupdated: 2026-11-02\n-->\n";

const ARCHIVED_EVIDENCE: &str = r#"{"version":2,"change":"alpha","entries":[
    {"taskId":"tsk_a","taskDesc":"1.1 First","touchedFiles":["src/a.rs","src/b.rs"],"recordedAt":"2026-11-01T03:00:00Z"},
    {"taskId":"tsk_b","taskDesc":"1.2 Second","actor":"Alice","touchedFiles":["src/b.rs"],"recordedAt":"2026-11-01T04:00:00Z"}]}"#;

/// Capability auth, changed by two archived changes: alpha (from a
/// discussion, with evidence) then beta.
fn with_traced_auth(door: &Door) {
    seed(
        door,
        "s1",
        &[
            ("specs/auth/spec.md", AUTH_SPEC),
            (
                "archive/changes/2026-11-01-alpha/.meta.yaml",
                "schema: spec-driven\ncreated: 2026-10-30\nfrom_discussion: origin-talk\n",
            ),
            ("archive/changes/2026-11-01-alpha/specs/auth/spec.md", "## MODIFIED Requirements\n"),
            ("archive/changes/2026-11-01-alpha/.evidence.json", ARCHIVED_EVIDENCE),
            ("archive/changes/2026-11-02-beta/.meta.yaml", META),
            ("archive/changes/2026-11-02-beta/specs/auth/spec.md", "## MODIFIED Requirements\n"),
            ("config.yaml", CONFIG),
        ],
    );
}

#[test]
fn the_trace_route_answers_the_chain_oldest_first_with_an_etag() {
    let door = door(switches(false, false));
    with_traced_auth(&door);
    let response = answer(&door, &get(&alpha("trace/auth")), Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(etag_of(&response), common::scope_version_in(&door.store.inner, &scope_of("s1")));
    let body = json(&response);
    assert_eq!(keys(&body), ["capability", "changes", "discussions", "requirements"]);
    assert_eq!(body["capability"], "auth");
    assert_eq!(body["requirements"], json!([{ "name": "Session", "source": "beta" }]));
    assert_eq!(
        body["changes"],
        json!([
            {
                "name": "alpha",
                "archivedDir": "2026-11-01-alpha",
                "fromDiscussion": "origin-talk",
                "evidence": [
                    { "taskId": "tsk_a", "files": ["src/a.rs", "src/b.rs"] },
                    { "taskId": "tsk_b", "files": ["src/b.rs"] },
                ],
            },
            { "name": "beta", "archivedDir": "2026-11-02-beta", "fromDiscussion": null, "evidence": null },
        ])
    );
    assert!(body["discussions"].is_array());
    assert!(door.store.calls().commits.is_empty(), "the trace commits nothing");
}

#[test]
fn the_trace_route_of_an_unknown_capability_is_404_with_the_engines_suggestion() {
    let door = door(one_repo());
    with_traced_auth(&door);
    // The Engine suggests names that share a word with the one asked for.
    let (status, reason, message) = error(&answer(&door, &get(&alpha("trace/auth-flow")), Some(&alice())));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert!(message.starts_with("Capability 'auth-flow' is not in the canonical specs.\n"), "{message}");
    assert!(message.contains("\n  - auth") || message.contains(" auth\n"), "the near name is suggested: {message}");
    assert!(message.ends_with("Re-run with one of these exact names."), "{message}");
}

fn modified(requirement: &str) -> String {
    format!("## MODIFIED Requirements\n\n### Requirement: {requirement}\n\nbody\n")
}

/// Changes a and b: each has a delta for desktop-app, on different requirements.
fn with_shared_capability(door: &Door, meta_a: &str, meta_b: &str) {
    seed(
        door,
        "s1",
        &[
            ("changes/a/.meta.yaml", meta_a),
            ("changes/a/specs/desktop-app/spec.md", &modified("Run rewind point")),
            ("changes/b/.meta.yaml", meta_b),
            ("changes/b/specs/desktop-app/spec.md", &modified("Conversation pin")),
            ("config.yaml", CONFIG),
        ],
    );
}

const META_A: &str = "schema: spec-driven\ncreated: 2026-09-01\n";
const META_B: &str = "schema: spec-driven\ncreated: 2026-09-02\n";

#[test]
fn a_strict_overlap_plan_puts_a_shared_capability_in_two_waves() {
    let door = door(switches(false, false));
    with_shared_capability(&door, META_A, META_B);
    let me = alice();
    let plain = answer(&door, &get(&alpha("plan")), Some(&me));
    assert_eq!(plain.status, 200);
    assert_eq!(json(&plain)["waves"], json!([{ "index": 1, "changes": ["a", "b"] }]));

    let strict = answer(&door, &get_with(&alpha("plan"), "strictOverlap=true"), Some(&me));
    assert_eq!(strict.status, 200, "{:?}", String::from_utf8_lossy(&strict.body));
    let body = json(&strict);
    assert_eq!(body["waves"], json!([{ "index": 1, "changes": ["a"] }, { "index": 2, "changes": ["b"] }]));
    assert_eq!(body["changes"][1]["blockedBy"], json!(["a"]));
    assert_eq!(body["changes"][1]["ready"], false);
    // The strict plan says that it is one; the rest of the shape is the same.
    assert_eq!(body["strictOverlap"], true);
    assert!(json(&plain).get("strictOverlap").is_none(), "the plain plan does not carry the key");
    let mut shape = keys(&json(&plain));
    shape.push("strictOverlap".to_string());
    shape.sort();
    assert_eq!(keys(&body), shape);
    assert_eq!(keys(&body["changes"][1]), keys(&json(&plain)["changes"][1]));
    assert!(header(&strict, "etag").is_some());

    // `false` and any other parameter leave the plan as it was.
    for query in ["strictOverlap=false", "strict=true", "foo=bar&x=1"] {
        let same = answer(&door, &get_with(&alpha("plan"), query), Some(&me));
        assert_eq!(json(&same), json(&plain), "{query}");
    }
    assert!(door.store.calls().commits.is_empty(), "a plan commits nothing");
}

#[test]
fn the_strict_plan_orders_by_the_same_board_order_as_the_plain_one() {
    // 「嚴格重疊的計算 SHALL 使用與一般 plan 相同的順序來源」：兩個互不相干的變更，
    // 依建立日期是 a 在前；看板順序把 b 排到前面。兩種計畫都要照看板順序。
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("changes/a/.meta.yaml", META_A),
            ("changes/b/.meta.yaml", META_B),
            ("config.yaml", CONFIG),
        ],
    );
    let me = alice();
    let order = |query: Option<&str>| -> Vec<String> {
        let mut req = get(&alpha("plan"));
        req.query = query.map(str::to_string);
        let body = json(&answer(&door, &req, Some(&me)));
        body["changes"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(order(None), ["a", "b"], "with no board order, the older change is first");
    assert_eq!(order(Some("strictOverlap=true")), ["a", "b"]);

    seed(&door, "s1", &[("board/order", r#"{"changes":{"b":"a0","a":"a1"}}"#)]);
    assert_eq!(order(None), ["b", "a"], "the board order ranks b first");
    assert_eq!(order(Some("strictOverlap=true")), ["b", "a"], "the strict plan reads the same ranks");
}

#[test]
fn a_strict_overlap_value_that_is_not_a_boolean_is_400() {
    let door = door(one_repo());
    with_shared_capability(&door, META_A, META_B);
    for query in ["strictOverlap=maybe", "strictOverlap=", "strictOverlap=1"] {
        let (status, reason, _) = error(&answer(&door, &get_with(&alpha("plan"), query), Some(&alice())));
        assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{query}");
    }
}

#[test]
fn a_dependency_cycle_refuses_the_strict_plan_like_the_plain_one() {
    let door = door(one_repo());
    with_shared_capability(&door, &format!("{META_A}depends_on: b\n"), &format!("{META_B}depends_on: a\n"));
    let me = alice();
    let plain = error(&answer(&door, &get(&alpha("plan")), Some(&me)));
    let strict = error(&answer(&door, &get_with(&alpha("plan"), "strictOverlap=true"), Some(&me)));
    assert_eq!((strict.0, strict.1.as_str()), (409, "refused"));
    assert!(strict.2.starts_with("dependency cycle: "), "{}", strict.2);
    assert_eq!(strict, plain);
}

// --- evidence 端點以引擎命令回答 ---

const DEMO_EVIDENCE: &str = r#"{"version":2,"change":"demo","entries":[{"taskId":"tsk_a","taskDesc":"1.1 First","actor":"Alice","touchedFiles":["src/a.rs"],"recordedAt":"2026-11-12T03:00:00Z"}]}"#;

#[test]
fn the_evidence_route_reads_an_active_change_without_naming_an_archive() {
    let door = door(switches(false, false));
    with_demo(&door);
    seed(&door, "s1", &[("changes/demo/.evidence.json", DEMO_EVIDENCE)]);
    let response = answer(&door, &get(&alpha("changes/demo/evidence")), Some(&alice()));
    assert_eq!(response.status, 200);
    assert!(header(&response, "etag").is_some());
    let body = json(&response);
    assert_eq!(keys(&body), ["change", "entries"], "no archivedAs for an active change: {body}");
    assert_eq!(body["change"], "demo");
    assert_eq!(
        body["entries"],
        json!([{
            "taskId": "tsk_a",
            "taskDesc": "1.1 First",
            "actor": "Alice",
            "touchedFiles": ["src/a.rs"],
            "recordedAt": "2026-11-12T03:00:00Z",
        }])
    );
    assert!(door.store.calls().commits.is_empty(), "reading evidence commits nothing");
}

#[test]
fn the_evidence_route_reads_back_what_task_done_recorded() {
    let door = door(one_repo());
    with_demo(&door);
    let me = alice();
    let done = send(Method::Post, &alpha("changes/demo/tasks/1/done"), json!({ "touchedFiles": ["src/app.rs"] }));
    assert_eq!(answer(&door, &done, Some(&me)).status, 200);
    let body = json(&answer(&door, &get(&alpha("changes/demo/evidence")), Some(&me)));
    assert_eq!(body["entries"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["entries"][0]["touchedFiles"], json!(["src/app.rs"]));
    assert!(body["entries"][0]["taskId"].is_string() && body["entries"][0]["recordedAt"].is_string());
}

#[test]
fn the_evidence_route_reads_an_archived_change_and_names_it() {
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("archive/changes/2026-11-12-demo/.meta.yaml", META),
            ("archive/changes/2026-11-12-demo/.evidence.json", DEMO_EVIDENCE),
            ("config.yaml", CONFIG),
        ],
    );
    for name in ["demo", "2026-11-12-demo"] {
        let response = answer(&door, &get(&alpha(&format!("changes/{name}/evidence"))), Some(&alice()));
        assert_eq!(response.status, 200, "{name}");
        let body = json(&response);
        assert_eq!(keys(&body), ["archivedAs", "change", "entries"], "{name}");
        assert_eq!(body["archivedAs"], "2026-11-12-demo", "{name}");
        assert_eq!(body["change"], "demo", "the change's own name, whichever name was asked: {name}");
        assert_eq!(body["entries"][0]["taskId"], "tsk_a", "{name}");
    }
}

#[test]
fn a_change_with_no_evidence_is_an_empty_set_and_an_unknown_name_is_404() {
    let door = door(one_repo());
    with_demo(&door);
    let me = alice();
    let none = answer(&door, &get(&alpha("changes/demo/evidence")), Some(&me));
    assert_eq!(none.status, 200);
    assert_eq!(json(&none), json!({ "change": "demo", "entries": [] }));
    for name in ["ghost", "..", "archive"] {
        let missing = answer(&door, &get(&alpha(&format!("changes/{name}/evidence"))), Some(&me));
        assert_eq!(
            error(&missing),
            (404, "not_found".to_string(), format!("Change '{name}' not found.")),
            "{name}"
        );
    }
}

#[test]
fn a_broken_evidence_record_is_500_and_its_content_stays_out_of_the_message() {
    let door = door(one_repo());
    with_demo(&door);
    seed(&door, "s1", &[("changes/demo/.evidence.json", "SECRET-CONTENT not json")]);
    let (status, reason, message) = error(&answer(&door, &get(&alpha("changes/demo/evidence")), Some(&alice())));
    assert_eq!((status, reason.as_str()), (500, "internal"));
    assert!(message.starts_with("evidence record of 'demo' cannot be parsed: "), "{message}");
    assert!(!message.contains("SECRET-CONTENT"), "{message}");
}

// --- 變更清單的最後修改時間欄位 ---

/// Seed `docs` in scope s1 with a commit at `at_millis`.
fn seed_at(door: &Door, at_millis: u64, docs: &[(&str, &str)]) {
    use speclink_store_port::{Actor, Commit, DocKey, Expected, Op, StorePort, Timestamp};
    let ops = docs
        .iter()
        .map(|(key, content)| Op::Put {
            key: DocKey::new(*key).unwrap(),
            content: content.to_string(),
            expected: Expected::Absent,
        })
        .collect();
    let commit =
        Commit::new(Actor::new("seed", "seed").unwrap(), "seed", Timestamp::new(at_millis).unwrap(), ops, Vec::new())
            .unwrap();
    door.store.inner.commit(&scope_of("s1"), &commit).expect("seed commit");
    door.store.take();
}

const DATED_META: &str = "schema: spec-driven\ncreated: 2026-11-01\n";

#[test]
fn a_listed_change_carries_created_and_the_stores_last_modified_time() {
    let door = door(switches(false, false));
    // 2026-11-12T03:00:00Z, then a later write to one document of the change.
    seed_at(&door, 1_794_452_400_000, &[("changes/demo/.meta.yaml", DATED_META), ("config.yaml", CONFIG)]);
    seed_at(&door, 1_794_456_000_999, &[("changes/demo/tasks.md", OPEN_TASKS)]);
    let body = json(&answer(&door, &get(&alpha("changes")), Some(&alice())));
    let demo = &body["changes"][0];
    assert_eq!(demo["name"], "demo");
    assert_eq!(demo["created"], "2026-11-01");
    assert_eq!(demo["modifiedAt"], "2026-11-12T04:00:00Z", "the newest document, in whole seconds");
    assert!(demo.get("modified_at").is_none());
}

#[test]
fn a_store_that_reports_no_time_gives_no_modified_at_key() {
    let door = door(one_repo());
    seed_at(&door, 0, &[("changes/demo/.meta.yaml", DATED_META), ("changes/demo/tasks.md", OPEN_TASKS)]);
    let body = json(&answer(&door, &get(&alpha("changes")), Some(&alice())));
    let demo = &body["changes"][0];
    assert_eq!(demo["created"], "2026-11-01");
    assert!(!keys(demo).contains(&"modifiedAt".to_string()), "{demo}");
}

// --- 線上歸屬表：三個讀取都有路由 ---

#[test]
fn coverage_puts_the_three_reads_on_their_routes() {
    let s = |text: &str| text.to_string();
    let route = |pattern| WireCoverage::Route { method: Method::Get, pattern };
    assert_eq!(wire_coverage(&Command::Trace { capability: s("auth") }), route("/trace/{capability}"));
    assert_eq!(wire_coverage(&Command::PlanStrict), route("/plan"));
    assert_eq!(wire_coverage(&Command::EvidenceShow { change: s("demo") }), route("/changes/{name}/evidence"));
}

#[test]
fn coverage_keeps_the_archived_list_off_the_changes_route() {
    // GET /archived answers with the Engine's archived list and asks the
    // before hook as `list --archived`, but it does not run the command: the
    // command has no route.
    let archived = Command::List {
        sort: "name".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: false,
        archived: true,
    };
    let WireCoverage::NotOnWire { reason } = wire_coverage(&archived) else {
        panic!("the archived list is not on a route that runs it");
    };
    assert!(reason.contains("GET /archived"), "{reason}");
}

// --- sharp-edges audit of the three reads ---

#[test]
fn audit_a_crafted_name_reaches_no_other_document_through_the_reads() {
    let door = door(one_repo());
    with_demo(&door);
    with_traced_auth(&door);
    seed(
        &door,
        "s1",
        &[
            ("discussions/secret.md", "# SECRET-TALK\n"),
            ("changes/demo/.evidence.json", DEMO_EVIDENCE),
            ("archive/changes/2026-11-01-alpha/proposal.md", "## Why\n\nSECRET-ARCHIVED\n"),
        ],
    );
    let me = alice();
    for tail in [
        // An archived change is not an active one under another name.
        "changes/archive%2F2026-11-01-alpha/evidence",
        "changes/archive%2F2026-11-01-alpha/artifacts/proposal",
        "changes/demo%2F..%2Fdemo/evidence",
        "changes/..%2Fdiscussions%2Fsecret.md/evidence",
        "changes/%2E%2E/evidence",
        "changes/./evidence",
        "trace/..%2Fdiscussions%2Fsecret",
        "trace/auth%2F..%2F..%2Fdiscussions%2Fsecret",
        "trace/..%2F..%2Fchanges%2Fdemo%2F.evidence.json",
    ] {
        let response = answer(&door, &get(&alpha(tail)), Some(&me));
        let body = String::from_utf8_lossy(&response.body);
        assert_eq!(response.status, 404, "GET {tail}: {body}");
        assert!(!body.contains("SECRET") && !body.contains("tsk_a"), "GET {tail} read a document: {body}");
    }
    assert!(door.store.calls().commits.is_empty(), "no read commits");
}

#[test]
fn an_archived_change_without_a_date_in_its_name_is_traced_and_read_like_any_other() {
    // design Open Question: an older archive can hold a change under its
    // bare name. The store view reads its documents by that name, so the
    // trace finds its evidence and `evidence show` reads it.
    let door = door(one_repo());
    with_traced_auth(&door);
    seed(
        &door,
        "s1",
        &[
            ("archive/changes/legacy/.meta.yaml", META),
            ("archive/changes/legacy/specs/auth/spec.md", "## MODIFIED Requirements\n"),
            ("archive/changes/legacy/.evidence.json", DEMO_EVIDENCE),
        ],
    );
    let me = alice();
    let trace = json(&answer(&door, &get(&alpha("trace/auth")), Some(&me)));
    let legacy = trace["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["archivedDir"] == "legacy")
        .unwrap_or_else(|| panic!("legacy is in the chain: {trace}"));
    assert_eq!(legacy["name"], "legacy");
    assert_eq!(legacy["evidence"], json!([{ "taskId": "tsk_a", "files": ["src/a.rs"] }]));

    let evidence = json(&answer(&door, &get(&alpha("changes/legacy/evidence")), Some(&me)));
    assert_eq!(evidence["archivedAs"], "legacy");
    assert_eq!(evidence["change"], "legacy");
    assert_eq!(evidence["entries"][0]["taskId"], "tsk_a");
}

#[test]
fn audit_the_reads_ask_the_before_hook_and_a_refusal_reads_nothing() {
    // A host that refuses a read gets its refusal, and no document is read.
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, |_| Decision::Deny { reason: "not today".into() }));
    with_demo(&door);
    for (tail, query, command) in [
        ("trace/auth", None, "trace"),
        ("plan", Some("strictOverlap=true"), "plan-strict"),
        ("changes/demo/evidence", None, "evidence-show"),
    ] {
        let mut req = get(&alpha(tail));
        req.query = query.map(str::to_string);
        let (status, reason, message) = error(&answer(&door, &req, Some(&alice())));
        assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "not today"), "{tail}");
        assert_eq!(seen.asked.lock().unwrap().last().unwrap().0, command, "{tail}");
    }
    assert!(door.store.calls().reads.is_empty(), "a refused read reads no document");
}

// --- GET /specs 帶摘要欄位（spec-list-detail-fields；spec server-verb-api
// 「正式規格清單回應攜帶摘要欄位」）---

const LISTED_AUTH: &str = "# auth\n\n## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\nIt SHALL work.\n\n<!-- @trace\nsource: add-login\nupdated: 2026-08-22\n-->\n\n---\n### Requirement: 單一登入\n\nIt SHALL work.\n\n<!-- @trace\nsource: add-sso\nupdated: 2026-11-20T10:00:00+08:00\n-->\n";
const LISTED_SEARCH: &str = "# search\n\n## Requirements\n\n### Requirement: a\n\n### Requirement: b\n\n### Requirement: c\n";

fn with_listed_specs(door: &Door) {
    seed(door, "s1", &[("specs/auth/spec.md", LISTED_AUTH), ("specs/search/spec.md", LISTED_SEARCH)]);
}

fn detailed_spec_list() -> Command {
    Command::List { sort: "name".to_string(), specs: true, changes: false, worktrees: Default::default(), detail: true, archived: false }
}

#[test]
fn the_specs_route_carries_the_summary_fields_of_the_detailed_list() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_listed_specs(&door);

    let response = answer(&door, &get(&alpha("specs")), Some(&alice()));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert!(header(&response, "etag").is_some());
    let specs = json(&response)["specs"].clone();
    assert_eq!(
        specs,
        json!([
            {
                "id": "auth",
                "path": "specs/auth",
                "purposeExcerpt": "登入與工作階段的行為契約。",
                "requirementCount": 2,
                "lastChange": "add-sso",
                "lastChangeDate": "2026-11-20",
            },
            { "id": "search", "path": "specs/search", "requirementCount": 3 },
        ])
    );

    // The hook is asked one time, about the detailed list (the deliberate
    // change: `detail` was false).
    let asked = seen.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].0, "list");
    assert_eq!((&asked[0].1["specs"], &asked[0].1["detail"]), (&json!(true), &json!(true)), "{}", asked[0].1);

    // The verb through the kit gives the same items.
    let caller = Caller { identity: alice(), scope: scope_of("s1") };
    let execution = door.kit.run(&caller, detailed_spec_list()).expect("the detailed list");
    let speclink_core::command::CommandOutcome::List(speclink_core::command::ListOutcome::Sections { specs: Some(verb), .. }) =
        execution.outcome
    else {
        panic!("expected a list outcome with the specs section");
    };
    assert_eq!(specs, verb);
}

#[test]
fn the_specs_route_reads_every_spec_text_in_one_store_read() {
    let door = door(one_repo());
    with_listed_specs(&door);

    let response = answer(&door, &get(&alpha("specs")), Some(&alice()));

    assert_eq!(response.status, 200);
    let spec_reads: Vec<Vec<String>> = door
        .store
        .calls()
        .read_keys()
        .into_iter()
        .filter(|keys| keys.iter().any(|key| key.starts_with("specs/")))
        .collect();
    assert_eq!(spec_reads, [vec!["specs/auth/spec.md".to_string(), "specs/search/spec.md".to_string()]]);
}

#[test]
fn polling_with_the_etag_of_the_specs_route_is_304_and_reads_no_document() {
    // Scenario「用回應的 ETag 輪詢時照舊回 304」：the detailed list reads every spec
    // document, and its ETag is still the scope's version.
    let door = door(one_repo());
    with_listed_specs(&door);
    let listed = answer(&door, &get(&alpha("specs")), Some(&alice()));
    let tag = header(&listed, "etag").expect("an ETag").to_string();
    assert_eq!(etag_of(&listed), common::scope_version_in(&door.store.inner, &scope_of("s1")));
    door.store.take();

    let poll = answer(&door, &get(&alpha("sync-state")).header("if-none-match", &tag), Some(&alice()));

    assert_eq!(poll.status, 304);
    assert!(poll.body.is_empty());
    assert!(door.store.calls().reads.is_empty(), "no document was read: {:?}", door.store.calls().reads);

    // The route itself does not look at `If-None-Match`: that did not change.
    let again = answer(&door, &get(&alpha("specs")).header("if-none-match", &tag), Some(&alice()));
    assert_eq!((again.status, header(&again, "etag")), (200, Some(tag.as_str())));
}

#[test]
fn the_last_change_of_imported_specs_is_the_one_of_the_source() {
    // Scenario「匯入之後值不變」（verb-contract）：the store dates every imported
    // document at the import, and the list still gives the day in the `@trace`.
    let caller = Caller { identity: alice(), scope: scope_of("s1") };
    let listed = |door: &Door| {
        let execution = door.kit.run(&caller, detailed_spec_list()).expect("the detailed list");
        let speclink_core::command::CommandOutcome::List(speclink_core::command::ListOutcome::Sections {
            specs: Some(specs), ..
        }) = execution.outcome
        else {
            panic!("expected a list outcome with the specs section");
        };
        specs
    };
    let source = door(one_repo());
    with_listed_specs(&source);

    let target = door(one_repo());
    let imported = import(&target, keyed(&[("specs/auth/spec.md", LISTED_AUTH), ("specs/search/spec.md", LISTED_SEARCH)]));
    assert_eq!(imported.status, 200, "{:?}", String::from_utf8_lossy(&imported.body));

    let specs = listed(&target);
    assert_eq!((&specs[0]["lastChange"], &specs[0]["lastChangeDate"]), (&json!("add-sso"), &json!("2026-11-20")));
    assert_eq!(specs, listed(&source));
}

#[test]
fn a_hook_refusal_of_the_specs_route_is_409_and_the_store_reads_nothing() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("list", "not today")));
    with_listed_specs(&door);

    let (status, reason, message) = error(&answer(&door, &get(&alpha("specs")), Some(&alice())));

    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "not today"));
    let calls = door.store.calls();
    assert!(calls.reads.is_empty(), "a refused list reads no document: {:?}", calls.reads);
    assert!(calls.lists.iter().all(|prefix| !prefix.starts_with("specs")), "and lists no spec: {:?}", calls.lists);
}

#[test]
fn the_specs_route_without_an_identity_is_401() {
    let door = door(one_repo());
    with_listed_specs(&door);
    let (status, reason, _) = error(&answer(&door, &get(&alpha("specs")), None));
    assert_eq!((status, reason.as_str()), (401, "permission_denied"));
    assert!(door.store.calls().is_empty());
}


// ======================================================================
// 入口提供這個範圍的技能 (spec host-kit; design D2, D3)
// ======================================================================

use speclink_core::config::{CustomTool, Invocation};
use speclink_core::init::{managed_skills, ASSET_VERSION};
use speclink_core::skills::{RenderTarget, SpecLocation, Tool};
use speclink_protocol::skills::{SkillEntry, SkillsResponse};

const WORKTREE_ON: &str = "schema: spec-driven\nworktree: true\n";
const WORKTREE_SKILLS: [&str; 2] = ["apply-with-worktree", "worktree-merge"];

/// A door on project alpha whose scope s1 holds `config` as its workflow config.
fn door_with_config(options: HostKitOptions, config: Option<&str>) -> Door {
    let door = door(options);
    if let Some(config) = config {
        seed(&door, "s1", &[("config.yaml", config)]);
    }
    door
}

/// The door's answer to a skills request with `body`, which must be a 200.
fn skills_of(door: &Door, body: Value) -> SkillsResponse {
    let response = answer(door, &send(Method::Post, &alpha("skills"), body), Some(&alice()));
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    serde_json::from_slice(&response.body).expect("a skills response")
}

fn names(skills: &[SkillEntry]) -> Vec<&str> {
    skills.iter().map(|s| s.name.as_str()).collect()
}

/// What the Engine generates for `target` in a checkout without the spec
/// folder: (skill name, SKILL.md text), sorted by name.
fn engine_skills(target: RenderTarget, worktree_on: bool) -> Vec<(String, String)> {
    let mut skills: Vec<(String, String)> =
        managed_skills(target, worktree_on, speclink_core::workspace::DEFAULT_SPEC_DIR, SpecLocation::Elsewhere)
            .into_iter()
            .map(|(dir, content)| (dir.trim_start_matches("speclink-").to_string(), content))
            .collect();
    skills.sort();
    skills
}

fn sha256_of_lf(text: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("sha256:{:x}", Sha256::digest(text.replace("\r\n", "\n").as_bytes()))
}

#[test]
fn skills_with_the_worktree_policy_on_have_the_two_worktree_skills() {
    let door = door_with_config(one_repo(), Some(WORKTREE_ON));
    let response = skills_of(&door, json!({ "targets": [{ "tool": "claude" }] }));
    let got = names(&response.targets[0].skills);
    for skill in WORKTREE_SKILLS {
        assert!(got.contains(&skill), "{skill}: {got:?}");
    }
}

#[test]
fn skills_without_a_workflow_config_have_every_skill_but_the_two_worktree_ones() {
    let door = door(one_repo());
    let response = skills_of(&door, json!({ "targets": [{ "tool": "claude" }] }));
    assert_eq!(response.targets.len(), 1);
    assert_eq!(response.targets[0].tool, "claude");
    let got = names(&response.targets[0].skills);
    let expected = engine_skills(RenderTarget::Builtin(Tool::Claude), false);
    assert_eq!(got, expected.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), "sorted by name");
    for skill in WORKTREE_SKILLS {
        assert!(!got.contains(&skill), "{skill}: {got:?}");
    }
    assert!(got.contains(&"apply") && got.contains(&"discuss"), "{got:?}");
}

#[test]
fn skills_keep_the_two_worktree_skills_when_the_workflow_config_cannot_be_parsed() {
    let door = door_with_config(one_repo(), Some("schema: [unclosed\n"));
    let got = skills_of(&door, json!({ "targets": [{ "tool": "claude" }] }));
    for skill in WORKTREE_SKILLS {
        assert!(names(&got.targets[0].skills).contains(&skill), "{skill}");
    }
}

#[test]
fn skills_follow_the_scopes_config_and_not_the_process_environment() {
    // The engine's own rule: generation never reads SPECLINK_WORKTREE.
    // Two scopes of one door answer by their own config.
    let door = door(two_repos());
    seed(&door, "s2", &[("config.yaml", WORKTREE_ON)]);
    let ask = |repo: &str| {
        let req = send(Method::Post, &alpha("skills"), json!({ "targets": [{ "tool": "claude" }] }))
            .header("x-speclink-repo", repo);
        let response: SkillsResponse = serde_json::from_slice(&answer(&door, &req, Some(&alice())).body).unwrap();
        response.targets[0].skills.iter().any(|s| s.name == "worktree-merge")
    };
    assert!(!ask("web"), "s1 has no config");
    assert!(ask("api"), "s2 turned the policy on");
}

#[test]
fn skills_a_host_lists_are_the_only_ones_given() {
    let options = HostKitOptions { skills: Some(vec!["discuss".into(), "propose".into()]), ..one_repo() };
    let door = door_with_config(options, Some(WORKTREE_ON));
    let got = skills_of(&door, json!({ "targets": [{ "tool": "claude" }] }));
    assert_eq!(names(&got.targets[0].skills), ["discuss", "propose"]);
}

#[test]
fn skills_a_host_lists_still_follow_the_tool_and_the_worktree_policy() {
    let listed = vec!["analyze".to_string(), "discuss".to_string(), "worktree-merge".to_string()];
    let door = door(HostKitOptions { skills: Some(listed), ..one_repo() });
    let got = skills_of(&door, json!({ "targets": [{ "tool": "claude" }, { "tool": "codex" }] }));
    assert_eq!(names(&got.targets[0].skills), ["analyze", "discuss"], "the policy is off");
    assert_eq!(names(&got.targets[1].skills), ["discuss"], "analyze is for Claude only");
}

#[test]
fn skills_for_claude_only_are_not_given_to_another_tool() {
    let door = door(one_repo());
    let got = skills_of(&door, json!({ "targets": [{ "tool": "codex" }, { "tool": "claude" }] }));
    assert_eq!(
        got.targets.iter().map(|t| t.tool.as_str()).collect::<Vec<_>>(),
        ["codex", "claude"],
        "the targets keep the request's order"
    );
    assert!(!names(&got.targets[0].skills).contains(&"analyze"));
    assert!(names(&got.targets[1].skills).contains(&"analyze"));
}

#[test]
fn skills_without_contents_carry_a_name_and_a_digest_only() {
    let door = door(one_repo());
    let response = answer(&door, &send(Method::Post, &alpha("skills"), json!({ "targets": [{ "tool": "claude" }] })), Some(&alice()));
    let body = json(&response);
    assert_eq!(body["version"], ASSET_VERSION);
    let skills = body["targets"][0]["skills"].as_array().expect("skills");
    assert!(!skills.is_empty());
    for skill in skills {
        assert_eq!(keys(skill), ["digest", "name"], "{skill}");
    }
    let expected = engine_skills(RenderTarget::Builtin(Tool::Claude), false);
    for (skill, (name, content)) in skills.iter().zip(&expected) {
        assert_eq!(skill["name"], name.as_str());
        assert_eq!(skill["digest"], sha256_of_lf(content), "{name}");
    }
}

#[test]
fn skills_with_contents_are_the_engines_render_for_a_checkout_without_the_spec_folder() {
    let door = door_with_config(one_repo(), Some(WORKTREE_ON));
    let got = skills_of(&door, json!({ "targets": [{ "tool": "claude" }], "contents": true }));
    assert_eq!(got.version, ASSET_VERSION);
    let declared = json(&answer(&door, &get(&alpha("binding")), Some(&alice())))["capabilities"]["skills"]["version"]
        .as_str()
        .expect("the handshake declares the version")
        .to_string();
    let expected = engine_skills(RenderTarget::Builtin(Tool::Claude), true);
    assert_eq!(got.targets[0].skills.len(), expected.len());
    for (skill, (name, content)) in got.targets[0].skills.iter().zip(&expected) {
        let text = skill.content.as_deref().unwrap_or_else(|| panic!("{name} has its text"));
        assert_eq!((skill.name.as_str(), text), (name.as_str(), content.as_str()));
        assert_eq!(skill.digest, sha256_of_lf(text), "{name}: the digest is of the text sent");
        assert!(text.contains(&format!("  version: \"{declared}\"\n")), "{name}: the frontmatter version");
    }
    let apply = got.targets[0].skills.iter().find(|s| s.name == "apply").unwrap().content.as_deref().unwrap();
    assert!(!apply.contains("speclink/changes/"), "apply names no path in the spec folder");
}

#[test]
fn skills_of_a_custom_tool_are_the_neutral_tool_call_render() {
    let door = door(one_repo());
    let target = json!({ "tool": "my-agent", "custom": { "invocation": "tool-call" } });
    let got = skills_of(&door, json!({ "targets": [target], "contents": true }));
    assert_eq!(got.targets[0].tool, "my-agent");
    let custom = CustomTool {
        name: "my-agent".into(),
        skills_dir: String::new(),
        instructions_file: None,
        invocation: Invocation::ToolCall,
    };
    let expected = engine_skills(RenderTarget::Custom(&custom), false);
    let texts: Vec<(&str, &str)> =
        got.targets[0].skills.iter().map(|s| (s.name.as_str(), s.content.as_deref().unwrap())).collect();
    assert_eq!(texts, expected.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect::<Vec<_>>());
    assert!(!names(&got.targets[0].skills).contains(&"analyze"), "a custom tool is not Claude");

    let apply = texts.iter().find(|(name, _)| *name == "apply").unwrap().1;
    let after_frontmatter = apply.splitn(3, "---\n").nth(2).expect("a frontmatter").trim_start();
    assert!(
        after_frontmatter.starts_with("## Invocation\n\nThis harness executes speclink verbs by calling the speclink tool"),
        "the text opens with the tool-call note: {:?}",
        &after_frontmatter[..120.min(after_frontmatter.len())]
    );
    assert!(apply.contains("speclink-archive") && !apply.contains("/speclink-archive"), "another skill is named `speclink-<name>`");

    let cli = skills_of(&door, json!({ "targets": [{ "tool": "my-agent", "custom": { "invocation": "cli" } }], "contents": true }));
    let cli_apply = cli.targets[0].skills.iter().find(|s| s.name == "apply").unwrap().content.clone().unwrap();
    assert!(cli_apply.contains("executes speclink verbs as shell commands"), "the cli note");
}

#[test]
fn skills_are_given_to_a_caller_who_cannot_write_and_nothing_is_committed() {
    let door = door(switches(false, false));
    with_demo(&door);
    let got = skills_of(&door, json!({ "targets": [{ "tool": "claude" }], "contents": true }));
    assert!(!got.targets[0].skills.is_empty());
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn skills_are_the_same_for_every_caller_of_one_scope() {
    let door = door_with_config(one_repo(), Some(WORKTREE_ON));
    let body = json!({ "targets": [{ "tool": "claude" }, { "tool": "codex" }], "contents": true });
    let bob = Identity::new("u_7", "Bob").unwrap();
    let as_alice = answer(&door, &send(Method::Post, &alpha("skills"), body.clone()), Some(&alice()));
    let as_bob = answer(&door, &send(Method::Post, &alpha("skills"), body), Some(&bob));
    assert_eq!(as_alice.body, as_bob.body);
}

#[test]
fn skills_a_host_lists_must_be_ones_the_engine_has() {
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()));
    let options = HostKitOptions { skills: Some(vec!["discuss".into(), "no-such-skill".into()]), ..one_repo() };
    let Err(error) = HostKit::with_options(store, Hooks::default(), options) else {
        panic!("a kit with an unknown skill name is not built");
    };
    assert_eq!(error.names(), ["no-such-skill"]);
    let message = error.to_string();
    assert!(message.contains("no-such-skill"), "{message}");
    assert!(!message.contains("'discuss'"), "a known name is not listed as unknown: {message}");
}

#[test]
fn the_handshake_declares_the_skill_template_version() {
    let door = door(one_repo());
    let caps = json(&answer(&door, &get(&alpha("binding")), Some(&alice())))["capabilities"].clone();
    assert_eq!(caps["skills"], json!({ "version": ASSET_VERSION }), "{caps}");
}

#[test]
fn skills_requests_that_name_nothing_the_door_can_render_are_400() {
    let door = door(one_repo());
    for (body, names_it) in [
        (json!({ "targets": [] }), "targets"),
        (json!({ "targets": [{ "tool": "emacs" }] }), "emacs"),
        (json!({ "targets": [{ "tool": "claude" }, { "tool": "emacs" }] }), "emacs"),
        (json!({ "targets": [{ "tool": "my-agent", "custom": { "invocation": "telepathy" } }] }), "telepathy"),
        (json!({ "targets": [{ "tool": "claude", "custom": { "invocation": "cli" } }] }), "claude"),
        (json!({ "targets": [{ "tool": "Not A Name", "custom": { "invocation": "cli" } }] }), "Not A Name"),
        (json!({}), "targets"),
    ] {
        let (status, reason, message) =
            error(&answer(&door, &send(Method::Post, &alpha("skills"), body.clone()), Some(&alice())));
        assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{body}");
        assert!(message.contains(names_it), "{body}: {message}");
    }
    assert!(door.store.calls().commits.is_empty());
}

// --- sharp-edges audit of the skills route ---

#[test]
fn audit_a_skills_request_cannot_ask_for_more_targets_than_a_checkout_can_have() {
    // Every target is a render of the whole skill set: the number a caller can ask for is bounded.
    let door = door(one_repo());
    let target = |i: usize| json!({ "tool": format!("agent-{i}"), "custom": { "invocation": "cli" } });
    let at_the_limit: Vec<Value> = (0..32).map(target).collect();
    assert_eq!(skills_of(&door, json!({ "targets": at_the_limit })).targets.len(), 32);

    let over: Vec<Value> = (0..33).map(target).collect();
    let (status, reason, message) =
        error(&answer(&door, &send(Method::Post, &alpha("skills"), json!({ "targets": over })), Some(&alice())));
    assert_eq!((status, reason.as_str()), (400, "invalid_argument"));
    assert!(message.contains("32"), "{message}");
}

#[test]
fn audit_an_empty_skill_list_builds_no_kit() {
    // A kit that gives no skill would have every checkout that updates from it lose its
    // skills. A host that wants every skill leaves the list out.
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()));
    let options = HostKitOptions { skills: Some(Vec::new()), ..one_repo() };
    let Err(error) = HostKit::with_options(store, Hooks::default(), options) else {
        panic!("a kit with an empty skill list is not built");
    };
    assert!(error.names().is_empty());
    assert!(error.to_string().contains("empty"), "{error}");
}

#[test]
fn audit_the_skills_route_reads_the_callers_scope_only_and_one_document() {
    let door = door(two_repos());
    seed(&door, "s2", &[("config.yaml", WORKTREE_ON)]);
    let req = send(Method::Post, &alpha("skills"), json!({ "targets": [{ "tool": "claude" }], "contents": true }))
        .header("x-speclink-repo", "web");
    let response = answer(&door, &req, Some(&alice()));
    assert_eq!(response.status, 200);
    assert!(!String::from_utf8_lossy(&response.body).contains("speclink-worktree-merge\n"), "s2's policy is not s1's");
    let calls = door.store.calls();
    assert!(calls.lists.is_empty() && calls.commits.is_empty(), "{calls:?}");
    let read: Vec<&str> = calls.reads.iter().flatten().map(|(key, _)| key.as_str()).collect();
    assert_eq!(read, ["config.yaml"], "one read, of the workflow config");
}

#[test]
fn audit_a_project_that_is_not_the_callers_gives_no_skills() {
    let door = door(one_repo());
    let req = send(Method::Post, &format!("{API}/projects/beta/skills"), json!({ "targets": [{ "tool": "claude" }] }));
    assert_eq!(answer(&door, &req, Some(&alice())).status, 404);
    assert!(door.store.calls().is_empty(), "the store was not called");
}

// ======================================================================
// 範圍的匯出與匯入 (import-export-on-port, design D3–D5): the two routes,
// the two bundle versions, the write switch and the size limit.
// ======================================================================

use speclink_host::projection::content_digest;

const MIB: usize = 1024 * 1024;

/// A keyed (second version) bundle of `docs`.
fn keyed(docs: &[(&str, &str)]) -> Value {
    let documents: Vec<Value> = docs
        .iter()
        .map(|(key, content)| json!({ "key": key, "content": content, "digest": content_digest(content) }))
        .collect();
    json!({ "formatVersion": 2, "documents": documents })
}

/// A first-version bundle of `documents`, for project alpha, repo web.
fn by_kind(documents: &[(Value, &str)]) -> Value {
    let documents: Vec<Value> = documents
        .iter()
        .map(|(document, content)| json!({ "document": document, "content": content, "digest": content_digest(content) }))
        .collect();
    json!({
        "formatVersion": 1,
        "scope": { "project": "alpha", "repo": "web" },
        "projectRevision": 27,
        "documents": documents,
    })
}

const THREE: &[(&str, &str)] =
    &[("changes/demo/.meta.yaml", META), ("changes/demo/tasks.md", OPEN_TASKS), ("config.yaml", CONFIG)];

fn import(door: &Door, body: Value) -> HttpResponse {
    answer(door, &send(Method::Post, &alpha("import"), body), Some(&alice()))
}

fn export(door: &Door) -> HttpResponse {
    answer(door, &get(&alpha("export")), Some(&alice()))
}

/// Every key of scope `scope` of the door's store.
fn stored(door: &Door, scope: &str) -> Vec<String> {
    use speclink_store_port::{KeyPrefix, StorePort};
    let listing = door.store.inner.list(&scope_of(scope), &KeyPrefix::new("").unwrap()).unwrap();
    listing.entries.into_iter().map(|entry| entry.key.as_str().to_string()).collect()
}

fn limited(limit: usize) -> HostKitOptions {
    HostKitOptions { import_limit_bytes: Some(limit), ..one_repo() }
}

#[test]
fn a_keyed_bundle_imports_into_an_empty_scope_and_answers_the_count_and_the_version() {
    let door = door(one_repo());

    let response = import(&door, keyed(THREE));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert_eq!(keys(&body), ["documents", "scopeVersion"]);
    assert_eq!(body["documents"], json!(3));
    assert_eq!(body["scopeVersion"].as_u64(), Some(etag_of(&response)));
    assert_eq!(stored(&door, "s1"), ["changes/demo/.meta.yaml", "changes/demo/tasks.md", "config.yaml"]);
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some(CONFIG));
    assert_eq!(door.store.calls().commits.len(), 1);
    // What was imported is what the read routes give.
    let listed = json(&answer(&door, &get(&alpha("changes")), Some(&alice())));
    assert_eq!(listed["changes"][0]["name"], "demo");
}

#[test]
fn a_first_version_bundle_keeps_the_answer_shape_it_always_had() {
    let door = door(one_repo());
    let documents = [
        (json!({ "type": "changeMeta", "change": "demo" }), META),
        (json!({ "type": "changeArtifact", "change": "demo", "artifact": "tasks.md" }), OPEN_TASKS),
        (json!({ "type": "workflowConfig" }), CONFIG),
    ];

    let response = import(&door, by_kind(&documents));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert_eq!(keys(&body), ["documents", "projectRevision"]);
    assert_eq!(body["projectRevision"].as_u64(), Some(etag_of(&response)));
    let expected: Vec<Value> =
        documents.iter().map(|(document, _)| json!({ "document": document, "outcome": "created" })).collect();
    assert_eq!(body["documents"], json!(expected));
    assert_eq!(stored(&door, "s1"), ["changes/demo/.meta.yaml", "changes/demo/tasks.md", "config.yaml"]);
}

#[test]
fn a_format_version_the_door_does_not_know_is_refused_and_the_scope_is_unchanged() {
    let door = door(one_repo());
    let mut body = keyed(THREE);
    body["formatVersion"] = json!(3);

    let (status, reason, message) = error(&import(&door, body));

    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("format version"), "{message}");
    assert!(door.store.calls().is_empty(), "the store was called");
}

#[test]
fn an_export_answers_the_keyed_bundle_and_it_imports_as_it_is_into_another_scope() {
    let source = door(one_repo());
    seed(&source, "s1", THREE);

    let response = export(&source);

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let body = json(&response);
    assert_eq!(keys(&body), ["documents", "formatVersion", "scopeVersion"]);
    assert_eq!(body["formatVersion"], json!(2));
    assert_eq!(body["scopeVersion"].as_u64(), Some(etag_of(&response)));
    let documents = body["documents"].as_array().expect("documents");
    let listed: Vec<&str> = documents.iter().map(|doc| doc["key"].as_str().expect("a key")).collect();
    assert_eq!(listed, ["changes/demo/.meta.yaml", "changes/demo/tasks.md", "config.yaml"], "in key order");
    for doc in documents {
        assert_eq!(keys(doc), ["content", "digest", "key"]);
        assert_eq!(doc["digest"], json!(content_digest(doc["content"].as_str().expect("content"))));
    }
    assert!(source.store.calls().commits.is_empty(), "an export commits nothing");

    // The answer, as it is, is an import request.
    let target = door(one_repo());
    let imported = import(&target, body);
    assert_eq!(imported.status, 200, "{:?}", String::from_utf8_lossy(&imported.body));
    assert_eq!(json(&imported)["documents"], json!(3));
    assert_eq!(content(&target, "s1", "changes/demo/tasks.md").as_deref(), Some(OPEN_TASKS));
}

#[test]
fn without_write_the_import_and_the_export_are_403_and_the_store_is_not_called() {
    let door = door(switches(false, false));
    seed(&door, "s1", THREE);

    for response in [import(&door, keyed(THREE)), export(&door)] {
        let (status, reason, message) = error(&response);
        assert_eq!((status, reason.as_str()), (403, "permission_denied"));
        assert_eq!(message, "your role in project 'alpha' is reader; this action needs the editor role");
    }
    // HEAD takes the GET route, and its switch with it.
    assert_eq!(answer(&door, &request(Method::Head, &alpha("export")), Some(&alice())).status, 403);
    assert!(door.store.calls().is_empty(), "the store was called");
}

#[test]
fn a_body_over_the_default_limit_is_413_before_it_is_parsed_and_the_store_is_not_called() {
    let door = door(one_repo());
    let mut req = request(Method::Post, &alpha("import"));
    // Not JSON at all: a body over the limit is never parsed.
    req.body = vec![b'x'; 33 * MIB];

    let (status, reason, message) = error(&answer(&door, &req, Some(&alice())));

    assert_eq!((status, reason.as_str()), (413, "refused"));
    assert!(message.contains("33554432"), "the limit, in bytes: {message}");
    assert!(door.store.calls().is_empty(), "the store was called");

    // Exactly the limit is parsed (and here refused for what it is).
    req.body.truncate(32 * MIB);
    assert_eq!(answer(&door, &req, Some(&alice())).status, 400);
}

#[test]
fn a_host_that_raises_the_limit_takes_an_import_over_the_default() {
    let door = door(limited(128 * MIB));
    let large = "x".repeat(40 * MIB);

    let response = import(&door, keyed(&[("specs/large/spec.md", &large)]));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body[..response.body.len().min(300)]));
    assert_eq!(json(&response)["documents"], json!(1));
    assert_eq!(content(&door, "s1", "specs/large/spec.md").map(|text| text.len()), Some(40 * MIB));
}

#[test]
fn a_host_that_lowers_the_limit_refuses_a_body_over_it() {
    let door = door(limited(MIB));
    let large = "x".repeat(2 * MIB);

    let (status, reason, _) = error(&import(&door, keyed(&[("specs/large/spec.md", &large)])));

    assert_eq!((status, reason.as_str()), (413, "refused"));
    assert!(door.store.calls().is_empty(), "the store was called");
}

#[test]
fn an_export_is_not_held_to_the_import_limit() {
    let door = door(limited(MIB));
    let large = "x".repeat(MIB);
    let docs: Vec<(String, &str)> = (0..5).map(|i| (format!("specs/large-{i}/spec.md"), large.as_str())).collect();
    let docs: Vec<(&str, &str)> = docs.iter().map(|(key, content)| (key.as_str(), *content)).collect();
    seed(&door, "s1", &docs);

    let response = export(&door);

    assert_eq!(response.status, 200);
    assert!(response.body.len() > 5 * MIB);
    assert_eq!(json(&response)["documents"].as_array().map(Vec::len), Some(5));
}

#[test]
fn a_bundle_that_is_not_valid_is_400_and_names_its_key() {
    let wrong_digest = json!({
        "formatVersion": 2,
        "documents": [{ "key": "config.yaml", "content": CONFIG, "digest": "sha256:0000" }],
    });
    let twice = keyed(&[("config.yaml", CONFIG), ("config.yaml", META)]);
    let no_key = by_kind(&[(json!({ "type": "changeMeta", "change": "a/b" }), META)]);
    let rows = [
        ("a digest that is not the content's", wrong_digest, "config.yaml"),
        ("a key outside the naming rules", keyed(&[("secrets/token", "x")]), "secrets/token"),
        ("a key with a '..' segment", keyed(&[("changes/../config.yaml", "x")]), "changes/../config.yaml"),
        ("a key that appears twice", twice, "config.yaml"),
        ("a first-version document with no key", no_key, "a/b"),
    ];
    for (case, body, named) in rows {
        let door = door(one_repo());
        let (status, reason, message) = error(&import(&door, body));
        assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{case}: {message}");
        assert!(message.contains(named), "{case}: {message}");
        assert!(door.store.calls().is_empty(), "{case}: the store was called");
    }
}

#[test]
fn a_scope_that_holds_a_document_refuses_the_import_and_stays_as_it_was() {
    let door = door(one_repo());
    seed(&door, "s1", &[("config.yaml", "schema: other\n")]);

    let (status, reason, message) = error(&import(&door, keyed(THREE)));

    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("create-new"), "{message}");
    assert!(door.store.calls().commits.is_empty(), "no commit");
    assert_eq!(stored(&door, "s1"), ["config.yaml"]);
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some("schema: other\n"));
}

#[test]
fn a_first_version_bundle_for_another_scope_is_refused() {
    let door = door(one_repo());
    let mut body = by_kind(&[(json!({ "type": "workflowConfig" }), CONFIG)]);
    body["scope"] = json!({ "project": "alpha", "repo": "api" });

    let (status, reason, message) = error(&import(&door, body.clone()));

    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("alpha/api") && message.contains("alpha/web"), "{message}");
    assert!(door.store.calls().is_empty(), "the store was called");

    // The names come from the body: the message cuts them.
    body["scope"] = json!({ "project": "p".repeat(100_000), "repo": "r\n".repeat(100_000) });
    let (status, _, message) = error(&import(&door, body));
    assert_eq!(status, 409);
    assert!(message.len() < 600 && !message.contains('\n'), "{} bytes", message.len());
}

#[test]
fn an_export_of_a_scope_that_never_stops_changing_is_503_and_says_why() {
    let store = Arc::new(common::Recorder::never_still());
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).expect("no skill list");
    let door = Door { kit, store };
    seed(&door, "s1", THREE);

    let (status, reason, message) = error(&export(&door));

    assert_eq!((status, reason.as_str()), (503, "unavailable"));
    assert!(message.contains("changed during") && message.contains("try again"), "{message}");
}

#[test]
fn a_body_that_is_not_a_bundle_keeps_the_statuses_the_import_always_gave() {
    let door = door(one_repo());
    let mut no_version = keyed(THREE);
    no_version.as_object_mut().unwrap().remove("formatVersion");
    let mut selector = keyed(THREE);
    selector["mode"] = json!("overwrite");
    let mut first_selector = by_kind(&[(json!({ "type": "workflowConfig" }), CONFIG)]);
    first_selector["mode"] = json!("overwrite");
    let mut no_scope = by_kind(&[(json!({ "type": "workflowConfig" }), CONFIG)]);
    no_scope.as_object_mut().unwrap().remove("scope");
    let unknown_kind = by_kind(&[(json!({ "type": "workflowConfig" }), CONFIG), (json!({ "type": "mystery" }), "x")]);

    for (case, body) in [
        ("no format version", no_version),
        ("a mode field on a keyed bundle", selector),
        ("a mode field on a first-version bundle", first_selector),
        ("a first-version bundle with no scope", no_scope),
        ("a first-version document of a kind outside the nine", unknown_kind),
    ] {
        let (status, reason, _) = error(&import(&door, body));
        assert_eq!((status, reason.as_str()), (422, "invalid_argument"), "{case}");
    }

    let mut not_json = request(Method::Post, &alpha("import"));
    not_json.body = b"{formatVersion: 2".to_vec();
    assert_eq!(error(&answer(&door, &not_json, Some(&alice()))).0, 400);
    assert!(door.store.calls().is_empty(), "the store was called");
}

#[test]
fn the_import_and_the_export_go_through_the_hooks() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("scope-import", "搬移凍結中")));

    let (status, reason, message) = error(&import(&door, keyed(THREE)));

    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "搬移凍結中"));
    let bytes = META.len() + OPEN_TASKS.len() + CONFIG.len();
    assert_eq!(
        seen.asked.lock().unwrap().clone(),
        vec![("scope-import".to_string(), json!({ "documents": 3, "bytes": bytes, "mode": "create", "dryRun": false }))],
        "the count, the bytes and the door's one mode, and no content"
    );
    assert!(seen.watched.lock().unwrap().is_empty());
    assert!(stored(&door, "s1").is_empty(), "the scope is unchanged");

    // Allowed, the import lands and the after hook watches it; the export is
    // asked about under its own name.
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("scope-export", "不開放匯出")));
    assert_eq!(import(&door, keyed(THREE)).status, 200);
    assert_eq!(
        seen.watched.lock().unwrap().clone(),
        vec![("scope-import".to_string(), vec!["scope-imported".to_string()])]
    );
    let (status, reason, message) = error(&export(&door));
    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "不開放匯出"));
    assert_eq!(seen.asked.lock().unwrap().last().cloned(), Some(("scope-export".to_string(), json!({}))));
}

#[test]
fn a_body_that_asks_for_a_replace_or_a_dry_run_is_422_and_neither_the_store_nor_the_hook_is_called() {
    // spec host-kit「經 HTTP 入口帶 mode 或 dryRun 的請求照舊被拒絕」: the door
    // has the create mode only, and a field no bundle has is not read as an
    // option. It is refused as any other such field is.
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    seed(&door, "s1", &[("config.yaml", "schema: other\n")]);
    let mut other_field = keyed(THREE);
    other_field["extra"] = json!(1);
    let unknown_field = error(&import(&door, other_field));
    assert_eq!((unknown_field.0, unknown_field.1.as_str()), (422, "invalid_argument"));

    for (field, value) in [("mode", json!("replace")), ("dryRun", json!(true))] {
        let mut body = keyed(THREE);
        body[field] = value;

        let (status, reason, _) = error(&import(&door, body));

        assert_eq!((status, reason.as_str()), (unknown_field.0, unknown_field.1.as_str()), "{field}");
    }
    assert!(seen.asked.lock().unwrap().is_empty(), "the before hook was asked");
    assert!(door.store.calls().is_empty(), "the store was called");
    assert_eq!(stored(&door, "s1"), ["config.yaml"]);
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some("schema: other\n"));
}

#[test]
fn an_import_through_the_door_into_a_scope_that_holds_a_document_is_asked_about_as_a_create() {
    // spec host-kit「經 HTTP 入口的匯入一律是建立模式」.
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    seed(&door, "s1", &[("config.yaml", "schema: other\n")]);

    let (status, reason, message) = error(&import(&door, keyed(THREE)));

    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert!(message.contains("create-new"), "{message}");
    let asked = seen.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!((&asked[0].1["mode"], &asked[0].1["dryRun"]), (&json!("create"), &json!(false)));
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some("schema: other\n"));
}

// ======================================================================
// 釋放認領與認領記錄的讀取（claim-release-and-output；server-verb-api
// 「claim 釋放端點」、client-protocol「認領的識別與時間欄位及釋放回應」）
// ======================================================================

const CLAIM_KEYS: [&str; 3] = ["claimedBy", "claimedById", "claimedAt"];
const HELD_META: &str =
    "schema: spec-driven\nclaimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice\nclaimed_by_id: u_1\n";

fn bob() -> Identity {
    Identity::new("u_7", "Bob").unwrap()
}

/// Change `demo` on scope s1 with this metadata document.
fn with_demo_meta(door: &Door, meta: &str) {
    seed(door, "s1", &[("changes/demo/.meta.yaml", meta), ("changes/demo/tasks.md", OPEN_TASKS), ("config.yaml", CONFIG)]);
}

/// `demo` as the list and the single read answer it, in that order.
fn demo_reads(door: &Door) -> [Value; 2] {
    let list = json(&answer(door, &get(&alpha("changes")), Some(&bob())));
    let listed = list["changes"]
        .as_array()
        .and_then(|changes| changes.iter().find(|c| c["name"] == "demo"))
        .unwrap_or_else(|| panic!("demo is listed: {list}"))
        .clone();
    [listed, json(&answer(door, &get(&alpha("changes/demo")), Some(&bob())))]
}

fn release_claim(door: &Door, change: &str, identity: &Identity) -> HttpResponse {
    answer(door, &request(Method::Delete, &alpha(&format!("changes/{change}/claim"))), Some(identity))
}

#[test]
fn a_claim_with_an_identifier_is_in_both_reads_with_its_identifier_and_time() {
    // Scenario「帶識別的認領出現在兩個讀取回應」：例子裡的值原樣帶出。
    let door = door(one_repo());
    with_demo_meta(&door, HELD_META);
    for read in demo_reads(&door) {
        assert_eq!(read["claimedBy"], "Alice", "{read}");
        assert_eq!(read["claimedById"], "u_1", "{read}");
        assert_eq!(read["claimedAt"], "2026-11-18T10:00:00+00:00", "the time as written, not its date: {read}");
    }

    // 經入口認領：識別是宿主給的身分，時間是寫入時的時戳。
    let door = self::door(one_repo());
    with_demo(&door);
    assert_eq!(answer(&door, &request(Method::Post, &alpha("changes/demo/claim")), Some(&alice())).status, 200);
    for read in demo_reads(&door) {
        assert_eq!((&read["claimedBy"], &read["claimedById"]), (&json!("Alice"), &json!("u_42")), "{read}");
        let at = read["claimedAt"].as_str().unwrap_or_else(|| panic!("a claim time: {read}"));
        chrono::DateTime::parse_from_rfc3339(at).unwrap_or_else(|e| panic!("{at}: {e}"));
    }
}

#[test]
fn a_claim_without_an_identifier_has_no_claimed_by_id_and_an_unclaimed_change_has_none_of_the_three() {
    let door = door(one_repo());
    with_demo_meta(&door, "schema: spec-driven\nclaimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice <a@example.com>\n");
    for read in demo_reads(&door) {
        assert_eq!(read["claimedBy"], "Alice <a@example.com>", "{read}");
        assert_eq!(read["claimedAt"], "2026-11-18T10:00:00+00:00", "{read}");
        assert!(read.get("claimedById").is_none(), "{read}");
    }

    let door = self::door(one_repo());
    with_demo(&door);
    for read in demo_reads(&door) {
        for key in CLAIM_KEYS {
            assert!(read.get(key).is_none(), "{key}: {read}");
        }
    }
}

#[test]
fn another_editor_releases_a_claim_and_the_reads_name_no_holder() {
    // Scenario「釋放落盤且讀取回應不再有認領人」。
    use speclink_host::commit::event_resource;
    use speclink_protocol::events::InvalidationScope;
    let door = door(one_repo());
    with_demo(&door);
    answer(&door, &request(Method::Post, &alpha("changes/demo/claim")), Some(&alice()));
    door.store.take();

    let response = release_claim(&door, "demo", &bob());

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response), json!({ "released": true, "previousHolder": "Alice" }));
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml").as_deref(), Some(META), "the other fields stay");
    // 一次提交，事件歸到這個變更。
    let commits = door.store.take().commits;
    assert_eq!(commits.len(), 1, "{commits:?}");
    let resources: Vec<(String, InvalidationScope, String)> = commits[0]
        .events()
        .iter()
        .map(|event| {
            let (scope, id) = event_resource(event.name(), event.payload());
            (event.name().to_string(), scope, id)
        })
        .collect();
    assert_eq!(resources, [("change-claim-released".to_string(), InvalidationScope::Change, "demo".to_string())]);
    for read in demo_reads(&door) {
        for key in CLAIM_KEYS {
            assert!(read.get(key).is_none(), "{key}: {read}");
        }
    }
    // 「server 重啟後讀取結果不變」：同一個 store 上重新建一個入口，讀到的一樣。
    let restarted = Door {
        kit: HostKit::with_options(door.store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill"),
        store: door.store.clone(),
    };
    for read in demo_reads(&restarted) {
        for key in CLAIM_KEYS {
            assert!(read.get(key).is_none(), "after a restart, {key}: {read}");
        }
    }
    // 釋放之後別人可以認領。
    let reclaimed = answer(&door, &request(Method::Post, &alpha("changes/demo/claim")), Some(&bob()));
    assert_eq!(json(&reclaimed)["claimedBy"], "Bob");
}

#[test]
fn releasing_an_unclaimed_change_is_200_with_nothing_released_and_no_commit() {
    let door = door(one_repo());
    with_demo(&door);
    let before = version_of(&door.store.inner, "s1");

    let response = release_claim(&door, "demo", &bob());

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response), json!({ "released": false }), "no previousHolder key");
    assert!(door.store.calls().commits.is_empty(), "no commit");
    assert_eq!(version_of(&door.store.inner, "s1"), before, "the scope version stays");
}

#[test]
fn a_reader_cannot_release_and_an_unknown_change_is_404() {
    let door = door(switches(false, false));
    with_demo_meta(&door, HELD_META);
    let (status, reason, _) = error(&release_claim(&door, "demo", &bob()));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml").as_deref(), Some(HELD_META), "the claim stays");
    assert!(door.store.calls().commits.is_empty(), "no commit");

    let door = self::door(one_repo());
    with_demo(&door);
    let (status, reason, message) = error(&release_claim(&door, "ghost", &bob()));
    assert_eq!((status, reason.as_str()), (404, "not_found"));
    assert!(message.contains("ghost"), "{message}");
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_hook_refusal_of_a_release_is_refused_with_the_hosts_reason() {
    // Scenario「掛鉤拒絕釋放」：掛鉤收到的命令名稱是 claim-release，參數含變更名稱。
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("claim-release", "只有認領的人可以釋放")));
    with_demo_meta(&door, HELD_META);

    let (status, reason, message) = error(&release_claim(&door, "demo", &bob()));

    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "只有認領的人可以釋放"));
    assert_eq!(seen.asked.lock().unwrap().clone(), vec![("claim-release".to_string(), json!({ "name": "demo" }))]);
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml").as_deref(), Some(HELD_META), "the claim stays");
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_release_over_metadata_that_changed_meanwhile_is_409_revision_conflict() {
    // 釋放和其他寫入端點走同一條樂觀並行規則：命令讀過 metadata 之後別人改了它，
    // 提交不落地，別人寫的內容留著。
    const OTHER: &str = "schema: spec-driven\nclaimed_at: 2026-11-18T11:00:00+00:00\nclaimed_by: Carol\n";
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()).before_first_commit(|inner| {
        common::write_in(inner, &scope_of("s1"), &[("changes/demo/.meta.yaml", OTHER)]);
    }));
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill");
    let door = Door { kit, store };
    with_demo_meta(&door, HELD_META);

    let (status, reason, _) = error(&release_claim(&door, "demo", &bob()));

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    assert_eq!(content(&door, "s1", "changes/demo/.meta.yaml").as_deref(), Some(OTHER), "the other write stays");
}

// ======================================================================
// Change language-replace-and-discuss-restore: PUT /language and
// POST /discussions/{slug}/restore (spec server-verb-api「詞彙文件寫入與討論搬回的端點」).
// ======================================================================

const ARCHIVED_TALK: &str = "---\nslug: talk\nstatus: concluded\ncreated: 2026-11-10\n---\n\n# Discussion: talk\n\n## Conclusion\n\n**Decision**: done  \n";

fn put_language(door: &Door, content: &str, identity: &Identity) -> HttpResponse {
    answer(door, &send(Method::Put, &alpha("language"), json!({ "content": content })), Some(identity))
}

fn restore_discussion(door: &Door, slug: &str, identity: &Identity) -> HttpResponse {
    answer(door, &request(Method::Post, &alpha(&format!("discussions/{slug}/restore"))), Some(identity))
}

/// One commit's events as (name, scope, resource id).
fn resources_of(commit: &speclink_store_port::Commit) -> Vec<(String, speclink_protocol::events::InvalidationScope, String)> {
    commit
        .events()
        .iter()
        .map(|event| {
            let (scope, id) = speclink_host::commit::event_resource(event.name(), event.payload());
            (event.name().to_string(), scope, id)
        })
        .collect()
}

#[test]
fn a_language_write_is_read_back_and_says_whether_it_created_the_document() {
    // Scenario「寫入詞彙文件後讀回」。
    use speclink_protocol::events::InvalidationScope;
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_demo(&door);

    let created = put_language(&door, "# Language\n", &alice());

    assert_eq!(created.status, 200, "{:?}", String::from_utf8_lossy(&created.body));
    assert_eq!(json(&created), json!({ "created": true }));
    let read = answer(&door, &get(&alpha("language")), Some(&alice()));
    assert_eq!(json(&read)["content"], "# Language\n");
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Language\n"), "it is in the store");
    // 一次提交；事件不指向任何一種資源，用戶端重新讀取全部。
    let commits = door.store.take().commits;
    assert_eq!(commits.len(), 1, "{commits:?}");
    assert_eq!(
        resources_of(&commits[0]),
        [("language-replaced".to_string(), InvalidationScope::Unknown("unknown".to_string()), String::new())]
    );

    // 「server 重啟後讀取結果不變」：同一個 store 上重新建一個入口，讀到的一樣。
    let restarted = Door {
        kit: HostKit::with_options(door.store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill"),
        store: door.store.clone(),
    };
    assert_eq!(json(&answer(&restarted, &get(&alpha("language")), Some(&alice())))["content"], "# Language\n");

    let replaced = put_language(&door, "# Language\n\n## 詞彙\n", &alice());
    assert_eq!(json(&replaced), json!({ "created": false }));
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Language\n\n## 詞彙\n"), "replaced whole");

    // 掛鉤看到命令名稱與內文的位元組數，看不到內文。
    let asked: Vec<(String, Value)> =
        seen.asked.lock().unwrap().iter().filter(|(command, _)| command == "language-replace").cloned().collect();
    assert_eq!(
        asked,
        vec![
            ("language-replace".to_string(), json!({ "bytes": 11 })),
            ("language-replace".to_string(), json!({ "bytes": 22 })),
        ]
    );
    let watched = seen.watched.lock().unwrap().clone();
    assert_eq!(watched.last(), Some(&("language-replace".to_string(), vec!["language-replaced".to_string()])));
}

#[test]
fn an_empty_language_write_is_400_and_a_readers_is_403() {
    // Scenario「空內容與 reader 被拒絕」：兩次之後詞彙文件都不變。
    let door = door(one_repo());
    seed(&door, "s1", &[("LANGUAGE.md", "# Old\n")]);
    for empty in ["  \n", "", "\n\t \r\n"] {
        let (status, reason, message) = error(&put_language(&door, empty, &alice()));
        assert_eq!((status, reason.as_str()), (400, "invalid_argument"), "{empty:?}: {message}");
        assert!(message.contains("empty"), "{message}");
    }
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Old\n"));
    assert!(door.store.calls().commits.is_empty(), "no commit");

    let reader = self::door(switches(false, false));
    seed(&reader, "s1", &[("LANGUAGE.md", "# Old\n")]);
    let (status, reason, _) = error(&put_language(&reader, "# New\n", &alice()));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&reader, "s1", "LANGUAGE.md").as_deref(), Some("# Old\n"));
    assert!(reader.store.calls().commits.is_empty(), "no commit");

    // A body without `content` is not a language write at all.
    let no_content = answer(&door, &send(Method::Put, &alpha("language"), json!({})), Some(&alice()));
    assert_eq!(error(&no_content).0, 400);
}

#[test]
fn an_editor_without_policy_write_writes_the_language_document() {
    // Scenario「沒有政策寫入權限的 editor 可以寫詞彙文件」：它不是政策鍵。
    let door = door(switches(true, false));
    seed(&door, "s1", &[("config.yaml", CONFIG)]);

    let response = put_language(&door, "# Language\n", &alice());

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Language\n"));
    assert_eq!(content(&door, "s1", "config.yaml").as_deref(), Some(CONFIG), "the config is not touched");
}

#[test]
fn a_restore_has_three_answers() {
    // Scenario「搬回討論的三種結果」。
    use speclink_protocol::events::InvalidationScope;
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("archive/discussions/2026-09-01-talk.md", "an older record\n"),
            ("archive/discussions/2026-11-10-talk.md", ARCHIVED_TALK),
            ("archive/discussions/2026-11-10-both.md", "archived both\n"),
            ("discussions/both.md", "live both\n"),
        ],
    );

    let restored = restore_discussion(&door, "talk", &alice());

    assert_eq!(restored.status, 200, "{:?}", String::from_utf8_lossy(&restored.body));
    assert_eq!(json(&restored), json!({ "slug": "talk", "restoredFrom": "2026-11-10-talk.md" }));
    assert_eq!(content(&door, "s1", "discussions/talk.md").as_deref(), Some(ARCHIVED_TALK), "byte-for-byte");
    assert_eq!(content(&door, "s1", "archive/discussions/2026-11-10-talk.md"), None, "it left the archive");
    assert_eq!(
        content(&door, "s1", "archive/discussions/2026-09-01-talk.md").as_deref(),
        Some("an older record\n"),
        "the older record stays archived"
    );
    // 一次提交帶兩筆寫入，事件歸到這個討論。
    let commits = door.store.take().commits;
    assert_eq!(commits.len(), 1, "{commits:?}");
    assert_eq!(commits[0].ops().len(), 2, "{:?}", commits[0].ops());
    assert_eq!(
        resources_of(&commits[0]),
        [("discussion-restored".to_string(), InvalidationScope::Discussion, "talk".to_string())]
    );
    let listed = json(&answer(&door, &get(&alpha("discussions")), Some(&alice())));
    assert!(
        listed["discussions"].as_array().is_some_and(|all| all.iter().any(|d| d["slug"] == "talk")),
        "the list has it again: {listed}"
    );

    let (status, reason, message) = error(&restore_discussion(&door, "both", &alice()));
    assert_eq!((status, reason.as_str()), (409, "refused"), "{message}");
    assert!(message.contains("both") && message.contains("already"), "{message}");
    assert_eq!(content(&door, "s1", "discussions/both.md").as_deref(), Some("live both\n"));
    assert_eq!(content(&door, "s1", "archive/discussions/2026-11-10-both.md").as_deref(), Some("archived both\n"));

    let (status, reason, message) = error(&restore_discussion(&door, "ghost", &alice()));
    assert_eq!((status, reason.as_str()), (404, "not_found"), "{message}");
    assert!(message.contains("ghost"), "{message}");
    assert!(door.store.calls().commits.is_empty(), "the two refusals committed nothing");
}

#[test]
fn a_reader_restores_nothing_and_a_hook_can_refuse_both_commands() {
    let reader = door(switches(false, false));
    seed(&reader, "s1", &[("archive/discussions/2026-11-10-talk.md", ARCHIVED_TALK)]);
    let (status, reason, _) = error(&restore_discussion(&reader, "talk", &alice()));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&reader, "s1", "discussions/talk.md"), None);

    // verb-contract Scenario「宿主的掛鉤擋下寫入」的原因原文。
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, |info: &BeforeCommand| match info.command {
        "language-replace" => Decision::Deny { reason: "只有維護者可以改詞彙表".to_string() },
        "discuss-restore" => Decision::Deny { reason: "封存的討論不開放搬回".to_string() },
        _ => Decision::Allow,
    }));
    seed(&door, "s1", &[("LANGUAGE.md", "# Old\n"), ("archive/discussions/2026-11-10-talk.md", ARCHIVED_TALK)]);

    let (status, reason, message) = error(&put_language(&door, "# New\n", &alice()));
    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "只有維護者可以改詞彙表"));
    let (status, reason, message) = error(&restore_discussion(&door, "talk", &alice()));
    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "封存的討論不開放搬回"));

    assert_eq!(
        seen.asked.lock().unwrap().clone(),
        vec![
            ("language-replace".to_string(), json!({ "bytes": 6 })),
            ("discuss-restore".to_string(), json!({ "slug": "talk" })),
        ]
    );
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Old\n"));
    assert_eq!(content(&door, "s1", "discussions/talk.md"), None);
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_restore_over_a_record_that_appeared_meanwhile_is_409_revision_conflict() {
    // 搬回和其他寫入端點走同一條樂觀並行規則：進行中的鍵必須不存在。命令讀過之後
    // 別人建立了同 slug 的記錄，整筆提交不落地——不會兩邊都有，也不會兩邊都沒有。
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()).before_first_commit(|inner| {
        common::write_in(inner, &scope_of("s1"), &[("discussions/talk.md", "someone else's record\n")]);
    }));
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill");
    let door = Door { kit, store };
    seed(&door, "s1", &[("archive/discussions/2026-11-10-talk.md", ARCHIVED_TALK)]);

    let (status, reason, _) = error(&restore_discussion(&door, "talk", &alice()));

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    assert_eq!(content(&door, "s1", "discussions/talk.md").as_deref(), Some("someone else's record\n"));
    assert_eq!(content(&door, "s1", "archive/discussions/2026-11-10-talk.md").as_deref(), Some(ARCHIVED_TALK));
}

#[test]
fn a_language_write_over_a_document_that_changed_meanwhile_is_409_revision_conflict() {
    // 詞彙文件的寫入和其他寫入端點走同一條樂觀並行規則：命令讀過文件之後別人改了它，
    // 提交不落地，文件維持別人寫的內容。
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()).before_first_commit(|inner| {
        common::write_in(inner, &scope_of("s1"), &[("LANGUAGE.md", "# Someone else\n")]);
    }));
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill");
    let door = Door { kit, store };
    seed(&door, "s1", &[("LANGUAGE.md", "# Old\n")]);

    let (status, reason, _) = error(&put_language(&door, "# Mine\n", &alice()));

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    assert_eq!(content(&door, "s1", "LANGUAGE.md").as_deref(), Some("# Someone else\n"), "the other write stays");
}

// ======================================================================
// Change event-payloads-and-push-url: the event of a workflow-config write
// (spec command-runtime「蓋章事件帶 commit 與流程設定變動的事件」).
// ======================================================================

#[test]
fn a_config_write_commits_its_keys_and_pushes_no_one_resource() {
    use speclink_protocol::events::InvalidationScope;
    let door = door(switches(true, true));
    with_demo(&door);
    let revision = json(&answer(&door, &get(&alpha("config")), Some(&alice())))["revision"].as_u64().unwrap();
    door.store.take();

    let put = send(
        Method::Put,
        &alpha("config"),
        json!({ "content": "schema: spec-driven\ntdd: true\n", "expectedRevision": revision }),
    );
    let response = answer(&door, &put, Some(&alice()));

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let commits = door.store.take().commits;
    assert_eq!(commits.len(), 1, "{commits:?}");
    let events: Vec<(&str, &Value)> = commits[0].events().iter().map(|e| (e.name(), e.payload())).collect();
    assert_eq!(events, [("workflow-config-changed", &json!({ "keys": ["tdd"] }))]);
    // The push names no resource and carries no keys: the client reads everything again.
    assert_eq!(
        resources_of(&commits[0]),
        [("workflow-config-changed".to_string(), InvalidationScope::Unknown("unknown".to_string()), String::new())]
    );
}

// ======================================================================
// Change door-reads-ask-before-command: the door's document reads ask the
// before hook first (spec host-kit「入口的文件讀取先問執行前掛鉤」).
// ======================================================================

use speclink_core::command::ErrorCode;
use speclink_host::kit::Caller;
use speclink_host::port_exec::ExecError;

/// A scope where each of the nine reads finds what it reads: change demo
/// with a design, capability auth, the archived change 2026-11-22-add-two,
/// a config and a board order.
fn with_every_read(door: &Door) {
    seed(
        door,
        "s1",
        &[
            ("changes/demo/.meta.yaml", META),
            ("changes/demo/tasks.md", OPEN_TASKS),
            ("changes/demo/design.md", "## Context\n\nThe login flow.\n"),
            ("config.yaml", CONFIG),
            ("specs/auth/spec.md", AUTH_SPEC),
            ("archive/changes/2026-11-22-add-two/.meta.yaml", META),
            ("archive/changes/2026-11-22-add-two/proposal.md", ARCHIVED_PROPOSAL),
            ("archive/changes/2026-11-22-add-two/specs/auth/spec.md", "## ADDED Requirements\n"),
            ("board/order", "{}"),
        ],
    );
}

/// One of the nine reads, as a row of the spec's table: the request, the
/// name and the params the hook is asked with, and the verb of the other
/// door that asks by the same name (the five reads that use an engine name).
struct Read {
    request: HttpRequest,
    command: &'static str,
    params: Value,
    verb: Option<Command>,
}

/// The archived list with the defaults of the verb.
fn list_archived() -> Command {
    Command::List {
        sort: "modified".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: false,
        archived: true,
    }
}

/// The nine reads, in the order of the spec's table; the search looks for `q`.
fn nine_reads(q: &str) -> Vec<Read> {
    let s = |text: &str| Some(text.to_string());
    let read = |request, command, params, verb| Read { request, command, params, verb };
    let archived = "2026-11-22-add-two";
    let list_params = json!({
        "sort": "modified", "specs": false, "changes": false, "worktrees": {}, "detail": false, "archived": true
    });
    vec![
        read(get(&alpha("config")), "workflow-config-show", json!({}), Some(Command::WorkflowConfigShow)),
        read(
            get(&alpha("specs/auth/document")),
            "show",
            json!({ "item": "auth", "itemType": "spec" }),
            Some(Command::Show { item: s("auth"), item_type: s("spec") }),
        ),
        // The door gives the hook the document's path; the verb takes the artifact's id.
        read(
            get(&alpha(&format!("archived/{archived}/artifacts/proposal.md"))),
            "artifact-cat",
            json!({ "artifact": "proposal.md", "change": archived }),
            Some(Command::ArtifactCat { artifact: "proposal".to_string(), change: s(archived) }),
        ),
        read(get(&alpha("archived")), "list", list_params.clone(), Some(list_archived())),
        read(get(&alpha(&format!("archived/{archived}/capabilities"))), "list", list_params, Some(list_archived())),
        read(get_with(&alpha("search"), &format!("q={q}")), "workspace-search", json!({ "query": q }), None),
        read(
            send(Method::Post, &alpha("context"), json!({ "change": "demo" })),
            "context-snapshot",
            json!({ "change": "demo" }),
            None,
        ),
        read(get(&alpha("board-order")), "get-board-order", json!({}), None),
        read(get(&alpha("changes/demo/drift")), "spec-drift", json!({ "change": "demo" }), None),
    ]
}

fn refuse_all(reason: &'static str) -> impl Fn(&BeforeCommand) -> Decision + Send + Sync {
    move |_: &BeforeCommand| Decision::Deny { reason: reason.to_string() }
}

fn method_and_path(req: &HttpRequest) -> String {
    format!("{} {}", req.method.as_str(), req.path)
}

#[test]
fn a_hook_that_refuses_everything_refuses_the_nine_reads_before_the_store() {
    let door = door_with(one_repo(), recording(&Arc::new(Seen::default()), refuse_all("帳號已停用")));
    with_every_read(&door);
    // The spec's example: the change list was refused before this change,
    // and the reads now get the same answer.
    let mut requests = vec![get(&alpha("changes"))];
    requests.extend(nine_reads("auth").into_iter().map(|read| read.request));
    for req in &requests {
        let (status, reason, message) = error(&answer(&door, req, Some(&alice())));
        let route = method_and_path(req);
        assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "帳號已停用"), "{route}");
    }
    let calls = door.store.calls();
    assert!(calls.is_empty(), "a refused read reaches no store call: {calls:?}");
}

#[test]
fn the_hook_is_asked_about_each_read_by_the_name_and_params_of_the_table() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_every_read(&door);
    let caller = Caller { identity: alice(), scope: scope_of("s1") };
    for read in nine_reads("login") {
        let route = method_and_path(&read.request);
        seen.asked.lock().unwrap().clear();
        let response = answer(&door, &read.request, Some(&alice()));
        assert_eq!(response.status, 200, "{route}: {:?}", String::from_utf8_lossy(&response.body));
        let asked = seen.asked.lock().unwrap().clone();
        assert_eq!(asked, [(read.command.to_string(), read.params)], "{route} asks one time, as its row says");

        // The other door asks with the same keys for the same verb, so a host's
        // rule for a command reads the same params from both.
        let Some(verb) = read.verb else { continue };
        seen.asked.lock().unwrap().clear();
        door.kit.run(&caller, verb).unwrap_or_else(|e| panic!("the verb of {route} runs: {e:?}"));
        let (name, verb_params) = seen.asked.lock().unwrap()[0].clone();
        assert_eq!(name, read.command, "{route}");
        assert_eq!(keys(&verb_params), keys(&asked[0].1), "{route}");
    }
}

#[test]
fn an_allowed_read_answers_as_a_door_without_hooks_does() {
    let seen = Arc::new(Seen::default());
    let hooked = door_with(one_repo(), recording(&seen, allow));
    let plain = door(one_repo());
    with_every_read(&hooked);
    with_every_read(&plain);
    for Read { request: req, .. } in nine_reads("login") {
        let (with_hook, without) = (answer(&hooked, &req, Some(&alice())), answer(&plain, &req, Some(&alice())));
        let route = method_and_path(&req);
        assert_eq!(with_hook.status, 200, "{route}");
        assert_eq!(with_hook, without, "{route}: the status, the ETag and the body");
    }
    assert!(seen.watched.lock().unwrap().is_empty(), "a read commits nothing: the after hook is not called");
}

#[test]
fn a_hosts_rule_for_show_refuses_the_spec_document_and_the_verb_alike() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("show", "no specs for you")));
    with_every_read(&door);

    let (status, reason, _) = error(&answer(&door, &get(&alpha("specs/auth/document")), Some(&alice())));
    assert_eq!((status, reason.as_str()), (409, "refused"));

    let caller = Caller { identity: alice(), scope: scope_of("s1") };
    let shown = door.kit.run(&caller, Command::Show { item: Some("auth".into()), item_type: Some("spec".into()) });
    match shown {
        Err(ExecError::Command(e)) => assert_eq!(e.code, ErrorCode::Refused, "{}", e.message),
        other => panic!("the other door refuses `show` too: {other:?}"),
    }
}

// --- 先前的檢查沒過時不問掛鉤；沒有變動的快照也先問；握手與輪詢不問 ---

#[test]
fn a_check_that_fails_first_answers_without_asking_the_hook() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_every_read(&door);

    let no_identity = answer(&door, &get(&alpha("archived")), None);
    let other_project = answer(&door, &get(&format!("{API}/projects/beta/board-order")), Some(&alice()));
    let mut not_json = request(Method::Post, &alpha("context"));
    not_json.body = b"{ not json".to_vec();
    let not_json = answer(&door, &not_json, Some(&alice()));

    assert_eq!(error(&no_identity).0, 401);
    assert_eq!(error(&other_project).0, 404);
    assert_eq!(error(&not_json).0, 400);
    let asked = seen.asked.lock().unwrap().clone();
    assert!(asked.is_empty(), "the hook is asked after the checks pass: {asked:?}");
}

#[test]
fn a_snapshot_that_did_not_change_asks_the_hook_first() {
    let refusing = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let refuses = refusing.clone();
    let seen = Arc::new(Seen::default());
    let door = door_with(
        one_repo(),
        recording(&seen, move |_| match refuses.load(Ordering::SeqCst) {
            true => Decision::Deny { reason: "snapshots are off".to_string() },
            false => Decision::Allow,
        }),
    );
    with_every_read(&door);
    let snapshot = send(Method::Post, &alpha("context"), json!({}));
    let tag = header(&answer(&door, &snapshot, Some(&alice())), "etag").expect("a snapshot id").to_string();
    seen.asked.lock().unwrap().clear();

    let unchanged = snapshot.header("if-none-match", &tag);
    let allowed = answer(&door, &unchanged, Some(&alice()));
    refusing.store(true, Ordering::SeqCst);
    let refused = answer(&door, &unchanged, Some(&alice()));

    assert_eq!(allowed.status, 304);
    let (status, reason, message) = error(&refused);
    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "snapshots are off"));
    let asked = seen.asked.lock().unwrap().clone();
    assert_eq!(asked, [("context-snapshot".to_string(), json!({})), ("context-snapshot".to_string(), json!({}))]);
}

#[test]
fn the_handshake_and_the_polling_do_not_ask_the_hook() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, refuse_all("帳號已停用")));
    with_every_read(&door);
    for tail in ["binding", "sync-state"] {
        let response = answer(&door, &get(&alpha(tail)), Some(&alice()));
        assert_eq!(response.status, 200, "GET {tail}: {:?}", String::from_utf8_lossy(&response.body));
    }
    let asked = seen.asked.lock().unwrap().clone();
    assert!(asked.is_empty(), "{asked:?}");
}

#[test]
fn without_a_hook_the_nine_reads_answer_and_call_the_store_as_with_one_that_allows() {
    // Asking reaches no store call: the store sees the same calls with a hook
    // that allows everything as with no hook at all.
    let plain = door(one_repo());
    let hooked = door_with(one_repo(), recording(&Arc::new(Seen::default()), allow));
    with_every_read(&plain);
    with_every_read(&hooked);
    for Read { request: req, .. } in nine_reads("login") {
        let route = method_and_path(&req);
        let response = answer(&plain, &req, Some(&alice()));
        assert_eq!(response.status, 200, "{route}: {:?}", String::from_utf8_lossy(&response.body));
        answer(&hooked, &req, Some(&alice()));
        let (without, with) = (plain.store.take(), hooked.store.take());
        assert_eq!((&without.lists, without.read_keys()), (&with.lists, with.read_keys()), "{route}");
        assert!(without.commits.is_empty(), "{route} commits nothing");
    }
}

// --- 每一條讀寫範圍內容的路由都問掛鉤：走訪路由表的守門 ---

/// The routes that do not ask the before hook: they answer no document of
/// the scope (spec host-kit「HTTP 入口處理原版用戶端的請求」).
const NOT_ASKED: [(Method, &str); 4] =
    [(Method::Get, "/binding"), (Method::Get, "/sync-state"), (Method::Get, "/whoami"), (Method::Post, "/skills")];

/// The routes that read the store once before they ask (spec host-kit
/// 「入口的文件讀取先問執行前掛鉤」): the config write reads the config to
/// know the keys it changes, the plain plan reads the board order to build
/// its command. Refused, they still answer 409 with no content.
const READ_BEFORE_ASKING: [(Method, &str); 2] = [(Method::Put, "/config"), (Method::Get, "/plan")];

/// A valid request to the route: the sample request, with a body the import
/// and the skills take.
fn valid_request(method: Method, pattern: &str) -> HttpRequest {
    let mut req = sample_request(method, pattern);
    let body = match (method, pattern) {
        (Method::Post, "/import") => Some(keyed(&[("config.yaml", CONFIG)])),
        (Method::Post, "/skills") => Some(json!({ "targets": [{ "tool": "claude" }] })),
        _ => None,
    };
    if let Some(body) = body {
        req.body = serde_json::to_vec(&body).unwrap();
    }
    req
}

#[test]
fn every_route_that_reads_or_writes_the_scope_asks_the_hook_before_the_store() {
    // A new route that does not ask the hook fails here.
    let door = door_with(one_repo(), recording(&Arc::new(Seen::default()), refuse_all("帳號已停用")));
    with_every_read(&door);
    for (method, pattern) in routes() {
        let response = answer(&door, &valid_request(method, pattern), Some(&alice()));
        let calls = door.store.take();
        let route = format!("{} {pattern}", method.as_str());
        assert!(calls.commits.is_empty(), "{route} committed: {:?}", calls.commits);
        if NOT_ASKED.contains(&(method, pattern)) {
            assert_eq!(response.status, 200, "{route}: {:?}", String::from_utf8_lossy(&response.body));
            continue;
        }
        let (status, reason, message) = error(&response);
        assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "帳號已停用"), "{route}");
        let read = !calls.lists.is_empty() || !calls.reads.is_empty();
        match READ_BEFORE_ASKING.contains(&(method, pattern)) {
            // An exception that no longer reads first comes off the list.
            true => assert!(read, "{route} no longer reads before it asks: take it off READ_BEFORE_ASKING"),
            false => assert!(!read, "{route} read the store before it asked: {calls:?}"),
        }
    }
}

// --- 文件的寫入先問掛鉤、再比對版本 ---

/// A write of demo's design by a client that says it saw version `if_match`.
fn put_design(if_match: Option<&str>) -> HttpRequest {
    let put = send(
        Method::Put,
        &alpha("changes/demo/artifacts/design"),
        json!({ "content": "## Context\n\nA new text.\n" }),
    );
    match if_match {
        Some(version) => put.header("if-match", version),
        None => put,
    }
}

#[test]
fn a_refused_artifact_write_does_not_tell_the_documents_version() {
    let door = door_with(one_repo(), recording(&Arc::new(Seen::default()), refuse_all("帳號已停用")));
    with_every_read(&door);
    // The design is there, so create-only (0) and a version it is not at (999) both do not match.
    for if_match in ["0", "999"] {
        let (status, reason, message) = error(&answer(&door, &put_design(Some(if_match)), Some(&alice())));
        assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "帳號已停用"), "If-Match: {if_match}");
    }
    let calls = door.store.calls();
    assert!(calls.is_empty(), "a refused write reaches no store call: {calls:?}");
}

#[test]
fn an_allowed_artifact_write_compares_the_version_as_before_and_asks_one_time() {
    let seen = Arc::new(Seen::default());
    let hooked = door_with(one_repo(), recording(&seen, allow));
    let plain = door(one_repo());
    with_every_read(&hooked);
    with_every_read(&plain);
    let design = json(&answer(&plain, &get(&alpha("changes/demo/artifacts/design")), Some(&alice())));
    let current = design["version"].as_u64().expect("the design's version").to_string();

    for (if_match, status) in [("999", 409), (current.as_str(), 200)] {
        seen.asked.lock().unwrap().clear();
        let put = put_design(Some(if_match));
        let (with_hook, without) = (answer(&hooked, &put, Some(&alice())), answer(&plain, &put, Some(&alice())));
        assert_eq!(with_hook.status, status, "If-Match: {if_match}: {:?}", String::from_utf8_lossy(&with_hook.body));
        assert_eq!(with_hook, without, "If-Match: {if_match}: the answer of a door without hooks");
        let asked: Vec<String> = seen.asked.lock().unwrap().iter().map(|(name, _)| name.clone()).collect();
        assert_eq!(asked, ["new-artifact"], "If-Match: {if_match}: the hook is asked one time");
    }
    let conflict = answer(&hooked, &put_design(Some("999")), Some(&alice()));
    assert_eq!(error(&conflict).1, "revision_conflict");
}

#[test]
fn an_artifact_write_without_if_match_is_400_and_the_hook_is_not_asked() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_every_read(&door);

    let (status, reason, _) = error(&answer(&door, &put_design(None), Some(&alice())));

    assert_eq!((status, reason.as_str()), (400, "invalid_argument"));
    let asked = seen.asked.lock().unwrap().clone();
    assert!(asked.is_empty(), "the hook is asked after the checks pass: {asked:?}");
}

// ======================================================================
// Change reserved-field-prefixes: every write path of the door refuses a
// key the host reserves (spec host-kit「宿主保留的自由欄位鍵」).
// ======================================================================

use speclink_host::kit::ReservedFieldPrefixes;

const RESERVED_META: &str = "schema: spec-driven\nfields:\n  host.project: \"p1\"\n";
const TALK: &str = "---\ntopic: Talk\nslug: talk\nstatus: open\ncreated: 2026-11-01\n---\n\n\
                    # Discussion: Talk\n\n## Context\n\n## Rounds\n\n## Conclusion\n\nShip it.\n";

/// A one-repo door that keeps `host.` for the host, with change ok
/// (`host.project=p1`) and the open discussion talk on s1, and what its
/// hooks saw.
fn door_reserving_host() -> (Door, Arc<Seen>) {
    let seen = Arc::new(Seen::default());
    let reserved = ReservedFieldPrefixes::new(vec!["host.".to_string()]).expect("a field key");
    let door = door_with(HostKitOptions { reserved_field_prefixes: reserved, ..one_repo() }, recording(&seen, allow));
    seed(
        &door,
        "s1",
        &[
            ("config.yaml", CONFIG),
            ("changes/ok/.meta.yaml", RESERVED_META),
            ("changes/ok/tasks.md", OPEN_TASKS),
            ("discussions/talk.md", TALK),
        ],
    );
    (door, seen)
}

#[test]
fn every_write_route_of_the_door_refuses_a_reserved_key_with_409() {
    let (door, seen) = door_reserving_host();
    let p2 = json!({ "host.project": "p2" });
    let writes = [
        (Method::Post, "changes", json!({ "name": "spoof", "fields": p2 })),
        (Method::Post, "discussions", json!({ "topic": "主題", "fields": p2 })),
        (Method::Post, "discussions/talk/promote", json!({ "fields": p2 })),
        (Method::Put, "changes/ok/fields", json!({ "set": p2 })),
        (Method::Put, "changes/ok/fields", json!({ "unset": ["host.project"] })),
        (Method::Put, "discussions/talk/fields", json!({ "set": p2 })),
        (Method::Put, "discussions/talk/fields", json!({ "unset": ["host.project"] })),
    ];
    for (method, tail, body) in writes {
        let response = answer(&door, &send(method, &alpha(tail), body.clone()), Some(&alice()));
        let (status, reason, message) = error(&response);
        assert_eq!((status, reason.as_str()), (409, "refused"), "{tail} {body}");
        assert_eq!(message, "field 'host.project' is reserved by the host", "{tail} {body}");
        let calls = door.store.take();
        assert!(calls.is_empty(), "{tail} {body}: the store saw no call: {calls:?}");
    }
    assert!(seen.asked.lock().unwrap().is_empty(), "the before hook was not asked");
    assert!(seen.watched.lock().unwrap().is_empty(), "the after hook was not called");
    assert_eq!(content(&door, "s1", "changes/ok/.meta.yaml").as_deref(), Some(RESERVED_META));
    assert_eq!(content(&door, "s1", "discussions/talk.md").as_deref(), Some(TALK));
    assert!(content(&door, "s1", "changes/spoof/.meta.yaml").is_none());
}

#[test]
fn a_reserved_key_the_host_attaches_to_a_request_is_written() {
    let (door, seen) = door_reserving_host();
    let attached = speclink_core::fields::Fields::from([("host.project".to_string(), "p1".to_string())]);
    let create = send(Method::Post, &alpha("changes"), json!({ "name": "made", "fields": { "team": "web" } }));
    let response = door.kit.handle_with_fields(&create, Some(&alice()), &attached).expect("the door's path");
    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    let meta = content(&door, "s1", "changes/made/.meta.yaml").expect("made was created");
    assert!(meta.ends_with("fields:\n  host.project: \"p1\"\n  team: \"web\"\n"), "{meta}");
    assert_eq!(seen.asked.lock().unwrap().len(), 1);
    // 同一組附上的欄位，請求自己也帶保留的鍵：拒絕。
    let both = send(Method::Post, &alpha("changes"), json!({ "name": "both", "fields": { "host.project": "p2" } }));
    let response = door.kit.handle_with_fields(&both, Some(&alice()), &attached).expect("the door's path");
    let (status, reason, message) = error(&response);
    assert_eq!((status, reason.as_str()), (409, "refused"));
    assert_eq!(message, "field 'host.project' is reserved by the host");
    assert_eq!(seen.asked.lock().unwrap().len(), 1, "the before hook was not asked again");
    assert!(content(&door, "s1", "changes/both/.meta.yaml").is_none());
}

// ======================================================================
// 清單與單項回應的新欄位（change-and-discussion-list-fields D7；client-protocol
// 「變更、討論與已封存清單的回應帶識別、階段與時間欄位」）
// ======================================================================

const WHY_LINE: &str = "這個變更讓 Desktop Client Credentials 登入可以在沒有瀏覽器的機器上完成。";
const READY_META: &str = "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Ann\ncreated_by_id: u_1\n\
started_at: 2026-11-24T17:03:18+08:00\nready_at: 2026-11-25T09:00:00+08:00\n";
const ALL_DONE: &str = "## 1. Section\n\n- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n";

fn with_ready_demo(door: &Door, tasks: &str) {
    let proposal = format!("## Why\n\n{WHY_LINE}\n\n## What Changes\n\n- x\n");
    seed(
        door,
        "s1",
        &[
            ("changes/demo/.meta.yaml", READY_META),
            ("changes/demo/proposal.md", &proposal),
            ("changes/demo/tasks.md", tasks),
            ("config.yaml", CONFIG),
        ],
    );
}

#[test]
fn the_change_list_and_one_change_carry_the_new_fields() {
    // Scenario「變更清單的回應帶出新欄位」。
    let door = door(one_repo());
    with_ready_demo(&door, ALL_DONE);
    let [listed, single] = demo_reads(&door);
    assert_eq!(listed["whyExcerpt"], WHY_LINE, "{listed}");
    assert_eq!(listed["stage"], "ready");
    assert_eq!(listed["createdById"], "u_1");
    assert_eq!(listed["readyAt"], "2026-11-25");
    assert_eq!(listed["startedAt"], "2026-11-24");
    assert_eq!(single["createdById"], "u_1", "{single}");
    assert_eq!(single["readyAt"], "2026-11-25");

    // A task unchecked after the record: neither response has the ready date.
    let door = self::door(one_repo());
    with_ready_demo(&door, "## 1. Section\n\n- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n");
    let [listed, single] = demo_reads(&door);
    assert_eq!(listed["stage"], "in-progress");
    assert!(listed.get("readyAt").is_none() && single.get("readyAt").is_none(), "{listed} {single}");

    // A change with none of the records: only the stage.
    let door = self::door(one_repo());
    with_demo(&door);
    let [listed, single] = demo_reads(&door);
    assert_eq!(listed["stage"], "proposed");
    for key in ["whyExcerpt", "createdById", "readyAt"] {
        assert!(listed.get(key).is_none() && single.get(key).is_none(), "{key}: {listed} {single}");
    }
}

#[test]
fn the_change_list_reads_the_proposals_in_the_read_it_already_makes() {
    // 「SHALL NOT 為每個變更多發一次對儲存的呼叫」：路由在引擎的清單之外只多一次讀取，
    // 提案和 metadata 在同一次裡。
    use speclink_core::command::Command;
    let door = door(one_repo());
    with_ready_demo(&door, ALL_DONE);
    seed(&door, "s1", &[("changes/other/.meta.yaml", META), ("changes/other/proposal.md", "## Why\n\nOther.\n")]);
    let list = Command::List { sort: "name".to_string(), specs: false, changes: false, worktrees: Default::default(), detail: false, archived: false };
    speclink_host::port_exec::execute(&*door.store, &scope_of("s1"), &common::host_ctx(), list).expect("the engine list");
    let engine = door.store.take();
    assert_eq!(answer(&door, &get(&alpha("changes")), Some(&alice())).status, 200);
    let route = door.store.take();
    assert_eq!(route.reads.len(), engine.reads.len() + 1, "engine {:?}\nroute {:?}", engine.reads, route.reads);
    // The route's own read comes after the Engine's reads.
    let extras = route.reads.last().expect("the read of the data files");
    for key in ["changes/demo/.meta.yaml", "changes/demo/proposal.md", "changes/other/.meta.yaml", "changes/other/proposal.md"] {
        assert!(extras.iter().any(|(k, _)| k == key), "{key} in {extras:?}");
    }
}

// ======================================================================
// 變更清單的回應帶待決問題數（design-open-questions-count；client-protocol
// 「變更清單的回應帶待決問題數」）
// ======================================================================

#[test]
fn the_change_list_counts_the_open_questions_in_the_read_it_already_makes() {
    // Scenario「變更清單的回應帶出問題數」與「不為每個變更多讀一次儲存」。
    use speclink_core::command::Command;
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("changes/add-demo/.meta.yaml", META),
            ("changes/add-demo/design.md", "## Context\n\nx\n\n## Open Questions\n\n- 匯出要不要分頁？\n- 權限跟誰走？\n"),
            ("changes/add-zero/.meta.yaml", META),
            ("changes/add-zero/design.md", "## Context\n\nx\n\n## Open Questions\n\n無。\n"),
            ("changes/add-other/.meta.yaml", META),
            ("config.yaml", CONFIG),
        ],
    );
    let list = Command::List { sort: "name".to_string(), specs: false, changes: false, worktrees: Default::default(), detail: false, archived: false };
    speclink_host::port_exec::execute(&*door.store, &scope_of("s1"), &common::host_ctx(), list).expect("the engine list");
    let engine = door.store.take();
    let response = answer(&door, &get(&alpha("changes")), Some(&alice()));
    assert_eq!(response.status, 200);
    let route = door.store.take();
    let listed = json(&response);
    let item = |name: &str| {
        listed["changes"].as_array().and_then(|c| c.iter().find(|c| c["name"] == name)).cloned().expect(name)
    };
    assert_eq!(item("add-demo")["openQuestions"], 2, "{listed}");
    assert_eq!(item("add-zero")["openQuestions"], 0, "{listed}");
    assert!(item("add-other").get("openQuestions").is_none(), "no design, no key: {listed}");
    // The designs are in the one read the route already makes.
    assert_eq!(route.reads.len(), engine.reads.len() + 1, "engine {:?}\nroute {:?}", engine.reads, route.reads);
    let extras = route.reads.last().expect("the read of the data files");
    for key in ["changes/add-demo/design.md", "changes/add-zero/design.md"] {
        assert!(extras.iter().any(|(k, _)| k == key), "{key} in {extras:?}");
    }
    // One change: no design read more.
    assert_eq!(answer(&door, &get(&alpha("changes/add-demo")), Some(&alice())).status, 200);
    let single = door.store.take();
    assert!(
        !single.reads.iter().flatten().any(|(k, _)| k.ends_with("/design.md")),
        "the one-change route reads no design: {:?}",
        single.reads
    );
}

#[test]
fn the_discussion_responses_carry_the_modified_time_and_the_identifier() {
    // Scenario「討論清單的回應帶出修改時間與識別」，單項與搜尋同樣帶出。
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[(
            "discussions/auth-flow.md",
            "---\ntopic: 登入流程\nslug: auth-flow\nstatus: open\ncreated: 2026-11-20\ncreated_by: Ann\ncreated_by_id: u_1\n---\n\n## Rounds\n",
        )],
    );
    let listed = json(&answer(&door, &get(&alpha("discussions")), Some(&alice())))["discussions"][0].clone();
    let shown = json(&answer(&door, &get(&alpha("discussions/auth-flow")), Some(&alice())))["info"].clone();
    let hit = json(&answer(&door, &get_with(&alpha("discussions/search"), "q=auth"), Some(&alice())))["hits"][0].clone();
    for item in [&listed, &shown, &hit] {
        assert_eq!(item["createdById"], "u_1", "{item}");
        let at = item["modifiedAt"].as_str().unwrap_or_else(|| panic!("a modified time: {item}"));
        assert!(at.ends_with('Z') && chrono::DateTime::parse_from_rfc3339(at).is_ok(), "{at}");
    }
}

#[test]
fn the_archived_list_carries_the_creator_identifier() {
    let door = door(one_repo());
    seed(
        &door,
        "s1",
        &[
            ("archive/changes/2026-11-20-old/.meta.yaml", "schema: spec-driven\ncreated_by_id: u_1\n"),
            ("archive/changes/2026-11-21-plain/.meta.yaml", "schema: spec-driven\n"),
        ],
    );
    let archived = json(&answer(&door, &get(&alpha("archived")), Some(&alice())))["archived"].clone();
    assert_eq!(archived[1]["createdById"], "u_1", "{archived}");
    assert!(archived[0].get("createdById").is_none(), "{archived}");
}

// ======================================================================
// Change archived-list-why-excerpt: GET /archived carries the why line
// (spec server-verb-api「已封存清單回應攜帶說明欄位」).
// ======================================================================

const ARCHIVED_WHY: &str = "看板搜尋列缺席，跨卡找東西只能逐欄翻。";

/// 2026-11-22-add-two with a proposal whose Why section has content, and
/// 2026-11-10-old-one with no proposal.
fn with_archived_why(door: &Door) {
    let proposal = format!("## Why\n\n{ARCHIVED_WHY}\n\n## What Changes\n\n- 加搜尋列。\n");
    seed(
        door,
        "s1",
        &[
            ("archive/changes/2026-11-22-add-two/.meta.yaml", META),
            ("archive/changes/2026-11-22-add-two/proposal.md", &proposal),
            ("archive/changes/2026-11-10-old-one/.meta.yaml", META),
        ],
    );
}

#[test]
fn the_archived_list_carries_the_why_excerpt_the_verb_gives() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    with_archived_why(&door);
    door.store.take();

    let response = answer(&door, &get(&alpha("archived")), Some(&alice()));

    assert_eq!(response.status, 200);
    let archived = json(&response)["archived"].clone();
    assert_eq!(archived[0]["datedName"], "2026-11-22-add-two", "{archived}");
    assert_eq!(archived[0]["whyExcerpt"], ARCHIVED_WHY, "{archived}");
    assert!(archived[1].get("whyExcerpt").is_none(), "an item with no proposal has no key: {archived}");

    // The proposal comes in the one read the list had: no call more.
    let calls = door.store.take();
    assert_eq!(calls.lists, ["archive/changes/"]);
    assert_eq!(calls.reads.len(), 1, "{:?}", calls.reads);
    assert!(calls.read_keys()[0].iter().any(|key| key == "archive/changes/2026-11-22-add-two/proposal.md"));
    assert!(calls.commits.is_empty());

    // The hook is asked one time, as before: `list` with `archived` true.
    let asked = seen.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!((asked[0].0.as_str(), &asked[0].1["archived"]), ("list", &json!(true)));

    // The verb through the host kit gives the same value for the same item.
    let caller = Caller { identity: alice(), scope: scope_of("s1") };
    let outcome = door.kit.run(&caller, list_archived()).expect("the verb runs").outcome;
    let speclink_core::command::CommandOutcome::List(speclink_core::command::ListOutcome::Archived(items)) = outcome else {
        panic!("expected an archived list outcome");
    };
    let verb = serde_json::to_value(&items).unwrap();
    assert_eq!(verb[0]["datedName"], archived[0]["datedName"]);
    assert_eq!(verb[0]["whyExcerpt"], archived[0]["whyExcerpt"]);
    assert!(verb[1].get("whyExcerpt").is_none(), "{verb}");
}

#[test]
fn a_refused_archived_list_is_409_and_the_store_gets_no_list_or_read() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, deny("list", "no lists")));
    with_archived_why(&door);
    door.store.take();

    let (status, reason, _) = error(&answer(&door, &get(&alpha("archived")), Some(&alice())));

    assert_eq!((status, reason.as_str()), (409, "refused"));
    let calls = door.store.take();
    assert!(calls.lists.is_empty() && calls.reads.is_empty(), "a refused list reads nothing: {calls:?}");
    assert_eq!(seen.asked.lock().unwrap().len(), 1);
}

// ======================================================================
// Change discuss-set-cut: POST /discussions/{slug}/set-cut
// (spec server-verb-api「改寫結論一刀變更名稱的端點」).
// ======================================================================

use common::CUT_TALK;

fn set_cut(door: &Door, slug: &str, body: Value, identity: &Identity) -> HttpResponse {
    answer(door, &send(Method::Post, &alpha(&format!("discussions/{slug}/set-cut")), body), Some(identity))
}

#[test]
fn a_set_cut_is_read_back() {
    // Scenario「改寫後讀回」。
    use speclink_protocol::events::InvalidationScope;
    let door = door(one_repo());
    seed(&door, "s1", &[("discussions/talk-a.md", CUT_TALK)]);

    let written = set_cut(&door, "talk-a", json!({ "cut": "cut 3", "changes": ["b", "c"] }), &alice());

    assert_eq!(written.status, 200, "{:?}", String::from_utf8_lossy(&written.body));
    assert_eq!(
        json(&written),
        json!({
            "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c"],
            "previousChanges": ["name-a"], "unpromoted": ["c"], "changed": true,
        })
    );
    let after = CUT_TALK.replace("**cut 3 `name-a`**", "**cut 3 `b` `c`**");
    assert_eq!(content(&door, "s1", "discussions/talk-a.md").as_deref(), Some(after.as_str()), "only the cut line changes");
    // 一次提交、只有討論記錄這一筆，事件歸到這個討論。
    let commits = door.store.take().commits;
    assert_eq!(commits.len(), 1, "{commits:?}");
    let keys: Vec<&str> = commits[0].ops().iter().map(|op| op.key().as_str()).collect();
    assert_eq!(keys, ["discussions/talk-a.md"]);
    assert_eq!(
        resources_of(&commits[0]),
        [("discussion-cut-set".to_string(), InvalidationScope::Discussion, "talk-a".to_string())]
    );

    let read_cut3 = |door: &Door| {
        let read = json(&answer(door, &get(&alpha("discussions/talk-a")), Some(&alice())));
        assert_eq!(read["content"], after.as_str());
        read["cuts"].as_array().unwrap().iter().find(|c| c["cut"] == "cut 3").cloned().expect("cut 3 is in the cuts")
    };
    let cut3 = read_cut3(&door);
    assert_eq!((&cut3["changes"], &cut3["unpromoted"]), (&json!(["b", "c"]), &json!(["c"])));
    // 「server 重啟後讀取結果不變」。
    let restarted = Door {
        kit: HostKit::with_options(door.store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill"),
        store: door.store.clone(),
    };
    assert_eq!(read_cut3(&restarted), cut3);
}

#[test]
fn a_set_cut_with_the_same_list_is_200_and_commits_nothing() {
    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, allow));
    seed(&door, "s1", &[("discussions/talk-a.md", CUT_TALK)]);

    let response = set_cut(&door, "talk-a", json!({ "cut": "Cut 3", "changes": ["name-a"] }), &alice());

    assert_eq!(response.status, 200, "{:?}", String::from_utf8_lossy(&response.body));
    assert_eq!(json(&response)["changed"], false);
    assert_eq!(content(&door, "s1", "discussions/talk-a.md").as_deref(), Some(CUT_TALK));
    assert!(door.store.calls().commits.is_empty(), "no commit");
    let watched = seen.watched.lock().unwrap().clone();
    assert!(
        watched.iter().all(|(command, events)| command != "discuss-set-cut" || events.is_empty()),
        "no event: {watched:?}"
    );
}

#[test]
fn a_set_cut_fails_with_the_engines_codes_and_writes_nothing() {
    // Scenario「失敗的四種回應」，加上不合格的名稱與編號重複。
    let door = door(one_repo());
    let twin = CUT_TALK.replace("cut 1 `a`", "cut 3 `a`");
    seed(
        &door,
        "s1",
        &[
            ("discussions/talk-a.md", CUT_TALK),
            ("discussions/twin.md", twin.as_str()),
            ("archive/discussions/2026-11-10-old-talk.md", CUT_TALK),
        ],
    );
    let rows: [(&str, Value, u16, &str); 6] = [
        ("talk-a", json!({ "cut": "cut 3", "changes": [] }), 400, "invalid_argument"),
        ("talk-a", json!({ "cut": "cut 3", "changes": ["Add X"] }), 400, "invalid_argument"),
        ("ghost", json!({ "cut": "cut 3", "changes": ["b"] }), 404, "not_found"),
        ("talk-a", json!({ "cut": "cut 9", "changes": ["b"] }), 404, "not_found"),
        ("old-talk", json!({ "cut": "cut 3", "changes": ["b"] }), 409, "refused"),
        ("twin", json!({ "cut": "cut 3", "changes": ["b"] }), 409, "refused"),
    ];
    for (slug, body, want_status, want_reason) in rows {
        let (status, reason, message) = error(&set_cut(&door, slug, body.clone(), &alice()));
        assert_eq!((status, reason.as_str()), (want_status, want_reason), "{slug} {body}: {message}");
    }
    let (_, _, message) = error(&set_cut(&door, "old-talk", json!({ "cut": "cut 3", "changes": ["b"] }), &alice()));
    assert!(message.contains("speclink discuss restore old-talk"), "{message}");
    assert_eq!(content(&door, "s1", "discussions/talk-a.md").as_deref(), Some(CUT_TALK));
    assert_eq!(content(&door, "s1", "discussions/twin.md").as_deref(), Some(twin.as_str()));
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_reader_sets_no_cut_and_a_hook_can_refuse_it() {
    // Scenario「reader 被拒絕」。
    let reader = door(switches(false, false));
    seed(&reader, "s1", &[("discussions/talk-a.md", CUT_TALK)]);
    let (status, reason, _) = error(&set_cut(&reader, "talk-a", json!({ "cut": "cut 3", "changes": ["b"] }), &alice()));
    assert_eq!((status, reason.as_str()), (403, "permission_denied"));
    assert_eq!(content(&reader, "s1", "discussions/talk-a.md").as_deref(), Some(CUT_TALK));
    assert!(reader.store.calls().commits.is_empty(), "no commit");

    let seen = Arc::new(Seen::default());
    let door = door_with(one_repo(), recording(&seen, |info: &BeforeCommand| match info.command {
        "discuss-set-cut" => Decision::Deny { reason: "結論的刀只由維護者改".to_string() },
        _ => Decision::Allow,
    }));
    seed(&door, "s1", &[("discussions/talk-a.md", CUT_TALK)]);
    let (status, reason, message) = error(&set_cut(&door, "talk-a", json!({ "cut": "cut 3", "changes": ["b", "c"] }), &alice()));
    assert_eq!((status, reason.as_str(), message.as_str()), (409, "refused", "結論的刀只由維護者改"));
    assert_eq!(
        seen.asked.lock().unwrap().clone(),
        vec![("discuss-set-cut".to_string(), json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c"] }))]
    );
    assert_eq!(content(&door, "s1", "discussions/talk-a.md").as_deref(), Some(CUT_TALK));
    assert!(door.store.calls().commits.is_empty(), "no commit");
}

#[test]
fn a_set_cut_over_a_record_that_changed_meanwhile_is_409_revision_conflict() {
    // 稽核（discuss-set-cut 6.1）：改寫和其他討論寫入走同一條樂觀並行規則。命令讀過記錄之後
    // 別人改了它，提交不落地，記錄維持別人寫的內容。
    let theirs = CUT_TALK.replace("第三刀", "別人改過的第三刀");
    let other = theirs.clone();
    let store = Arc::new(common::Recorder::new(MemoryStorePort::new()).before_first_commit(move |inner| {
        common::write_in(inner, &scope_of("s1"), &[("discussions/talk-a.md", other.as_str())]);
    }));
    let kit = HostKit::with_options(store.clone(), Hooks::default(), one_repo()).expect("the options name no unknown skill");
    let door = Door { kit, store };
    seed(&door, "s1", &[("discussions/talk-a.md", CUT_TALK)]);

    let (status, reason, _) = error(&set_cut(&door, "talk-a", json!({ "cut": "cut 3", "changes": ["b"] }), &alice()));

    assert_eq!((status, reason.as_str()), (409, "revision_conflict"));
    assert_eq!(content(&door, "s1", "discussions/talk-a.md").as_deref(), Some(theirs.as_str()));
}

// ======================================================================
// 文件項目的必要標示（archive-skill-refusal-and-required-docs；client-protocol
// 「單筆變更回應的文件項目帶必要標示」）
// ======================================================================

#[test]
fn the_single_change_marks_each_artifact_as_required_or_not() {
    // Scenario「回應帶必要標示」：design 是 false，proposal、specs、tasks 是 true。
    let door = door(one_repo());
    with_demo(&door);
    let single = json(&answer(&door, &get(&alpha("changes/demo")), Some(&alice())));
    let required: Vec<(String, Value)> = single["artifacts"]
        .as_array()
        .unwrap_or_else(|| panic!("artifacts: {single}"))
        .iter()
        .map(|a| (a["id"].as_str().unwrap().to_string(), a["required"].clone()))
        .collect();
    assert_eq!(
        required,
        [("proposal", true), ("design", false), ("specs", true), ("tasks", true)]
            .map(|(id, r)| (id.to_string(), json!(r)))
    );
}
