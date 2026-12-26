//! Speclink Herd 的 Tauri 殼：只接線，判斷都在 `speclink-herd-core`。

mod alerts;
mod quit;

use std::path::PathBuf;

use serde_json::Value;
use speclink_herd_core::agents::{AgentKind, Finder, Search};
use speclink_herd_core::board::Board;
use speclink_herd_core::checks::ManualChecks;
use speclink_herd_core::close::{Closed, Closing};
use speclink_herd_core::detail::{Analysis, DiscussionDocument, Document, DocumentLocation};
use speclink_herd_core::enable::Speclink;
use speclink_herd_core::flockbell::OfferedStep;
use speclink_herd_core::guide::files::{Applied, Guide, Status};
use speclink_herd_core::guide::{Line, EDITION};
use speclink_herd_core::launch::{url_of, AgentList, Start, StartError};
use speclink_herd_core::lead_skill::{self, FileDiff, LeadSkill};
use speclink_herd_core::link::{Interrupted, SendError};
use speclink_herd_core::models::{ModelChoice, ModelList};
use speclink_herd_core::project_settings::{Content, ProjectSettings, SchemaEntry, WorkflowPolicyFields};
use speclink_herd_core::projects::{Added, Removed};
use speclink_herd_core::search::Listing;
use speclink_herd_core::settings::{NotifyKind, SettingsFile, StartIn, View};
use speclink_herd_core::skills::Skills;
use speclink_herd_core::stream::{Display, Event, Request, Size};
use speclink_herd_core::updates::{self, Timing, Updates};
use speclink_herd_core::work::{StepWork, WorkError};
use speclink_herd_core::{web_address, CardLines, Config, Herd, State as HerdState};
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, IpcResponse};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, RunEvent, State, WebviewWindow, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// 讀 socket、讀檔與選擇器都會等待，一律在背景執行緒做，不佔住視窗。
async fn background<T, E>(work: impl FnOnce() -> Result<T, E> + Send + 'static) -> Result<T, E>
where
    T: Send + 'static,
    E: From<String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn herd_state(herd: State<'_, Herd>) -> Result<HerdState, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.state())).await
}

#[tauri::command]
async fn add_project(herd: State<'_, Herd>, path: PathBuf) -> Result<Added, String> {
    let herd = herd.inner().clone();
    background(move || herd.add_project(&path)).await
}

#[tauri::command]
async fn remove_project(herd: State<'_, Herd>, path: PathBuf) -> Result<Removed, String> {
    let herd = herd.inner().clone();
    background(move || herd.remove_project(&path)).await
}

#[tauri::command]
async fn restore_project(herd: State<'_, Herd>, path: PathBuf, index: usize) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.restore_project(&path, index)).await
}

#[tauri::command]
async fn start_core(herd: State<'_, Herd>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.start_core()).await
}

#[tauri::command]
async fn list_agents(herd: State<'_, Herd>, recheck: bool) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.agents(recheck))).await
}

#[tauri::command]
async fn set_default_agent(herd: State<'_, Herd>, agent: String) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || herd.set_default_agent(&agent)).await
}

#[tauri::command]
async fn set_agent_hidden(herd: State<'_, Herd>, agent: AgentKind, hidden: bool) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || herd.set_agent_hidden(agent, hidden)).await
}

#[tauri::command]
async fn add_custom_agent(herd: State<'_, Herd>, name: String, command: String) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || herd.add_custom_agent(&name, &command)).await
}

#[tauri::command]
async fn remove_custom_agent(herd: State<'_, Herd>, agent: String) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || herd.remove_custom_agent(&agent)).await
}

/// 執行那種 agent 來取得清單，可能要等上幾秒。
#[tauri::command]
async fn list_models(herd: State<'_, Herd>, agent: AgentKind) -> Result<ModelList, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.models(agent))).await
}

#[tauri::command]
async fn set_agent_model(
    herd: State<'_, Herd>,
    agent: AgentKind,
    model: Option<String>,
    effort: Option<String>,
) -> Result<AgentList, String> {
    let herd = herd.inner().clone();
    background(move || herd.set_agent_model(agent, ModelChoice { model, effort })).await
}

#[tauri::command]
async fn start_agent(herd: State<'_, Herd>, start: Start) -> Result<String, StartError> {
    let herd = herd.inner().clone();
    background(move || herd.start(&start)).await
}

#[tauri::command]
async fn failed_to_start(herd: State<'_, Herd>, address: String) -> Result<bool, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.failed_to_start(&address))).await
}

#[tauri::command]
async fn close_agents(herd: State<'_, Herd>, terminals: Vec<Closing>, confirmed: bool) -> Result<Vec<Closed>, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.close(&terminals, confirmed))).await
}

#[tauri::command]
async fn reopen_agent(herd: State<'_, Herd>, project: PathBuf, display: Display) -> Result<String, StartError> {
    let herd = herd.inner().clone();
    background(move || herd.reopen(&project, &display)).await
}

#[tauri::command]
async fn send_text(herd: State<'_, Herd>, address: String, text: String) -> Result<(), SendError> {
    let herd = herd.inner().clone();
    background(move || herd.send(&address, &text)).await
}

/// 送出後才換標籤；沒有送出，或沒有 `work` 時標籤不變。
#[tauri::command]
async fn send_work(
    herd: State<'_, Herd>,
    project: PathBuf,
    address: String,
    text: String,
    work: Option<StepWork>,
) -> Result<(), WorkError> {
    let herd = herd.inner().clone();
    background(move || herd.send_work(&project, &address, &text, work.as_ref())).await
}

/// 這種 agent 在這個專案能用的技能。
#[tauri::command]
async fn read_skills(herd: State<'_, Herd>, project: PathBuf, agent: AgentKind) -> Result<Skills, String> {
    let herd = herd.inner().clone();
    background(move || herd.skills(&project, agent)).await
}

/// 這個專案的卡片上現在的下一步，flockbell 也會顯示。
#[tauri::command]
fn offer_steps(herd: State<'_, Herd>, project: PathBuf, steps: Vec<OfferedStep>) {
    herd.offer_steps(&project, steps);
}

#[tauri::command]
async fn read_cards(herd: State<'_, Herd>, addresses: Vec<String>) -> Result<Vec<CardLines>, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.cards(&addresses))).await
}

#[tauri::command]
async fn project_speclink(herd: State<'_, Herd>, project: PathBuf) -> Result<Speclink, String> {
    let herd = herd.inner().clone();
    background(move || herd.speclink(&project)).await
}

#[tauri::command]
async fn speclink_command(herd: State<'_, Herd>, recheck: bool) -> Result<bool, String> {
    let herd = herd.inner().clone();
    background(move || Ok(herd.has_speclink(recheck))).await
}

#[tauri::command]
async fn enable_speclink(herd: State<'_, Herd>, project: PathBuf, tools: Vec<String>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.enable_speclink(&project, &tools)).await
}

#[tauri::command]
async fn speclink_later(herd: State<'_, Herd>, project: PathBuf) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.speclink_later(&project)).await
}

#[tauri::command]
async fn read_board(herd: State<'_, Herd>, project: PathBuf) -> Result<Board, String> {
    let herd = herd.inner().clone();
    background(move || herd.board(&project)).await
}

/// 監看主區正在顯示的專案，檔案改變時以 `project-changed` 送出它的路徑；null 時停止。
/// 掛不起來只寫記錄：看板照樣能用，只是不會自己更新。
#[tauri::command]
async fn watch_board(app: AppHandle, herd: State<'_, Herd>, project: Option<PathBuf>) -> Result<(), String> {
    let herd = herd.inner().clone();
    let ticket = herd.watch_ticket();
    background(move || {
        let changed = project.clone();
        let watched = herd.watch_board(ticket, project.as_deref(), move || {
            let _ = app.emit("project-changed", &changed);
        });
        if let Err(error) = watched {
            eprintln!("speclink-herd: 沒有監看專案的檔案：{error}");
        }
        Ok(())
    })
    .await
}

#[tauri::command]
async fn search_board(herd: State<'_, Herd>, project: PathBuf, query: String) -> Result<Value, String> {
    let herd = herd.inner().clone();
    background(move || herd.search_board(&project, &query)).await
}

#[tauri::command]
async fn cut_waits(
    herd: State<'_, Herd>,
    project: PathBuf,
    discussion: String,
    cut: String,
) -> Result<Option<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.cut_waits(&project, &discussion, &cut)).await
}

#[tauri::command]
async fn reorder_card(
    herd: State<'_, Herd>,
    project: PathBuf,
    kind: String,
    id: String,
    prev: Option<String>,
    next: Option<String>,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.reorder_card(&project, &kind, &id, prev.as_deref(), next.as_deref())).await
}

#[tauri::command]
async fn revert_change(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.revert_change(&project, &change)).await
}

#[tauri::command]
async fn set_work_change(herd: State<'_, Herd>, address: String, change: Option<String>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.set_work_change(&address, change.as_deref())).await
}

#[tauri::command]
async fn read_project_settings(herd: State<'_, Herd>, project: PathBuf) -> Result<ProjectSettings, String> {
    let herd = herd.inner().clone();
    background(move || herd.project_settings(&project)).await
}

#[tauri::command]
async fn read_schemas(herd: State<'_, Herd>, project: PathBuf) -> Result<Vec<SchemaEntry>, String> {
    let herd = herd.inner().clone();
    background(move || herd.schemas(&project)).await
}

#[tauri::command]
async fn write_workflow_fields(
    herd: State<'_, Herd>,
    project: PathBuf,
    fields: WorkflowPolicyFields,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.write_workflow_fields(&project, &fields)).await
}

#[tauri::command]
async fn write_workflow_content(herd: State<'_, Herd>, project: PathBuf, content: Content) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.write_workflow_content(&project, &content)).await
}

#[tauri::command]
async fn write_tools(herd: State<'_, Herd>, project: PathBuf, tools: Vec<String>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.write_tools(&project, &tools)).await
}

#[tauri::command]
async fn write_schema(herd: State<'_, Herd>, project: PathBuf, name: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.write_schema(&project, &name)).await
}

#[tauri::command]
async fn fork_schema(herd: State<'_, Herd>, project: PathBuf, source: String) -> Result<String, String> {
    let herd = herd.inner().clone();
    background(move || herd.fork_schema(&project, &source)).await
}

#[tauri::command]
async fn create_schema(herd: State<'_, Herd>, project: PathBuf, name: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.create_schema(&project, &name)).await
}

#[tauri::command]
async fn delete_schema(herd: State<'_, Herd>, project: PathBuf, name: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.delete_schema(&project, &name)).await
}

#[tauri::command]
async fn reveal_schema(app: AppHandle, herd: State<'_, Herd>, project: PathBuf, path: PathBuf) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || {
        let folder = herd.schema_folder(&project, &path)?;
        app.opener().reveal_item_in_dir(folder).map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
async fn change_document(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    artifact: String,
) -> Result<Option<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.change_document(&project, &change, &artifact)).await
}

#[tauri::command]
async fn change_capabilities(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<Vec<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.change_capabilities(&project, &change)).await
}

#[tauri::command]
async fn change_meta(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<Option<Value>, String> {
    let herd = herd.inner().clone();
    background(move || herd.change_meta(&project, &change)).await
}

#[tauri::command]
async fn station_ticket(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    station: String,
) -> Result<Option<Value>, String> {
    let herd = herd.inner().clone();
    background(move || herd.station_ticket(&project, &change, &station)).await
}

#[tauri::command]
async fn analyze_change(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<Analysis, String> {
    let herd = herd.inner().clone();
    background(move || herd.analyze_change(&project, &change)).await
}

#[tauri::command]
async fn depends_candidates(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<Vec<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.depends_candidates(&project, &change)).await
}

#[tauri::command]
async fn discussion_document(
    herd: State<'_, Herd>,
    project: PathBuf,
    slug: String,
) -> Result<Option<DiscussionDocument>, String> {
    let herd = herd.inner().clone();
    background(move || herd.discussion_document(&project, &slug)).await
}

#[tauri::command]
async fn set_task_done(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    task: String,
    done: bool,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.set_task_done(&project, &change, &task, done)).await
}

/// 各個變更的手動任務，與今天在這裡通過的。
#[tauri::command]
async fn read_manual_checks(herd: State<'_, Herd>, project: PathBuf) -> Result<ManualChecks, String> {
    let herd = herd.inner().clone();
    background(move || herd.read_manual_checks(&project)).await
}

/// `passed` 是 false 時取消。
#[tauri::command]
async fn pass_check(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    task: String,
    passed: bool,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.pass_check(&project, &change, &task, passed)).await
}

#[tauri::command]
async fn set_all_tasks(herd: State<'_, Herd>, project: PathBuf, change: String, done: bool) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.set_all_tasks(&project, &change, done)).await
}

#[tauri::command]
async fn move_task(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    from: usize,
    to: usize,
    before: Option<bool>,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.move_task(&project, &change, from, to, before)).await
}

#[tauri::command]
async fn set_change_depends(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    on: Vec<String>,
    remove: bool,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.set_change_depends(&project, &change, &on, remove)).await
}

#[tauri::command]
async fn delete_change(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.delete_change(&project, &change)).await
}

#[tauri::command]
async fn list_specs(herd: State<'_, Herd>, project: PathBuf) -> Result<Value, String> {
    let herd = herd.inner().clone();
    background(move || herd.list_specs(&project)).await
}

#[tauri::command]
async fn spec_document(herd: State<'_, Herd>, project: PathBuf, name: String) -> Result<Option<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.spec_document(&project, &name)).await
}

#[tauri::command]
async fn list_manual_pages(herd: State<'_, Herd>, project: PathBuf) -> Result<Value, String> {
    let herd = herd.inner().clone();
    background(move || herd.list_manual_pages(&project)).await
}

#[tauri::command]
async fn manual_page(herd: State<'_, Herd>, project: PathBuf, slug: String) -> Result<Option<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.manual_page(&project, &slug)).await
}

#[tauri::command]
async fn archived_document(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    artifact: String,
) -> Result<Option<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.archived_document(&project, &change, &artifact)).await
}

#[tauri::command]
async fn archived_capabilities(herd: State<'_, Herd>, project: PathBuf, change: String) -> Result<Vec<String>, String> {
    let herd = herd.inner().clone();
    background(move || herd.archived_capabilities(&project, &change)).await
}

#[tauri::command]
async fn archived_ticket(
    herd: State<'_, Herd>,
    project: PathBuf,
    change: String,
    station: String,
) -> Result<Option<Value>, String> {
    let herd = herd.inner().clone();
    background(move || herd.archived_ticket(&project, &change, &station)).await
}

/// 搜尋的名單：讀完一個專案就送進 `listings` 一次，全部讀完才回來。
#[tauri::command]
async fn search_entries(herd: State<'_, Herd>, listings: Channel<Listing>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || {
        herd.search_entries(|listing| {
            let _ = listings.send(listing);
        });
        Ok(())
    })
    .await
}

#[tauri::command]
async fn document_location(
    herd: State<'_, Herd>,
    project: PathBuf,
    document: Document,
) -> Result<Option<DocumentLocation>, String> {
    let herd = herd.inner().clone();
    background(move || herd.document_location(&project, &document)).await
}

#[tauri::command]
async fn open_document(app: AppHandle, herd: State<'_, Herd>, project: PathBuf, document: Document) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || {
        let path = herd.document_to_open(&project, &document)?;
        app.opener().open_path(path.to_string_lossy(), None::<&str>).map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
async fn reveal_document(
    app: AppHandle,
    herd: State<'_, Herd>,
    project: PathBuf,
    document: Document,
) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || {
        let path = herd.document_to_reveal(&project, &document)?;
        app.opener().reveal_item_in_dir(path).map_err(|error| error.to_string())
    })
    .await
}

/// 網址要切換到的 agent。由前端開始聽 `open-agent` 之後問一次：app 可能就是被那個網址打開的，
/// 那時的事件沒有人聽到。
#[tauri::command]
fn asked_agent(herd: State<'_, Herd>) -> Option<String> {
    herd.asked()
}

#[tauri::command]
async fn open_folder(app: AppHandle, herd: State<'_, Herd>, path: PathBuf) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || {
        let folder = herd.folder_to_open(&path)?;
        // 指定 Finder：名稱以 .app 結尾的資料夾交給系統預設的話，會被當成程式執行。
        let with = cfg!(target_os = "macos").then_some("Finder");
        app.opener().open_path(folder.to_string_lossy(), with).map_err(|error| error.to_string())
    })
    .await
}

/// 打開一個終端機的畫面，回傳畫面的代號。位元組以原始位元組、其他的事以 JSON，依發生的順序送進 `events`。
#[tauri::command]
async fn terminal_open(herd: State<'_, Herd>, request: Request, events: Channel<InvokeResponseBody>) -> Result<u32, String> {
    let herd = herd.inner().clone();
    background(move || {
        Ok(herd.open_terminal(&request, move |event| {
            // `Event` 可序列化，Tauri 對這種型別提供轉成 JSON 內容的 `body`。
            let body = match event {
                Event::Output(bytes) => Ok(InvokeResponseBody::Raw(bytes)),
                event => event.body(),
            };
            let _ = body.and_then(|body| events.send(body));
        }))
    })
    .await
}

// 以下幾個只排進送出的佇列，不會等待。前端等上一個回來才送下一個，順序才固定。

#[tauri::command]
fn terminal_input(herd: State<'_, Herd>, view: u32, bytes: Vec<u8>) -> Result<(), String> {
    herd.terminal(view)?.input(&bytes)
}

#[tauri::command]
fn terminal_reply(herd: State<'_, Herd>, view: u32, bytes: Vec<u8>) -> Result<(), String> {
    herd.terminal(view)?.reply(&bytes)
}

#[tauri::command]
fn terminal_resize(herd: State<'_, Herd>, view: u32, cols: u16, rows: u16) -> Result<(), String> {
    herd.terminal(view)?.resize(Size { cols, rows });
    Ok(())
}

#[tauri::command]
fn terminal_focus(herd: State<'_, Herd>, view: u32, focused: bool) -> Result<(), String> {
    herd.terminal(view)?.focus(focused);
    Ok(())
}

#[tauri::command]
fn terminal_facts(herd: State<'_, Herd>, view: u32, display: Display) -> Result<(), String> {
    herd.terminal(view)?.facts(&display);
    Ok(())
}

#[tauri::command]
fn terminal_ack(herd: State<'_, Herd>, view: u32, bytes: u32) -> Result<(), String> {
    herd.terminal(view)?.ack(bytes);
    Ok(())
}

#[tauri::command]
fn terminal_close(herd: State<'_, Herd>, view: u32) {
    herd.close_terminal(view);
}

#[tauri::command]
async fn terminal_interrupt(herd: State<'_, Herd>, address: String) -> Result<Interrupted, String> {
    let herd = herd.inner().clone();
    background(move || herd.interrupt(&address)).await
}

/// 圖片以原始位元組當成整個請求的內容，終端機的編號放在標頭。
#[tauri::command]
async fn terminal_put_image(herd: State<'_, Herd>, request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let address = request.headers().get("terminal").and_then(|value| value.to_str().ok()).unwrap_or_default().to_string();
    let InvokeBody::Raw(bytes) = request.body() else { return Err("error.notImage".to_string()) };
    let (herd, bytes) = (herd.inner().clone(), bytes.clone());
    background(move || herd.put_image(&address, &bytes)).await
}

#[tauri::command]
async fn drop_image(herd: State<'_, Herd>, address: String, path: PathBuf) -> Result<String, String> {
    let herd = herd.inner().clone();
    background(move || herd.drop_image(&address, &path)).await
}

#[tauri::command]
async fn mark_seen(herd: State<'_, Herd>, address: String) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.mark_seen(&address)).await
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    app.opener().open_url(web_address(&url)?, None::<&str>).map_err(|error| error.to_string())
}

/// 打開資料夾選擇器；使用者取消時回傳 null。
#[tauri::command]
async fn pick_folder(window: WebviewWindow, herd: State<'_, Herd>) -> Result<Option<PathBuf>, String> {
    let herd = herd.inner().clone();
    background(move || {
        let picker = window.dialog().file().set_parent(&window);
        let folder = picker.blocking_pick_folder().and_then(|folder| folder.into_path().ok());
        herd.picked(folder.as_deref());
        Ok(folder)
    })
    .await
}

#[tauri::command]
async fn get_settings(settings: State<'_, SettingsFile>) -> Result<View, String> {
    let settings = settings.inner().clone();
    background(move || Ok(settings.view())).await
}

#[tauri::command]
async fn set_notify(
    settings: State<'_, SettingsFile>,
    alerts: State<'_, alerts::Queue>,
    kind: NotifyKind,
    on: bool,
) -> Result<(), String> {
    let (settings, alerts) = (settings.inner().clone(), alerts.inner().clone());
    background(move || {
        settings.set_notify(kind, on)?;
        alerts.recount();
        Ok(())
    })
    .await
}

/// flockbell 是不是正在執行、由它通知；之後的變化以 `flockbell-running` 送出。
#[tauri::command]
fn flockbell_running(alerts: State<'_, alerts::Queue>) -> bool {
    alerts.flockbell()
}

/// 使用者正在看的終端機；沒有在看任何一個時是 null。
#[tauri::command]
fn set_watching(alerts: State<'_, alerts::Queue>, address: Option<String>) {
    alerts.watching(address);
}

#[tauri::command]
async fn set_start_in(settings: State<'_, SettingsFile>, value: StartIn) -> Result<(), String> {
    let settings = settings.inner().clone();
    background(move || settings.set_start_in(value)).await
}

/// 連上 herdr-core 之後第一次呼叫時，先做啟動時的檢查，自動寫好的檔案以 `guide-updated` 送出。
/// 由前端開始聽事件之後呼叫，而不是一連上就自己檢查：那時視窗可能還沒準備好，通知會漏掉。
#[tauri::command]
async fn guide_status(
    app: AppHandle,
    herd: State<'_, Herd>,
    guide: State<'_, Guide>,
    recheck: bool,
) -> Result<Status, String> {
    let (herd, guide) = (herd.inner().clone(), guide.inner().clone());
    background(move || {
        let written = guide.start(&herd.state().connection);
        if !written.is_empty() {
            let _ = app.emit("guide-updated", written);
        }
        Ok(guide.status(recheck))
    })
    .await
}

#[tauri::command]
async fn guide_apply(guide: State<'_, Guide>, agents: Vec<AgentKind>, replace_edited: bool) -> Result<Applied, String> {
    let guide = guide.inner().clone();
    background(move || Ok(guide.apply(&agents, replace_edited))).await
}

#[tauri::command]
async fn guide_disable(guide: State<'_, Guide>, agent: AgentKind) -> Result<(), String> {
    let guide = guide.inner().clone();
    background(move || guide.disable(agent)).await
}

#[tauri::command]
async fn guide_keep_mine(guide: State<'_, Guide>, agent: AgentKind) -> Result<(), String> {
    let guide = guide.inner().clone();
    background(move || guide.keep_mine(agent)).await
}

#[tauri::command]
async fn guide_restore(guide: State<'_, Guide>, agent: AgentKind) -> Result<(), String> {
    let guide = guide.inner().clone();
    background(move || guide.restore(agent)).await
}

#[tauri::command]
async fn guide_diff(guide: State<'_, Guide>, agent: AgentKind) -> Result<Vec<Line>, String> {
    let guide = guide.inner().clone();
    background(move || guide.diff(agent)).await
}

/// 連上 herdr-core 之後第一次呼叫時，先做啟動時的檢查；自動換成新的時以 `lead-skill-updated` 送出它的位置。
/// 和 `guide_status` 一樣由前端呼叫，通知才不會漏掉。沒有安裝 Claude Code 時是 `None`。
#[tauri::command]
async fn lead_skill_status(
    app: AppHandle,
    herd: State<'_, Herd>,
    skill: State<'_, LeadSkill>,
) -> Result<Option<lead_skill::Status>, String> {
    let (herd, skill) = (herd.inner().clone(), skill.inner().clone());
    background(move || {
        let connection = herd.state().connection;
        if let Some(path) = skill.start(&connection, herd.is_leading()) {
            let _ = app.emit("lead-skill-updated", path);
        }
        Ok(skill.status())
    })
    .await
}

#[tauri::command]
async fn lead_skill_put(skill: State<'_, LeadSkill>, replace_changed: bool) -> Result<(), String> {
    let skill = skill.inner().clone();
    background(move || skill.put(replace_changed)).await
}

#[tauri::command]
async fn lead_skill_remove(skill: State<'_, LeadSkill>, remove_changed: bool) -> Result<(), String> {
    let skill = skill.inner().clone();
    background(move || skill.remove(remove_changed)).await
}

#[tauri::command]
async fn lead_skill_restore(skill: State<'_, LeadSkill>) -> Result<(), String> {
    let skill = skill.inner().clone();
    background(move || skill.restore()).await
}

#[tauri::command]
async fn lead_skill_diff(skill: State<'_, LeadSkill>) -> Result<Vec<FileDiff>, String> {
    let skill = skill.inner().clone();
    background(move || skill.diff()).await
}

#[tauri::command]
async fn core_update_state(updates: State<'_, Updates>) -> Result<updates::State, String> {
    let updates = updates.inner().clone();
    background(move || Ok(updates.state())).await
}

#[tauri::command]
async fn check_core_update(updates: State<'_, Updates>) -> Result<updates::State, String> {
    let updates = updates.inner().clone();
    background(move || Ok(updates.check())).await
}

#[tauri::command]
async fn skip_core_update(updates: State<'_, Updates>, version: String) -> Result<(), String> {
    let updates = updates.inner().clone();
    background(move || updates.skip(&version)).await
}

/// 等到更新有結果才回傳換成了哪一版，可能要很久。
#[tauri::command]
async fn update_core(updates: State<'_, Updates>) -> Result<String, String> {
    let updates = updates.inner().clone();
    background(move || updates.update()).await
}

/// 全螢幕時直接隱藏，會留下一片黑的桌面空間：先離開全螢幕，等動畫（約 0.6 秒）跑完再隱藏。
#[cfg(target_os = "macos")]
fn hide(window: &tauri::Window) {
    if !window.is_fullscreen().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    let _ = window.set_fullscreen(false);
    let window = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        let _ = window.hide();
    });
}

/// 把視窗帶到最前面；最小化或隱藏時先打開。
fn bring_to_front(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// 有人打開了網址，或點了通知：帶到最前面，請前端切換到那個 agent。其他網址一律忽略。
fn follow<'a>(app: &AppHandle, urls: impl IntoIterator<Item = &'a str>) {
    if let Some(agent) = urls.into_iter().find_map(|url| app.state::<Herd>().ask(url)) {
        bring_to_front(app);
        let _ = app.emit("open-agent", agent);
    }
}

pub fn run() {
    let builder = tauri::Builder::default();
    // 要排在所有外掛之前。外掛先把網址交給 deep-link，這裡只把視窗帶到最前面。
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _folder| bring_to_front(app)));
    builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let (folder, home) = (app.path().app_config_dir()?, app.path().home_dir().ok());
            let settings = SettingsFile::open(&folder);
            let agents = Finder::new(Search::from_env(home.clone()));
            app.manage(Guide::open(EDITION, agents.clone(), settings.clone()));
            app.manage(LeadSkill::open(lead_skill::EDITION, agents.clone(), settings.clone()));
            app.manage(settings.clone());
            app.manage(quit::Unsaved::default());
            #[cfg(target_os = "macos")]
            quit::answer_macos(&handle);
            let config = Config::from_env(&folder, home, agents, settings.clone());
            let updates = Updates::open(config.target.clone(), settings, updates::LATEST, Timing::default(), {
                let handle = handle.clone();
                move |state| {
                    let _ = handle.emit("core-update-state", state);
                }
            });
            app.manage(updates.clone());
            let alerts = alerts::open(handle.clone(), app.state::<SettingsFile>().inner().clone(), {
                let handle = handle.clone();
                move |agent| follow(&handle, [url_of(agent).as_str()])
            });
            app.manage(alerts.clone());
            let herd = Herd::open(config, move |state| {
                let _ = handle.emit("herd-state", state);
                updates.connection(&state.connection);
                alerts.state(state);
            });
            let handle = app.handle().clone();
            // 有 agent 標記了變更的專案，不在主區也會監看。
            herd.share_progress(move |project| {
                let _ = handle.emit("work-changed", project);
            });
            herd.keep_labels();
            app.manage(herd);
            // Linux 的 AppImage 不經安裝程式，執行時才登記網址；失敗時只是網址開不了。
            #[cfg(target_os = "linux")]
            if let Err(error) = app.deep_link().register_all() {
                eprintln!("speclink-herd: 沒有登記網址：{error}");
            }
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| follow(&handle, event.urls().iter().map(tauri::Url::as_str)));
            // 被網址打開的 app：Windows 與 Linux 的網址在上一行之前就收到了。
            let urls = app.deep_link().get_current()?.unwrap_or_default();
            follow(app.handle(), urls.iter().map(tauri::Url::as_str));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            herd_state,
            add_project,
            remove_project,
            restore_project,
            start_core,
            list_agents,
            set_default_agent,
            set_agent_hidden,
            add_custom_agent,
            remove_custom_agent,
            list_models,
            set_agent_model,
            start_agent,
            failed_to_start,
            close_agents,
            reopen_agent,
            send_text,
            send_work,
            read_skills,
            offer_steps,
            read_cards,
            project_speclink,
            speclink_command,
            enable_speclink,
            speclink_later,
            read_board,
            watch_board,
            search_board,
            cut_waits,
            reorder_card,
            revert_change,
            set_work_change,
            read_project_settings,
            read_schemas,
            write_workflow_fields,
            write_workflow_content,
            write_tools,
            write_schema,
            fork_schema,
            create_schema,
            delete_schema,
            reveal_schema,
            quit::hold_quit,
            quit::quit_app,
            change_document,
            change_capabilities,
            change_meta,
            station_ticket,
            analyze_change,
            depends_candidates,
            discussion_document,
            set_task_done,
            read_manual_checks,
            pass_check,
            set_all_tasks,
            move_task,
            set_change_depends,
            delete_change,
            list_specs,
            spec_document,
            list_manual_pages,
            manual_page,
            archived_document,
            archived_capabilities,
            archived_ticket,
            search_entries,
            document_location,
            open_document,
            reveal_document,
            asked_agent,
            open_folder,
            pick_folder,
            get_settings,
            set_notify,
            flockbell_running,
            set_watching,
            set_start_in,
            guide_status,
            guide_apply,
            guide_disable,
            guide_keep_mine,
            guide_restore,
            guide_diff,
            lead_skill_status,
            lead_skill_put,
            lead_skill_remove,
            lead_skill_restore,
            lead_skill_diff,
            terminal_open,
            terminal_input,
            terminal_reply,
            terminal_resize,
            terminal_focus,
            terminal_facts,
            terminal_ack,
            terminal_close,
            terminal_interrupt,
            terminal_put_image,
            drop_image,
            mark_seen,
            open_url,
            core_update_state,
            check_core_update,
            skip_core_update,
            update_core
        ])
        .on_window_event(|window, event| {
            // 前端也收得到這個事件，但它要求加入或讀取的路徑以這裡記下的為準。
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                window.state::<Herd>().dropped(paths);
            }
            // macOS 關閉視窗時 app 留在 Dock；其他平台沒有 Dock，關閉視窗就是結束 app。
            #[cfg(target_os = "macos")]
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                hide(window);
            }
            #[cfg(not(target_os = "macos"))]
            if let WindowEvent::CloseRequested { api, .. } = event {
                if !quit::may_quit(window.app_handle()) {
                    api.prevent_close();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Speclink Herd 啟動失敗")
        .run(|app, event| match event {
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => bring_to_front(app),
            RunEvent::Exit => app.state::<Herd>().stop_sharing(),
            _ => {}
        });
}
