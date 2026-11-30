## ADDED Requirements

### Requirement: 線上關卡欄位帶殘留發現數、蓋章時間與已不在的檔

變更清單回應的每個項目與單筆變更回應裡的 `review` 與 `verify` 物件，在 state 為 `stamped` 時 SHALL 增列兩個選填的欄位（camelCase，缺席時不序列化）：`outstanding`（整數，章記下的殘留必修發現數）與 `stampedAtTime`（字串，RFC 3339 的蓋章時間）。單筆變更的回應在 `stamped` 時 SHALL 另含選填的 `missing`（字串陣列，章記下的、蓋章時已不在的路徑）；清單的項目 SHALL NOT 含 `missing`。章沒有對應的記錄時，Server SHALL 不送該欄位：沒有殘留數的記錄時不送 `outstanding`，蓋章時間只有日期時不送 `stampedAtTime`，沒有記下任何已不在的路徑時不送 `missing`。既有的 `stampedAt` SHALL 維持日期。

這些欄位 SHALL 全部是選填：不認得它們的舊版用戶端 SHALL 照常解析回應；舊版 Server 的回應沒有它們時，新版用戶端 SHALL 把它們讀作沒有記錄，SHALL NOT 報錯。Server SHALL 從該範圍的儲存回填它們，SHALL NOT 為此多發儲存呼叫。蓋章請求的形狀 SHALL 不變：`missing` 仍由蓋章的用戶端宣告，殘留數由 Server 端的引擎計算。回應取得失敗時（離線、認證失效）的行為 SHALL 與既有的變更回應相同；這些欄位只出現在讀取的回應，沒有 revision 衝突的情況。

#### Scenario: 單筆回應帶三個欄位

- **WHEN** demo 的審查章記下殘留數 2、帶時間的蓋章時間與一條已不在的路徑 `src/old.rs`，請求 demo 的單筆變更回應
- **THEN** review 含 `"outstanding":2`、`stampedAtTime` 與 `"missing":["src/old.rs"]`，stampedAt 仍是日期

#### Scenario: 清單項目不帶 missing

- **WHEN** 請求含同一個 demo 的變更清單
- **THEN** demo 的 review 含 outstanding 與 stampedAtTime，沒有 missing 鍵

#### Scenario: 沒有記錄的章不送新欄位

- **WHEN** demo 的審查章是新增這些欄位之前蓋的，metadata 的蓋章時間只有日期，請求單筆變更回應
- **THEN** review 沒有 outstanding、stampedAtTime 與 missing，其他欄位照常

#### Scenario: 舊版用戶端解析新回應

- **WHEN** 不認得這三個欄位的舊版用戶端收到帶有它們的回應
- **THEN** 解析成功，既有欄位的值不變

#### Scenario: 新版用戶端解析舊回應

- **WHEN** 新版用戶端收到沒有這三個欄位的 stamped 關卡
- **THEN** 解析成功，三個欄位讀作沒有記錄
