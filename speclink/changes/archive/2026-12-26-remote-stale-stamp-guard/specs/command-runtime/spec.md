## ADDED Requirements

### Requirement: 沿用章的引擎命令

引擎 SHALL 有一個沿用章的寫入命令，名稱是 `stamp-carry`，參數的鍵是 `change`、`headCommit` 與 `stations`。命令 SHALL 只依儲存裡的章、工單與任務，以及參數帶來的判定執行；SHALL NOT 讀取檔案系統或 git。

- 沒有章、寫碼任務沒有全部完成、任務總數和章記下的不同、或未結工單末輪還有必修 finding 時，SHALL 以 `refused` 拒絕，訊息和 `speclink review carry` 相同。
- 判定和目前的章或工單對不上時 SHALL 以 `refused` 拒絕；判定自己互相矛盾或形狀不對時 SHALL 以 `invalid_argv` 拒絕；兩者都零寫入。
- 結果是 `carried` 時，SHALL 正好回報一筆 `stamps-carried` 事件，內容有 `change`（字串）、`commit`（字串）與 `stations`（字串陣列，依序為更新過的 `review`、`verify`）；SHALL NOT 回報 `review-stamped` 或 `verify-stamped`。
- 結果是 `unchanged` 或 `needsRecheck` 時，SHALL NOT 寫入，也 SHALL NOT 回報事件。
- 唯讀的宿主與執行前掛鉤的 `read` SHALL 把這個命令當成寫入而拒絕。

命令 SHALL NOT 有對應的 argv 動詞：`speclink review carry` 需要 checkout，由執行端判定之後再執行它。CLI 本機專案的輸出 SHALL 維持逐位元不變。

#### Scenario: 沿用回報一筆事件

- **WHEN** 兩站都有章，以 `app.txt` 為 `sameEdit` 的判定執行命令
- **THEN** 結果是 `carried`；回報正好一筆事件 `stamps-carried`，`stations` 是 `["review", "verify"]`，`commit` 等於參數的 `headCommit`

#### Scenario: 判定對不上目前的章

- **WHEN** 參數裡 `app.txt` 看到的指紋不是 review 章目前記下的指紋
- **THEN** 命令以 `refused` 拒絕，零寫入，沒有事件

#### Scenario: 執行前掛鉤可以拒絕

- **WHEN** 宿主的執行前掛鉤拒絕 `stamp-carry`、原因是「合併由發版負責人處理」
- **THEN** 命令以 `refused` 拒絕並帶這個原因，儲存沒有收到提交

## MODIFIED Requirements

### Requirement: 引擎提供全部命令名稱的清單

<!-- BEFORE: 正式規格寫 54 個名稱，實際已有 55 個：加入 `discuss-set-cut` 那次沒有更新這個數字。新增 `stamp-carry` 之後是 56 個。 -->

引擎 SHALL 提供一份命令名稱的清單：每一種引擎命令的名稱在清單裡正好出現一次，清單 SHALL NOT 含任何不是引擎命令名稱的字串。清單裡的名稱 SHALL 與「引擎命令有穩定的名稱與可序列化的參數」規定的名稱逐字相同。引擎的測試 SHALL 釘住這個對應：新增一種命令而清單沒有它的名稱、或清單多出一個沒有對應命令的名稱時，測試 SHALL 失敗。這份清單 SHALL NOT 帶命令的其他性質（例如會不會寫入）。

#### Scenario: 清單與命令的種類一一對應

- **WHEN** 把清單裡的名稱與每一種引擎命令的名稱各自排序後比較
- **THEN** 兩者逐項相同；目前是 56 個名稱，含 `new-change`、`claim-release`、`discuss-add-round`、`workflow-config-edit` 與 `stamp-carry`

#### Scenario: 清單沒有重複的名稱

- **WHEN** 檢視清單
- **THEN** 沒有任何名稱出現兩次

#### Scenario: 清單漏掉一個命令時測試失敗

- **WHEN** 引擎多了一種命令，而清單沒有加上它的名稱
- **THEN** 引擎的測試失敗，失敗訊息點名缺少的名稱

### Requirement: 引擎提供全部事件名稱的清單

<!-- BEFORE: 正式規格寫 37 個名稱，實際已有 38 個：加入 `discussion-cut-set` 那次沒有更新這個數字。新增 `stamps-carried` 之後是 39 個。 -->

引擎 SHALL 提供一份清單，列出每一種領域事件的種類名，每個名稱正好一次；命令層回報的每一筆事件的種類名 SHALL 在這份清單裡。清單裡名稱的順序 SHALL NOT 是契約的一部分。清單 SHALL 與事件種類的定義保持一致：新增一種事件而沒有把名稱加進清單時，自動化檢查 SHALL 失敗。清單 SHALL NOT 帶事件的其他性質。

#### Scenario: 清單涵蓋每一種事件

- **WHEN** 取得引擎的事件名稱清單
- **THEN** 它含 39 個不重複的名稱，包括 `change-created`、`task-completed`、`review-stamped`、`stamps-carried`、`discussion-promoted`、`workflow-config-changed`、`discussion-unlinked` 與 `change-provenance-changed`

#### Scenario: 回報的事件名稱都在清單裡

- **WHEN** 依序執行建立變更、勾選任務、從討論轉出變更、廢棄變更，收集每次執行回報的事件種類名
- **THEN** 每一個名稱都在清單裡
