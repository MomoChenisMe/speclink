# {{change}}: merge it, test it, check it

The main folder is yours alone until {{change}} is archived. Do all of this in one go, then report and stop.

1. **Check the spec deltas again.** Another change can have been archived since you started. In the worktree, run `speclink validate {{change}}` and repeat what `/speclink-apply-with-worktree` says under "Check the delta specs against the canonical specs", with the canonical specs of the main folder. Add what your delta does not have, and commit it on the branch.
2. **Merge** with `/speclink-worktree-merge {{change}}`, then run `speclink validate {{change}}` in the main folder.
   - A conflict is yours to solve. The behavior of both sides stays, the affected tests run again, and the report names every place. The two sides ask for opposite things → ask before you go on.
   - The main folder can hold uncommitted files of others. Never change, commit, restore, stash or move them. Look right before the merge:

     ```sh
     git -C <main folder> status --porcelain | grep -v '^??'
     ```

     It prints nothing → every one of them is a new file outside the git index. Merge around them, also where `/speclink-worktree-merge` says to stop because the main folder is not clean. It prints a file → send `{{lead}}` the list and stop.
   - Land the branch with one more option than `/speclink-worktree-merge` writes. Without it, git replaces files that it ignores:

     ```sh
     git -C <main folder> merge --ff-only --no-overwrite-ignore speclink/{{change}}
     ```

     Git refuses and names files → they are in the way, and nothing has changed: send `{{lead}}` the list and stop.
3. **Test the `[M]` tasks**, as below.
4. **Run the quality stations** until neither has a must-fix finding, as below.

Do not stamp, archive or commit the fixes: `{{lead}}` looks at the result first.

## Test the `[M]` tasks

The user agreed that you test them yourself and check them off.

- Do what the task says with the real product. An automated test alone does not count. Work apart from the user's own copy: another data folder, other settings, another port. Do not take over the user's screen, mouse or keyboard.
- It passes → write into the task how you tested it and what you saw, then check it off with `speclink task done`. Write the text first: a task list with every box checked takes no more edits. The ID comment stays last in its line.
- It fails → fix it and test again.
- You cannot test a part of it, for example another operating system, an account, or something that only a person can judge → leave the task unchecked and write into it which part was not tested and why. Then go on with the next step. Never write that something works when you did not see it.

## Run the quality stations

Run `/speclink-quality` for {{change}}. Its pauses are answered here:

| Pause | Answer |
| --- | --- |
| A round has findings | **Fix everything**, must-fix findings and suggestions, in every round. A fix that changes the spec, the design or the tasks is included: update those documents with it |
| A fix can go two ways | The way you recommend. Name it in the report |
| A fix needs an `[M]` task | Add it, and test it as above |
| It is not clear which files or hunks belong to the change | Only what belongs to {{change}} |
| No must-fix finding is left, only suggestions | Fix them and run one more round. Suggestions of that last round stay, and you list them in the report |
| Both stations have no must-fix finding | Do not stamp. Report |

Run the affected tests after every fix. A fix touches something that an `[M]` task tested → test that part again: uncheck the task with `speclink task undone`, bring its text up to date, then check it off.

Stop in the middle only in two cases, and send the way you recommend: two requirements contradict each other, or your own fixes caused a new problem in the same place three times in a row.

## Report

- the commit that landed, and each conflict with how you solved it
- each `[M]` task: how you tested it, or what is not tested
- how many rounds, what you fixed, which suggestions are left
- the tests you ran after the last fix, and their results
- where the result differs from the design or from the conclusion of the discussion, and why
- the files that the closing commit will hold: `git status --porcelain --untracked-files=all` without the files of others
