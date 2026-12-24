## 1. 搬到共用套件

- [x] 1.1 編輯器與型別：照設計 D1、D2 把 apps/desktop/src/components/CodeEditor.tsx 與測試、apps/desktop/src/builtinTools.ts 與設定的型別移到 packages/ui/src/project-settings，五個編輯器套件的相依從 apps/desktop/package.json 移到 packages/ui/package.json，Desktop 改用新的位置。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過，`npm ls @codemirror/state` 只有一個版本 <!-- speclink-task:tsk_01MAMD9Y9RXTANBHY7J6TA6KTB -->
- [x] 1.2 六頁與狀態：把 apps/desktop/src/views/ProjectSettingsView.tsx 與 apps/desktop/src/views/project-settings 的檔案連同測試移到 packages/ui/src/project-settings，內容只改引用；六頁的清單移到 packages/ui/src/project-settings/categories.ts，apps/desktop/src/components/ProjectSettingsColumn.tsx 連同測試也移過去。驗證：搬過去的測試在 `npm test -w packages/ui` 全部通過，`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD9Y9RWG3WNMRHWGME642N -->
- [x] 1.3 字典與建置：照設計 D3 把設定頁用到的鍵移到 packages/ui/src/i18n.tsx。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop` 通過，`npm run build -w apps/desktop` 與 `npm run build -w apps/server-web` 成功，server-web 的產出不含 `codemirror` <!-- speclink-task:tsk_01MAMD9Y9R18D2TR9KBSC310BN -->

## 2. 讀寫

- [x] 2.1 設定讀寫的失敗測試：在 apps/herd/core/src/project_settings/tests.rs 為設計 D4 寫測試：讀取的欄位和 Desktop 相同、每一種寫入只改該改的鍵並保留註解、設定檔讀不懂時拒絕寫入、哪些 agent 有更新設定的技能、清單外的專案、顯示沒有回傳過的資料夾被拒。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMD9Y9RFJD7VZXE5FGRJ9MS -->
- [x] 2.2 設定讀寫與 command：完成 apps/herd/core/src/project_settings.rs，並在 apps/herd/src-tauri/src/lib.rs 接上 command。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD9Y9R3AMF9T3TSPQ2BRNP -->

## 3. 畫面

- [x] 3.1 進入與六頁：先在 apps/herd/src/__tests__/projectSettings.test.tsx 為需求「打開專案設定」「六頁的內容照 Desktop」寫失敗測試（兩個入口、左欄不變、回到原本的地方、讀不懂的設定檔、寫入失敗），再用設計 D5、D7 完成 apps/herd/src/projectSettings.ts 與 apps/herd/src/views/ProjectSettingsPage.tsx，接上 apps/herd/src/App.tsx、apps/herd/src/views/ProjectView.tsx、apps/herd/src/components/ProjectColumn.tsx 與 apps/herd/src/components/ProjectMenu.tsx。驗證：`npm test -w apps/herd` 的 projectSettings 測試通過 <!-- speclink-task:tsk_01MAMD9Y9RJCQDT68CT29JBVQS -->
- [x] 3.2 沒儲存的修改與請 agent 更新：先為需求「沒有儲存的修改不會不見」「請 agent 更新專案說明」與設計 D4 到 D6 寫失敗測試（點 agent、換專案、結束、六頁之間不問、檔案被別人改變、改到一半時停用、沒有技能），再接上畫面、共用頁面的 `watch` 與 apps/herd/src-tauri/src/quit.rs，文字放進 apps/herd/src/i18n/messages.ts。macOS 的「結束」用隔離的測試 app 實際確認。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMD9Y9RNPMD0YB8QGNRBD20 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對寫入的對象、建立與刪除產出流程的名稱、顯示資料夾的路徑套用 audit 清單，逐項寫進設計的「銳角檢查的結論」；並確認 apps/desktop/src 沒有和 `@speclink/ui` 同名的元件。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD9Y9RW4V3V649BXA7ADBS -->
- [ ] [M] 4.2 兩個 app 對照：在 Desktop 逐頁看過六頁設定，再用 Speclink Herd 改同一個專案的產出規則，並請 agent 更新一次專案說明。驗證：Desktop 的六頁和更新前一樣，編輯器打中文與復原都正常；兩個 app 看到同一份內容；更新前先看到差異 <!-- speclink-task:tsk_01MAMD9Y9RGVY1W0KYSVG3XNVG -->
