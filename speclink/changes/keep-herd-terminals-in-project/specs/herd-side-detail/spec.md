## MODIFIED Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論
<!-- BEFORE: 沒有「離開了專案的資料夾」這一項 -->

主區是 agent 時，終端機右邊 SHALL 顯示它標記的變更或討論的詳情。它沒有標記時，SHALL 顯示這個專案的看板清單。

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

- **WHEN** 使用者從終端機卡把 `t18k` 換成 `add-team-invites`
- **THEN** 右欄換成 `add-team-invites`，終端機的內容不變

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
