use serde_json::{json, Value};

use super::*;

/// 以 JSON 組一筆終端機：`extra` 蓋過預設欄位。
fn terminal(address: &str, extra: Value) -> Terminal {
    let mut base = json!({ "address": address, "cwd": "/work/acme-web", "labels": {}, "status": null });
    base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(base).unwrap()
}

fn running(program: &str) -> Value {
    json!({ "name": program, "argv": [program], "cwd": "/work/acme-web" })
}

#[test]
fn only_what_is_done_or_idle_closes_without_asking() {
    let agent = |state: &str| json!({ "status": { "state": state, "app": "claude-code" }, "foreground": running("claude") });
    let cases = [
        (agent("done"), false),
        (agent("idle"), false),
        (agent("working"), true),
        (agent("blocked"), true),
        // 出錯後停在那裡的，使用者可能還要看。
        (agent("error"), true),
        (agent("napping"), true),
        // 沒有回報狀態的 agent。
        (json!({ "foreground": running("agy") }), true),
        // 不認得、但回報過狀態的 agent。
        (json!({ "status": { "state": "done", "app": "aider" }, "foreground": running("python3") }), false),
        (json!({ "status": { "state": "working", "app": "aider" }, "foreground": running("python3") }), true),
        // agent 已經離開，終端機裡是別的程式，或只剩 shell。
        (json!({ "status": { "state": "done", "app": "claude-code" }, "foreground": running("vim") }), true),
        (json!({ "status": { "state": "done", "app": "claude-code" }, "foreground": running("zsh") }), false),
        // 一般終端機。
        (json!({ "foreground": running("zsh") }), false),
        (json!({ "foreground": running("bash") }), false),
        (json!({ "foreground": running("fish") }), false),
        (json!({ "foreground": running("npm") }), true),
        // 看不出在執行什麼。
        (json!({ "foreground": null }), true),
    ];
    for (extra, expected) in cases {
        assert_eq!(busy(&terminal("t1", extra.clone())), expected, "{extra}");
    }
}

#[test]
fn children_are_counted_only_when_they_end_together() {
    let child = |address: &str, parent: &str, extra: Value| {
        let mut own = json!({ "parent": parent, "die_with_parent": true });
        own.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        terminal(address, own)
    };
    let all = [
        terminal("t17p", json!({})),
        child("t17q", "t17p", json!({})),
        child("t17r", "t17q", json!({})),
        // 在 Herdr 有自己位置的不會結束，它開的也不會。
        child("t18a", "t17p", json!({ "labels": { "herdr.space": "sp1" } })),
        child("t18b", "t18a", json!({})),
        // 開的時候說好不跟著結束的。
        child("t19a", "t17p", json!({ "die_with_parent": false })),
        child("t19b", "t19a", json!({})),
        terminal("t2", json!({})),
        // 互相指向對方也不會停不下來。
        child("t3", "t4", json!({})),
        child("t4", "t3", json!({})),
    ];
    let all: Vec<&Terminal> = all.iter().collect();
    let count = |address| children(&all, address);
    assert_eq!(["t17p", "t17q", "t17r", "t18a", "t2", "t3"].map(count), [2, 1, 0, 1, 0, 1]);
}

#[cfg(unix)]
mod with_a_core {
    use std::time::Duration;

    use super::*;
    use crate::link::fake_core::{eventually, FakeCore};
    use crate::tests::{listed, open, repo, Setup};

    fn ready(terminals: impl FnOnce(&std::path::Path) -> Value) -> Setup {
        let setup = open(FakeCore::start(), |core, root| {
            listed(root, &[&repo(root, "acme-web")]);
            core.set_terminals(terminals(root));
            core.answer("terminal.kill", json!({}));
            core.answer("terminal.rm", json!({}));
        });
        setup.state();
        setup
    }

    fn agent(address: &str, folder: &std::path::Path, state: &str) -> Value {
        let foreground = json!({ "name": "claude", "argv": ["claude"], "cwd": folder });
        let status = json!({ "state": state, "app": "claude-code" });
        json!({ "address": address, "cwd": folder, "foreground": foreground, "status": status })
    }

    fn close(setup: &Setup, seen: &[(&str, RowState)], confirmed: bool) -> Vec<(String, Outcome)> {
        close_with(&setup.herd, seen, confirmed)
    }

    fn close_with(herd: &Herd, seen: &[(&str, RowState)], confirmed: bool) -> Vec<(String, Outcome)> {
        let closing = |&(address, state): &(&str, RowState)| Closing { address: address.into(), seen_state: Some(state) };
        let closing: Vec<_> = seen.iter().map(closing).collect();
        herd.close(&closing, confirmed).into_iter().map(|closed| (closed.address, closed.outcome)).collect()
    }

    /// 在另一條執行緒關閉做完的這幾個；它等核心的時候，由 `meanwhile` 改變清單。
    fn close_while(setup: &Setup, addresses: &'static [&str], meanwhile: impl FnOnce()) -> Vec<(String, Outcome)> {
        let herd = setup.herd.clone();
        let seen: Vec<_> = addresses.iter().map(|&address| (address, RowState::Done)).collect();
        let closing = std::thread::spawn(move || close_with(&herd, &seen, false));
        meanwhile();
        closing.join().unwrap()
    }

    /// 送出的結束與移除，依順序。
    fn ended(setup: &Setup) -> Vec<String> {
        setup.core.methods_called().into_iter().filter(|m| ["terminal.kill", "terminal.rm"].contains(&&**m)).collect()
    }

    #[test]
    fn a_done_agent_is_ended_and_then_removed() {
        let setup = ready(|root| json!([agent("t18k", &root.join("acme-web"), "done")]));
        assert_eq!(close(&setup, &[("t18k", RowState::Done)], false), [("t18k".to_string(), Outcome::Closed { reopens: true })]);
        assert_eq!(ended(&setup), ["terminal.kill", "terminal.rm"]);
        for method in ["terminal.kill", "terminal.rm"] {
            assert_eq!(setup.core.calls(method), [json!({ "terminal": "t18k" })]);
        }
    }

    #[test]
    fn a_busy_agent_is_closed_only_when_asked_twice() {
        let setup = ready(|root| {
            let (web, mut child) = (root.join("acme-web"), agent("t17q", &root.join("acme-web"), "working"));
            child["parent"] = json!("t17p");
            child["die_with_parent"] = json!(true);
            json!([agent("t17p", &web, "working"), child])
        });
        let seen = [("t17p", RowState::Working)];
        assert_eq!(close(&setup, &seen, false), [("t17p".to_string(), Outcome::NeedsConfirm { children: 1 })]);
        assert_eq!(ended(&setup), [""; 0]);
        assert_eq!(close(&setup, &seen, true), [("t17p".to_string(), Outcome::Closed { reopens: true })]);
        assert_eq!(ended(&setup), ["terminal.kill", "terminal.rm"]);
    }

    #[test]
    fn a_done_agent_with_others_still_running_asks_first() {
        let setup = ready(|root| {
            let web = root.join("acme-web");
            let child = |address: &str| {
                json!({ "address": address, "cwd": web, "parent": "t17p", "die_with_parent": true, "foreground": null })
            };
            json!([agent("t17p", &web, "done"), child("t17q"), child("t17r")])
        });
        assert_eq!(setup.state().projects[0].rows[0].children, 2);
        let seen = [("t17p", RowState::Done)];
        assert_eq!(close(&setup, &seen, false), [("t17p".to_string(), Outcome::NeedsConfirm { children: 2 })]);
        assert_eq!(ended(&setup), [""; 0]);
    }

    /// 畫面上的狀態可能慢一步，所以關閉之前再讀一次清單。
    #[test]
    fn one_that_went_back_to_work_is_left_alone_unless_confirmed() {
        let setup = ready(|root| {
            let web = root.join("acme-web");
            json!([agent("t1", &web, "done"), agent("t2", &web, "working"), agent("t3", &web, "idle")])
        });
        let seen = [("t1", RowState::Done), ("t2", RowState::Done), ("t3", RowState::Done)];
        let outcomes = close(&setup, &seen, false);
        assert_eq!(outcomes.iter().map(|(_, outcome)| outcome.clone()).collect::<Vec<_>>(), [
            Outcome::Closed { reopens: true },
            Outcome::Changed,
            Outcome::Closed { reopens: true },
        ]);
        let killed: Vec<_> = setup.core.calls("terminal.kill").iter().map(|call| call["terminal"].clone()).collect();
        assert_eq!(killed, ["t1", "t3"]);
        assert_eq!(close(&setup, &[("t2", RowState::Done)], true), [("t2".to_string(), Outcome::Closed { reopens: true })]);
    }

    /// 結束一個要等它的程式離開，排在後面的這段時間可能又開始工作。
    #[test]
    fn each_one_is_looked_at_again_right_before_it_closes() {
        let done = |root: &std::path::Path, second: &str| {
            let web = root.join("acme-web");
            json!([agent("t1", &web, "done"), agent("t2", &web, second)])
        };
        let setup = ready(|root| done(root, "done"));
        setup.core.delay("terminal.kill", Duration::from_millis(200));
        let outcomes = close_while(&setup, &["t1", "t2"], || {
            eventually("開始結束第一個", || !setup.core.calls("terminal.kill").is_empty());
            setup.core.set_terminals(done(&setup.root, "working"));
        });
        assert_eq!(outcomes[1], ("t2".to_string(), Outcome::Changed));
        assert_eq!(setup.core.calls("terminal.kill"), [json!({ "terminal": "t1" })]);
    }

    /// 左欄可能在結束它的途中就把它拿掉了。
    #[test]
    fn it_can_be_reopened_even_when_the_list_moves_on_first() {
        let setup = ready(|root| json!([agent("t1", &root.join("acme-web"), "done")]));
        setup.core.delay("terminal.rm", Duration::from_millis(300));
        let outcomes = close_while(&setup, &["t1"], || {
            eventually("程式已經結束", || !setup.core.calls("terminal.rm").is_empty());
            setup.core.set_terminals(json!([]));
            eventually("左欄先拿掉它", || setup.state().projects[0].rows.is_empty());
        });
        assert_eq!(outcomes, [("t1".to_string(), Outcome::Closed { reopens: true })]);
        assert!(setup.state().projects[0].reopens);
    }

    #[test]
    fn a_failed_end_says_why_and_removes_nothing() {
        let setup = ready(|root| json!([agent("t1", &root.join("acme-web"), "done")]));
        setup.core.refuse("terminal.kill");
        let failed = Outcome::Failed { reason: "not now".to_string() };
        assert_eq!(close(&setup, &[("t1", RowState::Done)], false), [("t1".to_string(), failed)]);
        assert_eq!(ended(&setup), ["terminal.kill"]);
    }

    /// 程式已經結束，只是紀錄還留著，左欄不會再列出它。
    #[test]
    fn a_record_that_cannot_be_removed_is_not_a_failure() {
        let setup = ready(|root| json!([agent("t1", &root.join("acme-web"), "done")]));
        setup.core.refuse("terminal.rm");
        assert_eq!(close(&setup, &[("t1", RowState::Done)], false), [("t1".to_string(), Outcome::Closed { reopens: true })]);
    }

    #[test]
    fn one_that_is_already_gone_counts_as_closed() {
        let setup = ready(|_| json!([]));
        assert_eq!(close(&setup, &[("t1", RowState::Done)], false), [("t1".to_string(), Outcome::Closed { reopens: false })]);
        assert_eq!(ended(&setup), [""; 0]);
    }

    #[test]
    fn nothing_is_closed_when_the_list_cannot_be_read() {
        let setup = ready(|root| json!([agent("t1", &root.join("acme-web"), "done")]));
        setup.core.stop();
        assert!(matches!(&close(&setup, &[("t1", RowState::Done)], true)[..], [(_, Outcome::Failed { .. })]));
    }

    #[test]
    fn the_outcome_has_the_shape_the_window_expects() {
        let shape = |outcome| serde_json::to_value(Closed { address: "t1".to_string(), outcome }).unwrap();
        assert_eq!(shape(Outcome::Closed { reopens: true }), json!({ "address": "t1", "outcome": "closed", "reopens": true }));
        assert_eq!(
            shape(Outcome::NeedsConfirm { children: 2 }),
            json!({ "address": "t1", "outcome": "needsConfirm", "children": 2 })
        );
        assert_eq!(shape(Outcome::Changed), json!({ "address": "t1", "outcome": "changed" }));
    }
}
