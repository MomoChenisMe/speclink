## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: workflow-config set 政策欄位寫入

<!-- BEFORE: 除目標鍵的行與插入區塊外，空行一律逐位元保留，所以移除鍵後會留下插入時補的空行 -->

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

### Requirement: workflow-config review 寫入

<!-- BEFORE: 寫入時 review 以外的空行一律逐位元保留，所以移除整個 review 鍵後會留下附加時補的空行 -->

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

### Requirement: workflow-config subagent-model 寫入

<!-- BEFORE: 寫入時 subagent_model 以外的空行一律逐位元保留，所以移除整個 subagent_model 鍵後會留下附加時補的空行 -->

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
