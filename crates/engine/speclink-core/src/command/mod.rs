//! Typed command runtime — the single execution layer for every Store-touching
//! domain verb (design engine-typed-core 決策一/二). [`execute`] is the one entry
//! point: a typed [`Command`] in, a typed [`CommandOutcome`] plus domain events
//! out, typed [`CommandError`]s with stable codes on failure. Orchestration only
//! (change resolution, schema resolution, event construction) — flow logic stays
//! in the existing core modules; the runtime is the front door, not a rewrite.
//!
//! Workspace bootstrap and peripheral tool verbs (init, update, config, schema
//! tools, completion, templates, feedback, demo) and remote connection
//! management (link, unlink, auth) intentionally do NOT appear in [`Command`].

mod change_rank;
mod describe;
mod evidence;
mod fields;
mod landing;
mod stamp_carry;
mod typed;
mod workflow_config;
pub use change_rank::ChangeRankOutcome;
pub use describe::{COMMAND_NAMES, EVENT_NAMES};
pub use evidence::EvidenceShowOutcome;
pub use fields::FieldsOutcome;
pub use landing::{ChangeLandedOutcome, LandedRecord};
pub use stamp_carry::{FileVerdict, StampCarryOutcome, StampVerdicts};
pub use typed::WrongOutcome;
pub use workflow_config::{
    plan_workflow_config_edit, WorkflowConfigShowOutcome, WorkflowConfigWriteOutcome,
};

use crate::config::ConfigError;
use crate::model::Change;
use crate::schema::Schema;
use crate::station::{self, Station, REVIEW, VERIFY};
use crate::store::Store;
use crate::workspace::Workspace;

/// Stable error-code registry (design 決策三). The string values are the wire
/// contract shared by every entry point (Node envelope codes, future HTTP
/// mapping) — they never change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// Arguments are invalid or ambiguous (bad flag combination, multiple
    /// changes matched an auto-detect).
    InvalidArgv,
    /// The addressed subject (change, spec, discussion, artifact) does not exist.
    NotFound,
    /// A config file exists but cannot be parsed (fail-closed, never defaults).
    InvalidConfig,
    /// A precondition refused the command — retry with --force or complete the
    /// prerequisite first.
    Refused,
    /// Every other failure.
    Error,
}

impl ErrorCode {
    /// The stable registry string for this code.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::InvalidArgv => "invalid_argv",
            ErrorCode::NotFound => "not_found",
            ErrorCode::InvalidConfig => "invalid_config",
            ErrorCode::Refused => "refused",
            ErrorCode::Error => "error",
        }
    }
}

/// The `not_found` message of a command that needs a change when the project
/// has none. The Node SDK's two doors answer `status` with no name from this
/// failure ([`CommandError::is_no_active_changes`]), as a notice with this
/// text; the CLI decides the same case with `list_changes` first and prints
/// the text through its renderer.
pub const NO_ACTIVE_CHANGES: &str = "No active changes. Create one with: speclink new change <name>";

/// The source of the [`NO_ACTIVE_CHANGES`] failure: an entry point recognizes
/// the case by this type, not by the message text.
#[derive(Debug)]
pub struct NoActiveChanges;

impl std::fmt::Display for NoActiveChanges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(NO_ACTIVE_CHANGES)
    }
}

impl std::error::Error for NoActiveChanges {}

/// A typed command failure: `code` classifies it for programmatic handling,
/// `message` is the semantic text — the SAME string the CLI prints (frozen by
/// the regression baseline), so hosts can hand it to users or agents verbatim.
#[derive(Debug)]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
    /// The original flow error when one exists. A host with its own error
    /// taxonomy can downcast it to refine its envelope — that taxonomy stays
    /// at the envelope layer (決策三).
    pub source: Option<anyhow::Error>,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> CommandError {
        CommandError {
            code,
            message: message.into(),
            source: None,
        }
    }

    /// Whether this is the failure of a command that needs a change when the
    /// project has none ([`NO_ACTIVE_CHANGES`]).
    pub fn is_no_active_changes(&self) -> bool {
        self.source.as_ref().is_some_and(|source| source.is::<NoActiveChanges>())
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}

impl From<ConfigError> for CommandError {
    fn from(e: ConfigError) -> CommandError {
        CommandError::new(ErrorCode::InvalidConfig, e.to_string())
    }
}

/// Typed refusal carried inside anyhow errors from core guard points (discard's
/// started-work guard, discuss discard's rounds guard) so the runtime classifies
/// them `refused` without string matching. Display is the exact frozen CLI text,
/// so every existing anyhow-printing path is byte-identical.
#[derive(Debug)]
pub struct Refusal(pub String);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refusal {}

/// Typed marker for caller-supplied content that fails its format check
/// (artifact content gate, quality-station round grammar) so the runtime
/// classifies it `invalid_argv` instead of `error`. Display is the exact
/// frozen CLI text, same as [`Refusal`].
#[derive(Debug)]
pub struct InvalidContent(pub String);

impl std::fmt::Display for InvalidContent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InvalidContent {}

/// Classify a core-flow anyhow error: a [`Refusal`] marker → `refused`, an
/// [`InvalidContent`] marker → `invalid_argv`, a [`crate::model::MetaError`]
/// (corrupt `.meta.yaml`) → `invalid_config`, everything else → `error`.
/// Message text passes through verbatim; the original error rides along as
/// `source` for host-side refinement.
pub fn classify(e: anyhow::Error) -> CommandError {
    let (code, message) = if let Some(r) = e.downcast_ref::<Refusal>() {
        (ErrorCode::Refused, r.0.clone())
    } else if let Some(c) = e.downcast_ref::<InvalidContent>() {
        (ErrorCode::InvalidArgv, c.0.clone())
    } else if let Some(b) = e.downcast_ref::<crate::inprogress::RevertBlocked>() {
        (ErrorCode::Refused, b.to_string())
    } else if let Some(m) = e.downcast_ref::<crate::model::MetaError>() {
        (ErrorCode::InvalidConfig, m.to_string())
    } else if let Some(n) = e.downcast_ref::<station::NotFound>() {
        (ErrorCode::NotFound, n.to_string())
    } else {
        (ErrorCode::Error, e.to_string())
    };
    CommandError {
        code,
        message,
        source: Some(e),
    }
}

/// 兩個品質站的工單動詞執行體：站別只差常數、outcome 結構兩站共用，Command
/// 臂只剩選站別與包 `CommandOutcome` 變體。
fn station_add_round(
    st: &Station,
    store: &dyn Store,
    change: String,
    content: &str,
) -> Result<ReviewRoundOutcome, CommandError> {
    let round = station::add_round(st, store, &change, content).map_err(classify)?;
    Ok(ReviewRoundOutcome { change, round })
}

fn station_show(
    st: &Station,
    store: &dyn Store,
    change: String,
) -> Result<ReviewShowOutcome, CommandError> {
    let (ticket, content) = station::show_with_content(st, store, &change).map_err(classify)?;
    Ok(ReviewShowOutcome { change, ticket, content })
}

fn station_discard(
    st: &Station,
    store: &dyn Store,
    change: String,
) -> Result<ReviewSubjectOutcome, CommandError> {
    station::discard(st, store, &change).map_err(classify)?;
    Ok(ReviewSubjectOutcome { change })
}

/// 蓋章：參數多，但兩站只差站別；結果帶這次蓋章實際記下的 commit。
fn station_stamp(
    st: &Station,
    store: &dyn Store,
    ctx: &ExecutionContext,
    change: String,
    accept: bool,
    tool: Option<String>,
    head_commit: Option<String>,
    scope: Vec<crate::model::ReviewedScopeEntry>,
    missing: Vec<String>,
) -> Result<StampOutcome, CommandError> {
    let commit = station::stamp_with_scope(
        st,
        store,
        &change,
        accept,
        ctx.actor.as_deref(),
        tool.as_deref(),
        head_commit.as_deref(),
        scope,
        missing,
    )
    .map_err(classify)?;
    Ok(StampOutcome { change, commit })
}

/// Command-layer fail-closed gate: a resolved change whose metadata is corrupt
/// refuses as `invalid_config` before the verb's flow runs (spec「單一 change
/// 查詢對壞 metadata fail closed」).
fn guard_meta(store: &dyn Store, change: &Change) -> Result<(), CommandError> {
    crate::model::require_valid_meta(store, change).map_err(|e| classify(e.into()))
}

/// Domain events reported by mutating verbs (design 決策四). Payload = subject
/// identity (change name / discussion slug) + the minimal fact of the mutation
/// + the UTC execution timestamp. No actor and no revision yet (binding and
/// teamstore knives). Experimental contract: payloads may change incompatibly
/// until event persistence lands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    ChangeCreated { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    ArtifactCreated { change: String, artifact: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `task_id` is the task's stable ID; undone on an unstamped task falls
    /// back to the ordinal string (undone never stamps).
    TaskCompleted {
        change: String,
        task_id: String,
        /// The files this completion recorded as its evidence. Empty when
        /// nothing was attributable — never a guess.
        touched_files: Vec<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
    },
    TaskUncompleted { change: String, task_id: String, occurred_at: chrono::DateTime<chrono::Utc> },
    TaskMoved { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// Only stores that adjudicate ownership reach this — the fs store's
    /// `claim` still refuses, so a local checkout never produces it.
    ChangeClaimed { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `claim --release` removed a claim stamp. A release that found nothing to
    /// remove produces no event.
    ChangeClaimReleased { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    ChangeMarkedInProgress { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    ChangeInProgressRemoved { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `change depends` actually changed the declaration; `depends_on` is the
    /// full list after the write.
    ChangeDependsChanged {
        change: String,
        depends_on: Vec<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
    },
    /// `change schema` actually switched the schema; `schema` is the new value.
    ChangeSchemaChanged { change: String, schema: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `change rank` wrote a board rank; `change` is the change it moved.
    ChangeRanked { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `change landed` recorded where the change's code landed: the commit as
    /// recorded, and the branch when the report gave one.
    ChangeLanded {
        change: String,
        commit: String,
        branch: Option<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
    },
    /// `change field set`／`unset` actually changed the change's free fields.
    /// `keys` are the keys it changed, in byte order. The values are not
    /// here: an event goes to every subscriber, and a value can be the
    /// host's own data.
    ChangeFieldsChanged { change: String, keys: Vec<String>, occurred_at: chrono::DateTime<chrono::Utc> },
    ChangeArchived { change: String, dated_name: String, occurred_at: chrono::DateTime<chrono::Utc> },
    ChangeDiscarded { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    ReviewRoundAdded { change: String, round: usize, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `commit` is the commit the stamp recorded in the change's metadata,
    /// when the stamp request gave one.
    ReviewStamped { change: String, commit: Option<String>, occurred_at: chrono::DateTime<chrono::Utc> },
    ReviewDiscarded { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    VerifyRoundAdded { change: String, round: usize, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `commit` as in [`DomainEvent::ReviewStamped`].
    VerifyStamped { change: String, commit: Option<String>, occurred_at: chrono::DateTime<chrono::Utc> },
    VerifyDiscarded { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `stamp-carry` updated the stamps after a merge: the commit they record
    /// now and the stations, `review` before `verify`. It is not a check:
    /// nobody looked at the work again, so it is not one of the stamp events.
    StampsCarried {
        change: String,
        commit: String,
        stations: Vec<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
    },
    DiscussionCreated { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionContextSet { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionRoundAdded { slug: String, round: usize, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionConcluded { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionPromoted { slug: String, change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionLinked { slug: String, change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionSealed { slug: String, change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `discard` took the discarded `change` out of the discussion's spun-out
    /// changes.
    DiscussionUnlinked { slug: String, change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// Another verb wrote the change's source-discussion facts
    /// (`from_discussion` or `restale_from`): `discuss link`, `discuss seal` or
    /// a re-conclude.
    ChangeProvenanceChanged { change: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// The discussion twin of [`DomainEvent::ChangeFieldsChanged`]: keys, no values.
    DiscussionFieldsChanged { slug: String, keys: Vec<String>, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionArchived { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// An archived discussion is live again.
    DiscussionRestored { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// `discuss set-cut` rewrote the change names of the conclusion's `cut`
    /// (the number as the conclusion writes it).
    DiscussionCutSet { slug: String, cut: String, occurred_at: chrono::DateTime<chrono::Utc> },
    /// The LANGUAGE document was written. It carries no content and no subject:
    /// a project has one such document.
    LanguageReplaced { occurred_at: chrono::DateTime<chrono::Utc> },
    /// A workflow-config write wrote the document. `keys` are the keys whose
    /// value changed, in the write's order — empty when only layout or
    /// comments changed. No value and no subject: the scope has one such
    /// document, and an event goes to every subscriber.
    WorkflowConfigChanged { keys: Vec<String>, occurred_at: chrono::DateTime<chrono::Utc> },
    DiscussionDiscarded { slug: String, occurred_at: chrono::DateTime<chrono::Utc> },
}

impl DomainEvent {
    /// The event's stable kind name (the spec coverage table's wire strings).
    pub fn kind(&self) -> &'static str {
        match self {
            DomainEvent::ChangeCreated { .. } => "change-created",
            DomainEvent::ArtifactCreated { .. } => "artifact-created",
            DomainEvent::TaskCompleted { .. } => "task-completed",
            DomainEvent::TaskUncompleted { .. } => "task-uncompleted",
            DomainEvent::TaskMoved { .. } => "task-moved",
            DomainEvent::ChangeClaimed { .. } => "change-claimed",
            DomainEvent::ChangeClaimReleased { .. } => "change-claim-released",
            DomainEvent::ChangeMarkedInProgress { .. } => "change-marked-in-progress",
            DomainEvent::ChangeInProgressRemoved { .. } => "change-in-progress-removed",
            DomainEvent::ChangeDependsChanged { .. } => "change-depends-changed",
            DomainEvent::ChangeSchemaChanged { .. } => "change-schema-changed",
            DomainEvent::ChangeRanked { .. } => "change-ranked",
            DomainEvent::ChangeLanded { .. } => "change-landed",
            DomainEvent::ChangeFieldsChanged { .. } => "change-fields-changed",
            DomainEvent::ChangeArchived { .. } => "change-archived",
            DomainEvent::ChangeDiscarded { .. } => "change-discarded",
            DomainEvent::ReviewRoundAdded { .. } => "review-round-added",
            DomainEvent::ReviewStamped { .. } => "review-stamped",
            DomainEvent::ReviewDiscarded { .. } => "review-discarded",
            DomainEvent::VerifyRoundAdded { .. } => "verify-round-added",
            DomainEvent::VerifyStamped { .. } => "verify-stamped",
            DomainEvent::VerifyDiscarded { .. } => "verify-discarded",
            DomainEvent::StampsCarried { .. } => "stamps-carried",
            DomainEvent::DiscussionCreated { .. } => "discussion-created",
            DomainEvent::DiscussionContextSet { .. } => "discussion-context-set",
            DomainEvent::DiscussionRoundAdded { .. } => "discussion-round-added",
            DomainEvent::DiscussionConcluded { .. } => "discussion-concluded",
            DomainEvent::DiscussionPromoted { .. } => "discussion-promoted",
            DomainEvent::DiscussionLinked { .. } => "discussion-linked",
            DomainEvent::DiscussionSealed { .. } => "discussion-sealed",
            DomainEvent::DiscussionUnlinked { .. } => "discussion-unlinked",
            DomainEvent::ChangeProvenanceChanged { .. } => "change-provenance-changed",
            DomainEvent::DiscussionFieldsChanged { .. } => "discussion-fields-changed",
            DomainEvent::DiscussionArchived { .. } => "discussion-archived",
            DomainEvent::DiscussionRestored { .. } => "discussion-restored",
            DomainEvent::DiscussionCutSet { .. } => "discussion-cut-set",
            DomainEvent::LanguageReplaced { .. } => "language-replaced",
            DomainEvent::WorkflowConfigChanged { .. } => "workflow-config-changed",
            DomainEvent::DiscussionDiscarded { .. } => "discussion-discarded",
        }
    }
}

/// The closed verb set of the command runtime, grouped per the 決策二 coverage
/// table. Inputs mirror the CLI argv vocabulary one-to-one; rendering concerns
/// (`--json`, color) stay in the entry points. `Serialize` backs
/// [`Command::params`]: field names go out in camelCase.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all_fields = "camelCase")]
pub enum Command {
    // --- 查詢群 ---
    /// `list [--specs] [--changes] [--sort <key>] [--detail] [--archived]`
    List {
        sort: String,
        specs: bool,
        changes: bool,
        /// Local worktree observation facts, keyed by change name. Only a
        /// local main checkout (speclink-checkout) ever fills this; a server
        /// passes an empty map, whose output is byte-identical to the frozen baseline.
        worktrees: std::collections::BTreeMap<String, crate::listing::ListWorktreeJson>,
        /// `--detail`: every change also carries what it has on record — the
        /// two quality stations, the claim, the branch, the landing, the
        /// creator and the source discussions. With `specs`, every spec also
        /// carries the summary of its text ([`crate::listing::spec_detail`]):
        /// the requirement count, the first Purpose line, and the change and
        /// the day of its latest `@trace`. False is the frozen output, and
        /// asks the store for nothing more.
        detail: bool,
        /// `--archived`: the archived changes instead of the active ones and
        /// the specs ([`crate::listing::archived_json`]). The verb refuses it
        /// beside `--specs`, `--changes` and `--detail`; the command then
        /// ignores those three.
        archived: bool,
    },
    /// `show <item> [--item-type change|spec]`
    Show {
        item: Option<String>,
        item_type: Option<String>,
    },
    /// `status [--change <name>] [--schema <name>]`
    Status {
        change: Option<String>,
        schema: Option<String>,
    },
    /// `instructions [artifact|apply] [--change <name>] [--schema <name>]`
    /// (`--skill` never reaches the runtime: skill bodies live outside the Store)
    Instructions {
        artifact: Option<String>,
        change: Option<String>,
        schema: Option<String>,
    },
    /// `validate [item] [--all] [--changes] [--specs] [--strict]`. Target selection
    /// is a union: `--specs` alone validates only the canonical specs, `--all`
    /// validates both sides, and both flags absent keeps the frozen change-only
    /// behavior.
    Validate {
        item: Option<String>,
        all: bool,
        changes: bool,
        specs: bool,
        strict: bool,
    },
    /// `analyze [change]`
    Analyze { change: Option<String> },
    /// `trace <capability>`
    Trace { capability: String },
    /// `plan [--json]` — the change-level execution order (read-only). `ranks`
    /// is an external rank table for callers whose ranks live outside the
    /// change metas (the server's board resource); `None` reads each meta's
    /// own `board_rank`.
    Plan { ranks: Option<std::collections::BTreeMap<String, String>> },
    /// `plan --strict-overlap [--json]` — the plan before requirement-level
    /// overlap, on the store's own ranks (each meta's `board_rank` locally,
    /// the scope's board order through a store port).
    PlanStrict,
    /// `artifact cat <artifact> [--change <name>]`
    ArtifactCat {
        artifact: String,
        change: Option<String>,
    },
    /// `evidence show <change>` — the change's completion evidence; an archived
    /// change reads by its archived name or its own name (query, no events).
    EvidenceShow { change: String },
    /// `language show`
    LanguageShow,
    /// `language replace --stdin` — write the whole LANGUAGE document. The
    /// params a hook sees carry the size of the text (`bytes`), never the text.
    LanguageReplace {
        #[serde(rename = "bytes", serialize_with = "serialize_len")]
        content: String,
    },
    /// `discuss list [--archived]`
    DiscussList { archived: bool },
    /// `discuss show <slug>`
    DiscussShow { slug: String },
    /// `discuss search <keyword>...` — keywords are matched any-of, case-insensitive.
    DiscussSearch { terms: Vec<String> },
    // --- 變更群 ---
    /// `new change <name> [--description] [--schema] [--agent] [--from-discussion] [--last] [--field <key>=<value>]...`;
    /// `last` only means something with `from_discussion` (the CLI binds the two).
    /// `fields` are free fields the change starts with: they are in the
    /// metadata document the change is created with, and a field outside the
    /// rules fails the creation.
    NewChange {
        name: String,
        description: Option<String>,
        schema: Option<String>,
        agent: Option<String>,
        from_discussion: Option<String>,
        last: bool,
        fields: crate::fields::Fields,
    },
    /// `new artifact <type> [capability] [--change <name>] [--force] [--new]`;
    /// `content` is the CLI's `--stdin` payload, `new_capability` the `--new`
    /// confirmation for a canonically-unlisted spec capability.
    NewArtifact {
        kind: String,
        capability: Option<String>,
        change: Option<String>,
        content: Option<String>,
        force: bool,
        new_capability: bool,
    },
    /// `task done <task_id> [--change <name>]` (`task_id` stays the raw argv
    /// token — validation and its frozen messages live in the runtime).
    /// `touched_files` is the Host-resolved touched-file candidate list, not an
    /// argv surface: `Some` means the Host already resolved it at its boundary
    /// (the server route's wire request), `None` means fall back to probing the
    /// local workspace (design 決策一). `head_commit` rides along the same way:
    /// the commit the sender observed its candidates on, absent when unreported.
    TaskDone {
        task_id: String,
        change: Option<String>,
        touched_files: Option<Vec<String>>,
        head_commit: Option<String>,
    },
    /// `task undone <task_id> [--change <name>]`
    TaskUndone {
        task_id: String,
        change: Option<String>,
    },
    /// 任務搬移（無 CLI argv 形；desktop 拖排與 server 端點的共用動詞）。
    /// `from`/`to` 為 1-based checkbox ordinal、`before` 為可省略側別，
    /// 鏡射 UI moveTask 簽名（design 決策 4）。
    TaskMove {
        change: String,
        from: usize,
        to: usize,
        before: Option<bool>,
    },
    /// `claim <name>` — remote-store only; the plain-store path refuses.
    Claim { name: String },
    /// `claim <name> --release` — removes the claim stamp. Remote-store only,
    /// like `claim`. The engine does not restrict who may release: a host that
    /// wants a rule refuses this command by name in its before-execute hook.
    ClaimRelease { name: String },
    /// `in-progress add <name>` — silent and idempotent (unknown names included).
    /// `branch` is the branch the caller observed its checkout on, not an argv
    /// surface; absent when unreported (detached HEAD, no checkout).
    InProgressAdd { name: String, branch: Option<String> },
    /// `in-progress remove <name>` — the reverse verb, gated on zero work
    /// traces; unknown names error loudly (deliberately asymmetric with add).
    InProgressRemove { name: String },
    /// `change depends <name> --on <other>... [--remove]` — declare (or drop)
    /// prerequisites in the change's meta; every guard refuses with zero writes.
    ChangeDepends { name: String, on: Vec<String>, remove: bool },
    /// `change schema <name> <schema>` — switch the change's schema in its meta
    /// (change-schema-verb design D1); every guard refuses with zero writes.
    ChangeSchema { name: String, schema: String },
    /// `change rank <name> (--before | --after) <anchor> [--force]` — move a
    /// change within its stage's column by rewriting board ranks where the
    /// store keeps them (skills-verbs-first-wave D3); every guard refuses
    /// with zero writes.
    ChangeRank { name: String, anchor: String, position: crate::plan::Side, force: bool },
    /// `change field set <name> <key>=<value>...` and `change field unset <name>
    /// <key>...` — edit the change's free fields: `unset` first, then `set`,
    /// all in one write of the metadata or none (host-free-fields D3).
    ChangeFieldsEdit { name: String, set: crate::fields::Fields, unset: Vec<String> },
    /// `change landed <name> [--commit <sha>] [--branch <name>]` — record the
    /// commit the change's code landed on. `commit` is required here: the
    /// entry point fills it from its checkout when argv gives none. Every
    /// guard refuses with zero writes.
    ChangeLanded { name: String, commit: String, branch: Option<String> },
    /// `archive [change] [--skip-specs] [--no-validate] [--mark-tasks-complete]`
    /// (single change; the CLI's `--all`/bulk loop stays in the entry point).
    Archive {
        change: Option<String>,
        skip_specs: bool,
        no_validate: bool,
        mark_tasks_complete: bool,
        carry_review: bool,
        carry_verify: bool,
    },
    /// `discard <change> [--force]`
    Discard { change: String, force: bool },
    /// `discuss new <topic> [--slug <slug>] [--kind <kind>] [--field <key>=<value>]...`;
    /// `fields` are in the record the discussion is created with.
    DiscussNew { topic: String, slug: Option<String>, kind: Option<String>, fields: crate::fields::Fields },
    /// `discuss context <slug>` with stdin content
    DiscussContext { slug: String, content: String },
    /// `discuss add-round <slug> --mode <mode>` with stdin content
    DiscussAddRound {
        slug: String,
        mode: String,
        content: String,
    },
    /// `discuss conclude <slug> [--hold]` with stdin content
    DiscussConclude { slug: String, content: String, hold: bool },
    /// `discuss promote <slug> [--name <change>] [--last]`; `fields` are free
    /// fields of the change it creates (no argv form).
    DiscussPromote { slug: String, name: Option<String>, last: bool, fields: crate::fields::Fields },
    /// `discuss link <slug> --change <change>`
    DiscussLink { slug: String, change: String },
    /// `discuss seal <slug> <change> [--last]`
    DiscussSeal { slug: String, change: String, last: bool },
    /// `discuss archive <slug>`
    DiscussArchive { slug: String },
    /// `discuss restore <slug>` — the newest archived record of the slug
    /// becomes the live one again.
    DiscussRestore { slug: String },
    /// `discuss set-cut <slug> <cut> <change>...` — the change names in the
    /// bold of one cut of the conclusion become `changes`.
    DiscussSetCut { slug: String, cut: String, changes: Vec<String> },
    /// `discuss discard <slug> [--force]`
    DiscussDiscard { slug: String, force: bool },
    /// `discuss field set <slug> <key>=<value>...` and `discuss field unset
    /// <slug> <key>...` — the discussion twin of [`Command::ChangeFieldsEdit`];
    /// only a live record can change.
    DiscussFieldsEdit { slug: String, set: crate::fields::Fields, unset: Vec<String> },
    /// `review add-round <change> --stdin`
    ReviewAddRound { change: String, content: String },
    /// `review show <change>`（查詢——不產生事件）
    ReviewShow { change: String },
    /// `review stamp <change> [--accept] [--agent]`。`scope` 為工作樹持有者
    /// 預算的指紋清單（design D4a）：server 無工作樹，唯一蓋章路徑是提交
    /// 端算好 (path, hash) 上 wire；`missing` 明示宣告聯集中已不存在的檔，
    /// 分割「scope ∪ missing ＝工單聯集且不相交」不成立即拒。`head_commit` 是
    /// 呼叫端當下看到的 commit，有給就記進章裡；引擎只查形狀。
    ReviewStamp {
        change: String,
        accept: bool,
        tool: Option<String>,
        head_commit: Option<String>,
        scope: Vec<crate::model::ReviewedScopeEntry>,
        missing: Vec<String>,
    },
    /// `review discard <change>`
    ReviewDiscard { change: String },
    /// `verify add-round <change> --stdin`（引擎守門：任務未全完成即拒絕）
    VerifyAddRound { change: String, content: String },
    /// `verify show <change>`（查詢——不產生事件）
    VerifyShow { change: String },
    /// `verify stamp <change> [--accept] [--agent]`：`scope`／`missing` 的分割
    /// 與 `head_commit` 的語意和 [`Command::ReviewStamp`] 完全相同（design D4a 的驗證面）。
    VerifyStamp {
        change: String,
        accept: bool,
        tool: Option<String>,
        head_commit: Option<String>,
        scope: Vec<crate::model::ReviewedScopeEntry>,
        missing: Vec<String>,
    },
    /// `verify discard <change>`
    VerifyDiscard { change: String },
    /// Carry the quality stamps over a merge, by the verdicts of a checkout
    /// that compared the files (no argv form: `review carry` needs a work
    /// tree and git, which this layer does not have).
    StampCarry { change: String, head_commit: String, stations: Vec<StampVerdicts> },
    // --- 流程設定 ---
    /// `workflow-config show` 與 `workflow-config conversation`（查詢——不產生事件）
    WorkflowConfigShow,
    /// The `workflow-config` write verbs (`set`, `context`, `rules`, `review …`,
    /// `subagent-model …`): read the document, apply one edit, validate, write
    /// back. `dry_run` computes the result and writes nothing.
    WorkflowConfigEdit { edit: crate::config::WorkflowConfigEdit, dry_run: bool },
    /// Replace the whole workflow config document (no argv form; the server's
    /// full-document write).
    WorkflowConfigReplace { content: String },
}

impl crate::discuss::WriteRefusalKind {
    /// The code of this kind of refusal: the one table for a command that
    /// reports the kind itself and for a host that answers it with a status.
    pub fn code(self) -> ErrorCode {
        match self {
            Self::NotFound => ErrorCode::NotFound,
            Self::Invalid => ErrorCode::InvalidArgv,
            Self::Guard => ErrorCode::Refused,
        }
    }
}

/// Serialize a text field as its size in bytes: what a hook may know of a
/// document it must not be handed.
fn serialize_len<S: serde::Serializer>(text: &str, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(text.len() as u64)
}

/// `plan` outcome — the engine's plan payload as computed (design D3).
pub type PlanReport = crate::plan::Plan;

/// `list` outcome: the sections of the active list, or the archived list.
#[derive(Debug)]
pub enum ListOutcome {
    /// The changes section (sorted per the requested key, absent for
    /// `--specs` alone) and the specs section (present when specs were
    /// requested; the `list --specs --json` item shape, human rendering reads `id`).
    Sections { changes: Option<Vec<crate::listing::ListChangeJson>>, specs: Option<serde_json::Value> },
    /// `list --archived`: the archived changes, newest first.
    Archived(Vec<crate::listing::ListArchivedJson>),
}

/// `show` outcome — the item resolved to a canonical spec or a change.
#[derive(Debug)]
pub enum ShowOutcome {
    Spec { name: String, content: String },
    Change(ShowChange),
}

/// `show <change>` payload. `schema`/`created` echo the metadata verbatim as
/// one unit: unless BOTH are present, neither is reported (frozen output shape).
#[derive(Debug)]
pub struct ShowChange {
    pub name: String,
    pub schema: Option<String>,
    pub created: Option<String>,
    pub proposal: Option<String>,
    pub design: Option<String>,
    pub tasks: Option<String>,
    /// Delta capability names (renderers append "/spec.md").
    pub delta_capabilities: Vec<String>,
    pub from_discussions: Vec<String>,
    pub restale_from: Vec<String>,
    /// The two quality stations' states (`--json` only). They carry the scope;
    /// only `--json --detail` prints it.
    /// `None` when there is nothing to judge them by: a corrupt metadata
    /// document, or a server that does not report them.
    pub review: Option<station::StationStatus>,
    pub verify: Option<station::StationStatus>,
    /// The recorded branch and landing (`--json` only); absent when not recorded.
    pub branch: Option<String>,
    pub landed: Option<LandedRecord>,
    /// Who holds the change (`--json` only); absent when nobody claimed it.
    pub claimed: Option<ClaimRecord>,
    /// The change's free fields (`--json` only, and only when it has some).
    pub fields: crate::fields::Fields,
    /// The creator and the creator's identifier, as the metadata records them.
    pub created_by: Option<String>,
    pub created_by_id: Option<String>,
    /// The date work started, and the recorded ready date. The output shows
    /// the ready date only while every task is checked
    /// ([`crate::model::shown_ready_at`]), judged on `tasks`.
    pub started_at: Option<String>,
    pub ready_at: Option<String>,
    /// Whether the metadata reads. When it does not, the keys derived from it
    /// (`stage`, `whyExcerpt`, `readyAt`) stay out, as in the detailed list.
    /// The server refuses such a change, so a remote `show` never has `false`.
    pub meta_readable: bool,
    /// The archive record, when `show` read an archived change; `None` for an
    /// active one.
    pub archived: Option<ArchivedRecord>,
}

impl ShowChange {
    /// The checked and the total tasks of its task document; both 0 without one.
    pub fn task_counts(&self) -> crate::tasks::Counts {
        crate::tasks::counts(&crate::tasks::parse(self.tasks.as_deref().unwrap_or_default()))
    }
}

/// How an archived change was archived, as `show --json` reports it
/// (`archivedAs`, `archivedAt`, `archivedBy`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedRecord {
    /// The archived name (`<date>-<name>`).
    pub dated_name: String,
    /// The archive time as the metadata recorded it, else the date of the
    /// archived name (empty for a name without one).
    pub at: String,
    /// Who archived it, when that was recorded.
    pub by: Option<String>,
}

/// `instructions` outcome: the apply view or one artifact's instructions.
#[derive(Debug)]
pub enum InstructionsOutcome {
    Apply(crate::instructions::ApplyInstructions),
    Artifact(crate::instructions::ArtifactInstructions),
}

/// `validate` outcome. Overall validity derives from the results — no
/// duplicated flag.
#[derive(Debug)]
pub struct ValidateOutcome {
    pub results: Vec<crate::validate::ValidationResult>,
}

/// `artifact cat` outcome: the raw artifact content, and the archived name
/// when it was read from an archived change — an entry point that reports the
/// document's version needs to know which document that was.
#[derive(Debug)]
pub struct ArtifactCatOutcome {
    pub content: String,
    pub archived_as: Option<String>,
}

/// `discuss show` outcome: the raw document plus its parsed info header.
#[derive(Debug)]
pub struct DiscussShowOutcome {
    pub info: Option<crate::discuss::DiscussionInfo>,
    pub content: String,
}

/// `new change` outcome.
#[derive(Debug)]
pub struct NewChangeOutcome {
    pub name: String,
    pub dir: std::path::PathBuf,
    /// The schema the change was created with (explicit or config default).
    pub schema: String,
    /// The discussion this creation marked promoted (`--from-discussion`).
    pub promoted_discussion: Option<String>,
}

/// `new artifact` outcome.
#[derive(Debug)]
pub struct NewArtifactOutcome {
    pub artifact: String,
    pub change: String,
    pub path: std::path::PathBuf,
    /// True when caller content was written (vs. the schema template/empty file).
    pub had_content: bool,
}

/// `task done` / `task undone` outcome. `task_id_arg` preserves the raw argv
/// token for rendering (the CLI echoes the input verbatim, e.g. "01");
/// `task_id` is the resolved 1-based ordinal the mutation used. `stable_id`
/// is the task's stable ID when it has one (done stamps its target, so only
/// undone on an unstamped task leaves it None). `already` = nothing changed
/// (zero file effects) — presentation stays with the entry point.
#[derive(Debug)]
pub struct TaskFlipOutcome {
    pub change: String,
    pub task_id: usize,
    pub task_id_arg: String,
    pub description: String,
    pub already: bool,
    pub stable_id: Option<String>,
    /// Files this completion recorded as evidence (empty for undone and for a
    /// completion with nothing new to attribute).
    pub touched_files: Vec<String>,
}

/// `task move` outcome: the subject change and the moved task's cleaned
/// description after the move (prefixes already renumbered).
#[derive(Debug)]
pub struct TaskMoveOutcome {
    pub change: String,
    pub description: String,
}

/// `claim` outcome: the change and its owner after the call, plus whether THIS
/// call stamped it (false for the same-actor idempotent pass — no event then).
#[derive(Debug)]
pub struct ClaimOutcome {
    pub name: String,
    pub claimed_by: Option<String>,
    pub claimed: bool,
}

/// The claim a change's metadata holds, as `show --json` reports it. It exists
/// only when the metadata names a holder (`claimed_by`). It serializes as the
/// `claimed` object of `show --json` and `list --json --detail`: `by`, and
/// `byId` and `at` when the claim recorded them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ClaimRecord {
    pub by: String,
    /// The holder's identifier, when the claim recorded one.
    #[serde(rename = "byId", skip_serializing_if = "Option::is_none")]
    pub by_id: Option<String>,
    /// The claim time as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

impl ClaimRecord {
    /// The record from its three stored values — a change's metadata, or a
    /// server's single-change response. `None` when nobody holds the change
    /// (no holder name), whatever the other two say.
    pub fn new(by: Option<String>, by_id: Option<String>, at: Option<String>) -> Option<ClaimRecord> {
        Some(ClaimRecord { by: by?, by_id, at })
    }
}

/// `claim --release` outcome: whether THIS call removed a claim stamp (false when
/// the change was not claimed — no write and no event then), and the holder the
/// stamp named before it went (absent for a half stamp with no `claimed_by`).
#[derive(Debug)]
pub struct ClaimReleaseOutcome {
    pub name: String,
    pub released: bool,
    pub previous_holder: Option<String>,
}

/// `in-progress add` outcome: whether this call stamped the marker (false for
/// the idempotent/unknown-name silent successes — no event then).
#[derive(Debug)]
pub struct InProgressOutcome {
    pub name: String,
    pub stamped: bool,
}

/// `in-progress remove` outcome: whether this call removed the marker (false
/// for the idempotent not-started success — no event then).
#[derive(Debug)]
pub struct InProgressRemoveOutcome {
    pub name: String,
    pub removed: bool,
}

/// `change depends` outcome: the declaration after the call and whether THIS
/// call changed it (false for the idempotent pass — no event then).
#[derive(Debug)]
pub struct DependsOutcome {
    pub change: String,
    pub depends_on: Vec<String>,
    pub changed: bool,
}

/// `change schema` outcome: the schema after the call, the one before, whether
/// THIS call wrote the meta (false for the same value — no event then), and
/// whether the write removed a verify stamp.
#[derive(Debug)]
pub struct SchemaOutcome {
    pub change: String,
    pub schema: String,
    pub previous: String,
    pub changed: bool,
    pub verify_stamp_cleared: bool,
}

/// `discuss context` / `discuss discard` outcome (subject only).
#[derive(Debug)]
pub struct DiscussSubjectOutcome {
    pub slug: String,
}

/// `discuss add-round` outcome.
#[derive(Debug)]
pub struct DiscussRoundOutcome {
    pub slug: String,
    pub mode: String,
    pub round: usize,
}

/// `discuss conclude` outcome: changes flagged stale by a re-conclude, whether the
/// closing step auto-archived the record (its spun-out changes were all archived),
/// and the closing step's failure reason when it could not archive — the conclusion
/// itself is committed either way.
#[derive(Debug)]
pub struct DiscussConcludeOutcome {
    pub slug: String,
    pub restale_flagged: Vec<String>,
    /// The changes of `restale_flagged` this conclude wrote the flag on.
    pub restale_written: Vec<String>,
    pub auto_archived: bool,
    pub closing_error: Option<String>,
    /// Whether the record carries the hold flag after this write.
    pub held: bool,
}

/// `discuss promote` outcome.
#[derive(Debug)]
pub struct DiscussPromoteOutcome {
    pub slug: String,
    pub change: String,
    pub path: std::path::PathBuf,
}

/// `discuss link` / `discuss seal` outcome.
#[derive(Debug)]
pub struct DiscussBindOutcome {
    pub slug: String,
    pub change: String,
    /// Whether the verb wrote the change's metadata: `link` added the slug to
    /// `from_discussion`, `seal` cleared it from `restale_from`.
    pub change_written: bool,
}

/// `discuss archive` outcome.
#[derive(Debug)]
pub struct DiscussArchiveOutcome {
    pub slug: String,
    /// Dated file name inside discussions/archive/.
    pub archived_file: String,
}

/// `discuss restore` outcome.
#[derive(Debug)]
pub struct DiscussRestoreOutcome {
    pub slug: String,
    /// The name the record had in the archive (no folder).
    pub restored_from: String,
}

/// `discuss set-cut` outcome.
#[derive(Debug)]
pub struct DiscussSetCutOutcome {
    pub slug: String,
    /// The cut's number as the conclusion writes it, not as the caller gave it.
    pub cut: String,
    /// The new list, first of each repeated name kept.
    pub changes: Vec<String>,
    /// The change names in the cut's bold before the call; empty when the bold had none.
    pub previous_changes: Vec<String>,
    /// The names of `changes` not in `promoted_to`, in `changes` order.
    pub unpromoted: Vec<String>,
    /// Whether the record was written: false when `changes` is the bold's list already.
    pub changed: bool,
}

/// `language replace` outcome.
#[derive(Debug)]
pub struct LanguageReplaceOutcome {
    /// Whether this call created a document that did not exist.
    pub created: bool,
}

/// `review add-round` outcome.
#[derive(Debug)]
pub struct ReviewRoundOutcome {
    pub change: String,
    pub round: usize,
}

/// `review show` outcome. `content` is the ticket document verbatim — the
/// human-readable path prints it, so every caller renders the same text
/// instead of reassembling it from the structured rounds. `show` has already
/// verified the ticket exists, so it is only ever absent for a store that
/// dropped the document between the two reads.
#[derive(Debug)]
pub struct ReviewShowOutcome {
    pub change: String,
    pub ticket: station::Ticket,
    pub content: Option<String>,
}

/// `review discard` / `verify discard` outcome (subject only).
#[derive(Debug)]
pub struct ReviewSubjectOutcome {
    pub change: String,
}

/// `review stamp` / `verify stamp` outcome: the subject, and the commit the
/// stamp recorded in the change's metadata (`None` when the request gave none).
#[derive(Debug)]
pub struct StampOutcome {
    pub change: String,
    pub commit: Option<String>,
}

/// Typed result of one command execution.
#[derive(Debug)]
pub enum CommandOutcome {
    List(ListOutcome),
    Show(ShowOutcome),
    Status(crate::status::StatusReport),
    Instructions(InstructionsOutcome),
    Validate(ValidateOutcome),
    Analyze(crate::analyzer::AnalyzeReport),
    Trace(crate::trace::TraceReport),
    Plan(PlanReport),
    ArtifactCat(ArtifactCatOutcome),
    EvidenceShow(EvidenceShowOutcome),
    /// Raw LANGUAGE document content (`language show`).
    Language(String),
    LanguageReplace(LanguageReplaceOutcome),
    DiscussList(Vec<crate::discuss::DiscussionInfo>),
    DiscussShow(DiscussShowOutcome),
    /// `discuss search` hits, already in the spec's order.
    DiscussSearch(Vec<crate::discuss::DiscussionHit>),
    NewChange(NewChangeOutcome),
    NewArtifact(NewArtifactOutcome),
    TaskDone(TaskFlipOutcome),
    TaskUndone(TaskFlipOutcome),
    TaskMove(TaskMoveOutcome),
    Claim(ClaimOutcome),
    ClaimRelease(ClaimReleaseOutcome),
    InProgressAdd(InProgressOutcome),
    InProgressRemove(InProgressRemoveOutcome),
    ChangeDepends(DependsOutcome),
    ChangeSchema(SchemaOutcome),
    ChangeRank(ChangeRankOutcome),
    ChangeLanded(ChangeLandedOutcome),
    ChangeFieldsEdit(FieldsOutcome),
    Archive(crate::archive::ArchiveOutcome),
    Discard(crate::discard::DiscardOutcome),
    DiscussNew(crate::discuss::DiscussionInfo),
    DiscussContext(DiscussSubjectOutcome),
    DiscussAddRound(DiscussRoundOutcome),
    DiscussConclude(DiscussConcludeOutcome),
    DiscussPromote(DiscussPromoteOutcome),
    DiscussLink(DiscussBindOutcome),
    DiscussSeal(DiscussBindOutcome),
    DiscussArchive(DiscussArchiveOutcome),
    DiscussRestore(DiscussRestoreOutcome),
    DiscussSetCut(DiscussSetCutOutcome),
    DiscussDiscard(DiscussSubjectOutcome),
    DiscussFieldsEdit(FieldsOutcome),
    ReviewAddRound(ReviewRoundOutcome),
    ReviewShow(ReviewShowOutcome),
    ReviewStamp(StampOutcome),
    ReviewDiscard(ReviewSubjectOutcome),
    /// 驗證站的四個結果沿用審查站的 outcome 型別——工單形狀站別無關，
    /// 差異只在寫哪份文件（[`crate::station`] 的常數組承載）。
    VerifyAddRound(ReviewRoundOutcome),
    VerifyShow(ReviewShowOutcome),
    VerifyStamp(StampOutcome),
    VerifyDiscard(ReviewSubjectOutcome),
    StampCarry(StampCarryOutcome),
    WorkflowConfigShow(WorkflowConfigShowOutcome),
    /// 兩種寫入共用同一個結果型別。
    WorkflowConfigEdit(WorkflowConfigWriteOutcome),
    WorkflowConfigReplace(WorkflowConfigWriteOutcome),
}

/// The Host-resolved engine-side execution context — resolved once at the
/// Host boundary and consumed by every flow downstream. Command inputs carry
/// no actor or policy fields, so this context is the only identity source;
/// the Engine itself never reads process env or git identity.
#[derive(Debug, Clone, Default)]
pub struct ExecutionContext {
    /// Display identity ("Name <email>") stamping flows record. `None` =
    /// anonymous: stamping flows stamp nothing (the current local behavior
    /// when git is absent or user.name is unset).
    pub actor: Option<String>,
    /// The actor's stable identifier, when the entry point has one (the host
    /// kit's `Identity::id`). A claim records it and judges its holder by it;
    /// `None` keeps judging by the display name in `actor`.
    pub actor_id: Option<String>,
    /// Repo binding key resolved at the Host boundary (local fs mode: the
    /// default binding). Recorded in completion evidence; `None` stays absent.
    pub repo: Option<String>,
    /// The SPECLINK_* env-override layer of policy resolution, read at the
    /// Host boundary and injected here.
    pub env: crate::config::EnvOverrides,
    /// Host workspace for host-side lookups (schema resolution, app config,
    /// drift's git probes). `None` = no local workspace (Node host store):
    /// flows that need host files are only dispatched by entry points that
    /// hold a real workspace (the CLI).
    pub workspace: Option<Workspace>,
    /// The machine-level speclink directory (user schemas), resolved at the
    /// Host boundary (speclink-host's `global_config_dir`). `None` skips the
    /// user schema location.
    pub user_config_dir: Option<std::path::PathBuf>,
    /// Free fields an archive merges into the change it archives
    /// ([`crate::archive::ArchiveOptions::fields`]); every other command
    /// ignores them. Like the identity, they come from the Host boundary and
    /// no command carries them: the host kit puts the fields of its
    /// before-command hook's allow here. Empty everywhere else.
    pub archive_fields: crate::fields::Fields,
}

impl ExecutionContext {
    /// The creator a creating verb stamps: the display identity and the
    /// stable identifier of this context.
    fn creator(&self) -> crate::newcmd::Creator<'_> {
        crate::newcmd::Creator { name: self.actor.as_deref(), id: self.actor_id.as_deref() }
    }
}

/// Execute one command against the store under the Host-resolved context.
/// Returns the typed outcome plus the domain events the execution produced
/// (always empty for queries).
pub fn execute(
    store: &dyn Store,
    ctx: &ExecutionContext,
    cmd: Command,
) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    let ws = ctx.workspace.as_ref();
    let outcome = match cmd {
        Command::List { archived: true, .. } => Ok(CommandOutcome::List(ListOutcome::Archived(crate::listing::archived_json(store)))),
        Command::List { sort, specs, changes, worktrees, detail, archived: false } => {
            run_list(store, &sort, specs, changes, &worktrees, detail)
        }
        Command::Show { item, item_type } => run_show(store, item.as_deref(), item_type.as_deref()),
        Command::Status { change, schema } => {
            run_status(store, ws, ctx.user_config_dir.as_deref(), change.as_deref(), schema.as_deref())
        }
        Command::Instructions { artifact, change, schema } => {
            run_instructions(store, ws, ctx.user_config_dir.as_deref(), &ctx.env, artifact.as_deref(), change.as_deref(), schema.as_deref())
        }
        Command::Validate { item, all, changes, specs, strict } => {
            run_validate(store, ctx, item.as_deref(), all, changes, specs, strict)
        }
        Command::Analyze { change } => run_analyze(store, change.as_deref()),
        Command::Trace { capability } => run_trace(store, &capability),
        // A dependency cycle is a data defect in the change metas, reported
        // with the cycle in the message (`dependency cycle: a -> b -> a`).
        Command::Plan { ranks } => match ranks {
            Some(ranks) => crate::plan::compute_with_ranks(store, &ranks),
            None => crate::plan::compute(store),
        }
        .map(CommandOutcome::Plan)
        .map_err(|e| classify(e.into())),
        Command::PlanStrict => crate::plan::compute_strict(store)
            .map(CommandOutcome::Plan)
            .map_err(|e| classify(e.into())),
        Command::ArtifactCat { artifact, change } => {
            run_artifact_cat(store, &artifact, change.as_deref())
        }
        Command::EvidenceShow { change } => evidence::show(store, &change),
        Command::LanguageShow => run_language_show(store),
        Command::LanguageReplace { content } => run_language_replace(store, &content),
        Command::DiscussList { archived } => Ok(CommandOutcome::DiscussList(if archived {
            crate::discuss::list_archived(store)
        } else {
            crate::discuss::list_discussions(store)
        })),
        Command::DiscussShow { slug } => run_discuss_show(store, &slug),
        Command::DiscussSearch { terms } => crate::discuss::search(store, &terms)
            .map(CommandOutcome::DiscussSearch)
            // The engine's only refusal here is an empty/blank keyword list —
            // an argv defect (the server maps it to 400 invalid_argument).
            .map_err(|e| CommandError::new(ErrorCode::InvalidArgv, e.to_string())),
        Command::NewChange { name, description, schema, agent, from_discussion, last, fields } => {
            run_new_change(store, ctx.creator(), name, description, schema, agent, from_discussion, last, &fields)
        }
        Command::NewArtifact { kind, capability, change, content, force, new_capability } => {
            run_new_artifact(store, ws, ctx.user_config_dir.as_deref(), &kind, capability.as_deref(), change.as_deref(), content.as_deref(), force, new_capability)
        }
        Command::TaskDone { task_id, change, touched_files, head_commit } => {
            run_task_flip(
                store,
                ws,
                ctx,
                &task_id,
                change.as_deref(),
                TaskFlip::Done { touched_files, head_commit },
            )
        }
        Command::TaskUndone { task_id, change } => {
            run_task_flip(store, ws, ctx, &task_id, change.as_deref(), TaskFlip::Undone)
        }
        Command::TaskMove { change, from, to, before } => {
            run_task_move(store, &change, from, to, before)
        }
        Command::Claim { name } => run_claim(store, ctx.actor.as_deref(), ctx.actor_id.as_deref(), &name),
        Command::ClaimRelease { name } => run_claim_release(store, &name),
        Command::InProgressAdd { name, branch } => {
            run_in_progress_add(store, ctx.actor.as_deref(), &name, branch.as_deref())
        }
        Command::InProgressRemove { name } => run_in_progress_remove(store, &name),
        Command::ChangeDepends { name, on, remove } => run_change_depends(store, &name, &on, remove),
        Command::ChangeSchema { name, schema } => {
            run_change_schema(store, ws, ctx.user_config_dir.as_deref(), &name, &schema)
        }
        Command::ChangeRank { name, anchor, position, force } => change_rank::run(store, name, anchor, position, force),
        Command::ChangeLanded { name, commit, branch } => {
            landing::run(store, ctx.actor.as_deref(), name, &commit, branch)
        }
        Command::ChangeFieldsEdit { name, set, unset } => fields::run_change(store, name, &set, &unset),
        Command::Archive { change, skip_specs, no_validate, mark_tasks_complete, carry_review, carry_verify } => run_archive(
            store,
            ws,
            ctx.actor.as_deref(),
            change.as_deref(),
            crate::archive::ArchiveOptions {
                skip_specs,
                no_validate,
                mark_tasks_complete,
                carry_review,
                carry_verify,
                fields: ctx.archive_fields.clone(),
            },
        ),
        Command::Discard { change, force } => run_discard(store, ws, &change, force),
        Command::DiscussNew { topic, slug, kind, fields } => {
            run_discuss_new(store, ctx.creator(), &topic, slug.as_deref(), kind.as_deref(), &fields)
        }
        Command::DiscussContext { slug, content } => {
            crate::discuss::set_context(store, &slug, &content).map_err(classify)?;
            Ok(CommandOutcome::DiscussContext(DiscussSubjectOutcome { slug }))
        }
        Command::DiscussAddRound { slug, mode, content } => {
            let round = crate::discuss::add_round(store, &slug, &mode, &content).map_err(classify)?;
            Ok(CommandOutcome::DiscussAddRound(DiscussRoundOutcome { slug, mode, round }))
        }
        Command::DiscussConclude { slug, content, hold } => {
            let outcome =
                crate::discuss::conclude(store, &slug, &content, hold).map_err(classify)?;
            Ok(CommandOutcome::DiscussConclude(DiscussConcludeOutcome {
                slug,
                restale_flagged: outcome.restale_flagged,
                restale_written: outcome.restale_written,
                auto_archived: outcome.auto_archived,
                closing_error: outcome.closing_error,
                held: outcome.held,
            }))
        }
        Command::DiscussPromote { slug, name, last, fields } => {
            let o = crate::discuss::promote_with_fields(store, &slug, name.as_deref(), ctx.creator(), last, &fields)
                .map_err(classify)?;
            Ok(CommandOutcome::DiscussPromote(DiscussPromoteOutcome {
                slug,
                change: o.change,
                path: o.path,
            }))
        }
        Command::DiscussLink { slug, change } => {
            let change_written = crate::discuss::link(store, &slug, &change).map_err(classify)?;
            Ok(CommandOutcome::DiscussLink(DiscussBindOutcome { slug, change, change_written }))
        }
        Command::DiscussSeal { slug, change, last } => {
            let change_written = crate::discuss::seal(store, &slug, &change, last).map_err(classify)?;
            Ok(CommandOutcome::DiscussSeal(DiscussBindOutcome { slug, change, change_written }))
        }
        Command::DiscussArchive { slug } => {
            match crate::discuss::archive_discussion(store, &slug).map_err(classify)? {
                Some(archived_file) => {
                    Ok(CommandOutcome::DiscussArchive(DiscussArchiveOutcome { slug, archived_file }))
                }
                None => Err(CommandError::new(
                    ErrorCode::NotFound,
                    format!("discussion '{slug}' not found"),
                )),
            }
        }
        Command::DiscussRestore { slug } => run_discuss_restore(store, slug),
        Command::DiscussSetCut { slug, cut, changes } => run_discuss_set_cut(store, &slug, &cut, &changes),
        Command::DiscussDiscard { slug, force } => {
            crate::discuss::discard_discussion(store, &slug, force).map_err(classify)?;
            Ok(CommandOutcome::DiscussDiscard(DiscussSubjectOutcome { slug }))
        }
        Command::DiscussFieldsEdit { slug, set, unset } => fields::run_discussion(store, slug, &set, &unset),
        Command::ReviewAddRound { change, content } => {
            Ok(CommandOutcome::ReviewAddRound(station_add_round(&REVIEW, store, change, &content)?))
        }
        Command::ReviewShow { change } => {
            Ok(CommandOutcome::ReviewShow(station_show(&REVIEW, store, change)?))
        }
        Command::ReviewStamp { change, accept, tool, head_commit, scope, missing } => {
            station_stamp(&REVIEW, store, ctx, change, accept, tool, head_commit, scope, missing)
                .map(CommandOutcome::ReviewStamp)
        }
        Command::ReviewDiscard { change } => {
            Ok(CommandOutcome::ReviewDiscard(station_discard(&REVIEW, store, change)?))
        }
        Command::VerifyAddRound { change, content } => {
            Ok(CommandOutcome::VerifyAddRound(station_add_round(&VERIFY, store, change, &content)?))
        }
        Command::VerifyShow { change } => {
            Ok(CommandOutcome::VerifyShow(station_show(&VERIFY, store, change)?))
        }
        Command::VerifyStamp { change, accept, tool, head_commit, scope, missing } => {
            station_stamp(&VERIFY, store, ctx, change, accept, tool, head_commit, scope, missing)
                .map(CommandOutcome::VerifyStamp)
        }
        Command::VerifyDiscard { change } => {
            Ok(CommandOutcome::VerifyDiscard(station_discard(&VERIFY, store, change)?))
        }
        Command::StampCarry { change, head_commit, stations } => stamp_carry::run(store, change, &head_commit, &stations),
        Command::WorkflowConfigShow => {
            workflow_config::show(store, ctx).map(CommandOutcome::WorkflowConfigShow)
        }
        Command::WorkflowConfigEdit { edit, dry_run } => {
            workflow_config::edit(store, ctx, &edit, dry_run).map(CommandOutcome::WorkflowConfigEdit)
        }
        Command::WorkflowConfigReplace { content } => {
            workflow_config::replace(store, content).map(CommandOutcome::WorkflowConfigReplace)
        }
    }?;
    let events = events_of(&outcome);
    Ok((outcome, events))
}

/// A command's own event first, then the events for the other resources its commit wrote.
fn with_others(own: DomainEvent, others: impl IntoIterator<Item = DomainEvent>) -> Vec<DomainEvent> {
    let mut events = vec![own];
    events.extend(others);
    events
}

/// The change's event of a `discuss link` or `discuss seal` that wrote the change's metadata.
fn provenance_changed(o: &DiscussBindOutcome, at: chrono::DateTime<chrono::Utc>) -> Option<DomainEvent> {
    o.change_written.then(|| DomainEvent::ChangeProvenanceChanged { change: o.change.clone(), occurred_at: at })
}

/// The single event-emission point (design 決策四): events derive from the
/// typed outcome after the core flow succeeded. Queries yield none; outcomes
/// that report "nothing changed" (already-flipped task, unstamped in-progress)
/// yield none either — an event states a mutation that actually happened.
fn events_of(outcome: &CommandOutcome) -> Vec<DomainEvent> {
    let at = chrono::Utc::now();
    match outcome {
        CommandOutcome::List(_)
        | CommandOutcome::Show(_)
        | CommandOutcome::Status(_)
        | CommandOutcome::Instructions(_)
        | CommandOutcome::Validate(_)
        | CommandOutcome::Analyze(_)
        | CommandOutcome::Trace(_)
        | CommandOutcome::Plan(_)
        | CommandOutcome::ArtifactCat(_)
        | CommandOutcome::EvidenceShow(_)
        | CommandOutcome::Language(_)
        | CommandOutcome::DiscussList(_)
        | CommandOutcome::DiscussShow(_)
        | CommandOutcome::DiscussSearch(_) => Vec::new(),
        CommandOutcome::WorkflowConfigShow(_) => Vec::new(),
        // 只有真的寫入才回報；dry-run 與內容相同的寫入沒有事件。
        CommandOutcome::WorkflowConfigEdit(o) | CommandOutcome::WorkflowConfigReplace(o) if o.written => {
            vec![DomainEvent::WorkflowConfigChanged {
                keys: o.changed_keys.iter().map(ToString::to_string).collect(),
                occurred_at: at,
            }]
        }
        CommandOutcome::WorkflowConfigEdit(_) | CommandOutcome::WorkflowConfigReplace(_) => Vec::new(),
        // 一次提交寫到幾個變更與討論就送幾個事件：命令原本的事件在前，為其他資源
        // 補的事件在後（spec command-runtime「一次提交的事件涵蓋它寫到的每個變更與討論」）。
        CommandOutcome::NewChange(o) => with_others(
            DomainEvent::ChangeCreated { change: o.name.clone(), occurred_at: at },
            o.promoted_discussion.iter().map(|slug| DomainEvent::DiscussionPromoted {
                slug: slug.clone(),
                change: o.name.clone(),
                occurred_at: at,
            }),
        ),
        CommandOutcome::NewArtifact(o) => vec![DomainEvent::ArtifactCreated {
            change: o.change.clone(),
            artifact: o.artifact.clone(),
            occurred_at: at,
        }],
        CommandOutcome::TaskDone(o) if o.already => Vec::new(),
        CommandOutcome::TaskDone(o) => vec![DomainEvent::TaskCompleted {
            change: o.change.clone(),
            task_id: o.stable_id.clone().unwrap_or_else(|| o.task_id.to_string()),
            touched_files: o.touched_files.clone(),
            occurred_at: at,
        }],
        CommandOutcome::TaskUndone(o) if o.already => Vec::new(),
        CommandOutcome::TaskUndone(o) => vec![DomainEvent::TaskUncompleted {
            change: o.change.clone(),
            task_id: o.stable_id.clone().unwrap_or_else(|| o.task_id.to_string()),
            occurred_at: at,
        }],
        CommandOutcome::TaskMove(o) => vec![DomainEvent::TaskMoved {
            change: o.change.clone(),
            occurred_at: at,
        }],
        CommandOutcome::Claim(o) if !o.claimed => Vec::new(),
        CommandOutcome::Claim(o) => vec![DomainEvent::ChangeClaimed {
            change: o.name.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ClaimRelease(o) if !o.released => Vec::new(),
        CommandOutcome::ClaimRelease(o) => vec![DomainEvent::ChangeClaimReleased {
            change: o.name.clone(),
            occurred_at: at,
        }],
        CommandOutcome::InProgressAdd(o) if !o.stamped => Vec::new(),
        CommandOutcome::InProgressAdd(o) => vec![DomainEvent::ChangeMarkedInProgress {
            change: o.name.clone(),
            occurred_at: at,
        }],
        CommandOutcome::InProgressRemove(o) if !o.removed => Vec::new(),
        CommandOutcome::InProgressRemove(o) => vec![DomainEvent::ChangeInProgressRemoved {
            change: o.name.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ChangeDepends(o) if !o.changed => Vec::new(),
        CommandOutcome::ChangeDepends(o) => vec![DomainEvent::ChangeDependsChanged {
            change: o.change.clone(),
            depends_on: o.depends_on.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ChangeSchema(o) if !o.changed => Vec::new(),
        CommandOutcome::ChangeSchema(o) => vec![DomainEvent::ChangeSchemaChanged {
            change: o.change.clone(),
            schema: o.schema.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ChangeRank(o) => vec![DomainEvent::ChangeRanked {
            change: o.change.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ChangeLanded(o) => vec![DomainEvent::ChangeLanded {
            change: o.change.clone(),
            commit: o.commit.clone(),
            branch: o.branch.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ChangeFieldsEdit(o) if o.changed.is_empty() => Vec::new(),
        CommandOutcome::ChangeFieldsEdit(o) => vec![DomainEvent::ChangeFieldsChanged {
            change: o.subject.clone(),
            keys: o.changed.clone(),
            occurred_at: at,
        }],
        CommandOutcome::DiscussFieldsEdit(o) if o.changed.is_empty() => Vec::new(),
        CommandOutcome::DiscussFieldsEdit(o) => vec![DomainEvent::DiscussionFieldsChanged {
            slug: o.subject.clone(),
            keys: o.changed.clone(),
            occurred_at: at,
        }],
        CommandOutcome::Archive(o) => with_others(
            DomainEvent::ChangeArchived {
                change: o.change_name.clone(),
                dated_name: o.dated_name.clone(),
                occurred_at: at,
            },
            o.archived_discussions
                .iter()
                .map(|(slug, _)| DomainEvent::DiscussionArchived { slug: slug.clone(), occurred_at: at }),
        ),
        CommandOutcome::Discard(o) => with_others(
            DomainEvent::ChangeDiscarded { change: o.change_name.clone(), occurred_at: at },
            o.unlinked_discussions.iter().map(|(slug, _)| DomainEvent::DiscussionUnlinked {
                slug: slug.clone(),
                change: o.change_name.clone(),
                occurred_at: at,
            }),
        ),
        CommandOutcome::DiscussNew(info) => vec![DomainEvent::DiscussionCreated {
            slug: info.slug.clone(),
            occurred_at: at,
        }],
        CommandOutcome::DiscussContext(o) => vec![DomainEvent::DiscussionContextSet {
            slug: o.slug.clone(),
            occurred_at: at,
        }],
        CommandOutcome::DiscussAddRound(o) => vec![DomainEvent::DiscussionRoundAdded {
            slug: o.slug.clone(),
            round: o.round,
            occurred_at: at,
        }],
        CommandOutcome::DiscussConclude(o) => with_others(
            DomainEvent::DiscussionConcluded { slug: o.slug.clone(), occurred_at: at },
            o.auto_archived
                .then(|| DomainEvent::DiscussionArchived { slug: o.slug.clone(), occurred_at: at })
                .into_iter()
                .chain(
                    o.restale_written
                        .iter()
                        .map(|change| DomainEvent::ChangeProvenanceChanged { change: change.clone(), occurred_at: at }),
                ),
        ),
        CommandOutcome::DiscussPromote(o) => vec![
            DomainEvent::DiscussionPromoted {
                slug: o.slug.clone(),
                change: o.change.clone(),
                occurred_at: at,
            },
            DomainEvent::ChangeCreated {
                change: o.change.clone(),
                occurred_at: at,
            },
        ],
        CommandOutcome::DiscussLink(o) => with_others(
            DomainEvent::DiscussionLinked { slug: o.slug.clone(), change: o.change.clone(), occurred_at: at },
            provenance_changed(o, at),
        ),
        CommandOutcome::DiscussSeal(o) => with_others(
            DomainEvent::DiscussionSealed { slug: o.slug.clone(), change: o.change.clone(), occurred_at: at },
            provenance_changed(o, at),
        ),
        CommandOutcome::DiscussArchive(o) => vec![DomainEvent::DiscussionArchived {
            slug: o.slug.clone(),
            occurred_at: at,
        }],
        CommandOutcome::DiscussRestore(o) => vec![DomainEvent::DiscussionRestored {
            slug: o.slug.clone(),
            occurred_at: at,
        }],
        CommandOutcome::DiscussSetCut(o) if !o.changed => Vec::new(),
        CommandOutcome::DiscussSetCut(o) => vec![DomainEvent::DiscussionCutSet {
            slug: o.slug.clone(),
            cut: o.cut.clone(),
            occurred_at: at,
        }],
        CommandOutcome::LanguageReplace(_) => vec![DomainEvent::LanguageReplaced { occurred_at: at }],
        CommandOutcome::DiscussDiscard(o) => vec![DomainEvent::DiscussionDiscarded {
            slug: o.slug.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ReviewShow(_) => Vec::new(),
        CommandOutcome::ReviewAddRound(o) => vec![DomainEvent::ReviewRoundAdded {
            change: o.change.clone(),
            round: o.round,
            occurred_at: at,
        }],
        CommandOutcome::ReviewStamp(o) => vec![DomainEvent::ReviewStamped {
            change: o.change.clone(),
            commit: o.commit.clone(),
            occurred_at: at,
        }],
        CommandOutcome::ReviewDiscard(o) => vec![DomainEvent::ReviewDiscarded {
            change: o.change.clone(),
            occurred_at: at,
        }],
        CommandOutcome::VerifyShow(_) => Vec::new(),
        CommandOutcome::VerifyAddRound(o) => vec![DomainEvent::VerifyRoundAdded {
            change: o.change.clone(),
            round: o.round,
            occurred_at: at,
        }],
        CommandOutcome::VerifyStamp(o) => vec![DomainEvent::VerifyStamped {
            change: o.change.clone(),
            commit: o.commit.clone(),
            occurred_at: at,
        }],
        CommandOutcome::VerifyDiscard(o) => vec![DomainEvent::VerifyDiscarded {
            change: o.change.clone(),
            occurred_at: at,
        }],
        CommandOutcome::StampCarry(o) if o.state != station::CarryState::Carried => Vec::new(),
        CommandOutcome::StampCarry(o) => vec![DomainEvent::StampsCarried {
            change: o.change.clone(),
            commit: o.commit.clone(),
            stations: o.stations.iter().map(ToString::to_string).collect(),
            occurred_at: at,
        }],
    }
}

/// Specify-wording of the multi-change auto-detect error: flag-style verbs.
const SPECIFY_FLAG: &str = "Use --change to specify one:";
/// Positional-style verbs (analyze, drift) say just this (frozen wording).
const SPECIFY_POSITIONAL: &str = "Specify one:";

/// Resolve a change by name, or auto-detect when no name is given (exactly one
/// active change). Message strings are the frozen CLI texts.
fn resolve_change(
    store: &dyn Store,
    name: Option<&str>,
    specify: &str,
) -> Result<Change, CommandError> {
    if let Some(n) = name {
        return crate::model::find_change(store, n).ok_or_else(|| {
            CommandError::new(ErrorCode::NotFound, format!("Change '{n}' not found."))
        });
    }
    let mut changes = crate::model::list_changes(store);
    match changes.len() {
        0 => Err(CommandError {
            source: Some(anyhow::Error::new(NoActiveChanges)),
            ..CommandError::new(ErrorCode::NotFound, NO_ACTIVE_CHANGES)
        }),
        1 => Ok(changes.remove(0)),
        _ => {
            crate::listing::sort_changes(store, &mut changes, "modified");
            let names: Vec<&str> = changes.iter().map(|c| c.name.as_str()).collect();
            Err(CommandError::new(
                ErrorCode::InvalidArgv,
                format!("Multiple changes found. {specify} {}", names.join(", ")),
            ))
        }
    }
}

/// Resolve a schema by name (project → user → built-in), frozen CLI messages.
fn resolve_schema(
    ws: Option<&Workspace>,
    user_dir: Option<&std::path::Path>,
    name: &str,
) -> Result<Schema, CommandError> {
    match crate::schema::resolve_with(ws, user_dir, name) {
        Some(Ok(s)) => Ok(s),
        Some(Err(e)) => Err(CommandError::new(ErrorCode::Error, e)),
        None => Err(CommandError::new(
            ErrorCode::NotFound,
            crate::schema::not_found_msg(name),
        )),
    }
}

/// The host workspace, or the synthetic no-host one (empty root — matches the
/// Node SDK's existing synthetic workspace). CAUTION: an empty root makes
/// host-side paths RELATIVE TO THE PROCESS CWD, so flows that read host files
/// through it (instructions' policy lookup, drift's git calls) are only ever
/// dispatched by entry points that hold a real workspace (the CLI).
fn host_workspace(ws: Option<&Workspace>) -> Workspace {
    ws.cloned().unwrap_or(Workspace {
        root: std::path::PathBuf::new(),
        spec_dir_name: crate::workspace::DEFAULT_SPEC_DIR.to_string(),
    })
}

fn run_list(
    store: &dyn Store,
    sort: &str,
    specs: bool,
    changes_flag: bool,
    worktrees: &std::collections::BTreeMap<String, crate::listing::ListWorktreeJson>,
    detail: bool,
) -> Result<CommandOutcome, CommandError> {
    // --specs alone omits the changes section; combined with --changes both appear.
    let changes = if specs && !changes_flag {
        None
    } else {
        let mut changes = crate::model::list_changes(store);
        crate::listing::sort_changes(store, &mut changes, sort);
        Some(crate::listing::changes_json_detail(store, &changes, worktrees, detail))
    };
    let specs = specs.then(|| crate::listing::specs_json_items(store, detail));
    Ok(CommandOutcome::List(ListOutcome::Sections { changes, specs }))
}

fn run_show(
    store: &dyn Store,
    item: Option<&str>,
    item_type: Option<&str>,
) -> Result<CommandOutcome, CommandError> {
    let Some(item) = item else {
        return Err(CommandError::new(
            ErrorCode::InvalidArgv,
            "Please specify an item name.",
        ));
    };
    if let Some(t) = item_type {
        if t != "change" && t != "spec" {
            return Err(CommandError::new(
                ErrorCode::InvalidArgv,
                format!("Unknown type: {t}. Use 'change' or 'spec'."),
            ));
        }
    }
    let is_spec = store.canonical_spec_exists(item);
    let change = crate::model::find_change(store, item);
    let show_spec =
        item_type == Some("spec") || (item_type != Some("change") && change.is_none() && is_spec);
    if show_spec {
        if !is_spec {
            if item_type == Some("spec") {
                return Err(CommandError::new(
                    ErrorCode::NotFound,
                    format!("Spec '{item}' not found."),
                ));
            }
            return Err(CommandError::new(
                ErrorCode::NotFound,
                format!("Item '{item}' not found as a change or spec."),
            ));
        }
        let content = store.read_canonical_spec(item).unwrap_or_default();
        return Ok(CommandOutcome::Show(ShowOutcome::Spec {
            name: item.to_string(),
            content,
        }));
    }
    let Some(change) = change else {
        // Last, an archived change, by the name resolution `artifact cat
        // --change` uses: a name the steps above resolve never gets here.
        if let Some(crate::model::Located::Archived(dated)) = crate::model::locate_change(store, item) {
            return Ok(CommandOutcome::Show(ShowOutcome::Change(archived_show_change(store, dated))));
        }
        if item_type == Some("change") {
            return Err(CommandError::new(
                ErrorCode::NotFound,
                format!("Change '{item}' not found."),
            ));
        }
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Item '{item}' not found as a change or spec."),
        ));
    };
    let stations = [&REVIEW, &VERIFY].map(|st| station::recorded_status(st, store, &change));
    let read = |doc: &str| store.read_artifact(&change.name, doc);
    let shown = show_change(change.name.clone(), &change.meta, change.meta_error.is_none(), read, store.delta_capabilities(&change.name), stations);
    Ok(CommandOutcome::Show(ShowOutcome::Change(shown)))
}

/// `show`'s payload of the archived change `name` stands for, by the archived
/// name resolution alone ([`crate::model::archived_change_name`]): an active
/// change of the name does not hide its archive, as it does for `show`. The
/// HTTP door's archived read (`GET /archived/{name}`) answers with it.
pub fn archived_show(store: &dyn Store, name: &str) -> Option<ShowChange> {
    crate::model::archived_change_name(store, name).map(|dated| archived_show_change(store, dated))
}

/// The `show` payload of an archived change, judged by its archived documents
/// alone. The archive time and who archived it are not [`crate::model::ChangeMeta`]
/// fields: they are read key by key, as the process cost reads them.
fn archived_show_change(store: &dyn Store, dated: String) -> ShowChange {
    let raw = store.read_archived_meta(&dated);
    let parsed = crate::model::ChangeMeta::from_text(raw.as_deref());
    let meta_readable = parsed.is_ok();
    let meta = parsed.unwrap_or_default();
    let lines = crate::keylines::KeyLines::whole(raw.as_deref().unwrap_or_default());
    let record = |key: &str| lines.get(key).map(crate::util::yaml_unscalar).filter(|v| !v.is_empty());
    let (date, name) = crate::listing::split_dated_name(&dated);
    let read = |doc: &str| store.read_archived_artifact(&dated, doc);
    // A corrupt metadata document has no station: as for an active change, its
    // default would read as "never run".
    let stations = [&REVIEW, &VERIFY].map(|st| meta_readable.then(|| station::archived_status(st, store, &dated, &meta)));
    let shown = show_change(name.to_string(), &meta, meta_readable, read, store.archived_delta_capabilities(&dated), stations);
    let archived = ArchivedRecord {
        // An older archive without the record has the date of its name, from
        // the same instant; one with no date at all has the empty date
        // `list --archived` gives it.
        at: record("archived_at").unwrap_or_else(|| date.to_string()),
        by: record("archived_by"),
        dated_name: dated,
    };
    ShowChange { archived: Some(archived), ..shown }
}

/// The `show` payload of a change from its metadata, its documents (`read`
/// takes a document's path) and its station states: an active and an archived
/// change take every key by the same rules.
fn show_change(
    name: String,
    meta: &crate::model::ChangeMeta,
    meta_readable: bool,
    read: impl Fn(&str) -> Option<String>,
    delta_capabilities: Vec<String>,
    [review, verify]: [Option<station::StationStatus>; 2],
) -> ShowChange {
    // The metadata pair reports as one unit: both present or neither.
    let (schema, created) = match (&meta.schema, &meta.created) {
        (Some(s), Some(c)) => (Some(s.clone()), Some(c.clone())),
        _ => (None, None),
    };
    ShowChange {
        name,
        review,
        verify,
        branch: meta.branch.clone(),
        landed: LandedRecord::new(meta.landed_commit.clone(), meta.landed_at.clone(), meta.landed_by.clone()),
        claimed: ClaimRecord::new(meta.claimed_by.clone(), meta.claimed_by_id.clone(), meta.claimed_at.clone()),
        fields: meta.fields.clone(),
        created_by: meta.created_by.clone(),
        created_by_id: meta.created_by_id.clone(),
        started_at: meta.started_at.clone(),
        ready_at: meta.ready_at.clone(),
        meta_readable,
        schema,
        created,
        proposal: read("proposal.md"),
        design: read("design.md"),
        tasks: read("tasks.md"),
        delta_capabilities,
        from_discussions: meta.from_discussions(),
        restale_from: meta.restale_from(),
        archived: None,
    }
}

fn run_status(
    store: &dyn Store,
    ws: Option<&Workspace>,
    user_dir: Option<&std::path::Path>,
    change: Option<&str>,
    schema: Option<&str>,
) -> Result<CommandOutcome, CommandError> {
    let change = resolve_change(store, change, SPECIFY_FLAG)?;
    guard_meta(store, &change)?;
    let schema_name = match schema {
        Some(s) => s.to_string(),
        None => change.meta.schema_name(),
    };
    let schema = resolve_schema(ws, user_dir, &schema_name)?;
    Ok(CommandOutcome::Status(crate::status::build(
        store, &change, &schema,
    )))
}

fn run_instructions(
    store: &dyn Store,
    ws: Option<&Workspace>,
    user_dir: Option<&std::path::Path>,
    env: &crate::config::EnvOverrides,
    artifact: Option<&str>,
    change: Option<&str>,
    schema: Option<&str>,
) -> Result<CommandOutcome, CommandError> {
    let change = resolve_change(store, change, SPECIFY_FLAG)?;
    guard_meta(store, &change)?;
    let schema = match schema {
        Some(s) => resolve_schema(ws, user_dir, s)?,
        None => resolve_schema(ws, user_dir, &change.meta.schema_name())?,
    };
    // No-arg default: the first incomplete artifact, or the apply view once
    // every artifact exists (frozen behavior).
    let default_artifact = crate::status::first_incomplete_artifact(store, &change, &schema)
        .unwrap_or_else(|| "apply".to_string());
    let artifact = artifact.unwrap_or(&default_artifact);
    if artifact == "apply" {
        let host = host_workspace(ws);
        let payload = crate::instructions::build_apply(&host, store, env, &change, &schema)?;
        return Ok(CommandOutcome::Instructions(InstructionsOutcome::Apply(payload)));
    }
    let payload = crate::instructions::build_artifact(store, env, &change, &schema, artifact)?
        .ok_or_else(|| artifact_not_found(artifact, &schema))?;
    Ok(CommandOutcome::Instructions(InstructionsOutcome::Artifact(payload)))
}

/// The `instructions` error for an id the schema does not define. The id is only echoed
/// into the message: never resolved as an alias or a path. The list is the schema's
/// artifact ids in status order, then `apply` — once, also when the schema defines an
/// artifact of that name or no artifact at all.
fn artifact_not_found(artifact: &str, schema: &Schema) -> CommandError {
    let ids: Vec<&str> = crate::status::display_order(schema)
        .into_iter()
        .map(|a| a.id.as_str())
        .filter(|id| *id != "apply")
        .collect();
    let usable = if ids.is_empty() { "apply".to_string() } else { format!("{}, or apply", ids.join(", ")) };
    CommandError::new(ErrorCode::NotFound, format!("Artifact '{artifact}' not found in schema. Use {usable}"))
}

fn run_validate(
    store: &dyn Store,
    ctx: &ExecutionContext,
    item: Option<&str>,
    all: bool,
    changes_flag: bool,
    specs_flag: bool,
    strict: bool,
) -> Result<CommandOutcome, CommandError> {
    // 目標集由 validate 的單一旗標語意解出（design D4），remote 分流讀同一支；
    // --specs 與 item 同傳在此以參數錯誤拒絕。
    let targets = crate::validate::validate_targets(item, all, changes_flag, specs_flag)
        .map_err(|m| CommandError::new(ErrorCode::InvalidArgv, m))?;
    if !targets.changes {
        return Ok(CommandOutcome::Validate(ValidateOutcome {
            results: crate::validate::validate_specs(store, strict),
        }));
    }
    // The fail-closed gate covers the single-change target paths only — a
    // multi-change sweep must not die on one corrupt item (mirrors list).
    let mut changes = if let Some(item) = item {
        let c = crate::model::find_change(store, item).ok_or_else(|| {
            CommandError::new(ErrorCode::NotFound, format!("Change '{item}' not found."))
        })?;
        guard_meta(store, &c)?;
        vec![c]
    } else if all || changes_flag {
        crate::model::list_changes(store)
    } else {
        // No item: exactly one change validates alone; zero or several fall
        // back to validating everything (frozen behavior).
        match resolve_change(store, None, SPECIFY_FLAG) {
            Ok(c) => {
                guard_meta(store, &c)?;
                vec![c]
            }
            Err(_) => crate::model::list_changes(store),
        }
    };
    // Multi-change runs are ordered newest-modified first (frozen ordering).
    crate::listing::sort_changes(store, &mut changes, "modified");
    // Each change validates against its own schema; an unresolvable one
    // still validates (as spec-driven).
    let mut results: Vec<crate::validate::ValidationResult> = changes
        .iter()
        .map(|c| {
            let schema = crate::validate::change_schema(
                ctx.workspace.as_ref(),
                ctx.user_config_dir.as_deref(),
                c,
            );
            crate::validate::validate_change(store, c, &schema, strict)
        })
        .collect();
    if targets.specs {
        results.extend(crate::validate::validate_specs(store, strict));
    }
    Ok(CommandOutcome::Validate(ValidateOutcome { results }))
}

fn run_analyze(store: &dyn Store, change: Option<&str>) -> Result<CommandOutcome, CommandError> {
    let change = resolve_change(store, change, SPECIFY_POSITIONAL)?;
    guard_meta(store, &change)?;
    // The analyzer is schema-agnostic and never resolves the change's schema.
    let schema = crate::schema::spec_driven();
    Ok(CommandOutcome::Analyze(crate::analyzer::analyze(
        store, &change, &schema,
    )))
}

fn run_trace(store: &dyn Store, capability: &str) -> Result<CommandOutcome, CommandError> {
    Ok(CommandOutcome::Trace(
        crate::trace::run(store, capability).map_err(classify)?,
    ))
}

/// Resolve and meta-guard a change for the drift verb, which runs outside
/// `execute`, in speclink-checkout (Host collects the workspace facts, the
/// Engine computes each side, the merger assembles the report). Uses the same
/// positional resolution and fail-closed meta guard the engine query verbs do,
/// so drift's not-found / ambiguous / corrupt-meta behaviour is unchanged.
pub fn resolve_guarded_change(
    store: &dyn Store,
    change: Option<&str>,
) -> Result<Change, CommandError> {
    let change = resolve_change(store, change, SPECIFY_POSITIONAL)?;
    guard_meta(store, &change)?;
    Ok(change)
}

/// Artifact id → change-relative path (the `artifact cat` vocabulary).
fn artifact_rel_path(artifact: &str) -> Result<String, CommandError> {
    match artifact {
        "proposal" => Ok("proposal.md".to_string()),
        "design" => Ok("design.md".to_string()),
        "tasks" => Ok("tasks.md".to_string()),
        _ => match artifact.strip_prefix("specs/") {
            Some(cap) if !cap.is_empty() && !cap.contains('/') => {
                Ok(format!("specs/{cap}/spec.md"))
            }
            _ => Err(CommandError::new(
                ErrorCode::InvalidArgv,
                format!(
                    "Unknown artifact '{artifact}'. Use proposal, design, tasks, or specs/<capability>"
                ),
            )),
        },
    }
}

fn run_artifact_cat(
    store: &dyn Store,
    artifact: &str,
    change: Option<&str>,
) -> Result<CommandOutcome, CommandError> {
    let missing = |change: &str| {
        CommandError::new(ErrorCode::NotFound, format!("artifact '{artifact}' not found for change '{change}'"))
    };
    // A named change is looked up the way `evidence show` does it: the active
    // one, else its archive.
    let change = match change.map(|name| (name, crate::model::locate_change(store, name))) {
        Some((_, Some(crate::model::Located::Active(change)))) => change,
        Some((name, Some(crate::model::Located::Archived(dated)))) => {
            let rel = artifact_rel_path(artifact)?;
            let content = store.read_archived_artifact(&dated, &rel).ok_or_else(|| missing(name))?;
            return Ok(CommandOutcome::ArtifactCat(ArtifactCatOutcome { content, archived_as: Some(dated) }));
        }
        Some((name, None)) => {
            return Err(CommandError::new(ErrorCode::NotFound, format!("Change '{name}' not found.")));
        }
        None => resolve_change(store, None, SPECIFY_FLAG)?,
    };
    guard_meta(store, &change)?;
    let rel = artifact_rel_path(artifact)?;
    match store.read_artifact(&change.name, &rel) {
        Some(content) => Ok(CommandOutcome::ArtifactCat(ArtifactCatOutcome { content, archived_as: None })),
        None => Err(missing(&change.name)),
    }
}

fn run_language_show(store: &dyn Store) -> Result<CommandOutcome, CommandError> {
    match store.read_language() {
        Some(content) => Ok(CommandOutcome::Language(content)),
        None => Err(CommandError::new(
            ErrorCode::NotFound,
            "this project has no LANGUAGE document (shared vocabulary)",
        )),
    }
}

/// `language replace`: write the whole LANGUAGE document.
///
/// Sharp-edges audit (language-replace-and-discuss-restore 6.1):
/// - The text reaches the store and nothing else. A hook sees its size
///   ([`Command::LanguageReplace`] serializes `bytes`), and the event has no
///   payload: a vocabulary is the project's own data, and an event goes to
///   every subscriber.
/// - Empty and whitespace-only content is refused before the store is asked
///   anything, so a caller that forgot its stdin cannot blank the document.
///   The text is otherwise free Markdown and lands as given.
/// - The engine sets no size limit. On the wire the body of `PUT /language`
///   is under the server's limit for every request body; a host that embeds
///   the engine limits what it hands to `dispatch`, as for an artifact.
/// - The write is whole and has no merge: two writers that read the same
///   document overwrite each other unless the store refuses the older one.
///   A store port write names the version it read; the route is editor-only
///   and is not a policy key.
fn run_language_replace(store: &dyn Store, content: &str) -> Result<CommandOutcome, CommandError> {
    if content.trim().is_empty() {
        return Err(CommandError::new(
            ErrorCode::InvalidArgv,
            "the LANGUAGE document content is empty — give the whole document on stdin",
        ));
    }
    let created = store.read_language().is_none();
    store.write_language(content).map_err(classify)?;
    Ok(CommandOutcome::LanguageReplace(LanguageReplaceOutcome { created }))
}

/// `discuss restore`: the newest archived record of the slug goes back to the
/// live set.
///
/// Sharp-edges audit (language-replace-and-discuss-restore 6.1):
/// - The slug is checked to be one name before any read ([`crate::discuss::restore`]),
///   so it cannot point at another location; a store finds the archived record
///   by matching stored names against the slug, never by joining it into a path
///   or a key of the archive.
/// - A live record of the slug refuses the restore: nothing is overwritten.
/// - The move is atomic in every store: one rename on the file system, one
///   commit of a put and a delete on a store port — the live key expected
///   absent, the archived key at the version read — and the worktree overlay
///   hands it to the main copy. It never leaves two records or none.
/// - There is no parameter to pick a record: the newest one is the one a slug
///   read shows, so the caller restores what `discuss show` displayed.
/// - The content is not changed, `hold` included: a record that meets the
///   auto-archive rule again is archived again by the next closing step.
/// - On the wire the route is editor-only, like every write.
fn run_discuss_restore(store: &dyn Store, slug: String) -> Result<CommandOutcome, CommandError> {
    let restored = crate::discuss::restore(store, &slug).map_err(coded_refusal)?;
    match restored {
        Some(restored_from) => Ok(CommandOutcome::DiscussRestore(DiscussRestoreOutcome { slug, restored_from })),
        None => Err(CommandError::new(
            ErrorCode::NotFound,
            format!("discussion '{slug}' has no archived record to restore"),
        )),
    }
}

/// The error of a verb whose refusals are part of its contract (`discuss
/// restore`, `discuss set-cut`): a [`crate::discuss::WriteRefusal`] carries the
/// code of its kind, not the plain `error` the other discussion writes file it
/// under.
fn coded_refusal(e: anyhow::Error) -> CommandError {
    let code = e.downcast_ref::<crate::discuss::WriteRefusal>().map_or(ErrorCode::Error, |r| r.kind.code());
    CommandError { code, message: e.to_string(), source: Some(e) }
}

/// `discuss set-cut`: the change names of one cut of the conclusion.
///
/// Sharp-edges audit (discuss-set-cut 6.1):
/// - A name is written only when it passes the change-name check (kebab-case),
///   so it cannot carry a backtick, `**` or a line break: the rewritten line
///   keeps its structure.
/// - `<cut>` is only matched against the cut numbers; the record gets the
///   number as the conclusion writes it, never the caller's text.
/// - The slug is checked to be one name before any read, so it cannot point at
///   another key.
/// - The rewrite touches only the line the cut parser reports, and only when
///   the record has that line once; a rewrite that would not parse back to the
///   same cut with the new names is refused ([`crate::discuss::cuts::set_cut_names`]).
/// - The length of the list and of each name is bounded by the request body
///   limit on the wire, and by the argument list locally.
/// - On the wire the route is editor-only and checks the revision precondition,
///   like every discussion write.
/// - No change's metadata is written, so no change is flagged for re-ingest.
fn run_discuss_set_cut(
    store: &dyn Store,
    slug: &str,
    cut: &str,
    changes: &[String],
) -> Result<CommandOutcome, CommandError> {
    crate::discuss::set_cut(store, slug, cut, changes).map(CommandOutcome::DiscussSetCut).map_err(coded_refusal)
}

fn run_discuss_show(store: &dyn Store, slug: &str) -> Result<CommandOutcome, CommandError> {
    let (info, content) = crate::discuss::show(store, slug).ok_or_else(|| {
        CommandError::new(ErrorCode::NotFound, format!("discussion '{slug}' not found"))
    })?;
    Ok(CommandOutcome::DiscussShow(DiscussShowOutcome { info: Some(info), content }))
}

fn run_new_change(
    store: &dyn Store,
    creator: crate::newcmd::Creator<'_>,
    name: String,
    description: Option<String>,
    schema: Option<String>,
    agent: Option<String>,
    from_discussion: Option<String>,
    last: bool,
    fields: &crate::fields::Fields,
) -> Result<CommandOutcome, CommandError> {
    // Default schema comes from openspec/config.yaml; the name is NOT validated
    // here (downstream commands fail on resolution).
    let schema = match schema {
        Some(s) => s,
        None => crate::config::WorkflowConfig::from_store(store)?
            .schema_name(),
    };
    let mut linked = None;
    if let Some(slug) = from_discussion.as_deref() {
        if crate::discuss::info(store, slug).is_none() {
            return Err(CommandError::new(
                ErrorCode::NotFound,
                format!("discussion '{slug}' not found — run `speclink discuss new` first"),
            ));
        }
        // The discussion-side link is computed before the change lands (same order as
        // `discuss::promote`): a record that cannot take it fails with nothing written.
        linked = crate::discuss::promoted_text(store, slug, &name, last).map_err(classify)?;
    }
    let dir = crate::newcmd::new_change(
        store,
        &name,
        description.as_deref(),
        &schema,
        agent.as_deref(),
        from_discussion.as_deref(),
        creator,
        fields,
    )
    .map_err(classify)?;
    // A change born of a discussion marks that discussion promoted — both
    // entry points already did this inline; it is part of the verb's meaning.
    let mut promoted_discussion = None;
    if let (Some(slug), Some(out)) = (from_discussion, linked) {
        store.write_live_discussion(&slug, &out).map_err(classify)?;
        promoted_discussion = Some(slug);
    }
    Ok(CommandOutcome::NewChange(NewChangeOutcome { name, dir, schema, promoted_discussion }))
}

fn run_new_artifact(
    store: &dyn Store,
    ws: Option<&Workspace>,
    user_dir: Option<&std::path::Path>,
    kind: &str,
    capability: Option<&str>,
    change: Option<&str>,
    content: Option<&str>,
    force: bool,
    new_capability: bool,
) -> Result<CommandOutcome, CommandError> {
    let type_ok = ["proposal", "design", "tasks", "spec"].contains(&kind);
    let type_err = || {
        CommandError::new(
            ErrorCode::InvalidArgv,
            format!("Unknown artifact type '{kind}'. Valid types: proposal, design, tasks, spec"),
        )
    };
    // Frozen order: with an explicit --change, validate the type before
    // existence; when auto-detecting, resolve the change first (so "No active
    // changes" wins over a bad type). Change-not-found here has NO trailing period.
    let change = match change {
        Some(name) => {
            if !type_ok {
                return Err(type_err());
            }
            crate::model::find_change(store, name).ok_or_else(|| {
                CommandError::new(ErrorCode::NotFound, format!("Change '{name}' not found"))
            })?
        }
        None => {
            let c = resolve_change(store, None, SPECIFY_FLAG)?;
            if !type_ok {
                return Err(type_err());
            }
            c
        }
    };
    // Best-effort schema resolution: an unresolvable/broken schema still
    // creates the artifact (no template → empty file) — frozen behavior.
    let schema = crate::schema::resolve_with(ws, user_dir, &change.meta.schema_name()).and_then(Result::ok);
    let had_content = content.is_some();
    let (artifact_id, path) =
        crate::newcmd::new_artifact(store, &change, schema.as_ref(), kind, capability, content, force, new_capability)
            .map_err(classify)?;
    Ok(CommandOutcome::NewArtifact(NewArtifactOutcome {
        artifact: artifact_id,
        change: change.name,
        path,
        had_content,
    }))
}

/// Which way a task checkbox flips.
enum TaskFlip {
    /// Completion, carrying the Host-resolved touched-file candidates (`None`
    /// = probe the local workspace instead) and the commit they were observed
    /// on (absent when the sender did not report one).
    Done {
        touched_files: Option<Vec<String>>,
        head_commit: Option<String>,
    },
    Undone,
}

fn run_task_flip(
    store: &dyn Store,
    ws: Option<&Workspace>,
    ctx: &ExecutionContext,
    task_id: &str,
    change: Option<&str>,
    flip: TaskFlip,
) -> Result<CommandOutcome, CommandError> {
    // `task done`/`task undone` do not require the change to exist — they go
    // straight to tasks.md, and its existence is checked BEFORE the id
    // (frozen order).
    let change_name = match change {
        Some(name) => name.to_string(),
        None => resolve_change(store, None, SPECIFY_FLAG)?.name,
    };
    if !store.artifact_exists(&change_name, "tasks.md") {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("tasks.md not found for change '{change_name}'"),
        ));
    }
    // A path that leads to some other folder with a tasks.md (an archived
    // change, a neighbour of the project) is no change.
    crate::model::ensure_change_name(&change_name).map_err(classify)?;
    // Closed dual value domain: pure digits → ordinal (frozen behavior),
    // tsk_ prefix → stable-ID lookup, anything else refuses.
    let addr = if task_id.starts_with("tsk_") {
        crate::tasks::TaskAddr::Stable(task_id.to_string())
    } else {
        let id: usize = task_id.parse().map_err(|_| {
            CommandError::new(
                ErrorCode::InvalidArgv,
                format!("Invalid task ID '{task_id}': must be a number or a tsk_-prefixed stable ID"),
            )
        })?;
        if id < 1 {
            return Err(CommandError::new(ErrorCode::InvalidArgv, "Task ID must be >= 1"));
        }
        crate::tasks::TaskAddr::Ordinal(id)
    };
    let host = host_workspace(ws);
    let outcome_of = |description, already, ordinal, stable_id, touched_files| TaskFlipOutcome {
        change: change_name.clone(),
        task_id: ordinal,
        task_id_arg: task_id.to_string(),
        description,
        already,
        stable_id,
        touched_files,
    };
    Ok(match flip {
        TaskFlip::Done { touched_files, head_commit } => {
            let candidates = match &touched_files {
                Some(files) => crate::tasks::TouchedCandidates::Injected {
                    files,
                    head_commit: head_commit.as_deref(),
                },
                None => crate::tasks::TouchedCandidates::ProbeWorkspace(&host),
            };
            let o = crate::tasks::complete(
                store,
                &change_name,
                &addr,
                &crate::tasks::CompleteAttribution {
                    identity: ctx.actor.as_deref(),
                    agent: None,
                    repo: ctx.repo.as_deref(),
                },
                candidates,
            )
            .map_err(classify)?;
            CommandOutcome::TaskDone(outcome_of(
                o.description,
                o.already,
                o.ordinal,
                o.stable_id,
                o.touched_files,
            ))
        }
        TaskFlip::Undone => {
            let o = crate::tasks::uncomplete(store, &change_name, &addr).map_err(classify)?;
            CommandOutcome::TaskUndone(outcome_of(
                o.description,
                o.already,
                o.ordinal,
                o.stable_id,
                Vec::new(),
            ))
        }
    })
}

fn run_task_move(
    store: &dyn Store,
    change: &str,
    from: usize,
    to: usize,
    before: Option<bool>,
) -> Result<CommandOutcome, CommandError> {
    // tasks.md 的存在先於索引檢查（與 task done/undone 同序）。
    if !store.artifact_exists(change, "tasks.md") {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("tasks.md not found for change '{change}'"),
        ));
    }
    let o = crate::tasks::move_task(store, change, from, to, before).map_err(classify)?;
    Ok(CommandOutcome::TaskMove(TaskMoveOutcome {
        change: change.to_string(),
        description: o.description,
    }))
}

/// The frozen refusal of `claim` and `claim --release` on a store with nobody to
/// coordinate with. The CLI prints the same text before it reaches a command.
pub const CLAIM_NEEDS_REMOTE_STORE: &str = "claim requires a remote store — this project uses the local fs store";

// The claim stamp's metadata keys: `claim` writes them, `claim --release`
// removes every one in `CLAIM_KEYS`. A key added to the stamp goes in both.
const CLAIMED_AT: &str = "claimed_at";
const CLAIMED_BY: &str = "claimed_by";
const CLAIMED_BY_ID: &str = "claimed_by_id";
const CLAIM_KEYS: [&str; 3] = [CLAIMED_AT, CLAIMED_BY, CLAIMED_BY_ID];

/// What `claim` and `claim --release` check before they touch the stamp. The
/// fail-closed gate comes first: a change whose metadata is corrupt must name
/// the broken file, not the missing remote store.
fn claim_gate(store: &dyn Store, name: &str) -> Result<(), CommandError> {
    if let Some(change) = crate::model::find_change(store, name) {
        guard_meta(store, &change)?;
    }
    if !store.supports_ownership() {
        return Err(CommandError::new(ErrorCode::Error, CLAIM_NEEDS_REMOTE_STORE));
    }
    Ok(())
}

/// `claim` — ownership adjudication, split on what the backend can do (design
/// D2). A plain fs store has nobody to coordinate with and refuses with the
/// frozen text; a team-mode store stamps `claimed_at` / `claimed_by` into the
/// change metadata through [`crate::model::edit_meta`], like the started stamp.
fn run_claim(
    store: &dyn Store,
    actor: Option<&str>,
    actor_id: Option<&str>,
    name: &str,
) -> Result<CommandOutcome, CommandError> {
    claim_gate(store, name)?;
    let meta_file = store.change_meta_display(name);
    let claimed = crate::model::edit_meta(store, name, |m| {
        // An owner is the whole point of the verb: with nobody to record, a
        // stamp would make the change unclaimable while naming no one to
        // coordinate with. Judged inside the closure so an unknown change still
        // reads as not-found before the missing identity is reported.
        let Some(actor) = actor else {
            return Err(Refusal(format!(
                "cannot claim '{name}': no identity to record as its owner"
            ))
            .into());
        };
        // The stamp is a pair: both fields are written together, so both are
        // judged together. A meta carrying `claimed_at` alone is inconsistent —
        // writing the pair again would leave a duplicate key and make the change
        // permanently unparseable, so the half stamp refuses instead.
        // `claimed_by` is written through `yaml_scalar`, so read it back through
        // its inverse before comparing — a quoted holder is still the same person.
        let holder = m.get(CLAIMED_BY).map(crate::util::yaml_unscalar);
        // With an identifier on both sides, the identifier alone decides who
        // holds the change: one name can belong to two people, and one person
        // can change their name. Without one on either side, the name decides.
        let holder_id = m.get(CLAIMED_BY_ID).map(crate::util::yaml_unscalar);
        let same_owner = |holder: &str| match (actor_id, holder_id.as_deref()) {
            (Some(id), Some(holder_id)) => id == holder_id,
            _ => holder == actor,
        };
        match (holder, m.get(CLAIMED_AT)) {
            // The holder as recorded stays the owner's name.
            (Some(holder), _) if same_owner(&holder) => return Ok(Some(holder)),
            (Some(holder), _) => {
                return Err(Refusal(format!(
                    "change '{name}' is already claimed by {holder} — coordinate with them, or ask them to release it"
                ))
                .into())
            }
            (None, Some(_)) => {
                return Err(Refusal(format!(
                    "cannot claim '{name}': its metadata carries claimed_at with no claimed_by — restore or remove that line in {meta_file}"
                ))
                .into())
            }
            (None, None) => {}
        }
        m.set(CLAIMED_AT, &crate::util::now_rfc3339())?;
        m.set(CLAIMED_BY, &crate::util::yaml_scalar(actor))?;
        if let Some(id) = actor_id {
            m.set(CLAIMED_BY_ID, &crate::util::yaml_roundtrip_scalar(id))?;
        }
        Ok(None)
    })
    .map_err(classify)?;
    // `None` inside: this call stamped the claim; `Some(holder)`: it was
    // already this owner's.
    let Some(already) = claimed else {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Change '{name}' not found."),
        ));
    };
    Ok(CommandOutcome::Claim(ClaimOutcome {
        name: name.to_string(),
        claimed: already.is_none(),
        claimed_by: already.or_else(|| actor.map(str::to_string)),
    }))
}

/// `claim --release` — removes the claim stamp `claim` wrote, behind the same
/// gate as [`run_claim`]. One `edit_meta` call drops every claim field that
/// is present, so the stamp goes whole or not at all. Nobody is asked who they
/// are: the engine does not restrict who may release (a host refuses the
/// command in its hook when it wants a rule).
fn run_claim_release(store: &dyn Store, name: &str) -> Result<CommandOutcome, CommandError> {
    claim_gate(store, name)?;
    let meta_file = store.change_meta_display(name);
    let edited = crate::model::edit_meta(store, name, |m| {
        // A hand edit can leave a claim entry the line surgery cannot remove
        // whole: a key it does not see (`claimed_by :`, a quoted key) would
        // read as "not claimed" while `show` names a holder, and a value that
        // runs on over indented lines would leave those lines behind. Blank
        // lines and comments after the key are not its value.
        let lines_of = |text: String| text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).count();
        for key in CLAIM_KEYS {
            if m.has_unseen(key) || m.yaml_extent(key).map(lines_of) != m.raw(key).map(lines_of) {
                return Err(Refusal(format!(
                    "cannot release the claim on '{name}': its metadata has a `{key}` entry this command cannot remove — make it a plain `{key}: <value>` line in {meta_file}"
                ))
                .into());
            }
        }
        // `claimed_by` is written through `yaml_scalar`: read it back through
        // its inverse so the caller sees the holder's plain name. An empty
        // value names nobody, as the parsed metadata reads it.
        let previous_holder =
            m.get(CLAIMED_BY).map(crate::util::yaml_unscalar).filter(|holder| !holder.is_empty());
        // A half stamp (`claimed_at` alone) counts as claimed: removing it is
        // what makes the change claimable again.
        let released = CLAIM_KEYS.iter().any(|key| m.count(key) > 0);
        for key in CLAIM_KEYS {
            m.remove(key);
        }
        Ok((released, previous_holder))
    })
    .map_err(classify)?;
    let Some((released, previous_holder)) = edited else {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Change '{name}' not found."),
        ));
    };
    Ok(CommandOutcome::ClaimRelease(ClaimReleaseOutcome {
        name: name.to_string(),
        released,
        previous_holder,
    }))
}

fn run_in_progress_add(
    store: &dyn Store,
    actor: Option<&str>,
    name: &str,
    branch: Option<&str>,
) -> Result<CommandOutcome, CommandError> {
    let stamped = crate::inprogress::add(store, name, actor, None, branch).map_err(classify)?;
    Ok(CommandOutcome::InProgressAdd(InProgressOutcome {
        name: name.to_string(),
        stamped,
    }))
}

fn run_in_progress_remove(
    store: &dyn Store,
    name: &str,
) -> Result<CommandOutcome, CommandError> {
    // Loud not-found before the flow (the engine errors too — this classifies
    // it under the stable code the entry points key on).
    if crate::model::find_change(store, name).is_none() {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Change '{name}' not found."),
        ));
    }
    let removed = crate::inprogress::remove(store, name).map_err(classify)?;
    Ok(CommandOutcome::InProgressRemove(InProgressRemoveOutcome {
        name: name.to_string(),
        removed,
    }))
}

fn run_change_depends(
    store: &dyn Store,
    name: &str,
    on: &[String],
    remove: bool,
) -> Result<CommandOutcome, CommandError> {
    // Loud not-found under the stable code before the flow; every other guard
    // is a typed Refusal inside the flow, a corrupt meta its MetaError.
    if crate::model::find_change(store, name).is_none() {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Change '{name}' not found."),
        ));
    }
    let write = crate::plan::set_depends(store, name, on, remove).map_err(classify)?;
    Ok(CommandOutcome::ChangeDepends(DependsOutcome {
        change: name.to_string(),
        depends_on: write.depends_on,
        changed: write.changed,
    }))
}

fn run_change_schema(
    store: &dyn Store,
    ws: Option<&Workspace>,
    user_dir: Option<&std::path::Path>,
    name: &str,
    schema: &str,
) -> Result<CommandOutcome, CommandError> {
    // The flow types every outcome itself: not-found by an exact roster match
    // (a directory probe passes `C` for `c` on a case-insensitive fs), each
    // guard a Refusal. A host without a workspace (the server) resolves
    // built-ins only (design D2).
    let resolve = |n: &str| crate::schema::resolve_with(ws, user_dir, n);
    let write = crate::lifecycle::change_schema::set_schema(store, name, schema, &resolve)
        .map_err(classify)?;
    Ok(CommandOutcome::ChangeSchema(SchemaOutcome {
        change: name.to_string(),
        schema: write.schema,
        previous: write.previous,
        changed: write.changed,
        verify_stamp_cleared: write.verify_stamp_cleared,
    }))
}

fn run_archive(
    store: &dyn Store,
    ws: Option<&Workspace>,
    actor: Option<&str>,
    change: Option<&str>,
    opts: crate::archive::ArchiveOptions,
) -> Result<CommandOutcome, CommandError> {
    let change = resolve_change(store, change, SPECIFY_FLAG)?;
    // Every archive gate — environment, meta, open tickets, task readiness, stale
    // stamps, name collision, structural validation, merge plan — lives inside
    // `archive()` in one order, and its --mark-tasks-complete pre-write lands
    // after all of them. `guard_meta` is covered too: `require_valid_meta` yields
    // the same MetaError, classified to the same invalid_config.
    let host = host_workspace(ws);
    let outcome = crate::archive::archive(&host, store, &change, &opts, actor).map_err(classify)?;
    Ok(CommandOutcome::Archive(outcome))
}

fn run_discard(
    store: &dyn Store,
    ws: Option<&Workspace>,
    change: &str,
    force: bool,
) -> Result<CommandOutcome, CommandError> {
    if crate::model::find_change(store, change).is_none() {
        return Err(CommandError::new(
            ErrorCode::NotFound,
            format!("Change '{change}' not found."),
        ));
    }
    let host = host_workspace(ws);
    let outcome = crate::discard::discard(&host, store, change, force).map_err(classify)?;
    Ok(CommandOutcome::Discard(outcome))
}

fn run_discuss_new(
    store: &dyn Store,
    creator: crate::newcmd::Creator<'_>,
    topic: &str,
    slug: Option<&str>,
    kind: Option<&str>,
    fields: &crate::fields::Fields,
) -> Result<CommandOutcome, CommandError> {
    let info = crate::discuss::new_discussion(store, topic, slug, creator, kind, fields).map_err(classify)?;
    Ok(CommandOutcome::DiscussNew(info))
}

#[cfg(test)]
mod tests;
