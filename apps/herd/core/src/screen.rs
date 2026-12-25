//! 畫面的最後幾行：略過 Claude Code 與 Codex 自己的輸入框，才看得到它們寫了什麼。

use crate::agents::AgentKind;

/// 最後幾行的行數。
const LAST_LINES: usize = 6;

/// 畫面最後幾行有文字的。`agent` 是停在輸入框的 agent；一般終端機與在等使用者的是 `None`。
pub(crate) fn last_lines(text: &str, agent: Option<AgentKind>) -> Vec<String> {
    let mut lines: Vec<&str> = text.lines().collect();
    if let Some(top) = agent.and_then(|agent| input_box(&lines, agent)) {
        lines.truncate(top);
    }
    // 空白與只有框線的不算。
    let drawn = |c: char| c.is_whitespace() || ('\u{2500}'..='\u{259f}').contains(&c);
    let with_text = lines.iter().rev().filter(|line| !line.chars().all(drawn));
    let mut last: Vec<String> = with_text.take(LAST_LINES).map(|line| line.trim_end().to_string()).collect();
    last.reverse();
    last
}

/// 輸入框從第幾行開始。認不出來時是 `None`，寧可多顯示也不砍掉 agent 寫的內容。
fn input_box(lines: &[&str], agent: AgentKind) -> Option<usize> {
    match agent {
        // 夾在最後兩條從最左邊開始的長線之間；`!` 是要執行指令時的樣子。
        AgentKind::Claude => {
            let line_above = |end: usize| lines[..end].iter().rposition(|line| line.starts_with("──────────"));
            let top = line_above(line_above(lines.len())?)?;
            lines[top + 1].starts_with(['❯', '!']).then_some(top)
        }
        // 沒有框線：最後一個在最左邊的 `›`，下面只剩縮排的頁尾。使用者說過的話也以它開頭，但後面還有回答。
        AgentKind::Codex => {
            let top = lines.iter().rposition(|line| line.starts_with('›'))?;
            let is_last = lines[top + 1..].iter().all(|line| line.is_empty() || line.starts_with(' '));
            (is_last && !is_choice(lines[top])).then_some(top)
        }
        AgentKind::Pi | AgentKind::Antigravity => None,
    }
}

/// Codex 問問題時選到的那一項，例如 `› 1. Yes, proceed (y)`。
fn is_choice(line: &str) -> bool {
    let number = line.trim_start_matches(['›', ' ']).split_once(". ").map(|(number, _)| number);
    number.is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
