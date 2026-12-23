//! 和 herdr-core 保持連線：訂閱事件、重讀清單、斷線後接回，以及連不上時分辨原因。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

#[cfg(not(unix))]
use crate::hc::Terminal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionState {
    Connected,
    NotInstalled,
    NotRunning,
    Incompatible,
    UnsupportedPlatform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Connection {
    pub state: ConnectionState,
    /// hc 的版本；不知道時是 null。
    pub version: Option<String>,
}

/// 各段等待的長度。測試會縮短，app 一律用預設值。
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub retry: Duration,
    pub merge: Duration,
    pub refresh: Duration,
    pub call: Duration,
    pub silence: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            retry: Duration::from_secs(2),
            merge: Duration::from_millis(200),
            refresh: Duration::from_secs(10),
            call: Duration::from_secs(10),
            silence: Duration::from_secs(40),
        }
    }
}

/// 連到哪一個核心，以及到哪裡找 `hc`。
#[derive(Debug, Clone, Default)]
pub struct Target {
    pub socket: Option<PathBuf>,
    pub hc_dirs: Vec<PathBuf>,
    pub timing: Timing,
}

/// 找 `hc` 的資料夾：`PATH` 的各項，再來是從 Finder 打開的 app 看不到的三個常見位置。
pub fn hc_dirs(path: Option<&OsStr>, home: Option<&Path>) -> Vec<PathBuf> {
    let on_path = path.map(|path| std::env::split_paths(path).collect::<Vec<_>>()).unwrap_or_default();
    let in_home = home.map(|home| home.join(".local/bin"));
    // 相對的項目會變成「app 目前的資料夾裡的 hc」，不採用。
    on_path
        .into_iter()
        .filter(|dir| dir.is_absolute())
        .chain(in_home)
        .chain(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from))
        .collect()
}

#[cfg(unix)]
pub use unix::{last_lines, start, start_core};

#[cfg(unix)]
mod unix {
    use std::net::Shutdown;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::thread;
    use std::time::Instant;

    use serde::Deserialize;
    use serde_json::{json, Value};

    use super::{Connection, ConnectionState, Target};
    use crate::hc::{CallError, Conn, HelloError, Terminal};

    /// 主區顯示的行數。
    const LAST_LINES: usize = 40;

    /// 在背景保持連線；每次連線狀態或清單有新結果就呼叫 `publish`。
    pub fn start(target: Target, publish: impl Fn(Connection, Vec<Terminal>) + Send + 'static) {
        thread::spawn(move || loop {
            let began = Instant::now();
            if let Err(connection) = follow(&target, &publish) {
                publish(connection, Vec::new());
            }
            // 連了一陣子才斷的，馬上再試一次；連不上的，每隔 retry 試一次。
            thread::sleep(target.timing.retry.saturating_sub(began.elapsed()));
        });
    }

    /// 連上之後一直跟著事件重讀清單，直到斷線。連不上，或第一份清單就讀不到時回傳原因：
    /// 不說的話，剛打開的視窗會一直等，開著的視窗會停在舊的清單。
    fn follow(target: &Target, publish: &impl Fn(Connection, Vec<Terminal>)) -> Result<(), Connection> {
        let unreachable = || {
            let state = if find_hc(target).is_some() { ConnectionState::NotRunning } else { ConnectionState::NotInstalled };
            Connection { state, version: None }
        };
        let mut events = open(target).map_err(|_| unreachable())?;
        let version = match events.hello() {
            Ok(hello) => hello.version,
            Err(HelloError::Incompatible { version }) => {
                return Err(Connection { state: ConnectionState::Incompatible, version });
            }
            Err(HelloError::Unreachable) => return Err(unreachable()),
        };
        // 連得上，但核心拒絕或給的內容讀不懂，也是版本不合。
        let failed = |error| match error {
            CallError::Broken(_) => unreachable(),
            _ => Connection { state: ConnectionState::Incompatible, version: version.clone() },
        };
        events.call("events.subscribe", json!({})).map_err(failed)?;
        let first = list(target).map_err(failed)?;
        let stream = events.stream().map_err(|_| unreachable())?;
        stream.set_read_timeout(Some(target.timing.silence)).map_err(|_| unreachable())?;

        let (changed, changes) = mpsc::channel();
        thread::spawn(move || {
            while let Ok(message) = events.next_message() {
                if is_about_terminals(&message) && changed.send(()).is_err() {
                    return;
                }
            }
        });

        let connected = Connection { state: ConnectionState::Connected, version };
        publish(connected.clone(), first);
        loop {
            match changes.recv_timeout(target.timing.refresh) {
                Ok(()) => {
                    thread::sleep(target.timing.merge);
                    while changes.try_recv().is_ok() {}
                }
                // 換資料夾沒有事件，所以沒有事件也定時重讀。
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            let Ok(terminals) = list(target) else { break };
            publish(connected.clone(), terminals);
        }
        let _ = stream.shutdown(Shutdown::Both); // 讓讀事件的執行緒跟著結束
        Ok(())
    }

    /// 心跳與文件（Herdr 存版面用）的通知和終端機無關，不必重讀。
    fn is_about_terminals(message: &Value) -> bool {
        message["method"] != "heartbeat" && message["params"]["type"] != "doc"
    }

    fn open(target: &Target) -> Result<Conn, CallError> {
        let socket = target.socket.as_deref().ok_or_else(|| CallError::Broken("error.hcNoSocket".to_string()))?;
        Conn::open(socket, target.timing.call).map_err(|error| CallError::Broken(error.to_string()))
    }

    /// 這台電腦上的終端機；其他機器的（位址是 `machine/t7`）不列。
    fn list(target: &Target) -> Result<Vec<Terminal>, CallError> {
        #[derive(Deserialize)]
        struct Answer {
            terminals: Vec<Terminal>,
        }
        let answer = open(target)?.call("terminal.list", json!({}))?;
        let Answer { mut terminals } =
            serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))?;
        terminals.retain(|terminal| !terminal.address.contains('/'));
        Ok(terminals)
    }

    /// 終端機目前畫面的最後幾行。`lines` 固定是 0：大於 0 時核心會捲動全螢幕程式來讀歷史，
    /// 使用者同時在 Herdr 看的畫面就會跳。
    pub fn last_lines(target: &Target, address: &str) -> Result<String, String> {
        let answer = open(target)
            .and_then(|mut conn| conn.call("terminal.read", json!({ "terminal": address, "lines": 0 })))
            .map_err(|error| match error {
                CallError::Rejected(message) | CallError::Unreadable(message) | CallError::Broken(message) => message,
            })?;
        let lines: Vec<&str> = answer["text"].as_str().unwrap_or_default().trim_end().lines().collect();
        Ok(lines[lines.len().saturating_sub(LAST_LINES)..].join("\n"))
    }

    /// 啟動已停止的核心。只有使用者按下按鈕才呼叫。
    ///
    /// 用 `hc ls` 叫醒它，不用 `hc server start`：後者把呼叫者的環境交給核心，而從 Finder 打開的 app
    /// PATH 很短，之後開的終端機會找不到 claude。一般的指令叫醒核心時，hc 會用使用者的登入環境。
    pub fn start_core(target: &Target) -> Result<(), String> {
        let hc = find_hc(target).ok_or("error.hcMissing")?;
        let output = Command::new(hc)
            .arg("ls")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        // 什麼都沒寫時（例如被系統強制結束），至少說出是怎麼結束的。
        let Some(line) = stderr.lines().find(|line| !line.trim().is_empty()) else { return Err(output.status.to_string()) };
        // 輸出不是終端機時，hc 把錯誤寫成一行 JSON。
        let message = serde_json::from_str::<Value>(line).ok().and_then(|v| v["error"]["message"].as_str().map(str::to_string));
        Err(message.unwrap_or_else(|| line.to_string()))
    }

    fn find_hc(target: &Target) -> Option<PathBuf> {
        target.hc_dirs.iter().map(|dir| dir.join("hc")).find(|file| {
            file.metadata().is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
        })
    }
}

/// Windows 的 hc 用另一種管道，這裡還沒接。
#[cfg(not(unix))]
pub fn start(_target: Target, publish: impl Fn(Connection, Vec<Terminal>) + Send + 'static) {
    std::thread::spawn(move || publish(Connection { state: ConnectionState::UnsupportedPlatform, version: None }, Vec::new()));
}

#[cfg(not(unix))]
pub fn start_core(_target: &Target) -> Result<(), String> {
    Err("error.unsupportedPlatform".to_string())
}

#[cfg(not(unix))]
pub fn last_lines(_target: &Target, _address: &str) -> Result<String, String> {
    Err("error.unsupportedPlatform".to_string())
}

#[cfg(all(test, unix))]
pub(crate) mod fake_core;
#[cfg(test)]
mod tests;
