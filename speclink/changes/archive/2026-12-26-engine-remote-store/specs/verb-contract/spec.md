## ADDED Requirements

### Requirement: 遠端沒有指定變更時的失敗和本機相同

在連到遠端的 checkout 執行 `artifact cat`、`new artifact`、`task done`、`task undone` 時，沒有寫變更名稱，結果 SHALL 依 Server 上進行中的變更決定，並和本機專案執行同一個指令相同：

| 進行中的變更 | 結果 |
| --- | --- |
| 沒有 | exit code 1；stderr 是 `Error: No active changes. Create one with: speclink new change <name>`；stdout 是空的 |
| 正好一個 | 用它，和寫了名稱相同 |
| 兩個以上 | exit code 1；stderr 列出全部名稱並請使用者指定；stdout 是空的 |

沒有選到變更的兩種結果 SHALL NOT 送出讀取文件或寫入的請求，帶 `--json` 時相同。以前沒有進行中的變更時，這四個動詞在遠端把那一行印到 stdout 並以 0 結束，什麼都沒做；呼叫端會把它當成文件的內容或成功的結果。

沒有寫變更名稱、文件種類也寫錯時，`artifact cat` 與 `new artifact` SHALL 先決定變更、再檢查種類，和本機專案相同：沒有進行中的變更時，錯誤是上表的第一列。`new artifact spec` 沒有寫 capability 的名稱時，錯誤文字 SHALL 和本機專案相同。

`status`、`analyze`、`instructions`、`drift` SHALL 維持不變：沒有進行中的變更時，兩種模式都把那一行印到 stdout 並以 0 結束。

#### Scenario: 沒有進行中的變更時讀取文件

- **WHEN** Server 上沒有進行中的變更，執行 `speclink artifact cat proposal`
- **THEN** exit code 是 1；stdout 是空的；stderr 和本機專案沒有變更時相同

#### Scenario: 沒有進行中的變更時寫入與勾任務

- **WHEN** Server 上沒有進行中的變更，分別執行 `speclink new artifact proposal --stdin`、`speclink task done 1`、`speclink task undone 1 --json`
- **THEN** 三者的 exit code 都是 1，stdout 都是空的，stderr 都和本機專案相同；Server 沒有收到寫入的請求

#### Scenario: 種類也寫錯

- **WHEN** Server 上沒有進行中的變更，執行 `speclink artifact cat notes`
- **THEN** exit code 是 1；stderr 是 `Error: No active changes. Create one with: speclink new change <name>`，和本機專案相同

#### Scenario: 沒有寫 capability 的名稱

- **WHEN** Server 上正好有一個進行中的變更，執行 `speclink new artifact spec`
- **THEN** exit code 是 1；stderr 以 `Error: Capability name is required for spec type.` 開頭，和本機專案相同

#### Scenario: 查詢動詞維持一行提示

- **WHEN** Server 上沒有進行中的變更，執行 `speclink status`
- **THEN** exit code 是 0；stdout 是 `No active changes. Create one with: speclink new change <name>`
