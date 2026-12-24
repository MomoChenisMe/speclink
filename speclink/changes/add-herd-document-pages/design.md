## Context

2026-12-25 查證的事實：

- `packages/ui` 的 `SpecList`、`SpecDetailPage`、`ManualPage`、`ArchivedList`、`ArchivedDetailPage` 只吃資料與回呼；每頁筆數可以由外面給，也可以自己管
- 讀取全部在 `speclink-desktop-core`：`list_specs_at`、`spec_document_at`、`list_manual_pages_at`、`manual_page_at`、已封存的文件、能力與工單
- `ManualPage` 的過期提示框是固定的內容，沒有放按鈕的位置；過期與否由索引的 `stale` 決定
- 手冊的技能 `speclink-manual` 接受一段範圍說明，例如只重生其中一頁
- `add-herd-side-detail` 的右欄由 `SideDetail` 負責，`add-herd-detail-pages` 的詳情堆疊可以放不同種類的內容

## Goals / Non-Goals

**Goals:**

- 查資料時不必離開 app，也不必離開終端機
- 三頁和 Desktop 用同一份元件與同一份讀取

**Non-Goals:**

- 編輯規格或手冊：選一段文字交給 agent
- 跨專案或全文的搜尋：`add-herd-search`
- 替手冊決定什麼時候過期：沿用現有的判斷
- 沒有 Speclink 的專案顯示這幾頁

## Decisions

### D1：四頁的導覽是一個元件

`ProjectTabs.tsx` 畫在 `ProjectHeader` 下面，用 `Tabs`。目前在哪一頁放在 `App.tsx`，每個專案各記一份，只在這次執行期間保留。四頁都打開過後保持掛載並藏起來，沒打開過的不讀取。

圖示與名稱沿用 Desktop 導覽的那一組，鍵名放進 Speclink Herd 的字典。

不採用的做法：把四頁放進左欄。左欄列的是所有專案的 agent，再放四頁會變成兩種層級。

### D2：讀取走 herd-core 的一個模組

`apps/herd/core/src/library.rs` 確認專案在清單上，再呼叫 `speclink-desktop-core` 的同名函式。`detail.rs` 的文件位置多三種：規格、手冊與已封存的文件。

清單在打開那一頁時才讀；`project-changed` 事件只重讀打開過的頁。

### D3：詳情堆疊多三種內容

`add-herd-detail-pages` 的堆疊多規格、已封存的變更與已封存的討論。`ChangePage` 接上 `onOpenSpec`，能力旁的「看正式規格」因此出現。手冊的頁不進堆疊，它是「手冊」頁裡的選擇；從手冊打開規格時推入堆疊，回來時仍在同一頁。

### D4：手冊的提示框多一個位置

`ManualPage` 多兩個可省略的欄位：`renderStaleAction(page)` 畫在過期提示框的最下面；`emptyAction` 畫在沒有手冊時的說明下面。Desktop 都不給，畫面不變。

「請 agent 重生這一頁」走 `start_agent`，技能是 `manual`，參數是「只重生 <頁面檔名> 這一頁」。寫好與否看索引的 `stale` 是否變成否，不看 agent 說了什麼。正在做的判斷：技能標籤是手冊、由這一頁按下、還沒結束的 agent；是哪一頁由送出時記住，app 重開後只寫出有 agent 在重生手冊。

### D5：右欄的查詢

`LookupPanel` 由 `SideDetail` 切換，上面一個搜尋框，下面分「規格」與「手冊」兩組，比對名稱、標題與一行說明。點進去後在同一個位置顯示 `SpecDetailPage` 或 `ManualPage` 的一欄版面。`SpecDetailPage` 因此也接受 `layout`，做法和 `add-herd-side-detail` 相同。

每個 agent 各記自己是不是在查、查到哪一份。原本那份詳情保持掛載，所以回來時停在原本的位置。

### D6：沿用的元件

`SpecList`、`SpecDetailPage`、`ManualPage`、`ArchivedList`、`ArchivedDetailPage`、`Tabs`、`Input`、`EmptyState`、`Button`、`DocumentActionsMenu`。不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**（都帶 `project`）

- `list_specs`、`spec_document`、`list_manual_pages`、`manual_page`、`archived_document`、`archived_capabilities`、`archived_ticket`，回應和 Desktop 的同名資料相同
- `document_location`、`open_document`、`reveal_document` 的 `kind` 多 `spec`、`manual`、`archived`

**失敗時**

- 清單讀不到：那一頁說明原因並可以重試，其他頁不受影響
- 重生送不出去：提示框寫出原因，和開工相同

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：每一種讀取、清單外的專案、含路徑分隔的名稱、沒有手冊、三種新的文件位置
- `npm test -w packages/ui`：手冊的兩個新位置給與不給、`SpecDetailPage` 的一欄版面
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe
- `npm test -w apps/desktop`：三頁的測試不變

**範圍**

- 範圍內：四頁導覽、三頁內容、重生手冊的按鈕、右欄的查詢
- 範圍外：手冊技能的內容、過期的判斷、引擎與 CLI

## Risks / Trade-offs

- [規格很多時清單變慢] → 清單本來就分頁；只在打開那一頁時讀
- [重生改到別頁] → 範圍寫在指令裡；手冊的技能會先列出要改的頁，使用者在終端機看得到
- [四頁都掛載占記憶體] → 沒打開過的不掛載；換專案時卸載
- [Windows 與 Linux] → 路徑由 Rust 查，前端只傳名稱
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
