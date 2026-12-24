## Why

agent 不知道自己在 Herdr 的終端機裡，就不會標記正在做哪個變更，也不會用 hc 開出看得到的終端機；左欄只能顯示標題，看不出誰在做什麼。使用者現在得自己把這些用法寫進每種 agent 的個人規則檔，用法改了也要自己更新。

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者，影響所有階段：agent 從討論到封存換工作時，左欄都要跟著換。

## What Changes

- 第一次連上 hc 時，先給使用者看要寫入的內容與檔案，按「寫入」才寫；選「先不要」就不再問
- 之後 app 帶了新版內容時自動更新並通知，可以看差異、還原
- 使用者改過那一段、檔案裡的版本比較新，或標記壞掉時都不覆蓋
- Claude Code、Codex、Pi、Antigravity 裝了哪個就寫哪個，各有開關，關掉就移除那一段
- 新增設定頁，從左欄下方進入，分類有「一般」「Herdr 用法」「關於」

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為；引擎只公開既有的小函式給 Speclink Herd 共用。會寫入使用者家目錄裡的 agent 規則檔，只在使用者同意後進行，而且只動成對標記中間的文字。沒有新增引擎命令、動詞、文件種類或技能步驟，沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

- `herd-agent-guide`: Speclink Herd 寫進各 agent 個人規則檔的「Herdr 用法」段落：寫入、更新、還原與移除的規則。最接近的 `terminal-activity-report` 管的是 `speclink` 指令自己回報標籤，不寫任何規則檔；引擎的 `init` 與 `update` 只處理專案裡的技能檔，也已不再寫規則檔，都沒有涵蓋個人規則檔。
- `herd-settings`: Speclink Herd 的設定頁：入口、分類、外觀與關於。Desktop 的設定規格描述的是 Speclink Desktop 自己的頁面與專案設定，`herd-app` 只管左欄與主區，都沒有涵蓋。

### Modified Capabilities

(none)

## Impact

- Affected specs: 新增 `herd-agent-guide`、`herd-settings`
- Affected code:
  - New:
    - apps/herd/core/assets/herdr-guide.zh-TW.md
    - apps/herd/core/src/agents.rs
    - apps/herd/core/src/agents/tests.rs
    - apps/herd/core/src/guide.rs
    - apps/herd/core/src/guide/tests.rs
    - apps/herd/core/src/guide/files.rs
    - apps/herd/core/src/guide/files/tests.rs
    - apps/herd/core/src/programs.rs
    - apps/herd/core/src/saved.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/core/src/settings/tests.rs
    - apps/herd/src/appSettings.ts
    - apps/herd/src/guide.ts
    - apps/herd/src/showError.ts
    - apps/herd/src/components/GuideConsentDialog.tsx
    - apps/herd/src/components/GuideDiffDialog.tsx
    - apps/herd/src/components/GuideUpdated.tsx
    - apps/herd/src/views/SettingsView.tsx
    - apps/herd/src/views/settings/GeneralPage.tsx
    - apps/herd/src/views/settings/GuidePage.tsx
    - apps/herd/src/views/settings/AboutPage.tsx
    - apps/herd/src/settingsCatalog.ts
    - apps/herd/src/__tests__/guide.test.tsx
    - apps/herd/src/__tests__/settings.test.tsx
  - Modified:
    - Cargo.lock
    - apps/herd/core/Cargo.toml
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src-tauri/capabilities/default.json
    - apps/herd/package.json
    - package-lock.json
    - apps/herd/vitest.setup.ts
    - apps/herd/src/App.tsx
    - apps/herd/src/main.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - crates/engine/speclink-core/src/util.rs
    - crates/adapters/speclink-verbs/src/render/workflow_config.rs
    - docs/development.md
    - docs/development.zh-TW.md
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、`speclink-herd`、`speclink-core`、`speclink-verbs`、前端 workspace `@speclink/herd`
