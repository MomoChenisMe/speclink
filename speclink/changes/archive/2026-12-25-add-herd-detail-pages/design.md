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
- 提案的影響段，路徑籤上的「在 Finder 顯示」：前端不傳路徑（D3），所以路徑籤只能複製
- 編輯提案、設計或規格
- ‹ n／m › 逐一切換：看板與路線圖就在上一層；需要時另開變更

## Decisions

### D1：詳情頁多三個可省略的欄位

`ChangeDetailPage` 多 `primaryAction`、`hideArchive` 與 `failureText`；`DiscussionDetailPage` 多 `primaryAction` 與 `failureText`。沒有給時和現在相同：

- `primaryAction` 放在右上角的最右邊；有給時「退回提案中」改成外框樣式，同一排只有一顆主要按鈕
- `hideArchive` 為真時，已就緒的主要按鈕與選單的封存都不畫
- `failureText` 把讀不到的原因轉成要顯示的文字，寫在那一份文件的位置。沒有給時，讀不到和不存在是同一句「沒有這份文件」，會讓人以為檔案不見了。每一份規格各自寫，品質關卡的紀錄也是

`primaryAction` 放 `add-herd-start-work` 的 `NextStep`，和卡片同一份規則。有 agent 在做時，它的左邊多那個 agent 的一行，寫出編號、步驟與狀態，按下去進入終端機。被前面的變更擋住而沒有下一步時，寫出在等哪幾個。

動作送進主區上方那一列。`DetailActionsSlot` 多一個 `className`，視窗窄到放不下時換行，不會有按鈕被切掉。

不採用的做法：在 Speclink Herd 另外排一個標題列放按鈕。同一頁會有兩排動作。

### D2：「開啟」選單移到 @speclink/ui

`DocumentActionsMenu` 連同測試移到 `packages/ui`，用到的文字從 Desktop 的字典移到共用字典，鍵名不變；不肯打開時的說明（`fs.notDocument`）也一起移。Desktop 只改引用。

### D3：讀寫走 herd-core 的一個模組

`apps/herd/core/src/detail.rs` 確認專案在清單上，再呼叫 `speclink-desktop-core` 的同名函式，不重算任何結果。勾選任務用任務的穩定 ID，沒有時用序號，和 Desktop 相同，所以 agent 同時改同一份檔案也只影響那一行。

打開文件與在 Finder 顯示只接受 `speclink-desktop-core` 查出來的位置：前端傳文件的種類與名稱，不傳路徑。

### D4：主區多一層「詳情」

`App.tsx` 的主區狀態多一個詳情的堆疊：每一格是變更或討論的名稱。打開時推入，回去時取出；從左欄點別的東西時清空，打開設定再關掉則回到同一頁。看板與路線圖保持掛載並藏起來，回來時捲動位置與搜尋都還在。中途打開設定或專案設定時，整個專案頁會收掉，回來後看板的搜尋與捲動從頭開始；沒有打開詳情時本來就是這樣，這次不改。

左上角的按鈕是箭頭加文字，專案設定的返回鈕也改用同一個元件，同一個位置才不會有兩種樣子。專案不再有看板時（例如設定檔壞了），詳情一起關掉，標題列換回專案的。

`BoardView` 已經記著目前是看板還是路線圖（`add-herd-roadmap`），詳情蓋在兩者上面，不改變它：左上角的按鈕與「已封存」頁的按鈕依它寫「看板」或「路線圖」。在路線圖按 ⌘F 會先換回看板；詳情開著時不換，否則按 Esc 回去會是另一種看法。

路線圖的列與討論名稱走看板卡片的同一段判斷：有 agent 時進入終端機，沒有時打開詳情。

Esc 用既有的 `useEscape`，和設定、專案設定同一處，一次只離開最上面的一層：先是設定，再來是詳情。有對話框或選單開著時由它們先處理，正在打字時不算。詳情可以疊好幾層，所以它多擋按住不放時重複的，以及加了修飾鍵的。

這裡有了任務的頁面，退回被擋時的說明改回共用的那一句（到任務裡取消勾選）。

### D5：資料更新沿用看板的事件

`project-changed` 事件讓詳情的 `refreshGen` 加一，元件自己重讀目前那一份。變更從清單消失時，先查已封存的清單：有就說明已封存，沒有就說明找不到它：看板的清單會略過讀不到的檔案，所以分不出是刪除還是讀不到，兩種可能都寫出來。點到已經封存的來源討論時也這樣說明；已封存的內容由 `add-herd-document-pages` 顯示。

### D6：沿用的元件

`ChangeDetailPage`、`DiscussionDetailPage`、`DetailActionsSlot`、`ConfirmDialog`、`RevertBlockedDialog`、`Callout`、`Button`。除了 D2 搬過來的選單，不新增 `@speclink/ui` 元件。

`DetailShell` 右欄本頁目錄的外框從 `<aside>` 改成 `<div>`：左右兩欄都是沒有名稱的 `<aside>`，整頁放進主區後過不了無障礙檢查。裡面的目錄本身已經是有名稱的 `<nav>`。兩個 app 的外觀不變，螢幕閱讀器少一個沒有名稱的地標。

### D7：文件排版的樣式移到 @speclink/ui

`Markdown` 元件的字級、程式碼字樣、規格關鍵字與任務清單的樣式原本寫在 `apps/desktop/src/index.css`，Speclink Herd 沒有，同一份文件會長得不一樣。整段移到 `packages/ui/src/markdown.css`，兩個 app 各自匯入，規則不變。

不放進 `theme.css`：Server Web 也匯入那一份，它的文件頁會跟著改變，不在這次的範圍。

核心的更新說明也用 `Markdown`，它的字級是 13px，用自己的 class 維持原樣。

## Implementation Contract

**Tauri command**（都帶 `project`）

- 讀：`change_document`、`change_capabilities`、`change_meta`、`station_ticket`、`discussion_document`、`analyze_change`（驗證與分析一次回來）、`depends_candidates`，回應和 Desktop 的同名資料相同
- 寫：`set_task_done`、`set_all_tasks`、`move_task`、`set_change_depends`、`delete_change`
- 檔案：`document_location`、`open_document`、`reveal_document`，參數是 `{ kind: "change" | "discussion", name, artifact? }`

**失敗時**

- 讀取失敗：那一份文件的位置顯示原因，其他文件照常可看；每一份規格與品質關卡的紀錄都各自算。已經讀到內容之後，重讀失敗時保留舊的內容
- 寫入失敗：重新讀取，顯示原因
- 刪除已經開工的變更：core 拒絕，和 Desktop 相同

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：清單外的專案、含路徑分隔的名稱、worktree 裡的副本、文件不存在
- `npm test -w packages/ui`：三個新欄位給與不給、搬過來的選單測試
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

## 銳角檢查

2026-12-25 逐項看過，沒有留下未處理的項目：

- **寫入與刪除的對象**：每個 command 先確認專案在清單上，再比對名稱和還沒封存的變更完全相同；`..`、路徑分隔、已封存的名稱與空字串都被拒。有 worktree 時只動那裡的副本。勾選用任務的穩定 ID，agent 移動過任務也不會勾錯行。刪除要先確認，已經開工的由引擎拒絕
- **打開文件的位置**：前端只說種類、名稱與哪一份，路徑由 core 查；離開變更資料夾的寫法與不存在的檔案都查不到位置。用預設的 app 打開時只收 Markdown，指向其他種類檔案的連結也拒絕，不會把檔案當成程式執行。前端沒有直接打開路徑的權限
- **文件裡的連結**：打包後的 app 只准前端打開本專案在 GitHub 的網址，其他連結按了會沒有反應；相對連結則可能讓視窗自己換頁。詳情頁改成攔下所有連結，交給既有的 `open_url`，它只收 http 與 https，其他的說明打不開。連結上沒有右鍵選單，因為「打開連結」會繞過這道檢查。hc 的更新說明用同一份處理
- **文件裡的 HTML 與圖片**：原始 HTML 整段丟掉，`javascript:` 的連結沒有網址。圖片和 Desktop 相同，會載入文件裡寫的網址；文件來自使用者自己的專案，這次不改

## Open Questions

沒有未決的問題。
