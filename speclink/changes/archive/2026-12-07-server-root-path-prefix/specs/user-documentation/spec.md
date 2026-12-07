## ADDED Requirements

### Requirement: 文件說明伺服器掛在路徑前綴底下的用法與限制

使用者文件（中英兩版）SHALL 說明 Server 掛在共用主機名的路徑前綴底下時，用戶端怎麼連線、哪些部分不支援。各份文件的內容：

- Node SDK 文件的 HTTP 入口段落 SHALL 寫明：入口收到的路徑要是 `/api/speclink/v1/…`；宿主可以放在會移除路徑前綴的反向代理後面；給 CLI 與 Speclink Desktop 的網址要帶那個前綴。「不能掛到別的前綴」這一句 SHALL 移除。
- Node SDK 文件的瀏覽器登入段落 SHALL 寫明用戶端讀取登入服務文件的順序：發行者網址帶路徑時先讀 `<發行者網址>/.well-known/openid-configuration`，回 404 才讀 RFC 8414 的位置；發行者網址沒有路徑時先讀 RFC 8414 的位置。
- 設定文件說明憑證的段落 SHALL 寫明憑證以伺服器根區分：同一主機、不同路徑前綴的兩台 Server 各自登入。
- 遠端入門文件 SHALL 各給一個帶路徑前綴的 `speclink link` 網址與 Desktop 新增連線位址的例子，並寫明 Desktop 的位址要填 Server 的位址，不是瀏覽器裡某一頁的網址。
- 動詞參考文件說明事件串流網址的段落 SHALL 把 `{origin}/api/speclink/v1/…` 的寫法改成以伺服器根開頭；完整網址只接受同一個 origin 的規則 SHALL 照舊。
- 部署文件 SHALL 寫明示範用 server 與它的網頁只支援掛在網域根。
- 產品現況的已知缺口 SHALL 新增一項：示範用 server 與它的網頁不能掛在路徑前綴底下，寫明影響誰與目前的替代做法；能力清單裡「HTTP 入口固定掛在 `/api/speclink/v1/` 底下」那一格 SHALL 改成和 SDK 文件一致的說法。

中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件把宿主放在路徑前綴底下

- **WHEN** 整合者讀 Node SDK 文件，要把宿主部署在 `https://host.example.com/team` 而反向代理移除 `/team`
- **THEN** 文件說明入口收到的路徑仍是 `/api/speclink/v1/…`、使用者要用帶 `/team` 的網址連線，並說明發行者網址帶路徑時用戶端先讀哪一個位置；文件裡沒有「不能掛到別的前綴」這一句

#### Scenario: 使用者照文件在前綴底下連線

- **WHEN** 使用者讀遠端入門文件，要連到掛在路徑前綴底下的 Server
- **THEN** 文件有帶前綴的 `speclink link` 網址與 Desktop 新增連線位址的例子，並說明 Desktop 的位址不能填頁面的網址

#### Scenario: 讀者知道示範用 server 的限制

- **WHEN** 讀者查部署文件與產品現況，要把示範用 server 放在共用主機名的路徑前綴底下
- **THEN** 兩份文件都寫明不支援；產品現況的已知缺口寫出影響誰與替代做法

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過
