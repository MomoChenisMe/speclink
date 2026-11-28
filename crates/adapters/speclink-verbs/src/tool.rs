//! The Agent tool definition (design D9): one tool named `speclink` whose input
//! is verb text, with a description that lists every verb an engine command
//! stands for. The list is walked from the same clap definition `parse` uses,
//! so a verb added there reaches the description too.

use crate::families::ToCommand;
use crate::inputs::{CommandTarget, VerbInputs};

/// One tool for a host's Agent framework: its name, the text the model reads,
/// and the JSON Schema of its input.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDefinition {
    pub name: &'static str,
    pub description: String,
    pub input_schema: serde_json::Value,
}

const USAGE: &str = "Run one speclink verb on this project's specs, changes and discussions.

`argv` is the verb text without the program name, one word per item: [\"list\", \"--json\"] or [\"new\", \"change\", \"add-auth\"].
A verb that writes content (an artifact, a discussion round, a stamp's scope) reads it from `stdin`: when the verb has a --stdin flag, put --stdin in argv and the content in `stdin`.
Add --json to get a structured result instead of text.
Add --help to a verb to get its arguments; the help text comes back as the error message.
A \"path\" in a result is the document's key in the store, not a file you can open. To read a document, use \"artifact cat\", \"show\" or \"discuss show\".
";

/// The `speclink` tool: argv and an optional stdin in, the verb list in the
/// description. Verbs that need a checkout are left out.
pub fn tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "speclink",
        description: tool_description(&[]).expect("excluding no verb matches nothing to refuse"),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "argv": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "The verb text without the program name, one word per item."
                },
                "stdin": {
                    "type": "string",
                    "description": "The content a verb reads with --stdin."
                }
            },
            "required": ["argv"],
            "additionalProperties": false
        }),
    }
}

/// The tool's description without the verbs `exclude` names. Each item is a
/// verb's words with one space between them (`review`, `discuss archive`) and
/// leaves out every listed verb whose words start with its words: `review`
/// leaves out `review show`, while `archive` keeps `discuss archive`. The
/// error names each item that leaves out no listed verb.
pub fn tool_description(exclude: &[String]) -> Result<String, String> {
    let excluded: Vec<Vec<String>> = exclude.iter().map(|item| item.split(' ').map(str::to_string).collect()).collect();
    let mut matched = vec![false; exclude.len()];
    let mut tree = crate::parse::verb_tree();
    tree.build();
    let mut lines = Vec::new();
    for_each_leaf(&mut tree, &mut Vec::new(), &mut |words, leaf| {
        let Some(line) = verb_line(words, leaf) else { return };
        let mut kept = true;
        for (item, hit) in excluded.iter().zip(matched.iter_mut()) {
            if words.starts_with(item) {
                *hit = true;
                kept = false;
            }
        }
        if kept {
            lines.push(line);
        }
    });
    let unmatched: Vec<String> =
        exclude.iter().zip(&matched).filter(|(_, hit)| !**hit).map(|(item, _)| format!("'{item}'")).collect();
    if !unmatched.is_empty() {
        return Err(format!(
            "exclude: {} matches no verb of the list (a verb that needs a checkout is not in it)",
            unmatched.join(", ")
        ));
    }
    Ok(format!("{USAGE}\nVerbs:\n{}", lines.join("\n")))
}

/// Call `visit` with each leaf verb under `cmd` and its words
/// (`discuss add-round`), in the tree's order. clap's own `help` is no verb.
fn for_each_leaf(
    cmd: &mut clap::Command,
    words: &mut Vec<String>,
    visit: &mut dyn FnMut(&[String], &mut clap::Command),
) {
    if !cmd.get_subcommands().any(|s| s.get_name() != "help") {
        visit(words, cmd);
        return;
    }
    for sub in cmd.get_subcommands_mut().filter(|s| s.get_name() != "help") {
        words.push(sub.get_name().to_string());
        for_each_leaf(sub, words, visit);
        words.pop();
    }
}

/// The description line of a leaf verb that converts to an engine command:
/// its usage and its one-line help. `None` for a leaf with no engine command.
fn verb_line(words: &[String], leaf: &mut clap::Command) -> Option<String> {
    minimal_argv_of(words, leaf)?;
    let usage = leaf.render_usage().to_string();
    let usage = usage.trim().trim_start_matches("Usage:").trim().trim_start_matches("speclink ");
    // The stamps' `--stdin` is hidden from the CLI's help, which refuses it; a
    // host takes the scope JSON through it, so the model sees it.
    let hidden_stdin = leaf.get_arguments().any(|a| a.get_long() == Some("stdin") && a.is_hide_set());
    let flag = if hidden_stdin { " --stdin" } else { "" };
    let about = leaf.get_about().map(|a| a.to_string()).unwrap_or_default();
    Some(format!("- {usage}{flag}: {about}"))
}

/// The shortest argv that converts this leaf to an engine command, or `None`
/// when the leaf has none: the verb words plus a placeholder for each
/// required argument, then the same with one optional flag (some verbs
/// convert only with one: content from `--stdin`, or `change landed`'s
/// `--commit` when the caller gives no HEAD). The placeholder is a valid
/// kebab-case name, so the conversion's name checks (a tool name) accept it.
fn minimal_argv_of(words: &[String], leaf: &clap::Command) -> Option<Vec<String>> {
    let mut argv = words.to_vec();
    let push = |argv: &mut Vec<String>, arg: &clap::Arg| {
        let value = arg
            .get_possible_values()
            .first()
            .map(|v| v.get_name().to_string())
            // An argument that takes `<key>=<value>` converts only with a pair.
            .unwrap_or_else(|| if takes_a_pair(arg) { "demo=demo" } else { "demo" }.to_string());
        match arg.get_long() {
            None => argv.push(value),
            Some(long) => {
                argv.push(format!("--{long}"));
                if arg.get_action().takes_values() {
                    argv.push(value);
                }
            }
        }
    };
    for arg in leaf.get_arguments().filter(|a| a.is_required_set()) {
        push(&mut argv, arg);
    }
    // A required group (`--before` or `--after`) asks for one of its
    // arguments: the first one stands for the group.
    for group in leaf.get_groups().filter(|g| g.is_required_set()) {
        let first = group.get_args().next();
        if let Some(arg) = first.and_then(|id| leaf.get_arguments().find(|a| a.get_id() == id)) {
            push(&mut argv, arg);
        }
    }
    if converts(&argv) {
        return Some(argv);
    }
    leaf.get_arguments()
        .filter(|a| !a.is_required_set() && !a.is_hide_set() && a.get_long().is_some())
        .find_map(|arg| {
            let mut with_flag = argv.clone();
            push(&mut with_flag, arg);
            converts(&with_flag).then_some(with_flag)
        })
}

fn takes_a_pair(arg: &clap::Arg) -> bool {
    arg.get_value_names().is_some_and(|names| names.iter().any(|name| name.contains('=')))
}

fn converts(argv: &[String]) -> bool {
    match crate::parse::parse(argv) {
        Ok(parsed) => matches!(parsed.to_command(VerbInputs::default()), Ok(CommandTarget::Command(_))),
        Err(_) => false,
    }
}

/// [`minimal_argv_of`] for the leaf named by `verb` (`discuss add-round`).
#[cfg(test)]
fn minimal_argv(verb: &str) -> Option<Vec<String>> {
    let words: Vec<String> = verb.split(' ').map(str::to_string).collect();
    let mut tree = crate::parse::verb_tree();
    tree.build();
    let mut leaf = &tree;
    for word in &words {
        leaf = leaf.find_subcommand(word)?;
    }
    minimal_argv_of(&words, leaf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::test_support::local_only_of;
    use std::collections::BTreeSet;

    /// The leaf verbs that need a checkout: the CLI runs them, a host cannot.
    const NEEDS_CHECKOUT: &[&str] = &["drift", "review prepare", "review scope", "verify scope"];

    /// Every leaf verb of the clap tree, as its words (`discuss add-round`).
    fn leaves() -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for_each_leaf(&mut crate::parse::verb_tree(), &mut Vec::new(), &mut |words, _| {
            out.insert(words.join(" "));
        });
        out
    }

    /// The verb words of each line of `description`'s verb list, in order: the
    /// words before the first `[` or `<`.
    fn verbs_of(description: &str) -> Vec<String> {
        let (_, list) = description.split_once("\nVerbs:\n").expect("the description has a verb list");
        list.lines()
            .filter_map(|line| line.strip_prefix("- "))
            .map(|line| {
                let usage = line.split(':').next().unwrap();
                usage
                    .split_whitespace()
                    .take_while(|w| !w.starts_with('[') && !w.starts_with('<'))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    /// The verb words of each line of the tool definition's verb list.
    fn listed() -> BTreeSet<String> {
        verbs_of(&tool_definition().description).into_iter().collect()
    }

    fn excluding(verbs: &[&str]) -> Result<String, String> {
        tool_description(&verbs.iter().map(|v| v.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn the_tool_is_named_speclink() {
        assert_eq!(tool_definition().name, "speclink");
    }

    #[test]
    fn the_input_is_argv_and_an_optional_stdin_only() {
        let schema = tool_definition().input_schema;
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["required"], serde_json::json!(["argv"]));
        assert_eq!(schema["additionalProperties"], false);
        let properties = schema["properties"].as_object().unwrap();
        assert_eq!(properties.keys().collect::<Vec<_>>(), ["argv", "stdin"]);
        assert_eq!(properties["argv"]["type"], "array");
        assert_eq!(properties["argv"]["items"]["type"], "string");
        assert_eq!(properties["stdin"]["type"], "string");
    }

    #[test]
    fn the_description_tells_how_to_use_stdin_and_json() {
        let description = tool_definition().description;
        assert!(description.contains("--stdin"), "{description}");
        assert!(description.contains("--json"), "{description}");
        assert!(description.contains("without the program name"), "{description}");
    }

    #[test]
    fn the_description_says_a_path_is_a_key_in_the_store_and_names_the_read_verbs() {
        // spec node-sdk「Agent 工具的說明指出 path 是儲存的鍵」；句子是設計 D5 的原文，
        // 在動詞清單之前。
        let description = tool_definition().description;
        let (usage, _) = description.split_once("\nVerbs:\n").expect("the description has a verb list");
        assert!(
            usage.contains(
                "A \"path\" in a result is the document's key in the store, not a file you can open. \
                 To read a document, use \"artifact cat\", \"show\" or \"discuss show\"."
            ),
            "{usage}"
        );
        for piece in ["\"path\"", "not a file", "\"artifact cat\"", "\"show\"", "\"discuss show\""] {
            assert!(usage.contains(piece), "{piece}: {usage}");
        }
        // The three verbs it names are verbs of the list.
        for verb in ["artifact cat", "show", "discuss show"] {
            assert!(listed().contains(verb), "{verb}");
        }
    }

    #[test]
    fn the_listed_verbs_are_the_leaves_with_an_engine_command() {
        let (leaves, listed) = (leaves(), listed());
        let checkout: BTreeSet<String> = NEEDS_CHECKOUT.iter().map(|v| v.to_string()).collect();
        assert!(listed.is_disjoint(&checkout), "{:?}", listed.intersection(&checkout).collect::<Vec<_>>());
        let covered: BTreeSet<String> = listed.union(&checkout).cloned().collect();
        assert_eq!(covered, leaves, "every leaf verb is listed or needs a checkout");
    }

    #[test]
    fn every_listed_verb_converts_to_an_engine_command() {
        for verb in listed() {
            let argv = minimal_argv(&verb).unwrap_or_else(|| panic!("'{verb}' has no minimal argv"));
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            assert_eq!(local_only_of(&argv), None, "{argv:?}");
        }
    }

    #[test]
    fn evidence_show_is_a_listed_verb() {
        assert!(leaves().contains("evidence show"));
        assert!(listed().contains("evidence show"));
        let description = tool_definition().description;
        let line = description.lines().find(|l| l.starts_with("- evidence show ")).expect("a line for evidence show");
        assert!(line.contains("<CHANGE>"), "{line}");
        assert_eq!(minimal_argv("evidence show"), Some(vec!["evidence".into(), "show".into(), "demo".into()]));
    }

    #[test]
    fn the_claim_line_tells_the_model_how_to_release() {
        // 釋放是 `claim` 的旗標，不是另一個動詞：清單只有一行 claim，它要說得出 --release。
        assert!(listed().contains("claim"));
        let description = tool_definition().description;
        let lines: Vec<&str> = description.lines().filter(|l| l.starts_with("- claim ")).collect();
        assert_eq!(lines.len(), 1, "{description}");
        assert!(lines[0].contains("<NAME>") && lines[0].contains("--release"), "{}", lines[0]);
    }

    #[test]
    fn change_landed_is_listed_and_converts_with_its_commit_flag() {
        // A host has no checkout: without `--commit` the verb has no commit to
        // report, so the shortest argv that converts names one.
        assert!(listed().contains("change landed"));
        assert_eq!(
            minimal_argv("change landed"),
            Some(vec!["change".into(), "landed".into(), "demo".into(), "--commit".into(), "demo".into()])
        );
    }

    #[test]
    fn the_four_field_verbs_are_listed_with_a_pair_that_converts() {
        for verb in ["change field set", "change field unset", "discuss field set", "discuss field unset"] {
            assert!(leaves().contains(verb), "{verb}");
            assert!(listed().contains(verb), "{verb}");
        }
        // 「set」的位置參數是 <key>=<value>：佔位字要有等號才轉得成命令。
        assert_eq!(
            minimal_argv("change field set"),
            Some(vec!["change".into(), "field".into(), "set".into(), "demo".into(), "demo=demo".into()])
        );
        let description = tool_definition().description;
        let line = description.lines().find(|l| l.starts_with("- discuss field set ")).expect("a line for discuss field set");
        assert!(line.contains("<KEY=VALUE>"), "{line}");
    }

    #[test]
    fn language_replace_and_discuss_restore_are_listed() {
        // language-replace-and-discuss-restore D3：清單由同一份定義產生，自動帶出兩個新動詞。
        for verb in ["language replace", "discuss restore"] {
            assert!(leaves().contains(verb), "{verb}");
            assert!(listed().contains(verb), "{verb}");
        }
        let description = tool_definition().description;
        let line = |start: &str| {
            description.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("a line for {start}")).to_string()
        };
        // 內容放在 stdin，和其他帶 --stdin 的動詞相同。
        assert!(line("- language replace ").contains("--stdin"), "{}", line("- language replace "));
        assert!(line("- discuss restore ").contains("<SLUG>"), "{}", line("- discuss restore "));
        assert_eq!(
            minimal_argv("language replace"),
            Some(vec!["language".into(), "replace".into(), "--stdin".into()])
        );
    }

    #[test]
    fn discuss_set_cut_is_listed() {
        // discuss-set-cut D4：清單由同一份定義產生，自動帶出新動詞。
        assert!(leaves().contains("discuss set-cut"));
        assert!(listed().contains("discuss set-cut"));
        let description = tool_definition().description;
        let line = description.lines().find(|l| l.starts_with("- discuss set-cut ")).expect("a line for discuss set-cut");
        assert!(line.contains("<SLUG> <CUT> <CHANGE>..."), "{line}");
        assert_eq!(
            minimal_argv("discuss set-cut"),
            Some(vec!["discuss".into(), "set-cut".into(), "demo".into(), "demo".into(), "demo".into()])
        );
    }

    #[test]
    fn the_stamps_show_their_stdin_flag() {
        let description = tool_definition().description;
        let stamps: Vec<&str> = description.lines().filter(|l| l.contains(" stamp ")).collect();
        assert_eq!(stamps.len(), 2, "{description}");
        for line in stamps {
            assert!(line.contains("--stdin"), "{line}");
        }
    }

    #[test]
    fn the_verbs_that_need_a_checkout_are_local_only() {
        for (verb, argv) in [
            ("drift", &["drift", "demo"][..]),
            ("review prepare", &["review", "prepare", "demo"][..]),
            ("review scope", &["review", "scope", "demo"][..]),
            ("verify scope", &["verify", "scope", "demo"][..]),
        ] {
            assert_eq!(local_only_of(argv), Some(verb), "{argv:?}");
        }
    }

    // design「工具說明的動詞篩選」.
    #[test]
    fn excluding_nothing_gives_the_tool_definition_description() {
        assert_eq!(excluding(&[]), Ok(tool_definition().description));
    }

    #[test]
    fn excluding_archive_drops_the_top_level_archive_only() {
        let description = excluding(&["archive"]).unwrap();
        let verbs = verbs_of(&description);
        assert!(!verbs.iter().any(|v| v == "archive"), "{description}");
        assert!(verbs.iter().any(|v| v == "discuss archive"), "{description}");
        // Every other line, its order and the usage text stay as they are.
        let expected: Vec<String> = verbs_of(&tool_definition().description).into_iter().filter(|v| v != "archive").collect();
        assert_eq!(verbs, expected);
        assert_eq!(description.split_once("\nVerbs:\n").unwrap().0, USAGE);
    }

    #[test]
    fn excluding_review_drops_every_verb_under_it() {
        let description = excluding(&["review"]).unwrap();
        let verbs = verbs_of(&description);
        assert!(!verbs.iter().any(|v| v == "review" || v.starts_with("review ")), "{description}");
        let before = verbs_of(&tool_definition().description);
        for verb in ["review show", "review add-round", "review stamp", "review discard"] {
            assert!(before.iter().any(|v| v == verb), "{verb} is a listed verb");
        }
        assert!(verbs.iter().any(|v| v == "verify show"), "{description}");
    }

    #[test]
    fn excluding_a_two_word_verb_keeps_its_siblings_and_the_top_level_verb() {
        let description = excluding(&["discuss archive"]).unwrap();
        let verbs = verbs_of(&description);
        assert!(!verbs.iter().any(|v| v == "discuss archive"), "{description}");
        assert!(verbs.iter().any(|v| v == "discuss list"), "{description}");
        assert!(verbs.iter().any(|v| v == "archive"), "{description}");
        // Only that one line is gone.
        let full = tool_definition().description;
        let kept: Vec<&str> = full.lines().filter(|line| !line.starts_with("- discuss archive ")).collect();
        assert_eq!(description, kept.join("\n"));
    }

    #[test]
    fn an_exclusion_that_matches_no_listed_verb_is_an_error_naming_it() {
        // `archiv` is no verb; `drift` needs a checkout, so it is not in the list.
        for verb in ["archiv", "drift"] {
            let err = excluding(&["archive", verb]).unwrap_err();
            assert!(err.contains(&format!("'{verb}'")), "{err}");
            assert!(!err.contains("'archive'"), "{err}");
        }
    }

    #[test]
    fn excluding_every_verb_leaves_the_usage_only() {
        let tops: BTreeSet<String> = listed().iter().map(|v| v.split(' ').next().unwrap().to_string()).collect();
        let tops: Vec<&str> = tops.iter().map(String::as_str).collect();
        assert_eq!(excluding(&tops), Ok(format!("{USAGE}\nVerbs:\n")));
    }
}
