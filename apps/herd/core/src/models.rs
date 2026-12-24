//! 開 agent 時用的模型與思考程度：使用者選了什麼，以及有哪些可以選。

use std::io::{Read, Seek};
use std::process::{self, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::agents::AgentKind;
use crate::launch::{efforts, AgentList, Command, Shell};
use crate::programs::{apart, give_up};
use crate::Herd;

/// 一種 agent 可以選的模型。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelList {
    /// 取不到清單時是 null。
    pub models: Option<Vec<Model>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Model {
    /// 交給 agent 的名稱。
    pub id: String,
    /// 顯示的名稱。
    pub name: String,
    /// 這個模型支援的思考程度；清單沒有寫時沒有這一項，那種 agent 接受的都可以選。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub efforts: Option<Vec<String>>,
}

impl Model {
    fn new(id: &str, name: &str) -> Self {
        Model { id: id.to_string(), name: name.to_string(), efforts: None }
    }
}

/// 使用者替一種 agent 選的。沒有的那一項，照 agent 自己的預設。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelChoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

impl ModelChoice {
    /// 只留可以變成參數的。設定檔可能是較新的版本寫的，或被手改過；終端機裡的程式也改得到自己的指令。
    pub(crate) fn usable(&self, kind: AgentKind) -> ModelChoice {
        ModelChoice {
            model: self.model.clone().filter(|name| is_name(name)),
            effort: self.effort.clone().filter(|effort| efforts(kind).contains(&&**effort)),
        }
    }
}

/// 等 agent 列出模型最多等多久。
const PATIENCE: Duration = Duration::from_secs(5);

/// 列出的模型最多讀多少；Codex 的約 880 KB。
const MAX_SIZE: u64 = 16 << 20;

/// 模型名稱最多幾個字。
const LONGEST: usize = 200;

/// 可以當成模型名稱的字。它會變成 agent 的參數，以 `-` 開頭的會被當成別的參數。
fn is_name(name: &str) -> bool {
    let odd = |c: char| c.is_whitespace() || c.is_control();
    !name.is_empty() && !name.starts_with('-') && !name.contains(odd) && name.chars().count() <= LONGEST
}

/// Claude Code 沒有列出模型的指令，這些是它公開的別名。
const ALIASES: [&str; 4] = ["fable", "opus", "sonnet", "haiku"];

/// 這種 agent 有哪些模型。問不到，或回答一行都看不懂時是 `None`。
fn ask(kind: AgentKind, shell: &Shell, timeout: Duration) -> Option<Vec<Model>> {
    // 2026-12-25 查證。
    let (args, read): (&[&str], fn(&str) -> Vec<Model>) = match kind {
        AgentKind::Claude => return Some(ALIASES.map(|name| Model::new(name, name)).into()),
        AgentKind::Codex => (&["debug", "models"], codex),
        AgentKind::Pi => (&["--list-models"], pi),
        AgentKind::Antigravity => (&["models"], antigravity),
    };
    let command = shell.agent(kind, args.iter().map(|arg| arg.to_string()).collect());
    let mut models = read(&output(&command, timeout)?);
    models.retain(|model| is_name(&model.id));
    for efforts in models.iter_mut().filter_map(|model| model.efforts.as_mut()) {
        efforts.retain(|effort| self::efforts(kind).contains(&&**effort));
    }
    Some(models).filter(|models| !models.is_empty())
}

/// 執行一次，讀出它印的內容；逾時或不能執行時是 `None`。
fn output(command: &Command, timeout: Duration) -> Option<String> {
    let (program, args) = command.argv.split_first()?;
    // 寫到檔案，不等輸出結束：shell 設定檔開的背景程式會一直佔著它。
    let mut said = tempfile::tempfile().ok()?;
    let mut process = process::Command::new(program);
    process.args(args).envs(&command.env).stdin(Stdio::null()).stdout(said.try_clone().ok()?).stderr(Stdio::null());
    let mut child = apart(&mut process).spawn().ok()?;
    let began = Instant::now();
    while child.try_wait().ok()?.is_none() {
        if began.elapsed() > timeout {
            give_up(&mut child);
            thread::spawn(move || child.wait());
            return None;
        }
        thread::sleep(Duration::from_millis(20));
    }
    said.rewind().ok()?;
    let mut bytes = Vec::new();
    said.take(MAX_SIZE).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// `codex debug models` 的 JSON。
fn codex(said: &str) -> Vec<Model> {
    #[derive(Deserialize)]
    struct Catalog {
        models: Vec<Value>,
    }
    #[derive(Deserialize)]
    struct Entry {
        slug: String,
        display_name: Option<String>,
        visibility: Option<String>,
        supported_reasoning_levels: Option<Vec<Level>>,
    }
    #[derive(Deserialize)]
    struct Level {
        effort: String,
    }
    // shell 的設定檔可能先印了別的。
    let starts = said.match_indices('{').filter(|(at, _)| *at == 0 || said[..*at].ends_with('\n'));
    let catalog = |at: usize| serde_json::Deserializer::from_str(&said[at..]).into_iter::<Catalog>().next()?.ok();
    let models = starts.map(|(at, _)| at).find_map(catalog).map(|found| found.models).unwrap_or_default();
    let entries = models.into_iter().filter_map(|entry| serde_json::from_value::<Entry>(entry).ok());
    // 標成 `hide` 的，Codex 自己的選單也不列。
    let listed = entries.filter(|entry| entry.visibility.as_deref() != Some("hide"));
    let model = |entry: Entry| Model {
        name: entry.display_name.unwrap_or_else(|| entry.slug.clone()),
        id: entry.slug,
        efforts: entry.supported_reasoning_levels.map(|all| all.into_iter().map(|level| level.effort).collect()),
    };
    listed.map(model).collect()
}

/// `pi --list-models` 的表：provider、model、context、max-out、thinking、images。
fn pi(said: &str) -> Vec<Model> {
    let model = |line: &str| {
        let [provider, model, _, _, thinking @ ("yes" | "no"), "yes" | "no"] =
            line.split_whitespace().collect::<Vec<_>>()[..]
        else {
            return None;
        };
        let name = format!("{provider}/{model}");
        // 不會思考的模型沒有思考程度可以選。
        Some(Model { efforts: (thinking == "no").then(Vec::new), ..Model::new(&name, &name) })
    };
    said.lines().filter_map(model).collect()
}

/// `agy models`：每行是代號、Tab、名稱。
fn antigravity(said: &str) -> Vec<Model> {
    said.lines().filter_map(|line| line.split_once('\t')).map(|(id, name)| Model::new(id, name)).collect()
}

impl Herd {
    /// 這種 agent 可以選的模型。會執行它，可能要等上幾秒。
    pub fn models(&self, kind: AgentKind) -> ModelList {
        let agents = self.0.agents.find(false);
        ModelList { models: ask(kind, &self.shell(&agents), PATIENCE) }
    }

    /// `null` 是照 agent 的預設。
    pub fn set_agent_model(
        &self,
        kind: AgentKind,
        model: Option<&str>,
        effort: Option<&str>,
    ) -> Result<AgentList, String> {
        self.choose(|choices, _| choices.choose_model(kind, model, effort))
    }
}

#[cfg(test)]
mod tests;
