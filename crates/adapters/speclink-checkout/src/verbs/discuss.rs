//! The discuss family: every discussion subcommand, both arms.
//!
//! Every one runs in both modes: the subcommand enum is matched exhaustively with
//! no catch-all in either arm, so a new subcommand fails to build until both
//! modes answer for it.

use anyhow::Result;
use speclink_core as core;
use speclink_protocol::query as protocol_query;

use crate::facts::{engine_command, Run};
use crate::remote::RemoteRun;
use speclink_verbs::families::discuss::{DiscussArgs, DiscussCommands};
use speclink_verbs::render::discuss::{
    self as render, Concluded, DiscussBind, NewDiscussionLines, Promoted, RecordedRound,
};
use speclink_verbs::render::fields::{self as render_fields, FieldKind};
use speclink_verbs::render::PathLines;
use speclink_verbs::{ToCommand, VerbInputs};

pub(super) fn discuss(run: &Run, a: &DiscussArgs) -> Result<()> {
    let store = run.store();
    let stdin = run.stdin(a.stdin_policy());
    let cmd = engine_command(a.to_command(VerbInputs { stdin, ..Default::default() }))?;
    match &a.command {
        DiscussCommands::New { json, .. } => {
            let info: core::discuss::DiscussionInfo = run.execute(&store, cmd)?;
            run.emit(render::new(&info, PathLines::Printed, run.options(*json)));
        }
        DiscussCommands::List { archived, json } => {
            let items: Vec<core::discuss::DiscussionInfo> = run.execute(&store, cmd)?;
            run.emit(render::list(&items, *archived, run.options(*json)));
        }
        DiscussCommands::Show { json, .. } => {
            let show: core::command::DiscussShowOutcome = run.execute(&store, cmd)?;
            run.emit(render::show(&show, run.options(*json)));
        }
        DiscussCommands::Search { terms, json } => {
            let hits: Vec<core::discuss::DiscussionHit> = run.execute(&store, cmd)?;
            run.emit(render::search(terms, &hits, run.options(*json)));
        }
        DiscussCommands::Context { json, .. } => {
            let o: core::command::DiscussSubjectOutcome = run.execute(&store, cmd)?;
            run.emit(render::context(&o.slug, run.options(*json)));
        }
        DiscussCommands::AddRound { json, .. } => {
            let o: core::command::DiscussRoundOutcome = run.execute(&store, cmd)?;
            run.emit(render::round_recorded(&o, run.options(*json)));
        }
        DiscussCommands::Conclude { json, .. } => {
            let o: core::command::DiscussConcludeOutcome = run.execute(&store, cmd)?;
            let mut concluded = render::concluded(&o, run.options(*json));
            let Some(reason) = &o.closing_error else {
                run.emit(concluded);
                return Ok(());
            };
            // 閉環封存步失敗：結論與 restale 已落盤，輸出照常呈現、之後以失敗收場
            // 說明原因；重跑 discuss archive 即可收尾。原因也放進結構化的值——
            // 拿值的呼叫端要知道結論已經寫入。
            concluded.json =
                Some(render::conclude_json(&Concluded { closing_error: Some(reason), ..Concluded::from(&o) }));
            run.emit(concluded);
            anyhow::bail!("{}", render::closing_error_message(reason));
        }
        DiscussCommands::Archive { json, .. } => {
            let o: core::command::DiscussArchiveOutcome = run.execute(&store, cmd)?;
            run.emit(render::archived(&o, run.options(*json)));
        }
        DiscussCommands::Restore { json, .. } => {
            let o: core::command::DiscussRestoreOutcome = run.execute(&store, cmd)?;
            run.emit(render::restored(&o, run.options(*json)));
        }
        DiscussCommands::SetCut { json, .. } => {
            let o: core::command::DiscussSetCutOutcome = run.execute(&store, cmd)?;
            run.emit(render::cut_set(&o, run.options(*json)));
        }
        DiscussCommands::Discard { json, .. } => {
            let o: core::command::DiscussSubjectOutcome = run.execute(&store, cmd)?;
            run.emit(render::discard(&o.slug, run.options(*json)));
        }
        DiscussCommands::Promote { json, .. } => {
            let o: core::command::DiscussPromoteOutcome = run.execute(&store, cmd)?;
            run.emit(render::promoted(&o, PathLines::Printed, run.options(*json)));
        }
        DiscussCommands::Link { json, .. } => {
            let o: core::command::DiscussBindOutcome = run.execute(&store, cmd)?;
            run.emit(render::bind(DiscussBind::Link, &o.slug, &o.change, run.options(*json)));
        }
        DiscussCommands::Seal { json, .. } => {
            let o: core::command::DiscussBindOutcome = run.execute(&store, cmd)?;
            run.emit(render::bind(DiscussBind::Seal, &o.slug, &o.change, run.options(*json)));
        }
        DiscussCommands::Field(field) => {
            let o: core::command::FieldsOutcome = run.execute(&store, cmd)?;
            run.emit(render_fields::edited(FieldKind::Discussion, &o, run.options(field.json())));
        }
    }
    Ok(())
}
pub(super) fn remote_discuss(run: &RemoteRun, a: &DiscussArgs) -> Result<()> {
    let content = || run.stdin(a.stdin_policy()).unwrap_or_default();
    match &a.command {
        DiscussCommands::List { archived, json } => {
            let items: Vec<_> = run
                .client()
                .list_discussions(*archived)?
                .discussions
                .iter()
                .map(to_discussion_info)
                .collect();
            run.emit(render::list(&items, *archived, run.options(*json)));
        }
        DiscussCommands::Search { terms, json } => {
            // 同一支輸出函式：wire hit 轉回引擎型別（資訊欄位走既有 to_discussion_info，
            // promotedTo／concluded 沿 list 的既定分歧落下）。
            let hits: Vec<core::discuss::DiscussionHit> = run
                .client()
                .search_discussions(terms)?
                .hits
                .iter()
                .map(|h| core::discuss::DiscussionHit {
                    info: to_discussion_info(&h.info),
                    matches: h
                        .matches
                        .iter()
                        .map(|m| core::discuss::DiscussionMatch {
                            kind: m.kind.clone(),
                            where_: m.where_.clone(),
                            text: m.text.clone(),
                        })
                        .collect(),
                })
                .collect();
            run.emit(render::search(terms, &hits, run.options(*json)));
        }
        DiscussCommands::Show { slug, json } => {
            let payload = run.client().show_discussion(slug)?;
            run.emit(render::show(
                &core::command::DiscussShowOutcome {
                    info: Some(to_discussion_info(&payload.info)),
                    content: payload.content,
                },
                run.options(*json),
            ));
        }
        DiscussCommands::New { topic, slug, kind, field, json } => {
            // --slug 與 --kind 隨請求上 wire；驗證的單一事實來源在引擎（server 端），
            // CLI 不預驗（design D1）。`--field` 只在這裡拆成鍵值，規則同樣由 server 檢查。
            let fields = speclink_verbs::families::fields::parse_pairs(field)?;
            let resp = run.client().new_discussion_with_fields(topic, slug.as_deref(), kind.as_deref(), &fields)?;
            run.warn_if_fields_were_not_kept(&fields);
            // remote 的 --json 契約是 wire 回應原樣（slug／topic／path）——
            // 組 core 型別會捏造 server 沒說的欄位，形狀凍結不允許。
            run.emit(render::new_from(
                &resp,
                NewDiscussionLines { slug: &resp.slug, topic: &resp.topic, path: Some(&resp.path) },
                run.options(*json),
            ));
        }
        DiscussCommands::Context { slug, json, .. } => {
            run.client().discussion_context(slug, &content())?;
            run.emit(render::context(slug, run.options(*json)));
        }
        DiscussCommands::AddRound { slug, mode, json, .. } => {
            let round = run.client().discussion_add_round(slug, mode, &content())?.round;
            run.emit(render::add_round(
                &RecordedRound { slug, round: round as usize, mode },
                run.options(*json),
            ));
        }
        DiscussCommands::Conclude { slug, hold, json, .. } => {
            let resp = run.client().discussion_conclude(slug, &content(), *hold)?;
            run.emit(render::conclude(
                &Concluded {
                    slug,
                    restale_flagged: &resp.restale_flagged,
                    auto_archived: resp.auto_archived,
                    held: resp.held,
                    closing_error: None,
                },
                run.options(*json),
            ));
        }
        DiscussCommands::Archive { slug, json } => {
            let archived_to = run.client().discussion_archive(slug)?.archived_to;
            run.emit(render::archive(slug, &archived_to, run.options(*json)));
        }
        DiscussCommands::Restore { slug, json } => {
            // 回應轉成引擎的結果，交給和本機同一支輸出函式。
            let restored = run.client().restore_discussion(slug)?;
            let o = core::command::DiscussRestoreOutcome { slug: restored.slug, restored_from: restored.restored_from };
            run.emit(render::restored(&o, run.options(*json)));
        }
        DiscussCommands::SetCut { slug, cut, changes, json } => {
            // 回應轉成引擎的結果，交給和本機同一支輸出函式。
            let set = run.client().set_discussion_cut(slug, cut, changes)?;
            let o = core::command::DiscussSetCutOutcome {
                slug: set.slug,
                cut: set.cut,
                changes: set.changes,
                previous_changes: set.previous_changes,
                unpromoted: set.unpromoted,
                changed: set.changed,
            };
            run.emit(render::cut_set(&o, run.options(*json)));
        }
        DiscussCommands::Promote { slug, name, last, json } => {
            let change = run.client().discussion_promote(slug, name.as_deref(), *last)?.change;
            // 明文分歧（design D5）：新變更目錄是 store 端位置，remote 不印，
            // 與 `new change` 的 Path 行同一條裁定。
            run.emit(render::promote(
                &Promoted { slug, change: &change, path: None },
                run.options(*json),
            ));
        }
        DiscussCommands::Discard { slug, force, json } => {
            let slug = run.client().discard_discussion(slug, *force)?.slug;
            run.emit(render::discard(&slug, run.options(*json)));
        }
        DiscussCommands::Link { slug, change, json } => {
            let bound = run.client().link_discussion(slug, change)?;
            run.emit(render::bind(DiscussBind::Link, &bound.slug, &bound.change, run.options(*json)));
        }
        DiscussCommands::Seal { slug, change, last, json } => {
            let bound = run.client().seal_discussion(slug, change, *last)?;
            run.emit(render::bind(DiscussBind::Seal, &bound.slug, &bound.change, run.options(*json)));
        }
        DiscussCommands::Field(field) => run.edit_fields(FieldKind::Discussion, field)?,
    }
    Ok(())
}
/// The wire discussion summary reshaped into the engine's info type, so both
/// modes render (and serialize) it through one path.
fn to_discussion_info(d: &protocol_query::DiscussionInfo) -> core::discuss::DiscussionInfo {
    // wire DTO 帶 promotedTo／concluded／hold（缺席＝舊 server，視同未保留）；
    // board_rank 不上鏈，取預設。CLI 不顯示 hold，映過來只為 head 與 fs 模式同形。
    let mut head = core::discuss::DiscussionHead::default();
    head.promoted_to = d.promoted_to.clone();
    head.hold = d.hold.unwrap_or(false);
    core::discuss::DiscussionInfo {
        slug: d.slug.clone(),
        topic: d.topic.clone(),
        status: d.status.clone(),
        rounds: d.rounds,
        created: d.created.clone(),
        created_by: d.created_by.clone(),
        created_by_id: d.created_by_id.clone(),
        modified_at: d.modified_at.clone(),
        kind: d.kind.clone(),
        path: d.path.clone(),
        archived: d.archived,
        fields: d.fields.clone(),
        concluded: d.concluded.unwrap_or(false),
        head,
    }
}
