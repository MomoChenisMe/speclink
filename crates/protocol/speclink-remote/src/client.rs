//! The single request layer plus the per-verb path mapping.
//!
//! Every project-bound request carries the contract headers (`Authorization`,
//! `X-Speclink-Api-Version`, and `X-Speclink-Repo` when selected); the
//! pre-binding `/scopes` request carries only its bearer. Every non-2xx response
//! goes through the protocol registry mapping. Requests and responses are
//! speclink-protocol DTOs end to end — no verb assembles or picks apart raw JSON,
//! and no verb re-implements transport or error handling.

use crate::transport::{Http, HttpPool, Request, Response, Transport};
use crate::{translate_protocol_error, RemoteError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use speclink_protocol::binding::BindingResponse;
use speclink_protocol::command::{
    AddDiscussionRoundRequest, AddDiscussionRoundResponse, AddReviewRoundRequest,
    AddReviewRoundResponse, ArchiveDiscussionResponse, ArchiveResponse, BindDiscussionRequest,
    BindDiscussionResponse, CarryStampsRequest, CarryStampsResponse, ClaimReleaseResponse, ClaimResponse, ConcludeDiscussionRequest, ConcludeDiscussionResponse,
    CreateChangeRequest, CreateChangeResponse, CreateDiscussionRequest, CreateDiscussionResponse,
    FreeFields, SetFieldsRequest, SetFieldsResponse,
    DiscardDiscussionResponse, DiscardResponse, DiscardReviewResponse, DiscussRestoreResponse, DiscussSetCutRequest,
    DiscussSetCutResponse, InProgressRemoveResponse,
    LanguageReplaceRequest, LanguageReplaceResponse,
    MarkInProgressRequest, MoveTaskRequest, MoveTaskResponse, PromoteDiscussionRequest, PromoteDiscussionResponse,
    PutArtifactRequest, PutArtifactResponse, RankChangeRequest, RankChangeResponse,
    ReportLandedRequest, ReportLandedResponse, ReviewScopeEntryDto, ReviewTicketResponse,
    SetDependsRequest, SetDependsResponse, SetDiscussionContextRequest, SetSchemaRequest,
    SetSchemaResponse, StampReviewRequest, StampReviewResponse, TaskDoneRequest, TaskDoneResponse,
    TaskUndoneResponse,
};
use speclink_protocol::skills::{SkillsRequest, SkillsResponse};
use speclink_protocol::context::{ContextSnapshot, ContextSnapshotRequest};
use speclink_protocol::drift::SpecDriftResponse;
use speclink_protocol::query::{
    AnalyzeReportResponse, ApplyInstructions, ArchivedChangeResponse, ArchivedListResponse, ArtifactContent,
    ArtifactInstructions, BoardOrderResponse, ChangeEvidenceResponse, ChangeStatus,
    ConfigResponse, ImportBundle,
    ImportReportResponse, ScopeBundle, ScopeImportResponse, LanguageResponse, ListChangesResponse, ListDiscussionsResponse,
    ListSpecsResponse, PlanResponse, PutBoardOrderRequest, PutBoardOrderResponse, PutConfigRequest,
    PutConfigResponse, ScopesResponse, SearchDiscussionsResponse, SearchResponse,
    ShowDiscussionResponse, StampsResponse,
    SpecDocumentResponse, TraceResponse, ValidateChangeResponse, WhoamiResponse,
};

/// What [`Client::plan_strict`] says of a server that answered the plain plan.
const STRICT_PLAN_UNSUPPORTED: &str =
    "this server does not support plan --strict-overlap — update the server, or run the plan without the flag";

/// What `claim --release` says to a server that has no release endpoint.
const CLAIM_RELEASE_UNSUPPORTED: &str = "this server does not support claim --release — update the server";

/// What `language replace` says to a server that has no write endpoint for
/// the LANGUAGE document.
const LANGUAGE_REPLACE_UNSUPPORTED: &str = "this server does not support language replace — update the server";

/// What `discuss restore` says to a server that has no restore endpoint.
const DISCUSS_RESTORE_UNSUPPORTED: &str = "this server does not support discuss restore — update the server";
const DISCUSS_SET_CUT_UNSUPPORTED: &str = "this server does not support discuss set-cut — update the server";

/// The three slugs that cannot travel as a path segment ([`encode_segment`]),
/// refused before any request with the engine's own line: the server's answer
/// for the path they make is a 404 with no engine reason, which would read as
/// a server without the endpoint.
fn check_slug_segment(slug: &str) -> Result<(), RemoteError> {
    if !matches!(slug, "" | "." | "..") {
        return Ok(());
    }
    Err(RemoteError {
        message: format!("invalid slug '{slug}' — a discussion slug is one name, not a path"),
        reason: None,
        status: None,
        evidence: None,
    })
}

/// A read whose `not_found` answer is a normal one: there is none. Every other
/// error stays an error.
fn if_any<T>(read: Result<T, RemoteError>) -> Result<Option<T>, RemoteError> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.reason.as_deref() == Some("not_found") => Ok(None),
        Err(e) => Err(e),
    }
}

/// A 404 with no engine reason is a server's answer for a path it does not
/// have — a server from before the endpoint — so it becomes `unsupported`.
/// The engine's own `not_found` carries a reason, and keeps its message.
fn or_unsupported(e: RemoteError, unsupported: &str) -> RemoteError {
    match (e.status, &e.reason) {
        (Some(404), None) => RemoteError { message: unsupported.to_string(), ..e },
        _ => e,
    }
}

/// `text` percent-encoded as one path segment: every byte outside RFC 3986's
/// unreserved set is encoded, so a `/`, `?`, `#` or space in a name stays
/// inside its segment and the server answers for the name as it was typed.
/// Three names cannot travel as a segment: the two dot names are left as they
/// are — no encoding keeps them from being read as path steps — and the empty
/// name leaves no segment at all. The server has no route for what the path
/// becomes, so they end as its 404, not as the Engine's own line.
fn encode_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// A document's path inside its change (`specs/<capability>`): each step is a
/// segment, and the `/` between them belongs to the route.
fn encode_path(path: &str) -> String {
    path.split('/').map(encode_segment).collect::<Vec<_>>().join("/")
}

/// The contract major version this client speaks (`X-Speclink-Api-Version`)
/// — the protocol crate's constant is the single source.
pub const API_VERSION: &str = speclink_protocol::API_VERSION;

fn not_valid_json() -> RemoteError {
    RemoteError {
        message: "unexpected server response — the server did not return valid JSON".into(),
        reason: None,
        status: None,
        evidence: None,
    }
}

fn parse<T: DeserializeOwned>(response: &Response) -> Result<T, RemoteError> {
    serde_json::from_slice(&response.body).map_err(|_| not_valid_json())
}

/// The bare-object body for verbs whose request carries no fields.
#[derive(Serialize)]
struct Empty {}

/// The outcome of a context snapshot request: the scope was unchanged since the
/// caller's known snapshot id (a 304 with no body), or a fresh snapshot. The
/// two-valued shape lets a projection refresh skip rewriting when nothing moved.
#[derive(Debug)]
pub enum ContextSnapshotOutcome {
    /// The scope state token still matches the caller's known snapshot id.
    Unchanged,
    /// A fresh consistent snapshot of the scope's context documents.
    Fresh(ContextSnapshot),
}

/// The flags of one archive, by name: five booleans side by side could be
/// swapped without an error. The default is an archive with no flag.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArchiveFlags {
    pub carry_review: bool,
    pub carry_verify: bool,
    /// These three need a server whose handshake declares `archiveFlags`, see
    /// [`ArchiveFlags::need_the_declaration`].
    pub skip_specs: bool,
    pub no_validate: bool,
    pub mark_tasks_complete: bool,
}

impl ArchiveFlags {
    /// The flags that need the declaration, each with its query parameter.
    fn declared(&self) -> [(bool, &'static str); 3] {
        // Every field by name: a new flag does not compile until this list has
        // it, or says that it needs no declaration.
        let Self { carry_review: _, carry_verify: _, skip_specs, no_validate, mark_tasks_complete } = *self;
        [(skip_specs, "skipSpecs"), (no_validate, "noValidate"), (mark_tasks_complete, "markTasksComplete")]
    }

    /// Whether a flag is set that an older server drops without a word: it
    /// archives as if the flag were not there. The caller checks this against
    /// the handshake's `archiveFlags` before it calls [`Client::archive`].
    pub fn need_the_declaration(&self) -> bool {
        self.declared().iter().any(|(set, _)| *set)
    }
}

/// A client bound to one project-scoped base URL, one way to reach the Server
/// (with its login), and (optionally) one repo identity.
pub struct Client {
    base: String,
    api_root: String,
    repo: Option<String>,
    transport: Box<dyn Transport>,
}

impl Client {
    /// `base_url` is the project-scoped connection URL (a trailing slash is
    /// tolerated); `repo` is the registered repo name from the connection
    /// file, when declared.
    pub fn new(base_url: &str, token: &str, repo: Option<&str>) -> Client {
        Client::with_transport(base_url, repo, Box::new(Http::new(HttpPool::new(), token.to_string())))
    }

    /// [`Client::new`] over the caller's own way to send a request, which has
    /// the login too. The requests, the handshake and the error translation
    /// are the same ones.
    pub fn with_transport(base_url: &str, repo: Option<&str>, transport: Box<dyn Transport>) -> Client {
        let base = base_url.trim_end_matches('/').to_string();
        let api_root = base
            .rsplit_once("/projects/")
            .map(|(root, _project)| root.to_string())
            .unwrap_or_else(|| base.clone());
        Client {
            base,
            api_root,
            repo: repo.map(str::to_string),
            transport,
        }
    }

    /// This client for the requests after the handshake that gave `binding`: a
    /// client with no repo of its own names the one that was confirmed. A key
    /// that cannot stand in a header is left out, and the Server takes the
    /// project's only repo, as it did for the handshake.
    pub fn with_confirmed_repo(mut self, binding: &BindingResponse) -> Client {
        let key = &binding.repo.key;
        if self.repo.is_none() && !key.is_empty() && key.bytes().all(|byte| matches!(byte, b' '..=b'~')) {
            self.repo = Some(key.clone());
        }
        self
    }

    /// The project-scoped connection URL, without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base
    }

    /// One project-bound request skeleton with the contract headers — every
    /// bound call, handshake included, goes through here exactly once.
    fn request(&self, method: &'static str, path: &str) -> Request {
        let mut headers = vec![("X-Speclink-Api-Version", API_VERSION.to_string())];
        if let Some(repo) = &self.repo {
            headers.push(("X-Speclink-Repo", repo.clone()));
        }
        Request { method, url: format!("{}{}", self.base, path), headers, body: None }
    }

    /// A bound `GET` of `path` with one query parameter, form-encoded:
    /// whitespace and non-ASCII text travel without raw URL assembly.
    fn get_with_query<T: DeserializeOwned>(&self, path: &str, name: &str, value: &str) -> Result<T, RemoteError> {
        let mut request = self.request("GET", path);
        let query = url::form_urlencoded::Serializer::new(String::new()).append_pair(name, value).finish();
        request.url = format!("{}?{query}", request.url);
        self.send_request::<T, Empty>(request, None)
    }

    /// Identity-scoped request before a project/repo is chosen. `/scopes`
    /// deliberately carries only its bearer: sending a fabricated repo header
    /// would make the chooser prerequisite depend on the choice it must return.
    fn identity_request(&self, method: &'static str, path: &str) -> Request {
        Request { method, url: format!("{}{}", self.api_root, path), headers: Vec::new(), body: None }
    }

    /// One request through the contract's header and error rules. Every verb
    /// funnels through here — the body is the request DTO's serialization,
    /// the response parses into the response DTO, and translation exists
    /// exactly once.
    fn send<T: DeserializeOwned, B: Serialize>(
        &self,
        method: &'static str,
        path: &str,
        body: Option<&B>,
        extra_headers: &[(&'static str, &str)],
    ) -> Result<T, RemoteError> {
        let mut request = self.request(method, path);
        request.headers.extend(extra_headers.iter().map(|(name, value)| (*name, value.to_string())));
        self.send_request(request, body)
    }

    /// Execute an already-built request through the one response/error
    /// translation path. This supports the identity-only and query-parameter
    /// variants without duplicating protocol handling.
    fn send_request<T: DeserializeOwned, B: Serialize>(
        &self,
        request: Request,
        body: Option<&B>,
    ) -> Result<T, RemoteError> {
        parse(&self.exchange(request, body)?)
    }

    /// Send one request and wait for its answer: one of the 2xx, or a 304. The
    /// others are errors here, for every transport alike.
    fn exchange<B: Serialize>(&self, mut request: Request, body: Option<&B>) -> Result<Response, RemoteError> {
        if let Some(payload) = body {
            request.headers.push(("Content-Type", "application/json".to_string()));
            request.body = Some(serde_json::to_vec(payload).expect("a request DTO serializes"));
        }
        let response = self.transport.send(&request)?;
        if response.status >= 400 {
            return Err(translate_protocol_error(response.status, &String::from_utf8_lossy(&response.body)));
        }
        // A redirect that the transport did not follow has no content of ours.
        if !matches!(response.status, 200..=299 | 304) {
            return Err(not_valid_json());
        }
        Ok(response)
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, RemoteError> {
        self.send::<T, Empty>("GET", path, None, &[])
    }

    fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, RemoteError> {
        self.send("POST", path, Some(body), &[])
    }

    // --- binding handshake (the connection precondition, fail closed) ---

    /// `GET /binding` — the handshake that precedes any verb flow. The only
    /// client-side judgment is API version compatibility; a missing,
    /// unauthorized, or ambiguous binding arrives as the server's registry
    /// refusal and is relayed, never resolved by probing or picking a
    /// candidate. Capability declarations (events transports, polling) are
    /// parsed and kept — no event connection is opened here.
    pub fn handshake(&self) -> Result<BindingResponse, RemoteError> {
        let binding: BindingResponse = self.get("/binding")?;
        if binding.api_version != API_VERSION {
            return Err(RemoteError {
                message: crate::UPGRADE.into(),
                reason: Some(crate::API_VERSION_UNSUPPORTED.into()),
                status: None,
                evidence: None,
            });
        }
        Ok(binding)
    }

    // --- read path ---

    /// `GET /scopes` — identity-only membership discovery. The client is
    /// usually constructed from one project URL, so this call derives the API
    /// root and intentionally omits repo/version binding headers.
    pub fn list_scopes(&self) -> Result<ScopesResponse, RemoteError> {
        self.send_request::<ScopesResponse, Empty>(self.identity_request("GET", "/scopes"), None)
    }

    /// `GET /changes`
    pub fn list_changes(&self) -> Result<ListChangesResponse, RemoteError> {
        self.get("/changes")
    }

    /// `GET /changes/{name}`
    pub fn get_change(&self, name: &str) -> Result<ChangeStatus, RemoteError> {
        self.get(&format!("/changes/{}", encode_segment(name)))
    }

    /// `GET /changes/{name}/instructions/apply`
    pub fn apply_instructions(&self, name: &str) -> Result<ApplyInstructions, RemoteError> {
        self.get(&format!("/changes/{}/instructions/apply", encode_segment(name)))
    }

    /// `GET /changes/{name}/instructions/{artifact}`
    pub fn artifact_instructions(
        &self,
        name: &str,
        artifact: &str,
    ) -> Result<ArtifactInstructions, RemoteError> {
        self.get(&format!("/changes/{}/instructions/{}", encode_segment(name), encode_path(artifact)))
    }

    /// `GET /changes/{name}/artifacts/{artifact}`
    pub fn get_artifact(&self, name: &str, artifact: &str) -> Result<ArtifactContent, RemoteError> {
        self.get(&format!("/changes/{}/artifacts/{}", encode_segment(name), encode_path(artifact)))
    }

    /// [`get_artifact`](Self::get_artifact) for a document that a change need
    /// not have.
    pub fn artifact_if_any(&self, name: &str, artifact: &str) -> Result<Option<ArtifactContent>, RemoteError> {
        if_any(self.get_artifact(name, artifact))
    }

    /// `GET /changes/{name}/drift` — the change's spec-side drift and the basis
    /// digests of the snapshot it was computed at. The workspace side is the
    /// caller's own to collect: it is not on the wire and never was.
    pub fn spec_drift(&self, name: &str) -> Result<SpecDriftResponse, RemoteError> {
        self.get(&format!("/changes/{}/drift", encode_segment(name)))
    }

    /// `GET /specs`
    pub fn list_specs(&self) -> Result<ListSpecsResponse, RemoteError> {
        self.get("/specs")
    }

    /// `GET /specs/{capability}/document`
    pub fn spec_document(&self, capability: &str) -> Result<SpecDocumentResponse, RemoteError> {
        self.get(&format!("/specs/{}/document", encode_segment(capability)))
    }

    /// `GET /archived`
    pub fn archived_list(&self) -> Result<ArchivedListResponse, RemoteError> {
        self.get("/archived")
    }

    /// `GET /archived/{name}` — one archived change's metadata, by its
    /// archived name or its own name (its newest archive).
    pub fn archived_change(&self, name: &str) -> Result<ArchivedChangeResponse, RemoteError> {
        self.get(&format!("/archived/{}", encode_segment(name)))
    }

    /// `GET /archived/{datedName}/artifacts/{artifact}`
    pub fn archived_artifact(
        &self,
        dated_name: &str,
        artifact: &str,
    ) -> Result<SpecDocumentResponse, RemoteError> {
        self.get(&format!("/archived/{}/artifacts/{}", encode_segment(dated_name), encode_path(artifact)))
    }

    /// `GET /archived/{datedName}/capabilities`
    pub fn archived_capabilities(&self, dated_name: &str) -> Result<Vec<String>, RemoteError> {
        self.get(&format!("/archived/{}/capabilities", encode_segment(dated_name)))
    }

    /// `GET /search?q=...`
    pub fn search(&self, query: &str) -> Result<SearchResponse, RemoteError> {
        self.get_with_query("/search", "q", query)
    }

    /// `GET /language`
    pub fn language(&self) -> Result<LanguageResponse, RemoteError> {
        self.get("/language")
    }

    /// `PUT /language` — write the whole LANGUAGE document; `created` says
    /// whether the server had none before.
    pub fn replace_language(&self, content: &str) -> Result<LanguageReplaceResponse, RemoteError> {
        let body = LanguageReplaceRequest { content: content.to_string() };
        self.send("PUT", "/language", Some(&body), &[]).map_err(|e| or_unsupported(e, LANGUAGE_REPLACE_UNSUPPORTED))
    }

    /// `GET /config`
    pub fn config(&self) -> Result<ConfigResponse, RemoteError> {
        self.get("/config")
    }

    /// `GET /board-order` — the scope's opaque board-order document; an
    /// absent document is a normal state (`content` null).
    pub fn board_order(&self) -> Result<BoardOrderResponse, RemoteError> {
        self.get("/board-order")
    }

    /// `GET /plan` — the scope's change-level execution order, ranked by the
    /// scope's board resource. A dependency cycle comes back as a `refused`
    /// 409 carrying the engine's cycle line verbatim.
    pub fn plan(&self) -> Result<PlanResponse, RemoteError> {
        self.get("/plan")
    }

    /// `GET /plan?strictOverlap=true` — the plan before requirement-level
    /// overlap, in the payload of [`Client::plan`] with its `strictOverlap`
    /// mark. A server from before the strict plan ignores the query and
    /// answers the plain plan without the mark: that is an error here, never
    /// a plan handed back as the strict one.
    pub fn plan_strict(&self) -> Result<PlanResponse, RemoteError> {
        let plan: PlanResponse = self.get_with_query("/plan", "strictOverlap", "true")?;
        if !plan.strict_overlap {
            return Err(RemoteError {
                message: STRICT_PLAN_UNSUPPORTED.to_string(),
                reason: None,
                status: None,
                evidence: None,
            });
        }
        Ok(plan)
    }

    /// `GET /trace/{capability}` — the capability's provenance chain. An
    /// unknown capability comes back as a `not_found` 404 carrying the
    /// engine's line with its near names.
    pub fn trace(&self, capability: &str) -> Result<TraceResponse, RemoteError> {
        self.get(&format!("/trace/{}", encode_segment(capability)))
    }

    /// `GET /changes/{name}/evidence` — the recorded completion evidence of
    /// the change the name stands for: an active one, else the newest archived
    /// one (the response then names it). A change that never recorded any
    /// answers with an empty set; a name that is no change is a `not_found`.
    pub fn change_evidence(&self, name: &str) -> Result<ChangeEvidenceResponse, RemoteError> {
        self.get(&format!("/changes/{}/evidence", encode_segment(name)))
    }

    /// `GET /whoami`
    pub fn whoami(&self) -> Result<WhoamiResponse, RemoteError> {
        self.get("/whoami")
    }

    // --- context snapshot ---

    /// `POST /context` with the request body and, when the caller already holds
    /// a snapshot, its id as `If-None-Match`. A 304 (the scope state token still
    /// matches) is [`ContextSnapshotOutcome::Unchanged`]; a 200 is a fresh
    /// snapshot. Every other status goes through the registry translation like
    /// any verb — this is the only conditional path that reads a 304, so it does
    /// not funnel through `send` (which has no not-modified outcome).
    pub fn context_snapshot(
        &self,
        request: &ContextSnapshotRequest,
        known_snapshot_id: Option<&str>,
    ) -> Result<ContextSnapshotOutcome, RemoteError> {
        let mut conditional = self.request("POST", "/context");
        if let Some(id) = known_snapshot_id {
            conditional.headers.push(("If-None-Match", id.to_string()));
        }
        let response = self.exchange(conditional, Some(request))?;
        if response.status == 304 {
            return Ok(ContextSnapshotOutcome::Unchanged);
        }
        parse(&response).map(ContextSnapshotOutcome::Fresh)
    }

    /// `POST /skills` — the skills this scope's checkouts install for the
    /// requested tools. It only reads; a caller who cannot write still uses it.
    pub fn skills(&self, request: &SkillsRequest) -> Result<SkillsResponse, RemoteError> {
        self.post("/skills", request)
    }

    // --- write path ---

    /// `POST /import` — atomically migrate a complete local workspace bundle
    /// into the empty bound scope. The request DTO deliberately has no mode,
    /// so callers cannot select the store's maintenance-only Overwrite path.
    pub fn import(&self, bundle: &ImportBundle) -> Result<ImportReportResponse, RemoteError> {
        self.post("/import", bundle)
    }

    /// `POST /import` with a bundle that names each document by its key (the
    /// second version). A server that knows the first version only refuses
    /// it (`refused`, the message names the format version); the caller can
    /// then send the same contents with [`Client::import`].
    pub fn import_scope(&self, bundle: &ScopeBundle) -> Result<ScopeImportResponse, RemoteError> {
        self.post("/import", bundle)
    }

    /// `GET /export` — every document of the bound scope as a keyed bundle,
    /// with the scope version it was taken at. It needs the write role. A
    /// server from before the route answers 404.
    pub fn export(&self) -> Result<ScopeBundle, RemoteError> {
        self.get("/export")
    }

    /// `PUT /config` with the complete workflow policy source and the scope
    /// revision returned by [`Client::config`]. There is deliberately no
    /// overload without `expected_revision` and therefore no force-write path.
    pub fn put_config(
        &self,
        content: &str,
        expected_revision: u64,
    ) -> Result<PutConfigResponse, RemoteError> {
        self.send(
            "PUT",
            "/config",
            Some(&PutConfigRequest {
                content: content.to_string(),
                expected_revision,
            }),
            &[],
        )
    }

    /// `PUT /board-order` with the full replacement text and `If-Match` = the
    /// scope revision returned by [`Client::board_order`]. There is
    /// deliberately no force-write path.
    pub fn put_board_order(
        &self,
        content: &str,
        expected_revision: u64,
    ) -> Result<PutBoardOrderResponse, RemoteError> {
        self.send(
            "PUT",
            "/board-order",
            Some(&PutBoardOrderRequest {
                content: content.to_string(),
            }),
            &[("If-Match", &expected_revision.to_string())],
        )
    }

    /// `POST /changes`
    pub fn create_change(
        &self,
        request: CreateChangeRequest,
    ) -> Result<CreateChangeResponse, RemoteError> {
        self.post("/changes", &request)
    }

    /// `PUT /changes/{name}/artifacts/{artifact}` with `If-Match: <version>`
    /// (`0` = create-only). The version must always be the one obtained when
    /// the content was read — there is no force-write.
    ///
    /// It declares nothing about the capability name: a direct write, which
    /// the server's naming gate lets through.
    pub fn put_artifact(
        &self,
        name: &str,
        artifact: &str,
        content: &str,
        if_match: u64,
    ) -> Result<PutArtifactResponse, RemoteError> {
        self.put_artifact_with_new_capability(name, artifact, content, if_match, None)
    }

    /// [`Client::put_artifact`] with the writer's answer to "is this a new
    /// capability", for a delta spec: on `Some(false)` the server refuses a
    /// name that is not in the canonical specs. `None` declares nothing. A
    /// server from before the declaration ignores it.
    pub fn put_artifact_with_new_capability(
        &self,
        name: &str,
        artifact: &str,
        content: &str,
        if_match: u64,
        new_capability: Option<bool>,
    ) -> Result<PutArtifactResponse, RemoteError> {
        self.send(
            "PUT",
            &format!("/changes/{}/artifacts/{}", encode_segment(name), encode_path(artifact)),
            Some(&PutArtifactRequest { content: content.to_string(), new_capability }),
            &[("If-Match", &if_match.to_string())],
        )
    }

    /// `POST /changes/{name}/tasks/{taskId}/done`
    pub fn task_done(
        &self,
        name: &str,
        task_id: &str,
        touched_files: &[String],
        head_commit: Option<&str>,
    ) -> Result<TaskDoneResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/tasks/{}/done", encode_segment(name), encode_segment(task_id)),
            &TaskDoneRequest {
                touched_files: touched_files.to_vec(),
                head_commit: head_commit.map(str::to_string),
            },
        )
    }

    /// `POST /changes/{name}/tasks/{taskId}/undone` — unchecking records no
    /// touched files, so the body is always the bare object.
    pub fn task_undone(
        &self,
        name: &str,
        task_id: &str,
    ) -> Result<TaskUndoneResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/tasks/{}/undone", encode_segment(name), encode_segment(task_id)),
            &Empty {},
        )
    }

    /// `POST /changes/{name}/claim`
    pub fn claim(&self, name: &str) -> Result<ClaimResponse, RemoteError> {
        self.post(&format!("/changes/{}/claim", encode_segment(name)), &Empty {})
    }

    /// `DELETE /changes/{name}/claim` — remove the change's claim, whoever
    /// holds it. A change with no claim answers `released: false`.
    ///
    /// A 404 with no engine reason is a server's answer for a path it does not
    /// have — a server from before this endpoint. An unknown change is the
    /// engine's own `not_found`, and keeps its message.
    pub fn release_claim(&self, name: &str) -> Result<ClaimReleaseResponse, RemoteError> {
        self.send::<ClaimReleaseResponse, Empty>("DELETE", &format!("/changes/{}/claim", encode_segment(name)), None, &[])
            .map_err(|e| or_unsupported(e, CLAIM_RELEASE_UNSUPPORTED))
    }

    /// `POST /changes/{name}/depends` — declare (or with `remove`, drop) the
    /// change's prerequisites. Guard refusals come back as `refused` 409s
    /// carrying the engine's line verbatim.
    pub fn set_depends(
        &self,
        name: &str,
        on: &[String],
        remove: bool,
    ) -> Result<SetDependsResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/depends", encode_segment(name)),
            &SetDependsRequest { on: on.to_vec(), remove },
        )
    }

    /// `POST /changes/{name}/rank` — move the change right `position`
    /// (`before` or `after`) of `anchor` in its stage's column; the server
    /// writes the scope's board resource. Guard refusals come back as
    /// `refused` 409s carrying the engine's line verbatim.
    pub fn rank_change(
        &self,
        name: &str,
        anchor: &str,
        position: &str,
        force: bool,
    ) -> Result<RankChangeResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/rank", encode_segment(name)),
            &RankChangeRequest { anchor: anchor.to_string(), position: position.to_string(), force },
        )
    }

    /// `POST /changes/{name}/schema` — switch the change's schema. Guard
    /// refusals come back as `refused` 409s carrying the engine's line verbatim.
    pub fn set_schema(&self, name: &str, schema: &str) -> Result<SetSchemaResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/schema", encode_segment(name)),
            &SetSchemaRequest { schema: schema.to_string() },
        )
    }

    /// `POST /changes/{name}/archive`, with the flags in the query. The two
    /// `carry*` flags always travel, as they did before the other three; those
    /// travel only when set, so an archive without them is the same request on
    /// every server.
    pub fn archive(&self, name: &str, flags: ArchiveFlags) -> Result<ArchiveResponse, RemoteError> {
        let ArchiveFlags { carry_review, carry_verify, .. } = flags;
        let mut path = format!("/changes/{}/archive?carryReview={carry_review}&carryVerify={carry_verify}", encode_segment(name));
        for (set, param) in flags.declared() {
            if set {
                path.push_str(&format!("&{param}=true"));
            }
        }
        self.post(&path, &Empty {})
    }

    /// `GET /changes/{name}/validate` — 唯讀衍生查詢；端點固定單 change，
    /// CLI 的聚合語意由呼叫端逐 change 組合（server-verb-api 決策 2）。
    pub fn validate_change(&self, name: &str) -> Result<ValidateChangeResponse, RemoteError> {
        self.get(&format!("/changes/{}/validate", encode_segment(name)))
    }

    /// `GET /changes/{name}/analyze` — 唯讀衍生查詢，完整 AnalyzeReport。
    pub fn analyze_change(&self, name: &str) -> Result<AnalyzeReportResponse, RemoteError> {
        self.get(&format!("/changes/{}/analyze", encode_segment(name)))
    }

    /// `DELETE /changes/{name}?force=` — Command::Discard 全語意；force=false
    /// 對已開工 change 的 guard 拒絕以 `refused` 回來，由呼叫端翻譯呈現。
    pub fn discard(&self, name: &str, force: bool) -> Result<DiscardResponse, RemoteError> {
        self.send::<DiscardResponse, Empty>(
            "DELETE",
            &format!("/changes/{}?force={force}", encode_segment(name)),
            None,
            &[],
        )
    }

    /// `POST /changes/{name}/tasks/move` — 1-based checkbox ordinal 定址的
    /// 搬移＋重編號（鏡射 UI moveTask 簽名）。
    pub fn move_task(
        &self,
        name: &str,
        from: usize,
        to: usize,
        before: Option<bool>,
    ) -> Result<MoveTaskResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/tasks/move", encode_segment(name)),
            &MoveTaskRequest { from, to, before },
        )
    }

    // --- discussions ---

    /// `GET /discussions?archived=`
    pub fn list_discussions(&self, archived: bool) -> Result<ListDiscussionsResponse, RemoteError> {
        if archived {
            self.get("/discussions?archived=true")
        } else {
            self.get("/discussions")
        }
    }

    /// `POST /discussions` — `slug` is the caller's override; `None` keeps the
    /// body byte-identical to the pre-slug client's (server derives the slug).
    /// `kind` rides the same way; the engine owns its whitelist.
    pub fn new_discussion(
        &self,
        topic: &str,
        slug: Option<&str>,
        kind: Option<&str>,
    ) -> Result<CreateDiscussionResponse, RemoteError> {
        self.new_discussion_with_fields(topic, slug, kind, &FreeFields::new())
    }

    /// [`Client::new_discussion`] with free fields the record starts with
    /// (`discuss new --field`). The call without fields keeps its signature:
    /// the desktop app and the server's tests call it. No field keeps the
    /// body what it was. A server from before free fields
    /// creates the record and drops them: the handshake's
    /// `capabilities.fields` says whether it keeps them.
    pub fn new_discussion_with_fields(
        &self,
        topic: &str,
        slug: Option<&str>,
        kind: Option<&str>,
        fields: &FreeFields,
    ) -> Result<CreateDiscussionResponse, RemoteError> {
        self.post(
            "/discussions",
            &CreateDiscussionRequest {
                topic: topic.to_string(),
                slug: slug.map(str::to_string),
                kind: kind.map(str::to_string),
                fields: fields.clone(),
            },
        )
    }

    /// `PUT /changes/{name}/fields` — set and remove free fields of a change
    /// in one write. A server from before this route answers 404.
    pub fn set_change_fields(
        &self,
        name: &str,
        set: &FreeFields,
        unset: &[String],
    ) -> Result<SetFieldsResponse, RemoteError> {
        self.put_fields(&format!("/changes/{}/fields", encode_segment(name)), set, unset)
    }

    /// `PUT /discussions/{slug}/fields` — the same write for a live discussion.
    pub fn set_discussion_fields(
        &self,
        slug: &str,
        set: &FreeFields,
        unset: &[String],
    ) -> Result<SetFieldsResponse, RemoteError> {
        self.put_fields(&format!("/discussions/{}/fields", encode_segment(slug)), set, unset)
    }

    fn put_fields(&self, path: &str, set: &FreeFields, unset: &[String]) -> Result<SetFieldsResponse, RemoteError> {
        self.send("PUT", path, Some(&SetFieldsRequest { set: set.clone(), unset: unset.to_vec() }), &[])
    }

    /// `DELETE /discussions/{slug}?force=` — Command::DiscussDiscard 直通；
    /// 有輪的 guard 拒絕以 `refused` 回來，由呼叫端翻譯呈現（鏡射 change 側
    /// DELETE 的 force query 形式）。
    pub fn discard_discussion(
        &self,
        slug: &str,
        force: bool,
    ) -> Result<DiscardDiscussionResponse, RemoteError> {
        self.send::<DiscardDiscussionResponse, Empty>(
            "DELETE",
            &format!("/discussions/{}?force={force}", encode_segment(slug)),
            None,
            &[],
        )
    }

    /// `POST /discussions/{slug}/link`
    pub fn link_discussion(
        &self,
        slug: &str,
        change: &str,
    ) -> Result<BindDiscussionResponse, RemoteError> {
        self.post(
            &format!("/discussions/{}/link", encode_segment(slug)),
            &BindDiscussionRequest { change: change.to_string(), last: false },
        )
    }

    /// `POST /discussions/{slug}/seal`
    pub fn seal_discussion(
        &self,
        slug: &str,
        change: &str,
        last: bool,
    ) -> Result<BindDiscussionResponse, RemoteError> {
        self.post(
            &format!("/discussions/{}/seal", encode_segment(slug)),
            &BindDiscussionRequest { change: change.to_string(), last },
        )
    }

    /// `GET /changes/{name}/{station}` — the parsed ticket of one quality
    /// station (`station` ∈ review｜verify), mirroring the CLI
    /// `<station> show --json` shape. The wire shape is station-agnostic: the
    /// two stations differ only in which document the engine reads.
    pub fn station_ticket(
        &self,
        station: &str,
        name: &str,
    ) -> Result<ReviewTicketResponse, RemoteError> {
        self.get(&format!("/changes/{}/{station}", encode_segment(name)))
    }

    /// [`station_ticket`](Self::station_ticket) for scope assembly: a 404 is
    /// the normal "no ticket → discovery" branch, every other error stays an
    /// error (offline must never read as "no ticket").
    pub fn station_ticket_if_any(
        &self,
        station: &str,
        name: &str,
    ) -> Result<Option<ReviewTicketResponse>, RemoteError> {
        if_any(self.station_ticket(station, name))
    }

    /// `POST /changes/{name}/{station}/rounds`
    pub fn station_add_round(
        &self,
        station: &str,
        name: &str,
        content: &str,
    ) -> Result<AddReviewRoundResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/{station}/rounds", encode_segment(name)),
            &AddReviewRoundRequest { content: content.to_string() },
        )
    }

    /// `POST /changes/{name}/{station}/stamp` — the scope fingerprints are
    /// computed by the caller from its work tree (design D4a); the server
    /// validates the path set against the ticket and never re-hashes.
    /// `head_commit` is the commit the caller's checkout is on, when it has one.
    #[allow(clippy::too_many_arguments)]
    pub fn station_stamp(
        &self,
        station: &str,
        name: &str,
        accept: bool,
        agent: Option<&str>,
        head_commit: Option<&str>,
        scope: &[ReviewScopeEntryDto],
        missing: &[String],
    ) -> Result<StampReviewResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/{station}/stamp", encode_segment(name)),
            &StampReviewRequest {
                accept,
                agent: agent.map(str::to_string),
                scope: scope.to_vec(),
                missing: missing.to_vec(),
                head_commit: head_commit.map(str::to_string),
            },
        )
    }

    /// `GET /changes/{name}/stamps` — what the stamped stations cover, once
    /// the engine's own checks pass; [`crate::convert::carry_stations`] makes
    /// it the engine's. A refusal carries the engine's line verbatim.
    pub fn stamps(&self, name: &str) -> Result<StampsResponse, RemoteError> {
        self.get(&format!("/changes/{}/stamps", encode_segment(name)))
    }

    /// `POST /changes/{name}/stamps/carry` — carry the stamps by the verdicts
    /// of this checkout ([`crate::convert::carry_request`]).
    pub fn carry_stamps(&self, name: &str, request: &CarryStampsRequest) -> Result<CarryStampsResponse, RemoteError> {
        self.post(&format!("/changes/{}/stamps/carry", encode_segment(name)), request)
    }

    /// `DELETE /changes/{name}/{station}`
    pub fn station_discard(
        &self,
        station: &str,
        name: &str,
    ) -> Result<DiscardReviewResponse, RemoteError> {
        self.send::<DiscardReviewResponse, Empty>(
            "DELETE",
            &format!("/changes/{}/{station}", encode_segment(name)),
            None,
            &[],
        )
    }

    /// `POST /changes/{name}/in-progress` — silent parity verb: the response
    /// body carries nothing the client consumes. `branch` is the branch the
    /// caller's checkout is on; without one the body is the bare `{}`.
    pub fn in_progress_add(&self, name: &str, branch: Option<&str>) -> Result<(), RemoteError> {
        self.post::<serde::de::IgnoredAny, _>(
            &format!("/changes/{}/in-progress", encode_segment(name)),
            &MarkInProgressRequest { branch: branch.map(str::to_string) },
        )
        .map(|_| ())
    }

    /// `POST /changes/{name}/landed` — report the commit the change's code
    /// landed on. A server from before this route answers 404.
    pub fn change_landed(
        &self,
        name: &str,
        commit: &str,
        branch: Option<&str>,
    ) -> Result<ReportLandedResponse, RemoteError> {
        self.post(
            &format!("/changes/{}/landed", encode_segment(name)),
            &ReportLandedRequest { commit: commit.to_string(), branch: branch.map(str::to_string) },
        )
    }

    /// `DELETE /changes/{name}/in-progress` — the reverse verb, gated on zero
    /// work traces. A 200 Ack covers both the actual removal and the
    /// not-started idempotent pass; a 409 refusal carries the work-trace
    /// evidence structurally on [`RemoteError::evidence`].
    pub fn in_progress_remove(
        &self,
        name: &str,
    ) -> Result<InProgressRemoveResponse, RemoteError> {
        self.send::<InProgressRemoveResponse, Empty>(
            "DELETE",
            &format!("/changes/{}/in-progress", encode_segment(name)),
            None,
            &[],
        )
    }

    /// `GET /discussions/{slug}`
    pub fn show_discussion(&self, slug: &str) -> Result<ShowDiscussionResponse, RemoteError> {
        self.get(&format!("/discussions/{}", encode_segment(slug)))
    }

    /// `GET /discussions/search?q=<keywords>` — the keywords travel
    /// space-joined in one `q`; the server splits on whitespace again.
    pub fn search_discussions(
        &self,
        terms: &[String],
    ) -> Result<SearchDiscussionsResponse, RemoteError> {
        self.get_with_query("/discussions/search", "q", &terms.join(" "))
    }

    /// `PUT /discussions/{slug}/context` — the response body carries nothing
    /// the client consumes.
    pub fn discussion_context(&self, slug: &str, content: &str) -> Result<(), RemoteError> {
        self.send::<serde::de::IgnoredAny, _>(
            "PUT",
            &format!("/discussions/{}/context", encode_segment(slug)),
            Some(&SetDiscussionContextRequest {
                content: content.to_string(),
            }),
            &[],
        )
        .map(|_| ())
    }

    /// `POST /discussions/{slug}/rounds`
    pub fn discussion_add_round(
        &self,
        slug: &str,
        mode: &str,
        content: &str,
    ) -> Result<AddDiscussionRoundResponse, RemoteError> {
        self.post(
            &format!("/discussions/{}/rounds", encode_segment(slug)),
            &AddDiscussionRoundRequest {
                mode: mode.to_string(),
                content: content.to_string(),
            },
        )
    }

    /// `POST /discussions/{slug}/conclude` — the response names the changes a
    /// re-conclude flagged for re-ingest. `hold` keeps the record live past its
    /// conclusion; the response's `held` reports what the store recorded.
    pub fn discussion_conclude(
        &self,
        slug: &str,
        content: &str,
        hold: bool,
    ) -> Result<ConcludeDiscussionResponse, RemoteError> {
        self.post(
            &format!("/discussions/{}/conclude", encode_segment(slug)),
            &ConcludeDiscussionRequest {
                content: content.to_string(),
                hold,
            },
        )
    }

    /// `POST /discussions/{slug}/archive`
    pub fn discussion_archive(&self, slug: &str) -> Result<ArchiveDiscussionResponse, RemoteError> {
        self.post(&format!("/discussions/{}/archive", encode_segment(slug)), &Empty {})
    }

    /// `POST /discussions/{slug}/restore` — the newest archived record of the
    /// slug becomes the live one again. The dot names are refused here
    /// ([`check_slug_segment`]).
    pub fn restore_discussion(&self, slug: &str) -> Result<DiscussRestoreResponse, RemoteError> {
        check_slug_segment(slug)?;
        self.post(&format!("/discussions/{}/restore", encode_segment(slug)), &Empty {})
            .map_err(|e| or_unsupported(e, DISCUSS_RESTORE_UNSUPPORTED))
    }

    /// `POST /discussions/{slug}/set-cut` — the change names of one cut of the
    /// conclusion. The dot names are refused here ([`check_slug_segment`]).
    pub fn set_discussion_cut(
        &self,
        slug: &str,
        cut: &str,
        changes: &[String],
    ) -> Result<DiscussSetCutResponse, RemoteError> {
        check_slug_segment(slug)?;
        self.post(
            &format!("/discussions/{}/set-cut", encode_segment(slug)),
            &DiscussSetCutRequest { cut: cut.to_string(), changes: changes.to_vec() },
        )
        .map_err(|e| or_unsupported(e, DISCUSS_SET_CUT_UNSUPPORTED))
    }

    /// `POST /discussions/{slug}/promote` — `last` marks the spun-out change as
    /// the final cut the conclusion planned (the record's hold flag is dropped in
    /// the same write); `false` keeps the body byte-identical to an old client's.
    pub fn discussion_promote(
        &self,
        slug: &str,
        name: Option<&str>,
        last: bool,
    ) -> Result<PromoteDiscussionResponse, RemoteError> {
        self.post(
            &format!("/discussions/{}/promote", encode_segment(slug)),
            &PromoteDiscussionRequest {
                name: name.map(str::to_string),
                last,
                // No caller sends fields with a promotion: the CLI has no flag
                // for it. The request type carries them for a host's own client.
                fields: FreeFields::new(),
            },
        )
    }
}
