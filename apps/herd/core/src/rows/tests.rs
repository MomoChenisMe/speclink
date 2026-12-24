use serde_json::{json, Value};

use super::*;

/// 以 JSON 組一筆終端機：`extra` 蓋過預設欄位，形狀和 `terminal.list` 相同。
fn terminal(extra: Value) -> Terminal {
    let mut base = json!({
        "address": "t17p",
        "cwd": "/work/acme-web",
        "foreground": { "name": "zsh", "argv": ["/bin/zsh", "-l"], "cwd": "/work/acme-web" },
        "labels": {},
        "status": null,
        "title": "",
        "turn": 0,
        "created_ms": 1,
    });
    base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(base).unwrap()
}

#[test]
fn reported_states_and_reasons() {
    use {RowState::*, Waiting::*};
    let cases = [
        (json!({ "state": "blocked", "kind": "permission" }), Some(Blocked), Some(Permission)),
        (json!({ "state": "blocked", "kind": "question" }), Some(Blocked), Some(Question)),
        (json!({ "state": "blocked", "kind": "auth" }), Some(Blocked), Some(Auth)),
        (json!({ "state": "blocked" }), Some(Blocked), None),
        (json!({ "state": "working" }), Some(Working), None),
        // 原因只在 blocked 時有意義。
        (json!({ "state": "working", "kind": "permission" }), Some(Working), None),
        (json!({ "state": "done" }), Some(Done), None),
        (json!({ "state": "error" }), Some(Error), None),
        (json!({ "state": "idle" }), Some(Idle), None),
        // 不認得的狀態不猜。
        (json!({ "state": "napping" }), None, None),
        (Value::Null, None, None),
    ];
    for (status, state, waiting) in cases {
        let row = row(&terminal(json!({ "status": status })));
        assert_eq!((row.state, row.waiting), (state, waiting), "{status}");
    }
}

#[test]
fn either_seen_label_counts_until_the_turn_moves_on() {
    let cases = [
        (json!({ "herdr.seen": "12" }), true),
        (json!({ "flockbell.seen": "12" }), true),
        (json!({ "herdr.seen": "11", "flockbell.seen": "12" }), true),
        (json!({ "herdr.seen": "11" }), false),
        (json!({}), false),
    ];
    for (labels, seen) in cases {
        let agent = terminal(json!({ "status": { "state": "done" }, "turn": 12, "labels": labels }));
        assert_eq!(row(&agent).seen, seen, "{labels}");
    }
    let next_turn = terminal(json!({ "status": { "state": "done" }, "turn": 13, "labels": { "herdr.seen": "12" } }));
    assert!(!row(&next_turn).seen, "turn 前進後又變回沒看過");
}

#[test]
fn agents_are_recognized_by_what_they_report_then_by_the_program() {
    let node = |script: &str| json!({ "name": "node", "argv": ["node", script], "cwd": "/w" });
    let cases = [
        (json!({ "status": { "state": "idle", "app": "claude-code" } }), Agent::Known(AgentKind::Claude), "zsh"),
        // Claude Code 的程式名稱是版本號，名字在 argv 的第一項。
        (json!({ "foreground": { "name": "2.1.354", "argv": ["claude"], "cwd": "/w" } }), Agent::Known(AgentKind::Claude), "claude"),
        (json!({ "foreground": { "name": "codex", "argv": ["codex"], "cwd": "/w" } }), Agent::Known(AgentKind::Codex), "codex"),
        // 以 node 執行的 agent：程式名稱是 node，檔名在第二項。
        (json!({ "foreground": node("/opt/homebrew/bin/codex") }), Agent::Known(AgentKind::Codex), "codex"),
        (json!({ "foreground": node("/opt/homebrew/bin/pi") }), Agent::Known(AgentKind::Pi), "pi"),
        (json!({ "foreground": { "name": "agy", "argv": ["agy"], "cwd": "/w" } }), Agent::Known(AgentKind::Antigravity), "agy"),
        (json!({ "status": { "state": "working", "app": "my-bot" } }), Agent::Other, "zsh"),
        (json!({}), Agent::Terminal, "zsh"),
        // 編輯一個叫 codex 的檔案不是 Codex。
        (json!({ "foreground": { "name": "vim", "argv": ["vim", "codex"], "cwd": "/w" } }), Agent::Terminal, "vim"),
        (json!({ "foreground": null }), Agent::Terminal, ""),
    ];
    for (extra, agent, program) in cases {
        let row = row(&terminal(extra.clone()));
        assert_eq!((row.agent, row.program.as_str()), (agent, program), "{extra}");
    }
}

#[test]
fn doing_takes_the_first_source_that_says_something() {
    let text = |text: &str| Doing::Text { text: text.to_string() };
    let speclink = |skill: &str, name: &str| Doing::Speclink { skill: skill.to_string(), name: name.to_string() };
    let status = json!({ "state": "working", "title": "修正登入頁的錯字", "msg": "讀檔案" });
    let cases = [
        (
            json!({ "labels": { "speclink.skill": "speclink-apply", "speclink.change": "bulk-export" }, "status": status, "title": "zsh" }),
            speclink("speclink-apply", "bulk-export"),
        ),
        (
            json!({ "labels": { "speclink.skill": "speclink-discuss", "speclink.discussion": "export-format" }, "status": status }),
            speclink("speclink-discuss", "export-format"),
        ),
        // 只有做法、沒有名稱（或名稱被清空）時，不算 Speclink 的標籤。
        (json!({ "labels": { "speclink.skill": "speclink-apply", "speclink.change": "" }, "status": status }), text("修正登入頁的錯字")),
        (json!({ "labels": { "speclink.change": "bulk-export" }, "status": status }), text("修正登入頁的錯字")),
        (json!({ "status": { "state": "working", "title": " ", "msg": "讀檔案" }, "title": "dev" }), text("讀檔案")),
        (json!({ "status": { "state": "working" }, "title": "dev server" }), text("dev server")),
        (json!({}), text("zsh")),
    ];
    for (extra, doing) in cases {
        assert_eq!(row(&terminal(extra.clone())).doing, doing, "{extra}");
    }
}

#[test]
fn a_row_serializes_to_the_shape_the_window_expects() {
    let agent = terminal(json!({
        "cwd": "/work/acme-web",
        "foreground": { "name": "claude", "argv": ["claude"], "cwd": "/work/acme-web-worktrees/bulk-export" },
        "labels": { "speclink.skill": "speclink-apply", "speclink.change": "bulk-export" },
        "status": { "state": "blocked", "kind": "permission", "app": "claude-code" },
        "created_ms": 1798005622324u64,
    }));
    assert_eq!(
        serde_json::to_value(row(&agent)).unwrap(),
        json!({
            "address": "t17p",
            "agent": "claude",
            "program": "claude",
            "state": "blocked",
            "waiting": "permission",
            "seen": false,
            "doing": { "kind": "speclink", "skill": "speclink-apply", "name": "bulk-export" },
            "folder": "/work/acme-web-worktrees/bulk-export",
            "created": 1798005622324u64,
        })
    );
    // 沒有值的欄位仍在，值是 null。
    assert_eq!(
        serde_json::to_value(row(&terminal(json!({})))).unwrap(),
        json!({
            "address": "t17p",
            "agent": "terminal",
            "program": "zsh",
            "state": null,
            "waiting": null,
            "seen": false,
            "doing": { "kind": "text", "text": "zsh" },
            "folder": "/work/acme-web",
            "created": 1,
        })
    );
}

#[test]
fn rows_keep_their_order_when_a_state_changes() {
    let order = |waiting: &str| {
        let status = |address: &str| json!({ "state": if address == waiting { "blocked" } else { "working" } });
        let mut rows: Vec<Row> = [("t13", 30), ("t11", 10), ("t12", 20)]
            .map(|(address, created)| {
                row(&terminal(json!({ "address": address, "created_ms": created, "status": status(address) })))
            })
            .into();
        sort(&mut rows);
        rows.into_iter().map(|row| row.address).collect::<Vec<_>>()
    };
    assert_eq!(order("none"), ["t11", "t12", "t13"]);
    assert_eq!(order("t13"), ["t11", "t12", "t13"]);
}

#[test]
fn rows_created_together_are_ordered_by_address() {
    let mut rows: Vec<Row> =
        ["t10", "t9", "t1a"].map(|address| row(&terminal(json!({ "address": address, "created_ms": 5 })))).into();
    sort(&mut rows);
    assert_eq!(rows.iter().map(|r| r.address.as_str()).collect::<Vec<_>>(), ["t9", "t10", "t1a"]);
}
