//! The Agent tool definition (design D9): one tool named `speclink` whose input
//! is verb text, with a description that lists every verb that runs where the
//! tool's calls go. The list is walked from the same clap definition `parse`
//! uses, so a verb added there reaches the description too.

use crate::families::ToCommand;
use crate::inputs::{CommandTarget, VerbInputs};
use crate::parse::ParsedVerb;

/// One tool for a host's Agent framework: its name, the text the model reads,
/// and the JSON Schema of its input.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDefinition {
    pub name: &'static str,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Where the tool's calls go: what a model can open there is not the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// To a host, on the Server: there is no checkout.
    Host,
    /// To a checkout with the specs in it.
    Checkout,
    /// To a checkout whose specs are on a Server.
    RemoteCheckout,
}

/// The text before the verb list.
fn usage(place: Place) -> String {
    // A checkout works out what a stamp covers; a host has to be given it.
    let (content, path) = match place {
        Place::Host => (
            "an artifact, a discussion round, a stamp's scope",
            "A \"path\" in a result is the document's key in the store, not a file you can open. \
             To read a document, use \"artifact cat\", \"show\" or \"discuss show\".",
        ),
        Place::Checkout => (
            "an artifact, a discussion round",
            "The \"path\" of a document in a result is a file you can read. \
             Change the documents of a change or a discussion only with a verb, not in their files.",
        ),
        Place::RemoteCheckout => (
            "an artifact, a discussion round",
            "The \"path\" of a document in a result is its key in the store, not a file you can open: \
             read it with \"artifact cat\", \"show\" or \"discuss show\". \
             The files of the code that a result names, for example in a review finding, \
             and the \"contextFiles\" of \"instructions apply\" are files you can open.",
        ),
    };
    format!(
        r#"Run one speclink verb on this project's specs, changes and discussions.

`argv` is the verb text without the program name, one word per item: ["list", "--json"] or ["new", "change", "add-auth"].
A verb that writes content ({content}) reads it from `stdin`: when the verb has a --stdin flag, put --stdin in argv and the content in `stdin`.
Add --json to get a structured result instead of text.
Add --help to a verb to get what each argument does; the help text comes back as the "output" of the result.
{path}
"#
    )
}

/// The `speclink` tool of a host: argv and an optional stdin in, the verb list
/// in the description. Verbs that need a checkout are left out.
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

/// [`tool_description_for`] a host: the verbs with an engine command.
pub fn tool_description(exclude: &[String]) -> Result<String, String> {
    tool_description_for(Place::Host, &has_engine_command, exclude)
}

/// A host runs the verbs that convert to an engine command. When the conversion
/// fails, the argv is wrong, not the place.
fn has_engine_command(verb: &ParsedVerb) -> bool {
    !matches!(verb.to_command(VerbInputs::default()), Ok(CommandTarget::LocalOnly { .. }))
}

/// Whether a verb with its flags runs where the tool's calls go; `false` leaves
/// the verb or the flag out of the description.
type Runs<'a> = &'a dyn Fn(&ParsedVerb) -> bool;

/// The tool's description for `place`, with the verbs and the flags that
/// `runs` there, and without the verbs `exclude` names. Each item is a
/// verb's words with one space between them (`review`, `discuss archive`) and
/// leaves out every listed verb whose words start with its words: `review`
/// leaves out `review show`, while `archive` keeps `discuss archive`. The
/// error names each item that leaves out no listed verb.
pub fn tool_description_for(place: Place, runs: Runs, exclude: &[String]) -> Result<String, String> {
    let excluded: Vec<Vec<String>> = exclude.iter().map(|item| item.split(' ').map(str::to_string).collect()).collect();
    let mut matched = vec![false; exclude.len()];
    let mut tree = crate::parse::verb_tree();
    tree.build();
    let mut lines = Vec::new();
    for_each_leaf(&mut tree, &mut Vec::new(), &mut |words, leaf| {
        let Some(line) = verb_line(place, runs, words, leaf) else { return };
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
        let not_there = if place == Place::Host { "needs a checkout" } else { "does not run here" };
        return Err(format!(
            "exclude: {} matches no verb of the list (a verb that {not_there} is not in it)",
            unmatched.join(", ")
        ));
    }
    Ok(format!("{}\nVerbs:\n{}", usage(place), lines.join("\n")))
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

/// The description line of a leaf verb that runs in `place`: its usage, with
/// its optional flags in place of `[OPTIONS]`, and its one-line help. `None`
/// for a leaf that does not run there.
fn verb_line(place: Place, runs: Runs, words: &[String], leaf: &mut clap::Command) -> Option<String> {
    let minimal = minimal_argv_of(runs, words, leaf)?;
    let usage = leaf.render_usage().to_string();
    let usage = usage.trim().trim_start_matches("Usage:").trim().trim_start_matches("speclink ");
    let flags = optional_flags(runs, &minimal, leaf);
    let mut usage = if flags.is_empty() {
        usage.replacen(" [OPTIONS]", "", 1)
    } else {
        usage.replacen("[OPTIONS]", &flags.join(" "), 1)
    };
    // `[CHANGE]...` where two changes at once are refused is `[CHANGE]`.
    if let Some(one) = usage.strip_suffix("...") {
        let two = [&minimal[..], &["demo".to_string(), "demo".to_string()]].concat();
        if outcome(runs, &two) == Outcome::Refused {
            usage = one.to_string();
        }
    }
    // The stamps' `--stdin` is hidden from the CLI's help, which refuses it; a
    // host takes the scope JSON through it, so the model sees it.
    let hidden_stdin = leaf.get_arguments().any(|a| a.get_long() == Some("stdin") && a.is_hide_set());
    let stdin_suffix = if place == Place::Host && hidden_stdin { " --stdin" } else { "" };
    let about = leaf.get_about().map(|a| a.to_string()).unwrap_or_default();
    Some(format!("- {usage}{stdin_suffix}: {about}"))
}

/// The flags `[OPTIONS]` stands for in the leaf's usage (design D1), by
/// display order: `[--json]`, or `[--sort <SORT>]` for one that takes a
/// value. Left out: `--no-color` and `--help`, which every verb has; a
/// hidden flag; a required one or one of a required group, which the usage
/// already writes; and one that, added to `minimal`, is refused (design D2).
fn optional_flags(runs: Runs, minimal: &[String], leaf: &clap::Command) -> Vec<String> {
    let in_required_group = |arg: &clap::Arg| required_groups(leaf).any(|g| g.get_args().any(|id| id == arg.get_id()));
    let mut args: Vec<&clap::Arg> = leaf
        .get_arguments()
        .filter(|a| is_optional_flag(a) && !in_required_group(a))
        .filter(|a| !matches!(a.get_long(), Some("no-color" | "help")))
        .filter(|a| {
            let mut argv = minimal.to_vec();
            push_placeholder(&mut argv, a);
            outcome(runs, &argv) != Outcome::Refused
        })
        .collect();
    // The order of the verb's `--help` while every flag has a display order of
    // its own, which is the case today. Two flags of one display order keep
    // the order they are defined in here (the sort is stable); `--help` sorts
    // them by name, and the test that compares each line with it then fails.
    args.sort_by_key(|a| a.get_display_order());
    args.into_iter()
        .map(|a| {
            let long = a.get_long().expect("filtered on a long name");
            let values: Vec<String> = if a.get_action().takes_values() {
                a.get_value_names().unwrap_or_default().iter().map(|v| format!(" <{v}>")).collect()
            } else {
                Vec::new()
            };
            format!("[--{long}{}]", values.concat())
        })
        .collect()
}

/// The shortest argv of this leaf that runs, or `None` when none does: the
/// verb words plus a placeholder for each required argument, then the same
/// with one optional flag (some verbs convert only with one: content from
/// `--stdin`, or `change landed`'s `--commit` when the caller gives no HEAD).
fn minimal_argv_of(runs: Runs, words: &[String], leaf: &clap::Command) -> Option<Vec<String>> {
    let mut argv = words.to_vec();
    for arg in leaf.get_arguments().filter(|a| a.is_required_set()) {
        push_placeholder(&mut argv, arg);
    }
    // A required group (`--before` or `--after`) asks for one of its
    // arguments: the first one stands for the group.
    for group in required_groups(leaf) {
        let first = group.get_args().next();
        if let Some(arg) = first.and_then(|id| leaf.get_arguments().find(|a| a.get_id() == id)) {
            push_placeholder(&mut argv, arg);
        }
    }
    if outcome(runs, &argv) == Outcome::Runs {
        return Some(argv);
    }
    leaf.get_arguments().filter(|a| is_optional_flag(a)).find_map(|arg| {
        let mut with_flag = argv.clone();
        push_placeholder(&mut with_flag, arg);
        (outcome(runs, &with_flag) == Outcome::Runs).then_some(with_flag)
    })
}

/// A flag the caller may leave out and the help shows: it has a long name,
/// is not required and is not hidden.
fn is_optional_flag(arg: &clap::Arg) -> bool {
    !arg.is_required_set() && !arg.is_hide_set() && arg.get_long().is_some()
}

/// The groups of `leaf` that ask for one of their arguments.
fn required_groups(leaf: &clap::Command) -> impl Iterator<Item = &clap::ArgGroup> {
    leaf.get_groups().filter(|g| g.is_required_set())
}

/// Push `arg` onto `argv` with a placeholder for its value: the first
/// possible value, else `demo` (a valid kebab-case name, so the conversion's
/// name checks accept it), or `demo=demo` for a `<key>=<value>` argument.
fn push_placeholder(argv: &mut Vec<String>, arg: &clap::Arg) {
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
}

fn takes_a_pair(arg: &clap::Arg) -> bool {
    arg.get_value_names().is_some_and(|names| names.iter().any(|name| name.contains('=')))
}

/// What becomes of an argv with no stdin and no checkout facts.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// It is a verb that runs there.
    Runs,
    /// It is a verb that does not run there.
    Refused,
    /// A parse or a conversion error.
    Fails,
}

fn outcome(runs: Runs, argv: &[String]) -> Outcome {
    match crate::parse::parse(argv) {
        Ok(verb) if !runs(&verb) => Outcome::Refused,
        Ok(verb) if verb.to_command(VerbInputs::default()).is_ok() => Outcome::Runs,
        _ => Outcome::Fails,
    }
}

/// `look` on the leaf `verb` (`discuss add-round`) of the built verb tree.
#[cfg(test)]
fn with_leaf<T>(verb: &str, look: impl FnOnce(&mut clap::Command) -> T) -> T {
    let mut tree = crate::parse::verb_tree();
    tree.build();
    let mut leaf = &mut tree;
    for word in verb.split(' ') {
        leaf = leaf.find_subcommand_mut(word).unwrap_or_else(|| panic!("no verb '{verb}'"));
    }
    look(leaf)
}

/// [`minimal_argv_of`] for the leaf named by `verb` (`discuss add-round`).
#[cfg(test)]
fn minimal_argv(verb: &str) -> Option<Vec<String>> {
    let words: Vec<String> = verb.split(' ').map(str::to_string).collect();
    with_leaf(verb, |leaf| minimal_argv_of(&has_engine_command, &words, leaf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::test_support::local_only_of;
    use crate::SpecVerb;
    use std::collections::BTreeSet;

    /// The leaf verbs that need a checkout: speclink-checkout runs them, a host cannot.
    const NEEDS_CHECKOUT: &[&str] = &["drift", "review prepare", "review scope", "review carry", "verify scope"];

    /// Every leaf verb of the clap tree, as its words (`discuss add-round`).
    fn leaves() -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for_each_leaf(&mut crate::parse::verb_tree(), &mut Vec::new(), &mut |words, _| {
            out.insert(words.join(" "));
        });
        out
    }

    /// The verb words and the usage of each line of `description`'s verb list,
    /// in order: the words are the ones before the first `[`, `<` or `-`.
    fn usages_of(description: &str) -> Vec<(String, String)> {
        let (_, list) = description.split_once("\nVerbs:\n").expect("the description has a verb list");
        list.lines()
            .filter_map(|line| line.strip_prefix("- "))
            .map(|line| {
                let usage = line.split(": ").next().unwrap();
                let words = usage
                    .split_whitespace()
                    .take_while(|w| !w.starts_with('[') && !w.starts_with('<') && !w.starts_with('-'))
                    .collect::<Vec<_>>()
                    .join(" ");
                (words, usage.to_string())
            })
            .collect()
    }

    /// The verb words of each line of `description`'s verb list, in order.
    fn verbs_of(description: &str) -> Vec<String> {
        usages_of(description).into_iter().map(|(words, _)| words).collect()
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
    fn the_usage_says_the_help_text_is_the_output_of_the_result() {
        // spec node-sdk「說明指出 --help 的結果在 output」；句子是設計 D4 的原文。
        let description = tool_definition().description;
        let (intro, _) = description.split_once("\nVerbs:\n").expect("the description has a verb list");
        assert!(
            intro.contains(
                "Add --help to a verb to get what each argument does; \
                 the help text comes back as the \"output\" of the result."
            ),
            "{intro}"
        );
        assert!(!intro.contains("comes back as the error message"), "{intro}");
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
        // spec node-sdk「蓋章的 --stdin 照舊顯示」：旗標列在方括號裡，--stdin 照舊在行尾。
        for verb in ["review stamp", "verify stamp"] {
            let usage = usage_of(verb);
            assert!(usage.contains("[--accept]") && usage.contains("[--agent <AGENT>]"), "{usage}");
            assert!(usage.ends_with(" --stdin"), "{usage}");
        }
    }

    // spec node-sdk「Agent 工具說明列出每個動詞的旗標」.

    /// The usage of `verb`'s line in the tool definition's verb list.
    fn usage_of(verb: &str) -> String {
        let usages = usages_of(&tool_definition().description);
        usages.into_iter().find(|(words, _)| words == verb).unwrap_or_else(|| panic!("a line for {verb}")).1
    }

    /// The flags in a usage's square brackets as written there: `--sort <SORT>`
    /// for `[--sort <SORT>]`. A positional (`[ITEM]`) is none of them.
    fn bracketed_flags(usage: &str) -> Vec<String> {
        usage
            .split('[')
            .skip(1)
            .filter_map(|rest| rest.split(']').next())
            .filter(|inner| inner.starts_with("--"))
            .map(str::to_string)
            .collect()
    }

    /// The flags the Options section of `verb`'s `--help` lists, in its order:
    /// each as its long name and value names (`--sort <SORT>`), no short name.
    fn options_of_help(verb: &str) -> Vec<String> {
        let help = with_leaf(verb, |leaf| leaf.render_help().to_string());
        let (_, options) = help.split_once("\nOptions:\n").unwrap_or_else(|| panic!("{verb}: {help}"));
        options
            .lines()
            .take_while(|line| !line.trim().is_empty())
            // A flag's own line, not a wrapped description.
            .filter(|line| line.trim_start().starts_with('-') && line.len() - line.trim_start().len() <= 6)
            .map(|line| {
                let entry = line.trim_start();
                let entry =
                    entry.split_once(", ").filter(|(short, _)| !short.starts_with("--")).map_or(entry, |(_, long)| long);
                entry.split("  ").next().unwrap().trim_end().replace("...", "")
            })
            .collect()
    }

    /// The long flags `verb`'s CLI usage line writes outside `[OPTIONS]`: a
    /// required one (`--on <OTHER>...`) or one of a required group.
    fn flags_in_usage(verb: &str) -> BTreeSet<String> {
        let usage = with_leaf(verb, |leaf| leaf.render_usage().to_string());
        usage
            .split(|c: char| c.is_whitespace() || c == '<' || c == '|')
            .filter(|word| word.starts_with("--"))
            .map(|word| word.trim_end_matches('>').to_string())
            .collect()
    }

    /// Whether `verb`'s shortest argv plus `flag` (`--sort <SORT>`, with the
    /// placeholder the description uses for its value) is a verb that a host
    /// refuses.
    fn refused_by_a_host(verb: &str, flag: &str) -> bool {
        let long = flag.split(' ').next().unwrap().trim_start_matches("--");
        let mut argv = minimal_argv(verb).unwrap_or_else(|| panic!("'{verb}' has no minimal argv"));
        with_leaf(verb, |leaf| {
            let arg = leaf.get_arguments().find(|a| a.get_long() == Some(long));
            push_placeholder(&mut argv, arg.unwrap_or_else(|| panic!("'{verb}' has no --{long}")));
        });
        outcome(&has_engine_command, &argv) == Outcome::Refused
    }

    #[test]
    fn four_verb_lines_list_their_flags() {
        let description = tool_definition().description;
        for line in [
            "- list [--specs] [--changes] [--sort <SORT>] [--json] [--detail] [--archived]: List changes or specs",
            "- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content",
            "- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [ARTIFACT]: Get instructions for an artifact",
            "- in-progress add <NAME>: Mark a change as in-progress",
        ] {
            assert!(description.lines().any(|l| l == line), "{line}\n{description}");
        }
    }

    #[test]
    fn no_line_writes_options_no_color_or_help() {
        for description in [tool_definition().description, excluding(&["review", "verify"]).unwrap()] {
            let (_, list) = description.split_once("\nVerbs:\n").unwrap();
            for line in list.lines() {
                for word in ["[OPTIONS]", "--no-color", "--help"] {
                    assert!(!line.contains(word), "{word}: {line}");
                }
            }
        }
    }

    #[test]
    fn each_line_lists_the_flags_its_help_lists_in_the_same_order() {
        for (verb, usage) in usages_of(&tool_definition().description) {
            let in_usage = flags_in_usage(&verb);
            let expected: Vec<String> = options_of_help(&verb)
                .into_iter()
                .filter(|flag| {
                    let long = flag.split(' ').next().unwrap();
                    !["--no-color", "--help"].contains(&long) && !in_usage.contains(long) && !refused_by_a_host(&verb, flag)
                })
                .collect();
            assert_eq!(bracketed_flags(&usage), expected, "{verb}: {usage}");
        }
    }

    #[test]
    fn instructions_leaves_out_skill_and_list_keeps_detail() {
        // With --skill, instructions has no engine command, so a host cannot run it;
        // --detail alone is a usage error (it needs --json), not that.
        assert!(!usage_of("instructions").contains("--skill"), "{}", usage_of("instructions"));
        assert!(usage_of("list").contains("[--detail]"), "{}", usage_of("list"));
    }

    #[test]
    fn a_required_flag_or_group_is_not_listed_again() {
        assert_eq!(usage_of("change rank"), "change rank [--force] [--json] <--before <OTHER>|--after <OTHER>> <NAME>");
        assert!(!bracketed_flags(&usage_of("change depends")).iter().any(|f| f.starts_with("--on")));
        assert!(!bracketed_flags(&usage_of("language replace")).iter().any(|f| f.starts_with("--stdin")));
    }

    #[test]
    fn writing_a_line_leaves_the_usage_of_the_verb_tree_as_it_was() {
        // The flags go into the line's text, not into the verb tree: the leaf
        // the line was written from still renders `[OPTIONS]`. The CLI has a
        // command tree of its own; dispatch-contract.spec.ts checks its usage
        // line on the CLI's stdout.
        with_leaf("list", |leaf| {
            let line = verb_line(Place::Host, &has_engine_command, &["list".to_string()], leaf).expect("list has a line");
            assert!(line.starts_with("- list [--specs] "), "{line}");
            let usage = leaf.render_usage().to_string();
            assert!(usage.contains("[OPTIONS]"), "{usage}");
        });
    }

    #[test]
    fn the_verbs_that_need_a_checkout_are_local_only() {
        for (verb, argv) in [
            ("drift", &["drift", "demo"][..]),
            ("review prepare", &["review", "prepare", "demo"][..]),
            ("review scope", &["review", "scope", "demo"][..]),
            ("review carry", &["review", "carry", "demo", "--base", "M", "--stamped", "S"][..]),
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
        assert_eq!(description.split_once("\nVerbs:\n").unwrap().0, usage(Place::Host));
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

    // spec node-sdk「createEngine 提供自己的 Agent 工具定義」. What runs there is
    // speclink-checkout's answer (its tests use it); these two stand in for it.

    fn runs_locally(verb: &ParsedVerb) -> bool {
        !matches!(verb.spec(), SpecVerb::Claim(_))
    }

    fn runs_on_a_server(verb: &ParsedVerb) -> bool {
        !matches!(verb.spec(), SpecVerb::Archive(a) if a.is_bulk())
            && !matches!(verb.spec(), SpecVerb::Instructions(a) if a.schema.is_some())
    }

    fn in_a_checkout(place: Place, exclude: &[&str]) -> Result<String, String> {
        let runs = if place == Place::Checkout { runs_locally } else { runs_on_a_server };
        tool_description_for(place, &runs, &exclude.iter().map(|v| v.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn a_checkout_lists_the_verbs_that_run_there() {
        let mut local = leaves();
        local.remove("claim");
        for (place, expected) in [(Place::Checkout, local), (Place::RemoteCheckout, leaves())] {
            let listed: BTreeSet<String> = verbs_of(&in_a_checkout(place, &[]).unwrap()).into_iter().collect();
            assert_eq!(listed, expected, "{place:?}");
        }
    }

    #[test]
    fn a_checkout_leaves_out_what_is_refused_there() {
        let (local, remote) = (in_a_checkout(Place::Checkout, &[]).unwrap(), in_a_checkout(Place::RemoteCheckout, &[]).unwrap());
        for line in [
            "- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [--skill <SKILL>] [ARTIFACT]: Get instructions for an artifact",
            "- archive [--all] [--yes] [--skip-specs] [--no-validate] [--mark-tasks-complete] [--carry-review] [--carry-verify] [CHANGE]...: Archive a completed change",
        ] {
            assert!(local.lines().any(|l| l == line), "{line}\n{local}");
        }
        for line in [
            "- instructions [--change <CHANGE>] [--json] [--skill <SKILL>] [ARTIFACT]: Get instructions for an artifact",
            // Several changes are refused there, as `--all` is.
            "- archive [--yes] [--skip-specs] [--no-validate] [--mark-tasks-complete] [--carry-review] [--carry-verify] [CHANGE]: Archive a completed change",
        ] {
            assert!(remote.lines().any(|l| l == line), "{line}\n{remote}");
        }
        // It works out the fingerprints itself.
        for description in [&local, &remote] {
            for line in description.lines().filter(|l| l.contains(" stamp ")) {
                assert!(!line.contains("--stdin"), "{line}");
            }
        }
    }

    /// The three places share one template: a word changed for an engine must
    /// not change what a host's Agent reads.
    #[test]
    fn the_usage_text_of_a_host_is_these_words() {
        let words = r#"Run one speclink verb on this project's specs, changes and discussions.

`argv` is the verb text without the program name, one word per item: ["list", "--json"] or ["new", "change", "add-auth"].
A verb that writes content (an artifact, a discussion round, a stamp's scope) reads it from `stdin`: when the verb has a --stdin flag, put --stdin in argv and the content in `stdin`.
Add --json to get a structured result instead of text.
Add --help to a verb to get what each argument does; the help text comes back as the "output" of the result.
A "path" in a result is the document's key in the store, not a file you can open. To read a document, use "artifact cat", "show" or "discuss show".
"#;
        assert_eq!(tool_definition().description.split_once("\nVerbs:\n").unwrap().0, words);
    }

    #[test]
    fn a_checkout_changes_two_sentences_of_the_usage_text() {
        let host: Vec<String> = usage(Place::Host).lines().map(str::to_string).collect();
        for (place, path_is) in [
            // The `baseline` skill writes canonical specs into their files: no verb does.
            (Place::Checkout, &["is a file you can read", "documents of a change or a discussion only with a verb"][..]),
            // The "path" of a review finding is a file of the code there too.
            (Place::RemoteCheckout, &["is its key in the store", "review finding", "\"contextFiles\""]),
        ] {
            let description = in_a_checkout(place, &[]).unwrap();
            let lines: Vec<&str> = description.split_once("\nVerbs:\n").unwrap().0.lines().collect();
            assert_eq!(lines.len(), host.len(), "{place:?}");
            let differ: Vec<&str> = lines.iter().zip(&host).filter(|(a, b)| *a != b).map(|(a, _)| *a).collect();
            let [stdin, path] = differ[..] else { panic!("{place:?}: {differ:?}") };
            assert!(stdin.contains("--stdin") && !stdin.contains("stamp"), "{stdin}");
            assert!(path.starts_with("The \"path\" of a document in a result is "), "{path}");
            for words in path_is {
                assert!(path.contains(words), "{words}: {path}");
            }
        }
    }

    #[test]
    fn an_exclusion_is_matched_against_the_list_of_the_place() {
        let without = in_a_checkout(Place::Checkout, &["drift", "archive"]).unwrap();
        let expected: Vec<String> = verbs_of(&in_a_checkout(Place::Checkout, &[]).unwrap())
            .into_iter()
            .filter(|verb| verb != "drift" && verb != "archive")
            .collect();
        assert_eq!(verbs_of(&without), expected);
        for verb in ["drfit", "claim"] {
            let error = in_a_checkout(Place::Checkout, &[verb]).unwrap_err();
            assert!(error.contains(&format!("'{verb}'")) && !error.contains("needs a checkout"), "{error}");
        }
    }

    #[test]
    fn excluding_every_verb_leaves_the_usage_only() {
        let tops: BTreeSet<String> = listed().iter().map(|v| v.split(' ').next().unwrap().to_string()).collect();
        let tops: Vec<&str> = tops.iter().map(String::as_str).collect();
        assert_eq!(excluding(&tops), Ok(format!("{}\nVerbs:\n", usage(Place::Host))));
    }
}
