## Context

2026-12-25 查證的事實：

- `DetailShell` 固定是三欄：240px 文件清單、置中 768px 的內容、200px 本頁目錄；`ChangeDetailPage` 與 `DiscussionDetailPage` 都畫在裡面
- 文件清單是 `TabsList` 的 `tree` 樣式，內容由 `Tabs` 切換，所以清單換成橫排不影響內容
- `TaskList` 的群組卡沒有收合；`TicketView` 一次顯示一站，已有嚴重度、已接受與輪次
- 終端機的貼上在 `apps/herd/src/terminal/paste.ts`，會去掉控制字元，並用貼上標記包住，不會自己送出
- `add-herd-terminal` 的終端機在容器尺寸改變時重算欄數；背景的終端機會保留
- agent 照順序做任務是實作技能的規定；引擎沒有「正在做哪一項」的紀錄

## Goals / Non-Goals

**Goals:**

- 回答 agent 的問題時，需要的內容就在旁邊
- 詳情的內容只有一份，兩種版面都用它

**Non-Goals:**

- 在右欄回答品質關卡的發現：答案要在終端機選，避免兩邊不同步
- 在右欄修改內容：請 agent 改
- 拖曳調整兩邊的寬度：先用固定的比例，試用後再決定
- 規格與手冊的頁面、「查規格和手冊」：`add-herd-document-pages`
- 改變 Desktop 的版面

## Decisions

### D1：同一個詳情元件多一種版面

`ChangeDetailPage` 與 `DiscussionDetailPage` 多一個可省略的 `layout`，值是 `"page"`（預設）或 `"column"`。`DetailShell` 依它決定排法；資料的載入、文件的判斷與內容元件完全共用。

`"column"` 時：文件清單用 `TabsList` 新的 `strip` 樣式橫排，放不下時橫向捲動；不畫閱讀卡的外框、身分區、本頁目錄、出處與排程；數字格只在任務與品質；工具列的兩個批次動作移到「⋯」。

不採用的做法：在 `apps/herd` 另排一份右欄。之後 Desktop 改詳情，兩邊會走樣；使用者已經退過一次自創樣式。

### D2：任務群組的收合與標記

`TaskList` 多兩個可省略的欄位：`collapseDone`（做完的群組預設收成一行）與 `active`（`{ ordinal, label }`，在那一列畫標籤）。使用者打開或收起的群組在同一份任務裡記住。Desktop 都沒有給，畫面不變。

`active` 由前端推算：agent 的技能是實作、狀態是工作中時，取第一項還沒完成、不是手動的任務。一個變更有好幾個實作中的 agent 時，只標最早開的那個。

不採用的做法：請 agent 回報正在做哪一項。要改技能，也只有新版技能才有。

### D3：品質合成一頁

新元件 `QualityDoc` 吃兩站的紀錄，沿用 `TicketView` 拆出來的發現卡。最新一輪：每站各取自己的最後一輪，合在一起後依嚴重度排序，同級時審查在前。較早的輪次依站與序號收成一行。

`"column"` 版面用它取代「審查」與「驗證」兩份；`"page"` 維持兩份。

### D4：主區分成兩邊

`App.tsx` 在終端機卡右邊放 `SideDetail`，內容由 `Row.work` 決定：有變更取變更，否則取討論。寬度：做變更時占主區的 44%、介於 420 與 640px；討論時占 36%、介於 380 與 560px。主區扣掉右欄後放不下 80 欄時收起。

終端機卡的 DOM 位置固定，右欄的出現與消失只改變它的寬度，不重新掛載終端機，輸入與輸入法不受影響。

使用者收起的選擇與每個 agent 看到哪一份文件，都只記在這次執行期間。

### D5：放大沿用整頁詳情

放大時把同一個變更與目前的文件推進 `add-herd-detail-pages` 的詳情堆疊，並記下是從哪個 agent 來的，左上角的按鈕因此寫「終端機」。`ChangeDetailPage` 的目前文件改成可以由外面指定（`tab` 與 `onTabChange`，都可省略）。

### D6：最下面那一列

`WorkBar` 顯示 agent 的一行與 `NextStep`。和卡片不同，按鈕一直在：不能按時停用，原因來自同一份規則。「做完接什麼」取任務全部完成時規則會建議的那一步。

### D7：交給 agent 只貼上，不送出

`SendSelection` 在右欄內有選取時，於選取的結尾上方出現。內容的格式：

```
<檔案的相對路徑>「<最近的標題>」
> 選到的文字，每行前面加 >
```

結尾空一行。超過 4,000 個字時截斷並加上「（後面省略）」。貼上走既有的 `Session.paste`；`Row.state` 是等使用者，或連線不正常時不貼。

不採用的做法：直接送出。使用者還沒有寫要它做什麼。

### D8：沿用的元件

`ChangeDetailPage`、`DiscussionDetailPage`、`TaskList`、`Tabs`、`Badge`、`Button`、`Callout`、`DropdownMenu`、`EmptyState`。`@speclink/ui` 新增 `QualityDoc` 與 `TabsList` 的 `strip` 樣式。

## Implementation Contract

**共用元件的新欄位**（都可以省略，沒有給時和現在相同）

- `ChangeDetailPage`、`DiscussionDetailPage`：`layout`、`tab`、`onTabChange`
- `TaskList`：`collapseDone`、`active`

**行為**

- 沒有新的 Tauri command；讀寫沿用 `add-herd-detail-pages` 的那一組
- 右欄只讀目前那一個變更或討論；切換 agent 時先保留上一份的畫面，讀完再換
- 右欄裡的快捷鍵與捲動不影響終端機；點終端機後焦點回到終端機

**失敗時**

- 讀不到內容：右欄顯示原因，終端機照常可用
- 貼不進去：文字保留選取狀態，說明原因

**怎麼確認完成**

- `npm test -w packages/ui`：兩種版面的內容相同、`"page"` 的 DOM 和以前相同、收合與標記、品質合成的排序與空的情況
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe；終端機在右欄出現與消失時沒有重新掛載
- `npm test -w apps/desktop`：詳情頁的測試不變

**範圍**

- 範圍內：右欄、一欄版面、品質合成一頁、放大、交給 agent
- 範圍外：品質關卡的流程、技能的內容、引擎與 CLI

## Risks / Trade-offs

- [改到 Desktop 的詳情頁] → 新欄位都可省略；以現有的詳情頁測試確認沒有變化
- [右欄讓終端機變窄，agent 的畫面重排] → 只在放得下 80 欄時才顯示
- [標出的那一項不是 agent 真正在做的] → 只是提示；任務一勾就會移動，不影響任何動作
- [貼上的文字含有特殊字元] → 沿用貼上的處理，去掉控制字元；一律不送出
- [Windows 與 Linux] → 版面以寬度判斷，不分平台；檔案路徑由 Rust 給，不在前端組
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
