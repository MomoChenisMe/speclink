## MODIFIED Requirements

### Requirement: 終端機卡上方顯示身分與在做的變更

<!-- BEFORE: 只要有標籤就顯示變更或討論的名稱，一般終端機也一樣 -->

終端機卡的上方 SHALL 顯示圖示、編號與正在做的事。agent 的標籤上有變更或討論時，上方 SHALL 也顯示它的名稱。

下列情況 SHALL NOT 顯示變更或討論的名稱：

- agent 沒有變更或討論的標籤
- 一般終端機，不論有沒有標籤

#### Scenario: 正在做一個變更

- **WHEN** agent `t18k` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`
- **THEN** 上方寫出 `t18k`、「實作」與變更名稱 `bulk-export`

#### Scenario: 中途換了變更

- **WHEN** 使用者正在看 agent `t18k`，它的標籤從 `bulk-export` 換成 `add-team-invites`
- **THEN** 上方在 1 秒內換成 `add-team-invites`

#### Scenario: 貼了標籤的一般終端機

- **WHEN** 一般終端機 `t24q` 開啟時取名為 `dev-server`，標籤是 `speclink.change=bulk-export`
- **THEN** 上方寫出 `dev-server` 與 `t24q`，沒有 `bulk-export`

## ADDED Requirements

### Requirement: 終端機卡上方和左欄寫同一個名稱

終端機卡的上方 SHALL 以圖示與粗體的名稱開頭，後面接編號與正在做的事，並顯示狀態圓點與狀態文字。名稱、正在做的事與狀態 SHALL 和左欄的那一列相同。

#### Scenario: 對照左欄

- **WHEN** 左欄的 `t18k` 那一列寫著 `bulk-export`、「實作」與「工作中」，使用者點它
- **THEN** 終端機卡上方依序是圖示、`bulk-export`、`t18k` 與「實作」，並有藍色圓點與「工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」

### Requirement: 複製編號

終端機卡上方的編號旁 SHALL 有複製按鈕，按下後剪貼簿 SHALL 是那個編號。

#### Scenario: 把編號告訴另一個 agent

- **WHEN** 使用者按 `t18k` 旁的複製按鈕，再到另一個終端機貼上
- **THEN** 貼上的文字是 `t18k`，按鈕曾短暫顯示已複製
