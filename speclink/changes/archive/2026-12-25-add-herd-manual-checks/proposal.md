## Why

程式寫完之後，常常還有幾項要使用者親手試的手動任務。它們分散在各個變更的任務清單裡，同時做好幾個變更時，不知道現在有哪幾項可以試，試出問題也要自己去找是哪個 agent 做的。

目標使用者是要驗收成果的人，包含不寫程式的 PO 與設計師，影響實作之後、封存之前的階段：打開一頁就知道今天要試什麼。

## What Changes

- 「變更」頁的切換多「手動驗收」，旁邊的數字是現在可以試的項目
- 跨變更列出手動任務，分成「現在可以試」「還在等程式寫完」「今天通過的」
- 「通過」才打勾，可以取消；同一個變更都通過後移到「已就緒」
- 「有問題」寫一句看到什麼，送給做這個變更的 agent；它做完後這一項回到可以試
- 「請 agent 代測」開一個 agent 實際操作並回報，不會自己打勾
- 可以展開這個變更的規格情境，也可以在它的資料夾開終端機
- 任務清單裡用 `*` 開頭的任務，Speclink Herd、Speclink Desktop 與 Server 後台都認得，和 `speclink` 指令一樣
- 畫面的「最後幾行」不再被 Claude Code 與 Codex 自己的輸入框和狀態列佔滿；看板卡片、專案頁與手動驗收一致
- 共用詞彙新增「手動驗收」

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。打勾寫的是同一份任務清單，和 Desktop 勾選相同。Desktop 的看板切換維持兩種。沒有新增引擎命令、動詞、文件種類或技能步驟；只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-manual-checks`: Speclink Herd 跨變更的手動驗收：現在可以試哪些、通過、回報問題、請 agent 代測。`manual-task-marker` 只定義任務怎麼標記；`desktop-app` 只在單一變更的任務裡提示；都沒有跨變更的清單，也沒有交給 agent 的方式。

### Modified Capabilities

- `herd-board`: 卡片展開後的最後 6 行，從 agent 自己的輸入框上方算起；代測手動任務的 agent 不列在卡片上
- `herd-project-page`: 每一格的最後 6 行，取法和看板的卡片相同
- `herd-side-detail`: 代測手動任務的 agent 旁邊，最下面那一列不寫做完接什麼

## Impact

- Affected specs: 新增 `herd-manual-checks`；修改 `herd-board`、`herd-project-page`、`herd-side-detail`
- Affected code:
  - New:
    - apps/herd/core/src/checks.rs
    - apps/herd/core/src/checks/tests.rs
    - apps/herd/core/src/screen.rs
    - apps/herd/core/src/screen/tests.rs
    - apps/herd/core/src/screen/samples/
    - apps/herd/src/checks.ts
    - apps/herd/src/views/ManualChecksPage.tsx
    - apps/herd/src/components/CheckItem.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
  - Modified:
    - Cargo.lock
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/launch.rs
    - apps/herd/core/src/work.rs
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/reopen.rs
    - apps/herd/core/src/detail.rs
    - apps/herd/core/src/flockbell.rs
    - apps/herd/core/src/project_settings.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/core/src/flockbell/tests.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/reopen/tests.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/work/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/work.ts
    - apps/herd/src/board.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/components/DetailHeader.tsx
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/WriteCut.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/components/SkillPicker.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/i18n/messages.ts
    - packages/ui/src/index.ts
    - packages/ui/src/tasks.ts
    - packages/ui/src/components/DeltaBadges.tsx
    - packages/ui/src/components/RoadmapView.tsx
    - packages/ui/src/__tests__/roadmapView.test.tsx
    - packages/ui/src/__tests__/taskList.test.tsx
    - speclink/LANGUAGE.md
  - Removed: (none)
