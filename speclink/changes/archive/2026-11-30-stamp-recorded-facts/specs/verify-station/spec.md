## MODIFIED Requirements

### Requirement: 驗證蓋章記錄程式碼的 commit

驗證蓋章 SHALL 接受由呼叫端提供的 commit，並在寫入章欄位的同一次寫入裡把它記進 metadata 的 `verified_commit`。CLI 的 `speclink verify stamp` SHALL 只在工單各輪 Scope 聯集的每個路徑在工作目錄的內容都和 checkout 目前的 HEAD 上相同時，以 HEAD 提供它（本機與 remote 模式皆然）：仍在工作目錄的路徑 SHALL 已在 HEAD 裡、而且和 HEAD 沒有未提交的差異；已不在工作目錄的路徑 SHALL 在 HEAD 上也不存在。任一路徑不符（有未提交的修改、是未追蹤或被忽略的檔、已刪除但 HEAD 上還在、帶 assume-unchanged 或 skip-worktree 標記）、讀不到 HEAD，或 git 的檢查本身失敗時，CLI SHALL 不提供，蓋章照常進行，stdout 與 stderr SHALL NOT 多出訊息。帶 assume-unchanged 或 skip-worktree 標記的檔即使內容沒有變也算不符：git 的差異比對看不到這種檔在本機的修改，無從證明內容相同。commit SHALL 是 7 到 64 個十六進位字元，否則蓋章 SHALL 以非零 exit code 拒絕且不寫入。引擎 SHALL NOT 讀取 git，SHALL NOT 檢查 commit 是否存在，SHALL NOT 以它判斷章是否有效：章的凍結判定仍然只看任務錨與內容指紋錨。清除章的每一條既有路徑 SHALL 一併清除 `verified_commit`。沒有提供 commit 時 SHALL NOT 寫入這個鍵。`speclink show <change> --json` SHALL 增列選填的 `verify` 物件（`state`，以及蓋章後的 `stampedAt`、`rounds`、`tasksTotal` 與有值才出現的 `stampedBy`、`stampedWith`、`commit`）；這個關卡沒有工單也沒有章時 SHALL 不輸出 `verify`，沒有任何記錄的變更輸出因此維持既有的位元級輸出；`speclink list --json` 的形狀 SHALL 維持不變。帶 `--detail` 時（`speclink show <change> --json --detail`），已蓋章的 `verify` 物件 SHALL 另含 `scope`：蓋章時記下的每個檔的 `path` 與 `hash`（見 verb-contract「單筆變更的詳細輸出」）；不帶 `--detail` 時 `verify` 物件 SHALL NOT 含 `scope`。蓋章的 stdout 與 exit code SHALL 維持既有的位元級輸出。

這是刻意的行為變更：變更前 CLI 只要讀得到 HEAD 就提供它，不看工作目錄；變更後 `verified_commit` 一出現，就代表那個 commit 上 Scope 聯集的內容等於蓋章時的內容。變更前蓋的章 SHALL NOT 被改寫。

#### Scenario: 蓋章記下 HEAD

- **WHEN** checkout 的 HEAD 是某個 commit，工單 Scope 聯集的每個檔都已提交、工作目錄沒有對它們的修改，對符合蓋章條件的 demo 執行 speclink verify stamp demo
- **THEN** metadata 含 `verified_commit`，值是該 commit；stdout 與新增這條需求前相同

#### Scenario: Scope 的檔有未提交的修改時不記 commit

- **WHEN** 工單 Scope 聯集裡的 `src/a.rs` 在工作目錄有未提交的修改，對符合蓋章條件的 demo 執行 speclink verify stamp demo
- **THEN** exit code 是 0，蓋章成功，metadata 有 `verified_at` 與 `verified_scope`，沒有 `verified_commit`；stdout 與 stderr 和記下 commit 時相同

##### Example: 各種工作目錄狀態下 CLI 提供的 commit

| Scope 聯集的狀態 | 提供的 commit |
| --- | --- |
| 每個檔都已提交，沒有修改 | HEAD |
| `src/a.rs` 有未提交的修改（不論是否已 `git add` 之後再改） | 不提供 |
| `src/new.rs` 是未追蹤的檔 | 不提供 |
| `src/gen.rs` 被 `.gitignore` 忽略、不在 HEAD 裡 | 不提供 |
| `src/old.rs` 已從工作目錄刪除，HEAD 上還在 | 不提供 |
| `src/old.rs` 已刪除，刪除也已提交 | HEAD |
| `src/a.rs` 帶 assume-unchanged 或 skip-worktree 標記（不論內容有沒有變） | 不提供 |
| 不是 git checkout | 不提供 |

#### Scenario: 不是 git checkout 時照常蓋章

- **WHEN** 在不是 git checkout 的資料夾對符合條件的 demo 蓋章
- **THEN** 蓋章成功，metadata 沒有 `verified_commit`

#### Scenario: 清章時一併清除

- **WHEN** 已蓋章並記有 `verified_commit` 的 demo 經既有的路徑失去這個關卡的章
- **THEN** metadata 不再有 `verified_commit`

#### Scenario: commit 不影響凍結判定

- **WHEN** 蓋章後 checkout 前進到新的 commit，但 scope 內的檔案內容與任務數都沒有變
- **THEN** 這個關卡的章仍然判定為有效

#### Scenario: show --json 帶出關卡狀態

- **WHEN** 對已蓋章的 demo 執行 speclink show demo --json
- **THEN** 輸出的 verify 物件含 state `stamped`、stampedAt、rounds、tasksTotal 與 commit

#### Scenario: 沒有工單也沒有章時 show 不輸出

- **WHEN** 對沒有驗證工單也沒有驗證章的變更執行 speclink show --json
- **THEN** 輸出沒有 verify 鍵

#### Scenario: list --json 不變

- **WHEN** 比對蓋章前後 speclink list --json 的輸出形狀
- **THEN** 欄位集合相同

#### Scenario: 帶 --detail 時帶出蓋章時的指紋

- **WHEN** 對已蓋章、章記下 `src/a.rs` 指紋的 demo 分別執行 speclink show demo --json 與 speclink show demo --json --detail
- **THEN** 前者的 verify 物件沒有 scope；後者的 verify 物件含 scope，其中一項的 path 是 `src/a.rs`、hash 是章記下的指紋

## ADDED Requirements

### Requirement: 驗證蓋章記錄殘留的必修發現數與已不在的檔

`speclink verify stamp <change>` 守門通過時，系統 SHALL 在寫入其他章欄位的同一次寫入裡，把 `verified_outstanding` 寫進該變更的 metadata：值是蓋章時工單最後一輪 severity 不是 SUGGESTION 的發現數（十進位的非負整數），數法 SHALL 與蓋章守門相同，行尾帶 `(accepted)` 的必修發現 SHALL 計入。沒有殘留時 SHALL 寫 `0`；帶 `--accept` 而有殘留時 SHALL 寫殘留的數量。

同一次寫入 SHALL 把蓋章時已不在的檔記進清單 `verified_missing`：本機蓋章時，是工單各輪 Scope 聯集裡已不在工作目錄的路徑；指紋由呼叫端提供的蓋章（remote 模式與內嵌宿主）時，是呼叫端宣告的 `missing`。路徑 SHALL 以 `/` 分隔、不重複、依字典順序排列。沒有這種檔時 SHALL NOT 寫入 `verified_missing`。章的凍結判定 SHALL NOT 看 `verified_missing`。

清除章的每一條既有路徑 SHALL 一併清除 `verified_outstanding` 與 `verified_missing`。重新蓋章後 metadata SHALL 各只有一份。守門失敗時 SHALL NOT 寫入這兩個鍵。原有的 `verified_outstanding` 不是非負整數時，metadata 視為無法解析，蓋章 SHALL 以非零 exit code 拒絕且零寫入。蓋章的 stdout、stderr 與 exit code SHALL 維持既有的位元級輸出。這兩個記錄的輸出見 verb-contract「已蓋章關卡的殘留發現數、蓋章時間與已不在的檔」。新增這條需求之前蓋的章沒有這兩個鍵，系統 SHALL NOT 回填。

#### Scenario: 乾淨的章記 0

- **WHEN** demo 的驗證工單最後一輪只有 SUGGESTION 的發現，Scope 聯集的檔都在工作目錄，執行 speclink verify stamp demo
- **THEN** exit code 是 0，metadata 含 `verified_outstanding: 0`，沒有 `verified_missing`

#### Scenario: 帶 --accept 的章記下殘留數

- **WHEN** demo 的驗證工單最後一輪有 1 條 CRITICAL、1 條行尾帶 `(accepted)` 的 WARNING 與 3 條 SUGGESTION，執行 speclink verify stamp demo --accept
- **THEN** exit code 是 0，metadata 含 `verified_outstanding: 2`

#### Scenario: 本機蓋章記下已不在的檔

- **WHEN** demo 的驗證工單各輪 Scope 聯集是 `src/a.rs`、`src/old.rs`，蓋章時 `src/old.rs` 已不在工作目錄，在本機專案執行 speclink verify stamp demo
- **THEN** metadata 的 `verified_scope` 只有 `src/a.rs`，`verified_missing` 是只含 `src/old.rs` 的清單

#### Scenario: 呼叫端宣告的 missing 記進章

- **WHEN** 內嵌宿主對 demo 蓋章，stdin 的 JSON 帶 `src/a.rs` 的指紋與 `"missing": ["src/old.rs"]`，兩者合起來等於工單的 Scope 聯集
- **THEN** 蓋章成功，metadata 的 `verified_missing` 是只含 `src/old.rs` 的清單

#### Scenario: 守門失敗時不寫

- **WHEN** demo 的驗證工單最後一輪有一條未解的 WARNING，執行 speclink verify stamp demo 且未帶 --accept
- **THEN** exit code 非零，metadata 沒有 `verified_outstanding` 與 `verified_missing`，工單仍存在

#### Scenario: 清章與重蓋

- **WHEN** 已蓋章、metadata 有 `verified_outstanding: 2` 與 `verified_missing` 的 demo 經既有的路徑失去這個關卡的章，之後以乾淨的工單重新蓋章，Scope 聯集的檔都在
- **THEN** 清章之後 metadata 沒有這兩個鍵；重新蓋章之後只有一行 `verified_outstanding: 0`，沒有 `verified_missing`
