use serde_json::{json, Value};

use super::*;
use crate::close::{Closing, Outcome};
use crate::launch::tests::with_a_core::{display, ready};
use crate::rows::RowState;
use crate::tests::Setup;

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
    // 打開了就不再是「剛關掉的」。
    assert!(!setup.state().projects[0].reopens);
    Some(setup.core.calls("terminal.run").remove(0))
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
        ("claude-code", &["claude", "--model", "opus"], json!({}), Some(vec!["claude", "--resume"])),
        // 沒有清單的，與認不出來的。
        ("antigravity", &["agy"], json!({}), None),
        ("aider", &["aider"], json!({}), None),
    ];
    for (app, program, labels, expected) in cases {
        let run = reopened(|root| done(root, app, program, labels.clone()));
        assert_eq!(run.as_ref().map(argv), expected, "{app} {labels}");
    }
}

#[test]
fn a_terminal_is_not_reopened() {
    assert_eq!(reopened(|root| json!({ "address": "t18k", "cwd": root.join("acme-web") })), None);
}

/// 還沒說過話的對話不存在，Claude Code 接不回來；用同一個編號重新開。
#[test]
fn an_agent_that_never_worked_starts_over_with_the_same_number() {
    let unused = |argv: &'static [&'static str]| {
        move |root: &Path| {
            let mut terminal = done(root, "claude-code", argv, json!({ "speclink-herd.session": SESSION }));
            terminal["turn"] = json!(0);
            terminal["status"]["state"] = json!("idle");
            terminal
        }
    };
    let run = reopened(unused(&["claude", "--session-id", SESSION])).unwrap();
    assert_eq!(argv(&run), ["claude", "--session-id", SESSION]);
    // 接回來之後還沒說話就關掉的，對話是有的。
    let run = reopened(unused(&["claude", "--resume", SESSION])).unwrap();
    assert_eq!(argv(&run), ["claude", "--resume", SESSION]);
}

#[test]
fn the_labels_that_say_what_it_is_about_come_back() {
    let labels = json!({
        "speclink.change": "bulk-export", "speclink.discussion": "exports", "speclink.skill": "speclink-apply",
        "speclink-herd.session": SESSION, "herdr.space": "sp1", "flockbell.source": "elsewhere",
        "flockbell.open": "speclink-herd://agent/t18k",
        "flockbell.seen": "3", "herdr.seen": "3", "herdr.tab": "tb1", "where": "speclink",
    });
    let run = reopened(|root| done(root, "claude-code", &["claude"], labels.clone())).unwrap();
    assert_eq!(
        run["labels"],
        json!({
            "speclink.change": "bulk-export", "speclink.discussion": "exports", "speclink.skill": "speclink-apply",
            "speclink-herd.session": SESSION, "herdr.space": "sp1", "flockbell.source": "speclink-herd",
        })
    );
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
    assert_eq!(reopen(&setup), Err(StartError::Failed { reason: "error.nothingToReopen".to_string() }));
}

#[test]
fn an_agent_that_did_not_come_back_can_be_tried_again() {
    let setup = ready(|root| json!([done(root, "codex", &["codex"], json!({}))]));
    close(&setup);
    setup.core.refuse("terminal.run");
    assert!(reopen(&setup).is_err());
    assert!(setup.state().projects[0].reopens);
}
