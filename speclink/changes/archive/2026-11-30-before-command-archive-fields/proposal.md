## Why

內嵌引擎的宿主用執行前掛鉤（`beforeCommand`）決定一個變更能不能封存。它的判斷有三層：蓋章時的檔案指紋和正式分支相符、回報的 commit 已在正式分支、或有人寫下原因。封存放行之後，「這一次是憑哪一層通過的」沒有地方記（討論 embedded-host-needs-12 的 J4(b)）：

- 掛鉤的回答只有放行或拒絕，不能替這次提交加任何資料。
- 宿主在呼叫時附上的自由欄位（`dispatch` 的 `fields`）只在建立變更或討論時寫入，而且它在掛鉤被問之前就定了，帶不出掛鉤算出來的結果。
- 已封存的變更不能再寫自由欄位。掛鉤裡也不能等同一個宿主的 `dispatch`。

結果是已封存的變更只留得住人寫的 `archive-reason`，另外兩層沒有記錄，事後稽核不出一個變更當時為什麼能封存。

目標使用者是把引擎內嵌在自己伺服器、並以執行前掛鉤管封存條件的整合者；對應的流程階段是封存。

掃過的相關正式規格：host-kit（「執行前掛鉤可以拒絕命令」「呼叫入口時附上自由欄位」「宿主保留的自由欄位鍵」）、node-sdk（`createHost` 的掛鉤形狀、`dispatch` 與 `handleRequest` 的 `fields`）、free-fields（欄位的規則、封存時隨文件保留）、user-documentation（SDK 文件）。現有的規格明文寫「掛鉤只能回答放行或拒絕」，沒有一條讓掛鉤在放行時留下資料。

## What Changes

- **掛鉤放行時回傳欄位**：執行前掛鉤的放行回答多一個選填的 `fields`（字串對字串）。Node SDK 的形狀是 `{ allow: true, fields: { … } }`；宿主套件的決定型別多一種帶欄位的放行，既有的放行不變。
- **只對封存生效**：命令是 `archive` 時，引擎把這些欄位寫進變更的自由欄位，和封存時間同一次提交，同名的鍵以掛鉤給的為準。封存之後它們隨變更進入封存，`list --archived --json` 的 `fields` 讀得到。其他命令的放行回答帶 `fields` 時忽略。
- **保留前綴底下的鍵可以寫**：這些欄位來自宿主的程式，不受「宿主保留的自由欄位鍵」的檢查限制。
- **不合規則時不封存**：掛鉤給的欄位自己不合自由欄位的規則（鍵的形狀、值的長度與內容、自己就超過 32 個鍵），或值不是字串時，這次呼叫以 `internal` 結束，訊息指出是 `beforeCommand` 的欄位，變更不封存、沒有任何寫入。
- **變更容不下時拒絕**：欄位合規則，但變更容不下（併入後超過 32 個鍵、既有的區塊是寫不回去的手寫形式）時，這次呼叫以 `refused` 結束，訊息點名變更並說明要修什麼，變更不封存、沒有任何寫入。這是第一輪品質關卡之後的調整：原本這類情況也算 `internal`，連到遠端的 CLI 只看得到「伺服器無法使用」。
- **文件**：SDK 文件（中英兩版）說明放行回答的 `fields`，並在封存的掛鉤範例示範記下通過的依據。

不變的事：`dispatch` 與 `handleRequest` 的 `fields` 照舊只在建立時生效；掛鉤仍然不能改命令、參數或命令的結果；`archive` 的輸出、事件與 exit code 不變。指令介面沒有新的子指令、旗標或 stdin。

三種形態下的結果：

| 項目 | 本機專案 | 連到遠端的 checkout | 內嵌宿主 |
| --- | --- | --- | --- |
| 掛鉤放行封存時寫入欄位 | 不適用：本機專案沒有宿主套件，也沒有掛鉤 | 可用：CLI 經宿主的 HTTP 入口封存時，同一個掛鉤被問，欄位照樣寫入；CLI 不用改 | 可用（`dispatch` 與 HTTP 入口） |
| 讀回欄位 | 不適用 | 可用（`list --archived --json`） | 可用 |

相容性影響：

- 既有的掛鉤回答（沒有回傳、`{ allow: true }`、`{ allow: false, reason }`）行為不變。
- `--json` 與人眼輸出：沒有新的鍵；已封存變更的 `fields` 會多出掛鉤給的鍵，這是既有欄位的內容，不是形狀的改變。
- 宿主套件的 Rust 介面：既有的放行不變，新增一種帶欄位的放行；直接寫放行的既有程式不用改。引擎的執行脈絡多一個欄位，逐欄寫出它的進入點（CLI、Node 的本機引擎）補上空值。
- 回歸對照：沒有掛鉤、或掛鉤不回傳欄位時，封存寫入的 metadata 與變更前逐位元相同。

## Non-Goals

（design.md 會寫，這裡不重複。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `host-kit`: 執行前掛鉤放行 `archive` 時可以附上要寫進變更的欄位；「掛鉤只能回答放行或拒絕」的敘述改成容許這個例外
- `node-sdk`: `beforeCommand` 的放行回答接受選填的 `fields`
- `user-documentation`: SDK 文件說明放行回答的 `fields` 與封存範例

## Impact

- Affected specs: host-kit、node-sdk、user-documentation
- Affected crates and apps: speclink-core（執行脈絡帶封存要併入的欄位、封存流程寫入）、speclink-host（掛鉤的決定與執行流程）、speclink-node（JS 的回答轉換與型別宣告）；speclink-verbs 只有建構封存選項的地方補欄位，speclink-cli 與 speclink-node 的本機引擎只有建構執行脈絡的地方補空值；speclink-server 只有一條順便修的既有測試
- 相依：archive-skill-refusal-and-required-docs（都改 SDK 文件，依序做）；show-task-counts-and-archived（封存後以 `show` 讀回欄位的說明）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/src/command/mod.rs
    - crates/engine/speclink-core/src/command/tests.rs
    - crates/engine/speclink-core/src/lifecycle/archive.rs
    - crates/engine/speclink-core/src/lifecycle/archive/tests.rs
    - crates/engine/speclink-core/src/lifecycle/fields.rs
    - crates/adapters/speclink-verbs/src/families/lifecycle.rs
    - crates/adapters/speclink-cli/src/common.rs
    - crates/adapters/speclink-node/src/lib.rs
    - crates/adapters/speclink-node/src/host.rs
    - crates/adapters/speclink-node/index.js
    - crates/adapters/speclink-node/index.d.ts
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - crates/adapters/speclink-node/__test__/handle-request.spec.ts
    - crates/host/speclink-host/src/kit.rs
    - crates/host/speclink-host/src/http/routes.rs
    - crates/host/speclink-host/tests/kit.rs
    - crates/host/speclink-host/tests/free_fields.rs
    - crates/host/speclink-host/tests/common/mod.rs
    - crates/host/speclink-server/tests/it/api/review_api.rs
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
