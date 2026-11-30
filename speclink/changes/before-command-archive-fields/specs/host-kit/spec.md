## MODIFIED Requirements

### Requirement: 執行前掛鉤可以拒絕命令

有提供執行前掛鉤時，宿主套件 SHALL 對每次呼叫正好問它一次，並交給它身分、範圍、命令的穩定名稱與命令的參數。掛鉤 SHALL 只能回答放行或拒絕；它 SHALL NOT 能改變命令、參數或結果，唯一的例外是放行封存時附上要寫進該變更的自由欄位（見「放行封存時附上宿主的欄位」）。拒絕時，這次呼叫 SHALL 以錯誤碼 `refused` 結束，訊息 SHALL 是宿主給的原因（原因是空字串時用固定的文字），儲存 SHALL 沒有收到提交，提交後掛鉤 SHALL NOT 被呼叫。對流程設定寫入以外的命令，掛鉤 SHALL 在引擎執行之前被問，拒絕時儲存 SHALL 連讀取都沒有收到。沒有提供執行前掛鉤時 SHALL 一律放行。

#### Scenario: 拒絕封存並帶原因

- **WHEN** 執行前掛鉤對命令 `archive` 回答拒絕、原因「程式碼還沒合併」，使用者經宿主套件封存一個任務全部完成的變更
- **THEN** 呼叫以 `refused` 失敗，訊息是「程式碼還沒合併」；該變更仍在進行中的清單裡；儲存沒有收到提交，也沒有收到列出與讀取

#### Scenario: 掛鉤看得到參數裡的旗標

- **WHEN** 使用者帶「未通過審查也放行」的旗標封存變更 demo
- **THEN** 執行前掛鉤收到命令名稱 `archive`，參數裡變更名稱是 demo、這個旗標的欄位是 true

#### Scenario: 放行時照常執行

- **WHEN** 執行前掛鉤對全部命令回答放行，使用者建立一個變更
- **THEN** 變更建立成功，結果和沒有掛鉤時相同；掛鉤正好被問一次

#### Scenario: 查詢也會被問

- **WHEN** 執行前掛鉤對命令 `list` 回答拒絕，使用者列出變更
- **THEN** 呼叫以 `refused` 失敗，沒有回傳任何變更的資料

## ADDED Requirements

### Requirement: 放行封存時附上宿主的欄位

執行前掛鉤的放行回答 SHALL 能帶一組選填的自由欄位（鍵對字串值）。命令是 `archive` 時，宿主套件 SHALL 把這組欄位寫進被封存的變更的自由欄位，和封存時間同一次提交：同名的鍵 SHALL 以掛鉤給的值為準，變更既有的其他鍵 SHALL 原樣保留。封存之後這些欄位 SHALL 隨變更進入封存，已封存清單的 `fields` SHALL 讀得到它們。命令不是 `archive` 時，放行回答帶的欄位 SHALL 被忽略，命令 SHALL 照常執行。放行回答沒有欄位、或欄位是空的時候，封存寫入的內容 SHALL 與沒有這條需求時逐位元相同。

這組欄位 SHALL 視為宿主附上的欄位（「宿主保留的自由欄位鍵」所指的那一類）：保留前綴底下的鍵 SHALL 可以寫入，SHALL NOT 受保留鍵的檢查限制。它們 SHALL 符合自由欄位的規則（鍵的形狀、值是不含換行與控制字元的 0 到 1024 個位元組、一組不超過 32 個鍵）。這組欄位自己不合規則時，錯在宿主的程式：這次呼叫 SHALL 以失敗結束，程序內的呼叫錯誤碼 SHALL 是 `error`，經 HTTP 入口時回應 SHALL 是 500、reason 為 `internal`；訊息 SHALL 以 `beforeCommand` 開頭，指出是執行前掛鉤的欄位並帶引擎的說明。這組欄位合規則、但被封存的變更容不下它們時——併入之後一份文件超過 32 個鍵、變更既有的自由欄位區塊含有讀取略過的內容（掛鉤給的值和既有的值相同時也算）、或變更沒有 metadata 文件——錯在變更現在的狀態：這次呼叫 SHALL 以錯誤碼 `refused` 結束，經 HTTP 入口時回應 SHALL 是 409、reason 為 `refused`；訊息 SHALL 點名這個變更、說明宿主在封存時附上欄位，並帶引擎對要修什麼的說明。兩種失敗同時成立時 SHALL 回報前一種。兩種失敗都一樣：變更 SHALL NOT 被封存，儲存 SHALL 沒有收到提交，提交後掛鉤 SHALL NOT 被呼叫。檢查 SHALL 在封存的任何寫入之前完成。掛鉤放行而引擎自己的守門拒絕封存時，欄位 SHALL NOT 被寫入。

執行前掛鉤收到的命令參數 SHALL NOT 含這組欄位；命令與請求自己 SHALL NOT 有帶入這組欄位的途徑，它們只來自掛鉤的回答。呼叫入口時附上的自由欄位 SHALL 維持既有的行為（只在建立變更或討論時生效），SHALL NOT 因為這條需求在封存時寫入。封存的輸出、事件與錯誤碼 SHALL 不變。經宿主套件的每一個門（程序內的呼叫、HTTP 入口）封存 SHALL 得到相同的結果；連到遠端的 CLI 經 HTTP 入口封存時，revision 衝突、離線與認證失效的行為 SHALL 與既有的封存相同。沒有宿主套件的本機專案 SHALL 不受影響。引擎 SHALL 仍然只存放這些欄位，SHALL NOT 解讀任何鍵或值。

#### Scenario: 放行封存並記下依據

- **WHEN** 執行前掛鉤對 `archive add-demo` 回答放行並附上欄位 `host.archive-basis` 值 `fingerprint`（`host.` 是宿主的保留前綴），add-demo 符合封存的條件
- **THEN** 封存成功；已封存清單裡這一筆的 `fields` 含 `"host.archive-basis": "fingerprint"`

#### Scenario: 蓋過同名的鍵並保留其他鍵

- **WHEN** add-demo 封存前的自由欄位是 `archive-reason` 值「舊的原因」與 `ticket` 值 `PROJ-1`，掛鉤放行並附上 `archive-reason` 值「程式碼在另一個 repo」
- **THEN** 封存後 `archive-reason` 是「程式碼在另一個 repo」，`ticket` 仍是 `PROJ-1`

##### Example: 各種放行回答對封存的效果

| 命令 | 放行回答的欄位 | 結果 |
| --- | --- | --- |
| `archive` | 沒有 | 封存成功，metadata 與沒有這條需求時相同 |
| `archive` | `{ "host.archive-basis": "commit" }` | 封存成功，欄位寫入 |
| `archive` | `{ "Bad Key": "x" }` | `error`（HTTP 入口是 500 `internal`），不封存，零寫入 |
| `archive` | 值含換行 | `error`（HTTP 入口是 500 `internal`），不封存，零寫入 |
| `archive` | 掛鉤自己給了 33 個鍵 | `error`（HTTP 入口是 500 `internal`），不封存，零寫入 |
| `archive` | `{ "host.archive-basis": "commit" }`，變更已經有 32 個鍵 | `refused`（HTTP 入口是 409 `refused`），不封存，零寫入 |
| `archive` | `{ "host.archive-basis": "commit" }`，變更既有的區塊含讀取略過的內容 | `refused`（HTTP 入口是 409 `refused`），不封存，零寫入 |
| `change field set` | `{ "host.archive-basis": "commit" }` | 命令照常執行，這組欄位沒有寫入 |
| `list` | `{ "x": "y" }` | 照常列出，沒有寫入 |

#### Scenario: 其他命令忽略欄位

- **WHEN** 執行前掛鉤對全部命令回答放行並附上欄位 `host.seen` 值 `1`，使用者建立一個變更、再列出變更
- **THEN** 兩次呼叫都成功；新變更的自由欄位沒有 `host.seen`

#### Scenario: 欄位不合規則時不封存

- **WHEN** 掛鉤對 `archive add-demo` 回答放行並附上鍵 `Bad Key`
- **THEN** 呼叫以錯誤碼 `error` 失敗（經 HTTP 入口是 500、reason 為 `internal`），訊息以 `beforeCommand` 開頭並指出是執行前掛鉤的欄位；add-demo 仍在進行中的清單裡，正式規格沒有變動，儲存沒有收到提交，提交後掛鉤沒有被呼叫

#### Scenario: 變更容不下欄位時拒絕

- **WHEN** add-demo 的自由欄位已經有 32 個鍵，掛鉤對 `archive add-demo` 回答放行並附上新的鍵 `host.archive-basis` 值 `commit`
- **THEN** 呼叫以錯誤碼 `refused` 失敗（經 HTTP 入口是 409、reason 為 `refused`），訊息點名 add-demo 並說明一份文件最多 32 個鍵；add-demo 仍在進行中的清單裡，正式規格沒有變動，儲存沒有收到提交，提交後掛鉤沒有被呼叫

#### Scenario: 引擎的守門拒絕時欄位沒有寫入

- **WHEN** add-demo 還有未完成的任務，掛鉤對 `archive add-demo` 回答放行並附上欄位
- **THEN** 呼叫照引擎的拒絕結束；add-demo 的自由欄位沒有那組欄位

#### Scenario: 經 HTTP 入口的封存相同

- **WHEN** 連到遠端的 CLI 對同一個宿主執行 `speclink archive add-demo`，掛鉤放行並附上 `host.archive-basis` 值 `commit`
- **THEN** CLI 的輸出與 exit code 和沒有欄位時相同；已封存清單裡這一筆的 `fields` 含那個鍵
