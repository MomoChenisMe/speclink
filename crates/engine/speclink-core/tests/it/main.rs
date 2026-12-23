mod command_describe;
mod mode_resolution;
mod no_direct_fs;
mod no_process_env;
mod render_golden;
mod skill_authoring;
mod skill_verbization;

use speclink_core::skills::{self, RenderTarget, SpecLocation, Tool};

/// The skills that write straight into the spec folder, each with the reason the
/// spec-path guards skip it — `skill_authoring` by source file, `skill_verbization` by
/// rendered skill. Closed: a skill that is not listed here is checked.
const SPEC_FOLDER_WRITERS: &[(&str, &str)] = &[
    ("baseline", "writes the canonical specs straight into the spec folder; rendered for a checkout without the spec folder, it refuses first"),
    ("manual", "writes the manual pages into the spec folder; rendered for a checkout without the spec folder, its generation mode refuses first"),
];

/// The spec folder every rendering here uses: `openspec/` then marks a spec-folder path.
const SPEC_DIR: &str = "openspec";

/// The two files of a change folder that a skill may name only where the spec folder is.
const SPEC_FOLDER_FILE_NAMES: [&str; 2] = [".evidence.json", ".meta.yaml"];

/// Each line of `text` (newline included) with its byte offset, skipping fenced code
/// blocks and their fence lines: the skill-source checks must not read code as prose or
/// as a heading.
fn lines_outside_fences(text: &str) -> Vec<(usize, &str)> {
    let mut kept = Vec::new();
    let mut offset = 0;
    let mut in_fence = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        } else if !in_fence {
            kept.push((offset, line));
        }
        offset += line.len();
    }
    kept
}

/// A hard-coded `/speclink-<name>` skill reference, the name in group 1. The character
/// before it must not belong to a path, so `.claude/skills/speclink-apply` does not match.
fn slash_skill_reference() -> regex::Regex {
    regex::Regex::new(r"(?:^|[^A-Za-z0-9_./:])(/speclink-[a-z][a-z0-9-]*)").unwrap()
}

/// One skill as `tool` renders it, for one side of "the spec folder is in the checkout".
fn render_skill(name: &str, tool: Tool, location: SpecLocation) -> String {
    let skill = skills::registry().into_iter().find(|skill| skill.name == name).unwrap_or_else(|| panic!("{name} is not registered"));
    skills::render_skill_file_for(RenderTarget::Builtin(tool), &skill, SPEC_DIR, location)
}

/// The propose skill the way the tool behind `label` spells it. The label starts with the
/// tool's name, or with the folder of its skill files.
fn propose_reference(label: &str) -> &'static str {
    if label.trim_start_matches('.').starts_with("claude") { "/speclink-propose" } else { "$speclink-propose" }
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

/// `text` carries every needle; `label` names the skill file in the failure message.
fn assert_has(label: impl std::fmt::Display, text: &str, needles: &[&str]) {
    for needle in needles {
        assert!(text.contains(needle), "{label}: missing {needle:?}");
    }
}

/// `text` carries none of the needles; the counterpart of [`assert_has`].
fn assert_lacks(label: impl std::fmt::Display, text: &str, needles: &[&str]) {
    for needle in needles {
        assert!(!text.contains(needle), "{label}: must not carry {needle:?}");
    }
}
