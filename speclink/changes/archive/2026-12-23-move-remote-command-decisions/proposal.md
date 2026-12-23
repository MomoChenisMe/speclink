## Why

桌面 app 連遠端專案時，有 8 個 Tauri command 在指令本體裡自己做判斷，例如「server 回 404 就當成沒有內容」。Tauri command 沒有任何自動測試會執行到（`apps/desktop/src-tauri/src/lib.rs` 沒有測試模組，整合測試也呼叫不到私有的 command），所以這些判斷改壞了，要等使用者打開畫面才會發現。同樣的 404 判斷還重複寫了 4 次。專案設定的 design 規則已改成「Tauri command 只做接線，不放判斷；需要判斷時移到遠端模組並補測試」，這個變更讓現有程式符合它。

受益的是維護桌面 app 的開發者與實作變更的 AI agent（apply 與審查階段）：改遠端讀寫時，判斷和測試在同一個模組。使用 app 的人不會看到任何差異。

這個變更不改變正式規格承諾的行為：指令名稱、參數、回傳形狀與錯誤文字都逐字相同，只換判斷所在的位置。對照過的正式規格：

- `speclink/specs/remote-workspace-data/spec.md`（遠端讀寫與本地同形、批次任務中途失敗要回報已完成筆數）
- `speclink/specs/desktop-app/spec.md`（文件三態、遠端工單 404 顯示空態、遠端封存工單原文解析、進行中變更可自看板退回提案中、放棄審查／驗證）
- `speclink/specs/remote-resilience/spec.md`（離線與存取被拒時寫入即拒）

## What Changes

判斷從 `apps/desktop/src-tauri/src/lib.rs` 移到 `apps/desktop/src-tauri/src/remote.rs`，並在那裡補測試：

| Tauri command | 移走的判斷 | 移到 `remote.rs` 的哪裡 |
| --- | --- | --- |
| `remote_document`、`remote_spec_document`、`remote_archived_document` | 404 讀成 null，其他錯誤照傳，找到時只取內文 | 新的純函式 `none_if_missing`：`Result<T, RemoteError>` → `Result<Option<T>, RemoteError>`；三個 command 經同模組的 `content_if_found` 呼叫它並取出內文 |
| `remote_station_ticket` | 不認得的站別不送請求、直接 null；工單轉成前端資料 | 新方法 `RemoteWorkspace::live_ticket_json` |
| `remote_archived_station_ticket` | 不認得的站別直接 null；404 讀成 null；原文交引擎解析 | 新方法 `RemoteWorkspace::archived_ticket_json` |
| `remote_discard_station` | 不認得的站別不送請求，回 `unknown station: <站別>` | 既有方法 `RemoteWorkspace::discard_station` 開頭 |
| `remote_revert_change_to_proposed` | 有守門證據時轉成與本機同形的結構化錯誤，沒有就用原訊息 | 新的純函式 `revert_error_text`：`RemoteError` → `String` |
| `remote_set_all_tasks` | 組出「批次寫回中止（已完成 N 筆）：<原因>」 | `SetTasksFailure` 的 `Display` |

- 既有的 `discussion_document_of` 改用 `none_if_missing`，404 判斷在遠端模組只剩一份。
- 移完後，8 個 command 只剩取得 workspace、呼叫一個方法、轉換錯誤。
- `lib.rs` 檔頭說明目前寫「每個 command 是對 speclink-desktop-core 的單行委派」，與實際情況不符，改成現行的分工：本機邏輯在 speclink-desktop-core，遠端與檔案監看的邏輯在本 crate 不用 Tauri 型別的模組，command 只做接線。

**相容性影響**：無。沒有新增或變更 CLI 指令、設定欄位、`--json` 欄位、HTTP 介面、引擎命令或技能；前端呼叫的指令名稱與收到的資料都不變。

## Non-Goals

- **三個含步驟順序的 command 不動**：`connection_remove`（先取消登入再刪條目）、`connection_login_start`（登入結束後交付 token）、`remote_watch`（註冊失敗要入帳）。它們同時操作連線、登入與事件三份 app 狀態，搬進單一模組只會多一層轉接。
- **不改 `RemoteWorkspace::document`、`spec_document`、`archived_document`、`station_ticket` 的回傳型別**：考慮過讓它們直接回 `Option`，但既有整合測試靠 404 錯誤本身斷言（例如不存在的 artifact 是 404），改型別就得改那些測試，失去「測試不改、行為不變」的證據。
- **不把遠端模組搬到 speclink-desktop-core 或新 crate**：好處只有測試時不用編譯 Tauri，但會牽動大量既有檔案。
- **不改 speclink-remote 的 `station_ticket_if_any`**：它以錯誤代碼 `not_found` 判斷，CLI 也在用，屬於另一個 crate 的契約。
- **不統一 command 的背景執行失敗訊息**，也不調整只有接線的長 command。

## Impact

- Affected specs: 無（不改規格）
- Affected code:
  - Modified:
    - apps/desktop/src-tauri/src/lib.rs
    - apps/desktop/src-tauri/src/remote.rs
    - apps/desktop/src-tauri/tests/it/remote_data.rs
    - apps/desktop/core/src/query.rs（只改 `station_by_noun` 的一句註解）
  - New: (none)
  - Removed: (none)
- 影響的 app 與 crate：apps/desktop（crate `speclink-desktop`）。speclink-desktop-core 只更正一句因搬移而過期的註解，程式不動；speclink-core、speclink-remote、speclink-server 與前端不動。
