## Why

Speclink Herd 左欄的專案標題列寫著「main ↑171」，只看得出有 171 個提交還沒推送，按了沒有反應：看不到是哪些提交、最後一次推送是多久以前，要推送也得自己打開終端機。分支名稱大部分時候都是 `main`，一直寫著也沒有告訴使用者什麼。

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個專案的開發者；情境是好幾個變更都封存並提交之後（`speclink-archive`、`speclink-commit`），要決定現在能不能推送的時候。

## What Changes

- 專案標題列停在主要分支時不寫分支名稱，只留「↑171」；停在別的分支時才寫出名稱。主要分支以遠端的預設分支為準，讀不到時認 `main` 與 `master`
- 「↑171」變成可以按的，打開還沒推送的提交清單：標題寫幾個、下一行寫分支與最後推送的提交在多久以前；提交由新到舊、依日期分組，先列 5 個，其餘按「還有 N 個」展開
- 清單上有「交給 agent 推送」：開一個新的 agent 去推送，左欄寫「推送 main 的 171 個提交」。app 自己不執行 `git push`
- 交給它的那句話寫明：遠端有這裡沒有的提交時先停下來問使用者，不自己合併，也不強制推送
- 有 agent 正在推送時，按鈕換成進入那一個 agent，不能再交一次。數量等真的推送出去才消失

## Capabilities

### New Capabilities

- `herd-unpushed-commits`: 還沒推送的提交清單，以及把推送交給 agent。最接近的既有規格是 `herd-app` 與 `herd-start-work`：前者只規定標題列寫出數量，後者的工作都屬於某個變更或討論，推送不屬於任何一個

### Modified Capabilities

- `herd-app`: 停在主要分支時不寫分支名稱；數量是可以按的

## Impact

- Affected specs: herd-unpushed-commits（新增）、herd-app
- 既有規格掃描：`herd-app` 的「專案標題列顯示分支與還沒推送的數量」規定數量怎麼算，這次不改算法；「專案整列都可以點」要補上數量也有自己的動作。`herd-agent-lifecycle` 的「開的 agent 帶上來源標籤」與「重新打開的 agent 帶回那一句話」照用。`herd-lead-agent` 與 `herd-start-work` 的條文不變
- 影響 apps/herd 的前端、`speclink-herd-core`、apps/herd/src-tauri 的指令接線，以及 packages/ui 的匯出（只把已經有的浮層元件與相對日期匯出，不改元件）。不動 Speclink Desktop 的畫面、引擎、CLI、Server、技能與設定欄位
- 相容性：沒有 CLI 指令或 `--json` 輸出改變。Speclink Herd 送給前端的專案狀態多一個欄位，只有它自己的前端在讀。新的標籤 `speclink-herd.push` 只有 Speclink Herd 讀寫，Herdr 與 flockbell 不認得它，也不受影響
- 需求來自討論 `herd-board-links-and-branch`。依賴變更 `declutter-herd-agent-header` 是照討論排的先後，兩者沒有改同一條規格
- Affected code:
  - New:
    - apps/herd/src/unpushed.ts
    - apps/herd/src/components/UnpushedCommits.tsx
    - apps/herd/src/__tests__/unpushedCommits.test.tsx
  - Modified:
    - apps/herd/core/src/branches.rs
    - apps/herd/core/src/branches/tests.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/work.rs
    - apps/herd/core/src/work/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/reopen.rs
    - apps/herd/core/src/reopen/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/work.ts
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - packages/ui/src/index.ts
  - Removed: （無）
