# herd-app Specification

## Purpose

桌面 app「Speclink Herd」的視窗、專案清單、左欄與主區：使用者在一個視窗裡看到每個專案有哪些 agent 與終端機、各自在做什麼。邊界在於此 capability 不含和 herdr-core 的連線細節（見 `herd-core-connection`），也不含 Speclink Desktop 的任何畫面。

## Requirements

### Requirement: 和 Speclink Desktop 並存的獨立 app

Speclink Herd SHALL 是獨立的桌面 app，有自己的名稱與圖示，可以和 Speclink Desktop 同時執行。兩個 app 的設定資料 SHALL 分開存放。

#### Scenario: 兩個 app 同時開著

- **WHEN** Speclink Desktop 正在執行，使用者打開 Speclink Herd
- **THEN** 兩個 app 各有一個視窗，在 Dock 上是兩個不同的名稱與圖示，Speclink Desktop 開著的專案不變


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 結束 app 不影響 agent

關閉視窗或結束 Speclink Herd 時，app SHALL NOT 結束任何終端機或 agent。

#### Scenario: 結束 app 後 agent 繼續做事

- **WHEN** 某個 agent 正在工作，使用者結束 Speclink Herd
- **THEN** 那個 agent 繼續工作，在 Herdr 或 `hc` 裡看得到它，狀態沒有改變


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 左欄依專案列出 agent 與終端機

左欄 SHALL 為清單上的每個專案列出一組，組內是屬於它的 agent 與終端機。專案 SHALL 依加入的先後排列。

不屬於任何清單上專案的終端機 SHALL NOT 出現在左欄。

#### Scenario: 兩個專案各有 agent

- **WHEN** 清單上有 `acme-web` 與 `acme-api`，前者有兩個 agent，後者有一個 agent 與一個終端機
- **THEN** 左欄有兩組，`acme-web` 底下兩列，`acme-api` 底下兩列

#### Scenario: 專案沒有終端機

- **WHEN** 清單上的 `docs-site` 沒有任何執行中的終端機
- **THEN** 左欄仍列出 `docs-site`，底下寫出「沒有執行中的 agent」

#### Scenario: 還沒加入任何專案

- **WHEN** 專案清單是空的，而且已連上 herdr-core
- **THEN** 主區說明要先加入專案，並有「加入專案」按鈕


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 終端機依工作資料夾歸到專案

終端機 SHALL 依它目前的工作資料夾歸到專案；資料夾不在清單上的任何專案裡時，SHALL 留在它原本的專案。判定 SHALL 依下列順序，以第一個成立的為準：

1. 工作資料夾在清單上的專案裡：歸到那個專案。資料夾在 git worktree 裡時，先換成主資料夾裡的相同位置；好幾個專案都包含這個位置時，取路徑最長的那一個
2. 它有標籤 `speclink-herd.project`：歸到標籤寫的專案；那個專案不在清單上時，不屬於任何專案，不再往下看
3. 開它的終端機屬於清單上的某個專案：跟著開它的那一個

三項都不成立時，它不屬於任何專案。

暫時問不到它目前的工作資料夾時，例如前景的程式以別的使用者執行（`sudo`），只知道它是在哪個資料夾開的。這時 SHALL 先看第 2 項的標籤；沒有標籤時才以開啟時的資料夾套用第 1 項，最後才是第 3 項。SHALL NOT 因為問不到就把它的標籤改成別的專案。

#### Scenario: worktree 裡的 agent 歸到主專案

- **WHEN** 專案 `/work/acme-web` 在清單上，某個 agent 在它的 worktree `/work/acme-web-worktrees/bulk-export` 裡工作
- **THEN** 這個 agent 列在 `acme-web` 底下

##### Example: 歸屬判定

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-web/tools/cli`，而 `/work/wt/bulk-export` 是 `/work/acme-web` 的 git worktree

| 工作資料夾 | 歸到 | 說明 |
| --- | --- | --- |
| `/work/acme-web/src` | `/work/acme-web` | 在專案的子資料夾 |
| `/work/acme-web/tools/cli/src` | `/work/acme-web/tools/cli` | 兩個都包含，取路徑較長的 |
| `/work/wt/bulk-export` | `/work/acme-web` | worktree 換成主資料夾 |
| `/work/wt/bulk-export/tools/cli` | `/work/acme-web/tools/cli` | 先換位置，再取路徑較長的 |
| `/work/acme-web-old` | 不屬於任何專案 | 只是名稱開頭相同，也沒有標籤 |

#### Scenario: 切到清單以外的資料夾

- **WHEN** 清單上只有 `acme-web`，使用者在它底下的 `t17p` 切到 `/work/playground`，再執行 Claude Code
- **THEN** `t17p` 仍列在 `acme-web` 底下，圖示與狀態換成 Claude Code 的

#### Scenario: agent 在別的資料夾開了背景程式

- **WHEN** `acme-web` 的 agent `t218` 用 `hc run` 在 `/tmp/pg-data` 開了資料庫 `t219`
- **THEN** `t219` 列在 `acme-web` 底下，緊接在 `t218` 後面並縮排

#### Scenario: 原本的專案移出清單再放回來

- **WHEN** `acme-web` 的 `t17p` 在 `/work/playground` 裡，使用者把 `acme-web` 移出清單，再按「放回來」
- **THEN** 移出後左欄沒有 `t17p`，它繼續執行；放回來之後 `t17p` 又列在 `acme-web` 底下

##### Example: 資料夾、標籤與開它的終端機

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-api`，沒有 `/work/old-site`

| 工作資料夾 | `speclink-herd.project` | 開它的終端機屬於 | 歸到 |
| --- | --- | --- | --- |
| `/work/acme-api` | `/work/acme-web` | （沒有） | `/work/acme-api` |
| `/work/playground` | `/work/acme-web` | （沒有） | `/work/acme-web` |
| `/work/playground` | `/work/acme-web` | `/work/acme-api` | `/work/acme-web` |
| `/tmp/pg-data` | （沒有） | `/work/acme-web` | `/work/acme-web` |
| `/tmp/pg-data` | `/work/old-site` | `/work/acme-web` | 不屬於任何專案 |
| `/work/playground` | （沒有） | （沒有） | 不屬於任何專案 |

#### Scenario: 執行需要管理者權限的程式

- **WHEN** `t17p` 在 `acme-web` 開啟，先切到清單上的 `acme-api`，再切到清單以外的 `/work/playground`，在那裡用 `sudo` 執行程式
- **THEN** 程式執行時與結束之後，`t17p` 都列在 `acme-api` 底下，沒有回到 `acme-web`

##### Example: 問不到目前的資料夾

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-api`，沒有 `/work/old-site`

| 開啟時的資料夾 | `speclink-herd.project` | 歸到 | 算在專案的資料夾裡 |
| --- | --- | --- | --- |
| `/work/acme-web` | `/work/acme-api` | `/work/acme-api` | 不算 |
| `/work/acme-web` | `/work/acme-web` | `/work/acme-web` | 算 |
| `/work/acme-web` | `/work/old-site` | 不屬於任何專案 | （不適用） |
| `/work/acme-web` | （沒有） | `/work/acme-web` | 算 |
| `/work/playground` | `/work/acme-api` | `/work/acme-api` | 不算 |
| `/work/playground` | （沒有） | 不屬於任何專案 | （不適用） |

---


<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 每一列顯示編號、狀態與正在做的事

左欄的 agent SHALL 占兩行，一般終端機 SHALL 只占一行。

| 種類 | 第一行 | 第二行 |
| --- | --- | --- |
| agent | 標誌與粗體的名稱，右邊是 herdr-core 給的編號與狀態圓點 | 有在做變更或討論的是圖示與進度，其他的是正在做的事 |
| 一般終端機 | 圖示與一般粗細的名稱，右邊是 herdr-core 給的編號 | 沒有這一行 |

一般終端機正在做的事 SHALL 寫在名稱的滑鼠提示與這一列的無障礙名稱裡；名稱就是目前執行的程式時 SHALL 只寫一次。

agent 在等使用者或出錯時，第二行 SHALL 接著寫出狀態文字，而且整行用和圓點相同的顏色。其他狀態 SHALL 只有圓點，狀態文字 SHALL 寫在第二行的滑鼠提示與這一列的無障礙名稱裡。第二行是圖示與進度時，正在做的事也 SHALL 寫在這兩個地方。

列太窄時 SHALL 截短名稱、正在做的事，以及圖示與進度；編號、圓點與第二行寫出來的狀態文字 SHALL 完整顯示。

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

- **WHEN** agent `t17p` 正在「實作」`bulk-export`，回報 `blocked`，原因是 `permission`
- **THEN** 它的第一行右邊是 `t17p` 與橘色圓點，第二行是「在等你允許」，前面是它的圖示與進度，整行都是橘色

#### Scenario: agent 正在工作

- **WHEN** agent `t18k` 正在「實作」`add-team-invites`，完成 8 項任務中的 4 項，回報 `working`
- **THEN** 它的第一行右邊是 `t18k` 與藍色的轉圈圈，第二行是鎚子與 `4/8`，沒有「實作」與「工作中」；滑鼠停在第二行上看得到這兩個，螢幕閱讀器也念得出來

#### Scenario: 在別的 app 看過做完的 agent

- **WHEN** agent `t18k` 回報 `done`、`turn` 是 12，使用者在 Herdr 裡看了它，標籤變成 `herdr.seen=12`
- **THEN** 它的圓點從綠色變成灰色，滑鼠提示仍寫「做完了」

#### Scenario: 一般的終端機

- **WHEN** 某個終端機裡只有 shell，沒有回報過狀態，開啟時取名為 `dev-server`
- **THEN** 它的列只有一行：終端機的圖示、`dev-server` 與編號，沒有狀態文字與圓點；滑鼠停在名稱上看得到目前執行的程式名稱，螢幕閱讀器也念得出來

#### Scenario: 名稱就是目前執行的程式

- **WHEN** 某個終端機裡只有 `zsh`，開啟時沒有取名，它的列名是 `zsh`
- **THEN** 滑鼠停在名稱上只看到 `zsh`，螢幕閱讀器也只念一次

#### Scenario: 名稱與訊息都很長

- **WHEN** agent `t17p` 的名稱與回報的訊息都超過左欄的寬度，狀態是在問使用者問題
- **THEN** 名稱與訊息被截短，`t17p`、圓點與「在問你問題」都完整，滑鼠停在名稱上看得到全文


<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 正在做的事優先取 Speclink 的標籤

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


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 列的順序不隨狀態改變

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


<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 加入專案

「加入專案」SHALL 提供兩種方式：選一個資料夾，或勾選 app 找到的專案。

app 找到的專案 SHALL 有兩種來源，同一個資料夾只列一次：

- 現在有終端機在裡面的 git 專案
- Speclink Desktop 最近開啟過的本機專案

已經在清單上的、已經不存在的資料夾與家目錄本身 SHALL NOT 列入。有終端機在裡面的 SHALL 排在前面，其他的最近開啟的在前。

每一項 SHALL 寫出名稱、路徑、有沒有 Speclink，以及下表中第一個成立的說明：

| 情況 | 說明 |
| --- | --- |
| 裡面有 agent | 有幾個 agent 在跑 |
| 裡面只有一般終端機 | 有幾個終端機在跑 |
| 都沒有 | Speclink Desktop 開過 |

確認的按鈕 SHALL 寫出要加入幾個，沒有勾選時 SHALL 停用。

沒有安裝 Speclink Desktop，或讀不到它開過的專案時，SHALL 只列出有終端機的，不說明原因。

#### Scenario: 選資料夾

- **WHEN** 使用者選了 `/work/acme-web`
- **THEN** 左欄多一組 `acme-web`，已經在那個資料夾裡的 agent 立刻列在底下

#### Scenario: 勾選找到的專案

- **WHEN** 有三個 agent 在 `/work/acme-api` 裡工作，使用者打開「加入專案」、勾選 `acme-api` 並按「加入 1 個」
- **THEN** 左欄多一組 `acme-api`，底下有三列

#### Scenario: 加入在 Speclink Desktop 開過的專案

- **WHEN** 使用者在 Speclink Desktop 開過 `/work/mobile-app`，現在沒有終端機在裡面，打開 Speclink Herd 的「加入專案」
- **THEN** 清單上有 `mobile-app`，寫著已經有 Speclink 與「Speclink Desktop 開過」；勾選並加入後，左欄多一組 `mobile-app`

#### Scenario: 兩種來源都有

- **WHEN** `/work/infra` 在 Speclink Desktop 開過，現在也有一個 agent 在裡面，專案沒有 Speclink
- **THEN** `infra` 只有一項，寫著還沒有 Speclink 與「有 1 個 agent 在跑」

#### Scenario: 開過的資料夾已經刪除

- **WHEN** 使用者在 Speclink Desktop 開過的 `/work/old-site` 已經被刪除
- **THEN** 清單上沒有 `old-site`

#### Scenario: 選到 worktree

- **WHEN** 使用者選的資料夾是 `/work/acme-web` 的 git worktree
- **THEN** 加入清單的是主資料夾 `/work/acme-web`

#### Scenario: 選到已經在清單上的專案

- **WHEN** 使用者選的資料夾已經在清單上
- **THEN** 清單不變，畫面告訴使用者這個專案已經加入

#### Scenario: 沒有找到專案

- **WHEN** 沒有終端機在清單以外的 git 專案裡，Speclink Desktop 開過的也都已經加入，使用者打開「加入專案」
- **THEN** 對話框只提供選資料夾，並寫出沒有找到其他專案


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->

---
### Requirement: 移出清單不影響檔案與 agent

把專案移出清單時，Speclink Herd SHALL 只更新自己的清單，SHALL NOT 刪除或修改專案的檔案，也 SHALL NOT 結束專案裡的 agent。

#### Scenario: 移出有 agent 在執行的專案

- **WHEN** `acme-web` 有一個 agent 在工作，使用者從專案選單選「移出清單」
- **THEN** 左欄不再有 `acme-web`，它的檔案不變，那個 agent 繼續工作，之後可以從「加入專案」再加回來


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 專案清單在重開後保留

Speclink Herd SHALL 保存專案清單，下次打開時列出相同的專案與順序。

#### Scenario: 重開 app

- **WHEN** 清單上依序有 `acme-web` 與 `acme-api`，使用者結束 app 再打開
- **THEN** 左欄依序列出 `acme-web` 與 `acme-api`

#### Scenario: 專案的資料夾不見了

- **WHEN** 清單上某個專案的資料夾已經被刪除或改名
- **THEN** 它仍在左欄，標示「找不到資料夾」，使用者可以把它移出清單

#### Scenario: 清單檔案壞掉

- **WHEN** 保存清單的檔案內容無法解讀
- **THEN** app 照常打開，清單是空的，畫面說明原因與備份檔的位置，原本的內容保留在備份檔裡


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 主區顯示選到的 agent 畫面

使用者點左欄的一列時，主區 SHALL 顯示那個終端機，內容隨它的輸出更新。使用者只是看著、沒有操作時，SHALL NOT 捲動那個終端機。

終端機卡的上方放不下工作資料夾時，例如旁邊有右欄，SHALL 不寫資料夾，讓名稱與正在做的事有位置；「在 Finder 打開」的按鈕 SHALL 仍然在。

#### Scenario: 看 agent 在做什麼

- **WHEN** 使用者點左欄上的 `t17p`，終端機卡的上方放得下工作資料夾
- **THEN** 主區上方寫出圖示、`t17p`、正在做的事與工作資料夾，下方是它的終端機，內容隨 agent 的輸出更新

#### Scenario: 旁邊有右欄

- **WHEN** 終端機旁邊有右欄，終端機卡的上方放不下工作資料夾
- **THEN** 上方寫出圖示、`t17p` 與正在做的事，按「在 Finder 打開」仍然打開它的工作資料夾

#### Scenario: 持續顯示時不捲動

- **WHEN** 主區持續顯示 `t17p` 一分鐘，使用者沒有操作 `t17p`
- **THEN** `t17p` 停在原本的捲動位置

#### Scenario: 看的時候終端機結束

- **WHEN** 主區正在顯示 `t17p`，而 `t17p` 結束
- **THEN** 主區改為說明 `t17p` 已經結束，左欄沒有選取任何一列

#### Scenario: 還沒選任何一列

- **WHEN** 清單上有專案、已連上 herdr-core，使用者還沒點任何一列
- **THEN** 主區說明從左欄選一個 agent 來看


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 在 Finder 打開專案資料夾

專案選單 SHALL 有「在 Finder 打開」，打開專案的主資料夾。在 macOS 以外的平台，選項的文字 SHALL 是「打開資料夾」。

#### Scenario: 打開資料夾

- **WHEN** 使用者在 `acme-web` 的選單選「在 Finder 打開」
- **THEN** Finder 顯示 `/work/acme-web`

#### Scenario: 資料夾不見了

- **WHEN** 專案標示為「找不到資料夾」
- **THEN** 「在 Finder 打開」不能按


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 介面沿用 Speclink 的外觀與用詞

Speclink Herd 的介面 SHALL 使用 `@speclink/ui` 的元件、顏色與圖示。使用者沒有另外選擇外觀時，SHALL 跟隨系統的亮色或深色。使用者可見的文字 SHALL 是繁體中文，稱使用者加入的資料夾為「專案」。

#### Scenario: 切換系統外觀

- **WHEN** 使用者把系統外觀從亮色改成深色
- **THEN** Speclink Herd 的視窗改成深色，顏色和深色的 Speclink Desktop 相同


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 本機建置安裝

repo SHALL 提供單一指令，建置 Speclink Herd 並安裝到 `/Applications/Speclink Herd.app`。安裝只支援 macOS。

- 沒有加上 `--install` 時，指令只建置，印出成品的位置，exit code 為 0
- 在 macOS 以外的平台加上 `--install` 時，指令在建置之前以非零 exit code 結束，stderr 寫出原因
- Speclink Herd 正在執行時，指令不覆蓋、不代為結束它，以非零 exit code 結束，stderr 請使用者先結束 app

#### Scenario: 建置並安裝

- **WHEN** 在 macOS 上執行 `node scripts/desktop/herd-install.mjs --install`，而且 Speclink Herd 沒在執行
- **THEN** `/Applications/Speclink Herd.app` 是這次建置的版本，exit code 為 0

#### Scenario: app 正在執行

- **WHEN** Speclink Herd 正在執行時執行同一個指令
- **THEN** 已安裝的 app 不變，exit code 非零，stderr 請使用者先結束 app


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 暫不進發版管線

release workflow SHALL NOT 建置或上傳 Speclink Herd。它的版本 SHALL 和 workspace 的版本相同，發版時不需要另外修改。

#### Scenario: 發布新版本

- **WHEN** 推送版本標籤觸發 release workflow
- **THEN** 產出的檔案和加入 `apps/herd` 之前相同，沒有 Speclink Herd 的安裝檔

<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 名稱優先取變更或討論

一列的名稱 SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.change`
2. 標籤 `speclink.discussion`
3. 標籤 `speclink-herd.task`：agent 自己寫的一句話，用一般字型
4. agent 回報的標題
5. 終端機的標題
6. 開啟時取的 hc 名字
7. 目前執行的程式名稱

一般終端機：

1. 開啟時取的 hc 名字
2. 目前執行的程式名稱

算在討論上的 agent（「討論還有刀沒轉出時，寫完提案的 agent 算在討論上」）SHALL 從第 2 項開始取。

上面都沒有值時，名稱 SHALL 寫種類：agent 寫它的種類，例如「Claude Code」；一般終端機寫「終端機」。

#### Scenario: 剛打開、還不知道程式名稱

- **WHEN** 一般終端機 `t25a` 沒有取名，herdr-core 還沒有回報它目前執行的程式
- **THEN** 它那一列的名稱是「終端機」，不是空白

#### Scenario: 標籤換成別的變更

- **WHEN** `t18k` 的標籤從 `speclink.change=bulk-export` 換成 `speclink.change=add-team-invites`
- **THEN** 它那一列的名稱在 1 秒內換成 `add-team-invites`，編號不變

#### Scenario: 統籌別人的 agent

- **WHEN** Claude Code `t1t2` 回報的標題是「Claude Code」，它執行 `hc label t1t2 speclink-herd.task="統籌三個變更的實作"`
- **THEN** 它那一列的名稱在 1 秒內從「Claude Code」換成「統籌三個變更的實作」，終端機卡上方也是

##### Example: 名稱的來源

| 種類 | 標籤 | 標題 | hc 名字 | 程式 | 名稱 |
| --- | --- | --- | --- | --- | --- |
| agent | `speclink.change=bulk-export`、`speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | bulk-export |
| agent | `speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | export-plan |
| agent | `speclink.change=bulk-export`、`speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | bulk-export |
| agent | `speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | 統籌三個變更的實作 |
| agent | `speclink-herd.task=`（只有空白） | 修正登入頁的錯字 | （沒有） | claude | 修正登入頁的錯字 |
| agent | （沒有） | 修正登入頁的錯字 | login | claude | 修正登入頁的錯字 |
| agent | （沒有） | （沒有） | login | claude | login |
| agent | （沒有） | （沒有） | （沒有） | codex | codex |
| 一般終端機 | `speclink-herd.task=統籌三個變更的實作` | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | （沒有） | zsh | zsh |


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 專案標題列有字母方塊

左欄每個專案的標題列 SHALL 以一個方塊開頭，方塊裡是專案名稱的第一個字，英文字母用大寫。

#### Scenario: 兩個專案

- **WHEN** 清單上有 `acme-web` 與 `文件站`
- **THEN** 兩個標題列的方塊分別是「A」與「文」

<!-- @trace
source: restyle-herd-left-column
updated: 2026-12-24T21:29:21+08:00
-->

---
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

<!-- @trace
source: restyle-herd-left-column
updated: 2026-12-24T21:29:21+08:00
-->

---
### Requirement: 每個專案只有一個選單

專案標題列 SHALL 只有一個選單，由「＋」旁的小箭頭打開。所有和專案有關的動作 SHALL 都在這個選單裡，包含開 agent 與終端機、關閉做完的 agent、重新打開剛關掉的、「專案設定」、「在 Finder 打開」與「移出清單」。哪些專案有「專案設定」見 `herd-project-settings`。

#### Scenario: 打開選單

- **WHEN** 使用者按 `acme-web` 的小箭頭，它的規格在本機，有兩個做完的 agent
- **THEN** 選單列出可以開的 agent、「終端機」、「關閉做完的 agent」與數量 2、「專案設定」、「在 Finder 打開」與「移出清單」，標題列沒有其他選單按鈕

#### Scenario: 專案的資料夾不見了

- **WHEN** `acme-web` 標示為「找不到資料夾」，使用者打開它的選單
- **THEN** 開 agent、「終端機」與「在 Finder 打開」不能按，「移出清單」可以按


<!-- @trace
source: add-herd-project-settings
updated: 2026-12-25T06:54:34+08:00
-->

---
### Requirement: 預設視窗的大小

Speclink Herd 打開時，視窗 SHALL 是 1440×900，讓終端機旁邊放得下正在做的變更或討論。視窗可以縮到的最小尺寸 SHALL 是 760×480。

螢幕可用的範圍（扣掉選單列、Dock 或工作列）放不下時，視窗 SHALL 縮到這個範圍內，四邊 SHALL NOT 超出畫面。

#### Scenario: 第一次打開

- **WHEN** 螢幕放得下 1440×900，使用者第一次打開 app，並點一個標記了變更的 agent
- **THEN** 不必調整視窗，終端機旁邊就是那個變更

#### Scenario: 比較小的螢幕

- **WHEN** 螢幕可用的範圍是 1280×775
- **THEN** 視窗是 1280×775，四邊都在畫面裡

<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 跳到下一個在等使用者的 agent

在 macOS 上按 ⌘J 時，主區 SHALL 換成下一個在等使用者的 agent，並取得鍵盤焦點。順序 SHALL 是左欄由上到下，從目前選取的那一列之後開始，到底後從頭繼續。

沒有任何 agent 在等時，主區 SHALL 不變，畫面 SHALL 短暫說明沒有 agent 在等。

專案設定有沒儲存的修改時，換掉主區之前 SHALL 先問要不要捨棄，和點左欄的 agent 相同。

還沒連上 herdr-core 或還沒讀完清單時，不知道有沒有人在等，⌘J SHALL NOT 有作用。對話框或選單（包括展開的下拉選單）開著時也 SHALL NOT 有作用。

#### Scenario: 依序處理三個

- **WHEN** 左欄由上到下有 `t11`、`t12`、`t13` 在等使用者，主區是 `t12`，使用者按兩次 ⌘J
- **THEN** 主區先換成 `t13`，再換成 `t11`

#### Scenario: 沒有人在等

- **WHEN** 沒有任何 agent 在等使用者，使用者按 ⌘J
- **THEN** 主區不變，畫面短暫寫出「沒有 agent 在等你」

#### Scenario: 還沒連上

- **WHEN** herdr-core 沒有在執行，使用者按 ⌘J
- **THEN** 主區不變，畫面也沒有說明有沒有 agent 在等

#### Scenario: 選單開著時按 ⌘J

- **WHEN** `t11` 在等使用者，`acme-web` 的選單開著，使用者按 ⌘J
- **THEN** 選單還開著，主區不變

<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 用快捷鍵打開設定

在 macOS 上按 ⌘, 時，Speclink Herd SHALL 打開設定頁，和按左欄下方的「設定」相同，專案設定有沒儲存的修改時也一樣先問要不要捨棄。對話框或選單（包括展開的下拉選單）開著時 SHALL NOT 有作用。

#### Scenario: 在終端機裡按

- **WHEN** 使用者正在 `t17p` 裡打字，按 ⌘,
- **THEN** 主區換成設定頁，`t17p` 沒有收到按鍵

#### Scenario: 對話框開著時按 ⌘,

- **WHEN** 「加入專案」的對話框開著，使用者按 ⌘,
- **THEN** 對話框還在，主區不變

<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 終端機卡下方提示快捷鍵

在 macOS 上，終端機卡下方 SHALL 有一行小字列出開 agent、開終端機、關閉與跳到下一個在等的四個快捷鍵。這一行 SHALL NOT 顯示 agent 的數量。

#### Scenario: 看著終端機

- **WHEN** 主區是 `t17p` 的終端機
- **THEN** 卡片下方寫出 ⌘T、⌘⇧T、⌘W、⌘J 與各自的用途，沒有任何數量

<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 把資料夾拖進左欄加入專案

使用者把資料夾拖進左欄放開時，Speclink Herd SHALL 把它加入專案清單，結果和在「加入專案」選那個資料夾相同。一次拖好幾個時 SHALL 逐一加入，其中一個失敗 SHALL NOT 影響其他的。還沒處理完又拖了別的東西，因此沒有加入的，畫面 SHALL 說明要再拖一次。

拖著東西經過左欄時，左欄 SHALL 標示可以放開。對話框開著時 SHALL NOT 接受拖放。

#### Scenario: 拖一個資料夾

- **WHEN** 使用者從 Finder 把 `/work/acme-web` 拖進左欄放開
- **THEN** 左欄多一組 `acme-web`，已經在那個資料夾裡的 agent 立刻列在底下

#### Scenario: 已經在清單上

- **WHEN** 使用者拖進兩個資料夾，其中 `/work/acme-web` 已經在清單上
- **THEN** 另一個照常加入，畫面說明 `acme-web` 已經加入過

#### Scenario: 拖的是檔案

- **WHEN** 使用者把一個檔案拖進左欄放開
- **THEN** 清單不變，畫面說明只能拖資料夾

#### Scenario: 拖的是應用程式

- **WHEN** 使用者在 macOS 把 `Acme.app` 拖進左欄放開。Finder 把它顯示成一個檔案，裡面沒有 agent 在工作，也不在清單上
- **THEN** 清單不變，畫面說明只能拖資料夾

<!-- @trace
source: add-herd-drag-and-drop
updated: 2026-12-25T14:13:11+08:00
-->

---
### Requirement: 移出清單後可以放回來

把專案移出清單後，畫面 SHALL 說明資料夾與 agent 都沒有動，並提供「放回來」。按下後，專案 SHALL 回到清單上原本的位置。

「放回來」SHALL 留 10 秒。還留著時又移出別的專案，SHALL 合成一則並重新計時，按一次全部放回原本的位置。放不回去時 SHALL 說明原因，並重新留 10 秒讓使用者再按一次。

#### Scenario: 按錯了

- **WHEN** 清單依序是 `acme-web`、`acme-api`、`docs-site`，使用者把 `acme-api` 移出清單，再按「放回來」
- **THEN** 清單仍依序是 `acme-web`、`acme-api`、`docs-site`，`acme-api` 的 agent 列在底下

#### Scenario: 連續移出兩個

- **WHEN** 清單依序是 `acme-web`、`acme-api`、`docs-site`，使用者移出 `acme-api`，3 秒後再移出 `docs-site`，然後按「放回來」
- **THEN** 畫面只有一則說明，列出這兩個專案；按下後清單依序是 `acme-web`、`acme-api`、`docs-site`

#### Scenario: 放不回去

- **WHEN** 使用者移出 `acme-api` 9 秒後按「放回來」，但清單檔寫不進去
- **THEN** 清單不變，畫面說明沒有放回 `acme-api` 與原因，「放回來」再留 10 秒

#### Scenario: 資料夾在這段期間不見了

- **WHEN** 使用者移出 `acme-api` 之後刪掉它的資料夾，再按「放回來」
- **THEN** `acme-api` 回到清單，標示「找不到資料夾」

<!-- @trace
source: add-herd-drag-and-drop
updated: 2026-12-25T14:13:11+08:00
-->

---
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

<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: agent 的標誌是彩色

Speclink Herd 畫出 agent 標誌的地方 SHALL 用各家自己的彩色標誌。設定的「Agent」只寫名稱，沒有標誌。

| agent | 標誌的顏色 |
| --- | --- |
| Claude Code | 橘色 |
| Codex | 藍紫漸層 |
| Antigravity | 彩色 |
| Pi | 和一般文字相同，亮色外觀是深色，深色外觀是淺色 |
| 一般終端機 | 灰色的圖示，樣子依執行的程式；在選單裡是線條圖示，和其他項目的圖示同色 |
| 認不得的 agent | 灰色的線條圖示 |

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


<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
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

<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 連接線畫出是誰開的

左欄縮排的每一列 SHALL 有一條連接線，從開它的那一列的圖示下方，連到它自己的圖示旁邊。

- 一列開了好幾個時，直線 SHALL 延續到最後一個，不再往下
- 中間的列又開了其他的，外層的直線 SHALL 穿過它們，接到下一個同一層的
- 超過 4 層的，連接線 SHALL 和第 4 層畫在同一個位置
- 最外層的列 SHALL NOT 有連到上面的線

連接線 SHALL NOT 擋住點擊，螢幕閱讀器 SHALL NOT 念出它。

#### Scenario: 一個 agent 開了兩個 agent

- **WHEN** `acme-web` 的 `t1` 開了 `t2` 與 `t4`，`t2` 開了 `t3`
- **THEN** `t2` 與 `t4` 各有一條線連到 `t1`，`t3` 有一條線連到 `t2`；`t1` 的直線穿過 `t3` 那一列，到 `t4` 為止

#### Scenario: 開它的結束了

- **WHEN** `t2` 結束，它開的 `t3` 移到最外層
- **THEN** `t3` 沒有連接線，`t1` 的直線只連到 `t4`

#### Scenario: 點連接線的位置

- **WHEN** 使用者點 `t3` 那一列裡畫著橫線的地方
- **THEN** 主區換成 `t3`，和點它的名稱相同

<!-- @trace
source: add-herd-terminal-tree
updated: 2026-12-26T00:30:03+08:00
-->

---
### Requirement: 收起一列底下的終端機

底下有其他終端機的列 SHALL 在編號與狀態圓點之間有一個小箭頭，按下後收起或展開它底下的每一層。沒有開其他終端機的列 SHALL NOT 有小箭頭。

- 一開始 SHALL 是展開的；收起的狀態 SHALL 維持到 app 結束，重新打開 app 後 SHALL 全部展開
- 收起來的那一列又開了新的終端機時，SHALL 仍是收起來的
- 展開外層時，裡層自己收起的 SHALL 仍是收起來的
- 按小箭頭 SHALL NOT 換掉主區，也 SHALL NOT 影響終端機的執行
- 收起時鍵盤焦點在被收起來的裡面，SHALL 移到按下的小箭頭；焦點在別的地方 SHALL 留在原地
- 小箭頭因為底下的都結束了而消失時，在它上面的鍵盤焦點 SHALL 移到那一列

螢幕閱讀器 SHALL 念得出小箭頭是收起或展開哪一個終端機開的，以及目前是展開還是收起。

#### Scenario: 收起測試用的終端機

- **WHEN** agent `t218` 開了四個跑測試的終端機，主區是 `t218`，使用者按它的小箭頭
- **THEN** 四列換成一行「收起 4 個」，`t218` 仍是選取的列，四個終端機都繼續執行

#### Scenario: 主區正在看的那一個被收起來

- **WHEN** 主區是 `t218` 開的 `t219`，使用者收起 `t218` 底下的
- **THEN** 主區仍是 `t219`，左欄沒有選取的列，所屬專案的字母方塊仍填滿主色

#### Scenario: 收起外層再展開

- **WHEN** `t1` 開了 `t218`，使用者先收起 `t218` 底下的，再收起 `t1` 底下的，然後展開 `t1`
- **THEN** 看得到 `t218`，它底下的仍是收起來的

#### Scenario: 焦點在裡層時收起外層

- **WHEN** `t1` 開了 `t218`，鍵盤焦點在 `t218` 的小箭頭，使用者用滑鼠按 `t1` 的小箭頭
- **THEN** `t218` 被收起來，焦點在 `t1` 的小箭頭

#### Scenario: 焦點在同一列的關閉按鈕

- **WHEN** 鍵盤焦點在 `t218` 的關閉按鈕，使用者用滑鼠按 `t218` 的小箭頭
- **THEN** 它底下的被收起來，焦點仍在 `t218` 的關閉按鈕

#### Scenario: 底下的都結束了

- **WHEN** 鍵盤焦點在 `t218` 的小箭頭，它開的最後一個終端機結束
- **THEN** 小箭頭消失，焦點在 `t218` 那一列，主區沒有改變

#### Scenario: 收起來之後開它的結束了

- **WHEN** `t218` 底下的收起來，`t218` 結束，它開的 `t219` 還在執行
- **THEN** `t219` 在 1 秒內出現在最外層

#### Scenario: 重新打開 app

- **WHEN** 使用者收起 `t218` 底下的，結束 Speclink Herd 再打開
- **THEN** `t218` 底下的是展開的

<!-- @trace
source: add-herd-terminal-tree
updated: 2026-12-26T00:30:03+08:00
-->

---
### Requirement: 收起來時寫出有幾個與誰要處理

收起來時，底下的那些列 SHALL 換成一行，寫出收起幾個，每一層都算在內。裡面有在等使用者或出錯的，SHALL 接著寫出有幾個，並把整行上色。

| 收起來的五個裡 | 那一行 | 顏色 |
| --- | --- | --- |
| 沒有在等的，也沒有出錯的 | 收起 5 個 | 灰 |
| 1 個在等使用者 | 收起 5 個 · 1 個在等你 | 橘 |
| 2 個出錯 | 收起 5 個 · 2 個出錯了 | 紅 |
| 1 個在等使用者，2 個出錯 | 收起 5 個 · 1 個在等你 · 2 個出錯了 | 橘 |

裡面的狀態或數量改變時，那一行 SHALL 在 1 秒內更新。螢幕閱讀器 SHALL 念得出那一行是哪一個終端機開的，以及它是收起來的。

按那一行 SHALL 展開：

- 鍵盤焦點 SHALL 移到開它們的那一列的小箭頭
- 連按兩下 SHALL 只展開；第二下不管落在剛出現的那一列的哪裡，SHALL NOT 換掉主區、收起它底下的或關閉它，也 SHALL NOT 拿走小箭頭的焦點
- 開它們的那一列還在等使用者再按一次「關閉？」時，SHALL 取消，恢復成關閉按鈕

那一行因為底下的都結束了而消失時，在它上面的鍵盤焦點 SHALL 移到開它們的那一列。

#### Scenario: 收起來的 agent 開始等使用者

- **WHEN** `t1` 底下收起了五個，其中的 agent `t218` 從工作中變成在問使用者問題
- **THEN** 那一行在 1 秒內從灰色的「收起 5 個」變成橘色的「收起 5 個 · 1 個在等你」，其他列的位置沒有改變

#### Scenario: 按那一行展開

- **WHEN** 使用者用鍵盤把焦點移到「收起 5 個」，按 Enter
- **THEN** 五列都出現，焦點在 `t1` 的小箭頭，主區沒有改變

#### Scenario: 連按兩下那一行

- **WHEN** 主區是 `t1`，使用者在「收起 5 個」上連按兩下，第二下落在剛出現的第一列
- **THEN** 五列都出現，主區仍是 `t1`，焦點在 `t1` 的小箭頭

#### Scenario: 「關閉？」還在時展開

- **WHEN** 使用者按 `t1` 的關閉按鈕，它變成「關閉？」並寫出會一起結束 5 個，使用者接著按「收起 5 個」
- **THEN** 五列都出現，「關閉？」恢復成關閉按鈕，沒有終端機被關閉，焦點在 `t1` 的小箭頭

<!-- @trace
source: add-herd-terminal-tree
updated: 2026-12-26T00:30:03+08:00
-->

---
### Requirement: 換到收起來的終端機時展開

主區換成收起來的終端機時，左欄 SHALL 展開它上面的每一層，讓它成為看得到的選取列；它這時已經換到別的專案也一樣。其他收起來的 SHALL 維持原樣。

從設定或專案設定回到原本的終端機不算換，收起來的 SHALL 維持原樣。

⌘J 與搜尋 SHALL 仍包含收起來的 agent，順序和展開時相同。

#### Scenario: ⌘J 跳到收起來的

- **WHEN** `t1` 與 `t30` 底下的都收起來，`t1` 開的 `t218` 在等使用者，使用者按 ⌘J
- **THEN** 主區是 `t218`，`t1` 底下的展開，`t218` 是選取的列；`t30` 底下的仍是收起來的

#### Scenario: 從搜尋打開收起來的

- **WHEN** `t1` 開了 `t218`，`t218` 開了 agent `t219`，兩層都收起來，使用者在搜尋選 `t219`
- **THEN** 兩層都展開，`t219` 是選取的列

#### Scenario: 從設定回到收起來的終端機

- **WHEN** 主區是 `t1` 開的 `t218`，`t1` 底下的收起來，使用者打開設定再按返回
- **THEN** 主區仍是 `t218`，`t1` 底下的仍是收起來的，左欄沒有選取的列

#### Scenario: 專案設定有沒儲存的修改

- **WHEN** 專案設定有沒儲存的修改，使用者按 ⌘J 要到收起來的 `t218`，被問到要不要捨棄時選擇不捨棄
- **THEN** 主區仍是專案設定，`t1` 底下的仍是收起來的


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->

---
### Requirement: 第二行用圖示與進度寫出做到哪裡

有在做變更或討論的 agent，左欄的第二行 SHALL 是圖示與進度，不論它的狀態。

| 在做什麼 | 圖示 | 接在圖示後面 | 顏色 |
| --- | --- | --- | --- |
| 討論 | 對話框 | 第幾輪，例如「2 輪」；還沒有回合時沒有 | 桃紫 |
| 正在寫提案，或變更在提案中 | 燈泡 | 任務進度，例如 `0/7` | 主色 |
| 變更在進行中 | 鎚子 | 任務進度，例如 `4/15` | 藍 |
| 變更已就緒 | 勾 | 任務進度，例如 `9/9` | 綠 |

- 變更還沒有任務時，SHALL 只有圖示
- 圖示的形狀與顏色 SHALL 和看板的卡片與欄位相同
- agent 在等使用者或出錯時，圖示與進度 SHALL 換成狀態的顏色
- 螢幕閱讀器 SHALL 念得出每個圖示的意思

標籤同時有變更與討論時 SHALL 以變更為準；算在討論上的 agent（「討論還有刀沒轉出時，寫完提案的 agent 算在討論上」）SHALL 用「討論」那一列。

只標記了討論、寫完提案停下來的 agent 也 SHALL 用「討論」那一列。

#### Scenario: 好幾個 agent 一起實作

- **WHEN** `t18k` 在做進行中的 `bulk-export`，完成 15 項任務中的 4 項；`t19a` 在做進行中的 `add-team-invites`，完成 8 項中的 7 項
- **THEN** `t18k` 的第二行是藍色的鎚子與 `4/15`，`t19a` 的是藍色的鎚子與 `7/8`，都沒有「實作」

#### Scenario: 閒著的 agent

- **WHEN** `t18k` 做完一輪之後閒著，`bulk-export` 完成 15 項任務中的 12 項
- **THEN** 它的圓點是灰色，第二行仍是藍色的鎚子與 `12/15`

#### Scenario: 正在寫提案

- **WHEN** `t19a` 的標籤是 `speclink.discussion=background-exports` 與 `speclink.skill=speclink-propose`，還沒有標記變更
- **THEN** 它的第二行只有燈泡；標記了變更 `add-export-queue`、任務清單也寫好之後，變成燈泡與 `0/7`

#### Scenario: 正在討論

- **WHEN** `t21d` 的標籤是 `speclink.discussion=background-exports` 與 `speclink.skill=speclink-discuss`，討論有 2 個回合
- **THEN** 它的第二行是桃紫色的對話框與「2 輪」

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，討論有 6 個回合
- **THEN** 它的第二行是桃紫色的對話框與「6 輪」，沒有燈泡

#### Scenario: 品質關卡等使用者選

- **WHEN** `t17p` 在做已就緒的 `bulk-export`，9 項任務都完成，審查與驗證都在進行，它在問使用者問題
- **THEN** 它的第二行是印章、盾牌、`9/9` 與「在問你問題」，整行都是橘色


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 審查、驗證與 worktree 有自己的圖示

變更有審查或驗證的狀態時，左欄第二行的鎚子或勾 SHALL 換成審查的印章與驗證的盾牌。只有其中一種狀態時，SHALL 只有那一個。

印章與盾牌的形狀與顏色 SHALL 和看板的卡片相同：檢查中是藍色，通過是紫色，通過之後又有改動是琥珀色。進度的顏色 SHALL 仍是階段的顏色。

變更有 worktree 時，進度的前面 SHALL 多一個藍色的分支圖示。

#### Scenario: 審查通過，驗證還在進行

- **WHEN** `bulk-export` 已就緒，審查通過，驗證還在進行
- **THEN** 做它的 agent 第二行依序是紫色的印章、藍色的盾牌與綠色的 `9/9`，沒有勾

#### Scenario: 在 worktree 裡實作

- **WHEN** `t18k` 在 `bulk-export` 的 worktree 裡實作，完成 15 項任務中的 4 項
- **THEN** 它的第二行依序是鎚子、分支圖示與 `4/15`；滑鼠停在第二行上看得到「實作」

<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 沒有進度可寫時照舊寫文字

下列情況，左欄的第二行 SHALL 寫出正在做的事的文字：

- agent 沒有標記變更也沒有標記討論
- 標記的變更或討論已經封存、刪除，或名稱找不到；正在寫提案、只標記了討論的除外
- 還沒讀完這個專案的看板，或讀不到，例如規格在團隊的伺服器上
- agent 在代測手動任務
- agent 離開了專案的資料夾（「離開專案資料夾的 agent 不算在做專案的工作」）

讀不到看板時 SHALL NOT 在左欄顯示錯誤。

#### Scenario: 統籌別人的 agent

- **WHEN** `t1t2` 沒有標記變更與討論，它回報的訊息是「等 t218 做完再安排下一個」
- **THEN** 它的第二行是「等 t218 做完再安排下一個」，沒有圖示

#### Scenario: 變更封存之後

- **WHEN** `t18k` 把 `bulk-export` 封存了，標籤還是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-archive`
- **THEN** 它的第二行從圖示與進度換成「封存」

#### Scenario: 規格在團隊的伺服器上

- **WHEN** `acme-api` 的規格在團隊的伺服器上，`t1a2` 標記了變更 `rotate-api-keys`，正在「實作」
- **THEN** 它的第二行是「實作」，左欄沒有錯誤訊息

#### Scenario: 在別的專案做同名的變更

- **WHEN** `acme-web` 的 `t17p` 離開了專案的資料夾，在清單以外的 `/work/playground` 實作那裡的 `bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** `t17p` 的第二行是「實作」，沒有寫出 `acme-web` 那一個的進度


<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 左欄的進度跟著檔案更新

任務打勾、討論多了回合，或審查與驗證的狀態改變後，左欄的圖示與進度 SHALL 在 5 秒內更新，不論主區顯示哪個專案。

已經顯示進度之後有一次讀不到，SHALL 保留上一次的內容。

#### Scenario: 主區在別的專案

- **WHEN** 主區是 `acme-api` 的看板，`acme-web` 的 `t18k` 在 worktree 裡完成 `bulk-export` 的第 5 項任務
- **THEN** 5 秒內 `t18k` 的第二行從 `4/15` 變成 `5/15`

#### Scenario: 專案裡只有討論

- **WHEN** `docs-site` 沒有 agent 標記變更，`t1b8` 標記了討論 `rewrite-install-guide`，並記下第 3 個回合
- **THEN** 5 秒內 `t1b8` 的第二行從「2 輪」變成「3 輪」

<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 工作中的圓點轉圈

Speclink Herd 畫出 agent 狀態圓點的地方，工作中 SHALL 是藍色的轉圈圈，其他狀態 SHALL 是圓點。左欄、看板的卡片、路線圖、手動驗收、終端機卡與搜尋 SHALL 都一樣。

系統要求減少動態效果時 SHALL NOT 轉動，仍 SHALL 是圓環，和其他狀態的圓點分得開。

換成轉圈圈時，同一列其他內容的位置 SHALL NOT 改變。

#### Scenario: 開始工作

- **WHEN** 閒著的 `t18k` 收到指令，回報 `working`
- **THEN** 1 秒內它在左欄與看板卡片上的灰色圓點都換成藍色的轉圈圈，編號沒有移動

#### Scenario: 減少動態效果

- **WHEN** 系統設定要求減少動態效果，`t18k` 在工作中，`t19a` 閒著
- **THEN** `t18k` 是不動的藍色圓環，`t19a` 是灰色圓點

<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 一般終端機的圖示依執行的程式

一般終端機的圖示 SHALL 依它目前執行的程式決定，用單色灰。左欄、終端機卡與專案頁 SHALL 相同。

有圖示的程式：Node、npm、pnpm、Bun、Vite、Vitest、TypeScript、Rust、Python、Go、PostgreSQL、Redis、Docker、Git。

- 以 Node 或 Bun 執行的，或經由 npx、npm exec、pnpm exec 執行的，SHALL 看它執行的是什麼；那一個沒有圖示時，才用執行它的那一個
- 沒有圖示的程式、停在 shell，或程式結束之後，SHALL 是原本的終端機圖示
- 程式改變後，圖示 SHALL 在 1 秒內跟著改變
- 螢幕閱讀器 SHALL 念得出是哪一個程式

#### Scenario: 一個 agent 開了好幾個終端機

- **WHEN** `t261` 開了三個終端機，分別在跑 cargo 測試、Vite 與停在 zsh
- **THEN** 三列依序是灰色的 Rust、Vite 與終端機圖示

#### Scenario: 程式結束

- **WHEN** `t26m` 的 cargo 測試跑完，回到 zsh
- **THEN** 1 秒內它的圖示從 Rust 變回終端機

##### Example: 執行的指令與圖示

| 目前執行的指令 | 圖示 | 說明 |
| --- | --- | --- |
| `cargo test -p acme-core` | Rust | |
| `node /work/node_modules/vite/bin/vite.js --port 5173` | Vite | 看 Node 執行的是什麼 |
| `node server.js` | Node | `server` 沒有圖示 |
| `npm exec vitest run` | Vitest | npm 把整句寫成程式的名稱 |
| `npx vite@latest` | Vite | 套件的版本不影響 |
| `node (vitest)` | Vitest | Vitest 把自己的名稱改成這樣 |
| `npm run dev` | npm | 看不出 `dev` 會執行什麼 |
| `/opt/homebrew/bin/python3.13 -m http.server` | Python | 版本號不影響 |
| `postgres -D data` | PostgreSQL | |
| `redis-server *:6379` | Redis | Redis 把整句寫成程式的名稱 |
| `htop` | 終端機 | 沒有圖示的程式 |
| `-zsh` | 終端機 | 停在 shell |

<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 終端機換專案時主區跟著它

選到的終端機換到另一個專案時，主區 SHALL 仍是它的終端機，左欄 SHALL 在新的專案底下選取它，並捲到看得見它的位置。它離開專案的資料夾、但仍屬於原本的專案時，主區與左欄的選取 SHALL 不變。兩種情況下，終端機的畫面與輸入 SHALL NOT 中斷。

它換專案時左欄沒有選取的列，例如設定頁開著，或它的專案還不在清單上，SHALL 等左欄再次選取它時才捲。

#### Scenario: 換到清單上的另一個專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者在裡面切到 `/work/docs-site`，`docs-site` 在清單上，但在左欄看得見的範圍以外
- **THEN** 10 秒內 `t17p` 移到 `docs-site` 底下，仍是選取的列，左欄捲到看得見它；主區仍是 `t17p`

#### Scenario: 離開清單上的專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者在裡面切到清單以外的 `/work/playground`，執行 Claude Code，它詢問要不要信任這個資料夾
- **THEN** 主區仍是 `t17p` 的終端機，使用者可以直接回答；左欄的 `t17p` 仍是選取的列，並顯示它在等使用者

#### Scenario: 之後把那個資料夾加入清單

- **WHEN** `t17p` 在 `/work/playground` 裡，仍列在 `acme-web` 底下，使用者從「加入專案」加入 `playground`
- **THEN** `t17p` 移到 `playground` 底下，仍是選取的列，主區沒有改變

#### Scenario: 換專案時設定頁開著

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者打開設定頁，`t17p` 這時換到 `docs-site`，使用者再離開設定頁
- **THEN** 左欄在 `docs-site` 底下選取 `t17p`，並捲到看得見它

---

<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 只有真的結束才說已經結束

使用者要看的終端機不在左欄時，Speclink Herd SHALL 依下表說明原因。這包括主區正在看的，以及從 flockbell 或通知點進來的。

| 終端機 | 說明 |
| --- | --- |
| 已經結束 | 它已經結束 |
| 還在執行，但不屬於清單上的任何專案 | 它的專案不在清單上，並寫出它現在的資料夾 |

說明 SHALL NOT 開啟或關閉任何終端機，也 SHALL NOT 自動把專案加入清單。

送出工作、把指令放給它或換掉它標記的變更時，如果它換了專案或不再屬於任何專案，原因 SHALL NOT 說它已經結束。

主區顯示上表的說明時，如果和 herdr-core 的連線中斷，SHALL 改為說明連線的狀況；接回來之後再照上表說明。

主區正在看的終端機，因為使用者把它的專案移出清單而不再列出時，主區 SHALL 離開它，不顯示上表的說明；畫面照「移出清單後可以放回來」說明。

#### Scenario: 專案已經移出清單

- **WHEN** `t17p` 屬於 `acme-web`，使用者把 `acme-web` 移出清單，再從 flockbell 點 `t17p`
- **THEN** Speclink Herd 到最前面，說明 `t17p` 的專案不在清單上，並寫出 `/work/acme-web`；沒有說它已經結束，`t17p` 繼續執行

#### Scenario: 正在看的時候移出它的專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者把 `acme-web` 移出清單
- **THEN** 主區離開 `t17p`，畫面說明資料夾與 agent 都沒有動，並有「放回來」；沒有說 `t17p` 已經結束

#### Scenario: 真的結束了

- **WHEN** 使用者從 flockbell 點 `t17p` 之前，它剛好結束
- **THEN** Speclink Herd 到最前面，說明 `t17p` 已經結束

#### Scenario: 說明顯示著的時候 hc 停了

- **WHEN** 主區說明 `t17p` 的專案不在清單上，這時 hc 停止執行
- **THEN** 主區說明 hc 沒在執行，沒有空的終端機；hc 接回來、`t17p` 還在執行時，主區又說明它的專案不在清單上

---

<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 離開專案資料夾的 agent 不算在做專案的工作

agent 屬於某個專案，但目前的工作資料夾不在那個專案裡時，SHALL NOT 算在做那個專案的變更或討論，不論它的標籤。專案的 git worktree 算在專案裡；好幾個專案都包含它的位置時，只算在路徑最長的那一個裡。問不到目前的工作資料夾時，以開啟時的資料夾判斷。

- 左欄的名稱、正在做的事與狀態 SHALL 照舊顯示
- 專案的工作 SHALL NOT 交給它。使用者按下之後、送出之前它才離開時，包括換到清單上的另一個專案，SHALL NOT 送出，並說明它不在這個專案的資料夾裡
- 它回到專案的資料夾後，SHALL 在 10 秒內恢復

看板、右欄、技能跳窗、終端機卡的選單與 flockbell 各自怎麼做，寫在 `herd-board`、`herd-side-detail`、`herd-skill-picker`、`herd-terminal` 與 `herd-start-work`。

#### Scenario: 名稱與狀態照舊

- **WHEN** `acme-web` 的 `t17p` 在 `/work/playground` 裡，標籤是 `speclink.change=try-queue`，正在等使用者允許
- **THEN** 左欄的 `t17p` 仍寫 `try-queue`，圓點是橘色

#### Scenario: 在 worktree 裡

- **WHEN** `t18k` 在 `acme-web` 的 worktree 裡做 `bulk-export`
- **THEN** 它照舊算在做 `bulk-export`

#### Scenario: 按下的瞬間它離開了

- **WHEN** 使用者按「品質關卡」要送給 `t18k` 時，`t18k` 剛好換到 `/work/playground`
- **THEN** `t18k` 沒有收到指令，標籤不變，畫面說明它不在這個專案的資料夾裡

#### Scenario: 按下的瞬間它換到裡層的專案

- **WHEN** 清單上有 `/work/acme-web` 與 `/work/acme-web/tools/cli`，使用者按「品質關卡」要送給 `acme-web` 的 `t18k` 時，`t18k` 剛好換到 `/work/acme-web/tools/cli`
- **THEN** `t18k` 沒有收到指令，標籤不變，畫面說明它不在這個專案的資料夾裡，沒有說它已經結束

<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 討論還有刀沒轉出時，寫完提案的 agent 算在討論上

寫完提案停下來的 agent，在它寫的那場討論還有刀沒轉出時，SHALL 算在做那場討論，不算在做它最後寫的那個變更。

下列條件都成立時 SHALL 這樣算：

- 標籤同時有 `speclink.change` 與 `speclink.discussion`
- 標籤 `speclink.skill` 是 `speclink-propose`
- 狀態是閒著或做完
- 那場討論的結論還有刀沒轉出，和路線圖「尚未轉出的刀」相同

左欄與終端機卡上方的名稱、左欄的第二行、右欄（`herd-side-detail`）、系統通知（`herd-notifications`）、技能跳窗帶入的對象（`herd-skill-picker`）與 flockbell（`herd-start-work`）SHALL 都照這一條，不各自判斷。

它的標籤 SHALL NOT 因此改變。條件不再成立時，SHALL 在 5 秒內換回標籤上的變更。

讀不到專案的規格，或變更的依賴成環、算不出還剩哪些刀時，SHALL 當成沒有刀剩下。

#### Scenario: 前兩刀寫好了

- **WHEN** `export-plan` 規劃三刀，`t20b` 寫完 `add-export-queue` 與 `add-export-page` 之後停下來
- **THEN** 5 秒內左欄的 `t20b` 寫 `export-plan`，第二行是討論的圖示與第幾輪；右欄是 `export-plan`

#### Scenario: 接著寫下一刀

- **WHEN** 使用者按「寫提案」，`t20b` 開始寫第三刀 `add-export-history`
- **THEN** 變更建立之後，`t20b` 的名稱換成 `add-export-history`，第二行是提案的燈泡

#### Scenario: 最後一刀寫好了

- **WHEN** `t20b` 寫完第三刀停下來，`export-plan` 沒有刀剩下
- **THEN** `t20b` 的名稱仍是 `add-export-history`，右欄可以直接按「開工」

#### Scenario: 寫好時的通知

- **WHEN** 使用者在看瀏覽器，`t20b` 寫完前兩刀停下來
- **THEN** 系統通知的標題是 `export-plan`

#### Scenario: 斷線期間寫好的

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 寫完前兩刀停下來，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `export-plan`，沒有先寫成 `add-export-page`

#### Scenario: 斷線期間連最後一刀都寫完了

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 把 `export-plan` 剩下的刀都轉出並停下來，最後寫的是 `add-export-history`，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `add-export-history`，沒有先寫成 `export-plan`

#### Scenario: 剩下的刀在別的地方轉出了

- **WHEN** `t20b` 停在 `export-plan`，另一個 agent 轉出最後一刀
- **THEN** 5 秒內 `t20b` 的名稱換回它最後寫的 `add-export-page`

##### Example: 算在誰身上

`export-plan` 是同一場討論，`t20b` 的標籤是 `speclink.change=add-export-page` 與 `speclink.discussion=export-plan`。

| `speclink.skill` | 狀態 | 沒轉出的刀 | 算在 |
| --- | --- | --- | --- |
| speclink-propose | 做完 | 1 | export-plan |
| speclink-propose | 閒著 | 1 | export-plan |
| speclink-propose | 工作中 | 1 | add-export-page |
| speclink-propose | 在問使用者問題 | 1 | add-export-page |
| speclink-propose | 出錯 | 1 | add-export-page |
| speclink-propose | 做完 | 0 | add-export-page |
| speclink-commit | 做完 | 1 | add-export-page |

<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->