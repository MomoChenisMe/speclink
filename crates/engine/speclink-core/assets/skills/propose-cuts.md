5b. **Several cuts: write them all in this run**

The conclusion plans no cuts, there is no discussion, or the user wants a change that belongs to no cut → create one change and go on with step 6. Of this step, only **A requirement that a prerequisite also changes** applies then.

The conclusion plans cuts → this step decides which of them this run writes and in which order. Steps 2 to 4 run for each cut before its change is created, steps 6 to 11 for each change after all of them exist, and step 12 once at the end. The change names are the names in each cut's bold.

**Choose the cuts.** The record's `content` holds both lists: the cuts in the **Decision**, and `promoted_to` with the changes already spun out. A cut waits when its details have a `**Waits for**` line.

| The user named | Cuts not spun out | This run writes |
| --- | --- | --- |
| no cut | at least one has no `**Waits for**` line | every cut without the line |
| no cut | each of them has the line | none yet: list what each cut waits for and ask once which of them can be written now. The user picks none → end the workflow without creating a change |
| one or more cuts | any | only the named cuts. A named cut that has the line counts as one whose condition is met |

- Do not ask how many cuts to write.
- A cut without the line is written now; do not decide on your own that it has to wait. The order in which the changes start, a file that two cuts both change and a requirement that two cuts both change are no reason to stop: a prerequisite delays the implementation, not the documents.
- The changes of a cut are already in `promoted_to` → run `speclink status --change "<name>" --json` for each one that is not archived. Every artifact in `applyRequires` is `done` → skip the cut. One is not → write the missing artifacts in this run, without running `speclink new change` for it again.
- No cut is left to write → say so and end the workflow.
- While you write a cut, a fact it needs is missing and neither the code nor the user can give it → stop that cut only, report what is missing, and write the others.

**Create every change first, one at a time.** Do it in the main conversation, in cut order and before you write any document:

1. Create each change with the command of step 5. Start a `speclink new change` only after the one before it has ended: never run two at the same time. When they run at the same time, the record's `promoted_to` keeps only one of the changes, and the others stay listed as not spun out.
2. When all of them exist, record the prerequisites that the conclusion names: `speclink change depends <change-name> --on <prerequisite>`, one call per prerequisite.

A creation fails → report its error word for word, skip that cut and every cut that depends on it, create the rest, and pass `--last` to none of them.

**Write the documents.** Write the cuts yourself in the main conversation, one after the other, in cut order: steps 6 to 11 for one cut, then for the next. A cut that needs a later one goes after it: the later one is its prerequisite, or a design decision that it has to use, for example the name of a new command or a data format, is made there. Start a cut only when the documents of its prerequisites are written and pass `speclink validate`.

**A requirement that a prerequisite also changes.** This holds for every change, also when the conclusion plans no cuts. A requirement this change needs to modify can be one that a prerequisite change, not archived yet, changes too. Read the prerequisite's delta with `speclink artifact cat specs/<capability> --change "<prerequisite>"` — from its `worktree.path` when its entry in `speclink list --json` has one — and write yours by what the prerequisite does to the requirement:

| The prerequisite's operation | How to write it |
| --- | --- |
| MODIFIED | copy the whole requirement block from the prerequisite's delta and change that; the `BEFORE` note describes the prerequisite's version |
| ADDED | leave that requirement alone and write this behavior as an ADDED requirement with another name |
| ADDED, and this behavior cannot stand as a requirement of its own | stop this cut and report that it waits until the prerequisite is archived |

At archive, the later change replaces the whole requirement with its own text. A text built on the canonical spec would drop what the prerequisite changed, and `speclink validate` does not report it.

**Check the cuts against each other.** When every cut is written, read the documents of each change back with `speclink artifact cat` and check:

- The same command, field, file or concept has the same name in every proposal.
- No work is claimed by two changes, and none is left out because each of them points to the other.
- No entry of `requirementOverlap` in `speclink plan --json` has `conflict` true.

Fix what does not match yourself, with a write-back, and run `speclink validate` again for each change you fixed. The validation of a cut still fails after your fix → keep the changes that are written, do not write the cuts that depend on it, and go on to the closing.

**Close once.** When every cut is written, present in this order:

1. The summary of step 12, once for each change of this run.
2. **Waiting cuts**: the number, the change name and what it waits for, for each cut that has the line and is not spun out. Once the condition is met, the user continues with `/speclink:propose --from-discussion <slug>` and names that cut. The line names nothing → the cut waits all the same: say that the conclusion does not say what it waits for.
3. **Cuts not written**: each other cut that is not spun out or not finished, and why — the user did not name it, its creation or its validation failed, a fact is missing, or it depends on such a cut.
4. The landscape check: judge the prerequisites once for each change of this run, then present the order once.

Leave a list out when it is empty.
