## ADDED Requirements

### Requirement: 資料夾的 remote 設定以伺服器根比對與寫入

Desktop 比對資料夾的 remote marker（`.speclink.yaml` 的 remote section）與連線時 SHALL 比伺服器根（client-protocol「伺服器根由連線網址得出」），寫入 marker 時 SHALL 保留伺服器根的路徑前綴。

- 連接 checkout 的零寫入檢查與提交後的重做：marker 的 url 的伺服器根 SHALL 與所選連線的伺服器根相同。同一主機而路徑前綴不同 SHALL 視為不一致並以繁中訊息拒絕，訊息指出 marker 指向的伺服器根與 repo。
- 無 marker 的 checkout 寫入的 remote section：url SHALL 是 `<所選連線的伺服器根>/api/speclink/v1/projects/<專案代號>`。
- 開啟含 remote marker 的資料夾時，Desktop SHALL 以 marker 的伺服器根找已登入的連線；找不到時，帶入新增連線表單的位址 SHALL 是 marker 的伺服器根。
- marker 的專案代號是 url 在伺服器根之後 `/api/speclink/v1/projects/` 的下一段，做百分比解碼。解碼後的代號 SHALL 是可以原樣接進請求網址的單一路徑區段：是 `.` 或 `..`、含 `/`、反斜線、`?`、`#`、`%` 或控制字元，或不是有效的 UTF-8 時，Desktop SHALL NOT 以這個 marker 連線或寫入，並 SHALL 顯示單行繁中訊息。理由：Desktop 把代號原樣接進請求網址。含 `/` 或 `..` 的代號會讓請求離開 marker 的伺服器根；解碼後仍含 `%` 的代號（例如編碼兩次的 `..`）會被 HTTP 用戶端或 Server 再解碼一次，`?` 與 `#` 會截斷路徑，請求送到的就不是 marker 寫的專案。

Server 掛在網域根時，上述比對的結果與寫入的 url SHALL 與沒有這條需求時相同。

#### Scenario: 同主機不同前綴的 marker 被拒絕

- **WHEN** 所選連線的伺服器根是 `https://host.example.com/team`，資料夾的 remote marker 的 url 是 `https://host.example.com/other/api/speclink/v1/projects/acme`
- **THEN** 唯讀檢查被拒，訊息指出 marker 指向 `https://host.example.com/other` 與它的 repo；磁碟內容不變

#### Scenario: 寫入的 marker 帶路徑前綴

- **WHEN** 所選連線的伺服器根是 `https://host.example.com/team`，使用者把無 marker 的 Git repository 連接到專案 acme 的 repo erp 並提交
- **THEN** `.speclink.yaml` 的 remote section 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`、repo 是 erp；在這個資料夾執行 `speclink auth status` 使用同一組登入憑證

#### Scenario: 開啟帶前綴 marker 的資料夾對到已登入的連線

- **WHEN** 已登入的連線的伺服器根是 `https://host.example.com/team`，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme` 的資料夾
- **THEN** Desktop 以這個連線開啟專案 acme，沒有顯示尚未登入

#### Scenario: 專案代號解碼後離開伺服器根的 marker 被拒絕

- **WHEN** 伺服器根是 `https://host.example.com/team` 的連線已登入，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/..%2F..%2F..%2F..%2F..%2Fother` 的資料夾
- **THEN** Desktop 顯示開啟失敗的訊息；沒有以任何連線開啟，沒有送出帶憑證的請求，磁碟內容不變

#### Scenario: 解碼後不能原樣接進請求網址的專案代號被拒絕

- **WHEN** 伺服器根是 `https://host.example.com/team` 的連線已登入，使用者開啟一個資料夾，它的 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/` 後面接下表「url 裡的代號」欄的內容
- **THEN** 「結果」欄是「拒絕」的每一列：Desktop 顯示開啟失敗的訊息，沒有以任何連線開啟，沒有送出帶憑證的請求，磁碟內容不變。「結果」欄是「接受」的每一列：Desktop 以這個連線開啟「解碼後」欄的專案

##### Example: 專案代號的判定

| url 裡的代號 | 解碼後 | 結果 | 說明 |
| ------------ | ------ | ---- | ---- |
| `acme` | `acme` | 接受 | 一般的代號 |
| `caf%C3%A9` | `café` | 接受 | 非 ASCII 的文字照常可用 |
| `..%2F..%2Fother` | `../../other` | 拒絕 | 含 `/` |
| `%252e%252e` | `%2e%2e` | 拒絕 | 編碼兩次的 `..`，解碼後仍含 `%` |
| `50%25` | `50%` | 拒絕 | 含 `%` |
| `acme%3Fx` | `acme?x` | 拒絕 | 含 `?` |
| `acme%23x` | `acme#x` | 拒絕 | 含 `#` |
| `a%5Cb` | `a\b` | 拒絕 | 含反斜線 |
| `a%0Ab` | `a`、換行、`b` | 拒絕 | 含控制字元 |
| `%FF` | 不是有效的 UTF-8 | 拒絕 | 解碼失敗 |

#### Scenario: 沒有對應的連線時預填 marker 的伺服器根

- **WHEN** 只有伺服器根是 `https://host.example.com` 的連線已登入，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme` 的資料夾
- **THEN** 工作區選擇器開在新增連線，位址欄預填 `https://host.example.com/team`；沒有以 `https://host.example.com` 的連線開啟
