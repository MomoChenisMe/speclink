## ADDED Requirements

### Requirement: 遠端封存的旗標

在連到遠端的 checkout 執行 `speclink archive <change>` 時，`--skip-specs`、`--no-validate`、`--mark-tasks-complete` SHALL 由 Server 的引擎照做，效果和本機專案相同：

| 旗標 | 效果 |
| --- | --- |
| `--skip-specs` | 封存變更，正式規格不變 |
| `--no-validate` | 略過封存前的結構檢查；合併檢查照舊 |
| `--mark-tasks-complete` | 先把任務清單全部勾選，再封存 |

- 成功時 exit code SHALL 是 0，stdout SHALL 和本機專案的同一個指令相同；帶與不帶 `--no-color` 都一樣。唯一的例外是本機備份的那一行（`Snapshot created for unarchive support.`）：遠端的封存不留本機備份，SHALL 沒有這一行。
- 引擎或宿主的執行前掛鉤拒絕時，exit code SHALL 是 1，原因 SHALL 原文印到 stderr，Server 的儲存 SHALL 沒有任何寫入。
- Server 的握手回應沒有宣告支援封存旗標，而指令帶了三個旗標中的任何一個時，指令 SHALL 以 exit code 1 結束，stderr 點名帶了哪些旗標並說明這台 Server 不支援，stdout 是空的，SHALL NOT 送出封存請求。
- 沒有帶這三個旗標時，指令的輸出、exit code 與結果 SHALL 和之前逐位元相同，不論 Server 有沒有宣告。
- 無法連線與登入失效的行為 SHALL 和其他遠端寫入動詞相同：exit code 1，原因印到 stderr，沒有寫入。
- 封存 SHALL 沒有 `--json` 形式；輸出的文字 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

#### Scenario: 遠端帶 --skip-specs 封存

- **WHEN** Server 宣告支援封存旗標，變更 demo 的任務全部完成、有一份修改規格 auth 的 delta，在連到遠端的 checkout 執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 0；demo 在 Server 的封存區；Server 上規格 auth 的內容逐位元不變

#### Scenario: 遠端帶 --mark-tasks-complete 封存

- **WHEN** 變更 demo 有 3 個任務、1 個已勾，在連到遠端的 checkout 執行 `speclink archive demo --mark-tasks-complete -y`
- **THEN** exit code 是 0；封存後的任務清單 3 個任務都是已勾

#### Scenario: 遠端帶 --no-validate 仍受合併檢查

- **WHEN** 變更 demo 的 delta 用 MODIFIED 改一條正式規格沒有的需求，在連到遠端的 checkout 執行 `speclink archive demo --no-validate -y`
- **THEN** exit code 是 1；stderr 和本機專案執行同一個指令相同；Server 的儲存沒有寫入

#### Scenario: Server 太舊時不誤封存

- **WHEN** Server 的握手回應沒有宣告支援封存旗標，執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 1；stdout 是空的；stderr 含 `--skip-specs` 並說明這台 Server 不支援；Server 沒有收到封存請求

#### Scenario: Server 太舊但沒有帶旗標

- **WHEN** Server 的握手回應沒有宣告支援封存旗標，執行 `speclink archive demo -y`
- **THEN** 封存照常執行，stdout 與 exit code 和之前逐位元相同

#### Scenario: 宿主拒絕跳過檢查

- **WHEN** 宿主的執行前掛鉤在 `skipSpecs` 是 true 時拒絕封存、原因是「封存要套用規格」，執行 `speclink archive demo --skip-specs -y`
- **THEN** exit code 是 1；stderr 含「封存要套用規格」；demo 仍在進行中的清單裡

#### Scenario: 遠端的結構檢查不通過時印出原因

- **WHEN** 變更 demo 的任務全部完成、結構檢查不通過，在連到遠端的 checkout 執行 `speclink archive demo -y`，再執行 `speclink archive demo --no-validate -y`
- **THEN** 前者的 exit code 是 1，stderr 和本機專案執行同一個指令相同（文件路徑的本機資料夾除外），列出每一條錯誤；後者的 exit code 是 0，demo 在 Server 的封存區
