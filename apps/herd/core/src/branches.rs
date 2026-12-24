//! 專案標題列的分支，與還沒推送的數量。只讀本機的 git，不連到網路。

use std::path::Path;

use serde::Serialize;
use speclink_core::util::git;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Branch {
    pub name: String,
    /// 還沒推送的提交數；分支沒有對應的遠端分支時是 null。
    pub ahead: Option<u32>,
}

/// 資料夾目前的分支；不是 git 專案、沒有停在分支上或讀不到時是 `None`。
pub fn read(folder: &Path) -> Option<Branch> {
    let name = git(folder, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    let ahead = git(folder, &["rev-list", "--count", "@{upstream}..HEAD"]).and_then(|count| count.parse().ok());
    Some(Branch { name, ahead })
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
