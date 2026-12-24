## 1. 搬到共用套件

- [x] 1.1 編輯器與型別：照設計 D1、D2 把 apps/desktop/src/components/CodeEditor.tsx 與測試、apps/desktop/src/builtinTools.ts 與設定的型別移到 packages/ui/src/project-settings，五個編輯器套件的相依從 apps/desktop/package.json 移到 packages/ui/package.json，Desktop 改用新的位置。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過，`npm ls @codemirror/state` 只有一個版本 <!-- speclink-task:tsk_01MAMD9Y9RXTANBHY7J6TA6KTB -->
- [x] 1.2 六頁與狀態：把 apps/desktop/src/views/ProjectSettingsView.tsx 與 apps/desktop/src/views/project-settings 的檔案連同測試移到 packages/ui/src/project-settings，內容只改引用；六頁的清單移到 packages/ui/src/project-settings/categories.ts，apps/desktop/src/components/ProjectSettingsColumn.tsx 連同測試也移過去。驗證：搬過去的測試在 `npm test -w packages/ui` 全部通過，`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD9Y9RWG3WNMRHWGME642N -->
- [x] 1.3 字典與建置：照設計 D3 把設定頁用到的鍵移到 packages/ui/src/i18n.tsx。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop` 通過，`npm run build -w apps/desktop` 與 `npm run build -w apps/server-web` 成功，server-web 的產出不含 `codemirror` <!-- speclink-task:tsk_01MAMD9Y9R18D2TR9KBSC310BN -->

## 2. 讀寫

- [x] 2.1 設定讀寫的失敗測試：在 apps/herd/core/src/project_settings/tests.rs 為設計 D4 寫測試：讀取的欄位和 Desktop 相同、每一種寫入只改該改的鍵並保留註解、設定檔讀不懂時拒絕寫入、哪些 agent 有更新設定的技能、清單外的專案、顯示沒有回傳過的資料夾被拒。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMD9Y9RFJD7VZXE5FGRJ9MS -->
- [x] 2.2 設定讀寫與 command：完成 apps/herd/core/src/project_settings.rs，並在 apps/herd/src-tauri/src/lib.rs 接上 command。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD9Y9R3AMF9T3TSPQ2BRNP -->

## 3. 畫面

- [x] 3.1 進入與六頁：先在 apps/herd/src/__tests__/projectSettings.test.tsx 為需求「打開專案設定」「六頁的內容照 Desktop」與 `herd-app` 的「每個專案只有一個選單」、`herd-settings` 的「從左欄下方打開設定」寫失敗測試（兩個入口、左欄不變、回到原本的地方、Esc、讀不懂的設定檔、寫入失敗、開工時發現沒有技能），再用設計 D5、D7 完成 apps/herd/src/projectSettings.ts 與 apps/herd/src/views/ProjectSettingsPage.tsx，接上 apps/herd/src/App.tsx、apps/herd/src/views/ProjectView.tsx、apps/herd/src/components/ProjectColumn.tsx 與 apps/herd/src/components/ProjectMenu.tsx。驗證：`npm test -w apps/herd` 的 projectSettings 測試通過 <!-- speclink-task:tsk_01MAMD9Y9RJCQDT68CT29JBVQS -->
- [x] 3.2 沒儲存的修改與請 agent 更新：先為需求「沒有儲存的修改不會不見」「請 agent 更新專案說明」與設計 D4 到 D6 寫失敗測試（點 agent、換專案、結束、六頁之間不問、檔案被別人改變、改到一半時停用、沒有技能），再接上畫面、共用頁面的 `watch` 與 apps/herd/src-tauri/src/quit.rs，文字放進 apps/herd/src/i18n/messages.ts。macOS 的「結束」用隔離的測試 app 實際確認。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act`。實測（2026-12-25，自己打包的測試版、另開的家目錄、隔離的 hc 核心）：對 app 送系統的結束要求（Dock 的「結束」走同一條；選單的「結束」與 ⌘Q 由同一段程式攔下）：有沒儲存的修改時沒有結束，先問；選「繼續編輯」內容還在；選「捨棄」後才結束，設定檔一個位元組都沒變；沒有修改時直接結束。沒有真的按過 ⌘Q、選單與 Dock，也沒有測登出、關機、Windows 與 Linux <!-- speclink-task:tsk_01MAMD9Y9RNPMD0YB8QGNRBD20 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對寫入的對象、建立與刪除產出流程的名稱、顯示資料夾的路徑套用 audit 清單，逐項寫進設計的「銳角檢查的結論」；並確認 apps/desktop/src 沒有和 `@speclink/ui` 同名的元件。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD9Y9RW4V3V649BXA7ADBS -->
- [x] [M] 4.2 兩個 app 對照：在 Desktop 逐頁看過六頁設定，再用 Speclink Herd 改同一個專案的產出規則，並請 agent 更新一次專案說明。驗證：Desktop 的六頁和更新前一樣，編輯器打中文與復原都正常；兩個 app 看到同一份內容；更新前先看到差異。實測（2026-12-25）：Herd 與 Desktop 都用自己打包的測試版（另外的識別碼、另開的家目錄），Herd 連隔離的 hc 核心，專案是拋棄式的 git 專案，按鈕由注入頁面的程式按。Desktop 用合併前（59f3433b）與合併後的前端各包一份、同時開同一個專案：六頁加上專案說明、產出規則、審查規則、子代理模型的編輯狀態，每個元素的結構、文字、位置與樣式全部相同，深色也抽了三頁；故意改一處內距時比對抓得到。打中文是在看不見的視窗裡跑同一份 Desktop 前端與它的真後端，用系統的輸入法介面送注音的選字過程：選字中、選定、取消、Enter、⌘Z 一路退回原文、⌘⇧Z 重做都對，合併前後逐步相同，⌘S 只改專案說明；沒有開真的注音輸入法，也沒有看候選字視窗的位置。在 Herd 替 tasks 加一條規則後，重新進入 Desktop 的專案設定就看得到，兩個 app 的六頁文字相同；Desktop 開著同一頁時不會自己換，和合併前一樣。「請 agent 更新」開了真的 Claude Code（Sonnet）並送出 `/speclink-config 只更新專案說明`：它先列出加與刪的每一行並問要不要寫入，這時設定檔一個位元組都沒變；同意後約 0.5 秒，Herd 開著的專案說明換成新的。有沒儲存的修改時，「請 agent 更新」停用；⌘, 先問，選「繼續編輯」內容還在，選「捨棄」後沒有寫進檔案 <!-- speclink-task:tsk_01MAMD9Y9RGVY1W0KYSVG3XNVG -->
