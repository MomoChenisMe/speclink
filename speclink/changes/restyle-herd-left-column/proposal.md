## Why

Speclink Herd 左欄的每一列現在把 hc 編號放在最前面，變更名稱排在第二行的後半，而且常被截短。使用者同時顧好幾個 agent 時，要先記住 `t17p` 是哪一個，才找得到要看的那一列。設計頁本來就是名稱在前，但討論 `speclink-herd-app` 的結論只記了「編號、狀態、正在做的那一步」，沒有記排法，所以第一刀做成了現在的樣子。

對照設計頁時也發現專案標題列少了字母方塊、分支與還沒推送的數量，終端機卡上方的排法也和左欄對不起來。這個變更一次補上這些已經做好、但和設計頁不同的地方。

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者。它不對應單一 workflow 階段：從討論到封存，每個階段都靠左欄認出哪個 agent 在做什麼。

這個變更不在討論結論規劃的五刀裡。使用者在 2026-12-24 同意另外做，並排在 `add-herd-agent-start` 之前，因為那一刀要在同一列加關閉按鈕。

## What Changes

- 左欄的每一列改成兩行：第一行是粗體的名稱，右邊是 hc 編號與狀態圓點；第二行是正在做的那一步與狀態文字
- agent 的名稱先取變更或討論的名稱，再取它回報的標題；一般終端機取開啟時取的 hc 名字，沒取名字才用程式名稱
- 專案標題列前面的資料夾圖示換成字母方塊，右邊寫出目前的分支與還沒推送的提交數，例如 `main ↑2`
- 終端機卡上方改成和左欄相同的名稱在前，加上狀態，編號旁邊有複製按鈕

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。`@speclink/ui` 的導覽項只改兩行的排法，目前只有 Speclink Herd 使用；Desktop 與 server 後台用的一行排法不變。Desktop 的專案方塊改從 `@speclink/ui` 取首字母的算法，外觀不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 列的排法與名稱的來源；專案標題列的字母方塊、分支與還沒推送的數量
- `herd-terminal`: 只新增需求，規範終端機卡上方的名稱、狀態與複製編號。`herd-terminal` 由還沒封存的 `add-herd-terminal` 新增，這裡不改它寫的需求

## Impact

- Affected specs: `herd-app`（修改兩條、新增三條）、`herd-terminal`（只新增兩條）
- Affected code:
  - New:
    - apps/herd/core/src/branches.rs
    - apps/herd/core/src/branches/tests.rs
    - packages/ui/src/components/ProjectTile.tsx
    - packages/ui/src/__tests__/projectTile.test.tsx
  - Modified:
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/src/herdState.ts
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/terminalView.test.tsx
    - apps/herd/src/__tests__/fakeTerminals.ts
    - packages/ui/src/components/NavItem.tsx
    - packages/ui/src/components/ui/status-pill.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/__tests__/navItem.test.tsx
    - packages/ui/src/__tests__/statusPill.test.tsx
    - apps/desktop/src/components/projectTile.ts
    - apps/desktop/src/components/ProjectRail.tsx
    - apps/desktop/src/panel/TrayPanel.tsx
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、前端 workspace `@speclink/herd`、`@speclink/ui`、`@speclink/desktop`（只換匯入的來源）。不新增相依
- 相依：`apps/herd/src/components/TerminalCard.tsx` 由 `add-herd-terminal` 新增，排在它之後
