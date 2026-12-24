# SDD workflow

[繁體中文](workflow.zh-TW.md) · **English**

This document explains each stage of Speclink: what it does, which skill to use, when to skip it, when it is done, and where to go next.

If this is your first time, do one round with [Getting started](getting-started.md). To know if a capability is available now, see [Product status](product-status.md).

## <a id="mental-model"></a>The whole flow

```text
baseline? → discuss?/improve? → propose → apply ⇄ ingest → (quality? | review? ∥ verify?) → archive
                                            ↑
                                    resume after a pause: drift first

worktree: apply-with-worktree ⇄ ingest → (quality? | review? ∥ verify?) → worktree-merge → archive
      or: apply-with-worktree ⇄ ingest → worktree-merge → (quality? | review? ∥ verify?) → archive

tools: validate / analyze / audit / commit / config / manual / lookup / trace / plan
```

- A stage with `?` is optional.
- `propose → apply → archive` is the main line for each change. If the requirement changes during the work, go between `apply` and `ingest`.
- Before archive, two optional quality stations are available. `review` checks code craft. `verify` checks that the delivery matches the specs. The two stations do not depend on each other. Choose them from the risk. For a low-risk change, you can skip both.
- Use the tool stages only when you need them. A change does not have to go through them.

The desktop app shows this flow as a board with four columns: Discussions, Proposed, In progress, and Ready. Each card is a change or a discussion. Archived changes have their own page.

![The board in the Speclink desktop app, with the columns Discussions, Proposed, In progress, and Ready](assets/screenshots/en/desktop-board.png)

## <a id="entry"></a>Where to start

Answer these questions in order. The first "yes" gives your entry:

| Question | Entry |
| --- | --- |
| Do you only want to understand something, with no decision to make? | Ask the agent directly. Do not create a discussion record. |
| Does the code have no specs yet? | Run `baseline` first. It describes only the current behavior and creates no change. |
| Does a related change exist? | To continue the work, use `apply`. If new context changes the documents, use `ingest`. |
| Did the change stop for a while, so the plan can be out of date? | Run `drift` first. Then go back to `apply` or `ingest` from its result. |
| Do you want better code, but cannot name the area? | Use `improve`. The model scans the code and suggests candidates. |
| Is the new requirement clear? | If it is clear, use `propose`. If it needs decisions, use `discuss`. |

## <a id="stage-types"></a>Types of stages

| Type | Stages | Note |
| --- | --- | --- |
| Main line | `propose`, `apply`, `ingest`, `archive` | A change goes from plan to work to requirement updates, and then merges into the specs. |
| Conditional | `baseline`, `discuss`, `improve`, `drift`, worktree flow | Use them for the first specs of existing code, for requirements that need decisions, to resume after a pause, or to work on several changes at the same time. |
| Quality stations | `review`, `verify`, `quality` | Two optional checks before archive. Each one keeps a ticket and gives a stamp. |
| Tools | `validate`, `analyze`, `audit`, `commit`, `config`, `manual`, `lookup`, `trace`, `plan` | Document checks, security checks, commits, settings, manuals, spec lookup, trace, and execution order. |

## <a id="how-to-call"></a>How to call a stage

| Layer | What it does | Example |
| --- | --- | --- |
| Skill | Workflow knowledge for the agent: what to read, how to write and check documents, and when to stop and ask you. | Claude, GitHub Copilot, and Cursor `/speclink-propose`, Codex `$speclink-propose`, pi `/skill:speclink-propose` |
| `speclink` CLI | The command line that does the actual work. Local and remote mode both use it. | `speclink status --change add-csv-export` |
| Engine | The program that runs a verb: it reads the specs, runs the workflow, and writes the result. For a local project, the engine in the CLI runs the verb. For a remote project, the engine on the Server runs it, and the CLI sends the verb over HTTP. | Built into the CLI; for a remote project, on the Server (the demonstration server, or a host that embeds the engine) |

The skill names below use the Claude syntax. GitHub Copilot and Cursor use the same syntax. In Codex, change the first `/` to `$`, or enter `/skills` and pick from the list. In pi, change the first `/` to `/skill:`. One exception: only Claude has the `analyze` skill. In Codex, GitHub Copilot, pi, and Cursor, use the CLI instead.

After you upgrade Speclink, run `speclink update` to write the skill files again.

### <a id="skills-read-through-verbs"></a>Skills read specs through verbs

A skill step often has to read a spec: the proposal of a change, the task list, or a canonical spec. The skill does not open a file. It runs a verb, for example `speclink artifact cat proposal --change <name>` or `speclink show <capability> --item-type spec`.

The reason is that the checkout of a remote project has no spec files. The Server holds the specs. The same step can read in two ways, with different results:

- **Read by path**: the skill opens a file in the spec folder. A local project has the file. The checkout of a remote project does not have it, so the step fails.
- **Read through a verb**: the skill runs a `speclink` verb. In a local project, the CLI reads the file in the repo. In a remote project, the CLI gets the content from the Server over HTTP. The output is the same in both kinds of project.

![Two ways for a skill step to read a canonical spec: a read by path finds no file in the checkout of a remote project, and a read through a verb lets the CLI get the content from the Server over HTTP](assets/figures/en/skill-path-vs-verb.svg)

Thus the skills read through verbs, and the same flow works in local projects and in remote projects. Writes also go through verbs, for example `speclink new artifact` to write a document back. There are two exceptions: `baseline` writes spec files directly, and `manual` writes manual pages directly. Thus these two skills do not work in a remote project at this time (the tour of `manual` works).

In a remote project, the Server provides the skill files: after you connect, run `speclink update` to get them. See [Remote getting started](remote-getting-started.md).

## <a id="stages"></a>Stages

Each stage uses the same format. The first sentence gives the purpose. The list below it gives the details.

### <a id="baseline"></a>baseline: write the first specs

Write specs for the current behavior from the existing code and tests. The old name of this stage is onboard.

- **When to use**: An existing project starts to use Speclink and has no specs, or you want to add a capability that the specs do not cover. **Skip**: The specs are already sufficient, or you want to describe a new requirement.
- **Input → output**: The README, entry points, source code, tests, the project context and rules in `speclink/config.yaml`, and the capability list that you approve → specs in `speclink/specs/<capability>/spec.md`. It creates no change.
- **Skill**: `/speclink-baseline [scope]`
- **CLI**: No `speclink baseline` command exists. After the agent writes the specs, it runs `speclink validate --specs --all --strict`.
- **Done**: You approve the capability boundaries, each spec has evidence from the code, and the strict check passes.
- **Next**: For a new requirement, use `propose`. If it is not clear, use `discuss` first.
- **If something goes wrong**: If an existing spec must change, do not change it in baseline. Start a new change.

baseline writes requirements by the first three rules in [How to write specs](#propose). It records only the current behavior, so a requirement has no history to write.

### <a id="discuss"></a>discuss: discussion

Talk through a decision round by round, and keep a conclusion with its sources.

- **When to use**: The requirement is not clear, several approaches are possible, or you must make a decision. **Skip**: You only want to understand something, or the requirement is clear (use `propose`).
- **Input → output**: A topic, or the path of a document (your own plan, or a plan-mode output) → `speclink/discussions/<slug>.md` with the context, the rounds, and the conclusion.
- **Skill**: `/speclink-discuss <topic or document path>`. At the start, it searches old discussions so that it does not bring back a rejected idea.
- **CLI**: `speclink discuss new`, `context`, `add-round`, `conclude`, `search`.
- **Done**: The conclusion states the decision, the reasons, the rejected options, the deferred items, and the next step.
- **Next**: When everything is settled, the skill asks you whether to open the proposals now. See "Open the proposals" below. For the other ways, see [Discussion outcomes](#discussion-outcomes).
- **If something goes wrong**: If a discussion has content, write a conclusion and archive it. Use `speclink discuss discard` only when the discussion has no content yet.

**How the skill states assumptions and questions**: Each assumption has three parts: the approach, the evidence, and the result if the guess is wrong. With the `plain` wording (the default), the evidence tells how the product works today, without file paths or function names. With `technical`, the evidence gives the file path. With either wording, the skill writes the exact location into the discussion record. With `plain`, it says the location in the conversation only when you ask where. When a topic adds a new part to the program, the skill still checks where the part goes and whether it only passes calls through, and it writes the answers into the record. With `plain`, the conversation gives only the result: whether a new part appears, what it does, and what goes wrong without it. To change the wording, see [How the skills talk to you](configuration.md#conversation).

**A conclusion with several cuts**: Each cut becomes one change, and `propose` writes them all in one run. A cut waits only when its content cannot be written yet. The skill adds the line `**Waits for**: <what it waits for>` to the details of that cut, and lists it when it shows you the conclusion.

| Situation | Does the cut wait? |
| --- | --- |
| The content depends on a measurement that is not made yet, on your decision after you try an earlier cut, or on the release of an outside package or service | Yes |
| You want to see the proposals of the first cuts before the later ones are written | Yes. The line names the cuts that you want to see |
| The work can start only after an earlier cut is done | No. The proposal is written now |
| The cut changes a file or a requirement that an earlier cut also changes | No. The proposal is written now |

When the condition is met, run `/speclink-propose --from-discussion <slug>` and name the cut. Do not conclude the discussion again to remove the line.

**Open the proposals**: When the conclusion is written, and it decides or defers each question that the last round lists, the skill gives you two options.

- **Open the proposals**: The skill runs `propose` in the same conversation, and writes all planned proposals of the discussion in one run. The option lists the changes that it will write, and what each waiting cut waits for. The skill stops after the proposals. It does not start the work.
- **Stop here**: The discussion stays as it is. You run `propose` later.

When the conclusion leaves a question without an answer, the skill does not offer "Open the proposals". It only lists these questions. It also does not offer it when the decision is "no", or when the conclusion goes into an existing change.

On the board in the desktop app, click a discussion to open its detail page. The document tree on the left lists the Conclusion, Rounds, Context, and Promoted changes documents. An old discussion without sections shows one Record document.

![The detail page of a discussion, with the document tree and the conclusion](assets/screenshots/en/desktop-discussion.png)

### <a id="improve"></a>improve: find improvements

Ask the model to scan the code and suggest candidates for improvement. The result is a discussion.

- **When to use**: You want better code, but you cannot name the area. **Skip**: You know what to change. That is a topic for `discuss` or `propose`.
- **Limits**: Only you can start it. The model does not start it by itself. It writes only a discussion record and does not change code.
- **Input → output**: A direction from you (recommended), or a scope from the hot spots in the Git history → a discussion record with the improve mark. Each candidate shows the files, the problem, the solution, the benefit, and a strength.
- **Skill**: `/speclink-improve [scope]`
- **CLI**: `speclink discuss new <topic> --kind improve`. After that, the flow is the same as `discuss`.
- **Done**: All candidates are listed, you discuss one of them, and the conclusion is written. If you reject all candidates, write a conclusion and archive it too. Then the next scan does not suggest them again.
- **A conclusion with several cuts**: The mark for a cut that waits follows the same rules as in [`discuss`](#discuss).
- **Next**: Use `propose` for an accepted candidate. If you reject all of them, archive the discussion.
- **If something goes wrong**: If the model suggests a rejected candidate again, it names the discussion that rejected it.

### <a id="propose"></a>propose: proposal

Create a change that is ready for the work.

- **When to use**: The requirement is clear, or a concluded discussion must become a full proposal. **Skip**: You only have a question, you only want specs for the current code (use `baseline`), or the change exists and only needs an update (use `ingest`).
- **Input → output**: A requirement, a discussion (`--from-discussion <slug>`), or a document (`--from-doc <path>`) → `proposal.md`, delta specs, `tasks.md`, and `design.md` when it is necessary. The workflow schema sets the exact list.
- **Skill**: `/speclink-propose <change-name>`. After it writes the documents, it runs `analyze` and fixes the problems (two rounds at most). Then it runs `validate`. At the end, it uses `speclink change depends` to record the changes that must come first.
- **CLI**: `speclink new change`, `instructions`, `new artifact`, `analyze`, `validate`, `change depends`.
- **Done**: `speclink status --change <name>` shows that the documents for the work are complete, and `validate` passes.
- **Next**: The skill asks you one time whether to commit the documents of this run. Then you decide when to `apply`.
- **If something goes wrong**: If the requirement is not clear, go back to `discuss`.

**All cuts of a conclusion in one run**: When the conclusion of a discussion has several cuts, `/speclink-propose --from-discussion <slug>` writes them in one run.

- **Unfinished changes first**: When an earlier run created a change but did not finish its documents, the skill completes it first. It does not create the change again.
- **Which cuts**: When you name no cut, the skill writes every cut that does not wait, and it does not ask how many to write. When you name cuts, it writes only those. When all the cuts that are left wait, it lists what each one waits for and asks you once which of them can be written now.
- **How**: The skill first creates the changes one by one, then it writes the documents one cut at a time, in the order of the cuts. When a cut uses a decision of a later cut, the later cut is written first.
- **The earlier cut has no change yet**: When you name only a later cut, the skill still writes its proposal. The closing says that the order between the two is not recorded yet. The run that writes the earlier cut records it.
- **A cut that cannot be written**: When a necessary fact is missing, or `validate` still fails after a fix, only that cut and the cuts that depend on it stop. The skill writes all the others.
- **The same requirement**: Before it writes the specs, the skill looks for other changes that are not archived yet and change the same requirement. It also does this when the conclusion has no cuts. When it finds one, it starts from the new text of that change, and records that the other change must be done first. The archive replaces the whole requirement with the later text, so this keeps the earlier edit.
- **After the writing**: The skill checks that the names and the scopes in the proposals agree. Then it reports a summary of each change, what the waiting cuts wait for, the cuts that are not written and the reason, and at the end the order of the work, one time.
- **If the run stops early**: Run the skill again for the same discussion. It first completes what is not finished.

**What the summary reports**: The closing summary gives the change name and location, the workflow schema, the documents that it created, and the check result. It also gives four more items:

- What will change: each difference that a user or a caller will see, one on each line. For a change that does not change the specs, the summary says that no promised behavior changes.
- What the change does not do: the Non-Goals of the design, or of the proposal when there is no design.
- Open questions: how many the design lists, and each question when there are three or fewer.
- Work for you to do by hand: what each task with `[M]` asks you to do.

The skill takes these items from the documents that it wrote. When an item is empty, the summary says so and does not leave it out. Both `plain` and `technical` give the four items; only the wording changes.

**One question about the commit**: After all proposals are written, the skill asks you one time whether to commit the documents of this run. The number of changes does not matter.

- Before the question, the skill shows the file list and the full commit message. The list has only the documents of the changes that this run finished, and the record of the source discussion. A change that is not finished and all other uncommitted files are shown as not included.
- The subject follows the commit convention of the project. Without a convention, one change uses `speclink(<change-name>): <summary>`. Several changes use the name of the discussion instead.
- When you agree, the skill makes one commit. It does not push, and it does not report a landing. When you do not want the commit, the documents stay uncommitted.
- When the specs are on the Server, the project has no Git, or this run finished no change, the skill does not ask, because there are no documents to commit.
- When a change is not finished, the skill tells you that its documents are only in this checkout, but the discussion record already has its name. Finish it and commit it here.

**How to write specs**: When propose and ingest write specs, the instructions from `speclink instructions specs` give four writing rules:

1. One requirement, one thing.
2. Open with a short sentence that states the behavior.
3. Put conditions in a list, and comparisons in a table.
4. Write "what it was before, and why it changed" in the design document, not in the requirement.

- The rules apply to the requirements that you add, and to the text that you add or change in an existing requirement. Do not rewrite existing requirements, and do not split one only to obey the first rule.
- Keep the exact commands, flags, field names, file names, and values. The rules change the structure, not the words.
- The rules are guidance, not a check. A spec that does not obey them gets the same result from `validate`, `analyze`, and archive.
- A custom schema that you made with `speclink schema fork` does not change. To use the rules there, add this paragraph to the `instruction` of `specs` in its `schema.yaml`.
- For a remote project, the Server makes the instructions. A remote project gets the rules after the Server is upgraded to a version that has them.

### <a id="apply"></a>apply: do the work

Do the tasks in the task list, and check each task when it is done.

- **When to use**: The documents for the work are complete. **Skip**: Documents are missing, the requirement is changing, or the change stopped for a while and you did not run `drift`.
- **Input → output**: The proposal, specs, design (if one exists), and tasks → code and test changes, checked tasks, and file evidence. The evidence lists the files that each task touched. In a local project, it goes into `speclink/changes/<name>/.evidence.json`, and you commit it with the change. In a remote project, the Server keeps it. In both, `speclink evidence show <name>` reads it.
- **Skill**: `/speclink-apply <change-name>`
- **CLI**: Before the work starts, the agent runs `speclink plan` and stops if another change blocks this one. Then it runs `speclink review prepare` (to record the start point for the quality stations) and `speclink in-progress add`. During the work, it uses `speclink instructions apply --change <name> --json` for context and runs `speclink task done --change <name> <number>` after each task.
- **Done**: The behavior and tests of each task pass, and all code tasks are done: `progress.codeRemaining` is 0 in the output of `speclink instructions apply --change <name> --json`. You do the `[M]` manual tasks by hand. When one is done, check it yourself, or tell the agent to check it for you. The agent does not check it until you say so. While a manual task is not checked, `state` stays `ready`.
- **Next**: Choose the quality stations from the risk, then `archive`. If the requirement changes, use `ingest` first.
- **If something goes wrong**:
  - A wrong check, or work that you rolled back: `speclink task undone --change <name> <number>`.
  - You started the change by mistake and changed nothing: `speclink in-progress remove <name>` moves it back to Proposed.
  - You do not want the change: `speclink discard <name>`. After the work starts, add `--force`.

**The spec check before the work starts**: After a proposal is written, another change can go into the archive first and change the same requirement. Before the first task, the skill runs `speclink validate`. Then it compares the delta specs with each spec requirement that was updated on or after the day the change was created:

- Nothing is out of date: The skill says nothing and starts the work.
- The specs have new content that the change does not have: The skill adds it to the delta specs of the change, and tells you in one line what it added. Then it does the check again from the start. The specs do not change.
- The two texts contradict each other: The skill shows both and asks you which one is correct. The work does not start before you answer.
- A requirement to change does not exist now, or a name to add exists already: The skill shows the error, and you choose to run `ingest` first or to stop.

During the work, the detail page of the change is the best view. Its document tree lists the Proposal, Design, Tasks, Specs, and Plan documents. An open review or verify ticket adds a Review or Verify document. The Tasks row under Status shows the result of `speclink task done`.

![The detail page of a change, with the document tree and the proposal](assets/screenshots/en/desktop-change-detail.png)

### <a id="ingest"></a>ingest: update the requirement

Merge a new requirement, a plan, or a discussion conclusion into an existing change.

- **When to use**: The requirement or the context changes during the work, or a discussion conclusion must go into an existing change. **Skip**: You only continue the work and the documents do not change (use `apply`), or no change exists yet (use `propose`).
- **Input → output**: An existing change, and the conversation or a plan file → updated proposal, design, specs, and tasks. Done tasks stay the same.
- **Skill**: There are three forms.
  - `/speclink-ingest <change-name>`: The skill updates this active change from the current conversation. It does not ask you which change to update.
  - `/speclink-ingest`: The skill uses the current conversation. It finds the change from the conversation, or it asks you.
  - `/speclink-ingest <plan-file>`: The skill uses a plan file. If the argument is the name of an active change and also the name of a plan file, the skill uses the change. To use the plan file, write its full path.
- **CLI**: `speclink instructions <artifact> --json`, `analyze`, `validate`. For a discussion, run `speclink discuss seal <slug> <change-name>` after the content is in the documents.
- **Done**: The new context is in all affected documents, no done task changed, and `analyze` and `validate` pass. If you used `link`, the discussion is sealed.
- **Next**: Go back to `apply`.
- **If something goes wrong**: Do not seal first and add the content later. A seal means that the content is already in the documents. If the argument has a typing error, the skill tells you that it is not an active change and that no plan file has that name. The message also tells you to give only the change name and to put the details in the conversation. Then the skill stops and changes no document.

**What the summary reports**: The closing summary gives the same four items as propose. The first item tells only the behavior that this update added, changed, or removed. When the update changed only the tasks or the design and the delta specs stay the same, the summary says that this update changed no behavior. The work for you to do by hand lists only the `[M]` tasks that are not done.

### <a id="drift"></a>drift: check for drift

Check how far a paused change is from the current code.

- **When to use**: You resume a paused change, or you think that other commits touched the same area. **Skip**: You work without a pause and the base did not change. If a change is more than 5 days old and nobody touched it in the last 3 days, `apply` recommends drift first.
- **Input → output**: The documents of the change, the Git history, the current code, and the evidence → a report. The report shows the drift level (light, medium, or heavy), broken references, task conflicts, and one recommended next step.
- **Skill**: `/speclink-drift <change-name>`
- **CLI**: `speclink drift <change-name> --json`
- **Done**: The report shows the time gap, broken references, task conflicts, and a recommendation, and you choose the next step.
- **Next**: For light, go back to `apply`. For medium, use `ingest` to update the plan. For heavy, the recommendation is to close the change with `speclink archive <name> --skip-specs` and start again. You can also try `ingest` first.
- **If something goes wrong**: Keep outside changes that you do not understand. Do not reset or overwrite them.

### <a id="worktree"></a>worktree: parallel work

Work on several independent changes at the same time. Each change gets its own git worktree, so the changes do not interfere.

- **When to use**: You have two or more changes that do not conflict. **Skip**: You have only one change, or the changes touch the same files (one after another is faster).
- **Before you start**: Turn on the worktree setting with `speclink workflow-config set worktree true`. The two worktree skills exist only when this setting is on.
- **Input → output**: A change that is ready to start → one worktree and one branch. The work and the commit happen in the worktree. After the commit, the branch catches up with the main branch, so a later merge is a fast-forward.
- **Skill**: `/speclink-apply-with-worktree <change-name>`. To finish, use `/speclink-worktree-merge <change-name>`. Each run takes one change. For parallel work, open one session for each change.
- **CLI**: `speclink plan` shows which changes can run in parallel. `speclink list` marks the changes in a worktree with `[worktree]`. The skills move the start point of the quality stations for you: `speclink review prepare <change> --base <commit>` after the branch catches up, and `speclink review prepare <change> --base <commit> --from <worktree-path>` at the merge, which also brings the quality snapshots into the main checkout.
- **Done**: The tasks in the worktree are done and the change is committed. Then the quality stations go one of two ways:
  - No open manual task: run the quality stations in the worktree, commit the stamps, then run `worktree-merge`.
  - Manual tasks are still open, or you want the CI result before the stamps (the worktree branch stays on your machine, so CI cannot see it): run `worktree-merge` first, then run the quality stations in the main checkout.

  `worktree-merge` first makes the branch catch up with the main branch in the worktree. Then it merges the branch back into the main branch, reports the landing (see [commit](#commit)), brings the start point of the quality stations into the main checkout, and removes the worktree. The main branch only moves forward in a straight line (a fast-forward), so there is no merge node.

  <a id="merge-conflicts"></a>**If there is a conflict**: The skill resolves it in the worktree and runs the build and the affected tests. Then it tells you, file by file, what each side wanted and how it resolved the conflict. It asks you only when the two sides want opposite things of the same behavior. If it cannot get the tests green, it stops, and the main branch does not change.

  <a id="stamps-after-merge"></a>**Do the stamps from the worktree still count after the merge?** The skill checks them before the merge. There are three results.

  | Result | When | What you do |
  | --- | --- | --- |
  | The stamps stay valid | The main branch did not change a file that the stamps cover, or the two sides changed different places of the same file, and each line of this change is the same after the merge | Nothing. Archive after the merge |
  | Only some files are checked again, then the stamps carry over | A file had a conflict; a file was changed after the rebase, for example to get the tests green; or this change now edits a file that it did not edit at the stamp, for example because the main branch renamed one | The skill runs the stamped stations again for these files only. If they pass, the stamps carry over. It stops and asks you only at a must-fix finding |
  | The stamps do not carry over | The check is not possible, for example when the content in the stamp does not agree with the commit of the stamp | The branch still merges. Then run the stations again from the first round in the main checkout |

  A project that is connected to a Server has no such check. The archive runs on the Server and compares no file content, so a merge does not make a stamp stale. For files that had a conflict, the skill recommends that you run the quality stations again after the merge.
- **Next**: Go back to the main checkout and run `archive`. Archive works only in the main checkout. In a worktree, it fails.
- **If something goes wrong**: If the merge stops halfway (a test fails, the recheck has a must-fix finding, or the window closes), fix what is left in the worktree and commit it. Then run the same `/speclink-worktree-merge <change-name>` again. It finds out where the last run stopped, also in the middle of a conflict or of the cleanup, and it runs the build and the affected tests again before the branch lands. The worktree and the main checkout each have their own `tasks.md`. Change only the one in the worktree. A change merged with an older worktree-merge skill has no start point in the main checkout: give the quality stations `--base` once, with the parent of the first commit of the change. The current merge skill writes the start point at merge time, whichever skill version ran the apply.

### <a id="quality"></a>quality: run both stations

When you want both quality stations for one change, use this skill to run them together.

- **When to use**: The change is large, and both code craft and spec match are important. **Skip**: If you want only one station, use `/speclink-review` or `/speclink-verify`.
- **Input → output**: A change with all code tasks done → two tickets (`review.md` and `verify.md`), and then two stamps.
- **Skill**: `/speclink-quality <change-name>`
- **CLI**: `scope`, `add-round`, `show`, and `stamp` of `speclink review` and `speclink verify`.
- **Done**: Both stations check first and do not stamp. After each round, the skill stops for your decision: fix all, fix until clean, fix some, or fix none. When you say that the result is good, the skill stamps review first, then verify.
  - Before you decide, the skill lists the tasks to add and the requirements to change, for each problem that needs them.
  - **Fix all**: The skill makes all fixes. It also updates the documents and does the new tasks, so you do not run `ingest` or `apply` yourself. Then it checks again and stops.
  - **Fix until clean**: The skill repeats the fixes and the checks without a question, and gives a summary after each round. It includes new tasks and changed requirements. You see this option only when there is a must-fix problem. Problems that you decided not to fix do not count, and the skill does not fix them. When no must-fix problem remains, the skill stops for your decision.
  - **Validate what is fixed**: You see this option only when a fix stops in the middle: for example, you must choose a way, you must do a step yourself, or a document update is refused. The skill checks the fixes that are done. The open problem stays in the ticket.
- **Closing**: When neither station has a must-fix problem, one answer can do the stamps, the archive, and the commit. See "The closing in one answer" below.
- **Next**: After the stamps only, `archive` (in the worktree flow, `worktree-merge` first).
- **If something goes wrong**: The skill also stops after a clean round. It does not stamp or archive by itself. "Fix until clean" stops early in these cases: you must choose between two ways to fix a problem, a fix needs a `[M]` manual task, a document update or a schema switch is refused, the check of the change documents continues to fail, the build or a test continues to fail, a station finds a severe problem that the fixes did not cause, the must-fix count of a station does not go down, or a CRITICAL problem cannot be fixed. If you say that you do not want a fix that is not finished, or that you will not do its manual task, the skill puts back its edits, marks all tasks that it added as withdrawn, and checks them off. The other fixes can then continue to the check and the stamps. If you do not say so, a `[M]` task stays unchecked. Do not commit during the checks. A commit moves the changes out of the checked scope.

**The closing in one answer**: When neither station has a must-fix problem, the skill offers these closing options.

| Where | `[M]` tasks that are not checked | The checks before the archive have a question for you | Closing options |
| --- | --- | --- | --- |
| Main checkout | None | No | "Stamp, archive and commit", or stamps only |
| Main checkout | None | Yes | Stamps only |
| Main checkout | Some | Yes or no | Stamps only |
| Worktree | None | Not checked | "Stamp and commit", or stamps only. The archive comes after the merge |
| Worktree | Some | Not checked | Stamps only |

In these three cases, the table does not apply, and the skill offers the stamps only:

- There is no Git checkout of the code here.
- The closing leaves no file to commit. For example, the specs are on the Server and the code is already committed.
- The branch of the worktree is not `speclink/<change-name>`.

Other rules:

- **The checks come before the question**: There are three checks before the archive: tasks that are not done, spec changes that cannot go into the canonical specs, and other changes that must go into the archive first. When only the stamps are offered, the skill gives the reason in one sentence.
- **You see the list before you answer**: For an option with a commit, the skill first shows each file and the full commit message. The list includes the files that the stamps and the archive will change, and the uncommitted files that the two stations checked. After your answer, the skill does not ask again, and the commit has only the files in the list.
- **Type an option that has no room**: The question tool has room for only a few options. When there are more, "fix some" goes into the text of the question, and you type which problems to fix. If there is still no room, "fix none" goes there too.
- **A difference brings the question back**: When the files after the archive are not the same as in the list, the skill shows the updated list of files and the message, and waits for your answer before it commits.
- **A failure stops the closing**: When a stamp, the archive, or the commit fails, the skill reports the reason and stops. It does not do the later steps, and it does not undo the steps that are done.
- **No automatic push**: At the end, the skill tells you that the commit is not pushed. If you want to wait for CI before the stamps, do not choose an option with a commit. Commit and push first, and stamp after CI passes.

### <a id="review"></a>review: code review

Check the craft of the code, and record the problems by severity in a ticket.

- **When to use**: The change is large, crosses modules, or adds code that people will maintain for a long time. **Skip**: A small, low-risk change. Skipping is a valid choice, not a debt.
- **Input → output**: The changes from the start point that apply recorded → a `review.md` ticket. Problems have three levels: CRITICAL, WARNING, and SUGGESTION. The criteria are the convention documents of the repo, common code smells, and bug hunting.
- **Skill**: `/speclink-review <change-name>`
- **CLI**: `speclink review prepare` (`--base` and `--from` move the start point; the worktree skills use them), `scope`, `add-round`, `show`, `stamp`, `carry` (checks the stamps of both stations after a rebase; the `worktree-merge` skill runs it before the merge), `discard`.
- **Done**: When all code tasks are done and the last round has no must-fix problems (CRITICAL or WARNING), you can stamp. A SUGGESTION does not block the stamp.
- **Next**: If you also want `verify`, run it. If not, `archive`.
- **If something goes wrong**: If must-fix problems remain and you accept them, use `speclink review stamp --accept` to stamp with the problems. If a fix needs a new task or a changed requirement, the skill lists it before it asks you. When you choose to fix, the skill updates the documents, does the task, and checks again in the same run.

### <a id="verify"></a>verify: spec check

Compare the delivery with each spec of the change, one by one.

- **When to use**: The specs have many requirements, or spec match is the main goal of the delivery. **Skip**: A small, low-risk change.
- **Input → output**: All documents of the change and the frozen changes → a `verify.md` ticket.
- **Skill**: `/speclink-verify <change-name>`. You can also run it before the tasks are done, as a progress check.
- **CLI**: `speclink verify scope`, `add-round`, `show`, `stamp`, `discard`.
- **Done**: All code tasks are done, and the last round has no must-fix problems. A SUGGESTION does not block the stamp.
- **Next**: `archive`.
- **If something goes wrong**: The first round is a full check. Each later round looks only at the open problems of the last round and at new problems that the fixes caused. The must-fix count must go down in each round. If it does not, the station stops as "not passed", keeps the ticket, and gives no stamp. If a fix needs a new task or a changed requirement, the skill lists it before it asks you. When you choose to fix, the skill updates the documents, does the task, and checks again in the same run.

### <a id="quality-rules"></a>Rules for both quality stations

| | `review` | `verify` |
| --- | --- | --- |
| Question | Is the code well written? | Does the delivery match the specs? |
| Looks at | The changed code, against the repo conventions | Each spec of the change, against the changes |
| Output | `review.md` ticket | `verify.md` ticket |
| Stamp order | First | Second |

- **Start condition**: Only code tasks count. A `[M]` manual task that is not checked does not block a check or a stamp. Archive still needs it.
- **With both stations, fix everything first, then stamp both**: A stamp records the content of the files in scope. A fix for the second station makes the first stamp "changed since".
- **A stamp uses up the ticket**: One write adds the stamp and deletes the ticket (`review.md` or `verify.md`). Thus an archived change with stamps has no ticket files, and `show` reports no ticket after a stamp. That is normal. In local mode, the ticket text stays only in the Git history. In remote mode, you cannot read the ticket text after the stamp.
- **Only open tickets go with the archive**: You must ask for this with `--carry-review` or `--carry-verify`.
- **Files change after the stamp**: The card shows "Reviewed · changed since" or "Verified · changed since", and archive stops. The stamp deleted the ticket. Thus, to stamp again, run that station again from the first round. If both stations stamped, run both stations again from the first round.
- **Bring in the latest main branch before you run the stations**: If the main branch moves and changes a file in the scope of the change, and you bring it in after the stamp, the stamp becomes "changed since", even when the merge has no conflicts. Then you must run the stations again from the first round. To prevent this, commit the files of the change (new files too), then rebase onto the main branch or merge it. Then move the starting point of the stations to the new fork point with `speclink review prepare <name> --base <new-fork-point>`. If you do not, the first round counts the changes of the main branch as changes of this change. Commit first, because `prepare` treats uncommitted files as changes from before the work started. A worktree is the exception: `worktree-merge` checks the stamps when it merges. If the content did not change, the stamps stay valid. If files had a conflict, only those files are checked again. You run the stations again only when the check is not possible. See [the stamps after a merge](#stamps-after-merge).
- **If the project has CI, wait until CI passes on all platforms before you stamp**: A stamp records the content of the files in scope. If you change one line for CI after the stamp, the stamp becomes "changed since".
- **Archive stops at an open ticket**: Go back and stamp, give up that station with `discard`, or take the ticket with `--carry-*`.

On cards and in the tray panel, the review stamp and the verify stamp show side by side, review first. The tray panel opens from the Speclink icon in the macOS menu bar. It shows the changes and the quality stations of each project without the main window.

<img src="assets/screenshots/en/desktop-tray.png" width="280" alt="The Speclink tray panel, with the changes grouped by Proposed, In progress, Ready, and Discussions" />

### <a id="archive"></a>archive: archive

Merge the delta specs into the specs, and move the done change into the archive.

- **When to use**: All tasks are done (`[M]` manual tasks too), the document checks pass, the plan is not out of date, and the quality stations that you chose are complete. **Skip**: Some tasks are not done, `validate` fails, or the requirement still changes.
- **Input → output**: A change that is ready → updated specs and `speclink/changes/archive/<date>-<name>/`.
- **Skill**: `/speclink-archive <change-name>`. Before the archive, it uses `plan` to show the archive order. After the archive, it names the next change that is ready to start.
- **CLI**: `speclink archive <name>`. You can give several names, or use `--all` to archive every change that is ready. Remote mode archives one change at a time.
- **Done**: The command succeeds, shows the merge counts for the specs, and the change is in the archive. If the change came from a concluded discussion and it is the last open change of that discussion, the discussion goes into the archive too (not when the discussion has `hold`).
- **Next**: Commit with `/speclink-commit` or your own method.
- **If something goes wrong**:
  - Do not use `--no-validate` or `--mark-tasks-complete` to skip work that is not done.
  - The plan is out of date: go back to `drift` or `ingest`. Do not force the archive.
  - A stale stamp or an open ticket stops the archive: see [Rules for both quality stations](#quality-rules).

**Options and summary**:

- When the skill asks you to choose (required documents are not complete, tasks are not done, the archive order hint, the delta specs are not complete), each option has one sentence about what happens when you choose it, and the recommended option comes first. For example, if tasks are not done and you choose to archive anyway, the archive stops first. It continues only when you also agree to mark all tasks done.
- The summary after a successful archive has one more item: the behaviors that are in the specs from now on. It groups them by spec, gives one requirement on each line, and marks each one as added, modified, removed, or renamed. When there are no delta specs, it says that this archive changed no spec. When you skip the spec sync, it says that the specs were not updated.

The desktop app shows archived changes and archived discussions on the Archived page, in two tabs.

Above the list of archived changes, the "Process cost (median)" summary shows the medians of all archived changes: document lines (with the P90), tasks, the days from created to archived, and the quality gate rounds. Each number shows how many changes it uses. A search does not change the summary. Only the changes that this version archives have the hours and the rounds. In remote mode, the app does not show the summary.

![The Archived page in the desktop app, with the Archived changes and Archived discussions tabs](assets/screenshots/en/desktop-archived.png)

### <a id="validate"></a>validate: format check

Check the format, the required sections, and the rules of a change or of the specs. It also finds, early, the deltas that archive would reject: a target requirement that does not exist, a name conflict, or a removed scenario without a declaration.

- **When to use**: After a proposal, after a document update, and before archive. Do not skip it before a delivery.
- **Skill**: No separate skill. `propose`, `ingest`, and `archive` call it.
- **CLI**: `speclink validate <name>`. For all specs: `speclink validate --specs --all --strict`.
- **Done**: The exit code is 0, and the output shows valid.
- **Next**: `analyze`, the work, or `archive`.
- **If something goes wrong**: Fix the documents from the error message, then run it again.

### <a id="analyze"></a>analyze: cross-check

Compare the proposal, design, specs, and tasks, and find four types of problems: coverage, consistency, ambiguity, and gaps.

- **When to use**: After a proposal or an ingest (the skills run it for you). It is not a code test.
- **Skill**: `/speclink-analyze <change-name>` (Claude only; Codex, GitHub Copilot, pi, and Cursor use the CLI).
- **CLI**: `speclink analyze <name> [--json]`
- **Done**: No CRITICAL. You read each WARNING and SUGGESTION and decide what to do.
- **Next**: Fix the documents, or `apply`.
- **If something goes wrong**: If a CRITICAL exists, fix the documents before you start the work.

### <a id="audit"></a>audit: security check

Check the code changes that are not committed yet, from a security view: dangerous defaults, type confusion, and silent failures.

- **When to use**: The change touches authentication, permissions, settings, outside input, or public interfaces. When `speclink/config.yaml` has `audit: true`, `apply` also uses a short version of this check during the work. **Skip**: Changes to documents only.
- **Input → output**: `git diff HEAD` (changes that are not committed yet) → a list of problems by severity. It does not change the state of a change, and a change does not have to go through it.
- **Skill**: `/speclink-audit` (no change name)
- **CLI**: No `speclink audit` command exists.
- **Done**: Each problem shows the location, how someone can misuse it, and how to fix it. Or the report says that no problems exist.
- **Next**: Fix the problems, then go back to `apply` or run the tests.

### <a id="commit"></a>commit: scoped commit

Commit only the files that belong to one change.

- **When to use**: You want a commit that holds only one change. **Skip**: You have your own commit method. A change does not have to go through this stage.
- **Input → output**: The change name, the Git status, and the task evidence → a file list that you approve, and one commit.
- **Skill**: `/speclink-commit <change-name>`. It also supports "archive first, then commit both". The skill only commits. It does not push.
- **Commit message**: The subject follows the commit convention that the instruction files of the project state (for example, `CLAUDE.md` or `AGENTS.md`). If they state none, the subject is `speclink(<change-name>): <summary>`. The skill does not infer a convention from past commits. The body always has `Change: <change-name>` and `Tasks: <completed>/<total> complete`. It also has `Archived: yes` when the archive ran first. Thus you can find the commit later by the change name. If you change the message when you confirm, the skill commits your message.
- **Only the files that you approved**: Other files that you staged before do not go into the commit. They stay staged.
- **No second question after the quality stations**: When you choose a closing option with a commit in [`quality`](#quality), you already saw the full list and the message there, so the commit does not ask again. It asks only when the files are different. When you run this skill yourself, it asks as usual.
- **CLI**: The skill uses `speclink list --json`, `speclink evidence show <name> --json`, `speclink artifact cat`, `speclink plan`, and Git to find the files. It does not use `git add .`.
- **A commit in a remote project holds only code**: The spec changes are not in the checkout. The Server keeps the documents and the evidence of the change, and each edit is on the Server at once. Thus the commit holds only code files. A commit in a local project holds the code and also the documents under `speclink/changes/<name>/`.
- **The landing report after a commit**: After the commit succeeds, the skill runs `speclink change landed <name> --commit <commit>`. It records the commit that the code of the change landed on. In the worktree flow, a commit on the branch is not the landing yet. `/speclink-worktree-merge` reports it after the merge, and it also records the branch with `--branch`. The verb only records. It checks nothing: it does not check that the commit is on the main branch, and it does not block a later step.
- **Done**: The commit holds only the files that you approved, and the skill reports the hash and the message.
- **Next**: Continue with `apply`, or `archive`. A commit does not replace the archive.
- **If something goes wrong**:
  - If the list has files that do not belong, leave them out. Do not overwrite or delete them.
  - In a local project, the `.meta.yaml` of the change has one uncommitted edit after the landing report. This is normal. It goes into the next commit of this change.
  - The landing report is refused (for example, by an older Server that does not have this verb): the skill tells you the message and continues. The commit stays as it is. With "archive first, then commit", the skill does not report, because the change is already in the archive.

### <a id="config"></a>config: workflow settings

Write the project context and rules from the code into `speclink/config.yaml`, so that the documents from the agent fit this repo.

- **When to use**: When you start with Speclink, or after the project conventions change. **Skip**: The defaults are sufficient.
- **Input → output**: The code, package settings, README, and tests → a diff that you approve.
- **Skill**: `/speclink-config`
- **CLI**: `speclink workflow-config show`, `set`, `context`, `rules`. For the fields, see [Configuration](configuration.md).
- **Done**: You approve the diff, and the skill writes it.
- **Next**: Go back to any stage. New documents use the new settings.
- **If something goes wrong**: Run it again to correct a wrong setting. Existing changes stay the same.

### <a id="manual"></a>manual: manual

Generate a manual for people from the specs (`speclink/manual/`), or get a tour of the system in the conversation.

- **When to use**: You need a manual, or a tour for a new person. Or, after an archive, you want to know which manual pages can be stale. **Skip**: No specs describe user-facing behavior, or nobody reads the manual.
- **Input → output**: Only the specs. It does not read the README, docs, or code → manual pages (with a home page and a source page). The tour mode writes no files.
- **Skill**: `/speclink-manual` (generate), `/speclink-manual tour` (tour)
- **CLI**: No `speclink manual` command exists. The Manual page of the desktop app shows the manual.
- **Done**: The summary shows the counts of new, rewritten, and unchanged pages, and the pages that can be stale.
- **Next**: Commit the manual changes. Remote projects cannot generate a manual yet. The tour works.

![A manual page in the desktop app, with the page list, the content, and the source spec](assets/screenshots/en/desktop-manual.png)
- **If something goes wrong**: Manual pages are normal files. Delete or restore them.

### <a id="lookup"></a>lookup: spec lookup

Answer "what do the specs say about this now, and is a change about to change it". It reads the specs, the open changes, and the discussions, and it gives a source for each statement.

- **When to use**: Before a discussion, a proposal, or an acceptance check, when you want to know the current rules for one topic. It works in local projects and in remote projects.
- **Input → output**: A question → an answer in the conversation. Each statement shows its source: a spec (in effect), an open change (not in effect yet), or a discussion (decided, not in a spec yet). The skill writes no files and reads no code.
- **Skill**: `/speclink-lookup <question>`
- **How it differs from trace and manual**: `lookup` tells what the specs say now. `trace` tells how a feature came to be. `manual` generates a manual, or gives a tour from the start.
- **Next**: Nothing is needed. To know how a rule came to be, use `trace`.

### <a id="trace"></a>trace: trace

Answer "how did this feature come to be, and why does it work this way". It goes back from the specs to the archived changes, the discussions, and the code.

- **When to use**: You take over a feature that you do not know, or you want to change a design. It works in local projects and in remote projects.
- **Input → output**: A capability name or a question → a trace chain: which changes, which discussions, and which files, each with its source.
- **Skill**: `/speclink-trace <capability or question>`
- **CLI**: `speclink trace <capability> [--json]`
- **If no source has the answer**: When all sources are searched and a point of the question still has no answer, the skill says that it found nothing for that point. It lists the places that it searched, and it does not fill the point with a guess.
- **Next**: To change something, use `discuss` or `propose`.

### <a id="plan"></a>plan: execution order

Put all open changes in an execution order.

- **When to use**: You have several changes and do not know which one comes first. The skills also use it: propose records dependencies at the end, apply checks it before the work, and archive shows the order before and after.
- **Input → output**: All open changes and their declared dependencies → an order that shows:
  - Waves. The changes in one wave can run in parallel.
  - The blockers of each change.
  - The next change that is ready.
  - The archive order when two changes touch the same requirement.
- **Skill**: No separate skill.
- **CLI**:
  - `speclink plan [--json]`
  - Declare a dependency: `speclink change depends <change> --on <prerequisite>` (add `--remove` to drop it)
  - Change the order in one column: `speclink change rank <change> --before <other-change>` (or `--after`)
  - Use the stricter overlap rule: `speclink plan --strict-overlap`. When two changes touch the same capability, the later one moves to the next wave.
  - These commands work in local projects and in remote projects.
- **Next**: Start the change that `next` names. In the desktop app, the Plan document and the Plan row of the change detail page show the same data.

## <a id="discussion-outcomes"></a>Discussion outcomes

| Outcome | When | How | Result | Next step |
| --- | --- | --- | --- | --- |
| New change, all documents at once | The conclusion is clear, and you want all documents now | `/speclink-propose --from-discussion <slug>` | Creates and links the change, and writes all documents for the work. When the conclusion has several cuts, each cut gets its own change, [all in one run](#propose) | After the checks pass, you decide when to `apply`. When everything is settled, `discuss` [offers this as an option](#discuss) |
| New change, placeholder first | You want the change now and the full proposal later | `speclink discuss promote <slug> [--name <change-name>]` | Creates the change, fills the Why of the proposal from the conclusion (or from the topic when no conclusion exists), and marks the discussion as promoted. **Not ready for the work yet** | Run `propose` on this change to complete the documents |
| Merge into an existing change | The conclusion corrects an active change | `speclink discuss link <slug> <change>` → `/speclink-ingest <change>` → `speclink discuss seal <slug> <change>` | `link` adds only the source link. `ingest` writes the content into the documents. `seal` marks the discussion as promoted | Go back to `apply` |
| Do not do it | The discussion has content, but the decision is "no" | `speclink discuss archive <slug>` | Keeps the conclusion and the reasons, and creates no empty change | None |

- A discussion does not have to end before you promote part of it.
- One discussion can produce several changes. When the conclusion has several cuts, keep the discussion open with `speclink discuss conclude --hold`. For the last cut, add `--last` (`discuss promote`, `new change --from-discussion`, and `discuss seal` accept it).
- The last cut is the one after which no cut is left to promote. Its number does not matter. While a [cut that waits](#discuss) is left, do not add `--last`, and the discussion stays open. When the condition is met, name that cut and run `propose` again.
- When the discussion has a conclusion and no `hold`, and its last linked change goes into the archive, the discussion goes into the archive too.
- If a discussion went into the archive by mistake, run `speclink discuss restore <slug>`. The discussion becomes a live record again. When one slug has several archived records, the verb takes the newest one. The content of the record does not change.
- If a cut that you spun out under other names (a change got another name, or one cut became several changes) is still in the list of cuts that are not spun out, run `speclink discuss set-cut <slug> "<cut>" <change>...` with the names that you really used. Do the same for an older discussion. Do not conclude the discussion again to change a name: a new conclusion gives the flag for a refresh to every change in progress that the discussion spun out.
- After `link`, do not `seal` first and add the content later. A seal means that the decision is already in the documents.
- To find an old decision, run `speclink discuss search <keyword>`. It searches open and archived discussions.

## <a id="recovery"></a>When something goes wrong

| Problem | What to do |
| --- | --- |
| After promote, the change has only a proposal skeleton | Run `propose` on the same change. Do not `apply` directly. |
| A discussion conclusion must go into an existing change | `link` → `ingest` → `seal`. You need all three. |
| The change stopped for a while | Run `drift` first. For light, go back to `apply`. If the plan is out of date, use `ingest`. |
| The requirement changes during the work | Use `ingest` to update the documents, run `analyze` and `validate`, then go back to `apply`. |
| `apply` reports missing documents | Go back to `propose` and complete them. |
| `apply` reports that another change blocks this one | Do the blocking change first, or drop a dependency that you do not need with `speclink change depends --remove`. |
| A wrong task check, or work that you rolled back | `speclink task undone --change <name> <number>`. |
| You started a change by mistake | `speclink in-progress remove <name>`. This works only if you changed nothing. |
| The remote read-only projection is stale or changed | Do not edit the projection. Get the instructions again to refresh it. |
| `analyze` reports a CRITICAL | Fix the coverage, consistency, and gap problems in the documents before the work. |
| Files changed after a stamp | Run that station again from the first round, then stamp again. If both stations stamped, run both again. |
| An open ticket stops the archive | Go back and stamp, give up that station, or take the ticket with `--carry-*`. |
| Archive fails in a worktree | Run `worktree-merge` first, then archive in the main checkout. |
| Archive reports a stale or incomplete delta | Go back to `drift` or `ingest`, correct the delta, and run `validate`. |

## <a id="limits"></a>Current limits

- `validate` and `analyze` check only the documents. They are not code tests, and they do not show that the code matches the specs. The quality stations check the code.
- When you check a task on a remote board in the desktop app, the app does not report the touched files (the CLI does). For other limits, see [Product status](product-status.md).

## <a id="related"></a>Related documents

- [Getting started](getting-started.md)
- [Remote getting started](remote-getting-started.md)
- [Configuration](configuration.md)
- [Product status](product-status.md)
- [Verb and flag contract](verb-contract.md)
