## ADDED Requirements

### Requirement: workflow-config conversation 動詞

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
- **THEN** 記下的名稱是 workflow-config-show；`commandNames` 的內容與本次修訂前相同（62 個名稱）

#### Scenario: 掛鉤的 read 可以讀有效值

- **WHEN** 宿主的 beforeCommand 在執行期間呼叫 read(['workflow-config', 'conversation'])
- **THEN** read 回傳含 conversation 欄位的物件，不以 invalid_argv 拒絕，儲存沒有收到寫入

## MODIFIED Requirements

### Requirement: 工作流政策的正典歸屬與三層解析順序
<!-- BEFORE: 政策欄位只有 locale、spec_locale、tdd、audit、worktree 五個，沒有 conversation 與 SPECLINK_CONVERSATION -->

工作流政策欄位（locale、spec_locale、tdd、audit、worktree、conversation）的正典值 SHALL 儲存於 speclink/config.yaml（經儲存介面讀取）。有效值 SHALL 依下列順序解析，先命中者勝：SPECLINK_LOCALE／SPECLINK_SPEC_LOCALE／SPECLINK_TDD／SPECLINK_AUDIT／SPECLINK_WORKTREE／SPECLINK_CONVERSATION 環境變數 ＞ speclink/config.yaml ＞ 內建預設（locale 未設定＝English、tdd 與 audit 與 worktree＝false、conversation＝plain）。.speclink.yaml 的同名鍵 SHALL 一律不生效且不產生任何警告（六鍵一致）。布林環境變數僅接受 true 或 false，其他值 SHALL 視為未設定並落到下一層。

conversation（對話用語）的合法值 SHALL 為 plain 與 technical 兩個。SPECLINK_CONVERSATION 去除頭尾空白後僅接受 plain 或 technical（不分大小寫），其他值 SHALL 視為未設定並落到下一層，SHALL NOT 輸出錯誤。speclink/config.yaml 的 conversation 是字串但不是 plain 也不是 technical 時（比對大小寫敏感），解析 SHALL 視為未設定並落到內建預設 plain，SHALL NOT 讓讀取政策的指令失敗；值不是字串時 SHALL 照型別不符處理（fail-closed）。conversation 的有效值 SHALL 由 speclink workflow-config conversation 回報（見需求「workflow-config conversation 動詞」）。

政策欄位由五個增為六個屬刻意變更：既有五個欄位的解析結果與所有輸出 SHALL 維持既有位元級輸出。

workflow-config set SHALL 接受 worktree 鍵（值 true 或 false，非法值的錯誤行為與既有政策鍵一致：非零 exit code、stderr 說明）；workflow-config show 的人眼輸出與 --json payload SHALL 呈現 worktree 欄位（camelCase 欄位名 worktree，布林）。

speclink/config.yaml 檔案存在但無法解析（YAML 語法錯誤或型別不符）時，讀取政策的指令 SHALL 以非零 exit code 失敗，stderr SHALL 指出該檔的 workspace 相對路徑與解析原因；SHALL NOT 以內建預設或解析順序中其他層的值繼續執行。檔案不存在時 SHALL 沿用內建預設。此 fail-closed 行為為刻意設計。

相對前身「四層解析」的刻意變更：.speclink.yaml 舊鍵層移除後，含政策鍵的 .speclink.yaml 由「鍵生效＋stderr 一行 deprecation 警告」改為「鍵不生效、stderr 無警告」；其餘層的解析結果與所有輸出 SHALL 維持既有位元級輸出。

#### Scenario: 正典值生效

- **WHEN** speclink/config.yaml 設定 tdd: true，執行 speclink instructions tasks --change 某 change --json
- **THEN** payload 反映 tdd 開關為開啟（tasks 指引含 TDD 紀律內容），stderr 無任何警告

#### Scenario: .speclink.yaml 政策鍵一律不生效

- **WHEN** .speclink.yaml 設定 locale: tw 與 tdd: true 而 speclink/config.yaml 設定 locale: ja 且未設定 tdd，執行 speclink instructions proposal --change 某 change --json
- **THEN** payload 的 locale 欄位為 Japanese (日本語)、tdd 有效值為 false（內建預設），stderr 無任何警告，exit code 為 0

#### Scenario: 環境變數覆寫正典值

- **WHEN** 設定環境變數 SPECLINK_TDD=false，而 speclink/config.yaml 設定 tdd: true，執行 speclink instructions tasks --change 某 change --json
- **THEN** payload 反映 tdd 開關為關閉

#### Scenario: 非法布林環境變數落到下一層

- **WHEN** 設定 SPECLINK_AUDIT=yes（非法值），speclink/config.yaml 設定 audit: true，執行任一讀取政策的指令
- **THEN** 有效 audit 值為 true（環境變數被忽略，不輸出錯誤）

#### Scenario: 壞 config.yaml 一律 fail-closed

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink instructions tasks --change 某 change --json
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 與解析原因，stdout 不輸出 instructions payload

#### Scenario: 環境變數不得繞過壞檔

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，且設定 SPECLINK_TDD=true，執行 speclink instructions tasks --change 某 change --json
- **THEN** 指令仍以非零 exit code 失敗（環境變數不使壞檔被忽略）

#### Scenario: 缺檔沿用內建預設

- **WHEN** speclink/config.yaml 不存在，執行 speclink instructions proposal --change 某 change --json
- **THEN** payload 以內建預設政策生成，exit code 為 0

#### Scenario: worktree 欄位寫入與呈現

- **WHEN** 執行 speclink workflow-config set worktree true 後執行 speclink workflow-config show --json
- **THEN** set 以 exit code 0 結束且 speclink/config.yaml 含 worktree: true；show 的 payload 含 "worktree": true

#### Scenario: worktree 非法值報錯

- **WHEN** 執行 speclink workflow-config set worktree yes
- **THEN** exit code 非 0，stderr 說明合法值為 true 或 false，speclink/config.yaml 未被改動

#### Scenario: SPECLINK_WORKTREE 覆寫檔案值

- **WHEN** speclink/config.yaml 設定 worktree: false，設定環境變數 SPECLINK_WORKTREE=true，執行讀取政策的指令
- **THEN** 有效 worktree 值為 true

#### Scenario: 對話用語依三層解析

- **WHEN** 依下表設定 SPECLINK_CONVERSATION 與 speclink/config.yaml 的 conversation，執行 speclink workflow-config conversation
- **THEN** exit code 為 0，stdout 是下表「有效值」欄的那一行，stderr 無任何輸出

##### Example: 對話用語的有效值

| SPECLINK_CONVERSATION | speclink/config.yaml | 有效值 |
| --------------------- | -------------------- | ------ |
| 未設定 | 未寫 conversation | plain |
| 未設定 | conversation: technical | technical |
| 未設定 | conversation: plain | plain |
| technical | conversation: plain | technical |
| plain | conversation: technical | plain |
| Technical | 未寫 conversation | technical |
| casual | conversation: technical | technical |
| 空字串 | conversation: technical | technical |

#### Scenario: 設定檔的對話用語不在合法值內時視為未設定

- **WHEN** speclink/config.yaml 寫 conversation: casual，未設定 SPECLINK_CONVERSATION，執行 speclink workflow-config conversation 與 speclink instructions proposal --change 某 change --json
- **THEN** 兩個指令的 exit code 都是 0；第一個指令的 stdout 是 plain；第二個指令照常輸出 payload，stderr 無任何警告

#### Scenario: 對話用語的值不是字串時 fail-closed

- **WHEN** speclink/config.yaml 寫 conversation: [plain, technical]，執行 speclink workflow-config conversation
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 與解析原因，stdout 無輸出

#### Scenario: .speclink.yaml 的 conversation 不生效

- **WHEN** .speclink.yaml 寫 conversation: technical 而 speclink/config.yaml 未寫 conversation，執行 speclink workflow-config conversation
- **THEN** exit code 為 0，stdout 是 plain，stderr 無任何警告

### Requirement: workflow-config set 政策欄位寫入
<!-- BEFORE: key 只收 locale、spec_locale、tdd、audit、worktree 五個；help 與未知 key 的錯誤訊息列五個鍵；值域檢查涵蓋整份檔案，其他政策鍵的值域外現值會擋住本次寫入 -->

CLI SHALL 提供 speclink workflow-config set <key> <value>（旗標 --dry-run 與 --no-color，無 stdin），寫入政策欄位：key SHALL 限 locale、spec_locale、tdd、audit、worktree、conversation 六者，其他 key SHALL 以非零 exit code 拒絕且無檔案效果；tdd、audit 與 worktree 的 value SHALL 僅接受 true 或 false，其他值 SHALL 以非零 exit code 拒絕。locale 的 value SHALL 僅接受語系代碼 tw、ja、en，spec_locale 的 value SHALL 僅接受 tw、ja、en、auto；conversation 的 value SHALL 僅接受 plain、technical；比對 SHALL 大小寫敏感（TW、Auto、Plain 均非法）；空字串（移除鍵、回到未設定＝預設）SHALL 仍合法；其他值——含顯示名稱字串（如「繁體中文」）——SHALL 以非零 exit code 拒絕，stderr SHALL 指出欄位名、收到的值與合法代碼集合，且無任何檔案效果；帶 --dry-run 時非法值 SHALL 同樣拒絕且 SHALL NOT 印出 diff。值域檢查 SHALL 只及於本次指定的 key 與其 value：speclink/config.yaml 中其他政策鍵的現值即使不在合法值內（例如手改的 locale: 繁體中文 或 conversation: casual），SHALL NOT 使本次寫入被拒，該鍵的值 SHALL 維持不變；不在合法值內的 value SHALL NOT 能經 set 寫入，即使它與檔案的現值相同。

set 的 CLI help 文字 SHALL 與實際接受的鍵集合一致：speclink workflow-config set --help 的子指令說明所列的政策鍵 SHALL 為前述六鍵，且逐字等同未知 key 錯誤訊息所列的鍵集合；<value> 參數說明 SHALL 指出僅接受 true 或 false 的三個鍵（tdd、audit、worktree）。speclink workflow-config --help 子指令一覽中 set 一列的說明 SHALL 與 set --help 的子指令說明同源同字面。help 輸出無 --json 面，--no-color 亦 SHALL NOT 改變其內容。鍵集合由五鍵增為六鍵（新增 conversation）屬刻意變更：help 說明行與未知 key 錯誤訊息所列的鍵在 worktree 之後多一個 conversation；既有五鍵的成功訊息、錯誤訊息、diff 輸出、輸出去向與 exit code SHALL 維持既有位元級輸出。

寫入 SHALL 為文字層 read-modify-write：僅變動目標鍵所在的行或區塊，其餘行——含註解行、空行、未知頂層鍵與 schema 鍵下方的使用者自加內容——SHALL 逐位元保留（模板註解不再喪失）。tdd、audit 或 worktree 設為 false、locale、spec_locale 或 conversation 設為空字串時 SHALL 移除該鍵行（維持未設定＝預設語意），SHALL NOT 一併刪除其上方的註解行。新增原先不存在的政策鍵時 SHALL 依正典序（locale、spec_locale、tdd、audit、worktree、conversation）以連續區塊插於 schema 鍵行之後，區塊與前後內容行之間 SHALL 各恰一空行（相鄰處原已有空行時不重複補）；schema 鍵不存在時 SHALL 插於檔案最頂端。既有政策鍵 SHALL 原位改值、SHALL NOT 移動位置。寫入結果 SHALL 於落檔前重新解析並與目標狀態逐鍵等值比對，不等值 SHALL fail-closed 拒絕寫入且原檔逐位元不變。

帶 --dry-run 時 SHALL 於 stdout 印出變更前後的 unified diff、SHALL NOT 寫入任何檔案、exit code 0；無變更時 diff 為空。fs 模式寫入 speclink/config.yaml；remote 模式 SHALL 先經連線讀取 server 端 config 現行內容與版本，套用同一改寫、寫回時附帶讀得的版本——server 端版本已前進（他人並行改寫）時 SHALL 以非零 exit code 失敗、stderr 提示重新執行，SHALL NOT 覆蓋他人寫入；版本識別 SHALL NOT 出現在指令介面。連線離線或認證失效時 SHALL 以非零 exit code 失敗並輸出語義化訊息，SHALL NOT 暫存或排隊寫入。config 文件無法解析時 SHALL fail-closed 拒絕寫入（重寫壞檔會毀掉使用者內容）。成功 exit code 0、stdout 單行成功訊息。

#### Scenario: 設定 locale 保留其他鍵

- **WHEN** speclink/config.yaml 含 schema、tdd: true 與 context，執行 speclink workflow-config set locale tw
- **THEN** exit code 0；config.yaml 的 locale 為 tw，schema、tdd、context 的值不變

#### Scenario: 缺鍵插於 schema 之下且空行區隔

- **WHEN** config.yaml 依序含 schema、context、rules 而無任何政策鍵，執行 speclink workflow-config set locale tw
- **THEN** exit code 0；locale: tw 行位於 schema 鍵行之後、context 之前，與前後內容行之間各恰一空行；context 與 rules 的所有行逐位元不變

#### Scenario: 註解與空行逐位元保留

- **WHEN** config.yaml 含模板註解與使用者自加的註解行，執行任一合法的 set 寫入
- **THEN** exit code 0；除目標鍵所在行與插入區塊外，檔案所有行（含全部註解與空行）逐位元不變

#### Scenario: 檔尾既有鍵原位改值不搬家

- **WHEN** config.yaml 的 locale 鍵位於檔案最尾（rules 之後），執行 speclink workflow-config set locale ja
- **THEN** exit code 0；locale 行仍在檔尾原位、值改為 ja，其餘行逐位元不變

#### Scenario: schema 缺席時插於檔案最頂端

- **WHEN** config.yaml 無 schema 鍵且無政策鍵，執行 speclink workflow-config set tdd true
- **THEN** exit code 0；tdd: true 位於檔案最頂端，與後續內容之間恰一空行

#### Scenario: 內部改寫驗證失敗拒絕寫入

- **WHEN** 文字層手術產出的結果重新解析後與目標狀態不等值（防呆觸發）
- **THEN** exit code 非 0，stderr 單行錯誤指明內部改寫驗證失敗；speclink/config.yaml 逐位元不變

#### Scenario: 未知 key 拒絕

- **WHEN** 執行 speclink workflow-config set theme dark
- **THEN** exit code 非 0，stderr 指出 key 限 locale、spec_locale、tdd、audit、worktree、conversation；speclink/config.yaml 逐位元不變

#### Scenario: set --help 列出全部政策鍵

- **WHEN** 執行 speclink workflow-config set --help
- **THEN** exit code 0；stdout 的子指令說明所列政策鍵為 locale、spec_locale、tdd、audit、worktree、conversation，與未知 key 錯誤訊息所列的鍵集合逐字相同

#### Scenario: set --help 標明布林鍵的合法值

- **WHEN** 執行 speclink workflow-config set --help
- **THEN** exit code 0；stdout 的 <value> 參數說明指出 tdd、audit 與 worktree 僅接受 true 或 false

#### Scenario: 父層 help 的 set 說明同源

- **WHEN** 執行 speclink workflow-config --help
- **THEN** exit code 0；子指令一覽中 set 一列的說明與 speclink workflow-config set --help 的子指令說明字面相同（同樣列出六個政策鍵）

#### Scenario: 非法布林值拒絕

- **WHEN** 執行 speclink workflow-config set tdd yes
- **THEN** exit code 非 0，stderr 指出 tdd 僅接受 true 或 false；無任何檔案效果

#### Scenario: 非法 locale 值拒絕

- **WHEN** 執行 speclink workflow-config set locale 繁體中文
- **THEN** exit code 非 0，stderr 指出 locale 欄位、收到的值「繁體中文」與合法代碼 tw、ja、en；speclink/config.yaml 逐位元不變

#### Scenario: 非法值帶 dry-run 同樣拒絕

- **WHEN** 執行 speclink workflow-config set spec_locale 繁體中文 --dry-run
- **THEN** exit code 非 0，stdout 無 diff 輸出，stderr 列出 spec_locale 的合法代碼（tw、ja、en、auto）；無任何檔案效果

##### Example: locale 值域判定

| key | value | 結果 |
| --- | ----- | ---- |
| locale | tw | 成功 |
| locale | 空字串 | 成功（移除鍵） |
| locale | 繁體中文 | 拒絕 |
| locale | TW | 拒絕（大小寫敏感） |
| spec_locale | auto | 成功 |
| spec_locale | zh-Hant | 拒絕 |

#### Scenario: 設 false 移除鍵

- **WHEN** speclink/config.yaml 含 audit: true，執行 speclink workflow-config set audit false
- **THEN** exit code 0；config.yaml 不含 audit 鍵（未設定＝預設關閉），該鍵上方的註解行仍在

#### Scenario: dry-run 印 diff 不落檔

- **WHEN** 執行 speclink workflow-config set locale ja --dry-run
- **THEN** exit code 0；stdout 為 unified diff 且僅含 locale 相關行的變更（不含其他行的重排）；speclink/config.yaml 逐位元不變

#### Scenario: remote 版本衝突提示重跑

- **WHEN** 於 remote 模式執行 speclink workflow-config set tdd true，且 server 端 config 在讀取後、寫回前已被他人改寫
- **THEN** exit code 非 0，stderr 說明設定已被他人更新、請重新執行；server 端內容維持他人寫入的版本

#### Scenario: 壞 config 拒絕寫入

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink workflow-config set locale tw
- **THEN** exit code 非 0，stderr 指出該檔無法解析、寫入已拒絕；檔案逐位元不變

#### Scenario: 設定對話用語

- **WHEN** speclink/config.yaml 含 schema 與 locale: tw 而無 conversation，執行 speclink workflow-config set conversation technical
- **THEN** exit code 0，stdout 單行成功訊息；config.yaml 含 conversation: technical，以獨立區塊插在 schema 之下（同批缺多個鍵時排在區塊的最後），其餘行逐位元不變

#### Scenario: 明寫 plain 時保留鍵行

- **WHEN** speclink/config.yaml 含 conversation: technical，執行 speclink workflow-config set conversation plain
- **THEN** exit code 0；config.yaml 的 conversation 行原位改為 conversation: plain（不移除鍵行），其餘行逐位元不變

#### Scenario: 空字串移除對話用語的鍵

- **WHEN** speclink/config.yaml 含 conversation: technical，執行 speclink workflow-config set conversation ''
- **THEN** exit code 0；config.yaml 不含 conversation 鍵，該鍵上方的註解行仍在

#### Scenario: 非法的對話用語值拒絕

- **WHEN** 執行 speclink workflow-config set conversation 白話，以及帶 --dry-run 再執行一次
- **THEN** 兩次的 exit code 都非 0，stdout 無 diff 輸出，stderr 指出 conversation 欄位、收到的值「白話」與合法值 plain、technical；speclink/config.yaml 逐位元不變

##### Example: conversation 值域判定

| key | value | 結果 |
| --- | ----- | ---- |
| conversation | plain | 成功 |
| conversation | technical | 成功 |
| conversation | 空字串 | 成功（移除鍵） |
| conversation | Plain | 拒絕（大小寫敏感） |
| conversation | 白話 | 拒絕 |
| conversation | true | 拒絕 |

#### Scenario: 其他政策鍵的值域外現值不擋寫入

- **WHEN** speclink/config.yaml 含 schema、locale: 繁體中文 與 conversation: casual，執行 speclink workflow-config set tdd true
- **THEN** exit code 0；config.yaml 含 tdd: true，locale 的值仍為「繁體中文」，conversation 的值仍為 casual

#### Scenario: 值域外的現值不能經 set 再寫入

- **WHEN** speclink/config.yaml 含 conversation: casual，執行 speclink workflow-config set conversation casual
- **THEN** exit code 非 0，stderr 指出 conversation 欄位、收到的值 casual 與合法值 plain、technical；speclink/config.yaml 逐位元不變

#### Scenario: remote 模式寫入對話用語

- **WHEN** 於 remote 模式執行 speclink workflow-config set conversation technical，分別在連線正常、server 端 config 在讀取後已被他人改寫、連線離線、認證失效四種情況下
- **THEN** 連線正常時 exit code 0 且 server 端 config 含 conversation: technical；被他人改寫時 exit code 非 0、stderr 提示重新執行、server 端內容維持他人寫入的版本；離線或認證失效時 exit code 非 0、stderr 輸出語義化訊息，不暫存也不排隊寫入

### Requirement: workflow-config show 動詞
<!-- BEFORE: show 顯示政策五欄；人眼輸出與 --json 都沒有 conversation -->

CLI SHALL 提供 speclink workflow-config show（旗標 --json 與 --no-color，無 stdin），顯示 speclink/config.yaml 的正典內容：schema（專案預設 schema 名稱——未設定時標示為未設定與其預設 spec-driven）、政策六欄（locale、spec_locale、tdd、audit、worktree、conversation——未設定的欄位標示為未設定與其預設語意）、context（有無與行數）、rules（各 artifact 節的條數）與 review（預設清單模式與三個嚴重度清單的條數）。show SHALL 顯示正典值，SHALL NOT 應用環境變數的覆寫（有效值的三層解析屬 instructions payload 職責；對話用語的有效值屬 workflow-config conversation 動詞職責）。帶 --json 時 SHALL 輸出 camelCase payload：schema（字串，未設定為 null）、locale、specLocale（未設定為 null）、tdd、audit、worktree（布林）、conversation（字串，未設定為 null）、context（字串或 null）、rules（artifact id 對規則字串陣列的物件）、review（物件：baseline 為字串 "extend" 或 "replace"，critical、warning、suggestion 為規則字串陣列；檔案未寫 review 區塊時為 baseline "extend" 與三個空陣列）、subagentModel（物件：review、verify 為 AI 工具名稱對模型名稱字串的物件，choices 為 AI 工具名稱對模型名稱字串陣列的物件；檔案未寫 subagent_model 區塊時為三個空物件）與 builtinSubagentModels（引擎內建的子代理模型清單：AI 工具名稱對模型名稱字串陣列的物件，恰為 {"claude":["sonnet","opus","haiku","fable"]}，不隨 config 內容改變）。人眼輸出 SHALL 於標題空行之後、locale 行之前，以與其他行相同的標籤欄寬印出 schema 行：值為 config 的 schema 名稱，未設定時為 unset (spec-driven)。人眼輸出 SHALL 於 worktree 行之後、context 行之前，以與其他行相同的標籤欄寬印出 conversation 行：值為 config 的 conversation 值，未設定時為 unset (plain)。conversation 的值不在 plain、technical 之內時，人眼輸出與 --json SHALL 原樣顯示檔案裡的字串。人眼輸出 SHALL 於 rules 行之後、以與其他行相同的標籤欄寬印出 review 行：baseline 為 extend（含未設定）且三個清單皆空時值為 none，否則值為「<baseline>, critical <n>, warning <n>, suggestion <n>」。fs 模式讀取 speclink/config.yaml；remote 模式 SHALL 經既有連線讀取 server 端 config 文件，人眼與 --json 輸出形狀與 fs 模式一致。config 文件無法解析時 SHALL 沿用既有 fail-closed 行為：非零 exit code、stderr 指出檔案與解析原因。本機模式與 SDK 的 dispatch SHALL 經引擎的命令執行層執行本動詞，SHALL NOT 自行讀取檔案或儲存；remote 模式的 CLI 經連線取得 server 的文件後，SHALL 以同一個引擎解析與同一份輸出呈現。成功 exit code 0、輸出至 stdout；--no-color 下無 ANSI 色彩。人眼輸出 SHALL NOT 顯示 subagent_model。本次修訂為刻意變更：人眼輸出多一行 conversation、--json 於 worktree 之後多一個 conversation 欄位；其餘各行與既有 --json 欄位 SHALL 維持既有位元級輸出。

#### Scenario: fs 模式顯示正典值

- **WHEN** speclink/config.yaml 含 locale: tw、tdd: true 與 context，執行 speclink workflow-config show
- **THEN** stdout 顯示 locale 為 tw、tdd 開啟、audit 未設定（預設關閉）、worktree 未設定（預設關閉）、context 存在；exit code 0

#### Scenario: --json payload 形狀

- **WHEN** 執行 speclink workflow-config show --json
- **THEN** stdout 為 JSON，欄位 schema、locale、specLocale、tdd、audit、worktree、conversation、context、rules、review、subagentModel、builtinSubagentModels 一律 camelCase；未設定的 schema 為 null、未設定的 specLocale 為 null、未設定的 tdd 為 false、未設定的 worktree 為 false、未設定的 conversation 為 null、未寫 review 區塊時 review 為 baseline "extend" 與 critical、warning、suggestion 三個空陣列、未寫 subagent_model 區塊時 subagentModel 為 {"review":{},"verify":{},"choices":{}}、builtinSubagentModels 為 {"claude":["sonnet","opus","haiku","fable"]}

#### Scenario: show 不應用環境變數覆寫

- **WHEN** 設定 SPECLINK_TDD=false 且 speclink/config.yaml 含 tdd: true，執行 speclink workflow-config show --json
- **THEN** payload 的 tdd 為 true（正典值，非解析後有效值）

#### Scenario: remote 模式輸出形狀一致

- **WHEN** 於 remote 綁定的 workspace 執行 speclink workflow-config show --json
- **THEN** stdout 的 JSON 欄位名與 fs 模式完全一致，值來自 server 端 config 文件

#### Scenario: 壞 config fail-closed

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink workflow-config show
- **THEN** exit code 非 0，stderr 指出該檔與解析原因，stdout 無 payload

#### Scenario: 人眼輸出的 review 行

- **WHEN** 執行 speclink workflow-config show --no-color
- **THEN** stdout 於 rules 行之後恰有一行 review，標籤欄寬與 rules 行相同，值依 review 區塊內容而定；其餘各行與本次修訂前逐位元一致

##### Example: review 行的值

| config.yaml 的 review 區塊 | review 行的值 |
| -------------------------- | ------------- |
| 未寫 review | none |
| critical 兩條、warning 一條、suggestion 一條，未寫 baseline | extend, critical 2, warning 1, suggestion 1 |
| baseline: replace、三個清單皆空 | replace, critical 0, warning 0, suggestion 0 |

#### Scenario: --json 帶出 review 內容

- **WHEN** speclink/config.yaml 含 review 區塊 baseline: replace 與 critical 一條「所有 SQL 一律用參數化查詢」，執行 speclink workflow-config show --json
- **THEN** payload 的 review 為 {"baseline":"replace","critical":["所有 SQL 一律用參數化查詢"],"warning":[],"suggestion":[]}；exit code 0

#### Scenario: --json 帶出子代理模型設定

- **WHEN** speclink/config.yaml 含 subagent_model 區塊，review 為 claude: opus 與 codex: gpt-6.1-sol、verify 為 claude: sonnet、choices 為 codex 兩條 gpt-6.1-sol 與 gpt-6-astra，執行 speclink workflow-config show --json
- **THEN** exit code 0；payload 的 subagentModel 為 {"review":{"claude":"opus","codex":"gpt-6.1-sol"},"verify":{"claude":"sonnet"},"choices":{"codex":["gpt-6.1-sol","gpt-6-astra"]}}，builtinSubagentModels 為 {"claude":["sonnet","opus","haiku","fable"]}

#### Scenario: 人眼輸出不顯示子代理模型設定

- **WHEN** speclink/config.yaml 含上一個 Scenario 的 subagent_model 區塊，執行 speclink workflow-config show --no-color
- **THEN** exit code 0；stdout 與同一份 config 刪掉 subagent_model 區塊後的輸出逐位元一致

#### Scenario: 顯示專案預設 schema

- **WHEN** 執行 speclink workflow-config show --no-color 與 speclink workflow-config show --json
- **THEN** 人眼輸出於 locale 行之前恰有一行 schema，標籤欄寬與 locale 行相同；--json 的 schema 欄位值依 config 的 schema 鍵而定；exit code 0

##### Example: schema 的值

| config.yaml 的 schema 鍵 | 人眼 schema 行的值 | --json 的 schema |
| ------------------------ | ------------------ | ---------------- |
| 未寫 schema | unset (spec-driven) | null |
| schema: spec-driven | spec-driven | "spec-driven" |
| schema: my-flow | my-flow | "my-flow" |

#### Scenario: show 經命令執行層

- **WHEN** 分別執行 speclink workflow-config show --json 與 engine.dispatch(['workflow-config', 'show'])
- **THEN** dispatch 解析出的物件與 CLI 的 stdout 經 JSON 解析後的值相等

#### Scenario: 顯示對話用語的正典值

- **WHEN** 執行 speclink workflow-config show --no-color 與 speclink workflow-config show --json
- **THEN** exit code 0；人眼輸出於 worktree 行之後、context 行之前恰有一行 conversation，標籤欄寬與 worktree 行相同；--json 的 conversation 欄位值依 config 的 conversation 鍵而定

##### Example: conversation 的值

| config.yaml 的 conversation 鍵 | 人眼 conversation 行的值 | --json 的 conversation |
| ------------------------------ | ------------------------ | ---------------------- |
| 未寫 conversation | unset (plain) | null |
| conversation: plain | plain | "plain" |
| conversation: technical | technical | "technical" |
| conversation: casual | casual | "casual" |

#### Scenario: show 不套用 SPECLINK_CONVERSATION

- **WHEN** 設定 SPECLINK_CONVERSATION=technical 且 speclink/config.yaml 未寫 conversation，執行 speclink workflow-config show --json
- **THEN** payload 的 conversation 為 null（正典值，非解析後的有效值）

### Requirement: workflow-config set 的說明寫出空值的作用
<!-- BEFORE: 說明只提 locale 與 spec_locale 的空值，字面是 an empty value unsets locale or spec_locale -->

`speclink workflow-config set --help` 的輸出 SHALL 在 `<VALUE>` 的說明裡寫出：空字串會把 `locale`、`spec_locale` 或 `conversation` 設回未設定；`conversation` 只收 `plain` 或 `technical`。這句說明 SHALL 是英文，含 `an empty value unsets locale, spec_locale or conversation` 與 `conversation takes plain or technical` 這兩段文字；說明文字不隨 `locale` 是 `tw`、`ja`、`en` 或未設定而改變。`--help` SHALL 照舊印到 stdout、exit code 0、不讀 stdin；`--no-color` 下的文字相同。

本需求只改說明文字。`workflow-config set` 的行為 SHALL 維持「workflow-config set 政策欄位寫入」的規定：`locale`、`spec_locale` 或 `conversation` 的值是空字串時移除那個鍵；`tdd`、`audit`、`worktree` 不接受空字串。

#### Scenario: 說明寫出空值的作用

- **WHEN** 執行 `speclink workflow-config set --help`
- **THEN** exit code 是 0；stdout 的 `<VALUE>` 說明含 `an empty value unsets locale, spec_locale or conversation` 與 `conversation takes plain or technical`，並照舊含 `tdd/audit/worktree take true or false`

#### Scenario: 空值照舊移除語言的鍵

- **WHEN** 專案的 `locale` 是 `tw`，執行 `speclink workflow-config set locale ''`，之後執行 `speclink workflow-config show --json`
- **THEN** 兩次的 exit code 都是 0；show 的 `locale` 是 `null`

#### Scenario: 布林欄位不接受空值

- **WHEN** 執行 `speclink workflow-config set tdd ''`
- **THEN** exit code 不是 0，錯誤碼是 `invalid_argv`，設定檔沒有被改動

#### Scenario: 空值移除對話用語的鍵

- **WHEN** 專案的 `conversation` 是 `technical`，執行 `speclink workflow-config set conversation ''`，之後執行 `speclink workflow-config show --json`
- **THEN** 兩次的 exit code 都是 0；show 的 `conversation` 是 `null`

### Requirement: init 範本的政策寫入位置
<!-- BEFORE: 範本的註解示例與覆寫提示行只有五個政策欄位，沒有 conversation 與 SPECLINK_CONVERSATION -->

speclink init SHALL 將政策欄位的示例寫入 speclink/config.yaml 範本（locale、spec_locale、tdd、audit、worktree、conversation 的註解示例區），該範本 SHALL 於覆寫提示行列出六個對應的環境變數名（SPECLINK_LOCALE、SPECLINK_SPEC_LOCALE、SPECLINK_TDD、SPECLINK_AUDIT、SPECLINK_WORKTREE、SPECLINK_CONVERSATION），且 .speclink.yaml 範本 SHALL NOT 含任何政策鍵（僅 tools 與 spec_dir 相關內容）。conversation 的註解示例 SHALL 寫出兩個合法值 plain 與 technical，並標明沒寫時是 plain。本次修訂的刻意變更：註解示例區多 conversation 的示例、覆寫提示行多一個 SPECLINK_CONVERSATION；範本的其餘內容 SHALL 維持既有位元級輸出。speclink update 遇到含舊政策鍵的 .speclink.yaml SHALL NOT 輸出 deprecation 警告。

#### Scenario: 新專案初始化的範本內容

- **WHEN** 於空目錄執行 speclink init
- **THEN** 生成的 speclink/config.yaml 含 locale、spec_locale、tdd、audit、worktree、conversation 的註解示例，且覆寫提示行同時列出 SPECLINK_LOCALE、SPECLINK_SPEC_LOCALE、SPECLINK_TDD、SPECLINK_AUDIT、SPECLINK_WORKTREE、SPECLINK_CONVERSATION；生成的 .speclink.yaml 不含此六鍵；exit code 為 0

#### Scenario: 既有專案不受範本變更影響

- **WHEN** 於已初始化且 .speclink.yaml 含舊政策鍵的專案執行 speclink update
- **THEN** 兩個設定檔內容不被改寫（update 不觸碰設定檔），stderr 無任何 deprecation 警告

#### Scenario: 新範本的對話用語預設是白話

- **WHEN** 於空目錄執行 speclink init 之後，不改設定檔就執行 speclink workflow-config conversation
- **THEN** exit code 為 0，stdout 是 plain（範本的 conversation 示例是註解，不是生效的鍵）
