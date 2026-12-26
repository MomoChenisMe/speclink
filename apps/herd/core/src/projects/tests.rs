use std::fs;

use serde_json::json;

use super::*;

/// 暫存資料夾裡的 `/work`：主資料夾、worktree 與 submodule 都只放 git 會寫的那幾個檔案。
struct Work {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Work {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = real(&dir.path().canonicalize().unwrap());
        Work { _dir: dir, root }
    }

    fn at(&self, path: &str) -> PathBuf {
        path.split('/').fold(self.root.clone(), |at, part| at.join(part))
    }

    /// 清單檔在還不存在的設定資料夾裡，和第一次打開 app 時相同。
    fn list_file(&self) -> PathBuf {
        self.at("settings/projects.json")
    }

    fn list(&self) -> ProjectList {
        ProjectList::open(self.list_file()).0
    }

    fn folder(&self, path: &str) -> PathBuf {
        let folder = self.at(path);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn repo(&self, path: &str) -> PathBuf {
        fs::create_dir_all(self.at(path).join(".git")).unwrap();
        self.at(path)
    }

    fn worktree(&self, path: &str, main: &str) -> PathBuf {
        let entry = self.at(main).join(".git").join("worktrees").join("wt");
        fs::create_dir_all(&entry).unwrap();
        fs::write(entry.join("commondir"), "../..\n").unwrap();
        fs::write(self.folder(path).join(".git"), format!("gitdir: {}\n", entry.display())).unwrap();
        self.at(path)
    }

    fn submodule(&self, path: &str, parent: &str) -> PathBuf {
        fs::create_dir_all(self.at(parent).join(".git").join("modules").join("sub")).unwrap();
        fs::write(self.folder(path).join(".git"), "gitdir: ../.git/modules/sub\n").unwrap();
        self.at(path)
    }
}

fn terminal(address: &str, folder: &Path) -> Terminal {
    serde_json::from_value(json!({ "address": address, "cwd": folder, "created_ms": 1 })).unwrap()
}

fn assign(listed: &[PathBuf], terminals: &[Terminal]) -> Vec<Project> {
    arrange(listed, terminals, &[], None).0
}

/// 還可以加入的專案；`opened` 是 Speclink Desktop 開過的。
fn found(listed: &[PathBuf], terminals: &[Terminal], opened: &[PathBuf], home: Option<&Path>) -> Vec<Found> {
    arrange(listed, terminals, &super::opened(opened), home).1
}

/// 每一項的路徑、裡面的終端機與 agent 數量，以及 Speclink Desktop 有沒有開過。
fn counts(found: Vec<Found>) -> Vec<(PathBuf, usize, usize, bool)> {
    found.into_iter().map(|one| (one.path, one.terminals, one.agents, one.desktop)).collect()
}

fn agent(address: &str, folder: &Path) -> Terminal {
    let status = json!({ "state": "working", "app": "claude-code" });
    serde_json::from_value(json!({ "address": address, "cwd": folder, "created_ms": 1, "status": status })).unwrap()
}

/// 這個工作資料夾歸到清單上的哪一個專案。
fn owner(listed: &[PathBuf], folder: &Path) -> Option<PathBuf> {
    assign(listed, &[terminal("t1", folder)]).into_iter().find(|p| !p.rows.is_empty()).map(|p| p.path)
}

#[test]
fn a_terminal_belongs_to_the_longest_project_that_contains_it() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let cli = work.folder("acme-web/tools/cli");
    work.worktree("wt/bulk-export", "acme-web");
    let listed = [web.clone(), cli.clone()];
    for (folder, expected) in [
        ("acme-web/src", Some(&web)),
        ("acme-web/tools/cli/src", Some(&cli)),
        ("wt/bulk-export", Some(&web)),
        ("wt/bulk-export/tools/cli", Some(&cli)),
        ("acme-web-old", None),
    ] {
        assert_eq!(owner(&listed, &work.folder(folder)).as_ref(), expected, "{folder}");
    }
}

/// 現在在 `folder`，帶著專案的標籤、由別的終端機開的；沒有的就不寫。
fn marked(address: &str, folder: &Path, mark: Option<&Path>, parent: Option<&str>) -> Terminal {
    let mut marked = terminal(address, folder);
    marked.foreground = serde_json::from_value(json!({ "name": "zsh", "argv": ["zsh"], "cwd": folder })).unwrap();
    marked.labels.extend(mark.map(|project| ("speclink-herd.project".to_string(), project.display().to_string())));
    marked.parent = parent.map(str::to_string);
    marked
}

/// 清單上的每個專案底下有哪些終端機。
fn addresses(projects: &[Project]) -> Vec<Vec<&str>> {
    projects.iter().map(|project| project.rows.iter().map(|row| row.address.as_str()).collect()).collect()
}

/// 這個終端機歸到第幾個專案。
fn place_of(projects: &[Project], address: &str) -> Option<usize> {
    addresses(projects).iter().position(|rows| rows.contains(&address))
}

/// 規格的例子表「資料夾、標籤與開它的終端機」。
#[test]
fn the_folder_comes_first_then_the_label_and_then_the_terminal_that_opened_it() {
    let work = Work::new();
    let [web, api, playground, data] = ["acme-web", "acme-api", "playground", "pg-data"].map(|name| work.repo(name));
    let old = work.repo("old-site");
    let listed = [web.clone(), api.clone()];
    for (folder, mark, parent, expected) in [
        (&api, Some(&web), None, Some(&api)),
        (&playground, Some(&web), None, Some(&web)),
        (&playground, Some(&web), Some(&api), Some(&web)),
        (&data, None, Some(&web), Some(&web)),
        (&data, Some(&old), Some(&web), None),
        (&playground, None, None, None),
    ] {
        let mut terminals = vec![marked("t2", folder, mark.map(PathBuf::as_path), parent.map(|_| "t1"))];
        terminals.extend(parent.map(|parent| terminal("t1", parent)));
        let projects = assign(&listed, &terminals);
        let found = place_of(&projects, "t2").map(|index| &listed[index]);
        assert_eq!(found, expected, "{folder:?} {mark:?} {parent:?}");
    }
}

/// 規格的例子表「問不到目前的資料夾」。
#[test]
fn the_label_comes_first_while_the_current_folder_is_unknown() {
    let work = Work::new();
    let [web, api, playground] = ["acme-web", "acme-api", "playground"].map(|name| work.repo(name));
    let old = work.repo("old-site");
    let listed = [web.clone(), api.clone()];
    for (opened_in, mark, expected) in [
        (&web, Some(&api), Some((&api, true))),
        (&web, Some(&web), Some((&web, false))),
        (&web, Some(&old), None),
        (&web, None, Some((&web, false))),
        (&playground, Some(&api), Some((&api, true))),
        (&playground, None, None),
    ] {
        for foreground in [json!(null), json!({ "name": "top", "argv": ["top"], "cwd": "" })] {
            let mut unknown = marked("t2", opened_in, mark.map(PathBuf::as_path), None);
            unknown.foreground = serde_json::from_value(foreground).unwrap();
            let projects = assign(&listed, &[unknown]);
            let found = projects.iter().find_map(|project| Some((&project.path, project.rows.first()?.away)));
            assert_eq!(found, expected, "{opened_in:?} {mark:?}");
        }
    }
}

#[test]
fn a_background_program_elsewhere_is_nested_below_the_agent_that_opened_it() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let data = work.folder("pg-data");
    // 隔了一層的也找得到，不論清單上的先後。
    let terminals =
        [marked("t220", &data, None, Some("t219")), marked("t219", &data, None, Some("t218")), terminal("t218", &web)];
    let projects = assign(&[web], &terminals);
    let nested: Vec<_> = projects[0].rows.iter().map(|row| (row.address.as_str(), row.depth)).collect();
    assert_eq!(nested, [("t218", 0), ("t219", 1), ("t220", 2)]);
}

/// 開它的那一個有標籤時，看的是那個標籤，不再往上找。
#[test]
fn the_search_for_an_opener_stops_at_the_first_one_with_a_label() {
    let work = Work::new();
    let [web, api, playground] = ["acme-web", "acme-api", "playground"].map(|name| work.repo(name));
    let old = work.repo("old-site");
    let terminals = [
        terminal("t1", &web),
        marked("t2", &playground, Some(&api), Some("t1")),
        marked("t3", &playground, None, Some("t2")),
        marked("t4", &playground, Some(&old), Some("t1")),
        marked("t5", &playground, None, Some("t4")),
    ];
    assert_eq!(addresses(&assign(&[web, api], &terminals)), [vec!["t1"], vec!["t2", "t3"]]);
}

/// `parent` 是外部資料：指成一圈，或指向不在清單裡的，都當成沒有開它的那一個。
#[test]
fn an_opener_that_leads_nowhere_belongs_to_no_project() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let away = work.folder("playground");
    let terminals = [
        terminal("t1", &web),
        marked("t2", &away, None, Some("t3")),
        marked("t3", &away, None, Some("t2")),
        marked("t4", &away, None, Some("t4")),
        marked("t5", &away, None, Some("t99")),
    ];
    assert_eq!(addresses(&assign(&[web], &terminals)), [["t1"]]);
}

/// 終端機裡的程式也能改標籤：只和清單上的字串逐字比對，寫了別的寫法就不算。
#[test]
fn a_label_counts_only_when_it_is_written_like_the_list() {
    let work = Work::new();
    let web = work.repo("acme-web");
    work.folder("acme-web/src");
    let away = work.folder("playground");
    let written = web.display().to_string();
    for (mark, expected) in [
        (written.clone(), Some(0)),
        (format!("{written}/"), None),
        (format!("{written}/src"), None),
        (format!("{written}/src/.."), None),
        ("acme-web".to_string(), None),
        // 空的標籤等於沒有：看開它的那一個。
        (String::new(), Some(0)),
    ] {
        let mut child = marked("t2", &away, None, Some("t1"));
        child.labels.insert("speclink-herd.project".to_string(), mark.clone());
        assert_eq!(place_of(&assign(&[web.clone()], &[terminal("t1", &web), child]), "t2"), expected, "{mark:?}");
    }
}

/// 歸屬不是由資料夾得到的，它標記的工作就不是這個專案的；左欄上寫的名稱與正在做的事不變。
#[test]
fn a_terminal_that_left_the_folder_carries_no_work_of_the_project() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let copy = work.worktree("acme-web.worktrees/bulk-export", "acme-web");
    let playground = work.folder("playground");
    let exporting = |address: &str, folder: &Path| {
        let mut agent = agent(address, folder);
        for (label, value) in [
            ("speclink.change", "bulk-export"),
            ("speclink.discussion", "exports"),
            ("speclink.skill", "speclink-apply"),
            ("speclink.focus", "bulk-export"),
            ("speclink.check", "fix:tsk_1"),
        ] {
            agent.labels.insert(label.to_string(), value.to_string());
        }
        agent
    };
    let mut away = exporting("t3", &playground);
    away.parent = Some("t1".to_string());
    let projects = assign(&[web.clone()], &[exporting("t1", &web), exporting("t2", &copy), away]);
    let rows: Vec<_> = projects[0].rows.iter().map(|row| serde_json::to_value(row).unwrap()).collect();
    let row = |address: &str| rows.iter().find(|row| row["address"] == address).unwrap();
    for address in ["t1", "t2"] {
        assert_eq!(row(address).get("away"), None, "{address}");
        assert_eq!(row(address)["work"]["change"], "bulk-export", "{address}");
    }
    let nothing = json!({ "change": null, "discussion": null, "skill": null, "focus": null, "check": null });
    assert_eq!((&row("t3")["away"], &row("t3")["work"]), (&json!(true), &nothing));
    assert_eq!(row("t3")["folder"], json!(playground));
    for said in ["name", "step", "state"] {
        assert_eq!(row("t3")[said], row("t1")[said], "{said}");
    }
    assert_eq!(row("t3")["name"], json!({ "kind": "speclink", "text": "bulk-export" }));
}

/// 移出專案後、還沒重讀檔案之前先送出的那一份：離開資料夾的那些不在被移出的資料夾裡，不能交給外層的專案。
#[test]
fn only_the_terminals_in_the_removed_folder_move_to_the_project_around_it() {
    let work = Work::new();
    let (acme, web) = (work.repo("acme"), work.repo("acme/apps/web"));
    let terminals = [terminal("t1", &web), marked("t2", &work.folder("playground"), Some(&web), None)];
    let projects = assign(&[acme.clone(), web], &terminals);
    assert_eq!(addresses(&projects), [vec![], vec!["t1", "t2"]]);
    let (projects, unlisted) = keep_listed(projects, Vec::new(), &[acme]);
    assert_eq!(addresses(&projects), [["t1"]]);
    assert_eq!(unlisted.iter().map(|one| one.address.as_str()).collect::<Vec<_>>(), ["t2"]);
}

#[test]
fn a_terminal_says_whether_it_is_in_a_worktree() {
    let work = Work::new();
    let web = work.repo("acme-web");
    // Claude Code 自己建的 worktree 放在專案裡面。
    work.worktree("acme-web/.claude/worktrees/fix", "acme-web");
    for (folder, expected) in [("acme-web", false), ("acme-web/src", false), ("acme-web/.claude/worktrees/fix/src", true)] {
        let projects = assign(&[web.clone()], &[terminal("t1", &work.folder(folder))]);
        assert_eq!(projects[0].rows[0].in_worktree, expected, "{folder}");
    }
}

#[test]
fn a_submodule_is_a_project_of_its_own() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let sub = work.submodule("acme-web/vendor", "acme-web");
    let terminals = [terminal("t1", &sub)];
    assert_eq!(counts(found(&[web], &terminals, &[], None)), [(sub, 1, 0, false)]);
}

#[test]
fn a_folder_that_no_longer_exists_is_compared_as_written() {
    let work = Work::new();
    let gone = work.at("gone");
    assert_eq!(owner(&[gone.clone()], &gone.join("src")), Some(gone));
}

#[cfg(unix)]
#[test]
fn links_are_resolved_before_comparing() {
    let work = Work::new();
    let web = work.repo("acme-web");
    work.folder("acme-web/src");
    std::os::unix::fs::symlink(&web, work.at("shortcut")).unwrap();
    assert_eq!(owner(&[web.clone()], &work.at("shortcut/src")), Some(web.clone()));
    assert_eq!(owner(&[work.at("shortcut")], &web.join("src")), Some(work.at("shortcut")));
}

#[test]
fn projects_keep_their_order_and_mark_missing_folders() {
    let work = Work::new();
    let (web, gone, docs) = (work.repo("acme-web"), work.at("gone"), work.folder("docs-site"));
    let projects = assign(&[web.clone(), gone.clone(), docs.clone()], &[terminal("t2", &web), terminal("t1", &web)]);
    let summary: Vec<_> =
        projects.iter().map(|p| (p.path.clone(), p.name.as_str(), p.missing, p.rows.len())).collect();
    assert_eq!(summary, [(web, "acme-web", false, 2), (gone, "gone", true, 0), (docs, "docs-site", false, 0)]);
    assert_eq!(projects[0].rows[0].address, "t1", "列也排好了");
}

#[test]
fn projects_with_the_same_name_also_show_the_folder_above() {
    let work = Work::new();
    let listed = [work.folder("globex/web"), work.folder("acme/web"), work.folder("acme/api")];
    let names: Vec<String> = assign(&listed, &[]).into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["web（globex）", "web（acme）", "api"]);
}

#[cfg(not(windows))]
#[test]
fn only_a_folder_inside_the_home_folder_starts_with_the_tilde() {
    for (path, home, expected) in [
        ("/Users/me/work/acme-web", Some("/Users/me"), "~/work/acme-web"),
        ("/Users/me", Some("/Users/me"), "~"),
        // 別人的家目錄，名稱只是開頭相同。
        ("/Users/meg/acme-web", Some("/Users/me"), "/Users/meg/acme-web"),
        ("/work/acme-web", Some("/Users/me"), "/work/acme-web"),
        ("/Users/me/work/acme-web", None, "/Users/me/work/acme-web"),
    ] {
        assert_eq!(short_path(Path::new(path), home.map(Path::new)), expected, "{path} {home:?}");
    }
}

#[test]
fn found_projects_count_terminals_and_skip_listed_ones_and_the_home_folder() {
    let work = Work::new();
    let home = work.repo("home");
    let web = work.repo("home/acme-web");
    let api = work.repo("home/acme-api");
    let terminals = [
        terminal("t1", &web),
        terminal("t2", &api),
        terminal("t3", &work.folder("home/acme-api/src")),
        // worktree 算在主資料夾上。
        terminal("t4", &work.worktree("wt/fix", "home/acme-api")),
        // 家目錄本身是 git 專案也不列。
        terminal("t5", &work.folder("home/Downloads")),
        // 不在任何 git 專案裡。
        terminal("t6", &work.folder("elsewhere")),
    ];
    let [one] = &found(&[web], &terminals, &[], Some(&home))[..] else { panic!("只有 acme-api") };
    assert_eq!((&one.path, one.name.as_str(), one.terminals, one.agents), (&api, "acme-api", 3, 0));
}

#[test]
fn found_projects_count_the_agents_among_the_terminals() {
    let work = Work::new();
    let api = work.repo("acme-api");
    let terminals = [agent("t1", &api), terminal("t2", &api), agent("t3", &work.folder("acme-api/src"))];
    assert_eq!(counts(found(&[], &terminals, &[], None)), [(api, 3, 2, false)]);
}

#[test]
fn found_projects_say_whether_they_have_speclink() {
    let work = Work::new();
    work.folder("with-specs/speclink/changes");
    fs::write(work.repo("with-config").join(".speclink.yaml"), "tools: [claude]\n").unwrap();
    // 只是剛好有一個叫 speclink 的資料夾，裡面不是規格。
    work.folder("unrelated/speclink/src");
    let opened = ["with-specs", "with-config", "unrelated"].map(|name| work.at(name));
    let has: Vec<_> = found(&[], &[], &opened, None).into_iter().map(|one| one.speclink).collect();
    assert_eq!(has, [true, true, false]);
}

#[test]
fn a_folder_opened_in_speclink_desktop_is_listed_once_with_its_terminals() {
    let work = Work::new();
    let (api, app) = (work.repo("acme-api"), work.repo("mobile-app"));
    let terminals = [terminal("t1", &api)];
    let opened = [app.clone(), api.clone(), api.join("..").join("acme-api"), app.clone()];
    assert_eq!(counts(found(&[], &terminals, &opened, None)), [(api, 1, 0, true), (app, 0, 0, true)]);
}

#[test]
fn a_worktree_opened_in_speclink_desktop_becomes_its_main_folder() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let opened = [work.worktree("wt/bulk-export", "acme-web")];
    assert_eq!(counts(found(&[], &[], &opened, None)), [(web.clone(), 0, 0, true)]);
    // 主資料夾已經在清單上。
    assert_eq!(found(&[web], &[], &opened, None), []);
}

#[test]
fn folders_from_speclink_desktop_that_cannot_be_added_are_left_out() {
    let work = Work::new();
    let (home, web) = (work.repo("home"), work.repo("home/acme-web"));
    let file = work.at("home").join("notes.txt");
    fs::write(&file, "").unwrap();
    // 已經在清單上的、家目錄、不存在的、不是資料夾的，以及不是完整路徑的。
    let opened = [web.clone(), home.clone(), work.at("gone"), file, PathBuf::from("."), PathBuf::new()];
    assert_eq!(found(&[web], &[], &opened, Some(&home)), []);
}

#[test]
fn a_folder_opened_in_speclink_desktop_does_not_have_to_be_a_git_project() {
    let work = Work::new();
    let (notes, plans) = (work.folder("notes"), work.folder("plans"));
    let opened = [plans.clone(), notes.clone()];
    // 不是 git 專案時，也算得出裡面有幾個終端機。
    let terminals = [agent("t1", &work.folder("notes/daily")), terminal("t2", &work.folder("notes-old"))];
    assert_eq!(counts(found(&[], &terminals, &opened, None)), [(notes, 1, 1, true), (plans, 0, 0, true)]);
}

#[test]
fn found_projects_with_terminals_come_first_and_the_rest_keep_the_order_of_speclink_desktop() {
    let work = Work::new();
    let [zebra, infra, api, mobile] = ["zebra", "infra", "acme-api", "mobile-app"].map(|name| work.repo(name));
    let terminals = [terminal("t1", &zebra), terminal("t2", &api)];
    let opened = [mobile.clone(), zebra.clone(), infra.clone()];
    let order: Vec<_> = found(&[], &terminals, &opened, None).into_iter().map(|one| one.path).collect();
    assert_eq!(order, [api, zebra, mobile, infra]);
}

#[cfg(unix)]
#[test]
fn a_link_opened_in_speclink_desktop_is_the_folder_it_points_to() {
    let work = Work::new();
    let web = work.repo("acme-web");
    std::os::unix::fs::symlink(&web, work.at("shortcut")).unwrap();
    assert_eq!(counts(found(&[], &[], &[work.at("shortcut"), web.clone()], None)), [(web, 0, 0, true)]);
}

/// 磁碟不分大小寫時（macOS 與 Windows 的預設），大小寫不同的寫法是同一個資料夾。
#[test]
fn a_folder_written_in_another_case_is_listed_once() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let shouted = work.at("ACME-WEB");
    if !shouted.is_dir() {
        return;
    }
    assert_eq!(counts(found(&[], &[terminal("t1", &web)], &[shouted.clone()], None)), [(web.clone(), 1, 0, true)]);
    assert_eq!(found(&[web], &[], &[shouted], None), []);
}

#[test]
fn adding_a_worktree_adds_its_main_folder_once() {
    let work = Work::new();
    let web = work.repo("acme-web");
    let worktree = work.worktree("wt/bulk-export", "acme-web");
    let mut list = work.list();
    assert_eq!(list.add(&worktree).unwrap(), Added { outcome: AddOutcome::Added, path: web.clone() });
    assert_eq!(list.add(&web).unwrap(), Added { outcome: AddOutcome::AlreadyListed, path: web.clone() });
    assert_eq!(list.paths(), [web]);
}

#[test]
fn a_folder_that_only_exists_in_the_worktree_adds_the_main_folder() {
    let work = Work::new();
    let web = work.repo("acme-web");
    work.worktree("wt/bulk-export", "acme-web");
    let only_here = work.folder("wt/bulk-export/new-tool");
    assert_eq!(work.list().add(&only_here).unwrap().path, web);
}

#[test]
fn only_an_existing_folder_can_be_added() {
    let work = Work::new();
    fs::write(work.at("notes.txt"), "").unwrap();
    let mut list = work.list();
    for path in [work.at("nowhere"), work.at("notes.txt"), PathBuf::from("src"), PathBuf::new()] {
        assert_eq!(list.add(&path), Err("error.notFolder".to_string()), "{path:?}");
    }
    assert!(list.paths().is_empty());
}

/// 資料夾底下每個檔案的相對路徑與內容。
fn contents(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(dir) = folders.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn the_list_and_its_order_survive_a_restart() {
    let work = Work::new();
    let (web, api) = (work.repo("acme-web"), work.repo("acme-api"));
    let mut list = work.list();
    list.add(&web).unwrap();
    list.add(&api).unwrap();
    let (reopened, notice) = ProjectList::open(work.list_file());
    assert_eq!((reopened.paths(), notice), (vec![web.clone(), api.clone()], None));
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(work.list_file()).unwrap()).unwrap();
    assert_eq!(saved, json!({ "version": 1, "projects": [{ "path": web }, { "path": api }] }));
}

#[test]
fn a_project_whose_folder_is_gone_stays_on_the_list() {
    let work = Work::new();
    let web = work.repo("acme-web");
    work.list().add(&web).unwrap();
    fs::remove_dir_all(&web).unwrap();
    let projects = assign(&work.list().paths(), &[]);
    assert_eq!((projects[0].path.as_path(), projects[0].missing), (web.as_path(), true));
}

#[test]
fn removing_a_project_changes_only_the_list() {
    let work = Work::new();
    let (web, api) = (work.repo("acme-web"), work.repo("acme-api"));
    fs::write(web.join("README.md"), "acme").unwrap();
    let before = contents(&web);
    let mut list = work.list();
    list.add(&web).unwrap();
    list.add(&api).unwrap();
    list.remove(&web).unwrap();
    assert_eq!(list.paths(), [api.clone()]);
    assert_eq!(work.list().paths(), [api]);
    assert_eq!(contents(&web), before);
    // 之後還能加回來。
    assert_eq!(list.add(&web).unwrap().outcome, AddOutcome::Added);
}

/// 清單依序是 `acme-web`、`acme-api`、`docs-site`。
fn three_projects(work: &Work) -> (ProjectList, [PathBuf; 3]) {
    let paths = ["acme-web", "acme-api", "docs-site"].map(|name| work.repo(name));
    let mut list = work.list();
    for path in &paths {
        list.add(path).unwrap();
    }
    (list, paths)
}

#[test]
fn a_removed_project_goes_back_to_where_it_was() {
    for place in 0..3 {
        let work = Work::new();
        let (mut list, paths) = three_projects(&work);
        assert_eq!(list.remove(&paths[place]), Ok(place));
        list.restore(&paths[place], place).unwrap();
        assert_eq!(list.paths(), paths, "{place}");
        assert_eq!(work.list().paths(), paths);
    }
}

#[test]
fn a_removed_project_goes_last_when_the_list_got_shorter() {
    let work = Work::new();
    let (mut list, [web, api, docs]) = three_projects(&work);
    assert_eq!(list.remove(&docs), Ok(2));
    list.remove(&web).unwrap();
    list.restore(&docs, 2).unwrap();
    assert_eq!(list.paths(), [api, docs]);
}

/// 位置是移出當下的，所以從最後移出的開始放回。
#[test]
fn projects_removed_one_after_another_all_go_back_to_their_places() {
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let work = Work::new();
        let (mut list, paths) = three_projects(&work);
        let removed: Vec<_> = order.map(|at| (&paths[at], list.remove(&paths[at]).unwrap())).into();
        for (path, index) in removed.into_iter().rev() {
            list.restore(path, index).unwrap();
        }
        assert_eq!(list.paths(), paths, "{order:?}");
    }
}

#[test]
fn a_project_already_back_on_the_list_is_not_added_twice() {
    let work = Work::new();
    let (mut list, [web, api, docs]) = three_projects(&work);
    list.remove(&web).unwrap();
    list.add(&web).unwrap();
    list.restore(&web, 0).unwrap();
    assert_eq!(list.paths(), [api, docs, web]);
}

#[test]
fn only_a_removed_project_can_go_back() {
    let work = Work::new();
    let (mut list, paths) = three_projects(&work);
    let elsewhere = work.repo("elsewhere");
    assert_eq!(list.remove(&elsewhere), Err("error.notFolder".to_string()));
    for path in [&elsewhere, &paths[0]] {
        assert_eq!(list.restore(path, 0), Err("error.notOffered".to_string()), "{path:?}");
    }
    list.remove(&paths[0]).unwrap();
    assert_eq!(work.list().restore(&paths[0], 0), Err("error.notOffered".to_string()), "只算這次執行期間移出的");
}

#[test]
fn a_removed_project_goes_back_even_when_its_folder_is_gone() {
    let work = Work::new();
    let (mut list, paths) = three_projects(&work);
    list.remove(&paths[1]).unwrap();
    fs::remove_dir_all(&paths[1]).unwrap();
    list.restore(&paths[1], 1).unwrap();
    let missing: Vec<_> = assign(&list.paths(), &[]).into_iter().map(|project| (project.path, project.missing)).collect();
    let [web, api, docs] = paths;
    assert_eq!(missing, [(web, false), (api, true), (docs, false)]);
}

#[test]
fn a_restored_project_remembers_that_speclink_was_put_off() {
    let work = Work::new();
    let (mut list, [_, api, _]) = three_projects(&work);
    list.put_off(&api).unwrap();
    list.remove(&api).unwrap();
    list.restore(&api, 1).unwrap();
    assert!(list.later(&api));
}

/// 開發版與安裝版共用同一個檔案：另一邊先移出了它，這裡的清單還沒跟上。
#[test]
fn a_project_the_other_app_removed_first_can_still_go_back() {
    let work = Work::new();
    let (mut list, paths) = three_projects(&work);
    work.list().remove(&paths[1]).unwrap();
    assert_eq!(list.remove(&paths[1]), Ok(1));
    list.restore(&paths[1], 1).unwrap();
    assert_eq!(work.list().paths(), paths);
}

#[test]
fn an_unreadable_list_is_kept_as_a_backup() {
    for broken in ["{ not json", r#"{ "version": 2, "projects": [] }"#, r#"{ "version": 1 }"#] {
        let work = Work::new();
        work.folder("settings");
        let backup = work.at("settings/projects.json.bak");
        fs::write(work.list_file(), broken).unwrap();
        fs::write(&backup, "更早的備份").unwrap();
        let (list, notice) = ProjectList::open(work.list_file());
        assert!(list.paths().is_empty());
        assert_eq!(notice, Some(Notice::ProjectsReset { backup: backup.clone() }), "{broken}");
        assert_eq!(fs::read_to_string(&backup).unwrap(), broken);
        assert!(!work.list_file().exists());
    }
}

#[test]
fn an_unreadable_list_that_cannot_be_moved_is_never_overwritten() {
    let work = Work::new();
    let web = work.repo("acme-web");
    work.folder("settings/projects.json.bak/占住備份的位置");
    fs::write(work.list_file(), "{ not json").unwrap();
    let (mut list, notice) = ProjectList::open(work.list_file());
    assert_eq!(notice, Some(Notice::ProjectsReset { backup: work.list_file() }));
    assert_eq!(list.add(&web), Err("error.projectsUnreadable".to_string()));
    assert_eq!(list.remove(&web), Err("error.projectsUnreadable".to_string()));
    assert!(list.paths().is_empty());
    assert_eq!(fs::read_to_string(work.list_file()).unwrap(), "{ not json");
}

/// 讀不到不等於內容壞掉：檔案留在原處，讀得到之後照原本的清單繼續。
#[cfg(unix)]
#[test]
fn a_list_that_cannot_be_read_for_now_stays_where_it_is() {
    let work = Work::new();
    let (web, api) = (work.repo("acme-web"), work.repo("acme-api"));
    work.list().add(&web).unwrap();
    // 把檔案換成指向自己的連結：讀取一定失敗，而且 root 也一樣。
    let aside = work.at("settings/aside.json");
    fs::rename(work.list_file(), &aside).unwrap();
    std::os::unix::fs::symlink(work.list_file(), work.list_file()).unwrap();
    let (mut list, notice) = ProjectList::open(work.list_file());
    assert_eq!(notice, Some(Notice::ProjectsReset { backup: work.list_file() }));
    assert_eq!(list.add(&api), Err("error.projectsUnreadable".to_string()));

    fs::rename(&aside, work.list_file()).unwrap();
    list.add(&api).unwrap();
    assert_eq!(list.paths(), [web, api]);
}

#[test]
fn two_apps_on_the_same_file_keep_each_others_changes() {
    let work = Work::new();
    let (web, api, docs) = (work.repo("acme-web"), work.repo("acme-api"), work.repo("docs-site"));
    let (mut installed, mut dev) = (work.list(), work.list());
    installed.add(&web).unwrap();
    dev.add(&api).unwrap();
    assert_eq!(installed.add(&api).unwrap().outcome, AddOutcome::AlreadyListed);
    assert_eq!(installed.paths(), [web.clone(), api.clone()], "另一邊加的也看得到");
    installed.add(&docs).unwrap();
    dev.remove(&web).unwrap();
    assert_eq!(work.list().paths(), [api, docs]);
}

#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_list_as_it_was() {
    let work = Work::new();
    let (web, api) = (work.repo("acme-web"), work.repo("acme-api"));
    work.folder("settings");
    // 檔名本身放得下，加上暫存檔的字尾就超過上限，寫入一定失敗。
    let file = work.at("settings").join(format!("{}.json", "n".repeat(245)));
    let saved = json!({ "version": 1, "projects": [{ "path": web }] }).to_string();
    fs::write(&file, &saved).unwrap();
    let (mut list, _) = ProjectList::open(file.clone());
    assert!(list.add(&api).is_err());
    assert!(list.remove(&web).is_err());
    assert_eq!(list.restore(&web, 0), Err("error.notOffered".to_string()), "沒有移出，就沒有可以放回來的");
    assert_eq!(list.paths(), [web]);
    assert_eq!(fs::read_to_string(&file).unwrap(), saved);
}

#[cfg(unix)]
#[test]
fn a_restore_that_cannot_be_written_can_be_tried_again() {
    let work = Work::new();
    let (mut list, paths) = three_projects(&work);
    list.remove(&paths[1]).unwrap();
    // 設定資料夾換成檔案：寫入一定失敗，而且 root 也一樣。
    let aside = work.at("aside");
    fs::rename(work.at("settings"), &aside).unwrap();
    fs::write(work.at("settings"), "").unwrap();
    assert!(list.restore(&paths[1], 1).is_err());
    assert_eq!(list.paths(), [paths[0].clone(), paths[2].clone()]);

    fs::remove_file(work.at("settings")).unwrap();
    fs::rename(&aside, work.at("settings")).unwrap();
    list.restore(&paths[1], 1).unwrap();
    assert_eq!(list.paths(), paths);
}

#[test]
fn the_notice_serializes_with_its_kind() {
    let notice = Notice::ProjectsReset { backup: PathBuf::from("/settings/projects.json.bak") };
    assert_eq!(
        serde_json::to_value(notice).unwrap(),
        json!({ "kind": "projectsReset", "backup": "/settings/projects.json.bak" })
    );
}

/// 開發版與安裝版共用同一個檔案，其中一個可能還不認得這個欄位。
#[test]
fn putting_speclink_off_does_not_stop_an_older_app_from_reading_the_list() {
    #[derive(Deserialize)]
    struct Old {
        projects: Vec<OldEntry>,
    }
    #[derive(Deserialize)]
    struct OldEntry {
        path: PathBuf,
    }
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("projects.json");
    let paths = ["acme-web", "docs-site"].map(|name| real(folder.path()).join(name));
    let (mut list, _) = ProjectList::open(file.clone());
    for path in &paths {
        fs::create_dir(path).unwrap();
        list.add(path).unwrap();
    }
    assert!(!list.later(&paths[1]));
    list.put_off(&paths[1]).unwrap();
    assert_eq!([list.later(&paths[0]), list.later(&paths[1])], [false, true]);
    assert_eq!(list.put_off(Path::new("/elsewhere")), Err("error.notFolder".to_string()));

    let old: Old = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(old.projects.into_iter().map(|project| project.path).collect::<Vec<_>>(), paths);
    let (reopened, notice) = ProjectList::open(file.clone());
    assert_eq!((reopened.later(&paths[1]), notice), (true, None));

    // 較新的版本寫了別的，仍讀得懂清單。
    let newer = fs::read_to_string(&file).unwrap().replace("later", "asked-the-team");
    fs::write(&file, newer).unwrap();
    let (reopened, notice) = ProjectList::open(file);
    assert_eq!((reopened.paths(), reopened.later(&paths[1]), notice), (paths.to_vec(), false, None));
}
