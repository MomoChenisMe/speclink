//! Change lifecycle verbs: archive, discard, claim.
//!
//! archive and discard run in both modes; claim has a remote arm only (a
//! project's own spec folder has no ownership concept, so `arms` refuses it).

use anyhow::{bail, Result};
use speclink_core as core;

use crate::facts::{lifecycle_change_not_found, coded, failure, plain_command, Run};
use crate::remote::RemoteRun;
use core::archive::{ArchiveBlock, ArchiveFacts, ArchiveOptions, StationFacts, TaskShortfall};
use core::command::{ClaimReleaseOutcome, ErrorCode};
use core::station::{StaleReason, Station, StationProgress, StationStatus, REVIEW, VERIFY};
use core::store::Store;
use speclink_host::change_diff;
use speclink_remote::client::ArchiveFlags;
use speclink_remote::convert;
use speclink_verbs::families::lifecycle::{ArchiveArgs, ClaimArgs, DiscardArgs};
use speclink_verbs::render::{lifecycle as render, Rendered};

pub(super) fn archive(run: &Run, a: &ArchiveArgs) -> Result<()> {
    let store = run.store();
    if a.is_bulk() {
        return archive_bulk(run, &store, a);
    }
    // mark-tasks-complete 與封存語意（含 in-progress 標記不動）單點在 runtime。
    let outcome: core::archive::ArchiveOutcome = run.execute(&store, plain_command(a)?)?;
    run.emit(render::archive(&outcome, run.options(false)));
    Ok(())
}
/// Bulk archive (speclink-specific). Semantics: archives in created-date order, skips
/// not-ready changes with a reason (never silently), and fail-fasts on the first actual
/// archive error with a three-part report. The work tree's state is irrelevant — @trace
/// no longer carries a file list, so a dirty file cannot leak into any archived change.
/// Each archived change gives its output before the next one starts, so a caller that
/// stops half-way has seen what is already archived.
fn archive_bulk(run: &Run, store: &dyn Store, a: &ArchiveArgs) -> Result<()> {
    let say = |stdout: String| run.emit(Rendered { stdout, ..Rendered::default() });
    let mut changes: Vec<core::model::Change> = if a.all {
        core::model::list_changes(store)
    } else {
        let mut v = Vec::new();
        for name in &a.changes {
            v.push(
                core::model::find_change(store, name)
                    .ok_or_else(|| lifecycle_change_not_found(name))?,
            );
        }
        v
    };
    if changes.is_empty() {
        say("No active changes to archive.\n".to_string());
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
                core::archive::SkipReason::TasksIncomplete(TaskShortfall { complete, total }) => {
                    format!("tasks incomplete ({complete}/{total})")
                }
            };
            skipped.push((change.name.clone(), why));
            continue;
        }
        let archive_cmd = a.archive_command(Some(change.name.clone()));
        match run.execute::<core::archive::ArchiveOutcome>(store, archive_cmd) {
            Ok(outcome) => {
                run.emit(render::archive(&outcome, run.options(false)));
                archived.push(outcome.change_name);
            }
            Err(e) => {
                // Fail-fast: earlier archives are already applied and cannot be rolled back.
                let mut report = format!("\nBulk archive aborted at '{}': {e}\n", change.name);
                if !archived.is_empty() {
                    report.push_str(&format!("  Archived: {}\n", archived.join(", ")));
                }
                let untouched: Vec<&str> =
                    changes[idx + 1..].iter().map(|c| c.name.as_str()).collect();
                if !untouched.is_empty() {
                    report.push_str(&format!("  Untouched: {}\n", untouched.join(", ")));
                }
                say(report);
                // The code says why this change was not archived.
                return Err(coded(failure(e).code, format!("bulk archive failed at '{}'", change.name)));
            }
        }
    }

    let mut report = "\n".to_string();
    for (name, why) in &skipped {
        report.push_str(&format!("! Skipped: {name} — {why}\n"));
    }
    report.push_str(&format!("Bulk archive: {} archived, {} skipped\n", archived.len(), skipped.len()));
    say(report);
    Ok(())
}
pub(super) fn discard(run: &Run, a: &DiscardArgs) -> Result<()> {
    let outcome: core::discard::DiscardOutcome = run.execute(&run.store(), plain_command(a)?)?;
    run.emit(render::discard(
        &outcome.change_name,
        &outcome.unlinked_discussions,
        run.options(a.json),
    ));
    Ok(())
}
pub(super) fn remote_archive(run: &RemoteRun, a: &ArchiveArgs) -> Result<()> {
    if a.is_bulk() {
        bail!("bulk archive is not supported in remote mode — archive changes one at a time");
    }
    // 沒有變更可封存在本機是錯誤，不是其他動詞的那一行提示。
    let Some(name) = run.pick_change(a.changes.first().map(String::as_str), "Use --change to specify one:")? else {
        return Err(coded(ErrorCode::NotFound, core::command::NO_ACTIVE_CHANGES));
    };
    // The specs and the unarchive backup are on the Server, out of the
    // worktree's reach, but the change would be archived there while its code
    // is on this branch alone.
    core::archive::guard_linked_worktree(
        run.ws(),
        "settles the change on the server while its code is not on the main branch yet",
    )?;
    let flags = ArchiveFlags {
        carry_review: a.carry_review,
        carry_verify: a.carry_verify,
        skip_specs: a.skip_specs,
        no_validate: a.no_validate,
        mark_tasks_complete: a.mark_tasks_complete,
    };
    // 舊 server 會默默丟掉這三個旗標、照樣改寫規格，所以在送出封存之前就拒絕
    // （remote-archive-flags D1）。
    if flags.need_the_declaration() && !run.specs.does_archive_flags {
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
    guard_quality_gates(run, &name, &a.into())?;
    let resp = run.client().archive(&name, flags)?;
    // datedName 是哨兵：新 server 給得出完整封存結果，就走 fs 同一支輸出；
    // 舊 server 什麼都沒帶，退回既有的兩行輸出而不是半套。
    run.emit(match to_archive_outcome(name, a.skip_specs, resp) {
        Ok(outcome) => render::archive(&outcome, run.options(false)),
        Err((name, resp)) => {
            let caps: Vec<&str> = resp.specs.iter().map(|s| s.capability.as_str()).collect();
            render::archive_summary(&name, &caps, run.options(false))
        }
    });
    Ok(())
}
/// The three archive gates of the quality stations, on this checkout's files
/// and the Server's facts, before the archive request goes out: the Server has
/// no code to compare a stamp with. The rules and the texts are the engine's
/// ([`core::archive::ArchiveFacts`]), as in a local archive. The Server runs
/// the ones it can again.
///
/// Without a stamp there is nothing to compare, and the Server's own gates
/// decide.
fn guard_quality_gates(run: &RemoteRun, name: &str, opts: &ArchiveOptions) -> Result<()> {
    let (review, verify, unread) = match run.client().get_change(name) {
        Ok(change) => (change.review, change.verify, None),
        // Also the answer for a change whose schema the Server does not know.
        // The change list has that one, without what its stamps cover.
        Err(e) if e.reason.as_deref() == Some("not_found") => {
            let changes = run.client().list_changes()?.changes;
            // The archive endpoint answers for a change that is not there.
            let Some(change) = changes.into_iter().find(|c| c.name == name) else { return Ok(()) };
            (change.review, change.verify, Some(e.message))
        }
        Err(e) => return Err(e.into()),
    };
    let stations = [(&REVIEW, &review), (&VERIFY, &verify)]
        .map(|(station, reported)| (station, reported.as_ref().and_then(convert::station_status)));
    if stations.iter().any(|(_, status)| status.is_none()) {
        run.warn(
            "Note: this server does not report the quality stamps of a change — the code was not compared with \
             what was stamped",
        );
    }
    if !stations.iter().any(|(_, s)| s.as_ref().is_some_and(|s| s.progress == StationProgress::Stamped)) {
        return Ok(());
    }
    if let Some(reason) = unread {
        return Err(coded(
            ErrorCode::Refused,
            format!(
                "{reason}\nchange '{name}' has a quality stamp, and without its schema this server does not say \
                 what the stamp covers — nothing was archived; switch the change to a schema the server knows \
                 (`speclink change schema {name} <schema>`), then archive again"
            ),
        ));
    }
    let tasks = run.client().artifact_if_any(name, "tasks")?.map(|doc| doc.content).unwrap_or_default();
    // The paths are the Server's: one that leaves the checkout is not read, and
    // so counts as changed.
    let read_file = |path: &str| {
        core::station::ensure_repo_relative(path).ok()?;
        core::util::read_bytes_opt(&run.ws().root.join(path))
    };
    let facts = ArchiveFacts {
        stations: stations.each_ref().map(|(station, status)| StationFacts {
            station,
            open_ticket: status.as_ref().is_some_and(|s| s.progress == StationProgress::InProgress),
            stamp: status.as_ref().map(StationStatus::anchors).unwrap_or_default(),
        }),
        counts: core::tasks::counts(&core::tasks::parse(&tasks)),
        read_file: Some(&read_file),
    };
    let Some(block) = facts.first_block(opts) else {
        return Ok(());
    };
    let mut message = block.message(name);
    if let ArchiveBlock::StaleStamps(stale) = &block {
        message.push_str(&behind_note(run, stale, &stations));
    }
    Err(coded(ErrorCode::Refused, message))
}
/// The line to add when code was stamped at a commit that the history of this
/// checkout lacks: the checkout may only be behind. Empty when there is none.
fn behind_note(
    run: &RemoteRun,
    stale: &[(&'static Station, StaleReason)],
    stations: &[(&'static Station, Option<StationStatus>)],
) -> String {
    let other_content = |station: &Station| {
        stale.iter().any(|(s, reason)| s.id == station.id && matches!(reason, StaleReason::ContentAnchor { .. }))
    };
    let mut commits: Vec<&str> = stations
        .iter()
        .filter(|(station, _)| other_content(station))
        .filter_map(|(_, status)| status.as_ref()?.commit.as_deref())
        .filter(|commit| change_diff::head_lacks_commit(run.ws(), commit))
        .collect();
    commits.dedup();
    if commits.is_empty() {
        return String::new();
    }
    format!(
        "\nthe stamped code is at commit {}, which is not in the history of this checkout — if the checkout is \
         behind, update it to the latest code first, then archive again",
        commits.join(" and ")
    )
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
pub(super) fn remote_discard(run: &RemoteRun, a: &DiscardArgs) -> Result<()> {
    let outcome = run.client().discard(&a.change, a.force)?;
    let unlinked: Vec<(String, String)> = outcome
        .unlinked_discussions
        .into_iter()
        .map(|d| (d.slug, d.status))
        .collect();
    run.emit(render::discard(&outcome.change, &unlinked, run.options(a.json)));
    Ok(())
}
/// remote claim：`--release` 走釋放端點，否則走認領端點；回應轉成引擎的結果，
/// 交給和宿主套件同一支輸出函式。
pub(super) fn remote_claim(run: &RemoteRun, a: &ClaimArgs) -> Result<()> {
    let options = run.options(a.json);
    if a.release {
        let response = run.client().release_claim(&a.name)?;
        let release = ClaimReleaseOutcome {
            name: a.name.clone(),
            released: response.released,
            previous_holder: response.previous_holder,
        };
        run.emit(render::claim_release(&release, options));
    } else {
        let response = run.client().claim(&a.name)?;
        run.emit(render::claim(&a.name, response.claimed_by.as_deref(), options));
    }
    Ok(())
}
