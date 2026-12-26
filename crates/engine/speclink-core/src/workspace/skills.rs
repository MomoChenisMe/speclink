//! Skill registry, embedded bodies, and rendering (frontmatter + placeholder substitution).

use crate::config::{CustomTool, Invocation};
use crate::init::ASSET_VERSION;

/// The render targets: a built-in tool (claude, codex, copilot, pi, cursor) or a custom
/// descriptor.
/// Descriptors render the NEUTRAL body: no tool-specific slash prefix, no plan-mode
/// references, verb wording decided by the descriptor's `invocation`.
#[derive(Clone, Copy)]
pub enum RenderTarget<'a> {
    Builtin(Tool),
    Custom(&'a CustomTool),
}

/// A tool target for generated skills. Speclink deliberately scopes the tool matrix to
/// claude, codex, copilot, pi and cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Claude,
    Codex,
    Copilot,
    Pi,
    Cursor,
}

impl Tool {
    /// Every built-in tool, in the order selections and reports list them. The engine
    /// walks it for generation, deselection, the reserved descriptor names and
    /// directories, the asset lock and its error messages; the adapters (CLI hint, Node
    /// SDK, desktop) spell the set out in their own wording, pinned by their tests.
    pub const ALL: [Tool; 5] = [Tool::Claude, Tool::Codex, Tool::Copilot, Tool::Pi, Tool::Cursor];

    /// The built-in names as error messages list them: `claude, codex, copilot, pi, cursor`.
    pub fn supported_names() -> String {
        Tool::ALL.map(|t| t.name()).join(", ")
    }

    pub fn parse(s: &str) -> Option<Tool> {
        match s.trim().to_ascii_lowercase().as_str() {
            "claude" => Some(Tool::Claude),
            "codex" | "agents" => Some(Tool::Codex),
            "copilot" => Some(Tool::Copilot),
            "pi" => Some(Tool::Pi),
            "cursor" => Some(Tool::Cursor),
            _ => None,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Codex => "codex",
            Tool::Copilot => "copilot",
            Tool::Pi => "pi",
            Tool::Cursor => "cursor",
        }
    }
    /// Directory (relative to project root) that holds generated skill files.
    pub fn skills_dir(&self) -> &'static str {
        match self {
            Tool::Claude => ".claude/skills",
            Tool::Codex => ".agents/skills",
            Tool::Copilot => ".github/skills",
            Tool::Pi => ".pi/skills",
            Tool::Cursor => ".cursor/skills",
        }
    }
    /// Where the tool keeps plan-mode files ({{PLAN_DIR}}); empty when the tool has none.
    fn plan_dir(&self) -> &'static str {
        match self {
            Tool::Claude => "~/.claude/plans/",
            Tool::Codex | Tool::Copilot | Tool::Pi | Tool::Cursor => "",
        }
    }
    /// The prefix that `/speclink:` becomes for this tool.
    fn slash_replacement(&self) -> &'static str {
        match self {
            Tool::Claude | Tool::Copilot | Tool::Cursor => "/speclink-",
            Tool::Codex => "$speclink-",
            Tool::Pi => "/skill:speclink-",
        }
    }
}

/// A registered skill.
pub struct Skill {
    pub name: &'static str,
    pub description: &'static str,
    /// Read-only fork skill (context: fork + agent: Explore) — Claude frontmatter only.
    pub fork: bool,
    /// Whether to add `disallowedTools: [Edit, Write]` — Claude frontmatter only.
    pub disallow_edit: bool,
    /// Generated for Claude only. Every other target (codex, copilot, pi, cursor and
    /// custom descriptors) gets the rest of the registry.
    pub claude_only: bool,
    /// Generated only when the workflow config's `worktree` policy is on. The registry
    /// itself stays complete regardless — the gate applies to the GENERATION set, so
    /// `skill_body`, the SDK's render API and the golden locks keep seeing every skill.
    pub worktree_gated: bool,
    pub body: &'static str,
}

// Embedded bodies.
const B_ANALYZE: &str = include_str!("../../assets/skills/analyze.md");
const B_APPLY: &str = include_str!("../../assets/skills/apply.md");
/// Composed at COMPILE TIME so the body stays a `&'static str` and the apply
/// flow keeps a single source: the worktree preamble, the whole apply body
/// (same asset the plain apply skill embeds), then the worktree wrap-up.
const B_APPLY_WITH_WORKTREE: &str = concat!(
    include_str!("../../assets/skills/apply-worktree-pre.md"),
    include_str!("../../assets/skills/apply.md"),
    include_str!("../../assets/skills/apply-worktree-post.md"),
);
const B_WORKTREE_MERGE: &str = include_str!("../../assets/skills/worktree-merge.md");
const B_ARCHIVE: &str = include_str!("../../assets/skills/archive.md");
const B_AUDIT: &str = include_str!("../../assets/skills/audit.md");
const B_COMMIT: &str = include_str!("../../assets/skills/commit.md");
const B_CONFIG: &str = include_str!("../../assets/skills/config.md");
const B_DISCUSS: &str = include_str!("../../assets/skills/discuss.md");
const B_DRIFT: &str = include_str!("../../assets/skills/drift.md");
const B_IMPROVE: &str = include_str!("../../assets/skills/improve.md");
const B_INGEST: &str = include_str!("../../assets/skills/ingest.md");
const B_LOOKUP: &str = include_str!("../../assets/skills/lookup.md");
const B_MANUAL: &str = include_str!("../../assets/skills/manual.md");
const B_BASELINE: &str = include_str!("../../assets/skills/baseline.md");
const B_PROPOSE: &str = include_str!("../../assets/skills/propose.md");
const B_QUALITY: &str = include_str!("../../assets/skills/quality.md");
/// The two quality stations share their checking rules (brief discipline,
/// verification gate) from one source, placed between each station's intro
/// and its steps.
const B_REVIEW: &str = concat!(
    include_str!("../../assets/skills/review-intro.md"),
    include_str!("../../assets/skills/station-shared.md"),
    include_str!("../../assets/skills/review.md"),
);
const B_TRACE: &str = include_str!("../../assets/skills/trace.md");
const B_VERIFY: &str = concat!(
    include_str!("../../assets/skills/verify-intro.md"),
    include_str!("../../assets/skills/station-shared.md"),
    include_str!("../../assets/skills/verify.md"),
);
const B_SYNC: &str = include_str!("../../assets/skills/sync.md");
const B_CLARIFY: &str = include_str!("../../assets/skills/clarify.md");
const B_TDD: &str = include_str!("../../assets/skills/tdd.md");

/// The review skill's smell baseline names, in template order — the single
/// source presentation surfaces (the desktop review-rules page) list, so no
/// second copy can drift. A unit test pins it to the review skill template.
pub const REVIEW_BASELINE_SMELLS: [&str; 12] = [
    "Mysterious Name",
    "Duplicated Code",
    "Feature Envy",
    "Data Clumps",
    "Primitive Obsession",
    "Repeated Switches",
    "Shotgun Surgery",
    "Divergent Change",
    "Speculative Generality",
    "Message Chains",
    "Middle Man",
    "Refused Bequest",
];

/// The skills that generate SKILL.md files.
pub fn registry() -> Vec<Skill> {
    vec![
        Skill { name: "analyze", description: "Use when a change's artifacts should be cross-checked before implementing — coverage, consistency, ambiguity and gaps across proposal, design, specs and tasks; reports findings without editing anything.", fork: true, disallow_edit: true, claude_only: true, worktree_gated: false, body: B_ANALYZE },
        Skill { name: "apply", description: "Use when a change's tasks are ready to implement, or when resuming one left half-done — works through the task list, marking each checkbox as it lands.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_APPLY },
        // Same permissions as `apply` — it IS apply, wrapped in worktree setup
        // and hand-off; the extra steps are git commands, not a narrower role.
        Skill { name: "apply-with-worktree", description: "Use when several independent changes are being implemented at once — runs apply inside an isolated git worktree per change so parallel work never collides.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: true, body: B_APPLY_WITH_WORKTREE },
        Skill { name: "archive", description: "Use when a change is finished and its quality stations are settled — folds the deltas into the specs and moves the change into the archive.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_ARCHIVE },
        // Not a fork skill: the rewritten standalone mode fans out three
        // parallel audit agents, which the fork's Explore agent cannot spawn.
        Skill { name: "audit", description: "Use when changed code needs a security pass — hunts dangerous defaults, type confusion and silent failures, and reports the sharp edges it finds.", fork: false, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_AUDIT },
        Skill { name: "baseline", description: "Use when adopting Speclink on a codebase that already has behavior but no specs — establishes the baseline by generating the initial specs from what the code does today.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_BASELINE },
        Skill { name: "commit", description: "Use when only the files belonging to one specific change should be committed — selects that change's files and writes the commit.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_COMMIT },
        // Writes only through `speclink workflow-config` (never a direct file
        // edit), so Edit/Write stay disallowed; not a fork skill because the
        // policy fields must be asked for interactively.
        Skill { name: "config", description: "Use when the workflow config's project context or per-artifact rules need composing or refreshing from the codebase — lands them through an approved diff.", fork: false, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_CONFIG },
        Skill { name: "discuss", description: "Use when requirements are fuzzy, contested, or worth debating before any change exists — records the exchange as a discussion document that can later be promoted into a change.", fork: false, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_DISCUSS },
        Skill { name: "drift", description: "Use when picking a change back up after it sat idle, before touching its tasks — reports how far the codebase has moved from the delta's assumptions.", fork: true, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_DRIFT },
        // discuss 的鏡像入口（模型帶 candidates），權限比照 discuss：記錄一律
        // 經 CLI 寫入，技能本身不得實作程式碼，故 Edit/Write 禁用；要互動挑
        // candidate 並逐輪 grill，不是 fork。
        Skill { name: "improve", description: "Use when improvements are asked for without naming a topic — user-initiated only, never on the model's own initiative; scans the codebase and records the candidates as a discussion.", fork: false, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_IMPROVE },
        Skill { name: "ingest", description: "Use when requirements change mid-work, including after a separate planning session — folds the new context into an existing change's artifacts so apply can resume.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_INGEST },
        // 唯讀問答（比照 trace 的 fork 形狀）：只走讀取動詞回答規格現況，
        // 永不改檔，Edit/Write 禁用；不問使用者，所以不需要 fork_context。
        Skill { name: "lookup", description: "Use when someone asks what the specs say about a topic, or whether a change in flight is about to change it — answers in the conversation from the canonical specs, the active changes and the discussions, with a source on every statement.", fork: true, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_LOOKUP },
        // Tool skill with two modes (spec manual-skill): generation writes the
        // manual pages under the spec dir, so Edit/Write stay allowed; tour mode
        // asks the user one role question interactively, so not a fork.
        Skill { name: "manual", description: "Use when a human-readable operating manual is needed, or when someone wants to be walked through how to operate the system — generates a wiki-style Markdown manual under {{SPEC_DIR}}manual/ from the canonical specs, or gives an in-conversation tour with every answer sourced.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_MANUAL },
        Skill { name: "propose", description: "Use when a change needs planning, proposing or designing — creates the change with every required artifact; seed it from a concluded discussion with --from-discussion.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_PROPOSE },
        // Ordering over the two stations, the per-round pause, and the closing options
        // that go on with commit's archive and commit steps：不是 fork——它要在主線依序呼叫兩站技能、停下問使用者，且步驟 4
        // 的修正就在主線改檔，故 Edit 不禁。
        Skill { name: "quality", description: "Use when both quality stations should run over one change, pausing after every round for the user's call: both check without stamping, their findings are reported together and the skill stops — for only one station, call review or verify directly.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_QUALITY },
        // Not a fork skill（design D7 替代案否決 fork）：主線 orchestrator 要
        // fan-out 兩個平行 sub-agent 並互動詢問三選項；修正回主線，故 Edit 不禁。
        Skill { name: "review", description: "Use when an implementation should be checked for craft quality before archiving — parallel standards and correctness axes, recorded to a review ticket.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_REVIEW },
        // 唯讀問答（比照 drift 的 fork 形狀）：走 speclink verbs 與 git 組敘事
        // 答案，永不改檔，Edit/Write 禁用。
        Skill { name: "trace", description: "Use when someone asks how a capability came to be or why it works this way — walks its provenance chain across archived changes, source discussions, evidence and live code.", fork: true, disallow_edit: true, claude_only: false, worktree_gated: false, body: B_TRACE },
        // Not a fork skill any more（design D6）：主線要取得 frozen scope、落
        // structured 工單、互動詢問三選項並在本地依 TDD 修正；檢查段本身仍以
        // 單一唯讀 sub-agent 隔離。codex 變體以純文字詢問，兩工具同步生成。
        Skill { name: "verify", description: "Use when an implementation should be checked against its artifacts before archiving — confirms the specs and tasks are actually satisfied, recorded to a verify ticket.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: false, body: B_VERIFY },
        // Resolves a rebase conflict inside the worktree and calls the quality stations
        // for a merge recheck, whose fixes edit files: Edit/Write stay allowed. Not a
        // fork skill — it asks the user when the two sides contradict each other.
        Skill { name: "worktree-merge", description: "Use when a worktree change is committed and ready to land — merges the branch back into the main branch, then cleans the worktree up.", fork: false, disallow_edit: false, claude_only: false, worktree_gated: true, body: B_WORKTREE_MERGE },
    ]
}

/// Lookup any embedded skill body (including internal ones) by name: the registry
/// is the single table for every rendered skill; only the three internal skills
/// (taken via `speclink instructions --skill`, never rendered — spec skill-routing
/// 「內部技能不參與路由」) live outside it.
pub fn skill_body(name: &str) -> Option<&'static str> {
    if let Some(skill) = registry().into_iter().find(|s| s.name == name) {
        return Some(skill.body);
    }
    Some(match name {
        "sync" => B_SYNC,
        "clarify" => B_CLARIFY,
        "tdd" => B_TDD,
        _ => return None,
    })
}

/// The lead sentence every "Next steps" hand-off section opens with (spec
/// skill-routing「出口交棒由技能結尾承載」的 guidance-only 條款). Injected at
/// render time via `{{NEXT_STEPS_LEAD}}` so the eleven-plus assets that carry a
/// hand-off section cannot drift apart one wording tweak at a time.
const NEXT_STEPS_LEAD: &str = "Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next.";

/// The wording that the closing summaries of propose and ingest share, injected via
/// `{{SUMMARY_NOT_DOING}}`, `{{SUMMARY_OPEN_QUESTIONS}}` and `{{SUMMARY_EITHER_WORDING}}`
/// so the two sources cannot drift apart.
const SUMMARY_NOT_DOING: &str = "**Not doing**: the scope the change rules out, from the design's Non-Goals — the proposal's when there is no design. None listed → say that no exclusions are listed.";
const SUMMARY_OPEN_QUESTIONS: &str = "**Open questions**: how many the design's Open Questions holds, each listed when there are three or fewer. None → say that there are no open questions.";
const SUMMARY_EITHER_WORDING: &str = "Report all four with either wording; only how you say them changes.";

/// The commit-message rule that commit and apply-with-worktree share, injected via
/// `{{COMMIT_SUBJECT}}` and `{{COMMIT_BODY}}` so the sources cannot drift apart; propose
/// takes the subject rule for the commit of its documents. One line each: the rule stands
/// inside a numbered step, where a second line would lose its indentation and leave the step.
const COMMIT_SUBJECT: &str = "check the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`). They state a commit convention → write the subject in its format and its language, from the summary: the first sentence of the proposal's Why section (Problem or Summary when Why is absent). They state none, or nothing that says how a subject looks (for example, only \"write clear messages\") → `speclink(<change-name>): <summary>`. Do not infer a convention from past commits: they can mix formats.";
const COMMIT_BODY: &str = "the body that the convention asks for, if any, then these fixed lines, whatever the subject looks like, so a later search for the change finds the commit: `Change: <change-name>` and `Tasks: <completed>/<total> complete`. Task progress is the change's `completedTasks` and `totalTasks` in `speclink list --json`.";

/// The write-back section every skill that changes an existing artifact shares: how
/// the artifact is read whole and written back whole. Injected via
/// `{{ARTIFACT_WRITE_BACK}}` on a line of its own, so the copies cannot drift apart.
const ARTIFACT_WRITE_BACK: &str = include_str!("../../assets/skills/artifact-write-back.md");

/// The step of propose that writes every cut of a conclusion in one run. A source of its
/// own keeps `propose.md` under the line limit; injected via `{{PROPOSE_CUTS}}` on a line
/// of its own, between the step that creates a change and the step that writes a proposal.
const PROPOSE_CUTS: &str = include_str!("../../assets/skills/propose-cuts.md");

/// The end of propose's last step: one question whether to commit the documents of the run.
/// A source of its own for the same reason; injected via `{{PROPOSE_COMMIT}}` on a line of
/// its own. It carries `{{COMMIT_SUBJECT}}`, so it goes in before that one is replaced.
const PROPOSE_COMMIT: &str = include_str!("../../assets/skills/propose-commit.md");

/// How a conclusion marks a cut that cannot be written yet. discuss and improve both write
/// conclusions that propose spins out; injected via `{{CUT_WAITS}}` on a line of its own,
/// so the two copies cannot drift apart.
const CUT_WAITS: &str = include_str!("../../assets/skills/cut-waits.md");

/// The conversation-language paragraph every rendered product skill opens with
/// (spec skill-authoring「技能共用的對話語言段落」). Inserted by the renderer rather
/// than embedded in each body, so `instructions --skill` keeps printing the raw body.
const CONVERSATION_LANGUAGE: &str = include_str!("../../assets/skills/conversation-language.md");

/// Where a project's spec folder is, seen from the checkout a generated skill runs in
/// (spec workspace-tools「技能依規格是否在 checkout 渲染」). It is the one thing a skill
/// source can branch on, and it decides which of the source's conditional blocks stay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecLocation {
    /// In this checkout — a local project. Git steps on spec files and spec paths apply.
    InCheckout,
    /// Not in this checkout — a remote project keeps its specs on the Server, and a host
    /// that embeds the engine has no local spec files.
    Elsewhere,
}

impl SpecLocation {
    /// Both locations, the local one first.
    pub const BOTH: [SpecLocation; 2] = [SpecLocation::InCheckout, SpecLocation::Elsewhere];
}

/// The name of that one condition in a skill source (spec skill-authoring「原稿的條件區塊」).
const BLOCK_CONDITION: &str = "SPEC_IN_CHECKOUT";

/// A malformed conditional block in a skill source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockError {
    /// The source the marker is in: a file under assets/skills, or a skill name (whose
    /// lines then count through its composed body).
    pub source: String,
    /// 1-based line of the marker at fault.
    pub line: usize,
    pub problem: String,
}

impl std::fmt::Display for BlockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.source, self.line, self.problem)
    }
}

impl std::error::Error for BlockError {}

/// Resolve the conditional blocks of a skill source: the lines between
/// `{{#SPEC_IN_CHECKOUT}}` and `{{/SPEC_IN_CHECKOUT}}` stay only when the spec folder is
/// in the checkout, those between `{{^SPEC_IN_CHECKOUT}}` and `{{/SPEC_IN_CHECKOUT}}` only
/// when it is not. A marker stands alone on its line (indentation allowed) and never
/// reaches the output; every other line keeps its own line ending.
///
/// Errors — each names `source` and the marker's line: a block that is never closed, a
/// block opened inside another, a closing marker with no open block, a condition other
/// than `SPEC_IN_CHECKOUT`, and a marker that shares its line with other text.
pub fn resolve_blocks(source: &str, text: &str, location: SpecLocation) -> Result<String, BlockError> {
    let fail = |line: usize, problem: String| BlockError { source: source.to_string(), line, problem };
    let mut out = String::with_capacity(text.len());
    // The open block: the line of its opening marker, and whether its lines stay.
    let mut open: Option<(usize, bool)> = None;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        let line = index + 1;
        if !["{{#", "{{^", "{{/"].iter().any(|marker| raw.contains(marker)) {
            if open.is_none_or(|(_, keep)| keep) {
                out.push_str(raw);
            }
            continue;
        }
        let marker = raw
            .trim()
            .strip_prefix("{{")
            .and_then(|rest| rest.strip_suffix("}}"))
            .filter(|inner| !inner.contains(['{', '}']))
            .ok_or_else(|| fail(line, "a block marker must be alone on its line".to_string()))?;
        let (sigil, condition) = marker.split_at(1);
        if condition != BLOCK_CONDITION {
            return Err(fail(
                line,
                format!("unknown block condition `{condition}` — the only one is `{BLOCK_CONDITION}`"),
            ));
        }
        open = match (sigil, open) {
            ("/", Some(_)) => None,
            ("/", None) => return Err(fail(line, "closing marker with no open block".to_string())),
            (_, Some((opened, _))) => {
                return Err(fail(
                    line,
                    format!("blocks cannot be nested — the block opened on line {opened} is still open"),
                ))
            }
            ("#", None) => Some((line, location == SpecLocation::InCheckout)),
            (_, None) => Some((line, location == SpecLocation::Elsewhere)),
        };
    }
    match open {
        Some((opened, _)) => Err(fail(opened, "this block is never closed".to_string())),
        None => Ok(out),
    }
}

/// [`resolve_blocks`] for an embedded source. A malformed block there is a defect in the
/// build, not a runtime condition — the unit tests render every skill in both cases — so
/// the render stops loudly instead of writing half a skill.
fn embedded_blocks(source: &str, text: &str, location: SpecLocation) -> String {
    resolve_blocks(source, text, location)
        .unwrap_or_else(|err| panic!("malformed conditional block in an embedded skill source — {err}"))
}

/// `body` with a shared fragment standing where `placeholder` is. The fragment's own
/// conditional blocks are resolved first, under its file name, so an error points at
/// the fragment and not at the skill that inserts it.
fn with_fragment(body: &str, placeholder: &str, file: &str, fragment: &str, location: SpecLocation) -> String {
    body.replace(placeholder, embedded_blocks(file, fragment, location).trim_end())
}

/// The placeholder values one render target substitutes into a skill body. The target
/// decides the wording: built-ins keep their slash prefix and plan directory; descriptors
/// drop plan mode and name another skill by its skill name (`speclink-apply`), which a
/// verb (`speclink archive`) can never be mistaken for. `location` is the project's
/// side: it decides which conditional blocks stay.
struct Substitutions<'a> {
    spec_dir_slash: String,
    location: SpecLocation,
    plan_dir: &'a str,
    tool_name: &'a str,
    slash_replacement: &'a str,
    /// Descriptors have no plan directory, so lines that mention plan mode are dropped.
    drop_plan_mode_lines: bool,
}

impl Substitutions<'_> {
    /// Render `body`. Conditional blocks go first, before any placeholder; `source` is
    /// the name a block error reports.
    fn apply(&self, source: &str, body: &str) -> String {
        let body = embedded_blocks(source, body, self.location);
        let body = if self.drop_plan_mode_lines {
            body.lines()
                .filter(|l| !l.to_ascii_lowercase().contains("plan mode"))
                .collect::<Vec<&str>>()
                .join("\n")
        } else {
            body
        };
        let body = with_fragment(
            &body,
            "{{ARTIFACT_WRITE_BACK}}",
            "artifact-write-back.md",
            ARTIFACT_WRITE_BACK,
            self.location,
        );
        let body = with_fragment(&body, "{{PROPOSE_CUTS}}", "propose-cuts.md", PROPOSE_CUTS, self.location);
        let body = with_fragment(&body, "{{PROPOSE_COMMIT}}", "propose-commit.md", PROPOSE_COMMIT, self.location);
        with_fragment(&body, "{{CUT_WAITS}}", "cut-waits.md", CUT_WAITS, self.location)
            .replace("{{SPEC_DIR}}", &self.spec_dir_slash)
            .replace("{{PLAN_DIR}}", self.plan_dir)
            .replace("{{TOOL}}", self.tool_name)
            .replace("{{NEXT_STEPS_LEAD}}", NEXT_STEPS_LEAD)
            .replace("{{SUMMARY_NOT_DOING}}", SUMMARY_NOT_DOING)
            .replace("{{SUMMARY_OPEN_QUESTIONS}}", SUMMARY_OPEN_QUESTIONS)
            .replace("{{SUMMARY_EITHER_WORDING}}", SUMMARY_EITHER_WORDING)
            .replace("{{COMMIT_SUBJECT}}", COMMIT_SUBJECT)
            .replace("{{COMMIT_BODY}}", COMMIT_BODY)
            .replace("/speclink:", self.slash_replacement)
    }
}

/// `spec_dir` with exactly one trailing slash — the `{{SPEC_DIR}}` rendering.
fn spec_dir_slash(spec_dir: &str) -> String {
    if spec_dir.ends_with('/') {
        spec_dir.to_string()
    } else {
        format!("{spec_dir}/")
    }
}

/// A skill's description with `{{SPEC_DIR}}` rendered — the only substitution a
/// description gets: it is one frozen line.
pub fn description_for(skill: &Skill, spec_dir: &str) -> String {
    skill.description.replace("{{SPEC_DIR}}", &spec_dir_slash(spec_dir))
}

fn substitutions<'a>(target: RenderTarget<'a>, spec_dir: &str, location: SpecLocation) -> Substitutions<'a> {
    let spec_dir_slash = spec_dir_slash(spec_dir);
    match target {
        RenderTarget::Builtin(tool) => Substitutions {
            spec_dir_slash,
            location,
            plan_dir: tool.plan_dir(),
            tool_name: tool.name(),
            slash_replacement: tool.slash_replacement(),
            drop_plan_mode_lines: false,
        },
        RenderTarget::Custom(custom) => Substitutions {
            spec_dir_slash,
            location,
            plan_dir: "",
            tool_name: &custom.name,
            slash_replacement: "speclink-",
            drop_plan_mode_lines: true,
        },
    }
}

/// The `description` in the frontmatter of a SKILL.md; `None` when there is none, or it
/// is not text.
pub fn description_in(skill_file: &str) -> Option<String> {
    let line = crate::keylines::KeyLines::frontmatter(skill_file)?.yaml_extent("description")?;
    let entry: serde_yaml::Value = serde_yaml::from_str(&line).ok()?;
    entry.get("description")?.as_str().filter(|text| !text.trim().is_empty()).map(str::to_string)
}

/// Render a skill body alone — no frontmatter, no preamble — for one target: conditional
/// blocks resolved for `location`, then the placeholders substituted.
pub fn substitute(body: &str, target: RenderTarget, spec_dir: &str, location: SpecLocation) -> String {
    substitutions(target, spec_dir, location).apply("skill body", body)
}

/// The rule a fork skill with a step that asks the user carries: a fork has no tool to ask
/// with and ends with its report, so the choice goes to the main thread.
const FORK_DECISION: &str = "When any other step below asks the user to choose, do not ask \
and do not wait for a reply: a fork has no tool to ask the user with, and it ends with its \
report. This replaces the step's question, its plain-text fallback included. End the report \
with a `**Decision for the user**` section instead: list the step's options, the recommended \
one first, each with its full command when the step gives one; for a yes-or-no question, list \
what each answer leads to. Say in the section that the main thread asks the user and that no \
option runs before the user chooses. Keep the section's label as it is written here; the rest \
of the section is in the report language. No step asks the user to choose → leave the section out.";

/// What analyze's question leads to: its body asks yes or no and names no command.
const ANALYZE_OPTIONS: &str = " For the question whether to fix the findings before \
implementing, the options are: fix the findings first → `/speclink-ingest <change-name>` \
(recommended); implement without fixing them → `/speclink-apply <change-name>`.";

/// Claude-only fork preamble: fork auto-select rules that take
/// precedence over the shared skill body.
fn fork_context(skill_name: &str) -> Option<String> {
    let rule = match skill_name {
        "analyze" | "drift" => {
            let options = if skill_name == "analyze" { ANALYZE_OPTIONS } else { "" };
            format!(
                "When no change name is provided, run `speclink list --json`. Auto-select only \
when there is exactly one active change. If there are zero active changes or more than one \
active change, return the candidate list or empty-state message and ask the main thread to \
rerun `/speclink-{skill_name} <change-name>`. Do NOT ask an interactive selection question \
inside the fork.\n\n{FORK_DECISION}{options}"
            )
        }
        "verify" => "When no change name is provided, run `speclink list --json` and \
consider only active changes with implementation tasks. Auto-select only when exactly one \
matching active change exists. If there are zero matching active changes or more than one \
matching active change, return the candidate list or empty-state message and ask the main \
thread to rerun `/speclink-verify <change-name>`. Do NOT ask an interactive selection \
question inside the fork."
            .to_string(),
        _ => return None,
    };
    Some(format!(
        "## Claude fork context\n\nThis generated Claude Code skill runs with `context: fork`. \
The rules in this section take precedence over the shared `{skill_name}` body below.\n\n{rule}\n\n---\n\n"
    ))
}

/// The invocation preamble that tells a custom harness how `speclink <verb>` references in
/// the body are meant to be executed — and that `speclink-<name>` is not one of them: the
/// body names another skill that way, and a skill sent as a verb either fails or, where a
/// verb has the same name (archive, review, verify), runs the verb.
fn invocation_note(invocation: Invocation) -> &'static str {
    match invocation {
        Invocation::Cli => {
            "## Invocation\n\nThis harness executes speclink verbs as shell commands: \
run `speclink <verb> [arguments]`. A name written `speclink-<name>` is another skill, not a \
verb: load that skill and follow it — do not run it as a command.\n\n---\n\n"
        }
        Invocation::ToolCall => {
            "## Invocation\n\nThis harness executes speclink verbs by calling the speclink \
tool with an argv array (e.g. [\"list\", \"--json\"]). Wherever this document says \
`speclink <verb> [arguments]`, it means calling the speclink tool with those arguments \
as argv. A name written `speclink-<name>` is another skill, not a verb: load that skill and \
follow it — do not send it to the speclink tool as arguments.\n\n---\n\n"
        }
    }
}

/// What a harness can do with the code. A harness with git but no checkout cannot be
/// written down: git history comes with a checkout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CodeAccess {
    /// A checkout of the code and its git history.
    #[default]
    WithGit,
    /// A copy of the code to read and search, with no git history and no way to run git.
    WithoutGit,
    /// No checkout of the code and no git history.
    NoCheckout,
}

/// What the harness a skill is rendered for lacks. The default lacks nothing: every
/// skill, and a checkout of the code with its git history — the files the CLI generates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HarnessLimits {
    /// The skills the harness provides, by registry name (`propose`); `None` is every
    /// skill. [`render_skill_file_with_limits`] refuses a list it cannot write down.
    pub skills: Option<Vec<String>>,
    /// What the harness can do with the code.
    pub code_access: CodeAccess,
}

/// A skill list [`render_skill_file_with_limits`] can write down for `rendered`: not empty,
/// every name a registry skill, and the rendered skill among them. The error says which
/// rule the list breaks.
fn check_skill_list(skills: &[String], rendered: &str) -> Result<(), String> {
    if skills.is_empty() {
        return Err("skills must not be empty: list the skills the harness provides".to_string());
    }
    let registry = registry();
    if let Some(unknown) = skills.iter().find(|name| !registry.iter().any(|s| s.name == name.as_str())) {
        return Err(format!(
            "skills: '{unknown}' is not a skill name: use a name of the skill registry, without the speclink- prefix (for example 'propose')"
        ));
    }
    if !skills.iter().any(|name| name == rendered) {
        return Err(format!("skills must include '{rendered}', the skill being rendered"));
    }
    Ok(())
}

/// The `## Harness limits` preamble: one item per limit, the skills first; `None` when
/// `limits` lacks nothing. `skill_prefix` is what this target writes before a skill's name.
fn harness_limits_note(limits: &HarnessLimits, skill_prefix: &str) -> Option<String> {
    let mut items = Vec::new();
    if let Some(names) = &limits.skills {
        let list = registry()
            .into_iter()
            .filter(|s| names.iter().any(|n| n == s.name))
            .map(|s| format!("`{skill_prefix}{}`", s.name))
            .collect::<Vec<_>>()
            .join(", ");
        items.push(format!(
            "- This harness provides only these skills: {list}. A skill that is not in this list \
is not available here: do not load it, and do not tell the user to run it. When a step of this \
document points to such a skill, tell the user that an engineer does that step in a checkout of the code."
        ));
    }
    match limits.code_access {
        CodeAccess::WithGit => {}
        CodeAccess::WithoutGit => items.push(
            "- This harness has a copy of the code that you can read and search, but it has no git \
history and cannot run git. Skip every step of this document that runs a git command. When a step \
names another way to get the same fact, use that way. In your answer, say which steps you skipped \
for this reason."
                .to_string(),
        ),
        CodeAccess::NoCheckout => items.push(
            "- This harness has no checkout of the code and no git history. Skip every step of \
this document that reads code files, searches the code, or runs a git command. Check facts only \
with speclink verbs. In your answer, say which steps you skipped for this reason."
                .to_string(),
        ),
    }
    (!items.is_empty()).then(|| format!("## Harness limits\n\n{}\n\n---\n\n", items.join("\n")))
}

/// Render a complete SKILL.md (frontmatter + preamble + conversation-language paragraph +
/// substituted body) for one target.
/// The fork/agent and disallowedTools lines are Claude-only; descriptors get the neutral
/// frontmatter plus an invocation preamble (frozen output shape).
///
/// `location` says where the spec folder is, seen from the checkout the skill file is
/// for: it decides which of the source's conditional blocks stay.
pub fn render_skill_file_for(
    target: RenderTarget,
    skill: &Skill,
    spec_dir: &str,
    location: SpecLocation,
) -> String {
    render_skill_file_with_limits(target, skill, spec_dir, location, &HarnessLimits::default())
        .expect("the default limits have no skill list to refuse")
}

/// [`render_skill_file_for`] with a `## Harness limits` preamble when `limits` lacks
/// something: after the frontmatter and the fork or invocation preamble, before the
/// conversation-language paragraph. The rest of the file does not change. A skill list
/// that is empty, has a name the registry does not have, or leaves `skill` out is an
/// error, and nothing is rendered.
pub fn render_skill_file_with_limits(
    target: RenderTarget,
    skill: &Skill,
    spec_dir: &str,
    location: SpecLocation,
    limits: &HarnessLimits,
) -> Result<String, String> {
    if let Some(list) = &limits.skills {
        check_skill_list(list, skill.name)?;
    }
    let claude = matches!(target, RenderTarget::Builtin(Tool::Claude));
    let subs = substitutions(target, spec_dir, location);
    let mut fm = String::from("---\n");
    fm.push_str(&format!("name: speclink-{}\n", skill.name));
    // A YAML double-quoted scalar: a spec_dir may bring a backslash or a quote.
    let description = description_for(skill, spec_dir).replace('\\', "\\\\").replace('"', "\\\"");
    fm.push_str(&format!("description: \"{description}\"\n"));
    if claude {
        if skill.fork {
            fm.push_str("context: fork\n");
            fm.push_str("agent: Explore\n");
        }
        if skill.disallow_edit {
            fm.push_str("disallowedTools: [Edit, Write]\n");
        }
    }
    fm.push_str("license: MIT\n");
    fm.push_str("compatibility: Requires speclink CLI.\n");
    fm.push_str("metadata:\n");
    fm.push_str("  author: speclink\n");
    fm.push_str(&format!("  version: \"{ASSET_VERSION}\"\n"));
    fm.push_str("  generatedBy: \"Speclink\"\n");
    fm.push_str("---\n\n");
    match target {
        RenderTarget::Builtin(_) => {
            if claude && skill.fork {
                if let Some(preamble) = fork_context(skill.name) {
                    fm.push_str(&preamble);
                }
            }
        }
        RenderTarget::Custom(custom) => fm.push_str(invocation_note(custom.invocation)),
    }
    if let Some(note) = harness_limits_note(limits, subs.slash_replacement) {
        fm.push_str(&note);
    }
    fm.push_str(subs.apply("conversation-language.md", CONVERSATION_LANGUAGE).trim_end());
    fm.push_str("\n\n");
    fm.push_str(&subs.apply(skill.name, skill.body));
    // Exactly one trailing newline (frozen output shape), regardless of asset file endings.
    while fm.ends_with("\n\n") {
        fm.pop();
    }
    if !fm.ends_with('\n') {
        fm.push('\n');
    }
    Ok(fm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spec_dir_with_quotes_or_backslashes_keeps_the_description_valid_yaml() {
        let manual = registry().into_iter().find(|s| s.name == "manual").unwrap();
        let rendered = render_skill_file_for(RenderTarget::Builtin(Tool::Claude), &manual, r#"docs\"specs"#, SpecLocation::InCheckout);
        let front = rendered.split("---\n").nth(1).expect("frontmatter");
        let yaml: serde_yaml::Value = serde_yaml::from_str(front).expect("frontmatter parses");
        let description = yaml["description"].as_str().unwrap();
        assert!(description.contains(r#"docs\"specs/manual/"#), "{description}");
    }

    #[test]
    fn the_description_is_read_from_the_frontmatter_only() {
        for (file, description) in [
            ("---\nname: a\ndescription: \"Use \\\"a\\\": now\"\n---\n\nbody\n", Some("Use \"a\": now")),
            ("--- \r\ndescription: Use a\r\nname: a\r\n---\r\nbody\r\n", Some("Use a")),
            ("---\ndescription: >-\n  Use a\n  now\nname: a\n---\n", Some("Use a now")),
            ("---\nname: a\n---\ndescription: in the body\n", None),
            ("---\ndescription: [1]\n---\n", None),
            ("---\ndescription: \" \"\n---\n", None),
            ("description: no frontmatter\n", None),
        ] {
            assert_eq!(description_in(file).as_deref(), description, "{file:?}");
        }
    }

    use crate::config::Invocation;
    use crate::init::ASSET_VERSION;

    fn version_line(rendered: &str) -> &str {
        rendered
            .lines()
            .find(|l| l.trim_start().starts_with("version:"))
            .unwrap_or_else(|| panic!("no version line in frontmatter:\n{rendered}"))
    }

    fn custom_target() -> CustomTool {
        CustomTool {
            name: "my-harness".to_string(),
            skills_dir: ".my-harness/skills".to_string(),
            instructions_file: None,
            invocation: Invocation::Cli,
        }
    }

    /// Spec requirement: 產物層版本戳同源 — the skill frontmatter version is the
    /// ASSET_VERSION string, never a hardcoded "1.0", across all three render targets.
    #[test]
    fn skill_frontmatter_version_is_asset_version() {
        let expected = format!("  version: \"{ASSET_VERSION}\"");
        let custom = custom_target();
        for skill in registry() {
            for rendered in [
                render_skill_file_for(RenderTarget::Builtin(Tool::Claude), &skill, "openspec", SpecLocation::InCheckout),
                render_skill_file_for(RenderTarget::Builtin(Tool::Codex), &skill, "openspec", SpecLocation::InCheckout),
                render_skill_file_for(RenderTarget::Custom(&custom), &skill, "openspec", SpecLocation::InCheckout),
            ] {
                assert_eq!(
                    version_line(&rendered),
                    expected,
                    "skill '{}' frontmatter version must equal ASSET_VERSION",
                    skill.name
                );
            }
        }
    }

    #[test]
    fn skill_frontmatter_has_no_hardcoded_version() {
        let custom = custom_target();
        for skill in registry() {
            for rendered in [
                render_skill_file_for(RenderTarget::Builtin(Tool::Claude), &skill, "openspec", SpecLocation::InCheckout),
                render_skill_file_for(RenderTarget::Builtin(Tool::Codex), &skill, "openspec", SpecLocation::InCheckout),
                render_skill_file_for(RenderTarget::Custom(&custom), &skill, "openspec", SpecLocation::InCheckout),
            ] {
                assert!(
                    !rendered.contains("  version: \"1.0\""),
                    "skill '{}' still carries the hardcoded \"1.0\" version stamp",
                    skill.name
                );
            }
        }
    }

    /// spec skill-authoring「技能原稿的跨模型寫法規範」Example「同一個引用在六種渲染
    /// 目標」的內建五列：原稿的 `/speclink:<名稱>` 依工具換成各自的叫用寫法。
    #[test]
    fn a_skill_reference_renders_per_builtin_tool() {
        let rendered = Tool::ALL.map(|tool| substitute("/speclink:ingest", RenderTarget::Builtin(tool), "speclink", SpecLocation::InCheckout));
        assert_eq!(
            rendered,
            [
                "/speclink-ingest",
                "$speclink-ingest",
                "/speclink-ingest",
                "/skill:speclink-ingest",
                "/speclink-ingest",
            ]
        );
    }

    /// `skill_body` 是 registry 的查表加三個內部技能（tdd、clarify、sync）：每個對外
    /// 技能都解析到 registry 同一份 body，內部技能可取、未知名稱回 None。
    #[test]
    fn skill_body_resolves_every_registered_skill_and_the_internal_ones() {
        for skill in registry() {
            assert_eq!(
                skill_body(skill.name),
                Some(skill.body),
                "skill '{}' must resolve to its registry body",
                skill.name
            );
        }
        for internal in ["tdd", "clarify", "sync"] {
            assert!(skill_body(internal).is_some(), "internal skill '{internal}' must resolve");
        }
        assert_eq!(skill_body("no-such-skill"), None);
    }

    /// spec manual-skill「技能檔的渲染」＋ skill-routing「入口路由由技能描述承載」：
    /// manual 是工具技能——三目標皆渲染、可寫檔（生成模式要寫 manual 頁）、不 fork、
    /// 不受 worktree 政策閘門；description 以觸發情境句開場。
    #[test]
    fn manual_is_registered_as_a_writable_tool_skill_for_every_target() {
        let reg = registry();
        let manual = reg
            .iter()
            .find(|s| s.name == "manual")
            .expect("registry carries the manual skill");
        assert!(
            !manual.claude_only,
            "manual renders for codex (and thus neutral) targets"
        );
        assert!(!manual.fork, "generation mode writes files — not a fork skill");
        assert!(!manual.disallow_edit, "generation mode writes files — Edit/Write allowed");
        assert!(!manual.worktree_gated, "manual is not part of the worktree flow");
        assert!(
            manual.description.starts_with("Use when "),
            "description opens with the trigger situation: {}",
            manual.description
        );
        assert!(
            manual.description.contains("manual") && manual.description.contains("walk"),
            "description names both entry situations (manual wanted / wants a walk-through): {}",
            manual.description
        );
        assert_eq!(
            skill_body("manual"),
            Some(manual.body),
            "skill_body resolves manual to the same embedded asset"
        );
    }

    /// spec review-skill「Standards 軸的 smell baseline」：引擎提供的 12 個名稱與每個內建工具
    /// 生成的審查技能檔內嵌的 smell 清單（`- **<name>** — … → …` 項目）逐名、逐序一致——
    /// 任一端改名或增刪即失敗。
    #[test]
    fn review_baseline_smells_match_the_generated_review_skill_files() {
        let reg = registry();
        let review = reg.iter().find(|s| s.name == "review").expect("registry carries review");
        for tool in [Tool::Claude, Tool::Codex, Tool::Copilot] {
            let rendered = render_skill_file_for(RenderTarget::Builtin(tool), review, "openspec", SpecLocation::InCheckout);
            let names: Vec<&str> = rendered
                .lines()
                .map(str::trim_start)
                .filter(|l| l.starts_with("- **") && l.contains("** — ") && l.contains(" → "))
                .map(|l| l["- **".len()..].split("**").next().unwrap())
                .collect();
            assert_eq!(names, REVIEW_BASELINE_SMELLS, "generated review skill for {tool:?}");
        }
    }

    /// spec review-skill「首輪工單記錄套用的規則」Scenario 技能檔載明記錄規則：三種工具
    /// 生成的審查技能檔，記錄輪次的步驟在 Patch 與 Scope 之間寫 `**Rules**:` 與
    /// `**Rule**:`，並寫明 validation 輪不寫。
    #[test]
    fn review_skill_records_applied_rules_in_discovery_rounds() {
        let reg = registry();
        let review = reg.iter().find(|s| s.name == "review").expect("registry carries review");
        for tool in [Tool::Claude, Tool::Codex, Tool::Copilot] {
            let rendered = render_skill_file_for(RenderTarget::Builtin(tool), review, "openspec", SpecLocation::InCheckout);
            let step: Vec<&str> = rendered
                .lines()
                .skip_while(|l| !l.contains("**Record the round**"))
                .take_while(|l| !l.contains("**Branch on the blocking set**"))
                .collect();
            let bullet = |needle: &str| {
                step.iter()
                    .position(|l| l.trim_start().starts_with("- ") && l.contains(needle))
                    .unwrap_or_else(|| panic!("{tool:?}: no stdin bullet for {needle}"))
            };
            let (patch, rules, scope) = (bullet("`**Patch**:`"), bullet("`**Rules**:`"), bullet("`**Scope**:`"));
            assert!(patch < rules && rules < scope, "{tool:?}: Rules sits between Patch and Scope");
            assert!(step[rules].contains("`**Rule**:"), "{tool:?}: the Rules bullet names the Rule lines");
            let text = step.join("\n");
            assert!(
                text.contains("A validation round writes no `**Rules**:` or `**Rule**:` line"),
                "{tool:?}: the step says validation rounds skip the record"
            );
        }
    }

    // --- 條件區塊（spec skill-authoring「原稿的條件區塊」） ---

    const BLOCK_SAMPLE: &str = "plain\n{{#SPEC_IN_CHECKOUT}}\nin the checkout\n{{/SPEC_IN_CHECKOUT}}\n{{^SPEC_IN_CHECKOUT}}\non the server\n{{/SPEC_IN_CHECKOUT}}\n";

    /// Scenario「兩種情況各留下自己的區塊」：記號行不輸出。
    #[test]
    fn skills_blocks_keep_only_the_side_that_matches() {
        assert_eq!(resolve_blocks("sample.md", BLOCK_SAMPLE, SpecLocation::InCheckout).unwrap(), "plain\nin the checkout\n");
        assert_eq!(resolve_blocks("sample.md", BLOCK_SAMPLE, SpecLocation::Elsewhere).unwrap(), "plain\non the server\n");
    }

    /// 區塊可以包住清單項目與程式碼區塊：記號行可以縮排。
    #[test]
    fn skills_blocks_may_be_indented_and_wrap_code_fences() {
        let source = "1. Step\n   {{#SPEC_IN_CHECKOUT}}\n   ```bash\n   git add x\n   ```\n   {{/SPEC_IN_CHECKOUT}}\n2. Next\n";
        assert_eq!(
            resolve_blocks("sample.md", source, SpecLocation::InCheckout).unwrap(),
            "1. Step\n   ```bash\n   git add x\n   ```\n2. Next\n"
        );
        assert_eq!(resolve_blocks("sample.md", source, SpecLocation::Elsewhere).unwrap(), "1. Step\n2. Next\n");
    }

    /// Scenario「沒有關閉的區塊」「巢狀的區塊」「不認得的條件名稱」，加上沒有開啟的
    /// 關閉記號與不獨佔一行的記號：每一種都回報錯誤，指出原稿與行號。
    #[test]
    fn skills_blocks_report_every_malformed_marker_with_source_and_line() {
        let cases = [
            ("unclosed", "a\n{{#SPEC_IN_CHECKOUT}}\nb\n", 2, "never closed"),
            (
                "nested",
                "{{#SPEC_IN_CHECKOUT}}\na\n{{^SPEC_IN_CHECKOUT}}\nb\n{{/SPEC_IN_CHECKOUT}}\n{{/SPEC_IN_CHECKOUT}}\n",
                3,
                "nested",
            ),
            ("unknown name", "a\nb\n{{#REMOTE}}\nc\n{{/REMOTE}}\n", 3, "REMOTE"),
            ("close without open", "a\n{{/SPEC_IN_CHECKOUT}}\n", 2, "no open block"),
            ("marker inside a sentence", "Do it {{#SPEC_IN_CHECKOUT}} here\n", 1, "alone on its line"),
        ];
        for (label, source, line, problem) in cases {
            for location in SpecLocation::BOTH {
                let err = resolve_blocks("sample.md", source, location)
                    .expect_err(&format!("{label}: must be an error"));
                assert_eq!((err.source.as_str(), err.line), ("sample.md", line), "{label}: {err}");
                assert!(err.problem.contains(problem), "{label}: {err}");
                assert!(err.to_string().starts_with(&format!("sample.md:{line}: ")), "{label}: {err}");
            }
        }
    }

    /// Scenario「CRLF 的原稿」：兩種行結尾得到相同的結果。
    #[test]
    fn skills_blocks_give_the_same_result_for_lf_and_crlf() {
        let crlf = BLOCK_SAMPLE.replace('\n', "\r\n");
        for location in SpecLocation::BOTH {
            assert_eq!(
                resolve_blocks("sample.md", &crlf, location).unwrap().replace("\r\n", "\n"),
                resolve_blocks("sample.md", BLOCK_SAMPLE, location).unwrap()
            );
        }
    }

    /// 「區塊的處理同樣套用於被插入的共用片段」：片段自己的區塊也只留下相符的那一邊。
    #[test]
    fn skills_blocks_apply_to_an_inserted_fragment() {
        let body = "before\n{{FRAGMENT}}\nafter\n";
        assert_eq!(
            with_fragment(body, "{{FRAGMENT}}", "fragment.md", BLOCK_SAMPLE, SpecLocation::InCheckout),
            "before\nplain\nin the checkout\nafter\n"
        );
        assert_eq!(
            with_fragment(body, "{{FRAGMENT}}", "fragment.md", BLOCK_SAMPLE, SpecLocation::Elsewhere),
            "before\nplain\non the server\nafter\n"
        );
    }

    /// 「渲染結果不殘留 `{{`」：每一支技能、每一種目標、兩種情況都渲染一次——原稿的
    /// 區塊寫壞時，這裡的渲染直接失敗並指出原稿與行號。
    #[test]
    fn skills_render_in_both_cases_without_a_leftover_placeholder() {
        let cli = custom_target();
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        for skill in registry() {
            let builtins = Tool::ALL.into_iter().map(RenderTarget::Builtin);
            for target in builtins.chain([RenderTarget::Custom(&cli), RenderTarget::Custom(&tool_call)]) {
                for location in SpecLocation::BOTH {
                    let rendered = render_skill_file_for(target, &skill, "openspec", location);
                    let leftover = rendered.lines().find(|l| l.contains("{{"));
                    assert_eq!(leftover, None, "skill '{}' ({location:?})", skill.name);
                }
            }
        }
    }

    /// 鎖定基準（重構前後皆須成立）：三種 render target 的輸出外形——恰一個結尾
    /// 換行、frontmatter 版號等於 `ASSET_VERSION`、前言只出現在該出現的 target。
    #[test]
    fn every_render_target_keeps_its_frontmatter_and_preamble_shape() {
        let reg = registry();
        let drift = reg.iter().find(|s| s.name == "drift").expect("registry carries drift");
        let apply = reg.iter().find(|s| s.name == "apply").expect("registry carries apply");
        let cli = custom_target();
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };

        let claude_fork = render_skill_file_for(RenderTarget::Builtin(Tool::Claude), drift, "openspec", SpecLocation::InCheckout);
        let codex = render_skill_file_for(RenderTarget::Builtin(Tool::Codex), apply, "openspec", SpecLocation::InCheckout);
        let custom_cli = render_skill_file_for(RenderTarget::Custom(&cli), apply, "openspec", SpecLocation::InCheckout);
        let custom_tool_call =
            render_skill_file_for(RenderTarget::Custom(&tool_call), apply, "openspec", SpecLocation::InCheckout);

        for (label, rendered) in [
            ("claude/drift", &claude_fork),
            ("codex/apply", &codex),
            ("custom-cli/apply", &custom_cli),
            ("custom-tool-call/apply", &custom_tool_call),
        ] {
            assert!(rendered.ends_with('\n'), "{label} must end with a newline");
            assert!(!rendered.ends_with("\n\n"), "{label} must end with exactly one newline");
            assert_eq!(
                version_line(rendered),
                format!("  version: \"{ASSET_VERSION}\""),
                "{label} frontmatter version must equal ASSET_VERSION"
            );
        }

        assert!(
            claude_fork.contains("## Claude fork context"),
            "the Claude render of a fork skill carries the fork preamble"
        );
        for (label, rendered) in [
            ("codex/apply", &codex),
            ("custom-cli/apply", &custom_cli),
            ("custom-tool-call/apply", &custom_tool_call),
        ] {
            assert!(
                !rendered.contains("## Claude fork context"),
                "{label} must not carry the Claude-only fork preamble"
            );
        }

        for (label, rendered) in [("claude/drift", &claude_fork), ("codex/apply", &codex)] {
            assert!(
                !rendered.contains("## Invocation"),
                "{label} is a built-in render — no invocation preamble"
            );
        }
        for (label, rendered) in
            [("custom-cli/apply", &custom_cli), ("custom-tool-call/apply", &custom_tool_call)]
        {
            assert!(
                rendered.contains("## Invocation"),
                "{label} carries the descriptor invocation preamble"
            );
        }
    }

    /// The render targets the harness-limits tests walk: the five built-in tools and a
    /// descriptor of each invocation.
    fn every_target<'a>(cli: &'a CustomTool, tool_call: &'a CustomTool) -> Vec<RenderTarget<'a>> {
        Tool::ALL.into_iter().map(RenderTarget::Builtin).chain([RenderTarget::Custom(cli), RenderTarget::Custom(tool_call)]).collect()
    }

    fn limits(skills: &[&str], code_access: CodeAccess) -> HarnessLimits {
        let skills = (!skills.is_empty()).then(|| skills.iter().map(|s| s.to_string()).collect());
        HarnessLimits { skills, code_access }
    }

    /// `rendered` cut around its `## Harness limits` section: what comes before it, the
    /// section through its closing `---` and blank line, and what comes after it.
    fn around_limits(rendered: &str) -> (&str, &str, &str) {
        let start = rendered.find("## Harness limits\n").unwrap_or_else(|| panic!("no Harness limits section:\n{rendered}"));
        let len = rendered[start..].find("\n---\n\n").expect("the section ends with ---") + "\n---\n\n".len();
        (&rendered[..start], &rendered[start..start + len], &rendered[start + len..])
    }

    const SKILLS_ITEM: &str = "This harness provides only these skills: {list}. A skill that is not in \
this list is not available here: do not load it, and do not tell the user to run it. When a step of \
this document points to such a skill, tell the user that an engineer does that step in a checkout of \
the code.";
    const CHECKOUT_ITEM: &str = "This harness has no checkout of the code and no git history. Skip \
every step of this document that reads code files, searches the code, or runs a git command. Check \
facts only with speclink verbs. In your answer, say which steps you skipped for this reason.";
    const NO_GIT_ITEM: &str = "This harness has a copy of the code that you can read and search, but \
it has no git history and cannot run git. Skip every step of this document that runs a git command. \
When a step names another way to get the same fact, use that way. In your answer, say which steps you \
skipped for this reason.";

    /// 預設的限制是「什麼都不缺」：`render_skill_file_for` 用它轉呼叫，所以 CLI 的輸出由 golden 守住。
    #[test]
    fn the_default_harness_limits_lack_nothing() {
        assert_eq!(CodeAccess::default(), CodeAccess::WithGit);
        assert_eq!(HarnessLimits::default(), limits(&[], CodeAccess::WithGit));
    }

    /// 三個程式碼存取值各自的項目：有 git 沒有項目、不能用 git 是新的那一句、沒有 checkout 是原本那一句。
    #[test]
    fn each_code_access_gives_its_own_item() {
        assert_eq!(harness_limits_note(&limits(&[], CodeAccess::WithGit), ""), None);
        assert_eq!(
            harness_limits_note(&limits(&[], CodeAccess::WithoutGit), "").as_deref(),
            Some(format!("## Harness limits\n\n- {NO_GIT_ITEM}\n\n---\n\n").as_str())
        );
        assert_eq!(
            harness_limits_note(&limits(&[], CodeAccess::NoCheckout), "").as_deref(),
            Some(format!("## Harness limits\n\n- {CHECKOUT_ITEM}\n\n---\n\n").as_str())
        );
    }

    /// 技能清單與「不能用 git」同時給時兩個項目、技能在前。
    #[test]
    fn the_skills_item_comes_before_the_no_git_item() {
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        let trace = registry().into_iter().find(|s| s.name == "trace").unwrap();
        let rendered = render_skill_file_with_limits(
            RenderTarget::Custom(&tool_call),
            &trace,
            "openspec",
            SpecLocation::Elsewhere,
            &limits(&["discuss", "trace"], CodeAccess::WithoutGit),
        )
        .unwrap();
        let (_, section, _) = around_limits(&rendered);
        let skills = SKILLS_ITEM.replace("{list}", "`speclink-discuss`, `speclink-trace`");
        assert_eq!(section, format!("## Harness limits\n\n- {skills}\n- {NO_GIT_ITEM}\n\n---\n\n"));
    }

    /// 「不能用 git」不改技能的內文：每一支技能（含有 git 步驟的 trace）在每個 target 與兩種
    /// location 下，段落前後的文字合起來等於不帶限制的渲染。
    #[test]
    fn no_git_keeps_the_body_of_every_skill() {
        let cli = custom_target();
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        for target in every_target(&cli, &tool_call) {
            for skill in registry() {
                for location in SpecLocation::BOTH {
                    let given = limits(&[], CodeAccess::WithoutGit);
                    let rendered = render_skill_file_with_limits(target, &skill, "openspec", location, &given).unwrap();
                    let plain = render_skill_file_for(target, &skill, "openspec", location);
                    let (before, section, after) = around_limits(&rendered);
                    assert_eq!(format!("{before}{after}"), plain, "skill '{}' ({location:?})", skill.name);
                    assert_eq!(section, format!("## Harness limits\n\n- {NO_GIT_ITEM}\n\n---\n\n"));
                }
            }
        }
    }

    /// 清單是空的、有登錄表沒有的名稱、或不含正在渲染的技能時不渲染，訊息指出是哪一項。
    #[test]
    fn a_skill_list_that_cannot_be_listed_is_refused() {
        let cli = custom_target();
        let propose = registry().into_iter().find(|s| s.name == "propose").unwrap();
        let refused = |given: HarnessLimits| {
            render_skill_file_with_limits(RenderTarget::Custom(&cli), &propose, "openspec", SpecLocation::InCheckout, &given).unwrap_err()
        };
        let empty = refused(HarnessLimits { skills: Some(Vec::new()), code_access: CodeAccess::WithGit });
        assert!(empty.contains("must not be empty"), "{empty}");
        let unknown = refused(limits(&["propose", "aply"], CodeAccess::WithGit));
        assert!(unknown.contains("'aply' is not a skill name"), "{unknown}");
        // The engine's message names no function of an SDK.
        assert!(!unknown.contains("skills.list()"), "{unknown}");
        assert!(unknown.contains("without the speclink- prefix"), "{unknown}");
        let missing = refused(limits(&["discuss"], CodeAccess::NoCheckout));
        assert!(missing.contains("must include 'propose'"), "{missing}");
    }

    /// 段落在既有前言之後、對話語言段落之前，以 `---` 結束；拿掉它就是不帶限制的渲染。
    #[test]
    fn a_skill_list_adds_one_section_between_the_preamble_and_the_conversation_language() {
        let cli = custom_target();
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        for target in every_target(&cli, &tool_call) {
            for skill in registry() {
                for location in SpecLocation::BOTH {
                    let given = limits(&[skill.name, "discuss"], CodeAccess::WithGit);
                    let rendered = render_skill_file_with_limits(target, &skill, "openspec", location, &given).unwrap();
                    let plain = render_skill_file_for(target, &skill, "openspec", location);
                    let (before, section, after) = around_limits(&rendered);
                    assert_eq!(format!("{before}{after}"), plain, "skill '{}' ({location:?})", skill.name);
                    assert!(before.ends_with("---\n\n"), "skill '{}': {before}", skill.name);
                    assert!(after.starts_with("**Conversation language**"), "skill '{}': {after}", skill.name);
                    assert!(section.starts_with("## Harness limits\n\n- This harness provides only these skills: "));
                    assert!(!section.contains("no checkout"), "{section}");
                    assert!(!section.contains("cannot run git"), "{section}");
                }
            }
        }
    }

    /// 兩個限制同時出現時技能那一項在前；清單依登錄表的順序、重複的只列一次。
    #[test]
    fn both_limits_give_two_items_with_the_skills_first_in_registry_order() {
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        let trace = registry().into_iter().find(|s| s.name == "trace").unwrap();
        let rendered = render_skill_file_with_limits(
            RenderTarget::Custom(&tool_call),
            &trace,
            "openspec",
            SpecLocation::Elsewhere,
            &limits(&["trace", "discuss", "trace"], CodeAccess::NoCheckout),
        )
        .unwrap();
        let (_, section, _) = around_limits(&rendered);
        let skills = SKILLS_ITEM.replace("{list}", "`speclink-discuss`, `speclink-trace`");
        assert_eq!(section, format!("## Harness limits\n\n- {skills}\n- {CHECKOUT_ITEM}\n\n---\n\n"));
    }

    /// 沒有 checkout 的那一項單獨出現；段落之後的內容與相同 location 不帶限制的渲染相同。
    #[test]
    fn no_checkout_alone_gives_its_own_item_and_keeps_the_body() {
        let cli = custom_target();
        let tool_call = CustomTool { invocation: Invocation::ToolCall, ..custom_target() };
        for target in every_target(&cli, &tool_call) {
            for skill in registry() {
                let rendered =
                    render_skill_file_with_limits(target, &skill, "openspec", SpecLocation::Elsewhere, &limits(&[], CodeAccess::NoCheckout)).unwrap();
                let plain = render_skill_file_for(target, &skill, "openspec", SpecLocation::Elsewhere);
                let (before, section, after) = around_limits(&rendered);
                assert_eq!(format!("{before}{after}"), plain, "skill '{}'", skill.name);
                assert_eq!(section, format!("## Harness limits\n\n- {CHECKOUT_ITEM}\n\n---\n\n"));
            }
        }
    }

    /// 清單裡的技能以這個 target 引用技能的形式列出。
    #[test]
    fn the_skill_list_names_each_skill_the_way_the_target_refers_to_skills() {
        let cli = custom_target();
        let propose = registry().into_iter().find(|s| s.name == "propose").unwrap();
        for (target, list) in [
            (RenderTarget::Builtin(Tool::Claude), "`/speclink-discuss`, `/speclink-propose`"),
            (RenderTarget::Builtin(Tool::Codex), "`$speclink-discuss`, `$speclink-propose`"),
            (RenderTarget::Builtin(Tool::Copilot), "`/speclink-discuss`, `/speclink-propose`"),
            (RenderTarget::Builtin(Tool::Pi), "`/skill:speclink-discuss`, `/skill:speclink-propose`"),
            (RenderTarget::Builtin(Tool::Cursor), "`/speclink-discuss`, `/speclink-propose`"),
            (RenderTarget::Custom(&cli), "`speclink-discuss`, `speclink-propose`"),
        ] {
            let rendered =
                render_skill_file_with_limits(target, &propose, "openspec", SpecLocation::InCheckout, &limits(&["propose", "discuss"], CodeAccess::WithGit))
                    .unwrap();
            let (_, section, _) = around_limits(&rendered);
            assert_eq!(section, format!("## Harness limits\n\n- {}\n\n---\n\n", SKILLS_ITEM.replace("{list}", list)));
        }
    }
}
