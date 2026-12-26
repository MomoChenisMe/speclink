## Context

Speclink Herd 的看板、路線圖、手動驗收與搜尋，點變更或討論時用同一個規則：有 agent 在做就進入它的終端機，沒有才打開整頁詳情。這條規則在 `apps/herd/src/views/BoardView.tsx` 的 `enter`，搜尋另有一份在 `apps/herd/src/App.tsx` 的 `openFound`。終端機右邊的看板清單（`SideBoard.tsx`）與 Speclink Desktop 則是點卡片看內容。

agent 在做什麼，由終端機的標籤決定。從討論寫提案時，`speclink new change --from-discussion` 會同時貼上 `speclink.change` 與 `speclink.discussion`，每寫一刀就換成那一刀的變更。左欄的名稱由後端的 `rows::row` 只看標籤產生，變更優先，所以寫完前幾刀停下來的 agent 顯示成最後寫的那個變更。看板的規則則早就把這種 agent 從變更卡排除、留在討論卡（`integrations/herdr/mods/speclink/model.js` 的 `doneProposing`），兩邊不一致。

討論還剩哪些刀，由引擎的 plan 算出，`speclink-desktop-core` 的 `query::list_changes_at` 以 `unpromotedCuts` 回傳。後端已經有一條執行緒為每個「有 agent 標記變更或討論」的專案監看檔案，並為其中有 agent 標記變更的呼叫它（`apps/herd/core/src/flockbell.rs` 的 `keep_sharing`）。

「變更」頁標題下原本有一行說明點卡片會到哪裡，專案主區改版時已經拿掉，這次沒有文字要改。

## Goals / Non-Goals

**Goals:**

- 點變更或討論只有一種結果：打開整頁詳情。進入終端機一律點 agent
- 寫完提案停下來、討論還有刀沒轉出的 agent，名稱、第二行、右欄、通知、技能跳窗與 flockbell 都說它在做那場討論
- 「算在誰身上」只判斷一次，其他地方拿結果用

**Non-Goals:**

- 不改標籤怎麼貼（`speclink` CLI 的 `terminal_report.rs` 與 Herdr 的 hook），也不改規則檔
- 不改 Herdr 的面板；它的討論列與變更列維持現在的樣子
- 不改終端機右邊看板清單的點法，它已經是這樣
- 不改「誰會收到下一步」與卡片上列出哪些 agent 的規則。算在討論上的 agent 沒有變更可看，所以照「沒有變更標籤」那一條走：工作資料夾在某個變更的 worktree 裡時，會列在那張變更卡上，也可能收到它的下一步，和只標記討論的 agent 相同。為它另外排除，前端就要再判斷一次算在誰身上
- 不在卡片上另加「進入」按鈕：agent 那一列本身就是按鈕，右邊已經有三個小按鈕
- 不依 agent 的狀態決定點卡片到哪裡：同一張卡片會有兩種結果
- 寫提案的途中不顯示討論的名稱：會看不出正在寫哪一刀
- 技能是 `speclink-commit` 時不算在討論上：使用者另外下了指令，標籤照那個指令走

## Decisions

### D1 點變更或討論一律打開整頁詳情，由看板頁的兩個函式負責

`BoardView.tsx` 的 `openChange` 與 `openDiscussion` 直接打開詳情，拿掉 `enter`。看板的卡片、路線圖的列與討論名稱、手動驗收的變更名稱都已經接這兩個函式，不必各改各的。搜尋跨專案，走 `App.tsx` 的 `openFound`：除了 agent 之外，每一種都打開那一份內容。

搜尋的項目帶著變更的 worktree 路徑，只是為了找出誰在做它；不再需要，從 `apps/herd/core/src/search.rs` 的 `Entry` 與 `apps/herd/src/search.ts` 一起拿掉。

沿用既有元件：`ChangeCard`、`DiscussionCard`、`RoadmapView`（`@speclink/ui`），`AgentLine`、`AgentChip` 與詳情頁的 `AgentButton`。沒有新元件，也不需要新的變體。

沒有採用：只改看板。同一個變更從不同地方點會到不同畫面。

### D2 「算在討論上」在後端算一次，寫進左欄的那一列

`speclink-herd-core` 的 `Row` 多留一份標籤的原樣（不序列化），`work` 與 `name` 是算過的結果。送出狀態的 `Herd::show` 對每一列重算：條件成立時，`work.change` 與 `work.focus` 是空的，`name` 是討論；不成立時照標籤。每次都從原樣算起，所以重複執行結果相同，剩下的刀歸零時也換得回來。

`focus` 也要清掉：看板把「沒有變更標籤、最後碰過這個變更」的 agent 列在變更卡上，留著的話它會跑到最後寫的那張變更卡。

離開專案資料夾的 agent，`work` 原本就是空的，留的那一份也是空的，條件不會成立，名稱照舊。一般終端機不看標籤，跳過。

前端、系統通知（`apps/herd/src-tauri/src/alerts.rs`）與 flockbell 都拿這一列用，所以左欄、終端機卡、右欄、技能跳窗與通知不必各自改。Tauri 的指令不增加也不加判斷。

沒有採用：

- 在前端判斷 — 通知的標題在後端產生，會和左欄不同名
- 只在列上多放一個旗標，由每個使用的地方自己換 — 漏一處就又不一致
- 改貼標籤的地方，寫完就把變更的標籤拿掉 — 貼的時候不知道 agent 停下來了沒，而且刀都轉出之後就找不回變更

### D3 還剩哪些刀，由已經在監看專案的執行緒讀

`keep_sharing` 每次重讀時，把 `list_changes_at` 的 `unpromotedCuts` 裡有哪些討論記進 `Data`，不同才呼叫 `show_again`。原本只有「有 agent 標記變更」的專案才讀，現在監看的專案都讀，包含只有 agent 標記討論的：它寫出第一個變更之前就要知道還剩哪些刀。

和核心斷線時，左欄是空的，看不出哪些專案有 agent。這時繼續監看並重讀斷線前的那些專案，讀檔不需要核心。接回來的第一份狀態馬上要用到，系統通知就是照那一份發的，發出去改不回來；斷線期間不論是寫好一部分，還是連最後一刀都寫完了，都要是對的。

連著的時候，沒有 agent 標記變更或討論的專案不監看，留著上一次讀到的，從清單移出才丟掉。agent 離開專案資料夾一下子又回來時，馬上就有得用；離開期間那場討論的刀剛好都轉出的話，第一份會是舊的，重讀之後就換掉。

沒有採用：在 `Herd::update` 裡讀。它在每個 hc 事件之後都會跑，不能每次都算一次 plan。

### D4 停下來的寫提案，在前端有兩處文字跟著換

- `rowProgress`：技能是寫提案、只有討論時，還在寫的畫燈泡，停下來（閒著或做完）的畫討論的圖示與回合數
- `nextAfter`：技能是寫提案、對象是討論、它停下來而且討論還有「寫提案」這一步時，回傳寫提案；其他寫提案的情況維持「開工」

### D5 拿掉「看整頁詳情」與因此沒用的程式

卡片「⋯」不再放這一項，`CardMenu.tsx` 的 `DetailItem` 與介面字典的 `detail.see` 一起刪除。`toEnter` 不再決定進入誰，只剩兩個用途：路線圖第二行寫誰、「⋯」的項目併進哪一列。名稱與註解改成說它挑出的是哪一個（在等使用者的，否則最早開的）。

## Implementation Contract

**行為**

- 看板的變更卡與討論卡、路線圖的列與討論名稱、手動驗收的變更名稱、搜尋的變更與討論：點了之後主區是整頁詳情，不開任何終端機
- 看板卡片下方 agent 的那一列、路線圖與手動驗收的 agent 按鈕、整頁詳情的 agent 按鈕、搜尋的 agent：點了進入那個終端機，和現在相同
- 卡片的「⋯」與併進 agent 的「⋯」都沒有「看整頁詳情」；其他項目、順序與分隔線不變，最下面沒有多一條線
- 手動驗收的變更名稱，滑鼠提示一律是「打開這個變更」加名稱

**「算在討論上」**：四個條件都成立時成立——`speclink.change` 與 `speclink.discussion` 都有值；`speclink.skill` 是 `speclink-propose`；狀態是 `idle` 或 `done`；那場討論在專案的 `unpromotedCuts` 裡。成立時送給前端的那一列：

| 欄位 | 值 |
| --- | --- |
| `name` | `{ kind: "speclink", text: <討論> }` |
| `work.change` | `null` |
| `work.focus` | `null` |
| `work.discussion`、`work.skill`、`work.check` | 照標籤 |

狀態的 JSON 沒有新增欄位。搜尋項目的 JSON 少了 `worktree`，只有這個 app 自己讀。

**失敗時**

- 讀不到規格、規格在伺服器上，或依賴成環：`unpromotedCuts` 是空的，照標籤顯示變更，不顯示錯誤
- 剛打開 app、還沒讀到時：先照標籤顯示變更，讀到之後在 5 秒內換掉
- 和核心斷線時：繼續監看並重讀斷線前的那些專案，接回來的第一份狀態就是對的

**驗收**

- `cargo test -p speclink-herd-core`：名稱與 `work` 的對照表（規格「算在誰身上」的七列）、剩下的刀歸零後換回變更、`focus` 不外流、flockbell 沒有它的那一筆、狀態變成做完的同一次通知裡名稱已經是討論
- `npm test -w apps/herd`：四個地方的點法、「⋯」的項目、第二行、右欄與「做完接」

**範圍**：只動 `apps/herd/core` 與 `apps/herd/src`。`apps/herd/src-tauri`、`packages/ui`、`integrations/herdr`、`crates/` 都不動。唯一的例外是 `apps/herd/src-tauri/src/alerts/tests.rs`：前一個變更留下的測試編不過，這次補上缺的欄位，正式程式不動。

## Risks / Trade-offs

- [習慣點卡片進終端機的使用者會先看到詳情] → 詳情頁有每個 agent 的按鈕，再點一次就到；在等使用者的 agent，卡片上那一列是橘色，左欄、通知與「跳到下一個在等的」快捷鍵也進得去
- [停下來的 agent 收到一句話又開始做時，名稱會在討論與變更之間來回] → 開始做時它正在改那一份提案，顯示變更是對的；停下來才換回討論
- [最後一刀剛建立、還沒重讀檔案時 agent 就停下來] → 檔案改變後半秒內重讀，而寫一刀的文件要好幾分鐘；真的遇到時最多 5 秒後換成變更
- [`Row` 的兩份工作資料可能被用錯] → 留的那一份只在 `rows.rs` 裡讀，欄位的註解寫明用途；其他檔案一律用 `work`
- [跨平台] → 沒有新的路徑、程序或 git 操作；監看與讀取沿用現有的程式。Speclink Herd 目前只在 macOS 安裝使用

## Open Questions

目前沒有未決的問題。
