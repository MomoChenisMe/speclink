# workflow-config Specification

## Purpose

工作流政策設定的語意：locale、spec_locale、tdd、audit、worktree 五個欄位以 speclink/config.yaml 為正典，有效值依環境變數 ＞ .speclink.yaml 舊鍵 ＞ 正典檔 ＞ 內建預設四層解析，並由 workflow-config show／set 讀寫政策欄位與 context、rules。本 capability 保證政策值有唯一可預期的解析結果、舊鍵命中時出 deprecation 警告，正典檔無法解析時 fail closed 而非退回預設。

## Requirements

### Requirement: init 範本的政策寫入位置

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


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: workflow-config show 動詞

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


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: workflow-config set 政策欄位寫入

CLI SHALL 提供 speclink workflow-config set <key> <value>（旗標 --dry-run 與 --no-color，無 stdin），寫入政策欄位：key SHALL 限 locale、spec_locale、tdd、audit、worktree、conversation 六者，其他 key SHALL 以非零 exit code 拒絕且無檔案效果；tdd、audit 與 worktree 的 value SHALL 僅接受 true 或 false，其他值 SHALL 以非零 exit code 拒絕。locale 的 value SHALL 僅接受語系代碼 tw、ja、en，spec_locale 的 value SHALL 僅接受 tw、ja、en、auto；conversation 的 value SHALL 僅接受 plain、technical；比對 SHALL 大小寫敏感（TW、Auto、Plain 均非法）；空字串（移除鍵、回到未設定＝預設）SHALL 仍合法；其他值——含顯示名稱字串（如「繁體中文」）——SHALL 以非零 exit code 拒絕，stderr SHALL 指出欄位名、收到的值與合法代碼集合，且無任何檔案效果；帶 --dry-run 時非法值 SHALL 同樣拒絕且 SHALL NOT 印出 diff。值域檢查 SHALL 只及於本次指定的 key 與其 value：speclink/config.yaml 中其他政策鍵的現值即使不在合法值內（例如手改的 locale: 繁體中文 或 conversation: casual），SHALL NOT 使本次寫入被拒，該鍵的值 SHALL 維持不變；不在合法值內的 value SHALL NOT 能經 set 寫入，即使它與檔案的現值相同。

set 的 CLI help 文字 SHALL 與實際接受的鍵集合一致：speclink workflow-config set --help 的子指令說明所列的政策鍵 SHALL 為前述六鍵，且逐字等同未知 key 錯誤訊息所列的鍵集合；<value> 參數說明 SHALL 指出僅接受 true 或 false 的三個鍵（tdd、audit、worktree）。speclink workflow-config --help 子指令一覽中 set 一列的說明 SHALL 與 set --help 的子指令說明同源同字面。help 輸出無 --json 面，--no-color 亦 SHALL NOT 改變其內容。鍵集合由五鍵增為六鍵（新增 conversation）屬刻意變更：help 說明行與未知 key 錯誤訊息所列的鍵在 worktree 之後多一個 conversation；既有五鍵的成功訊息、錯誤訊息、diff 輸出、輸出去向與 exit code SHALL 維持既有位元級輸出。

寫入 SHALL 為文字層 read-modify-write：僅變動目標鍵所在的行或區塊，其餘行——含註解行、空行、未知頂層鍵與 schema 鍵下方的使用者自加內容——SHALL 逐位元保留（模板註解不再喪失）；唯一的例外是移除鍵時多出來的一行空行，依需求「移除鍵或區塊時收掉多出來的空行」移除。tdd、audit 或 worktree 設為 false、locale、spec_locale 或 conversation 設為空字串時 SHALL 移除該鍵行（維持未設定＝預設語意），SHALL NOT 一併刪除其上方的註解行。新增原先不存在的政策鍵時 SHALL 依正典序（locale、spec_locale、tdd、audit、worktree、conversation）以連續區塊插於 schema 鍵行之後，區塊與前後內容行之間 SHALL 各恰一空行（相鄰處原已有空行時不重複補）；schema 鍵不存在時 SHALL 插於檔案最頂端。既有政策鍵 SHALL 原位改值、SHALL NOT 移動位置。寫入結果 SHALL 於落檔前重新解析並與目標狀態逐鍵等值比對，不等值 SHALL fail-closed 拒絕寫入且原檔逐位元不變。

帶 --dry-run 時 SHALL 於 stdout 印出變更前後的 unified diff、SHALL NOT 寫入任何檔案、exit code 0；無變更時 diff 為空。fs 模式寫入 speclink/config.yaml；remote 模式 SHALL 先經連線讀取 server 端 config 現行內容與版本，套用同一改寫、寫回時附帶讀得的版本——server 端版本已前進（他人並行改寫）時 SHALL 以非零 exit code 失敗、stderr 提示重新執行，SHALL NOT 覆蓋他人寫入；版本識別 SHALL NOT 出現在指令介面。連線離線或認證失效時 SHALL 以非零 exit code 失敗並輸出語義化訊息，SHALL NOT 暫存或排隊寫入。config 文件無法解析時 SHALL fail-closed 拒絕寫入（重寫壞檔會毀掉使用者內容）。成功 exit code 0、stdout 單行成功訊息。

#### Scenario: 設定 locale 保留其他鍵

- **WHEN** speclink/config.yaml 含 schema、tdd: true 與 context，執行 speclink workflow-config set locale tw
- **THEN** exit code 0；config.yaml 的 locale 為 tw，schema、tdd、context 的值不變

#### Scenario: 缺鍵插於 schema 之下且空行區隔

- **WHEN** config.yaml 依序含 schema、context、rules 而無任何政策鍵，執行 speclink workflow-config set locale tw
- **THEN** exit code 0；locale: tw 行位於 schema 鍵行之後、context 之前，與前後內容行之間各恰一空行；context 與 rules 的所有行逐位元不變

#### Scenario: 註解與空行逐位元保留

- **WHEN** config.yaml 含模板註解與使用者自加的註解行，執行任一合法的 set 寫入
- **THEN** exit code 0；除目標鍵所在行、插入區塊與依需求「移除鍵或區塊時收掉多出來的空行」收掉的空行外，檔案所有行（含全部註解與空行）逐位元不變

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


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: workflow-config context 與 rules 寫入

CLI SHALL 提供 speclink workflow-config context --stdin 與 speclink workflow-config rules <artifact> --stdin（各支援 --dry-run 與 --no-color）：context SHALL 以 stdin 全文設定 config.yaml 的 context 鍵，內容僅空白時 SHALL 移除該鍵；rules SHALL 整節代換指定 artifact 的規則清單——stdin 一行一條、空行忽略，stdin 為空時 SHALL 移除該 artifact 節；artifact SHALL 限目前 schema 的 artifact id（如 proposal、specs、design、tasks），未知 id SHALL 以非零 exit code 拒絕且無檔案效果。兩個子指令未帶 --stdin 時 SHALL 以非零 exit code 說明用法。寫入的保留語意、--dry-run 行為、remote 模式的讀-改-寫與版本衝突處理、離線與認證失效、壞檔 fail-closed，SHALL 與 workflow-config set 政策欄位寫入一致。成功 exit code 0、stdout 單行成功訊息。

#### Scenario: context 設定多行內容

- **WHEN** 執行 speclink workflow-config context --stdin 並經 stdin 提供多行專案說明
- **THEN** exit code 0；config.yaml 的 context 為該多行內容（YAML block scalar），政策四欄與 rules 不變

#### Scenario: 空白 stdin 移除 context

- **WHEN** config.yaml 含 context，執行 speclink workflow-config context --stdin 且 stdin 僅含空白
- **THEN** exit code 0；config.yaml 不含 context 鍵

#### Scenario: rules 整節代換

- **WHEN** 執行 speclink workflow-config rules design --stdin 並經 stdin 提供三行規則
- **THEN** exit code 0；config.yaml 的 rules.design 恰為該三條（原節整份代換），其他 artifact 節不變

#### Scenario: 未知 artifact 拒絕

- **WHEN** 執行 speclink workflow-config rules blueprint --stdin
- **THEN** exit code 非 0，stderr 指出 artifact id 不在目前 schema；無任何檔案效果

#### Scenario: rules dry-run 印 diff

- **WHEN** 執行 speclink workflow-config rules tasks --stdin --dry-run 並提供新規則
- **THEN** exit code 0；stdout 為 unified diff 顯示 rules.tasks 節的變更；speclink/config.yaml 逐位元不變

#### Scenario: remote context 寫入經版本檢查

- **WHEN** 於 remote 模式執行 speclink workflow-config context --stdin 且無並行改寫
- **THEN** exit code 0；server 端 config 的 context 更新為 stdin 內容；後續 workflow-config show 讀回同一內容


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: worktree 欄位寫入的技能同步與關閉擋下

speclink workflow-config set worktree <value> SHALL 於 config 寫入成功後同步技能足跡（生成與清理範圍等同 speclink update）。由 true 改 false 時，若 local workspace 存在活躍 linked worktree（分支慣例 speclink/<change名> 映射到未封存 change），SHALL 拒絕寫入：exit code 非 0，stderr 逐列每個活躍 worktree 的 change 名、分支與路徑並提示先收尾（worktree-merge），speclink/config.yaml SHALL 維持位元組不變、技能足跡不動。git 不可用時視為無活躍 worktree（fail-open，沿用 discovery 慣例）。config 寫入成功但技能同步失敗時，寫入仍成立（config 為正典），SHALL 於 stderr 回報同步錯誤並提示重跑 speclink update 重建足跡。workflow-config show 的人眼與 --json 輸出形狀不變（worktree 欄位既已存在，此處為維持既有輸出的相容性聲明）。

#### Scenario: set true 寫入並注入技能

- **WHEN** 於無活躍 worktree 的專案執行 speclink workflow-config set worktree true
- **THEN** exit code 0，speclink/config.yaml 的 worktree 鍵為 true，各工具 skills 目錄出現兩顆 worktree 技能，stdout 確認寫入與同步結果

#### Scenario: set false 無活躍 worktree 時寫入並清理

- **WHEN** worktree: true 且無活躍 linked worktree 的專案執行 speclink workflow-config set worktree false
- **THEN** exit code 0，config 鍵改為 false，兩顆 worktree 技能目錄被移除

#### Scenario: set false 遇活躍 worktree 拒絕

- **WHEN** 存在分支 speclink/add-auth 的 linked worktree 且 add-auth 為未封存 change 時執行 speclink workflow-config set worktree false
- **THEN** exit code 非 0，stderr 列出 add-auth 的 change 名、分支 speclink/add-auth 與 worktree 路徑並提示先收尾，speclink/config.yaml 位元組不變，技能足跡不動

#### Scenario: 技能同步失敗時 config 寫入仍成立

- **WHEN** set worktree true 的 config 寫入成功、技能足跡生成因檔案系統故障失敗
- **THEN** speclink/config.yaml 的 worktree 鍵已為 true，exit code 非 0 且 stderr 報同步錯誤並提示重跑 speclink update


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 工作流政策的正典歸屬與三層解析順序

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


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: instructions apply payload 的有效政策欄位

speclink instructions apply --change <名> --json 的 payload SHALL 含 tdd 與 audit 兩個布林欄位（camelCase 欄位名 tdd、audit），值 SHALL 為三層解析後的有效政策值（與既有 locale 欄位同一解析入口）。人眼輸出 SHALL 維持既有位元級輸出（不新增顯示行）。fs 模式與 remote 模式的 --json payload 形狀 SHALL 一致；remote 模式的值由 server 端以同一解析入口計算。

remote 模式下 server 回應缺 tdd 或 audit 欄位（版本偏斜：舊 server）時，指令 SHALL 以非零 exit code 失敗且 stderr 說明回應無法解析，SHALL NOT 以預設值補欄位繼續執行——缺欄位默認關閉會靜默停用 TDD 紀律，fail closed 為刻意設計（沿寫碼進度欄位的既有先例）。

#### Scenario: fs 模式 payload 帶有效值

- **WHEN** speclink/config.yaml 設定 tdd: true 且未設定 audit，執行 speclink instructions apply --change 某 change --json
- **THEN** payload 含 "tdd": true 與 "audit": false，exit code 為 0

#### Scenario: 環境變數覆寫反映於 payload

- **WHEN** speclink/config.yaml 設定 tdd: true，設定環境變數 SPECLINK_TDD=false，執行 speclink instructions apply --change 某 change --json
- **THEN** payload 含 "tdd": false

##### Example: tdd 有效值進 payload

| SPECLINK_TDD | speclink/config.yaml | payload 的 tdd |
| ------------ | -------------------- | -------------- |
| 未設定       | tdd: true            | true           |
| 未設定       | 未設定               | false          |
| false        | tdd: true            | false          |
| true         | 未設定               | true           |

#### Scenario: remote 模式形狀一致

- **WHEN** 於 remote 綁定的 workspace 執行 speclink instructions apply --change 某 change --json
- **THEN** payload 含 tdd 與 audit 布林欄位，欄位名與 fs 模式完全一致，值來自 server 端 config 文件的同一三層解析

#### Scenario: 舊 server 缺欄位 fail closed

- **WHEN** remote 模式下 server 回應的 apply instructions payload 不含 tdd 欄位，執行 speclink instructions apply --change 某 change --json
- **THEN** exit code 非 0，stderr 說明回應無法解析，stdout 不輸出 payload


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: config 的 review 區塊與嚴格解析

speclink/config.yaml SHALL 支援頂層鍵 review，供審查關卡的專案規則使用。子鍵限四個：baseline（值為 extend 或 replace，大小寫敏感；省略等同 extend）與 critical、warning、suggestion（各為規則字串清單；省略為空清單）。review 鍵缺席等同 baseline extend 與三個空清單。review 不屬政策欄位：SHALL NOT 有環境變數覆寫，SHALL NOT 讀取 .speclink.yaml 的同名鍵。

review 區塊出現未知子鍵、baseline 值不是 extend 或 replace、或任一清單不是字串陣列時，引擎 SHALL 將整份 config 視為無法解析並沿用既有 fail-closed：讀取 config 的指令（含 workflow-config show、instructions）以非零 exit code 結束，stderr 指出 speclink/config.yaml 與解析原因，原因 SHALL 點名出錯的鍵或值；SHALL NOT 退回預設值。remote 寫入時 server SHALL 以同一引擎解析拒收，回應 invalid_config，store 中文件與 revision 皆不變。

#### Scenario: 未寫 review 時為預設

- **WHEN** speclink/config.yaml 沒有 review 鍵，執行 speclink workflow-config show --json
- **THEN** exit code 0，payload 的 review 為 baseline "extend" 與三個空陣列

#### Scenario: 子鍵打錯即 fail-closed

- **WHEN** speclink/config.yaml 的 review 區塊含子鍵 critcal（critical 拼錯），執行 speclink workflow-config show
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 且原因含 critcal；stdout 無輸出

##### Example: 嚴格解析的拒收面

| review 區塊內容 | 結果 |
| --------------- | ---- |
| critcal: [x] | 拒收，原因點名 critcal |
| baseline: Replace | 拒收，原因點名 baseline 的值 |
| critical: {a: b} | 拒收，原因指出 critical 不是字串陣列 |
| baseline: replace、critical: [x] | 正常讀取 |

#### Scenario: 其他指令同樣 fail-closed

- **WHEN** speclink/config.yaml 的 review 區塊 baseline 值為 keep，執行 speclink instructions proposal --change <name> --json
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 與 baseline 的值；不輸出以預設值組成的 payload

#### Scenario: remote 寫入以同一解析拒收

- **WHEN** client 以正確的 expected revision 向 server 提交 review 區塊含子鍵 critcal 的 config 內容
- **THEN** server 回應 invalid_config 並指出解析原因，store 中文件內容與 revision 皆未改變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: workflow-config review 寫入

CLI SHALL 提供兩個寫入子指令，皆支援 --dry-run 與 --no-color：

- speclink workflow-config review <critical|warning|suggestion> --stdin：以 stdin 整段代換該清單——一行一條、頭尾空白去除、空行忽略；stdin 為空或只有空白時 SHALL 移除該清單鍵。未帶 --stdin 時 SHALL 以非零 exit code 於 stderr 說明用法，且無檔案效果。
- speclink workflow-config review baseline <extend|replace>：寫 replace 時 SHALL 寫入 baseline: replace；寫 extend 時 SHALL 移除 baseline 鍵（省略即預設）。

寫入後 baseline 鍵缺席且三個清單皆空時，SHALL 移除整個 review 鍵。第一個參數不是 critical、warning、suggestion、baseline 之一，或 baseline 的值不是 extend、replace 時，SHALL 以非零 exit code 拒絕且無檔案效果。寫入 SHALL 僅代換 review 區塊——config.yaml 的其他鍵、註解與空行逐位元保留（移除整個 review 鍵時多出來的一行空行例外，依需求「移除鍵或區塊時收掉多出來的空行」移除），review 區塊內的註解不保留；以 YAML 保留字元（反引號、at 符號等）開頭的條目 SHALL 自動加引號，讀回時條目值逐字元一致。--dry-run 行為、remote 模式的讀-改-寫與版本衝突處理、離線與認證失效、壞檔 fail-closed SHALL 與 workflow-config set 政策欄位寫入一致。成功 exit code 0、stdout 單行成功訊息；--no-color 下無 ANSI 色彩。

#### Scenario: 清單整段代換

- **WHEN** config.yaml 的 review.critical 原含一條，執行 speclink workflow-config review critical --stdin 並經 stdin 提供兩行規則與一個空行
- **THEN** exit code 0；review.critical 恰為該兩條（原條目被代換），review 的其他子鍵與 config.yaml 其他鍵逐位元不變；stdout 單行成功訊息

##### Example: 寫入效果與成功訊息

| 操作前 review 區塊 | 指令 | 寫入後 review 區塊 | stdout |
| ------------------ | ---- | ------------------ | ------ |
| 無 review 鍵 | review warning --stdin（一行） | warning 一條 | ✓ review.warning = 1 entries |
| warning 一條 | review warning --stdin（空） | review 鍵被移除 | ✓ review.warning removed |
| critical 一條 | review baseline replace | baseline: replace、critical 一條 | ✓ review.baseline = replace |
| baseline: replace、critical 一條 | review baseline extend | critical 一條（無 baseline 鍵） | ✓ review.baseline = extend (default) |
| baseline: replace、三清單皆空 | review baseline extend | review 鍵被移除 | ✓ review.baseline = extend (default) |

#### Scenario: 未帶 --stdin 說明用法

- **WHEN** 執行 speclink workflow-config review critical（無 --stdin）
- **THEN** exit code 非 0，stderr 說明需以 --stdin 提供內容；speclink/config.yaml 逐位元不變

#### Scenario: 不認得的清單名或 baseline 值

- **WHEN** 分別執行 speclink workflow-config review blocker --stdin 與 speclink workflow-config review baseline keep
- **THEN** 兩者 exit code 皆非 0，stderr 列出合法值；speclink/config.yaml 逐位元不變

#### Scenario: dry-run 印 diff

- **WHEN** 執行 speclink workflow-config review suggestion --stdin --dry-run 並提供一行規則
- **THEN** exit code 0；stdout 為 unified diff，只顯示 review 區塊的變更；speclink/config.yaml 逐位元不變

#### Scenario: 保留字元開頭的條目自動加引號

- **WHEN** 執行 speclink workflow-config review warning --stdin 並提供一行以 @ 開頭的規則
- **THEN** exit code 0；寫出的 config.yaml 可被解析，speclink workflow-config show --json 的 review.warning 含與輸入逐字元一致的該條目

#### Scenario: 壞檔拒寫

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink workflow-config review critical --stdin
- **THEN** exit code 非 0，stderr 指出該檔與解析原因並說明拒寫；檔案逐位元不變

#### Scenario: remote 寫入經版本檢查

- **WHEN** 於 remote 模式執行 speclink workflow-config review critical --stdin 且無並行改寫
- **THEN** exit code 0；server 端 config 的 review.critical 更新為 stdin 內容；後續 speclink workflow-config show --json 讀回同一內容

#### Scenario: remote 版本衝突

- **WHEN** 於 remote 模式執行 speclink workflow-config review baseline replace，而讀取後到寫入前另一個 client 已改寫 config
- **THEN** exit code 非 0，stderr 說明版本衝突並提示重跑指令；server 端 config 維持另一個 client 寫入的內容


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 審查規則寫入後的技能檔過期提示

speclink workflow-config review <critical|warning|suggestion> --stdin 與 speclink workflow-config review baseline <extend|replace> 實際寫入成功後，CLI SHALL 以技能檔過期探測（workspace-tools「技能檔過期探測」）檢查本機工作區的技能檔：探測整體不是較新、也不是無法判定，且逐工具結果中至少一個工具判為過期時，CLI SHALL 於 stderr 輸出恰一行以 `speclink: warning: ` 開頭、不帶 ANSI 色彩的提示——內容 SHALL 列出每個過期工具的名稱與其技能版號、引擎現版號，說明舊版審查技能可能不套用審查規則，並指示執行 speclink update。stdout SHALL 維持既有的單行成功訊息，exit code SHALL 為 0。

以下情況 SHALL NOT 輸出該提示：所有工具的技能檔為現版或整組缺失；探測整體為較新（工作區檔案領先引擎，update 會降級）或無法判定；帶 --dry-run（沒有寫入，也 SHALL NOT 探測）；workflow-config set、context、rules 的寫入（它們由 CLI 在指令注入時讀取，技能檔新舊不影響生效）。remote 模式寫入成功後 SHALL 以本機工作區——解析 store 模式時找到的工作區——的技能檔判定，條件與本機模式相同。探測失敗 SHALL NOT 改變寫入結果與 exit code；提示只是診斷，寫入不回滾。

#### Scenario: 技能檔過期時寫入後提示

- **GIVEN** .speclink.yaml 的 tools 為 claude，.claude/skills/ 下技能檔的 frontmatter 版號舊於引擎現版
- **WHEN** 執行 speclink workflow-config review warning --stdin 並提供一行規則
- **THEN** exit code 0；review.warning 已寫入；stdout 恰為單行成功訊息；stderr 恰有一行以 `speclink: warning: ` 開頭的提示，含 claude、該技能版號、引擎現版號與 speclink update

##### Example: 提示行

| 工作區技能檔 | 引擎現版 | stderr 提示行 |
| ------------ | -------- | ------------- |
| claude v1.44.0 | v1.45.0 | speclink: warning: skill files are older than this engine (claude v1.44.0; engine v1.45.0) — an older review skill may not apply these rules; run `speclink update` |
| claude v1.44.0、codex v1.43.0 | v1.45.0 | speclink: warning: skill files are older than this engine (claude v1.44.0, codex v1.43.0; engine v1.45.0) — an older review skill may not apply these rules; run `speclink update` |

#### Scenario: 一個工具缺失、另一個過期時仍提示過期的工具

- **GIVEN** tools 為 claude 與 codex，.claude/skills/ 技能版號舊於現版，.agents/skills/ 下無任何 speclink- 技能檔（探測整體為缺失）
- **WHEN** 執行 speclink workflow-config review baseline replace
- **THEN** exit code 0；stderr 的提示列出 claude 與其技能版號，不列 codex

#### Scenario: 技能檔現版或整組缺失時不提示

- **WHEN** 分別在技能檔為現版、以及 tools 宣告 claude 但 .claude/skills/ 下無任何 speclink- 技能檔的工作區，執行 speclink workflow-config review critical --stdin 並提供一行規則
- **THEN** 兩者 exit code 0、stdout 單行成功訊息；stderr 都不含 `speclink: warning: skill files are older` 提示

#### Scenario: 工作區較新時不提示

- **GIVEN** 工作區技能檔版號新於引擎現版
- **WHEN** 執行 speclink workflow-config review suggestion --stdin 並提供一行規則
- **THEN** exit code 0；stderr 不含過期提示

#### Scenario: dry-run 與其他寫入子指令不提示

- **GIVEN** 工作區技能檔版號舊於引擎現版
- **WHEN** 分別執行 speclink workflow-config review warning --stdin --dry-run、speclink workflow-config set tdd true、speclink workflow-config rules tasks --stdin
- **THEN** 三者 stderr 都不含過期提示；dry-run 的 speclink/config.yaml 逐位元不變

#### Scenario: remote 模式以本機工作區判定

- **GIVEN** remote 模式的工作區，.speclink.yaml 的 tools 含 claude，本機 .claude/skills/ 技能版號舊於引擎現版
- **WHEN** 執行 speclink workflow-config review critical --stdin 並寫入 server 成功
- **THEN** exit code 0；stdout 單行成功訊息；stderr 含列出 claude 的過期提示


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: dry-run 差異只標示實際改動的行

workflow-config 各寫入子指令（set、context、rules、review）帶 --dry-run 時於 stdout 印出的 unified diff SHALL 為單一 hunk：以 `--- a/<label>`、`+++ b/<label>` 兩行開頭，接一行 `@@ -<舊側起點,行數> +<新側起點,行數> @@` 標頭，hunk 前後各帶至多三行 context。hunk 內的行 SHALL 依新舊文字的最長共同子序列逐行對齊：對齊上的行（未改動且相對順序不變）SHALL 以 context 行（前綴一個空白）呈現，SHALL NOT 以成對的 `-` 與 `+` 出現；其餘只在舊文字一側的行 SHALL 以 `-` 開頭，只在新文字一側的行 SHALL 以 `+` 開頭——被刪除、新增或移動位置的行才帶 `-`／`+`；同一位置同時有刪除與新增時，`-` 行 SHALL 先於 `+` 行。標頭的舊側行數 SHALL 等於 hunk 內 context 行數加 `-` 行數，新側行數 SHALL 等於 context 行數加 `+` 行數。新舊文字相同時 SHALL 輸出空字串。只有單一連續改動時，輸出 SHALL 與只標示該段改動的單一 hunk 相同。--dry-run 的其他行為（不寫檔、exit code 0、本機與 remote 模式共用同一改寫）不變。

#### Scenario: 兩處改動之間的未改行以 context 呈現

- **GIVEN** speclink/config.yaml 的 rules.tasks 依序為三條規則「甲」「乙」「丙」
- **WHEN** 執行 speclink workflow-config rules tasks --stdin --dry-run，stdin 依序為「甲二」「乙」「丙」「丁」
- **THEN** exit code 0；stdout 的 diff 中「乙」「丙」兩條只以 context 行出現；`-` 行恰為「甲」那一條，`+` 行恰為「甲二」與「丁」兩條；speclink/config.yaml 逐位元不變

##### Example: rules.tasks 的差異

- **GIVEN** rules.tasks 為 `- 甲`、`- 乙`、`- 丙` 三行
- **WHEN** 以「甲二、乙、丙、丁」整節代換並帶 --dry-run
- **THEN** hunk 內依序為 `-  - 甲`、`+  - 甲二`、`   - 乙`、`   - 丙`、`+  - 丁`，其前後為至多三行未改的 context

#### Scenario: hunk 標頭行數與內容一致

- **WHEN** 對任一寫入子指令帶 --dry-run 產生非空 diff
- **THEN** @@ 標頭的舊側行數等於 hunk 內以空白或 `-` 開頭的行數，新側行數等於以空白或 `+` 開頭的行數

#### Scenario: 單一連續改動的輸出不變

- **WHEN** 執行 speclink workflow-config set locale ja --dry-run（只改 locale 一行）
- **THEN** stdout 的 diff 只有一行 `-` 與一行 `+`，其餘為 context，與改版前輸出位元級相同


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: config 的 subagent_model 區塊與嚴格解析

speclink/config.yaml SHALL 支援頂層鍵 subagent_model，供品質關卡指定子代理模型。子鍵限三個：review 與 verify（各為 AI 工具名稱對模型名稱的 mapping；省略為空）、choices（AI 工具名稱對模型名稱清單的 mapping，即各 AI 工具的自訂清單；省略為空）。subagent_model 鍵缺席或為 null 時 SHALL 等同三個子鍵皆空——每一站、每一個 AI 工具都沿用主對話的模型。

- AI 工具名稱 SHALL 為 kebab-case：2 到 50 個字元，只含小寫英文字母、數字與連字號，不以連字號開頭或結尾，不含連續連字號。同一個 mapping（review、verify 或 choices）裡，同一個 AI 工具名稱 SHALL 只出現一次。名稱 SHALL NOT 限於本 checkout .speclink.yaml 啟用的工具，也 SHALL NOT 限於內建工具。
- 模型名稱與清單條目 SHALL 為 YAML 字串，讀取時去除頭尾空白；引擎 SHALL NOT 檢查模型名稱是否存在。review 或 verify 的某格值為 null 或只有空白時，SHALL 讀作該格沒設定；清單中的空白條目 SHALL 被略過，null 清單 SHALL 讀作空清單。站上的值 SHALL NOT 被要求出現在 choices。
- subagent_model 不屬政策欄位：SHALL NOT 有環境變數覆寫，SHALL NOT 讀取 .speclink.yaml 的同名鍵。

subagent_model 區塊出現未知子鍵、AI 工具名稱不是 kebab-case 或在同一個 mapping 重複出現、review 或 verify 不是 mapping、某格值不是字串或 null、choices 的值不是字串清單時，引擎 SHALL 將整份 config 視為無法解析並沿用既有 fail-closed：讀取 config 的指令（含 workflow-config show、instructions）以非零 exit code 結束，stderr 指出 speclink/config.yaml 與解析原因，原因 SHALL 點名出錯的鍵或值；SHALL NOT 退回預設值。config.yaml 的頂層 SHALL 維持寬鬆：不認得 subagent_model 的舊版 CLI 讀到它時略過整個區塊。remote 寫入時 server SHALL 以同一引擎解析拒收，回應 invalid_config，store 中文件與 revision 皆不變。

#### Scenario: 未寫 subagent_model 時為預設

- **WHEN** speclink/config.yaml 沒有 subagent_model 鍵，執行 speclink workflow-config show --json
- **THEN** exit code 0，payload 的 subagentModel 為 {"review":{},"verify":{},"choices":{}}

#### Scenario: 子鍵打錯即 fail-closed

- **WHEN** speclink/config.yaml 的 subagent_model 區塊含子鍵 reveiw（review 拼錯），執行 speclink workflow-config show
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 且原因含 reveiw；stdout 無輸出

##### Example: 嚴格解析的判定

| subagent_model 區塊內容 | 結果 |
| ----------------------- | ---- |
| reveiw: {claude: opus} | 拒收，原因點名 reveiw |
| review: {Claude: opus} | 拒收，原因點名 Claude 不是 kebab-case |
| review: {claude: 3} | 拒收，原因指出 claude 的值不是字串 |
| review: [claude] | 拒收，原因指出 review 不是 mapping |
| choices: {codex: gpt-6.1-sol} | 拒收，原因指出 codex 的值不是清單 |
| review 底下 claude: opus 與 claude: sonnet 兩行 | 拒收，原因點名重複的 claude |
| review: {claude: opus, my-agent: some-model} | 正常讀取，my-agent 為合法名稱 |
| review: {claude: "  "} | 正常讀取，claude 該格讀作沒設定 |
| review: {claude: not-a-real-model} | 正常讀取，模型名稱不檢查 |

#### Scenario: 其他指令同樣 fail-closed

- **WHEN** speclink/config.yaml 的 subagent_model 區塊含子鍵 model，執行 speclink instructions apply --change <name> --json
- **THEN** exit code 非 0，stderr 指出 speclink/config.yaml 且原因含 model；不輸出以預設值組成的 payload

#### Scenario: 環境變數與 .speclink.yaml 不影響子代理模型

- **WHEN** .speclink.yaml 含 subagent_model 鍵，speclink/config.yaml 沒有 subagent_model 鍵，執行 speclink workflow-config show --json
- **THEN** exit code 0，payload 的 subagentModel 為三個空物件

#### Scenario: remote 寫入以同一解析拒收

- **WHEN** client 以正確的 expected revision 向 server 提交 subagent_model 區塊含子鍵 reveiw 的 config 內容
- **THEN** server 回應 invalid_config 並指出解析原因，store 中文件內容與 revision 皆未改變

---

<!-- @trace
source: station-subagent-model
updated: 2026-11-10T15:30:10+08:00
-->

---
### Requirement: workflow-config subagent-model 寫入

CLI SHALL 提供 speclink workflow-config subagent-model 的三個寫入形式，皆支援 --dry-run 與 --no-color：

- speclink workflow-config subagent-model review <tool> <model> 與 speclink workflow-config subagent-model verify <tool> <model>：把該站該 AI 工具的模型設為 <model>（去除頭尾空白）；<model> 為空字串或只有空白時 SHALL 移除該格（回到沿用主對話）。這兩個形式沒有 stdin。
- speclink workflow-config subagent-model choices <tool> --stdin：以 stdin 整段代換該 AI 工具的自訂清單——一行一條、頭尾空白去除、空行略過；stdin 為空或只有空白時 SHALL 移除該 AI 工具的清單。未帶 --stdin 時 SHALL 以非零 exit code 於 stderr 說明用法，且無檔案效果。

寫入後 review、verify、choices 皆空時，SHALL 移除整個 subagent_model 鍵。第一個參數不是 review、verify、choices 之一，或 <tool> 不是 kebab-case（規則同 subagent_model 區塊的 AI 工具名稱）時，SHALL 以非零 exit code 拒絕，stderr 列出合法值或名稱規則，且無檔案效果。寫入 SHALL 僅代換 subagent_model 區塊——config.yaml 的其他鍵、註解與空行逐位元保留（移除整個 subagent_model 鍵時多出來的一行空行例外，依需求「移除鍵或區塊時收掉多出來的空行」移除）；區塊內的註解不保留，AI 工具名稱依字母序寫出；以 YAML 保留字元開頭的模型名稱 SHALL 自動加引號，讀回時逐字元一致。--dry-run 行為、remote 模式的讀-改-寫與版本衝突處理、離線與認證失效、壞檔 fail-closed SHALL 與 workflow-config set 政策欄位寫入一致。成功 exit code 0、stdout 單行成功訊息；--no-color 下無 ANSI 色彩。

寫入結果與寫入前的 subagent_model 區塊相同時（例如移除一個沒設定的格子、設成現有的值，或以空 stdin 移除一份不存在的清單），SHALL NOT 改寫區塊：speclink/config.yaml 逐位元不變，stdout 的成功訊息為 `✓ <鍵路徑> unchanged`。

寫入成功後（帶 --dry-run 時除外），CLI SHALL 以「審查規則寫入後的技能檔過期提示」相同的探測與判定條件檢查本機工作區的技能檔，只有提示內容不同：stderr 恰一行以 `speclink: warning: ` 開頭、不帶 ANSI 色彩，列出每個過期工具的名稱與其技能版號、引擎現版號，說明舊版品質關卡技能可能不套用這個子代理模型，並指示執行 speclink update。stdout 與 exit code 不受提示影響；remote 模式以本機工作區判定。

#### Scenario: 設定一格保留其他內容

- **WHEN** config.yaml 含 locale: tw 與 subagent_model.verify 的 claude: sonnet，執行 speclink workflow-config subagent-model review claude opus
- **THEN** exit code 0；subagent_model.review.claude 為 opus、subagent_model.verify.claude 仍為 sonnet，locale 行與 subagent_model 以外的內容逐位元不變；stdout 單行成功訊息

##### Example: 寫入效果與成功訊息

| 操作前 subagent_model 區塊 | 指令 | 寫入後 subagent_model 區塊 | stdout |
| -------------------------- | ---- | -------------------------- | ------ |
| 無 subagent_model 鍵 | subagent-model review claude opus | review 的 claude 為 opus | ✓ subagent_model.review.claude = opus |
| review 的 claude 為 opus | subagent-model review claude sonnet | review 的 claude 為 sonnet | ✓ subagent_model.review.claude = sonnet |
| review 的 claude 為 opus、verify 的 codex 為 gpt-6.1-sol | subagent-model verify codex "" | review 的 claude 為 opus | ✓ subagent_model.verify.codex removed |
| review 的 claude 為 opus | subagent-model review claude "" | subagent_model 鍵被移除 | ✓ subagent_model.review.claude removed |
| 無 subagent_model 鍵 | subagent-model choices codex --stdin（兩行） | choices 的 codex 兩條 | ✓ subagent_model.choices.codex = 2 entries |
| choices 的 codex 兩條 | subagent-model choices codex --stdin（空） | subagent_model 鍵被移除 | ✓ subagent_model.choices.codex removed |

#### Scenario: 寫入的名稱可以是任何 kebab-case 工具

- **WHEN** 本 checkout 的 .speclink.yaml 只啟用 claude，執行 speclink workflow-config subagent-model review my-agent some-model
- **THEN** exit code 0；subagent_model.review 的 my-agent 為 some-model

#### Scenario: 不認得的形式或工具名稱

- **WHEN** 分別執行 speclink workflow-config subagent-model audit claude opus 與 speclink workflow-config subagent-model review Claude opus
- **THEN** 兩者 exit code 皆非 0，前者 stderr 列出 review、verify、choices，後者 stderr 指出 Claude 不是 kebab-case；speclink/config.yaml 逐位元不變

#### Scenario: choices 未帶 --stdin 說明用法

- **WHEN** 執行 speclink workflow-config subagent-model choices codex（無 --stdin）
- **THEN** exit code 非 0，stderr 說明需以 --stdin 提供內容；speclink/config.yaml 逐位元不變

#### Scenario: dry-run 印 diff

- **WHEN** 執行 speclink workflow-config subagent-model verify claude sonnet --dry-run
- **THEN** exit code 0；stdout 為 unified diff，只顯示 subagent_model 區塊的變更；speclink/config.yaml 逐位元不變

#### Scenario: 壞檔拒寫

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink workflow-config subagent-model review claude opus
- **THEN** exit code 非 0，stderr 指出該檔與解析原因並說明拒寫；檔案逐位元不變

#### Scenario: 技能檔過期時寫入後提示

- **GIVEN** .speclink.yaml 的 tools 為 claude，.claude/skills/ 下技能檔的 frontmatter 版號舊於引擎現版
- **WHEN** 執行 speclink workflow-config subagent-model review claude opus
- **THEN** exit code 0；stdout 恰為 `✓ subagent_model.review.claude = opus`；stderr 恰有一行過期提示；帶 --dry-run 執行時 stderr 不含提示

##### Example: 提示行

| 工作區技能檔 | 引擎現版 | stderr 提示行 |
| ------------ | -------- | ------------- |
| claude v1.44.0 | v1.54.0 | speclink: warning: skill files are older than this engine (claude v1.44.0; engine v1.54.0) — an older quality-station skill may not apply this sub-agent model; run `speclink update` |

#### Scenario: 不改變內容的寫入不動檔案

- **GIVEN** speclink/config.yaml 的 subagent_model 區塊含註解與手寫的行內寫法，review 的 claude 為 opus，verify 沒有 claude
- **WHEN** 分別執行 speclink workflow-config subagent-model verify claude ""、speclink workflow-config subagent-model review claude opus
- **THEN** 兩者 exit code 0，stdout 分別為 `✓ subagent_model.verify.claude unchanged` 與 `✓ subagent_model.review.claude unchanged`；speclink/config.yaml 逐位元不變

#### Scenario: remote 寫入經版本檢查

- **WHEN** 於 remote 模式執行 speclink workflow-config subagent-model review claude opus 且無並行改寫
- **THEN** exit code 0；server 端 config 的 subagent_model.review.claude 為 opus；後續 speclink workflow-config show --json 讀回同一內容

#### Scenario: remote 版本衝突

- **WHEN** 於 remote 模式執行 speclink workflow-config subagent-model choices codex --stdin，而讀取後到寫入前另一個 client 已改寫 config
- **THEN** exit code 非 0，stderr 說明版本衝突並提示重跑指令；server 端 config 維持另一個 client 寫入的內容


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 流程設定的寫入經命令執行層

workflow-config 的全部寫入動詞（set、context、rules、review 的 critical／warning／suggestion／baseline、subagent-model 的 review／verify／choices）SHALL 經引擎的命令執行層執行：由引擎讀出現有內容、套用編輯、驗證、經儲存介面寫回，各入口 SHALL NOT 自行寫檔或自行開交易。引擎 SHALL 另外提供整份取代的寫入命令。寫入命令的結果 SHALL 帶寫入前的內容、寫入後的內容、變動的鍵與是否真的寫入。變動的鍵 SHALL 是下列值的子集，依此順序：schema、locale、spec_locale、tdd、audit、worktree、context、rules.<artifact>、review.baseline、review.critical、review.warning、review.suggestion、subagent_model.review、subagent_model.verify、subagent_model.choices。新內容無法解析或 locale 不合法時，命令 SHALL 在寫入前以 invalid_config 拒絕，儲存 SHALL 沒有變動。新內容與現有內容逐位元相同時，命令 SHALL NOT 寫入。帶 dry-run 時命令 SHALL NOT 寫入，結果仍 SHALL 帶變動的鍵。一個寫入命令 SHALL 最多寫入一次。CLI 既有的指令、旗標、--help、人眼輸出、--json、--dry-run 的差異、exit code，以及本機模式寫出的 config.yaml 內容 SHALL 維持位元級一致。需要 checkout 的處理——關閉 worktree 前檢查進行中的 worktree、worktree 欄位變動後同步技能檔、審查規則與子代理模型變動後的技能檔過期提示——SHALL 由有 checkout 的入口在命令前後執行，SHALL NOT 在引擎內執行。這兩項後置處理 SHALL 依變動的鍵決定：本機模式真的寫入且變動的鍵含 worktree 時同步技能檔；本機與 remote 模式真的寫入且變動的鍵含 review. 或 subagent_model. 開頭的鍵時才探測並輸出過期提示。位元級一致的唯一例外是值沒有變的寫入（變動的鍵是空的）：確認訊息照常輸出，但 SHALL NOT 同步技能檔、SHALL NOT 輸出過期提示；新內容與現有內容逐位元相同時，本機模式另外 SHALL NOT 建立或重寫 config.yaml——變更前的 CLI 在這三處仍會動作。remote 模式的 CLI 流程不變，值沒有變時仍送出寫入。shell 補全腳本裡子指令的排列順序不在位元級一致的範圍內。

#### Scenario: set 回報變動的鍵

- **WHEN** config.yaml 含 tdd: false，經引擎執行「把 tdd 設成 true」的編輯
- **THEN** 結果的變動鍵是 tdd，是否寫入為真，寫入後的內容裡 tdd 是 true，其他行與寫入前逐位元相同

##### Example: 各種編輯的變動鍵

| 編輯 | 變動的鍵 |
| ---- | -------- |
| set locale ja | locale |
| context 取代成新的文字 | context |
| rules proposal 取代成兩條規則 | rules.proposal |
| review critical 取代成一條規則 | review.critical |
| review baseline replace | review.baseline |
| subagent-model review claude opus | subagent_model.review |

#### Scenario: 值沒有變時不寫入

- **WHEN** config.yaml 含 tdd: true，經引擎執行「把 tdd 設成 true」的編輯
- **THEN** 結果的變動鍵是空的，是否寫入為假，儲存沒有收到寫入

#### Scenario: 值沒有變時不同步技能也不提示

- **WHEN** config.yaml 的 worktree 已是 true，執行 speclink workflow-config set worktree true
- **THEN** stdout 只有確認訊息 ✓ worktree = true，沒有技能同步的那一行；config.yaml 與技能檔都沒有被改動；exit code 0

##### Example: 值沒有變的寫入

| 現況 | 指令 | stdout | 沒有發生的事 |
| ---- | ---- | ------ | ------------ |
| worktree: true | set worktree true | ✓ worktree = true | 重寫 config.yaml、同步技能檔 |
| 沒有 worktree 鍵 | set worktree false | ✓ worktree = false | 重寫 config.yaml、同步技能檔 |
| 沒有 review 區塊，技能檔版號舊於引擎 | review baseline extend | ✓ review.baseline = extend (default) | 重寫 config.yaml、過期提示 |
| 沒有 subagent_model 區塊，技能檔版號舊於引擎 | subagent-model verify claude "" | ✓ subagent_model.verify.claude unchanged | 重寫 config.yaml、過期提示 |
| 沒有 config.yaml | set tdd false | ✓ tdd = false | 建立 config.yaml |

#### Scenario: remote 模式值沒有變時不提示

- **WHEN** 於 remote 綁定的 workspace，server 的流程設定沒有 review 區塊，本機技能檔版號舊於引擎，執行 speclink workflow-config review baseline extend
- **THEN** stdout 是 ✓ review.baseline = extend (default)，寫入照常送出，stderr 沒有過期提示，exit code 0

#### Scenario: dry-run 不寫入

- **WHEN** 執行 speclink workflow-config set tdd true --dry-run
- **THEN** stdout 是與變更前相同的差異輸出，config.yaml 沒有被改動，exit code 0

#### Scenario: 不合法的內容在寫入前被拒絕

- **WHEN** 經引擎執行整份取代，內容是無法解析的 YAML
- **THEN** 命令以 invalid_config 拒絕，儲存裡的流程設定與執行前相同

#### Scenario: CLI 的輸出與寫出的檔案不變

- **WHEN** 於這個變更前後，在同一份 config.yaml 上執行 speclink workflow-config rules proposal --stdin 並給同樣的 stdin
- **THEN** stdout、stderr、exit code 逐位元一致，寫出的 config.yaml 逐位元一致

#### Scenario: 關閉 worktree 的檢查留在有 checkout 的入口

- **WHEN** 專案有進行中的 worktree，執行 speclink workflow-config set worktree false
- **THEN** CLI 以與變更前相同的訊息拒絕，config.yaml 沒有被改動

#### Scenario: Server 的整份寫入經同一個命令

- **WHEN** 用戶端以正確的預期版本送出整份流程設定
- **THEN** Server 的回應形狀與變更前相同；內容無法解析時回 invalid_config，預期版本不符時回 revision_conflict，兩者同時成立時回 invalid_config；內容與現有的流程設定逐位元相同時不提交，回應的版本等於寫入前的版本

<!-- @trace
source: workflow-config-commands
updated: 2026-11-11T15:31:28+08:00
-->

---
### Requirement: workflow-config set 的說明寫出空值的作用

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


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: instructions 對 specs 產出物回報解析後的規格語言

speclink instructions specs --change <名> --json 的 payload 的 `locale` 欄位（字串）SHALL 是規格語言的顯示名稱。規格語言 SHALL 由 spec_locale 的有效值決定，有效值沿用工作流政策的三層解析（SPECLINK_SPEC_LOCALE ＞ speclink/config.yaml ＞ 內建預設）：

- spec_locale 是 `tw` 時 SHALL 為 `Traditional Chinese (繁體中文)`，是 `ja` 時 SHALL 為 `Japanese (日本語)`，是 `en` 時 SHALL 為 `English`。
- spec_locale 是 `auto` 時 SHALL 為 locale 有效值的顯示名稱；locale 未設定時 SHALL 為 `English`。
- spec_locale 未設定時 SHALL 為 `English`，不論 locale 的值。

其他產出物（proposal、design、tasks）與 speclink instructions apply 的 `locale` SHALL 維持 locale 有效值的顯示名稱。payload 的欄位名稱與型別 SHALL 不變。

同一份 payload 的 `instruction` SHALL 以一段寫明規格語言的文字結尾，規格語言是 English 時也寫：這一段 SHALL 含 `Write spec prose in <顯示名稱>`，`<顯示名稱>` 與同一份 payload 的 `locale` 相同；SHALL 說明結構標記（`## ADDED/MODIFIED/REMOVED/RENAMED Requirements`、`### Requirement:`、`#### Scenario:`、`- **WHEN**`／`- **THEN**`）與規範關鍵字（SHALL、MUST、SHALL NOT、MUST NOT）維持英文。規格語言是 `tw` 時，這一段 SHALL 另含中文模糊用語（應該、可能、也許、或許、大概、考慮、盡量、待定）會被 analyzer 標記的提醒；規格語言是 `ja` 或 English 時 SHALL NOT 含這項提醒。`instruction` SHALL NOT 含 `config.yaml`、`English by default` 與 `spec_locale` 這三段文字。

同一段語言說明 SHALL 寫明需求與情境名稱的規則，三種規格語言（`tw`、`ja`、English）都寫，位置在結構標記與規範關鍵字的說明之後、中文模糊用語的提醒之前：

- 名稱是內文，跟著規格語言寫：這一段 SHALL 含 `Requirement and scenario names are prose too: write them in <顯示名稱>`，`<顯示名稱>` 與同一份 payload 的 `locale` 相同。
- 指向正式規格的名稱照正式規格的原文，不論原文是哪一種語言：這一段 SHALL 含 `exactly as the canonical spec writes it`，並 SHALL 逐一點名四種名稱——`## MODIFIED Requirements` 與 `## REMOVED Requirements` 底下的需求名稱、RENAMED 項目的 `FROM:` 名稱、MODIFIED 區塊沿用的正式規格情境名稱、`<!-- REMOVED-SCENARIO: … -->` 宣告裡的名稱。
- 這一段 SHALL 說明改掉這些名稱會讓變更的驗證失敗。

其他產出物（proposal、design、tasks）與 speclink instructions apply 的 `instruction` SHALL NOT 含名稱的規則。schema 的 specs 產出物沒有 instruction 時，這一段 SHALL 是整個 `instruction`。

人眼輸出（不帶 --json）SHALL 維持不顯示 `locale` 欄位，它的 Instruction 區段 SHALL 是同一段 `instruction` 文字（因此以同一段語言說明結尾）；`--no-color` 下文字相同、不含色碼。本機 repo、連到遠端的 CLI（payload 由 Server 以同一個入口計算，CLI 原樣輸出）與宿主套件的 dispatch SHALL 對相同的設定得到相同的 `locale` 與 `instruction`。speclink/config.yaml 無法解析時 SHALL 照「工作流政策的正典歸屬與三層解析順序」以非零 exit code 失敗，SHALL NOT 以預設語言繼續；找不到變更時 SHALL 以非零 exit code 失敗、stderr 指出找不到該變更，stdout 不輸出 payload。

這是刻意的輸出變更。變更前：specs 的 `instruction` 最後一段只說明結構標記與規範關鍵字維持英文（規格語言是 `tw` 時另有中文模糊用語的提醒），沒有名稱的規則；`locale` 欄位的值不變。

#### Scenario: 沒有設定 spec_locale 時規格語言是 English

- **WHEN** speclink/config.yaml 設定 locale: tw 且未設定 spec_locale，執行 speclink instructions specs --change 某 change --json
- **THEN** exit code 為 0；payload 的 locale 為 English；instruction 的最後一段含 Write spec prose in English，不含中文模糊用語的提醒

#### Scenario: auto 跟著 locale

- **WHEN** speclink/config.yaml 設定 locale: tw 與 spec_locale: auto，執行 speclink instructions specs --change 某 change --json
- **THEN** payload 的 locale 為 Traditional Chinese (繁體中文)；instruction 的最後一段含 Write spec prose in Traditional Chinese (繁體中文) 與中文模糊用語的提醒；instruction 不含 spec_locale 這段文字

#### Scenario: 規格語言與 locale 不同時各自回報

- **WHEN** speclink/config.yaml 設定 locale: tw 與 spec_locale: ja，分別執行 speclink instructions specs 與 speclink instructions proposal（同一個 change，帶 --json）
- **THEN** specs 的 locale 為 Japanese (日本語)，proposal 的 locale 為 Traditional Chinese (繁體中文)

#### Scenario: 環境變數覆寫規格語言

- **WHEN** speclink/config.yaml 設定 spec_locale: en，設定環境變數 SPECLINK_SPEC_LOCALE=ja，執行 speclink instructions specs --change 某 change --json
- **THEN** payload 的 locale 為 Japanese (日本語)；instruction 的最後一段含 Write spec prose in Japanese (日本語)

#### Scenario: 指示不要求讀設定檔

- **WHEN** 以任一合法的 locale 與 spec_locale 組合執行 speclink instructions specs --change 某 change --json
- **THEN** instruction 不含 config.yaml，也不含 English by default

#### Scenario: 經宿主套件得到相同的回應

- **WHEN** 宿主套件的範圍設定 locale: tw、未設定 spec_locale，以 dispatch 執行 instructions specs --change 某 change --json
- **THEN** 回傳物件的 locale 為 English，instruction 的最後一段含 Write spec prose in English，與本機 CLI 對相同設定的 payload 相同

#### Scenario: 設定檔無法解析時不回報語言

- **WHEN** speclink/config.yaml 含 YAML 語法錯誤，執行 speclink instructions specs --change 某 change --json
- **THEN** exit code 非 0，stderr 指出該檔的路徑與解析原因，stdout 不輸出 payload

#### Scenario: 語言說明寫明名稱的規則

- **WHEN** speclink/config.yaml 設定 locale: tw 與 spec_locale: tw，執行 speclink instructions specs --change 某 change --json
- **THEN** exit code 為 0；instruction 的最後一段含 Requirement and scenario names are prose too: write them in Traditional Chinese (繁體中文)、exactly as the canonical spec writes it、## MODIFIED Requirements、## REMOVED Requirements、FROM: 與 REMOVED-SCENARIO；這些文字都出現在中文模糊用語的提醒之前

#### Scenario: 規格語言是 English 或日文時也寫名稱的規則

- **WHEN** speclink/config.yaml 未設定 spec_locale，以及設定 spec_locale: ja，分別執行 speclink instructions specs --change 某 change --json
- **THEN** 兩次的 instruction 最後一段都含 exactly as the canonical spec writes it 與 REMOVED-SCENARIO；未設定時含 write them in English，ja 時含 write them in Japanese (日本語)；兩次都不含中文模糊用語的提醒

#### Scenario: 其他產出物的指示沒有名稱的規則

- **WHEN** 以 spec_locale: tw 分別執行 speclink instructions proposal、design、tasks 與 apply（同一個 change，帶 --json）
- **THEN** 四份 payload 的 instruction 都不含 Requirement and scenario names are prose

#### Scenario: 人眼輸出帶同一段名稱規則

- **WHEN** 以 spec_locale: tw 執行 speclink instructions specs --change 某 change（不帶 --json），再加上 --no-color 執行一次
- **THEN** 兩次的 Instruction 區段都以含 Write spec prose in Traditional Chinese (繁體中文) 與 exactly as the canonical spec writes it 的同一段文字結尾；加 --no-color 的輸出不含色碼

##### Example: 規格語言的解析

| locale | spec_locale | SPECLINK_SPEC_LOCALE | specs 的 locale | proposal 的 locale |
| ------ | ----------- | -------------------- | --------------- | ------------------ |
| tw     | 未設定      | 未設定               | English         | Traditional Chinese (繁體中文) |
| tw     | en          | 未設定               | English         | Traditional Chinese (繁體中文) |
| tw     | auto        | 未設定               | Traditional Chinese (繁體中文) | Traditional Chinese (繁體中文) |
| tw     | ja          | 未設定               | Japanese (日本語) | Traditional Chinese (繁體中文) |
| 未設定 | auto        | 未設定               | English         | English            |
| 未設定 | tw          | 未設定               | Traditional Chinese (繁體中文) | English |
| tw     | en          | ja                   | Japanese (日本語) | Traditional Chinese (繁體中文) |


<!-- @trace
source: spec-names-and-instructions-ids
updated: 2026-11-24T22:27:56+08:00
-->

---
### Requirement: tasks 指示的紀律說明不指向帶 --skill 的 instructions

tdd 的有效值為開啟時，speclink instructions tasks --change <名> --json 的 `instruction` SHALL 含一段 TDD 的說明：寫明任務依 Red-Green-Refactor 的順序安排（每個工作單位先有一項寫出失敗測試的任務，再有一項讓它通過的實作任務），並寫明完整的 TDD 紀律由 apply 階段提供、寫任務時不需要取得。audit 的有效值為開啟時，`instruction` SHALL 含一段 audit 的說明：寫明任務新增 API、設定選項或參數處理時要有一個套用 sharp-edges audit checklist 的步驟，並寫明檢查清單由 apply 階段提供、寫任務時不需要取得。

這兩段 SHALL NOT 含 `instructions --skill`，SHALL NOT 指示執行任何經宿主套件的 dispatch 會被拒絕的命令。兩個開關都關閉時，`instruction` SHALL 維持既有的位元級輸出。這兩段是英文，內容不隨 locale（tw、ja、en 或未設定）改變。本機 repo、連到遠端的 CLI 與宿主套件的 dispatch SHALL 得到相同的文字。

這是刻意的輸出變更。變更前：兩段的結尾分別是「fetch the full discipline with speclink instructions --skill tdd」與「fetch it with speclink instructions --skill audit」。

#### Scenario: tdd 開啟時指示不要求取得技能文字

- **WHEN** speclink/config.yaml 設定 tdd: true，執行 speclink instructions tasks --change 某 change --json
- **THEN** exit code 為 0；instruction 含 Red-Green-Refactor 與「The apply step supplies the full TDD discipline」；instruction 不含 instructions --skill

#### Scenario: audit 開啟時指示不要求取得技能文字

- **WHEN** speclink/config.yaml 設定 audit: true，執行 speclink instructions tasks --change 某 change --json
- **THEN** instruction 含 sharp-edges audit checklist 與「The apply step supplies the checklist」；instruction 不含 instructions --skill

#### Scenario: 兩個開關都關閉時指示不變

- **WHEN** speclink/config.yaml 未設定 tdd 與 audit，執行 speclink instructions tasks --change 某 change --json
- **THEN** instruction 不含 TDD 與 audit 的說明，與本需求之前的輸出逐位元相同

#### Scenario: 經宿主套件讀任務指示

- **WHEN** 宿主套件的範圍設定 tdd: true 與 audit: true，以 dispatch 執行 instructions tasks --change 某 change --json
- **THEN** 回傳物件的 instruction 含兩段說明，不含 instructions --skill

<!-- @trace
source: instructions-spec-language-and-tasks-pointer
updated: 2026-11-24T14:47:26+08:00
-->

---
### Requirement: instructions 找不到產出物代號時列出可用的代號

speclink instructions <代號> --change <名> 的 `<代號>` 不是 `apply`、也不是該變更的產出流程定義的產出物代號時，命令 SHALL 以非零 exit code 失敗，stdout SHALL NOT 輸出任何 payload，stderr 的錯誤訊息 SHALL 是 `Artifact '<代號>' not found in schema. Use <清單>, or apply`。`<清單>` SHALL 是該變更的產出流程定義的全部產出物代號，以 `, ` 分隔，順序與 speclink status --change <名> --json 的 `artifacts` 相同。`apply` 在訊息裡 SHALL 只出現一次：產出流程定義了代號為 `apply` 的產出物時，`<清單>` SHALL NOT 再列它；產出流程沒有定義任何產出物時，訊息 SHALL 是 `Artifact '<代號>' not found in schema. Use apply`。帶 --json 與不帶 --json 時錯誤訊息 SHALL 相同；--no-color 下文字相同、不含色碼。錯誤訊息是英文，SHALL NOT 隨 locale 或 spec_locale（`tw`、`ja`、`en` 或未設定）改變。

命令 SHALL NOT 把清單以外的寫法當成某個產出物接受：`specs/<capability>`（speclink artifact cat 讀 delta 規格的寫法）與 `spec`（speclink new artifact 寫 delta 規格的寫法）都 SHALL 得到上述錯誤。清單內的代號與 `apply` 的行為 SHALL 不變。

本機 repo、連到遠端的 CLI（錯誤由 Server 以同一個入口產生，CLI 原樣輸出）與宿主套件的 dispatch SHALL 得到相同的訊息文字；經 dispatch 時錯誤碼 SHALL 維持 `not_found`。找不到變更時 SHALL 維持既有的錯誤（stderr 指出找不到該變更），SHALL NOT 改成列出產出物代號。這個命令不寫入任何檔案。

這是刻意的輸出變更。變更前：錯誤訊息只有 `Artifact '<代號>' not found in schema`，不列可用的代號。

#### Scenario: 把讀取用的寫法拿來取指示

- **WHEN** 對一個 spec-driven 的變更執行 speclink instructions specs/auth --change 該變更 --json
- **THEN** exit code 非 0；stdout 沒有輸出；stderr 含 Artifact 'specs/auth' not found in schema. Use proposal, design, specs, tasks, or apply

#### Scenario: 沒有 specs 產出物的變更不列 specs

- **WHEN** 對一個 no-spec-change 的變更執行 speclink instructions specs --change 該變更
- **THEN** exit code 非 0；stderr 含 Artifact 'specs' not found in schema. Use proposal, design, tasks, or apply

#### Scenario: 清單內的代號照常回應

- **WHEN** 對一個 spec-driven 的變更分別執行 speclink instructions specs 與 speclink instructions apply（帶 --change 與 --json）
- **THEN** 兩次的 exit code 都是 0，stdout 各輸出一份 payload

#### Scenario: 經宿主套件得到相同的錯誤

- **WHEN** 宿主套件以 dispatch 執行 instructions specs/auth --change 某 spec-driven 變更 --json
- **THEN** dispatch 以錯誤結束，錯誤碼為 not_found，訊息含 Artifact 'specs/auth' not found in schema. Use proposal, design, specs, tasks, or apply

#### Scenario: 找不到變更時維持既有錯誤

- **WHEN** 執行 speclink instructions specs/auth --change 不存在的名稱 --json
- **THEN** exit code 非 0；stderr 指出找不到該變更，不含 Use proposal；stdout 沒有輸出

##### Example: 錯誤訊息的清單

| 變更的產出流程 | 執行的代號 | stderr 的訊息 |
| -------------- | ---------- | ------------- |
| spec-driven | specs/auth | Artifact 'specs/auth' not found in schema. Use proposal, design, specs, tasks, or apply |
| spec-driven | spec | Artifact 'spec' not found in schema. Use proposal, design, specs, tasks, or apply |
| no-spec-change | specs | Artifact 'specs' not found in schema. Use proposal, design, tasks, or apply |

<!-- @trace
source: spec-names-and-instructions-ids
updated: 2026-11-24T22:27:56+08:00
-->

---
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

<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: 移除鍵或區塊時收掉多出來的空行

speclink/config.yaml 的寫入移除鍵或區塊時，SHALL 依下表一併移除多出來的一行空行。

- 新增時恰補一行空行的情況下（speclink init 產生的範本屬於這種情況），「新增再移除」同一個鍵或區塊之後，檔案 SHALL 與新增前逐位元相同。
- 新增時補的空行不是恰一行時，移除仍照下表收一行，所以檔案與新增前 SHALL 恰差一行空行，之後再來回 SHALL NOT 繼續增減。這有兩種情況：插入位置的前後都是內容行，新增時補了兩行（來回一次後多一行）；附加到檔尾而檔尾原本就有一行空行，新增時沒有補（來回一次後少一行）。

這條規則適用於 speclink/config.yaml 的每一種文字層寫入：

- speclink workflow-config set、context、rules、review、subagent-model 五個寫入子指令（含 --dry-run 印出的 diff）。
- Desktop 專案設定各頁的儲存（產出政策、專案說明、產出規則、審查規則、子代理模型）。
- remote 模式寫入 server 端 config 文件；版本衝突、離線與認證失效的處理 SHALL 與 workflow-config set 政策欄位寫入一致。

「被移除段」是一次寫入裡連續被移除的行，可以含多個相鄰的鍵或區塊。判斷只看被移除段前後最近的留下來的行：

| 被移除段的前一行 | 被移除段的後一行 | 處理 |
| ---------------- | ---------------- | ---- |
| 空行 | 空行 | 移除後一行空行 |
| 沒有（被移除段在檔案開頭） | 空行 | 移除後一行空行 |
| 空行 | 沒有（被移除段在檔案結尾） | 移除前一行空行 |
| 其他組合（任一側是註解或內容行，或兩側都沒有） | — | 不移除空行 |

- 「空行」指只含空白字元的行。
- 每一段被移除段 SHALL 最多多移除一行空行；使用者原本寫的連續多行空行 SHALL 只少一行。
- 註解行與內容行 SHALL NOT 因這條規則被移除。
- 收掉空行會讓設定檔任何鍵的值與這次寫入的目標狀態不同時（那一行空行屬於前一個多行文字值的結尾，例如結尾留了一行空行的 context），這次寫入 SHALL NOT 收任何空行；寫入 SHALL 照常成功，SHALL NOT 因這條規則被拒絕。
- 沒有移除任何鍵或區塊的寫入（新增鍵、原位改值、代換區塊）SHALL NOT 改動任何空行。
- 同一次寫入同時移除與新增鍵時，新增的區塊 SHALL 仍依「workflow-config set 政策欄位寫入」的插入規則，與前後內容行之間各恰一空行。

#### Scenario: 新增再移除政策鍵回到原文

- **WHEN** speclink/config.yaml 是 speclink init 產生的範本（schema 行之後是一行空行與註解），依序執行 speclink workflow-config set conversation technical 與 speclink workflow-config set conversation ""
- **THEN** 兩次 exit code 都是 0；第二次之後 speclink/config.yaml 與第一次之前逐位元相同

##### Example: 各寫入子指令的來回

| 新增 | 移除 | 第二次之後的 speclink/config.yaml |
| ---- | ---- | --------------------------------- |
| set tdd true | set tdd false | 與新增前逐位元相同 |
| set locale tw | set locale "" | 與新增前逐位元相同 |
| context --stdin（一行） | context --stdin（空） | 與新增前逐位元相同 |
| rules proposal --stdin（一行） | rules proposal --stdin（空） | 與新增前逐位元相同 |
| review critical --stdin（一行） | review critical --stdin（空） | 與新增前逐位元相同 |
| subagent-model review claude opus | subagent-model review claude "" | 與新增前逐位元相同 |

#### Scenario: 依被移除段的前後一行決定收不收空行

- **WHEN** 依下表的寫入前內容執行 speclink workflow-config set tdd false
- **THEN** exit code 0；speclink/config.yaml 恰為下表「寫入後」欄的內容

##### Example: 前後一行的組合

| 寫入前（依序的各行） | 寫入後（依序的各行） | 說明 |
| -------------------- | -------------------- | ---- |
| schema: spec-driven、空行、tdd: true、空行、# 註解 | schema: spec-driven、空行、# 註解 | 兩側都是空行，收掉一行 |
| tdd: true、空行、# 註解 | # 註解 | 在檔案開頭，收掉後一行空行 |
| schema: spec-driven、空行、tdd: true | schema: spec-driven | 在檔案結尾，收掉前一行空行 |
| schema: spec-driven、# 說明 tdd、tdd: true、空行、# 註解 | schema: spec-driven、# 說明 tdd、空行、# 註解 | 前一行是註解，不收 |
| schema: spec-driven、空行、空行、tdd: true、空行、# 註解 | schema: spec-driven、空行、空行、# 註解 | 使用者原本的兩行空行只少一行 |

#### Scenario: 新增時補的空行不是恰一行時差一行後不再增減

- **WHEN** 依下表的新增前內容，把「新增」與「移除」兩個指令依序執行兩輪
- **THEN** 每次 exit code 都是 0；第一輪之後 speclink/config.yaml 恰為下表「第一輪之後」欄的內容，第二輪之後與第一輪之後逐位元相同

##### Example: 差一行的兩種情況

| 新增前（依序的各行） | 新增 | 移除 | 第一輪之後（依序的各行） |
| -------------------- | ---- | ---- | ------------------------ |
| schema: spec-driven、context: foo | set tdd true | set tdd false | schema: spec-driven、空行、context: foo |
| schema: spec-driven、空行 | rules proposal --stdin（一行） | rules proposal --stdin（空） | schema: spec-driven |

#### Scenario: 空行屬於前一個值時不收

- **WHEN** speclink/config.yaml 依序為 schema: spec-driven、空行、`context: |+`、縮排兩格的 foo、空行（context 的值是 foo 加兩個換行），依序執行 speclink workflow-config rules proposal --stdin（一行規則）與 speclink workflow-config rules proposal --stdin（空）
- **THEN** 兩次 exit code 都是 0；第二次之後 speclink/config.yaml 與第一次之前逐位元相同，context 的值仍是 foo 加兩個換行

#### Scenario: 沒有移除時空行不變

- **WHEN** speclink/config.yaml 含 locale: tw 與連續兩行空行，執行 speclink workflow-config set locale ja
- **THEN** exit code 0；只有 locale 行改為 locale: ja，兩行空行與其他各行逐位元不變

#### Scenario: dry-run 的 diff 顯示多移除的空行

- **WHEN** speclink/config.yaml 依序為 schema: spec-driven、空行、tdd: true、空行、# 註解，執行 speclink workflow-config set tdd false --dry-run
- **THEN** exit code 0；stdout 的 unified diff 恰有兩行以 `-` 開頭的變更行（tdd: true 與一行空行），沒有以 `+` 開頭的變更行；speclink/config.yaml 逐位元不變

<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 連到遠端時切換 worktree 政策

在連到遠端的 checkout 執行 `speclink workflow-config set worktree <值>` 時，SHALL 依下列順序執行，和本機專案相同：先檢查、再寫入 Server 的設定、最後同步這個 checkout 的技能。

檢查：

- 要把政策從 true 改成 false，而這個 checkout 的 git 名冊裡有分支 `speclink/<變更>` 的 worktree，且該變更在 Server 上還在進行中時，SHALL 拒絕：exit code 1，stdout 是空的，stderr 逐列每個 worktree 的變更名稱、分支與路徑並提示先合併。
- 拒絕時 Server 的設定與這個 checkout 的技能檔 SHALL 不變。
- 其他人的 checkout 上的 worktree 看不到，SHALL NOT 列入。資料夾已經不在、只剩 git 名冊還記著的 worktree 也 SHALL NOT 列入。git 不可用時 SHALL 當成沒有 worktree。

同步：

- 設定寫入成功而且政策的值有改變時，SHALL 同步技能，結果 SHALL 等於在這個 checkout 執行 `speclink update` 對技能檔的結果；stdout SHALL 在寫入的那一行之後多一行同步的結果。
- Server 沒有宣告技能時 SHALL 使用 CLI 內建的範本，並在 stderr 以一行說明：這份範本不跟著 Server 的 worktree 政策，原因是 Server 不提供技能。exit code 是 0。
- 同步失敗時設定已經生效：SHALL 以 exit code 1 結束，stderr 說明設定已寫入，並提示重跑 `speclink update`。
- 修訂版衝突、沒有寫入權限、登入失效或無法連線而沒有寫入時，SHALL NOT 同步，技能檔不變，訊息和加入這條規定之前相同。

帶 `--dry-run` 時 SHALL NOT 檢查、寫入或同步。其他鍵的寫入 SHALL NOT 檢查 worktree，也 SHALL NOT 同步技能。

#### Scenario: 打開政策後出現技能

- **WHEN** Server 宣告技能、設定的 worktree 是 false，checkout 的 `.speclink.yaml` 的 tools 是 claude，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 true；`.claude/skills` 多出 speclink-apply-with-worktree 與 speclink-worktree-merge；stdout 有寫入與同步兩行

#### Scenario: 還有 worktree 開著時不能關

- **WHEN** 政策是 true，checkout 有分支 `speclink/add-auth` 的 worktree，add-auth 在 Server 上還在進行中，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 1；stderr 含 add-auth、`speclink/add-auth` 與 worktree 的路徑；Server 沒有收到寫入設定的請求；技能檔逐位元不變

#### Scenario: 變更已經封存的 worktree 不擋

- **WHEN** 政策是 true，checkout 有分支 `speclink/old` 的 worktree，old 已經封存，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 false；兩支 worktree 技能的資料夾被移除

#### Scenario: 資料夾已經刪掉的 worktree 不擋

- **WHEN** 政策是 true，checkout 的 git 名冊有分支 `speclink/add-auth` 的 worktree 而它的資料夾已經刪掉，add-auth 在 Server 上還在進行中，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 false

#### Scenario: 別人先改了設定

- **WHEN** 讀取設定之後、寫入之前，另一個人改了 Server 的設定，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 1；stderr 請使用者重跑這個指令；這個 checkout 的技能檔逐位元不變

#### Scenario: 同步失敗

- **WHEN** 設定寫入成功，取得技能的請求回 500
- **THEN** exit code 是 1；Server 的設定已經是新的值；stderr 說明設定已寫入，並提示重跑 `speclink update`；技能檔逐位元不變

#### Scenario: Server 沒有宣告技能

- **WHEN** Server 沒有宣告技能、設定的 worktree 是 false，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 true；stderr 有一行說明技能取自 CLI 內建的範本；技能資料夾沒有兩支 worktree 技能

#### Scenario: 改其他的鍵

- **WHEN** checkout 有分支 `speclink/add-auth` 的 worktree，執行 `speclink workflow-config set tdd true`
- **THEN** exit code 是 0，輸出和加入這條規定之前逐位元相同，技能檔不變

<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->