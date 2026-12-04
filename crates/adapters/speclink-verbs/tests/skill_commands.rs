//! Guard: every `speclink` command the lookup skill writes is one the engine
//! knows and a host can run (spec lookup-skill「技能中的指令受共用解析守門」).
//!
//! The commands go through the same parse and conversion `dispatch` uses, so
//! "a host can run it" and "this test passes" are one judgement. A renamed
//! verb or flag turns this test red until the skill text follows.

use speclink_verbs::{parse, CommandTarget, ToCommand, VerbInputs};

const SKILL: &str = "lookup";

/// Fewer commands than this means the extraction stopped matching the text,
/// and the test would pass on nothing.
const MIN_COMMANDS: usize = 6;

/// The only verbs a read-only skill may run (spec lookup-skill「唯讀且不依賴其他技能」).
const READ_VERBS: [&str; 5] = ["list", "show", "artifact cat", "discuss search", "discuss show"];

fn lookup_commands() -> Vec<String> {
    let body = speclink_core::skills::skill_body(SKILL)
        .unwrap_or_else(|| panic!("skill {SKILL}: not in the skill registry"));
    speclink_commands(body)
}

/// The `speclink …` texts of a skill body: inline code spans outside code
/// blocks, and code-block lines, that start with `speclink `. Deduplicated,
/// in order of first appearance.
fn speclink_commands(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut in_block = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            in_block = !in_block;
            continue;
        }
        let candidates: Vec<&str> = if in_block {
            vec![line.trim()]
        } else {
            // The odd segments between backticks are the inline code spans.
            line.split('`').skip(1).step_by(2).collect()
        };
        for text in candidates {
            if text.starts_with("speclink ") && !found.iter().any(|f| f == text) {
                found.push(text.to_string());
            }
        }
    }
    found
}

/// Each `<placeholder>` (with a `...` right after it) becomes the sample
/// value `x`: `specs/<capability>` → `specs/x`, `<keyword>...` → `x`.
fn with_sample_values(command: &str) -> String {
    let mut out = String::new();
    let mut rest = command;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let close = rest[open..].find('>').map_or(rest.len(), |i| open + i + 1);
        out.push('x');
        rest = rest[close..].strip_prefix("...").unwrap_or(&rest[close..]);
    }
    out.push_str(rest);
    out
}

/// Why a command is not one a host can run, or `None` when it is.
fn refusal(command: &str) -> Option<String> {
    let sample = with_sample_values(command);
    let argv: Vec<&str> = sample.split_whitespace().skip(1).collect();
    let verb = match parse(argv) {
        Ok(verb) => verb,
        Err(e) => return Some(e.message),
    };
    match verb.to_command(VerbInputs::default()) {
        Ok(CommandTarget::Command(_)) => None,
        Ok(CommandTarget::LocalOnly { verb, reason }) => {
            Some(format!("`{verb}` runs only in the CLI ({reason:?})"))
        }
        Err(e) => Some(e.to_string()),
    }
}

#[test]
fn every_command_in_the_lookup_skill_parses_to_an_engine_command() {
    let commands = lookup_commands();
    assert!(
        commands.len() >= MIN_COMMANDS,
        "skill {SKILL}: found {} speclink commands, expected at least {MIN_COMMANDS}: {commands:?}",
        commands.len()
    );
    let failures: Vec<String> = commands
        .iter()
        .filter_map(|c| refusal(c).map(|why| format!("skill {SKILL}: `{c}` — {why}")))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_lookup_skill_runs_read_verbs_only() {
    for command in lookup_commands() {
        let verb_line = &command["speclink ".len()..];
        assert!(
            READ_VERBS.iter().any(|verb| verb_line == *verb || verb_line.starts_with(&format!("{verb} "))),
            "skill {SKILL}: `{command}` is not a read verb"
        );
    }
}

#[test]
fn extraction_takes_inline_spans_and_block_lines_that_start_with_speclink() {
    let body = "Run `speclink list --json` then `speclink list --json` again.\n\
                The `speclink` CLI, `git status`.\n\
                ```bash\n\
                speclink show <capability> --item-type spec\n\
                git log\n\
                ```\n";
    assert_eq!(
        speclink_commands(body),
        ["speclink list --json", "speclink show <capability> --item-type spec"]
    );
}

#[test]
fn placeholders_become_sample_values() {
    assert_eq!(
        with_sample_values("speclink artifact cat specs/<capability> --change <name>"),
        "speclink artifact cat specs/x --change x"
    );
    assert_eq!(
        with_sample_values("speclink discuss search <keyword>... --json"),
        "speclink discuss search x --json"
    );
}

#[test]
fn a_command_the_engine_does_not_know_is_refused() {
    // spec scenarios「旗標改名後測試失敗」「技能寫了不存在的子指令」。
    let renamed = refusal("speclink list --canon --json").expect("an unknown flag is refused");
    assert!(renamed.contains("--canon"), "{renamed}");
    assert!(refusal("speclink list specs --json").is_some(), "an extra positional is refused");
    // A verb that only the CLI runs parses, and is refused for that reason.
    let cli_only = refusal("speclink review prepare x").expect("a CLI-only verb is refused");
    assert!(cli_only.contains("runs only in the CLI"), "{cli_only}");
    assert_eq!(refusal("speclink list --specs --json"), None);
}
