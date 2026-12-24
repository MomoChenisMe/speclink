//! 重新打開剛關掉的 agent：原本的資料夾、原本的標籤，接回同一段對話。只記在記憶體裡，到 app 結束為止。

use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::agents::AgentKind;
use crate::hc::Terminal;
use crate::launch::{labels, resume_args, Labels, StartError, SESSION, SPACE};
use crate::projects::Project;
use crate::rows::{self, Agent, Row, RowState};
use crate::stream::Display;
use crate::Herd;

/// 重新打開時帶回的標籤。看過沒有、在 Herdr 的哪個分頁，都是原本那個終端機的事，不帶。
const KEPT: [&str; 4] = ["speclink.change", "speclink.discussion", "speclink.skill", SPACE];

/// 一個關掉之後還打得開的 agent。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Last {
    kind: AgentKind,
    folder: PathBuf,
    /// 執行檔之後的參數。
    args: Vec<String>,
    labels: Labels,
}

impl Last {
    /// 關掉的是哪一種 agent、怎麼接回。一般終端機、認不出來的，與沒有對話清單的 agent 是 `None`。
    pub(crate) fn of(terminal: &Terminal) -> Option<Last> {
        let Row { agent: Agent::Known(kind), state, .. } = rows::row(terminal) else { return None };
        let argv = terminal.foreground.as_ref().map_or(&[][..], |program| &program.argv);
        // 終端機裡的程式也能改標籤。不是編號的當成不知道，才不會變成下一次執行的參數。
        let session = terminal.labels.get(SESSION).map(String::as_str).filter(|id| Uuid::try_parse(id).is_ok());
        let unused = terminal.turn == 0 && state == Some(RowState::Idle);
        let args = resume_args(kind, session, argv, unused)?;
        let mut labels = labels(session, None);
        let kept = KEPT.iter().filter_map(|key| terminal.labels.get_key_value(*key));
        labels.extend(kept.map(|(key, value)| (key.clone(), value.clone())));
        Some(Last { kind, folder: PathBuf::from(terminal.folder()), args, labels })
    }
}

impl Herd {
    /// 記下剛關掉的這一個，回傳能不能重新打開。
    pub(crate) fn remember(&self, terminal: &Terminal) -> bool {
        let mut data = self.data();
        let holds = |project: &&Project| project.rows.iter().any(|row| row.address == terminal.address);
        let project = data.shown.iter().flat_map(|state| &state.projects).find(holds).map(|found| found.path.clone());
        let Some((project, last)) = project.zip(Last::of(terminal)) else { return false };
        data.last.insert(project, last);
        self.show_again(&mut data);
        true
    }

    /// 重新打開這個專案最後關掉的 agent，回傳新的編號。
    pub fn reopen(&self, project: &Path, display: &Display) -> Result<String, StartError> {
        let last = self.data().last.get(project).cloned();
        let nothing = || StartError::Failed { reason: "error.nothingToReopen".to_string() };
        let Last { kind, folder, args, mut labels } = last.clone().ok_or_else(nothing)?;
        if !folder.is_dir() {
            return Err(StartError::FolderMissing);
        }
        if let Some(space) = self.space_of(project) {
            labels.entry(SPACE.to_string()).or_insert(space);
        }
        let address = self.run_agent(kind, args, &folder, labels, display)?;
        let mut data = self.data();
        // 開的期間又關掉了另一個時，留著那一個。
        if data.last.get(project) == last.as_ref() {
            data.last.remove(project);
        }
        self.show_again(&mut data);
        Ok(address)
    }
}

#[cfg(all(test, unix))]
mod tests;
