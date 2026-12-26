//! 品質站的共通生命週期（design D1）：工單骨架產生／驗證／解析、structured
//! phase／patch、蓋章原子寫入、指紋計算、失效純函式與 archive 守門檢查。
//!
//! 站別差異收斂為一組常數（[`Station`]）：工單檔名、meta 欄位前綴、標題詞、
//! 訊息用的站別名詞，以及「add-round 是否要求任務全完成」的刻意不對稱。
//! 兩個站就是兩組常數（[`REVIEW`]／[`VERIFY`]）——守門與失效規則永遠同一份
//! 實作，呼叫端直接帶站別常數呼叫本模組的函式，沒有站別門面。
//!
//! 工單本身是 sidecar：不註冊進 workflow schema，僅由動詞經 `&dyn Store` 讀寫
//! （與 discuss 動詞同型）——本地隨 git、remote 走 store 文件管道。

use crate::config::{ReviewBaseline, ReviewConfig};
use crate::keylines::KeyLines;
use crate::model::{ChangeMeta, ReviewedScopeEntry};
use crate::store::Store;
use anyhow::{anyhow, bail, Result};

/// 站別識別（lifecycle-station-anchors D1）：[`crate::model::ChangeMeta::anchors`]
/// 對它窮舉 match 選章欄位——第三站來時漏補臂是編譯錯誤，不是靜默讀到空章。
/// （CLI 的 snapshot namespace `StationNs` 是另一層。）
///
/// 命令參數與事件也用它指站：序列化成站別的 [`Station::noun`]（`review`／`verify`），
/// 線上的字串由 [`StationId::parse`] 讀回來。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StationId {
    Review,
    Verify,
}

impl StationId {
    /// 這一站的常數組。
    pub fn station(self) -> &'static Station {
        match self {
            StationId::Review => &REVIEW,
            StationId::Verify => &VERIFY,
        }
    }

    /// 站別家族名（`review`／`verify`）指的站；不認得時沒有。
    pub fn parse(noun: &str) -> Option<StationId> {
        [StationId::Review, StationId::Verify].into_iter().find(|id| id.station().noun == noun)
    }
}

impl serde::Serialize for StationId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.station().noun)
    }
}

/// 一個品質站的站別常數組。新增站別＝新增一組常數（[`REVIEW`]／[`VERIFY`]
/// 之外再加一組）、[`StationId`] 加一值，不建 trait。
#[derive(Debug)]
pub struct Station {
    /// 站別識別——章欄位對映的 match 鍵。
    pub id: StationId,
    /// 工單文件（change 目錄下的相對路徑），如 `review.md`。
    pub doc: &'static str,
    /// meta 欄位前綴，如 `reviewed`——同時是訊息中的過去分詞（files reviewed）。
    pub meta_prefix: &'static str,
    /// 工單首行標題詞，如 `Review`。
    pub title: &'static str,
    /// 訊息與 CLI 家族名，如 `review`。
    pub noun: &'static str,
    /// 站別檢查活動的名詞片語，如 `review`／`verification`——[`noun`] 是 CLI 詞，
    /// 這個是散文詞（「finish the verification」而非「finish the verify」）。
    pub noun_phrase: &'static str,
    /// 「修正後重跑本站」的祈使詞，如 `re-review`。
    pub recheck: &'static str,
    /// 刻意不對稱（design D3）：`add-round` 是否要求任務全數完成。驗證工單語意
    /// 限定為成品驗證（verify 檢查可中途跑，盤點輪不得落工單）；審查站無此守門。
    pub round_requires_tasks_complete: bool,
}

/// 審查站工單文件（change 目錄下的相對路徑）。
pub const REVIEW_DOC: &str = "review.md";

/// 驗證站工單文件（change 目錄下的相對路徑）。
pub const VERIFY_DOC: &str = "verify.md";

/// 審查站的站別常數組。`round_requires_tasks_complete` 為 false 是刻意的：
/// 審查技能的執行起點即自檢任務完成度，不存在中途跑情境，守門留在技能層。
pub const REVIEW: Station = Station {
    id: StationId::Review,
    doc: REVIEW_DOC,
    meta_prefix: "reviewed",
    title: "Review",
    noun: "review",
    noun_phrase: "review",
    recheck: "re-review",
    round_requires_tasks_complete: false,
};

/// 驗證站的站別常數組。`round_requires_tasks_complete` 為 true 是
/// verify-station-parity design D3 的刻意不對稱：盤點輪誤落工單會讓「未結工單」
/// 失去語意、還會誤觸 archive 守門。
pub const VERIFY: Station = Station {
    id: StationId::Verify,
    doc: VERIFY_DOC,
    meta_prefix: "verified",
    title: "Verify",
    noun: "verify",
    noun_phrase: "verification",
    recheck: "re-verify",
    round_requires_tasks_complete: true,
};

impl Station {
    /// 一枚章的九個欄位：`<prefix>_at`、`_by`、`_with`、`_tasks_total`、`_scope`、
    /// `_commit`、`_outstanding`、`_missing`、`_carried_at`——清章就是清這一組。回合數
    /// （[`Station::rounds_key`]）不在內：它是流程成本，清章時保留。
    pub fn stamp_keys(&self) -> [String; 9] {
        ["at", "by", "with", "tasks_total", "scope", "commit", "outstanding", "missing", "carried_at"]
            .map(|field| self.key(field))
    }

    /// 這一站的一個欄位 `<prefix>_<field>`。
    fn key(&self, field: &str) -> String {
        format!("{}_{field}", self.meta_prefix)
    }

    /// 回合數欄位 `<prefix>_rounds`。
    pub fn rounds_key(&self) -> String {
        self.key("rounds")
    }
}

/// 工單 findings 行的分級。token 即工單文法與 CLI `--json` 的對外契約
/// （spec「審查工單的建立與追加」：severity ∈ CRITICAL／WARNING／SUGGESTION）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Critical,
    Warning,
    Suggestion,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Critical => "CRITICAL",
            Severity::Warning => "WARNING",
            Severity::Suggestion => "SUGGESTION",
        }
    }

    pub fn parse(s: &str) -> Option<Severity> {
        match s {
            "CRITICAL" => Some(Severity::Critical),
            "WARNING" => Some(Severity::Warning),
            "SUGGESTION" => Some(Severity::Suggestion),
            _ => None,
        }
    }
}

/// 一筆分級 finding（工單行 `- [severity] path — 描述`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub severity: Severity,
    pub path: String,
    pub text: String,
}

/// 結構化輪次的 phase token（spec「審查工單的建立與追加」：discovery|validation）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundPhase {
    Discovery,
    Validation,
}

impl RoundPhase {
    pub fn as_str(&self) -> &'static str {
        match self {
            RoundPhase::Discovery => "discovery",
            RoundPhase::Validation => "validation",
        }
    }

    pub fn parse(s: &str) -> Option<RoundPhase> {
        match s {
            "discovery" => Some(RoundPhase::Discovery),
            "validation" => Some(RoundPhase::Validation),
            _ => None,
        }
    }
}

/// 一輪檢查：`## Round N` 區段的解析結果。`phase`／`patch_hash` 為結構化輪次
/// 的 frozen patch identity；legacy 輪次兩欄皆 None。`rules` 是 discovery 輪記錄
/// 的套用規則（`**Rules**:`／`**Rule**:` 行），沒有記錄時為 None。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub index: usize,
    pub phase: Option<RoundPhase>,
    pub patch_hash: Option<String>,
    pub rules: Option<ReviewConfig>,
    pub scope: Vec<String>,
    pub findings: Vec<Finding>,
}

impl Round {
    /// 還沒解決的必修（CRITICAL／WARNING）發現數；標為 `(accepted)` 的也算。
    fn outstanding(&self) -> usize {
        self.findings.iter().filter(|f| f.severity != Severity::Suggestion).count()
    }

    /// 一輪的 JSON 形狀——CLI `<station> show --json` 的 `rounds` 項與桌面工單分頁
    /// 共用這一份（欄位集合與 null 語意是對外契約）：camelCase，legacy 輪的
    /// `phase`／`patchHash` 與沒有規則記錄的 `rules` 為明確 null。server 的
    /// `ReviewRoundDto` 是同形的型別化鏡射。
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "index": self.index,
            "phase": self.phase.map(|p| p.as_str()),
            "patchHash": self.patch_hash,
            "rules": self.rules,
            "scope": self.scope,
            "findings": self
                .findings
                .iter()
                .map(|f| serde_json::json!({
                    "severity": f.severity.as_str(),
                    "path": f.path,
                    "text": f.text,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

/// 解析後的工單。經 `add_round` 建立的工單至少含一輪。
#[derive(Debug, Clone)]
pub struct Ticket {
    pub rounds: Vec<Round>,
}

impl Ticket {
    /// 末輪——續輪 subagent 取待辦的入口（CLI `--json` 的 `lastRound`）。
    pub fn last_round(&self) -> &Round {
        self.rounds.last().expect("a ticket always carries at least one round")
    }
}

/// 動詞層可辨識的「查無」（change 或工單缺席）——server 端經 command
/// `classify` 映 404；CLI 人眼路徑只見訊息文字，行為不變。
#[derive(Debug)]
pub struct NotFound(pub String);

impl std::fmt::Display for NotFound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NotFound {}

/// 凍結度：章的雙錨判定結果（design D3——[`StationStatus::freshness`] 算出，桌面的本機
/// 與 remote 清單都用它，CLI 不輸出）。Unknown＝沒有完整的章（缺席讀作未蓋章）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    Stale,
    Unknown,
}

/// 讀檔閉包本體：repo-root 相對路徑 → 檔案原始位元組；回 None＝缺檔或 I/O
/// 失敗（UTF-8 分流收在指紋入口，讀取器不預判文字性）。指紋與失效判定的
/// 全部簽名共用這一個別名——下次再換讀取形不必改遍每個簽名。
pub type ScopeReadFn<'a> = dyn Fn(&str) -> Option<Vec<u8>> + 'a;

/// 內容錨的讀取器：None 代表沒有工作樹可讀（remote 封存通道），內容錨因此
/// 不判定。
pub type ScopeReader<'a> = Option<&'a ScopeReadFn<'a>>;

/// 章失效的原因——封存守門的拒絕訊息素材（design D5）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaleReason {
    /// 任務錨破：總數已非蓋章時的數，或仍有寫碼任務未完成。
    TaskAnchor { stamped_total: usize, total: usize, code_complete: usize, code_total: usize },
    /// 內容錨破：這個 scope 檔的現值指紋不符（含檔案已不存在）。
    ContentAnchor { path: String },
}

/// 章的雙錨原料（自站別 meta 欄位取出後交給共用判定）。預設值是「沒有章」。
#[derive(Clone, Copy, Default)]
pub struct StampAnchors<'a> {
    pub stamped_at: Option<&'a str>,
    pub tasks_total: Option<usize>,
    pub scope: &'a [ReviewedScopeEntry],
}

/// 一枚章在 meta 裡的全部欄位（[`ChangeMeta::stamp`] 依站別取出）。「這個站的章住在哪些
/// 欄位」只有那一份對映；判定只看其中三個錨（[`Stamp::anchors`]），其餘是回報用的事實。
#[derive(Clone, Copy)]
pub struct Stamp<'a> {
    pub at: Option<&'a str>,
    pub by: Option<&'a str>,
    pub with: Option<&'a str>,
    pub tasks_total: Option<usize>,
    pub rounds: Option<u64>,
    /// 蓋章時呼叫端回報的 commit。引擎只存不查，判定不看它。
    pub commit: Option<&'a str>,
    pub scope: &'a [ReviewedScopeEntry],
    /// `at` 收斂成日期之前的原樣：metadata 寫的是帶時間的時戳時才有。
    pub at_time: Option<&'a str>,
    /// 蓋章時最後一輪殘留的必修發現數；這個記錄之前蓋的章沒有。
    pub outstanding: Option<u64>,
    /// 蓋章時已不在的檔。判定不看它。
    pub missing: &'a [String],
    /// 這枚章在合併時沿用的時間（[`carry`]）；沒有沿用過就沒有。判定不看它。
    pub carried_at: Option<&'a str>,
}

impl<'a> Stamp<'a> {
    /// 章的雙錨原料：凍結判定與「是否已蓋章」只看這三個欄位。
    pub fn anchors(&self) -> StampAnchors<'a> {
        StampAnchors { stamped_at: self.at, tasks_total: self.tasks_total, scope: self.scope }
    }
}

/// 已封存變更一個品質站的結局（封存即定格，不重算凍結度）。順序與 [`status`] 相同：
/// 工單先於章——蓋章後重開的工單取代了舊章，帶著它封存就是未通過。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchivedOutcome {
    /// 沒有章，也沒有帶著工單封存。
    None,
    /// 封存時有章，沒有工單。
    Stamped,
    /// 帶著未結的工單封存。
    NotPassed,
}

impl ArchivedOutcome {
    /// `ticket_archived`：封存的文件集裡有這一站的工單；`stamped`：封存的 meta 有章。
    pub fn of(ticket_archived: bool, stamped: bool) -> Self {
        match (ticket_archived, stamped) {
            (true, _) => ArchivedOutcome::NotPassed,
            (false, true) => ArchivedOutcome::Stamped,
            (false, false) => ArchivedOutcome::None,
        }
    }

    /// 對外的字串（`list --archived --json` 與線上已封存清單的 `reviewOutcome`／`verifyOutcome`）。
    pub fn as_str(&self) -> &'static str {
        match self {
            ArchivedOutcome::None => "none",
            ArchivedOutcome::Stamped => "stamped",
            ArchivedOutcome::NotPassed => "notPassed",
        }
    }
}

/// 序列化成 [`ArchivedOutcome::as_str`] 的字串，對外的名稱只有那一處。
impl serde::Serialize for ArchivedOutcome {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// 一個品質站在一個變更上走到哪裡（station-status-and-landing D1）。「蓋章後內容有沒有
/// 變」不在這裡：那要讀工作樹，由有工作樹的一端拿 [`StationStatus`] 的任務數與 scope 自己判。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationProgress {
    /// 沒有工單，也沒有完整的章。
    None,
    /// 有未結的工單。
    InProgress,
    /// 沒有工單，meta 有完整的章。
    Stamped,
    /// 帶著未結的工單封存（[`ArchivedOutcome::NotPassed`]）。只有已封存的變更有這個值。
    NotPassed,
}

impl StationProgress {
    /// 對外的字串（`show --json` 與線上回應的 `state`）。
    pub fn as_str(&self) -> &'static str {
        match self {
            StationProgress::None => "none",
            StationProgress::InProgress => "inProgress",
            StationProgress::Stamped => "stamped",
            StationProgress::NotPassed => ArchivedOutcome::NotPassed.as_str(),
        }
    }
}

/// 一個品質站的狀態與章的內容。章的欄位只在 [`StationProgress::Stamped`] 時有值；
/// `rounds` 例外，進行中時是工單目前的輪數（工單解析不了時沒有）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationStatus {
    pub progress: StationProgress,
    pub stamped_at: Option<String>,
    pub stamped_by: Option<String>,
    pub stamped_with: Option<String>,
    /// 已蓋章：歷次蓋章累加的回合數（metadata 的 `*_rounds`）；進行中：工單目前的輪數。
    pub rounds: Option<u64>,
    pub tasks_total: Option<usize>,
    pub commit: Option<String>,
    /// 蓋章時每個檔案的路徑與內容指紋。清單與 `show --json` 不帶它，`show --json --detail` 才帶。
    pub scope: Vec<ReviewedScopeEntry>,
    /// 蓋章時最後一輪殘留的必修發現數；大於 0 代表章是帶 `--accept` 蓋的。舊章沒有。
    pub outstanding: Option<u64>,
    /// metadata 記下的蓋章時間原樣（RFC 3339）；只記了日期時沒有。
    pub stamped_at_time: Option<String>,
    /// 蓋章時已不在的檔。和 `scope` 同一條規則：只有 `show --json --detail` 帶它。
    pub missing: Vec<String>,
    /// 這枚章在合併時沿用的時間（[`carry`]），metadata 的原樣；沒有沿用過就沒有。
    pub carried_at: Option<String>,
}

impl StationStatus {
    /// 未開始：沒有任何章的欄位。
    pub fn none() -> StationStatus {
        StationStatus {
            progress: StationProgress::None,
            stamped_at: None,
            stamped_by: None,
            stamped_with: None,
            rounds: None,
            tasks_total: None,
            commit: None,
            scope: Vec::new(),
            outstanding: None,
            stamped_at_time: None,
            missing: Vec::new(),
            carried_at: None,
        }
    }

    /// 章的凍結度（design D3、D4）：任務錨＝當前全任務總數仍等於蓋章時總數，且寫碼任務
    /// 全完成——`[M]` 手測任務的勾選狀態不影響章（章＝驗證過，手測是封存的事）；內容錨＝
    /// 全部 scope 檔的現值指紋相符（缺檔即不符）。任一錨破 → Stale；全符 → Fresh；沒有
    /// 章（未開始或進行中）→ Unknown。`read_file` 為 None 時只判任務錨：沒有工作樹可讀
    /// 的一端（remote 清單）無從判定內容錨。本機與 remote 的桌面清單共用這一份。
    pub fn freshness(&self, counts: &crate::tasks::Counts, read_file: ScopeReader<'_>) -> Freshness {
        if self.progress != StationProgress::Stamped {
            return Freshness::Unknown;
        }
        match stale_reason(self.anchors(), counts, read_file) {
            Some(_) => Freshness::Stale,
            None => Freshness::Fresh,
        }
    }

    /// 這個狀態裡的章給判定用的錨。
    pub fn anchors(&self) -> StampAnchors<'_> {
        StampAnchors {
            stamped_at: self.stamped_at.as_deref(),
            tasks_total: self.tasks_total,
            scope: &self.scope,
        }
    }

    /// 這個關卡有沒有記錄：有未結的工單，或已經蓋章。沒有記錄的關卡在 `show --json`
    /// 與 `list --json --detail` 都不輸出，兩邊用這一個判斷。
    pub fn is_recorded(&self) -> bool {
        self.progress != StationProgress::None
    }

    /// `show --json` 的形狀：`state`，蓋章後另有 `stampedAt`、`rounds`、`tasksTotal` 與
    /// 有值才出現的 `stampedBy`、`stampedWith`、`commit`、`outstanding`、`stampedAtTime`、
    /// `carriedAt`。不含 scope 與 missing。
    pub fn to_json(&self) -> serde_json::Value {
        let mut json = serde_json::json!({ "state": self.progress.as_str() });
        if self.progress != StationProgress::Stamped {
            return json;
        }
        json["stampedAt"] = serde_json::json!(self.stamped_at);
        json["rounds"] = serde_json::json!(self.rounds);
        json["tasksTotal"] = serde_json::json!(self.tasks_total);
        for (key, value) in [
            ("stampedBy", &self.stamped_by),
            ("stampedWith", &self.stamped_with),
            ("commit", &self.commit),
            ("stampedAtTime", &self.stamped_at_time),
            ("carriedAt", &self.carried_at),
        ] {
            if let Some(value) = value {
                json[key] = serde_json::json!(value);
            }
        }
        if let Some(outstanding) = self.outstanding {
            json["outstanding"] = serde_json::json!(outstanding);
        }
        json
    }

    /// `list --json --detail` 的形狀：[`Self::to_json`] 在工單未結（進行中，或帶著它封存）
    /// 時再加 `rounds`（輪數已知時）。不含 scope。
    pub fn to_list_json(&self) -> serde_json::Value {
        let mut json = self.to_json();
        if let (StationProgress::InProgress | StationProgress::NotPassed, Some(rounds)) = (self.progress, self.rounds) {
            json["rounds"] = serde_json::json!(rounds);
        }
        json
    }

    /// `show --json --detail` 的形狀：[`Self::to_list_json`] 在已蓋章時再加 `scope`——每項
    /// `path` 與 `hash`，順序照 metadata，與線上格式的 `scope` 同名；沒有記下指紋時是空陣列——
    /// 以及至少一條時才出現的 `missing`。
    pub fn to_detail_json(&self) -> serde_json::Value {
        let mut json = self.to_list_json();
        if self.progress == StationProgress::Stamped {
            json["scope"] = serde_json::json!(self.scope);
            if !self.missing.is_empty() {
                json["missing"] = serde_json::json!(self.missing);
            }
        }
        json
    }
}

/// 一張未結的工單在關卡判定裡要的事：它有幾輪。工單解析不了時 `rounds` 是 None——
/// 關卡照樣是進行中，只是不報輪數。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenTicket {
    pub rounds: Option<u64>,
}

impl OpenTicket {
    /// 工單原文的輪數，用既有的工單解析函式數（[`parse_ticket`]）。
    pub fn of(st: &Station, text: &str) -> OpenTicket {
        OpenTicket { rounds: parse_ticket(st, text).ok().map(|ticket| ticket.rounds.len() as u64) }
    }
}

/// 關卡狀態的判定，`show --json` 與線上的清單、單筆回應共用這一份：工單存在 → 進行中
/// （帶工單的輪數）；否則 meta 有完整的章（[`is_stamped`]）→ 已蓋章；否則未開始。
/// `ticket` 由呼叫端給，沒有工單是 None：它手上多半已經讀了這個變更的文件。
pub fn status(st: &Station, meta: &ChangeMeta, ticket: Option<OpenTicket>) -> StationStatus {
    if let Some(ticket) = ticket {
        return StationStatus { progress: StationProgress::InProgress, rounds: ticket.rounds, ..StationStatus::none() };
    }
    let stamp = meta.stamp(st);
    if !is_stamped(stamp.anchors()) {
        return StationStatus::none();
    }
    StationStatus {
        progress: StationProgress::Stamped,
        stamped_at: stamp.at.map(str::to_string),
        stamped_by: stamp.by.map(str::to_string),
        stamped_with: stamp.with.map(str::to_string),
        // 加入輪數記錄之前蓋的章沒有這個欄位，讀作 0。
        rounds: Some(stamp.rounds.unwrap_or(0)),
        tasks_total: stamp.tasks_total,
        commit: stamp.commit.map(str::to_string),
        scope: stamp.scope.to_vec(),
        outstanding: stamp.outstanding,
        stamped_at_time: stamp.at_time.map(str::to_string),
        missing: stamp.missing.to_vec(),
        carried_at: stamp.carried_at.map(str::to_string),
    }
}

/// 一個變更在儲存裡記下的關卡狀態，`show --json` 與 `list --json --detail` 共用這一份。
/// 工單在就讀它數輪數；工單在、但讀不成文字時仍然是未結的工單（封存守門用同一個
/// 「在不在」判定），只是沒有輪數。metadata 損壞時回 None：損壞的文件讀成預設值，
/// 不能從它報出「未開始」。
pub fn recorded_status(st: &Station, store: &dyn Store, change: &crate::model::Change) -> Option<StationStatus> {
    change.meta_error.is_none().then(|| {
        let ticket = store
            .read_artifact(&change.name, st.doc)
            .map(|text| OpenTicket::of(st, &text))
            .or_else(|| store.artifact_exists(&change.name, st.doc).then_some(OpenTicket { rounds: None }));
        status(st, &change.meta, ticket)
    })
}

/// 已封存變更一個關卡的結局，已封存清單與 `show` 共用這一份判定：封存的文件集有沒有
/// 該關卡的工單（`ticket_archived`），以及 meta 有沒有完整的章。
pub fn archived_outcome(st: &Station, meta: &ChangeMeta, ticket_archived: bool) -> ArchivedOutcome {
    ArchivedOutcome::of(ticket_archived, is_stamped(meta.anchors(st)))
}

/// 已封存變更一個關卡的狀態，`show` 讀已封存的變更時用（封存即定格，不重算凍結度）。
/// 判定是已封存清單的結局（[`archived_outcome`]）：帶著工單封存 → 未通過（工單解析
/// 得成時帶輪數）；否則 meta 有章 → 已蓋章與章的全部欄位；否則未開始。
pub fn archived_status(st: &Station, store: &dyn Store, dated_name: &str, meta: &ChangeMeta) -> StationStatus {
    let ticket = store.read_archived_artifact(dated_name, st.doc);
    match archived_outcome(st, meta, ticket.is_some()) {
        ArchivedOutcome::NotPassed => StationStatus {
            progress: StationProgress::NotPassed,
            rounds: ticket.and_then(|text| OpenTicket::of(st, &text).rounds),
            ..StationStatus::none()
        },
        ArchivedOutcome::Stamped => status(st, meta, None),
        ArchivedOutcome::None => StationStatus::none(),
    }
}

/// 追加一輪（工單不存在則建立，自 Round 1 起算）。回傳本輪編號。
/// 內容須含非空的 `**Scope**:` 檔案清單；`- [` 開頭行須為合法 findings 行；
/// 既有輪次 append-only 不改寫（spec「審查／驗證工單的建立與追加」）。
pub fn add_round(st: &Station, store: &dyn Store, change: &str, content: &str) -> Result<usize> {
    crate::model::ensure_change_name(change)?;
    if !crate::model::change_exists(store, change) {
        bail!(NotFound(format!("change not found: {change}")));
    }
    // 寫入前先驗證（系統邊界：stdin 為外部輸入）——拒絕路徑零寫入。文法錯誤
    // 只在這裡標成呼叫端內容錯誤（invalid_argv）；同一文法解析既存工單時的
    // 壞檔仍是一般錯誤。
    let body = parse_round_body(st, content)
        .map_err(|e| crate::command::InvalidContent(e.to_string()))?;
    // 刻意不對稱（design D3）：驗證工單語意限定為成品驗證，中途盤點輪不落工單
    // ——誤落的盤點輪會讓「未結工單」失去語意，還會誤觸 archive 守門。
    if st.round_requires_tasks_complete {
        let counts = crate::tasks::counts_for(store, change);
        if !counts.code_done() {
            bail!(crate::command::Refusal(format!(
                "change '{change}' has {}/{} code tasks complete — a {} ticket \
                 records the finished work; mid-flight check-ins stay in the conversation",
                counts.code_complete, counts.code_total, st.noun
            )));
        }
    }
    // 追加前解析既有工單：壞檔 fail-closed，不得在其上疊寫。
    let existing = store.read_artifact(change, st.doc);
    let ticket = existing.as_deref().map(|t| parse_ticket(st, t)).transpose()?;
    // Sequence guard（spec「工單的建立與追加」）：工單首個結構化 round 是
    // discovery；已有結構化 round 後只能追加 validation；validation 必須有可
    // 驗收的既有輪次（legacy ticket 也算）。`**Phase**:` 與工單狀態不符同樣是
    // 呼叫端內容錯誤（invalid_argv）。
    match body.phase {
        Some(RoundPhase::Discovery)
            if ticket.as_ref().is_some_and(|t| t.rounds.iter().any(|r| r.phase.is_some())) =>
        {
            bail!(crate::command::InvalidContent(
                "the ticket already carries a structured round — subsequent structured \
                 rounds must be validation"
                    .into()
            ));
        }
        Some(RoundPhase::Validation) if ticket.is_none() => {
            bail!(crate::command::InvalidContent(
                "a validation round needs an existing ticket to validate — the first \
                 structured round is discovery"
                    .into()
            ));
        }
        _ => {}
    }
    let (mut text, next) = match existing {
        Some(existing) => {
            let next = ticket.expect("existing document parsed above").last_round().index + 1;
            (existing, next)
        }
        None => (format!("# {} — {change}\n", st.title), 1),
    };
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("\n## Round {next}\n\n{}\n", content.trim_end()));
    store.write_artifact(change, st.doc, &text)?;
    Ok(next)
}

/// 讀取並解析工單（spec「工單的讀取」）。無工單回錯誤。
pub fn show(st: &Station, store: &dyn Store, change: &str) -> Result<Ticket> {
    show_with_content(st, store, change).map(|(ticket, _)| ticket)
}

/// `show` 加帶工單原文：同一次讀取同時給出解析結果與文件文本，讓人眼路徑
/// （印原文）與 wire 回應（content 欄位）不必各自再讀一次同一份文件。
/// 原文恆為 `Some`——工單缺席在這裡就是錯誤，`Option` 只為呼叫端與 wire 的
/// 選填欄位同形。
pub fn show_with_content(
    st: &Station,
    store: &dyn Store,
    change: &str,
) -> Result<(Ticket, Option<String>)> {
    crate::model::ensure_change_name(change)?;
    if !crate::model::change_exists(store, change) {
        bail!(NotFound(format!("change not found: {change}")));
    }
    let Some(text) = store.read_artifact(change, st.doc) else {
        bail!(NotFound(format!("no {} ticket for change '{change}'", st.noun)));
    };
    let ticket = parse_ticket(st, &text)?;
    Ok((ticket, Some(text)))
}

/// 放棄本站：刪除工單、不寫任何 metadata（spec「放棄審查／放棄驗證」）。
/// 無工單回錯誤。
pub fn discard(st: &Station, store: &dyn Store, change: &str) -> Result<()> {
    crate::model::ensure_change_name(change)?;
    if !crate::model::change_exists(store, change) {
        bail!(NotFound(format!("change not found: {change}")));
    }
    if !store.artifact_exists(change, st.doc) {
        bail!(NotFound(format!("no {} ticket for change '{change}'", st.noun)));
    }
    store.delete_artifact(change, st.doc)
}

/// scope 注入蓋章（design D4a）：remote 承載——工作樹持有者預算好的
/// (path, hash) 清單直接入章。守門與 `stamp` 完全相同；額外驗證分割
/// 「provided ∪ missing ＝工單各輪 Scope 聯集且不相交」（CAS 式保護），
/// 不成立即拒。`missing` 是 checkout 持有者對「聯集中已不存在的檔」的明示
/// 宣告——server 無工作樹無從驗證存在性，宣告與雜湊同屬提交端的權威。
/// `head_commit` 同 [`stamp`]；回傳的是實際記進章裡的 commit（形狀驗過、去掉
/// 前後空白），沒有記就是 `None`。
pub fn stamp_with_scope(
    st: &Station,
    store: &dyn Store,
    change: &str,
    accept: bool,
    actor: Option<&str>,
    tool: Option<&str>,
    head_commit: Option<&str>,
    scope: Vec<ReviewedScopeEntry>,
    missing: Vec<String>,
) -> Result<Option<String>> {
    let gate = stamp_gate(st, store, change, accept, head_commit)?;
    let mut entries: Vec<(String, String)> =
        scope.into_iter().map(|e| (e.path.replace('\\', "/"), e.hash)).collect();
    entries.sort();
    entries.dedup();
    // 集合相等是「集合」：同一 path 兩份雜湊時差集皆空，放行會讓章落重複項，
    // freshness 逐筆比對必有一筆不符——該章從蓋下的那刻起就永遠 stale。
    if let Some(w) = entries.windows(2).find(|w| w[0].0 == w[1].0) {
        bail!(crate::command::Refusal(format!(
            "scope lists '{}' more than once with differing hashes — \
             one fingerprint per file",
            w[0].0
        )));
    }
    let declared_gone = scope_union(missing.iter().map(String::as_str));
    let outside: Vec<&str> = declared_gone
        .iter()
        .filter(|p| !gate.paths.contains(*p))
        .map(String::as_str)
        .collect();
    if !outside.is_empty() {
        bail!(crate::command::Refusal(format!(
            "declared-missing paths are not in the ticket's scope union: [{}]",
            outside.join(", ")
        )));
    }
    let provided: Vec<&String> = entries.iter().map(|(p, _)| p).collect();
    let overlap: Vec<&str> = declared_gone
        .iter()
        .filter(|p| provided.contains(p))
        .map(String::as_str)
        .collect();
    if !overlap.is_empty() {
        bail!(crate::command::Refusal(format!(
            "paths declared missing but also provided with a fingerprint: [{}]",
            overlap.join(", ")
        )));
    }
    let expected: Vec<&String> =
        gate.paths.iter().filter(|p| !declared_gone.contains(*p)).collect();
    ensure_scope_remainder(&expected, &declared_gone)?;
    let gap: Vec<&str> =
        expected.iter().filter(|p| !provided.contains(p)).map(|p| p.as_str()).collect();
    let extra: Vec<&str> = provided
        .iter()
        .filter(|p| !gate.paths.contains(**p))
        .map(|p| p.as_str())
        .collect();
    if !gap.is_empty() || !extra.is_empty() {
        bail!(crate::command::Refusal(format!(
            "provided scope does not match the ticket's scope union (missing: [{}], \
             unexpected: [{}]) — re-read the ticket and recompute the hashes",
            gap.join(", "),
            extra.join(", ")
        )));
    }
    write_stamp(st, store, change, &gate, actor, tool, &entries, &declared_gone)?;
    Ok(gate.commit)
}

/// 蓋章（spec「蓋章守門與蓋章效果」）：守門＝任務全完成＋末輪零待處理必修
/// （CRITICAL／WARNING）findings，SUGGESTION 不擋章（`accept` 僅豁免必修條件）；
/// 通過時以工單各輪 Scope 聯集計算指紋，於同一原子寫入內落站別欄位與累加的
/// 回合數並刪除工單。`head_commit` 是呼叫端當下看到的 commit（引擎不讀 git）：有給
/// 就記進章裡，形狀不合即拒；它不參與凍結判定。`read_file` 供指紋計算讀取 repo-root 相對
/// 路徑的檔案內容（remote 模式亦讀本地工作樹）；`file_exists` 判定聯集檔案是否
/// 仍在工作樹——修正可能刪除／改名早輪檢查過的檔，死檔跳過不入錨（無從指紋也
/// 無從再變動）、記進 `<prefix>_missing`，存在但讀不到者仍 fail-closed。
pub fn stamp(
    st: &Station,
    store: &dyn Store,
    change: &str,
    accept: bool,
    actor: Option<&str>,
    tool: Option<&str>,
    head_commit: Option<&str>,
    read_file: &ScopeReadFn<'_>,
    file_exists: &dyn Fn(&str) -> bool,
) -> Result<()> {
    let gate = stamp_gate(st, store, change, accept, head_commit)?;
    let (present, gone): (Vec<String>, Vec<String>) =
        gate.paths.iter().cloned().partition(|p| file_exists(p));
    ensure_scope_remainder(&present, &gone)?;
    let entries = fingerprint_scope(&present, read_file)?;
    write_stamp(st, store, change, &gate, actor, tool, &entries, &gone)
}

/// 跳過死檔跳到一個不剩就不是「檢查過」——工作樹與工單嚴重脫節，fail-closed
/// 並指名檔案與處置（兩個蓋章入口共用）。
fn ensure_scope_remainder<P: AsRef<str>>(remaining: &[P], gone: &[String]) -> Result<()> {
    if remaining.is_empty() {
        bail!(crate::command::Refusal(format!(
            "every scope file in the ticket is gone from the work tree ([{}]) — nothing \
             left to fingerprint; restore the files or discard the ticket",
            gone.join(", ")
        )));
    }
    Ok(())
}

/// 各輪 Scope 的聯集：`\`→`/` 正規化、去重、排序（決定性）。指紋範圍的唯一
/// 定義——本地蓋章與 remote CLI 的預算路徑共走這裡，兩端不各寫一份。
pub fn scope_union<'a>(scopes: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut paths: Vec<String> = scopes.into_iter().map(|p| p.replace('\\', "/")).collect();
    paths.sort();
    paths.dedup();
    paths
}

/// finding 路徑違規的原因（add-round 寫入前的路徑檢查）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathViolationReason {
    /// 路徑在最後一個冒號後只剩行號寫法——finding 只錨定到檔案。
    LineNumber,
    /// 路徑不在工單各輪 Scope 的聯集加本輪 Scope 之內。
    OutOfScope,
}

/// 一條違規的 finding 路徑（stdin 原文）與原因；Display 即 stderr 的逐條訊息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathViolation {
    pub path: String,
    pub reason: PathViolationReason,
}

impl std::fmt::Display for PathViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.reason {
            PathViolationReason::LineNumber => write!(
                f,
                "{} — carries a line number; a finding path names the file only",
                self.path
            ),
            PathViolationReason::OutOfScope => write!(
                f,
                "{} — outside the ticket's scope (every round's `**Scope**:` plus this \
                 round's); anchor the finding on the in-scope file it concerns",
                self.path
            ),
        }
    }
}

/// add-round 寫入前的 finding 路徑檢查（spec「finding 路徑落在工單範圍內」，兩站
/// 同一規則）。純函式：`existing` 為工單既有各輪（無工單時為空）；
/// `exempt_prefixes` 是免除範圍檢查的目錄名（規格目錄與 `.speclink`——它們不進
/// 驗證 patch，複驗的範圍解析本來就略過），由呼叫端提供，因為規格目錄名來自
/// 本機設定。與上一輪某條 finding 的 severity、路徑、描述（去掉結尾
/// `(accepted)`）完全相同的行是沿用的未解項，不檢查。內容文法錯誤回與
/// `add_round` 同一則 invalid_argv 錯誤。
pub fn finding_path_violations(
    st: &Station,
    existing: &[Round],
    content: &str,
    exempt_prefixes: &[&str],
) -> Result<Vec<PathViolation>> {
    let body = parse_round_body(st, content)
        .map_err(|e| crate::command::InvalidContent(e.to_string()))?;
    let scope =
        scope_union(existing.iter().flat_map(|r| &r.scope).chain(&body.scope).map(String::as_str));
    let carried: &[Finding] = existing.last().map(|r| r.findings.as_slice()).unwrap_or_default();
    let is_carried = |f: &Finding| {
        carried.iter().any(|c| {
            c.severity == f.severity
                && c.path == f.path
                && strip_accepted(&c.text) == strip_accepted(&f.text)
        })
    };
    let mut violations = Vec::new();
    for finding in body.findings.iter().filter(|f| !is_carried(f)) {
        let path = finding.path.replace('\\', "/");
        let reason = if has_line_suffix(&path) {
            PathViolationReason::LineNumber
        } else if !is_under_any(&path, exempt_prefixes) && !scope.contains(&path) {
            PathViolationReason::OutOfScope
        } else {
            continue;
        };
        violations.push(PathViolation { path: finding.path.clone(), reason });
    }
    Ok(violations)
}

/// 去掉 finding 描述結尾的 `(accepted)` 結構標記——沿用比對不計這個標記。
fn strip_accepted(text: &str) -> &str {
    text.strip_suffix("(accepted)").map(str::trim_end).unwrap_or(text)
}

/// 冒號後只剩行號寫法的路徑：`src/a.rs:42`、`src/a.rs:42-50`、`src/a.rs:42-`、
/// `src/a.rs:L42`，以及結尾單獨的冒號。
fn has_line_suffix(path: &str) -> bool {
    path.rsplit_once(':').is_some_and(|(_, tail)| {
        tail.is_empty()
            || (tail.trim_start_matches(['L', 'l']).starts_with(|c: char| c.is_ascii_digit())
                && tail.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | 'L' | 'l')))
    })
}

fn is_under_any(path: &str, dirs: &[&str]) -> bool {
    dirs.iter().any(|d| path.strip_prefix(d).is_some_and(|rest| rest.starts_with('/')))
}

/// 逐檔算內容指紋（`read_file` 收 repo-root 相對路徑）。缺檔 fail-closed——
/// 讀不到就無從證明檢查過的是哪份內容。路徑在讀取前過 repo-root 相對守門：
/// remote 模式的清單來自 server 回應，是外部輸入。
pub fn fingerprint_scope(
    paths: &[String],
    read_file: &ScopeReadFn<'_>,
) -> Result<Vec<(String, String)>> {
    let mut entries = Vec::with_capacity(paths.len());
    for path in paths {
        ensure_repo_relative(path)?;
        let Some(content) = read_file(path) else {
            // 讀不到可能是缺檔，也可能是 I/O 失敗（非 UTF-8 不是讀取失敗，
            // 走位元組指紋）——只說事實。
            bail!("cannot read scope file '{path}' — it must be present and readable");
        };
        entries.push((path.clone(), content_fingerprint_bytes(&content)));
    }
    Ok(entries)
}

/// 兩個蓋章入口共用的守門結果：解析通過的 meta 原文、工單 Scope 聯集
/// （`\`→`/` 正規化、去重、排序）、任務錨總數、累加後的回合數、末輪殘留的必修
/// 發現數，以及形狀驗過的 commit。
struct StampGate {
    raw_meta: String,
    paths: Vec<String>,
    tasks_total: usize,
    rounds: u64,
    outstanding: usize,
    commit: Option<String>,
}

fn stamp_gate(
    st: &Station,
    store: &dyn Store,
    change: &str,
    accept: bool,
    head_commit: Option<&str>,
) -> Result<StampGate> {
    crate::model::ensure_change_name(change)?;
    let commit = head_commit.map(crate::model::checked_commit).transpose()?;
    if !crate::model::change_exists(store, change) {
        bail!(NotFound(format!("change not found: {change}")));
    }
    // Fail-closed gate（沿 set_board_rank）：文字手術前先解析，壞檔不得被疊寫。
    let raw_meta = store.read_change_meta(change).unwrap_or_default();
    let meta = crate::model::check_meta_text(store, change, Some(&raw_meta))?;
    let Some(ticket_text) = store.read_artifact(change, st.doc) else {
        bail!(NotFound(format!("no {} ticket for change '{change}'", st.noun)));
    };
    let ticket = parse_ticket(st, &ticket_text)?;

    // 守門 (1)：寫碼任務全數完成——`[M]` 手測任務不計（章＝驗證過，成品定案的
    // 語意由封存承接）。零寫碼任務比照 archive gate 放行。
    let counts = crate::tasks::counts_for(store, change);
    if !counts.code_done() {
        bail!(crate::command::Refusal(format!(
            "change '{change}' has {}/{} code tasks complete — {} stamp \
             requires every code task done ([M] manual tasks excluded)",
            counts.code_complete, counts.code_total, st.noun
        )));
    }
    // 守門 (2)：末輪零待處理必修（CRITICAL／WARNING）findings；SUGGESTION 不擋章；
    // `--accept` 僅豁免此條。計數含帶 `(accepted)` 的必修行（design D2：接受不豁免
    // 守門，只改走 `--accept`），故訊息用 outstanding 而非 unresolved。
    let outstanding = ticket.last_round().outstanding();
    if outstanding > 0 && !accept {
        bail!(crate::command::Refusal(format!(
            "the last round has {outstanding} outstanding must-fix finding(s) (CRITICAL/WARNING) \
             — fix and {}, or pass --accept to stamp with reservations",
            st.recheck
        )));
    }

    let paths =
        scope_union(ticket.rounds.iter().flat_map(|r| r.scope.iter().map(String::as_str)));
    // 回合數累加（process-cost-metrics D1）：章失效後重跑也是成本，原值缺席讀作 0。
    let rounds =
        meta.stamp_rounds(st).unwrap_or(0).saturating_add(ticket.rounds.len() as u64);
    // 錨記全任務總數（含 `[M]`）——欄位形狀不變，舊章資料相容。
    Ok(StampGate { raw_meta, paths, tasks_total: counts.total, rounds, outstanding, commit })
}

fn write_stamp(
    st: &Station,
    store: &dyn Store,
    change: &str,
    gate: &StampGate,
    actor: Option<&str>,
    tool: Option<&str>,
    entries: &[(String, String)],
    gone: &[String],
) -> Result<()> {
    // 文字手術（直接用 `KeyLines`，不走 `edit_meta`：meta 原文已由 `stamp_gate`
    // 讀過並驗過，且「先刪工單再寫章」要求寫入前插一步刪除）：先移除既有站別
    // 鍵組與回合數（重蓋不留重複鍵、章永遠落在檔尾），再寫新章；其餘欄位逐位元組保留。
    let mut m = KeyLines::whole(&gate.raw_meta);
    for key in st.stamp_keys().iter().chain([&st.rounds_key()]) {
        m.remove(key);
    }
    // 身分／工具／指紋一律過 YAML 純量守門（沿 started_* 的同一道）：帶 `:`、
    // `#` 或換行的字串會注入欄位或炸掉整份 meta——而工單已在同一步刪除，
    // 無從回復。
    m.set(&st.key("at"), &crate::util::now_rfc3339())?;
    if let Some(actor) = actor {
        m.set(&st.key("by"), &crate::util::yaml_scalar(actor))?;
    }
    if let Some(tool) = tool {
        m.set(&st.key("with"), &crate::util::yaml_scalar(tool))?;
    }
    m.set(&st.key("tasks_total"), &gate.tasks_total.to_string())?;
    m.set(&st.rounds_key(), &gate.rounds.to_string())?;
    m.set(&st.key("outstanding"), &gate.outstanding.to_string())?;
    if let Some(commit) = &gate.commit {
        m.set(&st.key("commit"), &crate::util::yaml_roundtrip_scalar(commit))?;
    }
    set_stamped_files(&mut m, st, entries, gone)?;
    settle_tickets(store, change, &[st], &m)
}

/// 章涵蓋的檔與蓋章時已不在的檔：兩個區塊整組改寫。已不在的檔依聯集正規化之後的
/// 順序；沒有就不寫那個鍵。
fn set_stamped_files(m: &mut KeyLines, st: &Station, entries: &[(String, String)], gone: &[String]) -> Result<()> {
    let missing_key = &st.key("missing");
    let body: Vec<String> = entries
        .iter()
        .flat_map(|(path, hash)| {
            [
                format!("  - path: {}", crate::util::yaml_scalar(path)),
                format!("    hash: {}", crate::util::yaml_scalar(hash)),
            ]
        })
        .collect();
    m.set_block(&st.key("scope"), &body)?;
    m.remove(missing_key);
    if !gone.is_empty() {
        let body: Vec<String> =
            gone.iter().map(|path| format!("  - {}", crate::util::yaml_scalar(path))).collect();
        m.set_block(missing_key, &body)?;
    }
    Ok(())
}

/// 章的寫入收尾：消耗 `tickets` 各站的工單，再寫 metadata。
///
/// 同一原子寫入（design D3）：remote 走 bridge 的 staged commit 天然原子；
/// 本地順序為先刪工單再寫章——中斷時寧可退回「未檢查」，也不得出現
/// 「章已寫而工單仍在」的半套狀態（spec 明文禁止的唯一中間態）。
///
/// 寫出的章要先讀得回來：YAML 帶不了的路徑（例如開頭是 `]`）會讓整份 meta 解析
/// 失敗，而工單在下一步就刪除、無從回復——讀不回來就零寫入。
fn settle_tickets(store: &dyn Store, change: &str, tickets: &[&Station], m: &KeyLines) -> Result<()> {
    let text = m.text();
    if let Err(reason) = ChangeMeta::from_text(Some(&text)) {
        bail!(crate::command::Refusal(format!(
            "the stamp cannot be recorded: a scope path does not read back from the metadata \
             ({reason}) — rename that file or discard the ticket"
        )));
    }
    for st in tickets {
        store.delete_artifact(change, st.doc)?;
    }
    store.write_change_meta(change, &text)
}

/// 合併時核對章內一個檔的判定（stamp-survives-merge D4）。由上而下，先符合者為準。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryStatus {
    /// 內容和章記下的相同。
    Unchanged,
    /// 內容不同，但這一站的未結工單已經檢查過它。
    Rechecked,
    /// 內容不同，但這個變更在該檔加入與刪除的行和蓋章時相同。
    SameEdit,
    /// 以上皆非：要先複查。
    Changed,
}

impl CarryStatus {
    /// `review carry --json` 的 `status`。
    pub fn as_str(&self) -> &'static str {
        match self {
            CarryStatus::Unchanged => "unchanged",
            CarryStatus::Rechecked => "rechecked",
            CarryStatus::SameEdit => "sameEdit",
            CarryStatus::Changed => "changed",
        }
    }

    /// [`CarryStatus::as_str`] 的反向；不認得時沒有。
    pub fn parse(s: &str) -> Option<CarryStatus> {
        [CarryStatus::Unchanged, CarryStatus::Rechecked, CarryStatus::SameEdit, CarryStatus::Changed]
            .into_iter()
            .find(|status| status.as_str() == s)
    }
}

/// 序列化成 [`CarryStatus::as_str`] 的字串，對外的名稱只有那一處。
impl serde::Serialize for CarryStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// 核對過的一個檔，與比對的兩個指紋。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarryFile {
    pub path: String,
    pub status: CarryStatus,
    /// 目前內容的指紋；檔已不在工作目錄時是 None。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// 核對當時章記下的指紋；章沒有涵蓋這個檔時是 None。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded: Option<String>,
}

/// 一個有章的站在合併核對裡的原料：章記下的檔，以及未結的複查工單。
pub struct CarryStation {
    pub station: &'static Station,
    pub scope: Vec<ReviewedScopeEntry>,
    pub ticket: Option<CarryTicket>,
}

impl CarryStation {
    /// 這一站的章與未結工單涵蓋的每個檔，照路徑排，各帶章記下的指紋；只有工單涵蓋的檔沒有。
    pub fn covered(&self) -> std::collections::BTreeMap<&str, Option<&str>> {
        let ticket = self.ticket.iter().flat_map(|t| t.paths.iter().map(|p| (p.as_str(), None)));
        ticket.chain(self.scope.iter().map(|e| (e.path.as_str(), Some(e.hash.as_str())))).collect()
    }

    /// 未結工單有沒有哪一輪檢查過這個檔。
    pub fn in_ticket(&self, path: &str) -> bool {
        self.ticket.as_ref().is_some_and(|t| t.paths.iter().any(|p| p == path))
    }
}

/// 未結的複查工單：檢查過的檔（各輪 Scope 的聯集）與輪數。
pub struct CarryTicket {
    pub paths: Vec<String>,
    pub rounds: u64,
}

/// 一個有章的站，與它每個檔的判定。
pub struct CarryVerdicts<'a> {
    pub station: &'a CarryStation,
    pub files: Vec<CarryFile>,
}

/// 一次沿用的結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryState {
    /// 每個檔都沒變，也沒有工單要消耗：章照舊有效，什麼都沒寫。
    Unchanged,
    /// 章已更新，工單已消耗。
    Carried,
    /// 有檔要先複查：什麼都沒寫。
    NeedsRecheck,
}

impl CarryState {
    /// `review carry --json` 的 `state`。
    pub fn as_str(&self) -> &'static str {
        match self {
            CarryState::Unchanged => "unchanged",
            CarryState::Carried => "carried",
            CarryState::NeedsRecheck => "needsRecheck",
        }
    }
}

/// 沿用前的守門結果：有章的站與它們的原料。只由 [`carry_gate`] 產生。
pub struct CarryGate {
    change: String,
    raw_meta: String,
    /// 有章的站當時的工單原文：工單檔名與內容，沒有工單是 `None`。
    raw_tickets: Vec<(&'static str, Option<String>)>,
    pub stations: Vec<CarryStation>,
}

/// 合併時沿用章的守門（spec「review carry 的指令契約」中不需要 git 的部分）：變更存在、
/// 至少一站有章；有章的每一站，寫碼任務全部完成、任務總數和章記下的相同，未結工單的
/// 末輪沒有必修 finding——標為 `(accepted)` 的也算有，沿用不接受保留。
pub fn carry_gate(store: &dyn Store, change: &str) -> Result<CarryGate> {
    crate::model::ensure_change_name(change).map_err(|e| crate::command::InvalidContent(e.to_string()))?;
    if !crate::model::change_exists(store, change) {
        bail!(NotFound(format!("change not found: {change}")));
    }
    let raw_meta = store.read_change_meta(change).unwrap_or_default();
    let meta = crate::model::check_meta_text(store, change, Some(&raw_meta))?;
    let counts = crate::tasks::counts_for(store, change);
    let mut stations = Vec::new();
    let mut raw_tickets = Vec::new();
    for station in [&REVIEW, &VERIFY] {
        let stamp = meta.stamp(station);
        if !is_stamped(stamp.anchors()) {
            continue;
        }
        let noun = station.noun;
        if !counts.code_done() {
            bail!(crate::command::Refusal(format!(
                "change '{change}' has {}/{} code tasks complete — the {noun} stamp holds only \
                 while every code task is done",
                counts.code_complete, counts.code_total
            )));
        }
        let stamped_total = stamp.tasks_total.unwrap_or_default();
        if counts.total != stamped_total {
            bail!(crate::command::Refusal(format!(
                "the {noun} stamp of change '{change}' covers {stamped_total} task(s) and the \
                 change now has {} — run the {} again",
                counts.total, station.noun_phrase
            )));
        }
        let raw_ticket = store.read_artifact(change, station.doc);
        let ticket = match &raw_ticket {
            None => None,
            Some(text) => {
                // 工單壞掉是使用者清得掉的狀況：以拒絕回報，宿主才會把原因給呼叫端看。
                let ticket = parse_ticket(station, text).map_err(|e| crate::command::Refusal(e.to_string()))?;
                let outstanding = ticket.last_round().outstanding();
                if outstanding > 0 {
                    bail!(crate::command::Refusal(format!(
                        "the last round of the open {noun} ticket has {outstanding} outstanding \
                         must-fix finding(s) (CRITICAL/WARNING) — fix and {}; a carried stamp \
                         takes no reservations",
                        station.recheck
                    )));
                }
                let scopes = ticket.rounds.iter().flat_map(|r| r.scope.iter().map(String::as_str));
                Some(CarryTicket { paths: scope_union(scopes), rounds: ticket.rounds.len() as u64 })
            }
        };
        raw_tickets.push((station.doc, raw_ticket));
        stations.push(CarryStation { station, scope: stamp.scope.to_vec(), ticket });
    }
    if stations.is_empty() {
        bail!(crate::command::Refusal(format!(
            "change '{change}' has no quality stamp to carry — run the review and verify \
             stations instead"
        )));
    }
    Ok(CarryGate { change: change.to_string(), raw_meta, raw_tickets, stations })
}

/// 這些判定會讓沿用走到哪個結果：只有 [`CarryState::Carried`] 有東西要寫。
pub fn carry_state(verdicts: &[CarryVerdicts<'_>]) -> CarryState {
    let any = |wanted: fn(CarryStatus) -> bool| verdicts.iter().flat_map(|v| &v.files).any(|f| wanted(f.status));
    if any(|s| s == CarryStatus::Changed) {
        CarryState::NeedsRecheck
    } else if any(|s| s != CarryStatus::Unchanged) || verdicts.iter().any(|v| v.station.ticket.is_some()) {
        CarryState::Carried
    } else {
        CarryState::Unchanged
    }
}

/// 合併時沿用章（spec「審查章於合併時沿用」「驗證章於合併時沿用」）：依每一站的判定
/// 更新兩站的章，一次寫入。`verdicts` 是 [`CarryGate::stations`] 每一站全部檔的判定；
/// `head_commit` 是判定當時的 HEAD。這裡不讀 git，也不讀工作目錄。
///
/// 有任何一個檔要複查就零寫入；每個檔都沒變而且沒有工單時也不寫。否則章記下目前的
/// 指紋、commit 與沿用的時間，工單的輪數加進章裡，工單消耗掉。蓋章的時間、人、工具、
/// 任務總數與殘留數不變——它們描述的是當初那次檢查。
///
/// metadata 是照 [`carry_gate`] 讀到的那份整份寫回、工單整份刪掉，而兩者之間隔著全部的
/// git 核對，所以寫入前重讀一次：和守門讀到的不同就拒絕、零寫入，免得蓋掉別人剛寫的內容。
pub fn carry(
    store: &dyn Store,
    gate: &CarryGate,
    verdicts: &[CarryVerdicts<'_>],
    head_commit: &str,
) -> Result<CarryState> {
    let state = carry_state(verdicts);
    if state != CarryState::Carried {
        return Ok(state);
    }
    let commit = crate::util::yaml_roundtrip_scalar(&crate::model::checked_commit(head_commit)?);
    let now = crate::util::now_rfc3339();
    let meta = crate::model::check_meta_text(store, &gate.change, Some(&gate.raw_meta))?;
    let mut m = KeyLines::whole(&gate.raw_meta);
    let mut tickets = Vec::new();
    for CarryVerdicts { station: CarryStation { station, ticket, .. }, files } in verdicts {
        let stamp = meta.stamp(station);
        // 已不在的檔：章原本記下的，加上這次複查過而不在的，扣掉又出現的。
        let mut gone: std::collections::BTreeSet<&str> = stamp.missing.iter().map(String::as_str).collect();
        let mut entries = Vec::new();
        for file in files {
            match &file.hash {
                Some(hash) => {
                    gone.remove(file.path.as_str());
                    entries.push((file.path.clone(), hash.clone()));
                }
                None => {
                    gone.insert(&file.path);
                }
            }
        }
        let gone: Vec<String> = gone.into_iter().map(str::to_string).collect();
        ensure_scope_remainder(&entries.iter().map(|(p, _)| p).collect::<Vec<_>>(), &gone)?;
        m.set(&station.key("commit"), &commit)?;
        m.set(&station.key("carried_at"), &now)?;
        if let Some(ticket) = ticket {
            m.set(&station.rounds_key(), &stamp.rounds.unwrap_or(0).saturating_add(ticket.rounds).to_string())?;
            tickets.push(*station);
        }
        set_stamped_files(&mut m, station, &entries, &gone)?;
    }
    let untouched = store.read_change_meta(&gate.change).unwrap_or_default() == gate.raw_meta
        && gate.raw_tickets.iter().all(|(doc, text)| store.read_artifact(&gate.change, doc) == *text);
    if !untouched {
        bail!(crate::command::Refusal(written_while_compared(&gate.change)));
    }
    settle_tickets(store, &gate.change, &tickets, &m)?;
    Ok(CarryState::Carried)
}

/// 核對期間有別的寫入時的拒絕。連到遠端的 checkout 在 Server 上撞到同一件事，說的是同一句。
pub fn written_while_compared(change: &str) -> String {
    format!(
        "change '{change}' was written to while its stamps were being compared — nothing was carried over; \
         run `speclink review carry` again"
    )
}

/// 文字指紋規則：CRLF→LF 正規化後的 SHA-256（spec「內容指紋錨與失效判定」）。
/// 這是 [`content_fingerprint_bytes`] 分流後的文字分支——新呼叫端一律走那個
/// 唯一入口，不直接呼叫這裡（原名原簽名保留是 design D1：既有測試與消費端
/// 都在用）。兩站共用同一實作——指紋規則位元級同構是 design D2 的硬性要求。
pub fn content_fingerprint(text: &str) -> String {
    hex_sha256(text.replace("\r\n", "\n").as_bytes())
}

/// 指紋計算的唯一入口——呼叫端一律用這個，UTF-8 判定不在各呼叫端重複
/// （spec「指紋分流表」）：可 UTF-8 解讀 → 轉呼文字規則（既有已落的章逐位元組
/// 相容）；不可解讀 → 原始位元組 SHA-256（不做行尾正規化——binary 沒有
/// 「行」，正規化會讓不同位元組算出同一指紋）。
pub fn content_fingerprint_bytes(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => content_fingerprint(text),
        Err(_) => hex_sha256(bytes),
    }
}

/// SHA-256 十六進位——兩條指紋規則共用的輸出形。
fn hex_sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// 是不是 [`hex_sha256`] 的輸出形：恰好 64 個小寫十六進位字元。
pub(crate) fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// meta 是否帶了可判定的完整章（缺席讀作未蓋章）。
pub fn is_stamped(anchors: StampAnchors<'_>) -> bool {
    anchors.tasks_total.is_some() && anchors.stamped_at.is_some() && !anchors.scope.is_empty()
}

/// [`StationStatus::freshness`] 的判定本體，附破錨原因。未蓋章（見 [`is_stamped`]）與兩錨皆符
/// 都回 None——呼叫端先以 `is_stamped` 分辨。`read_file` 為 None 時只判任務錨：
/// remote 封存通道無工作樹可讀，內容錨無從判定（design D5 的已知非對稱）。
pub fn stale_reason(
    anchors: StampAnchors<'_>,
    counts: &crate::tasks::Counts,
    read_file: ScopeReader<'_>,
) -> Option<StaleReason> {
    let stamped_total = anchors.tasks_total?;
    if counts.total != stamped_total || !counts.code_done() {
        return Some(StaleReason::TaskAnchor {
            stamped_total,
            total: counts.total,
            code_complete: counts.code_complete,
            code_total: counts.code_total,
        });
    }
    let read_file = read_file?;
    anchors.scope.iter().find_map(|entry| match read_file(&entry.path) {
        Some(content) if content_fingerprint_bytes(&content) == entry.hash => None,
        _ => Some(StaleReason::ContentAnchor { path: entry.path.clone() }),
    })
}

/// 未結工單的處置說明（design D4／D5）——archive 守門對每個有未結工單的站別
/// 各產生一段，並列後成為拒絕訊息。
pub fn open_ticket_disposal(st: &Station, name: &str) -> String {
    let (noun, phrase) = (st.noun, st.noun_phrase);
    // 指令欄對齊：標籤長度隨站別詞變動（review／verification），寬度由最長標籤
    // 決定——寫死欄位會讓較長的站別詞把指令擠歪。
    let labels = [
        format!("finish the {phrase} and stamp it:"),
        format!("abandon the {phrase}:"),
        "archive it as-is:".to_string(),
    ];
    let w = labels.iter().map(String::len).max().expect("three labels") + 2;
    format!(
        "change '{name}' has an open {noun} ticket ({}) — settle it before archiving:\n  \
         {:<w$}speclink {noun} stamp {name}\n  \
         {:<w$}speclink {noun} discard {name}\n  \
         {:<w$}speclink archive {name} --carry-{noun} \
         (permanently shown as {}-not-passed)",
        st.doc,
        labels[0],
        labels[1],
        labels[2],
        st.meta_prefix,
        w = w
    )
}

/// Scope 項須是 repo-root 相對路徑：指紋讀檔以 `root.join(p)` 解析，絕對路徑會
/// 整個取代 root、`..` 會爬出工作樹。remote 模式的工單來自 server，若不守門即
/// 等於由 server 指定 client 讀哪個本機檔並把雜湊回傳——守門落在文法層，
/// stdin 與工單解析共用同一道。拿線上回應的 scope 去讀工作樹的用戶端也過這一道。
pub fn ensure_repo_relative(path: &str) -> Result<()> {
    let normalized = path.replace('\\', "/");
    if normalized.starts_with('/')
        || normalized.split('/').any(|seg| seg == ".." || seg.contains(':'))
    {
        bail!(
            "scope path must be repo-root relative (no leading `/`, no `..`, \
             no drive letter): {path}"
        );
    }
    Ok(())
}

/// 一輪內容的解析結果（stdin 驗證與 show 的輪次解析共用）。
struct RoundBody {
    scope: Vec<String>,
    findings: Vec<Finding>,
    phase: Option<RoundPhase>,
    patch_hash: Option<String>,
    rules: Option<ReviewConfig>,
}

/// 解析並驗證一輪內容：非空 `**Scope**:` 清單＋合法 findings 行；結構化輪次
/// 另帶成對的 `**Phase**:` 與 `**Patch**:`，discovery 輪可再帶套用規則記錄
/// （spec「工單的建立與追加」）。stdin 驗證與 show 的輪次解析共用同一文法——
/// 動詞產生的格式即動詞驗證的格式。
fn parse_round_body(st: &Station, content: &str) -> Result<RoundBody> {
    if content.trim().is_empty() {
        bail!("round content is empty — a round must carry a `**Scope**:` line");
    }
    let mut scope: Option<Vec<String>> = None;
    let mut findings = Vec::new();
    let mut phase: Option<RoundPhase> = None;
    let mut patch_hash: Option<String> = None;
    let mut baseline: Option<ReviewBaseline> = None;
    let mut rule_lines: Vec<(Severity, String)> = Vec::new();
    for line in content.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("**Scope**:") {
            if scope.is_some() {
                bail!("multiple `**Scope**:` lines in one round — one scope list per round");
            }
            let list: Vec<String> = rest
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            if list.is_empty() {
                bail!("`**Scope**:` must list at least one repo-root relative path");
            }
            for path in &list {
                ensure_repo_relative(path)?;
            }
            scope = Some(list);
        } else if let Some(rest) = t.strip_prefix("**Phase**:") {
            if phase.is_some() {
                bail!("multiple `**Phase**:` lines in one round");
            }
            let token = rest.trim();
            phase = Some(RoundPhase::parse(token).ok_or_else(|| {
                anyhow!("unknown phase '{token}' — expected discovery or validation")
            })?);
        } else if let Some(rest) = t.strip_prefix("**Patch**:") {
            if patch_hash.is_some() {
                bail!("multiple `**Patch**:` lines in one round");
            }
            patch_hash = Some(ensure_patch_hash(rest.trim())?);
        } else if let Some(rest) = t.strip_prefix("**Rules**:") {
            if baseline.is_some() {
                bail!("multiple `**Rules**:` lines in one round — one applied-rules record per round");
            }
            let token = rest.trim();
            baseline = Some(ReviewBaseline::parse(token).ok_or_else(|| {
                anyhow!("unknown rules baseline '{token}' — expected extend or replace")
            })?);
        } else if let Some(rest) = t.strip_prefix("**Rule**:") {
            rule_lines.push(parse_rule(rest)?);
        } else if t.starts_with("##") && !t.starts_with("###") {
            // `## Round N` 是輪次分隔符——內容夾帶二級標題會偽造輪次結構。
            bail!("round content must not contain `## ` headings (round delimiter): {t}");
        } else if t.starts_with("- [") {
            findings.push(parse_finding(t)?);
        }
    }
    if phase.is_some() != patch_hash.is_some() {
        bail!("`**Phase**:` and `**Patch**:` must appear together — a structured round \
               binds its phase to a frozen patch hash");
    }
    let rules = applied_rules(phase, baseline, rule_lines)?;
    let Some(scope) = scope else {
        bail!(
            "round content must contain a `**Scope**:` line listing the files {}",
            st.meta_prefix
        );
    };
    Ok(RoundBody { scope, findings, phase, patch_hash, rules })
}

/// 組出一輪的套用規則記錄：`**Rule**:` 行需要同輪的 `**Rules**:`，帶
/// `**Rules**:` 的輪必須是 discovery（複驗不重新套用規則）。規則依嚴重度分組、
/// 組內保持出現順序。
fn applied_rules(
    phase: Option<RoundPhase>,
    baseline: Option<ReviewBaseline>,
    rule_lines: Vec<(Severity, String)>,
) -> Result<Option<ReviewConfig>> {
    let Some(baseline) = baseline else {
        if !rule_lines.is_empty() {
            bail!("`**Rule**:` lines need a `**Rules**:` line in the same round");
        }
        return Ok(None);
    };
    if phase != Some(RoundPhase::Discovery) {
        bail!("applied rules are recorded only in a discovery round — `**Rules**:` needs \
               `**Phase**: discovery`");
    }
    let mut rules = ReviewConfig { baseline, ..ReviewConfig::default() };
    for (severity, text) in rule_lines {
        match severity {
            Severity::Critical => rules.critical.push(text),
            Severity::Warning => rules.warning.push(text),
            Severity::Suggestion => rules.suggestion.push(text),
        }
    }
    Ok(Some(rules))
}

/// 解析 `**Rule**:` 之後的值：`<SEVERITY> <規則原文>`，原文去頭尾空白後須非空。
fn parse_rule(rest: &str) -> Result<(Severity, String)> {
    let rest = rest.trim();
    let (sev, text) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let Some(severity) = Severity::parse(sev) else {
        bail!("unknown rule severity '{sev}' — expected CRITICAL, WARNING, or SUGGESTION");
    };
    let text = text.trim();
    if text.is_empty() {
        bail!("`**Rule**: {sev}` is missing the rule text — expected `**Rule**: <SEVERITY> <rule text>`");
    }
    Ok((severity, text.to_string()))
}

/// Patch 行的格式守門：`sha256:` ＋恰好 64 個小寫十六進位字元。
fn ensure_patch_hash(s: &str) -> Result<String> {
    let hex = s
        .strip_prefix("sha256:")
        .ok_or_else(|| anyhow!("malformed patch hash '{s}' — expected `sha256:<64 hex>`"))?;
    if !is_sha256_hex(hex) {
        bail!("malformed patch hash '{s}' — expected exactly 64 lowercase hex digits");
    }
    Ok(s.to_string())
}

/// 解析一行 finding：`- [severity] path — 描述`。
fn parse_finding(line: &str) -> Result<Finding> {
    let rest = line.strip_prefix("- [").expect("caller matched the prefix");
    let Some((sev, tail)) = rest.split_once(']') else {
        bail!("malformed finding line (no closing `]`): {line}");
    };
    let Some(severity) = Severity::parse(sev) else {
        bail!("unknown severity '{sev}' — expected CRITICAL, WARNING, or SUGGESTION");
    };
    let Some((path, text)) = tail.trim_start().split_once(" — ") else {
        bail!("malformed finding line (expected `- [severity] path — text`): {line}");
    };
    Ok(Finding {
        severity,
        path: path.trim().to_string(),
        text: text.trim().to_string(),
    })
}

/// 解析整份工單：`## Round N` 分段，每段過同一輪文法。純函式、無 I/O——
/// 桌面對封存原文與遠端封存原文的解析也走這一份，工單文法只有一個實作。
pub fn parse_ticket(st: &Station, text: &str) -> Result<Ticket> {
    let mut rounds = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## Round ") {
            if let Some((index, body)) = current.take() {
                rounds.push(build_round(st, index, &body)?);
            }
            let index: usize = rest.trim().parse().map_err(|_| {
                anyhow!("malformed round header in {} ticket: {line}", st.noun)
            })?;
            current = Some((index, String::new()));
        } else if let Some((_, body)) = current.as_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    if let Some((index, body)) = current.take() {
        rounds.push(build_round(st, index, &body)?);
    }
    if rounds.is_empty() {
        bail!("{} ticket has no rounds — corrupt document", st.noun);
    }
    Ok(Ticket { rounds })
}

fn build_round(st: &Station, index: usize, body: &str) -> Result<Round> {
    let body = parse_round_body(st, body)?;
    Ok(Round {
        index,
        phase: body.phase,
        patch_hash: body.patch_hash,
        rules: body.rules,
        scope: body.scope,
        findings: body.findings,
    })
}

#[cfg(test)]
mod tests;
