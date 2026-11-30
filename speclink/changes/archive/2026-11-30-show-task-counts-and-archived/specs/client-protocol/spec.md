## ADDED Requirements

### Requirement: 已封存變更的單筆讀取回應

Client Protocol SHALL 定義已封存變更的單筆讀取回應（camelCase，選填欄位缺席時不序列化）：`name`（字串，變更原本的名稱）、`archivedAs`（字串，封存名稱）、`archivedAt`（字串，封存時間，規則與 `speclink show` 對已封存變更輸出的 `archivedAt` 相同）、選填的 `archivedBy`（字串），以及與單筆變更回應同名、同義的 metadata 欄位：成對出現的流程名稱與建立時間（`schemaName`、`created`）、`fromDiscussions`、`deltaCapabilities`、選填的 `review` 與 `verify`、`branch`、`landedCommit`、`landedAt`、`landedBy`、`fields`、建立者與認領的欄位、`startedAt`、`readyAt`。回應 SHALL 另含與清單項同名、同義的 `restaleFrom`（空清單時不送）；已封存變更的 metadata 無法解析時 SHALL 送 `"metaUnreadable": true`，並 SHALL NOT 送 `review`、`verify` 與 `readyAt`，metadata 讀得成時 SHALL 不送 `metaUnreadable`：用戶端據此組出與本機相同的 `speclink show` 輸出。回應 SHALL NOT 含文件內容：用戶端 SHALL 從既有的已封存文件端點讀取。

回應裡 `review` 與 `verify` 的 `state` SHALL 是 `stamped` 或 `notPassed`：封存的文件集含該關卡的工單 → `notPassed`（選填的 `rounds`）；否則 metadata 有章 → `stamped` 與章的欄位（含 `scope`）；兩者皆無時 SHALL 不送該物件。`notPassed` 是關卡 `state` 新增的值；既有的規則不變：用戶端 SHALL 把不認得的 state 值讀作未知而不報錯。

這個回應是新增的型別，SHALL NOT 改變既有回應的形狀。請求的名稱找不到已封存的變更時，Server SHALL 以標準的 not found 錯誤回應。離線、認證失效時的行為 SHALL 與既有的讀取相同；這是讀取，沒有 revision 衝突的情況。

#### Scenario: 讀取已封存變更的回應

- **WHEN** 請求已封存變更 2026-11-30-add-demo 的單筆讀取回應
- **THEN** 回應含 `"name":"add-demo"`、`"archivedAs":"2026-11-30-add-demo"`、`archivedAt` 與它的 `fields`，沒有任何文件內容

#### Scenario: 帶著工單封存的關卡

- **WHEN** 該變更帶著未結的驗證工單封存，請求它的單筆讀取回應
- **THEN** verify 的 state 是 `notPassed`，沒有 stampedAt

#### Scenario: metadata 無法解析的已封存變更

- **WHEN** 已封存變更 2026-11-30-add-demo 的 metadata 無法解析，請求它的單筆讀取回應
- **THEN** 回應含 `"metaUnreadable": true`，沒有 `review` 與 `verify`

#### Scenario: 找不到

- **WHEN** 請求一個不存在的已封存變更
- **THEN** 回應是標準的 not found 錯誤

#### Scenario: 舊版用戶端遇到新的 state 值

- **WHEN** 不認得 `notPassed` 的舊版用戶端讀到這個值
- **THEN** 把該關卡讀作未知，不報錯
