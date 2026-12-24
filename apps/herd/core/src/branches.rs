//! 專案標題列的分支，與還沒推送的數量。只讀本機的 git，不連到網路。

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;
use speclink_core::util::git;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Branch {
    pub name: String,
    /// 還沒推送的提交數；沒有遠端分支可以比時是 null。
    pub ahead: Option<u32>,
}

/// 資料夾目前的分支；不是 git 專案、沒有停在分支上或讀不到時是 `None`。
pub fn read(folder: &Path) -> Option<Branch> {
    let head = git(folder, &["symbolic-ref", "--quiet", "HEAD"])?;
    // 不用 `--short`：有同名的標籤時它會給 `heads/main`。
    let name = head.strip_prefix("refs/heads/")?.to_string();
    let ahead = ahead(folder, &head, &name);
    Some(Branch { name, ahead })
}

/// 先和各遠端的同名分支比，都沒有才和上游比。不能只看上游：分支常從 `origin/main` 開出來，
/// 再推送到同名的遠端分支或自己的 fork，上游仍是 `origin/main`；上游也可能是本機的分支。
fn ahead(folder: &Path, head: &str, name: &str) -> Option<u32> {
    // `show-ref --verify` 只認完整的名稱。`rev-list` 找不到 `v1.0-3-g5fbd1c6` 這種名稱時，
    // 會把結尾當成提交的代號。
    let find = |branch: &str| {
        let remote = branch.starts_with("refs/remotes/");
        remote.then(|| git(folder, &["show-ref", "--verify", "--hash", branch])).flatten()
    };
    // 一個遠端都沒有時，`git config` 會失敗。
    let settings = ["config", "--null", "--get-regexp", r"^remote\..*\.(url|fetch)$"];
    let settings = git(folder, &settings).unwrap_or_default();
    let mut places = BTreeSet::new();
    for (key, value) in settings.split('\0').filter_map(|setting| setting.split_once('\n')) {
        let Some((remote, setting)) = key.strip_prefix("remote.").and_then(|key| key.rsplit_once('.')) else { continue };
        // 遠端名稱底下一律要查：`fetch` 設定可以只涵蓋某幾條分支，其他的仍可能留在本機。
        places.insert(format!("refs/remotes/{remote}/{name}"));
        if setting == "fetch" {
            places.extend(kept_at(value, head));
        }
    }
    let mut pushed: Vec<_> = places.iter().filter_map(|place| find(place)).collect();
    if pushed.is_empty() {
        pushed.push(find(&git(folder, &["for-each-ref", "--format=%(upstream)", head])?)?);
    }
    let mut count = vec!["rev-list", "--count", head, "--not"];
    count.extend(pushed.iter().map(String::as_str));
    count.push("--"); // 有檔案叫 `refs/heads/main` 時，不把分支當成檔案
    git(folder, &count)?.parse().ok()
}

/// `fetch` 設定把這個分支記在本機的哪裡，例如 `+refs/heads/*:refs/remotes/origin/*`。
fn kept_at(rule: &str, head: &str) -> Option<String> {
    let (from, to) = rule.trim_start_matches('+').split_once(':')?;
    let Some((start, end)) = from.split_once('*') else {
        return (from == head).then(|| to.to_string());
    };
    Some(to.replacen('*', head.strip_prefix(start)?.strip_suffix(end)?, 1))
}

/// 能不能執行 git。macOS 沒有開發者工具時，`git` 只是一個會跳出安裝視窗的空殼。
pub fn can_read() -> bool {
    #[cfg(target_os = "macos")]
    return std::process::Command::new("xcode-select").arg("-p").output().is_ok_and(|found| found.status.success());
    #[cfg(not(target_os = "macos"))]
    true
}

#[cfg(test)]
pub(crate) mod tests;
