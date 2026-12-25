# 拿不準、所以保留的內容

這裡的每一句都還在新稿裡。位置寫的是改寫前的原稿與段落編號（基準 commit 6baff0b2），和各份清單用同一套編號。

## 重複，但測試逐字釘住

兩處講同一件事，可以刪一處；刪了要連測試一起改。這次先保留。

| 編號 | 位置 | 原文 | 相近的另一處 | 為什麼拿不準 |
| --- | --- | --- | --- | --- |
| 1 | propose.md#86 | - The name replaces the name a cut planned, or you are splitting one cut into several changes → first write that cut's whole list into its bold (for a split, every name you will create), then create the change; for a split, only the last piece gets `--last`, as below: | propose.md#95：- You are **splitting one planned cut into several changes** at propose time → only the last piece of the split gets `--last`, and only when no other cut is left; every earlier piece is spun out without it. | 「拆成好幾個時只有最後一個帶 --last」說了兩次 |
| 2 | propose.md#153 | Every later fix in this workflow — the self-review (step 9), the analyze loop (step 10), a failed validation (step 11) — changes an artifact through a write-back (see **Write-back** above the steps). | propose.md#10：{{ARTIFACT_WRITE_BACK}} | 「之後的修正都要整份寫回」在開頭與每個修正步驟都說過 |
| 3 | discuss.md#104.1 | If none of those conditions apply, **skip this check**. | discuss.md#99.2：Run this check **only** when the topic involves at least one of: | 「都不符合就略過」和前面的「只有符合時才做」是同一件事的正反面 |
| 4 | apply.md#161 | With `[M]` tasks left, **Progress** shows the real count (for example, 6/7), and the closing lines name those tasks and say that archive waits for them, in place of the offer to archive. | apply.md#155：- Only `[M]` tasks left → name them and say that archive waits for them; do not suggest archive yet | 「只剩手動任務時不要建議封存」說了兩次 |

## 重複，但刪掉可能減弱提醒

字面或意思重複，只是各在不同的時機或分支，刪掉後模型可能少一次提醒。

| 編號 | 位置 | 原文 | 相近的另一處 | 為什麼拿不準 |
| --- | --- | --- | --- | --- |
| 5 | verify.md#160 | - If full artifacts: verify all three dimensions | verify.md#34.2：Run the full three dimensions (steps 7–9) against every change artifact, using the frozen patch and the callers/tests needed to judge its direct impact as the code evidence. | 文件齊全時三個面向都驗；它是分支清單的最後一項，拿掉後清單看起來不完整 |
| 6 | propose.md#36.2 | Never edit the user's original document. | propose.md#18.2：Never edit the user's original document. | 一字不差，但一處給「直接拿文件」用，一處給「從討論出發」用 |
| 7 | propose.md#9.3 | The workflow ends after step 12 and its landscape check — it NEVER invokes `/speclink:apply`; the user decides when implementation starts. | propose.md#212：The propose workflow ENDS here. Do not invoke `/speclink:apply`, and do not call **AskUserQuestion** to ask whether to apply. This behavior is identical across Auto Mode, interactive mode, and any other agent mode. | 「提案不會自己開始實作」：開頭、收尾與守則清單共三處；它是最容易出事的一條 |
| 8 | propose.md#213 | After the summary, run the **Pending-change landscape check** below before presenting Next steps. | propose.md#226：Run this check after the summary; the rest of step 12 and the Next steps come after it. | 「摘要之後跑盤點」：步驟裡與盤點段的開頭各說一次 |
| 9 | discuss.md#119.2 | Never hand the user a bare open question that evidence could have grounded first. | discuss.md#116.1：**No blank questions — every question carries its evidence.** | 「不要丟空白問題」說了兩次；任務 3.3 要求兩種問題的附證據規則逐條保留 |
| 10 | discuss.md#217.2 | When the conclusion plans several cuts, or a cut that has to wait (Step 8), run `conclude` with `--hold` **once** — an ordinary spin-out never clears the flag, so the single call covers the whole series. | discuss.md#195：**`--hold`**: add it (`speclink discuss conclude <slug> --hold --stdin`) when the conclusion plans several cuts, or a cut that has to wait — "Staged cuts" in Step 9 says how the flag is released. | 什麼時候要加 --hold 說了兩次；只有這一處說「只加一次」 |
| 11 | apply.md#46 | If the `preflight` field is absent (blocked or all_done states), skip this step. | apply.md#38：If the apply instructions JSON includes a `preflight` field, act on its `status`: | 「沒有這個欄位就略過」和「有這個欄位時才處理」是同一件事的正反面 |
| 12 | apply-worktree-pre.md#4 | **Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response. | apply.md#5：**Asking the user**: ask with the **AskUserQuestion tool**; when that tool is not available, ask the same question with the same options as plain text and wait for the user's response. | 一字不差；但開 worktree 之前就會提問，那時還沒讀到後面那一份 |
| 13 | station-shared.md#20.2 | To allow it on Codex, set expose_spawn_agent_model_overrides = true in ~/.codex/config.toml.` | station-shared.md#14.2：For Codex, add the fix: set `expose_spawn_agent_model_overrides = true` in `~/.codex/config.toml`. | Codex 的設定寫了兩次：一次是規則，一次是要顯示給使用者的範例句 |

## 例子不只一個

不確定這些例子算不算「示範同一種情況」。

| 編號 | 位置 | 原文 | 相近的另一處 | 為什麼拿不準 |
| --- | --- | --- | --- | --- |
| 14 | discuss.md#44.3 | For "should we add a plugin system", that's `plugin`, `extension`, `module`. | discuss.md#44.2：For "search should support fuzzy matching", that's `search`, `fuzzy`, `match`. | 第一個例子示範取關鍵字，第二個還示範補上相近的詞 |
| 15 | discuss.md#133 | ``` User: "Performance might be an issue" Bad: "Good point, we should keep performance in mind." Good: "What's the threshold? Are we talking sub-100ms response time, handling 1000 concurrent users, or keeping memory under a budget? The answer changes the architecture." ``` | discuss.md#132：``` User: "We should make it more modular" Bad: "That sounds good. How would you like to proceed?" Good: "What would you split out? A part that ships on its own, a feature people can switch off, or a way for others to add their own features? Each has very different cost." ``` | 三組「不好的回答／好的回答」都在示範怎麼追問模糊的說法，主題不同 |
| 16 | discuss.md#134 | ``` User: "We need better error handling" Bad: "Agreed, error handling is important." Good: "Which errors are causing problems now? Are users seeing crashes, silent failures, or unhelpful messages? Let's look at where each one happens." ``` | discuss.md#132：``` User: "We should make it more modular" Bad: "That sounds good. How would you like to proceed?" Good: "What would you split out? A part that ships on its own, a feature people can switch off, or a way for others to add their own features? Each has very different cost." ``` | 同上 |

## 刪過，品質檢查時還原

使用者同意刪除，但合併後的品質檢查發現保留的那一處不夠用，所以放回來。

| 編號 | 位置 | 原文 | 相近的另一處 | 為什麼拿不準 |
| --- | --- | --- | --- | --- |
| 17 | verify.md#165 | - Table for summary scorecard | verify.md#102：``` ## Verification Report: <change-name> <the Sub-agent model line from step 6> ### Summary \| Dimension \| Status \| \|--------------\|------------------\| \| Completeness \| X/Y tasks, N reqs\| \| Correctness \| M/N reqs covered \| \| Coherence \| Followed/Issues \| ``` | 任務還沒做完時只做到第 9 步，看不到第 10 步的報告範本；這條是唯一管到中途回報的地方 |
| 18 | verify.md#166 | - Grouped lists for issues (CRITICAL/WARNING/SUGGESTION) | verify.md#103：**Issues by Priority**: | 同上 |
| 19 | apply.md#116.3 | Do not implement against vague requirements. | apply.md#111.4：Do not silently guess against unclear requirements. | 保留的那一句只管「任務不清楚」；這一句管的是任務清楚、但設計或規格還有待補字樣的情況 |

## 沒有重複，但看起來對執行沒有作用

這些說明只出現一次，不屬於三種理由，所以沒有刪。使用者同意的話，可以多省一些字。

| 編號 | 位置 | 原文 | 相近的另一處 | 為什麼拿不準 |
| --- | --- | --- | --- | --- |
| 20 | propose.md#16 | - This is a skill-text convention modelled on `--from-discussion`, not an engine flag — it changes no CLI syntax and requires nothing new from the engine. | 沒有 | 說明這個參數不是引擎的功能；模型照做不需要知道 |
| 21 | propose.md#96.2 | (The record carries no hold, so the flag would be a harmless no-op — but "not passed" is the rule.) | 沒有 | 說明多帶了也無害 |
| 22 | propose.md#233.3 | It checks whether the canonical spec has that name now, and puts first the change whose archive leaves the name the way the other change needs it — for example, a change that ADDs a name the canonical spec lacks archives before one that MODIFIES it, and one that MODIFIES a name archives before one that REMOVES it. | 沒有 | 說明引擎怎麼排封存順序；下一句就叫模型不要自己判斷 |
| 23 | discuss.md#32.4 | The recap is mechanically derived from fields the record already has; it introduces no new format and existing records need no migration. | 沒有 | 說明沒有新格式、舊記錄不用搬 |
| 24 | discuss.md#192.7 | The rule binds new conclusions only; existing records are not rewritten. | 沒有 | 說明只管新的結論 |
| 25 | apply.md#64.2 | Hard-blocking on dormancy would punish legitimate "I came back after a long weekend" cases. | 沒有 | 說明為什麼不直接擋下 |
| 26 | apply.md#65.1 | (Threshold reasoning: AI-assisted work is daily-cadence. | 沒有 | 說明天數怎麼定的 |

## 互相矛盾或過時的規則

改寫時讀過八份原稿，沒有看到互相矛盾或已經過時的規則。
