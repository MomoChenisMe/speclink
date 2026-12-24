## MODIFIED Requirements

### Requirement: 主區顯示選到的 agent 畫面
<!-- BEFORE: 主區是唯讀的文字，顯示最後 40 行並在 2 秒內更新 -->

使用者點左欄的一列時，主區 SHALL 顯示那個終端機，內容隨它的輸出更新。使用者只是看著、沒有操作時，SHALL NOT 捲動那個終端機。

#### Scenario: 看 agent 在做什麼

- **WHEN** 使用者點左欄上的 `t17p`
- **THEN** 主區上方寫出圖示、`t17p`、正在做的事與工作資料夾，下方是它的終端機，內容隨 agent 的輸出更新

#### Scenario: 持續顯示時不捲動

- **WHEN** 主區持續顯示 `t17p` 一分鐘，使用者沒有操作 `t17p`
- **THEN** `t17p` 停在原本的捲動位置

#### Scenario: 看的時候終端機結束

- **WHEN** 主區正在顯示 `t17p`，而 `t17p` 結束
- **THEN** 主區改為說明 `t17p` 已經結束，左欄沒有選取任何一列

#### Scenario: 還沒選任何一列

- **WHEN** 清單上有專案、已連上 herdr-core，使用者還沒點任何一列
- **THEN** 主區說明從左欄選一個 agent 來看
