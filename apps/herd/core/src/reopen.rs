//! 重新打開剛關掉的 agent：原本的資料夾、原本的標籤，接回同一段對話。只記在記憶體裡，到 app 結束為止。

use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::agents::AgentKind;
use crate::checks::{without, CHECK};
use crate::hc::Terminal;
use crate::launch::{labels, resume_args, Labels, StartError, SESSION, SPACE};
use crate::projects::Project;
use crate::rows::{self, Agent, Row, RowState, TASK};
use crate::stream::Display;
use crate::Herd;

/// 重新打開時帶回的標籤。看過沒有、在 Herdr 的哪個分頁，都是原本那個終端機的事，不帶。
const KEPT: [&str; 6] = ["speclink.change", "speclink.discussion", "speclink.skill", TASK, CHECK, SPACE];

/// 一個關掉之後還打得開的 agent。
#[derive(Debug, Clone)]
pub(crate) struct Last {
    /// 關掉的是哪一個終端機，用來認出是不是同一筆：標籤可能在重新打開的途中改變。
    address: String,
    kind: AgentKind,
    folder: PathBuf,
    /// 執行檔之後的參數。
    args: Vec<String>,
    labels: Labels,
    /// 重新打開後的編號。它出現在清單上之後，這一筆才算用掉：還沒出現就結束的還可以再試一次。
    pub(crate) reopened: Option<String>,
}

impl Last {
    /// 關掉的是哪一種 agent、怎麼接回。一般終端機、認不出來的，與沒有對話清單的 agent 是 `None`。
    pub(crate) fn of(project: &Path, terminal: &Terminal) -> Option<Last> {
        let Row { agent: Agent::Known(kind), state, .. } = rows::row(terminal) else { return None };
        // 終端機裡的程式也能改標籤。不是編號的當成不知道，才不會變成下一次執行的參數。
        let session = terminal.labels.get(SESSION).map(String::as_str).filter(|id| Uuid::try_parse(id).is_ok());
        let spoken = match (terminal.turn, state) {
            (0, Some(RowState::Idle)) => Some(false),
            // 停在「信任這個資料夾？」也是在等使用者，那時還沒有對話。
            (0, None | Some(RowState::Blocked)) => None,
            _ => Some(true),
        };
        let args = resume_args(kind, session, terminal.command(), spoken)?;
        // 開的是清單時，使用者選的可能是別段對話，不帶著舊的編號。
        let session = session.filter(|id| args.iter().any(|arg| arg == id));
        let mut labels = labels(project, session, None);
        let kept = KEPT.iter().filter_map(|key| terminal.labels.get_key_value(*key));
        labels.extend(kept.map(|(key, value)| (key.clone(), value.clone())));
        let address = terminal.address.clone();
        Some(Last { address, kind, folder: PathBuf::from(terminal.folder()), args, labels, reopened: None })
    }

    /// 關掉之後，它在處理的那一項手動任務有了結果，或交給了別的 agent。
    pub(crate) fn forget_check(&mut self, item: &str) {
        match without(item, &self.labels) {
            Some("") => drop(self.labels.remove(CHECK)),
            Some(left) => drop(self.labels.insert(CHECK.to_string(), left.to_string())),
            None => {}
        }
    }
}

impl Herd {
    /// 左欄把這個終端機列在哪個專案底下。
    pub(crate) fn project_of(&self, address: &str) -> Option<PathBuf> {
        let holds = |project: &&Project| project.rows.iter().any(|row| row.address == address);
        self.data().shown.iter().flat_map(|state| &state.projects).find(holds).map(|found| found.path.clone())
    }

    /// 記下這個專案剛關掉的，回傳能不能重新打開。不能的不記，更早關掉的那一個還留著。
    pub(crate) fn remember(&self, project: PathBuf, terminal: &Terminal) -> bool {
        let Some(last) = Last::of(&project, terminal) else { return false };
        let mut data = self.data();
        data.last.insert(project, last);
        self.show_again(&mut data);
        true
    }

    /// 重新打開這個專案最後關掉的 agent，回傳新的編號。
    pub fn reopen(&self, project: &Path, display: &Display) -> Result<String, StartError> {
        let last = self.data().last.get(project).cloned();
        let nothing = || StartError::Failed { reason: "error.nothingToReopen".to_string() };
        let Last { address: closed, kind, folder, args, mut labels, .. } = last.ok_or_else(nothing)?;
        if !folder.is_dir() {
            return Err(StartError::FolderMissing);
        }
        if let Some(space) = self.space_of(project) {
            labels.entry(SPACE.to_string()).or_insert(space);
        }
        let address = self.run_agent(kind, args, &folder, labels, display)?;
        let mut data = self.data();
        // 開的期間又關掉了另一個時，不動那一個。
        if let Some(now) = data.last.get_mut(project).filter(|now| now.address == closed) {
            now.reopened = Some(address.clone());
        }
        data.forget_reopened();
        self.show_again(&mut data);
        Ok(address)
    }
}

#[cfg(all(test, unix))]
mod tests;
