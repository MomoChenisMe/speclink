## Why

設計頁把「截圖直接拖進終端機」「資料夾拖進左欄就加入專案」「移出清單後可以放回來」都排在第一步，但討論 `speclink-herd-app` 的結論只寫了貼上圖片與選資料夾，做出來的 app 拖什麼進去都沒有反應。2026-12-24 對照設計頁時才發現漏掉。

使用者常附截圖給 agent。macOS 截圖後的縮圖本來就可以直接拖，現在要先複製再貼上；加入專案也要先打開對話框再找一次資料夾。

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者。它不對應單一 workflow 階段：附截圖在討論、實作與驗收時都會用到。

這個變更不在討論結論規劃的五刀裡，由對照設計頁時發現的缺漏組成。

## What Changes

- 把圖片拖進終端機卡：存到那個終端機旁邊，再把路徑貼進去，和貼上圖片相同
- 把一個或多個資料夾拖進左欄：加入專案清單，和在「加入專案」選資料夾相同
- 拖曳經過時，可以放開的區域會標示出來；放錯東西時說明原因
- 移出清單後跳出「放回來」，按下去專案回到原本的位置；連續移出好幾個時一次全部放回

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 只新增需求：把資料夾拖進左欄、移出清單後可以放回來。「加入專案」對話框的兩種方式不變
- `herd-terminal`: 只新增需求：把圖片拖進終端機。`herd-terminal` 已是正式規格，這裡只新增一條需求

## Impact

- Affected specs: `herd-app` 新增兩條需求、`herd-terminal` 新增一條需求
- Affected code:
  - New:
    - apps/herd/src/dropZone.ts
    - apps/herd/src/removeProject.ts
    - apps/herd/src/__tests__/dragAndDrop.test.tsx
  - Modified:
    - Cargo.lock
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/projectSettings.ts
    - apps/herd/src/views/ProjectSettingsPage.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/ProjectMenu.tsx
    - apps/herd/src/components/AddProjectDialog.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/TerminalView.tsx
    - apps/herd/src/terminal/session.ts
    - apps/herd/src/terminal/paste.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/addProject.test.tsx
    - apps/herd/src/__tests__/openApp.tsx
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、`speclink-herd`、前端 workspace `@speclink/herd`。不引入新的第三方套件：`speclink-herd-core` 在 macOS 直接用 `Cargo.lock` 裡已有的 `objc2` 與 `objc2-foundation`
- 相依：`restyle-herd-left-column` 也改左欄與終端機卡，`fix-herd-terminal-garbled-text` 也改 `apps/herd/src/terminal/session.ts`；`add-herd-agent-start` 會把「移出清單」搬進新的專案選單，「放回來」要接在那裡。排在三者之後
