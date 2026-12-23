//! 一個開著的終端機：和 herdr-core 的 framed 連線，收送終端機的原始位元組。
//!
//! 每個訊框是 `[頻道 u32 小端][種類 u8][長度 u32 小端][內容]`。頻道 0 是 JSON-RPC，
//! `terminal.attach` 會回一個新頻道，上面是那個終端機。

use std::io::{self, Read};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

const HEADER: usize = 9;
/// 一個訊框的內容上限，和 herdr-core 相同。
pub const MAX_PAYLOAD: usize = 16 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// 雙向：終端機的位元組；頻道 0 上是 JSON-RPC。
    Data = 0,
    /// 收下了多少位元組（u32 小端），對方可以再送這麼多。
    Credit = 1,
    /// 頻道結束；核心送出時帶 JSON 的原因。
    Close = 2,
    /// 欄數與列數，各 u16 小端。
    Resize = 3,
    /// 1 是取得焦點，0 是失去。
    Focus = 4,
    /// JSON：顏色與每一格的像素大小。
    Facts = 5,
    /// 終端機自動產生的回覆，不算人在打字。
    AutomaticInput = 6,
    /// 核心送來：欄數、列數，各 u16 小端，再一個 u8，最低位是 1 表示大小由這個視窗決定。
    SizeControl = 7,
}

impl Kind {
    const ALL: [Kind; 8] = [
        Kind::Data,
        Kind::Credit,
        Kind::Close,
        Kind::Resize,
        Kind::Focus,
        Kind::Facts,
        Kind::AutomaticInput,
        Kind::SizeControl,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub channel: u32,
    pub kind: Kind,
    pub payload: Vec<u8>,
}

pub fn encode(channel: u32, kind: Kind, payload: &[u8]) -> Vec<u8> {
    let length = payload.len() as u32;
    [&channel.to_le_bytes()[..], &[kind as u8], &length.to_le_bytes(), payload].concat()
}

/// 讀下一個訊框，等到收完整為止。不認得的種類是新版核心加的，略過。
pub fn read_frame(from: &mut impl Read) -> io::Result<Frame> {
    loop {
        let mut header = [0; HEADER];
        from.read_exact(&mut header)?;
        let [c0, c1, c2, c3, kind, l0, l1, l2, l3] = header;
        let length = u32::from_le_bytes([l0, l1, l2, l3]) as usize;
        if length > MAX_PAYLOAD {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "error.hcMessageTooLong"));
        }
        let mut payload = vec![0; length];
        from.read_exact(&mut payload)?;
        if let Some(kind) = Kind::ALL.into_iter().find(|known| *known as u8 == kind) {
            return Ok(Frame { channel: u32::from_le_bytes([c0, c1, c2, c3]), kind, payload });
        }
    }
}

/// 視窗的顏色與每一格的像素大小，核心用它回答程式的查詢。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Display {
    pub bg: String,
    pub fg: String,
    pub cursor: String,
    pub cell: [u32; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Request {
    pub address: String,
    pub cols: u16,
    pub rows: u16,
    pub display: Display,
    /// 使用者正在操作這個畫面。不是的話，接上時不改終端機的大小。
    pub active: bool,
}

/// 收到的事，依發生的順序。位元組以外的送給前端時是 JSON。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Event {
    #[serde(skip)]
    Output(Vec<u8>),
    /// 終端機現在的大小；`leads` 是大小由這個畫面決定。
    Size { cols: u16, rows: u16, leads: bool },
    /// 別的視窗改了大小，而這個版本的核心不會先通知，畫面要重新接上才正確。
    Stale,
    End(End),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "camelCase")]
pub enum End {
    /// 程式結束了。
    Ended,
    /// 連線中斷，終端機可能還在。
    Lost,
    /// 接不上，附一行說明：介面字典的鍵，或核心的原文。
    Failed { message: String },
}

/// 開著的終端機。丟掉它就關閉連線，不影響裡面的程式。
pub struct Stream {
    channel: u32,
    out: Sender<Vec<u8>>,
    seen: Arc<Mutex<Seen>>,
    /// 大小改變時核心會通知（0.1.23 之後的版本）。
    announces_size: bool,
    on_event: Arc<dyn Fn(Event) + Send + Sync>,
    hang_up: Box<dyn Fn() + Send + Sync>,
}

struct Seen {
    live: bool,
    focused: bool,
    size: (u16, u16),
}

impl Stream {
    /// 使用者的輸入。連線已經中斷時拒收，才不會在接回後送出。
    pub fn input(&self, bytes: &[u8]) -> Result<(), String> {
        self.send_bytes(Kind::Data, bytes)
    }

    /// 終端機自動產生的回覆。
    pub fn reply(&self, bytes: &[u8]) -> Result<(), String> {
        self.send_bytes(Kind::AutomaticInput, bytes)
    }

    /// 這個畫面的大小。送出就等於使用者正在操作它，終端機會改成這個大小。
    pub fn resize(&self, cols: u16, rows: u16) {
        if cols == 0 || rows == 0 {
            return;
        }
        self.seen.lock().unwrap().size = (cols, rows);
        self.send(Kind::Resize, &[cols.to_le_bytes(), rows.to_le_bytes()].concat());
    }

    pub fn focus(&self, focused: bool) {
        self.seen.lock().unwrap().focused = focused;
        self.send(Kind::Focus, &[focused.into()]);
    }

    pub fn facts(&self, display: &Display) {
        self.send(Kind::Facts, serde_json::json!(display).to_string().as_bytes());
    }

    /// 前端畫完了這麼多位元組，核心可以再送這麼多。
    pub fn ack(&self, bytes: u32) {
        if bytes > 0 {
            self.send(Kind::Credit, &bytes.to_le_bytes());
        }
    }

    /// 清單上這個終端機的大小。核心不會自己通知時，用它發現別的視窗改了大小。
    pub fn listed_size(&self, cols: u16, rows: u16) {
        let mut seen = self.seen.lock().unwrap();
        // 使用者正在操作這個畫面時，大小由這裡決定；清單只是還沒跟上。
        if self.announces_size || seen.focused || seen.size == (cols, rows) {
            return;
        }
        seen.size = (cols, rows);
        drop(seen);
        (self.on_event)(Event::Stale);
    }

    fn send_bytes(&self, kind: Kind, bytes: &[u8]) -> Result<(), String> {
        if !self.seen.lock().unwrap().live {
            return Err("error.hcDisconnected".to_string());
        }
        for part in bytes.chunks(MAX_PAYLOAD) {
            self.send(kind, part);
        }
        Ok(())
    }

    /// 排進送出的佇列，不等它送完。
    fn send(&self, kind: Kind, payload: &[u8]) {
        let _ = self.out.send(encode(self.channel, kind, payload));
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.seen.lock().unwrap().live = false; // 自己關的，不必再說連線結束
        (self.hang_up)();
    }
}

#[cfg(unix)]
pub use unix::open;

#[cfg(unix)]
mod unix {
    use std::io::{self, BufReader, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::thread;

    use serde_json::{json, Value};

    use super::{encode, read_frame, End, Event, Kind, Request, Seen, Stream};
    use crate::hc::{Conn, HelloError};
    use crate::link::Target;

    /// 打開時帶出的先前輸出，以行計。
    const HISTORY: usize = 2000;

    /// 接上一個終端機。之後收到的事由另一條執行緒依序交給 `on_event`。
    pub fn open(
        target: &Target,
        request: &Request,
        on_event: impl Fn(Event) + Send + Sync + 'static,
    ) -> Result<Stream, End> {
        let lost = |_: io::Error| End::Lost;
        let mut reader = connect(target)?;
        let answer = attach(&mut reader, request)?;
        let channel = answer["channel"].as_u64().unwrap_or_default() as u32;
        let announces_size = answer["size_control"] == true;
        let side = |name: &str| answer["terminal"][name].as_u64().unwrap_or_default() as u16;
        let (cols, rows) = (side("cols"), side("rows"));

        let socket = reader.get_ref().try_clone().map_err(lost)?;
        let mut writer = socket.try_clone().map_err(lost)?;
        socket.set_read_timeout(None).map_err(lost)?; // 終端機可以一直沒有輸出

        let on_event: Arc<dyn Fn(Event) + Send + Sync> = Arc::new(on_event);
        let seen = Arc::new(Mutex::new(Seen { live: true, focused: request.active, size: (cols, rows) }));
        if !announces_size {
            on_event(Event::Size { cols, rows, leads: request.active });
        }

        let (out, queue) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for frame in queue {
                if writer.write_all(&frame).is_err() {
                    let _ = writer.shutdown(Shutdown::Both); // 讓讀的那一條知道斷了
                    return;
                }
            }
        });
        let (reading, listener) = (seen.clone(), on_event.clone());
        thread::spawn(move || {
            let end = follow(&mut reader, channel, &*listener);
            let _ = reader.get_ref().shutdown(Shutdown::Both);
            if std::mem::take(&mut reading.lock().unwrap().live) {
                listener(Event::End(end));
            }
        });

        let hang_up = Box::new(move || {
            let _ = socket.shutdown(Shutdown::Both);
        });
        Ok(Stream { channel, out, seen, announces_size, on_event, hang_up })
    }

    fn connect(target: &Target) -> Result<BufReader<UnixStream>, End> {
        let socket = target.socket.as_deref().ok_or(End::Lost)?;
        let conn = Conn::open(socket, target.timing.call).map_err(|_| End::Lost)?;
        conn.framed().map_err(|error| match error {
            HelloError::Unreachable => End::Lost,
            HelloError::Incompatible { .. } => End::Failed { message: "hc.incompatible".to_string() },
        })
    }

    fn attach(reader: &mut BufReader<UnixStream>, request: &Request) -> Result<Value, End> {
        let call = json!({
            "jsonrpc": "2.0", "id": 1, "method": "terminal.attach",
            "params": {
                "terminal": request.address, "cols": request.cols, "rows": request.rows, "history": HISTORY,
                "display": request.display, "size_control": true, "resumed": !request.active,
            },
        });
        reader.get_mut().write_all(&encode(0, Kind::Data, call.to_string().as_bytes())).map_err(|_| End::Lost)?;
        // 新頻道的訊框一定在這個回應之後。
        let reply = read_frame(reader).map_err(|_| End::Lost)?;
        let mut reply: Value =
            serde_json::from_slice(&reply.payload).map_err(|error| End::Failed { message: error.to_string() })?;
        let Some(error) = reply.get("error") else { return Ok(reply["result"].take()) };
        Err(match error["data"]["kind"].as_str() {
            Some("finished" | "not_found") => End::Ended,
            Some("unavailable") => End::Lost, // 終端機正在恢復，等一下再試
            _ => End::Failed { message: error["message"].as_str().unwrap_or_default().to_string() },
        })
    }

    /// 把收到的訊框交給 `on_event`，直到結束。
    fn follow(reader: &mut BufReader<UnixStream>, channel: u32, on_event: &dyn Fn(Event)) -> End {
        loop {
            let frame = match read_frame(reader) {
                Ok(frame) => frame,
                Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                    return End::Failed { message: error.to_string() };
                }
                Err(_) => return End::Lost,
            };
            if frame.channel != channel {
                continue;
            }
            match (frame.kind, &frame.payload[..]) {
                (Kind::Data, _) => on_event(Event::Output(frame.payload)),
                (Kind::SizeControl, &[c0, c1, r0, r1, flags]) => on_event(Event::Size {
                    cols: u16::from_le_bytes([c0, c1]),
                    rows: u16::from_le_bytes([r0, r1]),
                    leads: flags & 1 == 1,
                }),
                (Kind::Close, reason) => {
                    // 沒有結束時間的是終端機還在、只是要重新接上。
                    let reason: Value = serde_json::from_slice(reason).unwrap_or_default();
                    return if reason["finished_ms"].is_number() { End::Ended } else { End::Lost };
                }
                _ => {}
            }
        }
    }
}

/// Windows 的 hc 用另一種管道，這裡還沒接。
#[cfg(not(unix))]
pub fn open(
    _target: &crate::link::Target,
    _request: &Request,
    _on_event: impl Fn(Event) + Send + Sync + 'static,
) -> Result<Stream, End> {
    Err(End::Failed { message: "error.unsupportedPlatform".to_string() })
}

#[cfg(test)]
mod tests;
