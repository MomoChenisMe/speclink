use std::fs;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use serde_json::json;

use super::*;
use crate::agents::{Environment, Search};
use crate::branches::tests::{commit, git, pushed};
use crate::branches::Branch;
use crate::link::fake_core::FakeCore;
use crate::link::Timing;
use crate::projects::{AddOutcome, Removed};
use crate::stream::{Display, End, Event, Request, Size};

const WAIT: Duration = Duration::from_secs(5);

pub(crate) struct Setup {
    pub core: FakeCore,
    pub herd: Herd,
    /// 送給前端的每一份內容。
    pub changes: Receiver<State>,
    pub root: PathBuf,
}

impl Setup {
    /// 讀完各專案的檔案之後的內容。
    pub fn state(&self) -> State {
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

    /// 送給前端的下一份內容裡，各專案還沒推送的數量；不顯示分支時是 `None`。
    /// 略過還在讀專案檔案的內容：分支可能比它們先讀好。
    fn next_ahead(&self) -> Vec<Option<Option<u32>>> {
        loop {
            let state = self.changes.recv_timeout(WAIT).expect("分支一直沒有更新");
            if !state.reading {
                return ahead(&state);
            }
        }
    }
}

fn ahead(state: &State) -> Vec<Option<Option<u32>>> {
    state.projects.iter().map(|project| project.branch.as_ref().map(|branch| branch.ahead)).collect()
}

/// 開一個連到假核心的 app；`prepare` 在打開之前擺好專案與終端機。
pub(crate) fn open(core: FakeCore, prepare: impl FnOnce(&FakeCore, &Path)) -> Setup {
    open_timed(|_| {}, core, prepare)
}

/// 同 [`open`]；`adjust` 改掉測試用的時間。
pub(crate) fn open_timed(
    adjust: impl FnOnce(&mut Timing),
    core: FakeCore,
    prepare: impl FnOnce(&FakeCore, &Path),
) -> Setup {
    let root = core.dir().canonicalize().unwrap();
    prepare(&core, &root);
    let mut timing = Timing {
        retry: Duration::from_millis(50),
        merge: Duration::from_millis(20),
        refresh: Duration::from_millis(50),
        start: Duration::from_millis(100),
        progress: Duration::from_millis(500),
        labels: Duration::from_millis(500),
        ..Timing::default()
    };
    adjust(&mut timing);
    // 登入 shell 固定是 /bin/sh，agent 只在這個資料夾裡找：不受執行測試的電腦影響。
    let fallback = Environment { path: vec![root.join("bin")], ..Environment::default() };
    let search = Search { home: Some(root.join("home")), shell: None, timeout: Duration::ZERO, fallback };
    let config = Config {
        projects_file: root.join("settings/projects.json"),
        checks_file: root.join("settings/checks.json"),
        desktop_file: root.join("desktop/recent-projects.json"),
        home: Some(root.join("home")),
        target: Target { socket: Some(core.socket.clone()), hc_dirs: vec![], timing },
        agents: Finder::new(search),
        settings: SettingsFile::open(&root.join("settings")),
    };
    let (tx, changes) = channel();
    let herd = Herd::open(config, move |state| {
        let _ = tx.send(state.clone());
    });
    Setup { core, herd, changes, root }
}

pub(crate) fn repo(root: &Path, name: &str) -> PathBuf {
    fs::create_dir_all(root.join(name).join(".git")).unwrap();
    root.join(name)
}

pub(crate) fn listed(root: &Path, projects: &[&Path]) {
    let entries: Vec<_> = projects.iter().map(|path| json!({ "path": path })).collect();
    fs::create_dir_all(root.join("settings")).unwrap();
    let list = json!({ "version": 1, "projects": entries });
    fs::write(root.join("settings/projects.json"), list.to_string()).unwrap();
}

fn terminal(address: &str, folder: &Path) -> serde_json::Value {
    json!({ "address": address, "cwd": folder, "created_ms": 1, "name": "dev" })
}

#[test]
fn a_project_in_the_home_folder_is_written_from_the_tilde() {
    let setup = open(FakeCore::start(), |_, root| {
        listed(root, &[&repo(root, "home/work/acme-web"), &repo(root, "acme-api")]);
    });
    let shown: Vec<_> = setup.state().projects.into_iter().map(|project| project.short_path).collect();
    let full = |folder: &str| setup.root.join(folder).display().to_string();
    let inside = if cfg!(windows) { full("home/work/acme-web") } else { "~/work/acme-web".to_string() };
    assert_eq!(shown, [inside, full("acme-api")]);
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
                "shortPath": setup.root.join("acme-web"),
                "name": "acme-web",
                "missing": false,
                "branch": null,
                "rows": [{
                    "address": "t1", "agent": "terminal", "program": "", "state": null, "waiting": null, "seen": false,
                    "name": { "kind": "text", "text": "dev" }, "step": null,
                    "folder": setup.root.join("acme-web"), "created": 1, "parent": null, "children": 0, "depth": 0, "inWorktree": false,
                    "work": { "change": null, "discussion": null, "skill": null, "focus": null, "check": null },
                }],
                "reopens": false,
            }],
            "found": [{
                "path": setup.root.join("acme-api"),
                "shortPath": setup.root.join("acme-api"),
                "name": "acme-api", "terminals": 2, "agents": 0, "speclink": false, "desktop": false,
            }],
            "unlisted": [
                { "address": "t2", "folder": setup.root.join("acme-api") },
                { "address": "t3", "folder": setup.root.join("acme-api") },
            ],
            "notice": null,
            "reading": false,
        })
    );
}

#[test]
fn a_project_says_its_branch_and_what_is_not_pushed() {
    let setup = open(FakeCore::start(), |_, root| {
        let web = pushed(root, "acme-web");
        commit(&web);
        commit(&web);
        listed(root, &[&web]);
    });
    while setup.next_ahead() != [Some(Some(2))] {}
    let branch = setup.state().projects[0].branch.clone();
    assert_eq!(serde_json::to_value(branch).unwrap(), json!({ "name": "main", "ahead": 2 }));

    // 終端機有變化時重算左欄，分支不會先消失再出現。
    setup.core.set_terminals(json!([terminal("t1", &setup.root.join("acme-web"))]));
    let state = setup.changes.recv_timeout(WAIT).unwrap();
    assert_eq!((state.projects[0].rows.len(), ahead(&state)), (1, vec![Some(Some(2))]));
}

#[test]
fn branches_are_sent_again_only_when_they_change() {
    let often = |timing: &mut Timing| timing.branches = Duration::from_millis(20);
    let setup = open_timed(often, FakeCore::start(), |_, root| {
        listed(root, &[&pushed(root, "acme-web"), &pushed(root, "acme-api")]);
    });
    while setup.next_ahead() != [Some(Some(0)), Some(Some(0))] {}
    let api = setup.root.join("acme-api");
    commit(&api);
    assert_eq!(setup.next_ahead(), [Some(Some(0)), Some(Some(1))], "中間沒有重送相同的內容");
    git(&api, &["push", "--quiet"]);
    assert_eq!(setup.next_ahead(), [Some(Some(0)), Some(Some(0))]);
    git(&api, &["checkout", "--quiet", "-b", "bulk-export"]);
    // 名稱與數量分兩次讀，剛好在中間換分支時，要到下一輪才兩個都對。
    let switched = Some(Branch { name: "bulk-export".to_string(), ahead: None });
    while setup.changes.recv_timeout(WAIT).unwrap().projects[1].branch != switched {}
}

/// 定時重讀要等 10 秒，比測試願意等的久。
#[test]
fn a_new_project_says_its_branch_right_away() {
    let setup = open(FakeCore::start(), |_, root| {
        pushed(root, "acme-web");
    });
    setup.state();
    let web = setup.root.join("acme-web");
    setup.herd.picked(Some(&web));
    setup.herd.add_project(&web).unwrap();
    while setup.next_ahead() != [Some(Some(0))] {}
}

#[test]
fn a_project_that_comes_back_does_not_show_its_old_branch() {
    let setup = open(FakeCore::start(), |_, root| listed(root, &[&pushed(root, "acme-web")]));
    while setup.next_ahead() != [Some(Some(0))] {}
    let web = setup.root.join("acme-web");
    setup.herd.remove_project(&web).unwrap();
    commit(&web);
    setup.herd.picked(Some(&web));
    setup.herd.add_project(&web).unwrap();
    loop {
        let ahead = setup.next_ahead();
        assert_ne!(ahead, [Some(Some(0))], "移出之前的數量");
        if ahead == [Some(Some(1))] {
            break;
        }
    }
}

/// 移出與放回都在讀同一輪的期間時，讀完的清單和開始時一樣。
#[test]
fn a_project_put_back_while_another_is_read_says_its_branch_right_away() {
    let setup = open(FakeCore::start(), |_, root| {
        let (web, slow) = (pushed(root, "acme-web"), pushed(root, "docs-site"));
        listed(root, &[&web, &slow]);
        // 讀 docs-site 的 git 會停在這個管道，直到寫入的那一端關上。
        assert!(std::process::Command::new("mkfifo").arg(root.join("pipe")).status().unwrap().success());
        git(&slow, &["config", "include.path", root.join("pipe").to_str().unwrap()]);
    });
    while setup.next_ahead() != [Some(Some(0)), None] {}
    let pipe = setup.root.join("pipe");
    // 等到 git 停在這裡才打得開。
    let waiting = fs::OpenOptions::new().write(true).open(&pipe).unwrap();
    let web = setup.root.join("acme-web");
    let removed = setup.herd.remove_project(&web).unwrap();
    setup.herd.restore_project(&web, removed.index).unwrap();
    // 先換掉檔案，之後的 git 才不會再停住。
    fs::remove_file(&pipe).unwrap();
    fs::write(&pipe, "").unwrap();
    drop(waiting);
    while setup.next_ahead() != [Some(Some(0)), Some(Some(0))] {}
}

#[test]
fn projects_stay_listed_while_hc_is_not_there() {
    let setup = open(FakeCore::stopped(), |_, root| listed(root, &[&repo(root, "acme-web")]));
    let state = setup.state();
    assert_eq!(state.connection.state, link::ConnectionState::NotInstalled);
    assert_eq!((state.projects.len(), state.projects[0].rows.len()), (1, 0));
}

#[test]
fn a_project_opened_in_speclink_desktop_can_be_added() {
    let setup = open(FakeCore::start(), |_, root| {
        let recent = json!({ "version": 1, "projects": [repo(root, "home/mobile-app")] });
        fs::create_dir_all(root.join("desktop")).unwrap();
        fs::write(root.join("desktop/recent-projects.json"), recent.to_string()).unwrap();
    });
    // 這份清單由另一條執行緒讀，比 hc 連上晚。
    let began = Instant::now();
    while setup.state().found.is_empty() {
        assert!(began.elapsed() < WAIT, "一直沒有讀到");
        std::thread::sleep(Duration::from_millis(5));
    }
    let [found] = &setup.state().found[..] else { panic!("只有這一個") };
    let short = if cfg!(windows) { found.path.display().to_string() } else { "~/mobile-app".to_string() };
    assert_eq!((found.name.as_str(), &found.short_path, found.terminals, found.desktop), ("mobile-app", &short, 0, true));
    setup.herd.add_project(&found.path).unwrap();
    let state = setup.state();
    assert_eq!((state.projects[0].path.clone(), state.found.len()), (found.path.clone(), 0));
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

/// 開它的在別的專案時是最外層；併進同一個專案之後，才接在開它的底下。
#[test]
fn a_terminal_is_nested_only_below_one_in_the_same_project() {
    let setup = open(FakeCore::start(), |core, root| {
        let (acme, web) = (repo(root, "acme"), repo(root, "acme/apps/web"));
        listed(root, &[&acme, &web]);
        let opened = |address: &str, folder: &Path, created: u64, parent: Option<&str>| {
            json!({ "address": address, "cwd": folder, "created_ms": created, "parent": parent })
        };
        core.set_terminals(json!([
            opened("t1", &acme, 1, None),
            opened("t2", &acme, 2, None),
            opened("t3", &web, 3, Some("t1")),
            opened("t4", &web, 4, Some("t3")),
        ]));
    });
    let nested = |project: &Project| project.rows.iter().map(|row| (row.address.clone(), row.depth)).collect::<Vec<_>>();
    let expected = |rows: &[(&str, usize)]| rows.iter().map(|(address, depth)| (address.to_string(), *depth)).collect::<Vec<_>>();
    assert_eq!(
        setup.state().projects.iter().map(nested).collect::<Vec<_>>(),
        [expected(&[("t1", 0), ("t2", 0)]), expected(&[("t3", 0), ("t4", 1)])]
    );
    setup.herd.remove_project(&setup.root.join("acme/apps/web")).unwrap();
    assert_eq!(nested(&setup.state().projects[0]), expected(&[("t1", 0), ("t3", 1), ("t4", 2), ("t2", 0)]));
}

/// 還在執行、不屬於任何專案的，才說得出它在哪裡；有歸屬的不列，不論它現在在哪個資料夾。
#[test]
fn the_terminals_of_no_project_say_which_folder_they_are_in() {
    let setup = open(FakeCore::start(), |core, root| {
        let web = repo(root, "acme-web");
        listed(root, &[&web]);
        let playground = root.join("home/playground");
        let mut away = terminal("t2", &playground);
        away["labels"] = json!({ "speclink-herd.project": web });
        // 換過資料夾的，說的是現在的那一個。
        let mut moved = terminal("t10", &web);
        moved["foreground"] = json!({ "name": "claude", "cwd": playground });
        core.set_terminals(json!([moved, terminal("t9", root), away, terminal("t1", &web)]));
    });
    let unlisted = serde_json::to_value(setup.state().unlisted).unwrap();
    let playground = if cfg!(windows) { json!(setup.root.join("home/playground")) } else { json!("~/playground") };
    assert_eq!(unlisted, json!([{ "address": "t9", "folder": setup.root }, { "address": "t10", "folder": playground }]));
}

/// 移出專案之後先送出的那一份還沒重讀檔案，也不能讓還在執行的看起來像已經結束。
#[test]
fn removing_a_project_never_makes_its_terminals_look_ended() {
    let setup = open(FakeCore::start(), |core, root| {
        let (acme, web) = (repo(root, "acme"), repo(root, "acme/apps/web"));
        listed(root, &[&acme, &web]);
        let mut away = terminal("t2", &root.join("playground"));
        away["labels"] = json!({ "speclink-herd.project": web });
        core.set_terminals(json!([terminal("t1", &web), away, terminal("t3", root)]));
    });
    let state = setup.state();
    while setup.changes.recv_timeout(WAIT).unwrap() != state {}
    let unlisted = |state: &State| state.unlisted.iter().map(|one| one.address.clone()).collect::<Vec<_>>();
    assert_eq!(unlisted(&state), ["t3"]);
    setup.herd.remove_project(&setup.root.join("acme/apps/web")).unwrap();
    let first = setup.changes.recv_timeout(WAIT).unwrap();
    assert_eq!(first.projects[0].rows.iter().map(|row| row.address.as_str()).collect::<Vec<_>>(), ["t1"]);
    assert_eq!(unlisted(&first), ["t2", "t3"]);
    assert_eq!(unlisted(&setup.state()), ["t2", "t3"], "重讀之後相同");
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
fn only_the_folders_dropped_last_can_be_added() {
    let setup = open(FakeCore::start(), |_, root| {
        for name in ["acme-web", "acme-api", "docs-site"] {
            repo(root, name);
        }
    });
    setup.state();
    let [web, api, docs] = ["acme-web", "acme-api", "docs-site"].map(|name| setup.root.join(name));
    let refused = Err("error.notOffered".to_string());
    assert_eq!(setup.herd.add_project(&web), refused, "還沒有拖過");
    setup.herd.dropped(&[web.clone(), api.clone()]);
    assert_eq!(setup.herd.add_project(&web).unwrap().outcome, AddOutcome::Added);
    setup.herd.dropped(&[docs.clone()]);
    assert_eq!(setup.herd.add_project(&api), refused, "上一批的");
    assert_eq!(setup.herd.add_project(&docs).unwrap().outcome, AddOutcome::Added);
}

#[test]
fn a_dropped_file_is_not_a_project() {
    let setup = open(FakeCore::start(), |_, root| fs::write(root.join("notes.txt"), "").unwrap());
    let file = setup.root.join("notes.txt");
    setup.herd.dropped(&[file.clone()]);
    assert_eq!(setup.herd.add_project(&file), Err("error.notFolder".to_string()));
    assert!(setup.state().projects.is_empty());
}

/// Finder 把它們顯示成一個檔案，使用者不會當成資料夾。
#[cfg(target_os = "macos")]
#[test]
fn a_dropped_package_is_a_project_only_when_an_agent_works_in_it() {
    let setup = open(FakeCore::start(), |core, root| {
        let [working, ..] = ["Working.app", "Acme.app", "acme.web"].map(|name| repo(root, name));
        core.set_terminals(json!([terminal("t1", &working)]));
    });
    while setup.state().found.is_empty() {
        std::thread::sleep(Duration::from_millis(5));
    }
    let add = |name: &str| {
        let path = setup.root.join(name);
        setup.herd.dropped(&[path.clone()]);
        setup.herd.add_project(&path).map(|added| added.outcome)
    };
    assert_eq!(add("Acme.app"), Err("error.notFolder".to_string()));
    assert_eq!(add("Working.app"), Ok(AddOutcome::Added));
    assert_eq!(add("Working.app"), Ok(AddOutcome::AlreadyListed), "加入之後不再是找到的");
    assert_eq!(add("acme.web"), Ok(AddOutcome::Added));
}

#[test]
fn a_removed_project_comes_back_to_its_place_with_its_agents() {
    let setup = open(FakeCore::start(), |core, root| {
        let [web, api, docs] = ["acme-web", "acme-api", "docs-site"].map(|name| repo(root, name));
        listed(root, &[&web, &api, &docs]);
        // `t2` 離開了 `acme-api` 的資料夾，靠標籤列在它底下；開它的 `t3` 在別的專案。
        let mut away = terminal("t2", &root.join("playground"));
        (away["labels"], away["parent"]) = (json!({ "speclink-herd.project": api }), json!("t3"));
        core.set_terminals(json!([terminal("t1", &api), away, terminal("t3", &web)]));
    });
    let before = setup.state().projects;
    let api = setup.root.join("acme-api");
    let rows = |project: &Project| project.rows.iter().map(|row| (row.address.clone(), row.away)).collect::<Vec<_>>();
    let expected = |rows: &[(&str, bool)]| rows.iter().map(|(address, away)| (address.to_string(), *away)).collect::<Vec<_>>();
    assert_eq!(rows(&before[1]), expected(&[("t1", false), ("t2", true)]));
    assert_eq!(setup.herd.restore_project(&api, 1), Err("error.notOffered".to_string()), "沒有移出過");
    let removed = setup.herd.remove_project(&api).unwrap();
    assert_eq!(serde_json::to_value(&removed).unwrap(), json!({ "index": 1 }));
    let state = setup.state();
    assert_eq!(state.projects.len(), 2);
    assert_eq!(rows(&state.projects[0]), expected(&[("t3", false)]), "沒有跟著開它的那一個跑到 acme-web");
    assert_eq!(state.unlisted.iter().map(|one| one.address.as_str()).collect::<Vec<_>>(), ["t1", "t2"]);
    setup.herd.restore_project(&api, removed.index).unwrap();
    let after = setup.state().projects;
    let shown = |projects: &[Project]| projects.iter().map(|p| (p.path.clone(), rows(p))).collect::<Vec<_>>();
    assert_eq!(shown(&after), shown(&before));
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
pub(crate) fn hanging(root: &Path, silent: &std::io::PipeReader) -> PathBuf {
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
    assert_eq!(rx.recv_timeout(WAIT).expect("其他動作不該跟著等"), (1, Ok(vec!["hello".to_string()])));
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
    assert_eq!((first.join().unwrap(), second.join().unwrap()), (Ok(Removed { index: 1 }), Ok(Removed { index: 0 })));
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
fn the_input_box_is_left_out_unless_the_agent_is_waiting_for_the_user() {
    let setup = open(FakeCore::start(), |core, root| {
        let claude = |address: &str, state: &str| {
            json!({ "address": address, "cwd": root, "created_ms": 1, "name": address, "status": { "app": "claude-code", "state": state } })
        };
        core.set_terminals(json!([claude("t1", "done"), claude("t2", "blocked"), terminal("t3", root)]));
        core.set_screen("修好了 5 個\n──────────────\n❯\n──────────────\n  manual mode on\n");
    });
    setup.state();
    let lines = |address: &str| setup.herd.last_lines(address).unwrap();
    assert_eq!(lines("t1"), ["修好了 5 個"]);
    for waiting_or_shell in ["t2", "t3"] {
        assert_eq!(lines(waiting_or_shell), ["修好了 5 個", "❯", "  manual mode on"]);
    }
}

#[test]
fn only_terminals_on_the_list_can_be_read() {
    let setup = open(FakeCore::start(), |core, root| {
        core.set_terminals(json!([terminal("t1", root)]));
        core.set_screen("hello\n");
    });
    setup.state();
    assert_eq!(setup.herd.last_lines("t1"), Ok(vec!["hello".to_string()]));
    assert_eq!(setup.herd.last_lines("rohan/t7"), Err("error.terminalGone".to_string()));
    let cards = setup.herd.cards(&["t1".to_string(), "rohan/t7".to_string()]);
    assert_eq!(
        serde_json::to_value(cards).unwrap(),
        json!([{ "address": "t1", "lines": ["hello"] }, { "address": "rohan/t7", "lines": null }])
    );
    let gone = SendError::Failed { reason: "error.terminalGone".to_string() };
    assert_eq!(setup.herd.send("rohan/t7", "補測試"), Err(gone));
    assert_eq!(setup.core.calls("terminal.read").len(), 2, "不在清單上的不問");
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

fn view(address: &str) -> Request {
    let display = Display { bg: "#ffffff".into(), fg: "#000000".into(), cursor: "#000000".into(), cell: [8, 18] };
    Request { address: address.into(), size: Size { cols: 80, rows: 24 }, display, active: false }
}

fn open_view(setup: &Setup, address: &str) -> (u32, Receiver<Event>) {
    let (tx, rx) = channel();
    let id = setup.herd.open_terminal(&view(address), move |event| {
        let _ = tx.send(event);
    });
    (id, rx)
}

fn agent(address: &str, folder: &Path, state: &str, labels: serde_json::Value) -> serde_json::Value {
    json!({
        "address": address, "cwd": folder, "created_ms": 1, "turn": 12, "cols": 80, "rows": 24,
        "status": { "state": state }, "labels": labels,
    })
}

#[test]
fn only_terminals_on_the_list_can_be_opened() {
    let setup = open(FakeCore::start(), |core, root| core.set_terminals(json!([terminal("t1", root)])));
    setup.state();
    assert_eq!(open_view(&setup, "rohan/t7").1.recv_timeout(WAIT), Ok(Event::End(End::Ended)));
    assert!(setup.core.calls("terminal.attach").is_empty());

    let (id, events) = open_view(&setup, "t1");
    assert_eq!(events.recv_timeout(WAIT), Ok(Event::Size { size: Size { cols: 80, rows: 24 }, leads: false }));
    setup.herd.terminal(id).unwrap().input(b"1").unwrap();
    setup.herd.close_terminal(id);
    assert_eq!(setup.herd.terminal(id).err(), Some("error.terminalGone".to_string()));
}

#[test]
fn a_terminal_that_cannot_be_reached_is_tried_again_later() {
    let setup = open(FakeCore::stopped(), |_, _| ());
    setup.state();
    assert_eq!(open_view(&setup, "t1").1.recv_timeout(WAIT), Ok(Event::End(End::Lost)));
}

#[test]
fn every_open_view_has_its_own_number() {
    let setup = open(FakeCore::start(), |core, root| core.set_terminals(json!([terminal("t1", root)])));
    setup.state();
    let (first, second) = (open_view(&setup, "t1").0, open_view(&setup, "t1").0);
    assert_ne!(first, second);
    setup.herd.close_terminal(first);
    assert!(setup.herd.terminal(second).is_ok());
}

#[test]
fn a_size_changed_by_another_window_reaches_the_open_view() {
    let setup = open(FakeCore::start(), |core, root| core.set_terminals(json!([agent("t1", root, "idle", json!({}))])));
    setup.state();
    let (_id, events) = open_view(&setup, "t1");
    assert_eq!(events.recv_timeout(WAIT), Ok(Event::Size { size: Size { cols: 80, rows: 24 }, leads: false }));
    let mut resized = agent("t1", &setup.root, "idle", json!({}));
    resized["cols"] = json!(200);
    setup.core.set_terminals(json!([resized]));
    assert_eq!(events.recv_timeout(WAIT), Ok(Event::Stale));
}

#[test]
fn only_a_finished_turn_is_marked_as_seen_and_only_once() {
    let setup = open(FakeCore::start(), |core, root| {
        core.answer("terminal.label", json!({}));
        core.set_terminals(json!([
            agent("t1", root, "working", json!({})),
            agent("t2", root, "done", json!({ "flockbell.seen": "11", "herdr.seen": "12" })),
            agent("t3", root, "done", json!({ "flockbell.seen": "12" })),
        ]));
    });
    setup.state();
    for address in ["t1", "t2", "t3"] {
        setup.herd.mark_seen(address).unwrap();
    }
    let expected = json!({ "terminal": "t2", "labels": { "flockbell.seen": "12" } });
    assert_eq!(setup.core.calls("terminal.label"), [expected]);
    assert_eq!(setup.herd.mark_seen("t9"), Err("error.terminalGone".to_string()));
}

#[test]
fn interrupting_and_storing_a_picture_need_a_terminal_on_the_list() {
    let setup = open(FakeCore::start(), |core, root| {
        core.answer("terminal.interrupt", json!({ "outcome": "stopped" }));
        core.answer("terminal.put", json!({ "path": "/state/image.png" }));
        core.set_terminals(json!([terminal("t1", root)]));
    });
    setup.state();
    let png = b"\x89PNG\r\n\x1a\n";
    assert_eq!(setup.herd.interrupt("t1"), Ok(link::Interrupted::Stopped));
    assert_eq!(setup.herd.put_image("t1", png), Ok("/state/image.png".to_string()));
    let gone = Err("error.terminalGone".to_string());
    assert_eq!(setup.herd.interrupt("rohan/t7").map(|_| ()), gone);
    assert_eq!(setup.herd.put_image("rohan/t7", png).map(|_| ()), gone);
}

const PICTURES: [(&str, &[u8]); 4] = [
    ("截圖 1.png", b"\x89PNG\r\n\x1a\n..."),
    ("photo.jpeg", b"\xff\xd8\xff\xe0..."),
    ("loop.gif", b"GIF89a..."),
    ("副檔名不符.txt", b"RIFF\x24\0\0\0WEBPVP8 "),
];

/// 接受圖片的核心，與它的終端機 `t1`。
fn open_for_pictures() -> Setup {
    let setup = open(FakeCore::start(), |core, root| {
        core.answer("terminal.put", json!({ "path": "/state/image.png" }));
        core.set_terminals(json!([terminal("t1", root)]));
    });
    setup.state();
    setup
}

#[test]
fn a_dropped_picture_is_stored_beside_the_terminal() {
    let setup = open_for_pictures();
    let paths = PICTURES.map(|(name, bytes)| {
        fs::write(setup.root.join(name), bytes).unwrap();
        setup.root.join(name)
    });
    setup.herd.dropped(&paths);
    for path in &paths {
        assert_eq!(setup.herd.drop_image("t1", path), Ok("/state/image.png".to_string()), "{path:?}");
    }
    let names: Vec<_> = setup.core.calls("terminal.put").iter().map(|sent| sent["name"].clone()).collect();
    assert_eq!(names, ["image.png", "image.jpg", "image.gif", "image.webp"]);
}

#[test]
fn only_the_files_dropped_last_can_be_read() {
    let setup = open_for_pictures();
    let [first, second] = ["first.png", "second.png"].map(|name| setup.root.join(name));
    for path in [&first, &second] {
        fs::write(path, PICTURES[0].1).unwrap();
    }
    let refused = Err("error.notOffered".to_string());
    assert_eq!(setup.herd.drop_image("t1", &first), refused, "還沒有拖過");
    setup.herd.dropped(&[first.clone()]);
    setup.herd.dropped(&[second.clone()]);
    assert_eq!(setup.herd.drop_image("t1", &first), refused, "上一批的");
    assert!(setup.herd.drop_image("t1", &second).is_ok());
    assert_eq!(setup.herd.drop_image("rohan/t7", &second), Err("error.terminalGone".to_string()));
    assert_eq!(setup.core.calls("terminal.put").len(), 1);
}

#[test]
fn a_dropped_file_that_is_not_a_small_picture_says_why() {
    use std::os::unix::fs::PermissionsExt;

    let setup = open_for_pictures();
    let at = |name: &str| setup.root.join(name);
    fs::write(at("report.png"), "%PDF-1.7").unwrap();
    fs::create_dir(at("folder.png")).unwrap();
    // 讀不到的檔案仍說太大：大小在讀檔之前就看了。
    let large = fs::File::create(at("large.png")).unwrap();
    large.set_len(link::MAX_IMAGE as u64 + 1).unwrap();
    large.set_permissions(fs::Permissions::from_mode(0o000)).unwrap();
    let missing = fs::metadata(at("moved.png")).unwrap_err().to_string();
    // 沒人寫入的管道：打開它會一直等。
    let pipe = std::process::Command::new("mkfifo").arg(at("pipe.png")).status().unwrap();
    assert!(pipe.success());
    for (name, reason) in [
        ("report.png", "error.notImage"),
        ("folder.png", "error.notImage"),
        ("pipe.png", "error.notImage"),
        ("large.png", "error.imageTooLarge"),
        ("moved.png", missing.as_str()),
    ] {
        setup.herd.dropped(&[at(name)]);
        assert_eq!(setup.herd.drop_image("t1", &at(name)), Err(reason.to_string()), "{name}");
    }
    assert!(setup.core.calls("terminal.put").is_empty(), "沒有交給 hc");
}

#[test]
fn the_folder_a_terminal_works_in_can_be_opened() {
    let setup = open(FakeCore::start(), |core, root| {
        let worktree = root.join("acme-web-worktrees/bulk-export");
        fs::create_dir_all(&worktree).unwrap();
        listed(root, &[&repo(root, "acme-web")]);
        let mut agent = terminal("t18k", root);
        agent["foreground"] = json!({ "name": "claude", "cwd": worktree });
        core.set_terminals(json!([agent]));
    });
    setup.state();
    let worktree = setup.root.join("acme-web-worktrees/bulk-export");
    assert_eq!(setup.herd.folder_to_open(&worktree), Ok(worktree.clone()));
    let parent = worktree.parent().unwrap();
    assert_eq!(setup.herd.folder_to_open(parent), Err("error.notFolder".to_string()));
}

#[test]
fn only_web_addresses_can_be_opened() {
    for url in ["https://example.com/docs", "http://localhost:1430/?a=1&b=%20#x", "HTTPS://example.com/中文"] {
        assert_eq!(web_address(url), Ok(url), "{url}");
    }
    for url in [
        "file:///etc/hosts",
        "javascript:alert(1)",
        "/Applications/Calculator.app",
        "-a Calculator",
        "https:/example.com",
        "https://",
        " https://example.com",
        "https://example.com/\nfile:///etc/hosts",
        "",
    ] {
        assert_eq!(web_address(url), Err("error.notWebAddress".to_string()), "{url}");
    }
}
