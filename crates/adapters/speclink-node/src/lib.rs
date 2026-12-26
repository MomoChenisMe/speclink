//! speclink-node: napi-rs bindings for the speclink engine (@speclink/engine).
//!
//! The engine core stays synchronous; every `dispatch` runs on a dedicated
//! worker thread and resolves a JS Promise, so the JS event loop is never
//! blocked. Results are returned as an `{ok, value | code+message}` envelope
//! that the JS wrapper (`index.js`) unwraps into a return value or a thrown
//! `Error` — this keeps error shaping (the `code` property) in JS, where it
//! is idiomatic, while the semantic message and code are produced here.

mod host;
mod js_bridge;
mod port_bridge;
pub mod render;

use napi::bindgen_prelude::*;
use napi::{JsFunction, JsObject};
use napi_derive::napi;
use speclink_core as core;
use speclink_verbs::families::station::{ReviewArgs, ReviewCommands};
use speclink_verbs::{CommandTarget, LocalOnlyReason, ParsedVerb, SpecVerb, StdinPolicy, ToCommand, VerbInputs};
use std::path::PathBuf;
use std::sync::Arc;

/// A dispatch failure: `message` is the same semantic text the CLI prints,
/// `code` classifies it (exit-code / 409-reason category — see docs/sdk-node.md).
pub(crate) struct DispatchError {
    code: String,
    message: String,
    /// The fixed code of an export or an import failure, when it has one
    /// (spec node-sdk: 匯出與匯入的失敗帶原因代碼). Every other failure has none.
    reason: Option<speclink_host::transfer::TransferReason>,
    /// The change a local export failure is about, when it is about one
    /// (the change's folder name and its data file's path from the root).
    location: Option<speclink_host::transfer::ChangeLocation>,
    /// What a bulk archive had put out before it failed. Every other failure
    /// has none.
    output: Option<String>,
}

impl DispatchError {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> DispatchError {
        DispatchError {
            code: code.to_string(),
            message: message.into(),
            reason: None,
            location: None,
            output: None,
        }
    }

    /// This failure with the code `reason`. No code leaves the failure as
    /// it is: a code it already has is kept.
    pub(crate) fn with_reason(self, reason: Option<speclink_host::transfer::TransferReason>) -> DispatchError {
        DispatchError { reason: reason.or(self.reason), ..self }
    }
}

impl From<anyhow::Error> for DispatchError {
    fn from(e: anyhow::Error) -> DispatchError {
        DispatchError::new("error", format!("{e}"))
    }
}

impl From<core::command::CommandError> for DispatchError {
    fn from(e: core::command::CommandError) -> DispatchError {
        DispatchError::new(e.code.as_str(), e.message)
    }
}

pub(crate) type DispatchResult = std::result::Result<serde_json::Value, DispatchError>;

/// Run `work` on a background thread and resolve the returned Promise with
/// its value: the JS event loop never waits for it.
pub(crate) fn on_worker(env: Env, work: impl FnOnce() -> serde_json::Value + Send + 'static) -> Result<JsObject> {
    let (deferred, promise) = env.create_deferred()?;
    std::thread::spawn(move || {
        let value = work();
        deferred.resolve(move |_| Ok(value));
    });
    Ok(promise)
}

/// CLI parity: `status` with no name in a project with no change at all is a
/// notice, not an error — the same text the CLI prints with exit code 0. The
/// host kit reads it off the command's own failure, by its type.
pub(crate) fn status_notice(status_without_name: bool, e: &core::command::CommandError) -> Option<serde_json::Value> {
    (status_without_name && e.is_no_active_changes())
        .then(|| serde_json::json!({ "output": speclink_verbs::render::no_active_changes().stdout }))
}

/// The envelope a dispatch Promise resolves to; index.js unwraps it. A
/// failure has a `reason` key only when it has a code, the `change` and
/// `path` keys only when it is about one change, and the `output` key only
/// when it is a bulk archive's.
pub(crate) fn envelope(result: DispatchResult) -> serde_json::Value {
    match result {
        Ok(value) => serde_json::json!({ "ok": true, "value": value }),
        Err(e) => {
            let mut failure = serde_json::json!({ "ok": false, "code": e.code, "message": e.message });
            if let Some(reason) = e.reason {
                failure["reason"] = reason.as_str().into();
            }
            if let Some(location) = e.location {
                failure["change"] = location.change.into();
                failure["path"] = location.path.into();
            }
            if let Some(output) = e.output {
                failure["output"] = output.into();
            }
            failure
        }
    }
}

#[napi]
pub struct Engine {
    /// The local project: its root and the name of its spec folder. The
    /// built-in filesystem store over it is the engine's one storage.
    workspace: core::workspace::Workspace,
    /// The operator identity, bound once at construction — one instance, one
    /// identity. dispatch carries no identity parameter, so call-time forgery
    /// has no surface. A host that serves several users uses the host kit,
    /// where every call brings its identity.
    actor: Option<Arc<str>>,
    /// A stamp and a carry rewrite the whole change metadata, and a
    /// workflow-config write rewrites the whole config document: read, change
    /// and write with no version check. Two of them at once on one instance
    /// would clobber each other, so they serialize here. The lock covers this
    /// instance only.
    rewrite_lock: Arc<std::sync::Mutex<()>>,
}

/// Construction-time normalization: a blank actor reads as "not given".
fn normalize_actor(actor: Option<String>) -> Option<Arc<str>> {
    let a = actor?;
    let t = a.trim();
    if t.is_empty() {
        None
    } else {
        Some(Arc::from(t))
    }
}

#[napi]
impl Engine {
    /// argv dispatch on a background worker thread. Resolves to the envelope
    /// unwrapped by the JS wrapper; never blocks the JS event loop.
    #[napi(ts_return_type = "Promise<unknown>")]
    pub fn dispatch(&self, env: Env, argv: Vec<String>, stdin: Option<String>) -> Result<JsObject> {
        let workspace = self.workspace.clone();
        let actor = self.actor.clone();
        let rewrite_lock = self.rewrite_lock.clone();
        on_worker(env, move || {
            caught(|| run_dispatch(&workspace, actor.as_deref(), &rewrite_lock, &argv, stdin.as_deref()))
        })
    }

    /// Every document of the local project as a bundle by key, on a
    /// background worker thread. Resolves to the envelope index.js unwraps:
    /// the JSON text of the bundle, which index.js parses — a large bundle
    /// crosses as one string, as the host's export does.
    #[napi(ts_return_type = "Promise<unknown>")]
    pub fn export_scope(&self, env: Env) -> Result<JsObject> {
        let workspace = self.workspace.clone();
        on_worker(env, move || caught(|| export_local(&workspace)))
    }
}

/// The envelope of `work`. A panic in it is an Error, never a process abort.
fn caught(work: impl FnOnce() -> DispatchResult) -> serde_json::Value {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
    envelope(outcome.unwrap_or_else(|payload| {
        Err(DispatchError::new("panic", format!("speclink engine panicked: {}", panic_message(&payload))))
    }))
}

/// The local project as the JSON text of a bundle by key, its documents in
/// byte order of the keys and with no scope version: a local project has
/// none (engine-export-scope D2). The documents are the ones Speclink
/// Desktop's move to a server sends. Any failure is the whole answer.
fn export_local(workspace: &core::workspace::Workspace) -> DispatchResult {
    use speclink_host::transfer;
    use speclink_protocol::query::{ImportBundle, ImportScope};
    let failed = |message: String| DispatchError::new("error", message);
    let store = speclink_fs::FsStore::new(&workspace.root, &workspace.spec_dir_name);
    let documents = transfer::local_documents(workspace, &store, &speclink_host::context::global_config_dir())
        .map_err(|error| DispatchError {
            location: error.location().cloned(),
            ..failed(error.to_string()).with_reason(error.reason())
        })?;
    // A root with no spec folder gives no documents, and a move of nothing
    // looks like a success, so it is refused (show-detail-and-export-check,
    // 「exportScope 在既有檢查之後確認規格資料夾」). The shared assembly checked
    // the name and the links first, so this looks at no path outside the
    // project. Desktop's move to a server does not come here: it still sends
    // an empty set for such a folder.
    if !core::workspace::is_spec_folder(&workspace.spec_dir()) {
        return Err(failed(format!(
            "no spec folder: \"{}\" under the root holds no changes/, specs/, discussions/ or config.yaml \
             — point root at the folder above the spec folder, or set specDir",
            workspace.spec_dir_name
        ))
        .with_reason(Some(transfer::TransferReason::NoSpecFolder)));
    }
    // The conversion does not read a first version's target: a local
    // project has none, so it stays empty.
    let first = ImportBundle {
        format_version: transfer::FIRST_VERSION,
        scope: ImportScope { project: String::new(), repo: String::new() },
        project_revision: 0,
        documents,
    };
    let mut bundle = transfer::from_first_version(first).map_err(|e| failed(e.to_string()))?;
    bundle.documents.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(serde_json::Value::String(serde_json::to_string(&bundle).expect("a bundle serializes to JSON")))
}

pub(crate) fn panic_message(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// Build an engine over a local project folder.
#[napi(js_name = "engineFromFs")]
pub fn engine_from_fs(
    root: String,
    spec_dir: Option<String>,
    actor: Option<String>,
) -> Result<Engine> {
    if root.trim().is_empty() {
        return Err(Error::from_reason(
            "createEngine: store.root must be a non-empty path",
        ));
    }
    let root = PathBuf::from(root);
    let spec_dir = match spec_dir {
        Some(dir) => dir,
        None => {
            // The same resolution the CLI runs: an explicit `spec_dir` first.
            let explicit = core::config::AppConfig::load(&root.join(".speclink.yaml"))
                .map_err(|e| Error::from_reason(format!("createEngine: {e}")))?
                .spec_dir;
            core::workspace::resolve_spec_dir(&root, explicit.as_deref()).0
        }
    };
    Ok(Engine {
        workspace: core::workspace::Workspace { root, spec_dir_name: spec_dir },
        actor: normalize_actor(actor),
        rewrite_lock: Arc::new(std::sync::Mutex::new(())),
    })
}

/// Run the store contract's conformance checks on a host's JS store port, on
/// a background thread. `invoker` is index.js's port invoker over the store's
/// three functions plus the harness's `newScope` and `recordedEvents`;
/// `keeps_events` says whether `recordedEvents` was given.
#[napi(js_name = "runStoreConformance", ts_return_type = "Promise<unknown>")]
pub fn run_store_conformance(env: Env, invoker: JsFunction, keeps_events: bool) -> Result<JsObject> {
    let bridge = js_bridge::create_bridge(env, invoker)?;
    on_worker(env, move || port_bridge::run_conformance(bridge, keeps_events))
}

// --- argv router ---

/// argv → the parsing the CLI uses → the program the CLI runs in a checkout
/// (speclink-checkout) → the envelope value. A `remote` in the folder's
/// .speclink.yaml is not looked at: the caller chose the folder.
fn run_dispatch(
    workspace: &core::workspace::Workspace,
    actor: Option<&str>,
    rewrite_lock: &std::sync::Mutex<()>,
    argv: &[String],
    stdin: Option<&str>,
) -> DispatchResult {
    let parsed = verb_or_return_help!(argv);
    check_stdin(&parsed, stdin)?;
    if let Ok(CommandTarget::LocalOnly { verb, reason: reason @ LocalOnlyReason::CliSkillText }) =
        parsed.to_command(VerbInputs::default())
    {
        return Err(local_only(verb, reason));
    }

    let checkout = speclink_checkout::Checkout {
        ws: workspace.clone(),
        actor: actor.map(str::to_string),
        env: &|key| std::env::var(key).ok(),
        user_config_dir: speclink_host::context::global_config_dir(),
    };
    let given = std::cell::RefCell::new(Given::default());
    let io = speclink_checkout::Io {
        // No terminal here: stdin content the caller passed counts as piped.
        stdin: &|policy| stdin.filter(|_| policy.reads(true)).map(str::to_string),
        color: false,
        out: &|rendered| given.borrow_mut().add(rendered),
    };
    // A poisoned lock only means another one panicked; the document itself is
    // no more suspect than after any failed dispatch, so proceed.
    let _rewrite_guard =
        rewrites_a_document(&parsed).then(|| rewrite_lock.lock().unwrap_or_else(|e| e.into_inner()));
    let result = speclink_checkout::run(&checkout, &speclink_checkout::Specs::Local, &parsed, &io);
    given.into_inner().value(result, is_bulk_archive(&parsed))
}

/// The pieces of output one verb gave, put together.
#[derive(Default)]
struct Given {
    /// The structured value of a verb that has one.
    value: Option<serde_json::Value>,
    stdout: String,
    stderr: String,
    /// The part of `stderr` that belongs to no other output: warnings about
    /// what follows the verb.
    warnings: String,
}

impl Given {
    fn add(&mut self, piece: speclink_verbs::render::Rendered) {
        if piece.json.is_none() && piece.stdout.is_empty() {
            self.warnings.push_str(&piece.stderr);
        }
        self.stdout.push_str(&piece.stdout);
        self.stderr.push_str(&piece.stderr);
        self.value = piece.json.or(self.value.take());
    }

    /// The verb's envelope value: its structured value when it has one, else
    /// `{ output }` with its stdout text; `stderr` too when there is any the
    /// value does not have. A structured value stands when the verb failed
    /// after it: it says so itself (`valid`, `closingError`, `failure`), and
    /// the caller goes on with it.
    fn value(self, result: std::result::Result<(), core::command::CommandError>, bulk_archive: bool) -> DispatchResult {
        let (mut value, stderr) = match (self.value, result) {
            (Some(value), _) => (value, self.warnings),
            (None, Ok(())) => (serde_json::json!({ "output": self.stdout }), self.stderr),
            (None, Err(e)) => {
                let output = bulk_archive.then_some(self.stdout);
                return Err(DispatchError { output, ..DispatchError::from(e) });
            }
        };
        if !stderr.is_empty() {
            value["stderr"] = stderr.into();
        }
        Ok(value)
    }
}

/// Whether the verb reads a whole document, changes it and writes it back
/// with no version check: a stamp, a carry, and a workflow-config write that
/// is not a dry run.
fn rewrites_a_document(parsed: &ParsedVerb) -> bool {
    match parsed.spec() {
        SpecVerb::Review(ReviewArgs { command: ReviewCommands::Carry { .. } }) => true,
        SpecVerb::WorkflowConfig(_) => matches!(
            parsed.to_command(VerbInputs::default()),
            Ok(CommandTarget::Command(core::command::Command::WorkflowConfigEdit { dry_run: false, .. }))
        ),
        _ => parsed.is_stamp(),
    }
}

/// Whether the verb archives several changes: only its failure has an `output`.
fn is_bulk_archive(parsed: &ParsedVerb) -> bool {
    matches!(parsed.spec(), SpecVerb::Archive(a) if a.is_bulk())
}

/// What a dispatch argv parses to: one verb, or the help text it asked for.
pub(crate) enum Parsed {
    Verb(speclink_verbs::ParsedVerb),
    /// `--help`, `-h` or `help <verb>`: the text the CLI prints to stdout,
    /// with no color and no final newline.
    Help(String),
}

/// Parse one verb's argv with the CLI's vocabulary. A usage error is an
/// `invalid_argv` failure carrying clap's text; a help request is no failure
/// (design D3): every door answers it before it converts a command, so it
/// reaches no hook and no store.
pub(crate) fn parse_verb(argv: &[String]) -> std::result::Result<Parsed, DispatchError> {
    match speclink_verbs::parse(argv) {
        Ok(parsed) => Ok(Parsed::Verb(parsed)),
        Err(e) if e.kind == speclink_verbs::ParseErrorKind::Help => Ok(Parsed::Help(e.message)),
        Err(e) => Err(DispatchError::new("invalid_argv", e.message)),
    }
}

/// The envelope value of a help request: its text as `output`, nothing else.
pub(crate) fn help_value(text: String) -> serde_json::Value {
    serde_json::json!({ "output": text })
}

/// The verb of a door's argv. A help request ends the door's function here
/// with its text as the result; a usage error ends it with `invalid_argv`.
macro_rules! verb_or_return_help {
    ($argv:expr) => {
        match $crate::parse_verb($argv)? {
            $crate::Parsed::Verb(parsed) => parsed,
            $crate::Parsed::Help(text) => return Ok($crate::help_value(text)),
        }
    };
}
pub(crate) use verb_or_return_help;

/// The stdin rules every door shares, checked before the verb runs.
fn check_stdin(parsed: &ParsedVerb, stdin: Option<&str>) -> std::result::Result<(), DispatchError> {
    let name = parsed.name();
    let message = match (parsed.stdin_policy(), stdin) {
        // Content passed without --stdin to a verb that reads stdin only with
        // the flag is refused: a forgotten flag must not drop the content
        // silently.
        (StdinPolicy::WhenFlagged { flagged: false }, Some(_)) => {
            format!("'{name}' reads stdin only with --stdin — add --stdin, or pass no stdin")
        }
        // `--stdin` in argv but no stdin content: the body would read as
        // empty and clear the value, so a forgotten `options.stdin` is an
        // argv error (an empty string is the way to clear on purpose).
        (StdinPolicy::WhenFlagged { flagged: true }, None) if matches!(parsed.spec(), SpecVerb::WorkflowConfig(_)) => {
            // Anything else that is wrong with the argv is said first.
            parsed.to_command(VerbInputs::default())?;
            format!(
                "'{name}' was given --stdin but no stdin content — pass options.stdin \
                 (an empty string clears the value)"
            )
        }
        _ => return Ok(()),
    };
    Err(DispatchError::new("invalid_argv", message))
}

/// The engine command of a parsed verb, for a host: it has no checkout, so a
/// verb with no engine command is refused with `invalid_argv`.
pub(crate) fn command_of(
    parsed: &ParsedVerb,
    stdin: Option<&str>,
) -> std::result::Result<core::command::Command, DispatchError> {
    check_stdin(parsed, stdin)?;
    // A host has no terminal: stdin content it passed counts as piped.
    let inputs = VerbInputs {
        stdin: stdin.filter(|_| parsed.stdin_policy().reads(true)).map(str::to_string),
        ..Default::default()
    };
    match parsed.to_command(inputs)? {
        CommandTarget::Command(cmd) => Ok(cmd),
        CommandTarget::LocalOnly { verb, reason } => Err(local_only(verb, reason)),
    }
}

/// A verb the door cannot run; the message says why.
fn local_only(verb: &str, reason: LocalOnlyReason) -> DispatchError {
    let message = match reason {
        LocalOnlyReason::CliSkillText => {
            format!("'{verb}' prints skill text built into the CLI — dispatch does not carry it")
        }
        LocalOnlyReason::NeedsCheckout => {
            format!("'{verb}' only runs where a checkout exists — dispatch has none")
        }
    };
    DispatchError::new("invalid_argv", message)
}

/// A host verb's envelope value: its structured value when it has one, else
/// `{ output }` with its stdout text (no color), plus `stderr` when the verb
/// also has stderr text — the output definition the CLI uses. A host's
/// documents are in a store, so the text of `new change`, `discuss new` and
/// `discuss promote` has no `Path:` line; a structured value keeps its `path`
/// key.
pub(crate) fn embedded_value_of(
    parsed: &ParsedVerb,
    outcome: &core::command::CommandOutcome,
) -> DispatchResult {
    /// The human form with no color: a verb's structured value comes with it.
    const TEXT: speclink_verbs::render::RenderOptions =
        speclink_verbs::render::RenderOptions { json: false, color: false };
    let mut given = Given::default();
    given.add(speclink_verbs::render::render_embedded(parsed, outcome, TEXT)?);
    given.value(Ok(()), false)
}
