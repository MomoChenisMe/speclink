//! Golden tests for skill rendering.
//!
//! Render targets: the built-in tools (claude, codex, copilot, pi, cursor) and custom descriptors
//! (neutral body, wording decided by `invocation`). The built-in snapshots lock their
//! output BIT-FOR-BIT — the neutral work must not drift them. The neutral snapshots pin
//! the cli and tool-call wordings. Two more snapshots pin what a project gets when the
//! spec folder is not in its checkout (a remote project, a host that embeds the engine):
//! Claude and the neutral tool-call form. Instruction files are not part
//! of the generated set (change: remove-marker-injection), so nothing here reads one.
//!
//! Regenerate goldens deliberately with: UPDATE_GOLDEN=1 cargo test -p speclink-core --test it render_golden::

use crate::{assert_has, assert_lacks, out_of_order};
use speclink_core::init;
use speclink_core::skills::{self, Tool};
use std::path::{Path, PathBuf};

pub(super) struct TempRoot {
    pub(super) dir: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let dir = std::env::temp_dir().join(format!(
            "speclink-render-golden-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempRoot { dir }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Collect every generated SKILL.md (registry order) as (relative path, content) pairs.
fn generated_files(root: &Path, skills_dir: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for skill in skills::registry() {
        let rel = format!("{skills_dir}/speclink-{}/SKILL.md", skill.name);
        let path = root.join(rel.split('/').collect::<PathBuf>());
        if let Ok(content) = std::fs::read_to_string(&path) {
            out.push((rel, content));
        }
    }
    out
}

/// Aggregate the generated files into one deterministic snapshot string.
fn snapshot(root: &Path, skills_dir: &str) -> String {
    generated_files(root, skills_dir)
        .into_iter()
        .map(|(rel, content)| format!("=== {rel} ===\n{content}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Line endings are normalized to LF on both sides: the rendered output mixes
/// the checkout's asset line endings (CRLF under core.autocrlf=true) with the
/// engine's own `\n` formatting, so a byte-level comparison would depend on
/// the machine's git config rather than on the content.
fn normalize_eol(s: &str) -> String {
    s.replace("\r\n", "\n")
}

/// Compare `actual` with `tests/golden/<name>`; `UPDATE_GOLDEN=1` writes it
/// instead. Shared by every golden of this test binary.
pub(crate) fn assert_matches_golden(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name);
    let actual = normalize_eol(actual);
    if std::env::var("UPDATE_GOLDEN").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("missing golden {name} — generate it with UPDATE_GOLDEN=1 after reviewing the output")
    });
    assert_eq!(
        actual,
        normalize_eol(&expected),
        "rendered output drifted from golden {name} (regenerate deliberately with UPDATE_GOLDEN=1)"
    );
}

// --- built-in targets: bit-level regression locks ---

#[test]
fn claude_rendering_is_bit_identical_to_golden() {
    let root = TempRoot::new("claude");
    init::init(&root.dir, &[Tool::Claude], true, "speclink").unwrap();
    assert_matches_golden(
        "claude.snapshot.md",
        &snapshot(&root.dir, ".claude/skills"),
    );
}

#[test]
fn codex_rendering_is_bit_identical_to_golden() {
    let root = TempRoot::new("codex");
    init::init(&root.dir, &[Tool::Codex], true, "speclink").unwrap();
    assert_matches_golden(
        "codex.snapshot.md",
        &snapshot(&root.dir, ".agents/skills"),
    );
}

#[test]
fn copilot_rendering_is_bit_identical_to_golden() {
    let root = TempRoot::new("copilot");
    init::init(&root.dir, &[Tool::Copilot], true, "speclink").unwrap();
    assert_matches_golden(
        "copilot.snapshot.md",
        &snapshot(&root.dir, ".github/skills"),
    );
}

#[test]
fn pi_rendering_is_bit_identical_to_golden() {
    let root = TempRoot::new("pi");
    init::init(&root.dir, &[Tool::Pi], true, "speclink").unwrap();
    assert_matches_golden("pi.snapshot.md", &snapshot(&root.dir, ".pi/skills"));
}

#[test]
fn cursor_rendering_is_bit_identical_to_golden() {
    let root = TempRoot::new("cursor");
    init::init(&root.dir, &[Tool::Cursor], true, "speclink").unwrap();
    assert_matches_golden("cursor.snapshot.md", &snapshot(&root.dir, ".cursor/skills"));
}

/// The second policy dimension. The snapshots above lock the DEFAULT generation set
/// (worktree off), which contains neither gated skill — without this, their rendered
/// content is locked nowhere. One tool target is enough: the gate adds the same two
/// skills either way, and the codex wording is already covered by the content tests
/// and the neutral snapshots.
#[test]
fn claude_rendering_with_the_worktree_policy_on_is_bit_identical_to_golden() {
    let root = TempRoot::new("claude-worktree");
    init::init(&root.dir, &[Tool::Claude], true, "speclink").unwrap();
    std::fs::write(
        root.dir.join("speclink").join("config.yaml"),
        "schema: spec-driven\nworktree: true\n",
    )
    .unwrap();
    init::update(&root.dir, false).unwrap();
    assert_matches_golden(
        "claude-worktree.snapshot.md",
        &snapshot(&root.dir, ".claude/skills"),
    );
}

// --- the spec folder is not in the checkout: what a remote project and an embedding host get ---

const REMOTE_URL: &str = "https://team.example.com/api/speclink/v1/projects/foo";

/// Spec workspace-tools「技能依規格是否在 checkout 渲染」: the Claude skills of a
/// remote project.
#[test]
fn claude_rendering_for_a_remote_project_is_bit_identical_to_golden() {
    let root = TempRoot::new("claude-remote");
    init::init_remote(&root.dir, &[Tool::Claude], true, REMOTE_URL, None).unwrap();
    assert_matches_golden("claude-remote.snapshot.md", &snapshot(&root.dir, ".claude/skills"));
}

/// Same requirement: the neutral tool-call skills of a remote project — the form an
/// embedding host renders for its own agent.
#[test]
fn neutral_tool_call_rendering_for_a_remote_project_is_bit_identical_to_golden() {
    let remote = format!("remote:\n  url: {REMOTE_URL}\n");
    let root = neutral_project("neutral-tool-call-remote", "tool-call", &remote);
    assert_matches_golden("neutral-tool-call-remote.snapshot.md", &snapshot(&root.dir, ".xyz/skills"));
}

// --- commit skill: confirmation gate requires visible plan + message ---

/// Spec requirement commit 確認閘門所見即所簽: the rendered commit skill must
/// generate the commit message before the user-confirmation step, and its
/// guardrails must forbid asking for confirmation before the plan and message
/// have been output as visible text.
#[test]
fn commit_skill_confirmation_gate_sees_plan_and_message() {
    let cases = [
        ("commit-gate-claude", Tool::Claude, ".claude/skills"),
        ("commit-gate-codex", Tool::Codex, ".agents/skills"),
    ];
    for (tag, tool, skills_dir) in cases {
        let root = TempRoot::new(tag);
        init::init(&root.dir, &[tool], true, "speclink").unwrap();
        let rel = format!("{skills_dir}/speclink-commit/SKILL.md");
        let content = std::fs::read_to_string(root.dir.join(rel.split('/').collect::<PathBuf>()))
            .expect(&rel);
        let generate = content
            .find("**Generate commit message**")
            .unwrap_or_else(|| panic!("{rel}: missing generate-commit-message step"));
        let confirm = content
            .find("**User confirmation**")
            .unwrap_or_else(|| panic!("{rel}: missing user-confirmation step"));
        assert!(
            generate < confirm,
            "{rel}: the commit message must be generated before the user-confirmation step"
        );
        assert!(
            content.contains("output as visible message text"),
            "{rel}: guardrails must require the plan and message to be visible before AskUserQuestion"
        );
        assert!(
            content.contains("must not reference content"),
            "{rel}: guardrails must forbid referencing content that was never displayed"
        );
    }
}

// --- archive / commit skills: trace 與 evidence gate 的技能敘述 ---

/// Spec archive-skill「trace 與 evidence 的技能敘述」Scenario「技能檔無刪除
/// 步驟、整潔要求與守門敘述殘留」: the rendered archive skill must not instruct
/// anyone to delete the evidence record, demand a clean work tree before a bulk
/// archive, or describe an evidence gate — all three obligations are retired.
#[test]
fn archive_skill_has_no_deletion_clean_tree_or_evidence_gate_residue() {
    for (rel, content) in skill_for_both_tools("archive-residue", "archive") {
        for forbidden in [
            "rm -f .speclink/touched",
            "Clean up tracking file",
            "Clean work tree required",
            "requires a clean work tree",
            "--waive-evidence",
            "evidence gate",
            "Evidence stale",
        ] {
            assert!(
                !content.contains(forbidden),
                "{rel}: retired instruction still present: {forbidden:?}"
            );
        }
    }
}

/// Same requirement, Scenario「trace 與提示敘述到位」: @trace is described as two
/// fields injected unconditionally with no file list, and the zero-evidence note
/// is described as a note (not a refusal) with when to act on it.
#[test]
fn archive_skill_describes_two_field_trace_and_the_zero_evidence_note() {
    for (rel, content) in skill_for_both_tools("archive-trace-note", "archive") {
        for needle in [
            // @trace: 兩欄、一律注入、無檔案清單
            "`source` (the change\n   name) and `updated` (the archive timestamp: RFC 3339 with the local offset, to the\n   second)",
            "Injection is unconditional",
            "the canon carries no file list",
            // 零證據提示：出現條件、非拒絕、應對
            "no task evidence recorded for change",
            "It is a note, not a refusal",
            "spec-only or docs-only change earns no code evidence",
            "speclink-apply` before archiving",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing trace/note phrase {needle:?}"
            );
        }
    }
}

/// Spec trace-skill「問題對應與敘事答案」＋「evidence 缺失的靜默補查」: the
/// generated skill walks canon pass → trace --json → discussions/proposals →
/// evidence files → live code, and the git fallback is a best-effort lead that
/// never stops the answer.
#[test]
fn trace_skill_walks_the_chain_and_treats_git_lookup_as_best_effort() {
    for (rel, content) in skill_for_both_tools("trace-chain", "trace") {
        for needle in [
            // canon pass → 鏈 → 討論／提案 → evidence → live code 的順序骨架
            "Run `speclink list --specs --json`",
            "`speclink show <name> --item-type spec`",
            "Run `speclink trace <capability> --json`",
            "`speclink discuss show <slug>`",
            // evidence null 的 git 反查＝盡力線索、永不中止
            "best-effort leads, not guarantees",
            "never stop, and never ask the user to supply a missing record",
            // live code 收尾
            "must come from the current code",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing chain-walk phrase {needle:?}"
            );
        }
    }
}

/// Spec trace-skill「evidence 缺失的靜默補查」× Example「反查 add-auth 時的命中」: the
/// lookup matches the whole commit message, so a change named only in the body is found,
/// and a commit that only names another change with a longer name is no hit.
#[test]
fn trace_skill_looks_a_change_up_in_the_whole_commit_message() {
    for (rel, content) in skill_for_both_tools("trace-lookup", "trace") {
        let step = section_between(&rel, &content, "4. **Locate the touched code**", "5. **Let live code have the last word**");
        assert_has(
            &rel,
            step,
            &[
                "`git log -F --grep=\"<change-name>\" --name-only --diff-merges=first-parent`",
                "lists the files of each hit, a merge commit included",
                "subject and body",
                "the body's `Change:` line",
                "Drop a commit that only names another change with a longer name (`add-auth-remote` when you look up `add-auth`)",
                "Nothing found → answer from the discussion and proposal content",
            ],
        );
        assert_lacks(&rel, step, &["match commit subjects"]);
    }
}

/// Spec trace-skill「查無規格的考古降級」＋「降級不可見原則」: no-spec questions go to
/// codebase archaeology in the same answer format, and the answer never describes how it
/// was found — a rule of behavior, not a list of banned words. The harness-limits section
/// wins over it.
#[test]
fn trace_skill_never_describes_how_the_answer_was_found() {
    for (rel, content) in skill_for_both_tools("trace-degrade", "trace") {
        assert_has(
            &rel,
            &content,
            &[
                "Do NOT reply \"no spec found\"",
                "`git log -S` and `git blame`",
                "identical whether it was assembled from the chain, from git history, or from code archaeology",
            ],
        );
        // The rule stands where the answer is written; the closing checklist points to it.
        let compose = section_between(&rel, &content, "7. **Compose the answer**", "**Output**");
        assert_has(
            &rel,
            compose,
            &[
                "The answer does not describe how it was found",
                "it does not say which record is missing or where you looked instead",
                "natural citations of one story",
                "A word that the question or a source uses stays as it is",
                "When this file opens with a `## Harness limits` section, that section wins: say which steps you skipped because of it",
            ],
        );
        let rules = trace_guardrails(&rel, &content);
        assert_has(&rel, rules, &["The answer does not describe how it was found, and it names the steps that a `## Harness limits` section made you skip (step 7)"]);
        assert_lacks(&rel, rules, &["natural citations of one story"]);
        // The old wording: a banned-word list, and a rule that hid an open point too.
        assert_lacks(
            &rel,
            &content,
            &["internal pipeline words", "\"degraded\"", "\"fallback\"", "\"old era\"", "no evidence recorded", "never what the reader sees"],
        );
    }
}

/// Spec trace-skill「查遍來源仍沒有答案時說明」: a point that no source answers is named in
/// `**Not found**` with the places searched — never filled with a guess, never left out in
/// silence; the section is absent when every point has an answer, and a step the harness
/// limits skipped is not a place that was searched.
#[test]
fn trace_skill_names_what_no_source_answers() {
    for (rel, content) in skill_for_both_tools("trace-not-found", "trace") {
        let content = normalize_eol(&content);
        let compose = section_between(&rel, &content, "7. **Compose the answer**", "**Output**");
        assert_has(
            &rel,
            compose,
            &[
                "You searched every source and a point of the question still has no answer",
                "put that point in the `**Not found**` section, one line per point, with the places you searched",
                "Do not fill it with a guess",
                "Every point has an answer → leave the section out",
                "A step you skipped because of a `## Harness limits` section is not a place you searched",
            ],
        );
        let template = section_between(&rel, &content, "**Output**", "**Guardrails**");
        let sources = position(&rel, template, "**Sources**");
        let not_found = position(&rel, template, "**Not found**\n- <point of the question> — searched: <places>");
        assert!(sources < not_found, "{rel}: the open points close the answer");
        let rules = trace_guardrails(&rel, &content);
        assert_has(&rel, rules, &["a claim you cannot source is left out", "goes into `**Not found**`"]);
        assert_lacks(&rel, rules, &["gets qualified or dropped"]);
    }
}

/// The closing checklist of a generated trace skill.
fn trace_guardrails<'a>(rel: &str, content: &'a str) -> &'a str {
    &content[position(rel, content, "**Guardrails**")..]
}

/// The numbered steps of a generated lookup skill: from `**Steps**` to `**Output**`.
fn lookup_steps<'a>(rel: &str, content: &'a str) -> &'a str {
    &content[position(rel, content, "**Steps**")..position(rel, content, "**Output**")]
}

/// Spec lookup-skill「查詢順序與讀取上限」: the six steps run in a fixed order,
/// the `--detail` listing runs only when no name matched, every read has a limit
/// of 3 with the rest named as not read, and a change in a worktree is read there.
#[test]
fn lookup_skill_runs_the_steps_in_order_within_the_read_limits() {
    for (rel, content) in skill_for_both_tools("lookup-order", "lookup") {
        let mut last = 0;
        for step in [
            "Run `speclink list --json`",
            "Run `speclink list --specs --json` and match",
            "run `speclink list --specs --json --detail`",
            "`speclink show <capability> --item-type spec`",
            "`speclink artifact cat specs/<capability> --change <name>`",
            "`speclink discuss search <keyword>... --json`",
            "`speclink discuss show <slug>`",
        ] {
            let at = position(&rel, &content, step);
            assert!(at > last, "{rel}: {step:?} is out of order");
            last = at;
        }
        for needle in [
            // 名稱命中的變更，它要改的規格也是候選
            "or when it is in the `deltaCapabilities` of a change whose name matches",
            // `--detail` 只在沒有名稱命中時執行
            "No name matches → run `speclink list --specs --json --detail`",
            "Run it only in this case",
            "a spec whose summary matches is a candidate",
            // 只有正式規格的候選才用 show 讀；變更要新增的規格還沒有正式規格
            "Take the candidates that `speclink list --specs --json` listed",
            "it has no canonical spec yet, and step 4 reads its delta",
            // 三個讀取上限，超過的只列名稱（討論只列 slug）
            "Read the first 3 with `speclink show <capability> --item-type spec`",
            "Every other canonical candidate goes into the answer by name, as not read.",
            "Read at most 3 deltas",
            "every other such change goes into the answer by name, as not read",
            "read at most 3 records",
            "every other hit goes into the answer by its slug",
            "At most 3 specs, 3 deltas and 3 discussion records were read",
            // 變更在 worktree 裡時到那份副本讀
            "run the command from its `worktree.path`",
            // 規格已回答時不搜尋討論
            "Steps 3 and 4 answer the whole question → skip this step.",
        ] {
            assert!(content.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec lookup-skill「答案逐句標示來源」＋「查不到時照實回答」: every statement
/// sits in one of three source classes, a spec and a delta that differ are both
/// given, and an empty or failed search is reported with what was searched.
#[test]
fn lookup_skill_cites_a_source_class_and_reports_what_it_searched() {
    for (rel, content) in skill_for_both_tools("lookup-sources", "lookup") {
        for needle in [
            // 三種來源與各自的說法
            "| canonical spec | in effect | the capability and the requirement title |",
            "| change in flight | not in effect yet — it becomes canonical when the change is archived | the change and the capability |",
            "| discussion | decided, not written into a spec yet | the slug |",
            "A record without a Conclusion decides nothing: say that the topic is still under discussion.",
            // 兩者不同時都寫
            "give both: the rule now, and what it becomes when that change is archived",
            // 只有進行中的變更提到時，先說正式規格還沒有涵蓋
            "No canonical spec covers the topic, and a change in flight does → start the answer with one sentence that says no canonical spec covers it yet",
            "Do not fill a gap from code, from general knowledge or with a guess.",
            // 查不到時列出查過的範圍
            "list what you searched",
            "how many canonical specs you compared the keywords against",
            "**Searched**: <N> canonical specs compared",
            // 指令失敗時寫出指令與錯誤
            "name the command and its error message, and say which part you did not check",
            "Do not report that part as \"not covered\".",
            // 列出正式規格之前不得說沒有涵蓋
            "Never say that the specs do not cover a topic, or that a document is not a canonical spec, before step 2 listed the canonical specs.",
        ] {
            assert!(content.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec lookup-skill「唯讀且不依賴其他技能」: the Claude render is a read-only
/// fork, the Codex render is not; the numbered steps name no other skill and run
/// no git. The read-verbs-only half sits with the command extraction, in
/// speclink-verbs/tests/skill_commands.rs.
#[test]
fn lookup_skill_is_read_only_and_names_no_skill_in_its_steps() {
    for (rel, content) in skill_for_both_tools("lookup-readonly", "lookup") {
        let claude = rel.starts_with(".claude/");
        assert_eq!(content.contains("context: fork\nagent: Explore\n"), claude, "{rel}: fork frontmatter");
        assert_eq!(content.contains("disallowedTools"), claude, "{rel}: disallowedTools");

        let steps = lookup_steps(&rel, &content);
        for skill_reference in ["speclink-", "speclink:"] {
            assert!(!steps.contains(skill_reference), "{rel}: a numbered step names a skill ({skill_reference})");
        }
        assert!(!steps.contains("`git "), "{rel}: a numbered step runs git");
    }
}

/// Spec skill-routing「入口路由由技能描述承載」＋「出口交棒由技能結尾承載」for
/// lookup: the description opens with its trigger, trace and manual do not carry
/// that trigger, and the closing referrals are suggestions only.
#[test]
fn lookup_skill_routes_by_its_description_and_ends_with_suggestions_only() {
    let description = |name: &str| {
        skills::registry()
            .into_iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("the {name} skill is registered"))
            .description
    };
    let lookup = description("lookup");
    for needle in ["what the specs say about a topic", "a change in flight"] {
        assert!(lookup.contains(needle), "the lookup description must state {needle:?}: {lookup}");
    }
    for other in ["trace", "manual"] {
        assert!(
            !description(other).contains("what the specs say"),
            "the {other} description must not carry the lookup trigger"
        );
    }
    for (rel, content) in skill_for_both_tools("lookup-route", "lookup") {
        assert!(content.contains("\ndescription: \"Use when "), "{rel}: the description must open with `Use when `");
        let related = content
            .lines()
            .find(|l| l.starts_with("**Related skills**"))
            .unwrap_or_else(|| panic!("{rel}: no Related skills section"));
        assert!(related.contains("suggestions only"), "{rel}: {related}");
    }
}

/// Spec verify-evidence「task done 寫入逐任務 evidence」的技能面: the commit
/// skill's file attribution reads the change's record through the evidence verb,
/// falls back to the pre-move path, and — the spec folder being in this checkout —
/// treats the record file itself as part of the commit.
#[test]
fn commit_skill_attributes_files_from_the_change_directory_record() {
    for (rel, content) in skill_for_both_tools("commit-evidence", "commit") {
        for needle in [
            "`speclink evidence show \"<change-name>\" --json`",
            "the pre-move location `.speclink/touched/<change-name>.json`",
            "including `.evidence.json` itself, which is version-controlled and belongs to this change's commit",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing evidence-record phrase {needle:?}"
            );
        }
    }
}

// --- archive / commit skills: 封存這一端接 plan ---

/// Spec archive-skill「未指名時的候選清單依 plan 順序」＋「封存完成後的收尾提交
/// 提醒」Scenario「封存後提示下一個可開工」: the rendered archive skill lists
/// candidates from `speclink plan --json` (labelled by `archiveAfter`, plus
/// `blockedBy` when a prerequisite is unarchived, falling back to `list --json`
/// when plan fails) and closes with the next-ready hint — a reminder only, never
/// an apply run.
#[test]
fn archive_skill_lists_plan_candidates_and_hands_off_the_next_ready_change() {
    for (rel, content) in skill_for_both_tools("archive-plan-handoff", "archive") {
        for needle in [
            // 第 1 步：候選依 plan 順序、標 archiveAfter（空「可封存」）與未封存前置、
            // plan 失敗退回 list
            "list the candidates from its `changes` array",
            "Label each candidate with its `archiveAfter`",
            "「可封存」",
            "「等 <archiveAfter 的名稱> 封存」",
            "「前置 <blockedBy 的名稱> 未封存」",
            "fall back to `speclink list --json`",
            // 3b：先封存 archiveAfter、重讀同名 requirement 對照正式規格重寫；衝突（都帶進或
            // 都拿走）先改掉其中一邊；不以 drift 當補救；記下排在本 change 之後的 change
            "plan 建議先封存 <archiveAfter 的名稱>",
            "對照正式規格重寫",
            "或都移除（或改名掉）它",
            "先改掉其中一邊",
            "宣告前置 <blockedBy 的名稱> 尚未封存",
            "Do not offer `speclink drift` as the remedy",
            "keep the list for it",
            "even when none of the hints above applies",
            // 封存後：提醒排在後面的 change 先對照正式規格重寫再封存
            "<那些 change 的名稱> 要在 <name> 之後封存",
            // 尾段：下一個可開工、worktree 政策開時列可並行名單、僅提醒
            "plan 的下一個可開工：<next>",
            "apply <next>",
            "apply-with-worktree <name>",
            // 分岔表第 3–5 列：政策關只提 next、next 為 null 或成環不提
            "name `next` alone",
            "say nothing about ordering",
            "never run apply yourself",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing plan hand-off phrase {needle:?}"
            );
        }
        // 舊字面不得殘留：阻擋不再來自「動到同一份規格」，drift 也不是重疊的補救；
        // 提示用「正式規格」（LANGUAGE.md），不用沒說明的「合併閘」。
        for gone in ["跑 drift", "動到同一份規格", "無阻擋", "對照正典", "合併閘"] {
            assert!(!content.contains(gone), "{rel}: stale wording {gone:?}");
        }
        // 三處 plan 呼叫：第 1 步候選、3b 順序提示、封存後的下一個可開工。
        assert_eq!(
            content.matches("speclink plan --json").count(),
            3,
            "{rel}: plan is consulted in step 1, step 3b and after the archive"
        );
    }
}

/// Spec commit-skill「先封存子流程的順序提示與收尾提醒」: the archive sub-flow
/// carries the archive skill's pre-archive order hint before `speclink archive`
/// runs, and after a successful archive reminds about the manual and hands off
/// the next-ready change — reminders only.
#[test]
fn commit_skill_archive_sub_flow_carries_the_order_hint_and_the_hand_off() {
    for (rel, content) in skill_for_both_tools("commit-plan-handoff", "commit") {
        let hint = content
            .find("plan 建議先封存")
            .unwrap_or_else(|| panic!("{rel}: missing the pre-archive order hint"));
        let archive = content
            .find("**7a-iii. Archive execution")
            .unwrap_or_else(|| panic!("{rel}: missing the archive execution step"));
        assert!(
            hint < archive,
            "{rel}: the order hint must come before `speclink archive` runs"
        );
        for needle in [
            // 三種提示：先封存 archiveAfter 並對照正式規格重寫、衝突先改掉其中一邊、宣告前置
            // 未封存；三者皆空、目標不在 plan、plan 失敗都靜默進封存；封存後提醒排在後面的
            // change 重寫
            "plan 建議先封存 <archiveAfter 的名稱>",
            "對照正式規格重寫",
            "先改掉其中一邊",
            "keep the list for it",
            "<那些 change 的名稱> 要在 <name> 之後封存",
            "宣告前置 <blockedBy 的名稱> 尚未封存",
            "say nothing about ordering and continue",
            "manual/` directory",
            "plan 的下一個可開工：<next>",
            "apply <next>",
            "never run apply yourself",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing sub-flow reminder {needle:?}"
            );
        }
        // 兩處 plan 呼叫：封存前的順序提示、封存後的下一個可開工。
        assert_eq!(
            content.matches("speclink plan --json").count(),
            2,
            "{rel}: plan is consulted before the archive and after it"
        );
        // 與 archive 同一組舊字面：drift 不是重疊的補救（SHALL NOT 寫「跑 drift 即可」），
        // 提示用「正式規格」、不用沒說明的「合併閘」。
        for gone in ["跑 drift", "對照正典", "合併閘"] {
            assert!(!content.contains(gone), "{rel}: stale wording {gone:?}");
        }
    }
}

/// A block that two assets spell out word for word, whitespace-collapsed so the
/// list indentation and line wrapping of each file drop out of the comparison.
fn shared_block(content: &str, start: &str, end: &str) -> String {
    let from = content
        .find(start)
        .unwrap_or_else(|| panic!("missing shared block start {start:?}"));
    let rest = &content[from..];
    let to = rest
        .find(end)
        .unwrap_or_else(|| panic!("missing shared block end {end:?}"))
        + end.len();
    rest[..to].split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Spec commit-skill「先封存子流程的順序提示與收尾提醒」: the commit sub-flow
/// carries the SAME order hint, manual reminder and next-ready hand-off as the
/// archive skill. Both assets spell them out by hand (no render-time injection),
/// so this lock is what keeps them from drifting one wording tweak at a time.
#[test]
fn archive_and_commit_skills_share_the_plan_hand_off_wording() {
    let archives = skill_for_both_tools("share-archive", "archive");
    let commits = skill_for_both_tools("share-commit", "commit");
    for ((archive_rel, archive), (commit_rel, commit)) in archives.iter().zip(commits.iter()) {
        for (start, end) in [
            (
                "`speclink plan --json` and find the target change in its `changes` array",
                "say nothing about ordering and continue.",
            ),
            (
                "the manual may be stale now",
                "that is the manual skill's report.",
            ),
            (
                "When the plan order hint noted changes that list",
                "never run the ingest yourself.",
            ),
            (
                "`speclink plan --json` and hand the user the next change to start",
                "never run apply yourself.",
            ),
        ] {
            assert_eq!(
                shared_block(archive, start, end),
                shared_block(commit, start, end),
                "{archive_rel} and {commit_rel}: the block starting {start:?} must read the same"
            );
        }
    }
}

// --- review skill: locale binds the whole output chain ---

/// Spec requirement: 審查產出的語言綁定 — the review skill binds the resolved
/// `locale` across the whole output chain (sub-agent briefs, the round
/// presentation, the ticket record), keeps severity labels and axis prefixes
/// in English, and defaults to English when `locale` is absent.
#[test]
fn review_skill_binds_locale_across_output_chain() {
    let cases = [
        ("review-locale-claude", Tool::Claude, ".claude/skills"),
        ("review-locale-codex", Tool::Codex, ".agents/skills"),
    ];
    for (tag, tool, skills_dir) in cases {
        let root = TempRoot::new(tag);
        init::init(&root.dir, &[tool], true, "speclink").unwrap();
        let rel = format!("{skills_dir}/speclink-review/SKILL.md");
        let content = std::fs::read_to_string(root.dir.join(rel.split('/').collect::<PathBuf>()))
            .expect(&rel);
        for needle in [
            "finding descriptions are written in that language",
            "severity labels, the `Standards:` / `Correctness:` axis prefixes, file paths, and command lines stay in English",
            "If `locale` is absent, everything is English",
            "never translate",
        ] {
            assert!(
                content.contains(needle),
                "{rel}: missing locale-binding phrase {needle:?}"
            );
        }
    }
}

// --- every product skill: the shared conversation-language paragraph ---

pub(super) const CONVERSATION_LANGUAGE_OPENING: &str = "**Conversation language**:";
pub(super) const CONVERSATION_WORDING_OPENING: &str = "**Conversation wording**:";

/// The two paragraphs sit exactly once each, the wording paragraph right after the
/// language paragraph, between `after` (the frontmatter close, the fork preamble or
/// the invocation note) and the first line of the skill's own body.
fn assert_conversation_language_before_body(rel: &str, content: &str, body: &str, after: &str) {
    let content = normalize_eol(content);
    for opening in [CONVERSATION_LANGUAGE_OPENING, CONVERSATION_WORDING_OPENING] {
        assert_eq!(content.matches(opening).count(), 1, "{rel}: {opening} appears exactly once");
    }
    // Both paragraphs, word for word and in order, with one blank line between them.
    let source = normalize_eol(include_str!("../../assets/skills/conversation-language.md"));
    assert!(content.contains(source.trim()), "{rel}: the paragraphs must match their source word for word");
    assert!(
        content.contains("keep the language it is written in"),
        "{rel}: missing the keep-the-existing-language rule"
    );
    let paragraph = content.find(CONVERSATION_LANGUAGE_OPENING).unwrap();
    let after_at = content
        .find(after)
        .unwrap_or_else(|| panic!("{rel}: missing {after:?}"));
    // Up to the first inline code or placeholder: those are rewritten per target.
    let first_line = body.lines().next().unwrap().split(['`', '{']).next().unwrap();
    let body_at = content
        .find(first_line)
        .unwrap_or_else(|| panic!("{rel}: missing the body's first line {first_line:?}"));
    let wording = content.find(CONVERSATION_WORDING_OPENING).unwrap();
    assert!(
        after_at < paragraph && paragraph < wording && wording < body_at,
        "{rel}: the paragraphs must sit after {after:?} and before the body"
    );
}

pub(super) fn read_generated(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel.split('/').collect::<PathBuf>())).expect(rel)
}

/// Spec skill-authoring「技能共用的對話語言段落」: every rendered product skill
/// carries the shared paragraph once, word for word whatever the `locale`, after
/// the frontmatter (and the fork preamble or the invocation note) and before its
/// own body; the raw body that `instructions --skill` prints does not.
#[test]
fn every_product_skill_carries_conversation_language_once() {
    let source = normalize_eol(include_str!("../../assets/skills/conversation-language.md"));
    let paragraph = source.trim();
    // The paragraphs do not follow the `locale` or the `conversation`: the skill reads
    // the effective wording when it runs.
    for (locale, locale_line) in [
        ("tw", "locale: tw\n"),
        ("ja", "locale: ja\n"),
        ("en", "locale: en\n"),
        ("unset", ""),
        ("plain", "conversation: plain\n"),
        ("technical", "conversation: technical\n"),
    ] {
        for tool in Tool::ALL {
            let skills_dir = tool.skills_dir();
            // The worktree-gated skills render only with the policy on.
            let config = format!("schema: spec-driven\nworktree: true\n{locale_line}");
            let tag = format!("conversation-{locale}-{}", tool.name());
            let root = workspace_for(&tag, tool, Some(&config));
            for skill in skills::registry() {
                if skill.claude_only && tool != Tool::Claude {
                    continue;
                }
                let rel = format!("{skills_dir}/speclink-{}/SKILL.md", skill.name);
                let content = read_generated(&root.dir, &rel);
                assert_conversation_language_before_body(&rel, &content, skill.body, "\n---\n");
                assert!(
                    normalize_eol(&content).contains(paragraph),
                    "{rel} (locale {locale}): the paragraph must match its source word for word"
                );
            }
            if tool == Tool::Claude {
                let rel = format!("{skills_dir}/speclink-drift/SKILL.md");
                let drift = read_generated(&root.dir, &rel);
                let drift_body = skills::skill_body("drift").unwrap();
                assert_conversation_language_before_body(
                    &rel,
                    &drift,
                    drift_body,
                    "When no change name is provided",
                );
            }
        }
    }

    // A descriptor declared in .speclink.yaml, rendered through `update`.
    let root = neutral_project("conversation-descriptor", "cli", "");
    for skill in skills::registry() {
        if skill.claude_only || skill.worktree_gated {
            continue;
        }
        let rel = format!(".xyz/skills/speclink-{}/SKILL.md", skill.name);
        let content = read_generated(&root.dir, &rel);
        assert_conversation_language_before_body(&rel, &content, skill.body, "## Invocation");
    }

    for skill in skills::registry() {
        let body = skills::skill_body(skill.name).unwrap();
        for opening in [CONVERSATION_LANGUAGE_OPENING, CONVERSATION_WORDING_OPENING] {
            assert!(!body.contains(opening), "instructions --skill {}: the raw body must not carry {opening}", skill.name);
        }
    }
}

/// Specs discuss-skill「討論記錄的撰寫語言依 locale」, improve-skill「改進討論記錄的
/// 撰寫語言依 locale」, config-skill「技能規定起草內容的撰寫語言依 locale」 and
/// audit-skill「獨立模式報告的撰寫語言依 locale」: each binding sits in the step that
/// writes the output, reads `locale` from `workflow-config show --json`, and keeps
/// the fixed tokens in English.
#[test]
fn document_skills_bind_locale() {
    let field_labels = "`**Focus**:`, `**Position**:`, `**Ruled out**:`, `**Open**:`";
    let null_english = "`tw` Traditional Chinese, `ja` Japanese, `en` or null English";
    // (skill, the binding's label, its step's start and end, needles in that step)
    let bindings: [(&str, &str, &str, &str, &[&str]); 4] = [
        (
            "discuss",
            "**Record language**",
            "## Step 5:",
            "## Step 6:",
            &[
                "`speclink workflow-config show --json`",
                "`locale` field",
                null_english,
                "The topic is the exception: it keeps the user's words",
                field_labels,
                "`Prior discussions:`, `Source doc:`, the word `none`",
                "When you resume an existing record, keep the language it is written in",
            ],
        ),
        (
            "improve",
            "**Record language**",
            "### Step 4:",
            "### Step 5:",
            &[
                "`speclink workflow-config show --json`",
                "`locale` field",
                null_english,
                "its topic, the Context",
                field_labels,
                "the word `none`",
                "the `scan` mode label",
            ],
        ),
        (
            "config",
            "**Draft language**",
            "## Step 5:",
            "## Step 6:",
            &[
                "`locale` as Step 3 confirmed it",
                "`tw` Traditional Chinese, `ja` Japanese, `en` or not set English",
                "rewrite those lines before you produce the diff",
                "Lines you leave unchanged keep their wording",
                "review rules keep the user's own words",
                "Commands, file paths, test names, config keys and code identifiers",
            ],
        ),
        (
            "audit",
            "**Report language**",
            "### Phase 3:",
            "## Discipline Mode",
            &[
                "`speclink workflow-config show --json`",
                "the report, closing summary included",
                "`locale` field",
                "`en` or null English; English when the command fails",
                "Critical/High/Medium/Low",
            ],
        ),
    ];
    for (skill, label, start, end, needles) in bindings {
        for (rel, content) in skill_for_both_tools(&format!("locale-{skill}"), skill) {
            assert_eq!(
                content.matches(&format!("{label}:")).count(),
                1,
                "{rel}: {label} is stated once, in the step that writes the output"
            );
            let step = section_between(&rel, &content, start, end);
            for needle in std::iter::once(&label).chain(needles.iter()) {
                assert!(
                    step.contains(needle),
                    "{rel}: {start} is missing the locale-binding phrase {needle:?}"
                );
            }
        }
    }
    // Every other place that refers to a binding points at it in one line:
    // (skill, block start, block end, pointer)
    let pointers = [
        ("discuss", "**Resume ritual**", "3. If the user mentioned", "**Record language** (Step 5)"),
        ("discuss", "## Guardrails", "## Next steps", "**Record language**"),
        ("improve", "### Step 1:", "### Step 2:", "as well as the English identifiers"),
        ("improve", "## Guardrails", "## Next steps", "**Record language**"),
        ("config", "## Guardrails", "**Don't land a non-empty second run**", "**Draft language**"),
        ("audit", "**Standalone check**", "## Discipline Mode", "closing summary included, is in the `locale` language"),
    ];
    for (skill, start, end, pointer) in pointers {
        for (rel, content) in skill_for_both_tools(&format!("locale-pointer-{skill}"), skill) {
            assert!(
                section_between(&rel, &content, start, end).contains(pointer),
                "{rel}: the {start:?} block is missing {pointer:?}"
            );
        }
    }
    // Discipline Mode carries no report, so the binding stays out of it.
    for (rel, content) in skill_for_both_tools("locale-audit-discipline", "audit") {
        let discipline = section_between(&rel, &content, "## Discipline Mode", "## Core Framework");
        assert!(
            !discipline.contains("**Report language**"),
            "{rel}: Discipline Mode must not carry the report-language rule"
        );
    }
}

// --- apply / review skills: converge-review-remediation-rounds (D6–D8) ---

/// Read one generated skill for both built-in tools. `tag` keeps parallel
/// tests in distinct sandboxes — two tests sharing a tag race on the same
/// temp dir.
pub(super) fn skill_for_both_tools(tag: &str, skill: &str) -> Vec<(String, String)> {
    generated_skill_for_both_tools(tag, skill, false)
}

/// [`skill_for_both_tools`] for the skills gated behind the worktree policy: their
/// fixture must turn the policy on, or they are not in the generation set at all.
pub(super) fn worktree_skill_for_both_tools(tag: &str, skill: &str) -> Vec<(String, String)> {
    generated_skill_for_both_tools(tag, skill, true)
}

/// A workspace initialized for one tool; with `config`, that workflow config is
/// written and the skills are regenerated from it.
pub(super) fn workspace_for(tag: &str, tool: Tool, config: Option<&str>) -> TempRoot {
    let root = TempRoot::new(tag);
    init::init(&root.dir, &[tool], true, "speclink").unwrap();
    if let Some(config) = config {
        std::fs::write(root.dir.join("speclink").join("config.yaml"), config).unwrap();
        init::update(&root.dir, false).unwrap();
    }
    root
}

fn generated_skill_for_both_tools(tag: &str, skill: &str, worktree: bool) -> Vec<(String, String)> {
    let cases = [
        (format!("{tag}-claude"), Tool::Claude, ".claude/skills"),
        (format!("{tag}-codex"), Tool::Codex, ".agents/skills"),
    ];
    cases
        .into_iter()
        .map(|(tag, tool, skills_dir)| {
            let config = worktree.then_some("schema: spec-driven\nworktree: true\n");
            let root = workspace_for(&tag, tool, config);
            let rel = format!("{skills_dir}/speclink-{skill}/SKILL.md");
            let content = read_generated(&root.dir, &rel);
            (rel, content)
        })
        .collect()
}

/// Spec「審查流程的技能行為」×「Apply 開始前記錄 host-local baseline」: apply
/// captures the review baseline BEFORE the first in-progress add, and a failed
/// prepare stops the flow.
#[test]
fn apply_skill_prepares_the_baseline_before_in_progress() {
    for (rel, content) in skill_for_both_tools("apply-prepare", "apply") {
        let prepare = content
            .find("review prepare")
            .unwrap_or_else(|| panic!("{rel}: missing the review prepare step"));
        let in_progress = content
            .find("in-progress add")
            .unwrap_or_else(|| panic!("{rel}: missing the in-progress add step"));
        assert!(
            prepare < in_progress,
            "{rel}: review prepare must run before in-progress add"
        );
        assert!(
            content.contains("review prepare` fails"),
            "{rel}: must state what happens when prepare fails"
        );
        assert!(
            content.contains("do NOT run"),
            "{rel}: a failed prepare must forbid running in-progress add"
        );
    }
}

/// Spec「審查流程的技能行為」: the first round is the one discovery pass — both
/// axes receive the SAME frozen patch from review scope; needsInput waits for
/// an explicit disposal; whole-file / commit-graph scoping is gone.
#[test]
fn review_skill_freezes_one_discovery_patch_for_both_axes() {
    for (rel, content) in skill_for_both_tools("review-freeze", "review") {
        assert!(
            content.contains("speclink review scope"),
            "{rel}: scope resolution must go through the review scope verb"
        );
        assert!(
            content.contains("same frozen patch"),
            "{rel}: both axes must receive the same frozen patch"
        );
        assert!(
            content.contains("--candidate-hash") && content.contains("--include-hunk"),
            "{rel}: needsInput must name the hash-pinned selection disposal"
        );
        assert!(
            !content.contains("...HEAD"),
            "{rel}: commit-graph three-dot scoping must be gone"
        );
        assert!(
            !content.contains("git diff --name-only"),
            "{rel}: whole-file name-only scoping must be gone"
        );
    }
}

/// Spec「審查流程的技能行為」(validation 分流): follow-up rounds judge each
/// original finding resolved/unresolved plus direct regressions only — no new
/// exploration of unchanged areas, unresolved findings carried verbatim.
#[test]
fn review_skill_validation_only_validates_findings_and_direct_regressions() {
    for (rel, content) in skill_for_both_tools("review-validate", "review") {
        assert!(
            content.contains("resolved or unresolved"),
            "{rel}: validation judges each original finding resolved/unresolved"
        );
        assert!(
            content.contains("directly introduces"),
            "{rel}: only regressions the remediation patch directly introduces are reported"
        );
        assert!(
            content.contains("must NOT report new smells"),
            "{rel}: validation never explores unchanged areas for new findings"
        );
        assert!(
            content.contains("never reworded"),
            "{rel}: unresolved findings are carried verbatim, never reworded"
        );
    }
}

/// Spec「審查後的迴圈與收尾」: the blocking set must strictly shrink for the
/// loop to continue — 2→1 continues, 1→1 fails immediately, 1→0 stamps clean,
/// accepted-only goes through an explicit --accept.
#[test]
fn review_skill_strict_progress_terminates_the_loop() {
    for (rel, content) in skill_for_both_tools("review-progress", "review") {
        assert!(
            content.contains("strictly smaller"),
            "{rel}: continuation requires a strictly smaller blocking set"
        );
        assert!(
            content.contains("not strictly smaller") && content.contains("failed"),
            "{rel}: the first no-progress round ends the loop as failed"
        );
        assert!(
            content.contains("passed clean") && content.contains("passed with reservations"),
            "{rel}: the two stamp outcomes are named"
        );
        assert!(
            content.contains("--accept"),
            "{rel}: accepted-only rounds stamp via an explicit --accept"
        );
        assert!(
            content.contains("no fixed maximum"),
            "{rel}: no fixed round cap — strict shrinking is the only continuation rule"
        );
        assert!(
            content.contains("never a quality score"),
            "{rel}: the shrinking set must not be described as a quality verdict"
        );
        assert!(
            content.contains("retry") && content.contains("review stamp"),
            "{rel}: a zero-findings last round retries the stamp instead of re-reviewing"
        );
    }
}

/// Spec「續輪重大晚發問題的安全退出」: unrelated new observations never join
/// the current round; only evidenced, severe issues end the station as scope
/// changed / failed.
#[test]
fn review_skill_late_findings_have_a_guarded_exit() {
    for (rel, content) in skill_for_both_tools("review-late", "review") {
        assert!(
            content.contains("added to the current round"),
            "{rel}: unrelated late findings must not join the current round"
        );
        assert!(
            content.contains("scope changed"),
            "{rel}: the evidenced-severe exit is named scope changed"
        );
        assert!(
            content.contains("failing test") && content.contains("invariant"),
            "{rel}: the evidence bar names reproduction/failing-test/invariant"
        );
    }
}

/// Spec verify-skill「驗證技能的工單落地」: 檢查段（唯讀 sub-agent）收束後由
/// 主線落工單 — frozen scope first, then a structured round through the verb.
/// 中途盤點（任務未全完成）維持對話報告，不碰 scope 也不落工單。
#[test]
fn verify_skill_lands_a_structured_ticket_only_for_finished_work() {
    for (rel, content) in skill_for_both_tools("verify-ticket", "verify") {
        assert!(
            content.contains("speclink verify scope"),
            "{rel}: scope resolution must go through the verify scope verb"
        );
        assert!(
            content.contains("speclink verify add-round"),
            "{rel}: the round is recorded through the verb, never hand-written"
        );
        assert!(
            content.contains("**Phase**:")
                && content.contains("**Patch**:")
                && content.contains("**Scope**:"),
            "{rel}: the round carries the structured phase/patch/scope trio"
        );
        assert!(
            content.contains("mid-flight") || content.contains("progress check-in"),
            "{rel}: the mid-flight check-in branch must stay a conversation report"
        );
        assert!(
            content.contains("Completeness")
                && content.contains("Correctness")
                && content.contains("Coherence"),
            "{rel}: the three dimensions are unchanged"
        );
        assert!(
            content.contains("CRITICAL")
                && content.contains("WARNING")
                && content.contains("SUGGESTION"),
            "{rel}: the severity ladder is unchanged"
        );
    }
}

/// Spec verify-skill「驗證續輪只驗收修正」: one discovery over the frozen change
/// patch plus every artifact; validation judges only the prior findings and the
/// remediation patch's direct regressions, and fails closed without a snapshot.
#[test]
fn verify_skill_has_one_discovery_and_validation_only_validates() {
    for (rel, content) in skill_for_both_tools("verify-rounds", "verify") {
        assert!(
            content.contains("one and only") || content.contains("only discovery"),
            "{rel}: discovery happens exactly once"
        );
        assert!(
            content.contains("frozen patch") || content.contains("frozen change patch"),
            "{rel}: the code evidence is the frozen patch, not touched whole files"
        );
        assert!(
            content.contains("verbatim"),
            "{rel}: unresolved findings travel verbatim between rounds"
        );
        assert!(
            content.contains("unchanged areas") || content.contains("unmodified"),
            "{rel}: validation must not re-scan unchanged areas"
        );
        assert!(
            content.contains("discard") && content.contains("re-run discovery"),
            "{rel}: a missing snapshot fails closed and waits for an explicit discard"
        );
        assert!(
            content.contains("Never fall back"),
            "{rel}: whole-file re-verification is explicitly forbidden, not merely unmentioned"
        );
    }
}

/// Spec verify-skill「驗證收尾迴圈」: the blocking set must strictly shrink for
/// the loop to continue — 2→1 continues, 1→1 fails immediately, 1→0 stamps
/// clean, accepted-only goes through an explicit --accept.
#[test]
fn verify_skill_strict_progress_terminates_the_loop() {
    for (rel, content) in skill_for_both_tools("verify-progress", "verify") {
        assert!(
            content.contains("strictly smaller"),
            "{rel}: continuation requires a strictly smaller blocking set"
        );
        assert!(
            content.contains("not strictly smaller") && content.contains("failed"),
            "{rel}: the first no-progress round ends the loop as failed"
        );
        assert!(
            content.contains("passed clean") && content.contains("passed with reservations"),
            "{rel}: the two stamp outcomes are named"
        );
        assert!(
            content.contains("speclink verify stamp") && content.contains("--accept"),
            "{rel}: accepted-only rounds stamp via an explicit --accept"
        );
        assert!(
            content.contains("no fixed maximum"),
            "{rel}: no fixed round cap — strict shrinking is the only continuation rule"
        );
        assert!(
            content.contains("never a quality score"),
            "{rel}: the shrinking set must not be described as a quality verdict"
        );
        assert!(
            content.contains("Stop without stamping"),
            "{rel}: the three-option interaction keeps the leave-unstamped exit"
        );
    }
}

/// Spec verify-skill「驗證續輪重大晚發問題的安全退出」: unrelated new
/// observations never join the current round; only evidenced, severe issues end
/// the station as scope changed / failed.
#[test]
fn verify_skill_late_findings_have_a_guarded_exit() {
    for (rel, content) in skill_for_both_tools("verify-late", "verify") {
        assert!(
            content.contains("added to the current round"),
            "{rel}: unrelated late findings must not join the current round"
        );
        assert!(
            content.contains("scope changed"),
            "{rel}: the evidenced-severe exit is named scope changed"
        );
        assert!(
            content.contains("failing test") && content.contains("invariant"),
            "{rel}: the evidence bar names reproduction/failing-test/invariant"
        );
    }
}

/// Spec verify-skill：檢查段的 sub-agent 只讀不改，修正一律在主線依 TDD 慣例執行。
#[test]
fn verify_skill_keeps_fixes_on_the_main_thread() {
    for (rel, content) in skill_for_both_tools("verify-fixes", "verify") {
        assert!(
            content.contains("main thread"),
            "{rel}: fixes happen in the main thread, never in the checking sub-agent"
        );
        assert!(
            content.contains("TDD"),
            "{rel}: fixes follow the project's TDD discipline"
        );
    }
}

// --- schema choice: propose picks it, verify checks a no-spec-change change ---

/// Byte offset of `needle` in a generated skill, or a panic naming the skill.
fn position(rel: &str, content: &str, needle: &str) -> usize {
    content
        .find(needle)
        .unwrap_or_else(|| panic!("{rel}: missing {needle:?}"))
}

/// propose-skill「從討論建立變更前對照結論各刀的名稱」: the generated propose skill
/// (claude and codex) matches the change name against the cuts before the last-cut
/// judgment, gives the three cases, the `discuss set-cut` example, the rule against a
/// re-conclusion, the fix for an earlier cut, and the skip when there are no cuts.
#[test]
fn propose_skill_matches_the_change_name_against_the_cuts() {
    for (rel, content) in skill_for_both_tools("propose-cut-names", "propose") {
        let from_discussion = position(&rel, &content, "--from-discussion <slug>\n   ```");
        let matching = position(&rel, &content, "**Match the change name against the conclusion's cuts first.**");
        let last_cut = position(&rel, &content, "**Is this the last cut the conclusion planned?");
        assert!(from_discussion < matching && matching < last_cut, "{rel}: the match comes before the last-cut judgment");

        let cases = [
            "The name is inside a cut's bold → create the change as below.",
            "The name replaces the name a cut planned, or you are splitting one cut into several changes → first write that cut's whole list into its bold",
            "The name belongs to no cut of the conclusion → create the change as usual, and say in the closing summary that it is a change outside the conclusion",
        ];
        let at: Vec<usize> = cases.iter().map(|c| position(&rel, &content, c)).collect();
        assert!(matching < at[0] && at.windows(2).all(|w| w[0] < w[1]) && at[2] < last_cut, "{rel}: the three cases in order");
        for needle in [
            "speclink discuss set-cut <slug> \"cut 3\" add-x-core add-x-ui",
            "only the last piece gets `--last`",
            "count a cut as spun out only by whether the names inside its bold are in `promoted_to`",
            "Do not re-conclude the discussion to change a cut's names: a re-conclusion flags every in-flight change this record spun out for re-ingest.",
            "A cut that was spun out earlier under other names is fixed the same way",
            "The conclusion plans no cuts → skip this match.",
        ] {
            assert!(content.contains(needle), "{rel}: the name match lacks {needle:?}");
        }
    }
}

/// Spec propose-skill「依是否改到正式規格選擇 schema」: the choice comes after the
/// spec scan and before the change exists, its four rules run in order, an
/// undecidable case asks with two options, and the chosen schema reaches
/// `new change`, the proposal and the summary.
#[test]
fn propose_skill_chooses_schema() {
    for (rel, content) in skill_for_both_tools("propose-schema", "propose") {
        let scan = position(&rel, &content, "**Scan existing specs for relevance**");
        let choose = position(&rel, &content, "**Choose the schema**");
        let create = position(&rel, &content, "**Create the change directory**");
        assert!(scan < choose && choose < create, "{rel}: choose the schema between the scan and the create step");

        let rules = [
            "**The user named a schema**",
            "**The project default is a custom schema**",
            "**The requirement comes from a discussion**",
            "**Otherwise**",
        ];
        let at: Vec<usize> = rules.iter().map(|r| position(&rel, &content, r)).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{rel}: the four rules run in order");
        for needle in [
            "`speclink workflow-config show --json`",
            "A bug fix defaults to `spec-driven`",
            "with two options",
            "the recommended one first",
            "speclink new change \"<name>\" --schema <chosen>",
            "no Capabilities section",
            "list the canonical specs you checked",
            "「不改規格（no-spec-change）」",
        ] {
            assert!(content.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec verify-skill「不改規格變更的行為檢查」: a no-spec-change change gets the
/// behavior check in place of the delta-spec checks, starting from the specs the
/// proposal lists; a promised behavior that moved is a WARNING, and a clean
/// check lists the compared specs.
#[test]
fn verify_skill_checks_behavior_for_no_spec_change() {
    for (rel, content) in skill_for_both_tools("verify-no-spec-change", "verify") {
        for needle in [
            "`schemaName` is `no-spec-change`",
            "the canonical specs the proposal's Why lists",
            "Behavior change in a no-spec-change change: <capability> / <requirement>",
            "list the canonical specs you compared",
            // 檢查段由子代理執行：簡報要帶 schemaName，它才知道要不要做行為檢查。
            "It also carries step 2's `schemaName`",
            // spec-driven 變更維持現行流程。
            "**Requirement Implementation Mapping**",
            "**Scenario Coverage**",
        ] {
            assert!(content.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec ingest-skill「新需求改到承諾行為時切回 spec-driven」: the schema check opens
/// the Update artifacts step — a no-spec-change change switches back before any
/// artifact is touched, a refused switch stops the run, and the skill never
/// switches a spec-driven change to no-spec-change on its own.
#[test]
fn ingest_skill_switches_schema_on_behavior_change() {
    for (rel, content) in skill_for_both_tools("ingest-schema-switch", "ingest") {
        let update = position(&rel, &content, "**Update artifacts**");
        let check = position(&rel, &content, "**Check the schema first.**");
        let instructions = position(&rel, &content, "For each artifact, get instructions first");
        assert!(update < check && check < instructions, "{rel}: the schema check opens the step");
        let step = &content[check..instructions];
        for needle in [
            "`schemaName`",
            "speclink change schema \"<name>\" spec-driven",
            "add a Capabilities section to the proposal",
            "speclink new artifact spec",
            "report the stderr reason",
            "Do not write a delta around the refusal",
            "keeps the schema as it is",
            "Never switch a `spec-driven` change to `no-spec-change` on your own",
        ] {
            assert!(step.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec verify-skill「不改規格變更改到行為時的修正步驟」: the behavior-change
/// WARNING's recommendation lists discard → switch → ingest → verify again, warns
/// off `--accept`, and the Next steps point at the same steps; a clean behavior
/// check suggests no switch.
#[test]
fn verify_skill_lists_schema_fix_steps() {
    for (rel, content) in skill_for_both_tools("verify-schema-fix", "verify") {
        let changed = position(&rel, &content, "- A promised behavior changed:");
        let clean = position(&rel, &content, "- No behavior change found");
        let fix = &content[changed..clean];
        let steps = [
            "speclink verify discard <name>",
            "speclink change schema <name> spec-driven",
            "speclink-ingest <name>",
            "run verify again",
        ];
        let at: Vec<usize> = steps.iter().map(|s| position(&rel, fix, s)).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{rel}: the four repair steps run in order");
        assert!(fix.contains("Do not suggest `--accept`"), "{rel}: warns off --accept");
        let clean_line = content[clean..].lines().next().unwrap_or_default();
        assert!(!clean_line.contains("change schema"), "{rel}: a clean check suggests no switch");
        let next_steps = &content[position(&rel, &content, "## Next steps")..];
        assert!(
            next_steps.contains("speclink change schema <change-name> spec-driven"),
            "{rel}: the Next steps point at the repair steps"
        );
    }
}

// --- remote init: no instruction file is generated at all ---

/// Spec Scenario「指令檔零受管區塊」in remote mode: the managed set is skills only,
/// so remote init leaves no CLAUDE.md/AGENTS.md behind to steer the agent at local
/// spec paths that don't exist — the verbs carry that guidance instead.
#[test]
fn remote_init_writes_no_instruction_file() {
    let root = TempRoot::new("remote-no-instructions");
    init::init_remote(
        &root.dir,
        &[Tool::Claude, Tool::Codex],
        true,
        "https://team.example.com/api/speclink/v1/projects/foo",
        Some("backend"),
    )
    .unwrap();
    for file in ["CLAUDE.md", "AGENTS.md"] {
        assert!(
            !root.dir.join(file).exists(),
            "{file} must not be generated by remote init"
        );
    }
    for tool in [Tool::Claude, Tool::Codex] {
        assert!(
            root.dir.join(tool.skills_dir()).join("speclink-apply").join("SKILL.md").is_file(),
            "{} skills are still generated",
            tool.name()
        );
    }
}

// --- neutral target: descriptor-generated content ---

/// A project whose only tool is a custom descriptor with this `invocation`, synced once.
/// `more_config` is appended to `.speclink.yaml` — a `remote:` section makes it a remote
/// project.
fn neutral_project(tag: &str, invocation: &str, more_config: &str) -> TempRoot {
    let root = TempRoot::new(tag);
    std::fs::create_dir_all(root.dir.join("speclink").join("changes")).unwrap();
    std::fs::write(
        root.dir.join(".speclink.yaml"),
        format!(
            "tools:\n  - name: xyz-harness\n    skills_dir: .xyz/skills\n    instructions_file: XYZ.md\n    invocation: {invocation}\n{more_config}"
        ),
    )
    .unwrap();
    init::update(&root.dir, false).unwrap();
    root
}

#[test]
fn neutral_body_has_no_slash_prefix_and_no_plan_mode_references() {
    // Spec requirement 中性渲染目標: no /speclink- prefix, no plan-mode wording.
    for invocation in ["cli", "tool-call"] {
        let root = neutral_project(&format!("neutral-scan-{invocation}"), invocation, "");
        for (rel, content) in generated_files(&root.dir, ".xyz/skills") {
            if let Some(i) = content.find("/speclink-").or_else(|| content.find("$speclink-")) {
                let lo = i.saturating_sub(120);
                panic!(
                    "{invocation}: {rel} must not carry a tool-specific skill prefix; found near:\n…{}…",
                    &content[lo..(i + 120).min(content.len())]
                );
            }
            assert!(
                !content.to_ascii_lowercase().contains("plan mode"),
                "{invocation}: {rel} must not reference plan mode"
            );
            assert!(
                !content.contains("{{"),
                "{invocation}: {rel} must have all placeholders substituted"
            );
        }
    }
}

#[test]
fn neutral_cli_wording_runs_speclink_verbs() {
    // Spec design: cli invocation wording is "run `speclink <verb>`".
    let root = neutral_project("neutral-cli", "cli", "");
    let snap = snapshot(&root.dir, ".xyz/skills");
    assert!(
        snap.contains("run `speclink"),
        "cli wording must instruct running speclink commands:\n{}",
        &snap[..snap.len().min(2000)]
    );
    assert_matches_golden("neutral-cli.snapshot.md", &snap);
}

#[test]
fn neutral_tool_call_wording_calls_the_speclink_tool() {
    // Spec scenario tool-call 措辭: verbs are referenced by calling the speclink tool
    // with an argv array.
    let root = neutral_project("neutral-tool-call", "tool-call", "");
    let snap = snapshot(&root.dir, ".xyz/skills");
    assert!(
        snap.contains("calling the speclink tool") && snap.contains("argv"),
        "tool-call wording must instruct calling the speclink tool with argv:\n{}",
        &snap[..snap.len().min(2000)]
    );
    assert_matches_golden("neutral-tool-call.snapshot.md", &snap);
}

// --- embedded-asset version lock: bump discipline as a red test ---
//
// Spec requirement 內嵌資產版本鎖定紀律 (design 決策 8). The lock file records the
// product-layer version and a fingerprint of every render output. Changing an asset
// without bumping ASSET_VERSION fails here; the failure message carries the fix.

const ASSETS_LOCK: &str = "assets.lock";
const LOCK_REGEN_ENV: &str = "UPDATE_ASSETS_LOCK";

/// FNV-1a 64-bit, written out here on purpose: `DefaultHasher` is not stable across
/// Rust versions (false red), and a cryptographic hash is overkill for change detection.
fn fingerprint(input: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Every render output the lock covers, aggregated deterministically: every built-in
/// tool plus one custom descriptor, for every registered skill, on both sides of "the spec
/// folder is in the checkout" — an edit inside either conditional block is a content change.
/// Instruction-file content left the managed
/// set with change remove-marker-injection, so skills are now the whole asset surface.
///
/// ASSET_VERSION is stamped INTO those outputs (skill frontmatter), so it is normalized
/// out before hashing: the lock tracks asset CONTENT, and a version bump on unchanged
/// content must stay green (spec: 僅遞增版號而 render 內容未變 SHALL 通過).
fn render_fingerprint_input() -> String {
    let custom = speclink_core::config::CustomTool {
        name: "lock-harness".to_string(),
        skills_dir: ".lock/skills".to_string(),
        instructions_file: None,
        invocation: speclink_core::config::Invocation::Cli,
    };
    let mut parts = Vec::new();
    for skill in skills::registry() {
        let builtins = Tool::ALL.into_iter().map(skills::RenderTarget::Builtin);
        for target in builtins.chain([skills::RenderTarget::Custom(&custom)]) {
            for location in skills::SpecLocation::BOTH {
                parts.push(skills::render_skill_file_for(target, &skill, "openspec", location));
            }
        }
    }
    normalize_eol(&parts.join("\n")).replace(init::ASSET_VERSION, "{{PRODUCT_VERSION}}")
}

fn lock_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(ASSETS_LOCK)
}

/// The lock file is two `key: value` lines (version, fingerprint) — the format is owned
/// by this test alone.
fn read_lock() -> Option<(String, String)> {
    let text = std::fs::read_to_string(lock_path()).ok()?;
    let mut version = None;
    let mut hash = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        match key.trim() {
            "version" => version = Some(value.trim().to_string()),
            "fingerprint" => hash = Some(value.trim().to_string()),
            _ => {}
        }
    }
    Some((version?, hash?))
}

fn write_lock(version: &str, hash: &str) {
    let path = lock_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, format!("version: {version}\nfingerprint: {hash}\n")).unwrap();
}

/// The one message both the failure path and the regeneration guard point at, so an agent
/// that reached for the wrong env var is told what to do instead. UPDATE_GOLDEN and
/// UPDATE_ASSETS_LOCK are independent switches: regenerating goldens never touches the lock.
fn lock_fix_instructions() -> String {
    format!(
        "fix: bump ASSET_VERSION in crates/engine/speclink-core/src/workspace/init.rs (render content changed), \
then regenerate the lock on a clean tree with \
`{LOCK_REGEN_ENV}=1 cargo test -p speclink-core --test it render_golden::`. \
Regenerating goldens (UPDATE_GOLDEN=1) does NOT update this lock."
    )
}

#[test]
fn embedded_assets_are_locked_to_the_product_version() {
    let current_version = init::ASSET_VERSION;
    let current_hash = fingerprint(&render_fingerprint_input());
    let locked = read_lock();

    if std::env::var(LOCK_REGEN_ENV).is_ok() {
        // Regeneration guard: a changed fingerprint under an unchanged version must NOT
        // be written through — that is exactly the discipline this lock exists to enforce.
        if let Some((locked_version, locked_hash)) = &locked {
            assert!(
                !(locked_hash != &current_hash && locked_version == current_version),
                "refusing to rewrite {ASSETS_LOCK}: render output changed but ASSET_VERSION is \
still {current_version}.\n{}",
                lock_fix_instructions()
            );
        }
        write_lock(current_version, &current_hash);
        return;
    }

    let Some((locked_version, locked_hash)) = locked else {
        panic!(
            "missing {ASSETS_LOCK} — generate it on a clean tree with \
`{LOCK_REGEN_ENV}=1 cargo test -p speclink-core --test it render_golden::`.\n{}",
            lock_fix_instructions()
        );
    };
    if locked_hash == current_hash {
        return;
    }
    assert_ne!(
        locked_version, current_version,
        "embedded asset render output changed while ASSET_VERSION stayed at \
{current_version}.\n{}",
        lock_fix_instructions()
    );
    panic!(
        "ASSET_VERSION moved ({locked_version} → {current_version}) but {ASSETS_LOCK} still \
records the old fingerprint.\n{}",
        lock_fix_instructions()
    );
}

// --- worktree skills: generation, composition and the stop points ---

/// The apply asset as the tool of the generated file `rel` renders it.
fn rendered_apply_body(rel: &str) -> String {
    let tool = if rel.starts_with(".claude") { Tool::Claude } else { Tool::Codex };
    skills::substitute(
        skills::skill_body("apply").expect("apply body"),
        skills::RenderTarget::Builtin(tool),
        "speclink",
        skills::SpecLocation::InCheckout,
    )
}

/// Spec「apply-with-worktree 技能的生成與組合」: both tool targets generate the
/// composed skill, and its body carries the WHOLE apply body verbatim (not a
/// summary, not a reference).
#[test]
fn apply_with_worktree_embeds_the_entire_apply_body() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-compose", "apply-with-worktree") {
        let apply_body = rendered_apply_body(&rel);
        assert!(
            normalize_eol(&content).contains(normalize_eol(apply_body.trim_end()).as_str()),
            "{rel}: the apply body must appear verbatim, not paraphrased"
        );
    }
}

/// Spec「apply-with-worktree 技能的前置指示」: the policy gate refuses to run and
/// names the enabling command; the branch and nest conventions are stated, with
/// reuse over recreation.
#[test]
fn apply_with_worktree_states_the_policy_gate_and_the_creation_convention() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-pre", "apply-with-worktree") {
        assert!(
            content.contains("workflow-config set worktree true"),
            "{rel}: must name the enabling command"
        );
        // The gate reads the EFFECTIVE policy: the SPECLINK_WORKTREE env layer
        // must be honored, matching the CLI's own resolution.
        assert!(
            content.contains("SPECLINK_WORKTREE"),
            "{rel}: the policy gate must honor the env override layer"
        );
        // The change's artifacts must reach HEAD before the worktree is created
        // — a worktree materialized from a HEAD without them is a dead end.
        let commit_step = content
            .find("into HEAD")
            .unwrap_or_else(|| panic!("{rel}: missing the commit-artifacts-into-HEAD step"));
        let worktree_add = content
            .find("git worktree add")
            .unwrap_or_else(|| panic!("{rel}: missing the worktree add step"));
        assert!(
            commit_step < worktree_add,
            "{rel}: artifacts must be committed before the worktree is created"
        );
        assert!(
            content.contains("本專案未啟用 worktree 流程"),
            "{rel}: must state the refusal in the user's terms"
        );
        assert!(
            content.contains("speclink/<change-name>"),
            "{rel}: must state the branch convention"
        );
        assert!(
            content.contains(".worktrees/<change-name>/"),
            "{rel}: must state the sibling nest convention"
        );
        assert!(
            content.contains("reuse it and continue there"),
            "{rel}: an existing worktree must be reused, not recreated"
        );
    }
}

/// Same requirement, the multi-change guard: more than one change name stops the
/// run for the user to pick one, batching is forbidden in so many words, and the
/// guard sits ahead of the policy gate (nothing else should run first).
#[test]
fn apply_with_worktree_refuses_more_than_one_change() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-multi", "apply-with-worktree") {
        let guard = content
            .find("One change per run")
            .unwrap_or_else(|| panic!("{rel}: missing the one-change-per-run guard"));
        let policy_gate = content
            .find("Check the worktree policy")
            .unwrap_or_else(|| panic!("{rel}: missing the policy gate"));
        assert!(guard < policy_gate, "{rel}: the multi-change guard must precede the policy gate");
        assert!(
            content.contains("AskUserQuestion"),
            "{rel}: the user must pick which change to run"
        );
        assert!(
            content.contains("Do **NOT** run them one after another"),
            "{rel}: silent sequential batching must be forbidden"
        );
        assert!(
            content.contains("一個 change 一個 session"),
            "{rel}: must print the multi-session recipe in the user's terms"
        );
        // 多名字先以 plan 分組：blockedBy 空者可並行，非空者等前置落地再開；
        // 只剩一個可並行時改為確認，不硬湊選項；一個都沒有就列出後停止。
        let p0 = &content[guard..policy_gate];
        for needle in [
            "speclink plan --json",
            "blockedBy",
            "落地再開",
            "from the parallel-ready names only",
            "confirm running that change here",
            "report the waiting and unavailable names",
        ] {
            assert!(
                p0.contains(needle),
                "{rel}: the multi-change guard must sort the names by plan — missing {needle:?}"
            );
        }
    }
}

/// Spec「apply-with-worktree 技能的前置指示」Scenario「內文含 plan 選擇與守門指示」:
/// the plan picks and guards the change in the main checkout, after the policy gate
/// and before the artifacts are committed — a blocked, unknown or unpicked change
/// stops with no commit and no worktree. The list-based existence check is gone.
#[test]
fn apply_with_worktree_selects_and_guards_with_plan() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-plan", "apply-with-worktree") {
        let policy_gate = content
            .find("Check the worktree policy")
            .unwrap_or_else(|| panic!("{rel}: missing the policy gate"));
        let select = content
            .find("Select and guard the change in the main checkout")
            .unwrap_or_else(|| panic!("{rel}: missing the plan selection step"));
        let commit_step = content
            .find("into HEAD")
            .unwrap_or_else(|| panic!("{rel}: missing the commit-artifacts-into-HEAD step"));
        assert!(
            policy_gate < select && select < commit_step,
            "{rel}: the plan step belongs after the policy gate and before the artifact commit"
        );
        let step = &content[select..commit_step];
        for needle in [
            "speclink plan --json",
            "take `next`",
            "print the prerequisite list",
            "report which change names are available",
            "do NOT commit the artifacts, do NOT create the worktree",
            "Using change: <change-name>",
        ] {
            assert!(
                step.contains(needle),
                "{rel}: the plan step is missing {needle:?}"
            );
        }
        // 存在性檢查已併入 plan 步驟；只看前置段，本體與收尾段不在此列。
        let body = content
            .find("以下為 apply 本體流程")
            .unwrap_or_else(|| panic!("{rel}: missing the hand-over to the apply body"));
        // 前置段唯一一次用到 list，是在建立 worktree 之前留下閒置判斷要的兩個欄位。
        let preamble = &content[..body];
        assert_eq!(
            preamble.matches("speclink list --json").count(),
            1,
            "{rel}: the list-based existence check is folded into the plan step"
        );
        assert!(
            preamble.contains("Keep the selected change's `created` and `modifiedAt` from `speclink list --json` now"),
            "{rel}: the one list call of the preamble keeps the dormancy fields"
        );
    }
}

/// Same requirement, Scenario「內文含本體複查以主 checkout 為準指示」: inside the
/// worktree the apply body's own plan step is only a re-check, the main checkout's
/// verdict wins, and step 2 still captures the review baseline. The note lives in the
/// worktree preamble alone — the plain apply skill renders nothing but the shared
/// conversation-language paragraph and its asset. That
/// the apply asset itself stays byte-identical is locked by the golden snapshots.
#[test]
fn apply_with_worktree_treats_the_body_plan_as_a_recheck() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-recheck", "apply-with-worktree") {
        let from = content
            .find("Work inside the worktree from here on")
            .unwrap_or_else(|| panic!("{rel}: missing the work-inside-the-worktree step"));
        let to = content
            .find("以下為 apply 本體流程")
            .unwrap_or_else(|| panic!("{rel}: missing the hand-over to the apply body"));
        assert!(from < to, "{rel}: the worktree step must precede the apply body");
        let p6 = &content[from..to];
        for needle in [
            "only a re-check",
            "the main checkout's verdict wins",
            "`speclink review prepare` and `speclink in-progress add` included",
        ] {
            assert!(
                p6.contains(needle),
                "{rel}: the worktree step is missing {needle:?}"
            );
        }
    }
    for (rel, content) in skill_for_both_tools("apply-plain-recheck", "apply") {
        let body = content
            .splitn(3, "---\n")
            .nth(2)
            .unwrap_or_else(|| panic!("{rel}: missing the frontmatter"));
        let paragraph =
            normalize_eol(include_str!("../../assets/skills/conversation-language.md"));
        let body = normalize_eol(body);
        let asset = body
            .trim()
            .strip_prefix(paragraph.trim())
            .unwrap_or_else(|| panic!("{rel}: the body must open with the shared paragraph"));
        assert_eq!(
            asset.trim(),
            normalize_eol(&rendered_apply_body(&rel)).trim(),
            "{rel}: the plain apply skill must render nothing but the shared paragraph and its asset"
        );
        assert!(
            !content.contains("re-check"),
            "{rel}: the re-check note belongs to the worktree preamble, not the apply body"
        );
    }
}

/// Same requirement, the progress-vs-code guard: the evidence record is checked
/// against the main tree between the artifact commit and worktree creation, and a
/// dirty path stops for a three-way choice led by the commit route.
#[test]
fn apply_with_worktree_detects_progress_parted_from_code() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-split", "apply-with-worktree") {
        let check = content
            .find("speclink evidence show \"<change-name>\" --json\ngit status --porcelain -- <each path")
            .unwrap_or_else(|| panic!("{rel}: missing the evidence-record check"));
        let commit_step = content.find("into HEAD").expect("commit step");
        let worktree_add = content.find("git worktree add").expect("worktree add step");
        assert!(
            commit_step < check && check < worktree_add,
            "{rel}: the split check belongs after the artifact commit and before worktree creation"
        );
        // Absent or empty record: nothing was implemented, so the run continues.
        assert!(
            content.contains("Continue to P4 silently"),
            "{rel}: an empty or absent record must pass silently"
        );
        // Dirty: stop, and lead with the route that actually fixes it.
        let commit_route = content
            .find("先收程式碼再開 worktree")
            .unwrap_or_else(|| panic!("{rel}: missing the recommended commit route"));
        let carry_on = content.find("照樣繼續").expect("carry-on option");
        let stop = content.find("停止").expect("stop option");
        assert!(
            commit_route < carry_on && carry_on < stop,
            "{rel}: the three options must be offered in recommendation order"
        );
        assert!(
            content.contains("Do NOT create the worktree before the user has chosen"),
            "{rel}: worktree creation must wait for the user's choice"
        );
    }
}

/// Spec「apply-with-worktree 技能的收尾指示」: commit inside the worktree, stop
/// before merging, keep the worktree, and hand off by name.
#[test]
fn apply_with_worktree_stops_before_the_merge_and_hands_off() {
    for (rel, content) in worktree_skill_for_both_tools("apply-wt-post", "apply-with-worktree") {
        assert!(
            content.contains("Do NOT** merge") && content.contains("Do NOT** run `git worktree remove`"),
            "{rel}: must forbid both merging and removing the worktree"
        );
        assert!(
            content.contains("worktree-merge"),
            "{rel}: must name the follow-up skill"
        );
    }
}

// --- ingest skill: re-judge soft dependencies before the hand-off ---

/// Spec ingest-skill「ingest 收尾重判本變更的軟依賴」: once the updated artifacts
/// validate, ingest re-judges this change's soft dependencies — builds-on only, one
/// `change depends` call per prerequisite — before sealing and before the Next steps
/// hand-off. The Next steps pointer must name the seal step's actual number.
#[test]
fn ingest_skill_rejudges_soft_dependencies_before_handoff() {
    for (rel, content) in skill_for_both_tools("ingest-rejudge", "ingest") {
        let validate = content
            .find("speclink validate \"<name>\"")
            .unwrap_or_else(|| panic!("{rel}: missing the validation step"));
        let rejudge = content
            .find("**Re-judge soft dependencies**")
            .unwrap_or_else(|| panic!("{rel}: missing the soft-dependency re-judge"));
        let seal = content
            .find("**Seal the reflection**")
            .unwrap_or_else(|| panic!("{rel}: missing the seal step"));
        let next_steps = content
            .find("## Next steps")
            .unwrap_or_else(|| panic!("{rel}: missing the Next steps section"));
        assert!(
            validate < rejudge && rejudge < seal && seal < next_steps,
            "{rel}: the re-judge belongs after validation, before the seal and the hand-off"
        );
        let step = &content[rejudge..seal];
        for needle in [
            // 只有本變更時跳過；只記「建立在成果上」，同一段程式碼改為告知
            "**Only one active change**",
            "builds on that change's outcome",
            "Editing the same code areas alone is not a prerequisite here",
            // 每個前置各一次呼叫；拒絕時回報續行、不重試；硬信號交引擎；不刪既有依賴
            "speclink change depends <change-name> --on <prerequisite>`",
            "do not retry it",
            "Do NOT judge overlap yourself",
            "Never remove an existing `depends_on`",
            // 插隊依階段與有無 rank 分岔：提案中代寫、已有 rank 只口頭建議、開工後不碰
            "neither `change depends` nor `change rank`",
            "speclink change rank <change-name> --before",
            "already has a board rank",
            "Never add `--force`",
            "do not run `change rank`",
        ] {
            assert!(
                step.contains(needle),
                "{rel}: the re-judge step is missing {needle:?}"
            );
        }
        // Next steps 的步驟參照要指到 seal 實際的編號，重新編號時才會一起跟上。
        let seal_line = content[..seal].rfind('\n').map_or(0, |i| i + 1);
        let seal_number = content[seal_line..seal].trim().trim_end_matches('.');
        assert!(
            content[next_steps..].contains(&format!("first (step {seal_number})")),
            "{rel}: Next steps must point at the seal step, number {seal_number}"
        );
    }
}

// --- ingest skill: the argument may name the change to update ---

/// Spec ingest-skill「ingest 參數可指定要更新的變更」: the argument resolves in a fixed
/// order — a path-like argument stays a plan file (a bare name still resolves under the plan
/// directory), then an active change name selects that change from conversation context, then
/// a plan file name; an argument that is neither stops with an error naming both misses. The
/// resolution lives before the change-selection step, and that step honors it.
#[test]
fn ingest_skill_resolves_a_change_name_argument() {
    for (rel, content) in skill_for_both_tools("ingest-change-arg", "ingest") {
        let select = content
            .find("**Check for active changes**")
            .unwrap_or_else(|| panic!("{rel}: missing the change-selection step"));
        let resolve = &content[..select];
        let at = |needle: &str| {
            resolve.find(needle).unwrap_or_else(|| {
                panic!("{rel}: the argument resolution before the change-selection step is missing {needle:?}")
            })
        };
        // 三段依序：路徑樣式 → 進行中的變更名 → 計畫檔名稱
        let path_like = at("contains `/` or ends in `.md`");
        let change_name = at("equals the name of an active change");
        let plan_name = at("treat it as a plan file name");
        assert!(
            path_like < change_name && change_name < plan_name,
            "{rel}: the argument resolves as a path, then a change name, then a plan file name"
        );
        // 路徑樣式沒有 `/` 時，照舊到計畫目錄找
        assert!(
            resolve[path_like..change_name].contains("when it has no `/`"),
            "{rel}: a bare `.md` argument must still resolve under the plan directory"
        );
        for needle in [
            // 同名即為要更新的變更：來源是對話內容，不找計畫檔
            "speclink list --json",
            "the source is conversation context",
            "Do NOT look for a plan file with that name",
            // 兩種都找不到：錯誤同時說明兩者、提示只寫變更名，並停止且不改 artifact
            "is not an active change name",
            "and no plan file",
            "pass only its name",
            "without touching any artifact",
        ] {
            at(needle);
        }
        let step = &content[select..];
        let end = step
            .find("**Select the change**")
            .unwrap_or_else(|| panic!("{rel}: missing the select-the-change step"));
        assert!(
            step[..end].contains("**The argument named an active change**")
                && step[..end].contains("do NOT ask which change to update"),
            "{rel}: the change-selection step must take the named change without asking"
        );
    }
}

/// Propose and ingest both record soft dependencies with `change depends` and judge a
/// queue jump with `change rank`. Both assets spell these rules out by hand, so this lock
/// keeps them from drifting apart one wording tweak at a time — the same guard the archive
/// and commit hand-offs use. The first block runs through the requirement-level hard
/// signal and its conflict; the second is the queue-jump judgement.
#[test]
fn propose_and_ingest_skills_share_the_landscape_wording() {
    let proposes = skill_for_both_tools("share-propose", "propose");
    let ingests = skill_for_both_tools("share-ingest", "ingest");
    for ((propose_rel, propose), (ingest_rel, ingest)) in proposes.iter().zip(ingests.iter()) {
        for (start, end) in [
            (
                "Record each prerequisite with its own call",
                "on a name that is already gone.",
            ),
            (
                "When it is small next to the proposed changes placed before it",
                "Not small, or not urgent → run nothing.",
            ),
        ] {
            assert_eq!(
                shared_block(propose, start, end),
                shared_block(ingest, start, end),
                "{propose_rel} and {ingest_rel}: the block starting {start:?} must read the same"
            );
        }
    }
}

/// Spec propose-skill「收尾盤點提案中變更的執行順序」: the hard signal is the plan's
/// requirement-level overlap (archiveAfter and conflict); after recording
/// prerequisites the skill judges a queue jump with `change rank --before`, never
/// with `--force`; and the plan presentation notes every archive order.
#[test]
fn propose_skill_ranks_a_small_urgent_change_and_notes_the_archive_order() {
    for (rel, content) in skill_for_both_tools("propose-rank", "propose") {
        let check = content
            .find("## Pending-change landscape check")
            .unwrap_or_else(|| panic!("{rel}: missing the landscape check"));
        let step = &content[check..];
        for needle in [
            "**Hard signal — requirement-level overlap**",
            "`archiveAfter`",
            "marked `conflict` in `requirementOverlap`",
            "one of the two sides has to change",
            "**Queue jump**",
            "speclink change rank <change-name> --before <that change>",
            "already has a board rank",
            "Never add `--force`",
            "「封存時 <change> 要在 <archiveAfter 的名稱> 之後」",
        ] {
            assert!(step.contains(needle), "{rel}: the landscape check is missing {needle:?}");
        }
        assert!(
            !content.contains("delta capability overlap"),
            "{rel}: the capability-level hard signal is gone"
        );
    }
}

// --- config skill: criterion 1 disproves engine injection AND station canon ---

/// Spec config-skill「技能規定固定輸入來源與四條內容判準」Scenario「渲染產物含四條
/// 判準與反證步驟」/「品質站正典不得重述進 rules」: criterion 1 carries two
/// disproof routes — the instructions payload for injected content, and the
/// generated quality-station skill for the canon it holds (the review station's
/// smell baseline reaches no payload, so the first route cannot see it) — and
/// the guardrail list restates the prohibition. The `speclink-review` reference
/// is kept honest by asserting the generated review skill still carries the
/// smell baseline the criterion points at.
#[test]
fn config_skill_criterion_one_disproves_station_canon_too() {
    for (rel, config) in skill_for_both_tools("config-station-canon", "config") {
        let start = config
            .find("### Criterion 1")
            .unwrap_or_else(|| panic!("{rel}: missing the criterion 1 section"));
        let len = config[start..]
            .find("### Criterion 2")
            .unwrap_or_else(|| panic!("{rel}: missing the criterion 2 section"));
        let criterion_one = &config[start..start + len];
        for needle in [
            // route (a): engine-injected content, disproved per line by payload
            "speclink instructions <artifact> --json",
            // route (b): station canon, disproved against the generated station
            // skills — only the ones present in the tool's skills directory
            "Quality-station canon",
            "same skills directory",
            "`speclink-review`",
            "present in that directory",
            "the station skill is its single home",
            "a second canon",
        ] {
            assert!(
                criterion_one.contains(needle),
                "{rel}: criterion 1 is missing the disproof phrase {needle:?}"
            );
        }
        // the guardrail restatement lives in the Guardrails section itself
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("**Don't restate quality-station canon**"),
            "{rel}: guardrails must forbid restating quality-station canon"
        );
    }
    // the reference target must still carry the canon it is named for — if the
    // smell baseline ever moves out of the review skill, this goes red instead
    // of criterion 1 pointing at an empty home. Rendering is deterministic per
    // tool, so a separate render pins the same content the criterion's reader
    // would open.
    for (review_rel, review) in skill_for_both_tools("config-station-review-home", "review") {
        for needle in ["Fowler code smells", "**Mysterious Name**"] {
            assert!(
                review.contains(needle),
                "{review_rel}: the smell baseline criterion 1 points at is no longer here ({needle:?} missing) — move the criterion's reference with it"
            );
        }
    }
}

/// Spec config-skill「技能規定固定輸入來源與四條內容判準」Scenario「判準四核實不
/// 執行引用指令」: criterion 4 names the static means of verification, forbids
/// running what it verifies, and exempts criterion 1's own payload probe.
#[test]
fn config_skill_criterion_four_verifies_statically() {
    for (rel, config) in skill_for_both_tools("config-criterion-four", "config") {
        let start = config
            .find("### Criterion 4")
            .unwrap_or_else(|| panic!("{rel}: missing the criterion 4 section"));
        let len = config[start..]
            .find("### The only reason to delete a line")
            .unwrap_or_else(|| panic!("{rel}: missing the deletion-reason section after criterion 4"));
        let criterion_four = &config[start..start + len];
        for needle in [
            // the four static means, one per reference kind
            "look it up on the filesystem",
            "text-search the source tree",
            "`package.json`",
            "`--help`",
            // the prohibition itself
            "Do NOT execute the referenced test or build commands",
            // the exemption: this skill's own probe stays allowed, and the ban
            // never reaches the skill's own verbs
            "Criterion 1's `speclink instructions <artifact> --json` probe is exempt",
            "the ban binds only the commands the document references",
        ] {
            assert!(
                criterion_four.contains(needle),
                "{rel}: criterion 4 is missing the static-verification phrase {needle:?}"
            );
        }
        assert!(
            !config.contains("Run the command; check the path"),
            "{rel}: the literal run-the-command instruction must be gone"
        );
        // the guardrail restates the prohibition with the same narrow scope as
        // the criterion body — an unconditional "never run anything" reading
        // would ban the skill's own probes
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("the referenced test and build commands themselves are never executed"),
            "{rel}: guardrails must forbid executing the referenced commands, and only those"
        );
    }
}

/// Spec config-skill「技能規定固定輸入來源與四條內容判準」Scenario「使用者裁決型
/// rule 不因來源被刪」: the four criteria are the only grounds for dropping an
/// existing line — provenance outside the fixed input set is not one of them.
#[test]
fn config_skill_limits_the_reason_for_deleting_a_line() {
    for (rel, config) in skill_for_both_tools("config-delete-reason", "config") {
        let start = config
            .find("### The only reason to delete a line")
            .unwrap_or_else(|| panic!("{rel}: missing the deletion-reason section"));
        let len = config[start..]
            .find("### What a scope hint narrows")
            .unwrap_or_else(|| panic!("{rel}: missing the scope-hint section after the deletion-reason one"));
        let section = &config[start..start + len];
        for needle in [
            "fails one of the four criteria",
            "cannot be derived from the fixed input set",
            "is NOT a reason to delete",
            "a user's ruling",
            // the user's own answer is the one ground beyond the four criteria
            "withdraws it",
        ] {
            assert!(
                section.contains(needle),
                "{rel}: the deletion-reason limit is missing {needle:?}"
            );
        }
        // the guardrail carries the limit with the SAME phrasing as the body,
        // so a future edit cannot drift one copy away from the other
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("**Don't delete for the wrong reason**"),
            "{rel}: guardrails must carry the deletion-reason limit"
        );
        assert!(
            config[guard..].contains("cannot be derived from the fixed input set"),
            "{rel}: the guardrail must reuse the body's exact non-derivable phrasing"
        );
    }
}

/// Spec config-skill「技能規定固定輸入來源與四條內容判準」Scenario「scope hint 收窄
/// 語意」: a hint narrows criteria 1–3 to the artifacts in scope, criterion 4's
/// reference check stays whole-document, and no hint means whole-document
/// throughout.
#[test]
fn config_skill_states_what_a_scope_hint_narrows() {
    for (rel, config) in skill_for_both_tools("config-scope-hint", "config") {
        let start = config
            .find("### What a scope hint narrows")
            .unwrap_or_else(|| panic!("{rel}: missing the scope-hint section"));
        // the semantics belong to step 2 (the criteria they narrow), not to the
        // interview or the write path
        let step_two = config
            .find("## Step 2")
            .unwrap_or_else(|| panic!("{rel}: missing the step 2 heading"));
        let step_three = config
            .find("## Step 3")
            .unwrap_or_else(|| panic!("{rel}: missing the step 3 heading"));
        assert!(
            step_two < start && start < step_three,
            "{rel}: the scope-hint section belongs inside step 2"
        );
        let section = &config[start..step_three];
        for needle in [
            "criteria 1–3 are re-judged only over the artifacts in scope",
            "Criterion 4's reference check always covers the whole document",
            "Without a hint, everything is re-judged over the whole document",
        ] {
            assert!(
                section.contains(needle),
                "{rel}: the scope-hint semantics are missing {needle:?}"
            );
        }
    }
}

/// Spec config-skill「技能規定政策欄位一次確認現值」/「技能規定 diff 先行與收斂驗收」:
/// step 3 shows every policy item in one table — worktree, test scope and the
/// review rules mode included, each with what "not set" means — asks one
/// keep-or-change question, and then asks only the items the user names. The
/// diff and the convergence check move to steps 5 and 6.
#[test]
fn config_skill_confirms_policy_in_one_table() {
    for (rel, config) in skill_for_both_tools("config-policy-table", "config") {
        let step_three = section_between(&rel, &config, "## Step 3", "## Step 4");
        // one table row per item, each carrying its not-set default
        for (item, default) in [
            ("`locale`", "English"),
            ("`spec_locale`", "English"),
            ("`tdd`", "`false`"),
            ("`audit`", "`false`"),
            ("`worktree`", "`false`"),
            ("test scope", "the full suite"),
            ("review rules mode", "not set (the built-in code-smell baseline only)"),
        ] {
            let row = step_three
                .lines()
                .find(|line| line.starts_with(&format!("| {item} |")))
                .unwrap_or_else(|| panic!("{rel}: the policy table has no {item} row"));
            assert!(
                row.trim_end().trim_end_matches('|').trim_end().ends_with(default),
                "{rel}: the {item} row must end with its not-set default {default:?}: {row}"
            );
        }
        for needle in [
            "not set — defaults to",
            // one question, and only the named items afterwards
            "keep everything, or change some of them",
            "ask nothing more and change no policy field",
            "only the items the user names",
            "A first run — a document with no policy field set yet — shows the same table",
            // never inferred, stated once for all seven items
            "Never infer any of these values from the repo, the test scope and the review rules mode included",
            // the tool limits and the plain-text fallback
            "option limit for one question, ask which ones as plain text",
            "run the whole confirmation as plain text",
            // worktree lands through the same dry-run approval; a refusal is relayed
            "speclink workflow-config set worktree <true|false>",
            "`--dry-run`",
            "In local mode that write syncs the skill files",
            "relay the refusal to the user as it stands",
            "do not close or remove any worktree yourself",
            // remote mode only changes the server's config
            "In remote mode the write changes only the server's config",
            "neither syncs the skill files nor checks for active worktrees",
        ] {
            assert!(
                step_three.contains(needle),
                "{rel}: step 3 is missing {needle:?}"
            );
        }
        // the one-by-one interview is gone
        assert!(
            !step_three.contains("one at a time, with the"),
            "{rel}: step 3 must no longer interview every field one at a time"
        );
        let step_five = section_between(&rel, &config, "## Step 5: Show the diff, then write", "## Step 6");
        for needle in [
            "speclink workflow-config set worktree <true|false> --dry-run",
            "speclink workflow-config review <critical|warning|suggestion> --stdin --dry-run",
            "speclink workflow-config review baseline <extend|replace> --dry-run",
            "In local mode the `worktree` write also syncs the skill files",
            // the dry-run comes first, the write only after approval
            "NEVER write before the user approves",
            "re-run the same commands without `--dry-run`",
        ] {
            assert!(
                step_five.contains(needle),
                "{rel}: step 5 is missing {needle:?}"
            );
        }
        let step_six = section_between(&rel, &config, "## Step 6: Verify convergence", "## Guardrails");
        assert!(
            step_six.contains("The second run's diffs must be empty"),
            "{rel}: step 6 must carry the convergence check"
        );
    }
}

/// Spec config-skill「技能規定任務驗證測試範圍的第五問」: the test scope is a row in
/// the policy table — never inferred, quoting an existing rule as its current
/// value, left alone when the user keeps everything — and each answer to the
/// question, once the user names the item, has its own landing route.
#[test]
fn config_skill_asks_the_test_scope_question() {
    for (rel, config) in skill_for_both_tools("config-fifth-question", "config") {
        let step_three = config
            .find("## Step 3")
            .unwrap_or_else(|| panic!("{rel}: missing the step 3 heading"));
        let audit_row = config
            .find("| `audit` |")
            .unwrap_or_else(|| panic!("{rel}: missing the audit row of the policy table"));
        let fifth = config
            .find("### The fifth question")
            .unwrap_or_else(|| panic!("{rel}: missing the fifth question section"));
        let sixth = config
            .find("### The sixth question")
            .unwrap_or_else(|| panic!("{rel}: missing the sixth question section"));
        assert!(
            step_three < audit_row && audit_row < fifth && fifth < sixth,
            "{rel}: the fifth question belongs inside step 3, after the policy table and before the sixth"
        );
        let section = &config[fifth..sixth];
        for needle in [
            // same nature as the policy fields: an answer, never a finding
            "an answer, not a finding",
            // the question itself, both answers named
            "run the full test suite, or only the tests for the surfaces",
            // an existing rule is the table's current value, and keeping it
            // leaves the rule alone
            "quote that rule as this row's current value",
            "the answer itself leaves the test-scope rule as it is",
            "like any other line, it still faces the four criteria",
            // answer A: build the mapping from what step 1 already read
            "dependency manifests you already read in Step 1",
            "`tasks` rules",
            "`--dry-run` approval",
            // answer B: write nothing new — and an existing rule is withdrawn by
            // this answer, not orphaned behind it
            "write no test-scope rule at all",
            "ruling to withdraw",
            "leave the current document as it is",
        ] {
            assert!(
                section.contains(needle),
                "{rel}: the fifth question is missing {needle:?}"
            );
        }
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("test scope and review rules mode included"),
            "{rel}: guardrails must name the fifth question alongside the policy fields"
        );
    }
}

/// Spec config-skill「技能規定審查規則的第六問與規則接收」: review rules are
/// optional — one question with three choices, not set by default and then the
/// `review` block is left alone — severity follows whether a violation has a
/// legitimate exception (wording is only a hint), and two more kinds of rule are
/// not taken: one a test or lint already guards, and one another station owns.
#[test]
fn config_skill_review_rules_are_optional() {
    for (rel, config) in skill_for_both_tools("config-review-optional", "config") {
        let sixth = section_between(&rel, &config, "### The sixth question", "## Step 4");
        for needle in [
            "Review rules are optional",
            "**not set** (the default)",
            "`extend`",
            "`replace`",
            // what show --json reports for a missing block, and the current value otherwise
            "baseline `extend` and three empty lists",
            "how many rules each of the three lists holds",
            // not set adds nothing; an existing block keeps its mode and rules, and
            // they still face step 4's checks
            "adds nothing to the `review` block",
            "Without a block, the review station keeps its built-in code-smell baseline alone",
            "With a block, its mode and rules stay as they are",
            "not a withdrawal",
            "proposed for removal like any other line",
            "a legitimate choice",
        ] {
            assert!(
                sixth.contains(needle),
                "{rel}: the sixth question is missing {needle:?}"
            );
        }
        let step_four = section_between(&rel, &config, "## Step 4", "## Step 5");
        for needle in [
            // severity by legitimate exception, wording only a hint, with a counterexample
            "legitimate exception",
            "→ `critical`",
            "→ `warning`",
            "→ `suggestion`",
            "The wording is a hint only",
            "never decides the list on its own",
            "so it is a `warning`",
            // already guarded: a targeted static lookup, never a read of the source
            "a test or a lint already guards",
            "search the lint configuration",
            "text-search for a test",
            "Do not read through the source code",
            // owned by another station, judged against this run's audit value —
            // and the verify case regardless of audit
            "With `audit` on, a security rule belongs to the audit station",
            "Whatever `audit` says, a rule that the code must follow an artifact belongs to the verify station",
            "confirmed in this run's table",
            "from off to on",
            "alongside the `audit` change",
            // the smell check runs under extend only
            "While the mode is `extend`, drop a rule that restates the smell baseline",
            "With `replace` the baseline does not apply",
            // with no mode, the audit removal and criteria 3 and 4 still run
            "With the mode not set, only two of these run",
            // review rules come from the user alone
            "Do not compose review rules from the fixed input set or from repo documents",
            "Review rules come only from what the user states",
        ] {
            assert!(
                step_four.contains(needle),
                "{rel}: step 4 is missing {needle:?}"
            );
        }
        for gone in [
            // severity no longer follows the rule's wording
            "suggest a list from its wording",
            // one word for the review rules mode's unset state
            "(or unset)",
            "does not touch the `review` block",
        ] {
            assert!(!config.contains(gone), "{rel}: {gone:?} must be gone");
        }
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("review rules are optional"),
            "{rel}: guardrails must say review rules are optional"
        );
    }
}

/// Spec config-skill「技能規定提醒的分流」: every reminder the user gives — stated,
/// pasted or in a file, never dug out of conversation history — goes through
/// three questions to one of four destinations; the review rule exit opens only
/// with a mode, a split suggestion only with a mode, and a reminder ahead of the
/// code waits. The report accounts for each one.
#[test]
fn config_skill_routes_reminders() {
    for (rel, config) in skill_for_both_tools("config-reminders", "config") {
        let step_four = section_between(&rel, &config, "## Step 4", "## Step 5");
        for needle in [
            // where reminders come from, and where they never come from
            "stated in the conversation",
            "pasted as a list",
            "given as a file path that you then read",
            "Do not search any tool's conversation history for reminders",
            // the three questions
            "in the code, or in a document",
            "reads only the patch",
            "find the violation late",
            // the four destinations, each reached by its condition
            "→ **a review rule**",
            "→ **a rule for one artifact**",
            "→ **both**",
            "→ **not taken**",
            // both sides only when each stage gets its own use, as two different sentences
            "each stage gets its own use",
            "describe different things",
            // a review rule never restates verify's job
            "the verify station's work",
            // no mode: the review rule exit is closed
            "review rule — not written",
            "lands only its artifact-rule sentence",
            // split suggestions: only with a mode, and suggested again after a decline
            "Suggest splitting",
            "suggests it again",
            "With the mode not set, suggest no split",
            // timing, checked through verbs only
            "not in the code yet",
            "`speclink discuss list --json`",
            "`speclink list --json`",
        ] {
            assert!(
                step_four.contains(needle),
                "{rel}: step 4 is missing {needle:?}"
            );
        }
        let step_six = section_between(&rel, &config, "## Step 6", "## Guardrails");
        for needle in [
            "every reminder and its destination",
            "a test or lint already guards it",
            "it belongs to another station",
            "it is not in the code yet",
        ] {
            assert!(
                step_six.contains(needle),
                "{rel}: the step 6 report is missing {needle:?}"
            );
        }
        let guard = config
            .find("## Guardrails")
            .unwrap_or_else(|| panic!("{rel}: missing the guardrails section"));
        assert!(
            config[guard..].contains("**Don't leave a reminder unaccounted for**"),
            "{rel}: guardrails must account for every reminder"
        );
    }
}

// --- quality skill: generation and the registry-description routing ---

/// Spec「品質關卡技能的生成與正典化」: `speclink update` generates the
/// speclink-quality skill file for both built-in tools, and its entry routing rides
/// the registry description (spec skill-routing), stating the trigger — both
/// stations up front; a single station calls that station directly — plus the
/// per-round pause.
#[test]
fn quality_skill_and_its_routing_are_generated_for_both_tools() {
    // The skill file itself: the shared fixture already generates and reads it
    // for both tools — its `expect` is the presence assertion.
    for (rel, content) in skill_for_both_tools("quality-gen", "quality") {
        assert!(
            !content.trim().is_empty(),
            "{rel}: the generated quality skill must not be empty"
        );
    }

    // Entry routing now rides the registry description (spec skill-routing
    // 「入口路由由技能描述承載」): the both-stations trigger and the single-station
    // branch must be readable from the tool's skill list, before the body is opened.
    let description = skills::registry()
        .into_iter()
        .find(|s| s.name == "quality")
        .expect("the quality skill is registered")
        .description;
    for needle in ["both quality stations", "only one station"] {
        assert!(
            description.contains(needle),
            "the quality description must state {needle:?}: {description}"
        );
    }
    // And it must actually reach the generated frontmatter of BOTH tools — a
    // description that never lands in the skill file routes nothing.
    for (rel, content) in skill_for_both_tools("quality-route", "quality") {
        let line = content
            .lines()
            .find(|l| l.starts_with("description:"))
            .unwrap_or_else(|| panic!("{rel}: no frontmatter description"));
        assert!(
            line.contains("both quality stations"),
            "{rel}: the frontmatter description must carry the both-stations trigger: {line}"
        );
    }
}

/// Spec「兩站時序的編排行為」: the skill hands every round back to the user —
/// both stations check without stamping, the round ends in a pause, and nothing
/// is fixed, stamped or archived without the user's answer. Pinned as literals
/// so a later rewrite cannot quietly slide back to fixing and stamping on its own.
#[test]
fn quality_skill_pauses_after_every_round_for_the_user() {
    for (rel, content) in skill_for_both_tools("quality-pause", "quality") {
        // The frontmatter description travels into the tool's skill list, so
        // the pause has to be stated there too, not only in the body.
        let description = content
            .lines()
            .find(|l| l.starts_with("description:"))
            .unwrap_or_else(|| panic!("{rel}: no frontmatter description"));
        assert!(
            description.contains("pausing after every round"),
            "{rel}: the description must state the per-round pause: {description}"
        );
        assert!(
            content.contains("pauses after every round"),
            "{rel}: the opening must state that every round ends in a pause"
        );
        // The pause is a step of its own, not a footnote inside another step.
        assert!(
            content.contains("**Stop and ask"),
            "{rel}: the round's pause must be a step of its own"
        );
        // The other exits depend on what the round found or on how the run
        // stopped; the fix-nothing one is always on the menu, and it is the one
        // a drift back to auto-fixing would drop.
        assert!(
            content.contains("Fix nothing and stop"),
            "{rel}: the pause must offer the fix-nothing exit"
        );
        // A clean round is the tempting one to auto-close — it pauses too.
        assert!(
            content.contains("A clean round pauses too"),
            "{rel}: a clean round must pause like every other round"
        );
        // The stamps are the user's call, not the skill's initiative.
        assert!(
            content.contains("Only on the user's say-so"),
            "{rel}: the closing stamps must wait for the user's answer"
        );
        // Findings the user passed on ride into the closing stamps as
        // reservations — the closing path must say so, or the agent stalls at
        // the stations' never-`--accept`-unprompted rule (or worse, presumes
        // the authorization).
        assert!(
            content.contains("with reservations"),
            "{rel}: the closing path must name the reservation stamp for carried findings"
        );
    }
}

/// Spec quality-skill「兩站時序的編排行為」: the pause shows what a fix would change in the
/// artifacts before the user answers, and the fix round finishes such a fix through the
/// stations' gate instead of ending the run.
#[test]
fn quality_skill_finishes_fixes_that_change_the_artifacts() {
    for (rel, content) in skill_for_both_tools("quality-artifact-fix", "quality") {
        let pause = section_between(&rel, &content, "4. **Stop and ask", "5. **Fix exactly what was chosen**");
        let (listed, options) = pause.split_once("The options:").unwrap_or_else(|| panic!("{rel}: the pause has no options"));
        assert_has(
            &rel,
            listed,
            &[
                "the findings whose fix would touch an artifact",
                "the fix adds a task or changes what a Requirement means",
                "show under it the tasks to add and the Requirements to change",
                "A severe problem that a station left out of its ticket, because the fixes did not cause it, is listed here too",
            ],
        );
        assert_has(&rel, options, &["every finding from both stations, the listed tasks and Requirement changes included"]);

        let fix = section_between(&rel, &content, "5. **Fix exactly what was chosen**", "6. **Another round, still no stamp**");
        assert_has(
            &rel,
            fix,
            &[
                "Then pass both stations' **Verification gate** before moving on",
                "A fix that adds a task or changes what a Requirement means is finished here as well, by the gate's own steps",
                "the user runs no other skill for it",
                "start no new round and go back to step 4's pause",
                "say what is done and what is missing",
                "the stopped fix goes on from there",
            ],
        );
        assert_lacks(&rel, &content, &["this run ends as **scope changed**"]);

        // After such a stop, the fixes that did land can go to a round of their own.
        let validate = section_between(&rel, options, "- **Validate what is fixed**", "- **Fix nothing and stop**");
        assert_has(
            &rel,
            validate,
            &[
                "offer this option only when a **scope changed** stop led to this pause and chosen fixes are in place",
                "passes both stations' **Verification gate** on those fixes and goes to step 6",
                "stays in its ticket, unresolved, and does not count as passed on",
                "that fix is first handled as the gate says for a fix that stopped halfway, and its `[M]` tasks stay as they are",
            ],
        );
        assert_has(&rel, options, &["**validate what is fixed** goes to step 6"]);
    }
}

/// Spec quality-skill「修到乾淨選項」: one answer covers the rounds that follow. The option
/// needs a must-fix finding, says that artifact changes are included, reports each round
/// without asking, and comes back to the pause in eight cases — with no stamp in any of them.
/// A must-fix finding the user passed on earlier counts nowhere here and is not fixed.
#[test]
fn quality_skill_offers_fix_until_clean() {
    for (rel, content) in skill_for_both_tools("quality-until-clean", "quality") {
        // Example「停頓處的選項」: the options stand in the table's column order, and each
        // carries the condition that decides its cells.
        let pause = section_between(&rel, &content, "The options:", "**Top-severity findings left unfixed are confirmed here, once.**");
        let headings = ["- **Fix everything**", "- **Fix until clean**", "- **Fix a selection**", "- **Validate what is fixed**", "- **Fix nothing and stop**", "- **Go to the closing stamps**", "Options with nothing to act on"];
        let option = |index: usize| section_between(&rel, pause, headings[index], headings[index + 1]);
        assert_has(&rel, option(1), &["offer this option only when the round left at least one must-fix finding"]);
        assert_has(&rel, option(5), &["offer this option ONLY when both stations' must-fix sets are empty"]);
        for unconditional in [0, 2, 4] {
            assert_lacks(&rel, option(unconditional), &["offer this option"]);
        }
        assert_has(
            &rel,
            pause,
            &[
                "the must-fix set leaves out the must-fix findings that a ticket carries as `(accepted)`",
                "**Fix everything** and **Fix until clean** do not touch them",
                "the user names one under **Fix a selection** to have it fixed after all",
            ],
        );
        assert_has(&rel, pause, &["a round where both stations found nothing offers **Fix nothing and stop** and the closing options"]);
        assert_has(
            &rel,
            option(1),
            &[
                "This round and every later round count as a **Fix everything** answer",
                "fixes that add a task or change what a Requirement means included",
                "The option's description says so",
            ],
        );
        assert_has(&rel, &content, &["A **fix everything**, **fix until clean** or **fix a selection** answer continues to step 5"]);

        let round = section_between(&rel, &content, "6. **Another round, still no stamp**", "7. **Closing stamps, back to back**");
        let (_, until_clean) = round.split_once("**While Fix until clean is on**").unwrap_or_else(|| panic!("{rel}: step 6 does not say how the option runs"));
        assert_has(
            &rel,
            until_clean,
            &[
                "report a summary after each round instead of asking",
                "with every finding of that round except those step 4 leaves out",
                "the round's number",
                "the findings that were fixed",
                "how many must-fix findings are left",
                "the artifact passages that changed",
                "the tasks that were added",
                "never stamps, archives, commits or pushes",
            ],
        );
        let stops = [
            "Stop at step 4's pause, and say why, when one of these applies.",
            "first finish what the gate says to finish",
            "- both stations' must-fix sets are empty",
            "- a fix can go two or more ways and the user has to choose",
            "- a fix needs an `[M]` manual task",
            "- a write-back or a schema switch is refused, or `speclink validate` still fails after its errors were corrected",
            "- the build or an affected test stays red after you tried to fix it",
            "- a station ended as **scope changed / failed** over a severe problem that the fixes did not cause",
            "- a station still has must-fix findings, and no fewer than in the round before",
            "- a finding of the top severity cannot be fixed",
        ];
        assert_eq!(out_of_order(until_clean, &stops), None, "{rel}: the eight stops, in order\n{until_clean}");

        // The rule that every round pauses names the option as its one exception.
        let why = section_between(&rel, &content, "**Why every round pauses**", "**Entry condition**");
        assert_has(&rel, why, &["**Fix until clean**", "A clean round is not an exception"]);
        let guardrails = section_between(&rel, &content, "**Guardrails**", "## Next steps");
        assert_has(&rel, guardrails, &["only **Fix until clean** skips it"]);
    }
}

/// Spec quality-skill「蓋章前的預防提醒」: before the first round freezes a scope, a
/// branch other than the main branch is compared with it, and files both sides
/// changed pause the run with a rebase recommendation; the closing-stamps option
/// carries a CI note when the repository has CI configuration. The skill itself
/// never rebases, merges, pushes or checks CI.
#[test]
fn quality_skill_warns_before_stale_stamps() {
    for (rel, content) in skill_for_both_tools("quality-stale-stamps", "quality") {
        // The comparison opens step 1, ahead of the stations' own preparation —
        // which is where the first round's scopes freeze.
        let prepare = position(&rel, &content, "**Prepare both stations**");
        let compare = position(&rel, &content, "**Compare with the main branch first — first round only.**");
        let walk = position(&rel, &content, "steps 1–4 (choose the change");
        assert!(prepare < compare && compare < walk, "{rel}: the comparison runs before the scopes freeze");
        let check = &content[compare..walk];
        for needle in [
            // where the comparison is skipped: a ticket on either station binds the
            // starting point, and later rounds already froze theirs
            "either station already has a ticket",
            "The current branch (`git branch --show-current`) is the main branch, or no main branch can be found → continue without a pause.",
            // a worktree lands on the branch the main checkout is on
            "`git -C <main-checkout> branch --show-current`",
            // the two file lists and their intersection
            "`git merge-base HEAD <main>`",
            "`git diff --name-only --no-renames <fork-point> <main>`",
            "`git diff --name-only --no-renames <fork-point>`",
            "`git ls-files --others --exclude-standard`",
            "The two lists share no file → continue without a pause.",
            // shared files: list them, say why, recommend, wait
            "list the shared files",
            "say that a rebase after the stamps would turn them stale",
            "a new stamp re-runs both stations from a first round",
            "recommend rebasing onto the main branch (or merging it in) first",
            "Wait for the user's answer",
            // after the user's rebase: the change's files are committed before the
            // starting point moves, by the user or on the user's say-so
            "with the change's files committed beforehand (new files included)",
            "before you run `speclink review prepare`, make sure the change's files, new files included, are committed",
            "ask the user to commit them, or commit them on the user's say-so",
            "`speclink review prepare \"<change-name>\" --base \"<new-fork-point>\"`",
            "If it fails, report its error",
            // the skill reminds; the user acts
            "it never rebases, merges or pushes on its own",
        ] {
            assert!(check.contains(needle), "{rel}: missing {needle:?}");
        }

        // The skill's own description of what it owns and of its pauses names the
        // step-1 pause as the exception, so the rules do not contradict each other.
        for needle in [
            "and the main-branch comparison before the first round (step 1) — nothing else",
            "apart from step 1's main-branch comparison, which runs before any station starts, this skill's only pause before the stamps is step 4",
        ] {
            assert!(content.contains(needle), "{rel}: missing {needle:?}");
        }

        // The CI note rides the closing-stamps option of the round's pause.
        let closing = position(&rel, &content, "- **Go to the closing stamps**");
        let rest = position(&rel, &content, "Options with nothing to act on");
        assert!(closing < rest, "{rel}: the closing-stamps option comes before the menu's closing line");
        let option = &content[closing..rest];
        for needle in [
            "When the repository has CI configuration",
            "`.github/workflows/`",
            "commit and push first, then confirm that CI passed on every platform for that commit",
            "a fix for CI after the stamps turns them stale",
            "This adds no question and no option",
            "the skill neither pushes nor checks CI status itself",
        ] {
            assert!(option.contains(needle), "{rel}: missing {needle:?}");
        }
    }
}

/// Spec「worktree-merge 技能的生成」＋「收尾流程指示」: a standalone template whose
/// preflight, conflict and cleanup stop points are all stated.
#[test]
fn worktree_merge_skill_states_preflight_conflict_and_cleanup() {
    for (rel, content) in worktree_skill_for_both_tools("wt-merge", "worktree-merge") {
        // preflight: both trees clean, and never acting on the user's behalf
        assert!(
            content.contains("Main tree not clean") && content.contains("Worktree not fully committed"),
            "{rel}: both preflight conditions must be stated"
        );
        // preflight: the merge target is verified, not assumed — merging while
        // parked on another speclink/* branch must stop, and the target branch
        // is announced so a wrong destination is visible before the merge.
        assert!(
            content.contains("branch --show-current"),
            "{rel}: preflight must check which branch the main checkout is on"
        );
        assert!(
            content.contains("Do **NOT** stash on their behalf"),
            "{rel}: must forbid stashing for the user"
        );
        assert!(
            content.contains("Do **NOT** commit on their behalf"),
            "{rel}: must forbid committing for the user"
        );
        // merge ladder: rebase the branch onto the verified target inside the
        // worktree first, then land it as a fast-forward so the graph stays a
        // straight line instead of collecting a merge node per parallel change.
        assert!(
            content.contains("rebase \"<target-branch>\""),
            "{rel}: the ladder must rebase the branch onto the verified merge target"
        );
        assert!(
            content.contains("merge --ff-only"),
            "{rel}: a successful rebase must land as a fast-forward"
        );
        // the rebase runs inside the worktree, so the prerequisite must not
        // claim otherwise — a reader who believes it stops or rebases in the
        // wrong tree.
        assert!(
            !content.contains("not in the worktree"),
            "{rel}: the prerequisite contradicts step 3, which rebases inside the worktree"
        );
        // a fast-forward can be refused when the target moved on mid-flight —
        // with parallel worktrees that is a live race, and leaving it unstated
        // strands the agent on a mutating step.
        assert!(
            content.contains("If the fast-forward is refused"),
            "{rel}: a refused fast-forward must have a stated exit"
        );
        // ladder fallback: a rebase conflict restores the branch untouched and
        // drops back to the plain merge, so the worst case equals the old flow.
        assert!(
            content.contains("rebase --abort") && content.contains("fall back to a plain merge"),
            "{rel}: a rebase conflict must restore the branch and fall back to the plain merge"
        );
        // conflict: abort, report, never edit
        assert!(
            content.contains("merge --abort"),
            "{rel}: a conflict must abort rather than leave a half-merge"
        );
        assert!(
            content.contains("do **NOT** commit a partial merge"),
            "{rel}: must forbid committing a partial merge"
        );
        // the guardrail list must carry the rebase red line too, not just merge
        assert!(
            content.contains("Never resolve rebase conflicts"),
            "{rel}: the guardrails must forbid resolving rebase conflicts"
        );
        // both ladder exits reach the success output, so it has to say which
        // one was taken — a merge node the user was not told about is a surprise
        assert!(
            content.contains("Landed as"),
            "{rel}: the success output must state whether it landed as a fast-forward"
        );
        // cleanup and hand-off
        assert!(
            content.contains("worktree remove") && content.contains("branch -d"),
            "{rel}: a successful merge must remove the worktree and delete the branch"
        );
        // Prefix-agnostic: the slash token renders as `/speclink-` for Claude
        // and `$speclink-` for codex, so match the skill names themselves.
        assert!(
            content.contains("speclink-review")
                && content.contains("speclink-verify")
                && content.contains("speclink-archive"),
            "{rel}: must point at the quality stations and archive"
        );
        // standalone: it must NOT drag the apply body along
        assert!(
            !content.contains("Rationalization Table"),
            "{rel}: worktree-merge is a standalone template, not a composition"
        );
    }
}

// --- baseline skill: workflow config and specs rules (baseline-apply-spec-rules) ---

/// Spec「盤點前取得 workflow config 並套用 specs 產出規則」: the baseline skill
/// loads the effective workflow config through `speclink workflow-config show
/// --json` (never by reading config.yaml by hand), applies every `rules.specs`
/// entry to every spec it writes, discloses the applied rules in the map
/// confirmation and in the final report, and states that `validate` checks
/// structure only.
#[test]
fn baseline_skill_loads_workflow_config_and_applies_specs_rules() {
    for (rel, content) in skill_for_both_tools("baseline-rules", "baseline") {
        for needle in [
            "speclink workflow-config show --json",
            "rules.specs",
            "MUST honour every entry",
            "none (no rules.specs configured)",
            "Specs rules applied this run",
            "(from rules.specs,",
            "checks structure only",
            "never fall back to reading",
        ] {
            assert!(content.contains(needle), "{rel}: missing phrase {needle:?}");
        }
        // The old Step 1 sentence, matched by a fragment that depends on neither the
        // spec_dir rendering nor the capitalisation of "read".
        assert!(
            !content.contains("(project context, and `spec_locale` — write spec prose"),
            "{rel}: the old hand-read config.yaml sentence must be gone"
        );
    }
}

// --- baseline skill: writing rules (spec-requirement-writing-rules) ---

/// Spec「基準盤點的需求照規格的寫法撰寫」Scenario「技能檔的撰寫規則含三條寫法」與
/// 「驗證不檢查寫法」: Step 4 carries the three writing rules, the exact-names and
/// no-history sentences, and every rule it had before; Step 5 still runs strict
/// validation and adds no check on how a requirement is written.
#[test]
fn baseline_skill_writes_requirements_by_the_spec_writing_rules() {
    const ADDED: [&str; 6] = [
        "- **One requirement, one thing.** Each behavior you inventory gets its own requirement",
        "- **Open with the behavior.** The first sentence is short and says who does what.",
        "- **Conditions as a list, comparisons as a table.** Put three or more conditions, cases or exceptions in a bullet list, one per line. Put values that differ by case in a table.",
        "Keep the exact names: commands, flags, field names and values stay as they are.",
        "No revision history in requirement text",
        "The three rules above and every `rules.specs` entry apply together",
    ];
    const KEPT: [&str; 4] = [
        "- **Evidence or flag it.** Every requirement traces to code or tests you actually read.",
        "- Behavior only — no implementation details (module names, algorithms) in requirement text.",
        "- 4 hashes for `#### Scenario:`, SHALL/MUST keywords in English, prose in the `specLocale` language.",
        "- **Honour every `rules.specs` entry.** Every spec you write MUST honour every entry, verbatim",
    ];
    for (rel, content) in skill_for_both_tools("baseline-writing", "baseline") {
        let step4 = section_between(&rel, &content, "## Step 4", "## Step 5");
        for phrase in ADDED.iter().chain(&KEPT) {
            assert!(step4.contains(phrase), "{rel}: Step 4 must carry {phrase:?}\n{step4}");
        }
        let step5 = section_between(&rel, &content, "## Step 5", "## Guardrails");
        for phrase in ["speclink validate --specs --all --strict", "Fix structural findings"] {
            assert!(step5.contains(phrase), "{rel}: Step 5 still carries {phrase:?}\n{step5}");
        }
        for word in ["one thing", "first sentence", "table", "writing rule", "revision history"] {
            assert!(!step5.contains(word), "{rel}: Step 5 must not check the writing ({word})\n{step5}");
        }
    }
}

/// Scenario「規則與語言設定無關」: Step 4 reads the same for every `locale` and
/// `spec_locale` value the requirement names. Rendering a skill file takes no language
/// input today, so this is a guard: it fails only when someone gives it one.
#[test]
fn baseline_writing_rules_do_not_follow_the_language_settings() {
    const REL: &str = ".claude/skills/speclink-baseline/SKILL.md";
    let rendered: Vec<String> = [
        ("unset", "schema: spec-driven\n"),
        ("spec-auto", "spec_locale: auto\n"),
        ("spec-tw", "spec_locale: tw\n"),
        ("spec-ja", "spec_locale: ja\n"),
        ("spec-en", "spec_locale: en\n"),
        ("tw", "locale: tw\n"),
        ("ja", "locale: ja\n"),
        ("en", "locale: en\n"),
    ]
    .into_iter()
    .map(|(tag, config)| {
        let root = workspace_for(&format!("baseline-lang-{tag}"), Tool::Claude, Some(config));
        let content = read_generated(&root.dir, REL);
        section_between(REL, &content, "## Step 4", "## Step 5").to_string()
    })
    .collect();
    assert!(rendered[0].contains("- **One requirement, one thing.**"), "{}", rendered[0]);
    assert!(rendered.windows(2).all(|w| w[0] == w[1]), "the writing rules read the same for every language setting");
}

// --- discuss and improve skills: discuss-conclusion-bullets ---

/// One block of a generated skill: the text from `start` (inclusive) up to the first
/// `end` after it — a step up to the next step heading, or a `speclink discuss
/// conclude` heredoc up to its `CONCLUSION_EOF` line. Bounding the block keeps a
/// phrase missing from THIS block from being found further down the file.
pub(super) fn section_between<'a>(rel: &str, content: &'a str, start: &str, end: &str) -> &'a str {
    let from = content
        .find(start)
        .unwrap_or_else(|| panic!("{rel}: missing {start:?}"));
    let block = &content[from..];
    let to = block
        .find(end)
        .unwrap_or_else(|| panic!("{rel}: the {start:?} block has no {end:?}"));
    &block[..to]
}

/// The line right after the first line of `block` that starts with `field`.
fn line_after<'a>(rel: &str, block: &'a str, field: &str) -> &'a str {
    let at = block
        .find(field)
        .unwrap_or_else(|| panic!("{rel}: no {field} line in the template:\n{block}"));
    block[at..].lines().nth(1).unwrap_or("")
}

/// A Conclusion template in Document rule 8 shape: `- ` bullets right under
/// `**Decision**:` together with the per-cut bullet and its indented sub-point (unless the
/// template's verdict is a single sentence), `- ` bullets under `**Rejected alternatives**:`,
/// and the `- ` item shape demonstrated on the `**Deferred**:` line.
fn assert_conclusion_bullets(rel: &str, block: &str, decision_bulleted: bool) {
    if decision_bulleted {
        let next = line_after(rel, block, "**Decision**:");
        assert!(
            next.starts_with("- "),
            "{rel}: Decision must be followed by a `- ` bullet, got {next:?}"
        );
        // 多刀 bullet 與其縮排子項：Decision 條列的模板一律示範，缺行即 panic
        let next = line_after(rel, block, "- **cut N `change-name`**:");
        assert!(
            next.starts_with("  - "),
            "{rel}: the per-cut bullet must carry an indented sub-point, got {next:?}"
        );
    }
    let next = line_after(rel, block, "**Rejected alternatives**:");
    assert!(
        next.starts_with("- "),
        "{rel}: Rejected alternatives must be followed by a `- ` bullet, got {next:?}"
    );
    let deferred = block
        .lines()
        .find(|line| line.starts_with("**Deferred**:"))
        .unwrap_or_else(|| panic!("{rel}: no **Deferred**: line in the template:\n{block}"));
    assert!(
        deferred.contains("`- "),
        "{rel}: Deferred must show the `- ` item shape, got {deferred:?}"
    );
}

/// The heading line (`## ` or `### `, outside fenced code) of the section that holds byte
/// offset `at`, and the section's text from that heading up to the next heading.
fn section_around<'a>(rel: &str, content: &'a str, at: usize) -> (&'a str, &'a str) {
    let headings: Vec<usize> = crate::lines_outside_fences(content)
        .into_iter()
        .filter(|(_, line)| line.starts_with("## ") || line.starts_with("### "))
        .map(|(offset, _)| offset)
        .collect();
    let start = *headings
        .iter()
        .rev()
        .find(|&&h| h <= at)
        .unwrap_or_else(|| panic!("{rel}: no heading above offset {at}"));
    let end = headings
        .iter()
        .copied()
        .find(|&h| h > at)
        .unwrap_or(content.len());
    let heading = content[start..].lines().next().unwrap_or("");
    (heading, &content[start..end])
}

/// Whether `text` names `step` ("Step 8") as a whole number, so "Step 80" does not count.
fn names_step(text: &str, step: &str) -> bool {
    text.match_indices(step)
        .any(|(at, _)| !text[at + step.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

#[test]
fn names_step_does_not_take_a_longer_step_number() {
    assert!(names_step("see Step 8.", "Step 8"));
    assert!(names_step("see Step 8", "Step 8"));
    assert!(!names_step("see Step 80.", "Step 8"));
    assert!(!names_step("see Step 81 and Step 9", "Step 8"));
}

/// Spec skill-authoring「技能原稿的跨模型寫法規範」, Scenario「技能引用依工具渲染」＋
/// Example「同一個引用在四種渲染目標」: drift's source writes `/speclink:ingest`, and each
/// render target spells it its own way; the codex files carry no `/speclink-` reference
/// (skill directory paths such as `.agents/skills/speclink-apply` are not references).
#[test]
fn skill_references_render_per_tool() {
    let expected = "ingest <change-name>`";
    for (tag, tool, skills_dir, spelling) in [
        (
            "reference-claude",
            Tool::Claude,
            ".claude/skills",
            "/speclink-",
        ),
        (
            "reference-codex",
            Tool::Codex,
            ".agents/skills",
            "$speclink-",
        ),
        (
            "reference-copilot",
            Tool::Copilot,
            ".github/skills",
            "/speclink-",
        ),
    ] {
        let root = TempRoot::new(tag);
        init::init(&root.dir, &[tool], true, "speclink").unwrap();
        let files = generated_files(&root.dir, skills_dir);
        let (rel, drift) = files
            .iter()
            .find(|(rel, _)| rel.contains("speclink-drift/"))
            .unwrap_or_else(|| panic!("{tag}: no drift skill"));
        assert!(
            drift.contains(&format!("`{spelling}{expected}")),
            "{rel}: /speclink:ingest must render as {spelling}ingest"
        );
        if tool == Tool::Codex {
            let reference = crate::slash_skill_reference();
            for (rel, content) in &files {
                assert!(
                    !reference.is_match(content),
                    "{rel}: a codex skill must not carry a /speclink- reference"
                );
            }
        }
    }
    let root = neutral_project("reference-neutral", "cli", "");
    let files = generated_files(&root.dir, ".xyz/skills");
    let (rel, drift) = files
        .iter()
        .find(|(rel, _)| rel.contains("speclink-drift/"))
        .expect("neutral drift skill");
    // 中性渲染把另一支技能寫成它的技能名稱，和動詞（`speclink <動詞>`）分得開
    //（workspace-tools「中性渲染目標」）。
    assert!(
        drift.contains(&format!("`speclink-{expected}")),
        "{rel}: /speclink:ingest must render as the skill name `speclink-ingest`"
    );
    assert!(
        !drift.contains(&format!("`speclink {expected}")),
        "{rel}: a hand-off must not read as the verb `speclink ingest`"
    );
}

/// Spec discuss-skill「討論記錄的樹慣例與格式不變」, Scenario「技能檔載有結論條列規則且
/// 三種渲染目標同源」＋ improve-skill「conclude 範例與討論結論條列規則同形」: the
/// generated discuss skill states the Conclusion counterpart of the Position rule exactly
/// once, in the step that writes the conclusion, next to the bullet-shaped conclude
/// heredoc; the Document rules list and the "Capture decisions" summary point at that
/// step in one sentence instead of copying the rule or a second template. improve's two
/// conclude heredocs are bullet-shaped too. The neutral targets share the assets and are
/// pinned by their golden snapshots.
#[test]
fn discuss_skill_carries_the_conclusion_bullets_rule() {
    // 規則全文的片語：各只出現一次，且都在 conclude 步驟裡。
    const RULE_PHRASES: [&str; 5] = [
        "Rejected alternatives or Deferred exceeds one sentence it SHALL be bulleted",
        "Rationale / Capture to / Next stay a single paragraph",
        "never trim it to shorten the record",
        "one bullet per cut, headed",
        "existing records are not rewritten",
    ];
    // conclude 範例的提示字句。
    const TEMPLATE_HINTS: [&str; 7] = [
        "a one-sentence verdict; beyond one sentence, bullet it",
        "one settled point per line — keep every detail, never trim",
        "one bullet per cut when several changes spin out",
        "that cut's details, one item each",
        "the key trade-off that drove it — a single paragraph",
        "option — why it lost, one per line",
        "`- question — why not now`, one per line",
    ];
    for (rel, content) in skill_for_both_tools("discuss-conclusion-bullets", "discuss") {
        let anchor = "speclink discuss conclude <slug> --stdin";
        let heredoc = section_between(&rel, &content, anchor, "\nCONCLUSION_EOF");
        assert_conclusion_bullets(&rel, heredoc, true);
        for hint in TEMPLATE_HINTS {
            assert!(
                heredoc.contains(hint),
                "{rel}: the conclude template lacks the hint {hint:?}:\n{heredoc}"
            );
        }
        let (heading, conclude_step) =
            section_around(&rel, &content, content.find(anchor).unwrap());
        let step = heading
            .split_whitespace()
            .skip_while(|word| *word != "Step")
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
            .trim_end_matches(':')
            .to_string();
        assert!(
            step.starts_with("Step "),
            "{rel}: the conclude heredoc must sit in a numbered step, got heading {heading:?}"
        );
        for needle in RULE_PHRASES {
            assert_eq!(
                content.matches(needle).count(),
                1,
                "{rel}: the conclusion rule must be stated exactly once ({needle:?})"
            );
            assert!(
                conclude_step.contains(needle),
                "{rel}: {needle:?} must sit in the conclude step ({heading})"
            );
        }
        // 文件規則清單：第 8 條只剩一句指向 conclude 步驟。
        let pointer = content
            .lines()
            .find(|line| line.starts_with("8. **Conclusion bullets over prose.**"))
            .unwrap_or_else(|| panic!("{rel}: Document rule 8 is missing"));
        assert!(
            names_step(pointer, &step),
            "{rel}: Document rule 8 must point at {step}, got {pointer:?}"
        );
        // Capture decisions：一句話指向 conclude 步驟，不另抄結論樣板。
        let (_, capture) = section_around(
            &rel,
            &content,
            content
                .find("### Capture decisions")
                .unwrap_or_else(|| panic!("{rel}: missing the Capture decisions section")),
        );
        assert!(
            names_step(capture, &step),
            "{rel}: Capture decisions must point at {step}"
        );
        for field in ["**Decision**:", "**Rejected alternatives**:"] {
            assert!(
                !capture.contains(field),
                "{rel}: Capture decisions must not carry a second conclusion template ({field})"
            );
        }
    }
    // improve 是 discuss 的鏡像入口、寫同一種記錄：收斂範例的 Decision 條列，全數否決
    // 範例的 Decision 是一句「不做」定論、只有 Rejected alternatives 條列。
    for (rel, content) in skill_for_both_tools("improve-conclusion-bullets", "improve") {
        let anchor = "speclink discuss conclude improve-<scope> --stdin";
        let blocks: Vec<&str> = content
            .match_indices(anchor)
            .map(|(from, _)| {
                section_between(&rel, &content[from..], anchor, "\nCONCLUSION_EOF")
            })
            .collect();
        assert_eq!(
            blocks.len(),
            2,
            "{rel}: expected the converging and the no-change conclude examples"
        );
        for block in blocks {
            let no_change = block.contains("**Decision**: no change");
            assert_conclusion_bullets(&rel, block, !no_change);
        }
    }
}

// --- spec-dir-migration「技能檔依實際規格資料夾渲染」 ---

/// A project with `.speclink.yaml` (claude, plus `extra` lines) and a legacy
/// `openspec/` holding one change, synced by `update`.
fn layout_project(tag: &str, extra: &str, git_init: bool) -> TempRoot {
    let root = TempRoot::new(tag);
    std::fs::write(root.dir.join(".speclink.yaml"), format!("tools: [claude]\n{extra}")).unwrap();
    let change = root.dir.join("openspec").join("changes").join("demo");
    std::fs::create_dir_all(&change).unwrap();
    std::fs::write(change.join(".openspec.yaml"), "schema: spec-driven\n").unwrap();
    if git_init {
        // An untracked openspec/ counts as uncommitted: the migration waits.
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(&root.dir)
            .args(["init", "-q"])
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "git init");
    }
    init::update(&root.dir, false).unwrap();
    root
}

fn commit_skill(root: &TempRoot) -> String {
    std::fs::read_to_string(root.dir.join(".claude/skills/speclink-commit/SKILL.md")).unwrap()
}

#[test]
fn skills_render_effective_spec_dir() {
    // 遷移後：規格資料夾為 speclink/。
    let migrated = layout_project("effective-migrated", "", false);
    assert!(migrated.dir.join("speclink").is_dir(), "the legacy layout migrated");
    let commit = commit_skill(&migrated);
    assert!(commit.contains("M  speclink/changes/<name>/proposal.md"), "{commit}");
    assert!(!commit.contains("openspec/"), "no openspec/ left in speclink-commit");
    let manual =
        std::fs::read_to_string(migrated.dir.join(".claude/skills/speclink-manual/SKILL.md")).unwrap();
    let description = manual.lines().find(|l| l.starts_with("description:")).unwrap();
    assert!(description.contains("speclink/manual/"), "{description}");

    // 暫緩中：仍是 openspec/。
    let deferred = layout_project("effective-deferred", "", true);
    assert!(deferred.dir.join("openspec").is_dir() && !deferred.dir.join("speclink").exists());
    assert!(commit_skill(&deferred).contains("M  openspec/changes/<name>/proposal.md"));

    // 自訂 spec_dir：docs/specs/。
    let custom = layout_project("effective-custom", "spec_dir: docs/specs\n", false);
    assert!(commit_skill(&custom).contains("M  docs/specs/changes/<name>/proposal.md"));

    // 原稿不寫死舊資料夾或舊資料檔名。
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("skills");
    for entry in std::fs::read_dir(&assets).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for needle in ["openspec/", ".openspec.yaml"] {
            assert!(!text.contains(needle), "{} still names {needle}", path.display());
        }
    }
}
