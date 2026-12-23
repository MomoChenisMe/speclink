## ADDED Requirements

### Requirement: 線上關卡欄位帶沿用時間

變更清單回應的每個項目與單筆變更回應裡的 `review` 與 `verify` 物件，在 `state` 為 `stamped` 且章記有沿用時間時，SHALL 增列選填的 `carriedAt`（字串，RFC 3339）。

- 章沒有這個記錄時 SHALL 不序列化。
- 不認得它的舊版用戶端 SHALL 照常解析回應；舊版 Server 沒有送時，新版用戶端 SHALL 讀作沒有記錄，SHALL NOT 報錯。
- Server SHALL 從既有的讀取結果回填，SHALL NOT 多發儲存呼叫。
- 蓋章請求的形狀 SHALL 不變；沒有新增任何寫入端點，因此沒有新的 revision 衝突。

#### Scenario: 單筆回應帶沿用時間

- **WHEN** 匯入 Server 的 demo，其審查章記有沿用時間，請求單筆變更回應
- **THEN** `review` 含 `carriedAt`，值與 metadata 相同

#### Scenario: 沒有記錄時不送

- **WHEN** demo 的章沒有沿用時間
- **THEN** 回應沒有 `carriedAt`，其他欄位不變

#### Scenario: 新舊版本互通

- **WHEN** 舊版用戶端收到帶 `carriedAt` 的回應，或新版用戶端收到沒有它的回應
- **THEN** 兩者都解析成功
