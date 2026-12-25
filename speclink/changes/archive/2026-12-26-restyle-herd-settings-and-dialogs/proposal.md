## Why

設定、專案設定、加入專案、搜尋、更新提示與第一次開啟，排法都和設計稿不同。其中「加入專案」還少了一種來源：在 Speclink Desktop 開過、但現在沒有終端機在跑的專案，使用者要自己去選資料夾。

目標使用者是剛從 Speclink Desktop 接著用 Speclink Herd 的開發者，對應開始使用與調整設定。

來源是討論 `herd-match-design` 的 cut 6（使用者 14 點要求的第 12、13 點與「加入專案另外要列出 Speclink Desktop 開過的專案」）。

## What Changes

- 設定：左欄換成設定的分類，上面是返回與「搜尋設定」，右邊是內容；移除「完成」按鈕與分類那一欄。設定開著時看不到 agent 清單，誰在等由系統通知與 Dock 的數字提醒
- 專案設定：保留專案上方那一列，「專案設定」標成選取；按其他頁或 Esc 離開，移除左上角的返回與寫著專案名稱的那一列
- 加入專案：多列出 Speclink Desktop 最近開啟過的專案，寫出有沒有 Speclink、有幾個 agent 在跑；按鈕寫出要加入幾個
- Speclink Desktop 把最近開啟的本機專案另外寫成一個檔案，讓 Speclink Herd 讀。它現在存在自己的瀏覽器儲存區，別的 app 讀不到
- 搜尋：下方一列寫出按鍵、標示符合的字，移除關閉按鈕，改成按視窗外面也能關閉
- hc 有新版時，右下角多一張提示卡，有「更新」「改了什麼」「知道了」；左欄下方那一行照舊
- 對話框：Speclink Herd 的對話框都用設計稿的同一種樣子（標題、留白與按鈕），包括確認框
- 第一次開啟：先列出 hc、speclink 與找到的 agent，再給使用者看要寫入的內容；寫到哪幾種 agent 照舊可以選

相容性影響：Speclink Desktop 的設定資料夾多一個 `recent-projects.json`，只有本機路徑，沒有連線、帳號或憑證；原本的最近開啟清單與畫面不變。沒有更新的 Desktop 不寫這個檔案，Speclink Herd 就和現在一樣只列有終端機的專案。不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-settings`: 「從左欄下方打開設定」「設定依分類分頁」換成左欄的分類與搜尋
- `herd-project-settings`: 「打開專案設定」保留專案上方那一列
- `herd-app`: 「加入專案」多一種來源與說明
- `herd-search`: 新增「搜尋視窗寫出按鍵」
- `herd-core-updates`: 新增「有新版時右下角出現提示卡」
- `herd-agent-guide`: 「第一次寫入前先取得同意」先列出找到了什麼
- `workspace-chooser`: 新增「最近開啟的本機專案給 Speclink Herd 讀」

## Impact

- Affected specs: `herd-settings`、`herd-project-settings`、`herd-app`、`herd-search`、`herd-core-updates`、`herd-agent-guide`、`workspace-chooser`
- Affected code:
  - New:
    - apps/desktop/src-tauri/src/recent_projects.rs
    - apps/herd/core/src/desktop_projects.rs
    - apps/herd/src/components/ColumnFrame.tsx
    - apps/herd/src/components/CoreUpdateCard.tsx
    - apps/herd/src/components/CornerToaster.tsx
    - apps/herd/src/components/SettingsColumn.tsx
    - apps/herd/src/measured.ts
    - apps/herd/src/secondPress.ts
  - Modified:
    - apps/desktop/src-tauri/src/lib.rs
    - apps/desktop/src/__tests__/App.test.tsx
    - apps/desktop/src/__tests__/helpers/adapterFakes.ts
    - apps/desktop/src/__tests__/recents.test.ts
    - apps/desktop/src/__tests__/remoteCapabilities.test.tsx
    - apps/desktop/src/__tests__/remoteOpen.test.ts
    - apps/desktop/src/__tests__/store.test.ts
    - apps/desktop/src/__tests__/workspace.test.ts
    - apps/desktop/src/__tests__/workspaceChooser.test.tsx
    - apps/desktop/src/adapter/workspace.ts
    - apps/desktop/src/recents.ts
    - apps/desktop/src/store.ts
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/projects.rs
    - apps/herd/core/src/projects/tests.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/__tests__/addProject.test.tsx
    - apps/herd/src/__tests__/coreUpdates.test.tsx
    - apps/herd/src/__tests__/documentPages.test.tsx
    - apps/herd/src/__tests__/guide.test.tsx
    - apps/herd/src/__tests__/models.test.tsx
    - apps/herd/src/__tests__/newAgent.test.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/projectView.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - apps/herd/src/__tests__/settings.test.tsx
    - apps/herd/src/__tests__/shortcuts.test.tsx
    - apps/herd/src/__tests__/startAll.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/terminalView.test.tsx
    - apps/herd/src/__tests__/waiting.test.tsx
    - apps/herd/src/components/AddProjectDialog.tsx
    - apps/herd/src/components/CoreUpdateNotice.tsx
    - apps/herd/src/components/GuideConsentDialog.tsx
    - apps/herd/src/components/ModelPicker.tsx
    - apps/herd/src/components/OptionList.tsx
    - apps/herd/src/components/ProjectBar.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/ProjectTabs.tsx
    - apps/herd/src/components/SearchDialog.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/SkillList.tsx
    - apps/herd/src/components/SkillPicker.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/coreUpdate.ts
    - apps/herd/src/dropZone.ts
    - apps/herd/src/herdState.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/projectSettings.ts
    - apps/herd/src/search.ts
    - apps/herd/src/settingsCatalog.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/views/ProjectSettingsPage.tsx
    - apps/herd/src/views/ProjectView.tsx
    - apps/herd/src/views/SettingsView.tsx
    - apps/herd/src/views/settings/GeneralPage.tsx
    - packages/ui/src/__tests__/confirmDialog.test.tsx
    - packages/ui/src/__tests__/ui.test.tsx
    - packages/ui/src/components/HighlightText.tsx
    - packages/ui/src/components/ui/alert-dialog.tsx
    - packages/ui/src/components/ui/confirm-dialog.tsx
    - packages/ui/src/components/ui/input.tsx
    - packages/ui/src/components/ui/kbd.tsx
    - packages/ui/src/index.ts
  - Removed:
    - apps/herd/src/components/ProjectHeader.tsx
- Affected crates and apps: `speclink-herd-core`、Speclink Herd 與 Speclink Desktop 的 Tauri 後端、前端 workspace `@speclink/herd`、`@speclink/desktop`、`@speclink/ui`。不新增相依
- 相依：`restyle-herd-sidebar` 先做（左欄的寬度與標題列），`restyle-herd-project-view` 先做（專案設定頁沿用它的 `ProjectBar`）
