//! 唯讀查詢：桌面 command 的資料來源。
//!
//! 每個函式吃專案 `root`，經內嵌 core 回傳與對應 CLI `--json` 同形狀的 payload。
//! 非 speclink 專案目錄時回傳明確的空狀態（空清單／None），不 panic。

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use speclink_core::station::{self, ArchivedOutcome, Freshness, Station, StationId, StationProgress, StationStatus, REVIEW, VERIFY};
use speclink_core::store::Store;

use crate::init_core_context;

/// 清單項上的排程欄位鍵（camelCase，與引擎 plan 列同名；spec client-protocol「變更清單的
/// 排程欄位」「remote 變更清單的排程欄位」）：本機與 remote 清單都照這份清單從 plan 列逐鍵
/// 搬運，兩邊的測試也共用——加欄位只改這裡。
pub const PLAN_FIELDS: &[&str] =
    &["wave", "blockedBy", "dependsOn", "overlaps", "requirementOverlap", "archiveAfter"];

/// 對應 `speclink list --json`：`{ "changes": [ … ] }` 加頂層 `planError`、`next`、`unpromotedCuts`。
/// 非專案回傳同形的空清單：前端的 ChangeListPayload 四鍵都是必填。
pub fn list_changes_at(root: &Path) -> Value {
    let Some(ctx) = init_core_context(root) else {
        return json!({ "changes": [], "planError": null, "next": null, "unpromotedCuts": [] });
    };
    // Worktree 觀察面：與 CLI list 同一組閘門與 payload 落點（design D6）。
    // 政策關、非主 checkout、git 不可用 → facts 為空，讀寫與 payload 與此功能
    // 出現前完全相同。
    let facts = crate::facts_for(&ctx);
    let overlaid = overlay_store(&ctx, &facts);
    let store: &dyn Store = if facts.is_empty() { &ctx.store } else { &overlaid };
    // 顯示序＝引擎 plan 的配置順序（design D1）：同一份 overlay 後的 store，與 CLI
    // plan 同一聚合面；成環時退回基底序，排程欄位缺席（dependsOn 除外）、planError
    // 帶成環訊息。
    let (changes, plan) = board_order(store);
    let plan_row = |name: &str| {
        plan.as_ref()
            .ok()
            .and_then(|plan| plan.changes.iter().find(|p| p.name == name))
    };
    // 桌面 payload 在 CLI 同形項上疊加生命週期標記欄位（parity 紅線：CLI 的
    // changes_json 本身不動）。meta 類欄位取自 list_changes 已解析的 meta；
    // whyExcerpt 例外——另讀各 change 的 proposal.md 首段（描述列資料源）。
    let items: Vec<Value> = speclink_core::listing::changes_json_with(
        store,
        &changes,
        &speclink_host::worktree::payload_objects(&facts),
    )
        .iter()
        .zip(changes.iter())
        .map(|(item, c)| {
            let mut v = serde_json::to_value(item).unwrap_or_else(|_| json!({}));
            v["startedAt"] = json!(c.meta.started_at);
            v["startedBy"] = json!(c.meta.started_by);
            v["startedWith"] = json!(c.meta.started_with);
            v["createdBy"] = json!(c.meta.created_by);
            v["created"] = json!(c.meta.created);
            v["fromDiscussions"] = json!(c.meta.from_discussions());
            // 「待重新反映」徽章的資料源：恆存在（空陣列＝無旗標），供看板卡片渲染。
            v["restaleFrom"] = json!(c.meta.restale_from());
            // 變更卡描述列的資料源：恆存在 key（缺件為 null），前端對 null 隱藏描述列。
            v["whyExcerpt"] =
                json!(store.read_artifact(&c.name, "proposal.md").as_deref().and_then(speclink_core::listing::why_excerpt));
            // 審查狀態（spec client-protocol「變更清單的審查狀態欄位」；design D6）：
            // 工單存在 → inReview；否則以 core 失效純函式重算凍結度（有工作樹的
            // client 端）——Fresh → reviewed、Stale → reviewedStale、Unknown（無章）
            // → none。章存在時附 reviewedAt／reviewedBy。
            // 內容指紋錨讀的是 repo 任意程式檔、不是 artifact——overlay 幫不上，
            // 逐 change 解析讀取根（design D2）：有 worktree 映射讀該副本，
            // 否則讀主 checkout。任務錨已走 overlay，兩錨自此同源；解析含
            // 存在性回退（worktree_root_for），與 overlay 的 of() 同步。
            let scope_root = crate::worktree_root_for(&ctx, &facts, &c.name)
                .unwrap_or(ctx.workspace.root.as_path());
            // 兩站的失效判定共用這一個閉包，同一 scope 檔會被問兩次——快取
            // 單次讀取，避免大型 binary 資產在列表這條熱路徑被重複整檔讀入。
            let read_cache =
                std::cell::RefCell::new(std::collections::HashMap::<String, Option<Vec<u8>>>::new());
            let read_file = |p: &str| {
                read_cache
                    .borrow_mut()
                    .entry(p.to_string())
                    .or_insert_with(|| speclink_core::util::read_bytes_opt(&scope_root.join(p)))
                    .clone()
            };
            // 失效判定吃兩組計數（寫碼任務錨）——`[M]` 手測任務的勾選不打黃卡片。
            let counts = speclink_core::tasks::counts_for(store, &c.name);
            // 寫碼進度三欄（spec client-protocol「變更清單的寫碼進度欄位」）：
            // 「待手測」章的資料源，與失效判定共用這一份雙組計數——呈現層不另
            // 行過濾 `[M]`。CLI 的 changes_json 不含這三欄。
            v["codeTotal"] = json!(counts.code_total);
            v["codeComplete"] = json!(counts.code_complete);
            v["codeRemaining"] = json!(counts.code_remaining);
            // 階段與建立者識別（spec client-protocol「桌面清單與單一變更資料帶階段、
            // 建立者識別、就緒日與修改時間」）：階段用引擎的同一條規則，壞 metadata 的
            // 項目不給（前端退回自己推導）；沒有識別時 createdById 是 null。
            if c.meta_error.is_none() {
                v["stage"] = json!(speclink_core::model::stage_of(
                    counts.complete,
                    counts.total,
                    c.meta.started_at.is_some()
                ));
            }
            v["createdById"] = json!(c.meta.created_by_id);
            // 驗證狀態（spec client-protocol「變更清單的驗證狀態欄位」；design
            // D5）與審查狀態同構且互不遮蔽——兩站可各自獨立進行與蓋章，故各判各的，
            // 共用同一份四態判定（[`station_view`]，remote 清單也走它）與同一個讀取根。
            for st in [&REVIEW, &VERIFY] {
                // The board shows no rounds: an open ticket is known by its existence alone.
                let ticket = store.artifact_exists(&c.name, st.doc).then_some(station::OpenTicket { rounds: None });
                let status = station::status(st, &c.meta, ticket);
                let view = station_view(&status, &counts, Some(&read_file));
                if let Some(item) = v.as_object_mut() {
                    put_station_fields(item, st, &status, view);
                }
            }
            // 排程欄位（spec client-protocol「變更清單的排程欄位」）：照 PLAN_FIELDS
            // 從引擎 plan 列逐鍵照搬，不在呈現層另算；壞 meta（plan 的 skipped）的項
            // 沒有這組鍵，卡片因欄位缺席自動不顯示章。成環時 dependsOn 以外的排程鍵
            // 缺席，dependsOn 仍給 meta 的宣告原文（與 plan 列同一來源）——排程分頁
            // 靠它讓使用者移除成環的前置。
            if let Some(row) = plan_row(&c.name) {
                let row = serde_json::to_value(row).unwrap_or_else(|_| json!({}));
                for &key in PLAN_FIELDS {
                    if let Some(value) = row.get(key) {
                        v[key] = value.clone();
                    }
                }
            } else if plan.is_err() && c.meta_error.is_none() {
                v["dependsOn"] = json!(c.meta.depends_on());
            }
            v
        })
        .collect();
    // 頂層的 next 與 unpromotedCuts（spec client-protocol「變更清單的排程欄位」）取自
    // 同一次 plan 計算；成環時為 null 與空陣列。
    match plan {
        Ok(plan) => json!({
            "changes": items,
            "planError": null,
            "next": plan.next,
            "unpromotedCuts": plan.unpromoted_cuts,
        }),
        Err(e) => json!({
            "changes": items,
            "planError": e.to_string(),
            "next": null,
            "unpromotedCuts": [],
        }),
    }
}

/// 一個品質站在卡片上的四態（station-status-and-landing D7）：本機與 remote 的清單
/// 共用這一份判定，差別只在關卡的事實從哪裡來、有沒有工作樹可讀。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationView {
    /// 沒有工單也沒有章。
    None,
    /// 有未結的工單。
    InProgress,
    /// 已蓋章，章的兩個錨都還成立。
    Stamped,
    /// 已蓋章，其後任務數或 scope 內的檔案有變。
    StampedStale,
}

impl StationView {
    /// 清單項 `reviewStatus`／`verifyStatus` 的字串。
    pub fn status_str(self, st: &Station) -> &'static str {
        match (st.id, self) {
            (_, StationView::None) => "none",
            (StationId::Review, StationView::InProgress) => "inReview",
            (StationId::Review, StationView::Stamped) => "reviewed",
            (StationId::Review, StationView::StampedStale) => "reviewedStale",
            (StationId::Verify, StationView::InProgress) => "inVerify",
            (StationId::Verify, StationView::Stamped) => "verified",
            (StationId::Verify, StationView::StampedStale) => "verifiedStale",
        }
    }
}

/// 已封存項 `reviewStatus`／`verifyStatus` 的字串。結局由引擎判定（本機的封存快取）或
/// 由線上回應給（remote 的已封存清單），字串只有這一份。
pub fn archived_status_str(st: &Station, outcome: ArchivedOutcome) -> &'static str {
    match (st.id, outcome) {
        (_, ArchivedOutcome::None) => "none",
        (StationId::Review, ArchivedOutcome::Stamped) => "reviewed",
        (StationId::Review, ArchivedOutcome::NotPassed) => "reviewedNotPassed",
        (StationId::Verify, ArchivedOutcome::Stamped) => "verified",
        (StationId::Verify, ArchivedOutcome::NotPassed) => "verifiedNotPassed",
    }
}

/// 從關卡的事實算出四態。`status` 是本機讀到的或線上回應給的同一種事實；`counts` 是
/// 目前的任務數；`read_file` 讀工作樹裡 scope 檔的現值——沒有工作樹（remote 專案沒有
/// checkout）時給 `None`，只比任務錨。失效規則是引擎的 [`StationStatus::freshness`]，這裡不另寫。
pub fn station_view(
    status: &StationStatus,
    counts: &speclink_core::tasks::Counts,
    read_file: station::ScopeReader<'_>,
) -> StationView {
    match status.progress {
        StationProgress::None => StationView::None,
        // 帶著工單封存只出現在已封存的變更；看板與清單只放進行中的變更，這裡照工單未結看。
        StationProgress::InProgress | StationProgress::NotPassed => StationView::InProgress,
        StationProgress::Stamped => match status.freshness(counts, read_file) {
            Freshness::Stale => StationView::StampedStale,
            Freshness::Fresh | Freshness::Unknown => StationView::Stamped,
        },
    }
}

/// 把一個站的狀態寫進清單項：`reviewStatus`（驗證站是 `verifyStatus`），章存在時另有
/// `reviewedAt`、`reviewedBy`（驗證站是 `verifiedAt`、`verifiedBy`）。本機與 remote
/// 的清單項同形，看板卡片讀同一組鍵。沒有章時這兩個鍵不存在。
pub fn put_station_fields(
    item: &mut serde_json::Map<String, Value>,
    st: &Station,
    status: &StationStatus,
    view: StationView,
) {
    item.insert(format!("{}Status", st.noun), json!(view.status_str(st)));
    let (at, by) = (format!("{}At", st.meta_prefix), format!("{}By", st.meta_prefix));
    if matches!(view, StationView::Stamped | StationView::StampedStale) {
        item.insert(at, json!(status.stamped_at));
        item.insert(by, json!(status.stamped_by));
    } else {
        // 同一項被重寫成沒有章的狀態時（remote 的第二步），先前的章欄位不留下。
        item.remove(&at);
        item.remove(&by);
    }
}

/// 批次入口的讀取 store（design D2）：每個有映射的 change，其 artifact 讀取轉向
/// 該 worktree 副本，其餘讀取與全部寫入直通主 store。一次處理全部 change 的入口
/// （看板清單、全文搜尋）共用這一組裝，不逐 change 重建 context——那會對每個
/// change 各 spawn 一次 git，刷新代價過高。
pub(crate) fn overlay_store<'a>(
    ctx: &'a crate::ProjectContext,
    facts: &speclink_host::worktree::WorktreeFacts,
) -> speclink_host::worktree::WorktreeOverlay<'a> {
    speclink_host::worktree::WorktreeOverlay::new(
        &ctx.store,
        facts
            .iter()
            .map(|(name, e)| {
                let store: Box<dyn Store> =
                    Box::new(speclink_fs::FsStore::new(&e.path, &ctx.workspace.spec_dir_name));
                (name.clone(), store)
            })
            .collect(),
    )
}

/// worktree 掛著時，這個 change 的破壞性動詞要擋下來（design D7）。
///
/// 封存或退回會動主 checkout 的 change 目錄，但真正的工作在 worktree 副本裡——
/// 擋下比事後對帳便宜。唯讀面（抽屜、檢視、diff）不經此關。政策關閉、非主
/// checkout 或 git 不可用時無映射，一律放行。
///
/// 守門有意採 facts 原值、不跟隨 `worktree_root_for` 的存在性回退：副本目錄
/// 剛消失的競態窗口內，對破壞性動詞寧可多擋一次，也不放行。
pub(crate) fn refuse_if_worktree_is_open(
    ctx: &crate::ProjectContext,
    change: &str,
) -> Result<(), String> {
    let facts = crate::facts_for(ctx);
    match facts.get(change) {
        None => Ok(()),
        Some(entry) => Err(format!(
            "{change} 正在 worktree（{}）中進行，請先執行 speclink-worktree-merge 收尾再操作。",
            entry.branch
        )),
    }
}

/// 看板要跟著動的所有路徑，第一項恆為 spec 目錄本身（既有監看目標）。
///
/// worktree 流程下，進度寫在別的資料夾：各 worktree 副本的 change 目錄。再加上
/// 主 repo 的 `.git/worktrees/`，worktree 的增減本身也會觸發刷新，卡片標示才會
/// 隨 merge 收尾退場。登記簿要到第一個 worktree 建立才存在，此前以 `.git`
/// 目錄本身代位（監看層對它非遞迴掛載）——等登記簿出生的事件驅動重掛。
/// 非專案或非 git repo 時只回 spec 目錄一項——監看範圍與此功能出現前相同。
pub fn watch_targets_at(root: &Path) -> Vec<PathBuf> {
    let Some(ctx) = init_core_context(root) else {
        return Vec::new();
    };
    let mut targets = vec![ctx.workspace.spec_dir()];
    let facts = crate::facts_for(&ctx);
    for (change, entry) in &facts {
        targets.push(
            entry
                .path
                .join(&ctx.workspace.spec_dir_name)
                .join("changes")
                .join(change),
        );
    }
    let git_dir = ctx.workspace.root.join(".git");
    let registry = git_dir.join("worktrees");
    if registry.is_dir() {
        targets.push(registry);
    } else if git_dir.is_dir() {
        targets.push(git_dir);
    }
    targets
}

/// 看板的基底序（design D2；spec「看板卡片順序以 board_rank 欄位為真相」）：引擎
/// plan 的基底序（階段 → rank → 缺 rank 者依被依賴數、task 數、created → 名稱），
/// 由引擎提供、不在這裡另抄排序鍵；壞 meta 的卡不在其中，依名稱接在後面。plan 成環
/// 時的退回序就是它。CLI 的 `speclink list --json` 排序不經此路徑，逐位元不變。
pub(crate) fn board_sorted_changes(store: &dyn Store) -> Vec<speclink_core::model::Change> {
    let basis = speclink_core::plan::basis_order(store);
    let mut changes = speclink_core::model::list_changes(store);
    // list_changes 已依名稱排序，穩定排序讓不在基底序裡的壞 meta 卡維持名稱序。
    changes.sort_by_key(|c| basis.iter().position(|n| n == &c.name).unwrap_or(usize::MAX));
    changes
}

/// 看板顯示序（design D1）：引擎 `plan::board_order` 給的順序（plan 的配置順序，成環時
/// 退回基底序），壞 meta（plan 的 skipped）的卡接在後面維持基底序。拖排的欄序由引擎
/// `plan::move_rank` 從同一個順序算出，畫面順序與補章派發序同源。
pub(crate) fn board_order(
    store: &dyn Store,
) -> (
    Vec<speclink_core::model::Change>,
    Result<speclink_core::plan::Plan, speclink_core::plan::PlanError>,
) {
    let shown = speclink_core::plan::board_order(store);
    let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
    let changes = plan_placed(board_sorted_changes(store), &shown, |c| c.name.as_str());
    (changes, speclink_core::plan::compute(store))
}

/// 看板顯示序的排列規則（design D1；add-change-plan-remote D5／D6）：`placed`（plan 的配置
/// 序）列到的項照其順序在前，其餘維持 `basis` 原序接在後面；`placed` 裡 basis 沒有的名稱
/// 略過。本地（basis＝基底序）與 remote（basis＝server 回傳序）的清單與拖排共用這一條。
pub fn plan_placed<T>(mut basis: Vec<T>, placed: &[&str], name_of: impl Fn(&T) -> &str) -> Vec<T> {
    let mut ordered = Vec::with_capacity(basis.len());
    for name in placed {
        if let Some(i) = basis.iter().position(|item| name_of(item) == *name) {
            ordered.push(basis.remove(i));
        }
    }
    ordered.append(&mut basis);
    ordered
}

/// 對應 `speclink list --specs --json`：`{ "specs": … }`。非專案回傳 `{ "specs": [] }`。
pub fn list_specs_at(root: &Path) -> Value {
    let Some(ctx) = init_core_context(root) else {
        return json!({ "specs": [] });
    };
    let store: &dyn Store = &ctx.store;
    // 桌面 payload 在 CLI 同形項上疊加呈現層輔助欄位（design D2、spec-archive-drawer
    // design D4；parity 紅線：CLI 的 specs_json_items 本身不動）。mtime 不可得時不插
    // key；規格卡欄位恆存在（不可讀／缺席檔案為 0／null，清單照常回傳）。
    let mut specs = speclink_core::listing::specs_json_items(store, false);
    if let Value::Array(items) = &mut specs {
        for item in items {
            let Some(id) = item["id"].as_str().map(str::to_string) else { continue };
            if let Some(date) = modified_date(&store.canonical_spec_path(&id)) {
                item["modifiedAt"] = json!(date);
            }
            let doc = store.read_canonical_spec(&id);
            // 需求數與 Purpose 摘要的規則只有一份，在 speclink-core
            // （spec-list-detail-fields D6）；不可讀的規格與空文字同值（0／null）。
            let detail = speclink_core::listing::spec_detail(doc.as_deref().unwrap_or_default());
            item["requirementCount"] = json!(detail.requirement_count);
            item["purposeTbd"] = json!(purpose_is_placeholder(detail.purpose_excerpt.as_deref()));
            item["purposeExcerpt"] = json!(detail.purpose_excerpt);
            item["traceCount"] = json!(doc.as_deref().map_or(0, trace_count));
        }
    }
    json!({ "specs": specs })
}

/// Purpose 摘要是封存流程留下的佔位文字（前端改顯「Purpose 待補」）。佔位前綴的
/// 單一定義在 speclink-core：產生器與偵測共用同一常數。本機與遠端的規格清單項
/// 共用這一個判斷；沒有摘要時為 false。
pub fn purpose_is_placeholder(purpose_excerpt: Option<&str>) -> bool {
    purpose_excerpt.is_some_and(|p| p.starts_with(speclink_core::model::PURPOSE_TBD_PREFIX))
}

/// 全文 `@trace` 註解區塊內 `source:` 值的去重數（同一變更多次溯源計一次）。
fn trace_count(doc: &str) -> usize {
    let mut sources = std::collections::HashSet::new();
    let mut in_trace = false;
    for line in doc.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<!-- @trace") {
            in_trace = true;
            continue;
        }
        if in_trace {
            if let Some(src) = trimmed.strip_prefix("source:") {
                sources.insert(src.trim().to_string());
            }
            if trimmed.ends_with("-->") {
                in_trace = false;
            }
        }
    }
    sources.len()
}

/// 檔案 mtime 衍生的本地日期（YYYY-MM-DD）；metadata 或 mtime 不可得時 `None`。
pub(crate) fn modified_date(path: &Path) -> Option<String> {
    let mtime = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(chrono::DateTime::<chrono::Local>::from(mtime).format("%Y-%m-%d").to_string())
}

/// 對應 `speclink status --change <name> --json`（`StatusReport` 序列化）。
/// change 不存在或非專案時回傳 `Err` 附訊息。
pub fn status_at(root: &Path, change: &str) -> Result<Value, String> {
    let ctx = crate::context_for_change(root, change)
        .ok_or_else(|| format!("not a speclink project: {}", root.display()))?;
    let store: &dyn Store = &ctx.store;
    let change = store
        .find_change(change)
        .ok_or_else(|| format!("change not found: {change}"))?;
    let schema = resolve_schema(&ctx.workspace, &change.meta.schema_name())?;
    let report = speclink_core::status::build(store, &change, &schema);
    serde_json::to_value(&report).map_err(|e| e.to_string())
}

/// 讀取一個 change 的 artifact markdown。`artifact` 為 output path（如 `proposal.md`、
/// `design.md`、`specs/<cap>/spec.md`，同 status 的 `outputPath`）。無則 `None`。
///
/// 邊界防護：`change`／`artifact` 含路徑穿越（`..`）或絕對路徑時視為無效回傳 `None`，
/// 不讓拼接後的路徑逃出 change 目錄讀取任意檔案。
pub fn document_at(root: &Path, change: &str, artifact: &str) -> Option<String> {
    if !is_safe_path_param(change) || !is_safe_path_param(artifact) {
        return None;
    }
    let ctx = crate::context_for_change(root, change)?;
    ctx.store.read_artifact(change, artifact)
}

/// 一份文件在磁碟上的位置（詳情頁「開啟 ▾」，desktop-detail-page design D4）：絕對路徑，
/// 與相對所在 checkout 根的路徑（正斜線；選單首列與失敗 toast 的主詞）。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DocumentLocation {
    pub path: String,
    pub relative: String,
}

impl DocumentLocation {
    pub(crate) fn within(root: &Path, path: PathBuf) -> DocumentLocation {
        let relative = speclink_core::util::to_slash(path.strip_prefix(root).unwrap_or(&path));
        DocumentLocation { path: path.to_string_lossy().into_owned(), relative }
    }
}

/// change artifact 的磁碟位置——與 [`document_at`] 同一套解析：綁 worktree 時為 worktree
/// 副本、spec 目錄名取自專案設定。不檢查檔案存在（缺檔由 opener 回報）；含路徑穿越的
/// 參數回 `None`。
pub fn document_location_at(root: &Path, change: &str, artifact: &str) -> Option<DocumentLocation> {
    if !is_safe_path_param(change) || !is_safe_path_param(artifact) {
        return None;
    }
    let ctx = crate::context_for_change(root, change)?;
    let path = ctx.store.layout().artifact_path(change, artifact);
    Some(DocumentLocation::within(&ctx.workspace.root, path))
}

/// 正式規格 spec.md 的磁碟位置（規格詳情頁「開啟 ▾」）——與 [`spec_document_at`] 同一個
/// store，spec 目錄名取自專案設定。不檢查檔案存在；含路徑穿越的參數回 `None`。
pub fn spec_location_at(root: &Path, capability: &str) -> Option<DocumentLocation> {
    if !is_safe_path_param(capability) {
        return None;
    }
    let ctx = init_core_context(root)?;
    let path = ctx.store.layout().canonical_spec(capability);
    Some(DocumentLocation::within(&ctx.workspace.root, path))
}

/// 已封存 change 的 artifact 磁碟位置（已封存詳情頁「開啟 ▾」）——與
/// [`archived_document_at`] 同一個 store；`artifact` 為 output path，逐段接在封存目錄下。
/// 不檢查檔案存在；含路徑穿越的參數回 `None`。
pub fn archived_document_location_at(
    root: &Path,
    dated_name: &str,
    artifact: &str,
) -> Option<DocumentLocation> {
    if !is_safe_path_param(dated_name) || !is_safe_path_param(artifact) {
        return None;
    }
    let ctx = init_core_context(root)?;
    let dir = ctx.store.layout().archived_change_dir(dated_name);
    let path = artifact.split('/').fold(dir, |p, c| p.join(c));
    Some(DocumentLocation::within(&ctx.workspace.root, path))
}

/// 讀取一個 capability 的正式規格 spec.md。無則 `None`。含路徑穿越的 `capability` 回傳 `None`。
pub fn spec_document_at(root: &Path, capability: &str) -> Option<String> {
    if !is_safe_path_param(capability) {
        return None;
    }
    let ctx = init_core_context(root)?;
    ctx.store.read_canonical_spec(capability)
}

/// 列出一個 change 的 delta capability 名（供規格分頁載入 specs/<cap>/spec.md）。
pub fn change_capabilities_at(root: &Path, change: &str) -> Vec<String> {
    if !is_safe_path_param(change) {
        return Vec::new();
    }
    match crate::context_for_change(root, change) {
        Some(ctx) => ctx.store.delta_capabilities(change),
        None => Vec::new(),
    }
}

/// 讀取一個已封存 change 的 artifact 原文（dated_name 如 `2026-07-04-old`，
/// artifact 為 output path）。缺件或不存在回 `None`；路徑穿越參數一律拒絕。
pub fn archived_document_at(root: &Path, dated_name: &str, artifact: &str) -> Option<String> {
    if !is_safe_path_param(dated_name) || !is_safe_path_param(artifact) {
        return None;
    }
    let ctx = init_core_context(root)?;
    ctx.store.read_archived_artifact(dated_name, artifact)
}

/// 列出一個已封存 change 的 delta capability 名（供唯讀規格分頁載入）。
pub fn archived_capabilities_at(root: &Path, dated_name: &str) -> Vec<String> {
    if !is_safe_path_param(dated_name) {
        return Vec::new();
    }
    match init_core_context(root) {
        Some(ctx) => ctx.store.archived_delta_capabilities(dated_name),
        None => Vec::new(),
    }
}

/// 工單分頁的資料（spec desktop-app「詳情抽屜的工單分頁」）：[`ticket_payload`] 的形狀，
/// 每輪與 CLI `<station> show --json` 的 `rounds` 項同形（design D1）。`station` 為
/// `review`／`verify`，其他值回 `None`；無工單、change 不存在或工單格式壞掉皆回
/// `None`——面板顯示空態而非錯誤（design D2）。經 [`crate::context_for_change`]
/// 取 store，有 worktree 映射時讀副本，與抽屜其他文件同源。
pub fn station_ticket_at(root: &Path, change: &str, station: &str) -> Option<Value> {
    if !is_safe_path_param(change) {
        return None;
    }
    let st = station_by_noun(station)?;
    let ctx = crate::context_for_change(root, change)?;
    ticket_json_parsed(st, &ctx.store.read_artifact(change, st.doc)?)
}

/// 已封存 change 帶走的工單（spec desktop-app「已封存抽屜的工單分頁」）：形狀與
/// `None` 語意同 [`station_ticket_at`]，改讀封存目錄。
pub fn archived_station_ticket_at(root: &Path, dated_name: &str, station: &str) -> Option<Value> {
    if !is_safe_path_param(dated_name) {
        return None;
    }
    let st = station_by_noun(station)?;
    let ctx = init_core_context(root)?;
    ticket_json_parsed(st, &ctx.store.read_archived_artifact(dated_name, st.doc)?)
}

/// 工單原文 → D1 形狀：遠端封存文件只拿得到原文，殼層以此解析。站別未知或
/// 格式壞掉回 `None`。
pub fn ticket_json_from_text(station: &str, text: &str) -> Option<Value> {
    ticket_json_parsed(station_by_noun(station)?, text)
}

/// D1 形狀：每輪交引擎 `Round::to_json`——與 CLI `--json` 同一份序列化，只是不帶
/// `change`／`lastRound`（前端取陣列末項）。
pub fn ticket_json(ticket: &station::Ticket) -> Value {
    ticket_payload(ticket.rounds.iter().map(station::Round::to_json).collect::<Vec<_>>())
}

/// 工單資料的唯一組裝處：`{ "rounds": [ … ], "reviewBaselineSmells": [ … ] }`。本機與
/// 封存經 [`ticket_json`] 傳入引擎序列化的輪次；遠端活工單由殼層直接傳入 server 回的
/// 輪次（同形）。`reviewBaselineSmells` 取自引擎常數，兩站都帶（套用規則列的展開清單）。
pub fn ticket_payload(rounds: impl serde::Serialize) -> Value {
    json!({ "rounds": rounds, "reviewBaselineSmells": speclink_core::skills::REVIEW_BASELINE_SMELLS })
}

fn ticket_json_parsed(st: &station::Station, text: &str) -> Option<Value> {
    station::parse_ticket(st, text).ok().map(|ticket| ticket_json(&ticket))
}

/// 站別的 CLI 詞（`review`／`verify`）→ 站別常數；只認這兩個值。殼層的遠端
/// 模組也拿它守門：未知站別在拼 URL 或選封存文件名之前就擋下。
pub fn station_by_noun(noun: &str) -> Option<&'static station::Station> {
    [&REVIEW, &VERIFY].into_iter().find(|st| st.noun == noun)
}

/// 拒絕會逃出目標目錄的路徑參數：`..` 段、絕對路徑、Windows 磁碟前綴。
pub(crate) fn is_safe_path_param(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    if s.starts_with('/') || s.starts_with('\\') || s.contains(':') {
        return false;
    }
    !s.split(['/', '\\']).any(|seg| seg == "..")
}

/// 只有一段的名稱（變更、討論、手冊頁）：不是空的、不含路徑分隔與 `:`，也不是 `..`。
pub fn is_single_segment(name: &str) -> bool {
    is_safe_path_param(name) && !name.contains(['/', '\\'])
}

fn resolve_schema(
    ws: &speclink_core::workspace::Workspace,
    name: &str,
) -> Result<speclink_core::schema::Schema, String> {
    match speclink_core::schema::resolve_with(Some(ws), Some(&speclink_host::context::global_config_dir()), name) {
        Some(Ok(s)) => Ok(s),
        Some(Err(e)) => Err(e),
        None => Err(speclink_core::schema::not_found_msg(name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testfixture::FixtureRoot;

    const OLD_META: &str = "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: momo\ncreated_with: claude\n";
    const STARTED_META: &str = "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: momo\ncreated_with: claude\nstarted_at: 2026-07-06\nstarted_by: Worker <w@example.com>\nstarted_with: claude\n";

    #[test]
    fn list_changes_shape_matches_cli_and_includes_active_change() {
        let fx = FixtureRoot::new("q-list");
        fx.add_change("demo", OLD_META);
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        assert_eq!(arr.len(), 1);
        let item = &arr[0];
        for key in ["name", "status", "totalTasks", "completedTasks", "summary"] {
            assert!(item.get(key).is_some(), "change item missing camelCase key {key}");
        }
        assert_eq!(item["name"], "demo");
        assert_eq!(item["totalTasks"], 2);
        assert_eq!(item["completedTasks"], 1);
    }

    // --- spec client-protocol「變更清單的寫碼進度欄位」---

    #[test]
    fn list_changes_carries_code_progress_beside_the_full_counts() {
        // Scenario「清單項帶寫碼進度」：九個已勾寫碼任務＋一個未勾 `[M]`。
        let fx = FixtureRoot::new("q-code-progress");
        fx.add_change("demo", OLD_META);
        let mut md = String::from("## 1. Group\n\n");
        for i in 1..=9 {
            md.push_str(&format!("- [x] 1.{i} task\n"));
        }
        md.push_str("- [ ] [M] 手動驗證\n");
        fx.write("speclink/changes/demo/tasks.md", &md);
        let v = list_changes_at(fx.root());
        let item = &v["changes"][0];
        assert_eq!(item["codeTotal"], 9, "{item}");
        assert_eq!(item["codeComplete"], 9, "{item}");
        assert_eq!(item["codeRemaining"], 0, "{item}");
        // 既有欄位不變（`[M]` 仍計入全量）。
        assert_eq!(item["totalTasks"], 10);
        assert_eq!(item["completedTasks"], 9);
    }

    #[test]
    fn code_progress_mirrors_full_counts_without_manual_tasks() {
        let fx = FixtureRoot::new("q-code-progress-plain");
        fx.add_change("demo", OLD_META);
        let item = &list_changes_at(fx.root())["changes"][0];
        assert_eq!(item["codeTotal"], 2, "{item}");
        assert_eq!(item["codeComplete"], 1, "{item}");
        assert_eq!(item["codeRemaining"], 1, "{item}");
    }

    #[test]
    fn list_changes_carries_the_worktree_object_for_a_mapped_change() {
        // spec worktree-overlay「desktop 看板的 worktree 呈現」Scenario「卡片標示
        // 與抽屜資訊」：payload 帶 camelCase 的 path 與 branch（皆為字串）。
        let fx = FixtureRoot::new("q-list-wt");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");

        let v = list_changes_at(fx.root());
        let item = &v["changes"].as_array().expect("changes")[0];

        let worktree = item.get("worktree").expect("mapped change carries a worktree object");
        assert_eq!(worktree["branch"], "speclink/add-auth");
        assert_eq!(worktree["path"], wt.path().to_string_lossy().to_string());
        assert!(worktree["branch"].is_string() && worktree["path"].is_string());
    }

    #[test]
    fn watch_targets_cover_each_worktree_copy_and_the_worktree_registry() {
        // 進度寫在 worktree 副本裡，worktree 的增減寫在 .git/worktrees/——兩者都
        // 要監看，否則看板不會自動更新。
        let fx = FixtureRoot::new("q-watch-wt");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");

        let targets = watch_targets_at(fx.root());

        assert_eq!(targets[0], fx.root().join("speclink"), "第一項恆為 spec 目錄");
        let want_copy = wt.change_dir("add-auth");
        assert!(targets.contains(&want_copy), "須監看 worktree 副本的 change 目錄: {targets:?}");
        let want_registry = fx.root().join(".git").join("worktrees");
        assert!(targets.contains(&want_registry), "須監看 worktree 登記簿: {targets:?}");
        assert!(
            !targets.contains(&fx.root().join(".git")),
            "登記簿已存在時不需 .git 哨兵（避免多吞 git 雜訊）: {targets:?}"
        );
    }

    #[test]
    fn watch_targets_include_the_git_sentinel_before_the_first_worktree() {
        // 登記簿 .git/worktrees/ 要到第一個 worktree 建立才存在，而監看層會濾掉
        // 不存在的目錄——推導須以 .git（非遞迴哨兵）代位，等登記簿出生的事件
        // 驅動重掛，否則第一個 worktree 的新增永遠不會觸發看板刷新。
        let fx = FixtureRoot::new("q-watch-git-sentinel");
        fx.add_change("demo", OLD_META);
        let out = std::process::Command::new("git")
            .current_dir(fx.root())
            .args(["init", "-q", "-b", "main"])
            .output()
            .expect("run git");
        assert!(out.status.success(), "git init: {}", String::from_utf8_lossy(&out.stderr));

        let targets = watch_targets_at(fx.root());

        assert_eq!(targets[0], fx.root().join("speclink"), "第一項恆為 spec 目錄");
        assert!(
            targets.contains(&fx.root().join(".git")),
            "git repo 無 worktree 時須含 .git 哨兵: {targets:?}"
        );
        assert!(
            !targets.contains(&fx.root().join(".git").join("worktrees")),
            "登記簿尚不存在，不推導死路徑: {targets:?}"
        );
    }

    #[test]
    fn watch_targets_are_just_the_spec_dir_without_worktrees() {
        let fx = FixtureRoot::new("q-watch-plain");
        fx.add_change("demo", OLD_META);
        assert_eq!(watch_targets_at(fx.root()), vec![fx.root().join("speclink")]);
    }

    #[test]
    fn watch_targets_are_empty_outside_a_project() {
        assert!(watch_targets_at(&crate::testfixture::fresh_non_project_dir("query-watch")).is_empty());
    }

    #[test]
    fn drawer_documents_come_from_the_worktree_copy() {
        // spec worktree-overlay「desktop 看板的 worktree 呈現」：抽屜各分頁的文件
        // 原文與計數同源——計數已走 overlay，原文也必須來自同一份副本。
        let fx = FixtureRoot::new("q-doc-wt");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        let wt_change = wt.change_dir("add-auth");
        std::fs::write(wt_change.join("tasks.md"), TASKS_ALL_DONE).unwrap();
        std::fs::write(wt_change.join("design.md"), "## Context\n\nworktree 版設計。\n").unwrap();
        std::fs::create_dir_all(wt_change.join("specs").join("cap-wt")).unwrap();
        std::fs::write(
            wt_change.join("specs").join("cap-wt").join("spec.md"),
            "## ADDED Requirements\n",
        )
        .unwrap();

        let tasks = document_at(fx.root(), "add-auth", "tasks.md").expect("tasks.md 可讀");
        assert!(tasks.contains("- [x] 1.1"), "任務分頁原文須取 worktree 現值: {tasks}");
        assert_eq!(
            document_at(fx.root(), "add-auth", "design.md").as_deref(),
            Some("## Context\n\nworktree 版設計。\n"),
            "只存在於 worktree 的文件也要讀得到"
        );
        assert_eq!(
            change_capabilities_at(fx.root(), "add-auth"),
            vec!["cap-wt"],
            "規格分頁清單同源 worktree"
        );
    }

    #[test]
    fn worktree_context_is_built_directly_without_discovery() {
        // 審查 finding（Round 1）：定根不得走 discovery——向上探索在極端情境會走出
        // worktree、落到祖先目錄的別的專案；副本的 .speclink.yaml 損壞時也不得靜默
        // 回讀主 checkout。映射條件只看「change 目錄可讀」，成立就以 worktree 路徑
        // ＋主 checkout 的 spec 目錄名直接建構（與 overlay 的組裝同款）。
        let fx = FixtureRoot::new("q-wt-direct");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        std::fs::write(wt.path().join(".speclink.yaml"), ": : broken [yaml\n").unwrap();
        std::fs::write(
            wt.change_dir("add-auth").join("tasks.md"),
            TASKS_ALL_DONE,
        )
        .unwrap();

        let doc = document_at(fx.root(), "add-auth", "tasks.md").expect("tasks.md 可讀");
        assert!(doc.contains("- [x] 1.1"), "直接組裝、不受副本 app config 影響: {doc}");
    }

    #[test]
    fn status_report_comes_from_the_worktree_copy() {
        // 同一需求的狀態報告面：design.md 只存在於 worktree 副本時，該 artifact
        // 的狀態為 done（讀主 checkout 會停在未完成）。
        let fx = FixtureRoot::new("q-status-wt");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        std::fs::write(
            wt.change_dir("add-auth").join("design.md"),
            "## Context\n\nworktree 版設計。\n",
        )
        .unwrap();

        let report = status_at(fx.root(), "add-auth").expect("status ok");
        let design = report["artifacts"]
            .as_array()
            .expect("artifacts array")
            .iter()
            .find(|a| a["id"] == "design")
            .expect("design artifact listed")
            .clone();
        assert_eq!(design["status"], "done", "狀態報告須反映 worktree 副本: {report}");
        assert!(
            !fx.root().join("speclink/changes/add-auth/design.md").exists(),
            "主 checkout 確實沒有這份文件（測試前提）"
        );
    }

    #[test]
    fn every_read_entry_falls_back_to_the_main_checkout_when_the_policy_is_off() {
        // design D4 紅線：三道閘門任一不成立時 facts 為空——這裡關掉 worktree 政策，
        // worktree 副本明明有更新的內容，全部讀取面仍須讀主 checkout（＝此功能出現
        // 前的行為）。
        let fx = FixtureRoot::new("q-policy-off");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        fx.write("speclink/config.yaml", "schema: spec-driven\nworktree: false\n");
        let wt_change = wt.change_dir("add-auth");
        std::fs::write(wt_change.join("tasks.md"), TASKS_ALL_DONE).unwrap();
        std::fs::write(wt_change.join("design.md"), "## Context\n\n只在 worktree。\n").unwrap();

        let v = list_changes_at(fx.root());
        let item = &v["changes"].as_array().expect("changes")[0];
        assert_eq!(item["completedTasks"], 1, "計數回到主 checkout: {item}");
        assert!(item.get("worktree").is_none_or(Value::is_null), "政策關則無標示: {item}");
        assert!(
            document_at(fx.root(), "add-auth", "tasks.md").unwrap().contains("- [ ] 1.1"),
            "文件回到主 checkout"
        );
        assert!(document_at(fx.root(), "add-auth", "design.md").is_none(), "副本的新檔不外露");
        let report = status_at(fx.root(), "add-auth").expect("status ok");
        let design = report["artifacts"]
            .as_array()
            .expect("artifacts")
            .iter()
            .find(|a| a["id"] == "design")
            .expect("design listed")
            .clone();
        assert_ne!(design["status"], "done", "狀態報告回到主 checkout: {report}");
        assert!(
            crate::search::search_workspace_at(fx.root(), "只在 worktree")["hits"]
                .as_array()
                .expect("hits")
                .is_empty(),
            "搜尋不掃副本"
        );
    }

    #[test]
    fn reads_fall_back_to_the_main_checkout_once_the_worktree_is_removed() {
        // design D4：facts 每次現取、不快取——worktree 移除後的下一次呼叫即回讀
        // 主 checkout，沒有 stale 視窗。
        let fx = FixtureRoot::new("q-wt-removed");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        std::fs::write(
            wt.change_dir("add-auth").join("tasks.md"),
            TASKS_ALL_DONE,
        )
        .unwrap();
        assert!(
            document_at(fx.root(), "add-auth", "tasks.md").unwrap().contains("- [x] 1.1"),
            "移除前讀副本"
        );

        let out = std::process::Command::new("git")
            .args(["worktree", "remove", "--force", "wt"])
            .current_dir(fx.root())
            .output()
            .expect("run git");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

        assert!(
            document_at(fx.root(), "add-auth", "tasks.md").unwrap().contains("- [ ] 1.1"),
            "移除後的下一次呼叫即回讀主 checkout"
        );
    }

    #[test]
    fn list_changes_omits_the_worktree_object_without_a_mapping() {
        let fx = FixtureRoot::new("q-list-no-wt");
        fx.add_change("demo", OLD_META);
        let v = list_changes_at(fx.root());
        let item = &v["changes"].as_array().expect("changes")[0];
        assert!(item.get("worktree").is_none_or(Value::is_null), "無映射時不帶 worktree: {item}");
    }

    #[test]
    fn list_changes_counts_tasks_from_the_worktree_copy() {
        // Scenario「worktree 內進度即時反映」：勾選發生在 worktree 副本，主看板
        // 的計數要跟著動（讀經 overlay，而非主 checkout 的舊值）。
        let fx = FixtureRoot::new("q-list-wt-progress");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        let tasks = wt.change_dir("add-auth").join("tasks.md");
        std::fs::write(&tasks, "## 1. Group\n\n- [x] 1.1 First task\n- [x] 1.2 Second task\n")
            .unwrap();

        let v = list_changes_at(fx.root());
        let item = &v["changes"].as_array().expect("changes")[0];

        assert_eq!(item["completedTasks"], 2, "計數須來自 worktree 副本: {item}");
        assert_eq!(item["totalTasks"], 2);
    }

    #[test]
    fn list_changes_overlays_lifecycle_marker_fields() {
        // D2：桌面 payload 在 CLI 同形欄位之上疊加 startedAt/startedBy/startedWith
        // （camelCase；未開工為 null）。資料來自已解析 meta，CLI 輸出不受影響。
        let fx = FixtureRoot::new("q-overlay");
        fx.add_change("not-started", OLD_META);
        fx.add_change("underway", STARTED_META);
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        assert_eq!(arr.len(), 2);
        for item in arr {
            for key in ["startedAt", "startedBy", "startedWith"] {
                assert!(item.get(key).is_some(), "missing overlay key {key} on {item}");
            }
        }
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        let idle = by_name("not-started");
        assert!(idle["startedAt"].is_null());
        assert!(idle["startedBy"].is_null());
        assert!(idle["startedWith"].is_null());
        let underway = by_name("underway");
        assert_eq!(underway["startedAt"], "2026-07-06");
        assert_eq!(underway["startedBy"], "Worker <w@example.com>");
        assert_eq!(underway["startedWith"], "claude");
        // createdBy（camelCase）由 meta 蓋章曝露、snake_case 不外洩（審計：邊界無型別混淆）。
        assert_eq!(underway["createdBy"], "momo");
        assert!(underway.get("created_by").is_none(), "camelCase only");
        // 既有欄位形狀不變。
        assert_eq!(underway["totalTasks"], 2);
        assert_eq!(underway["completedTasks"], 1);
    }

    #[test]
    fn list_changes_overlays_stage_and_creator_id() {
        // spec client-protocol「桌面清單與單一變更資料帶階段、建立者識別、就緒日與修改時間」
        // Scenario「本機清單帶階段與識別」：stage 取引擎的階段函式、createdById 取 metadata
        // （沒有識別為 null）；metadata 損壞的項目沒有 stage。
        let fx = FixtureRoot::new("q-stage");
        fx.add_change("demo", OLD_META);
        fx.write("speclink/changes/demo/tasks.md", "## 1. G\n\n- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n");
        fx.add_change(
            "keyed",
            "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: Ann\ncreated_by_id: u_1\n",
        );
        fx.add_change("idle", OLD_META);
        fx.write("speclink/changes/idle/tasks.md", "## 1. G\n\n- [ ] 1.1 a\n- [ ] 1.2 b\n");
        fx.add_change("broken", ": : :\n\t bad yaml [unclosed\n");
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();

        let demo = by_name("demo");
        assert_eq!(demo["stage"], "ready", "{demo}");
        assert!(demo.get("createdById").is_some_and(Value::is_null), "no identifier reads as null: {demo}");
        assert_eq!(by_name("keyed")["stage"], "in-progress");
        assert_eq!(by_name("keyed")["createdById"], "u_1");
        assert_eq!(by_name("idle")["stage"], "proposed");
        for item in arr.iter().filter(|c| c["name"] != "broken") {
            let stage = item["stage"].as_str().expect("stage is a string");
            assert!(["proposed", "in-progress", "ready"].contains(&stage), "{item}");
            assert!(item.get("created_by_id").is_none(), "camelCase only");
        }
        let broken = by_name("broken");
        assert!(broken.get("stage").is_none(), "corrupt metadata carries no stage: {broken}");
        // 其餘鍵不變：鍵集合是這條需求加入之前的那一組，再加上兩個新鍵。
        const BEFORE: [&str; 25] = [
            "archiveAfter", "blockedBy", "codeComplete", "codeRemaining", "codeTotal", "completedTasks",
            "created", "createdBy", "dependsOn", "fromDiscussions", "modifiedAt", "name", "overlaps",
            "requirementOverlap", "restaleFrom", "reviewStatus", "startedAt", "startedBy", "startedWith",
            "status", "summary", "totalTasks", "verifyStatus", "wave", "whyExcerpt",
        ];
        let keys: std::collections::BTreeSet<&str> = demo.as_object().unwrap().keys().map(String::as_str).collect();
        let expected: std::collections::BTreeSet<&str> = BEFORE.into_iter().chain(["stage", "createdById"]).collect();
        assert_eq!(keys, expected);
    }

    #[test]
    fn list_changes_overlays_created_date() {
        // 建立時間篩選的資料源（desktop-ux-polish design D5）：created（YYYY-MM-DD）
        // 由已解析 meta 曝露；CLI 輸出不經此路徑、逐位元不變。
        let fx = FixtureRoot::new("q-created");
        fx.add_change("demo", OLD_META);
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        assert_eq!(arr[0]["created"], "2026-07-01");
    }

    #[test]
    fn list_changes_overlays_from_discussions_as_array() {
        // 同源連結（多值化）：來自討論的 change 於清單項帶 fromDiscussions 陣列，
        // 依 meta 順序；多來源全列、單來源一元、非討論而來為空陣列。舊單值鍵 fromDiscussion 不再出現。
        let fx = FixtureRoot::new("q-fromdisc");
        fx.add_change(
            "multi",
            "schema: spec-driven\ncreated: 2026-07-01\nfrom_discussion: alpha-search, beta-cache\n",
        );
        fx.add_change(
            "single",
            "schema: spec-driven\ncreated: 2026-07-01\nfrom_discussion: alpha-search\n",
        );
        fx.add_change("plain", OLD_META);
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        assert_eq!(
            by_name("multi")["fromDiscussions"],
            serde_json::json!(["alpha-search", "beta-cache"])
        );
        assert_eq!(by_name("single")["fromDiscussions"], serde_json::json!(["alpha-search"]));
        assert_eq!(by_name("plain")["fromDiscussions"], serde_json::json!([]));
        assert!(by_name("multi").get("fromDiscussion").is_none(), "old single-value key gone");
    }

    const TICKET: &str = "# Review — x\n\n## Round 1\n\n**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs — possible smell\n";
    const TASKS_ALL_DONE: &str = "## 1. Group\n\n- [x] 1.1 First task\n- [x] 1.2 Second task\n";

    // --- 四態的共用判定（station-status-and-landing D7；spec desktop-app「remote 專案的
    // 審查與驗證標示」） ---

    fn stamped_status(tasks_total: usize, scope: &[(&str, &str)]) -> station::StationStatus {
        station::StationStatus {
            progress: station::StationProgress::Stamped,
            stamped_at: Some("2026-11-02".to_string()),
            tasks_total: Some(tasks_total),
            scope: scope
                .iter()
                .map(|(path, content)| speclink_core::model::ReviewedScopeEntry {
                    path: path.to_string(),
                    hash: station::content_fingerprint(content),
                })
                .collect(),
            ..station::StationStatus::none()
        }
    }

    fn task_counts(total: usize) -> speclink_core::tasks::Counts {
        let tasks = "- [x] t\n".repeat(total);
        speclink_core::tasks::counts(&speclink_core::tasks::parse(&tasks))
    }

    #[test]
    fn station_view_follows_the_facts_the_task_count_and_the_scope_files() {
        use station::{StationProgress, StationStatus};
        let files = [("src/a.rs", "fn a() {}\n"), ("src/b.rs", "fn b() {}\n")];
        let read = |changed: &'static str| {
            move |p: &str| {
                files.iter().find(|(path, _)| *path == p).map(|(path, content)| {
                    if *path == changed { b"fn changed() {}\n".to_vec() } else { content.as_bytes().to_vec() }
                })
            }
        };
        let unchanged = read("");
        let b_changed = read("src/b.rs");
        let in_progress = StationStatus { progress: StationProgress::InProgress, ..StationStatus::none() };
        let stamped = stamped_status(3, &files);

        // 進行中：有工單。
        assert_eq!(station_view(&in_progress, &task_counts(3), Some(&unchanged)), StationView::InProgress);
        // 已蓋章且任務數不同：其後有變，不必讀檔。
        assert_eq!(station_view(&stamped, &task_counts(4), None), StationView::StampedStale);
        // 已蓋章、任務數相同、沒有讀檔函式：只比任務數。
        assert_eq!(station_view(&stamped, &task_counts(3), None), StationView::Stamped);
        // 已蓋章、任務數相同、檔案都沒變。
        assert_eq!(station_view(&stamped, &task_counts(3), Some(&unchanged)), StationView::Stamped);
        // 已蓋章、任務數相同、一個檔案的指紋不同。
        assert_eq!(station_view(&stamped, &task_counts(3), Some(&b_changed)), StationView::StampedStale);
        // 沒有資料：沒有工單也沒有章。
        assert_eq!(station_view(&StationStatus::none(), &task_counts(3), Some(&unchanged)), StationView::None);
    }

    #[test]
    fn station_fields_use_the_keys_the_board_reads() {
        let stamped = station::StationStatus {
            stamped_by: Some("Rev <r@example.com>".to_string()),
            ..stamped_status(3, &[("src/a.rs", "x")])
        };
        let mut item = serde_json::Map::new();
        put_station_fields(&mut item, &REVIEW, &stamped, StationView::StampedStale);
        put_station_fields(&mut item, &VERIFY, &station::StationStatus::none(), StationView::InProgress);
        assert_eq!(
            Value::Object(item),
            json!({
                "reviewStatus": "reviewedStale",
                "reviewedAt": "2026-11-02",
                "reviewedBy": "Rev <r@example.com>",
                "verifyStatus": "inVerify",
            })
        );
        let mut item = serde_json::Map::new();
        put_station_fields(&mut item, &REVIEW, &station::StationStatus::none(), StationView::None);
        put_station_fields(&mut item, &VERIFY, &stamped, StationView::Stamped);
        assert_eq!(item["reviewStatus"], "none");
        assert_eq!(item["verifyStatus"], "verified");
        assert_eq!(item["verifiedAt"], "2026-11-02");
        assert!(!item.contains_key("reviewedAt"), "no stamp fields without a stamp");
        // 同一項重寫成沒有章的狀態時，先前的章欄位不留下。
        put_station_fields(&mut item, &VERIFY, &station::StationStatus::none(), StationView::InProgress);
        assert_eq!(item["verifyStatus"], "inVerify");
        assert!(!item.contains_key("verifiedAt") && !item.contains_key("verifiedBy"), "{item:?}");
    }

    #[test]
    fn archived_outcomes_use_the_keys_the_archived_cards_read() {
        let table = [
            (ArchivedOutcome::None, "none", "none"),
            (ArchivedOutcome::Stamped, "reviewed", "verified"),
            (ArchivedOutcome::NotPassed, "reviewedNotPassed", "verifiedNotPassed"),
        ];
        for (outcome, review, verify) in table {
            assert_eq!(archived_status_str(&REVIEW, outcome), review);
            assert_eq!(archived_status_str(&VERIFY, outcome), verify);
        }
    }

    fn reviewed_meta(scope_path: &str, hash: &str) -> String {
        format!(
            "schema: spec-driven\ncreated: 2026-07-01\nreviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 2\nreviewed_scope:\n  - path: {scope_path}\n    hash: {hash}\n"
        )
    }

    #[test]
    fn list_changes_overlays_review_status_four_states() {
        // spec client-protocol「變更清單的審查狀態欄位」：工單存在 → inReview；
        // 章在且雙錨符 → reviewed；章在錨不符 → reviewedStale；皆無 → none。
        // 章存在時附 reviewedAt／reviewedBy；凍結度於有工作樹的 client 端重算。
        let fx = FixtureRoot::new("q-review");
        fx.add_change("plain", OLD_META);
        fx.add_change("underway", OLD_META);
        fx.write("speclink/changes/underway/review.md", TICKET);
        // reviewed：任務錨（2/2 全完成、蓋章總數 2）與內容錨（現值指紋相符）皆符。
        let content = "fn keep() {}\n";
        fx.write("src/lib.rs", content);
        let hash = station::content_fingerprint(content);
        fx.add_change("stamped", &reviewed_meta("src/lib.rs", &hash));
        fx.write("speclink/changes/stamped/tasks.md", TASKS_ALL_DONE);
        // reviewedStale（spec Example「章在但指紋不符」）：scope 檔其後追加了一行。
        let old_hash = station::content_fingerprint("fn keep() {}\n");
        fx.write("src/stale.rs", "fn keep() {}\nfn extra() {}\n");
        fx.add_change("gone-stale", &reviewed_meta("src/stale.rs", &old_hash));
        fx.write("speclink/changes/gone-stale/tasks.md", TASKS_ALL_DONE);

        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();

        assert_eq!(by_name("plain")["reviewStatus"], "none");
        assert!(by_name("plain").get("reviewedAt").is_none(), "no anchors without a stamp");
        assert_eq!(by_name("underway")["reviewStatus"], "inReview");
        assert!(by_name("underway").get("reviewedAt").is_none(), "in-review carries no stamp");
        let stamped = by_name("stamped");
        assert_eq!(stamped["reviewStatus"], "reviewed");
        assert_eq!(stamped["reviewedAt"], "2026-08-01");
        assert_eq!(stamped["reviewedBy"], "Rev <r@example.com>");
        let stale = by_name("gone-stale");
        assert_eq!(stale["reviewStatus"], "reviewedStale");
        assert_eq!(stale["reviewedAt"], "2026-08-01", "anchors survive the downgrade");
        // camelCase 邊界：snake_case 不外洩；既有 CLI 形狀欄位不動。
        assert!(stamped.get("review_status").is_none() && stamped.get("reviewed_at").is_none());
        for key in ["name", "status", "totalTasks", "completedTasks", "summary"] {
            assert!(stamped.get(key).is_some(), "existing key {key} intact");
        }
    }

    #[test]
    fn review_freshness_handles_non_utf8_scope_bytes() {
        // design 契約「desktop 的 reviewStatus 重算同語意」：非 UTF-8 scope 檔
        // 位元組未變 → reviewed、變動 → reviewedStale。改動前這類檔讀不成文字、
        // 章恆判 stale——指紋分流後行為翻轉，這裡把翻轉後的語意釘住。
        let fx = FixtureRoot::new("q-review-binary");
        let bin: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x00];
        std::fs::write(fx.root().join("logo.png"), bin).unwrap();
        let hash = station::content_fingerprint_bytes(bin);
        fx.add_change("bin-scope", &reviewed_meta("logo.png", &hash));
        fx.write("speclink/changes/bin-scope/tasks.md", TASKS_ALL_DONE);

        let v = list_changes_at(fx.root());
        assert_eq!(v["changes"][0]["reviewStatus"], "reviewed", "位元組未變 → reviewed: {v}");

        std::fs::write(fx.root().join("logo.png"), [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x01])
            .unwrap();
        let v = list_changes_at(fx.root());
        assert_eq!(v["changes"][0]["reviewStatus"], "reviewedStale", "位元組變動 → stale: {v}");
    }

    /// 帶完整驗證章的 meta（任務錨 2、內容錨 scope_path＋hash）。
    fn verified_meta(scope_path: &str, hash: &str) -> String {
        format!(
            "schema: spec-driven\ncreated: 2026-07-01\nverified_at: 2026-08-02\nverified_by: Ver <v@example.com>\nverified_with: claude\nverified_tasks_total: 2\nverified_scope:\n  - path: {scope_path}\n    hash: {hash}\n"
        )
    }

    #[test]
    fn list_changes_overlays_verify_status_four_states() {
        // spec client-protocol「變更清單的驗證狀態欄位」：verify.md 存在 →
        // inVerify；章在且雙錨符 → verified；章在錨不符 → verifiedStale；
        // 皆無 → none。章存在時附 verifiedAt／verifiedBy。
        let fx = FixtureRoot::new("q-verify");
        fx.add_change("plain", OLD_META);
        fx.add_change("underway", OLD_META);
        fx.write("speclink/changes/underway/verify.md", TICKET);
        let content = "fn keep() {}\n";
        fx.write("src/lib.rs", content);
        let hash = station::content_fingerprint(content);
        fx.add_change("stamped", &verified_meta("src/lib.rs", &hash));
        fx.write("speclink/changes/stamped/tasks.md", TASKS_ALL_DONE);
        let old_hash = station::content_fingerprint("fn keep() {}\n");
        fx.write("src/stale.rs", "fn keep() {}\nfn extra() {}\n");
        fx.add_change("gone-stale", &verified_meta("src/stale.rs", &old_hash));
        fx.write("speclink/changes/gone-stale/tasks.md", TASKS_ALL_DONE);

        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();

        assert_eq!(by_name("plain")["verifyStatus"], "none");
        assert!(by_name("plain").get("verifiedAt").is_none(), "no anchors without a stamp");
        assert_eq!(by_name("underway")["verifyStatus"], "inVerify");
        assert!(by_name("underway").get("verifiedAt").is_none(), "in-verify carries no stamp");
        let stamped = by_name("stamped");
        assert_eq!(stamped["verifyStatus"], "verified");
        assert_eq!(stamped["verifiedAt"], "2026-08-02");
        assert_eq!(stamped["verifiedBy"], "Ver <v@example.com>");
        let stale = by_name("gone-stale");
        assert_eq!(stale["verifyStatus"], "verifiedStale");
        assert_eq!(stale["verifiedAt"], "2026-08-02", "anchors survive the downgrade");
        assert!(stamped.get("verify_status").is_none() && stamped.get("verified_at").is_none());
    }

    #[test]
    fn the_two_stations_are_judged_independently() {
        // 討論 code-review-stage 定案：兩站互不遮蔽。審查章＋未結驗證工單並存
        // 時，reviewStatus 仍是 reviewed、verifyStatus 是 inVerify——任一站的
        // 狀態不得被另一站蓋掉。
        let fx = FixtureRoot::new("q-both");
        let content = "fn keep() {}\n";
        fx.write("src/lib.rs", content);
        let hash = station::content_fingerprint(content);
        fx.add_change("mixed", &reviewed_meta("src/lib.rs", &hash));
        fx.write("speclink/changes/mixed/tasks.md", TASKS_ALL_DONE);
        fx.write("speclink/changes/mixed/verify.md", TICKET);

        let v = list_changes_at(fx.root());
        let item = v["changes"].as_array().unwrap()[0].clone();
        assert_eq!(item["reviewStatus"], "reviewed", "{item}");
        assert_eq!(item["verifyStatus"], "inVerify", "{item}");
        assert_eq!(item["reviewedBy"], "Rev <r@example.com>");
        assert!(item.get("verifiedAt").is_none(), "an open verify ticket carries no stamp");
    }

    /// 蓋章時 scope 檔的內容——指紋錨記的就是它的雜湊。
    const STAMPED_SCOPE: &str = "fn keep() {}\n";

    /// 蓋章 change ＋ worktree 映射：主 checkout 與 worktree 副本的 scope 檔內容
    /// 分別指定，兩份相異才看得出凍結度到底讀了哪一份。
    fn stamped_change_with_worktree(tag: &str, main: &str, worktree: &str) -> FixtureRoot {
        let fx = FixtureRoot::new(tag);
        let hash = station::content_fingerprint(STAMPED_SCOPE);
        fx.write("src/auth.rs", main);
        fx.add_change("fix-auth", &reviewed_meta("src/auth.rs", &hash));
        fx.write("speclink/changes/fix-auth/tasks.md", TASKS_ALL_DONE);
        let wt = fx.attach_worktree("fix-auth");
        std::fs::write(wt.path().join("src").join("auth.rs"), worktree).unwrap();
        fx
    }

    #[test]
    fn review_freshness_reads_the_scope_file_from_the_worktree_copy() {
        // spec client-protocol Scenario「worktree 中蓋章的凍結度以 worktree 現值
        // 判定」＋ Example 第一列：worktree 副本與蓋章時一致、主 checkout 仍是
        // 未實作的舊內容 → reviewed。
        let fx = stamped_change_with_worktree(
            "q-review-wt-fresh",
            "fn unimplemented_yet() {}\n",
            STAMPED_SCOPE,
        );
        let v = list_changes_at(fx.root());
        assert_eq!(v["changes"][0]["reviewStatus"], "reviewed", "指紋錨須讀 worktree 現值: {v}");
        assert_eq!(v["changes"][0]["reviewedAt"], "2026-08-01", "章的欄位照常附帶");
    }

    #[test]
    fn review_freshness_turns_stale_when_the_worktree_copy_drifts() {
        // 同 Example 第二列：worktree 內於蓋章後再改該檔 → reviewedStale。主
        // checkout 這次反而相符——讀錯一份就會停在 reviewed。
        let fx = stamped_change_with_worktree(
            "q-review-wt-stale",
            STAMPED_SCOPE,
            "fn keep() {}\nfn drifted() {}\n",
        );
        let v = list_changes_at(fx.root());
        assert_eq!(
            v["changes"][0]["reviewStatus"], "reviewedStale",
            "worktree 內變動後須轉 stale: {v}"
        );
    }

    #[test]
    fn list_changes_overlays_why_excerpt_from_proposal() {
        // 變更卡描述列資料源（board-card-anatomy design D2）：whyExcerpt 為 proposal.md
        // `## Why` 區段首個非空行原文（camelCase、恆存在 key）；Why 前有其他區段不影響。
        let fx = FixtureRoot::new("q-why");
        fx.add_change("demo", OLD_META);
        fx.add_change("prefixed", OLD_META);
        fx.write(
            "speclink/changes/prefixed/proposal.md",
            "## Summary\n\nOne liner.\n\n## Why\n\nReal reason here.\nSecond line ignored.\n",
        );
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        assert_eq!(by_name("demo")["whyExcerpt"], "Demo change.");
        assert_eq!(by_name("prefixed")["whyExcerpt"], "Real reason here.");
        assert!(by_name("demo").get("why_excerpt").is_none(), "camelCase only");
    }

    #[test]
    fn why_excerpt_is_null_when_proposal_or_why_missing() {
        // 缺件容錯（board-card-anatomy design D2）：無 proposal.md、Why 區段缺席或
        // 區段為空時 whyExcerpt 為 null，清單照常回傳（描述列由前端缺席處理）。
        let fx = FixtureRoot::new("q-why-missing");
        fx.write("speclink/changes/no-proposal/.meta.yaml", OLD_META);
        fx.write("speclink/changes/no-proposal/tasks.md", "- [ ] 1.1 t\n");
        fx.add_change("empty-why", OLD_META);
        fx.write(
            "speclink/changes/empty-why/proposal.md",
            "## Why\n\n## What Changes\n\n- something\n",
        );
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        assert!(by_name("no-proposal")["whyExcerpt"].is_null(), "no proposal.md → null");
        assert!(by_name("empty-why")["whyExcerpt"].is_null(), "empty Why section → null");
    }

    #[test]
    fn list_changes_overlays_restale_from_as_array() {
        // 「待重新反映」徽章資料源：restale_from 非空的 change 於清單項帶 restaleFrom 陣列
        // （依 meta 順序），無旗標為空陣列。
        let fx = FixtureRoot::new("q-restale");
        fx.add_change(
            "stale",
            "schema: spec-driven\ncreated: 2026-07-01\nrestale_from: alpha, beta\n",
        );
        fx.add_change("fresh", OLD_META);
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        assert_eq!(by_name("stale")["restaleFrom"], serde_json::json!(["alpha", "beta"]));
        assert_eq!(by_name("fresh")["restaleFrom"], serde_json::json!([]));
    }

    #[test]
    fn list_changes_marks_invalid_card_and_keeps_the_board_open() {
        // spec「看板照常開啟並標記損壞卡」：壞 metadata 卡帶 metaError 診斷、
        // 有效卡不帶，看板照常列出全部卡片。
        let fx = FixtureRoot::new("q-invalid-meta");
        fx.add_change("good", OLD_META);
        fx.add_change("broken", ": : :\n\t bad yaml [unclosed\n");
        let v = list_changes_at(fx.root());
        let arr = v["changes"].as_array().expect("changes array");
        assert_eq!(arr.len(), 2, "one corrupt card must not break the board");
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        let broken = by_name("broken");
        assert!(broken["metaError"].is_string(), "invalid card carries the diagnostic: {broken}");
        assert!(!broken["metaError"].as_str().unwrap().is_empty());
        assert!(by_name("good").get("metaError").is_none(), "valid card carries no diagnostic");
    }

    #[test]
    fn list_changes_sorts_by_board_rank_with_unranked_after_by_created() {
        // spec「看板卡片順序以 board_rank 欄位為真相」Example「四卡混排」：具值卡
        // 依 rank 字典序升冪在前，缺值卡殿後（刻意變更：原置頂）。
        let fx = FixtureRoot::new("q-rank-sort");
        fx.add_change("y", &format!("{OLD_META}board_rank: n\n"));
        fx.add_change("z", OLD_META);
        fx.add_change("x", &format!("{OLD_META}board_rank: f\n"));
        fx.add_change("w", &format!("{OLD_META}board_rank: b\n"));
        assert_eq!(board_names(fx.root()), ["w", "x", "y", "z"]);
    }

    #[test]
    fn unranked_cards_follow_created_ascending_so_new_work_queues_last() {
        // Scenario「新建的卡落欄底」：全員缺 rank 時依 created 升冪（刻意變更：原為
        // 修改時間序）——最新建立的卡在欄底，不插到使用者排好的卡前面。
        let fx = FixtureRoot::new("q-created-order");
        fx.add_change("newest", "schema: spec-driven\ncreated: 2026-07-09\n");
        fx.add_change("oldest", "schema: spec-driven\ncreated: 2026-07-01\n");
        fx.add_change("middle", "schema: spec-driven\ncreated: 2026-07-05\n");
        fx.add_change("dateless", "schema: spec-driven\n");
        assert_eq!(board_names(fx.root()), ["oldest", "middle", "newest", "dateless"]);
    }

    #[test]
    fn list_changes_breaks_equal_rank_ties_by_name() {
        // design D2 同值決斷：rank 相同以名稱字典序，跨機器確定。
        let fx = FixtureRoot::new("q-rank-tie");
        fx.add_change("beta", &format!("{OLD_META}board_rank: n\n"));
        fx.add_change("alpha", &format!("{OLD_META}board_rank: n\n"));
        let v = list_changes_at(fx.root());
        let names: Vec<String> = v["changes"]
            .as_array()
            .expect("changes array")
            .iter()
            .map(|c| c["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(names, ["alpha", "beta"]);
    }

    // --- spec client-protocol「變更清單的排程欄位」（design D1）---

    use crate::testfixture::board_names;

    #[test]
    fn plan_placed_puts_the_plan_order_first_and_keeps_the_rest_in_basis_order() {
        // 看板顯示序的排列規則（本機基底序與 remote server 序共用）：plan 列到的照其序
        // 在前，沒列到的（壞 meta、兩次請求之間新增）維持 basis 原序接在後面；plan 有而
        // basis 沒有的名稱略過。
        let placed = plan_placed(vec!["d", "a", "c", "b"], &["c", "ghost", "a"], |s| *s);
        assert_eq!(placed, ["c", "a", "d", "b"]);
    }

    /// 在 `change` 的 desktop-app delta 以 MODIFIED 動到「看板與任務」。
    fn modify_board_requirement(fx: &FixtureRoot, change: &str) {
        fx.write(
            &format!("speclink/changes/{change}/specs/desktop-app/spec.md"),
            "## MODIFIED Requirements\n\n### Requirement: 看板與任務\n\nText.\n",
        );
    }

    #[test]
    fn list_change_carries_requirement_overlap_and_archive_after() {
        // Scenario「清單項帶排程欄位」：add-b 宣告前置 add-a，add-b 與 add-c MODIFIED
        // 同一個 requirement 且 add-c 配置在 add-b 前（rank 讓基底序為 add-b、add-c、
        // add-a，依賴修正後為 add-c、add-a、add-b）→ add-b 帶 requirement 級重疊與
        // archiveAfter=["add-c"]；不重疊的 add-a 兩鍵為空陣列而非缺席。
        let fx = FixtureRoot::new("q-plan-requirement-overlap");
        fx.add_change("add-a", &format!("{OLD_META}board_rank: f\n"));
        fx.add_change("add-b", &format!("{OLD_META}board_rank: b\ndepends_on: add-a\n"));
        fx.add_change("add-c", &format!("{OLD_META}board_rank: c\n"));
        modify_board_requirement(&fx, "add-b");
        modify_board_requirement(&fx, "add-c");
        let v = list_changes_at(fx.root());
        assert!(v["planError"].is_null(), "{v}");
        assert_eq!(board_names(fx.root()), ["add-c", "add-a", "add-b"]);
        let arr = v["changes"].as_array().unwrap();
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        let overlap_with = |other: &str| {
            json!([{
                "change": other,
                "capability": "desktop-app",
                "requirement": "看板與任務",
                "ownOperation": "MODIFIED",
                "otherOperation": "MODIFIED",
                "conflict": false,
            }])
        };
        let b = by_name("add-b");
        assert_eq!(b["wave"], 2, "{b}");
        assert_eq!(b["blockedBy"], json!(["add-a"]), "{b}");
        assert_eq!(b["dependsOn"], json!(["add-a"]), "{b}");
        assert_eq!(b["requirementOverlap"], overlap_with("add-c"), "{b}");
        assert_eq!(b["archiveAfter"], json!(["add-c"]), "{b}");
        let c = by_name("add-c");
        assert_eq!(c["requirementOverlap"], overlap_with("add-b"), "{c}");
        assert_eq!(c["archiveAfter"], json!([]), "{c}");
        let a = by_name("add-a");
        assert_eq!(a["requirementOverlap"], json!([]), "{a}");
        assert_eq!(a["archiveAfter"], json!([]), "{a}");
    }

    #[test]
    fn cycle_omits_all_plan_keys_but_depends_on() {
        // Scenario「成環退回」：互依的 add-a 與 add-b 另動到同一個 requirement——
        // plan 失敗時 dependsOn 以外的排程鍵（連同 requirementOverlap 與 archiveAfter）
        // 一起缺席，只有 dependsOn 留下宣告原文（排程分頁靠它解環）。
        let fx = FixtureRoot::new("q-plan-cycle-all-keys");
        fx.add_change("add-a", &format!("{OLD_META}depends_on: add-b\n"));
        fx.add_change("add-b", &format!("{OLD_META}depends_on: add-a\n"));
        modify_board_requirement(&fx, "add-a");
        modify_board_requirement(&fx, "add-b");
        let v = list_changes_at(fx.root());
        assert!(v["planError"].is_string(), "{v}");
        for item in v["changes"].as_array().unwrap() {
            for &key in PLAN_FIELDS {
                assert_eq!(item.get(key).is_some(), key == "dependsOn", "cycle → {key}: {item}");
            }
        }
    }

    #[test]
    fn list_changes_follows_plan_order_and_carries_the_plan_fields() {
        // Scenario「清單項帶排程欄位」：順序為 plan 配置序（add-a 先於依賴它的
        // add-b，蓋過 rank 基底序）、四鍵 camelCase、頂層 planError 為 null。
        // 三個同欄 change：add-b 宣告前置 add-a、add-c 與 add-a 只共用一個 delta
        // 能力（各動不同 requirement）；rank 刻意讓基底序為 add-b、add-a、add-c，
        // 依賴修正後才是 add-a 在前。
        let fx = FixtureRoot::new("q-plan-fields");
        fx.add_change("add-a", &format!("{OLD_META}board_rank: f\n"));
        fx.add_change("add-b", &format!("{OLD_META}board_rank: b\ndepends_on: add-a\n"));
        fx.add_change("add-c", OLD_META);
        for name in ["add-a", "add-c"] {
            fx.write(
                &format!("speclink/changes/{name}/specs/shared-cap/spec.md"),
                &format!("## ADDED Requirements\n\n### Requirement: R of {name}\n\nText.\n"),
            );
        }
        let v = list_changes_at(fx.root());
        assert_eq!(board_names(fx.root()), ["add-a", "add-b", "add-c"]);
        assert!(v["planError"].is_null(), "no cycle → planError null: {v}");
        let arr = v["changes"].as_array().unwrap();
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        let b = by_name("add-b");
        assert_eq!(b["wave"], 2, "{b}");
        assert_eq!(b["blockedBy"], json!(["add-a"]), "{b}");
        assert_eq!(b["dependsOn"], json!(["add-a"]), "{b}");
        assert_eq!(b["overlaps"], json!([]), "{b}");
        let a = by_name("add-a");
        assert_eq!(a["wave"], 1);
        assert_eq!(a["blockedBy"], json!([]));
        assert_eq!(a["overlaps"], json!([{ "change": "add-c", "capabilities": ["shared-cap"] }]));
        // 只共用 capability 的夥伴不推波次、不擋開工；目錄級 overlaps 照列。
        let c = by_name("add-c");
        assert_eq!(c["wave"], 1, "a shared capability alone never delays a wave: {c}");
        assert_eq!(c["blockedBy"], json!([]));
        assert_eq!(c["dependsOn"], json!([]));
        assert_eq!(c["overlaps"], json!([{ "change": "add-a", "capabilities": ["shared-cap"] }]));
        for item in arr {
            for key in ["blocked_by", "depends_on"] {
                assert!(item.get(key).is_none(), "camelCase only: {item}");
            }
            // 既有欄位不變。
            for key in ["name", "status", "totalTasks", "completedTasks", "codeTotal", "reviewStatus"] {
                assert!(item.get(key).is_some(), "existing key {key} kept: {item}");
            }
        }
        // Scenario「CLI 清單不含排程欄位」：`speclink list --json` 的項走引擎的
        // changes_json，同一份 store 下排程鍵一律缺席（parity 紅線的可執行斷言）。
        let ctx = init_core_context(fx.root()).expect("project");
        let cli = serde_json::to_value(speclink_core::listing::changes_json(
            &ctx.store,
            &speclink_core::model::list_changes(&ctx.store),
        ))
        .unwrap();
        for item in cli.as_array().unwrap() {
            for key in PLAN_FIELDS {
                assert!(item.get(key).is_none(), "CLI list carries no {key}: {item}");
            }
        }
    }

    #[test]
    fn list_changes_falls_back_to_the_basis_order_on_a_dependency_cycle() {
        // Scenario「成環退回」：add-a 與 add-b 互依 → 順序退回基底序（具 rank 的
        // add-c 在前、缺 rank 的依名稱）、planError 為引擎成環訊息；其餘排程鍵的
        // 缺席由 cycle_omits_all_plan_keys_but_depends_on 釘住。
        let fx = FixtureRoot::new("q-plan-cycle");
        fx.add_change("add-a", &format!("{OLD_META}depends_on: add-b\n"));
        fx.add_change("add-b", &format!("{OLD_META}depends_on: add-a\n"));
        fx.add_change("add-c", &format!("{OLD_META}board_rank: n\n"));
        let v = list_changes_at(fx.root());
        assert_eq!(v["planError"], "dependency cycle: add-a -> add-b -> add-a", "{v}");
        assert_eq!(board_names(fx.root()), ["add-c", "add-a", "add-b"]);
        // dependsOn 仍為各自 meta 的宣告原文——排程分頁靠它讓使用者移除成環的前置
        // （審查 Round 1）。
        let by_name = |name: &str| {
            v["changes"].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap().clone()
        };
        assert_eq!(by_name("add-a")["dependsOn"], json!(["add-b"]));
        assert_eq!(by_name("add-b")["dependsOn"], json!(["add-a"]));
        assert_eq!(by_name("add-c")["dependsOn"], json!([]));
    }

    #[test]
    fn cycle_fallback_follows_the_engine_basis_order() {
        // 成環時退回的就是引擎的基底序：缺 rank 的卡依被依賴數在前——add-c 同時被
        // 成環的兩者依賴，排在它們前面（只看 created 與名稱會把它排最後）。
        let fx = FixtureRoot::new("q-plan-cycle-basis");
        fx.add_change("add-a", &format!("{OLD_META}depends_on: add-b, add-c\n"));
        fx.add_change("add-b", &format!("{OLD_META}depends_on: add-a, add-c\n"));
        fx.add_change("add-c", OLD_META);
        let v = list_changes_at(fx.root());
        assert!(v["planError"].is_string(), "the cycle is reported: {v}");
        assert_eq!(board_names(fx.root()), ["add-c", "add-a", "add-b"]);
    }

    /// 討論 panel 的結論分兩刀（cut 2 `add-y`、cut 3 `add-z`），只轉出 add-y。
    fn write_panel_discussion(fx: &FixtureRoot) {
        fx.write(
            "speclink/discussions/panel.md",
            "---\ntopic: panel\nslug: panel\nstatus: promoted\npromoted_to: add-y\ncreated: 2026-09-01\n---\n\n\
             # Discussion: panel\n\n## Context\n\n背景。\n\n## Rounds\n\n\
             ### Round 1 — assumptions (2026-09-01)\n\n**Focus**: scope\n\n\
             ## Conclusion\n\n**Decision**: 定案。\n\n- **cut 2 `add-y`**: 第二刀\n- **cut 3 `add-z`**: 路線圖\n",
        );
    }

    #[test]
    fn list_changes_carries_the_plan_next_and_unpromoted_cuts() {
        // Scenario「清單回應帶尚未轉出的刀」：add-x 已開工、add-y 為唯一的提案中變更
        // （plan 的 next），討論 panel 的 cut 3 尚未轉出 → 頂層 next 為 "add-y"、
        // unpromotedCuts 恰一項，五鍵 camelCase、與引擎 plan 同一次計算的值相同。
        let fx = FixtureRoot::new("q-plan-next-cuts");
        fx.add_change("add-x", STARTED_META);
        fx.add_change("add-y", OLD_META);
        fx.write("speclink/changes/add-y/tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n");
        write_panel_discussion(&fx);
        let v = list_changes_at(fx.root());
        assert!(v["planError"].is_null(), "{v}");
        assert_eq!(v["next"], "add-y", "{v}");
        assert_eq!(
            v["unpromotedCuts"],
            json!([{
                "discussion": "panel",
                "cut": "cut 3",
                "title": "路線圖",
                "changes": ["add-z"],
                "unpromoted": ["add-z"],
            }]),
            "{v}"
        );
        let ctx = init_core_context(fx.root()).expect("project");
        let plan = speclink_core::plan::compute(&ctx.store).expect("no cycle");
        assert_eq!(v["next"], json!(plan.next));
        assert_eq!(v["unpromotedCuts"], serde_json::to_value(&plan.unpromoted_cuts).unwrap());
    }

    #[test]
    fn cycle_clears_the_plan_next_and_unpromoted_cuts() {
        // Scenario「成環退回」：plan 失敗時 next 為 null、unpromotedCuts 為空陣列——
        // 即使有一份討論的刀尚未轉出；planError 與六欄缺席的斷言不變。
        let fx = FixtureRoot::new("q-plan-cycle-next-cuts");
        fx.add_change("add-a", &format!("{OLD_META}depends_on: add-b\n"));
        fx.add_change("add-b", &format!("{OLD_META}depends_on: add-a\n"));
        write_panel_discussion(&fx);
        let v = list_changes_at(fx.root());
        assert_eq!(v["planError"], "dependency cycle: add-a -> add-b -> add-a", "{v}");
        assert!(v.get("next").is_some_and(Value::is_null), "next present and null: {v}");
        assert_eq!(v["unpromotedCuts"], json!([]), "{v}");
        for item in v["changes"].as_array().unwrap() {
            for &key in PLAN_FIELDS {
                assert_eq!(item.get(key).is_some(), key == "dependsOn", "cycle → {key}: {item}");
            }
        }
    }

    #[test]
    fn list_changes_keeps_listing_a_corrupt_card_without_plan_fields() {
        // 壞 meta 項照舊列出（metaError 已在）且排程鍵缺席；有效卡照常帶齊。
        let fx = FixtureRoot::new("q-plan-corrupt");
        fx.add_change("good", OLD_META);
        fx.add_change("broken", ": : :\n\t bad yaml [unclosed\n");
        let v = list_changes_at(fx.root());
        assert!(v["planError"].is_null());
        let arr = v["changes"].as_array().unwrap();
        assert_eq!(arr.len(), 2);
        let by_name = |name: &str| arr.iter().find(|c| c["name"] == name).unwrap().clone();
        let broken = by_name("broken");
        assert!(broken["metaError"].is_string());
        for key in PLAN_FIELDS {
            assert!(broken.get(key).is_none(), "corrupt card carries no {key}: {broken}");
            assert!(by_name("good").get(key).is_some(), "valid card carries {key}");
        }
    }

    #[test]
    fn list_specs_shape_matches_cli() {
        let fx = FixtureRoot::new("q-specs");
        fx.write("speclink/specs/cap-x/spec.md", "# cap-x Specification\n\n## Requirements\n");
        let v = list_specs_at(fx.root());
        let arr = v["specs"].as_array().expect("specs array");
        let ids: Vec<&str> = arr.iter().filter_map(|s| s["id"].as_str()).collect();
        assert!(ids.contains(&"cap-x"), "canonical spec present: {ids:?}");
    }

    #[test]
    fn list_specs_includes_card_info_fields() {
        // 規格卡收合資訊資料源（spec-archive-drawer design D4）：requirementCount 為
        // `### Requirement:` 標題數、purposeExcerpt 為 Purpose 區段首個非空行原文、
        // traceCount 為全文 @trace 標記的 source 去重數；欄位 camelCase。
        let fx = FixtureRoot::new("q-spec-card");
        fx.write(
            "speclink/specs/cap-x/spec.md",
            concat!(
                "# cap-x Specification\n\n",
                "## Purpose\n\nSearch behavior for the desktop app.\nSecond line ignored.\n\n",
                "## Requirements\n\n",
                "### Requirement: Alpha\n\nIt SHALL alpha.\n\n",
                "<!-- @trace\nsource: change-one\nupdated: 2026-07-01\ncode:\n  - a.rs\n-->\n\n---\n",
                "### Requirement: Beta\n\nIt SHALL beta.\n\n",
                "<!-- @trace\nsource: change-two\nupdated: 2026-07-02\ncode:\n  - b.rs\n-->\n\n---\n",
                "### Requirement: Gamma\n\nIt SHALL gamma.\n\n",
                "<!-- @trace\nsource: change-one\nupdated: 2026-07-03\ncode:\n  - c.rs\n-->",
            ),
        );
        let v = list_specs_at(fx.root());
        let arr = v["specs"].as_array().expect("specs array");
        let item = arr.iter().find(|s| s["id"] == "cap-x").expect("cap-x listed");
        assert_eq!(item["requirementCount"], 3);
        assert_eq!(item["purposeExcerpt"], "Search behavior for the desktop app.");
        assert_eq!(item["purposeTbd"], false);
        assert_eq!(item["traceCount"], 2, "source 去重：change-one 出現兩次計一次");
        for key in ["requirement_count", "purpose_excerpt", "purpose_tbd", "trace_count"] {
            assert!(item.get(key).is_none(), "camelCase only: {key}");
        }
    }

    #[test]
    fn list_specs_values_are_the_ones_the_engine_gives_for_the_same_project() {
        // spec client-protocol Scenario「桌面本機的值與引擎相同」：同一個專案，桌面清單與
        // `list --specs --json --detail` 的 requirementCount 相同；purposeExcerpt 在引擎
        // 有輸出時相同，引擎不輸出時桌面是 null。
        let fx = FixtureRoot::new("q-spec-engine-parity");
        fx.write(
            "speclink/specs/auth/spec.md",
            "# auth\n\n## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\n<!-- @trace\nsource: add-login\nupdated: 2026-08-22\n-->\n\n### Requirement: 單一登入\n",
        );
        fx.write("speclink/specs/bare/spec.md", "# bare\n\n## Requirements\n\n### Requirement: a\n");
        let desktop = list_specs_at(fx.root());
        let ctx = init_core_context(fx.root()).expect("a project");
        let engine = speclink_core::listing::specs_json_items(&ctx.store, true);
        let (desktop, engine) = (desktop["specs"].as_array().expect("specs"), engine.as_array().expect("specs"));
        assert_eq!(desktop.len(), 2);
        assert_eq!(engine.len(), 2);
        for (ours, theirs) in desktop.iter().zip(engine) {
            assert_eq!(ours["id"], theirs["id"]);
            assert_eq!(ours["requirementCount"], theirs["requirementCount"], "{}", ours["id"]);
            match theirs.get("purposeExcerpt") {
                Some(excerpt) => assert_eq!(&ours["purposeExcerpt"], excerpt, "{}", ours["id"]),
                None => assert!(ours["purposeExcerpt"].is_null(), "{}", ours["id"]),
            }
        }
        // Both branches are in the fixture.
        assert_eq!((&engine[0]["requirementCount"], &engine[0]["purposeExcerpt"]), (&json!(2), &json!("登入與工作階段的行為契約。")));
        assert_eq!(engine[1]["requirementCount"], 1);
        assert!(engine[1].get("purposeExcerpt").is_none());
    }

    #[test]
    fn purpose_is_placeholder_only_for_an_excerpt_that_starts_with_the_archive_prefix() {
        // spec-list-detail-fields D6：本機與遠端的清單項共用這一個判斷。
        let placeholder = format!("{} change 'demo'. Update Purpose after archive.", speclink_core::model::PURPOSE_TBD_PREFIX);
        assert!(purpose_is_placeholder(Some(&placeholder)), "the archive placeholder");
        assert!(!purpose_is_placeholder(Some("登入與工作階段的行為契約。")), "ordinary text");
        assert!(!purpose_is_placeholder(None), "no excerpt");
    }

    #[test]
    fn list_specs_purpose_tbd_flags_archive_placeholder() {
        // 佔位偵測釘的是 speclink-core 的公開常數（design D5）：產生器與偵測共用
        // 同一份字串，所以殘留佔位的正式規格必被標為 purposeTbd。核心常數若變動，
        // 這份 fixture 隨之變動，偵測不需要跟著改。
        let fx = FixtureRoot::new("q-spec-tbd");
        fx.write(
            "speclink/specs/cap-new/spec.md",
            &format!(
                "# cap-new Specification\n\n## Purpose\n\n{} change 'demo'. Update Purpose after archive.\n\n## Requirements\n\n### Requirement: Fresh works\n\nIt SHALL work.\n",
                speclink_core::model::PURPOSE_TBD_PREFIX
            ),
        );
        let v = list_specs_at(fx.root());
        let arr = v["specs"].as_array().expect("specs array");
        let item = arr.iter().find(|s| s["id"] == "cap-new").expect("cap-new listed");
        assert_eq!(item["purposeTbd"], true);
        assert_eq!(item["requirementCount"], 1);
    }

    #[test]
    fn spec_card_fields_tolerate_minimal_content() {
        // 容錯（Implementation Contract 失敗模式）：無 Purpose 區段、無 Requirement、
        // 無 @trace 的規格計數欄位為 0、excerpt 為 null，清單照常回傳。
        let fx = FixtureRoot::new("q-spec-card-bare");
        fx.write("speclink/specs/bare/spec.md", "# bare Specification\n");
        let v = list_specs_at(fx.root());
        let arr = v["specs"].as_array().expect("specs array");
        let item = arr.iter().find(|s| s["id"] == "bare").expect("bare listed");
        assert_eq!(item["requirementCount"], 0);
        assert!(item["purposeExcerpt"].is_null());
        assert_eq!(item["purposeTbd"], false);
        assert_eq!(item["traceCount"], 0);
    }

    #[cfg(unix)]
    #[test]
    fn spec_card_fields_tolerate_unreadable_file() {
        // 不可讀檔案（列出後權限被拒）：該筆欄位 0／null，清單照常回傳且其他規格不受影響，
        // 不因單筆壞檔讓整頁失敗。
        use std::os::unix::fs::PermissionsExt;
        let fx = FixtureRoot::new("q-spec-card-unreadable");
        fx.write("speclink/specs/ok/spec.md", "## Purpose\n\nFine.\n\n### Requirement: A\n\nx\n");
        fx.write("speclink/specs/locked/spec.md", "## Purpose\n\nHidden.\n");
        let locked = fx.root().join("speclink/specs/locked/spec.md");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let v = list_specs_at(fx.root());
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();
        let arr = v["specs"].as_array().expect("specs array");
        let bad = arr.iter().find(|s| s["id"] == "locked").expect("locked still listed");
        assert_eq!(bad["requirementCount"], 0);
        assert!(bad["purposeExcerpt"].is_null());
        assert_eq!(bad["purposeTbd"], false);
        assert_eq!(bad["traceCount"], 0);
        let good = arr.iter().find(|s| s["id"] == "ok").expect("ok listed");
        assert_eq!(good["requirementCount"], 1);
        assert_eq!(good["purposeExcerpt"], "Fine.");
    }

    #[test]
    fn list_specs_includes_modified_at_from_mtime() {
        // 呈現層輔助欄位（design D2）：規格清單查詢對每個 spec 帶 modifiedAt——
        // spec.md 檔案系統 mtime 的本地日期（YYYY-MM-DD）。剛寫入的檔案即今天。
        let fx = FixtureRoot::new("q-specs-mtime");
        fx.write("speclink/specs/cap-x/spec.md", "# cap-x Specification\n");
        let v = list_specs_at(fx.root());
        let arr = v["specs"].as_array().expect("specs array");
        let item = arr.iter().find(|s| s["id"] == "cap-x").expect("cap-x listed");
        assert_eq!(item["modifiedAt"], speclink_core::util::today().as_str());
    }

    #[test]
    fn modified_date_is_absent_when_mtime_unavailable() {
        // mtime 不可得時欄位缺席（衍生為 None、overlay 不插 key，而非塞 null）。
        let fx = FixtureRoot::new("q-specs-no-mtime");
        let ghost = fx.root().join("speclink/specs/ghost/spec.md");
        assert!(modified_date(&ghost).is_none());
    }

    #[test]
    fn status_shape_matches_cli() {
        let fx = FixtureRoot::new("q-status");
        fx.add_change("demo", OLD_META);
        let v = status_at(fx.root(), "demo").expect("status ok");
        for key in ["changeName", "schemaName", "isComplete", "applyRequires", "artifacts"] {
            assert!(v.get(key).is_some(), "status missing camelCase key {key}");
        }
        assert_eq!(v["changeName"], "demo");
    }

    #[test]
    fn evidence_record_never_shows_up_as_a_change_artifact() {
        // design Risk「.evidence.json 意外出現在桌面 artifact 清單」：證據記錄是
        // 機器寫入的 dot 檔，與 `.meta.yaml` 同待遇——不進 artifact 清單、
        // 不進規格分頁的 capability 清單、不成為搜尋命中的 artifact 名。
        // 三個面在固定 schema 清單下對 dot 檔永真，所以再放一個非 dot 的 stray
        // 檔當判別器：哪天清單改成掃目錄，stray 檔會現形、此測試才會真的失敗。
        let fx = FixtureRoot::new("q-evidence-hidden");
        fx.add_change("demo", OLD_META);
        fx.write(
            "speclink/changes/demo/.evidence.json",
            r#"{"version":2,"change":"demo","entries":[{"taskId":"1","taskDesc":"1.1 a","touchedFiles":["src/searchable-token.rs"],"basisDigests":{"spec":"sha256:0","tasks":"sha256:0","policy":"sha256:0"},"recordedAt":"2026-07-13T00:00:00Z"}]}"#,
        );
        fx.write("speclink/changes/demo/stray-notes.md", "searchable-token stray notes\n");

        let v = status_at(fx.root(), "demo").expect("status ok");
        let paths: Vec<&str> = v["artifacts"]
            .as_array()
            .expect("artifacts array")
            .iter()
            .filter_map(|a| a["outputPath"].as_str())
            .collect();
        assert!(!paths.is_empty(), "the schema's own artifacts are still listed: {paths:?}");
        for p in &paths {
            assert!(
                !p.starts_with('.'),
                "machine-written dot files stay out of the artifact list: {paths:?}"
            );
        }
        assert!(
            !paths.contains(&"stray-notes.md"),
            "the artifact list comes from the schema, not a directory scan: {paths:?}"
        );

        assert!(
            !change_capabilities_at(fx.root(), "demo").iter().any(|c| c.starts_with('.')),
            "the record is not a capability"
        );
        // 搜尋掃的是固定 artifact 序，證據記錄的內容不會成為命中來源。
        let hits = crate::search::search_workspace_at(fx.root(), "searchable-token");
        assert_eq!(
            hits["hits"].as_array().map(|a| a.len()),
            Some(0),
            "evidence content is not searchable change text: {hits}"
        );
    }

    #[test]
    fn status_unknown_change_errors() {
        let fx = FixtureRoot::new("q-status-unknown");
        fx.add_change("demo", OLD_META);
        assert!(status_at(fx.root(), "no-such-change-xyz").is_err());
    }

    #[test]
    fn document_reads_change_artifact() {
        // artifact 以 output path 定址（與 status 的 outputPath 一致）。
        let fx = FixtureRoot::new("q-doc");
        fx.add_change("demo", OLD_META);
        let doc = document_at(fx.root(), "demo", "proposal.md").expect("proposal exists");
        assert!(doc.contains("## Why"));
    }

    #[test]
    fn spec_document_reads_canonical() {
        let fx = FixtureRoot::new("q-canonical");
        fx.write("speclink/specs/cap-x/spec.md", "# cap-x Specification\n");
        let doc = spec_document_at(fx.root(), "cap-x").expect("spec exists");
        assert!(!doc.trim().is_empty());
    }

    #[test]
    fn document_rejects_path_traversal() {
        // 沒有防護時 `../../../secret.txt` 會逃出 change 目錄讀到專案根的檔案。
        let fx = FixtureRoot::new("q-traversal");
        fx.add_change("demo", OLD_META);
        fx.write("secret.txt", "top secret");
        assert!(
            document_at(fx.root(), "demo", "../../../secret.txt").is_none(),
            "traversal in artifact must be rejected"
        );
        assert!(
            document_at(fx.root(), "../..", "secret.txt").is_none(),
            "traversal in change name must be rejected"
        );
        assert!(
            spec_document_at(fx.root(), "../../secret").is_none(),
            "traversal in capability must be rejected"
        );
    }

    #[test]
    fn archived_document_reads_content_and_lists_capabilities() {
        let fx = FixtureRoot::new("q-archived");
        fx.write(
            "speclink/changes/archive/2026-07-04-old/.meta.yaml",
            "schema: spec-driven\ncreated: 2026-07-01\narchived_at: 2026-07-04\n",
        );
        fx.write("speclink/changes/archive/2026-07-04-old/proposal.md", "## Why\n\nOld body.\n");
        fx.write("speclink/changes/archive/2026-07-04-old/tasks.md", "- [x] 1.1 done\n");
        fx.write(
            "speclink/changes/archive/2026-07-04-old/specs/cap-x/spec.md",
            "## ADDED Requirements\n",
        );

        assert_eq!(
            archived_document_at(fx.root(), "2026-07-04-old", "proposal.md").unwrap(),
            "## Why\n\nOld body.\n"
        );
        assert_eq!(archived_capabilities_at(fx.root(), "2026-07-04-old"), vec!["cap-x"]);
        // 缺件文件回 None（前端顯示空狀態，不是錯誤）。
        assert!(archived_document_at(fx.root(), "2026-07-04-old", "design.md").is_none());
        assert!(archived_document_at(fx.root(), "2026-01-01-ghost", "proposal.md").is_none());
    }

    #[test]
    fn archived_document_rejects_path_traversal() {
        let fx = FixtureRoot::new("q-archived-traversal");
        fx.write("speclink/changes/archive/2026-07-04-old/proposal.md", "## Why\n");
        fx.write("secret.txt", "top secret");

        assert!(
            archived_document_at(fx.root(), "2026-07-04-old", "../../../../secret.txt").is_none(),
            "traversal in artifact must be rejected"
        );
        assert!(
            archived_document_at(fx.root(), "../..", "secret.txt").is_none(),
            "traversal in dated name must be rejected"
        );
        assert!(
            archived_document_at(fx.root(), "2026-07-04-old", "C:\\evil.txt").is_none(),
            "drive-prefixed artifact must be rejected"
        );
        assert!(archived_capabilities_at(fx.root(), "../..").is_empty());
    }

    /// 兩輪結構化工單：首輪三級各一，複驗輪帶行尾 `(accepted)` token。Patch 行
    /// 要 64 個小寫十六進位字元，故以函式組字串而非 const。
    fn two_round_ticket() -> String {
        format!(
            "# Review — x\n\n## Round 1\n\n**Phase**: discovery\n**Patch**: sha256:{a}\n**Scope**: src/a.rs, src/b.rs, src/c.rs\n\n- [CRITICAL] src/a.rs — Correctness: 未處理空清單\n- [WARNING] src/b.rs — Standards: 命名不一致\n- [SUGGESTION] src/c.rs — Style: 可簡化\n\n## Round 2\n\n**Phase**: validation\n**Patch**: sha256:{b}\n**Scope**: src/a.rs, src/b.rs, src/c.rs\n\n- [WARNING] src/b.rs — Standards: 命名不一致 (accepted)\n- [SUGGESTION] src/c.rs — Style: 可簡化\n",
            a = "a".repeat(64),
            b = "b".repeat(64),
        )
    }

    #[test]
    fn station_ticket_mirrors_the_cli_rounds_shape() {
        // spec desktop-app「詳情抽屜的工單分頁」：工單資料形狀與 CLI
        // `review show --json` 的 rounds 相同（design D1）——camelCase、每輪五欄、
        // findings 三欄；不帶 lastRound／change／content。
        let fx = FixtureRoot::new("q-ticket-shape");
        fx.add_change("x", OLD_META);
        fx.write("speclink/changes/x/review.md", &two_round_ticket());

        let v = station_ticket_at(fx.root(), "x", "review").expect("ticket present");
        let rounds = v["rounds"].as_array().expect("rounds array");
        assert_eq!(rounds.len(), 2);
        let r1 = &rounds[0];
        for key in ["index", "phase", "patchHash", "rules", "scope", "findings"] {
            assert!(r1.get(key).is_some(), "round missing camelCase key {key}: {r1}");
        }
        assert_eq!(v["reviewBaselineSmells"], json!(speclink_core::skills::REVIEW_BASELINE_SMELLS));
        assert_eq!(r1["index"], 1);
        assert_eq!(r1["phase"], "discovery");
        assert_eq!(r1["patchHash"], format!("sha256:{}", "a".repeat(64)));
        assert_eq!(r1["scope"], json!(["src/a.rs", "src/b.rs", "src/c.rs"]));
        assert_eq!(
            r1["findings"],
            json!([
                { "severity": "CRITICAL", "path": "src/a.rs", "text": "Correctness: 未處理空清單" },
                { "severity": "WARNING", "path": "src/b.rs", "text": "Standards: 命名不一致" },
                { "severity": "SUGGESTION", "path": "src/c.rs", "text": "Style: 可簡化" },
            ])
        );
        let r2 = &rounds[1];
        assert_eq!(r2["index"], 2);
        assert_eq!(r2["phase"], "validation");
        // 描述原文照傳——`(accepted)` token 的辨識是前端呈現規則（design D4）。
        assert_eq!(r2["findings"][0]["text"], "Standards: 命名不一致 (accepted)");
        assert!(r1.get("patch_hash").is_none(), "snake_case must not leak");
        assert!(v.get("lastRound").is_none() && v.get("change").is_none() && v.get("content").is_none());
    }

    #[test]
    fn station_ticket_legacy_round_carries_explicit_nulls() {
        // legacy 輪（無 Phase／Patch）：兩欄恆出現、值為 null——與 wire 的
        // additive shape 同款，前端不必分辨「缺鍵」與「null」。
        let fx = FixtureRoot::new("q-ticket-legacy");
        fx.add_change("x", OLD_META);
        fx.write("speclink/changes/x/verify.md", TICKET);

        let v = station_ticket_at(fx.root(), "x", "verify").expect("verify ticket present");
        let r = &v["rounds"][0];
        assert!(r.get("phase").is_some() && r.get("patchHash").is_some(), "{r}");
        assert_eq!(r["phase"], Value::Null);
        assert_eq!(r["patchHash"], Value::Null);
        assert_eq!(r["findings"][0]["severity"], "WARNING");
    }

    #[test]
    fn station_ticket_is_none_without_a_ticket_or_for_an_unknown_station() {
        let fx = FixtureRoot::new("q-ticket-none");
        fx.add_change("x", OLD_META);
        assert!(station_ticket_at(fx.root(), "x", "review").is_none(), "no ticket → None");
        fx.write("speclink/changes/x/review.md", TICKET);
        assert!(station_ticket_at(fx.root(), "x", "verify").is_none(), "the other station's ticket does not count");
        assert!(station_ticket_at(fx.root(), "x", "quality").is_none(), "unknown station → None");
        assert!(station_ticket_at(fx.root(), "ghost", "review").is_none(), "unknown change → None");
        assert!(station_ticket_at(fx.root(), "../..", "review").is_none(), "traversal in change name → None");
    }

    #[test]
    fn station_ticket_is_none_when_the_ticket_is_corrupt() {
        // 壞格式（Round 標頭非數字）→ None：面板顯示空態而非錯誤（design D2），
        // 與其他文件分頁「缺件即空態」同款。
        let fx = FixtureRoot::new("q-ticket-corrupt");
        fx.add_change("x", OLD_META);
        fx.write("speclink/changes/x/review.md", "# Review — x\n\n## Round one\n\n**Scope**: src/lib.rs\n");
        assert!(station_ticket_at(fx.root(), "x", "review").is_none());
    }

    #[test]
    fn station_ticket_comes_from_the_worktree_copy() {
        // spec worktree-overlay「desktop 看板的 worktree 呈現」：工單與抽屜其他
        // 文件同源——有映射時讀 worktree 副本。主 checkout 一輪、副本兩輪，
        // 讀錯一份會停在一輪。
        let fx = FixtureRoot::new("q-ticket-wt");
        fx.add_change("x", OLD_META);
        fx.write("speclink/changes/x/review.md", TICKET);
        let wt = fx.attach_worktree("x");
        std::fs::write(wt.change_dir("x").join("review.md"), two_round_ticket()).unwrap();

        let v = station_ticket_at(fx.root(), "x", "review").expect("ticket present");
        assert_eq!(v["rounds"].as_array().unwrap().len(), 2, "must read the worktree copy: {v}");
    }

    #[test]
    fn archived_station_ticket_mirrors_the_live_shape() {
        // spec desktop-app「已封存抽屜的工單分頁」：帶走的 verify.md 解析成與活
        // 變更相同的形狀（同一序列化落點）；另一站無工單、幽靈封存、未知站別、
        // 路徑穿越皆回 None。
        let fx = FixtureRoot::new("q-archived-ticket");
        let carried = two_round_ticket().replace("# Review — x", "# Verify — old");
        fx.write(
            "speclink/changes/archive/2026-07-04-old/.meta.yaml",
            "schema: spec-driven\ncreated: 2026-07-01\narchived_at: 2026-07-04\n",
        );
        fx.write("speclink/changes/archive/2026-07-04-old/proposal.md", "## Why\n\nOld body.\n");
        fx.write("speclink/changes/archive/2026-07-04-old/verify.md", &carried);

        let v = archived_station_ticket_at(fx.root(), "2026-07-04-old", "verify").expect("carried ticket");
        let rounds = v["rounds"].as_array().expect("rounds array");
        assert_eq!(rounds.len(), 2);
        for key in ["index", "phase", "patchHash", "rules", "scope", "findings"] {
            assert!(rounds[1].get(key).is_some(), "round missing camelCase key {key}: {v}");
        }
        assert_eq!(v["reviewBaselineSmells"], json!(speclink_core::skills::REVIEW_BASELINE_SMELLS));
        assert_eq!(rounds[1]["index"], 2);
        assert_eq!(rounds[1]["phase"], "validation");
        assert_eq!(rounds[1]["scope"], json!(["src/a.rs", "src/b.rs", "src/c.rs"]));
        assert_eq!(
            rounds[1]["findings"][1],
            json!({ "severity": "SUGGESTION", "path": "src/c.rs", "text": "Style: 可簡化" })
        );
        assert_eq!(v, ticket_json_from_text("verify", &carried).unwrap(), "one serializer for every entry point");
        assert!(archived_station_ticket_at(fx.root(), "2026-07-04-old", "review").is_none(), "no review ticket carried");
        assert!(archived_station_ticket_at(fx.root(), "2026-01-01-ghost", "verify").is_none());
        assert!(archived_station_ticket_at(fx.root(), "2026-07-04-old", "quality").is_none());
        assert!(archived_station_ticket_at(fx.root(), "../..", "verify").is_none());
    }

    #[test]
    fn ticket_payload_carries_the_baseline_smells_and_the_round_rules() {
        // spec desktop-app「詳情頁的工單分頁」的工單資料形狀（D5）：本機活變更、本機
        // 封存與原文解析三條路都帶 reviewBaselineSmells（引擎常數）與每輪 rules。
        let text = format!(
            "# Review — x\n\n## Round 1\n\n**Phase**: discovery\n**Patch**: sha256:{}\n**Rules**: extend\n\
             **Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接\n**Scope**: src/a.rs\n\n\
             ## Round 2\n\n**Phase**: validation\n**Patch**: sha256:{}\n**Scope**: src/a.rs\n",
            "a".repeat(64),
            "b".repeat(64)
        );
        let fx = FixtureRoot::new("q-ticket-rules");
        fx.add_change("x", OLD_META);
        fx.write("speclink/changes/x/review.md", &text);
        fx.write(
            "speclink/changes/archive/2026-07-04-old/.meta.yaml",
            "schema: spec-driven\ncreated: 2026-07-01\narchived_at: 2026-07-04\n",
        );
        fx.write("speclink/changes/archive/2026-07-04-old/review.md", &text);

        let live = station_ticket_at(fx.root(), "x", "review").expect("live ticket");
        assert_eq!(live["reviewBaselineSmells"], json!(speclink_core::skills::REVIEW_BASELINE_SMELLS));
        assert_eq!(
            live["rounds"][0]["rules"],
            json!({
                "baseline": "extend",
                "critical": ["所有 SQL 一律用參數化查詢，不得用字串拼接"],
                "warning": [],
                "suggestion": [],
            })
        );
        assert_eq!(live["rounds"][1]["rules"], Value::Null);
        assert_eq!(archived_station_ticket_at(fx.root(), "2026-07-04-old", "review"), Some(live.clone()));
        assert_eq!(ticket_json_from_text("review", &text), Some(live));
    }

    #[test]
    fn ticket_json_from_text_fails_closed_on_degenerate_input() {
        // sharp-edges（Lazy／Confused Developer）：空字串、只有標題無輪、缺 Scope
        // 的輪、站別大小寫不符或空白——皆回 None 不 panic。殼層把遠端封存原文
        // 直接餵這裡，這些是它會收到的最鈍輸入。
        assert!(ticket_json_from_text("review", "").is_none());
        assert!(ticket_json_from_text("review", "# Review — x\n").is_none());
        assert!(ticket_json_from_text("review", "## Round 1\n\n- [WARNING] a.rs — no scope line\n").is_none());
        assert!(ticket_json_from_text("Review", TICKET).is_none(), "station token is case-sensitive like the CLI");
        assert!(ticket_json_from_text("", TICKET).is_none());
        assert_eq!(ticket_json_from_text("verify", TICKET).unwrap()["rounds"][0]["index"], 1);
    }

    #[test]
    fn station_ticket_is_none_for_a_non_utf8_ticket_file() {
        // 非 UTF-8 位元組的工單檔讀不成文字 → None（不 panic、不當成空工單），
        // 活變更與封存兩條路一致。
        let fx = FixtureRoot::new("q-ticket-bytes");
        fx.add_change("x", OLD_META);
        let live = fx.root().join("speclink").join("changes").join("x").join("review.md");
        std::fs::write(&live, [0x23, 0x20, 0xFF, 0xFE, 0x0A]).unwrap();
        assert!(station_ticket_at(fx.root(), "x", "review").is_none());

        fx.write("speclink/changes/archive/2026-07-04-old/proposal.md", "## Why\n");
        let carried = fx
            .root()
            .join("speclink")
            .join("changes")
            .join("archive")
            .join("2026-07-04-old")
            .join("verify.md");
        std::fs::write(&carried, [0xFF, 0xFE]).unwrap();
        assert!(archived_station_ticket_at(fx.root(), "2026-07-04-old", "verify").is_none());
    }

    #[test]
    fn non_project_yields_empty_state_not_panic() {
        let root = crate::testfixture::fresh_non_project_dir("query");
        // 清單回應的頂層四鍵在非專案時照樣齊全：前端的 ChangeListPayload 四鍵都是必填。
        assert_eq!(
            list_changes_at(&root),
            json!({ "changes": [], "planError": null, "next": null, "unpromotedCuts": [] })
        );
        assert_eq!(list_specs_at(&root), json!({ "specs": [] }));
        assert!(status_at(&root, "anything").is_err());
        assert!(document_at(&root, "anything", "proposal").is_none());
        assert!(station_ticket_at(&root, "anything", "review").is_none());
    }

    // --- 詳情頁「開啟 ▾」的文件定位（desktop-detail-page design D4）---

    #[test]
    fn document_location_resolves_like_the_reader_in_the_main_checkout() {
        let fx = FixtureRoot::new("q-doc-loc");
        fx.add_change("demo", OLD_META);
        let loc = document_location_at(fx.root(), "demo", "proposal.md").expect("location");
        assert_eq!(loc.relative, "speclink/changes/demo/proposal.md");
        assert!(Path::new(&loc.path).ends_with("speclink/changes/demo/proposal.md"), "{}", loc.path);
        let spec = document_location_at(fx.root(), "demo", "specs/auth/spec.md").expect("spec location");
        assert_eq!(spec.relative, "speclink/changes/demo/specs/auth/spec.md");
    }

    #[test]
    fn document_location_points_into_the_worktree_copy_for_a_mapped_change() {
        // 讀文件走 context_for_change（worktree 副本）；開啟／顯示／複製路徑必須指向同一份。
        let fx = FixtureRoot::new("q-doc-loc-wt");
        fx.add_change("add-auth", OLD_META);
        let wt = fx.attach_worktree("add-auth");
        let loc = document_location_at(fx.root(), "add-auth", "tasks.md").expect("location");
        assert_eq!(loc.relative, "speclink/changes/add-auth/tasks.md");
        assert!(Path::new(&loc.path).starts_with(wt.path()), "{} 應在 {}", loc.path, wt.path().display());
    }

    #[test]
    fn document_location_rejects_path_traversal() {
        let fx = FixtureRoot::new("q-doc-loc-bad");
        fx.add_change("demo", OLD_META);
        assert!(document_location_at(fx.root(), "../x", "proposal.md").is_none());
        assert!(document_location_at(fx.root(), "demo", "../../secret.md").is_none());
    }

    // --- 規格詳情頁與已封存詳情頁的文件定位（desktop-readonly-detail-pages design D7）---

    #[test]
    fn spec_location_resolves_the_canonical_spec_under_the_spec_dir() {
        let fx = FixtureRoot::new("q-spec-loc");
        let loc = spec_location_at(fx.root(), "auth").expect("location");
        assert_eq!(loc.relative, "speclink/specs/auth/spec.md");
        assert!(Path::new(&loc.path).ends_with("speclink/specs/auth/spec.md"), "{}", loc.path);
    }

    #[test]
    fn archived_document_location_resolves_inside_the_dated_archive_dir() {
        let fx = FixtureRoot::new("q-arch-loc");
        let loc = archived_document_location_at(fx.root(), "2026-07-04-old", "proposal.md").expect("location");
        assert_eq!(loc.relative, "speclink/changes/archive/2026-07-04-old/proposal.md");
        let spec = archived_document_location_at(fx.root(), "2026-07-04-old", "specs/auth/spec.md").expect("spec");
        assert_eq!(spec.relative, "speclink/changes/archive/2026-07-04-old/specs/auth/spec.md");
    }

    #[test]
    fn spec_and_archived_locations_reject_path_traversal() {
        let fx = FixtureRoot::new("q-ro-loc-bad");
        assert!(spec_location_at(fx.root(), "../x").is_none());
        assert!(archived_document_location_at(fx.root(), "../x", "proposal.md").is_none());
        assert!(archived_document_location_at(fx.root(), "2026-07-04-old", "../../secret.md").is_none());
    }

    #[test]
    fn spec_and_archived_locations_are_none_outside_a_project() {
        let root = crate::testfixture::fresh_non_project_dir("q-ro-loc");
        assert!(spec_location_at(&root, "auth").is_none());
        assert!(archived_document_location_at(&root, "2026-07-04-old", "proposal.md").is_none());
    }
}
