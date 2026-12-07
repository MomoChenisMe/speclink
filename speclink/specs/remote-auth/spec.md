# remote-auth Specification

## Purpose

CLI 對 remote server 的認證：PAT 登入與裝置授權登入兩條路徑、憑證的儲存與四層解析階梯（SPECLINK_TOKEN 環境變數 → 金鑰圈 refresh credential → 金鑰圈 PAT → 憑證檔 PAT）、憑證失效時的處理，以及登出。本 capability 保證某一層不可用時靜默續探下一層而非讓動詞失敗，且同機共用 credential family 的多個程序在換發 token 時序列化進行、不會互相把對方的憑證換掉。

## Requirements

### Requirement: PAT 登入與憑證儲存

speclink auth login --pat SHALL 互動接受 PAT 輸入；speclink auth login --token-stdin SHALL 自 stdin 讀取 PAT（CI／腳本用），其 stdin 用法、提示與成功時的輸出格式 SHALL 維持不變。兩者 SHALL 先以不限定專案的身分查詢確認 PAT 有效——PAT 有效但使用者不是該專案成員時登入 SHALL 成功，權限不足由之後的動詞回報——再依連接 url 的伺服器根（client-protocol「伺服器根由連線網址得出」）將 PAT 存入 OS 金鑰圈；金鑰圈不可用（無服務或存取被拒）時 SHALL 改存入使用者層級設定目錄的憑證檔（Unix 檔案權限 0600）。兩者 SHALL NOT 將憑證寫入專案 repo 內的任何檔案，SHALL NOT 先探索 server 宣告的登入方式。PAT 登入成功時 SHALL 清除該 origin 的金鑰圈 refresh 與 access token 快取條目。既有憑證檔中的 PAT SHALL 照常可讀，SHALL NOT 被搬移。--browser、--device、--pat、--token-stdin 四個旗標中任兩個同時給定 SHALL 以非 0 exit code 拒絕。環境變數 SPECLINK_TOKEN 存在時 SHALL 優先於所有其他憑證來源。speclink auth status SHALL 查驗當前解析所得憑證並顯示身分與 repo 驗證結果，且 SHALL 標示憑證來源層：人眼輸出增列來源描述，--json 新增 credentialSource 欄位（string，值域 env、keychain_refresh、keychain_pat、credentials_file），既有欄位不變。本 capability 的需求與情境所稱的 origin SHALL 指連接 url 的伺服器根。

#### Scenario: --pat 登入後憑證落於使用者目錄
- **WHEN** 於 remote 模式專案執行 speclink auth login --pat 並提供有效 PAT
- **THEN** 憑證寫入 OS 金鑰圈的 PAT 條目（專案 repo 內無任何新增或變更的檔案，憑證檔無新增內容），指令顯示登入成功與身分資訊，exit code 0；speclink auth status --json 的 credentialSource 為 keychain_pat

#### Scenario: SPECLINK_TOKEN 覆寫憑證檔
- **WHEN** 憑證檔含某 token A，環境變數 SPECLINK_TOKEN 設為 token B，執行 speclink auth status
- **THEN** 查驗以 token B 進行，--json 的 credentialSource 為 env

#### Scenario: 未登入的狀態查詢
- **WHEN** 無環境變數、金鑰圈無任何條目、無憑證檔，執行 speclink auth status
- **THEN** 顯示未登入狀態與 speclink auth login 指引，exit code 非 0

#### Scenario: auth status 標示金鑰圈來源
- **WHEN** 金鑰圈存有有效 refresh credential（desktop 登入所建），無環境變數，執行 speclink auth status --json
- **THEN** payload 含 credentialSource 欄位且值為 keychain_refresh，身分資訊照常顯示

#### Scenario: 旗標互斥
- **WHEN** 執行 speclink auth login --pat --token-stdin
- **THEN** exit code 非 0，stderr 說明兩旗標互斥，不進入任何登入流程

#### Scenario: 金鑰圈不可用時 PAT 存入憑證檔

- **WHEN** 平台無金鑰圈服務，執行 speclink auth login --token-stdin 並由 stdin 提供有效 PAT
- **THEN** 憑證寫入使用者層級設定目錄的憑證檔（Unix 檔案權限 0600），exit code 0；speclink auth status --json 的 credentialSource 為 credentials_file

#### Scenario: CLI 以 PAT 登入後 desktop 視為已登入

- **WHEN** 於有金鑰圈的機器以 speclink auth login --pat 對某 origin 登入成功，之後開啟 desktop 的伺服器頁
- **THEN** 該 origin 的連線列顯示已登入

#### Scenario: 既有憑證檔的 PAT 照常可用

- **WHEN** 憑證檔存有升級前寫入的有效 PAT，金鑰圈無任何條目，執行 speclink list
- **THEN** 指令以憑證檔 PAT 成功；憑證檔內容不變，金鑰圈無新增條目

#### Scenario: 無效的 PAT 不留憑證

- **WHEN** 執行 speclink auth login --token-stdin 並提供 server 不接受的 PAT
- **THEN** exit code 非 0，stderr 說明認證失敗；金鑰圈與憑證檔皆無新增內容


<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: 憑證失效的處理
remote 動詞收到未授權回應時：憑證來源為金鑰圈 refresh 者，CLI SHALL 以同一 credential family 換發重試恰一次，換發成功即以新憑證完成該動詞、無任何使用者可見的登入提示；換發被 server 拒絕（family 已撤銷）SHALL 清除該 origin 的金鑰圈 refresh 與 access token 快取條目、以非 0 exit code 結束並提示 speclink auth login。憑證來源為其他層（環境變數、PAT）時 SHALL 維持既有行為：非 0 exit code、提示重新登入、不重試。單次動詞執行內 SHALL NOT 靜默改用其他憑證來源。

#### Scenario: token 撤銷後的動詞行為
- **WHEN** 憑證來源為 PAT 且已被 server 撤銷，執行 speclink list
- **THEN** exit code 非 0，stderr 單行訊息說明認證失效並提示 speclink auth login，指令不重試

#### Scenario: access token 到期的靜默換發
- **WHEN** 金鑰圈 access token 快取已到期但 refresh credential 有效，執行 speclink list --json
- **THEN** 指令成功輸出，過程無任何登入提示，金鑰圈 refresh 與 access token 條目已更新為新值

#### Scenario: refresh family 撤銷後的動詞行為
- **WHEN** 憑證來源為金鑰圈 refresh 且其 family 已被 server 撤銷，憑證檔另存有效 PAT，執行 speclink list
- **THEN** exit code 非 0 並提示 speclink auth login，金鑰圈 refresh 與 access token 條目被清除，該次執行不改用憑證檔 PAT；再次執行 speclink list 時以憑證檔 PAT 成功


<!-- @trace
source: cli-desktop-credential-sharing
updated: 2026-07-29
code:
  - Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/connections.rs
  - apps/desktop/src-tauri/src/credentials.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/common/mod.rs
  - apps/desktop/src-tauri/tests/connections.rs
  - apps/desktop/src-tauri/tests/event_manager.rs
  - apps/desktop/src-tauri/tests/login_orchestration.rs
  - apps/desktop/src-tauri/tests/migration.rs
  - apps/desktop/src-tauri/tests/phase3_chain.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src-tauri/tests/remote_runtime.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_connect.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/auth.rs
  - crates/speclink-remote/src/credentials.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/src/login.rs
  - crates/speclink-remote/src/refresh.rs
  - crates/speclink-remote/tests/auth_store.rs
  - crates/speclink-remote/tests/credential_ladder.rs
  - crates/speclink-remote/tests/device_login_flow.rs
  - crates/speclink-remote/tests/reauth_retry.rs
  - crates/speclink-remote/tests/refresh_lock.rs
-->

---
### Requirement: 裝置授權登入

speclink auth login 帶 --device 時，或於互動 TTY 且無旗標而依「登入方式的探索與選擇」選到裝置授權時，SHALL 走裝置授權：向 server 發起授權，stdout SHALL 印出 verification URL 與 user code（供任一裝置核准），可開啟瀏覽器的環境 SHALL 同時開啟核准頁；之後依 server 宣告的最小間隔輪詢。核准後 SHALL 將 refresh credential 與短效 access token（連同到期時刻）存入 OS 金鑰圈、顯示登入身分資訊、exit code 0，SHALL NOT 寫入憑證檔，並 SHALL 清除該 origin 的金鑰圈 PAT 條目。被拒絕與逾期 SHALL 以非 0 exit code 結束且訊息可區分兩者。server 不支援裝置授權 SHALL 以非 0 exit code 結束並指引 --pat。非互動（無 TTY）且無旗標 SHALL 以非 0 exit code 結束並指引 --token-stdin。OS 金鑰圈不可用（無服務或存取被拒）時 SHALL 以非 0 exit code 結束、說明 refresh credential 不落明文檔並指引 --pat 或 SPECLINK_TOKEN。

#### Scenario: 互動裝置授權完整流程
- **WHEN** 對沒有宣告登入方式的 server，於互動 TTY 執行 speclink auth login，於核准頁完成核准
- **THEN** stdout 曾印出 verification URL 與 user code，核准後顯示身分資訊、exit code 0；金鑰圈存有該 origin 的 refresh credential 與 access token 條目，憑證檔無新增內容

#### Scenario: 核准被拒
- **WHEN** 於互動 TTY 執行 speclink auth login，使用者於核准頁拒絕
- **THEN** exit code 非 0，stderr 訊息說明被拒絕（與逾期訊息可區分），金鑰圈無新增條目

#### Scenario: 非互動且無旗標
- **WHEN** stdin 非 TTY 且不帶任何旗標執行 speclink auth login
- **THEN** exit code 非 0，stderr 指引使用 --token-stdin，不發起任何網路請求

#### Scenario: 金鑰圈不可用時拒絕裝置授權
- **WHEN** 平台無金鑰圈服務，於互動 TTY 執行 speclink auth login
- **THEN** exit code 非 0，stderr 說明無法安全儲存 refresh credential 並指引 --pat 或 SPECLINK_TOKEN，未發起裝置授權

#### Scenario: --device 指定裝置授權

- **WHEN** server 宣告支援瀏覽器登入與裝置授權，於互動 TTY 執行 speclink auth login --device
- **THEN** stdout 印出 verification URL 與 user code，沒有開啟登入服務的授權網址；核准後 exit code 0

#### Scenario: 對沒有宣告的 server 輸出不變

- **WHEN** server 對登入方式的探索回應 404，於互動 TTY 執行 speclink auth login 並完成核准，核准後的身分查詢成功
- **THEN** stdout、stderr 與 exit code 和這個需求修改前逐位元相同


<!-- @trace
source: client-browser-login
updated: 2026-11-12T10:49:31+08:00
-->

---
### Requirement: 憑證解析階梯
remote 動詞與 auth status SHALL 依固定順序解析憑證：SPECLINK_TOKEN 環境變數 → 金鑰圈 refresh credential（經 access token 快取與換發）→ 金鑰圈 PAT → 憑證檔 PAT。某層不可用（平台無金鑰圈服務、金鑰圈存取被拒、條目不存在）SHALL 靜默續探下一層，SHALL NOT 因金鑰圈不可用而使動詞失敗。四層皆無憑證 SHALL 以非 0 exit code 報未登入並指引 speclink auth login。

#### Scenario: desktop 登入後 CLI 免登入
- **WHEN** desktop 已對某 origin 完成裝置授權登入（金鑰圈存有 refresh credential），同機以無環境變數、無憑證檔的狀態執行 speclink list --json
- **THEN** 指令成功輸出，全程無任何登入提示

##### Example: 共享後的首個動詞
- **GIVEN** desktop 剛完成對 http://localhost:8080 的裝置授權登入，CLI 從未執行過 auth login
- **WHEN** 執行 speclink workflow-config show --json
- **THEN** 指令輸出 workflow config 的 JSON，exit code 0，stderr 無 Not logged in 訊息

#### Scenario: 無金鑰圈平台回退憑證檔
- **WHEN** 平台無金鑰圈服務（headless CI），憑證檔存有有效 PAT，執行 speclink list
- **THEN** 指令以憑證檔 PAT 成功，stderr 無任何金鑰圈相關錯誤

#### Scenario: 環境變數優先於金鑰圈
- **WHEN** SPECLINK_TOKEN 設為有效 token，金鑰圈同時存有另一身分的 refresh credential，執行 speclink auth status
- **THEN** 顯示環境變數 token 的身分，credentialSource 為 env

<!-- @trace
source: cli-desktop-credential-sharing
updated: 2026-07-29
code:
  - Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/connections.rs
  - apps/desktop/src-tauri/src/credentials.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/common/mod.rs
  - apps/desktop/src-tauri/tests/connections.rs
  - apps/desktop/src-tauri/tests/event_manager.rs
  - apps/desktop/src-tauri/tests/login_orchestration.rs
  - apps/desktop/src-tauri/tests/migration.rs
  - apps/desktop/src-tauri/tests/phase3_chain.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src-tauri/tests/remote_runtime.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_connect.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/auth.rs
  - crates/speclink-remote/src/credentials.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/src/login.rs
  - crates/speclink-remote/src/refresh.rs
  - crates/speclink-remote/tests/auth_store.rs
  - crates/speclink-remote/tests/credential_ladder.rs
  - crates/speclink-remote/tests/device_login_flow.rs
  - crates/speclink-remote/tests/reauth_retry.rs
  - crates/speclink-remote/tests/refresh_lock.rs
-->

---
### Requirement: 共用 credential family 與換發序列化
同機同 origin 的 desktop 與 CLI SHALL 讀寫同一金鑰圈 refresh 條目（單一 credential family）。refresh 換發與裝置授權登入的 credential 寫入 SHALL 以使用者設定目錄下的獨立鎖檔跨行程序列化：併發的換發需求 SHALL 恰產生一次 server 端換發，SHALL NOT 觸發 server 的 reuse 偵測（整族撤銷）。短效 access token SHALL 連同到期時刻快取於金鑰圈；未到期時 SHALL 直接使用而不發起換發請求。取得鎖後 SHALL 重讀 access token 快取，先行者已換新時 SHALL 複用其結果而非再次換發。等待鎖 SHALL 有時間上限，逾時 SHALL 以錯誤結束並指出疑似有其他行程長時間持鎖，SHALL NOT 無限期阻塞。

#### Scenario: 併發換發僅一次
- **WHEN** access token 快取已到期，兩個行程同時執行 remote 動詞
- **THEN** server 僅收到一次換發請求，兩個動詞皆成功，無任何一方收到認證失效錯誤

#### Scenario: 等待鎖逾時不無限阻塞
- **WHEN** 鎖被另一行程長時間持有，本行程需要換發
- **THEN** 於時間上限內以錯誤結束，訊息指出疑似有其他 speclink 行程長時間持鎖，指令不無限期停住

#### Scenario: 快取未到期不換發
- **WHEN** access token 快取未到期，連續執行多個 remote 動詞
- **THEN** server 未收到任何換發請求，各動詞皆成功

#### Scenario: desktop 與 CLI 交錯使用不互相登出
- **WHEN** desktop 與 CLI 對同 origin 交錯執行多輪需認證的操作（各自觸發過換發）
- **THEN** 兩端全程無認證失效錯誤，金鑰圈始終存有可用的 refresh credential

<!-- @trace
source: cli-desktop-credential-sharing
updated: 2026-07-29
code:
  - Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/connections.rs
  - apps/desktop/src-tauri/src/credentials.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/common/mod.rs
  - apps/desktop/src-tauri/tests/connections.rs
  - apps/desktop/src-tauri/tests/event_manager.rs
  - apps/desktop/src-tauri/tests/login_orchestration.rs
  - apps/desktop/src-tauri/tests/migration.rs
  - apps/desktop/src-tauri/tests/phase3_chain.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src-tauri/tests/remote_runtime.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/remote_connect.rs
  - crates/speclink-remote/Cargo.toml
  - crates/speclink-remote/src/auth.rs
  - crates/speclink-remote/src/credentials.rs
  - crates/speclink-remote/src/lib.rs
  - crates/speclink-remote/src/login.rs
  - crates/speclink-remote/src/refresh.rs
  - crates/speclink-remote/tests/auth_store.rs
  - crates/speclink-remote/tests/credential_ladder.rs
  - crates/speclink-remote/tests/device_login_flow.rs
  - crates/speclink-remote/tests/reauth_retry.rs
  - crates/speclink-remote/tests/refresh_lock.rs
-->

---
### Requirement: 登出

speclink auth logout：金鑰圈存有裝置授權的 refresh credential 時 SHALL 呼叫 server 撤銷其 credential family；存有瀏覽器登入的 refresh credential 且登入時取得的標準文件列有撤銷端點時 SHALL 向該端點送出撤銷請求，之後 SHALL 清除該 origin 的所有本機憑證——金鑰圈的 refresh、access token 快取與 PAT 條目，及憑證檔中該 origin 的條目；server 端的 PAT SHALL NOT 被撤銷。成功 SHALL exit code 0 並顯示已登出的 origin。該 origin 全無本機憑證時 SHALL 以非 0 exit code 報未登入。撤銷請求網路失敗時 SHALL 仍清除本機憑證、exit code 0，並於 stderr 警告 server 端 family 未撤銷。

#### Scenario: 登出撤銷 family 並清除本機憑證
- **WHEN** 金鑰圈存有 refresh credential 與 access token 快取、憑證檔存有同 origin PAT，執行 speclink auth logout
- **THEN** server 收到撤銷請求，金鑰圈該 origin 條目與憑證檔該 origin 條目皆被清除，exit code 0；desktop 對同 origin 的下一次操作回到未登入狀態

#### Scenario: 未登入時登出
- **WHEN** 該 origin 無任何本機憑證，執行 speclink auth logout
- **THEN** exit code 非 0，stderr 顯示未登入

#### Scenario: 撤銷請求網路失敗
- **WHEN** 金鑰圈存有 refresh credential 但 server 不可達，執行 speclink auth logout
- **THEN** 本機憑證仍被清除，exit code 0，stderr 警告 server 端 credential family 未被撤銷

#### Scenario: 登出瀏覽器登入的憑證

- **WHEN** 金鑰圈存有瀏覽器登入的 refresh credential，登入服務的標準文件列有撤銷端點，執行 speclink auth logout
- **THEN** 登入服務的撤銷端點收到該 refresh token 的撤銷請求；金鑰圈該 origin 的 refresh 與 access token 快取條目被清除；exit code 0

#### Scenario: 登入服務沒有撤銷端點

- **WHEN** 金鑰圈存有瀏覽器登入的 refresh credential，登入服務的標準文件沒有撤銷端點，執行 speclink auth logout
- **THEN** 不送出任何撤銷請求；本機憑證被清除；exit code 0


<!-- @trace
source: client-browser-login
updated: 2026-11-12T10:49:31+08:00
-->

---
### Requirement: 登入方式的探索與選擇

speclink auth login 不帶 --pat 與 --token-stdin 時 SHALL 在登入前向 server 送出一個不帶憑證的探索請求（API 根底下的 auth-methods），取得 server 宣告支援的登入方式：browser（瀏覽器登入）、device（裝置授權）、token（存取金鑰）。不認得的方式名稱 SHALL 被略過。沒有指定旗標時 SHALL 在宣告的方式裡依固定順序選第一個：browser、device、token；這個順序 SHALL NOT 隨回應裡的排列改變。選到 token 時 SHALL 以非 0 exit code 結束並指引 --pat 或 --token-stdin。server 對探索回應 404 或 405 時視為沒有宣告，SHALL 維持既有行為：走裝置授權，server 不支援裝置授權時指引 --pat。探索回應其他錯誤狀態或 server 不可達時 SHALL 以非 0 exit code 報連線錯誤，SHALL NOT 改用任何登入方式。帶 --browser 或 --device 而 server 有宣告但不含該方式時 SHALL 以非 0 exit code 結束，stderr SHALL 列出 server 支援的方式。帶 --browser 而 server 沒有宣告時 SHALL 以非 0 exit code 結束並說明這台 server 沒有宣告瀏覽器登入。宣告含 browser 但缺少發行者網址或用戶端識別時 SHALL 視為沒有宣告 browser。

#### Scenario: 宣告瀏覽器登入與裝置授權時選瀏覽器登入

- **WHEN** server 宣告 methods 為 device、browser（browser 帶發行者網址與用戶端識別），於互動 TTY 執行 speclink auth login
- **THEN** 走瀏覽器登入：stdout 印出登入服務的授權網址，沒有印出 user code

#### Scenario: 只宣告存取金鑰

- **WHEN** server 宣告 methods 只有 token，於互動 TTY 執行 speclink auth login
- **THEN** exit code 非 0，stderr 指引 --pat 或 --token-stdin；沒有發起裝置授權

#### Scenario: 沒有宣告時維持既有行為

- **WHEN** server 對探索回應 404，於互動 TTY 執行 speclink auth login
- **THEN** 走裝置授權，流程與輸出和既有行為相同

#### Scenario: 探索失敗不猜

- **WHEN** server 對探索回應 500，於互動 TTY 執行 speclink auth login
- **THEN** exit code 非 0，stderr 說明連線錯誤；沒有發起任何登入流程

#### Scenario: 指定的方式不被支援

- **WHEN** server 宣告 methods 只有 device，執行 speclink auth login --browser
- **THEN** exit code 非 0，stderr 說明這台 server 不支援瀏覽器登入並列出 device；沒有開啟瀏覽器

#### Scenario: 對沒有宣告的 server 指定瀏覽器登入

- **WHEN** server 對探索回應 404，執行 speclink auth login --browser
- **THEN** exit code 非 0，stderr 說明這台 server 沒有宣告瀏覽器登入

#### Scenario: 不認得的方式被略過

- **WHEN** server 宣告 methods 為 passkey、device，於互動 TTY 執行 speclink auth login
- **THEN** 走裝置授權，沒有因為 passkey 而報錯

#### Scenario: 非互動且無旗標不探索

- **WHEN** stdin 非 TTY 且不帶任何旗標執行 speclink auth login
- **THEN** exit code 非 0，stderr 指引使用 --token-stdin，不發起任何網路請求

<!-- @trace
source: client-browser-login
updated: 2026-11-12T10:49:31+08:00
-->

---
### Requirement: 瀏覽器登入

選到瀏覽器登入時，CLI SHALL 依 server 宣告的發行者網址取得登入服務的標準文件（位置與順序見本需求的清單），並 SHALL 在使用前確認：文件的 issuer 與宣告的發行者網址完全相同、含授權端點與 token 端點、列有支援的 PKCE 方式時含 S256；任一項不符 SHALL 以非 0 exit code 結束並指出是哪一項。發行者、授權端點與 token 端點 SHALL 是 https，主機為本機位址時例外。CLI SHALL 在 127.0.0.1 的一個由作業系統指定的埠等待回呼，回呼位址 SHALL 是 `http://127.0.0.1:<埠>/callback`，SHALL NOT 使用 localhost。授權請求 SHALL 帶 PKCE 的 S256 challenge 與一個隨機的 state；CLI SHALL 於 stdout 印出授權網址，並在可開啟瀏覽器的環境同時開啟它。回呼的 state 與送出的不同時 SHALL 不接受該回呼並繼續等待。收到有效的回呼後 SHALL 以授權碼與 PKCE verifier 向 token 端點換取 token，SHALL NOT 送出任何用戶端密鑰。成功後 SHALL 將 refresh credential 與短效 access token（連同到期時刻）存入 OS 金鑰圈、清除該 origin 的金鑰圈 PAT 條目、顯示登入身分資訊、exit code 0，SHALL NOT 寫入憑證檔；speclink auth status 的 credentialSource SHALL 是 keychain_refresh。使用者在登入服務拒絕、300 秒內沒有回呼、token 端點拒絕，SHALL 各以非 0 exit code 結束且訊息可區分，金鑰圈 SHALL 無新增條目。OS 金鑰圈不可用時 SHALL 在開啟瀏覽器之前以非 0 exit code 結束並指引 --pat 或 SPECLINK_TOKEN。之後 access token 到期時 SHALL 以 refresh credential 向登入服務的 token 端點換新，換新的序列化、快取與「未授權時重試恰一次」的規則 SHALL 與裝置授權的 refresh credential 相同；登入服務拒絕換新時 SHALL 清除該 origin 的金鑰圈 refresh 與 access token 快取條目並提示 speclink auth login。回應瀏覽器的頁面 SHALL NOT 含授權碼或任何 token。

讀取標準文件的位置與順序：

- 發行者網址沒有路徑：先讀 RFC 8414 的位置；該位置回應 404 時改讀 OpenID Connect 的探索文件。
- 發行者網址帶路徑：先讀發行者網址後面接 `/.well-known/openid-configuration` 的位置；該位置回應 404 時改讀 RFC 8414 的位置（`/.well-known/oauth-authorization-server` 插在主機與路徑之間）。
- 第一個位置回應 404 以外的結果（其他狀態碼、轉址、不是 JSON 的內容、連不上）時，CLI SHALL 以非 0 exit code 結束，SHALL NOT 改讀另一個位置。
- 不論讀到哪一個位置的文件，前述的確認 SHALL 全部照做。

#### Scenario: 瀏覽器登入完整流程

- **WHEN** server 宣告瀏覽器登入，於互動 TTY 執行 speclink auth login，使用者在瀏覽器完成登入
- **THEN** stdout 曾印出授權網址，網址含 code_challenge_method=S256、state 與指向 127.0.0.1 某個埠的 redirect_uri；完成後顯示身分資訊、exit code 0；金鑰圈存有該 origin 的 refresh credential 與 access token 條目，憑證檔無新增內容

#### Scenario: 使用者在登入服務拒絕

- **WHEN** 瀏覽器登入等待回呼時，登入服務以 error=access_denied 回呼
- **THEN** exit code 非 0，stderr 說明被拒絕（與逾時訊息可區分），金鑰圈無新增條目

#### Scenario: 逾時

- **WHEN** 瀏覽器登入開始後 300 秒內沒有收到有效的回呼
- **THEN** exit code 非 0，stderr 說明逾時，金鑰圈無新增條目，本機的埠已關閉

#### Scenario: state 不符的回呼不被接受

- **WHEN** 等待回呼時先收到一個 state 錯誤的回呼，之後收到 state 正確的回呼
- **THEN** 第一個回呼得到錯誤回應且登入沒有結束；第二個回呼完成登入

#### Scenario: 標準文件的 issuer 不符

- **WHEN** 登入服務的標準文件裡 issuer 與 server 宣告的發行者網址不同
- **THEN** exit code 非 0，stderr 指出 issuer 不符；沒有開啟瀏覽器

#### Scenario: 只有 OpenID Connect 探索文件的登入服務

- **WHEN** 登入服務對 RFC 8414 的位置回應 404，但提供 OpenID Connect 的探索文件
- **THEN** 瀏覽器登入照常完成

#### Scenario: 不支援 S256 的登入服務

- **WHEN** 標準文件列出的 PKCE 方式只有 plain
- **THEN** exit code 非 0，stderr 指出登入服務不支援 S256；沒有開啟瀏覽器

#### Scenario: 發行者不是 https

- **WHEN** server 宣告的發行者網址是 http 且主機不是本機位址
- **THEN** exit code 非 0，stderr 指出發行者必須是 https

#### Scenario: 金鑰圈不可用時拒絕瀏覽器登入

- **WHEN** 平台無金鑰圈服務，server 宣告瀏覽器登入，於互動 TTY 執行 speclink auth login
- **THEN** exit code 非 0，stderr 說明無法安全儲存 refresh credential 並指引 --pat 或 SPECLINK_TOKEN；沒有開啟瀏覽器

#### Scenario: access token 到期的靜默換新

- **WHEN** 以瀏覽器登入後 access token 快取已到期但 refresh credential 有效，執行 speclink list --json
- **THEN** 指令成功輸出，過程無任何登入提示；登入服務的 token 端點收到一次 refresh_token 的請求；金鑰圈的條目已更新

#### Scenario: 併發換新僅一次

- **WHEN** 以瀏覽器登入後 access token 快取已到期，兩個行程同時執行 remote 動詞
- **THEN** 登入服務的 token 端點僅收到一次換新請求，兩個動詞皆成功

#### Scenario: 登入服務拒絕換新

- **WHEN** 以瀏覽器登入後 refresh credential 已被登入服務撤銷，執行 speclink list
- **THEN** exit code 非 0 並提示 speclink auth login；金鑰圈該 origin 的 refresh 與 access token 條目被清除

#### Scenario: 登入服務沒有發 refresh token

- **WHEN** token 端點的回應沒有 refresh token，登入完成後等到 access token 到期，執行 speclink list
- **THEN** 登入當下成功；到期後的指令以非 0 exit code 結束並提示 speclink auth login

#### Scenario: 發行者網址帶路徑時先讀發行者底下的位置

- **WHEN** server 宣告的發行者網址是 `https://host.example.com/team`，登入服務在 `https://host.example.com/team/.well-known/openid-configuration` 提供標準文件，於互動 TTY 執行 speclink auth login
- **THEN** 瀏覽器登入照常完成；沒有請求送到 `https://host.example.com/.well-known/oauth-authorization-server/team`

#### Scenario: 發行者網址帶路徑而只有 RFC 8414 的位置有文件

- **WHEN** server 宣告的發行者網址是 `https://id.example.com/realms/dev`，登入服務對 `https://id.example.com/realms/dev/.well-known/openid-configuration` 回應 404，並在 `https://id.example.com/.well-known/oauth-authorization-server/realms/dev` 提供標準文件
- **THEN** 瀏覽器登入照常完成

#### Scenario: 第一個位置回應 404 以外的結果

- **WHEN** server 宣告的發行者網址是 `https://host.example.com/team`，登入服務對 `https://host.example.com/team/.well-known/openid-configuration` 回應 500
- **THEN** exit code 非 0，stderr 指出讀不到登入服務的標準文件與那個位置；沒有請求送到 RFC 8414 的位置，也沒有開啟瀏覽器


<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: auth status 的憑證來源說明與多個 repo 的專案

`speclink auth status`（不帶 `--json`）SHALL 於 stdout 依序輸出身分一行與憑證來源一行；憑證來源一行的格式 SHALL 為兩個空白加 `Credential from: <來源說明>`。憑證來自金鑰圈的登入憑證（`--json` 的 credentialSource 為 keychain_refresh）時，來源說明 SHALL 為 `system keychain (login session, shared with the desktop app)`，SHALL NOT 指名登入方式——金鑰圈的條目不記錄它來自瀏覽器登入或裝置授權登入。這是刻意的變更：變更前這一行為 `system keychain (device login, shared with the desktop app)`。其他三種來源（環境變數、金鑰圈 PAT、憑證檔）的來源說明 SHALL 維持既有的位元級輸出。`--no-color` SHALL NOT 改變這兩行的文字。

專案註冊多個 repo 時，auth status SHALL 照常完成：remote section 有 repo 時 SHALL 輸出該 repo 的查驗結果（已註冊，或以 `! ` 開頭指出未註冊並列出可用註冊名的一行）；remote section 沒有 repo 時 SHALL 輸出一行以 `! ` 開頭、指引以 `speclink link <url> --repo <key>` 指名並列出全部可用註冊名的提示。兩種情況 exit code SHALL 為 0。

`speclink auth status --json` 的 payload SHALL 不變：`user.name`（string）、`user.handle`（string）、`credentialSource`（string，值為 env、keychain_refresh、keychain_pat、credentials_file 之一）；`--json` 下 SHALL NOT 輸出 repo 的查驗結果或提示。未登入、憑證被拒與不是專案成員時的訊息與非 0 exit code SHALL 維持既有行為。

#### Scenario: 瀏覽器登入後查看狀態

- **WHEN** 經瀏覽器登入完成後，於已連接的專案執行 speclink auth status
- **THEN** stdout 第二行為 `  Credential from: system keychain (login session, shared with the desktop app)`，不含 `device login`，exit code 為 0

#### Scenario: 多個 repo 的專案且已設定 repo

- **WHEN** 專案註冊 erp 與 crm 兩個 repo，remote section 的 repo 為 crm，以有效憑證執行 speclink auth status
- **THEN** stdout 含身分、憑證來源與 `Repo 'crm' is registered in this project`，exit code 為 0

#### Scenario: 多個 repo 的專案且沒有設定 repo

- **WHEN** 專案註冊 erp 與 crm 兩個 repo，remote section 沒有 repo，以有效憑證執行 speclink auth status
- **THEN** stdout 含身分、憑證來源，以及一行以 `! ` 開頭、含 `--repo`、erp 與 crm 的提示，exit code 為 0

#### Scenario: --json 的 payload 不變

- **WHEN** 金鑰圈存有登入憑證，於註冊多個 repo 的專案執行 speclink auth status --json
- **THEN** stdout 為單一 JSON 物件，含 user.name、user.handle 與值為 keychain_refresh 的 credentialSource，沒有其他欄位，也沒有 repo 的提示行

#### Scenario: 不是專案成員

- **WHEN** 憑證有效但使用者不是該專案的成員，執行 speclink auth status
- **THEN** exit code 非 0，stderr 為既有的 access denied 訊息，stdout 沒有身分與憑證來源

<!-- @trace
source: project-whoami-and-denied-state
updated: 2026-11-21T17:43:14+08:00
-->

---
### Requirement: 登入與憑證以伺服器根為準

CLI 的登入、憑證解析、換新與登出 SHALL 以連接 url 的伺服器根（client-protocol「伺服器根由連線網址得出」）辨認 Server 與它的憑證。

- 登入方式的探索、裝置授權的發起、輪詢、換發與撤銷、登入後的身分查詢與 PAT 登入的身分查詢 SHALL 送到伺服器根底下的對應路徑。
- 金鑰圈的 refresh、access token 快取與 PAT 條目，以及憑證檔的鍵 SHALL 以伺服器根區分。同一主機、不同路徑前綴的兩台 Server SHALL 各有自己的憑證；登入或登出其中一台 SHALL NOT 改變另一台的條目。
- 以伺服器根找不到憑證時，CLI SHALL NOT 改讀同一主機上別的伺服器根的條目（含沒有路徑前綴的那一個）。
- Server 掛在網域根時，金鑰圈條目的名稱與憑證檔的鍵 SHALL 與沒有這條需求時逐字相同；之前存下的憑證 SHALL 照常可用，SHALL NOT 需要重新登入。
- 訊息裡指出 Server 的位址 SHALL 是伺服器根。

這條需求 SHALL NOT 新增或移除任何子指令、旗標、stdin 用法與 `--json` 欄位；`--no-color` 的行為不變。

#### Scenario: 路徑前綴底下以 PAT 登入

- **WHEN** 連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，執行 speclink auth login --token-stdin 並由 stdin 提供有效 PAT
- **THEN** 身分查詢送到 `https://host.example.com/team/api/speclink/v1/whoami`；指令顯示登入成功與身分資訊，exit code 0；金鑰圈的 PAT 條目屬於 `https://host.example.com/team`；沒有請求送到 `https://host.example.com/api/speclink/v1/whoami`

#### Scenario: 路徑前綴底下的瀏覽器登入顯示身分

- **WHEN** 連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，server 宣告瀏覽器登入，於互動 TTY 執行 speclink auth login 並在瀏覽器完成登入
- **THEN** 登入方式的探索送到 `https://host.example.com/team/api/speclink/v1/auth-methods`，登入後的身分查詢送到 `https://host.example.com/team/api/speclink/v1/whoami`；stdout 顯示登入身分，exit code 0

#### Scenario: 同主機的兩個前綴各自登入

- **WHEN** 資料夾 A 的連接 url 在 `https://host.example.com/team` 底下、資料夾 B 的在 `https://host.example.com/other` 底下，只在資料夾 A 完成 speclink auth login，之後在資料夾 B 執行 speclink auth status
- **THEN** 資料夾 B 的指令以非 0 exit code 結束並顯示未登入 `https://host.example.com/other`；之後在資料夾 B 登入再登出，資料夾 A 的 speclink auth status 仍顯示已登入

#### Scenario: 不改讀沒有前綴的憑證

- **WHEN** 金鑰圈只有 `https://host.example.com` 的 PAT 條目，連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，無環境變數，執行 speclink list
- **THEN** exit code 非 0，stderr 提示未登入 `https://host.example.com/team` 並指引 speclink auth login；沒有任何帶憑證的請求送出

#### Scenario: 連接 url 以 .. 離開伺服器根時不使用憑證

- **WHEN** 金鑰圈有 `https://host.example.com/team` 的 PAT 條目，連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/../../../../../other/api/speclink/v1/projects/x`，無環境變數，執行 speclink list
- **THEN** exit code 非 0，stderr 提示未登入並指引 speclink auth login；沒有任何帶憑證的請求送出

#### Scenario: 掛在網域根的既有憑證照常可用

- **WHEN** 金鑰圈存有升級前對 `https://team.example.com` 登入所建的 refresh credential，連接 url 是 `https://team.example.com/api/speclink/v1/projects/demo`，執行 speclink list --json
- **THEN** 指令成功輸出，過程無任何登入提示；金鑰圈沒有出現新名稱的條目

#### Scenario: SPECLINK_TOKEN 在路徑前綴底下照常優先

- **WHEN** 連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，環境變數 SPECLINK_TOKEN 設為有效的 token，金鑰圈與憑證檔皆無條目，執行 speclink auth status --json
- **THEN** exit code 0，payload 的 credentialSource 為 env，身分資訊照常顯示

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: --pat 的輸入以第一個非空白行為準

speclink auth login --pat SHALL 把 stdin 的第一個非空白行當作 PAT：讀到這一行的換行就停止讀取並開始登入，SHALL NOT 等 stdin 結束。

- 提示 `Paste your personal access token: ` SHALL 照舊在讀取之前寫到 stderr。
- 去掉頭尾空白（含 Windows 換行的 `\r`）後是空的行 SHALL 被略過：指令 SHALL 繼續讀下一行，SHALL NOT 重印提示。理由：剪貼簿的內容開頭帶空白行時，把空的第一行當作 PAT 會讓登入失敗，真正的 PAT 留在終端機的輸入裡，指令結束後被 shell 當成指令執行並寫進指令歷史。
- PAT SHALL 是第一個非空白行去掉頭尾空白（含 `\r`）後的內容。
- stdin 在出現非空白行之前就結束時 SHALL 以非 0 exit code 結束，stderr 含 `empty token`；SHALL NOT 發起任何網路請求，SHALL NOT 存任何憑證。
- stdin 在第一個非空白行的換行之前就結束時 SHALL 以已經讀到的內容當作 PAT。
- stdin 是終端機或管線時規則相同。PAT 那一行之後的內容 SHALL NOT 被讀取，也 SHALL NOT 算進 PAT。
- 已知限制：stdin 是終端機時，PAT 那一行之後已經貼上的內容留在終端機的輸入裡，指令結束後由 shell 讀到。指令 SHALL NOT 為此清除終端機的輸入。
- speclink auth login --token-stdin SHALL 照舊讀到 stdin 結束；它的 stdin 用法、提示與輸出 SHALL 與沒有這條需求時逐字相同。
- 刻意變更的只有 --pat 讀取 stdin 的範圍。登入成功與失敗時的 stdout、stderr 與 exit code SHALL 與沒有這條需求時逐字相同；`--no-color` 的行為不變；這個指令沒有 `--json` 輸出；提示與訊息是英文，不隨語言設定改變。

#### Scenario: 貼上金鑰後按 Enter 就登入

- **WHEN** 在終端機執行 speclink auth login --pat，貼上有效 PAT 後按 Enter，沒有送出 stdin 結束（Ctrl-D）
- **THEN** 指令不再等待輸入；stdout 顯示登入成功與身分資訊，exit code 0；PAT 存入金鑰圈

#### Scenario: 開頭的空白行被略過

- **WHEN** 執行 speclink auth login --pat，stdin 依序送來一個空行、一個只有空白字元的行、有效 PAT 與一個換行，之後保持開啟
- **THEN** 指令不等 stdin 結束就開始登入；身分查詢帶的是那一把 PAT；stdout 顯示登入成功，exit code 0

#### Scenario: stdin 結束前沒有非空白行時不留憑證

- **WHEN** 執行 speclink auth login --pat，stdin 送來兩個空行後結束
- **THEN** 指令以非 0 exit code 結束，stderr 含 `empty token`；沒有發起網路請求，金鑰圈與憑證檔皆無新增內容

#### Scenario: PAT 那一行之後的內容不算進 PAT

- **WHEN** 以管線把兩行內容送給 speclink auth login --pat，第一行是有效 PAT
- **THEN** 身分查詢帶的是第一行的 PAT；指令顯示登入成功，exit code 0

#### Scenario: --token-stdin 照舊讀到 stdin 結束

- **WHEN** 以管線把有效 PAT 與一個換行送給 speclink auth login --token-stdin
- **THEN** 指令在 stdin 結束後登入成功；stdout 與沒有這條需求時逐字相同，exit code 0

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: PAT 登入找不到伺服器時指出伺服器根

speclink auth login --pat 與 --token-stdin 在連接 url 的伺服器根底下找不到 Speclink 伺服器時，SHALL 以非 0 exit code 結束，並在 stderr 指出那個伺服器根。

- 「找不到」的條件：PAT 的身分查詢在伺服器根底下 API 根的 whoami 回應 404 或 405，改問伺服器根底下的 `/auth/whoami` 也回應 404 或 405。
- stderr 的訊息 SHALL 是 `no Speclink server found at <伺服器根> — check the server address in .speclink.yaml`；SHALL NOT 含 `speclink list`。訊息是英文，不隨語言設定改變；`--no-color` 的行為不變。
- stdout SHALL 沒有輸出；金鑰圈與憑證檔 SHALL NOT 有新增或變動的內容。
- 這一句 stderr 是刻意變更的輸出。身分查詢回應 401 或 403 時的訊息（認證失敗）、其他失敗（連不上、5xx、不是 JSON 的回應）的訊息，以及其他動詞對 404 的訊息 SHALL 與沒有這條需求時逐字相同。

#### Scenario: Server 掛在前綴底下而連接 url 少了前綴

- **WHEN** 連接 url 是 `https://host.example.com/api/speclink/v1/projects/acme`，Server 實際掛在 `https://host.example.com/team`，網域根對 `/api/speclink/v1/whoami` 與 `/auth/whoami` 都回應 404；執行 speclink auth login --token-stdin 並由 stdin 提供有效 PAT
- **THEN** exit code 非 0；stderr 含 `no Speclink server found at https://host.example.com`，不含 `speclink list`；stdout 沒有輸出；金鑰圈與憑證檔皆無新增內容

#### Scenario: 兩個位置都回應 405

- **WHEN** 伺服器根底下的兩個身分查詢位置都回應 405，執行 speclink auth login --token-stdin 並提供 PAT
- **THEN** exit code 非 0；stderr 含 `no Speclink server found at` 與伺服器根

#### Scenario: 被拒絕的 PAT 的訊息不變

- **WHEN** 身分查詢回應 401，執行 speclink auth login --token-stdin 並提供 PAT
- **THEN** exit code 非 0；stderr 含「authentication failed — run `speclink auth login`」，不含 `no Speclink server found`

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->