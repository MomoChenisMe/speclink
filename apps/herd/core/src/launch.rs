//! 開 agent 與終端機：各種 agent 的差異、套上使用者的 shell，以及貼在終端機上的標籤。

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::thread;

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::agents::{AgentKind, Agents};
use crate::hc::{CallError, Terminal};
use crate::link;
use crate::models::ModelChoice;
use crate::programs::find_program;
use crate::settings::{AgentChoices, CustomAgent};
use crate::stream::Display;
use crate::work::{can_work_in, check_skills, StepWork};
use crate::Herd;

pub(crate) type Labels = BTreeMap<String, String>;

/// 標籤：對話的編號，之後才接得回同一段。
pub(crate) const SESSION: &str = "speclink-herd.session";
/// 標籤：Herdr 的空間。Herdr 只顯示帶著它的外來終端機。
pub(crate) const SPACE: &str = "herdr.space";
/// 標籤：flockbell 用它分類，與點下去時要打開的網址。
pub(crate) const SOURCE: &str = "flockbell.source";
pub(crate) const OPEN: &str = "flockbell.open";
/// 由 Speclink Herd 顯示的，來源寫這個。
pub(crate) const SOURCE_NAME: &str = "speclink-herd";
/// 標籤：屬於哪個專案，寫專案在清單上的路徑（見 [`project_label`]）。資料夾不在清單上的專案裡時靠它歸屬。
pub(crate) const PROJECT: &str = "speclink-herd.project";

/// 指到 agent 的網址，後面接編號。
const ADDRESS: &str = "speclink-herd://agent/";
/// 編號在 `t` 之後最多幾個字。
const LONGEST: usize = 15;

/// [`PROJECT`] 標籤的值：專案在清單上的路徑。寫的與讀回來比對的都用這一個，兩邊才逐字相同。
pub(crate) fn project_label(project: &Path) -> String {
    project.to_string_lossy().into_owned()
}

/// 能回到這個 agent 的網址。
pub fn url_of(agent: &str) -> String {
    format!("{ADDRESS}{agent}")
}

/// 網址要切換到哪個 agent；不是這種網址時是 `None`。任何網頁都能打開網址，所以只接受 `t` 加英數字。
fn agent_at(url: &str) -> Option<&str> {
    let agent = url.strip_prefix(ADDRESS)?;
    let number = agent.strip_prefix('t')?;
    let known = (1..=LONGEST).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_alphanumeric());
    known.then_some(agent)
}

/// 一種 agent 和別種不同的地方。
struct Differences {
    /// 安裝說明。
    install: &'static str,
    /// 每次都要帶的參數。
    always: &'static [&'static str],
    /// 開的時候指定對話編號的參數。
    session: Option<&'static str>,
    /// 接回指定對話的參數，後面接編號。
    resume: Option<&'static str>,
    /// 打開它自己的對話清單的參數。
    list: Option<&'static str>,
    /// 寫在第一個指令前面的參數。
    prompt: Option<&'static str>,
    /// 技能的前綴，後面接技能的名稱。
    skills: Option<&'static str>,
    /// 選模型的參數，後面接模型的名稱。
    model: &'static str,
    effort: Effort,
}

/// 選思考程度的參數。
struct Effort {
    option: &'static str,
    /// 沒有專用的參數時，是寫在值前面的設定名稱。
    setting: Option<&'static str>,
    /// 接受的值，由低到高。
    values: &'static [&'static str],
}

/// 只有這裡知道各家的差異（2026-12-25 以各自的 `--help` 查證；Codex 的思考程度取自它回報的模型清單）。
fn differences(kind: AgentKind) -> Differences {
    let effort = |option, values| Effort { option, setting: None, values };
    let from = |install, effort| Differences {
        install,
        always: &[],
        session: None,
        resume: None,
        list: None,
        prompt: None,
        skills: None,
        model: "--model",
        effort,
    };
    match kind {
        AgentKind::Claude => Differences {
            session: Some("--session-id"),
            resume: Some("--resume"),
            list: Some("--resume"),
            skills: Some("/speclink-"),
            ..from("https://code.claude.com/docs/en/setup", effort("--effort", &["low", "medium", "high", "xhigh", "max"]))
        },
        // 少了 `--no-daemon`，它的指令會在 hc 之外執行。
        AgentKind::Codex => Differences {
            always: &["--no-daemon"],
            list: Some("resume"),
            skills: Some("$speclink-"),
            model: "-m",
            ..from(
                "https://developers.openai.com/codex/cli",
                Effort {
                    option: "-c",
                    setting: Some("model_reasoning_effort"),
                    values: &["low", "medium", "high", "xhigh", "max", "ultra", "persistent"],
                },
            )
        },
        AgentKind::Pi => Differences {
            session: Some("--session-id"),
            resume: Some("--session-id"),
            list: Some("--resume"),
            skills: Some("/skill:speclink-"),
            ..from(
                "https://pi.dev/docs/latest/quickstart",
                effort("--thinking", &["off", "minimal", "low", "medium", "high", "xhigh", "max"]),
            )
        },
        AgentKind::Antigravity => Differences {
            prompt: Some("--prompt-interactive"),
            ..from(
                "https://antigravity.google/docs/cli",
                effort("--effort", &["none", "low", "medium", "high", "xhigh", "max"]),
            )
        },
    }
}

/// 這種 agent 接受的思考程度。
pub(crate) fn efforts(kind: AgentKind) -> &'static [&'static str] {
    differences(kind).effort.values
}

/// 交給 hc 執行的程式，以及要另外帶的環境變數。
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Command {
    pub(crate) argv: Vec<String>,
    pub(crate) env: BTreeMap<String, String>,
}

/// 使用者在終端機裡的環境：登入 shell，以及它查到的 `PATH`。hc 的環境可能是登入時留下的，
/// 沒有使用者在 shell 設定檔裡加的變數。
pub(crate) struct Shell<'a> {
    pub(crate) program: &'a Path,
    pub(crate) path: &'a [PathBuf],
}

impl Shell<'_> {
    /// 接在 `-lic` 後面、讓 shell 換成後面那個程式的寫法。`exec` 讓 agent 取代 shell：agent 結束時
    /// 終端機也結束，不會留下空的 shell。csh 與 tcsh 的 `-l` 不能和別的參數一起用，其他的 shell 不知道
    /// 接受什麼，這些是 `None`：不經過它，只帶它查到的 `PATH`。
    fn exec(&self) -> Option<&'static [&'static str]> {
        match &*self.program.file_name()?.to_string_lossy() {
            "zsh" | "bash" | "sh" | "ksh" => Some(&["exec \"$@\"", "speclink-herd"]),
            "fish" => Some(&["exec $argv"]),
            _ => None,
        }
    }

    /// 參數各自分開交給 shell，不組成一行字，裡面的引號與換行才不會被解讀。
    fn agent(&self, kind: AgentKind, args: Vec<String>) -> Command {
        let program = kind.program();
        if let Some(exec) = self.exec() {
            let mut command = self.with(&[&["-lic"], exec, &[program]].concat());
            command.argv.extend(args);
            return command;
        }
        let found = find_program(self.path, program);
        let program = found.map_or(program.to_string(), |found| found.to_string_lossy().into_owned());
        self.without([program].into_iter().chain(args).collect())
    }

    /// 執行 agent、讀它印的內容。shell 的設定檔可能印了沒有換行的字，先換行，第一行才不會接在它後面。
    pub(crate) fn ask(&self, kind: AgentKind, args: &[&str]) -> Command {
        const NEW_LINE_FIRST: [&str; 3] = ["/bin/sh", "-c", "echo; exec \"$0\" \"$@\""];
        match self.exec() {
            Some(exec) => self.with(&[&["-lic"], exec, &NEW_LINE_FIRST, &[kind.program()], args].concat()),
            None => self.agent(kind, args.iter().map(|arg| arg.to_string()).collect()), // 沒有執行設定檔
        }
    }

    /// 使用者自己寫的一行指令。
    fn line(&self, line: &str) -> Command {
        match self.exec() {
            Some(_) => self.with(&["-lic", line]),
            None => self.without(["/bin/sh", "-c", line].map(str::to_string).into()),
        }
    }

    fn terminal(&self) -> Command {
        self.with(&["-l"])
    }

    fn with(&self, args: &[&str]) -> Command {
        let argv = [&*self.program.to_string_lossy()].iter().chain(args).map(|part| part.to_string()).collect();
        Command { argv, ..Command::default() }
    }

    fn without(&self, argv: Vec<String>) -> Command {
        let path = std::env::join_paths(self.path).ok();
        let env = path.map(|path| ("PATH".to_string(), path.to_string_lossy().into_owned())).into_iter().collect();
        Command { argv, env }
    }
}

/// 選過的模型與思考程度變成參數；沒選的那一項不帶。
fn model_args(kind: AgentKind, choice: &ModelChoice) -> Vec<String> {
    let Differences { model: option, effort, .. } = differences(kind);
    let choice = choice.usable(kind);
    let model = choice.model.map(|name| [option.to_string(), name]);
    let level = choice.effort.map(|level| match effort.setting {
        Some(setting) => format!("{setting}=\"{level}\""),
        None => level,
    });
    let level = level.map(|level| [effort.option.to_string(), level]);
    model.into_iter().chain(level).flatten().collect()
}

/// 從執行過的指令找回模型與思考程度。寫了好幾次的，以最後一個為準。
fn model_in(kind: AgentKind, argv: &[String]) -> ModelChoice {
    let known = differences(kind);
    // `--model=opus` 和 `--model opus` 相同。
    let parts: Vec<&str> = argv
        .iter()
        .flat_map(|part| match part.split_once('=').filter(|_| part.starts_with("--")) {
            Some((option, value)) => vec![option, value],
            None => vec![part.as_str()],
        })
        .collect();
    let level = |pair: &[&str]| match known.effort.setting {
        // `-c` 的全寫是 `--config`；引號可能已經被 shell 拿掉。
        Some(setting) if [known.effort.option, "--config"].contains(&pair[0]) => {
            Some(pair[1].strip_prefix(setting)?.strip_prefix('=')?.trim_matches('"').to_string())
        }
        None if pair[0] == known.effort.option => Some(pair[1].to_string()),
        _ => None,
    };
    let model = |pair: &[&str]| [known.model, "--model"].contains(&pair[0]).then(|| pair[1].to_string());
    ModelChoice { model: parts.windows(2).filter_map(model).last(), effort: parts.windows(2).filter_map(level).last() }
}

/// 開新的一段對話。
fn start_args(kind: AgentKind, session: &str, choice: &ModelChoice, prompt: Option<&str>) -> Vec<String> {
    let known = differences(kind);
    let named = known.session.map(|option| [option, session]);
    let first = prompt.into_iter().flat_map(|prompt| known.prompt.into_iter().chain([prompt]));
    let fixed = named.into_iter().flatten().chain(known.always.iter().copied()).map(str::to_string);
    fixed.chain(model_args(kind, choice)).chain(first.map(str::to_string)).collect()
}

/// 接回之前的對話；不知道編號，或看不出那段對話在不在時，打開 agent 自己的清單。沒有清單的 agent 是 `None`。
/// `argv` 是它執行過的指令，模型與思考程度取自那裡。`spoken` 是說過話了沒有，看不出來時是 `None`。
pub(crate) fn resume_args(
    kind: AgentKind,
    session: Option<&str>,
    argv: &[String],
    spoken: Option<bool>,
) -> Option<Vec<String>> {
    let known = differences(kind);
    let choice = model_in(kind, argv);
    let ran = |option: Option<&str>| option.is_some_and(|option| argv.iter().any(|part| part == option));
    // 說過話才會留下對話。接回來的本來就有；Pi 用同一個參數開與接回，不存在時就建立。
    let exists = if ran(known.resume) { Some(true) } else { spoken };
    let args = match (session, exists) {
        // 接不回不存在的對話：用同一個編號重新開。
        (Some(session), Some(false)) if ran(known.session) => return Some(start_args(kind, session, &choice, None)),
        (Some(session), Some(true)) => known.resume.map(|option| vec![option, session]),
        _ => None,
    };
    let args = args.or_else(|| known.list.map(|list| vec![list]))?;
    let args = args.into_iter().chain(known.always.iter().copied()).map(str::to_string);
    Some(args.chain(model_args(kind, &choice)).collect())
}

pub(crate) fn labels(project: &Path, session: Option<&str>, space: Option<&str>) -> Labels {
    let project = project_label(project);
    let all = [(SOURCE, Some(SOURCE_NAME)), (PROJECT, Some(&project)), (SESSION, session), (SPACE, space)];
    all.into_iter().filter_map(|(key, value)| Some((key.to_string(), value?.to_string()))).collect()
}

/// 專案在 Herdr 的哪個空間：最多終端機的那一個；同數量時取最近開的。都不在 Herdr 裡時是 `None`。
fn space<'a>(terminals: impl IntoIterator<Item = &'a Terminal>) -> Option<&'a str> {
    let mut spaces: HashMap<&str, (usize, u64)> = HashMap::new();
    for terminal in terminals {
        if let Some(space) = terminal.labels.get(SPACE).filter(|space| !space.is_empty()) {
            let (count, newest) = spaces.entry(space).or_default();
            (*count, *newest) = (*count + 1, terminal.created_ms.max(*newest));
        }
    }
    spaces.into_iter().max_by_key(|&(_, found)| found).map(|(space, _)| space)
}

/// 前端看到的 agent。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AgentList {
    /// 支援的每一種，不論有沒有安裝。
    pub agents: Vec<KnownAgent>,
    pub custom: Vec<CustomAgent>,
    /// 按「＋」時會開的；沒有可以開的時是 null。
    pub default: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KnownAgent {
    pub id: AgentKind,
    pub installed: bool,
    /// 安裝說明的網址。
    pub install: &'static str,
    /// 技能的前綴；不支援技能時是 null。
    pub skills: Option<&'static str>,
    /// 使用者從選單拿掉了。
    pub hidden: bool,
    /// 開的時候用的模型與思考程度；照它自己的預設時是 null。
    pub model: Option<String>,
    pub effort: Option<String>,
    /// 接受的思考程度，由低到高。
    pub efforts: &'static [&'static str],
}

/// 要在哪個專案開什麼。
#[derive(Debug, Clone, Deserialize)]
pub struct Start {
    pub project: PathBuf,
    /// agent 的代號，或 `terminal`；沒有寫時是預設的 agent。
    pub agent: Option<String>,
    /// 開起來之後的第一個指令。
    pub prompt: Option<String>,
    /// 在哪裡開；沒有寫時是專案的主資料夾。
    pub folder: Option<PathBuf>,
    /// 交給它的工作；沒有寫時不貼工作的標籤。
    pub work: Option<StepWork>,
    pub display: Display,
}

/// 終端機在 hc 裡的名稱最多幾個字。
const LONGEST_NAME: usize = 32;

/// 一般終端機的代號。
const TERMINAL: &str = "terminal";

/// 開不起來的原因。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StartError {
    /// 專案的資料夾不見了，或已經移出清單。
    FolderMissing,
    /// 沒有安裝這種 agent；要開預設的時，是什麼都沒裝。
    NotInstalled,
    NotConnected,
    /// 專案裡沒有這種 agent 的 Speclink 技能。
    SkillMissing { agent: AgentKind },
    /// 附一行說明：介面字典的鍵，或核心的原文。
    Failed { reason: String },
}

impl From<String> for StartError {
    fn from(reason: String) -> Self {
        StartError::Failed { reason }
    }
}

impl From<CallError> for StartError {
    fn from(error: CallError) -> Self {
        match error {
            CallError::Broken(_) => StartError::NotConnected,
            other => StartError::Failed { reason: other.message() },
        }
    }
}

impl Herd {
    /// 有人打開了網址：記下要切換到哪個 agent，回傳它的編號。只切換畫面，不開啟、關閉或送出任何東西。
    pub fn ask(&self, url: &str) -> Option<String> {
        let agent = agent_at(url)?.to_string();
        self.data().asked = Some(agent.clone());
        Some(agent)
    }

    /// 網址要切換到、前端還沒處理的 agent。只給一次。
    pub fn asked(&self) -> Option<String> {
        self.data().asked.take()
    }

    /// 支援的 agent、使用者自己加的，以及預設。`recheck` 時重新找一次裝了哪些。
    pub fn agents(&self, recheck: bool) -> AgentList {
        let agents = self.0.agents.find(recheck);
        let choices = self.0.settings.read().agents;
        let known = |id: AgentKind| {
            let Differences { install, skills, .. } = differences(id);
            let (installed, hidden) = (agents.has(id), choices.hidden.contains(id.id()));
            let ModelChoice { model, effort } = choices.model(id);
            KnownAgent { id, installed, install, skills, hidden, model, effort, efforts: efforts(id) }
        };
        AgentList { agents: AgentKind::ALL.map(known).into(), default: choices.opens(&agents), custom: choices.custom }
    }

    pub fn set_default_agent(&self, id: &str) -> Result<AgentList, String> {
        self.choose(|choices, _| choices.set_default(id))
    }

    pub fn set_agent_hidden(&self, kind: AgentKind, hidden: bool) -> Result<AgentList, String> {
        self.choose(|choices, agents| choices.hide(kind, hidden, agents))
    }

    pub fn add_custom_agent(&self, name: &str, command: &str) -> Result<AgentList, String> {
        self.choose(|choices, _| choices.add(name, command))
    }

    pub fn remove_custom_agent(&self, id: &str) -> Result<AgentList, String> {
        self.choose(|choices, _| {
            choices.remove(id);
            Ok(())
        })
    }

    pub(crate) fn choose(
        &self,
        change: impl FnOnce(&mut AgentChoices, &Agents) -> Result<(), String>,
    ) -> Result<AgentList, String> {
        let agents = self.0.agents.find(false);
        self.0.settings.change(|settings| change(&mut settings.agents, &agents))??;
        Ok(self.agents(false))
    }

    /// 在專案裡開 agent 或終端機，回傳它的編號。
    pub fn start(&self, start: &Start) -> Result<String, StartError> {
        let project = &start.project;
        let folder = start.folder.as_ref().unwrap_or(project);
        if self.listed_folder(project).is_err() || !can_work_in(project, folder) {
            return Err(StartError::FolderMissing);
        }
        if let Some(work) = &start.work {
            self.check_work(project, work)?;
        }
        let choices = self.0.settings.read().agents;
        // 要開的那一種裝了沒有；沒有指定時，是有沒有可以開的。
        let wanted = |agents: &Agents| match &start.agent {
            Some(id) => Some(id.clone()).filter(|id| AgentKind::with_id(id).is_none_or(|kind| agents.has(kind))),
            None => choices.opens(agents),
        };
        let mut agents = self.0.agents.find(false);
        if wanted(&agents).is_none() {
            // 可能是剛裝好的。
            agents = self.0.agents.find(true);
        }
        let wanted = wanted(&agents).ok_or(StartError::NotInstalled)?;
        let session = Uuid::new_v4().to_string();
        let display = &start.display;
        let space = self.space_of(project);
        if let Some(kind) = AgentKind::with_id(&wanted) {
            let args = start_args(kind, &session, &choices.model(kind), start.prompt.as_deref());
            let session = differences(kind).session.map(|_| &*session);
            let mut labels = labels(project, session, space.as_deref());
            if let Some(work) = &start.work {
                check_skills(project, folder, kind, work, StartError::SkillMissing { agent: kind })?;
                // 標籤一次給：分兩次貼的話，左欄會先閃過沒有名稱的一列。
                labels.extend(work.labels().into_iter().filter(|(_, value)| !value.is_empty()));
            }
            let name = start.work.as_ref().and_then(StepWork::terminal_name);
            let name = name.map(|name| name.chars().take(LONGEST_NAME).collect::<String>());
            let address = self.run(folder, self.shell(&agents).agent(kind, args), labels, name.as_deref(), display)?;
            if let Some(work) = &start.work {
                self.forget_others(project, work, &address);
            }
            return Ok(address);
        }
        if start.work.is_some() {
            return Err("error.unknownAgent".to_string().into()); // 只有認得的 agent 有技能
        }
        let shell = self.shell(&agents);
        let command = if wanted == TERMINAL {
            shell.terminal()
        } else {
            let own = choices.custom.iter().find(|agent| agent.id == wanted).ok_or(StartError::NotInstalled)?;
            shell.line(&own.command)
        };
        self.run(folder, command, labels(project, None, space.as_deref()), None, display)
    }

    /// 剛開好的是不是一開就以錯誤結束了，例如指令打錯字。等一下才看得出來；問不到時當成不是。
    pub fn failed_to_start(&self, address: &str) -> bool {
        thread::sleep(self.0.target.timing.start);
        link::failed(&self.0.target, address).unwrap_or(false)
    }

    /// 在資料夾裡開這種 agent，`args` 是執行檔之後的參數。
    pub(crate) fn run_agent(
        &self,
        kind: AgentKind,
        args: Vec<String>,
        folder: &Path,
        labels: Labels,
        display: &Display,
    ) -> Result<String, StartError> {
        let agents = self.0.agents.find(false);
        if !agents.has(kind) {
            return Err(StartError::NotInstalled);
        }
        self.run(folder, self.shell(&agents).agent(kind, args), labels, None, display)
    }

    pub(crate) fn shell<'a>(&'a self, agents: &'a Agents) -> Shell<'a> {
        Shell { program: self.0.agents.shell(), path: &agents.path }
    }

    /// 專案在 Herdr 的哪個空間。
    pub(crate) fn space_of(&self, project: &Path) -> Option<String> {
        space(&self.terminals_of(project)).map(str::to_string)
    }

    /// 開一個終端機，再貼上能回到它的網址。`name` 是在 hc 裡的名稱，不能用時不取。
    fn run(
        &self,
        folder: &Path,
        command: Command,
        labels: Labels,
        name: Option<&str>,
        display: &Display,
    ) -> Result<String, StartError> {
        let target = &self.0.target;
        let Command { argv, env } = command;
        let open = |name: Option<&str>| {
            let mut params = json!({
                "argv": argv, "env": env, "cwd": folder, "labels": labels, "no_parent": true, "display": display,
            });
            if let Some(name) = name {
                params["name"] = json!(name);
            }
            link::call(target, target.timing.call, "terminal.run", params)
        };
        // 別的終端機用了這個名稱，或 hc 不接受它。
        let unusable = |kind: &str| name.is_some() && ["name_taken", "invalid_params"].contains(&kind);
        let answer = match open(name) {
            Err(CallError::Rejected { kind, .. }) if unusable(&kind) => open(None),
            answer => answer,
        }?;
        let address = answer["address"].as_str().unwrap_or_default().to_string();
        // 網址裡有編號，所以要等開好才貼得上。貼不上只是從 flockbell 點不回來，agent 照常執行。
        let labels = Labels::from([(OPEN.to_string(), url_of(&address))]);
        if let Err(reason) = link::label(target, &address, &labels) {
            eprintln!("speclink-herd: {address} 沒有貼上網址：{reason}");
        }
        Ok(address)
    }
}

#[cfg(test)]
pub(crate) mod tests;
