use std::path::Path;

use serde_json::{json, Value};

use super::*;
use crate::launch::{efforts, resume_args, start_args};
use crate::settings::SettingsFile;
use AgentKind::{Antigravity, Claude, Codex, Pi};

const SESSION: &str = "0e3f1f0a-1111-4222-8333-944455566677";
const PROMPT: &str = "/speclink-discuss --model haiku";

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn choice(model: Option<&str>, effort: Option<&str>) -> ModelChoice {
    ModelChoice { model: model.map(str::to_string), effort: effort.map(str::to_string) }
}

/// 設計 D1 的表：固定的參數、模型、思考程度「高」，最後才是第一個指令。
#[test]
fn a_new_agent_gets_only_what_was_chosen() {
    let codex_effort = "model_reasoning_effort=\"high\"";
    let cases = [
        (Claude, vec!["--session-id", SESSION], ["--model", "opus"], ["--effort", "high"], vec![PROMPT]),
        (Codex, vec!["--no-daemon"], ["-m", "gpt-6-luna"], ["-c", codex_effort], vec![PROMPT]),
        (Pi, vec!["--session-id", SESSION], ["--model", "anthropic/opus"], ["--thinking", "high"], vec![PROMPT]),
        (Antigravity, vec![], ["--model", "gemini-helium"], ["--effort", "high"], vec!["--prompt-interactive", PROMPT]),
    ];
    for (kind, before, model, effort, prompt) in cases {
        for (has_model, has_effort) in [(false, false), (true, false), (false, true), (true, true)] {
            let chosen = choice(has_model.then_some(model[1]), has_effort.then_some("high"));
            let mut expected = before.clone();
            expected.extend(model.iter().filter(|_| has_model));
            expected.extend(effort.iter().filter(|_| has_effort));
            assert_eq!(start_args(kind, SESSION, &chosen, None), expected, "{kind:?} {chosen:?}");
            expected.extend(&prompt);
            assert_eq!(start_args(kind, SESSION, &chosen, Some(PROMPT)), expected, "{kind:?} {chosen:?}");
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
    let cases: [(AgentKind, &[&str], &[&str]); 9] = [
        (Claude, &["claude", "--model", "opus", "--effort", "high", PROMPT], &["--model", "opus", "--effort", "high"]),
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
    }
}

fn settings(agents: Value) -> (tempfile::TempDir, SettingsFile) {
    let folder = tempfile::tempdir().unwrap();
    let file = json!({ "version": 1, "agents": agents });
    std::fs::write(folder.path().join("settings.json"), file.to_string()).unwrap();
    let settings = SettingsFile::open(folder.path());
    assert_eq!(settings.view().backup, None);
    (folder, settings)
}

fn saved_models(folder: &Path) -> Value {
    let file = std::fs::read(folder.join("settings.json")).unwrap();
    serde_json::from_slice::<Value>(&file).unwrap()["agents"]["models"].clone()
}

#[test]
fn settings_from_before_models_could_be_chosen_use_the_defaults_of_the_agents() {
    let (_folder, settings) = settings(json!({ "default": "codex", "hidden": ["pi"], "custom": [] }));
    let choices = settings.read().agents;
    assert_eq!(choices.default, "codex");
    assert_eq!(AgentKind::ALL.map(|kind| choices.model(kind)), [(); 4].map(|()| ModelChoice::default()));
}

/// 較新的版本多了一種 agent 或一個值，或使用者手改過：留在檔案裡，但不使用。
#[test]
fn what_is_not_understood_stays_in_the_file_and_is_not_used() {
    let before = json!({
        "claude": { "model": "--dangerously-skip-permissions", "effort": "high" },
        "codex": { "model": "gpt-6-luna", "effort": "beyond" },
        "gemini": { "model": "neon", "later": true },
    });
    let (folder, settings) = settings(json!({ "models": before }));
    let choices = settings.read().agents;
    assert_eq!(choices.model(Claude), choice(None, Some("high")));
    assert_eq!(choices.model(Codex), choice(Some("gpt-6-luna"), None));
    let args = start_args(Claude, SESSION, &choices.models["claude"], None);
    assert_eq!(args, ["--session-id", SESSION, "--effort", "high"]);

    settings.change(|settings| settings.agents.choose_model(Pi, Some("anthropic/opus"), None)).unwrap().unwrap();
    let mut after = before;
    after["pi"] = json!({ "model": "anthropic/opus" });
    assert_eq!(saved_models(folder.path()), after);
}

#[test]
fn each_agent_has_its_own_choice_and_the_default_leaves_nothing_behind() {
    let (folder, settings) = settings(json!({}));
    let choose =
        |kind, model, effort| settings.change(|settings| settings.agents.choose_model(kind, model, effort)).unwrap();
    choose(Claude, Some("opus"), Some("high")).unwrap();
    assert_eq!(saved_models(folder.path()), json!({ "claude": { "model": "opus", "effort": "high" } }));
    let reopened = SettingsFile::open(folder.path()).read().agents;
    assert_eq!(reopened.model(Claude), choice(Some("opus"), Some("high")));
    assert_eq!(reopened.model(Codex), ModelChoice::default());

    choose(Claude, None, Some("high")).unwrap();
    assert_eq!(saved_models(folder.path()), json!({ "claude": { "effort": "high" } }));
    assert_eq!(choose(Claude, None, Some("off")), Err("error.effort".to_string()));
    assert_eq!(saved_models(folder.path()), json!({ "claude": { "effort": "high" } }));
    choose(Claude, None, None).unwrap();
    assert_eq!(saved_models(folder.path()), json!({}));
}

#[cfg(unix)]
mod with_a_core {
    use super::*;
    use crate::close::Closing;
    use crate::launch::tests::with_a_core::{display, ready};
    use crate::launch::Start;
    use crate::tests::Setup;

    fn start(setup: &Setup, agent: Option<&str>, prompt: Option<&str>) -> Vec<String> {
        let (agent, prompt) = (agent.map(str::to_string), prompt.map(str::to_string));
        let project = setup.root.join("acme-web");
        setup.herd.start(&Start { project, agent, prompt, display: display() }).unwrap();
        last_argv(setup)
    }

    /// 交給 hc 的指令裡，`exec "$@"` 之後的部分。
    fn last_argv(setup: &Setup) -> Vec<String> {
        let run = setup.core.calls("terminal.run").pop().unwrap();
        run["argv"].as_array().unwrap()[4..].iter().map(|part| part.as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn every_new_agent_uses_the_choice_and_the_others_do_not() {
        let setup = ready(|_| json!([]));
        setup.herd.set_agent_model(Pi, Some("anthropic/opus"), None).unwrap();
        let list = setup.herd.set_agent_model(Claude, Some("opus"), Some("high")).unwrap();
        assert_eq!(setup.herd.agents(false), list);
        let known = serde_json::to_value(&list.agents).unwrap();
        assert_eq!([&known[0]["model"], &known[0]["effort"]], ["opus", "high"]);
        assert_eq!([&known[1]["model"], &known[1]["effort"]], [&Value::Null, &Value::Null]);
        assert_eq!(known[0]["efforts"], json!(["low", "medium", "high", "xhigh", "max"]));

        // 從看板開工：預設的 agent，帶上第一個指令。
        let claude = start(&setup, None, Some("/speclink-apply bulk-export"));
        assert_eq!(claude[3..], ["--model", "opus", "--effort", "high", "/speclink-apply bulk-export"]);
        assert_eq!(start(&setup, Some("pi"), None)[3..], ["--model", "anthropic/opus"]);
        assert_eq!(start(&setup, Some("codex"), None), ["codex", "--no-daemon"]);
    }

    #[test]
    fn a_choice_that_cannot_be_used_or_saved_changes_nothing() {
        let setup = ready(|_| json!([]));
        let before = setup.herd.set_agent_model(Claude, Some("opus"), None).unwrap();
        assert_eq!(setup.herd.set_agent_model(Claude, Some("--help"), None), Err("error.modelName".to_string()));
        assert_eq!(setup.herd.set_agent_model(Claude, Some("sonnet"), Some("off")), Err("error.effort".to_string()));
        let file = setup.root.join("settings/settings.json");
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert_eq!(
            setup.herd.set_agent_model(Claude, Some("sonnet"), None),
            Err("error.settingsUnreadable".to_string())
        );
        assert_eq!(setup.herd.agents(false), before);
    }

    /// 關掉說過話的 `t18k` 再重新打開，回傳交給 hc 的指令。
    fn reopen(setup: &Setup, terminal: Value) -> Vec<String> {
        setup.core.set_terminals(json!([terminal]));
        let listed = || setup.state().projects[0].rows.iter().any(|row| row.address == "t18k");
        crate::link::fake_core::eventually("在清單上", listed);
        setup.herd.close(&[Closing { address: "t18k".to_string(), seen_state: None }], true);
        setup.herd.reopen(&setup.root.join("acme-web"), &display()).unwrap();
        last_argv(setup)
    }

    #[test]
    fn a_choice_made_later_is_for_new_agents_only() {
        let setup = ready(|_| json!([]));
        setup.herd.set_agent_model(Claude, Some("opus"), None).unwrap();
        let first = start(&setup, Some("claude"), None);
        setup.herd.set_agent_model(Claude, Some("sonnet"), Some("low")).unwrap();
        let (folder, session) = (setup.root.join("acme-web"), first[2].clone());
        let again = reopen(
            &setup,
            json!({
                "address": "t18k", "cwd": folder, "turn": 3, "labels": { "speclink-herd.session": session },
                "foreground": { "name": "claude", "argv": first, "cwd": folder },
                "status": { "state": "done", "app": "claude-code" },
            }),
        );
        assert_eq!(again, ["claude", "--resume", &session, "--model", "opus"]);
        assert_eq!(start(&setup, Some("claude"), None)[3..], ["--model", "sonnet", "--effort", "low"]);
    }

    /// Pi 開起來之後會蓋掉自己的參數，只有開終端機時的指令還看得到（2026-12-25 實測）。
    #[test]
    fn pi_goes_back_with_its_model_although_it_hides_its_arguments() {
        for turn in [0, 3] {
            let setup = ready(|_| json!([]));
            setup.herd.set_agent_model(Pi, Some("anthropic/opus"), Some("high")).unwrap();
            let first = start(&setup, Some("pi"), None);
            setup.herd.set_agent_model(Pi, None, None).unwrap();
            let folder = setup.root.join("acme-web");
            let again = reopen(
                &setup,
                json!({
                    "address": "t18k", "cwd": folder, "turn": turn, "labels": { "speclink-herd.session": first[2] },
                    "argv": setup.core.calls("terminal.run")[0]["argv"],
                    "foreground": { "name": "node", "argv": ["pi", "", "", "", "", "", ""], "cwd": folder },
                    "status": { "state": "idle", "app": "pi" },
                }),
            );
            assert_eq!(again, first, "{turn}");
        }
    }
}

#[test]
fn a_name_can_be_typed_but_not_another_argument() {
    let mut choices = crate::settings::AgentChoices::default();
    let longest = "模".repeat(200);
    for name in ["claude-next-preview", "anthropic/claude-opus-4-5:high", "opus[1m]", &longest] {
        assert_eq!(choices.choose_model(Claude, Some(name), None), Ok(()), "{name}");
        assert_eq!(choices.model(Claude), choice(Some(name), None));
    }
    let too_long = "模".repeat(201);
    for name in
        ["--dangerously-skip-permissions", "-m", "opus --help", " opus", "opus\n", "o\u{3000}pus", "o\0", &too_long]
    {
        assert_eq!(choices.choose_model(Claude, Some(name), None), Err("error.modelName".to_string()), "{name:?}");
        assert_eq!(choices.model(Claude), choice(Some(&longest), None), "原本的選擇不變");
    }
    // 空白的是照 agent 的預設。
    assert_eq!(choices.choose_model(Claude, Some(" \t"), Some("low")), Ok(()));
    assert_eq!(choices.model(Claude), choice(None, Some("low")));
}

/// 以假的執行檔回答；不執行這台電腦上真的 agent。
#[cfg(unix)]
mod asking {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::time::Instant;

    use super::*;

    /// 正常的情況遠小於它。
    const TIMEOUT: Duration = Duration::from_secs(20);

    /// 一台假的電腦：`bin` 裡的 agent，以及只在那裡找程式的登入 shell。
    struct Computer {
        folder: tempfile::TempDir,
        shell: PathBuf,
    }

    impl Computer {
        /// `profile` 是使用者的 shell 設定檔。
        fn new(profile: &str) -> Self {
            let folder = tempfile::tempdir().unwrap();
            let mut computer = Computer { shell: folder.path().join("zsh"), folder };
            // 收到的是 `-lic`、`exec "$@"` 與一個名稱，後面才是 agent 和它的參數。
            let path = computer.folder.path().join("bin");
            let body =
                format!("[ \"$1\" = -lic ] || exit 9\nshift 3\n{profile}\nPATH='{}'\nexec \"$@\"", path.display());
            computer.shell = computer.program("zsh", &body);
            computer
        }

        fn program(&self, name: &str, body: &str) -> PathBuf {
            let file = self.folder.path().join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            file
        }

        fn ask(&self, kind: AgentKind, timeout: Duration) -> Option<Vec<Model>> {
            super::ask(kind, &Shell { program: &self.shell, path: &[] }, timeout)
        }

        /// 這種 agent 收到列出模型的參數時印出 `said`；收到別的就失敗。
        fn answers(&self, kind: AgentKind, said: &str) -> Option<Vec<Model>> {
            let (program, args) = match kind {
                Codex => ("codex", "debug models"),
                Pi => ("pi", "--list-models"),
                Antigravity => ("agy", "models"),
                Claude => ("claude", "none"),
            };
            fs::write(self.folder.path().join("said"), said).unwrap();
            let said = self.folder.path().join("said");
            self.program(&format!("bin/{program}"), &format!("[ \"$*\" = '{args}' ] && /bin/cat '{}'", said.display()));
            self.ask(kind, TIMEOUT)
        }
    }

    fn model(id: &str, name: &str, efforts: Option<&[&str]>) -> Model {
        Model { id: id.to_string(), name: name.to_string(), efforts: efforts.map(strings) }
    }

    /// 2026-12-25 的 `codex debug models`，只留用得到的欄位與兩個用不到的。
    fn codex_says() -> Value {
        let levels = |all: &[&str]| -> Vec<Value> {
            all.iter().map(|one| json!({ "effort": one, "description": "…" })).collect()
        };
        json!({ "models": [
            { "slug": "gpt-6.3-astra", "display_name": "GPT-6.3-Astra", "visibility": "list", "priority": 1,
              "supported_reasoning_levels": levels(&["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]) },
            { "slug": "gpt-6-luna", "display_name": "GPT-6-Luna", "visibility": "list", "base_instructions": "{\n}",
              "supported_reasoning_levels": levels(&["low", "medium", "high", "xhigh", "max"]) },
            { "slug": "codex-auto-review", "display_name": "Codex Auto Review", "visibility": "hide",
              "supported_reasoning_levels": levels(&["low"]) },
        ] })
    }

    const AGY_SAYS: &str = "gemini-4-neon-high\tGemini Neon (High)\nclaude-opus-5-5-low\tClaude Opus 5.5 (Low)\n";

    /// 登入之後的 `pi --list-models`（1.5.0）。
    const PI_SAYS: &str = "\
provider    model              context  max-out  thinking  images
anthropic   claude-opus-4-5    200K     64K      yes       yes   
openrouter  qwen/qwen3-coder   262.1K   65.5K    no        no    
";

    const PI_SAYS_WITHOUT_A_LOGIN: &str = "\
No models available. Use /login to log into a provider via OAuth or API key. See:
  /opt/homebrew/lib/node_modules/@earendil-works/pi-coding-agent/docs/providers.md
";

    #[test]
    fn each_agent_says_which_models_it_has() {
        let computer = Computer::new("");
        let codex = [
            model(
                "gpt-6.3-astra",
                "GPT-6.3-Astra",
                Some(&["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]),
            ),
            model("gpt-6-luna", "GPT-6-Luna", Some(&["low", "medium", "high", "xhigh", "max"])),
        ];
        // 一行，或排版過的。
        for said in [codex_says().to_string(), format!("{:#}", codex_says())] {
            assert_eq!(computer.answers(Codex, &said).unwrap(), codex);
        }
        let agy = [
            model("gemini-4-neon-high", "Gemini Neon (High)", None),
            model("claude-opus-5-5-low", "Claude Opus 5.5 (Low)", None),
        ];
        let pi = [
            model("anthropic/claude-opus-4-5", "anthropic/claude-opus-4-5", None),
            // 不會思考的模型沒有思考程度可以選。
            model("openrouter/qwen/qwen3-coder", "openrouter/qwen/qwen3-coder", Some(&[])),
        ];
        for (kind, said, expected) in [(Antigravity, AGY_SAYS, &agy), (Pi, PI_SAYS, &pi)] {
            assert_eq!(computer.answers(kind, said).unwrap(), expected);
            assert_eq!(computer.answers(kind, &said.replace('\n', "\r\n")).unwrap(), expected, "Windows 的換行");
        }
    }

    /// Claude Code 沒有列出模型的指令，不執行它。
    #[test]
    fn claude_code_offers_its_public_names() {
        let computer = Computer::new("echo ran > \"${0%/*}/ran\"");
        let aliases = ["fable", "opus", "sonnet", "haiku"].map(|name| model(name, name, None));
        assert_eq!(computer.ask(Claude, TIMEOUT).unwrap(), aliases);
        assert!(!computer.folder.path().join("ran").exists());
    }

    #[test]
    fn a_line_that_is_not_understood_is_left_out() {
        let computer = Computer::new("echo '{ 歡迎回來 }'; echo; echo 'a b c'");
        let mut codex = codex_says();
        codex["models"][0] = json!({ "slug": 6 });
        codex["models"][2] = json!({ "slug": "--yolo", "visibility": "list" });
        codex["models"][1]["supported_reasoning_levels"] = json!([{ "effort": "low" }, { "effort": "beyond" }]);
        assert_eq!(
            computer.answers(Codex, &codex.to_string()).unwrap(),
            [model("gpt-6-luna", "GPT-6-Luna", Some(&["low"]))]
        );
        // 沒有寫顯示的名稱與思考程度。
        let bare = json!({ "models": [{ "slug": "o9" }] }).to_string();
        assert_eq!(computer.answers(Codex, &bare).unwrap(), [model("o9", "o9", None)]);

        let agy = format!("Fetching models…\n--yolo\tYolo\ntwo words\tTwo\n{AGY_SAYS}");
        assert_eq!(computer.answers(Antigravity, &agy).unwrap().len(), 2);
        let pi = format!("{PI_SAYS}anthropic  claude-next  1M  64K  maybe  yes\nanthropic  short\n");
        assert_eq!(computer.answers(Pi, &pi).unwrap().len(), 2);
    }

    #[test]
    fn nothing_that_is_understood_means_there_is_no_list() {
        let computer = Computer::new("echo hello");
        assert_eq!(computer.answers(Pi, PI_SAYS_WITHOUT_A_LOGIN), None);
        assert_eq!(computer.answers(Codex, r#"{ "models": [] }"#), None);
        for kind in [Codex, Pi, Antigravity] {
            for said in ["", "error: not logged in\n", "{ \"models\": [{ \"slug\"", "\0\u{fffd}\t"] {
                assert_eq!(computer.answers(kind, said), None, "{kind:?} {said:?}");
            }
        }
        // 沒有安裝。
        assert_eq!(Computer::new("").ask(Codex, TIMEOUT), None);
        let missing = Shell { program: Path::new("/nowhere/zsh"), path: &[] };
        assert_eq!(super::ask(Codex, &missing, TIMEOUT), None);
    }

    /// 金鑰可能只寫在 shell 的設定檔裡，沒有它就列不出模型；和開 agent 時的環境相同。
    #[test]
    fn it_is_asked_in_the_environment_it_is_started_in() {
        let computer = Computer::new("export PI_TOKEN=secret");
        computer.program("bin/pi", &format!("[ \"$PI_TOKEN\" = secret ] && /bin/cat <<'END'\n{PI_SAYS}END"));
        assert_eq!(computer.ask(Pi, TIMEOUT).unwrap().len(), 2);
    }

    /// 設定檔開的背景程式會一直佔著輸出，等不到檔案結尾。
    #[test]
    fn a_program_left_running_by_the_profile_does_not_hold_up_the_answer() {
        let computer = Computer::new("/bin/sleep 30 &");
        let began = Instant::now();
        assert_eq!(computer.answers(Antigravity, AGY_SAYS).unwrap().len(), 2);
        assert!(began.elapsed() < TIMEOUT, "{:?}", began.elapsed());
    }

    #[test]
    fn an_agent_that_does_not_answer_is_given_up_and_ended() {
        let computer = Computer::new("");
        let pid = computer.folder.path().join("pid");
        let file = pid.display();
        let body = format!("/bin/cat <<'END'\n{AGY_SAYS}END\n/bin/sleep 60 &\necho $! > '{file}.new'; /bin/mv '{file}.new' '{file}'\nwait");
        computer.program("bin/agy", &body);
        // 電腦很忙時，它可能還沒執行到那裡就逾時了。
        let mut patience = Duration::from_millis(500);
        while !pid.exists() {
            assert_eq!(computer.ask(Antigravity, patience), None);
            patience *= 2;
        }
        // 連同它開的程式一起結束。
        let pid = fs::read_to_string(pid).unwrap();
        let running =
            || Command::new("/bin/kill").args(["-0", pid.trim()]).stderr(Stdio::null()).status().unwrap().success();
        crate::link::fake_core::eventually("結束", || !running());
    }

    #[test]
    fn the_list_has_the_shape_the_window_expects() {
        let models = Some(vec![model("o9", "O9", Some(&["low"])), model("opus", "opus", None)]);
        let shape = |models| serde_json::to_value(ModelList { models }).unwrap();
        let expected = json!([{ "id": "o9", "name": "O9", "efforts": ["low"] }, { "id": "opus", "name": "opus" }]);
        assert_eq!(shape(models), json!({ "models": expected }));
        assert_eq!(shape(None), json!({ "models": null }));
        let setup = crate::launch::tests::with_a_core::ready(|_| json!([]));
        assert_eq!(setup.herd.models(Claude).models.unwrap()[1], model("opus", "opus", None));
    }
}
