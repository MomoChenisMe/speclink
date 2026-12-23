use std::fs;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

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

impl Setup {
    /// 讀完各專案的檔案之後的內容。
    fn state(&self) -> State {
        let began = Instant::now();
        loop {
            let state = self.herd.state();
            if !state.reading {
                return state;
            }
            assert!(began.elapsed() < WAIT, "一直沒有讀完");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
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
    let state = serde_json::to_value(setup.state()).unwrap();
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
            "reading": false,
        })
    );
}

#[test]
fn projects_stay_listed_while_hc_is_not_there() {
    let setup = open(FakeCore::stopped(), |_, root| listed(root, &[&repo(root, "acme-web")]));
    let state = setup.state();
    assert_eq!(state.connection.state, link::ConnectionState::NotInstalled);
    assert_eq!((state.projects.len(), state.projects[0].rows.len()), (1, 0));
}

#[test]
fn adding_a_found_project_lists_its_agents_right_away() {
    let setup = open(FakeCore::start(), |core, root| {
        core.set_terminals(json!([terminal("t1", &repo(root, "acme-api"))]));
    });
    let api = setup.state().found[0].path.clone();
    assert_eq!(setup.herd.add_project(&api).unwrap().outcome, AddOutcome::Added);
    let state = setup.state();
    assert_eq!((state.projects[0].rows.len(), state.found.len()), (1, 0));
    assert_eq!(setup.changes.try_iter().last().unwrap(), state, "同一份內容也送給前端");

    setup.herd.remove_project(&api).unwrap();
    let state = setup.state();
    assert_eq!((state.projects.len(), state.found.len()), (0, 1), "移出後可以再加回來");
}

/// 少了這些列的內容只要送出過一次，前端就會當成使用者正在看的終端機不見了。
#[test]
fn removing_an_inner_project_never_drops_its_agents() {
    let setup = open(FakeCore::start(), |core, root| {
        let (acme, web, api) = (repo(root, "acme"), repo(root, "acme/apps/web"), repo(root, "acme-api"));
        listed(root, &[&acme, &web, &api]);
        core.set_terminals(json!([terminal("t1", &web), terminal("t2", &acme), terminal("t3", &api)]));
    });
    let state = setup.state();
    while setup.changes.recv_timeout(WAIT).unwrap() != state {}
    setup.herd.remove_project(&setup.root.join("acme/apps/web")).unwrap();
    let first = setup.changes.recv_timeout(WAIT).unwrap();
    let agents = |project: &Project| project.rows.iter().map(|row| row.address.clone()).collect::<Vec<_>>();
    assert_eq!(first.projects.iter().map(agents).collect::<Vec<_>>(), [vec!["t1", "t2"], vec!["t3"]]);
}

#[test]
fn only_found_projects_and_the_picked_folder_can_be_added() {
    let setup = open(FakeCore::start(), |_, root| {
        repo(root, "acme-web");
    });
    setup.state();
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

/// 讀它的檔案會卡住的資料夾，像是在斷線的網路磁碟上：`.git` 是一條沒人寫入的管道，寫入端關閉後才讀得完。
#[cfg(unix)]
fn hanging(root: &Path, silent: &std::io::PipeReader) -> PathBuf {
    use std::os::fd::AsRawFd;

    let folder = root.join("stuck");
    fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(format!("/dev/fd/{}", silent.as_raw_fd()), folder.join(".git")).unwrap();
    folder
}

#[cfg(unix)]
#[test]
fn a_project_folder_that_hangs_does_not_hold_up_the_rest() {
    let (silent, never_written) = std::io::pipe().unwrap();
    let setup = open(FakeCore::start(), |core, root| {
        listed(root, &[&repo(root, "acme-web")]);
        core.set_terminals(json!([terminal("t1", root)]));
        core.set_screen("hello\n");
    });
    setup.state();
    let stuck = hanging(&setup.root, &silent);
    setup.core.set_terminals(json!([terminal("t1", &setup.root), terminal("t2", &stuck)]));

    let (tx, rx) = channel();
    let herd = setup.herd.clone();
    std::thread::spawn(move || {
        // 讀得到 t2 的畫面，表示背景已經拿到新的清單，正要讀那個資料夾。
        while herd.last_lines("t2").is_err() {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(100));
        let _ = tx.send((herd.state().projects.len(), herd.last_lines("t1")));
    });
    assert_eq!(rx.recv_timeout(WAIT).expect("其他動作不該跟著等"), (1, Ok("hello".to_string())));
    drop(never_written);
}

#[cfg(unix)]
#[test]
fn projects_are_listed_and_can_be_removed_while_a_folder_hangs() {
    let (silent, never_written) = std::io::pipe().unwrap();
    let setup = open(FakeCore::start(), |core, root| {
        let (web, stuck) = (repo(root, "acme-web"), hanging(root, &silent));
        listed(root, &[&web, &stuck]);
        core.set_terminals(json!([terminal("t1", &web), terminal("t2", &stuck)]));
    });
    let next = || {
        let state = setup.changes.recv_timeout(WAIT).expect("不該等那個資料夾");
        let agents: usize = state.projects.iter().map(|project| project.rows.len()).sum();
        (state.projects.iter().map(|project| project.name.clone()).collect::<Vec<_>>(), agents, state.reading)
    };
    let remove = |path: PathBuf| {
        let herd = setup.herd.clone();
        std::thread::spawn(move || herd.remove_project(&path))
    };
    assert_eq!(next(), (vec!["acme-web".to_string(), "stuck".to_string()], 0, true));

    let first = remove(setup.root.join("stuck"));
    assert_eq!(next(), (vec!["acme-web".to_string()], 0, true));
    let second = remove(setup.root.join("acme-web"));
    assert_eq!(next(), (vec![], 0, true), "前一次移出還在等，也不擋下一次");

    drop(never_written);
    assert_eq!((first.join().unwrap(), second.join().unwrap()), (Ok(()), Ok(())));
    assert_eq!(next(), (vec![], 0, false));
}

#[test]
fn an_unchanged_state_is_not_sent_again() {
    let setup = open(FakeCore::start(), |core, root| core.set_terminals(json!([terminal("t1", root)])));
    let state = setup.state();
    while setup.changes.recv_timeout(WAIT).unwrap() != state {}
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
    setup.state();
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
    assert_eq!(setup.state().notice, Some(Notice::ProjectsReset { backup }));
}
