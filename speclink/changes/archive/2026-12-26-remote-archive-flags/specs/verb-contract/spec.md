## ADDED Requirements

### Requirement: 遠端封存的旗標

在連到遠端的 checkout 執行 `speclink archive <change>` 時，`--skip-specs`、`--no-validate`、`--mark-tasks-complete` SHALL 由 Server 的引擎照做，效果和本機專案相同：

| 旗標 | 效果 |
| --- | --- |
| `--skip-specs` | 封存變更，正式規格不變 |
| `--no-validate` | 略過封存前的結構檢查；合併檢查照舊 |
| `--mark-tasks-complete` | 先把任務清單全部勾選，再封存 |

- 成功時 exit code SHALL 是 0，stdout SHALL 和本機專案的同一個指令相同；帶與不帶 `--no-color` 都一樣。唯一的例外是「動詞人眼輸出的兩模式同形」分歧清單第 6 項的本機備份行：遠端 SHALL 沒有這一行。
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

## MODIFIED Requirements

### Requirement: 動詞人眼輸出的兩模式同形

<!-- BEFORE: 分歧清單只有前五項；遠端封存沒有本機備份那一行，沒有列在清單裡。 -->

CLI 動詞的人眼輸出（stdout 文本，含 --no-color 模式）在本機與 remote 兩模式 SHALL 逐位元一致，僅下列明文分歧清單除外，清單外的任何輸出差異 SHALL 視為缺陷：

1. new change 的 Path 行——本機印、remote 不印（server 端路徑對本機使用者無意義）
2. list 的 worktree 標示——remote 恆缺席（worktree 是本機主 checkout 的觀察面）
3. status 的 schema 覆寫旗標——remote 以固定訊息明確拒絕（server 的 workflow config 決定 schema）
4. workflow-config 的文件標籤——remote 以 config.yaml 為標籤（server 端無本機路徑可印）
5. discuss promote 的 Path 行與其後的 propose 提示行——本機印、remote 不印（新變更目錄是 store 端的檔案系統位置，同第 1 項的裁定；兩行綁在一起去留）
6. archive 的本機備份行（`Snapshot created for unarchive support.`）——本機印、remote 不印（remote 的封存不留本機備份）

同形範圍涵蓋 list、plan（含 --strict-overlap）、trace、evidence show、discuss 全部子指令、task done 與 task undone、in-progress remove、discard、archive、review 與 verify 的 add-round／stamp／discard／show。模式差異 SHALL 只存在於資料取得與守門拒絕，SHALL NOT 存在於輸出文本的組版。

#### Scenario: list 的 invalid 標記兩模式同形

- **WHEN** 專案含一筆 metadata 損壞的變更，分別於本機與 remote 模式執行 list
- **THEN** 兩模式 stdout 均在該變更行尾渲染 invalid 標記，整段文本逐位元一致，exit code 均為 0

#### Scenario: discuss 動詞成功訊息兩模式同形

- **WHEN** 分別於本機與 remote 模式執行 discuss 子指令（例如 new、add-round、conclude、archive）
- **THEN** 兩模式的成功訊息文本逐位元一致，exit code 一致

#### Scenario: 封存與工單閱讀對新 server 同形

- **WHEN** remote server 為新版，於 remote 模式執行 archive 與 review show
- **THEN** archive 的 stdout 含封存目的地（dated 名稱）、規格計數行、封存討論行，除了分歧清單第 6 項的本機備份行，與本機同文本；review show 的 stdout 印出工單文件原文全文，與本機同文本

#### Scenario: 對舊 server 整體退化

- **WHEN** remote server 為舊版（回應缺新欄位），於 remote 模式執行 archive 與 review show
- **THEN** 兩指令輸出整體退回既有 remote 輸出（簡短封存行、結構化工單摘要），exit code 0，SHALL NOT 出現新舊欄位混合的部分渲染

#### Scenario: plan 的 --strict-overlap 於 remote 同形

- **WHEN** server 與本機 fs 專案含相同的兩個變更（皆含同一 capability 的 delta、動到不同 requirement），分別於兩模式執行 speclink plan --strict-overlap 與加 --json 的同一指令
- **THEN** 兩模式的 stdout 逐位元相同，兩個變更被排進不同的波次；remote 模式未讀取本機 store

#### Scenario: evidence show 兩模式同形

- **WHEN** server 與本機 fs 專案含相同的變更與相同的 evidence 記錄，分別於兩模式執行 speclink evidence show 該變更 --no-color
- **THEN** 兩模式的 stdout 逐位元相同

### Requirement: 內嵌宿主的人眼輸出不印路徑行

<!-- BEFORE: 最後一句是「分歧清單 SHALL 不變」；清單由別的需求增加項目時，字面上會牴觸。行為沒有改變。 -->

經宿主套件執行動詞而得到的人眼輸出，SHALL NOT 含下列路徑行，因為文件存在宿主的儲存裡，沒有對應的本機路徑：

1. `new change` 的 `Path:` 行。
2. `discuss promote` 的 `Path:` 行與緊接其後的 propose 提示行（兩行一起去留，與 remote 模式的裁定相同）。
3. `discuss new` 的 `Path:` 行。

這三個動詞的其餘輸出行 SHALL 與本機模式逐位元相同。它們的 `--json` 輸出 SHALL 不變，`path` 鍵照舊出現。其他動詞經宿主套件的人眼輸出 SHALL 不受本需求影響。CLI 在本機與 remote 兩模式的輸出、以及 Node SDK 的 createEngine（本機資料夾）的輸出 SHALL 維持既有的位元級輸出；「動詞人眼輸出的兩模式同形」的分歧清單 SHALL 不因本需求而改變。

#### Scenario: 經宿主套件建立變更不印路徑

- **WHEN** 經宿主套件執行 `new change demo`（人眼形式）
- **THEN** 輸出的第一行是 `✓ Created change: demo`，有 `Schema:` 行，沒有以 `Path:` 開頭的行

##### Example: 三個動詞在兩種執行方式的輸出

| 動詞 | 本機 CLI 的輸出行 | 經宿主套件的輸出行 |
| --- | --- | --- |
| `new change demo` | `✓ Created change: demo`、`Path: …`、`Schema: spec-driven` | `✓ Created change: demo`、`Schema: spec-driven` |
| `discuss new "Topic" --slug topic` | `✓ Created discussion: topic`、`Topic: Topic`、`Path: …` | `✓ Created discussion: topic`、`Topic: Topic` |
| `discuss promote topic` | `✓ Promoted discussion 'topic' → change 'topic'`、`Path: …`、propose 提示行 | `✓ Promoted discussion 'topic' → change 'topic'` |

#### Scenario: JSON 的 path 鍵保留

- **WHEN** 經宿主套件執行 `discuss new "Topic" --slug topic --json`
- **THEN** 回傳的物件含 `path` 鍵，與引入本需求之前相同

#### Scenario: 本機資料夾的引擎照常印路徑

- **WHEN** 以 Node SDK 的 createEngine 對一個本機專案資料夾執行 `new change demo`
- **THEN** 輸出含 `Path:` 行，與引入本需求之前逐位元相同
