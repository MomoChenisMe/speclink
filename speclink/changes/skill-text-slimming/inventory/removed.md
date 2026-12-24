# 刪除內容總表

五個技能一共刪掉 44 處，每一處都是整句或句子裡的幾個字，刪掉後只調過標點，沒有任何一句被改寫。位置寫的是改寫前的原稿與段落編號（基準 commit 6baff0b2）；帶英文字母的編號表示只刪那一句裡的幾個字。「保留在哪」列的是仍留在新稿的那一處。

拿不準、所以沒有刪的內容在 [unsure.md](unsure.md)。

## 審查

| 編號 | 位置 | 刪掉的原文 | 理由 | 保留在哪 |
| --- | --- | --- | --- | --- |
| 1 | review.md#37.1a | `path` a repo-relative file path with no `:line` suffix | 重複 | station-shared.md#7：- says where a finding goes: `path` is a repo-relative file path with no `:line` suffix, and a finding about a caller outside the frozen patch sits on the in-patch file it calls — `add-round` rejects a path with a `:line` suffix or outside the ticket's scope (… |
| 2 | review.md#68.1a | — the patch leaves the spec directory out | 理由已說過 | station-shared.md#51.3：Its checking briefs carry the changed passages and the text of the new tasks verbatim, because the patch leaves the spec directory out. |
| 3 | review.md#76.2a | , written in the `locale` language | 重複 | station-shared.md#17.2：Write it in the `locale` language; keep model names, `subagent_model` key paths and setting names as they are. |
| 4 | review.md#76.2b | ; in English it reads, for example, `Sub-agent model: opus (subagent_model.review.{{TOOL}})` | 多餘的例子 | station-shared.md#18：- `Sub-agent model: opus (subagent_model.review.{{TOOL}})` |
| 5 | review.md#93.5a | — it does not apply the rules afresh | 理由已說過 | review.md#68.3：It must NOT report new smells, SUGGESTIONs, or pre-existing issues in unchanged areas, and it does not apply the project review rules afresh — a rule added after discovery never produces a finding here. |
| 6 | review.md#93.6 | The record is separate from step 6's opening line, which still stays out of the ticket. | 重複 | review.md#76.1：This line belongs to the presentation only; it never enters the ticket. |
| 7 | review.md#101.4a | ; this exception is only about the two-station ordering | 理由已說過 | review.md#101.1：**Exception — inside the `/speclink:quality` timeline, before its closing stamp call**: when this station runs as a checking or re-validation step of `/speclink:quality`, do NOT stamp on a cleared round — neither a DISCOVERY round with no must-fix findings nor… |
| 8 | review.md#104.4a | ; unfixed SUGGESTIONs just carry forward (step 8) | 重複 | review.md#94.4：Unfixed SUGGESTIONs carry forward as plain unresolved lines without the token (the step 7 boundary). |

## 驗證

| 編號 | 位置 | 刪掉的原文 | 理由 | 保留在哪 |
| --- | --- | --- | --- | --- |
| 9 | verify.md#31.4a | , written in the `locale` language | 重複 | station-shared.md#17.2：Write it in the `locale` language; keep model names, `subagent_model` key paths and setting names as they are. |
| 10 | verify.md#31.4b | ; in English it reads, for example, `Sub-agent model: sonnet (subagent_model.verify.{{TOOL}})` | 多餘的例子 | station-shared.md#18：- `Sub-agent model: opus (subagent_model.review.{{TOOL}})` |
| 11 | verify.md#35.2a | the patch leaves the spec directory out, so the brief is the only place the edit shows; | 理由已說過 | station-shared.md#51.3：Its checking briefs carry the changed passages and the text of the new tasks verbatim, because the patch leaves the spec directory out. |
| 12 | verify.md#67.1a | : the frozen patch first, then a search by concrete names only when the patch holds none | 重複 | verify.md#51：- Only when the patch holds no implementation at all (for example, code that existed before the change satisfies it), search outside the patch for concrete function, type or file names — never a keyword sweep of the whole codebase — and say in the report that … |
| 13 | verify.md#142.4a | ; this exception is only about the two-station ordering | 理由已說過 | verify.md#142.1：**Exception — inside the `/speclink:quality` timeline, before its closing stamp call**: when this station runs as a checking or re-validation step of `/speclink:quality`, do NOT stamp on a cleared round — neither a DISCOVERY round with no must-fix findings nor… |
| 14 | verify.md#145.4a | ; unfixed SUGGESTIONs just carry forward (step 12) | 重複 | verify.md#135.5：Unfixed SUGGESTIONs carry forward as plain unresolved lines without the token (the step 11 boundary). |
| 15 | verify.md#165 | - Table for summary scorecard | 重複 | verify.md#102：``` ## Verification Report: <change-name> <the Sub-agent model line from step 6> ### Summary \| Dimension \| Status \| \|--------------\|------------------\| \| Completeness \| X/Y tasks, N reqs\| \| Correctness \| M/N reqs covered \| \| Coherence \| Followed/Issues \| ``` |
| 16 | verify.md#166 | - Grouped lists for issues (CRITICAL/WARNING/SUGGESTION) | 重複 | verify.md#103：**Issues by Priority**: |
| 17 | verify.md#168 | - Specific, actionable recommendations | 重複 | verify.md#107：- Each with specific, actionable recommendation |

## 提案

| 編號 | 位置 | 刪掉的原文 | 理由 | 保留在哪 |
| --- | --- | --- | --- | --- |
| 18 | propose.md#4 | - `/speclink:propose fix the login page crash` | 多餘的例子 | propose.md#3：- `/speclink:propose add dark mode` |
| 19 | propose.md#5 | - `/speclink:propose improve search performance` | 多餘的例子 | propose.md#3：- `/speclink:propose add dark mode` |
| 20 | propose.md#14.2a | (e.g., "add dark mode") | 多餘的例子 | propose.md#3：- `/speclink:propose add dark mode` |
| 21 | propose.md#19.3 | Skill-text convention only; the engine records nothing for you. | 理由已說過 | propose.md#16：- This is a skill-text convention modelled on `--from-discussion`, not an engine flag — it changes no CLI syntax and requires nothing new from the engine. |
| 22 | propose.md#36.1a | itemized challenge of a document's claims is `discuss`'s job; | 重複 | propose.md#18.1：- The document is consumed, not grilled: itemized challenge of its claims belongs to `discuss`. |
| 23 | propose.md#54.2 | Do not keep archive-style date prefixes in active change names. | 重複 | propose.md#54.3：If the source name starts with `YYYY-MM-DD-`, strip that date prefix before running `speclink new change`; archived change names and directories are historical references, not active names to reuse. |
| 24 | propose.md#132.1a | (constraints for you - do not include in output) | 重複 | propose.md#141：- `context` and `rules` are constraints for you, not content for the file: apply them, but never copy `<context>`, `<rules>`, or `<project_context>` blocks into the artifact |
| 25 | propose.md#133.1a | (constraints for you - do not include in output) | 重複 | propose.md#141：- `context` and `rules` are constraints for you, not content for the file: apply them, but never copy `<context>`, `<rules>`, or `<project_context>` blocks into the artifact |
| 26 | propose.md#159 | - Stop when all `applyRequires` artifacts are done | 重複 | propose.md#156.2：**Continue until all `applyRequires` artifacts are complete** |
| 27 | propose.md#184.1a | (run before the CLI analyzer) | 重複 | propose.md#161：9. **Inline Self-Review** (before CLI analysis) |
| 28 | propose.md#190.1a | with a write-back (see **Write-back**) | 重複 | propose.md#162.2：Fix each issue with a write-back (see **Write-back**), then proceed to the CLI analyzer. |
| 29 | propose.md#190.1b | before running the CLI analyzer | 重複 | propose.md#162.2：Fix each issue with a write-back (see **Write-back**), then proceed to the CLI analyzer. |

## 討論

| 編號 | 位置 | 刪掉的原文 | 理由 | 保留在哪 |
| --- | --- | --- | --- | --- |
| 30 | discuss.md#9.1a | — a plan you wrote by hand, a plan-mode output, a doc under the repo, or any readable path | 重複 | discuss.md#86.1：When the topic names a **file path** rather than a sentence — a plan the user wrote by hand, a plan-mode output, a doc under the repo, or any readable path — read that file and treat it as **someone else's assumptions list**: a decision tree that arrives pre-f… |
| 31 | discuss.md#42 | This step runs before the scout, the assumptions list, any question to the user, and the conclusion capture. | 重複 | discuss.md#37：Before asking anything, load the shared vocabulary, then do a quick codebase scout to decide how to run this discussion. |
| 32 | discuss.md#93.2 | For each contradicted claim, state what the document asserts, what the code actually does, and the evidence for the latter. | 重複 | discuss.md#91：\| **Contradicted** \| The document says X, the code does Y \| Name the difference for that claim — doc says X, code does Y — with the evidence for Y \| |
| 33 | discuss.md#96.1a | and it replaces the "list 3-5 assumptions" opening — the document already listed them | 重複 | discuss.md#60.1：- **The topic is a document path** → **Document input** (below): the document supplies the tree already filled in, so skip the "list 3-5 assumptions" opening and triage its claims instead. |
| 34 | discuss.md#115.2 | Don't dump a list of 10 questions. | 重複 | discuss.md#115.3：Ask exactly one question per exchange, picked by dependency order: resolve upstream decisions first, because the shape of downstream questions depends on the upstream answers. |
| 35 | discuss.md#157.4a | — it is a durable summary | 重複 | discuss.md#155：After each round — each Assumptions list you present, or each question-and-answer that moves the topic forward — persist a concise summary so the record shows how the thinking evolved: |
| 36 | discuss.md#157.4b | , not a transcript | 重複 | discuss.md#18：**Document rules** (the record is a Socratic ledger, not a transcript): |
| 37 | discuss.md#157.5 | This is the mechanism that keeps a long discussion from drifting off-topic: each round is anchored to the record. | 理由已說過 | discuss.md#13.1：Every speclink discussion is persisted to a record, so the conversation keeps its thread across turns and sessions, and a later `/speclink:propose --from-discussion <slug>` can seed a proposal directly from it. |
| 38 | discuss.md#172.4 | Don't push back a second time. | 重複 | discuss.md#173.2：One nudge maximum. |
| 39 | discuss.md#176.1a | ; propose it, and let the user opt out | 重複 | discuss.md#189.2：Default to capturing — the user can decline. |
| 40 | discuss.md#204.4 | Without the link, a concluded-then-ingested discussion sits on the board forever with nothing to archive it. | 理由已說過 | discuss.md#204.1：`link` forges the change-side chain (`from_discussion` in the change metadata) without scaffolding anything, so drawer links and auto-archive engage — the discussion is archived automatically when the last linked change is archived and its conclusion is writte… |

## 實作

| 編號 | 位置 | 刪掉的原文 | 理由 | 保留在哪 |
| --- | --- | --- | --- | --- |
| 41 | apply.md#2.2a | — inference only decides whether a name is given; the selection itself always goes through `speclink plan` in step 1 | 重複 | apply.md#15：Never auto-select a change just because only one exists, and never bypass the plan because the user mentioned a change in conversation — the plan decides whether it may start. |
| 42 | apply.md#116.3 | Do not implement against vague requirements. | 重複 | apply.md#111.4：Do not silently guess against unclear requirements. |
| 43 | apply.md#185 | - **Allows artifact updates**: If implementation reveals design issues, suggest updating artifacts - not phase-locked, work fluidly | 重複 | apply.md#134：- Implementation reveals a design issue → suggest updating artifacts |
| 44 | apply-worktree-post.md#45.2 | Leaving the worktree in place also means the main checkout's `speclink list` keeps showing this change with its `[worktree]` marker until the merge happens. | 理由已說過 | apply-worktree-pre.md#90.2：Its `speclink list` will show this change with a `[worktree]` marker and reflect the worktree's task progress live — that is how the user watches parallel work from one place. |
