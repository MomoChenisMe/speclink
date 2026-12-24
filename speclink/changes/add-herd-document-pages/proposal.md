## Why

agent 問到既有的行為時，使用者要翻規格或手冊才能回答；想知道以前怎麼做，要翻已封存的變更。這三樣現在都只能切到 Speclink Desktop 看。

目標使用者是在討論、實作與品質關卡時需要查資料的開發者，包含不看程式、只看手冊的人：在同一個 app 裡找得到，也不必離開終端機。

## What Changes

- 專案的主區上方固定四頁：變更、已封存、規格、手冊，名稱、順序與圖示照 Desktop
- 已封存、規格、手冊的清單、搜尋框與點進去的詳情照 Desktop
- 手冊某一頁過期時，提示框多一顆「請 agent 重生這一頁」
- 終端機旁邊的右欄多一顆「查規格和手冊」，不離開終端機就能找一份來看，再按一下回到原本的變更

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 的三頁外觀與行為不變。沒有新增引擎命令、動詞、文件種類或技能步驟；重生手冊用的是既有的技能。只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-document-pages`: Speclink Herd 的規格、手冊與已封存三頁、上方的四頁導覽、重生過期的手冊，以及在右欄查規格和手冊。`desktop-app` 與 `desktop-manual-page` 寫的是 Desktop 的頁面，沒有 agent；`herd-side-detail` 的右欄只管 agent 正在做的那一件；都沒有涵蓋。

### Modified Capabilities

(none)

## Impact

- Affected specs: 新增 `herd-document-pages`
- Affected code:
  - New:
    - apps/herd/core/src/library.rs
    - apps/herd/core/src/library/tests.rs
    - apps/herd/src/library.ts
    - apps/herd/src/components/ProjectTabs.tsx
    - apps/herd/src/components/LookupPanel.tsx
    - apps/herd/src/views/SpecsPage.tsx
    - apps/herd/src/views/ManualView.tsx
    - apps/herd/src/views/ArchivedPage.tsx
    - apps/herd/src/__tests__/documentPages.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/detail.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/components/ProjectHeader.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/views/ChangePage.tsx
    - apps/herd/src/work.ts
    - apps/herd/src/i18n/messages.ts
    - packages/ui/src/components/ManualPage.tsx
    - packages/ui/src/components/SpecDetailPage.tsx
    - packages/ui/src/__tests__/specDetailPage.test.tsx
    - packages/ui/src/__tests__/manualPage.test.tsx
  - Removed: (none)
