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

`ProjectTabs.tsx` 畫在 `ProjectHeader` 下面，用 `Tabs` 的橫排樣式（`strip`），由 `BoardView` 掛上：確認專案有 Speclink 之後才有它。還沒有 Speclink 的專案的「Agent」「Speclink」兩頁（`ProjectView`）改用同一種樣式，換專案時頁籤才不會跳動。目前在哪一頁放在 `App.tsx`，每個專案各記一份，只在這次執行期間保留。四頁都打開過後保持掛載並藏起來，沒打開過的不掛載，也就不讀取。

「變更」頁停在手動驗收時也一樣留著，但手動驗收只有看著時才讀：切到別頁時停住，在那一頁打開詳情也一樣，切回來再補讀一次。

整頁詳情開著時蓋住四頁，標題列換成詳情的，四頁的導覽一起藏起來；回去之後停在原本那一頁。

圖示與名稱沿用 Desktop 導覽的那一組，鍵名放進 Speclink Herd 的字典。

不採用的做法：把四頁放進左欄。左欄列的是所有專案的 agent，再放四頁會變成兩種層級。

### D2：讀取走 herd-core 的一個模組

`apps/herd/core/src/library.rs` 確認專案在清單上，再呼叫 `speclink-desktop-core` 的同名函式。`detail.rs` 的文件位置多三種：規格、手冊與已封存的文件。已封存的討論沿用 `discussion_document`，它改成也收已封存的那一份。

`speclink-desktop-core` 讀不到檔案時回傳空的，分不出「沒有」與「讀不到」。這個模組先試著打開那個檔案或資料夾：不存在才是空的，存在而讀不到時回傳原因。

清單在打開那一頁時才讀；`project-changed` 事件只重讀打開過的頁。重讀跟著看板讀完的次數走，不另外監看。「已封存」的清單就是看板資料裡已經有的那兩份。

### D3：詳情堆疊多三種內容

`add-herd-detail-pages` 的堆疊多規格、已封存的變更與已封存的討論。`ChangePage` 接上 `onOpenSpec`，能力旁的「看正式規格」因此出現。手冊的頁不進堆疊，它是「手冊」頁裡的選擇；從手冊打開規格時推入堆疊，回來時仍在同一頁。

變更與討論的詳情裡，相關的討論與變更已經封存時，打開的是唯讀的那一頁。堆疊到底時，左上角寫出底下是哪一頁。

規格與已封存變更的檔案讀不到時，內容的位置寫出原因：`SpecDetailPage`、`ArchivedDetailPage` 與 `ManualPage` 多一個可省略的 `failureText`，做法和 `ChangeDetailPage` 相同；Desktop 不給，畫面不變。

規格與已封存的文件重讀失敗時，留著上一次讀到的內容，包括已封存變更的每一份規格。手冊的一頁不同，說明取代原本的內文：`desktop-manual-page` 規定載入失敗時在內容區顯示失敗的文字，兩個 app 用同一份元件，這裡不另外分出一種行為。

回到上一頁詳情時重新讀取，並從頭顯示。堆疊只記是哪一份，不留著每一層的畫面。

### D4：手冊的提示框多一個位置

`ManualPage` 多一個可省略的欄位 `renderStaleAction(page)`，畫在過期提示框的最下面。Desktop 不給，畫面不變。沒有手冊時由 `ManualView` 自己畫 `EmptyState`，文字和 Desktop 相同，多一顆「請 agent 產生手冊」。

「請 agent 重生這一頁」走 `start_agent`，技能是 `manual`，參數是「只重生 <頁面檔名> 這一頁，其他頁都不要改，包括 index.md 與 about.md」。後半句要寫出來：技能的規則是重生任何一頁時，連帶改寫這兩頁。寫好與否看索引的 `stale` 是否變成否，不看 agent 說了什麼。正在做的判斷：技能標籤是手冊、由這一頁按下、還沒停下來的 agent；是哪一頁由送出時記住，和「寫一刀的提案」共用 `work.ts` 的同一份紀錄。新開的 agent 啟動時會先閒著，看到它開始做之前不當成停下來，最久等 30 秒。不知道是哪一頁的，例如 app 重開之後，只寫出有 agent 在寫手冊，按鈕照常可以按。agent 停下來而那一頁仍然過期時，按鈕恢復。

按鈕與說明是 `WriteManual.tsx`，過期提示框、沒有手冊時與右欄的查詢共用。送不出去的原因寫在按鈕旁邊，不跳出提示；按下之後換到別的地方、那顆按鈕已經不在時，才以提示說明。

### D5：右欄的查詢

`LookupPanel` 由 `SideDetail` 切換，上面一個搜尋框，下面分「規格」與「手冊」兩組：規格比對名稱與列上的說明，還沒寫說明的比對「Purpose 待補」；手冊比對標題、檔名、分區與關鍵字。點進去後在同一個位置顯示 `SpecDetailPage` 或 `ManualPage` 的一欄版面。`SpecDetailPage` 因此也接受 `layout`，做法和 `add-herd-side-detail` 相同；`ManualPage` 也接受 `layout`，一欄時不畫頁面清單、本頁目錄與底列，看哪一頁由外面指定。

每個 agent 各記自己是不是在查、查到哪一份與搜尋文字。原本那份詳情保持掛載，所以回來時停在原本的位置。右欄收起再出現時不移動輸入焦點；只有使用者自己打開查詢時，焦點才移到搜尋框。正在看的那一頁手冊已經不在索引裡時，說明找不到這一頁，不讓元件退回首頁。從手冊點出處時在右欄顯示那份規格，回去的按鈕一次回一步；改過規格的已封存變更放不進一欄，以整頁打開，和右欄的其他連結相同。

### D6：「交給 agent」跟著看得見的選取

`SendSelection` 只看選取裡還在 `[data-detail-reading]` 可見範圍內的那幾行，按鈕跟著最後一行；一行都看不見時收起來，選取不動，捲回來時由同一個計算再畫出來。位置的上限是閱讀區的上緣，所以蓋不到文件清單。

`SendSelection` 也收規格與手冊，出處由後端查那一份檔案的位置。

不採用的做法：只比對選取的結尾。選了很長的一段時，結尾在下面、開頭還看得見，按鈕會先不見。

### D7：沿用的元件

`SpecList`、`SpecDetailPage`、`ManualPage`、`ArchivedList`、`ArchivedDetailPage`、`Tabs`、`SearchField`、`ListRow`、`EmptyState`、`Callout`、`Button`、`DocumentActionsMenu`。不新增對外的 `@speclink/ui` 元件；兩頁以上重複的部分抽成套件內共用（`ColumnReading`、`DocNote`、`useShownDoc`、`useFailures`、`keepUnread`），對外只多幾個函式（`archivedName`、`matchesQuery`、`promotedLinks`、`specPath`、`specPurpose`），兩個 app 因此用同一份規則。

## Implementation Contract

**Tauri command**（都帶 `project`）

- `list_specs`、`spec_document`、`list_manual_pages`、`manual_page`、`archived_document`、`archived_capabilities`、`archived_ticket`，回應和 Desktop 的同名資料相同
- `document_location`、`open_document`、`reveal_document` 的 `kind` 多 `spec`、`manual`、`archived`

**失敗時**

- 清單讀不到：那一頁說明原因並可以重試，其他頁不受影響；規格的清單讀不到時，手冊頁也寫出原因，因為出處要有它才打得開，手冊的內容照常
- 讀不到一份規格、一頁手冊或已封存的文件：那一份的位置寫出原因，其他照常
- 重生送不出去：提示框寫出原因，和開工相同；缺少技能時附上怎麼安裝；已經離開那一頁時以提示說明

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：每一種讀取、清單外的專案、含路徑分隔的名稱、沒有手冊、三種新的文件位置
- `npm test -w packages/ui`：手冊的新位置給與不給、`SpecDetailPage` 與 `ManualPage` 的一欄版面、讀不到時的說明
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe
- `npm test -w apps/desktop`：三頁的測試不變

**範圍**

- 範圍內：四頁導覽、三頁內容、重生手冊的按鈕、右欄的查詢、「交給 agent」捲到看不見時收起來
- 範圍外：手冊技能的內容、過期的判斷、引擎與 CLI

## 銳角檢查的結論

- 七個讀取 command 的專案：都先確認它在左欄的清單上、規格在本機；清單外的資料夾一律拒絕
- 名稱（規格、手冊頁、封存目錄）：只能是一段，含 `/`、`\`、`..`、磁碟代號或空的都拒絕，在 Rust 檢查，不靠前端。傳反了（例如把規格名稱當成手冊頁）讀到的是「沒有這一份」，不會讀到別的檔案
- `artifact` 與 `station`：含路徑穿越的一律當成沒有；`station` 只拿來組封存目錄裡的檔名，傳別的字最多是「沒有紀錄」
- 沒有與讀不到分開：檔案在、讀不到時是錯誤並顯示原因，不會被當成「還沒有手冊」而請 agent 重寫一份
- 只能看：七個 command 都只讀；三頁沒有任何寫入動作，已封存的詳情由元件關掉勾選
- 重生指令裡的檔名：來自手冊索引，不是使用者打的字；控制字元與換行換成空白，不會提早送出或變成按鍵。範圍只寫在指令裡，agent 仍要照它自己的權限詢問；檔名裡寫著像指令的文字時，和 agent 讀專案檔案時會看到的內容相同，不另外處理
- 重生連按兩次：同一頁同一時間只開一個；不同頁可以同時重生
- 手冊與規格的內容：Markdown 走 `@speclink/ui` 同一條清理，原始 HTML 整段丟棄；網址交給後端，只開 http 與 https。手冊的跨頁連結由手冊自己處理，指到不存在的頁時停在原頁
- 交給 agent 的規格與手冊：和變更的文件走同一段程式，每一行都標成引用、一律不送出；溯源不是檔案，出處只寫規格的名稱
- 已知的限制：Speclink Herd 重開之後，不知道先前的 agent 在寫哪一頁，只寫出有 agent 在寫手冊，按鈕仍然可以按

## Risks / Trade-offs

- [規格很多時清單變慢] → 清單本來就分頁；只在打開那一頁時讀
- [重生改到別頁] → 範圍寫在指令裡；手冊的技能會先列出要改的頁，使用者在終端機看得到
- [四頁都掛載占記憶體] → 沒打開過的不掛載；換專案時卸載
- [Windows 與 Linux] → 路徑由 Rust 查，前端只傳名稱
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
