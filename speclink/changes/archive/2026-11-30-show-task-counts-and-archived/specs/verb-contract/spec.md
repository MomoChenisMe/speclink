## ADDED Requirements

### Requirement: show 帶任務數

`speclink show <change> --json` 的輸出 SHALL 在既有的鍵之外增列 `completedTasks`（整數）與 `totalTasks`（整數）：已完成的任務數與任務總數，數法 SHALL 與 `speclink list --json` 對同一個變更回報的 `completedTasks`、`totalTasks` 相同。兩個鍵 SHALL 對每一個變更都出現，不論是否帶 `--detail`、metadata 是否讀得成；變更沒有任務文件時兩個鍵 SHALL 都是 0。`show` 的對象是正式規格時 SHALL NOT 輸出這兩個鍵。

這是刻意的輸出變更：變更前 `show --json` 沒有這兩個鍵；變更後多出它們，既有的鍵與值不變。人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。三種執行方式（本機專案、連到遠端的 CLI、宿主套件）對相同的資料 SHALL 輸出相同的值；連到遠端的 CLI SHALL 以既有讀到的任務文件算出它們，SHALL NOT 另外發請求。這個動詞只讀取，SHALL NOT 寫入任何檔案。

#### Scenario: 進行中的變更帶出任務數

- **WHEN** 變更 demo 的任務文件有 5 個任務、其中 3 個已勾，執行 `speclink show demo --json`
- **THEN** exit code 是 0，輸出含 `"completedTasks": 3` 與 `"totalTasks": 5`，與 `speclink list --json` 裡 demo 這一項的值相同

#### Scenario: 沒有任務文件時是 0

- **WHEN** 變更 demo 只有提案、沒有任務文件，執行 `speclink show demo --json`
- **THEN** 輸出含 `"completedTasks": 0` 與 `"totalTasks": 0`

#### Scenario: 正式規格沒有任務數

- **WHEN** 執行 `speclink show auth --item-type spec --json`
- **THEN** 輸出沒有 `completedTasks` 與 `totalTasks`，與變更前逐位元相同

### Requirement: show 讀取已封存的變更

`speclink show <item>` 找不到名稱所指的進行中變更時 SHALL 依下列順序繼續找：沒有給 `--item-type change` 時先找正式規格；仍然沒有時改讀已封存的變更。已封存變更的名稱解析 SHALL 與 `speclink artifact cat --change` 同一份：名稱等於封存名稱者就是那一筆；否則取封存名稱去掉開頭日期後等於這個名稱的變更，有多筆時取最新的一筆。`--item-type spec` SHALL 只找正式規格。名稱不是單一路徑段時 SHALL 視為找不到。全部找不到時，錯誤代碼、訊息與 exit code SHALL 與變更前相同。變更前解析得到的名稱（進行中的變更、正式規格）SHALL 得到與變更前相同的對象。

已封存變更的 `--json` 輸出 SHALL 用進行中變更的同一組鍵與同樣的規則（`name` 是變更原本的名稱，不帶日期；文件內容、`deltaSpecs`、`fromDiscussions`、`restaleFrom`、`completedTasks`、`totalTasks`，以及有記錄才出現的 `branch`、`landed`、`claimed`、`fields`、`createdBy`、`createdById`、`whyExcerpt`、`startedAt`、`readyAt`），並 SHALL 另含 `archivedAs`（字串，封存名稱）、`archivedAt`（字串，metadata 記下的封存時間原樣；metadata 沒有這筆記錄時是封存名稱開頭的日期，名稱不帶日期時是空字串，與 `speclink list --archived --json` 的 `date` 相同）與有記錄才出現的 `archivedBy`（字串）。已封存的變更 SHALL NOT 輸出 `stage`。進行中的變更 SHALL NOT 輸出這三個封存鍵。

已封存變更的 `review` 與 `verify` 物件 SHALL 照封存時的記錄輸出，SHALL NOT 重新判定章是否有效：封存的文件含該關卡的工單時 SHALL 是 `state` 為 `notPassed` 的物件（帶 `--detail` 而且工單解析得成時另有 `rounds`）；否則 metadata 有章時 SHALL 是 `state` 為 `stamped` 的物件，帶章的全部欄位，帶 `--detail` 時含 `scope`；兩者皆無時 SHALL 不輸出該關卡。人眼輸出 SHALL 用進行中變更的同一種排版，內容取自已封存的文件；`--no-color` 的行為與進行中的變更相同。輸出 SHALL 不隨 `locale` 改變。這個動詞 SHALL NOT 寫入任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的結果：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到遠端的 CLI 連到沒有已封存變更讀取端點的舊版 Server 時，SHALL 以與變更前相同的訊息回報找不到。離線或認證失效時 SHALL 與現在的 `show` 相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 以封存名稱讀已封存的變更

- **WHEN** 變更 add-demo 已封存為 2026-11-30-add-demo，封存前寫入自由欄位 `archive-reason`，執行 `speclink show 2026-11-30-add-demo --json`
- **THEN** exit code 是 0；輸出的 `name` 是 `add-demo`、`archivedAs` 是 `2026-11-30-add-demo`，有 `archivedAt`、`completedTasks`、`totalTasks` 與含 `archive-reason` 的 `fields`，沒有 `stage`

#### Scenario: 沒有封存時間記錄的舊封存

- **WHEN** 已封存的 2026-11-01-old-demo 的 metadata 沒有封存時間的記錄，執行 `speclink show 2026-11-01-old-demo --json`
- **THEN** 輸出的 `archivedAt` 是 `2026-11-01`

#### Scenario: 以原本的名稱讀最新的一筆

- **WHEN** 已封存 2026-11-01-add-demo 與 2026-11-30-add-demo，沒有進行中的 add-demo，也沒有名為 add-demo 的正式規格，執行 `speclink show add-demo --json`
- **THEN** 輸出的 `archivedAs` 是 `2026-11-30-add-demo`

##### Example: 名稱解析的順序

| 進行中的變更 | 正式規格 | 已封存的變更 | 指令 | 讀到的對象 |
| --- | --- | --- | --- | --- |
| demo | 無 | 2026-11-01-demo | `show demo` | 進行中的 demo |
| 無 | demo | 2026-11-01-demo | `show demo` | 正式規格 demo |
| 無 | demo | 2026-11-01-demo | `show demo --item-type change` | 已封存的 2026-11-01-demo |
| 無 | 無 | 2026-11-01-demo | `show demo` | 已封存的 2026-11-01-demo |
| 無 | demo | 2026-11-01-demo | `show demo --item-type spec` | 正式規格 demo |
| 無 | 無 | 無 | `show demo` | 找不到，訊息與變更前相同 |

#### Scenario: 已封存變更的關卡照封存時的結局

- **WHEN** 已封存的 add-demo 審查有章、沒有帶著工單，驗證帶著未結的工單封存，執行 `speclink show add-demo --json --detail`
- **THEN** `review` 的 `state` 是 `stamped`，含章的欄位與 `scope`；`verify` 的 `state` 是 `notPassed`，沒有 `stampedAt` 與 `scope`

#### Scenario: 進行中的變更優先且沒有封存鍵

- **WHEN** 已封存 2026-11-01-demo，另有進行中的變更 demo，執行 `speclink show demo --json`
- **THEN** 輸出是進行中那一份，沒有 `archivedAs`、`archivedAt` 與 `archivedBy`，有 `stage`

#### Scenario: 找不到時訊息不變

- **WHEN** 沒有任何名為 ghost 的進行中變更、正式規格或已封存變更，執行 `speclink show ghost --json`
- **THEN** exit code 非零，stderr 是 `Item 'ghost' not found as a change or spec.`，stdout 沒有輸出

#### Scenario: 舊版 Server 沒有讀取端點

- **WHEN** 連到沒有已封存變更讀取端點的舊版 Server，執行 `speclink show 2026-11-30-add-demo --json`
- **THEN** exit code 非零，訊息與變更前相同
