## Why

使用者在 Speclink Herd 同時顧好幾個 agent 時，一個 agent 常常再開四、五個終端機跑伺服器與測試。`restyle-herd-sidebar` 讓這些終端機縮排在開它的 agent 底下，但使用者看了實際畫面後仍有三個問題：

- 一層只往右縮 14px，一眼看不出哪幾列屬於哪個 agent
- 每個終端機占兩行，第二行多半只是程式名稱，例如「node」，左欄很快就滿
- 不能收起來，要找的 agent 被擠到捲動範圍外

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者，主要在實作與驗證階段：這時 agent 開的終端機最多。

需求來自使用者對照另一個終端機 app 的左欄之後的要求：連接線、可以收合、底下的終端機只占一行。以前的討論沒有否決過這三項；`restyle-herd-sidebar` 把收合列在「不做」，理由是當時沒有人要求。

## What Changes

- 縮排的列用連接線連到開它的那一列，好幾層時每一層都有線；一層縮排從 14px 改成 18px，線才畫得下
- 一般終端機只占一行：圖示、名稱與編號，名稱用一般粗細。目前執行的程式改寫在滑鼠提示與無障礙名稱裡。agent 維持兩行
- 底下有其他終端機的列，編號與狀態圓點之間多一個小箭頭，按下收起或展開，預設展開
- 收起來時，底下換成一行「收起 5 個」；裡面有在等使用者或出錯的，同一行寫出有幾個並上色。按這一行也能展開
- 主區換成收起來的終端機時自動展開，例如按 ⌘J、從搜尋或看板進入

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能，也不改 Speclink Desktop。`@speclink/ui` 只有 `NavItem` 的 `entry` 變體改成可以沒有第二行，那時高 28px；目前只有 Speclink Herd 用這個變體。收起的狀態只在這次打開期間有效，不寫進任何檔案。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 一般終端機只占一行；縮排的列有連接線；底下有終端機的列可以收起。掃描過的相關規格還有 `herd-agent-lifecycle`（關閉 agent）、`herd-search`（搜尋）與 `herd-terminal`（終端機卡），它們的承諾不變

## Impact

- Affected specs: `herd-app`
- Affected code:
  - New:
    - apps/herd/src/terminalTree.ts
    - apps/herd/src/components/TreeLines.tsx
    - apps/herd/src/__tests__/terminalTree.test.ts
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/CloseButton.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/closeAgent.test.tsx
    - apps/herd/src/__tests__/waiting.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - packages/ui/src/components/NavItem.tsx
    - packages/ui/src/__tests__/navItem.test.tsx
  - Removed: (none)
- Affected crates and apps: 前端 workspace `@speclink/herd` 與 `@speclink/ui`。`speclink-herd-core` 已經送出每一列在第幾層，不用改。不新增相依
- 相依：`restyle-herd-sidebar` 先做，這裡改的是它做好的列與縮排
