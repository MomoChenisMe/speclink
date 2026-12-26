## Why

`createEngine` 是 SDK 在程式碼旁邊執行動詞的入口，現在只接受規格放在同一個資料夾的專案。規格放在 Server 的宿主因此沒有「程式碼在這裡、規格在 Server」的位置可以用：`host.dispatch` 看不到程式碼，`createEngine` 看不到 Server，所以審查範圍、偏離檢查與實作說明在 SDK 裡都做不到，只能另外裝 CLI。前三刀已經讓 CLI 與 `createEngine` 共用同一份執行程式，也補齊了連到遠端時的檢查；這一刀把那份程式的「規格在 Server」一半交給 `createEngine`。

目標使用者是把 SDK 內嵌進自己系統的整合者：他們的 Agent 與程式碼在一起，規格由自己的 Server 保管，要從提案一路做到封存。

這個變更來自討論 sdk-checkout-side，是第 4 刀。它依賴變更 remote-checkout-parity 與 remote-stale-stamp-guard。提供技能文字與工具說明屬於變更 engine-skills-and-tool-text。

有意識改掉的既有承諾：node-sdk 的「createEngine 只接受本機資料夾」。當時的理由是自訂儲存只該經三個函式提供；這個理由仍然成立，新增的是連到 Server，不是第二種自訂儲存。

## What Changes

- `createEngine` 的 `store` 多兩種形式，`root` 都是程式碼資料夾：
  - `{ type: 'remote', root, project, repo?, send }`：宿主給一個送請求的函式，請求與回應的形狀和 `host.handleRequest` 相同。登入與網路由宿主管。
  - `{ type: 'remote', root, url, repo?, token }`：SDK 自己連。`token` 是文字，或回傳最新 token 的函式。
- 連到 Server 的引擎執行的動詞，和在同一個 checkout 執行、連到同一個 Server 的 CLI 相同，包含 `drift`、`review prepare`、`review scope`、`verify scope`、`review carry`、`instructions apply` 與 `claim`。
- 兩種形式混用、缺必填的欄位、或帶了不認得的欄位時，`createEngine` 在建構當下拋錯。帶 `actor` 時同樣拋錯：身分由 Server 決定。
- `token` 是函式時，Server 回 401 就再要一次並重試那個請求一次；403 不重試。SDK 不做登入，也不保存 token。
- 規格下載成 checkout 裡的唯讀投影，和 CLI 相同。`instructions apply` 給的路徑可以直接讀。
- 失敗的 `code` 在連到 Server 時多三個值：`permission_denied`、`revision_conflict`、`unavailable`。
- 連到 Server 的引擎沒有 `exportScope`：以 `refused` 拒絕，並指出改用宿主的匯出。

**三種形態下的結果**

| 形態 | 改變 |
| --- | --- |
| 本機專案 | 不變。既有的 `{ type: 'fs', root, specDir? }` 形式，輸入、輸出與錯誤都相同 |
| 連到 Server | CLI 與 Speclink Desktop 不變，照舊用網址與 token。`createEngine` 可以連到同一個 Server |
| 內嵌宿主 | 宿主有程式碼資料夾時，Agent 工具可以改用 `createEngine` 跑完整個流程。Agent、程式碼與宿主在同一個程序時，`send` 直接呼叫 `host.handleRequest`，不經過網路。`host.dispatch` 不變，仍然拒絕需要 checkout 的動詞 |

**相容性影響**

- HTTP 契約、CLI 的 argv 與輸出、本機規格格式都不變。舊的 Server 可以連；它沒有宣告的能力，處理方式和 CLI 相同。
- 以前 `store.type` 是 `'remote'` 會在建構當下拋錯，現在是有效的形式。其他形狀照舊拋錯，訊息改成列出三種形式。
- 只處理 `invalid_argv`、`not_found` 等既有 `code` 的呼叫端，換成連到 Server 的形式時要多處理三個值。

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `node-sdk`: `createEngine` 接受本機資料夾與 Server 兩種規格位置；新增兩種連線方式、動詞結果與錯誤碼的承諾；操作者身分的注入只適用本機資料夾；`dispatch` 的契約寫明連到 Server 時的比較基準。
- `client-protocol`: 用戶端的請求可以由呼叫端給的函式送出，標頭與錯誤翻譯和直接連線相同。
- `user-documentation`: 「沒有本機規格檔的內嵌宿主不能用需要 checkout 的動詞」從已知缺口移到已解決的清單。

## Impact

- Affected specs: `node-sdk`、`client-protocol`、`user-documentation`
- Affected crates: speclink-remote（用戶端把送出請求抽成可替換的一層）、speclink-node（新的建構形式）、speclink-checkout（由變更 shared-checkout-runner 新增；錯誤碼的對照）
- Affected code:
  - New:
    - `crates/protocol/speclink-remote/src/transport.rs`
    - `crates/adapters/speclink-node/src/remote_store.rs`
    - `crates/adapters/speclink-node/__test__/remote-engine.spec.ts`
  - Modified:
    - `crates/protocol/speclink-remote/src/client.rs`
    - `crates/protocol/speclink-remote/src/http.rs`
    - `crates/protocol/speclink-remote/src/lib.rs`
    - `crates/protocol/speclink-remote/tests/it/typed_client.rs`
    - `crates/adapters/speclink-node/src/lib.rs`
    - `crates/adapters/speclink-node/src/js_bridge.rs`
    - `crates/adapters/speclink-node/index.js`
    - `crates/adapters/speclink-node/index.d.ts`
    - `crates/adapters/speclink-node/__test__/engine.spec.ts`
    - `crates/adapters/speclink-node/__test__/helpers.ts`
    - `crates/adapters/speclink-node/README.md`
    - `crates/adapters/speclink-node/Cargo.toml`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/roadmap.md`
    - `docs/roadmap.zh-TW.md`
  - Removed: （無）
