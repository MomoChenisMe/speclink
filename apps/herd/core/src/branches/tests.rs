use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::*;

pub(crate) fn git(folder: &Path, args: &[&str]) {
    let identity = ["-c", "user.name=Acme", "-c", "user.email=acme@example.com", "-c", "commit.gpgsign=false"];
    let done = Command::new("git").arg("-C").arg(folder).args(identity).args(args).output().unwrap();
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
