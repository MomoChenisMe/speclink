## Summary

Speclink Herd 左欄的名稱獨占一行：agent 的編號與狀態圓點移到第二行的右邊，收起底下終端機的小箭頭移到圖示的正下方，左欄的寬度不變。

## Motivation

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個 agent 的開發者；情境是好幾個 agent 同時在實作、審查或討論（`speclink-apply`、`speclink-quality`、`speclink-discuss`），要從左欄認出哪一個是哪一個的時候。

變更與討論的名稱大多有三到五個英文單字，左欄的第一行卻要同時放名稱、編號、小箭頭與圓點。底下開了其他終端機的 agent 只剩下大約 120px 給名稱，放得下 15 個字，`align-herd-board-agents` 會變成 `align-herd-boa…`；縮排一兩層之後更短。同一個系列的變更開頭都很像，截短之後就分不出來。第二行的右半邊則常常是空的，圖示的正下方也一直空著。

## Proposed Solution

- agent 的第一行只有圖示與名稱。編號與狀態圓點移到第二行的最右邊
- 底下開了其他終端機的 agent，小箭頭在圖示的正下方；連到下層的直線從小箭頭的下方開始
- 滑鼠移上去出現的關閉按鈕與「關閉？」跟著圓點移到第二行
- 一般終端機仍然只有一行，編號與圓點的位置不變；底下有東西時，小箭頭留在編號與圓點之間
- 螢幕閱讀器念的順序不變：名稱、編號、正在做的事、狀態

## Non-Goals

- 左欄不加寬，也不能拖曳調寬。最外層的列放得下 27 個字，更長的名稱照舊截短，全文在滑鼠提示
- 不改名稱怎麼取、第二行寫什麼，以及收起與展開的規則
- 「收起 5 個 · 1 個在等你」那一行不變
- 終端機卡、看板的卡片與專案頁的排法不變

## Alternatives Considered

- 拖曳加寬左欄：主區是終端機，寬度更有用；使用者也不要加寬
- 小箭頭留在名稱那一行：名稱又會少掉 24px
- 小箭頭放在圖示的左邊：縮排的列那裡是連接線

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `herd-app`: agent 的編號、圓點與小箭頭換位置，連接線從小箭頭下方開始
- `herd-agent-lifecycle`: 左欄的關閉按鈕跟著圓點移到第二行

## Impact

- Affected specs: herd-app、herd-agent-lifecycle
- 既有規格掃描：`herd-app` 的「每一列顯示編號、狀態與正在做的事」「收起一列底下的終端機」「連接線畫出是誰開的」寫了這幾個東西的位置；`herd-agent-lifecycle` 的「關閉 agent 前先確認它不忙」寫關閉按鈕出現在圓點的位置，而且第二行保持可見。`herd-app` 的「收起來時寫出有幾個與誰要處理」與 `herd-project-page` 的專案頁不受影響
- 影響 apps/herd 的前端。不動核心、Speclink Desktop、`packages/ui`、引擎、CLI、Server 與技能
- 相容性：沒有 CLI 指令、`--json` 輸出、標籤或設定改變，只有排法不同
- 需求來自討論 `herd-ui-and-hc-features`。依賴變更 `declutter-herd-agent-header` 是照討論排的先後，兩者沒有改同一條規格
- Affected code:
  - New: （無）
  - Modified:
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/TreeLines.tsx
    - apps/herd/src/components/CloseButton.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/closeAgent.test.tsx
  - Removed: （無）
