## Context

現在有三處各自決定「誰在等」：左欄的圓點與橘色（`apps/herd/src/components/TerminalRow.tsx`）、⌘J（`herdState.ts` 的 `nextWaiting`，只找 `blocked`，依左欄的順序），與 Dock 的數字（`apps/herd/core/src/alerts.rs` 的 `waiting`，只數 `Blocked`）。

看過做完的 agent 之後，核心在那個終端機貼 `flockbell.seen`，值是目前的 `turn`（herdr-core 給的，每一輪工作都不同），圓點因此變灰。這個標籤是 flockbell 公開的約定，意思是「看過」，不是「處理好了」。

`terminal.list` 的每一筆有 `status_ms`（最後一次回報狀態的時間）與 `status.msg`（agent 留的那句話），`hc.rs` 目前沒有讀前者。2026-12-26 以 hc 0.1.23 對 12 個執行中的 agent 查過：每一個都有 `status_ms`，做完的停在做完的那一刻；`msg` 都是一行，最長 92 字，也有空的。

## Goals / Non-Goals

**Goals:**

- 清單、⌘J 與 Dock 用同一份判斷，數字不會不同
- 停下來的 agent 不會因為看過一眼就從眼前消失
- 不離開目前的畫面就能把好幾個 agent 各推一步

**Non-Goals:**

- 不做「做完自動接下一步」
- 不在清單裡回答 agent 的問題或替它允許：要進終端機看過再決定
- 不改系統通知什麼時候跳、寫什麼
- 不改左欄「收起 5 個 · 1 個在等你」的算法
- 不和 flockbell 或 Herdr 共用「處理好了」的記號
- 不做「全部打勾」

## Decisions

### D1 由核心判斷，每一列帶著結果

新的 `apps/herd/core/src/your_turn.rs` 對排好順序的列算出誰輪到使用者，寫進 `Row` 的 `yourTurn`：停下來的時間、那句話與這一輪的 `turn`；不算的沒有這個欄位。Dock 的數字數這個欄位，前端的清單與 ⌘J 也只看它。

放在核心而不是前端：Dock 的數字在視窗關著時也要對，那時沒有前端。統籌者用 `rows.rs` 現有的步驟名稱認（`lead_skill::NAME`），「底下」用排好的層數往上找，和左欄縮排的相同，開它的在別的專案時就不算在底下。

順序由前端排，清單與 ⌘J 共用 `yourTurn.ts` 的同一個函式；核心只需要數量。

### D2 處理好了記成終端機的標籤

標籤是 `speclink-herd.handled`，值是使用者看到的那一輪 `turn`；和目前的 `turn` 相同時不算輪到使用者。agent 開始下一輪後 `turn` 會變，舊的記號自然失效，不必有人去清。標籤由 herdr-core 記著，app 重開也還在。

`turn` 由前端帶過來，核心不自己取目前的：按清單上的下一步之後，agent 可能已經開始下一輪，用目前的會把還沒做完的那一輪也當成處理好。

沒有採用：

- 沿用 `flockbell.seen`：看過就會貼，結論要的正是看過不算
- 記在 app 自己的檔案：終端機結束之後要自己清，編號也可能被新的終端機用到

### D3 清單上的下一步就是終端機卡上方的那一顆

用 `move-herd-next-step-to-terminal-header` 的 `agentStep.ts` 與 `HeaderStep.tsx`，看板用 `App.tsx` 的 `boards`。只有能按的才畫：不能按的原因在清單裡沒有地方寫，進入 agent 就看得到。

送出成功後才貼 `speclink-herd.handled`，貼在清單上的那個 agent，不是收到工作的那一個。貼不上時照打勾的說明，工作已經送出，不撤回。

「剩 2 項要你親自試」用 `packages/ui` 的 `awaitingManualCount`，「已就緒」用 `changeStage`，和看板的欄位相同。看板還沒讀到時寫「做完了」。

### D4 清單開著時不重排

打開的那一刻記下順序，之後只拿掉、不移動，新的接在最後。清單會在使用者要按的時候改變，移動一格就可能替錯的 agent 打勾或送出下一步。打勾也套用 `secondPress.ts` 的做法，連按兩下的第二下不算。

### D5 清單是左欄旁邊的一層

「輪到你」那一列用 `@speclink/ui` 的 `NavItem`，放在標題列與專案清單之間，不跟著捲動。清單用 `hand-herd-push-to-agent` 匯出的 `Popover`，和還沒推送的提交相同：從左欄往右打開、Esc 只關這一層、開著時快捷鍵照現有的規則不作用。

每一項用 `AgentIcon`、`RowName` 與 `Badge`（`code`），和左欄的寫法相同；打勾是 `Button` 的 `icon-sm`。停了多久由前端每分鐘重算一次，只在清單開著時。

沒有採用在主區開一頁：使用者要的是處理完接著回到原本的畫面。

### D6 ⌘J 只換資料來源

`goToWaiting` 改用 D1 的順序，其他規則（有沒儲存的修改先問、展開收起來的、設定頁）都不變。`nextWaiting` 沒有別人用，刪除。

## Implementation Contract

**每一列**：`yourTurn` 是 `{ since, message, turn }`。`since` 是毫秒，沒有 `status_ms` 時是 null；`message` 去掉頭尾空白，超過 500 字截短，沒有時是 null。不算的沒有這個欄位。

**`mark_handled`**

- 收到：終端機編號與 `turn`
- 成功：貼上標籤，那一列在 1 秒內不再有 `yourTurn`
- 不在清單上的專案裡、已經結束：說明它已經結束
- 正在等使用者（`blocked`）：拒絕，不貼
- 沒有連線、核心拒絕：一行原因；前端說明沒有記下來

**Dock**：數量是有 `yourTurn` 的列數；沒有連線、關掉「agent 在等使用者時」、flockbell 正在執行時是 0。設定頁那一個開關的說明改成「跳出系統通知，Dock 圖示也寫出「輪到你」有幾個。」

**清單的順序**：`blocked` 與 `error` 在前，`done` 在後；各自由 `since` 小的開始，沒有 `since` 的在那一段最後，相同時照左欄的順序。

**驗收**

- 同一份狀態，清單的數量、⌘J 走一圈經過的 agent 數與 Dock 的數字相同
- 通知的內容和這個變更之前逐字相同
- 打勾、下一步與進入 agent 都能只用鍵盤做到，螢幕閱讀器念得出每一項是哪個 agent、什麼狀態

**範圍**

- 在範圍內：`apps/herd/core`、`apps/herd/src-tauri` 的一個指令、`apps/herd/src`
- 不在範圍內：`packages/ui`、`integrations/herdr`、flockbell、系統通知的時機

## Risks / Trade-offs

- [第一次用新版時，以前做完、一直開著的 agent 全部列出來] → 正是使用者還沒處理的；打勾或關掉就會消失。做完的排在後面，不會蓋過在等回答的
- [看完覺得沒事的也要多按一次打勾] → 使用者選擇寧可多按一次，也不讓看過卻忘了回答的不見
- [agent 做完之後又回報一次同樣的狀態，停了多久會從頭算] → 只影響順序與那幾個字，不影響在不在清單上
- [統籌者底下做完的沒有列出，但統籌者自己停住了] → 統籌者做完、出錯或在等使用者時會列出
- [那句話裡有不該看到的內容] → 只在 app 裡顯示，左欄本來就會寫同一句；系統通知與 Dock 都沒有
- 跨平台：判斷與標籤在各平台相同；Dock 的數字與 ⌘J 照舊只有 macOS 有

## Open Questions

（無）
