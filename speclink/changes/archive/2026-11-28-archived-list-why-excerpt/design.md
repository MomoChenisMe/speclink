## Context

`speclink list --archived --json` 的實作只有一份：speclink-core 的 `listing::archived_json`。本機 CLI 與宿主套件把它當成 `list` 命令執行，Server 的 `GET /archived` 在儲存的檢視上呼叫同一個函式，再搬成線上的 `ArchivedItem`；連到遠端的 CLI 把 `ArchivedItem` 搬回引擎的清單項，交給同一個輸出函式。

`archived_json` 先列出封存區，再對儲存交出一次批次讀取的提示：每個已封存的變更四份文件（metadata、任務清單、兩張工單）。之後逐筆讀取時，按呼叫計費的儲存（宿主套件的 `PortView`）從記憶體回答。

`whyExcerpt` 的規則也只有一份：`listing::why_excerpt(proposal)`。進行中變更的詳細清單、`show --json`、Server 的變更清單回應、Desktop 本機的看板與已封存快取都呼叫它。

Desktop 的已封存卡片已經會顯示描述列（`@speclink/ui` 的 `ArchivedList` 讀清單項的 `whyExcerpt`）。本機專案的清單項由 speclink-desktop-core 的快取帶出這個鍵；遠端專案的清單項是線上的 `ArchivedItem` 原樣攤平，線上沒有這個欄位，所以遠端的卡片沒有描述列。

提案階段量到本 repo 的封存區有 353 個已封存的變更：提案合計約 2.09 MB，任務清單合計約 2.61 MB。本機執行 `speclink list --archived --json` 約 0.11 到 0.16 秒。

同一個討論的前一個變更 `spec-list-detail-fields` 已經封存。它改過同一批檔案（`listing.rs`、協定的 `query.rs`、兩份動詞參考文件），但改的是不同的函式與不同的需求；這份設計是對著它落地之後的程式碼寫的。

## Goals / Non-Goals

**Goals:**

- `list --archived --json` 的每一項在提案有 Why 內容時帶 `whyExcerpt`，三種執行方式的值相同。
- 對儲存的呼叫數不變：一次列出封存區加一次讀取。
- `GET /archived` 的回應帶同一個欄位，Desktop 遠端專案的已封存卡片有描述列。
- 兩份動詞參考文件說明這個鍵；兩份 Node SDK 文件說明沒有 `createdById` 的項目怎麼歸到人。

**Non-Goals:**

- 不新增旗標，也不做 `list --archived --json --detail`：一個欄位不值得多一個旗標。
- 不在封存時把說明寫進 metadata：已經封存的項目沒有這一行，還是要回頭讀提案，會變成兩條路徑。
- 不輸出已封存變更的 `summary`（30 個字元的那一個）、`stage` 或其他進行中變更才有的鍵。
- 不替線上的 `ArchivedItem` 補 `created`。client-protocol 的「已封存清單的呈現輔助欄位」把它和 `whyExcerpt` 寫在一起，但這一輪沒有人要遠端的建立日期。
- 不回填 `createdById`，不提供設定建立者的動詞，匯入時也不接受「名字或信箱對應識別」的表。這個變更對建立者只寫文件。
- 不改 Desktop 本機的已封存快取與它的資料表。
- 不改 `whyExcerpt` 的規則本身。

## Decisions

### 說明那一行由 archived_item 呼叫既有的 why_excerpt 算出

`ListArchivedJson` 加一個選填欄位（`whyExcerpt`，沒有值時不序列化），放在結構的最後，所以既有鍵的相對順序不變。`archived_item` 用儲存介面讀該封存變更的 `proposal.md`，交給 `listing::why_excerpt`。讀不到提案就是沒有值。

不另寫規則，因為同一個變更封存前後的說明要一樣：封存只搬移提案，不改它的內容，用同一個函式就自然相同。

考慮過的替代做法：在 speclink-verbs 的輸出層補這個鍵。不採用，因為 Server 的回應不經過輸出層，會變成兩處各算一次。

### metadata 無法解析的項目照樣帶出說明

`archived_item` 對 metadata 的失敗一向當成「沒有章、沒有建立者、沒有來源討論、沒有自由欄位」，任務數照常輸出。`whyExcerpt` 只取自提案，和 metadata 無關，所以不加條件。

進行中變更的清單不一樣：那裡 metadata 損壞時 `whyExcerpt` 不出現，因為詳細輸出的鍵是整組一起關掉的。已封存的清單沒有「詳細」這一層，每個鍵各自依封存的文件判定，照既有的做法走比較一致，也少一個分支。這個差異寫進 verb-contract 的需求與動詞參考文件。

### 提案併入既有的批次讀取，不加提示種類

`archived_json` 交給 `Store::prefetch` 的清單，每個已封存的變更多一個 `DocRef::ArchivedArtifact`（文件是 `proposal.md`），成為第五份。`PortView::prefetch` 已經把這個種類對應到封存文件的鍵，並略過列表裡沒有的鍵，所以 speclink-host 的儲存檢視不必改。對儲存的呼叫維持一次列出與一次讀取，那一次讀取多帶每個變更的提案。

本機的檔案儲存不看提示，逐筆讀檔：每個已封存的變更多讀一個檔。

考慮過的替代做法：只在呼叫端要求時才讀提案（旗標或查詢參數）。不採用：討論已經否決多一個旗標，而且回應的形狀隨參數改變會讓 Desktop、CLI 與宿主三個讀取端各自要記得帶參數。

### 線上的 ArchivedItem 加選填欄位，GET /archived 一律帶上

speclink-protocol 的 `ArchivedItem` 加 `why_excerpt`（`whyExcerpt`；讀取時預設為沒有值，沒有值時不序列化），和 `ChangeSummary` 的同名欄位同一種寫法。舊回應沒有這個鍵時解讀成功；舊的讀取端忽略多出來的鍵。

speclink-host 的 `documents::archived_list` 把引擎清單項的值原樣搬進線上的項目。`GET /archived` 的路由不改：它問掛鉤用的命令（`list`、`archived` 是 true）與回應的版本都和現在相同。

speclink-cli 的遠端分支把線上的值搬回引擎的清單項（`to_list_archived_json`），輸出因此與本機逐鍵相同。連到舊版 Server 時值是沒有，鍵不出現。

唯一的實作落點是 `listing::archived_json`；Server、宿主套件、遠端 CLI 與 Desktop 遠端都只搬值，不重算。回歸對照是 crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs 裡本機與遠端的 `list --archived --json` 深度相等。

### Desktop 不改程式，只補測試

Desktop 遠端的已封存清單項是 `ArchivedItem` 攤平後加兩個結局欄位，線上多了 `whyExcerpt` 就自動帶到前端；`ArchivedList` 元件已經會顯示描述列。所以 apps/desktop 的產品程式碼不用改，沿用 `@speclink/ui` 既有的 `ArchivedList`，不新增元件或變體。

補一個測試釘住這條路：apps/desktop/src-tauri/tests/it/remote_data.rs 裡讀遠端已封存清單的測試，斷言清單項帶回應的 `whyExcerpt`，而回應沒有時清單項沒有這個鍵。

Desktop 本機的已封存清單走自己的快取（speclink-desktop-core 的 `cache`），用的是同一個 `why_excerpt`，不動。

### 動詞參考文件與 SDK 文件各自的落點

動詞參考文件（兩種語言）改兩處：`list --archived --json` 一節的欄位表、例子與底下的說明；`GET /archived` 每一項的選填欄位清單。

Node SDK 文件（兩種語言）在「把引擎內嵌進你的後端」一節、說明身分的兩個欄位之後，新增小節「把變更與討論歸到人」，錨點 `creator-attribution`。內容照 user-documentation 的新需求，並從「給 Agent 工具用」一節裡用 `claimed.byId` 篩選的例子連過來。

提案階段修正了討論結論的一句話：結論說「只有名字的進行中項目可以用宿主保留前綴的自由欄位記」。查證 SDK 文件「保留的鍵」一段之後，保留前綴的鍵在建立之後不能寫入，連宿主的程式也不能。所以文件改寫成：用不保留的自由欄位（`change field set`、`discuss field set`），並寫明它是任何有寫入權限的人都改得了的標籤。

## Implementation Contract

**行為**

- `speclink list --archived --json` 的每一項：提案的第一個 Why 段落有內容時多一個字串鍵 `whyExcerpt`，值是那一行去掉前後空白的原文；否則沒有這個鍵。其他鍵、值、順序不變。
- `GET /archived` 的每一項：同一個條件下多一個 `whyExcerpt`，值與上面相同。
- 連到遠端的 CLI 的輸出與本機相同；連到不送這個欄位的 Server 時沒有這個鍵，exit code 是 0。
- Desktop 遠端專案的已封存卡片在清單項有 `whyExcerpt` 時顯示描述列。

**資料形狀**

- 引擎清單項與線上項目的欄位名：序列化後都是 `whyExcerpt`，型別是字串，選填。
- 交給儲存的批次讀取提示：每個已封存的變更五份文件，順序是 metadata、`tasks.md`、審查工單、驗證工單、`proposal.md`。

**失敗的情況**

- 提案不存在、沒有 Why 段落、段落沒有內容：鍵不出現，不報錯。
- metadata 無法解析：照樣依提案輸出 `whyExcerpt`。
- 儲存讀取失敗：和現在相同，整個清單以錯誤結束（`PortView` 的既有行為），不輸出半份清單。
- 旗標用錯（`--archived` 不帶 `--json`，或和 `--specs`、`--changes`、`--detail` 並用）：和現在相同的用法錯誤。

**驗收**

- `cargo test -p speclink-core`：已封存清單項的測試涵蓋 verb-contract「各種提案內文對應的輸出」那張表的每一列、metadata 無法解析的項目、以及批次讀取的提示含每個變更的 `proposal.md`。
- `cargo test -p speclink-protocol`：`ArchivedItem` 有值與沒有值的序列化、舊回應的解讀。
- `cargo test -p speclink-host`：`GET /archived` 的項目帶 `whyExcerpt`；儲存收到一次列出與一次讀取，讀取的鍵含提案。
- `cargo test -p speclink-cli --test it remote_verb_parity`：本機與遠端的 `list --archived --json` 深度相等，且有一項帶 `whyExcerpt`；舊版 Server 時鍵不出現。
- `npm --prefix crates/adapters/speclink-node test`：`dispatch(['list','--archived','--json'])` 的項目帶 `whyExcerpt`。
- `cargo test -p speclink-desktop --test it remote_data`：遠端已封存清單項帶 `whyExcerpt`。
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs`：文件的中英對照、連結與詞彙檢查通過。

**範圍**

- 範圍內：speclink-core 的已封存清單、線上的 `ArchivedItem`、speclink-host 的已封存清單搬運、speclink-cli 的遠端分支、上列測試、四份文件。
- 範圍外：Desktop 的產品程式碼與本機快取、`whyExcerpt` 的規則、`createdById` 的寫入、匯入包的格式、任何新的旗標或動詞、`@speclink/engine` 的型別宣告（`dispatch` 的回傳值沒有個別的型別）。

## Risks / Trade-offs

- [回歸對照] 逐鍵比對已封存清單的測試會因為多一個鍵而要更新：speclink-core 的命令測試、speclink-verbs 的輸出測試（清單項的結構字面值要補欄位）、speclink-node 的 `host.spec.ts`。→ 這些更新都在任務裡點名；測試資料裡沒有提案的項目不受影響，所以只有刻意加了提案的項目會多出鍵。crates/engine/speclink-core/tests/golden 底下沒有已封存清單的輸出，不會被動到。
- [每次都多讀全部提案] 已封存清單每次都讀全部已封存變更的提案。本 repo 是 353 份、約 2.09 MB，同一次讀取原本就含約 2.61 MB 的任務清單。→ 仍然是一次批次讀取；重複的請求由既有的 ETag 處理。任務裡量加入前後的耗時與讀取的位元組數並寫回這一條。耗時若超過加入前的兩倍，停下來回報，不自行加快取。量測（debug 建置，本 repo 的 353 個已封存變更）——加入前：`cargo run -q -p speclink-cli -- list --archived --json` 三次是 908、922、912 毫秒（直接執行建置好的執行檔是 263、266、263 毫秒）；port_cost 測試是 1 次列出、1 次讀取、706 個鍵、4,052,739 位元組。加入後（同樣的指令與建置方式）：`cargo run` 三次是 999、965、958 毫秒（直接執行是 274、281、275 毫秒）；port_cost 測試是 1 次列出、1 次讀取、1,059 個鍵、6,144,289 位元組。讀取次數前後都是 1；多出的 353 個鍵與 2,091,550 位元組正好是 353 份提案；耗時約多 5% 到 6%，遠低於兩倍的停損線，所以不加快取。353 筆裡有 273 筆帶出 `whyExcerpt`。
- [跨平台] 提案的換行是 CRLF 時，`why_excerpt` 逐行處理並去掉前後空白，值不帶 `\r`。規則沒有改，既有的測試已經涵蓋；這個變更不新增與平台有關的路徑處理。
- [舊版相容] 新的 Desktop 或 CLI 連到舊版 Server：欄位缺席，卡片沒有描述列、CLI 沒有這個鍵。舊的 Desktop 連到新的 Server：多出來的鍵被忽略。→ 兩個方向都有測試。
- [文件的建議被當成保證] SDK 文件說可以用信箱比對名冊。信箱來自文件內容，不是驗證過的身分。→ 文件明寫這個對應只用在顯示與篩選，不能當權限依據。
- [與前一個變更的順序] 前一個變更 `spec-list-detail-fields` 在這份提案完成時已經封存，所以沒有相依要記，也沒有同檔的在途改動。→ 四份 delta 都是新增需求，沒有改寫前一個變更新增或修改的需求；封存之後已經重新跑過 `speclink validate`。

## Audit

任務 5.1 對「已封存清單讀提案」這條路套用 sharp-edges 稽核清單（三個角色：存心搗亂的人、照抄範例的人、搞混用法的人）。六項都不需要改程式；每一項有測試釘住結論。

- [單行數 MB 的提案] 不截斷是規格的要求，`whyExcerpt` 會是那一整行。結論：不修。輸出大小與提案成正比，和 `list --json --detail` 的同名鍵相同；寫得進提案的人本來就能用 `artifact cat` 讓讀取端收到同一份文字。測試：speclink-core 的 `an_archived_why_line_of_two_megabytes_comes_back_whole`。
- [封存區上千筆] 提示只有一次、每個變更五份，筆數線性成長，沒有逐筆的儲存呼叫；`PortView::fetch` 用集合去重。結論：不修。測試：speclink-core 的 `the_archived_list_of_1500_changes_hints_one_time`（1500 筆、7500 份、一次提示）；本 repo 353 筆的實測在 Risks 段。
- [列表有提案的鍵而讀取沒有回傳內容] `PortView` 把那個鍵記成「讀過、沒有文件」：那一項沒有 `whyExcerpt`，其餘的鍵照常，也不會再讀一次。儲存回傳的筆數和要求的不一樣時，整個清單以錯誤結束（既有行為）。結論：不修。測試：speclink-host 的 `an_archived_proposal_that_went_away_after_the_list_gives_no_why_line_and_no_read_more`。
- [提案不是合法的 Markdown] `why_excerpt` 逐行處理，任何文字都只會得到「一行」或「沒有值」，不會 panic：空字串、NUL、沒有換行的 `## Why`、沒關閉的 HTML 註解、JSON、只有 CR 的換行、十萬個 `#`。結論：不修。測試：speclink-core 的 `an_archived_proposal_that_is_not_markdown_gives_no_why_line_and_no_panic`。
- [引號、反斜線與控制字元] 值經 serde_json 輸出：引號與反斜線被跳脫，控制字元（含終端機的 ESC 序列）輸出成 `\u00XX`，所以把 JSON 印到終端機不會執行跳脫序列；解析回來是原文。前後的空白會被去掉，行中間的 tab 與控制字元保留。結論：不修。測試：speclink-core 的 `an_archived_why_line_with_quotes_backslashes_and_control_characters_is_escaped_in_the_json`。
- [CRLF 換行] 值不帶 `\r`。結論：不修。測試：speclink-core 的 `an_archived_proposal_with_crlf_line_ends_gives_a_why_line_with_no_carriage_return`。

清單以外另外看過的三點：

- [掛鉤的範圍] 已封存清單現在會帶出每個已封存提案的一行。讀取權限沒有變（讀得到清單的人本來就讀得到整份提案），但宿主的掛鉤若拒絕 `artifact-cat` 而放行 `list`，這一行仍然會出現。進行中變更的 `summary`（`list --json`）與 `whyExcerpt`（`list --json --detail`）本來就是這樣，沒有新增一種情況。不修，在這裡記下。
- [顯示端] 值是提案的原文。`@speclink/ui` 的 `ArchivedList` 把它當文字交給 React，不當 HTML 插入；自己做畫面的宿主若要當 HTML 插入，要自己跳脫。
- [讀取的鍵] 鍵由封存區列表回來的名稱與固定的檔名 `proposal.md` 組成，沒有使用者輸入；組不出鍵的名稱 `PortView` 直接略過（既有測試 `prefetch`）。

## Migration Plan

沒有資料要遷移。部署順序不拘：先升 Server 或先升用戶端都相容。要還原時移除這個欄位即可，沒有寫入任何文件。

## Open Questions

(none)
