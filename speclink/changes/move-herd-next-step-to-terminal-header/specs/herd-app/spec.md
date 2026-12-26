## MODIFIED Requirements

### Requirement: 討論還有刀沒轉出時，寫完提案的 agent 算在討論上

<!-- BEFORE: 最後一刀寫好時，「開工」在右欄 -->

寫完提案停下來的 agent，在它寫的那場討論還有刀沒轉出時，SHALL 算在做那場討論，不算在做它最後寫的那個變更。

下列條件都成立時 SHALL 這樣算：

- 標籤同時有 `speclink.change` 與 `speclink.discussion`
- 標籤 `speclink.skill` 是 `speclink-propose`
- 狀態是閒著或做完
- 那場討論的結論還有刀沒轉出，和路線圖「尚未轉出的刀」相同

左欄與終端機卡上方的名稱、左欄的第二行、右欄（`herd-side-detail`）、系統通知（`herd-notifications`）、技能跳窗帶入的對象（`herd-skill-picker`）與 flockbell（`herd-start-work`）SHALL 都照這一條，不各自判斷。

它的標籤 SHALL NOT 因此改變。條件不再成立時，SHALL 在 5 秒內換回標籤上的變更。

讀不到專案的規格，或變更的依賴成環、算不出還剩哪些刀時，SHALL 當成沒有刀剩下。

#### Scenario: 前兩刀寫好了

- **WHEN** `export-plan` 規劃三刀，`t20b` 寫完 `add-export-queue` 與 `add-export-page` 之後停下來
- **THEN** 5 秒內左欄的 `t20b` 寫 `export-plan`，第二行是討論的圖示與第幾輪；右欄是 `export-plan`

#### Scenario: 接著寫下一刀

- **WHEN** 使用者按「寫提案」，`t20b` 開始寫第三刀 `add-export-history`
- **THEN** 變更建立之後，`t20b` 的名稱換成 `add-export-history`，第二行是提案的燈泡

#### Scenario: 最後一刀寫好了

- **WHEN** `t20b` 寫完第三刀停下來，`export-plan` 沒有刀剩下
- **THEN** `t20b` 的名稱仍是 `add-export-history`，終端機卡上方可以直接按「開工」

#### Scenario: 寫好時的通知

- **WHEN** 使用者在看瀏覽器，`t20b` 寫完前兩刀停下來
- **THEN** 系統通知的標題是 `export-plan`

#### Scenario: 斷線期間寫好的

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 寫完前兩刀停下來，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `export-plan`，沒有先寫成 `add-export-page`

#### Scenario: 斷線期間連最後一刀都寫完了

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 把 `export-plan` 剩下的刀都轉出並停下來，最後寫的是 `add-export-history`，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `add-export-history`，沒有先寫成 `export-plan`

#### Scenario: 剩下的刀在別的地方轉出了

- **WHEN** `t20b` 停在 `export-plan`，另一個 agent 轉出最後一刀
- **THEN** 5 秒內 `t20b` 的名稱換回它最後寫的 `add-export-page`

##### Example: 算在誰身上

`export-plan` 是同一場討論，`t20b` 的標籤是 `speclink.change=add-export-page` 與 `speclink.discussion=export-plan`。

| `speclink.skill` | 狀態 | 沒轉出的刀 | 算在 |
| --- | --- | --- | --- |
| speclink-propose | 做完 | 1 | export-plan |
| speclink-propose | 閒著 | 1 | export-plan |
| speclink-propose | 工作中 | 1 | add-export-page |
| speclink-propose | 在問使用者問題 | 1 | add-export-page |
| speclink-propose | 出錯 | 1 | add-export-page |
| speclink-propose | 做完 | 0 | add-export-page |
| speclink-commit | 做完 | 1 | add-export-page |
