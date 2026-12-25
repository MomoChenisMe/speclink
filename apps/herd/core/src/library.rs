//! 規格、手冊與已封存三頁的內容。讀取都由 speclink-desktop-core 做，和 Speclink Desktop
//! 相同；這裡只確認專案在清單上、名稱不會指到別的資料夾，並分開「沒有」與「讀不到」。

use std::fs;
use std::path::Path;

use serde_json::Value;
use speclink_desktop_core::{init_core_context, manual, query};

use crate::board::plain_name;
use crate::detail::{if_there, unless_missing};
use crate::Herd;

impl Herd {
    /// `{ specs }`；還沒有規格時是空的，規格的資料夾在、讀不到時是錯誤。
    pub fn list_specs(&self, project: &Path) -> Result<Value, String> {
        self.spec_folder(project, "specs")?;
        Ok(query::list_specs_at(project))
    }

    /// 沒有這一份時是 `None`；檔案在、讀不到時是錯誤。
    pub fn spec_document(&self, project: &Path, name: &str) -> Result<Option<String>, String> {
        self.named(project, name)?;
        if_there(query::spec_location_at(project, name), fs::read_to_string)
    }

    /// 手冊的索引；還沒有手冊時 `present` 是 false，手冊的資料夾在、讀不到時是錯誤。
    pub fn list_manual_pages(&self, project: &Path) -> Result<Value, String> {
        self.spec_folder(project, "manual")?;
        Ok(manual::list_manual_pages_at(project))
    }

    /// 一頁手冊的內文，不含開頭的設定。
    pub fn manual_page(&self, project: &Path, slug: &str) -> Result<Option<String>, String> {
        self.named(project, slug)?;
        if_there(manual::manual_location_at(project, slug), fs::read_to_string)?;
        Ok(manual::manual_page_at(project, slug))
    }

    /// `change` 是封存目錄的名稱，帶日期。
    pub fn archived_document(&self, project: &Path, change: &str, artifact: &str) -> Result<Option<String>, String> {
        self.named(project, change)?;
        if_there(query::archived_document_location_at(project, change, artifact), fs::read_to_string)
    }

    pub fn archived_capabilities(&self, project: &Path, change: &str) -> Result<Vec<String>, String> {
        self.named(project, change)?;
        if_there(query::archived_document_location_at(project, change, "specs"), fs::read_dir)?;
        Ok(query::archived_capabilities_at(project, change))
    }

    /// `station` 是 `review` 或 `verify`；封存時沒有留下紀錄的是 `None`。
    pub fn archived_ticket(&self, project: &Path, change: &str, station: &str) -> Result<Option<Value>, String> {
        let text = self.archived_document(project, change, &format!("{station}.md"))?;
        Ok(text.and_then(|text| query::ticket_json_from_text(station, &text)))
    }

    /// 清單上的專案裡，一份規格、一頁手冊或一個已封存變更的名稱。
    pub(crate) fn named(&self, project: &Path, name: &str) -> Result<(), String> {
        self.local_specs(project)?;
        plain_name(name)
    }

    /// 確認規格資料夾裡的 `folder` 讀得到；還沒有它不是錯誤。
    fn spec_folder(&self, project: &Path, folder: &str) -> Result<(), String> {
        self.local_specs(project)?;
        let Some(context) = init_core_context(project) else { return Ok(()) };
        unless_missing(fs::read_dir(context.workspace.spec_dir().join(folder))).map(|_| ())
    }
}

#[cfg(all(test, unix))]
mod tests;
