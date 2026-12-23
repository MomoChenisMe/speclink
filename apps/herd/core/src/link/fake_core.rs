//! 測試用的假核心：在暫存資料夾裡開 socket，照 herdr-core 的格式回話並記下收到的呼叫。

use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

pub struct FakeCore {
    dir: tempfile::TempDir,
    pub socket: PathBuf,
    shared: Arc<Mutex<Shared>>,
}

struct Shared {
    running: bool,
    another_generation: bool,
    methods: Vec<&'static str>,
    refused: Vec<&'static str>,
    terminals: Value,
    screen: String,
    calls: Vec<(String, Value)>,
    streams: Vec<UnixStream>,
    subscribers: Vec<UnixStream>,
}

impl FakeCore {
    pub fn start() -> Self {
        let core = Self::stopped();
        core.listen();
        core
    }

    /// socket 還不存在。
    pub fn stopped() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let shared = Shared {
            running: false,
            another_generation: false,
            methods: vec!["hello", "terminal.list", "events.subscribe", "terminal.read"],
            refused: Vec::new(),
            terminals: json!([]),
            screen: String::new(),
            calls: Vec::new(),
            streams: Vec::new(),
            subscribers: Vec::new(),
        };
        FakeCore { dir, socket, shared: Arc::new(Mutex::new(shared)) }
    }

    pub fn listen(&self) {
        let listener = UnixListener::bind(&self.socket).unwrap();
        self.shared.lock().unwrap().running = true;
        let shared = self.shared.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let stream = stream.unwrap();
                if !shared.lock().unwrap().running {
                    return;
                }
                let shared = shared.clone();
                std::thread::spawn(move || serve(stream, shared));
            }
        });
    }

    /// 核心停止：不再接受連線，現有的連線全部中斷。
    pub fn stop(&self) {
        let mut shared = self.shared.lock().unwrap();
        shared.running = false;
        shared.subscribers.clear();
        for stream in shared.streams.drain(..) {
            let _ = stream.shutdown(Shutdown::Both);
        }
        drop(shared);
        let _ = UnixStream::connect(&self.socket); // 喚醒 accept，讓 listener 收掉
        std::fs::remove_file(&self.socket).unwrap();
    }

    pub fn dir(&self) -> &std::path::Path {
        self.dir.path()
    }

    pub fn speak_another_generation(&self) {
        self.shared.lock().unwrap().another_generation = true;
    }

    pub fn drop_method(&self, name: &str) {
        self.shared.lock().unwrap().methods.retain(|m| *m != name);
    }

    /// `hello` 照樣說有這個方法，呼叫時卻回錯誤。
    pub fn refuse(&self, method: &'static str) {
        self.shared.lock().unwrap().refused.push(method);
    }

    pub fn set_terminals(&self, terminals: Value) {
        self.shared.lock().unwrap().terminals = terminals;
    }

    pub fn set_screen(&self, text: &str) {
        self.shared.lock().unwrap().screen = text.to_string();
    }

    /// 送一則通知給每個訂閱者；`kind` 是事件的種類。
    pub fn notify(&self, method: &str, kind: &str) {
        let line = format!("{}\n", json!({ "jsonrpc": "2.0", "method": method, "params": { "seq": 1, "type": kind } }));
        for mut subscriber in self.shared.lock().unwrap().subscribers.iter() {
            let _ = subscriber.write_all(line.as_bytes());
        }
    }

    pub fn subscribed(&self) -> bool {
        !self.shared.lock().unwrap().subscribers.is_empty()
    }

    /// 某個方法每次被呼叫時的參數。
    pub fn calls(&self, method: &str) -> Vec<Value> {
        let shared = self.shared.lock().unwrap();
        shared.calls.iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }

    pub fn methods_called(&self) -> Vec<String> {
        self.shared.lock().unwrap().calls.iter().map(|(m, _)| m.clone()).collect()
    }
}

fn serve(stream: UnixStream, shared: Arc<Mutex<Shared>>) {
    shared.lock().unwrap().streams.push(stream.try_clone().unwrap());
    for line in BufReader::new(stream.try_clone().unwrap()).lines() {
        let Ok(line) = line else { return };
        let request: Value = serde_json::from_str(&line).unwrap();
        let method = request["method"].as_str().unwrap().to_string();
        let mut state = shared.lock().unwrap();
        state.calls.push((method.clone(), request["params"].clone()));
        let answer = match method.as_str() {
            "hello" if state.another_generation => Err(json!({
                "code": -32000, "message": "protocol generation 1 not supported",
                "data": { "kind": "unsupported_generation", "hint": "this core speaks generation 2" },
            })),
            refused if state.refused.contains(&refused) => {
                Err(json!({ "code": -32000, "message": "not now", "data": { "kind": "unavailable" } }))
            }
            "hello" => Ok(json!({ "generation": 1, "version": "0.1.23", "methods": state.methods, "features": [] })),
            // 字串代表整個回應都不是預期的樣子。
            "terminal.list" if state.terminals.is_string() => Ok(state.terminals.clone()),
            "terminal.list" => Ok(json!({ "terminals": state.terminals, "machines": [], "hidden_finished": 0 })),
            "events.subscribe" => {
                state.subscribers.push(stream.try_clone().unwrap());
                Ok(json!({ "seq": 1, "terminals": state.terminals }))
            }
            "terminal.read" => Ok(json!({ "text": state.screen, "complete": true, "how": "screen" })),
            _ => Err(json!({ "code": -32601, "message": "method not found" })),
        };
        let mut reply = json!({ "jsonrpc": "2.0", "id": request["id"] });
        match answer {
            Ok(result) => reply["result"] = result,
            Err(error) => reply["error"] = error,
        }
        if (&stream).write_all(format!("{reply}\n").as_bytes()).is_err() {
            return;
        }
    }
}
