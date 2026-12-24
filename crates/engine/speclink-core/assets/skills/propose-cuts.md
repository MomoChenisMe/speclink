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
2. **Waiting cuts**: the number, the change name and what it waits for, for each cut that has the line and is not spun out. Once the condition is met, the user continues with `/speclink:propose --from-discussion <slug>` and names that cut. The line names nothing → the cut waits all the same: say that the conclusion does not say what it waits for.
3. **Cuts not written**: each other cut that is not spun out or not finished, and why — the user did not name it, its creation or its validation failed, a fact is missing, or it depends on such a cut.
4. The landscape check: judge the prerequisites once for each change of this run, then present the order once. Name each prerequisite that is not recorded because its cut is not spun out.
{{#SPEC_IN_CHECKOUT}}
5. The question whether to commit the documents (step 12), once for all changes of this run.
{{/SPEC_IN_CHECKOUT}}

Leave a list out when it is empty.
