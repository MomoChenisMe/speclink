use std::path::Path;

use serde_json::{json, Value};

use super::*;
use crate::launch::tests::{choice, strings};
use crate::settings::SettingsFile;
use AgentKind::{Antigravity, Claude, Codex, Pi};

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

    settings
        .change(|settings| settings.agents.choose_model(Pi, choice(Some("anthropic/opus"), None)))
        .unwrap()
        .unwrap();
    let mut after = before;
    after["pi"] = json!({ "model": "anthropic/opus" });
    assert_eq!(saved_models(folder.path()), after);
}

/// 一筆讀不懂不能讓整份設定回到預設值：裡面還有使用者同意過什麼、自己加的 agent。
#[test]
fn a_choice_that_cannot_be_read_leaves_the_other_settings_alone() {
    for odd in [json!("opus"), json!(null), json!({ "model": "opus", "effort": 3 })] {
        let mut models = json!({ "claude": odd, "codex": { "model": "gpt-6-luna" } });
        let (folder, settings) = settings(json!({ "default": "codex", "models": models }));
        let choices = settings.read().agents;
        assert_eq!(choices.default, "codex", "{odd}");
        assert_eq!(choices.model(Claude), ModelChoice::default(), "{odd}");
        assert_eq!(choices.model(Codex), choice(Some("gpt-6-luna"), None));

        settings.change(|settings| settings.agents.choose_model(Codex, choice(None, Some("low")))).unwrap().unwrap();
        models["codex"] = json!({ "effort": "low" });
        assert_eq!(saved_models(folder.path()), models);
    }
    let (_folder, settings) = settings(json!({ "default": "codex", "models": 3 }));
    assert_eq!(settings.read().agents.default, "codex");
}

#[test]
fn each_agent_has_its_own_choice_and_the_default_leaves_nothing_behind() {
    let (folder, settings) = settings(json!({}));
    let choose = |kind, model, effort| {
        settings.change(|settings| settings.agents.choose_model(kind, choice(model, effort))).unwrap()
    };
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
        setup.herd.start(&Start { project, agent, prompt, folder: None, work: None, display: display() }).unwrap();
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
        setup.herd.set_agent_model(Pi, choice(Some("anthropic/opus"), None)).unwrap();
        let list = setup.herd.set_agent_model(Claude, choice(Some("opus"), Some("high"))).unwrap();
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
        let before = setup.herd.set_agent_model(Claude, choice(Some("opus"), None)).unwrap();
        assert_eq!(
            setup.herd.set_agent_model(Claude, choice(Some("--help"), None)),
            Err("error.modelName".to_string())
        );
        assert_eq!(
            setup.herd.set_agent_model(Claude, choice(Some("sonnet"), Some("off"))),
            Err("error.effort".to_string())
        );
        let file = setup.root.join("settings/settings.json");
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert_eq!(
            setup.herd.set_agent_model(Claude, choice(Some("sonnet"), None)),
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
        setup.herd.set_agent_model(Claude, choice(Some("opus"), None)).unwrap();
        let first = start(&setup, Some("claude"), None);
        setup.herd.set_agent_model(Claude, choice(Some("sonnet"), Some("low"))).unwrap();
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
            setup.herd.set_agent_model(Pi, choice(Some("anthropic/opus"), Some("high"))).unwrap();
            let first = start(&setup, Some("pi"), None);
            setup.herd.set_agent_model(Pi, choice(None, None)).unwrap();
            let folder = setup.root.join("acme-web");
            let again = reopen(
                &setup,
                json!({
                    "address": "t18k", "cwd": folder, "turn": turn, "labels": { "speclink-herd.session": first[2] },
                    "argv": setup.core.calls("terminal.run")[0]["argv"], "pid": 7,
                    "foreground": { "name": "node", "argv": ["pi", "", "", "", "", "", ""], "cwd": folder, "pid": 7 },
                    "status": { "state": "idle", "app": "pi" },
                }),
            );
            assert_eq!(again, first, "{turn}");
        }
    }

    /// Herdr 開的終端機在 agent 結束後留下 shell。使用者再執行別的時，開的時候的指令是前一個的。
    #[test]
    fn the_model_of_an_agent_that_ended_is_not_given_to_the_next_one() {
        let cases: [(&str, &[&str], &[&str]); 3] = [
            ("codex", &["codex"], &["codex", "resume", "--no-daemon"]),
            ("claude-code", &["claude"], &["claude", "--resume"]),
            ("claude-code", &["claude", "--model", "sonnet"], &["claude", "--resume", "--model", "sonnet"]),
        ];
        for (app, running, expected) in cases {
            // 較舊的 hc 不說是哪一個程式時，也不猜。
            for (first, now) in [(json!(7), json!(8)), (Value::Null, Value::Null)] {
                let setup = ready(|_| json!([]));
                let folder = setup.root.join("acme-web");
                let left = "\"$@\"; exec \"$0\" -li";
                let again = reopen(
                    &setup,
                    json!({
                        "address": "t18k", "cwd": folder, "turn": 3, "pid": first,
                        "argv": ["/bin/zsh", "-lic", left, "/bin/zsh", "claude", "--model", "opus", "--effort", "max"],
                        "foreground": { "name": running[0], "argv": running, "cwd": folder, "pid": now },
                        "status": { "state": "idle", "app": app },
                    }),
                );
                assert_eq!(again, expected, "{running:?}");
            }
        }
    }

    /// 名稱不存在時，Pi 一開就以錯誤結束（2026-12-25 實測）。使用者可能只是打錯字，不替他改掉。
    #[test]
    fn a_choice_that_an_agent_does_not_know_is_kept() {
        let setup = ready(|_| json!([]));
        let list = setup.herd.set_agent_model(Pi, choice(Some("no-such-model"), None)).unwrap();
        assert_eq!(start(&setup, Some("pi"), None)[3..], ["--model", "no-such-model"]);
        setup.core.answer("terminal.get", json!({ "state": "finished", "reason": "exited", "exit_code": 1 }));
        assert!(setup.herd.failed_to_start("t9"));
        assert_eq!(setup.herd.agents(false), list);
        assert_eq!(start(&setup, Some("pi"), None)[3..], ["--model", "no-such-model"]);
    }
}

#[test]
fn a_name_can_be_typed_but_not_another_argument() {
    let mut choices = crate::settings::AgentChoices::default();
    let longest = "模".repeat(200);
    for name in ["claude-next-preview", "anthropic/claude-opus-4-5:high", "opus[1m]", &longest] {
        assert_eq!(choices.choose_model(Claude, choice(Some(name), None)), Ok(()), "{name}");
        assert_eq!(choices.model(Claude), choice(Some(name), None));
    }
    let too_long = "模".repeat(201);
    for name in
        ["--dangerously-skip-permissions", "-m", "opus --help", " opus", "opus\n", "o\u{3000}pus", "o\0", &too_long]
    {
        assert_eq!(
            choices.choose_model(Claude, choice(Some(name), None)),
            Err("error.modelName".to_string()),
            "{name:?}"
        );
        assert_eq!(choices.model(Claude), choice(Some(&longest), None), "原本的選擇不變");
    }
    // 空白的是照 agent 的預設。
    assert_eq!(choices.choose_model(Claude, choice(Some(" \t"), Some("low"))), Ok(()));
    assert_eq!(choices.model(Claude), choice(None, Some("low")));
}

/// 以假的執行檔回答；不執行這台電腦上真的 agent。
#[cfg(unix)]
mod asking {
    use std::fs;
    use std::path::PathBuf;
    use std::time::Instant;

    use super::*;
    use crate::programs::fake::{running, script};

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
            script(&file, &format!("#!/bin/sh\n{body}\n"));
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

    /// 例如改游標形狀的控制字元，常常沒有換行。
    #[test]
    fn what_the_profile_left_on_the_line_does_not_get_in_the_way() {
        for noise in ["printf 'welcome'", "printf '\\033[5 q'"] {
            let computer = Computer::new(noise);
            assert_eq!(computer.answers(Codex, &codex_says().to_string()).unwrap().len(), 2, "{noise}");
            assert_eq!(computer.answers(Pi, PI_SAYS).unwrap().len(), 2, "{noise}");
            let agy = computer.answers(Antigravity, AGY_SAYS).unwrap();
            assert_eq!(
                agy.iter().map(|one| &*one.id).collect::<Vec<_>>(),
                ["gemini-4-neon-high", "claude-opus-5-5-low"]
            );
        }
    }

    /// 不知道怎麼把參數交給它的 shell：和開 agent 時一樣直接執行。
    #[test]
    fn an_unfamiliar_shell_is_left_out() {
        let computer = Computer::new("");
        assert!(computer.answers(Antigravity, AGY_SAYS).is_some());
        let shell = Shell { program: Path::new("/nowhere/nu"), path: &[computer.folder.path().join("bin")] };
        assert_eq!(super::ask(Antigravity, &shell, TIMEOUT).unwrap().len(), 2);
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
        crate::link::fake_core::eventually("結束", || !running(&pid));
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
