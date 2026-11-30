## ADDED Requirements

### Requirement: beforeCommand 放行時回傳 fields

createHost 的 beforeCommand 掛鉤回傳 `{ allow: true }` 時 SHALL 接受選填的 `fields`（物件，字串對字串）。它的行為 SHALL 等同宿主套件「放行封存時附上宿主的欄位」：命令是 `archive` 時寫進被封存的變更、蓋過同名的鍵；其他命令忽略。`fields` 不是物件、或任一值不是字串時，host.dispatch 與 host.handleRequest 的 Promise SHALL 以 code 為 `internal` 的 Error 拒絕（和 beforeCommand 拋出例外時相同），訊息 SHALL 指出是 beforeCommand 的 `fields`，儲存 SHALL 沒有變動。欄位不合自由欄位的規則時 SHALL 同樣不封存：host.dispatch 的 Promise SHALL 以 code 為 `internal` 的 Error 拒絕，host.handleRequest SHALL 回狀態碼 500、reason 為 `internal` 的回應。欄位合規則、但被封存的變更容不下它們時（併入之後超過 32 個鍵、變更既有的自由欄位區塊含有讀取略過的內容）SHALL 以 `refused` 結束且不封存：host.dispatch 的 Promise SHALL 以 code 為 `refused` 的 Error 拒絕，host.handleRequest SHALL 回狀態碼 409、reason 為 `refused` 的回應，訊息 SHALL 點名這個變更。沒有 `fields`、或 `fields` 是空物件時，行為 SHALL 與既有的 `{ allow: true }` 相同。既有的三種回答（沒有回傳、`{ allow: true }`、`{ allow: false, reason }`）SHALL 維持既有的行為。套件的型別宣告 SHALL 把放行回答寫成 `{ allow: true; fields?: Record<string, string> }`。

#### Scenario: 掛鉤放行封存並回傳欄位

- **WHEN** 以 `reservedFieldPrefixes: ['host.']` 建立宿主，beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { 'host.archive-basis': 'fingerprint' } }`，對一個符合封存條件的變更 dispatch(['archive', 'add-demo'])
- **THEN** dispatch 成功；之後 dispatch(['list', '--archived', '--json']) 的這一筆 `fields` 含 `'host.archive-basis': 'fingerprint'`

#### Scenario: 值不是字串

- **WHEN** beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { n: 1 } }`
- **THEN** dispatch 以 code 為 `internal` 的 Error 拒絕，訊息指出 beforeCommand 的 `fields`；變更沒有被封存

#### Scenario: 變更容不下欄位

- **WHEN** 變更 demo 的自由欄位已經有 32 個鍵，beforeCommand 對 `archive` 回傳 `{ allow: true, fields: { 'host.archive-basis': 'commit' } }`，dispatch(['archive', 'demo'])
- **THEN** dispatch 以 code 為 `refused` 的 Error 拒絕，訊息點名 demo；變更沒有被封存

#### Scenario: 既有的回答不變

- **WHEN** beforeCommand 分別沒有回傳、回傳 `{ allow: true }`、回傳 `{ allow: false, reason: '還沒合併' }`，各對同樣的變更 dispatch(['archive', …])
- **THEN** 前兩者封存成功且寫入的 metadata 與新增這條需求前相同；第三者以 `refused` 與原因「還沒合併」拒絕

#### Scenario: 其他命令忽略

- **WHEN** beforeCommand 對每個命令都回傳 `{ allow: true, fields: { 'host.seen': '1' } }`，dispatch(['new', 'change', 'add-x'])
- **THEN** 變更建立成功，它的自由欄位沒有 `host.seen`
