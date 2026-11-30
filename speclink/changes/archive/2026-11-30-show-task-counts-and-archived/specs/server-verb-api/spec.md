## ADDED Requirements

### Requirement: 已封存變更的單筆讀取端點

server SHALL 提供 `GET /archived/{name}`，回應 Client Protocol 定義的已封存變更單筆讀取回應。`{name}` SHALL 用與 `speclink artifact cat --change` 相同的已封存名稱解析：等於封存名稱者就是那一筆；否則取封存名稱去掉開頭日期後等於它的變更裡最新的一筆。這條端點 SHALL NOT 回進行中的變更；找不到已封存的變更時 SHALL 回 404 與標準的 not found 錯誤。reader 以上的角色 SHALL 可用；未認證的請求 SHALL 與其他讀取端點相同地被拒絕。宿主的執行前掛鉤 SHALL 在讀取前被問一次，命令名稱是 `show`；掛鉤拒絕時 SHALL 回 409、reason 為 refused、訊息是宿主給的原因。回填 SHALL 來自該範圍的儲存：章、落地記錄與自由欄位由已封存變更的 metadata 判定，工單是否存在由封存的文件鍵判定。既有的 `GET /changes/{name}` 對已封存的名稱 SHALL 照舊回 404。這條端點只讀取，SHALL NOT 寫入，沒有 revision 衝突的情況。

#### Scenario: 以封存名稱讀取

- **WHEN** reader 請求 `GET /archived/2026-11-30-add-demo`
- **THEN** 回應是 200，archivedAs 是 `2026-11-30-add-demo`，帶該變更的 fields 與關卡

#### Scenario: 以原本的名稱讀取最新的一筆

- **WHEN** 範圍有 2026-11-01-add-demo 與 2026-11-30-add-demo，請求 `GET /archived/add-demo`
- **THEN** 回應的 archivedAs 是 `2026-11-30-add-demo`

#### Scenario: 找不到

- **WHEN** 請求 `GET /archived/ghost`
- **THEN** 回應是 404

#### Scenario: 進行中的變更不由這條端點回應

- **WHEN** demo 是進行中的變更、沒有已封存的同名變更，請求 `GET /archived/demo`
- **THEN** 回應是 404

#### Scenario: 掛鉤拒絕

- **WHEN** 宿主的執行前掛鉤對 `show` 回拒絕，請求 `GET /archived/2026-11-30-add-demo`
- **THEN** 回應是 409，reason 是 refused，訊息是掛鉤給的原因

#### Scenario: 單筆變更端點不變

- **WHEN** 請求 `GET /changes/2026-11-30-add-demo`
- **THEN** 回應是 404，與新增這條端點之前相同
