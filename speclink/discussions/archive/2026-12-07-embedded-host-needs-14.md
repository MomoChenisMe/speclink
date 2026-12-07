---
topic: 內嵌宿主第十四輪的一項需求（討論代號 embedded-host-needs-14）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-14.md，接在討論 embedded-host-needs-13 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。
slug: embedded-host-needs-14
status: promoted
created: 2026-12-07
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: server-root-path-prefix
---

# Discussion: 內嵌宿主第十四輪的一項需求（討論代號 embedded-host-needs-14）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-14.md，接在討論 embedded-host-needs-13 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

宿主要第一次正式部署，部署方式定案為「共用主機名底下的路徑前綴」（例如對外網址 `https://host.example.com/team`，反向代理剝掉前綴後轉給伺服器）。來源文件提出一項需求 K1：用戶端丟掉伺服器網址的路徑前綴。文件的現況是讀碼推斷（speclink 0.23.0），宿主還沒有在前綴底下實跑過。
需求已經明確（有可驗證的目標與邊界），沒有經過澄清提問的階段；直接把文件的主張逐項對照程式碼分類。
相關的正式規格：remote-auth、desktop-connections、remote-connection、client-protocol、server-event-stream、host-kit、user-documentation。沒有進行中的變更，也沒有改寫這些規格的 delta。
Source doc: ~/Documents/GitHub/speclink-embedded-host-needs-14.md
Prior discussions: embedded-host-needs-5, embedded-host-needs-2, embedded-host-needs-13, cli-desktop-credential-sharing, web-service-navigation-redesign

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-07)

**Focus**: 來源文件 K1 的每一項主張對照 v0.23.0 的程式碼是否屬實，以及要決定的事有哪些
**Position**: 文件大部分屬實；根本原因只有一處——把網址轉成「哪一台伺服器」的規則只留 `scheme://authority`，而之後的請求都是「這個值＋`/api/speclink/v1/…`」。
- 屬實：`normalize_origin`／`origin_of`（`crates/protocol/speclink-remote/src/auth.rs:38,46`）丟掉路徑；`discover`（`discovery.rs:83`）打 `{origin}/api/speclink/v1/auth-methods`；`Client::new`（`client.rs:136`）保留完整網址，所以一般動詞帶前綴
- 屬實：Desktop 新增連線時就丟掉前綴（`apps/desktop/src-tauri/src/connections.rs:123`），之後 `lib.rs:1945` 與 `remote.rs:645,729,1477,1568,1625` 都從 registry 的值組網址；綁定資料夾寫入的 `remote.url` 沒有前綴（`connections.rs:250`，只在沒有 remote 區段時寫）
- 屬實而且更嚴重：`upsert_connection` 以 origin 去重，同一主機名的第二個宿主只會把第一筆改名，兩筆無法並存；金鑰圈帳號是 `<kind>:<origin>`
- 屬實：事件串流的相對路徑接在專案位址後面（`events.rs` 的 `stream_url`），專案位址對了前綴就跟著；`apps/server-web/src/api/client.ts:271` 的 `BASE` 與 `vite.config.ts:10` 的 `base` 是絕對路徑
- 與文件不同：存取金鑰登入（`--pat`、`--token-stdin`）也會失敗——`pat_login`（`login.rs:296`）先呼叫 `device::identity`（`device.rs:121`），它打 `{origin}/api/speclink/v1/whoami`；瀏覽器登入完成後的 `signed_in`（`login.rs:251`）同樣打錯，結果是登入了但沒有身分
- 與文件不同：`connect`、`validate_or_defer`、`cmd_link`、`auth_status` 只把 origin 當憑證的鍵，請求用完整網址；有憑證時（例如 `SPECLINK_TOKEN`）`link`、`auth status` 與一般動詞在前綴底下現在就能用
- 與文件不同：`apps/desktop/src/store.ts:1145` 的 `markerLocation` 用 `/api/speclink/v1/projects/` 取出專案代號，但伺服器那一半回傳 `parsed.origin`，前綴同樣丟掉
- 與文件不同：用戶端不拿 issuer 和伺服器網址比對；`discover_endpoints`（`oauth.rs:128`）只比對文件的 issuer 與 `auth-methods` 宣告的 issuer 逐字相同，不符的訊息是 `the login service's metadata names issuer "…", not the declared "…"`
- 與文件不同：改讀第二個位置的做法已經存在（`metadata_urls`，`oauth.rs:73`），但 `fetch` 只在第一個位置回 404 時才換；第一個位置在網域根，由占用根路徑的 App 回答，回 200 的網頁、轉址或 401 時登入直接失敗
- 與文件不同：Desktop 沒有開啟伺服器網頁的連結；只有登出存取金鑰時的提示文字提到 `/account`（`apps/desktop/src/i18n/messages.ts:494`）
- 文件沒寫到：`docs/sdk-node.zh-TW.md:690` 寫「路徑固定在 `/api/speclink/v1/` 底下…不能掛到別的前綴」；宿主套件不用改（代理剝掉前綴後入口看到的仍是 `/api/speclink/v1/…`）
- 正式規格：remote-auth「依連接 url 正規化後的 origin」與 desktop-connections「以 origin 正規化的 server 位址」「同一 origin 重複新增」和需求衝突；client-protocol 寫 auth-methods 在「API 根底下」、server-event-stream 寫相對路徑「接在該專案的 API 位址之後」，這兩條本來就不排斥前綴
- 先前討論：embedded-host-needs-5 把「掛在路徑前綴底下」列為延後，現在接手；cli-desktop-credential-sharing 定「同機同 origin 共用一個 credential family」，理由（一次登入涵蓋同一台伺服器的所有專案）仍成立
- 介面深度四問：邊界在 `speclink-remote` 的那一個函式（URL → 伺服器根），CLI 與 Desktop 的 Rust 端共用；轉接只有這一層；它藏住的行為是切分標記、大小寫、結尾斜線與拒絕查詢／片段；刪掉它的話約 9 個呼叫點要各自切字串，這正是現在出錯的原因
**Open**:
- 要修還是只補文件
- 伺服器根的規則（切分標記、沒有標記時、查詢與片段）
- 憑證的鍵與舊鍵的相容
- 登入服務文件的兩個位置怎麼讀
- speclink 自己的伺服器與網頁要不要一起支援
- 事件串流的同 origin 限制要不要收緊
- 切成幾個變更

### Round 2 — assumptions (2026-12-07)

**Focus**: 上一輪列出的七個決定，加上重新檢查後多出來的一個（Desktop 新增連線變嚴格）
**Position**: 八條假設全部經使用者確認，收成一個變更；其中「登入服務文件的讀法」在重新檢查後換了做法。
- 要修：替代做法（網域根加一條規則）讓一個主機名只能放一個宿主，而且救不到登入服務在網域根的那個位置
- 伺服器根：從 `/api/speclink/v1` 切開只留前面；沒有這個標記時整段路徑都算；scheme 與主機轉小寫、路徑大小寫不變、去掉結尾的 `/`；帶查詢或片段時拒絕
- 憑證的鍵用伺服器根，不退回只有主機名的舊鍵：掛在網域根的伺服器，伺服器根等於現在的 origin，鍵逐字不變
- 登入服務的文件：issuer 帶路徑時先讀 `{issuer}/.well-known/openid-configuration`，回 404 才讀網域根的 RFC 8414 位置；issuer 沒有路徑時順序不變；「只有 404 才換位置」與 issuer 逐字比對不動
- speclink 自己的伺服器與網頁這次不支援前綴，文件寫明
- 事件串流維持「同一個 origin」：宣告來自伺服器自己的握手回應
- Desktop 新增連線變嚴格是必然的代價（分不出 `/team` 是前綴而 `/admin` 是頁面）；連錯位址時的訊息改成帶出實際使用的位址
- 工作量的修正：請求的部分換了規則就自動正確，但前端 `apps/desktop/src/store.ts:2021,2411` 兩處用 `entry.origin.toLowerCase() === marker.origin` 比對，要明確改成比對伺服器根（不能把路徑轉小寫）
**Ruled out**: 第一個位置拿不到可用文件就改讀第二個（上一輪的做法）——要定義多種「不可用」，根路徑的 App 回狀態 200 的不相干 JSON 時還得把 issuer 不符也算進去，第一個位置的真實錯誤會被蓋掉，而且登入要去哪裡仍然先問不歸宿主管的 App；帶前綴的伺服器根找不到憑證時退回主機名的舊鍵——會讀到同一主機名上另一台伺服器的憑證並送錯地方；新增連線時自動往上一層一層試位址——多送好幾個請求，舊版伺服器沒有 auth-methods 時判不出來，還可能連到同一主機名上別的伺服器

## Conclusion

**Decision**: K1 成立，要修；CLI 與 Speclink Desktop 改用「伺服器根」（保留路徑前綴）辨認伺服器，收成一個變更。
- **cut 1 `server-root-path-prefix`**: 用戶端以伺服器根取代 origin，讓伺服器可以掛在共用主機名的路徑前綴底下（名稱提案時可改）
  - 伺服器根的規則只有一份，放在 `speclink-remote`（現在的 `normalize_origin`／`origin_of`），CLI 與 Desktop 的 Rust 端共用：網址含 `/api/speclink/v1` 時只留它前面的部分；不含時整段路徑都算；scheme 與主機轉小寫，路徑大小寫不變；去掉結尾的 `/`；只接受 http 與 https
  - 帶查詢或片段的位址被拒絕；Desktop 新增連線時顯示說明。CLI 的 `origin_of` 對被拒絕的網址維持現在的做法（以修剪後的原文當鍵，請求自己會失敗）
  - 探索、裝置登入、查身分、範圍清單、專案請求、事件串流與 Desktop 寫進 `.speclink.yaml` 的 `remote.url`，都接在伺服器根後面；這些呼叫點現在都是「這個值＋固定路徑」，換了規則就正確
  - 登入憑證的鍵（金鑰圈帳號 `<kind>:<伺服器根>`、憑證檔的鍵）、Desktop 連線清單的去重與 CLI 的技能版本提示記錄都改用伺服器根；同一主機名、不同前綴的兩個宿主各有自己的憑證與連線
  - 不做舊鍵的退回：掛在網域根的伺服器，伺服器根與現在的 origin 逐字相同，鍵不變、不用搬資料；曾經靠網域根的特例規則登入、之後改用帶前綴網址的人要重新登入一次；Desktop 裡以主機名存下的那筆連線要移除後重新新增
  - Desktop 連線清單檔與前端看到的欄位名（`origin`）要不要改名，設計時決定；內容改放伺服器根
  - Desktop 前端比對資料夾設定與已登入連線的兩處（`apps/desktop/src/store.ts` 的 `markerLocation` 與它的兩個使用點）改成比對伺服器根，不把路徑轉小寫；規則不在 TypeScript 另寫一份時，由 Rust 端回傳
  - 登入服務的標準文件：issuer 帶路徑時，先讀 `{issuer}/.well-known/openid-configuration`，回 404 才讀 RFC 8414 的位置（`/.well-known/oauth-authorization-server` 插在主機與路徑之間）；issuer 沒有路徑時順序和現在相同；「只有 404 才換位置」、issuer 逐字比對與其他檢查都不變
  - Desktop 新增連線變嚴格：貼上帶頁面路徑的網址（例如 `https://team.example.com/admin/projects`）會被當成伺服器根而連不上；連錯位址而落到「請貼上存取金鑰」的提示時，訊息帶出實際使用的位址
  - 事件串流的規則不變：相對路徑接在專案的 API 位址後面，完整網址只接受同一個 origin
  - 宿主套件、引擎、連線協定的路徑都不改：反向代理剝掉前綴後，入口收到的仍是 `/api/speclink/v1/…`
  - speclink 自己的伺服器（`speclink-server`）與它的網頁（`apps/server-web`）這次不支援掛在前綴底下；部署文件與 docs/product-status 寫明只支援掛在網域根
  - 文件：`docs/sdk-node.md` 與繁體中文版把「不能掛到別的前綴」那一句改成實際的規則（入口收到的路徑要是 `/api/speclink/v1/…`；外層由代理剝掉的前綴可以有，使用者給用戶端的網址要帶前綴），並寫明 issuer 帶路徑時用戶端先讀哪個位置；使用者文件補上 Desktop 新增連線與 `speclink link` 在前綴底下的寫法
  - 涉及的正式規格（提案時逐條確認）：remote-auth（以 origin 存放的每一處、「RFC 8414 的位置；該位置回應 404 時改用…」那一句）、desktop-connections（「以 origin 正規化的 server 位址」「同一 origin 重複新增」「逐 server origin 存入 OS Keychain」）、remote-connection、client-protocol（auth-methods 在 API 根底下，補上 API 根怎麼從連線網址得出）、user-documentation
  - 三種形態：本機專案不適用（沒有伺服器）；連到遠端的 checkout 可以在前綴底下登入與連線；內嵌宿主不用改程式，只要把帶前綴的對外網址給使用者
  - 例（伺服器根）：`https://Host.Example.com/team/api/speclink/v1/projects/acme` 與 `https://host.example.com/team/` 都得到 `https://host.example.com/team`；`https://team.example.com/api/speclink/v1/projects/demo` 得到 `https://team.example.com`（和現在相同）；`https://host.example.com/team?x=1` 被拒絕
  - 例（請求與鍵）：`speclink link https://host.example.com/team/api/speclink/v1/projects/acme --repo erp` 之後 `speclink auth login` 探索打 `https://host.example.com/team/api/speclink/v1/auth-methods`，登入後查身分打 `https://host.example.com/team/api/speclink/v1/whoami`，金鑰圈帳號是 `refresh:https://host.example.com/team`；同一主機名的 `https://host.example.com/other` 另有一組憑證
  - 例（登入服務）：issuer 是 `https://host.example.com/team` 時先讀 `https://host.example.com/team/.well-known/openid-configuration`，它回 404 才讀 `https://host.example.com/.well-known/oauth-authorization-server/team`；issuer 是 `https://id.example.com` 時先讀 `https://id.example.com/.well-known/oauth-authorization-server`，回 404 才讀 `https://id.example.com/.well-known/openid-configuration`
- 來源文件與程式碼不同的地方：存取金鑰登入（`--pat`、`--token-stdin`）與瀏覽器登入後的查身分也打到沒有前綴的位址；`link`、`auth status` 與一般動詞只把 origin 當憑證的鍵，請求本身帶前綴；Desktop 前端用 `/api/speclink/v1/projects/` 只取出專案代號，伺服器那一半仍只留 origin；用戶端不拿 issuer 和伺服器網址比對；改讀第二個位置的做法已經有，只是只認 404；Desktop 沒有開啟伺服器網頁的連結
- 宿主在升級之前可以用的做法：CLI 設定 `SPECLINK_TOKEN` 時，在前綴底下現在就能執行 `link`、`auth status` 與一般動詞；Speclink Desktop 沒有這條路
**Rationale**: 出錯的地方只有一條規則：把網址轉成「哪一台伺服器」時只留主機名。CLI 與 Desktop 之後的請求都是「這個值＋固定路徑」，所以修這一條就同時修好探索、登入、查身分與 Desktop 的全部請求；而掛在網域根的伺服器得到的值逐字不變，沒有遷移的代價。在共用主機名的部署下，origin 不再等於「同一台伺服器」，所以憑證與連線改用伺服器根辨認，也不退回舊鍵。登入服務的文件改成先讀 issuer 自己底下的位置，是因為網域根的位置由別的 App 回答：比起放寬「什麼算讀不到」，換順序不用新增任何判斷，宿主回得出文件時網域根完全不會被碰到。代價是 Desktop 新增連線不能再容忍帶頁面路徑的網址，用一句帶出位址的訊息補救。
**Rejected alternatives**:
- 只補文件，請宿主在網域根加一條 `/api/speclink/v1/` 的轉送規則 — 網域根的 `/api` 可能已被別的 App 使用，一個主機名只能放一個宿主，而且救不到登入服務在網域根的那個位置
- 帶前綴的伺服器根找不到憑證時退回主機名的舊鍵（來源文件 (c) 的相容做法） — 會讀到同一主機名上另一台伺服器的憑證並送錯地方；掛在網域根的伺服器鍵本來就不變，不需要相容
- 登入服務的第一個位置拿不到可用文件就改讀第二個（任何失敗狀態、轉址、不是 JSON） — 要定義多種「不可用」，回狀態 200 的不相干 JSON 時還得把 issuer 不符也算進去，第一個位置的真實錯誤會被蓋掉，而且仍然先問不歸宿主管的 App
- Desktop 新增連線時自動往上一層一層試位址 — 多送好幾個請求，舊版伺服器沒有 auth-methods 時判不出來，還可能連到同一主機名上別的伺服器
- 事件串流的完整網址收緊成「必須在伺服器根底下」 — 宣告來自伺服器自己的握手回應，宿主要指到哪裡是它自己的選擇
- speclink 自己的伺服器與網頁一起支援前綴 — 網頁的 API 位址、資源路徑與裝置登入的核准頁都從網域根算起，是另一件事，沒有人提出需要
**Deferred**:
- speclink 自己的伺服器與網頁掛在路徑前綴底下 — 沒有人提出需要；這次只在文件寫明不支援
- 宿主在前綴底下的實測（含成功換新 access token、內部 CA 簽的憑證） — 來源文件的結果是讀碼推斷，要等變更發版、宿主部署後才能實測
**Capture to**: proposal | design | spec
**Next**: /speclink-propose --from-discussion embedded-host-needs-14
