## ADDED Requirements

### Requirement: 握手宣告支援封存旗標

握手回應的 capabilities SHALL 帶布林欄位 `archiveFlags`，true 表示封存端點會照做 `skipSpecs`、`noValidate`、`markTasksComplete`。

- 欄位缺席時用戶端 SHALL 讀作 false，視為 Server 不支援。
- 不認得這個欄位的舊版用戶端 SHALL 照常完成握手，其他欄位的值不變。

#### Scenario: 宣告的解析

- **WHEN** 用戶端解析 capabilities 含 `"archiveFlags":true` 的握手回應
- **THEN** 得到 Server 支援封存旗標

#### Scenario: 舊 Server 沒有宣告

- **WHEN** 用戶端解析沒有 `archiveFlags` 的握手回應
- **THEN** 握手成功，封存旗標讀作不支援

#### Scenario: 舊用戶端解析新回應

- **WHEN** 以不認得 `archiveFlags` 的型別解析含該欄位的握手回應
- **THEN** 解析成功，其餘欄位的值不變

### Requirement: 文件寫入請求帶新 capability 的確認

`PUT /changes/{name}/artifacts/{artifact}` 的請求 payload SHALL 接受選填的布林欄位 `newCapability`，表示寫入者是否宣告這是新的 capability。

- 欄位缺席時，寫入的行為 SHALL 和之前相同。
- `{artifact}` 不是 `specs/<capability>` 時，這個欄位 SHALL 沒有效果。
- 欄位在場但不是布林時 SHALL 回 400，沒有寫入。
- 回應的形狀 SHALL 不變。
- 不認得這個欄位的舊版 Server SHALL 照常處理寫入。

#### Scenario: 沒有這個欄位的請求不變

- **WHEN** 送出 body 只有 `content` 的 `PUT /changes/demo/artifacts/specs/brand-new`，`If-Match` 是 0
- **THEN** 回應是 200，delta spec 建立成功，和之前相同

#### Scenario: 序列化時省略缺席的欄位

- **WHEN** 用戶端送出沒有宣告的文件寫入
- **THEN** 請求的 body 只有 `content` 一個鍵

#### Scenario: 欄位的型別不對

- **WHEN** 送出 `newCapability` 是字串 `"no"` 的請求
- **THEN** 回應是 400，沒有寫入
