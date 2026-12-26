## Why

一場討論常常分好幾批寫提案。在 Speclink Herd 裡，寫完前幾刀就停下來的 agent 會顯示成它最後寫的那個變更，看不出討論還沒做完；點那張討論卡又直接跳進 agent 的終端機，看不到討論的內容。同一張卡片會到哪裡，要看有沒有 agent 才知道，而終端機右邊的看板清單與 Speclink Desktop 都是點卡片看內容。

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個 agent 的開發者；情境是討論定案之後寫提案、以及實作途中回頭看變更內容的階段（`speclink-discuss`、`speclink-propose`、`speclink-apply`）。

## What Changes

- 點變更或討論一律打開整頁詳情，不看有沒有 agent、agent 在做什麼。包含看板的卡片、路線圖的列與討論的名稱、手動驗收的變更名稱、搜尋結果
- 進入終端機改由 agent 自己的那一格：看板卡片下方的那一列、路線圖與手動驗收的 agent 按鈕、整頁詳情裡的 agent 按鈕、搜尋結果的 agent。這些原本就有，行為不變
- 卡片「⋯」裡的「看整頁詳情」拿掉，點卡片就是它
- 寫完提案停下來的 agent，在那場討論還有刀沒轉出時算在討論上：左欄與終端機卡上方的名稱、左欄第二行、右欄與系統通知都寫討論，不寫它最後寫的那個變更。正在寫或在等使用者時、以及刀都轉出之後，照舊寫變更
- 這時右欄最下面的「做完接」寫「寫提案」，和旁邊的按鈕相同

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `herd-board`: 點卡片改成打開整頁詳情，點 agent 那一列才進入終端機；「⋯」不再有「看整頁詳情」
- `herd-detail-pages`: 整頁詳情從每一張卡片與路線圖的每一列打開，不限沒有 agent 的
- `herd-roadmap`: 點變更的列與討論的名稱打開整頁詳情
- `herd-manual-checks`: 按變更的名稱打開整頁詳情
- `herd-search`: 選變更或討論打開整頁詳情
- `herd-app`: 新增「算在討論上」的規則，名稱與第二行照它寫
- `herd-side-detail`: 右欄照「算在討論上」顯示討論，「做完接」寫出「寫提案」
- `herd-start-work`: 算在討論上的 agent 不在 flockbell 顯示變更的進度與下一步

## Impact

- Affected specs: herd-board、herd-detail-pages、herd-roadmap、herd-manual-checks、herd-search、herd-app、herd-side-detail、herd-start-work
- 既有規格掃描：看板、路線圖、詳情、搜尋、手動驗收與左欄的行為都已經有各自的規格，這次只改它們，不需要新的 capability。`herd-notifications` 寫明通知的名稱和左欄相同，`herd-skill-picker` 寫明帶入 agent 在做的變更或討論，兩者跟著 `herd-app` 走，不必改。`herdr-work-labels` 管標籤怎麼貼，這次不動。
- 只影響 Speclink Herd（`speclink-herd-core` 與 `apps/herd` 的前端）。不動引擎、CLI、Server、Speclink Desktop、技能與設定欄位，也不動 Herdr 的面板與它的規則檔
- 相容性：沒有 CLI 指令或 `--json` 輸出改變。使用者的習慣會變：原本點卡片進入終端機，改成點卡片下方 agent 的那一列
- Affected code:
  - Modified:
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/close.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/flockbell.rs
    - apps/herd/core/src/flockbell/tests.rs
    - apps/herd/core/src/search.rs
    - apps/herd/core/src/search/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/src-tauri/src/alerts/tests.rs（只補測試缺的欄位：前一個變更替狀態加了 `unlisted`，這裡沒有跟著填，`cargo test -p speclink-herd` 編不過）
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/search.ts
    - apps/herd/src/rowProgress.ts
    - apps/herd/src/work.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/views/ManualChecksPage.tsx
    - apps/herd/src/components/AgentFooter.tsx
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/__tests__/openBoard.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - apps/herd/src/__tests__/rowProgress.test.tsx
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
  - New: （無）
  - Removed: （無）
