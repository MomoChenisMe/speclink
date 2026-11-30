## Why

內嵌引擎的宿主用執行前掛鉤決定一個變更能不能封存：它讀兩個品質關卡的章，再和正式分支上的檔案比對。真實驗收之後發現，蓋章的當下引擎知道四件事，卻沒有留下來或沒有說出來（討論 embedded-host-needs-12 的 J1、J2、J3、J6）：

- 用 `--accept` 蓋的章和乾淨的章，輸出完全相同。工單在蓋章時被刪除，「最後一輪還留著幾條必修的發現」從此查不到，宿主只能把帶保留的章一律當成通過。
- 蓋章時已經不在工作目錄的檔（遠端與內嵌是呼叫端宣告的 `missing`）只用來檢查，沒有寫進章。宿主確認不了那些檔在正式分支上也刪掉了。
- metadata 存的是完整的蓋章時間，輸出的 `stampedAt` 卻只有日期。兩個關卡同一天蓋章、同一個檔的指紋不同時，分不出哪一個比較新。
- CLI 蓋章時一律把 checkout 的 `HEAD` 記成章的 commit，不看工作目錄。先跑品質關卡、之後才 commit 的流程裡，那個 commit 不含蓋章的內容；宿主曾經因此把沒有合併的變更判成已合併。

目標使用者是把引擎內嵌在自己伺服器的整合者，以及讀 `show --json` 做封存判斷的任何工具；對應的流程階段是兩個品質關卡蓋章之後、封存之前。

掃過的相關正式規格：review-station、verify-station（章的欄位與 commit 的規則）、verb-contract（`show --json` 與 `list --json --detail` 的關卡輸出）、client-protocol（線上的關卡欄位）、user-documentation（SDK 文件與動詞參考文件）。

## What Changes

- **殘留的必修發現數**：`review stamp` 與 `verify stamp` 成功時，章多記一個數字：蓋章時最後一輪非 SUGGESTION 的發現數（和蓋章守門同一個數法，含帶 `(accepted)` 的行）。乾淨的章記 0；大於 0 代表這個章是用 `--accept` 蓋的。`show --json` 與 `list --json --detail` 的已蓋章關卡多一個鍵 `outstanding`。
- **蓋章時已經不在的檔**：章多記一份路徑清單。本機蓋章記「在工單的 Scope 聯集裡、蓋章時已經不在工作目錄」的路徑；遠端與內嵌記呼叫端宣告的 `missing`。只有 `show --json --detail` 輸出，鍵是 `missing`，至少有一條時才出現。章的凍結判定不看它。
- **帶時間的蓋章時間**：已蓋章的關卡多一個鍵 `stampedAtTime`，值是 metadata 記下的原樣（RFC 3339、帶時區、到秒）。`stampedAt` 維持日期。
- **章的 commit 只在內容一致時記**：CLI 的 `review stamp` 與 `verify stamp`（本機專案與連到遠端的 checkout）改成只在 Scope 聯集的每個路徑在工作目錄的內容都和 `HEAD` 上相同時，才把 `HEAD` 交給引擎。有未提交的修改、有未追蹤的檔，或宣告已刪除的檔在 `HEAD` 上還在，就不提供 commit；蓋章照常成功。
- **連線協定**：關卡狀態的回應多三個選填欄位（`outstanding`、`stampedAtTime`，單筆變更的回應另有 `missing`）。
- **文件**：動詞參考文件與 SDK 文件（中英兩版）寫明三個新鍵、章的 commit 何時出現、內嵌的宿主什麼時候才給 `headCommit`、`change landed` 的 commit 是人回報的值。同一批修正動詞參考文件裡 `stampedAt` 的範例（現在寫成帶時間，實際輸出是日期）。

指令介面沒有新的子指令、旗標或 stdin 欄位；exit code 與蓋章的 stdout 不變。

三種形態下的結果：

| 項目 | 本機專案 | 連到遠端的 checkout | 內嵌宿主 |
| --- | --- | --- | --- |
| 記殘留的必修發現數 | 可用 | 可用（Server 端的引擎計數） | 可用 |
| 記已經不在的檔 | 可用（引擎看工作目錄） | 可用（CLI 宣告 `missing`） | 可用（宿主在 stdin 宣告 `missing`） |
| `stampedAtTime` | 可用 | 可用；舊版 Server 不回這個欄位時鍵不出現 | 可用 |
| commit 只在內容一致時記 | 可用（CLI 檢查） | 可用（CLI 檢查） | 不適用：commit 由宿主從 stdin 給，引擎不讀 git；文件寫明宿主該守的規則 |

相容性影響：

- `--json`：已蓋章的關卡多 `outstanding` 與 `stampedAtTime`（`show --json`、`list --json --detail`），`show --json --detail` 在有記錄時多 `missing`。既有的鍵與值不變。這次變更之前蓋的章沒有新記錄，新鍵不出現。`list --json`（不帶 `--detail`）不變。
- 人眼輸出：不變。
- 行為：先跑品質關卡、之後才 commit 的流程，新蓋的章不再有 `commit`。讀 `commit` 的工具要把「沒有 commit」當成「蓋章的內容當時沒有對應的 commit」。舊章的 `commit` 仍是當時的 `HEAD`，語意和新章不同；文件寫明要確定就比對 `scope` 的指紋。
- 回歸對照：關卡輸出的 golden 與 CLI 測試要同批更新。

## Non-Goals

（design.md 會寫，這裡不重複。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `review-station`: 審查章多記殘留的必修發現數與蓋章時已經不在的檔；CLI 提供 commit 的條件從「讀得到 HEAD」收緊成「Scope 聯集的內容和 HEAD 一致」
- `verify-station`: 驗證章的同一組改動
- `verb-contract`: `show --json`、`list --json --detail` 的已蓋章關卡多 `outstanding`、`stampedAtTime`，`show --json --detail` 多 `missing`
- `client-protocol`: 線上的關卡狀態多三個選填欄位
- `user-documentation`: SDK 文件與動詞參考文件說明新鍵、章的 commit 何時出現，並修正 `stampedAt` 的範例

## Impact

- Affected specs: review-station、verify-station、verb-contract、client-protocol、user-documentation
- Affected crates and apps: speclink-core、speclink-cli、speclink-verbs、speclink-protocol、speclink-remote、speclink-host、speclink-node（測試）。apps/desktop 不用改碼：它建構關卡狀態的兩處都用預設值補其餘欄位，只要重跑它的測試
- Affected code:
  - Modified:
    - crates/engine/speclink-core/src/quality/station.rs
    - crates/engine/speclink-core/src/quality/station/tests.rs
    - crates/engine/speclink-core/src/lifecycle/model.rs
    - crates/engine/speclink-core/src/lifecycle/tasks.rs
    - crates/engine/speclink-core/src/lifecycle/tasks/tests.rs
    - crates/engine/speclink-core/src/lifecycle/change_schema.rs（只有測試）
    - crates/adapters/speclink-cli/src/verbs/station.rs
    - crates/adapters/speclink-cli/tests/it/review_verbs.rs
    - crates/adapters/speclink-cli/tests/it/verify_verbs.rs
    - crates/adapters/speclink-cli/tests/it/change_landing.rs
    - crates/adapters/speclink-cli/tests/it/show_detail.rs
    - crates/adapters/speclink-verbs/src/inputs.rs（只有註解）
    - crates/adapters/speclink-verbs/src/render/query.rs
    - crates/protocol/speclink-protocol/src/query.rs
    - crates/protocol/speclink-remote/src/convert.rs
    - crates/host/speclink-host/src/http/wire.rs
    - crates/host/speclink-host/tests/station_wire.rs
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
