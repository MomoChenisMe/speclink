## Why

看板看得到進度，但要開工、合併、跑品質關卡或封存，使用者仍然要自己開 agent、打技能的指令、貼標籤。這是一天按最多次的動作，現在只有 Herdr 的 Speclink 面板有按鈕。

目標使用者是同時推進好幾個變更的開發者，影響實作、品質關卡與封存三個階段。做完這一刀後，一個變更從實作做到封存都不必打指令。

## What Changes

- 卡片上有「開工」：開一個新的 agent 做這個變更，畫面留在看板；專案有開 worktree 流程時先在卡片上問要用 worktree 還是主資料夾
- 「提案中」的標題有「全部開工」：現在能同時做的有兩個以上時出現，一律用 worktree，一個接一個開
- 卡片上有建議的下一步：合併、品質關卡、封存並提交、接著做、更新文件；送給正在做這個變更的 agent，沒有才開新的。其他能用的技能在「⋯」裡
- 「討論」的標題有「＋」可以開始一場討論；已定案或還有刀沒轉出的討論，卡片上有「寫提案」
- 設定的「Agent」多一項「按『開工』時在哪裡做」：每次問我、worktree、主資料夾
- 專案沒有那種 agent 的 Speclink 技能時不送出，並說明要裝哪一份
- Speclink Herd 開的 agent 自動貼上變更、討論與技能的標籤
- 把變更名稱、任務進度與下一步交給 flockbell，在瀏海上也看得到、按得到
- 共用詞彙新增「開工」與「下一步」

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、`speclink/config.yaml` 欄位或技能內容。Speclink Herd 自己的設定檔多一個欄位 `startIn`，預設是每次問，舊的設定檔照常可讀。Herdr 面板的規則與行為不變。沒有新增引擎命令、動詞、文件種類或技能步驟；開工與下一步只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-start-work`: 從 Speclink Herd 的看板開工、整批開工、跑下一步、開始討論與寫提案，以及交給 flockbell 的進度與按鈕。`herd-board` 只管看板的內容與卡片上的 agent；`herd-agent-lifecycle` 只管開一個沒有指定工作的 agent；都沒有涵蓋。

### Modified Capabilities

- `herd-settings`: 新增一條需求，選擇按「開工」時在哪裡做。原有的需求不改

## Impact

- Affected specs: 新增 `herd-start-work`；`herd-settings` 新增一條需求
- Affected code:
  - New:
    - apps/herd/core/src/work.rs
    - apps/herd/core/src/work/tests.rs
    - apps/herd/core/src/flockbell.rs
    - apps/herd/core/src/flockbell/tests.rs
    - apps/herd/src/work.ts
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/StartWork.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/components/NoteTitle.tsx
    - apps/herd/src/components/PlusButton.tsx
    - apps/herd/src/components/StartAll.tsx
    - apps/herd/src/components/FollowWork.tsx
    - apps/herd/src/components/SkillsMissing.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/startAll.test.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/launch.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/enable.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/link/fake_core.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/core/src/launch/tests.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/models/tests.rs
    - apps/herd/core/src/settings/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/agents.ts
    - apps/herd/src/appSettings.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/showError.ts
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/NewAgentButton.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/board.ts
    - apps/herd/src/launcher.ts
    - apps/herd/src/settingsCatalog.ts
    - apps/herd/src/views/settings/AgentPage.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/openBoard.tsx
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/newAgent.test.tsx
    - apps/herd/src/__tests__/settings.test.tsx
    - packages/ui/src/components/KanbanBoard.tsx
    - packages/ui/src/components/BoardColumn.tsx
    - packages/ui/src/components/DiscussionColumn.tsx
    - packages/ui/src/__tests__/kanban.test.tsx
    - speclink/LANGUAGE.md
