## MODIFIED Requirements

### Requirement: 最下面寫出做完接什麼
<!-- BEFORE: 沒有寫代測手動任務的 agent，會寫出這個變更的下一步 -->

右欄最下面 SHALL 固定一列，寫出誰在做、做完接什麼，並有下一步的按鈕，和卡片上的是同一顆。不能按時 SHALL 停用並寫出原因。看不到變更時（已經封存，或還沒建立）SHALL NOT 有這一列。

「做完接什麼」SHALL 是 agent 手上的技能做完之後，卡片會建議的那一步。手上的技能不做任務時，SHALL 依任務現在的進度決定。正在寫提案時 SHALL 一律寫「開工」。其他時候，封存之後，或討論已經沒有提案要寫時，沒有下一步，SHALL NOT 寫。

左邊的終端機是代測手動任務的 agent（`herd-manual-checks`）時，也 SHALL NOT 寫做完接什麼：測完輪到使用者。做這個變更的另一個 agent 正在忙時也一樣。下一步的按鈕照常，不送給代測的 agent。

#### Scenario: 還在做

- **WHEN** `t17p` 在 worktree 裡實作，還剩 5 項
- **THEN** 那一列寫出「做完接：合併」，按鈕停用，原因是還剩 5 項

#### Scenario: 做完了

- **WHEN** `t17p` 做完最後一項並停下來
- **THEN** 「合併」可以按，按下後 `t17p` 在左邊的終端機開始合併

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
