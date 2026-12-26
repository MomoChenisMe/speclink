//! Change discovery, metadata, and artifact status.

use crate::keylines::KeyLines;
use crate::schema::{Artifact, Schema};
use crate::station::{Stamp, StampAnchors, Station, StationId};
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The per-change data file inside every change directory, active or archived.
pub const META_FILE: &str = ".meta.yaml";
/// The data file's name before the rename — read only when [`META_FILE`] is
/// absent, never written.
pub const LEGACY_META_FILE: &str = ".openspec.yaml";
/// The order every reader tries the data file's names in. Remote data is never
/// re-keyed, so archives written before the rename are reached the same way.
pub const META_READ_ORDER: [&str; 2] = [META_FILE, LEGACY_META_FILE];

/// `.meta.yaml` — per-change metadata. 建構要經過時間欄位收斂：文字走
/// [`ChangeMeta::from_text`]、已結構化的欄位走 [`ChangeMeta::from_fields`]。
/// `#[non_exhaustive]` 讓 core 以外的字面值建構編譯不過；`Default` 只當讀檔失敗時
/// 的空白後備，不在它上面逐欄填值。
#[derive(Debug, Clone, Default, Deserialize)]
#[non_exhaustive]
pub struct ChangeMeta {
    pub schema: Option<String>,
    /// 建立日期。寫入的是 RFC 3339 時戳，解析時收斂成日期部分——對外輸出點直接
    /// 拿來用（process-cost-metrics design D2）；完整時戳只有流程成本
    /// （lifecycle/cost.rs）逐鍵讀原文取得。
    pub created: Option<String>,
    pub created_by: Option<String>,
    /// 建立者的識別（宿主的穩定 id；change-and-discussion-list-fields D4）。執行環境沒有
    /// 識別時（本機 CLI）不寫；缺席讀作沒有。
    #[serde(default)]
    pub created_by_id: Option<String>,
    #[serde(default)]
    pub created_with: Option<String>,
    /// Slug of the discussion this change was promoted from (speclink extension).
    #[serde(default)]
    pub from_discussion: Option<String>,
    /// Discussions this change reflected (sealed) that were later re-concluded, so the
    /// change is stale relative to the new conclusion and needs re-ingest (speclink
    /// extension). Comma-separated slug accumulator: written by `discuss conclude` when
    /// it re-concludes an already-reflected discussion, cleared per-slug by `discuss
    /// seal`. Absent reads as empty — nothing pending.
    #[serde(default)]
    pub restale_from: Option<String>,
    /// The "started" lifecycle station (stamped by `in-progress add`). Absent
    /// on pre-migration metadata — such a change simply reads as not started.
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub started_by: Option<String>,
    #[serde(default)]
    pub started_with: Option<String>,
    /// 任務全部完成的時間（change-and-discussion-list-fields D5）：一次任務完成讓全部任務
    /// 都勾完時寫入時戳，讀成日期部分。取消勾選不清它，所以輸出要經
    /// [`shown_ready_at`]，不直接拿這個值。
    #[serde(default)]
    pub ready_at: Option<String>,
    /// 認領標記（`claim` 於團隊模式 store 蓋章；remote-claim-ownership D1）。
    /// 與 started_* 同居 change meta：缺席即未認領，舊版讀者忽略。
    #[serde(default)]
    pub claimed_by: Option<String>,
    /// 認領人的識別（宿主的穩定 id）；沒有識別的認領不寫這個欄位。
    #[serde(default)]
    pub claimed_by_id: Option<String>,
    /// 認領的時間，保留寫入時的原樣——它不在 `collapse_time_fields` 的清單裡。
    #[serde(default)]
    pub claimed_at: Option<String>,
    /// 看板欄內排序鍵（speclink 桌面延伸；desktop-card-reorder）。缺席＝未排序，
    /// 卡片置欄頂、回退現行排序。ChangeMeta 僅 Deserialize，CLI 輸出不受影響。
    #[serde(default)]
    pub board_rank: Option<String>,
    /// 宣告前置 change 名的逗號清單（change-plan design D2）。缺席讀作無依賴；
    /// 只由 `change depends` 經 `KeyLines` 清單手術寫入，CLI 的 list／status
    /// 輸出不含此欄位。
    #[serde(default)]
    pub depends_on: Option<String>,
    /// The "reviewed" quality station（`review stamp` 蓋章；design D3）。全部
    /// `#[serde(default)]`——缺席讀作未審查，pre-migration metadata 照常解析。
    #[serde(default)]
    pub reviewed_at: Option<String>,
    #[serde(default)]
    pub reviewed_by: Option<String>,
    #[serde(default)]
    pub reviewed_with: Option<String>,
    /// 任務錨：蓋章時任務總數。
    #[serde(default)]
    pub reviewed_tasks_total: Option<usize>,
    /// 內容指紋錨：範圍檔 path＋hash 清單（缺席讀作空）。
    #[serde(default)]
    pub reviewed_scope: Vec<ReviewedScopeEntry>,
    /// 蓋章時呼叫端回報的 commit（station-status-and-landing D3）。引擎只存不查，
    /// 章的凍結判定不看它；它和章的其他欄位同進退。
    #[serde(default)]
    pub reviewed_commit: Option<String>,
    /// 歷次蓋章累加的審查回合數（process-cost-metrics D1）。不是非負整數時整份
    /// meta 解析失敗——蓋章走 fail-closed 拒絕。
    #[serde(default)]
    pub reviewed_rounds: Option<u64>,
    /// 蓋章時工單最後一輪殘留的必修發現數（stamp-recorded-facts）。和輪數同一條規則：
    /// 不是非負整數時整份 meta 解析失敗。這個記錄之前蓋的章沒有它。
    #[serde(default)]
    pub reviewed_outstanding: Option<u64>,
    /// 蓋章時已不在的檔（缺席讀作空）。章的凍結判定不看它。
    #[serde(default)]
    pub reviewed_missing: Vec<String>,
    /// 這枚章在合併時沿用的時間（stamp-survives-merge D5），原樣保留。只供回報。
    #[serde(default)]
    pub reviewed_carried_at: Option<String>,
    /// `reviewed_at` 收斂成日期之前的原樣：寫的是帶時間的時戳時才有。
    #[serde(skip)]
    pub reviewed_at_time: Option<String>,
    /// The "verified" quality station（`verify stamp` 蓋章；design D2）。與
    /// `reviewed_*` 同形、同錨、同失效規則，兩站互不遮蔽；全部
    /// `#[serde(default)]`——缺席讀作未驗證，pre-migration metadata 照常解析。
    #[serde(default)]
    pub verified_at: Option<String>,
    #[serde(default)]
    pub verified_by: Option<String>,
    #[serde(default)]
    pub verified_with: Option<String>,
    /// 任務錨：蓋章時任務總數。
    #[serde(default)]
    pub verified_tasks_total: Option<usize>,
    /// 內容指紋錨：範圍檔 path＋hash 清單（缺席讀作空）。
    #[serde(default)]
    pub verified_scope: Vec<ReviewedScopeEntry>,
    /// 驗證蓋章時呼叫端回報的 commit；與 `reviewed_commit` 同規則。
    #[serde(default)]
    pub verified_commit: Option<String>,
    /// 歷次蓋章累加的驗證回合數；與 `reviewed_rounds` 同規則。
    #[serde(default)]
    pub verified_rounds: Option<u64>,
    /// 驗證蓋章時殘留的必修發現數；與 `reviewed_outstanding` 同規則。
    #[serde(default)]
    pub verified_outstanding: Option<u64>,
    /// 驗證蓋章時已不在的檔；與 `reviewed_missing` 同規則。
    #[serde(default)]
    pub verified_missing: Vec<String>,
    /// 驗證章在合併時沿用的時間；與 `reviewed_carried_at` 同規則。
    #[serde(default)]
    pub verified_carried_at: Option<String>,
    /// `verified_at` 收斂成日期之前的原樣；與 `reviewed_at_time` 同規則。
    #[serde(skip)]
    pub verified_at_time: Option<String>,
    /// 這個變更所在的分支（station-status-and-landing D4）：開工時由呼叫端回報，
    /// `change landed --branch` 會覆寫。引擎不讀 git，也不檢查它是否存在。
    #[serde(default)]
    pub branch: Option<String>,
    /// 落地記錄（station-status-and-landing D5）：`change landed` 回報的 commit、回報的
    /// 時間（RFC 3339 原文，不收斂成日期）與回報的人。引擎只存，不依它們做任何判斷。
    #[serde(default)]
    pub landed_commit: Option<String>,
    #[serde(default)]
    pub landed_at: Option<String>,
    #[serde(default)]
    pub landed_by: Option<String>,
    /// 自由欄位（host-free-fields D2）：`fields` 區塊的內容，寬鬆讀取。不經 serde——
    /// 區塊裡不是純量的項目要略過而不是讓整份文件解析失敗，數字要照字面讀。引擎只存，
    /// 不依它做任何判斷。
    #[serde(skip)]
    pub fields: crate::fields::Fields,
    // `archived_at`（封存時戳）刻意不是欄位：只有流程成本讀它、逐鍵讀原文，舊版在
    // 殘留值之後再追加一行時也不會讓整份 meta 因重複鍵解析失敗。
}

/// `reviewed_scope` 清單項：path 為 repo-root 相對、`/` 分隔（Windows 路徑
/// 正規化後寫入）；hash 為內容 CRLF→LF 正規化後的 SHA-256（design D3）。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ReviewedScopeEntry {
    pub path: String,
    pub hash: String,
}

impl ChangeMeta {
    /// Parse a raw metadata document. A missing (or empty/null) document yields
    /// the defaults; a document that exists but cannot parse → `Err` with the
    /// parser's reason (fail-closed, never defaults). Store implementations
    /// carry that reason as [`Change::meta_error`] so listing never breaks.
    pub fn from_text(text: Option<&str>) -> Result<ChangeMeta, String> {
        let Some(s) = text else {
            return Ok(ChangeMeta::default());
        };
        let mut meta: ChangeMeta = crate::config::parse_lenient_or_reason(s)?;
        meta.fields = crate::fields::read(&KeyLines::whole(s));
        meta.normalize();
        Ok(meta)
    }

    /// 由已結構化的欄位（SDK store bridge、remote drift）組一份 meta：`fill` 填欄位，
    /// 收尾時跑與 [`Self::from_text`] 同一道收斂（[`Self::normalize`]）。`ChangeMeta` 帶
    /// `#[non_exhaustive]`，core 以外不能用字面值建構；從 `default()` 逐欄填值會
    /// 跳過收斂，填欄位一律走這裡。
    pub fn from_fields(fill: impl FnOnce(&mut ChangeMeta)) -> ChangeMeta {
        let mut meta = ChangeMeta::default();
        fill(&mut meta);
        meta.normalize();
        meta
    }

    /// [`Self::from_text`] 與 [`Self::from_fields`] 共用的收尾：每一個讀取端拿到的都是
    /// 收斂後的值，metadata 的原文不動。Idempotent.
    fn normalize(&mut self) {
        // 空白的 `schema` 視同沒有這個鍵（舊版工具會寫出 `schema: ''`）：留著空字串時，
        // `schema_name()` 會指名一個叫空字串的產出流程，而直接看 `schema` 有沒有值的
        // 讀取端（`show` 的成對回報、依建立日排序）會把它當成有值。
        if self.schema.as_deref().is_some_and(|s| s.trim().is_empty()) {
            self.schema = None;
        }
        self.collapse_time_fields();
    }

    /// Time fields written as RFC 3339 stamps collapse to their date part, so every
    /// output point keeps emitting `YYYY-MM-DD` (process-cost-metrics design D2);
    /// plain dates and unrecognised values stay verbatim. The two stamp times keep
    /// their original first (`stampedAtTime`). Idempotent.
    fn collapse_time_fields(&mut self) {
        for (at, at_time) in [
            (&self.reviewed_at, &mut self.reviewed_at_time),
            (&self.verified_at, &mut self.verified_at_time),
        ] {
            if let Some(value) = at.as_deref().filter(|v| chrono::DateTime::parse_from_rfc3339(v).is_ok()) {
                *at_time = Some(value.to_string());
            }
        }
        let time_fields = [
            &mut self.created,
            &mut self.started_at,
            &mut self.ready_at,
            &mut self.reviewed_at,
            &mut self.verified_at,
        ];
        for value in time_fields.into_iter().flatten() {
            if chrono::DateTime::parse_from_rfc3339(value).is_ok() {
                value.truncate(10);
            }
        }
    }
    pub fn schema_name(&self) -> String {
        self.schema
            .clone()
            .unwrap_or_else(|| "spec-driven".to_string())
    }

    /// 一個品質站的章在這份 meta 裡的全部欄位（lifecycle-station-anchors D1）：「這個站的
    /// 章住在哪些欄位」只有這一份對映。對 `StationId` 窮舉 match——第三站來時漏補臂是
    /// 編譯錯誤，不會靜默讀到空章。
    pub fn stamp(&self, st: &Station) -> Stamp<'_> {
        match st.id {
            StationId::Review => Stamp {
                at: self.reviewed_at.as_deref(),
                by: self.reviewed_by.as_deref(),
                with: self.reviewed_with.as_deref(),
                tasks_total: self.reviewed_tasks_total,
                rounds: self.reviewed_rounds,
                commit: self.reviewed_commit.as_deref(),
                scope: &self.reviewed_scope,
                at_time: self.reviewed_at_time.as_deref(),
                outstanding: self.reviewed_outstanding,
                missing: &self.reviewed_missing,
                carried_at: self.reviewed_carried_at.as_deref(),
            },
            StationId::Verify => Stamp {
                at: self.verified_at.as_deref(),
                by: self.verified_by.as_deref(),
                with: self.verified_with.as_deref(),
                tasks_total: self.verified_tasks_total,
                rounds: self.verified_rounds,
                commit: self.verified_commit.as_deref(),
                scope: &self.verified_scope,
                at_time: self.verified_at_time.as_deref(),
                outstanding: self.verified_outstanding,
                missing: &self.verified_missing,
                carried_at: self.verified_carried_at.as_deref(),
            },
        }
    }

    /// 章的三個錨（凍結判定與「是否已蓋章」的原料），取自 [`Self::stamp`]。
    pub fn anchors(&self, st: &Station) -> StampAnchors<'_> {
        self.stamp(st).anchors()
    }

    /// 一個品質站歷次蓋章累加的回合數（process-cost-metrics D1），取自 [`Self::stamp`]。
    pub fn stamp_rounds(&self, st: &Station) -> Option<u64> {
        self.stamp(st).rounds
    }

    /// The discussions this change was promoted from or linked to. `from_discussion`
    /// is a comma-separated accumulator (mirroring the discussion side's `promoted_to`)
    /// so a change can carry several source discussions — the first entry is its
    /// originating discussion. A single value is the degenerate one-element list;
    /// absent reads as empty.
    pub fn from_discussions(&self) -> Vec<String> {
        comma_list(self.from_discussion.as_deref())
    }

    /// The discussions this change reflected then went stale against (re-concluded after
    /// seal), read from the `restale_from` comma accumulator. Mirrors [`from_discussions`]:
    /// a single value is the one-element list, absent reads as empty.
    pub fn restale_from(&self) -> Vec<String> {
        comma_list(self.restale_from.as_deref())
    }

    /// The changes this one declares as prerequisites, read from the `depends_on`
    /// comma list the way [`restale_from`] reads its accumulator: split, trim, drop
    /// empties; absent reads as empty. The list is the meta's verbatim declaration —
    /// whether an entry is still active is the plan module's call.
    pub fn depends_on(&self) -> Vec<String> {
        comma_list(self.depends_on.as_deref())
    }
}

/// A comma-list accumulator field as its entries: split on `,`, trim, drop
/// empties; an absent field reads as empty.
fn comma_list(value: Option<&str>) -> Vec<String> {
    value
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Workspace-relative display path of `change`'s data file `file` under `spec_dir`.
pub fn change_meta_file(spec_dir: &str, change: &str, file: &str) -> String {
    format!("{spec_dir}/changes/{change}/{file}")
}

/// A change's `.meta.yaml` exists but cannot be parsed. Fail-closed
/// (design 決策二): every flow that reads or writes the change's metadata
/// semantics refuses with this error instead of proceeding on defaults.
/// Display mirrors [`crate::config::ConfigError`] (`invalid <path>: <reason>`);
/// the command layer maps it to `invalid_config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaError {
    pub change: String,
    /// Workspace-relative display path of the broken metadata document.
    pub file: String,
    /// Parse-failure reason as reported by the YAML parser.
    pub reason: String,
}

impl MetaError {
    /// The error for `change`'s data file in `store`.
    pub fn new(store: &dyn Store, change: &str, reason: String) -> MetaError {
        MetaError {
            change: change.to_string(),
            file: store.change_meta_display(change),
            reason,
        }
    }
}

impl std::fmt::Display for MetaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid {}: {}", self.file, self.reason)
    }
}

impl std::error::Error for MetaError {}

/// The fail-closed gate shared by every flow that holds a resolved [`Change`]:
/// corrupt metadata refuses with [`MetaError`], valid or absent metadata passes.
pub fn require_valid_meta(store: &dyn Store, change: &Change) -> Result<(), MetaError> {
    match &change.meta_error {
        Some(reason) => Err(MetaError::new(store, &change.name, reason.clone())),
        None => Ok(()),
    }
}

/// Text-level twin of [`require_valid_meta`] for flows that operate on the raw
/// metadata document (text surgery paths): existing-but-unparsable text refuses
/// with [`MetaError`]; missing text keeps its default semantics and passes. The
/// parsed metadata comes back for callers that also read it.
pub fn check_meta_text(
    store: &dyn Store,
    change: &str,
    text: Option<&str>,
) -> Result<ChangeMeta, MetaError> {
    ChangeMeta::from_text(text).map_err(|reason| MetaError::new(store, change, reason))
}

/// A discovered change.
#[derive(Debug, Clone)]
pub struct Change {
    pub name: String,
    /// Display location of the change's documents (rendered in payloads and
    /// human output; content access goes through the [`Store`]).
    pub dir: PathBuf,
    pub meta: ChangeMeta,
    /// Parse-failure reason when `.meta.yaml` exists but is corrupt — the
    /// change is listed with default `meta` for display, and every verb that
    /// needs metadata semantics must refuse (fail-closed). `None` = valid or
    /// absent metadata.
    pub meta_error: Option<String>,
}

/// List active changes, sorted by name.
pub fn list_changes(store: &dyn Store) -> Vec<Change> {
    store.list_changes()
}

/// A change's lifecycle stage as the board and the plan see it (change-plan
/// design D7) — one rule for every consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Every task checked (and there is at least one): closest to archive.
    Ready,
    /// Started (a `started_at` stamp) or any task checked — the fallback covers
    /// tasks.md edits that bypassed the verbs.
    InProgress,
    /// Neither.
    Proposed,
}

impl Stage {
    /// Every stage once — the exhaustive match below stops the build when a
    /// variant is added, so neither this list nor [`Stage::parse`] can miss it.
    const ALL: [Stage; 3] = [Stage::Ready, Stage::InProgress, Stage::Proposed];

    /// The plan payload's `stage` string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Stage::Ready => "ready",
            Stage::InProgress => "in-progress",
            Stage::Proposed => "proposed",
        }
    }

    /// The inverse of [`Stage::as_str`] — the string table stays in `as_str`
    /// alone; `None` for any other string, so a caller reading the plan payload
    /// from elsewhere decides how to report it.
    pub fn parse(s: &str) -> Option<Stage> {
        Stage::ALL.into_iter().find(|stage| stage.as_str() == s)
    }
}

// A new `Stage` variant fails to compile here: add it to `Stage::ALL` as well.
const _: () = match Stage::Ready {
    Stage::Ready | Stage::InProgress | Stage::Proposed => (),
};

/// The plan payload carries the stage as its string form — one source for
/// `as_str` and the wire (`"ready"` / `"in-progress"` / `"proposed"`).
impl serde::Serialize for Stage {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// Derive a change's [`Stage`] from its task counts and started stamp — the
/// same rule the desktop board's column derivation uses.
pub fn stage(store: &dyn Store, change: &Change) -> Stage {
    let (complete, total) = crate::listing::task_counts(store, change);
    stage_of(complete, total, change.meta.started_at.is_some())
}

/// The [`Stage`] rule without the store: for an output that already holds the
/// task counts and the metadata.
pub fn stage_of(complete: usize, total: usize, started: bool) -> Stage {
    if total > 0 && complete >= total {
        Stage::Ready
    } else if started || complete > 0 {
        Stage::InProgress
    } else {
        Stage::Proposed
    }
}

/// The two keys every output derives from a change's task counts and its
/// readable metadata — the detailed list, `show --json` and the HTTP change
/// list all take them from here, so a derived key is added in one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub stage: Stage,
    /// [`shown_ready_at`] of the recorded ready time.
    pub ready_at: Option<String>,
}

impl Progress {
    pub fn of(started_at: Option<&str>, ready_at: Option<&str>, complete: usize, total: usize) -> Progress {
        Progress { stage: stage_of(complete, total, started_at.is_some()), ready_at: shown_ready_at(ready_at, complete, total) }
    }
}

/// The `readyAt` an output gives: the recorded `ready_at`, only while there
/// is at least one task and every task is checked. A task unchecked after the
/// record (`task undone` leaves the record in place) hides it.
pub fn shown_ready_at(ready_at: Option<&str>, complete: usize, total: usize) -> Option<String> {
    ready_at.filter(|_| total > 0 && complete >= total).map(str::to_string)
}

/// 編輯一個 change 的 meta 文件：讀原文 → fail-closed 解析 → 套 `edit` 閉包做
/// `KeyLines` 手術 → 文字有變才回寫（其餘位元組逐字保留，永不重新序列化）。
///
/// - `Ok(None)`：change 沒有 meta 文件——「不存在」的訊息與靜默語意留給呼叫端。
/// - `Err(MetaError)`：文件存在但解析失敗，零寫入（可 `downcast_ref` 分辨）。
/// - 閉包 `Err` 原樣傳出，零寫入；閉包沒改任何行時也零寫入（冪等路徑）。
///
/// 名稱的守衛（[`find_change`] 或 [`ensure_change_name`]）也留在呼叫端：各動詞對非法名稱的
/// 訊息不同。
pub fn edit_meta<T>(
    store: &dyn Store,
    name: &str,
    edit: impl FnOnce(&mut KeyLines) -> anyhow::Result<T>,
) -> anyhow::Result<Option<T>> {
    Ok(edit_meta_wrote(store, name, edit)?.map(|(out, _)| out))
}

/// [`edit_meta`]，並回報這次有沒有回寫：閉包沒改任何行時是 `false`。
pub fn edit_meta_wrote<T>(
    store: &dyn Store,
    name: &str,
    edit: impl FnOnce(&mut KeyLines) -> anyhow::Result<T>,
) -> anyhow::Result<Option<(T, bool)>> {
    let Some(meta) = store.read_change_meta(name) else {
        return Ok(None);
    };
    check_meta_text(store, name, Some(&meta))?;
    let mut lines = KeyLines::whole(&meta);
    let out = edit(&mut lines)?;
    let edited = lines.text();
    let wrote = edited != meta;
    if wrote {
        store.write_change_meta(name, &edited)?;
    }
    Ok(Some((out, wrote)))
}

/// 寫入（或原位更新）一個 change 的看板排序鍵 `board_rank`；其餘欄位逐位元組
/// 保留。非法 rank、非單一路徑段名稱、change 不存在皆回明確錯誤。
pub fn set_board_rank(store: &dyn Store, name: &str, rank: &str) -> anyhow::Result<()> {
    if !crate::util::is_valid_board_rank(rank) {
        anyhow::bail!("invalid board rank '{rank}' — lowercase ASCII letters only");
    }
    ensure_change_name(name)?;
    if edit_meta(store, name, |m| m.set("board_rank", rank))?.is_none() {
        anyhow::bail!("change not found: {name}");
    }
    Ok(())
}

/// 呼叫端回報的 commit（蓋章、落地回報）：去掉前後空白後是 7 到 64 個十六進位字元，
/// 否則是呼叫端參數錯誤。只看形狀——引擎沒有 repo，不查它是否存在。
pub fn checked_commit(raw: &str) -> anyhow::Result<String> {
    let commit = raw.trim();
    if !(7..=64).contains(&commit.len()) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        anyhow::bail!(crate::command::InvalidContent(format!(
            "invalid commit {raw:?} — expected 7 to 64 hexadecimal characters"
        )));
    }
    Ok(commit.to_string())
}

/// 呼叫端回報的分支名稱（開工、落地回報）：1 到 255 個字元、不含控制字元與空白，
/// 而且 metadata 存得進去；否則是呼叫端參數錯誤。只看名稱本身，不查分支是否存在。
pub fn checked_branch(raw: &str) -> anyhow::Result<&str> {
    let chars = raw.chars().count();
    if !(1..=255).contains(&chars) || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        anyhow::bail!(crate::command::InvalidContent(format!(
            "invalid branch {raw:?} — expected 1 to 255 characters with no whitespace or control characters"
        )));
    }
    // 形狀合格的名稱 YAML 不一定帶得了（U+FFFE 讀回來是別的字，整份文件從此解析不了）：
    // 照寫入的樣子寫一次，讀不回同一個字串就拒絕。
    let stored = format!("{}: {}\n", crate::inprogress::BRANCH_KEY, crate::util::yaml_roundtrip_scalar(raw));
    if !ChangeMeta::from_text(Some(&stored)).is_ok_and(|meta| meta.branch.as_deref() == Some(raw)) {
        anyhow::bail!(crate::command::InvalidContent(format!(
            "invalid branch {raw:?} — the change's metadata cannot record it"
        )));
    }
    Ok(raw)
}

/// Find an active change by name. A name that cannot be a change's name is
/// never looked up ([`is_change_name`]).
pub fn find_change(store: &dyn Store, name: &str) -> Option<Change> {
    if !is_change_name(name) {
        return None;
    }
    store.find_change(name)
}

/// Whether `name` can be a change's name at all: one path segment that is not
/// a dot name and not `archive`, the name the archive itself has among the
/// changes. A store may find a change by probing a directory; such a store
/// would answer `..` with the folder above the changes, `archive` with the
/// archive, and `archive/<name>` with an archived change read as an active one.
fn is_change_name(name: &str) -> bool {
    !is_reserved_name(name) && name != ".." && !name.contains(['/', '\\'])
}

/// Whether `name` is the folder of the changes itself or the archive in it.
fn is_reserved_name(name: &str) -> bool {
    matches!(name, "" | "." | "archive")
}

/// Whether an active change has this name, for a verb that goes straight to
/// the change's documents. A store that probes a directory finds one for a
/// reserved name too. A path is [`ensure_change_name`]'s to refuse.
pub fn change_exists(store: &dyn Store, name: &str) -> bool {
    !is_reserved_name(name) && store.change_exists(name)
}

/// Whether `name` is one path segment. Anything else (`:` is a drive on
/// Windows) can lead a store that joins names onto a folder out of the
/// changes, to a document that is no change's.
pub(crate) fn is_single_segment(name: &str) -> bool {
    !name.contains(['/', '\\', ':']) && !name.contains("..")
}

/// The check before a verb writes under a change name it did not look up with
/// [`find_change`]: into the change's documents, or into a folder named after
/// the change. It refuses a path only: whether there is such a change is the
/// store's to say.
pub fn ensure_change_name(name: &str) -> anyhow::Result<()> {
    if is_single_segment(name) {
        return Ok(());
    }
    anyhow::bail!("invalid change name: {name}")
}

/// Where a change name leads.
pub enum Located {
    Active(Change),
    /// The archived name.
    Archived(String),
}

/// Find `name`: the active change of that name, else the archived change the
/// name stands for ([`archived_change_name`]). The archive is only looked at
/// when no active change has the name.
pub fn locate_change(store: &dyn Store, name: &str) -> Option<Located> {
    if !is_change_name(name) {
        return None;
    }
    match find_change(store, name) {
        Some(change) => Some(Located::Active(change)),
        None => archived_change_name(store, name).map(Located::Archived),
    }
}

/// The archived name `name` stands for:
///
/// - an archived name with its date, given as it is → that archived change;
/// - else a change's own name → its newest archive (`<date>-<name>`; the
///   dates sort as text, so the greatest is the newest);
/// - else an older archive that holds the change under its bare name.
pub fn archived_change_name(store: &dyn Store, name: &str) -> Option<String> {
    use crate::util::strip_date_prefix;
    let archived = store.list_archived_changes();
    let exact = || archived.iter().any(|dated| dated == name).then(|| name.to_string());
    if strip_date_prefix(name) != name {
        if let Some(found) = exact() {
            return Some(found);
        }
    }
    archived
        .iter()
        .filter(|dated| dated.as_str() != name && strip_date_prefix(dated) == name)
        .max()
        .cloned()
        .or_else(exact)
}

/// Whether an artifact's output exists and has content.
pub fn artifact_done(store: &dyn Store, change: &str, artifact: &Artifact) -> bool {
    // Done-ness is EXISTS-based — an empty file counts (frozen rule). A glob-style output
    // (e.g. "specs/**/*.md") is done when any matching delta spec exists.
    if artifact.output_path.contains("**") {
        return !store.delta_capabilities(change).is_empty();
    }
    store.artifact_exists(change, &artifact.output_path)
}

/// The artifact identifier of a capability's delta spec inside a change.
pub fn delta_spec_artifact(cap: &str) -> String {
    format!("specs/{cap}/spec.md")
}

/// Number of `### Requirement:` declarations under an ADDED/MODIFIED/REMOVED section. A RENAMED
/// section (FROM:/TO:) and empty operation headers contribute zero — a delta spec must
/// contain at least one applied operation.
pub fn op_requirement_count(text: &str) -> usize {
    let mut op = "";
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("## ") {
            if rest.trim_end().ends_with("Requirements") {
                op = rest.split_whitespace().next().unwrap_or("");
            }
        } else if t.starts_with("### Requirement:")
            && matches!(op, "ADDED" | "MODIFIED" | "REMOVED")
        {
            count += 1;
        }
    }
    count
}

/// A line-start `### Requirement:` that is not under an ADDED/MODIFIED/REMOVED section (a malformed
/// delta — requirement declared with no operation heading).
pub fn has_orphan_requirement(text: &str) -> bool {
    let mut op = "";
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("## ") {
            if rest.trim_end().ends_with("Requirements") {
                op = rest.split_whitespace().next().unwrap_or("");
            }
        } else if t.starts_with("### Requirement:") && !matches!(op, "ADDED" | "MODIFIED" | "REMOVED") {
            return true;
        }
    }
    false
}

/// Whether a delta spec body has an applicable operation (ADDED/MODIFIED/REMOVED with a requirement).
pub fn has_delta_operation(text: &str) -> bool {
    // Speclink divergence #4: a RENAMED section with at least one valid FROM/TO pair
    // counts as an operation, so a pure-rename delta validates and archives.
    op_requirement_count(text) > 0 || !rename_pairs(text).is_empty()
}

/// Purpose 內容的最低字元門檻（design D1）。長度以字元計（`chars().count()`，
/// 非 bytes）——中文 Purpose 不因 UTF-8 多位元組被高估。
pub const MIN_PURPOSE_LENGTH: usize = 50;

/// archive 建立新正式規格時、delta 未提供 Purpose 所寫入的佔位文案前綴
/// （design D5）。佔位產生器、正式規格驗證與桌面清單的佔位偵測共用這一份。
pub const PURPOSE_TBD_PREFIX: &str = "TBD - created by archiving";

/// Purpose 不合格的兩種樣態（design D1）。合格＝`purpose_defect` 回 `None`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurposeDefect {
    /// 缺 `## Purpose` 區段，或區段存在但內容為空。
    Missing,
    /// 內容非空但不足 [`MIN_PURPOSE_LENGTH`]，帶實際字元數。
    TooShort(usize),
}

impl PurposeDefect {
    /// 供守門訊息逐字轉載的原因句（archive 違規列與 validate 錯誤共用一份措辭）。
    pub fn reason(&self) -> String {
        match self {
            PurposeDefect::Missing => {
                "no `## Purpose` section, or its content is empty".to_string()
            }
            PurposeDefect::TooShort(n) => format!(
                "Purpose content is {n} characters — below the \
{MIN_PURPOSE_LENGTH}-character minimum"
            ),
        }
    }
}

/// A spec document's own `## Purpose` section content, trimmed — `None` when the
/// section is absent or holds nothing but whitespace. The section ends at the next
/// `## ` heading, so an operation section never leaks into it.
pub fn purpose_content(text: &str) -> Option<String> {
    let normalized = text.replace("\r\n", "\n");
    let mut body: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in normalized.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("## ") {
            if inside {
                break;
            }
            inside = rest.trim() == "Purpose";
            continue;
        }
        if inside {
            body.push(line);
        }
    }
    let content = body.join("\n").trim().to_string();
    (!content.is_empty()).then_some(content)
}

/// 合格判準的單一定義（design D1）：存在 `## Purpose` 區段、內容非空、且
/// trim 後達 [`MIN_PURPOSE_LENGTH`] 字元。change 驗證的早期檢查、封存守門與
/// 正式規格驗證都問這一個函式，不合格的定義只有一份。
pub fn purpose_defect(text: &str) -> Option<PurposeDefect> {
    match purpose_content(text) {
        None => Some(PurposeDefect::Missing),
        Some(content) => {
            let len = content.chars().count();
            (len < MIN_PURPOSE_LENGTH).then_some(PurposeDefect::TooShort(len))
        }
    }
}

/// Rename pairs from `## RENAMED Requirements` sections (speclink divergence #4 —
/// renames are actually applied). Both documented syntaxes:
/// - bullet form: `- FROM: `### Requirement: Old`` / `- TO: `### Requirement: New``
///   (bold markers and bare names accepted)
/// - header form: `### Requirement: Old` followed by a `TO: New` line
pub fn rename_pairs(text: &str) -> Vec<(String, String)> {
    rename_scan(text).0
}

/// Rename sources that never pair with a TO: target — an orphan FROM (bullet or header
/// form), a FROM overwritten by the next one, or a TO with an empty value. The archive
/// merge gate refuses these instead of silently dropping the operation.
pub fn rename_dangling_sources(text: &str) -> Vec<String> {
    rename_scan(text).1
}

/// One pass over the RENAMED sections: completed (from, to) pairs plus the sources
/// that fell through unpaired.
fn rename_scan(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    fn req_name(raw: &str) -> String {
        let s = raw.trim().trim_matches('`').trim();
        s.strip_prefix("### Requirement:").map(str::trim).unwrap_or(s).to_string()
    }
    let mut pairs = Vec::new();
    let mut dangling = Vec::new();
    let mut in_renamed = false;
    let mut from: Option<String> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("## ") {
            if rest.trim_end().ends_with("Requirements") {
                in_renamed = rest.split_whitespace().next() == Some("RENAMED");
                dangling.extend(from.take());
                continue;
            }
        }
        if !in_renamed {
            continue;
        }
        if let Some(name) = t.strip_prefix("### Requirement:") {
            dangling.extend(from.replace(name.trim().to_string()));
            continue;
        }
        let norm = t.trim().trim_start_matches("- ").replace("**", "");
        if let Some(v) = norm.strip_prefix("FROM:") {
            let v = req_name(v);
            if !v.is_empty() {
                dangling.extend(from.replace(v));
            }
        } else if let Some(v) = norm.strip_prefix("TO:") {
            let v = req_name(v);
            match (from.take(), v.is_empty()) {
                (Some(f), false) => pairs.push((f, v)),
                (Some(f), true) => dangling.push(f),
                (None, _) => {}
            }
        }
    }
    dangling.extend(from);
    (pairs, dangling)
}

/// DAG status of a single artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactStatus {
    Done,
    Ready,
    Blocked,
}

impl ArtifactStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ArtifactStatus::Done => "done",
            ArtifactStatus::Ready => "ready",
            ArtifactStatus::Blocked => "blocked",
        }
    }
}

/// Compute the status of every artifact in the schema for a change.
pub fn artifact_statuses(schema: &Schema, store: &dyn Store, change: &str) -> Vec<(String, ArtifactStatus)> {
    // First pass: done-ness.
    let mut done: std::collections::HashMap<&str, bool> = std::collections::HashMap::new();
    for a in &schema.artifacts {
        done.insert(a.id.as_str(), artifact_done(store, change, a));
    }
    // Second pass: ready/blocked based on requires.
    let mut out = Vec::new();
    for a in &schema.artifacts {
        let status = if *done.get(a.id.as_str()).unwrap_or(&false) {
            ArtifactStatus::Done
        } else if a.requires.iter().all(|r| *done.get(r.as_str()).unwrap_or(&false)) {
            ArtifactStatus::Ready
        } else {
            ArtifactStatus::Blocked
        };
        out.push((a.id.clone(), status));
    }
    out
}

/// Which artifact ids block a given artifact (unmet requires).
pub fn blocked_by(schema: &Schema, store: &dyn Store, change: &str, id: &str) -> Vec<String> {
    let Some(a) = schema.artifact(id) else {
        return Vec::new();
    };
    a.requires
        .iter()
        .filter(|r| {
            schema
                .artifact(r)
                .map(|ra| !artifact_done(store, change, ra))
                .unwrap_or(false)
        })
        .map(|s| s.to_string())
        .collect()
}

/// Whether EVERY artifact in the schema is done (an absent optional artifact
/// such as `design` keeps the change incomplete).
pub fn is_complete(schema: &Schema, store: &dyn Store, change: &str) -> bool {
    schema
        .artifacts
        .iter()
        .all(|a| artifact_done(store, change, a))
}

/// Artifacts in the schema that are not yet done (used for analyze "Missing" reporting).
pub fn missing_artifacts(schema: &Schema, store: &dyn Store, change: &str) -> Vec<String> {
    schema
        .artifacts
        .iter()
        .filter(|a| !artifact_done(store, change, a))
        .map(|a| a.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::ChangeMeta;
    use crate::store::Store;
    use crate::teststore::TestStore;

    // --- the lookup of a change by name ---

    fn archive_of(names: &[&str]) -> TestStore {
        let store = TestStore::default();
        for name in names {
            store.archived_metas.borrow_mut().insert(name.to_string(), "schema: spec-driven\n".to_string());
        }
        store
    }

    #[test]
    fn find_change_never_looks_up_a_name_that_is_no_change_name() {
        // This double answers for every name it holds, as a store that probes
        // a directory would for `..` or `archive/<name>`.
        let store = TestStore::default();
        for name in ["..", ".", "", "archive", "archive/2026-11-12-demo", "demo/../other", "a\\b", "../discussions"] {
            store.metas.borrow_mut().insert(name.to_string(), "schema: spec-driven\n".to_string());
            assert!(super::find_change(&store, name).is_none(), "{name:?}");
            assert!(super::locate_change(&store, name).is_none(), "{name:?}");
        }
        store.metas.borrow_mut().insert("demo".to_string(), "schema: spec-driven\n".to_string());
        assert_eq!(super::find_change(&store, "demo").map(|c| c.name).as_deref(), Some("demo"));
        // A name that only looks like the reserved one is a name like any other.
        store.metas.borrow_mut().insert("archive-tools".to_string(), "schema: spec-driven\n".to_string());
        assert!(super::find_change(&store, "archive-tools").is_some());
    }

    #[test]
    fn a_name_that_is_a_path_is_refused_before_a_write() {
        for name in ["../evil", "a/b", "a\\b", "c:d", "a..b", "..", "archive/2026-11-12-demo"] {
            let err = super::ensure_change_name(name).expect_err(name);
            assert_eq!(err.to_string(), format!("invalid change name: {name}"));
        }
        for name in ["demo", "archive-tools", "v1.2"] {
            assert!(super::ensure_change_name(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn a_changes_own_name_stands_for_its_newest_archive() {
        let store = archive_of(&["2026-10-01-demo", "2026-11-12-demo", "2026-11-30-other", "2026-01-01-foo-demo"]);
        assert_eq!(super::archived_change_name(&store, "demo").as_deref(), Some("2026-11-12-demo"));
        assert_eq!(super::archived_change_name(&store, "2026-10-01-demo").as_deref(), Some("2026-10-01-demo"));
        assert_eq!(super::archived_change_name(&store, "ghost"), None);
        // Only the date goes: `foo-demo` is another change.
        assert_eq!(super::archived_change_name(&store, "foo-demo").as_deref(), Some("2026-01-01-foo-demo"));
    }

    #[test]
    fn a_dated_archive_is_newer_than_an_older_one_under_the_bare_name() {
        // As text, `demo` sorts after every dated name; it is still the older one.
        let store = archive_of(&["demo", "2026-11-12-demo"]);
        assert_eq!(super::archived_change_name(&store, "demo").as_deref(), Some("2026-11-12-demo"));
        // With no dated archive, the bare name is what there is.
        let store = archive_of(&["demo"]);
        assert_eq!(super::archived_change_name(&store, "demo").as_deref(), Some("demo"));
    }

    #[test]
    fn an_archived_name_given_as_it_is_wins_over_a_change_named_like_it() {
        // `2026-01-01-foo` is the archive of `foo`; a change that was itself
        // named `2026-01-01-foo` was archived later under a second date.
        let store = archive_of(&["2026-01-01-foo", "2026-05-05-2026-01-01-foo"]);
        assert_eq!(super::archived_change_name(&store, "2026-01-01-foo").as_deref(), Some("2026-01-01-foo"));
        assert_eq!(super::archived_change_name(&store, "foo").as_deref(), Some("2026-01-01-foo"));
        // Without the exact archive, the dated name is a change's own name.
        let store = archive_of(&["2026-05-05-2026-01-01-foo"]);
        assert_eq!(
            super::archived_change_name(&store, "2026-01-01-foo").as_deref(),
            Some("2026-05-05-2026-01-01-foo")
        );
    }

    #[test]
    fn an_active_change_is_found_before_the_archive() {
        let store = archive_of(&["2026-11-12-demo"]);
        assert!(matches!(super::locate_change(&store, "demo"), Some(super::Located::Archived(dated)) if dated == "2026-11-12-demo"));
        store.metas.borrow_mut().insert("demo".to_string(), "schema: spec-driven\n".to_string());
        assert!(matches!(super::locate_change(&store, "demo"), Some(super::Located::Active(change)) if change.name == "demo"));
    }

    // --- from_text fail-closed（design 決策一：存在但解析失敗回 Err）---

    #[test]
    fn meta_from_text_bad_yaml_is_an_error_with_the_parse_reason() {
        // spec「change metadata 損壞的跨入口處置」：存在但 YAML 解析失敗
        // 不得靜默退回預設——回帶解析原因的錯誤。
        for bad in [": : :\n", "schema: [unclosed\n", "schema:\n  - a\n - b\n"] {
            let err = ChangeMeta::from_text(Some(bad))
                .expect_err("corrupt YAML must fail closed");
            assert!(!err.is_empty(), "parse reason must not be empty for {bad:?}");
        }
    }

    #[test]
    fn meta_from_text_missing_empty_and_absent_fields_give_defaults() {
        // 向後相容不變：缺檔（None）、空／純註解文件與欄位缺席仍回預設。
        let m = ChangeMeta::from_text(None).expect("missing document → defaults");
        assert!(m.schema.is_none());
        for text in ["", "   \n", "# comment only\n"] {
            let m = ChangeMeta::from_text(Some(text))
                .unwrap_or_else(|e| panic!("{text:?} must give defaults, got: {e}"));
            assert!(m.schema.is_none());
            assert_eq!(m.schema_name(), "spec-driven");
        }
        let m = ChangeMeta::from_text(Some("created: 2026-07-01\n")).expect("absent fields → defaults");
        assert!(m.schema.is_none());
        assert!(m.started_at.is_none());
    }

    #[test]
    fn blank_schema_reads_as_no_schema_in_from_text() {
        // spec「change metadata 的 schema 空白時視同沒有設定」的 Example 表：空字串、
        // 只有空白、`~` 與沒有這個鍵四種寫法都是沒有值，產出流程是預設的 spec-driven。
        for text in ["schema: ''\n", "schema: '   '\n", "schema: ~\n", "created: 2026-03-01\n"] {
            let m = ChangeMeta::from_text(Some(text))
                .unwrap_or_else(|e| panic!("{text:?} must parse, got: {e}"));
            assert!(m.schema.is_none(), "{text:?} must read as no schema, got {:?}", m.schema);
            assert_eq!(m.schema_name(), "spec-driven", "{text:?}");
        }
        // 有名稱的對照：照字面保留。
        let named = ChangeMeta::from_text(Some("schema: no-spec-change\n")).expect("meta parses");
        assert_eq!(named.schema.as_deref(), Some("no-spec-change"));
        assert_eq!(named.schema_name(), "no-spec-change");
    }

    #[test]
    fn blank_schema_reads_as_no_schema_in_from_fields() {
        // SDK store bridge 與 remote drift 不經 from_text：from_fields 收尾時跑同一道收斂。
        for blank in ["", "   "] {
            let meta = ChangeMeta::from_fields(|m| m.schema = Some(blank.into()));
            assert!(meta.schema.is_none(), "{blank:?} must read as no schema");
            assert_eq!(meta.schema_name(), "spec-driven");
        }
        let named = ChangeMeta::from_fields(|m| m.schema = Some("no-spec-change".into()));
        assert_eq!(named.schema.as_deref(), Some("no-spec-change"));
    }

    #[test]
    fn meta_parses_board_rank_and_absent_reads_as_none() {
        // 看板排序欄位（speclink 桌面延伸）：含 board_rank 的 meta 正常解析，
        // 舊 meta（無此欄位）讀為 None——排序回退現行規則。
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\nboard_rank: n\n")).expect("meta parses");
        assert_eq!(meta.board_rank.as_deref(), Some("n"));
        let old = ChangeMeta::from_text(Some("schema: spec-driven\ncreated: 2026-07-01\n")).expect("meta parses");
        assert!(old.board_rank.is_none());
    }

    const STAMPED_META: &str = "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: Base Line <base@example.com>\ncreated_with: claude\nstarted_at: 2026-07-03\nstarted_by: Worker <w@example.com>\nstarted_with: claude\n";

    #[test]
    fn set_board_rank_appends_and_preserves_existing_fields_verbatim() {
        // spec「meta 寫入路徑對 board_rank 互不破壞」：寫回除 board_rank 外
        // 逐位元組保留（沿 started_* 的 read → append → write 機制）。
        let store = TestStore::with_meta("demo", STAMPED_META);
        super::set_board_rank(&store, "demo", "n").unwrap();
        let meta = store.meta("demo");
        assert!(
            meta.starts_with(STAMPED_META),
            "existing fields must be preserved byte-for-byte, got: {meta}"
        );
        assert_eq!(&meta[STAMPED_META.len()..], "board_rank: n\n");
        assert_eq!(
            ChangeMeta::from_text(Some(&meta)).expect("meta parses").board_rank.as_deref(),
            Some("n")
        );
    }

    #[test]
    fn set_board_rank_replaces_existing_line_in_place() {
        // 更新既有 rank：原行原位代換（欄位順序保留），其餘逐位元組不變。
        let store = TestStore::with_meta(
            "demo",
            "schema: spec-driven\nboard_rank: b\ncreated: 2026-07-01\n",
        );
        super::set_board_rank(&store, "demo", "abn").unwrap();
        assert_eq!(
            store.meta("demo"),
            "schema: spec-driven\nboard_rank: abn\ncreated: 2026-07-01\n"
        );
    }

    #[test]
    fn set_board_rank_handles_meta_missing_trailing_newline() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-07-01");
        super::set_board_rank(&store, "demo", "n").unwrap();
        assert_eq!(
            store.meta("demo"),
            "schema: spec-driven\ncreated: 2026-07-01\nboard_rank: n\n"
        );
    }

    #[test]
    fn set_board_rank_rejects_invalid_values_without_writing() {
        // 系統邊界驗證（sharp edge）：rank 僅小寫英文字母——空值、大寫、數字、
        // 空白與換行注入一律拒絕且零寫入（換行會注入任意 YAML 欄位）。
        let store = TestStore::with_meta("demo", "schema: spec-driven\n");
        for bad in ["", "N", "a1", "a b", "a\nstarted_at: forged", "ranké"] {
            assert!(
                super::set_board_rank(&store, "demo", bad).is_err(),
                "invalid rank {bad:?} must be rejected"
            );
        }
        assert_eq!(*store.meta_writes.borrow(), 0, "invalid ranks must not write");
    }

    #[test]
    fn set_board_rank_refuses_on_corrupt_meta_without_writing() {
        // spec「排序寫入對壞 metadata 拒絕」：文字手術前先解析，壞檔回帶
        // 檔案位置與原因的錯誤且零寫入。
        const BAD: &str = ": : :\n\t bad yaml [unclosed\n";
        let store = TestStore::with_meta("demo", BAD);
        let err = super::set_board_rank(&store, "demo", "n").unwrap_err();
        assert!(
            err.to_string().contains("speclink/changes/demo/.meta.yaml"),
            "error must name the metadata file: {err}"
        );
        assert_eq!(store.meta("demo"), BAD, "meta byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "refusal must not write");
    }

    #[test]
    fn set_board_rank_errors_on_missing_change_and_unsafe_names() {
        // 不存在的 change 回明確錯誤（桌面以單行錯誤呈現，不靜默）；
        // 非單一路徑段名稱拒絕（沿 in-progress add 的同款防護）。
        let store = TestStore::with_meta("demo", "schema: spec-driven\n");
        assert!(super::set_board_rank(&store, "ghost", "n").is_err());
        assert!(super::set_board_rank(&store, "../evil", "n").is_err());
        assert!(super::set_board_rank(&store, "a/b", "n").is_err());
        assert_eq!(*store.meta_writes.borrow(), 0);
    }

    // --- edit_meta（design D2：讀→fail-closed 解析→套閉包→回寫）---

    #[test]
    fn edit_meta_returns_none_without_writing_when_the_meta_is_missing() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\n");
        let out = super::edit_meta(&store, "ghost", |m| {
            m.set("board_rank", "n")?;
            Ok(())
        })
        .unwrap();
        assert!(out.is_none());
        assert_eq!(*store.meta_writes.borrow(), 0);
    }

    #[test]
    fn edit_meta_refuses_corrupt_meta_with_meta_error_without_writing() {
        const BAD: &str = ": : :\n\t bad yaml [unclosed\n";
        let store = TestStore::with_meta("demo", BAD);
        let err = super::edit_meta(&store, "demo", |m| {
            m.set("board_rank", "n")?;
            Ok(())
        })
        .unwrap_err();
        let meta_err = err
            .downcast_ref::<super::MetaError>()
            .expect("corrupt meta must surface as MetaError");
        assert_eq!(meta_err.change, "demo");
        assert_eq!(store.meta("demo"), BAD, "meta byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "refusal must not write");
    }

    #[test]
    fn edit_meta_skips_the_write_when_the_closure_changes_nothing() {
        let store = TestStore::with_meta("demo", STAMPED_META);
        let out = super::edit_meta(&store, "demo", |m| Ok(m.get("schema").map(str::to_string)))
            .unwrap();
        assert_eq!(out, Some(Some("spec-driven".to_string())));
        assert_eq!(store.meta("demo"), STAMPED_META);
        assert_eq!(*store.meta_writes.borrow(), 0, "unchanged text must not write");
    }

    #[test]
    fn edit_meta_writes_exactly_once_and_preserves_the_rest_verbatim() {
        let store = TestStore::with_meta("demo", STAMPED_META);
        let out = super::edit_meta(&store, "demo", |m| {
            m.set("board_rank", "n")?;
            Ok(7)
        })
        .unwrap();
        assert_eq!(out, Some(7));
        assert_eq!(*store.meta_writes.borrow(), 1, "exactly one write");
        assert_eq!(store.meta("demo"), format!("{STAMPED_META}board_rank: n\n"));
    }

    #[test]
    fn edit_meta_wrote_tells_a_write_from_an_edit_that_changed_nothing() {
        let store = TestStore::with_meta("demo", STAMPED_META);
        let wrote = super::edit_meta_wrote(&store, "demo", |m| {
            m.set("board_rank", "n")?;
            Ok(7)
        })
        .unwrap();
        assert_eq!(wrote, Some((7, true)));
        let again = super::edit_meta_wrote(&store, "demo", |m| {
            m.set("board_rank", "n")?;
            Ok(8)
        })
        .unwrap();
        assert_eq!(again, Some((8, false)));
        assert_eq!(*store.meta_writes.borrow(), 1, "the second edit changed nothing");
        let ghost = super::edit_meta_wrote(&store, "ghost", |_| Ok(())).unwrap();
        assert!(ghost.is_none());
    }

    #[test]
    fn meta_without_started_fields_parses_as_not_started() {
        // Backward compatibility: pre-migration documents (no started_*) keep
        // parsing without warnings and read as "not started".
        let old = "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: Base Line <base@example.com>\n";
        let meta = ChangeMeta::from_text(Some(old)).expect("meta parses");
        assert_eq!(meta.schema.as_deref(), Some("spec-driven"));
        assert!(meta.started_at.is_none());
        assert!(meta.started_by.is_none());
        assert!(meta.started_with.is_none());
    }

    // --- 時間欄位：寫入時戳、對外輸出日期（process-cost-metrics design D2）---

    #[test]
    fn meta_collapses_rfc3339_time_fields_to_their_date_part() {
        // spec「change metadata 時間欄位寫入時戳、對外輸出日期」：解析層把時戳收斂成
        // 前 10 個字元；完整時戳只有流程成本（lifecycle/cost.rs）逐鍵讀原文取得。
        let text = "schema: spec-driven\ncreated: 2026-10-21T14:05:00+08:00\nstarted_at: 2026-10-22T09:00:00+08:00\nclaimed_at: 2026-10-23T10:00:00+00:00\nreviewed_at: 2026-10-24T23:59:59-05:00\nverified_at: 2026-10-25T00:00:01+08:00\narchived_at: 2026-10-26T16:30:00+08:00\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        assert_eq!(meta.created.as_deref(), Some("2026-10-21"));
        assert_eq!(meta.started_at.as_deref(), Some("2026-10-22"));
        assert_eq!(meta.reviewed_at.as_deref(), Some("2026-10-24"));
        assert_eq!(meta.verified_at.as_deref(), Some("2026-10-25"));
    }

    #[test]
    fn meta_keeps_claimed_at_as_written_and_reads_the_claimant_identifier() {
        // spec「認領記錄的讀取」：claimed_at 原樣輸出（`show --json` 的 `claimed.at`、
        // 線上的 `claimedAt`），所以它不在收斂的清單裡。把它移出清單前搜尋過
        // claimed_at：除了這個模組的測試，沒有任何輸出點讀 ChangeMeta 的這個欄位，
        // 所以沒有輸出因此從日期變成時戳。
        let text = "schema: spec-driven\ncreated: 2026-10-21T14:05:00+08:00\nclaimed_at: 2026-10-23T10:00:00+00:00\nclaimed_by: Alice\nclaimed_by_id: u_1\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        assert_eq!(meta.claimed_at.as_deref(), Some("2026-10-23T10:00:00+00:00"));
        assert_eq!(meta.claimed_by.as_deref(), Some("Alice"));
        assert_eq!(meta.claimed_by_id.as_deref(), Some("u_1"));
        assert_eq!(meta.created.as_deref(), Some("2026-10-21"), "the other time fields still collapse");
        // 缺席讀作沒有。
        let unkeyed = ChangeMeta::from_text(Some("claimed_at: 2026-10-23\nclaimed_by: Alice\n")).expect("meta parses");
        assert_eq!(unkeyed.claimed_by_id, None);
        assert_eq!(unkeyed.claimed_at.as_deref(), Some("2026-10-23"), "a plain date stays a plain date");
        // from_fields 走同一道收斂：claimed_at 也不截。
        let built = ChangeMeta::from_fields(|m| m.claimed_at = Some("2026-10-23T10:00:00+00:00".into()));
        assert_eq!(built.claimed_at.as_deref(), Some("2026-10-23T10:00:00+00:00"));
    }

    #[test]
    fn meta_reads_the_creator_identifier_and_the_ready_time() {
        // change-and-discussion-list-fields D4、D5：ready_at 寫的是時戳、讀成日期部分；
        // created_by_id 原樣；兩者缺席讀作沒有。
        let text = "schema: spec-driven\ncreated: 2026-11-24T17:03:18+08:00\ncreated_by: Ann\ncreated_by_id: u_1\nready_at: 2026-11-25T09:00:00+08:00\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        assert_eq!(meta.created_by_id.as_deref(), Some("u_1"));
        assert_eq!(meta.ready_at.as_deref(), Some("2026-11-25"));
        assert_eq!(meta.created_by.as_deref(), Some("Ann"), "the other fields read as before");
        assert_eq!(meta.created.as_deref(), Some("2026-11-24"));
        let plain = ChangeMeta::from_text(Some("ready_at: 2026-11-25\n")).expect("meta parses");
        assert_eq!(plain.ready_at.as_deref(), Some("2026-11-25"), "a plain date stays a plain date");
        let bare = ChangeMeta::from_text(Some("schema: spec-driven\ncreated_by: Ann\n")).expect("meta parses");
        assert_eq!((bare.created_by_id, bare.ready_at), (None, None));
        // The values `yaml_scalar` writes read back as they were.
        for id in ["auth0|abc:123", "say \"hi\"", "12345"] {
            let text = format!("created_by_id: {}\n", crate::util::yaml_scalar(id));
            let meta = ChangeMeta::from_text(Some(&text)).expect("meta parses");
            assert_eq!(meta.created_by_id.as_deref(), Some(id), "{text}");
        }
    }

    #[test]
    fn collapsing_an_already_collapsed_meta_changes_nothing() {
        // 收斂是冪等的：日期部分再收斂一次仍是同一個日期。
        let text = "created: 2026-10-21T14:05:00+08:00\nstarted_at: someday\nreviewed_at: 2026-10-24\n";
        let mut meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        let once = format!("{meta:?}");
        meta.collapse_time_fields();
        assert_eq!(format!("{meta:?}"), once);
    }

    #[test]
    fn duplicate_archived_at_lines_do_not_break_the_meta() {
        // `archived_at` 不是 ChangeMeta 的欄位：舊版在殘留的 archived_at 之後再追加
        // 一行時，整份 meta 照常解析，不會因重複鍵讀成預設值。
        let text = "schema: spec-driven\ncreated: 2026-10-21T14:05:00+08:00\narchived_at: 2026-10-21T16:00:00+08:00\narchived_at: 2026-10-22\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("duplicate archived_at must not fail the parse");
        assert_eq!(meta.created.as_deref(), Some("2026-10-21"));
    }

    #[test]
    fn meta_keeps_plain_dates_and_unrecognised_time_values_verbatim() {
        // 純日期與既不是日期也不是時戳的值原樣保留（現行行為）。
        let meta = ChangeMeta::from_text(Some("created: 2026-07-29\nstarted_at: someday\n"))
            .expect("meta parses");
        assert_eq!(meta.created.as_deref(), Some("2026-07-29"));
        assert_eq!(meta.started_at.as_deref(), Some("someday"));
        let meta = ChangeMeta::from_text(Some("created: someday\n")).expect("meta parses");
        assert_eq!(meta.created.as_deref(), Some("someday"));
        // 偏移量超出範圍、少了秒的寫法都不是 RFC 3339——原樣保留，不截成日期。
        for odd in ["2026-10-21T14:05:00+25:00", "2026-10-21T14:05+08:00"] {
            let meta = ChangeMeta::from_text(Some(&format!("created: {odd}\n"))).expect("meta parses");
            assert_eq!(meta.created.as_deref(), Some(odd));
        }
    }

    #[test]
    fn from_fields_collapses_time_fields_like_from_text() {
        // SDK store bridge 與 remote drift 由已結構化的欄位組 ChangeMeta、不經
        // from_text——from_fields 收尾時跑同一道收斂，輸出點拿到的一樣是日期部分。
        let meta = ChangeMeta::from_fields(|m| {
            m.created = Some("2026-10-21T14:05:00+08:00".into());
            m.started_at = Some("2026-10-22T09:00:00+08:00".into());
            m.claimed_at = Some("someday".into());
        });
        assert_eq!(meta.created.as_deref(), Some("2026-10-21"));
        assert_eq!(meta.started_at.as_deref(), Some("2026-10-22"));
        assert_eq!(meta.claimed_at.as_deref(), Some("someday"));
    }

    #[test]
    fn meta_parses_station_rounds_as_non_negative_integers() {
        let meta = ChangeMeta::from_text(Some("reviewed_rounds: 3\nverified_rounds: 0\n"))
            .expect("meta parses");
        assert_eq!(meta.reviewed_rounds, Some(3));
        assert_eq!(meta.verified_rounds, Some(0));
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\n")).expect("meta parses");
        assert!(meta.reviewed_rounds.is_none() && meta.verified_rounds.is_none());
    }

    #[test]
    fn meta_with_non_integer_station_rounds_fails_closed() {
        // spec「原有輪數不是整數時拒絕」：輪數欄位不是非負整數 → metadata 無法解析。
        for bad in [
            "reviewed_rounds: many\n",
            "verified_rounds: -1\n",
            "reviewed_rounds: 2.5\n",
            "reviewed_rounds: \"3\"\n",
            "verified_rounds: 18446744073709551616\n",
        ] {
            ChangeMeta::from_text(Some(bad)).expect_err(&format!("{bad:?} must fail closed"));
        }
    }

    // --- 章記下的事實（stamp-recorded-facts）：帶時間的蓋章時間、殘留數、已不在的檔 ---

    #[test]
    fn a_timed_stamp_reads_as_its_date_and_keeps_the_original_time() {
        let text = "reviewed_at: 2026-11-30T10:15:00+08:00\nverified_at: 2026-12-01\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        let review = meta.stamp(&crate::station::REVIEW);
        assert_eq!(review.at, Some("2026-11-30"));
        assert_eq!(review.at_time, Some("2026-11-30T10:15:00+08:00"));
        // 只有日期時沒有原樣。
        let verify = meta.stamp(&crate::station::VERIFY);
        assert_eq!((verify.at, verify.at_time), (Some("2026-12-01"), None));
        // from_fields 走同一道收斂。
        let built = ChangeMeta::from_fields(|m| m.verified_at = Some("2026-12-01T08:00:00+00:00".into()));
        let verify = built.stamp(&crate::station::VERIFY);
        assert_eq!((verify.at, verify.at_time), (Some("2026-12-01"), Some("2026-12-01T08:00:00+00:00")));
    }

    #[test]
    fn the_outstanding_count_and_the_missing_list_read_per_station() {
        let text = "reviewed_outstanding: 2\nreviewed_missing:\n  - src/old.rs\n  - src/z.rs\nverified_outstanding: 0\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        let review = meta.stamp(&crate::station::REVIEW);
        assert_eq!(review.outstanding, Some(2));
        assert_eq!(review.missing, ["src/old.rs", "src/z.rs"]);
        let verify = meta.stamp(&crate::station::VERIFY);
        assert_eq!(verify.outstanding, Some(0));
        assert!(verify.missing.is_empty(), "an absent list reads as empty");
        let bare = ChangeMeta::from_text(Some("schema: spec-driven\n")).expect("meta parses");
        assert_eq!(bare.stamp(&crate::station::REVIEW).outstanding, None);
    }

    #[test]
    fn meta_with_a_non_integer_outstanding_count_fails_closed() {
        // spec「原有的 reviewed_outstanding 不是非負整數時，metadata 視為無法解析」。
        for bad in [
            "reviewed_outstanding: many\n",
            "verified_outstanding: -1\n",
            "reviewed_outstanding: 2.5\n",
            "reviewed_outstanding: \"3\"\n",
        ] {
            ChangeMeta::from_text(Some(bad)).expect_err(&format!("{bad:?} must fail closed"));
        }
    }

    #[test]
    fn meta_with_started_fields_parses_all_three_stations() {
        let text = "schema: spec-driven\ncreated: 2026-07-01\nstarted_at: 2026-07-03\nstarted_by: Worker <w@example.com>\nstarted_with: claude\n";
        let meta = ChangeMeta::from_text(Some(text)).expect("meta parses");
        assert_eq!(meta.started_at.as_deref(), Some("2026-07-03"));
        assert_eq!(meta.started_by.as_deref(), Some("Worker <w@example.com>"));
        assert_eq!(meta.started_with.as_deref(), Some("claude"));
    }

    // --- anchors：站別章欄位的對映單源（lifecycle-station-anchors design D1）---

    const REVIEWED_ONLY: &str = "schema: spec-driven\nreviewed_at: 2026-08-01\nreviewed_tasks_total: 5\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: dead\n";
    const BOTH_STAMPED: &str = "schema: spec-driven\nreviewed_at: 2026-08-01\nreviewed_tasks_total: 5\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: dead\nverified_at: 2026-08-02\nverified_tasks_total: 6\nverified_scope:\n  - path: crates/b/src/util.rs\n    hash: beef\n";

    #[test]
    fn anchors_reads_the_review_stamp_only_for_the_review_station() {
        // 只帶 reviewed_* 的 meta：審查站取到三欄，驗證站三欄皆空（缺席讀作未蓋章）。
        let meta = ChangeMeta::from_text(Some(REVIEWED_ONLY)).expect("meta parses");
        let review = meta.anchors(&crate::station::REVIEW);
        assert_eq!(review.stamped_at, Some("2026-08-01"));
        assert_eq!(review.tasks_total, Some(5));
        assert_eq!(review.scope.len(), 1);
        assert_eq!(review.scope[0].path, "crates/a/src/lib.rs");
        assert_eq!(review.scope[0].hash, "dead");
        assert!(crate::station::is_stamped(review), "review stamp is complete");
        let verify = meta.anchors(&crate::station::VERIFY);
        assert_eq!(verify.stamped_at, None);
        assert_eq!(verify.tasks_total, None);
        assert!(verify.scope.is_empty());
        assert!(!crate::station::is_stamped(verify), "no verify stamp to read");
    }

    #[test]
    fn anchors_keeps_the_two_stamps_apart_when_both_are_present() {
        // 兩站都帶章：各取各的欄位，互不遮蔽。
        let meta = ChangeMeta::from_text(Some(BOTH_STAMPED)).expect("meta parses");
        let review = meta.anchors(&crate::station::REVIEW);
        assert_eq!(review.stamped_at, Some("2026-08-01"));
        assert_eq!(review.tasks_total, Some(5));
        assert_eq!(review.scope[0].path, "crates/a/src/lib.rs");
        assert_eq!(review.scope[0].hash, "dead");
        let verify = meta.anchors(&crate::station::VERIFY);
        assert_eq!(verify.stamped_at, Some("2026-08-02"));
        assert_eq!(verify.tasks_total, Some(6));
        assert_eq!(verify.scope[0].path, "crates/b/src/util.rs");
        assert_eq!(verify.scope[0].hash, "beef");
        assert!(crate::station::is_stamped(review));
        assert!(crate::station::is_stamped(verify));
    }

    // --- from_discussion 累積器讀取（design D1；M↔N 關係）---

    #[test]
    fn from_discussions_absent_yields_empty() {
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\ncreated: 2026-07-01\n")).expect("meta parses");
        assert!(meta.from_discussions().is_empty());
    }

    #[test]
    fn from_discussions_single_value() {
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\nfrom_discussion: alpha-search\n")).expect("meta parses");
        assert_eq!(meta.from_discussions(), vec!["alpha-search".to_string()]);
    }

    #[test]
    fn from_discussions_comma_accumulated_values() {
        // 逗號清單依 meta 順序切分、項目前後空白修剪（沿 promoted_to 同款）。
        let meta = ChangeMeta::from_text(Some(
            "schema: spec-driven\nfrom_discussion: alpha-search, beta-cache\n",
        )).expect("meta parses");
        assert_eq!(
            meta.from_discussions(),
            vec!["alpha-search".to_string(), "beta-cache".to_string()]
        );
    }

    // --- restale_from 讀取（design D3/D6；spec change-lifecycle）---

    #[test]
    fn restale_from_absent_yields_empty() {
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\ncreated: 2026-07-01\n")).expect("meta parses");
        assert!(meta.restale_from().is_empty());
    }

    #[test]
    fn restale_from_single_value() {
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\nrestale_from: alpha-search\n")).expect("meta parses");
        assert_eq!(meta.restale_from(), vec!["alpha-search".to_string()]);
    }

    #[test]
    fn restale_from_comma_accumulated_values() {
        // spec change-lifecycle Example：逗號多值 trim 後分割。
        let meta = ChangeMeta::from_text(Some(
            "schema: spec-driven\nrestale_from: alpha-search, beta-cache\n",
        )).expect("meta parses");
        assert_eq!(
            meta.restale_from(),
            vec!["alpha-search".to_string(), "beta-cache".to_string()]
        );
    }

    // --- depends_on 讀取（change-plan design D2；spec change-lifecycle
    //     「meta 新欄位向後相容」）---

    #[test]
    fn depends_on_absent_yields_empty() {
        // 缺席讀作無依賴：舊 meta 檔照常解析，讀取器回空清單。
        let meta = ChangeMeta::from_text(Some("schema: spec-driven\ncreated: 2026-07-01\n")).expect("meta parses");
        assert!(meta.depends_on().is_empty());
    }

    #[test]
    fn depends_on_comma_accumulated_values() {
        // 與 restale_from 同形：逗號切分、trim、去空。
        let meta = ChangeMeta::from_text(Some(
            "schema: spec-driven\ndepends_on: a, b\n",
        )).expect("meta parses");
        assert_eq!(meta.depends_on(), vec!["a".to_string(), "b".to_string()]);
    }

    // --- stage 三態（change-plan design D7；與桌面 core 的 change_stage 同規則）---

    #[test]
    fn stage_is_ready_when_every_task_is_checked() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\n");
        store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n");
        let change = store.find_change("demo").unwrap();
        assert_eq!(super::stage(&store, &change), super::Stage::Ready);
        assert_eq!(super::Stage::Ready.as_str(), "ready");
    }

    #[test]
    fn stage_is_in_progress_on_a_started_stamp_or_any_checked_task() {
        // 開工章：任務全未勾仍算進行中。
        let stamped = TestStore::with_meta("demo", "schema: spec-driven\nstarted_at: 2026-07-03\n");
        stamped.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n- [ ] 1.2 b\n");
        let change = stamped.find_change("demo").unwrap();
        assert_eq!(super::stage(&stamped, &change), super::Stage::InProgress);
        // 無章但有已勾任務（繞過動詞手改 tasks.md）：同樣進行中。
        let checked = TestStore::with_meta("demo", "schema: spec-driven\n");
        checked.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [ ] 1.2 b\n");
        let change = checked.find_change("demo").unwrap();
        assert_eq!(super::stage(&checked, &change), super::Stage::InProgress);
        assert_eq!(super::Stage::InProgress.as_str(), "in-progress");
    }

    #[test]
    fn stage_is_proposed_without_a_stamp_or_checked_tasks() {
        // 零任務（無 tasks.md）與全未勾都算提案中——零任務不算已就緒。
        let empty = TestStore::with_meta("demo", "schema: spec-driven\n");
        let change = empty.find_change("demo").unwrap();
        assert_eq!(super::stage(&empty, &change), super::Stage::Proposed);
        let unchecked = TestStore::with_meta("demo", "schema: spec-driven\n");
        unchecked.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
        let change = unchecked.find_change("demo").unwrap();
        assert_eq!(super::stage(&unchecked, &change), super::Stage::Proposed);
        assert_eq!(super::Stage::Proposed.as_str(), "proposed");
    }

    #[test]
    fn stage_of_follows_the_task_counts_and_the_started_stamp() {
        // spec verb-contract「清單的詳細輸出與 show 帶說明、階段與時間」Example
        // 「階段與任務數、開工標記的對應」，一列一個案例。
        use super::Stage::{InProgress, Proposed, Ready};
        for (complete, total, started, stage) in [
            (0, 3, false, Proposed),
            (0, 3, true, InProgress),
            (1, 3, false, InProgress),
            (3, 3, false, Ready),
            (0, 0, false, Proposed),
        ] {
            assert_eq!(super::stage_of(complete, total, started), stage, "{complete}/{total}, started {started}");
        }
    }

    #[test]
    fn the_ready_date_shows_only_while_every_task_is_checked() {
        let ready_at = Some("2026-11-25");
        assert_eq!(super::shown_ready_at(ready_at, 3, 3).as_deref(), Some("2026-11-25"));
        assert_eq!(super::shown_ready_at(ready_at, 4, 3).as_deref(), Some("2026-11-25"), "not fewer than the total");
        assert_eq!(super::shown_ready_at(ready_at, 2, 3), None, "a task unchecked after the record");
        assert_eq!(super::shown_ready_at(ready_at, 0, 0), None, "no task at all");
        assert_eq!(super::shown_ready_at(None, 3, 3), None, "nothing recorded");
    }

    #[test]
    fn progress_is_the_stage_and_the_shown_ready_date_together() {
        let ready = super::Progress::of(None, Some("2026-11-25"), 3, 3);
        assert_eq!(ready, super::Progress { stage: super::Stage::Ready, ready_at: Some("2026-11-25".into()) });
        let reopened = super::Progress::of(Some("2026-11-24"), Some("2026-11-25"), 2, 3);
        assert_eq!(reopened, super::Progress { stage: super::Stage::InProgress, ready_at: None });
    }

    #[test]
    fn stage_parse_is_the_inverse_of_as_str() {
        // 反查與 as_str 同一張表（add-change-plan-remote：remote 的 plan 回應轉回引擎型別）；
        // 大小寫不同或未知值一律 None，由呼叫端決定怎麼報錯。
        for stage in [super::Stage::Ready, super::Stage::InProgress, super::Stage::Proposed] {
            assert_eq!(super::Stage::parse(stage.as_str()), Some(stage));
        }
        assert_eq!(super::Stage::parse("Ready"), None);
        assert_eq!(super::Stage::parse("archived"), None);
    }

    // --- Purpose 合格判準（design D1；spec spec-validation
    //     「Purpose 合格判準單一定義」）---

    use super::{purpose_content, purpose_defect, PurposeDefect, MIN_PURPOSE_LENGTH};

    /// 一份帶指定 Purpose 內容的 delta 文字（後接一個操作區段，證明判準只看
    /// Purpose 區段、不被其後標題干擾）。
    fn delta_with_purpose(purpose: &str) -> String {
        format!("## Purpose\n\n{purpose}\n\n## ADDED Requirements\n\n### Requirement: R\n\nIt SHALL work.\n")
    }

    #[test]
    fn qualified_purpose_has_no_defect() {
        let text = delta_with_purpose(
            "本 capability 管理權杖的輪替與撤銷，涵蓋簽發、驗證與失效三段生命週期的可觀察行為，以及逾期權杖的清理時機。",
        );
        assert!(purpose_defect(&text).is_none(), "合格 Purpose 不得回報缺陷");
        assert!(
            purpose_content(&text).is_some_and(|p| p.starts_with("本 capability")),
            "區段內容以 trim 後原文回傳，且不吞入其後的操作標題"
        );
    }

    #[test]
    fn missing_purpose_section_is_a_defect() {
        let text = "## ADDED Requirements\n\n### Requirement: R\n\nIt SHALL work.\n";
        assert!(matches!(purpose_defect(text), Some(PurposeDefect::Missing)));
        assert!(purpose_content(text).is_none());
    }

    #[test]
    fn empty_purpose_section_is_a_defect() {
        // 區段在、內容空（只有空白行）＝與缺席同級：判準不接受空段。
        let text = "## Purpose\n\n   \n\n## ADDED Requirements\n\n### Requirement: R\n\nIt SHALL work.\n";
        assert!(matches!(purpose_defect(text), Some(PurposeDefect::Missing)));
        assert!(purpose_content(text).is_none());
    }

    #[test]
    fn purpose_one_char_below_the_threshold_is_too_short() {
        let text = delta_with_purpose(&"a".repeat(MIN_PURPOSE_LENGTH - 1));
        assert!(matches!(
            purpose_defect(&text),
            Some(PurposeDefect::TooShort(n)) if n == MIN_PURPOSE_LENGTH - 1
        ));
    }

    #[test]
    fn fifty_chinese_characters_qualify() {
        // spec Scenario「中文內容以字元計長」：50 個中文字元恰達門檻，
        // 不因 UTF-8 多位元組被計為超過或不足。
        let purpose = "字".repeat(MIN_PURPOSE_LENGTH);
        assert!(purpose.len() > MIN_PURPOSE_LENGTH, "前提：中文的 bytes 數遠大於字元數");
        assert!(
            purpose_defect(&delta_with_purpose(&purpose)).is_none(),
            "50 個中文字元達標"
        );
        let one_short = "字".repeat(MIN_PURPOSE_LENGTH - 1);
        assert!(matches!(
            purpose_defect(&delta_with_purpose(&one_short)),
            Some(PurposeDefect::TooShort(n)) if n == MIN_PURPOSE_LENGTH - 1
        ));
    }
}
