//! 視窗以外的提醒：什麼時候通知使用者，與 Dock 圖示的數字。只算出結果，跳通知在 `apps/herd/src-tauri`。

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::link::ConnectionState;
use crate::rows::{Row, RowState};
use crate::settings::Notify;
use crate::State;

/// 一則要跳出的通知。
#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    /// 專案在左欄的名稱。
    pub project: String,
    pub row: Row,
}

/// 這一刻該不該打擾使用者。
#[derive(Debug, Clone, Copy)]
pub struct Now<'a> {
    /// 使用者正在看的終端機。
    pub watching: Option<&'a str>,
    pub notify: Notify,
    /// flockbell 正在執行，由它提醒。
    pub flockbell: bool,
}

/// 記得每個 agent 上一次的狀態，才看得出哪些剛開始等使用者、哪些剛做完。
#[derive(Debug, Default)]
pub struct Alerts {
    projects: HashSet<PathBuf>,
    /// 以編號區分，不分專案：移出裡層的專案後，agent 會改列在外層的專案底下。
    last: HashMap<String, Option<RowState>>,
}

impl Alerts {
    /// 換成新的狀態，回傳要跳出的通知，依左欄由上到下。不通知的也記下，之後不補發。
    pub fn next(&mut self, state: &State, now: Now) -> Vec<Alert> {
        // 斷線或還沒讀完檔案時，清單不完整：不能當成 agent 不見了，接回時才不會再說一次。
        if state.connection.state != ConnectionState::Connected || state.reading {
            return Vec::new();
        }
        let mut alerts = Vec::new();
        for project in state.projects.iter().filter(|project| self.projects.contains(&project.path)) {
            let changed = |row: &&Row| self.last.get(&row.address).copied().flatten() != row.state;
            let told = project.rows.iter().filter(changed).filter(|row| tells(row, now));
            alerts.extend(told.map(|row| Alert { project: project.name.clone(), row: row.clone() }));
        }
        self.projects = state.projects.iter().map(|project| project.path.clone()).collect();
        let rows = state.projects.iter().flat_map(|project| &project.rows);
        self.last = rows.map(|row| (row.address.clone(), row.state)).collect();
        alerts
    }
}

/// 這個 agent 變成現在的狀態時，要不要通知。
fn tells(row: &Row, now: Now) -> bool {
    let wanted = match row.state {
        Some(RowState::Blocked) => now.notify.waiting,
        Some(RowState::Done) => now.notify.done && !row.seen,
        Some(RowState::Error) => now.notify.done,
        Some(RowState::Working | RowState::Idle) | None => false,
    };
    wanted && !now.flockbell && now.watching != Some(&row.address)
}

/// Dock 圖示的數字：清單上的專案裡有幾個 agent 在等使用者。
pub fn waiting(state: &State, now: Now) -> usize {
    if state.connection.state != ConnectionState::Connected || !now.notify.waiting || now.flockbell {
        return 0;
    }
    let rows = state.projects.iter().flat_map(|project| &project.rows);
    rows.filter(|row| row.state == Some(RowState::Blocked)).count()
}

#[cfg(test)]
mod tests;
