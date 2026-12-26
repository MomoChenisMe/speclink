//! 左欄的一列：把 herdr-core 的一筆終端機轉成畫面要的內容。前端只翻成文字與排版。

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::agents::AgentKind;
use crate::checks::{is_test, CHECK};
use crate::hc::Terminal;
use crate::tools::{tool, Tool};

/// agent 自己寫的一句在做什麼，給沒有用 Speclink 的工作。規則檔的「Herdr 用法」教它寫。
pub(crate) const TASK: &str = "speclink-herd.task";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub address: String,
    pub agent: Agent,
    /// 目前執行的程式名稱。
    pub program: String,
    /// 在執行哪一種有圖示的程式。只有一般終端機才有。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<Tool>,
    pub name: Name,
    /// 正在做的那一步；說不出來時是 null，前端寫 agent 的種類。
    pub step: Option<Step>,
    /// 沒有回報時是 null。
    pub state: Option<RowState>,
    /// 在等什麼；不是 `blocked` 或沒說原因時是 null。
    pub waiting: Option<Waiting>,
    /// 使用者在某個 app 看過這一輪的結果。
    pub seen: bool,
    pub folder: String,
    pub created: u64,
    /// 開啟它的終端機。不一定在同一個專案的列裡：可能已經結束，或在別的地方，這時 `depth` 是 0。
    pub parent: Option<String>,
    /// 關閉它時會一起結束的終端機數量。要看整份清單才知道，`row` 先寫 0。
    pub children: usize,
    /// 在第幾層，0 是最外層。要看同一個專案的其他列才知道，由 `sort` 寫上。
    pub depth: usize,
    /// 工作資料夾在 worktree 裡。要讀檔案才知道，`row` 先寫 `false`。
    #[serde(rename = "inWorktree")]
    pub in_worktree: bool,
    /// 目前的資料夾不在這個專案裡，是靠標籤或開它的那一個歸過來的；這時 `work` 是空的。`row` 先寫 `false`。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub away: bool,
    pub work: Work,
    /// 標籤的原樣，只給 [`Row::attribute`] 算 `name` 與 `work`；其他地方一律用 `work`。離開專案的也是空的。
    #[serde(skip)]
    pub labelled: Work,
}

impl Row {
    /// 標籤同時有變更與討論時，算出 `name` 與 `work` 是哪一個：寫完提案停下來的，在討論還有刀沒轉出時是討論，
    /// 其他時候是變更。`unpromoted` 是這個專案裡還有刀沒轉出的討論。每次都從標籤的原樣算起，刀都轉出之後才換得回來。
    pub(crate) fn attribute(&mut self, unpromoted: &BTreeSet<String>) {
        let Work { change: Some(change), discussion: Some(discussion), skill, .. } = &self.labelled else { return };
        // 一般終端機不看標籤。
        if self.agent == Agent::Terminal {
            return;
        }
        let has_stopped = matches!(self.state, Some(RowState::Idle | RowState::Done));
        let proposed = skill.as_deref() == Some("speclink-propose");
        let on_discussion = has_stopped && proposed && unpromoted.contains(discussion);
        self.name.text = if on_discussion { discussion } else { change }.clone();
        self.work = self.labelled.clone();
        if on_discussion {
            // `focus` 留著的話，看板會把它列在最後寫的那張變更卡上。
            (self.work.change, self.work.focus) = (None, None);
        }
    }

    /// 標籤寫著變更，不論現在算在誰身上。
    pub(crate) fn is_labelled_with_change(&self) -> bool {
        self.labelled.change.is_some()
    }
}

/// 標籤上寫的、正在做的東西。看板用它把 agent 放到卡片上。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Work {
    pub change: Option<String>,
    pub discussion: Option<String>,
    pub skill: Option<String>,
    /// `speclink` 指令最後一次碰到的變更。
    pub focus: Option<String>,
    /// 在處理哪一項手動任務：`fix:<任務>` 是使用者回報了問題，`test:<任務>` 是代測。
    /// `<任務>` 是任務的 ID，沒有時是 `<變更>#<第幾項>`；空的是那一項已經有了結果。
    pub check: Option<String>,
}

impl Work {
    /// 在代測手動任務。它可能自己標記了變更，但不算在做那個變更。
    pub(crate) fn is_test(&self) -> bool {
        is_test(self.check.as_deref())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Agent {
    /// 回報過狀態，但不是認得的 agent。
    Other,
    /// 沒有回報過狀態的一般終端機。
    Terminal,
    #[serde(untagged)]
    Known(AgentKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RowState {
    Blocked,
    Working,
    Done,
    Error,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Waiting {
    Permission,
    Question,
    Auth,
}

/// 使用者認得出這一列的名稱。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    pub kind: NameKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NameKind {
    /// 標籤上的變更或討論。
    Speclink,
    Text,
}

/// 正在做的那一步。做法的中文名稱在前端。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Step {
    Skill { skill: String },
    Text { text: String },
}

pub fn row(terminal: &Terminal) -> Row {
    let status = terminal.status.as_ref();
    let state = status.and_then(|status| match status.state.as_str() {
        "blocked" => Some(RowState::Blocked),
        "working" => Some(RowState::Working),
        "done" => Some(RowState::Done),
        "error" => Some(RowState::Error),
        "idle" => Some(RowState::Idle),
        _ => None,
    });
    let waiting = status.filter(|_| state == Some(RowState::Blocked)).and_then(|status| match status.kind.as_deref()? {
        "permission" => Some(Waiting::Permission),
        "question" => Some(Waiting::Question),
        "auth" => Some(Waiting::Auth),
        _ => None,
    });
    let turn = terminal.turn.to_string();
    let program = program(terminal);
    let reported = status.and_then(|status| AgentKind::named(status.app.as_deref()?));
    let unknown = if status.is_some() { Agent::Other } else { Agent::Terminal };
    let agent = reported.or_else(|| AgentKind::named(&program)).map_or(unknown, Agent::Known);
    let name = name(terminal, agent, &program);
    Row {
        address: terminal.address.clone(),
        agent,
        step: step(terminal, agent, &program, &name.text),
        name,
        state,
        waiting,
        seen: ["herdr.seen", "flockbell.seen"].iter().any(|label| terminal.labels.get(*label) == Some(&turn)),
        program,
        tool: running_tool(terminal).filter(|_| agent == Agent::Terminal),
        folder: terminal.folder().to_string(),
        created: terminal.created_ms,
        parent: terminal.parent.clone(),
        children: 0,
        depth: 0,
        in_worktree: false,
        away: false,
        work: work(terminal),
        labelled: work(terminal),
    }
}

/// 最外層依開啟的先後排列，每一列後面接著它開的那些，逐層往下；同一時間開的依編號（`t9` 在 `t10` 之前）。
/// 開它的不在 `rows` 裡時是最外層。
pub fn sort(rows: &mut Vec<Row>) {
    rows.sort_by(|a, b| {
        (a.created, a.address.len(), &a.address).cmp(&(b.created, b.address.len(), &b.address))
    });
    let opened = |opener: &Row, row: &Row| row.parent.as_ref() == Some(&opener.address);
    let mut left = std::mem::take(rows);
    while !left.is_empty() {
        // 開它的還沒排的先等著。`parent` 是外部資料，互相指成一圈時每一個都在等，就從最早開的開始，一個都不能少。
        let next = left.iter().position(|row| !left.iter().any(|other| opened(other, row))).unwrap_or(0);
        let row = left.remove(next);
        let Some(opener) = rows.iter().position(|other| opened(other, &row)) else {
            rows.push(Row { depth: 0, ..row });
            continue;
        };
        // 排在開它的那個底下所有的後面。
        let depth = rows[opener].depth + 1;
        let below = rows[opener + 1..].iter().take_while(|other| other.depth >= depth).count();
        rows.insert(opener + 1 + below, Row { depth, ..row });
    }
}

/// 目前執行的程式名稱。系統給的名稱不一定認得出 agent：Claude Code 的是版本號，
/// 以 node 執行的 agent 是 `node`，這兩種改看 argv。
fn program(terminal: &Terminal) -> String {
    let Some(foreground) = &terminal.foreground else { return String::new() };
    let file_name = |index: usize| {
        let stem = Path::new(foreground.argv.get(index)?).file_stem()?;
        Some(stem.to_string_lossy().into_owned())
    };
    let script = if matches!(foreground.name.as_str(), "node" | "bun") { file_name(1) } else { None };
    [file_name(0), script]
        .into_iter()
        .flatten()
        .find(|name| AgentKind::named(name).is_some())
        .unwrap_or_else(|| foreground.name.clone())
}

/// 目前執行的程式是哪一種。改過自己名稱而認不出來的，看開終端機時的指令。先看前者：npm 清掉了參數，但整句都在它的
/// 名稱裡，而以 `zsh -c` 開的，開的時候只看得出是 `zsh`。
fn running_tool(terminal: &Terminal) -> Option<Tool> {
    let foreground = terminal.foreground.as_ref()?;
    tool(&foreground.argv).or_else(|| tool(terminal.command()))
}

/// 一般終端機不看標題與標籤：shell 把標題設成路徑或指令，`speclink` 指令會自動貼上變更的標籤，
/// 兩者都會蓋掉使用者自己取的名字。
fn name(terminal: &Terminal, agent: Agent, program: &str) -> Name {
    let given = non_blank(terminal.name.as_deref()).unwrap_or(program);
    if agent == Agent::Terminal {
        return Name { kind: NameKind::Text, text: given.to_string() };
    }
    if let Some(tracked) = label(terminal, "speclink.change").or_else(|| label(terminal, "speclink.discussion")) {
        return Name { kind: NameKind::Speclink, text: tracked.to_string() };
    }
    let reported = terminal.status.as_ref().and_then(|status| non_blank(status.title.as_deref()));
    let text = label(terminal, TASK).or(reported).or_else(|| non_blank(Some(&terminal.title))).unwrap_or(given);
    Name { kind: NameKind::Text, text: text.to_string() }
}

fn step(terminal: &Terminal, agent: Agent, program: &str, name: &str) -> Option<Step> {
    let text = if agent == Agent::Terminal {
        non_blank(Some(program))
    } else if let Some(skill) = label(terminal, "speclink.skill") {
        return Some(Step::Skill { skill: skill.to_string() });
    } else {
        non_blank(terminal.status.as_ref()?.msg.as_deref())
    };
    text.filter(|text| *text != name).map(|text| Step::Text { text: text.to_string() })
}

fn work(terminal: &Terminal) -> Work {
    let text = |key| label(terminal, key).map(str::to_string);
    Work {
        change: text("speclink.change"),
        discussion: text("speclink.discussion"),
        skill: text("speclink.skill"),
        focus: text("speclink.focus"),
        check: text(CHECK),
    }
}

fn label<'a>(terminal: &'a Terminal, key: &str) -> Option<&'a str> {
    non_blank(terminal.labels.get(key).map(String::as_str))
}

/// 去掉頭尾空白；只有空白時算沒有值。
fn non_blank(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests;
