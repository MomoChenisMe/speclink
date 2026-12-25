## Why

使用者把 Speclink Herd 的專案主區和設計稿並排，看板、路線圖與手動驗收都不一樣：主區上方有兩列（專案名稱與路徑一列、四頁的頁籤一列），切換檢視的按鈕在最右邊而且沒有圖示，卡片裡的 agent 是小框中的小框，路線圖多一欄放 agent，手動驗收撐滿整個寬度、按鈕落在下一列。同一件事在設計稿上一眼看得完，現在要多捲一段。

目標使用者是用 Speclink Herd 看進度、開工與驗收的開發者，對應實作、品質關卡與手動驗收三個階段。

來源是討論 `herd-match-design` 的 cut 3（使用者 14 點要求的第 4、7、8、14 點）。

## What Changes

- 主區上方只有一列：左邊是四頁，「已封存」帶數量；右邊是「技能」「專案設定」，有圖示、沒有外框。專案名稱與路徑只留在左欄
- 「變更」標題後面緊接看板、路線圖、手動驗收的切換，三個都有圖示，手動驗收的數字是土黃色；搜尋框在最右邊；三個檢視都拿掉說明文字
- 看板卡片的內容照舊和 Speclink Desktop 一樣。agent 那一段與按鈕改用分隔線接在卡片底部；「全部開工」帶 agent 標誌，和小箭頭是同一顆
- 路線圖不再多一欄：agent 是列右邊的小膠囊，正在做的事接在那一列的第二行；沒有 agent 的列多了「⋯」
- 手動驗收置中，最寬 860：一個變更一張卡，每一項的編號、文字與按鈕在同一列；「規格怎麼寫」寫出有幾個情境；按變更的名稱就打開它，和點看板的卡片相同
- 沒有 Speclink 的專案：頁籤帶圖示，「Agent」帶數量，「Speclink」標「還沒啟用」，右上角是開 agent 的按鈕；啟用頁改成一張卡
- 下一步的按鈕旁邊不再寫「開新的」或「送給 t18k」：開新的會帶 agent 標誌，送給誰寫在滑鼠提示裡。不能按的原因照舊寫出來

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。`@speclink/ui` 的看板、路線圖、分頁與切換多幾個可省略的欄位，Speclink Desktop 與 server 後台沒有給，外觀不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別；規格在團隊伺服器上的專案照舊只有 agent 的格子。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-document-pages`: 「專案主區的四頁」加上「已封存」的數量；新增「主區上方只有一列」
- `herd-project-page`: 「沒有 Speclink 的專案可以先只開 agent」加上頁籤的數量、標示與開 agent 的按鈕
- `herd-roadmap`: 「在看板與路線圖之間切換」「路線圖的列寫出誰在做」「從路線圖開工與跑下一步」照新的排法
- `herd-manual-checks`: 「分成三段列出手動任務」「看規格並在變更的資料夾開終端機」照新的卡片
- `herd-start-work`: 「整批開工」「下一步送給正在做的 agent」改寫會送給誰的位置

## Impact

- Affected specs: `herd-document-pages`、`herd-project-page`、`herd-roadmap`、`herd-manual-checks`、`herd-start-work`
- Affected code:
  - New:
    - apps/herd/src/components/ProjectBar.tsx
    - apps/herd/src/components/AgentChip.tsx
    - packages/ui/src/__tests__/button.test.tsx
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/checks.ts
    - apps/herd/src/components/ProjectTabs.tsx
    - apps/herd/src/components/ProjectHeader.tsx
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/AgentCard.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/StartWork.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/components/StartAll.tsx
    - apps/herd/src/components/WriteCut.tsx
    - apps/herd/src/components/CheckItem.tsx
    - apps/herd/src/components/PlusButton.tsx
    - apps/herd/src/components/CloseButton.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/views/ManualChecksPage.tsx
    - apps/herd/src/views/EnableSpeclink.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/documentPages.test.tsx
    - apps/herd/src/__tests__/startAll.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/closeAgent.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - packages/ui/src/components/KanbanBoard.tsx
    - packages/ui/src/components/RoadmapView.tsx
    - packages/ui/src/components/CardFooterSlot.tsx
    - packages/ui/src/components/BoardColumn.tsx
    - packages/ui/src/components/DiscussionColumn.tsx
    - packages/ui/src/components/ui/tabs.tsx
    - packages/ui/src/components/ui/button.tsx
    - packages/ui/src/components/ui/page-header.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/__tests__/kanban.test.tsx
    - packages/ui/src/__tests__/roadmapView.test.tsx
    - packages/ui/src/__tests__/tabs.test.tsx
    - packages/ui/src/__tests__/pageHeader.test.tsx
  - Removed: (none)
- Affected crates and apps: 前端 workspace `@speclink/herd` 與 `@speclink/ui`。`@speclink/desktop` 與 `@speclink/server-web` 只受共用元件影響，外觀不變。不新增相依
- 相依：`restyle-herd-sidebar` 先做，這裡用到它的彩色標誌與編號標籤。`restyle-herd-settings-and-dialogs` 的專案設定用到這裡的上方一列
