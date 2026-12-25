## MODIFIED Requirements

### Requirement: 每一列顯示編號、狀態與正在做的事
<!-- BEFORE: 第二行一律接狀態文字，狀態同時用文字與顏色表示 -->

左欄的每一列 SHALL 分成兩行：

- 第一行：agent 的標誌與粗體的名稱，右邊是 herdr-core 給的編號與狀態圓點
- 第二行：正在做的事

agent 在等使用者或出錯時，第二行 SHALL 接著寫出狀態文字，而且整行用和圓點相同的顏色。其他狀態 SHALL 只有圓點，狀態文字 SHALL 寫在第二行的滑鼠提示與這一列的無障礙名稱裡。

列太窄時 SHALL 截短名稱與正在做的事；編號、圓點與第二行寫出來的狀態文字 SHALL 完整顯示。工作中的圓點 SHALL 緩慢明暗變化，系統要求減少動態效果時 SHALL NOT 變化。

終端機的標籤 `herdr.seen` 或 `flockbell.seen` 等於它目前的 `turn` 時，算使用者看過了。

| herdr-core 回報的狀態 | 文字 | 顏色 | 第二行寫出文字 |
| --- | --- | --- | --- |
| `blocked`，原因是 `permission` | 在等你允許 | 橘 | 是 |
| `blocked`，原因是 `question` | 在問你問題 | 橘 | 是 |
| `blocked`，原因是 `auth` | 在等你登入 | 橘 | 是 |
| `blocked`，沒有原因 | 在等你回答 | 橘 | 是 |
| `working` | 工作中 | 藍 | 否 |
| `done`，使用者還沒看過 | 做完了 | 綠 | 否 |
| `done`，使用者看過了 | 做完了 | 灰 | 否 |
| `error` | 出錯了 | 紅 | 是 |
| `idle` | 閒著 | 灰 | 否 |
| 沒有回報 | 沒有狀態文字與圓點 | 無 | 否 |

#### Scenario: agent 等使用者允許

- **WHEN** agent `t17p` 正在「實作」，回報 `blocked`，原因是 `permission`
- **THEN** 它的第一行右邊是 `t17p` 與橘色圓點，第二行是「實作」與「在等你允許」，整行都是橘色

#### Scenario: agent 正在工作

- **WHEN** agent `t18k` 正在「實作」，回報 `working`
- **THEN** 它的第一行右邊是 `t18k` 與藍色圓點，第二行只有灰色的「實作」；滑鼠停在第二行上看得到「工作中」，螢幕閱讀器也念得出「工作中」

#### Scenario: 在別的 app 看過做完的 agent

- **WHEN** agent `t18k` 回報 `done`、`turn` 是 12，使用者在 Herdr 裡看了它，標籤變成 `herdr.seen=12`
- **THEN** 它的圓點從綠色變成灰色，滑鼠提示仍寫「做完了」

#### Scenario: 一般的終端機

- **WHEN** 某個終端機裡只有 shell，沒有回報過狀態，開啟時取名為 `dev-server`
- **THEN** 它的列用終端機的圖示，第一行是 `dev-server` 與編號，第二行是目前執行的程式名稱，沒有狀態文字與圓點

#### Scenario: 名稱與訊息都很長

- **WHEN** agent `t17p` 的名稱與回報的訊息都超過左欄的寬度，狀態是在問使用者問題
- **THEN** 名稱與訊息被截短，`t17p`、圓點與「在問你問題」都完整，滑鼠停在名稱上看得到全文

### Requirement: 列的順序不隨狀態改變
<!-- BEFORE: 同一個專案底下的列只依開啟的先後排列，沒有階層 -->

同一個專案底下，最外層的列 SHALL 依終端機開啟的先後排列；一個終端機開的其他終端機 SHALL 緊接在它底下，同一層也依開啟的先後。狀態改變時，列的位置 SHALL NOT 改變。

⌘J 與搜尋裡「左欄由上到下」的順序 SHALL 是這個順序。

和左欄的位置無關的地方 SHALL 仍依開啟的先後：看板的卡片上有好幾個 agent 時依開啟的先後排列；好幾個 agent 都可以收下一步或手動驗收的問題時，送給最早開的；同一項手動任務有好幾個 agent 處理過時，寫出最後開的。

#### Scenario: 狀態改變時不跳動

- **WHEN** 專案底下依序有 `t11`、`t12`、`t13`，`t13` 從工作中變成在等使用者
- **THEN** 三列的順序仍是 `t11`、`t12`、`t13`，只有 `t13` 那一列變成橘色

#### Scenario: 下一步送給最早開的

- **WHEN** 左欄由上到下是 `t1`、`t1` 後來開的 `t5`、使用者開的 `t3`；`t3` 比 `t5` 早開，兩個都在做 `bulk-export`、都閒著，使用者按它的下一步
- **THEN** 送給 `t3`，和卡片上排第一個的相同

##### Example: 好幾層的順序

- **GIVEN** 依開啟的先後是 `t1`、`t2`、`t3`、`t4`；`t1` 開了 `t2` 與 `t4`，`t2` 開了 `t3`

| 情況 | 由上到下 | 縮排的層數 |
| --- | --- | --- |
| 四個都在 | `t1`、`t2`、`t3`、`t4` | 0、1、2、1 |
| `t2` 結束後 | `t1`、`t4`、`t3` | 0、1、0 |

### Requirement: 正在做的事優先取 Speclink 的標籤
<!-- BEFORE: 來源的順序相同，情境裡的第二行後面還有狀態文字 -->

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
- **THEN** 它的第一行是 `bulk-export`，第二行是「實作」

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
| `speclink-example`（表上沒有的） | example |

#### Scenario: agent 沒有 Speclink 的標籤

- **WHEN** agent 沒有任何 `speclink.` 開頭的標籤，它回報的標題是「修正登入頁的錯字」，訊息是「測試都通過了」
- **THEN** 它的第一行是「修正登入頁的錯字」，第二行是「測試都通過了」

#### Scenario: agent 什麼都沒說

- **WHEN** Claude Code 沒有 `speclink.` 開頭的標籤，也沒有回報訊息，狀態是閒著
- **THEN** 它的第二行是「Claude Code」

## ADDED Requirements

### Requirement: 專案整列都可以點

左欄的專案標題列 SHALL 整列都可以點，按下後打開這個專案的頁面。「＋」與小箭頭 SHALL 維持自己的動作，按它們 SHALL NOT 打開專案的頁面。

滑鼠移到這一列時 SHALL 有底色。主區正在顯示屬於這個專案的東西時，它的字母方塊 SHALL 填滿主色；主區是這個專案的頁面時，整列 SHALL 另有淡主色底；整頁詳情與專案設定也是這個專案的頁面。主區暫時換成連線說明時，兩種標示 SHALL 維持原樣，接上之後回到同一個畫面。

#### Scenario: 點專案名稱以外的地方

- **WHEN** 使用者點 `acme-web` 那一列名稱與分支之間的空白
- **THEN** 主區換成 `acme-web` 的看板，和點名稱相同

#### Scenario: 看著 agent 時認得出是哪個專案

- **WHEN** 清單上有 `acme-web` 與 `acme-api`，主區是 `acme-api` 的 agent `t1a2`
- **THEN** 只有 `acme-api` 的字母方塊填滿主色；淡主色底在 `t1a2` 那一列，不在專案的列

#### Scenario: 正在看整頁詳情時停掉 hc

- **WHEN** 主區是 `acme-web` 的變更 `bulk-export` 的整頁詳情，hc 停了
- **THEN** 主區換成連線說明，`acme-web` 的字母方塊仍填滿主色，整列仍有淡主色底；接上之後回到那個詳情

#### Scenario: 按「＋」

- **WHEN** 主區是 `acme-web` 的看板，使用者按 `acme-api` 那一列的「＋」
- **THEN** `acme-api` 開了預設的 agent，沒有先換成 `acme-api` 的看板

### Requirement: agent 的標誌是彩色

Speclink Herd 畫出 agent 標誌的地方 SHALL 用各家自己的彩色標誌。設定的「Agent」只寫名稱，沒有標誌。

| agent | 標誌的顏色 |
| --- | --- |
| Claude Code | 橘色 |
| Codex | 藍紫漸層 |
| Antigravity | 彩色 |
| Pi | 和一般文字相同，亮色外觀是深色，深色外觀是淺色 |
| 一般終端機、認不得的 agent | 灰色的線條圖示；在選單裡和其他項目的圖示同色 |

標誌的顏色 SHALL NOT 隨所在的列有沒有選取而改變。標誌旁邊沒有產品名時，螢幕閱讀器 SHALL 念得出是哪一種。

#### Scenario: 一眼分出兩種 agent

- **WHEN** `acme-web` 底下有一個 Claude Code 與一個 Codex
- **THEN** 左欄、看板的卡片與「＋」的選單裡，前者的標誌都是橘色，後者都是藍紫漸層

#### Scenario: 選單裡的終端機

- **WHEN** 使用者打開專案的選單
- **THEN** 「終端機」的圖示和「在 Finder 打開」的圖示同色；左欄裡終端機的圖示是灰色

#### Scenario: 深色外觀的 Pi

- **WHEN** 使用者把外觀換成深色，左欄有一個 Pi
- **THEN** Pi 的標誌是淺色，在深色底上看得見

### Requirement: 子終端機縮排在開它的那個底下

一個終端機開的其他終端機 SHALL 緊接在它底下並縮排，可以好幾層。超過 4 層的 SHALL 照順序排，縮排停在第 4 層。

下列情況 SHALL 排在最外層：

- 開它的終端機已經結束
- 開它的終端機屬於別的專案，或不在左欄
- 不知道是誰開的

縮排的列 SHALL 讓螢幕閱讀器念得出是由哪一個開啟。

#### Scenario: agent 開了測試用的終端機

- **WHEN** agent `t218` 用 `hc run` 開了跑 e2e 測試的 `t219`，兩個都在 `acme-web`
- **THEN** `t219` 緊接在 `t218` 底下並縮排，念得出由 `t218` 開啟

#### Scenario: 開它的結束了

- **WHEN** `t218` 結束，`t219` 還在執行
- **THEN** `t219` 在 1 秒內移到最外層，仍在 `acme-web` 底下

#### Scenario: 由別的專案的 agent 開的

- **WHEN** `acme-api` 的 `t1a2` 在 `acme-web` 的資料夾開了 `t21d`
- **THEN** `t21d` 在 `acme-web` 底下的最外層，不在 `t1a2` 底下
