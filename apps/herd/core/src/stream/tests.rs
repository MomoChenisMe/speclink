use super::*;

/// 一次只給一個位元組，像訊框被切成好幾段收到。
struct OneByOne<'a>(&'a [u8]);

impl Read for OneByOne<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let count = into.len().min(self.0.len()).min(1);
        into[..count].copy_from_slice(&self.0[..count]);
        self.0 = &self.0[count..];
        Ok(count)
    }
}

#[test]
fn every_kind_has_its_number_on_the_wire() {
    let kinds = [
        (Kind::Data, 0),
        (Kind::Credit, 1),
        (Kind::Close, 2),
        (Kind::Resize, 3),
        (Kind::Focus, 4),
        (Kind::Facts, 5),
        (Kind::AutomaticInput, 6),
        (Kind::SizeControl, 7),
    ];
    for (kind, number) in kinds {
        let bytes = encode(0x0102_0304, kind, b"ab");
        assert_eq!(bytes, [4, 3, 2, 1, number, 2, 0, 0, 0, b'a', b'b'], "{kind:?}");
        let frame = read_frame(&mut bytes.as_slice()).unwrap();
        assert_eq!(frame, Frame { channel: 0x0102_0304, kind, payload: b"ab".to_vec() });
    }
}

#[test]
fn frames_that_arrive_in_pieces_are_put_together() {
    let bytes = [encode(1, Kind::Data, "中文".as_bytes()), encode(1, Kind::Close, b""), encode(2, Kind::Data, b"x")].concat();
    let mut from = OneByOne(&bytes);
    let mut next = || {
        let frame = read_frame(&mut from).unwrap();
        (frame.channel, frame.kind, frame.payload)
    };
    assert_eq!(next(), (1, Kind::Data, "中文".as_bytes().to_vec()));
    assert_eq!(next(), (1, Kind::Close, vec![]));
    assert_eq!(next(), (2, Kind::Data, b"x".to_vec()));
    assert_eq!(read_frame(&mut from).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn a_frame_over_the_limit_is_refused_before_it_is_read() {
    let header = |length: usize| [&[1, 0, 0, 0, 0][..], &(length as u32).to_le_bytes()].concat();
    let refused = |length| read_frame(&mut header(length).as_slice()).unwrap_err().kind();
    assert_eq!(refused(MAX_PAYLOAD + 1), io::ErrorKind::InvalidData);
    assert_eq!(refused(MAX_PAYLOAD), io::ErrorKind::UnexpectedEof, "剛好到上限的照讀");
}

#[test]
fn a_kind_from_a_newer_core_is_skipped() {
    let bytes = [&[1, 0, 0, 0, 8, 1, 0, 0, 0, b'?'][..], &encode(1, Kind::Data, b"x")].concat();
    assert_eq!(read_frame(&mut bytes.as_slice()).unwrap().payload, b"x");
}

#[test]
fn events_reach_the_window_as_json() {
    let json = |event: Event| serde_json::to_value(event).unwrap();
    assert_eq!(
        json(Event::Size { size: Size { cols: 80, rows: 24 }, leads: true }),
        serde_json::json!({ "kind": "size", "cols": 80, "rows": 24, "leads": true })
    );
    assert_eq!(json(Event::Stale), serde_json::json!({ "kind": "stale" }));
    assert_eq!(json(Event::End(End::Lost)), serde_json::json!({ "kind": "end", "reason": "lost" }));
    let failed = Event::End(End::Failed { message: "not now".into() });
    assert_eq!(json(failed), serde_json::json!({ "kind": "end", "reason": "failed", "message": "not now" }));
}

#[test]
fn the_window_asks_with_json() {
    let asked = serde_json::json!({
        "address": "t17p", "cols": 80, "rows": 24, "active": true,
        "display": { "bg": "#ffffff", "fg": "#1f2328", "cursor": "#1f2328", "cell": [17, 37] },
    });
    let display = Display { bg: "#ffffff".into(), fg: "#1f2328".into(), cursor: "#1f2328".into(), cell: [17, 37] };
    let expected = Request { address: "t17p".into(), size: Size { cols: 80, rows: 24 }, display, active: true };
    assert_eq!(serde_json::from_value::<Request>(asked).unwrap(), expected);
}

#[cfg(unix)]
mod with_a_core {
    use std::sync::mpsc::{channel, Receiver};
    use std::time::Duration;

    use serde_json::{json, Value};

    use super::super::*;
    use crate::link::fake_core::{eventually, FakeCore, ATTACHED};
    use crate::link::{Target, Timing};

    const WAIT: Duration = Duration::from_secs(5);

    fn target(core: &FakeCore) -> Target {
        Target { socket: Some(core.socket.clone()), hc_dirs: vec![], timing: Timing::default() }
    }

    fn display() -> Display {
        Display { bg: "#ffffff".into(), fg: "#1f2328".into(), cursor: "#1f2328".into(), cell: [17, 37] }
    }

    fn request() -> Request {
        Request { address: "t17p".into(), size: Size { cols: 80, rows: 24 }, display: display(), active: true }
    }

    fn attach(core: &FakeCore, request: &Request) -> Result<(Stream, Receiver<Event>), End> {
        let (tx, rx) = channel();
        let stream = open(&target(core), request, move |event| {
            let _ = tx.send(event);
        })?;
        Ok((stream, rx))
    }

    /// 接上一個大小會由核心通知的終端機。
    fn attached(core: &FakeCore) -> (Stream, Receiver<Event>) {
        core.announce_sizes();
        attach(core, &request()).unwrap()
    }

    fn next(rx: &Receiver<Event>) -> Event {
        rx.recv_timeout(WAIT).expect("五秒內沒有收到")
    }

    /// 等核心收到這麼多個訊框。
    fn received(core: &FakeCore, count: usize) -> Vec<(Kind, Vec<u8>)> {
        eventually("收到訊框", || core.frames().len() >= count);
        core.frames().into_iter().map(|frame| (frame.kind, frame.payload)).collect()
    }

    #[test]
    fn opening_asks_for_a_framed_connection_and_two_thousand_lines_of_history() {
        let core = FakeCore::start();
        let _open = attached(&core);
        assert_eq!(core.calls("hello")[0]["framed"], true);
        let asked = json!({
            "terminal": "t17p", "cols": 80, "rows": 24, "history": 2000,
            "display": { "bg": "#ffffff", "fg": "#1f2328", "cursor": "#1f2328", "cell": [17, 37] },
            "size_control": true, "resumed": false,
        });
        assert_eq!(core.calls("terminal.attach"), [asked]);
    }

    #[test]
    fn a_window_in_the_background_joins_without_taking_the_size() {
        let core = FakeCore::start();
        let _open = attach(&core, &Request { active: false, ..request() }).unwrap();
        assert_eq!(core.calls("terminal.attach")[0]["resumed"], true);
    }

    #[test]
    fn output_arrives_as_the_same_bytes_in_order() {
        let core = FakeCore::start();
        let (_stream, rx) = attached(&core);
        let text = "把匯出改成背景執行".as_bytes();
        let (front, back) = text.split_at(4); // 切在一個字的中間
        core.send_frame(ATTACHED, Kind::Data, front);
        core.send_frame(ATTACHED + 1, Kind::Data, b"another channel");
        core.send_frame(ATTACHED, Kind::Data, back);
        assert_eq!(next(&rx), Event::Output(front.to_vec()));
        assert_eq!(next(&rx), Event::Output(back.to_vec()));
    }

    #[test]
    fn what_the_window_sends_arrives_in_order() {
        let core = FakeCore::start();
        let (stream, _rx) = attached(&core);
        for key in ["1", "\r", "中"] {
            stream.input(key.as_bytes()).unwrap();
        }
        stream.reply(b"\x1b[?1;2c").unwrap();
        stream.resize(Size { cols: 100, rows: 300 });
        stream.focus(true);
        stream.focus(false);
        stream.ack(70_000);
        stream.facts(&Display { bg: "#000000".into(), ..display() });
        let frames = received(&core, 9);
        assert_eq!(
            frames[..8],
            [
                (Kind::Data, b"1".to_vec()),
                (Kind::Data, b"\r".to_vec()),
                (Kind::Data, "中".as_bytes().to_vec()),
                (Kind::AutomaticInput, b"\x1b[?1;2c".to_vec()),
                (Kind::Resize, vec![100, 0, 44, 1]),
                (Kind::Focus, vec![1]),
                (Kind::Focus, vec![0]),
                (Kind::Credit, 70_000_u32.to_le_bytes().to_vec()),
            ]
        );
        assert_eq!(frames[8].0, Kind::Facts);
        let facts: Value = serde_json::from_slice(&frames[8].1).unwrap();
        assert_eq!(facts, json!({ "bg": "#000000", "fg": "#1f2328", "cursor": "#1f2328", "cell": [17, 37] }));
    }

    #[test]
    fn nothing_is_sent_for_an_empty_input_or_a_window_without_a_size() {
        let core = FakeCore::start();
        let (stream, _rx) = attached(&core);
        stream.input(b"").unwrap();
        stream.resize(Size { cols: 0, rows: 24 });
        stream.resize(Size { cols: 80, rows: 0 });
        stream.ack(0);
        stream.input(b"x").unwrap();
        assert_eq!(received(&core, 1), [(Kind::Data, b"x".to_vec())]);
    }

    #[test]
    fn the_end_says_whether_the_program_is_gone() {
        let exited = json!({ "reason": "exited", "exit_code": 0, "signal": null, "finished_ms": 1_798_033_713_095_u64 });
        let kept = json!({ "reason": "signaled", "exit_code": null, "signal": 9, "finished_ms": null });
        for (reason, end) in [(exited.to_string(), End::Ended), (kept.to_string(), End::Lost), (String::new(), End::Lost)] {
            let core = FakeCore::start();
            let (_stream, rx) = attached(&core);
            core.send_frame(ATTACHED, Kind::Data, b"bye");
            core.send_frame(ATTACHED, Kind::Close, reason.as_bytes());
            assert_eq!([next(&rx), next(&rx)], [Event::Output(b"bye".to_vec()), Event::End(end)], "{reason}");
        }
    }

    #[test]
    fn a_core_that_goes_away_loses_the_connection() {
        let core = FakeCore::start();
        let (stream, rx) = attached(&core);
        core.stop();
        assert_eq!(next(&rx), Event::End(End::Lost));
        assert_eq!(stream.input("刪除".as_bytes()), Err("error.hcDisconnected".to_string()));
        assert_eq!(stream.reply(b"\x1b[0n"), Err("error.hcDisconnected".to_string()));
        assert_eq!(rx.recv_timeout(Duration::from_millis(100)).ok(), None, "結束只說一次");
    }

    #[test]
    fn an_oversized_frame_ends_the_connection() {
        let core = FakeCore::start();
        let (_stream, rx) = attached(&core);
        core.send_raw(&[&[ATTACHED as u8, 0, 0, 0, 0][..], &u32::MAX.to_le_bytes()].concat());
        assert_eq!(next(&rx), Event::End(End::Failed { message: "error.hcMessageTooLong".into() }));
    }

    #[test]
    fn a_terminal_that_cannot_be_opened_says_why() {
        let cases = [
            ("finished", End::Ended),
            ("not_found", End::Ended),
            ("unavailable", End::Lost),
            ("needs_framed", End::Failed { message: "no".into() }),
        ];
        for (kind, end) in cases {
            let core = FakeCore::start();
            core.refuse_attach(kind);
            assert_eq!(attach(&core, &request()).err(), Some(end), "{kind}");
        }
        assert_eq!(attach(&FakeCore::stopped(), &request()).err(), Some(End::Lost));
    }

    #[test]
    fn dropping_the_stream_hangs_up_quietly() {
        let core = FakeCore::start();
        let (stream, rx) = attached(&core);
        drop(stream);
        eventually("關閉連線", || !core.attached());
        assert_eq!(rx.recv_timeout(WAIT).ok(), None, "自己關掉的不是中斷");
    }

    #[test]
    fn a_core_that_announces_sizes_says_which_window_decides() {
        let core = FakeCore::start();
        let (stream, rx) = attached(&core);
        core.send_frame(ATTACHED, Kind::SizeControl, &[200, 0, 60, 0, 0]);
        core.send_frame(ATTACHED, Kind::SizeControl, &[80, 0, 24, 0, 1]);
        assert_eq!(next(&rx), Event::Size { size: Size { cols: 200, rows: 60 }, leads: false });
        assert_eq!(next(&rx), Event::Size { size: Size { cols: 80, rows: 24 }, leads: true });
        stream.listed_size(Size { cols: 200, rows: 60 });
        assert_eq!(rx.recv_timeout(Duration::from_millis(50)).ok(), None, "已經會通知，不看清單");
    }

    #[test]
    fn an_older_core_gives_the_size_when_opening_and_through_the_list() {
        let core = FakeCore::start();
        core.set_size(200, 60);
        let (stream, rx) = attach(&core, &Request { active: false, ..request() }).unwrap();
        assert_eq!(next(&rx), Event::Size { size: Size { cols: 200, rows: 60 }, leads: false });

        stream.listed_size(Size { cols: 200, rows: 60 });
        stream.focus(true);
        stream.resize(Size { cols: 90, rows: 30 });
        stream.listed_size(Size { cols: 200, rows: 60 }); // 清單還沒跟上自己剛改的大小
        stream.listed_size(Size { cols: 90, rows: 30 });
        stream.focus(false);
        stream.listed_size(Size { cols: 90, rows: 30 });
        assert_eq!(rx.recv_timeout(Duration::from_millis(50)).ok(), None);

        stream.listed_size(Size { cols: 200, rows: 60 });
        assert_eq!(next(&rx), Event::Stale);
        stream.listed_size(Size { cols: 200, rows: 60 });
        assert_eq!(rx.recv_timeout(Duration::from_millis(50)).ok(), None, "同一次改變只說一次");
    }
}
