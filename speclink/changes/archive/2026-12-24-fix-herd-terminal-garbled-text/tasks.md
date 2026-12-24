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

## 4. 品質審查後的修正

- [x] 4.1 塞滿的畫面不一再重畫：照設計 D1，在 apps/herd/src/terminal/glyphs.ts 讓換完後第一次重畫用掉的頁不觸發更換，之後再多一頁才換；第一次重畫就合併時不立刻再換，之後有新的輸出才等 2 秒換一次。先在 apps/herd/src/__tests__/terminalGlyphs.test.ts 為需求「維持文字正確時不影響使用者」的情境「畫面上有幾千種字與顏色的組合」與需求「長時間使用後文字仍然正確」的情境「離開塞滿字與顏色的畫面」寫失敗測試：重畫又用掉 9 頁時不再換、再多一頁才換；第一次重畫就合併而沒有新輸出時不再換；之後有輸出時 2 秒後換一次，期間不重複排。驗證：`npm test -w apps/herd` 的新測試先失敗、修正後全部通過 <!-- speclink-task:tsk_01MAKJRQX75T3EGR5E5A3TRV32 -->
- [x] 4.2 更換和重畫在同一格完成：照設計 D3 改寫 apps/herd/src/terminal/glyphs.ts 的更換時間點，拿掉計時器與次數上限；同步輸出的檢查只看正在畫的終端機。測試檔 apps/herd/src/__tests__/terminalGlyphs.test.ts 與 apps/herd/src/__tests__/terminalGpu.test.tsx 改成照新的時間點驗證：該換時等畫完一格，下一格先更換再重畫；排好後開始同步輸出就不換，下次畫完再排；更換前又畫了一次就重新排；沒顯示的終端機正在同步輸出時不受影響；輸出還沒處理完時更換，文字沒有少，程式沒有收到按鍵或大小改變。兩個測試檔的假事件抽到 apps/herd/src/__tests__/fakeEvent.ts；apps/herd/src/terminal/session.ts 裡離開共用的函式改用看得出用途的名稱並直接回傳。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act`；`npm run build -w apps/herd` 通過 <!-- speclink-task:tsk_01MAKJRQX7BBAV8ESATQFND9XR -->
- [x] 4.3 重跑 WebView 比對與整體驗證：照設計 D5 用修正後的程式重跑原本的三組種子（各兩次）、失去 WebGL、捲動與選取，再加上三種同步輸出的時間點與塞滿的畫面。驗證：0 列畫錯、0 格空白，塞滿的畫面沒有新輸出時只換一次、每一格約 17 毫秒，離開後固定文字都正確；數字補進設計的 Context；`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAKJRQX7CQBWZJSVGM7V1ENX -->

## 5. 第二輪品質審查後的修正

- [x] 5.1 很滿的畫面至少間隔 2 秒才換：照設計 D1，在 apps/herd/src/terminal/glyphs.ts 記下換完後第一次重畫用掉的頁數；5 頁以上的，之後用到 8 頁、而且比本身需要的多兩頁以上時，等 2 秒才換，期間不重複排，換過就取消；8 頁以上的，合併也等 2 秒；第一次重畫就合併的，之後有任何輸出也等 2 秒換一次；換過之後沒有新的輸出、選取也沒有改變的，不換。先在 apps/herd/src/__tests__/terminalGlyphs.test.ts 為情境「一直捲動很滿的彩色畫面」「捲動很滿的彩色畫面之後停下來」「離開塞滿字與顏色的畫面」寫失敗測試，每次輸出都真的多用一頁或造成合併；另外涵蓋沒有多用頁的輸出不會換、外掛自己先畫好常用的字也不會換、本身只要 4 頁的畫面照樣下一格就換、停下來後只再換一次、關掉別的終端機不會取消已經排好的更換。驗證：`npm test -w apps/herd` 的新測試先失敗、修正後全部通過 <!-- speclink-task:tsk_01MAKMC8J5BJ942HRMG76CN917 -->
- [x] 5.2 沒有新輸出時的合併也馬上處理：照設計 D1，在 apps/herd/src/terminal/glyphs.ts 收到合併時另外請 xterm.js 再畫一次，讓選取文字造成的合併也會換；照設計 D3，更換前若又在同步輸出，下一格再看，結束後的第一格就先換再畫。apps/herd/src/__tests__/terminalGlyphs.test.ts 的假終端機改成和 xterm.js 一樣，選取造成的重畫不送出 `onRender`，並先寫失敗測試：選取造成合併、之後沒有輸出，三格內換好；同步輸出結束的那一格就先換再畫。apps/herd/src/__tests__/terminalGpu.test.tsx 的「程式連續輸出時換」改成更換的那一格真的還有沒處理完的輸出。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act`；`npm run build -w apps/herd` 通過 <!-- speclink-task:tsk_01MAKMC8J52BVF6Y990NEM56G7 -->
- [x] 5.3 重跑 WebView 比對與整體驗證：照設計 D5 用修正後的程式重跑任務 4.3 的全部項目，再加上一直捲動 3,800、5,500、8,300 種組合的畫面，以及停下來 3 秒後的逐點比對。驗證：0 列畫錯、0 格空白，更新之間只隔 0 到 2 毫秒時也沒有合併；捲動時兩次更換至少間隔 2 秒、每次停頓不超過 0.5 秒；停下來 3 秒後，放得下的畫面沒有字畫錯；數字補進設計的 Context；`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAKMC8J59JYDN03CVXM43RH2 -->

## 6. 第三輪品質審查後的修正

- [x] 6.1 離開很滿的畫面之後，一般文字不再畫錯：照設計 D1，在 apps/herd/src/terminal/glyphs.ts 把 2 秒改成從上一次更換算起，已經滿 2 秒就馬上換；捲動時兩次更換仍至少隔 2 秒。先在 apps/herd/src/__tests__/terminalGlyphs.test.ts 寫失敗測試：離開本身就要 9 頁與 14 頁的畫面 10 秒後，多用兩頁或造成合併，都在三格內換好，之後照一般內容的規則。再照設計 D5 用修正後的程式重跑全部的 WebView 項目，加上「離開 3,400、4,200、5,000、5,600 種組合的畫面 10 秒後快速輸出中文」。驗證：新項目修正前有字畫錯、修正後 0 列；其他項目的結論不變，數字更新進設計的 Context；`npm test -w apps/herd`、`npm run build -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAKTCDZ5PG1BAP6YVEHRJNZS -->
