## Why

agent 問使用者問題或做完時，Speclink Herd 只會把左欄那一列變色。使用者在看瀏覽器或編輯器時不會知道，agent 就一直停在那裡等。設計頁把系統通知、Dock 數字與 ⌘J 都排在第一步，但討論 `speclink-herd-app` 的結論沒有寫進任何一刀，2026-12-24 對照設計頁時才發現漏掉。

目標使用者是同時顧好幾個 agent、人常常在別的視窗的開發者。它不對應單一 workflow 階段：從討論到封存，每個階段都可能停下來等使用者。

這個變更不在討論結論規劃的五刀裡，由對照設計頁時發現的缺漏組成。

## What Changes

- agent 開始等使用者，或做完、出錯時跳出系統通知；點通知直接到那個 agent。正在看著它時不通知
- Dock 圖示寫出有幾個 agent 在等
- 設定的「一般」多兩個通知開關與一張快捷鍵列表
- flockbell 開著時由它通知，Speclink Herd 不通知也不顯示 Dock 數字
- ⌘J 依左欄的順序跳到下一個在等使用者的 agent，⌘, 打開設定
- 終端機卡下方多一行快捷鍵提示
- 選單（包括展開的下拉選單）開著時，快捷鍵和對話框開著時一樣不作用：按鍵焦點留在選單裡，換掉主區後接著打的字會被選單收走

使用者在 2026-12-24 確認終端機卡下方只放快捷鍵提示，不放設計頁上的 agent 數量：討論已經排除「N 個等你」，左欄就看得到。

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。Speclink Herd 自己的設定檔多一個欄位，舊的設定檔仍可讀，兩個通知預設打開。通知只在這台電腦上顯示，不送到任何伺服器。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有本機、遠端、內嵌宿主三種形態的差別。

## Capabilities

### New Capabilities

- `herd-notifications`: Speclink Herd 什麼時候跳系統通知、通知寫什麼、點了去哪裡、Dock 數字怎麼算，以及什麼時候讓給 flockbell。`herd-app` 只管視窗裡的內容，`herd-core-connection` 只管讀取清單與事件，`terminal-activity-report` 是 `speclink` 指令回報標籤，都沒有涵蓋視窗以外的提醒。

### Modified Capabilities

- `herd-app`: 只新增需求：跳到下一個在等使用者的 agent、用快捷鍵打開設定、終端機卡下方的快捷鍵提示
- `herd-settings`: 只新增需求：「一般」的通知開關與快捷鍵列表
- `herd-agent-lifecycle`: 「用快捷鍵開啟與關閉」：選單開著時，⌘T、⌘⇧T、⌘W 也不作用；「目前的專案」補寫整頁詳情與專案設定，兩者由後來的變更加入，行為不變

## Impact

- Affected specs: 新增 `herd-notifications`；`herd-app` 新增三條需求、`herd-settings` 新增兩條需求、`herd-agent-lifecycle` 修改一條需求
- Affected code:
  - New:
    - apps/herd/core/src/alerts.rs
    - apps/herd/core/src/alerts/tests.rs
    - apps/herd/src-tauri/src/alerts.rs
    - apps/herd/src-tauri/src/alerts/tests.rs
    - apps/herd/src/components/ShortcutHints.tsx
    - apps/herd/src/__tests__/waiting.test.tsx
  - Modified:
    - apps/herd/core/src/launch.rs
    - apps/herd/core/src/launch/tests.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/core/src/settings/tests.rs
    - apps/herd/src-tauri/Cargo.toml
    - apps/herd/src-tauri/src/lib.rs
    - Cargo.lock
    - apps/herd/src/App.tsx
    - apps/herd/src/appSettings.ts
    - apps/herd/src/herdState.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/terminal/session.ts
    - apps/herd/src/views/settings/GeneralPage.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/openApp.tsx
    - apps/herd/src/__tests__/settings.test.tsx
    - apps/herd/src/__tests__/shortcuts.test.tsx
    - apps/herd/src/__tests__/onMac.ts
    - apps/herd/src/__tests__/projectSettings.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、`speclink-herd`（macOS 直接相依 `objc2`、`objc2-foundation` 與 `objc2-app-kit`，都是 Cargo.lock 裡已經有的套件與版本，不影響 Speclink Desktop）、前端 workspace `@speclink/herd`
- 相依：快捷鍵的唯一落點與「從外面切換到某個 agent」都由 `add-herd-agent-start` 建立，排在它之後
