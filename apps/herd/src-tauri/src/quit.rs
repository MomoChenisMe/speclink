//! 結束 app 之前先問：專案設定有沒儲存的修改時，前端請這裡攔住，並在收到 `quit-asked` 時問使用者。

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager, State};

/// 有沒儲存的修改。
#[derive(Default)]
pub struct Unsaved(AtomicBool);

#[tauri::command]
pub fn hold_quit(unsaved: State<Unsaved>, hold: bool) {
    unsaved.0.store(hold, Ordering::Relaxed);
}

/// 使用者選了捨棄。
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// 能不能現在就結束；不能時把視窗帶到前面，由前端問。
pub fn may_quit(app: &AppHandle) -> bool {
    let held = app.state::<Unsaved>().0.load(Ordering::Relaxed);
    if held {
        crate::bring_to_front(app);
        let _ = app.emit("quit-asked", ());
    }
    !held
}

/// macOS 的「結束」選單、Dock 與登出都會先問 app 的 delegate。Tauri 的 delegate 沒有回答這個問題，
/// 會直接結束而不通知 app，所以在這裡補上。
#[cfg(target_os = "macos")]
pub fn answer_macos(app: &AppHandle) {
    use std::sync::OnceLock;

    use objc2::ffi::class_addMethod;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{class, msg_send, sel};

    static APP: OnceLock<AppHandle> = OnceLock::new();

    /// `NSApplicationTerminateReply`：0 是取消，1 是現在結束。
    extern "C-unwind" fn should_terminate(_delegate: &AnyObject, _command: Sel, _sender: *mut AnyObject) -> usize {
        usize::from(APP.get().is_none_or(may_quit))
    }

    let _ = APP.set(app.clone());
    // SAFETY：`setup` 在主執行緒上執行，這時 delegate 已經設好。函式的參數與回傳值和
    // `applicationShouldTerminate:` 相同，型別字串也照它寫；類別已經有這個方法時不會換掉。
    unsafe {
        let application: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
        let delegate: Option<Retained<AnyObject>> = msg_send![&application, delegate];
        let Some(delegate) = delegate else { return };
        let class: *const AnyClass = delegate.class();
        let answer: extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize = should_terminate;
        let added = class_addMethod(
            class.cast_mut(),
            sel!(applicationShouldTerminate:),
            std::mem::transmute::<extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize, Imp>(answer),
            c"Q@:@".as_ptr(),
        );
        if !added.as_bool() {
            eprintln!("speclink-herd: 結束之前不會先問沒儲存的修改");
        }
    }
}
