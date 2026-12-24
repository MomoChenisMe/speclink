## Why

專案說明、產出規則與產出流程決定 agent 寫出什麼，但在 Speclink Herd 看不到也改不了。使用者發現 agent 不照規則時，得切到 Speclink Desktop 改完再回來。

目標使用者是維護專案設定的開發者與負責人，影響規劃與品質關卡兩個階段：在同一個 app 裡看設定、改設定，或請 agent 更新。

## What Changes

- 專案主區的右上角有「專案設定」，左欄專案選單也能進來
- 六頁照 Desktop：專案說明、產出規則、審查規則、子代理模型、產出流程、AI 工具；改的是同一份檔案
- 左欄不換，六頁的清單放在主區裡
- 專案說明多一顆「請 agent 更新」
- Desktop 的六頁與它們用到的文字編輯器移到 `@speclink/ui`，兩個 app 共用

相容性影響：不改任何 `speclink` 指令、`--json` 輸出或技能，也不新增設定欄位；寫入的檔案與格式和 Desktop 相同。Desktop 的外觀與行為不變，只是元件換了位置；唯一的例外是工作流程儲存失敗之後，或還有沒儲存的修改時做完產出流程動作之後，沒改過的欄位會跟著換成檔案現在的內容，不會在下次儲存時寫回舊的。沒有新增引擎命令、動詞、文件種類或技能步驟；只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-project-settings`: Speclink Herd 的專案設定：從哪裡進入、六頁的內容與儲存，以及請 agent 更新專案說明。`desktop-config` 與 `desktop-app` 寫的是 Desktop 的設定頁，會換掉左欄、沒有 agent；`herd-settings` 只管 app 自己的設定；都沒有涵蓋。

### Modified Capabilities

- `herd-app`: 需求「每個專案只有一個選單」的內容多了「專案設定」
- `herd-settings`: 需求「從左欄下方打開設定」寫明怎麼離開；和專案設定共用同一個 Esc，所以正在輸入文字時按 Esc 不再離開

## Impact

- Affected specs: 新增 `herd-project-settings`；`herd-app` 與 `herd-settings` 各修改一條需求
- Affected code:
  - New:
    - packages/ui/src/project-settings/types.ts
    - packages/ui/src/project-settings/builtinTools.ts
    - packages/ui/src/project-settings/categories.ts
    - packages/ui/src/project-settings/CodeEditor.tsx
    - packages/ui/src/project-settings/ProjectSettingsView.tsx
    - packages/ui/src/project-settings/ProjectSettingsColumn.tsx
    - packages/ui/src/project-settings/ContextPage.tsx
    - packages/ui/src/project-settings/RulesPage.tsx
    - packages/ui/src/project-settings/ReviewRulesPage.tsx
    - packages/ui/src/project-settings/SubagentModelPage.tsx
    - packages/ui/src/project-settings/WorkflowPage.tsx
    - packages/ui/src/project-settings/SpeclinkPage.tsx
    - packages/ui/src/project-settings/parts.tsx
    - packages/ui/src/project-settings/lines.ts
    - packages/ui/src/project-settings/subagentModel.ts
    - packages/ui/src/project-settings/useProjectSettings.ts
    - packages/ui/src/__tests__/projectSettingsView.test.tsx
    - packages/ui/src/__tests__/codeEditor.test.tsx
    - packages/ui/src/__tests__/subagentModel.test.ts
    - packages/ui/src/__tests__/projectSettingsColumn.test.tsx
    - packages/ui/src/__tests__/helpers/codemirror.ts
    - apps/herd/core/src/project_settings.rs
    - apps/herd/core/src/project_settings/tests.rs
    - apps/herd/src-tauri/src/quit.rs
    - apps/herd/src/projectSettings.ts
    - apps/herd/src/views/ProjectSettingsPage.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
  - Modified:
    - packages/ui/package.json
    - packages/ui/src/i18n.tsx
    - packages/ui/src/index.ts
    - packages/ui/src/platform.ts
    - packages/ui/vitest.setup.ts
    - apps/desktop/package.json
    - package-lock.json
    - apps/desktop/src/App.tsx
    - apps/desktop/src/platform.ts
    - apps/desktop/src/session.ts
    - apps/desktop/src/store.ts
    - apps/desktop/src/settingsCatalog.ts
    - apps/desktop/src/adapter/workspace.ts
    - apps/desktop/src/components/WorkspaceChooser.tsx
    - apps/desktop/src/__tests__/App.test.tsx
    - apps/desktop/src/__tests__/settingsColumn.test.tsx
    - apps/desktop/src/i18n/messages.ts
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/board.rs
    - apps/herd/core/src/enable.rs
    - apps/herd/core/src/work.rs
    - apps/herd/src-tauri/Cargo.toml
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/vitest.setup.ts
    - apps/herd/src/App.tsx
    - apps/herd/src/agents.ts
    - apps/herd/src/board.ts
    - apps/herd/src/launcher.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/components/ProjectHeader.tsx
    - apps/herd/src/components/SkillsMissing.tsx
    - apps/herd/src/views/EnableSpeclink.tsx
    - apps/herd/src/views/SettingsView.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/ProjectMenu.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/newAgent.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/settings.test.tsx
    - apps/herd/src/i18n/messages.ts
  - Removed:
    - apps/desktop/src/views/ProjectSettingsView.tsx
    - apps/desktop/src/views/project-settings/ContextPage.tsx
    - apps/desktop/src/views/project-settings/RulesPage.tsx
    - apps/desktop/src/views/project-settings/ReviewRulesPage.tsx
    - apps/desktop/src/views/project-settings/SubagentModelPage.tsx
    - apps/desktop/src/views/project-settings/WorkflowPage.tsx
    - apps/desktop/src/views/project-settings/SpeclinkPage.tsx
    - apps/desktop/src/views/project-settings/parts.tsx
    - apps/desktop/src/views/project-settings/lines.ts
    - apps/desktop/src/views/project-settings/subagentModel.ts
    - apps/desktop/src/views/project-settings/useProjectSettings.ts
    - apps/desktop/src/components/CodeEditor.tsx
    - apps/desktop/src/components/ProjectSettingsColumn.tsx
    - apps/desktop/src/builtinTools.ts
    - apps/desktop/src/__tests__/projectSettingsView.test.tsx
    - apps/desktop/src/__tests__/codeEditor.test.tsx
    - apps/desktop/src/__tests__/subagentModel.test.ts
    - apps/desktop/src/__tests__/helpers/codemirror.ts
