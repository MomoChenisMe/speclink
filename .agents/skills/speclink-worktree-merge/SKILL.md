---
name: speclink-worktree-merge
description: "Use when a worktree change is committed and ready to land — merges the branch back into the main branch, then cleans the worktree up."
license: MIT
compatibility: Requires speclink CLI.
metadata:
  author: speclink
  version: "v1.74.0"
  generatedBy: "Speclink"
---

**Conversation language**: write to the user in the language they use with you — progress updates, questions, and summaries. This skill is written in English, and its example messages show structure, not language: translate their prose, and keep commands, file paths, code, and fixed tokens (severity labels, status words) as they are. When a step sets the language of its own output — a document, a report, or the way it presents results and asks about them (for example through `locale`) — that step decides for that output. When you edit a document that already exists and no step sets its language, keep the language it is written in. When you run in a forked context that cannot see the conversation, use the language of the request you were given.

**Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

Merge a finished Speclink worktree branch back into the main branch, then clean up.

This is the wrap-up half of `$speclink-apply-with-worktree`. That skill stops right after committing inside the worktree; this one takes it from there. It is **human-triggered**: merging is a decision. Everything that can fail — the rebase, its conflicts, the tests, the check of the stamps — happens on the branch, inside the worktree. The main branch receives the finished result or nothing.

**Input**: Optionally specify a change name (e.g., `$speclink-worktree-merge add-auth`). If omitted, run `git worktree list --porcelain` and offer the `speclink/*` branches found. If more than one is a candidate you MUST ask which one and wait for the answer — never guess.

**Prerequisites**: This skill requires `git` and the `speclink` CLI. Run `git --version`. If git is not available, report it and STOP. The merge and the cleanup are driven from the **main checkout**. The steps before them act on the worktree: reach it with `git -C <worktree-path>`, and run the build, the tests and the `speclink` commands of steps 3 to 5 with the worktree as the working directory.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

**Steps**

1. **Identify the worktree**

   ```bash
   git worktree list --porcelain
   ```

   Find the entry whose branch is `speclink/<change-name>`. If there is none, STOP and tell the user no worktree exists for that change — nothing to merge.

   Announce: "Merging worktree for change: <name>" plus the worktree path and branch.

2. **Preflight — all three conditions must hold**

   Check which branch the main checkout is on:

   ```bash
   git -C <main-checkout> branch --show-current
   ```

   - **A `speclink/*` branch, or empty output (detached HEAD)** — STOP. The main checkout is parked somewhere a merge must never land; tell the user to switch it back to the main branch first. Do **NOT** switch branches on their behalf.
   - **Anything else** — that branch is the merge target. Announce it (it appears again in step 4 and in the success output), so a wrong destination is visible BEFORE the merge, not after.

   Check the main checkout's working tree:

   ```bash
   git -C <main-checkout> status --porcelain
   ```

   Check the worktree's:

   ```bash
   git -C <worktree-path> status --porcelain
   ```

   - **Main tree not clean** (any uncommitted change) — STOP. List the dirty files and tell the user to commit or stash them first. Do **NOT** stash on their behalf. Do **NOT** commit their unrelated work for them.
   - **Worktree not fully committed** (any uncommitted change) — STOP. List the dirty files and tell the user the change's work must be committed inside the worktree first (`$speclink-apply-with-worktree` does this at its wrap-up). Do **NOT** commit on their behalf.

     One exception: the only uncommitted files are the two tickets of the quality stations, and the ref of step 3 is there. An interrupted recheck left them; go on, step 3 clears them.

   Only when all three hold, continue.

3. **Record both starting points**

   Before anything moves, record two commits — the **pre-merge HEAD** of the main checkout and the branch's own commit:

   ```bash
   git -C <main-checkout> rev-parse HEAD
   git -C <worktree-path> rev-parse HEAD
   ```

   The rebase rewrites the branch, so keep the branch's commit in a local ref. It lets a run that stops halfway go on later, and it is the way back to the state before the rebase. First look whether it is there:

   ```bash
   git -C <worktree-path> rev-parse --verify --quiet "refs/speclink/pre-merge/<change-name>"
   ```

   - **The ref is not there** → make it; the branch's commit is the **stamped commit** of the steps below:

     ```bash
     git -C <worktree-path> update-ref "refs/speclink/pre-merge/<change-name>" "<branch-commit>"
     ```

   - **The ref is there already** → an earlier merge of this change did not finish. The commit it names is the stamped commit; do not overwrite it.

   The ref stays on this machine: never push it.

   Then list what each side changed since the fork point, the spec folder left out:

   ```bash
   git -C <worktree-path> merge-base "<stamped-commit>" "<pre-merge-HEAD>"
   git -C <worktree-path> diff --name-only --no-renames "<fork-point>" "<stamped-commit>"
   git -C <worktree-path> diff --name-only --no-renames "<fork-point>" "<pre-merge-HEAD>"
   ```

   When the ref was there already, nobody knows any more which files had a conflict in the earlier run.
   So the recheck list starts with every file on both lists; otherwise it starts empty.

   Last, find out which stations have a stamp and which have a ticket. `speclink show "<change-name>" --json` gives the state of `review` and of `verify`: `stamped` is a stamp with no ticket, `inProgress` is a ticket.

   A station that is `inProgress` can have a stamp as well. The data file of the change on the last commit tells: `git -C <worktree-path> show "HEAD:./speclink/changes/<change-name>/.meta.yaml"` has the line `reviewed_at:` for the review station, `verified_at:` for the verify station.

   A station has both a stamp and a ticket:

   - **The ref was there → an interrupted recheck left the ticket.** Discard it with `speclink review discard "<change-name>"` or `speclink verify discard "<change-name>"`; when git tracked the ticket, commit its removal. Step 5 starts the recheck from the beginning.
   - **The ref was not there → stop.** Ask the user to finish that station or to discard its ticket first, delete the ref this run made, and change nothing else.

4. **Rebase inside the worktree**

   `speclink/*` branches are local and never pushed, so rewriting their history costs nothing. Replaying the branch onto the target first lets the merge be a fast-forward, which keeps the main branch a straight line. Replay it onto the target branch verified in step 2:

   ```bash
   git -C <worktree-path> rebase "<target-branch>"
   ```

   No conflict → go on with step 5.

   **A conflict is yours to resolve, here in the worktree.** Do not resolve a conflict in the main checkout, and do not hand it to the user, except for the one case below. For each file:

   1. Learn what each side wants: this change's proposal (`speclink artifact cat proposal --change "<change-name>"`) and delta specs (`speclink artifact cat specs/<capability> --change "<change-name>"`), and the commits of the target branch that changed the file (`git -C <worktree-path> log -p "<fork-point>..<pre-merge-HEAD>" -- "<file>"`).
   2. Both edits can stand → keep both in full. Entries added to a list, imports, and text added at the end of a file are of this kind.
   3. A file that a command generates, for example a snapshot or a lock file → run the project's command again; do not join it by hand.
   4. When no conflict marker is left, look for the four problems that git does not report: a name that one side renamed or removed while the other side still uses it; a function whose parameters changed; a definition that is there twice; a version number that both sides raised.

   Then stage the files and go on with `git -C <worktree-path> -c core.editor=true rebase --continue`, which keeps the commit message and opens no editor. The next commit can bring its own conflict: resolve it the same way.

   After the last commit is replayed:

   1. Build the project and run the affected tests. Pick the tests by the three rules of the **Verification gate** in `$speclink-review`.
   2. Tell the user, file by file, what each side wanted and how you resolved it.

   **The one case for the user**: the two sides ask for opposite things of the same behavior, and both cannot stand. Pause, show what each side asks for and the way you recommend, and ask (see **Asking the user**); one option is to give up the merge. The user gives it up → `git -C <worktree-path> rebase --abort` puts the branch back on its commit from before the rebase. Delete the ref when this run made it, and stop.

   **You cannot get the build or a test green → stop.** Report the failing command, the files and the stamped commit, which is the branch as it was before the rebase. The main checkout was not touched, and a rerun of this skill goes on from here.

5. **Check the stamps before the merge**

   No station has a stamp → skip this step.

   A stamp holds the content of the files it covers, and the rebase can have changed them. This step finds out whether the stamps still hold for the merged content, and has the files checked again where they do not:

   1. **Tests.** The rebase had no conflict, and a file is on both lists of step 3 → build the project and run the affected tests, as after a conflict. You cannot get them green → stop as step 4 says.
   2. **Recheck.** The recheck list is what step 3 started it with, plus every file that had a conflict and every file you changed to get the tests green. The list is empty → go on with 3.
      - A file you changed that `files` of `speclink evidence show "<change-name>" --json` does not list is outside what the stations can see. Before you commit it, let the record take it in: `speclink task undone --change "<change-name>" <task-id>`, then `speclink task done --change "<change-name>" <task-id>`, for one finished code task it relates to.
      - Commit the edits in the worktree.
      - Both stations have a stamp → run `$speclink-quality`. Only one station has a stamp → run `speclink review prepare "<change-name>" --base "<pre-merge-HEAD>"`, then that station, `$speclink-review` or `$speclink-verify`; when the command fails, report its message word for word and stop. Call it as a **merge recheck** and give it the pre-merge HEAD and the recheck list. This call is a step of this skill, not a hand-off: when it comes back clean, commit the edits its fixes made, the tickets left out, and go on with 3.
      - The user stops at a must-fix finding → list every must-fix finding that is left, word for word, discard the tickets of the recheck (`speclink review discard "<change-name>"`, `speclink verify discard "<change-name>"`), and stop. Do not merge. The stamps stay as they were.
   3. **Carry the stamps over.** Run this in the worktree:

      ```bash
      speclink review carry "<change-name>" --base "<pre-merge-HEAD>" --stamped "<stamped-commit>" --json
      ```

      - **`unchanged`** (exit 0) → the stamps still hold and nothing was written. Go on with step 6.
      - **`carried`** (exit 0) → the stamps now hold for the merged content, and the tickets of the recheck are used up. In the worktree, commit the change of the stamps; the message follows the rule of `$speclink-commit`. Go on with step 6.
      - **`needsRecheck`** (exit 1) → add the files with the status `changed` to the recheck list, discard the tickets of an earlier recheck, and go back to 2.

      The command refuses, with a message and no JSON:

      - **It names a file that is not committed** → commit it in the worktree, and run the command again.
      - **It says that the stamped commit does not have the stamped content. The ref was there when this run started** → the stations landed new stamps after the earlier run. Move the ref to the branch's commit that step 3 recorded, take that commit as the stamped commit, and run the command once more.
      - **Any other refusal** → report the message word for word. Discard the tickets of the recheck, take the stamps as no longer valid and go on with the merge; step 8 recommends the quality stations in the main checkout.

6. **Fast-forward the main branch**

   ```bash
   git -C <main-checkout> merge --ff-only "speclink/<change-name>"
   ```

   This is the only way the branch lands: it leaves no merge node, and the main branch gets exactly the content that was tested and checked.

   Git refuses → compare the main checkout's HEAD with the pre-merge HEAD:

   - **It moved**: another change got there first. Move the ref to the branch's current commit, whose content is checked:

     ```bash
     git -C <worktree-path> update-ref "refs/speclink/pre-merge/<change-name>" "speclink/<change-name>"
     ```

     Then go back to step 3 with a new pre-merge HEAD. In that redo, the ref is the one this run just moved: take its commit as the stamped commit, and start the recheck list empty. The second refusal ends the run: say that the main branch keeps moving, and that a rerun goes on from here.
   - **It did not move** → report git's message and stop.

7. **Report the landing, carry the quality baseline over, then clean up**

   After a successful merge the target branch's HEAD is where this change's code landed. Record it first. Take the commit from `git -C <main-checkout> rev-parse HEAD` and pass it, from the main checkout:

   ```bash
   speclink change landed "<change-name>" --commit "<commit>" --branch "speclink/<change-name>"
   ```

   When the verb is refused (for example, a Server that has no such route), tell the user its message and go on with the rest of this step. The merge stays as it is: do not revert it.

   The report is recorded in the change's own data file, so the main checkout has that one modified file from here on. Leave it uncommitted and name it in the hand-off: it goes into this change's next commit.

   Then, before the worktree is removed, run this from the main checkout:

   ```bash
   speclink review prepare "<change-name>" --base "<pre-merge-HEAD>" --from "<worktree-path>"
   ```

   It writes the quality stations' Apply baseline in the main checkout and carries over both stations' snapshots from the worktree, so `$speclink-review`, `$speclink-verify` and `$speclink-quality` work in the main checkout with no `--base` from the user. From the pre-merge HEAD to the merged HEAD is exactly what this change brought in, conflict resolutions included. If the command fails, report its error and stop here: do not remove the worktree — the snapshots still live there. The merge has already landed, so the way back is not this skill: once the cause is cleared (an open ticket stamped or discarded, a failed copy retried), run that same `speclink review prepare` line again with the last pre-merge HEAD step 3 recorded, then run the cleanup below. A second run of this skill would record the merged HEAD as the pre-merge HEAD, and the baseline would then hide every change this merge brought in.

   Then remove the worktree, delete the branch, and delete the ref of step 3:

   ```bash
   git -C <main-checkout> worktree remove "<worktree-path>"
   git -C <main-checkout> branch -d "speclink/<change-name>"
   git -C <main-checkout> update-ref -d "refs/speclink/pre-merge/<change-name>"
   ```

   If `worktree remove` refuses because the worktree is dirty, do NOT force it — report what is uncommitted there and STOP. If `branch -d` refuses, report it and STOP: an unmerged commit means step 6 did not carry everything.

   After removal the main checkout's `speclink list` no longer shows the `[worktree]` marker for this change, and its task counts read from the main copy again.

8. **Confirm and hand off**

   Tell the user the wrap-up is done: the branch is merged, what became of the stamps, the landing is reported (or its refusal message), the quality baseline is carried over, the worktree is removed, and the branch is deleted. Then hand off by the change's state. `speclink show "<change-name>" --json` gives the state of both stations (`stamped` is a stamp), and `speclink instructions apply --change "<change-name>" --json` the manual tasks (`remaining` above `codeRemaining` means unchecked `[M]` tasks).

   - **The stamps still hold, and no `[M]` task is open**:

     > 這個 change 已合併回主分支，品質關卡的章仍然有效。下一步是在主 checkout `$speclink-archive` 封存。

   - **The quality stations have not run, and no `[M]` task is open**:

     > 這個 change 已合併回主分支，品質關卡的起點已承接到主 checkout。要跑的話直接在這裡執行 `$speclink-review`（工藝品質）∥ `$speclink-verify`（規格符合度），或 `$speclink-quality`（兩站合跑），是否要跑由你決定；之後 `$speclink-archive` 封存。

   - **The stamps were not carried over** (step 5 ended in a refusal):

     > 這個 change 已合併回主分支，但原本的章沒有沿用：<step 5 的拒絕訊息>。封存前要在這裡重跑有章的品質關卡：`$speclink-review` ∥ `$speclink-verify`，或 `$speclink-quality`。

   - **Unchecked `[M]` manual tasks remain**:

     > 這個 change 已合併回主分支，還有手動任務沒做：<任務清單>。做完並勾選之後，`$speclink-archive` 封存。

     No stamp holds → put the quality stations before the manual tasks, in the main checkout: 先在這裡執行 `$speclink-review` ∥ `$speclink-verify`，或 `$speclink-quality`。

**Output On Success**

```
## Worktree merged

**Change:** <change-name>
**Branch:** speclink/<change-name> → <main-branch> ✓
**Conflicts:** none — or each file with how it was resolved
**Stamps:** still valid / carried over / not carried over: <message> / none
**Landing reported:** ✓ — or the verb's refusal message
**Quality baseline:** carried over to the main checkout ✓
**Worktree:** <path> (removed)
**Branch deleted:** ✓

接下來：<step 6 的交棒——品質關卡已跑完→主 checkout $speclink-archive；未跑→直接在主 checkout 跑品質關卡再封存；有未勾手動任務→主 checkout 跑品質關卡、完成手動任務後封存>
```

**Output On Stop**

```
## Merge stopped

**Change:** <change-name>
**Reason:** <preflight failure, contradicting sides, failing tests, a must-fix finding of the recheck, a main branch that keeps moving, or baseline carry failed after the merge landed>

<dirty file list, both sides' demands, the failing command, the findings left, or the prepare error verbatim>
**Main branch:** unchanged — or landed, when the baseline carry failed
**Branch before the rebase:** <stamped commit>

**What you need to do:**
<the specific action — commit/stash in the main tree, commit in the worktree, decide between the two sides, fix what is left in the worktree, commit it and rerun this skill, or clear the prepare error and rerun that one prepare line with the recorded pre-merge HEAD <sha>, then the cleanup>
```

**Guardrails**

Check these before you report:

- [ ] Never stash or commit on the user's behalf — in the main checkout or in the worktree (step 2)
- [ ] The branch landed as a fast-forward only, and the main branch has no merge node (step 6)
- [ ] The main checkout was not touched before the check of the stamps and the tests passed (steps 3 to 5)
- [ ] Every conflict was resolved in the worktree and explained file by file; only contradicting demands went to the user (step 4)
- [ ] Never force-remove a worktree that still has uncommitted work (step 7)
- [ ] Both starting points were recorded before the rebase; the worktree was removed only after `speclink review prepare --base --from` succeeded, and the ref of step 3 after it (steps 3 and 7)
- [ ] Never merge a change whose worktree you did not verify is fully committed (step 2)

## Next steps

Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next.

- The stamps still hold → `$speclink-archive <change-name>` **from the main checkout** — archiving inside a linked worktree is refused by the engine
- The quality stations have not run, or the stamps were not carried over → run them in the main checkout, where step 7 carried their baseline over: `$speclink-review` ∥ `$speclink-verify`, or `$speclink-quality` for both; then `$speclink-archive <change-name>`
- Unchecked `[M]` manual tasks remain → the manual tasks, then `$speclink-archive <change-name>`; no stamp holds → the quality stations in the main checkout first
