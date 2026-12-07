## MODIFIED Requirements

### Requirement: connection registry 不含 secret 且跨重啟保留
<!-- BEFORE: server 位址以 origin 正規化（路徑被丟掉），同一 origin 重複新增只更新顯示名 -->

Desktop SHALL 於 app 設定目錄維護 saved servers 的 connection registry：條目含識別、以伺服器根（client-protocol「伺服器根由連線網址得出」）正規化的 server 位址、顯示名與最後登入身分顯示名，SHALL NOT 含任何 token 或 credential 欄位。registry SHALL 跨重啟保留；壞 JSON SHALL 歸零清單、不崩潰。

新增連線時：

- 同一伺服器根重複新增 SHALL 更新顯示名而非新增條目。
- 同一主機、不同路徑前綴的位址 SHALL 是不同的條目，各有自己的登入狀態。
- 得不出伺服器根的位址（不是 http 或 https、沒有主機、帶查詢或片段、路徑含 `.` 或 `..` 區段）SHALL 以說明拒絕，SHALL NOT 新增條目。

registry 檔裡存放位址的欄位名 SHALL 維持 `origin`；升級前存下的條目 SHALL 照常可用。本 capability 其餘需求與情境所稱的 origin SHALL 指這個伺服器根。

#### Scenario: registry 序列化不含 secret

- **WHEN** 新增連線並完成登入後檢視 registry 檔內容
- **THEN** 檔案僅含識別、origin、顯示名與身分顯示名欄位，無任何 token/credential 欄位

#### Scenario: 重啟保留連線清單

- **WHEN** 新增兩個 server 連線後重啟 app
- **THEN** 伺服器清單呈現同樣兩個條目與其登入狀態

#### Scenario: 帶路徑前綴的位址保留前綴

- **WHEN** 以位址 `https://Host.Example.com/team/` 新增連線
- **THEN** 連線列顯示的位址是 `https://host.example.com/team`；隨後的登入方式探索送到 `https://host.example.com/team/api/speclink/v1/auth-methods`

#### Scenario: 同主機的兩個前綴是兩筆連線

- **WHEN** 先後以 `https://host.example.com/team` 與 `https://host.example.com/other` 新增連線，並只登入前者
- **THEN** 伺服器清單有兩個條目；前者顯示已登入，後者顯示未登入

#### Scenario: 貼上專案網址只留伺服器根

- **WHEN** 以位址 `https://host.example.com/team/api/speclink/v1/projects/acme` 新增連線
- **THEN** 連線列顯示的位址是 `https://host.example.com/team`

#### Scenario: 帶查詢的位址被拒絕

- **WHEN** 以位址 `https://host.example.com/team?x=1` 新增連線
- **THEN** 新增卡顯示位址不能帶查詢或片段的說明；伺服器清單沒有新增條目

## ADDED Requirements

### Requirement: 存取金鑰輸入的說明帶出伺服器位址

Desktop 就地顯示 PAT 貼上輸入時，說明文字 SHALL 含這次連線使用的伺服器位址（伺服器根），並提示位址有誤時移除連線後重新新增。

- 適用的位置：伺服器頁的連線列，以及工作區選擇器的新增並登入區。
- 適用的路徑：server 只宣告存取金鑰；server 沒有宣告登入方式而 device 初始化端點回應 404 或 405。
- 介面語言是繁體中文與英文時 SHALL 各有對應的文案，兩者都含同一個位址。

#### Scenario: 連錯位址時說明顯示實際使用的位址

- **WHEN** Server 掛在 `https://team.example.com`，使用者以位址 `https://team.example.com/admin` 新增連線，登入方式的探索與 device 初始化端點都回應 404
- **THEN** 連線列就地顯示 PAT 輸入，說明文字含 `https://team.example.com/admin` 與位址有誤時重新新增的提示

#### Scenario: 只宣告存取金鑰的 server 同樣顯示位址

- **WHEN** 對伺服器根是 `https://host.example.com/team`、只宣告 token 的 server 按下登入
- **THEN** 就地顯示 PAT 輸入，說明文字含 `https://host.example.com/team`

### Requirement: 存取金鑰登入找不到伺服器時錯誤顯示該位址

使用者貼上 PAT 而連線的位址上找不到 Speclink 伺服器時，Desktop SHALL 在 PAT 輸入底下就地顯示含該伺服器位址的錯誤。

- 「找不到」的條件與 remote-auth「PAT 登入找不到伺服器時指出伺服器根」相同：伺服器根底下的兩個身分查詢位置都回應 404 或 405。
- 錯誤文字 SHALL 是「在 <伺服器位址> 找不到 Speclink 伺服器——請確認伺服器位址」，位址是這次連線的伺服器根；SHALL NOT 含 CLI 指令（例如 `speclink list`）。
- 適用的位置：伺服器頁的連線列，以及工作區選擇器的新增並登入區。
- 連線 SHALL 維持未登入；SHALL NOT 存任何 credential；PAT 輸入與它的說明 SHALL 留在畫面上。
- 介面語言是繁體中文與英文時 SHALL 顯示同一句繁體中文，與其他 PAT 登入錯誤的顯示方式相同。
- PAT 被 server 拒絕（401 或 403）時的錯誤文字「PAT 無效或已被撤銷」SHALL 維持不變。

#### Scenario: 位址填成網域根時錯誤顯示該位址

- **WHEN** Server 掛在 `https://host.example.com/team`，使用者以位址 `https://host.example.com` 新增連線，在就地顯示的 PAT 輸入貼上有效 PAT；網域根對 `/api/speclink/v1/whoami` 與 `/auth/whoami` 都回應 404
- **THEN** PAT 輸入底下顯示「在 https://host.example.com 找不到 Speclink 伺服器——請確認伺服器位址」；文字不含 `speclink list`；連線維持未登入，Keychain 沒有新增條目

#### Scenario: 被拒絕的 PAT 的錯誤不變

- **WHEN** 對可以連上的 server 貼上已被撤銷的 PAT
- **THEN** PAT 輸入底下顯示「PAT 無效或已被撤銷」；連線維持未登入

