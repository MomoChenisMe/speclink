//! 專案有沒有 Speclink，以及替還沒有的專案啟用。啟用只呼叫引擎，和 `speclink init` 寫出相同的檔案。

use std::path::Path;

use serde::Serialize;
use speclink_core::init::{adopt, init, parse_tool_names};
use speclink_core::migrate::needs_import;
use speclink_core::workspace::{is_project_root, ModeResolution, StoreMode, Workspace, DEFAULT_SPEC_DIR};

use crate::agents::AgentKind;
use crate::programs::find_program;
use crate::Herd;

/// 專案頁要知道的事。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Speclink {
    #[serde(flatten)]
    pub state: SpeclinkState,
    /// 使用者選過「先不用」。
    pub later: bool,
    /// 能安裝技能的 agent，與技能會放在專案的哪裡。
    pub tools: Vec<Tool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub id: AgentKind,
    pub folder: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SpeclinkState {
    Ready,
    None,
    /// 有規格資料夾，還沒有設定檔。`renames` 是啟用時會先把 `openspec/` 改名成 `speclink/`。
    NeedsAdopt { renames: bool },
    /// 規格在團隊的伺服器上。
    Remote,
    /// 設定檔讀不懂，附引擎的說明。
    Broken { reason: String },
}

/// 只看這個資料夾本身，上層資料夾的 Speclink 不算。不寫入任何東西。
pub(crate) fn state(project: &Path) -> SpeclinkState {
    // 先看它是不是專案的根：引擎會往上層找，找到的可能是別人的。
    if !is_project_root(project) {
        return SpeclinkState::None;
    }
    let found = Workspace::discover(project).map_err(|error| error.to_string());
    let mode = found.and_then(|found| match found {
        Some(workspace) => workspace.resolve_mode_with(None).map(Some).map_err(|error| error.to_string()),
        None => Ok(None),
    });
    match mode {
        Err(reason) => SpeclinkState::Broken { reason },
        Ok(None) => SpeclinkState::None,
        Ok(Some(ModeResolution { mode: StoreMode::Remote(_), .. })) => SpeclinkState::Remote,
        // 舊版的伺服器設定檔由 `speclink update` 遷移，不當成還沒啟用。
        Ok(Some(found)) if found.leftover_remote_file || project.join(".speclink.yaml").is_file() => SpeclinkState::Ready,
        Ok(Some(_)) => SpeclinkState::NeedsAdopt { renames: needs_import(project) },
    }
}

/// 建立規格資料夾、設定檔與這些 agent 的技能。
fn enable(project: &Path, tools: &[String]) -> Result<(), String> {
    let tools = parse_tool_names(tools).map_err(|error| error.to_string())?;
    let done = match state(project) {
        SpeclinkState::None => init(project, &tools, false, DEFAULT_SPEC_DIR).map(|_| ()),
        SpeclinkState::NeedsAdopt { .. } => adopt(project, &tools).map(|_| ()),
        SpeclinkState::Ready | SpeclinkState::Remote => return Err("error.alreadyEnabled".to_string()),
        SpeclinkState::Broken { reason } => return Err(reason),
    };
    done.map_err(|error| error.to_string())
}

/// 這種 agent 的技能在專案的哪個資料夾；不能安裝技能的是 `None`。
pub(crate) fn skills_folder(kind: AgentKind) -> Option<&'static str> {
    Some(parse_tool_names(&[kind.id()]).ok()?.first()?.skills_dir())
}

/// 能安裝技能的 agent：引擎認得名稱的那幾種。
pub(crate) fn tools() -> Vec<Tool> {
    let tool = |id: AgentKind| Some(Tool { id, folder: skills_folder(id)? });
    AgentKind::ALL.into_iter().filter_map(tool).collect()
}

impl Herd {
    pub fn speclink(&self, project: &Path) -> Result<Speclink, String> {
        self.listed_folder(project)?;
        let later = self.0.list.lock().unwrap().later(project);
        Ok(Speclink { state: state(project), later, tools: tools() })
    }

    /// 找得到 `speclink` 指令；技能會執行它。第一次與 `recheck` 時要問使用者的登入 shell，可能要等好幾秒；
    /// 剛裝好的指令要 `recheck` 才找得到。
    pub fn has_speclink(&self, recheck: bool) -> bool {
        find_program(&self.0.agents.find(recheck).path, "speclink").is_some()
    }

    pub fn enable_speclink(&self, project: &Path, tools: &[String]) -> Result<(), String> {
        self.listed_folder(project)?;
        if !self.has_speclink(false) {
            return Err("error.speclinkMissing".to_string());
        }
        enable(project, tools)
    }

    /// 使用者選了「先不用」：之後專案頁先停在 agent。
    pub fn speclink_later(&self, project: &Path) -> Result<(), String> {
        self.0.list.lock().unwrap().put_off(project)
    }
}

#[cfg(test)]
mod tests;
