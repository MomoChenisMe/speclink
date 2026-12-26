# {{change}}: implement it in its own worktree

The command above runs `/speclink-apply-with-worktree`. Do all of this in one go, then report and stop. Skip what is already done: the worktree can hold the work of an agent before you.

1. **Say that the worktree is there.** As soon as it exists, run `hc send {{lead}} '{{change}}: the worktree is ready'` and go on at once. That line is a signal, nobody answers it.
2. **Check the spec deltas** before the first task: run `speclink validate {{change}}`, and do what the skill says under "Check the delta specs against the canonical specs". A change that was archived since then added something your delta does not have → add it. Both stay.
3. **Do every code task.** Leave the `[M]` tasks unchecked: their turn comes after the merge. A code task needs an `[M]` task first → do that `[M]` task now when it takes no person, else ask.
4. **Wrap up as the skill says**: the evidence record holds every file you changed, the work is committed on the branch, and the branch has caught up with the main branch.

Then stop. Do not merge and do not run a quality station: `{{lead}}` gives the main folder to one change at a time.

**Questions of the skill, answered**

| Question | Answer |
| --- | --- |
| Files that the documents name are missing | The change creates them → continue. Otherwise ask |
| The document check found something critical | Fix and continue |
| The change was not touched for days | A light drift → continue. Otherwise bring the documents up to date with `/speclink-ingest`, then continue |
| Finished tasks, but their code is uncommitted in the main folder | Ask |
| A task or the design is unclear, or does not fit the code | Update the document so that it says what you build, and report it. It would contradict the spec or the conclusion of the discussion → ask |

**Report**

- the commit, and what works now
- the tests you ran and their results
- where the result differs from the design, and why
- the `[M]` tasks that are open, and anything `{{lead}}` has to know before the merge
