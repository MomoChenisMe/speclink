//! `evidence show` — the files each completed task of a change touched.
//!
//! It runs in both modes: the fs arm runs the engine command on the local store; the remote
//! arm reads the same record off the wire and turns it back into the engine's
//! result, so one output function prints both.

use anyhow::Result;
use speclink_core as core;

use crate::facts::{plain_command, Run};
use crate::remote::RemoteRun;
use speclink_verbs::families::evidence::{EvidenceArgs, EvidenceCommands};
use speclink_verbs::render::evidence as render;

pub(super) fn evidence(run: &Run, a: &EvidenceArgs) -> Result<()> {
    let shown: core::command::EvidenceShowOutcome = run.execute(&run.store(), plain_command(a)?)?;
    let EvidenceCommands::Show { json, .. } = a.command;
    run.emit(render::show(&shown, run.options(json)));
    Ok(())
}

/// Remote arm: the server looks the name up with the engine's own rule (an
/// active change, else its archive); its 404 carries the engine's line, which
/// `?` prints exactly as fs mode does. A server from before that lookup is
/// refused by the conversion.
pub(super) fn remote_evidence(run: &RemoteRun, a: &EvidenceArgs) -> Result<()> {
    match &a.command {
        EvidenceCommands::Show { change, json } => {
            let shown = speclink_remote::convert::evidence_show(run.client().change_evidence(change)?)?;
            run.emit(render::show(&shown, run.options(*json)));
        }
    }
    Ok(())
}
