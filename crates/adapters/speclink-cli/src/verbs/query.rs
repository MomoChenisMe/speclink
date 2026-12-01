//! Read verbs: list, show, status.
//!
//! Each verb's output comes from one shared function (speclink-verbs'
//! `render::query`) that takes the core outcome type; the remote arm converts
//! the wire payload first, so both modes print the same bytes.

use anyhow::{bail, Result};
use speclink_core as core;
use speclink_protocol::query as protocol_query;

use crate::common::{
    emit, engine_command, info_if_no_changes, open_project, plain_command, render_options, run,
    worktree_overlay,
};
use crate::remote_base::{remote_resolve_change, RemoteCtx};
use core::listing::{ListArchivedJson, ListArchivedOutcome, ListChangeJson, ListLandedJson};
use speclink_verbs::families::query::{ListArgs, ShowArgs, StatusArgs};
use speclink_verbs::render::query as render;
use speclink_verbs::{ToCommand, VerbInputs};

pub(crate) fn cmd_list(a: ListArgs) -> Result<()> {
    let (ws, fs_store) = open_project()?;
    // Worktree overlay (D3): only a local MAIN checkout with the policy on gets
    // here — everywhere else `facts` is empty, git is never spawned, and both
    // the store and the payload are exactly what they were before this feature.
    let (facts, overlaid) = worktree_overlay(&ws, &fs_store);
    let cmd = engine_command(a.to_command(VerbInputs {
        worktrees: speclink_host::worktree::payload_objects(&facts),
        ..Default::default()
    }))?;
    let list: core::command::ListOutcome =
        run(if facts.is_empty() { &fs_store } else { &overlaid }, Some(&ws), cmd)?;
    emit(render::list(&list, render_options(a.json)));
    Ok(())
}
/// The remote list's engine-shaped outcome, assembled from typed wire pieces.
/// The assembly lives on this side of the include because the remote intercept
/// layer speaks protocol DTOs only (tests/it/no_raw_wire_json.rs), while the
/// engine's `ListOutcome` carries its specs section as an opaque payload.
fn remote_list_outcome(
    changes: Option<Vec<ListChangeJson>>,
    specs: Option<Vec<protocol_query::SpecSummary>>,
) -> Result<core::command::ListOutcome> {
    let specs = specs.map(serde_json::to_value).transpose()?;
    Ok(core::command::ListOutcome::Sections { changes, specs })
}
pub(crate) fn cmd_show(a: ShowArgs) -> Result<()> {
    let (ws, fs_store) = open_project()?;
    // The same store `list` reads (worktree-overlay「show 的 worktree 觀察面」): a
    // change mapped to a worktree shows that copy, so the two verbs agree.
    let (_, overlaid) = worktree_overlay(&ws, &fs_store);
    let cmd = plain_command(&a)?;
    let show: core::command::ShowOutcome = run(&overlaid, Some(&ws), cmd)?;
    emit(render::show(&show, a.detail, render_options(a.json)));
    Ok(())
}
pub(crate) fn cmd_status(a: StatusArgs) -> Result<()> {
    let (ws, store) = open_project()?;
    if info_if_no_changes(&store, a.change.as_deref()) {
        return Ok(());
    }
    let cmd = plain_command(&a)?;
    let report: core::status::StatusReport = run(&store, Some(&ws), cmd)?;
    emit(render::status(&report, render_options(a.json)));
    Ok(())
}
/// The wire summary reshaped into the core listing item — the same rendering
/// path then keeps stdout byte-identical to fs mode. With `detail` the
/// detail keys come from what the list response already carries, converted as
/// the remote `show` converts them; a field the server did not send leaves its
/// key out. Without it none of them is read. A change the server reports
/// with corrupt metadata gets none of them, whatever else the response says:
/// the server is another program, so the rule is checked here too.
fn to_list_change_json(c: &protocol_query::ChangeSummary, detail: bool) -> ListChangeJson {
    let recorded = (detail && c.meta_error.is_none()).then_some(c);
    ListChangeJson {
        completed_tasks: c.completed_tasks,
        name: c.name.clone(),
        status: c.status.clone(),
        summary: c.summary.clone(),
        total_tasks: c.total_tasks,
        restale_from: c.restale_from.clone(),
        meta_error: c.meta_error.clone(),
        delta_capabilities: c.delta_capabilities.clone(),
        // 兩個時間欄位照 server 給的帶回：server 沒給（儲存答不出）就缺席。
        created: c.created.clone(),
        modified_at: c.modified_at.clone(),
        fields: c.fields.clone(),
        review: recorded.and_then(|c| c.review.as_ref()).and_then(speclink_remote::convert::station_status),
        verify: recorded.and_then(|c| c.verify.as_ref()).and_then(speclink_remote::convert::station_status),
        // An older server sends `claimedBy` alone: the record then has the holder only.
        claimed: recorded.and_then(|c| {
            core::command::ClaimRecord::new(c.claimed_by.clone(), c.claimed_by_id.clone(), c.claimed_at.clone())
        }),
        branch: recorded.and_then(|c| c.branch.clone()),
        landed: recorded.and_then(|c| c.landed_commit.clone()).map(|commit| ListLandedJson { commit }),
        created_by: recorded.and_then(|c| c.created_by.clone()),
        from_discussions: recorded.map(|c| c.from_discussions.clone()).unwrap_or_default(),
        why_excerpt: recorded.and_then(|c| c.why_excerpt.clone()),
        // A stage only a newer server names reads as none: the key stays out.
        stage: recorded.and_then(|c| c.stage.as_deref()).and_then(core::model::Stage::parse),
        started_at: recorded.and_then(|c| c.started_at.clone()),
        created_by_id: recorded.and_then(|c| c.created_by_id.clone()),
        // The ready date shows by the counts this response gives, as in fs mode.
        ready_at: recorded
            .and_then(|c| core::model::shown_ready_at(c.ready_at.as_deref(), c.completed_tasks, c.total_tasks)),
        // An older server sends no count: the key stays out.
        open_questions: recorded.and_then(|c| c.open_questions),
        // remote 恆缺席：worktree 是本機主 checkout 的觀察面，
        // server 端沒有這回事（spec scenario remote list 恆無 worktree 欄位）。
        worktree: None,
    }
}
/// The wire archived item reshaped into the engine's: the same output function
/// then prints what fs mode prints. A server that does not report an outcome
/// reads as one with nothing recorded; one that does not report the delta
/// capabilities or the why line leaves the key out.
fn to_list_archived_json(item: protocol_query::ArchivedItem) -> ListArchivedJson {
    fn outcome(outcome: Option<protocol_query::StationOutcome>) -> ListArchivedOutcome {
        use core::station::ArchivedOutcome;
        use protocol_query::StationOutcome;
        match outcome {
            None | Some(StationOutcome::None) => ListArchivedOutcome::Known(ArchivedOutcome::None),
            Some(StationOutcome::Stamped) => ListArchivedOutcome::Known(ArchivedOutcome::Stamped),
            Some(StationOutcome::NotPassed) => ListArchivedOutcome::Known(ArchivedOutcome::NotPassed),
            Some(StationOutcome::Unknown(text)) => ListArchivedOutcome::Other(text),
        }
    }
    ListArchivedJson {
        dated_name: item.dated_name,
        date: item.date,
        name: item.name,
        review_outcome: outcome(item.review_outcome),
        verify_outcome: outcome(item.verify_outcome),
        tasks_total: item.tasks_total,
        tasks_done: item.tasks_done,
        created_by: item.created_by,
        created_by_id: item.created_by_id,
        from_discussions: item.from_discussions,
        delta_capabilities: item.delta_capabilities,
        fields: item.fields,
        why_excerpt: item.why_excerpt,
    }
}
pub(crate) fn remote_list(ctx: &RemoteCtx, a: &ListArgs) -> Result<()> {
    if a.archived {
        // One request for the whole archive; the order is the engine's.
        let mut archived: Vec<ListArchivedJson> =
            ctx.client.archived_list()?.archived.into_iter().map(to_list_archived_json).collect();
        archived.sort_by(|x, y| y.dated_name.cmp(&x.dated_name));
        let list = core::command::ListOutcome::Archived(archived);
        emit(render::list(&list, render_options(a.json)));
        return Ok(());
    }
    // 組出 fs 模式同一個 ListOutcome 再交給共用渲染：`--specs` 單獨給定時
    // changes 為 None，與引擎的 List outcome 同構。
    let specs_only = a.specs && !a.changes;
    let changes = if specs_only {
        None
    } else {
        let mut items: Vec<ListChangeJson> =
            ctx.client.list_changes()?.changes.iter().map(|c| to_list_change_json(c, a.detail)).collect();
        // `--sort name` 在本地重排對齊 fs；`created`／`modified` 的排序鍵
        // （meta created、store mtime）不在 wire 上，維持 server 回傳序。
        if a.sort == "name" {
            items.sort_by(|x, y| x.name.cmp(&y.name));
        }
        Some(items)
    };
    // One request for the spec list in both cases. The response carries the
    // detail keys; without `--detail` they go, so the output is the one fs
    // mode prints.
    let specs = if a.specs {
        let specs = ctx.client.list_specs()?.specs;
        Some(if a.detail {
            specs
        } else {
            specs.into_iter().map(protocol_query::SpecSummary::without_detail).collect()
        })
    } else {
        None
    };
    emit(render::list(&remote_list_outcome(changes, specs)?, render_options(a.json)));
    Ok(())
}
/// The wire status reshaped into the fs report type — the same rendering
/// path keeps stdout byte-identical to fs mode; server extras (repo,
/// lifecycle, versions) simply don't cross this boundary.
fn to_status_report(status: protocol_query::ChangeStatus) -> core::status::StatusReport {
    core::status::StatusReport {
        change_name: status.change_name,
        schema_name: status.schema_name,
        is_complete: status.is_complete,
        apply_requires: status.apply_requires,
        artifacts: status
            .artifacts
            .into_iter()
            .map(|a| core::status::ArtifactStatusJson {
                id: a.id,
                output_path: a.output_path,
                status: a.status,
                required: a.required,
                blocked_by: a.missing_deps,
            })
            .collect(),
    }
}
pub(crate) fn remote_status(ctx: &RemoteCtx, a: &StatusArgs) -> Result<()> {
    if a.schema.is_some() {
        bail!("--schema is not supported in remote mode — the server's workflow config decides the schema");
    }
    let Some(name) =
        remote_resolve_change(ctx, a.change.as_deref(), "Use --change to specify one:")?
    else {
        return Ok(());
    };
    let report = to_status_report(ctx.client.get_change(&name)?);
    emit(render::status(&report, render_options(a.json)));
    Ok(())
}
/// remote show 的讀取組合（design D4）：以既有讀 API 組出與 fs 模式相同的
/// ShowOutcome，交給共用的輸出函式。item 與 --item-type 的判別序
/// 對齊引擎 run_show：type==spec 直取規格；否則 change 優先、缺席時規格
/// 遞補（type==change 不遞補）；錯誤訊息沿引擎凍結文本。
fn remote_show_outcome(
    ctx: &RemoteCtx,
    item: Option<&str>,
    item_type: Option<&str>,
) -> Result<core::command::ShowOutcome> {
    let Some(item) = item else {
        bail!("Please specify an item name.");
    };
    if let Some(t) = item_type {
        if t != "change" && t != "spec" {
            bail!("Unknown type: {t}. Use 'change' or 'spec'.");
        }
    }
    let is_spec = ctx.client.list_specs()?.specs.iter().any(|s| s.id == item);
    let status = if item_type == Some("spec") { None } else { found(ctx.client.get_change(item))? };
    let show_spec =
        item_type == Some("spec") || (item_type != Some("change") && status.is_none() && is_spec);
    if show_spec {
        if !is_spec {
            bail!("Spec '{item}' not found.");
        }
        let content = ctx.client.spec_document(item)?.content;
        return Ok(core::command::ShowOutcome::Spec { name: item.to_string(), content });
    }
    let Some(status) = status else {
        // Last, an archived change, as the Engine finds it.
        if let Some(archived) = remote_archived_show(ctx, item)? {
            return Ok(core::command::ShowOutcome::Change(archived));
        }
        if item_type == Some("change") {
            bail!("Change '{item}' not found.");
        }
        bail!("Item '{item}' not found as a change or spec.");
    };
    // 成對規則由 server 套用：created 出現即代表 meta 的 schema+created 成對。
    let (schema, created) = match status.created {
        Some(created) => (Some(status.schema_name.clone()), Some(created)),
        None => (None, None),
    };
    let read_artifact =
        |artifact: &str| found(ctx.client.get_artifact(item, artifact)).map(|found| found.map(|a| a.content));
    // restaleFrom 走清單摘要（設計上 show 組合的「兩份清單」之一）。
    let restale_from = ctx
        .client
        .list_changes()?
        .changes
        .into_iter()
        .find(|c| c.name == item)
        .map(|c| c.restale_from)
        .unwrap_or_default();
    Ok(core::command::ShowOutcome::Change(core::command::ShowChange {
        name: status.change_name,
        schema,
        created,
        proposal: read_artifact("proposal")?,
        design: read_artifact("design")?,
        tasks: read_artifact("tasks")?,
        delta_capabilities: status.delta_capabilities,
        from_discussions: status.from_discussions,
        restale_from,
        // A server that does not report these sends none of them: the keys
        // then stay out of `--json`, as for a change without the records.
        review: status.review.as_ref().and_then(speclink_remote::convert::station_status),
        verify: status.verify.as_ref().and_then(speclink_remote::convert::station_status),
        branch: status.branch,
        landed: core::command::LandedRecord::new(status.landed_commit, status.landed_at, status.landed_by),
        // An older server sends `claimedBy` alone: the record then has the holder only.
        claimed: core::command::ClaimRecord::new(status.claimed_by, status.claimed_by_id, status.claimed_at),
        fields: status.fields,
        created_by: status.created_by,
        created_by_id: status.created_by_id,
        started_at: status.started_at,
        ready_at: status.ready_at,
        // The server refuses a change whose metadata does not read.
        meta_readable: true,
        archived: None,
    }))
}

/// 讀取的結果，404 當成「沒有這一份」；其他錯誤照樣往上傳。
fn found<T>(read: std::result::Result<T, speclink_remote::RemoteError>) -> Result<Option<T>> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.status == Some(404) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// 已封存的變更：`GET /archived/{name}` 的 metadata，加上已封存文件端點讀到的文件，
/// 組回本機 `show` 的同一個結果型別。端點回 404——沒有這個已封存的變更，或舊版
/// Server 沒有這條路徑——是 None，呼叫端照變更前的訊息回報找不到。
fn remote_archived_show(ctx: &RemoteCtx, item: &str) -> Result<Option<core::command::ShowChange>> {
    let Some(archived) = found(ctx.client.archived_change(item))? else { return Ok(None) };
    let read = |doc: &str| {
        found(ctx.client.archived_artifact(&archived.archived_as, doc)).map(|found| found.map(|d| d.content))
    };
    let (proposal, design, tasks) = (read("proposal.md")?, read("design.md")?, read("tasks.md")?);
    // The server pairs them as `show` does: both or neither.
    let (schema, created) = match (archived.schema_name, archived.created) {
        (Some(schema), Some(created)) => (Some(schema), Some(created)),
        _ => (None, None),
    };
    Ok(Some(core::command::ShowChange {
        name: archived.name,
        schema,
        created,
        proposal,
        design,
        tasks,
        delta_capabilities: archived.delta_capabilities,
        from_discussions: archived.from_discussions,
        restale_from: archived.restale_from,
        review: archived.review.as_ref().and_then(speclink_remote::convert::station_status),
        verify: archived.verify.as_ref().and_then(speclink_remote::convert::station_status),
        branch: archived.branch,
        landed: core::command::LandedRecord::new(archived.landed_commit, archived.landed_at, archived.landed_by),
        claimed: core::command::ClaimRecord::new(archived.claimed_by, archived.claimed_by_id, archived.claimed_at),
        fields: archived.fields,
        created_by: archived.created_by,
        created_by_id: archived.created_by_id,
        started_at: archived.started_at,
        ready_at: archived.ready_at,
        meta_readable: !archived.meta_unreadable,
        archived: Some(core::command::ArchivedRecord {
            dated_name: archived.archived_as,
            at: archived.archived_at,
            by: archived.archived_by,
        }),
    }))
}

/// show 的 remote 家族臂：wire → ShowOutcome → 與 fs 同一支輸出函式。臂在族內
/// 具名，`remote_show_outcome` 因此不必離開本檔。
pub(crate) fn remote_show(ctx: &RemoteCtx, a: ShowArgs) -> Result<()> {
    let show = remote_show_outcome(ctx, a.item.as_deref(), a.item_type.as_deref())?;
    emit(render::show(&show, a.detail, render_options(a.json)));
    Ok(())
}
