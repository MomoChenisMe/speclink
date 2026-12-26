//! The typed-client contract: every verb's request path and body match the
//! protocol DTOs, responses come back as protocol types (no raw JSON
//! bypass), If-Match travels typed and a stale write surfaces as
//! `revision_conflict` with the existing conflict wording, and every registry
//! reason maps to a CLI message byte-identical to the current remote error
//! translation (design decision three).

use speclink_protocol::command::{
    AddDiscussionRoundRequest, BindDiscussionRequest, CreateChangeRequest,
    CreateDiscussionRequest, PromoteDiscussionRequest, PutArtifactRequest, TaskDoneRequest,
};
use speclink_protocol::context::ContextSnapshotRequest;
use speclink_remote::client::{ArchiveFlags, Client, ContextSnapshotOutcome};
use speclink_remote::transport::{Request, Response, Transport};
use speclink_remote::RemoteError;
use std::sync::{Arc, Mutex};

// --- capturing mock server (serves every request with one status/body) ---

#[derive(Clone, Debug)]
struct Captured {
    method: String,
    path: String,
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

fn serve(status: u16, body: &'static str) -> MockServer {
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind mock server"));
    let port = server.server_addr().to_ip().expect("ip addr").port();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let looper = Arc::clone(&server);
    let sink = Arc::clone(&captured);
    std::thread::spawn(move || {
        for mut req in looper.incoming_requests() {
            let mut body_text = String::new();
            let _ = req.as_reader().read_to_string(&mut body_text);
            sink.lock().unwrap().push(Captured {
                method: req.method().to_string(),
                path: req.url().to_string(),
                headers: req
                    .headers()
                    .iter()
                    .map(|h| (h.field.to_string().to_ascii_lowercase(), h.value.to_string()))
                    .collect(),
                body: body_text,
            });
            let response = tiny_http::Response::from_string(body)
                .with_status_code(status)
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
                        .unwrap(),
                );
            let _ = req.respond(response);
        }
    });
    MockServer {
        server,
        base: format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo"),
        captured,
    }
}

impl MockServer {
    fn last(&self) -> Captured {
        self.captured.lock().unwrap().last().expect("a captured request").clone()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

fn client(mock: &MockServer) -> Client {
    Client::new(&mock.base, "tok", Some("backend"))
}

fn assert_call(cap: &Captured, method: &str, path_suffix: &str) {
    assert_eq!(cap.method, method);
    assert!(
        cap.path.ends_with(path_suffix),
        "path was {}, wanted suffix {path_suffix}",
        cap.path
    );
}

// --- read verbs: typed responses off the wire samples ---

#[test]
fn list_changes_returns_typed_summaries() {
    let mock = serve(
        200,
        r#"{"changes":[{"name":"demo","summary":"Demo change summary","status":"done","completedTasks":2,"totalTasks":2,"repo":"backend","lifecycle":"applying","claimedBy":"me"}]}"#,
    );
    let resp = client(&mock).list_changes().expect("list ok");
    assert_eq!(resp.changes.len(), 1);
    assert_eq!(resp.changes[0].name, "demo");
    assert_eq!(resp.changes[0].completed_tasks, 2);
    assert_eq!(resp.changes[0].repo.as_deref(), Some("backend"));
    assert_call(&mock.last(), "GET", "/changes");
}

#[test]
fn get_change_returns_the_typed_status() {
    let mock = serve(
        200,
        r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":true,"applyRequires":["tasks"],"artifacts":[{"id":"proposal","outputPath":"proposal.md","status":"done","version":3}],"repo":"backend","lifecycle":"applying","statusVersion":4,"claimedBy":"me"}"#,
    );
    let status = client(&mock).get_change("demo").expect("status ok");
    assert_eq!(status.change_name, "demo");
    assert_eq!(status.artifacts[0].version, Some(3));
    assert_call(&mock.last(), "GET", "/changes/demo");
}

#[test]
fn instructions_split_into_apply_and_artifact_typed_calls() {
    let mock = serve(
        200,
        r#"{"changeName":"demo","changeDir":"changes/demo","schemaName":"spec-driven","contextFiles":{"tasks":"tasks.md"},"progress":{"total":2,"complete":2,"remaining":0,"codeTotal":2,"codeComplete":2,"codeRemaining":0},"tasks":[{"id":"1","description":"1.1 First","done":true,"manual":false}],"state":"all_done","locale":"English","tdd":true,"audit":false,"instruction":"Work through the tasks.\n"}"#,
    );
    let apply = client(&mock).apply_instructions("demo").expect("apply ok");
    assert_eq!(apply.state, "all_done");
    assert_eq!(apply.progress.remaining, 0);
    assert_call(&mock.last(), "GET", "/changes/demo/instructions/apply");

    let mock2 = serve(
        200,
        r###"{"changeName":"demo","artifactId":"proposal","schemaName":"spec-driven","changeDir":"changes/demo","outputPath":"proposal.md","description":"Initial proposal document outlining the change","instruction":"Create the proposal.\n","locale":"English","template":"## Why\n","dependencies":[],"unlocks":["design"]}"###,
    );
    let artifact = client(&mock2)
        .artifact_instructions("demo", "proposal")
        .expect("artifact ok");
    assert_eq!(artifact.artifact_id, "proposal");
    assert_eq!(artifact.unlocks, ["design"]);
    assert_call(&mock2.last(), "GET", "/changes/demo/instructions/proposal");
}

#[test]
fn get_artifact_returns_typed_content_and_version() {
    let mock = serve(
        200,
        r###"{"artifact":"design","content":"## Context\n","version":8}"###,
    );
    let got = client(&mock).get_artifact("demo", "design").expect("artifact ok");
    assert_eq!(got.content, "## Context\n");
    assert_eq!(got.version, 8);
    assert_call(&mock.last(), "GET", "/changes/demo/artifacts/design");
}

/// The drift response arrives as protocol types and maps back to the Engine's
/// spec-side report through the Host's single mapping — the merger downstream
/// only ever sees Engine types.
#[test]
fn spec_drift_returns_typed_report_and_basis() {
    let mock = serve(
        200,
        r###"{"specDrift":{"dimension":{"kind":"Specs","status":"1 stale assumptions","score":4,"contributesToTotal":true},"specAssumptions":[{"capability":"auth","operation":"MODIFIED","requirement":"Rotate tokens","reason":"target requirement no longer exists in the canonical spec"}]},"basis":{"spec":"sha256:aaa","tasks":"sha256:bbb","policy":"sha256:ccc"},"change":{"created":"2026-07-13","design":"## Context\n","tasks":"- [ ] 1.1 First\n"}}"###,
    );
    let response = client(&mock).spec_drift("demo").expect("drift ok");
    assert_call(&mock.last(), "GET", "/changes/demo/drift");

    assert_eq!(response.spec_drift.dimension.kind, "Specs");
    assert_eq!(response.spec_drift.dimension.score, 4);
    assert_eq!(response.spec_drift.spec_assumptions[0].capability, "auth");
    assert_eq!(response.basis.spec, "sha256:aaa");
    assert_eq!(response.change.created.as_deref(), Some("2026-07-13"));
    assert_eq!(response.change.design.as_deref(), Some("## Context\n"));

    // Back to Engine types via the Host's mapping — what the merger consumes.
    let report = speclink_host::drift::spec_drift_from_wire(&response.spec_drift);
    assert_eq!(report.dimension.kind, "Specs");
    assert!(report.dimension.contributes_to_total);
    assert_eq!(report.spec_assumptions.len(), 1);
    assert_eq!(report.spec_assumptions[0].requirement, "Rotate tokens");

    let basis = speclink_host::drift::basis_from_wire(&response.basis);
    assert_eq!(basis.tasks, "sha256:bbb");
}

#[test]
fn list_specs_language_config_and_whoami_are_typed() {
    let mock = serve(
        200,
        r#"{"specs":[{"id":"user-auth","path":"specs/user-auth/spec.md"}]}"#,
    );
    let specs = client(&mock).list_specs().expect("specs ok");
    assert_eq!(specs.specs[0].id, "user-auth");
    assert_call(&mock.last(), "GET", "/specs");

    // spec client-protocol「正式規格清單回應的摘要欄位」：四個欄位經 typed client 取回。
    let detailed = serve(
        200,
        r#"{"specs":[{"id":"auth","lastChange":"add-sso","lastChangeDate":"2026-11-20","path":"specs/auth","purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":2}]}"#,
    );
    let specs = client(&detailed).list_specs().expect("specs ok");
    let auth = &specs.specs[0];
    assert_eq!(auth.purpose_excerpt.as_deref(), Some("登入與工作階段的行為契約。"));
    assert_eq!(auth.requirement_count, Some(2));
    let last = auth.last_change.as_ref().expect("the last change");
    assert_eq!((last.change.as_str(), last.date.as_str()), ("add-sso", "2026-11-20"));
    assert_call(&detailed.last(), "GET", "/specs");

    let mock2 = serve(200, r###"{"content":"# Language\n"}"###);
    let language = client(&mock2).language().expect("language ok");
    assert_eq!(language.content, "# Language\n");
    assert_call(&mock2.last(), "GET", "/language");

    let mock3 = serve(200, r#"{"schema":"spec-driven"}"#);
    let config = client(&mock3).config().expect("config ok");
    assert_eq!(config.schema, "spec-driven");
    assert_call(&mock3.last(), "GET", "/config");

    let mock4 = serve(
        200,
        r#"{"user":{"name":"王小明","handle":"ming"},"repos":[{"name":"backend","gitUrl":"https://git.example.com/erp.git"}]}"#,
    );
    let whoami = client(&mock4).whoami().expect("whoami ok");
    assert_eq!(whoami.user.handle, "ming");
    assert_eq!(whoami.repos[0].name, "backend");
    assert_call(&mock4.last(), "GET", "/whoami");
}

#[test]
fn discussion_reads_are_typed() {
    let mock = serve(
        200,
        r#"{"discussions":[{"slug":"demo-topic","topic":"Demo topic","status":"open","rounds":0,"created":"2026-07-01","path":"discussions/demo-topic.md","archived":false}]}"#,
    );
    let list = client(&mock).list_discussions(false).expect("list ok");
    assert_eq!(list.discussions[0].slug, "demo-topic");
    assert_call(&mock.last(), "GET", "/discussions");

    let archived = client(&mock).list_discussions(true).expect("archived ok");
    assert_eq!(archived.discussions.len(), 1);
    assert!(
        mock.last().path.ends_with("/discussions?archived=true"),
        "archived filter travels as the query string: {}",
        mock.last().path
    );

    let mock2 = serve(
        200,
        r###"{"info":{"slug":"demo-topic","topic":"Demo topic","status":"open","rounds":0,"created":"2026-07-01","path":"discussions/demo-topic.md","archived":false},"content":"# Discussion: Demo topic\n"}"###,
    );
    let show = client(&mock2).show_discussion("demo-topic").expect("show ok");
    assert_eq!(show.info.topic, "Demo topic");
    assert_eq!(show.content, "# Discussion: Demo topic\n");
    assert_call(&mock2.last(), "GET", "/discussions/demo-topic");
    assert_eq!(show.info.kind, None, "一般討論的 kind 缺席");
}

#[test]
fn improve_discussion_reads_carry_the_kind() {
    // add-improve-flow：kind 經同一 wire contract 流到型別化 client。
    let mock = serve(
        200,
        r#"{"discussions":[{"slug":"improve-core","topic":"核心結構改進","status":"open","rounds":1,"created":"2026-08-07","kind":"improve","path":"discussions/improve-core.md","archived":false}]}"#,
    );
    let list = client(&mock).list_discussions(false).expect("list ok");
    assert_eq!(list.discussions[0].kind.as_deref(), Some("improve"));

    let mock2 = serve(
        200,
        r###"{"info":{"slug":"improve-core","topic":"核心結構改進","status":"open","rounds":1,"created":"2026-08-07","kind":"improve","path":"discussions/improve-core.md","archived":false},"content":"# Discussion: 核心結構改進\n"}"###,
    );
    let show = client(&mock2).show_discussion("improve-core").expect("show ok");
    assert_eq!(show.info.kind.as_deref(), Some("improve"));
}

// --- write verbs: bodies are exactly the protocol DTO serializations ---

#[test]
fn create_change_posts_the_typed_request_body() {
    let mock = serve(
        201,
        r#"{"name":"demo","schema":"spec-driven","repo":"backend","lifecycle":"drafting"}"#,
    );
    let req = CreateChangeRequest {
        name: "demo".into(),
        schema: Some("spec-driven".into()),
        description: None,
        agent: Some("claude".into()),
        from_discussion: None,
        last: false,
        fields: Default::default(),
    };
    let resp = client(&mock).create_change(req.clone()).expect("create ok");
    assert_eq!(resp.name, "demo");
    assert_eq!(resp.schema.as_deref(), Some("spec-driven"));
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes");
    assert_eq!(
        cap.body,
        serde_json::to_string(&req).unwrap(),
        "the wire body is the DTO serialization, nothing re-assembled"
    );
}

#[test]
fn put_artifact_carries_if_match_and_the_content_envelope() {
    let mock = serve(200, r#"{"artifact":"design","version":8}"#);
    let resp = client(&mock)
        .put_artifact("demo", "design", "## Context\n", 7)
        .expect("put ok");
    assert_eq!(resp.version, 8);
    let cap = mock.last();
    assert_call(&cap, "PUT", "/changes/demo/artifacts/design");
    assert_eq!(cap.header("if-match"), Some("7"));
    assert_eq!(
        cap.body,
        serde_json::to_string(&PutArtifactRequest { content: "## Context\n".into(), new_capability: None }).unwrap()
    );
}

#[test]
fn put_artifact_carries_the_new_capability_declaration_only_when_the_caller_makes_one() {
    // remote-archive-flags D3：一般寫入不帶欄位；帶宣告的寫入兩種值都上 wire。
    let mock = serve(200, r#"{"artifact":"specs/auth","version":1}"#);
    client(&mock).put_artifact("demo", "specs/auth", "x", 0).expect("put ok");
    assert_eq!(mock.last().body, r#"{"content":"x"}"#);

    for declared in [true, false] {
        let resp = client(&mock)
            .put_artifact_with_new_capability("demo", "specs/auth", "x", 3, Some(declared))
            .expect("put ok");
        assert_eq!(resp.version, 1);
        let cap = mock.last();
        assert_call(&cap, "PUT", "/changes/demo/artifacts/specs/auth");
        assert_eq!(cap.header("if-match"), Some("3"));
        assert_eq!(cap.body, format!(r#"{{"content":"x","newCapability":{declared}}}"#));
    }
}

#[test]
fn stale_write_surfaces_revision_conflict_with_the_existing_wording() {
    let mock = serve(
        409,
        r#"{"status":409,"reason":"revision_conflict","message":"expected 3, at 7"}"#,
    );
    let err = client(&mock)
        .put_artifact("demo", "design", "content", 3)
        .unwrap_err();
    assert_eq!(mock.last().header("if-match"), Some("3"));
    assert_eq!(err.reason.as_deref(), Some("revision_conflict"));
    assert_eq!(
        err.message, "content changed since you read it — re-read it and re-apply your edit",
        "byte-identical to the current 409 conflict wording"
    );
}

#[test]
fn task_verbs_post_typed_bodies() {
    let mock = serve(200, r#"{"taskDesc":"1.1 First","alreadyDone":false}"#);
    let done = client(&mock)
        .task_done("demo", "3", &["src/lib.rs".to_string()], Some("abc123"))
        .expect("done ok");
    assert_eq!(done.task_desc, "1.1 First");
    assert!(!done.already_done);
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes/demo/tasks/3/done");
    assert_eq!(
        cap.body,
        serde_json::to_string(&TaskDoneRequest {
            touched_files: vec!["src/lib.rs".into()],
            head_commit: Some("abc123".into()),
        })
        .unwrap()
    );

    let empty = client(&mock).task_done("demo", "4", &[], None).expect("done ok");
    assert!(!empty.already_done);
    assert_eq!(mock.last().body, "{}", "empty attribution stays the bare object");

    let mock2 = serve(200, r#"{"taskDesc":"1.1 First","alreadyUndone":true}"#);
    let undone = client(&mock2).task_undone("demo", "3").expect("undone ok");
    assert!(undone.already_undone);
    let cap2 = mock2.last();
    assert_call(&cap2, "POST", "/changes/demo/tasks/3/undone");
    assert_eq!(cap2.body, "{}", "unchecking never records touched files");
}

#[test]
fn claim_and_archive_return_typed_responses() {
    let mock = serve(200, r#"{"lifecycle":"applying","claimedBy":"me"}"#);
    let claim = client(&mock).claim("demo").expect("claim ok");
    assert_eq!(claim.claimed_by.as_deref(), Some("me"));
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes/demo/claim");
    assert_eq!(cap.body, "{}");

    // 舊 server 的回應：新欄位全數缺席，datedName 的缺席即哨兵。
    let mock2 = serve(200, r#"{"specs":[{"capability":"user-auth"}]}"#);
    let archive = client(&mock2).archive("demo", ArchiveFlags::default()).expect("archive ok");
    assert_eq!(archive.specs[0].capability, "user-auth");
    assert_eq!(archive.dated_name, None, "an old server's payload has no sentinel");
    assert_eq!(archive.specs[0].added, 0, "absent counts read as zero");
    assert!(archive.archived_discussions.is_empty());
    assert_eq!(archive.evidence_recorded, None);
    assert_call(&mock2.last(), "POST", "/changes/demo/archive?carryReview=false&carryVerify=false");

    // 新 server 的回應：完整封存結果讀得到，供 remote 端渲染與 fs 同形的文本。
    let mock_full = serve(
        200,
        r#"{"specs":[{"capability":"user-auth","added":2,"modified":1,"removed":0,"renamed":3}],
            "datedName":"2026-08-07-demo","snapshotCreated":true,
            "archivedDiscussions":[{"slug":"scope-talk","file":"2026-08-07-scope-talk.md"}],
            "evidenceRecorded":false}"#,
    );
    let full = client(&mock_full).archive("demo", ArchiveFlags::default()).expect("archive ok");
    assert_eq!(full.dated_name.as_deref(), Some("2026-08-07-demo"));
    assert_eq!(
        (full.specs[0].added, full.specs[0].modified, full.specs[0].removed, full.specs[0].renamed),
        (2, 1, 0, 3)
    );
    assert_eq!(full.snapshot_created, Some(true));
    assert_eq!(full.archived_discussions[0].slug, "scope-talk");
    assert_eq!(full.archived_discussions[0].file, "2026-08-07-scope-talk.md");
    assert_eq!(full.evidence_recorded, Some(false));

    // 帶未結工單封存（design D4／D5 第三處置）：兩個旗標都須真的上 wire，
    // 否則該站在遠端只剩兩條出路、帶未結工單的 change 永遠封存不了。
    let mock3 = serve(200, r#"{"specs":[]}"#);
    client(&mock3).archive("demo", ArchiveFlags { carry_review: true, ..Default::default() }).expect("carry-review archive ok");
    assert_call(&mock3.last(), "POST", "/changes/demo/archive?carryReview=true&carryVerify=false");

    let mock4 = serve(200, r#"{"specs":[]}"#);
    client(&mock4).archive("demo", ArchiveFlags { carry_verify: true, ..Default::default() }).expect("carry-verify archive ok");
    assert_call(&mock4.last(), "POST", "/changes/demo/archive?carryReview=false&carryVerify=true");
}

#[test]
fn archive_flags_travel_in_the_query_each_under_its_own_name() {
    // remote-archive-flags D1／D2：五個旗標都在 query 裡，寫反會讓單一旗標的案例紅。
    const BOTH_CARRIES: &str = "carryReview=true&carryVerify=true";
    let mock = serve(200, r#"{"specs":[]}"#);
    let sent = |flags: ArchiveFlags| {
        client(&mock).archive("demo", flags).expect("archive ok");
        mock.last()
    };

    let all = ArchiveFlags {
        carry_review: true,
        carry_verify: true,
        skip_specs: true,
        no_validate: true,
        mark_tasks_complete: true,
    };
    let query = format!("{BOTH_CARRIES}&skipSpecs=true&noValidate=true&markTasksComplete=true");
    assert_call(&sent(all), "POST", &format!("/changes/demo/archive?{query}"));

    for (flags, name) in [
        (ArchiveFlags { skip_specs: true, ..Default::default() }, "skipSpecs"),
        (ArchiveFlags { no_validate: true, ..Default::default() }, "noValidate"),
        (ArchiveFlags { mark_tasks_complete: true, ..Default::default() }, "markTasksComplete"),
    ] {
        let path = format!("/changes/demo/archive?carryReview=false&carryVerify=false&{name}=true");
        assert_call(&sent(flags), "POST", &path);
    }
}

#[test]
fn station_verbs_address_each_station_endpoint() {
    // spec verify-station「驗證動詞的 remote 模式行為」：驗證工單走自己的
    // 端點家族，wire shape 與審查站同構（同一組 DTO）。
    let ticket = r#"{"change":"demo","rounds":[{"index":1,"phase":null,"patchHash":null,"scope":["src/lib.rs"],"findings":[]}],"lastRound":{"index":1,"phase":null,"patchHash":null,"scope":["src/lib.rs"],"findings":[]}}"#;
    let mock = serve(200, ticket);
    let t = client(&mock).station_ticket("verify", "demo").expect("verify ticket");
    assert_eq!(t.change, "demo");
    assert_eq!(t.content, None, "an old server sends no document, and that is the sentinel");
    assert_call(&mock.last(), "GET", "/changes/demo/verify");

    // 新 server 額外帶工單原文，供人眼路徑印出與 fs 相同的文本。
    let with_doc = serve(
        200,
        r##"{"change":"demo","rounds":[],"lastRound":{"index":1,"phase":null,"patchHash":null,"scope":[],"findings":[]},"content":"# Verify — demo\n"}"##,
    );
    let doc = client(&with_doc).station_ticket("verify", "demo").expect("verify ticket");
    assert_eq!(doc.content.as_deref(), Some("# Verify — demo\n"));

    let mock2 = serve(200, r#"{"round":1}"#);
    client(&mock2).station_add_round("verify", "demo", "**Scope**: src/lib.rs\n").expect("round");
    assert_call(&mock2.last(), "POST", "/changes/demo/verify/rounds");

    let mock3 = serve(200, r#"{"change":"demo"}"#);
    client(&mock3).station_stamp("verify", "demo", false, None, None, &[], &[]).expect("stamp");
    assert_call(&mock3.last(), "POST", "/changes/demo/verify/stamp");

    let mock4 = serve(200, r#"{"change":"demo"}"#);
    client(&mock4).station_discard("verify", "demo").expect("discard");
    assert_call(&mock4.last(), "DELETE", "/changes/demo/verify");
}

#[test]
fn a_stamp_sends_the_head_commit_only_when_the_caller_has_one() {
    // 蓋章請求的 headCommit 是選填：沒有時 body 與加這個欄位之前逐位元相同。
    let mock = serve(200, r#"{"change":"demo"}"#);
    client(&mock).station_stamp("review", "demo", false, None, None, &[], &[]).expect("stamp");
    assert_eq!(mock.last().body, r#"{"accept":false,"scope":[]}"#);
    client(&mock).station_stamp("review", "demo", false, None, Some("0123456789ab"), &[], &[]).expect("stamp");
    assert_eq!(mock.last().body, r#"{"accept":false,"scope":[],"headCommit":"0123456789ab"}"#);
}

// --- 沿用章的讀取與寫入（remote-stale-stamp-guard D4） ---

const STAMPS: &str = r#"{"change":"demo","stations":[
    {"station":"review","scope":[{"path":"app.txt","hash":"aa"},{"path":"src/b.rs","hash":"bb"}],
     "ticket":{"rounds":2,"paths":["app.txt","src/new.rs"]}},
    {"station":"verify","scope":[{"path":"app.txt","hash":"cc"}]}]}"#;

#[test]
fn the_stamps_are_read_as_the_engines_stations() {
    let mock = serve(200, STAMPS);
    let read = client(&mock).stamps("demo").expect("stamps");
    assert_call(&mock.last(), "GET", "/changes/demo/stamps");
    let stations = speclink_remote::convert::carry_stations(read).expect("two known stations");
    let [review, verify] = &stations[..] else { panic!("two stations") };
    assert_eq!((review.station.noun, verify.station.noun), ("review", "verify"));
    let ticket = review.ticket.as_ref().expect("the open ticket");
    assert_eq!((ticket.rounds, &ticket.paths[..]), (2, &["app.txt".to_string(), "src/new.rs".to_string()][..]));
    assert!(verify.ticket.is_none());
    let scope: Vec<_> = review.scope.iter().map(|e| (e.path.as_str(), e.hash.as_str())).collect();
    assert_eq!(scope, [("app.txt", "aa"), ("src/b.rs", "bb")]);
}

#[test]
fn a_station_this_client_does_not_know_is_an_error() {
    // 略過它會讓 Server 以「少判了一站」拒絕，使用者重跑也不會好。
    let mock = serve(200, r#"{"change":"demo","stations":[{"station":"audit","scope":[]}]}"#);
    let err = speclink_remote::convert::carry_stations(client(&mock).stamps("demo").unwrap()).err().expect("an error");
    assert!(err.message.contains("audit"), "{err}");
}

#[test]
fn the_verdicts_go_back_with_the_fingerprints_and_the_rounds_that_were_read() {
    use speclink_core::station::{CarryFile, CarryStatus, CarryVerdicts};
    let mock = serve(200, STAMPS);
    let stations = speclink_remote::convert::carry_stations(client(&mock).stamps("demo").unwrap()).unwrap();
    let file = |path: &str, status, hash: Option<&str>, recorded: Option<&str>| CarryFile {
        path: path.to_string(),
        status,
        hash: hash.map(str::to_string),
        recorded: recorded.map(str::to_string),
    };
    let judged = [
        CarryVerdicts {
            station: &stations[0],
            files: vec![
                file("app.txt", CarryStatus::Rechecked, Some("a2"), Some("aa")),
                file("src/b.rs", CarryStatus::SameEdit, Some("b2"), Some("bb")),
                file("src/new.rs", CarryStatus::Rechecked, None, None),
            ],
        },
        CarryVerdicts {
            station: &stations[1],
            files: vec![file("app.txt", CarryStatus::Unchanged, Some("cc"), Some("cc"))],
        },
    ];
    let request = speclink_remote::convert::carry_request("0123456789ab", &judged);
    let answer = serve(200, r#"{"change":"demo","state":"carried"}"#);
    let carried = client(&answer).carry_stamps("demo", &request).expect("carried");
    assert_eq!((carried.change.as_str(), carried.state.as_str()), ("demo", "carried"));
    assert_call(&answer.last(), "POST", "/changes/demo/stamps/carry");
    let sent: serde_json::Value = serde_json::from_str(&answer.last().body).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({
            "headCommit": "0123456789ab",
            "stations": [
                { "station": "review", "ticketRounds": 2, "files": [
                    { "path": "app.txt", "status": "rechecked", "hash": "a2", "recorded": "aa" },
                    { "path": "src/b.rs", "status": "sameEdit", "hash": "b2", "recorded": "bb" },
                    { "path": "src/new.rs", "status": "rechecked" },
                ] },
                { "station": "verify", "files": [
                    { "path": "app.txt", "status": "unchanged", "hash": "cc", "recorded": "cc" },
                ] },
            ],
        })
    );
}

#[test]
fn a_refusal_of_the_two_stamp_routes_keeps_the_servers_words() {
    let refusal = r#"{"status":409,"reason":"refused","message":"change 'demo' has no quality stamp to carry"}"#;
    let mock = serve(409, refusal);
    let request = speclink_remote::convert::carry_request("0123456", &[]);
    for err in [client(&mock).stamps("demo").unwrap_err(), client(&mock).carry_stamps("demo", &request).unwrap_err()] {
        assert_eq!(err.message, "change 'demo' has no quality stamp to carry");
        assert_eq!((err.reason.as_deref(), err.status), (Some("refused"), Some(409)));
    }
}

#[test]
fn a_landing_report_posts_the_commit_and_the_optional_branch() {
    let mock = serve(200, r#"{"change":"demo","commit":"0123456789ab","branch":"speclink/demo"}"#);
    let landed = client(&mock).change_landed("demo", "0123456789ab", Some("speclink/demo")).expect("landed");
    assert_eq!((landed.change.as_str(), landed.commit.as_str()), ("demo", "0123456789ab"));
    assert_eq!(landed.branch.as_deref(), Some("speclink/demo"));
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes/demo/landed");
    assert_eq!(cap.body, r#"{"commit":"0123456789ab","branch":"speclink/demo"}"#);

    let bare = serve(200, r#"{"change":"demo","commit":"0123456"}"#);
    let landed = client(&bare).change_landed("demo", "0123456", None).expect("landed");
    assert!(landed.branch.is_none());
    assert_eq!(bare.last().body, r#"{"commit":"0123456"}"#);
}

#[test]
fn a_landing_report_to_a_server_without_the_route_is_the_servers_404() {
    // 舊版 Server 沒有落地的路由：404 原樣回給呼叫端。
    let mock = serve(404, r#"{"status":404,"reason":"not_found","message":"no such route"}"#);
    let err = client(&mock).change_landed("demo", "0123456", None).unwrap_err();
    assert_eq!(err.status, Some(404));
}

#[test]
fn discussion_writes_post_typed_bodies() {
    let mock = serve(
        201,
        r#"{"slug":"auth-scope","topic":"Auth scope","path":"discussions/auth-scope.md"}"#,
    );
    let created = client(&mock).new_discussion("Auth scope", None, None).expect("new ok");
    assert_eq!(created.slug, "auth-scope");
    let cap = mock.last();
    assert_call(&cap, "POST", "/discussions");
    assert_eq!(
        cap.body,
        serde_json::to_string(&CreateDiscussionRequest {
            topic: "Auth scope".into(),
            slug: None,
            kind: None,
            fields: Default::default(),
        })
        .unwrap(),
        "no override keeps the body byte-identical to the pre-slug client's"
    );

    let mock2 = serve(200, r#"{"round":3}"#);
    let round = client(&mock2)
        .discussion_add_round("auth-scope", "assumptions", "…")
        .expect("round ok");
    assert_eq!(round.round, 3);
    let cap2 = mock2.last();
    assert_call(&cap2, "POST", "/discussions/auth-scope/rounds");
    assert_eq!(
        cap2.body,
        serde_json::to_string(&AddDiscussionRoundRequest {
            mode: "assumptions".into(),
            content: "…".into(),
        })
        .unwrap()
    );

    let mock3 = serve(200, "{}");
    client(&mock3)
        .discussion_context("auth-scope", "context body")
        .expect("context ok");
    assert_call(&mock3.last(), "PUT", "/discussions/auth-scope/context");
    client(&mock3)
        .discussion_conclude("auth-scope", "the conclusion", false)
        .expect("conclude ok");
    assert_call(&mock3.last(), "POST", "/discussions/auth-scope/conclude");

    let mock4 = serve(200, r#"{"archivedTo":"discussions/archive/auth-scope.md"}"#);
    let archived = client(&mock4).discussion_archive("auth-scope").expect("archive ok");
    assert_eq!(archived.archived_to, "discussions/archive/auth-scope.md");

    let mock5 = serve(200, r#"{"change":"add-auth"}"#);
    let promoted = client(&mock5)
        .discussion_promote("auth-scope", Some("add-auth"), false)
        .expect("promote ok");
    assert_eq!(promoted.change, "add-auth");
    assert_eq!(
        mock5.last().body,
        serde_json::to_string(&PromoteDiscussionRequest { name: Some("add-auth".into()), last: false, fields: Default::default() })
            .unwrap()
    );
    let bare = client(&mock5).discussion_promote("auth-scope", None, false).expect("promote ok");
    assert_eq!(bare.change, "add-auth");
    assert_eq!(mock5.last().body, "{}", "no explicit name posts the bare object");
}

#[test]
fn spin_out_verbs_post_last_true_and_link_stays_flagless() {
    // client-protocol「typed client 填入 last」：三個轉出方法以 last 為 true 呼叫時
    // body 含 last: true；link 的 body 與本變更前逐位元一致（永不帶 last）。
    let mock = serve(200, r#"{"change":"add-auth"}"#);
    client(&mock)
        .discussion_promote("auth-scope", Some("add-auth"), true)
        .expect("promote ok");
    let cap = mock.last();
    assert_call(&cap, "POST", "/discussions/auth-scope/promote");
    assert_eq!(cap.body, r#"{"name":"add-auth","last":true}"#, "promote body 含 last: true");

    let mock = serve(201, r#"{"name":"cut-c","schema":"spec-driven"}"#);
    client(&mock)
        .create_change(CreateChangeRequest {
            name: "cut-c".into(),
            schema: None,
            description: None,
            agent: None,
            from_discussion: Some("auth-scope".into()),
            last: true,
            fields: Default::default(),
        })
        .expect("create ok");
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes");
    assert_eq!(
        cap.body,
        r#"{"name":"cut-c","fromDiscussion":"auth-scope","last":true}"#,
        "create change body 含 last: true"
    );

    let mock = serve(200, r#"{"slug":"auth-scope","change":"add-auth"}"#);
    client(&mock).seal_discussion("auth-scope", "add-auth", true).expect("seal ok");
    let cap = mock.last();
    assert_call(&cap, "POST", "/discussions/auth-scope/seal");
    assert_eq!(cap.body, r#"{"change":"add-auth","last":true}"#, "seal body 含 last: true");

    client(&mock).link_discussion("auth-scope", "add-auth").expect("link ok");
    let cap = mock.last();
    assert_call(&cap, "POST", "/discussions/auth-scope/link");
    assert_eq!(cap.body, r#"{"change":"add-auth"}"#, "link 永遠不帶 last，body 與本變更前相同");
}

#[test]
fn discussion_parity_verbs_post_typed_bodies() {
    // new_discussion 攜帶 slug 覆寫（verb-contract：remote 建立討論帶 slug）。
    let mock = serve(
        201,
        r#"{"slug":"board-search-bar","topic":"看板搜尋列","path":"discussions/board-search-bar.md"}"#,
    );
    let created = client(&mock)
        .new_discussion("看板搜尋列", Some("board-search-bar"), None)
        .expect("new with slug ok");
    assert_eq!(created.slug, "board-search-bar");
    let cap = mock.last();
    assert_call(&cap, "POST", "/discussions");
    assert_eq!(
        cap.body,
        serde_json::to_string(&CreateDiscussionRequest {
            topic: "看板搜尋列".into(),
            slug: Some("board-search-bar".into()),
            kind: None,
            fields: Default::default(),
        })
        .unwrap()
    );

    // discard：force 走 query 參數（鏡射 change 側 DELETE）。
    let mock2 = serve(200, r#"{"slug":"board-search-bar"}"#);
    let discarded = client(&mock2)
        .discard_discussion("board-search-bar", false)
        .expect("discard ok");
    assert_eq!(discarded.slug, "board-search-bar");
    let cap2 = mock2.last();
    assert_call(&cap2, "DELETE", "/discussions/board-search-bar?force=false");
    assert_eq!(cap2.body, "", "force travels as the query parameter, not a body");
    client(&mock2)
        .discard_discussion("board-search-bar", true)
        .expect("force discard ok");
    assert_call(&mock2.last(), "DELETE", "/discussions/board-search-bar?force=true");

    // link 與 seal：body 帶 change 名稱。
    let mock3 = serve(200, r#"{"slug":"auth-scope","change":"add-auth"}"#);
    let linked = client(&mock3).link_discussion("auth-scope", "add-auth").expect("link ok");
    assert_eq!((linked.slug.as_str(), linked.change.as_str()), ("auth-scope", "add-auth"));
    let cap3 = mock3.last();
    assert_call(&cap3, "POST", "/discussions/auth-scope/link");
    assert_eq!(
        cap3.body,
        serde_json::to_string(&BindDiscussionRequest { change: "add-auth".into(), last: false }).unwrap()
    );
    let sealed = client(&mock3).seal_discussion("auth-scope", "add-auth", false).expect("seal ok");
    assert_eq!(sealed.change, "add-auth");
    assert_call(&mock3.last(), "POST", "/discussions/auth-scope/seal");

    // in-progress：空 body POST，回應內容無人消費。
    let mock4 = serve(200, "{}");
    client(&mock4).in_progress_add("demo", None).expect("in-progress ok");
    let cap4 = mock4.last();
    assert_call(&cap4, "POST", "/changes/demo/in-progress");
    assert_eq!(cap4.body, "{}");
    // 帶分支時 body 多一個欄位。
    client(&mock4).in_progress_add("demo", Some("feature/x")).expect("in-progress ok");
    assert_eq!(mock4.last().body, r#"{"branch":"feature/x"}"#);
}

#[test]
fn in_progress_remove_deletes_the_marker_resource() {
    // 與 add 同資源、反向方法(D4):無 body 的 DELETE,200 Ack 無人消費。
    let mock = serve(200, "{}");
    client(&mock).in_progress_remove("demo").expect("in-progress remove ok");
    assert_call(&mock.last(), "DELETE", "/changes/demo/in-progress");
}

#[test]
fn in_progress_remove_409_evidence_deserializes_structurally() {
    // 守門 409:flatten 進錯誤封套的 camelCase 證據欄位反序列化為
    // RemoteError::evidence,message 逐字轉發(fs parity)。
    let mock = serve(
        409,
        r#"{"status":409,"reason":"refused","message":"cannot remove the in-progress marker for 'demo': work traces exist","checkedTasks":2,"touchedFiles":["src/a.rs","src/b.ts"]}"#,
    );
    let err = client(&mock).in_progress_remove("demo").unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("refused"));
    assert_eq!(
        err.message,
        "cannot remove the in-progress marker for 'demo': work traces exist",
        "engine-class message relayed verbatim"
    );
    let evidence = err.evidence.expect("the 409 carries structured evidence");
    assert_eq!(evidence.checked_tasks, 2);
    assert_eq!(evidence.touched_files, vec!["src/a.rs", "src/b.ts"]);
}

#[test]
fn plan_gets_the_typed_plan() {
    // 規格「plan 回應 payload」：GET /plan 回型別化的 PlanResponse。
    let mock = serve(
        200,
        r#"{"waves":[{"index":1,"changes":["a"]}],"changes":[{"name":"a","wave":1,"stage":"proposed","dependsOn":[],"overlaps":[],"blockedBy":[],"ready":true,"requirementOverlap":[{"change":"b","capability":"auth","requirement":"Login","ownOperation":"MODIFIED","otherOperation":"ADDED","conflict":false}],"archiveAfter":["b"]}],"next":"a","skipped":[],"unpromotedCuts":[{"discussion":"talk-a","cut":"cut 2","title":"第二刀","changes":["add-b"],"unpromoted":["add-b"]}]}"#,
    );
    let plan = client(&mock).plan().expect("plan ok");
    assert_eq!(plan.next.as_deref(), Some("a"));
    assert_eq!(plan.changes[0].name, "a");
    assert_eq!(plan.changes[0].requirement_overlap[0].other_operation, "ADDED");
    assert_eq!(plan.changes[0].archive_after, ["b"]);
    assert_eq!(plan.unpromoted_cuts.len(), 1);
    assert_eq!(plan.unpromoted_cuts[0].discussion, "talk-a");
    assert_eq!(plan.unpromoted_cuts[0].unpromoted, ["add-b"]);
    assert_call(&mock.last(), "GET", "/plan");
}

// --- free fields (host-free-fields D7) ---

fn free_fields(pairs: &[(&str, &str)]) -> speclink_protocol::command::FreeFields {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn the_two_field_writes_put_set_and_unset_and_read_the_fields_back() {
    // client-protocol「寫入請求」。
    let mock = serve(200, r#"{"fields":{"a":"1","keep":"k"},"changed":["a","b"]}"#);
    let resp = client(&mock)
        .set_change_fields("demo", &free_fields(&[("a", "1")]), &["b".to_string()])
        .expect("set_change_fields ok");
    assert_eq!(resp.fields, free_fields(&[("a", "1"), ("keep", "k")]));
    assert_eq!(resp.changed, ["a", "b"]);
    let cap = mock.last();
    assert_call(&cap, "PUT", "/changes/demo/fields");
    assert_eq!(cap.body, r#"{"set":{"a":"1"},"unset":["b"]}"#);

    let mock = serve(200, r#"{"fields":{},"changed":["owner"]}"#);
    let resp = client(&mock)
        .set_discussion_fields("board-search", &free_fields(&[]), &["owner".to_string()])
        .expect("set_discussion_fields ok");
    assert!(resp.fields.is_empty());
    let cap = mock.last();
    assert_call(&cap, "PUT", "/discussions/board-search/fields");
    assert_eq!(cap.body, r#"{"unset":["owner"]}"#);
}

#[test]
fn a_field_write_relays_the_servers_refusal_and_an_older_servers_404() {
    let mock = serve(400, r#"{"status":400,"reason":"invalid_argument","message":"invalid field key \"Bad\""}"#);
    let err = client(&mock).set_change_fields("demo", &free_fields(&[("Bad", "1")]), &[]).unwrap_err();
    assert_eq!((err.status, err.reason.as_deref()), (Some(400), Some("invalid_argument")));
    assert!(err.message.contains("Bad"), "{}", err.message);
    let mock = serve(404, r#"{"status":404,"reason":"not_found","message":"Change 'ghost' not found."}"#);
    let err = client(&mock).set_change_fields("ghost", &free_fields(&[("a", "1")]), &[]).unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
}

#[test]
fn the_create_calls_send_fields_and_the_calls_without_them_keep_their_body() {
    // client-protocol「建立請求帶欄位」。
    let mock = serve(200, r#"{"slug":"board-search","topic":"Board search","path":"discussions/board-search.md"}"#);
    client(&mock)
        .new_discussion_with_fields("Board search", None, None, &free_fields(&[("owner", "alice")]))
        .expect("new ok");
    assert_eq!(mock.last().body, r#"{"topic":"Board search","fields":{"owner":"alice"}}"#);
    // 既有的呼叫：請求體和這個欄位出現之前相同。
    client(&mock).new_discussion("Board search", None, None).expect("new ok");
    assert_eq!(mock.last().body, r#"{"topic":"Board search"}"#);

    // 轉出變更的呼叫不帶欄位：請求體和這個欄位出現之前相同。
    let mock = serve(200, r#"{"change":"demo"}"#);
    client(&mock).discussion_promote("board-search", Some("demo"), false).expect("promote ok");
    assert_eq!(mock.last().body, r#"{"name":"demo"}"#);
}

#[test]
fn set_depends_posts_on_and_remove() {
    // 規格「依賴寫入請求與回應」Scenario「請求序列化」。
    let mock = serve(200, r#"{"change":"add-b","dependsOn":["add-a","add-c"]}"#);
    let resp = client(&mock)
        .set_depends("add-b", &["add-a".to_string(), "add-c".to_string()], false)
        .expect("set_depends ok");
    assert_eq!(resp.change, "add-b");
    assert_eq!(resp.depends_on, ["add-a", "add-c"]);
    let cap = mock.last();
    assert_call(&cap, "POST", "/changes/add-b/depends");
    assert_eq!(cap.body, r#"{"on":["add-a","add-c"],"remove":false}"#);
}

#[test]
fn a_409_refusal_relays_the_engine_message_verbatim() {
    // 規格「依賴寫入請求與回應」Scenario「409 拒絕原文轉發」：沿用 refused，
    // message 逐字轉發——CLI 與 fs 模式印同一句。
    let mock = serve(
        409,
        r#"{"status":409,"reason":"refused","message":"dependency cycle: add-b -> add-a -> add-b"}"#,
    );
    let err = client(&mock)
        .set_depends("add-b", &["add-a".to_string()], false)
        .unwrap_err();
    assert_eq!(err.status, Some(409));
    assert_eq!(err.reason.as_deref(), Some("refused"));
    assert_eq!(err.message, "dependency cycle: add-b -> add-a -> add-b");
    let err = client(&mock).plan().unwrap_err();
    assert_eq!(err.status, Some(409));
    assert_eq!(err.message, "dependency cycle: add-b -> add-a -> add-b");
}

#[test]
fn discussion_parity_verbs_map_a_404_to_the_typed_error() {
    // 未升級的舊 server 對新動詞回 404 → 語義化 RemoteError，不 panic。
    let mock = serve(
        404,
        r#"{"status":404,"reason":"not_found","message":"discussion 'no-such' not found"}"#,
    );
    let err = client(&mock).discard_discussion("no-such", false).unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
    assert_eq!(
        err.message, "discussion 'no-such' not found",
        "engine-class message relayed verbatim"
    );
    let err = client(&mock).link_discussion("no-such", "demo").unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
    let err = client(&mock).seal_discussion("no-such", "demo", false).unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
    let err = client(&mock).in_progress_add("demo", None).unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
}

// --- the registry mapping table, byte for byte (design decision three) ---

#[test]
fn every_registry_reason_maps_to_the_frozen_cli_message() {
    // (status, wire body, expected message, expected reason)
    let cases: Vec<(u16, &str, String, Option<&str>)> = vec![
        // Connection-layer wording is client-owned, byte-identical to the
        // current translation table.
        (
            409,
            r#"{"status":409,"reason":"revision_conflict","message":"stale"}"#,
            "content changed since you read it — re-read it and re-apply your edit".into(),
            Some("revision_conflict"),
        ),
        (
            401,
            r#"{"status":401,"reason":"permission_denied","message":"bad token"}"#,
            "authentication failed — run `speclink auth login`".into(),
            Some("permission_denied"),
        ),
        // 403 keeps the client-owned frame and relays the server's reason
        // inside it — a reader write and a non-member read differently.
        (
            403,
            r#"{"status":403,"reason":"permission_denied","message":"actor is not a member of project 'demo'"}"#,
            "access denied — actor is not a member of project 'demo'; ask a project admin".into(),
            Some("permission_denied"),
        ),
        (
            403,
            r#"{"status":403,"reason":"permission_denied","message":"your role in project 'demo' is reader; this action needs the editor role"}"#,
            "access denied — your role in project 'demo' is reader; this action needs the editor role; ask a project admin".into(),
            Some("permission_denied"),
        ),
        (
            400,
            r#"{"status":400,"reason":"internal","message":"if-match required"}"#,
            "internal speclink error — update speclink or report a bug".into(),
            Some("internal"),
        ),
        // Engine-class reasons relay the server's message verbatim, the way
        // fs mode prints engine messages.
        (
            404,
            r#"{"status":404,"reason":"not_found","message":"Change 'ghost' not found."}"#,
            "Change 'ghost' not found.".into(),
            Some("not_found"),
        ),
        (
            400,
            r#"{"status":400,"reason":"invalid_argument","message":"Unknown artifact type 'blueprint'."}"#,
            "Unknown artifact type 'blueprint'.".into(),
            Some("invalid_argument"),
        ),
        (
            400,
            r#"{"status":400,"reason":"invalid_config","message":"this project has multiple repos — set `remote.repo` in .speclink.yaml (candidates: backend, frontend)"}"#,
            "this project has multiple repos — set `remote.repo` in .speclink.yaml (candidates: backend, frontend)".into(),
            Some("invalid_config"),
        ),
        (
            409,
            r#"{"status":409,"reason":"refused","message":"change is held by chiang — coordinate, or re-claim if it was released"}"#,
            "change is held by chiang — coordinate, or re-claim if it was released".into(),
            Some("refused"),
        ),
        // Unknown reasons stay a generic error with the status for bug
        // reports only — never a panic.
        (
            418,
            r#"{"status":418,"reason":"im_a_teapot","message":"short and stout"}"#,
            "unexpected server response — update speclink or report a bug (HTTP 418)".into(),
            Some("im_a_teapot"),
        ),
    ];
    for (status, body, want_message, want_reason) in cases {
        let mock = serve(status, Box::leak(body.to_string().into_boxed_str()));
        let err = client(&mock).list_changes().unwrap_err();
        assert_eq!(err.message, want_message, "message frozen for {body}");
        assert_eq!(err.reason.as_deref(), want_reason, "reason kept for {body}");
    }
}

#[test]
fn unavailable_covers_every_5xx_before_the_reason_table() {
    // A reason the table relays below 500 does not reach it at 500 or above.
    let mock = serve(503, r#"{"status":503,"reason":"refused","message":"maintenance"}"#);
    let err = client(&mock).list_changes().unwrap_err();
    assert_eq!(
        err.message,
        "server unavailable — check the connection url (`remote.url` in .speclink.yaml or SPECLINK_STORE_URL)"
    );
    assert_eq!(err.reason, None);

    // A server that says it is unavailable, and why: its reason is shown
    // (spec remote-connection「Server 回報暫時無法服務時顯示它的原因」).
    let mock = serve(503, r#"{"status":503,"reason":"unavailable","message":"maintenance"}"#);
    let err = client(&mock).list_changes().unwrap_err();
    assert_eq!(err.message, "server unavailable — maintenance");
    assert_eq!(err.reason, None);
}

// --- context snapshot: the two-valued conditional read ---

#[test]
fn context_snapshot_fresh_posts_the_request_and_returns_the_snapshot() {
    let mock = serve(
        200,
        r#"{"snapshotId":"snap-5","policyRevision":1,"digest":"sha256:aa","documents":[{"path":"openspec/config.yaml","content":"schema: spec-driven\n","revision":1,"digest":"sha256:bb"}]}"#,
    );
    let request = ContextSnapshotRequest { change: Some("demo".into()), flow: Some("apply".into()) };
    let outcome = client(&mock).context_snapshot(&request, None).expect("snapshot ok");
    match outcome {
        ContextSnapshotOutcome::Fresh(snap) => {
            assert_eq!(snap.snapshot_id, "snap-5");
            assert_eq!(snap.documents.len(), 1);
            assert_eq!(snap.documents[0].path, "openspec/config.yaml");
        }
        ContextSnapshotOutcome::Unchanged => panic!("expected a fresh snapshot, got Unchanged"),
    }
    let cap = mock.last();
    assert_call(&cap, "POST", "/context");
    assert_eq!(
        cap.body,
        serde_json::to_string(&request).unwrap(),
        "the wire body is the request DTO serialization, nothing re-assembled"
    );
    assert_eq!(cap.header("if-none-match"), None, "no known id → no If-None-Match header");
}

#[test]
fn context_snapshot_sends_if_none_match_and_304_is_unchanged() {
    let mock = serve(304, "");
    let request = ContextSnapshotRequest { change: Some("demo".into()), flow: Some("apply".into()) };
    let outcome = client(&mock)
        .context_snapshot(&request, Some("snap-5"))
        .expect("a 304 is a normal outcome, not an error");
    assert!(matches!(outcome, ContextSnapshotOutcome::Unchanged), "a 304 is the Unchanged value");
    let cap = mock.last();
    assert_call(&cap, "POST", "/context");
    assert_eq!(
        cap.header("if-none-match"),
        Some("snap-5"),
        "the caller's known snapshot id travels as If-None-Match"
    );
}

#[test]
fn context_snapshot_translates_a_503_like_any_verb() {
    let mock = serve(503, r#"{"status":503,"reason":"unavailable","message":"maintenance"}"#);
    let request = ContextSnapshotRequest { change: None, flow: None };
    let err = client(&mock).context_snapshot(&request, None).unwrap_err();
    assert_eq!(err.message, "server unavailable — maintenance", "a 5xx shows the reason the server gave");
}

// --- review scope 組裝的 ticket 讀取（change-diff-scope spec「remote workspace
// 使用同一 host resolver」）：404＝無工單是 scope 的正常 discovery 分支 ---

#[test]
fn review_ticket_if_any_maps_not_found_to_none_and_ok_to_some() {
    let mock = serve(
        404,
        r#"{"status":404,"reason":"not_found","message":"no review ticket for change 'demo'"}"#,
    );
    let got = client(&mock).station_ticket_if_any("review", "demo").expect("a 404 reads as no ticket");
    assert!(got.is_none(), "not_found must become a clean None");
    assert_call(&mock.last(), "GET", "/changes/demo/review");

    let mock2 = serve(
        200,
        r#"{"change":"demo","rounds":[{"index":1,"scope":["src/lib.rs"],"findings":[]}],"lastRound":{"index":1,"scope":["src/lib.rs"],"findings":[]}}"#,
    );
    let got = client(&mock2).station_ticket_if_any("review", "demo").expect("200 parses");
    assert_eq!(got.expect("some ticket").change, "demo");
}

#[test]
fn review_ticket_if_any_still_surfaces_non_404_errors() {
    // 離線／認證失效不得被吞成「無工單」——那會讓 scope 假裝 discovery。
    let mock = serve(
        401,
        r#"{"status":401,"reason":"permission_denied","message":"token expired"}"#,
    );
    let err = client(&mock)
        .station_ticket_if_any("review", "demo")
        .expect_err("auth failure must stay an error");
    assert_eq!(err.reason.as_deref(), Some("permission_denied"), "typed reason survives: {err}");
}

#[test]
fn discussion_search_is_typed_and_sends_space_joined_q() {
    // discuss-search-recall「typed client 讀取搜尋回應」：關鍵字以空白接起放進 q，
    // 回應反序列化為 SearchDiscussionsResponse（不走 raw JSON）。
    let mock = serve(
        200,
        r#"{"hits":[{"slug":"transport-choice","topic":"Transport choice","status":"concluded","rounds":1,"created":"2026-08-01","path":"discussions/archive/2026-08-01-transport-choice.md","archived":true,"matches":[{"kind":"deferred","where":"conclusion","text":"**Deferred**: SSE reconnect"}]}]}"#,
    );
    let resp = client(&mock)
        .search_discussions(&["golden".to_string(), "sse".to_string()])
        .expect("search ok");
    assert_eq!(resp.hits.len(), 1);
    let hit = &resp.hits[0];
    assert_eq!(hit.info.slug, "transport-choice");
    assert!(hit.info.archived);
    assert_eq!(hit.info.created_by, None, "absent createdBy is None");
    assert_eq!(hit.info.kind, None, "absent kind is None");
    assert_eq!(hit.matches[0].kind, "deferred");
    assert_eq!(hit.matches[0].where_, "conclusion");
    assert_eq!(hit.matches[0].text, "**Deferred**: SSE reconnect");

    let cap = mock.last();
    assert_eq!(cap.method, "GET");
    let (path, query) = cap.path.split_once('?').expect("a query string");
    assert!(path.ends_with("/discussions/search"), "path was {path}");
    let q = query
        .strip_prefix("q=")
        .expect("single q parameter")
        .replace('+', " ")
        .replace("%20", " ");
    assert_eq!(q, "golden sse", "keywords travel space-joined in one q");
}

// --- remote-read-verbs: trace, the strict plan, evidence of an archived change, the list times ---

#[test]
fn trace_gets_the_typed_chain_of_one_capability() {
    // 規格「溯源回應 payload」：GET /trace/{capability} 回型別化的 TraceResponse。
    let mock = serve(
        200,
        r#"{"capability":"auth","requirements":[{"name":"Session","source":"beta"}],"changes":[{"name":"alpha","archivedDir":"2026-11-01-alpha","fromDiscussion":"origin-talk","evidence":[{"taskId":"tsk_a","files":["src/a.rs"]}]},{"name":"beta","archivedDir":"2026-11-02-beta","fromDiscussion":null,"evidence":null}],"discussions":[{"slug":"origin-talk","archived":true,"promotedTo":[{"change":"alpha","capabilities":["auth"]}]}]}"#,
    );
    let trace = client(&mock).trace("auth").expect("trace ok");
    assert_eq!(trace.capability, "auth");
    assert_eq!(trace.changes[0].archived_dir, "2026-11-01-alpha");
    assert_eq!(trace.changes[1].evidence, None);
    assert_eq!(trace.discussions[0].promoted_to[0].change, "alpha");
    let call = mock.last();
    assert_call(&call, "GET", "/trace/auth");
    assert_eq!(call.header("x-speclink-repo"), Some("backend"));
}

#[test]
fn trace_of_an_unknown_capability_relays_the_engines_line() {
    let mock = serve(
        404,
        r#"{"status":404,"reason":"not_found","message":"Capability 'auth-flow' is not in the canonical specs.\nNo similar capability names found."}"#,
    );
    let err = client(&mock).trace("auth-flow").unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("not_found"));
    assert_eq!(err.message, "Capability 'auth-flow' is not in the canonical specs.\nNo similar capability names found.");
}

#[test]
fn plan_strict_asks_for_the_strict_overlap_plan() {
    // 規格「溯源回應 payload」：帶嚴格重疊旗標取得 plan 回應，沿用既有的 plan payload。
    let mock = serve(
        200,
        r#"{"waves":[{"index":1,"changes":["a"]},{"index":2,"changes":["b"]}],"changes":[{"name":"a","wave":1,"stage":"proposed","ready":true},{"name":"b","wave":2,"stage":"proposed","blockedBy":["a"],"ready":false}],"next":"a","skipped":[],"strictOverlap":true}"#,
    );
    let plan = client(&mock).plan_strict().expect("strict plan ok");
    assert_eq!(plan.waves.len(), 2);
    assert_eq!(plan.changes[1].blocked_by, ["a"]);
    let call = mock.last();
    assert_call(&call, "GET", "/plan?strictOverlap=true");
    // The plain plan still sends no query.
    client(&mock).plan().expect("plan ok");
    assert_call(&mock.last(), "GET", "/plan");
}

#[test]
fn archived_list_carries_the_why_excerpt_when_the_server_sends_one() {
    // client-protocol「已封存清單回應的說明欄位」：有值帶回，舊版 Server 沒有這個鍵時是沒有值。
    let mock = serve(
        200,
        r#"{"archived":[{"datedName":"2026-11-22-add-two","date":"2026-11-22","name":"add-two","specCount":0,"whyExcerpt":"看板搜尋列缺席，跨卡找東西只能逐欄翻。"},{"datedName":"2026-11-10-old-one","date":"2026-11-10","name":"old-one","specCount":0}]}"#,
    );
    let listed = client(&mock).archived_list().expect("archived list ok");
    assert_call(&mock.last(), "GET", "/archived");
    assert_eq!(listed.archived[0].why_excerpt.as_deref(), Some("看板搜尋列缺席，跨卡找東西只能逐欄翻。"));
    assert_eq!(listed.archived[1].why_excerpt, None);
    let back = serde_json::to_value(&listed).unwrap();
    assert!(back["archived"][1].get("whyExcerpt").is_none(), "absent means not serialized: {back}");
}

#[test]
fn change_evidence_carries_the_archived_name_when_the_server_sends_one() {
    let archived = serve(
        200,
        r#"{"entries":[{"taskId":"tsk_a","taskDesc":"1.1 First","touchedFiles":["src/a.rs"],"recordedAt":"2026-11-12T03:00:00Z"}],"archivedAs":"2026-11-12-demo"}"#,
    );
    let evidence = client(&archived).change_evidence("demo").expect("evidence ok");
    assert_eq!(evidence.archived_as.as_deref(), Some("2026-11-12-demo"));
    assert_eq!(evidence.entries[0].task_id, "tsk_a");
    assert_call(&archived.last(), "GET", "/changes/demo/evidence");

    let active = serve(200, r#"{"entries":[]}"#);
    let evidence = client(&active).change_evidence("demo").expect("evidence ok");
    assert_eq!(evidence.archived_as, None);
    assert!(
        serde_json::to_value(&evidence).unwrap().get("archivedAs").is_none(),
        "absent means not serialized"
    );
}

#[test]
fn list_changes_carries_the_two_times_and_reads_a_server_that_sends_neither() {
    let dated = serve(
        200,
        r#"{"changes":[{"name":"demo","created":"2026-11-01","modifiedAt":"2026-11-12T03:00:00Z"}]}"#,
    );
    let changes = client(&dated).list_changes().expect("list ok").changes;
    assert_eq!(changes[0].created.as_deref(), Some("2026-11-01"));
    assert_eq!(changes[0].modified_at.as_deref(), Some("2026-11-12T03:00:00Z"));

    let undated = serve(200, r#"{"changes":[{"name":"demo","created":"2026-11-01"}]}"#);
    let changes = client(&undated).list_changes().expect("list ok").changes;
    assert_eq!(changes[0].modified_at, None);
    assert_eq!(changes[0].created.as_deref(), Some("2026-11-01"));
}

#[test]
fn a_name_with_a_separator_stays_inside_its_path_segment() {
    // A `/`, a space or a `?` in a name must not turn into another path or a
    // query: the server answers for the name as it was typed.
    let mock = serve(404, r#"{"status":404,"reason":"not_found","message":"Change 'a/b' not found."}"#);
    let err = client(&mock).change_evidence("a/b").unwrap_err();
    assert_eq!(err.message, "Change 'a/b' not found.");
    assert_call(&mock.last(), "GET", "/changes/a%2Fb/evidence");

    client(&mock).trace("../changes/demo/evidence?x=1 #y").unwrap_err();
    assert_call(&mock.last(), "GET", "/trace/..%2Fchanges%2Fdemo%2Fevidence%3Fx%3D1%20%23y");

    // A plain name goes out as it is.
    client(&mock).trace("user-auth_v2.1").unwrap_err();
    assert_call(&mock.last(), "GET", "/trace/user-auth_v2.1");
}

#[test]
fn a_name_cannot_make_a_request_act_on_something_else() {
    // `#` and `?` cut a path short and a `/` or a `..` moves it: the request
    // would delete or write what another name stands for.
    let own = sent(404, "");
    let client = own.client();
    let _ = client.discard("demo#x", false);
    let _ = client.discard("demo?force=true#", false);
    let _ = client.discard("../discussions/topic-one", false);
    let _ = client.discard_discussion("../changes/demo", true);
    let _ = client.put_artifact("demo", "specs/a#b/c", "text", 0);
    let _ = client.task_undone("demo", "1/../2?x");
    let _ = client.spec_document("a/b");
    let _ = client.station_discard("review", "demo?");
    let sent: Vec<String> =
        own.requests().iter().map(|r| format!("{} {}", r.method, r.url.split_once("/acme").unwrap().1)).collect();
    assert_eq!(
        sent,
        [
            "DELETE /changes/demo%23x?force=false",
            "DELETE /changes/demo%3Fforce%3Dtrue%23?force=false",
            "DELETE /changes/..%2Fdiscussions%2Ftopic-one?force=false",
            "DELETE /discussions/..%2Fchanges%2Fdemo?force=true",
            // The `/` of a document's path stays: it is part of the route.
            "PUT /changes/demo/artifacts/specs/a%23b/c",
            "POST /changes/demo/tasks/1%2F..%2F2%3Fx/undone",
            "GET /specs/a%2Fb/document",
            "DELETE /changes/demo%3F/review",
        ]
    );

    // No method puts a name into a path as it is.
    let source = include_str!("../../src/client.rs").split("#[cfg(test)]").next().unwrap();
    let code: String = source.lines().filter(|line| !line.trim_start().starts_with("//")).collect();
    for raw in ["/{name}", "/{slug}", "/{task_id}", "/{artifact}", "/{capability}", "/{dated_name}"] {
        assert!(!code.contains(raw), "client.rs has {raw}: use encode_segment");
    }
}

#[test]
fn an_archived_name_with_a_separator_stays_inside_its_path_segment() {
    // The archived name comes from the server (`archivedAs`): a `#` or a `?`
    // in it must not cut the path short. The document path keeps its `/`.
    let mock = serve(404, r#"{"status":404,"reason":"not_found","message":"no such document"}"#);
    client(&mock).archived_artifact("2026-11-30-a#b?c", "specs/auth/spec.md").unwrap_err();
    assert_call(&mock.last(), "GET", "/archived/2026-11-30-a%23b%3Fc/artifacts/specs/auth/spec.md");
    client(&mock).archived_capabilities("2026-11-30-a#b?c").unwrap_err();
    assert_call(&mock.last(), "GET", "/archived/2026-11-30-a%23b%3Fc/capabilities");
    client(&mock).archived_change("2026-11-30-a#b?c").unwrap_err();
    assert_call(&mock.last(), "GET", "/archived/2026-11-30-a%23b%3Fc");
}

#[test]
fn plan_strict_refuses_a_plan_the_server_does_not_call_strict() {
    // A server from before the strict plan ignores the query and answers the
    // plain plan. Handing that back as the strict one would be a wrong answer.
    let old = serve(
        200,
        r#"{"waves":[{"index":1,"changes":["a","b"]}],"changes":[{"name":"a","wave":1,"stage":"proposed","ready":true},{"name":"b","wave":1,"stage":"proposed","ready":true}],"next":"a","skipped":[]}"#,
    );
    let err = client(&old).plan_strict().unwrap_err();
    assert_eq!(
        err.message,
        "this server does not support plan --strict-overlap — update the server, or run the plan without the flag"
    );
    assert_call(&old.last(), "GET", "/plan?strictOverlap=true");
    // The plain plan of the same server still reads.
    assert_eq!(client(&old).plan().expect("plan ok").waves.len(), 1);
}


// --- the caller's own way to send (spec client-protocol「用戶端的請求可以由呼叫端送出」) ---

/// A transport of a caller: it keeps every request and answers all of them
/// with one response.
#[derive(Clone)]
struct Sent {
    requests: Arc<Mutex<Vec<Request>>>,
    status: u16,
    body: &'static str,
}

impl Transport for Sent {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        self.requests.lock().unwrap().push(request.clone());
        Ok(Response { status: self.status, body: self.body.as_bytes().to_vec() })
    }
}

fn sent(status: u16, body: &'static str) -> Sent {
    Sent { requests: Arc::default(), status, body }
}

impl Sent {
    fn client(&self) -> Client {
        let base = "http://speclink.invalid/api/speclink/v1/projects/acme";
        Client::with_transport(base, Some("backend"), Box::new(self.clone()))
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

#[test]
fn a_request_differs_only_in_the_login_when_the_caller_sends_it() {
    let answer = r#"{"artifact":"proposal","version":2}"#;
    let mock = serve(200, answer);
    let base = mock.base.replace("/demo", "/acme");
    let own = sent(200, answer);
    for client in [Client::new(&base, "tok", Some("backend")), own.client()] {
        client.put_artifact("demo", "proposal", "# 提案\n", 1).expect("the write is accepted");
        client.search("登入 & 登出").ok();
    }

    let wire = mock.captured.lock().unwrap().clone();
    let given = own.requests();
    assert_eq!((wire.len(), given.len()), (2, 2));
    for (wire, given) in wire.iter().zip(&given) {
        assert_eq!(wire.method, given.method);
        assert_eq!(format!("http://speclink.invalid{}", wire.path), given.url);
        assert_eq!(wire.body.as_bytes(), given.body.as_deref().unwrap_or_default());
        for (name, value) in &given.headers {
            assert_eq!(wire.header(name), Some(value.as_str()), "{name}");
        }
        let names: Vec<String> = given.headers.iter().map(|(name, _)| name.to_ascii_lowercase()).collect();
        assert!(names.contains(&"x-speclink-repo".to_string()), "{names:?}");
        assert!(names.contains(&"x-speclink-api-version".to_string()), "{names:?}");
        assert!(!names.contains(&"authorization".to_string()), "{names:?}");
        assert_eq!(wire.header("authorization"), Some("Bearer tok"));
    }
    assert!(given[1].body.is_none(), "a request without content has no body");
}

#[test]
fn a_refusal_reads_the_same_when_the_caller_sends_the_request() {
    let answer = r#"{"status":409,"reason":"refused","message":"change 'demo' has unfinished tasks"}"#;
    let mock = serve(409, answer);
    let direct = client(&mock).get_change("demo").unwrap_err();
    let given = sent(409, answer).client().get_change("demo").unwrap_err();
    assert_eq!(given.message, "change 'demo' has unfinished tasks");
    assert_eq!((given.message, given.reason, given.status), (direct.message, direct.reason, direct.status));
}

#[test]
fn a_redirect_is_not_followed_when_the_caller_sends_the_request() {
    let own = sent(302, "<html>moved</html>");
    let err = own.client().get_change("demo").unwrap_err();
    assert_eq!(err.message, "unexpected server response — the server did not return valid JSON");
    assert_eq!(own.requests().len(), 1);
}

#[test]
fn a_snapshot_is_not_taken_from_a_redirect() {
    // The content reads as a snapshot, and still is not this Server's answer.
    let own = sent(302, r#"{"snapshotId":"snap-6","policyRevision":1,"digest":"sha256:aa","documents":[]}"#);
    let request = ContextSnapshotRequest { change: None, flow: None };
    let err = own.client().context_snapshot(&request, None).unwrap_err();
    assert_eq!(err.message, "unexpected server response — the server did not return valid JSON");
}

#[test]
fn a_client_without_a_repo_takes_the_one_the_handshake_confirmed() {
    let sent_repo = |given: Option<&str>, key: &str| {
        let binding = serde_json::from_value(serde_json::json!({
            "actor": { "id": "u", "name": "U" },
            "project": { "id": "p" },
            "repo": { "id": "r", "key": key },
            "apiVersion": "1",
            "engineVersion": "1.0.0",
        }))
        .unwrap();
        let own = sent(200, r#"{"changes":[]}"#);
        let client = Client::with_transport("http://speclink.invalid/projects/acme", given, Box::new(own.clone()));
        client.with_confirmed_repo(&binding).list_changes().unwrap();
        own.requests()[0].headers.iter().find(|(name, _)| *name == "X-Speclink-Repo").map(|(_, value)| value.clone())
    };
    assert_eq!(sent_repo(None, "backend").as_deref(), Some("backend"));
    assert_eq!(sent_repo(Some("frontend"), "backend").as_deref(), Some("frontend"), "a repo of its own stays");
    // A key that cannot stand in a header is left out: a request with it would
    // fail as a Server that cannot be reached.
    assert_eq!(sent_repo(None, "後端"), None);
    assert_eq!(sent_repo(None, ""), None);
}

#[test]
fn an_unchanged_snapshot_reads_the_same_when_the_caller_sends_the_request() {
    let own = sent(304, "");
    let request = ContextSnapshotRequest { change: None, flow: None };
    let outcome = own.client().context_snapshot(&request, Some("snap-5")).expect("a 304 is a normal outcome");
    assert!(matches!(outcome, ContextSnapshotOutcome::Unchanged));
    assert!(own.requests()[0].headers.contains(&("If-None-Match", "snap-5".to_string())));
}

#[test]
fn the_handshake_checks_the_version_when_the_caller_sends_the_request() {
    let own = sent(
        200,
        r#"{"actor":{"id":"u_42","name":"王小明"},"project":{"id":"prj_01H","key":"acme","name":"Acme"},"repo":{"id":"repo_01H","key":"backend","name":"Backend"},"apiVersion":"2","engineVersion":"9.0.0"}"#,
    );
    let err = own.client().handshake().unwrap_err();
    assert_eq!(err.reason.as_deref(), Some("api_version_unsupported"), "{err}");
}
