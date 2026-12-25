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
- [x] [M] 4.2 用幾天看看：清單上放平常的所有專案，用 ⌘K 找 agent、變更、規格與已封存的變更，並用中文輸入法找需求標題。驗證：打字時不卡；選字的 Enter 沒有打開結果；每一種都到得了對的地方。**結果（2026-12-25，由 agent 代測通過，使用者核可）**：這是一次驗完，沒有實際用上幾天。把 main 85137d9b 打包成另一個名稱與識別碼的測試版（後端是 debug 版），設定與家目錄另開、連隔離的 hc 核心，由頁面裡送出點擊與按鍵。清單上有 12 個拋棄式專案、共 3,226 項：這個 repo 規格的副本（560 項）、8 個各 330 項的專案、兩個小專案與一個資料夾不見的；agent 是 3 個真的 Claude Code（停在「信任這個資料夾」的詢問，沒有替它們回答），加一個不用等使用者的替身程式。(1) 速度：第一次按 ⌘K 0.1 秒就能打字，已經讀到的先列出並寫出還在讀哪些，1.5 秒讀完；逐字輸入 39 次，中位數 17 毫秒、最慢 30 毫秒；剛打開、背景重讀時再輸入 40 次，最慢 23 毫秒。展開一組其餘的 1,141 項要 0.15 秒，之後第一次按方向鍵 0.14 秒，再來都在 20 毫秒內。(2) 每一種都打開過：agent、有 agent 在做的變更（靠標籤與靠 worktree 各一個）與討論都進入那個終端機，焦點在裡面；沒有 agent 的變更與討論是整頁詳情，回去是看板；用需求標題「超過上限」找到別的專案的 `api-rate-limit`，左上角回到 `acme-api` 的規格清單；這個 repo 的「列出快捷鍵」找到 `herd-settings`；三個專案的手冊頁與兩個專案的已封存變更都是選到的那一份。搜尋開著時才封存的變更：按 Enter 後說明已經封存，也打得開封存的那一份。資料夾不見的專案寫出原因，其他照常可以找。(3) 終端機打到一半「echo half」時按 ⌘K、輸入、按 Esc，或再按一次 ⌘K、改按左欄的「搜尋」再關閉：焦點都回到終端機，那半句沒有變。專案設定有沒儲存的修改時，打開結果之前先問，選「繼續編輯」時修改還在。(4) 中文輸入法：沒有接手使用者的鍵盤，也沒有開真的輸入法。改用畫面外的真 WebKit 視窗載入同一份打包好的前端（後端是假資料），把輸入法換成替身，事件的順序和 2026-12-23 用真的拼音輸入法錄下的相同（選字的 Enter 先送出文字，再送 keyCode 229 的按鍵）。選字時的 Enter、空白鍵、方向鍵與 Esc 都只作用在選字，沒有打開或關閉搜尋；選完字之後再按 Enter 才打開。同一個視窗也送了真的 ⌘K 按鍵，沒有字送進終端機。**品質關卡修正後重測（同一天）**：用修正後、還沒提交的程式重新打包，同一批專案與同一種做法，agent 換成 3 個替身程式，沒有開真的 Claude Code。Esc、再按 ⌘K 與關閉按鈕之後，焦點都回到終端機；按到對話框的空白處、底色、結果區與搜尋框旁邊，焦點都留在輸入框；打字途中主區換成另一個 agent，焦點沒有離開輸入框，接著打的字也沒有蓋掉前面的；選到的 agent 結束之後按 Enter 沒有反應，再按往下的方向鍵選到補上來的那一個；七種各打開一個，都到得了對的地方；停掉隔離的 hc 核心再打開規格，先說明 hc 沒在執行，啟動之後顯示那一份；逐字輸入 30 次，中位數 17 毫秒、最慢 37 毫秒；中文輸入法與 ⌘K 的測試重跑，結果相同 <!-- speclink-task:tsk_01MAMDC5SZGT8JNR4TZJ2YDSVH -->

## 5. 品質關卡補上的

- [x] 5.1 選取與焦點：先在 apps/herd/src/__tests__/searchDialog.test.tsx 為需求「用鍵盤選並打開」新增的兩個情境與設計 D2、D5、D6 寫失敗測試（選到的那一項不見了、hc 沒有連上、打字時剛開的 agent 出現、按到空白處、主區停在剛剛還沒有 Speclink 的專案），再改 apps/herd/src/components/SearchDialog.tsx、apps/herd/src/terminal/session.ts、apps/herd/src/App.tsx 與 apps/herd/src/views/ProjectView.tsx；清單的樣子抽成 apps/herd/src/components/OptionList.tsx，和 apps/herd/src/components/SkillList.tsx 共用。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MANZAWP972FSVCZB1JPFE6G7 -->
- [x] 5.2 名稱封存過好幾次時取最近的那一份：先在 packages/ui/src/__tests__/archived.test.ts、packages/ui/src/__tests__/promotedDoc.test.tsx 與 apps/herd/src/__tests__/searchDialog.test.tsx 寫失敗測試，再依設計 D6 在 packages/ui/src/archived.ts 新增 `latestArchived`，討論頁、apps/desktop/src/App.tsx 與 apps/herd/src/detail.ts 都改用它。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 與 `npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MANZAWP9CN6R5RWX4G11KCXH -->
- [x] 5.3 規格的順序與需求標題：先在 apps/herd/core/src/search/tests.rs 寫失敗測試（建立的順序和名稱的順序不同、只出現在內文的字不在名單裡），再依設計 D1 讓規格依名稱排序，並改用 crates/engine/speclink-core/src/lifecycle/listing.rs 的 `requirement_names`。驗證：`cargo test -p speclink-core` 與 `cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MANZAWP9Y6EVQDNHA9T4B9TV -->
