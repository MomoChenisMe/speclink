## MODIFIED Requirements

### Requirement: 專案頁列出每個 agent
<!-- BEFORE: 狀態和左欄的那一列相同；左欄現在平常只有圓點，這裡的寫法不變 -->

沒有 Speclink、只有規格資料夾、規格在團隊的伺服器上，或設定檔讀不懂的專案，點它的名稱時，主區 SHALL 顯示專案頁，每個 agent 與終端機一格，寫出圖示、名稱、編號、狀態、正在做的事與目前畫面的最後 6 行。名稱、編號、正在做的事與狀態圓點的顏色 SHALL 和左欄的那一列相同；左欄只寫圓點的狀態，這裡 SHALL 仍然寫出文字。內容 SHALL 在 3 秒內反映新的輸出。讀取輸出時 SHALL NOT 捲動那個終端機。最後 6 行的取法 SHALL 和看板的卡片相同（`herd-board`）。

規格在本機的專案，點它的名稱時顯示看板，不顯示專案頁。

點一格 SHALL 進入它的終端機。

#### Scenario: 一次看三個 agent

- **WHEN** 沒有 Speclink 的 `docs-site` 有三個 agent 在工作，使用者點左欄的 `docs-site`，切到「Agent」
- **THEN** 主區有三格，各自寫出名稱、編號、正在做的事與最後 6 行，內容隨輸出更新

#### Scenario: 沒有任何 agent

- **WHEN** 專案沒有任何 agent 或終端機
- **THEN** 專案頁說明還沒有 agent，並有按鈕開預設的 agent

#### Scenario: 規格在本機的專案

- **WHEN** 規格在本機的 `acme-web` 有三個 agent 在工作，使用者點左欄的 `acme-web`
- **THEN** 主區是看板，沒有 agent 的格子

#### Scenario: 看得到 agent 寫的結論

- **WHEN** `docs-site` 的 Claude Code 寫完結論後停下來，輸入框下面有 3 行狀態列
- **THEN** 它那一格看得到結論，沒有輸入框與狀態列
