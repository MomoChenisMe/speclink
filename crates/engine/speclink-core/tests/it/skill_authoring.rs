//! Mechanical guards for the skill sources under `assets/skills/` (skill-authoring
//! spec「寫法規範的機械守門」). Six checks run on every `.md` source: line count,
//! the emphasis-word cap, no history in prose, a fallback for tool-dependent
//! capabilities, no hard-coded skill references or `--agent` values (those must
//! go through the render markers so every tool gets its own spelling), and spec-folder
//! paths only inside the block that is rendered when the spec folder is in the checkout.
//!
//! Six parts follow. The first pins the shared conversation paragraphs. The second checks
//! what four skills say to the user — the conversation examples of discuss, and the closing
//! summaries and asks of propose, ingest and archive. The third checks that a skill's
//! instructions agree with the engine and with the rest of the same skill. These two read
//! the rendered skill files through the helpers of `render_golden`; a check on a sentence
//! that no rendering changes may read the source itself. The fourth checks how the cuts of a
//! conclusion are marked by discuss and improve and written by propose, on the files that
//! `render_skill` gives for Claude and Codex on both sides of "the spec folder is in the
//! checkout". The fifth checks, on the same files, how the gate shared by review and verify
//! finishes a fix that changes the artifacts. The sixth checks, on the same files, where one
//! answer goes on: discuss opens the proposals, propose commits its documents, and no other
//! flow skill but quality has such an option.

use crate::{assert_has, assert_lacks, out_of_order, propose_reference, render_skill};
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
    ("cut-waits.md", 0),
    ("discuss.md", 5),
    ("drift.md", 2),
    ("improve.md", 2),
    ("ingest.md", 10),
    ("lookup.md", 1),
    ("manual.md", 5),
    ("propose-commit.md", 0),
    ("propose-cuts.md", 0),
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
    ("worktree-merge.md", 13),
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
  - **Waits for**: ... (only for a cut whose content cannot be written yet — what it waits for)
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
        let propose = propose_reference(&rel);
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

// --- the cuts of a conclusion: marked by discuss and improve, written by propose ---

/// One skill as Claude and Codex render it, on both sides of "the spec folder is in the
/// checkout".
fn claude_and_codex_on_both_sides(name: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for tool in [Tool::Claude, Tool::Codex] {
        for location in SpecLocation::BOTH {
            out.push((format!("{} speclink-{name} ({location:?})", tool.name()), render_skill(name, tool, location)));
        }
    }
    out
}

/// The step that writes several cuts: between the step that creates one change and the
/// step that writes its proposal.
fn cuts_step<'a>(rel: &str, content: &'a str) -> &'a str {
    section_between(rel, content, "5b. **Several cuts: write them all in this run**", "6. **Write the proposal**")
}

/// propose-skill「一次寫完結論規劃的各刀」: the cuts an earlier run left unfinished come
/// first, also when every other cut waits; then what the user named decides which cuts are
/// written; the number is never asked; a start order is no reason to stop; a conclusion
/// without cuts keeps the one-change flow.
#[test]
fn propose_writes_every_cut_that_can_be_written() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let step = cuts_step(&rel, &content);
        let rows = [
            "| no cut | at least one has no `**Waits for**` line | every cut without the line |",
            "| no cut | each of them has the line | list what each cut waits for and ask once which of them can be written now. The user picks none → none of them |",
            "| one or more cuts | any | only the named cuts. A named cut that has the line counts as one whose condition is met |",
        ];
        assert_eq!(out_of_order(step, &rows), None, "{rel}: the three ways to choose, in order\n{step}");
        let unfinished = [
            "First take the cuts that an earlier run left unfinished",
            "whose `stage` in `speclink plan --json` is `proposed`",
            "one does not → write what is missing in this run, without running `speclink new change` for it again",
            "- Every artifact in `applyRequires` of `speclink status --change \"<name>\" --json` is `done`.",
            "- Its proposal has no placeholder.",
            "write that proposal again, with a write-back",
            "- `speclink validate \"<name>\"` passes.",
            "Then choose among the cuts that are not spun out:",
            rows[0],
        ];
        assert_eq!(out_of_order(step, &unfinished), None, "{rel}: finish what an earlier run left, then choose\n{step}");
        assert_has(
            &rel,
            step,
            &[
                "Do not ask how many cuts to write.",
                "A cut without the line is written now; do not decide on your own that it has to wait.",
                "The order in which the changes start, a file that two cuts both change and a requirement that two cuts both change are no reason to stop",
                "one whose work has started is not touched",
                "The user named cuts → finish only the named ones of the unfinished cuts too.",
                "Nothing to write and nothing to finish → say so and end the workflow without creating a change.",
                "The conclusion plans no cuts",
                "create one change and go on with step 6",
            ],
        );
        // Step 1 sends the reader here before anything is created, and asks about a
        // discussion only when the user did not name it.
        let source = section_between(&rel, &content, "c. **Discussion document available**:", "d. **Plan file available**:");
        assert_has(
            &rel,
            source,
            &[
                "The user passed `--from-discussion <slug>` → use that discussion without asking.",
                "You found the discussion yourself → use the **AskUserQuestion tool** to confirm using it",
                "The conclusion plans cuts → read step 5b before you create a change",
            ],
        );
    }
}

/// propose-skill「收尾列出先等的刀」: each waiting cut with its number, its change name and
/// what it waits for, and the command that continues it; an empty line still waits; no
/// waiting cut, no list.
#[test]
fn propose_closing_lists_the_waiting_cuts() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let step = cuts_step(&rel, &content);
        let command = format!("`{} --from-discussion <slug>`", propose_reference(&rel));
        assert_has(
            &rel,
            step,
            &[
                "**Waiting cuts**: the number, the change name and what it waits for, for each cut that has the line and is not spun out",
                &format!("Once the condition is met, the user continues with {command} and names that cut."),
                "The line names nothing → the cut waits all the same: say that the conclusion does not say what it waits for.",
                "Leave a list out when it is empty.",
            ],
        );
        let end = section_between(&rel, &content, "12. **End the workflow**", "## Rationalization Table");
        assert_has(&rel, end, &["This run wrote cuts of a conclusion → close as step 5b says"]);
    }
}

/// propose-skill「主對話逐一建立各刀的變更」: every change exists before the first document;
/// one command at a time, and why; then the prerequisites, which only active changes can
/// be; a failed creation — a taken name included — is reported word for word and takes
/// only its dependents with it.
#[test]
fn propose_creates_the_changes_of_the_cuts_one_at_a_time() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let step = cuts_step(&rel, &content);
        let order = [
            "**Create every change first, one at a time.**",
            "in cut order and before you write any document",
            "Start a `speclink new change` only after the one before it has ended",
            "never run two at the same time",
            "`promoted_to` keeps only one of the changes, and the others stay listed as not spun out",
            "record the prerequisites that the conclusion names, the way the **Pending-change landscape check** does",
            "Include a cut of an earlier run whose prerequisite only exists now.",
            "The prerequisite is archived → it is met; record nothing.",
            "The prerequisite is not spun out → there is nothing to record yet",
            "Write the cut all the same, and say so in the closing.",
        ];
        assert_eq!(out_of_order(step, &order), None, "{rel}: create, then record the prerequisites\n{step}");
        assert_has(
            &rel,
            step,
            &[
                "A creation fails, also because the name is taken → report its error word for word, skip that cut and every cut that depends on it, create the rest, and pass `--last` to none of them.",
                "Do not suggest continuing the other change, as step 5 does for a single change.",
            ],
        );
        // The way to record one, which the fragment points to.
        let landscape = section_between(&rel, &content, "## Pending-change landscape check", "## Guardrails");
        assert_has(&rel, landscape, &["Record each prerequisite with its own call: `speclink change depends <change-name> --on <prerequisite>`."]);
    }
}

/// propose-skill「從討論轉出最後一刀時帶 --last」: the last cut is the one that leaves no
/// planned cut to spin out, whatever its number; while any cut is left — a waiting one
/// included — the flag is not passed.
#[test]
fn propose_last_cut_is_the_one_that_leaves_none_behind() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let rule = section_between(&rel, &content, "**Is this the last cut the conclusion planned?", "5b. **");
        assert_has(
            &rel,
            rule,
            &[
                "The last cut is the one that leaves no planned cut to spin out once its change exists; its number does not matter.",
                "No planned cut is left after this change → pass `--last`:",
                "--from-discussion <slug> --last",
                "A planned cut is left, one marked `**Waits for**` included → do not pass it.",
                "only the last piece of the split gets `--last`, and only when no other cut is left",
                "The conclusion planned **no staged cuts** (a single change) → do not pass it.",
                "the engine drops the record's `hold: true` line",
                "Run `speclink discuss restore <slug>` to move it back",
            ],
        );
        assert_lacks(&rel, &content, &["once A lands", "is the **final cut the conclusion planned**"]);
    }
}

/// propose-skill「各刀由主對話依序寫」: one cut after the other in the main conversation,
/// in cut order unless a cut needs a later one or two need each other; a cut starts only
/// when the prerequisites of this run are written and valid; a cut that cannot be finished
/// takes only its dependents with it, and the others are written before the closing.
#[test]
fn propose_writes_the_cuts_one_after_the_other() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let step = cuts_step(&rel, &content);
        let order = [
            "**Write the documents.**",
            "Write the cuts yourself in the main conversation, one after the other, in cut order: steps 6 to 11 for one cut, then for the next.",
            "A cut that needs a later one goes after it",
            "its prerequisite, or a design decision that it has to use, for example the name of a new command or a data format",
            "Two cuts need a decision of each other → settle the shared names and formats first, then write both in cut order.",
            "Start a cut only when the documents of its prerequisites are written and pass `speclink validate`.",
            "This holds for the prerequisites that this run writes; one outside this run stops nothing.",
            "a fact is missing that neither the code nor the user can give, or its validation still fails after your fix → stop that cut and the cuts that depend on it, keep what is written, and write all the others before you close",
            "**Check the cuts against each other.**",
        ];
        assert_eq!(out_of_order(step, &order), None, "{rel}: one after the other\n{step}");
        assert_lacks(&rel, step, &["sub-agent", "in parallel"]);
    }
}

/// propose-skill「寫完各刀後核對並統一收尾」: three checks after everything is written, on
/// the changes of this run only; the main conversation fixes and validates again; one
/// summary for each change, the cuts that are not written with their reasons, and the
/// order once.
#[test]
fn propose_checks_the_cuts_together_before_it_closes() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let step = cuts_step(&rel, &content);
        let order = [
            "**Check the cuts against each other.**",
            "read the documents of each change back with `speclink artifact cat`",
            "- The same command, field, file or concept has the same name in every proposal.",
            "- No work is claimed by two changes, and none is left out because each of them points to the other.",
            "- `requirementOverlap` in `speclink plan --json`, the entries between two changes of this run: none has `conflict` true, and where both operations are MODIFIED, the text of the later change holds the edit of the earlier one.",
            "Fix what does not match yourself, with a write-back, and run `speclink validate` again for each change you fixed.",
            "Change only the changes of this run: a `conflict` with another change → tell the user, as the landscape check says.",
            "**Close once.**",
            "1. The summary of step 12, once for each change of this run.",
            "3. **Cuts not written**: each other cut that is not spun out or not finished, and why — the user did not name it, its creation or its validation failed, a fact is missing, or it depends on such a cut.",
            "then present the order once",
            "Name each prerequisite that is not recorded because its cut is not spun out.",
        ];
        assert_eq!(out_of_order(step, &order), None, "{rel}: check, fix, then close\n{step}");
    }
}

/// propose-skill「改到同一條需求時以前置變更的內文為底」: every active change that already
/// changes the requirement is a prerequisite — looked up before the delta is written, for a
/// single change too — and what it does to the requirement decides how this one is written.
#[test]
fn propose_builds_on_the_requirement_text_of_a_prerequisite() {
    for (rel, content) in claude_and_codex_on_both_sides("propose") {
        let rule = section_between(&rel, cuts_step(&rel, &content), "**A requirement that another change also changes.**", "**Check the cuts against each other.**");
        let order = [
            "This holds for every change, also when the conclusion plans no cuts.",
            "Before you write a requirement under `## MODIFIED Requirements`, find the other active changes whose `deltaCapabilities` in `speclink list --json` name the same spec",
            "the cuts written before this one, and changes that have nothing to do with this discussion",
            "speclink artifact cat specs/<capability> --change \"<other>\"",
            "One of them changes the same requirement → it is a prerequisite: record it with `speclink change depends`",
            "More than one does → build on the one written last, which holds the edits of the others.",
            "| MODIFIED | copy the whole requirement block from its delta and change that; the `BEFORE` note describes its version |",
            "| ADDED or RENAMED | do not modify that requirement, under its old name or its new one: write this behavior as an ADDED requirement with another name |",
            "| ADDED or RENAMED, and this behavior cannot stand as a requirement of its own | stop this change and report that it waits until the other one is archived |",
            "| REMOVED | do not modify that requirement. This behavior is still needed → write it as an ADDED requirement with another name |",
            "The other change already depends on this one → record nothing and build on the canonical spec",
            "At archive, the later change replaces the whole requirement with its own text",
            "`speclink validate` does not report it",
        ];
        assert_eq!(out_of_order(rule, &order), None, "{rel}: look, record, then write by the operation\n{rule}");
        let specs = section_between(&rel, &content, "For **specs** (one command per capability):", "Every later fix in this workflow");
        assert_has(
            &rel,
            specs,
            &["Before you write a MODIFIED requirement, look for another active change that also changes it, as step 5b says under **A requirement that another change also changes**."],
        );
    }
}

/// discuss-skill「先等的刀在結論寫明等什麼」: the marker's form and place, the four cases
/// that get it and the three that do not, what is said when the conclusion is presented,
/// and how the user continues once the condition is met.
#[test]
fn discuss_marks_only_the_cuts_that_cannot_be_written_yet() {
    for (rel, content) in claude_and_codex_on_both_sides("discuss") {
        let step = section_between(&rel, &content, "## Step 8: Write the conclusion", "## Step 9: Hand off");
        let rule = section_between(&rel, step, "**A cut that has to wait.**", "```bash");
        assert_has(
            &rel,
            rule,
            &[
                "Mark a cut only when its content cannot be written yet",
                "an indented sub-point in that cut's details: `- **Waits for**: <what it waits for>`",
            ],
        );
        let marked = section_between(&rel, rule, "- Mark it when", "- Do not mark it when");
        for case in [
            "the result of a measurement that is not made yet",
            "what the user decides after trying an earlier cut",
            "the release of an outside package or service",
            "the user asked to see the proposals of the first cuts before the later ones are written",
            "name the cuts the user has to see",
        ] {
            assert!(marked.contains(case), "{rel}: a marked case lacks {case:?}\n{marked}");
        }
        let unmarked = section_between(&rel, rule, "- Do not mark it when", "\n\n");
        for case in [
            "it can only start after an earlier cut is finished",
            "it changes a file that an earlier cut also changes",
            "it changes a requirement that an earlier cut also changes",
            "Write that as an ordinary detail of the cut.",
        ] {
            assert!(unmarked.contains(case), "{rel}: an unmarked case lacks {case:?}\n{unmarked}");
        }
        let command = format!("`{} --from-discussion <slug>`", propose_reference(&rel));
        assert_has(
            &rel,
            rule,
            &[
                "writes every cut without the marker in one run",
                "When you present the conclusion, list the cuts that wait and what each waits for; no cut waits → do not mention waiting.",
                &format!("the user runs {command} and names that cut"),
                "Do not re-conclude the discussion to remove the marker.",
            ],
        );
        let language = section_between(&rel, &content, "**Record language**", "Then fill the Context section once");
        assert_has(&rel, language, &["the word `none`, `**Waits for**`,"]);
        // Spinning cuts out in stages is about what can be written, not about what has landed.
        assert_lacks(&rel, &content, &["once A lands", "cut C after that"]);
        assert_has(&rel, step, &["**`--hold`**: add it (`speclink discuss conclude <slug> --hold --stdin`) when the conclusion plans several cuts, or a cut that has to wait"]);
        let staged = section_between(&rel, &content, "**Staged cuts — `--hold`.**", "**Archived by mistake?**");
        assert_has(
            &rel,
            staged,
            &["When the conclusion plans several cuts, or a cut that has to wait", "run `conclude` with `--hold` **once**", "The **last cut is spun out with `--last`**"],
        );
    }
}

/// improve-skill「改進結論標出先等的刀」「candidates 以討論記錄承載」: a scan's conclusion
/// marks its waiting cuts by the text discuss uses, shows the marker in the template, keeps
/// it in English, and holds the record on the same condition as discuss.
#[test]
fn improve_marks_the_waiting_cuts_the_way_discuss_does() {
    let waiting = |rel: &str, content: &str| {
        section_between(rel, content, "**A cut that has to wait.**", "Do not re-conclude the discussion to remove the marker.").to_string()
    };
    for ((rel, content), (discuss_rel, discuss)) in claude_and_codex_on_both_sides("improve").into_iter().zip(claude_and_codex_on_both_sides("discuss")) {
        assert_eq!(waiting(&rel, &content), waiting(&discuss_rel, &discuss), "{rel}: the rule reads the same as in discuss");
        let template = section_between(&rel, &content, "speclink discuss conclude improve-<scope> --stdin", "CONCLUSION_EOF\n```");
        assert_has(&rel, template, &["  - **Waits for**: ... (only for a cut whose content cannot be written yet — what it waits for)"]);
        let language = section_between(&rel, &content, "**Record language**", "command lines and code.");
        assert_has(&rel, language, &["the word `none`, `**Waits for**`,"]);
        assert_has(&rel, &content, &["**When the conclusion plans several cuts, or a cut that has to wait**, run `conclude` with `--hold` once"]);
        assert_lacks(&rel, &content, &["once A lands"]);
    }
}

// --- fixes that change the artifacts: the gate review and verify share ---

/// review-skill「修復迴圈的驗證門」, verify-skill「驗證修復迴圈的驗證門」: a fix that adds a
/// task or changes a Requirement is listed before the question, authorized by the answer,
/// and finished in the same run by the steps of ingest and apply; the next round's briefs
/// carry the changed passages and the new tasks. Three cases end the station with the
/// ticket kept and no stamp. A fix left half done is withdrawn as a whole when the user
/// does not want it; an `[M]` task goes only on the user's word. Both stations carry the
/// same text.
#[test]
fn the_verification_gate_finishes_a_fix_that_changes_the_artifacts() {
    let gate = |rel: &str, content: &str| section_between(rel, content, "**Verification gate**", "**Write-back: changing an artifact").to_string();
    for ((rel, content), (verify_rel, verify)) in claude_and_codex_on_both_sides("review").into_iter().zip(claude_and_codex_on_both_sides("verify")) {
        let gate_text = gate(&rel, &content);
        assert_eq!(gate_text, gate(&verify_rel, &verify), "{rel}: one gate for both stations");
        let skill = |name: &str| propose_reference(&rel).replace("propose", name);
        let ingest = format!("by steps 4 to 8 of `{}`", skill("ingest"));
        let apply = format!("by steps 5 and 7 of `{}`", skill("apply"));
        let steps = [
            "**The intent or scope changes** (the fix needs a new task, or changes what a Requirement means) → finish the fix in this same run",
            "**One exception, which takes precedence**: a `no-spec-change` change cannot switch its schema while its verify ticket is open",
            "It ends at the third stop below",
            "**A fix that adds a task or changes what a Requirement means**",
            "1. **List it before you ask.**",
            "the tasks the fix adds, one sentence each",
            "the Requirements it changes, each by name with what it changes to",
            "The user's choice to fix the finding authorizes what the list shows; do not ask again.",
            "2. **Update the artifacts**",
            &ingest,
            "do not ask a separate question: that is the first stop below",
            "In step 7, fix only what this fix brought in",
            "Go on only when `speclink validate \"<name>\"` passes.",
            "3. **Do the new tasks**",
            &apply,
            "only the non-`[M]` tasks this fix added",
            "`speclink task done --change \"<name>\" <task-id>`",
            "Every task that was there before keeps its checkbox as it is.",
            "After the last one, go on to step 4",
            "4. **Pass this gate**",
            "carry the changed passages and the text of the new tasks verbatim",
            "because the patch leaves the spec directory out",
            "When an earlier session made the fix, find both again",
            "A file that first changed after the last round stands in the patch with `attribution: \"new\"`",
            "an existing file that this fix changed for the first time",
            "Do not commit between the two rounds",
        ];
        assert_eq!(out_of_order(&gate_text, &steps), None, "{rel}: list, update, do the tasks, pass the gate\n{gate_text}");
        let no_errand = format!("Do not send the user to `{}` or `{}`", skill("ingest"), skill("apply"));
        assert_has(&rel, &gate_text, &[&no_errand, "A Requirement that no task covers and no code implements needs a new task."]);
        // The repair order of a no-spec-change change lives in verify's behavior check only.
        let repair_order = format!("the repair order in the behavior check of `{}` (step 8) applies to it", skill("verify"));
        assert_has(&rel, &gate_text, &[&repair_order]);

        // The gate names the steps of the two skills by number: the numbers must still
        // stand on the steps it means, and the step after each range must stay out of it.
        let borrowed = |name: &str| {
            let path = rel.replace("review", name);
            claude_and_codex_on_both_sides(name).into_iter().find(|(other, _)| *other == path).unwrap_or_else(|| panic!("{path}: not rendered")).1
        };
        assert_has(&rel, &borrowed("ingest"), &["\n4. **Select the change**", "\n5. **Update artifacts**", "\n7. **Analyze-Fix Loop**", "\n8. **Validation**", "\n9. **Re-judge soft dependencies**"]);
        assert_has(&rel, &borrowed("apply"), &["\n5. **Check project preferences**", "\n6. **Show current progress**", "\n7. **Implement tasks", "\n8. **Final check**"]);
        assert_has(&rel, &verify, &["\n8. **Verify Correctness**\n\n   **Behavior check**"]);

        let stops = section_between(&rel, &gate_text, "End this station as **scope changed**", "**A fix that stopped halfway**");
        assert_has(
            &rel,
            stops,
            &[
                "keep the ticket, record no new round, do not stamp",
                "say what is done and what is missing",
                "The fix can go two or more ways, or needs a Requirement changed that the list does not show",
                "The fix needs work only the user can do → write it into the tasks as an `[M]` task, finish the other chosen fixes, then name the task",
                "When the tasks already hold an `[M]` task for that work, add no second one.",
                "Do not check it off for the user.",
                "A write-back or a schema switch is refused, or `speclink validate` still fails after you corrected what it reports → report the error verbatim",
            ],
        );
        // The rule against editing the file directly stands once, in the Write-back text.
        assert_lacks(&rel, &gate_text, &["do not edit the file"]);

        let from = gate_text.find("**A fix that stopped halfway**").unwrap_or_else(|| panic!("{rel}: the gate does not say what happens to a half-done fix\n{gate_text}"));
        let withdraw = [
            "its open tasks stay unchecked while the user decides",
            "**The user says that they do not want the fix, or that they will not do its `[M]` task** → withdraw the whole fix",
            "1. Put back the code and the artifact passages that only this fix changed.",
            "2. When the fix added tasks, rewrite the lines of all of them in one write-back, the checked ones and the `[M]` ones included",
            "open one first with `speclink task undone",
            "3. Check off the open ones with `speclink task done",
            "**The user picks a next step that goes on without the fix, and says neither** →",
            "When only `[M]` tasks of the fix are open, change nothing",
            "withdraw the fix by the same steps, but leave its `[M]` tasks as they are",
            "In both cases the finding stays in the ticket.",
        ];
        assert_eq!(out_of_order(&gate_text[from..], &withdraw), None, "{rel}: the user's words decide what is withdrawn\n{gate_text}");
    }

    let asks = [
        ("review", "9. **Branch on the blocking set**", "**Validation (`phase: validation`)", "6. **Present both reports side by side**"),
        ("verify", "13. **Branch on the blocking set**", "**Validation (`phase: validation`)", "7. **Verify Completeness**"),
    ];
    for (name, ask, validation, next) in asks {
        for (rel, content) in claude_and_codex_on_both_sides(name) {
            assert_lacks(&rel, &content, &["Do not add or reopen tasks inside this loop", "before running the station again"]);
            let ask = section_between(&rel, &content, ask, "**Guardrails**");
            let listed_first = [
                "first show the **Verification gate**'s list for every finding whose fix adds a task or changes what a Requirement means",
                "with three options",
            ];
            assert_eq!(out_of_order(ask, &listed_first), None, "{rel}: the list stands before the question\n{ask}");
            let validation = section_between(&rel, &content, validation, next);
            assert_has(
                &rel,
                validation,
                &[
                    "the artifact passages the last fix edited and the text of the tasks it added",
                    // The other way out keeps its wording: a severe finding the fix did not cause.
                    "end this station as **scope changed / failed**: keep the ticket, do not stamp, and recommend a separate discovery or a spun-off change",
                ],
            );
        }
    }
}

// --- one answer that goes on: discuss opens the proposals, propose commits its documents ---

/// discuss-skill「結論後交棒單推 propose 入口」: with everything settled the hand-off is a
/// question with two options, and the first runs propose in the same conversation; a question
/// that the conclusion neither decides nor defers takes the option away and is named. The
/// other exits and the staged cuts stay.
#[test]
fn discuss_offers_to_open_the_proposals_when_everything_is_settled() {
    for (rel, content) in claude_and_codex_on_both_sides("discuss") {
        let command = format!("`{} --from-discussion <slug>`", propose_reference(&rel));
        let exit = section_between(&rel, &content, "- **The conclusion warrants its own change**", "- **The conclusion belongs in a change already in flight**");
        let offer = [
            &command,
            "it is the single next step once the conclusion is written",
            "A question is settled when the conclusion decides it or lists it under **Deferred**",
            "A line that says there is none, in any language, and a missing line hold no question",
            "The last round's Open line holds no unsettled question → ask with the **AskUserQuestion tool**",
            // The two options stand right behind the question they belong to.
            "as plain text and wait):\n  - **Open the proposals** — run",
            "now, in this conversation",
            "names the changes it writes in one run: every cut without a `**Waits for**` line",
            "with what it waits for",
            "- **Stop here** —",
            "no implementation starts after it",
            "The line still holds an unsettled question → do not offer **Open the proposals**: list the open questions",
        ];
        assert_eq!(out_of_order(exit, &offer), None, "{rel}: when it is offered, the two options, and when it is not\n{exit}");
        assert_lacks(&rel, exit, &["promote"]);
        // "Don't do this" and the other exits offer nothing.
        let others = section_between(&rel, &content, "- **The conclusion belongs in a change already in flight**", "### Mid-discussion spin-out");
        assert_lacks(&rel, others, &["Open the proposals"]);
        assert_has(&rel, others, &["- **The conclusion is \"don't do this\"** (a valid outcome) → conclude anyway (Step 8), then close the record out"]);

        // What this option leaves as it was.
        assert_has(
            &rel,
            &content,
            &[
                "**Discuss mode is for thinking, not implementing.** You may read files, search code, and investigate the codebase, but you NEVER write application code or implement features.",
                "In a multi-requirement discussion, one item can be filed the moment it is settled, while the record is still open; don't hold it hostage to the rest:",
                "Never require a conclusion before a mid-discussion promote, and never conclude the whole discussion early just to free one item.",
                "**Staged cuts — `--hold`.** When the conclusion plans several cuts, or a cut that has to wait (Step 8), run `conclude` with `--hold` **once**",
            ],
        );
        let guardrails = section_between(&rel, &content, "## Guardrails", "## Next steps");
        assert_has(&rel, guardrails, &["**Open the proposals** was offered only when everything was settled"]);
        let next = &content[content.find("## Next steps").unwrap()..];
        assert_has(&rel, next, &["The one exception is **Open the proposals** (Step 9)", &format!("The conclusion warrants its own change → {command}")]);
    }
}

/// propose-skill「提案寫完後問一次要不要提交文件」: one question for every change of the run,
/// after the landscape check; the lists and the message are on screen first; an unfinished
/// change and any other file stay out, and the user hears what that leaves behind; no push,
/// no landing report, no question about starting. Nothing finished, or specs that are not in
/// the checkout, leave nothing to commit and no question.
#[test]
fn propose_asks_once_whether_to_commit_the_documents() {
    for tool in [Tool::Claude, Tool::Codex] {
        let rel = format!("{} speclink-propose", tool.name());
        let content = render_skill("propose", tool, SpecLocation::InCheckout);
        let end = section_between(&rel, &content, "12. **End the workflow**", "## Rationalization Table");
        let steps = [
            "run the **Pending-change landscape check** below",
            "**Then ask once whether to commit the documents**, after the landscape check and before the Next steps",
            "One question covers every change of this run",
            "The workspace has no git, no change of this run is finished, or nothing of this run is uncommitted → skip it",
            "To commit: the documents of the changes this run finished, and the record of the source discussion",
            "Not included, and shown as such: the documents of a change that is not finished, every other discussion record and every other file",
            "Output both lists and the full commit message as visible text before you ask",
            "They state a commit convention → write the subject in its format and its language",
            "→ `speclink(<change-name>): <summary>`",
            "Several changes →",
            "`speclink(<discussion-slug>): <summary>`",
            "one `Change: <change-name>` line for each change",
            "**Commit the documents**",
            "**Leave them uncommitted**",
            "`git add` each listed file on its own",
            "commit those files alone",
            "Do not push, and do not run `speclink change landed`",
            "The commit fails → report git's message word for word; the documents stay in the workspace",
            "After either answer, present the Next steps. Do not ask whether to start the implementation.",
            "A change of this run is not finished → say that its documents are only in this checkout",
            "the discussion record already names it",
        ];
        assert_eq!(out_of_order(end, &steps), None, "{rel}: sort, show, ask once, commit\n{end}");
        assert_eq!(content.matches("ask once whether to commit the documents").count(), 1, "{rel}: the question stands once");
        assert_has(&rel, cuts_step(&rel, &content), &["5. The question whether to commit the documents (step 12), once for all changes of this run."]);
        // The landscape check hands on to the question instead of ending the run.
        let check = section_between(&rel, &content, "## Pending-change landscape check", "## Guardrails");
        assert_has(&rel, check, &["Run this check after the summary; the rest of step 12 and the Next steps come after it", "report the waves or the order, then go on with the rest of step 12"]);
        assert_lacks(&rel, check, &["and stop; never invoke"]);
        // The rule that the workflow never starts the implementation stays.
        assert_has(&rel, end, &["do not call **AskUserQuestion** to ask whether to apply"]);

        let remote = render_skill("propose", tool, SpecLocation::Elsewhere);
        assert_lacks(&rel, &remote, &["whether to commit the documents", "**Commit the documents**", "git commit", "git status"]);
        assert_has(&rel, &remote, &["The documents are on the Server, not in this checkout: there is nothing to commit, so do not offer it."]);
    }
}

/// skill-routing「出口交棒由技能結尾承載」: every flow skill ends with suggestions only. The
/// user's choice goes on in exactly two of them — the closing options of quality and "Open
/// the proposals" of discuss.
#[test]
fn only_quality_and_discuss_go_on_from_an_option() {
    let suggestions_only = "Suggestions only. This skill NEVER invokes any of them";
    let going_on = ["Open the proposals", "Stamp, archive and commit", "Stamp and commit", "The one exception is"];
    let flow = ["propose", "apply", "apply-with-worktree", "worktree-merge", "drift", "ingest", "review", "verify", "quality", "baseline", "discuss", "improve"];
    for name in flow {
        for (rel, content) in claude_and_codex_on_both_sides(name) {
            let next = &content[content.rfind("## Next steps").unwrap_or_else(|| panic!("{rel}: no Next steps"))..];
            assert_has(&rel, next, &[suggestions_only]);
            match name {
                "quality" => assert_has(&rel, next, &["The one exception is an option of step 4 that commits: the user's choice runs the steps that option names, and nothing after them."]),
                "discuss" => assert_has(&rel, next, &["The one exception is **Open the proposals** (Step 9): the user's choice runs propose in this conversation, and nothing after it."]),
                _ => assert_lacks(&rel, &content, &going_on),
            }
        }
    }
}
