//! 系統通知與 Dock 數字：什麼時候通知由 core 決定，這裡排隊送給系統。只在 macOS 有作用。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use speclink_herd_core::agents::AgentKind;
use speclink_herd_core::alerts::{waiting, Alert, Alerts, Now};
use speclink_herd_core::rows::{Agent, Row, RowState, Waiting};
use speclink_herd_core::settings::{Notify, SettingsFile};
use speclink_herd_core::State;
use tauri::{AppHandle, Emitter};

/// 沒有新狀態時，多久看一次 flockbell 是不是開了或結束了。
const RECHECK: Duration = Duration::from_secs(10);

/// 佇列對外做的事。
trait System: Send + 'static {
    /// 設定裡的兩個開關。
    fn switches(&self) -> Notify;
    fn flockbell(&self) -> bool;
    /// flockbell 開了或結束了。
    fn flockbell_changed(&self, running: bool);
    fn show(&self, alert: &Alert);
    fn badge(&self, count: usize);
}

enum Message {
    State(State),
    Watching(Option<String>),
    Recount,
}

/// 由一條執行緒依序處理。core 是鎖著狀態時告訴我們的，那時只排進佇列，不會等待。
#[derive(Clone)]
pub struct Queue {
    sender: Sender<Message>,
    /// 最後一次看的時候，flockbell 是不是正在執行。
    flockbell: Arc<AtomicBool>,
}

impl Queue {
    fn open(system: impl System, recheck: Duration) -> Self {
        let (sender, messages) = channel();
        let flockbell = Arc::new(AtomicBool::new(false));
        let seen = flockbell.clone();
        thread::spawn(move || {
            let (mut alerts, mut last, mut watching) = (Alerts::default(), None, None);
            // 剛打開的 app 沒有數字。
            let mut badge = 0;
            loop {
                match messages.recv_timeout(recheck) {
                    Ok(Message::State(state)) => last = Some(state),
                    Ok(Message::Watching(address)) => watching = address,
                    Ok(Message::Recount) | Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                let running = system.flockbell();
                if seen.swap(running, Ordering::Relaxed) != running {
                    system.flockbell_changed(running);
                }
                let Some(state) = &last else { continue };
                let now = Now { watching: watching.as_deref(), notify: system.switches(), flockbell: running };
                alerts.next(state, now).iter().for_each(|alert| system.show(alert));
                let count = waiting(state, now);
                if count != badge {
                    system.badge(count);
                    badge = count;
                }
            }
        });
        Queue { sender, flockbell }
    }

    pub fn state(&self, state: &State) {
        self.send(Message::State(state.clone()));
    }

    /// 使用者正在看的終端機。
    pub fn watching(&self, address: Option<String>) {
        self.send(Message::Watching(address));
    }

    /// 設定改了，用上一份狀態重算。
    pub fn recount(&self) {
        self.send(Message::Recount);
    }

    /// flockbell 正在執行，由它通知。
    pub fn flockbell(&self) -> bool {
        self.flockbell.load(Ordering::Relaxed)
    }

    fn send(&self, message: Message) {
        let _ = self.sender.send(message);
    }
}

/// 開始通知。`on_click` 收到使用者點的通知是哪個 agent 的。要在主執行緒呼叫。
pub fn open(app: AppHandle, settings: SettingsFile, on_click: impl Fn(&str) + 'static) -> Queue {
    platform::listen(on_click);
    Queue::open(Computer { app, settings }, RECHECK)
}

/// 真正的系統。
struct Computer {
    app: AppHandle,
    settings: SettingsFile,
}

impl System for Computer {
    fn switches(&self) -> Notify {
        self.settings.view().notify
    }

    fn flockbell(&self) -> bool {
        platform::is_running("dev.momochenisme.flockbell")
    }

    fn flockbell_changed(&self, running: bool) {
        let _ = self.app.emit("flockbell-running", running);
    }

    fn show(&self, alert: &Alert) {
        let ((title, body), address) = (text(alert), alert.row.address.clone());
        let _ = self.app.run_on_main_thread(move || platform::show(&address, &title, &body));
    }

    fn badge(&self, count: usize) {
        platform::badge(&self.app, count);
    }
}

/// 通知的標題與內容，和左欄的寫法相同。不放 agent 說的話：鎖定畫面上也看得到。
fn text(Alert { project, row }: &Alert) -> (String, String) {
    let title = if row.name.text.is_empty() { agent_name(row.agent) } else { &row.name.text };
    (title.to_string(), format!("{project} · {}", state_text(row)))
}

fn agent_name(agent: Agent) -> &'static str {
    match agent {
        Agent::Known(AgentKind::Claude) => "Claude Code",
        Agent::Known(AgentKind::Codex) => "Codex",
        Agent::Known(AgentKind::Pi) => "Pi",
        Agent::Known(AgentKind::Antigravity) => "Antigravity",
        Agent::Other => "其他 agent",
        Agent::Terminal => "終端機",
    }
}

/// 只會用在開始等使用者、做完與出錯的時候。
fn state_text(row: &Row) -> &'static str {
    match (row.state, row.waiting) {
        (Some(RowState::Done), _) => "做完了",
        (Some(RowState::Error), _) => "出錯了",
        (_, Some(Waiting::Permission)) => "在等你允許",
        (_, Some(Waiting::Question)) => "在問你問題",
        (_, Some(Waiting::Auth)) => "在等你登入",
        (_, None) => "在等你回答",
    }
}

#[cfg(target_os = "macos")]
mod platform {
    // Apple 建議改用 UNUserNotificationCenter；為什麼沒有用、之後怎麼換，見變更 add-herd-waiting-alerts 的設計 D2。
    #![allow(deprecated)]

    use std::time::{SystemTime, UNIX_EPOCH};

    use objc2::rc::{autoreleasepool, Retained};
    use objc2::runtime::ProtocolObject;
    use objc2::{define_class, msg_send, AnyThread, DefinedClass};
    use objc2_app_kit::NSRunningApplication;
    use objc2_foundation::{
        NSBundle, NSObject, NSObjectProtocol, NSString, NSUserNotification, NSUserNotificationCenter,
        NSUserNotificationCenterDelegate,
    };
    use tauri::{AppHandle, Manager};

    define_class!(
        // SAFETY: NSObject 對子類別沒有要求，這個型別也沒有實作 `Drop`。
        #[unsafe(super(NSObject))]
        #[name = "SpeclinkHerdNotifications"]
        #[ivars = Box<dyn Fn(&str)>]
        struct Delegate;

        unsafe impl NSObjectProtocol for Delegate {}

        unsafe impl NSUserNotificationCenterDelegate for Delegate {
            #[unsafe(method(userNotificationCenter:didActivateNotification:))]
            fn clicked(&self, center: &NSUserNotificationCenter, notification: &NSUserNotification) {
                center.removeDeliveredNotification(notification);
                if let Some(identifier) = notification.identifier() {
                    (self.ivars())(agent_of(&identifier.to_string()));
                }
            }

            /// app 在最前面時，系統預設不跳：使用者可能正在看別的 agent。
            #[unsafe(method(userNotificationCenter:shouldPresentNotification:))]
            fn presents(&self, _center: &NSUserNotificationCenter, _notification: &NSUserNotification) -> bool {
                true
            }
        }
    );

    /// 通知的識別碼。每一則都不同，同一個 agent 的下一則才會再跳出來；開頭是編號，點了才知道是哪一個。
    pub fn identifier(address: &str) -> String {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        format!("{address} {}", now.as_nanos())
    }

    pub fn agent_of(identifier: &str) -> &str {
        identifier.split(' ').next().unwrap_or_default()
    }

    /// 沒有打包的開發版沒有識別碼，系統不給它通知中心。
    fn center() -> Option<Retained<NSUserNotificationCenter>> {
        NSBundle::mainBundle().bundleIdentifier()?;
        Some(NSUserNotificationCenter::defaultUserNotificationCenter())
    }

    pub fn listen(on_click: impl Fn(&str) + 'static) {
        let Some(center) = center() else {
            eprintln!("speclink-herd: 沒有打包的版本收不到系統通知");
            return;
        };
        let delegate = Delegate::alloc().set_ivars(Box::new(on_click));
        // SAFETY: `init` 是 NSObject 的，簽章相符。
        let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
        // SAFETY: 通知中心不會留住 delegate，下一行讓它一直活到 app 結束。
        unsafe { center.setDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
        std::mem::forget(delegate);
    }

    /// 同一個 agent 只留最新的一則。
    pub fn show(address: &str, title: &str, body: &str) {
        let Some(center) = center() else { return };
        for old in center.deliveredNotifications() {
            if old.identifier().is_some_and(|identifier| agent_of(&identifier.to_string()) == address) {
                center.removeDeliveredNotification(&old);
            }
        }
        let notification = NSUserNotification::new();
        notification.setIdentifier(Some(&NSString::from_str(&identifier(address))));
        notification.setTitle(Some(&NSString::from_str(title)));
        notification.setInformativeText(Some(&NSString::from_str(body)));
        center.deliverNotification(&notification);
    }

    pub fn is_running(bundle: &str) -> bool {
        // 佇列的執行緒不會結束，系統在上面留下的暫存物件要自己清掉，不然每查一次就多一些。
        autoreleasepool(|_| {
            !NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle)).is_empty()
        })
    }

    pub fn badge(app: &AppHandle, count: usize) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.set_badge_count((count > 0).then_some(count as i64));
        }
    }
}

/// 其他平台還沒有通知、數字與 flockbell。
#[cfg(not(target_os = "macos"))]
mod platform {
    use tauri::AppHandle;

    pub fn listen(_on_click: impl Fn(&str) + 'static) {}

    pub fn show(_address: &str, _title: &str, _body: &str) {}

    pub fn is_running(_bundle: &str) -> bool {
        false
    }

    pub fn badge(_app: &AppHandle, _count: usize) {}
}

#[cfg(test)]
mod tests;
