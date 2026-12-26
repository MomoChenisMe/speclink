//! Generated skills read and write spec documents through speclink verbs, never by a
//! file path in the spec folder — the same skill text then works when the spec folder
//! is not in the checkout (verb-contract spec「store 文件讀取動詞」).
//!
//! Three rule groups run over every registered skill, rendered for Claude and for a
//! custom tool's tool-call form:
//!
//! 1. Rendered for a checkout WITHOUT the spec folder (a remote project, a host that
//!    embeds the engine): no spec-folder path, no `.evidence.json`, no `.meta.yaml`.
//! 2. Rendered for a checkout WITH the spec folder: a passage that carries a spec-folder
//!    path is a git step or a path shown to the user — it holds no read or write word.
//!    A passage is the lines up to the next blank line, so a path cannot escape the rule
//!    by moving to the line after the word; the words are matched with their endings
//!    (`reads`, `editing`, `rewritten`).
//! 3. No rendering leaves a placeholder behind.
//!
//! The positive conditions sit beside them: which skills carry the shared write-back,
//! which read evidence, deltas and canonical specs through the verb, and how dormancy
//! is judged.
//!
//! This file also pins per-skill registry contracts (flags a generated skill
//! must carry) when a spec requires them — see the quality case below. The last group
//! pins the closing options of quality and the confirmation commit takes over from it:
//! quality names the steps of commit, commit names
//! quality's options, and what they show depends on where the specs are.

use crate::{assert_has, assert_lacks, out_of_order, render_skill, SPEC_DIR};
use regex::Regex;
use speclink_core::config::{CustomTool, Invocation};
use speclink_core::skills::{self, RenderTarget, SpecLocation, Tool};

/// Skills that change an artifact that already exists: each carries the shared
/// write-back section exactly once.
const WRITE_BACK_SKILLS: [&str; 8] =
    ["propose", "ingest", "archive", "commit", "apply", "apply-with-worktree", "review", "verify"];

/// Skills that need the files a change touched.
const EVIDENCE_SKILLS: [&str; 3] = ["commit", "apply-with-worktree", "improve"];

/// Skills that ask whether a change has delta specs, and read the canonical spec beside them.
const DELTA_SKILLS: [&str; 3] = ["archive", "commit", "verify"];

/// Skills that judge how long a change sat idle.
const DORMANCY_SKILLS: [&str; 3] = ["apply", "apply-with-worktree", "drift"];

/// The one sentence apply and drift share for that judgement.
const DORMANCY_RULE: &str = "A change is dormant when the `created` of its entry in `speclink list --json` is more than 5 days ago and its `modifiedAt` is more than 3 days ago. An entry with no `modifiedAt` is judged on `created` alone — say then that the last activity cannot be read. An entry with no `created` is not dormant.";

/// What a skill told the reader to do with a record archived too early, before
/// `discuss restore` existed: move the file by hand, or stop for the Server.
const MOVE_BACK_BY_HAND: [&str; 3] = ["Move the record file", "no verb moves it back", "has to be done on the Server"];

/// One rendered skill file.
struct Rendering {
    form: &'static str,
    skill: &'static str,
    location: SpecLocation,
    content: String,
}

impl std::fmt::Display for Rendering {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label())
    }
}

impl Rendering {
    fn label(&self) -> String {
        format!("{} speclink-{} ({:?})", self.form, self.skill, self.location)
    }

    fn exempt(&self) -> bool {
        crate::SPEC_FOLDER_WRITERS.iter().any(|(skill, _)| *skill == self.skill)
    }
}

fn tool_call_harness() -> CustomTool {
    CustomTool {
        name: "xyz-harness".to_string(),
        skills_dir: ".xyz/skills".to_string(),
        instructions_file: None,
        invocation: Invocation::ToolCall,
    }
}

/// Every registered skill as the two forms generate it; the neutral form has no
/// Claude-only skill.
fn renderings(location: SpecLocation) -> Vec<Rendering> {
    let harness = tool_call_harness();
    let mut out = Vec::new();
    for skill in skills::registry() {
        let forms = [
            ("claude", RenderTarget::Builtin(Tool::Claude), true),
            ("tool-call", RenderTarget::Custom(&harness), !skill.claude_only),
        ];
        for (form, target, generated) in forms {
            if generated {
                let content = skills::render_skill_file_for(target, &skill, SPEC_DIR, location);
                out.push(Rendering { form, skill: skill.name, location, content });
            }
        }
    }
    out
}

fn both_sides() -> Vec<Rendering> {
    SpecLocation::BOTH.into_iter().flat_map(renderings).collect()
}

fn numbered(index: usize, line: &str) -> String {
    format!("line {}: {}", index + 1, line.trim())
}

/// Rule 1: the lines that name a file in the spec folder.
fn spec_path_lines(content: &str) -> Vec<String> {
    content
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            line.contains("openspec/") || crate::SPEC_FOLDER_FILE_NAMES.iter().any(|name| line.contains(name))
        })
        .map(|(index, line)| numbered(index, line))
        .collect()
}

/// The passages of `lines`, as line ranges. A passage is a run of lines with no blank
/// line between them; one that ends with a colon also takes the run after it, so a
/// lead-in sentence stays with the list or code block it introduces.
fn passages(lines: &[&str]) -> Vec<std::ops::Range<usize>> {
    let mut found: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    while start < lines.len() {
        let end = start + lines[start..].iter().take_while(|line| !line.trim().is_empty()).count();
        if end > start {
            match found.last_mut() {
                Some(previous) if lines[previous.end - 1].trim_end().ends_with(':') => previous.end = end,
                _ => found.push(start..end),
            }
        }
        start = end + 1;
    }
    found
}

/// Rule 2: the passages that carry a spec-folder path together with a read or write
/// word, each reported at the line of its path with the word that was found. The words
/// are the verb-contract spec's list with their endings and prefixes (`reads`, `re-read`,
/// `rewritten`, `overwrite`), `write` itself, and `check whether` beside `check for`.
fn path_read_write_lines(content: &str) -> Vec<String> {
    let word = Regex::new(
        r"(?i)\b(?:re-?|over)?(?:read(?:s|ing)?|open(?:s|ed|ing)?|glob(?:s|bed|bing)?|grep(?:s|ped|ping)?|cats?|check(?:s|ed|ing)? (?:for|whether|that|if)|compar(?:e|es|ed|ing) (?:[^\s.;:]+ ){0,4}against|edit(?:s|ed|ing)?|writ(?:e|es|ing|ten)|wrote)\b",
    )
    .unwrap();
    let lines: Vec<&str> = content.lines().collect();
    let mut found = Vec::new();
    for range in passages(&lines) {
        if let Some(hit) = word.find(&lines[range.clone()].join("\n")) {
            found.extend(
                range
                    .filter(|index| lines[*index].contains("openspec/"))
                    .map(|index| format!("{} (the passage says `{}`)", numbered(index, lines[index]), hit.as_str())),
            );
        }
    }
    found
}

/// Rule 3.
fn leftover_placeholder_lines(content: &str) -> Vec<String> {
    content
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains("{{"))
        .map(|(index, line)| numbered(index, line))
        .collect()
}

/// One problem line per finding, each naming the rendering.
fn problems(rendering: &Rendering, what: &str, lines: Vec<String>) -> Vec<String> {
    lines.into_iter().map(|line| format!("{}: {what} — {line}", rendering.label())).collect()
}

/// Spec「品質關卡技能的生成與正典化」: quality is a registered canon skill, not a
/// hand-written local one. It orchestrates on the main thread (no fork), the unified
/// fix step edits files (Edit/Write stay allowed), and codex generates it too.
#[test]
fn quality_is_a_registered_canon_skill() {
    let registry = skills::registry();
    let quality = registry
        .iter()
        .find(|s| s.name == "quality")
        .expect("the registry must carry the quality skill");
    assert!(!quality.fork, "quality orchestrates on the main thread");
    assert!(
        !quality.disallow_edit,
        "the unified fix step edits files on the main thread"
    );
    assert!(!quality.claude_only, "quality is generated for codex too");
    assert!(
        !quality.body.trim().is_empty(),
        "the quality skill body must not be empty"
    );
}

/// Scenario「remote 專案的技能檔不含規格路徑」.
#[test]
fn skills_for_a_checkout_without_the_spec_folder_name_no_spec_path() {
    let mut found: Vec<String> = Vec::new();
    for rendering in renderings(SpecLocation::Elsewhere) {
        found.extend(problems(&rendering, "placeholder left in", leftover_placeholder_lines(&rendering.content)));
        if !rendering.exempt() {
            found.extend(problems(&rendering, "names a file in the spec folder", spec_path_lines(&rendering.content)));
        }
    }
    assert!(
        found.is_empty(),
        "a skill rendered for a checkout without the spec folder must not name a spec-folder path, \
`.evidence.json` or `.meta.yaml` — use a verb, or move the step into the `{{{{#SPEC_IN_CHECKOUT}}}}` block:\n{}",
        found.join("\n")
    );
}

/// Scenario「本機專案的技能檔不以路徑讀寫」.
#[test]
fn skills_for_a_checkout_with_the_spec_folder_never_read_or_write_by_path() {
    let mut found: Vec<String> = Vec::new();
    for rendering in renderings(SpecLocation::InCheckout) {
        found.extend(problems(&rendering, "placeholder left in", leftover_placeholder_lines(&rendering.content)));
        if !rendering.exempt() {
            found.extend(problems(
                &rendering,
                "reads or writes a spec document by path",
                path_read_write_lines(&rendering.content),
            ));
        }
    }
    assert!(
        found.is_empty(),
        "a line with a spec-folder path is a git step or a path shown to the user; reads and writes \
name a speclink verb:\n{}",
        found.join("\n")
    );
}

/// Scenario「守門抓到新加入的路徑讀取」: the rules, run on a sample source that reads a
/// spec file by path — once inside the in-checkout block, once outside any block.
#[test]
fn the_rules_catch_a_path_read_added_to_a_source() {
    let sample = "{{#SPEC_IN_CHECKOUT}}\ncat \"{{SPEC_DIR}}changes/<name>/.evidence.json\"\ngit add \"{{SPEC_DIR}}changes/<name>\"\n{{/SPEC_IN_CHECKOUT}}\nThen read `{{SPEC_DIR}}changes/<name>/tasks.md`.\n";
    let claude = RenderTarget::Builtin(Tool::Claude);

    let in_checkout = skills::substitute(sample, claude, SPEC_DIR, SpecLocation::InCheckout);
    assert_eq!(
        path_read_write_lines(&in_checkout),
        vec![
            "line 1: cat \"openspec/changes/<name>/.evidence.json\" (the passage says `cat`)".to_string(),
            "line 2: git add \"openspec/changes/<name>\" (the passage says `cat`)".to_string(),
            "line 3: Then read `openspec/changes/<name>/tasks.md`. (the passage says `cat`)".to_string(),
        ],
        "one passage: every path line in it is reported"
    );
    // A git step alone, and a path that is only shown, are legal.
    assert!(path_read_write_lines("git add \"openspec/changes/<name>\"\n\n**Archived to:** openspec/changes/archive/<name>/\n").is_empty());
    // The word on one line and the path on the next is the same passage; a blank line ends it.
    assert_eq!(path_read_write_lines("Now read the file at\n`openspec/changes/<name>/tasks.md`.\n").len(), 1);
    assert!(path_read_write_lines("Now read the design.\n\nIts file is `openspec/changes/<name>/design.md`.\n").is_empty());
    // Word endings do not hide the word.
    for sentence in [
        "The step reads `openspec/x`.",
        "Keep editing `openspec/x`.",
        "`openspec/x` is rewritten.",
        "It re-reads `openspec/x`.",
        "It is compared against `openspec/x`.",
        "Checking for `openspec/x`.",
        "It greps `openspec/x`.",
    ] {
        assert_eq!(path_read_write_lines(sentence).len(), 1, "{sentence}");
    }
    // The sentences this rule first let through: several words before `against`, a
    // `check whether`, a plain `write`, and a lead-in sentence with its block after a blank line.
    for passage in [
        "Then compare each delta against `openspec/specs/<capability>/spec.md`.",
        "Check whether delta specs exist at `openspec/changes/<name>/specs/`.",
        "Write the result to `openspec/x`.",
        "It overwrites `openspec/x`.",
        "Read these files:\n\n```\nopenspec/changes/<name>/tasks.md\n```",
    ] {
        assert_eq!(path_read_write_lines(passage).len(), 1, "{passage}");
    }
    // A lead-in that ends with a colon takes only the passage right after it.
    assert!(path_read_write_lines("Read the list:\n\n- one\n\n`openspec/x` is shown.\n").is_empty());
    // Other words that only contain one of them do not count.
    assert!(path_read_write_lines("Already located under `openspec/x`; the thread spreads.").is_empty());

    let elsewhere = skills::substitute(sample, claude, SPEC_DIR, SpecLocation::Elsewhere);
    assert_eq!(
        spec_path_lines(&elsewhere),
        vec!["line 1: Then read `openspec/changes/<name>/tasks.md`.".to_string()],
        "the block is gone; the path outside it is caught"
    );
    assert_eq!(spec_path_lines("See `.meta.yaml` and\n`.evidence.json`.\n").len(), 2);
}

/// The positive conditions: every skill that changes an existing artifact, reads the
/// touched files, checks deltas or judges dormancy names the verb for it — in both
/// forms and on both sides.
#[test]
fn skills_name_the_verb_for_every_read_and_write_back() {
    let fragment_file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills/artifact-write-back.md");
    let fragment_source = std::fs::read_to_string(&fragment_file).unwrap_or_default();
    let mut found: Vec<String> = Vec::new();
    if !fragment_source.contains("do not edit the file instead") {
        found.push("the write-back fragment never says not to edit the file instead".into());
    }
    for rendering in both_sides() {
        let content = &rendering.content;
        let mut problem = |what: &str| found.push(format!("{}: {what}", rendering.label()));
        let has = |skills: &[&str]| skills.contains(&rendering.skill);

        if has(&WRITE_BACK_SKILLS) {
            let fragment = skills::resolve_blocks("artifact-write-back.md", &fragment_source, rendering.location)
                .expect("the write-back fragment's blocks are well-formed");
            let fragment = fragment.trim();
            if fragment.is_empty() || content.matches(fragment).count() != 1 {
                problem("does not carry the shared write-back exactly once");
            }
            if !content.contains("--stdin --force") {
                problem("never names the `--stdin --force` write-back");
            }
        }
        if has(&EVIDENCE_SKILLS) && !content.contains("speclink evidence show") {
            problem("never names `speclink evidence show`");
        }
        if has(&DELTA_SKILLS) {
            if !content.contains("deltaCapabilities") {
                problem("never names `deltaCapabilities`");
            }
            if !content.contains("--item-type spec") {
                problem("never reads a canonical spec with `speclink show <capability> --item-type spec`");
            }
            // The field is left out of the entry when the change has no delta spec.
            if !content.lines().any(|line| line.contains("deltaCapabilities") && line.contains("absent or empty")) {
                problem("never says that `deltaCapabilities` may be absent or empty");
            }
        }
        if has(&DORMANCY_SKILLS) {
            if content.matches(DORMANCY_RULE).count() != 1 {
                problem("does not carry the shared dormancy rule (`created`, `modifiedAt`) exactly once");
            }
            if content.lines().any(|line| line.contains("git log") && line.contains("openspec/")) {
                problem("judges dormancy with `git log` on the spec folder");
            }
        }
        if ["analyze", "trace", "improve"].contains(&rendering.skill) && !content.contains("speclink artifact cat") {
            problem("never names `speclink artifact cat`");
        }
    }
    assert!(found.is_empty(), "skills must name the verb for these reads and writes:\n{}", found.join("\n"));
}

/// The wording the first three skills were pinned to (discuss-skill「正式規格與變更文件
/// 一律經動詞讀取」; propose-skill「artifact 的讀取與改寫一律經動詞」; ingest-skill「既有
/// artifact 的更新經動詞整份寫回」), kept on both sides: a canonical spec is read with
/// its type named, a change checked out in a worktree is read and written from that
/// copy. An archived discussion record comes back with `speclink discuss restore`, and
/// vocabulary drift is written with `speclink language replace --stdin` — the same
/// text wherever the spec folder is (discuss-skill「用詞偏移以動詞寫回詞彙表」;
/// propose-skill「從討論轉出最後一刀時帶 --last」).
#[test]
fn discuss_propose_and_ingest_keep_their_pinned_wording() {
    // (form, skill) → the lines that name the two write verbs, per spec location.
    let mut verb_lines: std::collections::BTreeMap<(&str, &str), Vec<Vec<String>>> = Default::default();
    // The list's `path` field — not another object's `.path` (a change's `worktree.path`).
    let path_word = Regex::new(r"(?:^|[^.\w])path\b").unwrap();
    let show = Regex::new(r"speclink show <(?:capability|spec-id)>( --item-type spec)?").unwrap();
    let mut found: Vec<String> = Vec::new();
    for rendering in both_sides() {
        let (name, content) = (rendering.skill, &rendering.content);
        if !["discuss", "propose", "ingest"].contains(&name) {
            continue;
        }
        let mut problem = |what: String| found.push(format!("{}: {what}", rendering.label()));

        for (i, line) in content.lines().enumerate() {
            if path_word.is_match(line) && line.contains("spec.md") {
                problem(format!("line {} puts `path` and spec.md together: {}", i + 1, line.trim()));
            }
        }
        if !content.contains("speclink artifact cat") {
            problem("never names `speclink artifact cat`".into());
        }
        if name != "discuss" {
            if content.contains("config.yaml") {
                problem("mentions config.yaml".into());
            }
            // propose-skill「artifact 的讀取與改寫一律經動詞」: the spec language comes from
            // the instructions payload's `locale`, never from a second policy lookup.
            if content.contains("specLocale") {
                problem("mentions specLocale".into());
            }
            if !content.contains("for the specs artifact it is the spec language") {
                problem("does not say the specs artifact's `locale` is the spec language".into());
            }
            // The name rule lives in the engine's specs instruction; the skill only points at it.
            if !content.contains("the `instruction` also says which requirement and scenario names keep the canonical spec's wording") {
                problem("does not point at the name rule in the specs instruction".into());
            }
        }
        let delta_spec_wording: &[&str] = match name {
            "ingest" => &["speclink instructions specs --change \"<name>\" --json", "with no capability name", "Names changed:"],
            "propose" => &["The `specs` dependency is read one delta spec at a time", "deltaSpecs"],
            _ => &[],
        };
        for needle in delta_spec_wording {
            if !content.contains(needle) {
                problem(format!("never says `{needle}`"));
            }
        }
        if name != "ingest" {
            let reads: Vec<_> = show.captures_iter(content).collect();
            if reads.is_empty() || reads.iter().any(|c| c.get(1).is_none()) {
                problem("reads a canonical spec without `--item-type spec`".into());
            }
            if !content.contains("speclink discuss restore <slug>") {
                problem("never names `speclink discuss restore <slug>` for a record archived too early".into());
            }
            for by_hand in MOVE_BACK_BY_HAND {
                if content.contains(by_hand) {
                    problem(format!("still moves an archived record back by hand: `{by_hand}`"));
                }
            }
            let lines = content
                .lines()
                .filter(|l| l.contains("discuss restore") || l.contains("language replace"))
                .map(|l| l.trim().to_string())
                .collect();
            verb_lines.entry((rendering.form, name)).or_default().push(lines);
        }
        if name == "discuss" {
            for verb in ["speclink language show", "speclink language replace --stdin"] {
                if !content.contains(verb) {
                    problem(format!("never names `{verb}` for the vocabulary document"));
                }
            }
            // Only "no document yet" starts from an empty one: any other failed
            // read must not end in a write over the stored document.
            if !content.contains("Any other failure of that command") {
                problem("does not stop the vocabulary write when `language show` fails for another reason".into());
            }
            for gone in ["/LANGUAGE.md", "no verb writes it", "when the command fails there is no document yet"] {
                if content.contains(gone) {
                    problem(format!("still carries `{gone}`"));
                }
            }
            if !content.contains("**Capture to**: proposal | design | spec | tasks | LANGUAGE.md") {
                problem("the Capture to value `LANGUAGE.md` changed".into());
            }
        }
        if name == "ingest" && !content.lines().any(|l| l.contains("worktree.path") && l.contains("steps 4 to 8")) {
            problem("never runs steps 4 to 8 from the change's worktree.path".into());
        }
        if name == "discuss" {
            let named = content
                .lines()
                .find(|l| l.trim_start().starts_with("3. If the user mentioned a specific change name"))
                .unwrap_or_default();
            if !(named.contains("worktree.path") && named.contains("specs/<capability>")) {
                problem("step 3 lacks the worktree.path and deltaSpecs reads".into());
            }
        }
    }
    for ((form, skill), sides) in &verb_lines {
        if sides.len() != 2 || sides[0] != sides[1] || sides[0].is_empty() {
            found.push(format!("{form} speclink-{skill}: the restore and vocabulary steps differ by spec location: {sides:?}"));
        }
    }
    assert!(found.is_empty(), "discuss, propose and ingest drifted from their pinned wording:\n{}", found.join("\n"));
}

// --- hand-offs: a reference to another skill never reads as a verb
// (workspace-tools spec「中性渲染目標」) ---

pub(super) fn harness(invocation: Invocation) -> CustomTool {
    CustomTool { invocation, ..tool_call_harness() }
}

/// Scenario「交棒寫成技能名稱」「真的動詞仍是動詞寫法」: in both neutral forms a skill
/// reference is the skill's name and a verb stays a verb; the five built-in tools keep
/// their own spelling.
#[test]
fn a_neutral_skill_reference_is_the_skill_name_and_a_verb_stays_a_verb() {
    let source = "Hand off to `/speclink:apply <change-name>`, `/speclink:archive <name>` or `/speclink:review <name>`; this step runs `speclink archive <name>`.";
    for invocation in [Invocation::Cli, Invocation::ToolCall] {
        let custom = harness(invocation);
        assert_eq!(
            skills::substitute(source, RenderTarget::Custom(&custom), SPEC_DIR, SpecLocation::InCheckout),
            "Hand off to `speclink-apply <change-name>`, `speclink-archive <name>` or `speclink-review <name>`; this step runs `speclink archive <name>`.",
            "{invocation:?}"
        );
    }
    let builtin = Tool::ALL.map(|tool| skills::substitute("/speclink:apply <name>", RenderTarget::Builtin(tool), SPEC_DIR, SpecLocation::InCheckout));
    assert_eq!(
        builtin,
        [
            "/speclink-apply <name>",
            "$speclink-apply <name>",
            "/speclink-apply <name>",
            "/skill:speclink-apply <name>",
            "/speclink-apply <name>",
        ]
    );
}

/// How often `text` writes `prefix` + `name` as a whole word (`speclink apply` is not
/// `speclink apply-with-worktree`).
fn count_named(text: &str, prefix: &str, name: &str) -> usize {
    Regex::new(&format!(r"{}{}(?:[^a-z-]|$)", regex::escape(prefix), regex::escape(name)))
        .unwrap()
        .find_iter(text)
        .count()
}

/// The skills that share their name with a real verb (`speclink --help`): only these
/// may appear as `speclink <name>` in a neutral rendering, and only where the source
/// wrote the verb.
const VERB_NAMED_SKILLS: [&str; 8] =
    ["analyze", "archive", "config", "discuss", "drift", "review", "trace", "verify"];

/// What a skill reference of the source becomes in the reference rendering below: a
/// spelling the renderer leaves alone, so the hand-offs can be told from the verbs.
const HAND_OFF_MARK: &str = "@hand-off:";

/// Every hand-off of every skill, measured against a second neutral rendering of the
/// same body whose skill references were marked beforehand: the neutral forms write the
/// verb exactly where the source wrote a verb, and the skill name everywhere else.
#[test]
fn neutral_renderings_never_turn_a_hand_off_into_a_verb() {
    let registry = skills::registry();
    let mut found: Vec<String> = Vec::new();
    let mut hand_offs = 0;
    for skill in registry.iter().filter(|s| !s.claude_only) {
        for invocation in [Invocation::Cli, Invocation::ToolCall] {
            let custom = harness(invocation);
            for location in SpecLocation::BOTH {
                let marked = skill.body.replace("/speclink:", HAND_OFF_MARK);
                let reference = skills::substitute(&marked, RenderTarget::Custom(&custom), SPEC_DIR, location);
                let neutral = skills::substitute(skill.body, RenderTarget::Custom(&custom), SPEC_DIR, location);
                for other in &registry {
                    let references = count_named(&reference, HAND_OFF_MARK, other.name);
                    hand_offs += references;
                    let (verbs, wanted_verbs) = (
                        count_named(&neutral, "speclink ", other.name),
                        count_named(&reference, "speclink ", other.name),
                    );
                    let (names, wanted_names) = (
                        count_named(&neutral, "speclink-", other.name),
                        count_named(&reference, "speclink-", other.name) + references,
                    );
                    if verbs > 0 && !VERB_NAMED_SKILLS.contains(&other.name) {
                        found.push(format!(
                            "{invocation:?} speclink-{}: `speclink {}` reads as a verb, and there is no such verb",
                            skill.name, other.name
                        ));
                    }
                    if (verbs, names) != (wanted_verbs, wanted_names) {
                        found.push(format!(
                            "{invocation:?} speclink-{} ({location:?}): `speclink {name}` appears {verbs} times (the source writes the verb {wanted_verbs} times) and `speclink-{name}` {names} times (expected {wanted_names})",
                            skill.name,
                            name = other.name
                        ));
                    }
                }
            }
        }
    }
    assert!(hand_offs > 0, "the sources carry hand-offs to check");
    assert!(
        found.is_empty(),
        "a hand-off to another skill must render as `speclink-<name>`, never as the verb `speclink <name>`:\n{}",
        found.join("\n")
    );
}

/// Scenario「呼叫說明分辨技能與動詞」: both neutral forms open with the sentence, and the
/// note's own example is not a skill name sent as a verb.
#[test]
fn the_invocation_note_tells_a_skill_from_a_verb() {
    let registry = skills::registry();
    let apply = registry.iter().find(|s| s.name == "apply").expect("registry carries apply");
    for invocation in [Invocation::Cli, Invocation::ToolCall] {
        let custom = harness(invocation);
        let rendered = skills::render_skill_file_for(RenderTarget::Custom(&custom), apply, SPEC_DIR, SpecLocation::InCheckout);
        let note = rendered
            .split("## Invocation")
            .nth(1)
            .and_then(|rest| rest.split("\n---\n").next())
            .unwrap_or_else(|| panic!("{invocation:?}: no invocation note"));
        assert!(
            note.contains("`speclink-<name>` is another skill, not a verb"),
            "{invocation:?}: the note must tell a skill from a verb:\n{note}"
        );
        for skill in &registry {
            assert!(
                !note.contains(&format!("[\"{}\"", skill.name)),
                "{invocation:?}: the note's example sends the skill name `{}` as a verb:\n{note}",
                skill.name
            );
        }
    }
}

// --- per-skill scenarios: what each side of a skill says ---

/// One skill in both forms, for one side.
fn rendered(skill: &str, location: SpecLocation) -> Vec<Rendering> {
    let found: Vec<Rendering> = renderings(location).into_iter().filter(|r| r.skill == skill).collect();
    assert!(!found.is_empty(), "no rendering of {skill}");
    found
}

/// The text from `start` up to `end`.
fn section<'a>(rendering: &'a Rendering, start: &str, end: &str) -> &'a str {
    let content = &rendering.content;
    let from = content.find(start).unwrap_or_else(|| panic!("{}: missing {start:?}", rendering.label()));
    let len = content[from..].find(end).unwrap_or_else(|| panic!("{}: missing {end:?}", rendering.label()));
    &content[from..from + len]
}

/// archive-skill「封存前的讀取與 delta 改寫經動詞」Scenario「delta 的檢查不用路徑」
/// 「改寫 delta 經整份寫回」: on both sides the task count, the delta check and the delta
/// fix name their verbs, and the rule "only the deltas change" stays.
#[test]
fn archive_skill_checks_and_fixes_deltas_through_verbs() {
    for location in SpecLocation::BOTH {
        for rendering in rendered("archive", location) {
            let tasks = section(&rendering, "**Check task completion status**", "**Plan order hint**");
            assert_has(&rendering, tasks, &["`completedTasks` and `totalTasks` from `speclink list --json`"]);
            let deltas = section(&rendering, "**Assess delta spec completeness**", "**Perform the archive**");
            assert_has(
                &rendering,
                deltas,
                &[
                    "`deltaCapabilities` in `speclink list --json`",
                    "`speclink artifact cat specs/<capability> --change \"<name>\"`",
                    "`speclink show <capability> --item-type spec`",
                    "fix each delta with a write-back (see **Write-back** above the steps)",
                    "do NOT edit the main specs",
                ],
            );
            assert_lacks(&rendering, deltas, &["openspec/", "in place"]);
        }
    }
}

/// Same requirement, Scenario「remote 專案封存後的告知」「remote 專案遇到封存名稱衝突」:
/// the summary names the archived name on both sides; the path, the rename-or-delete
/// options, the commit reminder and the manual reminder exist only where the spec folder is.
#[test]
fn archive_skill_keeps_folder_steps_for_a_checkout_with_the_spec_folder() {
    let folder_steps = [
        "**Archived to:** openspec/changes/archive/YYYY-MM-DD-<name>/",
        "suggest renaming existing archive",
        "Rename the existing archive",
        "Delete the existing archive",
        "plain git commit",
        "the manual may be stale now",
    ];
    let server_steps = [
        "stop and tell the user that the existing archive has to be handled on the Server that holds the specs",
        "An archived change with this name already exists on the Server",
        "the archive leaves nothing here to commit",
    ];
    for rendering in rendered("archive", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &folder_steps);
        assert_lacks(&rendering, &rendering.content, &server_steps);
        assert_eq!(rendering.content.matches("**Archived as:** YYYY-MM-DD-<name>").count(), 3, "{}", rendering.label());
    }
    for rendering in rendered("archive", SpecLocation::Elsewhere) {
        assert_has(&rendering, &rendering.content, &server_steps);
        assert_lacks(&rendering, &rendering.content, &folder_steps);
        assert_lacks(&rendering, &rendering.content, &["**Archived to:**"]);
        assert_eq!(rendering.content.matches("**Archived as:** YYYY-MM-DD-<name>").count(), 3, "{}", rendering.label());
    }
}

/// One skill in the two forms of `rendered`, and as Codex renders it, for one side.
fn rendered_with_codex(name: &str, location: SpecLocation) -> Vec<Rendering> {
    let mut out = rendered(name, location);
    let skill = out[0].skill;
    out.push(Rendering { form: "codex", skill, location, content: render_skill(name, Tool::Codex, location) });
    out
}

/// archive-skill「worktree 環境的技能敘述」Scenario「技能檔含主 checkout 限定敘述」
/// 「規格不位於 checkout 的渲染沒有這兩段」: the worktree passage and the bulk archive
/// section exist only where the spec folder is in the checkout.
#[test]
fn archive_skill_keeps_the_worktree_and_bulk_passages_only_in_the_checkout() {
    let checkout_only = ["main checkout", "Bulk archive", "speclink archive --all"];
    for rendering in rendered_with_codex("archive", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &checkout_only);
        let passage = section(&rendering, "**Where to run it**", "\n\n");
        assert_has(&rendering, passage, &["worktree-merge"]);
    }
    for rendering in rendered_with_codex("archive", SpecLocation::Elsewhere) {
        assert_lacks(&rendering, &rendering.content, &checkout_only);
    }
}

/// archive-skill「封存被拒絕時的技能敘述」Scenario「每一種渲染都有這一段」: step 5
/// says to quote the message in the answer body, do what it says, and add no flag.
#[test]
fn archive_skill_says_how_to_handle_a_refusal_in_every_rendering() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("archive", location) {
            let step = section(&rendering, "**Perform the archive**", "**Display summary**");
            assert_has(
                &rendering,
                step,
                &[
                    "word for word and in full in the body of your answer, as a block quote",
                    "Putting it only inside a question to the user does not count",
                    "Do what the message says",
                    "When the message names a flag as one way to go on, show the user the ways it names and ask which one to take",
                    "is not a choice of a flag",
                    "Do not retry with a flag you added yourself (`--skip-specs`, `--no-validate`, `--mark-tasks-complete`, `--carry-review`, `--carry-verify`)",
                ],
            );
            let guardrails = section(&rendering, "**Guardrails**", "## RENAMED requirements");
            assert_has(&rendering, guardrails, &["was quoted word for word in the answer body"]);
        }
    }
}

/// archive-skill「文件完成度的確認只看必要的文件」: step 2 reads `required`, asks
/// nothing about an optional artifact, and treats every artifact as required when no
/// `required` is present (an older Server).
#[test]
fn archive_skill_checks_only_the_required_artifacts() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("archive", location) {
            let step = section(&rendering, "**Check artifact completion status**", "**Check task completion status**");
            assert_has(
                &rendering,
                step,
                &[
                    "`required`",
                    "**If any artifact with `required` true is not `done`:**",
                    "give no warning and ask nothing about it",
                    "treat every artifact as required",
                ],
            );
            assert_lacks(&rendering, step, &["**If any artifacts are not `done`:**"]);
            let guardrails = section(&rendering, "**Guardrails**", "## RENAMED requirements");
            assert_has(&rendering, guardrails, &["only artifacts with `required` true"]);
            // An optional artifact that is not written gives no warning, so the summary
            // without warnings speaks for the required artifacts only.
            assert_has(&rendering, &rendering.content, &["All required artifacts complete. All tasks complete."]);
            assert_lacks(&rendering, &rendering.content, &["All artifacts complete."]);
        }
    }
}

/// commit-skill「commit 的檔案清單取自 evidence 動詞」Scenario「檔案清單以動詞取得」
/// 「確認閘門與實際一致」: on both sides the touched files and the task progress come
/// from verbs, and what the gate shows is what gets staged.
#[test]
fn commit_skill_collects_files_and_progress_through_verbs() {
    for location in SpecLocation::BOTH {
        for rendering in rendered("commit", location) {
            let evidence = section(&rendering, "**Read the evidence record**", "**Collect artifact files**");
            assert_has(
                &rendering,
                evidence,
                &[
                    "`speclink evidence show \"<change-name>\" --json`",
                    "`entries` holds one entry per completed task",
                    "`files` is every touched file",
                    "the pre-move location `.speclink/touched/<change-name>.json`",
                ],
            );
            assert_lacks(&rendering, evidence, &["openspec/", ".evidence.json"]);
            assert_has(
                &rendering,
                &rendering.content,
                &[
                    "Task progress is the change's `completedTasks` and `totalTasks` in `speclink list --json`",
                    "`deltaCapabilities` in `speclink list --json`",
                    "fix each delta with a write-back (see **Write-back** above the steps)",
                    "Proceed with the displayed files and the displayed commit message",
                    "Stage each confirmed file individually",
                ],
            );
            assert_lacks(&rendering, &rendering.content, &["rewrite the delta files in place"]);
        }
    }
}

/// Same requirement, Scenario「remote 專案的 commit 只含程式碼」「本機專案的 commit 含
/// 規格檔」: the spec-folder file list, the archive's file moves and the manual reminder
/// exist only where the spec folder is; elsewhere the plan says the spec changes are
/// already on the Server.
#[test]
fn commit_skill_stages_spec_files_only_where_the_spec_folder_is() {
    let folder_steps = [
        "filter the output to files under `openspec/changes/<name>/`",
        "belongs to this change's commit",
        "Add these archive-related file changes to the commit set",
        "### Main Spec Updates (from archive's delta application)",
        "the manual may be stale now",
        "Only artifact files will be committed",
    ];
    let server_steps = [
        "A commit made here holds code files only",
        "(none in this commit — the spec changes are already on the Server)",
        "the files shown are exactly the files step 8 stages",
        "The archive ran on the Server and moved no file in this checkout",
        "No spec file was staged",
    ];
    for rendering in rendered("commit", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &folder_steps);
        assert_lacks(&rendering, &rendering.content, &server_steps);
    }
    for rendering in rendered("commit", SpecLocation::Elsewhere) {
        assert_has(&rendering, &rendering.content, &server_steps);
        assert_lacks(&rendering, &rendering.content, &folder_steps);
    }
}

/// worktree-apply-skill「worktree 技能的規格檔步驟依 checkout 產生」: committing the
/// change's artifacts before the worktree exists, and staging them at the wrap-up, are
/// steps for a checkout with the spec folder; elsewhere one sentence says the spec
/// documents are on the Server. Both sides take the touched files from the evidence verb.
#[test]
fn worktree_skill_commits_spec_files_only_where_the_spec_folder_is() {
    let folder_steps = [
        "git status --porcelain -- \"openspec/changes/<change-name>/\"",
        "git add \"openspec/changes/<change-name>\"",
        "P3 commits the change's **artifacts**",
        "its artifacts under `openspec/changes/<change-name>/` plus the source files",
        "holds only this change's artifacts and evidence-recorded source files",
    ];
    let server_steps = [
        "The spec documents are on the Server, not in this checkout: there is nothing to commit before the worktree is created",
        "the spec documents are on the Server and are not part of this commit",
        "holds only this change's evidence-recorded source files — no spec document",
    ];
    let both = [
        "speclink evidence show \"<change-name>\" --json\ngit status --porcelain -- <each path in that output's `files`>",
        "`speclink evidence show \"<change-name>\" --json` lists in `files`",
    ];
    let cases: [(SpecLocation, &[&str], &[&str]); 2] =
        [(SpecLocation::InCheckout, &folder_steps, &server_steps), (SpecLocation::Elsewhere, &server_steps, &folder_steps)];
    for (location, has, lacks) in cases {
        for rendering in rendered("apply-with-worktree", location) {
            assert_has(&rendering, &rendering.content, has);
            assert_has(&rendering, &rendering.content, &both);
            assert_lacks(&rendering, &rendering.content, lacks);
            assert_lacks(&rendering, &rendering.content, &["cat \""]);
        }
    }
}

/// worktree-apply-skill「apply-with-worktree 技能的收尾指示」× Example「提交前的判定」: before
/// anything is staged, the uncommitted files are compared with the evidence record; a file
/// a finished task changed after its check-off is recorded by re-checking one related task
/// and confirmed; a file of another change beside it stops the run instead, because the
/// re-check would record that file too; a file of another change alone changes nothing.
/// The files the engine never records stay out of the comparison and in the commit.
#[test]
fn worktree_skill_completes_the_evidence_record_before_the_commit() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("apply-with-worktree", location) {
            let step = section(&rendering, "### W1. Commit the change in the worktree", "### W2. ");
            let staged = step.find("stage only the files belonging to this change").unwrap_or_else(|| panic!("{}: W1 stages the change's files", rendering.label()));
            let before = &step[..staged];
            assert_has(
                &rendering,
                before,
                &[
                    "Delete the scratch files you made yourself",
                    "git -c core.quotepath=false status --porcelain --untracked-files=all",
                    "speclink evidence show \"<change-name>\" --json",
                    "Leave out every file in the spec folder.",
                    "Leave out the files that `speclink task done` never records: the `.gitignore` in the project root, and everything under `.claude/`, `.agents/`, `.cursor/`, `.gemini/` and `.speclink/`.",
                    "For a renamed file (`old -> new`), compare the new path only.",
                    "a finished task of this change changed it and `files` does not list it",
                    "A file that only an unfinished task changed is not missing",
                    "**No file is missing** → commit. Leave files that are not this change's as they are.",
                    "speclink task undone --change \"<change-name>\" <task-id>\n   speclink task done --change \"<change-name>\" <task-id>",
                    "**Files are missing, and every other compared file is this change's** → re-check one finished code task that the missing files relate to",
                    "read `files` again and commit only when it lists every missing file",
                    "**Files are missing, and other compared files are not this change's** → do not re-check a task",
                    "List the files that are not this change's, stop, and ask the user what to do with them",
                ],
            );
            // The scratch files go first: the re-check would record them as well.
            let order = ["Delete the scratch files", "status --porcelain", "speclink task undone"].map(|needle| before.find(needle));
            assert!(order.is_sorted(), "{}: clean up, compare, then re-check: {order:?}", rendering.label());
            assert_has(
                &rendering,
                &step[staged..],
                &[
                    "Stage with them the files that `speclink task done` never records and that a finished task of this change changed",
                    "Name them to the user in the hand-off",
                ],
            );
            let hand_off = section(&rendering, "### W4. Hand off", "### Wrap-up check");
            assert_has(&rendering, hand_off, &["the committed files that the record does not hold"]);
            let check = section(&rendering, "### Wrap-up check", "## Next steps");
            assert_has(
                &rendering,
                check,
                &[
                    "The evidence record listed every compared file that a finished task changed before the commit was made",
                    "plus this change's files that `speclink task done` never records",
                ],
            );
            // An open `[M]` task does not hold the wrap-up back.
            assert_has(&rendering, &rendering.content, &["Once the apply flow above has finished (all code tasks complete, or"]);
        }
    }
}

/// worktree-apply-skill「apply-with-worktree 的提交訊息規則」: both commits take the message
/// rule of the commit skill. The rule stands once, in the wrap-up commit that both sides
/// have; the artifact commit points to it and exists only where the spec folder is.
#[test]
fn worktree_skill_writes_both_commit_messages_by_one_rule() {
    let pointer = "Write the message by the **Commit message** rule in W1";
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("apply-with-worktree", location) {
            let step = section(&rendering, "### W1. Commit the change in the worktree", "### W2. ");
            assert_has(
                &rendering,
                step,
                &[
                    "**Commit message**",
                    "the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`)",
                    "They state a commit convention → write the subject in its format and its language",
                    "They state none, or nothing that says how a subject looks",
                    "→ `speclink(<change-name>): <summary>`",
                    "Do not infer a convention from past commits",
                    "`Change: <change-name>`",
                    "`Tasks: <completed>/<total> complete`",
                ],
            );
            let content = &rendering.content;
            assert_eq!(content.matches("speclink(<change-name>): <summary>").count(), 1, "{rendering}: the rule stands once");
            assert_lacks(&rendering, &content.to_lowercase(), &["conventional-commit", "conventional commit"]);
            assert_lacks(&rendering, content, &["put the commit message in the project's language"]);
            match location {
                SpecLocation::InCheckout => {
                    let artifacts = section(&rendering, "### P3. Get the change's artifacts into HEAD", "### P3.5. ");
                    assert_has(&rendering, artifacts, &[pointer, "its `Change:` and `Tasks:` lines included"]);
                }
                SpecLocation::Elsewhere => assert_lacks(&rendering, content, &[pointer]),
            }
        }
    }
}

/// worktree-apply-skill「兩個技能的規則逐字相同」: for one tool and one side, commit and
/// apply-with-worktree carry the subject rule and the body rule in the same words.
#[test]
fn commit_and_the_worktree_skill_carry_the_message_rule_in_the_same_words() {
    let rule = |rendering: &Rendering, step: &str, label: &str| -> String {
        step.lines()
            .find_map(|line| line.split_once(label).map(|(_, rule)| rule.trim().to_string()))
            .unwrap_or_else(|| panic!("{rendering}: no {label} rule in the step that writes the message"))
    };
    for location in SpecLocation::BOTH {
        let commits = rendered_with_codex("commit", location);
        let worktrees = rendered_with_codex("apply-with-worktree", location);
        for (commit, worktree) in commits.iter().zip(&worktrees) {
            assert_eq!(commit.form, worktree.form);
            let step = section(commit, "5. **Generate commit message**", "6. **Display commit plan and message**");
            let wrap_up = section(worktree, "### W1. Commit the change in the worktree", "### W2. ");
            for label in ["**Subject**: ", "**Body**: "] {
                assert_eq!(rule(commit, step, label), rule(worktree, wrap_up, label), "{commit} / {worktree}: the {label} rule");
            }
        }
    }
}

/// baseline-skill「規格不在 checkout 時先拒絕」＋ manual-skill「remote 模式的限制敘述」:
/// the two exempt skills write into the spec folder, so rendered for a checkout without
/// it they refuse before the first writing step — in the skill file itself, with no
/// run-time read of `.speclink.yaml`. Rendered for a local project they are unchanged.
#[test]
fn the_exempt_skills_refuse_first_when_the_spec_folder_is_elsewhere() {
    let cases = [
        (
            "baseline",
            "## Step 0: Refuse — the spec folder is not in this checkout",
            "## Step 1: Check the current state",
            ["they would stay in this checkout and never reach the Server", "Write no file"],
        ),
        (
            "manual",
            "This skill file was generated for a project whose spec folder is not in this checkout",
            "Read `.speclink.yaml` at the workspace root",
            ["Generation is not supported here, whatever the check below finds", "Zero files are written. Tour mode is unaffected."],
        ),
    ];
    for (skill, refusal, first_step, says) in cases {
        for rendering in rendered(skill, SpecLocation::Elsewhere) {
            let at = |needle: &str| {
                rendering.content.find(needle).unwrap_or_else(|| panic!("{}: missing {needle:?}", rendering.label()))
            };
            assert!(at(refusal) < at(first_step), "{}: the refusal comes first", rendering.label());
            assert_has(&rendering, &rendering.content, &says);
        }
        for rendering in rendered(skill, SpecLocation::InCheckout) {
            assert_lacks(&rendering, &rendering.content, &[refusal]);
            assert_has(&rendering, &rendering.content, &[first_step]);
        }
    }
}

/// verb-contract「store 文件讀取動詞」Scenario「閒置的判斷不用 git 歷史」: the entry is read
/// before the step that writes to the change — marking it in-progress, or creating its
/// worktree, moves `modifiedAt` to now, and a dormancy rule judged afterwards never fires.
#[test]
fn dormancy_is_judged_on_the_entry_read_before_the_change_is_written_to() {
    for location in SpecLocation::BOTH {
        for rendering in rendered("apply", location) {
            let at = |needle: &str| {
                rendering.content.find(needle).unwrap_or_else(|| panic!("{}: missing {needle:?}", rendering.label()))
            };
            let kept = at("keep its `created` and `modifiedAt` for step 3d");
            assert!(kept < at("speclink in-progress add \"<name>\""), "{}: the entry is kept before step 2 writes", rendering.label());
            assert!(at(DORMANCY_RULE) < at("Judge on the entry step 2 kept"), "{}", rendering.label());
        }
        for rendering in rendered("apply-with-worktree", location) {
            let at = |needle: &str| {
                rendering.content.find(needle).unwrap_or_else(|| panic!("{}: missing {needle:?}", rendering.label()))
            };
            let kept = at("Keep the selected change's `created` and `modifiedAt` from `speclink list --json` now");
            assert!(kept < at("git worktree add"), "{}: the entry is kept before the worktree exists", rendering.label());
            assert_has(&rendering, &rendering.content, &["judges dormancy on the values kept here"]);
        }
    }
}

/// verb-contract「store 文件讀取動詞」: a stamp is written into the change's metadata, so
/// "commit the stamp" is a git step on a spec file — it exists only where the spec folder
/// is. Elsewhere the skills say the stamp is on the Server.
#[test]
fn committing_a_stamp_is_a_step_for_a_checkout_with_the_spec_folder() {
    let cases: [(&str, &[&str], &[&str]); 3] = [
        ("review", &["commit the stamp's meta changes first"], &["the stamp is on the Server"]),
        ("verify", &["commit the stamp's meta changes first"], &["the stamp is on the Server"]),
        (
            "apply-with-worktree",
            &["記得補一次提交", "commit the stamps, then", "### P3. Get the change's artifacts into HEAD", "stamps land in that copy"],
            &["章在 Server 上，不用補提交", "the stamps are on the Server", "### P3. Nothing to commit for the artifacts", "stamps go to the Server"],
        ),
    ];
    for (skill, folder_steps, server_steps) in cases {
        for rendering in rendered(skill, SpecLocation::InCheckout) {
            assert_has(&rendering, &rendering.content, folder_steps);
            assert_lacks(&rendering, &rendering.content, server_steps);
        }
        for rendering in rendered(skill, SpecLocation::Elsewhere) {
            assert_has(&rendering, &rendering.content, server_steps);
            assert_lacks(&rendering, &rendering.content, folder_steps);
        }
    }
}

/// commit-skill「提交後回報落地」: the report comes after the commit, is left to the
/// merge on a worktree's change branch, has nothing to report to once the change is
/// archived — a sub-flow that skipped the archive leaves it active — and a refusal never touches the commit. The note about the modified data
/// file is for a checkout with the spec folder only.
#[test]
fn commit_skill_reports_the_landing_after_the_commit() {
    for location in SpecLocation::BOTH {
        for rendering in rendered("commit", location) {
            let step = section(&rendering, "**Report the landing**", "**Show result**");
            assert_has(
                &rendering,
                step,
                &[
                    "Do this only after `git commit` succeeded",
                    "Take the commit from `git rev-parse HEAD` and pass it",
                    "speclink change landed \"<change-name>\" --commit \"<commit>\"",
                    "is `speclink/<change-name>`, the change's branch of a linked worktree",
                    "reports it after the merge",
                    "The archive itself ran in step 7a-iii",
                    "When the sub-flow skipped the archive, the change is still active: report.",
                    "On any other branch, report",
                    "tell the user its message and continue with step 10",
                    "do not undo it, and do not make it again",
                ],
            );
            assert_lacks(&rendering, step, &["The archive sub-flow ran"]);
            let content = &rendering.content;
            let (commit, report) = (content.find("git commit -m").unwrap(), content.find("speclink change landed").unwrap());
            assert!(commit < report, "{}: the report follows the commit", rendering.label());
            assert_has(&rendering, content, &["**Landing:** reported ✓", "If step 7a archives the change, the commit message gains an `Archived: yes` line"]);
        }
    }
    let data_file_note = ["that file shows as modified after this step", "it goes into this change's next commit"];
    for rendering in rendered("commit", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &data_file_note);
    }
    for rendering in rendered("commit", SpecLocation::Elsewhere) {
        assert_lacks(&rendering, &rendering.content, &data_file_note);
    }
}

/// worktree-merge-skill「合併後回報落地」: the report follows a successful merge and
/// names the change's branch; no step before the merge has a report; a refusal never
/// reverts the merge and the wrap-up goes on.
#[test]
fn worktree_merge_skill_reports_the_landing_after_a_successful_merge() {
    for location in SpecLocation::BOTH {
        for rendering in rendered("worktree-merge", location) {
            let step = section(&rendering, "**Report the landing, carry the quality baseline over, then clean up**", "**Confirm and hand off**");
            assert_has(
                &rendering,
                step,
                &[
                    "After a successful merge",
                    "Take the commit from `git -C <main-checkout> rev-parse HEAD` and pass it",
                    "speclink change landed \"<change-name>\" --commit \"<commit>\" --branch \"speclink/<change-name>\"",
                    "tell the user its message and go on with the rest of this step",
                    "do not revert it",
                ],
            );
            let (report, prepare) = (step.find("speclink change landed").unwrap(), step.find("speclink review prepare").unwrap());
            assert!(report < prepare, "{}: the report comes first in the step", rendering.label());
            let before = section(&rendering, "**Identify the worktree, and see where an earlier run stopped**", "**Report the landing, carry");
            assert_lacks(&rendering, before, &["speclink change landed"]);
            assert_has(&rendering, &rendering.content, &["**Landing reported:** ✓"]);
        }
    }
    let data_file_note = ["the main checkout has that one modified file from here on", "Leave it uncommitted and name it in the hand-off"];
    for rendering in rendered("worktree-merge", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &data_file_note);
    }
    for rendering in rendered("worktree-merge", SpecLocation::Elsewhere) {
        assert_lacks(&rendering, &rendering.content, &data_file_note);
    }
}

/// worktree-merge-skill「合併衝突由代理在 worktree 內解決」, on both sides: the agent
/// resolves a conflict in the worktree by fixed rules, asks only when the two sides
/// contradict each other, and leaves the main checkout alone until the tests pass. The
/// skill edits files, so its frontmatter does not forbid it.
#[test]
fn worktree_merge_skill_resolves_conflicts_inside_the_worktree() {
    let skill = skills::registry().into_iter().find(|s| s.name == "worktree-merge").expect("registered");
    assert!(!skill.disallow_edit, "resolving a conflict edits files");
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("worktree-merge", location) {
            let step = section(&rendering, "**Rebase inside the worktree**", "**Check the stamps before the merge**");
            let rules = [
                "Learn what each side wants",
                "`speclink artifact cat proposal --change \"<change-name>\"`",
                "Both edits can stand → keep both in full",
                "A file that a command generates",
                "do not join it by hand",
                "a name that one side renamed or removed while the other side still uses it",
                "a function whose parameters changed",
                "a definition that is there twice",
                "a version number that both sides raised",
                "A file that had no conflict waits until the last commit is replayed",
                "GIT_EDITOR=true git -C <worktree-path> rebase --continue",
                "A file that had no conflict needs an edit to fit the other side → make it now",
                "Build the project and run the affected tests",
                "**Verification gate**",
                "file by file, what each side wanted and how you resolved it",
            ];
            assert_eq!(out_of_order(step, &rules), None, "{rendering}: the rules, in order\n{step}");
            assert_has(
                &rendering,
                step,
                &[
                    "opposite things of the same behavior",
                    "show what each side asks for and the way you recommend",
                    "git -C <worktree-path> rebase --abort",
                    "You cannot get the build or a test green → stop",
                    "the failing command, the files and the stamped commit",
                    "Do not resolve a conflict in the main checkout",
                ],
            );
            // git's setting loses to an editor in the user's environment.
            assert_lacks(&rendering, step, &["core.editor=true"]);
        }
    }
}

/// worktree-merge-skill「合併前核對章」, on both sides: the tests run when both sides
/// changed a file, the recheck takes the conflicted and the repaired files, `review
/// carry` decides, and every answer it can give has its way on. With the specs on the
/// Server, the stamps, the tickets and the record are no files of the worktree, so
/// nothing of them is committed.
#[test]
fn worktree_merge_skill_checks_the_stamps_before_the_merge() {
    // What commits a stamp, a ticket or the record.
    let of_files = ["commit the change of the stamps", "commit the record", "commit its removal"];
    // What only a Server can answer: it is too old, somebody else wrote, or it is gone.
    let of_the_server = [
        "`speclink review carry \"<change-name>\" --base HEAD --stamped HEAD --json`",
        "the server does not support carrying quality stamps over",
        "still no answer → stop, delete no ref and do not merge",
        "delete the mark only after every discard went through",
        "**It ends with \"run `speclink review carry` again\"**",
        "Discard the tickets of your own recheck and no other ticket, delete the mark, name the station and stop",
        "**The Server gives no answer** (`server unreachable`, `server unavailable`)",
        "Discard no ticket, delete no ref and do not merge",
    ];
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("worktree-merge", location) {
            let step = section(&rendering, "**Check the stamps before the merge**", "**Fast-forward the main branch**");
            assert_has(
                &rendering,
                step,
                &[
                    "No station has a stamp → skip this step",
                    "A file is on both lists of step 3, and step 4 did not run the tests",
                    "every file that had a conflict, and every file you changed after the rebase",
                    "every file that the change edits now and that is not on its list of step 3",
                    "git -C <worktree-path> diff --name-only --no-renames \"<pre-merge-HEAD>\" HEAD",
                    "every file on both lists that is no longer in the worktree",
                    "the files that `speclink task done` never records",
                    "Both stations have a stamp →",
                    "Only one station has a stamp →",
                    "as a **merge recheck**",
                    "This call is a step of this skill, not a hand-off",
                    "speclink review carry \"<change-name>\" --base \"<pre-merge-HEAD>\" --stamped \"<stamped-commit>\" --json",
                    "**`needsRecheck`**",
                    "**`carried`**",
                    "**`unchanged`**",
                    "It names a file that is not committed",
                    "take the stamps as no longer valid and go on with the merge",
                    "list every must-fix finding that is left",
                    "`speclink review discard \"<change-name>\"`",
                    "The stamps stay as they were",
                ],
            );
            // A committed file enters the record while the branch looks uncommitted, and the
            // recheck is marked before the stations are called.
            let order = [
                "git reset --soft \"<pre-merge-HEAD>\"",
                "speclink task undone --change \"<change-name>\" <task-id>",
                "speclink task done --change \"<change-name>\" <task-id>",
                "git reset --soft \"<branch-commit>\"",
                "update-ref \"refs/speclink/recheck/<change-name>\" HEAD",
                "as a **merge recheck**",
            ];
            assert_eq!(out_of_order(step, &order), None, "{rendering}: the record, the mark, the call\n{step}");
            assert_eq!(
                step.matches("update-ref -d \"refs/speclink/recheck/<change-name>\"").count(),
                3,
                "{rendering}: the mark goes with the tickets, whichever way they went"
            );
            let lists = section(&rendering, "**Record both starting points**", "**Rebase inside the worktree**");
            assert_has(&rendering, lists, &["git -C <worktree-path> diff --name-only --no-renames"]);
            let hand_off = section(&rendering, "**Confirm and hand off**", "**Output On Success**");
            assert_has(&rendering, hand_off, &["章仍然有效", "章沒有沿用"]);
            assert_has(&rendering, &rendering.content, &["carried over / not carried over", "were not carried over"]);
            assert_lacks(&rendering, &rendering.content, &["compares no file content", "有衝突的檔"]);
            match location {
                SpecLocation::InCheckout => {
                    assert_has(&rendering, &rendering.content, &of_files);
                    assert_lacks(&rendering, &rendering.content, &of_the_server);
                }
                SpecLocation::Elsewhere => {
                    assert_lacks(&rendering, &rendering.content, &of_files);
                    assert_has(&rendering, step, &of_the_server);
                    // The Server is asked before the stations spend a round on it, and what
                    // to do again comes before giving the stamps up.
                    let order = [
                        of_the_server[0],
                        "- **Complete the record.**",
                        "as a **merge recheck**",
                        of_the_server[4],
                        of_the_server[5],
                        of_the_server[6],
                        "- **Any other refusal**",
                    ];
                    assert_eq!(out_of_order(step, &order), None, "{rendering}: the Server's answers, in order\n{step}");
                    // The edits of the code are committed on both sides.
                    assert_has(&rendering, step, &["commit the edits its fixes made", "commit what you changed"]);
                }
            }
        }
    }
}

/// worktree-merge-skill「合併中途停下後的接續」: three local refs say how far a merge got.
/// A rerun first finds out where the last one stopped — landed, in the middle of a
/// rebase, or before — and always runs the tests; it rechecks every file both sides
/// changed, discards the ticket of an interrupted recheck and no other ticket, and moves
/// the ref once when the stamps are newer than it. The refs go with the worktree.
#[test]
fn worktree_merge_skill_picks_up_a_merge_that_stopped_halfway() {
    let ref_name = "refs/speclink/pre-merge/<change-name>";
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("worktree-merge", location) {
            let step = section(&rendering, "**Record both starting points**", "**Rebase inside the worktree**");
            assert_has(
                &rendering,
                step,
                &[ref_name, "The ref was not there in step 1", "The ref was there in step 1", "do not overwrite it"],
            );
            let cleanup = section(&rendering, "**Report the landing, carry", "**Confirm and hand off**");
            let order = [
                "worktree remove \"<worktree-path>\"",
                "update-ref -d \"refs/speclink/pre-merge/<change-name>\"",
                "update-ref -d \"refs/speclink/merge-onto/<change-name>\"",
            ];
            assert_eq!(out_of_order(cleanup, &order), None, "{rendering}: the refs go after the worktree");

            // Where the last run stopped is known before the preflight: the landing
            // report leaves the main checkout with an uncommitted file.
            let first = section(&rendering, "**Identify the worktree, and see where", "**Preflight");
            let order = [
                "rev-parse --path-format=absolute --git-path rebase-merge/head-name",
                "`rebase-apply/head-name`",
                "for-each-ref",
                "never push them",
                // The comparison settles the ref only. It stands before the list, so it
                // cannot hide a case of the list, such as a rebase halfway through.
                "git -C <main-checkout> merge-base \"speclink/<change-name>\" HEAD",
                "the fast-forward never happened: delete the ref",
                "the branch landed: keep the ref",
                "Then, whatever the comparison said, take the first case that applies",
                "git -C <main-checkout> merge-base --is-ancestor \"speclink/<change-name>\" HEAD",
                "Skip steps 2 to 6",
                "nothing to merge",
                "Finish that rebase first",
                "This skill did not start that rebase",
            ];
            assert_eq!(out_of_order(first, &order), None, "{rendering}: where it stopped, in order\n{first}");
            let rebase = section(&rendering, "**Rebase inside the worktree**", "**Check the stamps before the merge**");
            assert_has(&rendering, rebase, &["always when the `pre-merge` ref was there in step 1"]);
            let land = section(&rendering, "**Fast-forward the main branch**", "**Report the landing, carry");
            let order = [
                "update-ref \"refs/speclink/merge-onto/<change-name>\" \"<pre-merge-HEAD>\"",
                "merge --ff-only",
                "update-ref -d \"refs/speclink/merge-onto/<change-name>\"",
            ];
            assert_eq!(out_of_order(land, &order), None, "{rendering}: noted before the try, dropped when refused");
            // The note of a first landing outlives a second merge of the same branch.
            assert_has(&rendering, land, &["The `merge-onto` ref is still there from step 1 → leave out its line", "and do not delete it when git refuses"]);
            assert_has(&rendering, cleanup, &["the commit that the `merge-onto` ref names"]);
            // A rerun finds the landed change, so the way back is this skill again.
            assert_lacks(&rendering, &rendering.content, &["the way back is not this skill"]);
        }
    }
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("worktree-merge", location) {
            let step = section(&rendering, "**Record both starting points**", "**Rebase inside the worktree**");
            assert_has(
                &rendering,
                step,
                &[
                    "the recheck list starts with every file on both lists",
                    "The `recheck` ref was there → an interrupted recheck left the ticket",
                    "The `recheck` ref was not there → stop",
                    "never discard it",
                ],
            );
            let check = section(&rendering, "**Check the stamps before the merge**", "**Fast-forward the main branch**");
            assert_has(&rendering, check, &["The `pre-merge` ref was there in step 1", "and run the command once more"]);
        }
    }
    // An open ticket hides whether there is a stamp under it, so each one counts. The
    // task list is on the Server, so no git command brings it back.
    for rendering in rendered_with_codex("worktree-merge", SpecLocation::Elsewhere) {
        let step = section(&rendering, "**Record both starting points**", "**Rebase inside the worktree**");
        assert_has(&rendering, step, &["Take every open ticket as one with a stamp under it"]);
        assert_lacks(&rendering, &rendering.content, &[".meta.yaml", "git restore --", "the two tickets of the quality stations"]);
        let preflight = section(&rendering, "**Preflight", "**Record both starting points**");
        let order = [
            "git -C <worktree-path> log --oneline \"<target-branch>..HEAD\"` prints nothing",
            "git reset --soft <that commit>",
            "`codeRemaining`",
            "speclink task done --change \"<change-name>\" <task-id>",
        ];
        assert_eq!(out_of_order(preflight, &order), None, "{rendering}: the way back\n{preflight}");
    }
    for rendering in rendered_with_codex("worktree-merge", SpecLocation::InCheckout) {
        let preflight = section(&rendering, "**Preflight", "**Record both starting points**");
        assert_has(&rendering, preflight, &["the two tickets of the quality stations, and the `recheck` ref is there"]);
        // Any moment between the two resets, not only the one with everything staged.
        assert_has(
            &rendering,
            preflight,
            &[
                "git -C <worktree-path> log --oneline \"<target-branch>..HEAD\"` prints nothing",
                "git reset --soft <that commit>",
                "git restore --",
            ],
        );
        assert_lacks(&rendering, preflight, &["Every uncommitted file is staged"]);
    }
}

/// review-skill「審查的合併複查呼叫」and verify-skill「驗證的合併複查呼叫」: the two
/// stations share one section — only the listed files, no question and no stamp on a
/// clean round, no reservations — and an ordinary call does not continue a ticket that a
/// merge recheck left. Whether an open ticket has a stamp under it stands in the change's
/// data file; with the specs on the Server nobody can look, so any ticket counts.
#[test]
fn both_stations_take_a_merge_recheck_call_and_guard_its_ticket() {
    for skill in ["review", "verify"] {
        for location in SpecLocation::BOTH {
            for rendering in rendered_with_codex(skill, location) {
                let part = section(&rendering, "**Merge recheck**", "**Verification gate**");
                assert_has(
                    &rendering,
                    part,
                    &[
                        "this station has a stamp and no ticket",
                        "`**Scope**:` line hold the listed files only",
                        "take the **stop without stamping** exit",
                        "ask nothing",
                        "leave out the option to accept as-is and stamp",
                        "no finding gets the `(accepted)` token",
                        "the listed files and the files that the fixes touched",
                        "`git rev-parse --verify --quiet \"refs/speclink/recheck/<name>\"`",
                        "neither station has a ticket",
                        "also when the ticket is the other station's",
                        "A listed file that is no longer in the worktree",
                        "whether anything still uses it",
                        "`git update-ref -d \"refs/speclink/recheck/<name>\"`",
                        "worktree-merge",
                        "record no round and do not stamp",
                        "also claims",
                        "one `--include-hunk <id>` for every hunk",
                        "Any other reason",
                    ],
                );
                // An interrupted recheck can leave the ticket of one station only, and the
                // merge would discard a ticket the other one records now.
                let (leftover, stamp_file) = match location {
                    SpecLocation::InCheckout => {
                        ("**It prints a commit, and one of the two stations has a ticket and had its stamp when that merge began**", true)
                    }
                    SpecLocation::Elsewhere => ("**It prints a commit, and one of the two stations has a ticket**", false),
                };
                assert_has(&rendering, part, &[leftover]);
                assert_eq!(part.contains(".meta.yaml"), stamp_file, "{rendering}");
                // An unfinished merge alone does not make an ordinary ticket a leftover.
                assert_lacks(&rendering, part, &["refs/speclink/pre-merge"]);
                assert_eq!(rendering.content.matches("**Merge recheck** section above the steps").count(), 1, "{rendering}");
            }
        }
    }
}

/// quality-skill「合併複查的編排」: the reset of the starting point comes first and the
/// main-branch comparison is skipped; a clean round goes back to the merge with both
/// tickets kept; a must-fix finding pauses without any closing option.
#[test]
fn quality_skill_runs_a_merge_recheck_for_worktree_merge() {
    for rendering in SpecLocation::BOTH.into_iter().flat_map(|location| rendered_with_codex("quality", location)) {
        let part = section(&rendering, "**Merge recheck**", "**Resuming after an interrupted session**");
        let order = [
            "both stations have a stamp and neither has a ticket",
            "`speclink review prepare \"<change-name>\" --base \"<pre-merge-HEAD>\"`",
            "send no sub-agent",
            "Skip step 1's main-branch comparison",
            "another active change also claims a file",
            "the review ticket before the verify ticket",
            "do not pause and do not stamp",
            "Both tickets stay",
            "no closing option",
        ];
        assert_eq!(out_of_order(part, &order), None, "{rendering}: the recheck, in order\n{part}");
        let guardrails = section(&rendering, "**Guardrails**", "## Next steps");
        assert_has(&rendering, guardrails, &["A merge recheck"]);
    }
}

/// quality-skill「蓋章前的預防提醒」「worktree 內不停下」: on the change's own branch of a
/// linked worktree the shared files are listed and the run goes on; every other branch
/// still pauses.
#[test]
fn quality_skill_does_not_pause_for_shared_files_in_the_changes_worktree() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("quality", location) {
            let check = section(&rendering, "**Compare with the main branch first", "steps 1–4 (choose the change");
            let order = [
                "They share files, on the `speclink/<change-name>` branch of a linked worktree",
                "continue without a question",
                "They share files, on any other branch → pause before any station runs",
            ];
            assert_eq!(out_of_order(check, &order), None, "{rendering}: {check}");
            assert_has(&rendering, check, &["checks these files when it merges"]);
            assert_lacks(&rendering, check, &["compares no file content"]);
        }
    }
}

/// The quality skill's resume rule for an artifact fix a validation patch cannot show:
/// with the spec folder in the checkout, git lists the changed files; elsewhere the
/// skill asks the user and reads the passages through the verb — both sides have an exit.
#[test]
fn quality_resume_can_judge_an_artifact_fix_on_both_sides() {
    let asks = "ask the user (see **Asking the user**) whether the earlier session fixed findings";
    for rendering in rendered("quality", SpecLocation::InCheckout) {
        assert_has(&rendering, &rendering.content, &[asks, "git status --porcelain -- \"openspec/changes/<change-name>/\""]);
    }
    for rendering in rendered("quality", SpecLocation::Elsewhere) {
        assert_has(
            &rendering,
            &rendering.content,
            &[asks, "with a write-back", "`speclink artifact cat <artifact-id> --change \"<change-name>\"`"],
        );
        assert_lacks(&rendering, &rendering.content, &["No write-back in this session", "cannot be seen"]);
    }
}

/// change-plan「apply 開工前核對 delta 規格與正式規格」: apply and apply-with-worktree
/// check the deltas after the quality and dormancy checks and before the first task —
/// `speclink validate` first, then the `updated` date of each `@trace` note against the
/// change's `created` — and each of the seven findings has its own way on. Added text
/// starts the check again. Nothing is said when nothing is out of date, and only the delta
/// is written.
#[test]
fn apply_checks_the_deltas_against_the_canonical_specs_before_the_first_task() {
    for skill in ["apply", "apply-with-worktree"] {
        for location in SpecLocation::BOTH {
            for rendering in rendered_with_codex(skill, location) {
                let steps = [
                    "3c. **Artifact quality check**",
                    "3d. **Drift dormancy check**",
                    "3e. **Check the delta specs against the canonical specs**",
                    "4. **Read context files**",
                    "7. **Implement tasks (loop until done or blocked)**",
                ];
                assert_eq!(out_of_order(&rendering.content, &steps), None, "{rendering}: the check stands between 3d and the first task");

                let step = section(&rendering, "3e. **Check the delta specs against the canonical specs**", "4. **Read context files**");
                let order = [
                    "1. Run `speclink validate \"<name>\"`.",
                    "2. It passes → take each requirement under `## MODIFIED Requirements`",
                    "`speclink artifact cat specs/<capability> --change \"<name>\"`",
                    "`speclink show <capability> --item-type spec`",
                    "`updated` date in its `@trace` note",
                    "on or after the `created` that step 2 kept, or the requirement has no such note, or the change has no `created` → compare",
                    "Add text with a write-back (see **Write-back** above the steps), then start this check again from 1, until `validate` passes and the deltas miss nothing",
                ];
                assert_eq!(out_of_order(step, &order), None, "{rendering}: validate, then compare\n{step}");
                assert_has(
                    &rendering,
                    step,
                    &[
                        // The seven findings, one row each.
                        "| The change has no delta specs (its entry in `speclink list --json` has no `deltaCapabilities`) | skip this step and say nothing |",
                        "| It passes, and the deltas miss nothing | continue and say nothing |",
                        "| `validate` reports that a MODIFIED requirement drops a scenario of the canonical spec | copy the scenario into the delta word for word, then report in one line which ones you added |",
                        "| The canonical text has something that the delta lacks and that does not contradict this change | add it to the delta, then report in one line which requirements you completed |",
                        "| The canonical text contradicts this change | show both wordings and ask the user which one holds. Start no task before the answer |",
                        "| `validate` reports that the target of a modification, removal or rename does not exist, or that a name to add already exists | show the error word for word, then ask: update the change first with",
                        "| `validate` still fails after you added text | show the error word for word and stop. Start no task |",
                        // What stays untouched.
                        "Change only the delta, never the canonical spec",
                        "do not rename a requirement on your own",
                    ],
                );
                assert_lacks(&rendering, step, &["openspec/", "git log"]);
            }
        }
    }
}

/// change-plan「apply 開工前核對 delta 規格與正式規格」Scenario「沿用舊的 worktree」: where
/// the spec folder is in the checkout, a worktree holds the canonical specs of the day it
/// was created, so that check reads them in the main checkout. Specs on the Server have no
/// such copy.
#[test]
fn apply_with_worktree_reads_the_canonical_specs_in_the_main_checkout() {
    let rule = "Step 3e reads the canonical specs in the main checkout: run its `speclink show <capability> --item-type spec` there.";
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("apply-with-worktree", location) {
            let inside = section(&rendering, "### P6. Work inside the worktree from here on", "Implement tasks from a Speclink change.");
            match location {
                SpecLocation::InCheckout => assert_has(
                    &rendering,
                    inside,
                    &[rule, "stops at the day the worktree was created", "The requirement is no longer there → treat it as a target that does not exist."],
                ),
                SpecLocation::Elsewhere => assert_lacks(&rendering, inside, &["Step 3e"]),
            }
        }
    }
}

// --- one answer for the closing: quality stamps, archives and commits ---

/// The step of quality that ends a round with the question, its options included.
fn quality_pause(rendering: &Rendering) -> &str {
    section(rendering, "4. **Stop and ask", "5. **Fix exactly what was chosen**")
}

/// quality-skill「收尾一次做完蓋章、封存與提交」: three cases and then the table decide which
/// closing options a clean round offers; before the question the main checkout runs the
/// three pre-archive checks without asking their questions, one sentence says why an option
/// is missing, and the plan and the message are on screen as they will be after the closing,
/// file by file.
#[test]
fn quality_offers_one_answer_for_the_closing() {
    let rows = [
        "| main checkout | none | no | **Stamp, archive and commit**; **Go to the closing stamps** |",
        "| main checkout | none | yes | **Go to the closing stamps** only |",
        "| main checkout | some | either | **Go to the closing stamps** only |",
        "| linked worktree | none | not run | **Stamp and commit**; **Go to the closing stamps** |",
        "| linked worktree | some | not run | **Go to the closing stamps** only |",
    ];
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("quality", location) {
            let pause = quality_pause(&rendering);
            let closing = pause.find("**One answer for the whole closing.**").unwrap_or_else(|| panic!("{rendering}: the pause has no one-answer closing\n{pause}"));
            let closing = &pause[closing..];
            let stamps_only = [
                "Three cases leave **Go to the closing stamps** alone, whatever the table says",
                "- There is no git checkout of the code.",
                "- The closing would leave no file to commit",
                "- The run is in a linked worktree on another branch than `speclink/<change-name>`",
            ];
            assert_eq!(out_of_order(closing, &stamps_only), None, "{rendering}: what comes before the table\n{closing}");
            assert_eq!(out_of_order(closing, &rows), None, "{rendering}: the five cases, in order\n{closing}");
            let before_the_question = [
                "Do this before the question:",
                "In the main checkout, run the three checks of step 7a in",
                "**7a-i. Incomplete task handling**",
                "**7a-ii. Delta spec completeness check**",
                "**7a-ii-b. Plan order hint**",
                "put none of their questions to the user",
                "say why in one sentence: name the open `[M]` tasks, what a check found",
                "or which of the three cases applies",
                "output both in full as visible text",
                "as they will be after the closing",
            ];
            assert_eq!(out_of_order(closing, &before_the_question), None, "{rendering}: check, give the reason, show the plan\n{closing}");
            assert_has(
                &rendering,
                closing,
                &[
                    // The list names each file, and holds every file a stamp covers.
                    "`git -c core.quotepath=false status --porcelain --untracked-files=all`",
                    "every file in the `scope` of any round of either ticket",
                    "every file that the fixes of this run changed",
                    "also when the evidence record does not hold them",
                    "commits the files shown and no other file, not even one that is already staged",
                    "nothing is asked in between unless the files come out different",
                    "nothing is pushed",
                    // What the stamps-only option says about reservations and CI goes for these too.
                    "the reservation note and the CI note of **Go to the closing stamps**",
                ],
            );
            // The option keeps its meaning: only the stamps.
            assert_has(&rendering, pause, &["- **Go to the closing stamps** — offer this option ONLY when both stations' must-fix sets are empty"]);
            assert_has(&rendering, pause, &["**go to the closing stamps**, **stamp, archive and commit** and **stamp and commit** jump to step 7"]);
            // A question tool with a limit on its options: which ones move into the text.
            let too_many = [
                "The question tool takes fewer options than the menu holds → name options in the question's text instead",
                "**Fix a selection** (the user types which findings), then **Fix nothing and stop**",
                "An option that commits and **Go to the closing stamps** always stay options",
            ];
            assert_eq!(out_of_order(pause, &too_many), None, "{rendering}: more options than the tool takes\n{pause}");

            let folder = [
                "delete its two tickets",
                "a ticket that git never tracked leaves no line",
                "The change folder moves into the archive",
                "`<date>-<change-name>`",
                "each name in `deltaCapabilities`",
                "The record of each source discussion",
                // Without `--detail` the list leaves the field out.
                "`fromDiscussions` of the change's entry in `speclink list --json --detail`",
                "no other active change names it in its `fromDiscussions`",
            ];
            let server = ["The stamps and the archive happen on the Server", "the plan lists code files only and says so"];
            let (has, lacks): (&[&str], &[&str]) = match location {
                SpecLocation::InCheckout => (&folder, &server),
                SpecLocation::Elsewhere => (&server, &folder),
            };
            assert_has(&rendering, closing, has);
            assert_lacks(&rendering, closing, lacks);
        }
    }
}

/// Same requirement, the steps after the answer: the stamps-only answer keeps its
/// recommendation; the others archive (main checkout only), compare what is uncommitted
/// with what was shown, and commit or ask again. A failure ends the closing with nothing
/// undone, and nothing is pushed.
#[test]
fn quality_closes_with_the_steps_of_the_chosen_option() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("quality", location) {
            let step = section(&rendering, "8. **After the stamps**", "**Resuming after an interrupted session**");
            let stamps_only = section(&rendering, "The answer was **Go to the closing stamps**", "The answer was an option that commits");
            assert_has(&rendering, stamps_only, &["recommend", "leave the run to the user", "When the change still carries unchecked `[M]` manual tasks, the recommendation says so"]);
            let chain = [
                "The answer was an option that commits → go on without another question",
                "hands that confirmation over",
                "**Stamp, archive and commit** → archive the change by step 7a",
                "**Stamp and commit** → skip this step",
                "Stage and commit by steps 8 to 10",
                "Step 7 there compares the uncommitted files with what step 4 showed, once",
                "commit only after the answer, and ask nothing more about that content",
                "say that it is not pushed",
                "report the message word for word, run none of the steps after it, and undo nothing that is done",
                "- A stamp is refused → no archive and no commit",
                "- The archive is refused → no commit; the stamps stay",
                "the archive stays. List the files that are not committed yet",
                "show the command of step 9 of",
            ];
            assert_eq!(out_of_order(step, &chain), None, "{rendering}: archive, compare, commit, and what a failure stops\n{step}");

            let guardrails = section(&rendering, "**Guardrails**", "## Next steps");
            assert_has(&rendering, guardrails, &["only where step 4 allows it", "went back to the user (step 8)", "nothing was pushed"]);
            let next = &rendering.content[rendering.content.find("## Next steps").unwrap()..];
            assert_has(
                &rendering,
                next,
                &["The one exception is an option of step 4 that commits", "**Stamp, archive and commit** ran →", "not pushed", "**Stamp and commit** ran →"],
            );
            // The archive is suggested only while it has not run.
            assert_eq!(next.matches("- Only the stamps landed").count(), 2, "{rendering}: main checkout and worktree\n{next}");
            assert_lacks(&rendering, next, &["- Both stamps landed"]);
        }
    }
}

/// commit-skill「commit 確認閘門所見即所簽」Scenario「品質關卡轉交的確認」「轉交後內容不同」:
/// a confirmation handed over by quality is not asked for again, and its message is kept;
/// other files bring the question back, once. Run directly, the skill
/// keeps its options and its second confirmation word for word. Either way the commit holds
/// the confirmed files alone (Scenario「先前已暫存的檔案不被帶進提交」).
#[test]
fn commit_takes_a_confirmation_handed_over_by_quality() {
    for location in SpecLocation::BOTH {
        for rendering in rendered_with_codex("commit", location) {
            let step = section(&rendering, "7. **User confirmation**", "7a. **Archive sub-flow**");
            let from = step.find("**A confirmation handed over by").unwrap_or_else(|| panic!("{rendering}: step 7 takes no handed-over confirmation\n{step}"));
            let (direct, handed_over) = step.split_at(from);
            assert_has(
                &rendering,
                handed_over,
                &[
                    "the user's choice of **Stamp, archive and commit** or **Stamp and commit** is the confirmation of this step. Do not ask again.",
                    "counts as \"Archive first, then commit together\": go to step 7a",
                    "**Stamp and commit** goes to step 8",
                    "Keep the message shown there word for word",
                    "Compare once, before anything is staged: after the archive in step 7a-iii, else right here",
                    "`git -c core.quotepath=false status --porcelain --untracked-files=all`",
                    "A file more or a file less → display the updated plan and message (step 6) and ask for confirmation",
                    "change the message only when the different files make it wrong",
                    "do not ask about the same content again",
                    "The user started this skill directly → nothing was handed over, and the question above is asked",
                ],
            );
            let options = [
                "Only after the commit plan and commit message from step 6 are visible in the conversation, use the **AskUserQuestion tool** to ask the user how to proceed.",
                "- **Commit as shown**: Proceed with the displayed files and the displayed commit message",
                "- **Include all dirty files**: Add all unrelated files to the commit as well",
                "- **Customize**: Let the user add or remove specific files from the commit set, or edit the commit message",
                "- **Archive first, then commit together**: Run archive before committing",
                "- Proceed to step 7a (Archive sub-flow) before continuing to step 8",
            ];
            assert_eq!(out_of_order(direct, &options), None, "{rendering}: the direct run keeps its question\n{direct}");

            let archive = section(&rendering, "**7a-iii. Archive execution, re-display, and re-confirmation**", "8. **Selective staging**");
            assert_has(
                &rendering,
                archive,
                &[
                    "5. Use the **AskUserQuestion tool** again to confirm the updated plan and message (the archive option is no longer offered). Only continue to step 8 after this re-confirmation.",
                    "stands in for this question when the comparison of step 7 finds no difference; when it finds one, ask.",
                    "and so does a message handed over by",
                    "the latter unless the different files make it wrong (step 7)",
                ],
            );
            let commit = section(&rendering, "9. **Commit**", "9a. **Report the landing**");
            // A path that git does not know makes `git commit -- <path>` fail, so the paths come
            // from the index, and they are named only when the index holds another file.
            let staged = [
                "`git -c core.quotepath=false diff --cached --name-only --no-renames`",
                "Every file on the list is confirmed → `git commit -m \"<message>\"`",
                "The list also holds a file that is not confirmed → name the confirmed files of the list",
                "`git commit -m \"<message>\" -- <file1> <file2> ...`",
                "stays staged and out of the commit",
                "git refuses this form → report its message and stop",
            ];
            assert_eq!(out_of_order(commit, &staged), None, "{rendering}: what the commit holds\n{commit}");
            let staging = section(&rendering, "8. **Selective staging**", "9. **Commit**");
            assert_has(&rendering, staging, &["its removal is already staged: go on with the next file"]);
            let guardrails = &rendering.content[rendering.content.rfind("**Guardrails**").unwrap()..];
            assert_has(&rendering, guardrails, &["counted only for the files and the message shown there"]);
        }
    }
}

/// quality names the steps of commit by number and title, and commit names quality's
/// options: each name must stand in both files, so an edit to one cannot leave the other
/// pointing at nothing.
#[test]
fn quality_and_commit_name_each_others_steps_and_options() {
    for location in SpecLocation::BOTH {
        let pairs = rendered_with_codex("quality", location).into_iter().zip(rendered_with_codex("commit", location));
        for (quality, commit) in pairs {
            for title in ["**7a-i. Incomplete task handling**", "**7a-ii. Delta spec completeness check**", "**7a-ii-b. Plan order hint**"] {
                assert_has(&quality, &quality.content, &[title]);
                assert_has(&commit, &commit.content, &[title]);
            }
            // "steps 2 to 6", "step 7a" and "steps 8 to 10" of the closing.
            assert_has(&quality, &quality.content, &["by steps 2 to 6 of", "by step 7a of", "by steps 8 to 10 of"]);
            let steps = [
                "\n2. **Read the evidence record**",
                "\n5. **Generate commit message**",
                "\n6. **Display commit plan and message**",
                "\n7. **User confirmation**",
                "\n7a. **Archive sub-flow**",
                "**7a-iii. Archive execution",
                "\n8. **Selective staging**",
                "\n9. **Commit**",
                "\n10. **Show result**",
            ];
            assert_eq!(out_of_order(&commit.content, &steps), None, "{commit}: the steps quality points at");
            for option in ["**Stamp, archive and commit**", "**Stamp and commit**"] {
                assert_has(&quality, quality_pause(&quality), &[option]);
                assert_has(&commit, &commit.content, &[option]);
            }
        }
    }
}
