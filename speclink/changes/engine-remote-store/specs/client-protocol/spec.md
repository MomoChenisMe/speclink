## ADDED Requirements

### Requirement: 用戶端的請求可以由呼叫端送出

協定用戶端 SHALL 能以呼叫端給的送出函式取代自己的 HTTP 連線。兩種方式的請求與結果 SHALL 只差在怎麼送到 Server：

- 方法、路徑、查詢字串、內容、API 版本標頭與 repo 標頭 SHALL 相同；
- 經送出函式的請求 SHALL NOT 含 `Authorization`；
- 非 2xx 的回應 SHALL 以同一套規則翻成錯誤訊息與 reason；304 的處理相同；
- 握手的檢查相同：API 版本不相容、binding 缺失或多義時，SHALL NOT 送出動詞的請求。

CLI 與 Speclink Desktop 的請求、輸出與錯誤訊息 SHALL 維持不變。

#### Scenario: 兩種方式的請求相同

- **WHEN** 以 HTTP 連線與以送出函式各執行一次「寫入提案」，專案是 `acme`、repo 是 `backend`
- **THEN** 兩邊的方法、路徑、內容與 repo 標頭相同；只有前者有 `Authorization`

#### Scenario: 送出函式得到拒絕

- **WHEN** 送出函式回傳 409，內容的 reason 是 `refused`、message 是 `change 'demo' has unfinished tasks`
- **THEN** 用戶端得到的錯誤訊息與 reason，和直接連線收到同一個回應時相同

#### Scenario: 送出函式得到轉址

- **WHEN** 送出函式回傳 302
- **THEN** 用戶端回報認不得的回應，沒有再送出請求
