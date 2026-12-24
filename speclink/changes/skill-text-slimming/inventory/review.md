# review.md 的對照清單

只列沒有逐字留下的內容；其餘段落由 check.mjs 判定為 kept。

| 段落編號 | 去向 | 新稿原文或理由 | 保留段落編號 | 原文開頭 |
| --- | --- | --- | --- | --- |
| 37.1 | merged | Both briefs carry the same frozen patch from step 3, delivered the way the **Brief discipline** says, plus the relevant artifact intent and the reporting contract: list every finding and every part you did not finish checking, without restating the diff; each finding on its own line as `- [SEVERITY] path — description`, SEVERITY ∈ CRITICAL / WARNING / SUGGESTION. |  | Both briefs carry the same frozen patch |
| 37.1a | removed | repeat | station-shared.md#7 | `path` a repo-relative file path with no `:line` suffix |
| 68.1 | merged | Send the same two parallel read-only axes, with the model this call's step 2 read, but each brief carries ONLY: the last round's unresolved findings (verbatim), the accepted list, the remediation patch (step 3's frozen validation patch), the artifact passages the last fix edited and the text of the tasks it added (the **Verification gate**'s second and third artifact cases), and the necessary adjacent callers/tests plus artifact intent. |  | Send the same two parallel read-only axes |
| 68.1a | removed | extra-explanation | station-shared.md#51.3 | — the patch leaves the spec directory out |
| 76.2 | merged | Right after it, show the **Sub-agent model** line for `subagentModel.review.{{TOOL}}`. |  | Right after it, show |
| 76.2a | removed | repeat | station-shared.md#17.2 | , written in the `locale` language |
| 76.2b | removed | extra-example | station-shared.md#18 | ; in English it reads, for example, `Sub-agent model: opus (subagent_model.review.{{TOOL}})` |
| 93.5 | merged | A validation round writes no `**Rules**:` or `**Rule**:` line. |  | A validation round writes no |
| 93.5a | removed | extra-explanation | 68.3 | — it does not apply the rules afresh |
| 93.6 | removed | repeat | 76.1 | The record is separate from step 6's opening line |
| 101.4 | merged | Called directly as a single station, a cleared round still stamps on the spot. |  | Called directly as a single station |
| 101.4a | removed | extra-explanation | 101.1 | ; this exception is only about the two-station ordering |
| 104.4 | merged | A must-fix finding the user chooses not to fix is accepted and carried with the `(accepted)` token (step 8). |  | A must-fix finding the user chooses not to fix |
| 104.4a | removed | repeat | 94.4 | ; unfixed SUGGESTIONs just carry forward (step 8) |
