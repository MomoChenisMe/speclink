## 1. 檢查與判斷

- [x] 1.1 判斷的失敗測試：在 apps/herd/core/src/updates.rs 的測試模組，為需求「有新版時在左欄下方提示」「用套件管理程式安裝的只給指令」「新版不相容時先更新 Speclink Herd」與設計 D2、D3 的決策表每一列、版本比較（含預先發佈版與讀不懂的版本）、略過後遇到更新的版本寫測試。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAGT5CE9V6FYYT66YCZ61B73 -->
- [x] 1.2 判斷：完成 apps/herd/core/src/updates.rs 的決策函式；設計 D3 的三種安裝方式各有一個測試，固定顯示的說明。驗證：`cargo test -p speclink-herd-core` 通過 1.1 的測試 <!-- speclink-task:tsk_01MAGT5CE9S2R47DTTMBH69VE9 -->
- [x] 1.3 讀版本檔與排程：照設計 D1、D5 先以本機的假伺服器為需求「自動檢查新版」寫失敗測試（正常、逾時、過大、不是 JSON、少欄位、導向別的網域、滿 24 小時與未滿、時鐘往回、失敗時保留上次結果、請求沒有識別資料），再完成實作與 apps/herd/core/src/settings.rs 的欄位。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5CE91R6VYAFFQB92ZXSF -->
- [x] 1.4 更新：照設計 D4 先以假的 `hc` 腳本為需求「使用者按了才更新」寫失敗測試（成功、結束碼不是 0、結束碼是 0 但版本沒變、逾時不結束程序、重複按、不是 `available` 時被拒、參數不含 `--force`），再完成實作。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5CE9BXFCDGN3QDZBT2C5 -->

## 2. 畫面

- [x] 2.1 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上四個 command 與 `core-update-state` 事件，連上後開始排程。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAGT5CE9SCXH6GWGACXVNWER -->
- [x] 2.2 提示、對話框與「更新」頁：先在 apps/herd/src/__tests__/coreUpdates.test.tsx 為每一種 `kind`、略過、更新中對話框不能關閉而且按不到「啟動 hc」、需求「設定頁顯示版本與檢查時間」與「有新版時標示設定的「更新」分類」的情境、更新說明裡的 HTML 與非 `https` 連結不生效（設計 D6）寫失敗測試並加 jest-axe 檢查，再完成 apps/herd/src/components/CoreUpdateNotice.tsx 與 apps/herd/src/views/settings/UpdatesPage.tsx，在 apps/herd/src/settingsCatalog.ts 加入「更新」，由 apps/herd/src/views/SettingsView.tsx 顯示分類旁的圓點。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAGT5CE9K8NTAZVSRGSV146S -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對外部的版本檔、更新說明、執行的指令與參數套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAGT5CE9D4ESZ846SEENRRVH -->
- [x] [M] 3.2 實際更新一次：等 herdr-core 有新版時，在至少一個 agent 工作中按「更新」。驗證：agent 沒有中斷，左欄恢復連線，設定頁顯示新的版本。2026-12-25 由 agent 代測通過：官方最新版就是已安裝的 0.1.23，所以在隔離環境（HOME、XDG_*、HC_SESSION、HC_SOCKET、HC_INSTALL_DIR 都指到暫存資料夾）用官方安裝程式裝 0.1.22，以 main e5b56583 打包的 app 連上，讓 Claude Code 寫 1 到 700 行，寫到約 220 行時按「更新」。結果：核心由 0.1.22 換成 0.1.23；agent 是同一個程序，700 行依序完整；另一個每 0.1 秒寫一次時間的程式最大間隔 0.11 秒；更新中對話框一直蓋著「啟動 hc」，左欄約 2 秒後恢復；設定頁兩個版本都是 0.1.23、已經是最新。使用者自己的 hc 測試前後相同 <!-- speclink-task:tsk_01MAGT5CE93DK43FZERNF3DVPG -->
