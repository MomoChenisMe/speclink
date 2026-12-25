## MODIFIED Requirements

### Requirement: 打開專案設定
<!-- BEFORE: 上方一列是回去的按鈕、「專案設定」與專案的名稱 -->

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
