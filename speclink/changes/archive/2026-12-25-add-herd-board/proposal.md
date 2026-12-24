## Why

Speclink Herd 現在點專案名稱只看得到 agent 的格子，看不到有哪些變更、各做到哪裡，也看不出哪個 agent 在做哪個變更。使用者要同時開著 Speclink Desktop 看板和 Herdr，自己對照。

目標使用者是同時跑好幾個 agent 的開發者，影響實作與品質關卡這兩個階段：在同一個畫面看到變更的進度，以及誰在做。

## What Changes

- 點有 Speclink 的專案名稱時，主區顯示看板：討論、提案中、進行中、已就緒四欄，卡片內容、搜尋、篩選與拖曳排序照 Desktop
- 沒有 Speclink 的專案維持 agent 的格子與「Speclink」頁，打開時不等尋找 `speclink` 指令
- 有 agent 在做的卡片多一列，寫出圖示、編號、狀態與正在做的那一步；可以展開最後幾行、傳一句話、中斷、關閉、換成別的變更
- 被擋住的卡片寫出在等哪些變更，只剩手動任務的卡片寫出有幾個項目可以試
- 看板沒有直接封存的按鈕與拖曳封存區。Desktop 的看板只有一處改變：規格在伺服器上、使用者又不能封存時，不再畫按了沒反應的封存鈕
- 終端機卡上方的變更名稱變成選單，可以換成這個專案別的變更或清掉
- 變更、討論或任務的檔案一改，看板自動更新
- Desktop 與 Speclink Herd 只有圖示的小章都有名稱與角色，螢幕閱讀器念得出來；畫面不變

這會改寫 `herd-project-page` 的需求「專案頁列出每個 agent」：專案頁只留給沒有 Speclink、規格在伺服器上或設定檔讀不懂的專案。那條需求已隨 `add-herd-agent-start` 封存進正式規格，改寫寫在這個變更的 delta 裡（任務 1.1）。

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 的看板、卡片與檔案監看行為不變（上面那個封存鈕除外），只是監看的程式碼換了位置。沒有新增引擎命令、動詞、文件種類或技能步驟；看板只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步），維持 agent 的格子。

## Capabilities

### New Capabilities

- `herd-board`: Speclink Herd 的看板：四欄、卡片上的 agent、展開與傳話、卡片選單，以及自動更新。`desktop-app` 寫的是 Desktop 的看板，沒有 agent；`herd-app` 只管左欄；都沒有涵蓋。

### Modified Capabilities

- `herd-terminal`: 新增一條需求，從終端機卡換掉 agent 標記的變更。原有的需求不改
- `herd-agent-lifecycle`: 「用快捷鍵開啟與關閉」寫明看板所屬的專案也是目前的專案
- `herd-project-page`: 「專案頁列出每個 agent」限定在沒有 Speclink、只有規格資料夾、規格在伺服器上或設定檔讀不懂的專案；規格在本機的專案改顯示看板

## Impact

- Affected specs: 新增 `herd-board`；`herd-terminal` 新增一條需求；改寫 `herd-project-page` 的「專案頁列出每個 agent」與 `herd-agent-lifecycle` 的「用快捷鍵開啟與關閉」
- Affected code:
  - New:
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/src/board.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/LastLines.tsx
    - apps/herd/src/components/Say.tsx
    - apps/herd/src/components/WorkMenu.tsx
    - apps/herd/src/components/ProjectHeader.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/openBoard.tsx
    - apps/herd/src/__tests__/workMenu.test.tsx
    - apps/desktop/core/src/watch.rs
    - packages/ui/src/components/CardFooterSlot.tsx
    - packages/ui/src/components/IconStamp.tsx
    - packages/ui/src/__tests__/iconStamp.test.tsx
  - Modified:
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/enable.rs
    - apps/herd/core/src/enable/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/speclink.ts
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/views/EnableSpeclink.tsx
    - apps/herd/src/components/AgentCard.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/tsconfig.json
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/shortcuts.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - packages/ui/src/boardDnd.ts
    - packages/ui/src/index.ts
    - packages/ui/src/components/KanbanBoard.tsx
    - packages/ui/src/components/ChangeCard.tsx
    - packages/ui/src/components/DiscussionColumn.tsx
    - packages/ui/src/components/ImproveStamp.tsx
    - packages/ui/src/components/ArchivedList.tsx
    - packages/ui/src/components/SpecList.tsx
    - packages/ui/src/__tests__/kanban.test.tsx
    - apps/desktop/core/Cargo.toml
    - apps/desktop/core/src/lib.rs
    - apps/desktop/core/src/manual.rs
    - apps/desktop/core/src/query.rs
    - apps/desktop/src-tauri/Cargo.toml
    - apps/desktop/src-tauri/src/lib.rs
    - apps/desktop/src/panel/TrayPanel.tsx
    - apps/desktop/src/__tests__/trayPanel.test.tsx
    - speclink/config.yaml
    - Cargo.lock
  - Removed:
    - apps/desktop/src-tauri/src/watch.rs
