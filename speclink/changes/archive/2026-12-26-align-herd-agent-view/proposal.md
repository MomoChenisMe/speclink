## Why

點進一個 agent 之後，使用者找不到回看板的地方（只能去點左欄的專案），右欄是另一張卡，標題列、文件清單與底部都沒有貼齊視窗，而且寬度固定，不能拖。一邊看終端機一邊對照任務或品質發現時，想讓哪一邊寬是看當下在做什麼，現在沒有辦法調整。

目標使用者是用 Speclink Herd 看著 agent 工作的開發者，對應實作、品質關卡與討論三個階段。

來源是討論 `herd-match-design` 的 cut 4（使用者 14 點要求的第 10、11 點，與「中間的 agent 設計可以採用目前的就好」）。

## What Changes

- 終端機卡標題列的最左邊多一顆返回，寫出會回到哪裡：看板、路線圖或手動驗收；沒有看板的專案寫「Agent」。整頁詳情、專案設定與「查規格和手冊」的返回換成同一種樣子。標題列的其他部分與下方的快捷鍵提示維持現在的樣子
- 右欄改成從視窗頂到底的面板，左邊只有一條分隔線，標題列、文件清單與底部都貼齊
- 分隔線可以左右拖，也能用鍵盤調整，連按兩下回到預設。寬度記住，重開後仍在，變更與討論共用一個
- 沒有拖過時：變更占 36%、最寬 440，討論占 35%、最寬 400，終端機保留 80 欄。拖的時候終端機最窄 60 欄，右欄最窄 380
- 視窗放不下終端機 80 欄加右欄 380 時，照舊收起右欄
- 右欄的「品質」：每一輪一張卡，較早的收成一行，檔案路徑排在說明後面

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。寬度存在 app 自己的瀏覽器儲存區，不進專案也不進 Speclink Herd 的設定檔。`@speclink/ui` 的發現列、狀態清單與「⋯」選單各多一個可省略的欄位；品質合成頁只有 Speclink Herd 的右欄在用，Speclink Desktop 的審查與驗證頁不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-side-detail`: 「視窗太窄時收起右欄」「討論的右欄」換成新的寬度；「品質關卡合成一頁」照新的排法；新增「拖分隔線調整右欄的寬度」
- `herd-terminal`: 新增「從終端機卡回到專案」；「終端機卡上方和左欄寫同一個名稱」寫明前面有返回的按鈕；「終端機大小跟著正在操作的視窗」寫明拖動分隔線時放開才填滿
- `herd-project-page`: 「沒有 Speclink 的專案可以先只開 agent」寫明從終端機卡返回時停在哪一頁

## Impact

- Affected specs: `herd-side-detail`、`herd-terminal`、`herd-project-page`
- Affected code:
  - New:
    - apps/herd/src/landing.ts
    - apps/herd/src/onScreen.ts
    - apps/herd/src/sideWidth.ts
    - apps/herd/src/components/SideResizer.tsx
    - apps/herd/src/__tests__/sideWidth.test.tsx
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/components/BackButton.tsx
    - apps/herd/src/components/LastLines.tsx
    - apps/herd/src/components/LookupPanel.tsx
    - apps/herd/src/components/Say.tsx
    - apps/herd/src/components/SendSelection.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/SideFrame.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/components/WorkMenu.tsx
    - apps/herd/src/components/WriteManual.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/projectSettings.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/speclink.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/openBeside.tsx
    - apps/herd/src/__tests__/openTerminal.ts
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - packages/ui/src/components/ChangeDetailPage.tsx
    - packages/ui/src/components/DetailMenu.tsx
    - packages/ui/src/components/DetailShell.tsx
    - packages/ui/src/components/FindingRow.tsx
    - packages/ui/src/components/QualityDoc.tsx
    - packages/ui/src/components/TicketView.tsx
    - packages/ui/src/i18n.tsx
    - packages/ui/src/__tests__/detailStatusLayout.test.tsx
    - packages/ui/src/__tests__/qualityDoc.test.tsx
    - packages/ui/src/__tests__/ticketView.test.tsx
  - Removed: (none)
- Affected crates and apps: 前端 workspace `@speclink/herd` 與 `@speclink/ui`。`@speclink/desktop` 用到的 `FindingRow`、`DetailStatus` 與 `DetailMenu` 有改，外觀不變。不新增相依
- 相依：`restyle-herd-sidebar` 先做，終端機卡的標誌與編號標籤用它的樣子
