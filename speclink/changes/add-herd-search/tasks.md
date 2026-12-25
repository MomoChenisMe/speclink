## 1. 名單

- [x] 1.1 名單的失敗測試：在 apps/herd/core/src/search/tests.rs 為設計 D1、D2 寫測試：五種項目的名稱與說明、規格的需求標題、有 worktree 的變更、沒有 Speclink 的專案、資料夾不見、逐一專案送回、檔案沒改時不重新解析、改了之後更新。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMDC5SZP6RAT753252J6ZX3 -->
- [x] 1.2 名單與 command：完成 apps/herd/core/src/search.rs，從 apps/herd/core/src/lib.rs 公開，並在 apps/herd/src-tauri/src/lib.rs 接上 `search_entries`。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMDC5SZZZ75DJJRS2YG2Y3Y -->

## 2. 比對

- [x] 2.1 比對與排序：先在 apps/herd/src/__tests__/search.test.ts 為需求「找得到的內容」「結果的排列」與設計 D3、D4 寫失敗測試（大小寫、兩個詞、需求標題、名稱優先、目前的專案優先、每組 5 項、還沒輸入時列出 agent），並用 3,000 個項目確認需求「專案很多時仍然很快」的時間，再完成 apps/herd/src/search.ts。驗證：`npm test -w apps/herd` 的 search 測試通過 <!-- speclink-task:tsk_01MAMDC5SZPWNA2VCHRKVAKDWB -->

## 3. 畫面

- [x] 3.1 對話框：先在 apps/herd/src/__tests__/searchDialog.test.tsx 為需求「打開搜尋」與設計 D5 寫失敗測試（⌘K 開與關、焦點回到原處、在終端機裡不送出、輸入法選字、其他對話框開著時、分批到達時選擇不變、讀不到的專案、jest-axe），再完成 apps/herd/src/components/SearchDialog.tsx，並接上 apps/herd/src/shortcuts.ts 與 apps/herd/src/components/ProjectColumn.tsx；需求「列出快捷鍵」多列 ⌘K（apps/herd/src/__tests__/settings.test.tsx）。驗證：`npm test -w apps/herd` 的 searchDialog 與 settings 測試通過 <!-- speclink-task:tsk_01MAMDC5SZY4JWA02YH4JFDXTW -->
- [x] 3.2 打開選到的：先為需求「用鍵盤選並打開」與設計 D6 寫失敗測試（六種項目各到哪裡、換專案後的返回、剛被封存），再接上 apps/herd/src/App.tsx，文字放進 apps/herd/src/i18n/messages.ts；需求「詳情的內容照 Desktop」的已經封存多一個打開封存那一份的按鈕（apps/herd/src/views/DetailPage.tsx）。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMDC5SZJ52NQ98JQQ1R0P94 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對名單的讀取範圍、結果裡由專案檔案來的文字、打開時的對象套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMDC5SZRBT96N0WMECH6S07 -->
- [ ] [M] 4.2 用幾天看看：清單上放平常的所有專案，用 ⌘K 找 agent、變更、規格與已封存的變更，並用中文輸入法找需求標題。驗證：打字時不卡；選字的 Enter 沒有打開結果；每一種都到得了對的地方 <!-- speclink-task:tsk_01MAMDC5SZGT8JNR4TZJ2YDSVH -->
