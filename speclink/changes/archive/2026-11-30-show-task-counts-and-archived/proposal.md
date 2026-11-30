## Why

內嵌引擎的宿主在執行前掛鉤裡用 `show --json --detail` 判斷一個變更能不能封存，封存之後也想用同一個動詞確認結果。真實驗收之後發現 `show` 有兩個缺口（討論 embedded-host-needs-12 的 J5、J8）：

- `show <變更> --json` 沒有任務數。引擎為了算 `stage` 已經數過任務，卻沒有輸出；掛鉤要另外讀一整份 `list --json --detail` 才拿得到 `completedTasks` 與 `totalTasks`。
- `show` 讀不到已封存的變更。封存成功之後執行 `show 2026-11-30-<變更> --json` 回 not found。已封存變更的自由欄位只能從 `list --archived --json` 讀，章的內容（誰蓋的、commit、指紋）與落地記錄沒有任何動詞讀得到。`artifact cat --change` 與 `evidence show` 早就認得已封存的變更，`show` 是唯一的例外。

目標使用者是把引擎內嵌在自己伺服器的整合者，以及在封存前後用 `show` 查證的 Agent 與工具；對應的流程階段是封存前的守門與封存後的確認、稽核。

掃過的相關正式規格：verb-contract（`show` 的輸出、「artifact cat 讀取已封存變更的文件」的名稱解析）、client-protocol 與 server-verb-api（單筆變更的回應、已封存清單）、user-documentation（動詞參考文件與 SDK 文件）。沒有一份涵蓋「`show` 讀已封存的變更」。

## What Changes

- **任務數**：`speclink show <變更> --json` 一律多回 `completedTasks` 與 `totalTasks`（整數），不限 `--detail`，數法和 `list --json` 相同。
- **讀已封存的變更**：`speclink show <名稱>` 找不到進行中的變更（也不是正式規格的名稱）時，改讀已封存的變更。名稱解析和 `artifact cat --change` 同一份：給封存名稱（`日期-變更`）就是那一個；給變更原本的名稱就取最新的一筆。
- 已封存變更的 `--json` 輸出和進行中的變更同一組鍵（文件內容、`deltaSpecs`、`fields`、`landed`、任務數、建立者等），另外多 `archivedAs`（封存名稱）、`archivedAt`（封存時間）與有記錄時的 `archivedBy`。關卡物件照封存時的結局：有章、沒有帶著工單 → `stamped` 與章的欄位（`--detail` 時含 `scope`）；帶著未結的工單封存 → `notPassed`；沒有記錄 → 不輸出。已封存的變更沒有 `stage`。
- **連線協定與 Server**：多一條讀取已封存變更的端點，連到遠端的 CLI 在找不到進行中的變更時改問它。
- **文件**：動詞參考文件與 SDK 文件（中英兩版）寫明任務數的兩個鍵、`show` 對已封存變更的解析規則與輸出。

指令介面沒有新的子指令或旗標，`show` 仍然不讀 stdin。成功時 exit code 是 0；找不到時的訊息與 exit code 不變。

三種形態下的結果：

| 項目 | 本機專案 | 連到遠端的 checkout | 內嵌宿主 |
| --- | --- | --- | --- |
| `show --json` 的任務數 | 可用 | 可用（取自同一份任務文件，不改協定） | 可用（`dispatch` 與掛鉤的 `read`） |
| `show` 讀已封存的變更 | 可用 | 可用；舊版 Server 沒有新端點時照舊回 not found | 可用（`dispatch`、掛鉤的 `read`、HTTP 入口的新端點） |

相容性影響：

- `--json`：進行中變更的 `show --json` 多兩個鍵 `completedTasks`、`totalTasks`，既有的鍵與值不變。
- 行為：原本回 not found 的名稱（已封存的變更）現在成功。原本解析得到的名稱（進行中的變更、正式規格）結果不變：已封存的變更排在最後才找。
- 人眼輸出：進行中的變更與正式規格不變；已封存的變更用同一支輸出函式印出它的文件。
- 回歸對照：`show --json` 的 golden 與 CLI 測試要同批更新。

## Non-Goals

（design.md 會寫，這裡不重複。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `verb-contract`: `show --json` 多任務數；`show` 在找不到進行中的變更時讀已封存的變更，並定義它的輸出
- `client-protocol`: 多一個已封存變更的單筆讀取回應
- `server-verb-api`: 多一條已封存變更的單筆讀取端點
- `user-documentation`: 動詞參考文件與 SDK 文件說明任務數與已封存變更的讀取

## Impact

- Affected specs: verb-contract、client-protocol、server-verb-api、user-documentation
- Affected crates and apps: speclink-core、speclink-verbs、speclink-cli、speclink-protocol、speclink-remote、speclink-host、speclink-node（測試）、speclink-desktop-core（只補一個對應分支，行為不變）
- 相依：stamp-recorded-facts（同一批關卡輸出與連線協定的檔案；已封存變更的章要帶出它新增的鍵）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/src/command/mod.rs
    - crates/engine/speclink-core/src/command/tests.rs
    - crates/engine/speclink-core/src/quality/station.rs
    - crates/engine/speclink-core/src/lifecycle/listing.rs
    - crates/adapters/speclink-verbs/src/render/query.rs
    - crates/adapters/speclink-cli/src/verbs/query.rs
    - crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
    - crates/adapters/speclink-cli/tests/it/show_detail.rs
    - crates/adapters/speclink-cli/tests/it/free_fields.rs
    - crates/adapters/speclink-cli/tests/it/meta_time_stamps.rs
    - crates/protocol/speclink-protocol/src/query.rs
    - crates/protocol/speclink-remote/src/client.rs
    - crates/protocol/speclink-remote/src/convert.rs
    - crates/protocol/speclink-remote/tests/it/typed_client.rs
    - crates/host/speclink-host/src/documents.rs
    - crates/host/speclink-host/src/http/router.rs
    - crates/host/speclink-host/src/http/routes.rs
    - crates/host/speclink-host/src/http/wire.rs
    - crates/host/speclink-host/src/http/coverage.rs
    - crates/host/speclink-host/tests/http_door.rs
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - apps/desktop/core/src/query.rs
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
