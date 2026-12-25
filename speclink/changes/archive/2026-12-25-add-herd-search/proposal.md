## Why

同時有好幾個專案時，使用者記得名稱，卻不記得在哪個專案、是變更還是規格。現在要先點對專案、再點對頁面、再用那一頁的搜尋框找。

目標使用者是同時顧好幾個專案的開發者，影響所有階段：按一個快捷鍵，輸入幾個字就能到想去的地方。

## What Changes

- 左上角多「搜尋」，快捷鍵是 ⌘K
- 一次找清單上所有專案的 agent、變更、討論、規格、手冊與已封存的變更
- 比對名稱、一行說明與規格的需求標題
- 結果依種類分組，寫出是哪個專案；方向鍵選、Enter 打開、Esc 關閉
- 各頁自己的搜尋框不變，只找那一頁

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能；`speclink discuss search` 與 Speclink Desktop 的搜尋不變。同一個名稱的變更封存過好幾次時，Desktop 的討論頁寫出與打開的改成最近的那一份，原本是最舊的。沒有新增引擎命令、動詞、文件種類或技能步驟；只找規格在本機的專案，規格在團隊伺服器上的專案這次只找得到 agent（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-search`: Speclink Herd 跨專案的搜尋：找什麼、比對什麼、怎麼排列與打開。`desktop-app` 的搜尋只找一個專案的變更與討論，而且比對全文；`herd-app` 沒有搜尋；都沒有涵蓋。

### Modified Capabilities

- `herd-settings`: 「一般」列出的快捷鍵多一個搜尋 ⌘K
- `herd-detail-pages`: 變更已經封存時，詳情頁除了回去的按鈕，也能打開封存的那一份

## Impact

- Affected specs: 新增 `herd-search`；修改 `herd-settings`、`herd-detail-pages`
- Affected code:
  - New:
    - apps/herd/core/src/search.rs
    - apps/herd/core/src/search/tests.rs
    - apps/herd/src/search.ts
    - apps/herd/src/components/SearchDialog.tsx
    - apps/herd/src/components/OptionList.tsx
    - apps/herd/src/__tests__/listings.ts
    - apps/herd/src/__tests__/search.test.ts
    - apps/herd/src/__tests__/searchDialog.test.tsx
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/herdState.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/ManualView.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/components/SkillList.tsx
    - apps/herd/src/detail.ts
    - apps/herd/src/terminal/session.ts
    - apps/herd/src/__tests__/settings.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/onMac.ts
    - crates/engine/speclink-core/src/lifecycle/listing.rs
    - packages/ui/src/archived.ts
    - packages/ui/src/index.ts
    - packages/ui/src/components/PromotedDoc.tsx
    - packages/ui/src/components/DiscussionDetailPage.tsx
    - packages/ui/src/__tests__/archived.test.ts
    - packages/ui/src/__tests__/promotedDoc.test.tsx
    - apps/desktop/src/App.tsx
    - apps/desktop/src/__tests__/App.test.tsx
  - Removed: (none)
