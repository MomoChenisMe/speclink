# verify-station Specification

## Purpose

驗證工單這個資料站的引擎語意：工單的建立與逐輪追加、讀取、frozen scope 與續輪 snapshot 的界定、蓋章守門與效果、以指紋錨判定章失效，以及放棄驗證與封存時的工單守門。本 capability 保證驗證章與審查章各自獨立、兩份工單可並存於同一 change，CLI 清單輸出的驗證欄位形狀被釘住，動詞在 remote 模式與本機同語意。

## Requirements

### Requirement: 驗證工單的建立與追加

系統 SHALL 提供 `speclink verify add-round <change> --stdin`:自 stdin 讀入一輪驗證內容,於 `speclink/changes/<change>/verify.md` 追加 `## Round N` 區段(工單不存在時建立)。每輪內容 SHALL 含 `**Scope**:` 檔案清單與零或多行分級 findings(CRITICAL/WARNING/SUGGESTION),骨架與審查工單同構、append-only。寫碼任務未全完成時 SHALL 拒絕(引擎守門,採 manual-task-marker 的寫碼任務全完成預測子)——工單語意限定為成品驗證(代碼成品),盤點輪不落工單;僅餘 `[M]` 手動測試任務未勾時 SHALL 放行。

新技能產生的 structured round SHALL 於 Scope 前同時包含 `**Phase**: discovery|validation` 與 `**Patch**: sha256:<hex>`。Phase 與 Patch 必須成對且格式合法;structured Round 1 只能是 discovery,後續 structured round 只能是 validation。只含既有 Scope/findings 的 legacy stdin SHALL 維持可讀,該輪 phase/patchHash 解析為 null。任何格式或輪次序列錯誤 SHALL 非零拒絕且工單零寫入。

#### Scenario: 寫碼任務未完成即拒絕落工單

- **WHEN** 對寫碼任務 4/5 的 change 執行 `verify add-round`
- **THEN** exit code 非零,stderr 說明驗證工單要求寫碼任務全數完成,無檔案建立

#### Scenario: 僅餘手動任務可落工單

- **WHEN** 對寫碼任務 4/4 全勾、一個 `[M]` 任務未勾且無工單的 change 執行 `verify add-round` 且 stdin 合法
- **THEN** exit code 0,`verify.md` 建立且含 `## Round 1`

#### Scenario: 首輪建立工單

- **WHEN** 對任務全數完成且無工單的 change 執行 `verify add-round` 且 stdin 合法
- **THEN** exit code 0,`verify.md` 建立且含 `## Round 1`

#### Scenario: 追加輪次不改寫既有輪

- **WHEN** 對已有 Round 1 的驗證工單再次執行 `verify add-round`
- **THEN** exit code 0,新增 `## Round 2` 且 Round 1 位元級不變

#### Scenario: 追加 structured validation

- **WHEN** 對已有 structured discovery Round 1 的工單追加 Phase=validation 且 Patch 合法的 Round 2
- **THEN** exit code 0,新增 `## Round 2`,stdout 確認 phase/patch 且 Round 1 位元級不變

#### Scenario: 第二個 discovery 被拒絕

- **WHEN** structured Round 1 已是 discovery,又追加 Phase=discovery
- **THEN** exit code 非零、stderr 說明後續輪只能是 validation,工單位元級不變

#### Scenario: phase 與 patch 必須成對

- **WHEN** stdin 只有 Phase 沒有 Patch
- **THEN** exit code 非零、stderr 說明兩欄必須同時存在,工單零寫入

#### Scenario: legacy round 保持相容

- **WHEN** stdin 只含既有 Scope 與 findings,不含 Phase/Patch
- **THEN** add-round 維持成功行為,該輪 phase 與 patchHash 解析為 null

#### Scenario: 內容缺少 Scope

- **WHEN** stdin 內容不含 `**Scope**:` 行
- **THEN** exit code 非零,stderr 說明格式要求,工單不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 驗證工單的讀取

系統 SHALL 提供 `speclink verify show <change> [--json]`：人眼路徑將工單原文印至 stdout（`--no-color` 無 ANSI）；`--json` payload SHALL 含 `change:string`、`rounds:array`、`lastRound:object`。rounds 每項 SHALL 含 `index:number`、`phase:string|null`、`patchHash:string|null`、`scope:string[]`、`findings:array`；findings 每項 SHALL 含 `severity:string`、`path:string`、`text:string`，lastRound 與 rounds 末項同形。Local fs、remote CLI、typed client 與 server response SHALL 輸出相同 camelCase 欄位與 null 語意。

#### Scenario: 讀取 JSON

- **WHEN** 對有兩輪的驗證工單執行 `verify show <change> --json`
- **THEN** exit code 0，`rounds` 長度 2，`lastRound.index` 為 2，structured 工單的 `lastRound.phase` 為 validation 且 `lastRound.patchHash` 為 `sha256:` digest

#### Scenario: legacy JSON 使用 null

- **WHEN** legacy 工單 round 不含 Phase／Patch，執行 `verify show --json`
- **THEN** phase 與 patchHash 明確輸出 null，既有 index、scope、findings 內容不變

#### Scenario: local 與 remote payload 同構

- **WHEN** 同一 structured 驗證工單分別經 local fs 與 remote server 讀取
- **THEN** 兩份 rounds／lastRound 的欄位集合、camelCase 名稱、null 與值逐項相同

#### Scenario: 無工單

- **WHEN** 對無驗證工單的 change 執行 `verify show`
- **THEN** exit code 非零，stderr 說明該 change 無驗證工單


<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 驗證 frozen scope 與續輪 snapshot

系統 SHALL 提供 `speclink verify scope <change>`，支援 `--json`、`--base <rev>`、`--candidate-hash <sha256>` 與可重複的 `--include-hunk <id>`，且 SHALL NOT 讀取 stdin。該動詞 SHALL 復用 change-diff-scope capability 的 Apply baseline、Host resolver、old/new hunk ranges、before／after hashes、human／JSON payload、hash-pinned selection 與 needsInput 規則，不得另寫 Git diff 演算法或以 touched 整檔替代。工單不存在時 phase 為 discovery；structured 工單存在時 phase 為 validation。

resolved scope SHALL 將 version 1 snapshot 原子寫入 `.speclink/review-scopes/<change>/verify-snapshots/<digest-hex>.json`。驗證站與審查站 SHALL 使用不同 snapshot namespace；`verify stamp`／`verify discard` 成功時只清除 verify snapshots，保留 Apply baseline 與 review snapshots。清除失敗只寫 stderr warning，不回滾工單／metadata mutation。

baseline 缺失／late／unavailable、dirty-at-start、active change path overlap、candidate hash 漂移、referenced snapshot 缺失，或 legacy 工單無法對應 snapshot時 SHALL fail closed：human 路徑非零並於 stderr 列可信 base、hash-pinned hunk selection、隔離 worktree或 discard 後重新 discovery 等適用處置；JSON 路徑 SHALL 以與 `review scope` 同構的 `state:"needsInput"` payload 寫至 stdout 後非零結束。失敗 SHALL 不新增 snapshot，也不得退回整檔 discovery。

#### Scenario: discovery scope 復用 Host resolver

- **WHEN** change 無 verify 工單、Apply baseline 可信且 touched candidate 可自動歸屬，執行 `verify scope --json`
- **THEN** exit code 0，payload 的 phase 為 discovery、state 為 resolved，file hunks 含 oldStart／oldLines／newStart／newLines，verify-snapshots 新增 patchHash 對應檔案

#### Scenario: validation 只凍結修正 patch

- **WHEN** structured Round 1 有兩筆 findings，主線只修正其中一檔後執行 `verify scope --json`
- **THEN** phase 為 validation，patch 只含從上輪 frozen afterText 起的 remediation 差異與其直接新增路徑，不含未修改的另一檔

#### Scenario: snapshot 缺失不退回 discovery

- **WHEN** verify ticket 的 lastRound.patchHash 存在但 referenced verify snapshot 已被移除
- **THEN** command 非零結束並說明無法精確驗收，工單不變且不得用 touched 整檔建立新 discovery snapshot

#### Scenario: 兩站 snapshot 清理互不影響

- **WHEN** review 與 verify snapshots 同時存在且 `verify stamp` 成功
- **THEN** verify snapshots 被清除，Apply baseline 與 review snapshots 位元級不變


<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 驗證蓋章守門與蓋章效果

系統 SHALL 提供 `speclink verify stamp <change> [--accept]`,守門與審查站同一條:寫碼任務全數完成(manual-task-marker 預測子)＋工單末輪零未解必修 findings。必修 SHALL 以嚴重度界定:CRITICAL 與 WARNING 級為必修、擋乾淨蓋章;SUGGESTION 級 SHALL NOT 擋章——末輪僅含 SUGGESTION 級 findings 時蓋章照常放行。`--accept` SHALL 僅豁免必修條件。通過時 SHALL 於同一原子寫入內:將 `verified_at`/`verified_by`/`verified_with`/`verified_tasks_total`(蓋章時全任務總數,含 `[M]` 任務)/`verified_scope` 寫入 `.meta.yaml` 並刪除 `verify.md`,不得出現「章已寫而工單仍在」的中間狀態;canonical mutation 成功後 SHALL 依「驗證 frozen scope 與續輪 snapshot」清理 verify snapshots。工單刪除後其文字於 fs 模式僅存於 git 歷史;remote 模式的 store 不保留已刪文件內容,蓋章後工單文字不可回讀。

#### Scenario: 寫碼任務未完成即拒絕蓋章

- **WHEN** 對寫碼任務 4/5 的 change 執行 `verify stamp`
- **THEN** exit code 非零,stderr 說明寫碼任務未全數完成,metadata 與工單皆不變

#### Scenario: 僅餘手動任務可蓋章

- **WHEN** 寫碼任務全勾、一個 `[M]` 任務未勾且驗證工單末輪 findings 為空時執行 `verify stamp`
- **THEN** exit code 0,五個 verified 欄位寫入且 `verify.md` 刪除

#### Scenario: 末輪有未解 findings 且未帶 --accept

- **WHEN** 驗證工單末輪含至少一筆 CRITICAL 或 WARNING 級 findings 時執行 `verify stamp`
- **THEN** exit code 非零,stderr 點名未解必修數並提示 `--accept` 或先修正重驗

#### Scenario: 僅 SUGGESTION 的末輪乾淨蓋章

- **WHEN** 寫碼任務全數完成且驗證工單末輪僅含 SUGGESTION 級 findings 時執行 `verify stamp`(無 `--accept`)
- **THEN** exit code 0,五個 verified 欄位寫入且 `verify.md` 刪除;fs 模式下 SUGGESTION 紀錄留在工單的 git 歷史,remote 模式下工單文字不保留

#### Scenario: 乾淨蓋章

- **WHEN** 寫碼任務全數完成且末輪 findings 為空時執行 `verify stamp`
- **THEN** exit code 0,`.meta.yaml` 含五個 verified 欄位且 `verify.md` 不存在

##### Example: 蓋章寫入的任務錨

- **GIVEN** change 有 8 個任務,其中 7 個寫碼任務全數勾選、1 個 `[M]` 任務未勾,驗證工單 Round 1 的 findings 為空
- **WHEN** `verify stamp` 成功
- **THEN** `.meta.yaml` 內 `verified_tasks_total` 為 8(全任務總數)


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 驗證指紋錨與失效判定

蓋章時系統 SHALL 以驗證工單各輪 Scope 聯集記錄 `{ path, hash }` 至 `verified_scope`,路徑正規化與指紋分流規則(可以 UTF-8 讀取的檔為行尾 CRLF→LF 正規化後的 SHA-256;無法以 UTF-8 讀取的檔為原始位元組的 SHA-256)SHALL 與審查站位元級同構(共用同一實作)。失效判定同構:當前全任務總數不再等於蓋章時的 `verified_tasks_total`、或任一寫碼任務未完成、或任一 scope 檔內容不符(含缺檔)→ stale;補勾或取消勾 `[M]` 任務 SHALL NOT 影響判定。判定結果 SHALL NOT 以 CLI 專屬查詢欄位曝光;封存守門 SHALL 消費此判定(見 change-lifecycle 的封存的章失效守門);desktop 協定曝光維持既有紅線、不在本 change 接線。

#### Scenario: 蓋章後修改範圍檔

- **WHEN** 驗證蓋章成功後修改任一 scope 檔內容
- **THEN** 失效判定為 stale

#### Scenario: 非 UTF-8 scope 檔可蓋章

- **WHEN** 驗證工單 Scope 含一個存在的非 UTF-8 檔,其餘守門條件皆過,執行 `verify stamp`
- **THEN** 蓋章成功,`verified_scope` 記該檔原始位元組的 SHA-256

#### Scenario: 蓋章後補勾手動任務不失效

- **WHEN** 寫碼任務全完成、一個 `[M]` 任務未勾時驗證蓋章成功,之後將該 `[M]` 任務勾選
- **THEN** 失效判定仍為 fresh

#### Scenario: 行尾差異不觸發失效

- **WHEN** scope 檔內容僅行尾由 LF 變為 CRLF
- **THEN** 失效判定仍為 fresh


<!-- @trace
source: stamp-binary-fingerprint
updated: 2026-08-20
-->

---
### Requirement: 放棄驗證

系統 SHALL 提供 `speclink verify discard <change>`：刪除驗證工單、不寫任何 metadata，並依「驗證 frozen scope 與續輪 snapshot」清理 verify snapshots；無工單時非零 exit code。

#### Scenario: 放棄既有工單

- **WHEN** 對有驗證工單的 change 執行 `verify discard`
- **THEN** exit code 0，`verify.md` 不存在，`.meta.yaml` 不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 封存的驗證工單守門與雙工單並存

`speclink archive` 偵測到 `verify.md` 時 SHALL 預設拒絕，stderr 列三處置（verify stamp／verify discard／`--carry-verify` 明示帶走）；`--carry-verify` 時工單隨目錄移入封存區。review 與 verify 工單並存時 SHALL 並列兩組處置，`--carry-review` 與 `--carry-verify` 可同時帶。皆無工單時 archive 行為 SHALL 維持不變。

#### Scenario: 僅驗證工單時拒絕

- **WHEN** 對僅有 `verify.md` 的 change 執行 `speclink archive`
- **THEN** exit code 非零，stderr 含 stamp、discard 與 `--carry-verify` 三處置，change 未搬移

#### Scenario: 雙工單並存

- **WHEN** 對同時有 `review.md` 與 `verify.md` 的 change 執行 `speclink archive`
- **THEN** exit code 非零，stderr 並列審查與驗證兩組處置

#### Scenario: 明示帶走驗證工單

- **WHEN** 帶 `--carry-verify` 封存僅有驗證工單的 change
- **THEN** 封存成功，封存目錄內含 `verify.md`


<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: CLI 清單輸出的驗證欄位釘住

不帶 `--detail` 的 `speclink list --json` 的輸出 SHALL 不因 metadata 含任何 verified 欄位而改變形狀，與審查欄位的釘住規則同構。驗證狀態 SHALL 只在使用者明確帶上 `--detail` 時進入清單輸出（見 verb-contract「清單的詳細輸出」）。

#### Scenario: 帶驗證章的 change 不外洩新欄位

- **WHEN** 某 change 的 `.meta.yaml` 含全套 verified 欄位時執行 `speclink list --json`
- **THEN** 該 change 的 JSON 項目與無 verified 欄位的 change 具有相同的欄位集合

#### Scenario: 帶 --detail 時才出現驗證狀態

- **WHEN** 同一個 change 分別以 `speclink list --json` 與 `speclink list --json --detail` 列出
- **THEN** 前者的項目沒有 `verify` 鍵，輸出與引入 `--detail` 之前逐位元相同；後者的項目有 `verify` 鍵


<!-- @trace
source: verb-output-for-embedded
updated: 2026-11-18T21:38:05+08:00
-->

---
### Requirement: 驗證動詞的 remote 模式行為

verify 工單動詞於 remote workspace SHALL 經 store 文件管道讀寫，revision 衝突、離線或認證失效時以非零 exit code 與 stderr 訊息回報，行為與審查動詞家族一致。`verify scope` SHALL 在執行 agent 持有的 local checkout 操作共用 Apply baseline、touched 與 verify snapshots，只透過 typed remote client 取得 active changes／verify ticket；Server SHALL NOT 新增 Git diff endpoint，也 SHALL NOT 保存 host-local baseline／snapshot。remote read 失敗時 SHALL 零 sidecar effects；本地 Git 錯誤不得偽裝成 revision conflict。

#### Scenario: 離線時追加驗證輪

- **WHEN** remote workspace 離線狀態下執行 `verify add-round`
- **THEN** exit code 非零，stderr 回報連線錯誤，遠端與本地投影皆不變

#### Scenario: remote scope 仍使用 local checkout

- **WHEN** workspace 連線 Remote Store且 local checkout 有可信 baseline 與 touched records
- **THEN** `verify scope` 使用 local Host resolver 產生與 fs mode 同欄位的 payload，server 不收到 patch 或 snapshot

<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 驗證 finding 路徑落在工單範圍內

`speclink verify add-round <change> --stdin` SHALL 在寫入之前檢查本輪每一條 finding 的路徑，規則與審查工單相同。這項檢查排在既有的 change 存在檢查、寫碼任務守門與輪次序列檢查之前：同一份輸入同時違反多項時，先回報路徑違規；格式錯誤照舊回報同一則錯誤。規則如下：

- 路徑在最後一個冒號之後只剩行號寫法（例如 `src/a.rs:42`、`src/a.rs:42-50`、`src/a.rs:42-`、`src/a.rs:L42`），或以單獨的冒號結尾時 SHALL 拒絕。
- 路徑（`\` 正規化為 `/` 後）不在「工單既有各輪 `**Scope**:` 的聯集，加上本輪 `**Scope**:`」之內時 SHALL 拒絕。路徑位於規格目錄（預設 `speclink/`）或 `.speclink/` 之下時 SHALL 免除這一項——驗證站常把 Requirement 層級的 finding 錨定在 delta 規格檔上，這類路徑不進驗證 patch，複驗的範圍解析會略過它們。
- 與工單上一輪某條 finding 的 severity、路徑與描述完全相同的行（描述結尾的 `(accepted)` 標記不計），視為沿用的未解項，SHALL NOT 受上述兩項檢查。

違規時 SHALL 以非零 exit code 結束、stderr 逐一列出違規的路徑與原因，`verify.md` SHALL 零寫入、位元級不變。合法內容的成功行為與 stdout SHALL 維持既有輸出不變。remote 模式下 CLI SHALL 以同一套規則先讀取工單再檢查，違規時於送出前非零結束、stderr 帶違規路徑，server 端工單零寫入；離線、認證失效與 revision 衝突沿用既有 remote 動詞行為。

#### Scenario: 帶行號的路徑被拒

- **WHEN** 對任務全數完成、無工單的 change 寫入 discovery 輪，Scope 為 `src/a.rs`，finding 路徑寫成 `src/a.rs:7-9`
- **THEN** exit code 非零，stderr 點名 `src/a.rs:7-9` 帶有行號，`verify.md` 不建立

#### Scenario: 範圍外的程式碼路徑被拒

- **WHEN** 工單各輪與本輪 Scope 都不含 `src/caller.rs`，新 finding 的路徑為該檔
- **THEN** exit code 非零，stderr 點名該路徑不在工單範圍內，`verify.md` 位元級不變

#### Scenario: 錨定在 delta 規格檔的 finding 可接受

- **WHEN** 本輪 Scope 只含程式碼檔，新 finding 寫成 `- [CRITICAL] speclink/changes/demo/specs/auth/spec.md — Completeness: Requirement not found: 登入逾時`
- **THEN** exit code 0，該 finding 照原文寫入

#### Scenario: 早輪 Scope 內的路徑可接受

- **WHEN** Round 1 的 Scope 含 `src/b.rs`，Round 2 寫入一條路徑為 `src/b.rs` 的新 finding
- **THEN** exit code 0，`verify.md` 新增 `## Round 2`

#### Scenario: 沿用的已接受項不受檢查

- **WHEN** Round 1 有一條帶 `(accepted)` 的 finding，其路徑在檢查上線前已寫成帶行號，Round 2 原文沿用
- **THEN** exit code 0，該行照原文寫入 Round 2


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 蓋章記錄驗證輪數

`speclink verify stamp <change>` 守門通過時，系統 SHALL 在寫入其他章欄位的同一次原子寫入中，把 `verified_rounds` 寫入該 change 的 `.meta.yaml`：值為原有 `verified_rounds`（缺席視為 0）加上本次蓋章的驗證工單回合數，檔內 SHALL 只有一行 `verified_rounds`。帶 `--accept` 的蓋章 SHALL 同樣記錄。守門失敗時 SHALL NOT 改動 `verified_rounds`；放棄驗證（只刪工單、未蓋章）SHALL NOT 改動 `verified_rounds`。原有 `verified_rounds` 不是非負整數時，metadata 視為無法解析，蓋章 SHALL 以非零 exit code 拒絕且零寫入。

#### Scenario: 首次驗證蓋章記錄回合數

- **WHEN** change 的驗證工單有 2 個回合、寫碼任務全數完成、末輪零必修 findings，執行 `speclink verify stamp <change>`
- **THEN** exit code 為 0，`.meta.yaml` 含 `verified_rounds: 2` 與 `verified_at` 等章欄位，`verify.md` 已刪除

#### Scenario: 驗證章失效後重新蓋章累加輪數

- **WHEN** change 的 `.meta.yaml` 已有 `verified_rounds: 2`，章失效後重開的驗證工單有 3 個回合，再次執行 `speclink verify stamp <change>` 且守門通過
- **THEN** exit code 為 0，`.meta.yaml` 只有一行 `verified_rounds`，值為 5

#### Scenario: 驗證守門失敗不改輪數

- **WHEN** 驗證工單末輪有一條未解的 CRITICAL finding，執行 `speclink verify stamp <change>` 且未帶 `--accept`
- **THEN** exit code 非零，`.meta.yaml` 的 `verified_rounds` 與其他欄位皆不變，`verify.md` 仍存在

#### Scenario: 原有驗證輪數不是整數時拒絕

- **WHEN** change 的 `.meta.yaml` 含 `verified_rounds: -1`，執行 `speclink verify stamp <change>`
- **THEN** exit code 非零，stderr 說明該 change 的 metadata 無法解析，`.meta.yaml` 與 `verify.md` 皆不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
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


<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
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

<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
### Requirement: 驗證章於合併時沿用

`speclink review carry` 判定沒有任何檔需要複查時，系統 SHALL 在一次寫入中更新驗證章，讓它對合併後的內容有效。

更新的欄位：

- `verified_scope`：判為 `rechecked` 或 `sameEdit` 的檔改為目前內容的指紋；未結工單 Scope 裡原本不在章內、且仍存在的檔 SHALL 加入。
- `verified_missing`：已複查而不在工作目錄的檔 SHALL 從 `verified_scope` 移到這裡。
- `verified_commit`：改為目前的 HEAD。
- `verified_carried_at`：寫入沿用的時間，RFC 3339、帶時區。
- `verified_rounds`：有未結的驗證工單時，加上該工單的回合數。

不變的欄位：`verified_at`、`verified_by`、`verified_with`、`verified_tasks_total`、`verified_outstanding`。

- 驗證沒有章時，SHALL NOT 寫入任何 `verified_*` 欄位，也 SHALL NOT 刪除 `verify.md`。
- 有章且有未結的驗證工單時，SHALL 先刪除 `verify.md` 再寫入章；刪除工單失敗時 SHALL NOT 寫入章。
- 寫入章失敗時，章 SHALL 維持舊的指紋，封存守門因此照舊拒絕。
- 重新蓋章與清除章的每一條既有路徑 SHALL 一併移除 `verified_carried_at`。
- 失效判定的規則 SHALL 不變。

#### Scenario: 沿用後章有效

- **WHEN** `app.txt` 判為 `sameEdit`，執行 review carry 成功
- **THEN** `.meta.yaml` 的 `verified_scope` 記下 `app.txt` 目前內容的指紋，`verified_carried_at` 有值，`verified_at` 不變；失效判定為有效

#### Scenario: 複查工單被消耗並累加輪數

- **WHEN** 章的 `verified_rounds` 為 2，合併複查的驗證工單有 1 個回合且末輪零必修，執行 review carry 成功
- **THEN** `verify.md` 已刪除，`verified_rounds` 為 3，工單 Scope 裡的檔都在 `verified_scope`

#### Scenario: 複查後檔案已刪除

- **WHEN** 解衝突時刪除了章內的 `src/old.rs`，驗證工單的 Scope 含這個檔且末輪零必修
- **THEN** `verified_scope` 不含 `src/old.rs`，`verified_missing` 含它

#### Scenario: 只有另一站有章

- **WHEN** 只有另一站有章，執行 review carry 成功
- **THEN** `.meta.yaml` 沒有任何 `verified_*` 欄位

#### Scenario: 沿用之後再改檔仍會失效

- **WHEN** 沿用成功之後又修改 `app.txt`
- **THEN** 失效判定為過期，封存被拒

#### Scenario: 重新蓋章移除沿用記錄

- **WHEN** 帶有 `verified_carried_at` 的變更重新跑完驗證並執行 `speclink verify stamp demo`
- **THEN** `.meta.yaml` 沒有 `verified_carried_at`

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->