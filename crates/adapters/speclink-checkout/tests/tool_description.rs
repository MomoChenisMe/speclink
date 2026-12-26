//! The tool description of an engine lists what [`speclink_checkout::run`]
//! runs (spec node-sdk「createEngine 提供自己的 Agent 工具定義」).

use std::collections::BTreeSet;

use speclink_checkout::{never_runs, tool_description};

/// The lines of the verb list, each without its help text.
fn usages(description: &str) -> Vec<String> {
    let (_, list) = description.split_once("\nVerbs:\n").expect("a verb list");
    list.lines().map(|line| line.trim_start_matches("- ").split(": ").next().unwrap().to_string()).collect()
}

fn listed(description: &str) -> BTreeSet<String> {
    let is_word = |word: &&str| !word.starts_with(['[', '<', '-']);
    usages(description).iter().map(|usage| usage.split(' ').take_while(is_word).collect::<Vec<_>>().join(" ")).collect()
}

fn line(description: &str, verb: &str) -> String {
    let found = usages(description).into_iter().find(|usage| usage.starts_with(&format!("{verb} ")));
    found.unwrap_or_else(|| panic!("no line for {verb}\n{description}"))
}

#[test]
fn the_list_is_the_hosts_and_the_verbs_that_need_a_checkout() {
    let mut all = listed(&speclink_verbs::tool::tool_definition().description);
    for verb in ["drift", "review prepare", "review carry", "review scope", "verify scope"] {
        assert!(all.insert(verb.to_string()), "a host does not have {verb}");
    }
    assert_eq!(listed(&tool_description(true, &[]).unwrap()), all);
    assert!(all.remove("claim"));
    assert_eq!(listed(&tool_description(false, &[]).unwrap()), all);
}

#[test]
fn a_flag_that_is_refused_on_a_server_is_listed_for_a_local_folder_only() {
    let (local, remote) = (tool_description(false, &[]).unwrap(), tool_description(true, &[]).unwrap());
    for (verb, flag) in
        [("archive", "[--all]"), ("archive", "[CHANGE]..."), ("status", "[--schema <SCHEMA>]"), ("instructions", "[--schema <SCHEMA>]")]
    {
        assert!(line(&local, verb).contains(flag), "{verb} {flag}");
        assert!(!line(&remote, verb).contains(flag), "{verb} {flag}");
    }
    // A Server may be too old for this one: the description cannot know.
    assert!(line(&remote, "archive").contains("[--skip-specs]"));
    // Every other flag is the same in both.
    let flags = |description: &str| -> BTreeSet<String> {
        usages(description).iter().flat_map(|usage| usage.split('[').skip(1).map(|f| format!("{} {f}", usage.split(' ').next().unwrap())).collect::<Vec<_>>()).collect()
    };
    let only_local: Vec<String> = flags(&local).difference(&flags(&remote)).cloned().collect();
    assert_eq!(only_local.len(), 4, "{only_local:?}");
}

#[test]
fn a_verb_that_never_runs_says_why() {
    let text = |argv: &[&str], remote| never_runs(&speclink_verbs::parse(argv).unwrap(), remote).map(str::to_string);
    assert!(text(&["claim", "demo"], false).unwrap().contains("remote store"));
    assert_eq!(text(&["claim", "demo"], true), None);
    assert!(text(&["archive", "--all"], true).unwrap().contains("bulk archive"));
    assert_eq!(text(&["archive", "--all"], false), None);
}
