//! 關閉 agent 與終端機：什麼時候要先確認，以及會連帶結束哪些。

use serde::{Deserialize, Serialize};

use crate::agents::AgentKind;
use crate::hc::{CallError, Terminal};
use crate::launch::SPACE;
use crate::link;
use crate::rows::{self, Agent, Row, RowState};
use crate::Herd;

/// 要關閉的一個，以及使用者按下時看到的狀態。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Closing {
    pub address: String,
    pub seen_state: Option<RowState>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Closed {
    pub address: String,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum Outcome {
    /// `reopens` 是這個 agent 可以重新打開。
    Closed {
        reopens: bool,
    },
    /// 還沒關閉，要使用者再按一次。`children` 是會一起結束的終端機數量。
    NeedsConfirm { children: usize },
    /// 使用者看到的是做完或閒置，現在已經不是了，沒有關閉。
    Changed,
    /// 附一行說明：介面字典的鍵，或核心的原文。
    Failed { reason: String },
}

/// 結束這個終端機時，會連帶結束的終端機數量。
///
/// 在 Herdr 有自己位置的，與開的時候說好不跟著結束的，hc 會留著，它們開的也一起留著。
pub(crate) fn children(terminals: &[&Terminal], address: &str) -> usize {
    let mut ending = vec![address];
    let mut next = 0;
    while let Some(&parent) = ending.get(next) {
        next += 1;
        for child in terminals.iter().filter(|child| child.parent.as_deref() == Some(parent)) {
            let ends = child.die_with_parent && !child.labels.contains_key(SPACE);
            if ends && !ending.contains(&&*child.address) {
                ending.push(&child.address);
            }
        }
    }
    ending.len() - 1
}

const SHELLS: [&str; 10] = ["zsh", "bash", "sh", "ksh", "dash", "fish", "csh", "tcsh", "nu", "pwsh"];

fn settled(state: Option<RowState>) -> bool {
    matches!(state, Some(RowState::Done | RowState::Idle))
}

/// 關閉它會打斷正在進行的事。看不出來的，一律當成會。
fn busy(terminal: &Terminal) -> bool {
    let Row { agent, state, program, .. } = rows::row(terminal);
    let shell = SHELLS.contains(&&*program);
    match agent {
        Agent::Terminal => !shell,
        // agent 離開之後，它最後回報的狀態還在，終端機裡可能已經是別的程式。
        Agent::Known(kind) => !settled(state) || !(shell || AgentKind::named(&program) == Some(kind)),
        Agent::Other => !settled(state),
    }
}

impl Herd {
    /// 關閉這些終端機，逐一回報結果。`confirmed` 是使用者已經看過提醒、又按了一次。
    pub fn close(&self, terminals: &[Closing], confirmed: bool) -> Vec<Closed> {
        // 畫面上的狀態可能慢一步，所以重新讀一次。
        let now = link::terminals(&self.0.target).map_err(CallError::message);
        let close = |closing: &Closing| {
            let address = closing.address.clone();
            let outcome = match &now {
                Ok(now) => self.close_one(now, closing, confirmed),
                Err(reason) => Outcome::Failed { reason: reason.clone() },
            };
            Closed { address, outcome }
        };
        terminals.iter().map(close).collect()
    }

    fn close_one(&self, now: &[Terminal], closing: &Closing, confirmed: bool) -> Outcome {
        let address = &closing.address;
        let Some(terminal) = now.iter().find(|terminal| terminal.address == *address) else {
            return Outcome::Closed { reopens: false }; // 已經自己結束了
        };
        if !confirmed {
            if settled(closing.seen_state) && !settled(rows::row(terminal).state) {
                return Outcome::Changed;
            }
            let children = children(&now.iter().collect::<Vec<_>>(), address);
            if busy(terminal) || children > 0 {
                return Outcome::NeedsConfirm { children };
            }
        }
        if let Err(reason) = link::kill(&self.0.target, address) {
            return Outcome::Failed { reason };
        }
        // 程式已經結束，留下的只是 hc 的紀錄。
        if let Err(reason) = link::remove(&self.0.target, address) {
            eprintln!("speclink-herd: {address} 結束了，但沒有移除：{reason}");
        }
        Outcome::Closed { reopens: self.remember(terminal) }
    }
}

#[cfg(test)]
mod tests;
