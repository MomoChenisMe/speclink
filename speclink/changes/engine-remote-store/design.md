## Context

變更 shared-checkout-runner 之後，「有 checkout 時執行一個動詞」只有一個進入點。它收四樣東西：checkout、規格的位置（本機資料夾，或一個已完成握手的 Server 連線）、動詞、輸出的接收函式。CLI 兩種規格位置都用；`createEngine` 只給本機資料夾。變更 remote-checkout-parity 與 remote-stale-stamp-guard 補齊了規格在 Server 時的檢查。所以這一刀不寫動詞的行為，只做兩件事：讓 `createEngine` 能建出「一個已握手的連線」，以及把失敗分類給 JavaScript。

連線的程式在 speclink-remote。它的用戶端直接握著 HTTP 函式庫（ureq）：組標頭、送出、把非 2xx 翻成一句話都在那裡。大約 60 個方法都經同一個送出函式，另有取得快照的方法自己處理 304。CLI 把 token 交給用戶端，401 時的換發在用戶端之外，而且只包住握手。

Node 端已經有「背景執行緒呼叫 JavaScript 函式並等它的 Promise」的橋，儲存接口與掛鉤都用它。

## Goals / Non-Goals

**Goals:**

- `createEngine` 可以用兩種方式連到 Server，執行的動詞和同一個 checkout 的 CLI 相同。
- 標頭、錯誤翻譯與握手的規則仍然只有一份。
- 設定寫錯時在建構當下就知道。

**Non-Goals:**

- 不在 SDK 裡做登入、換發或保存 token。CLI 的鑰匙圈與 `SPECLINK_TOKEN` 都不讀。
- 不讓 CLI 與 Speclink Desktop 使用 `send`。
- 不訂閱 Server 的事件，也不做斷線時的寫入排隊。
- 不提供連到 Server 時的 `exportScope`：Server 端已有匯出的入口。
- 不處理技能文字與工具說明，也不改 `instructions --skill` 的拒絕；那是變更 engine-skills-and-tool-text。
- 不支援遠端的批次封存；拒絕的訊息和 CLI 相同。
- 不改 HTTP 契約，也不新增路由。
- 不改 CLI 對遠端名稱裡 `..` 的處理：那是使用者自己打的名稱，用的是自己的權限。D11 的檢查只在 `createEngine`。

## Decisions

### D1 兩種形式在建構當下分清楚

| 欄位 | `send` 形式 | `url` 形式 |
| --- | --- | --- |
| `type` | `'remote'` | `'remote'` |
| `root` | 必填，程式碼資料夾 | 必填，程式碼資料夾 |
| `project` | 必填，專案的 key | 不可以有（網址裡已經有） |
| `url` | 不可以有 | 必填，專案的網址，和 `.speclink.yaml` 的 `remote.url` 同一個格式 |
| `repo` | 選填 | 選填 |
| `send` | 必填，函式 | 不可以有 |
| `token` | 不可以有 | 必填，文字或函式 |

其他欄位一律拋錯，包含拼錯的欄位與 `specDir`。理由：少了 `repo` 或 `token` 卻沒有提示，會在第一次呼叫才以另一種錯誤出現。既有的 `fs` 形式維持現在的寬鬆，不順便收緊。

建構不連線、不呼叫 `send`、不呼叫 `token`。建構是同步的，而連線要等。

不採用「由 `url` 或 `send` 的存在推斷形式，不需要 `type`」：`type` 已經是既有的分辨方式，也讓 TypeScript 能縮小型別。

### D2 用戶端的送出抽成可替換的一層

speclink-remote 的用戶端改成握著一個送出的介面：收方法、完整網址、標頭與內容，回狀態碼與內容。用戶端不需要回應的標頭，所以介面不帶它。查詢字串由用戶端組好放進網址，編碼和現在相同。它有兩個實作：

- 既有的 HTTP 連線，加上 `Authorization` 標頭，由 `src/transport.rs` 持有 ureq；
- Node 端的 `send` 函式，不加 `Authorization`。

`send` 形式沒有網址，用戶端以一個不會連出去的假網址組請求，Node 端再拆成 `path` 與 `query`。

標頭（API 版本、repo）、內容的序列化、非 2xx 的翻譯、304 的處理都留在用戶端，兩個實作共用。CLI 與 Speclink Desktop 建立用戶端的方式不變。

介面深度的檢查：它藏起來的是「請求怎麼到 Server」；上面約 60 個方法，下面兩個真的實作。刪掉它，`send` 形式就得重寫每個方法。

不採用「在 SDK 裡開一個只聽本機的 HTTP 轉送」：多一個埠與一段生命週期，還會讓同一台機器上的其他程序連得進來。

### D3 每次 `dispatch` 都握手，連線重用

CLI 每次執行都握手，用來確認版本、專案、repo 與 Server 的能力。`createEngine` 照做：每次 `dispatch` 先握手，再執行動詞。實例不記住握手的結果，所以 Server 升級、成員資格改變時不需要重建引擎。

代價是每次多一個請求。`send` 形式沒有網路時代價很小；`url` 形式由實例持有同一個連線池，重用 TCP 與 TLS。

解析 argv 仍然在握手之前：用法錯誤、說明文字、以及在遠端會被拒絕的動詞，都不連線。這是 CLI 現在的順序。

### D4 token 函式與 401

`token` 是函式時，簽名是 `token({ refresh }) => string | Promise<string>`：

- 一次 `dispatch` 開始連線時呼叫一次，`refresh` 是 `false`。
- 任何一個請求得到 401 時，再呼叫一次，`refresh` 是 `true`，用新的 token 重送那一個請求。同一個請求只重試一次；同一次 `dispatch` 之後的請求用新的 token。
- 401 代表 Server 沒有執行這個請求，所以寫入也可以安全重試。403 不重試。

需要 `refresh` 這個參數：會快取 token 的宿主如果不知道剛才那一個被拒絕，會再給同一個，重試就沒有意義。

`token` 是文字時，401 直接失敗。`send` 形式的 401 也直接失敗：登入在宿主的函式裡。

token 必須是非空、只含可見 ASCII 字元的文字：它要放進標頭，空白、換行與其他字元會讓送出失敗，錯誤看起來卻像連不上。給文字時在建構當下檢查，給函式時在每次取得後檢查。任何錯誤訊息都不含 token。`url` 形式的 `repo` 也要放進標頭，同樣在建構當下檢查是 ASCII。

轉址照 CLI 的規則跟隨，但是不帶 `Authorization`：token 不會送到另一台主機。

### D5 `send` 的請求與回應

請求的形狀和 `host.handleRequest` 的第一個參數相同：`{ method, path, query?, headers, body? }`。

- `path` 以 `/api/speclink/v1/projects/<project>` 開頭，已經做過百分號編碼。
- 標頭名稱是小寫，沒有 `authorization`。
- `body` 是 `Uint8Array`；沒有內容時不帶這個鍵。

回應是 `{ status, headers, body }`，`status` 是 100 到 599 的整數，`headers` 是物件，`body` 是內容為 UTF-8 的 `Uint8Array`；其他形狀都是錯誤，訊息說明哪一欄不對。`null` 或 `undefined` 是錯誤：`handleRequest` 只在路徑不屬於 Speclink 時回 `null`，而這裡的路徑一律屬於。狀態碼 400 以上走既有的錯誤翻譯。轉址不跟隨：200 到 299 與 304 以外的狀態碼當成認不得的回應。

`send` 拋錯或 Promise 被拒絕時，算成連不上 Server。引擎不替 `send` 計時：逾時由宿主的函式決定，沒有完成的 Promise 會讓那一次 `dispatch` 一直等，和儲存接口的函式相同。那一次是要排隊的動詞（D9）時，同一個實例後面的排隊也跟著等，文件要寫明請宿主設逾時。

### D6 錯誤碼

共用的進入點現在把 Server 的失敗當成一句話。改成同時帶分類，CLI 照舊只印那句話：

| 情況 | `code` |
| --- | --- |
| reason `not_found`，或沒有說明的 404 | `not_found` |
| reason `invalid_argument` | `invalid_argv` |
| reason `invalid_config` | `invalid_config` |
| reason `refused` | `refused` |
| reason `revision_conflict` | `revision_conflict` |
| 401、403 | `permission_denied` |
| 500 以上、連不上、`send` 拋錯 | `unavailable` |
| API 版本不相容 | `refused` |
| 在遠端不能用的動詞與旗標；Server 太舊、不支援這個動詞或旗標 | `refused` |
| `token` 函式拋錯或給了不能用的值、`send` 的回應形狀不對、認不得的回應 | `error` |

名稱取自既有的錯誤碼與線上的 reason，不另外發明。

帶 `--stdin` 的蓋章在遠端一直沒有用到 stdin：遠端的那一份程式沒有讀它，一律用 checkout 的檔案重算。CLI 沒有這個旗標，所以以前沒有人碰到。改成照 stdin 給的指紋、消失的檔案與 commit 送出。

分類由 speclink-remote 從狀態碼、reason 與錯誤的來源得出，不新增 `RemoteError` 的欄位：Speclink Desktop 有十多處直接建這個型別。引擎的錯誤碼型別也不加值，它是封閉的；多出來的三個值由 speclink-checkout 對外的函式以文字給出。改寫過訊息的錯誤要保留原本的 Server 失敗當來源，分類才不會掉。

四句訊息是寫給 CLI 使用者的，`createEngine` 要換掉：401 的「執行 speclink auth login」、連不上時與 Server 回 500 以上而沒有說明原因時的「檢查 `.speclink.yaml` 的 `remote.url`」、版本不相容時的「升級 CLI」。改成指向 `createEngine` 的 `token`、`url`、`send` 與套件的版本。其餘訊息和 CLI 相同。這三句建議（登入、檢查網址、升級）的文字由 speclink-remote 以常數匯出，用戶端組訊息時用的是同一份；Node 端在訊息與 stderr 的提示裡找到它們就換成 SDK 的說法。依分類決定不夠：動詞會把 Server 的失敗包進自己的句子，投影沒有更新的提示也會帶著它。

在遠端不能用的旗標（`archive` 的 `--all` 與多個名稱、`status` 與 `instructions` 的 `--schema`）現在寫在各動詞的開頭。改成在 speclink-checkout 一個地方宣告，`createEngine` 在握手之前問它，CLI 照舊在握手之後才拒絕：CLI 改順序會讓「旗標不能用而且連不上」印出不同的錯誤。

引擎自己判斷的失敗（有多個變更、`show` 的名稱與種類、文件種類）在遠端一直沒有標錯誤碼。改成和本機那一份程式相同的碼，文字不動。

### D7 不讀取這台機器上的 CLI 設定

`remote` 形式不讀 `.speclink.yaml` 的連線設定、`SPECLINK_STORE_URL`、`SPECLINK_TOKEN`、鑰匙圈與 CLI 的登入檔。資料夾裡的 `.speclink.yaml` 指向別的 Server，或資料夾裡有 `speclink/`，都不影響結果。這和 `fs` 形式不看 `remote` 是同一個原則：規格在哪裡由呼叫端明說。

`.speclink.yaml` 只有一種情況會讀：`workflow-config` 的寫入要檢查或同步這個資料夾的技能檔時，讀它的工具清單。這是 CLI 現在的行為，不讀就會讓技能檔和流程設定不一致；沒有這個檔時什麼都不做。

規格資料夾的名稱固定用預設的 `speclink`：它只用來把那個資料夾排除在審查範圍外。CLI 會照 `.speclink.yaml` 的 `spec_dir` 或舊的 `openspec/` 決定名稱，所以連到 Server、又在本機留著另一個名稱的規格資料夾時，兩邊的審查範圍會差那個資料夾。

會寫入的檔案和 CLI 連遠端時相同：`.speclink/` 工作目錄（投影、審查範圍的快照），以及必要時把它補進 `.gitignore`。不建立、也不修改 `.speclink.yaml`。

同一個 checkout 可以交替使用 CLI 與 `createEngine`，因為工作目錄的內容相同。

### D8 `exportScope` 在這個形式下拒絕

以 `code` 是 `refused` 的 Error 拒絕，訊息指出改用宿主的 `host.exportScope` 或 HTTP 入口的匯出。不做成呼叫 Server 的匯出：回傳的包多了 `scopeVersion`，權限規則也不同，等於用同一個名字給兩種東西。

### D9 同一個實例的寫入順序

沿用變更 shared-checkout-runner 的那把鎖與它涵蓋的動詞。Server 自己會擋版本衝突；鎖讓同一個實例裡同時送出的蓋章與流程設定排隊，不會自己和自己衝突。

規格在 Server 時，`instructions apply` 也用這把鎖：它把規格同步到 checkout 的同一份投影，同時同步會互相蓋掉寫到一半的檔案，兩個呼叫都得到「投影沒有更新」的提示。不同的實例與程序之間不排隊，和 CLI 相同。

### D10 遠端沒有指定變更時的失敗和本機相同

變更 remote-checkout-parity 只改了 `archive`。`artifact cat`、`new artifact`、`task done`、`task undone` 在遠端沒有名稱、也沒有進行中的變更時，仍然把提示印到 stdout 並以 0 結束。`createEngine` 會因此解析為 `{ output: 'No active changes. …' }`：Agent 讀文件時把這一行當成內容，寫入時以為寫好了。

改成本機的結果：`not_found`，CLI 的 exit code 1、訊息在 stderr。這是 CLI 的不相容改變，提案的相容性影響有寫明。不採用「只在 `createEngine` 改」：兩邊共用同一份程式，而且差異本身就是缺陷。

`status`、`analyze`、`instructions`、`drift` 不改：本機也是一行提示與 exit code 0。

### D11 請求不離開指定的專案

用戶端把名稱放進網址。名稱是 `../../beta/changes/secret` 時，網址正規化之後會指到專案 beta。CLI 的使用者用的是自己的權限，Server 也照權限檢查；`createEngine` 的 argv 卻常常由 Agent 給，而整合者以為 `project` 就是範圍。

`createEngine` 的兩種連線都在送出之前檢查正規化後的路徑：不在 `/api/speclink/v1/projects/<project>` 底下就不送出，當成 Server 回了沒有說明的 404。檢查只有一份，放在兩種連線的外層。

### D12 `send` 形式每次都重新下載投影

投影記下它來自哪個 Server、專案與 repo，相同而且版本沒變時略過下載。`send` 形式沒有網址，兩個不同的宿主可能有同樣的專案 key 與同樣的版本號，略過就會讀到另一個宿主的內容。所以 `send` 形式不提供來源，投影每次都重新下載，投影清單裡也沒有記錄來源的那一行；`url` 形式和 CLI 相同。

不採用「請宿主給一個識別名稱」：多一個欄位，忘了給或給錯時的後果仍然是讀錯內容。

## Implementation Contract

**行為。** 對同一個 checkout 與同一個 Server，以同一個使用者的身分，`createEngine` 的 `remote` 形式和 CLI 執行同一串 argv：寫進 Server 的文件相同、寫進 checkout 的檔案相同（`send` 形式的投影清單少了記錄來源的那一行，見 D12）、有 `--json` 的動詞回傳的物件等於 CLI 的 `--json` 輸出、沒有的動詞 `output` 等於 `--no-color` 的 stdout。差別只有 D6 的四句訊息、CLI 連線時自己印的提示，以及時間。CLI 除了 D10 的四個動詞，輸出、`--json`、stderr 與 exit code 逐位元不變。

**介面。**

- `createEngine({ store: { type: 'remote', root, project, repo?, send } })`，`send(request) => HostResponse | null | Promise<…>`。
- `createEngine({ store: { type: 'remote', root, url, repo?, token } })`，`token` 是文字或 `({ refresh }) => string | Promise<string>`。
- 失敗的 `code`：既有的五個，加上 `permission_denied`、`revision_conflict`、`unavailable`。
- 型別宣告：`FsStoreOptions`、`RemoteSendStoreOptions`、`RemoteUrlStoreOptions` 三者的聯集。

**失敗。** 見 D1、D4、D5、D6、D10、D11。每一種建構錯誤都是同步拋出的 `TypeError`，訊息點名欄位，不含 token。

**驗收。**

- 測試在一個 Node 程序裡建立宿主，同一個宿主同時經 HTTP 伺服器給 CLI 使用、經 `send` 給 `createEngine` 使用。兩個內容相同的範圍、兩個內容相同的 checkout，各跑同一串動詞，比對回傳、範圍的文件與 checkout 的檔案。
- `url` 形式以記錄請求的 HTTP 伺服器驗證標頭、401 的重試次數、403 不重試、連不上。
- 每一種建構錯誤各一個測試，並斷言沒有呼叫 `send` 與 `token`。
- 測試用的 token 不出現在任何 Error 的 `message`、`dispatch` 的回傳值、`.speclink/` 底下的任何檔案。
- 引擎自己判斷的失敗，以同一串 argv 對本機與 Server 各跑一次，比對 `code` 與 `message`。

**範圍內。** 用戶端的送出層、`createEngine` 的建構與接線、錯誤碼、遠端沒有指定變更時的失敗、型別宣告、文件。

**範圍外。** 見 Non-Goals。動詞其他的行為、Server 的路由、CLI 的登入都不改。

## Risks / Trade-offs

- [抽出送出層時，CLI 與 Speclink Desktop 的錯誤訊息走樣] → 既有的用戶端測試與憑證檢查的測試期望值不改；CLI 的遠端整合測試與 Speclink Desktop 後端的測試都要跑。
- [Windows 的路徑：`root` 有反斜線或磁碟代號，投影路徑混用分隔符號] → 投影與快照的路徑由既有程式組成；CI 的 Windows 工作跑 Node 測試，對照測試比較的是相對路徑。
- [`send` 呼叫同一個程序的宿主時互相等待] → 引擎在自己的背景執行緒等，宿主在另一條背景執行緒執行，JavaScript 執行緒不被佔住。測試同時發出多個 `dispatch`，要求在有限時間內完成。
- [token 出現在錯誤訊息或記錄] → D4 的規則加上測試：拿到的每一個 Error 的 `message` 都不含測試用的 token。
- [`url` 是 `http://` 時 token 以明文傳送] → 和 CLI 相同，不擋；文件寫明正式環境要用 `https://`。
- [每次 `dispatch` 多一個握手請求] → D3 說明理由；連線池重用連線。
- [原生檔變大] → speclink-remote 已經由變更 shared-checkout-runner 帶進原生檔，這一刀不加新的相依套件；完成時記下大小。

## Open Questions

沒有。
