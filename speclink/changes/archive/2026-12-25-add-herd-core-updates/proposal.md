## Why

Speclink Herd 的每個動作都靠 herdr-core（指令 `hc`），而它更新得很快。使用者現在不會知道有新版，只能自己記得去打指令；版本太舊時，app 只能在連不上的時候才說。

目標使用者是每天開著 Speclink Herd 的開發者。更新和任何一個 Speclink 階段無關，但時機要由使用者決定，因為他們常有好幾個 agent 正在實作。

## What Changes

- 打開 app 時檢查一次 herdr-core 的最新版，之後每天一次
- 有新版時，左欄下方多一行，按下去看改了什麼，再決定要不要更新
- 按「更新」才會更新，執行中的 agent 不中斷
- 用 Homebrew 等套件管理程式安裝的，只告訴使用者有新版與要打的指令
- 新版換了溝通方式時，提示先更新 Speclink Herd，不提供更新按鈕
- 設定頁多一個分類「更新」，顯示目前版本、最新版本與上次檢查的時間；有新版時分類旁有一個圓點

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。app 會連到 herdr-core 的官方發佈網址讀取版本資訊，不送出任何使用者或專案的資料。沒有新增引擎命令、動詞、文件種類或技能步驟，沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

- `herd-core-updates`: Speclink Herd 檢查與更新 herdr-core 的規則：什麼時候查、怎麼告訴使用者、哪些情況可以直接更新。`desktop-app` 的自動更新管的是 Speclink Desktop 自己與它附帶的 CLI；`herd-core-connection` 只處理連不上或版本不合的時候，都沒有涵蓋。

### Modified Capabilities

(none)

## Impact

- Affected specs: 新增 `herd-core-updates`
- Affected code:
  - New:
    - apps/herd/core/src/updates.rs
    - apps/herd/core/src/updates/tests.rs
    - apps/herd/src/coreUpdate.ts
    - apps/herd/src/components/CoreUpdateNotice.tsx
    - apps/herd/src/views/settings/UpdatesPage.tsx
    - apps/herd/src/__tests__/coreUpdates.test.tsx
  - Modified:
    - apps/herd/core/Cargo.toml
    - Cargo.lock
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/link/fake_core.rs
    - apps/herd/core/src/link/tests.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/core/src/settings/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/settingsCatalog.ts
    - apps/herd/src/views/SettingsView.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/settings.test.tsx
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`（新增 HTTP 用戶端、網址與版本比較的相依，都已在 Cargo.lock 裡）、`speclink-herd`、前端 workspace `@speclink/herd`
- 相依：分類旁的圓點用 `restyle-herd-left-column` 在 `@speclink/ui` 新增的元件，兩者也都改到左欄，所以排在它之後
