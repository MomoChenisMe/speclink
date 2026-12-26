## MODIFIED Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論

<!-- BEFORE: 一律顯示標籤上的變更，沒有變更時才顯示討論 -->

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

- **WHEN** 使用者從終端機卡把 `t18k` 換成 `add-team-invites`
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

### Requirement: 最下面寫出做完接什麼

<!-- BEFORE: 手上的技能是寫提案時，不論停下來沒有都寫「開工」 -->

右欄是左邊的 agent 標記的變更或討論時，最下面 SHALL 固定一列，寫出誰在做、做完接什麼，並有下一步的按鈕，和卡片上的是同一顆。不能按時 SHALL 停用並寫出原因。看不到變更時（已經封存，或還沒建立）SHALL NOT 有這一列。看板清單與從清單打開的一項，照「從看板清單打開一項」。

「做完接什麼」SHALL 是 agent 手上的技能做完之後，卡片會建議的那一步。手上的技能不做任務時，SHALL 依任務現在的進度決定。手上的技能是寫提案時，SHALL 照下表：

| 狀態 | 那場討論 | 做完接 |
| --- | --- | --- |
| 工作中、在等使用者或出錯 | 不論 | 開工 |
| 停下來 | 還有提案要寫，例如還有刀沒轉出 | 寫提案 |
| 停下來 | 沒有提案要寫，或沒有標記討論 | 開工 |

手上是別的技能，而且封存完了或討論已經沒有提案要寫時，沒有下一步，SHALL NOT 寫。

左邊的終端機是代測手動任務的 agent（`herd-manual-checks`）時，也 SHALL NOT 寫做完接什麼：測完輪到使用者。做這個變更的另一個 agent 正在忙時也一樣。下一步的按鈕照常，不送給代測的 agent。

#### Scenario: 還在做

- **WHEN** `t17p` 在 worktree 裡實作，還剩 5 項
- **THEN** 那一列寫出「做完接：合併」，按鈕停用，原因是還剩 5 項

#### Scenario: 做完了

- **WHEN** `t17p` 做完最後一項並停下來
- **THEN** 「合併」可以按，按下後 `t17p` 在左邊的終端機開始合併

#### Scenario: 還有刀沒轉出

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出
- **THEN** 那一列寫出「做完接：寫提案」，「寫提案」可以按，按下後送給 `t20b`

#### Scenario: 刀都轉出了

- **WHEN** `t20b` 只標記了討論 `export-plan`，寫完最後一刀停下來，`export-plan` 沒有刀剩下
- **THEN** 那一列寫出「做完接：開工」，沒有下一步的按鈕

#### Scenario: 還沒做完時更新文件

- **WHEN** `bulk-export` 還剩 5 項，`t17p` 正在更新它的文件
- **THEN** 那一列寫出「做完接：接著做」

#### Scenario: 還有手動任務時跑品質關卡

- **WHEN** `bulk-export` 只剩手動任務，`t17p` 正在跑品質關卡
- **THEN** 那一列寫出「做完接：接著做」，不寫封存

#### Scenario: 還沒開工時連線中斷

- **WHEN** `bulk-export` 的提案寫好、還沒開工，Speclink Herd 和核心的連線中斷
- **THEN** 「開工」還在，但是停用，原因是現在沒有連線

#### Scenario: 代測的 agent 旁邊

- **WHEN** `bulk-export` 的程式任務都完成，左邊是代測它一項手動任務的 `t22d`，做這個變更的 `t17p` 還在做事
- **THEN** 那一列沒有「做完接」，按鈕停用，原因是 `t17p` 還在做事
