//! `speclink workflow-config` — the CLI verb that manages `speclink/config.yaml`
//! (workflow policy, context, rules), in both fs and remote mode.
//!
//! fs mode reads and writes the file through the workspace; remote mode reads
//! the server document with its revision, applies the SAME core rewrite, and
//! writes back guarded by that revision. Both share one rendering path, so the
//! `--json` payload shape is asserted identically for each.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use crate::change_landing::git;
use speclink_core::init::ASSET_VERSION;
use speclink_core::testkit::{set_skill_version, write_skill_file};

// --- fs fixture ---

/// A workflow config with a value in every surface the verb touches: two policy
/// keys set (locale, tdd), two left unset (spec_locale, audit), a context block,
/// and two rule sections.
const WF_YAML: &str = "\
schema: spec-driven
locale: tw
tdd: true
context: |
  Project context line one.
  Line two.
rules:
  design:
  - Name the crate boundary
  - List one alternative
  tasks:
  - Use checkbox format
";

const BAD_YAML: &str = ": not yaml : [\n";

struct TempProject {
    dir: PathBuf,
}

impl TempProject {
    fn new(tag: &str, wf_yaml: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!(
            "speclink-cli-workflow-config-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("speclink")).unwrap();
        std::fs::write(dir.join(".speclink.yaml"), "tools:\n  - claude\n").unwrap();
        std::fs::write(dir.join("speclink").join("config.yaml"), wf_yaml).unwrap();
        TempProject { dir }
    }

    fn config_path(&self) -> PathBuf {
        self.dir.join("speclink").join("config.yaml")
    }

    fn config_bytes(&self) -> Vec<u8> {
        std::fs::read(self.config_path()).expect("read config.yaml")
    }

    fn config_text(&self) -> String {
        std::fs::read_to_string(self.config_path()).expect("read config.yaml")
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
        cmd.args(args).current_dir(&self.dir).env("NO_COLOR", "1");
        for key in [
            "SPECLINK_LOCALE",
            "SPECLINK_SPEC_LOCALE",
            "SPECLINK_TDD",
            "SPECLINK_AUDIT",
            "SPECLINK_WORKTREE",
            "SPECLINK_CONVERSATION",
            "SPECLINK_STORE_URL",
        ] {
            cmd.env_remove(key);
        }
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().expect("run speclink binary")
    }

    fn run_env(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let mut cmd = self.cmd(args);
        for (k, v) in envs {
            cmd.env(k, v);
        }
        cmd.output().expect("run speclink binary")
    }

    fn run_stdin(&self, args: &[&str], stdin: &str) -> Output {
        run_with_stdin(self.cmd(args), stdin)
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub(crate) fn run_with_stdin(mut cmd: Command, stdin: &str) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn speclink binary");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().expect("wait speclink binary")
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn json_of(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!("stdout is JSON ({e}): {}", stdout_of(out));
    })
}

// --- show (fs) ---

#[test]
fn show_prints_canonical_policy_context_and_rules() {
    // Spec scenario fs 模式顯示正典值.
    let p = TempProject::new("show-human", WF_YAML);
    let out = p.run(&["workflow-config", "show"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let text = stdout_of(&out);
    assert!(text.contains("locale"), "policy fields listed: {text}");
    assert!(text.contains("tw"), "locale value shown: {text}");
    let tdd_line = text.lines().find(|l| l.contains("tdd")).unwrap_or_default();
    assert!(tdd_line.contains("on"), "tdd shown as on: {text}");
    let audit_line = text.lines().find(|l| l.contains("audit")).unwrap_or_default();
    assert!(
        audit_line.contains("unset") && audit_line.contains("off"),
        "audit shown as unset with its default: {text}"
    );
    let worktree_line = text.lines().find(|l| l.contains("worktree")).unwrap_or_default();
    assert!(
        worktree_line.contains("unset") && worktree_line.contains("off"),
        "worktree shown as unset with its default: {text}"
    );
    let context_line = text.lines().find(|l| l.contains("context")).unwrap_or_default();
    assert!(context_line.contains('2'), "context line count shown: {text}");
    let rules_line = text.lines().find(|l| l.contains("rules")).unwrap_or_default();
    assert!(
        rules_line.contains("design") && rules_line.contains('2'),
        "rules section counts shown: {text}"
    );
    assert!(!text.contains('\u{1b}'), "no ANSI escapes: {text:?}");
}

#[test]
fn show_json_payload_is_camel_case_with_null_for_unset() {
    // Spec scenario --json payload 形狀.
    let p = TempProject::new("show-json", WF_YAML);
    let out = p.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload = json_of(&out);
    assert_eq!(payload["locale"], "tw");
    assert!(payload["specLocale"].is_null(), "unset specLocale is null: {payload}");
    assert_eq!(payload["tdd"], true);
    assert_eq!(payload["audit"], false, "unset tdd/audit read as false");
    assert_eq!(payload["worktree"], false, "unset worktree reads as false");
    assert!(
        payload["context"].as_str().unwrap().contains("Project context line one."),
        "context text carried: {payload}"
    );
    assert_eq!(
        payload["rules"]["design"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["Name the crate boundary", "List one alternative"]
    );
    let keys: Vec<&str> = payload.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert!(!keys.contains(&"spec_locale"), "no snake_case keys: {keys:?}");
}

#[test]
fn show_json_reports_the_canonical_value_not_the_env_override() {
    // Spec scenario show 不應用環境變數覆寫.
    let p = TempProject::new("show-env", WF_YAML);
    let out = p.run_env(
        &["workflow-config", "show", "--json"],
        &[("SPECLINK_TDD", "false")],
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(json_of(&out)["tdd"], true, "canonical value wins over the env layer");
}

#[test]
fn show_fails_closed_on_an_unparseable_config() {
    // Spec scenario 壞 config fail-closed.
    let p = TempProject::new("show-bad", BAD_YAML);
    let out = p.run(&["workflow-config", "show"]);
    assert!(!out.status.success(), "must exit non-zero on a broken config");
    assert!(
        stderr_of(&out).contains("speclink/config.yaml"),
        "stderr names the file: {}",
        stderr_of(&out)
    );
    assert!(stdout_of(&out).trim().is_empty(), "no payload on stdout");
}

// --- set (fs) ---

#[test]
fn set_locale_writes_the_key_and_preserves_the_others() {
    // Spec scenario 設定 locale 保留其他鍵.
    let p = TempProject::new("set-locale", WF_YAML);
    let out = p.run(&["workflow-config", "set", "locale", "ja"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    // 手術改寫：僅 locale 行變動，其餘行逐位元保留（不再整檔重排）。
    assert_eq!(p.config_text(), WF_YAML.replace("locale: tw", "locale: ja"));
}

#[test]
fn set_leaves_no_temp_residue_beside_the_config() {
    // Spec scenario 設定寫入走同一原子入口——觀察面：寫入成功後 speclink/ 無暫存
    // 殘留、config.yaml 為完整全文。
    let p = TempProject::new("set-atomic-face", WF_YAML);
    let out = p.run(&["workflow-config", "set", "locale", "ja"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let residue: Vec<String> = std::fs::read_dir(p.dir.join("speclink"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(residue.is_empty(), "temp residue left behind: {residue:?}");
    assert_eq!(p.config_text(), WF_YAML.replace("locale: tw", "locale: ja"));
}

#[test]
fn set_rejects_an_unknown_key_without_touching_the_file() {
    // Spec scenario 未知 key 拒絕.
    let p = TempProject::new("set-unknown", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "theme", "dark"]);
    assert!(!out.status.success(), "unknown key must exit non-zero");
    let err = stderr_of(&out);
    for key in ["locale", "spec_locale", "tdd", "audit", "worktree", "conversation"] {
        assert!(err.contains(key), "stderr lists the accepted keys ({key}): {err}");
    }
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn set_rejects_a_non_boolean_toggle_value() {
    // Spec scenario 非法布林值拒絕.
    let p = TempProject::new("set-bad-bool", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "tdd", "yes"]);
    assert!(!out.status.success(), "non-boolean value must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("tdd"), "stderr names the key: {err}");
    assert!(
        err.contains("true") && err.contains("false"),
        "stderr states the accepted values: {err}"
    );
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn set_false_removes_the_key() {
    // Spec scenario 設 false 移除鍵.
    let p = TempProject::new("set-false", "schema: spec-driven\naudit: true\n");
    let out = p.run(&["workflow-config", "set", "audit", "false"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    // 手術改寫：僅 audit 鍵行被移除，其餘行逐位元保留。
    assert_eq!(p.config_text(), "schema: spec-driven\n");
}

#[test]
fn set_worktree_true_lands_in_the_file_and_in_show() {
    // Spec scenario worktree 欄位寫入與呈現.
    let p = TempProject::new("set-worktree", WF_YAML);
    let out = p.run(&["workflow-config", "set", "worktree", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(
        p.config_text().contains("worktree: true"),
        "config.yaml carries the key: {}",
        p.config_text()
    );
    let payload = json_of(&p.run(&["workflow-config", "show", "--json"]));
    assert_eq!(payload["worktree"], true, "show reflects the write: {payload}");
    let text = stdout_of(&p.run(&["workflow-config", "show"]));
    let line = text.lines().find(|l| l.contains("worktree")).unwrap_or_default();
    assert!(line.contains("on"), "human output shows worktree on: {text}");
}

#[test]
fn set_worktree_on_a_legacy_layout_syncs_skills_without_moving_the_folder() {
    // spec「技能足跡同步不遷移規格資料夾」Scenario「CLI 切換 worktree 不遷移」：不在 git 裡，
    // 遷移沒有暫緩條件，`speclink update` 會搬——設定寫入的同步不得搬。
    let p = TempProject::new("set-worktree-legacy", WF_YAML);
    std::fs::rename(p.dir.join("speclink"), p.dir.join("openspec")).unwrap();
    std::fs::create_dir_all(p.dir.join("openspec/changes/demo")).unwrap();
    std::fs::write(p.dir.join("openspec/changes/demo/.openspec.yaml"), "schema: spec-driven\n").unwrap();

    let out = p.run(&["workflow-config", "set", "worktree", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(p.dir.join("openspec/changes/demo/.openspec.yaml").is_file(), "openspec/ 原封不動");
    assert!(!p.dir.join("speclink").exists());
    let skill = std::fs::read_to_string(p.dir.join(".claude/skills/speclink-apply-with-worktree/SKILL.md"))
        .expect("worktree skill generated");
    assert!(skill.contains("openspec/changes"), "技能檔以 openspec/ 同步");
    assert!(p.dir.join(".claude/skills/speclink-worktree-merge/SKILL.md").is_file(), "兩顆 worktree 技能都生成");
    let stdout = stdout_of(&out);
    assert!(!stdout.contains("Migrated") && !stdout.contains("migration"), "沒有遷移提示: {stdout}");
}

#[test]
fn set_worktree_rejects_a_non_boolean_value() {
    // Spec scenario worktree 非法值報錯.
    let p = TempProject::new("set-worktree-bad", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "worktree", "yes"]);
    assert!(!out.status.success(), "non-boolean value must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("worktree"), "stderr names the key: {err}");
    assert!(
        err.contains("true") && err.contains("false"),
        "stderr states the accepted values: {err}"
    );
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn set_another_key_preserves_an_existing_worktree_value() {
    // 完整目標狀態的回填缺口：編輯任一政策鍵都不得吃掉 worktree。
    let p = TempProject::new("set-keeps-worktree", "schema: spec-driven\nworktree: true\n");
    let out = p.run(&["workflow-config", "set", "audit", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let after = p.config_text();
    assert!(after.contains("worktree: true"), "worktree survives: {after}");
    assert!(after.contains("audit: true"), "the edit landed: {after}");
}

#[test]
fn set_dry_run_prints_a_unified_diff_and_writes_nothing() {
    // Spec scenario dry-run 印 diff 不落檔.
    let p = TempProject::new("set-dry-run", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "locale", "ja", "--dry-run"]);
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    assert!(diff.contains("--- a/speclink/config.yaml"), "unified diff header: {diff}");
    assert!(diff.contains("+++ b/speclink/config.yaml"), "unified diff header: {diff}");
    assert!(diff.contains("@@"), "unified diff hunk: {diff}");
    assert!(diff.contains("-locale: tw"), "removed line: {diff}");
    assert!(diff.contains("+locale: ja"), "added line: {diff}");
    // 手術改寫後 diff 收窄：除 locale 行外不得有其他 -/+ 變動行（不含整檔重排）。
    let changed: Vec<&str> = diff
        .lines()
        .filter(|l| {
            (l.starts_with('-') || l.starts_with('+'))
                && !l.starts_with("---")
                && !l.starts_with("+++")
        })
        .collect();
    assert_eq!(changed, ["-locale: tw", "+locale: ja"], "only the locale line changes: {diff}");
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn set_rejects_a_display_name_locale_value() {
    // Spec scenario 非法 locale 值拒絕（workflow-config-locale-validation）.
    let p = TempProject::new("set-bad-locale", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "locale", "繁體中文"]);
    assert!(!out.status.success(), "display-name value must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("locale"), "stderr names the key: {err}");
    assert!(err.contains("繁體中文"), "stderr echoes the received value: {err}");
    for code in ["tw", "ja", "en"] {
        assert!(err.contains(code), "stderr lists the accepted codes ({code}): {err}");
    }
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn set_rejects_a_case_variant_locale_code() {
    // Spec Example 表：TW 拒絕（大小寫敏感）.
    let p = TempProject::new("set-case-locale", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "locale", "TW"]);
    assert!(!out.status.success(), "case variant must exit non-zero");
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn set_dry_run_rejects_an_invalid_locale_without_a_diff() {
    // Spec scenario 非法值帶 dry-run 同樣拒絕.
    let p = TempProject::new("set-dry-bad-locale", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "spec_locale", "繁體中文", "--dry-run"]);
    assert!(!out.status.success(), "invalid value must exit non-zero even with --dry-run");
    assert!(!stdout_of(&out).contains("@@"), "no diff on stdout: {}", stdout_of(&out));
    let err = stderr_of(&out);
    for code in ["tw", "ja", "en", "auto"] {
        assert!(err.contains(code), "stderr lists the spec_locale codes ({code}): {err}");
    }
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn set_accepts_auto_for_spec_locale_and_empty_removes_the_key() {
    // Spec Example 表：spec_locale auto 成功；locale 空字串 成功（移除鍵）.
    let p = TempProject::new("set-auto-and-empty", WF_YAML);
    let out = p.run(&["workflow-config", "set", "spec_locale", "auto"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(p.config_text().contains("spec_locale: auto"), "got: {}", p.config_text());
    let out = p.run(&["workflow-config", "set", "locale", ""]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(!p.config_text().contains("locale: tw"), "locale key removed: {}", p.config_text());
    // Spec scenario 空值照舊移除語言的鍵：show --json 的 locale 是 null.
    let out = p.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let shown = json_of(&out);
    assert_eq!(shown["locale"], serde_json::Value::Null, "{shown}");
}

#[test]
fn set_refuses_to_rewrite_an_unparseable_config() {
    // Spec scenario 壞 config 拒絕寫入.
    let p = TempProject::new("set-bad", BAD_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "set", "locale", "tw"]);
    assert!(!out.status.success(), "must exit non-zero on a broken config");
    let err = stderr_of(&out);
    assert!(err.contains("speclink/config.yaml"), "stderr names the file: {err}");
    assert!(err.contains("refused"), "stderr says the write was refused: {err}");
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

// --- context (fs) ---

#[test]
fn context_stdin_sets_the_multiline_value() {
    // Spec scenario context 設定多行內容.
    let p = TempProject::new("context-set", WF_YAML);
    let out = p.run_stdin(
        &["workflow-config", "context", "--stdin"],
        "## Project\n\nA rewritten description.\nSecond line.\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let after = p.config_text();
    assert!(after.contains("A rewritten description."), "context written: {after}");
    assert!(after.contains("Second line."), "every line written: {after}");
    assert!(!after.contains("Project context line one."), "old context replaced: {after}");
    assert!(after.contains("locale: tw"), "policy fields untouched: {after}");
    assert!(after.contains("tdd: true"), "policy fields untouched: {after}");
    assert!(after.contains("Name the crate boundary"), "rules untouched: {after}");
}

#[test]
fn context_blank_stdin_removes_the_key() {
    // Spec scenario 空白 stdin 移除 context.
    let p = TempProject::new("context-clear", WF_YAML);
    let out = p.run_stdin(&["workflow-config", "context", "--stdin"], "   \n\n");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let after = p.config_text();
    assert!(!after.contains("context"), "context key removed: {after}");
    assert!(after.contains("locale: tw"), "policy fields untouched: {after}");
}

#[test]
fn context_without_the_stdin_flag_fails_with_usage() {
    // Spec: 兩個子指令未帶 --stdin 時以非零 exit code 說明用法.
    let p = TempProject::new("context-no-stdin", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(&["workflow-config", "context"], "ignored\n");
    assert!(!out.status.success(), "missing --stdin must exit non-zero");
    assert!(
        stderr_of(&out).contains("--stdin"),
        "stderr states the usage: {}",
        stderr_of(&out)
    );
    assert_eq!(p.config_bytes(), before, "no file effect");
}

// --- rules (fs) ---

#[test]
fn rules_replaces_the_whole_section() {
    // Spec scenario rules 整節代換.
    let p = TempProject::new("rules-replace", WF_YAML);
    let out = p.run_stdin(
        &["workflow-config", "rules", "design", "--stdin"],
        "First rule\nSecond rule\nThird rule\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let after = p.run(&["workflow-config", "show", "--json"]);
    let payload = json_of(&after);
    assert_eq!(
        payload["rules"]["design"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["First rule", "Second rule", "Third rule"],
        "the section is replaced wholesale, not merged"
    );
    assert_eq!(
        payload["rules"]["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["Use checkbox format"],
        "other artifact sections are untouched"
    );
}

#[test]
fn rules_empty_stdin_removes_the_section() {
    // Spec: stdin 為空時移除該 artifact 節.
    let p = TempProject::new("rules-clear", WF_YAML);
    let out = p.run_stdin(&["workflow-config", "rules", "design", "--stdin"], "\n");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let payload = json_of(&p.run(&["workflow-config", "show", "--json"]));
    assert!(payload["rules"]["design"].is_null(), "design section removed: {payload}");
    assert!(!payload["rules"]["tasks"].is_null(), "tasks section kept: {payload}");
}

#[test]
fn rules_rejects_an_artifact_outside_the_schema() {
    // Spec scenario 未知 artifact 拒絕.
    let p = TempProject::new("rules-unknown", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(
        &["workflow-config", "rules", "blueprint", "--stdin"],
        "Anything\n",
    );
    assert!(!out.status.success(), "unknown artifact must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("blueprint"), "stderr names the artifact: {err}");
    assert!(err.contains("proposal"), "stderr lists the schema's artifacts: {err}");
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn rules_dry_run_prints_a_unified_diff_and_writes_nothing() {
    // Spec scenario rules dry-run 印 diff.
    let p = TempProject::new("rules-dry-run", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(
        &["workflow-config", "rules", "tasks", "--stdin", "--dry-run"],
        "Only one rule now\n",
    );
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    assert!(diff.contains("--- a/speclink/config.yaml"), "unified diff header: {diff}");
    assert!(diff.contains("@@"), "unified diff hunk: {diff}");
    assert!(diff.contains("+  - Only one rule now"), "added rule line: {diff}");
    assert!(diff.contains("-  - Use checkbox format"), "removed rule line: {diff}");
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn dry_run_shows_lines_between_two_changes_as_context() {
    // Spec scenario 兩處改動之間的未改行以 context 呈現＋Example rules.tasks 的差異.
    let p = TempProject::new(
        "dry-run-two-changes",
        "schema: spec-driven\nrules:\n  tasks:\n  - 甲\n  - 乙\n  - 丙\n",
    );
    let before = p.config_bytes();
    let out = p.run_stdin(
        &["workflow-config", "rules", "tasks", "--stdin", "--dry-run"],
        "甲二\n乙\n丙\n丁\n",
    );
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    let hunk: Vec<&str> = diff.lines().skip_while(|l| !l.starts_with("@@")).skip(1).collect();
    assert_eq!(
        hunk,
        [" schema: spec-driven", " rules:", "   tasks:", "-  - 甲", "+  - 甲二", "   - 乙", "   - 丙", "+  - 丁"],
        "{diff}"
    );
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

// --- review (fs) ---

/// The `review` mapping of the config on disk, or None when the key is absent —
/// the typed `show --json` payload cannot tell an absent key from its defaults.
fn raw_review(p: &TempProject) -> Option<serde_yaml::Mapping> {
    let doc: serde_yaml::Mapping = serde_yaml::from_str(&p.config_text()).expect("config parses");
    doc.get("review").map(|v| v.as_mapping().expect("review is a mapping").clone())
}

fn review_json(p: &TempProject) -> serde_json::Value {
    let out = p.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    json_of(&out)["review"].clone()
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .unwrap_or_else(|| panic!("expected a string array: {v}"))
        .iter()
        .map(|s| s.as_str().expect("string entry").to_string())
        .collect()
}

#[test]
fn review_lists_replace_wholesale_with_a_one_line_summary() {
    // Spec scenario 清單整段代換：一行一條、頭尾空白去除、空行略過；其他鍵逐位元不變。
    let prefix = "schema: spec-driven\nlocale: tw\n";
    for list in ["critical", "warning", "suggestion"] {
        let p = TempProject::new(
            &format!("review-replace-{list}"),
            &format!("{prefix}review:\n  {list}:\n    - old rule\n"),
        );
        let out = p.run_stdin(
            &["workflow-config", "review", list, "--stdin"],
            "  rule one  \n\nrule two\n",
        );
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), format!("✓ review.{list} = 2 entries\n"));
        assert_eq!(strings(&review_json(&p)[list]), ["rule one", "rule two"]);
        assert!(p.config_text().starts_with(prefix), "other keys untouched: {}", p.config_text());
    }
}

#[test]
fn review_writes_match_the_spec_example_table() {
    // Spec Example 寫入效果與成功訊息——逐列對應。
    struct Row {
        before: &'static str,
        args: &'static [&'static str],
        stdin: &'static str,
        stdout: &'static str,
        check: fn(Option<serde_yaml::Mapping>),
    }
    fn keys(m: &serde_yaml::Mapping) -> Vec<&str> {
        m.keys().map(|k| k.as_str().unwrap()).collect()
    }
    let rows = [
        Row {
            before: "schema: spec-driven\n",
            args: &["review", "warning", "--stdin"],
            stdin: "one rule\n",
            stdout: "✓ review.warning = 1 entries\n",
            check: |r| assert_eq!(keys(&r.expect("review written")), ["warning"]),
        },
        Row {
            before: "schema: spec-driven\nreview:\n  warning:\n    - w\n",
            args: &["review", "warning", "--stdin"],
            stdin: "",
            stdout: "✓ review.warning removed\n",
            check: |r| assert!(r.is_none(), "review key removed: {r:?}"),
        },
        Row {
            before: "schema: spec-driven\nreview:\n  critical:\n    - c\n",
            args: &["review", "baseline", "replace"],
            stdin: "",
            stdout: "✓ review.baseline = replace\n",
            check: |r| {
                let r = r.expect("review kept");
                assert_eq!(r.get("baseline"), Some(&"replace".into()));
                assert!(r.contains_key("critical"));
            },
        },
        Row {
            before: "schema: spec-driven\nreview:\n  baseline: replace\n  critical:\n    - c\n",
            args: &["review", "baseline", "extend"],
            stdin: "",
            stdout: "✓ review.baseline = extend (default)\n",
            check: |r| assert_eq!(keys(&r.expect("review kept")), ["critical"]),
        },
        Row {
            before: "schema: spec-driven\nreview:\n  baseline: replace\n",
            args: &["review", "baseline", "extend"],
            stdin: "",
            stdout: "✓ review.baseline = extend (default)\n",
            check: |r| assert!(r.is_none(), "review key removed: {r:?}"),
        },
    ];
    for (i, row) in rows.iter().enumerate() {
        let p = TempProject::new(&format!("review-table-{i}"), row.before);
        let mut args = vec!["workflow-config"];
        args.extend_from_slice(row.args);
        let out = p.run_stdin(&args, row.stdin);
        assert!(out.status.success(), "row {i} stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), row.stdout, "row {i}");
        (row.check)(raw_review(&p));
    }
}

#[test]
fn review_list_without_the_stdin_flag_fails_with_usage() {
    // Spec scenario 未帶 --stdin 說明用法.
    let p = TempProject::new("review-no-stdin", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(&["workflow-config", "review", "critical"], "ignored\n");
    assert!(!out.status.success(), "missing --stdin must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("review critical --stdin"), "stderr states the usage: {err}");
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn review_rejects_an_unknown_list_or_baseline_value_listing_the_legal_ones() {
    // Spec scenario 不認得的清單名或 baseline 值.
    let p = TempProject::new("review-unknown", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(&["workflow-config", "review", "blocker", "--stdin"], "x\n");
    assert!(!out.status.success(), "unknown list must exit non-zero");
    let err = stderr_of(&out);
    for legal in ["critical", "warning", "suggestion", "baseline"] {
        assert!(err.contains(legal), "stderr lists {legal}: {err}");
    }
    let out = p.run(&["workflow-config", "review", "baseline", "keep"]);
    assert!(!out.status.success(), "unknown baseline must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("extend") && err.contains("replace"), "stderr lists the values: {err}");
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn review_dry_run_prints_a_unified_diff_and_writes_nothing() {
    // Spec scenario dry-run 印 diff：只顯示 review 區塊的變更.
    let p = TempProject::new("review-dry-run", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(
        &["workflow-config", "review", "suggestion", "--stdin", "--dry-run"],
        "Prefer small functions\n",
    );
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    assert!(diff.contains("--- a/speclink/config.yaml"), "unified diff header: {diff}");
    let changed: Vec<&str> = diff
        .lines()
        .filter(|l| {
            (l.starts_with('-') || l.starts_with('+'))
                && !l.starts_with("---")
                && !l.starts_with("+++")
        })
        .collect();
    assert_eq!(
        changed,
        ["+", "+review:", "+  suggestion:", "+  - Prefer small functions"],
        "only the review block is added: {diff}"
    );
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn review_reserved_char_entry_round_trips_verbatim() {
    // Spec scenario 保留字元開頭的條目自動加引號.
    let p = TempProject::new("review-reserved", WF_YAML);
    let out = p.run_stdin(&["workflow-config", "review", "warning", "--stdin"], "@team 要審過\n");
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(strings(&review_json(&p)["warning"]), ["@team 要審過"]);
}

#[test]
fn review_refuses_to_rewrite_an_unparseable_config() {
    // Spec scenario 壞檔拒寫：YAML 語法錯誤與 review 子鍵打錯皆拒寫。
    for (tag, yaml) in [("syntax", BAD_YAML), ("typo", "review:\n  critcal:\n    - x\n")] {
        let p = TempProject::new(&format!("review-bad-{tag}"), yaml);
        let before = p.config_bytes();
        let out = p.run_stdin(&["workflow-config", "review", "critical", "--stdin"], "x\n");
        assert!(!out.status.success(), "{tag}: must exit non-zero");
        let err = stderr_of(&out);
        assert!(err.contains("speclink/config.yaml"), "{tag}: stderr names the file: {err}");
        assert!(err.contains("write refused"), "{tag}: stderr says the write is refused: {err}");
        assert_eq!(p.config_bytes(), before, "{tag}: no file effect");
    }
}

#[test]
fn show_prints_the_review_line_after_rules() {
    // Spec scenario 人眼輸出的 review 行：rules 行之後恰一行、其餘各行逐位元不變。
    let p = TempProject::new("show-review-none", WF_YAML);
    let out = p.run(&["workflow-config", "show", "--no-color"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(
        stdout_of(&out),
        "Workflow config: speclink/config.yaml\n\n  schema       spec-driven\n  locale       tw\n  spec_locale  unset (specs in English)\n  tdd          on\n  audit        unset (off)\n  worktree     unset (off)\n  conversation unset (plain)\n  context      2 lines\n  rules        design 2, tasks 1\n  review       none\n"
    );
    // Spec Example review 行的值.
    for (tag, review, value) in [
        (
            "counts",
            "review:\n  critical:\n    - a\n    - b\n  warning:\n    - c\n  suggestion:\n    - d\n",
            "extend, critical 2, warning 1, suggestion 1",
        ),
        ("replace", "review:\n  baseline: replace\n", "replace, critical 0, warning 0, suggestion 0"),
    ] {
        let p = TempProject::new(&format!("show-review-{tag}"), &format!("schema: spec-driven\n{review}"));
        let out = p.run(&["workflow-config", "show", "--no-color"]);
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        let text = stdout_of(&out);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.last(), Some(&format!("  review       {value}").as_str()), "{text}");
        assert!(lines[lines.len() - 2].starts_with("  rules "), "review follows rules: {text}");
    }
}

#[test]
fn show_prints_the_project_default_schema() {
    // Spec scenario 顯示專案預設 schema ＋ Example schema 的值：人眼輸出在 locale 行之前
    // 恰一行 schema、標籤欄寬與 locale 行相同；--json 的 schema 未設定為 null。
    for (tag, schema_line, human, json) in [
        ("unset", "", "unset (spec-driven)", serde_json::Value::Null),
        ("builtin", "schema: spec-driven\n", "spec-driven", serde_json::json!("spec-driven")),
        ("custom", "schema: my-flow\n", "my-flow", serde_json::json!("my-flow")),
    ] {
        let p = TempProject::new(&format!("show-schema-{tag}"), &format!("{schema_line}locale: tw\n"));
        let out = p.run(&["workflow-config", "show", "--no-color"]);
        assert!(out.status.success(), "{tag}: stderr: {}", stderr_of(&out));
        let text = stdout_of(&out);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[2], format!("  schema       {human}"), "{tag}: {text}");
        assert_eq!(lines[3], "  locale       tw", "{tag}: schema precedes locale: {text}");
        assert_eq!(
            lines.iter().filter(|l| l.trim_start().starts_with("schema ")).count(),
            1,
            "{tag}: exactly one schema line: {text}"
        );

        let payload = json_of(&p.run(&["workflow-config", "show", "--json"]));
        assert_eq!(payload["schema"], json, "{tag}: {payload}");
    }
}

#[test]
fn show_json_carries_the_review_object() {
    // Spec scenario --json 帶出 review 內容；未寫時為預設值、欄位恆存在。
    let p = TempProject::new("show-review-json-default", WF_YAML);
    assert_eq!(
        review_json(&p),
        serde_json::json!({"baseline": "extend", "critical": [], "warning": [], "suggestion": []})
    );
    let p = TempProject::new(
        "show-review-json",
        "review:\n  baseline: replace\n  critical:\n    - 所有 SQL 一律用參數化查詢\n",
    );
    assert_eq!(
        review_json(&p),
        serde_json::json!({
            "baseline": "replace",
            "critical": ["所有 SQL 一律用參數化查詢"],
            "warning": [],
            "suggestion": []
        })
    );
}

#[test]
fn a_review_typo_fails_show_and_instructions_closed() {
    // Spec scenario 子鍵打錯即 fail-closed ＋ 其他指令同樣 fail-closed.
    let p = TempProject::new("review-typo-show", "review:\n  critcal:\n    - x\n");
    let out = p.run(&["workflow-config", "show"]);
    assert!(!out.status.success(), "show must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("speclink/config.yaml") && err.contains("critcal"), "{err}");
    assert!(stdout_of(&out).trim().is_empty(), "no stdout: {}", stdout_of(&out));
    let p = TempProject::new("review-typo-instructions", "review:\n  baseline: keep\n");
    let change = p.dir.join("speclink").join("changes").join("any-change");
    std::fs::create_dir_all(&change).unwrap();
    std::fs::write(change.join(".meta.yaml"), "schema: spec-driven\ncreated: 2026-10-14\n").unwrap();
    let out = p.run(&["instructions", "proposal", "--change", "any-change", "--json"]);
    assert!(!out.status.success(), "instructions must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("speclink/config.yaml") && err.contains("keep"), "{err}");
    assert!(stdout_of(&out).trim().is_empty(), "no default payload: {}", stdout_of(&out));
}

// --- subagent_model: show (fs) ---

/// The spec scenario's block: two review cells, one verify cell, one custom list.
const SUBAGENT_YAML: &str = "\
subagent_model:
  review:
    claude: opus
    codex: gpt-6.1-sol
  verify:
    claude: sonnet
  choices:
    codex:
      - gpt-6.1-sol
      - gpt-6-astra
";

fn show_json_of(p: &TempProject) -> serde_json::Value {
    let out = p.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    json_of(&out)
}

#[test]
fn show_json_carries_empty_subagent_model_and_the_builtin_list_by_default() {
    // Spec scenario --json payload 形狀＋未寫 subagent_model 時為預設：兩個欄位恆存在。
    let payload = show_json_of(&TempProject::new("show-subagent-default", WF_YAML));
    assert_eq!(payload["subagentModel"], serde_json::json!({"review": {}, "verify": {}, "choices": {}}));
    assert_eq!(
        payload["builtinSubagentModels"],
        serde_json::json!({"claude": ["sonnet", "opus", "haiku", "fable"]})
    );
    let keys: Vec<&str> = payload.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert!(!keys.contains(&"subagent_model"), "no snake_case keys: {keys:?}");
}

#[test]
fn show_json_carries_the_subagent_model_block() {
    // Spec scenario --json 帶出子代理模型設定。
    let p = TempProject::new("show-subagent", &format!("{WF_YAML}{SUBAGENT_YAML}"));
    let payload = show_json_of(&p);
    let block = &payload["subagentModel"];
    assert_eq!(
        *block,
        serde_json::json!({
            "review": {"claude": "opus", "codex": "gpt-6.1-sol"},
            "verify": {"claude": "sonnet"},
            "choices": {"codex": ["gpt-6.1-sol", "gpt-6-astra"]}
        })
    );
    assert!(block["review"]["claude"].is_string() && block["choices"]["codex"].is_array());
    assert_eq!(payload["builtinSubagentModels"]["claude"].as_array().map(Vec::len), Some(4));
}

#[test]
fn show_human_output_does_not_show_the_subagent_model_block() {
    // Spec scenario 人眼輸出不顯示子代理模型設定：與刪掉區塊後的輸出逐位元一致。
    let with = TempProject::new("show-subagent-human", &format!("{WF_YAML}{SUBAGENT_YAML}"));
    let without = TempProject::new("show-subagent-human-none", WF_YAML);
    let (a, b) = (with.run(&["workflow-config", "show", "--no-color"]), without.run(&["workflow-config", "show", "--no-color"]));
    assert!(a.status.success() && b.status.success(), "stderr: {} / {}", stderr_of(&a), stderr_of(&b));
    assert_eq!(stdout_of(&a), stdout_of(&b));
}

#[test]
fn subagent_model_is_read_only_from_the_spec_dir_config() {
    // Spec scenario 環境變數與 .speclink.yaml 不影響子代理模型。
    let p = TempProject::new("subagent-app-yaml", WF_YAML);
    std::fs::write(
        p.dir.join(".speclink.yaml"),
        "tools:\n  - claude\nsubagent_model:\n  review:\n    claude: opus\n",
    )
    .unwrap();
    let payload = show_json_of(&p);
    assert_eq!(payload["subagentModel"], serde_json::json!({"review": {}, "verify": {}, "choices": {}}));
}

// --- subagent_model: subagent-model 寫入 (fs) ---

/// The `subagent_model` mapping of the config on disk, or None when the key is absent.
fn raw_subagent(p: &TempProject) -> Option<serde_yaml::Mapping> {
    let doc: serde_yaml::Mapping = serde_yaml::from_str(&p.config_text()).expect("config parses");
    doc.get("subagent_model").map(|v| v.as_mapping().expect("subagent_model is a mapping").clone())
}

#[test]
fn subagent_model_writes_match_the_spec_example_table() {
    // Spec Example 寫入效果與成功訊息——逐列對應。
    let rows: [(&str, &[&str], &str, &str, serde_json::Value); 6] = [
        (
            "schema: spec-driven\n",
            &["review", "claude", "opus"],
            "",
            "✓ subagent_model.review.claude = opus\n",
            serde_json::json!({"review": {"claude": "opus"}, "verify": {}, "choices": {}}),
        ),
        (
            "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus\n",
            &["review", "claude", "sonnet"],
            "",
            "✓ subagent_model.review.claude = sonnet\n",
            serde_json::json!({"review": {"claude": "sonnet"}, "verify": {}, "choices": {}}),
        ),
        (
            "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus\n  verify:\n    codex: gpt-6.1-sol\n",
            &["verify", "codex", ""],
            "",
            "✓ subagent_model.verify.codex removed\n",
            serde_json::json!({"review": {"claude": "opus"}, "verify": {}, "choices": {}}),
        ),
        (
            "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus\n",
            &["review", "claude", ""],
            "",
            "✓ subagent_model.review.claude removed\n",
            serde_json::json!({"review": {}, "verify": {}, "choices": {}}),
        ),
        (
            "schema: spec-driven\n",
            &["choices", "codex", "--stdin"],
            "  gpt-6.1-sol  \n\ngpt-6-astra\n",
            "✓ subagent_model.choices.codex = 2 entries\n",
            serde_json::json!({"review": {}, "verify": {}, "choices": {"codex": ["gpt-6.1-sol", "gpt-6-astra"]}}),
        ),
        (
            "schema: spec-driven\nsubagent_model:\n  choices:\n    codex:\n      - a\n      - b\n",
            &["choices", "codex", "--stdin"],
            "",
            "✓ subagent_model.choices.codex removed\n",
            serde_json::json!({"review": {}, "verify": {}, "choices": {}}),
        ),
    ];
    for (i, (before, args, stdin, stdout, want)) in rows.iter().enumerate() {
        let p = TempProject::new(&format!("subagent-table-{i}"), before);
        let mut argv = vec!["workflow-config", "subagent-model"];
        argv.extend_from_slice(args);
        let out = p.run_stdin(&argv, stdin);
        assert!(out.status.success(), "row {i} stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), *stdout, "row {i}");
        assert_eq!(show_json_of(&p)["subagentModel"], *want, "row {i}");
    }
    // 第 4、6 列寫完全空：整個 subagent_model 鍵被移除。
    for (i, before, args, stdin) in [
        (3, rows[3].0, rows[3].1, ""),
        (5, rows[5].0, rows[5].1, ""),
    ] {
        let p = TempProject::new(&format!("subagent-table-removed-{i}"), before);
        let mut argv = vec!["workflow-config", "subagent-model"];
        argv.extend_from_slice(args);
        assert!(p.run_stdin(&argv, stdin).status.success(), "row {i}");
        assert!(raw_subagent(&p).is_none(), "row {i}: the key is removed: {}", p.config_text());
    }
}

#[test]
fn subagent_model_write_keeps_the_other_cells_and_keys() {
    // Spec scenario 設定一格保留其他內容。
    let prefix = "schema: spec-driven\nlocale: tw\n";
    let p = TempProject::new("subagent-keep", &format!("{prefix}subagent_model:\n  verify:\n    claude: sonnet\n"));
    let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ subagent_model.review.claude = opus\n");
    assert_eq!(
        show_json_of(&p)["subagentModel"],
        serde_json::json!({"review": {"claude": "opus"}, "verify": {"claude": "sonnet"}, "choices": {}})
    );
    assert!(p.config_text().starts_with(prefix), "other keys untouched: {}", p.config_text());
}

#[test]
fn subagent_model_accepts_any_kebab_case_tool() {
    // Spec scenario 寫入的名稱可以是任何 kebab-case 工具（.speclink.yaml 只啟用 claude）。
    let p = TempProject::new("subagent-any-tool", WF_YAML);
    let out = p.run(&["workflow-config", "subagent-model", "review", "my-agent", "some-model"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(show_json_of(&p)["subagentModel"]["review"]["my-agent"], "some-model");
}

#[test]
fn subagent_model_rejects_an_unknown_form_or_a_non_kebab_tool() {
    // Spec scenario 不認得的形式或工具名稱。
    let p = TempProject::new("subagent-unknown", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "subagent-model", "audit", "claude", "opus"]);
    assert!(!out.status.success(), "unknown form must exit non-zero");
    let err = stderr_of(&out);
    for legal in ["review", "verify", "choices"] {
        assert!(err.contains(legal), "stderr lists {legal}: {err}");
    }
    let out = p.run(&["workflow-config", "subagent-model", "review", "Claude", "opus"]);
    assert!(!out.status.success(), "a non-kebab tool must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("Claude") && err.contains("kebab-case"), "stderr names the rule: {err}");
    let out = p.run_stdin(&["workflow-config", "subagent-model", "choices", "Claude", "--stdin"], "a\n");
    assert!(!out.status.success(), "choices checks the tool name too: {}", stderr_of(&out));
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn subagent_model_choices_without_the_stdin_flag_fails_with_usage() {
    // Spec scenario choices 未帶 --stdin 說明用法。
    let p = TempProject::new("subagent-no-stdin", WF_YAML);
    let before = p.config_bytes();
    let out = p.run_stdin(&["workflow-config", "subagent-model", "choices", "codex"], "ignored\n");
    assert!(!out.status.success(), "missing --stdin must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("subagent-model choices codex --stdin"), "stderr states the usage: {err}");
    assert_eq!(p.config_bytes(), before, "no file effect");
}

#[test]
fn subagent_model_dry_run_prints_a_unified_diff_and_writes_nothing() {
    // Spec scenario dry-run 印 diff：只顯示 subagent_model 區塊的變更。
    let p = TempProject::new("subagent-dry-run", WF_YAML);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "subagent-model", "verify", "claude", "sonnet", "--dry-run"]);
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    assert!(diff.contains("--- a/speclink/config.yaml"), "unified diff header: {diff}");
    let changed: Vec<&str> = diff
        .lines()
        .filter(|l| (l.starts_with('-') || l.starts_with('+')) && !l.starts_with("---") && !l.starts_with("+++"))
        .collect();
    assert_eq!(
        changed,
        ["+", "+subagent_model:", "+  verify:", "+    claude: sonnet"],
        "only the subagent_model block is added: {diff}"
    );
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn subagent_model_reserved_char_model_round_trips_verbatim() {
    // Spec：以 YAML 保留字元開頭的模型名稱自動加引號，讀回逐字元一致。
    let p = TempProject::new("subagent-reserved", WF_YAML);
    let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "@model"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(show_json_of(&p)["subagentModel"]["review"]["claude"], "@model");
}

#[test]
fn subagent_model_refuses_to_rewrite_an_unparseable_config() {
    // Spec scenario 壞檔拒寫：YAML 語法錯誤與 subagent_model 子鍵打錯皆拒寫。
    for (tag, yaml) in [("syntax", BAD_YAML), ("typo", "subagent_model:\n  reveiw:\n    claude: opus\n")] {
        let p = TempProject::new(&format!("subagent-bad-{tag}"), yaml);
        let before = p.config_bytes();
        let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);
        assert!(!out.status.success(), "{tag}: must exit non-zero");
        let err = stderr_of(&out);
        assert!(err.contains("speclink/config.yaml"), "{tag}: stderr names the file: {err}");
        assert!(err.contains("write refused"), "{tag}: stderr says the write is refused: {err}");
        assert_eq!(p.config_bytes(), before, "{tag}: no file effect");
    }
}

/// The exact stderr of a sub-agent model write's stale hint naming `tools`.
fn subagent_stale_hint(tools: &str) -> String {
    format!(
        "speclink: warning: skill files are older than this engine ({tools}; engine {ASSET_VERSION}) — an older quality-station skill may not apply this sub-agent model; run `speclink update`\n"
    )
}

#[test]
fn subagent_model_write_warns_when_skill_files_are_older_than_the_engine() {
    // Spec scenario 技能檔過期時寫入後提示（subagent-model 寫入）。
    let p = TempProject::new("subagent-hint", WF_YAML);
    generate_skills(&p, &[(CLAUDE, OLD_SKILLS)]);
    let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ subagent_model.review.claude = opus\n");
    assert_eq!(stderr_of(&out), subagent_stale_hint(&format!("claude {OLD_SKILLS}")));
    let out = p.run_stdin(&["workflow-config", "subagent-model", "choices", "codex", "--stdin"], "a\n");
    assert_eq!(stderr_of(&out), subagent_stale_hint(&format!("claude {OLD_SKILLS}")), "choices writes warn too");
    // dry-run 不寫入、不探測；技能檔為現版時不提示。
    let out = p.run(&["workflow-config", "subagent-model", "verify", "claude", "sonnet", "--dry-run"]);
    assert!(!stderr_of(&out).contains(STALE_HINT), "no hint on dry-run: {}", stderr_of(&out));
    let current = TempProject::new("subagent-hint-current", WF_YAML);
    generate_skills(&current, &[]);
    let out = current.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);
    assert!(out.status.success() && !stderr_of(&out).contains(STALE_HINT), "current skills: {}", stderr_of(&out));
}

#[test]
fn subagent_model_write_that_changes_nothing_leaves_the_file_alone() {
    // Spec scenario 不改變內容的寫入不動檔案：區塊內的註解與手寫格式保留。
    let doc = "schema: spec-driven\nsubagent_model:\n  # team default\n  review: { claude: opus }   # hand-written\n";
    for (args, stdin, stdout) in [
        (&["subagent-model", "verify", "claude", ""][..], "", "✓ subagent_model.verify.claude unchanged\n"),
        (&["subagent-model", "review", "claude", "opus"][..], "", "✓ subagent_model.review.claude unchanged\n"),
        (&["subagent-model", "choices", "codex", "--stdin"][..], "", "✓ subagent_model.choices.codex unchanged\n"),
    ] {
        let p = TempProject::new("subagent-noop", doc);
        let before = p.config_bytes();
        let mut argv = vec!["workflow-config"];
        argv.extend_from_slice(args);
        let out = p.run_stdin(&argv, stdin);
        assert!(out.status.success(), "{args:?}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), stdout, "{args:?}");
        assert_eq!(p.config_bytes(), before, "{args:?}: config.yaml is byte-for-byte unchanged");
    }
}

#[test]
fn a_subagent_model_typo_fails_show_closed() {
    // Spec scenario 子鍵打錯即 fail-closed（以 workflow-config show 執行）。
    let p = TempProject::new("subagent-typo-show", "subagent_model:\n  reveiw:\n    claude: opus\n");
    let out = p.run(&["workflow-config", "show"]);
    assert!(!out.status.success(), "show must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("speclink/config.yaml") && err.contains("reveiw"), "{err}");
    assert!(stdout_of(&out).trim().is_empty(), "no stdout: {}", stdout_of(&out));
}

#[test]
fn subagent_model_help_lists_the_three_forms() {
    let p = TempProject::new("subagent-help", WF_YAML);
    let out = p.run(&["workflow-config", "subagent-model", "--help"]);
    assert!(out.status.success(), "help exits zero: {}", stderr_of(&out));
    let text = stdout_of(&out);
    for form in ["review", "verify", "choices"] {
        assert!(!table_row(&text, form).is_empty(), "help lists {form}: {text}");
    }
}

// --- help parity ---

/// The comma-separated list a "…: a, b, c" sentence ends with. Both the help
/// text and the unknown-key error are parsed through this ONE reader, so the
/// test never writes down its own copy of the policy keys — a third list would
/// just move the drift here.
fn keys_after_colon(text: &str) -> Vec<String> {
    let (_, list) = text.rsplit_once(": ").unwrap_or_else(|| {
        panic!("expected a '…: key, key' sentence: {text}");
    });
    list.trim().trim_end_matches('.').split(',').map(|k| k.trim().to_string()).collect()
}

/// The description clap renders above `Usage:` — everything before the first
/// blank line, whitespace collapsed so the assertion never depends on layout.
fn help_about(text: &str) -> String {
    let head: Vec<&str> = text.lines().take_while(|l| !l.trim().is_empty()).collect();
    head.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One entry of a clap table (`Commands:` or `Arguments:`): the matching row
/// plus any wrapped continuation lines (clap indents those deeper than the
/// entry column), whitespace collapsed. Wrap-safe so a longer key list can
/// never fail these tests over layout alone.
fn table_row(text: &str, name: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let idx = lines
        .iter()
        .position(|l| l.trim_start().starts_with(&format!("{name} ")) || l.trim_start() == name)
        .unwrap_or_else(|| panic!("no '{name}' row in the table: {text}"));
    let indent = lines[idx].len() - lines[idx].trim_start().len();
    let mut row = lines[idx].trim_start().to_string();
    for line in &lines[idx + 1..] {
        if line.trim().is_empty() || line.len() - line.trim_start().len() <= indent {
            break;
        }
        row.push(' ');
        row.push_str(line.trim_start());
    }
    row.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The rejection stderr of `set` with an unknown key — asserted to BE the
/// unknown-key error before anything parses it, so an unrelated failure
/// (fail-closed config, workspace discovery) can never masquerade as the
/// accepted-keys sentence.
fn unknown_key_stderr(p: &TempProject) -> String {
    let rejected = p.run(&["workflow-config", "set", "theme", "dark"]);
    assert!(!rejected.status.success(), "unknown key must exit non-zero");
    let err = stderr_of(&rejected).trim().to_string();
    assert!(err.contains("Unknown key"), "the rejection is the unknown-key error: {err}");
    err
}

#[test]
fn set_help_lists_exactly_the_accepted_policy_keys() {
    // Spec scenario set --help 列出全部政策鍵.
    let p = TempProject::new("set-help-keys", WF_YAML);
    let help = p.run(&["workflow-config", "set", "--help"]);
    assert!(help.status.success(), "help exits zero: {}", stderr_of(&help));

    let error_text = unknown_key_stderr(&p);
    let accepted = keys_after_colon(&error_text);
    let advertised = keys_after_colon(&help_about(&stdout_of(&help)));
    assert_eq!(
        advertised,
        accepted,
        "set --help must advertise exactly the keys the verb accepts\nhelp:  {}\nerror: {}",
        stdout_of(&help),
        error_text
    );

    // Help and the error sentence share one generator, so their equality alone
    // cannot catch an advertised key the verb no longer recognizes. Probe each
    // advertised key end-to-end: a junk value may be refused for its VALUE, but
    // never as an unknown KEY. (The reverse hole — a hidden key accepted but
    // advertised nowhere — has no list to probe from and stays out of scope.)
    for key in &advertised {
        let out = p.run(&["workflow-config", "set", key, "zzz", "--dry-run"]);
        let err = stderr_of(&out);
        assert!(
            !err.contains("Unknown key"),
            "advertised key '{key}' must be recognized by set: {err}"
        );
    }
}

#[test]
fn set_help_value_argument_names_every_boolean_key() {
    // Spec scenario set --help 標明布林鍵的合法值.
    let p = TempProject::new("set-help-value", WF_YAML);
    let out = p.run(&["workflow-config", "set", "--help"]);
    assert!(out.status.success(), "help exits zero: {}", stderr_of(&out));
    let text = stdout_of(&out);
    // The `Usage:` line carries `<VALUE>` too — table_row only matches the
    // Arguments row (and absorbs a wrapped or next-line description).
    let row = table_row(&text, "<VALUE>");
    for key in ["tdd", "audit", "worktree"] {
        assert!(row.contains(key), "<VALUE> description names the boolean key {key}: {row}");
    }
    assert!(
        row.contains("true") && row.contains("false"),
        "<VALUE> description states the accepted values: {row}"
    );
}

#[test]
fn parent_help_and_set_help_share_one_set_description() {
    // Spec scenario 父層 help 的 set 說明同源.
    let p = TempProject::new("set-help-parent", WF_YAML);
    let parent = p.run(&["workflow-config", "--help"]);
    assert!(parent.status.success(), "help exits zero: {}", stderr_of(&parent));
    let child = p.run(&["workflow-config", "set", "--help"]);
    assert!(child.status.success(), "help exits zero: {}", stderr_of(&child));

    let row = table_row(&stdout_of(&parent), "set");
    let from_parent = row.split_once(' ').unwrap().1.to_string();
    let from_child = help_about(&stdout_of(&child));
    assert_eq!(from_parent, from_child, "both help surfaces read from one description");

    assert_eq!(
        keys_after_colon(&from_parent),
        keys_after_colon(&unknown_key_stderr(&p)),
        "the command list advertises every accepted key: {from_parent}"
    );
}

// --- review 寫入後的技能檔過期提示 ---
// Spec workflow-config「審查規則寫入後的技能檔過期提示」。

/// 舊於／新於引擎現版的技能版號（模擬以別版引擎生成的工作區；舊值取自規格 Example）。
const OLD_SKILLS: &str = "v1.44.0";
const NEWER_SKILLS: &str = "v999.0.0";

/// 兩個工具的技能檔所在（`<dir>/skills`）。
const CLAUDE: &str = ".claude";
const CODEX: &str = ".agents";

/// 過期提示的開頭：不提示的情境只斷言它不出現。
const STALE_HINT: &str = "speclink: warning: skill files are older";

/// The exact stderr of a stale hint naming `tools` (`<tool> <version>, …`).
fn stale_hint(tools: &str) -> String {
    format!(
        "speclink: warning: skill files are older than this engine ({tools}; engine {ASSET_VERSION}) — an older review skill may not apply these rules; run `speclink update`\n"
    )
}

/// Generate the declared tools' skills with `speclink update`, then restamp each
/// listed tool's skills as `(dir, version)`; unlisted tools stay current.
fn generate_skills(p: &TempProject, stamps: &[(&str, &str)]) {
    let out = p.run(&["update"]);
    assert!(out.status.success(), "update: {}", stderr_of(&out));
    for (dir, version) in stamps {
        set_skill_version(&p.dir.join(dir).join("skills"), version);
    }
}

#[test]
fn review_write_warns_when_skill_files_are_older_than_the_engine() {
    // Spec scenario 技能檔過期時寫入後提示＋Example 提示行（逐列）.
    let rows: [(&str, &[(&str, &str)], &str); 2] = [
        ("tools:\n  - claude\n", &[(CLAUDE, "v1.44.0")], "claude v1.44.0"),
        (
            "tools:\n  - claude\n  - codex\n",
            &[(CLAUDE, "v1.44.0"), (CODEX, "v1.43.0")],
            "claude v1.44.0, codex v1.43.0",
        ),
    ];
    for (i, (tools, stamps, named)) in rows.into_iter().enumerate() {
        let p = TempProject::new(&format!("stale-hint-{i}"), WF_YAML);
        std::fs::write(p.dir.join(".speclink.yaml"), tools).unwrap();
        generate_skills(&p, stamps);
        let out = p.run_stdin(&["workflow-config", "review", "warning", "--stdin"], "one rule\n");
        assert!(out.status.success(), "row {i} stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "✓ review.warning = 1 entries\n", "row {i}");
        assert_eq!(stderr_of(&out), stale_hint(named), "row {i}");
        assert_eq!(strings(&review_json(&p)["warning"]), ["one rule"], "row {i}");
    }
}

#[test]
fn the_hint_names_the_stale_tool_when_another_tool_is_missing() {
    // Spec scenario 一個工具缺失、另一個過期時仍提示過期的工具.
    let p = TempProject::new("stale-hint-missing", WF_YAML);
    std::fs::write(p.dir.join(".speclink.yaml"), "tools:\n  - claude\n  - codex\n").unwrap();
    generate_skills(&p, &[(CLAUDE, OLD_SKILLS)]);
    std::fs::remove_dir_all(p.dir.join(CODEX).join("skills")).unwrap();
    let out = p.run(&["workflow-config", "review", "baseline", "replace"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stderr_of(&out), stale_hint(&format!("claude {OLD_SKILLS}")));
}

#[test]
fn no_hint_when_skill_files_are_current_missing_or_newer() {
    // Spec scenarios 技能檔現版或整組缺失時不提示＋工作區較新時不提示。最後一列
    // 有一個工具過期，整體仍為較新：釘住「整體較新就不提示」而非只看逐工具。
    let both = "tools:\n  - claude\n  - codex\n";
    let rows: [(&str, &str, Option<&[(&str, &str)]>, &str); 4] = [
        ("current", "tools:\n  - claude\n", Some(&[]), "critical"),
        ("missing", "tools:\n  - claude\n", None, "critical"),
        ("newer", "tools:\n  - claude\n", Some(&[(CLAUDE, NEWER_SKILLS)]), "suggestion"),
        ("newer+stale", both, Some(&[(CLAUDE, NEWER_SKILLS), (CODEX, OLD_SKILLS)]), "suggestion"),
    ];
    for (case, tools, stamps, list) in rows {
        let p = TempProject::new(&format!("hint-{case}"), WF_YAML);
        std::fs::write(p.dir.join(".speclink.yaml"), tools).unwrap();
        if let Some(stamps) = stamps {
            generate_skills(&p, stamps);
        }
        let out = p.run_stdin(&["workflow-config", "review", list, "--stdin"], "one rule\n");
        assert!(out.status.success(), "{case}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), format!("✓ review.{list} = 1 entries\n"), "{case}");
        assert!(!stderr_of(&out).contains(STALE_HINT), "{case}: {}", stderr_of(&out));
    }
}

#[test]
fn no_hint_on_dry_run_or_non_review_writes() {
    // Spec scenario dry-run 與其他寫入子指令不提示.
    let p = TempProject::new("hint-other-writes", WF_YAML);
    generate_skills(&p, &[(CLAUDE, OLD_SKILLS)]);
    let before = p.config_bytes();
    let out = p.run_stdin(
        &["workflow-config", "review", "warning", "--stdin", "--dry-run"],
        "one rule\n",
    );
    assert!(out.status.success(), "dry-run: {}", stderr_of(&out));
    assert!(!stderr_of(&out).contains(STALE_HINT), "dry-run: {}", stderr_of(&out));
    assert_eq!(p.config_bytes(), before, "config.yaml is byte-for-byte unchanged");
    for (args, stdin) in [
        (&["workflow-config", "set", "tdd", "true"][..], ""),
        (&["workflow-config", "rules", "tasks", "--stdin"][..], "one rule\n"),
    ] {
        let out = p.run_stdin(args, stdin);
        assert!(out.status.success(), "{args:?}: {}", stderr_of(&out));
        assert!(!stderr_of(&out).contains(STALE_HINT), "{args:?}: {}", stderr_of(&out));
    }
}

// --- conversation (fs) ---
// Spec workflow-config「workflow-config conversation 動詞」與三層解析的對話用語情境。

/// A project whose config is `schema` plus `line` (one more config line, or none).
fn conversation_project(tag: &str, line: &str) -> TempProject {
    TempProject::new(tag, &format!("schema: spec-driven\n{line}"))
}

#[test]
fn conversation_resolves_through_the_three_layers() {
    // Spec Example「對話用語的有效值」，逐列：exit 0、stdout 一行、stderr 無輸出。
    let rows: [(Option<&str>, &str, &str); 8] = [
        (None, "", "plain"),
        (None, "conversation: technical\n", "technical"),
        (None, "conversation: plain\n", "plain"),
        (Some("technical"), "conversation: plain\n", "technical"),
        (Some("plain"), "conversation: technical\n", "plain"),
        (Some("Technical"), "", "technical"),
        (Some("casual"), "conversation: technical\n", "technical"),
        (Some(""), "conversation: technical\n", "technical"),
    ];
    for (i, (env, line, want)) in rows.into_iter().enumerate() {
        let p = conversation_project(&format!("conv-layers-{i}"), line);
        let envs: Vec<(&str, &str)> = env.map(|v| ("SPECLINK_CONVERSATION", v)).into_iter().collect();
        let out = p.run_env(&["workflow-config", "conversation"], &envs);
        assert!(out.status.success(), "row {i}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), format!("{want}\n"), "row {i}: env {env:?}, config {line:?}");
        assert_eq!(stderr_of(&out), "", "row {i}");
    }
}

#[test]
fn conversation_prints_one_bare_line_with_or_without_color() {
    // Spec scenario「人眼輸出一行有效值」。
    let p = conversation_project("conv-human", "conversation: technical\n");
    // stdout is a pipe here, so color is off unless forced: CLICOLOR_FORCE turns it on for the
    // first run, and the line must still carry no escape codes.
    for args in [&["workflow-config", "conversation"][..], &["workflow-config", "conversation", "--no-color"]] {
        let mut cmd = p.cmd(args);
        cmd.env_remove("NO_COLOR").env("CLICOLOR_FORCE", "1");
        let out = cmd.output().expect("run speclink binary");
        assert!(out.status.success(), "{args:?}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "technical\n", "{args:?}");
        assert_eq!(stderr_of(&out), "", "{args:?}");
    }
}

#[test]
fn conversation_json_has_exactly_the_one_field() {
    // Spec scenario「--json 的 payload 形狀」。
    let p = conversation_project("conv-json", "");
    let out = p.run(&["workflow-config", "conversation", "--json"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(json_of(&out), serde_json::json!({ "conversation": "plain" }));
}

#[test]
fn conversation_env_override_leaves_the_file_alone() {
    // Spec scenario「環境變數覆寫有效值但不改檔案」。
    let p = conversation_project("conv-env", "conversation: plain\n");
    let before = p.config_bytes();
    let out = p.run_env(&["workflow-config", "conversation"], &[("SPECLINK_CONVERSATION", "technical")]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "technical\n");
    assert_eq!(p.config_bytes(), before);
}

#[test]
fn conversation_output_does_not_follow_the_locale() {
    // Spec scenario「輸出不隨 locale 改變」。
    for (i, line) in ["locale: tw\n", "locale: ja\n", "locale: en\n", ""].into_iter().enumerate() {
        let p = conversation_project(&format!("conv-locale-{i}"), line);
        let out = p.run(&["workflow-config", "conversation"]);
        assert!(out.status.success(), "{line:?}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "plain\n", "{line:?}");
    }
}

#[test]
fn conversation_fails_closed_on_a_broken_config_even_with_the_env_set() {
    // Spec scenario「壞 config fail-closed」與「對話用語的值不是字串時 fail-closed」。
    for (tag, doc) in [("conv-bad-yaml", BAD_YAML), ("conv-bad-type", "conversation: [plain, technical]\n")] {
        let p = TempProject::new(tag, doc);
        let out = p.run_env(&["workflow-config", "conversation"], &[("SPECLINK_CONVERSATION", "technical")]);
        assert!(!out.status.success(), "{doc:?} must exit non-zero");
        assert!(stderr_of(&out).contains("speclink/config.yaml"), "{doc:?}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), "", "{doc:?}");
    }
}

#[test]
fn conversation_refuses_an_extra_word() {
    // Spec scenario「多帶參數時拒絕」。
    let p = conversation_project("conv-extra", "");
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "conversation", "technical"]);
    assert!(!out.status.success(), "an extra word must exit non-zero");
    assert!(stderr_of(&out).contains("unexpected argument 'technical'"), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "");
    assert_eq!(p.config_bytes(), before);
}

#[test]
fn conversation_outside_the_set_reads_as_plain_and_breaks_nothing() {
    // Spec scenario「設定檔的對話用語不在合法值內時視為未設定」。
    let p = conversation_project("conv-casual", "conversation: casual\n");
    let out = p.run(&["workflow-config", "conversation"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "plain\n");
    let change = p.dir.join("speclink").join("changes").join("any-change");
    std::fs::create_dir_all(&change).unwrap();
    std::fs::write(change.join(".meta.yaml"), "schema: spec-driven\ncreated: 2026-12-03\n").unwrap();
    let out = p.run(&["instructions", "proposal", "--change", "any-change", "--json"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    let _ = json_of(&out);
    assert_eq!(stderr_of(&out), "", "no warning");
}

#[test]
fn conversation_in_the_app_config_is_inert() {
    // Spec scenario「.speclink.yaml 的 conversation 不生效」。
    let p = conversation_project("conv-app", "");
    std::fs::write(p.dir.join(".speclink.yaml"), "tools:\n  - claude\nconversation: technical\n").unwrap();
    let out = p.run(&["workflow-config", "conversation"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "plain\n");
    assert_eq!(stderr_of(&out), "");
}

#[test]
fn set_conversation_writes_and_show_reflects_the_canonical_value() {
    // Spec scenario「設定對話用語」與「顯示對話用語的正典值」。
    let p = conversation_project("conv-set", "locale: tw\n");
    let out = p.run(&["workflow-config", "set", "conversation", "technical"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ conversation = technical\n");
    assert_eq!(p.config_text(), "schema: spec-driven\n\nconversation: technical\n\nlocale: tw\n");
    let shown = p.run(&["workflow-config", "show", "--no-color"]);
    assert!(stdout_of(&shown).contains("  worktree     unset (off)\n  conversation technical\n  context      none\n"), "{}", stdout_of(&shown));
    assert_eq!(json_of(&p.run(&["workflow-config", "show", "--json"]))["conversation"], "technical");
}

#[test]
fn set_conversation_plain_keeps_the_line_and_empty_removes_it() {
    // Spec scenarios「明寫 plain 時保留鍵行」「空字串移除對話用語的鍵」「空值移除對話用語的鍵」。
    let p = conversation_project("conv-plain", "# wording\nconversation: technical\n");
    let out = p.run(&["workflow-config", "set", "conversation", "plain"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(p.config_text(), "schema: spec-driven\n# wording\nconversation: plain\n");
    let out = p.run(&["workflow-config", "set", "conversation", ""]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(p.config_text(), "schema: spec-driven\n# wording\n");
    let shown = p.run(&["workflow-config", "show", "--json"]);
    assert!(shown.status.success(), "{}", stderr_of(&shown));
    assert!(json_of(&shown)["conversation"].is_null());
}

#[test]
fn set_conversation_refuses_an_invalid_value_even_on_a_dry_run() {
    // Spec scenario「非法的對話用語值拒絕」。
    let p = conversation_project("conv-invalid", "");
    let before = p.config_bytes();
    for args in [
        &["workflow-config", "set", "conversation", "白話"][..],
        &["workflow-config", "set", "conversation", "白話", "--dry-run"],
    ] {
        let out = p.run(args);
        assert!(!out.status.success(), "{args:?} must exit non-zero");
        assert_eq!(stdout_of(&out), "", "{args:?}: no diff");
        assert!(
            stderr_of(&out).contains("Value for 'conversation' must be one of plain, technical (got '白話')"),
            "{args:?}: {}",
            stderr_of(&out)
        );
        assert_eq!(p.config_bytes(), before, "{args:?}");
    }
}

#[test]
fn show_does_not_apply_the_conversation_env_override() {
    // Spec scenario「show 不套用 SPECLINK_CONVERSATION」。
    let p = conversation_project("conv-show-env", "");
    let out = p.run_env(&["workflow-config", "show", "--json"], &[("SPECLINK_CONVERSATION", "technical")]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert!(json_of(&out)["conversation"].is_null());
}

#[test]
fn an_out_of_set_value_of_another_key_does_not_block_a_write() {
    // Spec scenario「其他政策鍵的值域外現值不擋寫入」：讀取寬鬆（手改的值讀成未設定），
    // 寫入只檢查這次指定的鍵——別的鍵的值不檢查，也不動。
    let p = conversation_project("conv-kept", "locale: 繁體中文\nconversation: casual\n");
    let out = p.run(&["workflow-config", "set", "tdd", "true"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    // The new key goes in as its own block under schema; the two lines stay as they are.
    assert_eq!(p.config_text(), "schema: spec-driven\n\ntdd: true\n\nlocale: 繁體中文\nconversation: casual\n");
}

#[test]
fn a_value_with_control_characters_of_another_key_does_not_block_a_write() {
    // 同一個情境在值帶控制字元時：`|` 區塊的值尾巴帶換行，改別的鍵照樣成功，值讀回來不變。
    let p = conversation_project("conv-kept-block", "conversation: |\n  casual\n");
    let out = p.run(&["workflow-config", "set", "tdd", "true"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    let shown = json_of(&p.run(&["workflow-config", "show", "--json"]));
    assert_eq!((shown["tdd"].clone(), shown["conversation"].clone()), (serde_json::json!(true), serde_json::json!("casual\n")));
}

#[test]
fn an_out_of_set_value_cannot_be_written_again_through_set() {
    // Spec scenario「值域外的現值不能經 set 再寫入」：打的值一律檢查，和檔案的現值相同也一樣。
    let doc = "schema: spec-driven\nlocale: 繁體中文\nconversation: casual\n";
    let p = conversation_project("conv-not-again", "locale: 繁體中文\nconversation: casual\n");
    for (key, value, message) in [
        ("conversation", "casual", "Error: Value for 'conversation' must be one of plain, technical (got 'casual')\n"),
        ("locale", "繁體中文", "Error: Value for 'locale' must be one of tw, ja, en (got '繁體中文')\n"),
    ] {
        let out = p.run(&["workflow-config", "set", key, value]);
        assert!(!out.status.success(), "{key}");
        assert_eq!(stderr_of(&out), message);
        assert_eq!(p.config_text(), doc, "nothing lands");
    }
}

#[test]
fn remote_set_keeps_an_out_of_set_value_of_another_key() {
    // 同一條規則在 remote 模式：用戶端以 server 的文件為現值規劃，送出的內容保留那個值。
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response_of("schema: spec-driven\nconversation: casual\n")),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("conv-remote-kept", &mock.base);
    let out = p.run(&["workflow-config", "set", "tdd", "true"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    let body: serde_json::Value = serde_json::from_str(&mock.find("PUT", "/config").body).expect("PUT body is JSON");
    assert_eq!(body["content"], "schema: spec-driven\n\ntdd: true\n\nconversation: casual\n");
}

/// Every file under `dir` with its bytes, sorted by path.
fn files_under(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                files.push((path, bytes));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn a_conversation_write_leaves_the_skill_files_as_they_are() {
    // Spec scenario「改對話用語設定不改變技能檔」：技能在執行時讀有效值，設定改了技能檔不過期。
    let p = conversation_project("conv-skills", "");
    std::fs::write(p.dir.join(".speclink.yaml"), "tools:\n  - claude\n").unwrap();
    generate_skills(&p, &[]);
    let skills = p.dir.join(CLAUDE).join("skills");
    let before = files_under(&skills);
    assert!(!before.is_empty(), "update wrote the skill files");

    let out = p.run(&["workflow-config", "set", "conversation", "technical"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(stderr_of(&out), "", "no stale hint");
    let out = p.run(&["update"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(files_under(&skills), before);
}

#[test]
fn set_help_says_what_conversation_takes() {
    // Spec scenario「說明寫出空值的作用」。
    let p = conversation_project("conv-help", "");
    let out = p.run(&["workflow-config", "set", "--help"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    let row = table_row(&stdout_of(&out), "<VALUE>");
    for text in [
        "an empty value unsets locale, spec_locale or conversation",
        "conversation takes plain or technical",
        "tdd/audit/worktree take true or false",
    ] {
        assert!(row.contains(text), "<VALUE> says {text:?}: {row}");
    }
}

// --- remote mode ---

#[derive(Clone, Debug)]
struct Captured {
    method: String,
    path: String,
    body: String,
}

struct MockServer {
    server: Arc<tiny_http::Server>,
    base: String,
    captured: Arc<Mutex<Vec<Captured>>>,
}

const BINDING_BODY: &str = r#"{"actor":{"id":"u_1","name":"Tester"},"project":{"id":"prj_1","key":"demo","name":"Demo"},"repo":{"id":"repo_1","key":"backend","name":"Backend"},"apiVersion":"1","engineVersion":"0.1.0","capabilities":{"events":{"transports":[],"polling":{"url":"/sync-state","etag":true}}}}"#;

fn mock_server(mut routes: Vec<(&'static str, &'static str, u16, String)>) -> MockServer {
    if !routes.iter().any(|(_, suffix, _, _)| *suffix == "/binding") {
        routes.push(("GET", "/binding", 200, BINDING_BODY.to_string()));
    }
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind mock server"));
    let port = server.server_addr().to_ip().expect("ip").port();
    let base = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let captured = Arc::new(Mutex::new(Vec::new()));
    let looper = Arc::clone(&server);
    let sink = Arc::clone(&captured);
    std::thread::spawn(move || {
        for mut req in looper.incoming_requests() {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let path = req.url().split('?').next().unwrap_or_default().to_string();
            sink.lock().unwrap().push(Captured {
                method: req.method().to_string(),
                path: path.clone(),
                body,
            });
            let hit = routes.iter().find(|(m, suffix, _, _)| {
                req.method().to_string() == *m
                    && path == format!("/api/speclink/v1/projects/demo{suffix}")
            });
            let (status, body) = match hit {
                Some((_, _, status, body)) => (*status, body.clone()),
                None => (
                    404,
                    r#"{"reason":"not_found","message":"no route","resource":"route","name":"?"}"#
                        .to_string(),
                ),
            };
            let resp = tiny_http::Response::from_string(body)
                .with_status_code(status)
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
                        .unwrap(),
                );
            let _ = req.respond(resp);
        }
    });
    MockServer { server, base, captured }
}

impl MockServer {
    fn find(&self, method: &str, path_suffix: &str) -> Captured {
        let caps = self.captured.lock().unwrap();
        caps.iter()
            .find(|c| {
                c.method == method
                    && c.path == format!("/api/speclink/v1/projects/demo{path_suffix}")
            })
            .unwrap_or_else(|| panic!("no captured {method} {path_suffix}; got {caps:?}"))
            .clone()
    }

    fn none(&self, method: &str, path_suffix: &str) -> bool {
        let caps = self.captured.lock().unwrap();
        !caps.iter().any(|c| {
            c.method == method && c.path == format!("/api/speclink/v1/projects/demo{path_suffix}")
        })
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

struct RemoteProject {
    dir: PathBuf,
}

impl RemoteProject {
    fn new(tag: &str, url: &str) -> RemoteProject {
        let dir = std::env::temp_dir().join(format!(
            "speclink-cli-workflow-config-remote-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".speclink.yaml"),
            format!("remote:\n  url: {url}\n  repo: backend\n"),
        )
        .unwrap();
        RemoteProject { dir }
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_speclink"));
        cmd.args(args)
            .current_dir(&self.dir)
            .env("NO_COLOR", "1")
            .env("SPECLINK_TOKEN", "tok");
        for key in [
            "SPECLINK_LOCALE",
            "SPECLINK_SPEC_LOCALE",
            "SPECLINK_TDD",
            "SPECLINK_AUDIT",
            "SPECLINK_WORKTREE",
            "SPECLINK_CONVERSATION",
            "SPECLINK_STORE_URL",
        ] {
            cmd.env_remove(key);
        }
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().expect("run speclink binary")
    }

    fn run_stdin(&self, args: &[&str], stdin: &str) -> Output {
        run_with_stdin(self.cmd(args), stdin)
    }
}

impl Drop for RemoteProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `GET /config` body carrying the fs fixture document at revision 7.
fn config_response() -> String {
    config_response_of(WF_YAML)
}

#[test]
fn remote_show_json_has_the_same_shape_as_fs() {
    // Spec scenario remote 模式輸出形狀一致.
    let mock = mock_server(vec![("GET", "/config", 200, config_response())]);
    let p = RemoteProject::new("show", &mock.base);
    let out = p.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let remote = json_of(&out);

    let fs = TempProject::new("remote-shape", WF_YAML);
    let fs_out = fs.run(&["workflow-config", "show", "--json"]);
    assert!(fs_out.status.success(), "stderr: {}", stderr_of(&fs_out));
    assert_eq!(remote, json_of(&fs_out), "remote and fs payloads are identical");
}

#[test]
fn remote_set_reads_then_writes_back_with_the_read_revision() {
    // Spec: remote 先讀 server 端現行內容與版本、套用同一改寫、寫回時附帶讀得的版本.
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("set", &mock.base);
    let out = p.run(&["workflow-config", "set", "audit", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));

    let put = mock.find("PUT", "/config");
    let body: serde_json::Value = serde_json::from_str(&put.body).expect("PUT body is JSON");
    assert_eq!(body["expectedRevision"], 7, "the read revision guards the write");
    let content = body["content"].as_str().expect("content string");
    assert!(content.contains("audit: true"), "the edit landed: {content}");
    assert!(content.contains("locale: tw"), "other keys preserved: {content}");
    assert!(
        !stdout_of(&out).contains('7') && !stdout_of(&out).contains("revision"),
        "the revision never surfaces in the command output: {}",
        stdout_of(&out)
    );
}

#[test]
fn remote_context_write_round_trips_through_show() {
    // Spec scenario remote context 寫入經版本檢查.
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("context", &mock.base);
    let out = p.run_stdin(
        &["workflow-config", "context", "--stdin"],
        "Remote project description.\n",
    );
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let put = mock.find("PUT", "/config");
    let body: serde_json::Value = serde_json::from_str(&put.body).expect("PUT body is JSON");
    let content = body["content"].as_str().expect("content string");
    assert!(
        content.contains("Remote project description."),
        "context written to the server document: {content}"
    );
}

#[test]
fn remote_revision_conflict_asks_for_a_rerun_without_overwriting() {
    // Spec scenario remote 版本衝突提示重跑.
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        (
            "PUT",
            "/config",
            409,
            r#"{"status":409,"reason":"revision_conflict","message":"stale write"}"#.into(),
        ),
    ]);
    let p = RemoteProject::new("conflict", &mock.base);
    let out = p.run(&["workflow-config", "set", "tdd", "true"]);
    assert!(!out.status.success(), "a CAS refusal must exit non-zero");
    let err = stderr_of(&out);
    assert!(
        err.contains("updated by someone else") && err.contains("re-run"),
        "stderr explains the conflict and the fix: {err}"
    );
}

#[test]
fn remote_dry_run_prints_the_diff_without_writing() {
    // Spec: --dry-run 行為與 fs 一致（remote 亦不送出寫入）.
    let mock = mock_server(vec![("GET", "/config", 200, config_response())]);
    let p = RemoteProject::new("dry-run", &mock.base);
    let out = p.run(&["workflow-config", "set", "locale", "ja", "--dry-run"]);
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    assert!(diff.contains("@@"), "unified diff hunk: {diff}");
    assert!(diff.contains("+locale: ja"), "added line: {diff}");
    assert!(mock.none("PUT", "/config"), "dry-run sends no write request");
}

#[test]
fn remote_review_write_warns_from_the_local_skill_files() {
    // Spec scenario remote 模式以本機工作區判定.
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("stale-hint", &mock.base);
    // remote fixture 預設沒有 tools 清單（探測視為沒有受管工具），補上 claude。
    let yaml = p.dir.join(".speclink.yaml");
    let declared = std::fs::read_to_string(&yaml).unwrap() + "tools:\n  - claude\n";
    std::fs::write(&yaml, declared).unwrap();
    write_skill_file(&p.dir.join(CLAUDE).join("skills"), "speclink-review", OLD_SKILLS);

    let out = p.run_stdin(&["workflow-config", "review", "critical", "--stdin"], "one rule\n");

    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ review.critical = 1 entries\n");
    assert!(
        stderr_of(&out).contains(&stale_hint(&format!("claude {OLD_SKILLS}"))),
        "stderr carries the hint naming claude: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_subagent_model_write_reads_then_writes_back_with_the_read_revision() {
    // Spec scenario remote 寫入經版本檢查。
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("subagent", &mock.base);
    let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ subagent_model.review.claude = opus\n");
    let put = mock.find("PUT", "/config");
    let body: serde_json::Value = serde_json::from_str(&put.body).expect("PUT body is JSON");
    assert_eq!(body["expectedRevision"], 7, "the read revision guards the write");
    let content = body["content"].as_str().expect("content string");
    let doc: serde_yaml::Value = serde_yaml::from_str(content).expect("content parses");
    assert_eq!(doc["subagent_model"]["review"]["claude"], serde_yaml::Value::from("opus"), "{content}");
    assert!(content.contains("locale: tw"), "other keys preserved: {content}");
    // 後續 show --json 讀回同一內容：server 端此後回傳剛寫入的文件。
    let after = mock_server(vec![(
        "GET",
        "/config",
        200,
        serde_json::json!({"schema": "spec-driven", "content": content, "revision": 8}).to_string(),
    )]);
    let reader = RemoteProject::new("subagent-readback", &after.base);
    let out = reader.run(&["workflow-config", "show", "--json"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(
        json_of(&out)["subagentModel"],
        serde_json::json!({"review": {"claude": "opus"}, "verify": {}, "choices": {}})
    );
}

#[test]
fn remote_subagent_model_conflict_asks_for_a_rerun() {
    // Spec scenario remote 版本衝突。
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        (
            "PUT",
            "/config",
            409,
            r#"{"status":409,"reason":"revision_conflict","message":"stale write"}"#.into(),
        ),
    ]);
    let p = RemoteProject::new("subagent-conflict", &mock.base);
    let out = p.run_stdin(&["workflow-config", "subagent-model", "choices", "codex", "--stdin"], "gpt-6.1-sol\n");
    assert!(!out.status.success(), "a CAS refusal must exit non-zero");
    let err = stderr_of(&out);
    assert!(err.contains("updated by someone else") && err.contains("re-run"), "stderr explains the conflict: {err}");
}

#[test]
fn remote_subagent_model_write_warns_from_the_local_skill_files() {
    // Spec：subagent-model 寫入的過期提示在 remote 模式同樣以本機工作區判定。
    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("subagent-stale-hint", &mock.base);
    let yaml = p.dir.join(".speclink.yaml");
    let declared = std::fs::read_to_string(&yaml).unwrap() + "tools:\n  - claude\n";
    std::fs::write(&yaml, declared).unwrap();
    write_skill_file(&p.dir.join(CLAUDE).join("skills"), "speclink-review", OLD_SKILLS);

    let out = p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]);

    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ subagent_model.review.claude = opus\n");
    assert!(
        stderr_of(&out).contains(&subagent_stale_hint(&format!("claude {OLD_SKILLS}"))),
        "stderr carries the hint naming claude: {}",
        stderr_of(&out)
    );
}

#[test]
fn remote_offline_fails_semantically_without_queueing() {
    // Spec: 連線離線時以非零 exit code 失敗並輸出語義化訊息，不暫存或排隊寫入.
    let mock = mock_server(vec![("GET", "/config", 200, config_response())]);
    let base = mock.base.clone();
    let p = RemoteProject::new("offline", &base);
    drop(mock); // server gone — the connection is refused
    let out = p.run(&["workflow-config", "set", "tdd", "true"]);
    assert!(!out.status.success(), "offline must exit non-zero");
    let err = stderr_of(&out);
    assert!(
        err.contains("unreachable") || err.contains("connection"),
        "stderr is a semantic connection failure: {err}"
    );
    assert!(
        !p.dir.join(".speclink").exists(),
        "nothing is queued or spooled locally"
    );
}

// --- conversation (remote) ---

/// `GET /config` body carrying `content` at revision 7.
fn config_response_of(content: &str) -> String {
    serde_json::json!({ "schema": "spec-driven", "content": content, "revision": 7 }).to_string()
}

const UNAUTHENTICATED: &str = r#"{"status":401,"reason":"unauthenticated","message":"token expired"}"#;

/// A remote project whose server is gone: the port refuses connections.
fn offline_remote(tag: &str) -> RemoteProject {
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    };
    RemoteProject::new(tag, &format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo"))
}

#[test]
fn remote_conversation_applies_the_local_env_to_the_server_document() {
    // Spec scenario「remote 模式套用本機的環境變數」（design D4）。
    let mock = mock_server(vec![("GET", "/config", 200, config_response_of("schema: spec-driven\nconversation: plain\n"))]);
    let p = RemoteProject::new("conv-env", &mock.base);
    let out = p.run(&["workflow-config", "conversation", "--json"]);
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(json_of(&out), serde_json::json!({ "conversation": "plain" }), "the server document's value");
    let out = p
        .cmd(&["workflow-config", "conversation", "--json"])
        .env("SPECLINK_CONVERSATION", "technical")
        .output()
        .expect("run speclink binary");
    assert!(out.status.success(), "{}", stderr_of(&out));
    assert_eq!(json_of(&out), serde_json::json!({ "conversation": "technical" }), "the local env wins");
    assert!(mock.none("PUT", "/config"), "a read writes nothing to the server");
}

#[test]
fn remote_conversation_offline_or_unauthenticated_fails_without_printing_a_value() {
    // Spec scenario「remote 模式離線或認證失效」：不以內建預設代替。
    let mock = mock_server(vec![("GET", "/config", 401, UNAUTHENTICATED.into())]);
    let dead_key = RemoteProject::new("conv-401", &mock.base);
    let offline = offline_remote("conv-offline");
    // Each failure names its cause: the refused key by its HTTP status, the dead server as
    // a connection failure (the wording of remote_offline_fails_semantically_without_queueing).
    for (p, causes) in [(&dead_key, &["HTTP 401"][..]), (&offline, &["unreachable", "connection"])] {
        let out = p.run(&["workflow-config", "conversation"]);
        assert!(!out.status.success(), "must exit non-zero");
        let err = stderr_of(&out);
        assert!(causes.iter().any(|cause| err.contains(cause)), "stderr names the cause {causes:?}: {err}");
        assert_eq!(stdout_of(&out), "", "no plain stands in for the server's value");
    }
}

#[test]
fn remote_set_conversation_under_four_connection_states() {
    // Spec scenario「remote 模式寫入對話用語」。
    let doc = "schema: spec-driven\nlocale: tw\n";
    let set = ["workflow-config", "set", "conversation", "technical"];

    let mock = mock_server(vec![
        ("GET", "/config", 200, config_response_of(doc)),
        ("PUT", "/config", 200, r#"{"revision":8}"#.into()),
    ]);
    let p = RemoteProject::new("conv-set-ok", &mock.base);
    let out = p.run(&set);
    assert!(out.status.success(), "{}", stderr_of(&out));
    let body: serde_json::Value = serde_json::from_str(&mock.find("PUT", "/config").body).expect("PUT body is JSON");
    assert_eq!(body["expectedRevision"], 7);
    assert!(body["content"].as_str().unwrap().contains("conversation: technical\n"), "{body}");

    let conflict = mock_server(vec![
        ("GET", "/config", 200, config_response_of(doc)),
        ("PUT", "/config", 409, r#"{"status":409,"reason":"revision_conflict","message":"stale write"}"#.into()),
    ]);
    let p = RemoteProject::new("conv-set-conflict", &conflict.base);
    let out = p.run(&set);
    assert!(!out.status.success());
    let err = stderr_of(&out);
    assert!(err.contains("updated by someone else") && err.contains("re-run"), "{err}");

    let dead_key = mock_server(vec![("GET", "/config", 401, UNAUTHENTICATED.into())]);
    let p = RemoteProject::new("conv-set-401", &dead_key.base);
    let out = p.run(&set);
    assert!(!out.status.success());
    assert!(!stderr_of(&out).trim().is_empty());
    assert!(dead_key.none("PUT", "/config"), "nothing is written");

    let p = offline_remote("conv-set-offline");
    let out = p.run(&set);
    assert!(!out.status.success());
    assert!(!stderr_of(&out).trim().is_empty());
    assert!(!p.dir.join(".speclink").exists(), "nothing is queued or spooled locally");
}

// --- worktree 政策閘：技能足跡隨政策進出 ---
// Spec workspace-tools「worktree 技能的政策條件式生成」。

/// 受閘控技能於 claude 足跡下的目錄（跨平台以分段 join，不寫死分隔符）。
const GATED_SKILLS: [&str; 2] = [
    ".claude/skills/speclink-apply-with-worktree",
    ".claude/skills/speclink-worktree-merge",
];

fn dir_exists(p: &TempProject, rel: &str) -> bool {
    p.dir.join(rel.split('/').collect::<PathBuf>()).is_dir()
}

#[test]
fn update_generates_worktree_skills_only_while_the_policy_is_on() {
    // Scenario「政策開啟時注入兩顆技能」＋「政策由開改關後再生即清理」：同一個
    // fixture 走完開→關，證明 update 是收斂的（不是只在初次生成時判斷）。
    let p = TempProject::new("gate-flip", "schema: spec-driven\nworktree: true\n");

    let out = p.run(&["update"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    for rel in GATED_SKILLS {
        assert!(dir_exists(&p, rel), "政策開啟時須生成 {rel}");
    }

    std::fs::write(p.config_path(), "schema: spec-driven\n").unwrap();
    let out = p.run(&["update"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    for rel in GATED_SKILLS {
        assert!(!dir_exists(&p, rel), "政策關閉後須清理 {rel}");
    }
    // 其餘技能不受影響；指令檔一律不生成。
    assert!(dir_exists(&p, ".claude/skills/speclink-apply"), "非閘控技能須保留");
    assert!(!p.dir.join("CLAUDE.md").exists(), "指令檔不得生成");
}

#[test]
fn the_worktree_env_override_does_not_affect_generation() {
    // Scenario「環境變數不影響生成」：env 是執行期逃生口，注入只跟檔值走。
    let p = TempProject::new("gate-env", "schema: spec-driven\n");
    let out = p.run_env(&["update"], &[("SPECLINK_WORKTREE", "true")]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    for rel in GATED_SKILLS {
        assert!(!dir_exists(&p, rel), "env 不得使 {rel} 被生成");
    }
}

// --- set worktree：寫入後同步足跡，關閉前先擋活躍 worktree ---
// Spec workflow-config「worktree 欄位寫入的技能同步與關閉擋下」。

/// 把 fixture 變成一個真的 git 主 checkout（worktree 探索的前提）。
fn git_init(p: &TempProject) {
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&p.dir)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.test")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.test")
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "seed"]);
}

/// Attach a linked worktree on `speclink/<change>` with that change present in
/// both copies — the three conditions discovery requires for a mapping.
fn attach_worktree(p: &TempProject, change: &str) -> PathBuf {
    let change_dir = p.dir.join("speclink").join("changes").join(change);
    std::fs::create_dir_all(&change_dir).unwrap();
    std::fs::write(change_dir.join("proposal.md"), "## Why\n\nseed\n").unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&p.dir)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.test")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.test")
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["add", "-A"]);
    git(&["commit", "-qm", "change"]);
    let wt = p.dir.join("wt");
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        &format!("speclink/{change}"),
        wt.to_str().unwrap(),
    ]);
    wt
}

#[test]
fn set_worktree_true_then_false_moves_the_skill_footprint_with_it() {
    // Scenario「set true 寫入並注入技能」＋「set false 無活躍 worktree 時寫入並清理」。
    let p = TempProject::new("set-wt-sync", "schema: spec-driven\n");

    let out = p.run(&["workflow-config", "set", "worktree", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    for rel in GATED_SKILLS {
        assert!(dir_exists(&p, rel), "set true 後須注入 {rel}");
    }

    let out = p.run(&["workflow-config", "set", "worktree", "false"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    for rel in GATED_SKILLS {
        assert!(!dir_exists(&p, rel), "set false 後須清理 {rel}");
    }
}

#[test]
fn setting_another_policy_key_does_not_touch_the_skill_footprint() {
    // 同步只綁 worktree 鍵：改 locale 不該重寫技能檔（其他鍵的寫入語意不變）。
    let p = TempProject::new("set-wt-scope", "schema: spec-driven\n");
    let out = p.run(&["workflow-config", "set", "locale", "ja"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(
        !dir_exists(&p, ".claude/skills/speclink-apply"),
        "非 worktree 鍵的寫入不觸發足跡生成"
    );
}

#[test]
fn set_worktree_false_is_refused_while_a_linked_worktree_is_active() {
    // Scenario「set false 遇活躍 worktree 拒絕」：非零 exit、stderr 列 change 名／
    // 分支／路徑、config 位元組不變、足跡不動。
    let p = TempProject::new("set-wt-blocked", "schema: spec-driven\n");
    git_init(&p);
    let out = p.run(&["workflow-config", "set", "worktree", "true"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let wt = attach_worktree(&p, "add-auth");
    let before = p.config_bytes();

    let out = p.run(&["workflow-config", "set", "worktree", "false"]);

    assert!(!out.status.success(), "有活躍 worktree 時須以非零 exit 拒絕");
    let err = stderr_of(&out);
    assert!(err.contains("add-auth"), "stderr 須列 change 名: {err}");
    assert!(err.contains("speclink/add-auth"), "stderr 須列分支: {err}");
    // 路徑來自 `git worktree list`：git 在 Windows 以正斜線回報，且會把 %TMP% 的
    // 8.3 短名展開（RUNNERAD~1 → runneradmin），測試手上的 PathBuf 是反斜線＋短名。
    // 僅 Windows 走 canonicalize 展開短名並剝去 \\?\ 前綴（macOS 解 symlink 反而
    // 與 git 回報不同底）；拼法不是契約，指到同一個 worktree 才是。
    let wt = if cfg!(windows) { wt.canonicalize().expect("canonicalize worktree") } else { wt };
    let slashed = |s: &str| s.replace('\\', "/");
    let want = slashed(wt.to_str().unwrap());
    assert!(
        slashed(&err).contains(want.trim_start_matches("//?/")),
        "stderr 須列 worktree 路徑: {err}"
    );
    assert!(err.contains("worktree-merge"), "stderr 須指出收尾方式: {err}");
    assert_eq!(p.config_bytes(), before, "拒絕時 config.yaml 位元組不得變");
    for rel in GATED_SKILLS {
        assert!(dir_exists(&p, rel), "拒絕時足跡不得變動：{rel} 須仍在");
    }
}

#[test]
fn set_worktree_false_is_allowed_when_the_policy_is_already_off() {
    // 擋下的條件是「由 true 改 false」（spec 字面）——政策本來就關著時，
    // 技能本來就不在，殘留的 worktree 沒有「會被抽走收尾工具」的風險，
    // 這個 no-op 寫入不得被擋。
    let p = TempProject::new("set-wt-noop", "schema: spec-driven\n");
    git_init(&p);
    attach_worktree(&p, "add-auth");

    let out = p.run(&["workflow-config", "set", "worktree", "false"]);

    assert!(
        out.status.success(),
        "政策已關時 set false 為 no-op，不得被擋：{}",
        stderr_of(&out)
    );
    // 寫入預設值不落鍵（缺席＝false，既有政策寫入語意），故看 show 的正典值。
    let payload = json_of(&p.run(&["workflow-config", "show", "--json"]));
    assert_eq!(payload["worktree"], false, "值仍為 false: {payload}");
}

#[test]
fn a_failed_skill_sync_keeps_the_config_write_and_points_at_update() {
    // Scenario「技能同步失敗時 config 寫入仍成立」（design D2 的半套語意）：
    // config 為正典、exit code 非 0、stderr 指向重跑 speclink update。
    let p = TempProject::new("set-wt-sync-fail", "schema: spec-driven\n");
    // 技能目錄的位置擺一個同名檔案，讓足跡生成必敗。
    let blocker = p.dir.join(".claude").join("skills");
    std::fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    std::fs::write(&blocker, "not a directory").unwrap();

    let out = p.run(&["workflow-config", "set", "worktree", "true"]);

    assert!(!out.status.success(), "同步失敗須以非零 exit 回報");
    let err = stderr_of(&out);
    assert!(err.contains("speclink update"), "stderr 須指向重跑 update: {err}");
    assert!(
        p.config_text().contains("worktree: true"),
        "config 已寫入為正典：{}",
        p.config_text()
    );
}

// --- 值沒有變的寫入：不寫檔，也沒有後續動作 ---
// Spec workflow-config「流程設定的寫入經命令執行層」的 Scenario「值沒有變時不同步技能
// 也不提示」與其 Example（逐列）。

#[test]
fn a_worktree_write_that_changes_nothing_does_not_sync_the_skills() {
    for (doc, value) in [("schema: spec-driven\nworktree: true\n", "true"), ("schema: spec-driven\n", "false")] {
        let p = TempProject::new(&format!("noop-wt-{value}"), doc);
        let out = p.run(&["workflow-config", "set", "worktree", value]);
        assert!(out.status.success(), "{value}: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out), format!("✓ worktree = {value}\n"), "only the confirmation line");
        assert_eq!(p.config_text(), doc, "{value}: config.yaml is byte-for-byte unchanged");
        assert!(!p.dir.join(".claude").exists(), "{value}: no skill footprint is generated");
    }
}

#[test]
fn a_station_rule_write_that_changes_nothing_gives_no_stale_hint() {
    let p = TempProject::new("noop-hint", WF_YAML);
    generate_skills(&p, &[(CLAUDE, OLD_SKILLS)]);
    let before = p.config_bytes();
    let out = p.run(&["workflow-config", "review", "baseline", "extend"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ review.baseline = extend (default)\n");
    assert_eq!(stderr_of(&out), "", "nothing was written, so nothing is probed");
    let out = p.run(&["workflow-config", "subagent-model", "verify", "claude", ""]);
    assert_eq!(stdout_of(&out), "✓ subagent_model.verify.claude unchanged\n");
    assert_eq!(stderr_of(&out), "");
    assert_eq!(p.config_bytes(), before);
}

#[test]
fn a_write_that_changes_nothing_does_not_create_a_missing_config() {
    let p = TempProject::new("noop-absent", "");
    std::fs::remove_file(p.config_path()).unwrap();
    let out = p.run(&["workflow-config", "set", "tdd", "false"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ tdd = false\n");
    assert!(!p.config_path().exists(), "no empty config.yaml is created");
}

#[test]
fn rules_proposal_from_stdin_prints_and_writes_what_it_did_before_the_command_layer() {
    // Spec scenario「CLI 的輸出與寫出的檔案不變」：stdout、stderr、exit code 與整份
    // config.yaml 的位元組，都是變更前的 CLI 對同一份輸入給出的結果。
    let p = TempProject::new("rules-proposal-frozen", WF_YAML);
    let out = p.run_stdin(&["workflow-config", "rules", "proposal", "--stdin"], "Rule one\n  Rule two  \n\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout_of(&out), "✓ rules.proposal = 2 entries\n");
    assert_eq!(stderr_of(&out), "");
    assert_eq!(
        p.config_text(),
        "\
schema: spec-driven
locale: tw
tdd: true
context: |
  Project context line one.
  Line two.
rules:
  proposal:
  - Rule one
  - Rule two
  design:
  - Name the crate boundary
  - List one alternative
  tasks:
  - Use checkbox format
"
    );
}

#[test]
fn remote_write_that_changes_nothing_gives_no_stale_hint() {
    // 過期提示在兩種模式都看變動的鍵：remote 模式照常送出寫入，但審查規則沒有變時不提示。
    let server = mock_server(vec![
        ("GET", "/config", 200, config_response()),
        ("PUT", "/config", 200, r#"{"revision":8}"#.to_string()),
    ]);
    let p = RemoteProject::new("remote-noop-hint", &server.base);
    // 與 remote_review_write_warns_from_the_local_skill_files 同一組前提：宣告 claude、
    // 技能檔舊於引擎——那個測試在規則有變時會提示。
    let yaml = p.dir.join(".speclink.yaml");
    let declared = std::fs::read_to_string(&yaml).unwrap() + "tools:\n  - claude\n";
    std::fs::write(&yaml, declared).unwrap();
    write_skill_file(&p.dir.join(CLAUDE).join("skills"), "speclink-review", OLD_SKILLS);
    let out = p.run(&["workflow-config", "review", "baseline", "extend", "--no-color"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "✓ review.baseline = extend (default)\n");
    assert!(!stderr_of(&out).contains(STALE_HINT), "nothing changed: {}", stderr_of(&out));
    assert!(!server.none("PUT", "/config"), "the remote arm still sends its write");
}

// --- 移除鍵或區塊時收掉多出來的空行（desktop-conversation-wording-setting）---

/// The shape `speclink init` writes: `schema`, a blank line, then comments only.
const TEMPLATE_LIKE_YAML: &str = "\
schema: spec-driven

# Workflow policy (optional)
# tdd: true

# Per-artifact rules (optional)
#   rules:
#     tasks:
#       - Break tasks into chunks of max 2 hours
";

#[test]
fn add_then_remove_returns_the_original_through_each_writer() {
    // Spec requirements「workflow-config set 政策欄位寫入」「workflow-config review 寫入」
    // 「workflow-config subagent-model 寫入」under「移除鍵或區塊時收掉多出來的空行」:
    // add then remove leaves the file byte for byte as before.
    let p = TempProject::new("blank-round-trip", TEMPLATE_LIKE_YAML);
    let original = p.config_bytes();
    let check = |label: &str, add: Output, remove: Output| {
        assert!(add.status.success(), "{label} add: {}", stderr_of(&add));
        assert!(remove.status.success(), "{label} remove: {}", stderr_of(&remove));
        assert_eq!(
            p.config_text(),
            TEMPLATE_LIKE_YAML,
            "{label}: add then remove returns the original"
        );
        assert_eq!(p.config_bytes(), original);
    };
    check(
        "set tdd",
        p.run(&["workflow-config", "set", "tdd", "true"]),
        p.run(&["workflow-config", "set", "tdd", "false"]),
    );
    check(
        "review critical",
        p.run_stdin(&["workflow-config", "review", "critical", "--stdin"], "x\n"),
        p.run_stdin(&["workflow-config", "review", "critical", "--stdin"], ""),
    );
    check(
        "subagent-model review",
        p.run(&["workflow-config", "subagent-model", "review", "claude", "opus"]),
        p.run(&["workflow-config", "subagent-model", "review", "claude", ""]),
    );
}

#[test]
fn set_dry_run_diff_shows_the_dropped_blank_line() {
    // Spec scenario dry-run 的 diff 顯示多移除的空行.
    let doc = "schema: spec-driven\n\ntdd: true\n\n# 註解\n";
    let p = TempProject::new("blank-dry-run", doc);
    let out = p.run(&["workflow-config", "set", "tdd", "false", "--dry-run"]);
    assert!(out.status.success(), "dry-run exits 0: {}", stderr_of(&out));
    let diff = stdout_of(&out);
    let changed: Vec<&str> = diff
        .lines()
        .filter(|l| {
            (l.starts_with('-') || l.starts_with('+'))
                && !l.starts_with("---")
                && !l.starts_with("+++")
        })
        .collect();
    assert_eq!(changed.len(), 2, "exactly two changed lines: {diff}");
    assert!(changed.contains(&"-tdd: true"), "the key line goes: {diff}");
    assert!(changed.contains(&"-"), "one blank line goes: {diff}");
    assert!(changed.iter().all(|l| l.starts_with('-')), "nothing is added: {diff}");
    assert_eq!(p.config_text(), doc, "config.yaml is byte-for-byte unchanged");
}

#[test]
fn clearing_a_block_after_a_context_that_ends_in_a_blank_line_is_not_refused() {
    // Spec scenario 空行屬於前一個值時不收: the blank line that ends a `|+` context
    // is part of its value, so clearing the rules appended after it leaves it alone.
    let doc = "schema: spec-driven\n\ncontext: |+\n  foo\n\n";
    let p = TempProject::new("blank-in-value", doc);
    let add = p.run_stdin(&["workflow-config", "rules", "proposal", "--stdin"], "r1\n");
    assert!(add.status.success(), "add: {}", stderr_of(&add));
    assert_ne!(p.config_text(), doc, "the add step changes the file");
    let remove = p.run_stdin(&["workflow-config", "rules", "proposal", "--stdin"], "");
    assert!(remove.status.success(), "remove must not be refused: {}", stderr_of(&remove));
    assert_eq!(p.config_text(), doc, "the file, and with it the context value, is as before the add");
}

// --- 連到遠端時切換 worktree 政策（先檢查、再寫入 Server、最後同步這個 checkout 的技能） ---

/// Claude's skill files of a remote project, by path from its root.
fn claude_skills(p: &RemoteProject) -> BTreeMap<String, Vec<u8>> {
    let root = p.dir.join(".claude").join("skills");
    if !root.exists() {
        return BTreeMap::new();
    }
    files_under(&root)
        .into_iter()
        .map(|(path, bytes)| (path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"), bytes))
        .collect()
}

fn has_worktree_skills(p: &RemoteProject) -> bool {
    let files = claude_skills(p);
    let has = |skill: &str| files.contains_key(&format!("{skill}/SKILL.md"));
    let both = [has("speclink-apply-with-worktree"), has("speclink-worktree-merge")];
    assert_eq!(both[0], both[1], "the two come and go together");
    both[0]
}

/// A checkout of `url` that has claude for its tool.
fn remote_with_claude(tag: &str, url: &str) -> RemoteProject {
    let p = RemoteProject::new(tag, url);
    std::fs::write(p.dir.join(".speclink.yaml"), format!("tools:\n  - claude\nremote:\n  url: {url}\n  repo: backend\n"))
        .unwrap();
    p
}

/// Make the checkout a git repo with a worktree on `branch`. It holds no spec
/// folder: the change is on the Server.
fn remote_worktree(p: &RemoteProject, branch: &str) {
    git(&p.dir, &["init", "-q", "-b", "main"]);
    for (key, value) in [("user.name", "t"), ("user.email", "t@example.test"), ("commit.gpgsign", "false")] {
        git(&p.dir, &["config", key, value]);
    }
    git(&p.dir, &["commit", "-q", "--allow-empty", "-m", "seed"]);
    let path = p.dir.join("wt");
    git(&p.dir, &["worktree", "add", "-q", "-b", branch, path.to_str().unwrap()]);
}

/// 2026-11-12T03:00:00Z, in milliseconds.
const DOOR_AT: u64 = 1_794_452_400_000;

fn door_with_policy(worktree: &str) -> crate::door::Door {
    let config = format!("schema: spec-driven\n{worktree}");
    crate::door::door(
        &[
            ("config.yaml", config.as_str()),
            ("changes/add-auth/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-01\n"),
            ("changes/add-auth/proposal.md", "## Why\n\nseed\n"),
        ],
        DOOR_AT,
    )
}

const WORKTREE_ON: [&str; 4] = ["workflow-config", "set", "worktree", "true"];
const WORKTREE_OFF: [&str; 4] = ["workflow-config", "set", "worktree", "false"];

fn policy_on_the_server(p: &RemoteProject) -> serde_json::Value {
    json_of(&p.run(&["workflow-config", "show", "--json"]))["worktree"].clone()
}

#[test]
fn remote_set_worktree_moves_this_checkouts_skills_with_the_policy() {
    let door = door_with_policy("");
    let p = remote_with_claude("wt-on", &door.base);
    let out = p.run(&WORKTREE_ON);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stderr_of(&out), "");
    let lines: Vec<String> = stdout_of(&out).lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 2, "the write, then the sync: {lines:?}");
    assert!(lines[0].contains("worktree"), "{lines:?}");
    assert_eq!(lines[1], "✓ skills synced (claude)");
    assert_eq!(
        door.verb_calls(),
        ["GET /config", "PUT /config", "POST /skills"],
        "turning it on asks for no change list"
    );
    assert_eq!(policy_on_the_server(&p), true);
    assert!(has_worktree_skills(&p));

    // What `speclink update` makes of the same Server.
    let updated = remote_with_claude("wt-on-update", &door.base);
    assert!(updated.run(&["update"]).status.success());
    assert_eq!(claude_skills(&p), claude_skills(&updated));

    let out = p.run(&WORKTREE_OFF);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(policy_on_the_server(&p), false);
    assert!(!has_worktree_skills(&p) && claude_skills(&p).contains_key("speclink-apply/SKILL.md"));
}

#[test]
fn remote_set_worktree_false_is_refused_while_a_worktree_is_open() {
    let door = door_with_policy("worktree: true\n");
    let p = remote_with_claude("wt-open", &door.base);
    assert!(p.run(&["update"]).status.success());
    remote_worktree(&p, "speclink/add-auth");
    let (skills, asked) = (claude_skills(&p), door.verb_calls().len());

    let out = p.run(&WORKTREE_OFF);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout_of(&out), "");
    // The path as git lists it: the only spelling that holds on every platform.
    let path = speclink_core::testkit::listed_worktrees(&p.dir).remove(0);
    let listed = format!("\n  - add-auth (speclink/add-auth) at {}\n", path.display());
    let err = stderr_of(&out);
    assert!(err.contains(&listed), "{err}");
    assert!(err.contains("speclink-worktree-merge"), "{err}");
    assert_eq!(door.verb_calls()[asked..], ["GET /config", "GET /changes"], "nothing was written");
    assert_eq!(claude_skills(&p), skills);
    assert_eq!(policy_on_the_server(&p), true);

    // A dry run checks nothing, writes nothing and syncs nothing.
    let asked = door.verb_calls().len();
    let out = p.run(&["workflow-config", "set", "worktree", "false", "--dry-run"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(door.verb_calls()[asked..], ["GET /config"]);
    assert_eq!(claude_skills(&p), skills);
}

#[test]
fn remote_set_worktree_false_does_not_wait_for_an_archived_change() {
    let door = door_with_policy("worktree: true\n");
    door.put("archive/changes/2026-11-10-old/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-01\n", DOOR_AT);
    let p = remote_with_claude("wt-archived", &door.base);
    assert!(p.run(&["update"]).status.success());
    assert!(has_worktree_skills(&p));
    remote_worktree(&p, "speclink/old");

    let out = p.run(&WORKTREE_OFF);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(policy_on_the_server(&p), false);
    assert!(!has_worktree_skills(&p));
    for skill in ["speclink-apply-with-worktree", "speclink-worktree-merge"] {
        assert!(!p.dir.join(".claude").join("skills").join(skill).exists(), "{skill}: the folder is gone too");
    }
}

#[test]
fn remote_set_worktree_false_does_not_wait_for_a_worktree_whose_folder_is_gone() {
    let door = door_with_policy("worktree: true\n");
    let p = remote_with_claude("wt-gone", &door.base);
    remote_worktree(&p, "speclink/add-auth");
    // Git still lists a locked one, and does not call it prunable.
    git(&p.dir, &["worktree", "lock", "wt"]);
    std::fs::remove_dir_all(p.dir.join("wt")).unwrap();
    assert_eq!(speclink_core::testkit::listed_worktrees(&p.dir).len(), 1);

    let out = p.run(&WORKTREE_OFF);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(policy_on_the_server(&p), false);
}

#[test]
fn remote_worktree_writes_that_change_nothing_and_other_keys_leave_the_skills_alone() {
    let door = door_with_policy("");
    let p = remote_with_claude("wt-other-key", &door.base);
    remote_worktree(&p, "speclink/add-auth");
    // Off already: no worktree can lose its merge skill.
    for args in [WORKTREE_OFF, ["workflow-config", "set", "tdd", "true"]] {
        let asked = door.verb_calls().len();
        let out = p.run(&args);
        assert!(out.status.success(), "stderr: {}", stderr_of(&out));
        assert_eq!(stdout_of(&out).lines().count(), 1, "{}", stdout_of(&out));
        assert_eq!(door.verb_calls()[asked..], ["GET /config", "PUT /config"], "{args:?}");
        assert_eq!(claude_skills(&p), BTreeMap::new());
    }
}

/// The routes of a server that takes the write and answers `/skills` with
/// `skills`; its handshake declares skills when there are any.
fn policy_server(put: (u16, &str), skills: Option<(u16, String)>) -> MockServer {
    let mut routes = vec![
        ("GET", "/config", 200, config_response_of("schema: spec-driven\n")),
        ("PUT", "/config", put.0, put.1.to_string()),
    ];
    if let Some((status, body)) = skills {
        let declared = r#""capabilities":{"skills":{"version":"v1.58.0"},"#;
        routes.push(("GET", "/binding", 200, BINDING_BODY.replace(r#""capabilities":{"#, declared)));
        routes.push(("POST", "/skills", status, body));
    }
    mock_server(routes)
}

const WRITTEN: (u16, &str) = (200, r#"{"revision":8}"#);

#[test]
fn remote_set_worktree_uses_the_local_templates_when_the_server_gives_no_skills() {
    let mock = policy_server(WRITTEN, None);
    let p = remote_with_claude("wt-old-server", &mock.base);
    let out = p.run(&WORKTREE_ON);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(mock.find("PUT", "/config").body.contains("worktree: true"));
    assert!(mock.none("POST", "/skills"));
    let err = stderr_of(&out);
    assert_eq!(err.lines().count(), 1, "one line: {err}");
    for part in ["this CLI's templates", "do not follow the server's worktree policy", "does not provide skills"] {
        assert!(err.contains(part), "{part:?}: {err}");
    }

    let updated = remote_with_claude("wt-old-server-update", &mock.base);
    assert!(updated.run(&["update"]).status.success());
    assert!(!claude_skills(&p).is_empty());
    assert!(!has_worktree_skills(&p), "the local templates do not follow the Server's policy");
    assert_eq!(claude_skills(&p), claude_skills(&updated));
}

#[test]
fn remote_set_worktree_says_that_the_policy_stands_when_the_sync_fails() {
    let mock = policy_server(WRITTEN, Some((500, "{}".to_string())));
    let p = remote_with_claude("wt-sync-fails", &mock.base);
    let skill = p.dir.join(".claude").join("skills").join("speclink-apply").join("SKILL.md");
    std::fs::create_dir_all(skill.parent().unwrap()).unwrap();
    std::fs::write(&skill, "as it was").unwrap();
    let before = claude_skills(&p);

    let out = p.run(&WORKTREE_ON);
    assert_eq!(out.status.code(), Some(1));
    assert!(mock.find("PUT", "/config").body.contains("worktree: true"), "the Server has the new value");
    assert_eq!(stdout_of(&out).lines().count(), 1, "the write is reported: {}", stdout_of(&out));
    let err = stderr_of(&out);
    for part in ["config.yaml written", "could not get the skills from the server", "re-run `speclink update`"] {
        assert!(err.contains(part), "{part:?}: {err}");
    }
    assert_eq!(claude_skills(&p), before);
}

#[test]
fn remote_set_worktree_syncs_nothing_when_the_write_was_refused() {
    const CONFLICT: &str = r#"{"status":409,"reason":"revision_conflict","message":"stale write"}"#;
    const DENIED: &str = r#"{"status":403,"reason":"permission_denied","message":"only an admin changes it"}"#;
    for (put, says) in [((409, CONFLICT), "re-run this command"), ((403, DENIED), "only an admin changes it")] {
        let mock = policy_server(put, Some((200, "{}".to_string())));
        let p = remote_with_claude(&format!("wt-refused-{}", put.0), &mock.base);
        let out = p.run(&WORKTREE_ON);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(stdout_of(&out), "");
        assert!(stderr_of(&out).contains(says), "{}", stderr_of(&out));
        assert!(mock.none("POST", "/skills"));
        assert_eq!(claude_skills(&p), BTreeMap::new());
    }
}

#[test]
fn remote_set_worktree_says_which_tool_the_server_gave_no_skills_and_which_version_it_replaced() {
    let skill = |version: &str| format!("---\nname: speclink-apply\nmetadata:\n  version: \"{version}\"\n---\n");
    let answer = serde_json::json!({ "version": "v1.58.0", "targets": [
        { "tool": "claude", "skills": [{ "name": "apply", "digest": "sha256:00", "content": skill("v1.58.0") }] },
        { "tool": "codex", "skills": [] },
    ]});
    let mock = policy_server(WRITTEN, Some((200, answer.to_string())));
    let p = remote_with_claude("wt-partial", &mock.base);
    let config = std::fs::read_to_string(p.dir.join(".speclink.yaml")).unwrap();
    std::fs::write(p.dir.join(".speclink.yaml"), config.replace("  - claude\n", "  - claude\n  - codex\n")).unwrap();
    let file = p.dir.join(".claude").join("skills").join("speclink-apply").join("SKILL.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, skill("v1.60.0")).unwrap();

    let out = p.run(&WORKTREE_ON);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).ends_with("✓ skills synced (claude)\n"), "{}", stdout_of(&out));
    let err = stderr_of(&out);
    assert!(err.contains("the server's version v1.58.0 (this checkout had v1.60.0)"), "{err}");
    assert!(err.contains("the server gives no skills for: codex"), "{err}");

    // No tool at all is not "no tools configured".
    let nothing = serde_json::json!({ "version": "v1.58.0", "targets": [{ "tool": "claude", "skills": [] }] });
    let mock = policy_server(WRITTEN, Some((200, nothing.to_string())));
    let p = remote_with_claude("wt-nothing", &mock.base);
    let out = p.run(&WORKTREE_ON);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert!(stdout_of(&out).ends_with("✓ skills synced (the server gave none)\n"), "{}", stdout_of(&out));
}

#[test]
fn remote_set_worktree_without_a_tool_asks_for_no_skills() {
    let door = door_with_policy("");
    let p = RemoteProject::new("wt-no-tool", &door.base);
    std::fs::write(p.dir.join(".speclink.yaml"), format!("tools: []\nremote:\n  url: {}\n  repo: backend\n", door.base))
        .unwrap();
    let out = p.run(&WORKTREE_ON);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    assert_eq!(stderr_of(&out), "");
    assert!(stdout_of(&out).ends_with("✓ skills synced (no tools configured)\n"), "{}", stdout_of(&out));
    assert_eq!(door.verb_calls(), ["GET /config", "PUT /config"]);
}
