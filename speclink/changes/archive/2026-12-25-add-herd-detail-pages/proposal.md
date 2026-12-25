## Why

沒有 agent 在做的變更，在 Speclink Herd 只看得到一張卡片。要看提案、任務或規格怎麼寫，得切回 Speclink Desktop，再回來按開工。

目標使用者是決定下一個要開工哪個變更、或要確認討論結論的開發者，影響規劃、實作與品質關卡三個階段：看完內容，直接在同一頁開工。

## What Changes

- 點沒有 agent 的卡片與路線圖的列，主區顯示變更的整頁詳情；點討論卡顯示討論的整頁詳情。內容與版面和 Desktop 相同
- 左上角回到原本的看板或路線圖，右上角放和卡片相同的開工或下一步。專案設定的返回鈕改成同一種樣子：箭頭加文字
- 其他動作照 Desktop：分析、退回提案中、刪除、勾選與移動任務、改前置。沒有直接封存
- 「開啟」選單照 Desktop：用預設的 app 打開目前那一份文件、在 Finder 顯示、複製路徑

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 的詳情頁外觀與行為不變，只是「開啟」選單的元件換了位置。沒有新增引擎命令、動詞、文件種類或技能步驟；只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-detail-pages`: Speclink Herd 的變更與討論整頁詳情：從哪裡進入、怎麼回來、有哪些動作。`desktop-app` 寫的是 Desktop 的詳情頁，有直接封存、沒有開工；`herd-board` 只管看板；都沒有涵蓋。

### Modified Capabilities

- `herd-roadmap`: 沒有 agent 在做的列與沒有人在談的討論名稱，點了打開整頁詳情

## Impact

- Affected specs: 新增 `herd-detail-pages`，修改 `herd-roadmap`
- Affected code:
  - New:
    - apps/herd/core/src/detail.rs
    - apps/herd/core/src/detail/tests.rs
    - apps/herd/src/detail.ts
    - apps/herd/src/links.ts
    - apps/herd/src/components/BackButton.tsx
    - apps/herd/src/components/DetailHeader.tsx
    - apps/herd/src/components/OpenDocument.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/ChangePage.tsx
    - apps/herd/src/views/DiscussionPage.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/fakeDrag.tsx
    - packages/ui/src/components/DocumentActionsMenu.tsx
    - packages/ui/src/__tests__/documentActionsMenu.test.tsx
    - packages/ui/src/markdown.css
    - packages/ui/src/__tests__/markdownStyles.test.ts
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/index.css
    - apps/herd/src/board.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/CoreUpdateNotice.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/coreUpdates.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/i18n.tsx
    - packages/ui/src/components/ArchivedDetailPage.tsx
    - packages/ui/src/components/ChangeDetailPage.tsx
    - packages/ui/src/components/DeltaBadges.tsx
    - packages/ui/src/components/DetailHeader.tsx
    - packages/ui/src/components/DetailShell.tsx
    - packages/ui/src/components/DiscussionDetailPage.tsx
    - packages/ui/src/components/TicketView.tsx
    - packages/ui/src/__tests__/changeDetailPage.test.tsx
    - packages/ui/src/__tests__/discussionDetailPage.test.tsx
    - packages/ui/src/__tests__/theme.test.ts
    - apps/desktop/src/App.tsx
    - apps/desktop/src/index.css
    - apps/desktop/src/store.ts
    - apps/desktop/src/adapter/fsActions.ts
    - apps/desktop/src/i18n/messages.ts
  - Removed:
    - apps/desktop/src/components/DocumentActionsMenu.tsx
    - apps/desktop/src/__tests__/documentActionsMenu.test.tsx
