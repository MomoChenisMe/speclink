//! The instructions verb: artifact guidance and the apply payload.
//!
//! `--skill` is not here: it gives skill text built into the CLI and reads no
//! specs, so the entry points answer it before they run a verb.

use anyhow::{bail, Result};
use speclink_core as core;
use speclink_protocol::query as protocol_query;
use speclink_remote::client::ContextSnapshotOutcome;

use crate::facts::{plain_command, Run};
use crate::remote::RemoteRun;
use speclink_verbs::families::instructions::InstructionsArgs;
use speclink_verbs::render::instructions as render;

pub(super) fn instructions(run: &Run, a: &InstructionsArgs) -> Result<()> {
    let store = run.store();
    if run.notice_if_no_changes(&store, a.change.as_deref()) {
        return Ok(());
    }
    let instr: core::command::InstructionsOutcome = run.execute(&store, plain_command(a)?)?;
    run.emit(render::instructions(&instr, run.options(a.json)));
    Ok(())
}
fn to_apply_instructions(
    p: protocol_query::ApplyInstructions,
) -> core::instructions::ApplyInstructions {
    core::instructions::ApplyInstructions {
        change_name: p.change_name,
        change_dir: p.change_dir,
        schema_name: p.schema_name,
        context_files: p.context_files,
        progress: core::instructions::Progress {
            total: p.progress.total,
            complete: p.progress.complete,
            remaining: p.progress.remaining,
            code_total: p.progress.code_total,
            code_complete: p.progress.code_complete,
            code_remaining: p.progress.code_remaining,
        },
        tasks: p
            .tasks
            .into_iter()
            .map(|t| core::instructions::TaskJson {
                id: t.id,
                description: t.description,
                done: t.done,
                manual: t.manual,
            })
            .collect(),
        state: p.state,
        missing_artifacts: p.missing_artifacts,
        locale: p.locale,
        tdd: p.tdd,
        audit: p.audit,
        instruction: p.instruction,
        // Not on the wire: the Server cannot see the checkout's files. The
        // verb makes the check here (`remote_preflight`).
        preflight: None,
    }
}
fn to_artifact_instructions(
    p: protocol_query::ArtifactInstructions,
) -> core::instructions::ArtifactInstructions {
    core::instructions::ArtifactInstructions {
        change_name: p.change_name,
        artifact_id: p.artifact_id,
        schema_name: p.schema_name,
        change_dir: p.change_dir,
        output_path: p.output_path,
        description: p.description,
        instruction: p.instruction,
        context: p.context,
        rules: p.rules,
        locale: p.locale,
        template: p.template,
        dependencies: p
            .dependencies
            .into_iter()
            .map(|d| core::instructions::Dependency {
                id: d.id,
                done: d.done,
                path: d.path,
                description: d.description,
            })
            .collect(),
        unlocks: p.unlocks,
    }
}
/// Snapshot source for the projection materializer: one consistent snapshot
/// already fetched from the Context API. Flow narrowing is the materializer's
/// job (design 決策三), so the provider returns the fetched snapshot verbatim —
/// the provider seam keeps the Context API call out of the materializer.
struct VerbContextProvider {
    snapshot: speclink_protocol::context::ContextSnapshot,
}
impl speclink_host::projection::SnapshotProvider for VerbContextProvider {
    fn snapshot(
        &self,
        _request: &speclink_protocol::context::ContextSnapshotRequest,
    ) -> Result<speclink_protocol::context::ContextSnapshot> {
        Ok(self.snapshot.clone())
    }
}
/// The remote verb flow's projection refresh: fetch one consistent Context API
/// snapshot for this change's apply flow, then materialize it and point
/// contextFiles into the projection. The manifest's current snapshot id travels
/// as `If-None-Match`, so an unchanged scope returns 304 and the rewrite is
/// skipped (免重寫). That id is the whole scope's, so it travels only when the
/// projection was made for this change: another change's stays as it is on a
/// 304, and the context files would name files that are not there. Projection
/// trouble is a loud warning, never a verb failure — the instructions payload
/// is intact either way, and a failed fetch marks the existing projection
/// stale rather than serving it silently.
///
/// Gives the change's proposal as this sync got it (empty when the change has
/// none), or `None` when the Server gave no snapshot.
fn point_context_files_at_projection(
    run: &RemoteRun,
    name: &str,
    context_files: &mut std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let request = speclink_protocol::context::ContextSnapshotRequest {
        change: Some(name.to_string()),
        flow: Some("apply".to_string()),
    };
    let known = speclink_host::projection::holds_change(run.ws(), name)
        .then(|| speclink_host::projection::current_snapshot_id(run.ws()))
        .flatten();
    let rel = format!("changes/{name}/proposal.md");
    let proposal = match run.client().context_snapshot(&request, known.as_deref()) {
        // Unchanged since the projection's snapshot id: leave it untouched.
        Ok(ContextSnapshotOutcome::Unchanged) => Some(core::util::read_opt(&mirror_of(run).join(&rel))),
        Ok(ContextSnapshotOutcome::Fresh(snapshot)) => {
            // Read before the files are written: a checkout that cannot be
            // written to still has the check right.
            let sent = snapshot.documents.iter().find(|d| d.path.split_once('/').is_some_and(|(_, path)| path == rel));
            let proposal = sent.map(|d| d.content.clone());
            let provider = VerbContextProvider { snapshot };
            match speclink_host::projection::materialize(run.ws(), &provider, &request) {
                Ok(out) => {
                    for w in &out.warnings {
                        run.warn(format!("speclink: warning: {w}"));
                    }
                }
                Err(e) => run.warn(format!("speclink: warning: context projection not refreshed: {e:#}")),
            }
            Some(proposal)
        }
        Err(e) => {
            run.warn(format!("speclink: warning: context projection not refreshed: {e}"));
            // Keep the existing projection but flag it stale. No projection yet
            // is a no-op (mark_stale bails, which we ignore).
            let _ = speclink_host::projection::mark_stale(run.ws());
            None
        }
    };
    core::instructions::project_context_files(context_files, &mirror_of(run), name);
    proposal.map(Option::unwrap_or_default)
}
/// The spec folder's mirror inside the projection.
fn mirror_of(run: &RemoteRun) -> std::path::PathBuf {
    speclink_host::projection::projection_dir(run.ws()).join(speclink_host::projection::mirror_root(run.ws()))
}
/// The check before the first task, on this checkout's files. `synced` is the
/// proposal the sync got; without one it is asked for on its own, because a
/// check of nothing would say that no file is missing.
fn remote_preflight(run: &RemoteRun, name: &str, synced: Option<String>) -> Result<core::preflight::Preflight> {
    let created = run.client().get_change(name)?.created;
    let proposal = match synced {
        Some(proposal) => proposal,
        None => match run.client().get_artifact(name, "proposal") {
            Ok(artifact) => artifact.content,
            Err(e) if e.status == Some(404) => String::new(),
            Err(e) => return Err(e.into()),
        },
    };
    let root = &run.ws().root;
    Ok(core::preflight::Preflight::check(&proposal, created.as_deref(), |path| {
        !is_on_another_machine(path) && root.join(path).exists()
    }))
}
/// Whether `path` names a place on the network: `//host/share/file`, with
/// either separator. Everyone who can edit the change on the Server can write
/// one into its proposal, and on Windows only looking for it signs in to that
/// host. Such a file is not in the checkout, so it counts as missing.
fn is_on_another_machine(path: &str) -> bool {
    let mut start = path.chars();
    let separator = |c: Option<char>| matches!(c, Some('/' | '\\'));
    separator(start.next()) && separator(start.next())
}
pub(super) fn remote_instructions(run: &RemoteRun, a: &InstructionsArgs) -> Result<()> {
    if a.schema.is_some() {
        bail!("--schema is not supported in remote mode — the server's workflow config decides the schema");
    }
    let Some(name) =
        run.resolve_change(a.change.as_deref(), "Use --change to specify one:")?
    else {
        return Ok(());
    };
    // No-arg default mirrors fs mode: the first incomplete artifact (the
    // server's artifact list is already in display order), else "apply".
    let artifact = match a.artifact.as_deref() {
        Some(s) => s.to_string(),
        None => run
            .client()
            .get_change(&name)?
            .artifacts
            .iter()
            .find(|x| x.status != "done")
            .map(|x| x.id.clone())
            .unwrap_or_else(|| "apply".to_string()),
    };
    // Both payloads take the fs arm's outcome shape and go through the same
    // output function.
    let instr = if artifact == "apply" {
        let mut p = to_apply_instructions(run.client().apply_instructions(&name)?);
        let proposal = point_context_files_at_projection(run, &name, &mut p.context_files);
        if p.state == "ready" {
            p.preflight = Some(remote_preflight(run, &name, proposal)?);
        }
        core::command::InstructionsOutcome::Apply(p)
    } else {
        core::command::InstructionsOutcome::Artifact(to_artifact_instructions(
            run.client().artifact_instructions(&name, &artifact)?,
        ))
    };
    run.emit(render::instructions(&instr, run.options(a.json)));
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::is_on_another_machine;

    #[test]
    fn a_network_path_is_told_from_a_path_in_the_checkout() {
        for path in ["//host/share/x.md", r"\\host\share/x.md", r"/\host/x.md", r"\/host/x.md", r"\\?\UNC\host/x.md"] {
            assert!(is_on_another_machine(path), "{path}");
        }
        for path in ["src/x.md", "./src/x.md", "../other/x.md", "/src/x.md", "src//x.md", "C:/x.md", ""] {
            assert!(!is_on_another_machine(path), "{path}");
        }
    }
}
