## ADDED Requirements

### Requirement: 右欄的標題可以換掉標記

右欄的標題寫著 agent 標記的變更或討論時，按名稱 SHALL 打開換標記的選單。選單的內容、勾選與什麼時候沒有，照 `herd-terminal` 的「從終端機卡換掉標記的變更」。

從看板清單打開的一項不是這個 agent 標記的，標題 SHALL 是一般文字，沒有小箭頭。

名稱放不下時 SHALL 截短，滑鼠停在上面 SHALL 看得到全名。名稱旁的複製按鈕、階段與右邊的按鈕 SHALL 維持原樣。

#### Scenario: 在右欄換標記

- **WHEN** `t18k` 標記的是 `bulk-export`，右欄開著，使用者按右欄的標題，選 `add-team-invites`
- **THEN** 1 秒內左欄的 `t18k` 與右欄的標題都是 `add-team-invites`，`t18k` 繼續工作

#### Scenario: 在右欄選不標記

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者按右欄的標題，選「不標記」
- **THEN** 右欄換回看板清單，終端機卡上方寫出 `t18k` 的名稱

#### Scenario: 標記的變更已經封存

- **WHEN** `t18k` 標記的 `bulk-export` 已經封存，使用者按右欄的標題
- **THEN** 選單列出還沒封存的變更與「不標記」，沒有勾選任何一項，選了之後標記換掉

#### Scenario: 從清單打開的一項

- **WHEN** `t21c` 還沒有標記，使用者從右邊的看板清單打開 `docs-links`
- **THEN** 標題的 `docs-links` 是一般文字，按了沒有反應，旁邊仍可以複製名稱

## MODIFIED Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論

<!-- BEFORE: 換標記的選單在終端機卡上方，右欄開著時也一樣 -->

主區是 agent 時，終端機右邊 SHALL 顯示它標記的變更或討論的詳情。它沒有標記時，SHALL 顯示這個專案的看板清單。算在討論上的 agent（`herd-app`）SHALL 顯示那場討論。

下列情況終端機 SHALL 用整個寬度：

- 一般終端機
- 專案沒有 Speclink
- 專案的規格在團隊的伺服器上
- agent 離開了專案的資料夾（`herd-app`）

標記改變時，右欄 SHALL 在 1 秒內跟著換；標記清掉時 SHALL 換回看板清單。右欄出現、消失或換內容時，終端機的輸入 SHALL NOT 中斷。

#### Scenario: 進入正在實作的 agent

- **WHEN** 使用者點 `t17p`，它標記的是 `bulk-export`
- **THEN** 左邊是 `t17p` 的終端機，右邊是 `bulk-export` 的任務

#### Scenario: 換標記

- **WHEN** 使用者從右欄的標題把 `t18k` 換成 `add-team-invites`
- **THEN** 右欄換成 `add-team-invites`，終端機的內容不變

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，使用者進入 `t20b`
- **THEN** 右欄是 `export-plan` 的結論，不是它最後寫的變更

#### Scenario: 標記的變更不存在

- **WHEN** `t18k` 標記的變更已經封存
- **THEN** 右欄說明它已經封存，並提供收起來的按鈕

#### Scenario: 剛開的 agent

- **WHEN** 使用者在 `acme-web` 按「＋」開了 `t21c`，它還沒有標記
- **THEN** 左邊是 `t21c` 的終端機，右邊是 `acme-web` 的看板清單，使用者不必再按任何按鈕

#### Scenario: 開始做之後

- **WHEN** `t21c` 標記了 `add-export-queue`，之後使用者又清掉標記
- **THEN** 右欄先在 1 秒內換成 `add-export-queue`，清掉後換回看板清單

#### Scenario: 一般終端機

- **WHEN** 使用者在 `acme-web` 開一般終端機
- **THEN** 終端機用整個寬度，標題列沒有打開右欄的按鈕

#### Scenario: 離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的終端機 `t17p`，使用者切到清單以外的 `/work/playground`，再執行 Claude Code
- **THEN** 終端機用整個寬度，沒有出現 `acme-web` 的看板清單，標題列沒有打開右欄的按鈕
