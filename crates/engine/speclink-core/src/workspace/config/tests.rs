
#[test]
fn set_schema_overwrites_the_existing_key_and_preserves_every_other_byte() {
    let doc = "# lead comment\nschema: spec-driven\n\nlocale: tw\ncontext: |\n  line one\n";
    let out = super::set_workflow_schema_text(Some(doc), "my-flow").expect("rewrites");
    assert_eq!(out, "# lead comment\nschema: my-flow\n\nlocale: tw\ncontext: |\n  line one\n");
}

#[test]
fn set_schema_refuses_an_unparseable_document() {
    assert!(super::set_workflow_schema_text(Some(": not yaml : [\n"), "my-flow").is_err());
}
use super::*;

fn app(yaml: &str) -> AppConfig {
    serde_yaml::from_str(yaml).expect("app yaml")
}

fn wf(yaml: &str) -> WorkflowConfig {
    serde_yaml::from_str(yaml).expect("wf yaml")
}

fn env_of(pairs: &[(&str, &str)]) -> EnvOverrides {
    EnvOverrides::from_lookup(|key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    })
}

const NO_ENV: &[(&str, &str)] = &[];

// --- 注入形 lookup 是唯一 env 來源：process env 不可見 ---

#[test]
fn from_lookup_never_reads_the_process_environment() {
    std::env::set_var("SPECLINK_AUDIT", "true");
    let env = EnvOverrides::from_lookup(|_| None);
    std::env::remove_var("SPECLINK_AUDIT");
    assert_eq!(
        env.audit, None,
        "an empty injected lookup yields no overrides regardless of process env"
    );
}

// --- locale: env > config.yaml > default ---

#[test]
fn locale_env_var_wins_over_all_layers() {
    let p = resolve_policy(&env_of(&[("SPECLINK_LOCALE", "ja")]), &wf("locale: en"));
    assert_eq!(p.locale, "Japanese (日本語)");
}

#[test]
fn locale_canonical_value_applies_without_upper_layers() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("locale: ja"));
    assert_eq!(p.locale, "Japanese (日本語)");
}

#[test]
fn locale_defaults_to_english() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("{}"));
    assert_eq!(p.locale, "English");
}

// --- spec_locale: env > config.yaml > default ---

#[test]
fn spec_locale_env_var_wins_over_all_layers() {
    let p = resolve_policy(&env_of(&[("SPECLINK_SPEC_LOCALE", "ja")]), &wf("spec_locale: en"));
    assert_eq!(p.spec_locale.as_deref(), Some("ja"));
}

#[test]
fn spec_locale_canonical_value_applies_without_upper_layers() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("spec_locale: ja"));
    assert_eq!(p.spec_locale.as_deref(), Some("ja"));
}

#[test]
fn spec_locale_defaults_to_none() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("{}"));
    assert_eq!(p.spec_locale, None);
}

#[test]
fn spec_locale_auto_follows_resolved_locale() {
    // Existing "auto" semantics survive the extra env layer: auto follows the
    // locale resolved through the same three layers.
    let p = resolve_policy(&env_of(NO_ENV), &wf("locale: ja\nspec_locale: auto"));
    assert_eq!(p.spec_locale.as_deref(), Some("ja"));
    let p = resolve_policy(
        &env_of(&[("SPECLINK_LOCALE", "tw")]),
        &wf("locale: ja\nspec_locale: auto"),
    );
    assert_eq!(p.spec_locale.as_deref(), Some("tw"));
}

// --- tdd: env > config.yaml > default ---

#[test]
fn tdd_env_var_wins_over_all_layers() {
    // Spec scenario 環境變數覆寫正典值: SPECLINK_TDD=false beats both files' true.
    let p = resolve_policy(&env_of(&[("SPECLINK_TDD", "false")]), &wf("tdd: true"));
    assert!(!p.tdd);
}

#[test]
fn tdd_canonical_value_applies_without_upper_layers() {
    // Spec scenario 正典值生效: only config.yaml sets tdd: true.
    let p = resolve_policy(&env_of(NO_ENV), &wf("tdd: true"));
    assert!(p.tdd);
}

#[test]
fn tdd_defaults_to_false() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("{}"));
    assert!(!p.tdd);
}

// --- audit: env > config.yaml > default ---

#[test]
fn audit_env_var_wins_over_all_layers() {
    let p = resolve_policy(&env_of(&[("SPECLINK_AUDIT", "false")]), &wf("audit: true"));
    assert!(!p.audit);
}

#[test]
fn audit_canonical_value_applies_without_upper_layers() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("audit: true"));
    assert!(p.audit);
}

#[test]
fn audit_defaults_to_false() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("{}"));
    assert!(!p.audit);
}

// --- worktree: env > config.yaml > default ---

#[test]
fn worktree_canonical_value_applies_without_upper_layers() {
    // Spec scenario worktree 欄位寫入與呈現 (read side): config.yaml alone turns it on.
    let p = resolve_policy(&env_of(NO_ENV), &wf("worktree: true"));
    assert!(p.worktree);
}

#[test]
fn worktree_env_var_wins_over_canonical() {
    // Spec scenario SPECLINK_WORKTREE 覆寫檔案值.
    let p = resolve_policy(
        &env_of(&[("SPECLINK_WORKTREE", "true")]),
        &wf("worktree: false"),
    );
    assert!(p.worktree);
    let p = resolve_policy(
        &env_of(&[("SPECLINK_WORKTREE", "false")]),
        &wf("worktree: true"),
    );
    assert!(!p.worktree);
}

#[test]
fn worktree_invalid_env_var_falls_to_next_layer() {
    let p = resolve_policy(
        &env_of(&[("SPECLINK_WORKTREE", "yes")]),
        &wf("worktree: true"),
    );
    assert!(p.worktree);
}

#[test]
fn worktree_defaults_to_false() {
    let p = resolve_policy(&env_of(NO_ENV), &wf("{}"));
    assert!(!p.worktree);
}

// --- conversation: env > config.yaml > default plain ---

#[test]
fn conversation_resolves_through_the_three_layers() {
    // Spec Example「對話用語的有效值」，逐列。None = 環境變數未設定。
    let rows: [(Option<&str>, &str, Conversation); 8] = [
        (None, "{}", Conversation::Plain),
        (None, "conversation: technical", Conversation::Technical),
        (None, "conversation: plain", Conversation::Plain),
        (Some("technical"), "conversation: plain", Conversation::Technical),
        (Some("plain"), "conversation: technical", Conversation::Plain),
        (Some("Technical"), "{}", Conversation::Technical),
        (Some("casual"), "conversation: technical", Conversation::Technical),
        (Some(""), "conversation: technical", Conversation::Technical),
    ];
    for (env, doc, want) in rows {
        let pairs: Vec<(&str, &str)> = env.map(|v| ("SPECLINK_CONVERSATION", v)).into_iter().collect();
        let p = resolve_policy(&env_of(&pairs), &wf(doc));
        assert_eq!(p.conversation, want, "env {env:?}, config {doc:?}");
    }
}

#[test]
fn conversation_env_var_is_trimmed() {
    let p = resolve_policy(&env_of(&[("SPECLINK_CONVERSATION", " TECHNICAL ")]), &wf("{}"));
    assert_eq!(p.conversation, Conversation::Technical);
}

#[test]
fn conversation_outside_the_set_reads_as_unset() {
    // Spec scenario「設定檔的對話用語不在合法值內時視為未設定」：讀取寬鬆，不讓指令失敗。
    for doc in ["conversation: casual", "conversation: Technical", "conversation: ''", "conversation:"] {
        let w = WorkflowConfig::from_text(Some(doc)).unwrap_or_else(|e| panic!("{doc:?} must parse: {e}"));
        assert_eq!(resolve_policy(&env_of(NO_ENV), &w).conversation, Conversation::Plain, "{doc:?}");
    }
    // 檔案裡的字串原樣保留，給 show 顯示。
    assert_eq!(wf("conversation: casual").conversation.as_deref(), Some("casual"));
}

#[test]
fn conversation_that_is_not_a_string_is_a_config_error() {
    // Spec scenario「對話用語的值不是字串時 fail-closed」。
    for bad in ["conversation: [plain, technical]", "conversation: true", "conversation: 1", "conversation: {a: b}"] {
        let err = WorkflowConfig::from_text(Some(bad)).expect_err(&format!("{bad:?} must be a config error"));
        assert_eq!(err.file, "speclink/config.yaml", "for {bad:?}");
        assert!(err.reason.contains("conversation"), "the reason names the key for {bad:?}: {}", err.reason);
    }
}

#[test]
fn conversation_in_the_app_config_parses_as_an_unknown_key() {
    // Spec scenario「.speclink.yaml 的 conversation 不生效」在這一層看得到的一半：
    // .speclink.yaml 帶這個鍵照常解析，其餘內容不受影響。解析順序不收 AppConfig，
    // 「有效值仍是預設」由 CLI 整合測試 conversation_in_the_app_config_is_inert 走完整條路。
    let cfg = app("conversation: technical\ntools: [claude]");
    assert_eq!(cfg.tools.len(), 1);
}

#[test]
fn conversation_parse_and_as_str_are_case_sensitive_inverses() {
    for c in [Conversation::Plain, Conversation::Technical] {
        assert_eq!(Conversation::parse(c.as_str()), Some(c));
    }
    assert_eq!(Conversation::parse("Plain"), None);
    assert_eq!(Conversation::parse("casual"), None);
    assert_eq!(Conversation::VALUES, ["plain", "technical"]);
    assert_eq!(Conversation::default(), Conversation::Plain);
}

// --- boolean env vars: only true/false are accepted; anything else is unset ---

#[test]
fn invalid_bool_env_var_falls_to_next_layer() {
    // Spec scenario 非法布林環境變數落到下一層: SPECLINK_AUDIT=yes is ignored.
    let p = resolve_policy(
        &env_of(&[("SPECLINK_AUDIT", "yes")]),
        &wf("audit: true"),
    );
    assert!(p.audit);
    // Numeric truthiness is NOT a boolean here — "1"/"0" are unset too.
    let p = resolve_policy(
        &env_of(&[("SPECLINK_TDD", "1")]),
        &wf("tdd: false"),
    );
    assert!(!p.tdd);
    // An invalid env value falls to the canonical layer — the app key stays inert.
    let p = resolve_policy(
        &env_of(&[("SPECLINK_TDD", "yes")]),
        &wf("tdd: true"),
    );
    assert!(p.tdd);
}

#[test]
fn bool_env_var_is_case_insensitive_and_trimmed() {
    // A CI system exporting SPECLINK_TDD=TRUE must not silently disable the
    // override (confused-developer trap): case and surrounding whitespace are
    // normalized before matching.
    let p = resolve_policy(
        &env_of(&[("SPECLINK_TDD", " TRUE ")]),
        &wf("tdd: false"),
    );
    assert!(p.tdd);
}

#[test]
fn empty_string_env_vars_are_unset() {
    // `SPECLINK_LOCALE=` (empty) must not shadow lower layers with emptiness.
    let p = resolve_policy(
        &env_of(&[
            ("SPECLINK_LOCALE", ""),
            ("SPECLINK_SPEC_LOCALE", "  "),
            ("SPECLINK_TDD", ""),
        ]),
        &wf("locale: tw\nspec_locale: tw\ntdd: true"),
    );
    assert_eq!(p.locale, "Traditional Chinese (繁體中文)");
    assert_eq!(p.spec_locale.as_deref(), Some("tw"));
    assert!(p.tdd);
}

// --- serde compatibility ---

#[test]
fn workflow_config_parses_new_policy_fields() {
    let w = wf("tdd: true\naudit: false");
    assert_eq!(w.tdd, Some(true));
    assert_eq!(w.audit, Some(false));
}

#[test]
fn workflow_config_without_policy_fields_still_parses() {
    let w = WorkflowConfig::from_text(Some("schema: spec-driven\nlocale: tw")).expect("parses");
    assert_eq!(w.tdd, None);
    assert_eq!(w.audit, None);
    assert_eq!(w.worktree, None);
    assert_eq!(w.conversation, None);
    assert_eq!(w.locale.as_deref(), Some("tw"));
}

#[test]
fn workflow_config_parses_worktree() {
    assert_eq!(wf("worktree: true").worktree, Some(true));
    assert_eq!(wf("worktree: false").worktree, Some(false));
}

// --- fail-closed loading: a present file must parse; only a MISSING file yields defaults ---

/// Throwaway dir for load() tests, removed on drop.
struct TempCfgDir {
    dir: std::path::PathBuf,
}

impl TempCfgDir {
    fn new(tag: &str) -> TempCfgDir {
        let dir = std::env::temp_dir().join(format!(
            "speclink-core-cfg-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempCfgDir { dir }
    }

    fn app_yaml(&self, content: &str) -> std::path::PathBuf {
        let path = self.dir.join(".speclink.yaml");
        std::fs::write(&path, content).unwrap();
        path
    }

    fn read_app_yaml(&self) -> String {
        std::fs::read_to_string(self.dir.join(".speclink.yaml")).unwrap()
    }
}

impl Drop for TempCfgDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn app_config_load_missing_file_gives_defaults() {
    let t = TempCfgDir::new("missing");
    let cfg = AppConfig::load(&t.dir.join(".speclink.yaml")).expect("missing file → defaults");
    assert!(cfg.spec_dir.is_none());
    assert!(cfg.remote.is_none());
    assert!(cfg.tools.is_empty());
}

#[test]
fn app_config_load_empty_or_comment_only_file_gives_defaults() {
    // A template-fresh or commented-out file is a NULL document — that is valid
    // YAML, not a parse failure. Fail-closed must not break it.
    for content in ["", "\n\n", "# Speclink application config\n# tools:\n"] {
        let t = TempCfgDir::new("empty");
        let cfg = AppConfig::load(&t.app_yaml(content))
            .unwrap_or_else(|e| panic!("{content:?} must give defaults, got: {e}"));
        assert!(cfg.remote.is_none(), "for {content:?}");
    }
}

#[test]
fn app_config_load_bad_yaml_is_a_config_error() {
    // P0 fail-closed: a file that EXISTS but cannot parse is an error carrying
    // the workspace-relative path and the parser's reason — never defaults.
    for bad in ["remote: [unclosed", ": not yaml : [", "remote: 42", "tools: notalist"] {
        let t = TempCfgDir::new("bad");
        let err = AppConfig::load(&t.app_yaml(bad))
            .expect_err(&format!("{bad:?} must be a config error"));
        assert_eq!(err.file, ".speclink.yaml", "for {bad:?}");
        assert!(!err.reason.is_empty(), "reason must not be empty for {bad:?}");
        let msg = err.to_string();
        assert!(msg.contains(".speclink.yaml"), "display names the file: {msg}");
        assert!(msg.contains(&err.reason), "display carries the reason: {msg}");
    }
}

#[test]
fn app_config_load_valid_file_behavior_unchanged() {
    // Successfully parsing files keep their exact behavior (unknown keys tolerated).
    let t = TempCfgDir::new("valid");
    let path = t.app_yaml("spec_dir: docs/specs\nfuture_key: ignored\ntools:\n  - claude\n");
    let cfg = AppConfig::load(&path).expect("valid file parses");
    assert_eq!(cfg.spec_dir.as_deref(), Some("docs/specs"));
    assert_eq!(cfg.tools.len(), 1);
}

#[test]
fn workflow_config_from_text_missing_gives_defaults() {
    let w = WorkflowConfig::from_text(None).expect("missing document → defaults");
    assert_eq!(w.schema, None);
    assert_eq!(w.tdd, None);
}

#[test]
fn workflow_config_from_text_empty_or_comment_only_gives_defaults() {
    for text in ["", "\n", "# workflow config\n# tdd: true\n"] {
        let w = WorkflowConfig::from_text(Some(text))
            .unwrap_or_else(|e| panic!("{text:?} must give defaults, got: {e}"));
        assert_eq!(w.tdd, None, "for {text:?}");
    }
}

#[test]
fn workflow_config_from_text_bad_yaml_is_a_config_error() {
    for bad in ["rules: [unclosed", "tdd: [true]", ": not yaml : ["] {
        let err = WorkflowConfig::from_text(Some(bad))
            .expect_err(&format!("{bad:?} must be a config error"));
        assert_eq!(err.file, "speclink/config.yaml", "for {bad:?}");
        assert!(!err.reason.is_empty(), "reason must not be empty for {bad:?}");
        let msg = err.to_string();
        assert!(msg.contains("speclink/config.yaml"), "display names the file: {msg}");
    }
}

// --- tools: dual-form entries (builtin name string | descriptor object) ---

#[test]
fn tools_list_parses_builtin_strings_and_descriptors() {
    let a = app(
        "tools:\n  - claude\n  - name: xyz-harness\n    skills_dir: .xyz/skills\n    instructions_file: XYZ.md\n    invocation: tool-call\n",
    );
    assert_eq!(a.tools.len(), 2);
    match &a.tools[0] {
        ToolEntry::Builtin(s) => assert_eq!(s, "claude"),
        other => panic!("expected builtin string entry, got {other:?}"),
    }
    match &a.tools[1] {
        ToolEntry::Descriptor(d) => {
            assert_eq!(d.name.as_deref(), Some("xyz-harness"));
            assert_eq!(d.skills_dir.as_deref(), Some(".xyz/skills"));
            assert_eq!(d.instructions_file.as_deref(), Some("XYZ.md"));
            assert_eq!(d.invocation.as_deref(), Some("tool-call"));
        }
        other => panic!("expected descriptor entry, got {other:?}"),
    }
}

#[test]
fn tools_list_of_plain_strings_still_parses() {
    let a = app("tools:\n  - claude\n  - codex\n");
    assert_eq!(a.tools.len(), 2);
    assert!(matches!(&a.tools[0], ToolEntry::Builtin(s) if s == "claude"));
    assert!(matches!(&a.tools[1], ToolEntry::Builtin(s) if s == "codex"));
}

// --- descriptor validation: single-line semantic errors naming the field ---

fn descriptor(name: &str, skills_dir: &str, instructions_file: &str) -> ToolDescriptor {
    ToolDescriptor {
        name: Some(name.to_string()),
        skills_dir: Some(skills_dir.to_string()),
        instructions_file: Some(instructions_file.to_string()),
        invocation: None,
    }
}

#[test]
fn descriptor_validation_accepts_valid_input_and_defaults_invocation_to_cli() {
    let v = descriptor("xyz-harness", ".xyz/skills", "XYZ.md")
        .validate()
        .expect("valid descriptor");
    assert_eq!(v.name, "xyz-harness");
    assert_eq!(v.invocation, Invocation::Cli);
    let mut d = descriptor("xyz-harness", ".xyz/skills", "XYZ.md");
    d.invocation = Some("tool-call".to_string());
    assert_eq!(d.validate().unwrap().invocation, Invocation::ToolCall);
}

#[test]
fn descriptor_validation_rejects_builtin_name_conflict() {
    let err = descriptor("claude", ".xyz/skills", "XYZ.md").validate().unwrap_err();
    assert!(err.contains("name"), "must name the field: {err}");
    assert!(!err.contains('\n'), "single line: {err:?}");
}

#[test]
fn descriptor_validation_reserves_the_copilot_name() {
    // Scenario「名為 copilot 或指向 Copilot 目錄的既有描述子升級後被拒」的名稱分支：
    // copilot 成了內建工具，訊息須列出三個內建名。
    let err = descriptor("copilot", ".copilot-skills", "XYZ.md")
        .validate()
        .unwrap_err();
    assert!(err.contains("name"), "must name the field: {err}");
    for builtin in ["claude", "codex", "copilot"] {
        assert!(err.contains(builtin), "must list {builtin}: {err}");
    }
    assert!(!err.contains('\n'), "single line: {err:?}");
}

#[test]
fn descriptor_validation_rejects_the_copilot_skills_dir() {
    // Example 表的 .github/skills 列與其等價拼法：比對走路徑正規化。
    for bad in [
        ".github/skills",
        "./.github/skills",
        ".github/skills/.",
        ".github//skills",
        ".xyz/../.github/skills",
    ] {
        let err = descriptor("my-copilot", bad, "XYZ.md")
            .validate()
            .unwrap_err();
        assert!(
            err.contains("skills_dir"),
            "must name the field for {bad:?}: {err}"
        );
        assert!(
            err.contains("copilot"),
            "must name the built-in it belongs to for {bad:?}: {err}"
        );
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
}

#[test]
fn descriptor_validation_rejects_built_in_skills_dirs_in_any_case() {
    // macOS／Windows 的檔案系統不分大小寫：換大小寫的拼法仍是同一個目錄。
    for (bad, builtin) in [
        (".GitHub/skills", "copilot"),
        (".github/Skills", "copilot"),
        (".Claude/skills", "claude"),
        (".AGENTS/SKILLS", "codex"),
    ] {
        let err = descriptor("xyz-harness", bad, "XYZ.md")
            .validate()
            .unwrap_err();
        assert!(
            err.contains(builtin),
            "must name the built-in it belongs to for {bad:?}: {err}"
        );
    }
}

#[test]
fn descriptor_validation_accepts_a_directory_next_to_the_copilot_one() {
    for ok in [".github/skills-extra", ".github/agents"] {
        let v = descriptor("xyz-harness", ok, "XYZ.md").validate();
        assert!(v.is_ok(), "{ok} 應被接受：{v:?}");
    }
}

#[test]
fn descriptor_validation_reserves_the_pi_and_cursor_names() {
    // Scenario「名為 pi、cursor 或指向其目錄的既有描述子升級後被拒」的名稱分支：
    // 訊息列出五個內建名。
    for (name, skills_dir) in [("pi", ".pi-skills"), ("cursor", ".my-cursor/skills")] {
        let err = descriptor(name, skills_dir, "XYZ.md").validate().unwrap_err();
        assert!(err.contains(&format!("name '{name}'")), "must name the field: {err}");
        assert!(
            err.contains("(claude, codex, copilot, pi, cursor)"),
            "must list the five built-ins: {err}"
        );
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
}

#[test]
fn descriptor_validation_follows_the_pi_and_cursor_rows_of_the_skills_dir_table() {
    // Example「skills_dir 的驗證結果」的 pi、cursor 列：等價拼法與大小寫同樣被拒，
    // 旁邊的目錄照常接受。
    for (bad, builtin) in [
        (".pi/skills", "pi"),
        (".xyz/../.pi/skills", "pi"),
        (".cursor/skills", "cursor"),
        (".cursor//skills", "cursor"),
        (".Cursor/skills", "cursor"),
    ] {
        let err = descriptor("xyz-harness", bad, "XYZ.md").validate().unwrap_err();
        assert!(err.contains("skills_dir"), "must name the field for {bad:?}: {err}");
        assert!(
            err.contains(&format!("is the built-in {builtin} skills directory")),
            "must name the built-in it belongs to for {bad:?}: {err}"
        );
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
    for ok in [".pi/agent", ".cursor/rules"] {
        let v = descriptor("xyz-harness", ok, "XYZ.md").validate();
        assert!(v.is_ok(), "{ok} 應被接受：{v:?}");
    }
}

#[test]
fn descriptor_validation_rejects_non_kebab_case_names() {
    for bad in ["Xyz-Harness", "xyz_harness", "-xyz", "xyz-", "w", &"x".repeat(51)] {
        let err = descriptor(bad, ".xyz/skills", "XYZ.md").validate().unwrap_err();
        assert!(err.contains("name"), "must name the field for {bad:?}: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
}

#[test]
fn descriptor_validation_rejects_paths_escaping_project_root() {
    let err = descriptor("xyz-harness", "../outside/skills", "XYZ.md").validate().unwrap_err();
    assert!(err.contains("skills_dir"), "must name the field: {err}");
    assert!(!err.contains('\n'), "single line: {err:?}");
    let err = descriptor("xyz-harness", ".xyz/skills", "../XYZ.md").validate().unwrap_err();
    assert!(err.contains("instructions_file"), "must name the field: {err}");
    // Lexical dot-dot tricks and absolute paths are escapes too.
    assert!(descriptor("xyz-harness", ".xyz/../../x", "XYZ.md").validate().is_err());
    assert!(descriptor("xyz-harness", "/abs/skills", "XYZ.md").validate().is_err());
    // A drive-letter path is absolute only on Windows; on unix the same string is a
    // legal (if odd) relative dir name — the containment check is lexical host-platform
    // semantics, so the rejection can only be asserted where it actually applies.
    if cfg!(windows) {
        assert!(descriptor("xyz-harness", "C:\\abs\\skills", "XYZ.md").validate().is_err());
    }
}

#[test]
fn descriptor_validation_normalizes_a_trailing_slash() {
    // skills_dir 是使用者手寫的字串：結尾分隔符在邊界一次削掉，下游（生成、
    // 足跡記錄、過期探測的路徑回報）就只看得到同一種形式。
    let v = descriptor("xyz-harness", ".xyz/skills/", "XYZ.md").validate().unwrap();
    assert_eq!(v.skills_dir, ".xyz/skills");
    let v = descriptor("xyz-harness", ".xyz/skills///", "XYZ.md").validate().unwrap();
    assert_eq!(v.skills_dir, ".xyz/skills", "連續分隔符一併削去");
}

#[test]
fn descriptor_validation_rejects_a_skills_dir_that_normalizes_to_nothing() {
    // 只由分隔符構成的 skills_dir 削完就是專案根本身——生成物會散進專案根、
    // 清理會掃到根目錄；在邊界擋掉，下游不必再驗一次。
    for bad in ["/", "///", "./", ".", ".xyz/.."] {
        let err = descriptor("xyz-harness", bad, "XYZ.md").validate().unwrap_err();
        assert!(err.contains("skills_dir"), "must name the field for {bad:?}: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
}

#[test]
fn descriptor_validation_accepts_a_directory_next_to_a_builtin_one() {
    // Example 表的接受列：只有正規化後「等同」內建目錄才拒絕，相鄰的名字不受影響。
    for ok in [".claude/skills-extra", ".claudex/skills", ".agents/skills2"] {
        let v = descriptor("xyz-harness", ok, "XYZ.md").validate();
        assert!(v.is_ok(), "{ok} 應被接受：{v:?}");
    }
}

#[test]
fn descriptor_validation_rejects_a_builtin_skills_dir() {
    // 描述子指到內建工具的 skills 目錄：兩個 target 會對同一份 SKILL.md 各比一次
    // 期望內容（探測永遠回報過期），且生成時後手的 非 Claude 子集會把前手剛寫的
    // claude 專屬技能當成孤兒刪掉。名稱衝突已擋，目錄衝突同理。
    // 等價拼法與字面拼法一樣被擋：比對走路徑正規化，不是字串相等。
    for bad in [
        ".claude/skills",
        ".agents/skills",
        ".claude/skills/",
        ".claude//skills",
        ".claude/skills/.",
        "./.claude/skills",
        ".claude/./skills",
        ".xyz/../.claude/skills",
    ] {
        let err = descriptor("xyz-harness", bad, "XYZ.md").validate().unwrap_err();
        assert!(err.contains("skills_dir"), "must name the field for {bad:?}: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
    }
}

#[test]
fn descriptor_validation_rejects_unknown_invocation() {
    let mut d = descriptor("xyz-harness", ".xyz/skills", "XYZ.md");
    d.invocation = Some("http".to_string());
    let err = d.validate().unwrap_err();
    assert!(err.contains("invocation"), "must name the field: {err}");
    assert!(!err.contains('\n'), "single line: {err:?}");
}

#[test]
fn descriptor_validation_rejects_missing_required_fields() {
    let d = ToolDescriptor {
        name: Some("xyz-harness".to_string()),
        skills_dir: None,
        instructions_file: Some("XYZ.md".to_string()),
        invocation: None,
    };
    let err = d.validate().unwrap_err();
    assert!(err.contains("skills_dir"), "must name the missing field: {err}");
}

// --- remote section: optional connection settings (url / repo) ---

#[test]
fn remote_section_with_url_and_repo_parses_both_fields() {
    let a = app("remote:\n  url: https://team.example.com/speclink/projects/foo\n  repo: backend\n");
    let r = a.remote.as_ref().expect("remote section present");
    assert_eq!(
        r.url.as_deref(),
        Some("https://team.example.com/speclink/projects/foo")
    );
    assert_eq!(r.repo.as_deref(), Some("backend"));
}

#[test]
fn remote_section_with_only_repo_leaves_url_absent() {
    // Committed files may omit url (supplied at runtime via SPECLINK_STORE_URL).
    let a = app("remote:\n  repo: backend\n");
    let r = a.remote.as_ref().expect("remote section present");
    assert_eq!(r.url, None);
    assert_eq!(r.repo.as_deref(), Some("backend"));
}

#[test]
fn empty_remote_section_is_present_with_absent_fields() {
    // Both `remote: {}` and a bare `remote:` key mean "section present, fields
    // empty" — a bare key must not silently read as fs mode (the mode signal is
    // key presence, and missing url must fail loudly downstream, not vanish here).
    for yaml in ["remote: {}\n", "remote:\n"] {
        let a = app(yaml);
        let r = a
            .remote
            .as_ref()
            .unwrap_or_else(|| panic!("remote section present for {yaml:?}"));
        assert_eq!(r.url, None);
        assert_eq!(r.repo, None);
    }
}

#[test]
fn config_without_remote_key_parses_with_section_absent() {
    // Backward compatibility: existing .speclink.yaml files without a remote key
    // keep parsing, other fields intact, and the section reads as absent.
    let a = app("tools:\n  - claude\n  - codex\n");
    assert!(a.remote.is_none());
    assert_eq!(a.tools.len(), 2);
}

// --- existing two-layer resolvers keep their observable behavior ---

#[test]
fn resolve_locale_reads_the_canonical_config_only() {
    assert_eq!(resolve_locale(&wf("locale: ja")), "Japanese (日本語)");
    assert_eq!(resolve_locale(&wf("{}")), "English");
}

#[test]
fn resolve_spec_locale_keeps_auto_and_english_normalization() {
    assert_eq!(
        resolve_spec_locale(&wf("spec_locale: auto\nlocale: tw")).as_deref(),
        Some("tw")
    );
    assert_eq!(resolve_spec_locale(&wf("spec_locale: en")), None);
    assert_eq!(resolve_spec_locale(&wf("{}")), None);
}

// --- update_workflow_config_text: settings-page rewrite (text→text) ---

const WF_DOC: &str = "schema: spec-driven\n\nlocale: tw\ncontext: |\n  line one\n  line two\n\nrules:\n  proposal:\n    - first rule\n    - second rule\n";

#[test]
fn workflow_update_sets_all_policy_fields_and_output_parses() {
    let fields = WorkflowPolicyFields {
        locale: Some("ja".into()),
        spec_locale: Some("auto".into()),
        tdd: true,
        audit: true,
        worktree: true,
        conversation: Some("technical".into()),
    };
    let out = update_workflow_config_text(WF_DOC, &fields, &ContentEdit::default()).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(w.locale.as_deref(), Some("ja"));
    assert_eq!(w.spec_locale.as_deref(), Some("auto"));
    assert_eq!(w.tdd, Some(true));
    assert_eq!(w.audit, Some(true));
    assert_eq!(w.worktree, Some(true));
    assert_eq!(w.conversation.as_deref(), Some("technical"));
}

#[test]
fn workflow_update_preserves_untouched_key_values_verbatim() {
    // Re-serialization may change YAML styling; the parsed VALUES of every
    // untouched key (schema, multi-line context, rules) must stay identical
    // character for character.
    let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let out = update_workflow_config_text(WF_DOC, &fields, &ContentEdit::default()).expect("rewrite ok");
    let (orig, new) = (wf(WF_DOC), wf(&out));
    assert_eq!(new.schema, orig.schema);
    assert_eq!(new.context, orig.context);
    assert_eq!(new.rules, orig.rules);
}

#[test]
fn workflow_update_keeps_unknown_keys() {
    let doc = "schema: spec-driven\nfuture_key: keep me\n";
    let out = update_workflow_config_text(doc, &WorkflowPolicyFields::default(), &ContentEdit::default()).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert_eq!(m.get("future_key").and_then(|v| v.as_str()), Some("keep me"));
}

#[test]
fn workflow_update_default_values_remove_keys() {
    let doc = "locale: tw\nspec_locale: auto\ntdd: true\naudit: true\nschema: spec-driven\n";
    let out = update_workflow_config_text(doc, &WorkflowPolicyFields::default(), &ContentEdit::default()).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    for key in ["locale", "spec_locale", "tdd", "audit"] {
        assert!(!m.contains_key(key), "key '{key}' must be removed, got: {out}");
    }
    assert!(m.contains_key("schema"));
}

#[test]
fn workflow_update_writes_and_removes_worktree() {
    // Spec scenario worktree 欄位寫入與呈現: `set worktree true` lands `worktree: true`.
    let fields = WorkflowPolicyFields { worktree: true, ..Default::default() };
    let out = update_workflow_config_text("schema: spec-driven\n", &fields, &ContentEdit::default())
        .expect("rewrite ok");
    assert_eq!(
        WorkflowConfig::from_text(Some(&out)).expect("output parses").worktree,
        Some(true),
        "got: {out}"
    );
    // Back to default removes the key, like the other toggles.
    let out = update_workflow_config_text(&out, &WorkflowPolicyFields::default(), &ContentEdit::default())
        .expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert!(!m.contains_key("worktree"), "worktree must be removed, got: {out}");
    assert!(m.contains_key("schema"));
}

#[test]
fn workflow_update_bad_yaml_is_a_loud_error() {
    // Unlike WorkflowConfig::from_text (silent defaults), rewriting a malformed
    // document must fail loudly — otherwise the GUI would destroy user content.
    for bad in ["rules: [unclosed", "just a top-level scalar"] {
        assert!(
            update_workflow_config_text(bad, &WorkflowPolicyFields::default(), &ContentEdit::default()).is_err(),
            "must reject {bad:?}"
        );
    }
}

#[test]
fn workflow_update_empty_input_creates_fresh_document() {
    // Absent config.yaml: the caller hands an empty text and gets a fresh
    // parseable document containing exactly the requested fields.
    let fields = WorkflowPolicyFields { locale: Some("tw".into()), ..Default::default() };
    let out = update_workflow_config_text("", &fields, &ContentEdit::default()).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(w.locale.as_deref(), Some("tw"));
}

#[test]
fn workflow_update_matches_spec_example_table() {
    // spec「政策欄位寫入效果」Example 表——逐行對應。
    // 無 tdd 鍵 | tdd 切開啟 | 新增 tdd: true
    let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let out = update_workflow_config_text("schema: spec-driven\n", &fields, &ContentEdit::default()).unwrap();
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("output parses").tdd, Some(true));
    // tdd: true | tdd 切關閉 | tdd 鍵被移除（預設即 false）——唯一鍵移除後輸出為空文件
    let out = update_workflow_config_text("tdd: true\n", &WorkflowPolicyFields::default(), &ContentEdit::default()).unwrap();
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("output parses").tdd, None, "got: {out}");
    // locale: tw、含 rules | spec_locale 選 auto | 新增 spec_locale: auto，locale 與 rules 原樣保留
    let doc = "locale: tw\nrules:\n  proposal:\n    - keep\n";
    let fields = WorkflowPolicyFields {
        locale: Some("tw".into()),
        spec_locale: Some("auto".into()),
        ..Default::default()
    };
    let out = update_workflow_config_text(doc, &fields, &ContentEdit::default()).unwrap();
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(w.spec_locale.as_deref(), Some("auto"));
    assert_eq!(w.locale.as_deref(), Some("tw"));
    assert_eq!(w.rules, wf(doc).rules);
}

// --- policy locale 值域驗證（workflow-config-locale-validation，design D1／D3）---

#[test]
fn validate_policy_values_accepts_codes_and_unset() {
    for code in ["tw", "ja", "en"] {
        let f = WorkflowPolicyFields { locale: Some(code.into()), ..Default::default() };
        assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_ok(), "locale {code} must pass");
        let f = WorkflowPolicyFields { spec_locale: Some(code.into()), ..Default::default() };
        assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_ok(), "spec_locale {code} must pass");
    }
    // spec_locale 另接受 auto；locale 不接受 auto
    let f = WorkflowPolicyFields { spec_locale: Some("auto".into()), ..Default::default() };
    assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_ok());
    let f = WorkflowPolicyFields { locale: Some("auto".into()), ..Default::default() };
    assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_err(), "locale auto must be rejected");
    // None（未設定）恆合法
    assert!(validate_policy_values(&WorkflowPolicyFields::default(), &WorkflowPolicyFields::default()).is_ok());
}

#[test]
fn validate_policy_values_checks_only_the_values_that_differ_from_the_current_ones() {
    // design D2 修訂：與現值逐字相同的值不檢查（含值域外的字串）；不同才檢查；沒有現值
    // （預設）時三個值全部檢查。
    let held = WorkflowPolicyFields {
        locale: Some("繁體中文".into()),
        spec_locale: Some("zh-Hant".into()),
        conversation: Some("casual".into()),
        ..Default::default()
    };
    assert!(validate_policy_values(&held, &held).is_ok());
    assert!(validate_policy_values(&held, &WorkflowPolicyFields { tdd: true, ..held.clone() }).is_ok());
    // 移除（None）與改成合法值都通過。
    assert!(validate_policy_values(&held, &WorkflowPolicyFields::default()).is_ok());
    let legal = WorkflowPolicyFields { conversation: Some("plain".into()), ..held.clone() };
    assert!(validate_policy_values(&held, &legal).is_ok());

    let changed = [
        (WorkflowPolicyFields { locale: Some("TW".into()), ..held.clone() }, "Value for 'locale' must be one of tw, ja, en (got 'TW')"),
        (
            WorkflowPolicyFields { spec_locale: Some("Auto".into()), ..held.clone() },
            "Value for 'spec_locale' must be one of tw, ja, en, auto (got 'Auto')",
        ),
        (
            WorkflowPolicyFields { conversation: Some("Casual".into()), ..held.clone() },
            "Value for 'conversation' must be one of plain, technical (got 'Casual')",
        ),
    ];
    for (target, message) in changed {
        assert_eq!(validate_policy_values(&held, &target).unwrap_err().to_string(), message);
    }
    let err = validate_policy_values(&WorkflowPolicyFields::default(), &held).unwrap_err().to_string();
    assert_eq!(err, "Value for 'locale' must be one of tw, ja, en (got '繁體中文')");
}

#[test]
fn validate_policy_values_rejects_display_names_and_case_variants() {
    // spec「locale 值域判定」Example 表的拒絕列
    for bad in ["繁體中文", "TW", "Auto", ""] {
        let f = WorkflowPolicyFields { locale: Some(bad.into()), ..Default::default() };
        assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_err(), "locale {bad:?} must be rejected");
    }
    for bad in ["繁體中文", "zh-Hant", "AUTO"] {
        let f = WorkflowPolicyFields { spec_locale: Some(bad.into()), ..Default::default() };
        assert!(validate_policy_values(&WorkflowPolicyFields::default(), &f).is_err(), "spec_locale {bad:?} must be rejected");
    }
}

#[test]
fn validate_policy_values_error_names_field_value_and_codes() {
    let f = WorkflowPolicyFields { locale: Some("繁體中文".into()), ..Default::default() };
    let err = validate_policy_values(&WorkflowPolicyFields::default(), &f).unwrap_err().to_string();
    for needle in ["locale", "繁體中文", "tw", "ja", "en"] {
        assert!(err.contains(needle), "error must contain {needle:?}, got: {err}");
    }
    let f = WorkflowPolicyFields { spec_locale: Some("zh-Hant".into()), ..Default::default() };
    let err = validate_policy_values(&WorkflowPolicyFields::default(), &f).unwrap_err().to_string();
    for needle in ["spec_locale", "zh-Hant", "auto"] {
        assert!(err.contains(needle), "error must contain {needle:?}, got: {err}");
    }
}

#[test]
fn workflow_update_rejects_invalid_locale_fields_without_output() {
    let fields = WorkflowPolicyFields { locale: Some("繁體中文".into()), ..Default::default() };
    let err = update_workflow_config_text("schema: spec-driven\n", &fields, &ContentEdit::default())
        .unwrap_err()
        .to_string();
    assert!(err.contains("locale") && err.contains("繁體中文"), "got: {err}");
    let fields = WorkflowPolicyFields { spec_locale: Some("zh-Hant".into()), ..Default::default() };
    assert!(
        update_workflow_config_text("schema: spec-driven\n", &fields, &ContentEdit::default()).is_err()
    );
}

#[test]
fn workflow_update_keeps_an_unchanged_out_of_set_value_and_checks_a_changed_one() {
    // design D2 修訂：值域檢查只管這次寫入會改動的值，三個字串鍵同一條規則。
    let original = "schema: spec-driven\nlocale: 繁體中文\nspec_locale: zh-Hant\nconversation: casual\n";
    let kept = wf_fields_of(original);
    let out = update_workflow_config_text(
        original,
        &WorkflowPolicyFields { tdd: true, ..kept.clone() },
        &ContentEdit::default(),
    )
    .expect("the values the write does not change are not checked");
    let w = wf(&out);
    assert_eq!(w.tdd, Some(true));
    assert_eq!(w.locale.as_deref(), Some("繁體中文"));
    assert_eq!(w.spec_locale.as_deref(), Some("zh-Hant"));
    assert_eq!(w.conversation.as_deref(), Some("casual"));

    // 改成另一個值域外的值照樣被拒，訊息字面不變。
    let changed = [
        (WorkflowPolicyFields { locale: Some("zh".into()), ..kept.clone() }, "Value for 'locale' must be one of tw, ja, en (got 'zh')"),
        (
            WorkflowPolicyFields { spec_locale: Some("zh".into()), ..kept.clone() },
            "Value for 'spec_locale' must be one of tw, ja, en, auto (got 'zh')",
        ),
        (
            WorkflowPolicyFields { conversation: Some("chatty".into()), ..kept.clone() },
            "Value for 'conversation' must be one of plain, technical (got 'chatty')",
        ),
    ];
    for (fields, message) in changed {
        let err = update_workflow_config_text(original, &fields, &ContentEdit::default()).unwrap_err();
        assert_eq!(err.to_string(), message);
    }
}

#[test]
fn workflow_update_writes_an_unchanged_value_that_needs_quotes_so_that_it_reads_back() {
    // 未變動的值域外字串原樣帶回，所以寫出的值不一定是合法值裡的單字：帶冒號、井字號的
    // 字串、不加引號會讀成別種型別的字串、含控制字元的字串（tab、`|` 區塊帶的換行）、
    // 含 YAML 帶不了或會當成換行的字元（U+2028、U+2029、U+FFFE、U+FFFF）的字串，都要
    // 讀得回來。
    let values = [
        "a: b",
        "x #y",
        "true",
        "123",
        "null",
        "a\tb",
        "casual\n",
        "two\nlines\n",
        "a\u{2028}b",
        "a\u{2029}b",
        "a\u{FFFE}b",
        "a\u{FFFF}b",
    ];
    for value in values {
        let original = format!("schema: spec-driven\nconversation: {}\n", serde_yaml::to_string(value).unwrap().trim_end());
        let kept = wf_fields_of(&original);
        assert_eq!(kept.conversation.as_deref(), Some(value), "the fixture holds the string {value:?}");
        let out = update_workflow_config_text(
            &original,
            &WorkflowPolicyFields { tdd: true, ..kept },
            &ContentEdit::default(),
        )
        .unwrap_or_else(|e| panic!("{value:?}: {e}"));
        let w = WorkflowConfig::from_text(Some(&out)).unwrap_or_else(|e| panic!("{value:?} must still parse: {e:?}\n{out}"));
        assert_eq!(w.conversation.as_deref(), Some(value), "{out}");
        assert_eq!(w.tdd, Some(true), "{out}");
    }
}

#[test]
fn workflow_update_injected_special_values_are_rejected() {
    // Sharp-edges audit（Scoundrel）：locale 含換行或 YAML 語法的注入向量，
    // 自值域驗證上線後在序列化前即被拒絕——文件結構不可能被破壞。
    // （原測試斷言 escape 後 round-trip；值域驗證使拒絕成為更強的防護。）
    for evil in ["tw\nrules: {}", "a: b", "#comment", "'quoted'", "- item"] {
        let fields = WorkflowPolicyFields { locale: Some(evil.into()), ..Default::default() };
        assert!(
            update_workflow_config_text("schema: spec-driven\n", &fields, &ContentEdit::default()).is_err(),
            "injection vector must be rejected: {evil:?}"
        );
    }
}

// --- update_workflow_config_text: context 三態與 rules 整份代換（desktop-config-rules-context） ---

/// 政策欄位與 context/rules 皆不動的呼叫縮寫（多數測試只關心其中一個變更集）。
fn rewrite(
    doc: &str,
    context: &ContextEdit,
    rules: Option<&[(String, Vec<String>)]>,
) -> anyhow::Result<String> {
    update_workflow_config_text(doc, &wf_fields_of(doc), &ContentEdit { context: context.clone(), rules, ..Default::default() })
}

/// 從原文讀出政策欄位現值（「完整目標狀態」契約：不想動政策就得先讀再回填）。
fn wf_fields_of(doc: &str) -> WorkflowPolicyFields {
    wf(doc).policy_fields()
}

fn section(pairs: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
        .collect()
}

#[test]
fn workflow_update_context_set_round_trips_value_verbatim() {
    // spec Scenario 編輯專案說明並儲存：值逐字元一致、其餘鍵原樣保留。
    let text = "第一行說明\n\n第二行：含冒號: 與 # 井號\n";
    let out = rewrite(WF_DOC, &ContextEdit::Set(text.into()), None).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(w.context.as_deref(), Some(text));
    assert_eq!(w.schema, wf(WF_DOC).schema);
    assert_eq!(w.rules, wf(WF_DOC).rules);
    assert_eq!(w.locale, wf(WF_DOC).locale);
}

#[test]
fn workflow_update_context_keeps_nested_indent_and_trailing_newline_verbatim() {
    // spec Scenario 編輯專案說明並儲存：兩層縮排的清單與檔尾換行逐字元保留（有無檔尾換行皆然）。
    for text in [
        "# 規範\n\n- 第一層\n  - 第二層\n    - 第三層\n",
        "# 規範\n\n- 第一層\n  - 第二層\n    - 第三層",
    ] {
        let out = rewrite(WF_DOC, &ContextEdit::Set(text.into()), None).expect("rewrite ok");
        assert_eq!(
            wf(&out).context.as_deref(),
            Some(text),
            "round trip of {text:?}, got: {out}"
        );
    }
}

#[test]
fn workflow_update_context_three_states() {
    // 三態：Keep 不動、Set 設值、Remove 移除鍵。
    let out = rewrite(WF_DOC, &ContextEdit::Keep, None).expect("rewrite ok");
    assert_eq!(wf(&out).context, wf(WF_DOC).context, "Keep must not touch context");
    let out = rewrite(WF_DOC, &ContextEdit::Remove, None).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert!(!m.contains_key("context"), "Remove must delete the key, got: {out}");
    let out = rewrite("schema: spec-driven\n", &ContextEdit::Set("新說明".into()), None).unwrap();
    assert_eq!(wf(&out).context.as_deref(), Some("新說明"));
}

#[test]
fn workflow_update_context_blank_set_removes_key() {
    // 清空即移除鍵的語意在 core 落實：Set 空白字串視同 Remove（zero-value 安全）。
    for blank in ["", "   ", "\n\n"] {
        let out = rewrite(WF_DOC, &ContextEdit::Set(blank.into()), None).expect("rewrite ok");
        let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
        assert!(!m.contains_key("context"), "blank {blank:?} must remove the key");
    }
}

#[test]
fn workflow_update_rules_replace_preserves_entry_order() {
    // spec Example 條目對調：tasks 節「先寫失敗測試」「更新文件」→ 上移後順序對調。
    let doc = "schema: spec-driven\nrules:\n  tasks:\n    - 先寫失敗測試\n    - 更新文件\n";
    let rules = section(&[("tasks", &["更新文件", "先寫失敗測試"])]);
    let out = rewrite(doc, &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(
        w.rules.get("tasks").map(Vec::as_slice),
        Some(["更新文件".to_string(), "先寫失敗測試".to_string()].as_slice())
    );
    assert_eq!(w.schema.as_deref(), Some("spec-driven"));
}

#[test]
fn workflow_update_rules_key_removal_matches_spec_example_table() {
    // spec Example 鍵移除語意——逐行對應。
    // context: 舊說明、rules 含 tasks 兩條 | 清空專案說明 | context 移除，rules.tasks 原樣保留
    let doc = "context: 舊說明\nrules:\n  tasks:\n    - a\n    - b\n";
    let out = rewrite(doc, &ContextEdit::Remove, None).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert!(!m.contains_key("context"));
    assert_eq!(wf(&out).rules, wf(doc).rules);
    // rules 含 proposal 與 tasks 兩節 | 刪除 tasks 節全部條目 | rules 僅餘 proposal 節
    let doc = "rules:\n  proposal:\n    - p1\n  tasks:\n    - t1\n";
    let rules = section(&[("proposal", &["p1"]), ("tasks", &[])]);
    let out = rewrite(doc, &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(w.rules.get("proposal").map(Vec::as_slice), Some(["p1".to_string()].as_slice()));
    assert!(!w.rules.contains_key("tasks"), "empty section must drop its key");
    // rules 僅含 tasks 一節 | 刪除該節全部條目 | rules 鍵整個被移除
    let doc = "schema: spec-driven\nrules:\n  tasks:\n    - t1\n";
    let rules = section(&[("tasks", &[])]);
    let out = rewrite(doc, &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert!(!m.contains_key("rules"), "all-empty rules must remove the key, got: {out}");
    assert!(m.contains_key("schema"));
}

#[test]
fn workflow_update_rules_entries_trimmed_and_blank_dropped() {
    // 條目存入前 trim、空字串條目滌除；滌除後空節一併移除。
    let rules = section(&[("tasks", &["  先寫失敗測試  ", "   ", ""]), ("design", &["  ", ""])]);
    let out = rewrite("{}", &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(
        w.rules.get("tasks").map(Vec::as_slice),
        Some(["先寫失敗測試".to_string()].as_slice())
    );
    assert!(!w.rules.contains_key("design"), "all-blank section must drop its key");
}

#[test]
fn workflow_update_rules_reserved_char_entries_round_trip() {
    // spec Example 保留字元條目自動加引號：GIVEN proposal 節一條，WHEN tasks 節新增
    // 「@完成後執行全部測試」，THEN 可解析、值逐字元還原、proposal 與 schema 保留。
    let doc = "schema: spec-driven\nrules:\n  proposal:\n    - 提案必須列出影響的 crates\n";
    let rules = section(&[
        ("proposal", &["提案必須列出影響的 crates"]),
        ("tasks", &["@完成後執行全部測試"]),
    ]);
    let out = rewrite(doc, &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
    let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
    assert_eq!(
        w.rules.get("tasks").map(Vec::as_slice),
        Some(["@完成後執行全部測試".to_string()].as_slice())
    );
    assert_eq!(
        w.rules.get("proposal").map(Vec::as_slice),
        Some(["提案必須列出影響的 crates".to_string()].as_slice())
    );
    assert_eq!(w.schema.as_deref(), Some("spec-driven"));
    // 反引號開頭（既知炸檔地雷）與其他 YAML 保留起始字元亦須 round-trip。
    for evil in ["`cargo test` 全綠", "@標註開頭", "*星號開頭", "&錨點開頭"] {
        let rules = section(&[("tasks", &[evil])]);
        let out = rewrite("{}", &ContextEdit::Keep, Some(&rules)).expect("rewrite ok");
        let w = WorkflowConfig::from_text(Some(&out)).expect("output parses");
        assert_eq!(
            w.rules.get("tasks").map(Vec::as_slice),
            Some([evil.to_string()].as_slice()),
            "round-trip for {evil:?}"
        );
        assert!(!w.rules.is_empty(), "document must stay parseable for {evil:?}");
    }
}

#[test]
fn workflow_update_rules_none_leaves_rules_untouched() {
    // rules: None＝不動——政策欄位寫入路徑不得波及 rules。
    let out = rewrite(WF_DOC, &ContextEdit::Keep, None).expect("rewrite ok");
    assert_eq!(wf(&out).rules, wf(WF_DOC).rules);
}

#[test]
fn workflow_update_content_edit_preserves_reserved_keys_verbatim() {
    // MODIFIED 需求保留名單：remote、spec_dir、未知鍵於 context/rules 寫入時逐值保留。
    let doc = "spec_dir: docs/specs\nremote:\n  url: https://example.com\n  repo: main\nfuture_key: keep me\ncontext: old\n";
    let rules = section(&[("tasks", &["新規則"])]);
    let out = rewrite(doc, &ContextEdit::Set("新說明".into()), Some(&rules)).expect("rewrite ok");
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    let orig: serde_yaml::Mapping = serde_yaml::from_str(doc).expect("mapping");
    for key in ["spec_dir", "remote", "future_key"] {
        assert_eq!(m.get(key), orig.get(key), "key '{key}' must carry over");
    }
    assert_eq!(wf(&out).context.as_deref(), Some("新說明"));
}

#[test]
fn workflow_update_content_edit_bad_yaml_is_a_loud_error() {
    // 不經 rewrite helper——壞 YAML 連現值都讀不出，直接以 default 政策呼叫。
    for bad in ["rules: [unclosed", "just a top-level scalar"] {
        assert!(
            update_workflow_config_text(
                bad,
                &WorkflowPolicyFields::default(),
                &ContentEdit { context: ContextEdit::Set("x".into()), ..Default::default() },
            )
            .is_err(),
            "must reject {bad:?}"
        );
    }
}

// --- update_workflow_config_text: 文字層手術（workflow-config-surgical-write） ---

/// 只設定 locale、其餘政策欄位維持預設的縮寫。
fn loc(code: &str) -> WorkflowPolicyFields {
    WorkflowPolicyFields { locale: Some(code.into()), ..Default::default() }
}

#[test]
fn surgical_missing_key_inserts_below_schema_with_single_blank_lines() {
    // spec Scenario 缺鍵插於 schema 之下且空行區隔——相鄰處已有空行時不重複補。
    let doc = "# 模板註解\nschema: spec-driven\n\ncontext: |\n  第一行\n\nrules:\n  proposal:\n    - 條目一\n";
    let out = update_workflow_config_text(doc, &loc("tw"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(
        out,
        "# 模板註解\nschema: spec-driven\n\nlocale: tw\n\ncontext: |\n  第一行\n\nrules:\n  proposal:\n    - 條目一\n"
    );
    // 相鄰處原本沒有空行時補上：插入區塊與前後內容各恰一空行。
    let out = update_workflow_config_text(
        "schema: spec-driven\ncontext: 說明\n",
        &loc("tw"),
        &ContentEdit::default(),
    )
    .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\nlocale: tw\n\ncontext: 說明\n");
}

#[test]
fn surgical_multiple_missing_keys_insert_one_canonical_block() {
    // 多缺鍵一次寫入：正典序（locale、spec_locale、tdd、audit、worktree、conversation）成連續區塊，不分散。
    let fields = WorkflowPolicyFields {
        locale: Some("tw".into()),
        spec_locale: Some("auto".into()),
        tdd: true,
        audit: true,
        worktree: true,
        conversation: Some("technical".into()),
    };
    let out = update_workflow_config_text(
        "schema: spec-driven\n\ncontext: 說明\n",
        &fields,
        &ContentEdit::default(),
    )
    .expect("rewrite ok");
    assert_eq!(
        out,
        "schema: spec-driven\n\nlocale: tw\nspec_locale: auto\ntdd: true\naudit: true\nworktree: true\nconversation: technical\n\ncontext: 說明\n"
    );
}

#[test]
fn surgical_preserves_comments_and_blank_lines_byte_for_byte() {
    // spec Scenario 註解與空行逐位元保留：原位改值只動目標行。
    let doc = "# 頭註解\nschema: spec-driven\n\n# locale 註解\nlocale: tw\n\n# 尾註解\ncontext: 說明\n";
    let out = update_workflow_config_text(doc, &loc("ja"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(
        out,
        "# 頭註解\nschema: spec-driven\n\n# locale 註解\nlocale: ja\n\n# 尾註解\ncontext: 說明\n"
    );
}

#[test]
fn surgical_tail_key_updated_in_place_never_moves() {
    // spec Scenario 檔尾既有鍵原位改值不搬家（曾被舊版附加在 rules 之後）。
    let doc = "schema: spec-driven\n\nrules:\n  tasks:\n    - a\n\nlocale: tw\n";
    let out = update_workflow_config_text(doc, &loc("ja"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\nrules:\n  tasks:\n    - a\n\nlocale: ja\n");
}

#[test]
fn surgical_missing_schema_inserts_at_file_top() {
    // spec Scenario schema 缺席時插於檔案最頂端，與後續內容之間恰一空行。
    let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let out = update_workflow_config_text("context: 說明\n", &fields, &ContentEdit::default())
        .expect("rewrite ok");
    assert_eq!(out, "tdd: true\n\ncontext: 說明\n");
    // 空檔案：只有插入區塊本身，無多餘空行。
    let out = update_workflow_config_text("", &loc("tw"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(out, "locale: tw\n");
}

#[test]
fn surgical_user_content_below_schema_shifts_down_verbatim() {
    // schema 底下使用者自加內容：插入點仍在 schema 鍵行之後，使用者內容原樣後移。
    let doc = "schema: spec-driven\n# 使用者自加說明\nmy_key: 自訂\n\ncontext: 說明\n";
    let out = update_workflow_config_text(doc, &loc("tw"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(
        out,
        "schema: spec-driven\n\nlocale: tw\n\n# 使用者自加說明\nmy_key: 自訂\n\ncontext: 說明\n"
    );
}

#[test]
fn surgical_set_false_removes_key_line_keeps_comment_above() {
    // spec Scenario 設 false 移除鍵：只刪鍵行，上方註解行仍在。
    let doc = "schema: spec-driven\n\n# audit 開關\naudit: true\n\ncontext: 說明\n";
    let out = update_workflow_config_text(doc, &WorkflowPolicyFields::default(), &ContentEdit::default())
        .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\n# audit 開關\n\ncontext: 說明\n");
}

#[test]
fn surgical_context_replaces_only_its_block() {
    // context 整塊替換：僅 context 區塊變動，前後註解與其他區段逐位元不變；
    // 舊值內含空行（block scalar 中段空行）仍屬同一區塊、不誤切。
    let doc = "schema: spec-driven\n\n# 說明區\ncontext: |\n  舊一\n\n  舊二\n\n# 規則區\nrules:\n  tasks:\n    - a\n";
    let out = update_workflow_config_text(
        doc,
        &WorkflowPolicyFields::default(),
        &ContentEdit { context: ContextEdit::Set("新一\n新二\n".into()), ..Default::default() },
    )
    .expect("rewrite ok");
    assert_eq!(
        out,
        "schema: spec-driven\n\n# 說明區\ncontext: |\n  新一\n  新二\n\n# 規則區\nrules:\n  tasks:\n    - a\n"
    );
}

#[test]
fn surgical_multiline_unknown_key_is_not_misjudged() {
    // 未知頂層鍵含多行 block scalar：縮排內容行（即使含冒號）不被誤判為頂層鍵。
    let doc = "notes: |\n  first: 看似鍵\n  second: 也是\nlocale: tw\n";
    let out = update_workflow_config_text(doc, &loc("ja"), &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(out, "notes: |\n  first: 看似鍵\n  second: 也是\nlocale: ja\n");
}

#[test]
fn surgical_no_trailing_newline_and_crlf_edges() {
    // 結尾無換行：插入前先補行終止，插入區塊照常。
    let out = update_workflow_config_text("schema: spec-driven", &loc("tw"), &ContentEdit::default())
        .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\nlocale: tw\n");
    // 結尾無換行的末行原位改值：不憑空補結尾換行。
    let out = update_workflow_config_text("schema: spec-driven\nlocale: tw", &loc("ja"), &ContentEdit::default())
        .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\nlocale: ja");
    // CRLF 檔：未動行逐位元保留，改寫行與插入行沿用檔案的 CRLF。
    let fields = WorkflowPolicyFields { locale: Some("ja".into()), tdd: true, ..Default::default() };
    let out = update_workflow_config_text(
        "schema: spec-driven\r\nlocale: tw\r\n",
        &fields,
        &ContentEdit::default(),
    )
    .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\r\n\r\ntdd: true\r\n\r\nlocale: ja\r\n");
}

#[test]
fn surgical_rewrite_verification_failure_is_fail_closed() {
    // spec Scenario 內部改寫驗證失敗拒絕寫入：引號鍵 'locale' 對文字層手術不可見，
    // 插入裸鍵後重新解析成重複鍵——驗證必須攔下並以單行錯誤拒寫（函式為純 text→text，
    // 呼叫端收到 Err 即不落檔，原檔逐位元不變）。
    let err = update_workflow_config_text("'locale': tw\n", &loc("ja"), &ContentEdit::default())
        .expect_err("must fail closed")
        .to_string();
    assert!(err.contains("internal rewrite verification failed"), "got: {err}");
    assert!(!err.contains('\n'), "error must be single-line, got: {err}");
    // 另一分支：輸出可解析但與目標狀態不等值——同樣單行拒絕。
    let target: serde_yaml::Mapping = serde_yaml::from_str("locale: tw\n").expect("mapping");
    let err = verify_rewritten_config("locale: ja\n", &target)
        .expect_err("mismatch must fail closed")
        .to_string();
    assert!(err.contains("internal rewrite verification failed"), "got: {err}");
    assert!(!err.contains('\n'), "error must be single-line, got: {err}");
}

// --- update_app_config_tools_text: builtin tool selection rewrite ---

use crate::skills::Tool;

#[test]
fn tools_update_replaces_builtin_selection() {
    let out = update_app_config_tools_text("tools:\n  - claude\n", &[Tool::Claude, Tool::Codex])
        .expect("rewrite ok");
    let a = app(&out);
    assert_eq!(a.tools.len(), 2);
    assert!(matches!(&a.tools[0], ToolEntry::Builtin(s) if s == "claude"));
    assert!(matches!(&a.tools[1], ToolEntry::Builtin(s) if s == "codex"));
}

#[test]
fn tools_update_removes_deselected_builtins() {
    let out = update_app_config_tools_text("tools:\n  - claude\n  - codex\n", &[Tool::Claude])
        .expect("rewrite ok");
    let a = app(&out);
    assert_eq!(a.tools.len(), 1);
    assert!(matches!(&a.tools[0], ToolEntry::Builtin(s) if s == "claude"));
}

#[test]
fn tools_update_preserves_descriptors_and_other_keys() {
    let doc = concat!(
        "spec_dir: docs/specs\n",
        "tools:\n",
        "  - claude\n",
        "  - name: xyz-harness\n",
        "    skills_dir: .xyz/skills\n",
        "    instructions_file: XYZ.md\n",
        "    future_field: keep me\n",
        "remote:\n",
        "  url: https://team.example.com/x\n",
        "  repo: backend\n",
    );
    let out = update_app_config_tools_text(doc, &[Tool::Codex]).expect("rewrite ok");
    let a = app(&out);
    assert_eq!(a.spec_dir.as_deref(), Some("docs/specs"));
    let r = a.remote.as_ref().expect("remote section kept");
    assert_eq!(r.url.as_deref(), Some("https://team.example.com/x"));
    assert_eq!(r.repo.as_deref(), Some("backend"));
    // claude 落選移除；descriptor 原樣保留（保序）；codex 新入選 append 尾端。
    assert_eq!(a.tools.len(), 2);
    match &a.tools[0] {
        ToolEntry::Descriptor(d) => {
            assert_eq!(d.name.as_deref(), Some("xyz-harness"));
            assert_eq!(d.skills_dir.as_deref(), Some(".xyz/skills"));
            assert_eq!(d.instructions_file.as_deref(), Some("XYZ.md"));
        }
        other => panic!("expected descriptor first, got {other:?}"),
    }
    assert!(matches!(&a.tools[1], ToolEntry::Builtin(s) if s == "codex"));
    // 描述子的未知欄位也逐字保留（raw value carry-over）。
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    let tools = m.get("tools").and_then(|v| v.as_sequence()).expect("tools seq");
    assert_eq!(
        tools[0].get("future_field").and_then(|v| v.as_str()),
        Some("keep me")
    );
}

#[test]
fn tools_update_bad_yaml_is_a_loud_error() {
    for bad in ["tools: [unclosed", "just a top-level scalar"] {
        assert!(
            update_app_config_tools_text(bad, &[Tool::Claude]).is_err(),
            "must reject {bad:?}"
        );
    }
}

#[test]
fn tools_update_creates_tools_key_when_absent() {
    for doc in ["", "spec_dir: docs/specs\n"] {
        let out = update_app_config_tools_text(doc, &[Tool::Claude]).expect("rewrite ok");
        let a = app(&out);
        assert_eq!(a.tools.len(), 1, "for input {doc:?}");
        assert!(matches!(&a.tools[0], ToolEntry::Builtin(s) if s == "claude"));
    }
}

/// Spec example「built-in 選集轉換」第三列（codex → claude,codex）：兩者都在且不重複，
/// 同時鎖住 Implementation Contract 的「其他鍵保持可解析且值不變」——包含未知頂層鍵。
#[test]
fn tools_update_adds_missing_builtin_and_keeps_unknown_top_level_keys() {
    let doc = concat!(
        "tools:\n",
        "  - codex\n",
        "  - name: xyz-harness\n",
        "    skills_dir: .xyz/skills\n",
        "    instructions_file: XYZ.md\n",
        "future_top_level: keep me\n",
    );
    let out = update_app_config_tools_text(doc, &[Tool::Claude, Tool::Codex]).expect("rewrite ok");
    let a = app(&out);
    let builtins: Vec<&str> = a
        .tools
        .iter()
        .filter_map(|e| match e {
            ToolEntry::Builtin(s) => Some(s.as_str()),
            ToolEntry::Descriptor(_) => None,
        })
        .collect();
    assert_eq!(builtins, ["codex", "claude"], "既有項保序、新項 append，且不重複");
    assert!(a.tools.iter().any(|e| matches!(e, ToolEntry::Descriptor(_))));
    let m: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    assert_eq!(
        m.get("future_top_level").and_then(|v| v.as_str()),
        Some("keep me")
    );
}

#[test]
fn tools_update_empty_selection_keeps_descriptors_only() {
    let doc = "tools:\n  - claude\n  - name: xyz-harness\n    skills_dir: .xyz/skills\n    instructions_file: XYZ.md\n";
    let out = update_app_config_tools_text(doc, &[]).expect("rewrite ok");
    let a = app(&out);
    assert_eq!(a.tools.len(), 1);
    assert!(matches!(&a.tools[0], ToolEntry::Descriptor(_)));
}

fn mapping(text: &str) -> serde_yaml::Mapping {
    match serde_yaml::from_str::<serde_yaml::Value>(text).expect("parses") {
        serde_yaml::Value::Mapping(m) => m,
        other => panic!("expected a mapping, got {other:?}"),
    }
}

/// 鎖定基準：`.speclink.yaml` 不存在時 `write_remote_section` 建檔，且只寫入
/// remote 鍵。
#[test]
fn write_remote_section_creates_the_file_with_only_the_remote_key() {
    let root = TempCfgDir::new("write-creates");
    write_remote_section(&root.dir, "https://example.test/store", Some("acme/specs"))
        .expect("writes");
    let doc = mapping(&root.read_app_yaml());
    assert_eq!(doc.len(), 1, "a fresh file carries only the remote section: {doc:?}");
    let remote = doc.get("remote").expect("remote section").clone();
    assert_eq!(
        remote,
        serde_yaml::from_str::<serde_yaml::Value>(
            "url: https://example.test/store\nrepo: acme/specs\n"
        )
        .unwrap()
    );
}

/// 鎖定基準：寫入與移除 remote section 都不動其他頂層鍵——`spec_dir`、描述子
/// 物件（含其欄位）與未知鍵的值逐一保留。
#[test]
fn the_remote_section_verbs_keep_every_other_top_level_key() {
    let root = TempCfgDir::new("keeps-keys");
    let original = "spec_dir: docs/spec\n\
tools:\n\
  - claude\n\
  - name: my-harness\n\
    skills_dir: .my-harness/skills\n\
    invocation: tool-call\n\
future_key:\n\
  nested: value\n";
    root.app_yaml(original);
    let before = mapping(original);

    write_remote_section(&root.dir, "https://example.test/store", None).expect("writes");
    let after_write = mapping(&root.read_app_yaml());
    for key in ["spec_dir", "tools", "future_key"] {
        assert_eq!(
            after_write.get(key),
            before.get(key),
            "write_remote_section must keep '{key}' untouched"
        );
    }
    assert_eq!(
        after_write.get("remote"),
        Some(&serde_yaml::from_str::<serde_yaml::Value>("url: https://example.test/store\n").unwrap()),
        "a None repo writes url only"
    );

    assert!(remove_remote_section(&root.dir).expect("removes"), "the section was there");
    let after_remove = mapping(&root.read_app_yaml());
    assert!(after_remove.get("remote").is_none(), "the section is gone");
    for key in ["spec_dir", "tools", "future_key"] {
        assert_eq!(
            after_remove.get(key),
            before.get(key),
            "remove_remote_section must keep '{key}' untouched"
        );
    }
}

/// 鎖定基準：非 mapping 的 `.speclink.yaml` 讓兩支動詞以 `invalid .speclink.yaml`
/// 開頭的單行錯誤失敗，且不覆寫使用者的檔案。
#[test]
fn the_remote_section_verbs_refuse_a_non_mapping_document_without_writing() {
    let root = TempCfgDir::new("non-mapping");
    let original = "- claude\n- codex\n";
    root.app_yaml(original);

    for message in [
        write_remote_section(&root.dir, "https://example.test/store", None)
            .expect_err("refuses")
            .to_string(),
        remove_remote_section(&root.dir).expect_err("refuses").to_string(),
    ] {
        assert!(
            message.starts_with("invalid .speclink.yaml"),
            "single-line error naming the file: {message}"
        );
        assert!(!message.contains('\n'), "the error stays one line: {message}");
    }
    assert_eq!(root.read_app_yaml(), original, "a refused verb writes nothing");
}

/// 鎖定基準：沒有 remote 鍵時 `remove_remote_section` 回 `Ok(false)`，檔案位元級不變。
#[test]
fn remove_remote_section_is_a_no_op_without_a_remote_key() {
    let root = TempCfgDir::new("remove-noop");
    let original = "spec_dir: openspec\ntools:\n  - claude\n";
    root.app_yaml(original);
    assert!(!remove_remote_section(&root.dir).expect("no-op"), "nothing to remove");
    assert_eq!(root.read_app_yaml(), original, "the file is byte-identical");
}

// --- review 區塊：typed 結構與嚴格解析（review-rules-config） ---

#[test]
fn review_absent_parses_as_extend_with_three_empty_lists() {
    // spec Scenario 未寫 review 時為預設：review 鍵缺席（或為 null）等同 extend 與三個空清單。
    for doc in ["schema: spec-driven\n", "schema: spec-driven\nreview:\n"] {
        let w = WorkflowConfig::from_text(Some(doc)).expect("parses");
        assert_eq!(w.review(), ReviewConfig::default(), "for {doc:?}");
    }
    let r = ReviewConfig::default();
    assert_eq!(r.baseline, ReviewBaseline::Extend);
    assert!(r.critical.is_empty() && r.warning.is_empty() && r.suggestion.is_empty());
}

#[test]
fn review_replace_with_three_lists_parses() {
    // spec Example 嚴格解析的拒收面：baseline: replace、critical: [x] → 正常讀取。
    let w = WorkflowConfig::from_text(Some("review:\n  baseline: replace\n  critical: [x]\n"))
        .expect("parses");
    assert_eq!(w.review().baseline, ReviewBaseline::Replace);
    assert_eq!(w.review().critical, vec!["x".to_string()]);
    let doc = "review:\n  baseline: replace\n  critical:\n    - 所有 SQL 一律用參數化查詢\n  warning:\n    - 新增的公開 API 要有對應的測試\n  suggestion:\n    - 函式超過 50 行時宜拆分\n";
    let r = WorkflowConfig::from_text(Some(doc)).expect("parses").review();
    assert_eq!(r.baseline, ReviewBaseline::Replace);
    assert_eq!(r.critical, vec!["所有 SQL 一律用參數化查詢".to_string()]);
    assert_eq!(r.warning, vec!["新增的公開 API 要有對應的測試".to_string()]);
    assert_eq!(r.suggestion, vec!["函式超過 50 行時宜拆分".to_string()]);
    // 明寫 extend 與省略同義。
    let r = WorkflowConfig::from_text(Some("review:\n  baseline: extend\n")).expect("parses").review();
    assert_eq!(r, ReviewConfig::default());
}

#[test]
fn review_baseline_parse_is_the_case_sensitive_inverse_of_as_str() {
    // review-ticket-applied-rules D3：工單的 `**Rules**:` 與 config 共用同一組 token。
    for b in [ReviewBaseline::Extend, ReviewBaseline::Replace] {
        assert_eq!(ReviewBaseline::parse(b.as_str()), Some(b));
    }
    for bad in ["Extend", "REPLACE", " extend", "strict", ""] {
        assert_eq!(ReviewBaseline::parse(bad), None, "{bad:?} must not parse");
    }
}

#[test]
fn review_strict_parse_rejects_and_names_the_offending_key_or_value() {
    // spec Example 嚴格解析的拒收面：未知子鍵、大小寫不符的 baseline、清單寫成物件。
    for (doc, needle) in [
        ("review:\n  critcal: [x]\n", "critcal"),
        ("review:\n  baseline: Replace\n", "Replace"),
        ("review:\n  baseline: keep\n", "keep"),
        ("review:\n  critical: {a: b}\n", "critical"),
    ] {
        let err = WorkflowConfig::from_text(Some(doc))
            .expect_err(&format!("{doc:?} must be a config error"));
        assert_eq!(err.file, "speclink/config.yaml", "for {doc:?}");
        assert!(err.reason.contains(needle), "reason must name {needle:?}, got: {}", err.reason);
    }
}

#[test]
fn review_unknown_top_level_keys_stay_ignored() {
    // 頂層不加 deny_unknown_fields：未知頂層鍵照舊略過，嚴格度只在 review 底下。
    let w = WorkflowConfig::from_text(Some("future_key: keep me\nreview:\n  warning: [w]\n"))
        .expect("unknown top-level keys are ignored");
    assert_eq!(w.review().warning, vec!["w".to_string()]);
}

// --- update_workflow_config_text：review 區塊整塊代換（review-rules-config） ---

fn review_cfg(
    baseline: ReviewBaseline,
    critical: &[&str],
    warning: &[&str],
    suggestion: &[&str],
) -> ReviewConfig {
    let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect();
    ReviewConfig {
        baseline,
        critical: list(critical),
        warning: list(warning),
        suggestion: list(suggestion),
    }
}

/// 政策欄位回填現值、context 與 rules 不動，只交 review 變更集。
fn rewrite_review(doc: &str, review: Option<&ReviewConfig>) -> anyhow::Result<String> {
    update_workflow_config_text(doc, &wf_fields_of(doc), &ContentEdit { review, ..Default::default() })
}

/// review 鍵底下的原始 mapping（驗「不寫該鍵」用，typed 讀取看不出鍵是否在場）。
fn raw_review(out: &str) -> Option<serde_yaml::Mapping> {
    let m: serde_yaml::Mapping = serde_yaml::from_str(out).expect("mapping");
    m.get("review").map(|v| v.as_mapping().expect("review is a mapping").clone())
}

#[test]
fn review_some_replaces_the_whole_block() {
    let doc = "schema: spec-driven\nreview:\n  critical:\n    - old rule\n  warning:\n    - old warning\n";
    let want = review_cfg(ReviewBaseline::Extend, &["new one", "new two"], &[], &[]);
    let out = rewrite_review(doc, Some(&want)).expect("rewrite ok");
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("parses").review(), want);
}

#[test]
fn review_extend_writes_no_baseline_key_and_replace_does() {
    let doc = "schema: spec-driven\n";
    let out = rewrite_review(doc, Some(&review_cfg(ReviewBaseline::Extend, &["a"], &[], &[])))
        .expect("rewrite ok");
    assert!(!raw_review(&out).unwrap().contains_key("baseline"), "extend is the default: {out}");
    let out = rewrite_review(doc, Some(&review_cfg(ReviewBaseline::Replace, &["a"], &[], &[])))
        .expect("rewrite ok");
    assert_eq!(raw_review(&out).unwrap().get("baseline"), Some(&"replace".into()));
}

#[test]
fn review_empty_lists_are_not_written() {
    let out = rewrite_review(
        "schema: spec-driven\n",
        Some(&review_cfg(ReviewBaseline::Extend, &["a"], &[], &[])),
    )
    .expect("rewrite ok");
    let keys: Vec<String> = raw_review(&out)
        .unwrap()
        .keys()
        .map(|k| k.as_str().unwrap().to_string())
        .collect();
    assert_eq!(keys, vec!["critical".to_string()], "only the non-empty list is written: {out}");
}

#[test]
fn review_all_empty_removes_the_review_key() {
    // baseline 缺席（extend）且三個清單皆空 → 移除整個 review 鍵。
    let doc = "schema: spec-driven\nreview:\n  baseline: replace\n  critical:\n    - a\n";
    let out = rewrite_review(doc, Some(&ReviewConfig::default())).expect("rewrite ok");
    assert!(raw_review(&out).is_none(), "review key removed, got: {out}");
    assert_eq!(out, "schema: spec-driven\n");
    // 原本就沒有 review：檔案逐位元不變。
    let doc = "schema: spec-driven\nlocale: tw\n";
    assert_eq!(rewrite_review(doc, Some(&ReviewConfig::default())).unwrap(), doc);
    // replace 且三清單皆空：只留 baseline。
    let out = rewrite_review(doc, Some(&review_cfg(ReviewBaseline::Replace, &[], &[], &[])))
        .expect("rewrite ok");
    let review = raw_review(&out).expect("review kept for the baseline");
    assert_eq!(review.len(), 1, "only baseline: {out}");
}

#[test]
fn review_entries_are_trimmed_and_blank_entries_dropped() {
    let want = review_cfg(ReviewBaseline::Extend, &["  a  ", "", "   "], &["  "], &[]);
    let out = rewrite_review("{}", Some(&want)).expect("rewrite ok");
    let r = WorkflowConfig::from_text(Some(&out)).expect("parses").review();
    assert_eq!(r.critical, vec!["a".to_string()]);
    assert!(r.warning.is_empty() && !raw_review(&out).unwrap().contains_key("warning"));
}

#[test]
fn review_reserved_char_entries_round_trip_verbatim() {
    // spec Scenario 保留字元開頭的條目自動加引號：讀回逐字元一致。
    // 看起來像數字、布林、null 的條目同樣要加引號，否則讀回時被嚴格解析拒收。
    for evil in ["@開頭的規則", "`cargo test` 全綠", "*星號開頭", "&錨點開頭", "- 破折號開頭", "1", "true", "null", "~"] {
        let want = review_cfg(ReviewBaseline::Extend, &[], &[evil], &[]);
        let out = rewrite_review("schema: spec-driven\n", Some(&want)).expect("rewrite ok");
        let r = WorkflowConfig::from_text(Some(&out))
            .unwrap_or_else(|e| panic!("{evil:?} must stay parseable: {e}"))
            .review();
        assert_eq!(r.warning, vec![evil.to_string()], "round-trip for {evil:?}");
    }
}

#[test]
fn review_write_preserves_every_other_line_byte_for_byte() {
    let prefix = "# lead comment\nschema: spec-driven\n\nlocale: tw\ntdd: true\ncontext: |\n  line one\n\nrules:\n  tasks:\n    - keep me\n\n# review comment stays\n";
    let doc = format!("{prefix}review:\n  critical:\n    - old rule # inline comment is not kept\n");
    let want = review_cfg(ReviewBaseline::Replace, &["new rule"], &["w"], &[]);
    let out = rewrite_review(&doc, Some(&want)).expect("rewrite ok");
    assert!(out.starts_with(prefix), "lines outside review are byte-identical, got:\n{out}");
    let w = WorkflowConfig::from_text(Some(&out)).expect("parses");
    assert_eq!(w.review(), want);
    assert_eq!(w.context, wf(&doc).context);
    assert_eq!(w.rules, wf(&doc).rules);
    assert_eq!((w.locale.as_deref(), w.tdd), (Some("tw"), Some(true)));
    // review 在中段時，其後的鍵也逐位元保留。
    let doc = "schema: spec-driven\nreview:\n  warning:\n    - old\nfuture_key: keep # tail\n";
    let out = rewrite_review(doc, Some(&review_cfg(ReviewBaseline::Extend, &[], &["new"], &[])))
        .expect("rewrite ok");
    assert!(out.starts_with("schema: spec-driven\nreview:\n"), "got:\n{out}");
    assert!(out.ends_with("\nfuture_key: keep # tail\n"), "got:\n{out}");
}

#[test]
fn review_write_on_a_crlf_document_keeps_crlf_line_endings() {
    let doc = "schema: spec-driven\r\nlocale: tw\r\nreview:\r\n  critical:\r\n    - old\r\n";
    let want = review_cfg(ReviewBaseline::Replace, &["a"], &["b"], &["c"]);
    let out = rewrite_review(doc, Some(&want)).expect("rewrite ok");
    assert_all_crlf(&out);
    assert!(out.starts_with("schema: spec-driven\r\nlocale: tw\r\n"), "got: {out:?}");
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("parses").review(), want);
    // 新增（附加在檔尾）的 review 區塊同樣沿用 CRLF。
    let out = rewrite_review("schema: spec-driven\r\n", Some(&want)).expect("rewrite ok");
    assert_all_crlf(&out);
}

#[test]
fn review_none_leaves_the_review_block_untouched() {
    let block = "review:\n  baseline: replace # keep this comment\n  critical:\n    - a\n";
    let doc = format!("schema: spec-driven\ncontext: old\n{block}");
    let out = update_workflow_config_text(
        &doc,
        &wf_fields_of(&doc),
        &ContentEdit { context: ContextEdit::Set("new".into()), ..Default::default() },
    )
    .expect("rewrite ok");
    assert!(out.ends_with(block), "review block verbatim, got:\n{out}");
    assert_eq!(wf(&out).context.as_deref(), Some("new"));
}

#[test]
fn review_non_string_entries_are_rejected_not_coerced() {
    // audit（review-rules-config 2.4）：serde_yaml 預設把 1、true、空項目（null）轉成
    // "1"、"true"、"null" 字串——那會把不是規則的東西當成規則送進審查。清單項目必須
    // 是字串，否則整份 config 拒收並點名該清單。
    for (doc, needle) in [
        ("review:\n  critical: [1, 2]\n", "review.critical"),
        ("review:\n  warning:\n    - true\n", "review.warning"),
        ("review:\n  suggestion:\n    -\n", "review.suggestion"),
    ] {
        let err = WorkflowConfig::from_text(Some(doc))
            .expect_err(&format!("{doc:?} must be a config error"));
        assert!(err.reason.contains(needle), "reason names {needle:?}, got: {}", err.reason);
    }
    // 加引號的數字是字串；清單鍵留空（null）等同省略。
    let r = WorkflowConfig::from_text(Some("review:\n  critical: [\"1\"]\n  warning:\n"))
        .expect("parses")
        .review();
    assert_eq!(r.critical, vec!["1".to_string()]);
    assert!(r.warning.is_empty());
}

#[test]
fn review_entries_are_trimmed_and_blank_entries_dropped_on_read() {
    // review R10：讀取即整理——手寫的頭尾空白與空字串條目不進審查；CLI 改一條清單時
    // 原樣寫回的其他清單，值也就不會因寫入接縫的整理而改變。多行規則保留內部換行。
    let doc = "review:\n  critical:\n    - \"  a  \"\n    - \"\"\n    - b\n  warning: [\"  \"]\n  suggestion:\n    - |\n      line one\n      line two\n";
    let r = WorkflowConfig::from_text(Some(doc)).expect("parses").review();
    assert_eq!(r.critical, vec!["a".to_string(), "b".to_string()]);
    assert!(r.warning.is_empty());
    assert_eq!(r.suggestion, vec!["line one\nline two".to_string()]);
}

/// 每個換行都是 CRLF，且沒有重複的 CR（`replace("\r\n", "")` 抓不到 `\r\r\n`）。
fn assert_all_crlf(out: &str) {
    assert!(!out.contains("\r\r"), "no doubled CR: {out:?}");
    assert!(
        out.split('\n').rev().skip(1).all(|line| line.ends_with('\r')),
        "every line ends with CRLF: {out:?}"
    );
}

#[test]
fn every_block_write_on_a_crlf_document_keeps_crlf_line_endings() {
    // review R9：context、rules、review 三種區塊都沿用檔案的行尾——原地代換與附加在檔尾皆然。
    let rules = vec![("tasks".to_string(), vec!["a".to_string(), "b".to_string()])];
    let review = review_cfg(ReviewBaseline::Replace, &["c"], &[], &[]);
    for doc in ["schema: spec-driven\r\nlocale: tw\r\n", "schema: spec-driven\r\ncontext: |\r\n  old\r\nrules:\r\n  tasks:\r\n    - old\r\nreview:\r\n  warning:\r\n    - old\r\n"] {
        for edit in [
            ContentEdit { context: ContextEdit::Set("line one\nline two\n".into()), ..Default::default() },
            ContentEdit { rules: Some(&rules), ..Default::default() },
            ContentEdit { review: Some(&review), ..Default::default() },
        ] {
            let out = update_workflow_config_text(doc, &wf_fields_of(doc), &edit).expect("rewrite ok");
            assert_all_crlf(&out);
        }
    }
    let doc = "schema: spec-driven\r\n";
    let edit = ContentEdit { context: ContextEdit::Set("line one\nline two\n".into()), ..Default::default() };
    let out = update_workflow_config_text(doc, &wf_fields_of(doc), &edit).expect("rewrite ok");
    assert_eq!(wf(&out).context.as_deref(), Some("line one\nline two\n"), "CRLF in a block scalar reads back as LF");
}

// --- subagent_model 區塊：typed 結構與嚴格解析（station-subagent-model） ---

fn tool(name: &str) -> ToolName {
    ToolName::parse(name).expect("valid tool name")
}

fn model_map(pairs: &[(&str, &str)]) -> BTreeMap<ToolName, String> {
    pairs.iter().map(|(k, v)| (tool(k), v.to_string())).collect()
}

#[test]
fn subagent_model_absent_or_null_reads_as_three_empty_maps() {
    // spec Scenario 未寫 subagent_model 時為預設：缺席或 null 等同三個子鍵皆空。
    for doc in ["schema: spec-driven\n", "schema: spec-driven\nsubagent_model:\n"] {
        let w = WorkflowConfig::from_text(Some(doc)).expect("parses");
        assert_eq!(w.subagent_model(), SubagentModelConfig::default(), "for {doc:?}");
    }
    let s = SubagentModelConfig::default();
    assert!(s.review.is_empty() && s.verify.is_empty() && s.choices.is_empty());
}

#[test]
fn subagent_model_full_block_parses() {
    // spec Scenario --json 帶出子代理模型設定的同一份區塊。
    let doc = "subagent_model:\n  review:\n    claude: opus\n    codex: gpt-6.1-sol\n  verify:\n    claude: sonnet\n  choices:\n    codex:\n      - gpt-6.1-sol\n      - gpt-6-astra\n";
    let s = WorkflowConfig::from_text(Some(doc)).expect("parses").subagent_model();
    assert_eq!(s.review, model_map(&[("claude", "opus"), ("codex", "gpt-6.1-sol")]));
    assert_eq!(s.verify, model_map(&[("claude", "sonnet")]));
    assert_eq!(
        s.choices.get("codex"),
        Some(&vec!["gpt-6.1-sol".to_string(), "gpt-6-astra".to_string()])
    );
    assert_eq!(s.choices.len(), 1);
}

#[test]
fn subagent_model_strict_parse_rejects_and_names_the_offending_key_or_value() {
    // spec Example 嚴格解析的判定：拒收的五列，外加清單條目與 verify 值不是字串。
    for (doc, needle) in [
        ("subagent_model:\n  reveiw: {claude: opus}\n", "reveiw"),
        ("subagent_model:\n  review: {Claude: opus}\n", "Claude"),
        ("subagent_model:\n  review: {claude: 3}\n", "claude"),
        ("subagent_model:\n  review: [claude]\n", "review"),
        ("subagent_model:\n  choices: {codex: gpt-6.1-sol}\n", "codex"),
        ("subagent_model:\n  choices: {codex: [1]}\n", "codex"),
        ("subagent_model:\n  verify: {claude: true}\n", "claude"),
        ("subagent_model:\n  verify: {claude_code: opus}\n", "claude_code"),
    ] {
        let err = WorkflowConfig::from_text(Some(doc))
            .expect_err(&format!("{doc:?} must be a config error"));
        assert_eq!(err.file, "speclink/config.yaml", "for {doc:?}");
        assert!(err.reason.contains(needle), "reason must name {needle:?}, got: {}", err.reason);
    }
}

#[test]
fn subagent_model_accepts_any_kebab_case_tool_and_unchecked_model_names() {
    // spec Example 嚴格解析的判定：正常讀取的三列。
    let s = WorkflowConfig::from_text(Some(
        "subagent_model:\n  review: {claude: opus, my-agent: some-model}\n",
    ))
    .expect("parses")
    .subagent_model();
    assert_eq!(s.review, model_map(&[("claude", "opus"), ("my-agent", "some-model")]));
    let s = WorkflowConfig::from_text(Some("subagent_model:\n  review: {claude: not-a-real-model}\n"))
        .expect("model names are not checked")
        .subagent_model();
    assert_eq!(s.review, model_map(&[("claude", "not-a-real-model")]));
}

#[test]
fn subagent_model_blank_values_read_as_not_set_and_entries_are_trimmed() {
    // 空白或 null 的格子讀作沒設定；值去頭尾空白；清單空白條目略過、null 清單讀作空。
    let doc = "subagent_model:\n  review:\n    claude: \"  \"\n    codex:\n    copilot: \"  opus  \"\n  choices:\n    codex:\n      - \"  a  \"\n      - \"\"\n      - b\n    pi:\n";
    let s = WorkflowConfig::from_text(Some(doc)).expect("parses").subagent_model();
    assert_eq!(s.review, model_map(&[("copilot", "opus")]));
    assert_eq!(s.choices.get("codex"), Some(&vec!["a".to_string(), "b".to_string()]));
    assert!(!s.choices.contains_key("pi"), "an empty list is no custom list: {:?}", s.choices);
}

#[test]
fn subagent_model_unknown_top_level_keys_stay_ignored() {
    let w = WorkflowConfig::from_text(Some("future_key: x\nsubagent_model:\n  verify: {claude: sonnet}\n"))
        .expect("unknown top-level keys are ignored");
    assert_eq!(w.subagent_model().verify, model_map(&[("claude", "sonnet")]));
}

#[test]
fn builtin_subagent_models_list_only_the_claude_short_names() {
    assert_eq!(BUILTIN_SUBAGENT_MODELS, &[("claude", &["sonnet", "opus", "haiku", "fable"][..])]);
}

#[test]
fn tool_name_parse_follows_the_descriptor_kebab_case_rule() {
    for ok in ["claude", "codex", "my-agent", "a1"] {
        assert_eq!(ToolName::parse(ok).map(|t| t.to_string()), Ok(ok.to_string()), "{ok:?} is a valid tool name");
    }
    for bad in ["Claude", "a", "-x", "x-", "a--b", "claude_code", "", "my agent"] {
        let err = ToolName::parse(bad).expect_err(&format!("{bad:?} must be rejected"));
        assert!(err.contains("kebab-case"), "message names the rule, got: {err}");
    }
}

// --- update_workflow_config_text：subagent_model 區塊整塊代換（station-subagent-model） ---

fn subagent_cfg(review: &[(&str, &str)], verify: &[(&str, &str)], choices: &[(&str, &[&str])]) -> SubagentModelConfig {
    SubagentModelConfig {
        review: model_map(review),
        verify: model_map(verify),
        choices: choices
            .iter()
            .map(|(k, v)| (tool(k), v.iter().map(|s| s.to_string()).collect()))
            .collect(),
    }
}

/// 政策欄位回填現值、其他區塊不動，只交 subagent_model 變更集。
fn rewrite_subagent(doc: &str, s: &SubagentModelConfig) -> anyhow::Result<String> {
    update_workflow_config_text(doc, &wf_fields_of(doc), &ContentEdit { subagent_model: Some(s), ..Default::default() })
}

#[test]
fn subagent_model_some_replaces_the_whole_block() {
    let doc = "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus\n  verify:\n    codex: old\n";
    let want = subagent_cfg(&[("claude", "sonnet")], &[], &[("codex", &["gpt-6.1-sol", "gpt-6-astra"])]);
    let out = rewrite_subagent(doc, &want).expect("rewrite ok");
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("parses").subagent_model(), want);
}

#[test]
fn subagent_model_cleans_blank_values_and_empty_lists() {
    let want = subagent_cfg(&[("claude", "  opus  "), ("codex", "   ")], &[], &[("codex", &["  a  ", "", " "]), ("pi", &[])]);
    let out = rewrite_subagent("schema: spec-driven\n", &want).expect("rewrite ok");
    let raw: serde_yaml::Mapping = serde_yaml::from_str(&out).expect("mapping");
    let block = raw.get("subagent_model").and_then(|v| v.as_mapping()).expect("block written");
    let review = block.get("review").and_then(|v| v.as_mapping()).expect("review written");
    assert_eq!(review.len(), 1, "the blank codex cell is not written: {out}");
    assert!(!block.contains_key("verify"), "an empty station is not written: {out}");
    let s = WorkflowConfig::from_text(Some(&out)).expect("parses").subagent_model();
    assert_eq!(s, subagent_cfg(&[("claude", "opus")], &[], &[("codex", &["a"])]));
}

#[test]
fn subagent_model_all_empty_removes_the_key() {
    let doc = "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus\n";
    let out = rewrite_subagent(doc, &SubagentModelConfig::default()).expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n");
    let doc = "schema: spec-driven\nlocale: tw\n";
    assert_eq!(rewrite_subagent(doc, &SubagentModelConfig::default()).unwrap(), doc, "absent stays absent");
}

#[test]
fn subagent_model_tools_are_written_in_alphabetical_order() {
    let want = subagent_cfg(&[("codex", "b"), ("claude", "a"), ("my-agent", "c")], &[], &[]);
    let out = rewrite_subagent("schema: spec-driven\n", &want).expect("rewrite ok");
    let (claude, codex, mine) = (out.find("claude:").unwrap(), out.find("codex:").unwrap(), out.find("my-agent:").unwrap());
    assert!(claude < codex && codex < mine, "alphabetical order, got:\n{out}");
}

#[test]
fn subagent_model_reserved_char_names_round_trip_verbatim() {
    for evil in ["@model", "`x`", "*star", "- dash", "1", "true", "null", "~", "a: b"] {
        let want = subagent_cfg(&[("claude", evil)], &[], &[("codex", &[evil])]);
        let out = rewrite_subagent("schema: spec-driven\n", &want).expect("rewrite ok");
        let s = WorkflowConfig::from_text(Some(&out))
            .unwrap_or_else(|e| panic!("{evil:?} must stay parseable: {e}"))
            .subagent_model();
        assert_eq!(s, want, "round-trip for {evil:?}");
    }
}

#[test]
fn subagent_model_write_preserves_every_other_line_byte_for_byte() {
    let prefix = "# lead comment\nschema: spec-driven\n\nlocale: tw\ntdd: true\ncontext: |\n  line one\n\nreview:\n  critical:\n    - keep me # stays\n\n";
    let doc = format!("{prefix}subagent_model:\n  review:\n    claude: opus # inline comment is not kept\n");
    let want = subagent_cfg(&[("claude", "sonnet")], &[("codex", "gpt-6.1-sol")], &[]);
    let out = rewrite_subagent(&doc, &want).expect("rewrite ok");
    assert!(out.starts_with(prefix), "lines outside subagent_model are byte-identical, got:\n{out}");
    assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("parses").subagent_model(), want);
    // 區塊在中段時，其後的鍵也逐位元保留。
    let doc = "schema: spec-driven\nsubagent_model:\n  verify:\n    claude: old\nfuture_key: keep # tail\n";
    let out = rewrite_subagent(doc, &want).expect("rewrite ok");
    assert!(out.ends_with("\nfuture_key: keep # tail\n"), "got:\n{out}");
}

#[test]
fn subagent_model_write_on_a_crlf_document_keeps_crlf_line_endings() {
    let want = subagent_cfg(&[("claude", "opus")], &[], &[("codex", &["a", "b"])]);
    for doc in [
        "schema: spec-driven\r\nlocale: tw\r\n",
        "schema: spec-driven\r\nsubagent_model:\r\n  review:\r\n    claude: old\r\nlocale: tw\r\n",
    ] {
        let out = rewrite_subagent(doc, &want).expect("rewrite ok");
        assert_all_crlf(&out);
        assert_eq!(WorkflowConfig::from_text(Some(&out)).expect("parses").subagent_model(), want);
    }
}

#[test]
fn subagent_model_none_leaves_the_block_untouched() {
    let block = "subagent_model:\n  review:\n    claude: opus # keep this comment\n";
    let doc = format!("schema: spec-driven\ncontext: old\n{block}");
    let out = update_workflow_config_text(
        &doc,
        &wf_fields_of(&doc),
        &ContentEdit { context: ContextEdit::Set("new".into()), ..Default::default() },
    )
    .expect("rewrite ok");
    assert!(out.ends_with(block), "subagent_model block verbatim, got:\n{out}");
}

#[test]
fn subagent_model_duplicate_tool_names_fail_closed() {
    // review R1-W2：serde 的 BTreeMap 遇到重複鍵會留最後一個；讀取端要和寫入端一樣拒收，
    // 不能讓手改出的兩行 claude 靜默只剩一行。
    for (doc, needle) in [
        ("subagent_model:\n  review:\n    claude: opus\n    claude: sonnet\n", "claude"),
        ("subagent_model:\n  verify:\n    codex: a\n    codex: b\n", "codex"),
        ("subagent_model:\n  choices:\n    pi: [a]\n    pi: [b]\n", "pi"),
    ] {
        let err = WorkflowConfig::from_text(Some(doc))
            .expect_err(&format!("{doc:?} must be a config error"));
        assert!(err.reason.contains("duplicate") && err.reason.contains(needle), "reason names the tool, got: {}", err.reason);
    }
}

// --- changed_keys：寫入前後解析結果的差異鍵（workflow-config-commands D2）---

/// `before` 為 None 代表檔案原本不存在。
fn keys_between(before: Option<&str>, after: &str) -> Vec<String> {
    let before = WorkflowConfig::from_text(before).expect("before parses");
    let after = WorkflowConfig::from_text(Some(after)).expect("after parses");
    changed_keys(&before, &after).iter().map(ToString::to_string).collect()
}

#[test]
fn policy_keys_parse_back_from_their_names_and_nothing_else() {
    for key in PolicyKey::ALL {
        assert_eq!(PolicyKey::parse(key.as_str()), Some(key));
    }
    assert_eq!(PolicyKey::list(), "locale, spec_locale, tdd, audit, worktree, conversation");
    for word in ["schema", "TDD", " tdd", ""] {
        assert_eq!(PolicyKey::parse(word), None, "{word:?}");
    }
}

const KEYS_BASE: &str = "schema: spec-driven\nlocale: tw\ntdd: false\n";

#[test]
fn changed_keys_match_the_spec_example_table() {
    // Spec workflow-config「流程設定的寫入經命令執行層」Example「各種編輯的變動鍵」（逐列）。
    let rows: [(&str, String, &str); 6] = [
        ("set locale ja", "schema: spec-driven\nlocale: ja\ntdd: false\n".to_string(), "locale"),
        ("context 取代成新的文字", format!("{KEYS_BASE}context: |\n  new text\n"), "context"),
        (
            "rules proposal 取代成兩條規則",
            format!("{KEYS_BASE}rules:\n  proposal:\n  - one\n  - two\n"),
            "rules.proposal",
        ),
        (
            "review critical 取代成一條規則",
            format!("{KEYS_BASE}review:\n  critical:\n  - one\n"),
            "review.critical",
        ),
        ("review baseline replace", format!("{KEYS_BASE}review:\n  baseline: replace\n"), "review.baseline"),
        (
            "subagent-model review claude opus",
            format!("{KEYS_BASE}subagent_model:\n  review:\n    claude: opus\n"),
            "subagent_model.review",
        ),
    ];
    for (edit, after, key) in rows {
        assert_eq!(keys_between(Some(KEYS_BASE), &after), [key], "{edit}");
    }
}

#[test]
fn changed_keys_reports_a_toggle_that_moved() {
    // Spec scenario「set 回報變動的鍵」：tdd false → true。
    assert_eq!(keys_between(Some("tdd: false\n"), "tdd: true\n"), ["tdd"]);
    // false 不落鍵：缺席與 false 是同一個狀態，不算變動。
    assert_eq!(keys_between(Some("schema: spec-driven\n"), "schema: spec-driven\ntdd: false\n"), [""; 0]);
}

#[test]
fn changed_keys_is_empty_when_only_layout_or_comments_changed() {
    let before = "schema: spec-driven\nlocale: tw\nrules:\n  tasks:\n  - one\n";
    let after = "# a new comment\nschema:   spec-driven\n\nlocale: \"tw\"   # trailing\nrules:\n  tasks: [one]\n";
    assert_eq!(keys_between(Some(before), after), [""; 0]);
}

#[test]
fn changed_keys_lists_every_set_key_when_the_file_did_not_exist() {
    let after = "schema: my-flow\nlocale: ja\naudit: true\ncontext: hi\nrules:\n  tasks:\n  - one\nreview:\n  warning:\n  - w\n";
    assert_eq!(
        keys_between(None, after),
        ["schema", "locale", "audit", "context", "rules.tasks", "review.warning"]
    );
}

#[test]
fn changed_keys_come_back_in_the_fixed_order() {
    let before = "rules:\n  tasks:\n  - gone\n";
    let after = "\
subagent_model:
  choices:
    codex: [a]
  verify:
    claude: sonnet
  review:
    claude: opus
review:
  suggestion: [s]
  warning: [w]
  critical: [c]
  baseline: replace
rules:
  specs: [r]
  design: [r]
context: text
worktree: true
audit: true
tdd: true
spec_locale: auto
locale: ja
schema: my-flow
";
    assert_eq!(
        keys_between(Some(before), after),
        [
            "schema",
            "locale",
            "spec_locale",
            "tdd",
            "audit",
            "worktree",
            "context",
            "rules.design",
            "rules.specs",
            "rules.tasks",
            "review.baseline",
            "review.critical",
            "review.warning",
            "review.suggestion",
            "subagent_model.review",
            "subagent_model.verify",
            "subagent_model.choices",
        ]
    );
}

// --- 移除鍵或區塊時收掉多出來的空行（desktop-conversation-wording-setting D6）---

/// 新增時補的空行，移除時要收回來：`speclink init` 的範本經「新增再移除」逐位元回到原文。
#[test]
fn add_then_remove_returns_the_init_template_byte_for_byte() {
    let template = crate::init::WORKFLOW_CONFIG_TEMPLATE;
    let rules_add = [("proposal".to_string(), vec!["r1".to_string()])];
    let rules_none: [(String, Vec<String>); 0] = [];
    let review_add = review_cfg(ReviewBaseline::Extend, &["x"], &[], &[]);
    let review_none = review_cfg(ReviewBaseline::Extend, &[], &[], &[]);
    let model_add = subagent_cfg(&[("claude", "opus")], &[], &[]);
    let model_none = subagent_cfg(&[], &[], &[]);
    let none = WorkflowPolicyFields::default();
    let cases: Vec<(&str, WorkflowPolicyFields, ContentEdit, ContentEdit)> = vec![
        ("tdd", WorkflowPolicyFields { tdd: true, ..Default::default() }, ContentEdit::default(), ContentEdit::default()),
        (
            "locale",
            WorkflowPolicyFields { locale: Some("tw".into()), ..Default::default() },
            ContentEdit::default(),
            ContentEdit::default(),
        ),
        (
            "conversation",
            WorkflowPolicyFields { conversation: Some("technical".into()), ..Default::default() },
            ContentEdit::default(),
            ContentEdit::default(),
        ),
        (
            "context",
            none.clone(),
            ContentEdit { context: ContextEdit::Set("hello\n".into()), ..Default::default() },
            ContentEdit { context: ContextEdit::Remove, ..Default::default() },
        ),
        (
            "rules",
            none.clone(),
            ContentEdit { rules: Some(&rules_add), ..Default::default() },
            ContentEdit { rules: Some(&rules_none), ..Default::default() },
        ),
        (
            "review",
            none.clone(),
            ContentEdit { review: Some(&review_add), ..Default::default() },
            ContentEdit { review: Some(&review_none), ..Default::default() },
        ),
        (
            "subagent_model",
            none.clone(),
            ContentEdit { subagent_model: Some(&model_add), ..Default::default() },
            ContentEdit { subagent_model: Some(&model_none), ..Default::default() },
        ),
    ];
    for (label, fields, add, remove) in cases {
        let added = update_workflow_config_text(template, &fields, &add).expect("add ok");
        assert_ne!(added, template, "{label}: the add step must change the file");
        let back = update_workflow_config_text(&added, &none, &remove).expect("remove ok");
        assert_eq!(back, template, "{label}: add then remove must return the original");
    }
}

/// 規格 Example「前後一行的組合」：被移除段前後最近的留下來的行決定收不收空行。
#[test]
fn removal_drops_one_blank_line_by_its_neighbours() {
    let rows = [
        ("schema: spec-driven\n\ntdd: true\n\n# 註解\n", "schema: spec-driven\n\n# 註解\n"),
        ("tdd: true\n\n# 註解\n", "# 註解\n"),
        ("schema: spec-driven\n\ntdd: true\n", "schema: spec-driven\n"),
        (
            "schema: spec-driven\n# 說明 tdd\ntdd: true\n\n# 註解\n",
            "schema: spec-driven\n# 說明 tdd\n\n# 註解\n",
        ),
        ("schema: spec-driven\n\n\ntdd: true\n\n# 註解\n", "schema: spec-driven\n\n\n# 註解\n"),
    ];
    for (before, after) in rows {
        let out = update_workflow_config_text(before, &WorkflowPolicyFields::default(), &ContentEdit::default())
            .expect("rewrite ok");
        assert_eq!(out, after, "from {before:?}");
    }
}

/// 沒有移除任何鍵的寫入（原位改值）不動空行，連使用者自己的兩行空行也留著。
#[test]
fn a_write_that_removes_nothing_keeps_every_blank_line() {
    let doc = "schema: spec-driven\n\nlocale: tw\n\n\n# 註解\n";
    let fields = WorkflowPolicyFields { locale: Some("ja".into()), ..Default::default() };
    let out = update_workflow_config_text(doc, &fields, &ContentEdit::default()).expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\nlocale: ja\n\n\n# 註解\n");
}

/// 同一次寫入移除 conversation 又新增 tdd：插入區塊與前後內容之間仍各恰一空行。
#[test]
fn removing_and_adding_in_one_write_keeps_one_blank_line_around_the_block() {
    let template = crate::init::WORKFLOW_CONFIG_TEMPLATE;
    let technical = WorkflowPolicyFields { conversation: Some("technical".into()), ..Default::default() };
    let tdd_on = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let with_conversation = update_workflow_config_text(template, &technical, &ContentEdit::default()).unwrap();
    let swapped = update_workflow_config_text(&with_conversation, &tdd_on, &ContentEdit::default()).unwrap();
    let direct = update_workflow_config_text(template, &tdd_on, &ContentEdit::default()).unwrap();
    assert!(swapped.starts_with("schema: spec-driven\n\ntdd: true\n\n# Workflow policy"), "got: {swapped}");
    assert_eq!(swapped, direct);
}

/// CRLF 檔：只有 `\r\n` 的行也算空行，新增再移除逐位元回到原文，行尾不混用。
#[test]
fn crlf_add_then_remove_returns_the_original() {
    let template = crate::init::WORKFLOW_CONFIG_TEMPLATE.replace('\n', "\r\n");
    let tdd_on = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let added = update_workflow_config_text(&template, &tdd_on, &ContentEdit::default()).unwrap();
    let back = update_workflow_config_text(&added, &WorkflowPolicyFields::default(), &ContentEdit::default()).unwrap();
    assert_eq!(back, template);
    assert!(!back.replace("\r\n", "").contains('\n'), "a bare LF slipped in");
}

/// 使用者在被移除的鍵之後自己寫了兩行空行：只少一行，第二行留著。
#[test]
fn a_users_second_blank_line_after_the_removed_key_stays() {
    let out = update_workflow_config_text(
        "schema: spec-driven\n\ntdd: true\n\n\n# 註解\n",
        &WorkflowPolicyFields::default(),
        &ContentEdit::default(),
    )
    .expect("rewrite ok");
    assert_eq!(out, "schema: spec-driven\n\n\n# 註解\n");
}

/// 規格「空行屬於前一個值時不收」：`|+` 的 context 以一行空行結尾，那一行是值的一部分。
/// 清掉附加在它後面的 rules 時不能收它——收了 context 就少一個換行，寫入會被自己的比對拒絕。
#[test]
fn a_blank_line_that_ends_a_block_scalar_value_is_not_dropped() {
    let none = WorkflowPolicyFields::default();
    let with_context = update_workflow_config_text(
        "schema: spec-driven\n",
        &none,
        &ContentEdit { context: ContextEdit::Set("foo\n\n".into()), ..Default::default() },
    )
    .expect("context saves");
    assert_eq!(with_context, "schema: spec-driven\n\ncontext: |+\n  foo\n\n");
    let rules_add = [("proposal".to_string(), vec!["r1".to_string()])];
    let rules_none: [(String, Vec<String>); 0] = [];
    let added =
        update_workflow_config_text(&with_context, &none, &ContentEdit { rules: Some(&rules_add), ..Default::default() })
            .expect("rules save");
    let back =
        update_workflow_config_text(&added, &none, &ContentEdit { rules: Some(&rules_none), ..Default::default() })
            .expect("clearing the rules must not be refused");
    assert_eq!(back, with_context);
    assert_eq!(wf(&back).context.as_deref(), Some("foo\n\n"));
}

/// 規格 Example「差一行的兩種情況」：新增時補的空行不是恰一行時，來回一次後差一行，之後不再增減。
#[test]
fn a_round_trip_that_did_not_add_exactly_one_blank_settles_one_line_off() {
    let none = WorkflowPolicyFields::default();
    let tdd_on = WorkflowPolicyFields { tdd: true, ..Default::default() };
    let rules_add = [("proposal".to_string(), vec!["r1".to_string()])];
    let rules_none: [(String, Vec<String>); 0] = [];
    let rows = [
        (
            "schema: spec-driven\ncontext: foo\n",
            (&tdd_on, ContentEdit::default()),
            ContentEdit::default(),
            "schema: spec-driven\n\ncontext: foo\n",
        ),
        (
            "schema: spec-driven\n\n",
            (&none, ContentEdit { rules: Some(&rules_add), ..Default::default() }),
            ContentEdit { rules: Some(&rules_none), ..Default::default() },
            "schema: spec-driven\n",
        ),
    ];
    for (before, (add_fields, add), remove, settled) in rows {
        let mut doc = before.to_string();
        for round in 1..=2 {
            let added = update_workflow_config_text(&doc, add_fields, &add).expect("add ok");
            doc = update_workflow_config_text(&added, &none, &remove).expect("remove ok");
            assert_eq!(doc, settled, "from {before:?}, round {round}");
        }
    }
}

/// 整組政策欄位可以直接從設定頁送來的 camelCase 物件讀出；漏帶布林欄位是錯誤，不會靜靜當成 false。
#[test]
fn policy_fields_read_from_the_settings_page_object() {
    let fields: WorkflowPolicyFields = serde_json::from_str(
        r#"{"locale":"tw","specLocale":"auto","tdd":true,"audit":false,"worktree":true,"conversation":null}"#,
    )
    .expect("whole object reads");
    assert_eq!(
        fields,
        WorkflowPolicyFields {
            locale: Some("tw".into()),
            spec_locale: Some("auto".into()),
            tdd: true,
            audit: false,
            worktree: true,
            conversation: None,
        }
    );
    let missing = serde_json::from_str::<WorkflowPolicyFields>(
        r#"{"locale":null,"specLocale":null,"audit":false,"worktree":false,"conversation":null}"#,
    );
    assert!(missing.is_err(), "a missing tdd must be an error");
}
