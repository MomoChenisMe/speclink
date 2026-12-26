//! 和 herdr-core 保持連線：訂閱事件、重讀清單、斷線後接回，以及連不上時分辨原因。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::hc::CallError;
use crate::rows::{self, RowState};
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
    /// 每隔多久讀一次各專案的分支。
    pub branches: Duration,
    pub call: Duration,
    pub silence: Duration,
    /// 傳一句話：hc 最多等使用者的草稿 60 秒。
    pub send: Duration,
    /// 開好多久之後，看它是不是一開就結束了。
    pub start: Duration,
    /// 內容沒有改變時，每隔多久重寫一次給 flockbell 的進度。
    pub progress: Duration,
    /// 剛寫過的標籤多久之後才再寫一次：清單要等下一次重讀才看得到寫好的，寫不進去時也剛好隔這麼久再試。
    pub labels: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            retry: Duration::from_secs(2),
            merge: Duration::from_millis(200),
            refresh: Duration::from_secs(10),
            branches: Duration::from_secs(10),
            call: Duration::from_secs(10),
            silence: Duration::from_secs(40),
            send: Duration::from_secs(70),
            start: Duration::from_secs(3),
            progress: Duration::from_secs(30),
            labels: Duration::from_secs(10),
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

/// 執行中的核心，取自 `server.status`。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CoreStatus {
    pub version: String,
    /// 套件管理程式的名稱；一般安裝時是 null。
    #[serde(default)]
    pub installed_by: Option<String>,
}

/// 送出中斷之後觀察到的結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Interrupted {
    Stopped,
    Exited,
    StillWorking,
    /// 程式沒有回報狀態，看不出有沒有停。
    Unknown,
}

/// 問執行中的核心是哪一版、怎麼安裝的。執行檔可能已經換新，所以不執行 `hc --version`。
pub fn core_status(target: &Target) -> Result<CoreStatus, String> {
    let answer = ask(target, target.timing.call, "server.status", json!({}))?;
    serde_json::from_value(answer).map_err(|error| error.to_string())
}

/// 圖片的大小上限，和 `terminal.put` 相同。
pub const MAX_IMAGE: usize = 8 << 20;
/// 送出中斷後，等多久看它有沒有停。
const INTERRUPT_WAIT: Duration = Duration::from_secs(10);
/// 結束一個程式最多等多久。不理會的程式，hc 約 1 秒後強制結束（0.1.23 實測），電腦很忙時更久。
const KILL_WAIT: Duration = Duration::from_secs(30);

/// 終端機目前的畫面。`lines` 固定是 0：大於 0 時核心會捲動全螢幕程式來讀歷史，
/// 使用者同時在 Herdr 看的畫面就會跳。
pub fn screen(target: &Target, address: &str) -> Result<String, String> {
    let answer = ask(target, target.timing.call, "terminal.read", json!({ "terminal": address, "lines": 0 }))?;
    Ok(answer["text"].as_str().unwrap_or_default().to_string())
}

/// 沒有送進去的原因。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SendError {
    /// agent 在等使用者回答，那句話會變成它的答案。
    Blocked,
    /// 不是指定的狀態。沒有指定時不會發生。
    Busy,
    /// 附一行說明：介面字典的鍵，或核心的原文。
    Failed { reason: String },
}

impl From<String> for SendError {
    fn from(reason: String) -> Self {
        SendError::Failed { reason }
    }
}

/// 剛開好的 agent 畫面一直在動時，最多送這麼多次。hc 每次等 5 秒，開好 10 秒之後就不再等畫面。
const TRIES_WHILE_STARTING: usize = 3;

/// 把一句話交給 agent。hc 會等使用者打完草稿，再貼上並按 Enter。有 `only_if` 時它要停在那裡，狀態不同就不送；
/// hc 的條件分不出「做完」，那時只由呼叫端先看過，再送之前這裡再看一次。
pub fn send(target: &Target, address: &str, text: &str, only_if: Option<RowState>) -> Result<(), SendError> {
    // 只有空白時，送出去等於替使用者按 Enter。
    if text.trim().is_empty() {
        return Err("error.nothingToSend".to_string().into());
    }
    let mut params = json!({ "terminal": address, "text": text });
    if let Some(state) = only_if.filter(|state| *state != RowState::Done) {
        params["if"] = json!(state);
    }
    let send = || call(target, target.timing.send, "terminal.send", params.clone());
    let mut answer = send();
    for _ in 1..TRIES_WHILE_STARTING {
        match &answer {
            // 這個回答保證什麼都沒打，再送不會重複；其他的錯誤不知道有沒有打進去。
            Err(CallError::Rejected { kind, message }) if kind == "unavailable" && message.contains("still starting") => {
                if only_if == Some(RowState::Done) && !is_free(target, address)? {
                    return Err(SendError::Busy);
                }
                answer = send();
            }
            _ => break,
        }
    }
    match answer {
        Ok(_) => Ok(()),
        Err(CallError::Rejected { kind, .. }) if kind == "blocked" => Err(SendError::Blocked),
        Err(CallError::Rejected { kind, .. }) if kind == "status_mismatch" => Err(SendError::Busy),
        Err(error) => Err(error.message().into()),
    }
}

/// 它停著，可以收下一件事。
fn is_free(target: &Target, address: &str) -> Result<bool, String> {
    let terminals = terminals(target).map_err(CallError::message)?;
    let state = terminals.iter().find(|terminal| terminal.address == address).and_then(|terminal| rows::row(terminal).state);
    Ok(matches!(state, Some(RowState::Idle | RowState::Done)))
}

/// 請終端機裡的程式停下來，等到看得出結果或 `INTERRUPT_WAIT` 過去。
pub fn interrupt(target: &Target, address: &str) -> Result<Interrupted, String> {
    let params = json!({ "terminal": address, "timeout": INTERRUPT_WAIT.as_secs() });
    let answer = ask(target, INTERRUPT_WAIT + target.timing.call, "terminal.interrupt", params)?;
    Ok(match answer["outcome"].as_str() {
        Some("stopped") => Interrupted::Stopped,
        Some("exited") => Interrupted::Exited,
        Some("still_working") => Interrupted::StillWorking,
        _ => Interrupted::Unknown,
    })
}

/// 把貼上的圖片存到終端機旁邊，回傳檔案的路徑。檔案由 hc 管理，終端機移除時一起刪除。
pub fn put_image(target: &Target, address: &str, bytes: &[u8]) -> Result<String, String> {
    let name = image_name(bytes).ok_or("error.notImage")?;
    if bytes.len() > MAX_IMAGE {
        return Err("error.imageTooLarge".to_string());
    }
    let params = json!({ "terminal": address, "name": name, "data": BASE64_STANDARD.encode(bytes) });
    let answer = ask(target, target.timing.call, "terminal.put", params)?;
    Ok(answer["path"].as_str().unwrap_or_default().to_string())
}

/// 檔名只由內容決定，不採用剪貼簿給的名稱。
fn image_name(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image.png"),
        [0xff, 0xd8, 0xff, ..] => Some("image.jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image.gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image.webp"),
        _ => None,
    }
}

/// 記下使用者看過這一輪的結果。標籤是 flockbell 公開的約定；`herdr.seen` 是 Herdr 自己的，不寫。
pub fn mark_seen(target: &Target, address: &str, turn: u64) -> Result<(), String> {
    label(target, address, &BTreeMap::from([("flockbell.seen".to_string(), turn.to_string())]))
}

/// 貼上標籤；其他標籤不變。
pub(crate) fn label(target: &Target, address: &str, labels: &BTreeMap<String, String>) -> Result<(), String> {
    ask(target, target.timing.call, "terminal.label", json!({ "terminal": address, "labels": labels })).map(|_| ())
}

/// 結束終端機裡的程式：先請它離開，不理會才強制結束。等到它結束才回來。
pub(crate) fn kill(target: &Target, address: &str) -> Result<(), String> {
    ask(target, KILL_WAIT, "terminal.kill", json!({ "terminal": address })).map(|_| ())
}

/// 移除已經結束的終端機留下的紀錄。
pub(crate) fn remove(target: &Target, address: &str) -> Result<(), String> {
    ask(target, target.timing.call, "terminal.rm", json!({ "terminal": address })).map(|_| ())
}

/// 終端機裡的程式自己以錯誤結束了；被關掉的不算。
pub(crate) fn failed(target: &Target, address: &str) -> Result<bool, String> {
    let terminal = ask(target, target.timing.call, "terminal.get", json!({ "terminal": address }))?;
    Ok(terminal["reason"] == "exited" && terminal["exit_code"] != 0)
}

/// 開一條連線問一件事；失敗時是一行說明。
fn ask(target: &Target, wait: Duration, method: &str, params: Value) -> Result<Value, String> {
    call(target, wait, method, params).map_err(CallError::message)
}

#[cfg(unix)]
pub(crate) use unix::{call, open, terminals};
#[cfg(unix)]
pub use unix::{start, start_core, start_update};

#[cfg(unix)]
mod unix {
    use std::io::{Read, Seek};
    use std::net::Shutdown;
    use std::os::unix::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, ExitStatus, Stdio};
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::thread;
    use std::time::{Duration, Instant};

    use serde::Deserialize;
    use serde_json::{json, Value};

    use super::{Connection, ConnectionState, Target};
    use crate::hc::{CallError, Conn, HelloError, Terminal};
    use crate::programs::find_program;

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
        let mut events = open(target, target.timing.call).map_err(|_| unreachable())?;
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
        let first = terminals(target).map_err(failed)?;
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
            let Ok(terminals) = terminals(target) else { break };
            publish(connected.clone(), terminals);
        }
        let _ = stream.shutdown(Shutdown::Both); // 讓讀事件的執行緒跟著結束
        Ok(())
    }

    /// 心跳與文件（Herdr 存版面用）的通知和終端機無關，不必重讀。
    fn is_about_terminals(message: &Value) -> bool {
        message["method"] != "heartbeat" && message["params"]["type"] != "doc"
    }

    pub fn open(target: &Target, wait: Duration) -> Result<Conn, CallError> {
        let socket = target.socket.as_deref().ok_or_else(|| CallError::Broken("error.hcNoSocket".to_string()))?;
        Conn::open(socket, wait).map_err(|error| CallError::Broken(error.to_string()))
    }

    /// 這台電腦上的終端機；其他機器的（位址是 `machine/t7`）不列。
    pub fn terminals(target: &Target) -> Result<Vec<Terminal>, CallError> {
        #[derive(Deserialize)]
        struct Answer {
            terminals: Vec<Terminal>,
        }
        let answer = open(target, target.timing.call)?.call("terminal.list", json!({}))?;
        let Answer { mut terminals } =
            serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))?;
        terminals.retain(|terminal| !terminal.address.contains('/'));
        Ok(terminals)
    }

    /// 開一條連線問一件事。
    pub fn call(target: &Target, wait: Duration, method: &str, params: Value) -> Result<Value, CallError> {
        open(target, wait)?.call(method, params)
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
        outcome(output.status, &output.stderr)
    }

    /// 開始 `hc update`，回傳等它結束的動作。只有使用者按下按鈕才呼叫。
    ///
    /// app 先結束時它要能做完，所以放在自己的程序群組，錯誤的說明寫到檔案、其他輸出丟掉：
    /// 寫進管線的話，app 一結束管線就斷，它會停在換到一半。
    pub fn start_update(target: &Target) -> Result<impl FnOnce() -> Result<(), String> + Send + 'static, String> {
        let text = |error: std::io::Error| error.to_string();
        let hc = find_hc(target).ok_or("error.hcMissing")?;
        let mut stderr = tempfile::tempfile().map_err(text)?;
        let mut child = Command::new(hc)
            .args(["update", "--json"])
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(stderr.try_clone().map_err(text)?)
            .spawn()
            .map_err(text)?;
        Ok(move || {
            let status = child.wait().map_err(text)?;
            let mut said = Vec::new();
            stderr.rewind().and_then(|()| stderr.read_to_end(&mut said)).map_err(text)?;
            outcome(status, &said)
        })
    }

    /// 一次 hc 指令的結果；失敗時是它寫的原因。
    fn outcome(status: ExitStatus, stderr: &[u8]) -> Result<(), String> {
        if status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(stderr);
        // 什麼都沒寫時（例如被系統強制結束），至少說出是怎麼結束的。
        let Some(line) = stderr.lines().find(|line| !line.trim().is_empty()) else { return Err(status.to_string()) };
        // 輸出不是終端機時，hc 把錯誤寫成一行 JSON。
        let message = serde_json::from_str::<Value>(line).ok().and_then(|v| v["error"]["message"].as_str().map(str::to_string));
        Err(message.unwrap_or_else(|| line.to_string()))
    }

    fn find_hc(target: &Target) -> Option<PathBuf> {
        find_program(&target.hc_dirs, "hc")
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
pub fn start_update(_target: &Target) -> Result<fn() -> Result<(), String>, String> {
    Err("error.unsupportedPlatform".to_string())
}

#[cfg(not(unix))]
pub(crate) fn call(_target: &Target, _wait: Duration, _method: &str, _params: Value) -> Result<Value, CallError> {
    Err(CallError::Broken("error.unsupportedPlatform".to_string()))
}

#[cfg(not(unix))]
pub(crate) fn terminals(_target: &Target) -> Result<Vec<Terminal>, CallError> {
    Err(CallError::Broken("error.unsupportedPlatform".to_string()))
}

#[cfg(all(test, unix))]
pub(crate) mod fake_core;
#[cfg(test)]
mod tests;
