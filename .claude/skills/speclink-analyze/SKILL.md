---
name: speclink-analyze
description: "Use when a change's artifacts should be cross-checked before implementing — coverage, consistency, ambiguity and gaps across proposal, design, specs and tasks; reports findings without editing anything."
context: fork
agent: Explore
disallowedTools: [Edit, Write]
license: MIT
compatibility: Requires speclink CLI.
metadata:
  author: speclink
  version: "v1.74.0"
  generatedBy: "Speclink"
---

## Claude fork context

This generated Claude Code skill runs with `context: fork`. The rules in this section take precedence over the shared `analyze` body below.

When no change name is provided, run `speclink list --json`. Auto-select only when there is exactly one active change. If there are zero active changes or more than one active change, return the candidate list or empty-state message and ask the main thread to rerun `/speclink-analyze <change-name>`. Do NOT ask an interactive selection question inside the fork.

When any other step below asks the user to choose, do not ask and do not wait for a reply: a fork has no tool to ask the user with, and it ends with its report. This replaces the step's question, its plain-text fallback included. End the report with a `**Decision for the user**` section instead: list the step's options, the recommended one first, each with its full command when the step gives one; for a yes-or-no question, list what each answer leads to. Say in the section that the main thread asks the user and that no option runs before the user chooses. Keep the section's label as it is written here; the rest of the section is in the report language. No step asks the user to choose → leave the section out. For the question whether to fix the findings before implementing, the options are: fix the findings first → `/speclink-ingest <change-name>` (recommended); implement without fixing them → `/speclink-apply <change-name>`.

---

**Conversation language**: write to the user in the language they use with you — progress updates, questions, and summaries. This skill is written in English, and its example messages show structure, not language: translate their prose, and keep commands, file paths, code, and fixed tokens (severity labels, status words) as they are. When a step sets the language of its own output — a document, a report, or the way it presents results and asks about them (for example through `locale`) — that step decides for that output. When you edit a document that already exists and no step sets its language, keep the language it is written in. When you run in a forked context that cannot see the conversation, use the language of the request you were given.

**Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

Analyze artifact consistency for a change. Can be invoked directly or triggered automatically when all artifacts are complete.

**Read-only**: this skill reads artifacts and reports; it never modifies files. Keep the output concise.

**Input**: Optionally specify a change name (e.g., `/speclink-analyze add-auth`). If omitted, infer from conversation context or auto-select if only one active change exists.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Steps**

1. **Determine change name**

   If not provided, infer from context or run `speclink list --json` to auto-select. Do not prompt for change selection when it can be inferred.

2. **Run programmatic analysis**

   ```bash
   speclink analyze <change-name> --json
   ```

   This returns structured JSON with:
   - `dimensions`: Array of `{ dimension, status, finding_count }` for Coverage, Consistency, Ambiguity, Gaps
   - `findings`: Array of `{ id, dimension, severity, location, summary, recommendation }`
   - `artifacts_analyzed` / `artifacts_missing`: Which artifacts were available

3. **Present results**

   **Report language**: run `speclink instructions apply --change "<name>" --json` and use its `locale` field (e.g., "Traditional Chinese (繁體中文)") — write the report in that language, prose, headings, and table labels included. Keep severity labels (Critical/Warning/Suggestion), command lines, and code references in English. If the field is absent or the call fails, write in English.

   Format the JSON output as a readable summary:

   ```
   ## Artifact Analysis: <change-name>

   | Dimension     | Status                   |
   |---------------|--------------------------|
   | Coverage      | <status>                 |
   | Consistency   | <status>                 |
   | Ambiguity     | <status>                 |
   | Gaps          | <status>                 |
   ```

   Group findings by severity (Critical > Warning > Suggestion) with locations and recommendations.

4. **Supplement with AI semantic analysis** (optional)

   The programmatic analyzer catches structural issues. For deeper semantic analysis, also read the artifacts — `speclink show <name> --json` lists them and `speclink artifact cat <artifact-id> --change "<name>"` prints each one — and check for:
   - Design decisions that contradict spec requirements
   - Tasks referencing work outside proposal scope
   - Risks in design without corresponding spec coverage
   - Logical inconsistencies between artifacts

   Add any additional findings to the report.

5. **Recommend next steps**
   - Critical findings → "Found N issue(s) worth addressing. Want to fix these before implementing?" (ask with the **AskUserQuestion tool**, or as plain text and wait for the user's response when that tool is not available)
   - Only Warning/Suggestion findings → note them briefly, then recommend proceeding with `/speclink-apply`
   - Clean → "Artifacts look consistent" and suggest `/speclink-apply`

**Passive Trigger**

When `speclink status --change "<name>" --json` shows `isComplete: true`, run this analysis automatically before recommending `/speclink-apply`.

**Guardrails**

Check these before you report:

- [ ] No file was modified ("Read-only").
- [ ] The change name was inferred when possible, not asked for (step 1).
- [ ] The report is in the `locale` language, grouped by severity (step 3).
