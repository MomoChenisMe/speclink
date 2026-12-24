## 1. 換貼圖的時機

- [x] 1.1 換貼圖的失敗測試：在 apps/herd/src/__tests__/terminalGlyphs.test.ts 用假的終端機與假的 WebGL 外掛（只有設定、同步輸出狀態與兩個貼圖事件），照設計 D1、D2、D3 寫測試：7 頁不換、第 8 頁時全部的終端機在下一個工作一起換；同一頁由好幾個終端機回報只算一次；再滿 8 頁時換回原本的寫法；之後才加入的終端機用目前的寫法；收到合併的事件立刻換；同步輸出途中不換、結束後才換、一直不結束時約 0.3 秒後照樣換；等待期間不重複排；離開的終端機不再被更改；最後一個離開後重新計數。驗證：`npm test -w apps/herd` 的新測試失敗，原因是模組不存在 <!-- speclink-task:tsk_01MAJRK24WD8NAXDFMDE42DQYZ -->
- [x] 1.2 換貼圖的模組：照設計 D1、D2、D3 完成 apps/herd/src/terminal/glyphs.ts，一個函式讓終端機加入共用並回傳離開的函式；檔案開頭照設計 D4 寫明原因、上游的四個修正，以及升級到包含它們的正式版時要刪掉這個檔並重跑 D5 的比對。驗證：`npm test -w apps/herd` 的 terminalGlyphs 測試全部通過 <!-- speclink-task:tsk_01MAJRK24WB59BYREVP415VSK5 -->

## 2. 接上終端機

- [x] 2.1 接法的失敗測試：在 apps/herd/src/__tests__/terminalGpu.test.tsx 以真正的 xterm.js 與假的 WebGL 外掛打開 app 的兩個終端機，為需求「維持文字正確時不影響使用者」寫測試：貼圖到 8 頁時兩個都換，包含沒顯示的那一個；換的前後捲動位置、選取的文字與鍵盤焦點不變，後端沒有收到輸入、回覆或大小改變；關掉其中一個之後再滿 8 頁，另一個照常換、沒有錯誤；其中一個失去顯示卡繪製後不再被更改，另一個照常換。驗證：`npm test -w apps/herd` 的新測試失敗，既有測試仍通過 <!-- speclink-task:tsk_01MAJRK24WX32ZSR978FM81C65 -->
- [x] 2.2 接上終端機：照設計的 Implementation Contract 修改 apps/herd/src/terminal/session.ts，載入 WebGL 外掛後加入共用，失去顯示卡繪製與關掉終端機時先離開；沒有 WebGL2 時維持現在的一般繪製。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act`；`npm run build -w apps/herd` 通過 <!-- speclink-task:tsk_01MAJRK24WFQ4H3TR4SF673HA6 -->

## 3. 收尾

- [x] 3.1 在真正的 WebView 比對文字：照設計 D5 在暫存資料夾做比對程式，在看不見的 WKWebView 裡為需求「長時間使用後文字仍然正確」的三個情境比對，修正前後用同一組種子，至少三組，其中一組保留 8 個終端機；另外量換貼圖時每一格送出前的畫面有沒有空白。各組並行跑，每組一分鐘內結束；不開啟、不關閉使用者的 app。驗證：修正前每一組至少一列畫錯，修正後 0 列、0 次合併、0 格空白，同一組種子跑兩次結果相同；數字補進設計的 Context <!-- speclink-task:tsk_01MAJRK24WAJVKDRSTPKVT41QP -->
- [x] 3.2 排查同類位置：以 `rg -n "WebglAddon|addon-webgl|getContext\(\"webgl" apps packages integrations -g '!**/node_modules/**' -g '!**/dist/**'` 找出所有用顯示卡繪製文字的地方，逐一寫明一併修正或不修的理由。提案時（2026-12-24）只命中 apps/herd/package.json 的相依與 apps/herd/src/terminal/session.ts，apps/desktop、apps/server-web 與 packages/ui 都沒有終端機；apps/herd/src/terminal/pictures.ts 用自己的 2D 畫布畫縮圖，不經過字形貼圖，不必修。驗證：完成說明列出指令的輸出與每一處的結論 <!-- speclink-task:tsk_01MAJRK24WZBT9S8S0TP89MZFV -->
- [x] 3.3 銳角檢查與整體驗證：對 apps/herd/src/terminal/glyphs.ts 的介面套用 audit 清單（忘記離開、重複離開、換到一半有終端機關掉、同步輸出永遠不結束），結論寫進設計「D6：介面誤用時會怎樣」。驗證：`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAJRK24WM29261MQHXE5KZVR -->
