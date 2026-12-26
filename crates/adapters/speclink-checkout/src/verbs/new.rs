//! Creation verbs: `new change` and `new artifact`.
//!
//! Both run in both modes. The `Path:` line is fs-only by design — a server-side path means
//! nothing to a local caller — so the two modes differ there on purpose.

use anyhow::Result;
use speclink_core as core;
use speclink_protocol::command::CreateChangeRequest;

use crate::facts::{coded, engine_command, plain_command, Run};
use crate::remote::RemoteRun;
use core::command::ErrorCode;
use speclink_verbs::families::new::{NewArgs, NewArtifactArgs, NewChangeArgs, NewCommands};
use speclink_verbs::render::new::{self as render, NewArtifact, NewChangeLines};
use speclink_verbs::render::PathLines;
use speclink_verbs::{ToCommand, VerbInputs};

pub(super) fn new(run: &Run, a: &NewArgs) -> Result<()> {
    match &a.command {
        NewCommands::Change(c) => new_change(run, c),
        NewCommands::Artifact(c) => new_artifact(run, c),
    }
}
fn new_change(run: &Run, a: &NewChangeArgs) -> Result<()> {
    let o: core::command::NewChangeOutcome = run.execute(&run.store(), plain_command(a)?)?;
    run.emit(render::change_created(&o, a.from_discussion.as_deref(), PathLines::Printed, run.options(false)));
    Ok(())
}
fn new_artifact(run: &Run, a: &NewArtifactArgs) -> Result<()> {
    let stdin = run.stdin(a.stdin_policy());
    let cmd = engine_command(a.to_command(VerbInputs { stdin, ..Default::default() }))?;
    let o: core::command::NewArtifactOutcome = run.execute(&run.store(), cmd)?;
    run.emit(render::artifact_created(&o, &a.artifact_type, run.options(a.json)));
    Ok(())
}
/// new 的 remote 家族臂：子指令 enum 窮盡 match、無 catch-all。
pub(super) fn remote_new(run: &RemoteRun, a: &NewArgs) -> Result<()> {
    match &a.command {
        NewCommands::Change(c) => remote_new_change(run, c),
        NewCommands::Artifact(c) => remote_new_artifact(run, c),
    }
}
fn remote_new_change(run: &RemoteRun, a: &NewChangeArgs) -> Result<()> {
    // `--field` 只在這裡拆成鍵值；鍵與值的規則由 server 端的引擎檢查。
    let fields = speclink_verbs::families::fields::parse_pairs(&a.field)?;
    let resp = run.client().create_change(CreateChangeRequest {
        name: a.name.clone(),
        schema: a.schema.clone(),
        description: a.description.clone(),
        agent: a.agent.clone(),
        from_discussion: a.from_discussion.clone(),
        last: a.last,
        fields: fields.clone(),
    })?;
    run.warn_if_fields_were_not_kept(&fields);
    // Path 行是明文分歧（design D5）：server 端目錄對本機使用者無意義。
    run.emit(render::new_change(
        &a.name,
        NewChangeLines {
            path: None,
            schema: resp.schema.as_deref().filter(|s| !s.is_empty()),
            from_discussion: a.from_discussion.as_deref(),
        },
        run.options(false),
    ));
    Ok(())
}
/// Map the fs artifact TYPE argument onto the contract's artifact path.
fn remote_artifact_path(artifact_type: &str, capability: Option<&str>) -> Result<(String, &'static str)> {
    match artifact_type {
        "proposal" => Ok(("proposal".to_string(), "proposal")),
        "design" => Ok(("design".to_string(), "design")),
        "tasks" => Ok(("tasks".to_string(), "tasks")),
        "spec" => {
            let cap = capability
                .ok_or_else(|| anyhow::anyhow!("Capability name required for spec artifacts"))?;
            Ok((format!("specs/{cap}"), "specs"))
        }
        other => Err(coded(
            ErrorCode::InvalidArgv,
            format!("Unknown artifact type '{other}'. Valid types: proposal, design, tasks, spec"),
        )),
    }
}
/// The template of `artifact` in the workflow `schema`; empty when this CLI
/// does not know that workflow. The embedded engine renders it: built-in and
/// user workflow definitions are engine-local.
fn template_of(run: &RemoteRun, schema: &str, artifact: &str) -> String {
    match core::schema::resolve_with(None, Some(&run.checkout.user_config_dir), schema) {
        Some(Ok(schema)) => {
            schema.artifact(artifact).and_then(|artifact| artifact.template.clone()).unwrap_or_default()
        }
        _ => String::new(),
    }
}
fn remote_new_artifact(run: &RemoteRun, a: &NewArtifactArgs) -> Result<()> {
    let (artifact_path, schema_artifact_id) =
        remote_artifact_path(&a.artifact_type, a.capability.as_deref())?;
    let given = a.stdin.then(|| run.stdin(a.stdin_policy()).unwrap_or_default());
    let change = run.needed_change(a.change.as_deref())?;
    let content = match given {
        Some(content) => content,
        // The template of the change's own workflow, as in a local project.
        None => match run.client().get_change(&change) {
            Ok(status) => template_of(run, &status.schema_name, schema_artifact_id),
            // The write below says that there is no such change. The Server
            // also answers 404 for a change whose workflow it does not know,
            // and that is what the user has to read.
            Err(e) if e.status == Some(404) && !run.changes("name")?.iter().any(|c| c.name == change) => String::new(),
            Err(e) => return Err(e.into()),
        },
    };
    // --force overwrites: re-read the current version so the write still
    // asserts what it replaces; plain create asserts absence (If-Match: 0).
    let version = if a.force {
        run.client()
            .get_artifact(&change, &artifact_path)
            .map(|got| got.version)
            .unwrap_or(0)
    } else {
        0
    };
    // 規格名稱的把關在 Server 的引擎：沒有帶 --new 就明說沒有宣告新 capability，
    // 名稱沒有收錄時由它拒絕（remote-archive-flags D3）。其他文件沒有這個宣告。
    let new_capability = (a.artifact_type == "spec").then_some(a.new);
    run.client().put_artifact_with_new_capability(&change, &artifact_path, &content, version, new_capability)?;
    run.emit(render::new_artifact(
        &NewArtifact {
            artifact_type: &a.artifact_type,
            change: &change,
            path: &artifact_path,
            validated: a.stdin,
        },
        run.options(a.json),
    ));
    Ok(())
}
