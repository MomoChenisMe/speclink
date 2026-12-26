## Context

一個動詞從 argv 到輸出有三段：

| 段落 | 現在的位置 | CLI 與 `createEngine` 共用 |
| --- | --- | --- |
| 參數解析、輸出文字 | `speclink-verbs` | 是 |
| 收集 checkout 的事實、選本機或遠端、執行、組出結果 | CLI 的 `src/verbs/`、`common.rs`、`remote_base.rs` | 否：`createEngine` 另有一份只接引擎命令的版本 |
| 引擎命令、讀 git 的核心 | `speclink-core`、`speclink-host` | 是 |

中間那一段有兩份，所以 `createEngine` 沒有 worktree 的事實，也不能執行需要 checkout 的動詞。

中間那一段目前直接讀程序的狀態：從目前目錄找專案、讀環境變數、從 stdin 讀內容、直接印出。CLI 是一個程序做一件事，這樣沒有問題；Node 程序裡可能同時有好幾個引擎，每個指向不同的資料夾，這些狀態必須由呼叫端給。

## Goals / Non-Goals

**Goals:**

- 中間那一段只剩一份，CLI 與 `createEngine` 都呼叫它，本機專案與連到遠端都在裡面。
- CLI 的人眼輸出、`--json`、stderr 與 exit code 逐位元不變。
- `createEngine` 的本機形式能執行 CLI 在本機專案能執行的每一個讀寫規格的動詞，結果相同；唯一的例外是帶 `--skill` 的 `instructions`。
- 共用的程式不讀程序的目前目錄、環境變數與 stdin，也不直接印出。

**Non-Goals:**

- `createEngine` 連到 Server：由變更 `engine-remote-store` 加上。這次只把 CLI 的遠端執行方式一起搬過去。
- 補齊 CLI 連遠端時落後本機的行為：由變更 `remote-checkout-parity` 與 `remote-stale-stamp-guard` 處理。這次的遠端行為逐位元不變。
- `createEngine` 印技能文字（帶 `--skill` 的 `instructions`）與列出需要 checkout 的動詞的工具說明：由變更 `engine-skills-and-tool-text` 處理。
- 不搬 CLI 自己的指令：`init`、`update`、`link`、`unlink`、`auth`、`schemas`、`templates`、`feedback`、`schema`、`config`、`completion`、`demo`。
- 不把 `speclink-verbs` 改成會讀 git：它維持只做解析與輸出。
- 不給 `createEngine` 新的選項，也不新增匯出名稱。

## Decisions

### D1 新增 `speclink-checkout`，放在 `crates/adapters/`

中間那一段需要同時用到 `speclink-core`、`speclink-fs`、`speclink-host`、`speclink-protocol`、`speclink-remote` 與 `speclink-verbs`。現有的 crate 都放不下：

- `speclink-verbs` 有守門，不可以讀檔、讀環境變數或印出；放進去就要拿掉守門。
- `speclink-host` 是引擎的應用層邊界，`speclink-remote` 依賴它；讓它反過來依賴 `speclink-remote` 會形成循環。
- 留在 `speclink-cli` 再讓 Node 綁定依賴 CLI，會把 clap 的頂層指令、登入與安裝都帶進原生檔。

所以新增一個 crate，名稱取自它的前提「有 checkout」。依賴方向：`speclink-cli` 與 `speclink-node` → `speclink-checkout` → 上面六個。

介面深度的檢查：它藏起來的行為是找出 worktree 的副本、收集 git 的事實、連 Server、下載規格的投影、算檔案指紋、組出審查範圍。刪掉它，CLI 與 Node 會各留一份。它上面有兩個使用端，下面有本機與遠端兩種規格的位置，不是只轉手的薄層。

### D2 一個進入點，呼叫端給全部的程序狀態

共用的 crate 對外只有一個執行動詞的函式。它收四樣東西：

| 輸入 | 內容 | CLI 給什麼 | `createEngine` 給什麼 |
| --- | --- | --- | --- |
| checkout | 專案資料夾與規格資料夾名稱、操作者身分（可以沒有）、環境變數的查詢函式、使用者設定資料夾 | 從目前目錄找到的專案；身分不給，用 git 身分；程序的環境變數 | 建構時的 `root` 與 `specDir`；建構時的 `actor`；Node 程序的環境變數 |
| 規格的位置 | 本機資料夾，或一個已完成握手的 Server 連線 | 由 `.speclink.yaml` 與 `SPECLINK_STORE_URL` 決定 | 一律是本機資料夾 |
| 動詞 | `speclink-verbs` 解析好的動詞，加上讀 stdin 的函式與輸出的選項（要不要 JSON、要不要上色） | 讀程序的 stdin；依終端機決定上色 | 回傳 `options.stdin`；不上色 |
| 輸出的接收函式 | 每產生一段輸出就呼叫一次 | 立刻印到 stdout 與 stderr | 收集起來組成回傳值 |

- stdin 用函式而不是先讀好的內容：CLI 現在是等到要用才讀，先讀會改變「連線失敗時還沒讀 stdin」這種順序。
- 輸出用接收函式而不是最後一次回傳：批次封存現在是封存一個印一個，中途被使用者中斷時要看得到已經封存了哪些。
- 函式的回傳值只有成功或失敗。失敗帶錯誤碼與訊息；失敗之前已經送出的輸出不收回。

兩種模式的分岔維持在一處：共用 crate 裡有一個對全部動詞窮盡比對的宣告層，每個兩種模式都能用的動詞都要寫出本機與遠端兩個執行函式，少一個就無法編譯。CLI 端只剩「規格在哪裡」的判斷。現有的「只解析模式、不連線就拒絕」與「連線之後才讀 stdin」的先後順序照舊，所以宣告層提供「這個動詞在遠端會不會被拒絕」的查詢，CLI 在連線之前先問。

### D3 CLI 留下的事

CLI 留下：頂層指令的定義與 `--help` 順序、舊連線檔與規格資料夾位置的提示、找專案、判斷規格的位置、讀登入憑證與握手、技能過期的提示、終端機標籤、印出與 exit code。這些都和「誰在執行」有關，不屬於動詞的行為。

搬移一次一個動詞家族，每搬完一個就跑 CLI 的整合測試。既有測試的期望值不改；要改期望值就代表搬壞了。

### D4 `createEngine` 對需要 checkout 的動詞回傳什麼

沿用 `dispatch` 既有的規則：有 `--json` 形式的回傳結構化物件，沒有的回傳 `{ output }`。難的是 CLI 印了 JSON 又以非零結束的兩種情況：範圍需要使用者決定（`needsInput`）與沿用章需要重新檢查（`needsRecheck`）。

| 動詞 | 成功 | CLI 以非零結束而有 JSON 時 |
| --- | --- | --- |
| `drift` | 與 `--json` 相同的物件 | 沒有這種情況 |
| `review scope`、`verify scope` | 與 `--json` 相同的物件，`state` 是 `resolved` | 解析為 `--json` 的物件（`state` 是 `needsInput`），另帶 `failure` |
| `review carry` | 與 `--json` 相同的物件，`state` 是 `unchanged` 或 `carried` | 解析為 `--json` 的物件（`state` 是 `needsRecheck`），另帶 `failure` |
| `review prepare` | `{ output: '' }`；有警告時另帶 `stderr` | 沒有這種情況 |

`failure` 是 CLI 印在 stderr 的錯誤文字（去掉開頭的 `Error: `）。這兩種情況用解析而不是拒絕，因為 Agent 接下來要用物件裡的檔案、hunk 與指紋；以 Error 拒絕會丟掉它們。`validate` 有錯誤時、`discuss conclude` 收尾失敗時，`dispatch` 也都是解析，做法一致。

不採用「一律拒絕，把物件掛在 Error 上」：呼叫端在 `catch` 裡要自己分辨是真的失敗還是需要下一步。

### D5 蓋章可以帶 `--stdin`，也可以不帶

`createEngine` 現在的蓋章要求呼叫端用 `--stdin` 給範圍指紋。這次之後：

- 不帶 `--stdin`：和 CLI 相同，由資料夾裡的檔案算指紋，HEAD 的內容和工作目錄相同時記下 commit，成功後清掉這一站的快照。
- 帶 `--stdin`：照呼叫端給的指紋蓋章，和以前相同；成功後同樣清掉這一站的快照。

保留帶 `--stdin` 的寫法，因為既有的呼叫端在用。CLI 照舊不認得蓋章的 `--stdin`。

### D6 同一個引擎實例的寫入順序

`createEngine` 的實例現在有一把鎖，讓蓋章與流程設定的寫入排隊，因為兩者都是整份改寫而沒有版本檢查。`review carry` 也改寫變更的 metadata，所以加進同一把鎖。批次封存每次封存一個變更，封存之間不持有鎖。鎖只管這個實例；別的程序同時寫入時的行為和兩個 CLI 同時執行相同。

### D7 錯誤碼

需要 checkout 的動詞目前只有訊息、沒有分類。搬移時在共用 crate 裡歸類，訊息文字不變：

| 情況 | 錯誤碼 |
| --- | --- |
| 找不到變更 | `not_found` |
| finding 的檔案路徑不在範圍內、輪次內容不合格式 | `invalid_argv` |
| 變更的 metadata 或流程設定無法解析 | `invalid_config` |
| git 的前置條件不成立（不是 git checkout、commit 找不到、檔案還沒 commit、工單還開著、候選指紋對不上） | `refused` |
| 還有 worktree 開著時關閉 worktree 政策 | `refused` |
| 其餘 | `error` |

### D8 `createEngine` 不看 `.speclink.yaml` 的 `remote`

`createEngine` 的本機形式由呼叫端明白說「規格在這個資料夾」。資料夾的 `.speclink.yaml` 設定了遠端時，CLI 會走遠端，`createEngine` 維持現狀讀寫本機。這是呼叫端選的形式不同，不是走散。變更 `engine-remote-store` 會提供遠端的形式。

## Implementation Contract

**行為**

- CLI：每一個動詞在本機與遠端、人眼與 `--json`、`--no-color` 與強制上色下，stdout、stderr、exit code 與寫入的檔案逐位元不變。
- `createEngine`：對同一個資料夾，每一個 CLI 本機模式能執行的讀寫動詞都能執行；結構化物件等於 CLI `--json` 的內容，`output` 等於 CLI `--no-color` 的 stdout，寫入的檔案等於 CLI 寫入的檔案。例外只有 D4 的 `failure`、既有的 `closingError`、D5 的 `--stdin` 與帶 `--skill` 的 `instructions`。
- `host.dispatch`：不變。

**介面**

- `engine.dispatch(argv, options?)` 的簽章不變。D4 的物件可以多一個字串欄位 `failure`。
- 批次封存中途失敗時，Promise 以 Error 拒絕，Error 另帶字串欄位 `output`：失敗之前已經產生的 stdout 文字。只有批次封存會帶它。

**失敗**

- 共用的程式失敗時，錯誤一律帶 D7 的錯誤碼。CLI 只用訊息，Node 用兩者。
- 批次封存：已經封存的變更不會復原，沒有輪到的變更不動，和 CLI 現在相同。
- `workflow-config set worktree`：先擋、再寫、後同步技能。同步失敗時設定已經寫入，訊息說明要重跑 `speclink update`，和 CLI 現在相同。
- 蓋章、丟棄工單、沿用章成功之後清快照失敗：只有警告，寫入不復原，和 CLI 現在相同。

**驗收**

- CLI 既有的整合測試全部通過，沒有改期望值。
- 一個新的測試用同一串動詞分別跑 CLI 執行檔與共用的進入點（用 `createEngine` 給的那種輸入），比對輸出與寫入的檔案。
- Node 的測試涵蓋 D4 表格的每一格。
- 共用 crate 的守門測試確認原始碼裡沒有印出、讀環境變數、讀目前目錄與讀 stdin。

**範圍**

- 在範圍內：上面三個 crate、Node 的型別宣告與使用者文件。
- 不在範圍內：`speclink-server`、Speclink Desktop、技能原稿、HTTP 的路由與欄位。

## Risks / Trade-offs

- [跨平台：搬移時路徑或換行的處理在 Windows 走樣] → 只搬位置，不改 `speclink-host` 讀 git 的程式；CI 在三個平台跑同一批 CLI 測試。`createEngine` 的 `root` 可能是相對路徑或帶反斜線，沿用它現在建構時的處理。
- [輸出回歸：搬移時漏掉一個直接印出的地方，順序改變] → 一次搬一個家族、期望值不改；共用 crate 的守門測試擋下任何直接印出。
- [守門測試靠檔案位置判定，搬走之後掃不到] → `no_raw_wire_json` 的掃描範圍改成同時涵蓋 CLI 與共用 crate，並確認它在新位置真的掃得到檔案（故意放一個違規確認會紅）。
- [Node 程序是長命的，環境變數與目前目錄會改變] → 目前目錄完全不讀；環境變數在每次呼叫時查詢，和現在相同。
- [原生檔變大：共用 crate 依賴連 Server 的程式與鑰匙圈] → 在任務裡記下五個平台中本機平台的前後大小。鑰匙圈在 Linux 沒有額外的系統程式庫需求，所以安裝條件不變。
- [`createEngine` 開始寫技能檔與清快照，呼叫端沒有預期] → 只有 CLI 會寫的時候才寫；文件的「行為變更」列出來。
- [`review add-round` 開始檢查檔案路徑，以前能寫入的內容會被拒絕] → 訊息逐條點名違規的路徑，零寫入，可以改正後重送。

## Open Questions

沒有。
