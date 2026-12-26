//! remote runtime 的 token 生命週期（design 決策 4「token 生命週期與 401 語意」；
//! 規格「token 換發全程 Rust 側且 401 語意固定」）。
//!
//! per-connection TokenManager：bearer（access token 或 PAT）只在 Rust 記憶體；
//! 請求前無 bearer 即以 Keychain refresh credential 換發（rotation 新 refresh
//! credential 由 refresh_connection 立即回寫）、無 refresh credential 則以 PAT
//! 為 bearer；任何請求 401 → 換發一次 → 重試一次 → 仍 401 即進入 needs-reauth
//! 狀態——TS 只見布林與繁中訊息，後續操作直接回拒絕錯誤、不再打 server。
//! access token 的過期採反應式 401 路徑處理（規格「過期自動換發、使用者無感」
//! 的可觀察契約相同），不另外追蹤 expires_in。

use crate::connections::RefreshFailure;
use crate::event_manager::AccessState;
use speclink_remote::credentials::{CredentialKind, CredentialStore};
use serde::Serialize;
use speclink_core::workspace::{Workspace, DEFAULT_SPEC_DIR, LEGACY_SPEC_DIR};
use speclink_desktop_core::settings::{
    read_workflow_settings_from_text, rewrite_remote_workflow_fields_text, rewrite_workflow_content_text,
    AppSettings, ContentEdit, WorkflowPolicyFields, WorkflowSettings,
};
use speclink_protocol::binding::BindingResponse;
use speclink_protocol::command::{
    ArchiveDiscussionResponse, ArchiveResponse, ClaimResponse, PromoteDiscussionResponse,
    ReviewTicketResponse,
};
use speclink_protocol::events::TransportKind;
use speclink_remote::events::StreamUrl;
use speclink_protocol::query::{
    ArchivedItem, ArtifactContent, BoardOrderDoc, ChangeStatus, ChangeSummary,
    DiscussionCut, DiscussionInfo, ImportBundle,
    ImportReportResponse, ImportScope, ListSpecsResponse,
    PlanChangeEntry, PlanResponse, PlanUnpromotedCut, ScopeBundle, ScopesResponse, SearchResponse,
    ShowDiscussionResponse, SpecDocumentResponse, SpecSummary, StationOutcome, StationState,
};
use speclink_core::model::ReviewedScopeEntry;
use speclink_core::station::{ArchivedOutcome, Station, StationId, REVIEW, VERIFY};
use speclink_desktop_core::query::{
    archived_status_str, put_station_fields, station_by_noun, station_view, ticket_json_from_text, StationView,
};
use speclink_core::config::AppConfig;
use speclink_core::init::ToolSelection;
use speclink_protocol::skills::{SkillsRequest, SkillsResponse};
use speclink_host::transfer::{
    first_version_report, from_first_version, local_documents, FIRST_VERSION, UNSUPPORTED_VERSION,
};
use speclink_remote::client::{ArchiveFlags, Client};
use speclink_remote::skills as remote_skills;
use speclink_remote::RemoteError;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// needs-reauth 的繁中狀態訊息（完整重新認證 UX 屬後續刀，本刀只回報狀態）。
const REAUTH_MESSAGE: &str = "此連線的登入已失效——請重新登入";
const OFFLINE_MESSAGE: &str = "此連線目前離線——顯示最後成功載入的內容";
/// Server 有回報原因時，離線訊息是原因接上這一段。
const OFFLINE_STALE_NOTE: &str = "——顯示最後成功載入的內容";
const OFFLINE_WRITE_MESSAGE: &str = "此連線目前離線——寫入已拒絕，未排隊或暫存";
/// 存取被拒而 Server 沒有說明原因時，寫入被拒的訊息。
const DENIED_WRITE_MESSAGE: &str = "目前沒有存取權限——寫入已拒絕，未排隊或暫存";
pub const REMOTE_CONNECTION_STATE_EVENT: &str = "remote-connection-state";
/// 分頁進入與解除「存取被拒」的事件；payload 是事件管理器的 `AccessNotice`。
pub const REMOTE_ACCESS_STATE_EVENT: &str = "remote-access-state";
pub const DEFAULT_FAILURE_THRESHOLD: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectionState {
    Online,
    Offline,
    NeedsReauth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStateEvent {
    pub connection_id: String,
    pub state: ConnectionState,
    pub message: Option<String>,
}

/// `remote_open` 專用的 IPC failure shape。只公開復原分類需要的欄位，
/// credential、header 與 Keychain 內容都不跨越 Tauri 邊界。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteOpenFailure {
    pub message: String,
    pub reason: Option<String>,
    pub status: Option<u16>,
}

impl RemoteOpenFailure {
    pub fn unknown(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            reason: None,
            status: None,
        }
    }
}

impl From<RemoteError> for RemoteOpenFailure {
    fn from(error: RemoteError) -> Self {
        Self {
            message: error.message,
            reason: error.reason,
            status: error.status,
        }
    }
}

struct ConnectionHealth {
    connection_id: Option<String>,
    state: ConnectionState,
    /// 進入目前狀態時廣播的訊息（online 為 None）。
    message: Option<String>,
    consecutive_failures: usize,
}

/// 一條 connection 的 token 生命週期管理者。
pub struct TokenManager {
    origin: String,
    /// 記憶體持有的 bearer；絕不落盤、絕不過境 TS。
    bearer: Mutex<Option<String>>,
    /// 同一 connection 的 credential 取得／輪替 singleflight。
    rotation: Mutex<()>,
    /// needs-reauth 狀態訊息；Some 之後所有操作直接拒絕。
    needs_reauth: Mutex<Option<String>>,
    health: Mutex<ConnectionHealth>,
    failure_threshold: usize,
    state_observer: Arc<dyn Fn(ConnectionStateEvent) + Send + Sync>,
}

impl TokenManager {
    pub fn new(origin: &str) -> TokenManager {
        Self::with_state_observer(origin, DEFAULT_FAILURE_THRESHOLD, |_| {})
    }

    pub fn with_connection_state(
        origin: &str,
        connection_id: &str,
        failure_threshold: usize,
        observer: impl Fn(ConnectionStateEvent) + Send + Sync + 'static,
    ) -> TokenManager {
        let manager = Self::with_state_observer(origin, failure_threshold, observer);
        manager.bind_connection_id(connection_id);
        manager
    }

    pub(crate) fn with_state_observer(
        origin: &str,
        failure_threshold: usize,
        observer: impl Fn(ConnectionStateEvent) + Send + Sync + 'static,
    ) -> TokenManager {
        TokenManager {
            origin: origin.to_string(),
            bearer: Mutex::new(None),
            rotation: Mutex::new(()),
            needs_reauth: Mutex::new(None),
            health: Mutex::new(ConnectionHealth {
                connection_id: None,
                state: ConnectionState::Online,
                message: None,
                consecutive_failures: 0,
            }),
            failure_threshold: failure_threshold.max(1),
            state_observer: Arc::new(observer),
        }
    }

    pub fn bind_connection_id(&self, connection_id: &str) {
        self.health.lock().expect("health lock").connection_id = Some(connection_id.to_string());
    }

    /// 登入流程換得的 access token 交接進來；重新登入即復原 needs-reauth。
    pub fn adopt_access_token(&self, token: &str) {
        *self.bearer.lock().expect("bearer lock") = Some(token.to_string());
        *self.needs_reauth.lock().expect("reauth lock") = None;
        self.transition_online();
    }

    /// TS 可查的連線狀態：Some(繁中訊息)＝需重新認證。
    pub fn needs_reauth(&self) -> Option<String> {
        self.needs_reauth.lock().expect("reauth lock").clone()
    }

    pub fn connection_state(&self) -> ConnectionState {
        self.health.lock().expect("health lock").state
    }

    /// 目前的連線狀態，形狀與 `remote-connection-state` 事件相同；訊息是進入這個狀態時
    /// 廣播的那一則。前端狀態歸零（webview 重建）後，靠它補回沒有再轉換的狀態。
    pub fn current_state(&self, connection_id: &str) -> ConnectionStateEvent {
        let health = self.health.lock().expect("health lock");
        ConnectionStateEvent {
            connection_id: connection_id.to_string(),
            state: health.state,
            message: health.message.clone(),
        }
    }

    /// 以有效 bearer 執行一次請求（呼叫端逐請求建構 speclink-remote Client）：
    /// 請求前自動換發、401 → 換發一次 → 重試一次 → 仍 401 即 needs-reauth。
    pub fn execute<T>(
        &self,
        credentials: &dyn CredentialStore,
        call: impl Fn(&str) -> Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        if self.needs_reauth().is_some() {
            return Err(rejected());
        }
        let bearer = match self.acquire(credentials) {
            Ok(bearer) => bearer,
            Err(error) => return self.observe_result(Err(error)),
        };
        match call(&bearer) {
            Err(e) if e.status == Some(401) => {
                // 快取的 bearer 已死：換發後恰好重試一次。PAT 連線無可換發，
                // mint 會交回同一枚 PAT，重試再 401 即進 needs-reauth。
                let fresh = match self.recover_after_unauthorized(credentials, &bearer) {
                    Ok(fresh) => fresh,
                    Err(error) => return self.observe_result(Err(error)),
                };
                match call(&fresh) {
                    Err(e) if e.status == Some(401) => Err(self.flag_reauth()),
                    other => self.observe_result(other),
                }
            }
            other => self.observe_result(other),
        }
    }

    pub fn execute_write<T>(
        &self,
        credentials: &dyn CredentialStore,
        call: impl Fn(&str) -> Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        self.ensure_write_allowed()?;
        self.execute(credentials, call)
    }

    /// 一次連線檢查（remote-resilience「背景遠端分頁的連線定期檢查」）：送 `call`，
    /// 計入離線的失敗而連線仍為 online 時，等 `retry_delays` 的下一個間隔再送，
    /// 直到成功、不再是 online 或間隔用完。needs-reauth 時 `execute` 直接拒絕、
    /// 不送請求，這裡隨即結束。狀態只經 `execute` 的既有判定改寫與廣播。
    pub fn check_connection<T>(
        &self,
        credentials: &dyn CredentialStore,
        call: impl Fn(&str) -> Result<T, RemoteError>,
        retry_delays: &[std::time::Duration],
    ) {
        let mut delays = retry_delays.iter();
        while let Err(error) = self.execute(credentials, &call) {
            if !counts_toward_offline(&error) || self.connection_state() != ConnectionState::Online {
                return;
            }
            match delays.next() {
                Some(delay) => std::thread::sleep(*delay),
                None => return,
            }
        }
    }

    fn ensure_write_allowed(&self) -> Result<(), RemoteError> {
        match self.connection_state() {
            ConnectionState::Online => Ok(()),
            ConnectionState::Offline => Err(offline_rejected()),
            ConnectionState::NeedsReauth => Err(rejected()),
        }
    }

    fn observe_result<T>(&self, result: Result<T, RemoteError>) -> Result<T, RemoteError> {
        match result {
            Ok(value) => {
                self.record_success();
                Ok(value)
            }
            Err(error) => {
                if counts_toward_offline(&error) {
                    self.record_failure(speclink_remote::server_reason(&error));
                } else if server_answered(&error) {
                    // Server 收到請求並做了裁決：對連線來說和成功一樣，是「在服務」的證據。
                    self.record_success();
                }
                Err(error)
            }
        }
    }

    fn record_success(&self) {
        let event = {
            let mut health = self.health.lock().expect("health lock");
            health.consecutive_failures = 0;
            if health.state == ConnectionState::Offline {
                health.state = ConnectionState::Online;
                health.message = None;
                health
                    .connection_id
                    .clone()
                    .map(|connection_id| ConnectionStateEvent {
                        connection_id,
                        state: ConnectionState::Online,
                        message: None,
                    })
            } else {
                None
            }
        };
        self.emit_state(event);
    }

    /// 記一次計入離線的失敗。`reason` 是這次失敗裡 Server 回報的原因（沒有就是
    /// None）；這次失敗使連線進入 offline 時，廣播的訊息帶上它。
    fn record_failure(&self, reason: Option<&str>) {
        let event = {
            let mut health = self.health.lock().expect("health lock");
            if health.state == ConnectionState::NeedsReauth {
                return;
            }
            health.consecutive_failures = health.consecutive_failures.saturating_add(1);
            if health.consecutive_failures >= self.failure_threshold
                && health.state != ConnectionState::Offline
            {
                let message = Some(match reason {
                    Some(reason) => format!("{reason}{OFFLINE_STALE_NOTE}"),
                    None => OFFLINE_MESSAGE.to_string(),
                });
                health.state = ConnectionState::Offline;
                health.message = message.clone();
                health
                    .connection_id
                    .clone()
                    .map(|connection_id| ConnectionStateEvent {
                        connection_id,
                        state: ConnectionState::Offline,
                        message,
                    })
            } else {
                None
            }
        };
        self.emit_state(event);
    }

    fn transition_online(&self) {
        let event = {
            let mut health = self.health.lock().expect("health lock");
            health.consecutive_failures = 0;
            if health.state != ConnectionState::Online {
                health.state = ConnectionState::Online;
                health.message = None;
                health
                    .connection_id
                    .clone()
                    .map(|connection_id| ConnectionStateEvent {
                        connection_id,
                        state: ConnectionState::Online,
                        message: None,
                    })
            } else {
                None
            }
        };
        self.emit_state(event);
    }

    fn transition_needs_reauth(&self) {
        let event = {
            let mut health = self.health.lock().expect("health lock");
            health.consecutive_failures = 0;
            if health.state != ConnectionState::NeedsReauth {
                health.state = ConnectionState::NeedsReauth;
                health.message = Some(REAUTH_MESSAGE.to_string());
                health
                    .connection_id
                    .clone()
                    .map(|connection_id| ConnectionStateEvent {
                        connection_id,
                        state: ConnectionState::NeedsReauth,
                        message: Some(REAUTH_MESSAGE.to_string()),
                    })
            } else {
                None
            }
        };
        self.emit_state(event);
    }

    fn emit_state(&self, event: Option<ConnectionStateEvent>) {
        if let Some(event) = event {
            (self.state_observer)(event);
        }
    }

    /// 請求 bearer：快取優先，否則換發。
    fn acquire(&self, credentials: &dyn CredentialStore) -> Result<String, RemoteError> {
        if let Some(cached) = self.bearer.lock().expect("bearer lock").clone() {
            return Ok(cached);
        }
        let _rotation = self.rotation.lock().expect("rotation lock");
        if self.needs_reauth().is_some() {
            return Err(rejected());
        }
        if let Some(cached) = self.bearer.lock().expect("bearer lock").clone() {
            return Ok(cached);
        }
        self.mint(credentials)
    }

    /// 401 後只允許一個 caller 輪替；等待者若看到已發布且不同於自己被拒的
    /// bearer，直接複用先行者結果，不得清掉新 token 再消耗 refresh。
    fn recover_after_unauthorized(
        &self,
        credentials: &dyn CredentialStore,
        rejected_bearer: &str,
    ) -> Result<String, RemoteError> {
        let _rotation = self.rotation.lock().expect("rotation lock");
        if self.needs_reauth().is_some() {
            return Err(rejected());
        }
        if let Some(current) = self.bearer.lock().expect("bearer lock").clone() {
            if current != rejected_bearer {
                return Ok(current);
            }
        }
        *self.bearer.lock().expect("bearer lock") = None;
        // 被拒的 bearer 也躺在共用快取裡——不清掉的話下一步會原樣撿回來。
        speclink_remote::refresh::clear_cached_bearer(&self.origin, credentials);
        self.mint(credentials)
    }

    /// 記憶體無 bearer 時取得一個：共用的 access token 快取（CLI 可能剛換發過）
    /// → refresh credential 換發（持跨行程鎖，回寫在下沉層）→ PAT → 皆無即
    /// needs-reauth。Unavailable（5xx／不可達／Keychain 故障）是暫時性錯誤、
    /// 不進 needs-reauth——與登入編排同一原則：暫時性失敗不是 credential 失效
    /// 的語意訊號。
    fn mint(&self, credentials: &dyn CredentialStore) -> Result<String, RemoteError> {
        let has_refresh = credentials
            .get(&self.origin, CredentialKind::Refresh)
            .map_err(unavailable)?
            .is_some();
        let bearer = if has_refresh {
            match speclink_remote::refresh::bearer_for(
                &self.origin,
                credentials,
                &speclink_remote::auth::speclink_config_dir(),
            ) {
                Ok(access) => access,
                Err(RefreshFailure::Rejected(_)) => return Err(self.flag_reauth()),
                Err(RefreshFailure::Unavailable(message)) => return Err(unavailable(message)),
            }
        } else {
            match credentials
                .get(&self.origin, CredentialKind::Pat)
                .map_err(unavailable)?
            {
                Some(pat) => pat,
                None => return Err(self.flag_reauth()),
            }
        };
        *self.bearer.lock().expect("bearer lock") = Some(bearer.clone());
        Ok(bearer)
    }

    /// 進入 needs-reauth：丟棄記憶體 bearer、記下狀態，回拒絕錯誤。
    fn flag_reauth(&self) -> RemoteError {
        *self.bearer.lock().expect("bearer lock") = None;
        *self.needs_reauth.lock().expect("reauth lock") = Some(REAUTH_MESSAGE.to_string());
        self.transition_needs_reauth();
        rejected()
    }
}

/// 這次失敗算不算離線：連不上 Server，或 Server 有回應但不能服務（500 以上）。
/// 其他有狀態碼的回應（401、403、404、409…）是 Server 正常的答覆，不算。
fn counts_toward_offline(error: &RemoteError) -> bool {
    let unreachable =
        error.status.is_none() && error.reason.is_none() && error.message.starts_with("server unreachable");
    unreachable || error.status.is_some_and(|status| status >= 500)
}

/// 這個錯誤是不是 Server 對請求做出的裁決：有狀態碼而且低於 500（403、404、409…）。
/// 它表示 Server 在服務，連續失敗因此歸零、offline 的連線回 online。401 不算：它走
/// 換發與重試，仍是 401 就進入 needs-reauth，不會以「回 online」收場。
fn server_answered(error: &RemoteError) -> bool {
    error.status.is_some_and(|status| status < 500 && status != 401)
}

/// needs-reauth 的拒絕錯誤：繁中訊息＋機讀 reason。
fn rejected() -> RemoteError {
    RemoteError {
        message: REAUTH_MESSAGE.to_string(),
        reason: Some("needs_reauth".to_string()),
        status: None,
        evidence: None,
    }
}

fn offline_rejected() -> RemoteError {
    RemoteError {
        message: OFFLINE_WRITE_MESSAGE.to_string(),
        reason: Some("offline".to_string()),
        status: None,
        evidence: None,
    }
}

/// 分頁存取被拒時，寫入要回的拒絕：訊息是 Server 回報的原因，沒有原因時是固定的一句。
fn access_denied_rejected(reason: Option<String>) -> RemoteError {
    RemoteError {
        message: reason.unwrap_or_else(|| DENIED_WRITE_MESSAGE.to_string()),
        reason: Some("access_denied".to_string()),
        status: None,
        evidence: None,
    }
}

/// 暫時性失敗原樣中繼（訊息來自 refresh 編排或 Keychain）。
fn unavailable(message: String) -> RemoteError {
    RemoteError {
        message,
        reason: None,
        status: None,
        evidence: None,
    }
}

/// SpeclinkDataSource 的 artifact 定址是檔名（proposal.md、tasks.md、
/// specs/{cap}/spec.md），server 端點吃 artifact id（proposal、tasks、
/// specs/{cap}）——此處單點正規化，缺席才會是 404 而非 400。
fn artifact_id(artifact: &str) -> &str {
    if let Some(cap_dir) = artifact.strip_suffix("/spec.md") {
        return cap_dir;
    }
    artifact.strip_suffix(".md").unwrap_or(artifact)
}

/// Read one local filesystem workspace through the Engine Store seam and
/// produce the migration wire bundle: the documents the shared
/// [`local_documents`] lists, for the selected project and repo. Every source
/// is read before upload; any corrupt metadata or unsupported artifact pattern
/// aborts the whole build. Node's `engine.exportScope()` lists the same
/// documents (engine-export-scope D1).
pub fn build_import_bundle(root: &Path, project: &str, repo: &str) -> Result<ImportBundle, String> {
    if project.trim().is_empty() || repo.trim().is_empty() {
        return Err("migration target project and repo must both be selected".to_string());
    }
    let context = speclink_desktop_core::init_core_context(root)
        .ok_or_else(|| format!("not a local speclink workspace: {}", root.display()))?;
    let documents = local_documents(&context.workspace, &context.store, &speclink_host::context::global_config_dir())
        .map_err(|error| error.to_string())?;
    Ok(ImportBundle {
        format_version: FIRST_VERSION,
        scope: ImportScope {
            project: project.to_string(),
            repo: repo.to_string(),
        },
        project_revision: 0,
        documents,
    })
}

/// 先送第二版；Server 不認得它時改送第一版一次，內容相同。回報一律是第一版的
/// 形狀（逐份的結果），畫面只看這一種。
///
/// 「不認得」有兩種樣子：照協定以 refused 拒絕並說出格式版本；已發布的舊版
/// Server 則是框架在處理函式之前就以 422 拒絕不認得的本文形狀。
fn send_bundle(client: &Client, keyed: &ScopeBundle, first: &ImportBundle) -> Result<ImportReportResponse, RemoteError> {
    let done = match client.import_scope(keyed) {
        Ok(done) => done,
        Err(error) if second_version_unknown(&error) => return client.import(first),
        Err(error) => return Err(error),
    };
    Ok(first_version_report(done.scope_version, first.documents.iter().map(|doc| doc.document.clone())))
}

/// 協定沒有「格式版本不認得」專用的 reason，所以 refused 要看訊息開頭的固定用語
///（入口自己也用同一個常數組訊息）。
fn second_version_unknown(error: &RemoteError) -> bool {
    error.status == Some(422)
        || (error.reason.as_deref() == Some("refused") && error.message.contains(UNSUPPORTED_VERSION))
}

/// Successful local-to-remote conversion. The UI uses `checkoutRoot` to replace
/// the local tab in place and displays the retained backup path.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationResult {
    pub report: ImportReportResponse,
    pub backup_path: String,
    pub checkout_root: String,
}

/// Result of resolving a coexistence conflict in favor of server truth. This
/// path never builds or uploads a Bundle; it only retains the local tree.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAdoptionResult {
    pub backup_path: String,
    pub checkout_root: String,
}

/// The spec folder a local-to-remote move works on: the default `speclink/` or
/// the legacy `openspec/`. An explicit custom `spec_dir` is refused before any
/// remote write (desktop-spec-dir-migration D5).
fn migratable_spec_dir(workspace: &Workspace, action: &str) -> Result<String, String> {
    let name = &workspace.spec_dir_name;
    if name != DEFAULT_SPEC_DIR && name != LEGACY_SPEC_DIR {
        return Err(format!(
            "{action} requires the default spec folder (speclink/ or openspec/); this workspace uses {name}/"
        ));
    }
    // 只備份其中一個會留下另一個：轉成 checkout 後一開就是本機與遠端並存。
    let other = if name == DEFAULT_SPEC_DIR { LEGACY_SPEC_DIR } else { DEFAULT_SPEC_DIR };
    let other_dir = workspace.root.join(other);
    let coexists = if other == LEGACY_SPEC_DIR {
        other_dir.is_dir()
    } else {
        speclink_core::workspace::is_spec_folder(&other_dir)
    };
    if coexists {
        return Err(format!(
            "{action} cannot run while both speclink/ and openspec/ exist — move or remove {other}/ first"
        ));
    }
    Ok(name.clone())
}

/// Bundle and import a local workspace, then—and only then—rename the local
/// spec folder to a dated backup and write the remote marker.
pub fn migrate_workspace(
    root: &Path,
    origin: &str,
    project: &str,
    repo: &str,
    manager: &Arc<TokenManager>,
    credentials: &dyn CredentialStore,
) -> Result<MigrationResult, String> {
    let context = speclink_desktop_core::init_core_context(root)
        .ok_or_else(|| format!("not a local speclink workspace: {}", root.display()))?;
    let folder = migratable_spec_dir(&context.workspace, "local-to-remote migration")?;
    let checkout_root = context.workspace.root;
    let bundle = build_import_bundle(root, project, repo)?;
    // 同一批內容的第二版：每份文件以儲存的鍵標示。名稱組不出鍵的文件中止並點名。
    let keyed = from_first_version(bundle.clone()).map_err(|error| error.to_string())?;
    let project_base = format!(
        "{}/api/speclink/v1/projects/{project}",
        origin.trim_end_matches('/')
    );
    let report = manager
        .execute_write(credentials, |token| {
            send_bundle(&Client::new(&project_base, token, Some(repo)), &keyed, &bundle)
        })
        .map_err(|error| error.message)?;

    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let backup_path =
        finalize_local_migration_with(&checkout_root, &folder, origin, project, repo, &date, |from, to| {
            std::fs::rename(from, to)
        })?;
    Ok(MigrationResult {
        report,
        backup_path: backup_path.display().to_string(),
        checkout_root: checkout_root.display().to_string(),
    })
}

/// Retain the local spec folder as a backup and leave the existing remote marker
/// byte-for-byte intact. Used only after the UI has successfully handshaken
/// with the marker's server scope.
pub fn adopt_remote_workspace(root: &Path) -> Result<RemoteAdoptionResult, String> {
    let context = speclink_desktop_core::init_core_context(root)
        .ok_or_else(|| format!("not a local speclink workspace: {}", root.display()))?;
    let folder = migratable_spec_dir(&context.workspace, "adopting server truth")?;
    let checkout_root = context.workspace.root;
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let backup_path = adopt_remote_workspace_with(&checkout_root, &folder, &date, |from, to| {
        std::fs::rename(from, to)
    })?;
    Ok(RemoteAdoptionResult {
        backup_path: backup_path.display().to_string(),
        checkout_root: checkout_root.display().to_string(),
    })
}

fn adopt_remote_workspace_with(
    root: &Path,
    folder: &str,
    date: &str,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<std::path::PathBuf, String> {
    let marker = root.join(".speclink.yaml");
    if !marker.is_file() {
        return Err(format!(
            "cannot adopt server truth without an existing remote marker: {}",
            marker.display()
        ));
    }
    let source = root.join(folder);
    let backup = next_migration_backup(root, folder, date);
    rename(&source, &backup).map_err(|error| {
        format!(
            "server content was verified but the local backup rename failed ({error}). Local {folder}/ remains intact; no upload or server write was attempted. Rename '{}' to '{}' manually before reopening the checkout.",
            source.display(),
            backup.display()
        )
    })?;
    Ok(backup)
}

fn finalize_local_migration_with(
    root: &Path,
    folder: &str,
    origin: &str,
    project: &str,
    repo: &str,
    date: &str,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<std::path::PathBuf, String> {
    let source = root.join(folder);
    let backup = next_migration_backup(root, folder, date);
    rename(&source, &backup).map_err(|error| {
        format!(
            "server import succeeded, but the local backup rename failed ({error}). Local {folder}/ remains intact and no remote marker was written. Rename '{}' to '{}' manually, then reconnect this folder as a checkout; do not retry import into the same scope.",
            source.display(),
            backup.display()
        )
    })?;

    let project_url = format!(
        "{}/api/speclink/v1/projects/{project}",
        origin.trim_end_matches('/')
    );
    speclink_core::config::write_remote_section(root, &project_url, Some(repo)).map_err(|error| {
        format!(
            "server import and local backup succeeded, but the remote marker could not be written ({error}). The backup is retained at '{}'; repair .speclink.yaml before opening this folder as a checkout.",
            backup.display()
        )
    })?;
    Ok(backup)
}

/// `<folder>.migrated-<date>`, or the first free `-2`, `-3`, … after it.
fn next_migration_backup(root: &Path, folder: &str, date: &str) -> std::path::PathBuf {
    let base = format!("{folder}.migrated-{date}");
    let first = root.join(&base);
    if !first.exists() {
        return first;
    }
    let mut sequence = 2_u64;
    loop {
        let candidate = root.join(format!("{base}-{sequence}"));
        if !candidate.exists() {
            return candidate;
        }
        sequence += 1;
    }
}

// --- handshake 與資料面三類矩陣（決策 1、2、6） ---

/// (c) 類操作的拒絕錯誤（決策 1 凍結原則：server 缺什麼就停用什麼，不在
/// client 偽造）。TS RemoteDataSource 與任何誤達 Rust 層的呼叫共用此語意。
pub fn unsupported(operation: &str) -> RemoteError {
    RemoteError {
        message: format!("此 server 尚未提供「{operation}」——功能已停用"),
        reason: Some("unsupported".to_string()),
        status: None,
        evidence: None,
    }
}

// --- 看板順序 overlay 與拖排寫回（remote-board-order） ---
//
// board resource 的內容形狀與寬鬆解析（壞內容＝全員缺 rank）是 protocol 的
// `BoardOrderDoc::from_content`——server 的 plan 端點讀 rank 用同一份
// （add-change-plan-remote D1）。

/// 桌面 remote 清單的一項（add-change-plan-remote D5）：server 的 ChangeSummary
/// 原樣攤平，再攤平 plan 那一列的排程欄位——plan 不可得或成環時整組缺席。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemoteChangeItem {
    #[serde(flatten)]
    pub summary: ChangeSummary,
    /// 由 [`schedule_of`] 照 desktop-core 的 `PLAN_FIELDS` 組成（與本機清單同一份鍵清單）。
    #[serde(flatten)]
    pub schedule: Option<serde_json::Map<String, serde_json::Value>>,
    /// 審查與驗證的狀態欄位（station-status-and-landing D7）：鍵與本機清單項相同
    /// （`reviewStatus`、`reviewedAt`、`reviewedBy` 與驗證站的同構三鍵），由 desktop-core
    /// 的同一份四態判定算出。Server 的回應沒有關卡欄位時是空的——卡片沒有標示。
    #[serde(flatten)]
    pub stations: serde_json::Map<String, serde_json::Value>,
}

/// remote 清單項的任務計數：只有總數與完成數，沒有寫碼任務的分組。章的任務錨因此
/// 只比總數（spec desktop-app：tasksTotal 與目前的任務數不同 → 其後有變動）。
fn task_counts(summary: &ChangeSummary) -> speclink_core::tasks::Counts {
    speclink_core::tasks::Counts {
        total: summary.total_tasks,
        complete: summary.completed_tasks,
        remaining: summary.total_tasks.saturating_sub(summary.completed_tasks),
        code_total: 0,
        code_complete: 0,
        code_remaining: 0,
    }
}

/// 一個清單項兩個關卡的狀態欄位，只依線上的事實與任務數（清單不帶 scope，也還沒有
/// 工作樹可讀）。沒有關卡物件、或 state 是這個用戶端不認得的值：那一站沒有鍵。
pub(crate) fn station_fields(summary: &ChangeSummary) -> serde_json::Map<String, serde_json::Value> {
    let counts = task_counts(summary);
    let mut fields = serde_json::Map::new();
    for (st, wire) in [(&REVIEW, &summary.review), (&VERIFY, &summary.verify)] {
        let Some(status) = wire.as_ref().and_then(speclink_remote::convert::station_status) else {
            continue;
        };
        put_station_fields(&mut fields, st, &status, station_view(&status, &counts, None));
    }
    fields
}

/// 清單項的 `st` 這一站是不是「已蓋章、任務數相符」：只有這種才值得拿 scope 去比檔案。
fn stamp_holds_so_far(summary: &ChangeSummary, st: &Station) -> bool {
    let wire = match st.id {
        StationId::Review => &summary.review,
        StationId::Verify => &summary.verify,
    };
    wire.as_ref()
        .and_then(speclink_remote::convert::station_status)
        .is_some_and(|status| station_view(&status, &task_counts(summary), None) == StationView::Stamped)
}

/// 章記下的 `commit`，如果 checkout 的 HEAD 包含它。commit 是 server 給的外部輸入，
/// 先過引擎的形狀檢查（只收十六進位）才交給 git；checkout 不認得它也算不包含。
fn held_commit(root: &Path, commit: &str) -> Option<String> {
    let commit = speclink_core::model::checked_commit(commit).ok()?;
    speclink_core::util::git(root, &["merge-base", "--is-ancestor", &commit, "HEAD"])?;
    Some(commit)
}

/// `path` 在 checkout 裡是不是還停在 `commit` 當時的樣子（當時沒有、現在也沒有也算）。
/// 用 git 的 blob 識別比：現值照 git 存檔時的換行轉換算。
fn still_at_commit(root: &Path, commit: &str, path: &str, exists: bool) -> bool {
    let git = |args: &[&str]| speclink_core::util::git(root, args);
    match (exists, git(&["rev-parse", "--verify", "--quiet", &format!("{commit}:{path}")])) {
        (false, None) => true,
        (true, Some(blob)) => git(&["hash-object", "--", path]).is_some_and(|now| now == blob),
        _ => false,
    }
}

/// 章之後 scope 裡有沒有檔案變了（D7）：現值和章的指紋不同，而且也不是章記下的
/// commit 當時的樣子。章記的是蓋章當下的 HEAD，被審的內容那時可能還沒 commit；checkout
/// 的檔案若還是那個 commit 的版本，它只是還沒拿到被審的內容，不算其後有變動。scope 的
/// 路徑是 server 給的外部輸入：不是 repo 內相對路徑的一律不讀，讀作有變。
fn changed_since_stamp(root: &Path, commit: &str, scope: &[ReviewedScopeEntry]) -> bool {
    scope.iter().any(|entry| {
        if speclink_core::station::ensure_repo_relative(&entry.path).is_err() {
            return true;
        }
        let current = speclink_core::util::read_bytes_opt(&root.join(&entry.path));
        let reviewed = current
            .as_deref()
            .is_some_and(|bytes| speclink_core::station::content_fingerprint_bytes(bytes) == entry.hash);
        !reviewed && !still_at_commit(root, commit, &entry.path, current.is_some())
    })
}

/// 綁有 checkout 時的第二步（D7）：對任務數相符的已蓋章關卡，用單筆回應帶來的 scope
/// 比 checkout 裡的檔案，章之後有變的改成其後有變動（規則見 [`changed_since_stamp`]）。
/// 只有 checkout 的 HEAD 包含章記下的 commit 時才比：章若蓋在別的分支或別台機器，checkout
/// 沒有可以對照的那一版——這時（以及章沒有記下 commit 時）維持只比任務數的結果。
pub(crate) fn refine_with_checkout(
    item: &mut RemoteChangeItem,
    review: Option<&StationState>,
    verify: Option<&StationState>,
    root: &Path,
) {
    let counts = task_counts(&item.summary);
    for (st, wire) in [(&REVIEW, review), (&VERIFY, verify)] {
        if !stamp_holds_so_far(&item.summary, st) {
            continue;
        }
        let Some(status) = wire.and_then(speclink_remote::convert::station_status) else {
            continue;
        };
        // 單筆回應若已不是「已蓋章、任務數相符」（清單之後狀態變了），照它的狀態重寫，
        // 不必比檔案。
        let mut view = station_view(&status, &counts, None);
        // 章沒有任務數就不判內容：引擎的規則（`stale_reason`）如此，本機清單也是。
        let held = status.tasks_total.and(status.commit.as_deref()).and_then(|commit| held_commit(root, commit));
        if let (StationView::Stamped, Some(commit)) = (view, held) {
            if changed_since_stamp(root, &commit, &status.scope) {
                view = StationView::StampedStale;
            }
        }
        put_station_fields(&mut item.stations, st, &status, view);
    }
}

/// 已封存清單的一項：server 的 ArchivedItem 原樣攤平，加上與本機同名的結局欄位
/// （`reviewStatus`：none／reviewed／reviewedNotPassed；驗證站同構）。Server 沒有回報
/// 結局、或值是這個用戶端不認得的：沒有鍵。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteArchivedItem {
    #[serde(flatten)]
    pub item: ArchivedItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_status: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_status: Option<&'static str>,
}

/// `remote_list_archived` 的 payload。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemoteArchivedList {
    pub archived: Vec<RemoteArchivedItem>,
}

/// 線上的結局對到已封存卡片讀的字串（字串表是 desktop-core 的 [`archived_status_str`]，
/// 與本機的封存快取同一份）。
fn outcome_status(st: &Station, outcome: Option<&StationOutcome>) -> Option<&'static str> {
    let outcome = match outcome? {
        StationOutcome::None => ArchivedOutcome::None,
        StationOutcome::Stamped => ArchivedOutcome::Stamped,
        StationOutcome::NotPassed => ArchivedOutcome::NotPassed,
        StationOutcome::Unknown(_) => return None,
    };
    Some(archived_status_str(st, outcome))
}

/// plan 那一列帶給清單項的排程欄位：照 `PLAN_FIELDS` 從該列逐鍵照搬，不另算。舊 server
/// 的列缺 requirementOverlap 與 archiveAfter 時，wire 型別的 default 已把兩者讀成空陣列。
fn schedule_of(entry: &PlanChangeEntry) -> serde_json::Map<String, serde_json::Value> {
    let row = serde_json::to_value(entry).unwrap_or_default();
    speclink_desktop_core::query::PLAN_FIELDS
        .iter()
        .filter_map(|&key| row.get(key).map(|value| (key.to_string(), value.clone())))
        .collect()
}

/// 桌面 remote 規格清單的一項（spec-list-detail-fields D6）：server 的 SpecSummary
/// 原樣攤平，再補本機清單項同名的 `purposeTbd`。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSpecItem {
    #[serde(flatten)]
    pub summary: SpecSummary,
    /// 回應帶詳細欄位時才有；舊版 Server 的回應只有名稱，這個鍵就缺席。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose_tbd: Option<bool>,
}

/// `remote_list_specs` 的 payload。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemoteSpecList {
    pub specs: Vec<RemoteSpecItem>,
}

/// 規格清單回應轉成清單項：回應有 `purposeExcerpt` 或 `requirementCount` 的項目
/// （Server 有送詳細欄位），以 desktop-core 的同一個判斷補上佔位標記。
pub fn spec_list_items(response: ListSpecsResponse) -> RemoteSpecList {
    let specs = response
        .specs
        .into_iter()
        .map(|summary| {
            let server_sent_detail = summary.purpose_excerpt.is_some() || summary.requirement_count.is_some();
            let purpose_tbd = server_sent_detail
                .then(|| speclink_desktop_core::query::purpose_is_placeholder(summary.purpose_excerpt.as_deref()));
            RemoteSpecItem { summary, purpose_tbd }
        })
        .collect();
    RemoteSpecList { specs }
}

/// `remote_list_changes` 的 payload：清單項＋頂層 planError（成環時為訊息，否則 null）、
/// plan 的 next 與尚未轉出的刀（plan 不可得時為 null 與空陣列）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteChangeList {
    pub changes: Vec<RemoteChangeItem>,
    pub plan_error: Option<String>,
    pub next: Option<String>,
    pub unpromoted_cuts: Vec<PlanUnpromotedCut>,
}

/// 清單合併 plan（D5）：順序與排程欄位來自 [`display_order`]。GET /plan 唯一的 409
/// 是依賴成環——planError 帶訊息；其他錯誤（舊 server 的 404、連線失敗）planError
/// 為 null，不打擾使用者。
pub(crate) fn merge_plan(
    changes: Vec<ChangeSummary>,
    board: &BoardOrderDoc,
    plan: Result<PlanResponse, RemoteError>,
) -> RemoteChangeList {
    let (plan, plan_error) = match plan {
        Ok(plan) => (Some(plan), None),
        Err(error) => (None, (error.status == Some(409)).then_some(error.message)),
    };
    let changes = display_order(changes, board, plan.as_ref())
        .into_iter()
        .map(|(summary, entry)| RemoteChangeItem {
            stations: station_fields(&summary),
            summary,
            schedule: entry.map(schedule_of),
        })
        .collect();
    let (next, unpromoted_cuts) = plan.map(|p| (p.next, p.unpromoted_cuts)).unwrap_or_default();
    RemoteChangeList { changes, plan_error, next, unpromoted_cuts }
}

/// 變更卡的顯示序（清單與拖排共用，D5／D6）：有 plan 時照其配置序，plan 沒列到
/// 的項（兩次請求之間新增、壞 meta 被略過）接在末尾維持 server 序——排列規則與本地
/// 看板同一條（desktop-core `query::plan_placed`）；無 plan 時照 board overlay。每項
/// 附上它在 plan 裡的那一列（有的話）。
fn display_order<'p>(
    mut changes: Vec<ChangeSummary>,
    board: &BoardOrderDoc,
    plan: Option<&'p PlanResponse>,
) -> Vec<(ChangeSummary, Option<&'p PlanChangeEntry>)> {
    let Some(plan) = plan else {
        overlay_changes_order(&mut changes, board);
        return changes.into_iter().map(|c| (c, None)).collect();
    };
    let placed: Vec<&str> = plan.changes.iter().map(|e| e.name.as_str()).collect();
    speclink_desktop_core::query::plan_placed(changes, &placed, |c| c.name.as_str())
        .into_iter()
        .map(|c| {
            let entry = plan.changes.iter().find(|e| e.name == c.name);
            (c, entry)
        })
        .collect()
}

/// 穩定排序疊上 rank 複合鍵（與本地 board_sorted_changes 同構——決策 4）：
/// 缺值置頂維持 server 回傳序、具值依 rank 位元組字典序升冪、同值以名稱決斷。
fn sort_with_ranks<T>(
    items: &mut [T],
    ranks: &BTreeMap<String, String>,
    name_of: impl Fn(&T) -> &str,
) {
    items.sort_by(|x, y| match (ranks.get(name_of(x)), ranks.get(name_of(y))) {
        (None, None) => std::cmp::Ordering::Equal, // 穩定排序保留 server 回傳序
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(a), Some(b)) => a.cmp(b).then_with(|| name_of(x).cmp(name_of(y))),
    });
}

pub(crate) fn overlay_changes_order(items: &mut [ChangeSummary], board: &BoardOrderDoc) {
    sort_with_ranks(items, &board.changes, |c| &c.name);
}

pub(crate) fn overlay_discussions_order(items: &mut [DiscussionInfo], board: &BoardOrderDoc) {
    sort_with_ranks(items, &board.discussions, |d| &d.slug);
}

/// 變更卡所屬欄（0＝提案中、1＝進行中、2＝已就緒）——與前端 changeStage 同一個
/// 來源：回應帶認得的 `stage` 時用它；沒有（舊版 Server）或值不認得時，以引擎的
/// 階段函式從任務數與開工章推導（spec desktop-app「看板欄位以清單帶的階段為準」）。
pub fn change_stage(c: &ChangeSummary) -> u8 {
    use speclink_core::model::{stage_of, Stage};
    let stage = c
        .stage
        .as_deref()
        .and_then(Stage::parse)
        .unwrap_or_else(|| stage_of(c.completed_tasks, c.total_tasks, c.started_at.is_some()));
    match stage {
        Stage::Proposed => 0,
        Stage::InProgress => 1,
        Stage::Ready => 2,
    }
}

/// reorder 一次嘗試所需的 server 現況：兩份清單（修剪與欄推導用）、board
/// resource 內容與其 CAS revision，以及 plan（顯示序與宣告依賴圖；不可得為 None）。
#[derive(Debug, Clone)]
pub(crate) struct BoardSnapshot {
    pub(crate) changes: Vec<ChangeSummary>,
    pub(crate) discussions: Vec<DiscussionInfo>,
    pub(crate) content: Option<String>,
    pub(crate) revision: u64,
    pub(crate) plan: Option<PlanResponse>,
}

/// `respread`（呼叫端的判定：變更卡為缺 rank 或 rank 序與顯示序不一致，討論卡為缺
/// rank）時依當前顯示序整欄補章（決策 5——等距鍵只落在 board resource 圖內，與本地
/// reorder 的補章語意同構），否則沿用現值；回傳欄成員的 id→rank 表。
fn ensure_column_ranks<'a>(
    members: &[&'a str],
    map: &mut BTreeMap<String, String>,
    respread: bool,
) -> HashMap<&'a str, String> {
    if respread {
        let keys = speclink_core::rank::spread(members.len());
        for (member, key) in members.iter().zip(&keys) {
            map.insert((*member).to_string(), key.clone());
        }
        members.iter().copied().zip(keys).collect()
    } else {
        members
            .iter()
            .map(|member| (*member, map[*member].clone()))
            .collect()
    }
}

fn card_not_found(id: &str) -> RemoteError {
    RemoteError {
        message: format!("查無此卡：{id}"),
        reason: Some("not_found".to_string()),
        status: None,
        evidence: None,
    }
}

/// 計算一次拖排寫回的全文（決策 5；add-change-plan-remote D6）：修剪不在現行清單
/// 的條目 → 推導被拖卡所在欄成員（顯示序）→ 缺 rank 或 rank 序與顯示序不一致時
/// 整欄補章 → 落點鄰居中點鍵 → 有 plan 時檢查宣告依賴 → 序列化。
pub(crate) fn reorder_full_text(
    snapshot: &BoardSnapshot,
    kind: &str,
    id: &str,
    prev_id: Option<&str>,
    next_id: Option<&str>,
) -> Result<String, RemoteError> {
    let mut doc = BoardOrderDoc::from_content(snapshot.content.as_deref());
    doc.changes
        .retain(|name, _| snapshot.changes.iter().any(|c| &c.name == name));
    doc.discussions
        .retain(|slug, _| snapshot.discussions.iter().any(|d| &d.slug == slug));

    match kind {
        "change" => {
            let ordered = display_order(snapshot.changes.clone(), &doc, snapshot.plan.as_ref());
            let (dragged, _) = ordered
                .iter()
                .find(|(c, _)| c.name == id)
                .ok_or_else(|| card_not_found(id))?;
            // 被拖卡本身被 plan 略過（壞 meta）：寫進 rank 也會被顯示序排回欄尾——與本地
            // 寫壞 meta 被拒同構，回引擎同一句錯誤、不發 PUT。
            if let Some(skipped) =
                snapshot.plan.iter().flat_map(|p| &p.skipped).find(|s| s.change == id)
            {
                let broken = speclink_core::model::MetaError {
                    change: id.to_string(),
                    file: speclink_core::model::change_meta_file(
                        speclink_core::workspace::DEFAULT_SPEC_DIR,
                        id,
                        speclink_core::model::META_FILE,
                    ),
                    reason: skipped.reason.clone(),
                };
                return Err(RemoteError {
                    message: broken.to_string(),
                    reason: Some("invalid_config".to_string()),
                    status: None,
                    evidence: None,
                });
            }
            let stage = change_stage(dragged);
            // 欄成員＝畫面上同欄的全部卡，含 plan 略過的卡（壞 meta 排在欄尾）：board
            // resource 寫得進它的 rank，拖到它之後也要落在欄尾，所以它照常參與重派與落點。
            let members: Vec<(&str, bool)> = ordered
                .iter()
                .filter(|(c, _)| change_stage(c) == stage)
                .map(|(c, entry)| (c.name.as_str(), entry.is_some()))
                .collect();
            let column: Vec<&str> = members.iter().map(|(name, _)| *name).collect();
            // 缺 rank 或 rank 序與顯示序不一致（plan 以宣告依賴修正過排序）時整欄重派——
            // 判定與本地拖排同一條（rank::ranked_in_order）。
            let current: Vec<Option<&str>> =
                column.iter().map(|m| doc.changes.get(*m).map(String::as_str)).collect();
            let respread = !speclink_core::rank::ranked_in_order(&current);
            let ranks = ensure_column_ranks(&column, &mut doc.changes, respread);
            let key = speclink_core::rank::neighbor_midpoint(&ranks, prev_id, next_id);
            doc.changes.insert(id.to_string(), key);
            if let Some(plan) = &snapshot.plan {
                // 拖放後的序列＝plan 有配置的欄成員依新 rank 排序：plan 略過的卡不列入——
                // 引擎視對它的依賴為已滿足，與本機拖排（引擎 move_rank 寫入前的依賴檢查）的判定範圍相同。只擋
                // 涉及被拖卡的配對，訊息與 local 同一句（引擎的同一判定）。
                let mut sequence: Vec<&str> = members
                    .iter()
                    .filter(|(_, placed)| *placed)
                    .map(|(name, _)| *name)
                    .collect();
                sort_with_ranks(&mut sequence, &doc.changes, |name| *name);
                let depends_on: BTreeMap<String, Vec<String>> = plan
                    .changes
                    .iter()
                    .map(|e| (e.name.clone(), e.depends_on.clone()))
                    .collect();
                speclink_core::plan::blocked_move(&sequence, &depends_on, id).map_err(
                    |blocked| RemoteError {
                        message: blocked.to_string(),
                        reason: Some("refused".to_string()),
                        status: None,
                        evidence: None,
                    },
                )?;
            }
        }
        "discussion" => {
            let mut ordered = snapshot.discussions.clone();
            overlay_discussions_order(&mut ordered, &doc);
            if !ordered.iter().any(|d| d.slug == id) {
                return Err(card_not_found(id));
            }
            let column: Vec<&str> = ordered.iter().map(|d| d.slug.as_str()).collect();
            let unranked = column.iter().any(|slug| !doc.discussions.contains_key(*slug));
            let ranks = ensure_column_ranks(&column, &mut doc.discussions, unranked);
            let key = speclink_core::rank::neighbor_midpoint(&ranks, prev_id, next_id);
            doc.discussions.insert(id.to_string(), key);
        }
        other => {
            return Err(RemoteError {
                message: format!("無效的卡片類別：{other}"),
                reason: Some("invalid_argument".to_string()),
                status: None,
                evidence: None,
            })
        }
    }
    serde_json::to_string(&doc).map_err(|error| RemoteError {
        message: format!("board resource 序列化失敗：{error}"),
        reason: None,
        status: None,
        evidence: None,
    })
}

/// remote 的討論記錄回應：與本地的 `speclink_desktop_core::discussions::DiscussionDocument`
/// 同形（`{ content, cuts }`），`cuts` 原樣轉交 server 回應的 protocol 型別（同
/// [`RemoteChangeList`] 的 `unpromoted_cuts`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemoteDiscussionDocument {
    pub content: String,
    pub cuts: Vec<DiscussionCut>,
}

/// server 回 404 讀成「沒有內容」（與本地語意一致），其他錯誤原樣上拋——離線或
/// server 出錯不得被讀成沒有內容。
pub(crate) fn none_if_missing<T>(found: Result<T, RemoteError>) -> Result<Option<T>, RemoteError> {
    match found {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.status == Some(404) => Ok(None),
        Err(error) => Err(error),
    }
}

/// 讀文件的結果只取內文，404 照 [`none_if_missing`] 讀成 `None`。各端點回的文件型別不同，
/// 所以由呼叫端給取內文的方式。
pub(crate) fn content_if_found<T>(
    found: Result<T, RemoteError>,
    content: impl FnOnce(T) -> String,
) -> Result<Option<String>, RemoteError> {
    Ok(none_if_missing(found)?.map(content))
}

/// GET /discussions/{slug} 的結果轉成桌面的討論記錄回應（舊 server 缺 `cuts` 時
/// protocol 已讀作空陣列），404 與本地語意一致為 None。
pub(crate) fn discussion_document_of(
    shown: Result<ShowDiscussionResponse, RemoteError>,
) -> Result<Option<RemoteDiscussionDocument>, RemoteError> {
    let shown = none_if_missing(shown)?;
    Ok(shown.map(|shown| RemoteDiscussionDocument { content: shown.content, cuts: shown.cuts }))
}

/// 拖排寫回的 CAS 收斂迴圈（決策 5）：讀現況 → 重算全文 → PUT 帶 If-Match；
/// 409 重讀重算重試恰一次，再敗原樣回錯——呼叫端刷新 server 現況，絕不保留
/// 未落檔的假象順序。
pub(crate) fn reorder_via(
    read: impl Fn() -> Result<BoardSnapshot, RemoteError>,
    put: impl Fn(&str, u64) -> Result<(), RemoteError>,
    kind: &str,
    id: &str,
    prev_id: Option<&str>,
    next_id: Option<&str>,
) -> Result<(), RemoteError> {
    let mut retried = false;
    loop {
        let snapshot = read()?;
        let text = reorder_full_text(&snapshot, kind, id, prev_id, next_id)?;
        match put(&text, snapshot.revision) {
            Ok(()) => return Ok(()),
            Err(error)
                if !retried && error.reason.as_deref() == Some("revision_conflict") =>
            {
                retried = true;
            }
            Err(error) => return Err(error),
        }
    }
}

/// 逐操作的 capability 描述（決策 2）：來源＝決策 1 矩陣常量＋handshake 的
/// events 宣告。serde 化即隨 remote_open 回 TS 的 payload；UI 據此停用
/// affordance。本地 session 的對應描述全真——同一 UI 路徑、零分岐維護。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteCapabilities {
    // (a) 直達
    pub list_changes: bool,
    pub list_specs: bool,
    pub status: bool,
    pub get_document: bool,
    pub set_task_done: bool,
    pub archive: bool,
    pub list_discussions: bool,
    pub get_discussion_document: bool,
    pub promote_discussion: bool,
    pub archive_discussion: bool,
    // (b) 組合
    pub set_all_tasks: bool,
    // 新增的 server 純讀取面（封存、搜尋、正式規格內文）
    pub list_archived: bool,
    pub get_archived_document: bool,
    pub archived_capabilities: bool,
    pub search_workspace: bool,
    pub get_spec_document: bool,
    // 動詞端點直達（remote-verb-parity）：唯讀衍生查詢全 role 真、寫入動詞
    // 依 handshake 的 role 呈現（server 仍是最終權限防線）。
    pub validate: bool,
    pub analyze: bool,
    pub delete_change: bool,
    pub move_task: bool,
    // 看板拖排直達 board resource（remote-board-order 決策 7）：依 role 翻真
    //（editor 真、reader 假——server 的 PUT /board-order 以同一 role bit 強制）。
    pub reorder_card: bool,
    /// 前置編輯（add-change-plan-remote D7）：與 reorderCard 同源依 role 翻真
    ///（server 的 POST /changes/{name}/depends 以 editor role 強制）——reader
    /// 的排程分頁因此唯讀、不長編輯控制項。
    pub set_depends: bool,
    // change 詮釋資料與 capability 清單（remote-read-parity）：ChangeStatus
    // 已攜歸屬四欄與 deltaCapabilities，TS 端以既有 remote_status payload
    // 映射實作——資料在 wire 上，capability 為真；舊 server 不送的欄位以
    // 缺席呈現（誠實降級，缺的是欄位而非能力）。
    pub change_meta: bool,
    pub change_capabilities: bool,
    /// 認領（remote-claim-ownership D4）：RemoteOnly 動詞，依 handshake role
    /// 呈現。wire 的 capability 宣告沒有專屬的 claim 位，而 editor 限定的寫入
    /// 動詞共用同一道 role 閘門——沿 reorderCard 借 policyWrite 的既有作法，
    /// 由 deleteChange 這個「本 membership 可寫 change」的宣告代讀角色。
    pub claim: bool,
    /// 此 membership 是否可寫 workflow policy；server 仍是最終權限防線。
    pub policy_write: bool,
    /// handshake 宣告了事件能力（SSE transport 或 polling）——缺席時 UI 退化
    /// 為手動重整。
    pub live_updates: bool,
}

impl RemoteCapabilities {
    fn from_binding(binding: &BindingResponse) -> RemoteCapabilities {
        let events = &binding.capabilities.events;
        let live_updates = events.polling.is_some()
            || events
                .transports
                .iter()
                .any(|t| t.kind == TransportKind::Sse);
        // 「本 membership 可寫 change」的既有宣告（claim 同源）：server 對 reader
        // 的每個寫入都回 403，寫入面隨它停用（server-reader-write-guard D5）。
        // 下方 reorder_card／set_depends 沿用的 policyWrite 與 deleteChange 在
        // server 端都等於 editor 角色，兩個來源等價。
        let writable = binding.capabilities.delete_change;
        RemoteCapabilities {
            list_changes: true,
            list_specs: true,
            status: true,
            get_document: true,
            set_task_done: writable,
            archive: writable,
            list_discussions: true,
            get_discussion_document: true,
            promote_discussion: writable,
            archive_discussion: writable,
            set_all_tasks: writable,
            list_archived: true,
            get_archived_document: true,
            archived_capabilities: true,
            search_workspace: true,
            get_spec_document: true,
            validate: binding.capabilities.validate,
            analyze: binding.capabilities.analyze,
            delete_change: binding.capabilities.delete_change,
            move_task: binding.capabilities.move_task,
            reorder_card: binding.capabilities.policy_write,
            set_depends: binding.capabilities.policy_write,
            change_meta: true,
            change_capabilities: true,
            claim: writable,
            policy_write: binding.capabilities.policy_write,
            live_updates,
        }
    }
}

/// `/config` 經 desktop-core 文字 seam 後交給前端的設定快照。remote 無
/// `.speclink.yaml` 面，仍保留空 app 欄位以沿用 SettingsSnapshot 的穩定形狀。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSettingsSnapshot {
    pub app: AppSettings,
    pub workflow: RemoteWorkflowSettings,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteWorkflowSettings {
    #[serde(flatten)]
    pub settings: WorkflowSettings,
    pub revision: u64,
}

/// Tauri 保留 remote protocol 的 machine-readable reason/status，讓前端可將
/// revision_conflict 與一般錯誤分流；message 仍是使用者可讀單行文字。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSettingsError {
    pub message: String,
    pub reason: Option<String>,
    pub status: Option<u16>,
}

impl RemoteSettingsError {
    pub fn local(message: impl Into<String>) -> RemoteSettingsError {
        RemoteSettingsError {
            message: message.into(),
            reason: Some("invalid_config".to_string()),
            status: None,
        }
    }

    pub fn command(message: impl Into<String>) -> RemoteSettingsError {
        RemoteSettingsError {
            message: message.into(),
            reason: None,
            status: None,
        }
    }
}

impl From<RemoteError> for RemoteSettingsError {
    fn from(error: RemoteError) -> Self {
        RemoteSettingsError {
            message: error.message,
            reason: error.reason,
            status: error.status,
        }
    }
}

/// handshake 成功的開啟結果：locator 識別、顯示名與 capability 描述——
/// serde 化即 remote_open 回 TS 的 payload。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteOpenInfo {
    pub project_key: String,
    pub project_name: String,
    pub repo_key: String,
    pub repo_name: String,
    pub capabilities: RemoteCapabilities,
}

/// 討論清單的 TS 形狀：active＋archived（決策 1——listDiscussions 直達，
/// 背後是兩次 `/discussions` 查詢）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionLists {
    pub active: Vec<DiscussionInfo>,
    pub archived: Vec<DiscussionInfo>,
}

/// 組合類寫入中止時的回報：已完成筆數＋當下錯誤（規格「批次任務操作……
/// 中途失敗 SHALL 中止並回報已完成筆數」）。
#[derive(Debug)]
pub struct SetTasksFailure {
    pub completed: usize,
    pub error: RemoteError,
}

impl std::fmt::Display for SetTasksFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "批次寫回中止（已完成 {} 筆）：{}", self.completed, self.error)
    }
}

/// 退回提案中失敗時交給前端的文字：帶守門證據時與本地 bridge 用同一個轉譯（前端守門
/// 對話框只認一種形狀），沒有證據就是原訊息。
pub(crate) fn revert_error_text(error: RemoteError) -> String {
    match error.evidence {
        Some(evidence) => {
            speclink_desktop_core::manage::revert_blocked_error(evidence.checked_tasks, &evidence.touched_files)
        }
        None => error.message,
    }
}

/// 以 project[/repo] 識別對 origin handshake（決策 6，fail-closed）：成功回
/// workspace 把手與開啟結果；任何失敗（403/404/多義）原樣回錯、不建立任何
/// runtime 狀態。
pub fn open_workspace(
    origin: &str,
    target: &str,
    manager: &Arc<TokenManager>,
    credentials: &dyn CredentialStore,
) -> Result<(RemoteWorkspace, RemoteOpenInfo), RemoteError> {
    let (project, repo) = match target.split_once('/') {
        Some((project, repo)) => (project.trim(), Some(repo.trim().to_string())),
        None => (target.trim(), None),
    };
    let project_base = format!(
        "{}/api/speclink/v1/projects/{project}",
        origin.trim_end_matches('/')
    );
    let repo_header = repo.clone();
    let binding = manager.execute(credentials, |token| {
        Client::new(&project_base, token, repo_header.as_deref()).handshake()
    })?;
    let info = RemoteOpenInfo {
        project_key: binding.project.key.clone(),
        project_name: binding.project.name.clone(),
        repo_key: binding.repo.key.clone(),
        repo_name: binding.repo.name.clone(),
        capabilities: RemoteCapabilities::from_binding(&binding),
    };
    let workspace = RemoteWorkspace {
        stream: stream_of(&project_base, &binding),
        project_base,
        // 以 handshake 裁定後的 repo 為準（省略 repo 時 server 綁定唯一 repo）。
        repo: binding.repo.key,
        manager: Arc::clone(manager),
        access: None,
    };
    Ok((workspace, info))
}

/// 握手宣告的事件串流（D4）：第一個 sse transport 的 url，經
/// [`speclink_remote::events::stream_url`] 對專案的 API 位址解析。沒有宣告 sse、
/// 宣告的網址與 Server 不同 origin 或無法解析時是 `None`——Desktop 這時只輪詢。
fn stream_of(project_base: &str, binding: &BindingResponse) -> Option<StreamUrl> {
    let declared = binding.capabilities.events.transports.iter().find(|t| t.kind == TransportKind::Sse)?;
    speclink_remote::events::stream_url(project_base, &declared.url)
}

/// 每個 remote 分頁（connection／project／repo）握手宣告的事件串流：開啟時記下，
/// 訂閱時讀取。網址會收到存取憑證，所以只留在 Rust 端，不送給前端、也不由前端
/// 轉交回來。沒有條目＝沒有可用的串流，只輪詢。
#[derive(Default)]
pub struct DeclaredStreams(std::sync::Mutex<HashMap<String, HashMap<(String, String), StreamUrl>>>);

impl DeclaredStreams {
    /// 記下一次握手的結果；`None` 清掉這個分頁先前的網址。
    pub fn remember(&self, connection_id: &str, project: &str, repo: &str, stream: Option<StreamUrl>) {
        let mut connections = self.0.lock().expect("streams lock");
        let tabs = connections.entry(connection_id.to_string()).or_default();
        let tab = (project.to_string(), repo.to_string());
        match stream {
            Some(stream) => tabs.insert(tab, stream),
            None => tabs.remove(&tab),
        };
    }

    pub fn get(&self, connection_id: &str, project: &str, repo: &str) -> Option<StreamUrl> {
        let connections = self.0.lock().expect("streams lock");
        connections.get(connection_id)?.get(&(project.to_string(), repo.to_string())).cloned()
    }

    /// 連線移除時，它的分頁記下的網址一起丟掉。
    pub fn forget_connection(&self, connection_id: &str) {
        self.0.lock().expect("streams lock").remove(connection_id);
    }
}

/// 訂閱一個分頁握手宣告的事件串流。每次訂閱都重讀 `streams`，所以之後的握手換了
/// 網址，下一次重連就用新的。沒有可用的網址時不發任何請求、回一個錯誤：事件管理器
/// 對訂閱失敗只做輪詢，不呈現錯誤，也不算連線失敗（請求沒有經過 `manager`）。
pub fn subscribe_declared(
    streams: &DeclaredStreams,
    connection_id: &str,
    project: &str,
    repo: &str,
    manager: &TokenManager,
    credentials: &dyn CredentialStore,
    last_event_id: Option<u64>,
) -> Result<speclink_remote::events::EventStream, RemoteError> {
    let Some(stream) = streams.get(connection_id, project, repo) else {
        return Err(unavailable(
            "the handshake declares no usable event stream — converging via sync-state".to_string(),
        ));
    };
    manager.execute(credentials, |token| {
        speclink_remote::events::subscribe(&stream, token, Some(repo), last_event_id)
    })
}

/// chooser 在選定 project/repo 前讀取登入者可見 scopes。此請求只有 bearer，
/// 不攜帶 fabricated repo header；membership 過濾由 server 負責。
pub fn list_scopes(
    origin: &str,
    manager: &Arc<TokenManager>,
    credentials: &dyn CredentialStore,
) -> Result<ScopesResponse, RemoteError> {
    let api_root = format!("{}/api/speclink/v1", origin.trim_end_matches('/'));
    manager.execute(credentials, |token| {
        Client::new(&api_root, token, None).list_scopes()
    })
}

/// Server 對一個 checkout 的工具回應的技能，連同那個 checkout 的工具選集。
pub struct ServedSkills {
    selection: ToolSelection,
    response: SkillsResponse,
}

impl ServedSkills {
    /// 技能檔更新的後半：把全文寫進 `checkout`。和 CLI 的 `speclink update` 用同一個
    /// 安裝函式——檔案集合等於 Server 的回應，不經降級守門；回應和 checkout 對不上時在
    /// 任何寫入之前拒絕。回報和本機的更新同形，失敗為單行訊息。
    pub fn install(self, checkout: &Path) -> Result<serde_json::Value, RemoteError> {
        let installed = remote_skills::install(checkout, self.selection, self.response)
            .map_err(|e| unavailable(e.to_string().lines().next().unwrap_or_default().to_string()))?;
        Ok(speclink_desktop_core::project::update_outcome_payload(&installed.outcome))
    }
}

/// 一個 handshake 成功後的 remote workspace 把手：資料面操作的 (a) 直達與
/// (b) 組合實作，全部經 TokenManager 逐請求建構 Client（決策 4、7）。
pub struct RemoteWorkspace {
    project_base: String,
    repo: String,
    manager: Arc<TokenManager>,
    /// 握手宣告的事件串流（[`stream_of`]）。只有 [`open_workspace`] 握手建立的把手
    /// 才有；[`RemoteWorkspace::at`] 沒有握手，所以是 `None`。
    stream: Option<StreamUrl>,
    /// 寫入前要問的：這個分頁目前的存取狀態（[`RemoteWorkspace::guarded_by`]）。
    access: Option<Arc<dyn Fn() -> AccessState + Send + Sync>>,
}

// 手寫 Debug：TokenManager 持有 bearer，絕不進任何 Debug 輸出。
impl std::fmt::Debug for RemoteWorkspace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteWorkspace")
            .field("project_base", &self.project_base)
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}

impl RemoteWorkspace {
    /// 以已知的 locator 識別直接建構把手——open 之後的資料面呼叫走這裡
    /// （handshake 是 session 前置、不是逐請求前置），命令層據此無狀態重建。
    pub fn at(
        origin: &str,
        project: &str,
        repo: &str,
        manager: &Arc<TokenManager>,
    ) -> RemoteWorkspace {
        RemoteWorkspace {
            project_base: format!(
                "{}/api/speclink/v1/projects/{project}",
                origin.trim_end_matches('/')
            ),
            repo: repo.to_string(),
            manager: Arc::clone(manager),
            stream: None,
            access: None,
        }
    }

    /// 讓這個把手的每個寫入先問 `access`（這個分頁目前的存取狀態，正式程式裡是
    /// 事件管理器的 `access_of`）：被拒時立即拒絕，不送出請求、不排隊。
    pub fn guarded_by(mut self, access: impl Fn() -> AccessState + Send + Sync + 'static) -> RemoteWorkspace {
        self.access = Some(Arc::new(access));
        self
    }

    /// 寫入的前置檢查：連線可寫（離線與需要重新登入時拒絕），而且這個分頁沒有
    /// 存取被拒。
    fn ensure_write_allowed(&self) -> Result<(), RemoteError> {
        self.manager.ensure_write_allowed()?;
        match self.access.as_ref().map(|access| access()) {
            Some(AccessState::Denied { reason }) => Err(access_denied_rejected(reason)),
            Some(AccessState::Allowed) | None => Ok(()),
        }
    }

    /// 這次握手宣告的事件串流；`None` 時只輪詢。開啟分頁的一方把它記進
    /// [`DeclaredStreams`]。
    pub fn declared_stream(&self) -> Option<&StreamUrl> {
        self.stream.as_ref()
    }

    /// 逐請求建構 Client 執行一擊（token 生命週期由 TokenManager 承擔）。
    fn run<T>(
        &self,
        credentials: &dyn CredentialStore,
        call: impl Fn(&Client) -> Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        self.manager.execute(credentials, |token| {
            call(&Client::new(&self.project_base, token, Some(&self.repo)))
        })
    }

    fn run_write<T>(
        &self,
        credentials: &dyn CredentialStore,
        call: impl Fn(&Client) -> Result<T, RemoteError>,
    ) -> Result<T, RemoteError> {
        self.ensure_write_allowed()?;
        self.run(credentials, call)
    }

    /// 清單同時取 board resource 與 plan 於 Rust 側合併排序（決策 4；
    /// add-change-plan-remote D5）：UI 與 TS 層不做排序、不知道 board resource
    /// 存在。board resource 讀取失敗（端點缺席的舊 server）視為缺席；plan 的
    /// 失敗交給 `merge_plan` 分流。
    ///
    /// `checkout` 是這個 remote 專案綁定的本機工作副本（沒有就是 `None`）。有的話，
    /// 任務數相符的已蓋章變更各多取一次單筆回應，拿它的 scope 比 checkout 裡的檔案
    /// （[`refine_with_checkout`]）；那一次讀取失敗時維持只比任務數的結果，清單不因此失敗。
    pub fn list_changes(
        &self,
        credentials: &dyn CredentialStore,
        checkout: Option<&Path>,
    ) -> Result<RemoteChangeList, RemoteError> {
        let response = self.run(credentials, |client| client.list_changes())?;
        let board = self.board_order_doc(credentials);
        let plan = self.run(credentials, |client| client.plan());
        let mut list = merge_plan(response.changes, &board, plan);
        if let Some(root) = checkout {
            let stamped = list
                .changes
                .iter_mut()
                .filter(|item| [&REVIEW, &VERIFY].into_iter().any(|st| stamp_holds_so_far(&item.summary, st)));
            for item in stamped {
                let name = item.summary.name.clone();
                if let Ok(status) = self.run(credentials, |client| client.get_change(&name)) {
                    refine_with_checkout(item, status.review.as_ref(), status.verify.as_ref(), root);
                }
            }
        }
        Ok(list)
    }

    /// 讀 board resource 並解析為桌面側形狀；任何讀取失敗與缺席同義
    /// （決策 6：爆炸半徑＝退回預設序）。
    fn board_order_doc(&self, credentials: &dyn CredentialStore) -> BoardOrderDoc {
        let content = self
            .run(credentials, |client| client.board_order())
            .ok()
            .and_then(|response| response.content);
        BoardOrderDoc::from_content(content.as_deref())
    }

    pub fn list_specs(
        &self,
        credentials: &dyn CredentialStore,
    ) -> Result<RemoteSpecList, RemoteError> {
        self.run(credentials, |client| client.list_specs()).map(spec_list_items)
    }

    /// Server 提供給 `checkout` 的工具的技能（remote-skill-delivery D6），連同解析好的
    /// 工具選集：握手沒有宣告技能、或 checkout 沒有任何工具時為 None。`contents` 為 false
    /// 時只有摘要。
    fn served_skills(
        &self,
        credentials: &dyn CredentialStore,
        checkout: &Path,
        contents: bool,
    ) -> Result<Option<ServedSkills>, RemoteError> {
        let app = AppConfig::load(&checkout.join(".speclink.yaml")).map_err(|e| unavailable(e.to_string()))?;
        // 無效的描述子不成為目標：探測略過它，更新由安裝計畫在寫入前回報。
        let selection = ToolSelection::resolve(checkout, &app);
        let targets = remote_skills::targets_of(&selection);
        if targets.is_empty() {
            return Ok(None);
        }
        if self.run(credentials, |client| client.handshake())?.capabilities.skills.is_none() {
            return Ok(None);
        }
        let request = SkillsRequest { targets, contents };
        let response = self.run(credentials, |client| client.skills(&request))?;
        Ok(Some(ServedSkills { selection, response }))
    }

    /// 技能檔探測：以 Server 的摘要比對 checkout，不下載全文。Server 沒有提供技能時
    /// 為 None（沒有可比的基準，前端不提示）。
    pub fn probe_assets(
        &self,
        credentials: &dyn CredentialStore,
        checkout: &Path,
    ) -> Result<Option<serde_json::Value>, RemoteError> {
        Ok(self.served_skills(credentials, checkout, false)?.map(|served| {
            let digests = remote_skills::digests(&served.response);
            speclink_desktop_core::project::probe_remote_assets_at(checkout, &served.response.version, &digests)
        }))
    }

    /// 技能檔更新的前半：向 Server 取得 `checkout` 的工具的技能全文。不寫任何檔案——
    /// 寫入在 [`ServedSkills::install`]，命令層只在那一段暫停檔案監看。
    pub fn skills_to_install(
        &self,
        credentials: &dyn CredentialStore,
        checkout: &Path,
    ) -> Result<ServedSkills, RemoteError> {
        self.served_skills(credentials, checkout, true)?
            .ok_or_else(|| unavailable("這台 Server 沒有提供技能".to_string()))
    }

    /// GET `/config` 的文件原文一律經 desktop-core from-text seam；revision
    /// 與解析結果同一份 response snapshot，避免欄位與 CAS token 分裂。
    pub fn read_settings(
        &self,
        credentials: &dyn CredentialStore,
    ) -> Result<RemoteSettingsSnapshot, RemoteSettingsError> {
        let config = self
            .run(credentials, |client| client.config())
            .map_err(RemoteSettingsError::from)?;
        Ok(RemoteSettingsSnapshot {
            app: AppSettings {
                tools: Vec::new(),
                custom_tools: Vec::new(),
                parse_error: None,
            },
            workflow: RemoteWorkflowSettings {
                settings: read_workflow_settings_from_text(config.content.as_deref()),
                revision: config.revision,
            },
        })
    }

    /// 政策欄位 targeted rewrite：GET 全文 → desktop-core 的遠端改寫入口（worktree 與沒改選
    /// 的無效值沿用文件當下的值）→ PUT 全文＋畫面讀得的 expected revision。PUT 仍由 server
    /// 做 role／驗證／CAS。
    pub fn write_workflow_fields(
        &self,
        credentials: &dyn CredentialStore,
        fields: &WorkflowPolicyFields,
        expected_revision: u64,
    ) -> Result<u64, RemoteSettingsError> {
        self.ensure_write_allowed()
            .map_err(RemoteSettingsError::from)?;
        let config = self
            .run(credentials, |client| client.config())
            .map_err(RemoteSettingsError::from)?;
        let rewritten = rewrite_remote_workflow_fields_text(
            config.content.as_deref().unwrap_or_default(),
            fields,
        )
        .map_err(RemoteSettingsError::local)?;
        self.run_write(credentials, |client| {
            client.put_config(&rewritten, expected_revision)
        })
        .map(|response| response.revision)
        .map_err(RemoteSettingsError::from)
    }

    /// schema 鍵 targeted rewrite（desktop-schema-panel design D2）：GET 全文 →
    /// 引擎 byte-preserving setter → PUT 全文＋expected revision。與政策欄位
    /// 寫入同一條 revision 守門通道，壞檔在 setter 即拒。
    pub fn write_workflow_schema(
        &self,
        credentials: &dyn CredentialStore,
        name: &str,
        expected_revision: u64,
    ) -> Result<u64, RemoteSettingsError> {
        self.ensure_write_allowed()
            .map_err(RemoteSettingsError::from)?;
        let config = self
            .run(credentials, |client| client.config())
            .map_err(RemoteSettingsError::from)?;
        let rewritten =
            speclink_core::config::set_workflow_schema_text(config.content.as_deref(), name)
                .map_err(|e| RemoteSettingsError::local(e.to_string()))?;
        self.run_write(credentials, |client| {
            client.put_config(&rewritten, expected_revision)
        })
        .map(|response| response.revision)
        .map_err(RemoteSettingsError::from)
    }

    /// context/rules/review targeted rewrite；未指定的區塊不觸及，空值沿用 seam 的
    /// 移除語意。沒有任何省略 expected revision 的寫入路徑。
    pub fn write_workflow_content(
        &self,
        credentials: &dyn CredentialStore,
        edit: &ContentEdit,
        expected_revision: u64,
    ) -> Result<u64, RemoteSettingsError> {
        self.ensure_write_allowed()
            .map_err(RemoteSettingsError::from)?;
        let config = self
            .run(credentials, |client| client.config())
            .map_err(RemoteSettingsError::from)?;
        let rewritten = rewrite_workflow_content_text(config.content.as_deref().unwrap_or_default(), edit)
            .map_err(RemoteSettingsError::local)?;
        self.run_write(credentials, |client| {
            client.put_config(&rewritten, expected_revision)
        })
        .map(|response| response.revision)
        .map_err(RemoteSettingsError::from)
    }

    pub fn list_archived(
        &self,
        credentials: &dyn CredentialStore,
    ) -> Result<RemoteArchivedList, RemoteError> {
        let archived = self
            .run(credentials, |client| client.archived_list())?
            .archived
            .into_iter()
            .map(|item| RemoteArchivedItem {
                review_status: outcome_status(&REVIEW, item.review_outcome.as_ref()),
                verify_status: outcome_status(&VERIFY, item.verify_outcome.as_ref()),
                item,
            })
            .collect();
        Ok(RemoteArchivedList { archived })
    }

    pub fn spec_document(
        &self,
        credentials: &dyn CredentialStore,
        capability: &str,
    ) -> Result<SpecDocumentResponse, RemoteError> {
        self.run(credentials, |client| client.spec_document(capability))
    }

    pub fn search_workspace(
        &self,
        credentials: &dyn CredentialStore,
        query: &str,
    ) -> Result<SearchResponse, RemoteError> {
        self.run(credentials, |client| client.search(query))
    }

    pub fn archived_document(
        &self,
        credentials: &dyn CredentialStore,
        dated_name: &str,
        artifact: &str,
    ) -> Result<SpecDocumentResponse, RemoteError> {
        self.run(credentials, |client| {
            client.archived_artifact(dated_name, artifact)
        })
    }

    pub fn archived_capabilities(
        &self,
        credentials: &dyn CredentialStore,
        dated_name: &str,
    ) -> Result<Vec<String>, RemoteError> {
        self.run(credentials, |client| {
            client.archived_capabilities(dated_name)
        })
    }

    /// 一站的活工單（drawer-quality-ticket-tab D2）：`GET /changes/{name}/{station}`
    /// 的結構化 rounds。404（無工單或 change 不存在）→ `None`；其他錯誤原樣上拋
    /// ——離線不得被讀成「沒有工單」。參數順序同鄰近的 `document(credentials, change,
    /// artifact)`：change 在前、站別在後。
    pub fn station_ticket(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        station: &str,
    ) -> Result<Option<ReviewTicketResponse>, RemoteError> {
        self.run(credentials, |client| client.station_ticket_if_any(station, change))
    }

    /// 遠端活工單的前端資料：[`Self::station_ticket`] 的 rounds 經 [`station_ticket_payload`]
    /// 組成與本機同形的資料；無工單與不認得的 rules baseline 都是 `None`。不認得的站別
    /// 不拼 URL、不送請求，直接 `None`。
    pub fn live_ticket_json(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        station: &str,
    ) -> Result<Option<serde_json::Value>, RemoteError> {
        let Some(st) = station_by_noun(station) else {
            return Ok(None);
        };
        Ok(self.station_ticket(credentials, change, st.noun)?.and_then(station_ticket_payload))
    }

    /// 遠端封存工單的前端資料：封存文件端點只給原文，取回後交引擎解析；沒有帶走（404）
    /// 與格式壞掉都是 `None`。不認得的站別不送請求，直接 `None`。
    pub fn archived_ticket_json(
        &self,
        credentials: &dyn CredentialStore,
        dated_name: &str,
        station: &str,
    ) -> Result<Option<serde_json::Value>, RemoteError> {
        let Some(st) = station_by_noun(station) else {
            return Ok(None);
        };
        let document = none_if_missing(self.archived_document(credentials, dated_name, st.doc))?;
        Ok(document.and_then(|document| ticket_json_from_text(st.noun, &document.content)))
    }

    pub fn change_status(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
    ) -> Result<ChangeStatus, RemoteError> {
        self.run(credentials, |client| client.get_change(change))
    }

    pub fn document(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        artifact: &str,
    ) -> Result<ArtifactContent, RemoteError> {
        let artifact = artifact_id(artifact);
        self.run(credentials, |client| client.get_artifact(change, artifact))
    }

    pub fn set_task_done(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        task: &str,
        done: bool,
    ) -> Result<(), RemoteError> {
        self.run_write(credentials, |client| {
            if done {
                client.task_done(change, task, &[], None).map(|_| ())
            } else {
                client.task_undone(change, task).map(|_| ())
            }
        })
    }

    pub fn claim(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
    ) -> Result<ClaimResponse, RemoteError> {
        self.run_write(credentials, |client| client.claim(change))
    }

    /// 前置的新增與移除（add-change-plan-remote D7）：POST /changes/{name}/depends，
    /// 守門與訊息都是 server 轉發的引擎原文；離線時寫入即拒。
    pub fn set_depends(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        on: &[String],
        remove: bool,
    ) -> Result<(), RemoteError> {
        self.run_write(credentials, |client| client.set_depends(change, on, remove))
            .map(|_| ())
    }

    /// 退回提案中:打 DELETE /changes/{name}/in-progress。200 Ack 涵蓋實際
    /// 移除與未開工冪等;守門 409 的證據落在 RemoteError::evidence,由
    /// [`revert_error_text`] 轉為與本地 bridge 同形狀的結構化錯誤 JSON。
    pub fn revert_change_to_proposed(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
    ) -> Result<(), RemoteError> {
        // 回應的 removed 旗標 desktop 用不到——看板靠重讀清單刷新，不看這句回報。
        self.run_write(credentials, |client| client.in_progress_remove(change)).map(|_| ())
    }

    /// validate 動詞（唯讀衍生查詢）：wire DTO 轉回引擎型別，序列化後與本地
    /// verbs::validate_at 的 payload 同形（remote-verb-parity）。
    pub fn validate(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
    ) -> Result<speclink_core::validate::ValidationResult, RemoteError> {
        self.run(credentials, |client| client.validate_change(change))
            .map(speclink_remote::convert::validation_result)
    }

    /// analyze 動詞（唯讀衍生查詢）：payload 與本地 verbs::analyze_at 同形。
    pub fn analyze(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
    ) -> Result<speclink_core::analyzer::AnalyzeReport, RemoteError> {
        self.run(credentials, |client| client.analyze_change(change))
            .map(speclink_remote::convert::analyze_report)
    }

    /// 刪除變更＝server 端 discard 全語意（guard/unlink/原子刪除）；force 由
    /// 呼叫端決定（桌面固定 true——決策 3：與本地無 guard 直刪同模式）。
    pub fn delete_change(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        force: bool,
    ) -> Result<(), RemoteError> {
        self.run_write(credentials, |client| client.discard(change, force))
            .map(|_| ())
    }

    /// 任務搬移：index 定址直達 server 端點，重編號效果與本地拖排一致。
    pub fn move_task(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        from: usize,
        to: usize,
        before: Option<bool>,
    ) -> Result<(), RemoteError> {
        self.run_write(credentials, |client| client.move_task(change, from, to, before))
            .map(|_| ())
    }

    /// 封存。兩個 carry 旗標是三選項對話框「照樣帶走」的結果（station-status-and-landing
    /// D7）：帶著該站未結的工單封存。一般封存兩者都是 false。
    pub fn archive(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        carry_review: bool,
        carry_verify: bool,
    ) -> Result<ArchiveResponse, RemoteError> {
        let flags = ArchiveFlags { carry_review, carry_verify, ..Default::default() };
        self.run_write(credentials, |client| client.archive(change, flags))
    }

    /// 三選項對話框的「放棄審查／放棄驗證」：刪掉該站的工單。`station` 只認引擎的站別詞
    /// （`review`／`verify`）；其他值在檢查可否寫入之前就回錯，不拼 URL、不送請求。
    pub fn discard_station(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        station: &str,
    ) -> Result<(), RemoteError> {
        let st = station_by_noun(station).ok_or_else(|| RemoteError {
            message: format!("unknown station: {station}"),
            reason: Some("invalid_argument".to_string()),
            status: None,
            evidence: None,
        })?;
        self.run_write(credentials, |client| client.station_discard(st.noun, change)).map(|_| ())
    }

    /// active 討論同樣疊 board resource 排序 overlay（決策 4）；archived 清單
    /// 不屬看板、維持 server 回傳序。
    pub fn list_discussions(
        &self,
        credentials: &dyn CredentialStore,
    ) -> Result<DiscussionLists, RemoteError> {
        let active = self.run(credentials, |client| client.list_discussions(false))?;
        let archived = self.run(credentials, |client| client.list_discussions(true))?;
        let mut active = active.discussions;
        let board = self.board_order_doc(credentials);
        overlay_discussions_order(&mut active, &board);
        Ok(DiscussionLists {
            active,
            archived: archived.discussions,
        })
    }

    /// 看板拖排直達（決策 5）：讀清單＋board resource＋plan → 補章／中點 → 宣告
    /// 依賴檢查 → PUT 全文帶 If-Match；409 重讀重算重試恰一次，再敗原樣回錯（前端
    /// 刷新 server 現況，不留假象順序）。全程不觸碰任何卡片 meta／frontmatter。
    pub fn reorder_card(
        &self,
        credentials: &dyn CredentialStore,
        kind: &str,
        id: &str,
        prev_id: Option<&str>,
        next_id: Option<&str>,
    ) -> Result<(), RemoteError> {
        reorder_via(
            || {
                let changes = self
                    .run(credentials, |client| client.list_changes())?
                    .changes;
                let discussions = self
                    .run(credentials, |client| client.list_discussions(false))?
                    .discussions;
                let board = self.run(credentials, |client| client.board_order())?;
                // 只有變更卡用得到 plan，而且必須在 board resource 之後讀：plan 反映的 board
                // 狀態因此不早於 If-Match 的 revision——兩次讀取之間有人寫入時 PUT 會 409
                // 重讀，不會拿舊的顯示序整欄重派、蓋掉別人的拖排。plan 失敗（舊 server、
                // 成環、連線）不擋拖排：沒有顯示序修正與依賴圖可查。
                let plan = if kind == "change" {
                    self.run(credentials, |client| client.plan()).ok()
                } else {
                    None
                };
                Ok(BoardSnapshot {
                    changes,
                    discussions,
                    content: board.content,
                    revision: board.revision,
                    plan,
                })
            },
            |content, revision| {
                self.run_write(credentials, |client| client.put_board_order(content, revision))
                    .map(|_| ())
            },
            kind,
            id,
            prev_id,
            next_id,
        )
    }

    /// 討論記錄全文與 server 解析的刀，與本地的討論記錄回應同形；404 回 None。
    pub fn discussion_document(
        &self,
        credentials: &dyn CredentialStore,
        slug: &str,
    ) -> Result<Option<RemoteDiscussionDocument>, RemoteError> {
        discussion_document_of(self.run(credentials, |client| client.show_discussion(slug)))
    }

    pub fn promote_discussion(
        &self,
        credentials: &dyn CredentialStore,
        slug: &str,
        name: Option<&str>,
    ) -> Result<PromoteDiscussionResponse, RemoteError> {
        // 桌面「轉為變更」不提供最後一刀標記：wire 的 last 一律 false。
        self.run_write(credentials, |client| client.discussion_promote(slug, name, false))
    }

    pub fn archive_discussion(
        &self,
        credentials: &dyn CredentialStore,
        slug: &str,
    ) -> Result<ArchiveDiscussionResponse, RemoteError> {
        self.run_write(credentials, |client| client.discussion_archive(slug))
    }

    /// (b) 組合：逐任務寫回，非原子——中途失敗即中止並回報已完成筆數。
    pub fn set_tasks(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        task_ids: &[String],
        done: bool,
    ) -> Result<usize, SetTasksFailure> {
        self.ensure_write_allowed()
            .map_err(|error| SetTasksFailure {
                completed: 0,
                error,
            })?;
        let mut completed = 0;
        for task in task_ids {
            self.set_task_done(credentials, change, task, done)
                .map_err(|error| SetTasksFailure { completed, error })?;
            completed += 1;
        }
        Ok(completed)
    }

    /// (b) 組合的 setAllTasks：以 server 的任務清單（apply instructions）取
    /// 未達目標態的任務逐筆寫回。
    pub fn set_all_tasks(
        &self,
        credentials: &dyn CredentialStore,
        change: &str,
        done: bool,
    ) -> Result<usize, SetTasksFailure> {
        self.ensure_write_allowed()
            .map_err(|error| SetTasksFailure {
                completed: 0,
                error,
            })?;
        let instructions = self
            .run(credentials, |client| client.apply_instructions(change))
            .map_err(|error| SetTasksFailure {
                completed: 0,
                error,
            })?;
        let pending: Vec<String> = instructions
            .tasks
            .into_iter()
            .filter(|task| task.done != done)
            .map(|task| task.id)
            .collect();
        self.set_tasks(credentials, change, &pending, done)
    }
}

/// 遠端活工單 → 前端工單資料，與本機同一個組裝函式（desktop core 的 `ticket_payload`）。
/// server 比這支 desktop 新、某輪帶來不認得的 rules baseline 時回 `None`（空態），
/// 比照封存原文解析失敗——不把它畫成 replace 的套用規則列。
pub fn station_ticket_payload(ticket: ReviewTicketResponse) -> Option<serde_json::Value> {
    let known = |round: &speclink_protocol::command::ReviewRoundDto| {
        round
            .rules
            .as_ref()
            .is_none_or(|rules| speclink_core::config::ReviewBaseline::parse(&rules.baseline).is_some())
    };
    ticket
        .rounds
        .iter()
        .all(known)
        .then(|| speclink_desktop_core::query::ticket_payload(ticket.rounds))
}

#[cfg(test)]
mod capability_tests {
    use super::{stream_of, DeclaredStreams, RemoteCapabilities};
    use speclink_protocol::binding::{Actor, BindingResponse, Capabilities, ScopeRef};
    use speclink_protocol::events::{EventTransport, EventsDeclaration, PollingDeclaration, TransportKind};

    fn binding_with(capabilities: Capabilities) -> BindingResponse {
        let scope = |key: &str| ScopeRef {
            id: format!("id_{key}"),
            key: key.to_string(),
            name: key.to_string(),
        };
        BindingResponse {
            actor: Actor { id: "u_1".to_string(), name: "Tester".to_string() },
            project: scope("demo"),
            repo: scope("backend"),
            api_version: "1".to_string(),
            engine_version: "0.1.0".to_string(),
            capabilities,
        }
    }

    #[test]
    fn editor_handshake_unlocks_all_write_capabilities_including_board_reorder() {
        // 規格「capability 驅動停用且不偽造缺口」修訂後語意：editor 全操作面
        // 直達，停用清單清空（remote-board-order 決策 7）。
        let caps = RemoteCapabilities::from_binding(&binding_with(Capabilities {
            validate: true,
            analyze: true,
            delete_change: true,
            move_task: true,
            policy_write: true,
            ..Default::default()
        }));
        assert!(caps.validate, "validate follows the handshake");
        assert!(caps.analyze, "analyze follows the handshake");
        assert!(caps.delete_change, "deleteChange follows the handshake");
        assert!(caps.move_task, "moveTask follows the handshake");
        assert!(caps.reorder_card, "board reorder follows the editor role");
        assert!(caps.set_depends, "prerequisite editing follows the editor role like board reorder");
        // server-reader-write-guard D5：其餘寫入面同樣隨 deleteChange 的角色宣告。
        assert!(caps.set_task_done);
        assert!(caps.set_all_tasks);
        assert!(caps.archive);
        assert!(caps.promote_discussion);
        assert!(caps.archive_discussion);
    }

    fn declaring(transports: Vec<EventTransport>, polling: bool) -> BindingResponse {
        binding_with(Capabilities {
            events: EventsDeclaration {
                transports,
                polling: polling.then(|| PollingDeclaration { url: "/sync-state".to_string(), etag: true }),
            },
            ..Default::default()
        })
    }

    fn transport(kind: TransportKind, url: &str) -> EventTransport {
        EventTransport { kind, url: url.to_string(), resume: true }
    }

    #[test]
    fn the_stream_url_is_the_first_sse_the_handshake_declares() {
        // 規格「事件串流的網址取自握手的宣告」：相對的 url 接在專案的 API 位址之後、
        // 同 origin 的完整網址可以使用（這裡的宣告都已是正規寫法，連線的網址與宣告的
        // 相同）、其他情況沒有網址（只輪詢）；live_updates 的算法不變。
        const BASE: &str = "https://specs.example.com/api/speclink/v1/projects/acme";
        let sse = |url: &str| transport(TransportKind::Sse, url);
        let ws = || transport(TransportKind::Websocket, "wss://specs.example.com/ws");
        let events = || Some(format!("{BASE}/events"));
        let rows: Vec<(&str, Vec<EventTransport>, bool, Option<String>, bool)> = vec![
            ("/events", vec![sse("/events")], true, events(), true),
            (
                "the same origin",
                vec![sse("https://specs.example.com/push/acme")],
                true,
                Some("https://specs.example.com/push/acme".to_string()),
                true,
            ),
            ("another origin", vec![sse("https://push.example.com/acme")], true, None, true),
            ("another origin, no polling", vec![sse("https://push.example.com/acme")], false, None, true),
            ("websocket only", vec![ws()], true, None, true),
            ("websocket only, no polling", vec![ws()], false, None, false),
            ("no transports", vec![], true, None, true),
            ("two sse after a websocket", vec![ws(), sse("/events"), sse("/other")], true, events(), true),
        ];
        for (row, transports, polling, expected, live) in rows {
            let binding = declaring(transports, polling);
            assert_eq!(stream_of(BASE, &binding).map(|url| url.as_str().to_string()), expected, "{row}");
            assert_eq!(RemoteCapabilities::from_binding(&binding).live_updates, live, "{row}");
        }
    }

    #[test]
    fn declared_streams_are_kept_per_tab_and_go_with_their_connection() {
        let url = |path: &str| {
            speclink_remote::events::stream_url("https://specs.example.com/api/speclink/v1/projects/acme", path)
        };
        let streams = DeclaredStreams::default();
        streams.remember("conn_a", "acme", "web", url("/events"));
        streams.remember("conn_a", "acme", "api", url("/other"));
        streams.remember("conn_b", "acme", "web", url("/events"));
        assert_eq!(streams.get("conn_a", "acme", "web"), url("/events"));
        assert_eq!(streams.get("conn_a", "acme", "api"), url("/other"));
        assert_eq!(streams.get("conn_a", "acme", "docs"), None, "a tab that never shook hands");

        // 之後的握手沒有可用的串流：舊的網址不留下。
        streams.remember("conn_a", "acme", "web", None);
        assert_eq!(streams.get("conn_a", "acme", "web"), None);

        // 連線移除：它的分頁都不再有串流，別的連線不受影響。
        streams.forget_connection("conn_a");
        assert_eq!(streams.get("conn_a", "acme", "api"), None);
        assert_eq!(streams.get("conn_b", "acme", "web"), url("/events"));
    }

    #[test]
    fn reader_handshake_keeps_write_verbs_disabled_but_derived_queries_on() {
        let caps = RemoteCapabilities::from_binding(&binding_with(Capabilities {
            validate: true,
            analyze: true,
            delete_change: false,
            move_task: false,
            ..Default::default()
        }));
        assert!(caps.validate, "reader may run the read-only derived queries");
        assert!(caps.analyze);
        assert!(!caps.delete_change, "reader write verbs stay disabled");
        assert!(!caps.move_task);
        assert!(!caps.reorder_card, "reader board reorder stays disabled");
        assert!(!caps.set_depends);
        // server 對 reader 的每個寫入都回 403——寫入面不得呈現可用。
        assert!(!caps.set_task_done, "reader task check-off stays disabled");
        assert!(!caps.set_all_tasks);
        assert!(!caps.archive);
        assert!(!caps.promote_discussion);
        assert!(!caps.archive_discussion);
    }
}

#[cfg(test)]
mod board_order_tests {
    use super::{overlay_changes_order, overlay_discussions_order, BoardOrderDoc};
    use speclink_protocol::query::{ChangeSummary, DiscussionInfo};

    pub(super) fn change(name: &str, completed: usize, total: usize) -> ChangeSummary {
        ChangeSummary {
            name: name.into(),
            summary: String::new(),
            status: "in-progress".into(),
            completed_tasks: completed,
            total_tasks: total,
            restale_from: Vec::new(),
            meta_error: None,
            repo: None,
            lifecycle: None,
            claimed_by: None,
            claimed_by_id: None,
            claimed_at: None,
            started_at: None,
            created_by: None,
            created: None,
            from_discussions: Vec::new(),
            delta_capabilities: Vec::new(),
            modified_at: None,
            review: None,
            verify: None,
            branch: None,
            landed_commit: None,
            fields: Default::default(),
            why_excerpt: None,
            stage: None,
            created_by_id: None,
            ready_at: None,
            open_questions: None,
        }
    }

    #[test]
    fn a_server_without_station_fields_gives_no_station_keys() {
        // Scenario「舊 Server 沒有欄位」：沒有資料就沒有鍵——卡片沒有標示，封存不出現對話框。
        let list = super::merge_plan(vec![change("demo", 1, 2)], &BoardOrderDoc::default(), Err(super::unavailable("no plan".into())));
        assert!(list.changes[0].stations.is_empty());
        let payload = serde_json::to_value(&list).unwrap();
        for key in ["reviewStatus", "verifyStatus", "review", "verify"] {
            assert!(payload["changes"][0].get(key).is_none(), "{key}: {payload}");
        }
    }

    #[test]
    fn the_open_questions_of_a_server_change_nothing_the_board_reads() {
        // spec client-protocol Scenario「桌面 app 的看板不變」：欄位、排程與關卡標示都不讀
        // openQuestions。清單項和不提供這個欄位的 Server 只差這一個鍵，畫面沒有讀它。
        let listed = |open_questions| {
            let mut summary = change("demo", 1, 2);
            summary.open_questions = open_questions;
            let stage = super::change_stage(&summary);
            let list = super::merge_plan(vec![summary], &BoardOrderDoc::default(), Err(super::unavailable("no plan".into())));
            (stage, serde_json::to_value(&list).unwrap())
        };
        let (old_stage, old) = listed(None);
        let (new_stage, mut new) = listed(Some(2));
        assert_eq!(new_stage, old_stage);
        assert_eq!(new["changes"][0].as_object_mut().unwrap().remove("openQuestions"), Some(serde_json::json!(2)));
        assert_eq!(new, old);
    }

    #[test]
    fn a_state_this_client_does_not_know_reads_as_no_data() {
        use speclink_protocol::query::{StationPhase, StationState};
        let mut summary = change("demo", 1, 1);
        summary.review = Some(StationState { state: StationPhase::Unknown("paused".into()), ..Default::default() });
        summary.verify = Some(StationState { state: StationPhase::InProgress, ..Default::default() });
        let fields = super::station_fields(&summary);
        assert!(!fields.contains_key("reviewStatus"), "{fields:?}");
        assert_eq!(fields["verifyStatus"], "inVerify");
    }

    /// A git checkout in a temp dir with one commit; returns it with its HEAD.
    fn git_checkout() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git").args(args).current_dir(dir.path()).output().unwrap();
            assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.name", "T"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "commit.gpgsign", "false"]);
        std::fs::write(dir.path().join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "a.rs"]);
        git(&["commit", "-q", "-m", "init"]);
        let head = git(&["rev-parse", "HEAD"]);
        (dir, head)
    }

    /// A list item whose review is stamped over one task, and the single-change
    /// station state that goes with it (the scope and the stamp's commit).
    fn stamped_item(
        scope_path: &str,
        hash: &str,
        commit: Option<&str>,
    ) -> (super::RemoteChangeItem, speclink_protocol::query::StationState) {
        use speclink_protocol::command::ReviewScopeEntryDto;
        use speclink_protocol::query::{StationPhase, StationState};
        let stamped = StationState {
            state: StationPhase::Stamped,
            stamped_at: Some("2026-11-02".into()),
            tasks_total: Some(1),
            rounds: Some(1),
            commit: commit.map(str::to_string),
            scope: vec![ReviewScopeEntryDto { path: scope_path.into(), hash: hash.into() }],
            ..Default::default()
        };
        let mut summary = change("demo", 1, 1);
        summary.review = Some(StationState { scope: Vec::new(), ..stamped.clone() });
        let item = super::RemoteChangeItem { stations: super::station_fields(&summary), summary, schedule: None };
        assert_eq!(item.stations["reviewStatus"], "reviewed");
        (item, stamped)
    }

    #[test]
    fn a_scope_path_outside_the_checkout_is_never_read() {
        // 線上回應的 scope 路徑是外部輸入：絕對路徑與 `..` 不讀，讀作內容有變。
        let outside = tempfile::tempdir().unwrap();
        let secret = outside.path().join("secret.txt");
        std::fs::write(&secret, "s").unwrap();
        let (checkout, head) = git_checkout();
        let hash = speclink_core::station::content_fingerprint("s");
        let folder = outside.path().file_name().unwrap().to_string_lossy().to_string();
        for path in [secret.display().to_string(), format!("../{folder}/secret.txt")] {
            let (mut item, stamped) = stamped_item(&path, &hash, Some(&head));
            super::refine_with_checkout(&mut item, Some(&stamped), None, checkout.path());
            assert_eq!(item.stations["reviewStatus"], "reviewedStale", "{path}");
        }
    }

    #[test]
    fn files_are_compared_only_when_the_checkout_holds_the_stamps_commit() {
        // 章若蓋在 checkout 還沒有的 commit 上（別的分支、別台機器），checkout 的檔案不是
        // 那一版，比了只會誤報「其後有變動」：這時維持只比任務數的結果。章沒有 commit 時同樣。
        let (checkout, head) = git_checkout();
        // 章之後檔案被改成別的內容（不是章的那一版，也不是 commit 當時的那一版）。
        std::fs::write(checkout.path().join("a.rs"), "fn a() { later(); }\n").unwrap();
        let stale_hash = speclink_core::station::content_fingerprint("fn a() { other(); }\n");
        let unknown = "0123456789abcdef0123456789abcdef01234567";
        for (commit, want) in [(Some(head.as_str()), "reviewedStale"), (Some(unknown), "reviewed"), (None, "reviewed"), (Some("--help"), "reviewed")] {
            let (mut item, stamped) = stamped_item("a.rs", &stale_hash, commit);
            super::refine_with_checkout(&mut item, Some(&stamped), None, checkout.path());
            assert_eq!(item.stations["reviewStatus"], want, "{commit:?}");
        }
        // 檔案內容與章相符、checkout 含那個 commit：維持已審查。
        let fresh = speclink_core::station::content_fingerprint("fn a() { later(); }\n");
        let (mut item, stamped) = stamped_item("a.rs", &fresh, Some(&head));
        super::refine_with_checkout(&mut item, Some(&stamped), None, checkout.path());
        assert_eq!(item.stations["reviewStatus"], "reviewed");
    }

    #[test]
    fn a_file_still_at_the_stamps_commit_is_not_a_change_after_the_stamp() {
        // 被審的內容在蓋章時還沒 commit：章記下的 commit 是它的前一版。checkout 含那個
        // commit、檔案還是 commit 當時的樣子＝只是還沒拿到被審的內容，不算其後有變動。
        let (checkout, head) = git_checkout();
        let reviewed = "fn a() { reviewed(); }\n";
        let hash = speclink_core::station::content_fingerprint(reviewed);
        let status = |path: &str| {
            let (mut item, stamped) = stamped_item(path, &hash, Some(&head));
            super::refine_with_checkout(&mut item, Some(&stamped), None, checkout.path());
            item.stations["reviewStatus"].clone()
        };
        assert_eq!(status("a.rs"), "reviewed", "the file is still what the stamp's commit holds");
        std::fs::write(checkout.path().join("a.rs"), reviewed).unwrap();
        assert_eq!(status("a.rs"), "reviewed", "the reviewed content arrived");
        std::fs::write(checkout.path().join("a.rs"), "fn a() { later(); }\n").unwrap();
        assert_eq!(status("a.rs"), "reviewedStale", "neither the reviewed content nor the commit's");
        // 蓋章時新增的檔：commit 裡沒有，checkout 也還沒有 → 不算；出現別的內容 → 其後有變動。
        assert_eq!(status("new.rs"), "reviewed", "absent at the commit and absent now");
        std::fs::write(checkout.path().join("new.rs"), "fn other() {}\n").unwrap();
        assert_eq!(status("new.rs"), "reviewedStale", "a different file appeared");
    }

    #[test]
    fn a_stamp_without_a_task_count_is_never_compared_with_files() {
        // 引擎的規則：章沒有任務數就不判內容（本機清單也是這樣）。remote 的比對照同一條。
        let (checkout, head) = git_checkout();
        std::fs::write(checkout.path().join("a.rs"), "fn a() { later(); }\n").unwrap();
        let hash = speclink_core::station::content_fingerprint("fn a() { other(); }\n");
        let (mut item, mut stamped) = stamped_item("a.rs", &hash, Some(&head));
        stamped.tasks_total = None;
        super::refine_with_checkout(&mut item, Some(&stamped), None, checkout.path());
        assert_eq!(item.stations["reviewStatus"], "reviewed");
    }

    #[test]
    fn a_station_that_is_no_longer_stamped_keeps_no_stamp_fields() {
        // 清單與單筆回應之間狀態變了（單筆已是審查中）：章的時間與人不留在項目上。
        use speclink_protocol::query::{StationPhase, StationState};
        let (checkout, head) = git_checkout();
        let (mut item, _) = stamped_item("a.rs", "aa", Some(&head));
        assert!(item.stations.contains_key("reviewedAt"));
        let reopened = StationState { state: StationPhase::InProgress, ..Default::default() };
        super::refine_with_checkout(&mut item, Some(&reopened), None, checkout.path());
        assert_eq!(item.stations["reviewStatus"], "inReview");
        assert!(!item.stations.contains_key("reviewedAt") && !item.stations.contains_key("reviewedBy"));
    }

    pub(super) fn discussion(slug: &str) -> DiscussionInfo {
        DiscussionInfo {
            slug: slug.into(),
            topic: slug.to_uppercase(),
            status: "open".into(),
            rounds: 1,
            created: "2026-01-02".into(),
            created_by: None,
            created_by_id: None,
            modified_at: None,
            kind: None,
            promoted_to: Vec::new(),
            concluded: None,
            hold: None,
            path: format!("openspec/discussions/{slug}.md"),
            archived: false,
            fields: Default::default(),
        }
    }

    fn names(items: &[ChangeSummary]) -> Vec<&str> {
        items.iter().map(|c| c.name.as_str()).collect()
    }

    #[test]
    fn ranked_changes_sort_ascending_with_unranked_on_top_in_server_order() {
        // 規格「remote 排序 overlay 與本地語意同構」＋ board-card-order
        // Example「四卡混排」：W(b)、X(f)、Y(n)、Z(無 rank) → Z、W、X、Y。
        let board = BoardOrderDoc::from_content(Some(
            "{\"changes\":{\"w\":\"b\",\"x\":\"f\",\"y\":\"n\"},\"discussions\":{}}",
        ));
        let mut items = vec![change("y", 0, 2), change("x", 0, 2), change("z", 0, 2), change("w", 0, 2)];
        overlay_changes_order(&mut items, &board);
        assert_eq!(names(&items), ["z", "w", "x", "y"]);
    }

    #[test]
    fn equal_ranks_break_ties_by_name() {
        // board-card-order Example「同值以名稱決斷」：beta 與 alpha 同 rank n
        // → alpha 在前，跨機器確定。
        let board = BoardOrderDoc::from_content(Some(
            "{\"changes\":{\"beta\":\"n\",\"alpha\":\"n\"},\"discussions\":{}}",
        ));
        let mut items = vec![change("beta", 0, 2), change("alpha", 0, 2)];
        overlay_changes_order(&mut items, &board);
        assert_eq!(names(&items), ["alpha", "beta"]);
    }

    #[test]
    fn multiple_unranked_keep_the_server_order_among_themselves() {
        let board = BoardOrderDoc::from_content(Some("{\"changes\":{\"m\":\"n\"},\"discussions\":{}}"));
        let mut items = vec![change("delta", 0, 2), change("bravo", 0, 2), change("m", 0, 2)];
        overlay_changes_order(&mut items, &board);
        assert_eq!(names(&items), ["delta", "bravo", "m"], "缺 rank 卡維持 server 回傳序置頂");
    }

    #[test]
    fn absent_board_resource_leaves_the_server_order_untouched() {
        // 規格 Scenario「無 board resource 時行為不變」：逐項一致。
        let mut items = vec![change("c", 1, 2), change("a", 0, 2), change("b", 2, 2)];
        let before = names(&items).into_iter().map(String::from).collect::<Vec<_>>();
        let board = BoardOrderDoc::from_content(None);
        overlay_changes_order(&mut items, &board);
        assert_eq!(names(&items), before.iter().map(String::as_str).collect::<Vec<_>>());
    }

    #[test]
    fn corrupt_board_resource_is_treated_as_all_unranked() {
        // 規格 Scenario「壞文件退回回退序」＋ design 決策 6：非法 JSON／非預期
        // 形狀＝全員缺 rank，照常渲染不失效。
        for corrupt in ["not json at all {{{", "[1,2,3]", "{\"changes\":\"not-a-map\"}"] {
            let mut items = vec![change("c", 0, 2), change("a", 0, 2)];
            let board = BoardOrderDoc::from_content(Some(corrupt));
            overlay_changes_order(&mut items, &board);
            assert_eq!(names(&items), ["c", "a"], "corrupt content {corrupt:?} falls back");
        }
    }

    #[test]
    fn discussions_overlay_follows_the_same_semantics() {
        let board = BoardOrderDoc::from_content(Some(
            "{\"changes\":{},\"discussions\":{\"delta\":\"b\",\"charlie\":\"n\",\"echo\":\"n\"}}",
        ));
        let mut items = vec![
            discussion("charlie"),
            discussion("zulu"),
            discussion("echo"),
            discussion("delta"),
        ];
        overlay_discussions_order(&mut items, &board);
        let slugs: Vec<&str> = items.iter().map(|i| i.slug.as_str()).collect();
        // zulu 缺 rank 置頂；delta(b) < charlie(n)==echo(n) 同值以 slug 決斷。
        assert_eq!(slugs, ["zulu", "delta", "charlie", "echo"]);
    }
}

#[cfg(test)]
mod plan_merge_tests {
    use super::board_order_tests::change;
    use super::{merge_plan, RemoteChangeList};
    use speclink_desktop_core::query::PLAN_FIELDS;
    use speclink_protocol::query::{BoardOrderDoc, PlanChangeEntry, PlanResponse, PlanUnpromotedCut};
    use speclink_remote::RemoteError;

    pub(super) fn entry(name: &str, wave: usize, depends_on: &[&str], blocked_by: &[&str]) -> PlanChangeEntry {
        PlanChangeEntry {
            name: name.into(),
            wave,
            stage: "proposed".into(),
            depends_on: depends_on.iter().map(|s| s.to_string()).collect(),
            overlaps: Vec::new(),
            blocked_by: blocked_by.iter().map(|s| s.to_string()).collect(),
            ready: blocked_by.is_empty(),
            requirement_overlap: Vec::new(),
            archive_after: Vec::new(),
        }
    }

    pub(super) fn plan(entries: Vec<PlanChangeEntry>) -> PlanResponse {
        PlanResponse {
            waves: Vec::new(),
            changes: entries,
            next: None,
            skipped: Vec::new(),
            unpromoted_cuts: Vec::new(),
            strict_overlap: false,
        }
    }

    fn failure(status: Option<u16>, reason: Option<&str>, message: &str) -> RemoteError {
        RemoteError {
            message: message.into(),
            reason: reason.map(str::to_string),
            status,
            evidence: None,
        }
    }

    fn names(list: &RemoteChangeList) -> Vec<&str> {
        list.changes.iter().map(|c| c.summary.name.as_str()).collect()
    }

    /// board 的 rank 讓 b 排在 a 前面。
    fn board() -> BoardOrderDoc {
        BoardOrderDoc::from_content(Some(r#"{"changes":{"b":"b","a":"f"}}"#))
    }

    #[test]
    fn the_plan_decides_the_order_and_carries_the_schedule_fields() {
        // 規格「remote 變更清單的排程欄位」：plan 的配置序優先於 board overlay。
        let list = merge_plan(
            vec![change("a", 0, 0), change("b", 0, 0)],
            &board(),
            Ok(plan(vec![entry("a", 1, &[], &[]), entry("b", 2, &["a"], &["a"])])),
        );
        assert_eq!(names(&list), ["a", "b"]);
        assert_eq!(list.plan_error, None);
        let b = list.changes[1].schedule.as_ref().expect("the plan's row rides along");
        assert_eq!(b["wave"], 2);
        assert_eq!(b["dependsOn"], serde_json::json!(["a"]));
        assert_eq!(b["blockedBy"], serde_json::json!(["a"]));
        assert_eq!(b["overlaps"], serde_json::json!([]));
        // 只搬排程欄位：plan 列的 name、stage、ready 不疊到清單項上。
        let keys: Vec<&str> = b.keys().map(String::as_str).collect();
        assert_eq!(keys.len(), PLAN_FIELDS.len(), "{keys:?}");
    }

    #[test]
    fn changes_the_plan_does_not_list_trail_in_server_order_without_fields() {
        // plan 與清單是兩次請求：之間新增或壞 meta 被 plan 略過的項落在末尾。
        let list = merge_plan(
            vec![change("a", 0, 0), change("b", 0, 0), change("c", 0, 0), change("d", 0, 0)],
            &BoardOrderDoc::default(),
            Ok(plan(vec![entry("c", 1, &[], &[]), entry("a", 1, &[], &[])])),
        );
        assert_eq!(names(&list), ["c", "a", "b", "d"]);
        assert_eq!(list.changes[2].schedule, None);
        assert_eq!(list.changes[3].schedule, None);
    }

    #[test]
    fn a_409_cycle_falls_back_to_the_board_overlay_with_the_message() {
        // 規格 Scenario「remote 成環退回」。
        let list = merge_plan(
            vec![change("a", 0, 0), change("b", 0, 0)],
            &board(),
            Err(failure(Some(409), Some("refused"), "dependency cycle: a -> b -> a")),
        );
        assert_eq!(names(&list), ["b", "a"]);
        assert_eq!(list.plan_error.as_deref(), Some("dependency cycle: a -> b -> a"));
        assert!(list.changes.iter().all(|c| c.schedule.is_none()));
    }

    #[test]
    fn an_old_server_or_a_lost_connection_falls_back_silently() {
        // 規格 Scenario「舊 server 退回」：404、連線失敗、5xx 都不打擾使用者。
        for error in [
            failure(Some(404), Some("not_found"), "resource not found"),
            failure(None, None, "server unreachable"),
            failure(Some(500), None, "server unavailable"),
        ] {
            let list = merge_plan(vec![change("a", 0, 0), change("b", 0, 0)], &board(), Err(error));
            assert_eq!(names(&list), ["b", "a"], "board overlay order");
            assert_eq!(list.plan_error, None);
            assert!(list.changes.iter().all(|c| c.schedule.is_none()));
        }
    }

    #[test]
    fn the_payload_is_flat_camel_case_and_omits_absent_fields() {
        let with_plan = merge_plan(
            vec![change("a", 1, 2)],
            &BoardOrderDoc::default(),
            Ok(plan(vec![entry("a", 1, &[], &[])])),
        );
        let json = serde_json::to_value(&with_plan).unwrap();
        assert_eq!(json["planError"], serde_json::Value::Null);
        assert_eq!(json["changes"][0]["name"], "a");
        assert_eq!(json["changes"][0]["completedTasks"], 1);
        assert_eq!(json["changes"][0]["blockedBy"], serde_json::json!([]));
        for field in PLAN_FIELDS {
            assert!(json["changes"][0].get(field).is_some(), "{field} carried");
        }

        let without = merge_plan(
            vec![change("a", 1, 2)],
            &BoardOrderDoc::default(),
            Err(failure(Some(404), None, "")),
        );
        let json = serde_json::to_value(&without).unwrap();
        for field in PLAN_FIELDS {
            assert!(json["changes"][0].get(field).is_none(), "{field} omitted");
        }
    }

    #[test]
    fn merge_plan_old_server_yields_empty_new_fields() {
        // 規格 Scenario「舊 server 缺新欄位讀作空陣列」：plan 回應每項只有七鍵（in-process
        // server 一定回九鍵，舊 server 只能在這層以真實回應本文模擬）——兩個新欄位沿
        // wire 型別的 default 成為空陣列而非缺席，wave 與 blockedBy 照常。
        let old_server: PlanResponse = serde_json::from_str(
            r#"{"waves":[{"index":1,"changes":["a"]},{"index":2,"changes":["b"]}],
                "changes":[
                  {"name":"a","wave":1,"stage":"proposed","dependsOn":[],"overlaps":[],"blockedBy":[],"ready":true},
                  {"name":"b","wave":2,"stage":"proposed","dependsOn":["a"],"overlaps":[],"blockedBy":["a"],"ready":false}
                ],
                "next":"a","skipped":[]}"#,
        )
        .expect("an old server's plan still parses");
        let list = merge_plan(
            vec![change("a", 0, 0), change("b", 0, 0)],
            &BoardOrderDoc::default(),
            Ok(old_server),
        );
        let json = serde_json::to_value(&list).unwrap();
        let b = &json["changes"][1];
        assert_eq!(b["name"], "b");
        assert_eq!(b["wave"], 2, "{b}");
        assert_eq!(b["blockedBy"], serde_json::json!(["a"]), "{b}");
        for item in json["changes"].as_array().unwrap() {
            assert_eq!(item["requirementOverlap"], serde_json::json!([]), "{item}");
            assert_eq!(item["archiveAfter"], serde_json::json!([]), "{item}");
        }
        // 舊 server 的 plan 回應沒有 unpromotedCuts 鍵：頂層讀作空陣列，next 照搬。
        assert_eq!(list.next.as_deref(), Some("a"));
        assert!(list.unpromoted_cuts.is_empty());
        assert_eq!(json["unpromotedCuts"], serde_json::json!([]), "{json}");
    }

    fn panel_cut() -> PlanUnpromotedCut {
        PlanUnpromotedCut {
            discussion: "panel".into(),
            cut: "cut 3".into(),
            title: "路線圖".into(),
            changes: vec!["add-z".into()],
            unpromoted: vec!["add-z".into()],
        }
    }

    #[test]
    fn merge_plan_carries_the_next_and_unpromoted_cuts() {
        // 規格 Scenario「remote 清單帶 next 與尚未轉出的刀」：兩欄逐欄搬運自 GET /plan，
        // 序列化為頂層的 next 與 unpromotedCuts（五鍵 camelCase）。
        let mut response = plan(vec![entry("add-a", 1, &[], &[])]);
        response.next = Some("add-a".into());
        response.unpromoted_cuts = vec![panel_cut()];
        let list = merge_plan(vec![change("add-a", 0, 0)], &BoardOrderDoc::default(), Ok(response));
        assert_eq!(list.next.as_deref(), Some("add-a"));
        assert_eq!(list.unpromoted_cuts, [panel_cut()]);
        let json = serde_json::to_value(&list).unwrap();
        assert_eq!(json["next"], "add-a");
        assert_eq!(
            json["unpromotedCuts"],
            serde_json::json!([{
                "discussion": "panel",
                "cut": "cut 3",
                "title": "路線圖",
                "changes": ["add-z"],
                "unpromoted": ["add-z"],
            }])
        );
    }

    #[test]
    fn merge_plan_errors_clear_the_next_and_unpromoted_cuts() {
        // 規格「remote 變更清單的排程欄位」：409（成環）與其他錯誤（404、連線失敗）
        // 時 next 為 null、unpromotedCuts 為空陣列——兩鍵照樣出現在 payload。
        for error in [
            failure(Some(409), Some("refused"), "dependency cycle: a -> b -> a"),
            failure(Some(404), Some("not_found"), "resource not found"),
            failure(None, None, "server unreachable"),
        ] {
            let list = merge_plan(vec![change("a", 0, 0)], &board(), Err(error));
            assert_eq!(list.next, None);
            assert!(list.unpromoted_cuts.is_empty());
            let json = serde_json::to_value(&list).unwrap();
            assert!(json.get("next").is_some_and(serde_json::Value::is_null), "{json}");
            assert_eq!(json["unpromotedCuts"], serde_json::json!([]), "{json}");
        }
    }
}

#[cfg(test)]
mod board_reorder_tests {
    use super::board_order_tests::{change, discussion};
    use super::plan_merge_tests::{entry, plan};
    use super::{reorder_via, BoardOrderDoc, BoardSnapshot};
    use speclink_protocol::query::PlanSkipped;
    use speclink_remote::RemoteError;
    use std::cell::{Cell, RefCell};

    fn conflict() -> RemoteError {
        RemoteError {
            message: "revision 衝突".into(),
            reason: Some("revision_conflict".into()),
            status: Some(409),
            evidence: None,
        }
    }

    /// 依 snapshot 產生 read/put 假 IO；記錄每次 put 的 (content, revision)。
    struct FakeIo {
        snapshots: RefCell<Vec<BoardSnapshot>>,
        reads: Cell<usize>,
        puts: RefCell<Vec<(String, u64)>>,
        /// 依呼叫序回應 put：true＝成功、false＝409。
        put_plan: Vec<bool>,
    }

    impl FakeIo {
        fn new(snapshots: Vec<BoardSnapshot>, put_plan: Vec<bool>) -> FakeIo {
            FakeIo {
                snapshots: RefCell::new(snapshots),
                reads: Cell::new(0),
                puts: RefCell::new(Vec::new()),
                put_plan,
            }
        }

        fn run(
            &self,
            kind: &str,
            id: &str,
            prev: Option<&str>,
            next: Option<&str>,
        ) -> Result<(), RemoteError> {
            reorder_via(
                || {
                    let index = self.reads.get();
                    self.reads.set(index + 1);
                    let snapshots = self.snapshots.borrow();
                    Ok(snapshots[index.min(snapshots.len() - 1)].clone())
                },
                |content, revision| {
                    let attempt = self.puts.borrow().len();
                    self.puts.borrow_mut().push((content.to_string(), revision));
                    if self.put_plan[attempt] {
                        Ok(())
                    } else {
                        Err(conflict())
                    }
                },
                kind,
                id,
                prev,
                next,
            )
        }
    }

    fn snapshot(
        changes: Vec<speclink_protocol::query::ChangeSummary>,
        discussions: Vec<speclink_protocol::query::DiscussionInfo>,
        content: Option<&str>,
        revision: u64,
    ) -> BoardSnapshot {
        BoardSnapshot {
            changes,
            discussions,
            content: content.map(String::from),
            revision,
            plan: None,
        }
    }

    #[test]
    fn a_column_whose_ranks_disagree_with_the_plan_order_is_respread_before_the_move() {
        // 規格 Scenario「rank 序與顯示序不一致時整欄重派」：add-c 依賴 add-a 但
        // rank 較小，plan 顯示序 add-a、add-c、add-x；把 add-x 拖到兩者之間。
        let mut snap = snapshot(
            vec![change("add-a", 0, 4), change("add-c", 0, 4), change("add-x", 0, 4)],
            vec![],
            Some(r#"{"changes":{"add-c":"d","add-a":"h","add-x":"p"},"discussions":{}}"#),
            3,
        );
        snap.plan = Some(plan(vec![
            entry("add-a", 1, &[], &[]),
            entry("add-c", 1, &["add-a"], &[]),
            entry("add-x", 1, &[], &[]),
        ]));
        let io = FakeIo::new(vec![snap], vec![true]);
        io.run("change", "add-x", Some("add-a"), Some("add-c")).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        let (a, x, c) = (&doc.changes["add-a"], &doc.changes["add-x"], &doc.changes["add-c"]);
        assert!(a < x && x < c, "重派後 add-x 落在兩者之間：{a} < {x} < {c}");
    }

    #[test]
    fn a_drag_across_a_declared_dependency_is_refused_without_a_put() {
        // 規格 Scenario「remote 拖排違反依賴不發 PUT」：訊息與 local 同一句。
        let mut snap = snapshot(
            vec![change("add-a", 0, 4), change("add-b", 0, 4)],
            vec![],
            Some(r#"{"changes":{"add-a":"f","add-b":"n"},"discussions":{}}"#),
            3,
        );
        snap.plan = Some(plan(vec![entry("add-a", 1, &[], &[]), entry("add-b", 1, &["add-a"], &[])]));
        let io = FakeIo::new(vec![snap.clone()], vec![true]);
        let error = io.run("change", "add-b", None, Some("add-a")).expect_err("crossing is refused");
        assert_eq!(error.message, "cannot move 'add-b' there: it depends on add-a");
        assert!(io.puts.borrow().is_empty(), "a refused move sends no PUT");

        // 把前置拖到依賴者之後同樣被擋。
        let io = FakeIo::new(vec![snap], vec![true]);
        let error = io.run("change", "add-a", Some("add-b"), None).expect_err("crossing is refused");
        assert_eq!(error.message, "cannot move 'add-a' there: add-b depend on it");
        assert!(io.puts.borrow().is_empty());
    }

    #[test]
    fn a_skipped_prerequisite_takes_no_part_in_the_dependency_check() {
        // 引擎視對 plan 略過的卡（壞 meta）的依賴為已滿足，與本機拖排（引擎 move_rank 的
        // 依賴檢查）的判定範圍相同：add-b 宣告依賴排在欄尾的 add-x，桌面收到把 add-b 移到欄頂的寫回請求時
        // 照常寫回。
        let mut snap = snapshot(
            vec![change("add-a", 0, 4), change("add-b", 0, 4), change("add-x", 0, 4)],
            vec![],
            Some(r#"{"changes":{"add-a":"f","add-b":"n","add-x":"t"},"discussions":{}}"#),
            3,
        );
        let mut skipping = plan(vec![entry("add-a", 1, &[], &[]), entry("add-b", 1, &["add-x"], &[])]);
        skipping.skipped.push(PlanSkipped { change: "add-x".into(), reason: "bad yaml".into() });
        snap.plan = Some(skipping);
        let io = FakeIo::new(vec![snap], vec![true]);
        io.run("change", "add-b", None, Some("add-a")).expect("a skipped prerequisite blocks nothing");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        assert!(doc.changes["add-b"] < doc.changes["add-a"], "add-b 落在欄頂");
    }

    #[test]
    fn a_drop_after_a_trailing_skipped_card_lands_at_the_column_bottom() {
        // plan 略過的卡顯示在欄尾，前端把它當成上方鄰居送出（prevId＝add-x、nextId＝null）：
        // 它留在欄內參與落點計算，新鍵排在它之後，不被當成空欄的首鍵。
        let mut snap = snapshot(
            vec![change("add-a", 0, 4), change("add-b", 0, 4), change("add-x", 0, 4)],
            vec![],
            Some(r#"{"changes":{"add-a":"i","add-b":"q","add-x":"t"},"discussions":{}}"#),
            3,
        );
        let mut skipping = plan(vec![entry("add-a", 1, &[], &[]), entry("add-b", 1, &[], &[])]);
        skipping.skipped.push(PlanSkipped { change: "add-x".into(), reason: "bad yaml".into() });
        snap.plan = Some(skipping);
        let io = FakeIo::new(vec![snap], vec![true]);
        io.run("change", "add-a", Some("add-x"), None).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        let (a, b, x) = (&doc.changes["add-a"], &doc.changes["add-b"], &doc.changes["add-x"]);
        assert!(b < x && x < a, "add-a 落在欄底：{b} < {x} < {a}");
    }

    #[test]
    fn dragging_a_skipped_card_is_refused_with_the_local_line_and_no_put() {
        // 被拖卡本身被 plan 略過（壞 meta）：寫進 rank 也會被顯示序排回欄尾，與本地寫壞 meta
        // 被拒同構——回同一句 `invalid …/.meta.yaml: <原因>`，不發 PUT。
        let mut snap = snapshot(
            vec![change("add-a", 0, 4), change("add-x", 0, 4)],
            vec![],
            Some(r#"{"changes":{"add-a":"i","add-x":"t"},"discussions":{}}"#),
            3,
        );
        let mut skipping = plan(vec![entry("add-a", 1, &[], &[])]);
        skipping.skipped.push(PlanSkipped { change: "add-x".into(), reason: "bad yaml".into() });
        snap.plan = Some(skipping);
        let io = FakeIo::new(vec![snap], vec![true]);
        let error = io.run("change", "add-x", None, Some("add-a")).expect_err("a skipped card cannot move");
        assert_eq!(error.message, "invalid speclink/changes/add-x/.meta.yaml: bad yaml");
        assert_eq!(error.reason.as_deref(), Some("invalid_config"));
        assert!(io.puts.borrow().is_empty(), "a refused move sends no PUT");
    }

    #[test]
    fn without_a_plan_the_dependency_check_is_skipped() {
        // 舊 server（plan 不可得）：沒有 dependsOn 圖可查，照常寫回。
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("add-a", 0, 4), change("add-b", 0, 4)],
                vec![],
                Some(r#"{"changes":{"add-a":"f","add-b":"n"},"discussions":{}}"#),
                3,
            )],
            vec![true],
        );
        io.run("change", "add-b", None, Some("add-a")).expect("no plan, no check");
        assert_eq!(io.puts.borrow().len(), 1);
    }

    #[test]
    fn unranked_column_is_backfilled_into_the_board_resource_only() {
        // design 決策 5：欄內缺 rank → 依當前顯示序整欄補章，等距鍵只落在
        // board resource 圖內；落點取鄰居中點。
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("a", 0, 4), change("b", 0, 4), change("c", 0, 4)],
                vec![],
                None,
                5,
            )],
            vec![true],
        );
        io.run("change", "c", Some("a"), Some("b")).expect("reorder lands");

        let puts = io.puts.borrow();
        assert_eq!(puts.len(), 1, "恰一次 PUT 全文");
        let (content, revision) = &puts[0];
        assert_eq!(*revision, 5, "If-Match 帶讀到的 scope revision");
        let doc = BoardOrderDoc::from_content(Some(content));
        let (a, b, c) = (&doc.changes["a"], &doc.changes["b"], &doc.changes["c"]);
        assert!(a < c && c < b, "c 落在 a 與 b 之間：{a} < {c} < {b}");
        assert!(doc.discussions.is_empty(), "補章只涵蓋被拖卡所在欄");
    }

    #[test]
    fn backfill_covers_only_the_dragged_cards_column() {
        // 欄推導與前端 changeStage 同構：proposed(0) 與 ready(全完成) 分欄，
        // 拖 proposed 卡不為 ready 卡補章。
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("done", 4, 4), change("a", 0, 4), change("b", 0, 4)],
                vec![],
                None,
                3,
            )],
            vec![true],
        );
        io.run("change", "b", None, Some("a")).expect("reorder lands");
        let puts = io.puts.borrow();
        let doc = BoardOrderDoc::from_content(Some(&puts[0].0));
        assert!(!doc.changes.contains_key("done"), "他欄的卡不被補章觸碰");
        assert!(doc.changes["b"] < doc.changes["a"], "b 落在 a 之前（欄頂）");
    }

    #[test]
    fn vanished_neighbors_are_open_ends_and_inverted_ranks_drop_the_upper_bound() {
        // 規格「拖排寫回以全文 CAS 與一次重試收斂」：消失的鄰居視開放端、
        // 鄰居現值逆序時棄上界保底——沿本地 neighbor_midpoint 語意。
        let board = "{\"changes\":{\"a\":\"f\",\"b\":\"n\",\"drag\":\"t\"},\"discussions\":{}}";
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("a", 0, 4), change("b", 0, 4), change("drag", 0, 4)],
                vec![],
                Some(board),
                7,
            )],
            vec![true],
        );
        // prev 指向已消失的卡（開放端＝欄頂）、next 為 a(f) → key < f。
        io.run("change", "drag", Some("ghost"), Some("a")).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        assert!(doc.changes["drag"].as_str() < "f", "消失的 prev 視為欄頂開放端");

        // 逆序鄰居（prev=b(n)、next=a(f)，n > f）→ 棄上界：key > n。
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("a", 0, 4), change("b", 0, 4), change("drag", 0, 4)],
                vec![],
                Some(board),
                7,
            )],
            vec![true],
        );
        io.run("change", "drag", Some("b"), Some("a")).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        assert!(doc.changes["drag"].as_str() > "n", "逆序鄰居棄上界保底");
    }

    #[test]
    fn entries_absent_from_the_current_lists_are_pruned_on_rewrite() {
        // 規格 Scenario「已封存卡的條目被修剪」：PUT 全文不含不在現行清單
        // 的條目——changes 與 discussions 兩段圖皆修剪。
        let board = "{\"changes\":{\"gone\":\"d\",\"a\":\"f\",\"b\":\"n\"},\
                     \"discussions\":{\"stale\":\"g\",\"topic\":\"m\"}}";
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("a", 0, 4), change("b", 0, 4)],
                vec![discussion("topic")],
                Some(board),
                9,
            )],
            vec![true],
        );
        io.run("change", "a", Some("b"), None).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        assert!(!doc.changes.contains_key("gone"), "封存變更的條目被修剪");
        assert!(!doc.discussions.contains_key("stale"), "孤兒討論條目一併修剪");
        assert!(doc.discussions.contains_key("topic"), "現行清單內的條目保留");
    }

    #[test]
    fn a_conflict_rereads_recomputes_and_retries_exactly_once() {
        // 規格 Scenario「409 重讀後落位」：重讀 → 重算 → 重試恰一次成功，
        // 第二次 PUT 帶新 revision 且落點基於他人已寫入的新 board。
        let first = snapshot(
            vec![change("a", 0, 4), change("b", 0, 4), change("drag", 0, 4)],
            vec![],
            Some("{\"changes\":{\"a\":\"f\",\"b\":\"n\",\"drag\":\"t\"},\"discussions\":{}}"),
            5,
        );
        let second = snapshot(
            vec![change("a", 0, 4), change("b", 0, 4), change("drag", 0, 4)],
            vec![],
            Some("{\"changes\":{\"a\":\"c\",\"b\":\"x\",\"drag\":\"t\"},\"discussions\":{}}"),
            8,
        );
        let io = FakeIo::new(vec![first, second], vec![false, true]);
        io.run("change", "drag", Some("a"), Some("b")).expect("retry lands");

        assert_eq!(io.reads.get(), 2, "409 後重讀一次");
        let puts = io.puts.borrow();
        assert_eq!(puts.len(), 2, "重試恰一次");
        assert_eq!(puts[1].1, 8, "重試帶重讀後的新 revision");
        let doc = BoardOrderDoc::from_content(Some(&puts[1].0));
        let key = doc.changes["drag"].as_str();
        assert!("c" < key && key < "x", "落點基於重讀後的鄰居現值：c < {key} < x");
    }

    #[test]
    fn a_second_conflict_surfaces_the_error_without_a_third_attempt() {
        // 規格 Scenario「重試仍敗不留假象」：再敗回錯誤（機器可判），呼叫端
        // 據此刷新 server 現況；絕不第三次嘗試。
        let base = snapshot(
            vec![change("a", 0, 4), change("drag", 0, 4)],
            vec![],
            None,
            5,
        );
        let io = FakeIo::new(vec![base.clone(), base], vec![false, false]);
        let error = io.run("change", "drag", Some("a"), None).expect_err("both attempts conflict");
        assert_eq!(error.reason.as_deref(), Some("revision_conflict"));
        assert_eq!(io.puts.borrow().len(), 2, "重試上限恰一次，無第三次 PUT");
    }

    #[test]
    fn a_dragged_card_missing_from_the_list_is_an_error_without_any_put() {
        let io = FakeIo::new(
            vec![snapshot(vec![change("a", 0, 4)], vec![], None, 5)],
            vec![true],
        );
        io.run("change", "ghost", None, None).expect_err("unknown card is refused");
        assert!(io.puts.borrow().is_empty(), "查無此卡不產生任何寫入");
    }

    #[test]
    fn discussions_reorder_writes_the_discussions_map() {
        let io = FakeIo::new(
            vec![snapshot(
                vec![],
                vec![discussion("alpha"), discussion("beta"), discussion("gamma")],
                None,
                4,
            )],
            vec![true],
        );
        io.run("discussion", "gamma", Some("alpha"), Some("beta")).expect("reorder lands");
        let doc = BoardOrderDoc::from_content(Some(&io.puts.borrow()[0].0));
        let (a, b, g) = (
            &doc.discussions["alpha"],
            &doc.discussions["beta"],
            &doc.discussions["gamma"],
        );
        assert!(a < g && g < b, "gamma 落在 alpha 與 beta 之間");
        assert!(doc.changes.is_empty(), "變更圖不被討論拖排觸碰");
    }

    #[test]
    fn corrupt_board_content_is_rebuilt_by_the_next_reorder() {
        // 規格 Scenario「壞文件退回回退序」後半：下一次成功拖排重建合法文件。
        let io = FakeIo::new(
            vec![snapshot(
                vec![change("a", 0, 4), change("b", 0, 4)],
                vec![],
                Some("not json at all {{{"),
                6,
            )],
            vec![true],
        );
        io.run("change", "b", None, Some("a")).expect("reorder lands");
        let text = &io.puts.borrow()[0].0;
        let doc: BoardOrderDoc = serde_json::from_str(text).expect("重建後為合法 JSON 形狀");
        assert!(doc.changes["b"] < doc.changes["a"]);
    }
}

#[cfg(test)]
mod migration_bundle_tests {
    use super::{
        adopt_remote_workspace_with, build_import_bundle, finalize_local_migration_with, from_first_version,
        local_documents, migratable_spec_dir, send_bundle,
    };
    use speclink_remote::client::Client;
    use std::path::Path;
    use std::sync::{Arc, Mutex};
    use tempfile::TempDir;

    fn write(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("fixture parent")).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn complete_workspace() -> TempDir {
        let root = tempfile::tempdir().unwrap();
        write(
            root.path(),
            "openspec/config.yaml",
            "schema: spec-driven\nlocale: tw\n",
        );
        write(root.path(), "openspec/LANGUAGE.md", "TeamStore: 團隊儲存\n");
        write(
            root.path(),
            "openspec/changes/active-change/.openspec.yaml",
            "schema: spec-driven\ncreated: 2026-07-21\n",
        );
        write(
            root.path(),
            "openspec/changes/active-change/proposal.md",
            "## Why\n\nActive proposal.\n",
        );
        write(
            root.path(),
            "openspec/changes/active-change/design.md",
            "## Context\n\nActive design.\n",
        );
        write(
            root.path(),
            "openspec/changes/active-change/tasks.md",
            "- [ ] 1.1 Active task\n",
        );
        write(
            root.path(),
            "openspec/changes/active-change/specs/payments/spec.md",
            "## ADDED Requirements\n\n### Requirement: Active payment\n",
        );
        write(
            root.path(),
            "openspec/specs/accounts/spec.md",
            "# accounts Specification\n\nCanonical accounts.\n",
        );
        write(
            root.path(),
            "openspec/discussions/live-plan.md",
            "---\ntopic: Live plan\nslug: live-plan\nstatus: open\ncreated: 2026-07-21\n---\n\nLive discussion.\n",
        );
        write(
            root.path(),
            "openspec/discussions/archive/2026-07-20-old-plan.md",
            "---\ntopic: Old plan\nslug: old-plan\nstatus: concluded\ncreated: 2026-07-20\n---\n\nArchived discussion.\n",
        );
        write(
            root.path(),
            "openspec/changes/archive/2026-07-20-old-change/.openspec.yaml",
            "schema: spec-driven\ncreated: 2026-07-20\n",
        );
        write(
            root.path(),
            "openspec/changes/archive/2026-07-20-old-change/proposal.md",
            "## Why\n\nArchived proposal.\n",
        );
        write(
            root.path(),
            "openspec/changes/archive/2026-07-20-old-change/tasks.md",
            "- [x] 1.1 Archived task\n",
        );
        write(
            root.path(),
            "openspec/changes/archive/2026-07-20-old-change/specs/payments/spec.md",
            "## ADDED Requirements\n\n### Requirement: Archived payment\n",
        );
        root
    }

    /// 一個只認得第一版的 Server：第二版的包以 `refusal` 回覆，第一版回成功。
    /// 回傳它的專案網址與它收到的每個請求（格式版本、文件份數）。
    fn first_version_only_server(refusal: (u16, &'static str)) -> (Arc<tiny_http::Server>, String, Arc<Mutex<Vec<(u64, usize)>>>) {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
        let base = format!("http://{}/api/speclink/v1/projects/demo", server.server_addr());
        let seen: Arc<Mutex<Vec<(u64, usize)>>> = Arc::default();
        let (looper, log) = (server.clone(), seen.clone());
        std::thread::spawn(move || {
            for mut req in looper.incoming_requests() {
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                let sent: serde_json::Value = serde_json::from_str(&body).expect("a JSON body");
                let version = sent["formatVersion"].as_u64().expect("a format version");
                let documents = sent["documents"].as_array().expect("documents").len();
                log.lock().unwrap().push((version, documents));
                let (status, text) = match version {
                    1 => (200, format!("{{\"projectRevision\":1,\"documents\":[{}]}}", vec![r#"{"document":{"type":"language"},"outcome":"created"}"#; documents].join(","))),
                    _ => (refusal.0, refusal.1.to_string()),
                };
                let _ = req.respond(tiny_http::Response::from_string(text).with_status_code(status));
            }
        });
        (server, base, seen)
    }

    #[test]
    fn a_server_that_knows_the_first_version_only_gets_the_same_contents_in_the_first_version() {
        let root = complete_workspace();
        let first = build_import_bundle(root.path(), "demo", "backend").expect("bundle builds");
        let keyed = from_first_version(first.clone()).expect("keyed");
        let refusals = [
            // 規格：以「格式版本不認得」拒絕（refused）。
            (409, r#"{"status":409,"reason":"refused","message":"unsupported bundle format version 2 (supported: 1)"}"#),
            // 已發布的舊版 Server：框架在處理函式之前就以 422 拒絕不認得的本文形狀。
            (422, "Failed to deserialize the JSON body into the target type: missing field `scope` at line 1 column 20"),
        ];
        for refusal in refusals {
            let (_server, base, seen) = first_version_only_server(refusal);
            let client = Client::new(&base, "spk_pat_test", Some("backend"));

            let report = send_bundle(&client, &keyed, &first).expect("the first version lands");

            assert_eq!(report.project_revision, 1);
            assert_eq!(report.documents.len(), first.documents.len());
            let documents = first.documents.len();
            assert_eq!(seen.lock().unwrap().clone(), [(2, documents), (1, documents)], "status {}", refusal.0);
        }
    }

    #[test]
    fn a_refusal_for_another_reason_is_not_sent_again() {
        let root = complete_workspace();
        let first = build_import_bundle(root.path(), "demo", "backend").expect("bundle builds");
        let keyed = from_first_version(first.clone()).expect("keyed");
        let not_empty =
            (409, r#"{"status":409,"reason":"refused","message":"import (create-new): the target scope already holds documents"}"#);
        let (_server, base, seen) = first_version_only_server(not_empty);
        let client = Client::new(&base, "spk_pat_test", Some("backend"));

        let error = send_bundle(&client, &keyed, &first).expect_err("refused");

        assert!(error.message.contains("create-new"), "{}", error.message);
        assert_eq!(seen.lock().unwrap().len(), 1, "one request, no second try");
    }

    #[test]
    fn the_bundle_is_the_shared_document_list_for_the_selected_target() {
        // 文件的涵蓋與中止條件由 speclink-host 的 local_documents 測試固定；這裡只看
        // 包成第一版：目標、版本，以及原樣的共用清單。
        let root = complete_workspace();
        let bundle = build_import_bundle(root.path(), "demo", "backend").expect("complete local workspace builds");
        assert_eq!(bundle.format_version, 1);
        assert_eq!(bundle.scope.project, "demo");
        assert_eq!(bundle.scope.repo, "backend");
        assert_eq!(bundle.project_revision, 0);

        let context = speclink_desktop_core::init_core_context(root.path()).expect("a local workspace");
        let shared = local_documents(&context.workspace, &context.store, &speclink_host::context::global_config_dir())
            .expect("the documents are listed");
        assert_eq!(bundle.documents.len(), 14);
        assert_eq!(bundle.documents, shared);
    }

    #[test]
    #[cfg(unix)]
    fn a_symbolic_link_in_the_spec_folder_stops_the_bundle_and_is_named() {
        // spec「規格資料夾裡的符號連結讓兩個入口都中止」：Desktop 這一側。
        let outside = tempfile::tempdir().unwrap();
        write(outside.path(), "secret.md", "TOP SECRET\n");
        let root = complete_workspace();
        std::fs::create_dir_all(root.path().join("openspec/specs/leak")).unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret.md"), root.path().join("openspec/specs/leak/spec.md"))
            .unwrap();

        let error = build_import_bundle(root.path(), "demo", "backend").expect_err("a link stops the bundle");
        assert!(error.contains("openspec/specs/leak/spec.md"), "{error}");
        assert!(!error.contains("TOP SECRET"), "{error}");
    }

    #[test]
    fn a_target_without_project_or_repo_is_refused() {
        let root = complete_workspace();
        for (project, repo) in [("", "backend"), ("demo", " "), ("", "")] {
            let error = build_import_bundle(root.path(), project, repo).expect_err("no target");
            assert!(error.contains("must both be selected"), "{error}");
        }
    }

    #[test]
    fn successful_conversion_renames_the_local_tree_before_writing_the_marker() {
        let root = complete_workspace();
        let marker = root.path().join(".speclink.yaml");
        let backup = finalize_local_migration_with(
            root.path(),
            "openspec",
            "https://spec.example.test",
            "demo",
            "backend",
            "2026-07-21",
            |from, to| {
                assert!(from.is_dir(), "local truth exists until the rename");
                assert!(!marker.exists(), "marker is not written before the backup");
                std::fs::rename(from, to)
            },
        )
        .expect("conversion succeeds");

        assert_eq!(backup, root.path().join("openspec.migrated-2026-07-21"));
        assert!(!root.path().join("openspec").exists());
        assert!(backup.join("changes/active-change/proposal.md").is_file());
        let marker = std::fs::read_to_string(marker).expect("remote marker");
        assert!(marker.contains("https://spec.example.test/api/speclink/v1/projects/demo"));
        assert!(marker.contains("repo: backend"));
    }

    #[test]
    fn an_existing_dated_backup_uses_the_next_available_sequence() {
        let root = complete_workspace();
        std::fs::create_dir(root.path().join("openspec.migrated-2026-07-21")).unwrap();
        std::fs::create_dir(root.path().join("openspec.migrated-2026-07-21-2")).unwrap();

        let backup = finalize_local_migration_with(
            root.path(),
            "openspec",
            "https://spec.example.test",
            "demo",
            "backend",
            "2026-07-21",
            |from, to| std::fs::rename(from, to),
        )
        .expect("conversion succeeds");
        assert_eq!(backup, root.path().join("openspec.migrated-2026-07-21-3"));
        assert!(backup.is_dir());
    }

    #[test]
    fn the_backup_is_named_after_the_actual_folder_and_keeps_the_sequence_rule() {
        // spec Scenario「備份目錄依實際資料夾命名」。
        let root = tempfile::tempdir().unwrap();
        write(root.path(), "speclink/changes/demo/proposal.md", "## Why\n");
        std::fs::create_dir(root.path().join("speclink.migrated-2026-11-02")).unwrap();

        let backup = finalize_local_migration_with(
            root.path(),
            "speclink",
            "https://spec.example.test",
            "demo",
            "backend",
            "2026-11-02",
            |from, to| std::fs::rename(from, to),
        )
        .expect("conversion succeeds");
        assert_eq!(backup, root.path().join("speclink.migrated-2026-11-02-2"));
        assert!(!root.path().join("speclink").exists());
        assert!(backup.join("changes/demo/proposal.md").is_file());
    }

    #[test]
    fn only_an_explicit_custom_spec_folder_is_refused() {
        // spec「新舊預設資料夾都可遷移到遠端」：預設與舊佈局放行，自訂資料夾在任何遠端寫入前被拒。
        let workspace = |name: &str| speclink_core::workspace::Workspace {
            root: std::path::PathBuf::from("/p"),
            spec_dir_name: name.to_string(),
        };
        assert_eq!(migratable_spec_dir(&workspace("speclink"), "migration").unwrap(), "speclink");
        assert_eq!(migratable_spec_dir(&workspace("openspec"), "migration").unwrap(), "openspec");
        let error = migratable_spec_dir(&workspace("docs/specs"), "local-to-remote migration").unwrap_err();
        assert!(error.contains("default spec folder") && error.contains("docs/specs/"), "{error}");
    }

    #[test]
    fn both_default_folders_side_by_side_are_refused() {
        // 只備份 speclink/ 會留下 openspec/：轉成 checkout 後一開就是本機與遠端並存。
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("speclink/changes")).unwrap();
        std::fs::create_dir_all(root.path().join("openspec/changes")).unwrap();
        let workspace = speclink_core::workspace::Workspace {
            root: root.path().to_path_buf(),
            spec_dir_name: "speclink".to_string(),
        };
        let error = migratable_spec_dir(&workspace, "local-to-remote migration").unwrap_err();
        assert!(error.contains("move or remove openspec/ first"), "{error}");

        // 反方向：明寫 spec_dir: openspec，旁邊又有作為規格資料夾的 speclink/。
        let legacy = speclink_core::workspace::Workspace {
            root: root.path().to_path_buf(),
            spec_dir_name: "openspec".to_string(),
        };
        let error = migratable_spec_dir(&legacy, "local-to-remote migration").unwrap_err();
        assert!(error.contains("move or remove speclink/ first"), "{error}");
    }

    #[test]
    fn adopting_server_truth_only_renames_local_truth_and_preserves_the_marker() {
        let root = complete_workspace();
        let marker = "remote:\n  url: https://spec.example.test/api/speclink/v1/projects/demo\n  repo: backend\n";
        write(root.path(), ".speclink.yaml", marker);

        let backup = adopt_remote_workspace_with(root.path(), "openspec", "2026-07-21", |from, to| {
            std::fs::rename(from, to)
        })
        .expect("server truth adoption succeeds");

        assert_eq!(backup, root.path().join("openspec.migrated-2026-07-21"));
        assert!(!root.path().join("openspec").exists());
        assert!(backup.join("changes/active-change/proposal.md").is_file());
        assert_eq!(
            std::fs::read_to_string(root.path().join(".speclink.yaml")).unwrap(),
            marker,
            "remote marker is not rewritten"
        );
    }

    #[test]
    fn a_rename_failure_keeps_local_truth_and_writes_no_marker() {
        let root = complete_workspace();
        let error = finalize_local_migration_with(
            root.path(),
            "openspec",
            "https://spec.example.test",
            "demo",
            "backend",
            "2026-07-21",
            |_, _| {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "fixture denied",
                ))
            },
        )
        .expect_err("rename failure is reported");

        assert!(error.contains("server import succeeded"));
        assert!(error.contains("Rename") && error.contains("do not retry import"));
        assert!(root.path().join("openspec").is_dir());
        assert!(!root.path().join("openspec.migrated-2026-07-21").exists());
        assert!(!root.path().join(".speclink.yaml").exists());
    }
}

#[cfg(test)]
mod none_if_missing_tests {
    use super::{content_if_found, none_if_missing};
    use speclink_remote::RemoteError;

    fn error(status: Option<u16>) -> RemoteError {
        RemoteError { message: "boom".into(), reason: None, status, evidence: None }
    }

    #[test]
    fn a_found_value_is_some_and_unchanged() {
        assert_eq!(none_if_missing(Ok("# Proposal\n")).unwrap(), Some("# Proposal\n"));
    }

    #[test]
    fn a_404_reads_as_none() {
        assert_eq!(none_if_missing::<String>(Err(error(Some(404)))).unwrap(), None);
    }

    #[test]
    fn every_other_error_passes_through_unchanged() {
        // 500＝server 壞掉；沒有狀態＝連不上。兩者都不得被讀成「沒有內容」。
        for status in [Some(500), None] {
            let passed = none_if_missing::<String>(Err(error(status))).unwrap_err();
            assert_eq!((passed.status, passed.message.as_str()), (status, "boom"));
        }
    }

    #[test]
    fn a_found_document_gives_its_content_and_the_rest_reads_the_same() {
        let content = |document: (&str, &str)| document.1.to_string();
        assert_eq!(content_if_found(Ok(("proposal", "# Proposal\n")), content).unwrap().as_deref(), Some("# Proposal\n"));
        assert_eq!(content_if_found(Err(error(Some(404))), content).unwrap(), None);
        assert_eq!(content_if_found(Err(error(Some(500))), content).unwrap_err().message, "boom");
    }
}

#[cfg(test)]
mod discussion_document_tests {
    use super::discussion_document_of;
    use speclink_protocol::query::ShowDiscussionResponse;
    use speclink_remote::RemoteError;

    const INFO: &str = r#"{"slug":"panel","topic":"Panel","status":"promoted","rounds":0,"created":"2026-11-01","promotedTo":["add-y"],"path":"discussions/panel.md","archived":false}"#;

    fn shown(cuts: &str) -> ShowDiscussionResponse {
        serde_json::from_str(&format!(r##"{{"info":{INFO},"content":"# Discussion\n"{cuts}}}"##)).unwrap()
    }

    #[test]
    fn discussion_document_carries_the_cuts_of_the_detail_response() {
        let wire = r#"[{"cut":"cut 3","title":"路線圖","note":"","line":"**cut 3 `add-z`**: 路線圖","changes":["add-z"],"changesInBold":true,"unpromoted":["add-z"]}]"#;
        let doc = discussion_document_of(Ok(shown(&format!(r#","cuts":{wire}"#)))).unwrap().expect("found");
        let json = serde_json::to_value(&doc).unwrap();
        assert_eq!(json["content"], "# Discussion\n");
        assert_eq!(json["cuts"], serde_json::from_str::<serde_json::Value>(wire).unwrap(), "cuts 逐欄同值");
        let mut keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["content", "cuts"], "與本地的討論記錄回應同形");
    }

    #[test]
    fn discussion_document_from_an_old_server_has_empty_cuts() {
        let doc = discussion_document_of(Ok(shown(""))).unwrap().expect("found");
        assert_eq!(doc.content, "# Discussion\n");
        assert!(doc.cuts.is_empty());
    }

    #[test]
    fn discussion_document_not_found_is_none_and_other_errors_pass_through() {
        let error = |status| RemoteError { message: "boom".into(), reason: None, status, evidence: None };
        assert_eq!(discussion_document_of(Err(error(Some(404)))).unwrap(), None);
        assert_eq!(discussion_document_of(Err(error(Some(500)))).unwrap_err().message, "boom");
    }
}

#[cfg(test)]
mod error_text_tests {
    use super::{revert_error_text, SetTasksFailure};
    use speclink_protocol::command::RevertBlockedEvidence;
    use speclink_remote::RemoteError;

    fn error(message: &str, evidence: Option<RevertBlockedEvidence>) -> RemoteError {
        RemoteError { message: message.into(), reason: None, status: Some(409), evidence }
    }

    #[test]
    fn a_blocked_revert_becomes_the_structured_error_of_the_local_bridge() {
        let touched = vec!["src/a.rs".to_string()];
        let evidence = RevertBlockedEvidence { checked_tasks: 1, touched_files: touched.clone() };
        let text = revert_error_text(error("work traces found", Some(evidence)));

        let json: serde_json::Value = serde_json::from_str(&text).expect("structured error");
        assert_eq!(json["kind"], "revertBlocked");
        assert_eq!(json["checkedTasks"], 1);
        assert_eq!(json["touchedFiles"], serde_json::json!(["src/a.rs"]));
        assert_eq!(text, speclink_desktop_core::manage::revert_blocked_error(1, &touched));
    }

    #[test]
    fn a_revert_error_without_evidence_keeps_its_message() {
        assert_eq!(revert_error_text(error("change not found: demo", None)), "change not found: demo");
    }

    #[test]
    fn a_stopped_batch_reports_the_finished_count_and_the_reason() {
        let failure = SetTasksFailure { completed: 2, error: error("離線", None) };
        assert_eq!(failure.to_string(), "批次寫回中止（已完成 2 筆）：離線");
    }
}

#[cfg(test)]
mod connection_check_tests {
    use super::{ConnectionState, ConnectionStateEvent, TokenManager, DEFAULT_FAILURE_THRESHOLD};
    use speclink_remote::credentials::MemoryCredentialStore;
    use speclink_remote::RemoteError;
    use std::cell::Cell;
    use std::sync::mpsc::{channel, Receiver};
    use std::time::Duration;

    /// 測試不真的等待：空間隔的個數＝離線閾值減一，最多送到閾值次數。
    const NO_WAIT: [Duration; DEFAULT_FAILURE_THRESHOLD - 1] = [Duration::ZERO; DEFAULT_FAILURE_THRESHOLD - 1];

    fn manager() -> (TokenManager, Receiver<ConnectionStateEvent>) {
        let (tx, rx) = channel();
        let manager = TokenManager::with_connection_state(
            "http://server.test",
            "conn_x",
            DEFAULT_FAILURE_THRESHOLD,
            move |event| {
                let _ = tx.send(event);
            },
        );
        manager.adopt_access_token("pat");
        (manager, rx)
    }

    fn status(status: u16) -> RemoteError {
        RemoteError { message: "answered".into(), reason: None, status: Some(status), evidence: None }
    }

    #[test]
    fn check_connection_goes_offline_after_three_unreachable_sends() {
        let (manager, rx) = manager();
        let sends = Cell::new(0);
        manager.check_connection(&MemoryCredentialStore::new(), |_| -> Result<(), RemoteError> {
            sends.set(sends.get() + 1);
            Err(speclink_remote::translate_transport())
        }, &NO_WAIT);
        assert_eq!(sends.get(), 3);
        assert_eq!(manager.connection_state(), ConnectionState::Offline);
        let events: Vec<_> = rx.try_iter().collect();
        assert_eq!(events.len(), 1, "恰好一則事件");
        assert_eq!(events[0].state, ConnectionState::Offline);
        assert_eq!(manager.current_state("conn_x"), events[0], "目前狀態帶著進入 offline 時廣播的訊息");
    }

    #[test]
    fn check_connection_stays_online_when_the_retry_succeeds() {
        let (manager, rx) = manager();
        let sends = Cell::new(0);
        manager.check_connection(&MemoryCredentialStore::new(), |_| {
            sends.set(sends.get() + 1);
            if sends.get() == 1 { Err(speclink_remote::translate_transport()) } else { Ok(()) }
        }, &NO_WAIT);
        assert_eq!(sends.get(), 2);
        assert_eq!(manager.connection_state(), ConnectionState::Online);
        assert!(rx.try_iter().next().is_none(), "沒有事件");
        assert_eq!(
            manager.current_state("conn_x"),
            ConnectionStateEvent { connection_id: "conn_x".into(), state: ConnectionState::Online, message: None }
        );
    }

    #[test]
    fn check_connection_on_an_offline_connection_sends_once_and_returns_online() {
        let (manager, rx) = manager();
        let store = MemoryCredentialStore::new();
        for _ in 0..DEFAULT_FAILURE_THRESHOLD {
            let _ = manager.execute(&store, |_| -> Result<(), RemoteError> {
                Err(speclink_remote::translate_transport())
            });
        }
        assert_eq!(manager.connection_state(), ConnectionState::Offline);
        let _ = rx.try_iter().count();

        let sends = Cell::new(0);
        manager.check_connection(&store, |_| {
            sends.set(sends.get() + 1);
            Ok(())
        }, &NO_WAIT);
        assert_eq!(sends.get(), 1);
        let events: Vec<_> = rx.try_iter().collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, ConnectionState::Online);
        assert_eq!(manager.current_state("conn_x").message, None, "回到 online 不留離線訊息");
    }

    #[test]
    fn check_connection_on_an_offline_connection_that_is_still_unreachable_sends_once() {
        let (manager, rx) = manager();
        let store = MemoryCredentialStore::new();
        for _ in 0..DEFAULT_FAILURE_THRESHOLD {
            let _ = manager.execute(&store, |_| -> Result<(), RemoteError> {
                Err(speclink_remote::translate_transport())
            });
        }
        let offline: Vec<_> = rx.try_iter().collect();
        assert_eq!(offline.len(), 1);

        let sends = Cell::new(0);
        manager.check_connection(&store, |_| -> Result<(), RemoteError> {
            sends.set(sends.get() + 1);
            Err(speclink_remote::translate_transport())
        }, &NO_WAIT);
        assert_eq!(sends.get(), 1, "已是 offline：只送一次");
        assert_eq!(manager.connection_state(), ConnectionState::Offline);
        assert!(rx.try_iter().next().is_none(), "狀態沒變，沒有事件");
        assert_eq!(manager.current_state("conn_x"), offline[0], "目前狀態仍是當初廣播的那一則");
    }

    #[test]
    fn check_connection_sends_nothing_when_the_connection_needs_reauth() {
        let (tx, _rx) = channel();
        // 沒有 bearer、Keychain 也是空的：第一個請求就進 needs-reauth。
        let manager = TokenManager::with_connection_state("http://server.test", "conn_x", 3, move |event| {
            let _ = tx.send(event);
        });
        let store = MemoryCredentialStore::new();
        let _ = manager.execute(&store, |_| Ok(()));
        assert_eq!(manager.connection_state(), ConnectionState::NeedsReauth);

        let sends = Cell::new(0);
        manager.check_connection(&store, |_| {
            sends.set(sends.get() + 1);
            Ok(())
        }, &NO_WAIT);
        assert_eq!(sends.get(), 0, "needs-reauth 時一次都不送");
        let current = manager.current_state("conn_x");
        assert_eq!(current.state, ConnectionState::NeedsReauth);
        assert!(current.message.unwrap_or_default().contains("重新登入"));
    }

    #[test]
    fn check_connection_stops_after_one_answered_refusal() {
        let (manager, _rx) = manager();
        let sends = Cell::new(0);
        manager.check_connection(&MemoryCredentialStore::new(), |_| -> Result<(), RemoteError> {
            sends.set(sends.get() + 1);
            Err(status(403))
        }, &NO_WAIT);
        assert_eq!(sends.get(), 1);
        assert_eq!(manager.connection_state(), ConnectionState::Online);
    }
}
