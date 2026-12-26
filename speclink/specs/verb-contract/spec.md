# verb-contract Specification

## Purpose

動詞在 remote 通道上的對外契約：涵蓋面與 payload 形狀、樂觀並行控制與 409 語意、API 版本協商與錯誤翻譯紅線、change 的 repo 歸屬規則，以及 store 文件讀取與任務取消勾選等動詞。本 capability 保證同一動詞在本機與 remote 兩模式下人眼輸出同形、--json 輸出形狀凍結，且兩模式之間的行為分岔只在單一處宣告，不散落到各動詞實作。

## Requirements

### Requirement: 動詞契約的涵蓋面與 payload 形狀

動詞契約 SHALL 涵蓋 RD 本地全流程：changes 列舉／讀取／建立／認領／歸檔／捨棄（discard，含 force 語意）／開工標記（in-progress add）、artifacts 讀取／寫入、tasks 勾選／取消勾選／搬移（1-based ordinal 定址與 before 側別）、validate 與 analyze 衍生查詢、instructions 計算、discussions 全動詞（列舉、建立含 slug 覆寫、context、add-round、conclude、archive、promote、discard 含 force 語意、link、seal）、政策讀取（workflow-config 有效值）、詞彙讀取（LANGUAGE 內容）、正式規格讀取、evidence 讀取（evidence show）、溯源（trace）、執行計畫（plan，含 --strict-overlap）、身分查驗。remote 模式下對應 CLI 指令的 stdout 輸出（人眼與 --json）形狀 SHALL 與 fs 模式一致（欄位 camelCase 同名）；validate 的聚合語意（無參數／--all／--changes）SHALL 由 client 以逐 change 端點呼叫組合，聚合輸出形狀與 fs 模式一致；show SHALL 由 client 以讀取端點組合出與 fs 模式同形輸出，SHALL NOT 於 remote 模式讀取本機 store。本質本機動詞（demo）於 remote 模式 SHALL 明確拒絕（非零 exit code、stderr 說明僅限本機模式），SHALL NOT 靜默作用於本機 store，SHALL NOT 發出任何 server 請求。trace 於 remote 模式 SHALL 由 server 以同一份引擎實作組裝溯源鏈，CLI 的 stdout（人眼與 --json）SHALL 與 fs 模式對同一內容一致，SHALL NOT 讀取本機 store。契約的端點、payload 與錯誤形狀 SHALL 以 docs/verb-contract.md 為正典參考文件。

list --json 的 change 條目得含本機觀察面的可空欄位 worktree（物件：path 字串與 branch 字串）——該欄位僅於 fs 模式的主 checkout、worktree 政策開啟且映射成立時出現，缺席時 SHALL NOT 序列化；remote 模式的 list 條目 SHALL 恆缺席此欄位。形狀一致性 SHALL 以「可空且缺席不序列化」維持：無 worktree 情境下兩模式的 list 輸出逐欄位一致。

list --json 的 change 條目 SHALL 含 `created`（字串，`YYYY-MM-DD` 的建立日期；metadata 沒有或無法解析時缺席；metadata 記的值不是日期時照原樣輸出，與 speclink show 相同，SHALL NOT 改寫或捨棄）與 `modifiedAt`（字串，RFC 3339 的 UTC 時間，該 change 底下的文件最後一次被修改的時間；儲存答不出時缺席，SHALL NOT 以 0 或空字串代替）。兩個欄位在兩種模式 SHALL 同名同型；人眼輸出 SHALL NOT 因這兩個欄位而改變。

#### Scenario: remote 列舉輸出形狀與 fs 一致

- **WHEN** 於 remote 模式執行 speclink list --json，server 回傳兩個 change
- **THEN** stdout 的 JSON 欄位名與 fs 模式的 speclink list --json 完全一致，exit code 為 0

#### Scenario: instructions 由 server 計算

- **WHEN** 於 remote 模式執行 speclink instructions proposal --change 某 change --json
- **THEN** payload 含 context、rules、template、locale 等欄位（值來自 server 端政策），欄位名與 fs 模式一致

#### Scenario: remote validate 輸出形狀與 fs 一致

- **WHEN** 於 remote 模式執行 speclink validate --json（無參數聚合）
- **THEN** stdout 為與 fs 模式同形的逐 change results JSON（欄位名一致），有任一 invalid 時 exit code 非 0

#### Scenario: remote discard 的 guard 語意與本地一致

- **WHEN** 於 remote 模式對已勾選任務的 change 執行 speclink discard（無 --force）
- **THEN** exit code 非 0，stderr 語義化訊息說明已開工需 --force（與 fs 模式同語意），server 上該 change 完整保留

#### Scenario: remote 建立討論帶 slug 覆寫

- **WHEN** 於 remote 模式以中文主題執行 speclink discuss new 並帶 --slug board-search-bar
- **THEN** server 端以 board-search-bar 建立記錄，stdout 與 --json 的 slug 欄位形狀與 fs 模式一致；非法 slug 值時 exit code 非 0、stderr 說明原因、server 端不落檔

#### Scenario: remote show 輸出與 fs 一致

- **WHEN** 同一份 change 內容分別存在於 fs 專案與 remote server，兩模式各執行 speclink show 該 change
- **THEN** 兩者的人眼輸出與 --json 逐欄位一致；remote 模式的結果來自 server 資料，未讀取本機 store

#### Scenario: remote in-progress add 蓋章於 server

- **WHEN** 於 remote 模式對 server 上存在的 change 執行 speclink in-progress add
- **THEN** CLI 靜默結束（無輸出、exit 0），server 端該 change 的 meta 含 started_at 與 started_by（server 認證身分）

#### Scenario: demo 於 remote 明確拒絕

- **WHEN** 於 remote 模式執行 speclink demo
- **THEN** exit code 非 0，stderr 說明 demo 僅限本機模式，本機與 server 均未新增任何 change

#### Scenario: remote list 恆無 worktree 欄位

- **WHEN** 於 remote 模式執行 speclink list --json，而本機恰有合乎慣例的 linked worktree
- **THEN** 所有條目均無 worktree 欄位，欄位名與 fs 模式無 worktree 情境完全一致

#### Scenario: trace 於 remote 走 server

- **WHEN** server 的某個 capability 有兩個已封存的變更動過它，於 remote 模式執行 speclink trace 該 capability，再執行同一指令加 --json
- **THEN** 兩次 exit code 皆為 0；人眼輸出與 --json 和 fs 模式對相同內容的輸出逐位元相同；未讀取本機 store

#### Scenario: remote trace 找不到 capability

- **WHEN** 於 remote 模式執行 speclink trace 一個不存在的 capability
- **THEN** exit code 非 0，stderr 是與 fs 模式相同的找不到訊息與近似建議

#### Scenario: list --json 帶出時間欄位

- **WHEN** 於 fs 模式對一個 2026-11-01 建立的變更執行 speclink list --json
- **THEN** 該條目的 created 為 `2026-11-01`，modifiedAt 是一個 RFC 3339 的 UTC 時間字串；speclink list 的人眼輸出與新增欄位前逐位元相同

#### Scenario: 勾選任務後 modifiedAt 不倒退

- **WHEN** 記下某個變更的 modifiedAt，對它執行 speclink task done，再執行 speclink list --json
- **THEN** 該條目新的 modifiedAt 不早於先前的值

#### Scenario: 儲存答不出最後修改時間

- **WHEN** 於 remote 模式連到一個不回報文件最後修改時間的 server，執行 speclink list --json
- **THEN** 各條目沒有 modifiedAt 欄位，created 照常存在，exit code 為 0


<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 樂觀並行控制與 409 語意
artifact 寫入 SHALL 攜帶讀取時取得的版本（If-Match）；版本過期時 server 回 409 且 body SHALL 含機器可判的 reason 欄位。reason 的值 SHALL 取自 Protocol 的錯誤 reason 註冊表（409 用到 `revision_conflict` 與 `refused`），SHALL NOT 使用註冊表以外的值。CLI 對 409 SHALL 輸出可讀的建議動作訊息，SHALL NOT 顯示裸狀態碼：reason 為 `revision_conflict` 時 SHALL 說明內容在讀取後已被更新、建議重新讀取後再套用修改；reason 為 `refused` 時 SHALL 轉述 server 的訊息（認領衝突時訊息含目前持有人與建議動作）。

#### Scenario: 版本衝突的可讀訊息
- **WHEN** 於 remote 模式寫入 artifact，而該 artifact 已被他人更新（server 回 409、reason 為 revision_conflict）
- **THEN** exit code 非 0，stderr 單行訊息含 `content changed since you read it — re-read it and re-apply your edit`，不顯示裸狀態碼

#### Scenario: 認領被搶佔
- **WHEN** 執行 speclink claim 某 change，而 server 回 409、reason 為 refused（已被他人認領）
- **THEN** exit code 非 0，stderr 訊息含目前持有人資訊與建議動作，例如 `change 'add-auth' is already claimed by Alice <alice@example.com> — coordinate with them, or ask them to release it`


<!-- @trace
source: sync-specs-after-docs-cleanup
updated: 2026-10-08T10:00:10+08:00
-->

---
### Requirement: API 版本協商與錯誤翻譯紅線
每個請求 SHALL 攜帶 API 版本 header；server 不支援該版本時 CLI SHALL 輸出明確的版本不符訊息與升級指引。任何非 2xx 回應 SHALL 翻譯為單行語義化訊息＋建議動作（401 → 執行 speclink auth login；404 → 指出不存在的資源名；連線失敗或 5xx → server 不可用與檢查連接 url 的提示）；CLI SHALL NOT 將裸 HTTP 狀態碼作為錯誤輸出的主體，SHALL NOT 於連線失敗時改用本地資料回應（不做快取 fallback）。

#### Scenario: 未登入的動詞提示登入
- **WHEN** 未登入（無憑證檔且無 SPECLINK_TOKEN）於 remote 模式執行 speclink list
- **THEN** exit code 非 0，stderr 單行訊息提示執行 speclink auth login

#### Scenario: 連線失敗明確失敗
- **WHEN** 連接 url 無法連線時執行 speclink list
- **THEN** exit code 非 0，stderr 訊息指出 server 不可用與檢查連接設定的建議；stdout 無任何資料輸出


<!-- @trace
source: verb-contract-and-remote-client
updated: 2026-07-05
code:
  - .speclink.yaml
  - Cargo.lock
  - Cargo.toml
  - README.md
  - crates/speclink-cli/Cargo.toml
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/doc_verbs.rs
  - crates/speclink-cli/tests/remote_connect.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-core/Cargo.toml
  - crates/speclink-core/assets/skills/archive.md
  - crates/speclink-core/assets/skills/commit.md
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/assets/skills/sync.md
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/src/preflight.rs
  - crates/speclink-core/src/status.rs
  - crates/speclink-core/src/store.rs
  - crates/speclink-core/src/workspace.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-core/tests/golden/remote-claude.marker.md
  - crates/speclink-core/tests/mode_resolution.rs
  - crates/speclink-core/tests/render_golden.rs
  - crates/speclink-core/tests/skill_verbization.rs
  - crates/speclink-fs/src/layout.rs
  - crates/speclink-fs/src/lib.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/auth.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/auth_store.rs
  - crates/speclink-remote/tests/client_errors.rs
  - docs/team-mode.md
  - docs/team-mode.zh-TW.md
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: change 的 repo 歸屬規則
每個 change SHALL 恰歸屬一個 repo（v1 一 change 一 repo）：remote 模式下建立 change 時，歸屬 SHALL 取自請求攜帶的 repo 名（單 repo 專案自動預設）；change 列舉 SHALL 依請求的 repo 過濾；跨 repo 的需求 SHALL 以拆分為多個 change 處理（每個各歸屬一個 repo），契約 SHALL NOT 提供跨 repo 歸屬的 change 形狀。此規則與列舉過濾語意 SHALL 明載於 docs/verb-contract.md。

#### Scenario: 建立的 change 歸屬當前 repo
- **WHEN** 於 repo 欄位為 backend 的專案以 remote 模式執行 speclink new change demo --agent claude
- **THEN** 建立請求攜帶 backend 身分，後續於同 repo 執行 speclink list --json 的輸出含 demo

#### Scenario: 他 repo 的 change 不出現在清單
- **WHEN** 於同專案另一個 repo（frontend）的工作目錄執行 speclink list --json
- **THEN** 歸屬 backend 的 demo 不出現在輸出清單


<!-- @trace
source: verb-contract-and-remote-client
updated: 2026-07-05
code:
  - .speclink.yaml
  - Cargo.lock
  - Cargo.toml
  - README.md
  - crates/speclink-cli/Cargo.toml
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/doc_verbs.rs
  - crates/speclink-cli/tests/remote_connect.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-core/Cargo.toml
  - crates/speclink-core/assets/skills/archive.md
  - crates/speclink-core/assets/skills/commit.md
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/assets/skills/sync.md
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/src/preflight.rs
  - crates/speclink-core/src/status.rs
  - crates/speclink-core/src/store.rs
  - crates/speclink-core/src/workspace.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-core/tests/golden/remote-claude.marker.md
  - crates/speclink-core/tests/mode_resolution.rs
  - crates/speclink-core/tests/render_golden.rs
  - crates/speclink-core/tests/skill_verbization.rs
  - crates/speclink-fs/src/layout.rs
  - crates/speclink-fs/src/lib.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/auth.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/auth_store.rs
  - crates/speclink-remote/tests/client_errors.rs
  - docs/team-mode.md
  - docs/team-mode.zh-TW.md
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: store 文件讀取動詞

CLI SHALL 提供雙模式的文件讀取動詞：speclink artifact cat <artifact> --change <name> 輸出該 artifact 的內容；speclink language show 輸出共用詞彙文件內容（fs 模式讀本地檔、remote 模式經契約端點）；文件不存在時 SHALL 以非 0 exit code 與語義化訊息結束。生成技能資產中的文件閱讀指示 SHALL 使用這些動詞，SHALL NOT 指示直接讀取規格目錄下的檔案路徑。讀取正式規格的指示 SHALL 以 speclink show <capability> --item-type spec 表述（不指定類型時，同名的作用中變更優先），SHALL NOT 指示以 speclink list --specs --json 回傳的 path 欄位開啟檔案——該欄位在 remote 模式是儲存的鍵，不是本機路徑。全部產生的技能中改寫既有 artifact 的指示 SHALL 以「speclink artifact cat 讀出全文、修改後以 speclink new artifact 帶 --stdin --force 整份寫回」表述，SHALL NOT 留下未指名動詞的讀取或改寫步驟。讀取 evidence 的指示 SHALL 以 speclink evidence show 表述；判斷變更有哪些 delta 的指示 SHALL 以 speclink list --json 的 deltaCapabilities 表述；判斷變更閒置多久的指示 SHALL 以 speclink list --json 的 created 與 modifiedAt 表述，SHALL NOT 以 git 歷史判斷。以「規格資料夾不在這個 checkout」產生的技能 SHALL NOT 含規格資料夾的路徑，SHALL NOT 含 `.evidence.json` 或 `.meta.yaml`，SHALL NOT 含對規格檔的 git 步驟。以「規格資料夾在這個 checkout」產生的技能中，含規格資料夾路徑的句子 SHALL 只用於 git 步驟與路徑的顯示，SHALL NOT 是讀取或改寫的指示。直接寫入規格資料夾的技能（baseline 與 manual）不受這兩句限制，豁免 SHALL 明列於守門測試；這兩支技能以「規格資料夾不在這個 checkout」產生時 SHALL 在動手寫入之前先說明不支援並結束（見 baseline-skill 與 manual-skill）。

#### Scenario: artifact cat 於兩模式輸出一致
- **WHEN** 分別於 fs 模式與 remote 模式（server 存有相同內容）執行 speclink artifact cat proposal --change 某 change
- **THEN** 兩模式 stdout 輸出相同的 artifact 內容，exit code 為 0

#### Scenario: 詞彙文件缺失
- **WHEN** 專案無共用詞彙文件時執行 speclink language show
- **THEN** exit code 非 0，stderr 訊息說明詞彙文件不存在（技能據此靜默跳過詞彙載入）

#### Scenario: 技能資產不含直接讀檔指示
- **WHEN** 執行 speclink update 後掃描生成的全部 SKILL.md 內容
- **THEN** 不存在指示直接開啟規格目錄檔案路徑的語句，文件閱讀一律以 speclink 動詞表述

#### Scenario: discuss 以 show 讀正式規格

- **WHEN** 檢視生成的 discuss 技能中讀取候選規格 Purpose 的步驟
- **THEN** 該步驟以 speclink show <capability> --item-type spec 表述；全文不存在把 path 欄位與 spec.md 寫在同一句的指示

#### Scenario: 三支技能的改寫經動詞

- **WHEN** 檢視生成的 propose 與 ingest 技能中修正或更新既有 artifact 的步驟
- **THEN** 每個這樣的步驟都指向「speclink artifact cat 讀出、speclink new artifact 帶 --stdin --force 寫回」的做法；兩支技能的全文不含 config.yaml

#### Scenario: remote 模式下 discuss 讀得到正式規格

- **WHEN** 於 remote 模式（checkout 內沒有規格資料夾）依 discuss 技能的步驟讀取某個 capability 的 Purpose
- **THEN** 執行的是 speclink show <capability> --item-type spec，stdout 含該規格的 Purpose，exit code 為 0

#### Scenario: 同名的作用中變更不會被誤讀成正式規格

- **WHEN** 專案有一個與某 capability 同名的作用中變更，依 discuss 技能的步驟讀那個 capability 的 Purpose
- **THEN** 執行的指令帶 --item-type spec，stdout 是正式規格的內容，不是那個變更的內容

#### Scenario: remote 專案的技能檔不含規格路徑

- **WHEN** 以規格資料夾名稱 openspec、「規格資料夾不在這個 checkout」渲染 baseline 與 manual 以外的全部技能（Claude 與中性 tool-call 兩種目標）
- **THEN** 結果不含 `openspec/`，不含 `.evidence.json`，不含 `.meta.yaml`

#### Scenario: 本機專案的技能檔不以路徑讀寫

- **WHEN** 以「規格資料夾在這個 checkout」渲染同一批技能
- **THEN** 含 `openspec/` 的每一段（到下一個空白行為止的連續幾行；以冒號結尾的引導句和緊接在後的那一段算同一段）都不含 read、open、glob、grep、cat、check for、check whether、compare … against、edit、write、rewrite 這些字，也不含它們加了字首或字尾的寫法（例如 reads、re-read、editing、rewritten、overwrite）

#### Scenario: commit 與 worktree 開工前以動詞讀 evidence

- **WHEN** 檢視產生的 commit 與 apply-with-worktree 技能中取得「這個變更改了哪些檔」的步驟
- **THEN** 該步驟以 speclink evidence show 表述

#### Scenario: 閒置的判斷不用 git 歷史

- **WHEN** 檢視產生的 apply 與 drift 技能中判斷變更閒置多久的步驟
- **THEN** 該步驟以 speclink list --json 的 created 與 modifiedAt 表述，並寫明沒有 modifiedAt 時只看建立時間；apply 在把變更標成進行中之前讀取這兩個欄位，apply-with-worktree 在建立 worktree 之前讀取（這兩個動作都會讓 modifiedAt 變成現在）；全文不含對規格資料夾的 git log

#### Scenario: 守門抓到新加入的路徑讀取

- **WHEN** 在一份未豁免的原稿加入一句以路徑讀取規格檔的指示
- **THEN** 守門測試失敗並指名該技能


<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 任務取消勾選動詞

CLI SHALL 提供 speclink task undone <task-id>（旗標 --change <name> 與 --json，無 stdin），把已勾選的任務翻回未勾選。task-id SHALL 接受兩種值域：純數字（ordinal 定址，行為與輸出與現行逐位元一致）與 tsk_ 前綴的 stable ID（依 task-identity 能力查找）。取消勾選 SHALL 為純狀態翻轉：SHALL NOT 寫入 touched 記錄、SHALL NOT 變更 change 的開工標記、SHALL NOT 補指派 stable ID。省略 --change 時的變更解析規則 SHALL 與 task done 相同。成功時 exit code 為 0；任務已是未勾選、task id 既非數字亦非 tsk_ 前綴、task id 超界或查無此 stable ID、tasks.md 不存在時 SHALL 以非 0 exit code 結束、stderr 輸出語義化訊息（形狀與 task done 的對應錯誤對稱）且無任何檔案效果。remote 模式下本動詞的人眼與 --json 輸出形狀 SHALL 與 fs 模式一致。本動詞為 speclink 自有延伸，SHALL NOT 改變既有指令的輸出基線。

#### Scenario: 取消已勾選的任務

- **WHEN** 對 tasks.md 中第 3 個任務已勾選的 change 執行 speclink task undone 3 --change demo
- **THEN** tasks.md 僅該任務由 [x] 變回 [ ]（縮排與 bullet 風格保留、其餘內容不變），stdout 顯示成功訊息（--no-color 下無 ANSI 序列），exit code 為 0，且 .speclink/ 下無新增 touched 記錄

#### Scenario: 以 stable ID 取消勾選

- **WHEN** 對帶 tsk_ ID 且已勾選的任務執行 speclink task undone 該 ID --change demo
- **THEN** tasks.md 僅該任務由 [x] 變回 [ ]（行尾 ID 註解原文保留），exit code 為 0；--json 形狀與數字值域一致

#### Scenario: --json 輸出形狀與 task done 對稱

- **WHEN** 執行 speclink task undone 3 --change demo --json
- **THEN** stdout 為 compact 單行 JSON，鍵依序為 change、status、task_desc、task_id，status 值為 undone，exit code 為 0

##### Example: 取消第 3 個任務的 payload

- **GIVEN** change demo 的 tasks.md 第 3 個任務為已勾選的「1.3 Third」
- **WHEN** 執行 speclink task undone 3 --change demo --json
- **THEN** stdout 為 {"change":"demo","status":"undone","task_desc":"1.3 Third","task_id":"3"}

#### Scenario: 任務已是未勾選

- **WHEN** 對未勾選的任務執行 speclink task undone
- **THEN** exit code 非 0，stderr 單行訊息說明該任務已是未完成狀態，tasks.md 與 .speclink/ 無任何變更

#### Scenario: tasks.md 不存在

- **WHEN** 對沒有 tasks.md 的 change 執行 speclink task undone 1
- **THEN** exit code 非 0，stderr 訊息指出該 change 的 tasks.md 不存在（與 task done 的同情境訊息一致）

#### Scenario: remote 模式輸出形狀與 fs 一致

- **WHEN** 於 remote 模式（server 回應成功）執行 speclink task undone 3 --change demo --json
- **THEN** stdout 的 JSON 鍵名與鍵序與 fs 模式完全一致，exit code 為 0

#### Scenario: 取消勾選不回滾開工標記

- **WHEN** 對已有開工標記的 change 執行 speclink task undone 取消其唯一已勾選的任務
- **THEN** 該 change 的開工標記維持原值，touched 記錄內容不減少


<!-- @trace
source: spectra-legacy-cleanup
updated: 2026-07-27
code:
  - README.en.md
  - README.md
  - apps/desktop/src/App.tsx
  - apps/desktop/src/components/ProjectTabs.tsx
  - apps/desktop/src/index.css
  - crates/speclink-cli/src/color.rs
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/tests/discuss_promote_snapshot.rs
  - crates/speclink-cli/tests/task_done_stamps.rs
  - crates/speclink-core/assets/skills/archive.md
  - crates/speclink-core/src/analyzer.rs
  - crates/speclink-core/src/archive.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/config.rs
  - crates/speclink-core/src/demo.rs
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/drift.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/src/lib.rs
  - crates/speclink-core/src/listing.rs
  - crates/speclink-core/src/model.rs
  - crates/speclink-core/src/newcmd.rs
  - crates/speclink-core/src/preflight.rs
  - crates/speclink-core/src/schema.rs
  - crates/speclink-core/src/skills.rs
  - crates/speclink-core/src/status.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-core/src/validate.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/src/context.rs
  - docs/platform-architecture.zh-TW.md
  - packages/ui/src/__tests__/delta.test.ts
  - packages/ui/src/__tests__/taskList.test.tsx
  - packages/ui/src/components/ChangeList.tsx
  - packages/ui/src/components/DeltaBadges.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/delta.ts
  - packages/ui/src/index.ts
  - packages/ui/src/theme.css
-->

---
### Requirement: 動詞人眼輸出的兩模式同形

CLI 動詞的人眼輸出（stdout 文本，含 --no-color 模式）在本機與 remote 兩模式 SHALL 逐位元一致，僅下列明文分歧清單除外，清單外的任何輸出差異 SHALL 視為缺陷：

1. new change 的 Path 行——本機印、remote 不印（server 端路徑對本機使用者無意義）
2. list 的 worktree 標示——remote 恆缺席（worktree 是本機主 checkout 的觀察面）
3. status 的 schema 覆寫旗標——remote 以固定訊息明確拒絕（server 的 workflow config 決定 schema）
4. workflow-config 的文件標籤——remote 以 config.yaml 為標籤（server 端無本機路徑可印）
5. discuss promote 的 Path 行與其後的 propose 提示行——本機印、remote 不印（新變更目錄是 store 端的檔案系統位置，同第 1 項的裁定；兩行綁在一起去留）
6. archive 的本機備份行（`Snapshot created for unarchive support.`）——本機印、remote 不印（remote 的封存不留本機備份）

同形範圍涵蓋 list、plan（含 --strict-overlap）、trace、evidence show、discuss 全部子指令、task done 與 task undone、in-progress remove、discard、archive、review 與 verify 的 add-round／stamp／discard／show。模式差異 SHALL 只存在於資料取得與守門拒絕，SHALL NOT 存在於輸出文本的組版。

#### Scenario: list 的 invalid 標記兩模式同形

- **WHEN** 專案含一筆 metadata 損壞的變更，分別於本機與 remote 模式執行 list
- **THEN** 兩模式 stdout 均在該變更行尾渲染 invalid 標記，整段文本逐位元一致，exit code 均為 0

#### Scenario: discuss 動詞成功訊息兩模式同形

- **WHEN** 分別於本機與 remote 模式執行 discuss 子指令（例如 new、add-round、conclude、archive）
- **THEN** 兩模式的成功訊息文本逐位元一致，exit code 一致

#### Scenario: 封存與工單閱讀對新 server 同形

- **WHEN** remote server 為新版，於 remote 模式執行 archive 與 review show
- **THEN** archive 的 stdout 含封存目的地（dated 名稱）、規格計數行、封存討論行，除了分歧清單第 6 項的本機備份行，與本機同文本；review show 的 stdout 印出工單文件原文全文，與本機同文本

#### Scenario: 對舊 server 整體退化

- **WHEN** remote server 為舊版（回應缺新欄位），於 remote 模式執行 archive 與 review show
- **THEN** 兩指令輸出整體退回既有 remote 輸出（簡短封存行、結構化工單摘要），exit code 0，SHALL NOT 出現新舊欄位混合的部分渲染

#### Scenario: plan 的 --strict-overlap 於 remote 同形

- **WHEN** server 與本機 fs 專案含相同的兩個變更（皆含同一 capability 的 delta、動到不同 requirement），分別於兩模式執行 speclink plan --strict-overlap 與加 --json 的同一指令
- **THEN** 兩模式的 stdout 逐位元相同，兩個變更被排進不同的波次；remote 模式未讀取本機 store

#### Scenario: evidence show 兩模式同形

- **WHEN** server 與本機 fs 專案含相同的變更與相同的 evidence 記錄，分別於兩模式執行 speclink evidence show 該變更 --no-color
- **THEN** 兩模式的 stdout 逐位元相同


<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
### Requirement: 動詞 --json 輸出形狀凍結

動詞的 --json 輸出欄位集合與 camelCase 命名 SHALL 維持既有契約不變;工單原文 SHALL NOT 出現在不帶 `--detail` 的任何 --json 輸出；只有 `review show --json --detail` 與 `verify show --json --detail` SHALL 以 `content` 鍵帶出工單原文。manual-task-marker 系列的兩次刻意契約更新:instructions apply 的任務項增列 `manual` 欄位、progress 增列 `codeTotal`/`codeComplete`/`codeRemaining`;隨 `[P]` 語意移除,任務項的 `parallel` 欄位 SHALL 自基線移除——任務項欄位集合為 `id`/`description`/`done`/`manual`。另一次刻意契約更新:list 的 change 條目增列 `created` 與 `modifiedAt` 兩個可缺席的欄位。再一次刻意契約更新：`discuss list --json` 的每一項、`discuss show --json` 的 `info` 與 `discuss search --json` 的每一筆命中增列可缺席的 `promotedTo`，只在該討論有轉出或併入的變更時出現，依字母順序排在 `path` 與 `rounds` 之間。除上述刻意更新外 SHALL NOT 改名或移除既有欄位;更新後的欄位集合即凍結契約的新基線。

#### Scenario: 工單 --json 兩模式同形且無原文欄位

- **WHEN** 分別於本機與 remote 模式執行 review show --json
- **THEN** 兩模式 payload 欄位集合一致——change、rounds、lastRound,rounds 各項含 index、phase、patchHash、scope、findings——且不存在攜帶工單原文的欄位

#### Scenario: instructions apply 兩模式同形且無 parallel 欄位

- **WHEN** 分別於本機與 remote 模式對同一 change 執行 instructions apply --json
- **THEN** 兩模式任務項欄位集合皆為 id/description/done/manual(無 parallel),progress 皆含 total/complete/remaining 與 codeTotal/codeComplete/codeRemaining,欄位集合一致

#### Scenario: list 新增欄位不影響既有欄位

- **WHEN** 比對新增欄位前後 speclink list --json 對同一專案的輸出
- **THEN** 既有欄位的名稱、型別與值不變，差異只有每個 change 條目多出的 created 與 modifiedAt

#### Scenario: 帶 --detail 的工單 --json 才有原文

- **WHEN** 對同一張工單分別執行 review show --json 與 review show --json --detail
- **THEN** 前者沒有 `content` 鍵，輸出與引入 `--detail` 之前逐位元相同；後者多一個 `content` 鍵，其餘鍵與值和前者相同

#### Scenario: 討論的 promotedTo 不影響既有欄位

- **WHEN** 比對新增 `promotedTo` 前後 speclink discuss list --json 對同一個專案的輸出，專案裡有一份已轉出的討論與一份沒有轉出的討論
- **THEN** 沒有轉出的那一項逐位元相同；已轉出的那一項既有鍵的名稱、相對順序與值不變，差異只有多出的 `promotedTo`；對 speclink discuss search --json 的命中項作同樣的比對，結果相同


<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 模式分岔的單點宣告

CLI 頂層動詞 SHALL 逐一歸屬四種模式形狀之一，本機（fs）/remote 的分岔決策 SHALL 集中於 dispatch 的宣告層，SHALL NOT 散佈於各動詞函式內：

- **ModeFree**（init、update、link、unlink、auth、schemas、templates、feedback、schema、config、completion）：執行 SHALL NOT 觸發 store 模式解析，dispatch SHALL NOT 因宣告層而對其引入 .speclink.yaml 的解析失敗——不讀取專案設定的動詞（completion、config）SHALL 不受壞的 .speclink.yaml 影響；部分動詞（如 schemas、templates、update）的 workspace 探索本就讀取 .speclink.yaml 以解析 spec_dir，其於壞檔下的既有失敗行為維持不變；連線管理動詞（link、unlink、auth）的連線解析由動詞自理。
- **Dual**（list、show、validate、analyze、drift、archive、discard、artifact、language、status、instructions、new、workflow-config、task、in-progress、discuss、review、verify、plan、change、trace、evidence）：fs 模式 SHALL 作用於本機 store，remote 模式 SHALL 作用於 remote store，SHALL NOT 於 remote 模式靜默作用於本機 store；宣告 SHALL 同時載明本機臂與 remote 臂，缺任一臂 SHALL 構成建置失敗而非執行期靜默回退；不消費 store 的前置步驟（instructions 的 --skill 分流、workflow-config 的 argv／stdin 正規化）SHALL 先於模式解析執行，維持既有可觀察順序。
- **FsOnly**（demo）：remote 模式 SHALL 以非零 exit code 明確拒絕，拒絕判定 SHALL 僅解析模式而不建立連線——SHALL NOT 發出任何 server 請求，離線環境同樣拒絕。Dual 家族內 SHALL NOT 有只限本機的子指令或旗標。
- **RemoteOnly**（claim）：fs 模式 SHALL 以非零 exit code 明確拒絕並於 stderr 說明需要 remote store。

模式判定 SHALL 惰性執行：僅於宣告形狀需要時解析模式，僅於 remote 臂將執行時建立連線。

#### Scenario: ModeFree 動詞不受壞連線設定影響

- **WHEN** 於 .speclink.yaml 內容無法解析的專案目錄下執行 speclink completion generate zsh 與 speclink config list
- **THEN** 兩者正常輸出且 exit code 為 0，stderr 不含 .speclink.yaml 的解析錯誤

#### Scenario: FsOnly 動詞於 remote 模式零請求拒絕

- **WHEN** 於 remote 模式設定且 server 不可達的環境下執行 speclink demo
- **THEN** exit code 非零，stderr 說明該動詞僅限本機模式，且過程未發出任何 server 請求

#### Scenario: RemoteOnly 動詞於 fs 模式明確拒絕

- **WHEN** 於 fs 模式專案執行 speclink claim 指定 change
- **THEN** exit code 非零，stderr 說明該動詞需要 remote store

#### Scenario: plan 與 change depends 於 remote 模式走 server

- **WHEN** 於 remote 模式執行 speclink plan --json 與 speclink change depends add-b --on add-a
- **THEN** 兩者分別對 server 發出 GET /plan 與 POST /changes/add-b/depends，stdout 形狀與 fs 模式一致，未觸碰本機 store

#### Scenario: change rank 於 remote 模式走 server

- **WHEN** 於 remote 模式執行 speclink change rank c --before a
- **THEN** 對 server 發出 POST /changes/c/rank，stdout 形狀與 fs 模式一致，未觸碰本機 store

#### Scenario: trace 與 evidence show 於 remote 模式走 server

- **WHEN** 於 remote 模式執行 speclink trace 某 capability 與 speclink evidence show 某 change
- **THEN** 兩者分別對 server 發出 GET /trace/{capability} 與 GET /changes/{name}/evidence，stdout 形狀與 fs 模式一致，未觸碰本機 store

#### Scenario: plan --strict-overlap 於 remote 模式走 server

- **WHEN** 於 remote 模式執行 speclink plan --strict-overlap --json
- **THEN** 對 server 發出帶 strictOverlap=true 的 GET /plan，stdout 形狀與 fs 模式一致


<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: artifact cat 讀取已封存變更的文件

speclink artifact cat 的 --change 名稱沒有對應的進行中變更時，SHALL 改讀已封存的變更：名稱等於封存名稱、或等於封存名稱去掉開頭日期後的名稱者，有多筆時取最新的一筆——與 evidence show 動詞同一份解析。artifact 的識別沿用既有詞彙（proposal、design、tasks、specs/<capability>）。同名的進行中變更存在時 SHALL 讀進行中的那一份。兩者皆無、或該變更沒有這份文件時 SHALL 以非 0 exit code 與既有的語義化訊息結束。--change 的名稱不是單一路徑段（含 `/` 或 `\`，或為 `.`、`..`、`archive`）時 SHALL 視為找不到，SHALL NOT 查詢任何儲存。對進行中的變更，輸出 SHALL 維持既有的位元級輸出。remote 模式 SHALL 經既有的 artifact 端點得到相同的結果，SHALL NOT 讀取本機 store。

#### Scenario: 以原本的名稱讀已封存變更的提案

- **WHEN** 變更 demo 已封存為 2026-11-12-demo，執行 speclink artifact cat proposal --change demo
- **THEN** stdout 是該封存變更的提案全文，exit code 為 0

#### Scenario: 以封存名稱讀 delta spec

- **WHEN** 執行 speclink artifact cat specs/auth --change 2026-11-12-demo
- **THEN** stdout 是該封存變更對 auth 的 delta spec 全文

#### Scenario: 進行中的變更優先且輸出不變

- **WHEN** 已封存 2026-11-01-demo，另有進行中的變更 demo，執行 speclink artifact cat proposal --change demo
- **THEN** stdout 是進行中那一份提案，與新增這條需求前的輸出逐位元相同

#### Scenario: 兩邊都沒有

- **WHEN** 進行中與已封存都沒有名為 ghost 的變更，執行 speclink artifact cat proposal --change ghost
- **THEN** exit code 非 0，stderr 是既有的找不到訊息

#### Scenario: 名稱不是單一路徑段

- **WHEN** 執行 speclink artifact cat proposal --change archive/2026-11-12-demo
- **THEN** exit code 非 0，stderr 是找不到該變更的訊息，stdout 為空

#### Scenario: remote 模式讀已封存變更

- **WHEN** 於 remote 模式執行 speclink artifact cat proposal --change demo，demo 在 server 上已封存
- **THEN** stdout 與 fs 模式對相同內容的輸出相同

<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 清單的詳細輸出

`speclink list --json` SHALL 接受旗標 `--detail`。帶上它時，`changes` 的每一項 SHALL 在既有欄位之外增列下列選填的鍵，每個鍵 SHALL 只在該變更有對應的記錄時出現：

- `review`、`verify`：物件。形狀 SHALL 與 `speclink show <change> --json --detail` 的同名鍵相同，但 SHALL NOT 含 `scope`（`state` 是 `inProgress` 或 `stamped`，蓋章後另有蓋章的時間、輪數、任務數等既有欄位）。`state` 是 `inProgress` 時 SHALL 另有 `rounds`（整數）：工單目前的輪數；工單無法解析時 SHALL 不輸出 `rounds`，清單 SHALL NOT 因此失敗。該關卡沒有工單也沒有章時 SHALL 不輸出這個鍵。
- `claimed`：物件，`by`（字串）、有記錄才出現的 `byId`（字串）與 `at`（字串）。形狀 SHALL 與 `show --json` 的 `claimed` 相同。沒有被認領時 SHALL 不輸出。
- `branch`：字串，開工時記下的分支。沒有記錄時 SHALL 不輸出。
- `landed`：物件，只有 `commit`（字串）。沒有落地記錄時 SHALL 不輸出。
- `createdBy`：字串，metadata 記下的建立者。沒有記錄時 SHALL 不輸出。
- `fromDiscussions`：字串陣列，這個變更的來源討論的 slug，順序 SHALL 與 `show --json` 的 `fromDiscussions` 相同。沒有來源討論時 SHALL 不輸出。

鍵名一律 camelCase。`changes` 的既有欄位與項目的順序 SHALL 不受 `--detail` 影響；`specs` 區段在 `--detail` 下多出的鍵由「正式規格清單的詳細輸出」規定，`--detail` SHALL NOT 改變 `specs` 的 `id`、`path` 與項目的順序；metadata 損壞的變更 SHALL 照既有行為列出（帶 `metaError`），且 SHALL NOT 帶上述任何一個鍵。

不帶 `--detail` 的 `speclink list --json` SHALL 維持既有的位元級輸出。`--detail` 與 `--specs` 並用 SHALL 被接受（刻意變更：先前以用法錯誤拒絕）。不帶 `--json` 的 `--detail` SHALL 以用法錯誤拒絕：CLI 以非零 exit code 結束、訊息走 stderr、stdout 沒有輸出；經宿主套件執行時以 `invalid_argv` 拒絕。`--detail` SHALL NOT 改變人眼輸出，因為它不能脫離 `--json` 使用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的變更清單回應組出這些鍵，SHALL NOT 對每個變更另外發一次請求。連到不提供這些欄位的舊版 Server 時，對應的鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--detail` 的 `list` 相同地失敗。本機專案沒有認領，所以 `claimed` 在本機 SHALL 不出現（除非 metadata 本來就帶著認領欄位）。

蓋章之後檔案是否又被改過，SHALL NOT 由清單判斷：`review` 與 `verify` 只反映記錄下來的狀態，與 `show --json` 相同。

`--detail` 與 `--archived` 並用 SHALL 以用法錯誤拒絕（見「已封存變更的清單」）。

#### Scenario: 有記錄的變更帶出四類狀態

- **WHEN** 變更 demo 的審查已蓋章、驗證有未結的工單、由 Alice（識別 u_1）認領、開工時記下分支 `speclink/demo`、落地的 commit 是 `0123456789abcdef0123456789abcdef01234567`，執行 `speclink list --json --detail`
- **THEN** demo 這一項含 `review`（`state` 是 `stamped`）、`verify`（`state` 是 `inProgress`）、`claimed`（`by` 是 `Alice`、`byId` 是 `u_1`、有 `at`）、`branch`（`speclink/demo`）、`landed`（`{ "commit": "0123456789abcdef0123456789abcdef01234567" }`），既有的欄位與不帶 `--detail` 時相同

##### Example: 各種記錄對應的鍵

| 變更的記錄 | 多出的鍵 |
| --- | --- |
| 什麼記錄都沒有 | 沒有任何新鍵；這一項與不帶 `--detail` 時相同 |
| 只有審查章 | `review` |
| 審查工單未結（兩輪）、沒有章 | `review`（`state` 是 `inProgress`、`rounds` 是 2） |
| metadata 記下建立者 `Ann <ann@example.com>` | `createdBy` |
| 由討論 `two` 轉出 | `fromDiscussions`（`["two"]`） |
| 被認領、沒有識別 | `claimed`（只有 `by` 與 `at`） |
| 記下分支、還沒落地 | `branch` |
| 已落地 | `branch`（有記錄時）、`landed` |

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一個專案執行 `speclink list --json`，專案裡有已蓋章、被認領、已落地的變更
- **THEN** 輸出與引入 `--detail` 之前逐位元相同，任何一項都沒有 `review`、`verify`、`claimed`、`branch`、`landed`、`createdBy`、`fromDiscussions`

#### Scenario: --detail 不帶 --json 被拒絕

- **WHEN** 執行 `speclink list --detail`
- **THEN** 指令以非零 exit code 結束，stderr 指出 `--detail` 要和 `--json` 一起用，stdout 沒有清單

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的變更與相同的記錄（不含認領），分別執行 `speclink list --json --detail`、連到該 Server 執行同一個指令、以及經宿主套件執行同一個 argv
- **THEN** 三個結果的 `changes` 深度相等（本機專案才有的 `worktree` 鍵除外）

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台變更清單回應沒有關卡、分支與落地欄位的 Server，執行 `speclink list --json --detail`
- **THEN** 指令成功，每一項都沒有新鍵

#### Scenario: metadata 損壞的變更不帶新鍵

- **WHEN** 專案含一筆 metadata 損壞的變更，執行 `speclink list --json --detail`
- **THEN** 該項照既有行為帶 `metaError`，沒有 `review`、`verify`、`claimed`、`branch`、`landed`、`createdBy`、`fromDiscussions`；指令成功

#### Scenario: 帶出建立的人與來源討論

- **WHEN** 變更 add-two 的 metadata 記下建立者 `Ann <ann@example.com>`，它由討論 two 轉出；變更 solo 沒有建立者記錄也沒有來源討論；執行 `speclink list --json --detail`
- **THEN** add-two 這一項含 `"createdBy": "Ann <ann@example.com>"` 與 `"fromDiscussions": ["two"]`；solo 這一項沒有這兩個鍵

#### Scenario: 進行中的關卡帶輪數

- **WHEN** 變更 demo 的審查工單有兩輪、沒有章，執行 `speclink list --json --detail`
- **THEN** demo 這一項的 `review` 是 `{ "state": "inProgress", "rounds": 2 }`

#### Scenario: 舊版 Server 沒有回報進行中的輪數

- **WHEN** CLI 連到一台關卡物件在 `inProgress` 時沒有 `rounds` 的 Server，demo 的審查工單未結，執行 `speclink list --json --detail`
- **THEN** 指令成功，demo 這一項的 `review` 是 `{ "state": "inProgress" }`


<!-- @trace
source: spec-list-detail-fields
updated: 2026-11-28T15:40:51+08:00
-->

---
### Requirement: 內嵌宿主的人眼輸出不印路徑行

經宿主套件執行動詞而得到的人眼輸出，SHALL NOT 含下列路徑行，因為文件存在宿主的儲存裡，沒有對應的本機路徑：

1. `new change` 的 `Path:` 行。
2. `discuss promote` 的 `Path:` 行與緊接其後的 propose 提示行（兩行一起去留，與 remote 模式的裁定相同）。
3. `discuss new` 的 `Path:` 行。

這三個動詞的其餘輸出行 SHALL 與本機模式逐位元相同。它們的 `--json` 輸出 SHALL 不變，`path` 鍵照舊出現。其他動詞經宿主套件的人眼輸出 SHALL 不受本需求影響。CLI 在本機與 remote 兩模式的輸出、以及 Node SDK 的 createEngine（本機資料夾）的輸出 SHALL 維持既有的位元級輸出；「動詞人眼輸出的兩模式同形」的分歧清單 SHALL 不因本需求而改變。

#### Scenario: 經宿主套件建立變更不印路徑

- **WHEN** 經宿主套件執行 `new change demo`（人眼形式）
- **THEN** 輸出的第一行是 `✓ Created change: demo`，有 `Schema:` 行，沒有以 `Path:` 開頭的行

##### Example: 三個動詞在兩種執行方式的輸出

| 動詞 | 本機 CLI 的輸出行 | 經宿主套件的輸出行 |
| --- | --- | --- |
| `new change demo` | `✓ Created change: demo`、`Path: …`、`Schema: spec-driven` | `✓ Created change: demo`、`Schema: spec-driven` |
| `discuss new "Topic" --slug topic` | `✓ Created discussion: topic`、`Topic: Topic`、`Path: …` | `✓ Created discussion: topic`、`Topic: Topic` |
| `discuss promote topic` | `✓ Promoted discussion 'topic' → change 'topic'`、`Path: …`、propose 提示行 | `✓ Promoted discussion 'topic' → change 'topic'` |

#### Scenario: JSON 的 path 鍵保留

- **WHEN** 經宿主套件執行 `discuss new "Topic" --slug topic --json`
- **THEN** 回傳的物件含 `path` 鍵，與引入本需求之前相同

#### Scenario: 本機資料夾的引擎照常印路徑

- **WHEN** 以 Node SDK 的 createEngine 對一個本機專案資料夾執行 `new change demo`
- **THEN** 輸出含 `Path:` 行，與引入本需求之前逐位元相同


<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
### Requirement: 詞彙文件的寫入動詞

CLI SHALL 提供 `speclink language replace --stdin`：自 stdin 讀入內容，把它整份寫成專案的共用詞彙文件（LANGUAGE 文件）。文件不存在時 SHALL 建立；存在時 SHALL 以 stdin 的內容整份取代，不做合併。stdin 的內容是空的或只有空白時 SHALL 拒絕且零寫入。沒有帶 `--stdin` 時 SHALL 以用法錯誤拒絕。寫入之後，`speclink language show` SHALL 輸出剛寫入的內容。

動詞 SHALL 是雙模式的，並在內嵌宿主可用：本機專案寫規格資料夾裡的 `LANGUAGE.md`；連到遠端的 CLI 經契約端點寫入；宿主套件經引擎命令（穩定名稱 `language-replace`）寫入，寫入之前 SHALL 先問執行前掛鉤。成功的寫入 SHALL 隨一次提交落盤並發布事件 `language-replaced`。這個動詞 SHALL 只需要一般的寫入權限，SHALL NOT 被當成流程設定的政策鍵。

輸出：成功時 stdout SHALL 是 `✓ Replaced the LANGUAGE document`；這次呼叫建立了原本不存在的文件時 SHALL 是 `✓ Created the LANGUAGE document`。exit code SHALL 是 0。`--no-color` 下文字相同、不含色碼。`--json` SHALL 輸出一個物件，含 `created`（布林：這次呼叫是否建立了原本不存在的文件）。失敗時訊息走 stderr、exit code 非零、stdout 沒有輸出。人眼輸出在本機、remote 與宿主套件三種執行方式 SHALL 逐位元一致，且 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

遠端路徑：撞上 revision 衝突時 SHALL 沿既有的寫入動詞行為失敗並請使用者重跑，文件維持衝突前的內容；離線或認證失效時 SHALL 直接失敗、不排隊；沒有寫入權限的身分 SHALL 被拒絕且文件不變。

生成技能資產中改寫詞彙文件的指示 SHALL 以「`speclink language show` 讀出全文、修改後以 `speclink language replace --stdin` 整份寫回」表述，SHALL NOT 指示直接編輯規格資料夾裡的檔案。

#### Scenario: 取代既有的詞彙文件

- **WHEN** 專案已有詞彙文件，使用者把修改後的全文經 stdin 交給 `speclink language replace --stdin`，接著執行 `speclink language show`
- **THEN** 第一個指令 exit code 0、stdout 是 `✓ Replaced the LANGUAGE document`；第二個指令輸出的內容與 stdin 的內容相同

#### Scenario: 文件不存在時建立

- **WHEN** 專案沒有詞彙文件（`speclink language show` 會失敗），使用者執行 `speclink language replace --stdin --json` 並從 stdin 給內容
- **THEN** exit code 0，stdout 是 `{"created":true}`；之後 `speclink language show` 成功並輸出該內容

#### Scenario: 空內容被拒絕

- **WHEN** stdin 是空的或只有空白與換行，執行 `speclink language replace --stdin`
- **THEN** 指令以非零 exit code 結束，stderr 指出內容是空的，既有的詞彙文件逐位元不變

##### Example: 輸入與結果

| 既有文件 | stdin | 結果 | `created` |
| --- | --- | --- | --- |
| 有 | `# Language\n\n## 詞彙\n` | 整份取代 | false |
| 沒有 | `# Language\n` | 建立 | true |
| 有 | （空字串） | 拒絕，文件不變 | 不輸出 |
| 有 | `   \n\n` | 拒絕，文件不變 | 不輸出 |

#### Scenario: 三種執行方式結果相同

- **WHEN** 以相同的內容分別在本機專案執行、連到 Server 執行、以及經宿主套件執行 `language replace --stdin`
- **THEN** 三者的人眼輸出逐位元相同；三邊之後的 `language show` 都輸出該內容

#### Scenario: 宿主的掛鉤擋下寫入

- **WHEN** 宿主的執行前掛鉤對命令 `language-replace` 回答拒絕、原因「只有維護者可以改詞彙表」，使用者經宿主套件執行 `language replace --stdin`
- **THEN** 呼叫以 `refused` 失敗，訊息是「只有維護者可以改詞彙表」，詞彙文件不變

#### Scenario: 沒有寫入權限時被拒絕

- **WHEN** 連到遠端專案、只有讀取權限的使用者執行 `speclink language replace --stdin`
- **THEN** 指令以非零 exit code 結束，詞彙文件不變

<!-- @trace
source: language-replace-and-discuss-restore
updated: 2026-11-18T23:16:44+08:00
-->

---
### Requirement: 單筆變更的詳細輸出

`speclink show <change> --json` SHALL 接受旗標 `--detail`，不讀 stdin。帶上它時，輸出的 `review` 與 `verify` 物件在 `state` 為 `stamped` 時 SHALL 在既有欄位之外增列 `scope`：陣列，每一項是 `{ "path": 字串, "hash": 字串 }`，`path` 是蓋章時記下的 repo 相對路徑（以 `/` 分隔），`hash` 是蓋章時記下的內容指紋（小寫十六進位），順序 SHALL 與蓋章時記錄的順序相同。已蓋章但沒有記下任何指紋的關卡，`scope` SHALL 是空陣列。`scope` 的鍵名與每一項的鍵名 SHALL 與線上格式單筆變更回應的 `scope` 相同。`state` 為 `inProgress` 的關卡 SHALL 在 `state` 之外增列 `rounds`（整數）：工單目前的輪數；工單無法解析時 SHALL 不輸出 `rounds`，指令 SHALL NOT 因此失敗。沒有工單也沒有章而不輸出的關卡 SHALL 與不帶 `--detail` 時相同。`show` 的其他欄位 SHALL 不受 `--detail` 影響；`show` 的對象是正式規格時（`--item-type spec`，或名稱解析成正式規格），輸出 SHALL 與不帶 `--detail` 時相同。

不帶 `--detail` 的 `speclink show <change> --json` SHALL 維持既有的位元級輸出，SHALL NOT 含 `scope`，進行中的關卡 SHALL NOT 含 `rounds`。`speclink list --json --detail` SHALL NOT 含 `scope`。不帶 `--json` 的 `--detail` SHALL 以用法錯誤拒絕：CLI 以非零 exit code 結束、訊息走 stderr 並指出 `--json`、stdout 沒有輸出；經宿主套件執行（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）時以 `invalid_argv` 拒絕。成功時 exit code SHALL 是 0。`--detail` SHALL NOT 改變人眼輸出，因為它不能脫離 `--json` 使用；`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這個旗標 SHALL NOT 寫入任何檔案，`.meta.yaml` 與 `.speclink/` 底下的檔案 SHALL 不變。

三種執行方式對相同的資料 SHALL 輸出相同的 `review` 與 `verify`：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的單筆變更回應組出 `scope` 與進行中的 `rounds`，SHALL NOT 另外發請求。連到不回報關卡欄位的舊版 Server 時，`review` 與 `verify` SHALL 不出現，指令 SHALL NOT 失敗；Server 的進行中關卡沒有 `rounds` 時，輸出的進行中關卡 SHALL 沒有 `rounds`。離線或認證失效時 SHALL 與不帶 `--detail` 的 `show` 相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。

蓋章之後檔案是否又被改過，SHALL NOT 由這個輸出判斷：`scope` 只是蓋章時記下的指紋，比對由呼叫端自己做。

#### Scenario: 已蓋章的關卡帶出指紋

- **WHEN** 變更 demo 的審查已蓋章，章記下 `src/a.rs` 與 `src/b.rs` 兩個檔的指紋；驗證有未結的工單，工單有兩輪；執行 `speclink show demo --json --detail`
- **THEN** exit code 是 0；`review` 含 `state` `stamped`、`stampedAt`、`rounds`、`tasksTotal` 與 `scope`，`scope` 依序是 `src/a.rs` 與 `src/b.rs` 兩項，各有 `path` 與 `hash`；`verify` 是 `{ "state": "inProgress", "rounds": 2 }`，沒有 `scope`

##### Example: 各種關卡記錄對應的輸出

| 關卡的記錄 | 不帶 `--detail` | 帶 `--detail` |
| --- | --- | --- |
| 沒有工單也沒有章 | 不輸出這個關卡 | 不輸出這個關卡 |
| 工單未結（兩輪） | `{ "state": "inProgress" }` | `{ "state": "inProgress", "rounds": 2 }` |
| 已蓋章，記下兩個檔 | 既有欄位，沒有 `scope` | 既有欄位加 `scope`（兩項） |
| 已蓋章，沒有記下任何指紋 | 既有欄位，沒有 `scope` | 既有欄位加 `"scope": []` |

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一個已蓋章的 demo 執行 `speclink show demo --json`
- **THEN** 輸出與引入 `--detail` 之前逐位元相同，`review` 與 `verify` 都沒有 `scope`

#### Scenario: 清單的詳細輸出不帶指紋

- **WHEN** 對含已蓋章的 demo 的專案執行 `speclink list --json --detail`
- **THEN** demo 這一項的 `review` 沒有 `scope`

#### Scenario: --detail 不帶 --json 被拒絕

- **WHEN** 執行 `speclink show demo --detail`
- **THEN** 指令以非零 exit code 結束，stderr 指出 `--detail` 要和 `--json` 一起用，stdout 沒有輸出

#### Scenario: 宿主套件以 invalid_argv 拒絕

- **WHEN** 經 `host.dispatch` 執行 `['show', 'demo', '--detail']`，以及在 `beforeCommand` 裡執行 `read(['show', 'demo', '--detail'])`
- **THEN** 兩者都以 Error 拒絕，`code` 是 `invalid_argv`，儲存沒有收到寫入

#### Scenario: 正式規格不受影響

- **WHEN** 對正式規格 auth 執行 `speclink show auth --item-type spec --json --detail`
- **THEN** 輸出與 `speclink show auth --item-type spec --json` 相同

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的變更 demo 與相同的審查章，分別執行 `speclink show demo --json --detail`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果的 `review` 深度相等，都含相同的 `scope`

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台單筆變更回應沒有關卡欄位的 Server，執行 `speclink show demo --json --detail`
- **THEN** 指令成功，輸出沒有 `review` 與 `verify`

#### Scenario: 離線時與不帶 --detail 相同地失敗

- **WHEN** CLI 連到的 Server 無法連線，執行 `speclink show demo --json --detail`
- **THEN** exit code 與 stderr 訊息與執行 `speclink show demo --json` 時相同，stdout 沒有輸出

#### Scenario: 不帶 --detail 時進行中的關卡沒有輪數

- **WHEN** 變更 demo 的驗證工單有兩輪、沒有章，執行 `speclink show demo --json`
- **THEN** `verify` 是 `{ "state": "inProgress" }`，輸出與引入進行中的 `rounds` 之前逐位元相同


<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: --json 輸出裡既有的 snake_case 欄位是凍結契約

動詞的 `--json` 輸出裡，下表的欄位名是 snake_case。它們 SHALL 維持現有的名稱，SHALL NOT 改成 camelCase，也 SHALL NOT 消失；它們和 camelCase 的欄位一樣屬於「動詞 --json 輸出形狀凍結」的契約。本需求不改變任何輸出：它把既有的例外明文列出。

| 動詞 | snake_case 的欄位 |
| --- | --- |
| `task done`、`task undone` | `task_id`、`task_desc` |
| `discuss archive` | `archived_to` |
| `analyze` | `change_id`、`artifacts_analyzed`、`artifacts_missing`、`finding_count`，以及每一條發現的 `summary_msg`、`recommendation_msg` |
| `drift` | `change_id`、`last_commit`、`commits_since_created`、`broken_anchors`、`tasks_maybe_resolved`、`tasks_blocked_external`、`spec_assumptions`、`total_score`、`primary_recommendation`、`contributes_to_total` |

之後新增的 `--json` 欄位 SHALL 是 camelCase。使用文件 SHALL 說明這件事：`docs/verb-contract.md` 與 `docs/verb-contract.zh-TW.md` SHALL 列出上表的動詞與欄位，並寫明它們是凍結的；`docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md` 說明 dispatch 結果的欄位命名時 SHALL NOT 寫成全部都是 camelCase，SHALL 指向那份清單。

#### Scenario: task done 的欄位名不變

- **WHEN** 變更 demo 有任務 `tsk_01`，執行 `speclink task done tsk_01 --change demo --json`
- **THEN** exit code 是 0；stdout 的 JSON 物件含 `task_id` 與 `task_desc` 兩個鍵，沒有 `taskId` 或 `taskDesc`

#### Scenario: discuss archive 的欄位名不變

- **WHEN** 討論 demo-topic 已有結論，執行 `speclink discuss archive demo-topic --json`
- **THEN** exit code 是 0；stdout 的 JSON 物件含 `archived_to`，沒有 `archivedTo`

#### Scenario: analyze 的欄位名不變

- **WHEN** 執行 `speclink analyze demo --json`
- **THEN** exit code 是 0；stdout 的 JSON 物件含 `change_id`、`artifacts_analyzed`、`artifacts_missing`，每個 dimension 含 `finding_count`；有發現時，每一條發現含 `summary_msg` 與 `recommendation_msg`

#### Scenario: 文件列出全部例外

- **WHEN** 檢視 `docs/verb-contract.md` 與 `docs/verb-contract.zh-TW.md` 說明 `--json` 欄位命名的段落
- **THEN** 兩份文件都列出上表的四組動詞與各自的欄位名，並寫明這些欄位不會改名

#### Scenario: SDK 文件不再寫全部是 camelCase

- **WHEN** 檢視 `docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md` 說明 dispatch 結果的段落
- **THEN** 兩份文件都寫明結果與 CLI 的 `--json` 輸出相同、欄位大多是 camelCase、少數既有欄位是 snake_case，並連到 verb-contract 文件的清單

<!-- @trace
source: sdk-command-names-and-transfer-reasons
updated: 2026-11-20T15:39:51+08:00
-->

---
### Requirement: 已封存變更的清單

`speclink list` SHALL 接受旗標 `--archived`，不讀 stdin。帶上它時，stdout SHALL 是一個 JSON 物件 `{ "archived": [ … ] }`，SHALL NOT 含 `changes` 與 `specs` 鍵；成功時 exit code SHALL 是 0。`archived` 的每一項代表一個已封存的變更，SHALL 含下列鍵（鍵名一律 camelCase）：

- `datedName`：字串，封存後帶日期的名稱（例如 `2026-11-22-add-two`）。SHALL 一定出現。
- `date`：字串，`datedName` 開頭的日期 `YYYY-MM-DD`；名稱沒有日期前綴時 SHALL 是空字串。SHALL 一定出現。
- `name`：字串，去掉日期前綴的名稱；名稱沒有日期前綴時 SHALL 等於 `datedName`。SHALL 一定出現。
- `reviewOutcome`、`verifyOutcome`：字串，`none`、`stamped` 或 `notPassed`，判定 SHALL 與線上格式已封存清單的同名欄位相同（封存的文件含該關卡的工單是 `notPassed`；否則 metadata 有章是 `stamped`；否則 `none`）。SHALL 一定出現。
- `tasksTotal`、`tasksDone`：整數。封存的文件含任務清單時兩者 SHALL 都出現，否則 SHALL 都不出現。
- `createdBy`：字串。metadata 沒有建立者時 SHALL 不出現。
- `fromDiscussions`：字串陣列。沒有來源討論時 SHALL 不出現。
- `deltaCapabilities`：字串陣列，封存的文件裡有 delta spec 的 capability 名稱，依名稱遞增。沒有時 SHALL 不出現。
- `fields`：物件，自由欄位。沒有時 SHALL 不出現。

項目 SHALL 依 `datedName` 由大到小排列；`--sort` SHALL NOT 影響這個順序。沒有已封存的變更時輸出 SHALL 是 `{ "archived": [] }`。metadata 無法解析的已封存變更 SHALL 照常列出：`createdBy`、`fromDiscussions`、`fields` 不出現，兩個結局以「沒有章」判定，指令 SHALL NOT 失敗。

`--archived` 不帶 `--json`，以及 `--archived` 與 `--specs`、`--changes` 或 `--detail` 並用，SHALL 以用法錯誤拒絕：CLI 以非零 exit code 結束、訊息走 stderr、stdout 沒有輸出；經宿主套件執行時以 `invalid_argv` 拒絕。`--archived` 沒有人眼輸出，因為它不能脫離 `--json` 使用；`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這個旗標只讀取：SHALL NOT 寫入任何檔案，`.meta.yaml` 與 `.speclink/` 底下的檔案 SHALL 不變。不帶 `--archived` 的 `speclink list` 的人眼輸出與 `--json` 輸出 SHALL 維持既有的位元級輸出。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的已封存清單端點組出這份輸出，SHALL NOT 對每個已封存的變更另外發一次請求，SHALL NOT 讀取本機的規格資料夾。連到已封存清單的項目沒有 `deltaCapabilities` 的舊版 Server 時，該鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--archived` 的 `list` 相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。經宿主套件執行時，執行前掛鉤 SHALL 收到命令名稱 `list`，參數裡 `archived` 是 true。

已封存變更的文件 SHALL 以既有的 `speclink artifact cat <artifact> --change <datedName>` 讀取；這條需求 SHALL NOT 新增讀文件的動詞。

#### Scenario: 列出已封存的變更

- **WHEN** 專案有兩個已封存的變更：`2026-11-22-add-two`（任務 3 個全部完成、建立者 `Ann <ann@example.com>`、由討論 two 轉出、對 auth 有 delta spec、兩個關卡都蓋了章）與 `2026-11-10-old-one`（沒有任務清單、沒有建立者、沒有章也沒有工單），執行 `speclink list --archived --json`
- **THEN** exit code 是 0；`archived` 依序是 `2026-11-22-add-two` 與 `2026-11-10-old-one`；輸出沒有 `changes` 與 `specs` 鍵

##### Example: 兩個項目的內容

| 鍵 | `2026-11-22-add-two` | `2026-11-10-old-one` |
| --- | --- | --- |
| `datedName` | `2026-11-22-add-two` | `2026-11-10-old-one` |
| `date` | `2026-11-22` | `2026-11-10` |
| `name` | `add-two` | `old-one` |
| `tasksTotal`、`tasksDone` | 3、3 | 兩個鍵都不出現 |
| `createdBy` | `Ann <ann@example.com>` | 不出現 |
| `fromDiscussions` | `["two"]` | 不出現 |
| `deltaCapabilities` | `["auth"]` | 不出現 |
| `reviewOutcome` | `stamped` | `none` |
| `verifyOutcome` | `stamped` | `none` |
| `fields` | 不出現 | 不出現 |

#### Scenario: 帶著未結的工單封存

- **WHEN** 一個變更帶著未結的驗證工單被封存，執行 `speclink list --archived --json`
- **THEN** 它的 `verifyOutcome` 是 `notPassed`

#### Scenario: 沒有已封存的變更

- **WHEN** 專案沒有任何已封存的變更，執行 `speclink list --archived --json`
- **THEN** exit code 是 0，stdout 是 `{ "archived": [] }`

#### Scenario: 用清單的名稱讀文件

- **WHEN** 清單有一項 `datedName` 是 `2026-11-22-add-two`、`deltaCapabilities` 是 `["auth"]`，執行 `speclink artifact cat specs/auth --change 2026-11-22-add-two`
- **THEN** stdout 是該封存變更對 auth 的 delta spec 全文

#### Scenario: 不帶 --json 被拒絕

- **WHEN** 執行 `speclink list --archived`
- **THEN** 指令以非零 exit code 結束，stderr 指出 `--archived` 要和 `--json` 一起用，stdout 沒有輸出

#### Scenario: 與其他旗標並用被拒絕

- **WHEN** 分別執行 `speclink list --archived --json --specs`、`speclink list --archived --json --changes` 與 `speclink list --archived --json --detail`
- **THEN** 三次都以非零 exit code 結束，stderr 指出兩個旗標不能並用，stdout 沒有輸出

#### Scenario: 宿主套件以 invalid_argv 拒絕

- **WHEN** 經 `host.dispatch` 執行 `['list', '--archived']`
- **THEN** 呼叫以 Error 拒絕，`code` 是 `invalid_argv`，儲存沒有收到寫入

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的已封存變更，分別執行 `speclink list --archived --json`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果的 `archived` 深度相等

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台已封存清單的項目沒有 `deltaCapabilities` 的 Server，執行 `speclink list --archived --json`
- **THEN** 指令成功，每一項都沒有 `deltaCapabilities`，其餘的鍵照常輸出

#### Scenario: metadata 無法解析的已封存變更

- **WHEN** 已封存變更 `2026-11-01-broken` 的 metadata 無法解析，它有任務清單（2 個任務、1 個完成），執行 `speclink list --archived --json`
- **THEN** 指令成功；這一項有 `datedName`、`date`、`name`、`tasksTotal` 2、`tasksDone` 1，`reviewOutcome` 與 `verifyOutcome` 都是 `none`，沒有 `createdBy`、`fromDiscussions`、`fields`

#### Scenario: 不帶 --archived 時輸出不變

- **WHEN** 對同一個有已封存變更的專案執行 `speclink list` 與 `speclink list --json`
- **THEN** 兩個輸出與引入 `--archived` 之前逐位元相同

#### Scenario: 離線時與不帶 --archived 相同地失敗

- **WHEN** CLI 連到的 Server 無法連線，執行 `speclink list --archived --json`
- **THEN** exit code 與 stderr 訊息與執行 `speclink list --json` 時相同，stdout 沒有輸出

<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 關卡工單的詳細輸出

`speclink review show <change> --json` 與 `speclink verify show <change> --json` SHALL 接受旗標 `--detail`，不讀 stdin。帶上它時，輸出 SHALL 在既有的 `change`、`rounds`、`lastRound` 之外增列 `content`：字串，工單文件的全文，SHALL 與同一個動詞不帶 `--json` 時印到 stdout 的原文逐字相同。既有三個鍵的值 SHALL 與不帶 `--detail` 時相同。成功時 exit code SHALL 是 0。

不帶 `--detail` 的 `review show --json` 與 `verify show --json` SHALL 維持既有的位元級輸出，SHALL NOT 含 `content`。不帶 `--json` 的 `--detail` SHALL 以用法錯誤拒絕：CLI 以非零 exit code 結束、訊息走 stderr 並指出 `--json`、stdout 沒有輸出；經宿主套件執行時以 `invalid_argv` 拒絕。`--detail` SHALL NOT 改變人眼輸出，因為它不能脫離 `--json` 使用；`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這個旗標只讀取：SHALL NOT 寫入任何檔案。該變更沒有工單、或變更不存在時，指令 SHALL 與不帶 `--detail` 時相同地失敗（非零 exit code、既有的 stderr 訊息）。

三種執行方式對相同的工單 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的工單回應的 `content` 組出這個鍵，SHALL NOT 另外發請求。連到工單回應沒有 `content` 的舊版 Server 時，輸出 SHALL 沒有 `content` 鍵，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--detail` 的同一個動詞相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 帶出審查工單的全文

- **WHEN** 變更 demo 的審查工單有兩輪，執行 `speclink review show demo --json --detail`
- **THEN** exit code 是 0；輸出有 `change`、`rounds`（長度 2）、`lastRound` 與 `content`；`content` 與 `speclink review show demo --no-color` 印出的原文逐字相同

#### Scenario: 驗證工單同樣帶出全文

- **WHEN** 變更 demo 的驗證工單有一輪，執行 `speclink verify show demo --json --detail`
- **THEN** 輸出的 `content` 是驗證工單的全文，`rounds` 長度是 1

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一張工單執行 `speclink review show demo --json`
- **THEN** 輸出與引入 `--detail` 之前逐位元相同，沒有 `content` 鍵

#### Scenario: --detail 不帶 --json 被拒絕

- **WHEN** 執行 `speclink review show demo --detail`
- **THEN** 指令以非零 exit code 結束，stderr 指出 `--detail` 要和 `--json` 一起用，stdout 沒有輸出

#### Scenario: 宿主套件讀得到工單全文

- **WHEN** 經 `host.dispatch` 執行 `['review', 'show', 'demo', '--json', '--detail']`
- **THEN** 回傳的物件有 `content`，值是 demo 的審查工單全文

#### Scenario: 沒有工單

- **WHEN** 變更 demo 沒有審查工單，執行 `speclink review show demo --json --detail`
- **THEN** exit code 非零，stderr 與執行 `speclink review show demo --json` 時相同，stdout 沒有輸出

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的變更 demo 與相同的審查工單，分別執行 `speclink review show demo --json --detail`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果深度相等

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台工單回應沒有 `content` 的 Server，執行 `speclink review show demo --json --detail`
- **THEN** 指令成功，輸出有 `change`、`rounds`、`lastRound`，沒有 `content`

<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 清單的詳細輸出與 show 帶說明、階段與時間

`speclink list --json --detail` 的 `changes` 每一項，與 `speclink show <change> --json` 的輸出，SHALL 在既有的鍵之外增列下列鍵（鍵名一律 camelCase）：

- `stage`：字串，`proposed`、`in-progress` 或 `ready`。SHALL 與 `speclink plan --json` 對同一個變更回報的 `stage` 相同，且 SHALL NOT 依賴 plan 的計算：宣告的依賴成環、plan 失敗時，這個鍵 SHALL 照樣有值。metadata 讀得出來的變更 SHALL 一定有這個鍵。
- `whyExcerpt`：字串，提案第一個 `## Why` 段落裡第一個有內容的行的原文（去掉前後空白），SHALL NOT 截斷。空行、`#` 開頭的行（例如 `### 子標題`）與 HTML 註解（從 `<!--` 開頭的行起，到第一個含 `-->` 的行為止）SHALL NOT 算內容；`## ` 開頭的行結束段落。提案不存在、沒有 `## Why` 段落或第一個 Why 段落裡沒有內容時 SHALL 不輸出；後面的 `## Why` 段落 SHALL NOT 遞補。
- `startedAt`：字串，開工的日期（`YYYY-MM-DD`）。metadata 沒有開工標記時 SHALL 不輸出。
- `readyAt`：字串，任務全部完成的日期（`YYYY-MM-DD`）。SHALL 只在 metadata 記有就緒時間、而且這個變更目前至少有一個任務並且全部勾完時輸出（見 change-lifecycle「任務全部完成時記下就緒時間」）。

`show --json` SHALL 另外輸出 `createdBy`（字串，metadata 記下的建立者），沒有記錄時 SHALL 不輸出。

既有的 `summary`（含 30 個字元的上限）、`status` 與 `created` SHALL 維持既有的值與格式。`status` 的值 SHALL 只有兩個：至少有一個任務而且全部勾完時是 `done`，其他情況是 `in-progress`；`status` 是 `done` 時 `stage` SHALL 是 `ready`。

不帶 `--detail` 的 `speclink list --json` SHALL 維持既有的位元級輸出，SHALL NOT 含上述任何一個鍵。metadata 損壞的變更在清單裡 SHALL NOT 帶上述任何一個鍵。`speclink status --json`、`speclink plan --json` 與全部的人眼輸出 SHALL NOT 因這條需求而改變。輸出 SHALL 不隨 `locale` 改變。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的變更清單回應與單一變更回應組出這些鍵，SHALL NOT 對每個變更另外發一次請求。連到不提供這些欄位的舊版 Server 時，清單裡對應的鍵 SHALL 不出現，指令 SHALL NOT 失敗。

#### Scenario: 清單的詳細輸出帶出新的鍵

- **WHEN** 變更 demo 的提案 Why 段落第一行是「這個變更讓 Desktop Client Credentials 登入可以在沒有瀏覽器的機器上完成。」，metadata 有 `started_at: 2026-11-24T17:03:18+08:00` 與 `ready_at: 2026-11-25T09:00:00+08:00`，3 個任務全部勾完，執行 `speclink list --json --detail`
- **THEN** exit code 為 0；demo 這一項的 `stage` 是 `ready`、`whyExcerpt` 是那一行的全文、`startedAt` 是 `2026-11-24`、`readyAt` 是 `2026-11-25`；`summary` 仍是截到 30 個字元的「這個變更讓 Desktop Client Credentia…」，`status` 是 `done`

##### Example: 階段與任務數、開工標記的對應

| 任務（完成／總數） | 有開工標記 | `stage` | `status` |
| --- | --- | --- | --- |
| 0／3 | 否 | `proposed` | `in-progress` |
| 0／3 | 是 | `in-progress` | `in-progress` |
| 1／3 | 否 | `in-progress` | `in-progress` |
| 3／3 | 否 | `ready` | `done` |
| 0／0 | 否 | `proposed` | `in-progress` |

#### Scenario: Why 段落開頭是子標題或註解

- **WHEN** 變更 demo 的提案是 `## Why` 之後依序有空行、`### 背景`、`<!-- 佔位`、`還沒寫 -->`，接著是「這次要補上說明。」，執行 `speclink list --json --detail` 與 `speclink show demo --json`
- **THEN** 兩個輸出的 `whyExcerpt` 都是「這次要補上說明。」

#### Scenario: 第一個 Why 段落沒有內容

- **WHEN** 變更 demo 的提案是 `## Why` 之後只有一個註解行，接著 `## Impact`，再接著第二個 `## Why` 與「後面的說明。」，執行 `speclink list --json --detail`
- **THEN** exit code 為 0；demo 這一項沒有 `whyExcerpt`

#### Scenario: show 帶出同樣的鍵與建立者

- **WHEN** 對同一個變更 demo（metadata 另有 `created_by: Ann <ann@example.com>`）執行 `speclink show demo --json`
- **THEN** exit code 為 0；輸出含 `stage`（`ready`）、`whyExcerpt`、`startedAt`（`2026-11-24`）、`readyAt`（`2026-11-25`）與 `createdBy`（`Ann <ann@example.com>`），值與清單的詳細輸出相同；既有的 `proposal`、`tasks` 等鍵不變

#### Scenario: 依賴成環時清單照樣有階段

- **WHEN** 變更 a 與 b 的 metadata 互相宣告為前置，`speclink plan --json` 因成環而失敗，執行 `speclink list --json --detail`
- **THEN** exit code 為 0；a 與 b 兩項都有 `stage`

#### Scenario: 取消勾選後就緒日不出現

- **WHEN** 變更 demo 的 3 個任務全部勾完、metadata 記有就緒時間，之後取消勾選其中一個任務，執行 `speclink list --json --detail` 與 `speclink show demo --json`
- **THEN** 兩個輸出都沒有 `readyAt`，`stage` 都是 `in-progress`

#### Scenario: 不帶 detail 的清單不變

- **WHEN** 對同一個專案執行不帶 `--detail` 的 `speclink list --json`
- **THEN** 輸出與這條需求加入之前逐位元相同，沒有 `stage`、`whyExcerpt`、`startedAt`、`readyAt`

#### Scenario: 連到舊版 Server 時鍵缺席

- **WHEN** CLI 連到一台回應裡沒有 `stage`、`whyExcerpt` 與 `readyAt` 的舊版 Server，執行 `speclink list --json --detail`
- **THEN** exit code 為 0；每一項都沒有這三個鍵，其他鍵照常輸出

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 建立者識別的輸出

metadata 或討論記錄記有建立者的識別時，下列輸出 SHALL 以 `createdById`（字串，原樣）帶出它：`speclink list --json --detail` 的每個變更、`speclink show <change> --json`、`speclink discuss list --json`（含 `--archived`）的每一筆、`speclink discuss show <slug> --json` 的 `info`，以及 `speclink list --archived --json` 的每一筆；`speclink discuss search --json` 的命中項是討論清單的項目加上 `matches`，所以每一筆命中 SHALL 帶出與清單相同的 `createdById`。沒有記錄時 SHALL 不輸出這個鍵，SHALL NOT 輸出 null 或空字串。`createdBy` 既有的輸出 SHALL 不變。三種執行方式（本機專案、連到遠端的 CLI、宿主套件）對相同的資料 SHALL 輸出相同的值；連到不提供這個欄位的舊版 Server 時鍵 SHALL 不出現，指令 SHALL NOT 失敗。

#### Scenario: 五個輸出都帶出識別

- **WHEN** 變更 demo 與討論 two 的記錄各有建立者的識別 `u_1`，另有一個已封存的變更 old 的 metadata 也記有 `u_1`，依序執行 `speclink list --json --detail`、`speclink show demo --json`、`speclink discuss list --json`、`speclink discuss show two --json`、`speclink list --archived --json`
- **THEN** 五個指令的 exit code 都是 0；demo、two 與 old 對應的項目（`discuss show` 是 `info`）都有 `"createdById": "u_1"`

#### Scenario: 沒有識別時不輸出

- **WHEN** 變更 plain 的 metadata 只有 `created_by`、沒有識別，執行 `speclink list --json --detail` 與 `speclink show plain --json`
- **THEN** 兩個輸出都有 `createdBy`、都沒有 `createdById` 這個鍵

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 正式規格清單的詳細輸出

`speclink list --specs --json` SHALL 接受旗標 `--detail`（`--changes` 可以同時給）。不讀 stdin；成功時 exit code SHALL 是 0，輸出走 stdout。帶上 `--detail` 時，`specs` 的每一項 SHALL 在 `id` 與 `path` 之外增列下列鍵（鍵名一律 camelCase，一項裡的鍵照字母順序輸出）：

- `requirementCount`：整數，這份正式規格裡去掉前後空白後以 `### Requirement:` 開頭的行數。SHALL 一定出現；規格文件讀不到時 SHALL 是 0。
- `purposeExcerpt`：字串，`## Purpose` 段落裡第一個非空行的原文（去掉前後空白），SHALL NOT 截斷。段落從 `## Purpose` 標題的下一行起，到下一個 `## ` 開頭的行為止。沒有這個段落、段落裡沒有非空行、或規格文件讀不到時 SHALL 不輸出這個鍵。封存流程留下的佔位文字 SHALL 原樣輸出，SHALL NOT 另外加標記的鍵。
- `lastChange`：字串，最後一個改到這份規格的變更的名稱。
- `lastChangeDate`：字串 `YYYY-MM-DD`，那一次更新的日期。

`lastChange` 與 `lastChangeDate` SHALL 取自規格全文的 `@trace` 註解（封存在每一條新增或修改的需求後寫下的 `<!-- @trace` 區塊，內有 `source:` 與 `updated:` 兩行）。只看同時有 `source` 與 `updated`、且 `updated` 的值以 `YYYY-MM-DD` 開頭的區塊；在這些區塊裡取 `updated` 最新的一個：先比 `updated` 的前 10 個字元（日曆日），同一天再比整個字串，仍然相同時取文件裡最先出現的。`lastChange` SHALL 是那一個區塊的 `source`，`lastChangeDate` SHALL 是它的 `updated` 的前 10 個字元。兩個鍵 SHALL 同時出現或同時不出現；沒有符合的區塊時 SHALL 都不輸出。這兩個鍵 SHALL NOT 取自儲存回報的修改時間，也 SHALL NOT 取自已封存變更的清單：規格文件被匯入、複製或 clone 之後，值 SHALL 不變。

`specs` 的 `id`、`path` 與項目的順序 SHALL 與不帶 `--detail` 時相同。不帶 `--detail` 的 `speclink list --specs --json` 與人眼輸出的 `speclink list --specs`（含 `--no-color`）SHALL 維持既有的位元級輸出。`--detail` 不能脫離 `--json` 使用，所以沒有人眼輸出。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這個指令只讀取，SHALL NOT 建立或修改任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以正式規格清單的回應組出這些鍵，SHALL NOT 對每一份規格另外發一次請求；它不帶 `--detail` 時 SHALL NOT 輸出這四個鍵。連到不提供這些欄位的舊版 Server 時，四個鍵（含 `requirementCount`）SHALL 都不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--detail` 的 `speclink list --specs --json` 相同地失敗。這是讀取，沒有版本衝突的情況。

經儲存接口執行時（宿主套件），全部規格文件的內容 SHALL 以一次批次讀取取得，SHALL NOT 每一份規格各讀一次。

#### Scenario: 每一項帶出目的、需求數與最後一個改到它的變更

- **WHEN** 正式規格 auth 的 Purpose 段是「登入與工作階段的行為契約。」，有兩條需求：第一條的 `@trace` 是 `source: add-login`、`updated: 2026-08-22`，第二條的是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`；執行 `speclink list --specs --json --detail`
- **THEN** exit code 是 0，stdout 是 `{ "specs": [ … ] }`，auth 這一項是 `{"id":"auth","lastChange":"add-sso","lastChangeDate":"2026-11-20","path":…,"purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":2}`，其中 `path` 與不帶 `--detail` 時相同

#### Scenario: 沒有來源的鍵不出現

- **WHEN** 專案有下表的三份正式規格，執行 `speclink list --specs --json --detail`
- **THEN** 每一項多出的鍵如下表，沒有列出的鍵不出現，任何一個鍵都不是 null 或空字串

##### Example: 各種規格內文對應的鍵

| 規格內文 | 多出的鍵 |
| --- | --- |
| 有 Purpose 段「搜尋的行為。」、3 條需求、沒有任何 `@trace` | `purposeExcerpt`（`搜尋的行為。`）、`requirementCount`（3） |
| 沒有 `## Purpose` 段、1 條需求、`@trace` 是 `source: add-x`、`updated: 2026-10-01` | `requirementCount`（1）、`lastChange`（`add-x`）、`lastChangeDate`（`2026-10-01`） |
| `## Purpose` 段只有空行、沒有需求 | `requirementCount`（0） |
| Purpose 段第一個非空行是封存流程的佔位文字 | `purposeExcerpt`（佔位文字原樣）、`requirementCount` |

#### Scenario: 更新時間混用兩種寫法時依日曆日取最新

- **WHEN** 一份正式規格的 `@trace` 區塊依文件順序如下表，執行 `speclink list --specs --json --detail`
- **THEN** 這一項的 `lastChange` 與 `lastChangeDate` 如下表

##### Example: 取最新一段的規則

| 區塊（依文件順序） | `lastChange` | `lastChangeDate` |
| --- | --- | --- |
| `add-a` `2026-11-20T23:30:00+08:00`、`add-b` `2026-11-21` | `add-b` | `2026-11-21` |
| `add-a` `2026-11-21`、`add-b` `2026-11-21T09:00:00+08:00` | `add-b` | `2026-11-21` |
| `add-a` `2026-11-21`、`add-b` `2026-11-21` | `add-a` | `2026-11-21` |
| `add-a` `2026-11-21`、一段只有 `source: add-b` 沒有 `updated` | `add-a` | `2026-11-21` |
| `add-a` 的 `updated` 是 `unknown` | 不出現 | 不出現 |

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一個專案執行 `speclink list --specs --json` 與 `speclink list --specs`
- **THEN** 兩個輸出與這條需求之前逐位元相同；`--json` 的每一項只有 `id` 與 `path`

#### Scenario: 與 --changes 並用時兩個區段都有詳細輸出

- **WHEN** 執行 `speclink list --specs --changes --json --detail`
- **THEN** 輸出含 `changes` 與 `specs`；`changes` 與 `speclink list --json --detail` 的相同，`specs` 與 `speclink list --specs --json --detail` 的相同

#### Scenario: 沒有正式規格時是空陣列

- **WHEN** 專案沒有任何正式規格，執行 `speclink list --specs --json --detail`
- **THEN** exit code 是 0，stdout 是 `{ "specs": [] }`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的正式規格，分別執行 `speclink list --specs --json --detail`、連到該 Server 執行同一個指令、以及經宿主套件執行同一個 argv
- **THEN** 三個結果裡每一項的 `id`、`requirementCount`、`purposeExcerpt`、`lastChange`、`lastChangeDate` 都相同

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台正式規格清單回應只有 `id` 與 `path` 的 Server，執行 `speclink list --specs --json --detail`
- **THEN** 指令成功，每一項只有 `id` 與 `path`

#### Scenario: 離線時與不帶 --detail 相同地失敗

- **WHEN** CLI 連不到 Server，執行 `speclink list --specs --json --detail`
- **THEN** exit code、stderr 的訊息與 stdout 都和同樣情況下的 `speclink list --specs --json` 相同

#### Scenario: 匯入之後值不變

- **WHEN** 一個範圍的正式規格是從匯入包寫入的，儲存回報的修改時間全部是匯入的那一刻；經宿主套件執行 `speclink list --specs --json --detail`
- **THEN** 每一項的 `lastChangeDate` 是該規格 `@trace` 記下的日期，與匯入前的來源專案執行同一個指令的結果相同

#### Scenario: 經儲存接口時一次批次讀取全部規格

- **WHEN** 一個宿主套件的範圍有三份正式規格，經它執行 `speclink list --specs --json --detail`
- **THEN** 儲存收到的規格文件讀取只有一次，那一次讀取含三份規格文件的鍵

<!-- @trace
source: spec-list-detail-fields
updated: 2026-11-28T15:40:51+08:00
-->

---
### Requirement: 已封存變更清單的說明那一行

`speclink list --archived --json` 的 `archived` 每一項 SHALL 在既有的鍵之外增列 `whyExcerpt`（字串，鍵名 camelCase）：該已封存變更的提案第一個 `## Why` 段落裡第一個有內容的行的原文（去掉前後空白），SHALL NOT 截斷。規則 SHALL 與「清單的詳細輸出與 show 帶說明、階段與時間」的 `whyExcerpt` 完全相同：空行、`#` 開頭的行（例如 `### 子標題`）與 HTML 註解（從 `<!--` 開頭的行起，到第一個含 `-->` 的行為止）SHALL NOT 算內容；`## ` 開頭的行結束段落；後面的 `## Why` 段落 SHALL NOT 遞補。封存的文件沒有提案、提案沒有 `## Why` 段落或第一個 Why 段落裡沒有內容時 SHALL 不輸出這個鍵，SHALL NOT 輸出 null 或空字串。同一個變更在封存之前於 `speclink list --json --detail` 的 `whyExcerpt`，與封存之後在這份清單的 `whyExcerpt` SHALL 相同。

這個鍵只取自提案：metadata 無法解析的已封存變更，提案有內容時 SHALL 照樣帶 `whyExcerpt`。這一點刻意與進行中變更的清單不同（那裡 metadata 損壞的變更不帶詳細輸出的鍵），因為已封存清單的每一項本來就只依封存的文件各自判定。

這是刻意變更：先前這份輸出沒有 `whyExcerpt`。既有的鍵、值、項目的順序，以及沒有已封存變更時的 `{ "archived": [] }` SHALL 不變。這條需求 SHALL NOT 新增子指令或旗標，指令不讀 stdin；`--archived` 既有的限制（要和 `--json` 並用，不能和 `--specs`、`--changes`、`--detail` 並用）與違反時的非零 exit code、stderr 訊息、stdout 沒有輸出 SHALL 不變。`--archived` 沒有人眼輸出，`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變：`whyExcerpt` 是提案的原文，不翻譯。指令只讀取，SHALL NOT 寫入任何檔案，`.meta.yaml` 與 `.speclink/` 底下的檔案 SHALL 不變。不帶 `--archived` 的 `speclink list` 的人眼輸出與 `--json` 輸出 SHALL 維持既有的位元級輸出。

三種執行方式對相同的資料 SHALL 輸出相同的 `whyExcerpt`：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的已封存清單回應取得它，SHALL NOT 對每個已封存的變更另外發一次請求。連到不提供這個欄位的舊版 Server 時，鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與加入這個鍵之前相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。經宿主套件執行時，執行前掛鉤收到的命令名稱（`list`）與參數（`archived` 是 true）SHALL 不變；全部已封存變更的提案 SHALL 與清單原本讀的文件在同一次批次讀取裡取得，對儲存的呼叫 SHALL 維持一次列出封存區加一次讀取。

#### Scenario: 有 Why 內容的項目帶出說明

- **WHEN** 專案有兩個已封存的變更：`2026-11-22-add-two` 的提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」，`2026-11-10-old-one` 的封存文件裡沒有提案；執行 `speclink list --archived --json`
- **THEN** exit code 是 0；`2026-11-22-add-two` 這一項有 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`；`2026-11-10-old-one` 這一項沒有 `whyExcerpt` 這個鍵；兩項既有的鍵與值和加入這個鍵之前相同

#### Scenario: 各種提案內文對應的輸出

- **WHEN** 已封存變更的提案是下表的各種內文，執行 `speclink list --archived --json`
- **THEN** 每一項的 `whyExcerpt` 如下表

##### Example: 提案內文與輸出

| 提案內文 | `whyExcerpt` |
| --- | --- |
| `## Why` 之後第一個非空行是「登入需要第二道規則。」 | `登入需要第二道規則。` |
| `## Why` 之後先是 `### 背景`，再是「舊的清單太慢。」 | `舊的清單太慢。` |
| `## Why` 之後先是一段三行的 HTML 註解，再是「匯出會漏檔。」 | `匯出會漏檔。` |
| `## Why` 的第一行有 200 個字元 | 完整的 200 個字元，不截斷 |
| 第一行前後有空白：`  修正排序。  ` | `修正排序。` |
| 沒有 `## Why` 段落 | 鍵不出現 |
| 第一個 `## Why` 段落沒有內容，後面另有一個有內容的 `## Why` | 鍵不出現 |
| 封存的文件裡沒有提案 | 鍵不出現 |

#### Scenario: 封存前後的值相同

- **WHEN** 進行中的變更 demo 在 `speclink list --json --detail` 的 `whyExcerpt` 是「Demo 需要一行說明。」，把它封存之後執行 `speclink list --archived --json`
- **THEN** demo 封存後的那一項 `whyExcerpt` 是「Demo 需要一行說明。」

#### Scenario: metadata 無法解析時照樣帶出

- **WHEN** 已封存變更 `2026-11-01-broken` 的 metadata 無法解析，它的提案 Why 段落第一行是「修正登入重複送出。」，執行 `speclink list --archived --json`
- **THEN** 指令成功；這一項有 `"whyExcerpt": "修正登入重複送出。"`，沒有 `createdBy`、`fromDiscussions`、`fields`，兩個結局都是 `none`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的已封存變更（其中至少一個的提案有 Why 內容、一個沒有提案），分別執行 `speclink list --archived --json`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果的 `archived` 深度相等，有 Why 內容的那一項在三個結果裡都有相同的 `whyExcerpt`

#### Scenario: 連到舊版 Server 時鍵不出現

- **WHEN** CLI 連到一台已封存清單的項目沒有 `whyExcerpt` 的 Server，執行 `speclink list --archived --json`
- **THEN** 指令成功，每一項都沒有 `whyExcerpt`，其餘的鍵照常輸出

#### Scenario: 宿主套件對儲存的呼叫數不變

- **WHEN** 宿主的儲存有三個已封存的變更，每一個都有提案；經 `host.dispatch` 執行 `['list', '--archived', '--json']`，並記錄儲存收到的呼叫
- **THEN** 儲存收到一次列出封存區與一次讀取，沒有收到寫入；三項都有 `whyExcerpt`；執行前掛鉤被問一次，命令名稱是 `list`、參數裡 `archived` 是 true

#### Scenario: 旗標的限制不變

- **WHEN** 分別執行 `speclink list --archived` 與 `speclink list --archived --json --detail`
- **THEN** 兩次都以非零 exit code 結束，stderr 的訊息與加入這個鍵之前相同，stdout 沒有輸出

#### Scenario: 離線時與之前相同地失敗

- **WHEN** CLI 連到的 Server 無法連線，執行 `speclink list --archived --json`
- **THEN** exit code 與 stderr 訊息與執行 `speclink list --json` 時相同，stdout 沒有輸出

<!-- @trace
source: archived-list-why-excerpt
updated: 2026-11-28T16:42:25+08:00
-->

---
### Requirement: 已蓋章關卡的殘留發現數、蓋章時間與已不在的檔

`speclink show <change> --json` 與 `speclink list --json --detail` 輸出的 `review` 與 `verify` 物件，在 `state` 為 `stamped` 時 SHALL 增列兩個選填的鍵：

- `outstanding`（整數）：章記下的殘留必修發現數（見 review-station「審查蓋章記錄殘留的必修發現數與已不在的檔」與 verify-station 的對應需求）。章沒有這個記錄時 SHALL 不出現。大於 0 SHALL 代表這個章是帶 `--accept` 蓋的。
- `stampedAtTime`（字串）：蓋章的時間，RFC 3339、帶時區、到秒，值 SHALL 是 metadata 記下的原樣。metadata 的蓋章時間只有日期時 SHALL 不出現。既有的 `stampedAt` SHALL 維持 `YYYY-MM-DD` 的日期，SHALL NOT 因為這個鍵改變。

`speclink show <change> --json --detail` 的已蓋章關卡 SHALL 另外增列選填的 `missing`（字串陣列）：章記下的、蓋章時已不在的路徑，以 `/` 分隔，順序 SHALL 與 metadata 記下的順序相同。章沒有記下任何這種路徑時 SHALL 不出現（SHALL NOT 輸出空陣列）。不帶 `--detail` 的 `show --json` 與 `list --json --detail` SHALL NOT 含 `missing`，和 `scope` 同一條規則。

這是刻意的輸出變更：變更前已蓋章的關卡沒有這三個鍵；變更後有記錄的章多出它們，既有的鍵、值與順序規則不變。新增這條需求之前蓋的章沒有 `outstanding` 與 `missing` 的記錄，它們的輸出除了 `stampedAtTime`（metadata 本來就帶時間時）以外 SHALL 與變更前相同。`state` 為 `inProgress` 的關卡、沒有記錄而不輸出的關卡、`speclink list --json`（不帶 `--detail`）與所有人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這些鍵 SHALL NOT 使任何指令多寫檔案。

三種執行方式對相同的資料 SHALL 輸出相同的三個鍵：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到遠端的 CLI SHALL 以既有的變更回應組出它們，SHALL NOT 另外發請求；連到不回報這些欄位的舊版 Server 時，三個鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與現在的 `show`、`list` 相同地失敗。這些動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 帶保留的章輸出殘留數、時間與已不在的檔

- **WHEN** demo 的審查章是帶 `--accept` 蓋的，metadata 記下 `reviewed_at: 2026-11-30T10:15:00+08:00`、`reviewed_outstanding: 2`、`reviewed_missing` 只含 `src/old.rs`，執行 `speclink show demo --json --detail`
- **THEN** exit code 是 0；`review` 含 `"outstanding": 2`、`"stampedAt": "2026-11-30"`、`"stampedAtTime": "2026-11-30T10:15:00+08:00"` 與 `"missing": ["src/old.rs"]`

##### Example: 各種章在三個輸出裡的新鍵

| 章的 metadata | `show --json` | `show --json --detail` | `list --json --detail` |
| --- | --- | --- | --- |
| 殘留 0、時間帶時區、沒有已不在的檔 | `outstanding` 0、`stampedAtTime` | 同左，沒有 `missing` | `outstanding` 0、`stampedAtTime` |
| 殘留 2、時間帶時區、一條已不在的檔 | `outstanding` 2、`stampedAtTime` | 同左，加 `missing`（一項） | `outstanding` 2、`stampedAtTime` |
| 舊章：沒有殘留數的記錄、時間帶時區 | 只有 `stampedAtTime` | 只有 `stampedAtTime` | 只有 `stampedAtTime` |
| 舊章：沒有殘留數的記錄、時間只有日期 | 三個鍵都沒有 | 三個鍵都沒有 | 三個鍵都沒有 |

#### Scenario: 不帶 --detail 時沒有 missing

- **WHEN** 對同一個 demo 執行 `speclink show demo --json` 與 `speclink list --json --detail`
- **THEN** 兩者的 `review` 都有 `outstanding` 與 `stampedAtTime`，都沒有 `missing`

#### Scenario: 進行中的關卡不變

- **WHEN** demo 的驗證有未結的工單，執行 `speclink show demo --json --detail`
- **THEN** `verify` 是 `state` 為 `inProgress` 的物件，沒有 `outstanding`、`stampedAtTime` 與 `missing`

#### Scenario: 連到遠端的 CLI 輸出相同

- **WHEN** 同一份資料分別放在本機專案與 Server 上，各自執行 `speclink show demo --json --detail`
- **THEN** 兩邊的 `review` 與 `verify` 物件相同

#### Scenario: 舊版 Server 不回報時鍵不出現

- **WHEN** 連到一個關卡回應沒有 `outstanding`、`stampedAtTime` 與 `missing` 的舊版 Server，執行 `speclink show demo --json --detail`
- **THEN** exit code 是 0，`review` 沒有這三個鍵，其他鍵照常輸出

<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
### Requirement: show 帶任務數

`speclink show <change> --json` 的輸出 SHALL 在既有的鍵之外增列 `completedTasks`（整數）與 `totalTasks`（整數）：已完成的任務數與任務總數，數法 SHALL 與 `speclink list --json` 對同一個變更回報的 `completedTasks`、`totalTasks` 相同。兩個鍵 SHALL 對每一個變更都出現，不論是否帶 `--detail`、metadata 是否讀得成；變更沒有任務文件時兩個鍵 SHALL 都是 0。`show` 的對象是正式規格時 SHALL NOT 輸出這兩個鍵。

這是刻意的輸出變更：變更前 `show --json` 沒有這兩個鍵；變更後多出它們，既有的鍵與值不變。人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。三種執行方式（本機專案、連到遠端的 CLI、宿主套件）對相同的資料 SHALL 輸出相同的值；連到遠端的 CLI SHALL 以既有讀到的任務文件算出它們，SHALL NOT 另外發請求。這個動詞只讀取，SHALL NOT 寫入任何檔案。

#### Scenario: 進行中的變更帶出任務數

- **WHEN** 變更 demo 的任務文件有 5 個任務、其中 3 個已勾，執行 `speclink show demo --json`
- **THEN** exit code 是 0，輸出含 `"completedTasks": 3` 與 `"totalTasks": 5`，與 `speclink list --json` 裡 demo 這一項的值相同

#### Scenario: 沒有任務文件時是 0

- **WHEN** 變更 demo 只有提案、沒有任務文件，執行 `speclink show demo --json`
- **THEN** 輸出含 `"completedTasks": 0` 與 `"totalTasks": 0`

#### Scenario: 正式規格沒有任務數

- **WHEN** 執行 `speclink show auth --item-type spec --json`
- **THEN** 輸出沒有 `completedTasks` 與 `totalTasks`，與變更前逐位元相同

<!-- @trace
source: show-task-counts-and-archived
updated: 2026-11-30T13:17:39+08:00
-->

---
### Requirement: show 讀取已封存的變更

`speclink show <item>` 找不到名稱所指的進行中變更時 SHALL 依下列順序繼續找：沒有給 `--item-type change` 時先找正式規格；仍然沒有時改讀已封存的變更。已封存變更的名稱解析 SHALL 與 `speclink artifact cat --change` 同一份：名稱等於封存名稱者就是那一筆；否則取封存名稱去掉開頭日期後等於這個名稱的變更，有多筆時取最新的一筆。`--item-type spec` SHALL 只找正式規格。名稱不是單一路徑段時 SHALL 視為找不到。全部找不到時，錯誤代碼、訊息與 exit code SHALL 與變更前相同。變更前解析得到的名稱（進行中的變更、正式規格）SHALL 得到與變更前相同的對象。

已封存變更的 `--json` 輸出 SHALL 用進行中變更的同一組鍵與同樣的規則（`name` 是變更原本的名稱，不帶日期；文件內容、`deltaSpecs`、`fromDiscussions`、`restaleFrom`、`completedTasks`、`totalTasks`，以及有記錄才出現的 `branch`、`landed`、`claimed`、`fields`、`createdBy`、`createdById`、`whyExcerpt`、`startedAt`、`readyAt`），並 SHALL 另含 `archivedAs`（字串，封存名稱）、`archivedAt`（字串，metadata 記下的封存時間原樣；metadata 沒有這筆記錄時是封存名稱開頭的日期，名稱不帶日期時是空字串，與 `speclink list --archived --json` 的 `date` 相同）與有記錄才出現的 `archivedBy`（字串）。已封存的變更 SHALL NOT 輸出 `stage`。進行中的變更 SHALL NOT 輸出這三個封存鍵。

已封存變更的 `review` 與 `verify` 物件 SHALL 照封存時的記錄輸出，SHALL NOT 重新判定章是否有效：封存的文件含該關卡的工單時 SHALL 是 `state` 為 `notPassed` 的物件（帶 `--detail` 而且工單解析得成時另有 `rounds`）；否則 metadata 有章時 SHALL 是 `state` 為 `stamped` 的物件，帶章的全部欄位，帶 `--detail` 時含 `scope`；兩者皆無時 SHALL 不輸出該關卡。人眼輸出 SHALL 用進行中變更的同一種排版，內容取自已封存的文件；`--no-color` 的行為與進行中的變更相同。輸出 SHALL 不隨 `locale` 改變。這個動詞 SHALL NOT 寫入任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的結果：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到遠端的 CLI 連到沒有已封存變更讀取端點的舊版 Server 時，SHALL 以與變更前相同的訊息回報找不到。離線或認證失效時 SHALL 與現在的 `show` 相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 以封存名稱讀已封存的變更

- **WHEN** 變更 add-demo 已封存為 2026-11-30-add-demo，封存前寫入自由欄位 `archive-reason`，執行 `speclink show 2026-11-30-add-demo --json`
- **THEN** exit code 是 0；輸出的 `name` 是 `add-demo`、`archivedAs` 是 `2026-11-30-add-demo`，有 `archivedAt`、`completedTasks`、`totalTasks` 與含 `archive-reason` 的 `fields`，沒有 `stage`

#### Scenario: 沒有封存時間記錄的舊封存

- **WHEN** 已封存的 2026-11-01-old-demo 的 metadata 沒有封存時間的記錄，執行 `speclink show 2026-11-01-old-demo --json`
- **THEN** 輸出的 `archivedAt` 是 `2026-11-01`

#### Scenario: 以原本的名稱讀最新的一筆

- **WHEN** 已封存 2026-11-01-add-demo 與 2026-11-30-add-demo，沒有進行中的 add-demo，也沒有名為 add-demo 的正式規格，執行 `speclink show add-demo --json`
- **THEN** 輸出的 `archivedAs` 是 `2026-11-30-add-demo`

##### Example: 名稱解析的順序

| 進行中的變更 | 正式規格 | 已封存的變更 | 指令 | 讀到的對象 |
| --- | --- | --- | --- | --- |
| demo | 無 | 2026-11-01-demo | `show demo` | 進行中的 demo |
| 無 | demo | 2026-11-01-demo | `show demo` | 正式規格 demo |
| 無 | demo | 2026-11-01-demo | `show demo --item-type change` | 已封存的 2026-11-01-demo |
| 無 | 無 | 2026-11-01-demo | `show demo` | 已封存的 2026-11-01-demo |
| 無 | demo | 2026-11-01-demo | `show demo --item-type spec` | 正式規格 demo |
| 無 | 無 | 無 | `show demo` | 找不到，訊息與變更前相同 |

#### Scenario: 已封存變更的關卡照封存時的結局

- **WHEN** 已封存的 add-demo 審查有章、沒有帶著工單，驗證帶著未結的工單封存，執行 `speclink show add-demo --json --detail`
- **THEN** `review` 的 `state` 是 `stamped`，含章的欄位與 `scope`；`verify` 的 `state` 是 `notPassed`，沒有 `stampedAt` 與 `scope`

#### Scenario: 進行中的變更優先且沒有封存鍵

- **WHEN** 已封存 2026-11-01-demo，另有進行中的變更 demo，執行 `speclink show demo --json`
- **THEN** 輸出是進行中那一份，沒有 `archivedAs`、`archivedAt` 與 `archivedBy`，有 `stage`

#### Scenario: 找不到時訊息不變

- **WHEN** 沒有任何名為 ghost 的進行中變更、正式規格或已封存變更，執行 `speclink show ghost --json`
- **THEN** exit code 非零，stderr 是 `Item 'ghost' not found as a change or spec.`，stdout 沒有輸出

#### Scenario: 舊版 Server 沒有讀取端點

- **WHEN** 連到沒有已封存變更讀取端點的舊版 Server，執行 `speclink show 2026-11-30-add-demo --json`
- **THEN** exit code 非零，訊息與變更前相同

<!-- @trace
source: show-task-counts-and-archived
updated: 2026-11-30T13:17:39+08:00
-->

---
### Requirement: status 標示必要的文件

`speclink status --change <name> --json` 的 `artifacts` 每一項 SHALL 增列 `required`（布林值）：這份文件在流程定義的 `applyRequires` 裡，或是其中某一份文件的前置（沿流程定義的前置關係一路往回推）時 SHALL 是 `true`，否則 SHALL 是 `false`。它 SHALL 只由流程定義決定，SHALL NOT 隨文件是否已寫而改變。`required` SHALL 放在該項的 `status` 之後、`missingDeps` 之前；其他鍵、鍵的順序與 `isComplete`、`applyRequires` 的值 SHALL 不變。這是刻意的輸出變更：變更前文件項目沒有這個鍵。

人眼輸出（不帶 `--json`）SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。變更不存在時 SHALL 照既有的方式以非零 exit code 與既有的訊息結束。這個動詞只讀取，SHALL NOT 寫入任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的 `required`：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到不回報這個欄位的舊版 Server 時，文件項目 SHALL 沒有 `required`，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與現在的 `status` 相同地失敗；這是讀取，沒有 revision 衝突的情況。

#### Scenario: spec-driven 的變更標出選填的 design

- **WHEN** 對 spec-driven 的變更 add-demo 執行 `speclink status --change add-demo --json`
- **THEN** exit code 是 0；proposal、specs、tasks 三項的 `required` 是 `true`，design 的 `required` 是 `false`；每一項的鍵依序是 `id`、`outputPath`、`status`、`required`，被擋的項目最後另有 `missingDeps`

##### Example: 內建流程的 required

| 流程 | proposal | design | specs | tasks |
| --- | --- | --- | --- | --- |
| spec-driven（`applyRequires` 是 tasks；tasks 的前置是 specs，specs 的前置是 proposal） | `true` | `false` | `true` | `true` |
| no-spec-change（`applyRequires` 是 tasks；tasks 的前置是 proposal） | `true` | `false` | 沒有這份文件 | `true` |

#### Scenario: required 不隨文件狀態改變

- **WHEN** 同一個變更在寫 design 之前與之後各執行一次 `speclink status --change add-demo --json`
- **THEN** 兩次 design 的 `required` 都是 `false`，只有 `status` 從 `ready` 變成 `done`

#### Scenario: 人眼輸出不變

- **WHEN** 執行 `speclink status --change add-demo` 與 `speclink status --change add-demo --no-color`
- **THEN** 輸出與變更前逐位元相同

#### Scenario: 變更不存在

- **WHEN** 執行 `speclink status --change ghost --json`
- **THEN** exit code 非零，訊息與變更前相同，stdout 沒有 JSON

#### Scenario: 舊版 Server 不回報時鍵不出現

- **WHEN** 連到文件項目沒有 `required` 的舊版 Server，執行 `speclink status --change add-demo --json`
- **THEN** exit code 是 0，文件項目沒有 `required`，其他鍵照常

<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
### Requirement: show 與清單的詳細輸出帶待決問題數

`speclink show <change> --json` 的輸出與 `speclink list --json --detail` 的 `changes` 每一項 SHALL 在既有的鍵之外增列選填的 `openQuestions`（整數，鍵名 camelCase）：這個變更的設計文件裡還沒決定的問題數。`show` 的這個鍵 SHALL 不限 `--detail`；`list` 的這個鍵 SHALL 只在帶 `--detail` 時出現。

判定規則：

- 段落：設計文件裡第一個不在圍欄程式碼區塊與 HTML 註解裡、行首沒有空白或 tab、去掉行尾空白之後等於 `## Open Questions` 的行開始這個段落；下一個以 `## ` 開頭的行或文件結尾結束它。後面再出現的 `## Open Questions` SHALL NOT 計入。
- 計數：段落裡每一個最上層的清單項目算 1。最上層的清單項目是行首沒有任何空白或 tab，並且以 `- `、`* `、`+ ` 開頭，或以一到九位數字接 `.` 或 `)` 再接一個空白開頭的行。
- 不算的行：行首有空白或 tab 的行（巢狀的子項目與續行）；圍欄程式碼區塊裡的行（以三個以上的反引號或波浪號開頭的行開始一個區塊，下一個以同一種符號三個以上開頭的行結束它；區塊裡以 `## ` 開頭的行 SHALL NOT 結束段落）；HTML 註解裡的行（從去掉行首空白之後以 `<!--` 開頭的行起，到第一個含 `-->` 的行為止）。圍欄程式碼區塊與 HTML 註解 SHALL 從設計文件的開頭判定，不是從段落的開頭：它們裡面的 `## Open Questions` SHALL NOT 開始段落。
- 引擎 SHALL NOT 判讀清單項目的文字：寫成清單項目的「無」「None」同樣算 1。寫成一句話（不是清單項目）的「無」算 0。

出現條件：設計文件不存在、設計文件沒有 `## Open Questions` 段落，或變更的 metadata 無法解析時，`openQuestions` 這個鍵 SHALL 不出現，SHALL NOT 以 null 或 0 佔位。有這個段落而沒有任何最上層的清單項目時值 SHALL 是 0。`show` 以名稱讀到已封存的變更時 SHALL 以同一規則對封存的設計文件計數。`show` 的對象是正式規格時 SHALL NOT 輸出這個鍵。

這是刻意的輸出變更：變更前兩個輸出都沒有 `openQuestions`；變更後設計文件有這個段落的變更多出它，既有的鍵與值不變。不帶 `--detail` 的 `speclink list --json` 與兩個動詞的人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變，引擎 SHALL NOT 認得翻譯過的標題。這條需求 SHALL NOT 新增子指令或旗標；兩個動詞都不讀 stdin，成功時 exit code 為 0、JSON 印到 stdout；找不到變更時 `show` SHALL 維持既有的非 0 exit code 與 stderr 訊息。兩個動詞只讀取，SHALL NOT 建立或修改任何檔案（提案、設計、規格差異、metadata 與 `.speclink/` 底下的檔都不動）。

三種執行方式（本機專案、連到遠端的 CLI、宿主套件）對相同的資料 SHALL 輸出相同的 `openQuestions`。連到遠端的 CLI 執行 `show` 時 SHALL 以既有讀到的設計文件算出它，SHALL NOT 另外發請求；執行 `list --json --detail` 時 SHALL 以變更清單的回應取得它，SHALL NOT 對每個變更另外發一次請求。連到不提供這個欄位的舊版 Server 時，清單的這個鍵 SHALL 不出現，指令 SHALL NOT 失敗。兩個動詞不帶 revision 前置條件，SHALL NOT 產生 revision 衝突；離線或認證失效時 SHALL 與加入這個鍵之前相同地失敗。

#### Scenario: 清單的詳細輸出與 show 回報相同的問題數

- **WHEN** 變更 add-demo 的設計文件有 `## Open Questions` 段落，底下是「- 匯出要不要分頁？」與「- 權限跟誰走？」兩行，執行 `speclink list --json --detail` 與 `speclink show add-demo --json`
- **THEN** 兩者 exit code 為 0；清單裡 add-demo 這一項與 `show` 的輸出都含 `"openQuestions": 2`；兩個輸出既有的鍵與值不變

#### Scenario: 依結構計數

- **WHEN** 變更的設計文件的 `## Open Questions` 段落是下表各列的內容，執行 `speclink show <change> --json`
- **THEN** `openQuestions` 如下表

##### Example: 段落內容與問題數

| 段落內容 | `openQuestions` | 說明 |
| --- | --- | --- |
| 一句話「無。」 | 0 | 一句話不是清單項目 |
| 一句話「(none)」 | 0 | 同上 |
| 只有範本的那一行 HTML 註解 | 0 | 註解裡的行不算 |
| 「- 無。」一個清單項目 | 1 | 引擎不判讀文字 |
| 「- 甲？」底下縮排兩格的「- 甲的補充」，再一行「- 乙？」 | 2 | 巢狀的子項目不算 |
| 「1. 甲？」「2. 乙？」「3) 丙？」 | 3 | 編號清單算 |
| 「* 甲？」「+ 乙？」 | 2 | 三種項目符號都算 |
| 一行「- 甲？」，接著一個圍欄程式碼區塊，區塊裡有「- 不是問題」與「## 不是標題」，區塊之後一行「- 乙？」 | 2 | 區塊裡的行不算，也不結束段落 |
| 一行「- 甲？」，下一行是 `## Notes`，再下一行「- 不屬於這一段」 | 1 | 下一個二級標題結束段落 |
| 一行「- 甲？」，接著一個以三個波浪號開始的圍欄程式碼區塊，區塊裡有一行三個反引號、「- 不是問題」與「- 也不是」，三個波浪號結束區塊之後一行「- 乙？」 | 2 | 另一種符號不結束區塊 |
| 一行「- 甲？」，接著一行縮排兩格、以 `<!--` 開頭而沒有結尾的註解，下一行「- 註解裡」，再一行 `-->`，之後一行「- 乙？」 | 2 | 註解的起點不看行首空白 |

#### Scenario: 沒有設計文件或沒有這個段落時鍵不出現

- **WHEN** 變更 add-other 沒有設計文件，變更 add-plain 的設計文件只有 `## Context` 與 `## Decisions`，執行 `speclink list --json --detail`、`speclink show add-other --json` 與 `speclink show add-plain --json`
- **THEN** 三個輸出裡這兩個變更都沒有 `openQuestions` 這個鍵；其他鍵照常輸出

#### Scenario: 只認英文的標題，只算第一個段落

- **WHEN** 變更 a 的設計文件把標題寫成「## 待決問題」並在底下列兩個清單項目；變更 b 的設計文件有兩個 `## Open Questions` 段落，第一個有 1 個清單項目、第二個有 3 個
- **THEN** `speclink show a --json` 沒有 `openQuestions`；`speclink show b --json` 含 `"openQuestions": 1`

#### Scenario: 圍欄與註解裡的標題不開始段落

- **WHEN** 變更 a 的設計文件先在一個圍欄程式碼區塊裡寫了 `## Open Questions` 與「- 範例」，區塊之後才是 `## Open Questions` 段落，底下是「- 甲？」與「- 乙？」；變更 b 的設計文件只在圍欄程式碼區塊裡有 `## Open Questions`；變更 c 的設計文件只在 HTML 註解裡有 `## Open Questions`
- **THEN** `speclink show a --json` 含 `"openQuestions": 2`；`speclink show b --json` 與 `speclink show c --json` 沒有 `openQuestions`

#### Scenario: 縮排的標題不開始段落

- **WHEN** 變更 a 的設計文件在一個清單項目底下有一個縮排兩格的圍欄程式碼區塊，區塊裡有一行縮排兩格的 `## Open Questions` 與「- 範例」，之後才是從行首開始的 `## Open Questions` 段落，底下是「- 甲？」；變更 b 的設計文件只有一行縮排兩格的 `## Open Questions`，底下是「- 甲？」
- **THEN** `speclink show a --json` 含 `"openQuestions": 1`；`speclink show b --json` 沒有 `openQuestions`

#### Scenario: metadata 無法解析時鍵不出現

- **WHEN** 變更 broken 的 metadata 無法解析，它的設計文件的 `## Open Questions` 有 2 個清單項目，執行 `speclink list --json --detail` 與 `speclink show broken --json`
- **THEN** 兩個輸出裡 broken 都沒有 `openQuestions`；清單照舊帶 `metaError`，指令不失敗

#### Scenario: 不帶 detail 的清單與人眼輸出不變

- **WHEN** 變更 add-demo 的設計文件有 2 個待決問題，執行 `speclink list --json`、`speclink list --no-color` 與 `speclink show add-demo --no-color`
- **THEN** `list --json` 的輸出沒有 `openQuestions`；三個輸出與這條需求加入之前逐位元相同

#### Scenario: 已封存的變更與正式規格

- **WHEN** 變更 add-demo 帶著 2 個待決問題封存，之後執行 `speclink show add-demo --json` 與 `speclink show auth --item-type spec --json`
- **THEN** 前者（讀到已封存的 add-demo）含 `"openQuestions": 2`；後者沒有 `openQuestions`，與這條需求加入之前逐位元相同

#### Scenario: 輸出不隨語言改變

- **WHEN** 專案的 `locale` 分別是 `tw`、`ja`、`en` 與未設定，對同一個有 2 個待決問題的變更各執行一次 `speclink show add-demo --json`
- **THEN** 四次的輸出逐位元相同，都含 `"openQuestions": 2`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 同一份資料分別放在本機專案、一台 Server 與內嵌宿主的儲存裡，各自執行 `speclink list --json --detail` 與 `speclink show add-demo --json`（宿主經 `dispatch`）
- **THEN** 三個清單的 add-demo 都含 `"openQuestions": 2`，三個 `show` 也是；連到遠端的 CLI 執行 `show` 時發出的請求和這條需求加入之前相同

#### Scenario: 連到舊版 Server

- **WHEN** CLI 連到一台變更清單的回應沒有 `openQuestions` 的舊版 Server，執行 `speclink list --json --detail` 與 `speclink show add-demo --json`
- **THEN** 兩個指令都成功；清單的每一項都沒有 `openQuestions`，其他鍵照常輸出；`show` 以讀到的設計文件算出 `"openQuestions": 2`

#### Scenario: 找不到變更、離線與認證失效

- **WHEN** 執行 `speclink show missing --json`（沒有這個名稱）；另外在 Server 連不上、以及存取金鑰失效時各執行一次 `speclink list --json --detail`
- **THEN** 三個指令都以非 0 exit code 結束，錯誤訊息印到 stderr，訊息與 exit code 和這條需求加入之前相同；stdout 沒有 JSON

<!-- @trace
source: design-open-questions-count
updated: 2026-12-01T13:56:51+08:00
-->

---
### Requirement: 已蓋章關卡的沿用時間

`speclink show <change> --json`（帶或不帶 `--detail`）與 `speclink list --json --detail` 的 `review` 與 `verify` 物件，在章曾於合併時沿用時 SHALL 增列選填的 `carriedAt`。

- 型別為字串，值 SHALL 是 metadata 記下的原樣：RFC 3339、帶時區。
- 章沒有沿用過時 SHALL 不出現，輸出維持既有的位元級內容。
- `state` 不是 `stamped` 時 SHALL 不出現。
- `stampedAt` 與 `stampedAtTime` SHALL 維持當初蓋章的時間。
- 本機專案、連到遠端的 CLI 與宿主套件對相同的資料 SHALL 輸出相同的值；連到不回報這個欄位的舊版 Server 時 SHALL 不出現，指令 SHALL NOT 失敗。
- 人眼輸出與不帶 `--detail` 的 `speclink list --json` SHALL 維持不變；`--no-color` 與 `locale` 不影響這個鍵。

#### Scenario: 沿用過的章帶出時間

- **WHEN** demo 的審查章記有 `reviewed_carried_at: 2026-12-24T10:00:00+08:00`，執行 `speclink show demo --json`
- **THEN** `review` 含 `"carriedAt": "2026-12-24T10:00:00+08:00"`，`stampedAt` 仍是當初蓋章的日期

#### Scenario: 沒有沿用過的章不變

- **WHEN** 章沒有沿用記錄，執行 `speclink show demo --json --detail`
- **THEN** `review` 沒有 `carriedAt`，輸出與新增這條需求前逐位元相同

#### Scenario: 舊版 Server 沒有這個欄位

- **WHEN** 連到不回報 `carriedAt` 的舊版 Server，執行 `speclink show demo --json`
- **THEN** exit code 是 0，`review` 沒有 `carriedAt`，其他鍵照常

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: 遠端封存的旗標

在連到遠端的 checkout 執行 `speclink archive <change>` 時，`--skip-specs`、`--no-validate`、`--mark-tasks-complete` SHALL 由 Server 的引擎照做，效果和本機專案相同：

| 旗標 | 效果 |
| --- | --- |
| `--skip-specs` | 封存變更，正式規格不變 |
| `--no-validate` | 略過封存前的結構檢查；合併檢查照舊 |
| `--mark-tasks-complete` | 先把任務清單全部勾選，再封存 |

- 成功時 exit code SHALL 是 0，stdout SHALL 和本機專案的同一個指令相同；帶與不帶 `--no-color` 都一樣。唯一的例外是「動詞人眼輸出的兩模式同形」分歧清單第 6 項的本機備份行：遠端 SHALL 沒有這一行。
- 引擎或宿主的執行前掛鉤拒絕時，exit code SHALL 是 1，原因 SHALL 原文印到 stderr，Server 的儲存 SHALL 沒有任何寫入。
- Server 的握手回應沒有宣告支援封存旗標，而指令帶了三個旗標中的任何一個時，指令 SHALL 以 exit code 1 結束，stderr 點名帶了哪些旗標並說明這台 Server 不支援，stdout 是空的，SHALL NOT 送出封存請求。
- 沒有帶這三個旗標時，指令的輸出、exit code 與結果 SHALL 和之前逐位元相同，不論 Server 有沒有宣告。
- 無法連線與登入失效的行為 SHALL 和其他遠端寫入動詞相同：exit code 1，原因印到 stderr，沒有寫入。
- 封存 SHALL 沒有 `--json` 形式；輸出的文字 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

#### Scenario: 遠端帶 --skip-specs 封存

- **WHEN** Server 宣告支援封存旗標，變更 demo 的任務全部完成、有一份修改規格 auth 的 delta，在連到遠端的 checkout 執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 0；demo 在 Server 的封存區；Server 上規格 auth 的內容逐位元不變

#### Scenario: 遠端帶 --mark-tasks-complete 封存

- **WHEN** 變更 demo 有 3 個任務、1 個已勾，在連到遠端的 checkout 執行 `speclink archive demo --mark-tasks-complete -y`
- **THEN** exit code 是 0；封存後的任務清單 3 個任務都是已勾

#### Scenario: 遠端帶 --no-validate 仍受合併檢查

- **WHEN** 變更 demo 的 delta 用 MODIFIED 改一條正式規格沒有的需求，在連到遠端的 checkout 執行 `speclink archive demo --no-validate -y`
- **THEN** exit code 是 1；stderr 和本機專案執行同一個指令相同；Server 的儲存沒有寫入

#### Scenario: Server 太舊時不誤封存

- **WHEN** Server 的握手回應沒有宣告支援封存旗標，執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 1；stdout 是空的；stderr 含 `--skip-specs` 並說明這台 Server 不支援；Server 沒有收到封存請求

#### Scenario: Server 太舊但沒有帶旗標

- **WHEN** Server 的握手回應沒有宣告支援封存旗標，執行 `speclink archive demo -y`
- **THEN** 封存照常執行，stdout 與 exit code 和之前逐位元相同

#### Scenario: 宿主拒絕跳過檢查

- **WHEN** 宿主的執行前掛鉤在 `skipSpecs` 是 true 時拒絕封存、原因是「封存要套用規格」，執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 1；stderr 含「封存要套用規格」；demo 仍在進行中的清單裡

#### Scenario: 遠端的結構檢查不通過時印出原因

- **WHEN** 變更 demo 的任務全部完成、結構檢查不通過，在連到遠端的 checkout 執行 `speclink archive demo -y`，再執行 `speclink archive demo --no-validate -y`
- **THEN** 前者的 exit code 是 1，stderr 和本機專案執行同一個指令相同（文件路徑的本機資料夾除外），列出每一條錯誤；後者的 exit code 是 0，demo 在 Server 的封存區

<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
### Requirement: 遠端變更的排列順序和本機相同

在連到遠端的 checkout 列出多個變更時，順序 SHALL 和內容、修改時間與建立時間都相同的本機專案一致：

- `speclink list`、`speclink list --sort <值>` 的人眼輸出與 `--json` 的 `changes`：依 `--sort` 的值，沒有帶時依最近修改。
- `speclink validate` 一次驗多個變更的人眼輸出與 `--json`：依最近修改。
- 沒有寫變更名稱、而有多個變更可選時的錯誤訊息：依最近修改列出名稱。

修改時間 SHALL 是 Server 的儲存回報的時間，比較到整秒；時間相同時 SHALL 依名稱排序。`--sort` 的值不是 `name`、`created` 或 `modified` 時 SHALL 當成 `modified`，和本機相同。除了順序，這些輸出的文字、`--json` 的欄位、`--no-color` 的行為與 exit code SHALL 不變。

Server 太舊、沒有回報修改時間時，依最近修改的清單 SHALL 依名稱排序，指令 SHALL 照常以 0 結束。這些指令送出的請求 SHALL 不變。

#### Scenario: 預設依最近修改

- **WHEN** Server 上 a 於 10:00 修改、b 於 12:00 修改，執行 `speclink list --json`
- **THEN** exit code 是 0；`changes` 的順序是 b、a

#### Scenario: 依建立時間

- **WHEN** a 比 b 晚一天建立，但 b 比較晚修改，執行 `speclink list --sort created`
- **THEN** a 列在 b 前面

#### Scenario: 驗多個變更

- **WHEN** Server 上 a 於 10:00 修改、b 於 12:00 修改，兩者都有效，執行 `speclink validate --changes --json`
- **THEN** exit code 是 0；結果的順序是 b、a

#### Scenario: Server 沒有回報修改時間

- **WHEN** Server 回傳的 a 與 b 都沒有 `modifiedAt`，執行 `speclink list`
- **THEN** exit code 是 0；順序是 a、b；stderr 沒有內容

<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->

---
### Requirement: 遠端沒有指定變更時的失敗和本機相同

在連到遠端的 checkout 執行 `artifact cat`、`new artifact`、`task done`、`task undone` 時，沒有寫變更名稱，結果 SHALL 依 Server 上進行中的變更決定，並和本機專案執行同一個指令相同：

| 進行中的變更 | 結果 |
| --- | --- |
| 沒有 | exit code 1；stderr 是 `Error: No active changes. Create one with: speclink new change <name>`；stdout 是空的 |
| 正好一個 | 用它，和寫了名稱相同 |
| 兩個以上 | exit code 1；stderr 列出全部名稱並請使用者指定；stdout 是空的 |

沒有選到變更的兩種結果 SHALL NOT 送出讀取文件或寫入的請求，帶 `--json` 時相同。以前沒有進行中的變更時，這四個動詞在遠端把那一行印到 stdout 並以 0 結束，什麼都沒做；呼叫端會把它當成文件的內容或成功的結果。

沒有寫變更名稱、文件種類也寫錯時，`artifact cat` 與 `new artifact` SHALL 先決定變更、再檢查種類，和本機專案相同：沒有進行中的變更時，錯誤是上表的第一列。`new artifact spec` 沒有寫 capability 的名稱時，錯誤文字 SHALL 和本機專案相同。

`status`、`analyze`、`instructions`、`drift` SHALL 維持不變：沒有進行中的變更時，兩種模式都把那一行印到 stdout 並以 0 結束。

#### Scenario: 沒有進行中的變更時讀取文件

- **WHEN** Server 上沒有進行中的變更，執行 `speclink artifact cat proposal`
- **THEN** exit code 是 1；stdout 是空的；stderr 和本機專案沒有變更時相同

#### Scenario: 沒有進行中的變更時寫入與勾任務

- **WHEN** Server 上沒有進行中的變更，分別執行 `speclink new artifact proposal --stdin`、`speclink task done 1`、`speclink task undone 1 --json`
- **THEN** 三者的 exit code 都是 1，stdout 都是空的，stderr 都和本機專案相同；Server 沒有收到寫入的請求

#### Scenario: 種類也寫錯

- **WHEN** Server 上沒有進行中的變更，執行 `speclink artifact cat notes`
- **THEN** exit code 是 1；stderr 是 `Error: No active changes. Create one with: speclink new change <name>`，和本機專案相同

#### Scenario: 沒有寫 capability 的名稱

- **WHEN** Server 上正好有一個進行中的變更，執行 `speclink new artifact spec`
- **THEN** exit code 是 1；stderr 以 `Error: Capability name is required for spec type.` 開頭，和本機專案相同

#### Scenario: 查詢動詞維持一行提示

- **WHEN** Server 上沒有進行中的變更，執行 `speclink status`
- **THEN** exit code 是 0；stdout 是 `No active changes. Create one with: speclink new change <name>`

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->