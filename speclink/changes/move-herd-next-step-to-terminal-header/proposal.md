## Summary

Speclink Herd 把 agent 的下一步搬到終端機卡上方，和「中斷」用同一格：工作中是「中斷」，停下來就換成下一步。右欄拿掉最下面那一列，任務頁拿掉重複的數字，整欄留給內容。

## Motivation

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個 agent 的開發者；情境是 agent 做完一段停下來，使用者要接著按下一步的時候（`speclink-apply` 之後接合併、品質關卡與封存）。

右欄最下面固定占一列，至少 62px 高，裡面大多只有一顆按鈕：誰在做、做什麼、狀態，終端機卡上方都已經寫了。右欄收起來時這顆按鈕也跟著不見，要打開才按得到。`declutter-herd-agent-header` 之後「中斷」只在工作中出現，停下來時它的位置是空的，剛好給下一步。

任務頁也有重複的東西。標題旁邊寫了 4/15，下面還有四個數字格寫總數與完成幾個，占掉約 80px；「t17p 正在做」的標籤和任務文字搶同一行，右欄窄的時候任務的標題只剩幾個字寬。

## Proposed Solution

- 終端機卡上方「中斷」的那一格：工作中是「中斷」，停下來是卡片上的那一顆下一步，兩顆不會同時出現
- 變更只剩手動任務、沒有別的下一步時，這一格是「手動驗收」，按下切到專案的手動驗收
- 不能按時停用，原因寫在滑鼠提示與報讀的說明；沒有下一步、一般終端機與看不到變更時，這一格是空的
- 剛換上來的按鈕 1 秒內不接受按下，連按「中斷」不會變成送出下一步
- 「做完接什麼」改寫在「實作 · 工作中」的滑鼠提示，怎麼決定不變
- 右欄是 agent 標記的那一項時，最下面沒有那一列；從看板清單打開別的項目時保留，寫出誰在做與下一步
- 右欄的任務頁：「t17p 正在做」移到任務文字下面一行；四個數字格改成標題旁的一句「3 組，手動 1 項」

## Non-Goals

- 不改下一步是哪一步、會送給誰，也不改卡片、整頁詳情與看板清單上的按鈕
- 不把「⋯」裡的其他技能搬到終端機卡上方
- 品質頁的數字格、放大後的整頁詳情與 Speclink Desktop 不變
- 不做「做完自動接下一步」

## Alternatives Considered

- 右欄最下面只留一顆按鈕：一顆按鈕占一整列，看起來單調
- 不能按的原因寫在按鈕旁邊：終端機卡窄的時候會擠成兩行
- 下一步和「中斷」各占一格：右邊的按鈕會移動，而且同一時間只有一顆有用

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `herd-terminal`: 終端機卡上方有下一步，和「中斷」同一格；正在做的事的滑鼠提示寫出做完接什麼
- `herd-side-detail`: 拿掉最下面那一列，任務頁的數字與「正在做」換位置
- `herd-start-work`: 會送給誰，在終端機卡上方寫在滑鼠提示裡
- `herd-app`: 一個情境裡按「開工」的地方從右欄改成終端機卡上方

## Impact

- Affected specs: herd-terminal、herd-side-detail、herd-start-work、herd-app
- 既有規格掃描：「做完接什麼」的規則原本在 `herd-side-detail` 的「最下面寫出做完接什麼」，整條移到 `herd-terminal`，判斷的表照原樣。`herd-core-updates` 的新版卡片不蓋住右欄最下面的按鈕，從看板清單打開的那一項仍然有那一列，條文不變。`herd-manual-checks` 與 `herd-detail-pages` 的條文不變
- 影響 apps/herd 的前端與 `packages/ui` 的變更詳情（只有一欄的排法）。不動核心、引擎、CLI、Server、技能與設定欄位；Speclink Desktop 用的整頁排法不變
- 相容性：沒有 CLI 指令、`--json` 輸出或標籤改變
- 需求來自討論 `herd-ui-and-hc-features`。依賴 `declutter-herd-agent-header`（「中斷」只在工作中出現、終端機卡上方的順序）與 `align-herd-board-with-agents`（兩者都改「從看板清單打開一項」，並由它把哪些 agent 算在做分清楚）
- Affected code:
  - New:
    - apps/herd/src/agentStep.ts
    - apps/herd/src/components/HeaderStep.tsx
    - apps/herd/src/__tests__/headerStep.test.tsx
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/sideBoard.test.tsx
    - apps/herd/src/__tests__/sendSelection.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - packages/ui/src/components/ChangeDetailPage.tsx
    - packages/ui/src/components/changeDocSummary.tsx
    - packages/ui/src/components/TaskList.tsx
    - packages/ui/src/i18n.tsx
    - packages/ui/src/__tests__/detailColumn.test.tsx
    - packages/ui/src/__tests__/taskList.test.tsx
  - Removed: （無）
