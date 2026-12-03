## 1. Desktop core 與 Tauri 殼

- [ ] 1.1 快照與寫入的失敗測試：在 apps/desktop/core/src/settings.rs 的測試寫出——設定快照帶出 conversation（未寫時為空值、technical、無效字串 casual 原樣帶出）；寫入「技術」新增 conversation: technical；寫入空值移除鍵（含檔案原本明寫 plain）；設成技術後只改 tdd 存檔時 conversation 行逐字元不變。驗證：`cargo test -p speclink-desktop-core settings` 新測試失敗 <!-- speclink-task:tsk_01M8X2MEE8G2NSA43GWZ25NJAT -->
- [ ] 1.2 讀寫路徑：照 D4 資料流沿用產出政策既有的讀寫路徑，讓 speclink-desktop-core 的設定快照與整組政策欄位各多一個 conversation，移除前一個變更「存檔時原樣帶回現值」的做法；apps/desktop/src-tauri/src/lib.rs 的本機與遠端兩個寫入 command 各多一個參數並維持單行委派。驗證：`cargo test -p speclink-desktop-core settings` 通過，`cargo build -p speclink-desktop` 成功 <!-- speclink-task:tsk_01M8X2MEE8Z0J3HK4N4AJMYX7E -->

## 2. 前端

- [ ] 2.1 畫面的失敗測試：在 apps/desktop/src/__tests__/projectSettingsView.test.tsx 寫出「產出政策的對話用語選項」的情境——列的位置在 spec_locale 之後、tdd 之前；zh-TW 與 en 的列標籤與兩個選項；載入對照三列；存檔送出的值（技術送 "technical"、白話送 null）；環境變數不影響下拉；無效值 casual 的標註與提示、改選後消失；設定檔解析失敗時停用；頁標題下的註記含 conversation。同檔更新「產出流程頁」的斷言為三列下拉、三列開關。驗證：`npm test -w apps/desktop` 新測試失敗 <!-- speclink-task:tsk_01M8X2MEE8WKHRV0ZZ9QGJM8A1 -->
- [ ] 2.2 對話用語列：照 D1 列標籤用概念名「對話用語」、D2 兩個選項，白話存成未設定、D3 無效值沿用政策下拉的既有呈現、D5 沿用的共用元件，改 apps/desktop/src/views/project-settings/WorkflowPage.tsx、apps/desktop/src/views/project-settings/useProjectSettings.ts、apps/desktop/src/adapter/workspace.ts 與 apps/desktop/src/i18n/messages.ts（zh-TW 與 en 各補列標籤、兩個選項、列說明、無效值提示）。驗證：`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01M8X2MEE8QQRK1GVMJXCKWA62 -->
- [ ] 2.3 遠端專案：在 apps/desktop/src/__tests__/remoteDataSource.test.ts 與 apps/desktop/src/__tests__/projectSettingsView.test.tsx 先寫失敗測試再實作——遠端快照帶出 conversation、儲存帶 expected revision 並送出所選的值、revision 衝突時對照表含「對話用語」一列且保留使用者的選擇、reader 時下拉停用、離線或認證失效時儲存失敗浮出且不顯示為已儲存。驗證：`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01M8X2MEE84Z5RGJE8TJFGWZ2V -->

## 3. 文件與實測

- [ ] 3.1 設定說明：docs/configuration.md 與 docs/configuration.zh-TW.md 在 conversation 欄位的說明補一句「Desktop 專案設定的產出流程頁、產出政策卡可以改」，並寫明選「白話」等同未設定。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（中英對照、連結檢查、詞彙守門） <!-- speclink-task:tsk_01M8X2MEE81DS18837X79YQBDY -->
- [ ] [M] 3.2 Desktop 實測：在安裝版 Desktop 開一個本機專案的專案設定，把對話用語切到「技術」並儲存，確認 speclink/config.yaml 多了 conversation: technical；切回「白話」並儲存，確認該鍵被移除；切換介面語言確認英文文案。驗證：使用者親自操作並回報結果 <!-- speclink-task:tsk_01M8X2MEE891RE6A2NF5TZ799G -->
