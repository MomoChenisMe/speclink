//! Speclink Herd 的 Tauri 殼：只接線，判斷都在 `speclink-herd-core`。

use std::path::PathBuf;

use speclink_herd_core::projects::Added;
use speclink_herd_core::{Config, Herd, State as HerdState};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// 讀 socket、讀檔與選擇器都會等待，一律在背景執行緒做，不佔住視窗。
async fn background<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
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
async fn remove_project(herd: State<'_, Herd>, path: PathBuf) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.remove_project(&path)).await
}

#[tauri::command]
async fn start_core(herd: State<'_, Herd>) -> Result<(), String> {
    let herd = herd.inner().clone();
    background(move || herd.start_core()).await
}

#[tauri::command]
async fn read_last_lines(herd: State<'_, Herd>, address: String) -> Result<String, String> {
    let herd = herd.inner().clone();
    background(move || herd.last_lines(&address)).await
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

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let config = Config::from_env(&app.path().app_config_dir()?, app.path().home_dir().ok());
            app.manage(Herd::open(config, move |state| {
                let _ = handle.emit("herd-state", state);
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            herd_state,
            add_project,
            remove_project,
            start_core,
            read_last_lines,
            open_folder,
            pick_folder
        ])
        .on_window_event(|_window, _event| {
            // macOS 關閉視窗時 app 留在 Dock；其他平台沒有 Dock，關閉視窗就是結束 app。
            #[cfg(target_os = "macos")]
            if let tauri::WindowEvent::CloseRequested { api, .. } = _event {
                api.prevent_close();
                hide(_window);
            }
        })
        .build(tauri::generate_context!())
        .expect("Speclink Herd 啟動失敗")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let (tauri::RunEvent::Reopen { .. }, Some(window)) = (_event, _app.get_webview_window("main")) {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        });
}
