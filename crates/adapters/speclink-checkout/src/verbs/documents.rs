//! Document verbs: `artifact cat`, `language show` and `language replace`.
//!
//! All run in both modes: the fs arm goes through the store, the remote arm reads or
//! writes the same document over the wire, and an artifact id's shape is
//! validated locally either way.

use anyhow::{bail, Result};

use crate::facts::{engine_command, plain_command, Run};
use crate::remote::RemoteRun;
use speclink_core::command::LanguageReplaceOutcome;
use speclink_verbs::families::documents::{
    ArtifactArgs, ArtifactCommands, LanguageArgs, LanguageCommands,
};
use speclink_verbs::render::documents as render;
use speclink_verbs::{ToCommand, VerbInputs};

/// Map a `speclink artifact cat` id onto the store's artifact file path
/// (`specs/<capability>` addresses a delta spec).
fn artifact_rel_path(artifact: &str) -> Result<String> {
    match artifact {
        "proposal" => Ok("proposal.md".to_string()),
        "design" => Ok("design.md".to_string()),
        "tasks" => Ok("tasks.md".to_string()),
        _ => match artifact.strip_prefix("specs/") {
            Some(cap) if !cap.is_empty() && !cap.contains('/') => {
                Ok(format!("specs/{cap}/spec.md"))
            }
            _ => bail!(
                "Unknown artifact '{artifact}'. Use proposal, design, tasks, or specs/<capability>"
            ),
        },
    }
}
pub(super) fn artifact(run: &Run, a: &ArtifactArgs) -> Result<()> {
    document(run, a)
}
/// The local arm of the two reads: run the read and give the document as-is.
fn document(run: &Run, a: &impl ToCommand) -> Result<()> {
    let content: String = run.execute(&run.store(), plain_command(a)?)?;
    run.emit(render::document(&content, run.options(false)));
    Ok(())
}
/// language 的本機家族臂：`show` 讀出文件，`replace` 把 stdin 整份寫入。
pub(super) fn language(run: &Run, a: &LanguageArgs) -> Result<()> {
    match &a.command {
        LanguageCommands::Show => document(run, a),
        LanguageCommands::Replace { json, .. } => {
            let stdin = run.stdin(a.stdin_policy());
            let cmd = engine_command(a.to_command(VerbInputs { stdin, ..Default::default() }))?;
            let o: LanguageReplaceOutcome = run.execute(&run.store(), cmd)?;
            run.emit(render::replaced(&o, run.options(*json)));
            Ok(())
        }
    }
}
/// artifact 的 remote 家族臂：子指令 enum 窮盡 match、無 catch-all——新增
/// 子指令時本機與 remote 兩臂皆編譯不過。
pub(super) fn remote_artifact(run: &RemoteRun, a: &ArtifactArgs) -> Result<()> {
    match &a.command {
        ArtifactCommands::Cat { artifact, change } => {
            remote_artifact_cat(run, artifact, change.as_deref())
        }
    }
}
/// language 的 remote 家族臂。
pub(super) fn remote_language(run: &RemoteRun, a: &LanguageArgs) -> Result<()> {
    match &a.command {
        LanguageCommands::Show => {
            run.emit(render::document(&run.client().language()?.content, run.options(false)));
            Ok(())
        }
        LanguageCommands::Replace { json, .. } => {
            // 內容原樣上線；空內容由 Server 端的引擎拒絕（檢查只有一處）。
            let content = run.stdin(a.stdin_policy()).unwrap_or_default();
            let created = run.client().replace_language(&content)?.created;
            run.emit(render::replaced(&LanguageReplaceOutcome { created }, run.options(*json)));
            Ok(())
        }
    }
}
fn remote_artifact_cat(run: &RemoteRun, artifact: &str, change: Option<&str>) -> Result<()> {
    // Validate the id shape locally so both modes reject the same inputs.
    let _ = artifact_rel_path(artifact)?;
    let Some(change) = run.resolve_change(change, "Use --change to specify one:")? else {
        return Ok(());
    };
    let content = run.client().get_artifact(&change, artifact)?.content;
    run.emit(render::document(&content, run.options(false)));
    Ok(())
}
