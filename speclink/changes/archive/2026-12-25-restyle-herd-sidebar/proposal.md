## Why

使用者把 Speclink Herd 的左欄和設計稿並排，指出五個落差：沒有搭配顏色（agent 的標誌一律是文字的灰色）、專案只有名稱那幾個字可以點、看不出哪個終端機是哪個 agent 開的、專案不夠清楚，以及該有的顏色與圖示都沒有補上。同時顧好幾個 agent 時，左欄是唯一一直看得到的地方，這五件事都讓人多找一下才認得出來。

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者，從討論到封存的每個階段都看左欄。

來源是討論 `herd-match-design` 的 cut 2（使用者 14 點要求的第 1、2、3、5、12 點）。

## What Changes

- agent 的標誌改成彩色：Claude 橘色、Codex 藍紫漸層、Antigravity 彩色、Pi 用文字的深色，深色外觀下也看得見。左欄、終端機卡、看板與選單一起換
- 專案整列都可以點，滑過有底色，名稱是粗體；字母方塊白底有框，目前的專案方塊填滿主色，正在看這個專案的頁面時整列是淡主色底
- 左欄寬 268。搜尋改成標題列右邊的放大鏡；「加入專案」用資料夾加號的圖示；「設定」右邊寫 ⌘,；這兩項上方有分隔線
- 每一列的編號是灰底小標籤，右邊只留狀態圓點。在等使用者或出錯時，第二行整行換成那個狀態的顏色並寫出在等什麼；其他狀態的文字放在滑鼠提示與無障礙名稱裡
- 一個終端機開的其他終端機，緊接在它底下並縮排，可以好幾層
- 專案選單有標題，右邊寫快捷鍵與說明；最下面是「＋ 預設開」、模型與思考程度

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Speclink Desktop 與 server 後台的畫面不變：`@speclink/ui` 的導覽項、按鈕、選單的快捷鍵、小籤與狀態文字多幾個可省略的選項，只有 Speclink Herd 給，沒有給時樣式類別和現在相同。選單裡只能替預設的 agent 選模型，其他 agent 的模型改到設定的「Agent」選；已經存的選擇不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 「每一列顯示編號、狀態與正在做的事」改成平常只有圓點；「列的順序不隨狀態改變」加上階層，並寫明哪些地方仍依開啟的先後；「正在做的事優先取 Speclink 的標籤」的情境不再寫狀態文字；新增專案整列可點、彩色標誌、階層縮排三條
- `herd-agent-lifecycle`: 「關閉 agent 前先確認它不忙」配合第二行的新寫法；新增專案選單的說明文字
- `herd-agent-models`: 「選模型與思考程度」在「＋」的選單改成只列預設的那一種
- `herd-terminal`: 「終端機卡上方和左欄寫同一個名稱」與「看過做完的 agent 時記下來」配合左欄不再寫狀態文字
- `herd-project-page`: 「專案頁列出每個 agent」寫明這裡仍然有狀態文字
- `herd-search`: 「打開搜尋」的入口改成標題列的放大鏡

## Impact

- Affected specs: `herd-app`、`herd-agent-lifecycle`、`herd-agent-models`、`herd-terminal`、`herd-project-page`、`herd-search`
- Affected code:
  - New:
    - apps/herd/src/icons/claude.svg
    - apps/herd/src/icons/codex.svg
    - apps/herd/src/icons/antigravity.svg
    - apps/herd/src/__tests__/agentIcons.test.tsx
  - Modified:
    - apps/herd/core/src/agents.rs
    - apps/herd/core/src/agents/tests.rs
    - apps/herd/core/src/alerts/tests.rs
    - apps/herd/core/src/guide/files.rs
    - apps/herd/core/src/guide/files/tests.rs
    - apps/herd/core/src/launch/tests.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/src-tauri/src/alerts/tests.rs
    - apps/herd/src-tauri/tauri.conf.json
    - apps/herd/src/App.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/closeAgent.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/dragAndDrop.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/models.test.tsx
    - apps/herd/src/__tests__/newAgent.test.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - apps/herd/src/__tests__/waiting.test.tsx
    - apps/herd/src/agentIcons.tsx
    - apps/herd/src/agents.ts
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/CheckItem.tsx
    - apps/herd/src/components/CloseButton.tsx
    - apps/herd/src/components/ModelPicker.tsx
    - apps/herd/src/components/NewAgentButton.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/ProjectMenu.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/launcher.ts
    - apps/herd/src/models.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/views/settings/AgentPage.tsx
    - apps/herd/src/work.ts
    - packages/ui/src/__tests__/emptyState.test.tsx
    - packages/ui/src/__tests__/menus.test.tsx
    - packages/ui/src/__tests__/navItem.test.tsx
    - packages/ui/src/__tests__/projectTile.test.tsx
    - packages/ui/src/__tests__/statusPill.test.tsx
    - packages/ui/src/__tests__/ui.test.tsx
    - packages/ui/src/components/NavItem.tsx
    - packages/ui/src/components/ProjectTile.tsx
    - packages/ui/src/components/SectionHeader.tsx
    - packages/ui/src/components/ui/badge.tsx
    - packages/ui/src/components/ui/button.tsx
    - packages/ui/src/components/ui/kbd.tsx
    - packages/ui/src/components/ui/status-pill.tsx
    - packages/ui/src/index.ts
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、`apps/herd/src-tauri`（視窗按鈕的位置與測試）、前端 workspace `@speclink/herd` 與 `@speclink/ui`。`@speclink/desktop` 與 `@speclink/server-web` 用到改過的共用元件，畫面不變。不新增相依
- 相依：沒有前置。同一場討論的 `restyle-herd-project-view`、`align-herd-agent-view`、`restyle-herd-skill-picker`、`restyle-herd-settings-and-dialogs` 用到這裡的彩色標誌，排在它之後
