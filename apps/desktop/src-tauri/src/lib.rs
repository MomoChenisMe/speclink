//! Speclink 桌面 app 的 Tauri 殼。
//!
//! 每個 #[tauri::command] 是對 speclink-desktop-core 的單行委派（薄包裝）——
//! 真正的邏輯與測試在 speclink-desktop-core，此層只做 IPC 接線。
//! Rust 側無 current-root 可變全域（workspace-session 決策 4）：所有讀寫
//! command 逐呼叫收 root，直通 desktop-core 的帶路徑函式；分頁切換不再改寫
//! 任何全域，前一分頁 in-flight 呼叫以其原 root 結算。
//!
//! # 執行緒契約
//!
//! 非 async command 在 app 唯一的主執行緒上執行——期間視窗事件、tray 圖示
//! 點擊、面板開閉全部停擺。因此凡會觸及檔案系統或 spawn 子進程（git 等）的
//! command，一律 async fn＋`tauri::async_runtime::spawn_blocking` 委派至執行緒
//! 池（design D2 原只涵蓋寫入側，desktop-async-commands 擴及全部 IO command）。
//!
//! 維持同步的只有純記憶體或純視窗操作，不觸檔案系統、不 spawn 子進程：
//!
//! - `startup_dir`——讀行程環境（啟動時的工作目錄）
//! - `app_info`——讀編譯期版本常數與平台（關於頁）
//! - `connection_state`——讀記憶體中的 TokenManager 健康狀態
//! - `remote_unwatch`——退訂事件中樞，只動記憶體中的訂閱表
//! - `toggle_tray_panel`、`hide_tray_panel`、`quit_app`——純視窗／行程操作
//!   （例外：Windows 的 `toggle_tray_panel` 為 async——在同步 command 內建立視窗，
//!   Windows 會因 WebView2 死結，見 Tauri `WebviewWindowBuilder::new` 的 Known issues）
//! - tray recovery 動作轉發（[`tray`] 模組）——只釘 action 名稱與聚焦政策
//!
//! 新增 command 時：只要碰到檔案系統或子進程，就是 async＋spawn_blocking。

pub mod cli_install;
pub mod connections;
pub mod event_manager;
mod fs_actions;
pub mod remote;
pub mod tray;
mod watch;
mod panel;
#[cfg(target_os = "macos")]
mod trackpad_gesture;

use std::path::PathBuf;

use serde_json::Value;
use tauri::{Emitter, Manager};

/// 關於頁的版本資訊（desktop-about-page design D1）：app 版號由殼帶入，其餘由 desktop-core 回齊。
#[tauri::command]
fn app_info(app: tauri::AppHandle) -> speclink_desktop_core::project::AppInfo {
    speclink_desktop_core::project::app_info(&app.package_info().version.to_string())
}

#[tauri::command]
async fn cli_install_probe(app: tauri::AppHandle) -> Result<cli_install::CliInstallProbe, String> {
    let version = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || cli_install::probe(version))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cli_deploy(plan: cli_install::CliDeployPlan) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || cli_install::deploy(plan))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cli_zprofile_append(line: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || cli_install::zprofile_append(&line))
        .await
        .map_err(|e| e.to_string())?
}

// 讀取型 command 一律回 Result：worker 失敗（JoinError——閉包 panic 或
// 關閉期取消）轉為 invoke 錯誤回報。留 .expect 會在 tokio task 內 panic 被
// 吞掉，前端 promise 永不 settle；成功路徑的回傳形狀不變。
#[tauri::command]
async fn list_changes(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::list_changes_at(&root)
    })
    .await
    .map_err(|e| format!("list_changes worker failed: {e}"))
}

#[tauri::command]
async fn list_specs(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || speclink_desktop_core::query::list_specs_at(&root))
        .await
        .map_err(|e| format!("list_specs worker failed: {e}"))
}

#[tauri::command]
async fn status(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::status_at(&root, &change)
    })
    .await
    .map_err(|e| format!("status worker failed: {e}"))?
}

#[tauri::command]
async fn document(root: PathBuf, change: String, artifact: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::document_at(&root, &change, &artifact)
    })
    .await
    .map_err(|e| format!("document worker failed: {e}"))
}

#[tauri::command]
async fn spec_document(root: PathBuf, capability: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::spec_document_at(&root, &capability)
    })
    .await
    .map_err(|e| format!("spec_document worker failed: {e}"))
}

#[tauri::command]
async fn list_manual_pages(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manual::list_manual_pages_at(&root)
    })
    .await
    .map_err(|e| format!("list_manual_pages worker failed: {e}"))
}

#[tauri::command]
async fn get_manual_page(root: PathBuf, slug: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manual::manual_page_at(&root, &slug)
    })
    .await
    .map_err(|e| format!("get_manual_page worker failed: {e}"))
}

#[tauri::command]
async fn search_workspace(root: PathBuf, query: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::search::search_workspace_at(&root, &query)
    })
    .await
    .map_err(|e| format!("search_workspace worker failed: {e}"))
}

#[tauri::command]
async fn change_capabilities(root: PathBuf, change: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::change_capabilities_at(&root, &change)
    })
    .await
    .map_err(|e| format!("change_capabilities worker failed: {e}"))
}

#[tauri::command]
async fn change_meta(root: PathBuf, change: String) -> Result<Option<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::change_meta_at(&root, &change)
    })
    .await
    .map_err(|e| format!("change_meta worker failed: {e}"))
}

#[tauri::command]
async fn delete_change(root: PathBuf, change: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::delete_change_at(&root, &change)
    })
    .await
    .map_err(|e| format!("delete_change worker failed: {e}"))?
}

#[tauri::command]
async fn revert_change_to_proposed(root: PathBuf, change: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::revert_change_to_proposed_at(&root, &change)
    })
    .await
    .map_err(|e| format!("revert worker failed: {e}"))?
}

#[tauri::command]
// 寫入型 command 一律 async＋spawn_blocking（design D2）：完成路徑可能秒級
// （git spawn 在部分環境極慢），非 async command 會佔用主執行緒凍結整窗。
// 委派移至執行緒池；並發寫回由 desktop-core 的全域寫鎖序列化。
async fn set_task_done(
    root: PathBuf,
    change: String,
    task: String,
    done: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::set_task_done_at(&root, &change, &task, done)
    })
    .await
    .map_err(|e| format!("task write worker failed: {e}"))?
}

#[tauri::command]
async fn set_all_tasks(root: PathBuf, change: String, done: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::set_all_tasks_at(&root, &change, done)
    })
    .await
    .map_err(|e| format!("task write worker failed: {e}"))?
}

#[tauri::command]
async fn move_task(
    root: PathBuf,
    change: String,
    from: usize,
    to: usize,
    before: Option<bool>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::move_task_at(&root, &change, from, to, before)
    })
    .await
    .map_err(|e| format!("task write worker failed: {e}"))?
}

#[tauri::command]
async fn reorder_card(
    root: PathBuf,
    kind: String,
    id: String,
    prev_id: Option<String>,
    next_id: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::reorder_card_at(
            &root,
            &kind,
            &id,
            prev_id.as_deref(),
            next_id.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("task write worker failed: {e}"))?
}

#[tauri::command]
// 前置的新增與移除（add-change-plan-desktop design D6）：單行委派到桌面 core，
// 守門與錯誤文字都是引擎的。
async fn set_change_depends(
    root: PathBuf,
    change: String,
    on: Vec<String>,
    remove: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::set_depends_at(&root, &change, &on, remove)
    })
    .await
    .map_err(|e| format!("task write worker failed: {e}"))?
}

#[tauri::command]
// 排程分頁的前置候選名冊（add-change-plan-remote D9）：單行委派到桌面 core，與
// set_change_depends 同一定根。
async fn depends_candidates(root: PathBuf, change: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manage::depends_candidates_at(&root, &change)
    })
    .await
    .map_err(|e| format!("depends candidates worker failed: {e}"))?
}

#[tauri::command]
async fn validate(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::validate_at(&root, &change)
    })
    .await
    .map_err(|e| format!("validate worker failed: {e}"))?
}

#[tauri::command]
async fn analyze(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::analyze_at(&root, &change)
    })
    .await
    .map_err(|e| format!("analyze worker failed: {e}"))?
}

#[tauri::command]
async fn archive(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::archive_at(&root, &change)
    })
    .await
    .map_err(|e| format!("archive worker failed: {e}"))?
}

#[tauri::command]
async fn archive_carry(
    root: PathBuf,
    change: String,
    carry_review: bool,
    carry_verify: bool,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::archive_carry_at(&root, &change, carry_review, carry_verify)
    })
    .await
    .map_err(|e| format!("archive_carry worker failed: {e}"))?
}

#[tauri::command]
async fn discard_review(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::discard_review_at(&root, &change)
    })
    .await
    .map_err(|e| format!("discard_review worker failed: {e}"))?
}

#[tauri::command]
async fn discard_verify(root: PathBuf, change: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::verbs::discard_verify_at(&root, &change)
    })
    .await
    .map_err(|e| format!("discard_verify worker failed: {e}"))?
}

#[tauri::command]
async fn archived_changes(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::cache::archived_changes_at(&root)
    })
    .await
    .map_err(|e| format!("archived_changes worker failed: {e}"))
}

#[tauri::command]
async fn archived_document(
    root: PathBuf,
    dated_name: String,
    artifact: String,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::archived_document_at(&root, &dated_name, &artifact)
    })
    .await
    .map_err(|e| format!("archived_document worker failed: {e}"))
}

#[tauri::command]
async fn archived_capabilities(root: PathBuf, dated_name: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::archived_capabilities_at(&root, &dated_name)
    })
    .await
    .map_err(|e| format!("archived_capabilities worker failed: {e}"))
}

/// 一站的活工單（drawer-quality-ticket-tab D1／D2）：`{ "rounds": [ … ] }`，無工單、
/// 未知站別或格式壞掉皆回 null。
#[tauri::command]
async fn station_ticket(root: PathBuf, change: String, station: String) -> Result<Option<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::station_ticket_at(&root, &change, &station)
    })
    .await
    .map_err(|e| format!("station_ticket worker failed: {e}"))
}

/// 已封存 change 帶走的工單，形狀與 null 語意同 `station_ticket`。
#[tauri::command]
async fn archived_station_ticket(
    root: PathBuf,
    dated_name: String,
    station: String,
) -> Result<Option<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::archived_station_ticket_at(&root, &dated_name, &station)
    })
    .await
    .map_err(|e| format!("archived_station_ticket worker failed: {e}"))
}

/// change artifact 的磁碟位置（詳情頁「開啟 ▾」）：與 `document` 同一套解析（worktree 副本）。
#[tauri::command]
async fn document_location(
    root: PathBuf,
    change: String,
    artifact: String,
) -> Result<Option<speclink_desktop_core::query::DocumentLocation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::document_location_at(&root, &change, &artifact)
    })
    .await
    .map_err(|e| format!("document_location worker failed: {e}"))
}

/// 討論記錄的磁碟位置（詳情頁「開啟 ▾」）：與 `discussion_document` 同一套解析（封存後備）。
#[tauri::command]
async fn discussion_location(
    root: PathBuf,
    slug: String,
) -> Result<Option<speclink_desktop_core::query::DocumentLocation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::discussions::discussion_location_at(&root, &slug)
    })
    .await
    .map_err(|e| format!("discussion_location worker failed: {e}"))
}

/// 正式規格的磁碟位置（規格詳情頁「開啟 ▾」）：與 `spec_document` 同一個 store。
#[tauri::command]
async fn spec_location(
    root: PathBuf,
    capability: String,
) -> Result<Option<speclink_desktop_core::query::DocumentLocation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::spec_location_at(&root, &capability)
    })
    .await
    .map_err(|e| format!("spec_location worker failed: {e}"))
}

/// 手冊頁的磁碟位置（手冊頁「開啟 ▾」）：與 `get_manual_page` 同一條 slug 守門與路徑解析。
#[tauri::command]
async fn manual_location(
    root: PathBuf,
    slug: String,
) -> Result<Option<speclink_desktop_core::query::DocumentLocation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::manual::manual_location_at(&root, &slug)
    })
    .await
    .map_err(|e| format!("manual_location worker failed: {e}"))
}

/// 已封存 change 的 artifact 磁碟位置（已封存詳情頁「開啟 ▾」）：與 `archived_document` 同一個 store。
#[tauri::command]
async fn archived_document_location(
    root: PathBuf,
    dated_name: String,
    artifact: String,
) -> Result<Option<speclink_desktop_core::query::DocumentLocation>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::query::archived_document_location_at(&root, &dated_name, &artifact)
    })
    .await
    .map_err(|e| format!("archived_document_location worker failed: {e}"))
}

#[tauri::command]
async fn list_discussions(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::discussions::list_discussions_at(&root)
    })
    .await
    .map_err(|e| format!("list_discussions worker failed: {e}"))
}

#[tauri::command]
async fn discussion_document(
    root: PathBuf,
    slug: String,
) -> Result<Option<speclink_desktop_core::discussions::DiscussionDocument>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::discussions::discussion_document_at(&root, &slug)
    })
    .await
    .map_err(|e| format!("discussion_document worker failed: {e}"))
}

#[tauri::command]
async fn promote_discussion(
    root: PathBuf,
    slug: String,
    name: Option<String>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::discussions::promote_discussion_at(&root, &slug, name.as_deref())
    })
    .await
    .map_err(|e| format!("promote_discussion worker failed: {e}"))?
}

#[tauri::command]
async fn archive_discussion(root: PathBuf, slug: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::discussions::archive_discussion_at(&root, &slug)
    })
    .await
    .map_err(|e| format!("archive_discussion worker failed: {e}"))?
}

/// 監看器槽位：目標集合不變時沿用原監看，改變時整顆替換（drop 舊監看即停止）。
/// `tickets` 於 command 進 pool 前取號——兩條重掛鏈（activation 與
/// workspace-changed 驅動）交錯時，槽位以序號拒絕陳舊的慢工反超。
struct WatcherState {
    tickets: std::sync::atomic::AtomicU64,
    slot: std::sync::Mutex<watch::WatchSlot>,
}

impl WatcherState {
    /// 取號是純記憶體操作，於 command 進 pool 前呼叫。
    fn next_ticket(&self) -> u64 {
        self.tickets.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    }

    fn slot(&self) -> std::sync::MutexGuard<'_, watch::WatchSlot> {
        self.slot.lock().expect("watcher lock poisoned")
    }

    /// 暫停監看期間執行 `f`（desktop-spec-dir-migration D2）；`f` 結束（含 panic）即恢復。
    fn while_paused<T>(&self, ticket: u64, f: impl FnOnce() -> T) -> T {
        struct Resume<'a>(&'a WatcherState);
        impl Drop for Resume<'_> {
            fn drop(&mut self) {
                if let Ok(mut slot) = self.0.slot.lock() {
                    slot.resume();
                }
            }
        }
        self.slot().pause(ticket);
        let _resume = Resume(self);
        f()
    }
}

/// git 身分預熱（design D1）：首抓可能秒級（GUI 進程 spawn git 極慢的環境），
/// 掛監看（＝專案成為活躍）時背景執行緒先填快取——首次勾選不再付這筆成本。
/// 失敗靜默，完成路徑的 cached_git_identity 會自行補抓。
fn prewarm_identity(root: PathBuf) {
    std::thread::spawn(move || {
        let _ = speclink_desktop_core::manage::cached_git_identity(&root);
    });
}

/// 開啟專案＝純探測：只回報本機 project／remoteBinding／uninitialized payload，
/// 錯誤走 Result；不改寫任何全域、不重掛
/// 監看——同一路徑重複呼叫冪等無副作用。監看跟隨由前端顯式 watch_workspace。
#[tauri::command]
async fn open_project(path: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let probe = speclink_desktop_core::project::open_project_at(std::path::Path::new(&path))?;
        serde_json::to_value(&probe).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("open_project worker failed: {e}"))?
}

#[tauri::command]
async fn init_project(path: String, tools: Vec<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let probe =
            speclink_desktop_core::project::init_project_at(std::path::Path::new(&path), &tools)?;
        serde_json::to_value(&probe).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("init_project worker failed: {e}"))?
}

/// 對未啟用資料夾補齊工作區檔（desktop-enable-speclink-prompt 決策 4：獨立
/// command，不復用 init_project——其引擎路徑對已有 openspec/ 的目錄必然 bail）。
#[tauri::command]
async fn adopt_project(path: String, tools: Vec<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let probe =
            speclink_desktop_core::project::adopt_project_at(std::path::Path::new(&path), &tools)?;
        serde_json::to_value(&probe).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("adopt_project worker failed: {e}"))?
}

/// 啟動語境的預設目錄（決策 4 首啟路徑）：回傳行程啟動時的工作目錄——前端
/// 首啟無持久化分頁時據此顯式 openProjectAt（自專案目錄啟動的自動開啟語意
/// 凍結）。純讀、無任何可變全域。
#[tauri::command]
fn startup_dir() -> String {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .display()
        .to_string()
}

/// 專案統計（背景分頁徽章快照）：唯讀、收路徑參數。
#[tauri::command]
async fn project_stats(path: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::project::project_stats_at(std::path::Path::new(&path))
    })
    .await
    .map_err(|e| format!("project_stats worker failed: {e}"))?
}

/// 技能檔過期探測（desktop-instruction-staleness-prompt 決策 4）：獨立唯讀
/// command，不掛進 open_project——後者是純探測 probe，不承擔第二職責。
#[tauri::command]
async fn probe_assets(path: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::project::probe_assets_at(std::path::Path::new(&path))
    })
    .await
    .map_err(|e| format!("probe_assets worker failed: {e}"))
}

/// 技能檔整套再生（決策 5）：委派引擎既有 update()。寫入型 command 一律
/// async＋spawn_blocking（design D2）——再生十餘個檔案，不得凍結主執行緒。
/// update 可能把 openspec/ 改名為 speclink/：整段更新期間暫停監看（Windows 上活著的
/// 監看會擋住改名），前端完成後以 watch_workspace 重掛（desktop-spec-dir-migration D2）。
#[tauri::command]
async fn update_assets(app: tauri::AppHandle, path: String) -> Result<Value, String> {
    let ticket = app.try_state::<WatcherState>().map(|state| state.next_ticket());
    tauri::async_runtime::spawn_blocking(move || {
        let update = || speclink_desktop_core::project::update_assets_at(std::path::Path::new(&path));
        match (app.try_state::<WatcherState>(), ticket) {
            (Some(state), Some(ticket)) => state.while_paused(ticket, update),
            _ => update(),
        }
    })
    .await
    .map_err(|e| format!("asset update worker failed: {e}"))?
}

/// 監看重掛（決策 5）：顯式跟隨活躍 session。前端於每次 workspace-changed
/// 後也會重掛（worktree 增減會改變監看拓撲）——槽位比對目標集合，不變即
/// 沿用原監看，真的重建時才預熱 git 身分。workspace-changed 事件 payload 為
/// 被監看的 root 字串（session 的事件來源據此過濾）。root 收字串並原樣回送，
/// 避免 PathBuf 往返改寫字面。
/// 監看不可用僅記錄、不回錯——app 照常、僅失去自動刷新（既有降級語意）。
/// 掛載大樹（遞迴走訪）屬 IO，整段重掛移至 spawn_blocking——槽位鎖在背景
/// 執行緒取得，主執行緒不等待掛載完成。序號在進 pool 前取（取號是純記憶體
/// 操作）：pool 內完成順序不定，槽位據此拒絕陳舊的慢工反超。
#[tauri::command]
async fn watch_workspace(app: tauri::AppHandle, root: String) {
    let ticket = match app.try_state::<WatcherState>() {
        Some(state) => state.next_ticket(),
        None => return,
    };
    let root_path = PathBuf::from(&root);
    let emitter = app.clone();
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let Some(state) = app.try_state::<WatcherState>() else {
            return;
        };
        let rearmed = state.slot().rearm(
            ticket,
            &root_path,
            std::time::Duration::from_millis(400),
            move || {
                let _ = emitter.emit("workspace-changed", root.clone());
            },
        );
        match rearmed {
            Ok(true) => prewarm_identity(root_path),
            Ok(false) => {}
            Err(e) => eprintln!("speclink-desktop: file watching unavailable: {e}"),
        }
    })
    .await;
    if let Err(e) = joined {
        eprintln!("speclink-desktop: watch worker failed: {e}");
    }
}

/// 有 checkout 的 remote 專案的技能檔監看（remote-skill-delivery D8）：掛上 checkout 裡
/// 各工具的技能目錄與 `.speclink.yaml`，變動時以 `checkout-skills-changed` 通知（payload 為
/// checkout 的路徑，原樣回送）。和本機的 `workspace-changed` 分開：它只讓前端重新探測
/// 技能檔，不重新載入專案資料。沿用同一個監看槽位——跟著作用中的分頁，同一時間只有一個
/// 監看。掛不上只記錄、不回錯（既有降級語意）。
#[tauri::command]
async fn watch_checkout_skills(app: tauri::AppHandle, checkout: String) {
    let ticket = match app.try_state::<WatcherState>() {
        Some(state) => state.next_ticket(),
        None => return,
    };
    let checkout_path = PathBuf::from(&checkout);
    let emitter = app.clone();
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let Some(state) = app.try_state::<WatcherState>() else {
            return;
        };
        let rearmed = state.slot().rearm_checkout(
            ticket,
            &checkout_path,
            std::time::Duration::from_millis(400),
            move || {
                let _ = emitter.emit("checkout-skills-changed", checkout.clone());
            },
        );
        if let Err(e) = rearmed {
            eprintln!("speclink-desktop: checkout skill watching unavailable: {e}");
        }
    })
    .await;
    if let Err(e) = joined {
        eprintln!("speclink-desktop: watch worker failed: {e}");
    }
}

#[tauri::command]
async fn read_settings(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = speclink_desktop_core::settings::read_settings_at(&root)?;
        serde_json::to_value(&snapshot).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("read_settings worker failed: {e}"))?
}

#[tauri::command]
async fn write_app_tools(root: PathBuf, tools: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::write_tools_at(&root, &tools)
    })
    .await
    .map_err(|e| format!("write_app_tools worker failed: {e}"))?
}

#[tauri::command]
async fn write_workflow_config(
    root: PathBuf,
    locale: Option<String>,
    spec_locale: Option<String>,
    tdd: bool,
    audit: bool,
    worktree: bool,
    conversation: Option<String>,
) -> Result<(), String> {
    let fields = speclink_desktop_core::settings::WorkflowPolicyFields {
        locale,
        spec_locale,
        tdd,
        audit,
        worktree,
        conversation,
    };
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::write_workflow_fields_at(&root, &fields)
    })
    .await
    .map_err(|e| format!("write_workflow_config worker failed: {e}"))?
}

/// 產出流程快照（desktop-schema-panel design D2）：root 有值＝local 三層組裝；
/// 缺席＝remote 模式，desktop core 以內嵌內建組裝（不打 server、不讀本機層）。
#[tauri::command]
async fn read_schemas(root: Option<PathBuf>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = match root {
            Some(root) => speclink_desktop_core::settings::read_schemas_at(&root)?,
            None => speclink_desktop_core::settings::builtin_schemas(),
        };
        serde_json::to_value(&snapshot).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("read_schemas worker failed: {e}"))?
}

#[tauri::command]
async fn write_workflow_schema(root: PathBuf, name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::write_workflow_schema_at(&root, &name)
    })
    .await
    .map_err(|e| format!("write_workflow_schema worker failed: {e}"))?
}

#[tauri::command]
async fn fork_schema(root: PathBuf, source: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::fork_schema_at(&root, &source)
    })
    .await
    .map_err(|e| format!("fork_schema worker failed: {e}"))?
}

/// 建立自訂 schema 骨架（design D5）：佈局用引擎預設，名稱驗證在引擎。
#[tauri::command]
async fn init_schema(root: PathBuf, name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::init_schema_at(&root, &name)
    })
    .await
    .map_err(|e| format!("init_schema worker failed: {e}"))?
}

/// 刪除專案層自訂 schema（design D7）：使用中拒刪、目標由 core 固定解析。
#[tauri::command]
async fn delete_schema(root: PathBuf, name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::delete_schema_at(&root, &name)
    })
    .await
    .map_err(|e| format!("delete_schema worker failed: {e}"))?
}

/// 在系統檔案管理器顯示路徑（design D6 編輯入口）：path 來自 read_schemas 快照。
#[tauri::command]
async fn reveal_in_folder(app: tauri::AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().reveal_item_in_dir(&path).map_err(|e| e.to_string())
}

/// 以系統預設 App 開啟詳情頁目前分頁的文件（design D4「開啟 ▾」）：與
/// `reveal_in_folder` 同一條 opener 路徑；只收實際目標為 `.md` 的檔案，其餘拒絕
/// （見 `check_default_open`）。
#[tauri::command]
async fn open_path(app: tauri::AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    speclink_desktop_core::fs_actions::check_default_open(&path)?;
    app.opener()
        .open_path(&path, None::<&str>)
        .map_err(|e| e.to_string())
}

/// 寫入 config.yaml 的「專案說明」「產出規則」「審查規則」與「子代理模型」。
/// `context: None`＝不動、`Some(文字)`＝設值（空白即移除鍵，core 落實）；
/// `rules: None`＝不動、`Some(節序清單)`＝整份代換；`review`、`subagent_model`
/// 同理（`Some` 整塊代換）。政策欄位不受本 command 波及。
#[tauri::command]
async fn write_workflow_content(
    root: PathBuf,
    context: Option<String>,
    rules: Option<Vec<(String, Vec<String>)>>,
    review: Option<speclink_desktop_core::settings::ReviewConfig>,
    subagent_model: Option<speclink_desktop_core::settings::SubagentModelConfig>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        speclink_desktop_core::settings::write_workflow_content_at(
            &root,
            &content_edit(context, &rules, &review, &subagent_model),
        )
    })
    .await
    .map_err(|e| format!("write_workflow_content worker failed: {e}"))?
}

/// 兩個內容寫入指令共用的參數轉換：context 為 null 不動、有值即設值（空白＝移除，
/// core 落實）；rules、review 與 subagent_model 為 null 不動。
fn content_edit<'a>(
    context: Option<String>,
    rules: &'a Option<Vec<(String, Vec<String>)>>,
    review: &'a Option<speclink_desktop_core::settings::ReviewConfig>,
    subagent_model: &'a Option<speclink_desktop_core::settings::SubagentModelConfig>,
) -> speclink_desktop_core::settings::ContentEdit<'a> {
    use speclink_desktop_core::settings::{ContentEdit, ContextEdit};
    ContentEdit {
        context: context.map_or(ContextEdit::Keep, ContextEdit::Set),
        rules: rules.as_deref(),
        review: review.as_ref(),
        subagent_model: subagent_model.as_ref(),
    }
}

/// 連線 registry 檔位置：appConfigDir 下 connections.json（design 決策 4）。
fn connections_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| connections::registry_path(&dir))
        .map_err(|e| format!("無法取得 app 設定目錄：{e}"))
}

/// 連線層狀態：credential 出入口（生產＝OS Keychain）與 per-origin 的
/// TokenManager（access token 記憶體持有——短效、絕不落盤、絕不過境 TS，
/// 決策 2；換發與 401 語意見 remote 模組）。
struct ConnectionsState {
    credentials: Box<dyn speclink_remote::credentials::CredentialStore>,
    managers:
        std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<remote::TokenManager>>>,
    state_observer: std::sync::Arc<dyn Fn(remote::ConnectionStateEvent) + Send + Sync>,
    /// 進行中的登入的取消旗標（connection_login_cancel 設定）。
    logins: connections::LoginCancels,
    /// 每個 remote 分頁握手宣告的事件串流：remote_open 記下、remote_watch 的訂閱
    /// 讀取、connection_remove 清掉。
    streams: remote::DeclaredStreams,
}

impl ConnectionsState {
    /// 該 origin 的 TokenManager——惰性建立、跨 command 共用（needs-reauth
    /// 狀態與 token 快取都掛在同一顆上）。
    fn manager_for(&self, origin: &str) -> std::sync::Arc<remote::TokenManager> {
        let observer = self.state_observer.clone();
        self.managers
            .lock()
            .expect("manager lock")
            .entry(origin.to_string())
            .or_insert_with(|| {
                std::sync::Arc::new(remote::TokenManager::with_state_observer(
                    origin,
                    remote::DEFAULT_FAILURE_THRESHOLD,
                    move |event| observer(event),
                ))
            })
            .clone()
    }

    fn manager_for_connection(
        &self,
        connection_id: &str,
        origin: &str,
    ) -> std::sync::Arc<remote::TokenManager> {
        let manager = self.manager_for(origin);
        manager.bind_connection_id(connection_id);
        manager
    }

}

/// 條目的 TS 檢視：registry 欄位＋由 Keychain 推導的登入狀態。secret 不出現。
fn entry_view(entry: &connections::ConnectionEntry, state: &ConnectionsState) -> Value {
    let logged_in = connections::logged_in(&entry.origin, &*state.credentials);
    let mut view = serde_json::to_value(entry).expect("entry serializes");
    view["loggedIn"] = Value::Bool(logged_in);
    view
}

#[tauri::command]
async fn connection_list(app: tauri::AppHandle) -> Result<Vec<Value>, String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        Ok(connections::read_registry(&path)
            .iter()
            .map(|entry| entry_view(entry, &state))
            .collect())
    })
    .await
    .map_err(|e| format!("connection_list worker failed: {e}"))?
}

#[tauri::command]
async fn connection_add(
    app: tauri::AppHandle,
    base_url: String,
    name: String,
) -> Result<Value, String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let entry = connections::add_connection(&path, &base_url, &name)?;
        Ok(entry_view(&entry, &state))
    })
    .await
    .map_err(|e| format!("connection_add worker failed: {e}"))?
}

/// chooser 的 checkout 先檢查階段（零寫入）：驗證資料夾與 marker 一致性，
/// 回傳 `{ root, tools }` 供 picker 顯示既有 built-in 工具選集。
#[tauri::command]
async fn inspect_checkout(
    path: String,
    origin: String,
    project: String,
    repo: String,
) -> Result<connections::CheckoutInspection, String> {
    tauri::async_runtime::spawn_blocking(move || {
        connections::inspect_checkout(std::path::Path::new(&path), &origin, &project, &repo)
    })
    .await
    .map_err(|e| format!("inspect_checkout worker failed: {e}"))?
}

/// chooser 的 checkout 提交階段：重做 marker 邊界驗證，無 marker 時寫入與 CLI
/// init remote 同構的 remote section，再對非空 built-in 選集執行 Core reconciliation。
#[tauri::command]
async fn bind_checkout(
    path: String,
    origin: String,
    project: String,
    repo: String,
    tools: Vec<String>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        connections::bind_checkout(std::path::Path::new(&path), &origin, &project, &repo, &tools)
    })
    .await
    .map_err(|e| format!("bind_checkout worker failed: {e}"))?
}

/// 移除連線（決策 6）：登出與刪條目的交易語意在 connections::remove_connection
/// （鎖內執行）；此處只補 in-memory TokenManager 的清理。
#[tauri::command]
async fn connection_remove(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        // 條目要消失了：先取消等待中的登入，它才不會在登出之後寫回 credential。
        if let Some(entry) = connections::read_registry(&path).iter().find(|e| e.id == id) {
            state.logins.cancel(&entry.origin);
        }
        if let Some(origin) = connections::remove_connection(&path, &id, &*state.credentials)? {
            state.managers.lock().expect("manager lock").remove(&origin);
        }
        state.streams.forget_connection(&id);
        Ok(())
    })
    .await
    .map_err(|e| format!("connection_remove worker failed: {e}"))?
}

/// 登入（client-browser-login D7）：在 blocking pool 跑共用的登入程式直到終態；
/// 途中的等待階段經 `connection-login-phase` 事件送往前端，瀏覽器開啟走
/// tauri-plugin-opener，取消由 connection_login_cancel 設旗標。回 TS 的只有狀態
/// 與顯示名——access token 交給記憶體持有、refresh credential 已寫入 Keychain。
#[tauri::command]
async fn connection_login_start(app: tauri::AppHandle, origin: String) -> Result<Value, String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    let cancel = state.logins.begin(&origin);
    tauri::async_runtime::spawn_blocking(move || {
        let emitter = app.clone();
        let emit = move |event: connections::LoginPhaseEvent| {
            let _ = emitter.emit(connections::LOGIN_PHASE_EVENT, event);
        };
        let opener = move |url: &str| -> Result<(), String> {
            use tauri_plugin_opener::OpenerExt;
            app.opener()
                .open_url(url.to_string(), None::<String>)
                .map_err(|e| format!("無法開啟系統瀏覽器：{e}"))
        };
        let io = connections::DesktopLoginIo {
            origin: &origin,
            emit: &emit,
            open_browser: &opener,
            cancel: &cancel,
        };
        let outcome = connections::connection_login(&origin, &*state.credentials, &path, &io);
        state.logins.end(&origin, &cancel);
        let outcome = outcome?;
        if let connections::ConnectionLogin::LoggedIn { access_token: Some(access_token), .. } = &outcome {
            state.manager_for(&origin).adopt_access_token(access_token);
        }
        Ok(outcome.view())
    })
    .await
    .map_err(|e| format!("login worker failed: {e}"))?
}

/// 取消等待中的登入：設旗標，等待迴圈在下一個切片結束並回 cancelled。
#[tauri::command]
fn connection_login_cancel(app: tauri::AppHandle, origin: String) {
    app.state::<std::sync::Arc<ConnectionsState>>().logins.cancel(&origin);
}

/// PAT 登入：PAT 僅單次過境此參數（不回讀、不入 log、不進 TS 狀態）。
#[tauri::command]
async fn pat_login(app: tauri::AppHandle, origin: String, pat: String) -> Result<Value, String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let display = connections::pat_login(&origin, &pat, &*state.credentials, &path)?;
        state.manager_for(&origin).adopt_access_token(&pat);
        Ok(serde_json::json!({ "status": "loggedIn", "display": display }))
    })
    .await
    .map_err(|e| format!("login worker failed: {e}"))?
}

/// 連線的 runtime 狀態（remote 決策 4）：needs-reauth 布林＋繁中訊息。TS 據此
/// 呈現需重新認證，token 本身永不出現。
#[tauri::command]
fn connection_state(app: tauri::AppHandle, origin: String) -> Value {
    let state = app.state::<std::sync::Arc<ConnectionsState>>();
    let message = state.manager_for(&origin).needs_reauth();
    serde_json::json!({ "needsReauth": message.is_some(), "message": message })
}

/// 登出（決策 6）：盡力撤銷＋必刪本機，並丟棄記憶體中的 access token。
#[tauri::command]
async fn connection_logout(app: tauri::AppHandle, origin: String) -> Result<Value, String> {
    let path = connections_path(&app)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let outcome = connections::logout(&origin, &*state.credentials, &path)?;
        state.managers.lock().expect("manager lock").remove(&origin);
        Ok(serde_json::json!({
            "revokedOnServer": outcome.revoked_on_server,
            "patNotice": outcome.pat_notice,
        }))
    })
    .await
    .map_err(|e| format!("logout worker failed: {e}"))?
}

// --- remote workspace 資料面（remote-data-source 決策 6、7） ---

/// connectionId → origin（registry 查找）。條目消失＝連線已被移除。
fn connection_origin(app: &tauri::AppHandle, connection_id: &str) -> Result<String, String> {
    let path = connections_path(app)?;
    connections::read_registry(&path)
        .iter()
        .find(|entry| entry.id == connection_id)
        .map(|entry| entry.origin.clone())
        .ok_or_else(|| "連線不存在——請重新設定 server 連線".to_string())
}

/// 資料面命令用的 RemoteWorkspace：每個寫入先問事件中樞這個分頁有沒有存取被拒
///（remote-resilience「存取被拒的狀態跟著分頁」）。兩個骨架都由這裡建立把手，
/// 所以每個資料面命令都帶著這道守門。
fn guarded_workspace(
    events: &std::sync::Arc<event_manager::EventManager>,
    origin: &str,
    connection_id: &str,
    project: &str,
    repo: &str,
    manager: &std::sync::Arc<remote::TokenManager>,
) -> remote::RemoteWorkspace {
    let (events, key) = (events.clone(), remote_locator_key(connection_id, project, repo));
    remote::RemoteWorkspace::at(origin, project, repo, manager).guarded_by(move || events.access_of(&key))
}

/// 資料面命令的共用骨架：解析 origin、取 TokenManager，於 blocking pool 以
/// 無狀態重建的 RemoteWorkspace 執行一擊。
async fn with_remote<T, F>(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    call: F,
) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&remote::RemoteWorkspace, &dyn speclink_remote::credentials::CredentialStore) -> Result<T, String>
        + Send
        + 'static,
{
    let origin = connection_origin(&app, &connection_id)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    let events = app
        .state::<std::sync::Arc<event_manager::EventManager>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = state.manager_for_connection(&connection_id, &origin);
        let workspace = guarded_workspace(&events, &origin, &connection_id, &project, &repo, &manager);
        call(&workspace, &*state.credentials)
    })
    .await
    .map_err(|e| format!("remote worker failed: {e}"))?
}

/// remote settings 專用骨架：錯誤保留 reason/status 的結構化形狀，供前端
/// 辨識 revision_conflict；其他資料面仍沿用既有單行 String 契約。
async fn with_remote_settings<T, F>(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    call: F,
) -> Result<T, remote::RemoteSettingsError>
where
    T: Send + 'static,
    F: FnOnce(
            &remote::RemoteWorkspace,
            &dyn speclink_remote::credentials::CredentialStore,
        ) -> Result<T, remote::RemoteSettingsError>
        + Send
        + 'static,
{
    let origin =
        connection_origin(&app, &connection_id).map_err(remote::RemoteSettingsError::command)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    let events = app
        .state::<std::sync::Arc<event_manager::EventManager>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = state.manager_for_connection(&connection_id, &origin);
        let workspace = guarded_workspace(&events, &origin, &connection_id, &project, &repo, &manager);
        call(&workspace, &*state.credentials)
    })
    .await
    .map_err(|error| {
        remote::RemoteSettingsError::command(format!("remote worker failed: {error}"))
    })?
}

/// 開啟 remote workspace（決策 6，fail-closed）：以 project[/repo] 識別
/// handshake，成功回 project/repo 顯示名與 capability 描述；失敗原樣回錯、
/// 不建立任何 runtime 狀態。
#[tauri::command]
async fn remote_open(
    app: tauri::AppHandle,
    connection_id: String,
    target: String,
) -> Result<Value, remote::RemoteOpenFailure> {
    let origin = connection_origin(&app, &connection_id)
        .map_err(remote::RemoteOpenFailure::unknown)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = state.manager_for_connection(&connection_id, &origin);
        let (workspace, info) = remote::open_workspace(&origin, &target, &manager, &*state.credentials)
            .map_err(remote::RemoteOpenFailure::from)?;
        state.streams.remember(
            &connection_id,
            &info.project_key,
            &info.repo_key,
            workspace.declared_stream().cloned(),
        );
        serde_json::to_value(&info)
            .map_err(|error| remote::RemoteOpenFailure::unknown(error.to_string()))
    })
    .await
    .map_err(|error| {
        remote::RemoteOpenFailure::unknown(format!("remote worker failed: {error}"))
    })?
}

/// remote Workflow 設定快照：`/config` 原文經 desktop-core 文字 seam，並帶
/// 與該原文同一 response 的 revision。
#[tauri::command]
async fn remote_read_settings(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
) -> Result<remote::RemoteSettingsSnapshot, remote::RemoteSettingsError> {
    with_remote_settings(app, connection_id, project, repo, |ws, credentials| {
        ws.read_settings(credentials)
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn remote_write_workflow_config(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    locale: Option<String>,
    spec_locale: Option<String>,
    tdd: bool,
    audit: bool,
    conversation: Option<String>,
    expected_revision: u64,
) -> Result<u64, remote::RemoteSettingsError> {
    let fields = speclink_desktop_core::settings::WorkflowPolicyFields {
        locale,
        spec_locale,
        tdd,
        audit,
        conversation,
        // 設定頁沒有 worktree 開關；實際寫入值由 desktop-core 從原檔回填。
        ..Default::default()
    };
    with_remote_settings(app, connection_id, project, repo, move |ws, credentials| {
        ws.write_workflow_fields(credentials, &fields, expected_revision)
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn remote_write_workflow_content(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    context: Option<String>,
    rules: Option<Vec<(String, Vec<String>)>>,
    review: Option<speclink_desktop_core::settings::ReviewConfig>,
    subagent_model: Option<speclink_desktop_core::settings::SubagentModelConfig>,
    expected_revision: u64,
) -> Result<u64, remote::RemoteSettingsError> {
    with_remote_settings(app, connection_id, project, repo, move |ws, credentials| {
        ws.write_workflow_content(
            credentials,
            &content_edit(context, &rules, &review, &subagent_model),
            expected_revision,
        )
    })
    .await
}

#[tauri::command]
async fn remote_write_workflow_schema(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    name: String,
    expected_revision: u64,
) -> Result<u64, remote::RemoteSettingsError> {
    with_remote_settings(app, connection_id, project, repo, move |ws, credentials| {
        ws.write_workflow_schema(credentials, &name, expected_revision)
    })
    .await
}

/// `checkout_root` 是這個 remote 專案綁定的本機工作副本（沒有就不帶）：有的話，已蓋章
/// 變更的「其後有變動」另以 checkout 裡的檔案判定。
#[tauri::command]
async fn remote_list_changes(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    checkout_root: Option<PathBuf>,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let changes = ws.list_changes(credentials, checkout_root.as_deref()).map_err(|e| e.message)?;
        serde_json::to_value(&changes).map_err(|e| e.to_string())
    })
    .await
}

/// chooser 的 identity-scoped `/scopes` 清單；選定 repo 前不建立 remote session。
#[tauri::command]
async fn remote_scopes(app: tauri::AppHandle, connection_id: String) -> Result<Value, String> {
    let origin = connection_origin(&app, &connection_id)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = state.manager_for_connection(&connection_id, &origin);
        let scopes = remote::list_scopes(&origin, &manager, &*state.credentials)
            .map_err(|error| error.message)?;
        serde_json::to_value(scopes).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Local-to-remote migration: import first, then retain a dated local backup
/// and write the checkout marker before returning the conversion result.
#[tauri::command]
async fn migrate_workspace(
    app: tauri::AppHandle,
    connection_id: String,
    root: PathBuf,
    project: String,
    repo: String,
) -> Result<Value, String> {
    let origin = connection_origin(&app, &connection_id)?;
    let state = app
        .state::<std::sync::Arc<ConnectionsState>>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let manager = state.manager_for_connection(&connection_id, &origin);
        let result = remote::migrate_workspace(
            &root,
            &origin,
            &project,
            &repo,
            &manager,
            &*state.credentials,
        )?;
        serde_json::to_value(result).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("migration worker failed: {error}"))?
}

/// Resolve local/remote coexistence in favor of server truth. The UI performs
/// a read-only handshake first; this command only retains local openspec/ as a
/// dated backup and never sends an import request.
#[tauri::command]
async fn adopt_remote_workspace(root: PathBuf) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let result = remote::adopt_remote_workspace(&root)?;
        serde_json::to_value(result).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("remote adoption worker failed: {error}"))?
}

#[tauri::command]
async fn remote_list_specs(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, |ws, credentials| {
        let specs = ws.list_specs(credentials).map_err(|e| e.message)?;
        serde_json::to_value(&specs).map_err(|e| e.to_string())
    })
    .await
}

/// remote 專案的技能檔探測（remote-skill-delivery D6）：基準是 Server 提供的技能。
/// Server 沒有提供技能時回 null；連不上時為 Err——兩者前端都不提示。
#[tauri::command]
async fn probe_remote_assets(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    checkout: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let probe = ws.probe_assets(credentials, std::path::Path::new(&checkout)).map_err(|e| e.message)?;
        Ok(probe.unwrap_or(Value::Null))
    })
    .await
}

/// remote 專案的技能檔更新：向 Server 取得全文，再寫進 checkout。和本機的更新相同，
/// 寫入期間暫停檔案監看；向 Server 取得的那一段不暫停——等網路的時間裡，其他分頁的監看
/// 照常運作。
#[tauri::command]
async fn update_remote_assets(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    checkout: String,
) -> Result<Value, String> {
    let handle = app.clone();
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let checkout = std::path::Path::new(&checkout);
        let served = ws.skills_to_install(credentials, checkout).map_err(|e| e.message)?;
        let install = || served.install(checkout).map_err(|e| e.message);
        match handle.try_state::<WatcherState>() {
            Some(state) => state.while_paused(state.next_ticket(), install),
            None => install(),
        }
    })
    .await
}

#[tauri::command]
async fn remote_list_archived(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, |ws, credentials| {
        let archived = ws.list_archived(credentials).map_err(|e| e.message)?;
        serde_json::to_value(&archived).map_err(|e| e.to_string())
    })
    .await
}

/// 正式規格內文：404 與本地語意一致回 null。
#[tauri::command]
async fn remote_spec_document(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    capability: String,
) -> Result<Option<String>, String> {
    with_remote(
        app,
        connection_id,
        project,
        repo,
        move |ws, credentials| match ws.spec_document(credentials, &capability) {
            Ok(document) => Ok(Some(document.content)),
            Err(error) if error.status == Some(404) => Ok(None),
            Err(error) => Err(error.message),
        },
    )
    .await
}

#[tauri::command]
async fn remote_search_workspace(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    query: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let search = ws
            .search_workspace(credentials, &query)
            .map_err(|e| e.message)?;
        serde_json::to_value(&search).map_err(|e| e.to_string())
    })
    .await
}

/// 封存 artifact 內文：404 與本地語意一致回 null。
#[tauri::command]
async fn remote_archived_document(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    dated_name: String,
    artifact: String,
) -> Result<Option<String>, String> {
    with_remote(
        app,
        connection_id,
        project,
        repo,
        move |ws, credentials| match ws.archived_document(credentials, &dated_name, &artifact) {
            Ok(document) => Ok(Some(document.content)),
            Err(error) if error.status == Some(404) => Ok(None),
            Err(error) => Err(error.message),
        },
    )
    .await
}

#[tauri::command]
async fn remote_archived_capabilities(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    dated_name: String,
) -> Result<Vec<String>, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.archived_capabilities(credentials, &dated_name)
            .map_err(|error| error.message)
    })
    .await
}

#[tauri::command]
async fn remote_status(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let status = ws
            .change_status(credentials, &change)
            .map_err(|e| e.message)?;
        serde_json::to_value(&status).map_err(|e| e.to_string())
    })
    .await
}

/// artifact 內文：404（change 或 artifact 不存在）與本地語意一致回 null。
#[tauri::command]
async fn remote_document(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    artifact: String,
) -> Result<Option<String>, String> {
    with_remote(
        app,
        connection_id,
        project,
        repo,
        move |ws, credentials| match ws.document(credentials, &change, &artifact) {
            Ok(doc) => Ok(Some(doc.content)),
            Err(e) if e.status == Some(404) => Ok(None),
            Err(e) => Err(e.message),
        },
    )
    .await
}

/// 遠端活工單：`GET /changes/{name}/{station}` 已是結構化 rounds，經
/// `remote::station_ticket_payload` 交給與本機同一個組裝函式；404 與本地語意一致回
/// null，不認得的 rules baseline 同樣 null。未知站別不拼 URL，直接 null。
#[tauri::command]
async fn remote_station_ticket(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    station: String,
) -> Result<Option<Value>, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let Some(st) = speclink_desktop_core::query::station_by_noun(&station) else {
            return Ok(None);
        };
        ws.station_ticket(credentials, &change, st.noun)
            .map(|ticket| ticket.and_then(remote::station_ticket_payload))
            .map_err(|error| error.message)
    })
    .await
}

/// 遠端封存工單：封存文件端點只給原文，取回後交引擎解析（desktop core 的
/// `ticket_json_from_text`）；404 回 null，格式壞掉同樣 null。
#[tauri::command]
async fn remote_archived_station_ticket(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    dated_name: String,
    station: String,
) -> Result<Option<Value>, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let Some(st) = speclink_desktop_core::query::station_by_noun(&station) else {
            return Ok(None);
        };
        match ws.archived_document(credentials, &dated_name, st.doc) {
            Ok(document) => Ok(speclink_desktop_core::query::ticket_json_from_text(
                st.noun,
                &document.content,
            )),
            Err(error) if error.status == Some(404) => Ok(None),
            Err(error) => Err(error.message),
        }
    })
    .await
}

#[tauri::command]
async fn remote_set_task_done(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    task: String,
    done: bool,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.set_task_done(credentials, &change, &task, done)
            .map_err(|e| e.message)
    })
    .await
}

/// 組合類批次寫回（決策 1 (b)）：中途失敗中止並回報已完成筆數。
#[tauri::command]
async fn remote_set_all_tasks(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    done: bool,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.set_all_tasks(credentials, &change, done)
            .map(|_| ())
            .map_err(|failure| {
                format!(
                    "批次寫回中止（已完成 {} 筆）：{}",
                    failure.completed, failure.error.message
                )
            })
    })
    .await
}

/// 兩個 carry 旗標是封存對話框「照樣帶走」的選擇；一般封存不帶（讀作 false）。
#[tauri::command]
async fn remote_archive(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    carry_review: Option<bool>,
    carry_verify: Option<bool>,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let archived = ws
            .archive(credentials, &change, carry_review.unwrap_or(false), carry_verify.unwrap_or(false))
            .map_err(|e| e.message)?;
        serde_json::to_value(&archived).map_err(|e| e.to_string())
    })
    .await
}

/// 封存對話框的「放棄審查／放棄驗證」：刪掉 remote 變更該站的工單。未知站別不拼 URL。
#[tauri::command]
async fn remote_discard_station(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    station: String,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let Some(st) = speclink_desktop_core::query::station_by_noun(&station) else {
            return Err(format!("unknown station: {station}"));
        };
        ws.discard_station(credentials, &change, st.noun).map_err(|e| e.message)
    })
    .await
}

#[tauri::command]
async fn remote_validate(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let result = ws.validate(credentials, &change).map_err(|e| e.message)?;
        serde_json::to_value(&result).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn remote_analyze(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let report = ws.analyze(credentials, &change).map_err(|e| e.message)?;
        serde_json::to_value(&report).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn remote_revert_change_to_proposed(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.revert_change_to_proposed(credentials, &change).map_err(|e| match e.evidence {
            // 409 守門證據 → 與本地 bridge 同一轉譯(前端對話框單一消費形狀)。
            Some(ev) => speclink_desktop_core::manage::revert_blocked_error(
                ev.checked_tasks,
                &ev.touched_files,
            ),
            None => e.message,
        })
    })
    .await
}

/// 認領一個 change（RemoteOnly）。已被他人持有時 server 回 409 refused，訊息
/// 帶持有人與建議動作——原樣交前端，沿既有失敗呈現路徑。
#[tauri::command]
async fn remote_claim(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.claim(credentials, &change).map(|_| ()).map_err(|e| e.message)
    })
    .await
}

/// 前置的新增與移除（add-change-plan-remote D7）：單行委派；守門失敗的 409
/// 訊息是 server 轉發的引擎原文，原樣交前端成單行錯誤。
#[tauri::command]
async fn remote_set_change_depends(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    on: Vec<String>,
    remove: bool,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.set_depends(credentials, &change, &on, remove).map_err(|e| e.message)
    })
    .await
}

#[tauri::command]
async fn remote_delete_change(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    force: bool,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.delete_change(credentials, &change, force)
            .map_err(|e| e.message)
    })
    .await
}

#[tauri::command]
async fn remote_move_task(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    change: String,
    from: usize,
    to: usize,
    before: Option<bool>,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.move_task(credentials, &change, from, to, before)
            .map_err(|e| e.message)
    })
    .await
}

/// 看板拖排直達（remote-board-order 決策 5）：鄰居定址與本地 reorder_card
/// 同形；順序寫入 scope 的 board resource，不觸碰卡片 meta。
#[tauri::command]
async fn remote_reorder_card(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    kind: String,
    id: String,
    prev_id: Option<String>,
    next_id: Option<String>,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.reorder_card(
            credentials,
            &kind,
            &id,
            prev_id.as_deref(),
            next_id.as_deref(),
        )
        .map_err(|e| e.message)
    })
    .await
}

#[tauri::command]
async fn remote_list_discussions(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, |ws, credentials| {
        let lists = ws.list_discussions(credentials).map_err(|e| e.message)?;
        serde_json::to_value(&lists).map_err(|e| e.to_string())
    })
    .await
}

/// 討論記錄全文與其刀（`{ content, cuts }`）：404 與本地語意一致回 null。
#[tauri::command]
async fn remote_discussion_document(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    slug: String,
) -> Result<Option<remote::RemoteDiscussionDocument>, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.discussion_document(credentials, &slug).map_err(|e| e.message)
    })
    .await
}

#[tauri::command]
async fn remote_promote_discussion(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    slug: String,
    name: Option<String>,
) -> Result<Value, String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        let promoted = ws
            .promote_discussion(credentials, &slug, name.as_deref())
            .map_err(|e| e.message)?;
        serde_json::to_value(&promoted).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn remote_archive_discussion(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
    slug: String,
) -> Result<(), String> {
    with_remote(app, connection_id, project, repo, move |ws, credentials| {
        ws.archive_discussion(credentials, &slug)
            .map(|_| ())
            .map_err(|e| e.message)
    })
    .await
}

/// remote 事件訂閱的生產退避序列（決策 5：指數退避、封頂 30s）。
const REMOTE_BACKOFF: [std::time::Duration; 6] = [
    std::time::Duration::from_millis(500),
    std::time::Duration::from_secs(1),
    std::time::Duration::from_secs(2),
    std::time::Duration::from_secs(5),
    std::time::Duration::from_secs(10),
    std::time::Duration::from_secs(30),
];

/// remote session 的 locator key（與 TS session.ts 的 locatorKey 同構）。
fn remote_locator_key(connection_id: &str, project: &str, repo: &str) -> String {
    format!("remote:{connection_id}/{project}/{repo}")
}

/// 註冊 remote 分頁的事件訂閱（決策 3）：同 connection 同 scope 的 sessions
/// 共用單一 SSE 流；invalidate 即 emit remote-workspace-changed（payload＝
/// locator key），前端據此經 Query 重讀。
/// connectionId → origin 的查找要讀 connections.json，故整段走 spawn_blocking。
#[tauri::command]
async fn remote_watch(
    app: tauri::AppHandle,
    connection_id: String,
    project: String,
    repo: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let events = app
            .state::<std::sync::Arc<event_manager::EventManager>>()
            .inner()
            .clone();
        let key = remote_locator_key(&connection_id, &project, &repo);
        // 註冊前的失敗要入帳（register_failed）：前端 unmount 照樣退訂，
        // 沒入帳的失敗會讓那筆退訂毒害同 key 的下一次訂閱。
        let origin = match connection_origin(&app, &connection_id) {
            Ok(origin) => origin,
            Err(e) => {
                events.register_failed(&key);
                return Err(e);
            }
        };
        let state = app
            .state::<std::sync::Arc<ConnectionsState>>()
            .inner()
            .clone();
        let base = format!("{origin}/api/speclink/v1/projects/{project}");
        let manager = state.manager_for_connection(&connection_id, &origin);
        let sub_state = state.clone();
        let sub_manager = manager.clone();
        let sub_repo = repo.clone();
        let etag_repo = repo;
        events.register(
            &key,
            // 握手宣告的串流（remote_open 記下的）；沒有就不發請求，事件管理器照既有
            // 路徑只輪詢、不呈現錯誤（D4）。
            move |last| {
                remote::subscribe_declared(
                    &sub_state.streams,
                    &connection_id,
                    &project,
                    &sub_repo,
                    &sub_manager,
                    &*sub_state.credentials,
                    last,
                )
            },
            move || {
                manager.execute(&*state.credentials, |token| {
                    speclink_remote::events::sync_state(&base, token, Some(&etag_repo))
                })
            },
            REMOTE_BACKOFF.to_vec(),
        );
        Ok(())
    })
    .await
    .map_err(|e| format!("remote_watch worker failed: {e}"))?
}

/// 退出 remote 分頁的事件訂閱：最後一個 session 退出即收束該流。
#[tauri::command]
fn remote_unwatch(app: tauri::AppHandle, connection_id: String, project: String, repo: String) {
    let events = app.state::<std::sync::Arc<event_manager::EventManager>>();
    events.unregister(&remote_locator_key(&connection_id, &project, &repo));
}

/// 連線檢查失敗後的重試間隔：加上第一次最多送 3 次，等於離線閾值——Server 停著時
/// 約 3 秒內轉 offline。
const CONNECTION_CHECK_RETRY_DELAYS: [std::time::Duration; 2] =
    [std::time::Duration::from_secs(1), std::time::Duration::from_secs(2)];
// 間隔個數綁定離線閾值：閾值一改，這裡編譯失敗，不會悄悄少送或多送。
const _: () = assert!(CONNECTION_CHECK_RETRY_DELAYS.len() + 1 == remote::DEFAULT_FAILURE_THRESHOLD);

/// 背景遠端分頁的連線檢查（remote-resilience「背景遠端分頁的連線定期檢查」）：何時檢查由
/// 前端決定；這裡只對這條 connection 送身分查詢，結果經 TokenManager 的既有判定改寫狀態、
/// 以 `remote-connection-state` 廣播，並回傳檢查後的目前狀態（狀態沒變時沒有事件，前端
/// 靠回傳值補回）。不讀專案資料、不建立 session、不 handshake。
#[tauri::command]
async fn remote_check_connection(
    app: tauri::AppHandle,
    connection_id: String,
) -> Result<remote::ConnectionStateEvent, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let origin = connection_origin(&app, &connection_id)?;
        let state = app
            .state::<std::sync::Arc<ConnectionsState>>()
            .inner()
            .clone();
        let manager = state.manager_for_connection(&connection_id, &origin);
        manager.check_connection(
            &*state.credentials,
            |token| speclink_remote::device::identity(&origin, token),
            &CONNECTION_CHECK_RETRY_DELAYS,
        );
        Ok(manager.current_state(&connection_id))
    })
    .await
    .map_err(|e| format!("remote worker failed: {e}"))?
}

/// 系統匣面板 toggle（tray-status-menu「面板樣式」）：委派 panel 模組（Linux 恆回 Err，
/// 系統匣樣式恆為原生選單、不可達，此為守門）。macOS 維持同步——NSPanel 操作須在主執行緒。
#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn toggle_tray_panel(app: tauri::AppHandle) -> Result<(), String> {
    panel::toggle(&app)
}

/// Windows 版必須 async：首次開啟會建立面板視窗，在同步 command 內建立視窗 Windows 會因
/// WebView2 死結（Tauri `WebviewWindowBuilder::new` 的 Known issues；tray-panel-windows design D6）。
#[cfg(target_os = "windows")]
#[tauri::command]
async fn toggle_tray_panel(app: tauri::AppHandle) -> Result<(), String> {
    panel::toggle(&app)
}

/// 面板交接主視窗前先收合（tray-status-menu「面板交接主視窗後滑鼠互動完整」）：
/// 委派 panel 模組的冪等 hide（Linux 無面板，無事）——喚起主視窗的前端路徑在各平台共用，
/// 此命令不得成為阻斷點。不會失敗，故無回傳值。
#[tauri::command]
fn hide_tray_panel(app: tauri::AppHandle) {
    panel::hide(&app);
}

/// 結束 app（tray-status-menu「開啟視窗與結束動作」）：webview 無法自行結束
/// 行程的能力橋接——面板動作區「結束」經此命令結束整個 app。
#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // speclink 網址（desktop-deep-link）：Windows、Linux 再次啟動（含作業系統帶網址啟動）時交給
    // 執行中的 app——外掛的 deep-link 功能先把網址轉成前端 onOpenUrl 事件，callback 再把主視窗
    // 帶到前景。外掛要求排在所有外掛之前。macOS 由系統確保單一實例，網址走 RunEvent::Opened。
    // 喚起步驟與前端 tray.ts 的 openMainWindow 相同（先收合面板）；不帶網址的再次啟動不會經過前端，
    // 所以這裡要自己做一次。
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
        panel::hide(app);
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.unminimize();
            let _ = main.show();
            let _ = main.set_focus();
        }
    }));
    let builder = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    // macOS 面板相依：positioner 供 tray 相對定位、nspanel 供不搶焦點的 NSPanel 容器。
    // Windows 面板由 panel 模組依圖示位置自行定位（tray-panel-windows design D3），不需外掛。
    #[cfg(target_os = "macos")]
    let builder = builder
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_nspanel::init());
    builder
        .setup(|app| {
            // 監看槽位（決策 5）：啟動僅註冊空槽——前端還原分頁後以
            // watch_workspace 顯式掛上活躍專案（監看與資料載入同由前端
            // session 驅動；建立失敗僅記錄，app 照常、只失去自動刷新）。
            app.manage(WatcherState {
                tickets: std::sync::atomic::AtomicU64::new(0),
                slot: std::sync::Mutex::new(watch::WatchSlot::new()),
            });
            // 連線層：credential 生產出入口＝OS Keychain；access token 記憶體持有。
            let state_emitter = app.handle().clone();
            app.manage(std::sync::Arc::new(ConnectionsState {
                credentials: Box::new(speclink_remote::credentials::KeyringCredentialStore),
                managers: std::sync::Mutex::new(std::collections::HashMap::new()),
                state_observer: std::sync::Arc::new(move |event| {
                    let _ = state_emitter.emit(remote::REMOTE_CONNECTION_STATE_EVENT, event);
                }),
                logins: connections::LoginCancels::default(),
                streams: remote::DeclaredStreams::default(),
            }));
            // remote 事件中樞：invalidate → remote-workspace-changed（payload＝
            // locator key），前端 session 據此過濾重讀。分頁進入與解除「存取被拒」
            // → remote-access-state；寫入命令另外直接問中樞（guarded_workspace）。
            let emitter = app.handle().clone();
            let access_emitter = app.handle().clone();
            app.manage(std::sync::Arc::new(event_manager::EventManager::with_access_observer(
                move |key: String| {
                    let _ = emitter.emit("remote-workspace-changed", key);
                },
                move |notice: event_manager::AccessNotice| {
                    let _ = access_emitter.emit(remote::REMOTE_ACCESS_STATE_EVENT, notice);
                },
            )));
            // 觸控板滑動返回的手指按下／離開訊號（desktop-swipe-back-finger-lift）：只在 macOS 提供。
            #[cfg(target_os = "macos")]
            trackpad_gesture::install(app.handle());
            // Linux 的 AppImage 不經安裝程式，執行期補登 speclink 網址格式（desktop-deep-link）；
            // 失敗只記錄，app 照常、只是網址開不了。
            #[cfg(target_os = "linux")]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                if let Err(e) = app.deep_link().register_all() {
                    eprintln!("speclink-desktop: speclink:// scheme registration failed: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            cli_install_probe,
            cli_deploy,
            cli_zprofile_append,
            list_changes,
            list_specs,
            status,
            document,
            spec_document,
            list_manual_pages,
            get_manual_page,
            search_workspace,
            change_capabilities,
            change_meta,
            delete_change,
            revert_change_to_proposed,
            set_task_done,
            set_all_tasks,
            move_task,
            reorder_card,
            set_change_depends,
            depends_candidates,
            validate,
            analyze,
            archive,
            archive_carry,
            discard_verify,
            discard_review,
            archived_changes,
            archived_document,
            archived_capabilities,
            station_ticket,
            archived_station_ticket,
            list_discussions,
            discussion_document,
            promote_discussion,
            archive_discussion,
            open_project,
            init_project,
            adopt_project,
            startup_dir,
            project_stats,
            probe_assets,
            update_assets,
            probe_remote_assets,
            update_remote_assets,
            watch_workspace,
            watch_checkout_skills,
            read_settings,
            write_app_tools,
            write_workflow_config,
            write_workflow_content,
            read_schemas,
            write_workflow_schema,
            fork_schema,
            init_schema,
            reveal_in_folder,
            open_path,
            document_location,
            discussion_location,
            spec_location,
            manual_location,
            archived_document_location,
            fs_actions::open_in_terminal,
            fs_actions::open_in_editor,
            delete_schema,
            connection_list,
            connection_add,
            inspect_checkout,
            bind_checkout,
            connection_remove,
            connection_login_start,
            connection_login_cancel,
            pat_login,
            connection_state,
            connection_logout,
            remote_open,
            remote_read_settings,
            remote_write_workflow_config,
            remote_write_workflow_content,
            remote_write_workflow_schema,
            remote_scopes,
            migrate_workspace,
            adopt_remote_workspace,
            remote_list_changes,
            remote_list_specs,
            remote_list_archived,
            remote_spec_document,
            remote_search_workspace,
            remote_archived_document,
            remote_archived_capabilities,
            remote_status,
            remote_document,
            remote_station_ticket,
            remote_archived_station_ticket,
            remote_set_task_done,
            remote_set_all_tasks,
            remote_archive,
            remote_discard_station,
            remote_validate,
            remote_analyze,
            remote_claim,
            remote_set_change_depends,
            remote_delete_change,
            remote_revert_change_to_proposed,
            remote_move_task,
            remote_reorder_card,
            remote_list_discussions,
            remote_discussion_document,
            remote_promote_discussion,
            remote_archive_discussion,
            remote_watch,
            remote_unwatch,
            remote_check_connection,
            toggle_tray_panel,
            hide_tray_panel,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running Speclink desktop app");
}
