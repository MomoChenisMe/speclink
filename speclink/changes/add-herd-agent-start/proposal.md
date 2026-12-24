## Why

前面幾刀做完後，使用者能在 Speclink Herd 裡看到 agent、和它對話，但要開新的、關掉做完的，還是得回到 Herdr。沒有 Speclink 的專案也只看得到左欄，點專案沒有任何畫面。

目標使用者是一天開關十幾個 agent 的開發者，影響所有階段的開頭與結尾：開一個 agent 來討論或實作，做完之後關掉。

## What Changes

- 左欄每個專案有一顆「＋」，按一下開預設的 agent 並進入它的終端機；旁邊的小箭頭可以選 Claude Code、Codex、Antigravity、Pi、自己加的，或一般終端機
- 專案只有一個選單：小箭頭打開的選單同時收進現有的「在 Finder 打開」與「移出清單」，原本的「⋯」拿掉
- 快捷鍵：⌘T 開預設的 agent、⌘⇧T 開終端機、⌘W 關閉正在看的那一個
- 設定頁多一個分類「Agent」：預設開哪一個、找到哪些、哪些不要列在選單、自己加一個
- 左欄、專案頁與終端機卡可以關閉 agent：做完或閒置的按一次，在忙或在等人的要再按一次；專案選單可以一次關閉做完的
- 關掉後可以重新打開，用 agent 自己的接續功能回到對話
- Speclink Herd 開的 agent 帶上標籤，Herdr 與 flockbell 也看得到，從 flockbell 點一下能回到 Speclink Herd 的那個 agent
- 點專案名稱會打開專案頁：每個 agent 一格，寫出最後幾行，可以傳一句話；還沒有 Speclink 的專案多一頁說明，可以在這裡啟用

2026-12-24 對照設計頁後補上四項：只留一個專案選單、三個快捷鍵、專案頁的格子也有關閉按鈕、可以把某種 agent 從選單拿掉。「關閉做完的 agent」維持先列出再確認，而且只關回報做完的；設計頁是直接關閉並包含閒著的，使用者確認維持這裡的做法。

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。啟用 Speclink 時呼叫引擎既有的初始化，寫入的檔案和 `speclink init` 相同。沒有新增引擎命令、動詞、文件種類或技能步驟；啟用只提供本機專案，團隊的伺服器留給第四步。

## Capabilities

### New Capabilities

- `herd-agent-lifecycle`: 在 Speclink Herd 裡開啟、關閉與重新打開 agent 和終端機的規則，以及開的時候帶上哪些標籤。`herd-core-connection` 只管讀取清單，`herd-terminal` 只管已經開著的終端機，都沒有涵蓋；既有的正典規格沒有任何開關 agent 的能力。
- `herd-project-page`: 點專案名稱後的專案頁：agent 的格子、傳一句話，以及替還沒有 Speclink 的專案啟用。Desktop 的啟用流程寫在它自己的規格裡，描述的是 Desktop 的對話框與分頁，沒有涵蓋。

### Modified Capabilities

- `herd-app`: 只新增一條需求，每個專案只有一個選單。原有的兩條需求已經說明選單裡的「在 Finder 打開」與「移出清單」，不改

## Impact

- Affected specs: 新增 `herd-agent-lifecycle`、`herd-project-page`；`herd-app` 新增一條需求
- Affected code:
  - New:
    - apps/herd/core/src/launch.rs
    - apps/herd/core/src/close.rs
    - apps/herd/core/src/enable.rs
    - apps/herd/src/components/NewAgentButton.tsx
    - apps/herd/src/components/CloseButton.tsx
    - apps/herd/src/components/AgentCard.tsx
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/views/EnableSpeclink.tsx
    - apps/herd/src/views/settings/AgentPage.tsx
    - apps/herd/src/__tests__/newAgent.test.tsx
    - apps/herd/src/__tests__/closeAgent.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/shortcuts.test.tsx
  - Modified:
    - apps/herd/core/Cargo.toml
    - apps/herd/src-tauri/Cargo.toml
    - Cargo.lock
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src-tauri/tauri.conf.json
    - apps/herd/src-tauri/capabilities/default.json
    - apps/herd/package.json
    - package-lock.json
    - apps/herd/src/App.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/settingsCatalog.ts
    - apps/herd/src/i18n/messages.ts
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`（新增對 `speclink-core` 的相依，只呼叫既有函式）、`speclink-herd`（新增 `tauri-plugin-deep-link` 與 `tauri-plugin-single-instance`，Desktop 已在使用）、前端 workspace `@speclink/herd`
- 相依：`restyle-herd-left-column` 先把左欄的列改成名稱在前、狀態圓點在右，並提供 `name` 與 `step`；這裡的關閉按鈕疊在那顆圓點的位置，專案頁的格子也沿用同一份名稱，所以排在它之後
