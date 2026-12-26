## ADDED Requirements

### Requirement: 用戶端的請求可以由呼叫端送出

協定用戶端 SHALL 能以呼叫端給的送出函式取代自己的 HTTP 連線。兩種方式的請求與結果 SHALL 只差在怎麼送到 Server：

- 方法、路徑、查詢字串、內容、API 版本標頭與 repo 標頭 SHALL 相同；
- 經送出函式的請求 SHALL NOT 含 `Authorization`；
- 非 2xx 的回應 SHALL 以同一套規則翻成錯誤訊息與 reason；304 的處理相同；
- 握手的檢查相同：API 版本不相容、binding 缺失或多義時，SHALL NOT 送出動詞的請求。

200 到 299 與 304 以外、低於 400 的回應 SHALL 當成認不得的回應，SHALL NOT 採用它的內容，每一種請求都一樣。

CLI 與 Speclink Desktop 的請求、輸出與錯誤訊息 SHALL 維持不變，只有「名稱留在自己的路徑區段」與沒有宣告 repo 的 checkout 除外：握手確認的 repo key 不能放進標頭時，之後的請求不帶它。

#### Scenario: 兩種方式的請求相同

- **WHEN** 以 HTTP 連線與以送出函式各執行一次「寫入提案」，專案是 `acme`、repo 是 `backend`
- **THEN** 兩邊的方法、路徑、內容與 repo 標頭相同；只有前者有 `Authorization`

#### Scenario: 送出函式得到拒絕

- **WHEN** 送出函式回傳 409，內容的 reason 是 `refused`、message 是 `change 'demo' has unfinished tasks`
- **THEN** 用戶端得到的錯誤訊息與 reason，和直接連線收到同一個回應時相同

#### Scenario: 送出函式得到轉址

- **WHEN** 送出函式回傳 302，內容的形狀和正常的回應相同；分別執行讀取變更與取得規格快照
- **THEN** 兩者都回報認不得的回應，沒有再送出請求

### Requirement: 名稱留在自己的路徑區段

協定用戶端把變更、討論、capability、任務或工單的名稱放進請求的路徑時，SHALL 把它編碼成一個路徑區段：名稱裡的 `/`、`?`、`#`、`%` 與空白都以百分號編碼。文件的路徑（例如 `specs/<capability>`）SHALL 逐段編碼，段與段之間的 `/` 照留。Server 因此收到使用者寫的名稱，找不到就說找不到；一個名稱 SHALL NOT 使請求讀到、改到或刪掉它沒有寫出的對象。

以前名稱照原樣接進網址，`speclink discard "demo#x"` 在連到遠端的 checkout 會刪掉變更 `demo` 並回報成功。CLI、Speclink Desktop 與 createEngine 共用這條規則。

`.` 與 `..` 不能編碼成區段，這條需求不涵蓋這兩個名稱。createEngine 對所有名稱的保證見 node-sdk「createEngine 經 send 連到 Server」。

#### Scenario: 名稱含有 # 時丟棄變更

- **WHEN** Server 上有變更 demo，在連到它的 checkout 執行 `speclink discard "demo#x" --force`
- **THEN** exit code 是 1；stderr 和本機專案執行同一個指令相同；變更 demo 還在

##### Example: 名稱與路徑

| 名稱 | 丟棄變更的路徑 |
| --- | --- |
| `add-auth` | `/changes/add-auth?force=false` |
| `demo#x` | `/changes/demo%23x?force=false` |
| `demo?force=true#` | `/changes/demo%3Fforce%3Dtrue%23?force=false` |
| `../discussions/topic-one` | `/changes/..%2Fdiscussions%2Ftopic-one?force=false` |
