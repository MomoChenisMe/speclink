use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::*;
use crate::board::tests::{change, discussion, project, write};
use crate::branches::tests::{commit, git};
use crate::launch::tests::with_a_core::{display, install};
use crate::launch::{Start, StartError};
use crate::link::fake_core::{eventually, FakeCore};
use crate::tests::{listed, open, Setup};
use crate::State;

fn skill(project: &Path, folder: &str, name: &str) {
    write(project, &format!("{folder}/speclink-{name}/SKILL.md"), "---\n---\n");
}

fn on_change(name: &str, skill: &str) -> StepWork {
    StepWork { change: Some(name.to_string()), skill: Some(skill.to_string()), ..StepWork::default() }
}

fn on_discussion(slug: &str, skill: &str) -> StepWork {
    StepWork { discussion: Some(slug.to_string()), skill: Some(skill.to_string()), ..StepWork::default() }
}

/// 處理 `bulk-export` 的一項手動任務；`check` 是 `fix:<任務>` 或 `test:<任務>`。
fn on_check(check: &str) -> StepWork {
    StepWork { change: Some("bulk-export".to_string()), check: Some(check.to_string()), ..StepWork::default() }
}

/// 一個 Claude Code。
fn agent(address: &str, folder: &Path, state: &str, labels: Value) -> Value {
    json!({
        "address": address, "cwd": folder, "created_ms": 1, "labels": labels,
        "status": { "state": state, "app": "claude" },
    })
}

/// 清單上有 `acme-web`（兩個變更、一場討論、Claude Code 的三個技能）與 `acme-api`；開的終端機一律叫 `t9`。
fn ready(prepare: impl FnOnce(&FakeCore, &Path)) -> (Setup, PathBuf) {
    let setup = open(FakeCore::start(), |core, root| {
        let web = project(root, "acme-web");
        change(&web, "bulk-export", "", &[false]);
        change(&web, "add-team-invites", "", &[false]);
        discussion(&web, "export-format");
        for name in ["apply", "quality", "archive", "propose"] {
            skill(&web, ".claude/skills", name);
        }
        listed(root, &[&web, &project(root, "acme-api")]);
        install(root, "claude");
        install(root, "codex");
        core.answer("terminal.run", json!({ "address": "t9" }));
        core.answer("terminal.label", json!({}));
        core.answer("terminal.send", json!({}));
        prepare(core, &web);
    });
    setup.state();
    let web = setup.root.join("acme-web");
    (setup, web)
}

fn start_with(setup: &Setup, agent: &str, folder: Option<&Path>, work: StepWork) -> Result<String, StartError> {
    setup.herd.start(&Start {
        project: setup.root.join("acme-web"),
        agent: Some(agent.to_string()),
        prompt: Some("/speclink-apply bulk-export".to_string()),
        folder: folder.map(Path::to_path_buf),
        work: Some(work),
        display: display(),
    })
}

fn failed<T: From<String>>(reason: &str) -> T {
    reason.to_string().into()
}

#[test]
fn a_new_agent_has_its_labels_and_its_name_from_the_start() {
    let (setup, web) = ready(|_, _| {});
    assert_eq!(start_with(&setup, "claude", None, on_change("bulk-export", "apply")), Ok("t9".to_string()));
    let runs = setup.core.calls("terminal.run");
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    assert_eq!((&run["cwd"], &run["name"]), (&json!(web), &json!("bulk-export")));
    assert_eq!(run["argv"].as_array().unwrap().last().unwrap(), "/speclink-apply bulk-export");
    let label = |key: &str| run["labels"][key].clone();
    assert_eq!(
        [label("speclink.change"), label("speclink.discussion"), label("speclink.skill"), label("flockbell.source")],
        [json!("bulk-export"), json!(null), json!("speclink-apply"), json!("speclink-herd")]
    );
    // 之後只補回得來的網址，工作的標籤沒有分兩次貼。
    let later = setup.core.calls("terminal.label");
    assert_eq!(later, [json!({ "terminal": "t9", "labels": { "flockbell.open": "speclink-herd://agent/t9" } })]);
}

#[test]
fn work_on_a_discussion_is_labelled_too() {
    let (setup, _) = ready(|_, _| {});
    start_with(&setup, "claude", None, on_discussion("export-format", "propose")).unwrap();
    let run = &setup.core.calls("terminal.run")[0];
    assert_eq!(run["labels"]["speclink.discussion"], "export-format");
    assert_eq!(run["labels"]["speclink.skill"], "speclink-propose");
    assert_eq!([&run["labels"]["speclink.change"], &run["name"]], [&json!(null), &json!(null)]);
}

#[test]
fn a_name_that_cannot_be_used_is_left_out() {
    let long = "add-a-change-whose-name-is-longer-than-hc-accepts";
    let (setup, _) = ready(|core, web| {
        change(web, long, "", &[false]);
        core.take_name("bulk-export");
    });
    start_with(&setup, "claude", None, on_change("bulk-export", "apply")).unwrap();
    start_with(&setup, "claude", None, on_change(long, "apply")).unwrap();
    let names: Vec<_> = setup.core.calls("terminal.run").iter().map(|run| run["name"].clone()).collect();
    assert_eq!(names, [json!("bulk-export"), json!(null), json!("add-a-change-whose-name-is-longe")]);
}

#[test]
fn only_the_project_and_its_own_worktrees_can_be_worked_in() {
    let copies = "acme-web.worktrees/bulk-export";
    let (setup, web) = ready(|_, web| {
        git(web, &["init", "--quiet"]);
        git(web, &["add", "."]);
        commit(web);
        for name in ["bulk-export", "gone"] {
            git(web, &["worktree", "add", "--quiet", "-b", name, &format!("../acme-web.worktrees/{name}")]);
        }
        fs::remove_dir_all(web.with_file_name("acme-web.worktrees").join("gone")).unwrap();
        fs::create_dir(web.join("src")).unwrap();
    });
    let work = || on_change("bulk-export", "apply");
    for folder in [web.clone(), setup.root.join(copies)] {
        assert!(start_with(&setup, "claude", Some(&folder), work()).is_ok(), "{folder:?}");
        assert_eq!(setup.core.calls("terminal.run").last().unwrap()["cwd"], json!(folder));
    }
    let opened = setup.core.calls("terminal.run").len();
    for folder in ["acme-api", "acme-web/src", "acme-web.worktrees/gone", "acme-web.worktrees", "nowhere"] {
        let refused = start_with(&setup, "claude", Some(&setup.root.join(folder)), work());
        assert_eq!(refused, Err(StartError::FolderMissing), "{folder}");
    }
    assert_eq!(setup.core.calls("terminal.run").len(), opened);
}

#[test]
fn work_that_is_not_in_the_project_is_not_started() {
    let (setup, _) = ready(|_, web| write(web, "speclink/changes/archive/2026-06-30-cleanup/.meta.yaml", "schema: spec-driven\n"));
    let refused = |work: StepWork| start_with(&setup, "claude", None, work).unwrap_err();
    for name in ["cleanup", "archive/2026-06-30-cleanup", "../acme-api", ""] {
        assert_eq!(refused(on_change(name, "apply")), failed("error.changeGone"), "{name}");
        assert_eq!(refused(on_discussion(name, "propose")), failed("error.discussionGone"), "{name}");
    }
    assert!(setup.core.calls("terminal.run").is_empty());
}

#[test]
fn an_agent_without_the_skills_is_not_started() {
    let (setup, web) = ready(|_, _| {});
    let refused = |agent: &str, skill: &str| start_with(&setup, agent, None, on_change("bulk-export", skill)).unwrap_err();
    let error = refused("codex", "apply");
    assert_eq!(serde_json::to_value(error).unwrap(), json!({ "kind": "skillMissing", "agent": "codex" }));
    let claude = StartError::SkillMissing { agent: AgentKind::Claude };
    assert_eq!(refused("claude", "review"), claude);
    // 接著做兩個技能時，兩個都要有。
    assert_eq!(refused("claude", "archive+commit"), claude);
    assert!(setup.core.calls("terminal.run").is_empty());

    skill(&web, ".claude/skills", "commit");
    skill(&web, ".agents/skills", "apply");
    start_with(&setup, "claude", None, on_change("bulk-export", "archive+commit")).unwrap();
    start_with(&setup, "codex", None, on_change("bulk-export", "apply")).unwrap();
    // 標籤和 Herdr 面板相同，寫第一個技能。
    assert_eq!(setup.core.calls("terminal.run")[0]["labels"]["speclink.skill"], "speclink-archive");
}

#[test]
fn an_empty_skill_and_agents_without_skills_are_refused() {
    let (setup, _) = ready(|_, _| {});
    let custom = setup.herd.add_custom_agent("我的", "my-agent").unwrap().custom[0].id.clone();
    let refused = |agent: &str, skill: &str| start_with(&setup, agent, None, on_change("bulk-export", skill)).unwrap_err();
    assert_eq!(refused("claude", ""), StartError::SkillMissing { agent: AgentKind::Claude });
    for agent in ["terminal", &custom] {
        assert_eq!(refused(agent, "apply"), failed("error.unknownAgent"), "{agent}");
    }
    assert!(setup.core.calls("terminal.run").is_empty());
}

#[test]
fn an_agent_in_a_worktree_needs_the_skills_there() {
    let (setup, web) = ready(|core, web| {
        write(web, ".gitignore", ".claude/\n");
        git(web, &["init", "--quiet"]);
        git(web, &["add", "."]);
        commit(web);
        git(web, &["worktree", "add", "--quiet", "-b", "copy", "../acme-web.worktrees/bulk-export"]);
        let copy = web.with_file_name("acme-web.worktrees").join("bulk-export");
        fs::create_dir(copy.join("src")).unwrap();
        core.set_terminals(json!([agent("t1", &copy.join("src"), "idle", json!({ "speclink.change": "bulk-export" }))]));
    });
    let copy = setup.root.join("acme-web.worktrees/bulk-export");
    let start = || start_with(&setup, "claude", Some(&copy), on_change("bulk-export", "quality"));
    // 技能沒有提交進 git：專案裡有，worktree 裡沒有。
    assert_eq!(start(), Err(failed("error.worktreeSkills")));
    assert_eq!(quality(&setup, &web), Err(failed("error.worktreeSkills")));
    assert!(setup.core.calls("terminal.run").is_empty() && setup.core.calls("terminal.send").is_empty());

    skill(&copy, ".claude/skills", "quality");
    assert!(start().is_ok());
    assert_eq!(quality(&setup, &web), Ok(()));
}

fn leading() -> StepWork {
    StepWork { lead: true, ..StepWork::default() }
}

#[test]
fn a_lead_is_labelled_from_the_start_without_any_change() {
    let (setup, web) = ready(|_, _| {});
    assert_eq!(start_with(&setup, "claude", None, leading()), Ok("t9".to_string()));
    let run = &setup.core.calls("terminal.run")[0];
    assert_eq!((&run["cwd"], &run["name"]), (&json!(web), &json!(null)));
    let mut labels: Vec<_> = run["labels"].as_object().unwrap().keys().filter(|key| key.starts_with("speclink")).collect();
    labels.sort();
    assert_eq!(labels, ["speclink-herd.project", "speclink-herd.session", "speclink.skill"]);
    assert_eq!(run["labels"]["speclink.skill"], "herdr-speclink-lead");
    // 寫了變更也不算在做它。
    let check = Some("test:tsk_1".to_string());
    start_with(&setup, "claude", None, StepWork { lead: true, check, ..on_change("not-there", "quality") }).unwrap();
    let run = &setup.core.calls("terminal.run")[1];
    let others = ["speclink.change", "speclink.check"].map(|key| &run["labels"][key]);
    assert_eq!((&run["name"], others), (&json!(null), [&json!(null); 2]));
    assert_eq!(run["labels"]["speclink.skill"], "herdr-speclink-lead");
}

#[test]
fn a_lead_needs_the_skills_it_hands_out() {
    let (setup, web) = ready(|_, _| {});
    let missing = StartError::SkillMissing { agent: AgentKind::Codex };
    assert_eq!(start_with(&setup, "codex", None, leading()), Err(missing));
    fs::remove_dir_all(web.join(".claude/skills/speclink-apply")).unwrap();
    let missing = StartError::SkillMissing { agent: AgentKind::Claude };
    assert_eq!(start_with(&setup, "claude", None, leading()), Err(missing));
    assert!(setup.core.calls("terminal.run").is_empty());
}

#[test]
fn the_window_leaves_out_what_it_does_not_use() {
    let work: StepWork = serde_json::from_value(json!({ "change": "bulk-export", "skill": "apply" })).unwrap();
    assert!(!work.lead);
    let work: StepWork = serde_json::from_value(json!({ "lead": true })).unwrap();
    assert!(work.lead && work.change.is_none() && work.skill.is_none());
}

#[test]
fn a_lead_is_found_in_any_folder_while_its_agent_runs() {
    let labels = || json!({ "speclink.skill": "herdr-speclink-lead" });
    let leading = |terminal: &dyn Fn(&Path) -> Value| {
        let (setup, _) = ready(|core, web| core.set_terminals(json!([terminal(web)])));
        setup.herd.is_leading()
    };
    assert!(leading(&|web| agent("t1", web, "working", labels())));
    assert!(leading(&|web| agent("t1", web, "idle", labels())));
    assert!(leading(&|web| agent("t1", &web.with_file_name("not-listed"), "working", labels())));
    assert!(!leading(&|web| agent("t1", web, "working", json!({ "speclink.skill": "speclink-apply" }))));
    // agent 結束了，留下 shell。
    let shell = |web: &Path| json!({ "address": "t1", "cwd": web, "created_ms": 1, "labels": labels() });
    assert!(!leading(&shell));
}

/// 正在做 `bulk-export` 的 `t1`，與它現在的狀態。
fn working_on_export(state: &str) -> (Setup, PathBuf) {
    let labels = json!({ "speclink.change": "bulk-export", "speclink.skill": "speclink-apply" });
    ready(|core, web| core.set_terminals(json!([agent("t1", web, state, labels)])))
}

fn quality(setup: &Setup, web: &Path) -> Result<(), WorkError> {
    setup.herd.send_work(web, "t1", "/speclink-quality bulk-export", Some(&on_change("bulk-export", "quality")))
}

#[test]
fn the_next_step_is_sent_first_and_then_labelled() {
    let (setup, web) = working_on_export("idle");
    // hc 要一陣子才回答時，標籤緊接在它回答之後。
    let slow = Duration::from_millis(300);
    setup.core.delay("terminal.send", slow);
    let began = Instant::now();
    assert_eq!(quality(&setup, &web), Ok(()));
    assert!(began.elapsed() < slow + Duration::from_secs(1), "送出之後過了 {:?} 才換好標籤", began.elapsed());
    let sent = json!({ "terminal": "t1", "text": "/speclink-quality bulk-export", "if": "idle" });
    assert_eq!(setup.core.calls("terminal.send"), [sent]);
    let labels = json!({
        "speclink.change": "bulk-export", "speclink.discussion": "", "speclink.skill": "speclink-quality", "speclink.check": "",
        "speclink-herd.task": "",
    });
    assert_eq!(setup.core.calls("terminal.label"), [json!({ "terminal": "t1", "labels": labels })]);
    let order = setup.core.methods_called();
    let at = |method: &str| order.iter().position(|called| called == method).unwrap();
    assert!(at("terminal.send") < at("terminal.label"));
}

#[test]
fn an_agent_that_is_done_also_gets_the_next_step() {
    let (setup, web) = working_on_export("done");
    assert_eq!(quality(&setup, &web), Ok(()));
    // `if` 只認得閒置與工作中，做完的帶了會被拒絕。
    let sent = json!({ "terminal": "t1", "text": "/speclink-quality bulk-export" });
    assert_eq!(setup.core.calls("terminal.send"), [sent]);
}

#[test]
fn a_discussion_replaces_the_change_on_the_label() {
    let (setup, web) = working_on_export("idle");
    let work = on_discussion("export-format", "propose");
    setup.herd.send_work(&web, "t1", "/speclink-propose --from-discussion export-format", Some(&work)).unwrap();
    let labels = json!({
        "speclink.change": "", "speclink.discussion": "export-format", "speclink.skill": "speclink-propose", "speclink.check": "",
        "speclink-herd.task": "",
    });
    assert_eq!(setup.core.calls("terminal.label")[0]["labels"], labels);
}

/// 左欄還沒重讀，它就切到了別的資料夾：這個專案的工作不能送去那裡。使用者自己的技能也一樣。
/// 換到清單上的另一個專案也算，包括放在這個專案裡面的；它還在執行，不能說它已經結束。
#[test]
fn an_agent_that_just_left_the_project_folder_gets_nothing() {
    for (folder, now_in) in [("playground", 0), ("acme-api", 1), ("acme-web/tools/cli", 2)] {
        let (setup, web) = working_on_export("idle");
        let inner = project(&web, "tools/cli");
        setup.herd.picked(Some(&inner));
        setup.herd.add_project(&inner).unwrap();
        let folder = setup.root.join(folder);
        skill(&folder, ".claude/skills", "quality");
        let mut away = agent("t1", &web, "idle", json!({ "speclink-herd.project": web }));
        away["foreground"] = json!({ "name": "claude", "argv": ["claude"], "cwd": folder });
        setup.core.set_terminals(json!([away]));
        let own = || setup.herd.send_work(&web, "t1", "/release-notes", None);
        // 左欄看到它離開之前與之後都一樣。
        for _ in 0..2 {
            let refused = (Err(failed("work.away")), Err(failed("work.away")));
            assert_eq!((quality(&setup, &web), own()), refused, "{folder:?}");
            let moved = |state: State| state.projects[now_in].rows.iter().any(|row| now_in > 0 || row.away);
            eventually("左欄看到了", || moved(setup.state()));
        }
        let calls = |method: &str| setup.core.calls(method);
        assert!(calls("terminal.send").is_empty() && calls("terminal.label").is_empty(), "{folder:?}");
    }
}

/// 新的工作沒有變更或討論可以當名稱時，留著上一件的那一句，左欄會說它還在做上一件。
#[test]
fn work_without_a_name_drops_the_line_about_the_work_before_it() {
    let before = json!({ "speclink-herd.task": "修登入頁的錯字" });
    let (setup, web) = ready(|core, web| {
        skill(web, ".claude/skills", "improve");
        let mut idle = agent("t21c", web, "idle", before.clone());
        idle["status"]["title"] = json!("登入頁");
        core.set_terminals(json!([idle]));
    });
    let name_and_step = || {
        let row = setup.state().projects[0].rows[0].clone();
        (row.name.text, row.step)
    };
    assert_eq!(name_and_step(), ("修登入頁的錯字".to_string(), None));
    let work = StepWork { skill: Some("improve".to_string()), ..StepWork::default() };
    setup.herd.send_work(&web, "t21c", "/speclink-improve", Some(&work)).unwrap();
    // 核心只換掉送去的那幾個標籤，其他的留著；左欄這時寫的是它回報的標題。
    let mut labels = before.clone();
    labels.as_object_mut().unwrap().extend(setup.core.calls("terminal.label")[0]["labels"].as_object().unwrap().clone());
    let mut idle = agent("t21c", &web, "idle", labels);
    idle["status"]["title"] = json!("登入頁");
    setup.core.set_terminals(json!([idle]));
    let improving = Some(rows::Step::Skill { skill: "speclink-improve".to_string() });
    eventually("換成新的工作", || name_and_step() == ("登入頁".to_string(), improving.clone()));
}

#[test]
fn a_skill_of_the_users_own_leaves_the_labels_alone() {
    let (setup, web) = working_on_export("idle");
    let send = || setup.herd.send_work(&web, "t1", "/release-notes 只寫這週的", None);
    assert_eq!(send(), Ok(()));
    let sent = json!({ "terminal": "t1", "text": "/release-notes 只寫這週的", "if": "idle" });
    assert_eq!(setup.core.calls("terminal.send"), [sent]);
    assert!(setup.core.calls("terminal.label").is_empty());
    // 在忙的一樣收不到。
    let labels = json!({ "speclink.change": "bulk-export" });
    setup.core.set_terminals(json!([agent("t1", &web, "working", labels)]));
    assert_eq!(send(), Err(WorkError::Busy));
    assert_eq!(setup.core.calls("terminal.send").len(), 1);
}

#[test]
fn an_agent_that_just_became_busy_gets_nothing() {
    let cases = [
        ("working", WorkError::Busy),
        ("blocked", WorkError::Blocked),
        ("error", failed("work.stuck")),
        ("something-new", failed("work.unclear")),
    ];
    for (state, error) in cases {
        let (setup, web) = working_on_export("idle");
        setup.core.set_terminals(json!([agent("t1", &web, state, json!({ "speclink.change": "bulk-export" }))]));
        assert_eq!(quality(&setup, &web), Err(error), "{state}");
        assert!(setup.core.calls("terminal.send").is_empty(), "{state}");
        assert!(setup.core.calls("terminal.label").is_empty(), "{state}");
    }
}

#[test]
fn a_step_the_core_refuses_changes_no_label() {
    let cases = [("status_mismatch", WorkError::Busy), ("blocked", WorkError::Blocked), ("finished", failed("not now"))];
    for (kind, error) in cases {
        let (setup, web) = working_on_export("idle");
        setup.core.refuse_as("terminal.send", kind);
        assert_eq!(quality(&setup, &web), Err(error), "{kind}");
        assert!(setup.core.calls("terminal.label").is_empty(), "{kind}");
    }
}

#[test]
fn a_label_that_does_not_stick_does_not_undo_the_step() {
    let (setup, web) = working_on_export("idle");
    setup.core.refuse("terminal.label");
    assert_eq!(quality(&setup, &web), Ok(()));
    assert_eq!(setup.core.calls("terminal.send").len(), 1);
}

#[test]
fn only_agents_of_the_project_with_the_skills_get_the_next_step() {
    let (setup, web) = ready(|core, web| {
        let codex = json!({
            "address": "t2", "cwd": web, "created_ms": 1, "labels": {}, "status": { "state": "idle", "app": "codex" },
        });
        let shell = json!({ "address": "t3", "cwd": web, "created_ms": 1 });
        let elsewhere = web.with_file_name("acme-api");
        core.set_terminals(json!([agent("t1", web, "idle", json!({})), codex, shell, agent("t4", &elsewhere, "idle", json!({}))]));
    });
    let send = |address: &str, change: &str, skill: &str| {
        setup.herd.send_work(&web, address, "/speclink-quality bulk-export", Some(&on_change(change, skill))).unwrap_err()
    };
    assert_eq!(serde_json::to_value(send("t2", "bulk-export", "quality")).unwrap(), json!({ "kind": "skillMissing", "agent": "codex" }));
    assert_eq!(send("t1", "bulk-export", "verify"), WorkError::SkillMissing { agent: AgentKind::Claude });
    assert_eq!(send("t1", "cleanup", "quality"), failed("error.changeGone"));
    // 沒有 agent 的、已經結束的；`t4` 還在執行，只是不在這個專案裡。
    for (address, reason) in [("t3", "error.terminalGone"), ("t5", "error.terminalGone"), ("t4", "work.away")] {
        assert_eq!(send(address, "bulk-export", "quality"), failed(reason), "{address}");
    }
    let elsewhere = setup.herd.send_work(&setup.root, "t1", "x", Some(&on_change("bulk-export", "quality")));
    assert_eq!(elsewhere, Err(failed("error.notFolder")));
    assert!(setup.core.calls("terminal.send").is_empty());
}

#[test]
fn a_problem_goes_to_the_agent_without_changing_its_skill() {
    let (setup, web) = working_on_export("idle");
    // 專案裡沒有技能也送得出去：這不是技能。
    fs::remove_dir_all(web.join(".claude")).unwrap();
    setup.herd.send_work(&web, "t1", "登出後是空白頁", Some(&on_check("fix:tsk_1"))).unwrap();
    assert_eq!(setup.core.calls("terminal.send")[0]["text"], "登出後是空白頁");
    let labels = json!({
        "speclink.change": "bulk-export", "speclink.discussion": "", "speclink.check": "fix:tsk_1", "speclink-herd.task": "",
    });
    assert_eq!(setup.core.calls("terminal.label"), [json!({ "terminal": "t1", "labels": labels })]);
}

#[test]
fn a_new_agent_for_a_problem_works_on_the_change() {
    let (setup, web) = ready(|_, _| {});
    start_with(&setup, "claude", None, on_check("fix:tsk_1")).unwrap();
    let run = &setup.core.calls("terminal.run")[0];
    assert_eq!((&run["cwd"], &run["name"]), (&json!(web), &json!("bulk-export")));
    assert_eq!((&run["labels"]["speclink.change"], &run["labels"]["speclink.check"]), (&json!("bulk-export"), &json!("fix:tsk_1")));
    assert_eq!(run["labels"]["speclink.skill"], json!(null));
}

#[test]
fn a_new_agent_for_a_test_does_not_count_as_working_on_the_change() {
    let long = "add-a-change-whose-name-is-longer-than-hc-accepts";
    let (setup, _) = ready(|_, web| change(web, long, "", &[false]));
    start_with(&setup, "claude", None, on_check("test:tsk_1")).unwrap();
    start_with(&setup, "claude", None, StepWork { change: Some(long.to_string()), ..on_check("test:tsk_2") }).unwrap();
    let runs = setup.core.calls("terminal.run");
    assert_eq!([&runs[0]["name"], &runs[1]["name"]], [&json!("test-bulk-export"), &json!("test-add-a-change-whose-name-is-")]);
    let work = runs[0]["labels"].as_object().unwrap().iter().filter(|(key, _)| key.starts_with("speclink."));
    assert_eq!(work.collect::<Vec<_>>(), [(&"speclink.check".to_string(), &json!("test:tsk_1"))]);
    let gone = start_with(&setup, "claude", None, StepWork { change: Some("cleanup".to_string()), ..on_check("test:tsk_1") });
    assert_eq!(gone, Err(failed("error.changeGone")));
}

#[test]
fn an_agent_that_cannot_have_skills_can_still_test() {
    let (setup, _) = ready(|core, _| install(core.dir(), "agy"));
    assert_eq!(start_with(&setup, "antigravity", None, on_check("test:tsk_1")), Ok("t9".to_string()));
    let missing = start_with(&setup, "antigravity", None, on_change("bulk-export", "apply"));
    assert!(matches!(missing, Err(StartError::SkillMissing { agent: AgentKind::Antigravity })), "{missing:?}");
}

/// `t1` 處理過 `fix:<item>`，`t2` 測過 `test:<item>`，`t3` 測的是別的一項，`t4` 在別的專案。
fn tried_before(item: &str) -> (Setup, PathBuf) {
    ready(|core, web| {
        let on = |address: &str, folder: &Path, check: String| agent(address, folder, "idle", json!({ "speclink.check": check }));
        let elsewhere = web.with_file_name("acme-api");
        core.set_terminals(json!([
            on("t1", web, format!("fix:{item}")),
            on("t2", web, format!("test:{item}")),
            on("t3", web, "test:tsk_other".to_string()),
            on("t4", &elsewhere, format!("fix:{item}")),
        ]));
    })
}

/// 換過 `speclink.check` 的終端機，與換成什麼。
fn checks_changed(setup: &Setup) -> Vec<(Value, Value)> {
    let calls = setup.core.calls("terminal.label").into_iter();
    let changed = calls.filter(|call| call["labels"].get("speclink.check").is_some());
    changed.map(|call| (call["terminal"].clone(), call["labels"]["speclink.check"].clone())).collect()
}

#[test]
fn handing_the_same_item_to_another_agent_clears_the_old_labels() {
    // 處理過的拿掉標籤；代測過的留下 `test:`：它的資料夾可能在變更的 worktree 裡，拿掉就會算成在做那個變更。
    let (setup, web) = tried_before("tsk_1");
    setup.herd.send_work(&web, "t3", "空白頁", Some(&on_check("fix:tsk_1"))).unwrap();
    assert_eq!(checks_changed(&setup), [("t3", "fix:tsk_1"), ("t1", ""), ("t2", "test:")].map(|(t, check)| (json!(t), json!(check))));

    let (setup, web) = tried_before("tsk_1");
    setup.herd.send_work(&web, "t1", "還是空白頁", Some(&on_check("fix:tsk_1"))).unwrap();
    assert_eq!(checks_changed(&setup), [("t1", "fix:tsk_1"), ("t2", "test:")].map(|(t, check)| (json!(t), json!(check))));

    let (setup, _) = tried_before("tsk_1");
    start_with(&setup, "claude", None, on_check("test:tsk_1")).unwrap();
    assert_eq!(checks_changed(&setup), [("t1", ""), ("t2", "test:")].map(|(t, check)| (json!(t), json!(check))));
}

#[test]
fn a_problem_that_was_not_sent_clears_nothing() {
    let (setup, web) = tried_before("tsk_1");
    setup.core.refuse_as("terminal.send", "status_mismatch");
    assert_eq!(setup.herd.send_work(&web, "t3", "空白頁", Some(&on_check("fix:tsk_1"))), Err(WorkError::Busy));
    setup.core.refuse("terminal.run");
    assert!(start_with(&setup, "claude", None, on_check("test:tsk_1")).is_err());
    assert!(checks_changed(&setup).is_empty());
}

#[test]
fn passing_an_item_or_taking_it_back_clears_its_labels() {
    let id = "tsk_01MAMD0MDXA1NDTSN8150PN1HA";
    let cleared = [(json!("t1"), json!("")), (json!("t2"), json!("test:"))];
    for passed in [true, false] {
        let (setup, web) = tried_before(id);
        let task = format!("- [{}] [M] 1.1 打開看看 <!-- speclink-task:{id} -->\n", if passed { " " } else { "x" });
        write(&web, "speclink/changes/bulk-export/tasks.md", &task);
        setup.herd.pass_check(&web, "bulk-export", id, passed).unwrap();
        assert_eq!(checks_changed(&setup), cleared, "{passed}");
    }
    // 沒有 ID 的任務用變更與第幾項區分。
    let (setup, web) = tried_before("bulk-export#1");
    write(&web, "speclink/changes/bulk-export/tasks.md", "- [ ] [M] 1.1 打開看看\n");
    setup.herd.pass_check(&web, "bulk-export", "1", true).unwrap();
    assert_eq!(checks_changed(&setup), cleared);
}
