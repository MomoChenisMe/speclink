## Why

agent 問到既有的行為時，使用者要翻規格或手冊才能回答；想知道以前怎麼做，要翻已封存的變更。這三樣現在都只能切到 Speclink Desktop 看。

目標使用者是在討論、實作與品質關卡時需要查資料的開發者，包含不看程式、只看手冊的人：在同一個 app 裡找得到，也不必離開終端機。

## What Changes

- 專案的主區上方固定四頁：變更、已封存、規格、手冊，名稱、順序與圖示照 Desktop
- 已封存、規格、手冊的清單、搜尋框與點進去的詳情照 Desktop
- 手冊某一頁過期時，提示框多一顆「請 agent 重生這一頁」
- 終端機旁邊的右欄多一顆「查規格和手冊」，不離開終端機就能找一份來看，再按一下回到原本的變更
- 變更與討論的詳情裡，已經封存的相關變更與討論打得開；以前只說明它已經封存
- 修正右欄的「交給 agent」：選取的文字捲到看不見時先收起來，不再蓋住文件清單，捲回來再出現

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 的三頁外觀與行為不變。沒有新增引擎命令、動詞、文件種類或技能步驟；重生手冊用的是既有的技能。只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-document-pages`: Speclink Herd 的規格、手冊與已封存三頁、上方的四頁導覽、重生過期的手冊，以及在右欄查規格和手冊。`desktop-app` 與 `desktop-manual-page` 寫的是 Desktop 的頁面，沒有 agent；`herd-side-detail` 的右欄只管 agent 正在做的那一件；都沒有涵蓋。

### Modified Capabilities

- `herd-side-detail`: 「把選到的文字交給 agent」改成選取捲到看不見時先收起按鈕，不再停在右欄的邊上
- `herd-detail-pages`: 「回到原本的地方」多了「已封存」「規格」「手冊」三個可以回去的地方

## Impact

- Affected specs: 新增 `herd-document-pages`；修改 `herd-side-detail`、`herd-detail-pages`
- Affected code:
  - New:
    - apps/herd/core/src/library.rs
    - apps/herd/core/src/library/tests.rs
    - apps/herd/src/latest.ts
    - apps/herd/src/library.ts
    - apps/herd/src/components/ProjectTabs.tsx
    - apps/herd/src/components/LookupPanel.tsx
    - apps/herd/src/components/SideFrame.tsx
    - apps/herd/src/components/Unreadable.tsx
    - apps/herd/src/components/WriteManual.tsx
    - apps/herd/src/views/SpecsPage.tsx
    - apps/herd/src/views/ManualView.tsx
    - apps/herd/src/views/ArchivedPage.tsx
    - apps/herd/src/__tests__/documentPages.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
    - apps/herd/src/__tests__/openLibrary.ts
    - packages/ui/src/archived.ts
    - packages/ui/src/__tests__/archived.test.ts
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/detail.rs
    - apps/herd/core/src/detail/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/components/DetailHeader.tsx
    - apps/herd/src/components/OpenDocument.tsx
    - apps/herd/src/components/SendSelection.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/WriteCut.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/ChangePage.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/DiscussionPage.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/checks.ts
    - apps/herd/src/detail.ts
    - apps/herd/src/links.ts
    - apps/herd/src/work.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/openBeside.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/sendSelection.test.tsx
    - apps/desktop/src/App.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/delta.ts
    - packages/ui/src/lib/useGenerationLoad.ts
    - packages/ui/src/components/ArchivedDetailPage.tsx
    - packages/ui/src/components/ChangeDetailPage.tsx
    - packages/ui/src/components/DetailShell.tsx
    - packages/ui/src/components/DiscussionDetailPage.tsx
    - packages/ui/src/components/DocParts.tsx
    - packages/ui/src/components/ManualPage.tsx
    - packages/ui/src/components/PromotedDoc.tsx
    - packages/ui/src/components/SpecDetailPage.tsx
    - packages/ui/src/components/SpecList.tsx
    - packages/ui/src/components/ui/tabs.tsx
    - packages/ui/src/__tests__/archivedDetailPage.test.tsx
    - packages/ui/src/__tests__/manualPage.test.tsx
    - packages/ui/src/__tests__/promotedDoc.test.tsx
    - packages/ui/src/__tests__/specDetailPage.test.tsx
  - Removed: (none)
