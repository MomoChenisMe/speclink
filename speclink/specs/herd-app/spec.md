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

終端機 SHALL 依它目前的工作資料夾歸到專案。判定 SHALL 依下列順序：

1. 工作資料夾在 git worktree 裡時，先換成主資料夾裡的相同位置
2. 找出包含這個位置的專案；有好幾個時，取路徑最長的那一個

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
| `/work/acme-web-old` | 不屬於任何專案 | 只是名稱開頭相同 |


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 每一列顯示編號、狀態與正在做的事

左欄的每一列 SHALL 顯示 agent 的圖示、herdr-core 給的編號、狀態，以及正在做的事。狀態 SHALL 同時用文字與顏色表示。終端機的標籤 `herdr.seen` 或 `flockbell.seen` 等於它目前的 `turn` 時，算使用者看過了。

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
| 沒有回報 | 不顯示狀態文字 | 無 |

#### Scenario: agent 等使用者允許

- **WHEN** agent `t17p` 回報 `blocked`，原因是 `permission`
- **THEN** 它的列顯示 `t17p` 與橘色的「在等你允許」

#### Scenario: 在別的 app 看過做完的 agent

- **WHEN** agent `t18k` 回報 `done`、`turn` 是 12，使用者在 Herdr 裡看了它，標籤變成 `herdr.seen=12`
- **THEN** 它的列仍寫「做完了」，顏色從綠色變成灰色

#### Scenario: 一般的終端機

- **WHEN** 某個終端機裡只有 shell，沒有回報過狀態，也沒有設定標題
- **THEN** 它的列用終端機的圖示，顯示編號與目前執行的程式名稱，沒有狀態文字


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 正在做的事優先取 Speclink 的標籤

一列「正在做的事」SHALL 取下列第一個有值的來源：

1. 標籤 `speclink.skill` 搭配 `speclink.change` 或 `speclink.discussion`：寫成「做法 · 名稱」
2. agent 回報的標題
3. agent 回報的訊息
4. 終端機的標題
5. 目前執行的程式名稱

#### Scenario: agent 有 Speclink 的標籤

- **WHEN** agent 的標籤是 `speclink.skill=speclink-apply` 與 `speclink.change=bulk-export`
- **THEN** 它的列寫出「實作 · bulk-export」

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

- **WHEN** agent 沒有任何 `speclink.` 開頭的標籤，它回報的標題是「修正登入頁的錯字」
- **THEN** 它的列寫出「修正登入頁的錯字」


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 列的順序不隨狀態改變

同一個專案底下的列 SHALL 依終端機開啟的先後排列。狀態改變時，列的位置 SHALL NOT 改變。

#### Scenario: 狀態改變時不跳動

- **WHEN** 專案底下依序有 `t11`、`t12`、`t13`，`t13` 從工作中變成在等使用者
- **THEN** 三列的順序仍是 `t11`、`t12`、`t13`，只有 `t13` 那一列變成橘色


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 加入專案

「加入專案」SHALL 提供兩種方式：選一個資料夾，或勾選 app 找到的專案。

app 找到的專案 SHALL 是現在有終端機在裡面、而且還沒加入清單的 git 專案，列出名稱、路徑與執行中的終端機數量。家目錄本身 SHALL NOT 列入。

#### Scenario: 選資料夾

- **WHEN** 使用者選了 `/work/acme-web`
- **THEN** 左欄多一組 `acme-web`，已經在那個資料夾裡的 agent 立刻列在底下

#### Scenario: 勾選找到的專案

- **WHEN** 有三個 agent 在 `/work/acme-api` 裡工作，使用者打開「加入專案」、勾選 `acme-api` 並確認
- **THEN** 左欄多一組 `acme-api`，底下有三列

#### Scenario: 選到 worktree

- **WHEN** 使用者選的資料夾是 `/work/acme-web` 的 git worktree
- **THEN** 加入清單的是主資料夾 `/work/acme-web`

#### Scenario: 選到已經在清單上的專案

- **WHEN** 使用者選的資料夾已經在清單上
- **THEN** 清單不變，畫面告訴使用者這個專案已經加入

#### Scenario: 沒有找到專案

- **WHEN** 沒有終端機在清單以外的 git 專案裡，使用者打開「加入專案」
- **THEN** 對話框只提供選資料夾，並寫出沒有找到其他專案


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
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

使用者點左欄的一列時，主區 SHALL 顯示那個終端機目前畫面的最後 40 行，並在 2 秒內反映新的輸出。讀取輸出時 SHALL NOT 捲動那個終端機。

#### Scenario: 看 agent 在做什麼

- **WHEN** 使用者點左欄上的 `t17p`
- **THEN** 主區上方寫出圖示、`t17p`、正在做的事與工作資料夾，下方是它目前畫面的最後 40 行，內容隨 agent 的輸出更新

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
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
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