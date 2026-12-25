## 1. 共用元件

- [x] 1.1 一欄版面的失敗測試：在 packages/ui/src/__tests__/detailColumn.test.tsx 為設計 D1 與需求「一欄的排法」寫測試：文件清單橫排、沒有外框與身分區、數字格只在任務與品質、批次動作在「⋯」、兩種版面的內容相同、沒有給 `layout` 時和以前相同、`tab` 可以由外面指定。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAMD3AT8VKEAJ48Y0N1TJNM3 -->
- [x] 1.2 一欄版面：修改 packages/ui/src/components/DetailShell.tsx、packages/ui/src/components/ChangeDetailPage.tsx 與 packages/ui/src/components/DiscussionDetailPage.tsx，並為 `TabsList` 加上 `strip` 樣式。驗證：`npm test -w packages/ui` 的 detailColumn 測試與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD3AT844N8FNPRS3DMB56J -->
- [x] 1.3 任務的收合與標記：先在 packages/ui/src/__tests__/taskList.test.tsx 為設計 D2 寫失敗測試（做完的群組收成一行、打開後記住、標籤在指定的那一列、都沒給時不變），再修改 packages/ui/src/components/TaskList.tsx。驗證：`npm test -w packages/ui` 通過 <!-- speclink-task:tsk_01MAMD3AT8D6JB2934DPA33GQY -->
- [x] 1.4 品質合成一頁：先在 packages/ui/src/__tests__/qualityDoc.test.tsx 為需求「品質關卡合成一頁」與設計 D3 寫失敗測試（兩站排序、只有一站、都沒有、較早的輪次、已接受的發現），再完成 packages/ui/src/components/QualityDoc.tsx，發現卡從 packages/ui/src/components/TicketView.tsx 拆出共用。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD3AT8DSH61MVHQ476PMT4 -->

## 2. 右欄

- [x] 2.1 出現與寬度：先在 apps/herd/src/__tests__/sideDetail.test.tsx 為需求「終端機旁邊顯示正在做的變更或討論」「視窗太窄時收起右欄」與設計 D4 寫失敗測試（沒有標籤、換標籤、已封存、放不下、自己收起、終端機沒有重新掛載），再完成 apps/herd/src/components/SideDetail.tsx 並接上 apps/herd/src/App.tsx 與 apps/herd/src/components/TerminalCard.tsx。驗證：`npm test -w apps/herd` 的 sideDetail 測試通過 <!-- speclink-task:tsk_01MAMD3AT8Q72YN2E8J3JA70B7 -->
- [x] 2.2 內容：先為需求「任務頁標出正在做的那一項」「討論的右欄」寫失敗測試（標記移動、等使用者時沒有、手動提示的時機、還沒有記錄、最新一輪在前），再擴充 apps/herd/src/detail.ts。驗證：`npm test -w apps/herd` 的 sideDetail 測試通過 <!-- speclink-task:tsk_01MAMD3AT8DF951GEXZRN4DC6K -->
- [x] 2.3 最下面的一列與放大：先為需求「最下面寫出做完接什麼」「放大成整頁再縮回來」與設計 D5、D6 寫失敗測試（停用的原因、和卡片同一顆、放大停在同一份、縮回後的焦點），再完成 apps/herd/src/components/WorkBar.tsx 並擴充 apps/herd/src/work.ts。驗證：`npm test -w apps/herd` 的 sideDetail 測試通過 <!-- speclink-task:tsk_01MAMD3AT84WP1MY9DXJ5DDE4R -->
- [x] 2.4 交給 agent：先在 apps/herd/src/__tests__/sendSelection.test.tsx 為需求「把選到的文字交給 agent」與設計 D7 寫失敗測試（格式、不送出、等使用者時、重新連線時、4,000 個字、控制字元），再完成 apps/herd/src/components/SendSelection.tsx 並擴充 apps/herd/src/terminal/session.ts 與 apps/herd/src/terminal/paste.ts，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMD3AT81QGPT0NTS0XT0YGS -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對貼進終端機的文字、右欄顯示的專案內容與設計 D8 的新樣式套用 audit 清單，逐項寫下結論。驗證：`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD3AT8N05564NAVQVECMK4 -->
- [ ] [M] 3.2 和 agent 走一次品質關卡：對一個做完的變更跑品質關卡，看著右欄的發現在終端機回答，中間選一段文字交給 agent，並放大再縮回來。驗證：右欄的顏色、字體與元件和 Desktop 相同，不覺得擠；發現自動出現；中文輸入法打字時換標籤不中斷；文字沒有自己送出 <!-- speclink-task:tsk_01MAMD3AT8AWT1BF2PGG61S4A0 -->
