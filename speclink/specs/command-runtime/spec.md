# command-runtime Specification

## Purpose

動詞執行期的跨入口共通語意：動詞覆蓋範圍與 CLI／server／node／desktop 之間的行為一致性、穩定錯誤碼註冊表、變更型動詞發出的領域事件，以及壞 change metadata 的統一處置。本 capability 保證同一動詞不論由哪個入口呼叫都得到相同結果與錯誤碼，且本地檔案寫入一律原子落盤。

## Requirements

### Requirement: 動詞覆蓋與跨入口一致性

引擎 SHALL 提供唯一的命令執行層，覆蓋讀寫規格儲存的領域動詞——查詢：list、show、status、instructions、validate、analyze、drift、artifact cat、language show、evidence show、trace、plan（含 --strict-overlap）、discuss list、discuss show 與 discuss search；變更：new change、new artifact、task done、task undone、claim、in-progress add、archive、discard、discuss new／context／add-round／conclude／promote／link／seal／archive／discard。CLI 與 Node SDK dispatch SHALL 經此層執行覆蓋表動詞；對相同 workspace 狀態執行同一動詞，各入口 SHALL 得到相同的語意結果與錯誤分類，且既有人眼輸出與 --json 形狀 SHALL 維持位元級一致（既有輸出基線不變）。discuss search 為唯讀查詢動詞，SHALL NOT 發出領域事件。workspace bootstrap 與周邊工具動詞（init、update、config、schema、completion、templates、feedback、demo）及 remote 連線管理動詞（link、unlink、auth）SHALL NOT 進入命令層。workflow-config 的 show 與全部寫入動詞（set、context、rules、review、subagent-model）在本機模式與 SDK 的 dispatch SHALL 同樣經此層執行；CLI 的 remote 模式經連線讀寫 server 的文件，server 端的整份寫入 SHALL 經此層執行。

#### Scenario: CLI 與 dispatch 的成功結果語意一致

- **WHEN** 同一 workspace 內分別執行 speclink list --json 與 engine.dispatch(['list'])
- **THEN** 兩者回傳的 changes 清單語意相同（同名稱集合、同排序），dispatch 結果為與 CLI --json 對齊的結構化物件

#### Scenario: CLI 與 dispatch 的錯誤分類一致

- **WHEN** 對不存在的 change 分別執行 speclink status --change ghost 與 engine.dispatch(['status', '--change', 'ghost'])
- **THEN** CLI 以非零 exit code 結束且 stderr 為現行訊息；dispatch 以 Error 拒絕、code 為 not_found、message 與 CLI 訊息文字相同

#### Scenario: 覆蓋動詞輸出凍結

- **WHEN** 對同一 workspace 於命令層導入前後執行覆蓋表內任一動詞（人眼與 --json 兩形式）
- **THEN** stdout 與 stderr 逐位元一致、exit code 相同（壞設定檔情境除外，該情境見 workflow-config 與 remote-connection 規格）

#### Scenario: discuss search 本機與 server 同語意

- **WHEN** 對同一組討論記錄分別以本機 speclink discuss search drawer --json 與 server 的 GET /discussions/search?q=drawer 查詢
- **THEN** 兩者回傳的 hits 順序、每筆的 slug 與 matches 陣列相同；本機執行 SHALL NOT 產生任何領域事件

#### Scenario: workflow-config 經命令層

- **WHEN** 同一 workspace 內分別執行 speclink workflow-config show --json 與 engine.dispatch(['workflow-config', 'show'])
- **THEN** 兩者回傳的流程設定語意相同，dispatch 結果為與 CLI --json 對齊的結構化物件

#### Scenario: evidence show 經命令層且各入口一致

- **WHEN** 對相同內容，分別以 CLI 的本機模式、Node SDK 的 dispatch 與宿主套件的 dispatch 執行 evidence show demo --json
- **THEN** 三者的結構化結果深度相等；對不存在的名稱三者的錯誤分類都是 not_found


<!-- @trace
source: remote-read-verbs
updated: 2026-11-12T15:18:56+08:00
-->

---
### Requirement: 穩定錯誤碼註冊表

命令層 SHALL 以封閉的錯誤碼集合分類失敗：invalid_argv（參數不合法）、not_found（主體不存在）、invalid_config（設定檔或 change metadata 檔存在但無法解析）、refused（前置條件拒絕，須 --force 或先完成前置動作）、error（其餘失敗）。呼叫者送入的內容不合格式（寫入 artifact 時缺必要段落或任務 checkbox、delta spec 沒有操作區段、品質關卡的輪內容不合格式）SHALL 歸類為 invalid_argv，SHALL NOT 落入 error。同一失敗情境的錯誤碼 SHALL NOT 因入口而異；錯誤的語意訊息文字 SHALL 沿用現行 CLI 訊息。

#### Scenario: 需 --force 的拒絕

- **WHEN** 對已記錄開工的 change 執行 speclink discard（未帶 --force）
- **THEN** 指令以非零 exit code 拒絕、不刪除任何檔案，stderr 為現行拒絕訊息（此情境在命令層歸類為 refused）

#### Scenario: 錯誤碼跨入口穩定

- **WHEN** 以相同的非法參數組合分別經 CLI 與 dispatch 執行同一動詞
- **THEN** dispatch 錯誤碼為 invalid_argv，CLI 以非零 exit code 輸出同語意訊息

#### Scenario: 內容格式錯誤歸類為 invalid_argv

- **WHEN** 以沒有任何 `- [ ]` 的內容寫入某 change 的 tasks artifact，分別經 CLI（`speclink new artifact tasks --change <name> --stdin`）、dispatch 與 remote server 執行
- **THEN** 三者都拒絕且不寫入檔案：CLI 以非零 exit code 在 stderr 輸出 `Error: Tasks must contain at least one checkbox (- [ ])`（與本需求生效前逐字相同）；dispatch 錯誤碼為 invalid_argv；server 回 HTTP 400、reason 為 invalid_argument，message 與 CLI 訊息相同

##### Example: 失敗情境對應錯誤碼

| 情境 | 錯誤碼 |
| --- | --- |
| status 指到不存在的 change | not_found |
| discard 已開工的 change 未帶 --force | refused |
| discuss discard 已有 rounds 未帶 --force | refused |
| .speclink.yaml 存在但 YAML 解析失敗 | invalid_config |
| speclink/config.yaml 存在但 YAML 解析失敗 | invalid_config |
| 某 change 的 .meta.yaml 存在但 YAML 解析失敗 | invalid_config |
| dispatch 收到未支援的動詞 | invalid_argv |
| 寫入的 tasks 沒有任何 `- [ ]` | invalid_argv |
| 寫入的 proposal 缺 `## Why`、`## Problem` 與 `## Summary` | invalid_argv |
| 審查輪內容缺 `**Scope**:` 行 | invalid_argv |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 變更型動詞的領域事件

覆蓋表內每個變更型動詞成功時，命令層 SHALL 隨執行結果回報一至多筆領域事件，每筆事件 SHALL 含種類名、主體識別（change 名或 discussion slug）與 UTC 時間戳；查詢型動詞與失敗的執行 SHALL NOT 產生事件。本能力 SHALL NOT 含事件持久化與訂閱；事件契約標示為 experimental，於事件持久化能力落地前 SHALL 允許不相容調整。

#### Scenario: 建立變更回報 change-created

- **WHEN** 經引擎命令層成功建立名為 add-auth 的 change
- **THEN** 執行結果附帶恰一筆 change-created 事件，主體為 add-auth 且含 UTC 時間戳

#### Scenario: 失敗的命令不產生事件

- **WHEN** 以已存在的名稱再次建立 change 而失敗
- **THEN** 執行結果為錯誤且不附帶任何事件

#### Scenario: 複合動詞回報多筆事件

- **WHEN** 經引擎命令層將已結論的討論 promote 成新 change
- **THEN** 執行結果附帶 discussion-promoted（主體為討論 slug）與 change-created（主體為新 change 名）兩筆事件

##### Example: 變更型動詞與事件種類對應

| 動詞 | 事件種類 |
| --- | --- |
| new change | change-created；帶 `--from-discussion` 時另有 discussion-promoted |
| new artifact | artifact-created |
| task done | task-completed |
| task undone | task-uncompleted |
| task move | task-moved |
| claim | change-claimed |
| in-progress add | change-marked-in-progress |
| archive | change-archived；每連帶封存一份討論另有一筆 discussion-archived |
| discard | change-discarded；每解開一份討論另有一筆 discussion-unlinked |
| discuss new | discussion-created |
| discuss context | discussion-context-set |
| discuss add-round | discussion-round-added |
| discuss conclude | discussion-concluded；順手封存討論時另有 discussion-archived；每個新記上待重新反映的變更另有一筆 change-provenance-changed |
| discuss promote | discussion-promoted 與 change-created |
| discuss link | discussion-linked；真的寫進變更的來源時另有 change-provenance-changed |
| discuss seal | discussion-sealed；真的清掉變更的待重新反映時另有 change-provenance-changed |
| discuss archive | discussion-archived |
| discuss discard | discussion-discarded |

#### Scenario: 從討論建立變更回報兩筆事件

- **WHEN** 經引擎命令層以 `--from-discussion two` 成功建立名為 add-two 的 change
- **THEN** 執行結果依序附帶 change-created（主體為 add-two）與 discussion-promoted（主體為討論 two，並帶 change 名 add-two）兩筆事件

#### Scenario: 新增的事件排在原本的事件之後

- **WHEN** 經引擎命令層封存 change add-two，它的來源討論 two 被連帶封存
- **THEN** 執行結果依序附帶 change-archived（主體為 add-two）與 discussion-archived（主體為 two）


<!-- @trace
source: cross-resource-events-and-event-names
updated: 2026-11-23T21:04:06+08:00
-->

---
### Requirement: change metadata 損壞的跨入口處置

`.meta.yaml` 存在但 YAML 解析失敗的 change SHALL 標為 invalid：list SHALL 照常列出全部 change，該 change 的 `--json` 項目 SHALL 附選填欄位 metaError（值為解析原因）、人眼輸出 SHALL 於該行附 invalid 標記，其餘 change 的輸出 SHALL NOT 受影響。需要 metadata 語意的單一 change 動詞（查詢：status、instructions、validate、analyze、drift、artifact cat；與全部變更型動詞）SHALL 拒絕並停止，錯誤訊息 SHALL 指出該 metadata 檔的 workspace 相對路徑與解析原因，錯誤碼 SHALL 為 invalid_config 且 SHALL NOT 因入口而異。檔案不存在或欄位缺席 SHALL 維持既有預設行為。

#### Scenario: list 對壞 metadata 標 invalid 而不失效

- **WHEN** workspace 含兩個 change 且其一 `.meta.yaml` 為壞 YAML，執行 speclink list --json
- **THEN** exit code 0；清單含全部兩個 change；壞檔項目帶 metaError 欄位；有效項目無 metaError 欄位且內容與無壞檔時一致

#### Scenario: 單一 change 查詢對壞 metadata fail closed

- **WHEN** 對 `.meta.yaml` 為壞 YAML 的 change 執行 speclink status --change 該 change
- **THEN** 以非零 exit code 結束；stderr 指出該檔的 workspace 相對路徑與解析原因；此情境於命令層歸類為 invalid_config

#### Scenario: dispatch 與 CLI 對壞 metadata 的錯誤分類一致

- **WHEN** 同一壞 metadata 的 workspace 分別經 CLI 與 engine.dispatch(['status', '--change', 該 change]) 執行
- **THEN** dispatch 以 Error 拒絕、code 為 invalid_config，message 與 CLI 訊息文字相同


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 本地檔案寫入原子落盤

引擎對 workspace 共享真相檔案（speclink/ 樹、.speclink.yaml、speclink/config.yaml）的寫入 SHALL 經單一寫檔入口以原子方式落盤：先寫同目錄暫存檔、再 rename 至目的路徑，使並行讀者於任一時點讀到的都是舊全文或新全文，SHALL NOT 觀察到空檔或部分內容。rename 因平台限制失敗（如 Windows sharing violation）時 SHALL 退回直接寫入並清理暫存檔——行為不劣於原子化前；暫存檔因權限限制建不出來（如父目錄不可寫而目的檔可寫）時 SHALL 同樣退回直接寫入，其他原因的暫存檔寫入失敗（如磁碟已滿）SHALL 浮出錯誤且目的檔內容不變。成功路徑 SHALL NOT 於目的目錄殘留暫存檔。原子保證於 unix SHALL 於暫存檔可建立時全額成立，Windows 為 best-effort（退回路徑存在即可）。

#### Scenario: 並行讀者不見半份內容

- **WHEN** 一個 process 正經引擎寫入 workspace 檔案，另一 process（或執行緒）同時反覆讀取同一路徑
- **THEN** 每次讀取得到的都是舊全文或新全文之一，絕不出現空檔、截斷或新舊混合內容（unix 全額保證）

#### Scenario: 寫入完成不殘留暫存檔

- **WHEN** 引擎寫檔成功完成
- **THEN** 目的目錄中不存在該次寫入使用的暫存檔

#### Scenario: 設定寫入走同一原子入口

- **WHEN** CLI 的設定編輯動詞或 desktop 設定頁寫入 speclink/config.yaml
- **THEN** 寫入經同一原子入口落盤，觀察面與引擎其他寫入一致（無暫存殘留、內容為完整全文）


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 動詞文字的解析只有一份

把讀寫規格的動詞文字（argv）轉成引擎命令的解析 SHALL 只有一份定義，CLI 與 Node SDK dispatch SHALL 共用它：同一串讀寫規格的動詞 argv 在兩個入口 SHALL 得到相同的接受或拒絕，被拒絕時的錯誤文字 SHALL 相同；頂層的 --version、CLI 自己的指令家族與頂層 --help 不在共用範圍內。這份解析 SHALL NOT 結束程序、SHALL NOT 印出任何內容、SHALL NOT 讀取 stdin、檔案、環境變數或呼叫 git。命令需要而 argv 帶不了的資料——stdin 的內容、worktree 的事實、改了哪些檔與 HEAD commit、看板的順序——SHALL 由呼叫端收集後當成輸入交給解析。沒有對應引擎命令的動詞 SHALL 被明確回報為只能在 CLI 那一端執行並說明原因——drift、change rank、review prepare、review carry、review scope、verify scope 需要 checkout，帶 --skill 的 instructions 印的是內建在 CLI 的技能文字——SHALL NOT 回報成不認得的動詞。每個動詞要不要讀 stdin SHALL 由解析結果回報，分三種：不讀、帶 --stdin 才讀、帶 --stdin 或 stdin 不是終端機時讀。CLI 既有的指令、旗標、--help 文字、人眼輸出、--json 與 exit code SHALL 維持位元級一致，只有一個例外：completion 產出的腳本中子指令的排列順序可以改變（補全的功能不變）。review stamp 與 verify stamp 的 --stdin 只有 dispatch 的解析接受（給沒有 checkout 的宿主帶蓋章 JSON）；CLI 的指令沒有這個旗標，CLI 收到它時 SHALL 和變更前一樣以解析錯誤拒絕（exit code 2）。

#### Scenario: 兩個入口對同一串 argv 的結果相同

- **WHEN** 對同一個 workspace 分別執行 speclink list --sort name --json 與 engine.dispatch(['list', '--sort', 'name'])
- **THEN** 兩者得到語意相同的 changes 清單

#### Scenario: 不認得的旗標在兩個入口都被拒絕

- **WHEN** 分別執行 speclink status --no-such-flag 與 engine.dispatch(['status', '--no-such-flag'])
- **THEN** CLI 以非零 exit code 結束、stderr 是解析錯誤；dispatch 以 Error 拒絕、code 為 invalid_argv、message 與 CLI 的錯誤文字相同（不含 ANSI 色碼）

#### Scenario: 解析不結束程序

- **WHEN** 把不合法的 argv、空的 argv 或 --help 交給解析
- **THEN** 解析回傳錯誤或說明文字給呼叫端，呼叫它的程序繼續執行，stdout 與 stderr 沒有任何輸出

#### Scenario: 需要 checkout 的動詞被明確回報

- **WHEN** 執行 engine.dispatch(['drift', 'add-x'])
- **THEN** Promise 以 Error 拒絕，code 為 invalid_argv，message 說明這個動詞只能在有 checkout 的一端執行

#### Scenario: 呼叫端提供的資料進入命令

- **WHEN** 呼叫端把 stdin 的內容交給解析，動詞是 new artifact proposal --change demo --stdin
- **THEN** 得到的引擎命令帶有這段內容；呼叫端沒有提供內容時，解析回報 invalid_argv

##### Example: stdin 的三種規則

| 動詞 | 規則 |
| ---- | ---- |
| list | 不讀 |
| new artifact proposal --change demo --stdin | 帶 --stdin 才讀 |
| review stamp demo --stdin | 帶 --stdin 才讀 |
| discuss add-round demo | 帶 --stdin 或 stdin 不是終端機時讀 |
| discuss conclude demo | 帶 --stdin 或 stdin 不是終端機時讀 |

#### Scenario: CLI 拒絕蓋章的 --stdin

- **WHEN** 在本機 repo 執行 speclink review stamp demo --stdin
- **THEN** CLI 以 exit code 2 結束、沒有寫入，stderr 是和變更前相同的解析錯誤（指出不認得 --stdin）；speclink review stamp --help 的說明文字與 speclink completion generate 的補全腳本都沒有列出 stamp 的 --stdin

#### Scenario: CLI 的說明文字不變

- **WHEN** 於這個變更前後，對讀寫規格的每個動詞家族與每個末端動詞執行 --help
- **THEN** stdout 逐位元一致，頂層 speclink --help 的子指令順序相同

#### Scenario: review carry 只能在 CLI 端執行

- **WHEN** 以 argv `review carry demo --base M --stamped S` 交給共用的解析
- **THEN** 解析回報這個動詞只能在 CLI 那一端執行並說明原因，沒有對應的引擎命令


<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: 動詞的輸出只有一份

每個經命令執行層的動詞，把結果轉成輸出的定義 SHALL 只有一份，CLI 與 Node SDK dispatch SHALL 共用它。這份定義 SHALL 是不產生副作用的函式：SHALL NOT 直接寫 stdout 或 stderr，SHALL NOT 讀取終端機狀態、環境變數或程序層級的顏色開關；是否上色與是否輸出 --json SHALL 由呼叫端以參數指定。CLI 的本機模式與遠端模式 SHALL 經同一份定義產生輸出。CLI 每個動詞在人眼、--json、--no-color 與強制上色四種形式下的 stdout、stderr 與 exit code SHALL 維持位元級一致。有 --json 形式的動詞，Node SDK dispatch 回傳的結構化物件 SHALL 與 CLI --json 輸出解析後的內容相同；唯一的例外是 discuss conclude 的收尾封存失敗時，dispatch 的物件另帶 closingError 欄位（CLI 以非零的 exit code 與 stderr 的錯誤訊息表達同一件事）。

#### Scenario: CLI 的輸出不變

- **WHEN** 於這個變更前後，在同一份 workspace 內容上對同一個動詞以人眼、--json、--no-color 三種形式執行
- **THEN** stdout、stderr 逐位元一致，exit code 相同

#### Scenario: dispatch 與 CLI 的 --json 同源

- **WHEN** 對同一個 workspace 分別執行 speclink validate demo --json 與 engine.dispatch(['validate', 'demo'])
- **THEN** dispatch 解析出的物件與 CLI 的 stdout 經 JSON 解析後的值相等

#### Scenario: 輸出不帶色碼除非呼叫端要求

- **WHEN** 呼叫端以不上色的參數取得 list 的人眼輸出
- **THEN** 回傳的文字不含任何 ANSI 色碼，內容與 speclink list --no-color 的 stdout 相同

#### Scenario: 輸出的定義不直接印出

- **WHEN** 在沒有終端機的程序裡取得任一動詞的輸出
- **THEN** 該程序的 stdout 與 stderr 沒有被寫入任何內容，輸出以回傳值交給呼叫端

#### Scenario: 兩種模式同一份輸出

- **WHEN** 對語意相同的內容分別以本機模式與遠端模式執行 speclink discuss list
- **THEN** 兩者的 stdout 逐位元一致

<!-- @trace
source: shared-verb-output
updated: 2026-11-11T14:07:12+08:00
-->

---
### Requirement: 引擎命令有穩定的名稱與可序列化的參數

每一種引擎命令 SHALL 有一個固定的名稱：小寫、以連字號分隔，由命令的種類決定，不隨參數改變（例如建立變更是 `new-change`、封存是 `archive`、新增討論輪是 `discuss-add-round`、流程設定的編輯是 `workflow-config-edit`）。兩種不同的命令 SHALL NOT 有相同的名稱。每個命令 SHALL 能把自己的參數表示成一個 JSON 物件：鍵是 camelCase 的參數名稱，值是參數的值；沒有參數的命令 SHALL 表示成空物件。名稱與參數的鍵 SHALL 是對外契約：引擎新增命令時 SHALL 同時給它名稱，否則建置失敗；既有命令的名稱或參數的鍵改變時，SHALL 有一份逐命令的對照測試失敗。這個名稱 SHALL 用在宿主的掛鉤與儲存的提交記錄；CLI 的動詞文字、人眼輸出與 `--json` SHALL 維持既有的位元級輸出，不因此改變。

#### Scenario: 名稱只由命令的種類決定

- **WHEN** 取得「建立變更 a」與「建立變更 b 並指定 schema」兩個命令的名稱
- **THEN** 兩者都是 `new-change`

#### Scenario: 參數以 camelCase 的鍵表示

- **WHEN** 取得「封存變更 demo 並帶未通過審查也放行的旗標」這個命令的參數
- **THEN** 得到一個 JSON 物件，含變更名稱 demo 與值為 true 的 `carryReview`；鍵都是 camelCase

#### Scenario: 沒有參數的命令是空物件

- **WHEN** 取得「顯示詞彙表」這個命令的參數
- **THEN** 得到空的 JSON 物件

#### Scenario: 每一種命令都在對照裡

- **WHEN** 執行逐命令的對照測試
- **THEN** 對照的筆數等於引擎命令的種類數，每一筆的名稱都不重複

#### Scenario: 寫入命令的提交記錄用同一個名稱

- **WHEN** 經儲存接口執行驗證的蓋章命令成功
- **THEN** 儲存收到的提交記錄命令欄位是 `verify-stamp`

#### Scenario: CLI 的輸出不變

- **WHEN** 這個變更前後對同一個專案執行 `speclink list --json` 與 `speclink status`
- **THEN** stdout、stderr 與 exit code 逐位元相同

<!-- @trace
source: host-kit-agent-door
updated: 2026-11-12T09:48:03+08:00
-->

---
### Requirement: 蓋章事件帶 commit 與流程設定變動的事件

審查蓋章與驗證蓋章成功時回報的領域事件（`review-stamped`、`verify-stamped`）SHALL 在這次蓋章有記下 commit 時多帶一個 `commit` 欄位，值 SHALL 與寫進變更 metadata 的 commit 相同；這次蓋章沒有記下 commit 時 SHALL NOT 帶這個欄位，事件的內容 SHALL 與引入本需求之前相同（只有變更名稱）。事件的種類名、主體識別與時間戳 SHALL 不變。

流程設定的寫入命令（單項編輯與整份取代）真的寫入時，命令層 SHALL 回報一筆領域事件，種類名 `workflow-config-changed`，內容 SHALL 含 `keys`：這次寫入變動的鍵，字串陣列，順序與寫入命令結果裡「變動的鍵」相同。只有排版或註解改變而沒有任何鍵的值改變時，`keys` SHALL 是空陣列，事件仍 SHALL 回報。命令沒有寫入時——新內容與現有內容逐位元相同、帶 dry-run、新內容被拒絕、被執行前掛鉤拒絕——SHALL NOT 回報這筆事件。事件 SHALL NOT 含設定的值或全文。

這兩項事件內容 SHALL 經既有的路徑送達：與寫入在同一次提交交給儲存、交給提交後掛鉤。推送給用戶端的訊息 SHALL 維持只指出哪個資源變了：蓋章事件照舊歸到該變更；`workflow-config-changed` SHALL 以 unknown 類別發出，用戶端據此重新讀取全部。推送的訊息 SHALL NOT 含 `commit` 或 `keys`。動詞的 stdout、stderr、`--json` 輸出與 exit code SHALL 不因本需求改變。

#### Scenario: 帶 commit 的蓋章事件

- **WHEN** 以記下 commit `0123456789abcdef0123456789abcdef01234567` 的蓋章請求對變更 demo 完成審查蓋章
- **THEN** 回報一筆 `review-stamped` 事件，內容含變更名稱 demo 與 `commit: "0123456789abcdef0123456789abcdef01234567"`；變更 metadata 記下的 commit 是同一個值

#### Scenario: 沒有 commit 的蓋章事件維持原樣

- **WHEN** 蓋章的請求沒有帶 commit，對變更 demo 完成驗證蓋章
- **THEN** 回報一筆 `verify-stamped` 事件，內容只有變更名稱，沒有 `commit` 這個欄位

#### Scenario: 改一個政策鍵回報變動的鍵

- **WHEN** 流程設定的 tdd 目前是 false，執行把 tdd 設成 true 的寫入命令
- **THEN** 回報一筆 `workflow-config-changed` 事件，`keys` 是 `["tdd"]`；事件不含 true 或設定的其他內容

##### Example: 各種寫入對應的事件

| 寫入 | 是否真的寫入 | 事件 | `keys` |
| --- | --- | --- | --- |
| tdd 由 false 改成 true | 是 | 一筆 `workflow-config-changed` | `["tdd"]` |
| 整份取代，同時改了 locale 與 context | 是 | 一筆 | `["locale", "context"]` |
| 整份取代，只改了註解 | 是 | 一筆 | `[]` |
| tdd 設成它現在的值 | 否 | 沒有 | — |
| 帶 dry-run 的任何寫入 | 否 | 沒有 | — |
| locale 設成不合法的值 | 否（被拒絕） | 沒有 | — |

#### Scenario: 宿主在提交與提交後掛鉤收到事件

- **WHEN** 經宿主套件執行把 audit 設成 true 的流程設定寫入，宿主的儲存記下 commit 函式收到的事件，提交後掛鉤也記下它收到的事件
- **THEN** 兩邊都有一筆 `workflow-config-changed`，`keys` 是 `["audit"]`

#### Scenario: 推送的訊息不帶內容

- **WHEN** 訂閱者連上事件串流後，另一個請求完成一次帶 commit 的蓋章與一次流程設定的寫入
- **THEN** 訂閱者收到兩筆 invalidation：第一筆 scope 為 change、resourceId 為變更名稱；第二筆 scope 為 unknown；兩筆都沒有 `commit` 或 `keys`

<!-- @trace
source: event-payloads-and-push-url
updated: 2026-11-19T10:40:03+08:00
-->

---
### Requirement: 引擎提供全部命令名稱的清單

引擎 SHALL 提供一份命令名稱的清單：每一種引擎命令的名稱在清單裡正好出現一次，清單 SHALL NOT 含任何不是引擎命令名稱的字串。清單裡的名稱 SHALL 與「引擎命令有穩定的名稱與可序列化的參數」規定的名稱逐字相同。引擎的測試 SHALL 釘住這個對應：新增一種命令而清單沒有它的名稱、或清單多出一個沒有對應命令的名稱時，測試 SHALL 失敗。這份清單 SHALL NOT 帶命令的其他性質（例如會不會寫入）。

#### Scenario: 清單與命令的種類一一對應

- **WHEN** 把清單裡的名稱與每一種引擎命令的名稱各自排序後比較
- **THEN** 兩者逐項相同；目前是 54 個名稱，含 `new-change`、`claim-release`、`discuss-add-round` 與 `workflow-config-edit`

#### Scenario: 清單沒有重複的名稱

- **WHEN** 檢視清單
- **THEN** 沒有任何名稱出現兩次

#### Scenario: 清單漏掉一個命令時測試失敗

- **WHEN** 引擎多了一種命令，而清單沒有加上它的名稱
- **THEN** 引擎的測試失敗，失敗訊息點名缺少的名稱

<!-- @trace
source: sdk-command-names-and-transfer-reasons
updated: 2026-11-20T15:39:51+08:00
-->

---
### Requirement: 一次提交的事件涵蓋它寫到的每個變更與討論

一個變更型動詞成功時，它寫入或刪除了哪些進行中的變更與進行中的討論的文件，命令層回報的事件 SHALL 就指到哪些變更與討論：對每一個被寫到的變更，SHALL 至少有一筆主體為該 change 名的事件；對每一個被寫到的討論，SHALL 至少有一筆主體為該 discussion slug 的事件。一筆事件 SHALL 只有一個主體。命令原本的事件 SHALL 排在前面，為其他資源新增的事件 SHALL 排在後面。事件 SHALL 只為真的發生的寫入回報：某個資源的文件這次沒有被改寫時，SHALL NOT 為它回報事件。事件 SHALL NOT 帶文件的內容或欄位的值。

順便寫到其他資源的動詞與它們多回報的事件 SHALL 是：

| 動詞與情況 | 多回報的事件 | 主體與附帶的名稱 |
| --- | --- | --- |
| new change 帶 `--from-discussion` | discussion-promoted | 討論 slug；附帶新 change 名 |
| archive，來源討論被連帶封存 | 每份討論一筆 discussion-archived | 討論 slug |
| discuss conclude，討論在同一次執行被順手封存 | discussion-archived | 討論 slug |
| discard，來源討論被解開 | 每份討論一筆 discussion-unlinked | 討論 slug；附帶被廢棄的 change 名 |
| discuss conclude，已反映的變更新記上待重新反映 | 每個變更一筆 change-provenance-changed | change 名 |
| discuss link，討論第一次被寫進變更的來源 | change-provenance-changed | change 名 |
| discuss seal，變更的待重新反映被清掉 | change-provenance-changed | change 名 |

`discussion-unlinked` 與 `change-provenance-changed` SHALL 是新的事件種類名。這條規則 SHALL 只管進行中的變更與討論；已封存的文件、正式規格、流程設定、詞彙表與看板順序的寫入 SHALL 維持既有的事件。範圍的匯入改的是整個範圍，SHALL 維持只回報它自己的一筆事件。這條規則 SHALL 由一個涵蓋每一種變更型命令的自動化檢查守住：新增一種變更型命令而沒有納入檢查時，檢查 SHALL 失敗。這些動詞的人眼輸出與 `--json` 輸出 SHALL 維持既有的位元級輸出。

#### Scenario: 廢棄變更時解開的討論有自己的事件

- **WHEN** change add-two 由討論 two 轉出，經引擎命令層廢棄 add-two，討論 two 因此被解開
- **THEN** 執行結果依序附帶 change-discarded（主體為 add-two）與 discussion-unlinked（主體為 two，並帶 change 名 add-two）

#### Scenario: 重新結論只為新記上標記的變更回報

- **WHEN** 討論 two 的結論已反映到 change add-two，經引擎命令層對 two 重新結論兩次
- **THEN** 第一次的執行結果附帶 discussion-concluded 與一筆 change-provenance-changed（主體為 add-two）；第二次 add-two 已經帶著標記、沒有被改寫，執行結果只有 discussion-concluded

#### Scenario: 順手封存的結論回報封存事件

- **WHEN** 討論 two 轉出的變更都已封存，經引擎命令層對 two 寫入結論，討論在同一次執行被封存
- **THEN** 執行結果依序附帶 discussion-concluded 與 discussion-archived，主體都是 two

#### Scenario: link 與 seal 只在改到變更時多回報

- **WHEN** 依序執行：把討論 two 連結到 change add-three（第一次）；再連結一次；對帶著待重新反映標記的 add-two 執行 seal；對沒有標記的 add-two 再執行一次 seal
- **THEN** 四次執行的事件依序是：discussion-linked 與 change-provenance-changed（主體為 add-three）；只有 discussion-linked；discussion-sealed 與 change-provenance-changed（主體為 add-two）；只有 discussion-sealed

##### Example: 各種情況的事件

| 執行 | 事件（依序） |
| --- | --- |
| `new change add-two --from-discussion two` | change-created(add-two)、discussion-promoted(two, add-two) |
| `new change solo` | change-created(solo) |
| `archive add-two`，討論 two 還有別的變更在途 | change-archived(add-two) |
| `archive add-two`，討論 two 被連帶封存 | change-archived(add-two)、discussion-archived(two) |
| `discard add-two`，沒有來源討論 | change-discarded(add-two) |
| `discuss promote two --name add-two` | discussion-promoted(two, add-two)、change-created(add-two) |

#### Scenario: 沒有順便寫到其他資源時事件不變

- **WHEN** 經引擎命令層建立沒有來源討論的 change solo，並廢棄一個沒有來源討論的 change
- **THEN** 兩次執行各只有一筆事件（change-created、change-discarded），與這條需求之前相同

#### Scenario: 輸出不變

- **WHEN** 比對這條需求前後 `speclink discard add-two`、`speclink archive add-two` 與 `speclink discuss conclude two --stdin` 的人眼輸出與 `--json` 輸出
- **THEN** 每一個輸出逐位元相同

<!-- @trace
source: cross-resource-events-and-event-names
updated: 2026-11-23T21:04:06+08:00
-->

---
### Requirement: 引擎提供全部事件名稱的清單

引擎 SHALL 提供一份清單，列出每一種領域事件的種類名，每個名稱正好一次；命令層回報的每一筆事件的種類名 SHALL 在這份清單裡。清單裡名稱的順序 SHALL NOT 是契約的一部分。清單 SHALL 與事件種類的定義保持一致：新增一種事件而沒有把名稱加進清單時，自動化檢查 SHALL 失敗。清單 SHALL NOT 帶事件的其他性質。

#### Scenario: 清單涵蓋每一種事件

- **WHEN** 取得引擎的事件名稱清單
- **THEN** 它含 37 個不重複的名稱，包括 `change-created`、`task-completed`、`review-stamped`、`discussion-promoted`、`workflow-config-changed`、`discussion-unlinked` 與 `change-provenance-changed`

#### Scenario: 回報的事件名稱都在清單裡

- **WHEN** 依序執行建立變更、勾選任務、從討論轉出變更、廢棄變更，收集每次執行回報的事件種類名
- **THEN** 每一個名稱都在清單裡

<!-- @trace
source: cross-resource-events-and-event-names
updated: 2026-11-23T21:04:06+08:00
-->