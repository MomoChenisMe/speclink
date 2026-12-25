## ADDED Requirements

### Requirement: 重新打開的 agent 帶回那一句話

重新打開剛關掉的 agent 時，Speclink Herd SHALL 帶回它關掉前的標籤 `speclink-herd.task`。

#### Scenario: 名稱和關掉前相同

- **WHEN** `t21c` 的標籤是 `speclink-herd.task=修登入頁的錯字`，使用者關閉它，再按「重新打開」
- **THEN** 新的終端機在左欄的名稱是「修登入頁的錯字」

#### Scenario: 關掉前沒有寫

- **WHEN** 使用者關閉一個沒有 `speclink-herd.task` 的 agent，再按「重新打開」
- **THEN** 新的終端機也沒有這個標籤，名稱取下一個有值的來源
