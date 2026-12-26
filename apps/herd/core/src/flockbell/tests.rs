use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::*;
use crate::board::tests::{change, concluded, discussion, project};
use crate::link::fake_core::{eventually, FakeCore};
use crate::rows::RowState;
use crate::State;
use crate::tests::{listed, open, Setup};

fn agent(address: &str, folder: &Path, change: &str) -> Value {
    json!({
        "address": address, "cwd": folder, "created_ms": 1, "labels": { "speclink.change": change },
        "status": { "state": "working", "app": "claude" },
    })
}

/// `done` 項任務做完、`left` 項還沒。
fn tasks(done: usize, left: usize) -> Vec<bool> {
    [vec![true; done], vec![false; left]].concat()
}

/// 清單上有 `acme-web` 與 `acme-api`，並開始把進度交給 flockbell。第三個值是監看到改變的專案。
fn sharing(prepare: impl FnOnce(&FakeCore, &Path)) -> (Setup, PathBuf, Receiver<PathBuf>) {
    let setup = open(FakeCore::start(), |core, root| {
        let web = project(root, "acme-web");
        listed(root, &[&web, &project(root, "acme-api")]);
        core.keep_documents();
        prepare(core, &web);
    });
    setup.state();
    let (told, heard) = channel();
    setup.herd.share_progress(move |project| {
        let _ = told.send(project.to_path_buf());
    });
    let web = setup.root.join("acme-web");
    (setup, web, heard)
}

/// `bulk-export` 的 8 項任務做完 3 項，由 `t17p` 在做。
fn exporting() -> (Setup, PathBuf, Receiver<PathBuf>) {
    let (setup, web, heard) = sharing(|core, web| {
        change(web, "bulk-export", "", &tasks(3, 5));
        core.set_terminals(json!([agent("t17p", web, "bulk-export")]));
    });
    eventually("有進度", || document(&setup)["items"][0]["progress"] == 37);
    (setup, web, heard)
}

fn document(setup: &Setup) -> Value {
    setup.core.document("flockbell-speclink-herd")
}

fn actions(setup: &Setup) -> Value {
    document(setup)["items"][0]["actions"].clone()
}

fn step(completed: u64, label: &str) -> OfferedStep {
    OfferedStep {
        address: "t17p".into(),
        change: "bulk-export".into(),
        stage: "in-progress".into(),
        completed,
        total: 8,
        label: label.into(),
        text: format!("/speclink-{completed}"),
    }
}

#[test]
fn an_agent_with_a_change_shows_its_name_and_progress() {
    let (setup, web, _) = exporting();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let mut shown = document(&setup);
    let until = shown["items"][0].as_object_mut().unwrap().remove("until_ms").unwrap().as_u64().unwrap();
    // flockbell 每 7 秒才看一次有沒有過期，加起來也要在一分鐘內消失。
    assert!((now + 40_000..=now + 50_000).contains(&until), "{until} 不是大約 50 秒後（現在是 {now}）");
    assert!(shown["color"].as_str().is_some_and(|color| color.len() == 7 && color.starts_with('#')));
    shown.as_object_mut().unwrap().remove("color");
    let item = json!({ "id": "t17p", "terminal": "t17p", "title": "bulk-export", "progress": 37 });
    assert_eq!(shown, json!({ "name": "Speclink Herd", "items": [item] }));

    // 完成第 4 項之後，5 秒內跟著改變。
    change(&web, "bulk-export", "", &tasks(4, 4));
    eventually("進度變成一半", || document(&setup)["items"][0]["progress"] == 50);
}

#[test]
fn only_agents_that_carry_a_change_are_shown() {
    let (setup, ..) = sharing(|core, web| {
        change(web, "bulk-export", "", &tasks(1, 0));
        change(web, "add-team-invites", "", &[]);
        let shell = json!({ "address": "t2", "cwd": web, "created_ms": 1, "labels": { "speclink.change": "bulk-export" } });
        let elsewhere = web.with_file_name("not-listed");
        // 代測手動任務的 agent 可能自己標記了變更，但它不算在做。
        let mut testing = agent("t7", web, "bulk-export");
        testing["labels"]["speclink.check"] = json!("test:tsk_1");
        core.set_terminals(json!([
            agent("t1", web, "bulk-export"),
            shell,
            agent("t3", web, ""),
            agent("t4", &elsewhere, "bulk-export"),
            agent("t5", web, "add-team-invites"),
            agent("t6", web, "already-archived"),
            testing,
        ]));
    });
    eventually("寫好", || !document(&setup).is_null());
    let shown = document(&setup);
    let shown: Vec<_> = shown["items"].as_array().unwrap().iter().map(|item| (&item["id"], &item["progress"])).collect();
    // 還沒有任務的，與已經不在的變更，只有名稱。
    assert_eq!(shown, [(&json!("t1"), &json!(100)), (&json!("t5"), &json!(null)), (&json!("t6"), &json!(null))]);
}

/// 它在別的資料夾裡做同名的變更：這個專案的進度不是它的。
#[test]
fn an_agent_that_left_the_project_folder_shares_nothing() {
    let (setup, web, _) = exporting();
    setup.herd.offer_steps(&web, vec![step(3, "接著做")]);
    eventually("有按鈕", || !actions(&setup).is_null());
    let mut away = agent("t17p", &web.with_file_name("playground"), "bulk-export");
    away["labels"]["speclink-herd.project"] = json!(web);
    setup.core.set_terminals(json!([away]));
    eventually("清掉", || document(&setup).is_null());
    let rows = &setup.state().projects[0].rows;
    assert_eq!(rows.iter().map(|row| row.address.as_str()).collect::<Vec<_>>(), ["t17p"], "仍然在左欄");
}

#[test]
fn a_step_that_no_longer_fits_has_no_button() {
    let (setup, web, _) = exporting();
    assert_eq!(actions(&setup), json!(null));
    setup.herd.offer_steps(&web, vec![step(3, "接著做")]);
    eventually("有按鈕", || actions(&setup) == json!([{ "label": "接著做", "send": "/speclink-3" }]));

    change(&web, "bulk-export", "", &tasks(4, 4));
    eventually("進度變成一半", || document(&setup)["items"][0]["progress"] == 50);
    assert_eq!(actions(&setup), json!(null), "任務數不同了");
    setup.herd.offer_steps(&web, vec![step(4, "接著做")]);
    eventually("有新的按鈕", || actions(&setup) == json!([{ "label": "接著做", "send": "/speclink-4" }]));

    let ready = OfferedStep { stage: "ready".into(), ..step(4, "合併") };
    let another = OfferedStep { address: "t1".into(), ..step(4, "合併") };
    let elsewhere = OfferedStep { change: "add-team-invites".into(), ..step(4, "合併") };
    for (steps, why) in [(vec![ready], "階段不同"), (vec![another, elsewhere], "不是它的"), (vec![], "整份取代")] {
        setup.herd.offer_steps(&web, vec![step(4, "接著做")]);
        eventually("有按鈕", || !actions(&setup).is_null());
        setup.herd.offer_steps(&web, steps);
        eventually(why, || actions(&setup).is_null());
    }
}

#[test]
fn the_document_is_renewed_before_it_runs_out() {
    let (setup, ..) = exporting();
    let until = || document(&setup)["items"][0]["until_ms"].as_u64().unwrap();
    let first = until();
    eventually("續了一次", || until() > first);
    let written = setup.core.calls("doc.set").len();
    assert!(written < 10, "內容沒有改變，卻寫了 {written} 次");
}

#[test]
fn a_renewal_that_fails_is_tried_again_before_the_old_one_runs_out() {
    let (setup, ..) = exporting();
    let before = setup.core.calls("doc.set").len();
    setup.core.refuse("doc.set");
    // 每 500 毫秒續一次；只等下一輪的話，這段時間最多試四次。
    std::thread::sleep(Duration::from_millis(2000));
    let tried = setup.core.calls("doc.set").len() - before;
    assert!(tried > 8, "只試了 {tried} 次");
    // flockbell 上還有舊的那一份，結束時仍然要清。
    setup.herd.stop_sharing();
    assert!(setup.core.calls("doc.set").last().unwrap()["value"].is_null());
}

#[test]
fn a_document_someone_else_just_wrote_is_read_again() {
    let (setup, web, _) = exporting();
    setup.core.race_documents(1);
    change(&web, "bulk-export", "", &tasks(4, 4));
    eventually("重讀之後寫進去", || document(&setup)["items"][0]["progress"] == 50);
    // 又撞上一次時不一直搶，等下一次再寫。
    setup.core.race_documents(2);
    change(&web, "bulk-export", "", &tasks(6, 2));
    eventually("下一次寫進去", || document(&setup)["items"][0]["progress"] == 75);
}

#[test]
fn a_core_without_documents_still_does_everything_else() {
    let setup = open(FakeCore::start(), |core, root| {
        let web = project(root, "acme-web");
        change(&web, "bulk-export", "", &tasks(3, 5));
        listed(root, &[&web]);
        core.set_terminals(json!([agent("t17p", &web, "bulk-export")]));
    });
    setup.herd.share_progress(|_| {});
    let asked = || setup.core.methods_called().iter().any(|method| method == "doc.get");
    eventually("問過一次", asked);
    assert_eq!(setup.state().projects[0].rows.len(), 1);
    assert!(setup.herd.board(&setup.root.join("acme-web")).is_ok());
    // hc 更新之後就有了。
    setup.core.keep_documents();
    eventually("寫進去", || !document(&setup).is_null());
}

#[test]
fn nothing_is_left_when_the_app_quits() {
    let (setup, web, _) = exporting();
    setup.herd.stop_sharing();
    assert_eq!(document(&setup), Value::Null);
    let written = setup.core.calls("doc.set").len();
    change(&web, "bulk-export", "", &tasks(4, 4));
    std::thread::sleep(Duration::from_millis(1200));
    assert_eq!(setup.core.calls("doc.set").len(), written);

    let (untouched, ..) = sharing(|_, _| {});
    std::thread::sleep(Duration::from_millis(700));
    untouched.herd.stop_sharing();
    assert!(untouched.core.calls("doc.set").is_empty(), "沒有寫過，不必清");
}

#[test]
fn the_projects_watched_follow_the_labels() {
    let (setup, web, heard) = exporting();
    let api = setup.root.join("acme-api");
    // 剛寫好的檔案，系統可能在開始監看之後才說。
    let settle = || while heard.recv_timeout(Duration::from_millis(600)).is_ok() {};
    let next = || heard.recv_timeout(Duration::from_secs(5));
    // 剛開始監看時說一次：之前的改變沒有人看到。
    assert_eq!(next(), Ok(web.clone()));
    settle();
    change(&api, "add-sso-login", "", &tasks(0, 1));
    change(&web, "bulk-export", "", &tasks(4, 4));
    assert_eq!(next(), Ok(web.clone()));

    settle();
    setup.core.set_terminals(json!([agent("t17p", &api, "add-sso-login")]));
    assert_eq!(next(), Ok(api.clone()));
    eventually("換成另一個專案的", || document(&setup)["items"][0]["title"] == "add-sso-login");
    settle();
    change(&web, "bulk-export", "", &tasks(5, 3));
    change(&api, "add-sso-login", "", &tasks(1, 0));
    assert_eq!(next(), Ok(api.clone()));

    setup.core.set_terminals(json!([agent("t17p", &api, "")]));
    eventually("清掉", || document(&setup).is_null());
    settle();
    change(&api, "add-sso-login", "", &tasks(1, 1));
    assert!(heard.recv_timeout(Duration::from_millis(1200)).is_err());
}

/// 左欄要寫出討論的回合數，但 flockbell 只顯示變更的進度。
#[test]
fn a_project_with_only_a_discussion_is_watched_but_not_shared() {
    let talking = |address: &str, folder: &Path| {
        let mut agent = agent(address, folder, "");
        agent["labels"] = json!({ "speclink.discussion": "rewrite-install-guide" });
        agent
    };
    let (setup, web, heard) = sharing(|core, web| {
        discussion(web, "rewrite-install-guide");
        let api = web.with_file_name("acme-api");
        discussion(&api, "rewrite-install-guide");
        // 一般終端機與代測中的 agent 都不算在談。
        let mut shell = talking("t2", &api);
        shell.as_object_mut().unwrap().remove("status");
        let mut testing = talking("t3", &api);
        testing["labels"]["speclink.check"] = json!("test:tsk_1");
        core.set_terminals(json!([talking("t1b8", web), shell, testing]));
    });
    let settle = || while heard.recv_timeout(Duration::from_millis(600)).is_ok() {};
    assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok(web.clone()));
    settle();

    let write_a_round = |project: &Path| {
        let record = project.join("speclink/discussions/rewrite-install-guide.md");
        let text = std::fs::read_to_string(&record).unwrap();
        std::fs::write(&record, format!("{text}\n## Rounds\n\n### Round 3\n")).unwrap();
    };
    write_a_round(&web);
    assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok(web.clone()));
    settle();
    write_a_round(&web.with_file_name("acme-api"));
    assert!(heard.recv_timeout(Duration::from_millis(1200)).is_err());
    assert!(setup.core.calls("doc.set").is_empty(), "沒有標記變更的 agent，不寫給 flockbell");
}

/// 規劃三刀的 `export-plan`；`promoted` 是已經轉出的。
fn planned(project: &Path, promoted: &str) {
    concluded(project, "export-plan", "");
    let record = project.join("speclink/discussions/export-plan.md");
    let text = std::fs::read_to_string(&record).unwrap();
    let head = format!("status: promoted\npromoted_to: {promoted}\n");
    std::fs::write(&record, text.replacen("status: open\n", &head, 1)).unwrap();
}

const TWO_CUTS: &str = "add-export-page, add-export-history";
const EVERY_CUT: &str = "add-export-page, add-export-history, add-export-mail";

/// 寫 `export-plan` 的提案、最後寫的是 `add-export-history` 的 agent。
fn proposing(address: &str, folder: &Path, state: &str) -> Value {
    json!({
        "address": address, "cwd": folder, "created_ms": 1,
        "labels": {
            "speclink.change": "add-export-history", "speclink.discussion": "export-plan",
            "speclink.skill": "speclink-propose", "speclink-herd.project": folder.with_file_name("acme-web"),
        },
        "status": { "state": state, "app": "claude" },
    })
}

/// `t20b` 正在寫第二刀，而且已經知道 `export-plan` 還剩一刀；`others` 是同一個專案的其他 agent。
fn proposing_the_second_cut(others: &[Value]) -> (Setup, PathBuf, Receiver<PathBuf>) {
    let (setup, web, heard) = sharing(|core, web| {
        planned(web, TWO_CUTS);
        change(web, "add-export-page", "", &tasks(0, 2));
        change(web, "add-export-history", "", &tasks(0, 2));
        change(web, "bulk-export", "", &tasks(3, 5));
        core.set_terminals([&[proposing("t20b", web, "working")], others].concat().into());
    });
    eventually("讀過專案的規格", || document(&setup)["items"][0]["progress"] == 0);
    (setup, web, heard)
}

/// `acme-web` 裡的這個 agent。
fn row_of(state: State, address: &str) -> Row {
    state.projects[0].rows.iter().find(|row| row.address == address).expect(address).clone()
}

fn name(setup: &Setup, address: &str) -> String {
    row_of(setup.state(), address).name.text
}

#[test]
fn an_agent_that_stopped_proposing_is_named_after_the_discussion_until_every_cut_is_promoted() {
    let (setup, web, _) = proposing_the_second_cut(&[]);
    assert_eq!(name(&setup, "t20b"), "add-export-history", "還在寫");

    setup.changes.try_iter().for_each(drop);
    let playground = web.with_file_name("playground");
    setup.core.set_terminals(json!([proposing("t20b", &web, "done"), proposing("t9", &playground, "done")]));
    // 系統通知用的就是狀態變成做完的那一份。
    let sent = std::iter::from_fn(|| setup.changes.recv_timeout(Duration::from_secs(5)).ok());
    let done = sent.map(|state| row_of(state, "t20b")).find(|row| row.state == Some(RowState::Done)).expect("沒有收到做完");
    assert_eq!((done.name.text.as_str(), done.work.change, done.work.discussion.as_deref()), ("export-plan", None, Some("export-plan")));
    eventually("離開專案的也列出來", || setup.state().projects[0].rows.len() == 2);
    assert_eq!(name(&setup, "t9"), "add-export-history", "離開專案資料夾的不算在做這個專案的討論");

    planned(&web, EVERY_CUT);
    eventually("換回最後寫的變更", || name(&setup, "t20b") == "add-export-history");
}

/// 和核心斷線，發生了 `meanwhile`，再接回來時 `t20b` 已經停下來。
/// 回傳接回來的第一份內容裡它的名稱：系統通知用的就是那一份，發出去就改不回來。
fn name_after_a_disconnection(setup: &Setup, web: &Path, meanwhile: impl FnOnce()) -> String {
    setup.core.stop();
    eventually("左欄空了", || setup.herd.state().projects[0].rows.is_empty());
    std::thread::sleep(Duration::from_millis(700)); // 讓監看專案的執行緒也看過空的左欄
    meanwhile();
    setup.changes.try_iter().for_each(drop);
    setup.core.set_terminals(json!([proposing("t20b", web, "done")]));
    setup.core.listen();
    let mut sent = std::iter::from_fn(|| setup.changes.recv_timeout(Duration::from_secs(5)).ok());
    let back = sent.find(|state| !state.projects[0].rows.is_empty()).expect("沒有接回來");
    row_of(back, "t20b").name.text
}

/// 監看專案的執行緒知道 `export-plan` 還有沒有刀沒轉出；還沒讀過時是 `None`。
fn knows_of_cuts_left(setup: &Setup, web: &Path) -> Option<bool> {
    setup.herd.data().with_cuts_left.get(web).map(|discussions| discussions.contains("export-plan"))
}

#[test]
fn an_agent_that_finished_while_disconnected_is_named_after_the_discussion_right_away() {
    let (setup, web, _) = proposing_the_second_cut(&[]);
    assert_eq!(name_after_a_disconnection(&setup, &web, || ()), "export-plan");
}

#[test]
fn an_agent_that_finished_every_cut_while_disconnected_keeps_its_last_change() {
    let (setup, web, _) = proposing_the_second_cut(&[]);
    let promote_the_rest = || {
        planned(&web, EVERY_CUT);
        eventually("斷線時也讀到了", || knows_of_cuts_left(&setup, &web) == Some(false));
    };
    assert_eq!(name_after_a_disconnection(&setup, &web, promote_the_rest), "add-export-history");
}

/// 斷線之前還沒有任何 agent 標記變更。
#[test]
fn the_cuts_left_are_known_before_an_agent_writes_its_first_proposal() {
    let (setup, web, _) = sharing(|core, web| {
        planned(web, TWO_CUTS);
        let mut discussing = proposing("t20b", web, "working");
        discussing["labels"].as_object_mut().unwrap().remove("speclink.change");
        core.set_terminals(json!([discussing]));
    });
    eventually("讀過專案的規格", || knows_of_cuts_left(&setup, &web) == Some(true));
    assert_eq!(name_after_a_disconnection(&setup, &web, || ()), "export-plan");
}

/// 離開專案的 agent 不算在做標籤上的東西，專案也跟著沒有人看。
#[test]
fn an_agent_that_left_for_a_moment_is_named_after_the_discussion_as_soon_as_it_returns() {
    let (setup, web, _) = proposing_the_second_cut(&[]);
    setup.core.set_terminals(json!([proposing("t20b", &web.with_file_name("playground"), "done")]));
    eventually("不算在做標籤上的東西", || row_of(setup.state(), "t20b").work.discussion.is_none());
    std::thread::sleep(Duration::from_millis(700)); // 讓監看專案的執行緒也看過
    setup.changes.try_iter().for_each(drop);
    setup.core.set_terminals(json!([proposing("t20b", &web, "done")]));
    let sent = std::iter::from_fn(|| setup.changes.recv_timeout(Duration::from_secs(5)).ok());
    let back = sent.map(|state| row_of(state, "t20b")).find(|row| row.work.discussion.is_some()).expect("沒有回來");
    assert_eq!(back.name.text, "export-plan");
}

#[test]
fn an_agent_keeps_its_change_while_the_cuts_left_cannot_be_worked_out() {
    let (setup, web, _) = proposing_the_second_cut(&[]);
    setup.core.set_terminals(json!([proposing("t20b", &web, "idle")]));
    eventually("算在討論上", || name(&setup, "t20b") == "export-plan");
    change(&web, "add-export-page", "depends_on: bulk-export\n", &tasks(0, 2));
    change(&web, "bulk-export", "depends_on: add-export-page\n", &tasks(3, 5));
    eventually("依賴成環，算不出還剩哪些刀", || name(&setup, "t20b") == "add-export-history");
    change(&web, "bulk-export", "", &tasks(3, 5));
    eventually("又算得出來", || name(&setup, "t20b") == "export-plan");
}

#[test]
fn an_agent_working_on_the_discussion_shares_no_change() {
    let ids = |setup: &Setup| {
        let shown = document(setup)["items"].take();
        shown.as_array().into_iter().flatten().map(|item| item["id"].as_str().unwrap().to_string()).collect::<Vec<_>>()
    };
    let (setup, web, heard) = proposing_the_second_cut(&[]);
    let exporting = agent("t30", &web, "bulk-export");
    setup.core.set_terminals(json!([proposing("t20b", &web, "working"), exporting]));
    eventually("兩個都有", || ids(&setup) == ["t30", "t20b"]);
    setup.core.set_terminals(json!([proposing("t20b", &web, "done"), exporting]));
    eventually("只剩標記了變更的", || ids(&setup) == ["t30"]);
    assert_eq!(document(&setup)["items"][0]["progress"], 37, "別的 agent 照舊");

    // 專案裡只剩它時仍然監看：刀都轉出之後要換得回來。
    setup.core.set_terminals(json!([proposing("t20b", &web, "done")]));
    eventually("清掉", || document(&setup).is_null());
    while heard.recv_timeout(Duration::from_millis(600)).is_ok() {}
    planned(&web, EVERY_CUT);
    assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok(web));
    eventually("又是最後寫的變更", || document(&setup)["items"][0]["title"] == "add-export-history");
}

/// app 打開時它早就停下來了：讀完規格之前，不能先寫出它最後寫的變更。
#[test]
fn an_agent_that_had_already_stopped_never_shares_its_last_change() {
    let (setup, ..) = sharing(|core, web| {
        planned(web, TWO_CUTS);
        change(web, "bulk-export", "", &tasks(3, 5));
        core.set_terminals(json!([proposing("t20b", web, "done"), agent("t30", web, "bulk-export")]));
    });
    eventually("寫好", || !document(&setup).is_null());
    let written: Vec<_> = setup.core.calls("doc.set").iter().map(|call| call["value"].to_string()).collect();
    assert!(written.iter().all(|value| !value.contains("t20b")), "{written:?}");
}
