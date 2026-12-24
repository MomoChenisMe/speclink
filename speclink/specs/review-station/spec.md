# review-station Specification

## Purpose

審查工單這個資料站的引擎語意：工單的建立與逐輪追加、讀取、蓋章的守門條件與效果、以內容指紋錨判定章是否失效，以及放棄審查與封存時的未結工單守門。本 capability 保證章綁在被審查的內容上——內容一動章即失效，未結工單擋在封存前面，CLI 清單輸出的審查欄位形狀被釘住，動詞在 remote 模式與本機同語意。

## Requirements

### Requirement: 審查工單的建立與追加

系統 SHALL 提供 speclink review add-round <change> --stdin：自 stdin 讀入一輪審查內容，於 `speclink/changes/<change>/review.md` 追加 `## Round N` 區段（工單不存在時建立並自 Round 1 起算）。每輪內容 SHALL 含 `**Scope**:` repo-root 相對路徑清單與零或多行分級 findings（severity ∈ CRITICAL／WARNING／SUGGESTION）。

結構化新輪次 SHALL 同時含 `**Phase**: discovery|validation` 與 `**Patch**: sha256:<64 lowercase hex>`；兩欄只出現其一、phase token 無效或 hash 格式無效時 SHALL 非零拒絕且工單零寫入。工單首個結構化 round SHALL 為 discovery；已有結構化 round 後追加者 SHALL 為 validation。既有兩欄皆缺席的 legacy round SHALL 保持可建立、追加與解析；legacy ticket 後 SHALL 能追加 validation round。

輪次內容 SHALL 接受選填的套用規則記錄：至多一行 `**Rules**: extend|replace`（token 區分大小寫），以及零或多行 `**Rule**: <severity> <規則原文>`（severity ∈ CRITICAL／WARNING／SUGGESTION，其後至少一個空白與非空的規則原文；原文去頭尾空白後保存）。`**Rule**:` 行 SHALL 只出現在同輪帶 `**Rules**:` 的輪；帶 `**Rules**:` 的輪 SHALL 為 `**Phase**: discovery` 的結構化輪。違反任一條時 SHALL 非零拒絕、stderr 點名問題且工單零寫入；remote 模式由 server 以同一文法檢查，拒絕時回 `invalid_argument`（HTTP 400），CLI 非零退出，離線與認證失效時的行為與既有 add-round 相同。這兩種行皆為選填：不帶它們的輪次（含 legacy round）SHALL 照舊可建立、追加與解析。審查站與驗證站共用同一文法。

工單 SHALL 為 append-only：既有輪次不因追加而改寫。工單檔 SHALL NOT 註冊進 workflow schema，speclink status／validate 輸出 SHALL 不因工單存在而改變。

#### Scenario: 首輪建立 structured discovery 工單

- **WHEN** 對無工單的 change 執行 review add-round，stdin 含 Phase=discovery、合法 Patch、Scope 與 findings
- **THEN** exit code 0，`review.md` 建立且含 `## Round 1`、phase／patch 原文與 stdout 確認訊息

#### Scenario: 追加 validation 不改寫既有輪

- **WHEN** 對已有 structured Round 1 的工單追加 Phase=validation 的合法 Round 2
- **THEN** exit code 0，`review.md` 新增 `## Round 2` 且 Round 1 位元級不變

#### Scenario: 第二個 discovery 被拒絕

- **WHEN** structured Round 1 已是 discovery，又追加 Phase=discovery
- **THEN** exit code 非零、stderr 說明後續輪只能是 validation，工單位元級不變

#### Scenario: phase 與 patch 必須成對

- **WHEN** stdin 只有 Phase 沒有 Patch
- **THEN** exit code 非零、stderr 說明兩欄必須同時存在，工單零寫入

#### Scenario: legacy round 保持相容

- **WHEN** stdin 只含既有 Scope 與 findings，不含 Phase／Patch
- **THEN** add-round 維持既有成功行為，該輪 phase 與 patchHash 解析為 null

#### Scenario: change 不存在

- **WHEN** 對不存在的 change 執行 review add-round
- **THEN** exit code 非零，stderr 說明找不到變更，無檔案建立

#### Scenario: 內容缺少 Scope

- **WHEN** stdin 不含 `**Scope**:` 行
- **THEN** exit code 非零，stderr 說明格式要求，工單不變

#### Scenario: 首輪記錄套用規則

- **WHEN** 對無工單的 change 執行 review add-round，stdin 依序含 Phase=discovery、合法 Patch、`**Rules**: extend`、`**Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接`、`**Rule**: WARNING 新增的公開 API 要有對應的測試`、Scope 與 findings
- **THEN** exit code 0，`review.md` 的 `## Round 1` 逐字含這三行規則記錄，review show --json 的 rounds[0].rules 為 `{"baseline":"extend","critical":["所有 SQL 一律用參數化查詢，不得用字串拼接"],"warning":["新增的公開 API 要有對應的測試"],"suggestion":[]}`

#### Scenario: 規則記錄格式錯誤被拒絕

- **WHEN** discovery 輪的 stdin 帶格式錯誤的規則記錄
- **THEN** exit code 非零，stderr 點名該行的問題，工單零寫入（已存在者位元級不變）

##### Example: 拒絕的規則記錄

| stdin 中的規則記錄 | stderr 說明 |
| ------------------ | ----------- |
| `**Rules**: Extend` | baseline 只接受 extend 或 replace |
| `**Rules**: extend` 出現兩行 | 一輪只能有一行 `**Rules**:` |
| 只有 `**Rule**: WARNING 要有測試`，沒有 `**Rules**:` | `**Rule**:` 需要同輪的 `**Rules**:` |
| `**Rules**: extend` 與 `**Rule**: NOTE 要有測試` | severity 只接受 CRITICAL、WARNING、SUGGESTION |
| `**Rules**: replace` 與 `**Rule**: CRITICAL` | `**Rule**:` 缺少規則原文 |

#### Scenario: 規則記錄只能出現在 discovery 輪

- **WHEN** 工單已有 structured discovery Round 1，追加的 Phase=validation 輪帶 `**Rules**: extend`；或 stdin 為不含 Phase／Patch 的 legacy 內容卻帶 `**Rules**: extend`
- **THEN** exit code 非零，stderr 說明規則記錄只能出現在 discovery 輪，工單位元級不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 審查工單的讀取

系統 SHALL 提供 speclink review show <change> [--json]。人眼路徑 SHALL 將工單原文印至 stdout，`--no-color` 下不含 ANSI。`--json` payload SHALL 含 change:string、rounds:array、lastRound:object；rounds 每項 SHALL 含 index:number、phase:string|null、patchHash:string|null、rules:object|null、scope:string[]、findings:array；findings 每項 SHALL 維持 severity:string、path:string、text:string。lastRound SHALL 與 rounds 末項同形。

rules 非 null 時 SHALL 為 `{ baseline:string, critical:string[], warning:string[], suggestion:string[] }`：baseline 為該輪 `**Rules**:` 的 token（extend 或 replace），三個清單依嚴重度收錄該輪 `**Rule**:` 行的規則原文、保持出現順序，沒有對應行的清單為空陣列。該輪沒有 `**Rules**:` 行時（legacy round、驗證站技能寫的輪、複驗輪）rules SHALL 為 null。人眼路徑維持既有行為：原文照印，規則記錄行隨原文出現。

Local fs、remote CLI、typed client 與 server response SHALL 輸出相同 camelCase 欄位與 null 語意。phase／patchHash 與 rules 是刻意的 additive shape change；既有欄位名稱、型別與 findings 順序 SHALL 維持。server 回傳的輪次沒有 rules 欄位時（舊 server），remote CLI SHALL 視為 null；server 回傳的 baseline 不是 extend 或 replace 時，remote CLI SHALL 非零退出，stderr 說明這支 CLI 比 server 的工單格式舊，SHALL NOT 靜默略過。

#### Scenario: 讀取 structured 兩輪 JSON

- **WHEN** 工單含 discovery Round 1 與 validation Round 2，執行 review show <change> --json
- **THEN** exit code 0、stdout 為合法 JSON、rounds 長度為 2、lastRound.index 為 2、lastRound.phase 為 validation、lastRound.patchHash 為 `sha256:` digest

#### Scenario: legacy JSON 使用 null

- **WHEN** legacy 工單 round 不含 Phase／Patch，執行 review show --json
- **THEN** phase 與 patchHash 明確輸出 null，既有 index、scope、findings 內容不變

#### Scenario: local 與 remote payload 同構

- **WHEN** 同一 structured ticket 分別經 local fs 與 remote server 讀取
- **THEN** 兩份 rounds／lastRound 的欄位集合、camelCase 名稱、null 與值逐項相同

#### Scenario: 無工單

- **WHEN** 對無工單的 change 執行 review show
- **THEN** exit code 非零，stderr 說明該 change 無審查工單

#### Scenario: 讀取帶規則記錄的工單

- **WHEN** 工單的 discovery Round 1 帶 `**Rules**: replace` 與一行 `**Rule**: SUGGESTION 偏好以提早返回取代深層巢狀`，validation Round 2 不帶規則記錄，執行 review show <change> --json
- **THEN** rounds[0].rules 為 `{"baseline":"replace","critical":[],"warning":[],"suggestion":["偏好以提早返回取代深層巢狀"]}`，rounds[1].rules 與 lastRound.rules 為 null，其餘欄位與既有輸出相同

#### Scenario: 沒有規則記錄的工單輸出 null

- **WHEN** 工單只含不帶規則記錄的輪次（legacy 或 structured），分別經 review show --json 與 verify show --json 讀取
- **THEN** 每輪都有 rules 鍵且值為 null

#### Scenario: 舊 server 沒有 rules 欄位

- **WHEN** remote CLI 執行 review show --json，server 回傳的輪次不含 rules 欄位
- **THEN** exit code 0，CLI 輸出的每輪 rules 為 null

#### Scenario: server 回傳不認得的 baseline

- **WHEN** remote CLI 執行 review show --json，server 回傳某輪 rules.baseline 為 `strict`
- **THEN** exit code 非零，stderr 說明這支 CLI 比 server 的工單格式舊，stdout 不輸出 JSON


<!-- @trace
source: review-ticket-applied-rules
updated: 2026-10-15T09:31:43+08:00
-->

---
### Requirement: 蓋章守門與蓋章效果

系統 SHALL 提供 `speclink review stamp <change> [--accept]`。守門條件:(1) change 的寫碼任務全數完成(非 `[M]` 任務全數勾選;手動測試任務不計,見 manual-task-marker 的寫碼任務全完成預測子);(2) 工單末輪零未解必修 findings。必修 SHALL 以嚴重度界定:CRITICAL 與 WARNING 級為必修、擋乾淨蓋章;SUGGESTION 級 SHALL NOT 擋章——末輪僅含 SUGGESTION 級 findings 時蓋章照常放行。`--accept` SHALL 僅豁免條件 (2) 的必修部分。守門通過時系統 SHALL 於同一原子寫入內:將 `reviewed_at`/`reviewed_by`/`reviewed_with`/`reviewed_tasks_total`(蓋章時全任務總數,含 `[M]` 任務)/`reviewed_scope`(指紋清單)寫入該 change 的 `.meta.yaml`,並刪除 `review.md`。不得出現「章已寫入而工單仍存在」的中間狀態。工單刪除後其文字於 fs 模式僅存於 git 歷史;remote 模式的 store 不保留已刪文件內容,蓋章後工單文字不可回讀。

#### Scenario: 寫碼任務未全完成即拒絕

- **WHEN** change 的寫碼任務為 4/5 完成時執行 `review stamp`
- **THEN** exit code 非零,stderr 說明寫碼任務未全數完成並列計數(4/5),metadata 與工單皆不變

#### Scenario: 僅餘手動任務可蓋章

- **WHEN** change 的寫碼任務 4/4 全勾、一個 `[M]` 任務未勾,工單末輪 findings 為空時執行 `review stamp`
- **THEN** exit code 0,五個 reviewed 欄位寫入且 `review.md` 刪除

#### Scenario: 末輪有未解 findings 且未帶 --accept

- **WHEN** 工單末輪含至少一筆 CRITICAL 或 WARNING 級 findings 且執行 `review stamp`(無 `--accept`)
- **THEN** exit code 非零,stderr 點名未解必修數並提示 `--accept` 或先修正重審

#### Scenario: 僅 SUGGESTION 的末輪乾淨蓋章

- **WHEN** 寫碼任務全數完成且工單末輪僅含 SUGGESTION 級 findings 時執行 `review stamp`(無 `--accept`)
- **THEN** exit code 0,五個 reviewed 欄位寫入且 `review.md` 刪除;fs 模式下 SUGGESTION 紀錄留在工單的 git 歷史,remote 模式下工單文字不保留

#### Scenario: 帶保留蓋章

- **WHEN** 工單末輪含必修 findings 且執行 `review stamp --accept`
- **THEN** exit code 0,章寫入且工單刪除

#### Scenario: 乾淨蓋章

- **WHEN** 任務 5/5 完成且工單末輪 findings 為空時執行 `review stamp`
- **THEN** exit code 0,`.meta.yaml` 含五個 reviewed 欄位且 `review.md` 不存在

##### Example: 蓋章寫入的任務錨

- **GIVEN** change 有 5 個任務,其中 4 個寫碼任務全數勾選、1 個 `[M]` 任務未勾,工單 Round 2 的 findings 為空
- **WHEN** `review stamp` 成功
- **THEN** `.meta.yaml` 內 `reviewed_tasks_total` 為 5(全任務總數,含未勾的 `[M]` 任務)


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 內容指紋錨與失效判定

蓋章時系統 SHALL 以工單各輪 Scope 的聯集為範圍,逐檔記錄 `{ path, hash }` 至 `reviewed_scope`:path 為 repo-root 相對且以 `/` 分隔(Windows 路徑正規化後寫入);hash 依內容分流——可以 UTF-8 讀取的檔為行尾 CRLF→LF 正規化後的 SHA-256(與既有章逐位元組相容),無法以 UTF-8 讀取的檔為原始位元組的 SHA-256(不做行尾正規化)。聯集中已不存在於工作樹的檔(修正過程刪除或改名)SHALL 排除於指紋之外、不入 `reviewed_scope`,蓋章不因死檔而失敗;聯集全數不存在時 SHALL 拒絕蓋章(exit code 非零並列出檔案);存在但讀取發生 I/O 錯誤的檔 SHALL 仍使蓋章失敗(非 UTF-8 內容不是讀取失敗,走位元組指紋)。remote 模式下工作樹持有者 SHALL 於 stamp 請求明示宣告已不存在的檔(`missing` 清單),server SHALL 驗證「提交指紋的 path 集合 ∪ missing =工單聯集且兩者不相交」,分割不成立即拒;`missing` 缺席讀作空清單(既有嚴格集合相等)。失效判定 SHALL 為:當前全任務總數不再等於蓋章時的 `reviewed_tasks_total`、或任一寫碼任務未完成、或任一 scope 檔內容雜湊不符(含檔案已不存在)→ 該章判為過期(stale);全部相符 → 有效(fresh)。補勾或取消勾 `[M]` 任務 SHALL NOT 影響判定。判定結果 SHALL NOT 以 CLI 專屬查詢欄位曝光;封存守門 SHALL 消費此判定(見 change-lifecycle 的封存的章失效守門),其拒絕訊息得點名失效;desktop 協定曝光維持既有紅線、不在本 change 接線。

#### Scenario: 修正刪除早輪 scope 檔後仍可蓋章

- **WHEN** 工單 Round 1 的 Scope 含檔案 A 與 B,修正過程刪除 B 後寫碼任務全完成且末輪零 findings,執行 `review stamp`
- **THEN** 蓋章成功,`reviewed_scope` 僅含 A 的指紋,不含 B

#### Scenario: 聯集全數消失時拒絕蓋章

- **WHEN** 工單各輪 Scope 的所有檔案皆已不存在於工作樹,執行 `review stamp`
- **THEN** exit code 非零,stderr 列出已消失的檔案並指引還原或 `review discard`

#### Scenario: 非 UTF-8 scope 檔可蓋章

- **WHEN** 工單 Scope 聯集含一個存在的非 UTF-8 檔,其餘守門條件皆過,執行 `review stamp`
- **THEN** 蓋章成功,`reviewed_scope` 記該檔原始位元組的 SHA-256

#### Scenario: 蓋章後修改範圍檔

- **WHEN** 蓋章成功後修改任一 scope 檔的內容
- **THEN** 失效判定為 stale

#### Scenario: 蓋章後 binary 內容變動失效

- **WHEN** 含非 UTF-8 scope 檔蓋章成功後,該檔的位元組內容變動
- **THEN** 失效判定為 stale

#### Scenario: 蓋章後補勾手動任務不失效

- **WHEN** 寫碼任務全完成、一個 `[M]` 任務未勾時蓋章成功,之後將該 `[M]` 任務勾選
- **THEN** 失效判定仍為 fresh

#### Scenario: 蓋章後新增任務失效

- **WHEN** 蓋章成功後 tasks.md 新增一個任務(總數改變)
- **THEN** 失效判定為 stale

#### Scenario: 行尾差異不觸發失效

- **WHEN** scope 檔內容僅行尾由 LF 變為 CRLF
- **THEN** 失效判定仍為 fresh

##### Example: 指紋比對

- **GIVEN** `reviewed_scope` 含 `{ path: "crates/a/src/lib.rs", hash: H1 }` 且該檔現值雜湊為 H1
- **WHEN** 該檔追加一行後重新判定
- **THEN** 現值雜湊不為 H1,判定 stale

##### Example: 指紋分流表

| 檔案內容 | hash 規則 |
|----------|-----------|
| UTF-8 文字(LF) | CRLF→LF 正規化後 SHA-256 |
| UTF-8 文字(CRLF) | 與同內容 LF 版雜湊相同 |
| 非 UTF-8 位元組(如 PNG) | 原始位元組 SHA-256 |


<!-- @trace
source: stamp-binary-fingerprint
updated: 2026-08-20
-->

---
### Requirement: 放棄審查

系統 SHALL 提供 `speclink review discard <change>`：刪除工單、不寫任何 metadata。

#### Scenario: 放棄既有工單

- **WHEN** 對有工單的 change 執行 `review discard`
- **THEN** exit code 0，`review.md` 不存在，`.meta.yaml` 不變

#### Scenario: 無工單可放棄

- **WHEN** 對無工單的 change 執行 `review discard`
- **THEN** exit code 非零，stderr 說明無工單


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 封存的未結工單守門

`speclink archive` 偵測到 change 存在 `review.md` 時 SHALL 預設拒絕封存（exit code 非零），stderr 列出三種處置：完成蓋章（review stamp）、放棄審查（review discard）、或以 `--carry-review` 明示帶走。帶 `--carry-review` 時工單 SHALL 隨 change 目錄移入封存區。無工單時 archive 的行為與輸出 SHALL 維持既有位元級輸出不變（本需求僅在「工單存在」的新情境觸發，屬刻意的行為新增）。

#### Scenario: 有工單預設拒絕

- **WHEN** 對有 `review.md` 的 change 執行 `speclink archive`
- **THEN** exit code 非零，stderr 同時含 stamp、discard 與 `--carry-review` 三種處置指引，change 未被搬移

#### Scenario: 明示帶走

- **WHEN** 同上情境但帶 `--carry-review`
- **THEN** 封存成功，封存目錄內含 `review.md`

#### Scenario: 無工單行為不變

- **WHEN** 對無工單的 change 執行 `speclink archive`
- **THEN** 行為與導入本功能前完全一致


<!-- @trace
source: code-review-stage
updated: 2026-08-02
code:
  - AGENTS.md
  - CLAUDE.md
  - README.en.md
  - README.md
  - apps/desktop/core/src/cache.rs
  - apps/desktop/core/src/query.rs
  - apps/desktop/core/src/verbs.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src/App.tsx
  - apps/desktop/src/__tests__/store.test.ts
  - apps/desktop/src/__tests__/tauriDataSource.test.ts
  - apps/desktop/src/adapter/tauriDataSource.ts
  - apps/desktop/src/i18n/messages.ts
  - apps/desktop/src/store.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/review_verbs.rs
  - crates/speclink-core/assets/skills/review.md
  - crates/speclink-core/src/archive.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/inprogress.rs
  - crates/speclink-core/src/lib.rs
  - crates/speclink-core/src/listing.rs
  - crates/speclink-core/src/model.rs
  - crates/speclink-core/src/review.rs
  - crates/speclink-core/src/skills.rs
  - crates/speclink-core/src/store.rs
  - crates/speclink-core/src/teststore.rs
  - crates/speclink-core/src/util.rs
  - crates/speclink-core/tests/golden/assets.lock
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-core/tests/golden/remote-claude.marker.md
  - crates/speclink-core/tests/render_golden.rs
  - crates/speclink-fs/src/lib.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-node/src/store_bridge.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/client_errors.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/read_api.rs
  - crates/speclink-server/tests/review_api.rs
  - packages/ui/src/__tests__/reviewBadge.test.tsx
  - packages/ui/src/adapter.ts
  - packages/ui/src/components/ArchivedDrawer.tsx
  - packages/ui/src/components/ArchivedList.tsx
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/components/ReviewArchiveDialog.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/components/reviewStyle.tsx
  - packages/ui/src/i18n.tsx
  - packages/ui/src/index.ts
-->

---
### Requirement: CLI 清單輸出的相容性釘住

不帶 `--detail` 的 `speclink list --json` 的輸出 SHALL 不因 metadata 含任何 reviewed 欄位而改變形狀：含全套 reviewed 欄位的 change 與不含者 SHALL 序列化出同形（位元級同構的欄位集合）。審查狀態 SHALL 只在使用者明確帶上 `--detail` 時進入清單輸出（見 verb-contract「清單的詳細輸出」）。

#### Scenario: 帶章的 change 不外洩新欄位

- **WHEN** 某 change 的 `.meta.yaml` 含全套 reviewed 欄位時執行 `speclink list --json`
- **THEN** 該 change 的 JSON 項目與無 reviewed 欄位的 change 具有相同的欄位集合

#### Scenario: 帶 --detail 時才出現審查狀態

- **WHEN** 同一個 change 分別以 `speclink list --json` 與 `speclink list --json --detail` 列出
- **THEN** 前者的項目沒有 `review` 鍵，輸出與引入 `--detail` 之前逐位元相同；後者的項目有 `review` 鍵


<!-- @trace
source: verb-output-for-embedded
updated: 2026-11-18T21:38:05+08:00
-->

---
### Requirement: remote 模式下的動詞行為

review 動詞家族於 remote workspace SHALL 經 store 文件管道讀寫（工單與 metadata 皆不直接落地本地投影）。revision 衝突、離線或認證失效時 SHALL 以非零 exit code 與 stderr 訊息回報，行為與既有寫入動詞一致；本地 Context Projection 於下次讀取時反映最新工單狀態。

#### Scenario: 離線時追加輪次

- **WHEN** remote workspace 離線狀態下執行 `review add-round`
- **THEN** exit code 非零，stderr 回報連線錯誤，遠端與本地投影皆不變

<!-- @trace
source: code-review-stage
updated: 2026-08-02
code:
  - AGENTS.md
  - CLAUDE.md
  - README.en.md
  - README.md
  - apps/desktop/core/src/cache.rs
  - apps/desktop/core/src/query.rs
  - apps/desktop/core/src/verbs.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src/App.tsx
  - apps/desktop/src/__tests__/store.test.ts
  - apps/desktop/src/__tests__/tauriDataSource.test.ts
  - apps/desktop/src/adapter/tauriDataSource.ts
  - apps/desktop/src/i18n/messages.ts
  - apps/desktop/src/store.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/review_verbs.rs
  - crates/speclink-core/assets/skills/review.md
  - crates/speclink-core/src/archive.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/inprogress.rs
  - crates/speclink-core/src/lib.rs
  - crates/speclink-core/src/listing.rs
  - crates/speclink-core/src/model.rs
  - crates/speclink-core/src/review.rs
  - crates/speclink-core/src/skills.rs
  - crates/speclink-core/src/store.rs
  - crates/speclink-core/src/teststore.rs
  - crates/speclink-core/src/util.rs
  - crates/speclink-core/tests/golden/assets.lock
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-core/tests/golden/remote-claude.marker.md
  - crates/speclink-core/tests/render_golden.rs
  - crates/speclink-fs/src/lib.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-node/src/store_bridge.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/client_errors.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/read_api.rs
  - crates/speclink-server/tests/review_api.rs
  - packages/ui/src/__tests__/reviewBadge.test.tsx
  - packages/ui/src/adapter.ts
  - packages/ui/src/components/ArchivedDrawer.tsx
  - packages/ui/src/components/ArchivedList.tsx
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/components/ReviewArchiveDialog.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/components/reviewStyle.tsx
  - packages/ui/src/i18n.tsx
  - packages/ui/src/index.ts
-->

---
### Requirement: finding 路徑落在工單範圍內

`speclink review add-round <change> --stdin` SHALL 在寫入之前檢查本輪每一條 finding 的路徑。這項檢查排在既有的 change 存在檢查與輪次序列檢查之前：同一份輸入同時違反多項時，先回報路徑違規；格式錯誤照舊回報同一則錯誤。規則如下：

- 路徑在最後一個冒號之後只剩行號寫法（例如 `src/a.rs:42`、`src/a.rs:42-50`、`src/a.rs:42-`、`src/a.rs:L42`），或以單獨的冒號結尾時 SHALL 拒絕。
- 路徑（`\` 正規化為 `/` 後）不在「工單既有各輪 `**Scope**:` 的聯集，加上本輪 `**Scope**:`」之內時 SHALL 拒絕。此聯集與蓋章指紋範圍採同一定義。路徑位於規格目錄（預設 `speclink/`）或 `.speclink/` 之下時 SHALL 免除這一項——這類路徑本來就不進驗證 patch，複驗的範圍解析會略過它們。
- 與工單上一輪某條 finding 的 severity、路徑與描述完全相同的行（描述結尾的 `(accepted)` 標記不計），視為沿用的未解項，SHALL NOT 受上述兩項檢查。

違規時 SHALL 以非零 exit code 結束、stderr 逐一列出違規的路徑與原因，`review.md` SHALL 零寫入、位元級不變。合法內容的成功行為與 stdout SHALL 維持既有輸出不變。remote 模式下 CLI SHALL 以同一套規則先讀取工單再檢查，違規時於送出前非零結束、stderr 帶違規路徑，server 端工單零寫入；離線、認證失效與 revision 衝突沿用既有 remote 動詞行為。

#### Scenario: 帶行號的路徑被拒

- **WHEN** 對已有 Round 1（Scope 含 `src/a.rs`）的工單追加 validation 輪，新 finding 寫成 `- [WARNING] src/a.rs:42 — Correctness: 邊界未處理`
- **THEN** exit code 非零，stderr 點名 `src/a.rs:42` 帶有行號，`review.md` 位元級不變

#### Scenario: 範圍外的路徑被拒

- **WHEN** 本輪 Scope 為 `src/a.rs`、既有各輪 Scope 也不含 `src/caller.rs`，新 finding 的路徑為 `src/caller.rs`
- **THEN** exit code 非零，stderr 點名 `src/caller.rs` 不在工單範圍內，`review.md` 位元級不變

#### Scenario: 早輪 Scope 內的路徑可接受

- **WHEN** Round 1 的 Scope 含 `src/b.rs`，Round 2 驗證 patch 只改 `src/a.rs`，Round 2 寫入一條路徑為 `src/b.rs` 的新 finding
- **THEN** exit code 0，`review.md` 新增 `## Round 2`

#### Scenario: 規格目錄下的路徑免除範圍檢查

- **WHEN** Scope 只含 `src/a.rs`，新 finding 的路徑為 `speclink/changes/demo/design.md`
- **THEN** exit code 0，該 finding 照原文寫入

#### Scenario: 沿用的未解項不受檢查

- **WHEN** 舊工單 Round 1 已有 `- [WARNING] src/a.rs:12 — Correctness: x`，Round 2 原文沿用該行
- **THEN** exit code 0，該行照原文寫入 Round 2，不因帶行號被拒

#### Scenario: 反斜線路徑正規化後比對

- **WHEN** Scope 含 `src/a.rs`，新 finding 的路徑寫成 `src\a.rs`
- **THEN** 路徑正規化為 `src/a.rs` 後落在範圍內，exit code 0

#### Scenario: remote 模式同樣拒絕

- **WHEN** remote 模式下對工單追加一條範圍外路徑的 finding
- **THEN** CLI 非零結束、stderr 帶該路徑，不送出寫入，server 端工單零寫入


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 蓋章記錄審查輪數

`speclink review stamp <change>` 守門通過時，系統 SHALL 在寫入其他章欄位的同一次原子寫入中，把 `reviewed_rounds` 寫入該 change 的 `.meta.yaml`：值為原有 `reviewed_rounds`（缺席視為 0）加上本次蓋章的審查工單回合數，檔內 SHALL 只有一行 `reviewed_rounds`。帶 `--accept` 的蓋章 SHALL 同樣記錄。守門失敗時 SHALL NOT 改動 `reviewed_rounds`；放棄審查（只刪工單、未蓋章）SHALL NOT 改動 `reviewed_rounds`。原有 `reviewed_rounds` 不是非負整數時，metadata 視為無法解析，蓋章 SHALL 以非零 exit code 拒絕且零寫入。

#### Scenario: 首次蓋章記錄回合數

- **WHEN** change 的審查工單有 3 個回合、寫碼任務全數完成、末輪零必修 findings，執行 `speclink review stamp <change>`
- **THEN** exit code 為 0，`.meta.yaml` 含 `reviewed_rounds: 3` 與 `reviewed_at` 等章欄位，`review.md` 已刪除

#### Scenario: 章失效後重新蓋章累加輪數

- **WHEN** change 的 `.meta.yaml` 已有 `reviewed_rounds: 3`，章失效後重開的審查工單有 2 個回合，再次執行 `speclink review stamp <change>` 且守門通過
- **THEN** exit code 為 0，`.meta.yaml` 只有一行 `reviewed_rounds`，值為 5

#### Scenario: 守門失敗不改輪數

- **WHEN** 審查工單末輪有一條未解的 WARNING finding，執行 `speclink review stamp <change>` 且未帶 `--accept`
- **THEN** exit code 非零，`.meta.yaml` 的 `reviewed_rounds` 與其他欄位皆不變，`review.md` 仍存在

#### Scenario: 原有輪數不是整數時拒絕

- **WHEN** change 的 `.meta.yaml` 含 `reviewed_rounds: many`，執行 `speclink review stamp <change>`
- **THEN** exit code 非零，stderr 說明該 change 的 metadata 無法解析，`.meta.yaml` 與 `review.md` 皆不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 蓋章記錄程式碼的 commit

審查蓋章 SHALL 接受由呼叫端提供的 commit，並在寫入章欄位的同一次寫入裡把它記進 metadata 的 `reviewed_commit`。CLI 的 `speclink review stamp` SHALL 只在工單各輪 Scope 聯集的每個路徑在工作目錄的內容都和 checkout 目前的 HEAD 上相同時，以 HEAD 提供它（本機與 remote 模式皆然）：仍在工作目錄的路徑 SHALL 已在 HEAD 裡、而且和 HEAD 沒有未提交的差異；已不在工作目錄的路徑 SHALL 在 HEAD 上也不存在。任一路徑不符（有未提交的修改、是未追蹤或被忽略的檔、已刪除但 HEAD 上還在、帶 assume-unchanged 或 skip-worktree 標記）、讀不到 HEAD，或 git 的檢查本身失敗時，CLI SHALL 不提供，蓋章照常進行，stdout 與 stderr SHALL NOT 多出訊息。帶 assume-unchanged 或 skip-worktree 標記的檔即使內容沒有變也算不符：git 的差異比對看不到這種檔在本機的修改，無從證明內容相同。commit SHALL 是 7 到 64 個十六進位字元，否則蓋章 SHALL 以非零 exit code 拒絕且不寫入。引擎 SHALL NOT 讀取 git，SHALL NOT 檢查 commit 是否存在，SHALL NOT 以它判斷章是否有效：章的凍結判定仍然只看任務錨與內容指紋錨。清除章的每一條既有路徑 SHALL 一併清除 `reviewed_commit`。沒有提供 commit 時 SHALL NOT 寫入這個鍵。`speclink show <change> --json` SHALL 增列選填的 `review` 物件（`state`，以及蓋章後的 `stampedAt`、`rounds`、`tasksTotal` 與有值才出現的 `stampedBy`、`stampedWith`、`commit`）；這個關卡沒有工單也沒有章時 SHALL 不輸出 `review`，沒有任何記錄的變更輸出因此維持既有的位元級輸出；`speclink list --json` 的形狀 SHALL 維持不變。帶 `--detail` 時（`speclink show <change> --json --detail`），已蓋章的 `review` 物件 SHALL 另含 `scope`：蓋章時記下的每個檔的 `path` 與 `hash`（見 verb-contract「單筆變更的詳細輸出」）；不帶 `--detail` 時 `review` 物件 SHALL NOT 含 `scope`。蓋章的 stdout 與 exit code SHALL 維持既有的位元級輸出。

這是刻意的行為變更：變更前 CLI 只要讀得到 HEAD 就提供它，不看工作目錄；變更後 `reviewed_commit` 一出現，就代表那個 commit 上 Scope 聯集的內容等於蓋章時的內容。變更前蓋的章 SHALL NOT 被改寫。

#### Scenario: 蓋章記下 HEAD

- **WHEN** checkout 的 HEAD 是某個 commit，工單 Scope 聯集的每個檔都已提交、工作目錄沒有對它們的修改，對符合蓋章條件的 demo 執行 speclink review stamp demo
- **THEN** metadata 含 `reviewed_commit`，值是該 commit；stdout 與新增這條需求前相同

#### Scenario: Scope 的檔有未提交的修改時不記 commit

- **WHEN** 工單 Scope 聯集裡的 `src/a.rs` 在工作目錄有未提交的修改，對符合蓋章條件的 demo 執行 speclink review stamp demo
- **THEN** exit code 是 0，蓋章成功，metadata 有 `reviewed_at` 與 `reviewed_scope`，沒有 `reviewed_commit`；stdout 與 stderr 和記下 commit 時相同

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
- **THEN** 蓋章成功，metadata 沒有 `reviewed_commit`

#### Scenario: 清章時一併清除

- **WHEN** 已蓋章並記有 `reviewed_commit` 的 demo 經既有的路徑失去這個關卡的章
- **THEN** metadata 不再有 `reviewed_commit`

#### Scenario: commit 不影響凍結判定

- **WHEN** 蓋章後 checkout 前進到新的 commit，但 scope 內的檔案內容與任務數都沒有變
- **THEN** 這個關卡的章仍然判定為有效

#### Scenario: show --json 帶出關卡狀態

- **WHEN** 對已蓋章的 demo 執行 speclink show demo --json
- **THEN** 輸出的 review 物件含 state `stamped`、stampedAt、rounds、tasksTotal 與 commit

#### Scenario: 沒有工單也沒有章時 show 不輸出

- **WHEN** 對沒有審查工單也沒有審查章的變更執行 speclink show --json
- **THEN** 輸出沒有 review 鍵

#### Scenario: list --json 不變

- **WHEN** 比對蓋章前後 speclink list --json 的輸出形狀
- **THEN** 欄位集合相同

#### Scenario: 帶 --detail 時帶出蓋章時的指紋

- **WHEN** 對已蓋章、章記下 `src/a.rs` 指紋的 demo 分別執行 speclink show demo --json 與 speclink show demo --json --detail
- **THEN** 前者的 review 物件沒有 scope；後者的 review 物件含 scope，其中一項的 path 是 `src/a.rs`、hash 是章記下的指紋


<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
### Requirement: 審查蓋章記錄殘留的必修發現數與已不在的檔

`speclink review stamp <change>` 守門通過時，系統 SHALL 在寫入其他章欄位的同一次寫入裡，把 `reviewed_outstanding` 寫進該變更的 metadata：值是蓋章時工單最後一輪 severity 不是 SUGGESTION 的發現數（十進位的非負整數），數法 SHALL 與蓋章守門相同，行尾帶 `(accepted)` 的必修發現 SHALL 計入。沒有殘留時 SHALL 寫 `0`；帶 `--accept` 而有殘留時 SHALL 寫殘留的數量。

同一次寫入 SHALL 把蓋章時已不在的檔記進清單 `reviewed_missing`：本機蓋章時，是工單各輪 Scope 聯集裡已不在工作目錄的路徑；指紋由呼叫端提供的蓋章（remote 模式與內嵌宿主）時，是呼叫端宣告的 `missing`。路徑 SHALL 以 `/` 分隔、不重複、依字典順序排列。沒有這種檔時 SHALL NOT 寫入 `reviewed_missing`。章的凍結判定 SHALL NOT 看 `reviewed_missing`。

清除章的每一條既有路徑 SHALL 一併清除 `reviewed_outstanding` 與 `reviewed_missing`。重新蓋章後 metadata SHALL 各只有一份。守門失敗時 SHALL NOT 寫入這兩個鍵。原有的 `reviewed_outstanding` 不是非負整數時，metadata 視為無法解析，蓋章 SHALL 以非零 exit code 拒絕且零寫入。蓋章的 stdout、stderr 與 exit code SHALL 維持既有的位元級輸出。這兩個記錄的輸出見 verb-contract「已蓋章關卡的殘留發現數、蓋章時間與已不在的檔」。新增這條需求之前蓋的章沒有這兩個鍵，系統 SHALL NOT 回填。

#### Scenario: 乾淨的章記 0

- **WHEN** demo 的審查工單最後一輪只有 SUGGESTION 的發現，Scope 聯集的檔都在工作目錄，執行 speclink review stamp demo
- **THEN** exit code 是 0，metadata 含 `reviewed_outstanding: 0`，沒有 `reviewed_missing`

#### Scenario: 帶 --accept 的章記下殘留數

- **WHEN** demo 的審查工單最後一輪有 1 條 CRITICAL、1 條行尾帶 `(accepted)` 的 WARNING 與 3 條 SUGGESTION，執行 speclink review stamp demo --accept
- **THEN** exit code 是 0，metadata 含 `reviewed_outstanding: 2`

#### Scenario: 本機蓋章記下已不在的檔

- **WHEN** demo 的審查工單各輪 Scope 聯集是 `src/a.rs`、`src/old.rs`，蓋章時 `src/old.rs` 已不在工作目錄，在本機專案執行 speclink review stamp demo
- **THEN** metadata 的 `reviewed_scope` 只有 `src/a.rs`，`reviewed_missing` 是只含 `src/old.rs` 的清單

#### Scenario: 呼叫端宣告的 missing 記進章

- **WHEN** 內嵌宿主對 demo 蓋章，stdin 的 JSON 帶 `src/a.rs` 的指紋與 `"missing": ["src/old.rs"]`，兩者合起來等於工單的 Scope 聯集
- **THEN** 蓋章成功，metadata 的 `reviewed_missing` 是只含 `src/old.rs` 的清單

#### Scenario: 守門失敗時不寫

- **WHEN** demo 的審查工單最後一輪有一條未解的 WARNING，執行 speclink review stamp demo 且未帶 --accept
- **THEN** exit code 非零，metadata 沒有 `reviewed_outstanding` 與 `reviewed_missing`，工單仍存在

#### Scenario: 清章與重蓋

- **WHEN** 已蓋章、metadata 有 `reviewed_outstanding: 2` 與 `reviewed_missing` 的 demo 經既有的路徑失去這個關卡的章，之後以乾淨的工單重新蓋章，Scope 聯集的檔都在
- **THEN** 清章之後 metadata 沒有這兩個鍵；重新蓋章之後只有一行 `reviewed_outstanding: 0`，沒有 `reviewed_missing`

<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
### Requirement: 審查章於合併時沿用

`speclink review carry` 判定沒有任何檔需要複查時，系統 SHALL 在一次寫入中更新審查章，讓它對合併後的內容有效。

更新的欄位：

- `reviewed_scope`：判為 `rechecked` 或 `sameEdit` 的檔改為目前內容的指紋；未結工單 Scope 裡原本不在章內、且仍存在的檔 SHALL 加入。
- `reviewed_missing`：已複查而不在工作目錄的檔 SHALL 從 `reviewed_scope` 移到這裡。
- `reviewed_commit`：改為目前的 HEAD。
- `reviewed_carried_at`：寫入沿用的時間，RFC 3339、帶時區。
- `reviewed_rounds`：有未結的審查工單時，加上該工單的回合數。

不變的欄位：`reviewed_at`、`reviewed_by`、`reviewed_with`、`reviewed_tasks_total`、`reviewed_outstanding`。

- 審查沒有章時，SHALL NOT 寫入任何 `reviewed_*` 欄位，也 SHALL NOT 刪除 `review.md`。
- 有章且有未結的審查工單時，SHALL 先刪除 `review.md` 再寫入章；刪除工單失敗時 SHALL NOT 寫入章。
- 寫入章失敗時，章 SHALL 維持舊的指紋，封存守門因此照舊拒絕。
- 重新蓋章與清除章的每一條既有路徑 SHALL 一併移除 `reviewed_carried_at`。
- 失效判定的規則 SHALL 不變。

#### Scenario: 沿用後章有效

- **WHEN** `app.txt` 判為 `sameEdit`，執行 review carry 成功
- **THEN** `.meta.yaml` 的 `reviewed_scope` 記下 `app.txt` 目前內容的指紋，`reviewed_carried_at` 有值，`reviewed_at` 不變；失效判定為有效

#### Scenario: 複查工單被消耗並累加輪數

- **WHEN** 章的 `reviewed_rounds` 為 2，合併複查的審查工單有 1 個回合且末輪零必修，執行 review carry 成功
- **THEN** `review.md` 已刪除，`reviewed_rounds` 為 3，工單 Scope 裡的檔都在 `reviewed_scope`

#### Scenario: 複查後檔案已刪除

- **WHEN** 解衝突時刪除了章內的 `src/old.rs`，審查工單的 Scope 含這個檔且末輪零必修
- **THEN** `reviewed_scope` 不含 `src/old.rs`，`reviewed_missing` 含它

#### Scenario: 只有另一站有章

- **WHEN** 只有另一站有章，執行 review carry 成功
- **THEN** `.meta.yaml` 沒有任何 `reviewed_*` 欄位

#### Scenario: 沿用之後再改檔仍會失效

- **WHEN** 沿用成功之後又修改 `app.txt`
- **THEN** 失效判定為過期，封存被拒

#### Scenario: 重新蓋章移除沿用記錄

- **WHEN** 帶有 `reviewed_carried_at` 的變更重新跑完審查並執行 `speclink review stamp demo`
- **THEN** `.meta.yaml` 沒有 `reviewed_carried_at`

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->