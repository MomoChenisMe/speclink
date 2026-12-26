## ADDED Requirements

### Requirement: 遠端變更的排列順序和本機相同

在連到遠端的 checkout 列出多個變更時，順序 SHALL 和內容、修改時間與建立時間都相同的本機專案一致：

- `speclink list`、`speclink list --sort <值>` 的人眼輸出與 `--json` 的 `changes`：依 `--sort` 的值，沒有帶時依最近修改。
- `speclink validate` 一次驗多個變更的人眼輸出與 `--json`：依最近修改。
- 沒有寫變更名稱、而有多個變更可選時的錯誤訊息：依最近修改列出名稱。

修改時間 SHALL 是 Server 的儲存回報的時間，比較到整秒；時間相同時 SHALL 依名稱排序。`--sort` 的值不是 `name`、`created` 或 `modified` 時 SHALL 當成 `modified`，和本機相同。除了順序，這些輸出的文字、`--json` 的欄位、`--no-color` 的行為與 exit code SHALL 不變。

Server 太舊、沒有回報修改時間時，依最近修改的清單 SHALL 依名稱排序，指令 SHALL 照常以 0 結束。這些指令送出的請求 SHALL 不變。

#### Scenario: 預設依最近修改

- **WHEN** Server 上 a 於 10:00 修改、b 於 12:00 修改，執行 `speclink list --json`
- **THEN** exit code 是 0；`changes` 的順序是 b、a

#### Scenario: 依建立時間

- **WHEN** a 比 b 晚一天建立，但 b 比較晚修改，執行 `speclink list --sort created`
- **THEN** a 列在 b 前面

#### Scenario: 驗多個變更

- **WHEN** Server 上 a 於 10:00 修改、b 於 12:00 修改，兩者都有效，執行 `speclink validate --changes --json`
- **THEN** exit code 是 0；結果的順序是 b、a

#### Scenario: Server 沒有回報修改時間

- **WHEN** Server 回傳的 a 與 b 都沒有 `modifiedAt`，執行 `speclink list`
- **THEN** exit code 是 0；順序是 a、b；stderr 沒有內容
