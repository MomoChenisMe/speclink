---
name: speclink-apply-with-worktree
description: "Use when several independent changes are being implemented at once — runs apply inside an isolated git worktree per change so parallel work never collides."
license: MIT
compatibility: Requires speclink CLI.
metadata:
  author: speclink
  version: "v1.74.0"
  generatedBy: "Speclink"
---

**Conversation language**: write to the user in the language they use with you — progress updates, questions, and summaries. This skill is written in English, and its example messages show structure, not language: translate their prose, and keep commands, file paths, code, and fixed tokens (severity labels, status words) as they are. When a step sets the language of its own output — a document, a report, or the way it presents results and asks about them (for example through `locale`) — that step decides for that output. When you edit a document that already exists and no step sets its language, keep the language it is written in. When you run in a forked context that cannot see the conversation, use the language of the request you were given.

**Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

Implement tasks from a Speclink change in an isolated git worktree, so several changes can be applied in parallel without stepping on each other.

**Input**: Optionally specify a change name (e.g., `$speclink-apply-with-worktree add-auth`). Everything the plain apply skill accepts applies here too.

**Prerequisites**: This skill requires the `speclink` CLI and `git`. If any command fails with "command not found" or similar, report the error and STOP.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

---

## Worktree preflight

Complete these steps **before** any of the apply flow below. Each one can stop the run.

### P0. One change per run

This skill takes **exactly one** change. Parallel work means one session per change, each in its own worktree — not one session cycling through several.

If the input names more than one change (e.g. `$speclink-apply-with-worktree add-auth add-billing add-search`), STOP — start none of them yet. First sort the names with the execution-order query:

```bash
speclink plan --json
```

Find each name in `changes`:

- **`blockedBy` is empty** — the change is parallel-ready.
- **`blockedBy` is non-empty** — the change waits for its prerequisites. Name it with them, in these terms:

  > <change-name> 要等 <prerequisites> 落地再開。

- **Not in `changes`** (archived, misspelled, or listed under `skipped`) — name it as not available.

Then act on how many names are parallel-ready:

- **Two or more** — use the **AskUserQuestion tool** to have the user pick the one to run here, from the parallel-ready names only. Print the recipe for the other parallel-ready names, naming them:

  > 平行做法是一個 change 一個 session：另外開視窗，各自執行 `$speclink-apply-with-worktree <change-name>`。主資料夾的看板會同時顯示每個 worktree 的進度。

- **Exactly one** — there is nothing to pick and no recipe to print: use the **AskUserQuestion tool** to confirm running that change here, with stopping as the other option.
- **None** — report the waiting and unavailable names and STOP.

If the query fails, show the error and STOP.

Do **NOT** run them one after another in this session. A single session working through several changes serializes what the user asked to parallelize, and its context is spent on the wrong change by the time the second one starts.

### P1. Check the worktree policy

Read the EFFECTIVE value, the same way the CLI resolves it — the env layer wins over the file:

1. If the environment variable `SPECLINK_WORKTREE` is set to `true` or `false` (case-insensitive), that IS the effective value — do not consult the file.
2. Otherwise read the canonical value:

   ```bash
   speclink workflow-config show --json
   ```

   and use its `worktree` field.

- **effective value `true`** — continue to P2.
- **anything else (`false` or absent)** — STOP. Tell the user, in these terms:

  > 本專案未啟用 worktree 流程。要啟用請執行：`speclink workflow-config set worktree true`

  Do **NOT** fall back to running the apply flow in the main folder. Enabling the policy is the user's decision, not yours — offer to run `speclink workflow-config set worktree true` and wait for their answer.

### P2. Select and guard the change in the main checkout

Pick and guard the change here, in the main checkout — before its artifacts are committed and before any worktree exists. Run the execution-order query:

```bash
speclink plan --json
```

It returns `changes` (one entry per active change with its `blockedBy`), `next` (the first proposed change with nothing blocking it, or `null`) and `skipped` (changes whose metadata could not be parsed).

- **No name given** → take `next`. If `next` is `null`, there is nothing ready to start: list every change with its `blockedBy` and STOP.
- **A name given** → find it in `changes`. If its `blockedBy` is non-empty, print the prerequisite list (`blockedBy`) and STOP.
- **The name is not in `changes`** (archived, misspelled, or listed under `skipped`) → STOP and report which change names are available.
- **The command fails** (a dependency cycle, a project that is not initialized) → show the error and STOP.

Every STOP in this step ends the run on the spot: do NOT commit the artifacts, do NOT create the worktree. The way out of a block is the user's: land (archive) the blockers first; drop a declared prerequisite that is wrong with `speclink change depends <change-name> --on <prerequisite> --remove`. Then run this skill again.

Once a change is selected, announce: "Using change: <change-name>" and how to override (e.g., `$speclink-apply-with-worktree <other>`).

Keep the selected change's `created` and `modifiedAt` from `speclink list --json` now: creating the worktree writes the change's files anew, so inside the worktree `modifiedAt` reads as now. Step 3d of the apply body judges dormancy on the values kept here, not on the ones its own step 2 keeps. Continue to P3.

### P3. Get the change's artifacts into HEAD

A worktree is materialized from HEAD. If the change's artifacts (`speclink/changes/<change-name>/`) are not committed yet — which is the normal state right after `$speclink-propose` — the new worktree simply will not contain the change, and every later step dead-ends.

Check:

```bash
git status --porcelain -- "speclink/changes/<change-name>/"
```

- **Output empty** (artifacts already committed, unchanged) — continue to P4.
- **Output non-empty** — commit exactly that directory, nothing else:

  ```bash
  git add "speclink/changes/<change-name>"
  git commit -m "<message>"
  ```

  Write the message by the **Commit message** rule in W1 (at the end of this document), its `Change:` and `Tasks:` lines included.

  Never sweep other dirty files into this commit. If the directory cannot be committed cleanly (e.g. merge conflict markers), STOP and report.

### P3.5. Check whether progress and code have come apart

P3 commits the change's **artifacts**. Its **source changes** are a separate matter: when this change was already applied in the main folder, its task checkboxes went into HEAD just now while the code that satisfies them may still be sitting dirty in the main tree. The worktree would then carry tasks marked done with no implementation behind them.

Take the files the change touched from its evidence record and check them against the main tree:

```bash
speclink evidence show "<change-name>" --json
git status --porcelain -- <each path in that output's `files`>
```

- **`files` is empty** (no record, or no touched files) — nothing was implemented here yet. Continue to P4 silently.
- **Every listed path is clean** — the code is already in HEAD and travels with the worktree. Continue to P4 silently.
- **Any listed path is dirty** — STOP and show the user the dirty paths, then use the **AskUserQuestion tool**:
  - **先收程式碼再開 worktree**（recommended） — run `$speclink-commit <change-name>` to get this change's source into HEAD, then come back and re-run this skill.
  - **照樣繼續** — create the worktree knowing it will not contain those edits; the tasks they belong to will read as done with nothing behind them.
  - **停止** — end the run and leave everything as it is.

Do NOT create the worktree before the user has chosen.

### P4. Create or reuse the worktree

The convention is fixed — do not invent paths or branch names:

- **Branch**: `speclink/<change-name>`
- **Location**: a sibling nest beside the repo, `<repo-folder-name>.worktrees/<change-name>/`

  For a repo at `/work/speclink` and change `add-auth`, that is `/work/speclink.worktrees/add-auth/`. The nest sits *outside* the repo so it is never picked up by the repo's own tooling.

Check what already exists:

```bash
git worktree list --porcelain
git branch --list "speclink/<change-name>"
```

- **Worktree already present at that path** — reuse it and continue there. Do NOT create a second one, and do NOT remove and recreate it: it may hold work in progress.
- **Branch exists but no worktree** — attach a worktree to the existing branch:

  ```bash
  git worktree add "<repo-parent>/<repo-folder-name>.worktrees/<change-name>" "speclink/<change-name>"
  ```

- **Neither exists** — create both:

  ```bash
  git worktree add -b "speclink/<change-name>" "<repo-parent>/<repo-folder-name>.worktrees/<change-name>"
  ```

If `git worktree add` fails, report the error verbatim and STOP.

### P5. Tell the user what this costs

Print a short note before starting work:

> worktree 是一份完整的原始碼副本。相依套件與建置產物不會跟著複製過去——第一次在裡面跑測試或建置，要自己重新安裝相依並重新建置，會花上一段時間。

### P6. Work inside the worktree from here on

Every step of the apply flow below runs **inside the worktree folder**, not the main checkout:

- `cd` into the worktree, or pass it explicitly to every command.
- File reads and edits target the worktree copy.
- `speclink` verbs run with the worktree as the working directory, so task checkboxes and stamps land in that copy.

The main checkout stays untouched. Its `speclink list` will show this change with a `[worktree]` marker and reflect the worktree's task progress live — that is how the user watches parallel work from one place.

The apply body's own step 1 (**Select the change with plan**) is only a re-check here. Its plan query runs inside the worktree, and a plan run there reads only the worktree's own copy: it cannot see the progress of other worktrees, or changes archived on the main branch after this worktree was created. When the re-check's result differs from P2, the main checkout's verdict wins — do not STOP because of the re-check, and continue with the change P2 selected. Step 2 then runs as written, `speclink review prepare` and `speclink in-progress add` included: the review station needs the baseline they record.

Step 3e reads the canonical specs in the main checkout: run its `speclink show <capability> --item-type spec` there. The worktree's own copy stops at the day the worktree was created, so a change archived since then is not in it. The requirement is no longer there → treat it as a target that does not exist. Every other command of step 3e runs in the worktree.

---

以下為 apply 本體流程，於上述 worktree 資料夾內執行。

---

Implement tasks from a Speclink change.

**Input**: Optionally specify a change name (e.g., `$speclink-apply add-auth`). If omitted, check if it can be inferred from conversation context — inference only decides whether a name is given; the selection itself always goes through `speclink plan` in step 1.

**Task tracking lives in the tasks artifact only.** Its markdown checkboxes (`- [ ]` / `- [x]`) are the single source of truth for progress. Do not use any external task management system, built-in task tracker, or todo tool. When a task is done, `speclink task done` (step 7) checks its box — that is the only way to record progress.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

**Write-back: changing an artifact that already exists.** Every fix and update this skill makes to an artifact that already exists is a write-back. Read the artifact's full text with `speclink artifact cat <artifact-id> --change "<name>"` — a delta spec is `specs/<capability>`, which the `deltaSpecs` field of `speclink show <name> --json` lists as `<capability>/spec.md` — make the change on that full text, and write the whole result back with `--stdin --force`:

```bash
speclink new artifact <artifact-id> --change "<name>" --stdin --force <<'ARTIFACT_EOF'
<full updated content>
ARTIFACT_EOF
```

A delta spec is written back with `speclink new artifact spec <capability> --change "<name>" --stdin --force`. The same verbs work when the documents live in a remote store. When `new artifact` refuses a write-back with an error (for example, a task list whose tasks are all checked), stop and tell the user the message — do not edit the file instead.

**Steps**

1. **Select the change with plan**

   Always run the execution-order query first:

   ```bash
   speclink plan --json
   ```

   It returns `waves` (changes that may run in parallel), `changes` (one entry per active change with `stage`, `blockedBy` and `ready`), `next` (the first proposed change with nothing blocking it, or `null`) and `skipped` (changes whose metadata could not be parsed). If the command fails (a dependency cycle, a project that is not initialized), show the error and STOP.

   - **No name given** → take `next`. If `next` is `null`, there is nothing ready to start: list every change with its `blockedBy` and STOP — do not pick one anyway.
   - **A name given** (from the argument or from conversation context) → find it in `changes`. If its `blockedBy` is non-empty, print the prerequisite list (`blockedBy`) and STOP: do not run `speclink review prepare`, do not run `speclink in-progress add`. The way out is the user's: land (archive) the blockers first; drop a declared prerequisite that is wrong with `speclink change depends <name> --on <prerequisite> --remove`. Then run apply again.
   - **A named change that is not in `changes`** (archived, misspelled, or listed under `skipped`) → keep going; step 2's status check reports it.

   Never auto-select a change just because only one exists, and never bypass the plan because the user mentioned a change in conversation — the plan decides whether it may start.

   Always announce: "Using change: <name>" and how to override (e.g., `$speclink-apply <other>`).

2. **Check status to understand the schema**

   ```bash
   speclink status --change "<name>" --json
   ```

   - **The command fails** → show the error and STOP.
   - **The command succeeds** → read the change's entry in `speclink list --json` and keep its `created` and `modifiedAt` for step 3d: the two commands below write to the change, which moves `modifiedAt` to now. Then capture the review baseline, and mark the change as in-progress:

     ```bash
     speclink review prepare "<name>"
     speclink in-progress add "<name>"
     ```

     `review prepare` records the host-local Apply baseline (HEAD, dirty files at start) that the review station later resolves its frozen change scope against. Both are silent operations — do not show their output to the user. A stderr warning from `review prepare` (late or unavailable baseline) is fine — continue. If `speclink review prepare` fails, report the error and STOP — do NOT run `speclink in-progress add`.

   Parse the JSON to understand:
   - `schemaName`: The workflow being used (e.g., "spec-driven")
   - Which artifact contains the tasks (typically "tasks" for spec-driven, check status for others)

3. **Get apply instructions**

   ```bash
   speclink instructions apply --change "<name>" --json
   ```

   This returns:
   - Context file paths (varies by schema)
   - Progress (total, complete, remaining)
   - Task list with status
   - Dynamic instruction based on current state

   **Handle states:**
   - `state: "blocked"` (missing artifacts) → show the message, suggest using `$speclink-propose` to create the change artifacts first
   - `state: "all_done"` → congratulate, suggest archive
   - Otherwise → proceed to implementation

3b. **Preflight check**

If the apply instructions JSON includes a `preflight` field, act on its `status`:

- **`"clean"`** → silently continue — no output needed.
- **`"warnings"`** → display a brief summary, then continue automatically:
  ```
  ⚠ Preflight warnings:
  - Drifted files (modified after change was created): <list paths>
  - Change is <N> days old
  Continuing...
  ```
  Only show the lines that are relevant (skip drifted if none, skip staleness if not stale).
- **`"critical"`** → display missing files with their source artifact, then use the **AskUserQuestion tool** to ask the user:

  ```
  ⚠ Preflight: missing files detected
  - <path> (referenced in <source artifact>)
  - ...
  These files are referenced in the change artifacts but no longer exist on disk.
  ```

  Options: "Continue anyway" / "Stop". If the user chooses "Stop", end the workflow.

If the `preflight` field is absent (blocked or all_done states), skip this step.

3c. **Artifact quality check**

Run `speclink analyze <change-name> --json` to check cross-artifact consistency (Coverage, Consistency, Ambiguity, Gaps).

- **Zero findings** → silently continue.
- **Warning/Suggestion only** → display a one-line summary (e.g., "⚠ Artifact analysis: 2 warnings found") and continue automatically.
- **Critical findings** → display each Critical finding (summary + location + recommendation), then use the **AskUserQuestion tool**:
  - **Fix and continue** — fix the artifact issues with a write-back (see **Write-back** above the steps), then proceed
  - **Continue anyway** — skip fixes and start implementation
  - **Stop** — end the workflow

3d. **Drift dormancy check** (passive trigger for stale changes)

When the change is dormant, surface a drift report before tasks begin — the change is likely out-of-sync with the current codebase.

A change is dormant when the `created` of its entry in `speclink list --json` is more than 5 days ago and its `modifiedAt` is more than 3 days ago. An entry with no `modifiedAt` is judged on `created` alone — say then that the last activity cannot be read. An entry with no `created` is not dormant.

Judge on the entry step 2 kept, not on a fresh one.

- **The change is dormant** → run `speclink drift <change-name>`, display the report, then use the **AskUserQuestion tool**:
  - **Continue with apply** — proceed to tasks (recommended for Light drift)
  - **Refresh first** — pause apply, run `$speclink-ingest <change-name>` to update artifacts, then resume
  - **Stop** — end the workflow
- **It is not dormant** → silently continue, no output.

The trigger is guidance only — it does not block apply from proceeding when the user chooses to continue. Hard-blocking on dormancy would punish legitimate "I came back after a long weekend" cases.

(Threshold reasoning: AI-assisted work is daily-cadence. More than 5 days since creation and more than 3 days with no change to the change's documents point to genuine stagnation, not normal pacing. `modifiedAt` is when the documents last changed, not a commit time — read the verdict as a hint.)

3e. **Check the delta specs against the canonical specs**

A change that was archived after this one was written can have changed the same requirements. This change replaces the whole text of a requirement when it is archived, so what its deltas lack would be lost.

1. Run `speclink validate "<name>"`.
2. It passes → take each requirement under `## MODIFIED Requirements` in the deltas (`speclink artifact cat specs/<capability> --change "<name>"`) and find it in the canonical spec (`speclink show <capability> --item-type spec`). The `updated` date in its `@trace` note is on or after the `created` that step 2 kept, or the requirement has no such note, or the change has no `created` → compare the canonical text with the delta.

| What you find | What to do |
| --- | --- |
| The change has no delta specs (its entry in `speclink list --json` has no `deltaCapabilities`) | skip this step and say nothing |
| It passes, and the deltas miss nothing | continue and say nothing |
| `validate` reports that a MODIFIED requirement drops a scenario of the canonical spec | copy the scenario into the delta word for word, then report in one line which ones you added |
| The canonical text has something that the delta lacks and that does not contradict this change | add it to the delta, then report in one line which requirements you completed |
| The canonical text contradicts this change | show both wordings and ask the user which one holds. Start no task before the answer |
| `validate` reports that the target of a modification, removal or rename does not exist, or that a name to add already exists | show the error word for word, then ask: update the change first with `$speclink-ingest <change-name>`, or stop |
| `validate` still fails after you added text | show the error word for word and stop. Start no task |

Add text with a write-back (see **Write-back** above the steps), then start this check again from 1, until `validate` passes and the deltas miss nothing: a restored scenario makes `validate` pass while a sentence can still be missing. Change only the delta, never the canonical spec, and do not rename a requirement on your own. Text that this change takes out on purpose — its `BEFORE` note, a `REMOVED-SCENARIO` line or the design says so — is not missing. `validate` reports any other error → treat it like a target that does not exist.

4. **Read context files**

   Read the files listed in `contextFiles` from the apply instructions output — never assume specific file names.
   The files depend on the schema being used:
   - **spec-driven**: proposal, specs, design, tasks
   - Other schemas: follow the contextFiles from CLI output

   **Remote mode**: when the workspace is connected to a remote store, `contextFiles` points into the read-only Context Projection (`.speclink/context/`) — a local snapshot of the remote canon. Read, search, and grep it freely, but never edit projection files: a direct edit is not a remote write and the next command will reject the projection as modified. Any spec or artifact change goes through speclink verbs. If a `STALE` marker file exists at the projection root or a command reports the projection as modified, re-run `speclink instructions apply` to refresh it.

5. **Check project preferences**

   The apply instructions payload carries the effective policy toggles as the `tdd` and `audit` boolean fields — read them from the payload; do not read any config file for these.
   - **`tdd` is true** → apply TDD discipline throughout implementation:
     - For each task, write a failing test FIRST, then implement to make it pass
     - Fetch TDD instructions by running `speclink instructions --skill tdd`, then follow the Red-Green-Refactor cycle
     - For bug fixes, reproduce the bug with a failing test before fixing
   - **`audit` is true** → apply sharp-edges discipline throughout implementation:
     - When designing APIs or interfaces, evaluate through 3 adversary lenses (Scoundrel, Lazy Developer, Confused Developer)
     - When adding configuration options, verify defaults are secure and zero/empty values are safe
     - When accepting parameters, check for type confusion and silent failures
     - Fetch audit instructions by running `speclink instructions --skill audit`, follow the discipline checklist (not the standalone 3-agent workflow)

6. **Show current progress**

   Display:
   - Schema being used
   - Progress: "N/M tasks complete"
   - Remaining tasks overview
   - Dynamic instruction from CLI

7. **Implement tasks (loop until done or blocked)**

   Keep going through the pending tasks until every non-`[M]` task is done or something stops you. The stops below — an `[M]` task that blocks a code task, an unclear task, a design issue, an error — take priority over finishing the list.

   For each pending task:
   - Show which task is being worked on
   - Re-read the sections of the design and the specs that are relevant to this task's scope with `speclink artifact cat <artifact-id> --change "<name>"` (a delta spec is `specs/<capability>`) — do not rely on memory from earlier in the conversation, as context may have been compressed
   - **Read the Implementation Contract for this task before editing any source file.** If `design.md` exists and contains an `## Implementation Contract` section (or contract content under another heading the design uses), read the part of it that covers this task's scope. The contract names the observable behavior, interface or data shape, failure modes, acceptance criteria, and scope boundaries you must satisfy. Treat the contract as the durable handoff — it is what the task will be measured against, regardless of who started the change.
   - **Detect unclear or path-only tasks before writing code.** A task is unclear if it:
     - only names files to edit ("edit `foo.rs`", "update `bar.svelte`") with no behavior, contract, or verification target;
     - is vague ("handle edge cases", "wire it up", "make it work");
     - conflicts with the implementation contract (asks for behavior the contract excludes, or omits behavior the contract requires).
       When this happens, pause. Either update the artifact (design or tasks) with a write-back (see **Write-back** above the steps) so the task names a concrete behavior and verification target, or report the blocker and wait for guidance. Do not silently guess against unclear requirements.
   - Before writing code, check:
     1. **Reuse** — search adjacent modules and shared utilities for existing implementations before writing new code
     2. **Quality** — derive values from existing state instead of duplicating; use existing types and constants over new literals
     3. **Efficiency** — parallelize independent async operations; avoid unnecessary awaits; match operation scope to actual need
     4. **No Placeholders in artifacts** — if the design or spec for this task contains placeholder language (TBD, TODO, "add appropriate handling"), pause and fix the artifact first (a write-back) or flag to the user. Do not implement against vague requirements.
     5. **Examples as verification** — if the spec for this task's scope includes `##### Example:` blocks, use them as concrete test cases:
        - When TDD is enabled: derive the first failing test directly from the example's GIVEN/WHEN/THEN values
        - When TDD is not enabled: after implementing, verify the code handles the example's input→output correctly
        - When you write tests for an example table, make them parameterized — one test per row
          Do not invent additional test values beyond what the spec examples provide without reason. The examples ARE the agreed specification.
   - Make the code changes required
   - Keep changes minimal and focused
   - **Verify before marking done** — re-read the task description (`speclink artifact cat tasks --change "<name>"`) AND the relevant Implementation Contract content of the design (`speclink artifact cat design --change "<name>"`). For each requirement stated in the task description and each contract item that covers this task's scope, confirm it is addressed by your changes. Confirm the verification target named by the task (test name, CLI invocation, analyzer check, or manual assertion) actually passes. If any contract item, task requirement, or verification target is missing or failing, implement/fix it now. Do not mark the task complete until every part of the description is covered and the contract for this task is satisfied.
   - Mark task complete right away by running: `speclink task done --change "<name>" <task-id>`
     This command marks the checkbox in tasks.md AND records which files were modified for this task.
   - **Check off an `[M]` task only on the user's word.** A task whose description carries the `[M]` prefix is manual work the user performs by hand — not only manual testing, but anything you cannot do yourself: accepting a result by operating the product, creating an account on an external service, placing a key. You cannot observe the outcome, so you never decide on your own that it is done, whatever signs of it you see.
     - The user asks you to check it off, or says that it is done → run `speclink task done` for the task the user means, and for no other `[M]` task. When you cannot tell which task they mean, ask first and check none until they answer. That command also records the uncommitted files that the record does not hold yet, so tell the user which files it added to this change (that task's entry in `speclink evidence show "<name>" --json`).
     - The user has not said so → leave it unchecked and move on — unless a code task depends on it, which is the next point's blocked case.

     Once every non-`[M]` task is checked, apply is finished: report completion, name the `[M]` tasks left for the user, tell them that you check a task off once they say it is done, and say that the quality stations (`$speclink-review`, `$speclink-verify`, or `$speclink-quality` for both) can run now while archive waits for the manual runs.
   - **A code task blocked by an open `[M]` task stops you.** Some manual tasks come first, not last — the external account has to exist before the code that calls it can be written. When implementing a code task requires an unchecked `[M]` task to be done, stop and ask the user to complete that manual task. Until they say that it is done, neither check it off nor work around it; once they do, check it off with `speclink task done` and continue with the code task.
   - If a task was checked by mistake or its implementation is rolled back, run: `speclink task undone --change "<name>" <task-id>`
     Do not edit tasks.md directly to uncheck a task.
   - Continue to next task

   **Pause and wait for guidance when:**
   - The task is unclear → ask for clarification
   - Implementation reveals a design issue → suggest updating artifacts
   - An error or blocker comes up → report it
   - The user interrupts

   **Started the wrong change?**

   If apply was run against the wrong change (or a change was marked
   in-progress by mistake), revert it to proposed:

   ```bash
   speclink in-progress remove "<name>"
   ```

   The verb succeeds only when the change carries zero work traces; with
   traces present it refuses and lists the evidence. Two ways out:

   - Checked tasks: uncheck them with `speclink task undone`, then retry
   - Touched records: the listed files may mix content from other changes —
     judge and clean them up case by case (there is no force flag and no
     mechanical cleanup), then ask the user how to proceed

   Unlike `in-progress add`, an unknown change name errors loudly — check the
   name with `speclink list` if it reports not found.

8. **Final check**

   After the last code task, re-run:

   ```bash
   speclink instructions apply --change "<name>" --json
   ```

   Read `progress.codeRemaining`:
   - **0** → the implementation is complete. An unchecked `[M]` task keeps `state` at `ready`; leave that task to the user (step 7).
   - **Above 0** → do the remaining code tasks, then run this check again.

9. **On completion or pause, show status**

   Display:
   - Tasks completed this session
   - Overall progress: "N/M tasks complete"
   - All done → suggest archive
   - Only `[M]` tasks left → name them and say that archive waits for them; do not suggest archive yet
   - Paused → explain why and wait for guidance

**Output During Implementation**

```
## Implementing: <change-name> (schema: <schema-name>)

Working on task 3/7: <task description>
[...implementation happening...]
✓ Task complete

Working on task 4/7: <task description>
[...implementation happening...]
✓ Task complete
```

**Output On Completion**

```
## Implementation Complete

**Change:** <change-name>
**Schema:** <schema-name>
**Progress:** 7/7 tasks complete ✓

### Completed This Session
- [x] Task 1
- [x] Task 2
...

All tasks complete! Quality stations are optional: `$speclink-review` ∥ `$speclink-verify`, or `$speclink-quality`.
Skipping them is fine — archive directly with `$speclink-archive`, or do archive + commit
in one step via `$speclink-commit` ("Archive first, then commit together").
(Inside a linked worktree: do not archive — commit there and hand off to `$speclink-worktree-merge`.)
```

With `[M]` tasks left, **Progress** shows the real count (for example, 6/7), and the closing lines name those tasks and say that archive waits for them, in place of the offer to archive.

**Output On Pause (Issue Encountered)**

```
## Implementation Paused

**Change:** <change-name>
**Schema:** <schema-name>
**Progress:** 4/7 tasks complete

### Issue Encountered
<description of the issue>

**Options:**
1. <option 1>
2. <option 2>
3. Other approach

What would you like to do?
```

---

## Rationalization Table

| What You're Thinking                                               | What You Should Do                                                                                                                            |
| ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| "This task looks done, I'll mark it complete"                      | Re-read the task description first. Check whether your diff covers every part of it. A part is not covered → do not check the task off; finish that part first |
| "This task is trivial, I don't need to re-read the design"         | Re-read. Compressed context loses details                                                                                                     |
| "I already know how this works, skip the code search"              | Search anyway. Someone may have added a utility since you last looked                                                                         |
| "The test is obvious, I'll add it after implementation"            | If TDD is enabled, test first. If not, confirm the behavior before marking done, and write a test when the task or the design names one       |
| "This is just a small refactor, no test needed"                    | Small refactors are how regressions sneak in. Run the existing tests that cover what you changed                                              |
| "The artifact says X but Y makes more sense"                       | Pause and suggest updating the artifact. Don't silently deviate                                                                               |
| "I'll fix this other thing I noticed while I'm here"               | Finish current task first. Address the other thing separately                                                                                 |
| "The example values are just illustrations, I'll pick better ones" | Use the spec example values exactly. They were chosen deliberately                                                                            |

**Guardrails**

Check these before you show the final status:

- [ ] The context files came from the apply instructions output and were read before the first task (step 4).
- [ ] Every finished task was checked with `speclink task done` right away; no external task tracker was used.
- [ ] Every `[M]` task that was checked is one the user asked for or said was done, and a code task blocked by an open `[M]` task stopped the run (step 7).
- [ ] Code changes stayed minimal and scoped to each task; ambiguity, design issues and errors paused the run instead of a guess (step 7).

**Fluid Workflow Integration**

This skill supports the "actions on a change" model:

- **Can be invoked anytime**: Before all artifacts are done (if tasks exist), after partial implementation, interleaved with other actions
- **Allows artifact updates**: If implementation reveals design issues, suggest updating artifacts - not phase-locked, work fluidly

## Next steps

Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next.

- Every non-`[M]` task is checked → the quality stations are optional and the user's call: `$speclink-review` (craft quality) ∥ `$speclink-verify` (spec compliance), or `$speclink-quality` to run both in order; each station hands off to archive when its stamp lands
- Skipping the quality stations is equally valid → go straight to `$speclink-archive <change-name>`, or take the one-step path: `$speclink-commit <change-name>` and pick its "Archive first, then commit together" option
- Only `[M]` tasks remain → the quality stations can still run now, but archiving waits until the user has done the manual work by hand
- Requirements changed mid-work → `$speclink-ingest <change-name>`, then come back to apply

---

## Worktree wrap-up

Once the apply flow above has finished (all code tasks complete, or the user stopped you at a good point), do these — still **inside the worktree**.

The apply body's own **Next steps** section does not apply here — this worktree flow replaces it with the edges in **Next steps** at the end of this document.

### W1. Commit the change in the worktree

Complete the evidence record first. `speclink task done` records the files that are uncommitted at the moment it runs, so a file changed after the last check-off is not in the record: the commit below would leave it out, and the first quality round would not see it.

1. Delete the scratch files you made yourself.
2. Compare the uncommitted files with the record's `files`:

   ```bash
   git -c core.quotepath=false status --porcelain --untracked-files=all
   speclink evidence show "<change-name>" --json
   ```

   Leave out every file in the spec folder. Leave out the files that `speclink task done` never records: the `.gitignore` in the project root, and everything under `.claude/`, `.agents/`, `.cursor/`, `.gemini/` and `.speclink/`. For a renamed file (`old -> new`), compare the new path only.

   A file is **missing** when a finished task of this change changed it and `files` does not list it. A file that only an unfinished task changed is not missing: that task's own `speclink task done` records it.
3. Act on the result:

   - **No file is missing** → commit. Leave files that are not this change's as they are.
   - **Files are missing, and every other compared file is this change's** → re-check one finished code task that the missing files relate to, with the two commands below. One task is enough: `speclink task done` records every compared file that the record does not hold yet. Then read `files` again and commit only when it lists every missing file.
   - **Files are missing, and other compared files are not this change's** → do not re-check a task: `speclink task done` would record those files too. List the files that are not this change's, stop, and ask the user what to do with them.

   ```bash
   speclink task undone --change "<change-name>" <task-id>
   speclink task done --change "<change-name>" <task-id>
   ```

Then commit.

Follow the `$speclink-commit` skill's attribution convention: stage only the files belonging to this change (its artifacts under `speclink/changes/<change-name>/` plus the source files that `speclink evidence show "<change-name>" --json` lists in `files`), and leave unrelated dirty files alone.

Stage with them the files that `speclink task done` never records and that a finished task of this change changed (regenerated skill files, for example). Name them to the user in the hand-off, because the record does not hold them. A file of that kind that no finished task changed, such as a tool's local settings, stays as it is.

**Commit message** — the same rule as in the `$speclink-commit` skill:

- **Subject**: check the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`). They state a commit convention → write the subject in its format and its language, from the summary: the first sentence of the proposal's Why section (Problem or Summary when Why is absent). They state none, or nothing that says how a subject looks (for example, only "write clear messages") → `speclink(<change-name>): <summary>`. Do not infer a convention from past commits: they can mix formats.
- **Body**: the body that the convention asks for, if any, then these fixed lines, whatever the subject looks like, so a later search for the change finds the commit: `Change: <change-name>` and `Tasks: <completed>/<total> complete`. Task progress is the change's `completedTasks` and `totalTasks` in `speclink list --json`.

The commit lands on branch `speclink/<change-name>` inside the worktree. Nothing reaches the main branch yet.

### W2. Catch up with the main branch, then reset the quality starting point

Rebasing now means a stamp landed in this worktree covers the content as it will be after the merge, and the later merge is a fast-forward that keeps the stamp fresh. Do it only while neither quality station has a ticket — a ticket means the stations are already running, and a rebase in the middle of their loop would move the ground under them:

```bash
speclink review show "<change-name>" --json
speclink verify show "<change-name>" --json
```

Both report that no ticket exists → continue. Either one shows a ticket → skip this whole step and say so.

1. Find the main checkout's path in `git worktree list --porcelain` (its first entry), then the branch it is on:

   ```bash
   git -C <main-checkout> branch --show-current
   ```

   A `speclink/*` branch or empty output (detached HEAD) → skip the rest of this step and tell the user why.

2. Record that branch's current commit, then replay this worktree's branch onto it:

   ```bash
   git -C <main-checkout> rev-parse HEAD
   git rebase "<recorded-commit>"
   ```

   - **Conflicts** → do not resolve them. Run `git rebase --abort` (the branch returns exactly as it was), report the conflicting files, and skip the reset below: the branch did not change, so its old starting point still holds.
   - **Git refuses for another reason** (for example, uncommitted files) → report git's message and skip the reset below.

3. The rebase succeeded → move the quality stations' starting point to the recorded commit:

   ```bash
   speclink review prepare "<change-name>" --base "<recorded-commit>"
   ```

   If it fails, report its error and the recorded commit. The branch now sits on the recorded commit while the starting point still names the old fork point, so a quality round run now would count the main branch's own changes as this change's. Rerun that one line once the cause is cleared, before any quality station runs.

A stamp can still go stale if the main branch changes the same files again while the stations run.

### W3. Stop here — do not merge, do not remove the worktree

This skill's job ends at the commit. Explicitly:

- **Do NOT** merge `speclink/<change-name>` back into the main branch.
- **Do NOT** run `git worktree remove`, and do NOT delete the branch.
- **Do NOT** switch the main checkout to another branch or touch it in any way.

Merging is a separate, human-triggered step: it needs a clean main tree, and `$speclink-worktree-merge` resolves its conflicts and checks the stamps. Leaving the worktree in place also means the main checkout's `speclink list` keeps showing this change with its `[worktree]` marker until the merge happens.

### W4. Hand off

Pick the path by the change's state: unchecked `[M]` manual tasks show in `speclink instructions apply --change "<change-name>" --json` as `remaining` above `codeRemaining`.

- **No unchecked `[M]` task** — tell the user, plainly:

  > 這個 change 已在 worktree 內完成並提交，尚未合併回主分支。
  >
  > 建議在這個 worktree 內跑品質關卡——`$speclink-review`（工藝品質）∥ `$speclink-verify`（規格符合度），或 `$speclink-quality`（兩站合跑），是否要跑由你決定。蓋章會寫進 change 的 meta，記得補一次提交，再執行 `$speclink-worktree-merge <change-name>` 收尾。
  >
  > 想在蓋章前先看到 CI 結果的話，改走另一條路：先執行 `$speclink-worktree-merge <change-name>` 合併，再到主 checkout 跑品質關卡——worktree 分支只在本機、從不 push，CI 看不到它；合併時品質關卡的起點會一起承接到主 checkout。

- **Unchecked `[M]` tasks remain** — tell the user, plainly:

  > 這個 change 已在 worktree 內完成並提交，尚未合併回主分支，還有手動任務沒做。
  >
  > 建議先執行 `$speclink-worktree-merge <change-name>`——它會檢查主樹是否乾淨、把分支合併回去、把品質關卡的起點承接到主 checkout，成功後移除 worktree 並刪掉分支。之後在主 checkout 跑品質關卡——`$speclink-review`（工藝品質）∥ `$speclink-verify`（規格符合度），或 `$speclink-quality`（兩站合跑），是否要跑由你決定——做完手動任務再封存。

Report alongside it: the worktree path, the branch name, the tasks completed this session, whether W2 rebased or why it skipped, and the committed files that the record does not hold (W1).

### Wrap-up check

Check these before you hand off:

- [ ] The evidence record listed every compared file that a finished task changed before the commit was made; files of another change next to a missing file stopped the run for the user's decision (W1).
- [ ] The commit in the worktree holds only this change's artifacts and evidence-recorded source files, plus this change's files that `speclink task done` never records (W1).
- [ ] W2 rebased only while neither station had a ticket; a conflict was aborted, never resolved; a successful rebase was followed by `speclink review prepare --base` (W2).
- [ ] Nothing was merged, no worktree or branch was removed, and the main checkout was not touched (W3).
- [ ] The hand-off names the worktree path, the branch and the tasks completed, takes the path the manual tasks call for, and lists review, verify and quality as the entries next to `$speclink-worktree-merge` (W4).

## Next steps

Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next.

- No unchecked `[M]` task → the quality stations here in the worktree: `$speclink-review` ∥ `$speclink-verify`, or `$speclink-quality` for both; commit the stamps, then `$speclink-worktree-merge <change-name>`
- Unchecked `[M]` tasks remain, or the user wants CI results before stamping (the worktree branch is local only, so CI never sees it) → `$speclink-worktree-merge <change-name>` first, then the quality stations and the manual tasks in the main checkout, then archive
- Requirements changed mid-work → `$speclink-ingest <change-name>` inside this worktree, then resume apply here
