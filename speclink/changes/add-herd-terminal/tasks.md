## 1. 和終端機的串流

- [x] 1.1 串流的失敗測試：在 apps/herd/core/src/stream.rs 的測試模組寫訊框編解碼（八個種類、切成好幾段收到、長度 0、超過 16 MB 時中斷），並以暫存資料夾裡的假 framed 伺服器（`cfg(unix)`）為需求「點 agent 進入它的終端機」與「連線中斷後接回原本的終端機」寫測試：`hello` 帶 `framed: true`、`terminal.attach` 的 `history` 是 2000、輸入依序送達、還額度的數量等於前端回報的數量、三種結束原因、斷線期間的輸入被拒收。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAGSSF3YZJQ8AG9630MCE2B7 -->
- [x] 1.2 串流模組：照設計 D1 與 D2 完成 apps/herd/core/src/stream.rs 與 apps/herd/core/src/hc.rs 的 framed 連線。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGSSF3YBN9XBS32BT6XT3X8 -->
- [x] 1.3 中斷、存圖片與看過的標記：照設計 D7、D9 先寫失敗測試再完成 apps/herd/core/src/link.rs 的三個呼叫（`terminal.interrupt` 的四種結果、`terminal.put` 成功與被拒、`terminal.label` 只送 `flockbell.seen`）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGSSF3YYM727DG2Z94KA337 -->
- [x] 1.4 終端機的 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上十二個 command，位元組經 `Channel` 以原始位元組送出，`open_url` 只接受 `http` 與 `https`（檢查放在 speclink-herd-core 並附測試）。app 自己的 command 不需要在 capabilities 宣告。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAGSSF3Y40RBFH38X7XFBRZT -->

## 2. 按鍵、輸入法與滾輪

- [x] 2.1 按鍵與滾輪的失敗測試：在 apps/herd/src/__tests__/terminalKeys.test.ts 為需求「按鍵和在 Herdr 裡一致」寫編碼表（範例表每一列，分別在沒有延伸模式、kitty 模式、modifyOtherKeys 模式下的位元組；兩個畫面各自的堆疊；攔下的按鍵標記為已處理），為需求「捲動與選取」寫滾輪累計（滿一列送一次、反方向歸零、沒有滑鼠回報時不攔）與像素座標換算。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAGSSF3Y3KXFPZK0GEVYQ0K0 -->
- [x] 2.2 按鍵與滾輪：照設計 D5 與 D6 完成 apps/herd/src/terminal/keys.ts 與 apps/herd/src/terminal/wheel.ts。驗證：`npm test -w apps/herd` 的按鍵與滾輪測試通過 <!-- speclink-task:tsk_01MAGSSF3YHF05JR2RK3YF4G2C -->
- [x] 2.3 輸入法：照設計 D4 先在 apps/herd/src/__tests__/terminalIme.test.ts 為需求「中文輸入法正常運作」的三個情境寫失敗測試（模擬 keyCode 229 後的 input 事件只補送一次、xterm.js 已送出時不重送、選字文字超出右緣時左移、外層被捲動時歸零），再完成 apps/herd/src/terminal/ime.ts。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAGSSF3Y3YYG860433V5HANW -->

## 3. 終端機卡

- [x] 3.1 畫面的失敗測試：在 apps/herd/src/__tests__/terminalView.test.tsx（用真正的 xterm.js，後端以假的 command 取代）為需求「貼上文字與圖片」「以 ⌘ 點開網址」「終端機大小跟著正在操作的視窗」「切換時保留最近的終端機」「看過做完的 agent 時記下來」「終端機配合亮色與深色」的情境寫測試；在 apps/herd/src/__tests__/terminalCard.test.tsx 為「終端機卡上方顯示身分與在做的變更」「中斷 agent」「在 Finder 打開 agent 的資料夾」的情境寫測試，並加 jest-axe 檢查。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAGSSF3YMZ85GDVPK1966RP8 -->
- [x] 3.2 終端機畫面：加入設計 D3 固定版本的 xterm.js 套件與字型，照 D3、D7、D8 完成 apps/herd/src/components/TerminalView.tsx 與 apps/herd/src/terminal/palette.ts（亮色與深色各一組，含傳給 core 的 FACTS）。驗證：`npm test -w apps/herd` 的 terminalView 測試通過；`npm run build -w apps/herd` 通過 <!-- speclink-task:tsk_01MAGSSF3YPTKJXWGHCM50TYW6 -->
- [x] 3.3 終端機卡與切換：照設計 D8、D9、D10 與 `herd-app` 的需求「主區顯示選到的 agent 畫面」完成 apps/herd/src/components/TerminalCard.tsx，接上 apps/herd/src/App.tsx，移除 apps/herd/src/components/LastLines.tsx 與它的測試，保留 core 的讀取函式；文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAGSSF3Y0RBATZSR20NVFBJR -->
- [x] 3.4 縮圖：照設計 D11 先在 apps/herd/src/__tests__/terminalPictures.test.ts 為需求「顯示 agent 畫的縮圖」寫失敗測試（畫在記號的格子上、維持比例、輸出切在任何位置、分段送、改大小、收起再放回、刪除、沒收到圖片時空白、重新接上後還在、拒收檔案路徑與太大的圖片、不結束的指令），再完成 apps/herd/src/terminal/pictures.ts 並接上 apps/herd/src/terminal/session.ts。驗證：`npm test -w apps/herd` 全部通過；在 WKWebView 重播錄下的 Claude Code 輸出，縮圖在外框裡、外框完整 <!-- speclink-task:tsk_01MAHNK5XX46G6HMG6TRPKY2DM -->

## 4. 收尾

- [x] 4.1 以真正的 WebView 確認輸入法事件：在暫存資料夾用 WKWebView 載入建好的前端，送入選字（拼音或注音）與 Shift 加符號的按鍵，記錄 keydown、input、composition 事件的順序，和 2.3 測試假設的順序比對，不同時修正 apps/herd/src/terminal/ime.ts 與測試。驗證：完成說明列出三種輸入的事件順序與比對結果 <!-- speclink-task:tsk_01MAGSSF3YVWWA5G47JCX9VWSS -->
- [x] 4.2 銳角檢查與整體驗證：對訊框長度、終端機輸出觸發的動作、貼上內容、`open_url`、圖片大小與檔名套用 audit 清單，逐項寫進設計的「銳角檢查的結論」。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAGSSF3YPBMFZZHXXKS0DTRG -->
- [ ] [M] 4.3 實際討論一次：在 Speclink Herd 裡用 Claude Code 做一次討論，全程不切到 Herdr；確認注音輸入、Shift 加符號、Shift+Enter 換行、觸控板捲動、貼上截圖都正常。驗證：五項都正常 <!-- speclink-task:tsk_01MAGSSF3YNATBWB1AV7N4A125 -->
- [ ] [M] 4.4 和 Herdr 同時開著：同一個 agent 在兩邊都打開，輪流操作，確認大小跟著正在操作的視窗、文字一致；再輸出十萬行，確認視窗仍可操作。驗證：三項都符合 <!-- speclink-task:tsk_01MAGSSF3YZQJH95P70QY7VA8V -->
