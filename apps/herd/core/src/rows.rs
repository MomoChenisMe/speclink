//! 左欄的一列：把 herdr-core 的一筆終端機轉成畫面要的內容。前端只翻成文字與排版。

use std::path::Path;

use serde::Serialize;

use crate::hc::Terminal;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub address: String,
    pub agent: Agent,
    /// 目前執行的程式名稱。
    pub program: String,
    /// 沒有回報時是 null。
    pub state: Option<RowState>,
    /// 在等什麼；不是 `blocked` 或沒說原因時是 null。
    pub waiting: Option<Waiting>,
    /// 使用者在某個 app 看過這一輪的結果。
    pub seen: bool,
    pub doing: Doing,
    pub folder: String,
    pub created: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Agent {
    Claude,
    Codex,
    Pi,
    Antigravity,
    /// 回報過狀態，但不是認得的 agent。
    Other,
    /// 沒有回報過狀態的一般終端機。
    Terminal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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

/// 正在做的事。做法的中文名稱在前端。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Doing {
    Speclink { skill: String, name: String },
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
    let reported = status.and_then(|status| agent_named(status.app.as_deref()?));
    let unknown = if status.is_some() { Agent::Other } else { Agent::Terminal };
    Row {
        address: terminal.address.clone(),
        agent: reported.or_else(|| agent_named(&program)).unwrap_or(unknown),
        state,
        waiting,
        seen: ["herdr.seen", "flockbell.seen"].iter().any(|label| terminal.labels.get(*label) == Some(&turn)),
        doing: doing(terminal, &program),
        program,
        folder: terminal.folder().to_string(),
        created: terminal.created_ms,
    }
}

/// 依開啟的先後排列；同一時間開的依編號（`t9` 在 `t10` 之前）。
pub fn sort(rows: &mut [Row]) {
    rows.sort_by(|a, b| {
        (a.created, a.address.len(), &a.address).cmp(&(b.created, b.address.len(), &b.address))
    });
}

/// 認得的 agent：它自己回報的名稱，或執行檔的名稱。
fn agent_named(name: &str) -> Option<Agent> {
    match name {
        "claude" | "claude-code" => Some(Agent::Claude),
        "codex" => Some(Agent::Codex),
        "pi" => Some(Agent::Pi),
        "antigravity" | "agy" => Some(Agent::Antigravity),
        _ => None,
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
        .find(|name| agent_named(name).is_some())
        .unwrap_or_else(|| foreground.name.clone())
}

fn doing(terminal: &Terminal, program: &str) -> Doing {
    let label = |key: &str| terminal.labels.get(key).filter(|value| !value.is_empty());
    let named = label("speclink.change").or_else(|| label("speclink.discussion"));
    if let (Some(skill), Some(name)) = (label("speclink.skill"), named) {
        return Doing::Speclink { skill: skill.clone(), name: name.clone() };
    }
    let status = terminal.status.as_ref();
    let text = [
        status.and_then(|status| status.title.as_deref()),
        status.and_then(|status| status.msg.as_deref()),
        Some(terminal.title.as_str()),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .find(|text| !text.is_empty())
    .unwrap_or(program);
    Doing::Text { text: text.to_string() }
}

#[cfg(test)]
mod tests;
