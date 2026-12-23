//! Mechanical guards for the skill sources under `assets/skills/` (skill-authoring
//! spec「寫法規範的機械守門」). Six checks run on every `.md` source: line count,
//! the emphasis-word cap, no history in prose, a fallback for tool-dependent
//! capabilities, no hard-coded skill references or `--agent` values (those must
//! go through the render markers so every tool gets its own spelling), and spec-folder
//! paths only inside the block that is rendered when the spec folder is in the checkout.
//!
//! Three parts follow. The first pins the shared conversation paragraphs. The second checks
//! what four skills say to the user — the conversation examples of discuss, and the closing
//! summaries and asks of propose, ingest and archive. The third checks that a skill's
//! instructions agree with the engine and with the rest of the same skill. The last two read
//! the rendered skill files through the helpers of `render_golden`; a check on a sentence
//! that no rendering changes may read the source itself.

use crate::{assert_has, assert_lacks};
use regex::Regex;
use speclink_core::config::Invocation;
use speclink_core::skills::{self, RenderTarget, SpecLocation};

/// The spec every failure message points the reader to.
const SPEC_REF: &str = "skill-authoring 規格『技能原稿的跨模型寫法規範』";

/// Emphasis-word cap per source. A new source must be registered here; raising a
/// cap is a deliberate edit to this table.
const EMPHASIS_CAPS: &[(&str, usize)] = &[
    ("analyze.md", 1),
    ("apply-worktree-post.md", 4),
    ("apply-worktree-pre.md", 21),
    ("apply.md", 8),
    ("archive.md", 4),
    ("artifact-write-back.md", 0),
    ("audit.md", 1),
    ("baseline.md", 8),
    ("clarify.md", 4),
    ("commit.md", 6),
    ("config.md", 4),
    ("conversation-language.md", 0),
    ("discuss.md", 5),
    ("drift.md", 2),
    ("improve.md", 2),
    ("ingest.md", 10),
    ("lookup.md", 1),
    ("manual.md", 5),
    ("propose.md", 6),
    ("quality.md", 3),
    ("review-intro.md", 1),
    ("review.md", 19),
    ("station-shared.md", 0),
    ("sync.md", 5),
    ("tdd.md", 4),
    ("trace.md", 3),
    ("verify-intro.md", 1),
    ("verify.md", 20),
    ("worktree-merge.md", 18),
];

/// The internal skills: taken through `instructions --skill`, never rendered into a
/// skill file, so the sixth check has nothing to protect in them.
const INTERNAL_SOURCES: [&str; 3] = ["sync.md", "clarify.md", "tdd.md"];

/// The sources the sixth check skips, each with its reason: the skills that write into
/// the spec folder ([`crate::SPEC_FOLDER_WRITERS`]) and the internal skills. The table
/// is closed: a source that is not in it is checked.
fn spec_path_exempt() -> Vec<(String, &'static str)> {
    let writers = crate::SPEC_FOLDER_WRITERS.iter().map(|(skill, reason)| (format!("{skill}.md"), *reason));
    let internal = INTERNAL_SOURCES.map(|source| {
        (source.to_string(), "internal skill: taken through `instructions --skill`, never rendered into a skill file")
    });
    writers.chain(internal).collect()
}

/// The lines that name a spec-folder file and stay when the spec folder is not in the
/// checkout — everything outside a `{{#SPEC_IN_CHECKOUT}}` block — as (line, spelling).
/// The renderer decides what stays; a malformed block is its to report ([`block_error`]).
fn spec_paths_outside_blocks(name: &str, text: &str) -> Vec<(String, &'static str)> {
    let Ok(kept) = skills::resolve_blocks(name, text, SpecLocation::Elsewhere) else {
        return Vec::new();
    };
    let words: Vec<&str> = std::iter::once("{{SPEC_DIR}}").chain(crate::SPEC_FOLDER_FILE_NAMES).collect();
    kept.lines()
        .flat_map(|line| {
            words.iter().filter(move |word| line.contains(**word)).map(move |word| (line.trim().to_string(), *word))
        })
        .collect()
}

/// The renderer's own verdict on the source's conditional blocks.
fn block_error(name: &str, text: &str) -> Option<String> {
    skills::resolve_blocks(name, text, SpecLocation::InCheckout).err().map(|err| err.to_string())
}

/// Lines that name the block condition and still reach a rendering — a misspelt marker
/// (`{{ #SPEC_IN_CHECKOUT}}`) is plain text to the renderer, and both sides of the block
/// would then be rendered.
fn misspelt_markers(name: &str, text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for location in SpecLocation::BOTH {
        let kept = skills::resolve_blocks(name, text, location).unwrap_or_default();
        for line in kept.lines().filter(|line| line.to_ascii_uppercase().contains("SPEC_IN_CHECKOUT")) {
            if !lines.iter().any(|seen| seen == line.trim()) {
                lines.push(line.trim().to_string());
            }
        }
    }
    lines
}

/// A spec-folder path written with the folder's name instead of `{{SPEC_DIR}}` — it
/// would pass the placeholder check and name a folder the project may not use.
fn hardcoded_spec_paths(text: &str) -> Vec<String> {
    Regex::new(r"(?:^|[^.\w/-])((?:speclink|openspec)/(?:changes|specs|discussions|manual|LANGUAGE\.md|config\.yaml))")
        .unwrap()
        .captures_iter(text)
        .map(|caps| caps[1].to_string())
        .collect()
}

fn line_count(text: &str) -> usize {
    text.lines().count()
}

fn emphasis_count(text: &str) -> usize {
    Regex::new(r"\b(MUST|NEVER|SHALL|ALWAYS|IMPORTANT|CRITICAL|STOP|NOT)\b")
        .unwrap()
        .find_iter(text)
        .count()
}

/// The text with fenced code blocks and inline code removed: a timestamp that
/// demonstrates a format lives there and is not history.
fn prose(text: &str) -> String {
    let inline_code = Regex::new(r"``[^`\n]*?``|`[^`\n]*`").unwrap();
    let mut kept = String::new();
    for (_, line) in crate::lines_outside_fences(text) {
        kept.push_str(&inline_code.replace_all(line.trim_end_matches(['\n', '\r']), ""));
        kept.push('\n');
    }
    kept
}

fn history_hits(text: &str) -> Vec<String> {
    // 以「不接數字」為界而不用 \b：緊貼中文（於2026-08-10加入）或帶時間的日期也要抓到。
    let date = Regex::new(r"(?:^|[^0-9])(\d{4}-\d{2}-\d{2})(?:[^0-9]|$)").unwrap();
    let decision = Regex::new(r"design D\d+|design 決策").unwrap();
    let prose = prose(text);
    let mut hits: Vec<String> = date
        .captures_iter(&prose)
        .map(|caps| caps[1].to_string())
        .collect();
    hits.extend(decision.find_iter(text).map(|hit| hit.as_str().to_string()));
    hits
}

fn missing_fallbacks(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    let mut missing = Vec::new();
    if text.contains("AskUserQuestion") && !lower.contains("plain text") {
        missing.push("用到 AskUserQuestion，卻沒寫工具不可用時改以 plain text 詢問並等待回覆");
    }
    let spawns = ["sub-agent", "subagent", "agent tool"]
        .iter()
        .any(|word| lower.contains(word));
    let fallback = ["cannot spawn", "can't spawn"]
        .iter()
        .any(|word| lower.contains(word));
    if spawns && !fallback {
        missing.push("用到子代理，卻沒寫不能開子代理（cannot spawn）時由主執行緒自己執行");
    }
    missing
}

fn hardcoded_references(text: &str) -> Vec<String> {
    let slash = crate::slash_skill_reference();
    // `$speclink-` 在原稿裡沒有正當用途，後面接什麼都算（含 `$speclink-<名稱>`）。
    let dollar = Regex::new(r"\$speclink-[^\s`]*").unwrap();
    let agent_value = Regex::new(r"--agent (?:claude|codex|copilot|pi|cursor)\b").unwrap();
    let mut hits: Vec<String> = Vec::new();
    for line in text.lines() {
        hits.extend(slash.captures_iter(line).map(|caps| caps[1].to_string()));
        hits.extend(dollar.find_iter(line).map(|hit| hit.as_str().to_string()));
        hits.extend(
            agent_value
                .find_iter(line)
                .map(|hit| hit.as_str().to_string()),
        );
    }
    hits
}

/// Every violation of one source, each message naming the file, the check and [`SPEC_REF`].
/// `exempt` is the sixth check's table ([`spec_path_exempt`] in the real scan).
fn violations(name: &str, text: &str, caps: &[(&str, usize)], exempt: &[(String, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    let lines = line_count(text);
    if lines > 500 {
        found.push(format!("{name}：行數 {lines} 超過 500（{SPEC_REF}）"));
    }
    let emphasis = emphasis_count(text);
    match caps.iter().find(|(file, _)| *file == name) {
        Some((_, cap)) if emphasis > *cap => {
            found.push(format!("{name}：強調字上限 {cap}，實際 {emphasis}（{SPEC_REF}）"))
        }
        Some(_) => {}
        None => found.push(format!(
            "{name}：強調字上限沒有登記，請在 EMPHASIS_CAPS 登記這份原稿的上限（目前 {emphasis} 個；{SPEC_REF}）"
        )),
    }
    for hit in history_hits(text) {
        found.push(format!("{name}：不寫歷史，命中 `{hit}`（{SPEC_REF}）"));
    }
    for missing in missing_fallbacks(text) {
        found.push(format!("{name}：工具退路，{missing}（{SPEC_REF}）"));
    }
    for hit in hardcoded_references(text) {
        found.push(format!(
            "{name}：渲染記號，命中寫死的 `{hit}`；技能引用寫成 /speclink:<名稱>、--agent 的值寫成 {{{{TOOL}}}}（{SPEC_REF}）"
        ));
    }
    if let Some(error) = block_error(name, text) {
        found.push(format!("{name}：規格路徑只在條件區塊裡，條件區塊寫壞了：{error}（{SPEC_REF}）"));
    }
    for line in misspelt_markers(name, text) {
        found.push(format!(
            "{name}：規格路徑只在條件區塊裡，這一行提到 SPEC_IN_CHECKOUT 卻不是區塊記號：`{line}`；記號要獨佔一行，寫成 {{{{#SPEC_IN_CHECKOUT}}}}、{{{{^SPEC_IN_CHECKOUT}}}} 或 {{{{/SPEC_IN_CHECKOUT}}}}（{SPEC_REF}）"
        ));
    }
    if !exempt.iter().any(|(file, _)| file == name) {
        for hit in hardcoded_spec_paths(text) {
            found.push(format!(
                "{name}：規格路徑只在條件區塊裡，命中寫死的 `{hit}`；規格資料夾寫成 {{{{SPEC_DIR}}}} 並放進 {{{{#SPEC_IN_CHECKOUT}}}} 區塊（{SPEC_REF}）"
            ));
        }
        for (line, word) in spec_paths_outside_blocks(name, text) {
            found.push(format!(
                "{name}：規格路徑只在條件區塊裡，`{word}` 在 {{{{#SPEC_IN_CHECKOUT}}}} 區塊之外：`{line}`；讀寫改用動詞，git 步驟與顯示路徑的句子放進區塊（{SPEC_REF}）"
            ));
        }
    }
    found
}

/// Spec Example「強調字的計次」.
#[test]
fn emphasis_count_matches_the_spec_examples() {
    assert_eq!(emphasis_count("Do NOT stop here"), 1);
    assert_eq!(emphasis_count("This is not optional"), 0);
    assert_eq!(emphasis_count("See the NOTE below"), 0);
    assert_eq!(emphasis_count("STOP and ask. NEVER guess."), 2);
}

#[test]
fn line_count_is_the_same_for_lf_and_crlf() {
    let lf = "one\ntwo\nthree\n";
    let crlf = "one\r\ntwo\r\nthree\r\n";
    assert_eq!(line_count(lf), 3);
    assert_eq!(line_count(crlf), 3);
}

#[test]
fn a_source_over_500_lines_fails_with_its_line_count() {
    let text = "line\n".repeat(501);
    let found = violations("long.md", &text, &[("long.md", 0)], &[]);
    assert!(
        found.iter().any(|v| v.contains("long.md")
            && v.contains("行數")
            && v.contains("501")
            && v.contains(SPEC_REF)),
        "{found:?}"
    );
}

#[test]
fn emphasis_over_the_cap_fails_with_cap_and_count() {
    let found = violations(
        "review.md",
        "MUST do this. NEVER that.\n",
        &[("review.md", 1)],
        &[],
    );
    assert!(
        found.iter().any(|v| v.contains("review.md")
            && v.contains("強調字上限")
            && v.contains("上限 1")
            && v.contains("實際 2")
            && v.contains(SPEC_REF)),
        "{found:?}"
    );
    assert!(violations("review.md", "MUST do this.\n", &[("review.md", 2)], &[]).is_empty());
}

#[test]
fn dates_in_code_do_not_count_as_history() {
    let fenced = "Example:\n\n```\ngenerated: 2026-09-05T23:31:00+08:00\n```\n\nThe stamp is `2026-09-05` here.\n";
    assert!(
        history_hits(fenced).is_empty(),
        "{:?}",
        history_hits(fenced)
    );
    let indented = "1. Step\n\n   ```yaml\n   updated: 2026-09-05\n   ```\n";
    assert!(
        history_hits(indented).is_empty(),
        "{:?}",
        history_hits(indented)
    );
}

#[test]
fn dates_and_design_decision_ids_in_prose_are_history() {
    assert_eq!(
        history_hits("此規則於 2026-08-10 加入"),
        vec!["2026-08-10".to_string()]
    );
    assert_eq!(
        history_hits("see design D3 for why"),
        vec!["design D3".to_string()]
    );
    assert_eq!(
        history_hits("依 design 決策而定"),
        vec!["design 決策".to_string()]
    );
    // 緊貼中文或帶時間的日期也算。
    assert_eq!(
        history_hits("於2026-08-10加入"),
        vec!["2026-08-10".to_string()]
    );
    assert_eq!(
        history_hits("updated at 2026-08-10T10:00"),
        vec!["2026-08-10".to_string()]
    );
    let found = violations("x.md", "此規則於 2026-08-10 加入\n", &[("x.md", 0)], &[]);
    assert!(
        found
            .iter()
            .any(|v| v.contains("x.md") && v.contains("不寫歷史") && v.contains("2026-08-10")),
        "{found:?}"
    );
}

#[test]
fn ask_user_question_needs_a_plain_text_fallback() {
    assert!(!missing_fallbacks("Use the **AskUserQuestion tool**.").is_empty());
    assert!(missing_fallbacks(
        "Use the AskUserQuestion tool; if it is unavailable, ask as Plain Text."
    )
    .is_empty());
    let found = violations("x.md", "Use the AskUserQuestion tool.\n", &[("x.md", 0)], &[]);
    assert!(
        found
            .iter()
            .any(|v| v.contains("x.md") && v.contains("工具退路")),
        "{found:?}"
    );
}

#[test]
fn sub_agents_need_a_cannot_spawn_fallback() {
    assert!(!missing_fallbacks("Launch two sub-agents in parallel.").is_empty());
    assert!(missing_fallbacks(
        "Launch two sub-agents; if you cannot spawn them, run both passes yourself."
    )
    .is_empty());
    assert!(missing_fallbacks(
        "Use the Agent tool; if you can't spawn one, run the pass yourself."
    )
    .is_empty());
    // 「inline」這個字不算退路：無關的句子也會含它。
    assert!(!missing_fallbacks("Use the Agent tool, or run the pass inline.").is_empty());
    assert!(
        !missing_fallbacks("Launch a sub-agent. Inline back until a real need shows.").is_empty()
    );
}

#[test]
fn hardcoded_references_are_found_but_skill_paths_are_not() {
    assert_eq!(
        hardcoded_references("run `/speclink-apply <name>`"),
        vec!["/speclink-apply".to_string()]
    );
    assert_eq!(
        hardcoded_references("then $speclink-apply"),
        vec!["$speclink-apply".to_string()]
    );
    assert_eq!(
        hardcoded_references("then $speclink-<name>"),
        vec!["$speclink-<name>".to_string()]
    );
    assert_eq!(
        hardcoded_references("speclink review stamp x --agent codex"),
        vec!["--agent codex".to_string()]
    );
    // Scenario「寫死的 pi 或 cursor agent 值」。
    assert_eq!(
        hardcoded_references("speclink review stamp x --agent cursor"),
        vec!["--agent cursor".to_string()]
    );
    assert_eq!(
        hardcoded_references("speclink new change a --agent pi"),
        vec!["--agent pi".to_string()]
    );
    assert!(hardcoded_references("see .claude/skills/speclink-propose/SKILL.md").is_empty());
    assert!(hardcoded_references("run `/speclink:apply <name>` with --agent {{TOOL}}").is_empty());
    let found = violations("x.md", "run `/speclink-apply <name>`\n", &[("x.md", 0)], &[]);
    assert!(
        found
            .iter()
            .any(|v| v.contains("x.md") && v.contains("渲染記號") && v.contains("/speclink-apply")),
        "{found:?}"
    );
}

#[test]
fn an_unregistered_source_is_asked_to_register() {
    let found = violations("example.md", "plain text\n", &[("other.md", 0)], &[]);
    assert!(
        found
            .iter()
            .any(|v| v.contains("example.md") && v.contains("EMPHASIS_CAPS")),
        "{found:?}"
    );
}

/// Scenario「區塊外的規格路徑」「區塊內的規格路徑通過」: each of the three spellings fails
/// outside the block — also inside the block for the other case — and passes inside it.
#[test]
fn spec_paths_are_allowed_only_in_the_in_checkout_block() {
    let inside = "{{#SPEC_IN_CHECKOUT}}\ngit add \"{{SPEC_DIR}}changes/<name>\"\nIt carries `.evidence.json` and `.meta.yaml`.\n{{/SPEC_IN_CHECKOUT}}\n";
    assert!(violations("x.md", inside, &[("x.md", 0)], &[]).is_empty());

    let outside = "Read `{{SPEC_DIR}}changes/<name>/tasks.md`.\n";
    let found = violations("x.md", outside, &[("x.md", 0)], &[]);
    assert!(
        found.iter().any(|v| v.contains("x.md")
            && v.contains("規格路徑只在條件區塊裡")
            && v.contains("Read `{{SPEC_DIR}}changes/<name>/tasks.md`.")
            && v.contains(SPEC_REF)),
        "{found:?}"
    );

    let other_case = "{{^SPEC_IN_CHECKOUT}}\nSee `.evidence.json`.\n{{/SPEC_IN_CHECKOUT}}\nAnd `.meta.yaml`.\n";
    assert_eq!(
        spec_paths_outside_blocks("x.md", other_case),
        vec![("See `.evidence.json`.".to_string(), ".evidence.json"), ("And `.meta.yaml`.".to_string(), ".meta.yaml")]
    );
}

/// Scenario「豁免的原稿不受第六項檢查」: a listed source passes; the table is closed, so
/// the same text under another name fails.
#[test]
fn an_exempt_source_skips_the_spec_path_check() {
    let text = "Write `{{SPEC_DIR}}specs/<capability>/spec.md`.\n";
    let exempt = [("baseline.md".to_string(), "writes the canonical specs")];
    assert!(violations("baseline.md", text, &[("baseline.md", 0)], &exempt).is_empty());
    assert!(!violations("other.md", text, &[("other.md", 0)], &exempt).is_empty());
}

/// The exemption table names real sources and gives each a reason.
#[test]
fn the_exemption_table_is_closed_and_reasoned() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills");
    let exempt = spec_path_exempt();
    assert_eq!(exempt.len(), crate::SPEC_FOLDER_WRITERS.len() + INTERNAL_SOURCES.len());
    for (file, reason) in exempt {
        assert!(dir.join(&file).is_file(), "{file} is exempt but is not a source");
        assert!(reason.len() > 20, "{file} needs a reason");
    }
}

/// A malformed conditional block fails the scan with the renderer's file and line.
#[test]
fn a_malformed_block_fails_with_its_file_and_line() {
    let found = violations("x.md", "a\n{{#SPEC_IN_CHECKOUT}}\nb\n", &[("x.md", 0)], &[]);
    assert!(found.iter().any(|v| v.contains("條件區塊寫壞了") && v.contains("x.md:2:")), "{found:?}");
}

/// A misspelt marker fails the scan. The renderer takes a stray space before the sigil
/// or a single brace for plain text — both sides of the block would be rendered — so
/// the line is reported as it stands; a wrong name after the sigil is a render error.
#[test]
fn a_misspelt_block_marker_fails() {
    for marker in ["{{ #SPEC_IN_CHECKOUT}}", "{#SPEC_IN_CHECKOUT}"] {
        let text = format!("a\n{marker}\nb\n");
        let found = violations("x.md", &text, &[("x.md", 0)], &[]);
        assert!(found.iter().any(|v| v.contains("不是區塊記號") && v.contains(marker)), "{marker}: {found:?}");
    }
    for marker in ["{{#SPEC_IN_CHECKOUT }}", "{{#spec_in_checkout}}"] {
        let text = format!("a\n{marker}\nb\n");
        let found = violations("x.md", &text, &[("x.md", 0)], &[]);
        assert!(found.iter().any(|v| v.contains("條件區塊寫壞了") && v.contains("x.md:2:")), "{marker}: {found:?}");
    }
    assert!(misspelt_markers("x.md", "  {{#SPEC_IN_CHECKOUT}}\nx\n  {{/SPEC_IN_CHECKOUT}}\n").is_empty());
}

/// The spec folder's name written out instead of `{{SPEC_DIR}}` fails the scan; the work
/// directory `.speclink/`, a `speclink/<change>` branch and a skill directory do not.
#[test]
fn a_hardcoded_spec_folder_path_fails() {
    assert_eq!(hardcoded_spec_paths("Read `speclink/changes/<name>/tasks.md`."), vec!["speclink/changes".to_string()]);
    assert_eq!(hardcoded_spec_paths("under openspec/specs/"), vec!["openspec/specs".to_string()]);
    for legal in [
        "the snapshots in `.speclink/review-scopes/<change>/`",
        "branch `speclink/<change-name>`",
        "see .claude/skills/speclink-propose/SKILL.md",
        "`docs/specs/specs/auth/spec.md`",
    ] {
        assert!(hardcoded_spec_paths(legal).is_empty(), "{legal}");
    }
    let found = violations("x.md", "Read `speclink/changes/<name>/tasks.md`.\n", &[("x.md", 0)], &[]);
    assert!(found.iter().any(|v| v.contains("寫死的 `speclink/changes`")), "{found:?}");
}

/// The real scan: every source under assets/skills/, in file-name order.
#[test]
fn every_skill_source_follows_the_authoring_rules() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md"))
        .collect();
    names.sort();
    let exempt = spec_path_exempt();
    let found: Vec<String> = names
        .iter()
        .flat_map(|name| {
            violations(
                name,
                &std::fs::read_to_string(dir.join(name)).unwrap(),
                EMPHASIS_CAPS,
                &exempt,
            )
        })
        .collect();
    assert!(found.is_empty(), "\n{}", found.join("\n"));
}

// --- the shared conversation paragraphs (skill-authoring「技能共用的對話語言段落」) ---

// The two openings, and the check that a raw skill body carries neither paragraph, live
// in render_golden.rs beside the rendered-position checks.
use super::render_golden::{CONVERSATION_LANGUAGE_OPENING as LANGUAGE_OPENING, CONVERSATION_WORDING_OPENING as WORDING_OPENING};

/// The paragraphs of the shared source, split on blank lines.
fn conversation_paragraphs() -> Vec<String> {
    let source = include_str!("../../assets/skills/conversation-language.md").replace("\r\n", "\n");
    source.trim().split("\n\n").map(str::to_string).collect()
}

/// The first needle of `needles` that is missing from `text` or out of order.
fn out_of_order<'a>(text: &str, needles: &[&'a str]) -> Option<&'a str> {
    let mut from = 0;
    for needle in needles {
        match text[from..].find(needle) {
            Some(at) => from += at + needle.len(),
            None => return Some(needle),
        }
    }
    None
}

#[test]
fn the_shared_source_is_the_language_paragraph_then_the_wording_paragraph() {
    let paragraphs = conversation_paragraphs();
    assert_eq!(paragraphs.len(), 2, "two paragraphs with one blank line between them: {paragraphs:#?}");
    assert!(paragraphs[0].starts_with(LANGUAGE_OPENING), "{}", paragraphs[0]);
    assert!(paragraphs[1].starts_with(WORDING_OPENING), "{}", paragraphs[1]);
    // The cap table above holds this source at 0 emphasis words; both paragraphs count.
    assert_eq!(EMPHASIS_CAPS.iter().find(|(name, _)| *name == "conversation-language.md"), Some(&("conversation-language.md", 0)));
}

#[test]
fn the_wording_paragraph_states_its_seven_points_in_order() {
    let paragraphs = conversation_paragraphs();
    let wording = paragraphs.get(1).expect("the wording paragraph");
    let points = [
        // 1. read the effective value once, before the first message
        "before your first message to the user, run `speclink workflow-config conversation` once",
        "`plain` or `technical`",
        // 2. the fallback
        "If the command fails, use `plain` and carry on",
        // 3. what the user says wins, for this conversation only
        "that wins for this conversation and changes no setting",
        // 4. plain: no names from inside the program
        "With `plain`",
        "function, type, hook and callback names, file paths, and markup or tag syntax",
        // 5. the names that plain keeps
        "when the user has to type it",
        "when it is on screen",
        "when the user said it first",
        "a file the user has to open themselves",
        // 6. technical
        "With `technical`, use the program's names",
        // 7. scope: only what is said to the user
        "This governs only what you say to the user",
        "Documents, records, tickets and artifacts are written as their steps say",
        // plain keeps the exact names out of what is said, not out of what is written
        "With `plain`, the names you leave out of what you say still go into them",
        "wherever a step asks for evidence or a location, write the file path, the function name or the line",
        "`plain` never drops a question or a reported fact",
    ];
    assert_eq!(out_of_order(wording, &points), None, "{wording}");
}

// --- what the skills say to the user: the examples follow the conversation wording ---

use super::render_golden::{
    read_generated, section_between, skill_for_both_tools, workspace_for, worktree_skill_for_both_tools,
};
use super::skill_verbization::harness;
use speclink_core::skills::Tool;

/// Spellings that only the program knows, found in a piece of conversation: a file path,
/// a file extension, a function call, a path into a module, or a name in a code span.
fn internal_names(text: &str) -> Vec<String> {
    [
        r"[\w.-]+/[\w./-]+",
        r"\w\.(?:rs|ts|tsx|js|jsx|svelte|vue|py|go|md|json|ya?ml|toml|css|html)\b",
        r"\w+\(\)|\w+::\w+",
        r"`[^`\n]+`",
    ]
    .iter()
    .flat_map(|pattern| Regex::new(pattern).unwrap().find_iter(text).map(|hit| hit.as_str().to_string()).collect::<Vec<_>>())
    .collect()
}

#[test]
fn internal_names_finds_paths_extensions_calls_and_code_spans() {
    assert_eq!(internal_names("existing search commands are in src-tauri/src/commands/search.rs").len(), 2);
    assert_eq!(internal_names("current search scoring is in search.rs:calculate_score()"), vec!["h.rs", "calculate_score()"]);
    assert_eq!(internal_names("skills::registry lists them"), vec!["skills::registry"]);
    assert_eq!(internal_names("Use the existing `SearchStore` for state"), vec!["`SearchStore`"]);
    assert!(internal_names("```\nUser: \"We need better error handling\"\n```").is_empty());
    assert!(internal_names("today the back end scores the results — is under 100 ms the bar?").is_empty());
}

/// discuss-skill「對話範例依對話用語示範」×「假設清單的範例是白話」: three assumptions,
/// each with its approach, Evidence and If wrong, none naming the code; a sentence after
/// the example says how `technical` names the file path.
#[test]
fn discuss_assumptions_example_is_plain_with_a_technical_note() {
    for (rel, content) in skill_for_both_tools("discuss-assumptions-plain", "discuss") {
        let section = section_between(&rel, &content, "#### Presenting assumptions", "**Canon triage**");
        let example = section_between(&rel, section, "### My assumptions", "```");
        for n in 1..=3 {
            assert!(example.contains(&format!("\n{n}. **")), "{rel}: assumption {n} with its approach\n{example}");
        }
        assert_eq!(example.matches("\n   Evidence: ").count(), 3, "{rel}: three Evidence lines\n{example}");
        assert_eq!(example.matches("\n   If wrong: ").count(), 3, "{rel}: three If wrong lines\n{example}");
        assert_eq!(internal_names(example), Vec::<String>::new(), "{rel}: the plain example names no code\n{example}");
        let after = section_between(&rel, &content, example, "**Canon triage**");
        assert!(
            after.contains("With `technical`, the same Evidence names the file path instead"),
            "{rel}: the technical note follows the example\n{after}"
        );
    }
}

/// discuss-skill「對話範例依對話用語示範」×「依據的定義不再限定檔案路徑」.
#[test]
fn discuss_evidence_is_the_finding_and_the_location_goes_into_the_record() {
    for (rel, content) in skill_for_both_tools("discuss-evidence-finding", "discuss") {
        let section = section_between(&rel, &content, "#### Presenting assumptions", "### My assumptions");
        for needle in [
            "2. **Evidence**: the finding that led you to this assumption",
            "with `plain`, how the product works today",
            "with `technical`, the file path(s)",
            "Write the three labels in the language of the conversation",
            "write the exact location — file path, function name — into the round you record (Step 6)",
            "With `plain`, say it in the conversation only when the user asks where.",
        ] {
            assert!(section.contains(needle), "{rel}: missing {needle:?}\n{section}");
        }
        assert!(!section.contains("**Evidence**: file path(s)"), "{rel}: Evidence is no longer only a file path");
    }
}

/// discuss-skill「對話範例依對話用語示範」×「提問與追問的範例是白話」: the framed question
/// and the three bad/good pairs name no code; a technical note follows each class.
#[test]
fn discuss_question_examples_are_plain_with_technical_notes() {
    for (rel, content) in skill_for_both_tools("discuss-questions-plain", "discuss") {
        let how = section_between(&rel, &content, "## How to discuss", "## Step 5");
        let framed = section_between(&rel, how, "alone is a blank question; ", " is a framed one.");
        assert_eq!(internal_names(framed), Vec::<String>::new(), "{rel}: the framed question names no code: {framed}");
        let framed_line = section_between(&rel, how, " is a framed one.", "\n");
        assert!(
            framed_line.contains("With `technical`, the context names the place in the code"),
            "{rel}: the technical note follows the framed question: {framed_line}"
        );
        let pairs = section_between(&rel, how, "Bad vs. good:", "With `technical`, the options use the program's names");
        assert_eq!(pairs.matches("Good: ").count(), 3, "{rel}: three bad/good pairs\n{pairs}");
        assert_eq!(internal_names(pairs), Vec::<String>::new(), "{rel}: the pairs name no code\n{pairs}");
        for word in ["crates", "feature flags", "plugin interface", "error paths"] {
            assert!(!pairs.contains(word), "{rel}: the follow-up options use what the user sees, not {word:?}");
        }
    }
}

/// discuss-skill「白話時介面深度檢查只回報結論」: the four triggers name a role in the
/// project, never a language, a framework or a folder; the four questions stay; the
/// answers go into the record; `plain` says only the outcome, `technical` lists them; a
/// copy-or-styling topic still skips the whole check.
#[test]
fn discuss_interface_depth_check_reports_only_the_outcome_in_plain() {
    for (rel, content) in skill_for_both_tools("discuss-depth-plain", "discuss") {
        let step = section_between(&rel, &content, "### Step 4: Interface depth check", "## How to discuss");
        for needle in [
            "A **new module**",
            "A **new command or message shape** between the front end and the back end",
            "A **new flow across layers**",
            "A **new storage abstraction**",
            "1. **Seam location**",
            "2. **Adapter count**",
            "3. **Depth**",
            "4. **Deletion test**",
            "If none of those conditions apply, **skip this check**.",
            "Topics that only change static UI copy, visual styling, documentation wording",
            "The check runs the same whichever wording is in effect",
            "Write the four answers, with their exact names, into the record",
            "With `plain`, say only the outcome in the conversation: whether a new part appears, what it is responsible for, and what goes wrong without it",
            "do not read the four questions or the module names out",
            "With `technical`, surface the four answers in the conclusion or the assumptions list",
        ] {
            assert!(step.contains(needle), "{rel}: missing {needle:?}\n{step}");
        }
        let triggers = section_between(&rel, step, "Run this check **only** when", "If none of those conditions apply");
        assert_eq!(triggers.matches("\n- A **new ").count(), 4, "{rel}: four triggers\n{triggers}");
        for technology in ["Rust", "Tauri", "tauri", "Svelte", "IPC"] {
            assert!(!triggers.contains(technology), "{rel}: a trigger names {technology:?}\n{triggers}");
        }
    }
}

/// The record templates of discuss Steps 5, 6 and 8, word for word.
const DISCUSS_RECORD_TEMPLATES: [&str; 4] = [
    "speclink discuss new \"<topic>\" --slug <english-kebab-slug>\n",
    "speclink discuss context <slug> --stdin <<'CTX_EOF'
What prompted this discussion, whether a grill stage (Step 3) was needed and why,
and the related changes/specs the scout (Step 2) surfaced, its in-flight delta hits
written as <name>: <capability>, comma-separated.
Prior discussions: <slug list>
CTX_EOF
",
    "speclink discuss add-round <slug> --mode assumptions --stdin <<'ROUND_EOF'
**Focus**: the one question this round examined
**Position**: one-sentence verdict of the direction taken, expanded as bullets:
- one point per line — the decision detail and the evidence (files, probe results) behind it
- keep bulleting until the position is fully stated; never fold it back into one long line
**Ruled out**: options eliminated this round — each with the reason it lost
**Open**: questions still unresolved, for the next round to pick up
ROUND_EOF
",
    "speclink discuss conclude <slug> --stdin <<'CONCLUSION_EOF'
**Decision**: ... (a one-sentence verdict; beyond one sentence, bullet it)
- ... (one settled point per line — keep every detail, never trim)
- **cut N `change-name`**: ... (one bullet per cut when several changes spin out)
  - ... (that cut's details, one item each)
**Rationale**: ... (the key trade-off that drove it — a single paragraph)
**Rejected alternatives**:
- ... — ... (option — why it lost, one per line)
**Deferred**: none (or `- question — why not now`, one per line)
**Capture to**: proposal | design | spec | tasks | LANGUAGE.md
**Next**: /speclink:propose --from-discussion <slug>
CONCLUSION_EOF
",
];

/// discuss-skill「對話範例依對話用語示範」×「記錄格式的範例不變」.
#[test]
fn discuss_record_templates_are_unchanged() {
    for (rel, content) in skill_for_both_tools("discuss-templates", "discuss") {
        let content = content.replace("\r\n", "\n");
        // The conclude template's hand-off names the propose skill the way each tool spells it.
        let propose = if rel.starts_with(".claude/") { "/speclink-propose" } else { "$speclink-propose" };
        for template in DISCUSS_RECORD_TEMPLATES {
            let template = template.replace("/speclink:propose", propose);
            assert!(content.contains(&template), "{rel}: the template changed:\n{template}");
        }
    }
}

/// discuss-skill「對話範例依對話用語示範」× Example「範例與設定無關」: the sections that
/// hold the three example classes match the source word for word under every row.
#[test]
fn discuss_examples_do_not_follow_locale_or_conversation() {
    const REL: &str = ".claude/skills/speclink-discuss/SKILL.md";
    let source = include_str!("../../assets/skills/discuss.md").replace("\r\n", "\n");
    let regions = [("#### Presenting assumptions", "**Canon triage**"), ("## How to discuss", "## Step 5")];
    for (tag, config) in [
        ("tw-plain", "locale: tw\nconversation: plain\n"),
        ("ja-technical", "locale: ja\nconversation: technical\n"),
        ("en-unset", "locale: en\n"),
        ("unset-unset", "schema: spec-driven\n"),
    ] {
        let root = workspace_for(&format!("discuss-examples-{tag}"), Tool::Claude, Some(config));
        let content = read_generated(&root.dir, REL).replace("\r\n", "\n");
        for (start, end) in regions {
            assert_eq!(
                section_between(REL, &content, start, end),
                section_between("discuss.md", &source, start, end),
                "{tag}: the {start:?} section must match the source"
            );
        }
    }
}

/// Wording that the closing summaries of propose and ingest hold word for word: the Not
/// doing and Open questions items, the three empty cases, the plain rule for behaviors,
/// the note that the other three items still follow, the rule that both wordings report
/// the items, and the verb that reads the artifacts back.
const SUMMARY_WORDING_IN_PROPOSE_AND_INGEST: [&str; 9] = [
    "- **Not doing**: the scope the change rules out, from the design's Non-Goals — the proposal's when there is no design.",
    "None listed → say that no exclusions are listed.",
    "- **Open questions**: how many the design's Open Questions holds, each listed when there are three or fewer.",
    "None → say that there are no open questions.",
    "None → say that there is nothing to do by hand.",
    "With `plain`, one sentence per behavior, never only the requirement name",
    "the other three items still follow",
    "Report all four with either wording; only how you say them changes.",
    "speclink artifact cat",
];

/// The two summaries take the wording they share from the renderer, so the two sources
/// cannot drift apart: each source holds the three markers once and no copy of the text.
#[test]
fn propose_and_ingest_sources_take_their_shared_summary_wording_from_the_renderer() {
    for (name, source) in [
        ("propose.md", include_str!("../../assets/skills/propose.md")),
        ("ingest.md", include_str!("../../assets/skills/ingest.md")),
    ] {
        for marker in ["- {{SUMMARY_NOT_DOING}}", "- {{SUMMARY_OPEN_QUESTIONS}}", "{{SUMMARY_EITHER_WORDING}}"] {
            assert_eq!(source.matches(marker).count(), 1, "{name}: {marker} once");
        }
        for copy in ["**Not doing**", "**Open questions**", "Report all four with either wording"] {
            assert!(!source.contains(copy), "{name}: {copy:?} comes from the renderer, not from the source");
        }
    }
}

/// propose-skill「收尾摘要回報變更內容」: the summary keeps its four items and adds four,
/// each with its source and its empty case; no-spec-change says no promised behavior
/// changes; the workflow still ends without asking or starting apply.
#[test]
fn propose_summary_reports_what_the_change_does() {
    for (rel, content) in skill_for_both_tools("propose-summary", "propose") {
        let step = section_between(&rel, &content, "12. **End the workflow**", "## Rationalization Table");
        let items = [
            "- Change name and location",
            "- The chosen schema",
            "- List of artifacts created",
            "- Validation result",
            "- **What will change**:",
            "- **Not doing**:",
            "- **Open questions**:",
            "- **Hands-on work**:",
        ];
        assert_eq!(out_of_order(step, &items), None, "{rel}: the eight summary items in order\n{step}");
        for needle in SUMMARY_WORDING_IN_PROPOSE_AND_INGEST.iter().chain(&[
            "from every requirement the delta specs add, modify, remove or rename",
            "with `technical`, the requirement names and their specs may stand",
            "Schema `no-spec-change` → say that the change alters no promised behavior",
            "- **Hands-on work**: what each `[M]` task in the task list asks a person to do.",
            "Take the last four items from the artifacts as they stand when the workflow ends: the text step 9 read back with `speclink artifact cat`, and for an artifact that step 9, 10 or 11 wrote back after that read, the full text of its last write-back",
            "not from memory",
            "They add no question to the user.",
            "The propose workflow ENDS here.",
            "to ask whether to apply",
        ]) {
            assert!(step.contains(needle), "{rel}: missing {needle:?}\n{step}");
        }
    }
}

/// ingest-skill「收尾摘要回報本次更新的內容」: the summary keeps its five items and adds
/// four about this update; an update that left the delta specs alone says so; the step
/// still ends with the suggestion and stops without apply.
#[test]
fn ingest_summary_reports_what_this_update_changed() {
    for (rel, content) in skill_for_both_tools("ingest-summary", "ingest") {
        let step = section_between(&rel, &content, "11. **Summary and next steps**", "## Rationalization Table");
        let items = [
            "- Source used:",
            "- Change name and location",
            "- Artifacts created/updated",
            "- Names changed:",
            "- Validation result",
            "- **What changes after this update**:",
            "- **Not doing**:",
            "- **Open questions**:",
            "- **Hands-on work**:",
        ];
        assert_eq!(out_of_order(step, &items), None, "{rel}: the nine summary items in order\n{step}");
        for needle in SUMMARY_WORDING_IN_PROPOSE_AND_INGEST.iter().chain(&[
            "compare the delta specs as they stand when the update ends with the text step 4 read before the update",
            "with `technical`, the requirement names may stand",
            "The delta specs did not change (only the tasks or the design did) → say that this update changed no behavior",
            "- **Hands-on work**: what each unfinished `[M]` task in the task list asks a person to do.",
            "Take the last three items from the artifacts as they stand when the update ends: the text step 6 read back with `speclink artifact cat`, and for an artifact that step 6, 7 or 8 wrote back after that read, the full text of its last write-back",
            "The first item has its own source, named in its line.",
            "Then state the suggestion from **Next steps** and STOP.",
            "starting implementation is the user's call",
        ]) {
            assert!(step.contains(needle), "{rel}: missing {needle:?}\n{step}");
        }
    }
}

/// archive-skill「收尾摘要列出成為正式規格的行為」: the summary step says what is canonical
/// from now on, from the deltas read before the archive; the three success templates
/// carry the item, the failure template does not.
#[test]
fn archive_summary_lists_the_behavior_that_became_canonical() {
    for (rel, content) in skill_for_both_tools("archive-summary", "archive") {
        let step = section_between(&rel, &content, "6. **Display summary**", "**Output On Success**");
        for needle in [
            "- **Now in the specs**: the behaviors that are canonical from now on, grouped by spec, one requirement per line, each marked added, modified, removed or renamed.",
            "Take them from the deltas as they stood when the archive ran: the text step 4 read with `speclink artifact cat`, and for a delta that changed after that read — a write-back in step 4, or a fix after the merge gate refused in step 5 — its text when the archive ran.",
            "Read such a delta again with `speclink artifact cat` before you run the archive again when you do not hold that text.",
            "Do not scan the specs again after the archive.",
            "With `plain`, one sentence per behavior; with `technical`, the requirement names may stand.",
            "No delta specs (step 4 had no `deltaCapabilities` to read) → say that this archive changed no canonical spec.",
            "The user skipped the spec sync → say that the specs were not updated, and list no behavior.",
            "Report it with either wording",
        ] {
            assert!(step.contains(needle), "{rel}: missing {needle:?}\n{step}");
        }
        let templates = [
            ("**Output On Success**", "**Output On Success (No Delta Specs)**", "**Now in the specs:**\n- <capability>: <requirement> (added | modified | removed | renamed)"),
            ("**Output On Success (No Delta Specs)**", "**Output On Success With Warnings**", "**Now in the specs:** This archive changed no canonical spec."),
            ("**Output On Success With Warnings**", "**Output On Error (Archive Exists)**", "**Now in the specs:** Not updated — the spec sync was skipped."),
        ];
        for (start, end, line) in templates {
            let template = section_between(&rel, &content, start, end);
            assert!(template.contains(line), "{rel}: {start} lacks {line:?}\n{template}");
        }
        let failure = section_between(&rel, &content, "**Output On Error (Archive Exists)**", "**Guardrails**");
        assert!(!failure.contains("Now in the specs"), "{rel}: the failure template lists no canonical behavior");
    }
}

/// archive-skill「詢問的選項附後果與建議」: the four asks give every option a consequence
/// and put the one recommended option first; the option counts and the steps after the
/// answer stay; a plain-text ask carries the same.
#[test]
fn archive_asks_give_consequences_and_one_recommendation() {
    for (rel, content) in skill_for_both_tools("archive-asks", "archive") {
        let asks = [
            ("2. **Check artifact completion status**", "3. **Check task completion status**", "Stop and finish them first", 2, "- Proceed if user confirms"),
            ("3. **Check task completion status**", "3b. **Plan order hint**", "Stop and finish them first", 2, "- Proceed if user confirms"),
            ("3b. **Plan order hint**", "4. **Assess delta spec completeness**", "Stop here and handle those first", 2, "When the user stops instead, end the run without archiving."),
            ("4. **Assess delta spec completeness**", "5. **Perform the archive**", "Fix the delta then archive", 3, "After fixing, show a brief diff summary of the deltas you wrote back, then continue."),
        ];
        for (start, end, recommended, count, after) in asks {
            let block = section_between(&rel, &content, start, end);
            // One `- "label" — consequence` line per option.
            let options: Vec<(String, String)> = Regex::new(r#"(?m)^\s*- "([^"]+)" — (\S.*)$"#)
                .unwrap()
                .captures_iter(block)
                .map(|c| (c[1].to_string(), c[2].to_string()))
                .collect();
            let option_lines = Regex::new(r#"(?m)^\s*- ""#).unwrap().find_iter(block).count();
            assert_eq!(options.len(), option_lines, "{rel}: every option of {start} carries a consequence\n{block}");
            assert_eq!(options.len(), count, "{rel}: {start} keeps {count} options\n{block}");
            assert_eq!(options[0].0, format!("{recommended} (recommended)"), "{rel}: {start} puts the recommendation first");
            assert_eq!(options.iter().filter(|(label, _)| label.contains("recommended")).count(), 1, "{rel}: {start} recommends one option");
            assert!(block.contains(after), "{rel}: {start} keeps its next step {after:?}");
        }
        // The rule covers the four asks and no other; a plain-text ask carries the same.
        let rule = section_between(&rel, &content, "**Asking the user**", "**Steps**");
        for needle in [
            "ask the same question with the same options as plain text and wait for the user's response",
            "At four asks — required artifacts not done (step 2), tasks not done (step 3), the plan order hint (step 3b) and incomplete deltas (step 4) — each option carries one sentence on what happens when it is chosen",
            "one option is marked as recommended and listed first",
            "Asked as plain text, these four carry the same consequences and the same recommendation.",
            "The other asks keep their own rules: the selection in step 1 follows the plan order and recommends nothing, and after a refusal in step 5 the options are the ways the refusal message names.",
            "With `plain`, say the consequences without the program's inner names; a command the user runs later stays as it is.",
        ] {
            assert!(rule.contains(needle), "{rel}: missing {needle:?}\n{rule}");
        }
        assert!(!content.contains("Every choice this skill offers"), "{rel}: the rule names its four asks");
        // An option that stops ends the run: the consequence and the step say the same.
        for (start, end) in [
            ("2. **Check artifact completion status**", "3. **Check task completion status**"),
            ("3. **Check task completion status**", "3b. **Plan order hint**"),
        ] {
            let block = section_between(&rel, &content, start, end);
            assert!(block.contains("- When the user stops, end the run without archiving."), "{rel}: {start} ends on a stop\n{block}");
        }
        let hint = section_between(&rel, &content, "3b. **Plan order hint**", "4. **Assess delta spec completeness**");
        assert!(
            hint.contains("Offer the two options in this order; the user confirms by picking the second and stops by picking the first:"),
            "{rel}: step 3b says which option confirms\n{hint}"
        );
        let deltas = section_between(&rel, &content, "4. **Assess delta spec completeness**", "5. **Perform the archive**");
        assert!(
            deltas.contains("When the user picks \"Refresh from the codebase\" or \"Cancel\", end the run without archiving."),
            "{rel}: step 4 ends on refresh and cancel\n{deltas}"
        );
    }
}

/// propose-skill, ingest-skill and archive-skill「技能檔的文字 SHALL NOT 隨 locale 改變」:
/// the summary steps, and the archive templates, read the same under every locale.
#[test]
fn summaries_do_not_follow_locale() {
    let regions = [
        ("propose", "12. **End the workflow**", "## Rationalization Table"),
        ("ingest", "11. **Summary and next steps**", "## Rationalization Table"),
        ("archive", "6. **Display summary**", "**Output On Error (Archive Exists)**"),
    ];
    let render = |tag: &str, config: &str| {
        let root = workspace_for(&format!("summaries-{tag}"), Tool::Claude, Some(config));
        regions.map(|(skill, start, end)| {
            let rel = format!(".claude/skills/speclink-{skill}/SKILL.md");
            let content = read_generated(&root.dir, &rel).replace("\r\n", "\n");
            section_between(&rel, &content, start, end).to_string()
        })
    };
    let unset = render("unset", "schema: spec-driven\n");
    assert!(unset[0].contains("- **What will change**:"), "the propose region holds the summary");
    assert!(unset[1].contains("- **What changes after this update**:"), "the ingest region holds the summary");
    assert_eq!(unset[2].matches("**Now in the specs").count(), 4, "the archive region holds the step and three templates");
    for (tag, config) in [("tw", "locale: tw\n"), ("ja", "locale: ja\n"), ("en", "locale: en\n")] {
        assert_eq!(render(tag, config), unset, "{tag}: the summaries must not follow the locale");
    }
}

// --- a skill's instructions agree with the engine and with the rest of the skill ---

/// The two skills that carry the apply body, each for both tools.
fn apply_skills(tag: &str) -> Vec<(String, String)> {
    let mut skills = skill_for_both_tools(tag, "apply");
    skills.extend(worktree_skill_for_both_tools(&format!("{tag}-wt"), "apply-with-worktree"));
    skills
}

/// commit-skill「先封存子流程遇到未完成任務時的兩條路」: marking the tasks passes the flag;
/// leaving them open skips the archive, because the engine refuses it; with every task
/// complete the question is not asked.
#[test]
fn commit_archive_sub_flow_skips_the_archive_when_tasks_stay_open() {
    for (rel, content) in skill_for_both_tools("commit-open-tasks", "commit") {
        let step = section_between(&rel, &content, "**7a-i. Incomplete task handling**", "**7a-ii. Delta spec completeness check**");
        assert_has(
            &rel,
            step,
            &[
                "If **all tasks are complete**: skip to 7a-ii.",
                "- **Yes**: set a flag to pass `--mark-tasks-complete` to `speclink archive`",
                "- **No**: skip the archive and only commit",
                "`speclink archive` refuses a change with incomplete tasks",
                "Do not run `speclink archive`",
                "continue to step 8 with the files and the message the user already confirmed",
            ],
        );
        assert_lacks(&rel, step, &["archive will continue with a warning", "proceed without the flag"]);
    }
}

/// commit-skill「提交主旨照專案寫明的規範」: the step that writes the message takes the
/// project's stated convention first and the default subject only without one; past commits
/// decide nothing. The rule stands once — the templates point to that step's subject.
#[test]
fn commit_subject_follows_the_projects_stated_convention_first() {
    for (rel, content) in skill_for_both_tools("commit-subject", "commit") {
        let step = section_between(&rel, &content, "5. **Generate commit message**", "6. **Display commit plan and message**");
        assert_has(
            &rel,
            step,
            &[
                "the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`)",
                "They state a commit convention → write the subject in its format and its language",
                "They state none, or nothing that says how a subject looks",
                "`speclink(<change-name>): <summary>`",
                "Do not infer a convention from past commits",
            ],
        );
        assert_eq!(content.matches("speclink(<change-name>): <summary>").count(), 1, "{rel}: the default subject stands once, in step 5");
        for (start, end) in [
            ("6. **Display commit plan and message**", "7. **User confirmation**"),
            ("## Updated Commit Plan: <change-name> (with archive)", "Use the **AskUserQuestion tool** again to confirm"),
        ] {
            assert_has(format!("{rel} {start}"), section_between(&rel, &content, start, end), &["<subject from step 5>"]);
        }
        let success = section_between(&rel, &content, "**Output On Success**", "**Output On Nothing To Commit**");
        assert_has(&rel, success, &["<short-hash> <subject from step 5, or the user's own when the user changed it>"]);

        // The archive runs after step 5: a convention can give an archive commit its own subject.
        let archived = section_between(&rel, &content, "After archive completes successfully:", "8. **Selective staging**");
        assert_has(
            &rel,
            archived,
            &["Generate the commit message again by step 5, now for a commit that archives the change: the project's convention can set another subject for such a commit"],
        );
    }
}

/// commit-skill「提交內文固定保留變更名與進度」: the fixed lines stand under every subject,
/// after a body the convention asks for; `Archived: yes` joins them only after the archive
/// ran; a message the user edits is committed as edited.
#[test]
fn commit_body_keeps_the_change_name_and_progress_under_every_subject() {
    let fixed = "Change: <change-name>\nTasks: <completed>/<total> complete";
    let dedent = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    for (rel, content) in skill_for_both_tools("commit-body", "commit") {
        let step = section_between(&rel, &content, "5. **Generate commit message**", "6. **Display commit plan and message**");
        assert_has(&rel, step, &["the body that the convention asks for, if any, then these fixed lines, whatever the subject looks like"]);
        assert_has(&rel, &dedent(step), &[&format!("<subject>\n\n<body by the project's convention, when it asks for one>\n\n{fixed}\n```")]);

        let plan = section_between(&rel, &content, "6. **Display commit plan and message**", "7. **User confirmation**");
        assert_has(&rel, &dedent(plan), &[fixed]);
        assert_lacks(&rel, plan, &["Archived: yes"]);

        let confirm = section_between(&rel, &content, "7. **User confirmation**", "7a. **Archive sub-flow**");
        let kept = "Leave a message the user changed exactly as the user wrote it through the remaining steps: do not add the fixed lines of step 5 or, after an archive, `Archived: yes`";
        assert_eq!(out_of_order(confirm, &["then ask for confirmation again", kept]), None, "{rel}: a changed message is confirmed again, then kept as written");

        let archived = section_between(&rel, &content, "After archive completes successfully:", "8. **Selective staging**");
        assert_has(&rel, &dedent(archived), &[&format!("{fixed}\nArchived: yes")]);
        assert_has(
            &rel,
            archived,
            &[
                // Step 5 takes the progress from a list that no longer names the archived change.
                "The archive took the change out of `speclink list --json` and every task is complete now, so the `Tasks:` line is `<total>/<total> complete`, with the `totalTasks` from before the archive",
                "A message the user changed stays as it is (step 7)",
            ],
        );
    }
}

/// verify-skill「驗證報告的總評與擋章規則一致」: the assessment follows the highest
/// severity, and a WARNING — which blocks the stamp — never reads as ready for archive.
#[test]
fn verify_final_assessment_agrees_with_what_blocks_the_stamp() {
    for (rel, content) in skill_for_both_tools("verify-assessment", "verify") {
        let step = section_between(&rel, &content, "**Final Assessment**", "\n\n11. ");
        assert_has(
            &rel,
            step,
            &[
                "- If CRITICAL issues: \"X critical issue(s) found. Fix before archiving.\"",
                "- If only warnings: \"No critical issues. Y warning(s) to fix or accept before the stamp.\"",
                "- If all clear: \"All checks passed. Ready for archive.\"",
            ],
        );
        assert_lacks(&rel, step, &["Ready for archive (with noted improvements)", "to consider"]);
    }
}

/// manual-task-marker「apply 技能的手動任務處理」× Example「收尾檢查的判定」: the final check
/// counts the code tasks only — an open `[M]` task keeps `state` at `ready` and stays
/// with the user.
#[test]
fn apply_final_check_counts_code_tasks_only() {
    for (rel, content) in apply_skills("apply-final-check") {
        let step = section_between(&rel, &content, "8. **Final check**", "9. **On completion or pause, show status**");
        assert_has(
            &rel,
            step,
            &[
                "Read `progress.codeRemaining`",
                "- **0** → the implementation is complete",
                "An unchecked `[M]` task keeps `state` at `ready`",
                "leave that task to the user",
                "- **Above 0** → do the remaining code tasks, then run this check again",
            ],
        );
        assert_lacks(&rel, step, &["all_done", "review remaining tasks and complete them"]);
        // The status that follows must not offer the archive the engine would refuse.
        let status = section_between(&rel, &content, "9. **On completion or pause, show status**", "**Output On Pause (Issue Encountered)**");
        assert_has(
            &rel,
            status,
            &[
                "- Only `[M]` tasks left → name them and say that archive waits for them; do not suggest archive yet",
                "With `[M]` tasks left, **Progress** shows the real count (for example, 6/7)",
                "the closing lines name those tasks and say that archive waits for them",
            ],
        );
    }
}

/// manual-task-marker「apply 技能的手動任務處理」: the user's word decides whether an `[M]`
/// task is checked off — asked for or said done, that task and no other; not said, never;
/// unclear which one, ask first. A code task it blocks waits for the same word.
#[test]
fn apply_checks_off_a_manual_task_only_on_the_users_word() {
    for (rel, content) in apply_skills("apply-manual-word") {
        let rules = section_between(&rel, &content, "- **Check off an `[M]` task only on the user's word.**", "- If a task was checked by mistake");
        assert_has(
            &rel,
            rules,
            &[
                "not only manual testing",
                "you never decide on your own that it is done",
                "The user asks you to check it off, or says that it is done → run `speclink task done` for the task the user means, and for no other `[M]` task",
                "When you cannot tell which task they mean, ask first and check none until they answer",
                "That command also records the uncommitted files that the record does not hold yet",
                "tell the user which files it added to this change (that task's entry in `speclink evidence show \"<name>\" --json`)",
                "The user has not said so → leave it unchecked",
                "name the `[M]` tasks left for the user",
                "tell them that you check a task off once they say it is done",
                "archive waits for the manual runs",
                "stop and ask the user to complete that manual task",
                "Until they say that it is done, neither check it off nor work around it",
                "once they do, check it off with `speclink task done` and continue with the code task",
            ],
        );
        let guardrails = section_between(&rel, &content, "**Guardrails**\n\nCheck these before you show the final status", "**Fluid Workflow Integration**");
        assert_has(&rel, guardrails, &["Every `[M]` task that was checked is one the user asked for or said was done"]);
        assert_lacks(&rel, guardrails, &["No `[M]` task was checked"]);
        assert_lacks(&rel, &content, &["NEVER check off an", "Never check it off on their behalf"]);
    }
}

/// Same requirement: propose and ingest explain a misplaced marker without saying that no
/// agent may check the task off.
#[test]
fn propose_and_ingest_call_a_manual_task_one_only_the_user_can_complete() {
    for skill in ["propose", "ingest"] {
        for (rel, content) in skill_for_both_tools(&format!("{skill}-manual-word"), skill) {
            assert_has(&rel, &content, &["apply stalls on a task that only the user can complete"]);
            assert_lacks(&rel, &content, &["no agent may check off"]);
        }
    }
}

/// apply keeps one testing standard when TDD is off: confirm the behavior before marking a
/// task done, and write a test when the task or the design names one.
#[test]
fn apply_asks_for_a_test_without_tdd_only_where_one_is_named() {
    for (rel, content) in apply_skills("apply-test-standard") {
        let table = section_between(&rel, &content, "## Rationalization Table", "**Guardrails**\n\nCheck these before you show the final status");
        assert_has(
            &rel,
            table,
            &[
                "If TDD is enabled, test first. If not, confirm the behavior before marking done, and write a test when the task or the design names one",
                "Run the existing tests that cover what you changed",
            ],
        );
        assert_lacks(&rel, table, &["still write it before marking done", "Write the test"]);
        let examples = section_between(&rel, &content, "5. **Examples as verification**", "- Make the code changes required");
        assert_has(
            &rel,
            examples,
            &["When TDD is not enabled: after implementing, verify the code handles the example's input→output correctly"],
        );
        assert_lacks(&rel, examples, &["Example tables map to parameterized tests"]);
    }
}

/// skill-authoring「分叉執行的技能把選擇交回主對話」: a fork has no tool to ask with and ends
/// with its report. So every fork skill whose source asks the user carries, in Claude's
/// file, the rule that hands the choice to the main thread; the fork skills that ask
/// nothing, and every other tool's file, do not carry it.
#[test]
fn a_fork_skill_that_asks_hands_the_choice_to_the_main_thread() {
    const LABEL: &str = "**Decision for the user**";
    let rule = [
        LABEL,
        "When any other step below asks the user to choose, do not ask and do not wait for a reply",
        "This replaces the step's question, its plain-text fallback included",
        "End the report with a `**Decision for the user**` section instead",
        "list the step's options, the recommended one first, each with its full command when the step gives one",
        "for a yes-or-no question, list what each answer leads to",
        "the main thread asks the user",
        "no option runs before the user chooses",
        "leave the section out",
    ];
    let render = |target: RenderTarget, skill: &skills::Skill| skills::render_skill_file_for(target, skill, "openspec", SpecLocation::InCheckout);
    let registry = skills::registry();
    let mut asking = Vec::new();
    for skill in registry.iter().filter(|skill| skill.fork) {
        let content = render(RenderTarget::Builtin(Tool::Claude), skill);
        let name = format!("claude speclink-{}", skill.name);
        if skill.body.contains("AskUserQuestion") {
            asking.push(skill.name);
            assert_has(&name, &content, &rule);
            assert!(content.find(LABEL) < content.find(LANGUAGE_OPENING), "{name}: the rule stands in the fork preamble");
        } else {
            assert_lacks(&name, &content, &[LABEL]);
        }
    }
    for name in ["analyze", "drift"] {
        assert!(asking.contains(&name), "{name} is a fork skill that asks the user: {asking:?}");
    }
    // analyze asks a yes-or-no question and its body names no command for either answer.
    let analyze = registry.iter().find(|skill| skill.name == "analyze").expect("analyze is registered");
    assert_has(
        "claude speclink-analyze",
        &render(RenderTarget::Builtin(Tool::Claude), analyze),
        &["fix the findings first → `/speclink-ingest <change-name>` (recommended); implement without fixing them → `/speclink-apply <change-name>`"],
    );

    let (cli, tool_call) = (harness(Invocation::Cli), harness(Invocation::ToolCall));
    let others = Tool::ALL.into_iter().filter(|tool| *tool != Tool::Claude).map(RenderTarget::Builtin);
    let drift = registry.iter().find(|skill| skill.name == "drift").expect("drift is registered");
    for target in others.chain([RenderTarget::Custom(&cli), RenderTarget::Custom(&tool_call)]) {
        let content = render(target, drift);
        assert_lacks("drift outside Claude", &content, &[LABEL]);
        assert_has("drift outside Claude", &content, &["present the same plain-language choices as plain text and wait for the user's response"]);
    }
}

/// propose ends without a step no tool can reach — Codex's plan mode writes no files, so a
/// finished proposal never stands in it — and its table says what to check, for every
/// built-in tool. A missing requirement is asked for in step 1, the one step that asks.
#[test]
fn propose_carries_no_plan_mode_reminder_and_no_pressure() {
    let propose = skills::registry().into_iter().find(|skill| skill.name == "propose").expect("propose is registered");
    for tool in Tool::ALL {
        let rel = format!("{} speclink-propose", tool.name());
        let content = skills::render_skill_file_for(RenderTarget::Builtin(tool), &propose, "openspec", SpecLocation::InCheckout);
        assert_lacks(&rel, &content, &["Codex Plan Mode", "because you're lazy"]);
        assert_has(
            &rel,
            &content,
            &[
                "Fine when step 1 told you what the user wants to build. It did not → ask in step 1, before you create the change",
                // Taking the requirement from a plan file stays.
                "Check if the conversation context mentions a plan file path",
            ],
        );
    }
}

/// apply's table says what to check, without a figure that has no source.
#[test]
fn apply_table_says_what_to_check_without_pressure() {
    for (rel, content) in apply_skills("apply-table") {
        let table = section_between(&rel, &content, "## Rationalization Table", "**Guardrails**\n\nCheck these before you show the final status");
        assert_has(
            &rel,
            table,
            &[
                "Check whether your diff covers every part of it. A part is not covered → do not check the task off; finish that part first",
                "Re-read. Compressed context loses details",
            ],
        );
        assert_lacks(&rel, table, &["#1 source of rework", "30min of rework"]);
    }
}

/// analyze leaves how it is run to the renderer: Claude's file carries the fork
/// frontmatter, the other tools' files do not.
#[test]
fn analyze_source_does_not_say_how_it_is_run() {
    let source = include_str!("../../assets/skills/analyze.md");
    assert_has("analyze.md", source, &["it never modifies files. Keep the output concise."]);
    assert_lacks("analyze.md", source, &["runs inline", "separate workflow"]);
}

/// review-skill「審查子代理簡報的查找紀律」: the reporting contract — one for discovery and
/// validation — is bounded by content, never by a number of words.
#[test]
fn review_reporting_contract_sets_no_word_limit() {
    let word_limit = Regex::new(r"(?i)\d+\s+words|word (?:limit|count)").unwrap();
    for (rel, content) in skill_for_both_tools("review-report", "review") {
        assert_eq!(word_limit.find(&content).map(|hit| hit.as_str()), None, "{rel}: a word limit makes a sub-agent drop findings");
        let discovery = section_between(&rel, &content, "**Discovery (`phase: discovery`)", "**Validation (`phase: validation`)");
        assert_has(
            &rel,
            discovery,
            &["the reporting contract: list every finding and every part you did not finish checking, without restating the diff"],
        );
        let validation = section_between(&rel, &content, "**Validation (`phase: validation`)", "6. **Present both reports side by side**");
        assert_has(&rel, validation, &["the reporting contract are the same as in discovery"]);
    }
}
