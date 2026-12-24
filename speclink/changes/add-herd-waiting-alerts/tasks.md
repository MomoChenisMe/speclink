## 1. 判斷

- [x] 1.1 通知規則的失敗測試：在 apps/herd/core/src/alerts/tests.rs 為需求「agent 開始等使用者時通知」「agent 做完或出錯時通知」「不重複打擾」「Dock 圖示寫出幾個在等」與設計 D1 的每條規則寫測試：三種等待原因、做完但已看過、出錯、回答後又再問、正在看著、打開 app 時已在等、加入專案、已知專案裡新開的 agent 馬上問問題、斷線接回狀態相同與不同、還沒讀完檔案的狀態被略過、兩個開關、flockbell 開著時不通知而且結束後不補發。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAK2MG78FPFV76733XA3EEQ5 -->
- [x] 1.2 通知規則：照設計 D1 完成 apps/herd/core/src/alerts.rs 並從 apps/herd/core/src/lib.rs 公開。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2MG789VB4XF631G26NKSR -->
- [x] 1.3 通知的設定：先在 apps/herd/core/src/settings/tests.rs 寫失敗測試（沒有欄位、只有其中一項、關掉後重開仍是關的、不影響其他設定），再擴充 apps/herd/core/src/settings.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2MG78FZA0K9PGB6WESRQP -->

## 2. 接到系統

- [x] 2.1 通知與 Dock：照設計 D2、D3、D4 完成 apps/herd/src-tauri/src/alerts.rs，在 apps/herd/src-tauri/Cargo.toml 只為 macOS 加入 `objc2`、`objc2-foundation`（通知中心）與 `objc2-app-kit`（`NSRunningApplication`）需要的功能，符合需求「點通知到那個 agent」「flockbell 開著時由它通知」；通知文字的組成、佇列的順序與通知帶回的編號先寫失敗測試。驗證：`cargo test -p speclink-herd` 通過，Cargo.lock 沒有新增套件，也沒有改變任何套件的版本 <!-- speclink-task:tsk_01MAK2MG783AQ465WBRBSHFP6M -->
- [x] 2.2 command：照設計 D5 與 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `set_watching`、`set_notify` 與 `get_settings` 的新欄位。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAK2MG783V3X342XJXNNDMF1 -->

## 3. 畫面

- [x] 3.1 畫面的失敗測試：在 apps/herd/src/__tests__/waiting.test.tsx 為需求「跳到下一個在等使用者的 agent」（依序、從頭繼續、只有自己在等、沒有人在等、連按不疊通知）「用快捷鍵打開設定」「終端機卡下方提示快捷鍵」與 `set_watching` 的四種時機（切換 agent、離開視窗、打開設定、沒有選取）寫測試；在 apps/herd/src/__tests__/settings.test.tsx 為需求「選擇要收到哪些通知」「列出快捷鍵」寫測試，含保存失敗、flockbell 開著的說明、macOS 以外不列出快捷鍵與 jest-axe。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAK2MG78F1FYHEWSRM4WPVGA -->
- [x] 3.2 快捷鍵與提示：照設計 D6 擴充 apps/herd/src/shortcuts.ts，完成 apps/herd/src/components/ShortcutHints.tsx 並接上 apps/herd/src/App.tsx，`set_watching` 放進 apps/herd/src/herdState.ts。驗證：`npm test -w apps/herd` 的 waiting 與 shortcuts 測試通過 <!-- speclink-task:tsk_01MAK2MG7824X912EVZ4GACH88 -->
- [x] 3.3 「一般」頁：完成 apps/herd/src/views/settings/GeneralPage.tsx 的「通知」與「快捷鍵」兩張卡片，更新 apps/herd/src/appSettings.ts 與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAK2MG78Z4CZH3XHW3KR8NQX -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對通知的內容（不含 agent 說的話）、點通知帶回的編號、通知中心留下的則數、設定的欄位套用 audit 清單，逐項寫下結論，並量一次有 20 則未點通知時的閒置 CPU。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過。結論：通知只由列的名稱、專案名稱與固定的狀態文字組成，測試比對整段文字，agent 說的話進不去；點通知帶回的編號走網址那條路，只接受 `t` 加英數字，而且只切換畫面；同一個 agent 只留最新一則，沒有等待的執行緒；設定的欄位不在時當成打開，保存失敗時開關不動；flockbell 只用識別碼查，不列出其他程式。2026-12-25 把這段程式放進簽章過的小程式實測：21 則沒有點的通知，20 秒用掉 0.01 秒 CPU <!-- speclink-task:tsk_01MAK2MG78PYSQXKQE0NRW4RNP -->
- [ ] [M] 4.2 用安裝版收通知：先結束 flockbell，讓一個 agent 問問題、一個做完，各點一次通知；再打開 flockbell 重複一次。驗證：點通知會到正確的 agent，視窗關著時也會；Dock 數字和左欄橘色的列數相同；flockbell 開著時只有它提醒 <!-- speclink-task:tsk_01MAK2MG78TAC85B0EZ2C5GFTT -->
