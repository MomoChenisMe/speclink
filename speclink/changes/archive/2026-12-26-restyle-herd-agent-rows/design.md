## Context

以 `add-herd-terminal-tree` 與 `restyle-herd-project-view` 做完之後為起點，現況是：

- 左欄的一列由 `TerminalRow` 畫：agent 兩行，第二行是 `stepText`（做法的名稱、agent 回報的訊息，或 agent 的種類）；一般終端機一行
- 狀態由 `stateLabel` 轉成文字與顏色，圓點是 `@speclink/ui` 的 `StatusDot`。它的 `pulse` 只有左欄在用；看板的 `AgentLine`、路線圖的 `AgentChip`、終端機卡與搜尋的 `RowState` 畫的是不動的圓點
- 任務進度、審查、驗證與 worktree 在看板的資料裡（`Board` 的 `changes` 與 `discussions`）。主區的看板用 `useBoard` 讀；有 agent 標記變更的專案另外掛一個不畫東西的 `FollowWork`，用 `useFollowedBoard` 讀，後端以 `work-changed` 通知改變
- `speclink-herd-core` 的 `rows::row` 把 herdr-core 的一筆終端機轉成 `Row`；`Terminal::command` 拿得到前景程式的 `argv`，現在只用來認 agent
- 一般終端機的圖示一律是 lucide 的 `SquareTerminal`

左欄寬 268，一列可用 252；縮到第 4 層時，名稱與第二行只剩約 130px。

## Goals / Non-Goals

**Goals:**

- 只看左欄就知道每個 agent 做到哪裡、誰在等使用者
- 同一種狀態、同一個階段，在左欄與看板長得一樣
- 分得出一般終端機在跑什麼
- 看板的卡片不重複寫轉圈圈已經說明的事

**Non-Goals:**

- 改成一行：名稱會更短，兩行時已經有列分不出來
- 轉圈圈用金色：和代表在等使用者的橘色太接近
- 彩色的程式圖示：彩色留給 agent，左欄才能一眼分出兩者
- 照搬 Herdr 的 124 種程式：多半用不到，之後要加一種只多一筆
- 看板卡片上做法的文字、專案頁、終端機卡與搜尋結果的排版：不變
- 在看板卡片的 agent 那一列放階段圖示與進度：同一張卡片上面已經有進度條、數字與審查的章
- 改路線圖的排版：`restyle-herd-project-view` 已經縮成膠囊，也已經拿掉「停下來之後才有下一步」
- 終端機右邊的看板清單（`add-herd-side-board`）拿掉下一步那一列：那裡的 agent 沒有自己的「⋯」，項目沒有地方併
- 收起的那一行寫出有幾個在工作中：`add-herd-terminal-tree` 只寫在等與出錯的
- 替「併入新需求」「提交」「封存」「合併」做圖示：顯示階段，名稱在提示裡
- 使用者自己加程式圖示：沒有人要求

## Decisions

### D1：轉圈圈做在共用的狀態圓點裡

`StatusDot` 的 `pulse` 換成 `busy`：畫成一個圓環，外徑 12px、框 2px，一段是本色，其餘是本色的 25%，用 Tailwind 的 `animate-spin`；`motion-reduce:animate-none` 時停住，仍是圓環。圓環用負的外距讓它只占 8px，和圓點一樣大，所以左欄的小箭頭、編號與關閉按鈕都不必移動。

`StatusPillLabel` 多一個可省略的 `busy`。`stateLabel` 在 `working` 時給 `busy: true`，畫圓點的地方把它傳給 `StatusDot`：`TerminalRow`、`RowState`（終端機卡、搜尋、工作列與詳情頁都用它）、`AgentLine` 與 `AgentChip`。手動驗收的「正在處理」「代測中」由 `CheckAgents` 自己組狀態，也給 `busy`。

不採用的做法：在 `TerminalRow` 另外畫 lucide 的 `LoaderCircle`。同一個 agent 在左欄轉、在看板卡片上不轉，像是兩種狀態。

### D2：一個函式決定第二行寫什麼

新的 `apps/herd/src/rowProgress.ts` 有一個沒有畫面的函式 `rowProgress(row, board)`，依序判斷，回傳其中一種或 null：

1. 一般終端機、在代測手動任務（`isTest`）、還沒有看板資料：null
2. 標籤有變更：在 `changes` 裡找到時是 `{ kind: "change", change, stage }`，找不到是 null
3. 標籤有討論，做法是 `speclink-propose`：`{ kind: "proposing" }`
4. 標籤有討論：在 `discussions.active` 裡找到時是 `{ kind: "discussion", rounds }`，找不到是 null

`stage` 用 `changeStage`；做法是 `speclink-propose` 時一律是 `proposed`。null 時照舊寫 `stepText`，所以第一次讀完之前、專案沒有看板、變更已經封存時，都不會空一行。

以標籤為準，不看 `inWorktree` 或 `focus`：左欄的名稱也是取標籤，兩行才會說同一個變更。worktree 的圖示看 `change.worktree`，和看板的卡片相同。

### D3：看板的資料由 FollowWork 往上交

`FollowWork` 多一個 `onRead(path, board)`，每次讀到新的就交給 `App`；`App` 以專案路徑記住最後一份，經 `ProjectColumn` 交給 `TerminalRow`。讀不到時 `useFollowedBoard` 本來就保留上一份，不會把進度清掉，也不在左欄顯示錯誤。

- 要掛 `FollowWork` 的條件從「有 agent 標記變更」放寬成「標記變更或討論」，仍然排除一般終端機
- 後端 `keep_sharing` 監看的專案也放寬成兩者；寫給 flockbell 的內容仍只有標記了變更的 agent，`list_changes_at` 也只讀那些專案。監看的是整個規格資料夾，討論多了回合會通知
- 只有討論的專案不把下一步交給 flockbell：沒有標記變更的 agent 時不呼叫 `offerSteps`

不採用的做法：

- 左欄自己讀看板：打開設定時左欄會換掉，每次回來都要重讀，而且和 `FollowWork` 重複讀同一份
- 由 core 把進度放進 `Row`：`Row` 每次終端機有變動就送一次，審查與驗證是否過期要另外讀檔與問 git，會拖慢整份清單

### D4：第二行怎麼畫

新的元件 `RowProgress` 放在 `NavItem` 的 `detail`。依序是階段圖示（有審查或驗證的狀態時換成印章與盾牌）、分支圖示、數字；要使用者處理時接「·」與狀態文字。

- 圖示 14px。`NavItem` 會把裡面的 svg 一律設成 16px，由 `RowProgress` 的外層指定回來
- 平常各用自己的顏色；要使用者處理時不給各自的顏色，跟著 `StatusText` 的狀態色
- 圖示與數字這一段可以被截掉，狀態文字不可以。第 4 層又有兩個章、worktree 與狀態文字時約缺 20px，截掉的是數字
- 滑鼠提示照舊是「實作 · 工作中」。做法的名稱與狀態以只給螢幕閱讀器的文字寫在這一列裡；每個圖示有自己的名稱，取自 `@speclink/ui` 的字典（`stage.*`、`REVIEW_LABEL_KEY`、`VERIFY_LABEL_KEY`、`card.worktree`）
- 不用 `IconStamp`：它每顆圖示各有一個提示框，會和這一行的提示同時出現

### D5：階段的圖示只留一份對照

燈泡、鎚子與勾的對照現在在 `KanbanBoard` 與 Desktop 的系統匣面板（`TrayPanel`）各有一份。移到 `packages/ui/src/stage.ts` 成為 `STAGE_GLYPH`，兩處改用它，左欄也用它，不多出第三份。兩處的畫面不變。

顏色沿用 `STAGE_ICON`、`DISCUSSION_TONE`、`SEMANTIC_TONE.inProgress`、`REVIEW_TONE` 與 `VERIFY_TONE`，圖示沿用 `REVIEW_ICON` 與 `VERIFY_ICON`。討論用 lucide 的 `MessageSquareText`，和看板的討論欄相同。

### D6：由 core 認出執行的程式

新的模組 `apps/herd/core/src/tools.rs` 有一個函式 `tool(command)`，輸入是執行時的指令，回傳 14 種之一或 `None`。`Row` 多一個 `tool`，只有一般終端機才有；`None` 時不寫進 JSON，前端的型別是可省略的 `tool`。

`rows.rs` 先看前景程式現在的 `argv`，認不出來時才看 `Terminal::command`。後者在參數都是空字串時會改看開終端機時的指令（Pi 會蓋掉自己的參數），但 npm 也把參數清成空字串，整句寫在自己的名稱裡：以 `zsh -c "cd web && npx vite"` 開的，開的時候的指令是 `zsh`，只看它就認不出 Vite。`Terminal::command` 本身不改：重新打開 agent 時要從它找回模型，那時要的正是開的時候的指令。

判斷的順序：

1. 取 `argv[0]` 的檔名，去掉 `@` 之後的套件版本與副檔名，轉成小寫，查對照表
2. 查不到而且 `argv[0]` 含有空白時，以空白拆開，連同後面的參數當成新的 `argv` 再查一次。npm 與 Redis 會把整句寫成程式的名稱。第一個字沒有路徑的分隔符號時就是這種整句，直接從這一步開始：`npm exec vitest run packages/git` 的最後一段是 `git`，先照第 1 步會認錯。拆開時去掉每一段外面的括號：Vitest 把自己的名稱改成 `node (vitest)`。路徑的空白後面還有分隔符號時不拆，空白是資料夾名稱的一部分，例如 `/Users/me/Go Projects/bin/server`
3. 認出來的是執行別人的：`node`、`bun`、`bunx`、`npx`、`npx-cli`、`pnpx`，或後面接 `exec`、`x`、`dlx` 的 `npm`、`pnpm`、`bun`，就看後面第一個不以 `-` 開頭的參數；認得出來就用它，否則用原本的

| 種類 | 檔名 |
| --- | --- |
| node | `node` |
| npm | `npm`、`npx`、`npm-cli`、`npx-cli` |
| pnpm | `pnpm`、`pnpx` |
| bun | `bun`、`bunx` |
| vite | `vite` |
| vitest | `vitest` |
| typescript | `tsc`、`tsx`、`ts-node` |
| rust | `cargo`、`rustc`、`rustup` |
| python | `python`、`python2`、`python3`、`ipython`、`pip`、`pip3`、`uv`、`uvx` |
| go | `go` |
| postgresql | `postgres`、`psql`、`pg_ctl` |
| redis | `redis-server`、`redis-cli` |
| docker | `docker`、`docker-compose` |
| git | `git` |

放在 core：判斷要看 `argv`，它現在不送到前端，裡面可能有密碼或金鑰，沒有必要送。

認不出來或認錯的情況接受：Vitest 的子程序可能把自己的名稱改成測試檔名，`npm run dev` 看不出會執行什麼，`npx -p vite tsc` 會認成 Vite（選項自己的值被當成要執行的程式）。

不採用的做法：改讀終端機的名字或標題。那是使用者或 agent 取的，`ahv-vite` 可能早就在做別的事。

### D7：程式圖示是寫在程式裡的向量

新的 `apps/herd/src/toolIcons.tsx` 有 14 筆，每筆是產品名與一個 `path`，取自 simple-icons 16.41.0（CC0-1.0），檔頭寫出處與授權，做法和 `agentIcons.tsx` 註明 lobehub 相同。14 個的來源檔名依序是 `nodedotjs`、`npm`、`pnpm`、`bun`、`vite`、`vitest`、`typescript`、`rust`、`python`、`go`、`postgresql`、`redis`、`docker`、`git`。

寫成 `path` 而不是圖檔：單色圖示要跟著深淺外觀換色，`img` 做不到。不安裝 simple-icons 套件：只用 14 個，而且它每個大版本都會移除一些品牌。

`AgentIcon` 多一個可省略的 `tool`；一般終端機有 `tool` 時畫它，無障礙名稱是產品名，否則照舊是 `SquareTerminal`。畫出一個終端機的地方都傳入 `row.tool`：`TerminalRow`、`RowTitle`（終端機卡）、`AgentLine`（專案頁的一格）。搜尋只列 agent，沒有一般終端機；選單裡的「終端機」不傳，照舊是線條圖示。

### D8：看板上的狀態文字只在要使用者處理時寫

`AgentLine` 預設只畫圓點或轉圈圈。要使用者處理時（`needsUser`），第二行寫成「品質關卡 · 在問你問題」，整行是狀態的顏色，和左欄同一個排法：太窄時截短的是正在做的事，不是狀態文字。其他時候狀態文字放在滑鼠提示（「實作 · 工作中」）與只給螢幕閱讀器的文字裡。

`AgentLine` 多一個可省略的 `writesState`，專案頁的一格（`AgentCard`）與手動驗收（`CheckAgents`）給它，維持在第一行寫出狀態文字：專案頁沒有別的地方看得出進度；手動驗收寫的是「正在處理」「處理好了」，圓點說不出來。

預設是不寫，所以 `add-herd-side-board` 的看板清單不必另外改就和看板一樣。

不採用的做法：連「實作」也拿掉，改放左欄的圖示與進度。卡片上半部已經有進度條、數字與審查的章，只有這幾個字看得出 agent 現在是在實作還是在跑品質關卡。

### D9：沒有下一步可按時，卡片的選單併進 agent 的選單

看板卡片最下面一列是 `NextStep`：左邊是建議的那一顆或原因，右邊是「⋯」。agent 還在忙，或這個階段沒有建議的下一步時，左邊只有「停下來之後才有下一步」或是空的，整列拿掉。

不能只把整列藏起來：「⋯」裡有「看整頁詳情」（`herd-detail-pages`）、其他技能（`herd-start-work`）與「退回提案中」（`herd-board`），規格都要求卡片上要有。所以把 `NextStep` 裡的選單項目抽成一個元件，兩種情況共用：

- 有那一列時，照舊放在它右邊的「⋯」
- 沒有時，放進 `CardAgent` 的「⋯」，排在「複製編號」之後、換成別的變更那一段之前，前後各一條分隔線；內容、能不能按與寫出的原因都不變

放進哪一個 agent：`toEnter(agents)`，也就是點這張卡片會進入的那一個。兩種情況由 `CardFooter` 一起畫，它記住這時放著卡片項目的是哪一顆「⋯」：

- 從「更多技能」打開技能跳窗、關掉之後，焦點回到打開它的那一顆；跳窗開著時 agent 開始忙、那一顆不在了，就回到換過去的那一顆
- 那一列因為 agent 開始忙而消失時，還在那一列或它的選單裡的鍵盤焦點，移到換過去的那一顆，不會掉到頁面最前面

要不要那一列由 `panelRules.ts` 的一個函式決定，看板與路線圖用同一份。沒有 agent 在做，或正在開工、排著等開工時一律有。其他時候：下一步的對象是 `busy`、那個 agent 又在工作中或在等使用者時不要，沒有建議的下一步時也不要，即使剛從選單送出別的技能，或 agent 出錯了；這時不能送的原因寫在「⋯」的每一項旁邊。有建議的下一步時，出錯、看不出它在做什麼與剛送出建議的下一步時照舊有那一列。討論的卡片相同。

不採用的做法：留著那一列，只拿掉文字。卡片上會有一整列只有一顆「⋯」。

## Implementation Contract

**行為**：照 `herd-app`、`herd-terminal`、`herd-start-work`、`herd-project-page` 與 `herd-board` 的需求。

**資料**

| 項目 | 內容 |
| --- | --- |
| `Row.tool` | 可省略；`node`、`npm`、`pnpm`、`bun`、`vite`、`vitest`、`typescript`、`rust`、`python`、`go`、`postgresql`、`redis`、`docker`、`git` 其中一個 |
| `rowProgress(row, board)` | `{ kind: "change", change, stage }`、`{ kind: "discussion", rounds }`、`{ kind: "proposing" }` 或 null |
| `StatusDot` | `tone` 與可省略的 `busy`；`pulse` 移除 |
| `StatusPillLabel` | 多一個可省略的 `busy` |
| `STAGE_GLYPH` | 三個階段各自的圖示元件 |
| `AgentLine` | 多一個可省略的 `writesState`；沒有給時只在要使用者處理時寫出狀態文字 |

`argv` 不送到前端。沒有新的 Tauri 命令，也沒有新的設定。

**失敗時**

- 看板讀不到：保留上一份；從來沒讀到時第二行寫文字。左欄不顯示錯誤
- 監看掛不上：和現在的 flockbell 進度相同，定時重試，恢復後補讀
- `argv` 是空的、只有空字串或認不出來：`tool` 省略，畫終端機圖示

**驗收**

- `cargo test -p speclink-herd-core`：`tools` 逐列對規格的範例表；只標記討論的專案改變時會通知，而且不寫給 flockbell
- `npm test -w apps/herd`：`rowProgress` 的四種判斷、左欄的圖示、數字、顏色、提示與無障礙名稱、讀不到時的文字；看板的卡片在忙、在等、出錯、剛送出時各有沒有最下面那一列，與「⋯」裡的項目一項都沒有少；jest-axe 沒有新的問題
- `npm test -w packages/ui`：`busy` 畫成圓環、減少動態效果時不轉、大小仍占 8px
- `npm test -w apps/desktop`：系統匣面板的測試不必修改就通過

**範圍**

- 範圍內：左欄的列、所有畫 agent 狀態圓點的地方、一般終端機的圖示、階段圖示的對照、看板卡片下方 agent 與下一步那兩列
- 範圍外：列的排法與收合、看板卡片上半部的內容、路線圖的排版、flockbell 的內容、`argv` 以外判斷程式的方法

## Risks / Trade-offs

- [只看圖示不知道意思] → 圖示、顏色都和看板欄位相同，滑鼠提示寫出做法的名稱
- [`add-herd-terminal-tree` 或 `restyle-herd-project-view` 最後的寫法和這裡寫的不同] → 開工時先讀它們封存後的規格與程式；這次的「每一列顯示編號、狀態與正在做的事」以 `add-herd-terminal-tree` 的文字為底
- [`add-herd-lead-button` 也改「正在做的事優先取 Speclink 的標籤」] → 已記成它的前置，它開工前把這次改過的情境併進去
- [`add-herd-side-board` 同時在改 `NextStep`] → 兩邊改的是不同的部分（它改會送給誰的說法，這次抽出選單項目）；後合併的那個處理衝突
- [agent 的「⋯」變長] → 選單本來就會捲動；它自己的項目仍排在最前面
- [選單開著時 agent 剛好開始忙，那一列連同選單一起消失] → 不會送出使用者沒有選的項目；焦點移到 agent 的「⋯」，再按一次就是同樣的項目
- [選單開著時 agent 剛好停下來，併進來的項目移回卡片自己的「⋯」] → 選單照新的內容重畫，不會送出使用者沒有選的項目
- [很多列同時轉圈] → `animate-spin` 只改 `transform`，由顯示卡處理，不觸發排版
- [左欄讀看板的次數變多] → 只多了只有討論的專案；其他專案沿用 `FollowWork` 已經讀到的那一份
- [Windows 的程式名稱帶 `.exe`、路徑用反斜線] → 檔名同時以 `/` 與 `\` 切開，去掉副檔名；測試在三個平台上都用字串比對，不依賴 `Path` 在當下平台的規則
- [品牌圖示的商標] → 只用來表示正在執行那個程式，不改圖形；授權與出處寫在檔頭

## Open Questions

沒有未決的問題。
