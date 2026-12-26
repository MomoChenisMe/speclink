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

/// 一個正在執行 `program` 的 agent；`extra` 蓋過預設欄位。
fn agent(program: &str, extra: Value) -> Terminal {
    let mut base = json!({
        "foreground": { "name": program, "argv": [program], "cwd": "/work/acme-web" },
        "status": { "state": "working", "app": "my-bot" },
    });
    base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    terminal(base)
}

#[test]
fn a_name_comes_from_the_first_source_that_has_one() {
    let speclink = |text: &str| Name { kind: NameKind::Speclink, text: text.to_string() };
    let text = |text: &str| Name { kind: NameKind::Text, text: text.to_string() };
    let titled = |title: &str| json!({ "state": "working", "title": title });
    let cases = [
        (
            agent("claude", json!({
                "labels": { "speclink.change": "bulk-export", "speclink.discussion": "export-plan" },
                "status": titled("匯出改到背景"),
            })),
            speclink("bulk-export"),
        ),
        (
            agent("claude", json!({ "labels": { "speclink.discussion": "export-plan" }, "status": titled("匯出改到背景") })),
            speclink("export-plan"),
        ),
        // 標籤被清空時不算有值。
        (
            agent("claude", json!({
                "labels": { "speclink.change": "", "speclink.discussion": " " },
                "status": titled("匯出改到背景"),
            })),
            text("匯出改到背景"),
        ),
        // agent 自己寫的那一句：變更與討論先於它，它先於回報的標題。
        (
            agent("claude", json!({
                "labels": { "speclink.change": "bulk-export", "speclink-herd.task": "統籌三個變更的實作" },
                "status": titled("Claude Code"),
            })),
            speclink("bulk-export"),
        ),
        (
            agent("claude", json!({
                "labels": { "speclink-herd.task": "統籌三個變更的實作" },
                "status": titled("Claude Code"),
            })),
            text("統籌三個變更的實作"),
        ),
        (
            agent("claude", json!({ "labels": { "speclink-herd.task": " " }, "status": titled("修正登入頁的錯字") })),
            text("修正登入頁的錯字"),
        ),
        // agent 回報的標題先於終端機的標題，再來才是 hc 的名字。
        (
            agent("claude", json!({ "status": titled("修正登入頁的錯字"), "title": "acme-web", "name": "login" })),
            text("修正登入頁的錯字"),
        ),
        (agent("claude", json!({ "status": titled(" "), "title": " 修正登入頁的錯字 ", "name": "login" })), text("修正登入頁的錯字")),
        (agent("claude", json!({ "name": "login" })), text("login")),
        (agent("codex", json!({ "name": null })), text("codex")),
        // 一般終端機不看標題與標籤。
        (terminal(json!({ "title": "acme-web — zsh", "name": "dev-server" })), text("dev-server")),
        (terminal(json!({ "title": "acme-web — zsh" })), text("zsh")),
        (
            terminal(json!({
                "title": "acme-web — zsh",
                "name": "dev-server",
                "labels": { "speclink.change": "bulk-export", "speclink.skill": "speclink-apply" },
            })),
            text("dev-server"),
        ),
        (
            terminal(json!({
                "title": "acme-web — zsh",
                "name": "dev-server",
                "labels": { "speclink-herd.task": "統籌三個變更的實作" },
            })),
            text("dev-server"),
        ),
        (terminal(json!({ "name": " ", "labels": { "speclink.change": "bulk-export" } })), text("zsh")),
    ];
    for (terminal, name) in cases {
        assert_eq!(row(&terminal).name, name, "{terminal:?}");
    }
}

#[test]
fn a_step_comes_from_the_skill_then_from_what_the_agent_says() {
    let skill = |skill: &str| Some(Step::Skill { skill: skill.to_string() });
    let text = |text: &str| Some(Step::Text { text: text.to_string() });
    let says = |msg: &str| json!({ "state": "working", "title": "修正登入頁的錯字", "msg": msg });
    let cases = [
        (
            agent("claude", json!({
                "labels": { "speclink.skill": "speclink-apply", "speclink.change": "bulk-export" },
                "status": says("測試都通過了"),
            })),
            skill("speclink-apply"),
        ),
        // 有做法但沒有變更名稱：做法照樣採用。
        (
            agent("claude", json!({ "labels": { "speclink.skill": "speclink-discuss" }, "status": says("測試都通過了") })),
            skill("speclink-discuss"),
        ),
        (agent("claude", json!({ "labels": { "speclink.skill": "" }, "status": says("測試都通過了") })), text("測試都通過了")),
        (
            agent("claude", json!({ "labels": { "speclink.change": "bulk-export" }, "status": says("修正登入頁的錯字") })),
            text("修正登入頁的錯字"),
        ),
        // 訊息和名稱相同，或只有空白：沒有步驟，由前端寫 agent 的種類。
        (agent("claude", json!({ "status": says("修正登入頁的錯字") })), None),
        (agent("claude", json!({ "status": says(" 修正登入頁的錯字\n") })), None),
        (agent("claude", json!({ "status": says("  \n") })), None),
        (agent("claude", json!({})), None),
        // 一般終端機寫目前執行的程式；和名稱相同時不重複。
        (terminal(json!({ "name": "dev-server" })), text("zsh")),
        (terminal(json!({ "name": "zsh" })), None),
        (terminal(json!({})), None),
        (terminal(json!({ "foreground": null, "name": "dev-server" })), None),
        (
            terminal(json!({
                "name": "dev-server",
                "labels": { "speclink.change": "bulk-export", "speclink.skill": "speclink-apply" },
            })),
            text("zsh"),
        ),
    ];
    for (terminal, step) in cases {
        assert_eq!(row(&terminal).step, step, "{terminal:?}");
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
        "parent": "t16n",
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
            "name": { "kind": "speclink", "text": "bulk-export" },
            "step": { "kind": "skill", "skill": "speclink-apply" },
            "folder": "/work/acme-web-worktrees/bulk-export",
            "created": 1798005622324u64,
            "parent": "t16n",
            "children": 0,
            "depth": 0,
            "inWorktree": false,
            "work": { "change": "bulk-export", "discussion": null, "skill": "speclink-apply", "focus": null, "check": null },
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
            "name": { "kind": "text", "text": "zsh" },
            "step": null,
            "folder": "/work/acme-web",
            "created": 1,
            "parent": null,
            "children": 0,
            "depth": 0,
            "inWorktree": false,
            "work": { "change": null, "discussion": null, "skill": null, "focus": null, "check": null },
        })
    );
}

/// npm 把整句寫成程式的名稱、參數清成空字串，不是像 Pi 那樣把參數藏起來（2026-12-26 實測，`zsh -c` 開的）。
#[test]
fn a_title_that_npm_wrote_is_read_instead_of_the_first_command() {
    let shown = row(&terminal(json!({
        "argv": ["/bin/zsh", "-c", "cd web && npx vite --port 5173"], "pid": 7,
        "foreground": { "name": "node", "argv": ["npm exec vite --port 5173", "", "", "", ""], "cwd": "/work/acme-web/web", "pid": 7 },
    })));
    assert_eq!(serde_json::to_value(shown).unwrap()["tool"], "vite");
}

/// 自己改了名稱、認不出來的，看開終端機時的指令。
#[test]
fn a_program_that_renamed_itself_is_known_by_the_first_command() {
    let shown = row(&terminal(json!({
        "argv": ["node", "server.js"], "pid": 7,
        "foreground": { "name": "node", "argv": ["acme-server", ""], "cwd": "/work/acme-web", "pid": 7 },
    })));
    assert_eq!(serde_json::to_value(shown).unwrap()["tool"], "node");
}

#[test]
fn only_a_plain_terminal_says_which_tool_it_runs() {
    let running = |argv: Value, extra: Value| {
        let mut fields = json!({ "foreground": { "name": "node", "argv": argv, "cwd": "/work" } });
        fields.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        serde_json::to_value(row(&terminal(fields))).unwrap()
    };
    let vite = json!(["node", "/work/node_modules/vite/bin/vite.js", "--token", "s3cret"]);
    let shown = running(vite.clone(), json!({}));
    assert_eq!(shown["tool"], "vite");
    // 名稱與第二行照舊寫目前執行的程式，指令的內容不送到前端。
    assert_eq!(shown["program"], "node");
    assert!(!shown.to_string().contains("s3cret"));
    // 認不出來，或是 agent：沒有這個欄位。
    for row in [
        running(json!(["htop"]), json!({})),
        running(json!(["node", "/opt/bin/codex"]), json!({})),
        running(vite, json!({ "status": { "state": "working", "app": "claude-code" } })),
    ] {
        assert!(row.get("tool").is_none(), "{row}");
    }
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

/// 依開啟的先後給 `(編號, 開它的)`，回傳由上到下的編號與層數。
fn tree<const N: usize>(opened: [(&str, Option<&str>); N]) -> Vec<(String, usize)> {
    let mut rows: Vec<Row> = opened
        .iter()
        .enumerate()
        .map(|(at, (address, parent))| row(&terminal(json!({ "address": address, "parent": parent, "created_ms": at }))))
        .collect();
    // 後端送來的順序不一定是開啟的先後。
    rows.reverse();
    sort(&mut rows);
    rows.into_iter().map(|row| (row.address, row.depth)).collect()
}

#[test]
fn a_terminal_comes_right_below_the_one_that_opened_it() {
    let cases = [
        (tree([("t1", None), ("t2", Some("t1")), ("t3", Some("t2")), ("t4", Some("t1"))]), "t1 0, t2 1, t3 2, t4 1"),
        // t2 結束了：它開的 t3 移到最外層。
        (tree([("t1", None), ("t3", Some("t2")), ("t4", Some("t1"))]), "t1 0, t4 1, t3 0"),
        // 開它的在別的專案或不在左欄，也是不在這份清單裡。
        (tree([("t1a2", Some("t9z")), ("t21d", Some("t9z"))]), "t1a2 0, t21d 0"),
        // hc 沒有保證開它的比較早：重開之後時間可能重算。
        (tree([("t2", Some("t1")), ("t3", Some("t1")), ("t1", None), ("t4", None)]), "t1 0, t2 1, t3 1, t4 0"),
        // `parent` 來自 hc。繞成一圈的沒有最外層，仍然不能從左欄消失：接在最後，由最早開的開始排。
        (
            tree([("t1", Some("t2")), ("t2", Some("t1")), ("t3", Some("t1")), ("t4", Some("t4")), ("t5", None)]),
            "t5 0, t1 0, t2 1, t3 1, t4 0",
        ),
        // 層數照實算，畫面自己決定縮排停在哪裡。
        (
            tree([("t1", None), ("t2", Some("t1")), ("t3", Some("t2")), ("t4", Some("t3")), ("t5", Some("t4")), ("t6", Some("t5"))]),
            "t1 0, t2 1, t3 2, t4 3, t5 4, t6 5",
        ),
    ];
    for (rows, expected) in cases {
        let rows: Vec<_> = rows.into_iter().map(|(address, depth)| format!("{address} {depth}")).collect();
        assert_eq!(rows.join(", "), expected);
    }
}

#[test]
fn a_nested_row_keeps_its_place_when_a_state_changes() {
    let order = |waiting: &str| {
        let mut rows: Vec<Row> = [("t1", None), ("t2", None), ("t3", Some("t1"))]
            .into_iter()
            .enumerate()
            .map(|(at, (address, parent))| {
                let status = json!({ "state": if address == waiting { "blocked" } else { "working" } });
                row(&terminal(json!({ "address": address, "parent": parent, "created_ms": at, "status": status })))
            })
            .collect();
        sort(&mut rows);
        rows.into_iter().map(|row| row.address).collect::<Vec<_>>()
    };
    assert_eq!(order("none"), ["t1", "t3", "t2"]);
    assert_eq!(order("t2"), ["t1", "t3", "t2"]);
}

#[test]
fn labels_say_what_the_agent_is_working_on() {
    let labels = json!({
        "speclink.change": "bulk-export", "speclink.discussion": " ", "speclink.skill": "speclink-apply",
        "speclink.focus": "bulk-export", "speclink.check": "fix:tsk_1", "speclink.other": "x",
    });
    let agent = terminal(json!({ "status": { "state": "working" }, "labels": labels }));
    assert_eq!(
        serde_json::to_value(row(&agent)).unwrap()["work"],
        json!({
            "change": "bulk-export", "discussion": null, "skill": "speclink-apply", "focus": "bulk-export",
            "check": "fix:tsk_1",
        })
    );
}

/// 在 `export-plan` 寫完 `add-export-page` 這一刀的 agent。
fn proposing(skill: &str, status: Value) -> Row {
    let labels = json!({
        "speclink.change": "add-export-page", "speclink.discussion": "export-plan",
        "speclink.skill": skill, "speclink.focus": "add-export-page",
    });
    row(&agent("claude", json!({ "labels": labels, "status": status })))
}

/// `export-plan` 還有刀沒轉出；別的討論有沒有都不影響它。
fn cuts_left() -> BTreeSet<String> {
    ["export-plan", "import-plan"].map(str::to_string).into()
}

#[test]
fn an_agent_that_stopped_proposing_works_on_the_discussion_while_it_has_cuts_left() {
    let others: BTreeSet<String> = ["import-plan".to_string()].into();
    // 規格「算在誰身上」的七列。
    let cases = [
        ("speclink-propose", json!({ "state": "done" }), cuts_left(), "export-plan"),
        ("speclink-propose", json!({ "state": "idle" }), cuts_left(), "export-plan"),
        ("speclink-propose", json!({ "state": "working" }), cuts_left(), "add-export-page"),
        ("speclink-propose", json!({ "state": "blocked", "kind": "question" }), cuts_left(), "add-export-page"),
        ("speclink-propose", json!({ "state": "error" }), cuts_left(), "add-export-page"),
        ("speclink-propose", json!({ "state": "done" }), others, "add-export-page"),
        ("speclink-commit", json!({ "state": "done" }), cuts_left(), "add-export-page"),
    ];
    for (skill, status, left, name) in cases {
        let labelled = proposing(skill, status.clone());
        let mut row = labelled.clone();
        row.attribute(&left);
        let at = format!("{skill} {status} {left:?}");
        assert_eq!(row.name, Name { kind: NameKind::Speclink, text: name.to_string() }, "{at}");
        let on_discussion = Work { change: None, focus: None, ..labelled.work.clone() };
        assert_eq!(row.work, if name == "export-plan" { on_discussion } else { labelled.work }, "{at}");
        // 每次送出狀態前都會重算。
        let once = row.clone();
        row.attribute(&left);
        assert_eq!(row, once, "{at}");
    }
}

#[test]
fn the_change_comes_back_once_every_cut_is_promoted() {
    let labelled = proposing("speclink-propose", json!({ "state": "done" }));
    let mut row = labelled.clone();
    row.attribute(&cuts_left());
    assert_eq!(row.name.text, "export-plan");
    let fields = |row: &Row| serde_json::to_value(row).unwrap().as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(fields(&row), fields(&labelled), "送給前端的欄位沒有多");
    row.attribute(&BTreeSet::new());
    assert_eq!(row, labelled);
}

#[test]
fn only_an_agent_with_both_labels_can_move_to_the_discussion() {
    let labels = |labels: Value| json!({ "labels": labels, "status": { "state": "done" } });
    let propose = |key: &str, name: &str| labels(json!({ key: name, "speclink.skill": "speclink-propose" }));
    let both = json!({
        "speclink.change": "add-export-page", "speclink.discussion": "export-plan", "speclink.skill": "speclink-propose",
    });
    // 離開專案資料夾的，左欄先清掉它的工作。
    let away = Row {
        away: true,
        work: Work::default(),
        labelled: Work::default(),
        ..row(&agent("claude", labels(both.clone())))
    };
    let cases = [
        (row(&terminal(json!({ "labels": both, "name": "dev-server" }))), "dev-server"),
        (away, "add-export-page"),
        (row(&agent("claude", propose("speclink.change", "add-export-page"))), "add-export-page"),
        (row(&agent("claude", propose("speclink.discussion", "export-plan"))), "export-plan"),
    ];
    for (before, name) in cases {
        let mut row = before.clone();
        row.attribute(&cuts_left());
        assert_eq!((row.name.text.as_str(), &row), (name, &before));
    }
}
