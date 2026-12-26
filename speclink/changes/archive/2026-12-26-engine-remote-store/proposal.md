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
- **BREAKING**（CLI 連到遠端時）：`artifact cat`、`new artifact`、`task done`、`task undone` 沒有寫變更名稱、Server 上也沒有進行中的變更時，改成以 1 結束，那一行提示從 stdout 改到 stderr，和本機專案相同。以前是印到 stdout 並以 0 結束，什麼都沒做。這是變更 remote-checkout-parity 留下的差異；`createEngine` 會把那一行當成文件的內容交給 Agent，所以在這裡一起改。
- **BREAKING**（CLI 連到遠端時）：名稱含 `/`、`?`、`#` 或 `%` 時，Server 收到的是使用者寫的名稱，找不到就失敗。以前名稱照原樣接進網址，會變成另一個請求：`speclink discard "demo#x"` 刪掉變更 `demo` 並回報成功。`createEngine` 的名稱常常由 Agent 給，所以在這裡從共用的用戶端修掉。
- 引擎自己判斷的失敗（有多個變更而沒有指定、`show` 找不到、文件種類不存在），規格在 Server 時的 `code` 和規格在本機資料夾時相同。CLI 印出的文字與 exit code 不變，只有兩句錯誤文字改成和本機相同，見「相容性影響」。

**三種形態下的結果**

| 形態 | 改變 |
| --- | --- |
| 本機專案 | 不變。既有的 `{ type: 'fs', root, specDir? }` 形式，輸入、輸出與錯誤都相同 |
| 連到 Server | CLI 與 Speclink Desktop 照舊用網址與 token；CLI 只有「相容性影響」列出的情況改變。`createEngine` 可以連到同一個 Server |
| 內嵌宿主 | 宿主有程式碼資料夾時，Agent 工具可以改用 `createEngine` 跑完整個流程。Agent、程式碼與宿主在同一個程序時，`send` 直接呼叫 `host.handleRequest`，不經過網路。`host.dispatch` 不變，仍然拒絕需要 checkout 的動詞 |

**相容性影響**

- HTTP 契約、CLI 的 argv、本機專案的輸出與本機規格格式都不變。舊的 Server 可以連；它沒有宣告的能力，處理方式和 CLI 相同。
- **不相容改變：** 在連到遠端的 checkout，四個動詞（`artifact cat`、`new artifact`、`task done`、`task undone`）沒有寫變更名稱、也沒有進行中的變更時，exit code 從 0 變成 1，stdout 變成空的，提示改印到 stderr。腳本若靠 exit code 0 或讀 stdout 的這一行判斷「沒有變更」，要改看 exit code 1。`status`、`analyze`、`instructions`、`drift` 不變。
- **不相容改變：** 在連到遠端的 checkout，名稱含 `/`、`?`、`#` 或 `%` 的指令改成和本機專案相同：找不到就以 1 結束。以前可能讀到、改到或刪掉另一個對象。正常的變更、討論與 capability 名稱沒有這些字元，不受影響。
- CLI 連到遠端時有兩句錯誤文字改成和本機專案相同，exit code 都還是 1：`artifact cat` 與 `new artifact` 沒有寫變更名稱、文件種類也寫錯時，先說沒有進行中的變更（或有多個），再說種類；`new artifact spec` 沒有寫 capability 名稱時，改印本機的那一句。
- CLI 連到遠端、沒有宣告 `remote.repo`，而專案唯一的 repo 名稱不是 ASCII 時，以前每個動詞都說連不上 Server，現在可以用。
- 除了這四項，CLI 的輸出、`--json`、stderr 與 exit code 逐位元不變。
- 以前 `store.type` 是 `'remote'` 會在建構當下拋錯，現在是有效的形式。其他形狀照舊拋錯，訊息改成列出三種形式。
- 只處理 `invalid_argv`、`not_found` 等既有 `code` 的呼叫端，換成連到 Server 的形式時要多處理三個值。

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `node-sdk`: `createEngine` 接受本機資料夾與 Server 兩種規格位置；新增兩種連線方式、動詞結果與錯誤碼的承諾；操作者身分的注入只適用本機資料夾；`dispatch` 的契約寫明連到 Server 時的比較基準。
- `client-protocol`: 用戶端的請求可以由呼叫端給的函式送出，標頭與錯誤翻譯和直接連線相同；名稱留在自己的路徑區段。
- `user-documentation`: 「沒有本機規格檔的內嵌宿主不能用需要 checkout 的動詞」從已知缺口移到已解決的清單；Node SDK 文件說明 `createEngine` 接受兩種規格位置。
- `verb-contract`: 遠端沒有指定變更、也沒有進行中的變更時，四個動詞的失敗和本機相同，包含文件種類也寫錯與沒有寫 capability 名稱時。

## Impact

- Affected specs: `node-sdk`、`client-protocol`、`user-documentation`、`verb-contract`
- Affected crates: speclink-remote（用戶端把送出請求抽成可替換的一層）、speclink-node（新的建構形式）、speclink-checkout（由變更 shared-checkout-runner 新增；錯誤碼的對照、遠端沒有指定變更時的失敗）、speclink-cli（採用握手確認的 repo 的規則移到 speclink-remote）、speclink-core（文件種類的對照與它的錯誤可以共用）與 speclink-host（一句錯誤文字改成可以共用的常數）、Speclink Desktop 的後端（離線的判定改用 speclink-remote 的分類）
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
    - `crates/adapters/speclink-checkout/src/facts.rs`
    - `crates/adapters/speclink-checkout/src/lib.rs`
    - `crates/adapters/speclink-checkout/src/remote.rs`
    - `crates/adapters/speclink-checkout/src/verbs/mod.rs`
    - `crates/adapters/speclink-checkout/src/verbs/query.rs`
    - `crates/adapters/speclink-checkout/src/verbs/documents.rs`
    - `crates/adapters/speclink-checkout/src/verbs/new.rs`
    - `crates/adapters/speclink-checkout/src/verbs/progress.rs`
    - `crates/adapters/speclink-checkout/src/verbs/plan.rs`
    - `crates/adapters/speclink-checkout/src/verbs/instructions.rs`
    - `crates/adapters/speclink-checkout/src/verbs/checks.rs`
    - `crates/adapters/speclink-checkout/src/verbs/lifecycle.rs`
    - `crates/adapters/speclink-checkout/src/verbs/station.rs`
    - `crates/adapters/speclink-checkout/src/verbs/workflow_config.rs`
    - `crates/adapters/speclink-checkout/tests/failures.rs`
    - `crates/adapters/speclink-cli/src/remote_base.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_checkout_parity.rs`
    - `crates/engine/speclink-core/src/lifecycle/newcmd.rs`
    - `crates/engine/speclink-core/src/command/mod.rs`
    - `crates/host/speclink-host/src/http/mod.rs`
    - `apps/desktop/src-tauri/src/remote.rs`
    - `crates/adapters/speclink-node/src/lib.rs`
    - `crates/adapters/speclink-node/index.js`
    - `crates/adapters/speclink-node/index.d.ts`
    - `crates/adapters/speclink-node/__test__/engine.spec.ts`
    - `crates/adapters/speclink-node/__test__/helpers.ts`
    - `crates/adapters/speclink-node/README.md`
    - `crates/adapters/speclink-node/Cargo.toml`
    - `Cargo.lock`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/roadmap.md`
    - `docs/roadmap.zh-TW.md`
  - Removed: （無）
