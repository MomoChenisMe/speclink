## Context

2026-12-25 查證的事實：

- `RoadmapView` 在 `packages/ui`，只吃資料與兩個開啟的函式；一列是一整顆 `<button>`，裡面不能再放按鈕
- 線的位置靠量測圓點的 DOM 算出來，列變寬或變高時會重算
- `BoardViewSwitch` 已經有「看板」與「路線圖」兩個選項，Desktop 切換時兩種看法都保持掛載，用 `hidden` 與 `inert` 藏起來
- 路線圖的資料全部在 `read_board` 的回應裡：`changes`、`next`、`unpromotedCuts`、`planError`
- 寫提案的技能沒有指定刀時，會一次寫完所有可以寫的刀；有指定時只寫指定的
- 結論裡要等條件的刀，底下有一行 `**Waits for**`；清單的 `unpromotedCuts` 沒有這一行，要從討論記錄的全文找
- 指名了刀時，寫提案的技能把有 `**Waits for**` 的那一刀當成條件已經滿足，不會再問；所以要等的條件只有 app 這一道確認

## Goals / Non-Goals

**Goals:**

- 看著順序開工，不必在看板與路線圖之間來回找
- 按鈕的規則和看板完全相同，只是放在另一個地方

**Non-Goals:**

- 拖曳改變順序或依賴：Desktop 的路線圖也沒有；在詳情頁改
- 點沒有 agent 的列打開詳情：`add-herd-detail-pages`
- 一次寫完全部的刀：看板的討論卡已經有
- 改變 Desktop 的路線圖

## Decisions

### D1：共用元件多三個可省略的位置

`RoadmapView` 多 `renderStationAction(name)`、`renderCutAction(cut)` 與 `headerAction`：

- 有給時，表的最右邊多一欄 220px 放動作；列改成外框加上原本那顆按鈕，動作放在按鈕外面
- 給了 `renderCutAction` 時，那一列不再顯示要複製的指令
- 都沒有給時，`RoadmapView` 的 DOM 與現在完全相同，Desktop 不受影響
- 唯一兩個 app 都會變的是 `BoardViewSwitch`：切換鈕不再以 `aria-controls` 指向不存在的內容，外觀不變

不採用的做法：在一列的按鈕裡再放按鈕。HTML 不允許，鍵盤與報讀軟體會漏掉裡面那顆。

### D2：和看板共用同一份資料與同一顆按鈕

看板與路線圖同時掛載，藏起來的那一個加上 `hidden` 與 `inert`，做法和 Desktop 相同。兩邊都用 `board.ts` 的資料、`CardAgent` 的一行寫法與 `NextStep`、`StartAll`。`NextStep` 的三選一與原因文字在路線圖是展開在同一欄裡。路線圖不畫「⋯」，但仍把全部的技能交給 `NextStep`：剛收到選單裡一步的 agent 還沒開始做時，要開新 agent 的那一顆才會和看板一樣停用。

點一列的其他地方和點看板的卡片相同：有 agent 在做時進入它的終端機，有好幾個時進入在等使用者的。討論的名稱只有在有 agent 正在談時才能點，點了進入那個 agent；Desktop 是開討論的詳情，Herd 還沒有詳情頁。

目前的看法放在 `App.tsx`，所有專案共用，不寫進設定檔。

### D3：一刀一刀寫

路線圖的「寫提案」在既有的參數後面加上那一刀的變更名稱：`--from-discussion <討論> <變更名稱>`，一刀有好幾個名稱時全部列上。對象由 `planDelivery` 決定，和討論卡相同。那個 agent 在忙別的事時也和討論卡相同：沒有按鈕，寫出停下來之後才有下一步。

「正在寫」的判斷：標記了這場討論、技能是寫提案、狀態是工作中或在等使用者的 agent。它在寫時，同一場討論的其他刀停用。是哪一刀由送出時記住，連同交給了哪個 agent；記住時以這一筆為準，因為那個 agent 剛開始做時標記還沒換。它停下來、結束或沒有送到時就不再算數，同一個 agent 之後再開始寫不一定是同一刀。沒有這一筆時（app 重開後、從討論卡送出整場討論、使用者自己叫它寫）不知道是哪一刀，就在每一刀都寫出那個 agent、都停用。

要等條件的刀，按下時先用 `ConfirmDialog` 顯示 `**Waits for**` 的內容。內容由新的 command `cut_waits` 讀出：在 `board.rs` 取討論記錄的全文，找到那一刀的條目，再取它縮排底下的那一行。結論由 agent 寫，不一定照範本：冒號寫在粗體裡、沒有列點、條件列在下一層的也認。按下時才讀，路線圖平常不讀討論的全文。

不採用的做法：不帶名稱直接執行。會一次寫完整份討論，和使用者按的那一列不符。

### D4：沿用的元件

`RoadmapView`、`BoardViewSwitch`、`Button`、`ConfirmDialog`、`StatusDot`、`StatusText`。不新增 `@speclink/ui` 元件。

## Implementation Contract

**`RoadmapView` 的新欄位**

- `renderStationAction?: (name: string) => ReactNode`
- `renderCutAction?: (cut: UnpromotedCutItem) => ReactNode`
- `headerAction?: ReactNode`，放在切換鈕的左邊

**Tauri command**

- `cut_waits`：`{ project, discussion, cut }`，回傳要等什麼的文字，沒有那一行時是 null

**行為**

- 動作欄裡的點擊與按鍵不觸發開啟那一列，也不改變亮起的路線
- 停在動作欄時，那一列的路線一樣亮起
- 視窗變窄時整張表橫向捲動，動作欄固定在右邊

**失敗時**

- 送出失敗：以提示說明原因，那一列恢復原狀，和看板相同
- 讀不到討論的內容、不知道有沒有等待的條件：以提示說明原因，不送出，可以再按一次

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：有等待條件、沒有、找不到那一刀、討論不存在
- `npm test -w packages/ui`：沒有給新欄位時的 DOM 和以前相同、有給時動作在按鈕外面、線的位置在列變高後重算
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe
- `npm test -w apps/desktop`：路線圖的測試不變

**範圍**

- 範圍內：路線圖的切換、列上的 agent 與按鈕、寫一刀的提案
- 範圍外：排程的計算、開工與下一步的規則、Desktop

## Risks / Trade-offs

- [改到 Desktop 的路線圖] → 新欄位都可以省略，沒有給時走原本的路徑；以現有的 `roadmapView` 測試確認
- [三選一展開後列變高，線對不準] → 線本來就在尺寸改變時重算；補一個測試
- [寫提案的 agent 不照指定的刀] → 寫好的變更出現在它真正的波次，沒寫的刀仍留在尚未轉出，看得出來
- [Windows 與 Linux] → 只有網頁畫面與字串，沒有平台差異
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。

## 銳角檢查的結論

- **惡意的專案檔案**：寫提案的指令由討論的代稱與變更名稱組成，都來自專案檔案。代稱在送出前由後端確認是這個專案裡還沒封存的討論。變更名稱是結論裡反引號之間的文字，引擎只排除空白，所以可能含有控制字元（會被終端機當成按鍵）或以 `-` 開頭（會被技能當成參數）；有這樣的名稱時不送，按鈕停用並寫出原因。
- **讀取的範圍**：`cut_waits` 只接受清單上、規格在本機的專案，代稱要和還沒封存的討論完全相同，所以不能用 `..` 指到別的檔案；只看結論，討論當時寫的不算。
- **顯示**：等待的條件以純文字顯示，不當成 HTML。
- **預設值**：讀不到結論時不送出，因為指名了刀之後技能不會再問；那一行存在但沒有寫內容時仍然要確認，不當成沒有條件。
- **容易搞混的參數**：`cut_waits` 的討論與刀都是字串，前端以具名的欄位傳入；找不到那一刀時是沒有條件，不會讀成別刀的。
- **重複送出**：同一場討論正在開 agent、剛送出或正在寫時，每一刀都不能按；很快按兩刀時，後按的那一次被既有的檢查擋下。
