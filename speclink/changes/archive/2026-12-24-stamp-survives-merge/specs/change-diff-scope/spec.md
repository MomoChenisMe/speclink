## ADDED Requirements

### Requirement: 合併時核對章涵蓋的檔案

`speclink review carry <change> --base <rev> --stamped <rev>` SHALL 逐檔判定章涵蓋的內容在合併後是否仍站得住。`--base` 是合併前主分支的 commit，`--stamped` 是蓋章內容所在的分支 commit。

每個檔的判定依下表由上而下，先符合者為準：

| status | 條件 |
| --- | --- |
| `unchanged` | 工作目錄的內容指紋與章記下的相同 |
| `rechecked` | 指紋不同，且該站未結工單的 Scope 聯集含這個檔 |
| `sameEdit` | 指紋不同，主分支自分岔點以來改過這個檔，且這個變更在該檔加入與刪除的行，在蓋章時與合併後完全相同 |
| `changed` | 以上皆非 |

`sameEdit` 的比較：

- 蓋章時的差異 SHALL 取自 `--stamped` 與 `--base` 的分岔點到 `--stamped`；合併後的差異 SHALL 取自 `--base` 到 HEAD。
- 主分支自分岔點以來沒有改過該檔時 SHALL NOT 判為 `sameEdit`：內容的差異只可能來自這個變更自己，加減的行相同也代表它們換了位置。
- 只比較加入與刪除的行與它們的順序；行號、上下文與行尾的 CR SHALL NOT 影響結果。
- 使用者的 git 設定（差異演算法、外部差異工具、顏色）SHALL NOT 影響結果。
- 二進位檔的指紋不同時 SHALL NOT 判為 `sameEdit`。
- 檔已不在工作目錄時 SHALL NOT 判為 `sameEdit`：沒有內容可以記下新的指紋。

核對 SHALL 也找出章沒涵蓋、合併後才多出來的檔：這個變更從 `--base` 到 HEAD 改過、從分岔點到 `--stamped` 沒改過，而該站的章與未結工單都沒有的檔。這些檔 SHALL 列入該站並判為 `changed`。規格資料夾裡的檔，以及 `speclink task done` 從不記錄的檔，SHALL NOT 列入。

核對 SHALL NOT 寫入任何檔案，也 SHALL NOT 改動 git 的狀態。

#### Scenario: 主分支改了同一個檔的其他行

- **WHEN** 變更在 `app.txt` 改第 5 行並蓋章，主分支改了同檔第 35 行，分支零衝突地 rebase 到主分支後執行 review carry
- **THEN** `app.txt` 判為 `sameEdit`

#### Scenario: 主分支只改了別的檔

- **WHEN** 主分支改的檔都不在章的範圍內，分支 rebase 後執行 review carry
- **THEN** 每個檔都判為 `unchanged`

#### Scenario: 解衝突時改動了本變更的內容

- **WHEN** 解衝突後，這個變更在 `app.txt` 加入的一行被改寫，而兩站都沒有未結工單
- **THEN** `app.txt` 判為 `changed`

#### Scenario: 主分支已經有相同的修改

- **WHEN** 主分支先一步加入了和這個變更相同的一行，rebase 後這一行不再是本變更的差異
- **THEN** 該檔判為 `changed`

#### Scenario: 行尾不同不影響判定

- **WHEN** 蓋章時與合併後的差異只有行尾是 LF 或 CRLF 的不同
- **THEN** 該檔判為 `sameEdit`

#### Scenario: 自己加的行換了位置

- **WHEN** 主分支沒有改過 `app.txt`，這個變更蓋章後把自己加的 `write();` 從 `unlock();` 之前移到之後並提交，再執行 review carry
- **THEN** `app.txt` 判為 `changed`

#### Scenario: 主分支把檔搬走

- **WHEN** 變更改過 `src/c.rs`，主分支把它改名為 `src/moved.rs`，rebase 零衝突地把修改套進 `src/moved.rs`
- **THEN** `src/c.rs` 與 `src/moved.rs` 都判為 `changed`；兩個檔都在該站未結工單的 Scope 裡之後，都判為 `rechecked`

#### Scenario: 合併時多改了章沒涵蓋的檔

- **WHEN** 章不含 `src/y.rs`，變更蓋章時也沒改過它，合併時為了配合主分支的修改而改了它並提交
- **THEN** 每個有章的站都列出 `src/y.rs`，判為 `changed`

#### Scenario: 從不記錄的檔不列入

- **WHEN** 合併後多出來的檔只有 `.claude/skills/demo/SKILL.md` 與規格資料夾裡的檔
- **THEN** 核對的結果不含它們

##### Example: 四種判定

| 主分支對該檔的修改 | 合併後本變更的加減行 | 未結工單含該檔 | status |
| --- | --- | --- | --- |
| 無 | 相同 | 否 | `unchanged` |
| 改了別行 | 相同 | 否 | `sameEdit` |
| 改了同一處，解衝突後保留兩邊 | 相同 | 是 | `rechecked` |
| 改了同一處，解衝突後改寫 | 不同 | 是 | `rechecked` |
| 改了同一處，解衝突後改寫 | 不同 | 否 | `changed` |
| 無 | 相同，但換了位置 | 否 | `changed` |

### Requirement: review carry 的指令契約

`speclink review carry <change> --base <rev> --stamped <rev> [--json]` SHALL 由審查與驗證兩站共用，不讀 stdin，只在有 git checkout 的本機專案執行。

下列前置檢查任一不成立時，SHALL 以非零結束、stderr 說明原因、stdout 為空，且零寫入：

- 變更存在，而且至少一站有章；
- 兩個 rev 都解析得到 commit，且 `--base` 是目前 HEAD 的祖先；
- `--stamped` 上每個章內檔案的內容指紋等於章記下的指紋；
- 章與未結工單涵蓋的檔都已提交，工作目錄與 HEAD 相同；
- 寫碼任務全部完成，任務總數等於章記下的總數；
- 有章那一站的未結工單，末輪沒有必修 finding（標為 `(accepted)` 的也算有）。

前置檢查通過後的結果：

| 結果 | exit code | stdout | stderr | 寫入 |
| --- | --- | --- | --- | --- |
| 每個檔都是 `unchanged` 且沒有未結工單 | 0 | 一行說明章仍然有效 | 空 | 無 |
| 沒有任何檔是 `changed` | 0 | 一行說明沿用了幾個檔 | 空 | 更新章、消耗工單 |
| 任一站有 `changed` 的檔 | 1 | 空 | 逐站列出要複查的檔與下一步 | 無 |

帶 `--json` 時，三種結果的 stdout SHALL 都是一個物件：

- `change`（字串）：變更名稱；
- `state`（字串）：依序為 `unchanged`、`carried`、`needsRecheck`；
- `stations`（陣列）：只含有章的站，每項有 `station`（`review` 或 `verify`）與 `files`；
- `files`（陣列）：該站的章與未結工單涵蓋的每個檔，加上合併後才多出來的檔，依路徑排序，每項有 `path`（以 `/` 分隔）與 `status`。

人眼輸出 SHALL 支援 `--no-color`；輸出文字 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

在連到遠端的 checkout 執行時，SHALL 以非零結束並說明：遠端專案封存時不比對檔案內容，不需要沿用；SHALL NOT 發出任何請求。

#### Scenario: 沿用成功

- **WHEN** 兩站都有章，`app.txt` 判為 `sameEdit`，其餘檔為 `unchanged`，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 0；stdout 的 `state` 是 `carried`，`stations` 有 review 與 verify 兩項，其中 `app.txt` 的 `status` 是 `sameEdit`；之後 `speclink archive demo` 不再因章失效被拒

#### Scenario: 需要複查時零寫入

- **WHEN** `app.txt` 判為 `changed`，不帶 `--json` 執行
- **THEN** exit code 是 1；stdout 為空；stderr 逐站列出 `app.txt`；`.meta.yaml` 位元級不變

#### Scenario: 列出章沒涵蓋的檔

- **WHEN** 兩站都有章，其餘檔都是 `unchanged`，合併時多改了章沒涵蓋的 `src/y.rs` 並提交，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 1；stdout 的 `state` 是 `needsRecheck`，兩站的 `files` 都有 `src/y.rs`，`status` 是 `changed`；`.meta.yaml` 位元級不變

#### Scenario: 沒有章時拒絕

- **WHEN** 變更的兩站都沒有章
- **THEN** 非零結束，stderr 說明沒有章可沿用，零寫入

#### Scenario: stamped 的內容與章不符

- **WHEN** `--stamped` 指向一個內容與章指紋不同的 commit
- **THEN** 非零結束，stderr 點名第一個不符的檔，零寫入

#### Scenario: 有未提交的修改時拒絕

- **WHEN** 章內的 `app.txt` 在工作目錄有未提交的修改
- **THEN** 非零結束，stderr 說明先提交該檔，零寫入

#### Scenario: 找不到變更或 rev

- **WHEN** 變更名稱不存在，或 `--base no-such-ref`
- **THEN** 非零結束，stderr 指出是哪一個，零寫入

#### Scenario: 遠端 checkout 拒絕

- **WHEN** 在連到遠端的 checkout 執行 `speclink review carry demo --base M --stamped S`
- **THEN** 非零結束，stderr 說明遠端專案不需要沿用；Server 沒有收到請求
