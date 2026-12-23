//! 這台電腦上裝了哪些 agent，以及各自的個人規則檔在哪裡。
//!
//! 從 Finder 打開的 app 拿到的 `PATH` 很短，所以先問使用者的登入 shell；問不到時才用 app 自己的
//! 環境，加上幾個常見的位置。

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::link;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentKind {
    Claude,
    Codex,
    Pi,
    Antigravity,
}

impl AgentKind {
    pub const ALL: [AgentKind; 4] = [AgentKind::Claude, AgentKind::Codex, AgentKind::Pi, AgentKind::Antigravity];

    /// 設定檔與備份檔名用的代號，和傳給前端的相同。
    pub fn id(self) -> &'static str {
        match self {
            AgentKind::Claude => "claude",
            AgentKind::Codex => "codex",
            AgentKind::Pi => "pi",
            AgentKind::Antigravity => "antigravity",
        }
    }

    /// 產品名。
    pub fn name(self) -> &'static str {
        match self {
            AgentKind::Claude => "Claude Code",
            AgentKind::Codex => "Codex",
            AgentKind::Pi => "Pi",
            AgentKind::Antigravity => "Antigravity",
        }
    }

    /// 執行檔的名稱。
    fn program(self) -> &'static str {
        match self {
            AgentKind::Antigravity => "agy",
            other => other.id(),
        }
    }

    /// 個人規則檔的位置（2026-12-23 查證）。
    fn rules(self, home: &Path, environment: &Environment) -> PathBuf {
        let moved = |folder: &Option<PathBuf>, usual: &str| folder.clone().unwrap_or_else(|| home.join(usual));
        match self {
            AgentKind::Claude => moved(&environment.claude_config, ".claude").join("CLAUDE.md"),
            AgentKind::Codex => moved(&environment.codex_home, ".codex").join("AGENTS.md"),
            AgentKind::Pi => home.join(".pi").join("agent").join("AGENTS.md"),
            AgentKind::Antigravity => home.join(".gemini").join("config").join("AGENTS.md"),
        }
    }
}

/// 找 agent 要用到的環境。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Environment {
    pub path: Vec<PathBuf>,
    /// `CLAUDE_CONFIG_DIR`
    pub claude_config: Option<PathBuf>,
    /// `CODEX_HOME`
    pub codex_home: Option<PathBuf>,
}

/// 怎麼找 agent。
#[derive(Debug, Clone)]
pub struct Search {
    pub home: Option<PathBuf>,
    /// 使用者的登入 shell。
    pub shell: Option<PathBuf>,
    /// 登入 shell 最多等多久。
    pub timeout: Duration,
    /// 登入 shell 沒有回答時用的環境。
    pub fallback: Environment,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Installed {
    pub kind: AgentKind,
    /// 個人規則檔。
    pub rules: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Agents {
    pub installed: Vec<Installed>,
    /// 環境來自登入 shell。不是的話，規則檔的位置可能和使用者換過的不同。
    pub certain: bool,
}

impl Search {
    pub fn from_env(home: Option<PathBuf>) -> Self {
        let fallback = Environment {
            path: link::hc_dirs(std::env::var_os("PATH").as_deref(), home.as_deref()),
            claude_config: std::env::var_os("CLAUDE_CONFIG_DIR").and_then(folder),
            codex_home: std::env::var_os("CODEX_HOME").and_then(folder),
        };
        let shell = std::env::var_os("SHELL").and_then(folder);
        Search { home, shell, timeout: Duration::from_secs(5), fallback }
    }

    /// 找出裝了哪些 agent。會啟動登入 shell，可能要等上幾秒。
    pub fn run(&self) -> Agents {
        let answered = self.shell.as_deref().and_then(|shell| ask(shell, self.timeout));
        // Windows 沒有登入 shell，app 自己的環境就是使用者的環境。
        let certain = answered.is_some() || cfg!(not(unix));
        let environment = answered.as_ref().unwrap_or(&self.fallback);
        let Some(home) = &self.home else { return Agents { installed: Vec::new(), certain } };
        let installed = AgentKind::ALL
            .into_iter()
            .filter(|kind| find_program(&environment.path, kind.program()).is_some())
            .map(|kind| Installed { kind, rules: kind.rules(home, environment) })
            .collect();
        Agents { installed, certain }
    }
}

/// 環境變數指的資料夾；空字串與相對路徑看不出是哪裡，當成沒有設定。
fn folder(value: OsString) -> Option<PathBuf> {
    Some(PathBuf::from(value)).filter(|path| path.is_absolute())
}

/// 在這些資料夾裡找執行檔。
pub(crate) fn find_program(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    let can_run = |file: &PathBuf| {
        use std::os::unix::fs::PermissionsExt;
        file.metadata().is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
    };
    #[cfg(not(unix))]
    let can_run = |file: &PathBuf| file.is_file();
    let names = if cfg!(windows) { vec![format!("{name}.exe"), format!("{name}.cmd")] } else { vec![name.to_string()] };
    dirs.iter().flat_map(|dir| names.iter().map(|name| dir.join(name))).find(can_run)
}

#[cfg(unix)]
use unix::ask;

/// Windows 沒有登入 shell。
#[cfg(not(unix))]
fn ask(_shell: &Path, _timeout: Duration) -> Option<Environment> {
    None
}

#[cfg(unix)]
mod unix {
    use std::ffi::OsString;
    use std::io::{BufRead, BufReader, Read};
    use std::os::unix::ffi::OsStringExt;
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::{folder, Environment};

    const BEGIN: &str = "SPECLINK-HERD-BEGIN";
    const END: &str = "SPECLINK-HERD-END";

    /// 設定檔印再多東西，也只讀到這裡。
    const LIMIT: u64 = 1024 * 1024;

    /// 執行一次登入 shell，讀出它的環境。逾時、失敗或看不懂時是 `None`。
    pub fn ask(shell: &Path, timeout: Duration) -> Option<Environment> {
        // 設定檔可能自己印東西，所以前後各加一行固定的字串；先換行，免得接在別人的後面。
        let question = format!(
            r#"printf '\n%s\n%s\n%s\n%s\n%s\n' {BEGIN} "$PATH" "$CLAUDE_CONFIG_DIR" "$CODEX_HOME" {END}"#
        );
        let mut child = Command::new(shell)
            .args(["-lic", &question])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let output = child.stdout.take()?;
        let (done, answer) = mpsc::channel();
        thread::spawn(move || {
            let _ = done.send(read(output));
        });
        // 只等到答案出現，不等輸出結束：設定檔開的背景程式會一直佔著它。
        let answer = answer.recv_timeout(timeout).ok().flatten();
        if answer.is_none() {
            let _ = child.kill();
        }
        thread::spawn(move || child.wait());
        answer
    }

    fn read(output: impl Read) -> Option<Environment> {
        let mut lines = BufReader::new(output.take(LIMIT)).split(b'\n').map_while(Result::ok);
        lines.find(|line| line == BEGIN.as_bytes())?;
        let mut next = || lines.next().map(OsString::from_vec);
        let (path, claude_config, codex_home) = (next()?, next()?, next()?);
        // 少一行或多一行都表示讀錯了位置。
        (next()? == END).then(|| Environment {
            path: std::env::split_paths(&path).filter(|dir| dir.is_absolute()).collect(),
            claude_config: folder(claude_config),
            codex_home: folder(codex_home),
        })
    }
}

#[cfg(all(test, unix))]
mod tests;
