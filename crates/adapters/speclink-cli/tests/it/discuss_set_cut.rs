//! `speclink discuss set-cut` in a local project (spec discussion-docs「以 set-cut
//! 動詞改寫結論一刀的變更名稱」): the scenarios, end to end through the binary.

use std::path::PathBuf;
use std::process::{Command, Output};

struct TempProject {
    dir: PathBuf,
}

/// Discussion talk-a: spun out to `promoted_to`, its conclusion's cut 3 names
/// `name-a` (or the bold `cut3` gives).
fn talk(promoted_to: &str, cut3: &str) -> String {
    format!(
        "---\ntopic: talk\nslug: talk-a\nstatus: promoted\nhold: true\npromoted_to: {promoted_to}\ncreated: 2026-01-02\n---\n\n\
         # Discussion: talk\n\n## Context\n\nFixture.\n\n## Rounds\n\n### Round 1 — assumptions (2026-01-02)\n\n**Focus**: scope\n\n\
         ## Conclusion\n\n**Decision**: 分刀。\n\n- **cut 1 `add-a`**: 第一刀\n- **{cut3}**: 第三刀\n\n**Rationale**: 理由。\n"
    )
}

impl TempProject {
    fn new(tag: &str) -> TempProject {
        let dir = std::env::temp_dir().join(format!("speclink-cli-set-cut-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("speclink").join("changes")).unwrap();
        std::fs::create_dir_all(dir.join("speclink").join("discussions")).unwrap();
        TempProject { dir }
    }

    fn with_talk(tag: &str, promoted_to: &str) -> TempProject {
        let p = TempProject::new(tag);
        p.write("speclink/discussions/talk-a.md", &talk(promoted_to, "cut 3 `name-a`"));
        p
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    fn record(&self) -> String {
        self.read("speclink/discussions/talk-a.md")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_speclink"))
            .args(args)
            .current_dir(&self.dir)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env_remove("SPECLINK_LOCALE")
            .env_remove("SPECLINK_SPEC_LOCALE")
            .env_remove("SPECLINK_STORE_URL")
            .env_remove("SPECLINK_TOKEN")
            .output()
            .expect("run speclink binary")
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn ok(out: &Output) {
    assert!(out.status.success(), "stderr: {}", stderr_of(out));
}

fn json_of(out: &Output) -> serde_json::Value {
    serde_json::from_str(&stdout_of(out)).expect("valid json")
}

/// The `unpromotedCuts` entry of talk-a's cut 3 in `speclink plan --json`, if any.
fn plan_cut3(p: &TempProject) -> Option<serde_json::Value> {
    let out = p.run(&["plan", "--json"]);
    ok(&out);
    json_of(&out)["unpromotedCuts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["discussion"] == "talk-a" && c["cut"] == "cut 3")
        .cloned()
}

#[test]
fn a_split_cut_gets_the_names_it_was_spun_out_under() {
    // Scenario「拆開的一刀改成實際的名稱」。
    let p = TempProject::with_talk("split", "b, c, d");
    let before = p.record();
    assert!(plan_cut3(&p).is_some(), "cut 3 is listed as not spun out before");

    let out = p.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d"]);

    ok(&out);
    assert_eq!(stdout_of(&out), "✓ Set cut 3 of discussion talk-a: b, c, d\n  Was: name-a\n");
    assert_eq!(stderr_of(&out), "");
    assert_eq!(p.record(), before.replace("- **cut 3 `name-a`**: 第三刀", "- **cut 3 `b` `c` `d`**: 第三刀"));
    assert_eq!(plan_cut3(&p), None, "plan no longer lists talk-a's cut 3");
}

#[test]
fn a_list_declared_first_leaves_the_rest_to_create() {
    // Scenario「先宣告名單再逐一建立」。
    let p = TempProject::with_talk("declare", "b");

    let out = p.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d", "--json"]);

    ok(&out);
    assert_eq!(
        json_of(&out),
        serde_json::json!({
            "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c", "d"],
            "previousChanges": ["name-a"], "unpromoted": ["c", "d"], "changed": true,
        })
    );
    let cut3 = plan_cut3(&p).expect("plan lists talk-a's cut 3");
    assert_eq!(cut3["changes"], serde_json::json!(["b", "c", "d"]));
    assert_eq!(cut3["unpromoted"], serde_json::json!(["c", "d"]));
}

#[test]
fn changes_in_flight_are_not_flagged_for_re_ingest() {
    // Scenario「進行中的變更不被標成待重新反映」。
    let p = TempProject::with_talk("in-flight", "b, c");
    for change in ["b", "c"] {
        p.write(
            &format!("speclink/changes/{change}/.meta.yaml"),
            "schema: spec-driven\ncreated: 2026-01-02\nfrom_discussion: talk-a\n",
        );
        ok(&p.run(&["in-progress", "add", change]));
    }
    let metas: Vec<String> = ["b", "c"].iter().map(|c| p.read(&format!("speclink/changes/{c}/.meta.yaml"))).collect();
    let head = |text: &str| -> Vec<String> {
        text.lines().filter(|l| ["status:", "hold:", "promoted_to:"].iter().any(|k| l.starts_with(k))).map(str::to_string).collect()
    };
    let head_before = head(&p.record());

    ok(&p.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "c"]));

    for (change, before) in ["b", "c"].iter().zip(&metas) {
        assert_eq!(&p.read(&format!("speclink/changes/{change}/.meta.yaml")), before, "{change}'s metadata");
        let show = p.run(&["show", change, "--json"]);
        ok(&show);
        assert_eq!(json_of(&show)["restaleFrom"], serde_json::json!([]), "{change}");
    }
    assert_eq!(head(&p.record()), head_before, "status, hold and promoted_to stay");
}

#[test]
fn the_same_list_writes_nothing() {
    // Scenario「名單相同時不寫入」。
    let p = TempProject::new("same");
    p.write("speclink/discussions/talk-a.md", &talk("b", "cut 3 `b` `c` `d`"));
    let before = p.record();

    let out = p.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d"]);

    ok(&out);
    assert_eq!(stdout_of(&out), "✓ cut 3 of discussion talk-a already lists: b, c, d\n");
    assert_eq!(p.record(), before);
    let json = p.run(&["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d", "--json"]);
    ok(&json);
    assert_eq!(json_of(&json)["changed"], false);
}

#[test]
fn a_cut_that_is_not_there_is_refused_with_the_cuts_it_has() {
    // Scenario「找不到那一刀」。
    let p = TempProject::with_talk("missing", "b");
    let doc = p.record().replace("cut 3 `name-a`", "cut 2 `name-a`");
    p.write("speclink/discussions/talk-a.md", &doc);

    let out = p.run(&["discuss", "set-cut", "talk-a", "cut 9", "add-x"]);

    assert!(!out.status.success());
    assert_eq!(stdout_of(&out), "");
    let err = stderr_of(&out);
    assert!(err.contains("cut 9") && err.contains("cut 1, cut 2"), "{err}");
    assert_eq!(p.record(), doc);
}

#[test]
fn an_archived_discussion_and_a_bad_name_are_refused() {
    // Scenario「已封存的討論與不合格的名稱」。
    let p = TempProject::with_talk("refused", "b");
    p.write("speclink/discussions/archive/2026-01-02-old-talk.md", &talk("b", "cut 1 `x`").replace("talk-a", "old-talk"));
    let before = p.record();

    let archived = p.run(&["discuss", "set-cut", "old-talk", "cut 1", "add-x"]);
    let bad = p.run(&["discuss", "set-cut", "talk-a", "cut 1", "Add X"]);

    assert!(!archived.status.success() && !bad.status.success());
    assert!(stderr_of(&archived).contains("speclink discuss restore old-talk"), "{}", stderr_of(&archived));
    assert!(stderr_of(&bad).contains("Invalid change name 'Add X'"), "{}", stderr_of(&bad));
    assert_eq!(stdout_of(&archived) + &stdout_of(&bad), "");
    assert_eq!(p.record(), before);
    assert!(p.dir.join("speclink/discussions/archive/2026-01-02-old-talk.md").exists());
}

#[test]
fn no_change_name_is_a_usage_error() {
    let p = TempProject::with_talk("usage", "b");
    let out = p.run(&["discuss", "set-cut", "talk-a", "cut 3"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr_of(&out));
    assert_eq!(stdout_of(&out), "");
}

#[test]
fn the_output_does_not_follow_the_locale_or_carry_color() {
    let p = TempProject::with_talk("locale", "b");
    p.write("speclink/config.yaml", "schema: spec-driven\nlocale: ja\n");

    let out = p.run(&["discuss", "set-cut", "--no-color", "talk-a", "cut 3", "b"]);

    ok(&out);
    assert_eq!(stdout_of(&out), "✓ Set cut 3 of discussion talk-a: b\n  Was: name-a\n");
}
