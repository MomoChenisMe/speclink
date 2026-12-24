## ADDED Requirements

### Requirement: 審查章於合併時沿用

`speclink review carry` 判定沒有任何檔需要複查時，系統 SHALL 在一次寫入中更新審查章，讓它對合併後的內容有效。

更新的欄位：

- `reviewed_scope`：判為 `rechecked` 或 `sameEdit` 的檔改為目前內容的指紋；未結工單 Scope 裡原本不在章內、且仍存在的檔 SHALL 加入。
- `reviewed_missing`：已複查而不在工作目錄的檔 SHALL 從 `reviewed_scope` 移到這裡。
- `reviewed_commit`：改為目前的 HEAD。
- `reviewed_carried_at`：寫入沿用的時間，RFC 3339、帶時區。
- `reviewed_rounds`：有未結的審查工單時，加上該工單的回合數。

不變的欄位：`reviewed_at`、`reviewed_by`、`reviewed_with`、`reviewed_tasks_total`、`reviewed_outstanding`。

- 審查沒有章時，SHALL NOT 寫入任何 `reviewed_*` 欄位，也 SHALL NOT 刪除 `review.md`。
- 有章且有未結的審查工單時，SHALL 先刪除 `review.md` 再寫入章；刪除工單失敗時 SHALL NOT 寫入章。
- 寫入章失敗時，章 SHALL 維持舊的指紋，封存守門因此照舊拒絕。
- 重新蓋章與清除章的每一條既有路徑 SHALL 一併移除 `reviewed_carried_at`。
- 失效判定的規則 SHALL 不變。

#### Scenario: 沿用後章有效

- **WHEN** `app.txt` 判為 `sameEdit`，執行 review carry 成功
- **THEN** `.meta.yaml` 的 `reviewed_scope` 記下 `app.txt` 目前內容的指紋，`reviewed_carried_at` 有值，`reviewed_at` 不變；失效判定為有效

#### Scenario: 複查工單被消耗並累加輪數

- **WHEN** 章的 `reviewed_rounds` 為 2，合併複查的審查工單有 1 個回合且末輪零必修，執行 review carry 成功
- **THEN** `review.md` 已刪除，`reviewed_rounds` 為 3，工單 Scope 裡的檔都在 `reviewed_scope`

#### Scenario: 複查後檔案已刪除

- **WHEN** 解衝突時刪除了章內的 `src/old.rs`，審查工單的 Scope 含這個檔且末輪零必修
- **THEN** `reviewed_scope` 不含 `src/old.rs`，`reviewed_missing` 含它

#### Scenario: 只有另一站有章

- **WHEN** 只有另一站有章，執行 review carry 成功
- **THEN** `.meta.yaml` 沒有任何 `reviewed_*` 欄位

#### Scenario: 沿用之後再改檔仍會失效

- **WHEN** 沿用成功之後又修改 `app.txt`
- **THEN** 失效判定為過期，封存被拒

#### Scenario: 重新蓋章移除沿用記錄

- **WHEN** 帶有 `reviewed_carried_at` 的變更重新跑完審查並執行 `speclink review stamp demo`
- **THEN** `.meta.yaml` 沒有 `reviewed_carried_at`
