## Context

2026-12-25 查證的事實：

- `packages/ui` 的 `ChangeDetailPage` 與 `DiscussionDetailPage` 只吃載入用的函式與回呼，不碰資料來源
- `ChangeDetailPage` 在已就緒時一律畫「封存」鈕，「⋯」選單也一律有封存；`DiscussionDetailPage` 沒有給 `onArchiveDiscussion` 時不畫
- 右上角的動作由 `DetailActions` 畫；有宿主的插槽時送進標題列，沒有時就地顯示
- 「開啟」選單是 `apps/desktop/src/components/DocumentActionsMenu.tsx`，不含 Tauri，文字在 Desktop 的字典
- 讀寫全部在 `speclink-desktop-core`：文件、能力、出身、工單、分析、任務、前置、刪除、文件的位置

## Goals / Non-Goals

**Goals:**

- 開工前看得到內容，不必切換 app
- 詳情頁只有一份，兩個 app 一起更新

**Non-Goals:**

- 終端機旁邊的一欄版面：`add-herd-side-detail`
- 規格的「看正式規格」與路徑籤連到規格頁：`add-herd-document-pages`
- 編輯提案、設計或規格
- ‹ n／m › 逐一切換：看板與路線圖就在上一層；需要時另開變更

## Decisions

### D1：詳情頁多兩個可省略的欄位

`ChangeDetailPage` 多 `primaryAction` 與 `hideArchive`；`DiscussionDetailPage` 多 `primaryAction`。`primaryAction` 放在右上角的最右邊。`hideArchive` 為真時，已就緒的主要按鈕與選單的封存都不畫。沒有給時和現在相同。

`primaryAction` 放 `add-herd-start-work` 的 `NextStep`；有 agent 在做時放那個 agent 的一行與「進入終端機」。

不採用的做法：在 Speclink Herd 另外排一個標題列放按鈕。同一頁會有兩排動作。

### D2：「開啟」選單移到 @speclink/ui

`DocumentActionsMenu` 連同測試移到 `packages/ui`，用到的文字從 Desktop 的字典移到共用字典，鍵名不變。Desktop 只改引用。

### D3：讀寫走 herd-core 的一個模組

`apps/herd/core/src/detail.rs` 確認專案在清單上，再呼叫 `speclink-desktop-core` 的同名函式，不重算任何結果。勾選任務用任務的穩定 ID，沒有時用序號，和 Desktop 相同，所以 agent 同時改同一份檔案也只影響那一行。

打開文件與在 Finder 顯示只接受 `speclink-desktop-core` 查出來的位置：前端傳文件的種類與名稱，不傳路徑。

### D4：主區多一層「詳情」

`App.tsx` 的主區狀態多一個詳情的堆疊：每一格是變更或討論的名稱。打開時推入，回去時取出；從左欄點別的東西時清空。看板與路線圖保持掛載並藏起來，回來時捲動位置與搜尋都還在。

Esc 的唯一落點是既有的 `shortcuts.ts`；有對話框或選單開著時由它們先處理。

### D5：資料更新沿用看板的事件

`project-changed` 事件讓詳情的 `refreshGen` 加一，元件自己重讀目前那一份。變更從清單消失時，先查已封存的清單：有就說明已封存，沒有就說明已刪除。

### D6：沿用的元件

`ChangeDetailPage`、`DiscussionDetailPage`、`DetailActionsSlot`、`ConfirmDialog`、`RevertBlockedDialog`、`Callout`、`Button`。除了 D2 搬過來的選單，不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**（都帶 `project`）

- 讀：`change_document`、`change_capabilities`、`change_meta`、`station_ticket`、`discussion_document`、`analyze_change`（驗證與分析一次回來）、`depends_candidates`，回應和 Desktop 的同名資料相同
- 寫：`set_task_done`、`set_all_tasks`、`move_task`、`set_change_depends`、`delete_change`
- 檔案：`document_location`、`open_document`、`reveal_document`，參數是 `{ kind: "change" | "discussion", name, artifact? }`

**失敗時**

- 讀取失敗：那一份文件的位置顯示原因，其他文件照常可看
- 寫入失敗：重新讀取，顯示原因
- 刪除已經開工的變更：core 拒絕，和 Desktop 相同

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：清單外的專案、含路徑分隔的名稱、worktree 裡的副本、文件不存在
- `npm test -w packages/ui`：兩個新欄位給與不給、搬過來的選單測試
- `npm test -w apps/desktop`：詳情頁與選單的測試不變
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe

**範圍**

- 範圍內：變更與討論的整頁詳情、「開啟」選單的搬移
- 範圍外：詳情頁的版面、引擎與 CLI、規格與手冊

## Risks / Trade-offs

- [搬選單影響 Desktop] → 元件與測試原樣搬，字典的鍵名不變；字典檢查會抓出漏掉的語言
- [刪除按錯] → 照 Desktop 先確認，開工後不能刪
- [前端要求打開任意檔案] → 前端不傳路徑，位置由 core 查
- [Windows 與 Linux] → 「在 Finder 顯示」的文字已有三個平台的版本；路徑由 Rust 處理
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
