Merge a finished Speclink worktree branch back into the main branch, then clean up.

This is the wrap-up half of `/speclink:apply-with-worktree`. That skill stops right after committing inside the worktree; this one takes it from there. It is **human-triggered**: merging is a decision. Everything that can fail — the rebase, its conflicts, the tests, the check of the stamps — happens on the branch, inside the worktree. The main branch receives the finished result or nothing.

**Input**: Optionally specify a change name (e.g., `/speclink:worktree-merge add-auth`). If omitted, run `git worktree list --porcelain` and offer the `speclink/*` branches found. If more than one is a candidate you MUST ask which one and wait for the answer — never guess.

**Prerequisites**: This skill requires `git` and the `speclink` CLI. Run `git --version`. If git is not available, report it and STOP. The merge and the cleanup are driven from the **main checkout**. The steps before them act on the worktree: reach it with `git -C <worktree-path>`, and run the build, the tests and the `speclink` commands of steps 3 to 5 with the worktree as the working directory.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

**Steps**

1. **Identify the worktree, and see where an earlier run stopped**

   ```bash
   git worktree list --porcelain
   ```

   Find the entry whose branch is `speclink/<change-name>`. An entry in the middle of a rebase says `detached` and names no branch. To see whether it is this change's, print the path of the file that holds the branch name, and read that file:

   ```bash
   git -C <entry-path> rev-parse --path-format=absolute --git-path rebase-merge/head-name
   ```

   The entry is this change's when the file holds `refs/heads/speclink/<change-name>`. There is no such file → look for `rebase-apply/head-name` in the same way.

   This skill keeps its progress in local refs. List those of this change:

   ```bash
   git -C <main-checkout> for-each-ref --format="%(refname) %(objectname)" "refs/speclink/*/<change-name>"
   ```

   | Ref | What it says |
   | --- | --- |
   | `refs/speclink/pre-merge/<change-name>` | A merge of this change did not finish. The commit is the branch as it was before the rebase. |
   | `refs/speclink/merge-onto/<change-name>` | Step 6 tried the fast-forward. The commit is the pre-merge HEAD of that try. |
   | `refs/speclink/recheck/<change-name>` | The open tickets belong to the recheck of step 5. |

   The refs stay on this machine: never push them.

   The `merge-onto` ref is there and the branch still exists → first see whether that fast-forward happened. `git -C <main-checkout> merge-base "speclink/<change-name>" HEAD` prints the commit where the branch and the main branch part:

   - It is the commit in the ref → the fast-forward never happened: delete the ref with `git -C <main-checkout> update-ref -d "refs/speclink/merge-onto/<change-name>"`.
   - It is another commit → the branch landed: keep the ref. It names the start of the whole change, which step 7 needs, also when the branch got new commits after it landed.

   Then, whatever the comparison said, take the first case that applies:

   - **The `merge-onto` ref is still there, and the main branch has every commit of the change**: `git -C <main-checkout> merge-base --is-ancestor "speclink/<change-name>" HEAD` ends with exit code 0, or the branch is gone → the earlier run stopped during the cleanup. The commit in the ref is the pre-merge HEAD. Skip steps 2 to 6, and do what is left of step 7: leave out every line whose worktree or branch is gone.
   - **No entry is this change's** → STOP and tell the user no worktree exists for that change — nothing to merge.
   - **The entry is in the middle of a rebase, and the `pre-merge` ref is there** → the earlier run stopped at a conflict. Finish that rebase first, by the rules for a conflict in step 4; the pre-merge HEAD of that rebase is in the file `onto` beside `head-name`. Then go on with step 2.
   - **The entry is in the middle of a rebase, and the `pre-merge` ref is not there** → stop. This skill did not start that rebase: ask the user to finish it or to abort it.
   - **None of these** → go on with step 2.

   Announce: "Merging worktree for change: <name>" plus the worktree path and branch, and where the earlier run stopped, if there was one.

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
   - **Worktree not fully committed** (any uncommitted change) — STOP. List the dirty files and tell the user the change's work must be committed inside the worktree first (`/speclink:apply-with-worktree` does this at its wrap-up). Do **NOT** commit on their behalf.
   {{#SPEC_IN_CHECKOUT}}

     One exception: the only uncommitted files are the two tickets of the quality stations, and the `recheck` ref is there. An interrupted recheck left them; go on, step 3 clears them.

     The `pre-merge` ref is there, and `git -C <worktree-path> log --oneline "<target-branch>..HEAD"` prints nothing → the earlier run stopped while step 5 completed the record. `git -C <worktree-path> reflog -5` shows the commit the branch was on. Give the user the two lines that bring the worktree back, to run there. That commit holds the whole change; the second line only puts the task list and the record back to it:

     ```bash
     git reset --soft <that commit>
     git restore -- "{{SPEC_DIR}}changes/<change-name>/"
     ```
   {{/SPEC_IN_CHECKOUT}}
   {{^SPEC_IN_CHECKOUT}}

     The `pre-merge` ref is there, and `git -C <worktree-path> log --oneline "<target-branch>..HEAD"` prints nothing → the earlier run stopped while step 5 completed the record. `git -C <worktree-path> reflog -5` shows the commit the branch was on. That commit holds the whole change. Give the user the line that brings the worktree back, to run there:

     ```bash
     git reset --soft <that commit>
     ```

     That run can have stopped with one finished task unchecked. `codeRemaining` in `speclink instructions apply --change "<change-name>" --json` is above 0 → give the user a second line, which checks that task again:

     ```bash
     speclink task done --change "<change-name>" <task-id>
     ```
   {{/SPEC_IN_CHECKOUT}}

   Only when all three hold, continue.

3. **Record both starting points**

   Before anything moves, record two commits — the **pre-merge HEAD** of the main checkout and the branch's own commit:

   ```bash
   git -C <main-checkout> rev-parse HEAD
   git -C <worktree-path> rev-parse HEAD
   ```

   The rebase rewrites the branch, so keep the branch's commit in the `pre-merge` ref. It lets a run that stops halfway go on later, and it is the way back to the state before the rebase.

   - **The ref was not there in step 1** → make it; the branch's commit is the **stamped commit** of the steps below:

     ```bash
     git -C <worktree-path> update-ref "refs/speclink/pre-merge/<change-name>" "<branch-commit>"
     ```

   - **The ref was there in step 1** → the commit it names is the stamped commit; do not overwrite it.

   Then list what each side changed since the fork point, the spec folder left out. The first list is this change's, the second the main branch's:

   ```bash
   git -C <worktree-path> merge-base "<stamped-commit>" "<pre-merge-HEAD>"
   git -C <worktree-path> diff --name-only --no-renames "<fork-point>" "<stamped-commit>"
   git -C <worktree-path> diff --name-only --no-renames "<fork-point>" "<pre-merge-HEAD>"
   ```

   When the `pre-merge` ref was there in step 1, nobody knows any more which files had a conflict in the earlier run.
   So the recheck list starts with every file on both lists; otherwise it starts empty.

   Last, find out which stations have a stamp and which have a ticket. `speclink show "<change-name>" --json` gives the state of `review` and of `verify`: `stamped` is a stamp with no ticket, `inProgress` is a ticket.

   {{#SPEC_IN_CHECKOUT}}
   A station that is `inProgress` can have a stamp as well. The data file of the change on the last commit tells: `git -C <worktree-path> show "HEAD:./{{SPEC_DIR}}changes/<change-name>/.meta.yaml"` has the line `reviewed_at:` for the review station, `verified_at:` for the verify station.

   A station has both a stamp and a ticket:

   {{/SPEC_IN_CHECKOUT}}
   {{^SPEC_IN_CHECKOUT}}
   A station that is `inProgress` can have a stamp as well, and the Server does not say so. Take every open ticket as one with a stamp under it.

   A station has a ticket:

   {{/SPEC_IN_CHECKOUT}}
   {{#SPEC_IN_CHECKOUT}}
   - **The `recheck` ref was there → an interrupted recheck left the ticket.** Discard it with `speclink review discard "<change-name>"` or `speclink verify discard "<change-name>"`; when git tracked the ticket, commit its removal. Step 5 starts the recheck from the beginning.
   {{/SPEC_IN_CHECKOUT}}
   {{^SPEC_IN_CHECKOUT}}
   - **The `recheck` ref was there → an interrupted recheck left the ticket.** Discard it with `speclink review discard "<change-name>"` or `speclink verify discard "<change-name>"`. Then read the state of the stations again: it shows the stamp that was under the ticket. Step 5 starts the recheck from the beginning.
   {{/SPEC_IN_CHECKOUT}}
   - **The `recheck` ref was not there → stop.** The ticket is from an ordinary check, and its findings count: never discard it. Ask the user to finish that station or to discard its ticket first, delete the `pre-merge` ref when this run made it, and change nothing else.

   No ticket is left → delete the `recheck` ref: `git -C <worktree-path> update-ref -d "refs/speclink/recheck/<change-name>"`.

4. **Rebase inside the worktree**

   `speclink/*` branches are local and never pushed, so rewriting their history costs nothing. Replaying the branch onto the target first lets the merge be a fast-forward, which keeps the main branch a straight line. Replay it onto the target branch verified in step 2:

   ```bash
   git -C <worktree-path> rebase "<target-branch>"
   ```

   No conflict → go on with **After the last commit is replayed** below.

   **A conflict is yours to resolve, here in the worktree.** Do not resolve a conflict in the main checkout, and do not hand it to the user, except for the one case below. For each file:

   1. Learn what each side wants: this change's proposal (`speclink artifact cat proposal --change "<change-name>"`) and delta specs (`speclink artifact cat specs/<capability> --change "<change-name>"`), and the commits of the target branch that changed the file (`git -C <worktree-path> log -p "<fork-point>..<pre-merge-HEAD>" -- "<file>"`).
   2. Both edits can stand → keep both in full. Entries added to a list, imports, and text added at the end of a file are of this kind.
   3. A file that a command generates, for example a snapshot or a lock file → run the project's command again; do not join it by hand.
   4. When no conflict marker is left, look for the four problems that git does not report: a name that one side renamed or removed while the other side still uses it; a function whose parameters changed; a definition that is there twice; a version number that both sides raised. A file that had no conflict waits until the last commit is replayed: inside the commit that settles a conflict, nobody can tell that edit from the change's own.

   Then stage the files and go on with `GIT_EDITOR=true git -C <worktree-path> rebase --continue`. The variable keeps the commit message and opens no editor, also when the user's environment names one. In a shell that takes no variable in front of a command, set it first. The next commit can bring its own conflict: resolve it the same way.

   **After the last commit is replayed**, and also when there was no conflict:

   1. A file that had no conflict needs an edit to fit the other side → make it now.
   2. Build the project and run the affected tests after a conflict, after an edit of 1, and always when the `pre-merge` ref was there in step 1: a red test can be why the earlier run stopped. Pick the tests by the three rules of the **Verification gate** in `/speclink:review`.
   3. Commit in the worktree what you changed in 1 and 2; the message follows the rule of `/speclink:commit`.
   4. After a conflict, tell the user, file by file, what each side wanted and how you resolved it.

   **The one case for the user**: the two sides ask for opposite things of the same behavior, and both cannot stand. Pause, show what each side asks for and the way you recommend, and ask (see **Asking the user**); one option is to give up the merge. The user gives it up → `git -C <worktree-path> rebase --abort` puts the branch back on its commit from before the rebase. Delete the `pre-merge` ref when that is the commit it names, and stop.

   **You cannot get the build or a test green → stop.** Report the failing command, the files and the stamped commit, which is the branch as it was before the rebase. The main checkout was not touched, and a rerun of this skill goes on from here: it runs the tests first.

5. **Check the stamps before the merge**

   No station has a stamp → skip this step.

   A stamp holds the content of the files it covers, and the rebase can have changed them. This step finds out whether the stamps still hold for the merged content, and has the files checked again where they do not:
   {{^SPEC_IN_CHECKOUT}}

   The tickets of a recheck are on the Server, and its mark is in this repository. Where this step discards the tickets and deletes the mark, delete the mark only after every discard went through. A discard fails → keep the mark, report the message word for word and stop. Without the mark, an ordinary check would take the ticket for its own.
   {{/SPEC_IN_CHECKOUT}}

   1. **Tests.** A file is on both lists of step 3, and step 4 did not run the tests → build the project, run the affected tests and commit what you changed, as step 4 says. You cannot get them green → stop as step 4 says.
   2. **Recheck.** The recheck list is what step 3 started it with, plus:
      - every file that had a conflict, and every file you changed after the rebase;
      - every file that the change edits now and that is not on its list of step 3: the main branch moved a file away, or somebody edited one after the earlier run stopped. `git -C <worktree-path> diff --name-only --no-renames "<pre-merge-HEAD>" HEAD` prints what it edits now;
      - every file on both lists that is no longer in the worktree.

      Leave out the spec folder and the files that `speclink task done` never records: the `.gitignore` in the project root, and everything under `.claude/`, `.agents/`, `.cursor/`, `.gemini/` and `.speclink/`. The list is empty → go on with 3. Otherwise:

      {{^SPEC_IN_CHECKOUT}}
      - **Ask the Server first.** An older Server cannot carry stamps over, and a recheck would be for nothing. Run `speclink review carry "<change-name>" --base HEAD --stamped HEAD --json` in the worktree; with these two commits it writes nothing. The message says that the server does not support carrying quality stamps over → report it word for word, leave out the rest of 2 and all of 3, take the stamps as no longer valid and go on with the merge; step 8 recommends the quality stations in the main checkout. The Server gives no answer (`server unreachable`, `server unavailable`) → run it once more; still no answer → stop, delete no ref and do not merge, and ask the user to run this skill again when the Server answers. It says anything else → go on here: that answer is not about the merge.
      {{/SPEC_IN_CHECKOUT}}
      - **Complete the record.** The stations see only the files that `files` of `speclink evidence show "<change-name>" --json` lists. A file on the list is still in the worktree and is not in `files` → run these lines in the worktree, in one command, for one finished code task the file relates to. `<branch-commit>` is what `git rev-parse HEAD` prints before the first line; run the last line also when one before it fails:

        ```bash
        git reset --soft "<pre-merge-HEAD>"
        speclink task undone --change "<change-name>" <task-id>
        speclink task done --change "<change-name>" <task-id>
        git reset --soft "<branch-commit>"
        ```

        {{#SPEC_IN_CHECKOUT}}
        `speclink task done` records uncommitted files only. The first line makes every edit of the branch look uncommitted, the last one puts the branch back, and no file changes its content. Then commit the record.
        {{/SPEC_IN_CHECKOUT}}
        {{^SPEC_IN_CHECKOUT}}
        `speclink task done` records uncommitted files only. The first line makes every edit of the branch look uncommitted, the last one puts the branch back, and no file changes its content.
        {{/SPEC_IN_CHECKOUT}}
      - **Mark the recheck**, so that nobody takes its tickets for those of an ordinary check: `git -C <worktree-path> update-ref "refs/speclink/recheck/<change-name>" HEAD`.
      - Both stations have a stamp → run `/speclink:quality`. Only one station has a stamp → run `speclink review prepare "<change-name>" --base "<pre-merge-HEAD>"`, then that station, `/speclink:review` or `/speclink:verify`; when the command fails, report its message word for word and stop. Call it as a **merge recheck** and give it the pre-merge HEAD and the recheck list. This call is a step of this skill, not a hand-off: when it comes back clean, commit the edits its fixes made, the tickets left out, and go on with 3.
      - The user stops at a must-fix finding → list every must-fix finding that is left, word for word, discard the tickets of the recheck (`speclink review discard "<change-name>"`, `speclink verify discard "<change-name>"`), delete its mark (`git -C <worktree-path> update-ref -d "refs/speclink/recheck/<change-name>"`), and stop. Do not merge. The stamps stay as they were.
   3. **Carry the stamps over.** Run this in the worktree:

      ```bash
      speclink review carry "<change-name>" --base "<pre-merge-HEAD>" --stamped "<stamped-commit>" --json
      ```

      - **`unchanged`** (exit 0) → the stamps still hold and nothing was written. Go on with step 6.
      {{#SPEC_IN_CHECKOUT}}
      - **`carried`** (exit 0) → the stamps now hold for the merged content, and the tickets of the recheck are used up. Delete its mark: `git -C <worktree-path> update-ref -d "refs/speclink/recheck/<change-name>"`. In the worktree, commit the change of the stamps; the message follows the rule of `/speclink:commit`. Go on with step 6.
      {{/SPEC_IN_CHECKOUT}}
      {{^SPEC_IN_CHECKOUT}}
      - **`carried`** (exit 0) → the stamps now hold for the merged content, and the tickets of the recheck are used up. Delete its mark: `git -C <worktree-path> update-ref -d "refs/speclink/recheck/<change-name>"`. The stamps are on the Server: there is nothing to commit for them. Go on with step 6.
      {{/SPEC_IN_CHECKOUT}}
      - **`needsRecheck`** (exit 1) → add the files with the status `changed` to the recheck list, discard the tickets of an earlier recheck, and go back to 2.

      The command refuses, with a message and no JSON:

      - **It names a file that is not committed** → commit it in the worktree, and run the command again.
      - **It says that the stamped commit does not have the stamped content. The `pre-merge` ref was there in step 1** → the stations landed new stamps after the earlier run. Move the ref to the branch's commit that step 3 recorded, take that commit as the stamped commit, and run the command once more.
      {{^SPEC_IN_CHECKOUT}}
      - **It ends with "run `speclink review carry` again"** → somebody else wrote to the change in between, and nothing was carried over. Read the state of both stations again. A station has a ticket that this run did not record → somebody is checking the change now. Discard the tickets of your own recheck and no other ticket, delete the mark, name the station and stop. With the mark left, the next run would discard the ticket of that check. No such ticket → run the command once more. It ends the same way again → take it as any other refusal.
      - **The Server gives no answer** (`server unreachable`, `server unavailable`) → run the command once more. When the message says that the stamps may be carried over already, use `--stamped HEAD` for that run: `unchanged` or `carried` means that they are, so go on as after `carried`; when the Server answers and the command refuses, they are not, so run it with the stamped commit again. The Server still gives no answer → stop. Discard no ticket, delete no ref and do not merge. Ask the user to run this skill again when the Server answers.
      {{/SPEC_IN_CHECKOUT}}
      - **Any other refusal** → report the message word for word. Discard the tickets of the recheck and delete its mark (`git -C <worktree-path> update-ref -d "refs/speclink/recheck/<change-name>"`), take the stamps as no longer valid and go on with the merge; step 8 recommends the quality stations in the main checkout.

6. **Fast-forward the main branch**

   Note the pre-merge HEAD first: once the branch has landed, a rerun cannot find it any more.

   ```bash
   git -C <main-checkout> update-ref "refs/speclink/merge-onto/<change-name>" "<pre-merge-HEAD>"
   git -C <main-checkout> merge --ff-only "speclink/<change-name>"
   ```

   The `merge-onto` ref is still there from step 1 → leave out its line, and do not delete it when git refuses: it names the pre-merge HEAD of the first landing.

   This is the only way the branch lands: it leaves no merge node, and the main branch gets exactly the content that was tested and checked.

   Git refuses → delete that note (`git -C <main-checkout> update-ref -d "refs/speclink/merge-onto/<change-name>"`), then compare the main checkout's HEAD with the pre-merge HEAD:

   - **It moved**: another change got there first. Move the `pre-merge` ref to the branch's current commit, which is ready to land:

     ```bash
     git -C <worktree-path> update-ref "refs/speclink/pre-merge/<change-name>" "speclink/<change-name>"
     ```

     Then go back to step 3 with a new pre-merge HEAD. In that redo, take the commit the ref now names as the stamped commit.
     Start the recheck list empty: the files of the first try are checked.

     The second refusal ends the run: say that the main branch keeps moving, and that a rerun goes on from here.
   - **It did not move** → report git's message and stop.

7. **Report the landing, carry the quality baseline over, then clean up**

   After a successful merge the target branch's HEAD is where this change's code landed. Record it first. Take the commit from `git -C <main-checkout> rev-parse HEAD` and pass it, from the main checkout:

   ```bash
   speclink change landed "<change-name>" --commit "<commit>" --branch "speclink/<change-name>"
   ```

   Step 1 found the change landed already → pass the commit of `speclink/<change-name>` instead: the main branch can have moved on since.

   When the verb is refused (for example, a Server that has no such route), tell the user its message and go on with the rest of this step. The merge stays as it is: do not revert it.
   {{#SPEC_IN_CHECKOUT}}

   The report is recorded in the change's own data file, so the main checkout has that one modified file from here on. Leave it uncommitted and name it in the hand-off: it goes into this change's next commit.
   {{/SPEC_IN_CHECKOUT}}

   Then, before the worktree is removed, run this from the main checkout:

   ```bash
   speclink review prepare "<change-name>" --base "<pre-merge-HEAD>" --from "<worktree-path>"
   ```

   Here `<pre-merge-HEAD>` is the commit that the `merge-onto` ref names. The command writes the quality stations' Apply baseline in the main checkout and carries over both stations' snapshots from the worktree, so `/speclink:review`, `/speclink:verify` and `/speclink:quality` work in the main checkout with no `--base` from the user. From the pre-merge HEAD to the merged HEAD is exactly what this change brought in, conflict resolutions included. If the command fails, report its error and stop here: do not remove the worktree — the snapshots still live there. The merge has already landed, and the `merge-onto` ref still holds the pre-merge HEAD: once the cause is cleared (an open ticket stamped or discarded, for example), a rerun of this skill finds the landed change and goes on from this step.

   Then remove the worktree, delete the branch, and delete the refs:

   ```bash
   git -C <main-checkout> worktree remove "<worktree-path>"
   git -C <main-checkout> branch -d "speclink/<change-name>"
   git -C <main-checkout> update-ref -d "refs/speclink/pre-merge/<change-name>"
   git -C <main-checkout> update-ref -d "refs/speclink/merge-onto/<change-name>"
   ```

   If `worktree remove` refuses because the worktree is dirty, do NOT force it — report what is uncommitted there and STOP. If `branch -d` refuses, report it and STOP: an unmerged commit means step 6 did not carry everything.

   After removal the main checkout's `speclink list` no longer shows the `[worktree]` marker for this change, and its task counts read from the main copy again.

8. **Confirm and hand off**

   Tell the user the wrap-up is done: the branch is merged, what became of the stamps, the landing is reported (or its refusal message), the quality baseline is carried over, the worktree is removed, and the branch is deleted. Then hand off by the change's state. `speclink show "<change-name>" --json` gives the state of both stations (`stamped` is a stamp), and `speclink instructions apply --change "<change-name>" --json` the manual tasks (`remaining` above `codeRemaining` means unchecked `[M]` tasks).

   - **The stamps still hold, and no `[M]` task is open**:

     > 這個 change 已合併回主分支，品質關卡的章仍然有效。下一步是在主 checkout `/speclink:archive` 封存。

   - **The quality stations have not run, and no `[M]` task is open**:

     > 這個 change 已合併回主分支，品質關卡的起點已承接到主 checkout。要跑的話直接在這裡執行 `/speclink:review`（工藝品質）∥ `/speclink:verify`（規格符合度），或 `/speclink:quality`（兩站合跑），是否要跑由你決定；之後 `/speclink:archive` 封存。

   - **The stamps were not carried over** (step 5 ended in a refusal):

     > 這個 change 已合併回主分支，但原本的章沒有沿用：<step 5 的拒絕訊息>。封存前要在這裡重跑有章的品質關卡：`/speclink:review` ∥ `/speclink:verify`，或 `/speclink:quality`。

   - **Unchecked `[M]` manual tasks remain**:

     > 這個 change 已合併回主分支，還有手動任務沒做：<任務清單>。做完並勾選之後，`/speclink:archive` 封存。

     No stamp holds → put the quality stations before the manual tasks, in the main checkout: 先在這裡執行 `/speclink:review` ∥ `/speclink:verify`，或 `/speclink:quality`。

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

接下來：<step 8 的交棒——章仍然有效→主 checkout /speclink:archive；沒跑過品質關卡，或章沒有沿用→在主 checkout 跑品質關卡再封存；有未勾手動任務→做完手動任務再封存，沒有有效的章時先跑品質關卡>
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
<the specific action — commit/stash in the main tree, commit in the worktree, decide between the two sides, fix what is left in the worktree, commit it and rerun this skill, or clear the prepare error and rerun this skill>
```

**Guardrails**

Check these before you report:

- [ ] Never stash or commit work of the user that was uncommitted when the run started — in the main checkout or in the worktree (step 2). The commits that steps 3 to 5 ask for hold only edits of this run, and this rule does not touch them
- [ ] A rerun first found out where the earlier run stopped, and ran the tests before the fast-forward (steps 1 and 4)
- [ ] The branch landed as a fast-forward only, and the main branch has no merge node (step 6)
- [ ] The main checkout was not touched before the check of the stamps and the tests passed (steps 3 to 5)
- [ ] Only tickets of a recheck were discarded; the ticket of an ordinary check stopped the run (step 3)
- [ ] Every conflict was resolved in the worktree and explained file by file; only contradicting demands went to the user (step 4)
- [ ] Never force-remove a worktree that still has uncommitted work (step 7)
- [ ] Both starting points were recorded before the rebase; the worktree was removed only after `speclink review prepare --base --from` succeeded, and the refs of this change after it (steps 3 and 7)
- [ ] Never merge a change whose worktree you did not verify is fully committed (step 2)

## Next steps

{{NEXT_STEPS_LEAD}}

- The stamps still hold → `/speclink:archive <change-name>` **from the main checkout** — archiving inside a linked worktree is refused by the engine
- The quality stations have not run, or the stamps were not carried over → run them in the main checkout, where step 7 carried their baseline over: `/speclink:review` ∥ `/speclink:verify`, or `/speclink:quality` for both; then `/speclink:archive <change-name>`
- Unchecked `[M]` manual tasks remain → the manual tasks, then `/speclink:archive <change-name>`; no stamp holds → the quality stations in the main checkout first
