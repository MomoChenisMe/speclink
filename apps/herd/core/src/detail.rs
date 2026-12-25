//! 變更與討論的整頁詳情：讀文件、勾任務、改前置與刪除，以及用別的 app 打開文件。
//! 讀寫都由 speclink-desktop-core 做，和 Speclink Desktop 的詳情頁相同；這裡只確認
//! 專案在清單上，而且那個變更還沒封存。已封存的變更在 `library`。

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use speclink_core::store::Store;
use speclink_desktop_core::{discussions, fs_actions, init_core_context, manage, manual, query, verbs};

pub use speclink_desktop_core::discussions::DiscussionDocument;
pub use speclink_desktop_core::query::DocumentLocation;

use crate::Herd;

/// 要打開的那一份文件。前端只說是哪一份，不傳路徑；在哪裡由這裡查。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Document {
    /// `artifact` 是變更資料夾裡的檔案，例如 `proposal.md`、`specs/export-csv/spec.md`。
    Change { name: String, artifact: String },
    /// 已經封存的也可以。
    Discussion { name: String },
    Spec { name: String },
    /// `name` 是手冊頁的檔名，不含副檔名。
    Manual { name: String },
    /// `name` 是封存目錄的名稱，帶日期；`artifact` 和 `Change` 相同。
    Archived { name: String, artifact: String },
}

/// 驗證與分析的結果，和引擎的 `validate`、`analyze` 相同。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Analysis {
    validate: Value,
    analyze: Value,
}

impl Herd {
    /// 還沒寫的文件是 `None`；檔案在、讀不到時是錯誤。
    pub fn change_document(&self, project: &Path, change: &str, artifact: &str) -> Result<Option<String>, String> {
        self.active_change(project, change)?;
        let location = query::document_location_at(project, change, artifact);
        if_there(location, fs::read_to_string)
    }

    /// 還沒寫規格時是空的；規格的資料夾在、讀不到時是錯誤。
    pub fn change_capabilities(&self, project: &Path, change: &str) -> Result<Vec<String>, String> {
        self.active_change(project, change)?;
        if_there(query::document_location_at(project, change, "specs"), fs::read_dir)?;
        Ok(query::change_capabilities_at(project, change))
    }

    pub fn change_meta(&self, project: &Path, change: &str) -> Result<Option<Value>, String> {
        self.active_change(project, change)?;
        Ok(manage::change_meta_at(project, change))
    }

    /// `station` 是 `review` 或 `verify`；沒有紀錄時是 `None`，紀錄在、讀不到時是錯誤。
    pub fn station_ticket(&self, project: &Path, change: &str, station: &str) -> Result<Option<Value>, String> {
        let text = self.change_document(project, change, &format!("{station}.md"))?;
        Ok(text.and_then(|text| query::ticket_json_from_text(station, &text)))
    }

    pub fn analyze_change(&self, project: &Path, change: &str) -> Result<Analysis, String> {
        self.active_change(project, change)?;
        Ok(Analysis { validate: verbs::validate_at(project, change)?, analyze: verbs::analyze_at(project, change)? })
    }

    /// 可以設成前置的變更。
    pub fn depends_candidates(&self, project: &Path, change: &str) -> Result<Vec<String>, String> {
        self.active_change(project, change)?;
        manage::depends_candidates_at(project, change)
    }

    pub fn discussion_document(&self, project: &Path, slug: &str) -> Result<Option<DiscussionDocument>, String> {
        self.any_discussion(project, slug)?;
        Ok(discussions::discussion_document_at(project, slug))
    }

    /// 專案裡有這場討論；已經封存的也可以。
    fn any_discussion(&self, project: &Path, slug: &str) -> Result<(), String> {
        self.local_specs(project)?;
        let found = init_core_context(project).is_some_and(|context| {
            let (live, archived) = (context.store.list_live_discussions(), context.store.list_archived_discussions());
            live.iter().chain(&archived).any(|one| one.slug == slug)
        });
        if found { Ok(()) } else { Err("error.discussionGone".to_string()) }
    }

    /// `task` 是任務的 ID；沒有 ID 的任務用它是第幾項，從 1 開始。
    pub fn set_task_done(&self, project: &Path, change: &str, task: &str, done: bool) -> Result<(), String> {
        self.active_change(project, change)?;
        manage::set_task_done_at(project, change, task, done)
    }

    pub fn set_all_tasks(&self, project: &Path, change: &str, done: bool) -> Result<(), String> {
        self.active_change(project, change)?;
        manage::set_all_tasks_at(project, change, done)
    }

    /// 把第 `from` 項移到第 `to` 項的前面或後面；`before` 沒有給時由移動的方向決定。
    pub fn move_task(
        &self,
        project: &Path,
        change: &str,
        from: usize,
        to: usize,
        before: Option<bool>,
    ) -> Result<(), String> {
        self.active_change(project, change)?;
        manage::move_task_at(project, change, from, to, before)
    }

    /// 把 `on` 加成 `change` 的前置；`remove` 時改成移除。
    pub fn set_change_depends(&self, project: &Path, change: &str, on: &[String], remove: bool) -> Result<(), String> {
        self.active_change(project, change)?;
        manage::set_depends_at(project, change, on, remove)
    }

    /// 刪掉整個變更。已經開工，或開著 worktree 時會被拒絕。
    pub fn delete_change(&self, project: &Path, change: &str) -> Result<(), String> {
        self.active_change(project, change)?;
        manage::delete_change_at(project, change)
    }

    /// 文件現在的位置，有 worktree 時是那裡的那一份；檔案不在時是 `None`。
    pub fn document_location(&self, project: &Path, document: &Document) -> Result<Option<DocumentLocation>, String> {
        let location = match document {
            Document::Change { name, artifact } => {
                self.active_change(project, name)?;
                query::document_location_at(project, name, artifact)
            }
            Document::Discussion { name } => {
                self.any_discussion(project, name)?;
                discussions::discussion_location_at(project, name)
            }
            Document::Spec { name } => {
                self.named(project, name)?;
                query::spec_location_at(project, name)
            }
            Document::Manual { name } => {
                self.named(project, name)?;
                manual::manual_location_at(project, name)
            }
            Document::Archived { name, artifact } => {
                self.named(project, name)?;
                query::archived_document_location_at(project, name, artifact)
            }
        };
        Ok(location.filter(|found| Path::new(&found.path).is_file()))
    }

    /// 可以在 Finder 顯示的位置。
    pub fn document_to_reveal(&self, project: &Path, document: &Document) -> Result<PathBuf, String> {
        let found = self.document_location(project, document)?.ok_or("error.documentGone")?;
        Ok(PathBuf::from(found.path))
    }

    /// 可以用預設的 app 打開的位置；只收 Markdown 文件，其他檔案可能會被當成程式執行。
    pub fn document_to_open(&self, project: &Path, document: &Document) -> Result<PathBuf, String> {
        let path = self.document_to_reveal(project, document)?;
        fs_actions::check_default_open(&path.to_string_lossy())?;
        Ok(path)
    }
}

/// 讀那個位置；還沒有時是 `None`，有、讀不到時是錯誤。
pub(crate) fn if_there<T>(
    location: Option<DocumentLocation>,
    read: impl FnOnce(String) -> io::Result<T>,
) -> Result<Option<T>, String> {
    let Some(found) = location else { return Ok(None) };
    unless_missing(read(found.path))
}

pub(crate) fn unless_missing<T>(read: io::Result<T>) -> Result<Option<T>, String> {
    match read {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(all(test, unix))]
mod tests;
