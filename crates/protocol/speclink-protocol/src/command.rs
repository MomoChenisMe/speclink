//! Command API DTOs: the write-verb request and response shapes.
//!
//! Every field serializes camelCase; absent optional fields are omitted so
//! request bodies stay byte-identical to the pre-typed client's. Response
//! extras the server may add (repo, lifecycle) are optional with defaults —
//! a minimal server stays conformant.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A document's free fields on the wire: key to value, both strings. The
/// Server stores them and reads nothing in them. A body with no `fields` key
/// reads as none, and none is never serialized: a body or a response without
/// free fields is what it was before them.
pub type FreeFields = std::collections::BTreeMap<String, String>;

/// `PUT /changes/{name}/fields` and `PUT /discussions/{slug}/fields` request
/// body: the fields to set and the keys to remove, in one write. At least one
/// of the two is not empty.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetFieldsRequest {
    #[serde(default, skip_serializing_if = "FreeFields::is_empty")]
    pub set: FreeFields,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unset: Vec<String>,
}

/// The response of the two field writes: every field after the write, and the
/// keys this write changed (in byte order; empty when it changed nothing, and
/// then the scope version did not move). `fields` always travels, empty too.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetFieldsResponse {
    #[serde(default)]
    pub fields: FreeFields,
    #[serde(default)]
    pub changed: Vec<String>,
}

/// `POST /changes` request body. `last` only means something alongside
/// `from_discussion`: it marks this change as the final cut the discussion's
/// conclusion planned, so the engine drops the record's hold flag in the same
/// write. Absent reads as `false`, so an old client's body behaves as before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateChangeRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_discussion: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last: bool,
    /// Free fields the change starts with, written with it; left out when there are none.
    #[serde(default, skip_serializing_if = "FreeFields::is_empty")]
    pub fields: FreeFields,
}

/// `POST /changes` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateChangeResponse {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<String>,
}

/// `PUT /changes/{name}/artifacts/{artifact}` request body. The write
/// precondition travels as the `If-Match` header, not in the body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PutArtifactRequest {
    pub content: String,
    /// For `specs/<capability>`: whether the writer declares a new capability.
    /// `false` puts the write through the engine's naming gate. Absent is a
    /// direct write that declares nothing and passes the gate; the other
    /// artifacts do not read it.
    #[serde(default, deserialize_with = "present_bool", skip_serializing_if = "Option::is_none")]
    pub new_capability: Option<bool>,
}

/// A boolean that is present. `null` is not one: it must not read as absent,
/// which passes the gate.
fn present_bool<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<bool>, D::Error> {
    bool::deserialize(deserializer).map(Some)
}

/// `PUT /changes/{name}/artifacts/{artifact}` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PutArtifactResponse {
    pub artifact: String,
    pub version: u64,
}

/// `POST /changes/{name}/tasks/{taskId}/done` request body. An empty
/// attribution set serializes as the bare object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaskDoneRequest {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub touched_files: Vec<String>,
    /// The commit the sender observed its touched files on. Absent when the
    /// sender has no checkout (or no commit yet) — never fabricated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_commit: Option<String>,
}

/// `POST /changes/{name}/tasks/{taskId}/done` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaskDoneResponse {
    #[serde(default)]
    pub task_desc: String,
    #[serde(default)]
    pub already_done: bool,
}

/// `POST /changes/{name}/tasks/{taskId}/undone` response (the request body
/// is always the bare object — unchecking records no touched files).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaskUndoneResponse {
    #[serde(default)]
    pub task_desc: String,
    #[serde(default)]
    pub already_undone: bool,
}

/// `DELETE /changes/{name}/in-progress` 409 evidence — the work traces that
/// blocked the marker removal, flattened into the error envelope. Additive
/// wire contract: fields only ever get added, never changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RevertBlockedEvidence {
    /// Checked-task count of the change's tasks.md.
    pub checked_tasks: usize,
    /// Union of the touched record's v1 and v2 file lists, deduplicated.
    pub touched_files: Vec<String>,
}

/// `DELETE /changes/{name}/in-progress` response. `removed` distinguishes an
/// actual removal from the idempotent no-op on a change that was never
/// started — the two print different lines. Absent reads as `true`, which is
/// what an old server's bare Ack always meant to the caller.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InProgressRemoveResponse {
    #[serde(default = "crate::command::default_true")]
    pub removed: bool,
}

pub(crate) fn default_true() -> bool {
    true
}

/// `POST /changes/{name}/claim` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClaimResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed_by: Option<String>,
}

/// `DELETE /changes/{name}/claim` response: whether this call removed a claim,
/// and the holder it named before the release.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClaimReleaseResponse {
    pub released: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_holder: Option<String>,
}

/// `POST /changes/{name}/archive` response. Every field beyond `specs` is an
/// additive extension carrying the engine's archive outcome, so the remote
/// path can render the same text the fs path does. `dated_name` is the
/// sentinel: absent means an old server, and the caller falls back to the
/// short form rather than rendering a half-populated result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveResponse {
    #[serde(default)]
    pub specs: Vec<ArchivedSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dated_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_created: Option<bool>,
    #[serde(default)]
    pub archived_discussions: Vec<ArchivedDiscussion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_recorded: Option<bool>,
}

/// One canonical capability the archive updated, with the delta counts the
/// engine applied to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedSpec {
    pub capability: String,
    #[serde(default)]
    pub added: usize,
    #[serde(default)]
    pub modified: usize,
    #[serde(default)]
    pub removed: usize,
    #[serde(default)]
    pub renamed: usize,
}

/// One source discussion archived along with the change: its slug and the
/// file name it landed under in the archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedDiscussion {
    pub slug: String,
    pub file: String,
}

/// `DELETE /changes/{name}` response — the discarded change and the source
/// discussions the discard unlinked (server-verb-api: discard 全語意).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscardResponse {
    #[serde(default)]
    pub change: String,
    #[serde(default)]
    pub unlinked_discussions: Vec<UnlinkedDiscussion>,
}

/// One source discussion the discard unlinked, with its status after unlinking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnlinkedDiscussion {
    pub slug: String,
    pub status: String,
}

/// `POST /changes/{name}/tasks/move` request — 1-based checkbox ordinals plus
/// the optional explicit side (absent = direction inference), mirroring the UI
/// moveTask signature.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MoveTaskRequest {
    pub from: usize,
    pub to: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<bool>,
}

/// `POST /changes/{name}/tasks/move` response — the moved task's post-move
/// description (prefixes already renumbered).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MoveTaskResponse {
    #[serde(default)]
    pub change: String,
    #[serde(default)]
    pub description: String,
}

/// `POST /discussions` request body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDiscussionRequest {
    pub topic: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// 討論型別（白名單由引擎裁決）；缺席時省略，舊 client 的請求體逐位元不變。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Free fields the record starts with, written with it; left out when there are none.
    #[serde(default, skip_serializing_if = "FreeFields::is_empty")]
    pub fields: FreeFields,
}

/// `POST /discussions` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDiscussionResponse {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub path: String,
}

/// `DELETE /discussions/{slug}` response (`force` travels as a query
/// parameter, mirroring the change-side DELETE).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscardDiscussionResponse {
    #[serde(default)]
    pub slug: String,
}

/// `POST /discussions/{slug}/link` and `/seal` request body: the change side
/// of the bind. `last` is read by `/seal` only — it marks the sealed change as
/// the final cut the conclusion planned and drops the record's hold flag;
/// `/link` never touches the discussion side and ignores it. Absent reads as
/// `false`, so an old client's body behaves as before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BindDiscussionRequest {
    pub change: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last: bool,
}

/// `POST /discussions/{slug}/link` and `/seal` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BindDiscussionResponse {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub change: String,
}

/// `PUT /discussions/{slug}/context` request body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetDiscussionContextRequest {
    pub content: String,
}

/// `POST /discussions/{slug}/rounds` request body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddDiscussionRoundRequest {
    pub mode: String,
    pub content: String,
}

/// `POST /discussions/{slug}/rounds` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddDiscussionRoundResponse {
    #[serde(default)]
    pub round: u64,
}

/// `POST /discussions/{slug}/conclude` request body. `hold` keeps the record live
/// past its conclusion — it still owes a change that does not exist yet — and its
/// absence reads as `false`, so an old client's body behaves exactly as before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConcludeDiscussionRequest {
    pub content: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hold: bool,
}

/// `POST /discussions/{slug}/conclude` response. A re-conclude flags the
/// discussion's already-reflected changes as stale; the empty list is the
/// ordinary case and reads the same as an old server's silence, so no
/// sentinel is needed. `autoArchived` appears only when the closing step
/// archived the record (its spun-out changes were all archived); its absence
/// reads the same as an old server's silence. `held` reports whether the record
/// carries the hold flag after this write, on the same terms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConcludeDiscussionResponse {
    #[serde(default)]
    pub restale_flagged: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_archived: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
}

/// `POST /discussions/{slug}/archive` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDiscussionResponse {
    #[serde(default)]
    pub archived_to: String,
}

/// `POST /discussions/{slug}/restore` response: the slug, and the name the
/// record had in the archive (no folder).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscussRestoreResponse {
    pub slug: String,
    pub restored_from: String,
}

/// `POST /discussions/{slug}/set-cut` request body: the cut's number as the
/// conclusion writes it (case and spaces do not matter), and every change of
/// the cut in order — at least one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscussSetCutRequest {
    pub cut: String,
    pub changes: Vec<String>,
}

/// `POST /discussions/{slug}/set-cut` response: the cut as the conclusion
/// writes it, the new list, the list it replaced, the names of the new list
/// not in `promoted_to`, and whether the record was written. A missing list
/// reads as empty. `changed` is required: a client that read a missing one as
/// false would report a write as "nothing to change".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscussSetCutResponse {
    pub slug: String,
    pub cut: String,
    #[serde(default)]
    pub changes: Vec<String>,
    #[serde(default)]
    pub previous_changes: Vec<String>,
    #[serde(default)]
    pub unpromoted: Vec<String>,
    pub changed: bool,
}

/// `PUT /language` request body: the whole LANGUAGE document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LanguageReplaceRequest {
    pub content: String,
}

/// `PUT /language` response: whether this call created a document that did
/// not exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LanguageReplaceResponse {
    pub created: bool,
}

/// `POST /discussions/{slug}/promote` request body. `last` marks the spun-out
/// change as the final cut the conclusion planned: the engine drops the record's
/// hold flag in the same write, so the last archive co-archives the record.
/// Absent reads as `false`, so an old client's body behaves as before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromoteDiscussionRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last: bool,
    /// Free fields of the change the promotion creates, written with it; left out when there are none.
    #[serde(default, skip_serializing_if = "FreeFields::is_empty")]
    pub fields: FreeFields,
}

/// `POST /discussions/{slug}/promote` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromoteDiscussionResponse {
    #[serde(default)]
    pub change: String,
}

/// `POST /changes/{name}/depends` request body: the prerequisites to declare,
/// or with `remove` to drop. Both fields always travel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetDependsRequest {
    pub on: Vec<String>,
    #[serde(default)]
    pub remove: bool,
}

/// `POST /changes/{name}/depends` response: the change's full `depends_on`
/// declaration after the write (the CLI `change depends --json` shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetDependsResponse {
    pub change: String,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

/// `POST /changes/{name}/rank` request body: the anchor change, which side of
/// it, and whether to move a change that already has a board rank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RankChangeRequest {
    pub anchor: String,
    /// `before` or `after`; the server refuses any other value as
    /// `invalid_argument`.
    pub position: String,
    #[serde(default)]
    pub force: bool,
}

/// `POST /changes/{name}/rank` response: the CLI `change rank --json` shape.
/// The rank value stays out — it is an internal order key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RankChangeResponse {
    pub change: String,
    pub anchor: String,
    pub position: String,
}

/// `POST /changes/{name}/in-progress` request body. An older client sends no
/// body at all; the mark then lands without a branch.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MarkInProgressRequest {
    /// The branch the client's checkout is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// `POST /changes/{name}/landed` request body: the commit the change's code
/// landed on, and optionally the change's branch (it replaces the recorded
/// one). The server stores both and checks their shape only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportLandedRequest {
    pub commit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// `POST /changes/{name}/landed` response: the CLI `change landed --json` shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportLandedResponse {
    pub change: String,
    pub commit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// `POST /changes/{name}/schema` request body: the schema to switch to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetSchemaRequest {
    pub schema: String,
}

/// `POST /changes/{name}/schema` response: the schema after the call, the one
/// before, whether the meta was written, and whether that write removed the
/// verify stamp (the CLI prints the same clearing line in both modes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetSchemaResponse {
    pub change: String,
    pub schema: String,
    pub previous: String,
    pub changed: bool,
    #[serde(default)]
    pub verify_stamp_cleared: bool,
}

/// 工單一輪的 wire 形狀——鏡射 CLI `review show --json`（審查站對外契約）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewRoundDto {
    pub index: u64,
    /// 結構化輪次的 phase token（discovery|validation）；legacy round 為 null。
    /// 刻意的 additive shape change——欄位恆出現、缺席以明確 null 表示。
    #[serde(default)]
    pub phase: Option<String>,
    /// 結構化輪次綁定的 frozen patch identity（`sha256:<hex>`）；legacy 為 null。
    #[serde(default)]
    pub patch_hash: Option<String>,
    /// discovery 輪記錄的套用規則；沒有記錄時為 null，舊 server 缺席同樣讀作 null。
    #[serde(default)]
    pub rules: Option<ReviewRulesDto>,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default)]
    pub findings: Vec<ReviewFindingDto>,
}

/// 一輪記錄的套用規則（鏡射 speclink-core 的 `ReviewConfig`）：baseline 為
/// extend|replace token，三個清單依嚴重度收錄規則原文。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewRulesDto {
    pub baseline: String,
    #[serde(default)]
    pub critical: Vec<String>,
    #[serde(default)]
    pub warning: Vec<String>,
    #[serde(default)]
    pub suggestion: Vec<String>,
}

/// 工單 findings 行的 wire 形狀（severity ∈ CRITICAL／WARNING／SUGGESTION）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFindingDto {
    pub severity: String,
    pub path: String,
    pub text: String,
}

/// `GET /changes/{name}/review` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewTicketResponse {
    pub change: String,
    pub rounds: Vec<ReviewRoundDto>,
    pub last_round: ReviewRoundDto,
    /// 工單文件原文全文，供人眼路徑印出與 fs 模式相同的文本。缺席是哨兵，
    /// 代表舊 server——呼叫端退回結構化摘要，不憑結構化欄位重組原文。
    /// 恆不進 `--json` payload：`--json` 的形狀由 ticket 組裝決定，與此無關。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// `POST /changes/{name}/review/rounds` request body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddReviewRoundRequest {
    pub content: String,
}

/// `POST /changes/{name}/review/rounds` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddReviewRoundResponse {
    #[serde(default)]
    pub round: u64,
}

/// `POST /changes/{name}/review/stamp` request body（design D4a）：指紋由
/// 工作樹持有者預算上 wire，server 不重算；`missing` 明示宣告聯集中已不存在
/// 的檔（工作樹持有者才知道），server 驗「scope ∪ missing ＝工單聯集且不相交」。
/// 欄位缺席讀作空清單——舊 client 不帶時即原本的嚴格集合相等。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StampReviewRequest {
    #[serde(default)]
    pub accept: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default)]
    pub scope: Vec<ReviewScopeEntryDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// The commit the client's checkout is on. Absent from an older client:
    /// the stamp then records none. The server checks its shape only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_commit: Option<String>,
}

/// `reviewed_scope` 清單項的 wire 形狀。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewScopeEntryDto {
    pub path: String,
    pub hash: String,
}

/// `POST /changes/{name}/review/stamp` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StampReviewResponse {
    pub change: String,
}

/// `POST /changes/{name}/stamps/carry` request body: what a checkout found
/// for every file the quality stamps cover, after a merge. The server reads no
/// code: it takes the fingerprints as given, and checks that the verdicts are
/// about the stamps and the open tickets it has now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CarryStampsRequest {
    /// The commit the checkout is on; the carried stamps record it.
    pub head_commit: String,
    pub stations: Vec<StationVerdictsDto>,
}

/// One station inside [`CarryStampsRequest`]: `review` or `verify`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StationVerdictsDto {
    pub station: String,
    /// The rounds of the open ticket the checkout read; absent when the
    /// station had none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_rounds: Option<u64>,
    pub files: Vec<FileVerdictDto>,
}

/// One file inside [`StationVerdictsDto`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileVerdictDto {
    pub path: String,
    /// `unchanged`, `rechecked`, `sameEdit` or `changed`.
    pub status: String,
    /// The fingerprint of the content now; absent when the file is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// The fingerprint the checkout read from the stamp; absent when the stamp
    /// does not cover the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded: Option<String>,
}

/// `POST /changes/{name}/stamps/carry` response. `state` is `unchanged`,
/// `carried` or `needsRecheck`; only `carried` wrote something.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CarryStampsResponse {
    pub change: String,
    pub state: String,
}

/// `DELETE /changes/{name}/review` response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiscardReviewResponse {
    pub change: String,
}

#[cfg(test)]
mod tests {
    use crate::command::*;

    #[test]
    fn the_claim_release_response_leaves_the_previous_holder_out_when_there_is_none() {
        // client-protocol「認領的識別與時間欄位及釋放回應」：released 必填、previousHolder 選填。
        let released = ClaimReleaseResponse { released: true, previous_holder: Some("Alice".into()) };
        assert_eq!(
            serde_json::to_value(&released).unwrap(),
            serde_json::json!({ "released": true, "previousHolder": "Alice" })
        );
        let nothing = ClaimReleaseResponse { released: false, previous_holder: None };
        assert_eq!(serde_json::to_value(&nothing).unwrap(), serde_json::json!({ "released": false }));
        let back: ClaimReleaseResponse = serde_json::from_str(r#"{"released":false}"#).expect("the key may be absent");
        assert_eq!(back, nothing);
        serde_json::from_str::<ClaimReleaseResponse>("{}").expect_err("released is required");
    }

    #[test]
    fn the_language_and_restore_shapes_are_camel_case_with_every_key_required() {
        // server-verb-api「詞彙文件寫入與討論搬回的端點」的線上形狀。
        let restored = DiscussRestoreResponse { slug: "talk".into(), restored_from: "2026-11-10-talk.md".into() };
        assert_eq!(
            serde_json::to_value(&restored).unwrap(),
            serde_json::json!({ "slug": "talk", "restoredFrom": "2026-11-10-talk.md" })
        );
        serde_json::from_str::<DiscussRestoreResponse>(r#"{"slug":"talk"}"#).expect_err("restoredFrom is required");
        let body: LanguageReplaceRequest = serde_json::from_str(r##"{"content":"# Language\n"}"##).unwrap();
        assert_eq!(body.content, "# Language\n");
        serde_json::from_str::<LanguageReplaceRequest>("{}").expect_err("content is required");
        assert_eq!(
            serde_json::to_value(LanguageReplaceResponse { created: true }).unwrap(),
            serde_json::json!({ "created": true })
        );
        serde_json::from_str::<LanguageReplaceResponse>("{}").expect_err("created is required");
    }

    #[test]
    fn the_set_cut_shapes_are_camel_case_a_missing_list_reads_empty_and_changed_is_required() {
        // server-verb-api「改寫結論一刀變更名稱的端點」的線上形狀。
        let body: DiscussSetCutRequest = serde_json::from_str(r#"{"cut":"cut 3","changes":["b","c"]}"#).unwrap();
        assert_eq!(body, DiscussSetCutRequest { cut: "cut 3".into(), changes: vec!["b".into(), "c".into()] });
        serde_json::from_str::<DiscussSetCutRequest>(r#"{"changes":["b"]}"#).expect_err("cut is required");
        let set = DiscussSetCutResponse {
            slug: "talk-a".into(),
            cut: "cut 3".into(),
            changes: vec!["b".into()],
            previous_changes: vec!["name-a".into()],
            unpromoted: vec![],
            changed: true,
        };
        assert_eq!(
            serde_json::to_value(&set).unwrap(),
            serde_json::json!({
                "slug": "talk-a", "cut": "cut 3", "changes": ["b"],
                "previousChanges": ["name-a"], "unpromoted": [], "changed": true,
            })
        );
        let sparse: DiscussSetCutResponse =
            serde_json::from_str(r#"{"slug":"talk-a","cut":"cut 3","changed":true}"#).unwrap();
        assert!(sparse.changes.is_empty() && sparse.previous_changes.is_empty() && sparse.unpromoted.is_empty());
        assert!(sparse.changed);
        // 沒有 `changed` 的回應不能讀成「沒有寫入」：解析失敗。
        serde_json::from_str::<DiscussSetCutResponse>(r#"{"slug":"talk-a","cut":"cut 3","changes":["b"]}"#)
            .expect_err("changed is required");
    }

    // --- free fields (host-free-fields; client-protocol「自由欄位的線上欄位與請求」) ---

    fn fields(pairs: &[(&str, &str)]) -> FreeFields {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_three_create_requests_carry_fields_and_leave_the_key_out_when_there_are_none() {
        let bodies = [
            serde_json::to_value(CreateChangeRequest {
                name: "demo".into(),
                schema: None,
                description: None,
                agent: None,
                from_discussion: None,
                last: false,
                fields: fields(&[("ticket", "PROJ-1")]),
            }),
            serde_json::to_value(CreateDiscussionRequest {
                topic: "T".into(),
                slug: None,
                kind: None,
                fields: fields(&[("ticket", "PROJ-1")]),
            }),
            serde_json::to_value(PromoteDiscussionRequest { name: None, last: false, fields: fields(&[("ticket", "PROJ-1")]) }),
        ];
        for body in bodies {
            assert_eq!(body.unwrap()["fields"], serde_json::json!({ "ticket": "PROJ-1" }));
        }
        // 沒有欄位：請求體和這個欄位出現之前逐位元相同；舊用戶端的請求體照樣讀得進來。
        let plain = CreateChangeRequest {
            name: "demo".into(),
            schema: None,
            description: None,
            agent: None,
            from_discussion: None,
            last: false,
            fields: FreeFields::new(),
        };
        assert_eq!(serde_json::to_string(&plain).unwrap(), r#"{"name":"demo"}"#);
        let old: CreateChangeRequest = serde_json::from_str(r#"{"name":"demo"}"#).unwrap();
        assert!(old.fields.is_empty());
        let old: CreateDiscussionRequest = serde_json::from_str(r#"{"topic":"T"}"#).unwrap();
        assert!(old.fields.is_empty());
        let old: PromoteDiscussionRequest = serde_json::from_str("{}").unwrap();
        assert!(old.fields.is_empty());
        assert_eq!(serde_json::to_string(&old).unwrap(), "{}");
    }

    #[test]
    fn a_field_value_that_is_not_a_string_is_not_a_create_request() {
        assert!(serde_json::from_str::<CreateChangeRequest>(r#"{"name":"demo","fields":{"n":1}}"#).is_err());
        assert!(serde_json::from_str::<SetFieldsRequest>(r#"{"set":{"n":true}}"#).is_err());
    }

    #[test]
    fn the_field_write_request_has_two_optional_parts_and_the_response_always_has_fields() {
        let req: SetFieldsRequest = serde_json::from_str(r#"{"set":{"a":"1"},"unset":["b"]}"#).unwrap();
        assert_eq!(req, SetFieldsRequest { set: fields(&[("a", "1")]), unset: vec!["b".into()] });
        let empty: SetFieldsRequest = serde_json::from_str("{}").unwrap();
        assert!(empty.set.is_empty() && empty.unset.is_empty());
        let only_unset = SetFieldsRequest { set: FreeFields::new(), unset: vec!["b".into()] };
        assert_eq!(serde_json::to_string(&only_unset).unwrap(), r#"{"unset":["b"]}"#);

        let none = SetFieldsResponse::default();
        assert_eq!(serde_json::to_string(&none).unwrap(), r#"{"fields":{},"changed":[]}"#);
        let some = SetFieldsResponse { fields: fields(&[("a", "1")]), changed: vec!["a".into()] };
        assert_eq!(serde_json::to_string(&some).unwrap(), r#"{"fields":{"a":"1"},"changed":["a"]}"#);
        // 只有 fields 的回應（較舊的 Server）也讀得進來。
        let old: SetFieldsResponse = serde_json::from_str(r#"{"fields":{"a":"1"}}"#).unwrap();
        assert!(old.changed.is_empty());
    }

    #[test]
    fn create_change_request_round_trips_in_camel_case() {
        let req = CreateChangeRequest {
            name: "add-rate-limit".into(),
            schema: Some("spec-driven".into()),
            description: None,
            agent: Some("claude".into()),
            from_discussion: Some("auth-scope".into()),
            last: false,
            fields: Default::default(),
        };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["name"], "add-rate-limit");
        assert_eq!(json["fromDiscussion"], "auth-scope");
        assert_eq!(json["agent"], "claude");
        assert!(
            json.get("description").is_none(),
            "absent optional fields are omitted: {json}"
        );
        let back: CreateChangeRequest = serde_json::from_value(json).unwrap();
        assert_eq!(back, req);
    }

    #[test]
    fn spin_out_requests_carry_last_only_when_true() {
        // 三條轉出路徑的請求：last 缺席即 false（舊 client 打新 server 行為不變）、
        // false 不出鍵（body 與本變更前逐位元相同）、true 才出鍵。
        let bare: PromoteDiscussionRequest = serde_json::from_str("{}").unwrap();
        assert!(!bare.last, "promote 缺席即 false");
        let off = PromoteDiscussionRequest { name: Some("cut-b".into()), last: false, fields: Default::default() };
        assert_eq!(serde_json::to_string(&off).unwrap(), r#"{"name":"cut-b"}"#);
        let on = PromoteDiscussionRequest { name: None, last: true, fields: Default::default() };
        assert_eq!(serde_json::to_string(&on).unwrap(), r#"{"last":true}"#);

        let bare: CreateChangeRequest = serde_json::from_str(r#"{"name":"demo"}"#).unwrap();
        assert!(!bare.last, "create change 缺席即 false");
        let off = CreateChangeRequest {
            name: "demo".into(),
            schema: None,
            description: None,
            agent: None,
            from_discussion: Some("alpha".into()),
            last: false,
            fields: Default::default(),
        };
        assert_eq!(
            serde_json::to_string(&off).unwrap(),
            r#"{"name":"demo","fromDiscussion":"alpha"}"#
        );
        let on = CreateChangeRequest { last: true, ..off };
        assert_eq!(
            serde_json::to_string(&on).unwrap(),
            r#"{"name":"demo","fromDiscussion":"alpha","last":true}"#
        );

        let bare: BindDiscussionRequest = serde_json::from_str(r#"{"change":"demo"}"#).unwrap();
        assert!(!bare.last, "bind 缺席即 false");
        let off = BindDiscussionRequest { change: "demo".into(), last: false };
        assert_eq!(serde_json::to_string(&off).unwrap(), r#"{"change":"demo"}"#);
        let on = BindDiscussionRequest { change: "demo".into(), last: true };
        assert_eq!(serde_json::to_string(&on).unwrap(), r#"{"change":"demo","last":true}"#);
    }

    #[test]
    fn create_change_response_tolerates_server_extras_being_absent() {
        let resp: CreateChangeResponse =
            serde_json::from_str(r#"{"name":"demo"}"#).unwrap();
        assert_eq!(resp.name, "demo");
        assert_eq!(resp.schema, None);
        let full: CreateChangeResponse = serde_json::from_str(
            r#"{"name":"demo","schema":"spec-driven","repo":"backend","lifecycle":"drafting"}"#,
        )
        .unwrap();
        assert_eq!(full.schema.as_deref(), Some("spec-driven"));
        assert_eq!(full.lifecycle.as_deref(), Some("drafting"));
    }

    #[test]
    fn review_round_dto_carries_nullable_phase_and_patch_hash() {
        // review-station spec「審查工單的讀取」：rounds[] 增列 phase／patchHash
        // string|null；legacy payload（無兩欄）解析為 None、序列化為明確 null。
        let structured: ReviewRoundDto = serde_json::from_str(
            r#"{"index":1,"scope":["src/lib.rs"],"findings":[],"phase":"discovery","patchHash":"sha256:aa"}"#,
        )
        .unwrap();
        let json = serde_json::to_value(&structured).unwrap();
        assert_eq!(json["phase"], "discovery");
        assert_eq!(json["patchHash"], "sha256:aa");

        let legacy: ReviewRoundDto =
            serde_json::from_str(r#"{"index":1,"scope":[],"findings":[]}"#).unwrap();
        let json = serde_json::to_value(&legacy).unwrap();
        assert!(
            json.as_object().unwrap().get("phase").is_some_and(serde_json::Value::is_null),
            "phase must serialize as explicit null: {json}"
        );
        assert!(
            json.as_object().unwrap().get("patchHash").is_some_and(serde_json::Value::is_null),
            "patchHash must serialize as explicit null: {json}"
        );
    }

    #[test]
    fn review_round_dto_rules_are_nullable_and_absent_on_old_servers() {
        // review-station spec「審查工單的讀取」：rounds[] 增列 rules object|null；
        // 舊 server 的 payload（無 rules）解析為 None、序列化為明確 null。
        let old: ReviewRoundDto =
            serde_json::from_str(r#"{"index":1,"scope":[],"findings":[]}"#).unwrap();
        assert_eq!(old.rules, None);
        let json = serde_json::to_value(&old).unwrap();
        assert!(
            json.as_object().unwrap().get("rules").is_some_and(serde_json::Value::is_null),
            "rules must serialize as explicit null: {json}"
        );

        let wire = serde_json::json!({
            "baseline": "extend",
            "critical": ["所有 SQL 一律用參數化查詢，不得用字串拼接"],
            "warning": [],
            "suggestion": ["偏好以提早返回取代深層巢狀"],
        });
        let with: ReviewRoundDto = serde_json::from_value(serde_json::json!({
            "index": 1, "scope": [], "findings": [], "rules": wire,
        }))
        .unwrap();
        assert_eq!(
            with.rules,
            Some(ReviewRulesDto {
                baseline: "extend".into(),
                critical: vec!["所有 SQL 一律用參數化查詢，不得用字串拼接".into()],
                warning: vec![],
                suggestion: vec!["偏好以提早返回取代深層巢狀".into()],
            })
        );
        assert_eq!(serde_json::to_value(&with).unwrap()["rules"], wire);
    }

    #[test]
    fn put_artifact_shapes_round_trip() {
        let req = PutArtifactRequest { content: "## Why\n".into(), new_capability: None };
        assert_eq!(
            serde_json::to_string(&req).unwrap(),
            r###"{"content":"## Why\n"}"###,
            "request body is exactly the content envelope"
        );
        let resp: PutArtifactResponse =
            serde_json::from_str(r#"{"artifact":"design","version":8}"#).unwrap();
        assert_eq!(resp.artifact, "design");
        assert_eq!(resp.version, 8);
    }

    // --- remote-archive-flags：文件寫入請求帶新 capability 的確認 ---

    #[test]
    fn put_artifact_says_whether_the_writer_declares_a_new_capability() {
        for declared in [true, false] {
            let req = PutArtifactRequest { content: "x".into(), new_capability: Some(declared) };
            let wire = serde_json::json!({ "content": "x", "newCapability": declared });
            assert_eq!(serde_json::to_value(&req).unwrap(), wire);
            assert_eq!(serde_json::from_value::<PutArtifactRequest>(wire).unwrap(), req);
        }
        // Absent is its own state: the sender declares nothing.
        let absent: PutArtifactRequest = serde_json::from_str(r#"{"content":"x"}"#).unwrap();
        assert_eq!(absent.new_capability, None);
        assert_eq!(serde_json::to_string(&absent).unwrap(), r#"{"content":"x"}"#);
        // Present and not a boolean is not that shape: it never reads as absent.
        for wrong in [r#""no""#, "0", "null", "[]"] {
            let body = format!(r#"{{"content":"x","newCapability":{wrong}}}"#);
            assert!(serde_json::from_str::<PutArtifactRequest>(&body).is_err(), "{body}");
        }
    }

    #[test]
    fn task_done_request_omits_empty_touched_files() {
        let empty = TaskDoneRequest { touched_files: vec![], head_commit: None };
        assert_eq!(
            serde_json::to_string(&empty).unwrap(),
            "{}",
            "empty attribution serializes as the bare object, matching the current body"
        );
        let some = TaskDoneRequest {
            touched_files: vec!["src/lib.rs".into()],
            head_commit: Some("0123456789012345678901234567890123456789".into()),
        };
        let json = serde_json::to_value(&some).unwrap();
        assert_eq!(json["touchedFiles"][0], "src/lib.rs");
        assert_eq!(json["headCommit"], "0123456789012345678901234567890123456789");
        let back: TaskDoneRequest = serde_json::from_value(json).unwrap();
        assert_eq!(back, some);
    }

    #[test]
    fn task_responses_default_their_flags() {
        let done: TaskDoneResponse =
            serde_json::from_str(r#"{"taskDesc":"1.1 First"}"#).unwrap();
        assert_eq!(done.task_desc, "1.1 First");
        assert!(!done.already_done);
        let dup: TaskDoneResponse =
            serde_json::from_str(r#"{"taskDesc":"1.1 First","alreadyDone":true}"#).unwrap();
        assert!(dup.already_done);
        let undone: TaskUndoneResponse =
            serde_json::from_str(r#"{"taskDesc":"1.1 First","alreadyUndone":true}"#).unwrap();
        assert!(undone.already_undone);
    }

    #[test]
    fn archive_response_lists_updated_capabilities() {
        let resp: ArchiveResponse = serde_json::from_str(
            r#"{"specs":[{"capability":"user-auth"},{"capability":"rate-limit"}]}"#,
        )
        .unwrap();
        let caps: Vec<&str> = resp.specs.iter().map(|s| s.capability.as_str()).collect();
        assert_eq!(caps, ["user-auth", "rate-limit"]);
        let empty: ArchiveResponse = serde_json::from_str("{}").unwrap();
        assert!(empty.specs.is_empty(), "specs defaults to empty");
    }

    /// 舊 server 的回應形狀（只有 capability、無任何新欄位）仍反序列化成功，
    /// 新欄位一律取缺席預設——datedName 是新舊 server 的哨兵。
    #[test]
    fn archive_response_defaults_every_added_field() {
        let legacy: ArchiveResponse =
            serde_json::from_str(r#"{"specs":[{"capability":"user-auth"}]}"#).unwrap();
        assert_eq!(legacy.dated_name, None, "datedName absent marks an old server");
        assert_eq!(legacy.snapshot_created, None);
        assert_eq!(legacy.evidence_recorded, None);
        assert!(legacy.archived_discussions.is_empty());
        let spec = &legacy.specs[0];
        assert_eq!((spec.added, spec.modified, spec.removed, spec.renamed), (0, 0, 0, 0));

        let bare: ArchiveResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(bare.dated_name, None);
        assert!(bare.archived_discussions.is_empty());
    }

    /// 新 server 的完整回應：欄位名 camelCase，round-trip 後等值。
    #[test]
    fn archive_response_full_outcome_round_trips_in_camel_case() {
        let resp = ArchiveResponse {
            specs: vec![ArchivedSpec {
                capability: "user-auth".into(),
                added: 2,
                modified: 1,
                removed: 0,
                renamed: 3,
            }],
            dated_name: Some("2026-08-07-add-auth".into()),
            snapshot_created: Some(true),
            archived_discussions: vec![ArchivedDiscussion {
                slug: "auth-scope".into(),
                file: "2026-08-07-auth-scope.md".into(),
            }],
            evidence_recorded: Some(false),
        };
        let json = serde_json::to_value(&resp).unwrap();
        assert_eq!(json["datedName"], "2026-08-07-add-auth");
        assert_eq!(json["snapshotCreated"], true);
        assert_eq!(json["evidenceRecorded"], false);
        assert_eq!(json["archivedDiscussions"][0]["slug"], "auth-scope");
        assert_eq!(json["archivedDiscussions"][0]["file"], "2026-08-07-auth-scope.md");
        assert_eq!(json["specs"][0]["renamed"], 3);
        let back: ArchiveResponse = serde_json::from_value(json).unwrap();
        assert_eq!(back, resp);
    }

    /// 工單原文欄位：舊 server 不帶（缺席即哨兵），新 server 帶全文。
    #[test]
    fn review_ticket_response_content_is_optional() {
        let round = ReviewRoundDto {
            index: 1,
            phase: None,
            patch_hash: None,
            rules: None,
            scope: vec![],
            findings: vec![],
        };
        let legacy: ReviewTicketResponse = serde_json::from_value(serde_json::json!({
            "change": "demo",
            "rounds": [],
            "lastRound": round,
        }))
        .unwrap();
        assert_eq!(legacy.content, None, "content absent marks an old server");

        let full = ReviewTicketResponse {
            change: "demo".into(),
            rounds: vec![round.clone()],
            last_round: round,
            content: Some("# Review — demo\n\nRound 1\n".into()),
        };
        let json = serde_json::to_value(&full).unwrap();
        assert_eq!(json["content"], "# Review — demo\n\nRound 1\n");
        let back: ReviewTicketResponse = serde_json::from_value(json).unwrap();
        assert_eq!(back, full);
    }

    #[test]
    fn discussion_write_shapes_round_trip_in_camel_case() {
        let round = AddDiscussionRoundRequest {
            mode: "assumptions".into(),
            content: "…".into(),
        };
        let json = serde_json::to_value(&round).unwrap();
        assert_eq!(json["mode"], "assumptions");
        let round_resp: AddDiscussionRoundResponse =
            serde_json::from_str(r#"{"round":3}"#).unwrap();
        assert_eq!(round_resp.round, 3);

        let created: CreateDiscussionResponse = serde_json::from_str(
            r#"{"slug":"auth-scope","topic":"Auth scope","path":"discussions/auth-scope.md"}"#,
        )
        .unwrap();
        assert_eq!(created.slug, "auth-scope");

        let archived: ArchiveDiscussionResponse =
            serde_json::from_str(r#"{"archivedTo":"discussions/archive/auth-scope.md"}"#).unwrap();
        assert_eq!(archived.archived_to, "discussions/archive/auth-scope.md");

        let promote_none = PromoteDiscussionRequest { name: None, last: false, fields: Default::default() };
        assert_eq!(
            serde_json::to_string(&promote_none).unwrap(),
            "{}",
            "promote without an explicit name posts the bare object"
        );
        let promoted: PromoteDiscussionResponse =
            serde_json::from_str(r#"{"change":"add-auth"}"#).unwrap();
        assert_eq!(promoted.change, "add-auth");

        // 舊 server 的裸 Ack 對呼叫端一律代表「已移除」，缺席因此讀作 true。
        let legacy_removed: InProgressRemoveResponse = serde_json::from_str("{}").unwrap();
        assert!(legacy_removed.removed);
        let noop: InProgressRemoveResponse =
            serde_json::from_str(r#"{"removed":false}"#).unwrap();
        assert!(!noop.removed);

        let concluded: ConcludeDiscussionResponse = serde_json::from_str("{}").unwrap();
        assert!(
            concluded.restale_flagged.is_empty(),
            "an old server's silence reads as nothing flagged"
        );
        let restaled: ConcludeDiscussionResponse =
            serde_json::from_str(r#"{"restaleFlagged":["add-auth","add-billing"]}"#).unwrap();
        assert_eq!(restaled.restale_flagged, ["add-auth", "add-billing"]);
    }

    #[test]
    fn conclude_discussion_hold_is_optional_and_false_stays_off_the_wire() {
        // 請求：缺席即 false（舊 client 打新 server 行為不變）、false 不出鍵。
        let bare: ConcludeDiscussionRequest =
            serde_json::from_str(r#"{"content":"**Decision**: done"}"#).unwrap();
        assert!(!bare.hold, "缺席即 false");

        let off = ConcludeDiscussionRequest { content: "x".into(), hold: false };
        assert_eq!(
            serde_json::to_string(&off).unwrap(),
            r#"{"content":"x"}"#,
            "false 不出鍵，請求 body 與舊 client 逐位元相同"
        );

        let on = ConcludeDiscussionRequest { content: "x".into(), hold: true };
        assert_eq!(serde_json::to_string(&on).unwrap(), r#"{"content":"x","hold":true}"#);
    }

    #[test]
    fn conclude_discussion_held_tolerates_absence_and_emits_only_when_true() {
        // 回應：空物件（舊 server 的沉默）讀作 held false；true 才出鍵。
        let legacy: ConcludeDiscussionResponse = serde_json::from_str("{}").unwrap();
        assert!(!legacy.held, "舊 server 的沉默讀作未保留");
        assert!(legacy.restale_flagged.is_empty());

        let held = ConcludeDiscussionResponse {
            restale_flagged: Vec::new(),
            auto_archived: false,
            held: true,
        };
        let json = serde_json::to_string(&held).unwrap();
        assert!(json.contains(r#""held":true"#), "held 為 true 時出鍵: {json}");
    }

    #[test]
    fn create_discussion_request_slug_is_optional_and_camel_case() {
        let bare = CreateDiscussionRequest { topic: "看板搜尋列".into(), slug: None, kind: None, fields: Default::default() };
        assert_eq!(
            serde_json::to_string(&bare).unwrap(),
            r#"{"topic":"看板搜尋列"}"#,
            "absent slug is omitted so request bodies stay byte-identical to old clients'"
        );

        let with_slug = CreateDiscussionRequest {
            topic: "看板搜尋列".into(),
            slug: Some("board-search-bar".into()),
            kind: None,
            fields: Default::default(),
        };
        let json = serde_json::to_value(&with_slug).unwrap();
        assert_eq!(json["slug"], "board-search-bar");
        let back: CreateDiscussionRequest = serde_json::from_value(json).unwrap();
        assert_eq!(back, with_slug);

        let legacy: CreateDiscussionRequest =
            serde_json::from_str(r#"{"topic":"Auth scope"}"#).unwrap();
        assert_eq!(legacy.slug, None, "old payloads without slug still deserialize");
    }

    #[test]
    fn review_shapes_round_trip_in_camel_case() {
        // D4a wire 契約：lastRound 為 camelCase；stamp 請求載明 accept／agent／scope。
        let round = ReviewRoundDto {
            index: 2,
            phase: Some("validation".into()),
            patch_hash: Some(format!("sha256:{}", "a".repeat(64))),
            rules: None,
            scope: vec!["src/lib.rs".into()],
            findings: vec![ReviewFindingDto {
                severity: "WARNING".into(),
                path: "src/lib.rs".into(),
                text: "possible Feature Envy".into(),
            }],
        };
        let resp = ReviewTicketResponse {
            change: "demo".into(),
            rounds: vec![round.clone()],
            last_round: round,
            content: None,
        };
        let json = serde_json::to_value(&resp).unwrap();
        assert!(json.get("lastRound").is_some(), "camelCase lastRound: {json}");
        assert_eq!(json["rounds"][0]["findings"][0]["severity"], "WARNING");
        let back: ReviewTicketResponse = serde_json::from_value(json).unwrap();
        assert_eq!(back, resp);

        let req = StampReviewRequest {
            accept: true,
            agent: Some("claude".into()),
            scope: vec![ReviewScopeEntryDto { path: "src/lib.rs".into(), hash: "abc".into() }],
            missing: vec!["src/gone.rs".into()],
            head_commit: None,
        };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["scope"][0]["path"], "src/lib.rs");
        assert_eq!(json["missing"][0], "src/gone.rs");
        let back: StampReviewRequest = serde_json::from_value(json).unwrap();
        assert_eq!(back, req);
        // 省略欄位的預設：accept=false、scope=[]、missing=[]（GET 後空輪蓋章的
        // 最小請求；舊 client 不帶 missing 即原嚴格集合相等）。
        let minimal: StampReviewRequest = serde_json::from_str("{}").unwrap();
        assert!(!minimal.accept);
        assert!(minimal.scope.is_empty());
        assert!(minimal.missing.is_empty());
    }

    #[test]
    fn set_depends_request_serializes_on_and_remove() {
        // 規格「依賴寫入請求與回應」Scenario「請求序列化」。
        let req = SetDependsRequest {
            on: vec!["add-a".into(), "add-c".into()],
            remove: false,
        };
        assert_eq!(
            serde_json::to_string(&req).unwrap(),
            r#"{"on":["add-a","add-c"],"remove":false}"#
        );
        let back: SetDependsRequest =
            serde_json::from_str(r#"{"on":["add-a","add-c"],"remove":false}"#).unwrap();
        assert_eq!(back, req);
    }

    #[test]
    fn set_depends_response_carries_the_full_declaration_in_camel_case() {
        let resp: SetDependsResponse =
            serde_json::from_str(r#"{"change":"add-b","dependsOn":["add-a"]}"#).unwrap();
        assert_eq!(resp.change, "add-b");
        assert_eq!(resp.depends_on, ["add-a"]);
        assert_eq!(
            serde_json::to_value(&resp).unwrap(),
            serde_json::json!({ "change": "add-b", "dependsOn": ["add-a"] })
        );
        // 移除到空的回應：舊寫法省略陣列時讀作空清單。
        let emptied: SetDependsResponse = serde_json::from_str(r#"{"change":"add-b"}"#).unwrap();
        assert!(emptied.depends_on.is_empty());
    }

    #[test]
    fn rank_change_request_and_response_travel_in_camel_case() {
        // 規格「排序請求與回應」：請求三個欄位、force 缺席讀作 false；回應三個欄位、不含順序鍵。
        let req = RankChangeRequest { anchor: "a".into(), position: "before".into(), force: true };
        assert_eq!(
            serde_json::to_value(&req).unwrap(),
            serde_json::json!({ "anchor": "a", "position": "before", "force": true })
        );
        let bare: RankChangeRequest = serde_json::from_str(r#"{"anchor":"a","position":"after"}"#).unwrap();
        assert!(!bare.force, "an absent force reads as false");
        let resp = RankChangeResponse { change: "c".into(), anchor: "a".into(), position: "before".into() };
        assert_eq!(
            serde_json::to_value(&resp).unwrap(),
            serde_json::json!({ "change": "c", "anchor": "a", "position": "before" })
        );
        let back: RankChangeResponse = serde_json::from_str(r#"{"change":"c","anchor":"a","position":"before"}"#).unwrap();
        assert_eq!(back, resp);
    }

    #[test]
    fn set_schema_request_and_response_travel_in_camel_case() {
        // 規格「變更 schema 寫入端點」：請求 `{ schema }`，回應五個欄位。
        let req = SetSchemaRequest { schema: "no-spec-change".into() };
        assert_eq!(serde_json::to_string(&req).unwrap(), r#"{"schema":"no-spec-change"}"#);
        let resp: SetSchemaResponse = serde_json::from_str(
            r#"{"change":"tidy","schema":"no-spec-change","previous":"spec-driven","changed":true,"verifyStampCleared":true}"#,
        )
        .unwrap();
        assert!(resp.changed && resp.verify_stamp_cleared);
        assert_eq!(
            serde_json::to_value(&resp).unwrap(),
            serde_json::json!({
                "change": "tidy",
                "schema": "no-spec-change",
                "previous": "spec-driven",
                "changed": true,
                "verifyStampCleared": true,
            })
        );
        // 少了清章欄位的回應讀作沒有清章。
        let bare: SetSchemaResponse = serde_json::from_str(
            r#"{"change":"tidy","schema":"spec-driven","previous":"spec-driven","changed":false}"#,
        )
        .unwrap();
        assert!(!bare.verify_stamp_cleared);
    }

    #[test]
    fn command_dtos_export_json_schema() {
        for (name, schema) in [
            ("CreateChangeRequest", schemars::schema_for!(CreateChangeRequest)),
            ("PutArtifactRequest", schemars::schema_for!(PutArtifactRequest)),
            ("PutArtifactResponse", schemars::schema_for!(PutArtifactResponse)),
            ("TaskDoneRequest", schemars::schema_for!(TaskDoneRequest)),
            ("ArchiveResponse", schemars::schema_for!(ArchiveResponse)),
            ("ReviewTicketResponse", schemars::schema_for!(ReviewTicketResponse)),
            ("StampReviewRequest", schemars::schema_for!(StampReviewRequest)),
        ] {
            let text = serde_json::to_string(&schema)
                .unwrap_or_else(|e| panic!("{name} schema must serialize: {e}"));
            assert!(text.contains("properties"), "{name} schema has properties: {text}");
        }
        let create = serde_json::to_string(&schemars::schema_for!(CreateChangeRequest)).unwrap();
        assert!(
            create.contains("fromDiscussion"),
            "schema fields are camelCase: {create}"
        );
        let archive = serde_json::to_string(&schemars::schema_for!(ArchiveResponse)).unwrap();
        for field in ["datedName", "snapshotCreated", "archivedDiscussions", "evidenceRecorded"] {
            assert!(archive.contains(field), "archive schema exposes {field}: {archive}");
        }
        let ticket = serde_json::to_string(&schemars::schema_for!(ReviewTicketResponse)).unwrap();
        assert!(ticket.contains("content"), "ticket schema exposes content: {ticket}");
    }

    // --- station-status-and-landing：落地回報、蓋章的 headCommit、開工的 branch ---

    #[test]
    fn a_landing_report_request_needs_a_commit_and_takes_an_optional_branch() {
        let req: ReportLandedRequest = serde_json::from_str(r#"{"commit":"0123456"}"#).unwrap();
        assert_eq!((req.commit.as_str(), req.branch), ("0123456", None));
        assert!(serde_json::from_str::<ReportLandedRequest>(r#"{"branch":"x"}"#).is_err(), "commit is required");
        let req = ReportLandedRequest { commit: "0123456".into(), branch: Some("speclink/demo".into()) };
        assert_eq!(
            serde_json::to_value(&req).unwrap(),
            serde_json::json!({ "commit": "0123456", "branch": "speclink/demo" })
        );
        let res = ReportLandedResponse { change: "demo".into(), commit: "0123456".into(), branch: None };
        assert_eq!(serde_json::to_value(&res).unwrap(), serde_json::json!({ "change": "demo", "commit": "0123456" }));
    }

    #[test]
    fn a_stamp_request_takes_an_optional_head_commit() {
        let old: StampReviewRequest = serde_json::from_str(r#"{"scope":[]}"#).unwrap();
        assert!(old.head_commit.is_none());
        assert!(serde_json::to_value(&old).unwrap().get("headCommit").is_none(), "absent is not serialized");
        let new: StampReviewRequest = serde_json::from_str(r#"{"scope":[],"headCommit":"0123456789ab"}"#).unwrap();
        assert_eq!(new.head_commit.as_deref(), Some("0123456789ab"));
    }

    #[test]
    fn an_in_progress_request_takes_an_optional_branch() {
        let old: MarkInProgressRequest = serde_json::from_str("{}").unwrap();
        assert!(old.branch.is_none());
        assert_eq!(serde_json::to_value(&old).unwrap(), serde_json::json!({}));
        let new: MarkInProgressRequest = serde_json::from_str(r#"{"branch":"feature/x"}"#).unwrap();
        assert_eq!(new.branch.as_deref(), Some("feature/x"));
    }

    // --- remote-stale-stamp-guard：沿用章的請求與回應 ---

    #[test]
    fn a_carry_request_is_camel_case_and_leaves_out_what_it_does_not_have() {
        // client-protocol「沿用章的請求與回應」：Scenario「已經刪除的檔」「沒有未結工單的站」。
        let file = |path: &str, status: &str, hash: Option<&str>, recorded: Option<&str>| FileVerdictDto {
            path: path.into(),
            status: status.into(),
            hash: hash.map(str::to_string),
            recorded: recorded.map(str::to_string),
        };
        let request = CarryStampsRequest {
            head_commit: "0123456789ab".into(),
            stations: vec![
                StationVerdictsDto {
                    station: "review".into(),
                    ticket_rounds: Some(1),
                    files: vec![
                        file("src/gone.rs", "rechecked", None, Some("aa")),
                        file("src/new.rs", "changed", Some("bb"), None),
                    ],
                },
                StationVerdictsDto { station: "verify".into(), ticket_rounds: None, files: vec![] },
            ],
        };
        let json = serde_json::json!({
            "headCommit": "0123456789ab",
            "stations": [
                {
                    "station": "review",
                    "ticketRounds": 1,
                    "files": [
                        { "path": "src/gone.rs", "status": "rechecked", "recorded": "aa" },
                        { "path": "src/new.rs", "status": "changed", "hash": "bb" },
                    ],
                },
                { "station": "verify", "files": [] },
            ],
        });
        assert_eq!(serde_json::to_value(&request).unwrap(), json);
        assert_eq!(serde_json::from_value::<CarryStampsRequest>(json).unwrap(), request);
    }

    #[test]
    fn a_carry_request_without_a_required_key_does_not_parse() {
        // 少了站或檔案清單讀成「沒有」，會變成少核對一站。
        for text in [
            r#"{"stations":[]}"#,
            r#"{"headCommit":"0123456"}"#,
            r#"{"headCommit":"0123456","stations":[{"station":"review"}]}"#,
            r#"{"headCommit":"0123456","stations":[{"files":[]}]}"#,
            r#"{"headCommit":"0123456","stations":[{"station":"review","files":[{"path":"a"}]}]}"#,
        ] {
            serde_json::from_str::<CarryStampsRequest>(text).expect_err(text);
        }
    }

    #[test]
    fn a_carry_response_has_the_change_and_the_state_and_takes_later_fields() {
        let response = CarryStampsResponse { change: "demo".into(), state: "carried".into() };
        assert_eq!(serde_json::to_value(&response).unwrap(), serde_json::json!({ "change": "demo", "state": "carried" }));
        let later: CarryStampsResponse =
            serde_json::from_str(r#"{"change":"demo","state":"carried","laterField":1}"#).unwrap();
        assert_eq!(later, response);
        let schema = serde_json::to_string(&schemars::schema_for!(CarryStampsRequest)).unwrap();
        for field in ["headCommit", "ticketRounds", "recorded"] {
            assert!(schema.contains(field), "the schema has {field}: {schema}");
        }
    }
}
