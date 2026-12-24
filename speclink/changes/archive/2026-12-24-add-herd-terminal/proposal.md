## Why

第一刀（`add-herd-app-shell`）的主區只能看文字，要回答 agent 或打字還是得切到 Herdr。這個變更把主區換成真正的終端機，讓討論這種來回最多的階段可以整段在 Speclink Herd 裡進行。

目標使用者是同時顧好幾個 agent 的開發者。最常用到的是討論階段（`/speclink-discuss`）：要一直讀和回答；提案與實作階段大多只是偶爾點進去看。

## What Changes

- 點左欄的 agent 或終端機，主區就是它的終端機，可以直接打字，和在 Herdr 裡用同一個
- 中文輸入、快捷鍵、捲動、選取複製、貼上文字與圖片、⌘ 點連結都能用，agent 畫的縮圖也看得到
- 終端機卡上方一列：agent 圖示、編號、正在做的事、在做哪個變更或討論、中斷、在 Finder 打開它的資料夾
- 最近看過的 8 個終端機保持連線，切回去時畫面還在
- 看過做完的 agent 時記下來，左欄的綠色變灰色，flockbell 也讀得到
- 移除第一刀的唯讀文字畫面

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。沒有新增引擎命令、動詞、文件種類或技能步驟，沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

- `herd-terminal`: Speclink Herd 主區的終端機：輸入、顯示、貼上、連結、大小、接回與終端機卡上方的動作。同系列的 `herd-core-connection` 只管讀取清單與事件，`herd-app` 只管視窗與左欄，都沒有涵蓋終端機的輸入輸出；既有的正典規格裡沒有任何終端機畫面的能力。

### Modified Capabilities

- `herd-app`: 需求「主區顯示選到的 agent 畫面」原本是唯讀的最後 40 行，改成那個終端機；說明已結束、還沒選任何一列與不捲動的情境不變

## Impact

- Affected specs: 新增 `herd-terminal`；修改 `herd-app` 的一條需求；沿用 `herd-core-connection`，不改其中的需求
- Affected code:
  - New:
    - apps/herd/core/src/stream.rs
    - apps/herd/core/src/stream/tests.rs
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/TerminalView.tsx
    - apps/herd/src/terminal/session.ts
    - apps/herd/src/terminal/stream.ts
    - apps/herd/src/terminal/keys.ts
    - apps/herd/src/terminal/ime.ts
    - apps/herd/src/terminal/wheel.ts
    - apps/herd/src/terminal/palette.ts
    - apps/herd/src/terminal/paste.ts
    - apps/herd/src/terminal/pictures.ts
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/terminalKeys.test.ts
    - apps/herd/src/__tests__/terminalIme.test.ts
    - apps/herd/src/__tests__/terminalPictures.test.ts
    - apps/herd/src/__tests__/terminalView.test.tsx
    - apps/herd/src/__tests__/openTerminal.ts
    - apps/herd/src/__tests__/fakeTerminals.ts
    - apps/herd/src/__tests__/onMac.ts
  - Modified:
    - apps/herd/package.json
    - package-lock.json
    - Cargo.lock
    - apps/herd/vitest.setup.ts
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/fake_core.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/main.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/components/ConnectionNotice.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/guide.test.tsx
    - apps/herd/src/i18n/messages.ts
    - docs/development.md
    - docs/development.zh-TW.md
  - Removed:
    - apps/herd/src/components/LastLines.tsx
    - apps/herd/src/__tests__/lastLines.test.tsx
- Affected crates and apps: `speclink-herd-core`、`speclink-herd`、前端 workspace `@speclink/herd`。新增前端相依 `@xterm/xterm`、`@xterm/addon-fit`、`@xterm/addon-webgl`、`@xterm/addon-web-links`（MIT）與 `@fontsource/jetbrains-mono`（OFL-1.1）；`speclink-herd-core` 新增相依 `base64`（MIT 或 Apache-2.0）
