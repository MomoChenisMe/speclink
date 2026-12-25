use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{json, Value};

use super::*;
use crate::board::tests::{change, in_worktree, project, with_web, worktree, write};
use crate::tests::Setup;

const EXPORT: &str = "bulk-export";
const PASSED: bool = true;
const CODE: &str = "tsk_01MAMD0MDXQ4T9J3M7W2C8R5VB";
const OPEN_IT: &str = "tsk_01MAMD0MDXA1NDTSN8150PN1HA";
const COMPARE: &str = "tsk_01MAMD0MDX5B2NDDNQAY3B5XTW";

/// 一項做完的程式任務，與兩項手動任務。
const TASKS: &str = "## 1. 匯出

- [x] 1.1 寫檔案 <!-- speclink-task:tsk_01MAMD0MDXQ4T9J3M7W2C8R5VB -->
- [ ] [M] 1.2 匯出一份再打開；驗證：看得到中文 <!-- speclink-task:tsk_01MAMD0MDXA1NDTSN8150PN1HA -->
- [ ] [M] 1.3 和舊的比對 <!-- speclink-task:tsk_01MAMD0MDX5B2NDDNQAY3B5XTW -->
";

fn tasks_file(folder: &Path, name: &str) -> PathBuf {
    folder.join("speclink/changes").join(name).join("tasks.md")
}

fn tasks(folder: &Path, name: &str) -> String {
    fs::read_to_string(tasks_file(folder, name)).unwrap()
}

/// 任務清單是 `tasks` 的變更。
fn with_tasks(project: &Path, name: &str, tasks: &str) {
    change(project, name, "", &[]);
    write(project, &format!("speclink/changes/{name}/tasks.md"), tasks);
}

/// 清單上有 `acme-web`，裡面的 `bulk-export` 有兩項手動任務要試。
fn exporting() -> (Setup, PathBuf) {
    with_web(|_, web| with_tasks(web, EXPORT, TASKS))
}

fn read(setup: &Setup, project: &Path) -> Value {
    serde_json::to_value(setup.herd.read_manual_checks(project).unwrap()).unwrap()
}

/// 有內容的變更。
fn names(checks: &Value) -> Vec<&str> {
    checks["changes"].as_array().unwrap().iter().map(|change| change["name"].as_str().unwrap()).collect()
}

/// 今天通過的：變更與任務。
fn passed(checks: &Value) -> Vec<(&str, &str)> {
    let passed = checks["passed"].as_array().unwrap().iter();
    passed.map(|one| (one["change"].as_str().unwrap(), one["task"].as_str().unwrap())).collect()
}

fn checks_file(setup: &Setup) -> PathBuf {
    setup.root.join("settings/checks.json")
}

/// `checks.json` 裡記著的每一項：任務與時間。
fn kept(setup: &Setup) -> Vec<(String, u64)> {
    let saved: Value = serde_json::from_slice(&fs::read(checks_file(setup)).unwrap()).unwrap();
    let both = |one: &Value| (one["task"].as_str().unwrap().to_string(), one["at"].as_u64().unwrap());
    saved["passed"].as_array().unwrap().iter().map(both).collect()
}

fn hours_ago(hours: i64) -> i64 {
    chrono::Utc::now().timestamp_millis() - hours * 60 * 60 * 1000
}

fn save_checks(root: &Path, passed: Value) {
    write(root, "settings/checks.json", &json!({ "version": 1, "passed": passed }).to_string());
}

#[test]
fn only_changes_with_something_to_try_are_read() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, TASKS);
        change(web, "code-only", "", &[true, false]);
        with_tasks(web, "still-coding", "- [ ] 1.1 寫檔案\n- [ ] [M] 1.2 打開看看\n");
        with_tasks(web, "tried-before", "- [ ] 1.1 寫檔案\n- [x] [M] 1.2 打開看看\n");
        with_tasks(web, "archive/2026-06-30-cleanup", TASKS);
        change(web, "no-tasks-yet", "", &[]);
        fs::remove_file(tasks_file(web, "no-tasks-yet")).unwrap();
    });
    let checks = read(&setup, &web);
    let mut found = names(&checks);
    found.sort();
    assert_eq!(found, [EXPORT, "still-coding"]);
    let export = checks["changes"].as_array().unwrap().iter().find(|change| change["name"] == EXPORT).unwrap();
    assert_eq!(*export, json!({ "name": EXPORT, "tasks": TASKS }));
    assert_eq!((&checks["failed"], &checks["passed"]), (&json!([]), &json!([])));
}

#[test]
fn a_change_with_a_worktree_is_read_and_passed_there() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, &TASKS.replace("[x] 1.1", "[ ] 1.1"));
        in_worktree(web, EXPORT);
        write(&worktree(web, EXPORT), "speclink/changes/bulk-export/tasks.md", TASKS);
    });
    let copy = worktree(&web, EXPORT);
    assert_eq!(read(&setup, &web)["changes"], json!([{ "name": EXPORT, "tasks": TASKS }]));

    let main = tasks(&web, EXPORT);
    setup.herd.pass_check(&web, EXPORT, OPEN_IT, PASSED).unwrap();
    assert_eq!(tasks(&copy, EXPORT), TASKS.replace("[ ] [M] 1.2", "[x] [M] 1.2"));
    assert_eq!(tasks(&web, EXPORT), main);
}

#[test]
fn a_list_that_cannot_be_read_does_not_hide_the_others() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, TASKS);
        with_tasks(web, "locked", TASKS);
        with_tasks(web, "not-text", TASKS);
        fs::write(tasks_file(web, "not-text"), [0xff, 0xfe, 0x00]).unwrap();
    });
    fs::set_permissions(tasks_file(&web, "locked"), fs::Permissions::from_mode(0o000)).unwrap();
    let checks = read(&setup, &web);
    assert_eq!(names(&checks), [EXPORT]);
    let mut failed: Vec<_> = checks["failed"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect();
    failed.sort();
    assert_eq!(failed, ["locked", "not-text"]);
    let reasons = checks["failed"].as_array().unwrap().iter().map(|one| one["reason"].as_str().unwrap());
    assert!(reasons.clone().all(|reason| !reason.is_empty()) && reasons.clone().any(|reason| reason.contains("denied")));
}

#[test]
fn passing_and_taking_it_back_change_only_that_line() {
    let (setup, web) = exporting();
    setup.herd.pass_check(&web, EXPORT, OPEN_IT, PASSED).unwrap();
    assert_eq!(tasks(&web, EXPORT), TASKS.replace("[ ] [M] 1.2", "[x] [M] 1.2"));
    let checks = read(&setup, &web);
    assert_eq!(passed(&checks), [(EXPORT, OPEN_IT)]);
    let at = checks["passed"][0]["at"].as_i64().unwrap();
    assert!((hours_ago(1)..=hours_ago(0)).contains(&at), "{at}");
    assert_eq!(checks["passed"][0].as_object().unwrap().len(), 3);

    setup.herd.pass_check(&web, EXPORT, OPEN_IT, !PASSED).unwrap();
    assert_eq!(tasks(&web, EXPORT), TASKS);
    assert_eq!(read(&setup, &web)["passed"], json!([]));
    assert!(kept(&setup).is_empty());
}

#[test]
fn the_last_one_passed_today_still_shows_the_change() {
    let (setup, web) = exporting();
    for task in [OPEN_IT, COMPARE, OPEN_IT] {
        setup.herd.pass_check(&web, EXPORT, task, PASSED).unwrap();
    }
    let checks = read(&setup, &web);
    assert_eq!(names(&checks), [EXPORT]);
    // 同一項通過兩次只留一筆。
    let mut both = passed(&checks);
    both.sort();
    assert_eq!(both, [(EXPORT, COMPARE), (EXPORT, OPEN_IT)]);
}

#[test]
fn a_task_without_an_id_gets_one_and_is_remembered_by_it() {
    let old = "- [x] 1.1 寫檔案\n- [ ] [M] 1.2 打開看看\n- [ ] [M] 1.3 和舊的比對\n";
    let (setup, web) = with_web(|_, web| with_tasks(web, EXPORT, old));
    setup.herd.pass_check(&web, EXPORT, "2", PASSED).unwrap();
    let text = tasks(&web, EXPORT);
    let line = text.lines().nth(1).unwrap();
    let id = line.split("speclink-task:").nth(1).unwrap().trim_end_matches(" -->");
    assert_eq!(line, format!("- [x] [M] 1.2 打開看看 <!-- speclink-task:{id} -->"));
    assert_eq!(text.replace(line, "- [ ] [M] 1.2 打開看看"), old);
    assert_eq!(passed(&read(&setup, &web)), [(EXPORT, id)]);

    setup.herd.pass_check(&web, EXPORT, id, !PASSED).unwrap();
    assert_eq!(read(&setup, &web)["passed"], json!([]));
}

#[test]
fn an_id_that_looks_like_a_position_does_not_tick_another_task() {
    let text = "- [ ] [M] 1.1 打開看看 <!-- speclink-task:2 -->\n- [ ] [M] 1.2 和舊的比對 <!-- speclink-task:1 -->\n";
    let (setup, web) = with_web(|_, web| with_tasks(web, EXPORT, text));
    setup.herd.pass_check(&web, EXPORT, "2", PASSED).unwrap();
    assert_eq!(tasks(&web, EXPORT), text.replace("[ ] [M] 1.1", "[x] [M] 1.1"));
    assert_eq!(passed(&read(&setup, &web)), [(EXPORT, "2")]);
}

#[test]
fn only_what_passed_today_and_is_still_done_is_listed() {
    let done = TASKS.replace("[ ]", "[x]");
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, &done);
        with_tasks(web, "add-sso-login", TASKS);
        let one = |project: &Path, change: &str, task: &str, at: i64| json!({ "project": project, "change": change, "task": task, "at": at });
        let elsewhere = web.with_file_name("acme-api");
        let kept = [
            one(web, EXPORT, OPEN_IT, hours_ago(36)),
            one(web, EXPORT, COMPARE, hours_ago(0)),
            // 在別的地方取消了、只有程式任務、變更不在了、別的專案。
            one(web, "add-sso-login", OPEN_IT, hours_ago(0)),
            one(web, EXPORT, CODE, hours_ago(0)),
            one(web, "gone", OPEN_IT, hours_ago(0)),
            one(&elsewhere, EXPORT, OPEN_IT, hours_ago(0)),
        ];
        save_checks(web.parent().unwrap(), json!(kept));
    });
    assert_eq!(passed(&read(&setup, &web)), [(EXPORT, COMPARE)]);

    // 下一次記錄時才丟掉以前的；其他專案今天的留著。
    setup.herd.pass_check(&web, "add-sso-login", COMPARE, PASSED).unwrap();
    let kept = kept(&setup);
    assert_eq!(kept.len(), 6);
    assert!(kept.iter().all(|(_, at)| *at as i64 > hours_ago(1)));
}

#[test]
fn a_change_finished_on_another_day_is_not_read() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, &TASKS.replace("[ ]", "[x]"));
        let old = json!([{ "project": web, "change": EXPORT, "task": OPEN_IT, "at": hours_ago(36) }]);
        save_checks(web.parent().unwrap(), old);
    });
    assert_eq!(read(&setup, &web), json!({ "changes": [], "failed": [], "passed": [] }));
}

#[test]
fn a_broken_record_is_set_aside_and_starts_empty() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, TASKS);
        write(web.parent().unwrap(), "settings/checks.json", "{ not json");
    });
    assert_eq!(read(&setup, &web)["passed"], json!([]));
    assert_eq!(fs::read_to_string(setup.root.join("settings/checks.json.bak")).unwrap(), "{ not json");
    setup.herd.pass_check(&web, EXPORT, OPEN_IT, PASSED).unwrap();
    assert_eq!(passed(&read(&setup, &web)), [(EXPORT, OPEN_IT)]);
}

#[test]
fn a_record_that_cannot_be_written_does_not_undo_the_pass() {
    let (setup, web) = exporting();
    // 換成資料夾，寫不進去。
    fs::create_dir_all(checks_file(&setup).join("in-the-way")).unwrap();
    assert_eq!(setup.herd.pass_check(&web, EXPORT, OPEN_IT, PASSED), Ok(()));
    assert!(tasks(&web, EXPORT).contains("[x] [M] 1.2"));
    let checks = read(&setup, &web);
    assert_eq!((names(&checks), &checks["passed"]), (vec![EXPORT], &json!([])));
}

#[test]
fn nothing_is_remembered_when_the_task_list_cannot_be_written() {
    let (setup, web) = exporting();
    let folder = web.join("speclink/changes/bulk-export");
    let mode = fs::metadata(&folder).unwrap().permissions();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
    fs::set_permissions(tasks_file(&web, EXPORT), fs::Permissions::from_mode(0o400)).unwrap();
    let refused = setup.herd.pass_check(&web, EXPORT, OPEN_IT, PASSED);
    fs::set_permissions(&folder, mode).unwrap();
    assert!(refused.is_err());
    assert_eq!(tasks(&web, EXPORT), TASKS);
    assert!(!checks_file(&setup).exists());
}

#[test]
fn only_manual_tasks_of_listed_projects_are_passed() {
    let (setup, web) = with_web(|_, web| {
        with_tasks(web, EXPORT, TASKS);
        with_tasks(web, "archive/2026-06-30-cleanup", TASKS);
        with_tasks(&project(web.parent().unwrap(), "not-listed"), EXPORT, TASKS);
    });
    let gone = || Err("error.checkGone".to_string());
    for task in [CODE, "1", "0", "9", "tsk_01MAMD0MDXNOTHERE000000000", "", "1.2"] {
        assert_eq!(setup.herd.pass_check(&web, EXPORT, task, PASSED), gone(), "{task}");
    }
    for name in ["cleanup", "../acme-web", ""] {
        let refused = setup.herd.pass_check(&web, name, OPEN_IT, PASSED);
        assert_eq!(refused, Err("error.changeGone".to_string()), "{name}");
    }
    let elsewhere = setup.root.join("not-listed");
    let not_listed = || Err("error.notFolder".to_string());
    assert_eq!(setup.herd.pass_check(&elsewhere, EXPORT, OPEN_IT, PASSED), not_listed());
    assert_eq!(setup.herd.read_manual_checks(&elsewhere).map(|_| ()), not_listed());
    assert_eq!((tasks(&web, EXPORT), tasks(&elsewhere, EXPORT)), (TASKS.to_string(), TASKS.to_string()));
    assert!(!checks_file(&setup).exists());
}
