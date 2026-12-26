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
- 讀取之後章或工單被別人改過時，Server SHALL 拒絕寫入，指令 SHALL 以 exit code 1 結束，stderr 請使用者重跑這個指令，零寫入（見「review carry 遇到同時的寫入」）。
- 送出寫入之後沒有收到 Server 的回答，或 Server 回報 5xx 時，SHALL 以 exit code 1 結束，stdout 為空；stderr SHALL 說明章可能已經沿用，並指出怎麼確認：Server 恢復後以 `--stamped HEAD` 執行同一個指令，結果是 `unchanged` 或 `carried` 就是已經沿用，被拒絕就以原本的 `--stamped` 重跑。
- Server 的握手沒有宣告支援沿用章時，SHALL 以 exit code 1 結束，stderr 說明這台 Server 不支援、合併後要重跑有章的關卡；SHALL NOT 讀取 git，也 SHALL NOT 送出讀取章或寫入章的請求。
- 讀取章之前就無法連線、登入失效，或沒有寫入權限時，SHALL 以非零結束，stderr 說明原因，stdout 為空，零寫入。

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

#### Scenario: 寫入沒有收到回答

- **WHEN** 在連到遠端的 checkout，指令送出寫入後連線中斷
- **THEN** exit code 是 1；stdout 為空；stderr 說明章可能已經沿用，並寫出以 `--stamped HEAD` 確認的做法。寫入其實已經完成時，照做的結果是 `unchanged`；沒有完成而章內有檔的內容改過時，指令拒絕，零寫入；沒有完成而章內的檔都沒變、只有章沒涵蓋的檔經過複查時，照做就完成沿用，結果是 `carried`

### Requirement: review carry 遇到同時的寫入

<!-- BEFORE: 原本只有本機專案的規則；加上連到遠端時由 Server 比對章與工單，其他欄位的同時寫入不擋下沿用。 -->

`speclink review carry` 更新章之前 SHALL 再讀一次變更的 metadata，以及有章那一站的工單。和前置檢查時讀到的不同時，SHALL 以非零結束、stdout 為空、stderr 說明變更在核對期間被寫入並要求重跑，且零寫入：這段期間別人寫入的章、欄位與工單輪次 SHALL 保留。

結果是 `unchanged` 或 `needsRecheck` 時本來就不寫入，SHALL NOT 因為同時的寫入而拒絕。

連到遠端的 checkout 不重讀 metadata，由 Server 在寫入時比對指令讀到的章與未結工單：

- 章或未結工單和讀到的不同時，SHALL 依上面的規則拒絕。
- 只有其他欄位在途中被改過時，SHALL 照常沿用，那次寫入 SHALL 保留：Server 在目前的內容上更新章，不會蓋掉它。
- 別的寫入和這一次落在 Server 的同一瞬間時，不論改了什麼，SHALL 依上面的規則拒絕。

#### Scenario: 核對期間落下另一站的章

- **WHEN** 變更 demo 只有審查章，review carry 讀完變更之後、寫入之前，另一個程序蓋了驗證章
- **THEN** 非零結束，stdout 為空，stderr 說明 demo 在核對期間被寫入並要求重跑；metadata 留有驗證章，審查章不變

#### Scenario: 核對期間多了一輪工單

- **WHEN** 審查站有章與未結的工單，review carry 讀完工單之後、寫入之前，另一個程序替工單加了一輪
- **THEN** 非零結束，零寫入；工單還在，而且有新加的那一輪

#### Scenario: 遠端的途中寫入沒有碰到章

- **WHEN** 在連到遠端的 checkout，review carry 讀完章之後、寫入之前，別人在 demo 設了自由欄位 `ticket`
- **THEN** exit code 是 0，章已沿用；demo 留有 `ticket`
