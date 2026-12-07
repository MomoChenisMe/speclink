## ADDED Requirements

### Requirement: 伺服器根由連線網址得出

用戶端 SHALL 以「伺服器根」辨認一台 Server，並把每個請求接在它後面。伺服器根由使用者給的網址（CLI 的連接 url、Speclink Desktop 的伺服器位址）依下列規則得出，CLI 與 Speclink Desktop SHALL 得出相同的結果：

- 網址 SHALL 以 `http://` 或 `https://` 開頭且有主機；否則得不出伺服器根。
- 路徑裡第一段 `/api/speclink/v1`（後面是 `/` 或網址的結尾）之前的部分是伺服器根；路徑沒有這一段時，整段路徑都屬於伺服器根。
- 協定與主機 SHALL 轉成小寫；路徑的大小寫與埠 SHALL 維持原樣。
- 結尾的 `/` SHALL 去掉。
- 帶查詢（`?`）或片段（`#`）的網址得不出伺服器根。
- 路徑含 `.` 或 `..` 區段（含把點寫成 `%2e` 的形式）、反斜線或控制字元的網址得不出伺服器根：HTTP 用戶端送出前會改寫這種路徑，請求會落在伺服器根以外。

API 根 SHALL 是伺服器根後面接 `/api/speclink/v1`。用戶端對下列位置的請求 SHALL 接在伺服器根後面：

- API 根底下的登入方式探索、身分查詢與範圍清單
- 專案底下的每一條路由與事件串流的相對路徑
- Server 根層的裝置登入端點與 `/auth/whoami`

Server 掛在網域根時，伺服器根 SHALL 等於 `協定://主機[:埠]`，每個請求的網址 SHALL 與沒有這條需求時相同。Server 收到的路徑 SHALL NOT 因這條需求改變：路徑前綴由 Server 前面的反向代理移除。CLI 的連接 url 得不出伺服器根時，CLI SHALL 以去掉前後空白與結尾 `/` 的原文辨認 Server 與它的憑證，SHALL NOT 改用只有協定與主機的位址。

#### Scenario: 帶前綴的連接 url 的探索請求

- **WHEN** CLI 的連接 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`，執行登入方式的探索
- **THEN** 請求送到 `https://host.example.com/team/api/speclink/v1/auth-methods`；沒有請求送到 `https://host.example.com/api/speclink/v1/auth-methods`

#### Scenario: 掛在網域根的 Server 的請求不變

- **WHEN** CLI 的連接 url 是 `https://team.example.com/api/speclink/v1/projects/demo`，執行登入方式的探索與登入後的身分查詢
- **THEN** 兩個請求分別送到 `https://team.example.com/api/speclink/v1/auth-methods` 與 `https://team.example.com/api/speclink/v1/whoami`

#### Scenario: 網址得出的伺服器根

- **WHEN** 用戶端由一個網址計算伺服器根
- **THEN** 結果符合下表

##### Example: 伺服器根的計算

| 網址 | 伺服器根 | 說明 |
| ---- | -------- | ---- |
| `https://Host.Example.com/team/api/speclink/v1/projects/acme` | `https://host.example.com/team` | 主機轉小寫，切在 `/api/speclink/v1` 之前 |
| `https://host.example.com/team/` | `https://host.example.com/team` | 沒有標記，整段路徑都算，去掉結尾的 `/` |
| `https://host.example.com/Team` | `https://host.example.com/Team` | 路徑的大小寫不變 |
| `https://host.example.com/team/api/speclink/v1` | `https://host.example.com/team` | 標記在結尾 |
| `https://team.example.com/api/speclink/v1/projects/demo` | `https://team.example.com` | 掛在網域根，和 origin 相同 |
| `http://localhost:8080` | `http://localhost:8080` | 埠照原樣 |
| `https://host.example.com/team?x=1` | 得不出 | 帶查詢 |
| `https://host.example.com/team#top` | 得不出 | 帶片段 |
| `ftp://host.example.com/team` | 得不出 | 不是 http 或 https |
| `https://host.example.com/team/api/speclink/v1/projects/../../../../../other` | 得不出 | 路徑含 `..` 區段 |
