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
- 提案的內容 SHALL 取自這次執行從 Server 同步下來的規格，SHALL NOT 取自 checkout 裡的規格資料夾。同步失敗時 SHALL 直接向 Server 讀取這份提案，SHALL NOT 用先前同步下來的那一份。
- 提案列出的路徑是網路位置（以兩個 `/` 或 `\` 開頭，例如 `//host/share/x.md`）時，SHALL 算是缺少的檔案，SHALL NOT 嘗試存取那個位置：任何能編輯變更的人都寫得出這種路徑，而在 Windows 上光是查它在不在就會登入那台主機。
- `state` 是 `blocked` 或 `all_done` 時，`preflight` SHALL 缺席，和本機相同。
- 讀不到這個變更或它的提案（無法連線、登入失效或沒有讀取權限）時，指令 SHALL 以非零結束並把原因印到 stderr，SHALL NOT 輸出少了 `preflight` 的結果。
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

#### Scenario: 規格同步不下來

- **WHEN** 同步規格的請求得到 503，變更 demo 與它的提案讀得到，提案列出 checkout 沒有的 `src/gone.rs`，執行同一個指令
- **THEN** exit code 是 0；stderr 有投影未刷新的警告；`preflight.missingFiles` 含 `src/gone.rs`

#### Scenario: 提案列出網路位置

- **WHEN** 提案在 Impact 列出 `//host/share/x.md`，執行同一個指令
- **THEN** `preflight.missingFiles` 含 `//host/share/x.md`，指令沒有存取那個位置

## MODIFIED Requirements

### Requirement: 遠端投影以 Context API 為來源

<!-- BEFORE: 只比對 snapshot id 就決定免重寫。那個 id 是整個 scope 的，不分變更，所以先後對兩個變更執行、期間 Server 沒有寫入時，投影停在前一個變更，contextFiles 指到不存在的檔案。 -->

remote 動詞流程的投影供應者 SHALL 以 Context API 的一致快照為來源，SHALL NOT 以逐 artifact 分次請求拼裝快照；投影內容 SHALL 因此涵蓋正式規格、該 change 的 delta specs、artifacts、config 與 LANGUAGE（既有佈局需求的完整實現）。manifest 現值的 snapshot id 與 server 現值相同，而且投影存有這次動詞的 change 的文件、內容都和 Server 給的相同時，refresh SHALL 免重寫投影。投影是別的 change 的、或這個 change 的文件被改過或缺了時，refresh SHALL 取回完整的快照並重寫投影。Context API 失敗時 SHALL 維持既有韌性語意——響亮警告、動詞照常完成、既有投影標記 stale。

#### Scenario: 投影含正式規格與 delta specs

- **WHEN** 對含正式規格與 delta specs 的 remote scope 執行 apply 階段動詞後檢視投影
- **THEN** 投影鏡像含正式規格、該 change 的 delta specs 與 artifacts；manifest 的 snapshot id 為 server 回應的識別；verify 通過

#### Scenario: 未變免重寫

- **WHEN** 連續兩次執行同一 remote 動詞且期間 server 無任何 commit
- **THEN** 第二次不重寫投影（檔案不變動）；期間發生 commit 後再執行則投影更新為新快照

#### Scenario: 換了變更就重寫

- **WHEN** 對變更 a 執行 `speclink instructions apply` 之後，Server 沒有任何寫入，再對變更 b 執行同一個動詞
- **THEN** 投影存有 b 的文件；`contextFiles` 指到的檔案都存在；`preflight` 依 b 的提案判斷

#### Scenario: API 失敗不阻斷動詞

- **WHEN** Context API 回 503 期間執行 remote 動詞
- **THEN** 動詞以既有 exit code 完成；stderr 含投影未刷新警告；既有投影被標記 stale
