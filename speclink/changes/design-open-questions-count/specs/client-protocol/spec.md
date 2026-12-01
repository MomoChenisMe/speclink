## ADDED Requirements

### Requirement: 變更清單的回應帶待決問題數

協定的 ChangeSummary SHALL 增列一個選填欄位 `openQuestions`（非負整數，camelCase、serde default、沒有值時省略）：這個變更的設計文件裡還沒決定的問題數，意義與規則 SHALL 與 verb-contract「show 與清單的詳細輸出帶待決問題數」的 `openQuestions` 相同。設計文件不存在、沒有 `## Open Questions` 段落，或變更的 metadata 無法解析時欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或 0 佔位。

Server 端 SHALL 以引擎的同一個函式算出這個值，SHALL NOT 另寫一份判斷。變更清單的回應 SHALL 在既有的那一次批次讀取裡取得各變更的設計文件，SHALL NOT 為每個變更多發一次對儲存的呼叫。既有欄位的名稱、型別與出現條件 SHALL 不變；變更清單回應的 revision 與條件式請求的行為 SHALL 不變。單一變更的回應 SHALL NOT 增列這個欄位：連到遠端的 CLI 以既有讀到的設計文件算出它。

舊 Server 不送這個欄位時，client SHALL 以缺席容錯，SHALL NOT 偽造預設值；舊 client 收到這個欄位時 SHALL 能照常解析回應。離線或認證失效時，取得變更清單的請求 SHALL 與加入這個欄位之前相同地失敗。桌面 app 的畫面 SHALL NOT 因為這個欄位而改變。

#### Scenario: 新欄位序列化與舊回應相容

- **WHEN** 序列化一筆 `openQuestions` 是 2 的 ChangeSummary，再序列化一筆沒有值的，並反序列化一筆沒有這個鍵的舊回應
- **THEN** 前者的 JSON 含 `"openQuestions": 2`，沒有 snake_case 的鍵；後者的 JSON 不含這個鍵；舊回應解析成功，欄位是缺席

#### Scenario: 變更清單的回應帶出問題數

- **WHEN** Server 上的變更 add-demo 的設計文件有 2 個待決問題，變更 add-zero 的 `## Open Questions` 只寫一句「無。」，變更 add-other 沒有設計文件，client 取得變更清單
- **THEN** 回應裡 add-demo 這一筆的 `openQuestions` 是 2，add-zero 是 0，add-other 沒有這個鍵；三筆既有的欄位與值不變

#### Scenario: 不為每個變更多讀一次儲存

- **WHEN** 範圍裡有 3 個進行中的變更，各有設計文件，client 取得變更清單
- **THEN** Server 對儲存的讀取呼叫次數與這條需求加入之前相同

#### Scenario: 舊 Server、離線與認證失效

- **WHEN** client 分別連到一台不送 `openQuestions` 的舊版 Server、一台連不上的 Server，以及用一把失效的存取金鑰取得變更清單
- **THEN** 連到舊版 Server 時回應解析成功，每一筆的欄位都是缺席；另外兩種情況的失敗方式與加入這個欄位之前相同

#### Scenario: 桌面 app 的看板不變

- **WHEN** 桌面 app 連到提供 `openQuestions` 的 Server，開啟看板與變更詳情頁
- **THEN** 卡片與詳情頁的內容和連到不提供這個欄位的 Server 時相同
