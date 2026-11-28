## ADDED Requirements

### Requirement: 正式規格清單的詳細輸出

`speclink list --specs --json` SHALL 接受旗標 `--detail`（`--changes` 可以同時給）。不讀 stdin；成功時 exit code SHALL 是 0，輸出走 stdout。帶上 `--detail` 時，`specs` 的每一項 SHALL 在 `id` 與 `path` 之外增列下列鍵（鍵名一律 camelCase，一項裡的鍵照字母順序輸出）：

- `requirementCount`：整數，這份正式規格裡去掉前後空白後以 `### Requirement:` 開頭的行數。SHALL 一定出現；規格文件讀不到時 SHALL 是 0。
- `purposeExcerpt`：字串，`## Purpose` 段落裡第一個非空行的原文（去掉前後空白），SHALL NOT 截斷。段落從 `## Purpose` 標題的下一行起，到下一個 `## ` 開頭的行為止。沒有這個段落、段落裡沒有非空行、或規格文件讀不到時 SHALL 不輸出這個鍵。封存流程留下的佔位文字 SHALL 原樣輸出，SHALL NOT 另外加標記的鍵。
- `lastChange`：字串，最後一個改到這份規格的變更的名稱。
- `lastChangeDate`：字串 `YYYY-MM-DD`，那一次更新的日期。

`lastChange` 與 `lastChangeDate` SHALL 取自規格全文的 `@trace` 註解（封存在每一條新增或修改的需求後寫下的 `<!-- @trace` 區塊，內有 `source:` 與 `updated:` 兩行）。只看同時有 `source` 與 `updated`、且 `updated` 的值以 `YYYY-MM-DD` 開頭的區塊；在這些區塊裡取 `updated` 最新的一個：先比 `updated` 的前 10 個字元（日曆日），同一天再比整個字串，仍然相同時取文件裡最先出現的。`lastChange` SHALL 是那一個區塊的 `source`，`lastChangeDate` SHALL 是它的 `updated` 的前 10 個字元。兩個鍵 SHALL 同時出現或同時不出現；沒有符合的區塊時 SHALL 都不輸出。這兩個鍵 SHALL NOT 取自儲存回報的修改時間，也 SHALL NOT 取自已封存變更的清單：規格文件被匯入、複製或 clone 之後，值 SHALL 不變。

`specs` 的 `id`、`path` 與項目的順序 SHALL 與不帶 `--detail` 時相同。不帶 `--detail` 的 `speclink list --specs --json` 與人眼輸出的 `speclink list --specs`（含 `--no-color`）SHALL 維持既有的位元級輸出。`--detail` 不能脫離 `--json` 使用，所以沒有人眼輸出。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這個指令只讀取，SHALL NOT 建立或修改任何檔案。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以正式規格清單的回應組出這些鍵，SHALL NOT 對每一份規格另外發一次請求；它不帶 `--detail` 時 SHALL NOT 輸出這四個鍵。連到不提供這些欄位的舊版 Server 時，四個鍵（含 `requirementCount`）SHALL 都不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--detail` 的 `speclink list --specs --json` 相同地失敗。這是讀取，沒有版本衝突的情況。

經儲存接口執行時（宿主套件），全部規格文件的內容 SHALL 以一次批次讀取取得，SHALL NOT 每一份規格各讀一次。

#### Scenario: 每一項帶出目的、需求數與最後一個改到它的變更

- **WHEN** 正式規格 auth 的 Purpose 段是「登入與工作階段的行為契約。」，有兩條需求：第一條的 `@trace` 是 `source: add-login`、`updated: 2026-08-22`，第二條的是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`；執行 `speclink list --specs --json --detail`
- **THEN** exit code 是 0，stdout 是 `{ "specs": [ … ] }`，auth 這一項是 `{"id":"auth","lastChange":"add-sso","lastChangeDate":"2026-11-20","path":…,"purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":2}`，其中 `path` 與不帶 `--detail` 時相同

#### Scenario: 沒有來源的鍵不出現

- **WHEN** 專案有下表的三份正式規格，執行 `speclink list --specs --json --detail`
- **THEN** 每一項多出的鍵如下表，沒有列出的鍵不出現，任何一個鍵都不是 null 或空字串

##### Example: 各種規格內文對應的鍵

| 規格內文 | 多出的鍵 |
| --- | --- |
| 有 Purpose 段「搜尋的行為。」、3 條需求、沒有任何 `@trace` | `purposeExcerpt`（`搜尋的行為。`）、`requirementCount`（3） |
| 沒有 `## Purpose` 段、1 條需求、`@trace` 是 `source: add-x`、`updated: 2026-10-01` | `requirementCount`（1）、`lastChange`（`add-x`）、`lastChangeDate`（`2026-10-01`） |
| `## Purpose` 段只有空行、沒有需求 | `requirementCount`（0） |
| Purpose 段第一個非空行是封存流程的佔位文字 | `purposeExcerpt`（佔位文字原樣）、`requirementCount` |

#### Scenario: 更新時間混用兩種寫法時依日曆日取最新

- **WHEN** 一份正式規格的 `@trace` 區塊依文件順序如下表，執行 `speclink list --specs --json --detail`
- **THEN** 這一項的 `lastChange` 與 `lastChangeDate` 如下表

##### Example: 取最新一段的規則

| 區塊（依文件順序） | `lastChange` | `lastChangeDate` |
| --- | --- | --- |
| `add-a` `2026-11-20T23:30:00+08:00`、`add-b` `2026-11-21` | `add-b` | `2026-11-21` |
| `add-a` `2026-11-21`、`add-b` `2026-11-21T09:00:00+08:00` | `add-b` | `2026-11-21` |
| `add-a` `2026-11-21`、`add-b` `2026-11-21` | `add-a` | `2026-11-21` |
| `add-a` `2026-11-21`、一段只有 `source: add-b` 沒有 `updated` | `add-a` | `2026-11-21` |
| `add-a` 的 `updated` 是 `unknown` | 不出現 | 不出現 |

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一個專案執行 `speclink list --specs --json` 與 `speclink list --specs`
- **THEN** 兩個輸出與這條需求之前逐位元相同；`--json` 的每一項只有 `id` 與 `path`

#### Scenario: 與 --changes 並用時兩個區段都有詳細輸出

- **WHEN** 執行 `speclink list --specs --changes --json --detail`
- **THEN** 輸出含 `changes` 與 `specs`；`changes` 與 `speclink list --json --detail` 的相同，`specs` 與 `speclink list --specs --json --detail` 的相同

#### Scenario: 沒有正式規格時是空陣列

- **WHEN** 專案沒有任何正式規格，執行 `speclink list --specs --json --detail`
- **THEN** exit code 是 0，stdout 是 `{ "specs": [] }`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的正式規格，分別執行 `speclink list --specs --json --detail`、連到該 Server 執行同一個指令、以及經宿主套件執行同一個 argv
- **THEN** 三個結果裡每一項的 `id`、`requirementCount`、`purposeExcerpt`、`lastChange`、`lastChangeDate` 都相同

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台正式規格清單回應只有 `id` 與 `path` 的 Server，執行 `speclink list --specs --json --detail`
- **THEN** 指令成功，每一項只有 `id` 與 `path`

#### Scenario: 離線時與不帶 --detail 相同地失敗

- **WHEN** CLI 連不到 Server，執行 `speclink list --specs --json --detail`
- **THEN** exit code、stderr 的訊息與 stdout 都和同樣情況下的 `speclink list --specs --json` 相同

#### Scenario: 匯入之後值不變

- **WHEN** 一個範圍的正式規格是從匯入包寫入的，儲存回報的修改時間全部是匯入的那一刻；經宿主套件執行 `speclink list --specs --json --detail`
- **THEN** 每一項的 `lastChangeDate` 是該規格 `@trace` 記下的日期，與匯入前的來源專案執行同一個指令的結果相同

#### Scenario: 經儲存接口時一次批次讀取全部規格

- **WHEN** 一個宿主套件的範圍有三份正式規格，經它執行 `speclink list --specs --json --detail`
- **THEN** 儲存收到的規格文件讀取只有一次，那一次讀取含三份規格文件的鍵

## MODIFIED Requirements

### Requirement: 清單的詳細輸出

<!-- BEFORE: `--detail` 與 `--specs` 並用以用法錯誤拒絕；`specs` 區段不受 `--detail` 影響 -->

<!-- REMOVED-SCENARIO: --detail 與 --specs 並用被拒絕 -->

`speclink list --json` SHALL 接受旗標 `--detail`。帶上它時，`changes` 的每一項 SHALL 在既有欄位之外增列下列選填的鍵，每個鍵 SHALL 只在該變更有對應的記錄時出現：

- `review`、`verify`：物件。形狀 SHALL 與 `speclink show <change> --json --detail` 的同名鍵相同，但 SHALL NOT 含 `scope`（`state` 是 `inProgress` 或 `stamped`，蓋章後另有蓋章的時間、輪數、任務數等既有欄位）。`state` 是 `inProgress` 時 SHALL 另有 `rounds`（整數）：工單目前的輪數；工單無法解析時 SHALL 不輸出 `rounds`，清單 SHALL NOT 因此失敗。該關卡沒有工單也沒有章時 SHALL 不輸出這個鍵。
- `claimed`：物件，`by`（字串）、有記錄才出現的 `byId`（字串）與 `at`（字串）。形狀 SHALL 與 `show --json` 的 `claimed` 相同。沒有被認領時 SHALL 不輸出。
- `branch`：字串，開工時記下的分支。沒有記錄時 SHALL 不輸出。
- `landed`：物件，只有 `commit`（字串）。沒有落地記錄時 SHALL 不輸出。
- `createdBy`：字串，metadata 記下的建立者。沒有記錄時 SHALL 不輸出。
- `fromDiscussions`：字串陣列，這個變更的來源討論的 slug，順序 SHALL 與 `show --json` 的 `fromDiscussions` 相同。沒有來源討論時 SHALL 不輸出。

鍵名一律 camelCase。`changes` 的既有欄位與項目的順序 SHALL 不受 `--detail` 影響；`specs` 區段在 `--detail` 下多出的鍵由「正式規格清單的詳細輸出」規定，`--detail` SHALL NOT 改變 `specs` 的 `id`、`path` 與項目的順序；metadata 損壞的變更 SHALL 照既有行為列出（帶 `metaError`），且 SHALL NOT 帶上述任何一個鍵。

不帶 `--detail` 的 `speclink list --json` SHALL 維持既有的位元級輸出。`--detail` 與 `--specs` 並用 SHALL 被接受（刻意變更：先前以用法錯誤拒絕）。不帶 `--json` 的 `--detail` SHALL 以用法錯誤拒絕：CLI 以非零 exit code 結束、訊息走 stderr、stdout 沒有輸出；經宿主套件執行時以 `invalid_argv` 拒絕。`--detail` SHALL NOT 改變人眼輸出，因為它不能脫離 `--json` 使用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

三種執行方式對相同的資料 SHALL 輸出相同的鍵與值：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的變更清單回應組出這些鍵，SHALL NOT 對每個變更另外發一次請求。連到不提供這些欄位的舊版 Server 時，對應的鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與不帶 `--detail` 的 `list` 相同地失敗。本機專案沒有認領，所以 `claimed` 在本機 SHALL 不出現（除非 metadata 本來就帶著認領欄位）。

蓋章之後檔案是否又被改過，SHALL NOT 由清單判斷：`review` 與 `verify` 只反映記錄下來的狀態，與 `show --json` 相同。

`--detail` 與 `--archived` 並用 SHALL 以用法錯誤拒絕（見「已封存變更的清單」）。

#### Scenario: 有記錄的變更帶出四類狀態

- **WHEN** 變更 demo 的審查已蓋章、驗證有未結的工單、由 Alice（識別 u_1）認領、開工時記下分支 `speclink/demo`、落地的 commit 是 `0123456789abcdef0123456789abcdef01234567`，執行 `speclink list --json --detail`
- **THEN** demo 這一項含 `review`（`state` 是 `stamped`）、`verify`（`state` 是 `inProgress`）、`claimed`（`by` 是 `Alice`、`byId` 是 `u_1`、有 `at`）、`branch`（`speclink/demo`）、`landed`（`{ "commit": "0123456789abcdef0123456789abcdef01234567" }`），既有的欄位與不帶 `--detail` 時相同

##### Example: 各種記錄對應的鍵

| 變更的記錄 | 多出的鍵 |
| --- | --- |
| 什麼記錄都沒有 | 沒有任何新鍵；這一項與不帶 `--detail` 時相同 |
| 只有審查章 | `review` |
| 審查工單未結（兩輪）、沒有章 | `review`（`state` 是 `inProgress`、`rounds` 是 2） |
| metadata 記下建立者 `Ann <ann@example.com>` | `createdBy` |
| 由討論 `two` 轉出 | `fromDiscussions`（`["two"]`） |
| 被認領、沒有識別 | `claimed`（只有 `by` 與 `at`） |
| 記下分支、還沒落地 | `branch` |
| 已落地 | `branch`（有記錄時）、`landed` |

#### Scenario: 不帶 --detail 時輸出不變

- **WHEN** 對同一個專案執行 `speclink list --json`，專案裡有已蓋章、被認領、已落地的變更
- **THEN** 輸出與引入 `--detail` 之前逐位元相同，任何一項都沒有 `review`、`verify`、`claimed`、`branch`、`landed`、`createdBy`、`fromDiscussions`

#### Scenario: --detail 不帶 --json 被拒絕

- **WHEN** 執行 `speclink list --detail`
- **THEN** 指令以非零 exit code 結束，stderr 指出 `--detail` 要和 `--json` 一起用，stdout 沒有清單

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的變更與相同的記錄（不含認領），分別執行 `speclink list --json --detail`、連到該 Server 執行同一個指令、以及經宿主套件執行同一個 argv
- **THEN** 三個結果的 `changes` 深度相等（本機專案才有的 `worktree` 鍵除外）

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台變更清單回應沒有關卡、分支與落地欄位的 Server，執行 `speclink list --json --detail`
- **THEN** 指令成功，每一項都沒有新鍵

#### Scenario: metadata 損壞的變更不帶新鍵

- **WHEN** 專案含一筆 metadata 損壞的變更，執行 `speclink list --json --detail`
- **THEN** 該項照既有行為帶 `metaError`，沒有 `review`、`verify`、`claimed`、`branch`、`landed`、`createdBy`、`fromDiscussions`；指令成功

#### Scenario: 帶出建立的人與來源討論

- **WHEN** 變更 add-two 的 metadata 記下建立者 `Ann <ann@example.com>`，它由討論 two 轉出；變更 solo 沒有建立者記錄也沒有來源討論；執行 `speclink list --json --detail`
- **THEN** add-two 這一項含 `"createdBy": "Ann <ann@example.com>"` 與 `"fromDiscussions": ["two"]`；solo 這一項沒有這兩個鍵

#### Scenario: 進行中的關卡帶輪數

- **WHEN** 變更 demo 的審查工單有兩輪、沒有章，執行 `speclink list --json --detail`
- **THEN** demo 這一項的 `review` 是 `{ "state": "inProgress", "rounds": 2 }`

#### Scenario: 舊版 Server 沒有回報進行中的輪數

- **WHEN** CLI 連到一台關卡物件在 `inProgress` 時沒有 `rounds` 的 Server，demo 的審查工單未結，執行 `speclink list --json --detail`
- **THEN** 指令成功，demo 這一項的 `review` 是 `{ "state": "inProgress" }`
