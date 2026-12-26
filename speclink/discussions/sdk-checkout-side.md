---
topic: SDK 注入到客製系統後，功能都應該要跟 CLI 一致：重新設計 SDK
slug: sdk-checkout-side
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: remote-archive-flags, shared-checkout-runner, remote-checkout-parity, engine-remote-store, engine-skills-and-tool-text, remote-stale-stamp-guard
---

# Discussion: SDK 注入到客製系統後，功能都應該要跟 CLI 一致：重新設計 SDK

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

起因是檢查「規格放在 Server」時的差異。使用者說明現在的分工：PM／SA 與工程師都可能跑完整個 SDD 流程，不再跨角色交接；差別只在 PM／SA 用的是內嵌了引擎的客製系統（內嵌宿主），Agent 與規格都屬於那套系統，所以用 SDK；工程師用 CLI 或 Speclink Desktop 連到同一份規格。目標因此是：SDK 注入宿主之後，功能與結果要和 CLI 一致。使用者接著要求思考 SDK 該怎麼重新設計。

要涵蓋的宿主形態：引擎與規格在 Server，Agent 與程式碼在每個使用者自己的電腦上；Server 看不到程式碼。

目標可以驗證（同一串動詞在兩個入口得到相同的結果），不需要 grill 階段。相關的正式規格：node-sdk、command-runtime、host-kit、client-protocol；沒有進行中的變更改到這四份。
Prior discussions: embedded-host-needs, agent-tool-sdk-layering, embedded-host-needs-8, embedded-host-needs-12, improve-cli-command-layer, sdd-engine-as-sdk-with-pluggable-document-storage-for-team-scenarios

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — interview (2026-12-26)

**Focus**: 目標與比較的基準是什麼，SDK 現在離它多遠
**Position**: 目標是「SDK 的功能與結果和 CLI 一致」，比較的基準是連到遠端的 CLI，因為兩者的規格都不在程式碼資料夾裡。
- 決策樹：
  - 根：SDK 怎麼做到和 CLI 一致
    - A. SDK 的入口怎麼分（依規格放哪裡，或依在 Server 端還是程式碼端）
    - B. 程式碼端的執行程式從哪裡來（和 CLI 共用，或 SDK 自己寫）
    - C. 程式碼端怎麼連到 Server（宿主自己傳送，或 SDK 用網址與 token 連線）
    - D. 技能文字與工具說明由誰決定（宿主手動設定，或由入口提供）
    - E. CLI 連遠端本身落後的地方怎麼處理（封存旗標、新規格名稱、開工前檢查等）
- 現況一：SDK 依「規格放哪裡」分成兩個入口，`createEngine`（本機資料夾）與 `createHost`（宿主自己的儲存），沒有「程式碼在這裡、規格在 Server」的入口
- 現況二：兩個入口都拒絕 `drift`、`review prepare`、`review carry`、`review scope`、`verify scope`（`crates/adapters/speclink-node/src/lib.rs` 的 `local_only`）；`createEngine` 的 root 就是程式碼資料夾，照樣拒絕
- 現況三：SDK 在本機資料夾上也已經和 CLI 不同。實測（0.24.0、engine v1.75.0）同一個資料夾有一個 worktree 時，CLI 的 `list --json` 有 `worktree` 欄位，`createEngine` 的沒有；原因是 `run_dispatch`／`run_verb` 是另外寫的一條路，不經過 CLI 的 `worktree_facts`
- 現況四：「規格在 Server、程式碼在本機」的組裝只寫在 CLI 裡（`crates/adapters/speclink-cli/src/verbs/*.rs` 的 `remote_*` 與 `src/remote_base.rs`）；讀 git 的核心已經在共用處（`speclink-host` 的 `change_diff`、`drift`、`projection`、`stamp_carry`），HTTP 用戶端在 `speclink-remote`
- 現況五：CLI 連遠端也有落後本機的地方。`archive` 的 `--skip-specs`、`--no-validate`、`--mark-tasks-complete` 不會送出（`remote_archive` 只送兩個 carry 旗標，`crates/host/speclink-host/src/http/routes.rs` 的 `archive` 寫死 false），使用者看不到任何提示；宿主的 `beforeCommand` 因此也看不到這些旗標。`docs/verb-contract` 有寫明不生效，正式規格沒有提到
**Ruled out**: 讓 Server 上的 SDK 指定一個程式碼資料夾 — 這種宿主的程式碼在使用者的電腦上，Server 看不到那些檔案
**Open**: A 到 E 五個節點都還沒定

### Round 2 — assumptions (2026-12-26)

**Focus**: SDK 重新設計的五條假設（節點 A 到 E）哪幾條不對
**Position**: 五條照提出的內容採用，只有 C 改正：程式碼端連到 Server 要有兩種方式，宿主自己傳送，以及給網址與 token。使用者只對 C 提出修正，其餘四條沒有異議。
- A（入口）：`createEngine` 代表程式碼端，`root` 是程式碼資料夾，規格可以在本機資料夾或在 Server；`createHost` 維持 Server 端，保管規格、執行宿主的規則，沒有程式碼時仍然拒絕需要 checkout 的動詞。這是有意識地改掉正式規格 node-sdk「createEngine 只接受本機資料夾」，並接手討論 agent-tool-sdk-layering 延後的「經 HTTP 連到 server 的 JS 用戶端」：當時的理由是「內嵌宿主走同程序，沒有需求」，現在有 Agent 與程式碼都不在 Server 的宿主
- A 的結果：`drift`、`review prepare`、`review carry`、`review scope`、`verify scope` 在 `createEngine` 可以執行，本機與連到 Server 兩種都是；`list` 等讀取也要有 worktree 的事實
- B（執行程式）：把 CLI 裡「有 checkout 時怎麼跑一個動詞」的組裝（本機臂與遠端臂）搬到共用處，CLI 與 `createEngine` 都呼叫它；CLI 只留參數解析、登入與連線設定、印出。argv 的解析仍然只有一份，也仍然不讀 git，由共用的這一層收集事實，符合 command-runtime「動詞文字的解析只有一份」
- C（連線）：兩種方式都要。(1) `send`：宿主給一個傳送函式，請求與回應的形狀和 `host.handleRequest` 相同，登入與網路由宿主管；(2) 網址加 token：SDK 自己連線
- D（技能與工具說明）：由 `createEngine` 提供符合自己環境的技能文字與動詞說明；連到 Server 時技能文字取自 Server 既有的技能清單入口（host-kit「入口提供這個範圍的技能」），版本因此和 Server 相同。`skills.render` 留給沒有引擎的宿主
- E（CLI 連遠端的落差）：封存旗標改成送到 Server，由 Server 的引擎照做、宿主的 `beforeCommand` 可以拒絕；有寫入權限的人因此能在遠端跳過封存檢查，除非宿主擋下。新規格名稱的確認、開工前檢查、封存前在本機比對蓋章後的改動等，跟著共用的那一層一起補
- 介面深度檢查：(1) 接縫在「執行一個動詞」這一層，位於參數解析之後、輸出之前；(2) 上面兩個使用端（CLI、Node SDK），下面兩種傳送方式（內建的 HTTP、宿主的 `send`），沒有疊第二層包裝；(3) 藏在後面的行為是收集 git 事實、連 Server、下載唯讀的規格投影、算檔案指紋、組出審查範圍；(4) 刪掉它，CLI 與 SDK 會各留一份並再次分歧，現況的 worktree 欄位差異就是例子
**Ruled out**: 只提供 `send` — 也有宿主手上只有網址與 token，要它們自己寫傳送函式沒有必要；在 Server 的 `dispatch` 上附帶本機事實 — `drift` 與審查範圍要先讀 Server 再讀 git 再合併，每個宿主都得自己做兩段式的來回
**Open**: 網址加 token 的方式要不要包含登入，token 過期時由誰換新

### Round 3 — interview (2026-12-26)

**Focus**: 網址加 token 的方式要不要包含登入，token 過期時由誰換新
**Position**: SDK 不做登入，也不保存 token；token 由宿主給，過期由宿主換新。
- `token` 收固定文字，或收一個回傳最新 token 的函式（可以是非同步的）
- Server 回 401 時，`token` 是函式就再要一次並重試一次，還是失敗就回報錯誤；固定文字直接回報錯誤。這和 CLI 的 `with_credential` 相同：換新一次、重試一次，403 不重試
- 依據：官方 Server 發的登入 token 只有 1 小時（`crates/host/speclink-server/src/identity/sqlite.rs` 的 `access_token_ttl`），只收固定文字的宿主開久了會斷線；CLI 的換新依賴作業系統鑰匙圈裡的登入，宿主沒有這份登入
- 沒有帳號系統的小工具可以請使用者貼上存取金鑰
- 兩種連線方式都不要求 Agent 和 Server 在不同機器：Agent、程式碼與 Server 在同一台時，`send` 可以直接呼叫同程序的 `host.handleRequest`，不經過網路。沒有程式碼的 Agent 照舊用 `host.dispatch`
**Ruled out**: SDK 自己帶使用者登入（開瀏覽器、把憑證存進鑰匙圈） — 宿主通常已經有登入，會多一次登入畫面和第二份登入狀態；之後要加不影響這次的設計
**Open**: 無

### Round 4 — interview (2026-12-26)

**Focus**: 用網址加 token 連線時，身分由誰決定
**Position**: 身分一律由 Server 決定，SDK 不宣告自己是誰；兩種連線方式的差別只在 Server 從哪裡得知身分。
- `send`：宿主的 Server 照自己的登入認出使用者，把身分交給 `host.handleRequest`
- 網址加 token：token 屬於誰，身分就是誰；官方 Server 自己驗 token，內嵌宿主由自己的路由驗 `Authorization` 再交出身分（node-sdk「handleRequest SHALL NOT 讀取 Authorization 標頭來決定身分」不變）
- 建立者、認領人、審查者與寫入權限都跟著這個身分，所以每個使用者要用自己的 token；多人共用一個 token 時，記錄會全部變成同一個人
- `createEngine` 的 `actor` 只給本機專案用：規格在 Server 時帶了 `actor`，建構當下就拋錯，不默默忽略
- 一個引擎實例綁一個身分；同一個程式要服務多個使用者時，每人建立一個
**Ruled out**: 用網址加 token 時讓呼叫端另外指定身分 — 等於可以冒用別人的名字，Server 也無從查證
**Open**: 無

## Conclusion

**Decision**: SDK 改成分「Server 端」與「程式碼端」兩邊：`createHost` 保管規格，`createEngine` 在程式碼旁邊執行全部 SDD 動詞，並和 CLI 共用同一份執行程式；分五個變更做。
- 目標：SDK 注入宿主之後，功能與結果和 CLI 一致；比較的基準是連到遠端的 CLI，本機專案則和 CLI 的本機模式比
- `createEngine` 代表程式碼端：`root` 是程式碼資料夾，規格可以在本機資料夾或在 Server。這是有意識地改掉正式規格 node-sdk「createEngine 只接受本機資料夾」；既有的 `{ type: 'fs', root, specDir? }` 形式照常可用
- `createHost` 維持 Server 端：保管規格、執行宿主的掛鉤；`host.dispatch` 給沒有程式碼的 Agent，仍然拒絕需要 checkout 的動詞
- `drift`、`review prepare`、`review carry`、`review scope`、`verify scope` 在 `createEngine` 的本機與連 Server 兩種形式都可以執行
- argv 的解析仍然只有一份，也仍然不讀 git；git 與檔案的事實由共用的執行層收集後交給解析
- 連到 Server 有兩種方式：宿主給 `send` 函式（請求與回應的形狀和 `host.handleRequest` 相同，登入與網路由宿主管），或給網址與 token（SDK 用 CLI 的連線程式自己連）
- `token` 收固定文字，或收回傳最新 token 的函式；Server 回 401 時，是函式就再要一次並重試一次，還是失敗就回報錯誤；403 不重試
- SDK 不做登入、不保存 token
- 身分由 Server 決定：`send` 由宿主的登入認出，網址加 token 由 token 的擁有者決定；規格在 Server 時帶 `actor` 建構當下就拋錯；一個引擎實例一個身分
- CLI 與 Speclink Desktop 只用網址加 token，不使用 `send`；兩種方式只差在請求怎麼送到 Server
- Agent、程式碼與 Server 在同一台時，`send` 可以直接呼叫同程序的 `host.handleRequest`，不經過網路
- 每個變更都用同一串動詞比對兩個入口的結果與寫進規格的內容，並在同一批更新使用者文件
- **cut 1 `remote-archive-flags`**: CLI 連遠端時，封存旗標與新規格名稱的確認要送到 Server
  - `archive` 的 `--skip-specs`、`--no-validate`、`--mark-tasks-complete` 送到 Server，由引擎照做；宿主的 `beforeCommand` 看得到這些旗標，可以拒絕
  - 有寫入權限的人因此能在遠端跳過封存檢查，除非宿主擋下；和本機與 `host.dispatch` 的行為相同
  - Server 太舊、不認得這些旗標時，CLI 拒絕並說明，不可以照常封存
  - `new artifact spec` 沒有帶 `--new` 而名稱是新的時，遠端和本機一樣拒絕；帶 `--new` 才建立
- **cut 2 `shared-checkout-runner`**: 把 CLI 裡「有 checkout 時執行一個動詞」的組裝搬到共用處，CLI 與 `createEngine` 都呼叫它
  - 搬的範圍包含本機與遠端兩種執行方式；CLI 只留參數解析、登入與連線設定、印出
  - CLI 的人眼輸出、`--json`、stderr 與 exit code 逐位元不變
  - `createEngine` 的本機形式因此能執行需要 checkout 的動詞，讀取也有 worktree 的事實
  - 工作目錄與環境變數由呼叫端給，共用的這一層不自己讀取程序的目前目錄
- **cut 3 `remote-checkout-parity` `remote-stale-stamp-guard`**: 補齊 CLI 連遠端時落後本機的其他行為，寫在共用的那一層
  - 開工前檢查：缺少的檔案與改動過的檔案，在程式碼端算
  - 封存前在程式碼端比對蓋章後的改動，過期就拒絕，沿用 `--carry-review`、`--carry-verify` 放行；在 worktree 裡封存同樣拒絕
  - 只有一個進行中的變更時，`archive` 可以省略名稱
  - 變更清單的排序和本機相同
  - 用 `workflow-config set worktree` 切換時，同步這個 checkout 的技能；還有 worktree 開著時拒絕關閉
- **cut 4 `engine-remote-store`**: `createEngine` 可以連到 Server，支援 `send` 與網址加 token
  - 形式：`{ type: 'remote', root, project, repo?, send }` 或 `{ type: 'remote', root, url, repo?, token }`；兩種混用、缺必填的欄位時在建構當下拋錯
  - 不要求資料夾裡有 `.speclink.yaml`，也不寫入它
  - 規格下載成 checkout 裡的唯讀投影，`instructions apply` 給的路徑讀得到
  - 用同程序的 `host.handleRequest` 當 `send`，和 CLI 連同一個宿主比對結果
- **cut 5 `engine-skills-and-tool-text`**: 由 `createEngine` 提供符合自己環境的技能文字與工具說明
  - 連到 Server 時，技能文字取自 Server 既有的技能清單入口，版本和 Server 相同；本機形式用內建的
  - 工具說明列出這個引擎能執行的全部動詞，含需要 checkout 的
  - `skills.render` 與 `agentToolDescription` 留給沒有引擎的呼叫端與 Server 端的 Agent
**Rationale**: 不一致的根源是「在 checkout 裡執行一個動詞」有兩份實作，而且 SDK 依規格放哪裡分入口，沒有「程式碼在這裡、規格在 Server」的位置。逐個動詞補齊只會再分歧一次；讓 CLI 與 SDK 呼叫同一份程式，一致性才由結構保證。代價是先搬移 CLI 的執行程式，這是最大的一塊工程，所以排在旗標修正之後單獨成一個變更，並以輸出逐位元不變為準。
**Rejected alternatives**:
- 讓 Server 上的 SDK 指定程式碼資料夾 — 這種宿主的程式碼在使用者的電腦上，Server 看不到
- 在 `host.dispatch` 上附帶本機事實 — `drift` 與審查範圍要先讀 Server、再讀 git、再合併，每個宿主都得自己做兩段式的來回
- 在 SDK 裡逐個動詞重寫 — 現有的本機形式就是這樣做的，已經和 CLI 分歧
- 隨宿主附上 CLI 執行檔 — 宿主要多處理一份執行檔與它自己的登入，工具呼叫也變成開子程序
- 只提供 `send` — 有宿主手上只有網址與 token
- SDK 自己帶使用者登入 — 宿主通常已經有登入，會多一次登入畫面與第二份登入狀態
- 用網址加 token 時由呼叫端指定身分 — 等於可以冒用別人的名字
- CLI 直接拒絕封存旗標 — 使用者選擇由 Server 決定，和本機與 `host.dispatch` 一致
**Deferred**:
- 遠端的批次封存（`archive --all` 與多個名稱） — 每個變更是各自的提交，中途失敗的語意還沒定；目前明確拒絕，沒有靜默的問題
- 遠端的規格基準、手冊產生與自訂產出流程 — 各自是獨立的缺口，不是 SDK 與 CLI 的差異
- 認領的強制（別人認領後仍能勾任務） — 兩個入口行為相同，宿主可以用 `beforeCommand` 擋
- 沒有子代理的宿主怎麼做審查與驗證 — 技能已有由主 Agent 依序執行的做法
- 拿掉路線圖的「PM 到 RD 的交接關卡」 — 不再跨角色交接後可以拿掉，和 SDK 無關，更新路線圖時處理
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion sdk-checkout-side
