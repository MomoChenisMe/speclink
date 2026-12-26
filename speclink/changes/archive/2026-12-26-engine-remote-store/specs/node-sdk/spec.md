## REMOVED Requirements

### Requirement: createEngine 只接受本機資料夾

**Reason**: 規格放在 Server 而程式碼在本機的宿主，需要在程式碼旁邊執行動詞；createEngine 現在也可以連到 Server。

**Migration**: 改看「createEngine 接受本機資料夾與 Server 兩種規格位置」。既有的 `{ type: 'fs', root, specDir? }` 形式不需要修改；自訂的儲存照舊只能經 createHost 提供。

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: createEngine 的建構期 actor 注入

<!-- BEFORE: 原本 createEngine 只有本機資料夾一種形式；現在 actor 的注入只適用本機資料夾，規格在 Server 時給 actor 就拋錯。 -->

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

### Requirement: dispatch 的輸入輸出契約

<!-- BEFORE: 「與 CLI 對應動詞語意一致」沒有寫明比較基準，claim 的拒絕也沒有限定在本機資料夾；現在加上規格在 Server 時的比較基準與錯誤碼的指引。其餘文字與情境照正式規格。 -->

engine.dispatch SHALL 接受 argv 字串陣列（與 CLI 動詞詞彙一對一）與選填第二參數（stdin 內容），回傳 Promise；成功時解析為與 CLI --json 對齊的結構化物件（無 --json 形式的動詞回傳含 output 字串的物件）；失敗時以 Error 拒絕——message 為與 CLI 相同的語義化訊息並附 code 欄位。dispatch SHALL 於背景工作執行，SHALL NOT 阻塞 JS 事件迴圈。

engine.dispatch SHALL 由與 CLI 共用的執行程式執行（見 command-runtime「有 checkout 時執行動詞的程式只有一份」）：argv 詞彙、回傳形狀與既有錯誤碼值域維持不變；對相同 workspace 狀態，dispatch 的成功結果與錯誤 SHALL 與 CLI 對應動詞語意一致——規格在本機資料夾時與 CLI 的本機專案比，規格在 Server 時與連到同一個 Server 的 CLI 比；錯誤碼 SHALL 出自命令層的封閉註冊表（含 invalid_config 與 refused），規格在 Server 時另有「規格在 Server 時的錯誤碼」列出的三個值。規格資料夾的流程設定檔存在但無法解析時，讀取政策的 dispatch 呼叫 SHALL 以 Error 拒絕且 code 為 invalid_config，SHALL NOT 以預設政策繼續執行。

dispatch 的 argv SHALL 由與 CLI 共用的同一份動詞解析處理：CLI 接受的寫法（含 `--name=value` 與 CLI 有的短旗標）dispatch SHALL 同樣接受；CLI 不接受的旗標與多出來的位置參數，dispatch SHALL 以 Error 拒絕、code 為 invalid_argv、message 為與 CLI 相同的解析錯誤文字（不含 ANSI 色碼），SHALL NOT 靜默忽略。argv 帶 `--json` 時，回傳的結構化物件與不帶時相同。argv 要求說明文字（例如 `--help`）時 SHALL NOT 以 Error 拒絕；它的結果見「dispatch 的說明文字請求」。

engine.dispatch SHALL 接受 CLI 在本機專案能執行的全部讀寫規格的動詞，包含需要 checkout 的動詞（見「createEngine 執行需要 checkout 的動詞」）。帶 --skill 的 instructions SHALL 以 Error 拒絕、code 為 invalid_argv、message 說明原因。dispatch 的回傳內容 SHALL 由與 CLI 共用的同一份輸出定義產生：有 --json 形式的動詞回傳與 CLI --json 內容相同的結構化物件；沒有 --json 形式的動詞回傳 { output }，output 與 CLI 在 --no-color 下的 stdout 相同。status、analyze、instructions、drift 沒有給變更名稱、而且專案沒有任何變更時，engine.dispatch 與 CLI 一樣只有一行提示，回傳 { output }，output 與 CLI 的 stdout 相同；host.dispatch 只有 status 這樣回傳，analyze 與 instructions 以 code not_found 拒絕。CLI 由 git 補上的值（change landed 沒帶 --commit 時的 HEAD、in-progress add 記下的分支），engine.dispatch SHALL 同樣由專案資料夾的 git 補上。規格在本機資料夾時，claim SHALL 與 CLI 在本機專案的行為相同：以 Error 拒絕，message 含 CLI 對本機專案的拒絕文字 `claim requires a remote store`。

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
