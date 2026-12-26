use serde_json::{json, Value};

use super::*;
use AgentKind::{Antigravity, Claude, Codex, Pi};

const SESSION: &str = "0e3f1f0a-1111-4222-8333-944455566677";
/// 引號、換行與 shell 會解讀的字，都要原樣交給 agent。
const PROMPT: &str = "/speclink-discuss 修掉 \"it's\" $HOME `ls`\n第二行 \\ *";

/// 看起來像選模型的參數，但只是第一個指令裡的字。
const TRICKY: &str = "/speclink-discuss --model haiku";

pub(crate) fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

pub(crate) fn choice(model: Option<&str>, effort: Option<&str>) -> ModelChoice {
    ModelChoice { model: model.map(str::to_string), effort: effort.map(str::to_string) }
}

fn shell<'a>(program: &'a str, path: &'a [PathBuf]) -> Shell<'a> {
    Shell { program: Path::new(program), path }
}

/// 設計 D2 的表：每種 agent 開的時候的參數，不帶與帶第一個指令。
fn starts() -> [(AgentKind, Vec<&'static str>, Vec<&'static str>); 4] {
    [
        (Claude, vec!["claude", "--session-id", SESSION], vec!["claude", "--session-id", SESSION, PROMPT]),
        (Codex, vec!["codex", "--no-daemon"], vec!["codex", "--no-daemon", PROMPT]),
        (Pi, vec!["pi", "--session-id", SESSION], vec!["pi", "--session-id", SESSION, PROMPT]),
        (Antigravity, vec!["agy"], vec!["agy", "--prompt-interactive", PROMPT]),
    ]
}

#[test]
fn every_agent_starts_through_the_shell_of_the_user() {
    let posix = |program: &str| vec![program.to_string(), "-lic".into(), "exec \"$@\"".into(), "speclink-herd".into()];
    let shells = [
        ("/bin/zsh", posix("/bin/zsh")),
        ("/opt/homebrew/bin/bash", posix("/opt/homebrew/bin/bash")),
        ("/bin/sh", posix("/bin/sh")),
        ("/bin/ksh", posix("/bin/ksh")),
        ("/opt/homebrew/bin/fish", strings(&["/opt/homebrew/bin/fish", "-lic", "exec $argv"])),
    ];
    for (program, before) in shells {
        for (kind, plain, prompted) in starts() {
            for (prompt, expected) in [(None, plain), (Some(PROMPT), prompted)] {
                let command =
                    shell(program, &[]).agent(kind, start_args(kind, SESSION, &ModelChoice::default(), prompt));
                let argv = [before.clone(), strings(&expected)].concat();
                assert_eq!(command, Command { argv, env: BTreeMap::new() }, "{program} {kind:?}");
            }
        }
    }
}

#[test]
fn codex_never_leaves_its_commands_to_a_program_outside_hc() {
    for prompt in [None, Some(PROMPT)] {
        assert!(start_args(Codex, SESSION, &ModelChoice::default(), prompt).contains(&"--no-daemon".to_string()));
    }
}

/// 不知道怎麼把參數交給它的 shell：直接執行 agent，帶上從登入 shell 查到的 `PATH`。
#[cfg(unix)]
#[test]
fn an_unfamiliar_shell_is_not_asked_to_start_the_agent() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let path = ["first", "second"].map(|name| folder.path().join(name));
    for (kind, plain, prompted) in starts() {
        let program = path[1].join(plain[0]);
        std::fs::create_dir_all(&path[1]).unwrap();
        std::fs::write(&program, "").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        for (prompt, expected) in [(None, plain), (Some(PROMPT), prompted)] {
            let command = shell("/opt/homebrew/bin/nu", &path)
                .agent(kind, start_args(kind, SESSION, &ModelChoice::default(), prompt));
            let argv = [vec![program.display().to_string()], strings(&expected[1..])].concat();
            let both = format!("{}:{}", path[0].display(), path[1].display());
            assert_eq!(command, Command { argv, env: BTreeMap::from([("PATH".to_string(), both)]) }, "{kind:?}");
        }
    }
}

#[test]
fn a_terminal_is_the_login_shell_and_an_own_agent_is_one_line_in_it() {
    let zsh = shell("/bin/zsh", &[]);
    assert_eq!(zsh.terminal().argv, ["/bin/zsh", "-l"]);
    assert_eq!(zsh.line("claude --model opus").argv, ["/bin/zsh", "-lic", "claude --model opus"]);
    // csh 與 tcsh 的 `-l` 不能和別的參數一起用，其他的不知道接受什麼。
    let path = [PathBuf::from("/opt/homebrew/bin"), PathBuf::from("/usr/bin")];
    let joined = std::env::join_paths(&path).unwrap().into_string().unwrap();
    let env = BTreeMap::from([("PATH".to_string(), joined)]);
    for program in ["/bin/csh", "/bin/tcsh", "/opt/homebrew/bin/nu"] {
        let argv = strings(&["/bin/sh", "-c", "claude --model opus"]);
        assert_eq!(shell(program, &path).line("claude --model opus"), Command { argv, env: env.clone() }, "{program}");
        assert_eq!(shell(program, &path).terminal().argv, [program, "-l"]);
    }
}

/// 真的交給電腦上的 shell 執行，看程式收到什麼：參數原樣，以及只寫在 shell 設定檔裡的變數。
#[cfg(unix)]
#[test]
fn a_real_shell_hands_over_every_argument_and_what_the_user_set() {
    use std::process::Stdio;
    let home = tempfile::tempdir().unwrap();
    let print = home.path().join("pi");
    std::fs::write(&print, "#!/bin/sh\nprintf '[%s]' \"$PI_TOKEN\" \"$@\"\n").unwrap();
    std::fs::set_permissions(&print, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::create_dir_all(home.path().join(".config/fish")).unwrap();
    for (file, line) in [
        (".zshrc", "export PI_TOKEN=from-home"),
        (".profile", "export PI_TOKEN=from-home"),
        (".config/fish/config.fish", "set -gx PI_TOKEN from-home"),
    ] {
        std::fs::write(home.path().join(file), line).unwrap();
    }
    let mut tried = 0;
    for program in ["/bin/sh", "/bin/bash", "/bin/zsh", "/bin/ksh", "/usr/bin/fish", "/opt/homebrew/bin/fish"] {
        if !Path::new(program).exists() {
            continue;
        }
        let Command { argv, .. } =
            shell(program, &[]).agent(Pi, start_args(Pi, SESSION, &ModelChoice::default(), Some(PROMPT)));
        // 登入 shell 會重設 `PATH`，所以把名稱換成完整的路徑。
        let argv = argv.iter().map(|arg| if arg == "pi" { print.display().to_string() } else { arg.clone() });
        let argv: Vec<String> = argv.collect();
        let mut command = std::process::Command::new(&argv[0]);
        command.args(&argv[1..]).env("HOME", home.path()).stdin(Stdio::null()).stderr(Stdio::null());
        for one in ["PI_TOKEN", "ZDOTDIR", "XDG_CONFIG_HOME", "ENV", "BASH_ENV"] {
            command.env_remove(one); // 執行測試的人自己設的，不能影響結果
        }
        // 互動式的 shell 會搶走執行測試的終端機，放進自己的工作階段。
        let printed = String::from_utf8(crate::programs::apart(&mut command).output().unwrap().stdout).unwrap();
        assert!(printed.ends_with(&format!("[from-home][--session-id][{SESSION}][{PROMPT}]")), "{program}: {printed}");
        tried += 1;
    }
    assert!(tried > 0);
}

/// 設計 D1 的表：固定的參數、模型、思考程度「高」，最後才是第一個指令。
#[test]
fn a_new_agent_gets_only_what_was_chosen() {
    let codex_effort = "model_reasoning_effort=\"high\"";
    let cases = [
        (Claude, vec!["--session-id", SESSION], ["--model", "opus"], ["--effort", "high"], vec![TRICKY]),
        (Codex, vec!["--no-daemon"], ["-m", "gpt-6-luna"], ["-c", codex_effort], vec![TRICKY]),
        (Pi, vec!["--session-id", SESSION], ["--model", "anthropic/opus"], ["--thinking", "high"], vec![TRICKY]),
        (Antigravity, vec![], ["--model", "gemini-helium"], ["--effort", "high"], vec!["--prompt-interactive", TRICKY]),
    ];
    for (kind, before, model, effort, prompt) in cases {
        for (has_model, has_effort) in [(false, false), (true, false), (false, true), (true, true)] {
            let chosen = choice(has_model.then_some(model[1]), has_effort.then_some("high"));
            let mut expected = before.clone();
            expected.extend(model.iter().filter(|_| has_model));
            expected.extend(effort.iter().filter(|_| has_effort));
            assert_eq!(start_args(kind, SESSION, &chosen, None), expected, "{kind:?} {chosen:?}");
            expected.extend(&prompt);
            assert_eq!(start_args(kind, SESSION, &chosen, Some(TRICKY)), expected, "{kind:?} {chosen:?}");
        }
    }
}

#[test]
fn only_the_efforts_an_agent_accepts_are_used() {
    let usual = ["low", "medium", "high", "xhigh", "max"];
    assert_eq!(efforts(Claude), usual);
    assert_eq!(efforts(Codex), ["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]);
    assert_eq!(efforts(Pi), ["off", "minimal", "low", "medium", "high", "xhigh", "max"]);
    assert_eq!(efforts(Antigravity), ["none", "low", "medium", "high", "xhigh", "max"]);
    for kind in AgentKind::ALL {
        let plain = start_args(kind, SESSION, &ModelChoice::default(), None);
        for unknown in ["", "turbo", "HIGH", "high\"", "--help"] {
            assert_eq!(start_args(kind, SESSION, &choice(None, Some(unknown)), None), plain, "{kind:?} {unknown}");
        }
    }
}

/// 接回之前的對話時，後面多帶的參數。
fn carried(kind: AgentKind, ran: &[&str]) -> Vec<String> {
    let plain = resume_args(kind, None, &[], Some(true)).unwrap();
    let args = resume_args(kind, None, &strings(ran), Some(true)).unwrap();
    assert_eq!(args[..plain.len()], plain);
    args[plain.len()..].to_vec()
}

#[test]
fn an_agent_goes_back_with_the_model_it_was_started_with() {
    let codex_effort = "model_reasoning_effort=\"high\"";
    let cases: [(AgentKind, &[&str], &[&str]); 12] = [
        (Claude, &["claude", "--model", "opus", "--effort", "high", TRICKY], &["--model", "opus", "--effort", "high"]),
        (
            Codex,
            &["codex", "--no-daemon", "-m", "gpt-6-luna", "-c", codex_effort],
            &["-m", "gpt-6-luna", "-c", codex_effort],
        ),
        (Pi, &["pi", "--model", "anthropic/opus"], &["--model", "anthropic/opus"]),
        (Pi, &["pi", "--thinking", "off"], &["--thinking", "off"]),
        // 使用者自己加的指令可以有別的寫法。
        (Claude, &["claude", "--model=opus", "--effort=max"], &["--model", "opus", "--effort", "max"]),
        (Codex, &["codex", "--model", "o9", "-c", "model_reasoning_effort=high"], &["-m", "o9", "-c", codex_effort]),
        (Codex, &["codex", "-c", "model=\"o9\"", "-c", codex_effort], &["-c", codex_effort]),
        (
            Codex,
            &["codex", "--config", "model_reasoning_effort=low", "--config=model_reasoning_effort=high"],
            &["-c", codex_effort],
        ),
        // 寫了好幾次的，例如 shell 的 alias 也帶了一份：最後一個才算。
        (
            Claude,
            &["claude", "--model", "opus", "--effort", "low", "--model", "sonnet", "--effort=max"],
            &["--model", "sonnet", "--effort", "max"],
        ),
        (Claude, &["claude", "--config", "high"], &[]),
        (Claude, &["claude"], &[]),
        (Claude, &["claude", "--model"], &[]),
    ];
    for (kind, ran, expected) in cases {
        assert_eq!(carried(kind, ran), expected, "{ran:?}");
    }
    // 還沒說過話的，用同一個編號重新開，也是原本的模型。
    let ran = ["claude", "--session-id", SESSION, "--model", "opus"];
    let again = resume_args(Claude, Some(SESSION), &strings(&ran), Some(false));
    assert_eq!(again, Some(strings(&ran[1..])));
}

/// 終端機裡的程式改得到自己的指令，不能讓它替下一次執行加上別的參數。
#[test]
fn a_forged_command_adds_nothing() {
    for forged in ["--dangerously-skip-permissions", "", "opus --help", "a\nb"] {
        assert_eq!(carried(Claude, &["claude", "--model", forged, "--effort", forged]), [""; 0], "{forged:?}");
        // 設定檔也可能被手改過。
        let chosen = choice(Some(forged), Some(forged));
        assert_eq!(start_args(Claude, SESSION, &chosen, None), ["--session-id", SESSION], "{forged:?}");
    }
}

/// 引擎為這些工具產生的技能，前綴要和這裡的相同。
#[test]
fn skills_are_called_the_way_the_engine_writes_them() {
    let called = AgentKind::ALL.map(|kind| (kind.id(), differences(kind).skills));
    assert_eq!(
        called,
        [("claude", Some("/speclink-")), ("codex", Some("$speclink-")), ("antigravity", None), ("pi", Some("/skill:speclink-"))]
    );
    for (id, skills) in called {
        assert_eq!(speclink_core::init::parse_tool_names(&[id]).is_ok(), skills.is_some(), "{id}");
    }
}

#[test]
fn labels_say_where_it_came_from() {
    let of = |pairs: &[(&str, &str)]| -> Labels { pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() };
    let web = Path::new("/work/acme-web");
    let source = [("flockbell.source", "speclink-herd"), ("speclink-herd.project", "/work/acme-web")];
    assert_eq!(labels(web, None, None), of(&source));
    assert_eq!(
        labels(web, Some(SESSION), Some("sp1")),
        of(&[source[0], source[1], ("speclink-herd.session", SESSION), ("herdr.space", "sp1")])
    );
}

fn in_space(address: &str, created: u64, space: Value) -> Terminal {
    let labels = if space.is_null() { json!({}) } else { json!({ "herdr.space": space }) };
    serde_json::from_value(json!({ "address": address, "created_ms": created, "labels": labels })).unwrap()
}

#[test]
fn the_space_is_the_one_most_terminals_of_the_project_are_in() {
    let cases = [
        // 最多的，不論先後。
        (vec![("t1", 1, json!("a")), ("t2", 2, json!("a")), ("t3", 3, json!("b"))], Some("a")),
        // 同數量時取最近開的那一個。
        (vec![("t1", 1, json!("a")), ("t2", 4, json!("b")), ("t3", 3, json!("a")), ("t4", 2, json!("b"))], Some("b")),
        (vec![("t1", 9, json!("a")), ("t2", 4, json!("b"))], Some("a")),
        // 不在 Herdr 裡的不算；空的標籤也不算。
        (vec![("t1", 1, Value::Null), ("t2", 2, Value::Null), ("t3", 3, json!("b"))], Some("b")),
        (vec![("t1", 1, Value::Null), ("t2", 2, json!(""))], None),
        (vec![], None),
    ];
    for (terminals, expected) in cases {
        let terminals: Vec<Terminal> = terminals.into_iter().map(|(a, created, s)| in_space(a, created, s)).collect();
        assert_eq!(space(&terminals), expected, "{terminals:?}");
    }
}

#[cfg(unix)]
pub(crate) mod with_a_core {
    use super::*;
    use crate::link::fake_core::{eventually, FakeCore};
    use crate::tests::{listed, open, repo, Setup};

    pub(crate) fn display() -> Display {
        Display { bg: "#ffffff".into(), fg: "#000000".into(), cursor: "#0088ff".into(), cell: [8, 17] }
    }

    fn start(setup: &Setup, agent: &str, prompt: Option<&str>) -> Result<String, StartError> {
        let agent = Some(agent.to_string());
        let (project, prompt) = (setup.root.join("acme-web"), prompt.map(str::to_string));
        setup.herd.start(&Start { project, agent, prompt, folder: None, work: None, display: display() })
    }

    pub(crate) fn install(root: &Path, program: &str) {
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin").join(program), "").unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(root.join("bin").join(program), mode).unwrap();
    }

    /// 清單上有 `acme-web`、連上了假的核心，四種 agent 都裝了；開的終端機一律叫 `t9`。
    pub(crate) fn ready(terminals: impl FnOnce(&Path) -> Value) -> Setup {
        let setup = open(FakeCore::start(), |core, root| {
            listed(root, &[&repo(root, "acme-web")]);
            for program in ["claude", "codex", "pi", "agy"] {
                install(root, program);
            }
            core.set_terminals(terminals(root));
            core.answer("terminal.run", json!({ "address": "t9" }));
            for method in ["terminal.label", "terminal.kill", "terminal.rm"] {
                core.answer(method, json!({}));
            }
        });
        setup.state();
        setup
    }

    #[test]
    fn an_agent_is_started_in_the_project_and_then_told_its_address() {
        let setup = ready(|_| json!([]));
        assert_eq!(start(&setup, "codex", Some(PROMPT)), Ok("t9".to_string()));
        assert_eq!(
            setup.core.calls("terminal.run"),
            [json!({
                "argv": ["/bin/sh", "-lic", "exec \"$@\"", "speclink-herd", "codex", "--no-daemon", PROMPT],
                "env": {},
                "cwd": setup.root.join("acme-web"),
                "labels": { "flockbell.source": "speclink-herd", "speclink-herd.project": setup.root.join("acme-web") },
                "no_parent": true,
                "display": { "bg": "#ffffff", "fg": "#000000", "cursor": "#0088ff", "cell": [8, 17] },
            })]
        );
        let open = json!({ "flockbell.open": "speclink-herd://agent/t9" });
        assert_eq!(setup.core.calls("terminal.label"), [json!({ "terminal": "t9", "labels": open })]);
        let order = setup.core.methods_called();
        let at = |method: &str| order.iter().position(|called| called == method).unwrap();
        assert!(at("terminal.run") < at("terminal.label"));
    }

    #[test]
    fn a_conversation_that_can_be_named_has_its_own_number() {
        let setup = ready(|_| json!([]));
        for agent in ["claude", "claude", "pi", "antigravity", "terminal"] {
            start(&setup, agent, None).unwrap();
        }
        let runs = setup.core.calls("terminal.run");
        let session = |run: &Value| run["labels"]["speclink-herd.session"].as_str().map(str::to_string);
        for run in &runs[..3] {
            let session = session(run).unwrap();
            assert!(uuid::Uuid::parse_str(&session).is_ok(), "{session}");
            assert_eq!(run["argv"].as_array().unwrap().last().unwrap(), &json!(session));
        }
        assert_ne!(session(&runs[0]), session(&runs[1]));
        assert_eq!([session(&runs[3]), session(&runs[4])], [None, None]);
        assert_eq!(runs[4]["argv"], json!(["/bin/sh", "-l"]));
    }

    /// 一開好就帶著專案的標籤，立刻切到別的資料夾也不會從左欄消失。一般終端機也一樣。
    #[test]
    fn everything_that_is_opened_says_which_project_it_belongs_to() {
        let setup = ready(|_| json!([]));
        let web = setup.root.join("acme-web");
        for agent in ["claude", "antigravity", "terminal"] {
            start(&setup, agent, None).unwrap();
        }
        let runs = setup.core.calls("terminal.run");
        assert_eq!(runs.iter().map(|run| &run["labels"]["speclink-herd.project"]).collect::<Vec<_>>(), [&json!(web); 3]);

        let elsewhere = setup.root.join("playground");
        setup.core.set_terminals(json!([{ "address": "t9", "cwd": elsewhere, "labels": runs[2]["labels"] }]));
        eventually("在左欄", || setup.state().projects[0].rows.iter().any(|row| row.address == "t9" && row.away));
    }

    #[test]
    fn it_joins_the_space_its_project_has_in_herdr() {
        let setup = ready(|root| {
            let at = |address: &str, folder: &str, space: &str| {
                json!({ "address": address, "cwd": root.join(folder), "labels": { "herdr.space": space } })
            };
            json!([at("t1", "acme-web", "sp1"), at("t2", "elsewhere", "sp2"), at("t3", "elsewhere", "sp2")])
        });
        start(&setup, "codex", None).unwrap();
        assert_eq!(setup.core.calls("terminal.run")[0]["labels"]["herdr.space"], "sp1");
    }

    #[test]
    fn each_failure_is_told_apart() {
        // 資料夾不見了。
        let setup = ready(|_| json!([]));
        std::fs::remove_dir_all(setup.root.join("acme-web")).unwrap();
        assert_eq!(start(&setup, "codex", None), Err(StartError::FolderMissing));
        // 不在清單上的資料夾，不替任何人開。
        std::fs::create_dir(setup.root.join("other")).unwrap();
        let (project, agent) = (setup.root.join("other"), Some("terminal".to_string()));
        let other = Start { project, agent, prompt: None, folder: None, work: None, display: display() };
        assert_eq!(setup.herd.start(&other), Err(StartError::FolderMissing));

        // 沒有安裝，或不認得的 agent。
        let setup = ready(|root| {
            std::fs::remove_file(root.join("bin/pi")).unwrap();
            json!([])
        });
        assert_eq!(start(&setup, "pi", None), Err(StartError::NotInstalled));
        assert_eq!(start(&setup, "someone", None), Err(StartError::NotInstalled));
        assert_eq!(setup.core.calls("terminal.run").len(), 0);
        // 剛裝好的，不必重新打開 app。
        install(&setup.root, "pi");
        assert_eq!(start(&setup, "pi", None), Ok("t9".to_string()));

        // 核心拒絕。
        let setup = ready(|_| json!([]));
        setup.core.refuse_as("terminal.run", "spawn_failed");
        assert_eq!(start(&setup, "codex", None), Err(StartError::Failed { reason: "not now".to_string() }));

        // 沒有連上。
        let setup = ready(|_| json!([]));
        setup.core.stop();
        assert_eq!(start(&setup, "codex", None), Err(StartError::NotConnected));
        eventually("斷線", || setup.herd.state().connection.state != crate::link::ConnectionState::Connected);
    }

    #[test]
    fn an_agent_that_did_not_learn_its_address_is_still_running() {
        let setup = ready(|_| json!([]));
        setup.core.refuse("terminal.label");
        assert_eq!(start(&setup, "claude", None), Ok("t9".to_string()));
    }

    #[test]
    fn the_failures_have_the_shape_the_window_expects() {
        let shape = |error: StartError| serde_json::to_value(error).unwrap();
        assert_eq!(shape(StartError::FolderMissing), json!({ "kind": "folderMissing" }));
        assert_eq!(shape(StartError::Failed { reason: "no".into() }), json!({ "kind": "failed", "reason": "no" }));
    }

    fn default(setup: &Setup) -> Result<String, StartError> {
        let project = setup.root.join("acme-web");
        setup.herd.start(&Start { project, agent: None, prompt: None, folder: None, work: None, display: display() })
    }

    fn last_argv(setup: &Setup) -> Value {
        setup.core.calls("terminal.run").last().unwrap()["argv"].clone()
    }

    #[test]
    fn without_a_choice_the_default_is_started() {
        let setup = ready(|_| json!([]));
        default(&setup).unwrap();
        assert_eq!(last_argv(&setup)[4], "claude");
        assert_eq!(setup.herd.set_default_agent("codex").unwrap().default.as_deref(), Some("codex"));
        default(&setup).unwrap();
        assert_eq!(last_argv(&setup)[4], "codex");

        // 都沒有安裝；剛裝好一種之後就開得了。
        let setup = ready(|root| {
            std::fs::remove_dir_all(root.join("bin")).unwrap();
            json!([])
        });
        assert_eq!(default(&setup), Err(StartError::NotInstalled));
        install(&setup.root, "pi");
        default(&setup).unwrap();
        assert_eq!(last_argv(&setup)[4], "pi");
    }

    #[test]
    fn an_own_agent_runs_its_line_in_the_project() {
        let setup = ready(|_| json!([]));
        let own = setup.herd.add_custom_agent("審查員", "claude --model opus").unwrap().custom.remove(0);
        start(&setup, &own.id, None).unwrap();
        let run = setup.core.calls("terminal.run").remove(0);
        assert_eq!(run["argv"], json!(["/bin/sh", "-lic", "claude --model opus"]));
        let project = setup.root.join("acme-web");
        assert_eq!(run["labels"], json!({ "flockbell.source": "speclink-herd", "speclink-herd.project": project }));

        assert_eq!(setup.herd.remove_custom_agent(&own.id).unwrap().custom, []);
        assert_eq!(start(&setup, &own.id, None), Err(StartError::NotInstalled));
    }

    /// 那一句要由使用者看過再送，所以開的時候不帶任何指令。
    #[test]
    fn a_lead_opens_with_nothing_sent() {
        let setup = ready(|root| {
            let skill = root.join("acme-web/.claude/skills/speclink-apply");
            std::fs::create_dir_all(&skill).unwrap();
            std::fs::write(skill.join("SKILL.md"), "").unwrap();
            json!([])
        });
        let work = crate::work::StepWork { lead: true, ..Default::default() };
        let (project, agent) = (setup.root.join("acme-web"), Some("claude".to_string()));
        setup.herd.start(&Start { project, agent, prompt: None, folder: None, work: Some(work), display: display() }).unwrap();
        let run = setup.core.calls("terminal.run").remove(0);
        let session = &run["labels"]["speclink-herd.session"];
        assert_eq!(run["argv"].as_array().unwrap()[4..], [json!("claude"), json!("--session-id"), session.clone()]);
        assert_eq!(
            run["labels"],
            json!({
                "flockbell.source": "speclink-herd",
                "speclink-herd.project": setup.root.join("acme-web"),
                "speclink-herd.session": session,
                "speclink.skill": "herdr-speclink-lead",
            })
        );
        assert!(setup.core.calls("terminal.send").is_empty());
    }

    /// 網址可能在視窗準備好之前就來了，所以先留著，等前端來拿。
    #[test]
    fn an_agent_that_was_asked_for_waits_until_the_window_takes_it() {
        let setup = ready(|_| json!([]));
        assert_eq!(setup.herd.asked(), None);
        assert_eq!(setup.herd.ask("speclink-herd://agent/t17p"), Some("t17p".to_string()));
        assert_eq!(setup.herd.ask("speclink-herd://agent/../t18k"), None);
        assert_eq!(setup.herd.asked(), Some("t17p".to_string()));
        assert_eq!(setup.herd.asked(), None);
        assert!(setup.core.methods_called().iter().all(|method| !["terminal.run", "terminal.kill"].contains(&&**method)));
    }

    /// 安裝說明用打開終端機連結的同一個函式開。
    #[test]
    fn the_install_pages_can_be_opened() {
        for kind in AgentKind::ALL {
            assert!(crate::web_address(differences(kind).install).is_ok(), "{kind:?}");
        }
    }

    /// 看的是它怎麼結束的，不是在不在左欄：移出專案、使用者關掉或自己離開的，都不是沒有開起來。
    #[test]
    fn only_a_program_that_ended_with_an_error_failed_to_start() {
        let cases = [
            (json!({ "state": "finished", "reason": "exited", "exit_code": 127 }), true),
            (json!({ "state": "finished", "reason": "exited", "exit_code": 0 }), false),
            (json!({ "state": "finished", "reason": "killed", "exit_code": 129 }), false),
            (json!({ "state": "finished", "reason": "server_stop", "exit_code": null }), false),
            (json!({ "state": "live", "reason": null, "exit_code": null }), false),
        ];
        for (terminal, failed) in cases {
            let setup = ready(|_| json!([]));
            setup.core.answer("terminal.get", terminal.clone());
            let began = std::time::Instant::now();
            assert_eq!(setup.herd.failed_to_start("t18k"), failed, "{terminal}");
            assert!(began.elapsed().as_millis() >= 100, "要等一下才看得出來");
            assert_eq!(setup.core.calls("terminal.get"), [json!({ "terminal": "t18k" })]);
        }
        // 已經從 hc 移除。
        let setup = ready(|_| json!([]));
        setup.core.refuse_as("terminal.get", "not_found");
        assert!(!setup.herd.failed_to_start("t18k"));
    }

    #[test]
    fn the_list_has_the_shape_the_window_expects() {
        let setup = ready(|root| {
            std::fs::remove_file(root.join("bin/codex")).unwrap();
            json!([])
        });
        let list = setup.herd.set_agent_hidden(Pi, true).unwrap();
        assert_eq!(setup.herd.agents(false), list);
        assert_eq!(
            serde_json::to_value(list).unwrap(),
            json!({
                "agents": [
                    { "id": "claude", "installed": true, "skills": "/speclink-", "hidden": false,
                      "install": "https://code.claude.com/docs/en/setup",
                      "model": null, "effort": null,
                      "efforts": ["low", "medium", "high", "xhigh", "max"] },
                    { "id": "codex", "installed": false, "skills": "$speclink-", "hidden": false,
                      "install": "https://developers.openai.com/codex/cli",
                      "model": null, "effort": null,
                      "efforts": ["low", "medium", "high", "xhigh", "max", "ultra", "persistent"] },
                    { "id": "antigravity", "installed": true, "skills": null, "hidden": false,
                      "install": "https://antigravity.google/docs/cli",
                      "model": null, "effort": null,
                      "efforts": ["none", "low", "medium", "high", "xhigh", "max"] },
                    { "id": "pi", "installed": true, "skills": "/skill:speclink-", "hidden": true,
                      "install": "https://pi.dev/docs/latest/quickstart",
                      "model": null, "effort": null,
                      "efforts": ["off", "minimal", "low", "medium", "high", "xhigh", "max"] },
                ],
                "custom": [],
                "default": "claude",
            })
        );
        assert_eq!(setup.herd.set_agent_hidden(Claude, true), Err("error.defaultStays".to_string()));
    }
}

#[test]
fn an_address_leads_to_one_agent_and_nothing_else() {
    for (url, agent) in [("speclink-herd://agent/t17p", "t17p"), ("speclink-herd://agent/t9", "t9")] {
        assert_eq!(agent_at(url), Some(agent), "{url}");
        assert_eq!(url_of(agent), url);
    }
    for url in [
        "speclink-herd://agent/",
        "speclink-herd://agent/t",
        "speclink-herd://agent",
        "speclink-herd://close/t17p",
        "speclink-herd://agent.example.com/t17p",
        "speclink-herd://user@agent/t17p",
        "speclink://agent/t17p",
        "https://agent/t17p",
        "speclink-herd://agent/../t17p",
        "speclink-herd://agent/t17p/",
        "speclink-herd://agent/t17p/close",
        "speclink-herd://agent/t17p?confirmed=true",
        "speclink-herd://agent/t17p#x",
        "speclink-herd://agent/%7417p",
        "speclink-herd://agent/mac/t17p",
        "speclink-herd://agent/x17p",
        "speclink-herd://agent/t17p t18k",
        "speclink-herd://agent/t１７",
        "speclink-herd://agent/t1234567890123456",
        "",
    ] {
        assert_eq!(agent_at(url), None, "{url}");
    }
}
