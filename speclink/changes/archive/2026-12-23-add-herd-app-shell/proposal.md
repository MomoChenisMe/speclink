## Why

同時開好幾個 agent 的開發者，要在 Herdr 的視窗裡找 agent、在 Speclink Desktop 裡看規格，兩邊來回切。討論 `speclink-herd-app` 決定做一個新的桌面 app「Speclink Herd」，把專案、執行中的 agent、終端機與 Speclink 放進同一個視窗；這個變更是第一刀，先做出視窗、和 herdr-core（指令 `hc`）的連線，以及看得到每個專案有哪些 agent 在做什麼的左欄。

目標使用者是透過 AI agent 開發、同時顧好幾個 agent 的開發者。它不對應單一 workflow 階段：從討論、提案、實作到封存，每個階段都用左欄看 agent 做到哪裡。

## What Changes

- 新增桌面 app「Speclink Herd」（`apps/herd`），和 Speclink Desktop 並存、可以同時開著
- app 直接連 herdr-core 的 socket 取得終端機清單與事件；斷線後自己接回；使用者停掉的 hc 不會被 app 自動啟動
- 沒安裝 hc、hc 沒在執行、版本不合、平台還不支援時，各有說明原因與下一步的畫面
- 左欄依專案分組，列出 agent 與終端機的編號、狀態與正在做的事；worktree 裡的 agent 歸到主專案
- 加入專案：選資料夾，或勾選 app 從執行中的 agent 找到的專案；移出清單不刪檔案、不結束 agent
- 主區顯示選到的 agent 目前畫面的最後幾行（唯讀，不會捲動那個終端機），下一刀換成終端機
- 本機建置安裝的入口；這個 app 暫時不進發版管線
- 完整測試指令與 CI 多一個測試面 `apps/herd`；詞彙守門多掃一個訊息檔

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。貢獻者執行 `cargo test --workspace` 之前要多建一次 `apps/herd` 的前端，和現在 `apps/desktop` 的前置相同。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

- `herd-app`: Speclink Herd 的視窗、專案清單、左欄與主區，以及本機建置安裝。現有的 `desktop-app` 規範的是 Speclink Desktop 的看板、文件頁與專案欄，沒有 agent 與終端機；兩個 app 並存，行為不同，不能寫在同一份規格。
- `herd-core-connection`: Speclink Herd 和 herdr-core 的連線、接回與連不上時的說明。最接近的 `terminal-activity-report` 是 `speclink` 指令單向回報正在做的變更，`workspace-session` 是 Desktop 連 Speclink server，都沒有涵蓋讀取終端機清單與事件。

### Modified Capabilities

- `ui-copy-vocabulary`: 使用者可見文案面加入 `apps/herd` 的訊息檔
- `delivery-baseline`: root 完整驗證指令、CI 完整測試與 React `act` 警告的要求加入 `apps/herd` 測試面

## Impact

- Affected specs: 新增 `herd-app`、`herd-core-connection`；修改 `ui-copy-vocabulary`、`delivery-baseline`
- Affected code:
  - New:
    - apps/herd/package.json
    - apps/herd/index.html
    - apps/herd/vite.config.ts
    - apps/herd/vitest.config.ts
    - apps/herd/vitest.setup.ts
    - apps/herd/tsconfig.json
    - apps/herd/src/main.tsx
    - apps/herd/src/index.css
    - apps/herd/src/vite-env.d.ts
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/agentIcons.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/AddProjectDialog.tsx
    - apps/herd/src/components/ConnectionNotice.tsx
    - apps/herd/src/components/LastLines.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/addProject.test.tsx
    - apps/herd/src/__tests__/connectionNotice.test.tsx
    - apps/herd/src/__tests__/lastLines.test.tsx
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/hc/tests.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/link/fake_core.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/src-tauri/Cargo.toml
    - apps/herd/src-tauri/build.rs
    - apps/herd/src-tauri/tauri.conf.json
    - apps/herd/src-tauri/capabilities/default.json
    - apps/herd/src-tauri/icons/source.svg
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src-tauri/src/main.rs
    - scripts/desktop/herd-install.mjs
    - scripts/desktop/herd-install.test.mjs
    - packages/ui/src/platform.ts
    - packages/ui/src/__tests__/platform.test.ts
  - Modified:
    - Cargo.toml
    - Cargo.lock
    - package.json
    - package-lock.json
    - .dockerignore
    - .gitignore
    - .github/workflows/ci.yml
    - scripts/desktop/desktop-install.mjs
    - scripts/desktop/desktop-install.test.mjs
    - scripts/release/delivery-gate.test.mjs
    - scripts/docs/vocabulary-guard.test.mjs
    - packages/ui/src/__tests__/uiSingleSource.test.ts
    - packages/ui/src/__tests__/cursorRule.test.ts
    - packages/ui/src/components/NavItem.tsx
    - packages/ui/src/__tests__/navItem.test.tsx
    - packages/ui/src/components/SectionHeader.tsx
    - packages/ui/src/__tests__/emptyState.test.tsx
    - packages/ui/src/components/DocParts.tsx
    - packages/ui/src/index.ts
    - apps/desktop/src/platform.ts
    - apps/desktop/src/__tests__/platform.test.ts
    - CONTRIBUTING.md
    - docs/development.md
    - docs/development.zh-TW.md
    - speclink/LANGUAGE.md
  - Removed: 無
- Affected crates and apps: 新增 `speclink-herd-core`、`speclink-herd` 與前端 workspace `@speclink/herd`；`speclink-herd-core` 依賴 `speclink-core`（只用存檔的函式）；`packages/ui` 改守門測試，`NavItem`、`SectionHeader` 與 `CommandChip` 多選填的變體或屬性，既有外觀不變；`apps/desktop` 的平台判斷搬到 `packages/ui`，行為不變
