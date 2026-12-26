# context-projection Specification

## Purpose

remote 模式下遠端正式規格在本機唯讀投影的語意：投影佈局與 manifest、staging 產生後的原子切換、完整性驗證、stale 標記與 refresh，以及依流程階段縮小投影內容。本 capability 保證投影必被 gitignore 涵蓋、技能只讀不寫回，投影來源為 Context API，任何被改動或不完整的投影一律 fail closed。

## Requirements

### Requirement: 投影佈局與 manifest

remote 模式的 Context Projection SHALL 位於 workspace 的 speclink 工作目錄下 context 子目錄，含 manifest.json（snapshot ID、policy revision（有值時）、逐文件 digest 與 revision，欄位 camelCase——即 protocol ContextSnapshot 既有欄位；另有 client 自己記下的 `source`）、INDEX.md 與 speclink 鏡像佈局（config、LANGUAGE、canonical specs、change 文件）。server 產生的快照文件路徑 SHALL 以 `speclink/` 開頭。client 指向投影的路徑（例如 instructions 的 contextFiles）SHALL 以快照文件路徑的第一段決定鏡像根目錄，SHALL NOT 寫死資料夾名，因此快照路徑以 `openspec/` 開頭的舊 server 也照常可讀。投影 SHALL 可隨時整目錄刪除並重建；本地 fs 模式 SHALL NOT 建立投影。

`source`（字串，選填）SHALL 分得出快照來自哪一個 Server 的哪一個 scope，只供 client 自己比對，SHALL NOT 送給 Server。沒有 `source` 的 manifest（舊版 client 寫的）SHALL 照常可讀。

#### Scenario: materialize 產出完整佈局

- **WHEN** 以測試 snapshot provider 對含一個 change 與兩個 canonical specs 的 scope 執行 materialize
- **THEN** 投影含 manifest.json（digest 逐文件齊備）、INDEX.md 與對應鏡像文件；刪除整目錄後重新 materialize 得到等價內容

#### Scenario: 新 server 的鏡像根為 speclink

- **WHEN** 遠端模式對 server 執行 `speclink instructions apply --change demo --json`，server 的快照路徑以 `speclink/` 開頭
- **THEN** 投影目錄下有 `speclink/changes/demo/` 的文件，payload 的 `contextFiles` 指向這些檔案

#### Scenario: 舊 server 的投影照常可讀

- **WHEN** 遠端模式的 server 為舊版、快照路徑以 `openspec/` 開頭，執行 `speclink instructions apply --change demo --json`
- **THEN** exit code 為 0，`contextFiles` 指向投影目錄下 `openspec/changes/demo/` 中實際存在的檔案

#### Scenario: manifest 記下快照的來源

- **WHEN** 遠端模式對 server 執行 `speclink instructions apply --change demo --json`
- **THEN** manifest.json 有 `source`；連線換到另一個 Server 之後再執行，`source` 的值不同


<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->

---
### Requirement: staging 產生後原子切換

materialize SHALL 先於 staging 目錄產生完整 snapshot（含 manifest 與全部文件）再原子切換為現行投影；SHALL NOT 逐檔覆寫既有投影。staging 或切換失敗時，既有投影 SHALL 完整保留且錯誤明確。

#### Scenario: 失敗不留半套

- **WHEN** 以故障注入使 staging 產生於中途失敗，隨後檢視現行投影
- **THEN** 現行投影與 materialize 前逐位元一致；錯誤指出失敗階段


<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: 完整性驗證 fail closed

Host SHALL 提供投影驗證：任一文件內容與 manifest digest 不符、或 manifest 缺失時，SHALL 以「投影已被修改或不完整、需要 refresh」的錯誤拒絕，SHALL NOT 把投影的直接修改解讀為遠端寫入。materializer SHALL 盡力設定文件唯讀屬性，完整性判定 SHALL 以 digest 為準。

#### Scenario: 被修改的投影拒絕

- **WHEN** 修改投影內某 spec 文件一個字元後執行投影驗證
- **THEN** 驗證回拒絕並指出 digest 不符的文件；遠端正式規格未被任何寫入觸及


<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: stale 標記與 refresh

Host SHALL 提供將投影標記 stale 的操作：寫入固定名稱的 marker 檔、SHALL NOT 改動任何投影文件內容；讀取端見 marker SHALL 提示 refresh。refresh SHALL 以新 snapshot 全部重新建立投影並清除 marker。

#### Scenario: stale 不偷換文件

- **WHEN** 對現行投影執行 stale 標記
- **THEN** 投影文件逐位元不變且 marker 存在；執行 refresh 後 marker 消失、manifest 的 snapshot ID 更新


<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: 投影必為 gitignore 涵蓋

materialize 寫入前 SHALL 驗證投影目錄被 gitignore 涵蓋；未涵蓋時 SHALL 補寫 gitignore 並輸出警告，SHALL NOT 靜默寫入未被忽略的投影。

#### Scenario: 缺 gitignore 時補寫並警告

- **WHEN** 於 gitignore 不含 speclink 工作目錄的 workspace 執行 materialize
- **THEN** gitignore 被補寫涵蓋投影、stderr 出現警告；git status 不顯示投影文件


<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: 依流程縮小 context

materialize SHALL 接受流程參數並依預設集合挑選文件：discuss（config、LANGUAGE、canonical specs 索引）、propose（discussion、相關 canonical specs、schema 與 template）、apply（proposal、design、tasks、delta specs、base specs）、verify（apply 集合加最新 tasks 與驗證規則）、archive（delta specs、canonical base、tasks、revision）；未給流程參數 SHALL 為完整投影。挑選規則 SHALL 為 materializer 的單一實作。

#### Scenario: apply 流程集合齊備

- **WHEN** 以流程參數 apply 對某 change 執行 materialize
- **THEN** 投影含該 change 的 proposal、design、tasks、delta specs 與對應 base specs；不含無關 change 的文件


<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: remote skill 讀投影且禁止寫回

remote 模式的 instructions SHALL 把 contextFiles 指向投影下的對應路徑（key 與集合邏輯不變）；apply 與 verify 技能 SHALL 指示 Agent 自投影讀取規格、投影為唯讀、任何規格修改必須經 speclink 動詞而 SHALL NOT 直接編輯投影。技能內容變更 SHALL 三處同步（內嵌資產、倉庫技能實例、render golden），golden SHALL 於乾淨樹再生。本地模式的 instructions 輸出 SHALL 逐位元不變。

#### Scenario: remote instructions 指向投影

- **WHEN** 於 remote 模式取得 apply 階段 instructions
- **THEN** contextFiles 的每個值為投影下存在的路徑；本地模式同動詞的輸出與現行逐位元一致

#### Scenario: 技能三處同步

- **WHEN** 比對內嵌技能資產、倉庫技能實例與 render golden 中 apply 與 verify 技能的 remote 段落
- **THEN** 三處內容一致；render golden 測試全綠

<!-- @trace
source: context-materializer
updated: 2026-07-13
code:
  - Cargo.lock
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/assets/skills/verify.md
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/Cargo.toml
  - crates/speclink-host/src/lib.rs
  - crates/speclink-host/src/projection.rs
-->

---
### Requirement: 遠端投影以 Context API 為來源

remote 動詞流程的投影供應者 SHALL 以 Context API 的一致快照為來源，SHALL NOT 以逐 artifact 分次請求拼裝快照；投影內容 SHALL 因此涵蓋正式規格、該 change 的 delta specs、artifacts、config 與 LANGUAGE（既有佈局需求的完整實現）。Context API 失敗時 SHALL 維持既有韌性語意——響亮警告、動詞照常完成、既有投影標記 stale。

manifest 現值的 snapshot id 與 server 現值相同，而且下列條件都成立時，refresh SHALL 免重寫投影；任何一項不成立時，refresh SHALL 取回完整的快照並重寫投影：

- 投影來自同一個 Server 的同一個 scope（manifest 的 `source`）。
- 投影存有這次動詞的 change 的文件。
- manifest 列出的每個檔案都在，內容和 Server 給的相同。
- 投影沒有標記 stale。

#### Scenario: 投影含正式規格與 delta specs

- **WHEN** 對含正式規格與 delta specs 的 remote scope 執行 apply 階段動詞後檢視投影
- **THEN** 投影鏡像含正式規格、該 change 的 delta specs 與 artifacts；manifest 的 snapshot id 為 server 回應的識別；verify 通過

#### Scenario: 未變免重寫

- **WHEN** 連續兩次執行同一 remote 動詞且期間 server 無任何 commit
- **THEN** 第二次不重寫投影（檔案不變動）；期間發生 commit 後再執行則投影更新為新快照

#### Scenario: 換了變更就重寫

- **WHEN** 對變更 a 執行 `speclink instructions apply` 之後，Server 沒有任何寫入，再對變更 b 執行同一個動詞
- **THEN** 投影存有 b 的文件；`contextFiles` 指到的檔案都存在；`preflight` 依 b 的提案判斷

#### Scenario: 換了 Server 就重寫

- **WHEN** 對 Server 甲執行 `speclink instructions apply --change demo` 之後，把 checkout 的連線改成 Server 乙，兩邊的 scope 版本相同、都有變更 demo 而提案不同，再執行同一個動詞
- **THEN** 投影存有乙的提案；`preflight` 依乙的提案判斷

#### Scenario: 投影裡的正式規格被改過就重寫

- **WHEN** 對變更 demo 執行 `speclink instructions apply` 之後，改掉投影裡一份 demo 會改動的正式規格，Server 沒有任何寫入，再執行同一個動詞
- **THEN** 投影裡的那份正式規格和 Server 的相同

#### Scenario: 恢復之後 stale 標記消失

- **WHEN** Context API 失敗使投影被標記 stale，之後恢復，期間 Server 沒有任何寫入，再執行同一個 remote 動詞
- **THEN** 投影沒有 stale 標記，verify 通過

#### Scenario: API 失敗不阻斷動詞

- **WHEN** Context API 回 503 期間執行 remote 動詞
- **THEN** 動詞以既有 exit code 完成；stderr 含投影未刷新警告；既有投影被標記 stale


<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->

---
### Requirement: 連到遠端的 checkout 也有開工前檢查

在連到遠端的 checkout 執行 `speclink instructions apply --change <change> --json`，而變更可以開始實作（`state` 是 `ready`）時，stdout 的物件 SHALL 含 `preflight`，內容 SHALL 等於內容相同的本機專案執行同一個指令的結果。

`preflight` 的欄位（camelCase，都是既有的）：

- `status`（字串）：`critical`、`warnings` 或 `clean`。
- `missingFiles`（物件陣列）：提案列出、而這個 checkout 沒有的檔案。每項有 `path`（字串）與 `referencedIn`（字串）。
- `driftedFiles`（字串陣列）。
- `staleness`（物件，選填）：`daysOld`（整數）與 `isStale`（布林）。Server 沒有回報建立日期時 SHALL 缺席。

其他規定：

- 檔案存不存在 SHALL 以執行指令的 checkout 判斷。checkout 是 worktree 時，看的是 worktree 裡的檔案。
- 提案的內容 SHALL 取自這次執行從 Server 同步下來的規格，SHALL NOT 取自 checkout 裡的規格資料夾。同步失敗時 SHALL 直接向 Server 讀取這份提案，SHALL NOT 用先前同步下來的那一份。Server 回答沒有變更、而同步下來的提案已經不在時，也 SHALL 直接向 Server 讀取。
- 提案列出的路徑是網路位置（以兩個 `/` 或 `\` 開頭，例如 `//host/share/x.md`）時，SHALL 算是缺少的檔案，SHALL NOT 嘗試存取那個位置：任何能編輯變更的人都寫得出這種路徑，而在 Windows 上光是查它在不在就會登入那台主機。哪些字串算「提案列出的路徑」，沿用本機的規則（要含 `/`）；所以整串只用 `\` 的寫法不是提案列出的路徑，不會出現在 `missingFiles`，也不會被存取。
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

#### Scenario: 規格沒有變更而同步下來的提案不見了

- **WHEN** 同步規格的請求得到 304，這個 checkout 沒有同步下來的提案，Server 上的提案列出 checkout 沒有的 `src/gone.rs`，執行同一個指令
- **THEN** exit code 是 0；`preflight.missingFiles` 含 `src/gone.rs`

#### Scenario: 提案列出網路位置

- **WHEN** 提案在 Impact 列出 `//host/share/x.md`，執行同一個指令
- **THEN** `preflight.missingFiles` 含 `//host/share/x.md`，指令沒有存取那個位置

<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->