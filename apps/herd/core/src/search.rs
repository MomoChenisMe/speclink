//! 搜尋用的名單：清單上每個專案的變更、討論、規格、手冊與已封存。只有名稱、一行說明與
//! 規格的需求標題，不含全文；比對與排序由前端做。agent 不在這裡，前端本來就有。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::Serialize;
use serde_json::Value;
use speclink_core::listing::spec_detail;
use speclink_core::store::Store;
use speclink_desktop_core::query::purpose_is_placeholder;
use speclink_desktop_core::{cache, discussions, init_core_context, manual, query};

use crate::detail::unless_missing;
use crate::enable::{state, SpeclinkState};
use crate::Herd;

/// 一個專案的名單。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listing {
    pub project: PathBuf,
    /// 有一部分讀不到時，讀得到的仍在這裡。
    pub entries: Vec<Entry>,
    /// 讀不到的原因；沒有 Speclink 不算。
    pub failed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entry {
    pub kind: Kind,
    /// 打開它要用的名稱：已封存的帶日期，手冊是檔名。
    pub name: String,
    /// 一行說明；手冊是頁面的標題。
    pub line: Option<String>,
    /// 規格的需求標題。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headings: Option<Vec<String>>,
    /// 變更所在的 worktree。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Change,
    Discussion,
    Spec,
    Manual,
    Archived,
}

/// 每個專案的規格上次解析的結果。
pub(crate) type ParsedSpecs = Mutex<HashMap<PathBuf, HashMap<String, Parsed>>>;

pub(crate) struct Parsed {
    /// 解析時檔案的修改時間與大小，都沒變就不再讀。
    file: (SystemTime, u64),
    entry: Entry,
}

fn entry(kind: Kind, name: &Value, line: &Value) -> Option<Entry> {
    let name = name.as_str()?.to_string();
    Some(Entry { kind, name, line: line.as_str().map(str::to_string), headings: None, worktree: None })
}

/// `list` 裡的每一項，名稱與說明在 `name` 與 `line` 這兩個欄位。
fn entries<'a>(kind: Kind, list: &'a Value, name: &'a str, line: &'a str) -> impl DoubleEndedIterator<Item = Entry> + 'a {
    list.as_array().into_iter().flatten().filter_map(move |item| entry(kind, &item[name], &item[line]))
}

fn changes(project: &Path) -> Vec<Entry> {
    let listed = query::list_changes_at(project);
    let changes = listed["changes"].as_array().into_iter().flatten();
    let one = |change: &Value| {
        let worktree = change["worktree"]["path"].as_str().map(str::to_string);
        Some(Entry { worktree, ..entry(Kind::Change, &change["name"], &change["whyExcerpt"])? })
    };
    changes.filter_map(one).collect()
}

fn spec(name: &str, text: &str) -> Entry {
    let line = spec_detail(text).purpose_excerpt.filter(|purpose| !purpose_is_placeholder(Some(purpose)));
    let headings = text.lines().filter_map(|line| line.trim().strip_prefix("### Requirement:"));
    let headings = headings.map(|heading| heading.trim().to_string()).collect();
    Entry { kind: Kind::Spec, name: name.to_string(), line, headings: Some(headings), worktree: None }
}

/// 規格資料夾裡讀不到的那一個的原因；還沒有的不算。
fn unreadable(specs: &Path) -> Option<String> {
    let folders = ["changes", "changes/archive", "discussions", "specs", "manual"];
    folders.iter().find_map(|folder| unless_missing(fs::read_dir(specs.join(folder))).err())
}

impl Herd {
    /// 逐一讀清單上的專案，讀完一個就交給 `send` 一次；全部讀完才回來。
    pub fn search_entries(&self, mut send: impl FnMut(Listing)) {
        let projects = self.data().listed.clone();
        for project in projects {
            send(self.listing(project));
        }
    }

    fn listing(&self, project: PathBuf) -> Listing {
        let context = match self.listed_folder(&project).map(|()| state(&project)) {
            Ok(SpeclinkState::Ready) => init_core_context(&project),
            Ok(SpeclinkState::Broken { reason }) | Err(reason) => {
                return Listing { project, entries: Vec::new(), failed: Some(reason) };
            }
            Ok(_) => None,
        };
        let Some(context) = context else { return Listing { project, entries: Vec::new(), failed: None } };

        let mut all = changes(&project);
        all.extend(entries(Kind::Discussion, &discussions::list_discussions_at(&project)["active"], "slug", "topic"));
        all.extend(self.specs(&project, &context.store));
        all.extend(entries(Kind::Manual, &manual::list_manual_pages_at(&project)["pages"], "slug", "title"));
        // 名單依日期由舊到新，這裡要最近的在前。
        all.extend(entries(Kind::Archived, &cache::archived_changes_at(&project)["archived"], "datedName", "line").rev());
        Listing { failed: unreadable(&context.workspace.spec_dir()), project, entries: all }
    }

    /// 專案的規格。檔案沒有改過的用上次解析的結果；不在了的一併忘掉。
    fn specs(&self, project: &Path, store: &dyn Store) -> Vec<Entry> {
        let mut before = self.0.parsed_specs.lock().unwrap().remove(project).unwrap_or_default();
        let mut parsed = HashMap::new();
        let mut entries = Vec::new();
        for name in store.list_canonical_capabilities() {
            let metadata = fs::metadata(store.canonical_spec_path(&name)).ok();
            let file = metadata.and_then(|file| Some((file.modified().ok()?, file.len())));
            let same = before.remove(&name).filter(|parsed| Some(parsed.file) == file).map(|parsed| parsed.entry);
            let entry = same.or_else(|| Some(spec(&name, &store.read_canonical_spec(&name)?)));
            // 讀不到內容的仍列出名稱，不記住，下次再讀。
            entries.push(entry.clone().unwrap_or_else(|| spec(&name, "")));
            if let (Some(file), Some(entry)) = (file, entry) {
                parsed.insert(name, Parsed { file, entry });
            }
        }
        self.0.parsed_specs.lock().unwrap().insert(project.to_path_buf(), parsed);
        entries
    }
}

#[cfg(all(test, unix))]
mod tests;
