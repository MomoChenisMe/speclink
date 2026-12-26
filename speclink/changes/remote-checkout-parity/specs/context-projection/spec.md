## ADDED Requirements

### Requirement: 連到遠端的 checkout 也有開工前檢查

在連到遠端的 checkout 執行 `speclink instructions apply --change <change> --json`，而變更可以開始實作（`state` 是 `ready`）時，stdout 的物件 SHALL 含 `preflight`，內容 SHALL 等於內容相同的本機專案執行同一個指令的結果。

`preflight` 的欄位（camelCase，都是既有的）：

- `status`（字串）：`critical`、`warnings` 或 `clean`。
- `missingFiles`（物件陣列）：提案列出、而這個 checkout 沒有的檔案。每項有 `path`（字串）與 `referencedIn`（字串）。
- `driftedFiles`（字串陣列）。
- `staleness`（物件，選填）：`daysOld`（整數）與 `isStale`（布林）。Server 沒有回報建立日期時 SHALL 缺席。

其他規定：

- 檔案存不存在 SHALL 以執行指令的 checkout 判斷。checkout 是 worktree 時，看的是 worktree 裡的檔案。
- 提案的內容 SHALL 取自這次執行從 Server 同步下來的規格，SHALL NOT 取自 checkout 裡的規格資料夾。
- `state` 是 `blocked` 或 `all_done` 時，`preflight` SHALL 缺席，和本機相同。
- 無法連線、登入失效或沒有讀取權限時，指令 SHALL 以非零結束並把原因印到 stderr，SHALL NOT 輸出少了 `preflight` 的結果。
- 這個動詞的其他欄位、人眼輸出與 exit code SHALL 不變；結果 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

#### Scenario: 提案列出的檔案不見了

- **WHEN** Server 上的變更 demo 的提案在 Impact 列出 `src/gone.rs` 與 `src/here.rs`，連到遠端的 checkout 只有 `src/here.rs`，執行 `speclink instructions apply --change demo --json`
- **THEN** exit code 是 0；`preflight.status` 是 `critical`；`preflight.missingFiles` 只有一項，`path` 是 `src/gone.rs`、`referencedIn` 是 `proposal`

#### Scenario: 變更放了很久

- **WHEN** 變更 demo 是 20 天前建立的，提案列出的檔案都在，執行同一個指令
- **THEN** `preflight.status` 是 `warnings`，`staleness` 是 `{ "daysOld": 20, "isStale": true }`

#### Scenario: 沒有問題

- **WHEN** 變更 demo 是今天建立的，提案列出的檔案都在，執行同一個指令
- **THEN** `preflight.status` 是 `clean`，`missingFiles` 與 `driftedFiles` 是空陣列

#### Scenario: 任務全部完成時沒有檢查

- **WHEN** 變更 demo 的任務全部完成，執行同一個指令
- **THEN** `state` 是 `all_done`，輸出沒有 `preflight` 鍵

#### Scenario: 讀不到變更時不輸出

- **WHEN** 規格已經同步，讀取變更 demo 的請求得到 401
- **THEN** exit code 非零，stdout 是空的，stderr 說明登入失效
