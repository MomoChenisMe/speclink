# client-protocol Specification

## Purpose

client 與 server 之間 wire contract 的定義：以 Rust protocol 型別為唯一正典（JSON Schema 是匯出）、標準 error reason registry，以及變更清單、已封存清單、討論、封存結果與品質關卡工單等 payload 的欄位形狀。本 capability 保證 binding handshake 為前置且 fail closed，所有呼叫走 typed client——不留 raw JSON 旁路。

## Requirements

### Requirement: protocol 型別是 wire contract 的唯一定義

Client Protocol 的 Command、Query、Context 請求與回應 SHALL 以 typed DTO 定義（序列化欄位 camelCase），Rust 型別為正典並 SHALL 可匯出 JSON Schema；API version SHALL 為 protocol 常數並隨請求與 handshake 回應攜帶。client 與未來 server SHALL 消費同一份型別，SHALL NOT 各自以 raw JSON 重組 wire payload。

#### Scenario: DTO 可匯出 schema 且序列化穩定

- **WHEN** 對 protocol 的 command 與 query DTO 執行 JSON Schema 匯出與序列化往返測試
- **THEN** 匯出成功且欄位皆為 camelCase；反序列化回相同值


<!-- @trace
source: protocol-typed-client
updated: 2026-07-13
code:
  - Cargo.lock
  - Cargo.toml
  - crates/speclink-cli/Cargo.toml
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/doc_verbs.rs
  - crates/speclink-cli/tests/no_raw_wire_json.rs
  - crates/speclink-cli/tests/remote_handshake_gate.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/Cargo.toml
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/context.rs
  - crates/speclink-protocol/src/error.rs
  - crates/speclink-protocol/src/events.rs
  - crates/speclink-protocol/src/lib.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/client_errors.rs
  - crates/speclink-remote/tests/handshake.rs
  - crates/speclink-remote/tests/typed_client.rs
-->

---
### Requirement: 標準 error reason registry

protocol 的錯誤回應 SHALL 為 status、reason、message 三元組；reason SHALL 屬封閉 registry：not_found、permission_denied、revision_conflict、invalid_argument、invalid_config、refused、unavailable、internal。typed client SHALL 把 reason 對映到 CLI 既有錯誤訊息，同一 reason 的訊息文字 SHALL 與現行 remote error translation 逐位元一致；未知 reason SHALL 對映為一般錯誤而非崩潰。

#### Scenario: reason 對映沿用現行訊息

- **WHEN** stub server 對某動詞回 revision_conflict 的錯誤回應
- **THEN** CLI 以非零 exit code 結束且 stderr 訊息與現行 409 情境的訊息逐位元一致

#### Scenario: 未知 reason 不崩潰

- **WHEN** stub server 回傳 registry 之外的 reason 字串
- **THEN** client 以一般錯誤處理並保留 message 供顯示，不 panic


<!-- @trace
source: protocol-typed-client
updated: 2026-07-13
code:
  - Cargo.lock
  - Cargo.toml
  - crates/speclink-cli/Cargo.toml
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/doc_verbs.rs
  - crates/speclink-cli/tests/no_raw_wire_json.rs
  - crates/speclink-cli/tests/remote_handshake_gate.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/Cargo.toml
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/context.rs
  - crates/speclink-protocol/src/error.rs
  - crates/speclink-protocol/src/events.rs
  - crates/speclink-protocol/src/lib.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/client_errors.rs
  - crates/speclink-remote/tests/handshake.rs
  - crates/speclink-remote/tests/typed_client.rs
-->

---
### Requirement: binding handshake 前置且 fail closed

typed client SHALL 提供 binding handshake：回應含 actor、project、repo、apiVersion、engineVersion 與 capabilities（含 events 的 transports 與 polling 宣告）。API version 不相容、binding 缺失、無權限或多義時 handshake SHALL 以帶原因的錯誤拒絕，SHALL NOT 自動選擇候選；handshake 失敗時 SHALL NOT 進入動詞流程。events 宣告 SHALL 解析為型別保存；本能力 SHALL NOT 建立 SSE 或 WebSocket 連線。

#### Scenario: version 不相容即停

- **WHEN** stub server 的 handshake 回應宣告不相容的 apiVersion
- **THEN** client 回帶版本原因的拒絕；後續動詞請求不被送出

#### Scenario: capabilities 宣告解析保存

- **WHEN** handshake 回應宣告 sse 與 polling 兩種更新方式
- **THEN** client 的 capabilities 型別含該宣告內容；不建立任何事件連線


<!-- @trace
source: protocol-typed-client
updated: 2026-07-13
code:
  - Cargo.lock
  - Cargo.toml
  - crates/speclink-cli/Cargo.toml
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/doc_verbs.rs
  - crates/speclink-cli/tests/no_raw_wire_json.rs
  - crates/speclink-cli/tests/remote_handshake_gate.rs
  - crates/speclink-cli/tests/remote_read_path.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/Cargo.toml
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/context.rs
  - crates/speclink-protocol/src/error.rs
  - crates/speclink-protocol/src/events.rs
  - crates/speclink-protocol/src/lib.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/client_errors.rs
  - crates/speclink-remote/tests/handshake.rs
  - crates/speclink-remote/tests/typed_client.rs
-->

---
### Requirement: typed client 全面取代 raw JSON 旁路

speclink-remote 與 CLI remote 攔截層的 wire payload 處理 SHALL 全數經 protocol DTO；SHALL NOT 殘留以通用 JSON 值重組回應的路徑。ETag 與 If-Match SHALL 以型別攜帶：帶 If-Match 的寫入在 revision 不符時 SHALL 得到 revision_conflict。remote 模式全部現行動詞的人眼輸出、--json 輸出與 exit code SHALL 與重構前逐位元一致。

#### Scenario: 寫入攜 If-Match 且衝突可辨

- **WHEN** typed client 以既知 ETag 執行寫入動詞而 stub server 判定 revision 已前進
- **THEN** 請求標頭含 If-Match；client 收到 revision_conflict reason 並對映現行衝突訊息

#### Scenario: remote 輸出凍結

- **WHEN** 執行 `crates/adapters/speclink-cli/tests/remote_read_path.rs` 對 stub server 與 fs 模式雙跑同一動詞的全部對照情境
- **THEN** remote 與 fs 模式的 `--json` 欄位形狀（key 集合）一致，全部對照情境全綠


<!-- @trace
source: stale-verification-vehicles
updated: 2026-07-27
code:
  - docs/implementation-refactor-roadmap.zh-TW.md
-->

---
### Requirement: 變更清單的審查狀態欄位

desktop 協定的 change 清單項 SHALL 增列 `reviewStatus` 欄位（字串 enum：`"none"`／`"inReview"`／`"reviewed"`／`"reviewedStale"`），且於章存在時附 `reviewedAt`（字串）與 `reviewedBy`（字串）。狀態判定：工單存在 → `inReview`；章存在且任務錨與內容指紋錨皆相符 → `reviewed`；章存在而任一錨不符 → `reviewedStale`；皆無 → `none`。凍結度重算 SHALL 於有工作樹的 client 端執行。內容指紋錨的檔案現值 SHALL 逐 change 解析讀取根：該 change 有 worktree 映射時讀該 worktree 副本的檔案，無映射時讀主 checkout——與同一清單項的任務錨同源，SHALL NOT 出現任務錨取自 worktree、指紋錨取自主 checkout 的劈半。scope 檔於解析後的根下不存在時維持「缺檔即不符 → Stale」語意。CLI `speclink list --json` SHALL NOT 包含上述任何欄位（相容性釘住歸 review-station 規格）。

#### Scenario: 四態判定

- **WHEN** desktop 載入變更清單
- **THEN** 每個 change 項含 `reviewStatus`，其值依「工單存在／章存在／雙錨相符」的組合為四態之一

##### Example: 章在但指紋不符

- **GIVEN** 某 change 的 metadata 含全套 reviewed 欄位，且 `reviewed_scope` 中一個檔的現值雜湊與記錄不符
- **WHEN** desktop 取得該 change 的清單項
- **THEN** `reviewStatus` 為 `"reviewedStale"`，`reviewedAt`／`reviewedBy` 仍存在

#### Scenario: 審查中的清單項

- **WHEN** 某 change 有 review.md 而無章
- **THEN** 清單項 `reviewStatus` 為 `"inReview"`，無 `reviewedAt`／`reviewedBy`

#### Scenario: worktree 中蓋章的凍結度以 worktree 現值判定

- **WHEN** 某 change 有 worktree 映射，`reviewed_scope` 各檔於 worktree 副本內的現值雜湊與記錄相符，主 checkout 的同名檔仍為蓋章前舊內容
- **THEN** 清單項 `reviewStatus` 為 `"reviewed"`

##### Example: worktree 內蓋章後又改檔才轉 stale

- **GIVEN** change fix-auth 有 worktree 映射，蓋章時 `reviewed_scope` 記錄 src/auth.rs 的雜湊；主 checkout 的 src/auth.rs 為未實作的舊內容
- **WHEN** worktree 副本的 src/auth.rs 與蓋章時一致 → 清單項判定；其後於 worktree 內再修改該檔 → 再次判定
- **THEN** 前者 `reviewStatus` 為 `"reviewed"`，後者為 `"reviewedStale"`


<!-- @trace
source: worktree-data-routing
updated: 2026-08-05
-->

---
### Requirement: 已封存清單的審查結局欄位

desktop 協定的已封存清單項 SHALL 增列 `reviewStatus`（字串 enum：`"none"`／`"reviewed"`／`"reviewedNotPassed"`）：封存目錄含審查工單 → `reviewedNotPassed`；否則含章 → `reviewed`；皆無 → `none`。工單與章並存時（蓋章後重開工單，再帶著未結的工單封存）SHALL 讀作 `reviewedNotPassed`：重開的工單取代了舊章，順序與進行中變更的判定相同。這是刻意變更：先前工單與章並存的封存項讀作 `reviewed`；其餘封存項的值不變。已經存進本機快取的結局 SHALL 依這個順序重新判定。已封存側 SHALL NOT 做凍結度重算（封存即定格）。

#### Scenario: 化石工單的封存項

- **WHEN** desktop 載入已封存清單且某項的封存目錄含 review.md 而 metadata 無 reviewed 欄位
- **THEN** 該項 `reviewStatus` 為 `"reviewedNotPassed"`

#### Scenario: 工單與章並存的封存項

- **WHEN** desktop 載入已封存清單且某項的封存目錄含 review.md，metadata 也有 reviewed 欄位
- **THEN** 該項 `reviewStatus` 為 `"reviewedNotPassed"`

#### Scenario: 只有章的封存項

- **WHEN** desktop 載入已封存清單且某項的封存目錄沒有 review.md 而 metadata 有 reviewed 欄位
- **THEN** 該項 `reviewStatus` 為 `"reviewed"`


<!-- @trace
source: station-status-and-landing
updated: 2026-11-13T09:30:51+08:00
-->

---
### Requirement: 變更清單的驗證狀態欄位

desktop 協定的 change 清單項 SHALL 增列 `verifyStatus`（字串 enum：`"none"`／`"inVerify"`／`"verified"`／`"verifiedStale"`），章存在時附 `verifiedAt`／`verifiedBy`（字串）。判定規則與審查狀態同構：工單存在 → `inVerify`；章在且雙錨相符 → `verified`；章在而任一錨不符 → `verifiedStale`；皆無 → `none`。CLI `speclink list --json` SHALL NOT 包含上述欄位。

#### Scenario: 驗證四態判定

- **WHEN** desktop 載入變更清單
- **THEN** 每個 change 項含 `verifyStatus`，其值依「工單存在／章存在／雙錨相符」為四態之一，與 `reviewStatus` 各自獨立判定

##### Example: 兩站狀態獨立

- **GIVEN** 某 change 有審查章（雙錨相符）且存在未結驗證工單
- **WHEN** desktop 取得該 change 的清單項
- **THEN** `reviewStatus` 為 `"reviewed"` 且 `verifyStatus` 為 `"inVerify"`

<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 已封存清單的驗證結局欄位

desktop 協定的已封存清單項 SHALL 增列 `verifyStatus`（`"none"`／`"verified"`／`"verifiedNotPassed"`）：封存目錄含驗證工單 → `verifiedNotPassed`；否則含驗證章 → `verified`；皆無 → `none`。工單與章並存時 SHALL 讀作 `verifiedNotPassed`，理由與順序同審查結局。這是刻意變更：先前工單與章並存的封存項讀作 `verified`；其餘封存項的值不變。已經存進本機快取的結局 SHALL 依這個順序重新判定。已封存側不重算凍結度。

#### Scenario: 化石驗證工單的封存項

- **WHEN** desktop 載入已封存清單且某項封存目錄含 verify.md 而 metadata 無 verified 欄位
- **THEN** 該項 `verifyStatus` 為 `"verifiedNotPassed"`

#### Scenario: 驗證工單與章並存的封存項

- **WHEN** desktop 載入已封存清單且某項封存目錄含 verify.md，metadata 也有 verified 欄位
- **THEN** 該項 `verifyStatus` 為 `"verifiedNotPassed"`


<!-- @trace
source: station-status-and-landing
updated: 2026-11-13T09:30:51+08:00
-->

---
### Requirement: 討論資訊 payload 增選填 kind 欄位

討論列表與單筆讀取的 payload(CLI --json、server 讀取路徑與型別化 client 共用同一 wire contract)SHALL 增選填欄位 kind(字串,目前唯一合法值 improve):記錄有 kind 時 SHALL 曝露、無 kind 時 SHALL 省略該鍵,既有 payload 形狀 SHALL 逐位元不變。欄位名 SHALL 為 camelCase 的 kind。本欄位為唯讀資訊,SHALL NOT 改變 remote 路徑既有的離線、認證失效與 revision 行為。

#### Scenario: 改進討論經讀取路徑曝露 kind

- **WHEN** 對 kind 為 improve 的討論執行討論列表或單筆讀取(本地 --json 或經 server 讀取路徑)
- **THEN** payload 含 kind 欄位且值為 improve

#### Scenario: 一般討論 payload 形狀不變

- **WHEN** 對無 kind 欄位的既有討論執行討論列表或單筆讀取
- **THEN** payload 不含 kind 鍵,形狀與本欄位引入前逐位元一致

<!-- @trace
source: add-improve-flow
updated: 2026-08-07
-->

---
### Requirement: 封存回應的完整結果欄位

封存端點的回應 payload SHALL 增列下列欄位（camelCase，皆帶序列化預設值以向後相容）：datedName（字串，選填——封存目的地的 dated 名稱）、specs 清單各項的 added／modified／removed／renamed（整數，預設 0）、snapshotCreated（布林，選填）、archivedDiscussions（物件清單，各項含 slug 與 file 字串，預設空清單）、evidenceRecorded（布林，選填）。datedName 是新舊 server 的哨兵欄位：讀取方 SHALL 以其在場與否判定回應是否攜帶完整封存結果。

#### Scenario: 缺新欄位的回應可反序列化

- **WHEN** 以不含任何新欄位的既有形狀 JSON（僅 specs 清單）反序列化封存回應
- **THEN** 反序列化成功，datedName 缺席、各計數為 0、archivedDiscussions 為空清單——與既有 server 的回應相容

#### Scenario: 新 server 回應攜帶完整結果

- **WHEN** 新版 server 完成一筆會改動規格與封存來源討論的封存
- **THEN** 回應含 datedName、各 capability 的四項計數、archivedDiscussions 清單與 evidenceRecorded

<!-- @trace
source: cli-render-unification
updated: 2026-08-08
-->

---
### Requirement: 開工標記移除回應的移除旗標

開工標記移除端點 SHALL 有具名回應型別，攜帶 removed 欄位（布林，帶序列化預設值 true）——區分實際移除與「本來就沒開工」的冪等 no-op，兩者的人眼輸出是不同的行。缺席讀作 true：既有 server 的裸確認回應對呼叫端一律代表已移除，語意不變，因此不需哨兵欄位。

#### Scenario: 缺欄位的移除回應可反序列化

- **WHEN** 以空物件反序列化開工標記移除回應
- **THEN** 反序列化成功且 removed 為 true——與既有 server 的裸確認回應同義

#### Scenario: 冪等 no-op 可辨識

- **WHEN** 以 removed 為 false 的 JSON 反序列化開工標記移除回應
- **THEN** removed 讀出 false，呼叫端得以印出「本來就沒開工」的行

<!-- @trace
source: cli-render-unification
updated: 2026-08-08
-->

---
### Requirement: 工單回應的原文欄位

review 與 verify 兩站共用的工單讀取回應 SHALL 增列 content 欄位（字串，選填，帶序列化預設值）攜帶工單文件原文全文。content 是工單人眼輸出的哨兵欄位：讀取方 SHALL 以其在場與否判定 server 新舊，缺席時 SHALL 退回既有的結構化摘要呈現。

<!-- @trace
source: cli-render-unification
updated: 2026-08-08
-->

---
### Requirement: 討論結論回應的重收清單

討論結論端點 SHALL 有具名回應型別，攜帶 restaleFlagged 欄位（字串清單，帶序列化預設值）——re-conclude 打回重收的變更名。空清單即「無變更被打回」，與既有 server 不回報此事實時的讀取結果相同，因此不需哨兵欄位。

#### Scenario: 缺欄位的結論回應可反序列化

- **WHEN** 以空物件反序列化討論結論回應
- **THEN** 反序列化成功且 restaleFlagged 為空清單

#### Scenario: 結論回應攜帶被打回的變更名

- **WHEN** 以含 restaleFlagged 兩筆變更名的 JSON 反序列化討論結論回應
- **THEN** 兩筆變更名依序讀出

#### Scenario: 缺 content 的工單回應可反序列化

- **WHEN** 以不含 content 的既有形狀 JSON 反序列化工單讀取回應
- **THEN** 反序列化成功且 content 缺席——與既有 server 的回應相容

#### Scenario: 新 server 工單回應攜帶原文

- **WHEN** 新版 server 回應一筆存在工單的變更的工單讀取請求
- **THEN** content 等於 store 中工單文件的原文全文，結構化欄位（rounds、lastRound）同時照舊在場

<!-- @trace
source: cli-render-unification
updated: 2026-08-08
-->

---
### Requirement: 變更清單的寫碼進度欄位

desktop 協定的 change 清單項 SHALL 增列 `codeTotal`/`codeComplete`/`codeRemaining` 三欄(寫碼任務的總數/完成數/剩餘數;`[M]` 手動測試任務不計),計數 SHALL 取自引擎任務雙組計數的同一入口——與品質關卡守門及失效判定的任務錨同源,SHALL NOT 於呈現層另行過濾。欄位命名 SHALL 與 instructions apply payload 的寫碼進度欄位一致。CLI `speclink list --json` SHALL NOT 包含此三欄;remote 變更摘要 payload SHALL NOT 增列(待手測標示為 local-only,沿審查狀態欄位的先例)。

#### Scenario: 清單項帶寫碼進度

- **WHEN** desktop 載入變更清單且某 change 有 9 個已勾寫碼任務與 1 個未勾 `[M]` 任務
- **THEN** 該清單項含 codeTotal=9、codeComplete=9、codeRemaining=0,既有欄位(completedTasks=9、totalTasks=10 等)不變

#### Scenario: CLI 清單不含寫碼進度欄位

- **WHEN** 執行 speclink list --json
- **THEN** change 項不含 codeTotal/codeComplete/codeRemaining,輸出與本需求引入前逐位元一致


<!-- @trace
source: quality-gate-wording-in-specs
updated: 2026-10-21T22:05:05+08:00
-->

---
### Requirement: 已封存清單的呈現輔助欄位

desktop 協定的已封存清單項 SHALL 增列兩個選填欄位：`whyExcerpt`（字串——封存目錄 proposal.md 的 Why 區段首個非空行）與 `created`（字串 YYYY-MM-DD——封存目錄 metadata 的建立日期）。任一欄位的來源不可讀或缺席（proposal.md 不存在、無 Why 區段、metadata 無建立日期）時該欄位 SHALL 缺席（不序列化），SHALL NOT 以空字串或 null 佔位，清單其餘欄位照常回傳。兩欄位 SHALL 由清單載入一次帶出，SHALL NOT 要求前端逐項讀取封存文件。

#### Scenario: 封存項帶 Why 首句與建立日期

- **WHEN** desktop 載入已封存清單且某項的封存目錄含有 Why 區段的 proposal.md 與含建立日期的 metadata
- **THEN** 該項 `whyExcerpt` 為 Why 區段首個非空行、`created` 為該建立日期

#### Scenario: 來源缺席時欄位缺席

- **WHEN** desktop 載入已封存清單且某項的封存目錄無 proposal.md、metadata 無建立日期
- **THEN** 該項無 `whyExcerpt` 與 `created` 鍵，日期、名稱、任務數等既有欄位照常存在

<!-- @trace
source: desktop-archived-parity
updated: 2026-08-11
-->

---
### Requirement: 變更清單的建立者與來源討論欄位

ChangeSummary SHALL 增三個選填欄位（皆 camelCase、serde default）：createdBy SHALL 為 meta 的 created_by（缺席即省略）；created SHALL 為 meta 的 created 日期（缺席即省略）；fromDiscussions SHALL 為 meta 的 from_discussion 鏈（空清單即省略）。舊 server 不送這些欄位時，client 清單消費端 SHALL 以缺席容錯（頭像圓標與來源討論標記不顯示），SHALL NOT 偽造預設值。

#### Scenario: 清單欄位序列化與缺席省略

- **WHEN** 序列化一筆 meta 含 created_by、created 與 from_discussion 的 ChangeSummary，再序列化一筆三者皆缺的
- **THEN** 前者的 JSON 含 createdBy、created 與 fromDiscussions 三鍵；後者三鍵皆不出現；反序列化無此三鍵的舊 payload 不失敗

<!-- @trace
source: remote-read-parity
updated: 2026-08-26
-->

---
### Requirement: 單 change 讀取回應的 meta 歸屬欄位

ChangeStatus SHALL 增四個選填欄位（皆 camelCase、serde default、缺席即省略）：createdBy、createdWith、startedAt、startedBy，值各為 change meta 的 created_by、created_with、started_at、started_by。舊 server 不送時 client 的詳情呈現 SHALL 維持對應列缺席，SHALL NOT 偽造預設值。

#### Scenario: 歸屬欄位序列化與缺席省略

- **WHEN** 序列化一筆 meta 四欄俱全的 ChangeStatus，再序列化一筆四欄皆缺的
- **THEN** 前者 JSON 含 createdBy、createdWith、startedAt、startedBy 四鍵；後者四鍵皆不出現；反序列化無此四鍵的舊 payload 不失敗

<!-- @trace
source: remote-read-parity
updated: 2026-08-26
-->

---
### Requirement: 討論資訊 payload 增選填 promotedTo 欄位

DiscussionInfo SHALL 增選填 promotedTo 欄位（camelCase、serde default、空清單即省略），值為該討論已轉出／已併入的 change 名稱清單，順序沿 frontmatter promoted_to 的累加順序。引擎的討論輸出（`discuss list --json` 的每一項與 `discuss show --json` 的 `info`）SHALL 以同名的 `promotedTo` 鍵帶出同一份清單；線上格式的值與順序 SHALL 與它相同。舊 server 不送時 client SHALL 以空清單容錯，SHALL NOT 據此推論討論未轉出以外的狀態。

#### Scenario: promotedTo 序列化與缺席容錯

- **WHEN** 序列化一筆 promotedTo 含兩個 change 名的 DiscussionInfo，再序列化一筆空清單的
- **THEN** 前者 JSON 含 promotedTo 且順序保持；後者無 promotedTo 鍵；反序列化無此鍵的舊 payload 不失敗且值為空清單

#### Scenario: 線上格式與動詞輸出同值

- **WHEN** 討論 two 依序轉出 add-two 與 add-three，分別讀取討論清單的回應，以及連到同一台 Server 執行 `speclink discuss list --json`
- **THEN** 兩邊 two 的 `promotedTo` 都是 `["add-two", "add-three"]`


<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 討論資訊 payload 增選填 concluded 欄位

DiscussionInfo SHALL 增選填 concluded 欄位（camelCase、serde default、缺席即未知），值為該討論的 Conclusion 段是否已寫入內文（scaffold 佔位註解不算內文）。此欄位由 server 於 route 邊緣組裝；引擎側 DiscussionInfo 結構 SHALL NOT 因此欄位改動（引擎明訂結論判定不進列表結構以保 CLI JSON 逐位元不變）。序列化時缺席值 SHALL 省略鍵；組裝端 SHALL 對每筆討論恆填 true 或 false。舊 server 不送時 client SHALL 視為未知，SHALL NOT 把缺席當成 false、SHALL NOT 據此推論結論狀態。

#### Scenario: concluded 序列化與缺席容錯

- **WHEN** 序列化一筆 concluded 為 true 與一筆 concluded 為 false 的 DiscussionInfo，再反序列化一筆無 concluded 鍵的舊 payload
- **THEN** 前兩者 JSON 分別含 concluded: true 與 concluded: false；後者反序列化不失敗且值為未知（缺席），再序列化時無 concluded 鍵

<!-- @trace
source: conclusion-gated-discussion-archive
updated: 2026-09-01
-->

---
### Requirement: 討論搜尋回應 payload

protocol SHALL 以 Rust 型別定義討論搜尋回應（JSON Schema 為匯出）：頂層 hits 陣列，每筆含與討論資訊 payload 相同的欄位（slug、topic、status、rounds、created、createdBy 選填、kind 選填、promotedTo、concluded 選填、path、archived）加 matches 陣列；每個 match 含 kind、where、text 三個字串欄位，kind 值為 topic、slug、ruled-out、decision、rejected、deferred 之一，where 值為 frontmatter、round-N 或 conclusion。欄位一律 camelCase。typed client SHALL 提供搜尋方法，以關鍵字清單組成空白分隔的 q 呼叫 GET /discussions/search，回應反序列化為 typed 型別，SHALL NOT 走 raw JSON 旁路。既有討論資訊 payload 與清單回應的欄位 SHALL 逐位元不變；詳情回應除「討論詳情回應的分刀 payload」增列的 `cuts` 外 SHALL 逐位元不變。

#### Scenario: typed client 讀取搜尋回應

- **WHEN** typed client 以關鍵字 golden 與 sse 呼叫搜尋方法，server 回一筆命中（matches 含 kind 為 deferred、where 為 conclusion 的項目）
- **THEN** 請求路徑為 /discussions/search 且 q 為 `golden sse`；回應反序列化成功，該筆的 slug、archived 與 matches 三欄位值與 JSON 一致，缺席的 createdBy 與 kind 為 None

#### Scenario: 選填欄位缺席時仍可反序列化

- **WHEN** server 回應的命中項目缺 createdBy、kind、concluded 三個鍵，promotedTo 為空陣列
- **THEN** typed client 反序列化成功，三個選填欄位為 None、promotedTo 為空清單，不報錯


<!-- @trace
source: discussion-cuts-from-engine
updated: 2026-11-04T09:58:38+08:00
-->

---
### Requirement: 討論結論請求與回應攜帶保留旗標

討論結論端點的請求型別 SHALL 增選填 hold 欄位（camelCase 布林、serde default、缺席即 false、值為 false 時不序列化）——true 表示結論後記錄保留在途、不隨轉出變更封存。回應型別 SHALL 增 held 欄位（camelCase 布林、serde default、值為 false 時不序列化）——本次寫入後記錄是否帶保留旗標；缺席與 false 的讀取結果相同，與舊 server 不回報此事實時一致，不需哨兵欄位。既有 restaleFlagged 與 autoArchived 欄位的語意 SHALL 維持不變。

#### Scenario: 請求的 hold 缺席即 false 且 false 不出鍵

- **WHEN** 以只含 content 的 JSON 反序列化討論結論請求；再序列化一筆 hold 為 false 與一筆 hold 為 true 的請求
- **THEN** 前者 hold 讀為 false；後兩者的 JSON 分別無 hold 鍵、含 hold: true

#### Scenario: 回應的 held 缺席容錯與 true 出鍵

- **WHEN** 以空物件反序列化討論結論回應；再序列化一筆 held 為 true 的回應
- **THEN** 前者反序列化成功且 held 為 false、restaleFlagged 為空清單；後者 JSON 含 held: true

<!-- @trace
source: discussion-spinout-hold
updated: 2026-09-07T17:58:41+08:00
-->

---
### Requirement: 討論資訊 payload 增選填 hold 欄位

DiscussionInfo SHALL 增選填 hold 欄位（camelCase、serde default、缺席即未知），值為該討論 frontmatter 是否帶 `hold: true` 行（結論保留在途、還欠尚未建立的變更）。此欄位由 server 於 route 邊緣自引擎的 frontmatter 解析結果組裝；引擎側 DiscussionInfo 的 JSON 投影 SHALL NOT 因此欄位改動（CLI 的 discuss list --json 逐位元不變）。序列化時缺席值 SHALL 省略鍵；組裝端 SHALL 對每筆討論恆填 true 或 false。舊 server 不送時 client SHALL 視為未知，SHALL NOT 把缺席當成 true、分區判準 SHALL 沿缺席前的既有行為。

#### Scenario: hold 序列化與缺席容錯

- **WHEN** 序列化一筆 hold 為 true 與一筆 hold 為 false 的 DiscussionInfo，再反序列化一筆無 hold 鍵的舊 payload
- **THEN** 前兩者 JSON 分別含 hold: true 與 hold: false；後者反序列化不失敗且值為未知（缺席），再序列化時無 hold 鍵

<!-- @trace
source: discussion-hold-until-release
updated: 2026-09-10T17:15:24+08:00
-->

---
### Requirement: 轉出請求攜帶最後一刀旗標

討論轉出端點的請求型別（promote 請求）、建立變更的請求型別，以及 link 與 seal 共用的綁定請求型別 SHALL 各增選填 last 欄位（camelCase 布林、serde default、缺席即 false、值為 false 時不序列化）——true 表示本次轉出的是結論規劃的最後一刀，引擎於累加 promoted_to 的同一次寫入解除記錄的 hold。回應型別 SHALL 逐位元不變（轉出不報告 hold）。typed client 的 promote、建立變更與 seal 方法 SHALL 各接受 last 布林參數並填入請求；link 方法 SHALL NOT 填此欄位（link 從不改動討論記錄）。舊 server 收到未知鍵時忽略，效果等同未帶 last；舊 client 不送即 false。

#### Scenario: 三個請求的 last 缺席即 false 且 false 不出鍵

- **WHEN** 以不含 last 的 JSON 分別反序列化 promote 請求、建立變更請求與綁定請求；再各序列化一筆 last 為 false 與一筆 last 為 true 的請求
- **THEN** 三個反序列化結果的 last 皆為 false；序列化後 last 為 false 的 JSON 無 last 鍵、last 為 true 的 JSON 含 last: true，其餘欄位與本變更前同形

#### Scenario: typed client 填入 last

- **WHEN** 以 last 為 true 呼叫 typed client 的 promote 方法、建立變更方法（帶 from_discussion）與 seal 方法
- **THEN** 三個請求 body 皆含 last: true；以 last 為 false 呼叫時 body 無 last 鍵、與本變更前逐位元一致；link 方法的 body 與本變更前逐位元一致

<!-- @trace
source: discussion-last-cut-release
updated: 2026-09-12T22:38:53+08:00
-->

---
### Requirement: 變更清單的排程欄位

desktop 協定的 local 變更清單回應 SHALL 以引擎 plan 的配置順序排列 change 項，並增列 `wave`（整數）、`blockedBy`（字串陣列，只含作用中宣告前置）、`dependsOn`（字串陣列）、`overlaps`（陣列，每項 `change` 字串與 `capabilities` 字串陣列升冪）、`requirementOverlap`（陣列，每項 `change`、`capability`、`requirement`、`ownOperation`、`otherOperation` 字串與 `conflict` 布林）、`archiveAfter`（字串陣列）六欄，值 SHALL 取自引擎 plan 計算的同一入口，SHALL NOT 於呈現層另算；回應頂層 SHALL 增列 `planError`（字串或 null）、`next`（字串或 null，為引擎 plan 的 `next`）與 `unpromotedCuts`（陣列，每項 `discussion`、`cut`、`title` 字串與 `changes`、`unpromoted` 字串陣列，與 plan 回應的 `unpromotedCuts` 同形同序），三者 SHALL 取自同一次 plan 計算。plan 因依賴成環失敗時，項目順序 SHALL 退回既有 board 排序、`wave`、`blockedBy`、`overlaps`、`requirementOverlap`、`archiveAfter` 五欄 SHALL 缺席、`dependsOn` SHALL 仍為各項 meta 的宣告原文（與 plan 列同一來源；詳情抽屜靠它讓使用者移除成環的前置）、`planError` SHALL 為引擎的成環訊息、`next` SHALL 為 null、`unpromotedCuts` SHALL 為空陣列。壞 metadata 的 change 項 SHALL 照舊列出且六欄缺席。CLI `speclink list --json` SHALL NOT 包含六欄與 `planError`、`next`、`unpromotedCuts`；remote 變更清單的排程欄位 SHALL 依「remote 變更清單的排程欄位」需求；本需求只規定 local 回應。

#### Scenario: 清單項帶排程欄位

- **WHEN** desktop 載入 local 變更清單，add-b 的 depends_on 含 add-a，add-b 與 add-c MODIFIED 同一個 requirement 且 add-c 配置在 add-b 前
- **THEN** 回應 changes 內 add-a 在 add-b 之前，add-b 項含 wave=2、blockedBy=["add-a"]、dependsOn=["add-a"]、overlaps=[]（或目錄級重疊清單）、requirementOverlap 含 change 為 add-c 的一項、archiveAfter=["add-c"]，頂層 planError 為 null、next 為引擎 plan 的 next，既有欄位不變

#### Scenario: 清單回應帶尚未轉出的刀

- **WHEN** desktop 載入 local 變更清單，討論 panel 的結論有 cut 2 `add-y` 與 cut 3 `add-z`，其 promoted_to 只含 add-y，plan 的 next 為 add-y
- **THEN** 回應頂層 next 為 "add-y"，unpromotedCuts 為一項：discussion "panel"、cut "cut 3"、changes ["add-z"]、unpromoted ["add-z"]，與同一專案 `speclink plan --json` 的 unpromotedCuts 相同

#### Scenario: 成環退回

- **WHEN** add-a 與 add-b 互相 depends_on
- **THEN** 回應 changes 為既有 board 排序、各項無 wave、blockedBy、overlaps、requirementOverlap、archiveAfter 五欄，add-a 的 dependsOn 為 ["add-b"]、add-b 的為 ["add-a"]，planError 為 `dependency cycle: add-a -> add-b -> add-a`、next 為 null、unpromotedCuts 為空陣列

#### Scenario: CLI 清單不含排程欄位

- **WHEN** 執行 speclink list --json
- **THEN** change 項不含 wave、blockedBy、dependsOn、overlaps、requirementOverlap、archiveAfter，頂層無 planError、next 與 unpromotedCuts，輸出與本需求引入前逐位元一致


<!-- @trace
source: desktop-roadmap
updated: 2026-11-04T08:50:07+08:00
-->

---
### Requirement: 變更清單的 delta capability 欄位

ChangeSummary SHALL 增選填欄位 deltaCapabilities（camelCase、serde default、空清單即省略），值為該變更 delta 規格的 capability 名稱，升冪，語意與 ChangeStatus 既有的 deltaCapabilities 一致。舊 server 不送此欄位時，client SHALL 以空清單容錯，SHALL NOT 偽造值。

#### Scenario: delta capability 欄位序列化與缺席省略

- **WHEN** 序列化一筆 deltaCapabilities 為 ["client-protocol"] 的 ChangeSummary，再序列化一筆 deltaCapabilities 為空的 ChangeSummary，並反序列化一筆無 deltaCapabilities 鍵的舊 payload
- **THEN** 前者的 JSON 含 "deltaCapabilities": ["client-protocol"]；後者的 JSON 無 deltaCapabilities 鍵；舊 payload 反序列化成功且 deltaCapabilities 為空清單

<!-- @trace
source: discuss-scout-in-flight-deltas
updated: 2026-09-17T10:13:18+08:00
-->

---
### Requirement: plan 回應 payload

protocol SHALL 以 Rust 型別定義 GET /plan 的回應：`waves`（陣列，每項 `index` 整數與 `changes` 字串陣列）、`changes`（陣列，每項 `name`、`wave`、`stage`、`dependsOn`、`overlaps`（每項 `change` 與 `capabilities`）、`blockedBy`、`ready`、`requirementOverlap`（每項 `change`、`capability`、`requirement`、`ownOperation`、`otherOperation`、`conflict`）、`archiveAfter`）、`next`（字串或 null）、`skipped`（每項 `change` 與 `reason`）、`unpromotedCuts`（每項 `discussion`、`cut`、`title` 字串與 `changes`、`unpromoted` 字串陣列）。欄位一律 camelCase，陣列欄位缺席 SHALL 讀作空陣列（含 `requirementOverlap`、`archiveAfter` 與頂層的 `unpromotedCuts`，讓新 client 讀舊 server）。remote client SHALL 提供型別化的 plan 呼叫；CLI remote 模式 SHALL 把回應轉回引擎的 plan 報告型別後共用 fs 模式的渲染，轉換 SHALL 逐欄搬運 changes 每項的九鍵與 unpromotedCuts 每項的五鍵、SHALL NOT 以空值填任何欄位，SHALL NOT 另寫第二份渲染；`stage` 為 proposed／in-progress／ready 以外的值、或 `ownOperation`／`otherOperation` 為 ADDED／MODIFIED／REMOVED／RENAMED 以外的值時，轉換 SHALL 失敗並回報錯誤，SHALL NOT 猜測；`waves` 列出 `changes` 沒有的名稱時轉換同樣 SHALL 失敗並回報錯誤，SHALL NOT 使 CLI 崩潰。JSON Schema 匯出 SHALL 隨 Rust 型別更新。

#### Scenario: 回應反序列化

- **WHEN** client 收到 `{"waves":[{"index":1,"changes":["a"]}],"changes":[{"name":"a","wave":1,"stage":"proposed","dependsOn":[],"overlaps":[],"blockedBy":[],"ready":true,"requirementOverlap":[{"change":"b","capability":"desktop-app","requirement":"看板與任務","ownOperation":"MODIFIED","otherOperation":"MODIFIED","conflict":false}],"archiveAfter":["b"]}],"next":"a","skipped":[]}`
- **THEN** 反序列化成功，next 為 "a"，changes[0].ready 為 true，changes[0].requirementOverlap[0].conflict 為 false，changes[0].archiveAfter 為 ["b"]

#### Scenario: 缺陣列欄位容忍

- **WHEN** client 收到 `{"waves":[],"changes":[{"name":"a","wave":1,"stage":"proposed","dependsOn":[],"blockedBy":[],"ready":true}],"next":"a","skipped":[]}`（change 項缺 overlaps、requirementOverlap、archiveAfter 鍵）
- **THEN** 反序列化成功且 changes[0].overlaps、requirementOverlap、archiveAfter 皆為空陣列

#### Scenario: wave 成員不在 changes 時轉換失敗

- **WHEN** client 收到 `{"waves":[{"index":1,"changes":["add-a"]}],"next":"add-a"}`（缺 changes 鍵）並轉回引擎的 plan 報告
- **THEN** 轉換回報錯誤、訊息含 `add-a`，不崩潰

#### Scenario: 轉回引擎報告逐欄搬運

- **WHEN** client 收到 changes[0] 帶一項 requirementOverlap 與 archiveAfter ["b"] 的回應並轉回引擎的 plan 報告
- **THEN** 引擎報告的 changes[0].requirement_overlap 有一項且 archive_after 為 ["b"]

#### Scenario: 不認得的操作轉換失敗

- **WHEN** client 收到的 requirementOverlap 項 ownOperation 為 `MOVED` 並轉回引擎的 plan 報告
- **THEN** 轉換回報錯誤、訊息含 `MOVED`，不崩潰

#### Scenario: 舊 server 缺尚未轉出的刀

- **WHEN** client 收到 `{"waves":[],"changes":[],"next":null,"skipped":[]}`（缺 unpromotedCuts 鍵）並轉回引擎的 plan 報告
- **THEN** 反序列化與轉換皆成功，引擎報告的 unpromoted_cuts 為空

#### Scenario: 尚未轉出的刀逐欄搬回

- **WHEN** client 收到 unpromotedCuts 為 `[{"discussion":"talk-a","cut":"cut 2","title":"第二刀","changes":["add-b","add-c"],"unpromoted":["add-c"]}]` 的回應並轉回引擎的 plan 報告
- **THEN** 引擎報告的 unpromoted_cuts 恰一項，discussion、cut、title 與回應相同，changes 為 ["add-b","add-c"]、unpromoted 為 ["add-c"]


<!-- @trace
source: plan-unpromoted-cuts
updated: 2026-11-03T15:39:49+08:00
-->

---
### Requirement: 依賴寫入請求與回應

protocol SHALL 定義 POST /changes/{name}/depends 的請求 `{ on: string[], remove: boolean }` 與回應 `{ change: string, dependsOn: string[] }`，camelCase。remote client SHALL 提供型別化的 set_depends 呼叫。依賴寫入與 plan 查詢的守門拒絕 SHALL 沿用標準 error reason registry 的 refused（HTTP 409），SHALL NOT 新增 reason 值；typed client SHALL 原樣轉發其 message，CLI 與桌面 SHALL 以該單行訊息呈現（與 fs 模式同一句）。

#### Scenario: 請求序列化

- **WHEN** client 以 on ["add-a","add-c"]、remove false 呼叫 set_depends
- **THEN** 送出 POST /changes/{name}/depends，body 為 `{"on":["add-a","add-c"],"remove":false}`

#### Scenario: 409 拒絕原文轉發

- **WHEN** server 回 HTTP 409、body 為 `{"status":409,"reason":"refused","message":"dependency cycle: add-b -> add-a -> add-b"}`
- **THEN** client 的錯誤 status 為 409、reason 為 refused，訊息逐字為 `dependency cycle: add-b -> add-a -> add-b`

<!-- @trace
source: add-change-plan-remote
updated: 2026-09-17T15:34:04+08:00
-->

---
### Requirement: remote 變更清單的排程欄位

桌面 remote 資料源的變更清單 SHALL 以 GET /plan 的配置順序排列變更項（討論項維持 board resource overlay），並在每項疊 `wave`、`blockedBy`、`dependsOn`、`overlaps`、`requirementOverlap`、`archiveAfter` 六欄，頂層 `planError`（字串或 null）、`next`（字串或 null）與 `unpromotedCuts`（陣列，形狀同「變更清單的排程欄位」）；`next` 與 `unpromotedCuts` SHALL 逐欄搬運自 GET /plan 回應的同名欄位，SHALL NOT 於桌面另算；六欄 SHALL 為桌面側組裝，SHALL NOT 改動 server list 端點的回應與 ChangeSummary 型別；舊 server 的 plan 回應缺 `requirementOverlap` 或 `archiveAfter` 時該兩欄 SHALL 為空陣列而非缺席。清單內有 plan 未列出的變更項時 SHALL 排在末尾、維持 server 回傳序、六欄缺席。plan 端點回 409（成環）時順序 SHALL 退回 board overlay、六欄缺席、planError 為其 message、next 為 null、unpromotedCuts 為空陣列；plan 端點回其他錯誤（404 舊 server、連線失敗）時 SHALL 退回 board overlay、六欄缺席、planError 為 null、next 為 null、unpromotedCuts 為空陣列。舊 server 的 plan 回應缺 `unpromotedCuts` 時 SHALL 為空陣列。

#### Scenario: remote 清單帶排程欄位

- **WHEN** remote 分頁載入，server 的 plan 回 add-a 在 add-b 之前、add-b blockedBy ["add-a"]、add-b archiveAfter ["add-c"]
- **THEN** 桌面清單 add-a 在 add-b 之前，add-b 項含 wave=2、blockedBy=["add-a"]、archiveAfter=["add-c"]，看板顯示波次章與變淡

#### Scenario: remote 清單帶 next 與尚未轉出的刀

- **WHEN** remote 分頁載入，server 的 plan 回 next 為 "add-a"、unpromotedCuts 一項（discussion "panel"、cut "cut 3"、title "路線圖"、changes ["add-z"]、unpromoted ["add-z"]）
- **THEN** 桌面清單頂層 next 為 "add-a"，unpromotedCuts 為同一項且五鍵的值與 server 回應相同

#### Scenario: 舊 server 退回

- **WHEN** server 對 GET /plan 回 404
- **THEN** 清單順序與本需求引入前一致、各項無六欄、planError 為 null、next 為 null、unpromotedCuts 為空陣列、看板無章且無提示列

#### Scenario: remote 成環退回

- **WHEN** server 對 GET /plan 回 409、message 為 `dependency cycle: add-a -> add-b -> add-a`
- **THEN** 清單順序為 board overlay 序、各項無六欄、planError 為 `dependency cycle: add-a -> add-b -> add-a`，看板顯示成環提示列

#### Scenario: 舊 server 缺新欄位讀作空陣列

- **WHEN** server 的 plan 回應每項只有七鍵（無 requirementOverlap 與 archiveAfter）
- **THEN** 桌面清單項的 requirementOverlap 與 archiveAfter 皆為空陣列，wave 與 blockedBy 照常；plan 回應沒有 unpromotedCuts 鍵時桌面清單頂層 unpromotedCuts 為空陣列


<!-- @trace
source: desktop-roadmap
updated: 2026-11-04T08:50:07+08:00
-->

---
### Requirement: 已封存清單的流程成本欄位

desktop 協定的已封存清單項 SHALL 增列五個選填數字欄位，由清單載入一次帶出，SHALL NOT 要求前端逐項讀取封存文件：

- `docLines`（整數）：封存目錄中 `proposal.md`、`design.md`、`tasks.md` 與每個 `specs/<capability>/spec.md` 的行數總和；行數為換行字元數，最後一行沒有換行時也算一行；不存在的檔不計；四類檔案都不存在時缺席。
- `leadDays`（整數）：封存目錄名的日期前綴減去 metadata `created` 的日期部分，以天計、最小為 0；`created` 缺席或無法辨識時缺席。
- `leadHours`（數字，小數一位）：metadata `archived_at` 減去 `created`，以小時計、四捨五入到小數一位、最小為 0；只有兩者都是 RFC 3339 時戳時才有，否則缺席。
- `reviewRounds`（整數）：metadata 的 `reviewed_rounds`；缺席時缺席。
- `verifyRounds`（整數）：metadata 的 `verified_rounds`；缺席時缺席。

來源缺席或無法解析時，該欄位 SHALL 缺席（不序列化），SHALL NOT 以 0、空字串或 null 佔位，清單其餘欄位照常回傳。這五個欄位 SHALL 由桌面 core 產出；server 的已封存清單回應 SHALL NOT 因本需求改變形狀。

#### Scenario: 新格式封存項帶齊流程成本欄位

- **WHEN** desktop 載入已封存清單，某項封存目錄名為 `2026-10-22-demo`，含 120 行的 proposal.md、80 行的 tasks.md 與一份 50 行的 delta spec、沒有 design.md，metadata 含 `created: 2026-10-21T10:00:00+08:00`、`archived_at: 2026-10-22T16:30:00+08:00`、`reviewed_rounds: 2`、`verified_rounds: 3`
- **THEN** 該項 `docLines` 為 250、`leadDays` 為 1、`leadHours` 為 30.5、`reviewRounds` 為 2、`verifyRounds` 為 3

#### Scenario: 舊格式封存項只帶得出的欄位

- **WHEN** desktop 載入已封存清單，某項封存目錄名為 `2026-08-14-old`，metadata 含 `created: 2026-08-12`、沒有 `archived_at` 與輪數欄位，目錄內有 proposal.md 與 tasks.md
- **THEN** 該項有 `docLines` 與值為 2 的 `leadDays`，沒有 `leadHours`、`reviewRounds` 與 `verifyRounds` 鍵，日期、名稱、任務數等既有欄位照常存在

#### Scenario: 沒有 metadata 與文件時欄位全部缺席

- **WHEN** desktop 載入已封存清單，某項封存目錄沒有 `.meta.yaml`，也沒有 proposal.md、design.md、tasks.md 與 delta spec
- **THEN** 該項沒有 `docLines`、`leadDays`、`leadHours`、`reviewRounds`、`verifyRounds` 任一鍵，清單照常回傳


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論詳情回應的分刀 payload

protocol 的討論詳情回應（GET /discussions/{slug}）SHALL 在既有的 `info` 與 `content` 之外，於頂層增列 `cuts` 陣列，依刀在結論中的順序，每項含：`cut`（刀的識別籤原文）、`title`（範圍句，沒有時為空字串）、`note`（首行其餘的說明：範圍句取自粗體時為粗體之後去掉開頭冒號、外圍整組括號拿掉的文字，否則為第一個「——」之後的文字，都沒有時為空字串）、`line`（該刀列點去掉 `- ` 與頭尾空白的首行原文）四個字串，`changes`（變更名籤）與 `unpromoted`（變更名籤中不在該記錄 `promoted_to` 的名稱，依 `changes` 順序）兩個字串陣列，以及 `changesInBold`（變更名籤是否寫在粗體內）布林。欄位一律 camelCase。各欄的值 SHALL 由引擎自同一份記錄的結論與 `promoted_to` 計算，判定規則同 change-plan「plan 列出討論結論中尚未轉出的刀」；`changesInBold` 為 false 時 `unpromoted` SHALL 為空陣列。記錄沒有結論或結論沒有刀時 `cuts` SHALL 為空陣列。

typed client 反序列化時，`cuts` 缺席 SHALL 讀作空陣列，每項缺席的字串欄位 SHALL 讀作空字串、陣列欄位讀作空陣列、`changesInBold` 讀作 false，SHALL NOT 報錯；JSON Schema 匯出 SHALL 隨 Rust 型別更新。桌面 local 的討論記錄回應 SHALL 為 `{ content, cuts }`，`cuts` 每項與本需求同形同值；remote 的討論記錄回應 SHALL 自詳情回應逐欄搬運 `content` 與 `cuts`。CLI `speclink discuss show --json` 在 fs 與 remote 模式 SHALL NOT 包含 `cuts`，人眼與 `--json` 輸出 SHALL 與本需求引入前逐位元一致。

#### Scenario: 詳情回應帶分刀

- **WHEN** 討論 panel 的 promoted_to 為 `a`，結論的 Decision 有下表三條頂層列點，client 呼叫 GET /discussions/panel
- **THEN** 回應的 `cuts` 依序為三項，各欄如下表，每項的 `line` 為表中第一欄的原文；`info` 與 `content` 與本需求引入前相同

##### Example: 分刀各欄

| 列點首行（去掉 `- `） | cut | title | note | changes | changesInBold | unpromoted |
| --- | --- | --- | --- | --- | --- | --- |
| ``**cut 1 `a`**: 骨架——三種詳情頁改三欄`` | cut 1 | 骨架 | 三種詳情頁改三欄 | a | true | （空） |
| ``**cut 2 外殼**（拆兩個 change：`b` 外殼、`c` 選單）`` | cut 2 | 外殼 | ``拆兩個 change：`b` 外殼、`c` 選單`` | b、c | false | （空） |
| ``**cut 3 `d` `e`**: 收尾`` | cut 3 | 收尾 | （空字串） | d、e | true | d、e |

#### Scenario: 舊 server 缺 cuts 讀作空陣列

- **WHEN** server 的討論詳情回應只有 `info` 與 `content` 兩鍵
- **THEN** typed client 反序列化成功，`cuts` 為空陣列；桌面的討論記錄回應 `cuts` 為空陣列

#### Scenario: CLI 的 discuss show 不含 cuts

- **WHEN** 分別以 fs 模式與 remote 模式對同一份含刀的記錄執行 `speclink discuss show panel --json`
- **THEN** 兩次輸出都沒有 `cuts` 鍵，鍵集合彼此相同，且與本需求引入前逐位元一致

<!-- @trace
source: discussion-cuts-from-engine
updated: 2026-11-04T09:58:38+08:00
-->

---
### Requirement: 排序請求與回應

Client Protocol SHALL 定義對單一變更的排序請求：對專案底下 changes/<name>/rank 的 POST。請求 payload 為 camelCase：`anchor`（string，錨點變更的名稱）、`position`（string，值為 `before` 或 `after`）與選填的 `force`（boolean，缺席讀作 false）。成功回應的 payload 為 `change`（string）、`anchor`（string）、`position`（string，與請求相同），SHALL NOT 含順序鍵的值；回應 SHALL 帶新的範圍版本。這是寫入請求，SHALL 受與其他寫入相同的權限檢查。守門失敗（錨點不是作用中的變更、兩者相同、不同階段、已有順序鍵而未帶 force、跨越宣告依賴）SHALL 以既有的 refused 回報並帶引擎的訊息；變更不存在 SHALL 以 not_found 回報；看板順序文件被同時改寫 SHALL 以 revision_conflict 回報。這兩個型別 SHALL 在 protocol 的單一定義處宣告。`position` 是其他值時 SHALL 以 invalid_argument 拒絕。

#### Scenario: 排序成功

- **WHEN** 對 changes/c/rank 送出 `{"anchor":"a","position":"before"}`，c 與 a 同為提案中且 c 沒有順序鍵
- **THEN** 回應狀態 200，payload 為 `{"change":"c","anchor":"a","position":"before"}`，並帶新的範圍版本

#### Scenario: force 缺席讀作 false

- **WHEN** 對已有順序鍵的 c 送出不含 force 的排序請求
- **THEN** 回應的 reason 為 refused，訊息含 `already has a board rank`

#### Scenario: 不合法的 position

- **WHEN** 送出 `{"anchor":"a","position":"first"}`
- **THEN** 回應的 reason 為 invalid_argument；看板順序文件不變

#### Scenario: 沒有編輯權限

- **WHEN** 只有讀取權限的成員送出排序請求
- **THEN** 回應是權限錯誤；看板順序文件不變

#### Scenario: 變更不存在

- **WHEN** 對不存在的變更送出排序請求
- **THEN** 回應的 reason 為 not_found

<!-- @trace
source: skills-verbs-first-wave
updated: 2026-11-11T17:52:57+08:00
-->

---
### Requirement: 登入方式宣告的 payload

Client Protocol SHALL 定義登入方式的探索：對 API 根底下的 auth-methods 路徑發出 GET，請求 SHALL NOT 需要任何憑證或版本標頭。回應的 payload 為 camelCase：`methods`（string 陣列，值為 `browser`、`device`、`token`，代表 server 支援的登入方式）與選填的 `browser`（物件）。`browser` 物件含 `issuer`（string，登入服務的發行者網址）、`clientId`（string，用戶端在登入服務登記的識別）與選填的 `scopes`（string 陣列，缺席讀作空陣列）。這個型別 SHALL 在 protocol 的單一定義處宣告，用戶端與 server 端 SHALL 共用它。用戶端 SHALL 略過 `methods` 裡不認得的值，SHALL 把缺席的 `browser` 物件讀作沒有瀏覽器登入的設定。沒有這個路徑的 server（回應 404 或 405）SHALL 被用戶端視為「沒有宣告」，這個情況 SHALL NOT 被視為錯誤。握手回應既有的欄位 SHALL 不變。

#### Scenario: 完整的宣告

- **WHEN** 用戶端解析 `{"methods":["browser","device"],"browser":{"issuer":"https://id.example.com","clientId":"speclink","scopes":["openid"]}}`
- **THEN** 得到兩種方式，瀏覽器登入的發行者網址是 https://id.example.com、用戶端識別是 speclink、scope 是 openid

#### Scenario: scopes 缺席

- **WHEN** 用戶端解析的 browser 物件只有 issuer 與 clientId
- **THEN** scope 讀作空陣列，沒有解析錯誤

#### Scenario: 不認得的方式

- **WHEN** 用戶端解析 `{"methods":["passkey","token"]}`
- **THEN** 得到一種方式 token，沒有解析錯誤

#### Scenario: 序列化為 camelCase

- **WHEN** server 端序列化一份含瀏覽器登入設定的宣告
- **THEN** JSON 的鍵是 methods、browser、issuer、clientId、scopes

#### Scenario: 舊 server 沒有這個路徑

- **WHEN** 用戶端對沒有 auth-methods 路徑的 server 發出探索，server 回應 404
- **THEN** 用戶端得到「沒有宣告」的結果而不是錯誤

<!-- @trace
source: client-browser-login
updated: 2026-11-12T10:49:31+08:00
-->

---
### Requirement: API 根的身分查詢

Client Protocol SHALL 定義 API 根底下的身分查詢：對 `/api/speclink/v1/whoami` 的 GET，請求需要有效的身分但 SHALL NOT 需要專案、repo 或版本標頭。回應的 payload 與既有根層身分查詢相同：`user` 物件含 `name`（string，顯示名稱）與 `handle`（string，識別）。沒有有效身分時 SHALL 回應 401。用戶端在登入後查詢身分時 SHALL 先使用這個路徑；server 回應 404 或 405 時 SHALL 改用既有的根層路徑，兩者的 payload SHALL 以同一個型別解析。

#### Scenario: 查詢成功

- **WHEN** 帶有效身分請求 API 根的身分查詢
- **THEN** 回應是 200，payload 含 user.name 與 user.handle，皆為字串

#### Scenario: 沒有身分

- **WHEN** 不帶身分請求 API 根的身分查詢
- **THEN** 回應是 401

#### Scenario: 不需要專案

- **WHEN** 一個不屬於任何專案的使用者帶有效身分請求 API 根的身分查詢
- **THEN** 回應是 200

<!-- @trace
source: host-kit-client-door
updated: 2026-11-12T13:00:47+08:00
-->

---
### Requirement: 溯源回應 payload

Client Protocol SHALL 定義溯源端點的回應型別：欄位與 `speclink trace --json` 的輸出一對一，名稱為 camelCase，型別相同；它 SHALL 在 protocol 的單一定義處宣告。typed client SHALL 提供取得溯源回應的方法，並 SHALL 能把回應轉回引擎的溯源報告，使 CLI 以與 fs 模式相同的輸出函式呈現。evidence 端點的回應 SHALL 增列選填的 `archivedAs`（字串，缺席時不序列化）與選填的 `change`（字串，這份記錄所屬變更自己的名稱；以引擎命令回答的 server 一律會帶）。用戶端把 evidence 回應轉回 `evidence show` 的結果時 SHALL 以回應的 `change` 為變更名稱；回應沒有 `change` 時 SHALL 回報錯誤（訊息說明 server 不支援 `evidence show`），SHALL NOT 把它當成「沒有記錄」——只讀進行中變更的舊版 server 對已封存或不存在的名稱都回空集合。既有直接讀取 evidence 端點的用途（remote 蓋章）不受這個檢查影響。typed client SHALL 提供帶嚴格重疊旗標取得 plan 回應的方法，回應沿用既有的 plan 回應 payload，並增列選填的 `strictOverlap`（布林）：只有以嚴格重疊計算出的計畫才為 `true`，其餘缺席且不序列化。這個欄位是線上的標記，SHALL NOT 出現在 `speclink plan --json` 的輸出。typed client 要求嚴格重疊而回應沒有這個標記時 SHALL 回報錯誤（訊息說明 server 不支援 `plan --strict-overlap`），SHALL NOT 把一般的計畫當成嚴格重疊的結果交回——不認得這個查詢參數的舊版 server 會忽略它、照樣回一般的計畫。

#### Scenario: 溯源回應轉回報告後輸出相同

- **WHEN** 把引擎對某 capability 的溯源報告轉成溯源回應、序列化、解析、再轉回報告，並以輸出函式產生 --json
- **THEN** 得到的 JSON 與直接由原報告產生的相同

#### Scenario: archivedAs 缺席不序列化

- **WHEN** 序列化一份進行中變更的 evidence 回應
- **THEN** JSON 沒有 archivedAs 鍵；舊版用戶端解析含 archivedAs 的回應時不報錯

#### Scenario: evidence 回應沒有 change

- **WHEN** 於 remote 模式執行 speclink evidence show demo，server 的回應是 `{"entries":[]}`（沒有 change 鍵）
- **THEN** exit code 非零，stderr 說明這個 server 不支援 evidence show，stdout 為空

#### Scenario: 嚴格重疊的回應帶標記

- **WHEN** 以 typed client 的嚴格重疊方法向支援它的 server 取得 plan
- **THEN** 請求是帶 strictOverlap=true 的 GET /plan，回應的 strictOverlap 為 true；一般的 plan 回應沒有 strictOverlap 鍵

#### Scenario: 舊版 server 的回應沒有標記

- **WHEN** 以嚴格重疊方法向一個不認得 strictOverlap 的 server 取得 plan，server 回了一般的計畫（沒有 strictOverlap 鍵）
- **THEN** typed client 回報錯誤，訊息說明這個 server 不支援 plan --strict-overlap；CLI 於 remote 模式以非零 exit code 結束、stdout 為空

<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 變更清單的最後修改時間欄位

變更清單回應的每個項目 SHALL 增列選填的 `modifiedAt`（字串，RFC 3339 的 UTC 時間）：該變更底下的文件最後一次被修改的時間，取自儲存回報的最後修改時間。儲存答不出時 SHALL 缺席且不序列化，SHALL NOT 以 0 或空字串代替。既有的 `created` 欄位不變。CLI 於 remote 模式 SHALL 把 `created` 與 `modifiedAt` 帶進 `speclink list --json` 的輸出，欄位名與 fs 模式相同。舊版用戶端遇到這個欄位 SHALL 照常運作。

#### Scenario: 清單項帶出最後修改時間

- **WHEN** 儲存回報變更 demo 底下文件的最後修改時間是 2026-11-12T03:00:00Z，請求變更清單
- **THEN** demo 的項目含 modifiedAt `2026-11-12T03:00:00Z`

#### Scenario: 儲存答不出時缺席

- **WHEN** 儲存對每份文件回報的最後修改時間是 0，請求變更清單
- **THEN** 每個項目都沒有 modifiedAt 鍵

#### Scenario: 舊版用戶端不受影響

- **WHEN** 以不認得 modifiedAt 的型別解析含該欄位的清單回應
- **THEN** 解析成功，其餘欄位的值不變

<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 線上變更回應的關卡欄位

變更清單回應的每個項目與單筆變更的回應 SHALL 各增列選填的 `review` 與 `verify` 物件（camelCase，缺席時不序列化）：`state`（字串：`none`、`inProgress`、`stamped`）；state 為 `stamped` 時另有 `stampedAt`（字串）、`rounds`（整數）、`tasksTotal`（整數），以及有值才出現的 `stampedBy`、`stampedWith`、`commit`（字串）；state 為 `inProgress` 時 SHALL 另有選填的 `rounds`（整數）：工單目前的輪數，工單無法解析時 SHALL 不出現。單筆變更的回應在 `stamped` 時 SHALL 另含 `scope`（陣列，每項 `path` 與 `hash`）；清單的項目 SHALL NOT 含 `scope`。判定 SHALL 為：該關卡的工單存在 → `inProgress`；否則 metadata 有完整的章 → `stamped`；否則 → `none`。Server SHALL NOT 回報「蓋章後內容是否變動」：這個判定 SHALL 由有工作樹的用戶端以 `tasksTotal` 與 `scope` 自行完成。已封存清單的每個項目 SHALL 增列選填的 `reviewOutcome` 與 `verifyOutcome`（字串：`none`、`stamped`、`notPassed`）。結局的判定 SHALL 與進行中的變更同一個順序：封存的文件集含該關卡的工單 → `notPassed`；否則 metadata 有章 → `stamped`；否則 → `none`。工單與章並存時（蓋章後重開工單，再帶著未結的工單封存）SHALL 是 `notPassed`：重開的工單取代了舊章。變更清單的項目 SHALL 增列選填的 `branch` 與 `landedCommit`；單筆變更的回應 SHALL 增列選填的 `branch`、`landedCommit`、`landedAt`、`landedBy`。用戶端 SHALL 把不認得的 state 值讀作未知而不報錯。這些欄位 SHALL 全部是選填：不認得它們的舊版用戶端 SHALL 照常解析回應，舊版 Server 的回應沒有它們時新版用戶端 SHALL 把關卡讀作沒有資料。CLI 於 remote 模式 SHALL NOT 把 `review`、`verify`、`branch`、`landedCommit` 帶進 `speclink list --json`。

#### Scenario: 審查中的清單項

- **WHEN** 變更 demo 有兩輪的審查工單而沒有章，請求變更清單
- **THEN** demo 的項目含 `"review":{"state":"inProgress","rounds":2}`，沒有 stampedAt

#### Scenario: 已蓋章的清單項不帶 scope

- **WHEN** demo 的審查已蓋章（3 輪、12 個任務、帶 commit），請求變更清單
- **THEN** demo 的 review 含 state `stamped`、stampedAt、stampedBy、rounds 3、tasksTotal 12 與 commit，沒有 scope 鍵

#### Scenario: 單筆回應帶 scope

- **WHEN** 請求 demo 的單筆變更回應
- **THEN** review 另含 scope 陣列，每項有 path 與 hash，筆數等於蓋章時記錄的檔案數

#### Scenario: 兩個關卡各自獨立

- **WHEN** demo 的審查已蓋章而驗證有未結的工單，請求變更清單
- **THEN** review 的 state 是 `stamped`，verify 的 state 是 `inProgress`

#### Scenario: 已封存的結局

- **WHEN** 一個變更帶著未結的驗證工單被封存，另一個兩關都蓋章後封存，請求已封存清單
- **THEN** 前者的 verifyOutcome 是 `notPassed`，後者的 reviewOutcome 與 verifyOutcome 都是 `stamped`

#### Scenario: 蓋章後重開工單再封存

- **WHEN** 一個變更的審查蓋章後又開了新的一輪審查（審查工單存在，章還在 metadata），帶著這張未結的工單被封存，請求已封存清單
- **THEN** 它的 reviewOutcome 是 `notPassed`

#### Scenario: 舊版用戶端解析新回應

- **WHEN** 以新增這些欄位之前的清單項與單筆回應型別，解析含全部新欄位的回應
- **THEN** 解析成功，既有欄位的值不變

#### Scenario: 新版用戶端解析舊回應

- **WHEN** 新版用戶端解析沒有任何新欄位的清單回應
- **THEN** 解析成功，每個項目的關卡讀作沒有資料

#### Scenario: 不認得的 state

- **WHEN** 用戶端解析 `"review":{"state":"paused"}`
- **THEN** 解析成功，state 讀作未知

#### Scenario: CLI 的 list --json 不帶新欄位

- **WHEN** 於 remote 模式對含已蓋章變更的 Server 執行 speclink list --json
- **THEN** 輸出沒有 review、verify、branch、landedCommit 鍵，形狀與 fs 模式相同

#### Scenario: 單筆回應的進行中關卡也帶輪數

- **WHEN** 變更 demo 有三輪的驗證工單而沒有章，請求 demo 的單筆變更回應
- **THEN** verify 是 `{"state":"inProgress","rounds":3}`

#### Scenario: 新版用戶端解析沒有輪數的進行中關卡

- **WHEN** 新版用戶端解析 `"review":{"state":"inProgress"}`
- **THEN** 解析成功，state 是 `inProgress`，輪數讀作沒有資料


<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 落地回報的請求與回應

Client Protocol SHALL 定義落地回報：對專案底下 changes/<name>/landed 的 POST。請求 payload：`commit`（字串，必填）與選填的 `branch`（字串）。成功回應：`change`、`commit` 與有值才出現的 `branch`，並帶新的範圍版本。這是寫入請求，SHALL 受與其他寫入相同的權限檢查。commit 或 branch 的形狀不合 SHALL 以 invalid_argument 拒絕；變更不存在 SHALL 以 not_found 拒絕。蓋章的請求 SHALL 增列選填的 `headCommit`（字串），開工標記的請求 SHALL 增列選填的 `branch`（字串）；兩者缺席時 Server SHALL 照既有行為處理。這些型別 SHALL 在 protocol 的單一定義處宣告。

#### Scenario: 回報成功

- **WHEN** 對 changes/demo/landed 送出 `{"commit":"0123456789abcdef0123456789abcdef01234567","branch":"speclink/demo"}`
- **THEN** 回應是 200，payload 含 change、commit 與 branch，並帶新的範圍版本

#### Scenario: 沒有寫入權限

- **WHEN** 只有讀取權限的成員送出落地回報
- **THEN** 回應是權限錯誤；metadata 不變

#### Scenario: commit 形狀不合

- **WHEN** 送出 `{"commit":"zzz"}`
- **THEN** 回應的 reason 為 invalid_argument

#### Scenario: 蓋章請求帶 headCommit

- **WHEN** 蓋章的請求含 `"headCommit":"0123456789ab"`，蓋章成功後請求該變更的單筆回應
- **THEN** 該關卡的 commit 是 `0123456789ab`

#### Scenario: 蓋章請求沒有 headCommit

- **WHEN** 舊版用戶端送出不含 headCommit 的蓋章請求
- **THEN** 蓋章照常成功，該關卡沒有 commit 欄位

<!-- @trace
source: station-status-and-landing
updated: 2026-11-13T09:30:51+08:00
-->

---
### Requirement: 握手宣告技能版本

握手回應的 capabilities SHALL 增列選填的 `skills` 物件，含 `version`（字串，Server 的技能範本版號，形式與技能檔 frontmatter 的版本欄位相同）。這個欄位缺席時用戶端 SHALL 把 Server 視為不提供技能。既有的 `engineVersion` 欄位的意義不變。不認得 `skills` 的舊版用戶端 SHALL 照常完成握手。

#### Scenario: 宣告的解析

- **WHEN** 用戶端解析 capabilities 含 `"skills":{"version":"v1.58.0"}` 的握手回應
- **THEN** 得到 Server 的技能版號 v1.58.0

#### Scenario: 舊 server 沒有宣告

- **WHEN** 用戶端解析沒有 skills 欄位的握手回應
- **THEN** 握手成功，技能版號讀作沒有

#### Scenario: 舊用戶端解析新回應

- **WHEN** 以不認得 skills 的型別解析含該欄位的握手回應
- **THEN** 解析成功，其餘欄位的值不變

<!-- @trace
source: remote-skill-delivery
updated: 2026-11-13T14:35:20+08:00
-->

---
### Requirement: 技能清單的請求與回應

Client Protocol SHALL 定義技能清單的請求：對專案底下 skills 的 POST，它是唯讀的請求。請求 payload 為 camelCase：`targets`（陣列，至少一項、至多 32 項；每項含 `tool` 字串，以及選填的 `custom` 物件——含 `invocation`，值為 `cli` 或 `tool-call`；帶 `custom` 的是自訂工具，它的 `tool` SHALL 符合工具描述子的名稱規則（kebab-case，且不是內建工具的名稱）；不帶的 SHALL 是內建工具的名稱）與選填的 `contents`（布林，缺席讀作 false）。回應 payload：`version`（字串，技能範本版號）與 `targets`（陣列，順序與請求相同；每項含 `tool` 與 `skills` 陣列，skills 依名稱排序，每項含 `name` 字串、`digest` 字串，以及只在請求全文時出現的 `content` 字串）。`digest` SHALL 是內容把換行正規化成 LF 之後的 SHA-256，形式為 `sha256:` 加十六進位。回應 SHALL NOT 含檔案路徑：技能寫到哪個資料夾由用戶端依自己的工具設定決定。`targets` 為空或超過 32 項、內建工具的名稱不認得、自訂工具的名稱不合規則、`invocation` 不在值域內時 SHALL 以 invalid_argument 拒絕。這些型別 SHALL 在 protocol 的單一定義處宣告。

#### Scenario: 只要摘要

- **WHEN** 送出 `{"targets":[{"tool":"claude"}]}`
- **THEN** 回應的每支技能有 name 與 digest，沒有 content

#### Scenario: 要全文

- **WHEN** 送出 `{"targets":[{"tool":"claude"}],"contents":true}`
- **THEN** 每支技能多一個 content，其換行正規化後的 SHA-256 等於同一項的 digest

#### Scenario: 自訂工具

- **WHEN** 送出 `{"targets":[{"tool":"my-agent","custom":{"invocation":"tool-call"}}],"contents":true}`
- **THEN** 回應的 targets 有一項 tool 為 my-agent，內容是中性的 tool-call 渲染

#### Scenario: 不認得的內建工具

- **WHEN** 送出 `{"targets":[{"tool":"emacs"}]}`
- **THEN** 回應的 reason 為 invalid_argument

#### Scenario: 空的 targets

- **WHEN** 送出 `{"targets":[]}`
- **THEN** 回應的 reason 為 invalid_argument

#### Scenario: targets 超過上限

- **WHEN** 送出含 33 項的 targets
- **THEN** 回應的 reason 為 invalid_argument

#### Scenario: 自訂工具的名稱不合規則

- **WHEN** 送出 `{"targets":[{"tool":"Not A Name","custom":{"invocation":"cli"}}]}`
- **THEN** 回應的 reason 為 invalid_argument

<!-- @trace
source: remote-skill-delivery
updated: 2026-11-13T14:35:20+08:00
-->

---
### Requirement: 自由欄位的線上欄位與請求

變更清單的項目、單筆變更的回應、已封存清單的項目與討論資訊 SHALL 各增列選填的 `fields`（物件，字串對字串；空的時候不序列化）。建立變更、建立討論與轉出變更的請求 SHALL 各增列選填的 `fields`。Client Protocol SHALL 定義兩個寫入請求：對專案底下 changes/<name>/fields 與 discussions/<slug>/fields 的 PUT，payload 為 `set`（物件，選填）與 `unset`（字串陣列，選填），兩者至少一個不是空的；成功回應為 `{ "fields": object, "changed": string[] }`（寫入後的全部欄位，與這次實際變動的鍵——依位元組順序，沒有變動時是空陣列）並帶新的範圍版本。握手的 capabilities SHALL 增列選填的布林 `fields`，Server 支援自由欄位時為 true。不認得這些欄位的舊版用戶端 SHALL 照常解析回應。用戶端在建立請求帶了 `fields` 而握手沒有宣告支援時 SHALL 警告使用者欄位沒有被保存，建立本身 SHALL 視為成功。這些型別 SHALL 在 protocol 的單一定義處宣告。

#### Scenario: 回應帶出欄位

- **WHEN** Server 上的 demo 有兩個自由欄位，請求變更清單與 demo 的單筆回應
- **THEN** 兩個回應中 demo 的 fields 都是這兩組

#### Scenario: 空的不序列化

- **WHEN** 序列化一個沒有自由欄位的清單項
- **THEN** JSON 沒有 fields 鍵

#### Scenario: 建立請求帶欄位

- **WHEN** 送出含 `"fields":{"ticket":"PROJ-1"}` 的建立變更請求
- **THEN** 建立成功；之後的單筆回應含該欄位

#### Scenario: 寫入請求

- **WHEN** 對 changes/demo/fields 送出 `{"set":{"a":"1"},"unset":["b"]}`
- **THEN** 回應的 fields 含 a、不含 b，changed 是這次實際變動的鍵，並帶新的範圍版本

#### Scenario: set 與 unset 都是空的

- **WHEN** 送出 `{}`
- **THEN** 回應的 reason 為 invalid_argument

#### Scenario: 舊版用戶端解析新回應

- **WHEN** 以不認得 fields 的型別解析含 fields 的清單回應
- **THEN** 解析成功，其餘欄位的值不變

#### Scenario: 舊 Server 不保存欄位時警告

- **WHEN** 握手沒有宣告 fields 的 Server 上，執行 speclink new change demo --field ticket=PROJ-1
- **THEN** demo 建立成功，exit code 為 0，stderr 有一行說明這台 Server 沒有保存欄位

<!-- @trace
source: host-free-fields
updated: 2026-11-13T21:57:16+08:00
-->

---
### Requirement: 以鍵標示文件的匯入包與匯出回應

Client Protocol SHALL 定義第二版的匯入包：`formatVersion` 為 2，`documents` 為陣列，每項含 `key`（字串，儲存契約的文件鍵）、`content`（字串）與 `digest`（字串，`sha256:` 加十六進位，內容的 SHA-256）。匯入端點 SHALL 依 `formatVersion` 接受第一版（以文件種類標示）與第二版；其他值 SHALL 以 refused 拒絕。第二版的匯入成功回應為 `scopeVersion`（整數）與 `documents`（整數，寫入的份數）；第一版的請求 SHALL 維持既有的回應形狀。Client Protocol SHALL 定義匯出端點：對專案底下 export 的 GET，回應為第二版的包加上 `scopeVersion`，documents 依鍵排序。typed client SHALL 提供匯出的方法與送出第二版匯入包的方法；Server 以「格式版本不認得」拒絕第二版時，用戶端 SHALL 能以第一版重送同一批內容。第一版的型別與其回應 SHALL 不變。

#### Scenario: 第二版的包匯入成功

- **WHEN** 對空的範圍送出 formatVersion 2、含三份文件的匯入請求
- **THEN** 回應是 200，payload 的 documents 是 3，並帶 scopeVersion

#### Scenario: 第一版的包照常可用

- **WHEN** 對空的範圍送出既有第一版形狀的匯入請求
- **THEN** 回應的形狀與既有行為相同，逐份列出文件與結果

#### Scenario: 不認得的格式版本

- **WHEN** 送出 formatVersion 3 的匯入請求
- **THEN** 回應的 reason 為 refused；範圍不變

#### Scenario: 匯出的回應

- **WHEN** 對含三份文件的範圍請求 GET export
- **THEN** 回應的 formatVersion 是 2，documents 有三項且依鍵排序，每項的 digest 等於其 content 的摘要，並帶 scopeVersion

#### Scenario: 匯出的回應可以原樣匯入

- **WHEN** 把匯出回應的 formatVersion 與 documents 當成匯入請求送到另一個空的範圍
- **THEN** 匯入成功，份數相同

#### Scenario: 舊 Server 拒絕第二版時改送第一版

- **WHEN** 用戶端對只認得第一版的 Server 送出第二版的包而被以 refused 拒絕
- **THEN** 用戶端以第一版重送相同的內容並成功

<!-- @trace
source: import-export-on-port
updated: 2026-11-14T22:04:44+08:00
-->

---
### Requirement: 認領的識別與時間欄位及釋放回應

變更清單（GET /changes 的每一項）與單 change 讀取回應（GET /changes/{name}）SHALL 在既有的 `claimedBy` 之外增列兩個選填欄位：`claimedById`（字串，meta 的 claimed_by_id）與 `claimedAt`（字串，meta 的 claimed_at 原樣）。兩者 SHALL 只在 meta 有對應的值時出現；沒有被認領的 change SHALL 三個欄位都不出現。既有欄位的名稱、型別與出現條件 SHALL 不變。

釋放認領的回應（DELETE /changes/{name}/claim）SHALL 是一個物件：`released`（布林，必填）與 `previousHolder`（字串，選填，釋放前的 claimed_by）。認領的回應（POST /changes/{name}/claim）SHALL 不變。

這些型別 SHALL 定義在 protocol 型別裡並出現在匯出的 JSON Schema。舊版用戶端遇到新欄位 SHALL 照常解析（忽略不認得的欄位）；新版用戶端讀不到 `claimedById` 或 `claimedAt` 時 SHALL 把它當成沒有記錄，SHALL NOT 失敗。

#### Scenario: 帶識別的認領出現在兩個讀取回應

- **WHEN** change demo 的 meta 有 claimed_by "Alice"、claimed_by_id "u_1"、claimed_at "2026-11-18T10:00:00+00:00"，呼叫 GET /changes 與 GET /changes/demo
- **THEN** 兩個回應的 demo 都含 `claimedBy: "Alice"`、`claimedById: "u_1"`、`claimedAt: "2026-11-18T10:00:00+00:00"`

#### Scenario: 沒有識別時不出現 claimedById

- **WHEN** change demo 的 meta 有 claimed_by 與 claimed_at，沒有 claimed_by_id，呼叫 GET /changes/demo
- **THEN** 回應含 `claimedBy` 與 `claimedAt`，沒有 `claimedById` 這個鍵

#### Scenario: 沒有被認領時三個欄位都不出現

- **WHEN** 對一個沒有認領欄位的 change 呼叫 GET /changes/{name}
- **THEN** 回應沒有 `claimedBy`、`claimedById`、`claimedAt`，與引入新欄位之前逐位元相同

#### Scenario: 新版用戶端讀舊版 Server 的回應

- **WHEN** 新版用戶端解析一個只有 `claimedBy`、沒有另外兩個欄位的單 change 讀取回應
- **THEN** 解析成功，識別與時間視為沒有記錄

<!-- @trace
source: claim-release-and-output
updated: 2026-11-18T19:58:44+08:00
-->

---
### Requirement: 已封存清單的 delta capability 欄位

已封存清單回應的每個項目 SHALL 增列選填的 `deltaCapabilities`（camelCase、字串陣列、帶序列化預設值、空陣列時不序列化）：封存的文件裡有 delta spec 的 capability 名稱，依名稱遞增。它的個數 SHALL 等於同一個項目的 `specCount`。既有欄位的名稱、型別與值 SHALL 不變。不認得這個欄位的舊版用戶端 SHALL 照常解析回應；舊版 Server 的回應沒有它時，新版用戶端 SHALL 把它讀作空陣列，SHALL NOT 因此失敗，也 SHALL NOT 為了補上它而對每個項目另外發請求。

#### Scenario: 項目帶出 capability 名稱

- **WHEN** 已封存變更 `2026-11-22-add-two` 對 auth 與 billing 各有一份 delta spec，請求已封存清單
- **THEN** 這一項含 `"deltaCapabilities":["auth","billing"]`，`specCount` 是 2

#### Scenario: 沒有 delta spec 的項目不帶這個欄位

- **WHEN** 已封存變更 `2026-11-10-old-one` 沒有任何 delta spec，請求已封存清單
- **THEN** 這一項沒有 `deltaCapabilities` 鍵，`specCount` 是 0

#### Scenario: 新舊版本互相解析

- **WHEN** 以新增這個欄位之前的項目型別解析含 `deltaCapabilities` 的回應，再以新版的型別解析沒有這個欄位的回應
- **THEN** 兩次解析都成功；後者的 `deltaCapabilities` 是空陣列，既有欄位的值不變

<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 變更、討論與已封存清單的回應帶識別、階段與時間欄位

協定的回應型別 SHALL 增列下列選填欄位（皆 camelCase、serde default、沒有值時省略）：

- ChangeSummary：`whyExcerpt`（提案第一個 Why 段落裡第一個有內容的行的原文，規則與 verb-contract「清單的詳細輸出與 show 帶說明、階段與時間」的 `whyExcerpt` 相同）、`stage`（`proposed`、`in-progress` 或 `ready`）、`createdById`（metadata 的 `created_by_id`）、`readyAt`（就緒的日期，只在變更目前至少有一個任務並且全部勾完時有值）。
- ChangeStatus：`createdById` 與 `readyAt`，語意與 ChangeSummary 的相同。
- DiscussionInfo：`modifiedAt`（RFC 3339 的 UTC 時間、整秒）與 `createdById`（frontmatter 的 `created_by_id`）。
- ArchivedItem：`createdById`。

Server 端 SHALL 以引擎的同一組函式算出 `whyExcerpt`、`stage` 與 `readyAt`，SHALL NOT 另寫一份判斷。變更清單的回應 SHALL 在既有的那一次批次讀取裡取得算這些欄位所需的文件，SHALL NOT 為每個變更多發一次對儲存的呼叫。既有欄位的名稱、型別與出現條件 SHALL 不變。舊 Server 不送這些欄位時，client SHALL 以缺席容錯，SHALL NOT 偽造預設值；舊 client 收到這些欄位時 SHALL 能照常解析回應。桌面 app 的遠端變更清單 SHALL 把 `whyExcerpt` 帶到卡片的描述列，與本機專案的卡片相同。

#### Scenario: 新欄位序列化與舊回應相容

- **WHEN** 序列化一筆 `whyExcerpt`、`stage`、`createdById`、`readyAt` 都有值的 ChangeSummary，再序列化一筆四者皆缺的，並反序列化一筆沒有這四個鍵的舊回應
- **THEN** 前者的 JSON 含這四個 camelCase 鍵；後者的 JSON 不含這四個鍵；舊回應解析成功，四個欄位都是缺席

#### Scenario: 變更清單的回應帶出新欄位

- **WHEN** 變更 demo 的提案有 Why 段落、metadata 有 `created_by_id: u_1` 與 `ready_at`、3 個任務全部勾完，對 Server 發出取得變更清單的請求
- **THEN** 回應裡 demo 這一筆的 `whyExcerpt` 是 Why 段落的第一行、`stage` 是 `ready`、`createdById` 是 `u_1`、`readyAt` 是 `ready_at` 的日期部分

#### Scenario: 討論清單的回應帶出修改時間與識別

- **WHEN** 討論 auth-flow 的 frontmatter 有 `created_by_id: u_1`，對 Server 發出取得討論清單的請求
- **THEN** 回應裡 auth-flow 這一筆有 `modifiedAt`（RFC 3339、以 `Z` 結尾）與 `"createdById": "u_1"`

#### Scenario: 遠端專案的卡片有描述列

- **WHEN** 桌面 app 連到提供 `whyExcerpt` 的 Server，開啟看板
- **THEN** 提案有 Why 段落的變更卡顯示描述列，內容是 `whyExcerpt`；連到不提供這個欄位的舊版 Server 時描述列缺席

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 桌面清單與單一變更資料帶階段、建立者識別、就緒日與修改時間

桌面資料源交給前端的資料 SHALL 增列下列選填欄位（皆 camelCase）：

- 變更清單的每一項：`stage`（`proposed`、`in-progress` 或 `ready`）與 `createdById`。本機專案 SHALL 由桌面 core 以引擎的階段函式與 metadata 填入；沒有識別時 `createdById` SHALL 為 null；metadata 損壞的項目 SHALL NOT 帶 `stage`。遠端專案 SHALL 取自 Server 變更清單回應的同名欄位，回應沒有時欄位缺席。
- 單一變更的資料：`readyAt` 與 `createdById`。本機專案的 `readyAt` SHALL 只在變更目前至少有一個任務並且全部勾完、而且 metadata 記有就緒時間時有值（日期 `YYYY-MM-DD`），判定 SHALL 用引擎的同一條顯示規則；遠端專案 SHALL 取自 Server 單一變更回應的同名欄位。
- 討論清單的每一項：`modifiedAt`（RFC 3339 的 UTC 時間）與 `createdById`，本機與遠端 SHALL 皆取自引擎的討論資訊或 Server 的討論清單回應，缺席即省略。

這些欄位屬桌面資料源的組裝，SHALL NOT 改動 CLI 的 `--json` 輸出、Server 的回應與協定型別。前端對缺席的欄位 SHALL 以未知容錯：`stage` 缺席時自行推導、`createdById` 缺席時依名稱、`readyAt` 與 `modifiedAt` 缺席時不顯示對應的段落，SHALL NOT 偽造預設值。既有欄位 SHALL 不變。

#### Scenario: 本機清單帶階段與識別

- **WHEN** 本機專案有變更 demo（任務 3/3、metadata 沒有 `created_by_id`），桌面 core 組出變更清單
- **THEN** demo 這一項的 `stage` 為 `ready`、`createdById` 為 null；其餘欄位與這條需求加入之前相同

#### Scenario: 本機單一變更資料的就緒日

- **WHEN** 本機專案的變更 demo 任務全部勾完、metadata 有 `ready_at: 2026-11-25T09:00:00+08:00`，桌面 core 回傳單一變更的資料；之後取消勾選一個任務再取一次
- **THEN** 第一次的 `readyAt` 為 `2026-11-25`；第二次沒有值

#### Scenario: 遠端清單沿用回應的欄位

- **WHEN** 桌面 app 連到變更清單回應帶 `stage` 與 `createdById`、討論清單回應帶 `modifiedAt` 的 Server
- **THEN** 前端收到的變更清單項與討論清單項帶同名欄位，值與回應相同；連到不提供這些欄位的舊版 Server 時欄位缺席，清單照常載入

<!-- @trace
source: desktop-uses-list-fields
updated: 2026-11-26T14:12:19+08:00
-->

---
### Requirement: 正式規格清單回應的摘要欄位

線上的正式規格清單回應裡，`specs` 的每一項 SHALL 在 `id` 與 `path` 之外增列四個選填欄位（鍵名 camelCase）：`purposeExcerpt`（字串）、`requirementCount`（整數）、`lastChange`（字串）、`lastChangeDate`（字串 `YYYY-MM-DD`）。四個欄位的意義與規則 SHALL 與 `speclink list --specs --json --detail` 的同名鍵相同。沒有值的欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或空字串佔位。`id` 與 `path` SHALL 不變。讀取端 SHALL 容許四個欄位全部缺席：舊版 Server 的回應只有 `id` 與 `path`，解讀它 SHALL NOT 失敗。這是讀取的回應，沒有版本衝突；離線與認證失效時的錯誤 SHALL 與加入這些欄位之前相同。

桌面協定的規格清單項 SHALL 這樣取得 Purpose 摘要與需求數：

- 本機專案：`requirementCount` 與 `purposeExcerpt` SHALL 與引擎對同一份規格輸出的值相同（引擎不輸出 `purposeExcerpt` 時，桌面的值是 null）；桌面既有的 `purposeTbd`、`traceCount` 與 `modifiedAt` SHALL 不變。
- 遠端專案：清單項 SHALL 帶上回應裡的 `requirementCount` 與 `purposeExcerpt`，並增列 `purposeTbd`（布林）：`purposeExcerpt` 以封存流程的佔位前綴開頭時為 true，否則為 false。連到舊版 Server 時回應沒有這些欄位，清單項 SHALL 只有名稱，SHALL NOT 帶 `purposeTbd`，清單照常載入。

#### Scenario: 回應帶出四個欄位

- **WHEN** 範圍的正式規格 auth 有 Purpose「登入與工作階段的行為契約。」、兩條需求，最新的 `@trace` 是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`；讀取端取得正式規格清單回應
- **THEN** auth 這一項含 `"purposeExcerpt": "登入與工作階段的行為契約。"`、`"requirementCount": 2`、`"lastChange": "add-sso"`、`"lastChangeDate": "2026-11-20"`

#### Scenario: 沒有值的欄位缺席

- **WHEN** 正式規格 search 沒有 `## Purpose` 段也沒有任何 `@trace`，有三條需求
- **THEN** search 這一項有 `id`、`path` 與 `"requirementCount": 3`，沒有 `purposeExcerpt`、`lastChange`、`lastChangeDate` 這三個鍵

#### Scenario: 解讀舊版 Server 的回應

- **WHEN** 回應的每一項只有 `id` 與 `path`
- **THEN** 解讀成功，四個欄位都是沒有值

#### Scenario: 桌面的遠端規格清單項帶摘要與佔位標記

- **WHEN** Desktop 載入一個遠端專案的規格清單，回應裡 auth 的 `purposeExcerpt` 是「登入與工作階段的行為契約。」、`requirementCount` 是 2，legacy 的 `purposeExcerpt` 以封存流程的佔位前綴開頭
- **THEN** auth 的清單項帶 `purposeExcerpt`、`requirementCount` 2 與 `purposeTbd` false；legacy 的清單項的 `purposeTbd` 是 true

#### Scenario: 桌面本機的值與引擎相同

- **WHEN** 對同一個本機專案，Desktop 載入規格清單，並執行 `speclink list --specs --json --detail`
- **THEN** 每一份規格在兩邊的 `requirementCount` 相同；`purposeExcerpt` 在引擎有輸出時兩邊相同，引擎不輸出時桌面的值是 null

<!-- @trace
source: spec-list-detail-fields
updated: 2026-11-28T15:40:51+08:00
-->

---
### Requirement: 已封存清單回應的說明欄位

線上的已封存清單回應裡，`archived` 的每一項 SHALL 增列一個選填欄位 `whyExcerpt`（字串，鍵名 camelCase）。它的意義與規則 SHALL 與 `speclink list --archived --json` 的同名鍵相同：已封存變更的提案第一個 Why 段落裡第一個有內容的行的原文，不截斷。沒有值時欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或空字串佔位。既有欄位的名稱、型別與出現條件 SHALL 不變。讀取端 SHALL 容許這個欄位缺席：舊版 Server 的回應沒有它，解讀 SHALL NOT 失敗，讀取端 SHALL NOT 偽造預設值；舊的讀取端收到這個欄位時 SHALL 能照常解析回應。這是讀取的回應，沒有版本衝突；離線與認證失效時的錯誤 SHALL 與加入這個欄位之前相同。

桌面協定的遠端已封存清單項 SHALL 把回應的 `whyExcerpt` 原樣帶到清單項，已封存卡片的描述列 SHALL 顯示它，與本機專案的卡片相同。回應沒有這個欄位時（舊版 Server，或該變更沒有 Why 內容），清單項 SHALL NOT 帶這個鍵，描述列缺席，清單照常載入。本機專案的已封存清單項 SHALL 不變。

#### Scenario: 回應帶出說明欄位

- **WHEN** 範圍有已封存變更 `2026-11-22-add-two`，它的提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」；讀取端取得已封存清單回應
- **THEN** 這一項含 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`，其餘欄位和加入這個欄位之前相同

#### Scenario: 沒有值時欄位缺席

- **WHEN** 已封存變更 `2026-11-10-old-one` 的封存文件裡沒有提案
- **THEN** 這一項序列化後沒有 `whyExcerpt` 這個鍵

#### Scenario: 解讀舊版 Server 的回應

- **WHEN** 回應的每一項都沒有 `whyExcerpt`
- **THEN** 解讀成功，每一項的這個欄位都是沒有值

#### Scenario: 桌面的遠端已封存卡片有描述列

- **WHEN** Desktop 連到提供 `whyExcerpt` 的 Server，載入已封存清單，其中 `2026-11-22-add-two` 的回應帶 `whyExcerpt`、`2026-11-10-old-one` 沒有
- **THEN** `2026-11-22-add-two` 的清單項帶同一個 `whyExcerpt`，卡片顯示描述列；`2026-11-10-old-one` 的清單項沒有這個鍵，卡片沒有描述列

#### Scenario: 桌面連到舊版 Server 時清單照常載入

- **WHEN** Desktop 連到不提供 `whyExcerpt` 的舊版 Server，載入已封存清單
- **THEN** 清單載入成功，每一張卡片都沒有描述列，名稱、日期與任務數照常顯示

<!-- @trace
source: archived-list-why-excerpt
updated: 2026-11-28T16:42:25+08:00
-->

---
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

<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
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

<!-- @trace
source: show-task-counts-and-archived
updated: 2026-11-30T13:17:39+08:00
-->

---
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

<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
### Requirement: 變更清單的回應帶待決問題數

協定的 ChangeSummary SHALL 增列一個選填欄位 `openQuestions`（非負整數，camelCase、serde default、沒有值時省略）：這個變更的設計文件裡還沒決定的問題數，意義與規則 SHALL 與 verb-contract「show 與清單的詳細輸出帶待決問題數」的 `openQuestions` 相同。設計文件不存在、沒有 `## Open Questions` 段落，或變更的 metadata 無法解析時欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或 0 佔位。

Server 端 SHALL 以引擎的同一個函式算出這個值，SHALL NOT 另寫一份判斷。變更清單的回應 SHALL 在既有的那一次批次讀取裡取得各變更的設計文件，SHALL NOT 為每個變更多發一次對儲存的呼叫。既有欄位的名稱、型別與出現條件 SHALL 不變；變更清單回應的 revision 與條件式請求的行為 SHALL 不變。單一變更的回應 SHALL NOT 增列這個欄位：連到遠端的 CLI 以既有讀到的設計文件算出它。

舊 Server 不送這個欄位時，client SHALL 以缺席容錯，SHALL NOT 偽造預設值；舊 client 收到這個欄位時 SHALL 能照常解析回應。離線或認證失效時，取得變更清單的請求 SHALL 與加入這個欄位之前相同地失敗。桌面 app 的畫面 SHALL NOT 因為這個欄位而改變。

#### Scenario: 新欄位序列化與舊回應相容

- **WHEN** 序列化一筆 `openQuestions` 是 2 的 ChangeSummary，再序列化一筆沒有值的，並反序列化一筆沒有這個鍵的舊回應
- **THEN** 前者的 JSON 含 `"openQuestions": 2`，沒有 snake_case 的鍵；後者的 JSON 不含這個鍵；舊回應解析成功，欄位是缺席

#### Scenario: 變更清單的回應帶出問題數

- **WHEN** Server 上的變更 add-demo 的設計文件有 2 個待決問題，變更 add-zero 的 `## Open Questions` 只寫一句「無。」，變更 add-other 沒有設計文件，client 取得變更清單
- **THEN** 回應裡 add-demo 這一筆的 `openQuestions` 是 2，add-zero 是 0，add-other 沒有這個鍵；三筆既有的欄位與值不變

#### Scenario: 不為每個變更多讀一次儲存

- **WHEN** 範圍裡有 3 個進行中的變更，各有設計文件，client 取得變更清單
- **THEN** Server 對儲存的讀取呼叫次數與這條需求加入之前相同

#### Scenario: 舊 Server、離線與認證失效

- **WHEN** client 分別連到一台不送 `openQuestions` 的舊版 Server、一台連不上的 Server，以及用一把失效的存取金鑰取得變更清單
- **THEN** 連到舊版 Server 時回應解析成功，每一筆的欄位都是缺席；另外兩種情況的失敗方式與加入這個欄位之前相同

#### Scenario: 桌面 app 的看板不變

- **WHEN** 桌面 app 連到提供 `openQuestions` 的 Server，開啟看板與變更詳情頁
- **THEN** 卡片與詳情頁的內容和連到不提供這個欄位的 Server 時相同

<!-- @trace
source: design-open-questions-count
updated: 2026-12-01T13:56:51+08:00
-->

---
### Requirement: 伺服器根由連線網址得出

用戶端 SHALL 以「伺服器根」辨認一台 Server，並把每個請求接在它後面。伺服器根由使用者給的網址（CLI 的連接 url、Speclink Desktop 的伺服器位址）依下列規則得出，CLI 與 Speclink Desktop SHALL 得出相同的結果：

- 網址 SHALL 以 `http://` 或 `https://` 開頭且有主機；否則得不出伺服器根。
- 路徑裡第一段 `/api/speclink/v1`（後面是 `/` 或網址的結尾）之前的部分是伺服器根；路徑沒有這一段時，整段路徑都屬於伺服器根。
- 協定與主機 SHALL 轉成小寫；路徑的大小寫與埠 SHALL 維持原樣。
- 結尾的 `/` SHALL 去掉。
- 帶查詢（`?`）或片段（`#`）的網址得不出伺服器根。
- 路徑含 `.` 或 `..` 區段（含把點寫成 `%2e` 的形式）、反斜線或控制字元的網址得不出伺服器根：HTTP 用戶端送出前會改寫這種路徑，請求會落在伺服器根以外。

API 根 SHALL 是伺服器根後面接 `/api/speclink/v1`。用戶端對下列位置的請求 SHALL 接在伺服器根後面：

- API 根底下的登入方式探索、身分查詢與範圍清單
- 專案底下的每一條路由與事件串流的相對路徑
- Server 根層的裝置登入端點與 `/auth/whoami`

Server 掛在網域根時，伺服器根 SHALL 等於 `協定://主機[:埠]`，每個請求的網址 SHALL 與沒有這條需求時相同。Server 收到的路徑 SHALL NOT 因這條需求改變：路徑前綴由 Server 前面的反向代理移除。CLI 的連接 url 得不出伺服器根時，CLI SHALL 以去掉前後空白與結尾 `/` 的原文辨認 Server 與它的憑證，SHALL NOT 改用只有協定與主機的位址。

#### Scenario: 帶前綴的連接 url 的探索請求

- **WHEN** CLI 的連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，執行登入方式的探索
- **THEN** 請求送到 `https://host.example.com/team/api/speclink/v1/auth-methods`；沒有請求送到 `https://host.example.com/api/speclink/v1/auth-methods`

#### Scenario: 掛在網域根的 Server 的請求不變

- **WHEN** CLI 的連接 url 是 `https://team.example.com/api/speclink/v1/projects/demo`，執行登入方式的探索與登入後的身分查詢
- **THEN** 兩個請求分別送到 `https://team.example.com/api/speclink/v1/auth-methods` 與 `https://team.example.com/api/speclink/v1/whoami`

#### Scenario: 網址得出的伺服器根

- **WHEN** 用戶端由一個網址計算伺服器根
- **THEN** 結果符合下表

##### Example: 伺服器根的計算

| 網址 | 伺服器根 | 說明 |
| ---- | -------- | ---- |
| `https://Host.Example.com/team/api/speclink/v1/projects/acme` | `https://host.example.com/team` | 主機轉小寫，切在 `/api/speclink/v1` 之前 |
| `https://host.example.com/team/` | `https://host.example.com/team` | 沒有標記，整段路徑都算，去掉結尾的 `/` |
| `https://host.example.com/Team` | `https://host.example.com/Team` | 路徑的大小寫不變 |
| `https://host.example.com/team/api/speclink/v1` | `https://host.example.com/team` | 標記在結尾 |
| `https://team.example.com/api/speclink/v1/projects/demo` | `https://team.example.com` | 掛在網域根，和 origin 相同 |
| `http://localhost:8080` | `http://localhost:8080` | 埠照原樣 |
| `https://host.example.com/team?x=1` | 得不出 | 帶查詢 |
| `https://host.example.com/team#top` | 得不出 | 帶片段 |
| `ftp://host.example.com/team` | 得不出 | 不是 http 或 https |
| `https://host.example.com/team/api/speclink/v1/projects/../../../../../other` | 得不出 | 路徑含 `..` 區段 |

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: 線上關卡欄位帶沿用時間

變更清單回應的每個項目與單筆變更回應裡的 `review` 與 `verify` 物件，在 `state` 為 `stamped` 且章記有沿用時間時，SHALL 增列選填的 `carriedAt`（字串，RFC 3339）。

- 章沒有這個記錄時 SHALL 不序列化。
- 不認得它的舊版用戶端 SHALL 照常解析回應；舊版 Server 沒有送時，新版用戶端 SHALL 讀作沒有記錄，SHALL NOT 報錯。
- Server SHALL 從既有的讀取結果回填，SHALL NOT 多發儲存呼叫。
- 蓋章請求的形狀 SHALL 不變；沒有新增任何寫入端點，因此沒有新的 revision 衝突。

#### Scenario: 單筆回應帶沿用時間

- **WHEN** 匯入 Server 的 demo，其審查章記有沿用時間，請求單筆變更回應
- **THEN** `review` 含 `carriedAt`，值與 metadata 相同

#### Scenario: 沒有記錄時不送

- **WHEN** demo 的章沒有沿用時間
- **THEN** 回應沒有 `carriedAt`，其他欄位不變

#### Scenario: 新舊版本互通

- **WHEN** 舊版用戶端收到帶 `carriedAt` 的回應，或新版用戶端收到沒有它的回應
- **THEN** 兩者都解析成功

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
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

<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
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

<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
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

<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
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

<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: 用戶端的請求可以由呼叫端送出

協定用戶端 SHALL 能以呼叫端給的送出函式取代自己的 HTTP 連線。兩種方式的請求與結果 SHALL 只差在怎麼送到 Server：

- 方法、路徑、查詢字串、內容、API 版本標頭與 repo 標頭 SHALL 相同；
- 經送出函式的請求 SHALL NOT 含 `Authorization`；
- 非 2xx 的回應 SHALL 以同一套規則翻成錯誤訊息與 reason；304 的處理相同；
- 握手的檢查相同：API 版本不相容、binding 缺失或多義時，SHALL NOT 送出動詞的請求。

200 到 299 與 304 以外、低於 400 的回應 SHALL 當成認不得的回應，SHALL NOT 採用它的內容，每一種請求都一樣。

CLI 與 Speclink Desktop 的請求、輸出與錯誤訊息 SHALL 維持不變，只有「名稱留在自己的路徑區段」與沒有宣告 repo 的 checkout 除外：握手確認的 repo key 不能放進標頭時，之後的請求不帶它。

#### Scenario: 兩種方式的請求相同

- **WHEN** 以 HTTP 連線與以送出函式各執行一次「寫入提案」，專案是 `acme`、repo 是 `backend`
- **THEN** 兩邊的方法、路徑、內容與 repo 標頭相同；只有前者有 `Authorization`

#### Scenario: 送出函式得到拒絕

- **WHEN** 送出函式回傳 409，內容的 reason 是 `refused`、message 是 `change 'demo' has unfinished tasks`
- **THEN** 用戶端得到的錯誤訊息與 reason，和直接連線收到同一個回應時相同

#### Scenario: 送出函式得到轉址

- **WHEN** 送出函式回傳 302，內容的形狀和正常的回應相同；分別執行讀取變更與取得規格快照
- **THEN** 兩者都回報認不得的回應，沒有再送出請求

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: 名稱留在自己的路徑區段

協定用戶端把變更、討論、capability、任務或工單的名稱放進請求的路徑時，SHALL 把它編碼成一個路徑區段：名稱裡的 `/`、`?`、`#`、`%` 與空白都以百分號編碼。文件的路徑（例如 `specs/<capability>`）SHALL 逐段編碼，段與段之間的 `/` 照留。Server 因此收到使用者寫的名稱，找不到就說找不到；一個名稱 SHALL NOT 使請求讀到、改到或刪掉它沒有寫出的對象。

以前名稱照原樣接進網址，`speclink discard "demo#x"` 在連到遠端的 checkout 會刪掉變更 `demo` 並回報成功。CLI、Speclink Desktop 與 createEngine 共用這條規則。

`.` 與 `..` 不能編碼成區段，這條需求不涵蓋這兩個名稱。createEngine 對所有名稱的保證見 node-sdk「createEngine 經 send 連到 Server」。

#### Scenario: 名稱含有 # 時丟棄變更

- **WHEN** Server 上有變更 demo，在連到它的 checkout 執行 `speclink discard "demo#x" --force`
- **THEN** exit code 是 1；stderr 和本機專案執行同一個指令相同；變更 demo 還在

##### Example: 名稱與路徑

| 名稱 | 丟棄變更的路徑 |
| --- | --- |
| `add-auth` | `/changes/add-auth?force=false` |
| `demo#x` | `/changes/demo%23x?force=false` |
| `demo?force=true#` | `/changes/demo%3Fforce%3Dtrue%23?force=false` |
| `../discussions/topic-one` | `/changes/..%2Fdiscussions%2Ftopic-one?force=false` |

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->