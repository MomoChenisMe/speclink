# change-lifecycle Specification

## Purpose

變更自開工到封存的生命週期狀態語意：in-progress 標記、任務完成蘊含開工、以 discard 廢棄變更、restale_from 記錄待重新反映的討論，以及封存前的任務完成度、linked worktree 環境與品質章有效性三道守門。狀態真相一律以 change 目錄的 .meta.yaml 為準。本 capability 保證各狀態轉換在本機與 remote 通道同語意、壞 metadata 一律 fail closed，且僅在零工作痕跡時才准回退開工標記。

## Requirements

### Requirement: in-progress 標記真相存於 change meta

in-progress 標記 SHALL 以 change 目錄的 .meta.yaml 為唯一真相：執行 speclink in-progress add 某 change 後，該檔 SHALL 含 started_at（ISO 日期）；started_by 與 started_with SHALL 依 created_by／created_with 的同一身分機制寫入——呼叫端可歸屬者寫入、不可歸屬者缺席（CLI 以 git 身分供 started_by；CLI 現無 agent 識別來源，started_with 缺席，寫入縫留在引擎函式的 agent 參數，desktop／remote 通道屆時供給）。既有欄位（schema、created_*、from_discussion 等）SHALL 原樣保留。指令 SHALL NOT 建立 .git/speclink-app/ 目錄或其下任何檔案。重複執行 SHALL 冪等——已有 started_* 時欄位值不變。本需求為 parity 敏感：指令的 stdout、stderr 與 exit code SHALL 與遷移前的行為位元級一致（首次與重複執行皆然）；對不存在 change 的行為 SHALL 維持遷移前實測基線——靜默成功（無輸出、exit 0），且 SHALL NOT 寫入任何檔案。

#### Scenario: 標記後 meta 含三站中的開工欄位

- **WHEN** 對含 created_* 欄位的 change 執行 speclink in-progress add 該 change
- **THEN** 該 change 的 .meta.yaml 新增 started_at 與 started_by（git 身分可得時），created_* 與 schema 欄位逐字元保留，且 .git/speclink-app/ 未被建立；經引擎函式帶 agent 識別呼叫時另含 started_with

#### Scenario: 重複標記冪等

- **WHEN** 對已含 started_* 的 change 再次執行 speclink in-progress add
- **THEN** 三欄位值與首次標記後完全相同（保留首次開工蓋章），stdout 與 exit code 與首次執行一致

#### Scenario: 不存在的 change 行為不變

- **WHEN** 對不存在的 change 名執行 speclink in-progress add
- **THEN** 與遷移前版本一致地靜默成功——無輸出、exit 0（遷移前實測基線：名稱不驗證），且無任何檔案被寫入（無 meta 變動、無 .git/speclink-app/）


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 歸檔保留完整生命週期歸屬

speclink archive 一個已標記開工的 change 後，封存目錄的 .meta.yaml SHALL 同時含 created／created_by（建立站）、started_at／started_by／started_with（開工站）與 archived_at／archived_by（歸檔站）——started_* 欄位 SHALL NOT 於歸檔時被剝除或改寫。

#### Scenario: 歸檔後三站欄位並存

- **WHEN** 對 meta 含 created_* 與 started_* 的 change 執行 speclink archive
- **THEN** changes/archive/ 下該 change 的 .meta.yaml 同時含三站全部欄位，started_* 的值與歸檔前逐字元一致


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: meta 新欄位向後相容

change meta 的解析 SHALL 對缺少 started_* 欄位的既有檔案維持既有行為：所有讀取 meta 的指令與查詢 SHALL 正常運作、該 change 視為未開工，SHALL NOT 產生任何警告或錯誤。change meta 的 `depends_on` 欄位（頂層逗號清單，列出前置 change 名）缺席時 SHALL 讀作無依賴；含此欄位時 list 與 status 的人眼輸出與 --json 輸出 SHALL 與不含時逐位元一致。

#### Scenario: 舊 meta 檔正常解析且視為未開工

- **WHEN** 對 meta 僅含 schema 與 created_* 欄位（無 started_*）的 change 執行 speclink list --json 與 speclink status --change 該 change
- **THEN** 兩指令輸出與遷移前版本位元級一致，exit code 為 0，無警告

#### Scenario: depends_on 不影響既有輸出

- **WHEN** 對 meta 含 `depends_on: other` 的 change 執行 speclink list --json 與 speclink status --change 該 change --json
- **THEN** 兩指令輸出與該行不存在時逐位元一致，exit code 為 0


<!-- @trace
source: add-change-plan-engine
updated: 2026-09-16T09:24:26+08:00
-->

---
### Requirement: 任務完成蘊含開工標記

speclink task done 成功完成一項任務時，若該 change 的 .meta.yaml 尚無 started_* 欄位，SHALL 於同一操作內蓋開工章：started_at 為當日 ISO 日期；started_by 依 git 身分可得性寫入——可歸屬者寫入、不可歸屬者缺席；本指令無 agent 識別來源，started_with 缺席。meta 既有欄位 SHALL 逐字元保留。該 change 已有 started_* 時 SHALL 保留首章不變。touched-files 記錄（.speclink/ 下）行為 SHALL 維持現行語意。

本需求為輸出凍結敏感：指令的人眼輸出、--json payload（change、status、taskDesc、taskId 對應之既有欄位形狀）與 exit code SHALL 與現行位元級一致（既有輸出基線不變）；.meta.yaml 的開工章為刻意檔案效果變更——自我基線的檔案樹對照 SHALL 隨本需求更新並記載此差異。錯誤路徑（tasks.md 缺失、任務序號無效、任務已完成）SHALL 維持現行訊息與非零 exit code，且 SHALL NOT 寫入任何檔案。

#### Scenario: 首次完成任務蓋開工章

- **WHEN** 對 meta 含 created_* 而無 started_* 的 change 執行 speclink task done 完成一項未完成任務
- **THEN** tasks.md 該任務標記為 [x]，stdout 與 exit code 與現行一致，.meta.yaml 新增 started_at（git 身分可得時另含 started_by），schema 與 created_* 欄位逐字元保留

##### Example: meta 前後對照

- **GIVEN** .meta.yaml 內容為 schema、created、created_by、created_with 四欄，tasks.md 為 0/5
- **WHEN** speclink task done 1 --change demo 成功
- **THEN** .meta.yaml 於既有四欄之後新增 started_at: <當日> 與 started_by: <git 身分>，無其他變動；tasks.md 成 1/5

#### Scenario: 已開工的 change 完成後續任務不改章

- **WHEN** 對已含 started_* 的 change 執行 speclink task done 完成另一項任務
- **THEN** started_at、started_by、started_with 值與執行前完全相同（首章保留），tasks.md 正常勾章

#### Scenario: 任務已完成時無任何檔案效果

- **WHEN** 對已標記 [x] 的任務再執行 speclink task done
- **THEN** 指令以現行「already done」錯誤訊息與非零 exit code 結束，tasks.md、.meta.yaml 與 touched 記錄皆無變動

#### Scenario: tasks.md 缺失時不蓋章

- **WHEN** 對無 tasks.md 的 change 名執行 speclink task done
- **THEN** 指令以現行「tasks.md not found」錯誤結束，該 change 的 .meta.yaml（若存在）無任何變動


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 變更以 discard 動詞廢棄

speclink discard SHALL 接受一個位置參數（變更名）與 --force、--json 旗標，廢棄一個尚未動工的變更：刪除 speclink/changes/<change>/ 目錄整棵，並刪除該變更的 touched 紀錄檔（若存在）。變更不存在時 SHALL 以非零 exit code 結束並於 stderr 說明。變更有動工痕跡——meta 含 started_at，或 tasks.md 有任何已勾任務——且未帶 --force 時 SHALL 拒絕：非零 exit code、stderr 提示動工痕跡與 --force，且 SHALL NOT 改動任何檔案；帶 --force 時 SHALL 照常執行。成功時 exit code 0，stdout 報告已刪除的變更名與每份解鏈討論的 slug 及回退後狀態（--no-color 下無 ANSI 色彩）；帶 --json 時 SHALL 輸出 camelCase payload：變更名與解鏈討論清單（各含 slug 與回退後狀態）。remote 模式下 discard SHALL 經 Server 執行，SHALL NOT 回報不支援：動工痕跡的守門、--force 的放行、成功時的人眼輸出與 --json payload SHALL 與本機模式相同；被守門拒絕時 SHALL 以非零 exit code 結束，stderr 的訊息 SHALL 指出動工痕跡與 --force，SHALL NOT 只印 HTTP 狀態碼；Server 上的變更 SHALL 不變。連不上 Server、登入憑證失效與版本衝突時的可觀察行為依 verb-contract 與 remote-connection 對 remote 寫入動詞的通則，本需求不另訂。變更目錄刪除失敗時 SHALL 以非零 exit code 回報，已完成的討論解鏈不回滾且輸出 SHALL 明示已解鏈清單。本指令為 Speclink 自有延伸；既有指令的人眼與 --json 輸出 SHALL 逐位元不變。

#### Scenario: 未動工變更成功廢棄

- **WHEN** 對 meta 無 started_at 且 tasks.md 無已勾任務的變更執行 speclink discard
- **THEN** exit code 0；speclink/changes/<change>/ 目錄消失；stdout 報告已刪除的變更名與解鏈結果

#### Scenario: 動工痕跡守衛拒絕

- **WHEN** 對有動工痕跡的變更執行 speclink discard 且未帶 --force
- **THEN** 非零 exit code；stderr 提示動工痕跡與 --force；speclink/ 下任何檔案逐位元不變

##### Example: 動工痕跡判定

| meta 有 started_at | tasks.md 有已勾任務 | 未帶 --force 的結果 |
| ------------------ | ------------------- | ------------------- |
| 否                 | 否                  | 放行                |
| 是                 | 否                  | 拒絕                |
| 否                 | 是                  | 拒絕                |
| 是                 | 是                  | 拒絕                |

#### Scenario: --force 放行動過工的變更

- **WHEN** 對有動工痕跡的變更執行 speclink discard --force
- **THEN** exit code 0；變更目錄與其 touched 紀錄檔皆刪除；stdout 報告同成功路徑

#### Scenario: 變更不存在報錯

- **WHEN** 執行 speclink discard 給定不存在的變更名
- **THEN** 非零 exit code；stderr 說明變更不存在；無任何檔案變動

#### Scenario: remote 模式沒帶 --force 被守門拒絕

- **WHEN** 於 remote 模式對 Server 上已有動工痕跡的變更 demo 執行 speclink discard demo
- **THEN** 非零 exit code；stderr 的訊息指出動工痕跡與 --force，不含 `not available in remote mode`，也不是只有 HTTP 狀態碼；Server 上的 demo 不變

#### Scenario: remote 模式帶 --force 成功

- **WHEN** 於 remote 模式執行 speclink discard demo --force --json，demo 連結了討論 auth
- **THEN** exit code 0；stdout 為與本機模式同形的 JSON：`change` 為 `demo`，`unlinkedDiscussions` 含一項 slug 為 `auth` 與它回退後的狀態；Server 上的 demo 已刪除

#### Scenario: --json 輸出 payload

- **WHEN** 執行 speclink discard <change> --json 成功廢棄
- **THEN** stdout 為 JSON：含變更名欄位與解鏈討論陣列（每項含 slug 與回退後狀態），欄位名一律 camelCase


<!-- @trace
source: fix-stale-spec-claims
updated: 2026-11-19T17:02:52+08:00
-->

---
### Requirement: restale_from 記錄變更待重新反映的討論並經 CLI 觀測

變更 meta 檔（speclink/changes/<name>/.meta.yaml）MAY 帶 restale_from 欄位——逗號分隔的討論 slug 清單，語意為「本變更曾反映（seal）這些討論，其後這些討論被重新結論，內容相對新結論過期、待 re-ingest」。ChangeMeta SHALL 提供 restale_from() accessor 回傳 Vec<String>：欄位缺席時回空、逗號值 SHALL 各段 trim 後分割，行為平行既有 from_discussion／from_discussions()。此欄位由 discuss conclude 寫入、discuss seal 清除（見 discussion-docs 正式規格），本需求規範其讀取與觀測。speclink show <change> --json SHALL 於變更 payload 恆曝 restaleFrom（camelCase 字串陣列，無旗標為空陣列），平行既有 fromDiscussions。speclink list --json SHALL 於 restale_from 非空的變更 payload 曝 restaleFrom 陣列、為空時省略該欄位——以維持 list --json 對無旗標變更的既有輸出逐位元不變。speclink analyze <change> 於某變更 restale_from 非空時 SHALL 出一條資訊性 finding，指明該變更反映的討論已重新結論、需重新 ingest 以同步新結論。此欄位讀取 SHALL 為零 per-load 掃描——僅讀既存 meta 欄位，不掃描討論記錄。

#### Scenario: restale_from() accessor 讀取

- **WHEN** 變更 meta 含 restale_from: alpha-search, beta-cache
- **THEN** ChangeMeta::restale_from() 回傳 ["alpha-search", "beta-cache"]；meta 無該欄位時回傳空 Vec

#### Scenario: show 恆曝 restaleFrom

- **WHEN** 對 restale_from 含 alpha-search 的變更、以及無該欄位的變更，各執行 speclink show <change> --json
- **THEN** 前者 payload 的 restaleFrom 為 ["alpha-search"]；後者 payload 的 restaleFrom 為空陣列（欄位恆存在）

#### Scenario: list 曝 restaleFrom 且對無旗標變更輸出不變

- **WHEN** 對含一個 restale_from 非空變更與一個無該欄位變更的專案執行 speclink list --json
- **THEN** 非空變更的 payload 含 restaleFrom 陣列（如 ["alpha-search"]）；無旗標變更的 payload 省略 restaleFrom 欄位，其 list --json 輸出與本變更前逐位元一致

#### Scenario: analyze 對過期變更出資訊性 finding

- **WHEN** 對 restale_from 非空的變更執行 speclink analyze <change>
- **THEN** 輸出含一條資訊性 finding，指明該變更反映的討論已重新結論、需 re-ingest；restale_from 為空時無此 finding，且 analyze 輸出與本變更前逐位元一致


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 壞 metadata 使生命週期寫入 fail closed

change 的 `.meta.yaml` 存在但 YAML 解析失敗時，讀寫該 change 生命週期狀態的動詞——in-progress add、claim、task done、task undone、new artifact、archive 與 discard——SHALL 以帶檔案位置與解析原因的錯誤拒絕，且 SHALL NOT 寫入、移動或刪除任何檔案。壞 metadata SHALL NOT 被解讀為未開工、預設 schema 或無來源討論。「檔案不存在」與「欄位缺席」SHALL 維持既有預設行為（「meta 新欄位向後相容」需求不變，其約束對象是缺欄位而非壞檔）。

#### Scenario: in-progress add 對壞 metadata 拒絕且不疊寫

- **WHEN** 對 `.meta.yaml` 為壞 YAML 的 change 執行 speclink in-progress add 該 change
- **THEN** 以非零 exit code 結束；該 `.meta.yaml` 逐位元不變（未被文字手術追加或代換 started_* 行）

#### Scenario: task done 因蘊含開工標記而拒絕

- **WHEN** 對壞 metadata 的 change 執行 task done 勾選任一任務
- **THEN** 以非零 exit code 結束；tasks.md 與 `.meta.yaml` 皆逐位元不變

#### Scenario: discard 不得把壞 metadata 當未開工

- **WHEN** 對壞 metadata 的 change 執行 speclink discard 該 change（未帶 --force）
- **THEN** 以非零 exit code 結束且 change 目錄完整保留；stderr 指出 metadata 損壞，而非以「未開工」放行刪除

#### Scenario: discard 帶 --force 仍拒絕

- **WHEN** 對壞 metadata 的 change 執行 speclink discard 該 change --force
- **THEN** 以非零 exit code 結束且 change 目錄完整保留（使用者修復 metadata 後方可廢棄）

#### Scenario: archive 對壞 metadata 拒絕

- **WHEN** 對壞 metadata 的 change 執行 speclink archive 該 change
- **THEN** 以非零 exit code 結束；正式規格未被併入、change 目錄未被移動


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: in-progress 標記經 remote 通道寫入 server meta

remote 模式下 speclink in-progress add SHALL 路由至 server：started_at 與 started_by SHALL 以 server 端認證身分蓋進該 change 的 meta 文件（與 created_* 同一身分機制——可歸屬者寫入、不可歸屬者缺席）；started_with 維持缺席（CLI 現無 agent 識別來源，fs 與 remote 一致）。CLI 的 stdout、stderr 與 exit code SHALL 維持 parity 凍結形狀：首次蓋章、重複執行、change 不存在三種情形皆靜默成功（無輸出、exit 0）。change 不存在或已有 started_* 時 server SHALL NOT 寫入任何文件、SHALL NOT 發布事件、scope revision SHALL NOT 前進；實際蓋章時 SHALL 發布對應領域事件。變更清單摘要 SHALL 攜帶選填 startedAt 欄位（camelCase，None 缺席、缺席時反序列化為預設），值來自 change meta 的 started_at，供消費端做欄位推導。

#### Scenario: remote 蓋章帶認證歸屬

- **WHEN** 於 remote 模式以認證使用者 momo 對 server 上未開工的 change 執行 speclink in-progress add
- **THEN** CLI 靜默結束（無輸出、exit 0），server 端該 change 的 meta 含 started_at（ISO 日期）與 started_by（momo 的身分），既有欄位逐字元保留

#### Scenario: 不存在的 change 靜默成功且零寫入

- **WHEN** 於 remote 模式對 server 上不存在的 change 名稱執行 speclink in-progress add
- **THEN** CLI 靜默結束（無輸出、exit 0），server 端零文件寫入、零事件發布、scope revision 不前進

#### Scenario: startedAt 隨清單上 wire

- **WHEN** 已蓋開工章的 change 出現於 server 的變更清單回應（GET /changes）
- **THEN** 該清單項含 startedAt 欄位（camelCase）且值等於 meta 的 started_at；未開工的 change 清單項不含該欄位。CLI 的 speclink list --json 維持與 fs 模式同形（fs 清單項凍結不帶 started_*——verb-contract 的列舉形狀 parity 優先），欄位推導由桌面等消費端在 wire payload 上進行

##### Example: 清單項的 startedAt

| change meta | GET /changes 清單項 |
| ----------- | ------------------- |
| `started_at: 2026-07-30` | `{"name":"demo","completedTasks":0,"totalTasks":15,"startedAt":"2026-07-30"}` |
| （無 started_at） | `{"name":"demo","completedTasks":0,"totalTasks":15}`（無 startedAt 鍵） |

<!-- @trace
source: remote-cli-parity
updated: 2026-07-31
code:
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_slug.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/backup_e2e.rs
  - crates/speclink-server/tests/discussion_routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/query_routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: in-progress 標記可自 change meta 移除(零工作痕跡守門)

執行 speclink in-progress remove 某 change 後,系統 SHALL 僅在該 change 為零工作痕跡——tasks.md 的已勾任務數為 0(tasks.md 不存在視為 0)且 touched 記錄的 v1 與 v2 兩清單皆空(記錄檔不存在視為空)——時,自該 change 的 .meta.yaml 移除 started_at、started_by、started_with 三欄位;其餘欄位與內容 SHALL 逐字保留,SHALL NOT 重新序列化整份文件。子指令不接旗標、不讀 stdin。成功移除 SHALL exit 0 並於 stdout 印出移除確認;對未開工(無任何 started_* 欄位)的 change SHALL 冪等成功——exit 0、零檔案寫入。已勾任務數 > 0 或 touched 記錄非空時 SHALL 拒絕:exit 非 0,stderr SHALL 列出已勾任務數與 touched 記錄的檔案清單(兩清單聯集、去重)及出路說明(已勾任務可取消後重試;touched 需以人工或 agent 判斷處理),且 SHALL NOT 修改任何檔案。指名不存在的 change SHALL exit 非 0 並於 stderr 報找不到——此行為與 in-progress add 對未知名稱的靜默成功刻意不對稱(add 受遷移前 parity 凍結,remove 為新動詞、修正動作打錯名字必須明確報錯)。change meta 損毀無法解析時 SHALL fail-closed 報錯且不動任何檔案。本指令 SHALL NOT 提供任何強制旗標或機械清理已勾任務/touched 記錄的路徑,SHALL NOT 影響 speclink in-progress add 的既有輸出與行為。

#### Scenario: 零痕跡的進行中變更成功退回

- **WHEN** 一個 change 曾執行 in-progress add(meta 含 started_at 與 started_by),tasks.md 無任何已勾任務且無 touched 記錄,對其執行 speclink in-progress remove
- **THEN** exit 0,stdout 印出移除確認;meta 的 started_at、started_by、started_with 消失,schema、created_*、from_discussion 等其餘欄位逐字不變

#### Scenario: 已勾任務時拒絕退回

- **WHEN** 一個進行中的 change 其 tasks.md 有 2 個已勾任務,對其執行 speclink in-progress remove
- **THEN** exit 非 0,stderr 說明有 2 個已勾任務並提示取消勾選後可重試;meta 與 tasks.md 皆不變

#### Scenario: touched 記錄非空時拒絕退回並列出檔案

- **WHEN** 一個進行中的 change 已勾任務數為 0,但 touched 記錄含檔案,對其執行 speclink in-progress remove
- **THEN** exit 非 0,stderr 列出 touched 記錄的檔案清單並說明需以人工或 agent 判斷處理;meta 與 touched 記錄皆不變

##### Example: 證據清單為兩版記錄的聯集去重

- **GIVEN** touched 記錄 v1 清單含 src/a.rs 與 src/b.ts,v2 清單含 src/b.ts 與 src/c.rs
- **WHEN** 對該 change 執行 speclink in-progress remove
- **THEN** stderr 的檔案清單恰為 src/a.rs、src/b.ts、src/c.rs 三項,無重複

#### Scenario: 未開工的變更冪等成功

- **WHEN** 對一個 meta 無任何 started_* 欄位的 change 執行 speclink in-progress remove
- **THEN** exit 0,不寫入任何檔案

#### Scenario: 不存在的變更明確報錯

- **WHEN** 對不存在的 change 名稱執行 speclink in-progress remove
- **THEN** exit 非 0,stderr 報找不到該 change

#### Scenario: meta 損毀時 fail-closed

- **WHEN** 一個 change 的 .meta.yaml 無法解析,對其執行 speclink in-progress remove
- **THEN** exit 非 0 報錯,不修改任何檔案


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 單筆封存的任務完成度守門

speclink archive <change>(單筆路徑)SHALL 於封存前檢查 tasks.md 的任務完成度:任務總數大於零且完成數小於總數、且未帶 --mark-tasks-complete 時 SHALL 拒絕——非零 exit code,stderr 列證據(完成數/總數)與兩條出路(完成任務後再封存、或帶 --mark-tasks-complete),且 SHALL NOT 改動任何檔案(change 目錄、正式規格、快照與 touched 紀錄逐位元不變)。帶 --mark-tasks-complete 時 SHALL 維持既有語意:先將 tasks.md 全部勾選再封存。任務全數完成、或任務總數為零的 change,單筆封存的人眼與 --json 輸出 SHALL 與守門引入前逐位元一致。此守門 SHALL 於引擎封存流程本體生效,一體適用 CLI 單筆、桌面 app 封存動詞與 server 封存通道——桌面對任務未完成 change 觸發封存時 SHALL 收到引擎拒絕訊息(依既有失敗 toast 語意呈現),SHALL NOT 將該 change 標為已封存。批次封存(--all 或多變更名)的預過濾與跳過回報行為 SHALL 維持不變。本守門屬刻意行為變更:單筆封存對任務未完成 change 由成功改為拒絕。

#### Scenario: 任務未完成的單筆封存被拒

- **WHEN** 對 tasks.md 有 3 個任務、僅 1 個已勾的 change 執行 speclink archive <change>
- **THEN** 非零 exit code;stderr 載明完成數與總數(1/3)並提示完成任務或 --mark-tasks-complete;speclink/ 下任何檔案逐位元不變,changes/archive/ 無新目錄

#### Scenario: --mark-tasks-complete 放行並先全勾

- **WHEN** 對同一 change 執行 speclink archive <change> --mark-tasks-complete
- **THEN** exit code 0;封存後的 tasks.md 全部任務為已勾;change 移入 changes/archive/,stdout 報告與既有成功路徑一致

#### Scenario: 任務全完成的單筆封存逐位元不變

- **WHEN** 對任務全數完成的 change 執行 speclink archive <change>(人眼與 --json 各一次)
- **THEN** 兩種輸出與 exit code 皆與守門引入前完全一致,封存效果(specs 套用、快照、meta 蓋章)不變

#### Scenario: 桌面封存動詞收到引擎拒絕

- **WHEN** 桌面 app 對任務未完成的 change 觸發封存並確認
- **THEN** 封存不發生,app 依既有失敗 toast 語意呈現引擎拒絕訊息,該 change 仍在看板

##### Example: 守門判定

| 任務總數 | 完成數 | 帶 --mark-tasks-complete | 結果 |
| -------- | ------ | ------------------------ | ---- |
| 3        | 1      | 否                       | 拒絕 |
| 3        | 1      | 是                       | 先全勾再封存 |
| 3        | 3      | 否                       | 照常封存 |
| 0        | 0      | 否                       | 照常封存 |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 封存的 linked worktree 環境守門

封存動詞（單筆與 bulk）SHALL 於任何檔案效果之前判定執行環境：workspace root 的 .git 為檔案（linked worktree 特徵）且 git 回報的當前分支具 speclink/ 前綴時 SHALL 拒絕封存——非零 exit code，stderr 說明封存不得於 linked worktree 內執行、並指路先以 worktree-merge 合回主分支再封存；change 目錄、正式規格與解封存備份目錄 SHALL 維持零變動，且 --mark-tasks-complete 的前置全勾寫入 SHALL NOT 發生（tasks.md 逐位元不變）。.git 為目錄（主 checkout）時本守門 SHALL NOT spawn git 且封存行為不變——即使當前分支名恰具 speclink/ 前綴亦然（fs 短路先於分支判定）。git 不可用、指令失敗或分支輸出為空（detached HEAD）時 SHALL 放行（fail-open，沿 worktree discovery 的既有慣例：無 git 的環境不得因此無法封存）；分支無 speclink/ 前綴時 SHALL 放行。

#### Scenario: worktree 內封存被拒且零檔案效果

- **WHEN** 於分支 speclink/some-change 的 linked worktree 內對任一 change 執行封存
- **THEN** exit code 非零；stderr 含 worktree 事實與 worktree-merge 指路；該 change 目錄仍在原位，無正式規格寫入亦無備份目錄產生

#### Scenario: 拒絕時 --mark-tasks-complete 前置寫入零效果

- **WHEN** 於 speclink/ 分支的 linked worktree 內，對含未勾任務的 change 帶 --mark-tasks-complete 執行封存
- **THEN** exit code 非零，且該 change 的 tasks.md 逐位元不變（前置全勾寫入未發生）

#### Scenario: bulk 封存同受守門

- **WHEN** 於 speclink/ 分支的 linked worktree 內執行 bulk 封存（--all 或多個 change 名）
- **THEN** exit code 非零；輸出含 worktree 事實與 worktree-merge 指路（bulk 的中止報告走 stdout，stderr 為 bulk 失敗摘要）；所有 change 目錄原地不動

#### Scenario: 非 speclink 分支的 worktree 放行

- **WHEN** workspace root 的 .git 為檔案、當前分支為 feature/anything，執行封存
- **THEN** 封存行為與主 checkout 完全相同

#### Scenario: 主 checkout 零額外開銷

- **WHEN** workspace root 的 .git 為目錄，執行封存——含分支名恰為 speclink/demo 的情形
- **THEN** 本守門不 spawn git，封存行為與導入前完全相同

#### Scenario: git 不可用時 fail-open

- **WHEN** workspace root 的 .git 為檔案但 git 不可用，執行封存
- **THEN** 封存照常執行


<!-- @trace
source: archive-guard-test-hardening
updated: 2026-08-06
-->

---
### Requirement: 封存的章失效守門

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


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: 認領標記欄位

change meta SHALL 支援選填的 claimed_by、claimed_at 與 claimed_by_id 欄位作為認領標記：引擎 Claim 命令於支援團隊模式的 store 上，對未認領的 change SHALL 以 ExecutionContext 的 actor 寫入 claimed_by、以當下時間寫入 claimed_at，ExecutionContext 帶識別（actor_id）時 SHALL 同時寫入 claimed_by_id，隨 Unit of Work 原子提交、發布 change-claimed 事件且 scope revision 前進，meta 既有欄位 SHALL 逐字元保留；同一身分重複認領 SHALL 冪等成功——零寫入、零事件、revision 不前進；已被其他身分認領時 SHALL 以 ownership 衝突拒絕且 message 含目前持有人（claimed_by）。判斷是否同一身分時，ExecutionContext 帶識別且 meta 有 claimed_by_id 者 SHALL 只比對識別——識別相同而 actor 不同仍為同一身分，識別不同而 actor 相同仍為不同身分；任一方沒有識別時 SHALL 比對 actor。本地 fs store 上 Claim SHALL 維持既有的明確拒絕（RemoteOnly 語意零改動）。欄位缺席即未認領（「meta 新欄位向後相容」規則適用）；meta 解析失敗時 SHALL 沿既有 fail-closed 守門拒絕且零寫入。

#### Scenario: 首次認領寫章與事件

- **WHEN** 於團隊模式 store 對未認領的 change 執行 Claim（actor 為 "Alice <a@example.com>"）
- **THEN** meta 新增 claimed_by 與 claimed_at、既有欄位逐字元保留，change-claimed 事件發布且 revision 前進

#### Scenario: 同人冪等與他人衝突

- **WHEN** 同一 actor 再次 Claim 同 change，接著另一 actor（"Bob <b@example.com>"）Claim 同 change
- **THEN** 前者冪等成功且零寫入、零事件、首章逐字元保留；後者被 ownership 衝突拒絕、message 含 "Alice <a@example.com>"、meta 零改動

#### Scenario: fs store 拒絕語意不變

- **WHEN** 於本地 fs store 專案執行 Claim
- **THEN** 以既有的明確拒絕文案失敗，零寫入

#### Scenario: 帶識別的認領以識別判斷身分

- **WHEN** 於團隊模式 store，以 actor "Alice"、識別 "u_1" 認領 change，接著以 actor "Alice"、識別 "u_2" 認領同一個 change，再以 actor "Alice Chen"、識別 "u_1" 認領同一個 change
- **THEN** 第一次寫入 claimed_by "Alice"、claimed_by_id "u_1" 與 claimed_at；第二次被 ownership 衝突拒絕、message 含 "Alice"、meta 零改動；第三次冪等成功、零寫入，claimed_by 仍是 "Alice"

#### Scenario: 沒有識別時照舊比對 actor

- **WHEN** ExecutionContext 不帶識別，以 actor "Alice <a@example.com>" 認領一個 meta 已有 claimed_by "Alice <a@example.com>" 與 claimed_by_id "u_1" 的 change，接著以 actor "Bob <b@example.com>" 認領同一個 change
- **THEN** 前者冪等成功且零寫入；後者被 ownership 衝突拒絕、meta 零改動


<!-- @trace
source: host-kit-agent-door
updated: 2026-11-12T09:48:03+08:00
-->

---
### Requirement: list --json 曝變更的 delta capability

speclink list --json SHALL 於帶 delta 規格的變更 payload 曝 deltaCapabilities 欄位：該變更 delta 規格的 capability 名稱字串陣列，升冪，取自 Store 的 delta capability 清單；與 speclink show <change> --json 的 deltaSpecs 同源。主 checkout 的 worktree 觀察面生效時，映射成立的變更與 list 其他欄位一樣取自該 worktree 副本，speclink show 也讀同一份副本（見 worktree-overlay「show 的 worktree 觀察面」）。變更沒有 delta 規格時 SHALL 省略該欄位，以維持 list --json 對無 delta 變更的既有輸出逐位元不變。人眼 speclink list 輸出 SHALL 不變。remote 模式 SHALL 輸出同形欄位，值取自 GET /changes 清單項的 deltaCapabilities；server 未送該欄位時 SHALL 省略，SHALL NOT 偽造值。

#### Scenario: list 曝 deltaCapabilities 且對無 delta 變更輸出不變

- **WHEN** 對含一個帶 client-protocol 與 server-verb-api 兩份 delta 規格的變更、與一個沒有 delta 規格的變更的專案執行 speclink list --json 與 speclink list
- **THEN** 前者的 --json payload 含 "deltaCapabilities": ["client-protocol", "server-verb-api"]；後者的 --json payload 無 deltaCapabilities 鍵；人眼 speclink list 輸出不含 deltaCapabilities 字樣

#### Scenario: remote 模式同形

- **WHEN** remote 模式下 GET /changes 的清單項帶 deltaCapabilities: ["cap-a"]，執行 speclink list --json
- **THEN** 該變更 payload 含 "deltaCapabilities": ["cap-a"]，欄位名集合與 fs 模式下帶 cap-a delta 規格的同名變更一致

#### Scenario: worktree 觀察面下 list 與 show 同源

- **WHEN** 主 checkout 啟用 worktree 政策，變更 add-dark-mode 映射成立，它的 worktree 副本多了一份 auth 的 delta 規格、主副本沒有，於主 checkout 執行 speclink list --json 與 speclink show add-dark-mode --json
- **THEN** list 該條目的 deltaCapabilities 含 auth；show 的 deltaSpecs 含 auth/spec.md


<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: change metadata 時間欄位寫入時戳、對外輸出日期

系統新寫入 change metadata（`.meta.yaml`）的 `created`、`started_at`、`claimed_at`、`reviewed_at`、`verified_at` 與 `archived_at` SHALL 為帶本機時區偏移量、精確到秒的 RFC 3339 時戳（例 `2026-10-21T14:05:00+08:00`）。讀取 SHALL 同時接受純日期（`YYYY-MM-DD`）與 RFC 3339 時戳；既有的純日期記錄 SHALL NOT 被改寫。凡目前輸出這些欄位的地方——CLI 人眼輸出與 `--json`（例如 `speclink show`、`speclink list --json`、drift 報告）、server 回應與 desktop 協定——SHALL 只輸出日期部分，也就是時戳的前 10 個字元（寫入者時區的日期），所以同一天寫入的純日期記錄與時戳記錄產生位元級相同的輸出。依建立日期計算的天數（變更過期判定）SHALL 取日期部分。既不是純日期也不是 RFC 3339 時戳的值 SHALL 維持現行行為：原樣輸出，且不計算過期天數。

#### Scenario: 新變更寫入時戳

- **WHEN** 執行 `speclink new change demo`
- **THEN** exit code 為 0，`demo` 的 `.meta.yaml` 中 `created:` 的值符合 RFC 3339、帶時區偏移量、精確到秒

#### Scenario: 對外輸出只給日期部分

- **WHEN** change `demo` 的 `.meta.yaml` 含 `created: 2026-10-21T14:05:00+08:00`，執行 `speclink show demo` 與 `speclink show demo --json`
- **THEN** 兩者 exit code 為 0；人眼輸出為 `Created: 2026-10-21`，`--json` 的 `created` 為字串 `"2026-10-21"`

#### Scenario: 純日期記錄的輸出不變

- **WHEN** change 的 `.meta.yaml` 含 `created: 2026-07-29`，執行 `speclink show <change> --json` 與 `speclink list --json`
- **THEN** 輸出與本變更之前的版本位元級一致，exit code 為 0，沒有警告

#### Scenario: 無法辨識的時間值維持現行行為

- **WHEN** change 的 `.meta.yaml` 含 `created: someday`，執行 `speclink show <change>`
- **THEN** exit code 為 0，人眼輸出為 `Created: someday`，該 change 不計算過期天數


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 封存寫入 archived_at

`speclink archive <change>` 成功且該 change 帶 metadata（`.meta.yaml`）時，封存目錄的 `.meta.yaml` SHALL 含 `archived_at`，值為 RFC 3339 時戳，且與封存目錄名的日期前綴、正式規格 `@trace` 的 `updated` 取自同一個「現在」。寫入順序 SHALL 為：守門全數通過後、把 change 移入封存目錄之前，先把 `archived_at` 寫入該 change 的 metadata（已有該鍵時取代，檔內只留一行）；移動失敗時，該 change 留在進行中並帶著 `archived_at`，之後重試封存成功時 SHALL 以新的「現在」取代。封存守門拒絕時 SHALL NOT 寫入 `archived_at`。沒有 metadata 的舊式 change 照常封存，SHALL NOT 為了 `archived_at` 新建 metadata。

#### Scenario: 成功封存帶封存時戳

- **WHEN** 在 2026-10-21 對守門全數通過的 change `demo` 執行 `speclink archive demo`
- **THEN** exit code 為 0，封存目錄名以 `2026-10-21-` 開頭，其 `.meta.yaml` 含一行 `archived_at`，值為 `2026-10-21T` 開頭、帶時區偏移量的 RFC 3339 時戳

#### Scenario: 封存守門拒絕不寫封存時戳

- **WHEN** change 的審查章已失效，執行 `speclink archive <change>`
- **THEN** exit code 非零，change 留在進行中，其 `.meta.yaml` 沒有 `archived_at`

#### Scenario: 重試封存只留一行封存時戳

- **WHEN** change 的 `.meta.yaml` 已帶著前一次失敗封存留下的 `archived_at`，再次執行 `speclink archive <change>` 且成功
- **THEN** exit code 為 0，封存目錄的 `.meta.yaml` 只有一行 `archived_at`，值為這次封存的時戳


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 釋放認領

引擎 SHALL 提供釋放認領的命令（穩定名稱 `claim-release`），CLI 動詞是 `speclink claim <change> --release`。於支援團隊模式的 store 上，對已被認領的 change，命令 SHALL 自 change meta 移除 claimed_by、claimed_at 與 claimed_by_id 三個欄位（存在哪幾個就移除哪幾個），隨 Unit of Work 原子提交、發布 change-claim-released 事件且 scope revision 前進；meta 的其他欄位 SHALL 逐字元保留。釋放之後，任何身分 SHALL 能重新認領該 change。

引擎 SHALL NOT 限定誰可以釋放：執行者不必是認領的人，也不必帶身分。限定由宿主的執行前掛鉤負責；掛鉤收到的命令名稱是 `claim-release`，參數含變更名稱。

change 沒有任何認領欄位時，命令 SHALL 冪等成功——零寫入、零事件、revision 不前進。meta 只有 claimed_at 而沒有 claimed_by 時（不一致的半套標記），命令 SHALL 把它當成已認領處理：移除殘留的欄位並發布事件，使該 change 回到可認領的狀態。本地 fs store 上，命令 SHALL 以與 Claim 相同的明確拒絕文案失敗且零寫入。change 不存在時 SHALL 以 not-found 拒絕。meta 解析失敗時 SHALL 沿既有 fail-closed 守門拒絕且零寫入。Claim 命令的語意與拒絕訊息 SHALL 不變。

CLI 輸出：釋放成功時 stdout SHALL 是 `✓ Released claim on change: <name> (was claimed by <holder>)`（釋放前沒有 claimed_by 可讀時省略括號那一段）；change 沒有被認領時 stdout SHALL 是 `Change '<name>' is not claimed — nothing to release`。兩種情況 exit code SHALL 都是 0。`--no-color` 下文字相同、不含色碼。失敗時訊息走 stderr、exit code 非零。人眼輸出在本機以外的兩種執行方式（連到遠端的 CLI、宿主套件）SHALL 逐位元一致。

`speclink claim <change> --release --json` SHALL 於 stdout 輸出一個物件：`change`（字串，變更名稱）、`released`（布林，這次呼叫是否移除了認領）、`previousHolder`（字串，釋放前的 claimed_by；沒有可讀的值時 SHALL 不輸出這個鍵）。

遠端路徑：釋放撞上 revision 衝突時 SHALL 沿既有的寫入動詞行為失敗並請使用者重跑；離線或認證失效時 SHALL 直接失敗、不排隊，與其他寫入動詞相同。

#### Scenario: 別人釋放後可以重新認領

- **WHEN** 於團隊模式 store，Alice 已認領 change demo；Bob 執行 `speclink claim demo --release`，接著執行 `speclink claim demo`
- **THEN** 第一個指令 exit code 0、stdout 是 `✓ Released claim on change: demo (was claimed by Alice)`，meta 不再有 claimed_by、claimed_at、claimed_by_id，其他欄位逐字元保留，change-claim-released 事件發布且 revision 前進；第二個指令成功，claimed_by 是 Bob

#### Scenario: 沒有被認領時冪等成功

- **WHEN** 對一個沒有任何認領欄位的 change demo 執行 `speclink claim demo --release --json`
- **THEN** exit code 0，stdout 是 `{"change":"demo","released":false}`（鍵的順序不拘），零寫入、零事件、revision 不前進

##### Example: 釋放的三種起始狀態

| 釋放前的 meta | `released` | `previousHolder` | 寫入與事件 |
| --- | --- | --- | --- |
| claimed_by: Alice、claimed_by_id: u_1、claimed_at 有值 | true | "Alice" | 三個欄位移除，發布事件 |
| 沒有任何認領欄位 | false | 不輸出 | 零寫入、零事件 |
| 只有 claimed_at | true | 不輸出 | claimed_at 移除，發布事件 |

#### Scenario: 半套標記經釋放恢復

- **WHEN** change demo 的 meta 只有 claimed_at 而沒有 claimed_by（此時 Claim 會拒絕），執行 `speclink claim demo --release`，接著執行 `speclink claim demo`
- **THEN** 第一個指令成功，stdout 是 `✓ Released claim on change: demo`，claimed_at 被移除；第二個指令成功寫入認領

#### Scenario: 本機專案拒絕

- **WHEN** 於本地 fs store 專案執行 `speclink claim demo --release`
- **THEN** 指令以非零 exit code 結束，stderr 是與 `speclink claim demo` 相同的拒絕文案，零寫入

#### Scenario: 變更不存在

- **WHEN** 於團隊模式 store 執行 `speclink claim ghost --release`，而沒有名為 ghost 的 change
- **THEN** 指令以非零 exit code 結束，stderr 指出找不到 ghost，零寫入

#### Scenario: 宿主的掛鉤擋下釋放

- **WHEN** 宿主的執行前掛鉤對命令 `claim-release` 回答拒絕、原因「只有認領的人可以釋放」，使用者經宿主套件釋放 change demo 的認領
- **THEN** 呼叫以 `refused` 失敗，訊息是「只有認領的人可以釋放」，meta 的認領欄位不變

<!-- @trace
source: claim-release-and-output
updated: 2026-11-18T19:58:44+08:00
-->

---
### Requirement: 認領記錄的讀取

`speclink show <change> --json` SHALL 增列選填的 `claimed` 物件：`by`（字串，meta 的 claimed_by）、`byId`（字串，meta 的 claimed_by_id，有記錄才出現）、`at`（字串，meta 的 claimed_at 原樣，有記錄才出現）。change 沒有 claimed_by 時 SHALL 不輸出 `claimed` 這個鍵，此時 `show --json` 的輸出 SHALL 與引入這個鍵之前逐位元相同。show 的人眼輸出 SHALL 維持既有的位元級輸出。`speclink list --json` SHALL NOT 因認領記錄改變形狀。

`speclink claim <change> --json` SHALL 於認領成功（含同一身分重複認領）時在 stdout 輸出一個物件：`change`（字串，變更名稱）、`claimedBy`（字串，認領後的持有人）。不帶 `--json` 的 `speclink claim <change>` 的 stdout 與 exit code SHALL 維持既有的位元級輸出。認領被拒絕時（已被別人認領、變更不存在、本機專案），帶不帶 `--json` 都 SHALL 以非零 exit code 結束、訊息走 stderr、stdout 沒有 JSON。

`claimed` 與 `claim --json` 的輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。連到遠端的 CLI 與宿主套件對同一個 change SHALL 輸出相同的 `claimed` 物件；連到不提供識別與時間的舊版 Server 時，`claimed` SHALL 只含 `by`。

#### Scenario: 被認領的變更在 show --json 帶出認領的人

- **WHEN** change demo 的 meta 有 claimed_by "Alice"、claimed_by_id "u_1"、claimed_at "2026-11-18T10:00:00+00:00"，執行 `speclink show demo --json`
- **THEN** 輸出含 `"claimed": { "by": "Alice", "byId": "u_1", "at": "2026-11-18T10:00:00+00:00" }`，其餘欄位與沒有認領時相同

#### Scenario: 沒有識別的認領不輸出 byId

- **WHEN** change demo 的 meta 有 claimed_by "Alice <a@example.com>" 與 claimed_at，沒有 claimed_by_id，執行 `speclink show demo --json`
- **THEN** `claimed` 含 `by` 與 `at`，沒有 `byId` 這個鍵

#### Scenario: 沒有被認領時輸出不變

- **WHEN** 對一個沒有認領欄位的 change 執行 `speclink show demo --json` 與 `speclink show demo`
- **THEN** 兩個輸出都與引入 `claimed` 之前逐位元相同，JSON 沒有 `claimed` 這個鍵

#### Scenario: claim --json 輸出持有人

- **WHEN** 於團隊模式 store，Alice 對未認領的 change demo 執行 `speclink claim demo --json`，接著再執行一次
- **THEN** 兩次的 stdout 都是 `{"change":"demo","claimedBy":"Alice"}`（鍵的順序不拘），exit code 都是 0；第二次零寫入

#### Scenario: 認領被拒絕時 stdout 沒有 JSON

- **WHEN** change demo 已被 Alice 認領，Bob 執行 `speclink claim demo --json`
- **THEN** exit code 非零，stderr 含目前的持有人 Alice，stdout 是空的

<!-- @trace
source: claim-release-and-output
updated: 2026-11-18T19:58:44+08:00
-->

---
### Requirement: change metadata 的 schema 空白時視同沒有設定

change 的 metadata 檔裡 `schema` 的值是空字串，或去掉前後空白之後是空的，引擎 SHALL 把它讀成沒有這個鍵：這個 change 的產出流程 SHALL 是預設的 `spec-driven`。這條規則 SHALL 對進行中與已封存的 change 都成立，並 SHALL 對每一個讀取 metadata 的入口成立——本機專案的 CLI 動詞、Speclink Desktop、Node SDK 的 dispatch 與 exportScope，以及經儲存接口讀取的宿主與 Server。讀取 SHALL NOT 改寫 metadata 檔：檔案 SHALL 逐位元不變，匯出的包裡 SHALL 是原文。`schema` 指名一個非空白的名稱時 SHALL 維持既有行為：名稱找不到時，需要解析產出流程的動詞照舊失敗。這是刻意變更：以前空白的 `schema` 被讀成名為空字串的產出流程，需要解析產出流程的動詞以 `Schema not found: Schema ''` 失敗。

#### Scenario: 空白的 schema 用預設的產出流程

- **WHEN** 本機專案的變更 `old-one` 的 `.meta.yaml` 內容是 `schema: ''` 與 `created: 2026-03-01` 兩行，執行 `speclink status --change old-one --json`
- **THEN** exit code 是 0；stdout 的 JSON 裡 `schemaName` 是 `spec-driven`；`.meta.yaml` 逐位元不變

#### Scenario: show 的輸出與沒有這個鍵時相同

- **WHEN** 同一個變更執行 `speclink show old-one --json`，再把 `.meta.yaml` 的 `schema` 那一行刪掉後執行同一個指令
- **THEN** 兩次的 exit code 都是 0，兩次的 stdout 逐位元相同；JSON 裡 `schema` 與 `created` 兩個欄位都是 `null`

#### Scenario: 已封存變更的空白 schema 不擋匯出

- **WHEN** 本機專案有一個已封存的變更 `2026-03-03-old-one`，它的 `.meta.yaml` 內容是 `schema: ''` 與 `created: ''` 兩行，它有一份 `proposal.md`，以 Node SDK 呼叫 engine.exportScope
- **THEN** 呼叫成功；包裡有鍵 `archive/changes/2026-03-03-old-one/.meta.yaml`（內容是原文的兩行）與 `archive/changes/2026-03-03-old-one/proposal.md`

#### Scenario: 有名稱但找不到的 schema 照舊失敗

- **WHEN** 變更 `old-one` 的 `.meta.yaml` 內容是 `schema: nope`，而沒有名為 `nope` 的產出流程，執行 `speclink status --change old-one --json`
- **THEN** exit code 不是 0；stderr 含 `Schema not found: Schema 'nope'`

##### Example: schema 的各種寫法

| `.meta.yaml` 裡的 `schema` | 這個 change 的產出流程 |
| --- | --- |
| 沒有這個鍵 | `spec-driven` |
| `schema: ~` | `spec-driven` |
| `schema: ''` | `spec-driven` |
| `schema: '   '` | `spec-driven` |
| `schema: no-spec-change` | `no-spec-change` |
| `schema: nope`（沒有這個產出流程） | 找不到，需要解析產出流程的動詞失敗 |

<!-- @trace
source: export-failure-reason-and-location
updated: 2026-11-21T23:50:24+08:00
-->

---
### Requirement: 建立變更時記下建立者的識別

執行環境帶有呼叫者的識別（宿主套件的身分識別）時，建立變更的動詞——`speclink new change` 與 `speclink discuss promote`——SHALL 在變更的 metadata 寫入 `created_by_id`，值為那個識別，寫出時 SHALL 經 YAML 純量跳脫。讀回的值 SHALL 與寫入的識別逐字相同：YAML 會讀成別種值的字（例如 `null`、`~`、`true`、`123`）SHALL 加上引號寫出，讀回時仍是同一個字串。執行環境沒有識別時（本機 CLI 以 git 身分執行）SHALL NOT 寫入這個鍵。`created_by` 既有的寫入 SHALL 不變。既有沒有 `created_by_id` 的變更 SHALL 照常運作；系統 SHALL NOT 事後替它們補上識別。這個鍵 SHALL 隨變更進入封存。

#### Scenario: 經宿主套件建立的變更記下識別

- **WHEN** 宿主以識別為 `u_1`、顯示名稱為 `Ann` 的呼叫者執行 `new change demo`
- **THEN** demo 的 metadata 含 `created_by: Ann` 與 `created_by_id: u_1`

#### Scenario: 本機 CLI 建立的變更沒有識別

- **WHEN** 在設有 git 身分的本機專案執行 `speclink new change demo`
- **THEN** exit code 為 0；demo 的 metadata 含 `created_by`、不含 `created_by_id`

#### Scenario: 轉為變更時同樣記下識別

- **WHEN** 宿主以識別為 `u_1` 的呼叫者執行 `discuss promote two --name add-two`
- **THEN** 新建立的變更 add-two 的 metadata 含 `created_by_id: u_1`

#### Scenario: 識別是 YAML 會讀成別種值的字

- **WHEN** 宿主以識別為 `null` 的呼叫者執行 `new change demo`，再執行 `show demo --json`
- **THEN** demo 的 metadata 含 `created_by_id: "null"`；`show --json` 的 `createdById` 是字串 `"null"`

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 任務全部完成時記下就緒時間

一次任務完成讓變更的全部任務（至少一個）都成為已勾選時，系統 SHALL 在變更的 metadata 寫入 `ready_at`，值為帶本機時區偏移量、精確到秒的 RFC 3339 時戳；metadata 已經有 `ready_at` 時 SHALL 以新的時戳取代，SHALL NOT 留下兩行。這個寫入 SHALL 發生在 `speclink task done`（本機、遠端與宿主套件）與桌面 app 的單一勾選及「全部標完成」，各寫入點 SHALL 共用引擎的同一個函式。完成後仍有未勾選的任務時 SHALL NOT 寫入。

`speclink task undone` 與桌面 app 的取消勾選 SHALL NOT 改動 `ready_at`（取消勾選維持純狀態翻轉）。不經動詞的寫入——直接編輯 tasks.md、以 `speclink new artifact tasks --force` 整份寫回、匯入——SHALL NOT 寫入 `ready_at`；系統 SHALL NOT 事後補上。

對外輸出 SHALL 只給日期部分（`YYYY-MM-DD`），而且 SHALL 只在變更目前至少有一個任務並且全部勾完時輸出（鍵為 `readyAt`）；不符合時 SHALL 不輸出，即使 metadata 記有 `ready_at`。metadata 損壞的變更 SHALL 照「壞 metadata fail closed」的既有規則在寫入前拒絕。`ready_at` SHALL 在任務清單寫回之前寫入：寫入 `ready_at` 失敗時 SHALL NOT 勾選任何任務，指令 SHALL 以非零 exit code 結束並在 stderr 回報錯誤，所以重試同一個任務會再寫一次。`ready_at` 寫好之後任務清單寫回失敗時，記錄 SHALL 保留，而依上面的輸出規則 `readyAt` SHALL 不出現。

#### Scenario: 勾完最後一個任務時寫入

- **WHEN** 變更 demo 有 3 個任務、已勾 2 個，執行 `speclink task done 3 --change demo`
- **THEN** exit code 為 0；demo 的 metadata 含一行 `ready_at`，值符合 RFC 3339、帶時區偏移量、精確到秒；`speclink show demo --json` 的 `readyAt` 是該時戳的前 10 個字元

#### Scenario: 寫入就緒時間失敗時不勾選

- **WHEN** 變更 demo 有 3 個任務、已勾 2 個，demo 的 `.meta.yaml` 無法寫入，執行 `speclink task done 3 --change demo`
- **THEN** exit code 不是 0，stderr 說明寫入失敗；tasks.md 的第 3 個任務仍未勾選，metadata 不含 `ready_at`；排除原因後再執行同一個指令，exit code 為 0，第 3 個任務已勾選，metadata 含一行 `ready_at`

#### Scenario: 還有未勾選的任務時不寫入

- **WHEN** 變更 demo 有 3 個任務、已勾 1 個，執行 `speclink task done 2 --change demo`
- **THEN** exit code 為 0；demo 的 metadata 不含 `ready_at`

#### Scenario: 取消勾選不改動記錄

- **WHEN** 變更 demo 的 3 個任務全部勾完、metadata 記有 `ready_at`，執行 `speclink task undone 3 --change demo`
- **THEN** exit code 為 0；metadata 的 `ready_at` 那一行逐字不變；`speclink show demo --json` 沒有 `readyAt`

#### Scenario: 再次全部完成時覆寫

- **WHEN** 接續上一個情境，之後再執行 `speclink task done 3 --change demo`
- **THEN** metadata 仍然只有一行 `ready_at`，值是這一次完成的時戳；`speclink show demo --json` 有 `readyAt`

#### Scenario: 桌面 app 的全部標完成同樣寫入

- **WHEN** 使用者在桌面 app 對有 3 個未勾選任務的變更 demo 按下「全部已完成」
- **THEN** tasks.md 的 3 個任務都成為已勾選，demo 的 metadata 含一行 `ready_at`

#### Scenario: 直接編輯任務清單不寫入

- **WHEN** 使用者直接編輯 demo 的 tasks.md，把全部任務改成已勾選，之後執行 `speclink list --json --detail`
- **THEN** demo 的 metadata 不含 `ready_at`；清單裡 demo 的 `stage` 是 `ready`，沒有 `readyAt`

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 連到遠端的 checkout 在 worktree 內拒絕封存

在連到遠端的 checkout 執行 `speclink archive` 時，SHALL 先用「封存的 linked worktree 環境守門」的同一組條件判斷目前的 checkout：`.git` 是檔案，而且目前的分支有 `speclink/` 前綴。條件成立時 SHALL 拒絕封存。

- 拒絕時 exit code SHALL 是 1，stdout SHALL 是空的。stderr SHALL 說明三件事：封存不得在 worktree 裡執行、目前的分支名稱與它的程式碼還沒有回到主分支、先用 worktree-merge 合併再到主 checkout 封存。
- 拒絕時 SHALL NOT 送出封存請求。Server 上的變更、任務清單與正式規格 SHALL 維持不變，帶 `--mark-tasks-complete` 時也一樣。
- `.git` 是資料夾、分支沒有 `speclink/` 前綴、分支是空的、或 git 不可用時，SHALL 照常封存。
- 沒有 checkout 的呼叫端（`host.dispatch`、`host.handleRequest` 與 Speclink Desktop）SHALL NOT 受這條規定影響。

#### Scenario: 在 worktree 裡封存遠端的變更

- **WHEN** 連到遠端的專案有一個分支 `speclink/demo` 的 worktree，在 worktree 裡執行 `speclink archive demo`
- **THEN** exit code 是 1；stdout 是空的；stderr 含 `speclink/demo` 與 `speclink-worktree-merge`；Server 沒有收到封存請求，demo 仍在進行中的清單裡

#### Scenario: 帶 --mark-tasks-complete 也沒有寫入

- **WHEN** 同一個 worktree 裡對有未勾任務的 demo 執行 `speclink archive demo --mark-tasks-complete`
- **THEN** exit code 是 1；Server 上 demo 的任務清單逐位元不變

#### Scenario: 主 checkout 照常封存

- **WHEN** 在同一個專案的主 checkout（`.git` 是資料夾）執行 `speclink archive demo`，任務全部完成
- **THEN** exit code 是 0，demo 在 Server 的封存區

#### Scenario: 其他分支的 worktree 照常封存

- **WHEN** 在分支 `feature/anything` 的 worktree 裡執行 `speclink archive demo`，任務全部完成
- **THEN** exit code 是 0，demo 在 Server 的封存區

<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->

---
### Requirement: 遠端封存可以省略變更名稱

在連到遠端的 checkout 執行沒有寫名稱的 `speclink archive` 時，SHALL 依 Server 上進行中的變更決定，結果和本機專案執行同一個指令相同：

| 進行中的變更 | 結果 |
| --- | --- |
| 沒有 | exit code 1，stderr 說明沒有進行中的變更，stdout 是空的 |
| 正好一個 | 封存它，和寫了名稱相同 |
| 兩個以上 | exit code 1，stderr 列出全部名稱並請使用者指定，stdout 是空的 |

- 沒有封存任何變更的兩種結果 SHALL NOT 送出封存請求。
- 帶 `--all` 或兩個以上的名稱時 SHALL 維持拒絕：exit code 1，stderr 說明遠端一次封存一個。
- 其他旗標（`--skip-specs`、`--no-validate`、`--mark-tasks-complete`、`--carry-review`、`--carry-verify`）SHALL 照常套用到選中的變更。

#### Scenario: 只有一個變更

- **WHEN** Server 上只有 demo 一個進行中的變更，任務全部完成，執行 `speclink archive`
- **THEN** exit code 是 0；stdout 和 `speclink archive demo` 相同；demo 在 Server 的封存區

#### Scenario: 有兩個變更

- **WHEN** Server 上有 a 與 b 兩個進行中的變更，b 是最近修改的，執行 `speclink archive`
- **THEN** exit code 是 1；stderr 先列 b 再列 a；Server 沒有收到封存請求

#### Scenario: 沒有變更

- **WHEN** Server 上沒有進行中的變更，執行 `speclink archive`
- **THEN** exit code 是 1；stderr 和本機專案沒有變更時相同；Server 沒有收到封存請求

<!-- @trace
source: remote-checkout-parity
updated: 2026-12-26T14:04:38+08:00
-->

---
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

<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->