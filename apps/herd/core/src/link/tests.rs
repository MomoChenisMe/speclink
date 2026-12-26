#[cfg(unix)]
use std::path::Path;

use super::*;
#[cfg(unix)]
use crate::programs::search_dirs;

#[cfg(unix)]
#[test]
fn hc_is_looked_up_on_path_then_in_the_places_a_finder_launch_cannot_see() {
    // 相對的項目不算：它會指到 app 目前的資料夾。
    let path = std::env::join_paths(["/usr/bin", "bin", "/bin"]).unwrap();
    let expected: Vec<PathBuf> =
        ["/usr/bin", "/bin", "/home/dev/.local/bin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from).into();
    assert_eq!(search_dirs(Some(&path), Some(Path::new("/home/dev"))), expected);
}

/// 規格寫明的時限靠這幾個值；其他測試都用縮短的。
#[test]
fn the_app_waits_as_long_as_the_specs_say() {
    let Timing { retry, merge, refresh, branches, call, silence, send, start, progress, labels } = Timing::default();
    let waits = [retry, merge, refresh, branches, call, silence, send, start, progress, labels];
    let expected = [2_000, 200, 10_000, 10_000, 10_000, 40_000, 70_000, 3_000, 30_000, 10_000];
    assert_eq!(waits.map(|wait| wait.as_millis()), expected);
}

#[cfg(not(unix))]
#[test]
fn windows_reports_an_unsupported_platform() {
    let (tx, rx) = std::sync::mpsc::channel();
    start(Target::default(), move |connection, terminals| tx.send((connection.state, terminals.len())).unwrap());
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), (ConnectionState::UnsupportedPlatform, 0));
}

#[cfg(unix)]
mod with_a_core {
    use std::ffi::OsStr;
    use std::sync::mpsc::{channel, Receiver};
    use std::time::Instant;

    use base64::prelude::{Engine, BASE64_STANDARD as BASE64};
    use serde_json::json;

    use super::super::fake_core::{eventually, fake_hc, one_at_a_time, FakeCore};
    use super::super::*;
    use crate::hc::Terminal;
    use crate::programs::search_dirs;
    use crate::rows::RowState;

    /// 重試與合併縮短，定時重讀拉長到不會發生，讓每條測試只看到自己觸發的重讀。
    const FAST: Timing = Timing {
        retry: Duration::from_millis(50),
        merge: Duration::from_millis(200),
        refresh: Duration::from_secs(60),
        branches: Duration::from_secs(60),
        call: Duration::from_secs(5),
        silence: Duration::from_secs(60),
        send: Duration::from_secs(5),
        start: Duration::ZERO,
        progress: Duration::ZERO,
        labels: Duration::ZERO,
    };

    type Published = Receiver<(Connection, Vec<Terminal>)>;

    fn target(core: &FakeCore) -> Target {
        Target { socket: Some(core.socket.clone()), hc_dirs: vec![], timing: FAST }
    }

    fn follow(target: Target) -> Published {
        let (tx, rx) = channel();
        start(target, move |connection, terminals| {
            let _ = tx.send((connection, terminals));
        });
        rx
    }

    /// 等到符合條件的一次發布；五秒內沒有就失敗。
    fn wait_for(rx: &Published, wanted: impl Fn(&Connection, &[Terminal]) -> bool) -> (Connection, Vec<Terminal>) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let (connection, terminals) = rx.recv_timeout(left).expect("五秒內沒有等到預期的狀態");
            if wanted(&connection, &terminals) {
                return (connection, terminals);
            }
        }
    }

    fn terminal(address: &str) -> serde_json::Value {
        json!({ "address": address, "cwd": "/work/acme-web", "created_ms": 1 })
    }

    fn addresses(terminals: &[Terminal]) -> Vec<&str> {
        terminals.iter().map(|t| t.address.as_str()).collect()
    }

    #[test]
    fn connects_and_lists_the_terminals() {
        let core = FakeCore::start();
        core.set_terminals(json!([terminal("t1"), terminal("t2")]));
        let (connection, terminals) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection, Connection { state: ConnectionState::Connected, version: Some("0.1.23".into()) });
        assert_eq!(addresses(&terminals), ["t1", "t2"]);
    }

    #[test]
    fn terminals_on_other_machines_are_left_out() {
        let core = FakeCore::start();
        core.set_terminals(json!([terminal("t1"), terminal("rohan/t7")]));
        let (_, terminals) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(addresses(&terminals), ["t1"]);
    }

    #[test]
    fn three_events_within_the_merge_window_reread_the_list_once() {
        let core = FakeCore::start();
        let rx = follow(target(&core));
        wait_for(&rx, |c, _| c.state == ConnectionState::Connected);
        core.set_terminals(json!([terminal("t1")]));
        let before = core.calls("terminal.list").len();
        for kind in ["status", "labels", "title"] {
            core.notify("event", kind);
        }
        wait_for(&rx, |_, terminals| terminals.len() == 1);
        std::thread::sleep(FAST.merge * 2);
        assert_eq!(core.calls("terminal.list").len(), before + 1);
    }

    #[test]
    fn news_that_is_not_about_terminals_does_not_reread_the_list() {
        let core = FakeCore::start();
        let rx = follow(target(&core));
        wait_for(&rx, |c, _| c.state == ConnectionState::Connected);
        let before = core.calls("terminal.list").len();
        core.notify("heartbeat", "");
        core.notify("event", "doc");
        std::thread::sleep(FAST.merge * 2);
        assert_eq!(core.calls("terminal.list").len(), before);
    }

    #[test]
    fn the_list_is_reread_on_a_timer_without_any_event() {
        let core = FakeCore::start();
        let timing = Timing { refresh: Duration::from_millis(50), ..FAST };
        let rx = follow(Target { timing, ..target(&core) });
        wait_for(&rx, |c, _| c.state == ConnectionState::Connected);
        core.set_terminals(json!([{ "address": "t1", "cwd": "/work/acme-api" }]));
        let (_, terminals) = wait_for(&rx, |_, terminals| !terminals.is_empty());
        assert_eq!(terminals[0].cwd, "/work/acme-api");
    }

    #[test]
    fn a_restarted_core_is_picked_up_with_a_fresh_list() {
        let core = FakeCore::start();
        core.set_terminals(json!([terminal("t1"), terminal("t2")]));
        let rx = follow(target(&core));
        wait_for(&rx, |_, terminals| terminals.len() == 2);

        core.stop();
        let (_, terminals) = wait_for(&rx, |c, _| c.state != ConnectionState::Connected);
        assert!(terminals.is_empty(), "斷線時不留舊的清單");

        core.set_terminals(json!([terminal("t2")]));
        core.listen();
        let (_, terminals) = wait_for(&rx, |c, _| c.state == ConnectionState::Connected);
        assert_eq!(addresses(&terminals), ["t2"], "斷線期間結束的 t1 不該出現");
    }

    #[test]
    fn a_core_that_goes_silent_counts_as_disconnected() {
        let core = FakeCore::start();
        let timing = Timing { silence: Duration::from_millis(100), ..FAST };
        let _rx = follow(Target { timing, ..target(&core) });
        eventually("重新訂閱", || core.calls("events.subscribe").len() >= 2);
    }

    #[test]
    fn without_hc_the_state_is_not_installed() {
        let core = FakeCore::stopped();
        let (connection, _) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection, Connection { state: ConnectionState::NotInstalled, version: None });
    }

    #[test]
    fn hc_outside_path_but_in_the_home_folder_means_not_running() {
        let core = FakeCore::stopped();
        let (_, log) = fake_hc(&core, "");
        let home = core.dir().join("home");
        std::fs::create_dir_all(home.join(".local")).unwrap();
        std::fs::rename(core.dir().join("bin"), home.join(".local/bin")).unwrap();
        let hc_dirs = search_dirs(Some(OsStr::new("/nonexistent")), Some(&home));
        let rx = follow(Target { hc_dirs, ..target(&core) });
        let (connection, _) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection.state, ConnectionState::NotRunning);

        // 停留期間一直重試，但不執行 hc：hc 指令會把使用者停掉的核心叫起來。
        std::thread::sleep(FAST.retry * 6);
        assert!(!log.exists(), "停留期間不該執行 hc");
    }

    #[test]
    fn another_protocol_generation_is_incompatible() {
        let core = FakeCore::start();
        core.speak_another_generation();
        let (connection, terminals) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection, Connection { state: ConnectionState::Incompatible, version: None });
        assert!(terminals.is_empty());
    }

    #[test]
    fn a_missing_method_is_incompatible_and_names_the_version() {
        let core = FakeCore::start();
        core.drop_method("terminal.read");
        let (connection, _) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection, Connection { state: ConnectionState::Incompatible, version: Some("0.1.23".into()) });
    }

    #[test]
    fn a_list_the_app_cannot_use_is_incompatible_and_names_the_version() {
        let numbered = json!([{ "address": 7 }]);
        let cases: [(&str, fn(&FakeCore, serde_json::Value)); 3] = [
            ("一筆終端機的欄位換了型別", |core, numbered| core.set_terminals(numbered)),
            ("整個回應換了樣子", |core, _| core.set_terminals(json!("nothing"))),
            ("被核心拒絕", |core, _| core.refuse("terminal.list")),
        ];
        for (what, prepare) in cases {
            let core = FakeCore::start();
            prepare(&core, numbered.clone());
            let (connection, terminals) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).expect(what);
            let expected = Connection { state: ConnectionState::Incompatible, version: Some("0.1.23".into()) };
            assert_eq!((connection, terminals.len()), (expected, 0), "{what}");
        }
    }

    #[test]
    fn a_core_that_refuses_the_subscription_is_incompatible() {
        let core = FakeCore::start();
        core.refuse("events.subscribe");
        let (connection, _) = follow(target(&core)).recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(connection, Connection { state: ConnectionState::Incompatible, version: Some("0.1.23".into()) });
    }

    #[test]
    fn a_list_that_becomes_unreadable_does_not_leave_the_old_one_on_screen() {
        let core = FakeCore::start();
        core.set_terminals(json!([terminal("t1")]));
        let rx = follow(target(&core));
        wait_for(&rx, |_, terminals| terminals.len() == 1);
        core.set_terminals(json!([{ "address": 7 }]));
        core.notify("event", "status");
        let (_, terminals) = wait_for(&rx, |c, _| c.state == ConnectionState::Incompatible);
        assert!(terminals.is_empty());
    }

    /// `hc server start` 會把 app 自己的環境交給核心，從 Finder 打開時 PATH 裡沒有 claude；
    /// 一般的指令叫醒核心時，hc 會改用使用者的登入環境。
    #[test]
    fn starting_the_core_uses_a_command_that_takes_the_login_environment() {
        let _alone = one_at_a_time();
        let core = FakeCore::stopped();
        let (bin, log) = fake_hc(&core, "");
        start_core(&Target { hc_dirs: vec![bin], ..target(&core) }).unwrap();
        assert_eq!(std::fs::read_to_string(log).unwrap(), "ls\n");
    }

    #[test]
    fn a_failed_start_returns_the_first_line_hc_wrote() {
        let _alone = one_at_a_time();
        let core = FakeCore::stopped();
        let json_line = r#"echo '{"error":{"kind":"unavailable","message":"cannot start core: no space left"}}' >&2; exit 5"#;
        for (body, expected) in [
            ("echo 'cannot start core' >&2; echo 'second line' >&2; exit 1", "cannot start core"),
            // 輸出不是終端機時，hc 把錯誤寫成一行 JSON：取出裡面的訊息。
            (json_line, "cannot start core: no space left"),
            ("echo >&2; echo '  ' >&2; echo 'cannot start core' >&2; exit 1", "cannot start core"),
            // 什麼都沒寫時至少說出是怎麼結束的。
            ("exit 3", "exit status: 3"),
            ("kill -9 $$", "signal: 9 (SIGKILL)"),
        ] {
            let (bin, _) = fake_hc(&core, body);
            assert_eq!(start_core(&Target { hc_dirs: vec![bin], ..target(&core) }), Err(expected.to_string()));
        }
    }

    #[test]
    fn reading_a_screen_never_asks_for_history() {
        let core = FakeCore::start();
        core.set_screen("修好了 5 個\n");
        assert_eq!(screen(&target(&core), "t17p"), Ok("修好了 5 個\n".to_string()));
        assert_eq!(core.calls("terminal.read"), [json!({ "terminal": "t17p", "lines": 0 })]);
    }

    #[test]
    fn only_the_four_reading_methods_are_ever_called() {
        let core = FakeCore::start();
        let rx = follow(target(&core));
        wait_for(&rx, |c, _| c.state == ConnectionState::Connected);
        eventually("訂閱", || core.subscribed());
        screen(&target(&core), "t1").unwrap();
        let mut called = core.methods_called();
        called.sort();
        called.dedup();
        assert_eq!(called, ["events.subscribe", "hello", "terminal.list", "terminal.read"]);
    }

    #[test]
    fn interrupting_reports_what_hc_observed() {
        let outcomes = [
            ("stopped", Interrupted::Stopped),
            ("exited", Interrupted::Exited),
            ("still_working", Interrupted::StillWorking),
            ("unknown", Interrupted::Unknown),
            ("a word from a newer core", Interrupted::Unknown),
        ];
        for (word, outcome) in outcomes {
            let core = FakeCore::start();
            core.answer("terminal.interrupt", json!({ "outcome": word, "key": "esc" }));
            assert_eq!(interrupt(&target(&core), "t17p"), Ok(outcome), "{word}");
            assert_eq!(core.calls("terminal.interrupt"), [json!({ "terminal": "t17p", "timeout": 10 })]);
        }
        let core = FakeCore::start();
        core.refuse("terminal.interrupt");
        assert_eq!(interrupt(&target(&core), "t17p"), Err("not now".to_string()));
    }

    #[test]
    fn a_pasted_picture_is_stored_beside_the_terminal() {
        let pictures: [(&[u8], &str); 4] = [
            (b"\x89PNG\r\n\x1a\n...", "image.png"),
            (b"\xff\xd8\xff\xe0...", "image.jpg"),
            (b"GIF89a...", "image.gif"),
            (b"RIFF\x24\0\0\0WEBPVP8 ", "image.webp"),
        ];
        for (bytes, name) in pictures {
            let core = FakeCore::start();
            core.answer("terminal.put", json!({ "path": "/state/files/t17p/image.png", "bytes": 1 }));
            assert_eq!(put_image(&target(&core), "t17p", bytes), Ok("/state/files/t17p/image.png".to_string()));
            let sent = &core.calls("terminal.put")[0];
            assert_eq!((&sent["terminal"], &sent["name"]), (&json!("t17p"), &json!(name)));
            assert_eq!(BASE64.decode(sent["data"].as_str().unwrap()).unwrap(), bytes);
        }
    }

    #[test]
    fn a_picture_that_cannot_be_stored_says_why() {
        let png = |length: usize| [&b"\x89PNG\r\n\x1a\n"[..], &vec![0; length - 8]].concat();
        let core = FakeCore::start();
        core.refuse("terminal.put");
        assert_eq!(put_image(&target(&core), "t17p", &png(100)), Err("not now".to_string()));
        assert_eq!(put_image(&target(&core), "t17p", &png(MAX_IMAGE)), Err("not now".to_string()), "剛好 8 MB 照送");
        assert_eq!(core.calls("terminal.put").len(), 2);
        for (bytes, reason) in [(png(MAX_IMAGE + 1), "error.imageTooLarge"), (b"#!/bin/sh".to_vec(), "error.notImage"), (vec![], "error.notImage")] {
            assert_eq!(put_image(&target(&core), "t17p", &bytes), Err(reason.to_string()));
        }
        assert_eq!(core.calls("terminal.put").len(), 2, "沒有交給 hc");
    }

    #[test]
    fn marking_as_seen_sets_only_the_flockbell_label() {
        let core = FakeCore::start();
        core.answer("terminal.label", json!({ "address": "t18k" }));
        assert_eq!(mark_seen(&target(&core), "t18k", 12), Ok(()));
        assert_eq!(core.calls("terminal.label"), [json!({ "terminal": "t18k", "labels": { "flockbell.seen": "12" } })]);
        core.refuse("terminal.label");
        assert_eq!(mark_seen(&target(&core), "t18k", 12), Err("not now".to_string()));
    }

    #[test]
    fn a_sentence_is_sent_without_forcing_it_into_a_question() {
        let core = FakeCore::start();
        core.answer("terminal.send", json!({ "turn": 3, "started": true }));
        assert_eq!(send(&target(&core), "t18k", "補上空資料的測試", None), Ok(()));
        assert_eq!(core.calls("terminal.send"), [json!({ "terminal": "t18k", "text": "補上空資料的測試" })]);
    }

    #[test]
    fn a_line_reaches_an_agent_that_is_still_starting() {
        let core = FakeCore::start();
        core.answer("terminal.send", json!({ "turn": 0, "started": true }));
        core.still_starting(2);
        assert_eq!(send(&target(&core), "t18k", "/speclink-apply add-export-queue", Some(RowState::Idle)), Ok(()));
        let line = json!({ "terminal": "t18k", "text": "/speclink-apply add-export-queue", "if": "idle" });
        assert_eq!(core.calls("terminal.send"), [line.clone(), line.clone(), line]);
        // 一直靜不下來就不再送，說出核心的原因。
        core.still_starting(9);
        let failed = SendError::Failed { reason: "t18k is still starting: its output has not settled".to_string() };
        assert_eq!(send(&target(&core), "t18k", "/speclink-apply add-export-queue", Some(RowState::Idle)), Err(failed));
        assert_eq!(core.calls("terminal.send").len(), 6);
    }

    /// hc 的條件分不出「做完」，第一次沒有帶條件；再送之前要自己看它還在不在那裡。
    #[test]
    fn a_finished_agent_that_took_other_work_while_starting_gets_nothing() {
        let core = FakeCore::start();
        core.answer("terminal.send", json!({ "turn": 0, "started": true }));
        let is = |state: &str| core.set_terminals(json!([{ "address": "t18k", "status": { "state": state, "app": "claude" } }]));
        let send = || send(&target(&core), "t18k", "/speclink-apply add-export-queue", Some(RowState::Done));
        is("working");
        core.still_starting(1);
        assert_eq!(send(), Err(SendError::Busy));
        assert_eq!(core.calls("terminal.send"), [json!({ "terminal": "t18k", "text": "/speclink-apply add-export-queue" })]);
        for state in ["done", "idle"] {
            is(state);
            core.still_starting(1);
            assert_eq!(send(), Ok(()), "{state}");
        }
        assert_eq!(core.calls("terminal.send").len(), 5);
    }

    #[test]
    fn a_sentence_that_was_not_sent_says_why_and_is_not_tried_again() {
        let failed = |reason: &str| SendError::Failed { reason: reason.to_string() };
        for (kind, error) in [("blocked", SendError::Blocked), ("finished", failed("not now")), ("cancelled", failed("not now"))] {
            let core = FakeCore::start();
            core.refuse_as("terminal.send", kind);
            assert_eq!(send(&target(&core), "t18k", "補測試", None), Err(error), "{kind}");
            assert_eq!(core.calls("terminal.send").len(), 1);
        }
        // 只有空白的話，送出去等於替使用者按 Enter。
        let core = FakeCore::start();
        assert_eq!(send(&target(&core), "t18k", " \n", None), Err(failed("error.nothingToSend")));
        assert_eq!(core.calls("terminal.send").len(), 0);
    }

    /// hc 要等程式結束才回答。先放棄的話，會說沒有關掉，程式之後卻還是結束了。
    #[test]
    fn ending_a_program_waits_longer_than_other_calls() {
        let core = FakeCore::start();
        core.delay("terminal.kill", Duration::from_millis(300));
        core.answer("terminal.kill", json!({}));
        let timing = Timing { call: Duration::from_millis(100), ..Timing::default() };
        assert_eq!(kill(&Target { timing, ..target(&core) }, "t18k"), Ok(()));
    }

    /// hc 會等使用者打完草稿，所以比一般的呼叫等得久。
    #[test]
    fn a_sentence_waits_longer_than_other_calls() {
        let core = FakeCore::start();
        core.delay("terminal.send", Duration::from_millis(300));
        core.answer("terminal.send", json!({ "turn": 3 }));
        let timing = |send| Timing { call: Duration::from_millis(100), send, ..Timing::default() };
        let patient = Target { timing: timing(Duration::from_secs(5)), ..target(&core) };
        assert_eq!(send(&patient, "t18k", "補測試", None), Ok(()));
        let hasty = Target { timing: timing(Duration::from_millis(100)), ..target(&core) };
        assert!(matches!(send(&hasty, "t18k", "補測試", None), Err(SendError::Failed { .. })));
    }

    #[test]
    fn the_failures_have_the_shape_the_window_expects() {
        let shape = |error: SendError| serde_json::to_value(error).unwrap();
        assert_eq!(shape(SendError::Blocked), json!({ "kind": "blocked" }));
        assert_eq!(shape(SendError::Failed { reason: "no".into() }), json!({ "kind": "failed", "reason": "no" }));
    }
}
