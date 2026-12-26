## ADDED Requirements

### Requirement: createEngine 提供符合環境的技能

createEngine 回傳的引擎 SHALL 有方法 `skills(options?)`，回傳 Promise，解析為這個環境該用的整組技能：

- `version`（字串）：技能範本的版本；
- `source`（字串）：`'server'` 或 `'builtin'`；
- `skills`（陣列，依名稱排序）：每一項有 `name`（不帶 `speclink-` 前綴）、`description` 與 `content`（SKILL.md 的全文），三者都是字串，`description` 取自同一份全文。

選項都是選填。不認得的鍵、值不是字串的鍵（包含 `undefined`）SHALL 拒絕：

| 選項 | 值 | 預設 |
| --- | --- | --- |
| `target` | `claude`、`codex`、`copilot`、`pi`、`cursor`、`neutral` | `neutral` |
| `invocation` | `cli`、`tool-call`，只能和 `neutral` 一起給 | `tool-call` |
| `toolName` | 2 到 50 個小寫英數與單一連字號，不以連字號開頭或結尾，不是內建工具的名稱（含 codex 的別名 `agents`）；只能和 `neutral` 一起給 | `speclink` |

技能的集合與全文 SHALL 和 CLI 在同一個 checkout 為同一個工具安裝的相同：

- 規格在本機資料夾時，SHALL 由套件產生，`source` 是 `'builtin'`。
- 規格在 Server、而握手宣告了技能時，SHALL 取自 Server，`version` 是 Server 的版本，`source` 是 `'server'`。這時的失敗 SHALL 以 Error 拒絕，SHALL NOT 改用套件產生的技能。
- 規格在 Server、而握手沒有宣告技能時（還沒有這個入口的舊 Server），SHALL 由套件以「規格不在 checkout」與預設的 worktree 政策產生，`source` 是 `'builtin'`，SHALL NOT 送出要技能的請求。`root` 底下留著的規格資料夾，它的 worktree 政策 SHALL NOT 影響結果；CLI 會看那個政策，這是兩者唯一的差別。內文裡規格資料夾的名稱和 CLI 寫的相同。

選項不合法時 SHALL 以 Error 拒絕，code 是 `invalid_argv`，message 點名那個鍵，SHALL NOT 連線。連線與登入的失敗 SHALL 用「規格在 Server 時的錯誤碼」。

Server 的回應有下列任何一種情況時，SHALL 以 Error 拒絕，code 是 `error`，SHALL NOT 回傳部分結果：

- 不是技能清單的格式；
- 不是正好一個工具的技能，或不是請求的那一個工具；
- 技能的名稱不符合 workspace-tools「remote 專案的技能取自 Server」的規則，或重複：宿主可能拿名稱當資料夾名稱，所以像路徑的名稱 SHALL NOT 交給宿主；
- 某一支技能沒有全文，或全文沒有描述。

後兩項的 message SHALL 點名那支技能。Server 對這個工具沒有任何技能時不是錯誤，`skills` 是空陣列。

這個方法 SHALL NOT 寫入任何檔案，也 SHALL NOT 保留結果：每次呼叫都重新取得。

#### Scenario: 本機專案的技能和 CLI 安裝的相同

- **WHEN** 對一個執行過 speclink init --tools claude 的本機專案，執行 await engine.skills({ target: 'claude' })
- **THEN** `source` 是 `'builtin'`；名稱的集合等於 `.claude/skills/` 底下的 speclink- 資料夾去掉前綴；每一支的 `content` 等於對應的 SKILL.md

#### Scenario: 規格在 Server 時取自 Server

- **WHEN** 宿主以技能清單 discuss、propose、apply 建立，引擎連到它，執行 await engine.skills()
- **THEN** `source` 是 `'server'`；`version` 等於握手宣告的技能版本；`skills` 正好有 apply、discuss、propose 三支；全文以呼叫 `speclink` 工具表述動詞，不含規格資料夾的路徑

#### Scenario: worktree 政策決定兩支技能

- **WHEN** 流程設定的 worktree 是 true 與 false 時各執行一次 engine.skills()
- **THEN** 前者含 apply-with-worktree 與 worktree-merge，後者不含，其餘相同；兩種規格位置的結果一致

#### Scenario: Server 沒有宣告技能

- **WHEN** 引擎連到握手沒有宣告技能的舊 Server，執行 engine.skills({ target: 'claude' })
- **THEN** `source` 是 `'builtin'`；沒有送出要技能的請求；全文等於 speclink update 在連到同一個 Server 的 checkout 寫下的內容；checkout 裡留著 `openspec/` 或 `spec_dir` 指定的規格資料夾，而它沒有開啟 worktree 時也相同

#### Scenario: Server 給的名稱是路徑

- **WHEN** Server 回應的技能名稱是 `../../escape`
- **THEN** Promise 以 Error 拒絕，code 是 `error`，message 含 `../../escape`；沒有回傳任何技能

#### Scenario: 回應不是技能清單

- **WHEN** 握手宣告了技能，而 Server 對技能的請求回 200 與一段 HTML
- **THEN** Promise 以 Error 拒絕，code 是 `error`；沒有改用套件產生的技能

#### Scenario: 登入失效

- **WHEN** 握手成功，而 Server 對技能的請求回 401
- **THEN** Promise 以 Error 拒絕，code 是 `permission_denied`，message 指向 `store` 的 `token` 或 `send`

#### Scenario: 途中離線

- **WHEN** 握手成功之後、取得技能之前連線中斷
- **THEN** Promise 以 Error 拒絕，code 是 `unavailable`；沒有回傳任何技能

##### Example: 選項的檢查

| 選項 | 結果 |
| --- | --- |
| 沒有給 | 成功，等於 `{ target: 'neutral', invocation: 'tool-call', toolName: 'speclink' }` |
| `{ target: 'codex' }` | 成功 |
| `{ target: 'github-copilot' }` | 拒絕，message 含 `github-copilot` 與六個合法值 |
| `{ target: 'claude', toolName: 'spec' }` | 拒絕，message 含 `toolName` |
| `{ toolName: '../spec' }` | 拒絕，message 含 `toolName` |
| `{ target: undefined }` | 拒絕，message 含 `target` |
| `{ specInCheckout: false }` | 拒絕，message 含 `specInCheckout` |

### Requirement: createEngine 提供自己的 Agent 工具定義

createEngine 回傳的引擎 SHALL 有方法 `agentTool(options?)`，同步回傳 `{ name, description, inputSchema }`。`name` 與 `inputSchema` SHALL 和套件匯出的 `agentTool` 相同。`description` SHALL 列出這個引擎的 dispatch 能執行的每一個末端動詞，含需要 checkout 的動詞；每一行的寫法依「Agent 工具說明列出每個動詞的旗標」。

- 這個引擎一律拒絕的動詞與旗標 SHALL NOT 列出：規格在本機資料夾時是 `claim`；規格在 Server 時是遠端不支援的旗標，例如 `archive` 的 `--all`，而 `archive` 那一行也 SHALL NOT 寫成可以給多個變更。這個判斷 SHALL 由和 dispatch 相同的規則得出，SHALL NOT 是手寫的清單。
- `instructions` 那一行 SHALL 列出 `--skill`。
- `review stamp` 與 `verify stamp` 兩行 SHALL NOT 列出 `--stdin`：指紋由引擎從 checkout 算出。
- 用法說明舉例哪些內容放在 stdin 的那一句 SHALL NOT 提到蓋章的範圍，理由同上。
- 用法說明關於 `path` 的那一句 SHALL 符合這個引擎：規格在本機資料夾時，說明文件的 `path` 是專案裡可以讀的檔案、變更與討論的文件一律用動詞改；規格在 Server 時，說明文件的 `path` 是儲存的鍵、不能打開，而結果提到的程式檔（例如審查發現的 `path`）與 `instructions apply` 給的 `contextFiles` 是可以讀的檔案。其餘的用法說明 SHALL 和 `agentTool.description` 相同。

`options.exclude` 的格式、比對與錯誤 SHALL 和 `agentToolDescription` 相同，比對的對象是這個引擎的清單。`options` 含其他鍵時 SHALL 同步拋出錯誤。

這個方法 SHALL NOT 連線，所以規格在 Server 時，說明 SHALL NOT 隨著 Server 宣告的能力改變：引擎支援、而 Server 可能太舊的動詞與旗標（例如 `review carry`、`archive` 的 `--skip-specs`）照常列出。連到沒有宣告的 Server 時，dispatch 依「規格在 Server 時的錯誤碼」以 `refused` 拒絕，message 說明是 Server 不支援。

套件匯出的 `agentTool` 與 `agentToolDescription` SHALL 逐位元不變。

#### Scenario: 列出需要 checkout 的動詞

- **WHEN** 分別對本機資料夾與連到 Server 的引擎檢視 engine.agentTool().description
- **THEN** 兩者都有 `drift`、`review prepare`、`review carry`、`review scope`、`verify scope` 各一行；套件匯出的 `agentTool.description` 沒有這五行

#### Scenario: 不列這個引擎會拒絕的動詞與旗標

- **WHEN** 比較兩種引擎的說明
- **THEN** 本機資料夾的說明沒有 `claim`，`archive` 那一行有 `[--all]`；連到 Server 的說明有 `claim`，`archive` 那一行沒有 `[--all]`

#### Scenario: 列出的都能執行

- **WHEN** 取出 engine.agentTool().description 的每一個動詞與旗標，逐一交給 engine.dispatch 解析
- **THEN** 沒有任何一次以「不認得的旗標」或「不能在這裡執行」拒絕

#### Scenario: 技能用到的動詞都在清單裡

- **WHEN** 對連到 Server 的引擎，從 engine.skills() 每一支全文取出它叫模型執行的 speclink 動詞
- **THEN** 除了安裝、更新、連線與登入的動詞，每一個都在 engine.agentTool().description 的清單裡

#### Scenario: 舊的 Server 不支援的動詞

- **WHEN** 引擎連到握手沒有宣告沿用章與封存旗標的 Server
- **THEN** engine.agentTool().description 和連到新的 Server 時相同，仍然有 `review carry` 那一行與 `archive` 的 `[--skip-specs]`；執行它們時 dispatch 以 `refused` 拒絕，message 說明 Server 不支援

#### Scenario: 拿掉動詞

- **WHEN** 執行 engine.agentTool({ exclude: ['drift', 'archive'] })
- **THEN** 說明沒有 `drift` 與頂層的 `archive`，仍然有 `discuss archive`；其餘各行不變

#### Scenario: 不合法的選項

- **WHEN** 分別執行 engine.agentTool({ exclude: ['drfit'] }) 與 engine.agentTool({ include: ['list'] })
- **THEN** 兩次都同步拋出錯誤；第一次的 message 含 `drfit`，第二次含 `include`

### Requirement: createEngine 印出技能原稿

engine.dispatch 收到帶 `--skill <名稱>` 的 `instructions` 時 SHALL 解析為 `{ output }`，`output` 等於 CLI 對同一串 argv 印到 stdout 的文字。這個呼叫 SHALL NOT 讀取規格，也 SHALL NOT 連線；規格在本機資料夾與在 Server 時結果相同。

名稱不認得時 SHALL 以 Error 拒絕，code 是 `not_found`，message 和 CLI 相同。`host.dispatch` SHALL 照舊以 `invalid_argv` 拒絕。

#### Scenario: 取得測試先行的原稿

- **WHEN** 執行 engine.dispatch(['instructions', '--skill', 'tdd'])
- **THEN** Promise 解析為只有 `output` 的物件，內容和 speclink instructions --skill tdd 的 stdout 逐位元相同

#### Scenario: 規格在 Server 時不連線

- **WHEN** 對 `send` 會拋錯的引擎執行 engine.dispatch(['instructions', '--skill', 'audit'])
- **THEN** Promise 解析為 `{ output }`；`send` 沒有被呼叫

#### Scenario: 不認得的技能

- **WHEN** 執行 engine.dispatch(['instructions', '--skill', 'no-such-skill'])
- **THEN** Promise 以 Error 拒絕，code 是 `not_found`，message 含 `no-such-skill`

#### Scenario: host.dispatch 不變

- **WHEN** 對宿主執行 host.dispatch，argv 是 `['instructions', '--skill', 'tdd']`
- **THEN** Promise 以 Error 拒絕，code 是 `invalid_argv`

## MODIFIED Requirements

### Requirement: dispatch 的輸入輸出契約

<!-- BEFORE: 帶 --skill 的 instructions 原本以 invalid_argv 拒絕；實作技能會叫 Agent 執行它，所以 createEngine 改成執行。 -->
<!-- REMOVED-SCENARIO: 帶 --skill 的 instructions 被拒絕 -->

engine.dispatch SHALL 接受 argv 字串陣列（與 CLI 動詞詞彙一對一）與選填第二參數（stdin 內容），回傳 Promise；成功時解析為與 CLI --json 對齊的結構化物件（無 --json 形式的動詞回傳含 output 字串的物件）；失敗時以 Error 拒絕——message 為與 CLI 相同的語義化訊息並附 code 欄位。dispatch SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。

engine.dispatch SHALL 由與 CLI 共用的執行程式執行（見 command-runtime「有 checkout 時執行動詞的程式只有一份」）：argv 詞彙、回傳形狀與既有錯誤碼值域維持不變；對相同 workspace 狀態，dispatch 的成功結果與錯誤 SHALL 與 CLI 對應動詞語意一致——規格在本機資料夾時與 CLI 的本機專案比，規格在 Server 時與連到同一個 Server 的 CLI 比；錯誤碼 SHALL 出自命令層的封閉註冊表（含 invalid_config 與 refused），規格在 Server 時另有「規格在 Server 時的錯誤碼」列出的三個值。規格資料夾的流程設定檔存在但無法解析時，讀取政策的 dispatch 呼叫 SHALL 以 Error 拒絕且 code 為 invalid_config，SHALL NOT 以預設政策繼續執行。

dispatch 的 argv SHALL 由與 CLI 共用的同一份動詞解析處理：CLI 接受的寫法（含 `--name=value` 與 CLI 有的短旗標）dispatch SHALL 同樣接受；CLI 不接受的旗標與多出來的位置參數，dispatch SHALL 以 Error 拒絕、code 為 invalid_argv、message 為與 CLI 相同的解析錯誤文字（不含 ANSI 色碼），SHALL NOT 靜默忽略。argv 帶 `--json` 時，回傳的結構化物件與不帶時相同。argv 要求說明文字（例如 `--help`）時 SHALL NOT 以 Error 拒絕；它的結果見「dispatch 的說明文字請求」。

engine.dispatch SHALL 接受 CLI 在本機專案能執行的全部讀寫規格的動詞，包含需要 checkout 的動詞（見「createEngine 執行需要 checkout 的動詞」）。帶 --skill 的 instructions 依「createEngine 印出技能原稿」執行。dispatch 的回傳內容 SHALL 由與 CLI 共用的同一份輸出定義產生：有 --json 形式的動詞回傳與 CLI --json 內容相同的結構化物件；沒有 --json 形式的動詞回傳 { output }，output 與 CLI 在 --no-color 下的 stdout 相同。status、analyze、instructions、drift 沒有給變更名稱、而且專案沒有任何變更時，engine.dispatch 與 CLI 一樣只有一行提示，回傳 { output }，output 與 CLI 的 stdout 相同；host.dispatch 只有 status 這樣回傳，analyze 與 instructions 以 code not_found 拒絕。CLI 由 git 補上的值（change landed 沒帶 --commit 時的 HEAD、in-progress add 記下的分支），engine.dispatch SHALL 同樣由專案資料夾的 git 補上。規格在本機資料夾時，claim SHALL 與 CLI 在本機專案的行為相同：以 Error 拒絕，message 含 CLI 對本機專案的拒絕文字 `claim requires a remote store`。

沒有 --json 形式的動詞，CLI 另有提示文字印到 stderr 時（例如 archive 在變更沒有任務證據時的提示），dispatch 回傳的物件 SHALL 另帶 stderr 欄位，內容與 CLI 為該動詞印到 stderr 的提示文字相同；沒有這種文字時 SHALL NOT 帶 stderr 欄位。discuss conclude 的結論已寫入、而收尾的封存步驟失敗時，dispatch SHALL 解析為 conclude 的結構化物件並另帶 closingError 欄位（失敗原因的文字），SHALL NOT 以 Error 拒絕：結論已經寫入，拒絕會讓呼叫端以為沒有寫入而重試。

#### Scenario: 寫入動詞經 stdin 參數
- **WHEN** 對含變更 demo 的專案執行 await engine.dispatch(['new', 'artifact', 'proposal', '--change', 'demo', '--stdin'], { stdin: 內容字串 })
- **THEN** 專案的 speclink/changes/demo/proposal.md 的內容是傳入的字串，dispatch 解析為成功結果

#### Scenario: 錯誤以語義化例外傳遞
- **WHEN** 對一個本機專案執行 dispatch(['claim', 'x'])
- **THEN** Promise 以 Error 拒絕，message 為語義化訊息（含 `claim requires a remote store`）並附 code 欄位，宿主可將 message 直接回給 agent；專案裡沒有任何檔案被寫入

#### Scenario: 並發 dispatch 不死結
- **WHEN** 對同一引擎並發發出多個 dispatch 呼叫（讀取與寫入的動詞都有）
- **THEN** 全部呼叫在有限時間內完成（無互等死結），事件迴圈期間可持續處理其他工作

#### Scenario: 壞工作流設定經 dispatch 拒絕
- **WHEN** 專案的 speclink/config.yaml 是無法解析的 YAML 文字，執行 dispatch(['new', 'change', 'demo'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_config，message 指出工作流設定無法解析與原因

#### Scenario: 不認得的旗標被拒絕

- **WHEN** 執行 dispatch(['list', '--no-such-flag'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 與執行 speclink list --no-such-flag 時 stderr 的錯誤文字相同（不含 ANSI 色碼）

#### Scenario: 多出來的位置參數被拒絕

- **WHEN** 執行 dispatch(['status', 'extra-one', 'extra-two'])，而 CLI 對同一串 argv 回報解析錯誤
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv

#### Scenario: 等號寫法與 CLI 相同

- **WHEN** 執行 dispatch(['list', '--sort=name'])
- **THEN** 結果與 dispatch(['list', '--sort', 'name']) 相同

#### Scenario: 帶 --json 時回傳形狀不變

- **WHEN** 分別執行 dispatch(['list']) 與 dispatch(['list', '--json'])
- **THEN** 兩者解析為相同的結構化物件

#### Scenario: 蓋章的 --stdin 只有 dispatch 接受

- **WHEN** 對任務全完成、末輪沒有必修 finding 的 change beta 執行 dispatch(['review', 'stamp', 'beta', '--stdin'], { stdin: 蓋章 JSON })，並在本機 repo 執行 speclink review stamp beta --stdin
- **THEN** dispatch 解析為 { change: 'beta' }；CLI 以 exit code 2 結束、沒有寫入，stderr 是解析錯誤

#### Scenario: 給了 stdin 卻沒帶 --stdin

- **WHEN** 執行 dispatch(['new', 'artifact', 'proposal', '--change', 'beta'], { stdin: 內容字串 })
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 指出要帶 --stdin，專案裡沒有任何檔案被寫入

#### Scenario: 原本不支援的動詞現在能用

- **WHEN** 對含變更 demo 的 workspace 執行 dispatch(['show', 'demo'])
- **THEN** Promise 解析為與 speclink show demo --json 內容相同的結構化物件

#### Scenario: 沒有 --json 形式的動詞回傳 output

- **WHEN** 執行 dispatch(['artifact', 'cat', 'proposal', '--change', 'demo'])
- **THEN** Promise 解析為 { output }，output 與 speclink artifact cat proposal --change demo --no-color 的 stdout 相同

#### Scenario: stderr 的提示經 stderr 欄位回傳

- **WHEN** 對任務全完成、沒有任務證據的變更 beta 執行 dispatch(['archive', 'beta', '-y'])
- **THEN** Promise 解析為 { output, stderr }，output 與 speclink archive beta -y --no-color 的 stdout 相同，stderr 與它的 stderr 相同（一行零證據提示）

#### Scenario: 沒有 stderr 文字時不帶 stderr 欄位

- **WHEN** 執行 dispatch(['new', 'change', 'demo'])
- **THEN** Promise 解析的物件只有 output 一個欄位

#### Scenario: 結論已寫入但收尾封存失敗

- **WHEN** 一份討論記錄已轉出的變更都已不在進行中、而收尾的封存步驟會失敗，執行 dispatch(['discuss', 'conclude', 該記錄的 slug, '--stdin'], { stdin: 結論內容 })
- **THEN** Promise 解析為含 slug、status 為 concluded 與 closingError 的物件，closingError 是失敗原因的文字；記錄的結論已寫入；Promise 不以 Error 拒絕

#### Scenario: dispatch 執行 change rank

- **WHEN** 以 fs 形式的引擎對含 a（有順序鍵）與 c（無順序鍵）兩個提案中變更的專案執行 dispatch(['change', 'rank', 'c', '--before', 'a', '--json'])
- **THEN** 回傳 `{ change: 'c', anchor: 'a', position: 'before' }`；隨後 dispatch(['plan', '--json']) 的 changes 順序 c 在 a 前

#### Scenario: 需要 checkout 的動詞可以執行

- **WHEN** 對含變更 demo 的本機專案執行 engine.dispatch(['drift', 'demo'])
- **THEN** Promise 解析為與 speclink drift demo --json 內容相同的結構化物件

#### Scenario: 沒有任何變更時的提示

- **WHEN** 對沒有任何變更的本機專案，分別執行 engine.dispatch(['status'])、engine.dispatch(['analyze'])、engine.dispatch(['instructions', 'proposal'])、engine.dispatch(['drift'])
- **THEN** 每一個都解析為 { output }，output 與 CLI 執行同一個動詞的 stdout 相同；Promise 不以 Error 拒絕

#### Scenario: 落地的 commit 取自 HEAD

- **WHEN** 專案資料夾是 git checkout，執行 engine.dispatch(['change', 'landed', 'demo'])
- **THEN** demo 的 metadata 記下 HEAD 的完整 commit，和 CLI 不帶 --commit 執行時相同
