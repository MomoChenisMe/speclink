# verify.md 的對照清單

只列沒有逐字留下的內容；其餘段落由 check.mjs 判定為 kept。

| 段落編號 | 去向 | 新稿原文或理由 | 保留段落編號 | 原文開頭 |
| --- | --- | --- | --- | --- |
| 31.4 | merged | The report that follows — the step 10 report, or the conversation report of a mid-flight check-in — opens with the **Sub-agent model** line for this cell, right under its title. |  | The report that follows |
| 31.4a | removed | repeat | station-shared.md#17.2 | , written in the `locale` language |
| 31.4b | removed | extra-example | station-shared.md#18 | ; in English it reads, for example, `Sub-agent model: sonnet (subagent_model.verify.{{TOOL}})` |
| 35.2 | merged | Take ONLY the last round's unresolved findings (verbatim), the accepted list, the remediation patch frozen in step 5, the artifact passages the last fix edited and the text of the tasks it added (the **Verification gate**'s second and third artifact cases — judge the original finding against them), and the adjacent callers/tests needed to judge it. |  | Take ONLY the last round's unresolved findings |
| 35.2a | removed | extra-explanation | station-shared.md#51.3 | the patch leaves the spec directory out, so the brief is the only place the edit shows; |
| 67.1 | merged | - Find implementation evidence in the same order as step 7 |  | - Find implementation evidence |
| 67.1a | removed | repeat | 51 | : the frozen patch first, then a search by concrete names only when the patch holds none |
| 142.4 | merged | Called directly as a single station, a cleared round still stamps on the spot. |  | Called directly as a single station |
| 142.4a | removed | extra-explanation | 142.1 | ; this exception is only about the two-station ordering |
| 145.4 | merged | A must-fix finding the user chooses not to fix is accepted and carried with the `(accepted)` token (step 12). |  | A must-fix finding the user chooses not to fix |
| 145.4a | removed | repeat | 135.5 | ; unfixed SUGGESTIONs just carry forward (step 12) |
| 165 | removed | repeat | 102 | - Table for summary scorecard |
| 166 | removed | repeat | 103 | - Grouped lists for issues |
| 168 | removed | repeat | 107 | - Specific, actionable recommendations |
