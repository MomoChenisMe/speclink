## ADDED Requirements

### Requirement: 連到遠端的 checkout 封存前比對蓋章後的內容

在連到遠端的 checkout 執行 `speclink archive <change>` 時，變更有任何一站的章，SHALL 先以這個 checkout 的檔案執行封存的三道守門（未結工單、任務完成度、章失效），再送出封存請求。守門的規則、順序、放行的旗標與拒絕訊息 SHALL 和本機專案的封存相同。

- 任何一道守門拒絕時，exit code SHALL 是 1，stdout SHALL 是空的，stderr SHALL 是和本機相同的訊息，SHALL NOT 送出封存請求。
- 章記下的檔不在這個 checkout 時，SHALL 視為內容不同。章記下的路徑是絕對路徑或會離開 checkout 時，SHALL NOT 讀取它，並 SHALL 視為內容不同。
- 內容不同，而章記下的 commit 不在目前 HEAD 的歷史裡時，stderr SHALL 多一行：指出那個 commit、說明這個 checkout 沒有它、請使用者先把 checkout 更新到最新。章沒有記下 commit 或 git 不可用時，SHALL NOT 有這一行。
- 兩站都沒有章時，SHALL NOT 讀取任何程式碼檔案，封存照常送出。
- Server 沒有回報關卡狀態時，SHALL 照常送出封存，並在 stderr 以一行說明沒有比對內容。
- 有未結工單的站 SHALL 當成沒有可比對的章。兩站都沒有可比對的章時，封存照常送出，由 Server 的未結工單守門拒絕，訊息和本機相同。
- Server 不認得變更的流程（schema）時，它說不出章涵蓋哪些檔。這時變更有任何一站的章，SHALL 以 exit code 1 結束，stdout SHALL 是空的，SHALL NOT 送出封存請求；stderr SHALL 含 Server 的原因、說明沒有封存，並指出先用 `speclink change schema` 換成 Server 認得的流程。沒有章時封存照常送出。
- 變更不存在時，SHALL 由封存請求的回應回報，結果和加入這條規定之前相同。
- 讀取變更或任務清單失敗（無法連線、登入失效、沒有權限）時，SHALL 以 exit code 1 結束，SHALL NOT 略過比對而封存。
- 通過守門之後，封存的輸出與 exit code SHALL 和加入這條規定之前逐位元相同；`--no-color` 的行為不變，文字 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

#### Scenario: 蓋章後改過程式碼

- **WHEN** 變更 demo 的 review 章記下 `src/a.rs`，蓋章後這個檔在 checkout 裡被改過，任務全部完成，在連到遠端的 checkout 執行 `speclink archive demo`
- **THEN** exit code 是 1；stdout 是空的；stderr 點名 review 站與 `src/a.rs`，和本機專案在相同狀態下的訊息相同；Server 沒有收到封存請求

#### Scenario: checkout 還沒有拿到蓋章的 commit

- **WHEN** 同事在 commit `0123abc` 蓋了章並推上去，這個 checkout 還沒有拉下來，執行 `speclink archive demo`
- **THEN** exit code 是 1；stderr 除了內容不同的訊息，另有一行含 `0123abc` 並請使用者先更新 checkout

#### Scenario: 內容相同時照常封存

- **WHEN** 章記下的每個檔在 checkout 裡都和蓋章時相同，任務全部完成，執行 `speclink archive demo`
- **THEN** exit code 是 0；demo 在 Server 的封存區；stdout 和加入這條規定之前相同

#### Scenario: 帶旗標封存未結工單

- **WHEN** review 站蓋章後重開了工單、章內的檔也改過，verify 站的章仍符合，執行 `speclink archive demo --carry-review`
- **THEN** exit code 是 0；review 工單隨變更進封存區

#### Scenario: 帶 --mark-tasks-complete 而章已失效

- **WHEN** demo 有一個未勾的 `[M]` 任務，章內的檔改過，執行 `speclink archive demo --mark-tasks-complete`
- **THEN** exit code 是 1；拒絕來自章失效；Server 上的任務清單逐位元不變

#### Scenario: 沒有章

- **WHEN** demo 沒有任何章，任務全部完成，執行 `speclink archive demo`
- **THEN** exit code 是 0，結果和加入這條規定之前相同

#### Scenario: 唯一的章有未結工單

- **WHEN** 只有 review 站蓋過章，之後重開了工單、章內的檔也改過，執行 `speclink archive demo`
- **THEN** exit code 是 1；stderr 是未結工單的訊息，和本機專案在相同狀態下相同；拒絕來自 Server，Server 上的變更逐位元不變

#### Scenario: Server 不認得變更的流程

- **WHEN** demo 有 review 章，它的流程 `my-flow` 是 Server 不認得的，章內的檔改過，執行 `speclink archive demo`
- **THEN** exit code 是 1；stderr 含 `Schema 'my-flow' not found`，並說明沒有封存、先用 `speclink change schema` 換流程；Server 沒有收到封存請求。換成 `spec-driven` 後再執行，拒絕的訊息點名改過的檔

#### Scenario: 途中離線

- **WHEN** demo 有章，讀取變更時連線中斷
- **THEN** exit code 是 1；stderr 說明無法連線；Server 沒有收到封存請求

## MODIFIED Requirements

### Requirement: 封存的章失效守門

<!-- BEFORE: 原本把「遠端封存不比對內容」列為已知限制；現在只有沒有工作樹的執行端跳過內容錨，連到遠端的 checkout 自己比對。 -->
<!-- REMOVED-SCENARIO: remote 通道僅判任務錨 -->

單筆封存 SHALL 於任務完成度守門之後、任何封存檔案效果之前,對 change 的 review 章與 verify 章各執行一次失效判定(依各站「指紋錨與失效判定」條文):章欄位齊備且判為 stale 時 SHALL 拒絕封存——非零 exit code,stderr 點名過期的站別與破錨原因(內容錨列出首個不符的檔案;任務錨述明計數),並指路重跑該站技能後再封存;兩章皆 stale 時 SHALL 並列點名。無章、或章欄位不全(Unknown)的 change SHALL 放行,其封存行為與本守門引入前逐位元一致。任務未完成與章失效並存時,任務完成度守門 SHALL 先拒且其訊息不變。`--mark-tasks-complete` 路徑 SHALL 於前置全勾寫入之前判定章失效——stale 拒絕時 tasks.md 逐位元不變,未手測的 `[M]` 任務不得被代勾。任一站工單開立中時,該站之章 SHALL 不入失效判定——該站的封存處置(擋下或 `--carry-*` 帶走)由未結工單守門承載,已被重開工單取代的章不得攔路。本守門 SHALL 於引擎封存流程本體生效,一體適用 CLI 單筆、桌面封存動詞與 server 封存通道;批次封存經同一流程,stale 章的拒絕沿未結工單守門的既有 fail-fast 樣式中止批次並點名該 change,SHALL NOT 靜默跳過。沒有工作樹的執行端（Server 的封存端點、host.dispatch、Speclink Desktop 對遠端變更的封存）SHALL 僅判任務錨、跳過內容錨;連到遠端的 checkout 執行封存時,內容錨由該 checkout 在送出請求之前判定(見「連到遠端的 checkout 封存前比對蓋章後的內容」)。

#### Scenario: 蓋章後改碼的封存被拒

- **WHEN** review 章蓋成後修改任一 `reviewed_scope` 檔案內容,任務全數完成後執行單筆封存
- **THEN** 非零 exit code,stderr 點名 review 章已過期並列出首個內容不符的檔案,指路重跑審查站;speclink/ 下任何檔案逐位元不變

#### Scenario: 補勾手動任務後封存放行

- **WHEN** 寫碼任務全完成時兩章蓋成,之後勾選最後一個 `[M]` 任務且 scope 檔零改動,執行單筆封存
- **THEN** exit code 0,封存照常完成——補勾 `[M]` 任務不使章失效

#### Scenario: 無章與 Unknown 章放行

- **WHEN** 對無任何章、或章欄位不全的任務全完成 change 執行單筆封存
- **THEN** 封存行為(人眼與 --json 輸出、exit code、檔案效果)與本守門引入前逐位元一致

#### Scenario: 任務守門先於章失效守門

- **WHEN** change 同時有未完成的寫碼任務與已失效的 review 章,執行單筆封存(未帶 --mark-tasks-complete)
- **THEN** 拒絕訊息為既有任務完成度守門訊息(完成數/總數與兩條出路),不提及章失效

#### Scenario: 帶旗標封存的拒絕路徑零寫入

- **WHEN** 章已失效的 change 以 `--mark-tasks-complete` 執行單筆封存
- **THEN** 拒絕來自章失效守門且 tasks.md 逐位元不變——未勾的 `[M]` 任務不被代勾

#### Scenario: 工單開立中的站不入失效判定

- **WHEN** 兩站蓋章後重開兩張工單,scope 檔已改動,帶 `--carry-review --carry-verify` 執行單筆封存
- **THEN** 封存放行,工單隨目錄帶走——已被重開工單取代的章不擋 carry 處置

#### Scenario: 沒有工作樹的執行端僅判任務錨

- **WHEN** 直接呼叫 Server 的封存端點,對象是「蓋章後改過 scope 檔、任務錨未破」的 change
- **THEN** 封存放行——執行端無工作樹,內容錨不判定;任務錨破(如蓋章後新增任務)時仍拒絕

##### Example: 守門判定

| 章狀態 | 蓋章後變動 | 結果 |
| ------ | ---------- | ---- |
| review 章齊備 | scope 檔內容改變 | 拒絕,點名 review 站 |
| 兩章齊備 | 補勾 [M] 任務 | 放行 |
| 兩章齊備 | 新增一個任務 | 拒絕,任務錨破 |
| 無章 | 任意 | 放行(行為不變) |
| 章欄位不全 | 任意 | 放行(行為不變) |
