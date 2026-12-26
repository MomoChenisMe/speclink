//! Change lifecycle verbs: archive, discard, claim.
//!
//! archive and discard are Dual; claim is RemoteOnly (the fs store has no
//! ownership concept, so dispatch refuses it before this file is reached).

use anyhow::{bail, Result};
use speclink_core as core;

use crate::common::{emit, open_project, plain_command, render_options, run};
use crate::remote_base::RemoteCtx;
use core::command::ClaimReleaseOutcome;
use core::store::Store;
use core::workspace::Workspace;
use speclink_remote::client::ArchiveFlags;
use speclink_verbs::families::lifecycle::{ArchiveArgs, ClaimArgs, DiscardArgs};
use speclink_verbs::render::lifecycle as render;

pub(crate) fn cmd_archive(a: ArchiveArgs) -> Result<()> {
    let (ws, store) = open_project()?;
    if a.all || a.changes.len() > 1 {
        return cmd_archive_bulk(&ws, &store, &a);
    }
    // mark-tasks-complete 與封存語意（含 in-progress 標記不動）單點在 runtime。
    let cmd = plain_command(&a)?;
    let outcome: core::archive::ArchiveOutcome = run(&store, Some(&ws), cmd)?;
    emit(render::archive(&outcome, render_options(false)));
    Ok(())
}
/// Bulk archive (speclink-specific). Semantics: archives in created-date order, skips
/// not-ready changes with a reason (never silently), and fail-fasts on the first actual
/// archive error with a three-part report. The work tree's state is irrelevant — @trace
/// no longer carries a file list, so a dirty file cannot leak into any archived change.
fn cmd_archive_bulk(ws: &Workspace, store: &dyn Store, a: &ArchiveArgs) -> Result<()> {
    let mut changes: Vec<core::model::Change> = if a.all {
        core::model::list_changes(store)
    } else {
        let mut v = Vec::new();
        for name in &a.changes {
            v.push(
                core::model::find_change(store, name)
                    .ok_or_else(|| anyhow::anyhow!("Change '{name}' not found."))?,
            );
        }
        v
    };
    if changes.is_empty() {
        println!("No active changes to archive.");
        return Ok(());
    }
    changes.sort_by(|x, y| {
        (x.meta.created.as_deref().unwrap_or(""), &x.name)
            .cmp(&(y.meta.created.as_deref().unwrap_or(""), &y.name))
    });

    // Readiness is the engine's own read-only projection of its archive gates
    // (spec archive-merge「過期判定單源共用」): nothing the merge gate would refuse,
    // valid, tasks complete — each exempted by its flag. Only the wording lives here.
    let opts = core::archive::ArchiveOptions::from(a);
    let mut archived: Vec<String> = Vec::new();
    let mut skipped: Vec<(String, String)> = Vec::new();
    for (idx, change) in changes.iter().enumerate() {
        if let Some(reason) = core::archive::skip_reason(store, change, &opts) {
            let why = match reason {
                core::archive::SkipReason::MergeRefused(refused) => {
                    let mut text = format!(
                        "{} delta operation(s) archive would refuse — run /speclink-drift {}",
                        refused.len(),
                        change.name
                    );
                    // Purpose 守門的違規點名到 capability（spec archive-merge「新
                    // capability 缺 Purpose 的違規呈現三處一致」）：只給計數會讓
                    // 使用者以為是過期 delta，走錯 drift → ingest 的修法。
                    let purpose_caps: Vec<&str> = refused
                        .iter()
                        .filter(|v| v.is_purpose_gate())
                        .map(|v| v.capability.as_str())
                        .collect();
                    if !purpose_caps.is_empty() {
                        text.push_str(&format!(
                            " (new capability {} lacks a qualifying `## Purpose`)",
                            purpose_caps.join(", ")
                        ));
                    }
                    text
                }
                core::archive::SkipReason::StructuralInvalid => "validation failed".to_string(),
                core::archive::SkipReason::TasksIncomplete { complete, total } => {
                    format!("tasks incomplete ({complete}/{total})")
                }
            };
            skipped.push((change.name.clone(), why));
            continue;
        }
        let archive_cmd = a.archive_command(Some(change.name.clone()));
        match run::<core::archive::ArchiveOutcome>(store, Some(ws), archive_cmd) {
            Ok(outcome) => {
                emit(render::archive(&outcome, render_options(false)));
                archived.push(outcome.change_name);
            }
            Err(e) => {
                // Fail-fast: earlier archives are already applied and cannot be rolled back.
                println!();
                println!("Bulk archive aborted at '{}': {e}", change.name);
                if !archived.is_empty() {
                    println!("  Archived: {}", archived.join(", "));
                }
                let untouched: Vec<&str> =
                    changes[idx + 1..].iter().map(|c| c.name.as_str()).collect();
                if !untouched.is_empty() {
                    println!("  Untouched: {}", untouched.join(", "));
                }
                bail!("bulk archive failed at '{}'", change.name);
            }
        }
    }

    println!();
    for (name, why) in &skipped {
        println!("! Skipped: {name} — {why}");
    }
    println!(
        "Bulk archive: {} archived, {} skipped",
        archived.len(),
        skipped.len()
    );
    Ok(())
}
pub(crate) fn cmd_discard(a: DiscardArgs) -> Result<()> {
    let (ws, store) = open_project()?;
    let cmd = plain_command(&a)?;
    let outcome: core::discard::DiscardOutcome = run(&store, Some(&ws), cmd)?;
    emit(render::discard(
        &outcome.change_name,
        &outcome.unlinked_discussions,
        render_options(a.json),
    ));
    Ok(())
}
pub(crate) fn remote_archive(ctx: &RemoteCtx, a: &ArchiveArgs) -> Result<()> {
    if a.all || a.changes.len() > 1 {
        bail!("bulk archive is not supported in remote mode — archive changes one at a time");
    }
    let Some(name) = a.changes.first().cloned().map(Some).unwrap_or(None) else {
        bail!("Please specify a change to archive.");
    };
    let flags = ArchiveFlags {
        carry_review: a.carry_review,
        carry_verify: a.carry_verify,
        skip_specs: a.skip_specs,
        no_validate: a.no_validate,
        mark_tasks_complete: a.mark_tasks_complete,
    };
    // 舊 server 會默默丟掉這三個旗標、照樣改寫規格，所以在送出封存之前就拒絕
    // （remote-archive-flags D1）。
    if flags.need_the_declaration() && !ctx.does_archive_flags {
        let asked: Vec<&str> = [
            (a.skip_specs, "--skip-specs"),
            (a.no_validate, "--no-validate"),
            (a.mark_tasks_complete, "--mark-tasks-complete"),
        ]
        .into_iter()
        .filter_map(|(set, flag)| set.then_some(flag))
        .collect();
        bail!(
            "this server does not support archive {} — nothing was archived; update the server first",
            asked.join(" ")
        );
    }
    let resp = ctx.client.archive(&name, flags)?;
    // datedName 是哨兵：新 server 給得出完整封存結果，就走 fs 同一支輸出；
    // 舊 server 什麼都沒帶，退回既有的兩行輸出而不是半套。
    emit(match to_archive_outcome(name, a.skip_specs, resp) {
        Ok(outcome) => render::archive(&outcome, render_options(false)),
        Err((name, resp)) => {
            let caps: Vec<&str> = resp.specs.iter().map(|s| s.capability.as_str()).collect();
            render::archive_summary(&name, &caps, render_options(false))
        }
    });
    Ok(())
}
/// The wire archive response reshaped into the engine's outcome, so the fs
/// output path renders it as-is. `Err` hands back the inputs when the
/// sentinel (`datedName`) is absent — an old server whose response cannot
/// honestly fill the outcome.
fn to_archive_outcome(
    change_name: String,
    skipped_specs: bool,
    resp: speclink_protocol::command::ArchiveResponse,
) -> std::result::Result<
    core::archive::ArchiveOutcome,
    (String, speclink_protocol::command::ArchiveResponse),
> {
    let Some(dated_name) = resp.dated_name.clone() else {
        return Err((change_name, resp));
    };
    Ok(core::archive::ArchiveOutcome {
        change_name,
        dated_name,
        caps: resp
            .specs
            .into_iter()
            .map(|s| core::archive::CapCounts {
                capability: s.capability,
                added: s.added,
                modified: s.modified,
                removed: s.removed,
                renamed: s.renamed,
            })
            .collect(),
        snapshot_created: resp.snapshot_created.unwrap_or(false),
        skipped_specs,
        archived_discussions: resp
            .archived_discussions
            .into_iter()
            .map(|d| (d.slug, d.file))
            .collect(),
        // 缺席讀作「有證據」，零證據提示因此不會憑空冒出來。
        evidence_recorded: resp.evidence_recorded.unwrap_or(true),
    })
}
/// remote discard：直通 DELETE 端點（--force 為 query 參數）。guard 拒絕由
/// server 以引擎凍結訊息（含「pass --force」指引）回來，經標準錯誤翻譯原文
/// 呈現——與 fs 模式同語意（design 決策 3／6）。
pub(crate) fn remote_discard(ctx: &RemoteCtx, a: &DiscardArgs) -> Result<()> {
    let outcome = ctx.client.discard(&a.change, a.force)?;
    let unlinked: Vec<(String, String)> = outcome
        .unlinked_discussions
        .into_iter()
        .map(|d| (d.slug, d.status))
        .collect();
    emit(render::discard(&outcome.change, &unlinked, render_options(a.json)));
    Ok(())
}
/// remote claim：`--release` 走釋放端點，否則走認領端點；回應轉成引擎的結果，
/// 交給和宿主套件同一支輸出函式。
pub(crate) fn remote_claim(ctx: &RemoteCtx, a: &ClaimArgs) -> Result<()> {
    let options = render_options(a.json);
    if a.release {
        let response = ctx.client.release_claim(&a.name)?;
        let release = ClaimReleaseOutcome {
            name: a.name.clone(),
            released: response.released,
            previous_holder: response.previous_holder,
        };
        emit(render::claim_release(&release, options));
    } else {
        let response = ctx.client.claim(&a.name)?;
        emit(render::claim(&a.name, response.claimed_by.as_deref(), options));
    }
    Ok(())
}
