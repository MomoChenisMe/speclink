## ADDED Requirements

### Requirement: 封存端點接受封存旗標

`POST /changes/{name}/archive` SHALL 接受三個選填的 query 參數，並交給引擎的封存命令：

| 參數 | 對應的 CLI 旗標 |
| --- | --- |
| `skipSpecs` | `--skip-specs` |
| `noValidate` | `--no-validate` |
| `markTasksComplete` | `--mark-tasks-complete` |

- 值 SHALL 是 `true` 或 `false`；缺席 SHALL 讀作 `false`；其他值 SHALL 回 400、reason 為 `invalid_argument`，沒有寫入。
- 既有的 `carryReview` 與 `carryVerify` SHALL 不變，五個參數 SHALL 能同時使用。
- 宿主的執行前掛鉤 SHALL 在執行之前收到這三個值，鍵是 `skipSpecs`、`noValidate`、`markTasksComplete`；掛鉤拒絕時 SHALL 回 409、reason 為 `refused`，沒有寫入。
- 帶 `markTasksComplete=true` 時，勾選任務與封存 SHALL 在同一次提交裡：封存被拒絕時任務清單 SHALL 維持原樣。
- 回應的形狀與狀態碼 SHALL 不變：未認證是 401，沒有寫入權限是 403，找不到變更是 404，引擎拒絕是 409 `refused`，版本衝突是 409 `revision_conflict`。
- 變更的文件不合格時（結構檢查不通過、delta 沒有任何操作、同一天同名的變更已經封存過）SHALL 回 409、reason 為 `refused`，訊息是引擎的原文，沒有寫入；SHALL NOT 回 500。

#### Scenario: 三個參數都交給引擎

- **WHEN** 有寫入權限的呼叫者對有未勾任務、有一份 delta 的變更 demo 送出 `POST /changes/demo/archive?skipSpecs=true&noValidate=true&markTasksComplete=true`
- **THEN** 回應是 200；demo 的任務全部已勾並移進封存區；正式規格不變

#### Scenario: 缺席讀作 false

- **WHEN** 對同一個變更送出 `POST /changes/demo/archive`
- **THEN** 回應是 409、reason 是 `refused`，訊息是任務未完成的原文；任務清單不變

#### Scenario: 值不是布林

- **WHEN** 送出 `POST /changes/demo/archive?skipSpecs=maybe`
- **THEN** 回應是 400、reason 是 `invalid_argument`；demo 仍在進行中的清單裡

#### Scenario: 掛鉤收到旗標

- **WHEN** 執行前掛鉤記下收到的參數並放行，送出 `POST /changes/demo/archive?skipSpecs=true`
- **THEN** 掛鉤收到命令名稱 `archive`，參數的 `skipSpecs` 是 true、`noValidate` 是 false、`markTasksComplete` 是 false

#### Scenario: 封存被拒絕時任務不會被勾選

- **WHEN** 變更 demo 有未勾的任務、delta 有合併檢查會拒絕的操作，送出 `POST /changes/demo/archive?markTasksComplete=true`
- **THEN** 回應是 409；demo 的任務清單逐位元不變

#### Scenario: 文件不合格的拒絕也是 409

- **WHEN** 變更 demo 的任務全部完成、結構檢查不通過，送出 `POST /changes/demo/archive`
- **THEN** 回應是 409、reason 是 `refused`，訊息以 `Validation failed:` 開頭並列出每一條錯誤；demo 仍在進行中的清單裡
