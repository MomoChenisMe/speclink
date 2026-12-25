## Context

專案主區由 `apps/herd/src/App.tsx` 的上方一列（`ProjectHeader`＋兩顆按鈕）、`ProjectTabs`（四頁）與 `BoardView`（「變更」頁的三個檢視）組成。看板與路線圖是 `@speclink/ui` 的 `KanbanBoard`、`RoadmapView`，和 Speclink Desktop 同一份；手動驗收只有 Speclink Herd 有。沒有 Speclink 的專案走 `ProjectView` 的兩頁。

2026-12-25 對照設計稿查到的落差：

- 切換檢視的按鈕由 `KanbanBoard` 與 `RoadmapView` 放在頁首最右邊，沒有圖示
- `AgentLine` 是一張小卡，放在看板的卡片、路線圖的動作欄與手動驗收裡，成了框中框
- `RoadmapView` 收到動作時在表的最右邊多一欄 220px，固定不隨橫向捲動
- 手動驗收的按鈕在文字下面一列，沒有寫任務編號

`renderChangeFooter`、`renderDiscussionFooter`、`renderStationAction`、`renderCutAction`、`headerAction` 與 `CardFooterSlot` 只有 Speclink Herd 在用，可以直接改排法。

使用者的決定：看板卡片的內容和 Desktop 完全一樣，只有 agent 那一段與按鈕照設計稿；元件一律用 `@speclink/ui`；app 已經有、設計稿沒畫的功能不刪。

## Goals / Non-Goals

**Goals:**

- 看板、路線圖、手動驗收、沒有 Speclink 的專案，四個畫面和設計稿並排時排法相同，亮色與深色都是
- Speclink Desktop 與 server 後台的外觀不變

**Non-Goals:**

- 看板卡片照設計稿簡化：使用者決定和 Desktop 一樣
- 「放在團隊的伺服器」：還沒有這個功能，不顯示那張卡
- 判斷哪些手動任務 agent 測不了（設計稿的「這台是 Mac」）：前案已否決，app 無從得知
- 規格、手冊、已封存三頁的內容：已經是 Desktop 的元件，只在並排比對時確認
- 專案設定頁：`restyle-herd-settings-and-dialogs`
- 進入 agent 之後的右欄與技能跳窗：`align-herd-agent-view`、`restyle-herd-skill-picker`

## Decisions

### D1：上方一列由專案的頁面自己畫

新的 `ProjectBar` 是 `TabsList` 的 `strip` 變體加 `actions`：左邊是頁籤，右邊是這個專案的動作，高 46，也是拖動視窗的區域（`data-tauri-drag-region="deep"`）。它放在 `Tabs` 裡面，所以頁籤與內容的關係不變。

| 專案的狀態 | 左邊 | 右邊 |
| --- | --- | --- |
| 規格在本機 | 變更、已封存（數量）、規格、手冊 | 技能、專案設定 |
| 沒有 Speclink，或只有規格資料夾 | Agent（數量）、Speclink（還沒啟用） | 技能、開預設的 agent |
| 規格在團隊的伺服器、找不到資料夾 | Agent（數量） | 技能、開預設的 agent |
| 設定檔讀不懂 | Agent（數量） | 技能、專案設定、開預設的 agent |
| 還在確認 | 空的 | 空的 |

`App.tsx` 上方那一列只剩設定、專案設定與整頁詳情在用。整頁詳情打開時，`ProjectBar` 和現在的頁籤一樣藏起來。「技能」用 `WandSparkles`、「專案設定」用 `SlidersHorizontal`，都是 `Button` 的 `subtle` 加文字。`restyle-herd-settings-and-dialogs` 會在專案設定頁再用一次 `ProjectBar`，所以它不碰看板的資料，數量由外面給。

「已封存」的數量是已封存的變更數，和 Desktop 左欄的數字同一個算法；還沒讀到時不寫。設計稿在沒有 Speclink 的專案只畫了開 agent 的按鈕；「技能」現在就有（可以用自己裝的技能），所以留在它左邊。哪些專案有「專案設定」照 `useSettingsProjects` 現在的規則，不變。

不採用的做法：由 `App.tsx` 畫這一列。它不知道專案有沒有 Speclink、封存了幾個，要把這些狀態往上搬。

### D2：切換檢視放在標題後面

`KanbanBoard` 與 `RoadmapView` 加一個可省略的 `titleExtra`，直接交給 `PageHeader` 的 `badge`（接在標題後面同一列）。Speclink Herd 改用它放切換，不再給 `viewSwitch` 與 `description`；`description` 在 `RoadmapView` 改成可省略。Desktop 照舊用 `viewSwitch`。

`BoardViewSwitch` 加可省略的 `variant: "views"`：外框 34px、每顆 28px、有圖示（`Columns3`、`Route`、手動驗收由宿主給 `Hand`）、選取時主色字。對應 `TabsList` 的新變體 `views`。數量標籤加可省略的 `countTone: "manual"`，用 `SEMANTIC_SURFACE.manual`。三個檢視共用同一個標題列，切換時位置不動，焦點接續的規則不變。

### D3：agent 那一段接在卡片底部

`CardFooterSlot` 改成貼齊卡片左右與底部，上方一條分隔線、底色 `bg-sidebar`。裡面由上到下是：一個以上的 agent（彼此用分隔線隔開）、下一步或開工、停下來的原因。

`AgentLine` 不再是 `Card`，拿掉外框與底色：第一行是標誌、編號標籤、圓點與狀態文字，右邊是展開、「⋯」與關閉；第二行是正在做的事，等使用者或出錯時換成狀態的顏色。點第一、二行進入它的終端機，滑過有主色淡底。`Screen` 與傳一句話的輸入框在下面。專案頁的一格（`AgentCard`）用同一個 `AgentLine`，上面是名稱。

討論欄的「＋」移到數量右邊，用討論欄的顏色；「全部開工」仍在數量左邊。欄寬不到 235 時「全部開工」不畫標誌，標題才放得下。

### D4：會送給誰寫在按鈕的提示裡

`NextStep` 在卡片與路線圖上不再寫「開新的」「送給 t18k」：會開新的時，按鈕帶那一種 agent 的標誌；送給現有的時沒有標誌，那個 agent 就在按鈕上面。兩種都把完整的說法放在 `title` 與 `aria-describedby`。不能按的原因、開工中、剛送出、在等什麼，照舊寫成看得見的文字。

右欄（`SideDetail`）的 `NextStep` 維持寫在旁邊，那裡的按鈕離 agent 比較遠。分別由 `NextStep` 的可省略欄位 `note: "beside" | "tooltip"` 決定，預設 `beside`。

### D5：路線圖的動作放進變更那一欄

`RoadmapView` 拿掉固定在右邊的動作欄。有動作時，變更那一欄左邊是名稱與狀態、右邊是動作，最窄從 200 改成 420。整列仍然可以點：名稱的按鈕用偽元素撐滿整列，動作疊在上面。依賴線、圓點與停在一列時亮起路線的行為不變。

新增可省略的 `renderStationNote`：接在狀態後面的一段（「4/8 · 進行中 · 2.3 依更新時間加權」）。

Speclink Herd 給的內容：

- 動作：每個 agent 一顆 `AgentChip`（標誌、編號、圓點），有下一步時排在後面；沒有 agent 時是「開工」或下一步，加「⋯」。放不下時換行
- 說明：點這一列會進入的那個 agent 正在做的事；它在等使用者或出錯時接狀態文字，換成狀態的顏色。其他 agent 正在做的事在各自膠囊的滑鼠提示裡
- 尚未轉出的刀：「寫提案」，或正在寫的 agent 的膠囊

「⋯」的內容和看板卡片相同，所以一起放「退回提案中」；`RevertChange` 本來就在 `BoardView`，兩個檢視共用。

### D6：手動驗收的卡片

標題列以下的內容置中，最寬 860。每個變更一張 `Card`：

- 標題列（`bg-sidebar`）：名稱、階段標籤（`StatusPill`，用 Desktop 的階段顏色）、在做它的 agent（`AgentChip`）、開終端機的圖示鈕
- 還在等程式寫完的，多一列鎖頭與「程式還沒寫完，剩 3 項任務，t18k 正在做。寫完就能試。」
- 每一項：任務編號標籤、標題、做法與怎樣算通過，右邊是「通過」「有問題」「請 agent 代測」。卡片窄於 640 時按鈕換到下一行。編號取自 `splitTaskText` 的 `number`，沒有編號的任務不畫標籤
- 處理或代測這一項的 agent（`AgentLine`）、回報問題的輸入框排在文字下面
- 最後一列是「規格怎麼寫」，右邊寫「2 個情境」，整列都可以按

情境數要讀規格才知道，所以規格改成畫出卡片時就讀，不等展開；`useSpecs` 本來就跟著看板的讀取次數重讀，不多一個監看。情境數用 `parseSpecSections` 切出新增與修改的需求後相加，不含移除的需求。讀不到時不寫數量，展開後寫原因。

### D7：啟用頁是一張卡

標題「docs-site 還沒有用 Speclink」與一句說明，下面一張 520 寬的卡：「放在這個專案裡」、一排勾選 agent、一行寫出會建立什麼、「啟用」。卡片下面是文字按鈕「先不用，只開 agent」。

原本逐列列出的檔案收成一行，內容不少：`speclink/`、`.speclink.yaml`、`.gitignore` 加一行，與勾選的 agent 的技能。已經有規格資料夾時，這一行寫沿用，或從 `openspec/` 改名。沒有安裝的 agent 仍可勾選，名稱後面以灰字寫「沒有安裝」。找不到 `speclink` 指令的提示、啟用失敗的原因與啟用後問從哪裡開始，內容不變，照同一個寬度排。

## Implementation Contract

**行為**：照各規格的需求。

**共用元件的新欄位**（都可省略；沒有給時輸出的樣式類別和現在相同）

| 元件 | 欄位 |
| --- | --- |
| `KanbanBoard`、`RoadmapView` | `titleExtra` |
| `RoadmapView` | `renderStationNote`；`description` 變成可省略 |
| `BoardViewSwitch` | `variant: "views"`；`extra.icon` |
| `TabsList` | 變體 `views` |
| `TabsTrigger` | `countTone: "manual"` |

`RoadmapView` 給了 `renderStationAction` 或 `renderCutAction` 時，動作畫在變更那一欄；兩個都沒有給時，列的結構和現在相同。

**失敗時**

- 看板讀不到：上方一列照常，「已封存」不寫數量，原因照舊寫在內容區
- 規格讀不到：「規格怎麼寫」不寫數量，展開後寫原因

**怎麼確認完成**

- `npm test -w packages/ui`：新欄位，以及沒有給時的結構；`RoadmapView` 沒有動作時的既有測試不必修改
- `npm test -w apps/herd`：看板、路線圖、手動驗收、專案頁、開工與整批開工，加 jest-axe
- `npm test -w apps/desktop` 與 `npm test -w apps/server-web`：不必修改測試就通過
- 1400×780 的視窗截圖和設計稿的「看板」「路線圖」「手動驗收」「沒有Speclink」並排，亮色與深色各一次；「規格」「手冊」「已封存」也截圖確認

**範圍**

- 範圍內：專案主區的上方一列、三個檢視、專案頁與啟用頁
- 範圍外：整頁詳情、右欄、技能跳窗、設定與專案設定

## Risks / Trade-offs

- [按鈕旁邊不寫會送給誰，使用者可能沒注意到開了新的] → 標誌只在會開新的時出現，提示寫出全文；規格寫明這個對應
- [路線圖的變更欄變寬，小視窗要橫向捲動] → 波次欄仍是 88，變更欄的最窄寬度只在有動作時變成 420；主區 1130 寬時放得下 8 波
- [手動驗收畫出來就讀規格，變更多時多讀檔案] → 只讀有手動任務的變更，和展開後讀的是同一批檔案
- [改 `TabsList`、`RoadmapView` 影響 Desktop] → 既有測試固定沒有給時的結構，兩個前端的測試都要跑
- [專案名稱從主區拿掉，看不出在哪個專案] → 左欄的方塊填滿主色並有淡底；路徑在左欄的滑鼠提示裡
- [Windows 與 Linux] → 沒有平台差別；上方一列在三個平台都是拖動視窗的區域
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
