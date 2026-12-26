## MODIFIED Requirements

### Requirement: 從終端機卡換掉標記的變更
<!-- BEFORE: 有 Speclink 的專案裡，每個 agent 都有這個選單 -->

agent 的終端機卡上方 SHALL 有選單，列出這個專案還沒封存的變更與「不標記」，並勾選目前的。選擇後 SHALL 只改這個 agent 的標籤，SHALL NOT 改變任何檔案，也 SHALL NOT 影響 agent 正在做的事。

離開專案資料夾的 agent（`herd-app`）SHALL NOT 有這個選單。

標記了討論的 agent 換成變更時，SHALL 清掉討論的標籤。

選「不標記」時 SHALL 清掉變更、討論與 `speclink.focus` 的標籤，原本就勾著「不標記」、但還有 `speclink.focus` 時也一樣。工作資料夾在某個變更的 worktree 裡時，那個變更的卡片仍會列出它。

#### Scenario: 標錯了變更

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者從選單選 `add-team-invites`
- **THEN** 左欄與終端機卡的名稱在 1 秒內換成 `add-team-invites`，`t18k` 繼續工作

#### Scenario: 還沒標記

- **WHEN** `t21c` 沒有變更的標籤，使用者打開選單
- **THEN** 勾選的是「不標記」，選一個變更後左欄的名稱換成那個變更

#### Scenario: 不標記

- **WHEN** `t18k` 在專案的主資料夾做 `bulk-export`，使用者從選單選「不標記」
- **THEN** 選單勾選「不標記」，看板上 `bulk-export` 的卡片不再列出 `t18k`，`t18k` 繼續工作

#### Scenario: 專案沒有 Speclink

- **WHEN** agent 屬於沒有 Speclink 的專案
- **THEN** 終端機卡上方沒有這個選單

#### Scenario: 離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的 agent `t17p`，它在清單以外的 `/work/playground` 裡
- **THEN** 終端機卡上方沒有這個選單，名稱、編號與狀態照舊

#### Scenario: 貼不上標籤

- **WHEN** 使用者選了變更，但 herdr-core 回報失敗
- **THEN** 名稱不變，畫面說明原因
