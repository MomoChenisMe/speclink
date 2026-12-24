use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Instant;

use super::*;

/// 等多久算逾時。正常的情況都遠小於它。
const TIMEOUT: Duration = Duration::from_secs(10);

/// 一台假的電腦：暫存的家目錄、幾個放執行檔的資料夾，以及假的登入 shell。
struct Computer(tempfile::TempDir);

impl Computer {
    fn new() -> Self {
        Computer(tempfile::tempdir().unwrap())
    }

    fn at(&self, path: &str) -> PathBuf {
        self.0.path().join(path)
    }

    fn program(&self, path: &str, content: &str) -> PathBuf {
        let file = self.at(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, content).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        file
    }

    /// 假的登入 shell：`$1` 是 `-ic`，`$2` 是要它執行的指令。
    fn shell(&self, body: &str) -> PathBuf {
        self.program("shell", &format!("#!/bin/sh\n[ \"$1\" = -ic ] || exit 9\n{body}\n"))
    }

    fn search(&self, shell: Option<PathBuf>) -> Search {
        let fallback = Environment { path: vec![self.at("backup")], ..Environment::default() };
        Search { home: Some(self.at("home")), shell, timeout: TIMEOUT, fallback }
    }

    /// 登入 shell 回答這些環境變數時的結果。
    fn answered(&self, variables: &str) -> Agents {
        self.search(Some(self.shell(&format!("{variables}\neval \"$2\"")))).run()
    }
}

fn rules(agents: &Agents) -> Vec<(AgentKind, PathBuf)> {
    agents.installed.iter().map(|agent| (agent.kind, agent.rules.clone())).collect()
}

#[test]
fn installed_agents_come_from_the_path_of_the_login_shell() {
    let computer = Computer::new();
    for name in ["bin/claude", "bin/pi", "more/codex", "more/agy", "more/claude"] {
        computer.program(name, "");
    }
    let path = format!("PATH='{}:{}'", computer.at("bin").display(), computer.at("more").display());
    let agents = computer.answered(&path);
    assert!(agents.certain);
    assert_eq!(
        rules(&agents),
        [
            (AgentKind::Claude, computer.at("home/.claude/CLAUDE.md")),
            (AgentKind::Codex, computer.at("home/.codex/AGENTS.md")),
            (AgentKind::Pi, computer.at("home/.pi/agent/AGENTS.md")),
            (AgentKind::Antigravity, computer.at("home/.gemini/config/AGENTS.md")),
        ]
    );
}

#[test]
fn agents_that_are_not_there_or_cannot_run_are_left_out() {
    let computer = Computer::new();
    computer.program("bin/claude", "");
    fs::write(computer.at("bin/codex"), "").unwrap();
    fs::create_dir(computer.at("bin/pi")).unwrap();
    let agents = computer.answered(&format!("PATH='{}'", computer.at("bin").display()));
    assert_eq!(rules(&agents), [(AgentKind::Claude, computer.at("home/.claude/CLAUDE.md"))]);
}

#[test]
fn what_the_shell_profile_prints_does_not_get_in_the_way() {
    let computer = Computer::new();
    computer.program("bin/claude", "");
    let noise = "echo '歡迎回來'; echo /not/a/path; printf 'no newline'; printf '\\377\\n'; echo oops >&2";
    let agents = computer.answered(&format!("{noise}\nPATH='{}'\ntrap 'echo bye' EXIT", computer.at("bin").display()));
    assert_eq!((rules(&agents).len(), agents.certain), (1, true));
}

#[test]
fn folders_the_user_moved_are_used() {
    let computer = Computer::new();
    computer.program("bin/claude", "");
    computer.program("bin/codex", "");
    let path = format!("PATH='{}'", computer.at("bin").display());
    let moved = format!(
        "{path} CLAUDE_CONFIG_DIR='{}' CODEX_HOME='{}'; export CLAUDE_CONFIG_DIR CODEX_HOME",
        computer.at("moved claude").display(),
        computer.at("moved-codex").display()
    );
    let expected = [
        (AgentKind::Claude, computer.at("moved claude/CLAUDE.md")),
        (AgentKind::Codex, computer.at("moved-codex/AGENTS.md")),
    ];
    assert_eq!(rules(&computer.answered(&moved)), expected);

    // 空字串與相對路徑看不出是哪個資料夾，當成沒有設定。
    let unusable = format!("{path} CLAUDE_CONFIG_DIR='' CODEX_HOME=relative; export CLAUDE_CONFIG_DIR CODEX_HOME");
    let usual = [
        (AgentKind::Claude, computer.at("home/.claude/CLAUDE.md")),
        (AgentKind::Codex, computer.at("home/.codex/AGENTS.md")),
    ];
    assert_eq!(rules(&computer.answered(&unusable)), usual);
}

#[test]
fn without_an_answer_the_fallback_is_used() {
    let computer = Computer::new();
    computer.program("bin/claude", "");
    computer.program("backup/codex", "");
    let path = format!("PATH='{}'", computer.at("bin").display());
    for (case, shell) in [
        ("沒有設定 SHELL", None),
        ("SHELL 不存在", Some(computer.at("nowhere"))),
        ("結束碼不是 0，什麼都沒印", Some(computer.shell("exit 1"))),
        ("只印出一半", Some(computer.shell(&format!("{path}\neval \"$2\" | /usr/bin/head -n 3")))),
        ("看不懂那行指令", Some(computer.shell("echo '^ syntax error'"))),
    ] {
        let agents = computer.search(shell).run();
        assert_eq!(rules(&agents), [(AgentKind::Codex, computer.at("home/.codex/AGENTS.md"))], "{case}");
        assert!(!agents.certain, "{case}");
    }
}

#[test]
fn a_shell_that_hangs_is_given_up_after_the_timeout() {
    let computer = Computer::new();
    computer.program("backup/pi", "");
    let began = Instant::now();
    let search = Search { timeout: Duration::from_millis(200), ..computer.search(Some(computer.shell("exec sleep 30"))) };
    let agents = search.run();
    assert_eq!((agents.installed[0].kind, agents.certain), (AgentKind::Pi, false));
    assert!(began.elapsed() < TIMEOUT, "{:?}", began.elapsed());
}

/// 問這台電腦上真的 shell，用暫存的家目錄。設定可能只寫在登入時、或只寫在互動時才讀的檔案裡。
#[test]
fn real_shells_answer_with_what_their_login_and_interactive_files_set() {
    let computer = Computer::new();
    for file in [".zprofile", ".bash_profile", ".profile"] {
        fs::write(computer.at(file), "export CLAUDE_CONFIG_DIR=/from/login\n").unwrap();
    }
    fs::write(computer.at(".login"), "setenv CLAUDE_CONFIG_DIR /from/login\n").unwrap();
    fs::write(computer.at(".zshrc"), "export CODEX_HOME=/from/interactive\n").unwrap();
    fs::write(computer.at(".cshrc"), "setenv CODEX_HOME /from/interactive\n").unwrap();
    let mut asked = 0;
    for name in ["zsh", "bash", "ksh", "tcsh", "csh"] {
        let shell = Path::new("/bin").join(name);
        if !shell.exists() {
            continue;
        }
        let mut command = unix::question(&shell);
        for variable in ["CLAUDE_CONFIG_DIR", "CODEX_HOME", "ZDOTDIR", "ENV"] {
            command.env_remove(variable);
        }
        let answer = command.env("HOME", computer.0.path()).output().unwrap();
        let environment = unix::read(&answer.stdout[..]).unwrap_or_else(|| panic!("{name}：{answer:?}"));
        assert_eq!(environment.claude_config, Some(PathBuf::from("/from/login")), "{name}");
        // bash 與 ksh 登入時只讀登入的檔案，要不要接著讀互動的由使用者決定。
        let interactive = ["zsh", "tcsh", "csh"].contains(&name).then(|| PathBuf::from("/from/interactive"));
        assert_eq!(environment.codex_home, interactive, "{name}");
        asked += 1;
    }
    assert!(asked > 0, "/bin 裡至少有一種");
}

/// 卡住的常常不是 shell，而是設定檔執行的某個程式：只結束 shell 的話，它會一直留著。
#[test]
fn giving_up_also_ends_what_the_profile_was_running() {
    let computer = Computer::new();
    let pid = computer.at("pid");
    // 回答看不懂時也是放棄，不必真的等到逾時。
    let garbled = "printf 'SPECLINK-HERD-BEGIN\\n1\\n2\\n3\\n4\\n'";
    let shell = computer.shell(&format!("/bin/sleep 30 &\necho $! > '{}'\n{garbled}\nwait", pid.display()));
    assert!(!computer.search(Some(shell)).run().certain);
    let pid = fs::read_to_string(pid).unwrap();
    let running = || Command::new("/bin/kill").args(["-0", pid.trim()]).stderr(Stdio::null()).status().unwrap().success();
    let began = Instant::now();
    while running() && began.elapsed() < TIMEOUT {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(!running());
}

/// 從終端機打開 app 時，互動式的 shell 會把那個終端機搶過去，被強制結束後不會還。
#[test]
fn the_shell_runs_in_its_own_session() {
    let computer = Computer::new();
    let mut shell = unix::question(&computer.shell("exec /bin/sleep 30")).spawn().unwrap();
    let id = shell.id() as libc::pid_t;
    // SAFETY: 只查編號。
    let session = unsafe { libc::getsid(id) };
    shell.kill().unwrap();
    shell.wait().unwrap();
    assert_eq!(session, id);
}

/// 設定檔開的背景程式會一直佔著輸出，等不到檔案結尾。
#[test]
fn a_program_left_running_by_the_profile_does_not_hold_up_the_answer() {
    let computer = Computer::new();
    computer.program("bin/claude", "");
    let began = Instant::now();
    let path = format!("PATH='{}'", computer.at("bin").display());
    let shell = computer.shell(&format!("/bin/sleep 20 &\n{path}\neval \"$2\""));
    assert!(computer.search(Some(shell)).run().certain);
    assert!(began.elapsed() < TIMEOUT, "{:?}", began.elapsed());
}

#[test]
fn without_a_home_folder_there_is_nowhere_to_write() {
    let computer = Computer::new();
    computer.program("backup/claude", "");
    let search = Search { home: None, ..computer.search(None) };
    assert_eq!(search.run().installed, []);
}
