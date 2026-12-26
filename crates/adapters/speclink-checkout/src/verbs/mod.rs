//! How each spec verb runs in the two modes: [`arms`] is the one place that
//! says it, one file per verb family has the programs.
//!
//! A family file carries that family's local arm, remote arm and wire→core
//! conversion. Family files never import each other — anything two families
//! share is in `crate::facts` or `crate::remote`.

mod checks;
mod discuss;
mod documents;
mod evidence;
mod instructions;
mod lifecycle;
mod new;
mod plan;
mod progress;
mod query;
mod station;
mod trace;
mod workflow_config;

use anyhow::Result;
use speclink_core::command::ErrorCode;
use speclink_verbs::{ParsedVerb, SpecVerb};

use crate::facts::{coded, Run};
use crate::remote::RemoteRun;

/// A verb in the two modes. Both fields have to be given, so a verb with one
/// mode missing does not compile.
pub(crate) struct Arms<'v> {
    pub(crate) local: Arm<'v, Run<'v>>,
    pub(crate) remote: Arm<'v, RemoteRun<'v>>,
}

/// What a verb does in one mode.
pub(crate) enum Arm<'v, C> {
    Runs(Box<dyn FnOnce(&C) -> Result<()> + 'v>),
    /// The mode has no such verb: refused with this text, before anything is
    /// read or connected to.
    Refused(&'static str),
}

impl<C> Arm<'_, C> {
    pub(crate) fn run(self, context: &C) -> Result<()> {
        match self {
            Arm::Runs(program) => program(context),
            Arm::Refused(text) => Err(coded(ErrorCode::Error, text)),
        }
    }

    pub(crate) fn refusal(&self) -> Option<&'static str> {
        match self {
            Arm::Runs(_) => None,
            Arm::Refused(text) => Some(text),
        }
    }
}

/// A verb that runs in both modes.
fn both<'v, A: Copy + 'v>(
    a: A,
    local: fn(&Run, A) -> Result<()>,
    remote: fn(&RemoteRun, A) -> Result<()>,
) -> Arms<'v> {
    Arms {
        local: Arm::Runs(Box::new(move |run| local(run, a))),
        remote: Arm::Runs(Box::new(move |run| remote(run, a))),
    }
}

/// The flags that work on a local project only, each with the text it is
/// refused with when the specs are on a Server.
pub(crate) fn refused_flag(verb: &ParsedVerb) -> Option<&'static str> {
    const SCHEMA: &str = "--schema is not supported in remote mode — the server's workflow config decides the schema";
    match verb.spec() {
        SpecVerb::Archive(a) if a.is_bulk() => {
            Some("bulk archive is not supported in remote mode — archive changes one at a time")
        }
        SpecVerb::Status(a) if a.schema.is_some() => Some(SCHEMA),
        SpecVerb::Instructions(a) if a.schema.is_some() => Some(SCHEMA),
        _ => None,
    }
}

/// Every spec verb's two modes. The match has no catch-all: a new verb does
/// not compile until both modes answer for it.
pub(crate) fn arms(verb: &ParsedVerb) -> Arms<'_> {
    match verb.spec() {
        SpecVerb::List(a) => both(a, query::list, query::remote_list),
        SpecVerb::Show(a) => both(a, query::show, query::remote_show),
        SpecVerb::Status(a) => both(a, query::status, query::remote_status),
        SpecVerb::Validate(a) => both(a, checks::validate, checks::remote_validate),
        SpecVerb::Analyze(a) => both(a, checks::analyze, checks::remote_analyze),
        SpecVerb::Drift(a) => both(a, checks::drift, checks::remote_drift),
        SpecVerb::Trace(a) => both(a, trace::trace, trace::remote_trace),
        SpecVerb::Artifact(a) => both(a, documents::artifact, documents::remote_artifact),
        SpecVerb::Language(a) => both(a, documents::language, documents::remote_language),
        SpecVerb::Evidence(a) => both(a, evidence::evidence, evidence::remote_evidence),
        // `--skill` prints text built into the CLI and reads no specs: the
        // entry points answer it before they come here.
        SpecVerb::Instructions(a) => both(a, instructions::instructions, instructions::remote_instructions),
        SpecVerb::Plan(a) => both(a, plan::plan, plan::remote_plan),
        SpecVerb::Change(a) => both(a, plan::change, plan::remote_change),
        SpecVerb::New(a) => both(a, new::new, new::remote_new),
        SpecVerb::Task(a) => both(a, progress::task, progress::remote_task),
        SpecVerb::InProgress(a) => both(a, progress::in_progress, progress::remote_in_progress),
        SpecVerb::Discuss(a) => both(a, discuss::discuss, discuss::remote_discuss),
        SpecVerb::Archive(a) => both(a, lifecycle::archive, lifecycle::remote_archive),
        SpecVerb::Discard(a) => both(a, lifecycle::discard, lifecycle::remote_discard),
        // A claim is about who holds a shared change: a project's own files
        // have nobody to coordinate with.
        SpecVerb::Claim(a) => Arms {
            local: Arm::Refused(speclink_core::command::CLAIM_NEEDS_REMOTE_STORE),
            remote: Arm::Runs(Box::new(move |run| lifecycle::remote_claim(run, a))),
        },
        SpecVerb::Review(a) => match station::review_verb(verb, a) {
            station::ReviewVerb::Ticket(sub) => both(sub, station::ticket, station::remote_ticket),
            station::ReviewVerb::Prepare(request) => both(request, station::prepare, station::remote_prepare),
            station::ReviewVerb::Carry(request) => both(request, station::carry, station::remote_carry),
        },
        SpecVerb::Verify(a) => both(station::verify_verb(verb, a), station::ticket, station::remote_ticket),
        SpecVerb::WorkflowConfig(a) => both(a, workflow_config::workflow_config, workflow_config::remote_workflow_config),
    }
}
