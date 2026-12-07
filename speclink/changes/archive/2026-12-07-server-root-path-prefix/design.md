## Context

CLI 與 Speclink Desktop 用同一條規則把連線網址轉成「這是哪一台伺服器」：speclink-remote 的 `normalize_origin`（以及包一層的 `origin_of`），結果只有協定與主機。這個值有兩個用途：

- 當憑證與連線的鍵：金鑰圈帳號 `<kind>:<值>`、憑證檔的鍵、Desktop 連線清單的去重、CLI 技能版本提示的記錄。
- 當請求的開頭：登入方式的探索、裝置登入的端點、身分查詢、Desktop 的範圍清單與每一個專案請求，都是「這個值＋固定路徑」。

宿主部署在共用主機名的路徑前綴底下（對外 `https://host.example.com/team`，反向代理移除 `/team`）時，路徑被丟掉，於是登入與 Desktop 的全部請求都打到網域根。CLI 的一般動詞用完整的連接 url，不受影響。討論 embedded-host-needs-14 對照 v0.23.0 的程式碼確認了這些事實，並定下這份設計要落實的八個決定。

任務 6.1 的實機檢查之後，使用者要求把兩個原本就有的問題併進這個變更（D8、D9）：

- `speclink auth login --pat` 讀 stdin 到結束才登入。`crates/adapters/speclink-cli/src/verbs/connection.rs` 的 `cmd_auth` 把 `crates/adapters/speclink-cli/src/common.rs` 的 `read_stdin`（`read_to_string`）當成 `AuthEnv` 的 `read_token`，`--pat` 與 `--token-stdin` 共用，所以在終端機貼上金鑰按 Enter 之後還要按 Ctrl-D。
- 存取金鑰登入的身分查詢（`crates/protocol/speclink-remote/src/device.rs` 的 `identity`）在 API 根的 whoami 回 404 或 405 時改問 `/auth/whoami`。兩個位置都沒有時，錯誤經 `crates/protocol/speclink-remote/src/lib.rs` 的 `translate_protocol_error` 變成「resource not found — run `speclink list` to check the name」，`crates/protocol/speclink-remote/src/login.rs` 的 `pat_login` 把它包成 `PatLoginOutcome::Failed`，CLI 與 Desktop 原樣顯示。

限制：

- 掛在網域根的伺服器是現有的全部使用者，它們的憑證鍵、請求網址與輸出不能變。
- 同一條對外契約落在 CLI 與 Desktop 兩端時，實作只能有一份（流程設定的設計規則）。
- Desktop 的 credential 與 URL 規則都在 Rust 端；前端不持有 token。
- 宿主套件的 HTTP 入口不提供登入端點；宿主用瀏覽器登入或存取金鑰。

## Goals / Non-Goals

**Goals:**

- CLI 與 Desktop 在路徑前綴底下可以登入、連線、收事件。
- 同一主機名、不同前綴的兩台伺服器各有自己的憑證與連線。
- 發行者網址帶路徑時，瀏覽器登入不依賴網域根由誰回答。
- 掛在網域根的伺服器行為逐字不變，沒有資料搬移。例外只有 D8、D9 刻意改變的兩處：`--pat` 讀取 stdin 的範圍，以及存取金鑰登入找不到伺服器時的訊息。
- `speclink auth login --pat` 貼上金鑰後按 Enter 就登入；貼上的內容開頭帶空白行時照樣登入，金鑰不會落到 shell。
- 存取金鑰登入時位址上沒有 Speclink 伺服器，CLI 與 Desktop 的訊息指出那個位址。

**Non-Goals:**

- 示範用 server（`speclink-server`）與它的網頁（`apps/server-web`）掛在路徑前綴底下：網頁的 API 位址、資源路徑與裝置登入的核准頁都從網域根算起，是另一件事；這次只在文件寫明不支援。
- 帶前綴的伺服器根找不到憑證時退回主機名的舊鍵：會讀到同一主機名上另一台伺服器的憑證並送錯地方。
- 登入服務的第一個位置拿不到可用文件就改讀第二個（任何失敗狀態、轉址、不是 JSON）：要定義多種「不可用」，第一個位置的真實錯誤會被蓋掉。
- Desktop 新增連線時自動往上一層一層試位址：多送好幾個請求，舊版伺服器沒有登入方式的宣告時判不出來，還可能連到同一主機名上別的伺服器。
- 事件串流的完整網址收緊成「必須在伺服器根底下」：宣告來自伺服器自己的握手回應，維持只比 origin。
- 宿主套件、引擎、連線協定的路徑、`speclink link` 與 `speclink init --store remote` 的寫入行為都不改。
- 不整批改名：下游函式的參數名、變數名與 Desktop 連線清單的欄位名 `origin` 維持原樣。
- `--pat` 輸入時不隱藏字元：要新增讀取終端機的相依，而且和這次要修的「按 Enter 沒反應」無關。
- `--token-stdin` 的讀法不改：它給腳本用，讀到 stdin 結束是既有的約定。
- `--pat` 讀到金鑰後不清除終端機裡剩下的輸入：金鑰那一行之後已經貼上的內容留在終端機，由 shell 讀到（2026-12-07 使用者決定寫成已知限制）。清除要直接呼叫作業系統（Unix 的 `tcflush`、Windows 的 `FlushConsoleInputBuffer`），會是 repo 第一處這種程式、各加一個相依，自動測試也測不到；`sudo`、`ssh` 這類一行式提示的行為相同，而且金鑰本身不會外流（開頭空白行的情形由 D8 處理）。
- 專案代號接進請求網址的地方不改成先做百分比編碼：組網址的程式不動（D2），改由 `marker_location` 拒絕不能原樣接進去的代號（D10）。
- `translate_protocol_error` 的 404 訊息不改：一般動詞找不到變更或規格時這句是對的，`crates/protocol/speclink-remote/tests/it/client_errors.rs` 與 CLI 的三個測試釘住它。
- 位址由別的 App 以 200 回應網頁（不是 JSON）的情形：Desktop 在登入方式的探索就顯示連線錯誤，走不到 PAT 輸入；CLI 維持現有的 `unexpected server response` 訊息。
- 瀏覽器登入與裝置登入完成後的身分查詢失敗（`LoggedInWithoutIdentity`）的訊息不改。
- Desktop 的登入錯誤不改成跟著介面語言：Rust 回傳的繁中訊息原樣顯示是既有做法（見 D6），這次沿用。

## Decisions

### D1：伺服器根的規則只有一份，放在 speclink-remote

落點是 `crates/protocol/speclink-remote/src/auth.rs` 現有的兩個函式，改名並改規則：`normalize_origin` 改成 `server_root`（回傳 `Result<String, String>`），`origin_of` 改成 `server_root_of`（得不出時沿用現在的做法：以修剪後的原文當鍵，請求自己會失敗）。`crates/protocol/speclink-remote/src/login.rs` 的再匯出跟著改名。CLI 與 Desktop 的 Rust 端都呼叫它；沒有第二份。

規則（對照 client-protocol「伺服器根由連線網址得出」的範例表）：

1. 用現有的 `split_url` 切出協定、主機段與其餘部分；沒有 `://`、協定不是 http 或 https、主機段是空的，都回錯誤（沿用現有的三句繁中訊息）。
2. 其餘部分含 `?` 或 `#` 時回錯誤，訊息是「伺服器位址不能帶查詢或片段（? 或 #）」。其餘部分含 `.` 或 `..` 區段（含把點寫成 `%2e` 的形式）、反斜線或 ASCII 控制字元時回錯誤，訊息是「伺服器位址的路徑不能含 . 或 .. 區段、反斜線或控制字元」。
3. 在路徑裡找第一段 `/api/speclink/v1`，而且它後面是 `/` 或結尾；找到就只留它前面的部分，找不到就留整段路徑。
4. 去掉結尾的 `/`（連續多個都去掉）；協定與主機段轉小寫，路徑與埠原樣。

改名的理由：函式回傳的不再是 origin，留著舊名會誤導下一個讀的人。不整批改下游參數名的理由：speclink-remote、CLI 與 Desktop 的 Rust 端共有三百多處寫著 origin，全部只改名、沒有行為，審查時會蓋住真正的改動。

`names_origin`（憑證檔舊鍵的相容讀法）改用新規則比對：鍵等於伺服器根，或鍵經新規則正規化後等於伺服器根。舊鍵只有大小寫不同的情形（沒有路徑），結果與現在相同。

考慮過的做法：把規則放在 speclink-protocol——Desktop 的 Rust 端與 CLI 都已經依賴 speclink-remote，而且金鑰圈帳號的格式就在這個 crate，放一起才看得到兩者的關係。

### D2：呼叫端只換取值的函式，組網址的程式不動

每個請求本來就是「這個值＋固定路徑」，所以換了 D1 的函式就正確，不改組網址的地方：

- CLI：`crates/adapters/speclink-cli/src/remote_base.rs` 的 `connect`、`validate_or_defer` 與技能版本提示，`crates/adapters/speclink-cli/src/verbs/connection.rs` 的 `cmd_link` 與 `cmd_auth`。之後的探索（`discover`）、裝置登入（`device::initiate`、`poll`、`refresh`、`revoke`）與身分查詢（`device::identity`）都收這個值當開頭。
- Desktop：`apps/desktop/src-tauri/src/connections.rs` 的 `upsert_connection`、`validate_checkout` 與 `bind_checkout`。連線清單裡存的就是伺服器根，`lib.rs` 的 `connection_origin` 與 `remote.rs` 組專案網址、範圍清單網址的地方不用改。
- 事件串流：`speclink-remote` 的 `stream_url` 把相對路徑接在專案的 API 位址後面，位址對了前綴就跟著；同 origin 的檢查不動。

`discover` 的說明註解與參數名寫的是 origin，註解改成伺服器根；參數名不改（見 Non-Goals）。

### D3：憑證的鍵不做退回也不搬移

金鑰圈帳號仍是 `<kind>:<值>`、憑證檔仍是「值 → token」的對照，值從 origin 換成伺服器根。掛在網域根的伺服器兩者逐字相同，所以沒有搬移的程式，也沒有「找不到就讀舊鍵」的程式。

帶前綴的伺服器現在登不進去，唯一有舊鍵的人是靠網域根的特例轉送規則登入的；他們改用帶前綴的網址後重新登入一次。Desktop 裡以主機名存下的那一筆連線仍然指向網域根，使用者移除後重新新增。兩件事寫進文件。

### D4：登入服務文件的讀取順序

`crates/protocol/speclink-remote/src/oauth.rs` 的 `metadata_urls` 改成回傳「先讀、後讀」的順序：發行者網址去掉結尾的 `/` 之後路徑不是空的，先讀 `{issuer}/.well-known/openid-configuration`、後讀 RFC 8414 的位置；路徑是空的時順序和現在相同。`discover_endpoints` 的流程不變：先讀的位置回 404 才讀後讀的位置，兩個都是 404 時的訊息依讀取的順序列出兩個位置；其餘結果（其他狀態碼、轉址、不是 JSON、連不上）直接失敗。issuer 逐字比對、端點必須是 https、S256 的檢查都不動。CLI 與 Desktop 用同一個函式，兩端一起改變。

理由：RFC 8414 的位置在網域根，共用主機名時由別的 App 回答；先讀發行者自己底下的位置，宿主回得出文件時網域根完全不會被碰到。比起放寬「什麼算讀不到」，換順序不用新增任何判斷。

### D5：Desktop 的連線清單與資料夾比對用伺服器根

- 連線清單檔（JSON）與前端收到的欄位名維持 `origin`，內容是伺服器根。既有的檔案照樣讀得進來（serde 結構不變）；掛在網域根的條目內容不變。不改名的理由：改名要寫清單檔的遷移並動到前端幾十處，使用者看不到差別。
- `validate_checkout` 比對 marker 的 url 與所選連線時，兩邊都經 D1 的函式，前綴不同就是不一致；錯誤訊息裡的位址是伺服器根。`bind_checkout` 寫入的 url 是 `{伺服器根}/api/speclink/v1/projects/{專案代號}`。
- 前端 `apps/desktop/src/store.ts` 的 `markerLocation` 現在自己用 `new URL` 取 origin。改成問 Rust：`connections.rs` 新增一個函式（暫名 `marker_location`），輸入 marker 的 url，回傳 camelCase 的 `{ serverRoot, project }`（專案代號做百分比解碼，結果和現在前端算的相同；url 沒有專案代號時回錯誤，訊息沿用現在的「remote marker 的 url 未包含 project 識別」）。專案代號取自伺服器根之後的那一段路徑：speclink-remote 多一個函式 `split_server_root(url) -> Result<(String, &str), String>`，回傳伺服器根與其後的原文（`/api/speclink/v1…` 起，沒有就是空字串），`server_root` 改成呼叫它，所以代號的切點和伺服器根的切點是同一個。解碼用 `percent-encoding` crate（tauri 已經把它帶進 lock 檔，`apps/desktop/src-tauri/Cargo.toml` 加一行相依）。解碼後的代號必須是可以原樣接進請求網址的單一路徑區段：是 `.`／`..`、含 `/`、反斜線、`?`、`#`、`%` 或控制字元，或不是有效的 UTF-8 時回「remote marker 的 url 的 project 識別無效」（apply 期稽核新增，品質關卡第一輪後擴充；判斷的落點見 D10，理由見 Risks）；url 得不出伺服器根時回「remote marker 的 url「{url}」無效：{D1 的訊息}」；`lib.rs` 加一個單行委派的 command，`apps/desktop/src/adapter/connections.ts` 加一個方法。`store.ts` 的兩個使用點（以 server 為準的遷移、開啟含 marker 的資料夾）改成 `entry.origin === marker.serverRoot`，不再轉小寫；預填新增連線表單的位址用 `serverRoot`。
- 這個函式放在 `connections.rs` 而不是 speclink-desktop-core：它和 `validate_checkout` 是同一組檢查，而且 desktop-core 不依賴 speclink-remote。

不讓前端自己切網址的理由：瀏覽器的 `new URL` 會拿掉預設埠（`:443`），Rust 的規則保留原樣；兩份規則一定會在這種邊角分岔，分岔的結果是「明明登入了卻說尚未登入」。

### D6：存取金鑰輸入的說明帶出伺服器位址

`apps/desktop/src/components/connectionLogin.tsx` 的 `PatLoginInput` 是伺服器頁（`ServersPanel.tsx`）與工作區選擇器（`WorkspaceChooser.tsx`）共用的 PAT 輸入元件，說明（文案鍵 `servers.patHint`）只在這個元件裡顯示，所以實作只有這一處。文案改成帶參數（沿用 i18n 既有的 `{name}` 寫法）；`PatLoginInput` 多收一個位址的屬性，兩個使用它的地方把該連線的位址（連線清單條目的 `origin`）傳進去：

- 繁體中文：「{address} 不提供瀏覽器登入或裝置登入——請貼上存取金鑰登入。位址有誤時，請移除這個連線後重新新增。」
- 英文：「{address} offers no browser or device sign-in — paste a personal access token to sign in. If the address is wrong, remove this connection and add it again.」

沿用既有的元件與樣式，不新增元件，也不加 className 覆蓋。

新增卡對 D1 的錯誤訊息沿用既有的錯誤顯示方式（Rust 回傳的繁中訊息原樣顯示），不另加文案鍵。

### D7：文件同步

依 user-documentation「文件說明伺服器掛在路徑前綴底下的用法與限制」逐份修改，中英兩版一起：

- `docs/sdk-node.md`、`docs/sdk-node.zh-TW.md`：HTTP 入口的「路徑固定在…不能掛到別的前綴」改寫；瀏覽器登入段落寫明讀取順序。
- `docs/configuration.md`、`docs/configuration.zh-TW.md`：憑證以伺服器根區分。
- `docs/remote-getting-started.md`、`docs/remote-getting-started.zh-TW.md`：帶前綴的 `speclink link` 網址與 Desktop 位址的例子、位址不能填頁面網址、靠特例轉送規則登入過的人要重新登入與重新新增連線。
- `docs/verb-contract.md`、`docs/verb-contract.zh-TW.md`：事件串流段落的 `{origin}/api/speclink/v1/…` 改以伺服器根開頭。
- `docs/server-deployment.md`、`docs/server-deployment.zh-TW.md`：示範用 server 只支援掛在網域根。
- `docs/product-status.md`、`docs/product-status.zh-TW.md`：已知缺口新增一項、能力清單那一格同步、查核日期更新。

### D8：`--pat` 讀到 stdin 的第一個非空白行為止

落實 remote-auth「--pat 的輸入以第一個非空白行為準」。這條決策在品質關卡第一輪後修訂：原本是「只讀第一行，第一行是空的就以 `empty token` 結束」，審查發現貼上的內容開頭帶空白行時金鑰會留在終端機、由 shell 執行並寫進指令歷史。

- `crates/adapters/speclink-cli/src/verbs/connection.rs` 的 `read_token_from(input: &mut dyn BufRead, first_line_only: bool) -> String`：`first_line_only` 是 true 時用 `read_line` 一行一行讀，修剪後是空的行跳過，讀到第一個修剪後不是空的行就停，回傳那一行（原文，含它的換行）；輸入在那之前結束時回傳空字串。false 時用 `read_to_string` 讀到結束，和以前一樣。讀取失敗時回已經讀到的內容（第一行模式下是空字串或讀到一半的那一行），不報錯。參數名 `first_line_only` 不改（Non-Goals 的「不整批改名」）。
- `cmd_auth` 在建立 `AuthEnv` 之前看這次是不是 `auth login --pat`，把 `read_token` 設成對 `std::io::stdin().lock()` 呼叫 `read_token_from` 的 closure：`--pat` 傳 true，其餘傳 false。`AuthEnv` 的欄位與 `login_with_pat` 不改：提示、頭尾修剪、空值檢查都照舊。提示只印一次，跳過空白行時不重印。
- 只按 Enter 不再結束指令：指令繼續等下一行，使用者以 Ctrl-C 或 Ctrl-D 離開；Ctrl-D（stdin 結束）時沒有讀到非空白行，照舊以 `empty token` 結束。這和發版前的行為（讀到 stdin 結束再修剪）在「開頭的空白行不算」這一點相同。
- 規則不看 stdin 是不是終端機：`--pat` 一律讀到第一個非空白行為止。理由是一條規則比兩條好測，而且金鑰本來就只有一行；以前管線送多行時整段被當成金鑰，那種金鑰登不進去。
- 金鑰那一行之後的內容不讀。stdin 是終端機時它留給 shell，是寫明的已知限制（見 Non-Goals）。
- `common.rs` 的 `read_stdin` 不動，`crates/adapters/speclink-cli/src/verbs/new.rs` 仍然使用它。

把讀法做成收 `BufRead` 的函式，是為了在函式層測「讀到金鑰那一行就停」：測試給一個內容讀完後再被讀取就 panic 的輸入來源，重現「還在等 stdin 結束」。接線（`--pat` 真的用了這個模式）由 binary 測試釘住：對一台每個位置都回 404 的假 server 執行 `speclink auth login --pat`，stdin 寫入一個空行、一個只有空白的行與一把金鑰後不關閉，指令要自己結束，stderr 含 `no Speclink server found at`。這條路徑在身分查詢失敗時就回傳（D9 的 `NoServer`，在任何金鑰圈讀寫之前），所以可以用真的 binary 測。原本「寫一個換行後不關閉、指令回報 `empty token`」的 binary 測試在新規則下會一直等輸入，由這一條取代；「stdin 結束前沒有非空白行」改由 binary 以關閉的 stdin 測（`empty token`，不碰金鑰圈、不送請求）。

考慮過的做法：

- 只在 stdin 是終端機時讀一行——多一個分支，而且管線送一行金鑰時兩種讀法結果相同，分支沒有帶來不同的行為。
- 把 `AuthEnv.read_token` 的簽名改成收一個模式參數——測試替身都要跟著改，而模式在 `cmd_auth` 就已經知道。

### D9：存取金鑰登入找不到伺服器時回專屬的結果

落實 remote-auth「PAT 登入找不到伺服器時指出伺服器根」與 desktop-connections「存取金鑰登入找不到伺服器時錯誤顯示該位址」。兩端共用同一個判斷，放在 `crates/protocol/speclink-remote/src/login.rs`：

- `PatLoginOutcome` 新增變體 `NoServer`。`pat_login` 的身分查詢失敗、而且錯誤的 HTTP 狀態是 404 或 405 時回它。`device::identity` 已經在第一個位置回 404 或 405 時改問第二個位置，所以這個狀態代表兩個位置都沒有；`identity` 與 `translate_protocol_error` 都不改。
- 401 與 403 仍是 `Denied`，其餘失敗仍是 `Failed(訊息)`。`NoServer` 時不寫金鑰圈、不寫憑證檔（在任何寫入之前就回傳）。
- CLI（`crates/adapters/speclink-cli/src/verbs/connection.rs` 的 `login_with_pat`）：`NoServer` 時以 `no Speclink server found at {origin} — check the server address in .speclink.yaml` 結束，`{origin}` 是這次登入的伺服器根。
- Desktop（`apps/desktop/src-tauri/src/connections.rs` 的 `pat_login`）：`NoServer` 時回「在 {origin} 找不到 Speclink 伺服器——請確認伺服器位址」。前端不改：`PatLoginInput` 本來就把 Rust 回傳的字串顯示在輸入底下，D6 的說明已經寫了位址有誤時怎麼重新新增。

用新變體而不是改 `Failed` 的字串：訊息要帶伺服器位址，而且 CLI 是英文、Desktop 是繁中，共用層只能回「是哪一種失敗」，文字由兩端各自決定——和 `Denied`、`KeychainUnavailable` 的做法相同。`PatLoginOutcome` 的三個使用點都是窮舉的 `match`，少處理新變體時編譯就會失敗。

CLI 的訊息一併改是這次的判斷，不在使用者原本指出的範圍（原本只指出 Desktop）：兩端的錯誤來自同一個函式，新增變體後 CLI 一定要寫一個分支，留著叫人執行 `speclink list` 的那一句沒有理由。

### D10：專案代號能不能原樣接進請求網址，判斷只有一份

落實 workspace-chooser「資料夾的 remote 設定以伺服器根比對與寫入」裡專案代號的判定（品質關卡第一輪後新增）。審查找到兩件事：`marker_location` 自己寫的判斷漏了解碼後仍含 `%` 的代號（編碼兩次的 `..` 解碼成 `%2e%2e`，HTTP 用戶端會把它當成 `..`）與 `?`、`#`（截斷路徑）；而且它和 `crates/protocol/speclink-remote/src/auth.rs` 的 `is_rewritten_before_it_is_sent` 判斷同一件事，擋的控制字元卻不同（`is_control` 對 `is_ascii_control`）。

- `crates/protocol/speclink-remote/src/auth.rs` 新增 `pub fn is_single_path_segment(text: &str) -> bool`：`text` 不是空的、`is_rewritten_before_it_is_sent(text)` 是 false，而且不含 `/`、`?`、`#`、`%` 時回 true。意思是「把這段文字原樣接在 `…/projects/` 後面，請求到達的就是這一個區段」。
- `is_rewritten_before_it_is_sent` 的控制字元判斷由 `is_ascii_control` 改成 `char::is_control`，兩處用同一組字元，和規格 client-protocol、workspace-chooser 寫的「控制字元」一致。對伺服器根的影響：路徑含 U+0080 到 U+009F 的網址從「得得出伺服器根」變成「得不出」；這種位址沒有正當用途，掛在網域根與一般前綴的伺服器不受影響。
- `apps/desktop/src-tauri/src/connections.rs` 的 `marker_location` 拿掉自己的 `filter`，改成對解碼後的代號呼叫 `speclink_remote::auth::is_single_path_segment`；不是有效的 UTF-8 仍由解碼那一步擋下。錯誤訊息不變（「remote marker 的 url 的 project 識別無效」）。
- 整個擋掉 `%` 而不是只擋 `%2e`：解碼一次後還留著 `%` 的代號，原樣接進網址後會被 HTTP 用戶端或 Server 再解碼一次，Desktop 沒辦法知道對方看到的是哪個代號。Server 發的專案代號不含 `%`。

考慮過的做法：

- 組網址時對代號做百分比編碼（`remote.rs` 四處、`lib.rs` 一處）——動到 D2 說不動的組網址程式，而且已經存在的 marker 裡編碼過的代號會被編兩次。
- 把判斷留在 Desktop、只補字元——兩份判斷會再分岔一次，這次的漏洞就是這樣來的。

CLI 不受影響：CLI 不解碼專案代號，連接 url 原樣交給 HTTP 用戶端，會被改寫的路徑由 D1 的規則拒絕。

## Implementation Contract

**行為**

- 連接 url 或伺服器位址在 `/api/speclink/v1` 之前帶路徑時，CLI 的 `speclink auth login`（無旗標、`--browser`、`--device`、`--pat`、`--token-stdin`）、`auth status`、`auth logout`、`link`、`init --store remote` 與每個遠端動詞，以及 Desktop 的新增連線、登入、範圍清單、開啟專案、資料面命令與事件串流，請求都送到帶該路徑的位址。
- 憑證與連線以伺服器根區分；同一主機的不同前綴互不影響；找不到時不讀別的伺服器根的條目。
- 發行者網址帶路徑時，瀏覽器登入先讀發行者底下的 OpenID Connect 探索文件，404 才讀 RFC 8414 的位置。
- Desktop 顯示 PAT 輸入時，說明含該連線的伺服器位址。
- 掛在網域根的伺服器：金鑰圈帳號、憑證檔的鍵、連線清單的內容、每個請求的網址、CLI 的 stdout、stderr 與 exit code 都與變更前相同；例外是下面兩項刻意的改變。
- `speclink auth login --pat` 讀到 stdin 的第一個非空白行的換行就開始登入：開頭的空白行跳過，金鑰那一行之後的內容不讀、不算進金鑰；`--token-stdin` 照舊讀到 stdin 結束。
- Desktop 開啟含 remote marker 的資料夾時，專案代號解碼後不能原樣接進請求網址（是 `.`／`..`，含 `/`、反斜線、`?`、`#`、`%` 或控制字元，或不是有效的 UTF-8）就不連線、不寫入，顯示開啟失敗的訊息。
- 存取金鑰登入的身分查詢在伺服器根底下的兩個位置都回 404 或 405 時：CLI 以非 0 結束，stderr 是 `no Speclink server found at {伺服器根} — check the server address in .speclink.yaml`；Desktop 在 PAT 輸入底下顯示「在 {伺服器根} 找不到 Speclink 伺服器——請確認伺服器位址」。兩端都不存憑證。

**介面與資料形狀**

- speclink-remote 對外的兩個函式改名：`server_root(url) -> Result<String, String>` 與 `server_root_of(url) -> String`；舊名不保留。repo 內的呼叫端同批改完。另新增 `split_server_root(url) -> Result<(String, &str), String>`（伺服器根與其後的原文），只有 Desktop 的 `marker_location` 使用。
- 金鑰圈帳號格式 `<kind>:<伺服器根>`、服務名不變；憑證檔的格式不變。
- Desktop 連線清單檔的 JSON 結構不變（欄位 `origin` 放伺服器根）。
- 新的 Tauri command（暫名 `marker_location`）：輸入 `url`（字串），回傳 `{ "serverRoot": string, "project": string }`，失敗時回單行繁中訊息。
- 文案鍵 `servers.patHint` 的中英兩版都含 `{address}` 參數。
- 沒有新的子指令、旗標、`--json` 欄位、設定欄位與線上協定的型別。
- speclink-remote 的 `PatLoginOutcome` 多一個變體 `NoServer`（沒有欄位）；repo 內的三個使用點（CLI、Desktop、speclink-remote 的測試）同批處理。
- CLI 內部新增 `read_token_from(input: &mut dyn BufRead, first_line_only: bool) -> String`（`first_line_only` 是 true 時回傳第一個非空白行，沒有就回空字串）；`AuthEnv` 的欄位不變。
- speclink-remote 另新增 `is_single_path_segment(text: &str) -> bool`（D10），只有 Desktop 的 `marker_location` 使用。

**失敗的樣子**

- 得不出伺服器根的位址：Desktop 新增連線顯示 D1 的訊息，連線清單不變；CLI 以修剪後的原文當鍵（不退成只有協定與主機的位址），找不到憑證時回報未登入。
- marker 的 url 沒有專案代號：`marker_location` 回錯誤，前端顯示現有的那一句訊息。
- marker 的專案代號解碼後不是可以原樣接進請求網址的單一路徑區段（D10），或 url 得不出伺服器根：`marker_location` 回錯誤；開啟資料夾時顯示開啟失敗的訊息，不連線、不開選擇器、不寫入。
- 登入服務的文件：先讀的位置回 404 以外的結果時直接失敗，訊息指出那個位置；兩個位置都是 404 時訊息列出兩個位置。
- `--pat` 在 stdin 結束前沒有讀到非空白行：以非 0 結束，stderr 含 `empty token`，不送請求、不存憑證。只送來空白行而 stdin 還開著時，指令繼續等輸入。
- 存取金鑰登入找不到伺服器：見「行為」的最後一項。金鑰被拒絕（401、403）時 CLI 仍是 「authentication failed — run `speclink auth login`」、Desktop 仍是「PAT 無效或已被撤銷」；連不上、5xx 與不是 JSON 的回應維持現有訊息。

**驗收**

- 五份 delta 規格的每個情境與範例表的每一列都有對應的測試（含 D8、D9 的三條需求；「貼上金鑰後按 Enter 就登入」由函式層的讀取測試、binary 的接線測試（D8）與任務 7.6 的實機檢查共同涵蓋；workspace-chooser 範例表「專案代號的判定」的每一列都有測試）（位置見任務清單）；`cargo test -p speclink-remote`、`cargo test -p speclink-cli`、`cargo test -p speclink-desktop` 與 `npm test -w apps/desktop` 通過。
- 既有測試裡以網域根為伺服器的斷言（金鑰圈帳號、請求路徑、輸出）不用改就通過；`cargo test -p speclink-cli --test it remote_verb_parity` 通過。
- 文件的中英對照與詞彙守門（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）通過。

**範圍**

- 範圍內：speclink-remote 的規則（含 D10 的區段判斷）、讀取順序與它們的測試；CLI 的呼叫端與測試；Desktop 的 Rust 端、前端的 marker 比對與 PAT 說明；七組文件；`--pat` 的讀法（D8）；存取金鑰登入找不到伺服器時兩端的訊息（D9）。
- 範圍外：Non-Goals 列的每一項；`speclink-server` 自己的 `origin_of`（同源檢查用，語意就是 origin）；下游參數與欄位的改名。

## Risks / Trade-offs

- [回歸：掛在網域根的憑證鍵或請求網址意外改變] → D1 的單元測試釘住「網域根的結果等於舊規則的結果」（含大小寫、結尾斜線、埠）；既有的 speclink-remote、CLI 與 Desktop 測試不修改斷言就要通過；沒有 golden 輸出受影響（沒有動詞輸出改變），仍以 `remote_verb_parity` 確認。
- [跨平台：金鑰圈帳號多了路徑裡的 `/`] → 帳號本來就含 `://`，macOS 鑰匙圈、Windows 認證管理員與 Linux 的 Secret Service 都把帳號當不透明的字串；規則只做字串處理，不碰檔案路徑，三個平台的結果相同。測試用記憶體版的憑證儲存，三個平台都跑得到。
- [Desktop 新增連線變嚴格：貼上帶頁面路徑的網址會連不上] → 這是支援前綴必然的代價；D6 讓 PAT 說明顯示實際使用的位址，連線列本來就顯示位址；入門文件寫明要填伺服器的位址。既有的連線不受影響。
- [發行者網址帶路徑、兩個位置的文件內容不同的登入服務會讀到另一份] → 兩份都要通過同樣的 issuer 逐字比對與端點檢查；文件寫明順序。只在 OpenID Connect 位置有文件的常見服務反而少一次請求。
- [靠網域根的特例轉送規則登入過的人升級後要重新登入、重新新增連線] → 人數極少（帶前綴的宿主現在還沒有正式部署）；文件寫明做法。
- [前端測試用的假 adapter 少了新方法] → 任務裡同批補上，搜尋實作 connections adapter 的每個測試替身。
- [規則的邊角：主機段含 `user:password@`、編碼過的斜線] → 規則不解讀這些，原樣保留在伺服器根；送出請求時由 HTTP 用戶端處理，和現在對連接 url 的處理一致。技能版本提示的記錄仍會去掉 `user:password@`（只看路徑之前的部分，路徑裡的 `@` 原樣保留）。sharp-edges 檢查列在任務裡。
- [連線網址以 `..` 爬出自己的伺服器根，把這個根的憑證帶到同一主機的另一台 Server（apply 期稽核發現並修正）] → HTTP 用戶端（ureq 2，WHATWG URL 規則）送出前會解掉 `..`、把 `%2e` 當成點、把反斜線當成 `/`、丟掉 tab 與換行；實測 `/team/api/speclink/v1/projects/../../../../../other` 會送到 `/other`。clone 下來的 repo 的 `.speclink.yaml` 可以帶這種網址。規則改成這種路徑得不出伺服器根：CLI 以整段網址當鍵（找不到憑證、回報未登入），Desktop 新增連線時拒絕。點在名稱裡（`team.v2`）與編碼過的斜線（`%2F`）用戶端原樣送出，不受影響。

- **marker 的專案代號用編碼過的 `/` 與 `..` 爬出伺服器根** → Desktop 把解碼後的專案代號原樣接進 `{伺服器根}/api/speclink/v1/projects/{代號}`（`apps/desktop/src-tauri/src/remote.rs`、`apps/desktop/src-tauri/src/lib.rs`），HTTP client 會解 `..`。代號是 `..%2F..%2F..%2F..%2F..%2Fother` 的 marker 在比對時屬於 `/team`，請求卻送到同主機的 `/other`，帶著 `/team` 的憑證。這條路徑在變更前就存在（前端也做百分比解碼），但那時同主機只有一個憑證，沒有洩漏的對象；伺服器根帶前綴後才有。緩解：`marker_location` 拒絕解碼後不是單一路徑區段的代號（規格 workspace-chooser 的情境「專案代號解碼後離開伺服器根的 marker 被拒絕」）。CLI 不受影響：CLI 不解碼專案代號，連線網址的 `..` 由 D1 的規則拒絕。
- [`--pat` 改成讀到第一個非空白行為止，有人以管線送多行內容給它] → 金鑰那一行以外的內容以前會被算進金鑰，那種金鑰登不進去，所以沒有可用的舊用法被打斷；腳本用的 `--token-stdin` 不改。
- [`--pat` 只按 Enter 不會結束指令] → 這是跳過空白行的代價；提示還在畫面上，使用者以 Ctrl-C 或 Ctrl-D 離開，Ctrl-D 時照舊回報 `empty token`。發版前的行為（讀到 stdin 結束）同樣不會因為一個 Enter 結束。
- [貼上多行時，金鑰之後的內容由 shell 執行] → 寫成已知限制（Non-Goals、規格 remote-auth 的同一條需求）。金鑰在第一個非空白行，已經被讀走，不會落到 shell。
- [`is_rewritten_before_it_is_sent` 擋的控制字元變多，伺服器根的結果改變] → 只多擋 U+0080 到 U+009F；D1 的範例表與網域根的測試不修改斷言就要通過，另加一條測試釘住這個範圍。
- [擋掉含 `%`、`?`、`#` 的專案代號，既有的 marker 打不開] → Server 發的專案代號不含這些字元；這種 marker 以前打開後請求送到的也不是它寫的專案。
- [把 404 與 405 一律當成「沒有伺服器」，蓋掉別的原因] → 身分查詢的兩個位置不帶專案代號，在 Speclink 伺服器上只會回 200、401 或 403；回 404 或 405 就是這個位址沒有這兩個路由。帶專案代號的動詞不走這條路，它們的 404 訊息不變。
- [`PatLoginOutcome` 多一個變體，漏掉使用點] → 三個使用點都是窮舉的 `match`，編譯會擋下；任務裡再搜尋一次確認沒有用 `_` 收掉的地方。

## Migration Plan

不需要資料搬移。部署就是發一版 CLI 與 Speclink Desktop；宿主不用升級引擎。要退回時裝回舊版即可：掛在網域根的憑證鍵沒有變，舊版照樣讀得到；帶前綴的伺服器根底下新存的憑證舊版讀不到，留在金鑰圈裡不影響其他條目。

## Open Questions

沒有待決的問題。
