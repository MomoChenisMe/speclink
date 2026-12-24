## ADDED Requirements

### Requirement: 從終端機卡換掉標記的變更

agent 的終端機卡上方 SHALL 有選單，列出這個專案還沒封存的變更與「不標記」，並勾選目前的。選擇後 SHALL 只改這個 agent 的標籤，SHALL NOT 改變任何檔案，也 SHALL NOT 影響 agent 正在做的事。

標記了討論的 agent 換成變更時，SHALL 清掉討論的標籤。

#### Scenario: 標錯了變更

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者從選單選 `add-team-invites`
- **THEN** 左欄與終端機卡的名稱在 1 秒內換成 `add-team-invites`，`t18k` 繼續工作

#### Scenario: 還沒標記

- **WHEN** `t21c` 沒有變更的標籤，使用者打開選單
- **THEN** 勾選的是「不標記」，選一個變更後左欄的名稱換成那個變更

#### Scenario: 專案沒有 Speclink

- **WHEN** agent 屬於沒有 Speclink 的專案
- **THEN** 終端機卡上方沒有這個選單

#### Scenario: 貼不上標籤

- **WHEN** 使用者選了變更，但 herdr-core 回報失敗
- **THEN** 名稱不變，畫面說明原因
