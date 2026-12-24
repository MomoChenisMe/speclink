## MODIFIED Requirements

### Requirement: 每一列顯示編號、狀態與正在做的事

<!-- BEFORE: 編號排在最前面，狀態文字在右邊，第二行是「做法 · 名稱」，沒有狀態圓點 -->

左欄的每一列 SHALL 分成兩行：

- 第一行：agent 的圖示與粗體的名稱，右邊是 herdr-core 給的編號與狀態圓點
- 第二行：正在做的事，後面接狀態文字

狀態 SHALL 同時用文字與顏色表示，圓點和文字用同一個顏色。列太窄時 SHALL 截短名稱與正在做的事；編號、圓點與狀態文字 SHALL 完整顯示。終端機的標籤 `herdr.seen` 或 `flockbell.seen` 等於它目前的 `turn` 時，算使用者看過了。

| herdr-core 回報的狀態 | 文字 | 顏色 |
| --- | --- | --- |
| `blocked`，原因是 `permission` | 在等你允許 | 橘 |
| `blocked`，原因是 `question` | 在問你問題 | 橘 |
| `blocked`，原因是 `auth` | 在等你登入 | 橘 |
| `blocked`，沒有原因 | 在等你回答 | 橘 |
| `working` | 工作中 | 藍 |
| `done`，使用者還沒看過 | 做完了 | 綠 |
| `done`，使用者看過了 | 做完了 | 灰 |
| `error` | 出錯了 | 紅 |
| `idle` | 閒著 | 灰 |
| 沒有回報 | 不顯示狀態文字與圓點 | 無 |

#### Scenario: agent 等使用者允許

- **WHEN** agent `t17p` 回報 `blocked`，原因是 `permission`
- **THEN** 它的第一行右邊是 `t17p` 與橘色圓點，第二行有橘色的「在等你允許」

#### Scenario: 在別的 app 看過做完的 agent

- **WHEN** agent `t18k` 回報 `done`、`turn` 是 12，使用者在 Herdr 裡看了它，標籤變成 `herdr.seen=12`
- **THEN** 它的列仍寫「做完了」，圓點與文字從綠色變成灰色

#### Scenario: 一般的終端機

- **WHEN** 某個終端機裡只有 shell，沒有回報過狀態，開啟時取名為 `dev-server`
- **THEN** 它的列用終端機的圖示，第一行是 `dev-server` 與編號，第二行是目前執行的程式名稱，沒有狀態文字與圓點

#### Scenario: 名稱與訊息都很長

- **WHEN** agent `t17p` 的名稱與回報的訊息都超過左欄的寬度，狀態是工作中
- **THEN** 名稱與訊息被截短，`t17p`、圓點與「工作中」都完整，滑鼠停在名稱上看得到全文

### Requirement: 正在做的事優先取 Speclink 的標籤

<!-- BEFORE: 有標籤時寫成「做法 · 名稱」，沒有時依序取標題、訊息、終端機標題與程式名稱 -->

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
- **THEN** 它的第一行是 `bulk-export`，第二行是「實作」與「工作中」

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
| `speclink-manual`（表上沒有的） | manual |

#### Scenario: agent 沒有 Speclink 的標籤

- **WHEN** agent 沒有任何 `speclink.` 開頭的標籤，它回報的標題是「修正登入頁的錯字」，訊息是「測試都通過了」
- **THEN** 它的第一行是「修正登入頁的錯字」，第二行是「測試都通過了」與狀態文字

#### Scenario: agent 什麼都沒說

- **WHEN** Claude Code 沒有 `speclink.` 開頭的標籤，也沒有回報訊息，狀態是閒著
- **THEN** 它的第二行是「Claude Code」與「閒著」

## ADDED Requirements

### Requirement: 名稱優先取變更或討論

一列的名稱 SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.change`
2. 標籤 `speclink.discussion`
3. agent 回報的標題
4. 終端機的標題
5. 開啟時取的 hc 名字
6. 目前執行的程式名稱

一般終端機：

1. 開啟時取的 hc 名字
2. 目前執行的程式名稱

上面都沒有值時，名稱 SHALL 寫種類：agent 寫它的種類，例如「Claude Code」；一般終端機寫「終端機」。

#### Scenario: 剛打開、還不知道程式名稱

- **WHEN** 一般終端機 `t25a` 沒有取名，herdr-core 還沒有回報它目前執行的程式
- **THEN** 它那一列的名稱是「終端機」，不是空白

#### Scenario: 標籤換成別的變更

- **WHEN** `t18k` 的標籤從 `speclink.change=bulk-export` 換成 `speclink.change=add-team-invites`
- **THEN** 它那一列的名稱在 1 秒內換成 `add-team-invites`，編號不變

##### Example: 名稱的來源

| 種類 | 標籤 | 標題 | hc 名字 | 程式 | 名稱 |
| --- | --- | --- | --- | --- | --- |
| agent | `speclink.change=bulk-export`、`speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | bulk-export |
| agent | `speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | export-plan |
| agent | （沒有） | 修正登入頁的錯字 | login | claude | 修正登入頁的錯字 |
| agent | （沒有） | （沒有） | login | claude | login |
| agent | （沒有） | （沒有） | （沒有） | codex | codex |
| 一般終端機 | （沒有） | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | （沒有） | zsh | zsh |

### Requirement: 專案標題列有字母方塊

左欄每個專案的標題列 SHALL 以一個方塊開頭，方塊裡是專案名稱的第一個字，英文字母用大寫。

#### Scenario: 兩個專案

- **WHEN** 清單上有 `acme-web` 與 `文件站`
- **THEN** 兩個標題列的方塊分別是「A」與「文」

### Requirement: 專案標題列顯示分支與還沒推送的數量

專案標題列的右邊 SHALL 顯示主資料夾目前的 git 分支。分支有提交還沒推送時，後面 SHALL 接 `↑` 與數量。

數量 SHALL 是比下列第一個存在的分支多出來的提交數：

1. 同名的遠端分支，不論在哪一個遠端。有好幾個時，已經在其中任何一個裡的提交 SHALL 算推送過
2. git 設定的上游，而且它是遠端分支

數量 SHALL 以本機記得的遠端分支計算，SHALL NOT 為此連到網路。分支或數量改變後，左欄 SHALL 在 15 秒內更新。

下列情況 SHALL NOT 顯示數量：沒有還沒推送的提交、上面兩個分支都不存在。

下列情況 SHALL NOT 顯示分支，也 SHALL NOT 顯示錯誤：資料夾不是 git 專案、沒有停在任何分支上、讀不到 git 的資料。

#### Scenario: 有兩個提交還沒推送

- **WHEN** `acme-web` 停在 `main`，比本機記得的遠端多兩個提交
- **THEN** `acme-web` 的標題列右邊是 `main ↑2`，螢幕閱讀器念得出「2 個提交還沒推送」

#### Scenario: 推送之後

- **WHEN** 使用者在終端機裡把那兩個提交推送出去
- **THEN** 15 秒內標題列變成 `main`，沒有數量

#### Scenario: 功能分支推送到同名的遠端分支

- **WHEN** `acme-web` 停在從 `origin/main` 開出來的 `bulk-export`，有一個提交，使用者以 `git push origin bulk-export` 推送，上游仍是 `origin/main`
- **THEN** 15 秒內標題列是 `bulk-export`，沒有數量

#### Scenario: 功能分支推送到自己的 fork

- **WHEN** `acme-web` 有原專案與自己的 fork 兩個遠端，停在從原專案的 `main` 開出來的 `bulk-export`，有一個提交，使用者把它推送到 fork
- **THEN** 15 秒內標題列是 `bulk-export`，沒有數量

#### Scenario: 上游是本機分支

- **WHEN** `acme-web` 停在 `bulk-export`，它的上游是本機的 `main`，比 `main` 多一個提交，而且從來沒有推送過
- **THEN** 標題列是 `bulk-export`，沒有數量

#### Scenario: worktree 裡的 agent 在別的分支

- **WHEN** `acme-web` 的主資料夾停在 `main`，某個 agent 在它的 worktree 裡用 `bulk-export` 分支
- **THEN** 標題列仍是 `main`

#### Scenario: 不是 git 專案

- **WHEN** 清單上的 `docs-site` 不是 git 專案
- **THEN** 它的標題列只有方塊與名稱，沒有錯誤訊息
