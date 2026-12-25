## MODIFIED Requirements

### Requirement: 在看板與路線圖之間切換
<!-- BEFORE: 切換在頁首的最右邊，沒有圖示 -->

有 Speclink 的專案，「變更」的標題後面 SHALL 緊接「看板」與「路線圖」的切換，各有圖示。切換時標題與切換的位置 SHALL NOT 移動；依賴成環的說明 SHALL 排在標題下面。視窗窄、放不下時，搜尋與篩選 SHALL 換到下一列，SHALL NOT 蓋住切換。切換 SHALL NOT 重新讀取資料，也 SHALL NOT 影響正在進行的整批開工。

點別的專案、進入 agent 再回來時，SHALL 維持上次選的看法。重開 app 後 SHALL 回到看板。

#### Scenario: 切到路線圖再回來

- **WHEN** 使用者在看板搜尋 `invite`、切到路線圖，再切回看板
- **THEN** 看板仍是搜尋 `invite` 的結果，捲動位置不變

#### Scenario: 依賴成環時切換

- **WHEN** 兩個變更互相等待，使用者從看板切到「手動驗收」，再切回看板
- **THEN** 標題與切換一直在同一個位置，看板的標題下面寫出成環的是哪幾個變更

#### Scenario: 從終端機回來

- **WHEN** 使用者在路線圖點 `t17p` 進入終端機，再點左欄的專案名稱
- **THEN** 主區是路線圖

### Requirement: 路線圖的列寫出誰在做
<!-- BEFORE: agent 的圖示、編號、狀態與步驟都寫在同一塊，內容和看板的卡片相同 -->

有 agent 在做的變更，那一列的右邊 SHALL 有 agent 的標誌、編號與狀態圓點，按下它 SHALL 進入那個 agent 的終端機。第二行的進度後面 SHALL 接著寫出它正在做的那一步；它在等使用者或出錯時 SHALL 換成那個狀態的顏色，並寫出在等什麼。

有好幾個 agent 時，每個 SHALL 各有自己的標誌與編號，滑鼠提示寫出它的狀態與正在做的那一步。第二行 SHALL 寫點這一列會進入的那一個。

點那一列的其他地方 SHALL 和點看板的卡片相同：有好幾個 agent 時進入在等使用者的，沒有 agent 時打開那個變更的整頁詳情。

#### Scenario: 三個同時在做

- **WHEN** 第 1 波有三個變更，各有一個 agent
- **THEN** 三列的右邊各有自己的 agent，第二行各寫出步驟；在等使用者的那一列，圓點與步驟是橘色

#### Scenario: 一列有兩個 agent

- **WHEN** `bulk-export` 有 `t17p`（在「實作」）與 `t19a`（在「驗證」，正在問使用者問題）
- **THEN** 右邊有 `t17p` 與 `t19a` 兩個，第二行以橘色寫出「驗證」與「在問你問題」；滑鼠停在 `t17p` 上看得到「實作」與「工作中」

#### Scenario: 點列上的其他地方

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在等使用者），使用者點那一列的名稱
- **THEN** 主區是 `t19a` 的終端機

#### Scenario: 點沒有 agent 的列

- **WHEN** 沒有 agent 在做 `add-export-queue`，使用者點那一列的名稱
- **THEN** 主區是 `add-export-queue` 的整頁詳情

#### Scenario: agent 結束

- **WHEN** `t18k` 結束，`add-team-invites` 還有 3 項程式任務
- **THEN** 那一列的 `t18k` 消失，換成「開工」

### Requirement: 從路線圖開工與跑下一步
<!-- BEFORE: 沒有 agent 的列只有開工或下一步，沒有「⋯」 -->

沒有 agent 在做的列 SHALL 有和看板卡片同一顆的開工或下一步，能不能按、會問什麼與送給誰都 SHALL 相同。旁邊 SHALL 有和看板卡片相同的「⋯」。在等前面變更的列 SHALL NOT 有按鈕，並寫出在等哪些變更。

能同時開工的變更有兩個以上時，路線圖右上角 SHALL 有「全部開工」，和看板「提案中」標題的那一顆相同。

#### Scenario: 看著順序開工

- **WHEN** 使用者在路線圖按 `add-export-queue` 的「開工」，再選「用 worktree」
- **THEN** 開了一個新的 agent，那一列寫出它的編號與「實作」，主區仍是路線圖

#### Scenario: 從列上跑別的技能

- **WHEN** 沒有 agent 在做 `add-sso-login`，使用者在那一列的「⋯」選「審查」
- **THEN** 開了一個新的 agent 審查 `add-sso-login`，主區仍是路線圖

#### Scenario: 前一波封存之後

- **WHEN** `add-export-page` 等的兩個變更都封存了
- **THEN** 它移到第 1 波，並出現「開工」
