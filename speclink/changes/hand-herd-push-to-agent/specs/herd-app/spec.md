## MODIFIED Requirements

### Requirement: 專案標題列顯示分支與還沒推送的數量

<!-- BEFORE: 一律寫出分支名稱，例如「main ↑2」；數量不能按 -->

專案標題列的右邊 SHALL 顯示主資料夾有幾個提交還沒推送，寫成 `↑` 與數量。主資料夾停在主要分支以外的分支時，前面 SHALL 寫出分支的名稱；停在主要分支時 SHALL NOT 寫。按數量 SHALL 照 `herd-unpushed-commits` 打開清單。

主要分支 SHALL 是遠端的預設分支，以本機記得的為準。每一個遠端都讀不到預設分支時，SHALL 是 `main` 與 `master`。

數量 SHALL 是比下列第一個存在的分支多出來的提交數：

1. 同名的遠端分支，不論在哪一個遠端。有好幾個時，已經在其中任何一個裡的提交 SHALL 算推送過
2. git 設定的上游，而且它是遠端分支

數量 SHALL 以本機記得的遠端分支計算，SHALL NOT 為此連到網路。分支或數量改變後，左欄 SHALL 在 15 秒內更新。數量的滑鼠提示與螢幕閱讀器念的 SHALL 寫出分支與幾個提交還沒推送。

下列情況 SHALL NOT 顯示數量：沒有還沒推送的提交、上面兩個分支都不存在。

下列情況 SHALL NOT 顯示分支，也 SHALL NOT 顯示錯誤：資料夾不是 git 專案、沒有停在任何分支上、讀不到 git 的資料。

#### Scenario: 有兩個提交還沒推送

- **WHEN** `acme-web` 停在 `main`，比本機記得的遠端多兩個提交
- **THEN** `acme-web` 的標題列右邊是 `↑2`，沒有寫 `main`；滑鼠停在上面看得到「main 有 2 個提交還沒推送」，螢幕閱讀器也念得出來

#### Scenario: 停在別的分支

- **WHEN** `acme-web` 停在 `bulk-export`，有兩個提交還沒推送
- **THEN** 標題列的右邊是 `bulk-export ↑2`

#### Scenario: 遠端的預設分支不叫 main

- **WHEN** `acme-api` 的遠端預設分支是 `develop`，主資料夾先停在 `develop`，再換到 `main`
- **THEN** 停在 `develop` 時沒有寫分支名稱，換到 `main` 之後寫出 `main`

#### Scenario: 推送之後

- **WHEN** 使用者在終端機裡把那兩個提交推送出去
- **THEN** 15 秒內 `acme-web` 的標題列只有方塊與名稱，沒有數量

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
- **THEN** 標題列沒有寫分支名稱

#### Scenario: 不是 git 專案

- **WHEN** 清單上的 `docs-site` 不是 git 專案
- **THEN** 它的標題列只有方塊與名稱，沒有錯誤訊息

### Requirement: 專案整列都可以點

<!-- BEFORE: 只有「＋」與小箭頭有自己的動作 -->

左欄的專案標題列 SHALL 整列都可以點，按下後打開這個專案的頁面。還沒推送的數量、「＋」與小箭頭 SHALL 維持自己的動作，按它們 SHALL NOT 打開專案的頁面。

滑鼠移到這一列時 SHALL 有底色。主區正在顯示屬於這個專案的東西時，它的字母方塊 SHALL 填滿主色；主區是這個專案的頁面時，整列 SHALL 另有淡主色底；整頁詳情與專案設定也是這個專案的頁面。主區暫時換成連線說明時，兩種標示 SHALL 維持原樣，接上之後回到同一個畫面。

#### Scenario: 點專案名稱以外的地方

- **WHEN** 使用者點 `acme-web` 那一列名稱與數量之間的空白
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

#### Scenario: 按還沒推送的數量

- **WHEN** 主區是 `acme-web` 的看板，使用者按 `acme-api` 那一列的「↑2」
- **THEN** 打開 `acme-api` 還沒推送的提交清單，主區仍是 `acme-web` 的看板
