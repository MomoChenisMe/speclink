## 1. 核心：誰輪到使用者

- [ ] 1.1 判斷的失敗測試：在 `apps/herd/core/src/your_turn/tests.rs` 為「哪些 agent 輪到使用者」的表格每一格寫測試（一般的與統籌者底下兩層的、統籌者自己、統籌者結束之後、開它的在別的專案），以及標籤 `speclink-herd.handled` 和 `turn` 相同與不同時的結果；`apps/herd/core/src/rows/tests.rs` 檢查讀 `status_ms`、那句話去掉空白與截到 500 字、沒有時是 null；`apps/herd/core/src/tests.rs` 斷言送給前端的欄位。驗證：`cargo test -p speclink-herd-core your_turn` 失敗，原因是還沒有這個判斷 <!-- speclink-task:tsk_01MASADG5TV1G0NWYEG5W8YNHC -->
- [ ] 1.2 判斷與欄位：照 design 的「D1 由核心判斷，每一列帶著結果」。位置：`apps/herd/core/src/your_turn.rs`、`apps/herd/core/src/hc.rs`、`apps/herd/core/src/rows.rs`、`apps/herd/core/src/lib.rs`。驗證：1.1 的測試與 `cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MASADG5T0TQK2PDKHVAYVA24 -->
- [ ] 1.3 記下處理好了：先在 `apps/herd/core/src/tests.rs` 寫失敗測試（做完的與出錯的貼得上、在等使用者的拒絕、已經結束的說明原因、帶來的 `turn` 已經過了也照原樣貼、其他標籤不變），再照 design 的「D2 處理好了記成終端機的標籤」加上 `mark_handled`。位置：`apps/herd/core/src/link.rs`、`apps/herd/core/src/lib.rs`、`apps/herd/src-tauri/src/lib.rs`。驗證：`cargo test -p speclink-herd-core` 通過，`apps/herd/src-tauri` 的 `cargo check` 通過 <!-- speclink-task:tsk_01MASADG5TVAZQR1ANWNPNSZDK -->
- [ ] 1.4 Dock 的數字：先把 `apps/herd/core/src/alerts/tests.rs` 裡「Dock 圖示寫出幾個在等」的測試改成數輪到使用者的（做完的算、統籌者底下做完的不算、打過勾的不算、flockbell 執行與關掉開關時是 0），再改 `apps/herd/core/src/alerts.rs` 的 `waiting`。驗證：`cargo test -p speclink-herd-core alerts` 通過，通知內容與時機的既有測試一條都沒有改 <!-- speclink-task:tsk_01MASADG5TPV1B1RNAY5QZRVP0 -->

## 2. 前端：清單與 ⌘J

- [ ] 2.1 清單的失敗測試：在 `apps/herd/src/__tests__/yourTurn.test.tsx` 為「左欄最上面寫出輪到你」的三個情境、「輪到你的清單」的六個情境與「處理好才從清單消失」的七個情境寫測試，包含停了多久的四種寫法、狀態的五種寫法、開著時不重排、連按兩下打勾只算一次、只用鍵盤，與無障礙檢查。驗證：`npm test -w apps/herd -- yourTurn` 失敗，原因是左欄沒有「輪到你」 <!-- speclink-task:tsk_01MASADG5TGG1XCFXEQDKF00KP -->
- [ ] 2.2 那一列與清單：照 design 的「D4 清單開著時不重排」與「D5 清單是左欄旁邊的一層」。位置：`apps/herd/src/yourTurn.ts`、`apps/herd/src/components/YourTurn.tsx`、`apps/herd/src/components/ProjectColumn.tsx`、`apps/herd/src/herdState.ts`、`apps/herd/src/i18n/messages.ts`、`apps/herd/src/App.tsx`。驗證：2.1 裡和下一步無關的測試通過，`npm test -w apps/herd -- projectColumn` 通過 <!-- speclink-task:tsk_01MASADG5TXMQAATAXPKQMN347 -->
- [ ] 2.3 清單上的下一步：照 design 的「D3 清單上的下一步就是終端機卡上方的那一顆」，送出成功才記成處理好。位置：`apps/herd/src/components/YourTurn.tsx`、`apps/herd/src/components/HeaderStep.tsx`、`apps/herd/src/work.ts`。驗證：`npm test -w apps/herd -- yourTurn headerStep startWork` 全部通過，測試斷言清單與終端機卡上方送出的內容相同 <!-- speclink-task:tsk_01MASADG5TH62ANHSMEK3TCD5R -->
- [ ] 2.4 ⌘J：先把 `apps/herd/src/__tests__/waiting.test.tsx` 改成「跳到下一個在等使用者的 agent」的新順序，並為「換到收起來的終端機時展開」與「列的順序不隨狀態改變」保留展開、設定頁與左欄不跳動的測試，再照 design 的「D6 ⌘J 只換資料來源」改。位置：`apps/herd/src/App.tsx`、`apps/herd/src/herdState.ts`、`apps/herd/src/yourTurn.ts`。驗證：`npm test -w apps/herd -- waiting shortcuts projectColumn` 全部通過，`nextWaiting` 已經沒有人用並刪除 <!-- speclink-task:tsk_01MASADG5T0ZZQCV7432KHJM19 -->

## 3. 收尾

- [ ] 3.1 整體驗證：排查還有哪些地方自己判斷「誰在等」或寫著「幾個在等」（`apps/herd/src`、`apps/herd/core/src`、設定頁的說明），除了左欄的圓點、「收起 5 個」與卡片挑哪一個以外都改用同一份；依 audit 檢查清單確認送來的 `turn` 與編號都檢查過、記不下來都有說明，系統通知裡沒有 agent 說的話。驗證：`cargo test -p speclink-herd-core`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過，型別檢查沒有多出新的錯誤，`git status` 只列出 `apps/herd` 與這個變更的文件 <!-- speclink-task:tsk_01MASADG5TKPXQBEWW47DY7Y2E -->
- [ ] [M] 3.2 用真的 agent 走一次：安裝新版的 Speclink Herd 並先結束 flockbell，讓三個 agent 分別做完、問你問題與閒著。看左欄的「輪到你」與 Dock 的數字，打開清單按一次下一步、打勾一個、進入一個，再按幾次 ⌘J，最後結束 app 再打開。驗證：數字都是 2，閒著的沒有列出；看過沒有處理的還在清單上；打過勾的重開之後沒有回來；⌘J 的順序和清單相同 <!-- speclink-task:tsk_01MASADG5TJR1MPXRT06K3D6Q4 -->
