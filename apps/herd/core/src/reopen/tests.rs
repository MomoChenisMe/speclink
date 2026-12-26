use std::time::Duration;

use serde_json::{json, Value};

use super::*;
use crate::close::{Closing, Outcome};
use crate::launch::tests::with_a_core::{display, ready};
use crate::link::fake_core::eventually;
use crate::rows::RowState;
use crate::tests::Setup;
use crate::work::StepWork;

const SESSION: &str = "0e3f1f0a-1111-4222-8333-944455566677";

/// 在 `acme-web` 說過話、已經做完的 agent：`argv` 是它實際執行的指令。
fn done(root: &Path, app: &str, argv: &[&str], labels: Value) -> Value {
    let folder = root.join("acme-web");
    json!({
        "address": "t18k", "cwd": folder, "labels": labels, "turn": 3,
        "foreground": { "name": argv[0], "argv": argv, "cwd": folder },
        "status": { "state": "done", "app": app },
    })
}

fn close(setup: &Setup) -> Outcome {
    let closing = Closing { address: "t18k".to_string(), seen_state: Some(RowState::Done) };
    setup.herd.close(&[closing], true).remove(0).outcome
}

fn reopen(setup: &Setup) -> Result<String, StartError> {
    setup.herd.reopen(&setup.root.join("acme-web"), &display())
}

/// 關掉再重新打開之後，交給 hc 的內容；不能重新打開時是 `None`。
fn reopened(terminal: impl Fn(&Path) -> Value) -> Option<Value> {
    let setup = ready(|root| json!([terminal(root)]));
    let reopens = match close(&setup) {
        Outcome::Closed { reopens } => reopens,
        other => panic!("{other:?}"),
    };
    assert_eq!(setup.state().projects[0].reopens, reopens);
    if !reopens {
        assert!(matches!(reopen(&setup), Err(StartError::Failed { .. })));
        assert_eq!(setup.core.calls("terminal.run"), [Value::Null; 0]);
        return None;
    }
    assert_eq!(reopen(&setup), Ok("t9".to_string()));
    appear(&setup);
    Some(setup.core.calls("terminal.run").remove(0))
}

/// 重新打開的那一個出現在清單上；之後它就不再是「剛關掉的」。
fn appear(setup: &Setup) {
    setup.core.set_terminals(json!([{ "address": "t9", "cwd": setup.root.join("acme-web") }]));
    eventually("不再是剛關掉的", || !setup.state().projects[0].reopens);
}

/// `exec "$@"` 之後的部分。
fn argv(run: &Value) -> Vec<&str> {
    run["argv"].as_array().unwrap()[4..].iter().map(|part| part.as_str().unwrap()).collect()
}

#[test]
fn each_agent_goes_back_in_its_own_way() {
    let known = || json!({ "speclink-herd.session": SESSION });
    // 終端機裡的程式也能改標籤，不能讓它替下一次執行加上參數。
    let forged = || json!({ "speclink-herd.session": "--dangerously-skip-permissions" });
    let cases: [(&str, &[&str], Value, Option<Vec<&str>>); 10] = [
        ("claude-code", &["claude"], known(), Some(vec!["claude", "--resume", SESSION])),
        // 不是由 Speclink Herd 開的，不知道是哪一段：打開它自己的清單，不猜。
        ("claude-code", &["claude"], json!({}), Some(vec!["claude", "--resume"])),
        ("pi", &["pi"], known(), Some(vec!["pi", "--session-id", SESSION])),
        ("pi", &["pi"], json!({}), Some(vec!["pi", "--resume"])),
        ("claude-code", &["claude"], forged(), Some(vec!["claude", "--resume"])),
        ("pi", &["pi"], forged(), Some(vec!["pi", "--resume"])),
        ("codex", &["codex"], json!({}), Some(vec!["codex", "resume", "--no-daemon"])),
        // 使用者自己加的指令，看實際執行的是哪一種。
        ("claude-code", &["claude", "--model", "opus"], json!({}), Some(vec!["claude", "--resume", "--model", "opus"])),
        // 沒有清單的，與認不出來的。
        ("antigravity", &["agy"], json!({}), None),
        ("aider", &["aider"], json!({}), None),
    ];
    for (app, program, labels, expected) in cases {
        let run = reopened(|root| done(root, app, program, labels.clone()));
        assert_eq!(run.as_ref().map(argv), expected, "{app} {labels}");
    }
}

/// npm 把整句寫成自己的名稱、其他參數清成空字串：模型要從開終端機時的指令找回來。
#[test]
fn an_agent_run_through_npx_keeps_its_model() {
    let run = reopened(|root| {
        let title = ["npm exec @openai/codex -m gpt-5.5", "", "", "", ""];
        let mut terminal = done(root, "codex", &title, json!({}));
        (terminal["pid"], terminal["foreground"]["pid"]) = (json!(7), json!(7));
        terminal["argv"] = json!(["npx", "-y", "@openai/codex", "-m", "gpt-5.5"]);
        terminal
    });
    assert_eq!(argv(&run.unwrap()), ["codex", "resume", "--no-daemon", "-m", "gpt-5.5"]);
}

#[test]
fn a_terminal_is_not_reopened() {
    assert_eq!(reopened(|root| json!({ "address": "t18k", "cwd": root.join("acme-web") })), None);
}

/// 還沒說過話的對話不存在，Claude Code 接不回來：確定沒說過時用同一個編號重新開，看不出來時打開它的清單。
#[test]
fn a_conversation_is_resumed_only_when_it_is_known_to_exist() {
    let (new, again) = (["claude", "--session-id", SESSION], ["claude", "--resume", SESSION]);
    let list = ["claude", "--resume"];
    let cases: [(&[&str], Value, &[&str]); 9] = [
        (&new, json!("idle"), &new),
        // 第一輪還沒做完。
        (&new, json!("working"), &again),
        (&new, json!("error"), &again),
        // 停在「信任這個資料夾？」，或第一輪就在問使用者。
        (&new, json!("blocked"), &list),
        // 剛開還沒回報狀態，或沒有裝 hc 的整合。
        (&new, Value::Null, &list),
        // 接回來之後還沒說話就關掉的，對話是有的。
        (&again, json!("idle"), &again),
        (&again, Value::Null, &again),
        // 看不出它是怎麼開的。
        (&["claude"], json!("idle"), &list),
        (&["claude"], json!("working"), &again),
    ];
    for (program, state, expected) in cases {
        let run = reopened(|root| {
            let mut terminal = done(root, "claude-code", program, json!({ "speclink-herd.session": SESSION }));
            terminal["turn"] = json!(0);
            terminal["status"] = if state.is_null() { Value::Null } else { json!({ "state": state, "app": "claude-code" }) };
            terminal
        });
        assert_eq!(argv(&run.unwrap()), expected, "{program:?} {state}");
    }
    // Pi 的編號不存在時就建立，不必分辨。
    let run = reopened(|root| {
        let mut terminal = done(root, "pi", &["pi", "--session-id", SESSION], json!({ "speclink-herd.session": SESSION }));
        (terminal["turn"], terminal["status"]) = (json!(0), Value::Null);
        terminal
    });
    assert_eq!(argv(&run.unwrap()), ["pi", "--session-id", SESSION]);
}

/// 打開清單之後，使用者選的可能是別段對話：不再帶著舊的編號，再關掉時才不會當成那一段。
#[test]
fn the_old_conversation_is_forgotten_once_its_list_is_opened() {
    let setup = ready(|root| {
        let labels = json!({ "speclink-herd.session": SESSION });
        let mut terminal = done(root, "claude-code", &["claude", "--session-id", SESSION], labels);
        (terminal["turn"], terminal["status"]) = (json!(0), json!({ "state": "blocked", "app": "claude-code" }));
        json!([terminal])
    });
    close(&setup);
    reopen(&setup).unwrap();
    let first = setup.core.calls("terminal.run").remove(0);
    assert_eq!(argv(&first), ["claude", "--resume"]);
    // 選了一段對話、說過話之後又關掉。
    setup.core.set_terminals(json!([done(&setup.root, "claude-code", &["claude", "--resume"], first["labels"].clone())]));
    eventually("在清單上", || setup.state().projects[0].rows.iter().any(|row| row.state == Some(RowState::Done)));
    close(&setup);
    reopen(&setup).unwrap();
    assert_eq!(argv(&setup.core.calls("terminal.run")[1]), ["claude", "--resume"]);
}

/// 關掉沒有清單的 agent 或一般終端機，不影響更早關掉、還打得開的那一個。
#[test]
fn closing_one_that_cannot_come_back_keeps_the_one_before_it() {
    let setup = ready(|root| {
        let folder = root.join("acme-web");
        let mut agy = done(root, "antigravity", &["agy"], json!({}));
        agy["address"] = json!("t18m");
        json!([done(root, "codex", &["codex"], json!({})), agy, { "address": "t18n", "cwd": folder }])
    });
    assert_eq!(close(&setup), Outcome::Closed { reopens: true });
    for address in ["t18m", "t18n"] {
        let closing = Closing { address: address.to_string(), seen_state: None };
        assert_eq!(setup.herd.close(&[closing], true)[0].outcome, Outcome::Closed { reopens: false });
    }
    assert!(setup.state().projects[0].reopens);
    reopen(&setup).unwrap();
    assert_eq!(argv(&setup.core.calls("terminal.run")[0])[0], "codex");
}

#[test]
fn the_labels_that_say_what_it_is_about_come_back() {
    let labels = json!({
        "speclink.change": "bulk-export", "speclink.discussion": "exports", "speclink.skill": "speclink-apply",
        "speclink.check": "test:tsk_1",
        "speclink-herd.session": SESSION, "herdr.space": "sp1", "flockbell.source": "elsewhere",
        "flockbell.open": "speclink-herd://agent/t18k",
        "flockbell.seen": "3", "herdr.seen": "3", "herdr.tab": "tb1", "where": "speclink",
        // 剛換過專案、還沒改好的：以左欄把它列在哪裡為準，不抄這個。
        "speclink-herd.project": "/work/acme-api",
    });
    let run = reopened(|root| done(root, "claude-code", &["claude"], labels.clone())).unwrap();
    assert_eq!(
        run["labels"],
        json!({
            "speclink.change": "bulk-export", "speclink.discussion": "exports", "speclink.skill": "speclink-apply",
            "speclink.check": "test:tsk_1",
            "speclink-herd.session": SESSION, "herdr.space": "sp1", "flockbell.source": "speclink-herd",
            // 它就在 `acme-web` 的資料夾裡關掉。
            "speclink-herd.project": run["cwd"],
        })
    );
}

/// 關掉時不在專案的資料夾裡：回到那個資料夾，仍然列在關掉前的專案底下。
#[test]
fn one_that_had_left_the_folder_goes_back_to_the_same_project() {
    let setup = ready(|root| {
        std::fs::create_dir_all(root.join("playground")).unwrap();
        let mut terminal = done(root, "claude-code", &["claude"], json!({ "speclink-herd.project": root.join("acme-web") }));
        terminal["foreground"]["cwd"] = json!(root.join("playground"));
        json!([terminal])
    });
    assert_eq!(close(&setup), Outcome::Closed { reopens: true });
    assert_eq!(reopen(&setup), Ok("t9".to_string()));
    let run = setup.core.calls("terminal.run").remove(0);
    let playground = setup.root.join("playground");
    assert_eq!((&run["cwd"], &run["labels"]["speclink-herd.project"]), (&json!(playground), &json!(setup.root.join("acme-web"))));
    setup.core.set_terminals(json!([{ "address": "t9", "cwd": playground, "labels": run["labels"] }]));
    eventually("在原本的專案底下", || setup.state().projects[0].rows.iter().any(|row| row.address == "t9"));
}

/// 沒有變更與討論時，左欄的名稱就是那一句：接的是同一段對話，名稱也要相同。
#[test]
fn the_line_the_agent_wrote_comes_back() {
    let task = |labels: Value| {
        let run = reopened(|root| done(root, "claude-code", &["claude"], labels.clone())).unwrap();
        run["labels"].get("speclink-herd.task").cloned()
    };
    assert_eq!(task(json!({ "speclink-herd.task": "修登入頁的錯字" })), Some(json!("修登入頁的錯字")));
    assert_eq!(task(json!({ "speclink.change": "bulk-export" })), None);
}

/// 關掉之後，那一項已經交給別的 agent，或有了結果：重新打開的不再寫在那一項上。
#[test]
fn an_item_that_was_settled_in_the_meantime_does_not_come_back() {
    // 代測過的留下 `test:`，才不會算成在做那個變更。
    let cases = [("fix:tsk_1", None), ("test:tsk_1", Some("test:")), ("fix:tsk_2", Some("fix:tsk_2"))];
    for (check, back) in cases {
        let setup = ready(|root| json!([done(root, "claude-code", &["claude"], json!({ "speclink.check": check }))]));
        assert_eq!(close(&setup), Outcome::Closed { reopens: true });
        let work = StepWork { check: Some("fix:tsk_1".to_string()), ..StepWork::default() };
        setup.herd.forget_others(&setup.root.join("acme-web"), &work, "t20");
        reopen(&setup).unwrap();
        assert_eq!(setup.core.calls("terminal.run")[0]["labels"].get("speclink.check"), back.map(|to| json!(to)).as_ref(), "{check}");
    }
}

/// 那一項在重新打開的途中才有結果：打開的那一個仍然算用掉，同一段對話不會再開一次。
#[test]
fn an_item_that_is_settled_while_reopening_does_not_open_it_twice() {
    let setup = ready(|root| json!([done(root, "claude-code", &["claude"], json!({ "speclink.check": "fix:tsk_1" }))]));
    close(&setup);
    setup.core.delay("terminal.run", Duration::from_millis(300));
    let (herd, project) = (setup.herd.clone(), setup.root.join("acme-web"));
    let reopening = std::thread::spawn(move || herd.reopen(&project, &display()));
    eventually("正在打開", || !setup.core.calls("terminal.run").is_empty());
    let work = StepWork { check: Some("fix:tsk_1".to_string()), ..StepWork::default() };
    setup.herd.forget_others(&setup.root.join("acme-web"), &work, "t20");
    assert_eq!(reopening.join().unwrap(), Ok("t9".to_string()));
    appear(&setup);
    assert_eq!(reopen(&setup), Err(StartError::Failed { reason: "error.nothingToReopen".to_string() }));
}

/// 在 worktree 裡工作的 agent 回到 worktree；worktree 已經移除時說明原因，不開。
#[test]
fn it_goes_back_to_its_own_folder_or_says_the_folder_is_gone() {
    let setup = ready(|root| {
        let mut terminal = done(root, "claude-code", &["claude"], json!({}));
        std::fs::create_dir_all(root.join("acme-web/apps")).unwrap();
        terminal["foreground"]["cwd"] = json!(root.join("acme-web/apps"));
        json!([terminal])
    });
    assert_eq!(close(&setup), Outcome::Closed { reopens: true });
    let folder = setup.root.join("acme-web/apps");
    std::fs::remove_dir(&folder).unwrap();
    assert_eq!(reopen(&setup), Err(StartError::FolderMissing));
    assert_eq!(setup.core.calls("terminal.run"), [Value::Null; 0]);
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(reopen(&setup), Ok("t9".to_string()));
    assert_eq!(setup.core.calls("terminal.run")[0]["cwd"], json!(folder));
    // 每個專案只記最後一個，用過就沒有了。
    appear(&setup);
    assert_eq!(reopen(&setup), Err(StartError::Failed { reason: "error.nothingToReopen".to_string() }));
}

#[test]
fn an_agent_that_did_not_come_back_can_be_tried_again() {
    let setup = ready(|root| json!([done(root, "codex", &["codex"], json!({}))]));
    close(&setup);
    // 開了，但馬上就結束，沒有出現在清單上。
    assert_eq!(reopen(&setup), Ok("t9".to_string()));
    assert!(setup.state().projects[0].reopens);
    setup.core.refuse("terminal.run");
    assert!(reopen(&setup).is_err());
    assert!(setup.state().projects[0].reopens);
}
