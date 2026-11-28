## Why

已封存變更的清單（`speclink list --archived --json`）每一筆只有名稱、日期、任務數與兩個關卡的結局，沒有一行說明。進行中的變更在 `speclink list --json --detail` 有 `whyExcerpt`，封存之後這一行就不見了：翻兩百多筆已封存的變更時，讀取端只能靠 kebab-case 的英文名稱認變更，搜尋也只能比對名稱。Desktop 的本機專案自己讀提案補上了這一行，Desktop 的遠端專案與內嵌引擎的宿主拿不到。

第十輪討論把這一項延後，條件是「等總覽畫面真的要用」。現在條件成立：宿主的已封存頁每一列都要一行說明。代價也比當時估的小：已封存清單本來就用一次批次讀取取得每一筆的四份文件，提案只是第五份。

另一件事是建立者的識別（`createdById`）。它只在建立時寫入，升級之前建立的項目與從 repo 匯入的項目都沒有，以人為單位的篩選因此漏掉它們。討論的結論是引擎不回填，由宿主在讀取時把這些項目對應到自己的使用者；這個做法目前沒有寫在任何文件裡。

目標使用者：把引擎內嵌進自己系統的宿主開發者，以及在那些畫面上翻已封存變更的 PM 與 SA；Desktop 遠端專案的使用者同樣受益。使用情境是瀏覽已封存的變更（封存之後的查閱階段），不屬於任何一支技能的步驟。

這個變更是討論 `embedded-host-needs-11` 的第 2 個，也是最後一個（I3 與 I4）。

## What Changes

- `speclink list --archived --json` 的每一項多一個鍵 `whyExcerpt`：已封存變更的提案第一個 Why 段落裡第一個有內容的行，不截斷。規則和 `speclink list --json --detail` 的同名鍵完全相同，由引擎的同一個函式算出。提案不存在、沒有 Why 段落或段落沒有內容時不出現。
- 子指令與旗標：沒有新的子指令或旗標。`--archived` 仍然只能和 `--json` 一起用，仍然不能和 `--specs`、`--changes`、`--detail` 並用。不讀 stdin。成功時 exit code 是 0。
- 提案加進已封存清單既有的那一次批次讀取，不為每一筆多發一次對儲存的呼叫。
- 線上格式：已封存清單回應的每一項加同名的選填欄位，Server 的 `GET /archived` 一律帶上；連到遠端的 CLI 用這份回應輸出 `whyExcerpt`。
- Desktop 遠端專案的已封存卡片因此有描述列，和本機專案的卡片相同。Desktop 的程式不必改，只補測試。
- 動詞參考文件（英文與繁體中文）在 `list --archived --json` 與 `GET /archived` 兩處說明這個鍵。
- Node SDK 文件（英文與繁體中文）新增一小節，說明沒有 `createdById` 的項目怎麼歸到人：有識別用識別，沒有時從 `createdBy` 取信箱比對自己的使用者名冊，在讀取時做，不改寫文件。

相容性影響：

- `speclink list --archived --json` 的 `--json` 輸出會變：提案有 Why 內容的項目多一個 `whyExcerpt` 鍵。既有的鍵、值與項目的順序不變。這個旗標沒有人眼輸出。逐位元比對這份輸出的回歸對照要更新；依鍵讀取的呼叫端不受影響。
- 不帶 `--archived` 的 `speclink list` 與 `speclink list --json` 逐位元不變。
- `GET /archived` 的回應多一個選填欄位，舊的讀取端忽略不認得的欄位；新的 CLI 連到舊版 Server 時這個鍵不出現，指令不失敗。
- 執行前掛鉤收到的命令名稱與參數不變（`list`，`archived` 是 true）。
- Desktop 本機專案的已封存清單不變（它用自己的快取，規則本來就是引擎的同一個函式）。
- `createdById` 的寫入與輸出規則不變；這個變更對它只加文件。

三種形態：

- 本機 repo：可用。
- 連到遠端的 checkout：可用，資料來自 `GET /archived` 的回應，不另外逐筆讀提案。
- 沒有本機規格檔的內嵌宿主：可用，經 `host.dispatch` 執行同一個 argv；提案和其他四份文件在同一次批次讀取裡取得。

不涉及設定欄位、生成的技能與 Agent 指令。

掃描既有規格的結果：verb-contract 的「已封存變更的清單」列出這份輸出的鍵，沒有 `whyExcerpt`；「清單的詳細輸出與 show 帶說明、階段與時間」定義了 `whyExcerpt` 的規則，但只管進行中的變更。client-protocol 的「已封存清單的呈現輔助欄位」規定桌面的已封存清單項有 `whyExcerpt`，沒有規定線上的回應要帶。server-verb-api 沒有規定 `GET /archived` 的說明欄位。user-documentation 沒有一條需求談到沒有識別的項目怎麼歸人。所以四份規格各新增一條需求，沒有既有的需求要改寫。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `verb-contract`: 已封存變更的清單每一項多 `whyExcerpt`，規則與進行中變更的同名鍵相同
- `client-protocol`: 線上的已封存清單項加選填欄位 `whyExcerpt`；桌面的遠端已封存清單項帶上它
- `server-verb-api`: `GET /archived` 的回應帶上 `whyExcerpt`，值與引擎的已封存清單相同，不增加對儲存的呼叫
- `user-documentation`: 動詞參考文件說明已封存清單的 `whyExcerpt`；Node SDK 文件說明沒有識別的項目怎麼歸到人

## Impact

- Affected specs: verb-contract、client-protocol、server-verb-api、user-documentation
- Affected crates and apps: speclink-core、speclink-verbs（只有測試）、speclink-protocol、speclink-remote（只有測試）、speclink-host、speclink-cli、speclink-node（只有測試）、apps/desktop（只有測試）
- Affected code:
  - Modified: crates/engine/speclink-core/src/lifecycle/listing.rs
  - Modified: crates/engine/speclink-core/src/command/tests.rs
  - Modified: crates/adapters/speclink-verbs/src/render/query.rs
  - Modified: crates/protocol/speclink-protocol/src/query.rs
  - Modified: crates/protocol/speclink-remote/tests/it/typed_client.rs
  - Modified: crates/host/speclink-host/src/documents.rs
  - Modified: crates/host/speclink-host/tests/documents.rs
  - Modified: crates/host/speclink-host/tests/http_door.rs
  - Modified: crates/host/speclink-host/tests/port_cost.rs
  - Modified: crates/adapters/speclink-cli/src/verbs/query.rs
  - Modified: crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
  - Modified: crates/adapters/speclink-node/__test__/host.spec.ts
  - Modified: apps/desktop/src-tauri/tests/it/remote_data.rs
  - Modified: docs/verb-contract.md
  - Modified: docs/verb-contract.zh-TW.md
  - Modified: docs/sdk-node.md
  - Modified: docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
