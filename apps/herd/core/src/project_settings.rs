//! 專案設定的六頁。讀寫都由 speclink-desktop-core 做，和 Speclink Desktop 改的是同一份檔案；
//! 這裡只確認專案在清單上、規格在本機。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use speclink_core::workspace::Workspace;
use speclink_desktop_core::settings::{
    self, ContentEdit, ContextEdit, ReviewConfig, SettingsSnapshot, SubagentModelConfig,
};

pub use speclink_desktop_core::settings::{SchemaEntry, WorkflowPolicyFields};

use crate::agents::AgentKind;
use crate::enable::{state, tools, SpeclinkState};
use crate::Herd;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSettings {
    #[serde(flatten)]
    settings: SettingsSnapshot,
    /// 在這個專案裡有「更新設定」技能的 agent。
    config_agents: Vec<AgentKind>,
}

/// 要存的卡片。沒有帶的那幾塊不動；名稱寫錯時整個拒絕，不會看起來存好了卻什麼都沒寫。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Content {
    /// 只有空白時移除。
    context: Option<String>,
    /// 依序是每一種文件的規則，整份換掉。
    rules: Option<Vec<(String, Vec<String>)>>,
    review: Option<ReviewConfig>,
    subagent_model: Option<SubagentModelConfig>,
}

impl Herd {
    pub fn project_settings(&self, project: &Path) -> Result<ProjectSettings, String> {
        if let Err(reason) = self.local_specs(project) {
            // `.speclink.yaml` 有語法錯誤時照樣給：原因在內容裡，其他幾頁仍然看得到。
            let unreadable = matches!(state(project), SpeclinkState::Broken { .. }) && Workspace::discover(project).is_err();
            if !unreadable || self.listed_folder(project).is_err() {
                return Err(reason);
            }
        }
        let has_skill = |folder: &str| project.join(folder).join("speclink-config/SKILL.md").is_file();
        Ok(ProjectSettings {
            settings: settings::read_settings_at(project)?,
            config_agents: tools().into_iter().filter(|tool| has_skill(tool.folder)).map(|tool| tool.id).collect(),
        })
    }

    pub fn schemas(&self, project: &Path) -> Result<Vec<SchemaEntry>, String> {
        self.local_specs(project)?;
        settings::read_schemas_at(project)
    }

    pub fn write_workflow_fields(&self, project: &Path, fields: &WorkflowPolicyFields) -> Result<(), String> {
        self.local_specs(project)?;
        settings::write_workflow_fields_at(project, fields)
    }

    pub fn write_workflow_content(&self, project: &Path, content: &Content) -> Result<(), String> {
        self.local_specs(project)?;
        let edit = ContentEdit {
            context: content.context.clone().map_or(ContextEdit::Keep, ContextEdit::Set),
            rules: content.rules.as_deref(),
            review: content.review.as_ref(),
            subagent_model: content.subagent_model.as_ref(),
        };
        settings::write_workflow_content_at(project, &edit)
    }

    /// 換掉使用的 agent，並安裝它們的技能。
    pub fn write_tools(&self, project: &Path, tools: &[String]) -> Result<(), String> {
        self.local_specs(project)?;
        settings::write_tools_at(project, tools)
    }

    pub fn write_schema(&self, project: &Path, name: &str) -> Result<(), String> {
        self.local_specs(project)?;
        settings::write_workflow_schema_at(project, name)
    }

    /// 複製成專案自己的產出流程，回傳新的名稱。
    pub fn fork_schema(&self, project: &Path, source: &str) -> Result<String, String> {
        self.local_specs(project)?;
        settings::fork_schema_at(project, source)
    }

    pub fn create_schema(&self, project: &Path, name: &str) -> Result<(), String> {
        self.local_specs(project)?;
        settings::init_schema_at(project, name)
    }

    pub fn delete_schema(&self, project: &Path, name: &str) -> Result<(), String> {
        self.local_specs(project)?;
        settings::delete_schema_at(project, name)
    }

    /// 可以在 Finder 顯示的產出流程資料夾：只有 [`Herd::schemas`] 回傳的那些。
    pub fn schema_folder(&self, project: &Path, folder: &Path) -> Result<PathBuf, String> {
        let known = self.schemas(project)?.into_iter().filter_map(|schema| schema.path).any(|path| Path::new(&path) == folder);
        if known { Ok(folder.to_path_buf()) } else { Err("error.notFolder".to_string()) }
    }
}

#[cfg(all(test, unix))]
mod tests;
