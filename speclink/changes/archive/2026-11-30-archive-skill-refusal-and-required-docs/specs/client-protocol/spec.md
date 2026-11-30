## ADDED Requirements

### Requirement: 單筆變更回應的文件項目帶必要標示

單筆變更回應的 `artifacts` 每一項 SHALL 增列選填的 `required`（布林值，camelCase，缺席時不序列化），意義與 verb-contract「status 標示必要的文件」相同。Server SHALL 從引擎算出的文件進度回填它，SHALL NOT 為此多發儲存呼叫。這個欄位 SHALL 是選填：不認得它的舊版用戶端 SHALL 照常解析回應；舊版 Server 的回應沒有它時，新版用戶端 SHALL 把它讀作沒有資料，SHALL NOT 當成 `false`，也 SHALL NOT 報錯。既有欄位的形狀 SHALL 不變。離線、認證失效時的行為 SHALL 與既有的單筆變更讀取相同；這是讀取，沒有 revision 衝突的情況。

#### Scenario: 回應帶必要標示

- **WHEN** 請求 spec-driven 變更 add-demo 的單筆變更回應
- **THEN** artifacts 裡 design 的 required 是 false，proposal、specs、tasks 的 required 是 true

#### Scenario: 舊版用戶端解析新回應

- **WHEN** 不認得 required 的舊版用戶端收到帶有它的回應
- **THEN** 解析成功，既有欄位的值不變

#### Scenario: 新版用戶端解析舊回應

- **WHEN** 新版用戶端收到文件項目沒有 required 的回應
- **THEN** 解析成功，required 讀作沒有資料，不是 false
