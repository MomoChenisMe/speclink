## Why

正式規格的清單（`speclink list --specs --json`）每一筆只有 `id` 與 `path`。要在清單上顯示「這份規格是做什麼的、有幾條需求、上次是哪一個變更改的」，讀取端只能自己把每一份規格全文讀回來再解析：Desktop 的本機專案就是這樣做的，Desktop 的遠端專案與內嵌引擎的宿主拿不到這些資料，規格清單只剩名稱。宿主若自己解析，就得跟著規格文件的格式走，格式一改就壞。

「上次修改」另有一個問題：文件的寫入時間在匯入、clone 或複製之後全部變成同一刻，沒有資訊。封存時引擎已經在每一條需求後面寫下 `@trace`（來源變更與更新時間），它在規格內文裡，搬到哪裡都還在，卻沒有任何清單把它說出來。

目標使用者：把引擎內嵌進自己系統的宿主開發者，以及在那些畫面上查正式規格的 PM 與 SA；Desktop 遠端專案的使用者同樣受益。使用情境是瀏覽正式規格清單（封存之後的查閱階段），不屬於任何一支技能的步驟。

這個變更是討論 `embedded-host-needs-11` 的第 1 個（I1 與 I2）。

## What Changes

- `speclink list --specs --json` 可以和 `--detail` 並用（原本以用法錯誤拒絕）。並用時 `specs` 的每一項在 `id` 與 `path` 之外多四個鍵：
  - `purposeExcerpt`：正式規格 Purpose 段第一個非空行的原文，不截斷；沒有內容時不出現。
  - `requirementCount`：需求標題的數量，一定出現。
  - `lastChange`：全文 `@trace` 裡更新時間最新的那一段的來源變更名稱。
  - `lastChangeDate`：同一段的更新日期，只給 `YYYY-MM-DD`。沒有任何 `@trace` 時這兩個鍵都不出現。
- 子指令與旗標：沒有新的子指令或旗標；`list` 既有的 `--specs`、`--json`、`--detail` 不再互斥。不讀 stdin。成功時 exit code 是 0；`--detail` 不帶 `--json`、`--detail` 與 `--archived` 並用，仍然以用法錯誤拒絕。
- 摘要的規則放進 speclink-core，Desktop 本機的規格清單改成呼叫它（需求數與 Purpose 摘要），不再自己實作一份。
- 線上格式：正式規格清單回應的每一項加同名的四個選填欄位，Server 的 `GET /specs` 一律帶上；連到遠端的 CLI 用這份回應組出 `--detail` 的輸出。
- Desktop 遠端專案的規格清單項因此帶 Purpose 摘要與需求數，佔位文字照本機的規則標成「Purpose 待補」。
- 動詞參考文件（英文與繁體中文）說明新的輸出，拿掉「`--detail` 不能和 `--specs` 一起用」。

相容性影響：

- 不帶 `--detail` 的 `speclink list --specs --json` 與人眼的 `speclink list --specs` 逐位元不變；三支技能（discuss、propose、manual）讀的就是這個輸出，不受影響。
- `speclink list --specs --json --detail` 原本是用法錯誤（CLI 非零 exit code、宿主套件與 Node SDK 的 `invalid_argv`），現在成功並輸出清單。沒有已知的呼叫端依賴這個錯誤。
- `speclink list --json --detail`（沒有 `--specs`）的輸出不變。
- `GET /specs` 的回應多了選填欄位，舊的讀取端忽略不認得的欄位；新的 CLI 連到舊版 Server 時新鍵不出現，指令不失敗。
- Server 的入口處理 `GET /specs` 時，執行前掛鉤收到的命令仍是 `list`、`specs` 仍是 true，但參數 `detail` 從 false 變成 true。只依命令名稱判斷的掛鉤不受影響；依 `detail` 的值判斷的掛鉤要跟著調整。
- Desktop 本機規格清單的欄位與值不變（同一條規則搬了位置）。

三種形態：

- 本機 repo：可用。
- 連到遠端的 checkout：可用，資料來自 `GET /specs` 的回應，不另外逐份讀規格。
- 沒有本機規格檔的內嵌宿主：可用，經 `host.dispatch` 執行同一個 argv；規格全文以一次批次讀取取得。

不涉及設定欄位、生成的技能與 Agent 指令。

掃描既有規格的結果：verb-contract 的「清單的詳細輸出」規定 `--detail` 與 `--specs` 並用要被拒絕，這個變更改掉它；client-protocol 與 server-verb-api 沒有規定正式規格清單回應的欄位；desktop-app 的「規格頁提供清單、搜尋與展開檢視」已經規定規格列顯示 Purpose 摘要與需求數，沒有分本機與遠端，所以不必修改。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `verb-contract`: 「清單的詳細輸出」不再拒絕 `--detail` 與 `--specs` 並用；新增正式規格清單的詳細輸出（四個鍵與各自的規則）
- `client-protocol`: 正式規格清單回應的項目加四個選填欄位；桌面的遠端規格清單項帶 Purpose 摘要、需求數與佔位標記
- `server-verb-api`: `GET /specs` 的回應帶上四個欄位，值與引擎的詳細清單相同
- `user-documentation`: 動詞參考文件說明正式規格清單的詳細輸出

## Impact

- Affected specs: verb-contract、client-protocol、server-verb-api、user-documentation
- Affected crates and apps: speclink-core、speclink-verbs、speclink-cli、speclink-protocol、speclink-remote（只有測試）、speclink-host、speclink-node（只有測試）、apps/desktop
- Affected code:
  - Modified: crates/engine/speclink-core/src/lifecycle/listing.rs
  - Modified: crates/engine/speclink-core/src/command/mod.rs
  - Modified: crates/engine/speclink-core/src/command/tests.rs
  - Modified: crates/engine/speclink-core/src/store.rs
  - Modified: crates/adapters/speclink-verbs/src/families/query.rs
  - Modified: crates/adapters/speclink-verbs/src/parse.rs
  - Modified: crates/adapters/speclink-cli/src/verbs/query.rs
  - Modified: crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
  - Modified: crates/protocol/speclink-protocol/src/query.rs
  - Modified: crates/protocol/speclink-remote/tests/it/typed_client.rs
  - Modified: crates/host/speclink-host/src/http/routes.rs
  - Modified: crates/host/speclink-host/src/port_view.rs
  - Modified: crates/host/speclink-host/tests/http_door.rs
  - Modified: crates/host/speclink-host/tests/port_cost.rs
  - Modified: crates/adapters/speclink-node/__test__/host.spec.ts
  - Modified: apps/desktop/core/src/query.rs
  - Modified: apps/desktop/src-tauri/src/remote.rs
  - Modified: apps/desktop/src-tauri/tests/it/remote_data.rs
  - Modified: docs/verb-contract.md
  - Modified: docs/verb-contract.zh-TW.md
  - New: (none)
  - Removed: (none)
