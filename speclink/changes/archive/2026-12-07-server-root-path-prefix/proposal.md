## Why

內嵌了引擎的宿主要第一次正式部署，部署方式是「共用主機名底下的路徑前綴」：對外網址像 `https://host.example.com/team`，反向代理把前綴剝掉後轉給宿主。CLI 與 Speclink Desktop 把連線網址轉成「這是哪一台伺服器」時只留協定與主機（origin），路徑被丟掉，所以：

- CLI：登入前的探索、裝置登入、登入後的身分查詢、存取金鑰登入的檢查，都打到沒有前綴的位址，登入失敗。一般動詞本身帶完整網址，不受影響。
- Speclink Desktop：新增連線時前綴就被丟掉，之後每個請求都從主機名重組，完全連不上；它寫進 `.speclink.yaml` 的 `remote.url` 也沒有前綴。
- 同一個主機名底下的兩個宿主共用一組登入憑證；Desktop 的連線清單以 origin 去重，新增第二個宿主只會把第一筆改名。
- 瀏覽器登入先讀的登入服務文件位置在網域根，由占用根路徑的另一個 App 回答；它回 404 以外的任何內容時登入直接失敗。

路徑前綴底下的實機檢查（任務 6.1）另外找到兩個原本就有的問題，都落在這次的登入路徑上，一併修正：

- `speclink auth login --pat` 的提示請使用者貼上金鑰，但指令把 stdin 讀到結束才開始登入。使用者貼上後按 Enter，畫面沒有反應，要再按 Ctrl-D。
- 位址上沒有 Speclink 伺服器時（例如 Server 掛在 `/team`，位址卻填成網域根），用存取金鑰登入得到的訊息是「resource not found — run `speclink list` to check the name」。這句話是給一般動詞找不到變更時用的，看不出是位址填錯；Speclink Desktop 把它原樣顯示在存取金鑰輸入底下。這次支援路徑前綴之後，填錯前綴的人會變多。

品質關卡的第一輪檢查又找到兩個落在同一批程式上的問題，一併修正：

- `--pat` 只讀第一行之後，貼上的內容開頭帶空白行時，空的第一行被當成金鑰，登入以 `empty token` 失敗；真正的金鑰留在終端機的輸入裡，指令結束後被 shell 當成指令執行並寫進指令歷史。
- Speclink Desktop 檢查資料夾 remote 設定裡的專案代號時，沒有擋掉解碼後仍含 `%` 的代號（例如編碼兩次的 `..`）與 `?`、`#`。這類代號接進請求網址後，請求送到的不是設定寫的專案。這個檢查和伺服器根的檢查判斷同一件事，擋的字元卻不一樣。

目標使用者是用 CLI 與 Speclink Desktop 連到遠端專案的開發者，以及把宿主部署在共用主機名底下的維運人員。使用情境是連線與登入：`speclink link`、`speclink init --store remote`、`speclink auth login`，以及 Desktop 的「新增連線」與「開啟專案」。來源是討論 embedded-host-needs-14 的結論（來源文件的 K1）。

## What Changes

- **伺服器根取代 origin**：CLI 與 Desktop 改用同一條規則辨認伺服器。連線網址含 `/api/speclink/v1` 時只留它前面的部分；不含時整段路徑都算。協定與主機轉小寫，路徑的大小寫不變，結尾的 `/` 去掉；帶查詢或片段的位址被拒絕。
- **請求接在伺服器根後面**：登入方式的探索、裝置登入的端點、身分查詢、範圍清單、專案請求、事件串流，以及 Desktop 寫進 `.speclink.yaml` 的 `remote.url`。
- **憑證與連線以伺服器根區分**：金鑰圈條目、憑證檔的鍵、Desktop 連線清單的去重、CLI 的技能版本提示記錄。同一主機名、不同前綴的兩個宿主各有自己的憑證與連線。沒有退回舊鍵的讀法。
- **登入服務的文件換順序**：宣告的發行者網址帶路徑時，先讀發行者底下的 OpenID Connect 探索文件，回 404 才讀 RFC 8414 的位置；發行者沒有路徑時順序不變。其餘檢查不變。
- **Desktop 的資料夾比對**：資料夾的 remote 設定與已登入連線、所選連線的比對，從比 origin 改成比伺服器根；規則只在 Rust 端，前端不自己切網址。
- **Desktop 的存取金鑰提示帶出位址**：落到「請貼上存取金鑰」時，說明文字顯示這次連線實際使用的伺服器位址，讓連錯位址的人看得出來。
- **`--pat` 讀到金鑰那一行就登入**：`speclink auth login --pat` 把 stdin 的第一個非空白行當作金鑰，讀到它的換行就開始登入；開頭的空白行跳過，金鑰那一行之後的內容不讀。`--token-stdin` 照舊讀到 stdin 結束。
- **Desktop 的專案代號檢查補齊並只留一份**：資料夾 remote 設定裡的專案代號解碼後含 `?`、`#`、`%` 時也被拒絕；「能不能原樣接進請求網址」的判斷移到 speclink-remote，和伺服器根的檢查共用同一組規則。
- **找不到伺服器時指出位址**：存取金鑰登入的身分查詢在伺服器根底下的兩個位置都回 404 或 405 時，CLI 與 Desktop 改成指出那個伺服器位址，不再叫使用者執行 `speclink list`。金鑰被拒絕（401、403）與其他失敗的訊息不變。
- **文件**：SDK 文件改寫「不能掛到別的前綴」那一句並寫明發行者帶路徑時的讀取順序；設定文件、遠端入門、動詞參考、部署文件與產品現況同步。

**相容性影響**

- 掛在網域根的伺服器：伺服器根與現在的 origin 逐字相同。憑證的鍵、Desktop 的連線清單、每個請求的網址、CLI 的 stdout、stderr 與 exit code 都不變，不用搬資料、不用重新登入。
- 沒有新增或移除子指令、旗標與 `--json` 欄位。stdin 用法只有一處改變：`--pat` 從讀到 stdin 結束改成讀到第一個非空白行為止（見下一項）。
- 會變的行為：
  - 連線網址帶路徑前綴時，`speclink auth login`（四種旗標）從失敗變成可用；`not logged in to …`、`Not logged in to …` 這類訊息裡的位址帶前綴。
  - 曾經靠網域根的特例轉送規則登入、之後改用帶前綴網址的人，要重新登入一次。
  - Desktop「新增連線」不再丟掉路徑：貼上帶頁面路徑的網址（例如 `https://team.example.com/admin/projects`）會被當成伺服器根而連不上，要改貼伺服器的位址。已經存在的連線不受影響。
  - 發行者網址帶路徑的登入服務：第一個請求的位置改變；兩個位置都有文件、內容不同的登入服務會讀到另一份。
  - `speclink auth login --pat`：貼上金鑰後按 Enter 就登入，不用再按 Ctrl-D。開頭的空白行照舊不算（以前讀完整段再去掉頭尾空白，結果相同）；只按 Enter 不會結束指令，指令繼續等輸入，以 Ctrl-C 或 Ctrl-D 離開。以管線送入多行內容的人，金鑰那一行之後的內容不再算進金鑰（以前整段都算，這種金鑰本來就登不進去）。已知限制：在終端機貼上多行時，金鑰那一行之後的內容留在終端機，由 shell 讀到。
  - Desktop 開啟資料夾：remote 設定的專案代號解碼後含 `?`、`#` 或 `%` 時，從「開得起來但請求送到別的專案」變成顯示開啟失敗。Server 發的專案代號不含這些字元。
  - 伺服器位址或連接 url 的路徑含 U+0080 到 U+009F 的控制字元時，得不出伺服器根（以前只擋 ASCII 的控制字元）。
  - 存取金鑰登入時位址上沒有 Speclink 伺服器：CLI 的 stderr 從「resource not found — run `speclink list` to check the name」改成指出伺服器位址的一句；Desktop 的錯誤從同一句英文改成含位址的繁體中文。掛在網域根的伺服器也適用，exit code 仍然非 0。
- 設定欄位：`.speclink.yaml` 的 `remote.url` 沒有新欄位；它的值現在可以在 `/api/speclink/v1` 前面帶路徑前綴。
- 生成的技能與 Agent 指令不受影響。

**三種形態的結果**

- 本機專案：不適用，沒有伺服器。
- 連到遠端的 checkout：可用。CLI 與 Desktop 可以在路徑前綴底下登入、連線、收事件。
- 沒有本機規格檔的內嵌宿主：宿主套件與引擎不用改；反向代理剝掉前綴後，HTTP 入口收到的仍是 `/api/speclink/v1/…`。宿主把帶前綴的對外網址給使用者即可。
- 這次不做：示範用 server（`speclink-server`）與它的網頁不支援掛在路徑前綴底下，寫成已知缺口。

## Capabilities

掃過的既有規格：remote-auth、desktop-connections、workspace-chooser、client-protocol、user-documentation 要改；remote-connection（link 與 init 兩個指令照樣原樣寫入網址）、server-event-stream 與 remote-workspace-data（相對路徑接在專案的 API 位址後面，完整網址只接受同一個 origin）、host-kit（入口的路徑不變）確認不用改。

### New Capabilities

(none)

### Modified Capabilities

- `client-protocol`: 新增「伺服器根由連線網址得出」——規則、範例，以及用戶端的請求接在它後面。
- `remote-auth`: 憑證改以伺服器根為鍵（修改「PAT 登入與憑證儲存」的定義句，新增一條需求寫明各種登入與登出的請求與鍵）；「瀏覽器登入」改寫讀取登入服務文件的順序；新增 `--pat` 以第一個非空白行為準的需求，以及存取金鑰登入找不到伺服器時 stderr 指出伺服器根的需求。
- `desktop-connections`: 「connection registry 不含 secret 且跨重啟保留」改以伺服器根存放與去重；新增存取金鑰提示帶出位址的需求；新增存取金鑰登入找不到伺服器時錯誤顯示該位址的需求。
- `workspace-chooser`: 新增資料夾的 remote 設定以伺服器根比對與寫入的需求（含專案代號能不能原樣接進請求網址的判定）。
- `user-documentation`: 新增文件說明路徑前綴的用法、限制與登入服務文件的讀取順序。

## Impact

- Affected specs: client-protocol、remote-auth、desktop-connections、workspace-chooser、user-documentation
- Affected crates／apps: speclink-remote（規則與登入）、speclink-cli（呼叫端）、apps/desktop（Tauri 殼與前端）；speclink-core、speclink-host、speclink-protocol、speclink-server、speclink-node 不改
- Affected code:
  - Modified:
    - `crates/protocol/speclink-remote/src/auth.rs`
    - `crates/protocol/speclink-remote/src/login.rs`
    - `crates/protocol/speclink-remote/src/discovery.rs`
    - `crates/protocol/speclink-remote/src/oauth.rs`
    - `crates/protocol/speclink-remote/tests/it/auth_store.rs`
    - `crates/protocol/speclink-remote/tests/it/login_methods.rs`
    - `crates/protocol/speclink-remote/tests/it/browser_login.rs`
    - `crates/adapters/speclink-cli/src/remote_base.rs`
    - `crates/adapters/speclink-cli/src/skill_notice.rs`
    - `crates/adapters/speclink-cli/src/verbs/connection.rs`
    - `crates/adapters/speclink-cli/tests/it/auth_login_methods.rs`
    - `Cargo.lock`
    - `apps/desktop/src-tauri/Cargo.toml`
    - `apps/desktop/src-tauri/src/connections.rs`
    - `apps/desktop/src-tauri/src/lib.rs`
    - `apps/desktop/src-tauri/tests/it/connections.rs`
    - `apps/desktop/src-tauri/tests/it/login_orchestration.rs`
    - `apps/desktop/src/store.ts`
    - `apps/desktop/src/adapter/connections.ts`
    - `apps/desktop/src/components/connectionLogin.tsx`
    - `apps/desktop/src/components/ServersPanel.tsx`
    - `apps/desktop/src/components/WorkspaceChooser.tsx`
    - `apps/desktop/src/i18n/messages.ts`
    - `apps/desktop/src/__tests__/helpers/adapterFakes.ts`
    - `apps/desktop/src/__tests__/remoteOpen.test.ts`
    - `apps/desktop/src/__tests__/remoteResilience.test.tsx`
    - `apps/desktop/src/__tests__/serversPanel.test.tsx`
    - `apps/desktop/src/__tests__/store.test.ts`
    - `apps/desktop/src/__tests__/workspaceChooser.test.tsx`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/configuration.md`
    - `docs/configuration.zh-TW.md`
    - `docs/remote-getting-started.md`
    - `docs/remote-getting-started.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/server-deployment.md`
    - `docs/server-deployment.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
  - New: (none)
  - Removed: (none)
