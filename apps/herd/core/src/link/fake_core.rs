//! 測試用的假核心：在暫存資料夾裡開 socket，照 herdr-core 的格式回話並記下收到的呼叫。

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::stream::{encode, read_frame, Frame, Kind};

/// 接上終端機之後，那條 framed 連線上的頻道。
pub const ATTACHED: u32 = 7;

pub struct FakeCore {
    dir: tempfile::TempDir,
    pub socket: PathBuf,
    shared: Arc<Mutex<Shared>>,
}

struct Shared {
    running: bool,
    another_generation: bool,
    methods: Vec<&'static str>,
    /// 拒絕的方法，與錯誤的分類。
    refused: Vec<(&'static str, &'static str)>,
    /// 接下來幾次送出時，agent 的畫面還沒靜下來。
    starting: usize,
    terminals: Value,
    screen: String,
    calls: Vec<(String, Value)>,
    streams: Vec<UnixStream>,
    subscribers: Vec<UnixStream>,
    /// 接上終端機的 framed 連線；一次只測一條。
    attached: Option<UnixStream>,
    /// 頻道 0 以外收到的訊框。
    frames: Vec<Frame>,
    refused_attach: Option<&'static str>,
    announces_size: bool,
    size: (u16, u16),
    answers: Vec<(&'static str, Value)>,
    /// 別的終端機已經用掉的名稱。
    names: Vec<String>,
    /// 共用文件的內容與版本，以名稱為鍵；不支援共用文件的核心是 `None`。
    documents: Option<HashMap<String, (u64, Value)>>,
    /// 接下來幾次讀完文件之後，別的程式搶先寫了一次。
    races: usize,
    /// 過一陣子才回答的方法。
    delays: Vec<(&'static str, Duration)>,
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
            methods: vec![
                "hello",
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
            ],
            refused: Vec::new(),
            starting: 0,
            terminals: json!([]),
            screen: String::new(),
            calls: Vec::new(),
            streams: Vec::new(),
            subscribers: Vec::new(),
            attached: None,
            frames: Vec::new(),
            refused_attach: None,
            announces_size: false,
            size: (80, 24),
            answers: Vec::new(),
            names: Vec::new(),
            documents: None,
            races: 0,
            delays: Vec::new(),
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
        self.refuse_as(method, "unavailable");
    }

    /// 拒絕，並附上錯誤的分類。
    pub fn refuse_as(&self, method: &'static str, kind: &'static str) {
        self.shared.lock().unwrap().refused.push((method, kind));
    }

    /// 剛開好的 agent：接下來 `times` 次送出都還在啟動，什麼都沒打。
    pub fn still_starting(&self, times: usize) {
        self.shared.lock().unwrap().starting = times;
    }

    pub fn set_terminals(&self, terminals: Value) {
        self.shared.lock().unwrap().terminals = terminals;
    }

    pub fn set_screen(&self, text: &str) {
        self.shared.lock().unwrap().screen = text.to_string();
    }

    /// 0.1.23 之後的核心：大小改變時自己通知。
    pub fn announce_sizes(&self) {
        self.shared.lock().unwrap().announces_size = true;
    }

    /// 接上時回報的終端機大小。
    pub fn set_size(&self, cols: u16, rows: u16) {
        self.shared.lock().unwrap().size = (cols, rows);
    }

    pub fn refuse_attach(&self, kind: &'static str) {
        self.shared.lock().unwrap().refused_attach = Some(kind);
    }

    /// 某個方法從現在起固定回答這個結果。
    pub fn answer(&self, method: &'static str, result: Value) {
        self.shared.lock().unwrap().answers.push((method, result));
    }

    /// 有別的終端機用了這個名稱。
    pub fn take_name(&self, name: &str) {
        self.shared.lock().unwrap().names.push(name.to_string());
    }

    /// 有共用文件的核心。
    pub fn keep_documents(&self) {
        self.shared.lock().unwrap().documents = Some(HashMap::new());
    }

    /// 接下來 `times` 次讀完文件之後，別的程式搶先寫了一次。
    pub fn race_documents(&self, times: usize) {
        self.shared.lock().unwrap().races = times;
    }

    /// 共用文件現在的內容；沒有寫過是 null。
    pub fn document(&self, name: &str) -> Value {
        let shared = self.shared.lock().unwrap();
        let known = shared.documents.as_ref().and_then(|documents| documents.get(name));
        known.map_or(Value::Null, |(_, value)| value.clone())
    }

    pub fn delay(&self, method: &'static str, by: Duration) {
        self.shared.lock().unwrap().delays.push((method, by));
    }

    pub fn send_frame(&self, channel: u32, kind: Kind, payload: &[u8]) {
        self.send_raw(&encode(channel, kind, payload));
    }

    pub fn send_raw(&self, bytes: &[u8]) {
        self.shared.lock().unwrap().attached.as_ref().unwrap().write_all(bytes).unwrap();
    }

    pub fn attached(&self) -> bool {
        self.shared.lock().unwrap().attached.is_some()
    }

    pub fn frames(&self) -> Vec<Frame> {
        self.shared.lock().unwrap().frames.clone()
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

/// 等到條件成立；五秒內沒有就失敗。
pub fn eventually(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "五秒內沒有發生：{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 會執行假 hc 的測試一次只跑一條。Linux 不能執行還有人開著寫入的檔案，而一條測試正在寫腳本時，
/// 另一條開的子程序會短暫繼承那個寫入代號。
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static RUNNING: Mutex<()> = Mutex::new(());
    RUNNING.lock().unwrap_or_else(|failed| failed.into_inner())
}

/// 在暫存資料夾放一支假的 hc：把參數寫進記錄檔，再做 `body` 的事。
pub fn fake_hc(core: &FakeCore, body: &str) -> (PathBuf, PathBuf) {
    let bin = core.dir().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = core.dir().join("hc.log");
    let hc = bin.join("hc");
    std::fs::write(&hc, format!("#!/bin/sh\necho \"$@\" >> '{}'\n{body}\n", log.display())).unwrap();
    std::fs::set_permissions(&hc, std::fs::Permissions::from_mode(0o755)).unwrap();
    (bin, log)
}

fn serve(stream: UnixStream, shared: Arc<Mutex<Shared>>) {
    shared.lock().unwrap().streams.push(stream.try_clone().unwrap());
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok_and(|read| read > 0) {
        let request: Value = serde_json::from_str(&line).unwrap();
        line.clear();
        let reply = answer(&stream, &shared, &request);
        let wait = shared.lock().unwrap().delays.iter().find(|(name, _)| request["method"] == *name).map(|(_, by)| *by);
        std::thread::sleep(wait.unwrap_or_default());
        if (&stream).write_all(format!("{reply}\n").as_bytes()).is_err() {
            return;
        }
        if request["method"] == "hello" && request["params"]["framed"] == true {
            serve_frames(&mut reader, stream, &shared);
            return;
        }
    }
}

/// `hello` 帶 `framed: true` 之後：頻道 0 照樣回話，其他頻道的訊框記下來。
fn serve_frames(reader: &mut BufReader<UnixStream>, stream: UnixStream, shared: &Mutex<Shared>) {
    while let Ok(frame) = read_frame(reader) {
        if frame.channel != 0 {
            shared.lock().unwrap().frames.push(frame);
            continue;
        }
        let request: Value = serde_json::from_slice(&frame.payload).unwrap();
        let reply = answer(&stream, shared, &request).to_string();
        if (&stream).write_all(&encode(0, Kind::Data, reply.as_bytes())).is_err() {
            break;
        }
    }
    shared.lock().unwrap().attached = None;
}

/// 記下一次呼叫，做出回應。
fn answer(stream: &UnixStream, shared: &Mutex<Shared>, request: &Value) -> Value {
    let method = request["method"].as_str().unwrap().to_string();
    let mut state = shared.lock().unwrap();
    state.calls.push((method.clone(), request["params"].clone()));
    let prepared = state.answers.iter().rev().find(|(name, _)| *name == method).map(|(_, result)| result.clone());
    let refused = state.refused.iter().find(|(name, _)| *name == method).map(|(_, kind)| *kind);
    let answer = match method.as_str() {
        "hello" if state.another_generation => Err(json!({
            "code": -32000, "message": "protocol generation 1 not supported",
            "data": { "kind": "unsupported_generation", "hint": "this core speaks generation 2" },
        })),
        "terminal.run" if state.names.iter().any(|name| request["params"]["name"] == **name) => {
            Err(json!({ "code": -32000, "message": "taken", "data": { "kind": "name_taken" } }))
        }
        "terminal.send" if state.starting > 0 => {
            state.starting -= 1;
            let message = "t18k is still starting: its output has not settled";
            Err(json!({ "code": -32000, "message": message, "data": { "kind": "unavailable", "hint": "nothing was typed" } }))
        }
        _ if refused.is_some() => Err(json!({ "code": -32000, "message": "not now", "data": { "kind": refused } })),
        _ if prepared.is_some() => Ok(prepared.unwrap()),
        "hello" => Ok(json!({ "generation": 1, "version": "0.1.23", "methods": state.methods, "features": [] })),
        // 字串代表整個回應都不是預期的樣子。
        "terminal.list" if state.terminals.is_string() => Ok(state.terminals.clone()),
        "terminal.list" => Ok(json!({ "terminals": state.terminals, "machines": [], "hidden_finished": 0 })),
        "events.subscribe" => {
            state.subscribers.push(stream.try_clone().unwrap());
            Ok(json!({ "seq": 1, "terminals": state.terminals }))
        }
        "terminal.read" => Ok(json!({ "text": state.screen, "complete": true, "how": "screen" })),
        "terminal.attach" => match state.refused_attach {
            Some(kind) => Err(json!({ "code": -32000, "message": "no", "data": { "kind": kind } })),
            None => {
                state.attached = Some(stream.try_clone().unwrap());
                let (cols, rows) = state.size;
                Ok(json!({
                    "channel": ATTACHED, "automatic_input": true, "size_control": state.announces_size,
                    "terminal": { "address": request["params"]["terminal"], "cols": cols, "rows": rows },
                }))
            }
        },
        "doc.get" | "doc.set" if state.documents.is_some() => {
            let raced = method == "doc.get" && state.races > 0;
            state.races -= usize::from(raced);
            let documents = state.documents.as_mut().unwrap();
            let (version, value) = documents.entry(request["params"]["name"].as_str().unwrap().to_string()).or_default();
            let read = json!({ "value": value, "version": version });
            *version += u64::from(raced);
            if method == "doc.get" {
                Ok(read)
            } else if request["params"]["version"] == *version {
                (*version, *value) = (*version + 1, request["params"]["value"].clone());
                Ok(json!({ "version": version }))
            } else {
                Err(json!({ "code": -32000, "message": "stale", "data": { "kind": "conflict" } }))
            }
        }
        _ => Err(json!({ "code": -32601, "message": "method not found" })),
    };
    let mut reply = json!({ "jsonrpc": "2.0", "id": request["id"] });
    match answer {
        Ok(result) => reply["result"] = result,
        Err(error) => reply["error"] = error,
    }
    reply
}
