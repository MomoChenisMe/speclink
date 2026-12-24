## Purpose

Speclink Herd 裡單一專案的 Speclink 設定：從專案主區或專案選單進入，看和改六頁設定，並可以請 agent 更新專案說明。邊界在於此 capability 不含 app 自己的設定、各項設定對 agent 的影響，也不改變 Speclink Desktop 的設定頁。

## ADDED Requirements

### Requirement: 打開專案設定

有 Speclink 的專案，主區右上角 SHALL 有「專案設定」，左欄專案選單 SHALL 有同樣的一項。打開後主區 SHALL 顯示六頁的清單與目前那一頁，左欄 SHALL 維持原樣，寫出現在設定的是哪個專案。

左上角 SHALL 有回去的按鈕，回到打開前的地方。沒有 Speclink 的專案 SHALL NOT 有這一項。

#### Scenario: 從看板進入

- **WHEN** 使用者在 `acme-web` 的看板按「專案設定」
- **THEN** 主區是 `acme-web` 的專案說明，左欄照常列出所有 agent 的狀態

#### Scenario: 從別的專案進入

- **WHEN** 主區是 `acme-web` 的終端機，使用者從 `acme-api` 的專案選單選「專案設定」
- **THEN** 主區是 `acme-api` 的設定，回去時是原本的終端機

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
- **THEN** 畫面說明原因，修改的內容還在

### Requirement: 沒有儲存的修改不會不見

有沒儲存的修改時，離開專案設定、切到別的專案或結束 app 之前 SHALL 先問要不要捨棄。在六頁之間切換 SHALL NOT 問，修改 SHALL 保留。

#### Scenario: 點左欄的 agent

- **WHEN** 使用者改了專案說明還沒儲存，點左欄的 `t17p`
- **THEN** 先問要不要捨棄；選「繼續編輯」時留在專案說明，內容還在

#### Scenario: 檔案在這段期間改變

- **WHEN** 使用者改到一半，agent 改了同一份設定檔
- **THEN** 畫面說明檔案已經改變，使用者的修改還在；儲存只寫入目前這一張卡的內容，其他設定不變

### Requirement: 請 agent 更新專案說明

專案說明 SHALL 有「請 agent 更新」，按下後 SHALL 開一個新的 agent 執行更新設定的技能，範圍是專案說明，並進入它的終端機，因為寫入前要由使用者確認。

有沒儲存的修改時 SHALL 停用並說明先儲存或捨棄。專案沒有這個技能時 SHALL 說明要安裝哪一份。

#### Scenario: 更新專案說明

- **WHEN** 使用者按「請 agent 更新」，在終端機確認 agent 列出的差異
- **THEN** 專案說明改成新的內容，再打開專案設定時看得到

#### Scenario: 改到一半

- **WHEN** 使用者改了專案說明還沒儲存
- **THEN** 「請 agent 更新」不能按，旁邊寫出先儲存或捨棄
