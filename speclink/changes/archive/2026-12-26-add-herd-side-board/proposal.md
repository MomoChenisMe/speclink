## Why

使用者在 Speclink Herd 按「＋」開一個新的 agent，是為了接下來的工作，但這時看板從畫面上消失，只剩一個空的終端機。要知道有哪些變更、做到哪裡，得先離開終端機回看板；在看板按「開工」又會另外開一個 agent，剛開的那一個就空著。

目標使用者是用 Speclink Herd 帶著一個以上 agent 工作的開發者，對應開工、接著做、品質關卡與寫提案這幾個階段：新的 agent 開好之後，要決定交給它哪一件事。

來源是討論 `herd-board-beside-new-agent` 的 cut 1。

## What Changes

- 新開的 agent 還沒有標記變更或討論時，終端機右邊預設打開這個專案的看板。標記之後換成那一項，標記清掉後回到看板
- 看板在右欄排成一欄：提案中、進行中、已就緒、討論、已轉出，每一組寫出數量、可以收合，超過 5 項時先列 5 項。卡片和看板上的是同一種
- 點一張卡片，在右欄打開它的內容，終端機不動；左上角回到清單
- 卡片上的「開工」、下一步與「⋯」裡的技能，在沒有人做這一項、而旁邊的 agent 閒著時，交給旁邊的 agent，不再另外開一個。其他情況和看板相同
- 名稱旁邊多一顆按鈕，把名稱放進旁邊 agent 的輸入區，不送出
- 放大時打開完整的看板；視窗放不下右欄時，打開右欄的按鈕也到完整的看板

不變的：看板、路線圖、整頁詳情與技能跳窗把工作交給誰；一般終端機、沒有 Speclink 的專案、規格在團隊伺服器上的專案，終端機仍用整個寬度。「查規格和手冊」再按一次時，沒有標記就回到看板清單。查過而不必改的規格：完整的看板（herd-board）、左欄與開 agent 的動作（herd-app）、技能跳窗的對象規則（herd-skill-picker）。

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能，也沒有新的後端命令；後端只在 agent 還在啟動、什麼都沒打進去時自己再送，最多 3 次。分組的收合狀態存在 app 自己的瀏覽器儲存區，不進專案也不進 Speclink Herd 的設定檔。`@speclink/ui` 的兩種看板卡片各多兩個可省略的欄位，Speclink Desktop 與 server 後台的外觀不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-side-detail`: 「終端機旁邊顯示正在做的變更或討論」加上沒有標記時顯示看板，「最下面寫出做完接什麼」與「放大成整頁再縮回來」限定在標記的那一項；新增看板清單的內容、分組與收合、打開一項、放不下時、把名稱放進輸入區的需求
- `herd-document-pages`: 「在右欄查規格和手冊」再按一次時，沒有標記就回到看板清單
- `herd-start-work`: 「從卡片開工」「下一步送給正在做的 agent」與「從討論寫提案」讓右欄的看板清單可以交給旁邊閒著的 agent；新增「把工作交給旁邊閒著的 agent」與「旁邊的 agent 還在啟動時先等一下」

## Impact

- Affected specs: `herd-side-detail`、`herd-start-work`、`herd-document-pages`
- Affected code:
  - New:
    - apps/herd/src/components/SideBoard.tsx
    - apps/herd/src/sideBoard.ts
    - apps/herd/src/__tests__/sideBoard.test.tsx
    - packages/ui/src/__tests__/moreToggle.test.tsx
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/fake_core.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/work.rs
    - apps/herd/src/panelRules.ts
    - apps/herd/src/work.ts
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/SideFrame.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/AgentFooter.tsx
    - apps/herd/src/components/StartWork.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/sendSelection.test.tsx
    - apps/herd/src/__tests__/sideWidth.test.tsx
    - packages/ui/src/components/CardNameRow.tsx
    - packages/ui/src/components/ChangeCard.tsx
    - packages/ui/src/components/DiscussionColumn.tsx
    - packages/ui/src/components/DocParts.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/__tests__/kanban.test.tsx
    - packages/ui/src/__tests__/discussionColumn.test.tsx
    - speclink/LANGUAGE.md
  - Removed: (none)
- Affected crates and apps: crate `speclink-herd-core`，前端 workspace `@speclink/herd` 與 `@speclink/ui`。`@speclink/desktop` 與 `@speclink/server-web` 只經過共用卡片，外觀不變。不新增相依
- 相依：`align-herd-agent-view` 先做（右欄的外框、寬度與拖曳），`restyle-herd-project-view` 也先做（按鈕與 agent 那一列的新樣子，並改到同一條「下一步送給正在做的 agent」），`restyle-herd-skill-picker` 也先做（它改「交給目前的 agent」的算法，這裡沿用同一個），`restyle-herd-agent-rows` 也先做（卡片下方何時有下一步那一列，與「⋯」放在哪裡）
