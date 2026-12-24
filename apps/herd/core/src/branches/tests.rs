use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::*;

/// 不看這台電腦的 git 設定，也不理會外面指定的專案（例如從 git hook 執行測試時）。
pub(crate) fn git(folder: &Path, args: &[&str]) {
    let identity = ["-c", "user.name=Acme", "-c", "user.email=acme@example.com"];
    let mut command = Command::new("git");
    for outside in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"] {
        command.env_remove(outside);
    }
    command.env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1");
    let done = command.arg("-C").arg(folder).args(identity).args(args).output().unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

pub(crate) fn commit(folder: &Path) {
    git(folder, &["commit", "--quiet", "--allow-empty", "-m", "改動"]);
}

/// 還沒有任何提交、停在 `main` 的 git 專案。
fn empty(root: &Path, name: &str) -> PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap();
    git(&folder, &["init", "--quiet"]);
    git(&folder, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    folder
}

/// 有一個提交，而且已經推送的 git 專案；遠端是旁邊的 `<name>.git`。
pub(crate) fn pushed(root: &Path, name: &str) -> PathBuf {
    let folder = empty(root, name);
    let remote = format!("../{name}.git");
    git(&folder, &["init", "--quiet", "--bare", &remote]);
    commit(&folder);
    git(&folder, &["remote", "add", "origin", &remote]);
    git(&folder, &["push", "--quiet", "--set-upstream", "origin", "main"]);
    folder
}

fn on(name: &str, ahead: Option<u32>) -> Option<Branch> {
    Some(Branch { name: name.to_string(), ahead })
}

#[test]
fn commits_that_are_not_pushed_are_counted() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    assert_eq!(read(&web), on("main", Some(0)));
    commit(&web);
    commit(&web);
    assert_eq!(read(&web), on("main", Some(2)));
    git(&web, &["push", "--quiet"]);
    assert_eq!(read(&web), on("main", Some(0)));
}

#[test]
fn the_count_comes_from_what_this_computer_remembers() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    commit(&web);
    fs::remove_dir_all(dir.path().join("acme-web.git")).unwrap();
    assert_eq!(read(&web), on("main", Some(1)), "連不到遠端也數得出來");
}

#[test]
fn a_branch_without_a_remote_branch_has_no_count() {
    let dir = tempfile::tempdir().unwrap();
    let never_pushed = empty(dir.path(), "acme-api");
    assert_eq!(read(&never_pushed), on("main", None), "還沒有任何提交");
    commit(&never_pushed);
    assert_eq!(read(&never_pushed), on("main", None));

    let web = pushed(dir.path(), "acme-web");
    git(&web, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert_eq!(read(&web), on("main", None), "本機不再記得遠端的分支");
}

#[test]
fn a_branch_pushed_under_its_own_name_has_nothing_left_to_push() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["checkout", "--quiet", "-b", "bulk-export", "origin/main"]);
    commit(&web);
    assert_eq!(read(&web), on("bulk-export", Some(1)), "還沒有同名的遠端分支，和上游比");
    git(&web, &["push", "--quiet", "origin", "bulk-export"]);
    assert_eq!(read(&web), on("bulk-export", Some(0)), "上游仍是 origin/main");
    commit(&web);
    assert_eq!(read(&web), on("bulk-export", Some(1)));
}

#[test]
fn a_branch_pushed_to_a_fork_has_nothing_left_to_push() {
    for (project, fork) in [("upstream", "origin"), ("origin", "fork"), ("origin", "team/acme")] {
        let dir = tempfile::tempdir().unwrap();
        let web = pushed(dir.path(), "acme-web");
        if project != "origin" {
            git(&web, &["remote", "rename", "origin", project]);
        }
        git(&web, &["init", "--quiet", "--bare", "../fork.git"]);
        git(&web, &["remote", "add", fork, "../fork.git"]);
        git(&web, &["checkout", "--quiet", "-b", "bulk-export", &format!("{project}/main")]);
        commit(&web);
        assert_eq!(read(&web), on("bulk-export", Some(1)), "{fork}：還沒推送");
        git(&web, &["push", "--quiet", fork, "bulk-export"]);
        assert_eq!(read(&web), on("bulk-export", Some(0)), "{fork}：推送到 fork 之後");
        commit(&web);
        assert_eq!(read(&web), on("bulk-export", Some(1)), "{fork}：又多一個提交");
    }
}

#[test]
fn a_commit_on_any_remote_is_pushed() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["init", "--quiet", "--bare", "../fork.git"]);
    git(&web, &["remote", "add", "fork", "../fork.git"]);
    git(&web, &["push", "--quiet", "fork", "main"]);
    for newer in ["origin", "fork"] {
        commit(&web);
        assert_eq!(read(&web), on("main", Some(1)), "{newer}：還沒推送");
        git(&web, &["push", "--quiet", newer, "main"]);
        assert_eq!(read(&web), on("main", Some(0)), "只有 {newer} 有最新的提交");
    }
}

#[test]
fn files_named_like_a_branch_do_not_hide_the_count() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    commit(&web);
    fs::create_dir_all(web.join("refs/heads")).unwrap();
    for name in ["HEAD", "main", "refs/heads/main"] {
        fs::write(web.join(name), "").unwrap();
        assert_eq!(read(&web), on("main", Some(1)), "{name}");
    }
}

/// 遠端的分支記在哪裡由 `fetch` 設定決定，不一定是遠端的名稱。
#[test]
fn a_pushed_branch_is_found_where_the_remote_keeps_it() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["config", "remote.origin.fetch", "+refs/heads/*:refs/remotes/project/*"]);
    git(&web, &["fetch", "--quiet"]);
    git(&web, &["checkout", "--quiet", "-b", "bulk-export", "project/main"]);
    commit(&web);
    assert_eq!(read(&web), on("bulk-export", Some(1)));
    git(&web, &["push", "--quiet", "origin", "bulk-export"]);
    assert_eq!(read(&web), on("bulk-export", Some(0)));
}

/// `fetch` 設定可以只涵蓋某幾條分支，其他的遠端分支仍可能留在本機。
#[test]
fn a_remote_branch_that_is_not_fetched_any_more_is_still_compared() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["checkout", "--quiet", "-b", "bulk-export"]);
    git(&web, &["push", "--quiet", "origin", "bulk-export"]);
    git(&web, &["remote", "set-branches", "origin", "main"]);
    commit(&web);
    assert_eq!(read(&web), on("bulk-export", Some(1)));
    git(&web, &["push", "--quiet", "origin", "bulk-export"]);
    git(&web, &["fetch", "--quiet", "origin", "bulk-export:refs/remotes/origin/bulk-export"]);
    assert_eq!(read(&web), on("bulk-export", Some(0)));
}

/// git 會把 `v1.0-1-g5fbd1c6` 這種名稱的結尾當成提交的代號。
#[test]
fn a_branch_named_like_a_version_is_not_taken_for_a_commit() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    commit(&web);
    let head = speclink_core::util::git(&web, &["rev-parse", "--short", "HEAD"]).unwrap();
    let name = format!("v1.0-1-g{head}");
    git(&web, &["checkout", "--quiet", "-b", &name]);
    assert_eq!(read(&web), on(&name, None), "還沒有遠端分支");
    git(&web, &["branch", "--quiet", "--set-upstream-to", "origin/main"]);
    assert_eq!(read(&web), on(&name, Some(1)), "和上游比");
    git(&web, &["push", "--quiet", "origin", &name]);
    assert_eq!(read(&web), on(&name, Some(0)));
}

/// 不分大小寫的磁碟上，git 會把 `Feature/x` 記在既有的 `feature` 資料夾裡。
#[test]
fn a_pushed_branch_is_found_when_only_the_case_of_its_folder_differs() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["push", "--quiet", "origin", "main:feature/old"]);
    git(&web, &["checkout", "--quiet", "-b", "Feature/x", "origin/main"]);
    commit(&web);
    git(&web, &["push", "--quiet", "origin", "Feature/x"]);
    assert_eq!(read(&web), on("Feature/x", Some(0)));
}

#[test]
fn a_remote_branch_that_only_ends_the_same_is_another_branch() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["checkout", "--quiet", "-b", "export"]);
    git(&web, &["push", "--quiet", "origin", "export"]);
    commit(&web);
    git(&web, &["push", "--quiet", "origin", "export:bulk/export"]);
    assert_eq!(read(&web), on("export", Some(1)));
}

#[test]
fn a_local_upstream_is_not_a_remote_branch() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["checkout", "--quiet", "-b", "bulk-export", "--track", "main"]);
    commit(&web);
    assert_eq!(read(&web), on("bulk-export", None));
    git(&web, &["push", "--quiet", "origin", "bulk-export"]);
    assert_eq!(read(&web), on("bulk-export", Some(0)), "推送之後有同名的遠端分支");
}

#[test]
fn a_tag_with_the_same_name_does_not_change_the_branch_name() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["tag", "main"]);
    commit(&web);
    assert_eq!(read(&web), on("main", Some(1)));
}

#[test]
fn a_folder_that_is_not_on_a_branch_has_none() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(read(dir.path()), None, "不是 git 專案");
    assert_eq!(read(&dir.path().join("gone")), None, "資料夾不見了");
    let web = pushed(dir.path(), "acme-web");
    git(&web, &["checkout", "--quiet", "--detach"]);
    assert_eq!(read(&web), None, "沒有停在分支上");
}

#[test]
fn a_worktree_does_not_change_the_branch_of_its_main_folder() {
    let dir = tempfile::tempdir().unwrap();
    let web = pushed(dir.path(), "acme-web");
    let worktree = dir.path().join("bulk-export");
    git(&web, &["worktree", "add", "--quiet", "-b", "bulk-export", worktree.to_str().unwrap()]);
    assert_eq!(read(&web), on("main", Some(0)));
    assert_eq!(read(&worktree), on("bulk-export", None));
}
