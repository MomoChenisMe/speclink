## 1. 判斷

- [ ] 1.1 通知規則的失敗測試：在 apps/herd/core/src/alerts/tests.rs 為需求「agent 開始等使用者時通知」「agent 做完或出錯時通知」「不重複打擾」「Dock 圖示寫出幾個在等」與設計 D1 的每條規則寫測試：三種等待原因、做完但已看過、出錯、回答後又再問、正在看著、打開 app 時已在等、加入專案、已知專案裡新開的 agent 馬上問問題、斷線接回狀態相同與不同、還沒讀完檔案的狀態被略過、兩個開關、flockbell 開著時不通知而且結束後不補發。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAK2MG78FPFV76733XA3EEQ5 -->
- [ ] 1.2 通知規則：照設計 D1 完成 apps/herd/core/src/alerts.rs 並從 apps/herd/core/src/lib.rs 公開。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2MG789VB4XF631G26NKSR -->
- [ ] 1.3 通知的設定：先在 apps/herd/core/src/settings/tests.rs 寫失敗測試（沒有欄位、只有其中一項、關掉後重開仍是關的、不影響其他設定），再擴充 apps/herd/core/src/settings.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2MG78FZA0K9PGB6WESRQP -->

## 2. 接到系統

- [ ] 2.1 通知與 Dock：照設計 D2、D3、D4 完成 apps/herd/src-tauri/src/alerts.rs，在 apps/herd/src-tauri/Cargo.toml 只為 macOS 加入 `notify-rust` 與 `NSRunningApplication` 需要的功能，符合需求「點通知到那個 agent」「flockbell 開著時由它通知」；通知文字的組成與等待上限先寫失敗測試。驗證：`cargo test -p speclink-herd` 通過，Cargo.lock 裡 tauri 的版本沒有改變 <!-- speclink-task:tsk_01MAK2MG783AQ465WBRBSHFP6M -->
- [ ] 2.2 command：照設計 D5 與 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `set_watching`、`set_notify` 與 `get_settings` 的新欄位。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAK2MG783V3X342XJXNNDMF1 -->

## 3. 畫面

- [ ] 3.1 畫面的失敗測試：在 apps/herd/src/__tests__/waiting.test.tsx 為需求「跳到下一個在等使用者的 agent」（依序、從頭繼續、只有自己在等、沒有人在等、連按不疊通知）「用快捷鍵打開設定」「終端機卡下方提示快捷鍵」與 `set_watching` 的四種時機（切換 agent、離開視窗、打開設定、沒有選取）寫測試；在 apps/herd/src/__tests__/settings.test.tsx 為需求「選擇要收到哪些通知」「列出快捷鍵」寫測試，含保存失敗、flockbell 開著的說明、macOS 以外不列出快捷鍵與 jest-axe。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAK2MG78F1FYHEWSRM4WPVGA -->
- [ ] 3.2 快捷鍵與提示：照設計 D6 擴充 apps/herd/src/shortcuts.ts，完成 apps/herd/src/components/ShortcutHints.tsx 並接上 apps/herd/src/App.tsx，`set_watching` 放進 apps/herd/src/herdState.ts。驗證：`npm test -w apps/herd` 的 waiting 與 shortcuts 測試通過 <!-- speclink-task:tsk_01MAK2MG7824X912EVZ4GACH88 -->
- [ ] 3.3 「一般」頁：完成 apps/herd/src/views/settings/GeneralPage.tsx 的「通知」與「快捷鍵」兩張卡片，更新 apps/herd/src/appSettings.ts 與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAK2MG78Z4CZH3XHW3KR8NQX -->

## 4. 收尾

- [ ] 4.1 銳角檢查與整體驗證：對通知的內容（不含 agent 說的話）、點通知帶回的編號、等待的執行緒數量、設定的欄位套用 audit 清單，逐項寫下結論，並量一次有 20 則未點通知時的閒置 CPU。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAK2MG78PYSQXKQE0NRW4RNP -->
- [ ] [M] 4.2 用安裝版收通知：先結束 flockbell，讓一個 agent 問問題、一個做完，各點一次通知；再打開 flockbell 重複一次。驗證：點通知會到正確的 agent，視窗關著時也會；Dock 數字和左欄橘色的列數相同；flockbell 開著時只有它提醒 <!-- speclink-task:tsk_01MAK2MG78TAC85B0EZ2C5GFTT -->
