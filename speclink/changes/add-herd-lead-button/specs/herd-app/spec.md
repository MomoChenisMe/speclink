## MODIFIED Requirements

### Requirement: 正在做的事優先取 Speclink 的標籤
<!-- BEFORE: 名稱表沒有統籌，會寫成標籤的原文 -->

一列「正在做的事」SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.skill`：寫成做法的名稱
2. agent 回報的訊息，內容和列的名稱不同時才採用
3. agent 的種類，例如「Claude Code」

一般終端機：

1. 目前執行的程式名稱，和列的名稱不同時才採用
2. 「終端機」

#### Scenario: agent 有 Speclink 的標籤

- **WHEN** agent 的標籤是 `speclink.skill=speclink-apply` 與 `speclink.change=bulk-export`，狀態是工作中
- **THEN** 它的名稱是 `bulk-export`，正在做的事是「實作」：左欄寫在第二行的滑鼠提示裡，終端機卡上方直接寫出來

##### Example: 做法的名稱

| `speclink.skill` 的值 | 顯示 |
| --- | --- |
| `speclink-discuss` | 討論 |
| `speclink-propose` | 寫提案 |
| `speclink-ingest` | 併入新需求 |
| `speclink-apply`、`speclink-apply-with-worktree` | 實作 |
| `speclink-analyze` | 檢查文件 |
| `speclink-drift` | 比對落差 |
| `speclink-quality` | 品質關卡 |
| `speclink-review` | 審查 |
| `speclink-verify` | 驗證 |
| `speclink-archive` | 封存 |
| `speclink-worktree-merge` | 合併 |
| `speclink-commit` | 提交 |
| `speclink-improve` | 找改善點 |
| `speclink-audit` | 安全檢查 |
| `speclink-trace` | 查來龍去脈 |
| `speclink-lookup` | 查規格 |
| `speclink-manual` | 產生手冊 |
| `speclink-baseline` | 建立初始規格 |
| `speclink-config` | 整理專案說明 |
| `herdr-speclink-lead` | 統籌 |
| `speclink-example`（表上沒有的） | example |

#### Scenario: agent 沒有 Speclink 的標籤

- **WHEN** agent 沒有任何 `speclink.` 開頭的標籤，它回報的標題是「修正登入頁的錯字」，訊息是「測試都通過了」
- **THEN** 它的第一行是「修正登入頁的錯字」，第二行是「測試都通過了」

#### Scenario: agent 什麼都沒說

- **WHEN** Claude Code 沒有 `speclink.` 開頭的標籤，也沒有回報訊息，狀態是閒著
- **THEN** 它的第二行是「Claude Code」

#### Scenario: 正在統籌的 agent

- **WHEN** Claude Code 的標籤是 `speclink.skill=herdr-speclink-lead` 與 `speclink-herd.task=統籌 acme-web 剩下的變更`，沒有變更與討論
- **THEN** 它的名稱是「統籌 acme-web 剩下的變更」，左欄的第二行是「統籌」，前面沒有圖示與進度
