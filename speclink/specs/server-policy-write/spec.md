# server-policy-write Specification

## Purpose

工作流政策在 remote 側的讀寫與授權模型：config 內容連同 revision 一起下發、政策寫入一律以 CAS 進行並先經引擎驗證，以及 membership role 的最小模型與 role 經 capabilities 的傳播。本 capability 保證併發寫入不互相覆蓋，且 client 端的 capabilities 只是提示——server 才是授權的最終防線。

## Requirements

### Requirement: config 內容與 revision 隨讀取下發

config 讀取端點 SHALL 回應 workflow config 文件原文（缺席為 null）、schema 名與 scope revision，revision SHALL 與回應 ETag 同值。讀取 SHALL 不受 role 限制——reader 與 editor 皆可讀。

#### Scenario: 讀取回內容與一致的 revision

- **WHEN** 對含 workflow config 的 scope 呼叫 config 讀取端點
- **THEN** 回應含文件原文與 revision，且 revision 與 ETag 頭同值

<!-- @trace
source: remote-workflow-policy
updated: 2026-07-20
code:
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/read_api.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/policy_write.rs
-->

---
### Requirement: policy 寫入一律 CAS 且經引擎驗證

policy 寫入端點 SHALL 要求完整文件原文與 expected revision——缺 expected revision SHALL 拒收，SHALL NOT 存在無條件覆寫路徑。寫入 SHALL 依序：role 檢查（非 editor 即 403 且不觸文件）→ 引擎 WorkflowConfig fail-closed 驗證（解析失敗回 invalid_config 且不落盤）→ expected revision 的 CAS 提交（不符回 revision_conflict 且內容不變；成功回新 revision）。引擎驗證 SHALL 併涵蓋政策值域：內容可解析但 locale 非 tw／ja／en、spec_locale 非 tw／ja／en／auto、或 conversation 非 plain／technical（大小寫敏感；鍵不存在即未設定，恆合法）時，SHALL 拒絕且不落盤，錯誤 message SHALL 指出欄位名與合法值集合；值域驗證 SHALL 只及於與 store 現行內容不同的政策值——提交內容中 locale、spec_locale 或 conversation 的值與現行內容逐字相同時，該值 SHALL NOT 使寫入被拒（既有的值域外值不擋住其他鍵的寫入）；store 沒有現行文件或現行文件無法解析時 SHALL 檢查全部三個值；SHALL 沿用既有錯誤 envelope 結構與 reason 種類，SHALL NOT 為值域驗證新增 wire 形狀。政策由 server 守住——client 端任何驗證僅為 UX，SHALL NOT 被信任為防線。

#### Scenario: revision 過期寫入被拒且無副作用

- **WHEN** 以過期的 expected revision 提交合法的 config 內容
- **THEN** 回應 revision_conflict，store 中文件內容與 revision 皆未改變

#### Scenario: 壞 YAML 不落盤

- **WHEN** 以正確的 expected revision 提交無法解析的 YAML
- **THEN** 回應 invalid_config 並指出解析錯誤，store 中文件未改變

#### Scenario: 非法 locale 值不落盤

- **WHEN** 以正確的 expected revision 提交可解析、但 locale 值為「繁體中文」的 config 內容
- **THEN** 寫入被拒，錯誤 message 指出 locale 欄位與合法代碼 tw、ja、en；store 中文件內容與 revision 皆未改變

#### Scenario: 非法的對話用語值不落盤

- **WHEN** 以正確的 expected revision 提交可解析、但 conversation 值為 casual 的 config 內容
- **THEN** 寫入被拒，回應沿用 invalid_config 的錯誤 envelope，錯誤 message 指出 conversation 欄位與合法值 plain、technical；store 中文件內容與 revision 皆未改變

#### Scenario: 未變動的值域外值不擋寫入

- **WHEN** store 的 config 已含 conversation: casual，editor 以正確的 expected revision 提交保留該值、只把 tdd 改為 true 的 config 內容；之後再以新的 revision 提交把 conversation 改為 chatty 的內容
- **THEN** 第一次寫入成功並回新的 revision，之後讀取 config 得到 tdd: true 與 conversation: casual；第二次寫入被拒，回應沿用 invalid_config 的錯誤 envelope，錯誤 message 指出 conversation 欄位與合法值 plain、technical，store 中文件內容與 revision 維持第一次寫入後的狀態

#### Scenario: 合法的對話用語值照常寫入

- **WHEN** editor 以正確的 expected revision 提交含 conversation: technical 的合法 config 內容
- **THEN** 寫入成功並回新的 revision；之後讀取 config 得到含 conversation: technical 的內容

#### Scenario: 對話用語寫入的權限與連線狀況

- **WHEN** 非 editor 提交只把 conversation 改為 technical 的 config 內容；另以過期的 expected revision 提交同一份內容；另以失效的認證提交
- **THEN** 非 editor 得到 403 且文件未被觸碰；過期的 revision 得到 revision_conflict 且內容不變；認證失效的請求照既有的認證錯誤回應，文件未被觸碰


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: membership role 最小模型

project membership SHALL 攜帶 role（editor｜reader），預設 editor；identity 儲存升版 SHALL 使既有 membership 一律為 editor（升版後行為不變）。admin 設定 membership SHALL 可指定 role 且變更入 audit（含新 role 值）；invitation 建立的 membership SHALL 固定 editor。

#### Scenario: 升版後既有成員行為不變

- **WHEN** 既有 identity 資料庫升版至含 role 的 schema
- **THEN** 全部既有 membership 的 role 為 editor，policy 寫入行為與升版前一致

<!-- @trace
source: remote-workflow-policy
updated: 2026-07-20
code:
  - crates/speclink-server/src/admin.rs
  - crates/speclink-server/src/identity.rs
  - crates/speclink-server/src/identity_sqlite.rs
  - crates/speclink-server/tests/admin_pages.rs
  - crates/speclink-server/tests/admin_system.rs
  - crates/speclink-server/tests/audit.rs
  - crates/speclink-server/tests/identity.rs
  - crates/speclink-server/tests/policy_write.rs
-->

---
### Requirement: role 經 capabilities 傳播且 server 為最終防線

binding handshake 的 capabilities SHALL 含 policy 寫入權布林（membership role 為 editor 時真）；desktop 據此停用僅為 UX，寫入端點對 reader 的 403 SHALL 為最終防線——即使 client 繞過 UI 直接呼叫亦被拒。

#### Scenario: reader 直呼寫入端點被拒

- **WHEN** role 為 reader 的使用者繞過 UI 以合法 payload 直接呼叫 policy 寫入端點
- **THEN** 回應 403，文件未改變；其 binding 回應中 policy 寫入權為假

<!-- @trace
source: remote-workflow-policy
updated: 2026-07-20
code:
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src/adapter/workspace.ts
  - apps/desktop/src/session.ts
  - apps/desktop/src/views/ProjectSettingsView.tsx
  - crates/speclink-protocol/src/binding.rs
  - crates/speclink-server/src/auth.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/policy_write.rs
-->