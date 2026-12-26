## ADDED Requirements

### Requirement: 有 checkout 時執行動詞的程式只有一份

在一個有程式碼的資料夾裡執行讀寫規格的動詞，從解析之後到產生輸出為止的程式 SHALL 只有一份，CLI 與 Node SDK 的 createEngine SHALL 共用它。這份程式涵蓋下列工作：

- 收集 checkout 的事實：git 的狀態、worktree 的副本、檔案指紋、目前的 commit 與分支。
- 依規格放在本機資料夾或 Server，選擇執行方式。
- 執行沒有引擎命令的動詞：drift、review prepare、review carry、review scope、verify scope。
- 動詞寫入之後的收尾：清除品質關卡的快照、同步技能檔。

這份程式 SHALL 由呼叫端取得專案資料夾、操作者身分、環境變數、stdin 的內容與是否上色。它 SHALL NOT 讀取程序的目前目錄、環境變數或 stdin，SHALL NOT 直接寫 stdout 或 stderr，SHALL NOT 結束程序。

每個兩種模式都能用的動詞，本機與遠端的執行方式 SHALL 在同一處宣告；缺任一種 SHALL 使建置失敗。

CLI 的人眼輸出、`--json`、`--no-color` 下的輸出、stderr、exit code 與寫入的檔案 SHALL 與改用這份程式之前逐位元一致，本機專案與連到遠端都是。例外只有下一段的名稱，與 change-diff-scope「review carry 遇到同時的寫入」的拒絕。

變更名稱不是一個變更時，下表的動詞 SHALL 以非零結束，SHALL NOT 寫入任何檔案；以前名稱指到存在的資料夾時會執行，並可能寫到專案外面，或改到封存資料夾裡的變更。

| 動詞 | 名稱 | 訊息 |
| --- | --- | --- |
| `review prepare`、`review scope`、`verify scope` | 含 `/`、`\`、`:` 或 `..`，而且指到存在的資料夾 | `invalid change name: <名稱>` |
| `review prepare`、`review scope`、`verify scope` | 含上列字元，而指不到資料夾 | `change not found: <名稱>`，和以前相同 |
| `review` 與 `verify` 的其他子指令 | 含 `/`、`\`、`:` 或 `..` | `invalid change name: <名稱>`，和以前相同 |
| `review` 與 `verify` 的全部子指令 | 空字串、`.`、`archive` | `change not found: <名稱>` |
| `task done`、`task undone`、`discuss link`、`discuss seal` | 含 `/`、`\`、`:` 或 `..`，而且讀得到要改的文件 | `invalid change name: <名稱>` |

規格文件沒有放在資料夾裡時（連到遠端、內嵌的宿主），對這些名稱的訊息 SHALL 與以前相同。

呼叫端給的相對路徑（`review prepare` 的 `--from`）SHALL 從呼叫端指定的資料夾算：CLI 是目前目錄，createEngine 是建構時給的專案資料夾。找不到時的訊息 SHALL 印出使用者給的原字串。

參數解析、連線與登入的設定、印出與 exit code 屬於入口自己，不在共用的範圍。

#### Scenario: 兩個入口對同一個資料夾的結果相同

- **WHEN** 對內容相同的兩個本機專案（各有一個進行中的 worktree），一個用 CLI、一個用 createEngine 執行同一串動詞：list、show、drift、review prepare、task done、review scope、review add-round、review stamp、archive
- **THEN** 每一個動詞的結構化結果等於 CLI `--json` 的內容；沒有 `--json` 形式的動詞，`output` 等於 CLI `--no-color` 的 stdout
- **AND** 兩個專案裡規格資料夾與 `.speclink/` 的檔案清單相同，內容除了時間戳與專案的絕對路徑之外相同

#### Scenario: CLI 的輸出不變

- **WHEN** 於這個變更前後，在同一份內容上以人眼、`--json`、`--no-color` 執行每一個讀寫規格的動詞，本機專案與連到遠端各一次
- **THEN** stdout 與 stderr 逐位元一致，exit code 相同

#### Scenario: 變更名稱是路徑時不寫到專案外面

- **WHEN** 專案旁邊有一個資料夾 outside，在專案裡執行 speclink review prepare ../../../outside
- **THEN** stderr 是 `Error: invalid change name: ../../../outside`，stdout 沒有內容，exit code 是 1；outside 與專案裡都沒有多出檔案

#### Scenario: 名稱指到已封存的變更時不改它

- **WHEN** 封存資料夾裡有 2026-01-01-old，執行 speclink task done 1 --change archive/2026-01-01-old
- **THEN** stderr 是 `Error: invalid change name: archive/2026-01-01-old`，stdout 沒有內容，exit code 是 1；沒有任何檔案被改動

#### Scenario: 名稱是空字串或封存資料夾

- **WHEN** 分別以空字串、`.`、`archive` 當變更名稱執行 speclink review prepare
- **THEN** 三次都以 exit code 1 結束，stderr 是 `Error: change not found: ` 加上那個名稱；`.speclink/` 沒有多出檔案

#### Scenario: 沒有資料夾時名稱的訊息不變

- **WHEN** 在連到遠端的 checkout 執行 speclink review show archive
- **THEN** stderr 是 `Error: change not found: archive`，exit code 是 1，和改用這份程式之前相同

#### Scenario: 相對的 --from 從專案資料夾算

- **WHEN** Node 程序的目前目錄不是專案資料夾，專案旁邊有 worktree 資料夾 wt，執行 engine.dispatch(['review', 'prepare', 'demo', '--base', 'HEAD', '--from', '../wt'])
- **THEN** 複製過來的快照等於在專案資料夾裡以 CLI 執行同一串 argv 的結果；改成不存在的 `../gone` 時，Promise 以 Error 拒絕，message 印出 `../gone`

#### Scenario: 不依賴程序的目前目錄

- **WHEN** 程序的目前目錄不是任何專案，對資料夾 A 與資料夾 B 各建立一個引擎，同時執行 `list` 與 `review scope`
- **THEN** 兩個結果各自來自自己的資料夾，互不影響

#### Scenario: 執行時不印出任何內容

- **WHEN** 在一個 Node 程序裡以 createEngine 執行會產生警告的動詞（例如對已開工而沒有起點的變更執行 review prepare）
- **THEN** 該程序的 stdout 與 stderr 沒有被寫入任何內容；警告在回傳值的 `stderr` 欄位

#### Scenario: 找不到變更

- **WHEN** 分別以 CLI 與 createEngine 執行 `review scope ghost`，專案沒有變更 ghost
- **THEN** CLI 以 exit code 1 結束，stderr 是 `Error: change not found: ghost`
- **AND** createEngine 的 Promise 以 Error 拒絕，code 是 `not_found`，message 是 `change not found: ghost`；沒有任何檔案被寫入

## MODIFIED Requirements

### Requirement: 動詞文字的解析只有一份

<!-- BEFORE: 沒有引擎命令的動詞（drift、change rank、review prepare、review carry、review scope、verify scope、帶 --skill 的 instructions）都回報為「只能在 CLI 那一端執行」；engine.dispatch(["drift", "add-x"]) 也被拒絕。 -->
<!-- REMOVED-SCENARIO: review carry 只能在 CLI 端執行 -->

把讀寫規格的動詞文字（argv）轉成引擎命令的解析 SHALL 只有一份定義，CLI 與 Node SDK dispatch SHALL 共用它：同一串讀寫規格的動詞 argv 在兩個入口 SHALL 得到相同的接受或拒絕，被拒絕時的錯誤文字 SHALL 相同；頂層的 --version、CLI 自己的指令家族與頂層 --help 不在共用範圍內。這份解析 SHALL NOT 結束程序、SHALL NOT 印出任何內容、SHALL NOT 讀取 stdin、檔案、環境變數或呼叫 git。命令需要而 argv 帶不了的資料——stdin 的內容、worktree 的事實、改了哪些檔與 HEAD commit、看板的順序——SHALL 由呼叫端收集後當成輸入交給解析。沒有對應引擎命令的動詞 SHALL 被明確回報並說明原因——drift、review prepare、review carry、review scope、verify scope 需要 checkout，帶 --skill 的 instructions 印的是內建的技能文字——SHALL NOT 回報成不認得的動詞；有 checkout 的入口怎麼執行它們，見「有 checkout 時執行動詞的程式只有一份」。每個動詞要不要讀 stdin SHALL 由解析結果回報，分三種：不讀、帶 --stdin 才讀、帶 --stdin 或 stdin 不是終端機時讀。CLI 既有的指令、旗標、--help 文字、人眼輸出、--json 與 exit code SHALL 維持位元級一致，只有一個例外：completion 產出的腳本中子指令的排列順序可以改變（補全的功能不變）。review stamp 與 verify stamp 的 --stdin 只有 dispatch 的解析接受（給沒有 checkout 的宿主帶蓋章 JSON）；CLI 的指令沒有這個旗標，CLI 收到它時 SHALL 和變更前一樣以解析錯誤拒絕（exit code 2）。

#### Scenario: 兩個入口對同一串 argv 的結果相同

- **WHEN** 對同一個 workspace 分別執行 speclink list --sort name --json 與 engine.dispatch(['list', '--sort', 'name'])
- **THEN** 兩者得到語意相同的 changes 清單

#### Scenario: 不認得的旗標在兩個入口都被拒絕

- **WHEN** 分別執行 speclink status --no-such-flag 與 engine.dispatch(['status', '--no-such-flag'])
- **THEN** CLI 以非零 exit code 結束、stderr 是解析錯誤；dispatch 以 Error 拒絕、code 為 invalid_argv、message 與 CLI 的錯誤文字相同（不含 ANSI 色碼）

#### Scenario: 解析不結束程序

- **WHEN** 把不合法的 argv、空的 argv 或 --help 交給解析
- **THEN** 解析回傳錯誤或說明文字給呼叫端，呼叫它的程序繼續執行，stdout 與 stderr 沒有任何輸出

#### Scenario: 需要 checkout 的動詞被明確回報

- **WHEN** 對宿主執行 host.dispatch，argv 是 `['drift', 'add-x']`
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 說明這個動詞只能在有 checkout 的一端執行

#### Scenario: 呼叫端提供的資料進入命令

- **WHEN** 呼叫端把 stdin 的內容交給解析，動詞是 new artifact proposal --change demo --stdin
- **THEN** 得到的引擎命令帶有這段內容；呼叫端沒有提供內容時，解析回報 invalid_argv

##### Example: stdin 的三種規則

| 動詞 | 規則 |
| ---- | ---- |
| list | 不讀 |
| new artifact proposal --change demo --stdin | 帶 --stdin 才讀 |
| review stamp demo --stdin | 帶 --stdin 才讀 |
| discuss add-round demo | 帶 --stdin 或 stdin 不是終端機時讀 |
| discuss conclude demo | 帶 --stdin 或 stdin 不是終端機時讀 |

#### Scenario: CLI 拒絕蓋章的 --stdin

- **WHEN** 在本機 repo 執行 speclink review stamp demo --stdin
- **THEN** CLI 以 exit code 2 結束、沒有寫入，stderr 是和變更前相同的解析錯誤（指出不認得 --stdin）；speclink review stamp --help 的說明文字與 speclink completion generate 的補全腳本都沒有列出 stamp 的 --stdin

#### Scenario: CLI 的說明文字不變

- **WHEN** 於這個變更前後，對讀寫規格的每個動詞家族與每個末端動詞執行 --help
- **THEN** stdout 逐位元一致，頂層 speclink --help 的子指令順序相同

#### Scenario: review carry 沒有對應的引擎命令

- **WHEN** 以 argv `review carry demo --base M --stamped S` 交給共用的解析
- **THEN** 解析接受這串 argv，並回報這個動詞需要 checkout、沒有對應的引擎命令

### Requirement: 動詞的輸出只有一份

<!-- BEFORE: 結構化物件與 CLI --json 相同的唯一例外是 discuss conclude 的 closingError 欄位。 -->

每個經命令執行層的動詞，把結果轉成輸出的定義 SHALL 只有一份，CLI 與 Node SDK dispatch SHALL 共用它。這份定義 SHALL 是不產生副作用的函式：SHALL NOT 直接寫 stdout 或 stderr，SHALL NOT 讀取終端機狀態、環境變數或程序層級的顏色開關；是否上色與是否輸出 --json SHALL 由呼叫端以參數指定。CLI 的本機模式與遠端模式 SHALL 經同一份定義產生輸出。CLI 每個動詞在人眼、--json、--no-color 與強制上色四種形式下的 stdout、stderr 與 exit code SHALL 維持位元級一致。有 --json 形式的動詞，Node SDK dispatch 回傳的結構化物件 SHALL 與 CLI --json 輸出解析後的內容相同。例外只有下列兩種，CLI 都以非零的 exit code 與 stderr 的錯誤訊息表達同一件事：

- discuss conclude 的收尾封存失敗：dispatch 的物件另帶 closingError 欄位。
- review scope、verify scope 的結果是 needsInput，或 review carry 的結果是 needsRecheck：createEngine 的 dispatch 的物件另帶 failure 欄位。

#### Scenario: CLI 的輸出不變

- **WHEN** 於這個變更前後，在同一份 workspace 內容上對同一個動詞以人眼、--json、--no-color 三種形式執行
- **THEN** stdout、stderr 逐位元一致，exit code 相同

#### Scenario: dispatch 與 CLI 的 --json 同源

- **WHEN** 對同一個 workspace 分別執行 speclink validate demo --json 與 engine.dispatch(['validate', 'demo'])
- **THEN** dispatch 解析出的物件與 CLI 的 stdout 經 JSON 解析後的值相等

#### Scenario: 輸出不帶色碼除非呼叫端要求

- **WHEN** 呼叫端以不上色的參數取得 list 的人眼輸出
- **THEN** 回傳的文字不含任何 ANSI 色碼，內容與 speclink list --no-color 的 stdout 相同

#### Scenario: 輸出的定義不直接印出

- **WHEN** 在沒有終端機的程序裡取得任一動詞的輸出
- **THEN** 該程序的 stdout 與 stderr 沒有被寫入任何內容，輸出以回傳值交給呼叫端

#### Scenario: 兩種模式同一份輸出

- **WHEN** 對語意相同的內容分別以本機模式與遠端模式執行 speclink discuss list
- **THEN** 兩者的 stdout 逐位元一致
