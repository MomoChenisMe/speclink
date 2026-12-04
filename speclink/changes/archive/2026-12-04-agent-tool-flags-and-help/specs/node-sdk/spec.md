## MODIFIED Requirements

### Requirement: dispatch 的輸入輸出契約
<!-- BEFORE: argv 是 --help 時以 Error 拒絕，code 為 invalid_argv，message 是說明文字 -->

engine.dispatch SHALL 接受 argv 字串陣列（與 CLI 動詞詞彙一對一）與選填第二參數（stdin 內容），回傳 Promise；成功時解析為與 CLI --json 對齊的結構化物件（無 --json 形式的動詞回傳含 output 字串的物件）；失敗時以 Error 拒絕——message 為與 CLI 相同的語義化訊息並附 code 欄位。dispatch SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。

dispatch SHALL 由與 CLI 共用的引擎命令層執行：argv 詞彙、回傳形狀與既有錯誤碼值域維持不變；對相同 workspace 狀態，dispatch 的成功結果與錯誤 SHALL 與 CLI 對應動詞語意一致，錯誤碼 SHALL 出自命令層的封閉註冊表（含 invalid_config 與 refused）。規格資料夾的流程設定檔存在但無法解析時，讀取政策的 dispatch 呼叫 SHALL 以 Error 拒絕且 code 為 invalid_config，SHALL NOT 以預設政策繼續執行。

dispatch 的 argv SHALL 由與 CLI 共用的同一份動詞解析處理：CLI 接受的寫法（含 `--name=value` 與 CLI 有的短旗標）dispatch SHALL 同樣接受；CLI 不接受的旗標與多出來的位置參數，dispatch SHALL 以 Error 拒絕、code 為 invalid_argv、message 為與 CLI 相同的解析錯誤文字（不含 ANSI 色碼），SHALL NOT 靜默忽略。argv 帶 `--json` 時，回傳的結構化物件與不帶時相同。argv 要求說明文字（例如 `--help`）時 SHALL NOT 以 Error 拒絕；它的結果見「dispatch 的說明文字請求」。

dispatch SHALL 接受全部有引擎命令的動詞。只能在有 checkout 的一端執行的動詞（drift、review prepare、review scope、verify scope、帶 --skill 的 instructions）SHALL 以 Error 拒絕、code 為 invalid_argv、message 說明原因。dispatch 的回傳內容 SHALL 由與 CLI 共用的同一份輸出定義產生：有 --json 形式的動詞回傳與 CLI --json 內容相同的結構化物件；沒有 --json 形式的動詞回傳 { output }，output 與 CLI 在 --no-color 下的 stdout 相同。有一種情況不經引擎命令：status 沒有給變更名稱、而且專案沒有任何變更時，與 CLI 一樣只有一行提示，回傳 { output }，output 與 CLI 的 stdout 相同。claim SHALL 與 CLI 在本機專案的行為相同：以 Error 拒絕，message 含 CLI 對本機專案的拒絕文字 `claim requires a remote store`。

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

#### Scenario: 需要 checkout 的動詞仍被拒絕

- **WHEN** 執行 dispatch(['drift', 'demo'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 說明這個動詞只能在有 checkout 的一端執行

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


### Requirement: Agent 工具定義的匯出
<!-- BEFORE: description 沒有提 --help 的結果在哪裡；實際的文字寫「說明文字以錯誤訊息回傳」 -->

Node SDK SHALL 匯出常數 agentTool，含三個欄位：`name`（固定是 `speclink`）、`description`（英文，給模型看的說明）、`inputSchema`（JSON Schema）。inputSchema SHALL 描述一個物件：必填的 `argv`（字串陣列）與選填的 `stdin`（字串），不接受其他屬性；身分與範圍 SHALL NOT 出現在 inputSchema。description SHALL 說明下列四件事，並 SHALL 列出每一個有引擎命令的末端動詞與它的一行說明：

- argv 是不含程式名稱的動詞文字。
- 帶 `--stdin` 的動詞把內容放在 stdin。
- 加 `--json` 取得結構化的結果。
- 加 `--help` 取得這個動詞的參數說明，說明文字在結果的 `output`。

每個動詞那一行的寫法見「Agent 工具說明列出每個動詞的旗標」。動詞清單 SHALL 由和 host.dispatch 相同的動詞定義產生：清單裡的每個動詞 SHALL 能被 host.dispatch 解析；需要 checkout 的動詞 SHALL NOT 出現在清單。

#### Scenario: 輸入格式只有 argv 與 stdin

- **WHEN** 檢視 agentTool.inputSchema
- **THEN** 它是型別為 object 的 JSON Schema，properties 只有 argv 與 stdin，required 是 `['argv']`，additionalProperties 是 false

#### Scenario: 說明列出的動詞都能執行

- **WHEN** 取出 agentTool.description 的動詞清單，對每一個動詞以它的動詞文字加 `--help` 以外的最少參數交給共用的解析
- **THEN** 清單的動詞集合等於「有引擎命令的末端動詞」集合；需要 checkout 的動詞（例如 `drift`、`review prepare`、`review scope`、`verify scope`）不在清單

#### Scenario: 工具的輸入直接交給 host.dispatch

- **WHEN** 宿主收到模型依 inputSchema 產生的輸入 `{ argv: ['discuss', 'list', '--json'] }`，加上自己的身分與範圍呼叫 host.dispatch
- **THEN** 回傳討論清單的結構化物件

#### Scenario: 說明指出 --help 的結果在 output

- **WHEN** 檢視 agentTool.description 在動詞清單之前的用法說明
- **THEN** 它有一句說明加 `--help` 可以取得動詞的參數，而且說明文字在結果的 `output`；它沒有「說明文字以錯誤訊息回傳」的說法


## ADDED Requirements

### Requirement: dispatch 的說明文字請求

engine.dispatch、host.dispatch 與 beforeCommand 的 `read` SHALL 在 argv 要求說明文字時解析為 `{ output }`，SHALL NOT 以 Error 拒絕。

「argv 要求說明文字」指 CLI 對同一串 argv 會把說明印到 stdout 並以 exit code 0 結束的寫法：

- argv 含 `--help` 或 `-h`（例如 `['show', '--help']`、`['discuss', '--help']`、`['--help']`）。
- argv 用 `help` 子指令（例如 `['help', 'show']`、`['discuss', 'help', 'show']`、`['help']`）。

結果的規則：

- argv 指名一個動詞或一個動詞家族時，`output` SHALL 與 CLI 對同一串 argv 印到 stdout 的文字相同，去掉結尾的換行，不含 ANSI 色碼。
- argv 沒有指名動詞（`['--help']`、`['-h']`、`['help']`）時，`output` SHALL 是共用的動詞解析的頂層說明：它列出 dispatch 認得的頂層動詞，SHALL NOT 列出 CLI 自己的指令家族（例如 `init`、`update`、`auth`），所以它與 CLI 頂層的 `--help` 不相同。
- 結果的物件 SHALL 只有 `output` 一個欄位；argv 另帶 `--json` 時結果相同。
- 這次呼叫 SHALL NOT 呼叫 beforeCommand 與 afterCommit，SHALL NOT 呼叫儲存的任何函式，SHALL NOT 寫入任何文件；argv 的其餘內容、`stdin` 與 `fields` SHALL 被忽略。
- host.dispatch 對身分、範圍與 `fields` 形狀的檢查 SHALL 照常在前：格式不合時仍以 `invalid_argv` 拒絕。
- 三個入口對同一串 argv 的 `output` SHALL 相同。

用法錯誤 SHALL 維持以 Error 拒絕、code 為 `invalid_argv`、message 為與 CLI 相同的解析錯誤文字：不認得的旗標、缺少必填參數、只給動詞家族而沒有子動詞（例如 `['discuss']`，CLI 以 exit code 2 結束）。CLI 的 `--help` 文字、輸出去向與 exit code SHALL 維持位元級一致。

#### Scenario: engine.dispatch 的 --help 回傳說明文字

- **WHEN** 對一個本機專案執行 engine.dispatch(['list', '--help'])
- **THEN** Promise 解析為只有 `output` 一個欄位的物件，`output` 與執行 speclink list --help 時 stdout 的文字（去掉結尾換行）相同，不含 ANSI 色碼

#### Scenario: host.dispatch 的 --help 不經掛鉤與儲存

- **WHEN** 以會記錄每次呼叫的儲存與 beforeCommand、afterCommit 建立 host，以身分 `{ id: 'u_1', displayName: 'Alice' }` 在範圍 `s1` dispatch `['show', '--help']`
- **THEN** Promise 解析為 `{ output }`，`output` 以 `Show change or spec content` 開頭並含 `Usage: speclink show [OPTIONS] [ITEM]`；beforeCommand 與 afterCommit 的呼叫次數是 0，儲存的 list、read、commit 的呼叫次數都是 0

#### Scenario: 寫入動詞帶 --help 不寫入

- **WHEN** 對沒有任何變更的本機專案執行 engine.dispatch(['new', 'change', 'demo', '--help'], { stdin: '內容' })
- **THEN** Promise 解析為 `{ output }`，`output` 是 new change 的說明文字；隨後 dispatch(['list', '--json']) 的 changes 是空陣列

#### Scenario: read 的結果與 host.dispatch 相同

- **WHEN** 在 beforeCommand 裡呼叫 read(['show', '--help'])，並另外以同一個身分與範圍呼叫 host.dispatch 執行 `['show', '--help']`
- **THEN** 兩個值深度相等；read 的這次呼叫沒有讓 beforeCommand 再被呼叫，儲存的三個函式沒有因為它被呼叫

#### Scenario: 要求說明文字的幾種寫法

- **WHEN** 對一個本機專案分別以下表的 argv 執行 engine.dispatch
- **THEN** 每一列的結果如表

##### Example: 寫法與結果

| argv | 結果 | 說明 |
| --- | --- | --- |
| `['show', '--help']` | 解析為 `{ output }`，output 以 `Show change or spec content` 開頭 | 長旗標 |
| `['show', '-h']` | 與 `['show', '--help']` 的 output 相同 | 短旗標 |
| `['help', 'show']` | 解析為 `{ output }`，output 以 `Show change or spec content` 開頭 | help 子指令 |
| `['discuss', '--help']` | 解析為 `{ output }`，output 含 `Usage: speclink discuss [OPTIONS] <COMMAND>` | 動詞家族的說明 |
| `['--help']` | 解析為 `{ output }`，output 以 `Usage: speclink [OPTIONS] <COMMAND>` 開頭，列出 `list` 與 `discuss`，沒有 `init` | 頂層說明 |
| `['show', '--help', '--json']` | 與 `['show', '--help']` 的結果相同 | 另帶 --json |
| `['discuss']` | 以 Error 拒絕，code 為 `invalid_argv` | 缺子動詞是用法錯誤，CLI 以 exit code 2 結束 |
| `['list', '--no-such-flag']` | 以 Error 拒絕，code 為 `invalid_argv` | 不認得的旗標 |
| `['--version']` | 以 Error 拒絕，code 為 `invalid_argv` | 頂層 --version 不在共用解析的範圍 |

#### Scenario: host.dispatch 的身分檢查在前

- **WHEN** 以空字串的身分識別呼叫 host.dispatch 執行 `['show', '--help']`
- **THEN** Promise 以 Error 拒絕，code 為 `invalid_argv`，儲存沒有被呼叫

#### Scenario: CLI 的 --help 不變

- **WHEN** 於這個變更前後執行 speclink show --help
- **THEN** stdout 逐位元相同，exit code 都是 0，stderr 都是空的


### Requirement: Agent 工具說明列出每個動詞的旗標

agentTool.description 與 agentToolDescription() 的動詞清單 SHALL 在每個動詞那一行列出這個動詞的選填旗標，讓模型不必先查 `--help` 就能組出合法的 argv。

每一行的格式是 `- <用法>: <一行說明>`。`<用法>` SHALL 是 CLI 對這個動詞的 usage 行（去掉 `Usage: speclink `）把 `[OPTIONS]` 換成選填旗標清單的結果：

- 每個選填旗標一組方括號，寫長名：不接值的寫成 `[--json]`，接值的寫成 `[--sort <SORT>]`，值的名稱與這個動詞 `--help` 的 Options 段相同。
- 旗標的順序 SHALL 與這個動詞 `--help` 的 Options 段相同。
- 沒有任何旗標可列時 SHALL 直接去掉 `[OPTIONS]`（例如 `in-progress add <NAME>`）。
- usage 行的其餘部分（必填的旗標、位置參數、必填的群組）SHALL 維持 CLI 的寫法。
- 任何一行 SHALL NOT 含 `[OPTIONS]`。

下列旗標 SHALL NOT 列出：

- `--no-color` 與 `--help`。
- 已經寫在 usage 行其餘部分的旗標：必填的旗標（例如 `change depends` 的 `--on`）與必填群組裡的旗標（例如 `change rank` 的 `--before` 與 `--after`，usage 行寫成 `<--before <OTHER>|--after <OTHER>>`）。
- CLI 的 `--help` 沒有列出的隱藏旗標。例外維持現狀：`review stamp` 與 `verify stamp` 的 `--stdin` 照舊寫在行尾。
- 加上它之後這個動詞只能在 CLI 執行的旗標（dispatch 會以「只能在 CLI 那一端執行」拒絕），例如 `instructions` 的 `--skill`。這個判斷 SHALL 由和 host.dispatch 相同的動詞定義得出，SHALL NOT 是手寫的旗標清單。

必須配另一個旗標才合法的旗標（例如 `list` 的 `--detail` 必須配 `--json`）SHALL 照常列出：單獨使用是用法錯誤，不是只能在 CLI 執行。

agentToolDescription 帶 `exclude` 時，留下的每一行 SHALL 與 agentTool.description 的同一行相同。動詞的集合、順序、每行的一行說明、`Verbs:` 之前的用法說明（「Agent 工具定義的匯出」規定的句子除外）SHALL 不因這條需求改變。CLI 的 `--help` 與 usage 行 SHALL 維持位元級一致（仍然寫 `[OPTIONS]`）。

#### Scenario: 動詞那一行列出旗標與值的位置

- **WHEN** 檢視 agentTool.description 的動詞清單
- **THEN** 各動詞那一行如下表

##### Example: 四個動詞的那一行

| 動詞 | 那一行 | 說明 |
| --- | --- | --- |
| list | `- list [--specs] [--changes] [--sort <SORT>] [--json] [--detail] [--archived]: List changes or specs` | 接值的 `--sort` 標出 `<SORT>`；`--detail` 必須配 `--json`，照常列出 |
| show | `- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content` | 沒有 `--no-color` 與 `--help`；位置參數維持 `[ITEM]` |
| instructions | `- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [ARTIFACT]: Get instructions for an artifact` | 沒有 `--skill` |
| in-progress add | `- in-progress add <NAME>: Mark a change as in-progress` | 沒有旗標可列，`[OPTIONS]` 直接去掉 |

#### Scenario: 沒有任何一行還寫 OPTIONS

- **WHEN** 檢視 agentTool.description 與 agentToolDescription({ exclude: ['review', 'verify'] }) 的每一行
- **THEN** 沒有任何一行含 `[OPTIONS]`、`--no-color` 或 `--help`；`Verbs:` 之前的用法說明提到 `--help` 的那一句不算

#### Scenario: 列出的旗標都被解析接受

- **WHEN** 取出 agentTool.description 每一行方括號裡的旗標，逐一加到這個動詞的最少參數之後（接值的旗標另給一個值），交給 host.dispatch
- **THEN** 沒有任何一次的錯誤是「不認得的旗標」，也沒有任何一次的錯誤指出這個動詞只能在 CLI 那一端執行

#### Scenario: 蓋章的 --stdin 照舊顯示

- **WHEN** 檢視 agentTool.description 的 `review stamp` 與 `verify stamp` 兩行
- **THEN** 兩行都含 `--stdin`，並列出 `[--accept]` 與 `[--agent <AGENT>]`

#### Scenario: 排除動詞後留下的行相同

- **WHEN** 執行 agentToolDescription({ exclude: ['archive'] })
- **THEN** 回傳的動詞清單裡 `list` 那一行與 agentTool.description 的 `list` 那一行相同，都列出 `[--specs]`

#### Scenario: CLI 的 usage 行不變

- **WHEN** 執行 speclink list --help
- **THEN** stdout 的 usage 行仍然是 `Usage: speclink list [OPTIONS]`，整份輸出與這個變更之前逐位元相同
