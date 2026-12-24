## Why

看板說得出每個變更在哪個階段，說不出接下來哪幾個能一起做、誰在等誰。Speclink Desktop 的路線圖畫得出順序，但看不到誰在做，也不能從那裡開工。

目標使用者是一次排了好幾個變更的開發者，影響規劃與實作兩個階段：看著順序開工，看著同一張圖知道進度。

## What Changes

- 「變更」頁的上方多一個切換：看板、路線圖。路線圖的表、圓點、線與圖例照 Desktop
- 有 agent 在做的那一列寫出編號與正在做的那一步，點了進入它的終端機
- 沒有 agent 的列放和看板同一顆開工或下一步；右上角是同一顆「全部開工」
- 「尚未轉出」的刀放「寫提案」，只寫那一刀；同一份討論一次寫一個
- 提案寫好後，那一列自己移到所屬的波次

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 的路線圖外觀不變，仍然沒有寫入操作。沒有新增引擎命令、動詞、文件種類或技能步驟；和看板一樣只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-roadmap`: Speclink Herd 的路線圖：和看板切換、每一列寫出誰在做、從列上開工與寫提案。`desktop-roadmap` 寫的是 Desktop 的路線圖，而且明訂沒有寫入操作；`herd-board` 只管看板；都沒有涵蓋。

### Modified Capabilities

(none)

## Impact

- Affected specs: 新增 `herd-roadmap`
- Affected code:
  - New:
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/components/WriteCut.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
  - Modified:
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - packages/ui/src/components/RoadmapView.tsx
    - packages/ui/src/__tests__/roadmapView.test.tsx
    - apps/herd/src/App.tsx
    - apps/herd/src/board.ts
    - apps/herd/src/work.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/i18n/messages.ts
  - Removed: (none)
