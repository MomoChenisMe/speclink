## MODIFIED Requirements

### Requirement: 已知缺口逐項列出

<!-- BEFORE: 「沒有本機規格檔的內嵌宿主不能用需要 checkout 的動詞」原本在表格；createEngine 可以連到 Server 之後移到已解決的清單。 -->

專案能力狀態（中英兩版）SHALL 有「已知缺口」一節，逐項列出這個系列刻意延後或不做的項目，每項 SHALL 說明影響誰與目前的替代做法。清單 SHALL 至少含：`task done` 不替宿主收集改了哪些檔；用 Node 內嵌的宿主沒有推送事件；baseline 與 manual 兩支技能在遠端專案被拒絕；連到沒有宣告技能的舊版 Server 時用本機的範本；已封存的文件不能改自由欄位，也沒有依欄位查詢的動詞；CLI 沒有匯入匯出的動詞；沒有 JavaScript 寫的儲存接口範例；示範用 server 只支援單一實例；規格放在 checkout 之外的本機位置（`spec_dir` 不檢查絕對路徑與 `../`，行為未定義）；唯讀引用另一套規格；遠端專案的自訂產出流程；嚴格一致的讀取快照；多個宿主實例之間的推送事件。已經由後面的變更解決的缺口 SHALL 從這一節的表格移到表格下方列出已解決缺口的清單，每項 SHALL 寫明它已經解決與現在的做法，SHALL NOT 直接刪除，也 SHALL NOT 留在表格裡。「沒有把封存的討論記錄搬回來的動詞」與「沒有寫入詞彙表的動詞」兩項已經由 speclink discuss restore 與 speclink language replace 解決；「沒有本機規格檔的內嵌宿主不能用需要 checkout 的動詞」已經由 createEngine 連到 Server 的形式解決。這三項 SHALL 列在表格下方的那份清單，SHALL NOT 列在表格。README 的「目前狀態」SHALL 用一行連到這一節，SHALL NOT 複製清單。路線圖 SHALL 為其中屬於之後方向的項目提供落點。

#### Scenario: 整合者在採用前看得到缺口

- **WHEN** 整合者開啟專案能力狀態的已知缺口一節
- **THEN** 可見每一項缺口、它影響誰，以及目前的替代做法

#### Scenario: 缺口與提案一致

- **WHEN** 把前二十個變更封存後的提案裡寫的「已知缺口」與討論結論的延後項目，逐項對照這一節
- **THEN** 每一項都在這一節，或在文件裡註明已經由後面的變更解決

#### Scenario: 已經解決的缺口留在表格下方的清單

- **WHEN** 讀者在專案能力狀態（中英任一版）的已知缺口一節找「把封存的討論記錄搬回來」與「寫入詞彙表」
- **THEN** 表格裡沒有這兩項；表格下方的清單各有一條，寫明已經解決，並分別指出 speclink discuss restore 與 speclink language replace

#### Scenario: 需要 checkout 的動詞已經解決

- **WHEN** 規格在 Server 的宿主開發者在專案能力狀態（中英任一版）的已知缺口一節找「需要 checkout 的動詞」
- **THEN** 表格裡沒有「沒有本機規格檔的內嵌宿主不能用」這一項；表格下方的清單有一條，寫明在有程式碼的地方用 createEngine 連到 Server，並說明 host.dispatch 仍然拒絕這些動詞

### Requirement: 內嵌宿主的文件涵蓋宿主套件的對外介面

<!-- BEFORE: 文件要說明 createEngine 只接受本機資料夾；現在它也可以連到 Server，文件要說明兩種規格位置與兩種連線寫法。 -->

Node SDK 文件（中英兩版）SHALL 以宿主套件為主線，並 SHALL 涵蓋：`createHost` 與它的輸入；三個儲存函式（列出、讀取、提交）的輸入輸出與三項保證；用套件裡的合格測試檢查自己的實作；兩個掛鉤（執行前可拒絕、提交後只能旁觀且不保證送達）；`host.dispatch` 與 Agent 工具定義的匯出；`host.handleRequest`（宿主只掛一條路由，驗不出身分時傳空值）；登入方式的宣告；技能清單的設定；呼叫時附上自由欄位；匯出與匯入的方法與大小上限（含宿主框架的本文上限要不小於它、壓縮由路由層做）。文件 SHALL 說明 `createEngine` 接受本機資料夾與 Server 兩種規格位置，SHALL 有連到 Server 的兩種寫法各一段完整範例（`send` 與網址加 token），並寫明登入由宿主負責、每次呼叫都會握手與失敗時的 `code`；SHALL NOT 含 Store 物件與它的方法表。文件 SHALL 內嵌 SDK 的組成圖與一個動詞的四個步驟圖。文件裡每一段範例程式用到的匯出名稱 SHALL 存在於套件的型別宣告。

#### Scenario: 整合者照文件接上自己的儲存

- **WHEN** 整合者照 Node SDK 文件實作三個儲存函式、執行合格測試、建立宿主套件並掛一條路由
- **THEN** 文件提供每一步的範例程式與預期結果，不需要翻正式規格

#### Scenario: 文件不含已移除的介面

- **WHEN** 在 Node SDK 文件的中英兩版搜尋 Store 物件的方法名稱（例如 listChanges、writeArtifact）與「31」個方法的說法
- **THEN** 沒有命中

#### Scenario: 範例用到的名稱存在

- **WHEN** 取出 Node SDK 文件範例程式裡從 `@speclink/engine` 取用的名稱，對照套件的型別宣告
- **THEN** 每個名稱都在型別宣告裡

#### Scenario: 整合者在程式碼旁邊連到自己的 Server

- **WHEN** 規格在 Server 的整合者讀 Node SDK 文件（中英任一版）的「規格在 Server、程式碼在本機」一節
- **THEN** 該節寫明 `createHost` 與 `createEngine` 各用在哪裡，並有 `send` 直接呼叫 `host.handleRequest` 與網址加 token 兩段可以執行的範例
