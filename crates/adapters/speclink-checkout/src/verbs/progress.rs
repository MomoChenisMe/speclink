//! Work-progress verbs: task done/undone and the in-progress marker.
//!
//! Both run in both modes and share the flip output (speclink-verbs' `render::progress`),
//! so the success line and the `--json` shape are written once and reused by
//! the remote arm.

use anyhow::{bail, Result};
use speclink_core as core;

use crate::facts::{engine_command, git_branch, plain_command, Run};
use crate::remote::RemoteRun;
use speclink_verbs::families::progress::{
    InProgressArgs, InProgressCommands, TaskArgs, TaskCommands,
};
use speclink_verbs::render::progress::{self as render, FlippedTask, TaskFlip};
use speclink_verbs::{ToCommand, VerbInputs};

pub(super) fn task(run: &Run, a: &TaskArgs) -> Result<()> {
    let (flip, json) = match a.command {
        TaskCommands::Done { json, .. } => (TaskFlip::Done, json),
        TaskCommands::Undone { json, .. } => (TaskFlip::Undone, json),
    };
    // The local arm gives no touched files: the engine probes this workspace itself.
    let o: core::command::TaskFlipOutcome = run.execute(&run.store(), plain_command(a)?)?;
    // `already` 維持現行錯誤結束（引擎已保證零檔案效果）：共用函式回傳那一句錯誤。
    run.emit(render::task_flipped(flip, &o, run.options(json))?);
    Ok(())
}
/// remote 的任務翻轉：remote 只有 argv 一種識別，拒絕訊息與 stdout 都用它。
/// `already` 維持現行錯誤結束；其餘印出共用的輸出。
fn emit_remote_task_flip(
    run: &RemoteRun,
    flip: TaskFlip,
    change: &str,
    task: RemoteTask<'_>,
    already: bool,
    json: bool,
) -> Result<()> {
    if already {
        bail!("{}", render::already_message(flip, task.id));
    }
    run.emit(render::task_flip(
        flip,
        &FlippedTask { change, task_id: task.id, description: task.description },
        run.options(json),
    ));
    Ok(())
}
/// remote 回應裡的一個任務：argv 給的識別與 server 回的描述，具名綁在一起——
/// 兩個相鄰同型 `&str` 寫反不會被編譯器擋，具名欄位會。
struct RemoteTask<'a> {
    id: &'a str,
    description: &'a str,
}
pub(super) fn in_progress(run: &Run, a: &InProgressArgs) -> Result<()> {
    let store = run.store();
    match a.command {
        InProgressCommands::Add { .. } => {
            // The branch this checkout is on goes with the marker; the engine reads no git.
            let inputs = VerbInputs { branch: git_branch(&run.ws().root), ..Default::default() };
            let cmd = engine_command(a.to_command(inputs))?;
            let _: core::command::InProgressOutcome = run.execute(&store, cmd)?;
        }
        InProgressCommands::Remove { .. } => {
            let o: core::command::InProgressRemoveOutcome = run.execute(&store, plain_command(a)?)?;
            run.emit(render::in_progress_remove(&o.name, o.removed, run.options(false)));
        }
    }
    Ok(())
}
fn remote_task_done(
    run: &RemoteRun,
    task_id: &str,
    change: Option<&str>,
    json: bool,
) -> Result<()> {
    let Some(change) = run.resolve_change(change, "Use --change to specify one:")? else {
        return Ok(());
    };
    // Attribution: same git-derived touched-file set the fs path records,
    // plus the HEAD they were observed on (the entry's headCommit — spec
    // verify-evidence). An empty set / absent commit is what git yielding
    // nothing looks like.
    let touched = core::tasks::git_changed_files(run.ws());
    let head = core::tasks::head_commit(&run.ws().root);
    let resp = run.client().task_done(&change, task_id, &touched, head.as_deref())?;
    emit_remote_task_flip(
        run,
        TaskFlip::Done,
        &change,
        RemoteTask { id: task_id, description: &resp.task_desc },
        resp.already_done,
        json,
    )
}
fn remote_task_undone(
    run: &RemoteRun,
    task_id: &str,
    change: Option<&str>,
    json: bool,
) -> Result<()> {
    let Some(change) = run.resolve_change(change, "Use --change to specify one:")? else {
        return Ok(());
    };
    let resp = run.client().task_undone(&change, task_id)?;
    emit_remote_task_flip(
        run,
        TaskFlip::Undone,
        &change,
        RemoteTask { id: task_id, description: &resp.task_desc },
        resp.already_undone,
        json,
    )
}
/// task 的 remote 家族臂：子指令 enum 窮盡 match、無 catch-all。
pub(super) fn remote_task(run: &RemoteRun, a: &TaskArgs) -> Result<()> {
    match &a.command {
        TaskCommands::Done { task_id, change, json } => {
            remote_task_done(run, task_id, change.as_deref(), *json)
        }
        TaskCommands::Undone { task_id, change, json } => {
            remote_task_undone(run, task_id, change.as_deref(), *json)
        }
    }
}
/// in-progress 的 remote 家族臂：子指令 enum 窮盡 match、無 catch-all。
pub(super) fn remote_in_progress(run: &RemoteRun, a: &InProgressArgs) -> Result<()> {
    match &a.command {
        InProgressCommands::Add { name } => {
            // 路由至 server（started_by 由 server 認證身分蓋章）；靜默 exit 0
            // 的 parity 凍結形狀兩模式一致。
            run.client().in_progress_add(name, git_branch(&run.ws().root).as_deref())?;
            Ok(())
        }
        InProgressCommands::Remove { name } => remote_in_progress_remove(run, name),
    }
}
fn remote_in_progress_remove(run: &RemoteRun, name: &str) -> Result<()> {
    // 回應的 removed 區分實際移除與未開工冪等,兩者印不同的行(舊 server 的
    // 裸 Ack 讀作已移除,即其原本的意思);守門 409 與 404 的 message 為引擎
    // 凍結文字,經 `?` 轉發後 stderr 與 fs 模式逐位元一致。
    let removed = run.client().in_progress_remove(name)?.removed;
    run.emit(render::in_progress_remove(name, removed, run.options(false)));
    Ok(())
}
