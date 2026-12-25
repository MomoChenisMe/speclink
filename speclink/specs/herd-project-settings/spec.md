# herd-project-settings Specification

## Purpose

Speclink Herd 裡單一專案的 Speclink 設定：從專案主區或專案選單進入，看和改六頁設定，並可以請 agent 更新專案說明。邊界在於此 capability 不含 app 自己的設定、各項設定對 agent 的影響，也不改變 Speclink Desktop 的設定頁。

## Requirements

### Requirement: 打開專案設定

規格在本機的專案，主區右上角 SHALL 有「專案設定」，左欄專案選單 SHALL 有同樣的一項；設定檔讀不懂的也是，因為原因寫在裡面。打開後主區上方 SHALL 仍是這個專案的那一列，「專案設定」標成選取；下面左邊是六頁的清單，右邊是目前那一頁。左欄 SHALL 維持原樣，標示現在設定的是哪個專案。

按上方那一列的其他頁 SHALL 離開專案設定並打開那一頁。按 Esc SHALL 回到打開前選到的 agent 或專案；正在輸入文字，或對話框、選單開著時 SHALL NOT 離開。

沒有 Speclink、還沒啟用，或規格在團隊伺服器上的專案 SHALL NOT 有這一項。

說明專案裡沒有某一種 agent 的 Speclink 技能時，提示 SHALL 可以直接打開那個專案的「AI 工具」。

#### Scenario: 從看板進入

- **WHEN** 使用者在 `acme-web` 的看板按「專案設定」
- **THEN** 主區是 `acme-web` 的專案說明，左欄照常列出所有 agent 的狀態

#### Scenario: 從別的專案進入

- **WHEN** 主區是 `acme-web` 的終端機，使用者從 `acme-api` 的專案選單選「專案設定」
- **THEN** 主區是 `acme-api` 的設定，按 Esc 回到原本的終端機

#### Scenario: 按 Esc 回去

- **WHEN** 使用者從 `acme-web` 的看板打開專案設定，沒有在輸入文字，按 Esc
- **THEN** 主區回到 `acme-web` 的看板

#### Scenario: 按其他頁離開

- **WHEN** 使用者在 `acme-web` 的專案設定，沒有未儲存的修改，按上方的「規格」
- **THEN** 主區是 `acme-web` 的規格清單

#### Scenario: 有修改時按其他頁

- **WHEN** 使用者改了專案說明還沒儲存，按上方的「變更」
- **THEN** 先問要不要捨棄；選「繼續編輯」時留在專案說明，內容還在

#### Scenario: 規格在團隊伺服器上

- **WHEN** `acme-web` 的規格在團隊伺服器上，使用者看它的主區與專案選單
- **THEN** 兩處都沒有「專案設定」

#### Scenario: 開工時發現沒有技能

- **WHEN** 使用者按「開工」，畫面說明 `acme-web` 沒有 Codex 的 Speclink 技能，使用者按提示上的「到「AI 工具」安裝」
- **THEN** 主區是 `acme-web` 專案設定的「AI 工具」


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->

---
### Requirement: 六頁的內容照 Desktop

專案設定 SHALL 有專案說明、產出規則、審查規則、子代理模型、產出流程與 AI 工具六頁，欄位、說明、儲存方式與檢查都 SHALL 和 Speclink Desktop 相同，寫入的是同一份檔案。

設定檔讀不懂時 SHALL 說明原因，並停用那一份檔案的儲存。

#### Scenario: 改產出規則

- **WHEN** 使用者在產出規則加一條並儲存
- **THEN** 專案的設定檔多了那一條，其他內容與註解不變；Desktop 打開同一頁看得到它

#### Scenario: 設定檔有語法錯誤

- **WHEN** 專案的設定檔少了一個引號
- **THEN** 前五頁說明讀不懂的原因、不能儲存；「AI 工具」照常可用

#### Scenario: 寫不進去

- **WHEN** 設定檔不能寫入，使用者按儲存
- **THEN** 畫面說明原因，修改的內容還在；worktree 開關除外，它回到檔案現在的值，和 Speclink Desktop 相同


<!-- @trace
source: add-herd-project-settings
updated: 2026-12-25T06:54:34+08:00
-->

---
### Requirement: 沒有儲存的修改不會不見

有沒儲存的修改時，離開專案設定、切到別的專案或結束 app 之前 SHALL 先問要不要捨棄。在六頁之間切換 SHALL NOT 問，修改 SHALL 保留。

打開期間檔案被改變時，沒改過的欄位 SHALL 換成檔案現在的值，使用者改過的 SHALL 留著。檔案一時讀不懂 SHALL NOT 當成內容被改掉。使用者自己儲存的 SHALL NOT 說成被別人改變。

#### Scenario: 點左欄的 agent

- **WHEN** 使用者改了專案說明還沒儲存，點左欄的 `t17p`
- **THEN** 先問要不要捨棄；選「繼續編輯」時留在專案說明，內容還在

#### Scenario: 檔案在這段期間改變

- **WHEN** 使用者改到一半，agent 改了同一份設定檔
- **THEN** 畫面說明檔案已經改變，使用者的修改還在；儲存只寫入目前這一張卡的內容，其他設定不變

#### Scenario: 兩邊改了同一頁的不同欄位

- **WHEN** 使用者改了 Claude Code 審查用的模型還沒儲存，這時檔案裡 Codex 驗證用的模型被改掉，使用者接著儲存
- **THEN** 檔案裡兩個都是新的，沒有寫回舊的

#### Scenario: 檔案一時讀不懂

- **WHEN** 使用者關掉 `tdd` 還沒儲存，設定檔被寫壞，隨後又修好
- **THEN** `tdd` 仍是關的，離開時照樣先問

#### Scenario: 讀不懂時按了儲存

- **WHEN** 使用者關掉 `tdd`，設定檔被寫壞，使用者按儲存被擋下，隨後檔案修好
- **THEN** 畫面說明過原因，`tdd` 仍是關的


<!-- @trace
source: add-herd-project-settings
updated: 2026-12-25T06:54:34+08:00
-->

---
### Requirement: 請 agent 更新專案說明

專案說明 SHALL 有「請 agent 更新」，按下後 SHALL 開一個新的 agent 執行更新設定的技能，範圍是專案說明，並進入它的終端機，因為寫入前要由使用者確認。

有沒儲存的修改時 SHALL 停用並說明先儲存或捨棄。專案沒有這個技能時 SHALL 說明要替哪一種 agent 安裝，並可以直接到「AI 工具」那一頁。使用者隱藏的 agent SHALL NOT 被拿來用；這台電腦找不到能用 Speclink 技能的 agent 時 SHALL 說明這一點，SHALL NOT 請使用者去安裝技能。

#### Scenario: 更新專案說明

- **WHEN** 使用者按「請 agent 更新」，在終端機確認 agent 列出的差異
- **THEN** 專案說明改成新的內容，再打開專案設定時看得到

#### Scenario: 改到一半

- **WHEN** 使用者改了專案說明還沒儲存
- **THEN** 「請 agent 更新」不能按，旁邊寫出先儲存或捨棄

#### Scenario: 只有隱藏的 agent 有技能

- **WHEN** 預設的 agent 是 Claude Code，專案只有 Codex 的技能，而使用者把 Codex 隱藏了
- **THEN** 「請 agent 更新」不能按，旁邊說明專案沒有 Claude Code 的技能，並可以到「AI 工具」安裝

<!-- @trace
source: add-herd-project-settings
updated: 2026-12-25T06:54:34+08:00
-->