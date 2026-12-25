## Context

左欄由 `apps/herd/src/components/ProjectColumn.tsx`（專案標題、搜尋、底部兩項）、`TerminalRow.tsx`（一列）與 `ProjectMenu.tsx`（小箭頭的選單）組成，元件都取自 `@speclink/ui`。一列的內容由 `apps/herd/core/src/rows.rs` 算好。

2026-12-25 對照設計稿查到的落差：

- `agentIcons.tsx` 把四家的標誌都畫成 `currentColor`，所以沒有顏色
- 專案標題用 `SectionHeader`，它是分組的小標（12px 灰字），只有名稱是按鈕
- hc 的每一筆終端機都有 `parent`（開它的終端機編號），`hc.rs` 已經讀進來，但 `rows.rs` 沒有送到前端，列只依開啟先後排
- 狀態文字一直寫在第二行右邊，把正在做的事擠短

設計稿的尺寸：左欄 268，專案列高 34、方塊 22，agent 列左內距 16、標誌 16、編號 11px 等寬字灰底，圓點 8，專案之間 12。

使用者的兩個決定：排版照設計稿、元件一律用 `@speclink/ui` 那一套；和現行規格抵觸時改規格（左欄的狀態文字是其中一處）。設計稿沒有畫階層，畫法由討論定案。

## Goals / Non-Goals

**Goals:**

- 左欄和設計稿並排時，顏色、尺寸、圖示與位置相同，亮色與深色都是
- 看得出哪個終端機是誰開的
- 專案整列都可以點

**Non-Goals:**

- 左欄拖曳調寬：使用者只要求終端機與右欄之間
- 收合專案或子終端機：設計稿沒有，也沒有人要求
- 專案名稱旁的雲朵圖示（規格在團隊的伺服器）：討論已定不在這一系列
- 終端機卡標題列的樣子：使用者要維持現在的，只有標誌跟著換成彩色
- `speclink-herd.task` 標籤與規則檔：`fix-herd-work-labels`
- 主區的看板、路線圖、專案頁：`restyle-herd-project-view`
- 設定開著時的左欄：`restyle-herd-settings-and-dialogs`

## Decisions

### D1：彩色標誌用原廠的 SVG 檔

`claudecode-color.svg`、`codex-color.svg`、`antigravity-color.svg` 取自 `@lobehub/icons-static-svg` 1.107.0（MIT，和現在的單色版同一個來源），放進 `apps/herd/src/icons/`，`AgentIcon` 以 `<img>` 顯示，`alt` 是產品名。Codex 與 Antigravity 的漸層、遮罩與濾鏡都靠檔案裡的 `id` 互相參照，放進 `<img>` 時每一份各自獨立；直接把 SVG 寫進頁面的話，同一個畫面有十幾個標誌，重複的 `id` 會互相影響。

Pi 沒有彩色版，設計稿是深色的。它維持寫在頁面裡的 SVG，顏色固定用 `text-foreground`，所以深色外觀下是淺色，也不受按鈕或選取列的字色影響。一般終端機與認不得的 agent 照舊用 lucide 的圖示與灰字。

只改 `AgentIcon` 一處，所以左欄、終端機卡、看板、選單、搜尋與設定同時換。不採用的做法：新增 `@lobehub/icons-static-svg` 相依，它有上千個檔案，這裡只用三個。

### D2：專案列是 NavItem 的新樣式

`@speclink/ui` 的 `NavItem` 加兩個可省略的欄位：

- `variant: "group"`：高 34、名稱粗體、作用中只換底色（淡主色）不換字色
- `action`：列尾的按鈕。給了之後，外層多一個容器負責圓角、滑過與作用中的底色，按鈕與 `action` 並排在裡面，不會變成按鈕包按鈕

分支與還沒推送的數量是這一列的 `badge`，靠右、灰字，也在可以點的範圍裡。「＋」與小箭頭是 `action`，點它們不會打開專案。

`ProjectTile` 改成 22px、白底有框（`bg-background`＋`border`），並加可省略的 `active`：填滿主色、字用 `primary-foreground`。它目前只有 Speclink Herd 在用，Desktop 的方塊是另一個 32px 的按鈕，不受影響。

「目前的專案」是主區正在看的東西所屬的專案（agent、專案的頁面、整頁詳情或專案設定），設定頁開著或主區什麼都沒有時沒有任何方塊填色。整列的淡主色底只在主區是專案的頁面時出現；主區是 agent 時，淡底在那個 agent 的列上。

`SectionHeader` 因此不再需要 `title`、`onClick`、`active` 與 `note` 四個欄位，只有左欄用過它們，連同測試一起移除。

不採用的做法：在 `apps/herd` 另外寫一個專案列。專案規定要用的外觀在共用元件沒有時，加到共用元件。

### D3：標題列、底部與寬度

左欄寬從 280 改成 268。標題列高 46，右邊是放大鏡（`Button` 的 `subtle`、`icon-sm`），無障礙名稱「搜尋」，滑鼠提示「搜尋所有專案」加快捷鍵；用滑鼠按時照舊不拿走焦點。底部的分隔線下是「加入專案」（lucide `FolderPlus`）與「設定」（右邊用 `MenuShortcut` 寫 ⌘,），hc 有新版時的那一行照舊在最下面。

### D4：一列只留圓點

- 編號用 `Badge` 的 `muted` 變體加等寬字，包成 `RowNumber`，之後的看板與路線圖也用它
- `StatusDot` 加可省略的 `pulse`：工作中的圓點緩慢明暗變化（1.4 秒），系統要求減少動態效果時不動。沒有給時和現在相同
- 第二行由前端決定：`blocked` 與 `error` 寫「正在做的事 · 狀態文字」，整行用那個狀態的顏色；正在做的事可以截短，狀態文字不截短。其他狀態只寫正在做的事
- 狀態文字放進 `sr-only` 的文字與第二行的 `title`。圓點的位置在滑過時會換成關閉按鈕，所以提示不放在圓點上

`RowState` 與 `stateLabel` 不變：專案頁與終端機卡仍然同時寫圓點與文字。

`CloseButton` 蓋在圓點的位置照舊，位置配合新的內距。

### D5：階層由 core 排好

`Row` 多一個不送到前端的 `parent`，與送到前端的 `depth`（0 是最外層）。`rows::sort` 改成先依開啟的先後排好，再從最外層開始，每一列後面接著它開的那些，逐層遞迴。最外層是：沒有 `parent`，或 `parent` 不在這個專案的清單裡（已經結束、在別的專案、不在左欄）。

`parent` 來自 hc，是外部資料：互相指成一圈時，沒有輪到的列排在最後、`depth` 是 0，不會從左欄消失。

一層縮排 14px，最多縮 4 層；再深的 `depth` 照實送，畫面停在第 4 層，因為左欄只有 268。縮排是列外面的左邊距，所以選取的底色也跟著縮，看得出範圍。子終端機的無障礙名稱多一句「由 t1 開啟」，因為縮排只有眼睛看得到。

順序改了之後，兩個依「開啟先後」的地方不能再靠清單的順序：看板卡片上好幾個 agent 的排列，與點卡片時進入最早開的那一個。兩者的清單都由 `panelRules.ts` 的 `pick` 挑出來，在那裡依 `created` 排好。⌘J 與 ⌘K 用左欄由上到下的順序，跟著新的順序走。

不採用的做法：前端依 `parent` 排。左欄、⌘J 與搜尋都用同一份清單，排在 core 只有一份規則，也測得到。

### D6：專案選單

由上到下：標題「在 acme-web 開」、可以開的 agent（預設的那一個右邊寫「預設 ⌘T」）、終端機（⌘⇧T）、「關閉做完的 agent」（右邊寫幾個）與「重新打開剛關掉的」、「在 Finder 打開」（右邊寫路徑，太長時截短）、「專案設定…」、「移出清單」（右邊寫「不刪檔案」），最下面是「＋ 預設開」「模型」「思考程度」三列。

三列各是一個子選單（`DropdownMenuSub`），右邊寫目前的選擇。設計稿畫的是瀏覽器內建的下拉選單，依討論的決定換成共用元件；選單裡再放一個下拉選單，鍵盤焦點會在兩層之間跳，所以用選單自己的子選單。

`ModelPicker` 拆成模型與思考程度兩段，設定頁的 `ModelButton` 照舊把兩段放在一起。預設的是使用者自己加的 agent 時，沒有「模型」與「思考程度」兩列。每一種 agent 右邊原本的子選單拿掉，要替不是預設的 agent 選模型，到設定的「Agent」。

「移出清單」改用 lucide `FolderMinus` 與一般字色：它不刪任何東西，而且 10 秒內可以放回來。

## Implementation Contract

**行為**：照各規格的需求。

**core 給前端的狀態**：`Row` 多一個欄位，其他不變

| 欄位 | 型別 | 說明 |
| --- | --- | --- |
| `depth` | 整數 | 0 是最外層；子終端機是開它的那一列加 1 |

例：t1 開了 t2 與 t4，t2 開了 t3，`rows` 的順序與 `depth` 是 t1（0）、t2（1）、t3（2）、t4（1）。t2 結束後是 t1（0）、t4（1）、t3（0）。

**共用元件**：`NavItem` 的 `variant: "group"` 與 `action`、`ProjectTile` 的 `active`、`StatusDot` 的 `pulse` 都可省略；沒有給時輸出的樣式類別和現在相同（`ProjectTile` 除外，它換成新的外觀）。

**失敗時**

- `parent` 指到不存在的終端機：排在最外層
- 標誌的檔案載不進來：`alt` 的產品名仍在

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：上面的例子、跨專案的 `parent`、繞成一圈、移出清單後併進外層專案時的順序、`depth` 的 JSON
- `npm test -w packages/ui`：新欄位與沒有給時的樣式類別
- `npm test -w apps/herd`：左欄、選單、關閉按鈕、⌘J、看板上好幾個 agent 的順序，加 jest-axe
- `npm test -w apps/desktop` 與 `npm test -w apps/server-web`：不必修改測試就通過
- 1400×780 的視窗截圖和設計稿的「看板」「加號選單」並排，亮色與深色各一次

**範圍**

- 範圍內：左欄、專案選單、`AgentIcon`、四個共用元件
- 範圍外：主區與右欄的排版、設定頁的內容、hc 更新提示

## Risks / Trade-offs

- [只看圓點的顏色分不出狀態] → 需要使用者處理的兩種（等使用者、出錯）仍寫出文字；其他的有滑鼠提示與無障礙名稱
- [替不是預設的 agent 選模型要多走一步] → 設定的「Agent」照舊每一種都能選
- [改 `NavItem` 影響 Desktop 與 server 後台] → 既有樣式類別有測試固定，兩個前端的測試都要跑
- [階層讓開啟順序不再是由上到下] → 需要開啟順序的地方改看 `created`；規格寫明新的順序
- [Antigravity 的標誌用了十幾個濾鏡] → 是靜態圖，`<img>` 只畫一次；捲動時看有沒有變慢，列進手動驗收
- [Windows 與 Linux] → 沒有快捷鍵時不寫 ⌘；標誌與排版沒有平台差別
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
