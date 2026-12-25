# herdr-work-labels Specification

## Purpose

Herdr 面板附的 hook 從使用者送出的訊息、模型叫用的技能與 agent 跑的 `speclink` 指令推斷工作的標籤時，哪些字算名稱、不算時貼什麼，以及換工作時清掉哪些標籤。邊界在於此 capability 不管 `speclink` CLI 自己回報的標籤、從 Speclink Herd 按出來的工作，也不管標籤怎麼顯示。

## Requirements

### Requirement: 只有像名稱的字才當成討論名稱

使用者送出 `/speclink-discuss` 或 `/speclink-propose --from-discussion` 時，hook SHALL 只在後面的第一段字像名稱時，把它貼成 `speclink.discussion`。「名稱的寫法」是小寫英數，以單一連字號分隔。

| 後面的字 | 結果 |
| --- | --- |
| 只有一段，而且是名稱的寫法 | 貼成 `speclink.discussion` |
| 第一段是名稱的寫法、後面還有別的字，而且專案裡有同名、還沒封存的討論 | 貼成 `speclink.discussion` |
| 第一段含有非 ASCII 的字，而且專案裡有同名、還沒封存的討論 | 貼成 `speclink.discussion` |
| 其他，包括網址、檔案路徑、題目 | 不貼名稱 |

`--from-discussion=<名稱>` SHALL 和以空白分隔的寫法相同。

不貼名稱時，hook SHALL 仍然貼上 `speclink.skill`。Codex 的 `$speclink-…` 與 Pi 的 `/skill:speclink-…` SHALL 用同一套規則。

查不到專案有哪些討論時，SHALL 當成沒有這場討論。hook SHALL NOT 輸出任何東西，也 SHALL NOT 擋住使用者送出的訊息。

#### Scenario: 以網址開討論

- **WHEN** 使用者在 `t21d` 送出 `/speclink-discuss https://example.com/plan`
- **THEN** `t21d` 的 `speclink.skill` 是 `speclink-discuss`，沒有 `speclink.discussion`；Speclink Herd 左欄的名稱不是網址

##### Example: 第一段字的判斷

- **GIVEN** 專案裡還沒封存的討論是 `export-plan` 與 `提示詞分開`

| 送出的訊息 | `speclink.skill` | `speclink.discussion` |
| --- | --- | --- |
| `/speclink-discuss export-plan` | speclink-discuss | export-plan |
| `/speclink-discuss new-topic` | speclink-discuss | new-topic |
| `/speclink-discuss 提示詞分開` | speclink-discuss | 提示詞分開 |
| `/speclink-discuss export-plan 接著談匯出的格式` | speclink-discuss | export-plan |
| `/speclink-discuss 大量匯出要不要放到背景跑？` | speclink-discuss | （沒有） |
| `/speclink-discuss herd 左欄的名稱太長` | speclink-discuss | （沒有） |
| `/speclink-discuss SSE` | speclink-discuss | （沒有） |
| `/speclink-discuss https://example.com/plan` | speclink-discuss | （沒有） |
| `/speclink-discuss docs/plans/export.md` | speclink-discuss | （沒有） |
| `/speclink-discuss` | speclink-discuss | （沒有） |
| `/speclink-propose --from-discussion export-plan` | speclink-propose | export-plan |
| `/speclink-propose --from-discussion=export-plan` | speclink-propose | export-plan |
| `/speclink-propose add dark mode` | speclink-propose | （沒有） |
| `$speclink-discuss https://example.com/plan` | speclink-discuss | （沒有） |

#### Scenario: 查不到討論

- **WHEN** 電腦上找不到 `speclink`，使用者送出 `/speclink-discuss 提示詞分開`
- **THEN** 訊息照常送出，沒有錯誤訊息；`speclink.skill` 是 `speclink-discuss`，沒有 `speclink.discussion`


<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->

---
### Requirement: 只有名稱的寫法才當成變更名稱

變更的技能指令後面的第一段字，與 `speclink` 指令裡變更的位置，hook SHALL 只在它是名稱的寫法（小寫英數，以單一連字號分隔）時貼成 `speclink.change`。其他的字，例如計畫檔的檔名，SHALL 當成沒有寫出名稱：技能指令只標技能、不動原本的 `speclink.change`，`speclink` 指令不改變標籤。

#### Scenario: 以計畫檔更新變更

- **WHEN** `t21d` 的標籤是 `speclink.change=bulk-export`，使用者送出 `/speclink-ingest plan.md`
- **THEN** `t21d` 的 `speclink.skill` 是 `speclink-ingest`，`speclink.change` 仍是 `bulk-export`

#### Scenario: 指令裡的不是變更名稱

- **WHEN** `t21d` 的標籤是 `speclink.change=bulk-export`，agent 跑了 `speclink archive a.md`
- **THEN** hook 不改變它的標籤


<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->

---
### Requirement: 從指令讀出的名稱不含 shell 的符號

agent 跑了會動到變更或討論的 `speclink` 指令時，hook SHALL 只把名稱本身貼成標籤，不含後面的括號、重新導向等 shell 符號。名稱接著變數或網址，讀不出完整的名稱時，hook SHALL NOT 改變標籤。

從討論建立變更（`new change … --from-discussion <討論>`）時，讀得出討論的名稱就 SHALL 一起貼上；讀不出時 SHALL 只貼變更，SHALL NOT 清掉原本的 `speclink.discussion`。

#### Scenario: 指令寫在括號裡

- **WHEN** `t21d` 的 agent 跑了 `OUT=$(speclink new change bulk-export)`
- **THEN** `t21d` 的 `speclink.change` 是 `bulk-export`，不是 `bulk-export)`

#### Scenario: 名稱裡有變數

- **WHEN** `t21d` 的標籤是 `speclink.change=bulk-export`，agent 跑了 `speclink task done --change add-${n} 1`
- **THEN** hook 不改變它的標籤

#### Scenario: 名稱後面接著引號裡的變數

- **WHEN** `t21d` 的標籤是 `speclink.change=bulk-export`，agent 跑了 `speclink task done --change add-"$n" 1`
- **THEN** hook 不改變它的標籤

#### Scenario: 從中文名稱的討論建立變更

- **WHEN** `t21d` 的標籤是 `speclink.discussion=提示詞分開`，agent 跑了 `speclink new change split-prompts --from-discussion 提示詞分開`
- **THEN** `t21d` 的 `speclink.change` 是 `split-prompts`，`speclink.discussion` 仍是 `提示詞分開`


<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->

---
### Requirement: 換工作時清掉上一件的標籤

使用者送出 `speclink-` 開頭的技能指令，或換了對話（`/clear`、`/resume`）時，hook SHALL 清掉 `speclink-herd.task`。

終端機剛開啟就接回它原本的對話時，例如在 Speclink Herd 按「重新打開」，不算換了對話：hook SHALL 保留所有標籤。查不到是哪一段對話時，SHALL 當成換了對話。

模型自己叫用討論類的技能、而且沒有寫出名稱時，hook SHALL 只改 `speclink.skill`，SHALL NOT 清掉 agent 剛標好的變更或討論。

#### Scenario: 從別的工作換成討論

- **WHEN** `t21c` 的標籤是 `speclink-herd.task=修登入頁的錯字`，使用者送出 `/speclink-discuss https://example.com/plan`
- **THEN** `t21c` 不再有 `speclink-herd.task`，左欄的名稱不是「修登入頁的錯字」

#### Scenario: agent 先標記再叫用技能

- **WHEN** agent 先標了 `speclink.discussion=export-plan`，再自己叫用 `speclink-discuss`，參數是一句題目
- **THEN** `speclink.discussion` 仍是 `export-plan`，`speclink.skill` 是 `speclink-discuss`

#### Scenario: 清掉對話

- **WHEN** `t21c` 的標籤是 `speclink-herd.task=修登入頁的錯字`，使用者在 Claude Code 執行 `/clear`
- **THEN** `t21c` 沒有變更、討論、技能的標籤，也沒有 `speclink-herd.task`

#### Scenario: 重新打開剛關掉的 agent

- **WHEN** `t21c` 的標籤是 `speclink-herd.task=修登入頁的錯字`，使用者在 Speclink Herd 關閉它，再按「重新打開」，Claude Code 以 `--resume` 接回同一段對話
- **THEN** 新的終端機仍有 `speclink-herd.task=修登入頁的錯字`

#### Scenario: 做過別的事之後換回以前的對話

- **WHEN** 使用者在 `t21c` 執行 `/clear`，讓 agent 做了別的工作，再以 `/resume` 換回這個終端機最初的對話
- **THEN** `t21c` 沒有變更、討論、技能的標籤，也沒有 `speclink-herd.task`

<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->