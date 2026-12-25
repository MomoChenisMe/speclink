## 1. 共用元件

- [x] 1.1 手冊與規格的新位置：先在 packages/ui/src/__tests__/manualPage.test.tsx 與 packages/ui/src/__tests__/specDetailPage.test.tsx 為設計 D4、D5 寫失敗測試（過期提示框的動作、沒有手冊時的動作、規格與手冊的一欄版面、都沒給時不變），並為設計 D3 在 specDetailPage.test.tsx 與 packages/ui/src/__tests__/archivedDetailPage.test.tsx 寫讀不到時說明原因的失敗測試，再修改 packages/ui/src/components/ManualPage.tsx、packages/ui/src/components/SpecDetailPage.tsx 與 packages/ui/src/components/ArchivedDetailPage.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD5T1KNR8KJV8G486ZZ65C -->

## 2. 讀取

- [x] 2.1 讀取的失敗測試：在 apps/herd/core/src/library/tests.rs 為設計 D2 寫測試：七種讀取的欄位和 Desktop 相同、清單外的專案與含路徑分隔的名稱被拒、沒有手冊、已封存的討論、三種新的文件位置、檔案在但讀不到時是錯誤。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMD5T1KS9PHW50Q1HGKAE15 -->
- [x] 2.2 讀取與 command：完成 apps/herd/core/src/library.rs，擴充 apps/herd/core/src/detail.rs 的文件位置，並在 apps/herd/src-tauri/src/lib.rs 接上 command。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD5T1K8ZGG9KYNVQNHPEFZ -->

## 3. 畫面

- [x] 3.1 四頁導覽：先在 apps/herd/src/__tests__/documentPages.test.tsx 為需求「專案主區的四頁」與設計 D1 寫失敗測試（順序與圖示、捲動與搜尋保留、點專案名稱回到變更、沒有 Speclink 的專案沒有四頁、沒打開過的不讀取），再完成 apps/herd/src/components/ProjectTabs.tsx 並接上 apps/herd/src/App.tsx 與 apps/herd/src/views/BoardView.tsx。驗證：`npm test -w apps/herd` 的 documentPages 測試通過 <!-- speclink-task:tsk_01MAMD5T1K8CVJC88NXC4QTX3T -->
- [x] 3.2 三頁與連結：先為需求「三頁的內容照 Desktop」「從文件連到相關的內容」「回到原本的地方」與設計 D3 寫失敗測試（剛封存的出現在最上面、讀不到一份、清單讀不到可以重試、一路點過去再回來、左上角寫出會回到哪一頁、沒有寫入動作），再用設計 D7 列出的元件完成 apps/herd/src/library.ts、apps/herd/src/views/SpecsPage.tsx、apps/herd/src/views/ManualView.tsx 與 apps/herd/src/views/ArchivedPage.tsx，並讓 apps/herd/src/views/ChangePage.tsx 連到規格、已經封存的來源討論打得開。驗證：`npm test -w apps/herd` 的 documentPages 測試通過 <!-- speclink-task:tsk_01MAMD5T1KZ859JEVNBGCV7M11 -->
- [x] 3.3 重生手冊：先為需求「請 agent 重生過期的手冊」寫失敗測試（指令的範圍是那一頁、停用與恢復、寫好後消失、沒有技能的說明、沒有手冊時產生），再擴充 apps/herd/src/work.ts、完成 apps/herd/src/components/WriteManual.tsx 並接上提示框。驗證：`npm test -w apps/herd` 的 documentPages 測試通過 <!-- speclink-task:tsk_01MAMD5T1KJY1KAKKPPBJ74A8E -->
- [x] 3.4 右欄的查詢：先在 apps/herd/src/__tests__/lookupPanel.test.tsx 為需求「在右欄查規格和手冊」寫失敗測試（搜尋、沒有符合、回到原本的文件、每個 agent 各記一份、選取的文字可以交給 agent、終端機沒有重新掛載），再完成 apps/herd/src/components/LookupPanel.tsx 並接上 apps/herd/src/components/SideDetail.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMD5T1KH3DC327NBVRDMJ2K -->
- [x] 3.5 「交給 agent」捲到看不見時收起來：先在 apps/herd/src/__tests__/sendSelection.test.tsx 為需求「把選到的文字交給 agent」與設計 D6 寫失敗測試（往上與往下捲到看不見、捲回來再出現、只剩一部分看得見、不蓋住文件清單），再修改 apps/herd/src/components/SendSelection.tsx。驗證：`npm test -w apps/herd` 的 sendSelection 測試通過 <!-- speclink-task:tsk_01MANK7HZ96KSFYFPT8T682FR8 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對七個讀取 command 的名稱檢查、重生指令裡的頁面檔名、手冊與規格內容的顯示套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD5T1KW2RC2VT2G5XPQRHD -->
- [ ] [M] 4.2 查一次資料：在 agent 問問題時用「查規格和手冊」找一份規格，把其中一段交給它，再到「手冊」重生一頁過期的內容。驗證：終端機輸入到一半的文字沒有消失；三頁和 Desktop 的內容相同；重生後提示框消失，沒有改到別頁 <!-- speclink-task:tsk_01MAMD5T1KEWC25C0DVWYRMH3Q -->
