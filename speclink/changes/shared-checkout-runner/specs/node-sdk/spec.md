## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: dispatch 的輸入輸出契約

<!-- BEFORE: engine.dispatch 只接受有引擎命令的動詞；drift、review prepare、review carry、review scope、verify scope 與帶 --skill 的 instructions 都以 invalid_argv 拒絕。 -->
<!-- REMOVED-SCENARIO: 需要 checkout 的動詞仍被拒絕 -->
<!-- REMOVED-SCENARIO: dispatch 拒絕 review carry -->

engine.dispatch SHALL 接受 argv 字串陣列（與 CLI 動詞詞彙一對一）與選填第二參數（stdin 內容），回傳 Promise；成功時解析為與 CLI --json 對齊的結構化物件（無 --json 形式的動詞回傳含 output 字串的物件）；失敗時以 Error 拒絕——message 為與 CLI 相同的語義化訊息並附 code 欄位。dispatch SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。

engine.dispatch SHALL 由與 CLI 共用的執行程式執行（見 command-runtime「有 checkout 時執行動詞的程式只有一份」）：argv 詞彙、回傳形狀與既有錯誤碼值域維持不變；對相同 workspace 狀態，dispatch 的成功結果與錯誤 SHALL 與 CLI 對應動詞語意一致，錯誤碼 SHALL 出自命令層的封閉註冊表（含 invalid_config 與 refused）。規格資料夾的流程設定檔存在但無法解析時，讀取政策的 dispatch 呼叫 SHALL 以 Error 拒絕且 code 為 invalid_config，SHALL NOT 以預設政策繼續執行。

dispatch 的 argv SHALL 由與 CLI 共用的同一份動詞解析處理：CLI 接受的寫法（含 `--name=value` 與 CLI 有的短旗標）dispatch SHALL 同樣接受；CLI 不接受的旗標與多出來的位置參數，dispatch SHALL 以 Error 拒絕、code 為 invalid_argv、message 為與 CLI 相同的解析錯誤文字（不含 ANSI 色碼），SHALL NOT 靜默忽略。argv 帶 `--json` 時，回傳的結構化物件與不帶時相同。argv 要求說明文字（例如 `--help`）時 SHALL NOT 以 Error 拒絕；它的結果見「dispatch 的說明文字請求」。

engine.dispatch SHALL 接受 CLI 在本機專案能執行的全部讀寫規格的動詞，包含需要 checkout 的動詞（見「createEngine 執行需要 checkout 的動詞」）。帶 --skill 的 instructions SHALL 以 Error 拒絕、code 為 invalid_argv、message 說明原因。dispatch 的回傳內容 SHALL 由與 CLI 共用的同一份輸出定義產生：有 --json 形式的動詞回傳與 CLI --json 內容相同的結構化物件；沒有 --json 形式的動詞回傳 { output }，output 與 CLI 在 --no-color 下的 stdout 相同。status、analyze、instructions、drift 沒有給變更名稱、而且專案沒有任何變更時，engine.dispatch 與 CLI 一樣只有一行提示，回傳 { output }，output 與 CLI 的 stdout 相同；host.dispatch 只有 status 這樣回傳，analyze 與 instructions 以 code not_found 拒絕。CLI 由 git 補上的值（change landed 沒帶 --commit 時的 HEAD、in-progress add 記下的分支），engine.dispatch SHALL 同樣由專案資料夾的 git 補上。claim SHALL 與 CLI 在本機專案的行為相同：以 Error 拒絕，message 含 CLI 對本機專案的拒絕文字 `claim requires a remote store`。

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

#### Scenario: 帶 --skill 的 instructions 被拒絕

- **WHEN** 執行 engine.dispatch(['instructions', '--skill', 'review'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 說明這個動詞印的是內建的技能文字

#### Scenario: 需要 checkout 的動詞可以執行

- **WHEN** 對含變更 demo 的本機專案執行 engine.dispatch(['drift', 'demo'])
- **THEN** Promise 解析為與 speclink drift demo --json 內容相同的結構化物件

#### Scenario: 沒有任何變更時的提示

- **WHEN** 對沒有任何變更的本機專案，分別執行 engine.dispatch(['status'])、engine.dispatch(['analyze'])、engine.dispatch(['instructions', 'proposal'])、engine.dispatch(['drift'])
- **THEN** 每一個都解析為 { output }，output 與 CLI 執行同一個動詞的 stdout 相同；Promise 不以 Error 拒絕

#### Scenario: 落地的 commit 取自 HEAD

- **WHEN** 專案資料夾是 git checkout，執行 engine.dispatch(['change', 'landed', 'demo'])
- **THEN** demo 的 metadata 記下 HEAD 的完整 commit，和 CLI 不帶 --commit 執行時相同

### Requirement: dispatch 的蓋章動詞

<!-- BEFORE: stamp 的範圍指紋只能由 --stdin 帶入；add-round 不檢查 finding 的檔案路徑；review prepare 以 invalid_argv 拒絕。 -->
<!-- REMOVED-SCENARIO: 未支援的子動詞明確拒絕 -->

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

### Requirement: dispatch 的流程設定動詞

<!-- BEFORE: 寫入動詞只寫 config.yaml：不檢查進行中的 worktree，也不同步技能檔。 -->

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
