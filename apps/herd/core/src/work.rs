//! 把看板上的工作交給 agent：開之前與送之前的檢查，以及要貼的標籤。

use std::path::Path;

use serde::{Deserialize, Serialize};
use speclink_core::util::git;

use crate::agents::AgentKind;
use crate::checks::{is_test, CHECK};
use crate::enable::skills_folder;
use crate::hc::CallError;
use crate::launch::Labels;
use crate::lead_skill;
use crate::link::{self, SendError};
use crate::projects::{copy_of, is_in, real};
use crate::rows::{self, Agent, Row, RowState, Step, TASK};
use crate::Herd;

/// 交給 agent 的工作：哪個變更或討論，與要做的技能或手動任務。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct StepWork {
    pub change: Option<String>,
    pub discussion: Option<String>,
    /// 不含前綴的名稱，例如 `apply`；接著做兩個時以 `+` 相連。沒有技能時，agent 原本的標籤不變。
    pub skill: Option<String>,
    /// 哪一項手動任務，寫法見 [`rows::Work::check`]。代測時 `change` 只用來取名：它不算在做那個變更。
    pub check: Option<String>,
    /// 統籌整個專案，不做某一個變更：標籤只有統籌用的技能，別的都不看。
    #[serde(default)]
    pub lead: bool,
}

/// 下一步沒有送出的原因。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WorkError {
    /// 它開始做別的事了。
    Busy,
    /// 它在等使用者回答，那句話會變成它的答案。
    Blocked,
    /// 專案裡沒有這種 agent 的 Speclink 技能。
    SkillMissing { agent: AgentKind },
    /// 附一行說明：介面字典的鍵，或核心的原文。
    Failed { reason: String },
}

impl From<String> for WorkError {
    fn from(reason: String) -> Self {
        WorkError::Failed { reason }
    }
}

impl From<SendError> for WorkError {
    fn from(error: SendError) -> Self {
        match error {
            SendError::Busy => WorkError::Busy,
            SendError::Blocked => WorkError::Blocked,
            SendError::Failed { reason } => WorkError::Failed { reason },
        }
    }
}

impl StepWork {
    /// 專案裡要有的技能。統籌者自己的不在專案裡，它派出去的工作才用專案的。
    fn skills(&self) -> impl Iterator<Item = &str> {
        let skill = if self.lead { Some("apply") } else { self.skill.as_deref() };
        skill.into_iter().flat_map(|skill| skill.split('+'))
    }

    fn is_test(&self) -> bool {
        is_test(self.check.as_deref())
    }

    /// 終端機的名稱；和變更無關時不取。
    pub(crate) fn terminal_name(&self) -> Option<String> {
        self.change.as_ref().filter(|_| !self.lead).map(|change| if self.is_test() { format!("test-{change}") } else { change.clone() })
    }

    /// 要貼的標籤：接著做兩個技能時寫第一個。空字串是清掉以前的，包括它替上一件工作寫的那一句。
    pub(crate) fn labels(&self) -> Labels {
        if self.lead {
            return labels_with("", "", "", Some(lead_skill::NAME.to_string()));
        }
        let (change, discussion) = match &self.change {
            Some(_) if self.is_test() => ("", ""),
            Some(change) => (change.as_str(), ""),
            None => ("", self.discussion.as_deref().unwrap_or_default()),
        };
        let check = self.check.as_deref().unwrap_or_default();
        labels_with(change, discussion, check, self.skills().next().map(|skill| format!("speclink-{skill}")))
    }
}

/// 沒有技能時，agent 原本的那個標籤不變。
fn labels_with(change: &str, discussion: &str, check: &str, skill: Option<String>) -> Labels {
    let all = [("speclink.change", change), ("speclink.discussion", discussion), (CHECK, check), (TASK, "")];
    let mut labels = Labels::from(all.map(|(key, value)| (key.to_string(), value.to_string())));
    labels.extend(skill.map(|skill| ("speclink.skill".to_string(), skill)));
    labels
}

/// 專案的主資料夾，或 git 登記在它底下的 worktree，而且還在。
pub(crate) fn can_work_in(project: &Path, folder: &Path) -> bool {
    let is_copy = || {
        let copies = git(project, &["worktree", "list", "--porcelain"]).unwrap_or_default();
        let mut paths = copies.lines().filter_map(|line| line.strip_prefix("worktree "));
        paths.any(|path| real(Path::new(path)) == real(folder))
    };
    folder.is_dir() && (folder == project || is_copy())
}

/// 這個資料夾裡有要做的技能。
pub(crate) fn has_skills(root: &Path, agent: AgentKind, work: &StepWork) -> bool {
    skills_folder(agent).is_some_and(|folder| {
        let file = |skill| root.join(folder).join(format!("speclink-{skill}")).join("SKILL.md");
        work.skills().all(|skill| file(skill).is_file())
    })
}

/// 在 `folder` 工作的 agent 讀得到要做的技能。`missing` 是專案裡沒有時的原因；專案裡有、它的 worktree 裡沒有時
/// （技能沒有提交進 git），要說的是另一件事。沒有要做技能時不檢查：有的 agent 不能有 Speclink 的技能。
pub(crate) fn check_skills<E: From<String>>(
    project: &Path,
    folder: &Path,
    agent: AgentKind,
    work: &StepWork,
    missing: E,
) -> Result<(), E> {
    if work.skills().next().is_none() || has_skills(&copy_of(project, folder), agent, work) {
        Ok(())
    } else if has_skills(project, agent, work) {
        Err("error.worktreeSkills".to_string().into())
    } else {
        Err(missing)
    }
}

impl Herd {
    /// 有統籌者正在做，不論它的專案在不在清單上。agent 結束而終端機還在時不算。
    pub fn is_leading(&self) -> bool {
        let leads = |terminal| matches!(rows::row(terminal).step, Some(Step::Skill { skill }) if skill == lead_skill::NAME);
        self.data().terminals.iter().any(leads)
    }

    /// 要做的變更或討論還在這個專案裡。
    pub(crate) fn check_work(&self, project: &Path, work: &StepWork) -> Result<(), String> {
        if work.lead {
            return Ok(());
        }
        if let Some(change) = &work.change {
            self.active_change(project, change)?;
        }
        if let Some(discussion) = &work.discussion {
            self.live_discussion(project, discussion)?;
        }
        Ok(())
    }

    /// 把下一步交給現有的 agent，送出後才換它的標籤：送不出去時，左欄不能說它在做一件沒有開始的事。
    /// `work` 是 `None` 時是使用者自己的技能，不必有 Speclink 的技能，標籤也不變。
    pub fn send_work(&self, project: &Path, address: &str, text: &str, work: Option<&StepWork>) -> Result<(), WorkError> {
        self.listed_folder(project)?;
        let gone = || "error.terminalGone".to_string();
        let away = || "work.away".to_string();
        if self.project_of(address).as_deref() != Some(project) {
            // 左欄已經把它列到別的地方：它還在執行時，不能說它已經結束。
            return Err(self.listed(address).map_or_else(gone, |_| away()).into());
        }
        if let Some(work) = work {
            self.check_work(project, work)?;
        }
        // 使用者按下之後，它可能已經在做別的事。
        let terminals = link::terminals(&self.0.target).map_err(CallError::message)?;
        let terminal = terminals.iter().find(|terminal| terminal.address == address).ok_or_else(gone)?;
        let Row { agent: Agent::Known(agent), state, folder, .. } = rows::row(terminal) else {
            return Err(gone().into());
        };
        // 也可能已經切到別的資料夾，左欄還沒看到：標籤上的變更在那裡是別的東西。
        let listed = self.data().listed.clone();
        if !is_in(&listed, project, Path::new(&folder)) {
            return Err(away().into());
        }
        if let Some(work) = work {
            check_skills(project, Path::new(&folder), agent, work, WorkError::SkillMissing { agent })?;
        }
        let only_if = match state {
            Some(RowState::Idle | RowState::Done) => state,
            Some(RowState::Blocked) => return Err(WorkError::Blocked),
            Some(RowState::Working) => return Err(WorkError::Busy),
            Some(RowState::Error) => return Err("work.stuck".to_string().into()),
            None => return Err("work.unclear".to_string().into()),
        };
        link::send(&self.0.target, address, text, only_if)?;
        if let Some(work) = work {
            if let Err(reason) = link::label(&self.0.target, address, &work.labels()) {
                eprintln!("speclink-herd: {address} 沒有換成新的標籤：{reason}");
            }
            self.forget_others(project, work, address);
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests;
