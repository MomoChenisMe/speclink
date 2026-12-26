## MODIFIED Requirements

### Requirement: 把進度交給 flockbell

<!-- BEFORE: 只有離開專案資料夾的 agent 不交出變更名稱、進度與下一步 -->

清單上的專案裡，標記了變更的 agent SHALL 在 flockbell 顯示變更名稱、任務進度，以及卡片上那一顆下一步；要開新的 agent 才能做的那一步 SHALL NOT 放上去。任務數改變後，flockbell 的進度 SHALL 在 5 秒內跟著改變。離開專案資料夾的 agent 與算在討論上的 agent（`herd-app`）SHALL NOT 交出這三項，flockbell 只顯示它們的狀態。

Speclink Herd 結束或當掉後，進度與按鈕 SHALL 在一分鐘內從 flockbell 消失。

在 flockbell 按下一步時，指令由 flockbell 直接送出，所以 Speclink Herd 不換那個 agent 的標籤。

#### Scenario: 任務做到一半

- **WHEN** `bulk-export` 有 8 項任務，`t17p` 完成第 4 項
- **THEN** flockbell 上 `t17p` 的進度是 50%，名稱是 `bulk-export`

#### Scenario: 從 flockbell 按下一步

- **WHEN** `bulk-export` 在 worktree 裡做完，使用者在 flockbell 按「合併」
- **THEN** `t17p` 收到和在看板按相同的指令，開始合併

#### Scenario: hc 不支援共用文件

- **WHEN** 電腦上的 hc 沒有共用文件的功能
- **THEN** 看板、開工與下一步照常可用，flockbell 只顯示 agent 的狀態

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出
- **THEN** flockbell 上的 `t20b` 有狀態，沒有它最後寫的那個變更的名稱、進度與下一步

#### Scenario: 離開了專案的資料夾

- **WHEN** `acme-web` 的 `t17p` 在清單以外的 `/work/playground` 裡，標籤是 `speclink.change=bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** flockbell 上的 `t17p` 仍列在 Speclink Herd，有狀態，沒有 `acme-web` 那一個的進度與下一步
