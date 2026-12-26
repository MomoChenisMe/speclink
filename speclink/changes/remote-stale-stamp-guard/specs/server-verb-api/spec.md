## ADDED Requirements

### Requirement: 讀取章與沿用章的端點

server SHALL 提供兩條端點，讓有 checkout 的用戶端在合併之後沿用品質關卡的章。Server SHALL NOT 讀取 git、程式碼或 patch。

| 端點 | 權限 | 用途 |
| --- | --- | --- |
| `GET /changes/{name}/stamps` | 讀取 | 有章的每一站：章涵蓋的檔與指紋，以及未結工單涵蓋的檔與輪數 |
| `POST /changes/{name}/stamps/carry` | editor | 收下每站每檔的判定，沿用有章的站 |

讀取端點：

- 變更沒有任何章、寫碼任務沒有全部完成、任務總數和章記下的不同、或有章那一站的未結工單末輪還有必修 finding 時，SHALL 回 409 `refused`，訊息 SHALL 和本機 `speclink review carry` 的拒絕訊息相同。
- 內嵌宿主的執行前掛鉤 SHALL 收到命令名稱 `show` 與這個變更的名稱；掛鉤拒絕時回 409 `refused`。這條讀取 SHALL 遵守 `host-kit`「入口的文件讀取先問執行前掛鉤」的同一條規則：先問掛鉤，允許後才讀儲存。

寫入端點 SHALL 先重做讀取端點的檢查，再核對請求，最後一次提交：

- 請求的站與目前有章的站不同、某一站的檔和章與未結工單涵蓋的檔不同、判定時看到的指紋不是章目前記下的指紋、或判定時看到的未結工單輪數不是目前的輪數（含工單在途中被開立或消耗）時，SHALL 回 409 `refused`，訊息請呼叫端重新執行 `speclink review carry`，零寫入。
- `unchanged` 的檔指紋和章不同、`rechecked` 的檔不在未結工單裡、同一站有重複的路徑、指紋或 commit 的形狀不對、站名或判定的值不認得時，SHALL 回 400 `invalid_argument`，零寫入。
- 有任何一個檔的判定是 `changed` 時，SHALL 回 200、`state` 是 `needsRecheck`，零寫入。
- 每個檔都是 `unchanged` 而且沒有未結工單時，SHALL 回 200、`state` 是 `unchanged`，零寫入。
- 其餘情況 SHALL 依「審查章於合併時沿用」與「驗證章於合併時沿用」更新兩站的章、消耗未結工單，回 200、`state` 是 `carried`，並回報一筆 `stamps-carried` 事件。章與工單的異動 SHALL 在同一次提交裡。

兩條端點：未認證 SHALL 回 401；不是成員、或寫入端點的呼叫者不是 editor，SHALL 回 403；變更不存在 SHALL 回 404。

#### Scenario: 讀取有工單蓋住的章

- **WHEN** 變更 demo 的 review 站有章（含 `app.txt`）又有一張末輪零必修的未結工單（Scope 是 `app.txt`，1 輪），verify 站只有章，請求 `GET /changes/demo/stamps`
- **THEN** 回應是 200；`stations` 有 review 與 verify 兩項；review 的 `scope` 有 `app.txt` 與章記下的指紋，`ticket` 是 `{ "rounds": 1, "paths": ["app.txt"] }`；verify 沒有 `ticket`

#### Scenario: 沿用成功

- **WHEN** 以 `app.txt` 為 `sameEdit`、其餘檔為 `unchanged` 的判定請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 200、`state` 是 `carried`；兩站的章記下 `app.txt` 的新指紋、請求的 commit 與沿用時間；蓋章的時間、人與任務總數不變；提交裡有一筆 `stamps-carried` 事件

#### Scenario: 章在判定之後被重蓋

- **WHEN** 請求裡 `app.txt` 判定時看到的指紋不是 review 章目前記下的指紋
- **THEN** 回應是 409、reason 為 `refused`；兩站的章與工單逐位元不變；沒有事件

#### Scenario: 工單在判定之後多了一輪

- **WHEN** 用戶端讀取之後，別人在 demo 的 verify 站開了一張 Scope 是 `app.txt`、末輪零必修的工單，用戶端接著以沒有 `ticketRounds` 的判定請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 409、reason 為 `refused`；那張工單與兩站的章逐位元不變；沒有事件

#### Scenario: 沒有章

- **WHEN** 變更 demo 兩站都沒有章，請求 `GET /changes/demo/stamps`
- **THEN** 回應是 409、reason 為 `refused`，訊息說明沒有章可沿用

#### Scenario: 不實的複查宣告

- **WHEN** 請求把不在任何未結工單裡的 `src/b.rs` 判為 `rechecked`
- **THEN** 回應是 400、reason 為 `invalid_argument`；零寫入

#### Scenario: 讀者不能沿用

- **WHEN** 只有讀取權限的成員請求 `POST /changes/demo/stamps/carry`
- **THEN** 回應是 403；零寫入
