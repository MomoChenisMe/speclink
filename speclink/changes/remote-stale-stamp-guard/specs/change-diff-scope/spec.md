## MODIFIED Requirements

### Requirement: review carry 的指令契約

<!-- BEFORE: 原本只限本機專案，遠端一律拒絕，理由是遠端封存不比對內容；現在遠端也能執行，章與工單在 Server。 -->
<!-- REMOVED-SCENARIO: 遠端 checkout 拒絕 -->

`speclink review carry <change> --base <rev> --stamped <rev> [--json]` SHALL 由審查與驗證兩站共用，不讀 stdin，在本機專案與連到遠端的 checkout 都可以執行；兩者都需要 git checkout。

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

在連到遠端的 checkout 執行時：

- 章與工單 SHALL 取自 Server，檔案內容與 commit SHALL 取自這個 checkout，判定、三種結果的輸出與 exit code SHALL 和本機相同；寫入落在 Server。
- 結果是 `unchanged` 或 `needsRecheck` 時 SHALL NOT 送出寫入請求。
- 讀取之後章或工單被別人改過時，Server SHALL 拒絕寫入，指令 SHALL 以 exit code 1 結束，stderr 請使用者重跑這個指令，零寫入。
- Server 的握手沒有宣告支援沿用章時，SHALL 以 exit code 1 結束，stderr 說明這台 Server 不支援、合併後要重跑有章的關卡；SHALL NOT 讀取 git，也 SHALL NOT 送出讀取章或寫入章的請求。
- 無法連線、登入失效或沒有寫入權限時，SHALL 以非零結束，stderr 說明原因，stdout 為空，零寫入。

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

#### Scenario: 遠端的沿用

- **WHEN** 在連到遠端的 checkout，兩站都有章，`app.txt` 判為 `sameEdit`，其餘檔為 `unchanged`，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 0；stdout 和本機專案在相同歷史下逐位元相同，`state` 是 `carried`；Server 上兩站的章記下 `app.txt` 目前的指紋與沿用時間；之後 `speclink archive demo` 不再因章失效被拒

#### Scenario: 遠端需要複查時不寫入

- **WHEN** 在連到遠端的 checkout，`app.txt` 判為 `changed`，不帶 `--json` 執行
- **THEN** exit code 是 1；stdout 為空；stderr 逐站列出 `app.txt`；Server 沒有收到寫入請求

#### Scenario: 遠端的章在途中被重蓋

- **WHEN** 指令讀了章之後，另一個人重新蓋了 review 章，指令接著送出寫入
- **THEN** exit code 是 1；stderr 請使用者重跑；Server 上的章是那個人蓋的內容

#### Scenario: Server 不支援沿用

- **WHEN** Server 的握手沒有宣告支援沿用章，執行 `speclink review carry demo --base M --stamped S`
- **THEN** exit code 是 1；stderr 說明這台 Server 不支援、合併後要重跑有章的關卡；Server 沒有收到讀取章或寫入章的請求
