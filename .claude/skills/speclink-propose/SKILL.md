---
name: speclink-propose
description: "Use when a change needs planning, proposing or designing — creates the change with every required artifact; seed it from a concluded discussion with --from-discussion."
license: MIT
compatibility: Requires speclink CLI.
metadata:
  author: speclink
  version: "v1.74.0"
  generatedBy: "Speclink"
---

**Conversation language**: write to the user in the language they use with you — progress updates, questions, and summaries. This skill is written in English, and its example messages show structure, not language: translate their prose, and keep commands, file paths, code, and fixed tokens (severity labels, status words) as they are. When a step sets the language of its own output — a document, a report, or the way it presents results and asks about them (for example through `locale`) — that step decides for that output. When you edit a document that already exists and no step sets its language, keep the language it is written in. When you run in a forked context that cannot see the conversation, use the language of the request you were given.

**Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

Create a complete Speclink change proposal — from requirement to validated artifacts — in a single workflow.

**Input**: The argument after `/speclink-propose` is the requirement description. Examples:

- `/speclink-propose add dark mode`
- `/speclink-propose fix the login page crash`
- `/speclink-propose improve search performance`

If no argument is provided, the workflow extracts requirements from conversation context or asks.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

**This workflow writes artifacts, not code.** Never write application code or implement features during this workflow, never skip the artifact workflow to write code directly, and never reinterpret requirements by ignoring the proposal file. The workflow ends after step 12 and its landscape check — it NEVER invokes `/speclink-apply`; the user decides when implementation starts.

**Write-back: changing an artifact that already exists.** Every fix and update this skill makes to an artifact that already exists is a write-back. Read the artifact's full text with `speclink artifact cat <artifact-id> --change "<name>"` — a delta spec is `specs/<capability>`, which the `deltaSpecs` field of `speclink show <name> --json` lists as `<capability>/spec.md` — make the change on that full text, and write the whole result back with `--stdin --force`:

```bash
speclink new artifact <artifact-id> --change "<name>" --stdin --force <<'ARTIFACT_EOF'
<full updated content>
ARTIFACT_EOF
```

A delta spec is written back with `speclink new artifact spec <capability> --change "<name>" --stdin --force`. The same verbs work when the documents live in a remote store. When `new artifact` refuses a write-back with an error (for example, a task list whose tasks are all checked), stop and tell the user the message — do not edit the file instead.

**Steps**

1. **Determine the requirement source**

   Priority order: explicit requirement argument → `--from-doc` document → discussion document → plan file → conversation context.

   a. **Argument provided** (e.g., "add dark mode") → use it as the requirement description, skip to deriving the change name below. A `--from-doc <path>` argument explicitly selects the document in (b); a `--from-discussion <slug>` argument explicitly selects the discussion document in (c).

   b. **Document supplied directly** (`--from-doc <path>`):
   - This is a skill-text convention modelled on `--from-discussion`, not an engine flag — it changes no CLI syntax and requires nothing new from the engine.
   - When the user passes it, read that document and use it as the requirement source: its title or opening statement gives the requirement description, its content feeds Why, What Changes, Capabilities, and Impact. **No existing discussion is needed** — this is the path for building a proposal straight from a plan the user brought, without going through `/speclink-discuss` first.
   - The document is consumed, not grilled: itemized challenge of its claims belongs to `discuss`. Never edit the user's original document.
   - **Leave a provenance line.** A proposal built from `--from-doc` carries one line `Source doc: <path>` in its Why or Impact section, naming the document it came from — a `--from-discussion` proposal gets its origin recorded by the link, and this line is the `--from-doc` counterpart. Skill-text convention only; the engine records nothing for you.
   - `--from-doc` outranks (c) and (d): when it is present, do not go hunting for a discussion record or a plan file.
   - When the user did not pass `--from-doc`, this entry does not apply at all — requirement-source determination runs through (a), (c), (d) and (e) with no extra file reading.

   c. **Discussion document available**:
   - List recorded discussions:
     ```bash
     speclink discuss list --json
     ```
   - If the user passed `--from-discussion <slug>`, or a discussion with `status: concluded` exists that matches the topic, read its full record:
     ```bash
     speclink discuss show <slug> --json
     ```
   - The user passed `--from-discussion <slug>` → use that discussion without asking. You found the discussion yourself → use the **AskUserQuestion tool** to confirm using it (Option 1: this discussion, Option 2: another source). Then extract from the record — the `content` field of the `speclink discuss show <slug> --json` output:
     - `## Conclusion` → **Decision** becomes the requirement description; **Rationale** becomes the proposal Why; **Capture to** routing guides which artifacts to emphasize.
     - The `## Context` section and the accumulated `### Round N` entries → context for What Changes, Capabilities, and Impact (the rounds' **Ruled out** lines name the alternatives already eliminated — don't re-propose them).
   - The conclusion plans cuts → read step 5b before you create a change: it decides which cuts this run writes, and it creates all their changes before the first proposal.
   - **Follow the `Source doc:` line.** If the discussion's `## Context` carries a line `Source doc: <path>`, read that original document as well — the record stores only the decision diff, so the underlying plan lives in that file. Synthesize the two with **overlay semantics**: the document is the base layer, the discussion is the winning layer.
     - **Decided in the discussion** → the discussion wins. It is newer and it was stress-tested against the codebase.
     - **Untouched by the discussion** → the document's content carries over into the proposal as-is.
     - **Ruled out in the discussion** → it never reappears in the proposal in any form, even where the document still advocates it.

     Worked example: the document proposes SSE plus three-times retry; the discussion ruled out SSE in favour of WebSocket and never touched retry → the proposal is WebSocket plus three-times retry, and SSE appears nowhere in it.

     Do not re-grill the document here — itemized challenge of a document's claims is `discuss`'s job; propose only consumes it, synthesizing or adopting verbatim. Never edit the user's original document.

     If the Context has no `Source doc:` line, this step is skipped entirely: the from-discussion flow reads only the record, with no extra file reading.
   - If no discussion exists or the user declines → fall through to (d).

   d. **Plan file available**:
   - Check if the conversation context mentions a plan file path (plan mode system messages include the path like `~/.claude/plans/<name>.md`)
   - If found, check if the file exists at `~/.claude/plans/`
   - If a plan file is found, use the **AskUserQuestion tool** to ask:
     - Option 1: Use the plan file
     - Option 2: Use conversation context
   - If conversation context has no relevant discussion, mention this when presenting the choice
   - If the user picks the plan file → read it and extract:
     - `plan_title` (H1 heading) → use as requirement description
     - `plan_context` (Context section) → use as proposal Why/Motivation content
     - `plan_stages` (numbered implementation stages) → use for artifact creation
     - `plan_files` (all file paths mentioned) → use for Impact section
   - If the user picks conversation context → fall through to (e)

   e. **Conversation context** → attempt to extract requirements from conversation history
   - If context is insufficient, use the **AskUserQuestion tool** to ask what they want to build

   From the resolved description, derive a kebab-case change name (e.g., "add dark mode" → `add-dark-mode`).
   Do not keep archive-style date prefixes in active change names. If the source name starts with `YYYY-MM-DD-`, strip that date prefix before running `speclink new change`; archived change names and directories are historical references, not active names to reuse.

   Do not continue past this step until you know what the user wants to build. This is the one point where a missing requirement stops the workflow; from step 2 on, prefer reasonable decisions over questions (step 8c).

2. **Classify the change type**

   Based on the requirement, classify the change into one of three types:

   | Type     | When to use                                                         |
   | -------- | ------------------------------------------------------------------- |
   | Feature  | New functionality, new capabilities                                 |
   | Bug Fix  | Fixing existing behavior, resolving errors                          |
   | Refactor | Architecture improvements, performance optimization, UI adjustments |

   This determines the proposal template format in step 6.

3. **Scan existing specs for relevance**

   Before creating the change, check if any existing specs overlap:
   1. Run `speclink list --specs --json` to get the spec identifier list
   2. Compare against the user's description to identify related specs (max 5 candidates)
   3. For each candidate (max 3), run `speclink show <spec-id> --item-type spec` and read the Purpose section at the top of the output (naming the type keeps a same-named active change from answering instead)
   4. Related specs found → display them as an informational summary, then continue to the next step — do not stop or ask for confirmation
   5. No related specs found → proceed without pausing
   6. Either way, leave a trace of the scan result in the proposal: name the related specs you found (or state that none matched) — the "why no existing spec covers this" sentence required for each New Capability in step 6 builds on this trace

4. **Choose the schema**

   Every change is created with a schema. `spec-driven` carries delta specs; `no-spec-change` has no specs artifact and is for changes that alter no behavior the canonical specs promise. Take the first rule that holds:

   1. **The user named a schema** in the request or the arguments → use that schema.
   2. **The project default is a custom schema** — `speclink workflow-config show --json` returns a `schema` other than `null`, `spec-driven` and `no-spec-change` → use the project default and skip the judgement below.
   3. **The requirement comes from a discussion** (`--from-discussion`) → judge by its conclusion. It says the change alters no behavior the canonical specs promise, or it names `no-spec-change` → `no-spec-change`. It adds, modifies or removes behavior → `spec-driven`.
   4. **Otherwise** → judge from the requirement and the step 3 scan: will this change alter behavior the canonical specs promise? No → `no-spec-change`; yes → `spec-driven`. A bug fix defaults to `spec-driven`, because a delta usually pins the corrected behavior. Choose `no-spec-change` for a bug fix only when you can say that no canonical spec promise changes.

   When rule 3 or 4 cannot decide, do not guess: use the **AskUserQuestion tool** with two options, `spec-driven` and `no-spec-change`, the recommended one first with its reason. Create the change only after the user answers.

5. **Create the change directory**

   ```bash
   speclink new change "<name>" --schema <chosen> --agent claude
   ```

   `<chosen>` is the schema step 4 chose. If a change with that name already exists, suggest continuing the existing change instead of creating a new one.

   When the proposal is sourced from a discussion document (path (c) in step 1), pass the link so the change records its origin and the discussion is marked `promoted` (it will be archived together with the change later):

   ```bash
   speclink new change "<name>" --schema <chosen> --agent claude --from-discussion <slug>
   ```

   **Match the change name against the conclusion's cuts first.** When the record's `## Conclusion` **Decision** plans cuts, read the change names inside each cut's bold (``**cut N `change-name`**``) — the `content` field of `speclink discuss show <slug> --json` has them — and compare them with the name you are about to create. `speclink plan` and the board count a cut as spun out only by whether the names inside its bold are in `promoted_to`, so a cut whose names do not match stays listed as not spun out. Then:

   - The name is inside a cut's bold → create the change as below.
   - The name replaces the name a cut planned, or you are splitting one cut into several changes → first write that cut's whole list into its bold (for a split, every name you will create), then create the change; for a split, only the last piece gets `--last`, as below:

     ```bash
     speclink discuss set-cut <slug> "cut 3" add-x-core add-x-ui
     ```

     The verb prints the names it replaced on its `Was:` line; name them in the closing summary.
   - The name belongs to no cut of the conclusion → create the change as usual, and say in the closing summary that it is a change outside the conclusion that counts toward no cut.

   Do not re-conclude the discussion to change a cut's names: a re-conclusion flags every in-flight change this record spun out for re-ingest. A cut that was spun out earlier under other names is fixed the same way — run `speclink discuss set-cut` with the names it was really spun out under. The conclusion plans no cuts → skip this match.

   **Is this the last cut the conclusion planned? Then add `--last`.** A discussion whose conclusion plans several cuts was concluded with `--hold`, and the engine has no way to tell the last cut from another one — you do. The last cut is the one that leaves no planned cut to spin out once its change exists; its number does not matter. Before running the command, read the record's `## Conclusion` **Decision** for the list of planned cuts (刀一／刀二／…, cut A／cut B, or any similar enumeration) and the frontmatter's `promoted_to` for the cuts already spun out — both are in the `content` field of `speclink discuss show <slug> --json` — then decide:

   - No planned cut is left after this change → pass `--last`:

     ```bash
     speclink new change "<name>" --schema <chosen> --agent claude --from-discussion <slug> --last
     ```

   - A planned cut is left, one marked `**Waits for**` included → do not pass it. The run that writes the last of them passes it.
   - You are **splitting one planned cut into several changes** at propose time → only the last piece of the split gets `--last`, and only when no other cut is left; every earlier piece is spun out without it.
   - The conclusion planned **no staged cuts** (a single change) → do not pass it. (The record carries no hold, so the flag would be a harmless no-op — but "not passed" is the rule.)

   What `--last` does: the engine drops the record's `hold: true` line in the same write that accumulates `promoted_to`, so when the last spun-out change is archived, the discussion is co-archived automatically — nobody has to remember to close the series. Passing it on a cut that was **not** the last is the one mistake to avoid: the record would be co-archived when the last in-flight change is archived, and spinning out the next cut then needs the record moved back out of the archive.

   Run `speclink discuss restore <slug>` to move it back: the record is live again with its content unchanged (the engine's error message names the same verb).

   Forgetting it is cheap: the record stays live, the board shows it as "promoted · on hold", and one `speclink discuss archive <slug>` closes the series by hand.

5b. **Several cuts: write them all in this run**

The conclusion plans no cuts, there is no discussion, or the user wants a change that belongs to no cut → create one change and go on with step 6. Of this step, only **A requirement that another change also changes** applies then.

The conclusion plans cuts → this step decides which of them this run writes and in which order. Steps 2 to 4 run for each cut before its change is created, steps 6 to 11 for each change after all of them exist, and step 12 once at the end. The change names are the names in each cut's bold.

**Choose the cuts.** Read the cuts in the **Decision** and the changes in `promoted_to`, as step 5 does for the last cut. A cut waits when its details have a `**Waits for**` line.

First take the cuts that an earlier run left unfinished. Look at each change in `promoted_to` whose `stage` in `speclink plan --json` is `proposed`; an archived one or one whose work has started is not touched. All three of these hold → the cut is finished; one does not → write what is missing in this run, without running `speclink new change` for it again:

- Every artifact in `applyRequires` of `speclink status --change "<name>" --json` is `done`.
- Its proposal has no placeholder. `speclink discuss promote` leaves one with `TBD` in it, and the status still says `done` → write that proposal again, with a write-back.
- `speclink validate "<name>"` passes.

Then choose among the cuts that are not spun out:

| The user named | Cuts not spun out | This run writes |
| --- | --- | --- |
| no cut | at least one has no `**Waits for**` line | every cut without the line |
| no cut | each of them has the line | list what each cut waits for and ask once which of them can be written now. The user picks none → none of them |
| one or more cuts | any | only the named cuts. A named cut that has the line counts as one whose condition is met |

- Do not ask how many cuts to write.
- A cut without the line is written now; do not decide on your own that it has to wait. The order in which the changes start, a file that two cuts both change and a requirement that two cuts both change are no reason to stop: a prerequisite delays the implementation, not the documents.
- The user named cuts → finish only the named ones of the unfinished cuts too.
- Nothing to write and nothing to finish → say so and end the workflow without creating a change.

**Create every change first, one at a time.** Do it in the main conversation, in cut order and before you write any document:

1. Create each change with the command of step 5. Start a `speclink new change` only after the one before it has ended: never run two at the same time. When they run at the same time, the record's `promoted_to` keeps only one of the changes, and the others stay listed as not spun out.
2. When all of them exist, record the prerequisites that the conclusion names, the way the **Pending-change landscape check** does. Include a cut of an earlier run whose prerequisite only exists now.
   - The prerequisite is archived → it is met; record nothing.
   - The prerequisite is not spun out → there is nothing to record yet: the verb refuses a name that is not an active change. Write the cut all the same, and say so in the closing.

A creation fails, also because the name is taken → report its error word for word, skip that cut and every cut that depends on it, create the rest, and pass `--last` to none of them. Do not suggest continuing the other change, as step 5 does for a single change.

**Write the documents.** Write the cuts yourself in the main conversation, one after the other, in cut order: steps 6 to 11 for one cut, then for the next.

- A cut that needs a later one goes after it: the later one is its prerequisite, or a design decision that it has to use, for example the name of a new command or a data format, is made there.
- Two cuts need a decision of each other → settle the shared names and formats first, then write both in cut order.
- Start a cut only when the documents of its prerequisites are written and pass `speclink validate`. This holds for the prerequisites that this run writes; one outside this run stops nothing.
- A cut cannot be finished — a fact is missing that neither the code nor the user can give, or its validation still fails after your fix → stop that cut and the cuts that depend on it, keep what is written, and write all the others before you close.

**A requirement that another change also changes.** This holds for every change, also when the conclusion plans no cuts. Before you write a requirement under `## MODIFIED Requirements`, find the other active changes whose `deltaCapabilities` in `speclink list --json` name the same spec — the cuts written before this one, and changes that have nothing to do with this discussion. Read the delta of each with `speclink artifact cat specs/<capability> --change "<other>"`, from its `worktree.path` when its entry has one. One of them changes the same requirement → it is a prerequisite: record it with `speclink change depends`, and write yours by what it does to the requirement. More than one does → build on the one written last, which holds the edits of the others.

| Its operation | How to write yours |
| --- | --- |
| MODIFIED | copy the whole requirement block from its delta and change that; the `BEFORE` note describes its version |
| ADDED or RENAMED | do not modify that requirement, under its old name or its new one: write this behavior as an ADDED requirement with another name |
| ADDED or RENAMED, and this behavior cannot stand as a requirement of its own | stop this change and report that it waits until the other one is archived |
| REMOVED | do not modify that requirement. This behavior is still needed → write it as an ADDED requirement with another name |

The other change already depends on this one → record nothing and build on the canonical spec: the check before its first task adds your text to it.

At archive, the later change replaces the whole requirement with its own text. A text built on the canonical spec would drop what the other change wrote, and `speclink validate` does not report it.

**Check the cuts against each other.** When every cut is written, read the documents of each change back with `speclink artifact cat` and check:

- The same command, field, file or concept has the same name in every proposal.
- No work is claimed by two changes, and none is left out because each of them points to the other.
- `requirementOverlap` in `speclink plan --json`, the entries between two changes of this run: none has `conflict` true, and where both operations are MODIFIED, the text of the later change holds the edit of the earlier one.

Fix what does not match yourself, with a write-back, and run `speclink validate` again for each change you fixed. Change only the changes of this run: a `conflict` with another change → tell the user, as the landscape check says.

**Close once.** When every cut is written, present in this order:

1. The summary of step 12, once for each change of this run.
2. **Waiting cuts**: the number, the change name and what it waits for, for each cut that has the line and is not spun out. Once the condition is met, the user continues with `/speclink-propose --from-discussion <slug>` and names that cut. The line names nothing → the cut waits all the same: say that the conclusion does not say what it waits for.
3. **Cuts not written**: each other cut that is not spun out or not finished, and why — the user did not name it, its creation or its validation failed, a fact is missing, or it depends on such a cut.
4. The landscape check: judge the prerequisites once for each change of this run, then present the order once. Name each prerequisite that is not recorded because its cut is not spun out.
5. The question whether to commit the documents (step 12), once for all changes of this run.

Leave a list out when it is empty.

6. **Write the proposal**

   **File path rules for the `## Impact` section:**
   - All file paths are written relative to the project root (e.g., `src/lib/foo.ts`, `src-tauri/crates/core/src/bar.rs`, `docs/specs/specs/auth/spec.md`).
   - Do not use relative fragments (e.g., `parser/mod.rs`, `core/mod.rs`) — preflight rejects them as non-anchored paths.
   - Do not wrap shell commands in backticks inside artifact text (e.g., `` `git mv a.rs b.rs` ``) — preflight's backtick extractor will otherwise mis-parse the command as a file reference.
   - When referring to a file without naming its concrete path, use descriptive prose (e.g., "Parser 入口檔") rather than a backticked path fragment.

   Get instructions:

   ```bash
   speclink instructions proposal --change "<name>" --json
   ```

   Generate the proposal content based on change type (see formats below), then write it via CLI:

   ```bash
   speclink new artifact proposal --change "<name>" --stdin <<'ARTIFACT_EOF'
   <proposal content>
   ARTIFACT_EOF
   ```

   If the command fails with a validation error, fix the content and retry.

   **Schema `no-spec-change`** → skip the change-type formats below. Write the proposal from the `template` and `instruction` that `speclink instructions proposal` returns: Why, What Changes, Non-Goals (optional) and Impact, with no Capabilities section. In Why, say why the change alters no behavior the canonical specs promise, and list the canonical specs you checked in step 3.

   Use the following format based on change type:

   ### Feature

   ```markdown
   ## Why

   <!-- Why this functionality is needed -->

   ## What Changes

   <!-- What will be different -->

   ## Non-Goals (optional)

   <!-- Scope exclusions and rejected approaches. Required when design.md is skipped. -->

   ## Capabilities

   ### New Capabilities

   - `<capability-name>`: <brief description>. <one sentence on why no existing spec covers this — name the nearest specs the step-3 scan surfaced and where they fall short>

   ### Modified Capabilities

   (none)

   ## Impact

   - Affected specs: <new or modified capabilities>
   - Affected code:
     - New: <paths to be created, relative to project root>
     - Modified: <paths that already exist>
     - Removed: <paths to be deleted>
   ```

   ### Bug Fix

   ```markdown
   ## Problem

   <!-- Current broken behavior -->

   ## Root Cause

   <!-- Why it happens -->

   ## Proposed Solution

   <!-- How to fix -->

   ## Non-Goals (optional)

   <!-- Scope exclusions and rejected approaches. Required when design.md is skipped. -->

   ## Success Criteria

   <!-- Expected behavior after fix, verifiable conditions -->

   ## Impact

   - Affected code:
     - Modified: <paths that already exist>
     - New: <paths to be created, relative to project root>
     - Removed: <paths to be deleted>
   ```

   ### Refactor / Enhancement

   ```markdown
   ## Summary

   <!-- One sentence description -->

   ## Motivation

   <!-- Why this is needed -->

   ## Proposed Solution

   <!-- How to do it -->

   ## Non-Goals (optional)

   <!-- Scope exclusions and rejected approaches. Required when design.md is skipped. -->

   ## Alternatives Considered (optional)

   <!-- Other approaches considered and why not -->

   ## Impact

   - Affected specs: <affected capabilities>
   - Affected code:
     - Modified: <paths that already exist>
     - New: <paths to be created, relative to project root>
     - Removed: <paths to be deleted>
   ```

7. **Get the artifact build order**

   ```bash
   speclink status --change "<name>" --json
   ```

   Parse the JSON to get:
   - `applyRequires`: array of artifact IDs needed before implementation
   - `artifacts`: list of all artifacts with their status and dependencies

8. **Create remaining artifacts in sequence**

   Loop through artifacts in dependency order (skip proposal since it's already done):

   a. **For each artifact that is `ready` (dependencies satisfied)**:
   - **Check if the artifact is optional**: If the artifact is not in the dependency chain of any `applyRequires` artifact (i.e., removing it would not block reaching apply), it is optional. Get its instructions and read the `instruction` field. If the instruction contains conditional criteria (e.g., "create only if any apply"), evaluate whether any criteria apply to this change based on the proposal content. If none apply, skip the artifact and show: "⊘ Skipped <artifact-id> (not needed for this change)". Then continue to the next artifact.
   - Get instructions:
     ```bash
     speclink instructions <artifact-id> --change "<name>" --json
     ```
   - The instructions JSON includes:
     - `context`: Project background (constraints for you - do not include in output)
     - `rules`: Artifact-specific rules (constraints for you - do not include in output)
     - `template`: The structure to use for your output file
     - `instruction`: Schema-specific guidance
     - `outputPath`: where the engine stores the artifact — for display only; every write goes through `speclink new artifact`
     - `dependencies`: Completed artifacts to read for context
     - `locale`: The language to write this artifact in (e.g., "Japanese (日本語)"). The engine resolves it per artifact — for the specs artifact it is the spec language, which can differ from the other artifacts' language. If present, write the artifact content in this language. Structural markers (`### Requirement:`, `#### Scenario:`, `- **WHEN**`/`- **THEN**`) and normative keywords (SHALL/MUST) always stay in English. For the specs artifact, the `instruction` also says which requirement and scenario names keep the canonical spec's wording — follow it.
   - Read each completed dependency for context via `speclink artifact cat <artifact-id> --change "<name>"` before you write the new artifact (never open artifact files by path — the documents may live in a remote store).
     The `specs` dependency is read one delta spec at a time: for each entry of `deltaSpecs` in `speclink show <name> --json` (listed as `<capability>/spec.md`), run `speclink artifact cat specs/<capability> --change "<name>"`.
   - Follow the `instruction` field and use `template` as the structure for your output file — fill in its sections
   - `context` and `rules` are constraints for you, not content for the file: apply them, but never copy `<context>`, `<rules>`, or `<project_context>` blocks into the artifact
   - **Mark manual tasks with `[M]`** (tasks artifact only): a task the agent cannot do itself — the user has to do it by hand, whether that is operating the product and accepting the result, creating an account on an external service, or placing a key — carries an `[M]` marker. Anything the agent can do itself, including code and automated tests, never carries it. The marker is what lets the quality stations judge "the code is finished" separately from "a human did their part": they run once every non-`[M]` task is checked, while archive still waits for all of them.

     **The marker goes right after the checkbox, separated by exactly one space; the task number comes after the marker, NEVER before it.** Putting the number first reads naturally and is the easy mistake — the engine does not accept the marker there.

     ```
     Write:  - [ ] [M] 3.2 Open the imported document and confirm the list stays one list
     Not:    - [ ] 3.2 [M] Open the imported document and confirm the list stays one list
     Not:    - [ ]  [M] 3.2 Open the imported document …   (two spaces after the checkbox)
     ```

     A misplaced marker is read as ordinary description text: the task silently counts as code work, "code tasks all complete" never becomes true, and apply stalls on a task that only the user can complete. `speclink validate` reports it as an error.
   - Write the artifact via CLI (the CLI handles directory creation and format validation):

     For **design** or **tasks**:

     ```bash
     speclink new artifact <artifact-id> --change "<name>" --stdin <<'ARTIFACT_EOF'
     <content>
     ARTIFACT_EOF
     ```

     For **specs** (one command per capability):

     ```bash
     speclink new artifact spec <capability-name> --change "<name>" --stdin <<'ARTIFACT_EOF'
     <delta spec content>
     ARTIFACT_EOF
     ```

     If the command fails with a validation error, fix the content and retry.

     Before you write a MODIFIED requirement, look for another active change that also changes it, as step 5b says under **A requirement that another change also changes**.

     Every later fix in this workflow — the self-review (step 9), the analyze loop (step 10), a failed validation (step 11) — changes an artifact through a write-back (see **Write-back** above the steps).

     **The `--new` flag declares a new capability.** A capability the canonical specs do not carry yet is refused by default, and the error lists up to three similar existing names with their Purpose lines. Always run the command without `--new` first; only when it refuses AND you have confirmed the suggestion list holds no synonym of your capability, re-run the same command with `--new` appended to declare it as genuinely new. If a suggested name IS the same capability, reuse that exact name instead of declaring a new one.

   - Show brief progress: "✓ Created <artifact-id>"

   b. **Continue until all `applyRequires` artifacts are complete**
   - After creating each artifact, re-run `speclink status --change "<name>" --json`
   - Check if every artifact ID in `applyRequires` has `status: "done"`
   - Stop when all `applyRequires` artifacts are done

   c. **An artifact needs input you do not have** → prefer a reasonable decision that keeps the momentum; only when the context is critically unclear, use the **AskUserQuestion tool** to clarify, then continue with creation.

9. **Inline Self-Review** (before CLI analysis)

   After creating all artifacts, read them back with `speclink artifact cat` and scan them. Fix each issue with a write-back (see **Write-back**), then proceed to the CLI analyzer.

   **Check 1: No Placeholders**

   These patterns are artifact failures — fix each one before proceeding:
   - "TBD", "TODO", "FIXME", "implement later", "details to follow"
   - Vague instructions: "Add appropriate error handling", "Handle edge cases", "Write tests for the above"
   - Delegation by reference: "Similar to Task N" without repeating specifics
   - Steps describing WHAT without HOW: "Implement the authentication flow" (what flow? what steps?)
   - Empty template sections left unfilled
   - Weasel quantities: "some", "various", "several" when a specific number or list is needed

   **Check 2: Internal Consistency**
   - Does every capability in the proposal have a corresponding spec?
   - Does the design reference only capabilities from the proposal?
   - Do tasks cover all design decisions, and nothing outside proposal scope?
   - Are file paths consistent across proposal Impact, design, and tasks?

   **Check 3: Scope Check**
   - More than 15 pending tasks → consider decomposing into multiple changes
   - Any single task would take more than 1 hour → split it
   - Touches more than 3 unrelated subsystems → consider splitting

   **Check 4: Ambiguity Check**
   - Are success/failure conditions testable and specific?
   - Are boundary conditions defined (empty input, max limits, error cases)?
   - Could "the system" refer to multiple components? Be explicit.

   **Check 5: Durable Handoff Review** (run before the CLI analyzer)

   This change has to survive being handed to another agent. Reject and fix any of the following:
   - **File-path-only tasks**: a task whose entire description is "edit file X" with no behavior, contract, or verification target. File paths are locator context — the task still describes what is observably true when complete.
   - **Line-number-coupled instructions**: design or tasks content that points to "line 42" / "the function on lines 80-95" as the only way to identify the work. Source line numbers drift; name the function, command, struct, or behavior instead.
   - **Vague acceptance criteria**: success conditions like "works correctly", "behaves as expected", "handles edge cases" without naming the observable behavior or the verification target (test name, CLI invocation, analyzer rule, manual assertion).
   - **Missing scope boundaries on non-trivial work**: design lacking explicit "in scope" / "out of scope" lines for any change that touches more than one subsystem or introduces new behavior. Trivial artifact-only edits may skip this; runtime, build, or tooling effects may not.

   Fix every failure with a write-back (see **Write-back**) using the existing context before running the CLI analyzer. If a failure cannot be fixed without new input from the user, surface it explicitly rather than papering over it.

10. **Analyze-Fix Loop** (max 2 iterations)
   1. Run `speclink analyze <change-name> --json`
   2. Filter findings to **Critical and Warning only** (ignore Suggestion)
   3. No Critical/Warning findings → show "Artifacts look consistent ✓" and proceed
   4. Critical/Warning findings exist →
      a. Show: "Found N issue(s), fixing... (attempt M/2)"
      b. Fix each finding in the affected artifact with a write-back (see **Write-back**)
      c. Re-run `speclink analyze <change-name> --json`
      d. Repeat up to 2 total iterations
   5. Findings remain after 2 attempts → show them as a summary and proceed normally (do not block)

11. **Validation**

    ```bash
    speclink validate "<name>"
    ```

    If validation fails, fix the errors with a write-back (see **Write-back**) and re-validate.

12. **End the workflow**

    Show the summary below. This run wrote cuts of a conclusion → close as step 5b says, with one summary for each change.
    - Change name and location
    - The chosen schema — show `no-spec-change` as 「不改規格（no-spec-change）」
    - List of artifacts created
    - Validation result
    - **What will change**: each behavior a user or caller will see differently, one per line, from every requirement the delta specs add, modify, remove or rename. With `plain`, one sentence per behavior, never only the requirement name; with `technical`, the requirement names and their specs may stand. Schema `no-spec-change` → say that the change alters no promised behavior; the other three items still follow.
    - **Not doing**: the scope the change rules out, from the design's Non-Goals — the proposal's when there is no design. None listed → say that no exclusions are listed.
    - **Open questions**: how many the design's Open Questions holds, each listed when there are three or fewer. None → say that there are no open questions.
    - **Hands-on work**: what each `[M]` task in the task list asks a person to do. None → say that there is nothing to do by hand.

    Take the last four items from the artifacts as they stand when the workflow ends: the text step 9 read back with `speclink artifact cat`, and for an artifact that step 9, 10 or 11 wrote back after that read, the full text of its last write-back — not from memory. Report all four with either wording; only how you say them changes. They add no question to the user.

    Inform the user that the change is ready and that running `/speclink-apply <change-name>` when ready will start implementation.

    The propose workflow ENDS here. Do not invoke `/speclink-apply`, and do not call **AskUserQuestion** to ask whether to apply. This behavior is identical across Auto Mode, interactive mode, and any other agent mode.

    After the summary, run the **Pending-change landscape check** below before presenting Next steps.

    **Then ask once whether to commit the documents**, after the landscape check and before the Next steps. One question covers every change of this run. The workspace has no git, no change of this run is finished, or nothing of this run is uncommitted → skip it.

    1. Sort the uncommitted files (`git status --porcelain --untracked-files=all`). To commit: the documents of the changes this run finished, and the record of the source discussion. Not included, and shown as such: the documents of a change that is not finished, every other discussion record and every other file.
    2. Output both lists and the full commit message as visible text before you ask.
       - **Subject**: check the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`). They state a commit convention → write the subject in its format and its language, from the summary: the first sentence of the proposal's Why section (Problem or Summary when Why is absent). They state none, or nothing that says how a subject looks (for example, only "write clear messages") → `speclink(<change-name>): <summary>`. Do not infer a convention from past commits: they can mix formats. Several changes → the summary says in one sentence what they do together, and the subject without a convention is `speclink(<discussion-slug>): <summary>`.
       - **Body**: the body that the convention asks for, if any, then one `Change: <change-name>` line for each change.
    3. Ask with the **AskUserQuestion tool** (not available → as plain text, and wait): **Commit the documents**, or **Leave them uncommitted**.
    4. The user picks the commit → `git add` each listed file on its own, then commit those files alone with `git commit -m "<message>" -- <the listed files>`, and show the commit. Do not push, and do not run `speclink change landed`: no code landed. The commit fails → report git's message word for word; the documents stay in the workspace.

    After either answer, present the Next steps. Do not ask whether to start the implementation. A change of this run is not finished → say that its documents are only in this checkout, while the discussion record already names it: finish it and commit it here before anyone goes on with the discussion in another checkout.

---

## Rationalization Table

| What You're Thinking                                          | What You Should Do                                                                    |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| "The requirements are clear enough, no need for discuss"      | Fine when step 1 told you what the user wants to build. It did not → ask in step 1, before you create the change |
| "This artifact isn't needed for this change"                  | Check `applyRequires` — if it's in the dependency chain, create it                    |
| "The spec doesn't need scenarios, the requirement is obvious" | Obvious to you now. Write scenarios for the implementer who doesn't have your context |
| "I'll keep the design brief, code will be self-explanatory"   | Design exists so implementers don't reverse-engineer intent. Be specific              |
| "This is a small change, skip the scope check"                | Small changes touching 5 subsystems aren't small. Check                               |
| "The placeholder is fine for now, I'll fill it in later"      | There is no "later" — implementation is next. Fill it in now                          |

## Pending-change landscape check

Run this check after the summary; the rest of step 12 and the Next steps come after it.

1. Run `speclink list --json` for the active change names and their task counts (`totalTasks`). The change just created counts.
2. **Only one active change** (the one just created) → skip the rest of this check; the Next steps edges below already cover it.
3. **Two or more** → judge the **soft dependencies of the change you just created only** — never re-judge the whole landscape:
   - Read the Impact section of each other active change's proposal with `speclink artifact cat proposal --change <other>` — when that change's `speclink list --json` entry carries a `worktree` object, run it from its `worktree.path` — and decide whether the new change builds on that change's outcome, or edits the same code areas. Each such change is a prerequisite of the new one.
   - Record each prerequisite with its own call: `speclink change depends <change-name> --on <prerequisite>`. The verb writes all of its `--on` names or none, so one call per prerequisite keeps one refusal from dropping the others. This writes `depends_on` into the change's metadata, where `speclink plan` and every later session read it. A verbal note is not enough — if you found a prerequisite, the command must have run. An edge that already exists is left as it is. The verb refuses (with zero writes) a self-dependency, an unknown or archived name, and an edge that would form a cycle; report the refusal and move on to the next prerequisite — do not retry it, and do not edit another change's `depends_on`.
   - No prerequisite found → run nothing.
   - **Hard signal — requirement-level overlap** is the engine's job: `speclink plan` reads every delta. When two changes touch the same requirement of the same capability, the plan lists the one to archive first in the other's `archiveAfter`. It checks whether the canonical spec has that name now, and puts first the change whose archive leaves the name the way the other change needs it — for example, a change that ADDs a name the canonical spec lacks archives before one that MODIFIES it, and one that MODIFIES a name archives before one that REMOVES it. Two changes that both bring the same name in (ADD it, or rename a requirement to it), or both take it away (REMOVE it, or rename it away), are marked `conflict` in `requirementOverlap`. Overlap never delays a start. Do NOT judge overlap yourself. When the plan marks a `conflict` for this change, tell the user that one of the two sides has to change: whichever change archives second fails, on a duplicate name or on a name that is already gone.
4. **Queue jump** — the new change is proposed, and the plan puts it after the proposed changes that came before it. Run `speclink plan --json`. When it is small next to the proposed changes placed before it — fewer tasks than the one it would pass (`totalTasks` from the `speclink list --json` run above), and no change lists it in `dependsOn` — and it is urgent (for example a small fix from hands-on feedback that the user wants soon), move it ahead: find the first proposed change in the plan's `changes` placed before it that has more tasks, and run `speclink change rank <change-name> --before <that change>`. The verb writes the change's board rank — the same order key a drag on the desktop board writes — and `plan` follows it at once.
   - The verb refuses because `<change-name>` already has a board rank (someone ordered it by hand) → only suggest the move to the user. Never add `--force`: it would overwrite that order.
   - The verb refuses because the move would cross a declared dependency → report the refusal and leave the order as it is.
   - Not small, or not urgent → run nothing.
5. Run `speclink plan --json` (again, when step 4 moved the change) and present its result according to the project's effective worktree policy (`speclink workflow-config show --json` → `worktree`; a `SPECLINK_WORKTREE` env override wins):
   - **Policy on** → list wave 1 (`waves[0].changes`) as "parallel-safe — run each change in its own session via `/speclink-apply-with-worktree` (the multi-session recipe)", then each later wave in order as "after the wave before it lands". A change's `blockedBy` names what it waits for.
   - **Policy off** → one recommended order: the `changes` array in its given order, one at a time.
   - `next` is the first change that is ready to start; `skipped` lists changes whose metadata could not be parsed — name them so the user can repair them.
   - For each change whose `archiveAfter` is non-empty, add one line: 「封存時 <change> 要在 <archiveAfter 的名稱> 之後」 — an archive-order note only; it never delays a start.
6. The check is suggestions only — report the waves or the order, then go on with the rest of step 12; never invoke any skill automatically.

## Guardrails

Check these before you present the Next steps:

- [ ] Every artifact in the `applyRequires` chain exists and `speclink status` shows it done; optional artifacts were skipped only when their criteria did not apply (step 8).
- [ ] No application code was written, and `/speclink-apply` was not invoked (step 12).
- [ ] Every manual task carries `[M]` right after the checkbox, before the task number (step 8).
- [ ] The change was created with the schema step 4 chose, and a case the rules could not decide was asked, not guessed (step 4).
- [ ] `speclink validate` passed (step 11).
- [ ] The conclusion plans cuts → every cut this run had to write is written, and the closing names the ones that wait (step 5b).
- [ ] The landscape check ran when two or more changes are active, and each prerequisite it found was recorded with `speclink change depends`.

## Next steps

Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next.

- Artifacts are complete → `/speclink-apply <change-name>` when the user is ready to implement (with two or more active changes pending, the landscape check above sets the order first)
- Several independent changes will be implemented at once, and the project's worktree policy is on → `/speclink-apply-with-worktree <change-name>` (one git worktree per change)
- The requirements turned out to be fuzzier than they looked → `/speclink-discuss` before implementing
