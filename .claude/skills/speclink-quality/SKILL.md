---
name: speclink-quality
description: "Use when both quality stations should run over one change, pausing after every round for the user's call: both check without stamping, their findings are reported together and the skill stops — for only one station, call review or verify directly."
license: MIT
compatibility: Requires speclink CLI.
metadata:
  author: speclink
  version: "v1.75.0"
  generatedBy: "Speclink"
---

**Conversation language**: write to the user in the language they use with you — progress updates, questions, and summaries. This skill is written in English, and its example messages show structure, not language: translate their prose, and keep commands, file paths, code, and fixed tokens (severity labels, status words) as they are. When a step sets the language of its own output — a document, a report, or the way it presents results and asks about them (for example through `locale`) — that step decides for that output. When you edit a document that already exists and no step sets its language, keep the language it is written in. When you run in a forked context that cannot see the conversation, use the language of the request you were given.

**Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

Run both quality stations over one change as a single pass that pauses after every round: `/speclink-review` and `/speclink-verify` each do their checking WITHOUT stamping, then this skill reports both stations' findings together and STOPS for the user's call on what to fix, when to stamp, and whether to archive and commit. Nothing is fixed, stamped, archived or committed without their answer. Use this when both stations are known up front to be in play. Running only one station does not go through this skill — call that station directly and let it keep its own stamp-when-clean default and its own way of sending sub-agents.

**Input**: Optionally specify a change name after `/speclink-quality` (e.g., `/speclink-quality add-auth`). If omitted, check if it can be inferred from conversation context. If vague or ambiguous, resolve it BEFORE step 1: run `speclink list --json` and prompt with the available changes, then pass the same name to every station call.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response.

**What this skill owns**

The ORDER of the two stations, the moment their sub-agents go out, the pause that ends every round, the closing options of that pause (steps 4 and 8), and the main-branch comparison before the first round (step 1) — nothing else. What each station checks, how it freezes its scope, what its briefs say, how it records its ticket, how it triages findings and what its stamp means all belong to `/speclink-review` and `/speclink-verify` — this document never restates them, and when it appears to disagree with a station's own instructions, the station wins. Follow each station's skill as written; this skill only decides when each step of a station runs, when the sub-agents are sent, which exit a station takes, and when to hand the decision back to the user. For a closing option that archives or commits, this skill decides when it is offered, what is on screen before it and what a failure stops; the archive and the commit themselves are the steps of `/speclink-commit`, run as written there.

**Why the order matters**

A station's stamp freezes the content fingerprint of the files in its scope. Every edit after that — including the fix for the OTHER station's findings — turns the stamp stale ("done, but changed since"). Holding BOTH stamps until every fix has landed and been re-validated keeps both green all the way to archive: no stamp exists yet when a fix lands, so no stamp can go stale. The tickets are written review first, verify second; the checks themselves do not depend on each other, so their sub-agents run at the same time.

**Why every round pauses**

Which findings are worth fixing, and whether the change is ready to stamp, are the user's calls — not this skill's. So every round ends the same way: report both stations, then stop and ask. Never fix a finding, stamp a station or recommend your way past a decision on your own initiative. A clean round is not an exception: "both stations green" is something to report and wait on, like everything else. The one exception is an answer the user gives at a pause: **Fix until clean** (step 4) answers the rounds after it in advance, and step 6 says when the pause comes back.

**Entry condition**: the change's code tasks are all complete (`codeRemaining` is 0 in the apply payload; `[M]` manual tasks are excluded and may still be open — say so in the report when they are). That is the stations' own precondition — when it is not met, each station shows its own behavior (review refuses and stops; verify reports a mid-flight check-in instead of landing a ticket): relay that outcome verbatim. This skill adds no gate of its own, never pre-checks on the stations' behalf, and never swallows a station's error.

**Steps**

1. **Prepare both stations**

   **Compare with the main branch first — first round only.** Skip this on later rounds, and when either station already has a ticket (`speclink review show "<change-name>" --json` or `speclink verify show "<change-name>" --json` shows one): an open ticket's snapshot is bound to the current starting point. Otherwise run it before the first round freezes any scope: a rebase after the stamps turns them stale (see **Why the order matters**), at the cost **Changed your mind after a stamp** describes.

   - Find the main branch. Inside a linked worktree, it is the branch the main checkout is on: the first entry of `git worktree list --porcelain`, then `git -C <main-checkout> branch --show-current`; a `speclink/*` branch or empty output counts as no main branch. Elsewhere, it is the branch that `git symbolic-ref --short refs/remotes/origin/HEAD` names, without its `origin/` prefix, or else a local `main` or `master`. Compare against the local branch of that name; the comparison reads local refs only and does not fetch.
   - The current branch (`git branch --show-current`) is the main branch, or no main branch can be found → continue without a pause.
   - Otherwise find the fork point with `git merge-base HEAD <main>`, then make two lists: the files the main branch changed since it (`git diff --name-only --no-renames <fork-point> <main>`), and the files this branch changed since it — committed and uncommitted changes to tracked files (`git diff --name-only --no-renames <fork-point>`) plus new files that git does not track yet (`git ls-files --others --exclude-standard`).
   - The two lists share no file → continue without a pause.
   - They share files, on the `speclink/<change-name>` branch of a linked worktree → list the shared files and continue without a question.
     Say in one sentence that `/speclink-worktree-merge` checks these files when it merges, so a rebase does not cost the stamps.
   - They share files, on any other branch → pause before any station runs: list the shared files, say that a rebase after the stamps would turn them stale and that a new stamp re-runs both stations from a first round, and recommend rebasing onto the main branch (or merging it in) first, with the change's files committed beforehand (new files included). Wait for the user's answer (see **Asking the user**) before you continue.
   - The user rebased or merged → before you run `speclink review prepare`, make sure the change's files, new files included, are committed: it records every uncommitted file as dirty at start, and the first round would then stop with `needsInput` on the change's own files. Files still uncommitted → ask the user to commit them, or commit them on the user's say-so. Then find the new fork point with `git merge-base HEAD <the-branch-rebased-onto-or-merged>` and move the stations' starting point to it with `speclink review prepare "<change-name>" --base "<new-fork-point>"` — otherwise the first round counts the main branch's own changes as this change's. If it fails, report its error and the fork point, and run that line again once the cause is cleared, before any station runs.

   This skill compares and recommends: it never rebases, merges or pushes on its own. After the user rebases or merges, its only follow-ups are the commit check and the starting-point reset above.

   Then, for the same change, walk `/speclink-review` steps 1–4 (choose the change, the code-task gate and the project review rules, the ticket check and the frozen scope, the artifacts), then `/speclink-verify` steps 1–5 (choose the change, the status, the artifacts and task progress, the branch on the call, the frozen scope), each exactly as its skill writes them. When a station stops during its preparation — a refusal, a mid-flight check-in, `needsInput`, a scope failure — relay its outcome verbatim and follow what that station says; send no sub-agent for either station — a round checks both stations or neither, and the resume rule for an empty validation patch is the one exception.

2. **Send the three checks in one message**

   Compose the review station's Standards and Correctness briefs (review step 5) and the verify station's checking brief (verify step 6), each by its own station's rules, and send all three read-only sub-agents in ONE message — do not wait for the review ticket before sending the verify check. Each sub-agent carries its own station's model: the two review sub-agents the `subagentModel.review.claude` cell, the verify sub-agent the `subagentModel.verify.claude` cell, by the stations' **Sub-agent model** rules. If your harness cannot spawn sub-agents, or cannot send three at once, fall back the way the stations do: run the three checks yourself one after another and keep each report separate.

   When the harness refuses the model name of any of the three, follow the stations' **Sub-agent model** rule for a refused name, for both stations at once: neither ticket records this round, also not the reports of the sub-agents that did run — a round checks both stations or neither. This both-stations rule is the one place this skill adds to a station's rule, and it takes precedence over the guardrail against restating one.

3. **Close both stations, review first, no stamp**

   Once all three have reported, finish `/speclink-review` steps 6–9 (present, triage, record the round), then `/speclink-verify` steps 10–13 (report, triage, record the round): the review ticket is written first, the verify ticket second. At each station's closing question, take the **stop without stamping** exit — the tickets and their frozen snapshots stay for the rounds that follow. A clean pass takes the same exit; each station's own quality-timeline exception covers it.

   Do not ask the user anything between the two stations: apart from step 1's main-branch comparison, which runs before any station starts, this skill's only pause before the stamps is step 4, and it takes priority over the stations' own closing questions. After the stamps, step 8 asks only when the files came out different.

4. **Stop and ask — the round's pause**

   Both stations have reported. Summarize their findings TOGETHER — grouped by station, must-fix separated from the rest — and keep the review station's opening line that names the review rules it applied, plus each station's **Sub-agent model** line (the review one right after the rules line). List on their own, ahead of everything else, the findings whose fix would touch an artifact (specs, design, tasks): the user decides those first, and the stations' verification gates say how such a fix is handled. When the fix adds a task or changes what a Requirement means, show under it the tasks to add and the Requirements to change, as the gate says: the user's answer authorizes them. A severe problem that a station left out of its ticket, because the fixes did not cause it, is listed here too, word for word: no ticket holds it. Then STOP: put the next step to the user (see **Asking the user**). Make no edits before the answer arrives.

   The options:

   - **Fix everything** — every finding from both stations, the listed tasks and Requirement changes included.
   - **Fix until clean** — offer this option only when the round left at least one must-fix finding. This round and every later round count as a **Fix everything** answer, fixes that add a task or change what a Requirement means included, until both stations have no must-fix finding or a stop in step 6 applies. The option's description says so.
   - **Fix a selection** — the user names which ones; the rest stay in the tickets, unfixed.
   - **Validate what is fixed** — offer this option only when a **scope changed** stop led to this pause and chosen fixes are in place. It passes both stations' **Verification gate** on those fixes and goes to step 6. The finding that stopped the run stays in its ticket, unresolved, and does not count as passed on; that fix is first handled as the gate says for a fix that stopped halfway, and its `[M]` tasks stay as they are.
   - **Fix nothing and stop** — end the pass right here. Both stations already left through their **stop without stamping** exit, so both tickets and their frozen snapshots stay on disk, no stamp lands, and nothing is archived.
   - **Go to the closing stamps** — offer this option ONLY when both stations' must-fix sets are empty. While any must-fix is outstanding it is not on the menu: must-fix-cleared-before-the-stamp is the stations' rule and this skill does not route around it. When must-fix findings the user passed on still sit in a ticket, the option must say so up front: that station's stamp lands **with reservations** (the station's `--accept`), and choosing the option here IS the explicit say-so the stations require — never presume it from anything less. Leftover SUGGESTION-level findings are not reservations: a station whose ticket carries only SUGGESTIONs stamps clean, no authorization needed. When the repository has CI configuration (for example, workflow files under `.github/workflows/`, a `.gitlab-ci.yml` file or a `.circleci/` folder), the option's description adds: "Recommended: commit and push first, then confirm that CI passed on every platform for that commit — a fix for CI after the stamps turns them stale." This adds no question and no option, and the skill neither pushes nor checks CI status itself.

   Options with nothing to act on simply do not appear — a round where both stations found nothing offers **Fix nothing and stop** and the closing options.

   The question tool takes fewer options than the menu holds → name options in the question's text instead, and say that the user can type them. Move them in this order until the rest fits: **Fix a selection** (the user types which findings), then **Fix nothing and stop**. An option that commits and **Go to the closing stamps** always stay options.

   **One answer for the whole closing.** When **Go to the closing stamps** is on the menu, an option that also commits can stand before it. The table decides; a linked worktree is any checkout that is not the first entry of `git worktree list --porcelain`. Three cases leave **Go to the closing stamps** alone, whatever the table says:

   - There is no git checkout of the code.
   - The closing would leave no file to commit: the specs are on the Server, and no uncommitted file belongs to the change.
   - The run is in a linked worktree on another branch than `speclink/<change-name>`: `/speclink-commit` would report the landing there before any merge.

   | Where the run is | Unchecked `[M]` tasks | The pre-archive checks have a question | Closing options |
   | --- | --- | --- | --- |
   | main checkout | none | no | **Stamp, archive and commit**; **Go to the closing stamps** |
   | main checkout | none | yes | **Go to the closing stamps** only |
   | main checkout | some | either | **Go to the closing stamps** only |
   | linked worktree | none | not run | **Stamp and commit**; **Go to the closing stamps** |
   | linked worktree | some | not run | **Go to the closing stamps** only |

   Do this before the question:

   1. In the main checkout, run the three checks of step 7a in `/speclink-commit`: **7a-i. Incomplete task handling**, **7a-ii. Delta spec completeness check** and **7a-ii-b. Plan order hint**. Here they only find out whether there is something to ask: put none of their questions to the user.
   2. **Go to the closing stamps** stands alone → say why in one sentence: name the open `[M]` tasks, what a check found, for example the changes that have to be archived first, or which of the three cases applies.
   3. An option that commits is on the menu → build the commit plan and the commit message by steps 2 to 6 of `/speclink-commit`, and output both in full as visible text. Show each file on its own line, from `git -c core.quotepath=false status --porcelain --untracked-files=all`: the short form shows a new folder as one line. Two kinds of uncommitted files belong to the change also when the evidence record does not hold them:
      - every file in the `scope` of any round of either ticket (`speclink review show "<change-name>" --json` and `speclink verify show "<change-name>" --json`), an earlier run's fixes included: a stamp covers these files;
      - every file that the fixes of this run changed, regenerated files included.

      Show the plan and the message as they will be after the closing:
      - The stamps change the change's data file and delete its two tickets; a ticket that git never tracked leaves no line.
      - An archive adds more. The change folder moves into the archive under the name `<date>-<change-name>`, with today's date; the template of step 7a-iii leaves the date out. The canonical spec of each name in `deltaCapabilities` changes. The message is the one of step 7a-iii, with its `Archived: yes` line.
      - The record of each source discussion (`fromDiscussions` of the change's entry in `speclink list --json --detail`) moves into the discussion archive with the change, its creation date in front of its name, when all of these hold: its conclusion is written, no hold keeps it live, no other active change names it in its `fromDiscussions`, and `skipped` in `speclink plan --json` is empty — a change whose data cannot be parsed counts as naming it.

   **Stamp, archive and commit** stamps both stations, archives the change and commits the files shown and no other file, not even one that is already staged. **Stamp and commit** leaves the archive out: it waits for the merge. The description of either option says that nothing is asked in between unless the files come out different, and that nothing is pushed; the reservation note and the CI note of **Go to the closing stamps** stand in it as well.

   **Findings the user passed on earlier.** In this step and in step 6, the must-fix set leaves out the must-fix findings that a ticket carries as `(accepted)`. **Fix everything** and **Fix until clean** do not touch them; the user names one under **Fix a selection** to have it fixed after all.

   **Top-severity findings left unfixed are confirmed here, once.** When the answer — **go to the closing stamps**, an option that commits, or **fix a selection** — leaves must-fix findings of the top severity unfixed, list each one verbatim and ask once whether to accept them (see **Asking the user**). Only a yes goes on; a no returns to the options above. Every later `/speclink-review` call in this run then states that the top-severity findings were listed verbatim and confirmed one by one, and names them — that hand-over is the confirmation the review station would otherwise ask for.

   A **fix everything**, **fix until clean** or **fix a selection** answer continues to step 5; **validate what is fixed** goes to step 6; **fix nothing and stop** ends here; **go to the closing stamps**, **stamp, archive and commit** and **stamp and commit** jump to step 7.

5. **Fix exactly what was chosen**

   Fix the findings the user picked, and only those. Fixes happen HERE in the main thread following the project's TDD discipline — the stations' checking passes never edit files. Then pass both stations' **Verification gate** before moving on — the gate decides which tests run, what the report names and how an artifact edit is handled.

   A fix that adds a task or changes what a Requirement means is finished here as well, by the gate's own steps, and the user runs no other skill for it. When the gate ends the stations as **scope changed**, start no new round and go back to step 4's pause: say what is done and what is missing. When the user supplies what was missing and picks a fix option again, the stopped fix goes on from there.

6. **Another round, still no stamp**

   Repeat steps 1–3: prepare both stations (their scopes now freeze validation patches that cover every fix made since their frozen points — including the ones the other station's findings asked for), send the three checks in one message, then close the review station and the verify station, each through the **stop without stamping** exit. Then go back to step 4: the round ends in the same pause whatever it found, unless **Fix until clean** is on. A clean round pauses too — report that both stations are green and let the user decide whether to close out.

   **While Fix until clean is on**, report a summary after each round instead of asking, then go to step 5 with every finding of that round except those step 4 leaves out. The summary gives the round's number, the findings that were fixed, how many must-fix findings are left, the artifact passages that changed and the tasks that were added; it also shows step 4's tasks and Requirement changes for the fixes that come next. Stop at step 4's pause, and say why, when one of these applies. When the stop comes from the gate, first finish what the gate says to finish:

   - both stations' must-fix sets are empty;
   - a fix can go two or more ways and the user has to choose;
   - a fix needs an `[M]` manual task;
   - a write-back or a schema switch is refused, or `speclink validate` still fails after its errors were corrected;
   - the build or an affected test stays red after you tried to fix it — show the failure;
   - a station ended as **scope changed / failed** over a severe problem that the fixes did not cause — list the problem word for word;
   - a station still has must-fix findings, and no fewer than in the round before;
   - a finding of the top severity cannot be fixed — list it verbatim.

   The pause turns the option off; the user's next answer decides again. The option never stamps, archives, commits or pushes.

7. **Closing stamps, back to back**

   Only on the user's say-so. Re-enter review, then verify, telling each station explicitly that this is the quality timeline's **closing stamp call** — that phrase switches off their defer-the-stamp exception for this one call. Where a ticket still carries must-fix findings the user chose to leave, relay their step-4 answer as the explicit authorization to stamp **with reservations** (the station's `--accept`) — and, for the review station, the step-4 hand-over of the top-severity findings; a reservation stamp never lands unannounced. A ticket left with only SUGGESTION-level findings stamps clean without `--accept`. Each station's own rules then decide the mechanics: an untouched last round whose must-fix set is empty stamps directly; content that moved since gets one validation pass in the same call, and the cleared round stamps immediately. Do NOT edit anything from here to archive — with zero edits between them, both stamps stay green.

8. **After the stamps**

   The answer was **Go to the closing stamps** → both stamps are green: recommend `/speclink-archive` and leave the run to the user. When the change still carries unchecked `[M]` manual tasks, the recommendation says so: the manual work has to be completed and those tasks checked off before archive will let the change through.

   The answer was an option that commits → go on without another question. The user confirmed the plan and the message in step 4, and this skill hands that confirmation over to step 7 of `/speclink-commit`:

   1. **Stamp, archive and commit** → archive the change by step 7a of `/speclink-commit`. **Stamp and commit** → skip this step.
   2. Stage and commit by steps 8 to 10 of `/speclink-commit`. Step 7 there compares the uncommitted files with what step 4 showed, once. When they came out different, it shows the updated plan and message and asks: commit only after the answer, and ask nothing more about that content.
   3. Show the commit, and say that it is not pushed. This skill does not push.

   A step fails → stop there: report the message word for word, run none of the steps after it, and undo nothing that is done.

   - A stamp is refused → no archive and no commit.
   - The archive is refused → no commit; the stamps stay. Say which ways on the message names.
   - The commit fails after the archive, for example in a pre-commit hook → the archive stays. List the files that are not committed yet, and show the command of step 9 of `/speclink-commit` that commits these files alone: the user runs it once the cause is fixed.

**Merge recheck**

`/speclink-worktree-merge` can have both stations check again the files that a merge changed. Such a call says that it is a merge recheck and gives the pre-merge HEAD and a list of files, and when its first round starts, both stations have a stamp and neither has a ticket. The steps above hold for it, and where they disagree with this section, this section holds:

1. Before the first round, move the stations' starting point: `speclink review prepare "<change-name>" --base "<pre-merge-HEAD>"`. It fails → report its message word for word and stop; send no sub-agent.
2. Skip step 1's main-branch comparison.
3. Every round calls both stations as a merge recheck with the file list; their own **Merge recheck** section says what they check, and how they go on without a question when another active change also claims a file. The three checks go out in one message, and the review ticket before the verify ticket, as always.
4. Neither station has a must-fix finding → do not pause and do not stamp. Both tickets stay, and the run goes back to `/speclink-worktree-merge`.
5. A station has a must-fix finding → step 4's pause, with no closing option: only the fix options and **Fix nothing and stop**. **Fix a selection** can leave SUGGESTION findings out, but no must-fix finding: say so in its description. The next round checks the listed files and the files that the fixes touched.
6. The user stops while a must-fix finding is left → tell `/speclink-worktree-merge` which ones; that skill discards the tickets.

A ticket that such a call left behind does not belong to an ordinary run. Each station's **Merge recheck** section tells how to find one. Look before the first round, for both stations. Either station has one → stop as that section says, for both.

**Resuming after an interrupted session**

A session closed in the middle of a fix round resumes by running `/speclink-quality` again. The tickets live in the change folder and the frozen snapshots in `.speclink/review-scopes/<change>/`, so each station's scope sees its ticket and freezes a validation patch that holds every fix landed before the close. A resumed run adds three rules to the steps above:

- Pass both stations' **Verification gate** before step 1 — the earlier session's test state is unknown, and a fix the gate still needs must land before the scopes freeze.
- A station whose validation patch has no files while its last round still carries must-fix findings may still have an artifact fix to judge, because the patch leaves the spec documents out.
  List the change folder's uncommitted and untracked files with `git status --porcelain -- "speclink/changes/<change-name>/"`, the two tickets left out. Git cannot tell whether those changes came before or after the last round, so:
  - Nothing listed → that station sends no sub-agent and records no round this time: a round with nothing to judge would count as "no progress" and fail. The summary says that station had no fix to judge. When both stations are in that state, go straight to step 4 with the last rounds' findings.
  - Files listed → show the list and ask the user (see **Asking the user**) whether the earlier session fixed findings by changing those artifacts. A yes runs the station's validation pass, its brief carrying the changed passages verbatim as the gate's artifact case says; a no takes the nothing-listed path above.
- Tell the user not to commit fixes between the close and the resume: a validation patch picks up fixes by content movement and the dirty state, and a commit can drop a new file the snapshots never captured out of it.

The earlier session's fix-or-skip answers are not kept: step 4 lists only the findings still unresolved and asks again.

**Edge cases**

- **Changed your mind after a stamp** (one station already stamped, and only then the other is wanted): run the new station. If its rounds end without touching any code, the earlier stamp still holds and archive proceeds. But every fix that lands turns the earlier stamp stale, and archive's stale-stamp gate then refuses until that station is re-run — a fresh discovery pass and a new stamp. That re-run is the cost of editing after a stamp; running both stations through this skill's hold-both-stamps timeline is what avoids it.
- **One station only, or neither**: this skill does not apply. Call the station directly; its stamp-when-done default is already correct when no other station's fixes are coming.

**Guardrails**

Check these before you report:

- [ ] Never restate or override a station's checking, brief, ticket or stamping rules — route to the station and follow what it says
- [ ] Every checking round prepares both stations, sends the three sub-agents in one message, and writes the review ticket before the verify ticket
- [ ] Both checking passes finish before any fixing starts; neither stamp lands before both stations' re-validations are clean
- [ ] Every round ends with step 4's pause, a clean round included; only **Fix until clean** skips it, until one of step 6's stops applies — never fix, stamp, archive or commit without the user's answer
- [ ] A merge recheck followed its own section: a clean round goes back to `/speclink-worktree-merge` with both tickets kept, and the pause of any other round has no closing option
- [ ] Findings whose fix touches an artifact are flagged at the pause, with the tasks to add and the Requirements to change; top-severity findings left unfixed are confirmed there once and handed to the review station
- [ ] Fix only what the user picked; the findings they passed on stay in their tickets, unfixed and unargued
- [ ] No round starts before both stations' verification gates pass — on a resumed run too
- [ ] No edits between the two stamps, and none between them and archive
- [ ] An option that commits stood on the menu only where step 4 allows it, with the full plan and message on screen first; files that came out different went back to the user (step 8)
- [ ] A step that failed ended the closing with nothing undone, and nothing was pushed (step 8)
- [ ] A station's refusal or error stops this flow and is reported as-is — do not work around it

## Next steps

Suggestions only. This skill NEVER invokes any of them — report where things stand and stop; the user decides what runs next. The one exception is an option of step 4 that commits: the user's choice runs the steps that option names, and nothing after them.

- Only the stamps landed, in the main checkout → `/speclink-archive <change-name>`
- Only the stamps landed, inside a worktree → `/speclink-worktree-merge <change-name>` first; on another branch than `speclink/<change-name>` that skill finds nothing to merge, so the user merges the branch. Archive runs only from the main checkout
- **Stamp, archive and commit** ran → the change is archived and committed; remind the user that the commit is not pushed
- **Stamp and commit** ran → `/speclink-worktree-merge <change-name>`; the archive follows in the main checkout, and the commit is not pushed
- The round ended without stamping → nothing downstream is suggested; the round's pause is where this skill stops
