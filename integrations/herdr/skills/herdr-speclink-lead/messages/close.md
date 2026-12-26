# {{change}}: stamp, archive, commit

This message answers the pause of `/speclink-quality` for {{change}}, or it is the first message of an agent that takes over. Do all of this in one go, then report and stop.

Change no file between the stamps and the commit. An archive or a stamp is refused because files changed → run the stations again as before, and go on here when neither has a must-fix finding.

Take the first of these three that fits.

**Already archived**: `speclink plan` does not name {{change}} any more, but `git status --porcelain` still shows its files. Do not archive again. Commit them as step 7a-iii of `/speclink-commit` lists them: the change folder that moved, the specs, the source files (`.evidence.json` in the archived folder names them), and the record of the discussion when it moved too.

**The usual way**: this message does not begin with `Hold`, and every task is checked. Take the closing option **Stamp, archive and commit**. The menu does not have it → take **Go to the closing stamps**, then run `/speclink-commit {{change}}` with **Archive first, then commit together**.

**Hold**: this message begins with `Hold`, or a task is still unchecked. Do not archive.

- No must-fix finding is left → stamp both stations and commit.
- One is left → commit without a stamp. The affected tests have to pass first: take back a fix that you cannot finish. After the answer, throw both tickets away (`speclink review discard {{change}}`, `speclink verify discard {{change}}`) and run both stations from the first round: after a commit, a ticket does not see every fix.

Other changes need the main folder now, so leave no file of {{change}} uncommitted there: the report of the landing can change the data file of the change after the commit; commit that file as well. The answer of the user reaches you through `{{lead}}`.

**Questions on the way, answered**

| Question | Answer |
| --- | --- |
| Is this commit plan right? | Yes, when it holds the files of {{change}} and no others. Files of others → leave them out |
| Another change should be archived first | Archive now. The other change checks its spec deltas before its own merge |
| A refusal names a flag as a way on | Do not take it. Ask |

The commit message follows the rules of the project. Do not push.

**Report**

- the commit, and the discussion when it was archived as well
- `git status --porcelain` of the main folder: nothing of {{change}} is left there
- for a hold: what the user has to decide
