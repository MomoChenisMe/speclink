# node-sdk Specification

## Purpose

Node 綁定對外的 SDK 契約：createEngine 的兩種規格位置（本機資料夾與 Server）與 dispatch 的輸入輸出契約、createHost 與三個儲存函式、合格測試、Agent 工具定義與符合環境的技能，以及把引擎人眼輸出取回 JS 端的渲染 API（含 worktree 軸）。本 capability 保證 JS 端不必自行拼裝引擎內部結構，且渲染結果與 CLI 同源、不另立一套。

## Requirements

### Requirement: dispatch 的輸入輸出契約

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


<!-- @trace
source: engine-skills-and-tool-text
updated: 2026-12-26T19:03:29+08:00
-->

---
### Requirement: 渲染 API

SDK SHALL 提供 skills.list()（回傳技能名與描述清單）與 skills.render(name, options)——options 涵蓋渲染矩陣：target（claude｜codex｜copilot｜pi｜cursor｜neutral）、invocation（cli｜tool-call，只對 neutral 有作用）、specInCheckout（布林，預設 true：規格資料夾是否位於使用這份技能的 checkout；不是布林值時——包含 null——SHALL 拋出錯誤，SHALL NOT 靜默當成預設值）、specDir 與 toolName；內嵌引擎而沒有本機規格檔的宿主 SHALL 以 specInCheckout 為 false 渲染給自己 Agent 的技能；回傳字串內容 SHALL 與 CLI 以對等參數生成的內容一致。target 不在值域內時 SHALL 拋出錯誤，訊息 SHALL 列出 claude、codex、copilot、pi、cursor、neutral 六個合法值。

#### Scenario: 中性 tool-call 渲染
- **WHEN** 執行 skills.render('propose', { target: 'neutral', invocation: 'tool-call', specInCheckout: false })
- **THEN** 回傳字串以「呼叫 speclink 工具」措辭表述動詞、不含 /speclink- 前綴與本地規格路徑句

#### Scenario: 與 CLI 生成一致
- **WHEN** 以 target claude（不傳 specInCheckout）呼叫 skills.render('apply', …)，並與 speclink init 於本機專案生成的 .claude/skills/speclink-apply/SKILL.md 比對
- **THEN** 兩者內容一致

#### Scenario: copilot target 與 CLI 生成一致
- **WHEN** 以 target copilot（不傳 specInCheckout）呼叫 skills.render('apply', …)，並與 speclink init --tools copilot 於本機專案生成的 .github/skills/speclink-apply/SKILL.md 比對
- **THEN** 兩者內容一致，且回傳字串的技能引用為 `/speclink-` 形式、不含 `$speclink-`

#### Scenario: pi 與 cursor target 與 CLI 生成一致
- **WHEN** 以 target pi 與 target cursor（不傳 specInCheckout）呼叫 skills.render('apply', …)，並分別與 speclink init --tools pi,cursor 於本機專案生成的 .pi/skills/speclink-apply/SKILL.md、.cursor/skills/speclink-apply/SKILL.md 比對
- **THEN** 兩組內容各自一致；pi 的技能引用為 `/skill:speclink-` 形式，cursor 的技能引用為 `/speclink-` 形式，兩者都不含 `$speclink-`

#### Scenario: 未知 target 被拒
- **WHEN** 執行 skills.render('apply', { target: 'github-copilot' })
- **THEN** 呼叫拋出錯誤，訊息含 `github-copilot` 與 claude、codex、copilot、pi、cursor、neutral 六個合法值

#### Scenario: specInCheckout 為 false 的渲染

- **WHEN** 以 skills.render('archive', { target: 'neutral', invocation: 'tool-call', specInCheckout: false, specDir: 'openspec' }) 渲染
- **THEN** 回傳的字串不含 `openspec/`，交棒以 `speclink-<名稱>` 表述

#### Scenario: 省略 specInCheckout 等於本機專案

- **WHEN** 分別以省略 specInCheckout 與 specInCheckout 為 true 渲染同一支技能
- **THEN** 兩個回傳字串相同，且與 CLI 在本機專案產生的該技能內容一致

#### Scenario: 非布林的 specInCheckout 被拒

- **WHEN** 以 specInCheckout 為字串 'false'、數字 0、物件或 null 呼叫 skills.render('commit', { target: 'claude', … })
- **THEN** 每一種都拋出錯誤，沒有任何一種被當成 true 渲染


<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 渲染 API 的 worktree 軸

instructions.render(options) 的 options SHALL 涵蓋 worktree 布林軸（未給定時視為 false），用以選擇 marker 區塊是否含兩行 worktree 技能指引；回傳內容 SHALL 與 CLI 於對等 worktree 政策下生成的 marker 一致。skills.render 不受此軸影響——技能檔內容與政策無關，政策只決定該技能是否被生成。

#### Scenario: worktree 軸切換 marker 內容

- **WHEN** 以同組 target 與 store 分別呼叫 instructions.render({ worktree: true }) 與 instructions.render({ worktree: false })
- **THEN** 前者的 marker 含 apply-with-worktree 與 worktree-merge 兩行，後者不含，其餘內容逐字相同

#### Scenario: 未給定 worktree 時取預設

- **WHEN** 呼叫 instructions.render 而未給定 worktree 選項
- **THEN** 回傳內容與 worktree: false 的結果相同

<!-- @trace
source: worktree-toggle-and-guards
updated: 2026-08-05
-->

---
### Requirement: createEngine 的建構期 actor 注入

createEngine 的本機資料夾形式 SHALL 接受選填 actor 欄位（"Name <email>" 格式字串），於建構期收下並綁定於該 engine 實例；dispatch 的操作者身分解析 SHALL 為：建構期 actor 有給值（trim 後非空）一律優先，未給時回退 workspace 的 git identity。trim 後為空字串的 actor SHALL 視同未給。actor SHALL NOT 能經 dispatch 的 argv 或其他呼叫期參數傳入或覆寫——一個實例一個身分。每次呼叫帶不同身分的需求由 createHost 承擔：身分由每次呼叫給。

#### Scenario: fs 形式明給 actor 優先於 git identity

- **WHEN** 在設有 git user.name 與 user.email 的 fixture 專案，以 createEngine({ store: { type: 'fs', root }, actor: 'Alice <alice@example.com>' }) 建構並 dispatch(['new', 'change', 'demo'])
- **THEN** demo 的 metadata created_by 為 Alice <alice@example.com>，而非 git identity

#### Scenario: fs 形式未給 actor 維持現行回退

- **WHEN** 同一 fixture 專案以不帶 actor 的 createEngine fs 形式建構並 dispatch(['new', 'change', 'demo2'])
- **THEN** demo2 的 created_by 與在該專案執行 CLI speclink new change 的蓋章逐位元一致（git identity 回退不變）

#### Scenario: 呼叫期無從覆寫身分

- **WHEN** 檢視 dispatch 的輸入契約並嘗試以任意 argv 影響蓋章身分
- **THEN** dispatch 不存在 actor 參數，蓋章內容只隨建構期 actor（或其回退）改變

規格在 Server 時，操作者 SHALL 由 Server 認出的身分決定。`store.type` 是 `'remote'` 而且 actor 有給值（包含空字串）時，createEngine SHALL 在建構當下同步拋出錯誤，message 說明身分由 Server 決定，SHALL NOT 產生引擎實例。

#### Scenario: 規格在 Server 時給 actor

- **WHEN** 以 createEngine({ store: { type: 'remote', root, project: 'acme', send }, actor: 'Alice <alice@example.com>' }) 建構
- **THEN** 同步拋出錯誤，message 含 `actor` 並說明身分由 Server 決定；`send` 沒有被呼叫


<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: dispatch 的蓋章動詞

dispatch SHALL 認得 `review` 與 `verify` 的 `add-round`、`show`、`stamp`、`discard` 八個動詞，argv 沿用 CLI 詞彙（`--accept`、`--agent <tool>`、`--stdin`）。add-round 的輪次內容 SHALL 由 dispatch 的 stdin 參數帶入。

stamp 的範圍指紋與 missing 清單有兩種來源：

| argv | 來源 |
| --- | --- |
| 沒有 `--stdin` | createEngine 由專案資料夾裡的檔案算出，和 CLI 相同；範圍裡的檔案在 HEAD 的內容和工作目錄相同時，另外記下 HEAD 的 commit。host.dispatch 沒有資料夾可以算，範圍當成空的：工單的範圍有檔案時以 code refused 拒絕，message 點名那些檔案 |
| 帶 `--stdin` | stdin 參數的 JSON（`{ "scope": [{ "path", "hash" }], "missing": [], "headCommit"? }`，scope 與 missing 缺席讀作空清單） |

createEngine 的 add-round SHALL 在寫入之前檢查 finding 的檔案路徑，規則與 CLI 相同；有違規時 SHALL 以 code invalid_argv 拒絕、逐條點名，SHALL NOT 寫入工單。createEngine 的 stamp 與 discard 成功後 SHALL 清除這一站的快照，和 CLI 相同；清除失敗時寫入不復原，警告放在回傳值的 `stderr`。蓋章落下的 `reviewed_by`／`verified_by` SHALL 為該 engine 建構期綁定的 actor（未給時回退 git identity，與 created_by 同一條解析）。引擎既有的守門（任務未全完成、末輪未解必修 findings、scope ∪ missing 與工單聯集的分割）SHALL 原封傳遞，拒絕時以語義化例外呈現。

#### Scenario: review 蓋章鏈落 actor

- **WHEN** 以 actor: 'Rev <rev@example.com>' 建構引擎，對一個任務全完成的 change 依序 dispatch(['review', 'add-round', 'beta', '--stdin'], { stdin: 只含 SUGGESTION 的輪次內容 }) 與 dispatch(['review', 'stamp', 'beta', '--stdin'], { stdin: JSON.stringify({ scope: [{ path: 輪次 Scope 的檔路徑, hash: 該檔的指紋 }] }) })
- **THEN** add-round 解析為 { change: 'beta', round: 1 }；stamp 解析為 { change: 'beta' }，且 change 的 metadata 落下 reviewed_by: Rev <rev@example.com>

#### Scenario: verify 蓋章鏈落 actor

- **WHEN** 同引擎（同一 actor）對同一 change 走 verify add-round 與 verify stamp
- **THEN** metadata 落下 verified_by 為同一個 actor 值

#### Scenario: 蓋章守門的拒絕原封傳遞

- **WHEN** 對末輪帶 CRITICAL finding 的工單 dispatch(['review', 'stamp', ...]) 而不帶 --accept
- **THEN** dispatch 以 Error 拒絕，message 為引擎的語義化守門訊息，未落任何 reviewed_* 欄位

#### Scenario: 讀取與丟棄工單

- **WHEN** 對一個已有一輪審查記錄的 change 依序 dispatch(['review', 'show', 'beta']) 與 dispatch(['review', 'discard', 'beta'])
- **THEN** show 解析為與 speclink review show beta --json 內容相同的結構化物件；discard 成功後再 show，結果是沒有工單

#### Scenario: 蓋章不帶 --stdin

- **WHEN** 對一個任務全完成、已有一輪只含 SUGGESTION 的審查記錄的 change 執行 engine.dispatch(['review', 'stamp', 'beta'])，範圍裡的檔案都已經 commit
- **THEN** Promise 解析為 { change: 'beta' }；change 的 metadata 記下每個範圍檔案的指紋與 HEAD 的 commit，和 CLI 在同一個專案蓋章的結果相同

#### Scenario: 宿主的蓋章不帶 --stdin

- **WHEN** 對宿主執行 host.dispatch，argv 是 `['review', 'stamp', 'demo']`，demo 的任務全完成、工單的範圍是 src/lib.rs
- **THEN** Promise 以 Error 拒絕，code 是 refused，message 點名 src/lib.rs；metadata 與工單都沒有改動

#### Scenario: finding 的檔案路徑不在範圍內

- **WHEN** 以範圍只有 src/lib.rs、而 finding 指向 src/other.rs 的輪次內容執行 engine.dispatch(['review', 'add-round', 'beta', '--stdin'], { stdin: 該內容 })
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 點名 src/other.rs；工單沒有被建立


<!-- @trace
source: shared-checkout-runner
updated: 2026-12-26T12:46:22+08:00
-->

---
### Requirement: dispatch 的流程設定動詞

dispatch SHALL 認得 workflow-config 的全部動詞（show、set、context、rules、review 的四個、subagent-model 的三個），argv 與 stdin 沿用 CLI 的詞彙，回傳內容與 CLI 同一動詞的輸出同源。會寫入的動詞 SHALL 直接寫入規格資料夾的 config.yaml，寫入後的檔案內容 SHALL 與 CLI 在同一個專案執行同一個動詞的結果相同；帶 --dry-run 的動詞 SHALL NOT 寫入。argv 帶 --stdin 而 dispatch 沒有收到 stdin 內容時，workflow-config 的動詞 SHALL 以 code invalid_argv 拒絕，config.yaml SHALL NOT 被改動；空字串是有效的內容（清掉該值）。

engine.dispatch 真的改變 `worktree` 的寫入 SHALL 和 CLI 有相同的前後處理：

- 由開改成關、而專案還有 worktree 開著時，SHALL 以 code refused 拒絕並列出那些 worktree，config.yaml 逐位元不變。
- 寫入之後 SHALL 同步專案裡已設定工具的技能檔；回傳的 `output` 包含 CLI 印的同步結果那一行。
- 技能檔同步失敗時 SHALL 以 Error 拒絕，message 說明設定已經寫入、要重跑 `speclink update`。

審查規則或子代理模型有改變，而專案裡的技能檔比引擎舊時，回傳值 SHALL 帶 `stderr`，內容與 CLI 的警告相同。

#### Scenario: 經 dispatch 設定政策欄位

- **WHEN** 專案的 speclink/config.yaml 含 tdd: false，執行 dispatch(['workflow-config', 'set', 'tdd', 'true'])
- **THEN** config.yaml 裡 tdd 是 true；Promise 解析為成功結果

#### Scenario: dry-run 不寫入

- **WHEN** 專案的 speclink/config.yaml 含 tdd: false，執行 dispatch(['workflow-config', 'set', 'tdd', 'true', '--dry-run'])
- **THEN** Promise 解析為成功結果；config.yaml 逐位元不變

#### Scenario: 帶 --stdin 卻沒有 stdin 內容時拒絕

- **WHEN** 專案的流程設定含 rules.tasks 一條規則，執行 dispatch(['workflow-config', 'rules', 'tasks', '--stdin']) 而沒有傳 stdin
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv；流程設定沒有被改動。改傳 stdin 為空字串時成功，rules.tasks 被移除

#### Scenario: 壞的流程設定經 dispatch 拒絕

- **WHEN** 專案的 speclink/config.yaml 是無法解析的 YAML，執行 dispatch(['workflow-config', 'show'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_config

#### Scenario: 開啟 worktree 政策時同步技能

- **WHEN** 專案設定了 claude 這個工具、worktree 政策是關的，執行 engine.dispatch(['workflow-config', 'set', 'worktree', 'true'])
- **THEN** Promise 解析為成功結果；專案裡 claude 的技能多出 speclink-apply-with-worktree 與 speclink-worktree-merge，和 CLI 執行同一個動詞的結果相同

#### Scenario: 還有 worktree 開著時拒絕關閉

- **WHEN** 專案有一個進行中的 worktree，執行 engine.dispatch(['workflow-config', 'set', 'worktree', 'false'])
- **THEN** Promise 以 Error 拒絕，code 為 refused，message 列出那個 worktree 的變更名稱、分支與路徑；config.yaml 與技能檔逐位元不變


<!-- @trace
source: shared-checkout-runner
updated: 2026-12-26T12:46:22+08:00
-->

---
### Requirement: createHost 與 host.dispatch

Node SDK SHALL 匯出 createHost，它接受一個實作儲存接口三個函式的 JS 物件與選填的掛鉤集合，回傳宿主套件。儲存物件缺少任何一個函式時，createHost SHALL 同步拋出錯誤並列出缺少的函式名稱。host.dispatch SHALL 接受一個物件：身分（識別與顯示名稱）、範圍、argv 字串陣列、選填的 stdin 內容；回傳 Promise。argv 的詞彙、stdin 的規則、成功時的回傳值與失敗時的 Error 形狀（message 加 code 欄位）SHALL 和 engine.dispatch 相同，涵蓋全部有引擎命令的動詞；需要 checkout 的動詞 SHALL 以 `invalid_argv` 拒絕。身分 SHALL 由每次呼叫給，createHost SHALL NOT 接受建立期的操作者；argv 與 stdin SHALL NOT 能影響身分。身分或範圍的格式不合時 SHALL 以 `invalid_argv` 拒絕且不呼叫儲存。儲存層的失敗 SHALL 以這三個 code 呈現：版本衝突是 `revision_conflict`、暫時無法使用是 `unavailable`、其他是 `internal`。host.dispatch SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈，多個呼叫 SHALL 能同時進行。

掛鉤的 JS 形狀：beforeCommand 收到 identity、scope、command、params，以及流程設定寫入時的 changedKeys；回傳 undefined 或 `{ allow: true }` 是放行，回傳 `{ allow: false, reason }` 是拒絕；回傳值或 Promise 皆可。beforeCommand 拋出例外、Promise 被拒絕或回傳其他形狀時，這次呼叫 SHALL 以 `internal` 結束並在訊息指出是 beforeCommand，儲存 SHALL 沒有變動。afterCommit 收到 identity、scope、command、scopeVersion、events；host.dispatch 的 Promise SHALL NOT 等待它，它拋出的例外與被拒絕的 Promise SHALL NOT 影響呼叫的結果，也 SHALL NOT 成為未處理的 rejection。

#### Scenario: 經宿主套件建立與列出變更

- **WHEN** 以 JS 的記憶體儲存 createHost，以身分 `{ id: 'u_1', displayName: 'Alice' }` 在範圍 `s1` dispatch `['new', 'change', 'demo']`，再 dispatch `['list', '--json']`
- **THEN** 第二次的回傳物件含 demo，欄位名（camelCase）與 CLI 的 `speclink list --json` 一致；儲存的 commit 函式正好被呼叫一次，收到的 actor 是 `{ id: 'u_1', displayName: 'Alice' }`

#### Scenario: 結果與 engine.dispatch 相同

- **WHEN** 對內容相同的 fs 專案與 JS 記憶體儲存，分別以 engine.dispatch 與 host.dispatch 執行 `['status', '--change', 'demo', '--json']`
- **THEN** 兩個回傳物件深度相等

#### Scenario: 同一個宿主套件服務兩個身分

- **WHEN** 同一個 host 先以 Alice、再以 Bob 的身分各 dispatch 一次 `new change`
- **THEN** 兩個變更的 created_by 分別是 Alice 與 Bob 的顯示名稱

#### Scenario: 缺少函式時建立即失敗

- **WHEN** 以沒有 commit 函式的物件呼叫 createHost
- **THEN** 同步拋出錯誤，訊息列出 commit，不產生宿主套件

#### Scenario: 掛鉤拒絕時以 refused 失敗

- **WHEN** beforeCommand 對 `archive` 回傳 `{ allow: false, reason: '程式碼還沒合併' }`，dispatch `['archive', 'demo']`
- **THEN** Promise 以 Error 拒絕，code 是 `refused`，message 是「程式碼還沒合併」；儲存的 commit 沒有被呼叫

#### Scenario: 非同步的掛鉤

- **WHEN** beforeCommand 是回傳 Promise 的 async 函式，稍後才解析為放行
- **THEN** dispatch 等它解析後照常執行並成功

#### Scenario: 掛鉤拋出例外時不放行

- **WHEN** beforeCommand 拋出例外，dispatch `['new', 'change', 'demo']`
- **THEN** Promise 以 Error 拒絕，code 是 `internal`，message 含 beforeCommand；儲存的 commit 沒有被呼叫

#### Scenario: 流程設定的寫入帶 changedKeys

- **WHEN** dispatch `['workflow-config', 'set', 'tdd', 'true']`
- **THEN** beforeCommand 收到 command `workflow-config-edit` 與 changedKeys `['tdd']`

#### Scenario: afterCommit 收到事件且失敗不影響結果

- **WHEN** afterCommit 是會拋出例外的函式，dispatch `['new', 'change', 'demo']`
- **THEN** afterCommit 被呼叫一次，收到 command `new-change`、數字的 scopeVersion 與一筆 change-created 事件；dispatch 的 Promise 照常解析為成功；程序沒有出現未處理的 rejection

#### Scenario: 儲存的版本衝突

- **WHEN** 儲存的 commit 拋出 code 為 `conflict`、key 為這次提交其中一個鍵的錯誤
- **THEN** dispatch 的 Promise 以 Error 拒絕，code 是 `revision_conflict`，message 含該鍵

#### Scenario: 儲存暫時無法使用

- **WHEN** 儲存的 read 拋出 code 為 `unavailable` 的錯誤
- **THEN** dispatch 的 Promise 以 Error 拒絕，code 是 `unavailable`；commit 沒有被呼叫

#### Scenario: 需要 checkout 的動詞被拒絕

- **WHEN** dispatch `['drift', 'demo']`
- **THEN** Promise 以 Error 拒絕，code 是 `invalid_argv`；儲存沒有被呼叫

#### Scenario: 空的識別被拒絕

- **WHEN** 以 `{ id: '', displayName: 'Alice' }` 的身分 dispatch 任何動詞
- **THEN** Promise 以 Error 拒絕，code 是 `invalid_argv`；儲存沒有被呼叫

#### Scenario: 蓋章不需要額外的儲存方法

- **WHEN** 儲存只有 list、read、commit 三個函式，對一個任務全部完成、末輪沒有必修發現的變更 dispatch `['review', 'stamp', 'demo', '--stdin']` 並以 stdin 帶入 scope 的 JSON
- **THEN** 蓋章成功；commit 正好被呼叫一次，同一次提交裡含改寫後的 metadata 與工單文件的刪除

<!-- @trace
source: host-kit-agent-door
updated: 2026-11-12T09:48:03+08:00
-->

---
### Requirement: JS 版的儲存接口

宿主的 JS 儲存 SHALL 是三個函式，回傳值或 Promise 皆可，欄位一律 camelCase：

- `list(scope, prefix)` 回傳 `{ version, entries }`，entries 的每一筆是 `{ key, version, modifiedAt }`。
- `read(scope, keys)` 回傳和 keys 等長、順序相同的陣列，每一格是 `{ content, version, modifiedAt }` 或 null（文件不存在）。
- `commit(scope, commit)` 回傳提交後的範圍版本號（數字）。commit 物件含 `actor`（`{ id, displayName }`）、`command`（字串）、`at`（數字，毫秒）、`ops` 與 `events`（每筆 `{ name, payload }`）。ops 的每一筆是 `{ op: 'put', key, content, expected }` 或 `{ op: 'delete', key, expected }`；put 的 expected 是數字（預期的文件版本）或 null（必須不存在），delete 的 expected 是數字。

版本與時間 SHALL 是 0 到 9007199254740991 的整數。這三個函式的語意 SHALL 等同 store-port-contract 規定的列出、讀取、提交；領域事件 SHALL 只經 commit 的 events 交給宿主。

宿主函式拋出的錯誤 SHALL 依它的 `code` 屬性分類：commit 拋出 `code` 為 `conflict` 且 `key` 是這次提交其中一個鍵時是版本衝突，實際版本取自錯誤的 `actual`（數字或 null）；`code` 為 `unavailable` 時是暫時無法使用；其餘一律是其他失敗。SDK SHALL 匯出 StoreConflictError 與 StoreUnavailableError 兩個設好 `code` 的 Error 類別，分類 SHALL NOT 依賴 instanceof。宿主函式的回傳值不合格時——read 的陣列長度不等於鍵的數量、版本或時間不是範圍內的整數、list 回傳的鍵不合鍵的格式——SHALL 視為其他失敗，訊息 SHALL 指出是哪個函式與哪個欄位，這次命令 SHALL NOT 提交。

#### Scenario: 寫入的動詞只呼叫一次 commit 並帶事件

- **WHEN** 經 host.dispatch 執行 `['task', 'done', '1', '--change', 'demo']` 成功
- **THEN** 儲存的 commit 被呼叫正好一次；commit 物件的 command 是 `task-done`，ops 含 tasks 文件的 put，events 含一筆 name 為 task-completed 的事件

#### Scenario: 新文件的 expected 是 null

- **WHEN** 經 host.dispatch 建立一個新的變更
- **THEN** commit 物件裡該變更 metadata 的 put，expected 是 null

#### Scenario: 既有文件的 expected 是讀到的版本

- **WHEN** 儲存裡 tasks 文件的版本是 7，經 host.dispatch 勾選該文件的一個任務
- **THEN** commit 物件裡該文件的 put，expected 是 7

#### Scenario: 查詢不呼叫 commit

- **WHEN** 經 host.dispatch 執行 `['list', '--json']`
- **THEN** 儲存的 commit 沒有被呼叫

#### Scenario: read 回傳的長度不對

- **WHEN** 儲存的 read 對兩個鍵只回傳一格
- **THEN** dispatch 以 code `internal` 失敗，message 指出 read 與陣列長度；commit 沒有被呼叫

#### Scenario: 版本不是整數

- **WHEN** 儲存的 list 回傳的 version 是 1.5
- **THEN** dispatch 以 code `internal` 失敗，message 指出 list 與 version

#### Scenario: 不用錯誤類別也能回報衝突

- **WHEN** 儲存的 commit 拋出一個普通物件 `{ code: 'conflict', key, actual: 9 }`，key 是這次提交的一個鍵
- **THEN** dispatch 以 code `revision_conflict` 失敗，message 含該鍵與實際版本 9

#### Scenario: 衝突的鍵不在這次提交裡

- **WHEN** 儲存的 commit 拋出 code 為 `conflict`、key 不屬於這次提交的錯誤
- **THEN** dispatch 以 code `internal` 失敗

<!-- @trace
source: host-kit-agent-door
updated: 2026-11-12T09:48:03+08:00
-->

---
### Requirement: 合格測試隨套件提供

Node SDK SHALL 匯出 runStoreConformance，讓宿主對自己的 JS 儲存執行儲存契約的合格測試。它接受一個物件：受測的 store、每次回傳一個沒用過的範圍的 newScope、選填的 recordedEvents（回傳某個範圍已經收到的事件，每筆含 name、payload 與所屬提交的 version）；回傳 Promise，解析為 `{ passed, checks }`，checks 的每一筆是 `{ name, outcome, detail }`，outcome 是 `passed`、`failed` 或 `skipped`。檢查的項目與名稱 SHALL 和 store-port-contract 規定的合格測試相同，同一份檢查 SHALL 同時用於 Rust 實作與 JS 實作。沒有提供 recordedEvents 時，只能靠讀回事件判定的檢查（`events-with-commit`）SHALL 是 `skipped` 並在 detail 說明原因；其餘檢查 SHALL 照常執行，和 store-port-contract 對不保存事件的實作的規定相同。passed SHALL 在沒有任何一項是 `failed` 時為 true。runStoreConformance SHALL NOT 阻塞 JS 事件迴圈。

#### Scenario: 正確的 JS 儲存通過全部檢查

- **WHEN** 對一個正確實作三個函式並提供 recordedEvents 的 JS 記憶體儲存執行 runStoreConformance
- **THEN** passed 是 true；checks 有 16 筆，名稱與 Rust 的合格測試相同，全部是 `passed`

#### Scenario: 不比對版本的儲存被判定失敗

- **WHEN** 對一個 commit 忽略 expected、一律寫入的 JS 儲存執行 runStoreConformance
- **THEN** passed 是 false；`conflict-stale-version` 這一項是 `failed`，detail 說明預期被拒絕卻寫入成功

#### Scenario: 沒有 recordedEvents 時事件的檢查略過

- **WHEN** 對一個正確的 JS 儲存執行 runStoreConformance，不提供 recordedEvents
- **THEN** `events-with-commit` 是 `skipped` 且 detail 說明沒有提供 recordedEvents；其餘是 `passed`（`events-only-commit` 照樣檢查只有事件的提交會讓範圍版本前進）；passed 是 true

#### Scenario: 非同步的儲存

- **WHEN** 受測儲存的三個函式都回傳稍後才解析的 Promise
- **THEN** runStoreConformance 照常完成，並行的兩項檢查也有結果

<!-- @trace
source: host-kit-agent-door
updated: 2026-11-12T09:48:03+08:00
-->

---
### Requirement: Agent 工具定義的匯出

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


<!-- @trace
source: agent-tool-flags-and-help
updated: 2026-12-04T13:35:28+08:00
-->

---
### Requirement: host.handleRequest 與 createHost 的入口設定

createHost SHALL 另外接受三個選填的欄位：`scopes`（函式，收身分並回傳專案清單，回傳值或 Promise 皆可）、`authMethods`（登入方式的宣告）、`pushTransports`（推送事件的宣告）。`scopes` 回傳的每個專案是 `{ key, name, repos }`，每個 repo 是 `{ key, name, scope, canWrite, canWritePolicy }`，欄位一律 camelCase。Node SDK SHALL 提供 host.handleRequest：第一個參數是 `{ method, path, query, headers, body }`（headers 是字串對字串的物件，body 是位元組陣列，query 與 body 可省略），第二個參數是身分或 null；回傳 Promise，解析為 `{ status, headers, body }`，或在路徑不屬於入口時解析為 null。它的行為 SHALL 等同宿主套件的 HTTP 入口，並與 host.dispatch 共用同一個儲存與同一組掛鉤。handleRequest SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。`scopes` 拋出例外或 Promise 被拒絕時回應 SHALL 是 503。方法不是 GET、HEAD、POST、PUT、DELETE 時 SHALL 解析為狀態碼 405 的回應。handleRequest SHALL NOT 讀取 Authorization 標頭來決定身分。

#### Scenario: 用 JS 儲存服務握手與寫入

- **WHEN** 以 JS 的記憶體儲存與回傳單一專案單一 repo 的 scopes 建立 host，依序以同一個身分對 handleRequest 送出握手、建立變更 demo、列出變更
- **THEN** 三個回應的 status 都是 200，body 解析後是 Client Protocol 的對應 payload；儲存的 commit 被呼叫正好一次

#### Scenario: 身分為 null

- **WHEN** 以 null 當身分送出變更清單的請求
- **THEN** 回應的 status 是 401

#### Scenario: 不屬於入口的路徑

- **WHEN** 送出路徑為 `/healthz` 的請求
- **THEN** Promise 解析為 null

#### Scenario: 兩個門共用掛鉤

- **WHEN** beforeCommand 對 archive 回傳拒絕，分別經 host.dispatch 與 host.handleRequest 封存同一個變更
- **THEN** 前者以 code 為 refused 的 Error 拒絕，後者的回應 status 是 409 且 body 的 reason 是 refused；兩次的訊息相同

#### Scenario: scopes 是非同步函式

- **WHEN** scopes 是稍後才解析的 async 函式
- **THEN** handleRequest 等它解析後照常回應

#### Scenario: scopes 拋出例外

- **WHEN** scopes 拋出例外，送出變更清單的請求
- **THEN** 回應的 status 是 503

#### Scenario: 登入方式的宣告

- **WHEN** createHost 帶 `authMethods: { methods: ['browser'], browser: { issuer, clientId } }`，以 null 當身分請求 `/api/speclink/v1/auth-methods`
- **THEN** 回應的 status 是 200，body 含 methods 與 browser 的 issuer、clientId

#### Scenario: 不支援的方法

- **WHEN** 以 method 為 PATCH 送出請求
- **THEN** 回應的 status 是 405；儲存沒有被呼叫

<!-- @trace
source: host-kit-client-door
updated: 2026-11-12T13:00:47+08:00
-->

---
### Requirement: createHost 的技能清單

createHost SHALL 接受選填的 `skills` 欄位（字串陣列：這個宿主提供給連進來的用戶端的技能名稱）。省略時 SHALL 提供引擎的全部技能。陣列含不認得的技能名稱時 createHost SHALL 同步拋出錯誤並列出這些名稱，不產生宿主套件；空陣列時 createHost SHALL 同樣同步拋出錯誤（要提供全部技能就省略這個欄位）。host.handleRequest SHALL 依這個清單回答技能清單的請求，並在握手宣告技能版號。這個欄位 SHALL NOT 提供改寫技能文字的途徑。它 SHALL NOT 影響 skills.render 與 host.dispatch。

#### Scenario: 只提供兩支技能

- **WHEN** 以 `skills: ['discuss', 'propose']` 建立 host，經 handleRequest 送出 claude 的技能清單請求
- **THEN** 回應的 skills 只有 discuss 與 propose

#### Scenario: 省略時提供全部

- **WHEN** 不帶 skills 建立 host，送出 claude 的技能清單請求
- **THEN** 回應含引擎給 Claude 的每一支技能（worktree 的兩支依範圍的流程設定）

#### Scenario: 不認得的名稱

- **WHEN** 以 `skills: ['discuss', 'no-such-skill']` 呼叫 createHost
- **THEN** 同步拋出錯誤，訊息列出 no-such-skill

#### Scenario: 空陣列

- **WHEN** 以 `skills: []` 呼叫 createHost
- **THEN** 同步拋出錯誤，訊息說明清單是空的

#### Scenario: skills.render 不受影響

- **WHEN** 以 `skills: ['discuss']` 建立 host 之後呼叫 skills.render('archive', …)
- **THEN** 照常回傳 archive 的渲染結果

<!-- @trace
source: remote-skill-delivery
updated: 2026-11-13T14:35:20+08:00
-->

---
### Requirement: dispatch 與 handleRequest 的 fields

host.dispatch 的呼叫物件 SHALL 接受選填的 `fields`（物件，字串對字串）；host.handleRequest SHALL 接受選填的第三個參數，其 `fields` 欄位同型。兩者的行為 SHALL 等同宿主套件「呼叫入口時附上自由欄位」：只在建立變更或討論時生效、蓋過同名的值、其他命令忽略。`fields` 的任一值不是字串時，呼叫 SHALL 以 code 為 invalid_argv 的 Error（dispatch）或狀態碼 400 的回應（handleRequest）結束，儲存 SHALL 沒有變動。host.dispatch SHALL 接受自由欄位的四個動詞與兩個建立動詞的 `--field` 旗標，回傳值與 CLI 的 `--json` 相同。engine.dispatch SHALL 同樣接受這些動詞。

#### Scenario: dispatch 附上欄位建立變更

- **WHEN** 以 `host.dispatch({ identity, scope, argv: ['new', 'change', 'demo'], fields: { source: 'portal' } })` 執行
- **THEN** 儲存的 commit 被呼叫正好一次，寫入的 metadata 含 source；beforeCommand 收到的 params.fields 含 source

#### Scenario: 每次呼叫都帶也不影響其他動詞

- **WHEN** 以同樣的 fields 執行 `['list', '--json']`
- **THEN** 回傳清單，commit 沒有被呼叫

#### Scenario: handleRequest 的第三個參數

- **WHEN** 以 `handleRequest(建立變更的請求, identity, { fields: { source: 'portal' } })` 執行
- **THEN** 回應是成功；建立的變更有 source=portal

#### Scenario: 值不是字串

- **WHEN** 以 `fields: { n: 1 }` 呼叫 host.dispatch
- **THEN** Promise 以 code 為 invalid_argv 的 Error 拒絕；commit 沒有被呼叫

#### Scenario: 欄位動詞經 dispatch

- **WHEN** 執行 `host.dispatch({ …, argv: ['change', 'field', 'set', 'demo', 'ticket=PROJ-1', '--json'] })`
- **THEN** 回傳 `{ change: 'demo', fields: { ticket: 'PROJ-1' } }`


<!-- @trace
source: node-retire-legacy-store
updated: 2026-11-15T22:20:32+08:00
-->

---
### Requirement: 宿主的匯出與匯入方法

Node SDK 的宿主套件 SHALL 提供 `host.exportScope({ identity, scope })`，回傳 Promise，解析為第二版的包（`formatVersion`、`scopeVersion`、`documents`，每項 `key`、`content`、`digest`）；以及 `host.importScope({ identity, scope, bundle, mode, dryRun })`，回傳 Promise，解析為 `{ scopeVersion, documents, added, changed, removed }`：`documents` 是寫入的份數，`added`、`changed`、`removed` 是鍵的陣列，各依鍵的位元組順序排列，`documents` SHALL 等於 `added` 與 `changed` 的長度相加。`mode` 與 `dryRun` 是選填的：`mode` 是 `'create'`（預設，只寫進空的範圍）或 `'replace'`（讓範圍的內容等於包）；`dryRun` 是布林（預設 `false`），為 `true` 時只回報、不提交。兩種模式與試跑的行為依 host-kit「範圍的匯出與匯入」與「匯入的取代模式與試跑」。不帶 `mode` 與 `dryRun` 的呼叫 SHALL 與引入這兩個欄位之前寫入相同的內容，失敗的 `code` 與 `message` SHALL 逐字相同。`bundle` SHALL 可以是第一版或第二版。兩者 SHALL 經過與 host.dispatch 相同的掛鉤，並 SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。失敗時 SHALL 以帶 code 的 Error 拒絕：包不合格、取代模式的包沒有任何文件為 `invalid_argv`；建立模式的目標範圍不是空的、取代模式的範圍在匯入途中被另一方改動、掛鉤拒絕為 `refused`；儲存層的失敗沿用既有的三個 code。createHost SHALL 接受選填的 `limits.importBytes`（正整數）；不是正整數時 SHALL 同步拋出錯誤。host.handleRequest SHALL 回答匯入與匯出的路由，並套用同一個上限；經 host.handleRequest 的匯入 SHALL 一律是建立模式。

importScope SHALL 在呼叫儲存與掛鉤之前檢查新的欄位，不合格時以 `code` 為 `invalid_argv` 的 Error 拒絕：`mode` 有給但不是 `'create'` 或 `'replace'`（message SHALL 指出收到的是什麼：字串顯示原文，過長時可以截斷；其他型別的值顯示它的型別，SHALL NOT 顯示它的內容）；呼叫的物件有 `dryRun` 鍵但它的值不是布林（字串 `'false'`、數字 `0`、值是 `undefined` 的 `dryRun` 鍵都算不合格；要真的執行時不帶這個鍵）；`mode` 是 `'replace'` 而呼叫的物件有 `identity`、`scope`、`bundle`、`mode`、`dryRun` 以外的鍵（message SHALL 指出那個鍵的名稱）。最後一條只管取代模式：建立模式的呼叫帶其他的鍵時 SHALL 維持既有行為。beforeCommand 收到的 `scope-import` 參數 SHALL 是 `{ documents, bytes, mode, dryRun }`。

#### Scenario: 匯出再匯入

- **WHEN** 以 JS 的記憶體儲存建立 host，在範圍 s1 建立一個變更後 exportScope，再把結果 importScope 到範圍 s2
- **THEN** 對 s2 執行 `['list', '--json']` 得到同一個變更；s2 的 commit 被呼叫正好一次

#### Scenario: 匯入非空的範圍

- **WHEN** 對已有變更的範圍呼叫 importScope
- **THEN** Promise 以 code 為 refused 的 Error 拒絕；commit 沒有被呼叫

#### Scenario: 包不合格

- **WHEN** importScope 的 bundle 有一份文件的 digest 與內容不符
- **THEN** Promise 以 code 為 invalid_argv 的 Error 拒絕，message 含該文件的鍵

#### Scenario: 掛鉤拒絕

- **WHEN** beforeCommand 對 scope-import 回傳拒絕，呼叫 importScope
- **THEN** Promise 以 code 為 refused 的 Error 拒絕，message 是宿主的原因

#### Scenario: 上限經 handleRequest 生效

- **WHEN** 以 `limits: { importBytes: 1024 }` 建立 host，經 handleRequest 送出本文為 4096 位元組的匯入請求
- **THEN** 回應的 status 是 413

#### Scenario: 上限不是正整數

- **WHEN** 以 `limits: { importBytes: 0 }` 呼叫 createHost
- **THEN** 同步拋出錯誤

#### Scenario: 取代模式讓範圍等於包

- **WHEN** 範圍 s1 有 `specs/auth/spec.md`（舊內容）與 `discussions/d1.md`，呼叫 `host.importScope({ identity, scope: 's1', bundle, mode: 'replace' })`，bundle 有 `specs/auth/spec.md`（新內容）與 `specs/billing/spec.md`
- **THEN** Promise 解析為 `documents` 是 2、`added` 是 `['specs/billing/spec.md']`、`changed` 是 `['specs/auth/spec.md']`、`removed` 是 `['discussions/d1.md']` 的物件；s1 的 commit 被呼叫正好一次；之後 exportScope 得到的鍵正好是 bundle 的兩個鍵

#### Scenario: 試跑不呼叫 commit

- **WHEN** 對同樣的範圍與 bundle 呼叫 `host.importScope({ identity, scope: 's1', bundle, mode: 'replace', dryRun: true })`
- **THEN** Promise 解析的 `added`、`changed`、`removed` 與真的執行相同；`scopeVersion` 是呼叫前的範圍版本；commit 沒有被呼叫，afterCommit 沒有被呼叫

#### Scenario: 建立模式的回報也有三個清單

- **WHEN** 不帶 `mode`，把含兩份文件的 bundle 匯入空的範圍
- **THEN** Promise 解析的 `documents` 是 2，`added` 是那兩個鍵，`changed` 與 `removed` 都是空陣列

#### Scenario: 新欄位不合格時在呼叫儲存之前拒絕

- **WHEN** 分別以下表的呼叫執行 importScope
- **THEN** 每一個 Promise 都以 code 為 invalid_argv 的 Error 拒絕；儲存的 list、read、commit 與 beforeCommand 都沒有被呼叫

##### Example: 不合格的呼叫

| 呼叫帶的欄位 | message 指出 |
| --- | --- |
| `mode: 'Replace'` | 收到的值 `Replace` |
| `mode: 1` | 收到的型別 `number` |
| `mode: 'replace'`、`dryRun: 'false'` | `dryRun` 不是布林 |
| `mode: 'replace'`、`dryRun: 0` | `dryRun` 不是布林 |
| `mode: 'replace'`、`dryRun: undefined` | `dryRun` 不是布林 |
| `mode: 'replace'`、`dryrun: true` | 未知的鍵 `dryrun` |
| `mode: 'replace'`、`dry_run: true` | 未知的鍵 `dry_run` |

#### Scenario: 掛鉤依模式拒絕

- **WHEN** beforeCommand 在 `params.mode` 是 `replace` 且 `params.dryRun` 是 `false` 時回傳拒絕，其他情況放行；先以取代模式試跑，再以取代模式真的執行
- **THEN** 試跑成功並回報三個清單；真的執行以 code 為 refused 的 Error 拒絕，message 是宿主的原因，commit 沒有被呼叫


<!-- @trace
source: import-replace-mode
updated: 2026-11-22T10:01:56+08:00
-->

---
### Requirement: beforeCommand 的讀取函式

beforeCommand SHALL 收到第二個參數：一個物件，含函式 `read`。`read(argv)` 接受 argv 字串陣列（詞彙與 host.dispatch 相同），回傳 Promise；成功時的值 SHALL 與以同一個身分、同一個範圍呼叫 host.dispatch 執行同一個 argv 的值深度相等，失敗時 SHALL 以 Error 拒絕，Error 的形狀（message 加 code 欄位）與 host.dispatch 相同。第一個參數（identity、scope、command、params，以及流程設定寫入時的 changedKeys）SHALL 不變；只宣告一個參數的 beforeCommand SHALL 照常運作。

`read` SHALL 遵守宿主套件讀取器的規則（見 host-kit「執行前掛鉤可以用讀取器讀取」）：

- argv 不是讀取類的動詞時 SHALL 以 code `invalid_argv` 拒絕，message SHALL 指出 read 只接受讀取類的動詞並點名該動詞；儲存的三個函式 SHALL NOT 因為這次呼叫被呼叫。
- 經 `read` 執行的動詞 SHALL NOT 讓 beforeCommand 再被呼叫，SHALL NOT 呼叫 afterCommit，儲存的 commit SHALL NOT 被呼叫。
- `read` 沒有身分與範圍的參數；它 SHALL 使用這次呼叫的身分與範圍。
- `read` SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈；同一次 beforeCommand 裡 SHALL 能呼叫多次，也能同時進行。
- `read` SHALL 只在這次 beforeCommand 執行期間有效：beforeCommand 回傳的值或 Promise 完成之後再呼叫 `read`，SHALL 以 code `invalid_argv` 拒絕，儲存 SHALL NOT 被呼叫。

beforeCommand 沒有接住 `read` 的拒絕而讓它往外拋時，這次呼叫 SHALL 依既有規則以 `internal` 結束並在訊息指出是 beforeCommand。host.dispatch 與 host.handleRequest 進來的呼叫 SHALL 都給 beforeCommand 這個函式。

index.d.ts SHALL 宣告第二個參數的型別，並 SHALL 在 beforeCommand 的說明寫明：要在掛鉤裡讀資料時使用 `read`；在掛鉤裡等同一個宿主套件的 dispatch 會再問一次 beforeCommand，而且宿主的儲存自己持有鎖時會卡住。index.d.ts SHALL NOT 再宣稱在掛鉤裡等 dispatch 永遠不會完成。

#### Scenario: 用 read 讀出狀態後拒絕封存

- **WHEN** beforeCommand 是 `async (info, { read }) => { if (info.command !== 'archive') return; const shown = await read(['show', info.params.change, '--json']); if (shown.review?.state !== 'stamped') return { allow: false, reason: '還沒通過審查' } }`，變更 demo 的任務全部完成、沒有審查章，dispatch `['archive', 'demo']`
- **THEN** Promise 以 Error 拒絕，code 是 `refused`，message 是「還沒通過審查」；儲存的 commit 沒有被呼叫；beforeCommand 正好被呼叫一次

#### Scenario: read 的值與 host.dispatch 相同

- **WHEN** beforeCommand 把 `await read(['show', 'demo', '--json'])` 的值存起來並放行；之後以同一個身分與範圍直接 dispatch `['show', 'demo', '--json']`
- **THEN** 兩個物件深度相等

#### Scenario: read 拒絕會寫入的動詞

- **WHEN** beforeCommand 裡執行 `await read(['new', 'change', 'other'])` 並接住錯誤
- **THEN** 接住的 Error 的 code 是 `invalid_argv`，message 含 `new change`；儲存的 list、read、commit 都沒有因為這次呼叫被呼叫

#### Scenario: 沒有接住 read 的錯誤時以 internal 結束

- **WHEN** beforeCommand 裡執行 `await read(['show', 'ghost', '--json'])` 而沒有接住錯誤，範圍裡沒有 ghost，dispatch `['list', '--json']`
- **THEN** dispatch 的 Promise 以 Error 拒絕，code 是 `internal`，message 指出是 beforeCommand；儲存的 commit 沒有被呼叫

#### Scenario: 掛鉤結束後 read 失效

- **WHEN** beforeCommand 把 `read` 存到外面的變數並放行；dispatch 完成之後，程式呼叫那個存下來的 `read(['list', '--json'])`
- **THEN** 回傳的 Promise 以 Error 拒絕，code 是 `invalid_argv`；儲存的函式沒有因為這次呼叫被呼叫

#### Scenario: 只宣告一個參數的掛鉤照常運作

- **WHEN** beforeCommand 是 `(info) => undefined`，dispatch `['new', 'change', 'demo']`
- **THEN** 變更建立成功，結果與引入第二個參數之前相同

#### Scenario: handleRequest 進來的呼叫也有 read

- **WHEN** beforeCommand 在命令是 `archive` 時用 `read` 讀出變更沒有落地記錄並拒絕、原因「程式碼還沒落地」；用戶端經 host.handleRequest 送出封存 demo 的請求
- **THEN** 回應是拒絕，訊息是「程式碼還沒落地」；儲存的 commit 沒有被呼叫

<!-- @trace
source: hook-read-function
updated: 2026-11-18T15:33:01+08:00
-->

---
### Requirement: Agent 工具的說明指出 path 是儲存的鍵

agentTool.description SHALL 含一段給模型看的說明：動詞結果裡的 `path` 是文件在儲存裡的鍵，不是可以打開的檔案；讀文件的內容 SHALL 改用讀取的動詞，說明 SHALL 點名 `artifact cat`、`show` 與 `discuss show`。這段說明 SHALL 是英文，與 description 的其餘部分相同。agentTool 的 `name`、`inputSchema` 與動詞清單 SHALL 不因此改變。

#### Scenario: 說明提到 path 不是檔案

- **WHEN** 檢視 agentTool.description
- **THEN** 它含一句說明 `path` 是儲存的鍵而不是檔案，並點名 `artifact cat`、`show`、`discuss show` 三個讀取的動詞

#### Scenario: 其他欄位不變

- **WHEN** 比較引入本需求前後的 agentTool
- **THEN** `name` 與 `inputSchema` 深度相等；description 的動詞清單所列的動詞集合相同

<!-- @trace
source: verb-output-for-embedded
updated: 2026-11-18T21:38:05+08:00
-->

---
### Requirement: 本機引擎的 exportScope 方法

createEngine 回傳的引擎 SHALL 有方法 exportScope()：不接受參數，回傳 Promise。成功時的值 SHALL 是第 2 版的匯入包——`formatVersion` 是 2、`documents` 是陣列，每一項有 `key`（文件在儲存裡的鍵）、`content`（全文）與 `digest`（`sha256:` 加上 content 的 SHA-256 十六進位）；`documents` SHALL 依鍵的位元組順序排列，鍵 SHALL NOT 重複。值 SHALL NOT 含 `scopeVersion`：本機專案沒有範圍版本號。這個值 SHALL 能原樣交給 host.importScope 寫進一個空的範圍。

包的內容 SHALL 是這個本機專案的全部規格文件（見 workspace-migration「Bundle 組裝涵蓋本地 workspace 全集」）：進行中變更的 metadata、文件與 evidence，正式規格，進行中與已封存的討論，已封存變更的全部文件，流程設定，詞彙表，以及看板順序（一個順序鍵都沒有時不含）。把這個包匯入宿主之後，經 host.dispatch 讀到的變更、正式規格與討論 SHALL 與在原本的本機專案經 engine.dispatch 讀到的相同。

exportScope SHALL 只讀取、不寫入：本機專案的檔案 SHALL 逐位元不變。它 SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。規格資料夾存在、但裡面沒有任何規格文件時 SHALL 成功並回傳 `documents` 為空陣列的包。

失敗時 SHALL 以 Error 拒絕 Promise，SHALL NOT 回傳不完整的包：任何一個變更（進行中或已封存）的 metadata 無法解析時，message SHALL 指出是哪個檔案；變更含有引擎的文件命名規則對不上的文件時，message SHALL 指出是哪份文件；通往規格資料夾路上的資料夾、規格資料夾本身或它底下任何一個檔案或資料夾是符號連結時（舊位置的 evidence 資料夾 `.speclink/touched/` 亦同），exportScope SHALL NOT 經連結讀檔，message SHALL 以相對專案根目錄、使用正斜線的路徑指出那個項目，連結指向的內容 SHALL NOT 出現在 message 裡（見 workspace-migration「本機專案的匯出與遷移產生相同的文件集合」）。

exportScope SHALL 只讀 createEngine 的 root 底下的規格資料夾：規格資料夾名稱（來自本機專案 `.speclink.yaml` 的 `spec_dir`，或 createEngine 的 `specDir`）是絕對路徑、含 `..` 或 `.` 路徑段、或是空的時，exportScope SHALL 在讀取任何檔案之前以 Error 拒絕，`code` 是 `error`，message SHALL 以雙引號原樣指出那個名稱，SHALL NOT 含任何檔案內容。專案根目錄裡面的多層名稱（例如 `docs/specs`）SHALL 照常匯出。engine.dispatch 讀規格資料夾的方式不受這條影響。Error 的形狀（message 加 code 欄位）SHALL 與 engine.dispatch 的失敗相同。createHost 回傳的宿主 SHALL 維持既有的 exportScope（接受身分與範圍），兩者互不影響。

規格資料夾名稱的檢查與符號連結的檢查都通過之後，root 底下以規格資料夾名稱指到的位置不是規格資料夾時——不存在、不是資料夾，或資料夾裡沒有 `changes/`、`specs/`、`discussions/` 子資料夾也沒有 `config.yaml`——exportScope SHALL 以 Error 拒絕，`code` 是 `error`，message SHALL 以 `no spec folder:` 開頭並以雙引號原樣指出規格資料夾名稱，SHALL NOT 含任何檔案內容或絕對路徑，SHALL NOT 回傳任何包；本機專案的檔案 SHALL 逐位元不變。規格資料夾名稱本身不合規則時（絕對路徑、含 `..` 或 `.` 段、空的），SHALL 維持上一段的拒絕，SHALL NOT 改報這一條。這條只管 createEngine 的 exportScope：Speclink Desktop 的「遷移到 Server」SHALL 維持既有行為，沒有規格資料夾的本機資料夾仍得到空的文件集合。

#### Scenario: 匯出本機專案並匯入宿主

- **WHEN** 以 createEngine 指向一個含一個進行中變更 demo（有提案與任務）、一份正式規格 auth、一份進行中的討論 topic 的本機專案，呼叫 `await engine.exportScope()`，再把結果交給以 JS 記憶體儲存建立的宿主的 `host.importScope({ identity, scope: 's1', bundle })`
- **THEN** 匯入成功；之後 `host.dispatch` 在範圍 s1 執行 `['list', '--json']`、`['show', 'auth', '--item-type', 'spec']`、`['discuss', 'list', '--json']`，結果與在本機專案以 engine.dispatch 執行同樣的 argv 相同（清單裡只有本機才有的欄位除外）

##### Example: 匯出的包的形狀

本機專案只有一個變更 demo，它只有提案與 metadata。

| 鍵（依順序） | 內容 |
| --- | --- |
| `changes/demo/.meta.yaml` | 變更的 metadata 原文 |
| `changes/demo/proposal.md` | 提案原文 |

回傳值是 `{ "formatVersion": 2, "documents": [ … 上面兩項，各有 key、content、digest … ] }`，沒有 `scopeVersion`。

#### Scenario: 匯出不改動本機專案

- **WHEN** 記下本機專案規格資料夾每個檔案的內容與修改時間，呼叫 `await engine.exportScope()`
- **THEN** 每個檔案的內容與修改時間都沒有改變，沒有新增或刪除的檔案

#### Scenario: 壞掉的 metadata 讓整個匯出失敗

- **WHEN** 本機專案有兩個變更，其中 broken 的 metadata 無法解析，呼叫 `engine.exportScope()`
- **THEN** Promise 以 Error 拒絕，message 指出 broken 的 metadata 檔；沒有回傳任何包

#### Scenario: 規格資料夾裡的符號連結讓匯出失敗

- **WHEN** 本機專案的 `speclink/specs/leak/spec.md` 是一個連到專案外檔案的符號連結，呼叫 `engine.exportScope()`
- **THEN** Promise 以 Error 拒絕，`code` 是 `error`，message 含 `speclink/specs/leak/spec.md`、不含那個外部檔案的內容；沒有回傳任何包

#### Scenario: 規格資料夾指到專案外讓匯出失敗

- **WHEN** 本機專案的 `.speclink.yaml` 寫 `spec_dir: ../other/speclink`，那個資料夾裡有一份正式規格，呼叫 `engine.exportScope()`
- **THEN** Promise 以 Error 拒絕，`code` 是 `error`，message 含 `"../other/speclink"`、不含那份正式規格的內容；沒有回傳任何包

##### Example: 規格資料夾名稱

| 規格資料夾名稱 | 結果 |
| --- | --- |
| `../other/speclink` | 失敗，message 含 `"../other/speclink"` |
| 專案外的一個絕對路徑 | 失敗，message 含那個路徑 |
| `docs/specs` | 成功，包含 `docs/specs` 裡的文件 |

#### Scenario: 空的專案

- **WHEN** 以 createEngine 指向一個剛初始化、沒有任何變更、規格與討論的本機專案，呼叫 `await engine.exportScope()`
- **THEN** 回傳的包 `formatVersion` 是 2；`documents` 只含初始化時就存在的文件（例如流程設定），沒有的話是空陣列

#### Scenario: 已封存的變更與討論也在包裡

- **WHEN** 本機專案有一個已封存的變更與一份已封存的討論，呼叫 `await engine.exportScope()` 並匯入宿主
- **THEN** 宿主的已封存變更清單與 `discuss list --archived` 都列出它們，內容與本機相同

#### Scenario: 沒有規格資料夾的 root 讓匯出失敗

- **WHEN** 以 createEngine 指向一個沒有 `.speclink.yaml`、也沒有 `speclink/` 與 `openspec/` 的資料夾（例如後端把下載的內容放錯位置），呼叫 `engine.exportScope()`
- **THEN** Promise 以 Error 拒絕，`code` 是 `error`，message 以 `no spec folder: "speclink"` 開頭；沒有回傳任何包，資料夾裡的檔案不變

##### Example: root 底下的內容與結果

| root 底下的內容 | 結果 |
| --- | --- |
| `speclink/specs/auth/spec.md` | 成功，包含那份正式規格 |
| `speclink/` 只有一個空的 `specs/` | 成功，`documents` 是空陣列 |
| `speclink/` 只有一個 `README.md` | 失敗，message 以 `no spec folder: "speclink"` 開頭 |
| 沒有 `speclink/` | 失敗，message 以 `no spec folder: "speclink"` 開頭 |
| `.speclink.yaml` 寫 `spec_dir: docs/specs`，但沒有 `docs/specs/` | 失敗，message 以 `no spec folder: "docs/specs"` 開頭 |
| `.speclink.yaml` 寫 `spec_dir: ../other/speclink` | 失敗，message 含 `spec folder outside the project:` 與 `"../other/speclink"`，不是 `no spec folder:` |

#### Scenario: 只下載規格資料夾時以 specDir 指定名稱

- **WHEN** 後端只把 repo 的規格資料夾下載到 `<tmp>/repo/specs-folder/`（裡面有 `specs/` 與 `changes/`），以 `createEngine({ store: { type: 'fs', root: '<tmp>/repo', specDir: 'specs-folder' } })` 呼叫 `engine.exportScope()`
- **THEN** 成功，包含 `specs-folder` 裡的文件


<!-- @trace
source: show-detail-and-export-check
updated: 2026-11-19T16:02:55+08:00
-->

---
### Requirement: SDK 匯出命令名稱清單

`@speclink/engine` SHALL 匯出 `commandNames`：一個凍結的字串陣列，含引擎每一種命令的名稱，以及宿主套件自己的七個命令名稱：`scope-export`、`scope-import`、`put-board-order`（host.handleRequest 寫看板排序時用的名稱），以及 host.handleRequest 的四條讀取用的 `get-board-order`（`GET /board-order`）、`workspace-search`（`GET /search`）、`context-snapshot`（`POST /context`）與 `spec-drift`（`GET /changes/{name}/drift`），每個名稱正好一次。宿主的 beforeCommand 掛鉤與儲存的 commit 函式收到的 `command` SHALL 一定是這個陣列裡的一個名稱。陣列裡名稱的順序 SHALL NOT 是契約的一部分。`commandNames` SHALL NOT 帶命令的其他性質（例如會不會寫入）。型別定義檔 SHALL 把它宣告成唯讀的字串陣列。

#### Scenario: 匯入得到全部名稱

- **WHEN** 以 `const { commandNames } = require('@speclink/engine')` 取得清單
- **THEN** 它是 63 個字串的陣列，沒有重複；含 `new-change`、`claim-release`、`stamp-carry`、`workflow-config-edit`、`scope-export`、`scope-import`、`put-board-order`、`get-board-order`、`workspace-search`、`context-snapshot` 與 `spec-drift`

#### Scenario: 清單不能被改動

- **WHEN** 檢查 `Object.isFrozen(commandNames)`
- **THEN** 結果是 `true`

#### Scenario: 掛鉤收到的名稱都在清單裡

- **WHEN** 宿主的 beforeCommand 記下每次收到的 `command`，之後依序經 host.dispatch 執行 `new change demo`、`claim demo`、`claim demo --release`，再呼叫 host.exportScope 與 host.importScope
- **THEN** 記下的名稱依序是 `new-change`、`claim`、`claim-release`、`scope-export`、`scope-import`，每一個都在 `commandNames` 裡

#### Scenario: 看板排序的寫入也用清單裡的名稱

- **WHEN** 宿主的 beforeCommand 記下收到的 `command`，之後經 host.handleRequest 送一個合法的 `PUT /board-order`
- **THEN** 記下的名稱是 `put-board-order`，它在 `commandNames` 裡；儲存的 commit 函式收到的 `command` 也是 `put-board-order`

#### Scenario: 型別定義檔宣告了這個匯出

- **WHEN** 一支 TypeScript 檔以 `import { commandNames } from '@speclink/engine'` 匯入，並把 `commandNames` 指派給型別為 `readonly string[]` 的變數，以 `strict`、不開 `skipLibCheck` 編譯
- **THEN** 編譯沒有錯誤

#### Scenario: 入口的讀取也用清單裡的名稱

- **WHEN** 宿主的 beforeCommand 記下收到的 `command` 並一律放行，之後經 host.handleRequest 依序送 `GET /board-order`、`GET /search?q=auth`、`POST /context`、`GET /config`、`GET /archived`
- **THEN** 記下的名稱依序是 `get-board-order`、`workspace-search`、`context-snapshot`、`workflow-config-show`、`list`，每一個都在 `commandNames` 裡；儲存的 commit 函式沒有被呼叫

#### Scenario: 只放行舊名稱的掛鉤擋下新的讀取

- **WHEN** 宿主的 beforeCommand 只放行升級前的 57 個名稱、其餘回答拒絕並給原因「這個命令還沒有開放」，經 host.handleRequest 送 `GET /search?q=auth`
- **THEN** 回應是 409、reason 為 refused、訊息是「這個命令還沒有開放」


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: 匯出與匯入的失敗帶原因代碼

`engine.exportScope`、`host.exportScope` 與 `host.importScope` 三個呼叫 reject 的 Error，在失敗的原因屬於下表時 SHALL 多一個字串屬性 `reason`，值是表裡的代碼。除了下面寫明的產出流程失敗之外，Error 的 `code` 與 `message` SHALL 與引入本需求之前逐字相同。

| 呼叫 | 失敗的原因 | `code` | `reason` |
| --- | --- | --- | --- |
| `engine.exportScope` | `root` 底下沒有規格資料夾，或那個資料夾沒有規格內容 | `error` | `no_spec_folder` |
| `engine.exportScope` | 規格資料夾的名稱指到專案之外 | `error` | `spec_folder_outside_project` |
| `engine.exportScope` | 規格資料夾、通往它的資料夾、或它底下的檔案或資料夾是符號連結；舊位置的 evidence 資料夾 `.speclink/touched/` 裡有符號連結也算 | `error` | `symlink_in_spec_folder` |
| `engine.exportScope` | 規格資料夾底下有資料夾無法列出內容；舊位置的 evidence 資料夾無法列出內容也算 | `error` | `spec_folder_unreadable` |
| `engine.exportScope` | 進行中或已封存的變更的 metadata 檔無法解析 | `error` | `invalid_change_metadata` |
| `engine.exportScope` | 進行中或已封存的變更指名的產出流程不能用：找不到、定義無法載入，或有引擎列不出的檔案樣式 | `error` | `change_schema_unusable` |
| `host.importScope` | 建立模式的目標範圍已經有文件 | `refused` | `scope_not_empty` |
| `host.importScope` | 取代模式的匯入包沒有任何文件 | `invalid_argv` | `empty_bundle` |
| `host.importScope` | 取代模式在列出範圍之後、提交之前，另一方寫入或刪除了這次會寫入或刪除的鍵 | `refused` | `scope_changed` |
| `host.importScope` | 匯入包的內容超過宿主設定的大小上限 | `invalid_argv` | `bundle_too_large` |
| `host.importScope` | 匯入包裡有一份文件不合規則：鍵不合引擎的命名規則、digest 不是內容的 digest、鍵重複，或看板排序的內容超過它的大小上限 | `invalid_argv` | `invalid_bundle_document` |

這份清單 SHALL 是固定的：既有代碼的字串與意思 SHALL NOT 改變，之後新增的代碼只會加在還沒有 `reason` 的失敗上。失敗的原因不在表裡時，Error SHALL NOT 有 `reason` 屬性；這包含儲存的錯誤、beforeCommand 掛鉤的拒絕、匯出時範圍在每次嘗試都改變、匯入包的格式版本不支援或不是匯入包、以及 importScope 的 `mode` 或 `dryRun` 不合格或取代模式的呼叫帶未知的鍵。host.dispatch 與 engine.dispatch 的失敗 SHALL NOT 有 `reason` 屬性。host.handleRequest 的 HTTP 回應（`GET /export`、`POST /import`）SHALL 維持既有的狀態碼與 body。

`reason` 是 `invalid_change_metadata` 或 `change_schema_unusable` 時，Error SHALL 另有兩個字串屬性，指出是哪一個變更：`change` 是那個變更在磁碟上的資料夾名稱（已封存的變更是帶日期的名稱）；`path` 是那個變更的 metadata 檔相對於專案根目錄的路徑，使用正斜線、以規格資料夾的名稱開頭。`path` SHALL 指名實際存在的那個檔案：有 `.meta.yaml` 時是它，只有舊檔名 `.openspec.yaml` 時是舊檔名，兩個都沒有時是 `.meta.yaml` 的位置。其他失敗的 Error SHALL NOT 有 `change` 與 `path` 屬性。`change` 與 `path` SHALL NOT 含絕對路徑，SHALL NOT 含任何檔案內容。

`reason` 是 `change_schema_unusable` 時，`message` SHALL 是 `change '<變更的資料夾名稱>': ` 接上引入這個代碼之前的訊息（刻意變更：以前的訊息沒有變更名稱）。`reason` 是 `invalid_change_metadata` 時，`message` SHALL 與以前逐字相同。

#### Scenario: 沒有規格資料夾的匯出帶 no_spec_folder

- **WHEN** `root` 指向一個沒有規格資料夾的資料夾，呼叫 `createEngine({ store: { type: 'fs', root } }).exportScope()`
- **THEN** 呼叫 reject；Error 的 `code` 是 `error`、`reason` 是 `no_spec_folder`、`message` 以 `no spec folder:` 開頭

#### Scenario: 規格資料夾裡有符號連結

- **WHEN** 專案的 `speclink/specs/linked` 是一個符號連結，呼叫 engine.exportScope
- **THEN** 呼叫 reject；Error 的 `code` 是 `error`、`reason` 是 `symlink_in_spec_folder`、`message` 以 `symbolic link in the spec folder:` 開頭

#### Scenario: 匯入到已有文件的範圍

- **WHEN** 目標範圍已經有一份文件，呼叫 host.importScope 帶一份合法的匯入包
- **THEN** 呼叫 reject；Error 的 `code` 是 `refused`、`reason` 是 `scope_not_empty`、`message` 是 `import (create-new): the target scope already holds documents`；儲存的 commit 函式沒有寫入任何文件

#### Scenario: 掛鉤拒絕的匯入沒有 reason

- **WHEN** 宿主的 beforeCommand 對 `scope-import` 回傳拒絕，原因是 `not allowed`，呼叫 host.importScope
- **THEN** 呼叫 reject；Error 的 `code` 是 `refused`、`message` 是 `not allowed`，而且 `'reason' in error` 是 `false`

#### Scenario: 一般動詞的失敗沒有 reason

- **WHEN** 經 host.dispatch 執行 `['show', 'no-such-change', '--json']`
- **THEN** 呼叫 reject；Error 的 `code` 是 `not_found`，而且 `'reason' in error` 是 `false`

#### Scenario: 各種失敗對應的代碼

- **WHEN** 分別造出下表每一種失敗並呼叫對應的方法
- **THEN** Error 的 `code` 與 `reason` 如下表；「沒有」表示 Error 沒有 `reason` 屬性

##### Example: 匯出與匯入的失敗

| 呼叫 | 造出的情況 | `code` | `reason` |
| --- | --- | --- | --- |
| engine.exportScope | `store.specDir` 是 `../outside` | `error` | `spec_folder_outside_project` |
| engine.exportScope | `speclink/changes/demo` 是符號連結 | `error` | `symlink_in_spec_folder` |
| engine.exportScope | `speclink/changes/locked` 的權限是 000（非 Windows） | `error` | `spec_folder_unreadable` |
| engine.exportScope | `speclink/changes/demo/.meta.yaml` 的內容是 `: [` | `error` | `invalid_change_metadata` |
| engine.exportScope | `speclink/changes/demo/.meta.yaml` 的內容是 `schema: nope` | `error` | `change_schema_unusable` |
| engine.exportScope | 專案的 `speclink/schemas/broken/schema.yaml` 的內容是 `: [`，`speclink/changes/demo/.meta.yaml` 的內容是 `schema: broken` | `error` | `change_schema_unusable` |
| host.importScope | 匯入包內容 2,000 位元組，`limits.importBytes` 是 1,024 | `invalid_argv` | `bundle_too_large` |
| host.importScope | 一份文件的 `digest` 不是它內容的 digest | `invalid_argv` | `invalid_bundle_document` |
| host.importScope | 一份文件的鍵是 `notes/a.md` | `invalid_argv` | `invalid_bundle_document` |
| host.importScope | 匯入包的 `formatVersion` 是 99 | `invalid_argv` | 沒有 |
| host.importScope | `mode` 是 `replace`，匯入包的 `documents` 是空陣列 | `invalid_argv` | `empty_bundle` |
| host.importScope | `mode` 是 `replace`，儲存的 commit 函式對這次要更新的鍵丟出 StoreConflictError | `refused` | `scope_changed` |
| host.importScope | `mode` 是 `Replace` | `invalid_argv` | 沒有 |
| host.exportScope | 儲存的 list 函式丟出 StoreUnavailableError | `unavailable` | 沒有 |

#### Scenario: 產出流程找不到的匯出指出是哪一個變更

- **WHEN** 專案有一個已封存的變更 `2026-03-03-old-one`，它的 `speclink/changes/archive/2026-03-03-old-one/.meta.yaml` 內容是 `schema: nope`，而專案、使用者層設定目錄與內建都沒有名為 `nope` 的產出流程，呼叫 engine.exportScope
- **THEN** 呼叫 reject，沒有回傳任何包；Error 的 `code` 是 `error`、`reason` 是 `change_schema_unusable`、`change` 是 `2026-03-03-old-one`、`path` 是 `speclink/changes/archive/2026-03-03-old-one/.meta.yaml`、`message` 是 `change '2026-03-03-old-one': Schema not found: Schema 'nope' not found in project, user, or built-in locations`

#### Scenario: metadata 無法解析的匯出帶變更的位置

- **WHEN** 專案的 `speclink/changes/demo/.meta.yaml` 內容是 `: [`，呼叫 engine.exportScope
- **THEN** 呼叫 reject；Error 的 `reason` 是 `invalid_change_metadata`、`change` 是 `demo`、`path` 是 `speclink/changes/demo/.meta.yaml`；`message` 以 `invalid speclink/changes/demo/.meta.yaml:` 開頭，與引入位置屬性之前逐字相同

#### Scenario: 與變更無關的失敗沒有位置

- **WHEN** 專案的 `speclink/specs/linked` 是一個符號連結，呼叫 engine.exportScope
- **THEN** 呼叫 reject；Error 的 `reason` 是 `symlink_in_spec_folder`，而且 `'change' in error` 與 `'path' in error` 都是 `false`

##### Example: 位置屬性在哪些失敗出現

| 造出的情況 | `reason` | `change` | `path` |
| --- | --- | --- | --- |
| 進行中的變更 `demo` 的 `.meta.yaml` 是 `schema: nope` | `change_schema_unusable` | `demo` | `speclink/changes/demo/.meta.yaml` |
| 已封存的變更 `2026-03-03-old-one` 只有舊檔名 `.openspec.yaml`，內容是 `schema: nope` | `change_schema_unusable` | `2026-03-03-old-one` | `speclink/changes/archive/2026-03-03-old-one/.openspec.yaml` |
| 進行中的變更 `demo` 的 `.meta.yaml` 是 `reviewed_rounds: ''` | `invalid_change_metadata` | `demo` | `speclink/changes/demo/.meta.yaml` |
| `root` 底下沒有規格資料夾 | `no_spec_folder` | 沒有 | 沒有 |
| `host.importScope` 匯入到已有文件的範圍 | `scope_not_empty` | 沒有 | 沒有 |

#### Scenario: 取代模式的空匯入包帶 empty_bundle

- **WHEN** 範圍已經有文件，呼叫 `host.importScope({ identity, scope, bundle: { formatVersion: 2, documents: [] }, mode: 'replace' })`
- **THEN** 呼叫 reject；Error 的 `code` 是 `invalid_argv`、`reason` 是 `empty_bundle`、`message` 以 `import (replace): the bundle holds no documents` 開頭；儲存的 commit 函式沒有被呼叫

#### Scenario: 取代途中範圍被改動帶 scope_changed

- **WHEN** 以取代模式匯入，儲存的 commit 函式因為這次要更新的鍵已經被另一方改動而丟出 StoreConflictError
- **THEN** 呼叫 reject；Error 的 `code` 是 `refused`、`reason` 是 `scope_changed`、`message` 是 `import (replace): the target scope changed during the import — run it again`

#### Scenario: 建立模式的空匯入包仍然不是錯誤

- **WHEN** 不帶 `mode`，把 `documents` 是空陣列的匯入包匯入空的範圍
- **THEN** 呼叫成功，`documents` 是 0；Error 沒有產生，儲存的 commit 函式沒有被呼叫


<!-- @trace
source: import-replace-mode
updated: 2026-11-22T10:01:56+08:00
-->

---
### Requirement: 渲染 API 的宿主限制選項

skills.render 的 options SHALL 接受三個選填的鍵，讓宿主說明自己的環境：`skills`（字串陣列，宿主提供的技能名稱，不帶 `speclink-` 前綴）、`checkout`（布林，預設 true：使用這份技能的環境有沒有程式碼的 checkout 與 git 歷史）與 `gitHistory`（布林：這個環境能不能使用 git 與它的歷史；省略時與 `checkout` 的值相同，也就是 `checkout` 省略或為 true 時是 true、`checkout` 為 false 時是 false）。任何一個有作用時，回傳字串 SHALL 在 frontmatter 與既有的前言之後、技能的其餘內容之前多一段，標題是 `## Harness limits`，段落以一行 `---` 結束；段落的文字 SHALL 是英文。三個選項 SHALL 對每一個 target 與每一支技能可用。

給了 `skills` 時，這一段 SHALL 有一個項目：列出清單裡的每一支技能（以這個 target 引用技能的形式，例如 neutral 是 `speclink-discuss`；順序依 skills.list() 的順序，重複的名稱只列一次），並指示模型：清單外的技能在這裡不存在，不要載入、不要叫使用者執行；文件的步驟指到那種技能時，告訴使用者那一步由工程師在程式碼的 checkout 裡做。`checkout` 為 false 時，這一段 SHALL 有另一個項目，指示模型：這裡沒有程式碼的 checkout 與 git 歷史，跳過讀程式碼檔、搜尋程式碼與執行 git 的步驟，只用 speclink 的動詞查證事實，並在回答裡說明跳過了哪些步驟。`checkout` 不是 false 而 `gitHistory` 為 false 時，這一段 SHALL 有一個項目，指示模型：這裡有可以讀與搜尋的程式碼，但沒有 git 歷史、不能執行 git；跳過執行 git 的步驟；步驟寫了取得同一件事實的其他做法時改用那個做法；並在回答裡說明跳過了哪些步驟。這個項目 SHALL NOT 指示跳過讀程式碼檔或搜尋程式碼。`checkout` 為 false 時 SHALL NOT 有這個項目，因為沒有 checkout 的項目已經涵蓋 git；一次呼叫的這一段 SHALL 至多有這兩個項目的其中一個。技能的項目 SHALL 在其他項目之前。

`checkout` 為 false 時，`specInCheckout` 省略 SHALL 視同 false。`gitHistory` SHALL NOT 改變 `specInCheckout` 的預設。三個選項都沒有給、或沒有 `skills` 而 `checkout` 與 `gitHistory` 都不是 false 時，回傳字串 SHALL 與沒有這條需求時逐位元相同，SHALL NOT 含 `## Harness limits`。這三個選項 SHALL NOT 改變技能原稿的內文：`## Harness limits` 之後的內容 SHALL 與以相同的 target、invocation、specInCheckout、specDir、toolName 而不帶這三個選項渲染的結果相同。CLI 產生的技能檔 SHALL 不受影響。

下列情況 skills.render SHALL 同步拋出錯誤，SHALL NOT 回傳字串：`skills` 不是字串陣列；`skills` 是空陣列；`skills` 含不在 skills.list() 裡的名稱（訊息 SHALL 指出那個名稱）；`skills` 不含正在渲染的那一支技能；`checkout` 不是布林值（包含 null）；`checkout` 是 false 而 `specInCheckout` 明確是 true（訊息 SHALL 指出兩個選項互相矛盾）；`gitHistory` 不是布林值（包含 null）；`checkout` 是 false 而 `gitHistory` 明確是 true（訊息 SHALL 指出兩個選項互相矛盾）。

#### Scenario: 宣告可用的技能

- **WHEN** 執行 skills.render('propose', { target: 'neutral', invocation: 'tool-call', specInCheckout: false, skills: ['discuss', 'trace', 'propose', 'ingest', 'analyze', 'config'] })
- **THEN** 回傳字串在 `## Invocation` 段之後有 `## Harness limits` 段；段裡列出 `speclink-discuss`、`speclink-trace`、`speclink-propose`、`speclink-ingest`、`speclink-analyze`、`speclink-config` 六個名稱，沒有 `speclink-apply`；段裡有一句指示不要載入清單外的技能，也不要叫使用者執行

#### Scenario: 宣告沒有 checkout

- **WHEN** 執行 skills.render('discuss', { target: 'neutral', invocation: 'tool-call', checkout: false })
- **THEN** 回傳字串的 `## Harness limits` 段有一個項目說明沒有程式碼的 checkout 與 git 歷史，並指示跳過讀程式碼與執行 git 的步驟；其餘內容與以 specInCheckout 為 false、不帶 checkout 渲染的結果相同

#### Scenario: 兩個選項同時給

- **WHEN** 執行 skills.render('trace', { target: 'neutral', invocation: 'tool-call', checkout: false, skills: ['discuss', 'trace'] })
- **THEN** `## Harness limits` 段有兩個項目，可用技能的項目在前、沒有 checkout 的項目在後

#### Scenario: 宣告讀得到程式碼但不能用 git

- **WHEN** 執行 skills.render('trace', { target: 'neutral', invocation: 'tool-call', specInCheckout: false, gitHistory: false })
- **THEN** 回傳字串的 `## Harness limits` 段恰好有一個項目，說明可以讀與搜尋程式碼但不能執行 git，並指示跳過執行 git 的步驟；這個項目不含跳過讀程式碼檔的指示；其餘內容與不帶 gitHistory 渲染的結果相同

#### Scenario: 技能清單與 gitHistory 同時給

- **WHEN** 執行 skills.render('trace', { target: 'neutral', invocation: 'tool-call', specInCheckout: false, gitHistory: false, skills: ['discuss', 'trace'] })
- **THEN** `## Harness limits` 段有兩個項目，可用技能的項目在前、不能用 git 的項目在後

#### Scenario: 沒有 checkout 時 gitHistory 跟著是 false

- **WHEN** 分別以 { target: 'neutral', invocation: 'tool-call', checkout: false } 與同一組選項加上 gitHistory: false 渲染 discuss
- **THEN** 兩個回傳字串相同，`## Harness limits` 段只有「沒有 checkout」那一個項目，與引入 gitHistory 之前 checkout: false 的輸出逐位元相同

#### Scenario: gitHistory 為 true 時輸出不變

- **WHEN** 分別以 { target: 'neutral', invocation: 'tool-call', specInCheckout: false } 與同一組選項加上 gitHistory: true 渲染 trace
- **THEN** 兩個回傳字串相同，都不含 `## Harness limits`

#### Scenario: gitHistory 不改變 specInCheckout 的預設

- **WHEN** 分別以 { target: 'neutral', gitHistory: false } 與 { target: 'neutral', specInCheckout: true, gitHistory: false } 渲染 discuss
- **THEN** 兩個回傳字串相同

#### Scenario: 不帶新選項時輸出不變

- **WHEN** 分別以 { target: 'neutral', invocation: 'tool-call', specInCheckout: false } 與同一組選項加上 checkout: true 渲染 propose
- **THEN** 兩個回傳字串相同，與引入這兩個選項之前逐位元相同，都不含 `## Harness limits`

#### Scenario: 其他 target 也可用

- **WHEN** 執行 skills.render('propose', { target: 'claude', skills: ['propose', 'discuss'] })
- **THEN** 回傳字串有 `## Harness limits` 段，技能以 Claude 的引用形式列出；段落之後的內容與不帶 skills 的渲染相同

#### Scenario: 選項的值不合法

- **WHEN** 分別以下表的選項呼叫 skills.render('propose', { target: 'neutral', … })
- **THEN** 每一種都拋出錯誤，沒有任何一種回傳字串

##### Example: 各種不合法的值

| 選項 | 錯誤的原因 |
| --- | --- |
| `skills: 'propose'` | 不是陣列 |
| `skills: []` | 空陣列 |
| `skills: ['propose', 'aply']` | `aply` 不是技能名稱，訊息含 `aply` |
| `skills: ['discuss']` | 清單不含正在渲染的 `propose` |
| `skills: ['propose', 7]` | 有一項不是字串 |
| `checkout: 'false'` | 不是布林 |
| `checkout: null` | 不是布林 |
| `checkout: false, specInCheckout: true` | 兩個選項互相矛盾 |
| `gitHistory: 'false'` | 不是布林 |
| `gitHistory: null` | 不是布林 |
| `checkout: false, gitHistory: true` | 兩個選項互相矛盾 |


<!-- @trace
source: render-git-history-option
updated: 2026-11-24T15:22:50+08:00
-->

---
### Requirement: 渲染 API 拒絕不認得的選項鍵

skills.render 的 options 含不認得的鍵時 SHALL 同步拋出錯誤，SHALL NOT 忽略那個鍵而照常渲染。合法的鍵 SHALL 是 `target`、`invocation`、`specInCheckout`、`specDir`、`toolName`、`skills`、`checkout`、`gitHistory`。錯誤訊息 SHALL 含那個不認得的鍵，並 SHALL 列出全部合法的鍵。這是刻意的行為變更：在這條需求之前，不認得的鍵被忽略。只含合法鍵的呼叫 SHALL 不受影響。

#### Scenario: 打錯的鍵名被拒絕

- **WHEN** 執行 skills.render('propose', { target: 'neutral', skils: ['propose'] })
- **THEN** 呼叫拋出錯誤，訊息含 `skils`，並列出 `target`、`invocation`、`specInCheckout`、`specDir`、`toolName`、`skills`、`checkout`、`gitHistory`

#### Scenario: 合法的鍵照常渲染

- **WHEN** 執行 skills.render('propose', { target: 'neutral', invocation: 'tool-call', specInCheckout: false, specDir: 'speclink', toolName: 'speclink' })
- **THEN** 呼叫回傳字串，與引入這條需求之前逐位元相同


<!-- @trace
source: render-git-history-option
updated: 2026-11-24T15:22:50+08:00
-->

---
### Requirement: Agent 工具說明的動詞篩選

Node SDK SHALL 匯出函式 `agentToolDescription(options)`，回傳 `speclink` 工具的說明（字串，英文）。不帶參數、或 `options.exclude` 是空陣列時，回傳值 SHALL 等於 `agentTool.description`。`options.exclude` 是字串陣列時，每一項 SHALL 是動詞的文字，字與字之間一個空格（例如 `archive`、`review`、`discuss archive`）；說明裡的動詞清單 SHALL 不含「字序列以任何一項開頭」的末端動詞，其餘動詞的各行、它們的順序，以及清單之前的用法說明 SHALL 與 `agentTool.description` 相同。一項 SHALL 只比對完整的字：`archive` SHALL NOT 排除 `discuss archive`。全部動詞都被排除時 SHALL 回傳只有用法說明、動詞清單為空的字串。動詞清單 SHALL 由和 host.dispatch 相同的動詞定義產生。`agentTool` 的 `name`、`description`、`inputSchema` SHALL 不因這個函式改變。

下列情況 SHALL 同步拋出錯誤：`exclude` 不是字串陣列；`exclude` 的某一項比對不到清單裡的任何動詞（訊息 SHALL 指出那一項；需要 checkout 而本來就不在清單裡的動詞也算比對不到）；`options` 含 `exclude` 以外的鍵。

#### Scenario: 不帶參數等於常數的說明

- **WHEN** 執行 agentToolDescription() 與 agentToolDescription({ exclude: [] })
- **THEN** 兩個回傳值都等於 agentTool.description

#### Scenario: 排除一個頂層動詞

- **WHEN** 執行 agentToolDescription({ exclude: ['archive'] })
- **THEN** 回傳的動詞清單沒有頂層的 `archive` 那一行，仍然有 `discuss archive` 那一行；其餘各行與 agentTool.description 相同

#### Scenario: 排除一組動詞

- **WHEN** 執行 agentToolDescription({ exclude: ['review', 'verify'] })
- **THEN** 回傳的動詞清單沒有任何以 `review` 或 `verify` 開頭的動詞（`review show`、`review add-round`、`review stamp`、`review discard` 與 `verify` 的同名動詞都不在）

#### Scenario: 排除一個兩個字的動詞

- **WHEN** 執行 agentToolDescription({ exclude: ['discuss archive'] })
- **THEN** 回傳的動詞清單沒有 `discuss archive`，仍然有 `discuss list` 與頂層的 `archive`

#### Scenario: 留下的動詞都能執行

- **WHEN** 取出 agentToolDescription({ exclude: ['archive', 'review'] }) 的動詞清單
- **THEN** 清單的每一個動詞都能被 host.dispatch 解析，清單等於 agentTool.description 的動詞清單去掉被排除的那些

#### Scenario: 不合法的參數

- **WHEN** 分別執行 agentToolDescription({ exclude: 'archive' })、agentToolDescription({ exclude: ['archiv'] })、agentToolDescription({ exclude: ['drift'] }) 與 agentToolDescription({ include: ['list'] })
- **THEN** 四次都拋出錯誤；第二次的訊息含 `archiv`，第三次的訊息含 `drift`，第四次的訊息含 `include`

#### Scenario: 常數不變

- **WHEN** 比較引入這個函式前後的 agentTool
- **THEN** `name`、`description` 與 `inputSchema` 都相同

<!-- @trace
source: render-host-options-and-tool-verbs
updated: 2026-11-23T15:59:35+08:00
-->

---
### Requirement: createHost 的保留欄位前綴

createHost SHALL 接受選填的 `reservedFieldPrefixes`（字串陣列）。它的行為 SHALL 等同宿主套件「宿主保留的自由欄位鍵」：鍵以其中任何一個前綴開頭的自由欄位，只有 host.dispatch 的 `fields` 與 host.handleRequest 第三個參數的 `fields` 寫得了。argv 或 HTTP 請求要寫入或刪除這種鍵時，host.dispatch 的 Promise SHALL 以 `code` 為 `refused` 的 Error 拒絕，`message` SHALL 是 `field '<key>' is reserved by the host`；host.handleRequest SHALL 回狀態碼 409、reason 為 refused 的回應。被拒絕時儲存的 `list`、`read`、`commit` SHALL 都沒有被呼叫，beforeCommand 與 afterCommit SHALL 都沒有被呼叫。

`reservedFieldPrefixes` 不是陣列、陣列裡有不是字串的項目、或有不合自由欄位鍵規則的前綴（空字串、大寫字母、空白等）時，createHost SHALL 同步拋出錯誤，訊息 SHALL 指出 `reservedFieldPrefixes`。省略這個選項或給空陣列時，createHost、host.dispatch 與 host.handleRequest 的行為 SHALL 與沒有這條需求時相同。`reservedFieldPrefixes` SHALL 是 createHost 認得的選項名稱；型別定義檔 SHALL 把它宣告成選填的字串陣列。

#### Scenario: dispatch 拒絕請求寫保留的鍵

- **WHEN** 以 `createHost({ store, reservedFieldPrefixes: ['host.'] })` 建立 host，執行 `host.dispatch({ identity, scope, argv: ['new', 'change', 'spoof', '--field', 'host.project=p2'] })`
- **THEN** Promise 以 Error 拒絕，`code` 是 `refused`，`message` 是 `field 'host.project' is reserved by the host`；儲存的 `commit` 沒有被呼叫

#### Scenario: 宿主的 fields 寫得了保留的鍵

- **WHEN** 同一個 host 執行 `host.dispatch({ identity, scope, argv: ['new', 'change', 'ok'], fields: { 'host.project': 'p1' } })`，之後執行 `['list', '--json']`
- **THEN** 建立成功；清單裡 ok 的 `fields` 是 `{ 'host.project': 'p1' }`

#### Scenario: 設定與移除都被拒絕

- **WHEN** 同一個 host 依序執行 argv `['change', 'field', 'set', 'ok', 'host.project=p2']` 與 `['change', 'field', 'unset', 'ok', 'host.project']`
- **THEN** 兩個 Promise 都以 `code` 為 `refused` 的 Error 拒絕；ok 的 `host.project` 仍是 `p1`

#### Scenario: handleRequest 回 409

- **WHEN** 同一個 host 經 handleRequest 收到 `PUT /changes/ok/fields`，本文要把 `host.project` 設成 `p2`
- **THEN** 回應的狀態碼是 409，本文的 reason 是 refused，訊息指出 `host.project`

#### Scenario: beforeCommand 沒有被問

- **WHEN** host 另外設了記錄呼叫的 beforeCommand，執行 argv `['new', 'change', 'spoof', '--field', 'host.project=p2']`
- **THEN** Promise 以 `refused` 拒絕；beforeCommand 的呼叫次數是 0

#### Scenario: 選項的值不合法

- **WHEN** 分別以 `reservedFieldPrefixes: 'host.'`、`['host.', 7]`、`['']` 與 `['Host.']` 呼叫 createHost
- **THEN** 四次都同步拋出錯誤，訊息含 `reservedFieldPrefixes`，沒有建立 host

#### Scenario: 省略時行為不變

- **WHEN** 以沒有 `reservedFieldPrefixes` 的選項建立 host，執行 argv `['new', 'change', 'demo', '--field', 'host.project=p2']`
- **THEN** 建立成功，demo 的 `fields` 有 `host.project`

<!-- @trace
source: reserved-field-prefixes
updated: 2026-11-23T16:56:02+08:00
-->

---
### Requirement: SDK 匯出事件名稱清單與資源對照

`@speclink/engine` SHALL 匯出 `eventNames`：一個凍結的字串陣列，含引擎每一種領域事件的名稱，以及宿主套件自己的兩個事件名稱 `scope-imported`（host.importScope 與入口的匯入）與 `board-order-updated`（host.handleRequest 寫看板排序），每個名稱正好一次。宿主的 afterCommit 掛鉤與儲存的 commit 函式收到的每一筆事件的 `name` SHALL 一定是這個陣列裡的一個名稱。陣列裡名稱的順序 SHALL NOT 是契約的一部分。型別定義檔 SHALL 把它宣告成唯讀的字串陣列。

`@speclink/engine` SHALL 另外匯出函式 `eventResource(name, payload)`，回傳 `{ scope, resourceId }`：這筆事件指的資源。`scope` SHALL 是 `change`、`discussion`、`spec` 或 `unknown` 其中之一；`resourceId` SHALL 是字串。結果 SHALL 與宿主套件唯一的那張對照相同，也就是示範用 Server 推送 invalidation 時用的 scope 與 resourceId：變更的事件、兩個品質關卡的事件、沿用章的事件與落地回報歸到 `change`，resourceId 是 payload 的 `change`；`change-archived` 歸到 `spec`，resourceId 是 payload 的 `change`；討論的事件歸到 `discussion`，resourceId 是 payload 的 `slug`；其餘的名稱（包含 `scope-imported`、`board-order-updated`、`language-replaced`、`workflow-config-changed` 與不在 `eventNames` 裡的名稱）SHALL 回 `{ scope: 'unknown', resourceId: '' }`。payload 沒有對應的字串鍵時，`resourceId` SHALL 是空字串，`scope` SHALL 維持該事件的類別。`name` 不是字串時 SHALL 同步拋出錯誤；`payload` SHALL 接受任何 JSON 值。這個函式 SHALL NOT 讀取或寫入儲存。型別定義檔 SHALL 宣告它的參數與回傳型別。

#### Scenario: 匯入得到全部事件名稱

- **WHEN** 以 `const { eventNames } = require('@speclink/engine')` 取得清單
- **THEN** 它是 41 個字串的陣列，沒有重複；含 `change-created`、`stamps-carried`、`discussion-promoted`、`discussion-unlinked`、`change-provenance-changed`、`workflow-config-changed`、`scope-imported` 與 `board-order-updated`；`Object.isFrozen(eventNames)` 是 `true`

#### Scenario: 掛鉤收到的事件名稱都在清單裡

- **WHEN** 宿主的 afterCommit 記下每次收到的事件名稱，之後依序經 host.dispatch 執行 `new change add-two --from-discussion two`、`task done`、`discard add-two`，再呼叫 host.importScope 匯入另一個空的範圍，並經 host.handleRequest 送一個合法的 `PUT /board-order`
- **THEN** 記下的每一個名稱都在 `eventNames` 裡，其中有 `discussion-promoted`、`discussion-unlinked`、`scope-imported` 與 `board-order-updated`

#### Scenario: 事件對到資源

- **WHEN** 以下表的參數呼叫 eventResource
- **THEN** 回傳值如表

##### Example: 各種事件的資源

| `name` | `payload` | 回傳值 |
| --- | --- | --- |
| `change-created` | `{ change: 'add-two' }` | `{ scope: 'change', resourceId: 'add-two' }` |
| `review-round-added` | `{ change: 'add-two', round: 2 }` | `{ scope: 'change', resourceId: 'add-two' }` |
| `stamps-carried` | `{ change: 'add-two', commit: '0123abc', stations: ['review'] }` | `{ scope: 'change', resourceId: 'add-two' }` |
| `change-archived` | `{ change: 'add-two', datedName: '2026-11-22-add-two' }` | `{ scope: 'spec', resourceId: 'add-two' }` |
| `discussion-promoted` | `{ slug: 'two', change: 'add-two' }` | `{ scope: 'discussion', resourceId: 'two' }` |
| `discussion-unlinked` | `{ slug: 'two', change: 'add-two' }` | `{ scope: 'discussion', resourceId: 'two' }` |
| `change-provenance-changed` | `{ change: 'add-two' }` | `{ scope: 'change', resourceId: 'add-two' }` |
| `workflow-config-changed` | `{ keys: ['tdd'] }` | `{ scope: 'unknown', resourceId: '' }` |
| `scope-imported` | `{ documents: 3 }` | `{ scope: 'unknown', resourceId: '' }` |
| `not-an-event` | `{}` | `{ scope: 'unknown', resourceId: '' }` |
| `change-created` | `{}` | `{ scope: 'change', resourceId: '' }` |

#### Scenario: 用掛鉤收到的事件直接查資源

- **WHEN** 宿主在 afterCommit 對收到的每一筆事件呼叫 `eventResource(event.name, event.payload)`，之後經 host.dispatch 執行 `new change add-two --from-discussion two`
- **THEN** 得到的資源依序是 `{ scope: 'change', resourceId: 'add-two' }` 與 `{ scope: 'discussion', resourceId: 'two' }`

#### Scenario: name 不是字串

- **WHEN** 執行 eventResource(42, {}) 與 eventResource(undefined, {})
- **THEN** 兩次都同步拋出錯誤

#### Scenario: 型別定義檔宣告了兩個匯出

- **WHEN** 一支 TypeScript 檔匯入 `eventNames` 與 `eventResource`，把 `eventNames` 指派給型別為 `readonly string[]` 的變數，並把 `eventResource('change-created', { change: 'x' }).scope` 指派給型別為 `'change' | 'discussion' | 'spec' | 'unknown'` 的變數，以 `strict`、不開 `skipLibCheck` 編譯
- **THEN** 編譯沒有錯誤


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: beforeCommand 放行時回傳 fields

createHost 的 beforeCommand 掛鉤回傳 `{ allow: true }` 時 SHALL 接受選填的 `fields`（物件，字串對字串）。它的行為 SHALL 等同宿主套件「放行封存時附上宿主的欄位」：命令是 `archive` 時寫進被封存的變更、蓋過同名的鍵；其他命令忽略。`fields` 不是物件、或任一值不是字串時，host.dispatch 與 host.handleRequest 的 Promise SHALL 以 code 為 `internal` 的 Error 拒絕（和 beforeCommand 拋出例外時相同），訊息 SHALL 指出是 beforeCommand 的 `fields`，儲存 SHALL 沒有變動。欄位不合自由欄位的規則時 SHALL 同樣不封存：host.dispatch 的 Promise SHALL 以 code 為 `internal` 的 Error 拒絕，host.handleRequest SHALL 回狀態碼 500、reason 為 `internal` 的回應。欄位合規則、但被封存的變更容不下它們時（併入之後超過 32 個鍵、變更既有的自由欄位區塊含有讀取略過的內容）SHALL 以 `refused` 結束且不封存：host.dispatch 的 Promise SHALL 以 code 為 `refused` 的 Error 拒絕，host.handleRequest SHALL 回狀態碼 409、reason 為 `refused` 的回應，訊息 SHALL 點名這個變更。沒有 `fields`、或 `fields` 是空物件時，行為 SHALL 與既有的 `{ allow: true }` 相同。既有的三種回答（沒有回傳、`{ allow: true }`、`{ allow: false, reason }`）SHALL 維持既有的行為。套件的型別宣告 SHALL 把放行回答寫成 `{ allow: true; fields?: Record<string, string> }`。

#### Scenario: 掛鉤放行封存並回傳欄位

- **WHEN** 以 `reservedFieldPrefixes: ['host.']` 建立宿主，beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { 'host.archive-basis': 'fingerprint' } }`，對一個符合封存條件的變更 dispatch(['archive', 'add-demo'])
- **THEN** dispatch 成功；之後 dispatch(['list', '--archived', '--json']) 的這一筆 `fields` 含 `'host.archive-basis': 'fingerprint'`

#### Scenario: 值不是字串

- **WHEN** beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { n: 1 } }`
- **THEN** dispatch 以 code 為 `internal` 的 Error 拒絕，訊息指出 beforeCommand 的 `fields`；變更沒有被封存

#### Scenario: 變更容不下欄位

- **WHEN** 變更 demo 的自由欄位已經有 32 個鍵，beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { 'host.archive-basis': 'commit' } }`，dispatch(['archive', 'demo'])
- **THEN** dispatch 以 code 為 `refused` 的 Error 拒絕，訊息點名 demo；變更沒有被封存

#### Scenario: 既有的回答不變

- **WHEN** beforeCommand 分別沒有回傳、回傳 `{ allow: true }`、回傳 `{ allow: false, reason: '還沒合併' }`，各對同樣的變更 dispatch(['archive', …])
- **THEN** 前兩者封存成功且寫入的 metadata 與新增這條需求前相同；第三者以 `refused` 與原因「還沒合併」拒絕

#### Scenario: 其他命令忽略

- **WHEN** beforeCommand 對每個命令都回傳 `{ allow: true, fields: { 'host.seen': '1' } }`，dispatch(['new', 'change', 'add-x'])
- **THEN** 變更建立成功，它的自由欄位沒有 `host.seen`

<!-- @trace
source: before-command-archive-fields
updated: 2026-11-30T15:56:39+08:00
-->

---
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

<!-- @trace
source: agent-tool-flags-and-help
updated: 2026-12-04T13:35:28+08:00
-->

---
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

<!-- @trace
source: agent-tool-flags-and-help
updated: 2026-12-04T13:35:28+08:00
-->

---
### Requirement: createEngine 執行需要 checkout 的動詞

createEngine 的 dispatch SHALL 在建構時給的專案資料夾裡執行 `drift`、`review prepare`、`review carry`、`review scope`、`verify scope`，argv 的詞彙、讀寫的檔案與 CLI 在同一個資料夾執行時相同。

回傳值依下表：

| 動詞 | 成功 | CLI 以非零結束而有 `--json` 輸出時 |
| --- | --- | --- |
| `drift` | 與 CLI `--json` 相同的物件 | 沒有這種情況 |
| `review scope`、`verify scope` | 與 CLI `--json` 相同的物件，`state` 是 `resolved` | 解析為 CLI `--json` 的物件，`state` 是 `needsInput`，另帶 `failure` |
| `review carry` | 與 CLI `--json` 相同的物件，`state` 是 `unchanged` 或 `carried` | 解析為 CLI `--json` 的物件，`state` 是 `needsRecheck`，另帶 `failure` |
| `review prepare` | `{ output }`，`output` 是空字串；CLI 有警告時另帶 `stderr` | 沒有這種情況 |

- `failure` 是字串，內容等於 CLI 印到 stderr 的錯誤文字，去掉開頭的 `Error: `。`state` 是其他值時 SHALL NOT 帶 `failure`。
- 其餘的失敗 SHALL 以 Error 拒絕，message 與 CLI 相同。找不到變更時 code 是 `not_found`；git 的前置條件不成立時（不是 git checkout、commit 找不到、檔案還沒 commit、工單還開著、候選指紋對不上）code 是 `refused`。
- 同一個引擎實例同時執行 review carry 與蓋章時 SHALL 依序執行，兩者寫入的內容 SHALL 都保留。其他的寫入不排隊，不論來自同一個實例、別的實例或別的程序：它在 review carry 核對期間改了變更的 metadata 或工單時，review carry 的 code 是 `refused`（見 change-diff-scope「review carry 遇到同時的寫入」）。
- 輪次的凍結快照、起點與沿用章的寫入位置 SHALL 與 CLI 相同，所以同一個資料夾可以交替使用 CLI 與 createEngine。

#### Scenario: 凍結第一輪審查範圍

- **WHEN** 對一個已執行 review prepare、之後改了 src/lib.rs 並以 task done 記下的變更 demo 執行 engine.dispatch(['review', 'scope', 'demo'])
- **THEN** Promise 解析為物件，`state` 是 `resolved`、`paths` 是 `['src/lib.rs']`、`patch` 含那次修改；`.speclink/review-scopes/` 多出的快照與 CLI 執行時相同

#### Scenario: 範圍需要使用者決定

- **WHEN** 變更 demo 開工時 src/lib.rs 已經有還沒 commit 的修改，執行 engine.dispatch(['review', 'scope', 'demo'])
- **THEN** Promise 解析為物件，`state` 是 `needsInput`，`candidateHash` 是候選修改的指紋，`files` 列出 src/lib.rs 與它的 hunk；`failure` 等於 speclink review scope demo --json 印到 stderr 的文字去掉 `Error: `

#### Scenario: 沒有起點時沒有候選

- **WHEN** 對沒有起點的變更 demo 執行 engine.dispatch(['review', 'scope', 'demo'])
- **THEN** Promise 解析為物件，`state` 是 `needsInput`，`candidateHash` 是 null、`files` 是空陣列；`failure` 說明沒有起點與接下來的三種做法

#### Scenario: 變更名稱是路徑

- **WHEN** 專案旁邊有一個資料夾 outside，執行 engine.dispatch(['review', 'prepare', '../../../outside'])
- **THEN** Promise 以 Error 拒絕，message 是 `invalid change name: ../../../outside`；專案內外都沒有任何檔案被寫入

#### Scenario: 合併後沿用章

- **WHEN** 變更 demo 的兩站都有章，分支 rebase 到主分支之後範圍內的檔案內容不變，執行 engine.dispatch(['review', 'carry', 'demo', '--base', 主分支的 commit, '--stamped', rebase 前的 commit])
- **THEN** Promise 解析為物件，`state` 是 `unchanged`，沒有 `failure`；變更的 metadata 逐位元不變

#### Scenario: 沿用章需要重新檢查

- **WHEN** 同樣的準備，但是 rebase 時解衝突改了範圍內的 src/lib.rs，執行同一個 review carry
- **THEN** Promise 解析為物件，`state` 是 `needsRecheck`，那個檔案的狀態是 `changed`；`failure` 點名 src/lib.rs；變更的 metadata 逐位元不變

#### Scenario: 沿用章與蓋章同時執行

- **WHEN** 變更 demo 只有審查章，驗證站有未結的工單而沒有章，對同一個引擎實例同時執行 review carry 與 verify stamp
- **THEN** 兩個 Promise 都解析；變更的 metadata 同時有沿用審查章的時間與驗證章

#### Scenario: 沒有起點而變更已開工

- **WHEN** 對已開工而沒有起點的變更 demo 執行 engine.dispatch(['review', 'prepare', 'demo'])
- **THEN** Promise 解析為 `{ output: '', stderr }`，`stderr` 等於 CLI 的警告文字

#### Scenario: 資料夾不是 git checkout

- **WHEN** 專案資料夾沒有 git，執行 engine.dispatch(['review', 'carry', 'demo', '--base', 'M', '--stamped', 'S'])
- **THEN** Promise 以 Error 拒絕，code 是 `refused`，message 說明那個資料夾不是 git checkout 的根目錄；沒有任何檔案被寫入

#### Scenario: host.dispatch 仍然拒絕

- **WHEN** 對宿主執行 host.dispatch，argv 是 `['review', 'scope', 'demo']`
- **THEN** Promise 以 Error 拒絕，code 是 `invalid_argv`，message 說明這個動詞需要 checkout

<!-- @trace
source: shared-checkout-runner
updated: 2026-12-26T12:46:22+08:00
-->

---
### Requirement: createEngine 的 worktree 觀察面

專案的 worktree 政策開啟、而變更有對應的 worktree 時，createEngine 的 dispatch SHALL 和 CLI 讀寫同一份副本：

- `list` 的項目帶 `worktree`（`path` 與 `branch`），任務數、狀態與開工記錄取自 worktree 的副本。
- `show` 與 `plan` 讀 worktree 的副本。
- `change depends`、`change schema`、`change field` 寫到 worktree 的副本。
- `change landed` 寫到主資料夾的副本。

判斷 worktree 政策時 SHALL 套用 Node 程序的 `SPECLINK_WORKTREE`，和 CLI 套用自己程序的環境變數相同。沒有對應的 worktree、政策關閉、或專案資料夾本身就是 worktree 時，結果 SHALL 與沒有這項規定之前逐位元相同。

#### Scenario: list 帶 worktree 欄位

- **WHEN** 變更 demo 有一個 worktree，那份副本勾了 3 個任務而主資料夾的副本勾了 0 個，執行 engine.dispatch(['list'])
- **THEN** demo 的項目等於 speclink list --json 的項目：`completedTasks` 是 3，`worktree` 帶那個 worktree 的絕對路徑與分支

#### Scenario: 寫入落在 worktree 的副本

- **WHEN** 變更 demo 有一個 worktree，執行 engine.dispatch(['change', 'depends', 'demo', '--on', 'base'])
- **THEN** worktree 副本裡 demo 的 metadata 記下 base；主資料夾的副本逐位元不變

#### Scenario: 政策關閉時不變

- **WHEN** worktree 政策是關的而 demo 仍有一個 worktree，執行 engine.dispatch(['list'])
- **THEN** demo 的項目沒有 `worktree` 欄位，任務數取自主資料夾的副本

#### Scenario: 環境變數蓋過設定

- **WHEN** worktree 政策是關的，Node 程序的 `SPECLINK_WORKTREE` 是 `true`，demo 有一個 worktree，執行 engine.dispatch(['list'])
- **THEN** demo 的項目帶 `worktree` 欄位

<!-- @trace
source: shared-checkout-runner
updated: 2026-12-26T12:46:22+08:00
-->

---
### Requirement: createEngine 的批次封存

createEngine 的 dispatch SHALL 接受 `archive` 的多個名稱與 `--all`，封存的順序、略過的條件與寫入的檔案與 CLI 相同。

- 全部處理完時 SHALL 解析為 `{ output }`，`output` 等於 CLI `--no-color` 的 stdout；CLI 有 stderr 的提示時另帶 `stderr`。
- 某一個變更封存失敗時 SHALL 停止並以 Error 拒絕；Error SHALL 另帶字串屬性 `output`，內容是失敗之前與失敗報告的 stdout 文字，包含已封存與沒有輪到的變更名稱。CLI 在那之前印過 stderr 的提示時，Error SHALL 另帶字串屬性 `stderr`，內容是那些提示；沒有提示時 SHALL NOT 帶。已經封存的變更 SHALL NOT 復原。
- 封存前的檢查沒過的變更 SHALL 被略過，連同原因列在 `output`，不算失敗：任務沒有完成、delta 套不進現在的正式規格，或結構驗證沒過。
- 其他動詞的 Error SHALL NOT 帶 `output` 與 `stderr` 屬性。

#### Scenario: 封存全部變更

- **WHEN** 專案有任務全部完成的變更 a、b 與任務沒有完成的變更 c，執行 engine.dispatch(['archive', '--all', '-y'])
- **THEN** Promise 解析為 `{ output }`，output 說明封存 2 個、略過 c 與原因；a 與 b 移到封存資料夾，c 不動

#### Scenario: 中途失敗

- **WHEN** 依序封存 a、b、c 而 b 在寫入時失敗
- **THEN** Promise 以 Error 拒絕，Error 的 `output` 點名已封存的 a 與沒有輪到的 c；a 已在封存資料夾，b 與 c 不動

#### Scenario: 中途失敗時保留提示

- **WHEN** 依序封存 a、b，a 沒有任務證據而封存成功，b 在寫入時失敗
- **THEN** Error 的 `stderr` 等於 CLI 印出的 a 沒有任務證據的提示，不含失敗本身的那一行

<!-- @trace
source: shared-checkout-runner
updated: 2026-12-26T12:46:22+08:00
-->

---
### Requirement: createEngine 接受本機資料夾與 Server 兩種規格位置

Node SDK 的 createEngine SHALL 接受三種 `store` 形式。`root` 一律是程式碼所在的專案根目錄：

| 形式 | 規格的位置 |
| --- | --- |
| `{ type: 'fs', root, specDir? }` | `root` 底下的規格資料夾，specDir 是選填的資料夾名稱 |
| `{ type: 'remote', root, project, repo?, send }` | Server，請求交給 `send` 函式 |
| `{ type: 'remote', root, url, repo?, token }` | Server，由引擎自己連線 |

`store` 不符合這三種形式時，createEngine SHALL 在建構當下同步拋出錯誤，SHALL NOT 產生引擎實例，SHALL NOT 呼叫傳入物件的任何函式：

- `type` 不是 `'fs'` 或 `'remote'`（包含帶方法的物件）時，message SHALL 列出接受的形式，並含 `createHost` 字樣：自訂的儲存 SHALL 只能經 createHost 與三個儲存函式提供。
- `type` 是 `'remote'` 而缺少必填欄位、同時給了 `send` 與 `url`（或 `token`）、同時給了 `project` 與 `url`、欄位的型別不對、或有不認得的欄位時，message SHALL 點名那個欄位。
- `root`、`project` 或 `repo` 是空的或含控制字元，或 `project` 是 `.`、`..` 時，SHALL 視為型別不對。
- `token` 是文字時，SHALL 是非空、只含可見 ASCII 字元的文字；`store` 有 `url` 時，`repo` SHALL 只含 ASCII 字元。
- `url` SHALL 是 `http://` 或 `https://` 開頭、指到一個專案的網址，規則和 `.speclink.yaml` 的 `remote.url` 相同：帶查詢字串、`#`、使用者名稱或密碼，路徑含 `.` 或 `..` 區段、反斜線或控制字元，或專案的 key 解碼後不是單一的路徑區段時，SHALL 拋錯。引擎 SHALL 照原樣使用它，SHALL NOT 改寫：投影記下的來源要和 CLI 相同。

建構 `remote` 形式時 SHALL NOT 連線，也 SHALL NOT 呼叫 `send` 或 `token`。message SHALL NOT 含 token 的內容。

#### Scenario: fs 形式與 CLI 行為對等

- **WHEN** 以 createEngine 的 fs 形式指向某 fixture 專案，執行 await engine.dispatch(['list', '--json'])
- **THEN** 回傳物件與在同一專案執行 speclink list --json 的輸出 JSON 完全一致

#### Scenario: 傳入帶方法的物件時建構失敗

- **WHEN** 以一個帶 listChanges、readArtifact 等方法的 JS 物件當 store 呼叫 createEngine
- **THEN** 同步拋出錯誤，訊息含 `createHost`；不產生引擎實例；該物件的任何方法都沒有被呼叫

#### Scenario: fs 形式缺 root 時建構失敗

- **WHEN** 執行 createEngine({ store: { type: 'fs' } })
- **THEN** 同步拋出錯誤，訊息指出 root 必須是字串；不產生引擎實例

#### Scenario: 兩種連線方式混用

- **WHEN** 執行 createEngine({ store: { type: 'remote', root, url: 'https://acme.example.com/api/speclink/v1/projects/acme', send } })
- **THEN** 同步拋出錯誤，message 點名 `send` 與 `url`；`send` 沒有被呼叫

#### Scenario: 拼錯的欄位

- **WHEN** 執行 createEngine({ store: { type: 'remote', root, project: 'acme', repos: 'backend', send } })
- **THEN** 同步拋出錯誤，message 含 `repos`

##### Example: remote 形式的檢查

| `store`（省略 `type: 'remote'` 與 `root`） | 結果 |
| --- | --- |
| `{ project: 'acme', send }` | 成功 |
| `{ project: 'acme', repo: 'backend', send }` | 成功 |
| `{ url: 'https://acme.example.com/api/speclink/v1/projects/acme', token: 't-1' }` | 成功 |
| `{ project: 'acme' }` | 拋錯，點名 `send` |
| `{ url: 'https://acme.example.com/api/speclink/v1/projects/acme' }` | 拋錯，點名 `token` |
| `{ url: 'ftp://acme.example.com', token: 't-1' }` | 拋錯，點名 `url` |
| `{ url: 'https://acme.example.com/api/speclink/v1/projects/a%2Fb', token: 't-1' }` | 拋錯，點名 `url` |
| `{ url: 'https://acme.example.com/x/../api/speclink/v1/projects/acme', token: 't-1' }` | 拋錯，點名 `url` |
| `{ project: '..', send }` | 拋錯，點名 `project` |
| `{ project: 'acme', send, specDir: 'docs' }` | 拋錯，點名 `specDir` |

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: createEngine 經 send 連到 Server

`store` 有 `send` 時，引擎的每一個請求 SHALL 以 `send(request)` 送出，並等它的回傳值或 Promise。`request` SHALL 是 host.handleRequest 第一個參數的形狀，`send` 可以把它原樣交給 `host.handleRequest(request, identity)`：

- `method` 與 `path` 是字串；`path` SHALL 以 `/api/speclink/v1/projects/` 加上百分號編碼的 `project` 開頭；有查詢字串時另帶 `query`（不含開頭的 `?`）；
- `headers` 是名稱小寫的物件，SHALL 含 API 版本；給了 `repo` 時 SHALL 含 repo；SHALL NOT 含 `authorization`；
- 有內容時 `body` 是 `Uint8Array`，沒有內容時 SHALL NOT 帶這個鍵。

回傳值 SHALL 是 `{ status, headers, body }`，`body` 是 `Uint8Array`。

- 回傳 `null`、`undefined` 或其他形狀時（`status` 不是 100 到 599 的整數、`headers` 不是物件、`body` 不是 `Uint8Array` 或不是 UTF-8 文字），dispatch SHALL 以 Error 拒絕，code 是 `error`，message 說明 `send` 的回傳值哪裡不對。
- `send` 拋錯或 Promise 被拒絕時，dispatch SHALL 以 Error 拒絕，code 是 `unavailable`，message 含原本的訊息。
- 引擎 SHALL NOT 替 `send` 計時，SHALL NOT 重試，也 SHALL NOT 跟隨轉址。
- `send` 執行期間 SHALL NOT 佔住 JS 事件迴圈，所以 `send` 可以呼叫同一個程序裡的宿主。

argv 裡的名稱 SHALL 只代表它自己，`?`、`#`、`%` 等字元也是名稱的一部分（見 client-protocol「名稱留在自己的路徑區段」）。名稱不合格或找不到時，dispatch SHALL NOT 讀到、改到或刪掉別的對象。請求 SHALL NOT 離開 `project`；Server 前面的代理伺服器先依百分號編碼解碼路徑、再依網址或檔案路徑的規則正規化時也一樣。這種代理可能把名稱變成同一個專案裡的另一個名稱，所以這時只保證請求不離開 `project`，不保證名稱指到哪個對象。

放進請求路徑的名稱解碼後是空的、是 `.`、以 `..` 開頭，或含 `/`、`\` 或控制字元，或編碼超過五層時，dispatch SHALL 以 Error 拒絕，Server 上有這個名稱時也一樣。刪除的請求（丟棄變更、討論與工單，釋放認領，移除進行中的標記）名稱解碼後含 `#` 或 `?` 時 SHALL 同樣拒絕：代理在這兩個字元切斷路徑時，丟棄工單會變成刪除整個變更。經網址與 token 連線時，這兩段都相同。

#### Scenario: 直接呼叫同一個程序的宿主

- **WHEN** 以 `send: (request) => host.handleRequest(request, { id: 'u1', displayName: 'Alice' })` 建立引擎，執行 await engine.dispatch(['new', 'change', 'demo'])
- **THEN** Promise 解析為 `{ output }`；宿主的範圍裡有變更 demo，建立者是 Alice；宿主的執行前掛鉤收到這個身分

#### Scenario: 同時送出多個呼叫

- **WHEN** 對同一個引擎同時送出 20 個 dispatch（讀取與寫入都有），`send` 呼叫同一個程序的宿主
- **THEN** 全部在有限時間內完成；期間事件迴圈照常處理計時器

#### Scenario: send 拋錯

- **WHEN** `send` 以 `new Error('socket closed')` 拒絕，執行 engine.dispatch(['list'])
- **THEN** Promise 以 Error 拒絕，code 是 `unavailable`，message 含 `socket closed`

#### Scenario: send 回傳 null

- **WHEN** `send` 回傳 null，執行 engine.dispatch(['list'])
- **THEN** Promise 以 Error 拒絕，code 是 `error`，message 說明 `send` 的回傳值不對

#### Scenario: 名稱指到別的專案

- **WHEN** 宿主有專案 acme 與 beta，使用者兩個都能讀，引擎的 `project` 是 `acme`，beta 有變更 secret，執行 engine.dispatch(['show', '../../beta/changes/secret'])
- **THEN** Promise 以 Error 拒絕，code 是 `not_found`；`send` 收到的每一個路徑都以專案 acme 的路徑開頭，而且沒有一個含這個名稱，編碼過的也沒有

#### Scenario: 代理伺服器先解碼路徑

- **WHEN** 宿主有專案 acme 與 beta，使用者兩個都能寫，請求先經過會解碼並正規化路徑的代理，引擎的 `project` 是 `acme`，beta 有變更 secret，以 `stdin` 給 delta 執行 engine.dispatch(['new', 'artifact', 'spec', '%2e%2e/%2e%2e/%2e%2e/%2e%2e/%2e%2e/beta/changes/secret/artifacts/specs/quota', '--change', 'demo', '--stdin', '--new'])
- **THEN** Promise 以 Error 拒絕，code 是 `not_found`；代理轉送的每一個路徑都以專案 acme 的路徑開頭，beta 的文件沒有改變。`%2e%2e` 換成兩個點中間夾一個 Tab 字元時相同

#### Scenario: 代理伺服器切斷刪除的路徑

- **WHEN** 專案有變更 demo，請求先經過會解碼並正規化路徑的代理，執行 engine.dispatch(['review', 'discard', 'demo#x'])、engine.dispatch(['verify', 'discard', 'demo?x'])、engine.dispatch(['in-progress', 'remove', 'demo#x']) 與 engine.dispatch(['discard', 'demo#x', '--force'])
- **THEN** 四個 Promise 都以 Error 拒絕，code 是 `not_found`；變更 demo 還在，專案的文件沒有改變

#### Scenario: 編碼超過五層的名稱

- **WHEN** 名稱是 `A` 編碼六層的文字，執行 engine.dispatch(['status', '--change', 名稱])
- **THEN** Promise 以 Error 拒絕，code 是 `not_found`；`send` 只收到握手的請求。編碼五層時，`send` 另外收到帶著這個名稱的請求

#### Scenario: 名稱含有網址的特殊字元

- **WHEN** 專案有變更 demo，執行 engine.dispatch(['discard', 'demo#x', '--force']) 與 engine.dispatch(['status', '--change', 'demo?x'])
- **THEN** 兩個 Promise 都以 Error 拒絕，code 是 `not_found`，message 分別含 `demo#x` 與 `demo?x`；變更 demo 還在

#### Scenario: capability 的名稱含有網址的特殊字元

- **WHEN** 專案有變更 demo，以 `stdin` 給 delta，執行 engine.dispatch(['new', 'artifact', 'spec', 'c#-api', '--change', 'demo', '--stdin', '--new'])
- **THEN** 變更 demo 有 capability `c#-api` 的 delta；執行 engine.dispatch(['artifact', 'cat', 'specs/c#-api', '--change', 'demo']) 回傳同樣的內容

#### Scenario: 不合格的名稱不改變任何文件

- **WHEN** 專案有變更 demo，執行 engine.dispatch(['new', 'change', '../x'])，再以 `stdin` 給 delta 執行 engine.dispatch(['new', 'artifact', 'spec', 'a/b', '--change', 'demo', '--stdin', '--new'])
- **THEN** 兩個 Promise 都以 Error 拒絕，message 分別含 `../x` 與 `specs/a/b`；專案的文件沒有改變

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: createEngine 經網址與 token 連到 Server

`store` 有 `url` 時，引擎 SHALL 自己以 HTTP 連到那個專案，並以 `Authorization: Bearer <token>` 帶上 token。憑證的檢查與單一請求的逾時 SHALL 和 CLI 相同。SDK SHALL NOT 提供登入，SHALL NOT 保存 token，也 SHALL NOT 讀取 CLI 的登入檔、作業系統的鑰匙圈、`SPECLINK_TOKEN` 或 `SPECLINK_STORE_URL`。

`token` 是文字時 SHALL 每次都用它。`token` 是函式時：

- 每次 dispatch 開始連線時 SHALL 呼叫一次 `token({ refresh: false })`，並等它的 Promise；
- 任何一個請求得到 401 時，SHALL 呼叫 `token({ refresh: true })`，以新的 token 重送那一個請求；同一個請求 SHALL 最多重試一次，之後的請求用新的 token；
- 403 SHALL NOT 重試；
- 同時執行的 dispatch 各自呼叫這個函式，SHALL NOT 互相等待：換新會讓前一個 token 失效時，由函式自己把同時的換新合成一次；
- 函式拋錯，或回傳的不是非空、只含可見 ASCII 字元的文字時，dispatch SHALL 以 Error 拒絕，code 是 `error`，message 說明是 `token` 的問題。

`token` 是文字而得到 401 時，SHALL NOT 重試。任何 Error 的 message SHALL NOT 含 token 的內容。Server 轉址時，token SHALL NOT 送到轉址的目的地。

#### Scenario: token 過期後換新

- **WHEN** `token` 第一次回傳 `t-old`、`refresh` 是 true 時回傳 `t-new`，Server 對 `t-old` 回 401，執行 engine.dispatch(['list'])
- **THEN** Promise 解析為變更清單；`token` 被呼叫兩次；Server 收到的重試請求和原本的請求只差 `Authorization`

#### Scenario: 換新之後仍被拒絕

- **WHEN** Server 對每一個 token 都回 401，執行 engine.dispatch(['list'])
- **THEN** Promise 以 Error 拒絕，code 是 `permission_denied`；`token` 被呼叫兩次；Server 收到兩個請求；message 不含任何 token

#### Scenario: 沒有權限時不重試

- **WHEN** 使用者只有讀取權限，執行 engine.dispatch(['new', 'change', 'demo'])
- **THEN** Promise 以 Error 拒絕，code 是 `permission_denied`，message 含 Server 給的原因；建立變更的請求只送出一次

#### Scenario: 不使用這台機器上的 CLI 登入

- **WHEN** 環境變數 `SPECLINK_TOKEN` 與 `SPECLINK_STORE_URL` 指到另一台 Server，執行 engine.dispatch(['list'])
- **THEN** 請求送到 `store.url`，帶的是 `store.token`；另一台 Server 沒有收到請求

#### Scenario: Server 連不上

- **WHEN** `url` 的主機沒有在聽，執行 engine.dispatch(['list'])
- **THEN** Promise 以 Error 拒絕，code 是 `unavailable`

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: 規格在 Server 時的動詞結果

`store.type` 是 `'remote'` 時，engine.dispatch SHALL 接受連到遠端的 CLI 能執行的全部讀寫規格的動詞，包含 `drift`、`review prepare`、`review scope`、`verify scope`、`review carry` 與 `claim`。以同一個使用者的身分、對同一個 Server 與同樣內容的 checkout，結果 SHALL 和 CLI 相同：

- 有 `--json` 形式的動詞，回傳的物件等於 CLI 的 `--json` 輸出；沒有的動詞，`output` 等於 CLI 在 `--no-color` 下的 stdout，`stderr` 等於 CLI 的提示文字；
- 寫進 Server 的文件相同，寫進 checkout 的檔案相同；時間不列入比較，經 `send` 連線時投影清單少了記錄來源 Server 的那一行；
- `drift`、範圍解析與沿用章的回傳形狀（包含 `failure`）依「createEngine 執行需要 checkout 的動詞」；
- 在遠端不能用的動詞與旗標（`archive` 的 `--all` 與多個名稱、`status` 與 `instructions` 的 `--schema`），SHALL 以 Error 拒絕，code 是 `refused`，message 和 CLI 相同，SHALL NOT 送出任何請求；
- `review stamp` 與 `verify stamp` 帶 `--stdin` 時，送出的範圍指紋是 stdin 參數給的那一份，SHALL NOT 改用 checkout 算出來的。

CLI 在連線時自己印的提示（技能範本比 Server 舊、連線設定與規格資料夾同時存在）不是動詞的輸出，SHALL NOT 出現在回傳值。「createEngine 的 worktree 觀察面」「createEngine 的批次封存」「本機引擎的 exportScope 方法」只適用規格在本機資料夾時。

每次 dispatch SHALL 先完成握手再送出動詞的請求；握手失敗時 SHALL NOT 送出動詞的請求。用法錯誤與說明文字 SHALL NOT 連線。沒有給 `repo` 而專案登記了多個 repo 時，握手 SHALL 失敗，message 列出候選的 repo，並請呼叫端給 `store` 的 `repo`。專案只有一個 repo 時，之後的請求 SHALL 帶上握手確認的那一個；它的 key 不是可以放進標頭的文字時 SHALL 不帶，由 Server 自己認出唯一的那一個。

`instructions apply` 給的文件路徑 SHALL 指到 checkout 裡 `.speclink/` 工作目錄的唯讀投影，內容是這次從 Server 取得的規格。經 `send` 連線時引擎認不出對面是哪一台 Server，所以每次都 SHALL 重新下載，SHALL NOT 沿用資料夾裡既有的投影。同一個引擎同時送出的 `instructions apply` SHALL 依序同步，SHALL NOT 互相蓋掉寫到一半的投影。投影裡 SHALL NOT 有 token。

引擎 SHALL NOT 要求 `root` 有 `.speclink.yaml`，SHALL NOT 讀取它的連線設定，也 SHALL NOT 建立或修改它。它只有兩項設定會用到，都和 CLI 相同：`spec_dir`，和 `workflow-config` 的寫入要檢查或同步這個資料夾的技能檔時的工具清單。`.speclink.yaml` 存在但無法解析時，createEngine SHALL 在建構當下拋錯，message 和 `fs` 形式相同。

`root` 底下的規格資料夾，名稱 SHALL 照 CLI 的規則決定：`spec_dir`、`speclink/`、舊的 `openspec/`，都沒有時是 `speclink`。引擎 SHALL NOT 讀寫它的內容；任務證據與審查範圍 SHALL 排除它底下的檔案。

`exportScope()` SHALL 以 Error 拒絕，code 是 `refused`，message 指出改用 `host.exportScope`，SHALL NOT 送出任何請求。

#### Scenario: 和 CLI 連到同一個宿主

- **WHEN** 同一個宿主有兩個內容相同的範圍，兩個 checkout 的內容相同；一邊以 CLI 經 HTTP、一邊以 createEngine 經 `send`，以同一個使用者執行同一串動詞：建立變更、寫入提案與任務、`instructions apply --json`、`task done`、`review prepare`、`review scope --json`、`review add-round`、`review stamp`、`archive`
- **THEN** 每一個動詞的結果相同；兩個範圍的文件除了時間以外相同；兩個 checkout 的檔案相同

#### Scenario: 沒有連線檔的資料夾

- **WHEN** `root` 沒有 `.speclink.yaml`，執行 engine.dispatch(['instructions', 'apply', '--change', 'demo'])
- **THEN** 回傳的 `contextFiles` 每個路徑都讀得到檔案；`root` 仍然沒有 `.speclink.yaml`；`.gitignore` 涵蓋 `.speclink/`

#### Scenario: 連線檔指向別的地方

- **WHEN** `root` 的 `.speclink.yaml` 指向另一台 Server，資料夾裡另有 `speclink/`，執行 engine.dispatch(['new', 'change', 'demo'])
- **THEN** 變更建立在 `store` 指定的 Server；`.speclink.yaml` 與 `speclink/` 逐位元不變

#### Scenario: 本機留著別的名稱的規格資料夾

- **WHEN** `root` 的 `.speclink.yaml` 寫 `spec_dir: docs/specs`，`src/lib.rs` 與 `docs/specs/config.yaml` 都改過，執行 `task done` 與 `review scope`
- **THEN** 任務證據與審查範圍都只有 `src/lib.rs`

#### Scenario: 批次封存在遠端被拒絕

- **WHEN** 執行 engine.dispatch(['archive', '--all', '-y'])
- **THEN** Promise 以 Error 拒絕，code 是 `refused`，message 和 CLI 連遠端時相同；沒有送出任何請求

#### Scenario: 兩個宿主輪流使用同一個資料夾

- **WHEN** 兩個宿主有同樣的專案 key、同樣名稱的變更 demo 而提案內容不同，對同一個 `root` 先以第一個宿主的 `send`、再以第二個宿主的 `send` 執行 `instructions apply --change demo`
- **THEN** 第二次之後，投影裡的提案是第二個宿主的內容

#### Scenario: 同時同步同一個資料夾

- **WHEN** 對同一個引擎同時送出 8 個 `instructions apply`，各給不同的變更
- **THEN** 8 個 Promise 都解析，回傳值都沒有 `stderr`

#### Scenario: 蓋章的範圍由 stdin 給

- **WHEN** 變更 demo 任務全部完成、審查工單的範圍是 src/lib.rs，執行 engine.dispatch(['review', 'stamp', 'demo', '--stdin'], { stdin })，stdin 給的 src/lib.rs 指紋和 checkout 裡的檔案不同
- **THEN** Server 記下的指紋是 stdin 給的那一個

#### Scenario: 沒有指定 repo 而專案有多個

- **WHEN** 專案登記了 backend 與 frontend，`store` 沒有 `repo`，執行 engine.dispatch(['list'])
- **THEN** Promise 以 Error 拒絕，message 含 `backend`、`frontend` 與 `'repo'`；沒有送出讀取變更的請求

#### Scenario: 唯一的 repo 名稱不是 ASCII

- **WHEN** 專案只有一個 repo，key 是 `後端`，`store` 有 `url` 而沒有 `repo`，執行 engine.dispatch(['list'])
- **THEN** Promise 解析為變更清單

#### Scenario: 匯出

- **WHEN** 執行 engine.exportScope()
- **THEN** Promise 以 Error 拒絕，code 是 `refused`，message 含 `host.exportScope`

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: 規格在 Server 時的錯誤碼

`store.type` 是 `'remote'` 而 dispatch 失敗時，Error 的 `code` SHALL 依下表：

| 情況 | `code` |
| --- | --- |
| Server 的 reason 是 `not_found`、`invalid_config`、`refused`、`revision_conflict` | 同名的 code |
| Server 的 reason 是 `invalid_argument` | `invalid_argv` |
| Server 回 404 而沒有說明原因 | `not_found` |
| Server 回 401 或 403 | `permission_denied` |
| Server 回 500 以上，reason 是 `internal` 而且說明了原因 | `error` |
| 其他 500 以上的回應、連不上、`send` 失敗 | `unavailable` |
| Server 的 API 版本不相容 | `refused` |
| 在遠端不能用的動詞與旗標；Server 太舊、不支援這個動詞或旗標 | `refused` |
| 認不得的回應 | `error` |

`unavailable` 表示同一個呼叫晚一點可能成功，所以下面兩種 SHALL NOT 是 `unavailable`：

- Server 說明了原因的 `internal`：現在的 Server 對「建立已經存在的變更」這類輸入錯誤也這樣回，重試不會成功。message SHALL 含 Server 說明的原因。
- `workflow-config set worktree` 已經寫入、之後同步技能檔失敗：不論 Server 怎麼回，code 都是 `error`，message 說明設定已經寫入與怎麼補做。重試時值沒有改變，不會再同步。

沿用章（`review carry`）時別人先改了章，code 是 `refused`，和規格在本機資料夾時相同，不是 `revision_conflict`。

引擎自己判斷的失敗 SHALL 和規格在本機資料夾時的 code 相同：

| 情況 | `code` |
| --- | --- |
| 沒有寫變更名稱，而有多個進行中的變更 | `invalid_argv` |
| 沒有寫變更名稱，也沒有進行中的變更（`archive`、`artifact cat`、`new artifact`、`task done`、`task undone`） | `not_found` |
| `show` 沒有名稱，或 `--item-type` 不是 `change` 或 `spec` | `invalid_argv` |
| `show` 找不到那個名稱 | `not_found` |
| `artifact cat` 與 `new artifact` 的文件種類不存在 | `invalid_argv` |
| `validate` 同時給了名稱與 `--specs` | `invalid_argv` |
| `change landed` 沒有 `--commit`，而資料夾不是 git checkout | `invalid_argv` |

message SHALL 和 CLI 印到 stderr 的錯誤文字相同（去掉開頭的 `Error: `），下面七種除外：401、連不上、Server 回 500 以上而沒有說明原因、Server 說明了原因的 `internal`、API 版本不相容、沒有指定 repo 而專案有多個、不能放進請求路徑的名稱（例如 `../x`）。這七種的 message SHALL 指向 createEngine 的 `token`、`url`、`send`、`repo` 或套件的版本，或帶出 Server 說明的原因，或說明名稱不能用的部分；SHALL NOT 叫使用者執行 `speclink auth login`、修改 `.speclink.yaml` 或升級 CLI。Server 的憑證被拒絕時，以及 Server 自己以 `refused` 拒絕版本時，message 已經說明原因與兩邊的版本，SHALL 和 CLI 相同。

規格在本機資料夾時，`permission_denied`、`revision_conflict` 與 `unavailable` SHALL NOT 出現。

#### Scenario: 別人先改了同一份文件

- **WHEN** 引擎讀了流程設定之後、寫回之前，另一個人改了它
- **THEN** Promise 以 Error 拒絕，code 是 `revision_conflict`；Server 上是另一個人的版本

#### Scenario: 找不到變更

- **WHEN** 執行 engine.dispatch(['status', '--change', 'missing'])
- **THEN** Promise 以 Error 拒絕，code 是 `not_found`，message 和 CLI 相同

#### Scenario: 引擎自己判斷的失敗和本機同碼

- **WHEN** 專案有變更 a 與 b，分別對規格在本機資料夾與規格在 Server 的引擎執行 engine.dispatch(['status']) 與 engine.dispatch(['show', 'missing'])
- **THEN** 兩個引擎的 code 相同，依序是 `invalid_argv` 與 `not_found`；message 也相同

#### Scenario: Server 以 internal 說明原因

- **WHEN** 專案已經有變更 demo，Server 對建立它的請求回 500，reason 是 `internal`、message 是 `Change 'demo' already exists.`，執行 engine.dispatch(['new', 'change', 'demo'])
- **THEN** Promise 以 Error 拒絕，code 是 `error`，message 含 `Change 'demo' already exists.`

#### Scenario: 登入失效的訊息

- **WHEN** 以文字的 token 連線而 Server 回 401
- **THEN** message 含 `token`，不含 `speclink auth login`

<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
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

<!-- @trace
source: engine-skills-and-tool-text
updated: 2026-12-26T19:03:29+08:00
-->

---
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

<!-- @trace
source: engine-skills-and-tool-text
updated: 2026-12-26T19:03:29+08:00
-->

---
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

<!-- @trace
source: engine-skills-and-tool-text
updated: 2026-12-26T19:03:29+08:00
-->