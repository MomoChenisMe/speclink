//! The project's `workflow-config`: its clap types, its conversion to an
//! engine command and its output live in speclink-verbs; this file runs the
//! command and does what needs a checkout before and after it. (The CLI's
//! user-level `config` is another verb, and the CLI's own.)

use anyhow::{bail, Result};
use speclink_core as core;

use crate::facts::{engine_command, reworded, Run};
use crate::remote::RemoteRun;
use core::command::{Command, Refusal, WorkflowConfigShowOutcome, WorkflowConfigWriteOutcome};
use core::config::{ChangedKey, ConfigError, PolicyKey, WorkflowConfig, WorkflowConfigEdit};
use speclink_protocol::error::ErrorReason;
use speclink_remote::RemoteError;
use speclink_verbs::families::workflow_config::WorkflowConfigArgs;
use speclink_verbs::render::{workflow_config as render, Paint, Rendered};
use speclink_verbs::{ToCommand, VerbInputs};

/// The engine command, the same in both modes. What argv alone can refuse
/// (a missing `--stdin`, a bad tool name) is refused before stdin is read.
fn command(run: &Run, a: &WorkflowConfigArgs) -> Result<Command> {
    a.to_command(VerbInputs::default())?;
    engine_command(a.to_command(VerbInputs { stdin: run.stdin(a.stdin_policy()), ..Default::default() }))
}

/// workflow-config 的本機臂：選儲存 → 前置檢查 → 執行命令 → 印出共用的輸出 →
/// 後置處理（workflow-config-commands D5）。讀寫都在引擎命令裡；這裡只做需要
/// checkout 的事。
pub(super) fn workflow_config(run: &Run, a: &WorkflowConfigArgs) -> Result<()> {
    let store = run.store();
    let Command::WorkflowConfigEdit { edit, dry_run } = command(run, a)? else {
        let shown: WorkflowConfigShowOutcome = run.execute(&store, Command::WorkflowConfigShow)?;
        run.emit(render::show_or_conversation(&a.command, &shown, run.options(a.json())));
        return Ok(());
    };
    // worktree 的寫入牽動技能足跡，故三步有序：先擋、再寫、後同步。擋下時整體
    // 不動；同步失敗時 config 已是正典，錯誤浮出並指向重跑 update。
    if !dry_run && turns_worktree_off(&edit, || WorkflowConfig::from_store(&store)) {
        refuse_teardown(speclink_host::worktree::teardown_blockers(run.ws(), &store))?;
    }
    let done: WorkflowConfigWriteOutcome = run.execute(&store, Command::WorkflowConfigEdit { edit, dry_run })?;
    run.emit(render::written(&a.command, &done, run.options(false)));
    warn_if_station_skills_stale(run, &done);
    // 只同步技能檔：規格資料夾的遷移只走 `speclink update`（desktop-spec-dir-migration D6）。
    sync_after_worktree_switch(run, &done, || core::init::sync_skills(&run.ws().root))
}

/// The third step of a worktree policy write, after the write stands: `sync`
/// the skill files when the value changed. Its failure says that the setting
/// is written, and how to catch up. It is never a Server's failure with its
/// own code: `unavailable` asks for the same call again, and that call finds
/// the value already there and syncs nothing.
fn sync_after_worktree_switch(
    run: &Run,
    done: &WorkflowConfigWriteOutcome,
    sync: impl FnOnce() -> Result<core::init::UpdateOutcome>,
) -> Result<()> {
    if !(done.written && done.changed_keys.contains(&ChangedKey::Policy(PolicyKey::Worktree))) {
        return Ok(());
    }
    let outcome = sync().map_err(|e| {
        anyhow::anyhow!("{} written, but the skill footprint did not sync: {e} — fix the cause above, then re-run `speclink update` to rebuild it", done.file)
    })?;
    let tools = match (outcome.updated.is_empty(), outcome.unserved.is_empty()) {
        (false, _) => outcome.updated.join(", "),
        (true, true) => "no tools configured".to_string(),
        (true, false) => "the server gave none".to_string(),
    };
    run.emit(Rendered {
        stdout: format!("{} skills synced ({tools})\n", Paint::new(run.io.color).green("✓")),
        ..Rendered::default()
    });
    Ok(())
}

/// Whether this edit turns the worktree policy from on to off — the one write
/// the teardown check guards. With the policy already off the skills are not
/// there, so a leftover worktree has no merge tool to lose and that write is
/// let through. A document that does not parse is the command's to refuse.
/// `current` reads the document as it is now, and only for this write.
fn turns_worktree_off(edit: &WorkflowConfigEdit, current: impl FnOnce() -> Result<WorkflowConfig, ConfigError>) -> bool {
    let WorkflowConfigEdit::Policy { key, value } = edit else {
        return false;
    };
    PolicyKey::parse(key) == Some(PolicyKey::Worktree)
        && value == "false"
        && current().is_ok_and(|cfg| cfg.worktree.unwrap_or(false))
}

/// Review rules and sub-agent models reach the quality stations only through
/// their skill files (every other field is injected by the CLI). So after a
/// write that changed one of them — in either mode — the local skill files are
/// probed and a stale tool earns a stderr hint. A write that changed neither,
/// a dry run and a write that did not happen probe nothing.
/// No hint when the workspace is newer (update would downgrade) or the probe
/// cannot tell; a tool whose skills are missing altogether is not stale.
fn warn_if_station_skills_stale(run: &Run, done: &WorkflowConfigWriteOutcome) {
    let changed = |is: fn(&ChangedKey) -> bool| done.written && done.changed_keys.iter().any(is);
    let consequence = if changed(|k| matches!(k, ChangedKey::ReviewBaseline | ChangedKey::ReviewList(_))) {
        "an older review skill may not apply these rules"
    } else if changed(|k| matches!(k, ChangedKey::SubagentModel(_) | ChangedKey::SubagentChoices)) {
        "an older quality-station skill may not apply this sub-agent model"
    } else {
        return;
    };
    let probe = core::init::probe_assets(&run.ws().root);
    if matches!(probe.status, core::init::AssetStatus::Newer | core::init::AssetStatus::Unknown) {
        return;
    }
    let stale: Vec<String> = probe
        .tools
        .iter()
        .filter(|t| t.stale)
        .map(|t| format!("{} {}", t.tool, t.workspace_version.as_deref().unwrap_or_default()))
        .collect();
    if stale.is_empty() {
        return;
    }
    run.warn(format!(
        "speclink: warning: skill files are older than this engine ({}; engine {}) — {consequence}; run `speclink update`",
        stale.join(", "),
        probe.current_version
    ));
}

/// Refuse to turn the policy off while linked worktrees are still open: doing so
/// would retire the merge skill they depend on. Fail-open cases (no git) list
/// nothing and let the write through.
fn refuse_teardown(blockers: Vec<speclink_host::worktree::TeardownBlocker>) -> Result<()> {
    if blockers.is_empty() {
        return Ok(());
    }
    let list: String = blockers
        .iter()
        .map(|b| format!("\n  - {} ({}) at {}", b.change, b.branch, b.path.display()))
        .collect();
    bail!(Refusal(format!(
        "worktree is still in use — turning the policy off would remove the merge skill these worktrees need:{list}\n\
Wrap each one up with `speclink-worktree-merge` first, then set worktree false."
    )))
}

/// The document label in remote mode: the server holds one workflow-config
/// document per scope, with no local path to name.
const REMOTE_CONFIG_LABEL: &str = "config.yaml";

/// Remote workflow-config: read the server document (content plus the scope
/// revision), plan the SAME engine edit fs mode runs, write the planned
/// document back guarded by the revision just read. The revision never
/// reaches the command surface — a CAS refusal simply means someone else
/// wrote in the read→write window, and re-running the command is the whole fix.
///
/// The worktree policy has the local arm's three steps: check, write, sync.
pub(super) fn remote_workflow_config(run: &RemoteRun, a: &WorkflowConfigArgs) -> Result<()> {
    let cmd = command(run, a)?;
    let current = run.client().config()?;
    let Command::WorkflowConfigEdit { edit, dry_run } = cmd else {
        // The env layer is this machine's: a personal override belongs to
        // whoever runs the verb, not to the server (design D4). A parse error
        // reads `invalid config.yaml: <reason>`, as before.
        let shown = WorkflowConfigShowOutcome::read(
            REMOTE_CONFIG_LABEL.to_string(),
            current.content.as_deref(),
            &run.env_overrides(),
        )?;
        run.emit(render::show_or_conversation(&a.command, &shown, run.options(a.json())));
        return Ok(());
    };
    if !dry_run && turns_worktree_off(&edit, || WorkflowConfig::from_text(current.content.as_deref())) {
        let active: Vec<String> = run.client().list_changes()?.changes.into_iter().map(|c| c.name).collect();
        refuse_teardown(speclink_host::worktree::teardown_blockers_with_server_specs(&run.ws().root, &active))?;
    }
    let mut done = core::command::plan_workflow_config_edit(
        &edit,
        REMOTE_CONFIG_LABEL,
        current.content,
        None,
        Some(&run.checkout.user_config_dir),
    )?;
    if !dry_run {
        run.client().put_config(&done.after, current.revision).map_err(remote_config_write_error)?;
        done.written = true;
    }
    run.emit(render::written(&a.command, &done, run.options(false)));
    // 技能檔永遠在本機 checkout：remote 只把 config 存到 server。
    warn_if_station_skills_stale(run, &done);
    sync_after_worktree_switch(run, &done, || crate::skills::sync(run))
}

/// The CAS refusal restated in this verb's own terms — the generic
/// "re-read and re-apply" wording does not say what the user should do with a
/// single-shot command. Every other failure keeps its translated message.
fn remote_config_write_error(e: RemoteError) -> anyhow::Error {
    if e.kind() == Some(ErrorReason::RevisionConflict) {
        let message = "the workflow config was updated by someone else — re-run this command to apply your change on top";
        return reworded(e, message.to_string());
    }
    e.into()
}
