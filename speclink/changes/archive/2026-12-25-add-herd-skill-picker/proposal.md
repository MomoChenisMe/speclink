## Why

卡片上的按鈕只給建議的下一步。要跑不常用的技能、一次對好幾個變更跑同一件事，或用自己裝的技能，使用者仍然要自己開 agent、記住技能的名稱與寫法。

目標使用者是熟悉流程、想自己決定做什麼的開發者，影響所有階段：任何技能都能挑好對象與 agent 再送出，不必記指令。

## What Changes

- 技能跳窗：左邊選技能，右邊選搭配的變更或討論、要給哪個 agent，並可以補一句話
- Speclink 的技能依規劃、實作、品質、收尾、專案分組；另一頁是使用者自己裝的技能。內容與規則和 Herdr 面板的技能跳窗相同
- 可以開新的 agent，或交給現有的；一次勾好幾個變更時各開一個
- 三個地方能打開：右上角的「技能」與 ⌘⇧N、卡片的「⋯」、「全部開工」的小箭頭

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能內容。Herdr 面板的跳窗不變。沒有新增引擎命令、動詞、文件種類或技能步驟；只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。沒有 Speclink 的專案也能打開，只有「我的技能」。

## Capabilities

### New Capabilities

- `herd-skill-picker`: Speclink Herd 的技能跳窗：挑技能、搭配的對象與 agent，一次開好幾個，以及使用者自己的技能。`herd-start-work` 只管建議的下一步與整批開工；Herdr 面板的跳窗沒有寫成規格；都沒有涵蓋。

### Modified Capabilities

- `herd-app`: 左欄「做法的名稱」補上跳窗才開得了的七個技能，和跳窗用同一個中文名稱

## Impact

- Affected specs: 新增 `herd-skill-picker`；修改 `herd-app`
- Affected code:
  - New:
    - apps/herd/core/src/skills.rs
    - apps/herd/core/src/skills/tests.rs
    - apps/herd/src/__tests__/mySkills.test.tsx
    - apps/herd/src/__tests__/pickerParts.ts
    - apps/herd/src/__tests__/skillPicker.test.tsx
    - apps/herd/src/components/MySkills.tsx
    - apps/herd/src/components/SkillList.tsx
    - apps/herd/src/components/SkillPicker.tsx
    - apps/herd/src/skillPicker.ts
  - Modified:
    - apps/herd/core/src/alerts/tests.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/work.rs
    - apps/herd/core/src/work/tests.rs
    - apps/herd/src-tauri/src/alerts/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/models.test.tsx
    - apps/herd/src/__tests__/onMac.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/settings.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/agents.ts
    - apps/herd/src/board.ts
    - apps/herd/src/components/CardMenu.tsx
    - apps/herd/src/components/CheckRow.tsx
    - apps/herd/src/components/FollowWork.tsx
    - apps/herd/src/components/ModelPicker.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/SkillsMissing.tsx
    - apps/herd/src/components/StartAll.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/launcher.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/terminal/ime.ts
    - apps/herd/src/terminal/keys.ts
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/ProjectSettingsPage.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/work.ts
    - packages/ui/src/__tests__/listRow.test.tsx
    - packages/ui/src/components/SearchField.tsx
    - speclink/changes/add-herd-waiting-alerts/specs/herd-settings/spec.md
  - Removed: (none)
