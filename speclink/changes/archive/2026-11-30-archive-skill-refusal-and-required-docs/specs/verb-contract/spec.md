## ADDED Requirements

### Requirement: status 標示必要的文件

`speclink status --change <name> --json` 的 `artifacts` 每一項 SHALL 增列 `required`（布林值）：這份文件在流程定義的 `applyRequires` 裡，或是其中某一份文件的前置（沿流程定義的前置關係一路往回推）時 SHALL 是 `true`，否則 SHALL 是 `false`。它 SHALL 只由流程定義決定，SHALL NOT 隨文件是否已寫而改變。`required` SHALL 放在該項的 `status` 之後、`missingDeps` 之前；其他鍵、鍵的順序與 `isComplete`、`applyRequires` 的值 SHALL 不變。這是刻意的輸出變更：變更前文件項目沒有這個鍵。

人眼輸出（不帶 `--json`）SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。變更不存在時 SHALL 照既有的方式以非零 exit code 與既有的訊息結束。這個動詞只讀取，SHALL NOT 寫入任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的 `required`：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到不回報這個欄位的舊版 Server 時，文件項目 SHALL 沒有 `required`，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與現在的 `status` 相同地失敗；這是讀取，沒有 revision 衝突的情況。

#### Scenario: spec-driven 的變更標出選填的 design

- **WHEN** 對 spec-driven 的變更 add-demo 執行 `speclink status --change add-demo --json`
- **THEN** exit code 是 0；proposal、specs、tasks 三項的 `required` 是 `true`，design 的 `required` 是 `false`；每一項的鍵依序是 `id`、`outputPath`、`status`、`required`，被擋的項目最後另有 `missingDeps`

##### Example: 內建流程的 required

| 流程 | proposal | design | specs | tasks |
| --- | --- | --- | --- | --- |
| spec-driven（`applyRequires` 是 tasks；tasks 的前置是 specs，specs 的前置是 proposal） | `true` | `false` | `true` | `true` |
| no-spec-change（`applyRequires` 是 tasks；tasks 的前置是 proposal） | `true` | `false` | 沒有這份文件 | `true` |

#### Scenario: required 不隨文件狀態改變

- **WHEN** 同一個變更在寫 design 之前與之後各執行一次 `speclink status --change add-demo --json`
- **THEN** 兩次 design 的 `required` 都是 `false`，只有 `status` 從 `ready` 變成 `done`

#### Scenario: 人眼輸出不變

- **WHEN** 執行 `speclink status --change add-demo` 與 `speclink status --change add-demo --no-color`
- **THEN** 輸出與變更前逐位元相同

#### Scenario: 變更不存在

- **WHEN** 執行 `speclink status --change ghost --json`
- **THEN** exit code 非零，訊息與變更前相同，stdout 沒有 JSON

#### Scenario: 舊版 Server 不回報時鍵不出現

- **WHEN** 連到文件項目沒有 `required` 的舊版 Server，執行 `speclink status --change add-demo --json`
- **THEN** exit code 是 0，文件項目沒有 `required`，其他鍵照常
