# {{change}}: take it to a clean quality check in the main folder

The main folder is yours alone until {{change}} is archived. Do all of this in one go, then report and stop. Skip what is already done.

1. **Check the spec deltas**: run `speclink validate {{change}}`, and do what `/speclink-apply` says under "Check the delta specs against the canonical specs". A change that was archived since then added something your delta does not have → add it. Both stay.
2. **Do every code task** with `/speclink-apply`.
3. **Test the `[M]` tasks**, as below.
4. **Run the quality stations** until neither has a must-fix finding, as below. Both have a stamp that still holds → report right away.

Do not stamp, archive or commit: `{{lead}}` looks at the result first.

**Questions of `/speclink-apply`, answered**

| Question | Answer |
| --- | --- |
| Files that the documents name are missing | The change creates them → continue. Otherwise ask |
| The document check found something critical | Fix and continue |
| The change was not touched for days | A light drift → continue. Otherwise bring the documents up to date with `/speclink-ingest`, then continue |
| A code task needs an `[M]` task first | Do that `[M]` task now when it takes no person, else ask |
| A task or the design is unclear, or does not fit the code | Update the document so that it says what you build, and report it. It would contradict the spec or the conclusion of the discussion → ask |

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

- what works now, and where the result differs from the design, and why
- each `[M]` task: how you tested it, or what is not tested
- how many rounds, what you fixed, which suggestions are left
- the tests you ran after the last fix, and their results
- the files that the closing commit will hold: `git status --porcelain --untracked-files=all`
