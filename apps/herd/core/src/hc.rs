//! herdr-core 的介面：JSON-RPC 2.0，在 Unix socket 上一行一則訊息，協定版本是 1。
//! `hello` 帶 `framed: true` 之後改成訊框，見 `stream`。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// app 支援的溝通方式是第幾代。
pub const GENERATION: u32 = 1;

/// `terminal.list` 的一筆，只取用得到的欄位。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Terminal {
    pub address: String,
    /// 開啟時取的名字。
    #[serde(default)]
    pub name: Option<String>,
    /// 開啟它的終端機。
    #[serde(default)]
    pub parent: Option<String>,
    /// 開啟它的終端機結束時，跟著結束。
    #[serde(default)]
    pub die_with_parent: bool,
    #[serde(default)]
    pub cwd: String,
    /// 開啟時執行的指令。
    #[serde(default)]
    pub argv: Vec<String>,
    /// 開啟時執行的程式。以 `exec` 換成別的程式之後還是同一個。
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub foreground: Option<Foreground>,
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    #[serde(default)]
    pub status: Option<Status>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub turn: u64,
    #[serde(default)]
    pub created_ms: u64,
    #[serde(default)]
    pub cols: u16,
    #[serde(default)]
    pub rows: u16,
}

impl Terminal {
    /// 目前的工作資料夾：前景程式所在的資料夾，問不到時用終端機自己的。
    pub fn folder(&self) -> &str {
        match &self.foreground {
            Some(program) if !program.cwd.is_empty() => &program.cwd,
            _ => &self.cwd,
        }
    }

    /// 前景程式執行時的指令。Pi 會蓋掉自己的參數，只剩空字串，那時看開終端機時的指令；但前景程式要就是那時
    /// 開的那一個，否則是別的程式的指令：使用者可能結束了前一個 agent，又在同一個終端機裡執行別的。
    /// npm 也只剩空字串，但它把整句寫成自己的名稱，沒有少掉什麼。
    pub fn command(&self) -> &[String] {
        let Some(program) = &self.foreground else { return &[] };
        let whole = program.argv.first().is_some_and(|name| name.contains(' '));
        let hidden = !whole && program.argv.iter().skip(1).all(String::is_empty);
        let first = self.pid.is_some() && self.pid == program.pid;
        if hidden && first { &self.argv } else { &program.argv }
    }
}

/// 終端機目前執行的程式。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Foreground {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub argv: Vec<String>,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub pid: Option<u32>,
}

/// 程式自己回報的狀態。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Status {
    pub state: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub msg: Option<String>,
    #[serde(default)]
    pub app: Option<String>,
}

/// socket 的位置：`HC_SOCKET`，再來是 `XDG_STATE_HOME`，最後是家目錄。空字串當成沒設定。
pub fn socket_path(env: impl Fn(&str) -> Option<String>, home: Option<&Path>) -> Option<PathBuf> {
    let set = |key: &str| env(key).filter(|value| !value.is_empty());
    if let Some(socket) = set("HC_SOCKET") {
        return Some(PathBuf::from(socket));
    }
    let state = set("XDG_STATE_HOME").map(PathBuf::from).or_else(|| Some(home?.join(".local/state")))?;
    let session = set("HC_SESSION").unwrap_or_else(|| "default".to_string());
    Some(state.join("herdr-core").join(&session).join(format!("{session}.sock")))
}

/// 呼叫失敗的三種原因，各附一行說明：介面字典的鍵，或系統與核心的原文。
#[derive(Debug)]
pub enum CallError {
    /// 核心回了錯誤。`kind` 是它的分類。
    Rejected { kind: String, message: String },
    /// 有回應，但內容讀不懂。
    Unreadable(String),
    /// 逾時或斷線。
    Broken(String),
}

impl CallError {
    /// 一行說明。
    pub fn message(self) -> String {
        match self {
            CallError::Rejected { message, .. } | CallError::Unreadable(message) | CallError::Broken(message) => message,
        }
    }
}

#[derive(Debug)]
pub struct Hello {
    pub version: Option<String>,
}

#[derive(Debug)]
pub enum HelloError {
    /// 核心拒絕、回應讀不懂、協定版本不同，或缺少需要的方法。
    Incompatible { version: Option<String> },
    /// 沒有回答，或中途斷線。
    Unreachable,
}

#[cfg(unix)]
pub(crate) use unix::{message_of, request, result_of, Conn};

#[cfg(unix)]
mod unix {
    use std::io::{self, BufRead, BufReader, Read, Write};
    use std::os::unix::net::UnixStream;
    use std::path::Path;
    use std::time::Duration;

    use serde_json::{json, Value};

    use super::{CallError, Hello, HelloError, GENERATION};

    const NEEDED: [&str; 12] = [
        "terminal.list",
        "events.subscribe",
        "terminal.read",
        "terminal.attach",
        "terminal.interrupt",
        "terminal.put",
        "terminal.label",
        "terminal.run",
        "terminal.kill",
        "terminal.rm",
        "terminal.send",
        "terminal.get",
    ];
    /// 一則訊息的上限。二十個終端機的清單約 20 KB；超過這個大小就當成連線壞了，不再往記憶體裡讀。
    const MAX_MESSAGE: u64 = 16 << 20;

    /// 一條連線。訂閱之後，這條連線只會收到通知。
    pub struct Conn {
        reader: BufReader<UnixStream>,
        last_id: u64,
    }

    impl Conn {
        pub fn open(socket: &Path, timeout: Duration) -> io::Result<Self> {
            let stream = UnixStream::connect(socket)?;
            stream.set_read_timeout(Some(timeout))?;
            stream.set_write_timeout(Some(timeout))?;
            Ok(Conn { reader: BufReader::new(stream), last_id: 0 })
        }

        /// 同一條連線的另一個把手：改讀取逾時，或從別的執行緒中斷它。
        pub fn stream(&self) -> io::Result<UnixStream> {
            self.reader.get_ref().try_clone()
        }

        pub fn hello(&mut self) -> Result<Hello, HelloError> {
            self.greet(json!({ "generation": GENERATION }))
        }

        /// 改用訊框收送；之後這條連線不再是一行一則訊息。
        pub fn framed(mut self) -> Result<BufReader<UnixStream>, HelloError> {
            self.greet(json!({ "generation": GENERATION, "framed": true }))?;
            Ok(self.reader)
        }

        fn greet(&mut self, params: Value) -> Result<Hello, HelloError> {
            let answer = match self.call("hello", params) {
                Ok(answer) => answer,
                Err(CallError::Broken(_)) => return Err(HelloError::Unreachable),
                Err(_) => return Err(HelloError::Incompatible { version: None }),
            };
            let version = answer["version"].as_str().map(str::to_string);
            let has = |method: &str| answer["methods"].as_array().is_some_and(|all| all.iter().any(|m| m == method));
            if answer["generation"] == GENERATION && NEEDED.into_iter().all(has) {
                Ok(Hello { version })
            } else {
                Err(HelloError::Incompatible { version })
            }
        }

        pub fn call(&mut self, method: &str, params: Value) -> Result<Value, CallError> {
            self.last_id += 1;
            let request = request(self.last_id, method, params);
            self.reader.get_mut().write_all(format!("{request}\n").as_bytes()).map_err(broken)?;
            loop {
                let message = self.next_message()?;
                if message["id"] == self.last_id {
                    return result_of(message).map_err(|error| {
                        let kind = error["data"]["kind"].as_str().unwrap_or_default().to_string();
                        CallError::Rejected { kind, message: message_of(&error) }
                    });
                }
            }
        }

        pub fn next_message(&mut self) -> Result<Value, CallError> {
            let mut line = Vec::new();
            (&mut self.reader).take(MAX_MESSAGE).read_until(b'\n', &mut line).map_err(broken)?;
            if line.last() != Some(&b'\n') {
                return Err(if line.len() as u64 == MAX_MESSAGE {
                    CallError::Unreadable("error.hcMessageTooLong".to_string())
                } else {
                    CallError::Broken("error.hcDisconnected".to_string())
                });
            }
            serde_json::from_slice(&line).map_err(|error| CallError::Unreadable(error.to_string()))
        }
    }

    /// 一個呼叫，JSON-RPC 的格式。
    pub fn request(id: u64, method: &str, params: Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
    }

    /// 一則回應的結果；核心拒絕時是錯誤的內容。
    pub fn result_of(mut answer: Value) -> Result<Value, Value> {
        match answer.get_mut("error") {
            Some(error) => Err(error.take()),
            None => Ok(answer["result"].take()),
        }
    }

    /// 錯誤的一行說明。
    pub fn message_of(error: &Value) -> String {
        error["message"].as_str().unwrap_or_default().to_string()
    }

    fn broken(error: impl std::fmt::Display) -> CallError {
        CallError::Broken(error.to_string())
    }
}

#[cfg(test)]
mod tests;
