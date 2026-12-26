## MODIFIED Requirements

### Requirement: 卡片寫出誰在做

<!-- BEFORE: 標籤寫著這個變更、但寫完提案就停下來的 agent 不列在卡片上 -->

有 agent 在做的變更與討論，卡片 SHALL 多一列，寫出 agent 的圖示、編號、狀態圓點與正在做的那一步。在等使用者的 SHALL 用橘色並寫出在等什麼，出錯的 SHALL 用紅色並寫出狀態文字。其他狀態 SHALL 只有圓點，狀態文字 SHALL 寫在這一列的滑鼠提示與無障礙名稱裡。一張卡片有好幾個 agent 時，SHALL 一個一列，依開啟的先後排列。

agent 屬於哪張卡片 SHALL 先看標籤：`speclink.change` 寫的變更，與 `speclink.discussion` 寫的討論。沒有 `speclink.change` 標籤的 agent，符合下列任何一項時 SHALL 也列在那個變更的卡片上：

- 工作資料夾在這個變更的 worktree 裡
- 標籤 `speclink.focus` 寫著這個變更，也就是它最後一次執行 `speclink` 指令時碰到的變更

有 `speclink.change` 標籤的 agent SHALL NOT 列在別的變更的卡片上，不論它的工作資料夾在哪裡。

算在討論上的 agent（`herd-app`）SHALL 當成沒有 `speclink.change` 與 `speclink.focus` 標籤：列在那場討論的卡片上，工作資料夾在哪個變更的 worktree 裡就也列在那張變更卡上。

標籤寫著這個變更、寫完提案就停下來的 agent SHALL 也列在卡片上，排在其他 agent 後面。它 SHALL NOT 因為標籤算在做這個變更：

- 「開工」與建議的下一步 SHALL 和沒有人在做時相同，按下「開工」照舊開新的 agent
- 在等前面的變更時，SHALL 照舊寫出在等哪些
- 整批開工 SHALL NOT 因為它跳過這個變更

它的工作資料夾在這個變更的 worktree 裡，或沒有變更標籤而 `speclink.focus` 寫著這個變更時，SHALL 算在做。

路線圖的列、手動驗收與整頁詳情列出的 agent SHALL 和卡片相同。

代測手動任務的 agent（`herd-manual-checks`）SHALL NOT 列在卡片上，不論它的標籤與工作資料夾。離開專案資料夾的 agent（`herd-app`）也 SHALL NOT 列在卡片上，不論它的標籤。

#### Scenario: 正在實作

- **WHEN** `t17p` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`，狀態是工作中
- **THEN** `bulk-export` 的卡片有一列，有 agent 的圖示、`t17p`、藍色的轉圈圈與「實作」，沒有寫出「工作中」；滑鼠停在上面看得到「工作中」，螢幕閱讀器也念得出來

#### Scenario: 開始等使用者

- **WHEN** `t17p` 開始問使用者問題
- **THEN** 卡片上那一列在 1 秒內變成橘色，在正在做的那一步後面寫出「在問你問題」

#### Scenario: 寫完提案停下來

- **WHEN** `t21c` 寫完 `add-export-queue` 的提案停下來，標籤是 `speclink.change=add-export-queue` 與 `speclink.skill=speclink-propose`，那場討論沒有刀剩下
- **THEN** 左欄與 `add-export-queue` 的卡片都有 `t21c`，卡片那一列寫「寫提案」；卡片上仍有「開工」，按下後開了一個新的 agent，`t21c` 沒有收到任何文字

#### Scenario: 開工之後兩個都在

- **WHEN** 使用者替 `add-export-queue` 開工，新的 `t22d` 開始實作，寫完提案的 `t21c` 還開著
- **THEN** 卡片先列 `t22d` 與「實作」，再列 `t21c` 與「寫提案」；路線圖那一列的第二行寫 `t22d` 正在做的「實作」

#### Scenario: 寫完提案，還不能開始

- **WHEN** `t21c` 寫完 `add-export-page` 的提案停下來，它要等 `add-export-queue` 封存
- **THEN** 卡片列出 `t21c`，也寫出在等 `add-export-queue`，沒有「開工」

#### Scenario: 只有 worktree 對得上

- **WHEN** `t18k` 沒有變更的標籤，它的工作資料夾在 `add-team-invites` 的 worktree 裡
- **THEN** `add-team-invites` 的卡片列出 `t18k`

#### Scenario: 只碰過這個變更

- **WHEN** `t21c` 沒有變更的標籤，最後一次執行的 `speclink` 指令碰到 `bulk-export`
- **THEN** `bulk-export` 的卡片列出 `t21c`

#### Scenario: 在別的變更的 worktree 裡寫完一部分的提案

- **WHEN** `t20b` 在 `bulk-export` 的 worktree 裡寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，它最後寫的是 `add-export-page`
- **THEN** `export-plan` 與 `bulk-export` 的卡片都列出 `t20b`，`add-export-page` 的卡片沒有

#### Scenario: 在 worktree 裡代測

- **WHEN** `t22d` 在 `bulk-export` 的 worktree 裡代測一項手動任務，還自己貼上 `speclink.change=bulk-export`
- **THEN** `bulk-export` 的卡片沒有 `t22d`，下一步也不送給它

#### Scenario: 離開了專案的資料夾

- **WHEN** `acme-web` 的 `t17p` 在清單以外的 `/work/playground` 裡，標籤是 `speclink.change=bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** `acme-web` 的 `bulk-export` 卡片沒有 `t17p`，下一步也不送給它
