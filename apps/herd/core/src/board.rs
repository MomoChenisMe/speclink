//! 看板的資料。讀寫都由 speclink-desktop-core 做，和 Speclink Desktop 的看板相同；
//! 這裡只確認專案在清單上，把幾份清單合成一份。

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use speclink_core::config::WorkflowConfig;
use speclink_core::discuss::{conclusion_text, cuts::parse_cuts};
use speclink_core::store::{DiscussionDoc, Store};
use speclink_desktop_core::watch::WatchSlot;
use speclink_desktop_core::{cache, discussions, init_core_context, manage, query, search};

use crate::checks::CHECK;
use crate::enable::{state, SpeclinkState};
use crate::{link, Herd};

/// 一次存檔會連著動好幾個檔案，等它們都寫完才通知一次。
pub(crate) const SETTLE: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// `changes`、`planError`、`next` 與 `unpromotedCuts`。
    #[serde(flatten)]
    changes: Value,
    /// `active` 與 `archived`。
    discussions: Value,
    archived_changes: Value,
    /// 規格資料夾的名稱。
    spec_dir: Value,
    /// 專案開著 worktree 流程。
    worktree: bool,
}

/// 主區正在顯示的專案的檔案監看，同一時間最多一個專案。
pub(crate) struct Watching {
    tickets: AtomicU64,
    slots: Mutex<Slots>,
}

struct Slots {
    /// 規格資料夾，與每個 worktree 裡的那一份。
    specs: WatchSlot,
    /// `.speclink.yaml`，不在規格資料夾裡。它讀不懂時規格掛不起來，要靠這一個知道修好了。
    settings: WatchSlot,
}

impl Default for Watching {
    fn default() -> Self {
        let slots = Slots { specs: WatchSlot::new(), settings: WatchSlot::new() };
        Watching { tickets: AtomicU64::new(0), slots: Mutex::new(slots) }
    }
}

/// 變更、討論、規格與手冊頁的名稱：不能指到別的資料夾。
pub(crate) fn plain_name(name: &str) -> Result<(), String> {
    if query::is_single_segment(name) { Ok(()) } else { Err("error.badName".to_string()) }
}

/// 結論裡 `cut` 這一刀的條目底下，`- **Waits for**:` 寫的條件；列在下一層時接成一句。
/// 結論由 agent 寫，不一定照範本。漏掉的話沒有別的地方會再確認，所以相近的寫法都認。
fn waits_for(conclusion: &str, cut: &str) -> Option<String> {
    const COLONS: [char; 2] = [':', '：'];
    let first = parse_cuts(conclusion).into_iter().find(|one| one.id == cut)?.line;
    let mut lines = conclusion
        .lines()
        .skip_while(|line| line.strip_prefix("- ").map(str::trim) != Some(&first))
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(char::is_whitespace));
    let depth = |line: &str| line.len() - line.trim_start().len();
    let (at, waits) = lines.by_ref().find_map(|line| {
        // 冒號在粗體裡面或外面都可以。
        let waits = item_text(line).strip_prefix("**Waits for")?.trim_start_matches(COLONS).strip_prefix("**")?;
        Some((depth(line), waits.trim_start_matches(COLONS).trim()))
    })?;
    if !waits.is_empty() {
        return Some(waits.to_string());
    }
    let below = lines.take_while(|line| line.trim().is_empty() || depth(line) > at).map(item_text);
    Some(below.filter(|text| !text.is_empty()).collect::<Vec<_>>().join("；"))
}

/// 一行的內容，不含縮排與列點。
fn item_text(line: &str) -> &str {
    let line = line.trim();
    line.strip_prefix("- ").or(line.strip_prefix("* ")).unwrap_or(line).trim_start()
}

impl Herd {
    /// 清單上的專案，而且規格在本機、讀得懂。每次讀寫都重新確認。
    pub(crate) fn local_specs(&self, project: &Path) -> Result<(), String> {
        self.listed_folder(project)?;
        match state(project) {
            SpeclinkState::Ready => Ok(()),
            SpeclinkState::Broken { reason } => Err(reason),
            _ => Err("error.noSpecs".to_string()),
        }
    }

    /// 專案裡有這個還沒封存的變更。
    pub(crate) fn active_change(&self, project: &Path, change: &str) -> Result<(), String> {
        self.local_specs(project)?;
        let context = init_core_context(project);
        let found = context.is_some_and(|context| context.store.list_changes().iter().any(|active| active.name == change));
        if found { Ok(()) } else { Err("error.changeGone".to_string()) }
    }

    /// 專案裡有這場還沒封存的討論。
    pub(crate) fn live_discussion(&self, project: &Path, slug: &str) -> Result<(), String> {
        self.discussion_in(project, slug, |store| store.list_live_discussions())
    }

    /// `among` 列出的討論裡有這一場。
    pub(crate) fn discussion_in(
        &self,
        project: &Path,
        slug: &str,
        among: impl Fn(&dyn Store) -> Vec<DiscussionDoc>,
    ) -> Result<(), String> {
        self.local_specs(project)?;
        let found = init_core_context(project).is_some_and(|context| among(&context.store).iter().any(|one| one.slug == slug));
        if found { Ok(()) } else { Err("error.discussionGone".to_string()) }
    }

    pub fn board(&self, project: &Path) -> Result<Board, String> {
        self.local_specs(project)?;
        let mut discussions = discussions::list_discussions_at(project);
        let config = init_core_context(project).and_then(|context| context.store.read_workflow_config());
        Ok(Board {
            changes: query::list_changes_at(project),
            archived_changes: cache::archived_changes_at(project)["archived"].take(),
            spec_dir: discussions["specDir"].take(),
            discussions: json!({ "active": discussions["active"].take(), "archived": discussions["archived"].take() }),
            worktree: WorkflowConfig::from_text(config.as_deref()).is_ok_and(|config| config.worktree == Some(true)),
        })
    }

    /// 文件的全文裡找得到 `text` 的卡片，和 Desktop 的看板相同。
    pub fn search_board(&self, project: &Path, text: &str) -> Result<Value, String> {
        self.local_specs(project)?;
        Ok(search::search_workspace_at(project, text)["hits"].take())
    }

    /// 結論註明這一刀的提案要先等什麼；沒有註明，或結論裡已經沒有這一刀時是 `None`。
    pub fn cut_waits(&self, project: &Path, discussion: &str, cut: &str) -> Result<Option<String>, String> {
        self.live_discussion(project, discussion)?;
        let conclusion = init_core_context(project).and_then(|context| conclusion_text(&context.store, discussion));
        Ok(conclusion.and_then(|conclusion| waits_for(&conclusion, cut)))
    }

    /// 把卡片移到同一欄的 `prev` 與 `next` 之間；沒有的那一邊是欄頂或欄底。
    pub fn reorder_card(
        &self,
        project: &Path,
        kind: &str,
        id: &str,
        prev: Option<&str>,
        next: Option<&str>,
    ) -> Result<(), String> {
        self.local_specs(project)?;
        [Some(id), prev, next].into_iter().flatten().try_for_each(plain_name)?;
        manage::reorder_card_at(project, kind, id, prev, next)
    }

    /// 把進行中的變更退回提案中。已經有做過的痕跡時，錯誤是和 Desktop 相同的 `revertBlocked` JSON。
    pub fn revert_change(&self, project: &Path, change: &str) -> Result<(), String> {
        self.local_specs(project)?;
        plain_name(change)?;
        manage::revert_change_to_proposed_at(project, change)
    }

    /// 換掉 agent 標記的變更；`None` 是不標記。只改標籤，不碰檔案，也不影響它正在做的事。
    pub fn set_work_change(&self, address: &str, change: Option<&str>) -> Result<(), String> {
        let Some(project) = self.project_of(address) else {
            self.listed_or_gone(address)?;
            return Err("error.terminalUnlisted".to_string());
        };
        if let Some(change) = change {
            self.active_change(&project, change)?;
        }
        // 空字串是清掉標籤；做法的標籤不動，它正在做的事沒有變。
        let mut labels = BTreeMap::from([("speclink.change", change.unwrap_or_default()), ("speclink.discussion", "")]);
        if change.is_none() {
            // 沒有變更的標籤時會改看 focus，留著的話卡片上仍然有它。
            labels.insert("speclink.focus", "");
        } else {
            // 代測的 agent 不算在做變更；使用者說它在做，就不再是代測。
            labels.insert(CHECK, "");
        }
        let labels = labels.into_iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        link::label(&self.0.target, address, &labels)
    }

    /// 給 [`Herd::watch_board`] 的號碼。進背景之前先拿：很快換了兩次專案時，慢的那一次不會蓋掉最後一次。
    pub fn watch_ticket(&self) -> u64 {
        self.0.watching.tickets.fetch_add(1, Ordering::Relaxed)
    }

    /// 改成監看這個專案的規格與設定檔，改變時呼叫 `on_change`；`None` 時不再監看。
    /// 再監看一次同一個專案時，只有 worktree 或設定檔不同了才會重掛。
    pub fn watch_board(
        &self,
        ticket: u64,
        project: Option<&Path>,
        on_change: impl Fn() + Clone + Send + 'static,
    ) -> Result<(), String> {
        let listed = project.map(|project| self.listed_folder(project).map(|()| project)).transpose();
        let mut slots = self.0.watching.slots.lock().unwrap();
        let Ok(Some(project)) = listed else {
            slots.specs.stop(ticket);
            slots.settings.stop(ticket);
            return listed.map(|_| ());
        };
        let settings = slots.settings.rearm_checkout(ticket, project, SETTLE, on_change.clone());
        slots.specs.rearm(ticket, project, SETTLE, on_change).and(settings).map(|_| ())
    }
}

#[cfg(all(test, unix))]
pub(crate) mod tests;
