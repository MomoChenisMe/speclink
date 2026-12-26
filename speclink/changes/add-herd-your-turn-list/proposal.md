## Why

同時開好幾個 agent 時，使用者要自己在左欄一列一列找哪一個停下來了。在等回答的看得到橘色，做完的只有一個小圓點，看過之後變成灰色，和閒著的分不出來。看了一眼、還沒決定下一步就去忙別的，那個 agent 就一直停在那裡。⌘J 只跳到在等回答的，Dock 的數字也只算在等回答的，做完要接下一步的兩邊都沒有。

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個專案的開發者；情境是好幾個變更同時在實作、審查或討論（`speclink-apply`、`speclink-quality`、`speclink-discuss`），輪流停下來等使用者的時候。

## What Changes

- 左欄最上面多一列「輪到你」，寫出有幾個 agent 要使用者動手；按下打開清單
- 清單收在等允許、回答或登入的，出錯的，以及做完停下來的；閒著的不收。統籌者底下做完的不收，由統籌者接手
- 每一項寫名稱、專案、停了多久、agent 最後那句話與狀態；做完的有下一步可以直接按，和終端機卡上方的是同一顆
- 只是看過不會從清單消失。agent 又開始工作、結束，按了清單上的下一步，或使用者按打勾，才拿掉
- ⌘J 改成照這份清單的順序跳
- Dock 的數字改成這份清單的數量；flockbell 正在執行時照舊不顯示

## Capabilities

### New Capabilities

- `herd-your-turn`: 哪些 agent 輪到使用者動手，以及左欄最上面的清單。最接近的既有規格是 `herd-app` 與 `herd-notifications`：前者的左欄依專案列出 agent、順序不隨狀態改變，後者只管視窗以外的提醒；「輪到誰」同時決定清單、⌘J 與 Dock，三處要用同一份定義

### Modified Capabilities

- `herd-app`: ⌘J 照「輪到你」的順序，不再是左欄由上到下
- `herd-notifications`: Dock 的數字是「輪到你」的數量

## Impact

- Affected specs: herd-your-turn（新增）、herd-app、herd-notifications
- 既有規格掃描：`herd-app` 有三條寫到 ⌘J 的順序（「跳到下一個在等使用者的 agent」「列的順序不隨狀態改變」「換到收起來的終端機時展開」），一起改。`herd-notifications` 的通知時機與內容不變，仍不寫 agent 說的話。`herd-settings` 的兩個通知開關照舊，Dock 的數字仍跟著「agent 在等使用者時」那一個。`herd-terminal` 的「看過做完的 agent 時記下來」只影響圓點的顏色，不影響清單
- 影響 apps/herd 的前端、`speclink-herd-core` 與 apps/herd/src-tauri 的指令接線。不動 Speclink Desktop、`packages/ui`、引擎、CLI、Server、技能與設定欄位
- 相容性：沒有 CLI 指令或 `--json` 輸出改變。Speclink Herd 送給前端的每一列多一個欄位，只有它自己的前端在讀。新的標籤 `speclink-herd.handled` 只有 Speclink Herd 讀寫；從 hc 多讀 `status_ms`，0.1.23 就有，沒有時不寫停了多久
- 需求來自討論 `herd-ui-and-hc-features`。依賴 `move-herd-next-step-to-terminal-header`（下一步那一顆與決定它的函式）、`declutter-herd-agent-header`，以及 `hand-herd-push-to-agent`（匯出浮層元件，兩者都改左欄）
- Affected code:
  - New:
    - apps/herd/core/src/your_turn.rs
    - apps/herd/core/src/your_turn/tests.rs
    - apps/herd/src/yourTurn.ts
    - apps/herd/src/components/YourTurn.tsx
    - apps/herd/src/__tests__/yourTurn.test.tsx
  - Modified:
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/link.rs
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/tests.rs
    - apps/herd/core/src/alerts.rs
    - apps/herd/core/src/alerts/tests.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/App.tsx
    - apps/herd/src/herdState.ts
    - apps/herd/src/work.ts
    - apps/herd/src/components/HeaderStep.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/waiting.test.tsx
  - Removed: （無）
