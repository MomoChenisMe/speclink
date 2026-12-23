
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

{{#SPEC_IN_CHECKOUT}}
Follow the `/speclink:commit` skill's attribution convention: stage only the files belonging to this change (its artifacts under `{{SPEC_DIR}}changes/<change-name>/` plus the source files that `speclink evidence show "<change-name>" --json` lists in `files`), and leave unrelated dirty files alone.
{{/SPEC_IN_CHECKOUT}}
{{^SPEC_IN_CHECKOUT}}
Follow the `/speclink:commit` skill's attribution convention: stage only the files belonging to this change — the source files that `speclink evidence show "<change-name>" --json` lists in `files`; the spec documents are on the Server and are not part of this commit — and leave unrelated dirty files alone.
{{/SPEC_IN_CHECKOUT}}

Stage with them the files that `speclink task done` never records and that a finished task of this change changed (regenerated skill files, for example). Name them to the user in the hand-off, because the record does not hold them. A file of that kind that no finished task changed, such as a tool's local settings, stays as it is.

**Commit message** — the same rule as in the `/speclink:commit` skill:

- Subject: check the project's instruction files (for example, `CLAUDE.md` or `AGENTS.md`). They state a commit convention → its format and its language. They state none, or nothing that says how a subject looks → `speclink(<change-name>): <summary>`, with the first sentence of the proposal's Why section (Problem or Summary when Why is absent) as the summary. Do not infer a convention from past commits.
- Body: the body the convention asks for, if any, then two fixed lines: `Change: <change-name>` and `Tasks: <completed>/<total> complete` — the change's `completedTasks` and `totalTasks` in `speclink list --json`.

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

Merging is a separate, human-triggered step: it needs a clean main tree, and a conflict there is the user's call, not yours. Leaving the worktree in place also means the main checkout's `speclink list` keeps showing this change with its `[worktree]` marker until the merge happens.

### W4. Hand off

Pick the path by the change's state: unchecked `[M]` manual tasks show in `speclink instructions apply --change "<change-name>" --json` as `remaining` above `codeRemaining`.

- **No unchecked `[M]` task** — tell the user, plainly:

  > 這個 change 已在 worktree 內完成並提交，尚未合併回主分支。
  >
  {{#SPEC_IN_CHECKOUT}}
  > 建議在這個 worktree 內跑品質關卡——`/speclink:review`（工藝品質）∥ `/speclink:verify`（規格符合度），或 `/speclink:quality`（兩站合跑），是否要跑由你決定。蓋章會寫進 change 的 meta，記得補一次提交，再執行 `/speclink:worktree-merge <change-name>` 收尾。
  {{/SPEC_IN_CHECKOUT}}
  {{^SPEC_IN_CHECKOUT}}
  > 建議在這個 worktree 內跑品質關卡——`/speclink:review`（工藝品質）∥ `/speclink:verify`（規格符合度），或 `/speclink:quality`（兩站合跑），是否要跑由你決定。蓋完章後執行 `/speclink:worktree-merge <change-name>` 收尾（章在 Server 上，不用補提交）。
  {{/SPEC_IN_CHECKOUT}}
  >
  > 想在蓋章前先看到 CI 結果的話，改走另一條路：先執行 `/speclink:worktree-merge <change-name>` 合併，再到主 checkout 跑品質關卡——worktree 分支只在本機、從不 push，CI 看不到它；合併時品質關卡的起點會一起承接到主 checkout。

- **Unchecked `[M]` tasks remain** — tell the user, plainly:

  > 這個 change 已在 worktree 內完成並提交，尚未合併回主分支，還有手動任務沒做。
  >
  > 建議先執行 `/speclink:worktree-merge <change-name>`——它會檢查主樹是否乾淨、把分支合併回去、把品質關卡的起點承接到主 checkout，成功後移除 worktree 並刪掉分支。之後在主 checkout 跑品質關卡——`/speclink:review`（工藝品質）∥ `/speclink:verify`（規格符合度），或 `/speclink:quality`（兩站合跑），是否要跑由你決定——做完手動任務再封存。

Report alongside it: the worktree path, the branch name, the tasks completed this session, whether W2 rebased or why it skipped, and the committed files that the record does not hold (W1).

### Wrap-up check

Check these before you hand off:

- [ ] The evidence record listed every compared file that a finished task changed before the commit was made; files of another change next to a missing file stopped the run for the user's decision (W1).
{{#SPEC_IN_CHECKOUT}}
- [ ] The commit in the worktree holds only this change's artifacts and evidence-recorded source files, plus this change's files that `speclink task done` never records (W1).
{{/SPEC_IN_CHECKOUT}}
{{^SPEC_IN_CHECKOUT}}
- [ ] The commit in the worktree holds only this change's evidence-recorded source files — no spec document — plus this change's files that `speclink task done` never records (W1).
{{/SPEC_IN_CHECKOUT}}
- [ ] W2 rebased only while neither station had a ticket; a conflict was aborted, never resolved; a successful rebase was followed by `speclink review prepare --base` (W2).
- [ ] Nothing was merged, no worktree or branch was removed, and the main checkout was not touched (W3).
- [ ] The hand-off names the worktree path, the branch and the tasks completed, takes the path the manual tasks call for, and lists review, verify and quality as the entries next to `/speclink:worktree-merge` (W4).

## Next steps

{{NEXT_STEPS_LEAD}}

{{#SPEC_IN_CHECKOUT}}
- No unchecked `[M]` task → the quality stations here in the worktree: `/speclink:review` ∥ `/speclink:verify`, or `/speclink:quality` for both; commit the stamps, then `/speclink:worktree-merge <change-name>`
{{/SPEC_IN_CHECKOUT}}
{{^SPEC_IN_CHECKOUT}}
- No unchecked `[M]` task → the quality stations here in the worktree: `/speclink:review` ∥ `/speclink:verify`, or `/speclink:quality` for both; then `/speclink:worktree-merge <change-name>` (the stamps are on the Server — nothing to commit for them)
{{/SPEC_IN_CHECKOUT}}
- Unchecked `[M]` tasks remain, or the user wants CI results before stamping (the worktree branch is local only, so CI never sees it) → `/speclink:worktree-merge <change-name>` first, then the quality stations and the manual tasks in the main checkout, then archive
- Requirements changed mid-work → `/speclink:ingest <change-name>` inside this worktree, then resume apply here
