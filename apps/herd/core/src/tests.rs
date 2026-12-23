use std::fs;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::link::fake_core::FakeCore;
use crate::link::Timing;
use crate::projects::AddOutcome;

const WAIT: Duration = Duration::from_secs(5);

struct Setup {
    core: FakeCore,
    herd: Herd,
    changes: Receiver<State>,
    root: PathBuf,
}

/// 開一個連到假核心的 app；`prepare` 在打開之前擺好專案與終端機。
fn open(core: FakeCore, prepare: impl FnOnce(&FakeCore, &Path)) -> Setup {
    let root = core.dir().canonicalize().unwrap();
    prepare(&core, &root);
    let timing = Timing {
        retry: Duration::from_millis(50),
        merge: Duration::from_millis(20),
        refresh: Duration::from_millis(50),
        ..Timing::default()
    };
    let config = Config {
        projects_file: root.join("settings/projects.json"),
        home: Some(root.join("home")),
        target: Target { socket: Some(core.socket.clone()), hc_dirs: vec![], timing },
    };
    let (tx, changes) = channel();
    let herd = Herd::open(config, move |state| {
        let _ = tx.send(state.clone());
    });
    Setup { core, herd, changes, root }
}

fn repo(root: &Path, name: &str) -> PathBuf {
    fs::create_dir_all(root.join(name).join(".git")).unwrap();
    root.join(name)
}

fn listed(root: &Path, projects: &[&Path]) {
    let entries: Vec<_> = projects.iter().map(|path| json!({ "path": path })).collect();
    fs::create_dir_all(root.join("settings")).unwrap();
    let list = json!({ "version": 1, "projects": entries });
    fs::write(root.join("settings/projects.json"), list.to_string()).unwrap();
}

fn terminal(address: &str, folder: &Path) -> serde_json::Value {
    json!({ "address": address, "cwd": folder, "created_ms": 1, "title": "dev" })
}

#[test]
fn the_state_has_the_shape_the_window_expects() {
    let setup = open(FakeCore::start(), |core, root| {
        let (web, api) = (repo(root, "acme-web"), repo(root, "acme-api"));
        listed(root, &[&web]);
        core.set_terminals(json!([terminal("t1", &web), terminal("t2", &api), terminal("t3", &api)]));
    });
    let state = serde_json::to_value(setup.herd.state()).unwrap();
    assert_eq!(
        state,
        json!({
            "connection": { "state": "connected", "version": "0.1.23" },
            "projects": [{
                "path": setup.root.join("acme-web"),
                "name": "acme-web",
                "missing": false,
                "rows": [{
                    "address": "t1", "agent": "terminal", "program": "", "state": null, "waiting": null, "seen": false,
                    "doing": { "kind": "text", "text": "dev" }, "folder": setup.root.join("acme-web"), "created": 1,
                }],
            }],
            "found": [{ "path": setup.root.join("acme-api"), "name": "acme-api", "terminals": 2 }],
            "notice": null,
        })
    );
}

#[test]
fn projects_stay_listed_while_hc_is_not_there() {
    let setup = open(FakeCore::stopped(), |_, root| listed(root, &[&repo(root, "acme-web")]));
    let state = setup.herd.state();
    assert_eq!(state.connection.state, link::ConnectionState::NotInstalled);
    assert_eq!((state.projects.len(), state.projects[0].rows.len()), (1, 0));
}

#[test]
fn adding_a_found_project_lists_its_agents_right_away() {
    let setup = open(FakeCore::start(), |core, root| {
        core.set_terminals(json!([terminal("t1", &repo(root, "acme-api"))]));
    });
    let api = setup.herd.state().found[0].path.clone();
    assert_eq!(setup.herd.add_project(&api).unwrap().outcome, AddOutcome::Added);
    let state = setup.herd.state();
    assert_eq!((state.projects[0].rows.len(), state.found.len()), (1, 0));
    assert_eq!(setup.changes.try_iter().last().unwrap(), state, "同一份內容也送給前端");

    setup.herd.remove_project(&api).unwrap();
    let state = setup.herd.state();
    assert_eq!((state.projects.len(), state.found.len()), (0, 1), "移出後可以再加回來");
}

#[test]
fn only_found_projects_and_the_picked_folder_can_be_added() {
    let setup = open(FakeCore::start(), |_, root| {
        repo(root, "acme-web");
    });
    setup.herd.state();
    let web = setup.root.join("acme-web");
    assert_eq!(setup.herd.add_project(&web), Err("error.notOffered".to_string()));
    setup.herd.picked(Some(&web));
    assert_eq!(setup.herd.add_project(&web).unwrap().outcome, AddOutcome::Added);
    assert_eq!(setup.herd.add_project(&web).unwrap().outcome, AddOutcome::AlreadyListed);
}

#[test]
fn only_listed_folders_that_exist_can_be_opened() {
    let setup = open(FakeCore::start(), |_, root| {
        repo(root, "acme-api");
        listed(root, &[&repo(root, "acme-web"), &root.join("gone")]);
    });
    let web = setup.root.join("acme-web");
    assert_eq!(setup.herd.folder_to_open(&web), Ok(web));
    for path in ["acme-api", "gone"] {
        assert_eq!(setup.herd.folder_to_open(&setup.root.join(path)), Err("error.notFolder".to_string()), "{path}");
    }
}

#[test]
fn an_unchanged_state_is_not_sent_again() {
    let setup = open(FakeCore::start(), |core, root| core.set_terminals(json!([terminal("t1", root)])));
    setup.changes.recv_timeout(WAIT).unwrap();
    let reads = setup.core.calls("terminal.list").len();
    while setup.core.calls("terminal.list").len() < reads + 3 {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(setup.changes.try_recv().is_err(), "定時重讀的結果相同時不通知前端");
}

#[test]
fn only_terminals_on_the_list_can_be_read() {
    let setup = open(FakeCore::start(), |core, root| {
        core.set_terminals(json!([terminal("t1", root)]));
        core.set_screen("hello\n");
    });
    setup.herd.state();
    assert_eq!(setup.herd.last_lines("t1"), Ok("hello".to_string()));
    assert_eq!(setup.herd.last_lines("rohan/t7"), Err("error.terminalGone".to_string()));
    assert_eq!(setup.core.calls("terminal.read").len(), 1);
}

#[test]
fn a_broken_list_file_is_reported() {
    let setup = open(FakeCore::start(), |_, root| {
        listed(root, &[]);
        fs::write(root.join("settings/projects.json"), "{").unwrap();
    });
    let backup = setup.root.join("settings/projects.json.bak");
    assert_eq!(setup.herd.state().notice, Some(Notice::ProjectsReset { backup }));
}
