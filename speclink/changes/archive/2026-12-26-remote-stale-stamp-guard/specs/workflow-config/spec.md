## MODIFIED Requirements

### Requirement: workflow-config conversation 動詞

<!-- BEFORE: 情境寫死了命令名稱的數量，別的變更新增命令時就不成立；改成只說這個動詞沒有新增名稱。 -->

CLI SHALL 提供 speclink workflow-config conversation（旗標 --json 與 --no-color，無 stdin），印出對話用語的有效值：依「工作流政策的正典歸屬與三層解析順序」解析後的 plain 或 technical。這個動詞 SHALL 是唯讀的，SHALL NOT 改動任何檔案或文件。

輸出：

- 人眼輸出 SHALL 是 stdout 的一行，內容恰為 plain 或 technical，沒有標籤、沒有 ANSI 色彩；--no-color 下的輸出相同。
- 帶 --json 時 stdout SHALL 是一個 JSON 物件，恰有一個欄位 conversation（字串，值為 "plain" 或 "technical"）。
- 輸出 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變。
- 成功時 exit code 0，stderr 無輸出。

失敗：

- config 文件無法解析時 SHALL 沿用既有 fail-closed 行為：非零 exit code、stderr 指出檔案與解析原因、stdout 無輸出；環境變數 SHALL NOT 讓壞檔被忽略。
- 指令後面多帶位置參數時 SHALL 以非零 exit code 拒絕，stderr 說明用法錯誤，SHALL NOT 把該參數當成要寫入的值。

三種形態：

- 本機模式讀 speclink/config.yaml，環境變數取自執行 CLI 的程序。
- remote 模式 SHALL 經既有連線讀取 server 端 config 文件，再套用執行 CLI 那台電腦的 SPECLINK_CONVERSATION；連線離線或認證失效時 SHALL 以非零 exit code 失敗並輸出語義化訊息，SHALL NOT 以內建預設代替。這個動詞不寫入，所以沒有 revision 衝突的情況。
- SDK 的 dispatch SHALL 接受 ['workflow-config', 'conversation']，解析出的物件與 CLI 帶 --json 的輸出相等；createEngine 的 dispatch SHALL 套用 Node 程序的 SPECLINK_CONVERSATION，宿主套件（createHost）的 dispatch SHALL NOT 讀取環境變數。

這個動詞 SHALL 沿用讀流程設定的引擎命令：宿主的 beforeCommand 掛鉤收到的 `command` SHALL 是 workflow-config-show，`commandNames` SHALL NOT 因本動詞新增名稱，HTTP 入口 SHALL NOT 新增路由。beforeCommand 掛鉤的 `read` SHALL 接受這個動詞（它不寫入任何文件）。

#### Scenario: 人眼輸出一行有效值

- **WHEN** speclink/config.yaml 寫 conversation: technical，執行 speclink workflow-config conversation 與 speclink workflow-config conversation --no-color
- **THEN** 兩次的 exit code 都是 0，stdout 都恰為一行 technical，不含 ANSI 色彩；stderr 無輸出

#### Scenario: --json 的 payload 形狀

- **WHEN** speclink/config.yaml 未寫 conversation，執行 speclink workflow-config conversation --json
- **THEN** exit code 0；stdout 經 JSON 解析後是 {"conversation":"plain"}，沒有其他欄位

#### Scenario: 環境變數覆寫有效值但不改檔案

- **WHEN** speclink/config.yaml 寫 conversation: plain，設定 SPECLINK_CONVERSATION=technical，執行 speclink workflow-config conversation
- **THEN** exit code 0，stdout 是 technical；speclink/config.yaml 逐位元不變

#### Scenario: 輸出不隨 locale 改變

- **WHEN** locale 分別是 tw、ja、en 與未設定，conversation 未設定，執行 speclink workflow-config conversation
- **THEN** 四次的 stdout 都是同一行 plain

#### Scenario: 壞 config fail-closed

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，且設定 SPECLINK_CONVERSATION=technical，執行 speclink workflow-config conversation
- **THEN** exit code 非 0，stderr 指出該檔與解析原因，stdout 無輸出

#### Scenario: 多帶參數時拒絕

- **WHEN** 執行 speclink workflow-config conversation technical
- **THEN** exit code 非 0，stderr 說明用法錯誤，stdout 無輸出；speclink/config.yaml 逐位元不變

#### Scenario: remote 模式套用本機的環境變數

- **WHEN** 於 remote 綁定的 workspace，server 端 config 寫 conversation: plain，本機設定 SPECLINK_CONVERSATION=technical，執行 speclink workflow-config conversation --json
- **THEN** exit code 0；stdout 經 JSON 解析後是 {"conversation":"technical"}；server 端文件不變

#### Scenario: remote 模式離線或認證失效

- **WHEN** 於 remote 綁定的 workspace，連線離線或認證失效，執行 speclink workflow-config conversation
- **THEN** exit code 非 0，stderr 輸出語義化訊息，stdout 無輸出（不印 plain）

#### Scenario: dispatch 與 CLI 的結果相等

- **WHEN** 同一 workspace 內分別執行 speclink workflow-config conversation --json 與 engine.dispatch(['workflow-config', 'conversation'])
- **THEN** dispatch 解析出的物件與 CLI 的 stdout 經 JSON 解析後的值相等

#### Scenario: 不新增命令名稱

- **WHEN** 宿主的 beforeCommand 記下每次收到的 `command`，之後經 host.dispatch 執行 workflow-config conversation，並讀取 `commandNames`
- **THEN** 記下的名稱是 workflow-config-show；`commandNames` 沒有任何為這個動詞新增的名稱

#### Scenario: 掛鉤的 read 可以讀有效值

- **WHEN** 宿主的 beforeCommand 在執行期間呼叫 read(['workflow-config', 'conversation'])
- **THEN** read 回傳含 conversation 欄位的物件，不以 invalid_argv 拒絕，儲存沒有收到寫入
