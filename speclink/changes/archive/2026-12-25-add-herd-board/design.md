## Context

2026-12-24 到 25 查證的事實：

- `packages/ui` 的 `KanbanBoard`、`ChangeCard`、`DiscussionColumn` 不碰資料來源，吃的是 `speclink-desktop-core` 的清單 payload（`list_changes_at`、`list_discussions_at`、`archived_changes_at`）
- `ChangeCard` 在已就緒時一律畫「封存」鈕，不管有沒有傳 `onArchive`；`KanbanBoard` 拖曳已就緒的卡片時一律出現封存落點。`DiscussionCard` 的封存鈕也一樣
- `speclink-desktop-core` 不依賴 Tauri，已有拖曳排序（`reorder_card_at`）與退回提案中（`revert_change_to_proposed_at`）
- 檔案監看在 `apps/desktop/src-tauri/src/watch.rs`，不含 Tauri 型別，依賴 `notify-debouncer-mini`；監看目標已經由 `speclink-desktop-core` 推導，包含 worktree 裡的副本
- Herdr 面板的配對規則是 `integrations/herdr/mods/speclink/model.js` 的 `changeAgents` 與 `discussionAgents`，純函式，可以在 Node 執行
- Speclink Herd 的 `Row` 沒有帶標籤，只有算好的名稱與步驟

## Goals / Non-Goals

**Goals:**

- 一個畫面看完：有哪些變更、做到哪裡、誰在做、誰在等
- 兩個 app 的看板用同一份讀取與同一份元件

**Non-Goals:**

- 從卡片開工、整批開工、下一步、欄標題的「＋」：`add-herd-start-work`
- 路線圖與手動驗收：`add-herd-roadmap`、`add-herd-manual-checks`。只有一種看法時不顯示切換鈕
- 點沒有 agent 的卡片打開詳情：`add-herd-detail-pages`
- 上方四頁的導覽：`add-herd-document-pages`，只有一頁時不顯示
- 直接封存：不會提交，會留下沒提交的檔案；之後由「封存並提交」交給 agent
- 在有 Speclink 的專案另加一頁 agent 清單：左欄已經列出全部
- 規格在團隊伺服器上的專案：公開版那一步

## Decisions

### D1：讀寫直接用 speclink-desktop-core

`speclink-herd-core` 相依 `speclink-desktop-core`，`apps/herd/core/src/board.rs` 只做三件事：確認專案在清單上、呼叫既有函式、把幾份 payload 合成一份。階段、波次、章、順序都由它們算，不在這裡重算。

搜尋文件的全文也用既有的 `search_workspace_at`。前端打字停 200 毫秒才查，查不到或失敗時只比對名稱與描述，和 Desktop 相同。

名稱「只能是一段、不能指到別的資料夾」的檢查放在 `speclink-desktop-core` 的 `is_single_segment`，手冊、規格名稱與看板共用。

不採用的做法：在 `speclink-herd-core` 直接用 `speclink-core` 另寫一份清單。Desktop 的 payload 多了章與排程欄位，另寫一份就要兩邊同步。

### D2：檔案監看移到 speclink-desktop-core

`watch.rs` 整個檔案連同測試移到 `apps/desktop/core/src/watch.rs`，`notify-debouncer-mini` 的相依跟著移。Desktop 改用新的位置，行為不變。`speclink/config.yaml` 的設計規則寫明監看歸 `apps/desktop/src-tauri`，同一批用 `speclink workflow-config rules` 改成歸 `speclink-desktop-core`。

這一刀只監看主區正在顯示的專案，用兩個監看槽（既有的 `WatchSlot`）：規格資料夾與各個 worktree 的副本一個，專案的 `.speclink.yaml` 一個。`.speclink.yaml` 不在規格資料夾裡，讀不懂時規格資料夾的監看也掛不起來，要靠第二個才知道它壞了或修好了。

`WatchSlot` 多一個 `stop(ticket)`：離開看板時停止監看，比較舊的序號不會停掉後來掛上的。

前端每次先聽事件、再監看、最後才讀取，中間的改變才不會漏掉；收到 `project-changed` 時照同樣的順序再做一次，worktree 增減時監看才會跟著換。打開看板時例外：先讀一次，不等監看掛好，掛好之後再補讀一次。監看同一時間只掛一個專案，前一個專案的磁碟或 git 很慢時，使用者換到的專案才不會跟著等。

專案頁打開時先問專案的狀態就決定顯示看板或格子。`speclink` 指令裝了沒有要執行使用者的登入 shell，最久 5 秒，只有還沒有 Speclink 的專案需要知道，由另一個 command 之後再補。

不採用的做法：Speclink Herd 定時重讀。worktree 裡的檔案也要看，多個專案時每次重讀都要呼叫 git。

### D3：共用元件只加可省略的欄位

- `KanbanBoard` 多兩個可省略的函式 `renderChangeFooter`、`renderDiscussionFooter`，畫在卡片內容的最下面
- 沒有給 `onArchive` 時不畫封存鈕，也不出現封存落點；`onArchiveDiscussion` 相同。Desktop 在可以封存時兩個都有給，畫面不變。規格在伺服器上、使用者又不能封存時（檢視者或離線），Desktop 本來就沒有給，以前卻照樣畫出按了沒反應的封存鈕，現在不畫；變更詳情頁停用的「封存」與說明不變，符合 `remote-workspace-data` 的「capability 驅動停用且不偽造缺口」
- 卡片底部的容器攔下 `pointerdown` 與 `click`，在輸入框裡選字才不會變成拖曳卡片，也不會打開卡片
- 卡片裡有了按鈕與輸入框，可拖曳的外層由 `role="button"` 改成 `role="group"`；只有圖示的小章補上 `role="img"`。兩個 app 都適用，畫面與操作不變
- 小章的提示、名稱與角色收在 `packages/ui` 內部的 `IconStamp`，看板卡片、討論卡、已封存與規格清單共用；系統匣面板不用提示元件，同樣的小章在原處補上角色
- 拖曳時浮起的複本拿到和原卡相同的 `onArchive` 與 `onArchiveDiscussion`，有封存鈕的卡片拿起來時高度才不會變

沿用 `@speclink/ui` 的 `KanbanBoard`、`StatusDot`、`StatusText`、`Input`、`Button`、`DropdownMenu`、`CopyButton`、`ConfirmDialog`、`RevertBlockedDialog`、`Callout`。`@speclink/ui` 不多匯出任何元件。

### D4：agent 和卡片的配對用 Herdr 面板那一份規則

`apps/herd/src/panelRules.ts` 是唯一從前端引用 `integrations/herdr/mods/speclink/model.js` 的檔案。它把 `Row` 轉成面板規則要的形狀，再呼叫 `changeAgents` 與 `discussionAgents`。

和面板只有一處不同：標記了別的變更的 agent 先排除，不看它的資料夾。面板把標籤與資料夾兩種結果合在一起，所以在 A 的 worktree 裡工作、標記換成 B 的 agent 會同時列在兩張卡片上；看板上使用者剛剛才換掉標記，必須看到它移過去。

`Row` 多一個欄位 `work`：`{ change, discussion, skill, focus }`，取自同名的 `speclink.*` 標籤，沒有時是 null。

`model.js` 留在原本的位置，因為面板是把整個資料夾複製過去安裝的。`apps/herd/tsconfig.json` 開啟 `allowJs`，型別由編輯器從原始碼推導。

不採用的做法：在 Rust 或 TypeScript 再寫一次規則。Herdr 面板與看板的判斷會慢慢不一樣。

### D5：卡片上的 agent 沿用專案頁的元件

`AgentCard` 裡的輸入框與最後幾行抽成 `Say` 與 `LastLines`，`CardAgent.tsx` 與 `AgentCard.tsx` 共用。讀取沿用 `read_cards` 與專案頁的間隔（2.5 秒，3 秒內看得到新的輸出）。每個展開的 agent 自己讀，沒有畫出來就不讀；視窗在背景或離開看板時停止。

卡片上的 agent 和左欄同樣分兩行：第一行是圖示、編號、狀態圓點與按鈕，第二行是正在做的那一步與狀態文字。欄位窄時也寫得下在等什麼。

展開的狀態記在看板，更新資料時不重新掛載。

### D6：換變更只改標籤

新的 command `set_work_change` 經既有的 `terminal.label` 貼 `speclink.change`，並清掉 `speclink.discussion`；`null` 時兩個都清掉，連同 `speclink.focus`，否則規則會改用 focus 把它留在原本的卡片上。`speclink.skill` 不動，因為 agent 正在做的事沒有改變。

貼之前確認編號是清單上某個專案的終端機，而且變更在那個專案存在。終端機卡與卡片的選單用 `WorkMenu.tsx` 的同一段選項，列出還沒封存的變更，包含提案中與已就緒的：寫提案與跑品質關卡的 agent 也要能標記。終端機卡只在讀得到這個專案的變更時才有選單。

### D7：專案的抬頭抽成一個元件

主區上方的字母方塊、專案名稱與路徑移到 `ProjectHeader.tsx`，右側留一個位置給之後的「專案設定」與「技能」。沒有內容時不留空白。

## Implementation Contract

**Tauri command**

- `read_board`：`{ project }`，回傳 `{ changes, planError, next, unpromotedCuts, discussions, archivedChanges, specDir, worktree }`。前四個和 Desktop 的 `list_changes` 相同，`discussions` 是 `{ active, archived }`，`worktree` 是專案有沒有開 worktree 流程
- `watch_board`：`{ project: string | null }`，換成監看這個專案，null 時停止
- `search_board`：`{ project, query }`，回傳 Desktop 的 `search_workspace` 相同的 `hits`：`[{ kind, id, artifact, snippet }]`
- `reorder_card`：`{ project, kind, id, prev, next }`
- `revert_change`：`{ project, change }`，不能退回時 reject 和 Desktop 相同的 `revertBlocked` JSON
- `set_work_change`：`{ address, change: string | null }`
- `project_speclink`：`{ project }`，不再帶 `recheck` 與 `command`；`speclink_command`：`{ recheck }`，回傳找不找得到 `speclink` 指令
- 事件 `project-changed`：內容是專案的路徑

帶專案的 command 都只接受清單上的專案；寫入前重新解析專案的位置，不接受含路徑分隔的名稱。

**`Row`** 多 `work: { change, discussion, skill, focus }`，每一個是字串或 null。

**失敗時**

- `read_board` 失敗：保留上一次的內容，上方顯示原因
- 監看掛不起來：原因印到標準錯誤輸出；看板仍可用，重新點專案時會再讀一次
- 拖曳或退回失敗：重新讀取，顯示原因

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：payload 與搜尋結果和 Desktop 相同、只接受清單上的專案、換標籤的三種情況、監看換專案時停掉前一個
- `cargo test -p speclink-desktop-core`：搬過來的監看測試全部通過
- `npm test -w packages/ui`：沒有給 `onArchive` 時沒有封存鈕與落點、給了和以前相同、底部的欄位不觸發拖曳、浮起的複本有封存鈕、清單上的小章都有角色
- `npm test -w apps/herd`：看板的每條需求，加 jest-axe
- `npm test -w apps/desktop`：看板測試不變

**範圍**

- 範圍內：看板、卡片上的 agent、換變更的選單、監看的搬移、共用小章的角色
- 範圍外：引擎與 CLI、Desktop 的行為（D3 寫的封存鈕除外）、Herdr 面板的規則內容

## Risks / Trade-offs

- [監看搬家影響 Desktop] → 整個檔案原樣搬，測試跟著搬，只改引用的路徑
- [看板開著時頻繁更新] → 監看已有去抖；同一時間只讀一份，讀的時候又有變動時，讀完再補讀一次
- [worktree 很多時每次讀取要呼叫 git] → 和 Desktop 相同的取捨；只在檔案真的改變時讀
- [面板的規則改了，看板跟著變] → 這是目的；兩邊各有測試
- [Windows 與 Linux] → 路徑一律由 Rust 處理，前端只傳字串；監看測試在三個平台跑。Speclink Herd 目前只在 macOS 使用
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
