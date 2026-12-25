# herd-skill-picker Specification

## Purpose

Speclink Herd 的技能跳窗：讓使用者挑一個技能、搭配的變更或討論，以及要交給哪個 agent，包含一次開好幾個與使用者自己裝的技能。邊界在於此 capability 不含卡片上建議的下一步、整批開工的順序，也不含技能本身做什麼。

## Requirements

### Requirement: 從三個地方打開技能跳窗

技能跳窗 SHALL 可以從下列地方打開，並先選好相關的內容：

| 從哪裡 | 先選好的 |
| --- | --- |
| 專案主區右上角的「技能」，或 ⌘⇧N | 目前專案；主區是 agent 時，是它在做的變更或討論；主區是整頁詳情時，是正在看的那一個 |
| 看板卡片或整頁詳情「⋯」的「更多技能」 | 那個變更或討論 |
| 看板或路線圖「全部開工」旁的小箭頭 | 用 worktree 實作，並勾好現在能同時做的變更 |

焦點在終端機時 ⌘⇧N 也 SHALL 有作用。關閉後 SHALL 回到打開前的焦點。

#### Scenario: 只開其中兩個

- **WHEN** 現在能同時做的有三個，使用者按「全部開工」的小箭頭、取消勾選其中一個，再按開始
- **THEN** 開了兩個 agent，一個的 worktree 建好後才開下一個

#### Scenario: 從終端機打開

- **WHEN** 主區是在做 `bulk-export` 的 `t17p`，使用者按 ⌘⇧N
- **THEN** 跳窗打開，搭配的變更是 `bulk-export`

#### Scenario: 從整頁詳情打開

- **WHEN** 主區是 `add-export-queue` 的整頁詳情，使用者按 ⌘⇧N，再按 Esc
- **THEN** 跳窗打開時搭配的變更是 `add-export-queue`；按 Esc 只關掉跳窗，詳情還在


<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->

---
### Requirement: 依用途分組的 Speclink 技能

跳窗 SHALL 把 Speclink 的技能分成規劃、實作、品質、收尾與專案五組，每個技能寫出中文名稱與一行說明。同一件事的不同做法 SHALL 合成一項，選了之後再挑做法。

需要搭配變更的技能 SHALL 列出現在能用的變更；不能用的 SHALL 列在後面並寫出原因。規則 SHALL 和 Herdr 面板相同。

已經有 agent 正在做的變更或正在談的討論 SHALL NOT 再開另一個來做，並說明原因；正在談的討論這一項，面板沒有擋。

#### Scenario: 選品質關卡

- **WHEN** 使用者選「品質關卡」，專案有一個做完的變更與一個還剩 3 項的變更
- **THEN** 做完的可以勾選；另一個不能選，寫出還剩 3 項；做法有兩站都跑、只跑審查、只跑驗證

#### Scenario: 不用搭配的技能

- **WHEN** 使用者選「查規格」並補上「頻率限制怎麼算」
- **THEN** 不必選變更就可以送出

#### Scenario: 現在沒有能搭配的

- **WHEN** 沒有任何變更可以封存
- **THEN** 「封存」不能送出，並說明原因

#### Scenario: 討論正在談

- **WHEN** `export-format` 有一個工作中的 agent 在談，使用者選「討論」與 `export-format`、開新的 agent
- **THEN** 不能送出，說明已經有 agent 在做


<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->

---
### Requirement: 選擇交給哪個 agent

跳窗 SHALL 可以選「開新的 agent」與種類，或選這個專案現有的 agent。現有的 SHALL 寫出編號、在做什麼與狀態；在忙或在等使用者的 SHALL 不能選並寫出原因。

送出前 SHALL 看得到實際會送出的那一行文字，並可以補一句話。送出後跳窗 SHALL 關閉；開新的時主區不變，但需要使用者說明的技能與使用者自己的技能 SHALL 進入那個 agent 的終端機。

#### Scenario: 交給現有的

- **WHEN** 使用者選「檢查文件」、`add-export-page` 與閒置的 `t21c`，按送出
- **THEN** `t21c` 收到指令並開始做，左欄的名稱換成 `add-export-page`

#### Scenario: 送出的瞬間它開始忙

- **WHEN** 使用者按送出時，`t21c` 剛開始做別的事
- **THEN** 沒有送出，跳窗留著並說明 `t21c` 在忙

#### Scenario: 沒有技能

- **WHEN** 使用者選了 Codex，專案沒有 Codex 的 Speclink 技能
- **THEN** 不能送出，說明要安裝哪一份並附上可以複製的指令，也可以從那裡直接打開這個專案的「AI 工具」


<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->

---
### Requirement: 一次對好幾個變更執行

需要搭配變更的技能，選「開新的 agent」時 SHALL 可以勾好幾個變更，每個變更各開一個 agent。交給現有的 agent 時 SHALL 只能選一個。

會動到同一個主資料夾的技能 SHALL 一次只能選一個，並說明原因。

#### Scenario: 兩個都跑品質關卡

- **WHEN** 使用者選「品質關卡」並勾了兩個變更
- **THEN** 送出的按鈕寫出會開 2 個，按下後各開一個 agent

#### Scenario: 在主資料夾實作兩個

- **WHEN** 使用者選在主資料夾實作並勾了兩個變更
- **THEN** 不能送出，說明主資料夾一次只能做一個，可以改用 worktree

#### Scenario: 其中一個開不起來

- **WHEN** 勾了三個變更，第二個開不起來
- **THEN** 說明是哪一個與原因，已經開的繼續做，還沒開的不再開


<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->

---
### Requirement: 使用者自己的技能

跳窗 SHALL 有「我的技能」一頁，列出所選那種 agent 在這個專案能用的其他技能，來源包含專案、個人與外掛，依用途分組，並可以用名稱與說明搜尋。Speclink 的技能與不能手動執行的技能 SHALL NOT 列在這裡。開新的時，主區 SHALL 換成那個 agent 的終端機。

換一種 agent 時，清單 SHALL 換成那一種的。

#### Scenario: 用自己的技能

- **WHEN** 使用者在「我的技能」選 `release-notes`、開新的 Claude Code，並補上「只寫這週的」
- **THEN** 開了一個新的 agent 並收到這個技能與那句話，沒有貼變更的標籤；主區是它的終端機

#### Scenario: 沒有自己的技能

- **WHEN** 那一種 agent 沒有任何其他技能
- **THEN** 說明沒有找到，並寫出找過哪些地方

#### Scenario: 技能檔讀不懂

- **WHEN** 其中一個技能的檔案格式不對
- **THEN** 那一個不列出，其他的照常列出

<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->