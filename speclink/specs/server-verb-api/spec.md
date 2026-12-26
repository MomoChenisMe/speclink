# server-verb-api Specification

## Purpose

動詞在 server 側的 HTTP 端點面：validate 與 analyze 作為唯讀衍生查詢、DELETE change 走 discard 全語意、任務搬移與其重編號效果、討論寫入端點，以及開工標記的加入與成鏡像的移除、archive 與品質關卡工單讀取的完整結果回填。本 capability 保證寫入動詞限定於 editor 以上角色，且單一 change 的讀取回應攜帶 show 所需的組合欄位——remote 端不必靠多次請求拼湊。

## Requirements

### Requirement: validate 與 analyze 為唯讀衍生查詢端點

server SHALL 提供 GET /changes/{name}/validate 與 GET /changes/{name}/analyze：經 Command gateway 執行與本地相同的引擎運算（validate 固定 spec_driven schema、單 change；analyze 回完整 AnalyzeReport），回應為 typed DTO 附 scope ETag。兩端點 SHALL 對 reader 與 editor 皆可用、SHALL NOT 產生任何寫入或事件發布；change 不存在時 SHALL 回 404 與語義化訊息。同一 scope 內容下，端點回傳的驗證錯誤集合與 analyze findings SHALL 與本地 fs 模式對同一內容的結果一致。

#### Scenario: validate 結果與本地一致

- **WHEN** 對 server 上一個 proposal 缺 Why 段的 change 呼叫 GET /changes/{name}/validate
- **THEN** 回應列出與 fs 模式 speclink validate 同一 change 內容時相同的錯誤項，HTTP 200 且 scope revision 不前進

#### Scenario: reader 可執行唯讀動詞

- **WHEN** 以 reader role 的成員憑證呼叫 GET /changes/{name}/analyze
- **THEN** 回應為完整 AnalyzeReport（HTTP 200），不因 role 被拒

#### Scenario: 缺席 change 回 404

- **WHEN** 呼叫 GET /changes/no-such/validate
- **THEN** HTTP 404，body 含語義化訊息指出該 change 不存在

---

<!-- @trace
source: remote-verb-parity
updated: 2026-07-23
code:
  - apps/desktop/core/src/manage.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/adapter/remoteDataSource.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/convert.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/auth.rs
  - crates/speclink-server/src/events.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: DELETE change 為 discard 全語意

server SHALL 提供 DELETE /changes/{name}（force 布林 query 參數、預設 false）：執行 fail-closed meta 檢查、started-work guard、來源討論 unlink、change 全部文件的原子刪除與 touched 記錄清理。force=false 且該 change 帶開工痕跡（started_at 已蓋或任一任務已勾）時 SHALL 拒絕且無任何寫入，錯誤 reason SHALL 機器可判為需要 force 的拒絕；meta 損壞時 SHALL 拒絕（含 force=true）。刪除成功 SHALL 於同一提交單元發布事件使訂閱端收到 invalidate。

#### Scenario: 未開工 change 直接刪除

- **WHEN** 對無開工痕跡的 change 呼叫 DELETE /changes/{name}（force=false）
- **THEN** 該 change 的 meta 與全部 artifacts 自 scope 消失、後續 list 不含它，SSE 訂閱端收到 invalidate

#### Scenario: 已開工 change 需要 force

- **WHEN** 對已勾選任務的 change 呼叫 DELETE /changes/{name}（force=false）
- **THEN** 回拒絕錯誤且 reason 機器可判為需要 force，scope 內容零改動；改以 force=true 重呼叫則刪除成功

#### Scenario: 刪除連帶 unlink 來源討論

- **WHEN** 刪除一個由討論 promote 而來的 change
- **THEN** 該討論的 promoted_to 清單移除此 change 名（清單空時討論狀態回復），與刪除同次操作完成

---

<!-- @trace
source: remote-verb-parity
updated: 2026-07-23
code:
  - apps/desktop/core/src/manage.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/adapter/remoteDataSource.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/convert.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/auth.rs
  - crates/speclink-server/src/events.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: 任務搬移端點與重編號效果

server SHALL 提供 POST /changes/{name}/tasks/move（from、to 為 1-based checkbox ordinal，before 為可省略側別）：僅搬移 checkbox 行本身（群組標題與其他行不動），省略 before 時依方向推斷（向上插錨前、向下插錨後），成功後重算「數字.數字」編號前綴並一次寫回，效果與本地任務拖排逐位元一致。from/to 越界或該 change 無 tasks.md 時 SHALL 拒絕且無任何寫入。搬移成功 SHALL 發布事件使訂閱端收到 invalidate。

#### Scenario: 跨群組搬移重編號

- **WHEN** 對 tasks.md 含兩個編號群組的 change 呼叫 move 把第 1 個任務移到第 3 個任務之後
- **THEN** tasks.md 的該 checkbox 行落於錨行之後、兩群組的「數字.數字」前綴依新序重算，其餘行逐字元不變

#### Scenario: 越界拒絕零副作用

- **WHEN** 對只有 3 個任務的 change 呼叫 move（from=5）
- **THEN** 回拒絕錯誤指出索引超界，tasks.md 內容與 scope revision 皆不變

---

<!-- @trace
source: remote-verb-parity
updated: 2026-07-23
code:
  - apps/desktop/core/src/manage.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/adapter/remoteDataSource.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/convert.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/auth.rs
  - crates/speclink-server/src/events.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: 寫入動詞 editor 限定

DELETE /changes/{name} 與 POST /changes/{name}/tasks/move SHALL 檢查呼叫者 membership role：reader SHALL 收 403 且 reason 機器可判為權限不足、scope 零改動；editor 放行。capability 描述 SHALL 對 reader 將刪除與任務拖排標示為停用，validate/analyze 對全 role 標示可用。

#### Scenario: reader 的刪除被拒

- **WHEN** 以 reader role 憑證呼叫 DELETE /changes/{name}
- **THEN** HTTP 403、reason 機器可判為權限不足，該 change 完整保留

#### Scenario: capability 依 role 呈現

- **WHEN** reader 與 editor 各自完成 handshake 取得 capability 描述
- **THEN** reader 的描述中刪除與任務拖排為停用、validate/analyze 為可用；editor 的四項皆可用

<!-- @trace
source: remote-verb-parity
updated: 2026-07-23
code:
  - apps/desktop/core/src/manage.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/adapter/remoteDataSource.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/convert.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/auth.rs
  - crates/speclink-server/src/events.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: 討論寫入動詞端點補齊

server SHALL 補齊討論的寫入動詞端點：POST /discussions 的請求 SHALL 接受選填 slug 欄位並轉傳引擎（未帶時行為與現行完全相同，非法值由引擎拒絕並映射為語義化錯誤、不落檔）；DELETE /discussions/{slug} SHALL 以 force query 參數直通引擎 discard（0 輪即刪、有輪無 force 拒絕），並比照 change 刪除做 editor 限定（reader 收 403、scope 零改動）；POST /discussions/{slug}/link 與 POST /discussions/{slug}/seal SHALL 以 body 攜帶 change 名稱直通對應引擎命令。四者皆為 unit of work：成功寫入時 scope revision 前進、事件照引擎 outcome 發布；討論或 change 不存在時 SHALL 回 404 與語義化訊息。

#### Scenario: 建立討論轉傳 slug

- **WHEN** 以合法 slug 欄位呼叫 POST /discussions（topic 為中文）
- **THEN** HTTP 200，回應的 slug 為覆寫值、topic 為原文，server store 以該 slug 建檔；非法 slug 時回語義化錯誤且不落檔

#### Scenario: 討論 discard 的 guard 經端點生效

- **WHEN** 對 0 輪討論呼叫 DELETE /discussions/{slug}，再對有輪討論呼叫同端點（無 force）
- **THEN** 前者刪除成功、scope revision 前進；後者被拒且記錄完整保留、revision 不前進；帶 force=true 重呼叫則刪除成功

#### Scenario: reader 的討論刪除被拒

- **WHEN** 以 reader role 憑證呼叫 DELETE /discussions/{slug}
- **THEN** HTTP 403、reason 機器可判為權限不足，該討論完整保留

#### Scenario: link 與 seal 直通引擎

- **WHEN** 依序呼叫 POST /discussions/{slug}/link 與 POST /discussions/{slug}/seal，body 帶既有 change 名稱
- **THEN** 兩者 HTTP 200：link 後 change meta 的 from_discussion 鏈含該 slug，seal 後討論標記 promoted；不存在的討論或 change 回 404 與語義化訊息

<!-- @trace
source: remote-cli-parity
updated: 2026-07-31
code:
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_slug.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/backup_e2e.rs
  - crates/speclink-server/tests/discussion_routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/query_routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: 單 change 讀取回應攜帶 show 組合欄位

GET /changes/{name} 的回應 SHALL 攜帶七個選填欄位供 client 端 show 讀取與詳情呈現組合（皆 camelCase、serde default）：created SHALL 僅於該 change meta 同時具有 schema 與 created 時出現（引擎 ShowChange 的成對回報規則）；fromDiscussions SHALL 為 meta 的 from_discussion 鏈（空清單即省略）；deltaCapabilities SHALL 為該 change 的 delta spec capability 名單（空清單即省略）；createdBy、createdWith、startedAt、startedBy SHALL 各為 meta 的 created_by、created_with、started_at、started_by（缺席即省略）。七欄皆由 server 於既有路由自 meta 與 scope 文件組裝；舊 server 不送這些欄位時，client 的對應區塊 SHALL 維持缺席、SHALL NOT 偽造預設值。

#### Scenario: show 組合欄位隨單 change 讀取上 wire

- **WHEN** 對 meta 含 schema、created 與 from_discussion，且帶有一個 delta spec 的 change 呼叫 GET /changes/{name}
- **THEN** 回應含 created（等於 meta 的 created）、fromDiscussions（含該討論 slug）與 deltaCapabilities（含該 capability）；對 meta 無 created 且無鏈、無 delta spec 的 change，三個鍵皆不出現於回應

#### Scenario: meta 歸屬欄位隨單 change 讀取上 wire

- **WHEN** 對 meta 含 created_by、created_with 且已蓋開工章（started_at 與 started_by）的 change 呼叫 GET /changes/{name}，再對四欄皆缺的 change 呼叫同端點
- **THEN** 前者回應含 createdBy、createdWith、startedAt、startedBy 四鍵且值等於 meta；後者四鍵皆不出現

##### Example: 欄位組裝

| change meta 與文件 | GET /changes/{name} 額外欄位 |
| ------------------ | ---------------------------- |
| `schema: spec-driven`＋`created: 2026-07-29`＋`from_discussion: auth-scope`＋`specs/auth/spec.md` | `"created":"2026-07-29","fromDiscussions":["auth-scope"],"deltaCapabilities":["auth"]` |
| 上列再加 `created_by: Demo <d@e.com>`＋`started_at: 2026-08-25T00:00:00Z`＋`started_by: Demo <d@e.com>` | 額外再含 `"createdBy":"Demo <d@e.com>","startedAt":"2026-08-25T00:00:00Z","startedBy":"Demo <d@e.com>"` |
| `schema: spec-driven`（無 created、無鏈、無 delta spec、無歸屬欄位） | （七鍵皆缺席） |


<!-- @trace
source: remote-read-parity
updated: 2026-08-26
-->

---
### Requirement: 變更開工標記端點

server SHALL 提供 POST /changes/{name}/in-progress，經 Command gateway 直通引擎的開工標記命令：change 存在且未開工時以呼叫者認證身分蓋 started_at 與 started_by 進 meta、發布領域事件、scope revision 前進；change 不存在或已開工時 SHALL 維持引擎的靜默成功語意——HTTP 200、零文件寫入、零事件、revision 不前進。

#### Scenario: 首次蓋章寫入與事件

- **WHEN** 對未開工的 change 呼叫 POST /changes/{name}/in-progress
- **THEN** HTTP 200，meta 新增 started_at 與 started_by（呼叫者認證身分）、既有欄位逐字元保留，事件發布且 revision 前進

#### Scenario: 重複與未知名稱皆靜默成功

- **WHEN** 對已開工的 change 與不存在的 change 名稱各呼叫一次該端點
- **THEN** 兩者皆 HTTP 200，server 零文件寫入、零事件、revision 不前進，已開工者的首章逐字元保留

<!-- @trace
source: remote-cli-parity
updated: 2026-07-31
code:
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_slug.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/backup_e2e.rs
  - crates/speclink-server/tests/discussion_routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/query_routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: in-progress 標記移除端點與加入端點成鏡像

server SHALL 提供 DELETE /changes/{name}/in-progress 端點,與既有 POST /changes/{name}/in-progress 同資源、反向語意,並循既有動詞端點的認證與 binding 規則。守門 SHALL 由引擎同一裁決點執行,與本地 CLI 行為一致:零工作痕跡(已勾任務數為 0 且 touched 記錄兩清單皆空)時移除 started_* 三欄位,HTTP 200 回 Ack 並發佈變更退回事件(事件經 SSE 以 invalidation hint 流動);對未開工的 change SHALL 冪等成功——HTTP 200、零寫入、不 commit、不發事件。有工作痕跡時 SHALL 回 HTTP 409,error payload SHALL 含 camelCase 證據欄位:checkedTasks(數字,已勾任務數)與 touchedFiles(字串陣列,touched 記錄檔案清單聯集去重);不存在的 change SHALL 回 HTTP 404。既有 POST /changes/{name}/in-progress 端點的行為與回應 SHALL 不變。

#### Scenario: 零痕跡變更移除成功並發事件

- **WHEN** 認證通過的呼叫者對一個零工作痕跡的進行中 change 發 DELETE /changes/{name}/in-progress
- **THEN** HTTP 200 回 Ack,該 change 的 started_* 欄位消失且其餘 meta 內容不變,SSE 串流出現對應的 invalidation hint 事件

#### Scenario: 未開工變更冪等成功且不發事件

- **WHEN** 對一個從未開工的 change 發 DELETE /changes/{name}/in-progress
- **THEN** HTTP 200 回 Ack,無任何寫入與 commit,SSE 串流不出現新事件

#### Scenario: 有工作痕跡時回 409 與結構化證據

- **WHEN** 對一個已勾 2 個任務且 touched 記錄含 src/a.rs 的 change 發 DELETE /changes/{name}/in-progress
- **THEN** HTTP 409,error payload 的 checkedTasks 為 2、touchedFiles 為 ["src/a.rs"],該 change 的 meta 與 touched 記錄皆不變

##### Example: 證據欄位形狀

- **GIVEN** 一個 change 已勾任務數 3,touched 記錄檔案清單為 src/x.rs 與 docs/y.md
- **WHEN** 對其發 DELETE /changes/{name}/in-progress
- **THEN** 409 的 error payload 含 "checkedTasks": 3 與 "touchedFiles": ["src/x.rs", "docs/y.md"]

#### Scenario: 不存在的 change 回 404

- **WHEN** 對不存在的 change 名稱發 DELETE /changes/{name}/in-progress
- **THEN** HTTP 404,無任何寫入

<!-- @trace
source: revert-in-progress-to-proposed
updated: 2026-07-31
code:
  - apps/desktop/core/src/manage.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src-tauri/tests/remote_runtime.rs
  - apps/desktop/src/App.tsx
  - apps/desktop/src/__tests__/App.test.tsx
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/__tests__/tauriDataSource.test.ts
  - apps/desktop/src/adapter/remoteDataSource.ts
  - apps/desktop/src/adapter/tauriDataSource.ts
  - apps/desktop/src/i18n/messages.ts
  - apps/desktop/src/store.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/in_progress_remove.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-core/assets/skills/apply.md
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/inprogress.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/src/bridge.rs
  - crates/speclink-host/src/commit.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/error.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/src/device.rs
  - crates/speclink-remote/src/events.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/tests/reauth_retry.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/error.rs
  - crates/speclink-server/src/events.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - packages/ui/src/__tests__/discussionColumn.test.tsx
  - packages/ui/src/__tests__/discussionDrawer.test.tsx
  - packages/ui/src/__tests__/kanban.test.tsx
  - packages/ui/src/__tests__/revertBlockedDialog.test.tsx
  - packages/ui/src/__tests__/richDrawer.test.tsx
  - packages/ui/src/adapter.ts
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/components/DiscussionColumn.tsx
  - packages/ui/src/components/DiscussionDrawer.tsx
  - packages/ui/src/components/KanbanBoard.tsx
  - packages/ui/src/components/RevertBlockedDialog.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/i18n.tsx
  - packages/ui/src/index.ts
-->

---
### Requirement: archive 與工單讀取端點回填完整結果

封存端點 SHALL 自引擎的封存結果回填擴充欄位：datedName、各 capability 的 added／modified／removed／renamed 計數、snapshotCreated、archivedDiscussions（封存時一併封存的來源討論清單——僅含 Conclusion 已寫入而實際隨行封存者）、evidenceRecorded。review 與 verify 的工單讀取端點 SHALL 回填 content 為 store 中工單文件的原文全文。討論結論端點 SHALL 回填 restaleFlagged 為引擎打回重收的變更名清單，且於引擎順手封存討論（閉環觸發）時 SHALL 回填 autoArchived: true（camelCase 布林、未觸發時省略鍵）。討論轉出端點 SHALL NOT 回傳新變更的目錄位置——那是 store 端的檔案系統位置，對呼叫端無意義。上列端點的既有欄位、狀態碼與錯誤語意 SHALL 維持不變。

#### Scenario: 封存端點回填完整結果

- **WHEN** 對一筆就緒的變更呼叫封存端點且封存改動了規格
- **THEN** 200 回應含 datedName 與各 capability 的四項計數，其值與引擎在 store 中實際落地的封存效果一致

#### Scenario: 封存端點回填來源討論與證據旗標

- **WHEN** 封存一筆帶來源討論（該討論的衍生變更僅剩此筆）且無任務證據的變更
- **THEN** 回應的 archivedDiscussions 含該討論的 slug 與封存檔名，evidenceRecorded 為 false

#### Scenario: 工單讀取端點回填原文

- **WHEN** 對一筆存在工單的變更呼叫工單讀取端點（review 或 verify）
- **THEN** 200 回應的 content 等於該站工單文件的原文全文，rounds 與 lastRound 照舊在場

#### Scenario: 結論端點回填被打回的變更

- **WHEN** 對一份已轉出變更的討論呼叫結論端點，且該變更仍在進行中
- **THEN** 200 回應的 restaleFlagged 含該變更名

#### Scenario: 工單不存在時行為不變

- **WHEN** 對一筆無工單的變更呼叫工單讀取端點
- **THEN** 回應維持既有的 404 語意與錯誤形狀，不因欄位擴充而改變

#### Scenario: 討論結論端點回填順手封存事實

- **WHEN** 對閉環條件成立（promoted_to 非空且全數轉出變更已封存）的討論呼叫討論結論端點，再對閉環條件不成立的討論呼叫同端點
- **THEN** 前者 200 回應含 autoArchived: true 且該討論自 live 清單消失、出現於封存清單；後者回應無 autoArchived 鍵、討論維持於 live 清單


<!-- @trace
source: conclusion-gated-discussion-archive
updated: 2026-09-01
-->

---
### Requirement: task done 消費 touchedFiles 且 evidence 有唯讀端點

task done 端點 SHALL 消費請求 payload 的 touchedFiles 並作為 Host 解析的候選交給 Engine，SHALL NOT 丟棄；payload 未攜帶 touchedFiles 時 SHALL 視為無候選（沿無新髒檔語意），SHALL NOT 視為錯誤。server SHALL 提供該 change 的 evidence 唯讀端點：viewer 以上角色可讀，回應欄位為 camelCase 的 evidence 記錄集合；記錄缺席 SHALL 回空集合而非 not_found——缺席是正常狀態，SHALL NOT 讓讀取端以錯誤碼區分「change 存在但無 evidence」。端點 SHALL 以與 evidence show 動詞相同的引擎命令回答，名稱的解析 SHALL 相同：同名的進行中變更優先，否則最新的同名已封存變更；讀到已封存的變更時回應 SHALL 增列 `archivedAs`（字串，封存名稱）。每個成功的回應 SHALL 帶 `change`（字串：這份記錄所屬變更自己的名稱——進行中變更的名稱，或已封存變更的封存名稱去掉開頭日期後的名稱），讓用戶端分得出「以引擎命令回答的 server」與「只讀進行中變更的舊版 server」。進行中與已封存都沒有這個名稱時 SHALL 回應 not_found。

#### Scenario: task done 攜檔案後 evidence 端點可讀回

- **WHEN** 以 editor 角色對某任務執行 task done 且 payload 攜帶 touchedFiles，隨後以 viewer 角色讀取該 change 的 evidence 端點
- **THEN** 回應含該任務 entry，touchedFiles 與 payload 一致，欄位為 camelCase

#### Scenario: 無 evidence 回空集合

- **WHEN** 對存在但從未落 evidence 的 change 讀取 evidence 端點
- **THEN** 回應為成功的空集合，非 not_found；回應的 change 是該 change 的名稱

#### Scenario: evidence 端點讀已封存的變更

- **WHEN** 變更 demo 帶著記錄被封存後，請求 demo 的 evidence 端點
- **THEN** 回應含封存前的記錄集合、archivedAs（封存名稱）與 change（demo）

#### Scenario: 不存在的變更回 not_found

- **WHEN** 請求一個進行中與已封存都沒有的名稱的 evidence 端點
- **THEN** 回應是 404、reason 為 not_found


<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 變更清單回應攜帶建立者與來源討論欄位

GET /changes 的清單項 SHALL 沿既有的逐筆 meta 組裝路徑（startedAt 的同一條）補三個選填欄位：createdBy、created 與 fromDiscussions，語意與 wire 欄位定義一致（缺席或空清單即省略）。meta 解析失敗的 change SHALL 維持既有 metaError 容錯路徑，三欄不出現、清單不失敗。

#### Scenario: 清單項攜帶建立者與來源討論

- **WHEN** scope 內有一個 meta 含 created_by、created 與 from_discussion 的 change 與一個三者皆缺的 change，呼叫 GET /changes
- **THEN** 前者清單項含 createdBy、created 與 fromDiscussions；後者三鍵缺席；回應整體成功

<!-- @trace
source: remote-read-parity
updated: 2026-08-26
-->

---
### Requirement: 討論列表回應攜帶 promotedTo

GET /discussions 的每筆討論 SHALL 由 server 於 route 邊緣以引擎的 promoted_to 查詢函式組裝 promotedTo 欄位（空清單即省略）；引擎的討論列表結構與 CLI 的 discuss list --json 輸出 SHALL 維持逐位元不變。查詢失敗的單筆討論 SHALL 以欄位缺席容錯、列表不失敗。

#### Scenario: 已轉出與未轉出討論的列表欄位

- **WHEN** scope 內有一筆 promoted_to 含兩個 change 名的討論與一筆未轉出的討論，呼叫 GET /discussions
- **THEN** 前者含 promotedTo 且順序沿 frontmatter 累加順序；後者無 promotedTo 鍵；本地 CLI 的 discuss list --json 輸出與改動前逐位元相同

<!-- @trace
source: remote-read-parity
updated: 2026-08-26
-->

---
### Requirement: claim 端點持久化與 ownership 衝突語意

POST /changes/{name}/claim SHALL 經 Command gateway 直通引擎的 Claim 命令（移除回聲 stub）：認領成功時回應攜帶認領後的 claimedBy 且寫入隨 Unit of Work 落盤；同人重複認領回應成功且零寫入；已被他人認領 SHALL 回 HTTP 409、reason 為八值封閉 registry 既有的 refused、message 含目前持有人與建議動作（SHALL NOT 擴充 error reason registry）；change 不存在回 404；本端點 SHALL 比照其他寫入動詞為 editor 限定（reader 收 403、scope 零改動）。變更清單與單 change 讀取回應的 claimedBy SHALL 自 meta 的 claimed_by 組裝（未認領即省略），使認領跨重啟、跨裝置可見。

#### Scenario: 認領落盤且清單可見

- **WHEN** editor 對未認領的 change 呼叫 POST /changes/{name}/claim，隨後呼叫 GET /changes 與 GET /changes/{name}
- **THEN** claim 回應含呼叫者為 claimedBy；兩個讀取回應的該 change 皆含同值 claimedBy；server 重啟後讀取結果不變

#### Scenario: 他人認領衝突與 reader 拒絕

- **WHEN** 另一 editor 對已認領的 change 呼叫同端點，接著一位 reader 對未認領的 change 呼叫同端點
- **THEN** 前者收 409、reason 為 refused、message 含目前持有人、meta 零改動；後者收 403、scope 零改動

<!-- @trace
source: remote-claim-ownership
updated: 2026-08-27
-->

---
### Requirement: 討論列表回應攜帶 concluded

GET /discussions 的每筆討論 SHALL 由 server 於 route 邊緣以引擎的討論投影組裝 concluded 與 hold 兩個欄位（皆 camelCase 布林、恆填 true 或 false）：concluded 為 true 即該討論的 Conclusion 段已寫入內文（scaffold 佔位註解不算）；hold 為 true 即該討論的 frontmatter 帶 `hold: true` 行。GET /discussions/{slug} 回應的 info SHALL 攜帶同樣兩個欄位。判準 SHALL 只由引擎的 frontmatter 解析提供，server SHALL NOT 重讀檔或重複實作。引擎的討論列表結構與 CLI 的 discuss list --json 輸出 SHALL 維持逐位元不變。查詢失敗的單筆討論 SHALL 以欄位缺席容錯、列表不失敗。

#### Scenario: 已結論與未結論討論的列表欄位

- **WHEN** scope 內有一筆已寫入結論的 promoted 討論與一筆 Conclusion 仍為佔位註解的 promoted 討論，呼叫 GET /discussions
- **THEN** 前者含 concluded: true、後者含 concluded: false；本地 CLI 的 discuss list --json 輸出與改動前逐位元相同

#### Scenario: 保留中討論的列表欄位

- **WHEN** scope 內有一筆 frontmatter 帶 `hold: true` 的 promoted 討論與一筆無 hold 行的 open 討論，呼叫 GET /discussions；再對前者呼叫 GET /discussions/{slug}
- **THEN** 列表中前者含 hold: true、後者含 hold: false；單筆回應的 info 含 hold: true；本地 CLI 的 discuss list --json 輸出與改動前逐位元相同


<!-- @trace
source: discussion-hold-until-release
updated: 2026-09-10T17:15:24+08:00
-->

---
### Requirement: 討論結論端點轉傳保留旗標並回填 held

討論結論端點 SHALL 將請求的 hold 欄位直通引擎的結論命令（缺席即 false，行為與本變更前完全相同），並自引擎結果回填 held（camelCase 布林、僅 true 時出鍵）。hold 為 true 時 SHALL NOT 觸發閉環封存（回應無 autoArchived 鍵）、討論 SHALL 維持於 live 清單。判準、寫入與旗標清除 SHALL 由引擎執行，server 路由 SHALL NOT 重複實作。既有欄位、狀態碼與錯誤語意 SHALL 維持不變。

#### Scenario: 結論端點帶 hold 回填 held

- **WHEN** 對閉環條件原本成立（promoted_to 非空且全數轉出變更已封存）的討論以 hold: true 呼叫討論結論端點
- **THEN** HTTP 200，回應含 held: true 且無 autoArchived 鍵；該討論仍在 live 清單、不出現於封存清單；scope revision 前進

#### Scenario: 結論端點不帶 hold 行為不變

- **WHEN** 以只含 content 的請求呼叫討論結論端點
- **THEN** 回應與本變更前同形（無 held 鍵），閉環判斷結果與本變更前一致

<!-- @trace
source: discussion-spinout-hold
updated: 2026-09-07T17:58:41+08:00
-->

---
### Requirement: 轉出端點轉傳最後一刀旗標

POST /discussions/{slug}/promote、POST /changes（帶 fromDiscussion）與 POST /discussions/{slug}/seal SHALL 將請求的 last 欄位直通引擎對應的轉出命令（缺席即 false，行為與本變更前完全相同）；POST /discussions/{slug}/link SHALL 忽略 last、討論記錄逐位元不變。判準與旗標解除 SHALL 由引擎執行，server 路由 SHALL NOT 重複實作、SHALL NOT 重讀記錄。last 為 true 時對帶 hold 的討論轉出後，GET /discussions 該筆的 hold SHALL 為 false，其後最後一個轉出變更以封存端點封存時討論 SHALL 移入封存清單。既有回應欄位、狀態碼與錯誤語意 SHALL 維持不變；三端點皆為 unit of work，成功寫入時 scope revision 前進、事件照引擎 outcome 發布。

#### Scenario: promote 端點帶 last 解除 hold

- **WHEN** 對 frontmatter 帶 hold: true 的討論以 last: true 呼叫 POST /discussions/{slug}/promote；再對另一份帶 hold 的討論以不含 last 的請求呼叫同端點
- **THEN** 兩者 HTTP 200 且回應與本變更前同形；GET /discussions 中前者 hold 為 false、後者 hold 為 true；兩者 promotedTo 皆累加新變更名；scope revision 前進

#### Scenario: seal 端點帶 last 解除 hold 而 link 忽略

- **WHEN** 對帶 hold 的討論先以 last: true 呼叫 POST /discussions/{slug}/link，再以 last: true 呼叫 POST /discussions/{slug}/seal
- **THEN** link 後討論記錄逐位元不變（GET /discussions 該筆 hold 仍為 true）；seal 後該筆 hold 為 false 且標記 promoted；兩者 HTTP 200

#### Scenario: 帶 last 轉出後最後一個封存收走討論

- **WHEN** 對帶 hold 且結論已寫的討論以 last: true 呼叫 promote 端點建立唯一的轉出變更，再以封存端點封存該變更
- **THEN** 封存回應的隨行封存清單列該討論；GET /discussions 不再列它、封存清單列它

<!-- @trace
source: discussion-last-cut-release
updated: 2026-09-12T22:38:53+08:00
-->

---
### Requirement: 變更清單回應攜帶 delta capability 欄位

GET /changes 的清單項 SHALL 帶 deltaCapabilities，值與 GET /changes/{name} 回應的 deltaCapabilities 同源同規則：該變更 delta 規格的 capability 名稱，升冪。變更沒有 delta 規格時 SHALL 省略該鍵。

#### Scenario: 清單項攜帶 delta capability

- **WHEN** scope 內有一個帶 auth delta 規格的變更與一個沒有 delta 規格的變更，呼叫 GET /changes
- **THEN** 前者清單項含 deltaCapabilities: ["auth"]；後者清單項無 deltaCapabilities 鍵；回應整體成功

<!-- @trace
source: discuss-scout-in-flight-deltas
updated: 2026-09-17T10:13:18+08:00
-->

---
### Requirement: plan 唯讀衍生查詢端點

server SHALL 提供 GET /plan（scope 層級）：經 Command gateway 執行與本地相同的引擎 plan 計算，rank 來源 SHALL 為該 scope 的 board resource 文件（缺席、無法解析或非物件時視為全員缺 rank），回應為 typed DTO（waves、changes、next、skipped、unpromotedCuts，欄位與 CLI plan --json 同形，changes 每項九鍵含 `requirementOverlap` 與 `archiveAfter`，自引擎報告逐欄搬運）附 scope ETag。端點 SHALL 對 reader 與 editor 皆可用，SHALL NOT 產生任何寫入或事件發布。宣告依賴成環時 SHALL 回 HTTP 409、reason 為 refused（沿用封閉 error reason registry，SHALL NOT 新增 reason 值）、message 為引擎的成環訊息（含成環路徑）；成環以外的引擎一般錯誤 SHALL 維持既有映射。同一 scope 內容與同一 rank 圖下，回傳的配置順序、波次、requirementOverlap、archiveAfter 與 unpromotedCuts SHALL 與本地 fs 模式對同一內容的結果一致；unpromotedCuts SHALL 由同一個引擎計算自該 scope 的未封存討論，SHALL NOT 另寫一份分刀解析。

#### Scenario: reader 可讀 plan

- **WHEN** 以 reader role 憑證呼叫 GET /plan，scope 內 add-b 的 depends_on 含 add-a
- **THEN** HTTP 200，changes 內 add-a 在 add-b 之前、add-b 的 blockedBy 為 ["add-a"]，每項含 requirementOverlap 與 archiveAfter 鍵，附 scope ETag，revision 不前進

#### Scenario: rank 來自 board resource

- **WHEN** board resource 的 changes 段為 {"add-b":"b","add-a":"f"}，兩者無依賴且不重疊
- **THEN** GET /plan 的 changes 順序為 add-b、add-a（rank 字典序），波次皆為 1

#### Scenario: 壞 board 內容視為空圖

- **WHEN** board resource 內容為非 JSON 文字
- **THEN** GET /plan 仍 HTTP 200，順序依 change-plan 規定的缺 rank 順序（全員缺 rank；無人依賴且 task 數相同時即 created 升冪），不回錯誤

#### Scenario: 成環回 409

- **WHEN** add-a 與 add-b 互相 depends_on，呼叫 GET /plan
- **THEN** HTTP 409，reason 為 refused，message 為 `dependency cycle: add-a -> add-b -> add-a`，revision 不前進

#### Scenario: 同 requirement 重疊帶 archiveAfter

- **WHEN** scope 內 add-a 與 add-b 皆 MODIFIED 同一 capability 的同一 requirement，無依賴、無 rank、add-a 配置在前
- **THEN** GET /plan 的 add-b 項 archiveAfter 為 ["add-a"]、requirementOverlap 含 change 為 add-a 且 conflict 為 false 的一項，兩者 wave 皆為 1

#### Scenario: 回應帶尚未轉出的刀

- **WHEN** scope 內一份未封存討論 talk-a 的結論 Decision 含 ``**cut 1 `add-a`**: 第一刀`` 與 ``**cut 2 `add-b`**: 第二刀``，其 promoted_to 為 add-a，呼叫 GET /plan
- **THEN** HTTP 200，unpromotedCuts 恰一項，discussion 為 talk-a、cut 為 `cut 2`、title 為 `第二刀`、changes 與 unpromoted 皆為 ["add-b"]，revision 不前進


<!-- @trace
source: plan-unpromoted-cuts
updated: 2026-11-03T15:39:49+08:00
-->

---
### Requirement: 變更依賴寫入端點

server SHALL 提供 POST /changes/{name}/depends，body 為 { on: string[], remove: boolean }，經 Command gateway 直通引擎的依賴寫入命令，editor role 限定（reader 回 403）。change 不存在 SHALL 回 404。自依賴、任一 on 名稱不存在或已封存（非 remove 時）、非 remove 且加邊後成環 SHALL 回 HTTP 409、reason 為 refused（沿用封閉 error reason registry，SHALL NOT 新增 reason 值），message SHALL 為引擎原文，逐字與 fs 模式 `speclink change depends` 的 stderr 相同：自依賴為 `'<name>' cannot depend on itself`、不存在為 `cannot depend on '<x>': no active change with that name`、已封存為 `cannot depend on '<x>': it is already archived`、成環為 `dependency cycle: <name> -> … -> <name>`。守門失敗 SHALL 零寫入。實際改動 meta 時 SHALL 發布領域事件、scope revision 前進並發布 invalidate；冪等無改動時 SHALL HTTP 200、零寫入、零事件、revision 不前進。回應 SHALL 為 { change: string, dependsOn: string[] }（寫入後完整清單）附 scope ETag。

#### Scenario: editor 寫入前置

- **WHEN** editor 對 add-b 呼叫 POST /changes/add-b/depends，body { on: ["add-a"], remove: false }
- **THEN** HTTP 200、body 為 { change: "add-b", dependsOn: ["add-a"] }，add-b 的 meta 多一行 depends_on: add-a、其餘逐字元保留，事件發布且 revision 前進

#### Scenario: reader 被拒

- **WHEN** reader 呼叫同一端點
- **THEN** HTTP 403，meta 不變

#### Scenario: 不存在的 change

- **WHEN** editor 呼叫 POST /changes/ghost/depends，scope 內沒有 ghost
- **THEN** HTTP 404，reason 為 not_found，revision 不前進

#### Scenario: 守門失敗 409

- **WHEN** add-a 的 depends_on 含 add-b，old-change 已封存，editor 分別以 on ["add-b"] 呼叫 POST /changes/add-b/depends、以 on ["old-change"] 呼叫同一端點、以 on ["add-a"] 呼叫同一端點
- **THEN** 三次皆 HTTP 409、reason 皆為 refused，message 依序為 `'add-b' cannot depend on itself`、`cannot depend on 'old-change': it is already archived`、`dependency cycle: add-b -> add-a -> add-b`，meta 皆不變、revision 不前進

#### Scenario: 冪等重加

- **WHEN** 對已含 add-a 的 add-b 再次以 on ["add-a"] 呼叫
- **THEN** HTTP 200、dependsOn 為 ["add-a"]，零寫入、零事件、revision 不前進

<!-- @trace
source: add-change-plan-remote
updated: 2026-09-17T15:34:04+08:00
-->

---
### Requirement: 寫入端點一律要求 editor 角色

server SHALL 對專案範圍內每一個寫入請求（HTTP 方法不是 GET 或 HEAD）先檢查呼叫者的 membership role：reader SHALL 收 HTTP 403、錯誤封套的 reason 為 `permission_denied`，處理函式 SHALL NOT 執行、scope revision SHALL NOT 改變、SHALL NOT 產生領域事件；editor 放行，行為與本需求生效前相同。此檢查 SHALL 落在單一位置，並 SHALL 對之後新增的專案範圍寫入端點自動生效（預設擋下）。以 POST 傳輸的唯讀查詢 `POST /context` SHALL 排除在外，reader 可呼叫。未通過認證或非成員的請求 SHALL 維持既有的錯誤回應，不因本需求改變。

#### Scenario: reader 建立變更被拒

- **WHEN** 以 reader role 憑證呼叫 POST /changes，payload 為合法的變更名稱 `add-auth`
- **THEN** 回應為 HTTP 403、reason 為 `permission_denied`；之後以 editor 呼叫 GET /changes 的清單不含 `add-auth`，scope revision 與請求前相同

#### Scenario: CLI 顯示角色原因

- **WHEN** reader 在已 link 到 project `demo` 的資料夾執行 `speclink new change add-auth`
- **THEN** exit code 非 0，stderr 為 `Error: access denied — your role in project 'demo' is reader; this action needs the editor role; ask a project admin`；非成員執行同一指令時，stderr 為 `Error: access denied — actor is not a member of project 'demo'; ask a project admin`

#### Scenario: reader 勾任務被拒

- **WHEN** 以 reader role 憑證呼叫 POST /changes/{name}/tasks/1/done
- **THEN** 回應為 HTTP 403、reason 為 `permission_denied`；該變更的 tasks.md 內容與請求前逐字相同

#### Scenario: reader 寫入討論被拒

- **WHEN** 以 reader role 憑證呼叫 POST /discussions/{slug}/rounds，內容為合法的一輪
- **THEN** 回應為 HTTP 403、reason 為 `permission_denied`；該討論記錄與請求前逐字相同

#### Scenario: reader 取文件快照照常

- **WHEN** 以 reader role 憑證呼叫 POST /context
- **THEN** 回應成功，內容與以 editor 呼叫同一請求相同

#### Scenario: editor 寫入不受影響

- **WHEN** 以 editor role 憑證呼叫 POST /changes 建立 `add-auth`，再呼叫 POST /changes/add-auth/tasks/1/done
- **THEN** 兩個請求都成功，結果與本需求生效前相同

#### Scenario: 未認證的寫入維持既有錯誤

- **WHEN** 不帶 bearer token 呼叫 POST /changes
- **THEN** 回應與本需求生效前相同（HTTP 401、reason 為 `permission_denied`），不回 403

<!-- @trace
source: server-reader-write-guard
updated: 2026-10-07T22:21:31+08:00
-->

---
### Requirement: 變更 schema 寫入端點

server SHALL 提供 `POST /changes/{name}/schema`，body 為 `{ schema: string }`，經 Command gateway 直通引擎的 schema 切換命令，editor role 限定（reader 回 403）。change 不存在 SHALL 回 404。schema 解析不到、要切到沒有 specs 產出的 schema 而變更含 delta spec、變更有未結的驗證工單時 SHALL 回 HTTP 409、reason 為 refused（沿用封閉 error reason registry，SHALL NOT 新增 reason 值），message SHALL 為引擎原文，逐字與 fs 模式 `speclink change schema` 的 stderr 相同。schema 解析 SHALL 只看內建（server 不讀任何 client 或 server 本機的 user 層目錄）。守門失敗 SHALL 零寫入。實際改動 meta 時 SHALL 發布領域事件、scope revision 前進並發布 invalidate；與現值相同時 SHALL HTTP 200、零寫入、零事件、revision 不前進。回應 SHALL 為 `{ change: string, schema: string, previous: string, changed: boolean, verifyStampCleared: boolean }`，`verifyStampCleared` 表示這次寫入移除了驗證章，CLI 遠端模式據此印出與 fs 模式相同的第二行。

#### Scenario: editor 切換 schema

- **WHEN** editor 對 schema 為 spec-driven、沒有 delta 的 tidy 呼叫 `POST /changes/tidy/schema`，body `{ schema: "no-spec-change" }`
- **THEN** HTTP 200，body 為 `{ change: "tidy", schema: "no-spec-change", previous: "spec-driven", changed: true, verifyStampCleared: false }`，meta 的 `schema:` 行改變、其餘逐字元保留，事件發布且 revision 前進

#### Scenario: reader 被拒

- **WHEN** reader 呼叫同一端點
- **THEN** HTTP 403，meta 不變

#### Scenario: 不存在的 change

- **WHEN** editor 呼叫 `POST /changes/ghost/schema`，scope 內沒有 ghost
- **THEN** HTTP 404，reason 為 not_found，revision 不前進

#### Scenario: 守門失敗 409

- **WHEN** 變更 c 含 auth 的 delta spec，editor 分別以 `{ schema: "no-spec-change" }` 與 `{ schema: "no-such-flow" }` 呼叫 `POST /changes/c/schema`
- **THEN** 兩次皆 HTTP 409、reason 皆為 refused，message 與 fs 模式 `speclink change schema` 對應情境的 stderr 逐字相同，meta 皆不變、revision 不前進

#### Scenario: 冪等切換

- **WHEN** 對 schema 已是 spec-driven 的 c 以 `{ schema: "spec-driven" }` 呼叫
- **THEN** HTTP 200、`changed` 為 false，零寫入、零事件、revision 不前進

<!-- @trace
source: change-schema-verb
updated: 2026-10-22T16:43:20+08:00
-->

---
### Requirement: 討論詳情回應攜帶分刀

GET /discussions/{slug} 的回應 SHALL 攜帶 `cuts`（形狀依 client-protocol「討論詳情回應的分刀 payload」），live 與已封存的記錄皆然。`cuts` SHALL 只由引擎的分刀解析計算，輸入為該次請求讀到的同一份記錄的結論與 `promoted_to`——與回應的 `content` 及 `info.promotedTo` 出自同一次讀取；server SHALL NOT 重讀檔、SHALL NOT 另寫一份分刀解析。記錄沒有結論或結論沒有刀時 `cuts` SHALL 為空陣列。既有的 `info` 與 `content` SHALL 不變；slug 不存在時照舊回 404、無 `cuts`。

#### Scenario: live 記錄帶分刀

- **WHEN** live 討論 panel 的 promoted_to 為 `add-y`，結論的 Decision 有 ``- **cut 2 `add-y`**: 引擎解析`` 與 ``- **cut 3 `add-z`**: 路線圖`` 兩條列點，client 以具讀取權限的身分呼叫 GET /discussions/panel
- **THEN** 回應 200，`cuts` 為兩項：第一項 cut 為 `cut 2`、changes 為 ["add-y"]、unpromoted 為 []；第二項 cut 為 `cut 3`、title 為「路線圖」、changes 為 ["add-z"]、unpromoted 為 ["add-z"]；`info.promotedTo` 為 ["add-y"]

#### Scenario: 已封存記錄帶分刀

- **WHEN** 討論 old-topic 已封存，其結論有一刀 ``- **cut 1 `add-a`**: 骨架``、promoted_to 為 `add-a`，client 呼叫 GET /discussions/old-topic
- **THEN** 回應 200，`info.archived` 為 true，`cuts` 為一項，cut 為 `cut 1`、unpromoted 為 []

#### Scenario: 沒有結論的記錄

- **WHEN** 討論 fresh-topic 只有 Context 與 Rounds、沒有結論，client 呼叫 GET /discussions/fresh-topic
- **THEN** 回應 200，`cuts` 為空陣列，`content` 為記錄原文

<!-- @trace
source: discussion-cuts-from-engine
updated: 2026-11-04T09:58:38+08:00
-->

---
### Requirement: 溯源與嚴格重疊的唯讀端點

server SHALL 提供溯源的唯讀端點 GET /trace/{capability}：以引擎的溯源命令組裝該 capability 的鏈並回傳，viewer 以上角色可讀，回應帶範圍的 ETag；capability 不存在時 SHALL 回應 not_found，訊息 SHALL 含引擎的近似建議。GET /plan SHALL 接受選填的查詢參數 `strictOverlap`：值為 `true` 時 SHALL 以引擎的嚴格重疊命令計算並以既有的 plan 回應形狀回傳，且回應 SHALL 增列 `strictOverlap` 為 `true`，讓用戶端分得出「這是嚴格重疊的計畫」與「server 忽略了這個參數」；缺席或為 `false` 時 SHALL 維持既有行為；其他值 SHALL 回應 invalid_argument。嚴格重疊的計算 SHALL 使用與一般 plan 相同的順序來源；依賴成環時 SHALL 與一般 plan 相同地以 refused 回應並轉發引擎訊息。兩者 SHALL NOT 寫入任何文件，SHALL NOT 受寫入能力限制，SHALL NOT 產生事件。

#### Scenario: 溯源端點回傳鏈

- **WHEN** 某 capability 有兩個已封存的變更動過它，以 viewer 身分請求 GET /trace/該 capability
- **THEN** 回應是 200，payload 依封存日期由舊至新列出兩個變更，各帶封存名稱與來源討論；回應帶 ETag

#### Scenario: 溯源端點找不到 capability

- **WHEN** 請求 GET /trace/不存在的名稱
- **THEN** 回應是 404、reason 為 not_found，訊息含近似名稱的建議

#### Scenario: 嚴格重疊的 plan

- **WHEN** 兩個變更皆含同一 capability 的 delta 但動到不同 requirement，分別請求 GET /plan 與 GET /plan?strictOverlap=true
- **THEN** 前者把兩個變更排在同一波，後者排在不同的波次；後者的回應另帶 strictOverlap 為 true，前者沒有這個鍵，其餘欄位集合相同

#### Scenario: strictOverlap 的值不合法

- **WHEN** 請求 GET /plan?strictOverlap=maybe
- **THEN** 回應是 400、reason 為 invalid_argument

#### Scenario: 嚴格重疊下依賴成環

- **WHEN** 兩個變更互相宣告依賴，請求 GET /plan?strictOverlap=true
- **THEN** 回應是 409、reason 為 refused，訊息以 `dependency cycle:` 開頭

<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 變更回應攜帶關卡狀態與落地記錄

變更清單端點與單筆變更讀取端點 SHALL 依 Client Protocol 的定義回填 `review` 與 `verify`（工單是否存在、章的欄位）以及分支與落地記錄；已封存清單端點 SHALL 回填兩個關卡的結局。回填 SHALL 來自該範圍的儲存：工單是否存在由該變更底下的文件鍵判定，章與落地記錄由 metadata 判定；它 SHALL NOT 為此多發儲存呼叫（清單端點對儲存的呼叫數與回填前相同）。metadata 無法解析的變更 SHALL NOT 帶關卡物件，其餘欄位照既有行為。server SHALL 提供落地回報端點，以引擎的落地命令執行，editor 以上角色可用。蓋章端點 SHALL 把請求的 headCommit 交給引擎；開工標記端點 SHALL 把請求的 branch 交給引擎。

#### Scenario: 清單回填三態

- **WHEN** 範圍有三個變更：一個沒有工單也沒有章、一個有審查工單、一個審查已蓋章，請求變更清單
- **THEN** 三個項目的 review.state 依序是 `none`、`inProgress`、`stamped`

#### Scenario: 回填不多發儲存呼叫

- **WHEN** 以計數的儲存比較回填前後變更清單端點對儲存的呼叫
- **THEN** 列出次數與讀取次數都沒有增加

#### Scenario: 壞 metadata 的變更

- **WHEN** 一個變更的 metadata 無法解析，請求變更清單
- **THEN** 該項目沒有 review 與 verify，仍帶既有的 metaError；其他項目照常

#### Scenario: 落地回報端點

- **WHEN** editor 對 changes/demo/landed 送出合法的 commit
- **THEN** 回應是 200；之後單筆變更回應的 landedCommit 是該值，landedBy 是該使用者的顯示名稱

#### Scenario: reader 不能回報

- **WHEN** reader 送出落地回報
- **THEN** 回應是 403

<!-- @trace
source: station-status-and-landing
updated: 2026-11-13T09:30:51+08:00
-->

---
### Requirement: 自由欄位的寫入端點

server SHALL 提供變更與討論的自由欄位寫入端點（PUT changes/{name}/fields 與 PUT discussions/{slug}/fields），以引擎的欄位編輯命令執行，editor 以上角色可用。規則不符（鍵、值、數量、同一個鍵同時設定與移除）SHALL 以 invalid_argument 回應且儲存不變；變更或討論不存在、討論已封存 SHALL 以 not_found 回應。成功回應 SHALL 帶寫入後的全部欄位與這次實際變動的鍵。沒有任何變動時 SHALL 成功回應目前的欄位與空的變動清單，範圍版本 SHALL 不前進。建立變更、建立討論與轉出變更的端點 SHALL 把請求的 fields 交給引擎，與建立在同一次提交。變更清單、單筆變更、已封存清單與討論的讀取端點 SHALL 回填 fields，且 SHALL NOT 為此多發儲存呼叫。

#### Scenario: editor 設定欄位

- **WHEN** editor 對 changes/demo/fields 送出 `{"set":{"ticket":"PROJ-1"}}`
- **THEN** 回應是 200，fields 含 ticket；範圍版本前進一次

#### Scenario: reader 被拒

- **WHEN** reader 送出同一個請求
- **THEN** 回應是 403；儲存不變

#### Scenario: 規則不符

- **WHEN** 送出 `{"set":{"Bad":"1"}}`
- **THEN** 回應的 reason 為 invalid_argument；儲存不變

#### Scenario: 沒有變動不前進版本

- **WHEN** 對沒有欄位 ghost 的 demo 送出 `{"unset":["ghost"]}`
- **THEN** 回應是 200，範圍版本與請求前相同

#### Scenario: 建立與欄位同一次提交

- **WHEN** 送出含 fields 的建立變更請求
- **THEN** 儲存收到正好一次提交，其中 metadata 的內容已含 fields 區塊

<!-- @trace
source: host-free-fields
updated: 2026-11-13T21:57:16+08:00
-->

---
### Requirement: claim 釋放端點

DELETE /changes/{name}/claim SHALL 經 Command gateway 直通引擎的釋放認領命令。成功時 SHALL 回 HTTP 200，回應含 `released`（布林）與選填的 `previousHolder`（字串，釋放前的持有人）；移除認領的寫入 SHALL 隨 Unit of Work 落盤。change 沒有被認領時 SHALL 回 200、`released` 為 false、零寫入。change 不存在 SHALL 回 404。本端點 SHALL 比照其他寫入動詞為 editor 限定（reader 收 403、scope 零改動）；editor SHALL 不必是認領的人。宿主的執行前掛鉤拒絕時 SHALL 回既有的拒絕回應（reason 為 refused、message 是宿主給的原因），SHALL NOT 擴充 error reason registry。釋放之後，變更清單與單 change 讀取回應 SHALL 不再含該 change 的 claimedBy、claimedById 與 claimedAt。

請求帶的 revision 前置條件不符時 SHALL 沿既有的樂觀並行規則回 409；認證失效 SHALL 回 401。

#### Scenario: 釋放落盤且讀取回應不再有認領人

- **WHEN** change demo 已被 Alice 認領，另一位 editor Bob 呼叫 DELETE /changes/demo/claim，隨後呼叫 GET /changes 與 GET /changes/demo
- **THEN** 釋放的回應是 200，含 `released: true` 與 `previousHolder: "Alice"`；兩個讀取回應的 demo 都沒有 claimedBy、claimedById、claimedAt；server 重啟後讀取結果不變

#### Scenario: 沒有被認領與 reader 拒絕

- **WHEN** 一位 editor 對未認領的 change 呼叫本端點，接著一位 reader 對已認領的 change 呼叫本端點
- **THEN** 前者收 200、`released: false`、沒有 `previousHolder`、scope 零改動；後者收 403、認領欄位不變

#### Scenario: 變更不存在

- **WHEN** editor 呼叫 DELETE /changes/ghost/claim，而沒有名為 ghost 的 change
- **THEN** 回 404，scope 零改動

#### Scenario: 掛鉤拒絕釋放

- **WHEN** 宿主的執行前掛鉤對命令 `claim-release` 回答拒絕、原因「只有認領的人可以釋放」，editor 呼叫本端點
- **THEN** 回應的 reason 是 refused、message 是「只有認領的人可以釋放」，認領欄位不變

<!-- @trace
source: claim-release-and-output
updated: 2026-11-18T19:58:44+08:00
-->

---
### Requirement: 詞彙文件寫入與討論搬回的端點

PUT /language SHALL 經 Command gateway 直通引擎的詞彙文件寫入命令。請求本文 SHALL 是一個物件，含 `content`（字串，詞彙文件的全文）。成功時 SHALL 回 HTTP 200，回應含 `created`（布林）；寫入 SHALL 隨 Unit of Work 落盤，之後 GET /language SHALL 回傳該內容。`content` 是空的或只有空白時 SHALL 回 400、reason 為 invalid_argument、文件不變。

POST /discussions/{slug}/restore SHALL 經 Command gateway 直通引擎的討論搬回命令。成功時 SHALL 回 HTTP 200，回應含 `slug`（字串）與 `restoredFrom`（字串，封存時的名稱）。該 slug 已有進行中的記錄時 SHALL 回 409、reason 為 refused；沒有封存的記錄時 SHALL 回 404。

兩個端點 SHALL 比照其他寫入動詞為 editor 限定（reader 收 403、scope 零改動），SHALL 沿既有的樂觀並行規則處理 revision 前置條件（不符時回 409），認證失效 SHALL 回 401。宿主的執行前掛鉤拒絕時 SHALL 回既有的拒絕回應（reason 為 refused、message 是宿主給的原因）。兩個端點 SHALL NOT 擴充 error reason registry。PUT /language SHALL NOT 受「政策鍵寫入」的權限限制：有寫入權限而沒有政策寫入權限的身分 SHALL 能寫入。

#### Scenario: 寫入詞彙文件後讀回

- **WHEN** editor 以 `{"content":"# Language\n"}` 呼叫 PUT /language，隨後呼叫 GET /language
- **THEN** 寫入的回應是 200 並含 `created`；讀取回應的內容是 `# Language\n`；server 重啟後讀取結果不變

#### Scenario: 空內容與 reader 被拒絕

- **WHEN** editor 以 `{"content":"  \n"}` 呼叫 PUT /language，接著一位 reader 以有效的內容呼叫同端點
- **THEN** 前者收 400、reason 為 invalid_argument；後者收 403；兩次之後詞彙文件都不變

#### Scenario: 沒有政策寫入權限的 editor 可以寫詞彙文件

- **WHEN** 一位有寫入權限、沒有政策寫入權限的身分呼叫 PUT /language
- **THEN** 回 200，詞彙文件被寫入

#### Scenario: 搬回討論的三種結果

- **WHEN** editor 對一個只有封存記錄的 slug、一個同時有進行中記錄的 slug、以及一個沒有任何記錄的 slug 分別呼叫 POST /discussions/{slug}/restore
- **THEN** 第一個回 200，含 `slug` 與 `restoredFrom`，之後 GET /discussions 列出該討論；第二個回 409、reason 為 refused、兩份記錄不變；第三個回 404

<!-- @trace
source: language-replace-and-discuss-restore
updated: 2026-11-18T23:16:44+08:00
-->

---
### Requirement: 正式規格清單回應攜帶摘要欄位

`GET /specs` 回應的 `specs` 每一項 SHALL 帶 `requirementCount`，並在有值時帶 `purposeExcerpt`、`lastChange` 與 `lastChangeDate`；值 SHALL 與引擎對同一份儲存執行 `speclink list --specs --json --detail` 的同名鍵相同。回應 SHALL 一律帶這些欄位，SHALL NOT 需要查詢參數。`id`、`path`、項目的順序、狀態碼、ETag 與 `If-None-Match` 的行為、以及角色與範圍的檢查 SHALL 不變。

入口問執行前掛鉤時，命令名稱 SHALL 仍是 `list`、參數 `specs` SHALL 是 true；參數 `detail` SHALL 是 true（刻意變更：先前是 false）。掛鉤拒絕時回應 SHALL 與之前相同（409、reason 為 refused），儲存 SHALL 連讀取都沒有收到。沒有身分（401）與範圍清單對不到專案或 repo（404）的回應 SHALL 不變。

全部規格文件的內容 SHALL 以一次批次讀取取得，SHALL NOT 每一份規格各讀一次。這條路由只讀取，沒有版本衝突的情況。

#### Scenario: 回應帶出摘要欄位

- **WHEN** 範圍有正式規格 auth（Purpose「登入與工作階段的行為契約。」、兩條需求、最新的 `@trace` 是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`），有讀取權限的呼叫者送出 `GET /specs`
- **THEN** 回應是 200，auth 這一項含 `"purposeExcerpt": "登入與工作階段的行為契約。"`、`"requirementCount": 2`、`"lastChange": "add-sso"`、`"lastChangeDate": "2026-11-20"`，與經宿主套件執行 `speclink list --specs --json --detail` 的同一項相同

#### Scenario: 用回應的 ETag 輪詢時照舊回 304

- **WHEN** 呼叫者拿上一次 `GET /specs` 回應的 ETag，以 `If-None-Match` 送出 `GET /sync-state`，範圍沒有變動
- **THEN** 回應是 304，沒有本文；儲存沒有收到任何文件讀取

#### Scenario: 掛鉤看到詳細清單的參數

- **WHEN** 執行前掛鉤記下每次收到的命令名稱與參數並一律放行，把 `GET /specs` 交給入口
- **THEN** 掛鉤被問正好一次，命令名稱是 `list`，參數裡 `specs` 是 true、`detail` 是 true

#### Scenario: 掛鉤拒絕時不讀取

- **WHEN** 執行前掛鉤對命令 `list` 回答拒絕，把 `GET /specs` 交給入口
- **THEN** 回應是 409、reason 為 refused；儲存沒有收到任何列出或讀取

#### Scenario: 沒有身分時被拒絕

- **WHEN** 沒有帶憑證的請求送出 `GET /specs`
- **THEN** 回應是 401，與加入這些欄位之前相同

<!-- @trace
source: spec-list-detail-fields
updated: 2026-11-28T15:40:51+08:00
-->

---
### Requirement: 已封存清單回應攜帶說明欄位

`GET /archived` 回應的 `archived` 每一項 SHALL 在有值時帶 `whyExcerpt`；值 SHALL 與引擎對同一份儲存執行 `speclink list --archived --json` 的同名鍵相同，SHALL 由引擎的同一個實作算出，server 路由 SHALL NOT 另寫一份判斷。回應 SHALL 一律帶這個欄位，SHALL NOT 需要查詢參數。既有的欄位、項目的順序、狀態碼、ETag 與 `If-None-Match` 的行為、以及角色與範圍的檢查 SHALL 不變。

回填 SHALL NOT 多發儲存呼叫：全部已封存變更的提案 SHALL 與清單原本讀的文件在同一次批次讀取裡取得，這條路由對儲存的呼叫 SHALL 維持一次列出封存區加一次讀取。入口問執行前掛鉤時，命令名稱（`list`）與參數（`archived` 是 true）SHALL 不變；掛鉤拒絕時回應 SHALL 與之前相同（409、reason 為 refused），儲存 SHALL 連讀取都沒有收到。沒有身分（401）與範圍清單對不到專案或 repo（404）的回應 SHALL 不變。這條路由只讀取，沒有版本衝突的情況。

#### Scenario: 回應帶出說明欄位

- **WHEN** 範圍有已封存變更 `2026-11-22-add-two`（提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」）與 `2026-11-10-old-one`（沒有提案），有讀取權限的呼叫者送出 `GET /archived`
- **THEN** 回應是 200；`2026-11-22-add-two` 這一項含 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`，與經宿主套件執行 `speclink list --archived --json` 的同一項相同；`2026-11-10-old-one` 這一項沒有 `whyExcerpt` 這個鍵

#### Scenario: 對儲存的呼叫數不變

- **WHEN** 範圍有三個已封存的變更，每一個都有提案；記錄儲存收到的呼叫，送出 `GET /archived`
- **THEN** 儲存收到一次列出封存區與一次讀取，那一次讀取含三份提案；沒有收到寫入

#### Scenario: 掛鉤看到的命令不變

- **WHEN** 執行前掛鉤記下每次收到的命令名稱與參數並一律放行，把 `GET /archived` 交給入口
- **THEN** 掛鉤被問正好一次，命令名稱是 `list`，參數裡 `archived` 是 true

#### Scenario: 掛鉤拒絕時不讀取

- **WHEN** 執行前掛鉤對命令 `list` 回答拒絕，把 `GET /archived` 交給入口
- **THEN** 回應是 409、reason 為 refused；儲存沒有收到任何列出或讀取

#### Scenario: 沒有身分時被拒絕

- **WHEN** 沒有帶憑證的請求送出 `GET /archived`
- **THEN** 回應是 401，與加入這個欄位之前相同

<!-- @trace
source: archived-list-why-excerpt
updated: 2026-11-28T16:42:25+08:00
-->

---
### Requirement: 改寫結論一刀變更名稱的端點

POST /discussions/{slug}/set-cut SHALL 經 Command gateway 直通引擎的 discuss-set-cut 命令。請求本文 SHALL 是一個物件，含 `cut`（字串，刀編號）與 `changes`（字串陣列，至少一個變更名稱）。成功時 SHALL 回 HTTP 200，回應含 `slug`（字串）、`cut`（字串，結論裡刀編號的原文）、`changes`（字串陣列）、`previousChanges`（字串陣列）、`unpromoted`（字串陣列）與 `changed`（布林）；寫入 SHALL 隨 Unit of Work 落盤，之後 GET /discussions/{slug} 的 `content` 與 `cuts` SHALL 反映新的名單。名單與現有名稱相同時 SHALL 回 200、`changed` 為 false，scope 零改動、不發布事件。

失敗的回應：`changes` 是空陣列、或含不通過變更名稱檢查的名稱時 SHALL 回 400、reason 為 invalid_argument；討論不存在、或結論裡沒有編號相符的刀時 SHALL 回 404；討論已封存、或有兩把以上編號相符的刀時 SHALL 回 409、reason 為 refused。每一種失敗 SHALL 讓記錄逐位元不變。

端點 SHALL 比照其他寫入動詞為 editor 限定（reader 收 403、scope 零改動），SHALL 沿既有的樂觀並行規則處理 revision 前置條件（不符時回 409），認證失效 SHALL 回 401。宿主的執行前掛鉤拒絕時 SHALL 回既有的拒絕回應（reason 為 refused、message 是宿主給的原因）。端點 SHALL NOT 擴充 error reason registry，SHALL NOT 寫入任何變更的 metadata。

#### Scenario: 改寫後讀回

- **WHEN** 討論 talk-a 的結論含 ``- **cut 3 `name-a`**: 第三刀``、promoted_to 為 b，editor 以 `{"cut":"cut 3","changes":["b","c"]}` 呼叫 POST /discussions/talk-a/set-cut，隨後呼叫 GET /discussions/talk-a
- **THEN** 寫入的回應是 200，`changes` 為 ["b","c"]、`previousChanges` 為 ["name-a"]、`unpromoted` 為 ["c"]、`changed` 為 true；讀取回應的 `cuts` 裡 cut 3 的 `changes` 為 ["b","c"]、`unpromoted` 為 ["c"]；server 重啟後讀取結果不變

#### Scenario: 失敗的四種回應

- **WHEN** editor 分別以空的 `changes` 呼叫端點、對不存在的討論呼叫、對結論裡沒有的刀編號呼叫、對已封存的討論呼叫
- **THEN** 依序收到 400（reason 為 invalid_argument）、404、404、409（reason 為 refused）；每一次之後記錄都逐位元不變

#### Scenario: reader 被拒絕

- **WHEN** 一位 reader 以有效的本文呼叫 POST /discussions/talk-a/set-cut
- **THEN** 收 403；記錄逐位元不變；沒有事件

<!-- @trace
source: discuss-set-cut
updated: 2026-11-28T20:54:08+08:00
-->

---
### Requirement: 已封存變更的單筆讀取端點

server SHALL 提供 `GET /archived/{name}`，回應 Client Protocol 定義的已封存變更單筆讀取回應。`{name}` SHALL 用與 `speclink artifact cat --change` 相同的已封存名稱解析：等於封存名稱者就是那一筆；否則取封存名稱去掉開頭日期後等於它的變更裡最新的一筆。這條端點 SHALL NOT 回進行中的變更；找不到已封存的變更時 SHALL 回 404 與標準的 not found 錯誤。reader 以上的角色 SHALL 可用；未認證的請求 SHALL 與其他讀取端點相同地被拒絕。宿主的執行前掛鉤 SHALL 在讀取前被問一次，命令名稱是 `show`；掛鉤拒絕時 SHALL 回 409、reason 為 refused、訊息是宿主給的原因。回填 SHALL 來自該範圍的儲存：章、落地記錄與自由欄位由已封存變更的 metadata 判定，工單是否存在由封存的文件鍵判定。既有的 `GET /changes/{name}` 對已封存的名稱 SHALL 照舊回 404。這條端點只讀取，SHALL NOT 寫入，沒有 revision 衝突的情況。

#### Scenario: 以封存名稱讀取

- **WHEN** reader 請求 `GET /archived/2026-11-30-add-demo`
- **THEN** 回應是 200，archivedAs 是 `2026-11-30-add-demo`，帶該變更的 fields 與關卡

#### Scenario: 以原本的名稱讀取最新的一筆

- **WHEN** 範圍有 2026-11-01-add-demo 與 2026-11-30-add-demo，請求 `GET /archived/add-demo`
- **THEN** 回應的 archivedAs 是 `2026-11-30-add-demo`

#### Scenario: 找不到

- **WHEN** 請求 `GET /archived/ghost`
- **THEN** 回應是 404

#### Scenario: 進行中的變更不由這條端點回應

- **WHEN** demo 是進行中的變更、沒有已封存的同名變更，請求 `GET /archived/demo`
- **THEN** 回應是 404

#### Scenario: 掛鉤拒絕

- **WHEN** 宿主的執行前掛鉤對 `show` 回拒絕，請求 `GET /archived/2026-11-30-add-demo`
- **THEN** 回應是 409，reason 是 refused，訊息是掛鉤給的原因

#### Scenario: 單筆變更端點不變

- **WHEN** 請求 `GET /changes/2026-11-30-add-demo`
- **THEN** 回應是 404，與新增這條端點之前相同

<!-- @trace
source: show-task-counts-and-archived
updated: 2026-11-30T13:17:39+08:00
-->

---
### Requirement: 封存端點接受封存旗標

`POST /changes/{name}/archive` SHALL 接受三個選填的 query 參數，並交給引擎的封存命令：

| 參數 | 對應的 CLI 旗標 |
| --- | --- |
| `skipSpecs` | `--skip-specs` |
| `noValidate` | `--no-validate` |
| `markTasksComplete` | `--mark-tasks-complete` |

- 值 SHALL 是 `true` 或 `false`；缺席 SHALL 讀作 `false`；其他值 SHALL 回 400、reason 為 `invalid_argument`，沒有寫入。
- 既有的 `carryReview` 與 `carryVerify` SHALL 不變，五個參數 SHALL 能同時使用。
- 宿主的執行前掛鉤 SHALL 在執行之前收到這三個值，鍵是 `skipSpecs`、`noValidate`、`markTasksComplete`；掛鉤拒絕時 SHALL 回 409、reason 為 `refused`，沒有寫入。
- 帶 `markTasksComplete=true` 時，勾選任務與封存 SHALL 在同一次提交裡：封存被拒絕時任務清單 SHALL 維持原樣。
- 回應的形狀與狀態碼 SHALL 不變：未認證是 401，沒有寫入權限是 403，找不到變更是 404，引擎拒絕是 409 `refused`，版本衝突是 409 `revision_conflict`。
- 變更的文件不合格時（結構檢查不通過、delta 沒有任何操作、同一天同名的變更已經封存過）SHALL 回 409、reason 為 `refused`，訊息是引擎的原文，沒有寫入；SHALL NOT 回 500。

#### Scenario: 三個參數都交給引擎

- **WHEN** 有寫入權限的呼叫者對有未勾任務、有一份 delta 的變更 demo 送出 `POST /changes/demo/archive?skipSpecs=true&noValidate=true&markTasksComplete=true`
- **THEN** 回應是 200；demo 的任務全部已勾並移進封存區；正式規格不變

#### Scenario: 缺席讀作 false

- **WHEN** 對同一個變更送出 `POST /changes/demo/archive`
- **THEN** 回應是 409、reason 是 `refused`，訊息是任務未完成的原文；任務清單不變

#### Scenario: 值不是布林

- **WHEN** 送出 `POST /changes/demo/archive?skipSpecs=maybe`
- **THEN** 回應是 400、reason 是 `invalid_argument`；demo 仍在進行中的清單裡

#### Scenario: 掛鉤收到旗標

- **WHEN** 執行前掛鉤記下收到的參數並放行，送出 `POST /changes/demo/archive?skipSpecs=true`
- **THEN** 掛鉤收到命令名稱 `archive`，參數的 `skipSpecs` 是 true、`noValidate` 是 false、`markTasksComplete` 是 false

#### Scenario: 封存被拒絕時任務不會被勾選

- **WHEN** 變更 demo 有未勾的任務、delta 有合併檢查會拒絕的操作，送出 `POST /changes/demo/archive?markTasksComplete=true`
- **THEN** 回應是 409；demo 的任務清單逐位元不變

#### Scenario: 文件不合格的拒絕也是 409

- **WHEN** 變更 demo 的任務全部完成、結構檢查不通過，送出 `POST /changes/demo/archive`
- **THEN** 回應是 409、reason 是 `refused`，訊息以 `Validation failed:` 開頭並列出每一條錯誤；demo 仍在進行中的清單裡

<!-- @trace
source: remote-archive-flags
updated: 2026-12-26T10:50:29+08:00
-->

---
### Requirement: 讀取章與沿用章的端點

server SHALL 提供兩條端點，讓有 checkout 的用戶端在合併之後沿用品質關卡的章。Server SHALL NOT 讀取 git、程式碼或 patch。

| 端點 | 權限 | 用途 |
| --- | --- | --- |
| `GET /changes/{name}/stamps` | 讀取 | 有章的每一站：章涵蓋的檔與指紋，以及未結工單涵蓋的檔與輪數 |
| `POST /changes/{name}/stamps/carry` | editor | 收下每站每檔的判定，沿用有章的站 |

讀取端點：

- 變更沒有任何章、寫碼任務沒有全部完成、任務總數和章記下的不同、或有章那一站的未結工單末輪還有必修 finding 時，SHALL 回 409 `refused`，訊息 SHALL 和本機 `speclink review carry` 的拒絕訊息相同。
- 內嵌宿主的執行前掛鉤 SHALL 收到命令名稱 `show` 與這個變更的名稱；掛鉤拒絕時回 409 `refused`。這條讀取 SHALL 遵守 `host-kit`「入口的文件讀取先問執行前掛鉤」的同一條規則：先問掛鉤，允許後才讀儲存。

寫入端點 SHALL 先重做讀取端點的檢查，再核對請求，最後一次提交：

- 請求的站與目前有章的站不同、某一站的檔和章與未結工單涵蓋的檔不同、判定時看到的指紋不是章目前記下的指紋、或判定時看到的未結工單輪數不是目前的輪數（含工單在途中被開立或消耗）時，SHALL 回 409 `refused`，訊息請呼叫端重新執行 `speclink review carry`，零寫入。
- `unchanged` 的檔指紋和章不同、`rechecked` 的檔不在未結工單裡、同一站有重複的路徑、指紋或 commit 的形狀不對、站名或判定的值不認得時，SHALL 回 400 `invalid_argument`，零寫入。
- 有任何一個檔的判定是 `changed` 時，SHALL 回 200、`state` 是 `needsRecheck`，零寫入。
- 每個檔都是 `unchanged` 而且沒有未結工單時，SHALL 回 200、`state` 是 `unchanged`，零寫入。
- 其餘情況 SHALL 依「審查章於合併時沿用」與「驗證章於合併時沿用」更新兩站的章、消耗未結工單，回 200、`state` 是 `carried`，並回報一筆 `stamps-carried` 事件。章與工單的異動 SHALL 在同一次提交裡。

兩條端點：未認證 SHALL 回 401；不是成員、或寫入端點的呼叫者不是 editor，SHALL 回 403；變更不存在 SHALL 回 404。

#### Scenario: 讀取有工單蓋住的章

- **WHEN** 變更 demo 的 review 站有章（含 `app.txt`）又有一張末輪零必修的未結工單（Scope 是 `app.txt`，1 輪），verify 站只有章，請求 `GET /changes/demo/stamps`
- **THEN** 回應是 200；`stations` 有 review 與 verify 兩項；review 的 `scope` 有 `app.txt` 與章記下的指紋，`ticket` 是 `{ "rounds": 1, "paths": ["app.txt"] }`；verify 沒有 `ticket`

#### Scenario: 沿用成功

- **WHEN** 以 `app.txt` 為 `sameEdit`、其餘檔為 `unchanged` 的判定請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 200、`state` 是 `carried`；兩站的章記下 `app.txt` 的新指紋、請求的 commit 與沿用時間；蓋章的時間、人與任務總數不變；提交裡有一筆 `stamps-carried` 事件

#### Scenario: 章在判定之後被重蓋

- **WHEN** 請求裡 `app.txt` 判定時看到的指紋不是 review 章目前記下的指紋
- **THEN** 回應是 409、reason 為 `refused`；兩站的章與工單逐位元不變；沒有事件

#### Scenario: 工單在判定之後多了一輪

- **WHEN** 用戶端讀取之後，別人在 demo 的 verify 站開了一張 Scope 是 `app.txt`、末輪零必修的工單，用戶端接著以沒有 `ticketRounds` 的判定請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 409、reason 為 `refused`；那張工單與兩站的章逐位元不變；沒有事件

#### Scenario: 沒有章

- **WHEN** 變更 demo 兩站都沒有章，請求 `GET /changes/demo/stamps`
- **THEN** 回應是 409、reason 為 `refused`，訊息說明沒有章可沿用

#### Scenario: 不實的複查宣告

- **WHEN** 請求把不在任何未結工單裡的 `src/b.rs` 判為 `rechecked`
- **THEN** 回應是 400、reason 為 `invalid_argument`；零寫入

#### Scenario: 讀者不能沿用

- **WHEN** 只有讀取權限的成員請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 403；零寫入

<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->