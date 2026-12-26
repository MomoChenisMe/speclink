## ADDED Requirements

### Requirement: 沿用章的請求與回應

用戶端與 Server SHALL 以下列 camelCase 的 JSON 交換章與判定：

讀取章的回應：`change`（字串）、`stations`（陣列）。每項：

- `station`（字串）：`review` 或 `verify`；
- `scope`（陣列）：每項有 `path`（字串，以 `/` 分隔）與 `hash`（字串，64 個小寫十六進位字元）；
- `ticket`（物件，選填）：`rounds`（整數）與 `paths`（字串陣列）；沒有未結工單時 SHALL 缺席。

沿用章的請求：`headCommit`（字串）、`stations`（陣列）。每項有 `station`、`ticketRounds`（整數，選填）與 `files`（陣列）。`ticketRounds` 是判定時看到的未結工單輪數；那一站沒有未結工單時 SHALL 缺席。每個檔：

- `path`（字串）；
- `status`（字串）：`unchanged`、`rechecked`、`sameEdit` 或 `changed`；
- `hash`（字串，選填）：目前內容的指紋；檔已不在工作目錄時 SHALL 缺席；
- `recorded`（字串，選填）：判定時看到的、章記下的指紋；章沒有記下這個檔時 SHALL 缺席。

沿用章的回應：`change`（字串）與 `state`（字串，`unchanged`、`carried` 或 `needsRecheck`）。

選填的欄位沒有值時 SHALL NOT 序列化。用戶端 SHALL 忽略回應裡不認得的欄位。

#### Scenario: 讀取章的回應可以解析

- **WHEN** 用戶端解析一站有工單、一站沒有的回應
- **THEN** 有工單的那一站得到輪數與檔案清單，另一站的工單讀作沒有

#### Scenario: 已經刪除的檔

- **WHEN** 用戶端送出一個已不在工作目錄、判為 `rechecked` 的檔
- **THEN** 這一項的 JSON 有 `path`、`status` 與 `recorded`，沒有 `hash` 鍵

#### Scenario: 沒有未結工單的站

- **WHEN** 用戶端送出一站有 1 輪未結工單、一站沒有工單的判定
- **THEN** 有工單的那一站有 `"ticketRounds":1`，另一站沒有 `ticketRounds` 鍵

#### Scenario: 多出來的欄位不影響解析

- **WHEN** Server 的回應多了用戶端不認得的欄位
- **THEN** 解析成功，其餘欄位的值不變

### Requirement: 握手宣告支援沿用章

握手回應的 capabilities SHALL 有布林欄位 `stampCarry`：Server 提供讀取章與沿用章的端點時是 true。這個欄位缺席時，用戶端 SHALL 讀作 false。不認得它的舊版用戶端 SHALL 照常完成握手。

#### Scenario: 宣告的解析

- **WHEN** 用戶端解析 capabilities 含 `"stampCarry":true` 的握手回應
- **THEN** 得到 Server 支援沿用章

#### Scenario: 舊 Server 沒有宣告

- **WHEN** 用戶端解析沒有這個欄位的握手回應
- **THEN** 握手成功，支援沿用章讀作 false

#### Scenario: 舊用戶端解析新回應

- **WHEN** 以不認得 `stampCarry` 的型別解析含該欄位的握手回應
- **THEN** 解析成功，其餘欄位的值不變
