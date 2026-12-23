# change-plan Specification

## Purpose

change 層的執行順序：以看板排序鍵與建立日期為基底、以宣告依賴與 delta capability 重疊做拓樸修正，算出波次（同波可並行）與每個 change 的阻擋清單；涵蓋 `plan` 查詢動詞、`change depends` 寫入動詞、rank 移動的依賴檢查，以及 apply 與 archive 技能消費 plan 的規定。看板卡片 rank 的持久化屬 board-card-order，任務層並行不在此範圍。

## Requirements

### Requirement: 執行順序的基底與拓樸修正

引擎 SHALL 對所有未封存的 change 算出一個全序的配置順序與波次。基底順序 SHALL 依三鍵排列：(1) 階段——已就緒（任務全勾且總數大於零）在前、進行中（有 started_at 或任一已勾任務）次之、提案中最後；(2) 同階段內有 board_rank 者排前、以位元組字典序升冪，缺 board_rank 者排後、彼此依「被依賴數多者在前 → task 總數少者在前（無 tasks.md 或其中沒有任何 task 者殿後）→ created 升冪、缺 created 者殿後」；(3) 同值以 change 名字典序決斷。被依賴數 SHALL 為作用中且可配置的 change 中 depends_on 含該 change 者的個數（同名去重）。拓樸修正 SHALL 沿基底順序反覆配置「所有作用中宣告前置皆已配置」的第一個 change；宣告前置 SHALL 只計 depends_on 中仍未封存且 metadata 可解析的名稱，指到不存在、已封存或 metadata 壞掉（列入 skipped）的名稱 SHALL 視為已滿足。change 的波次 SHALL 為 1 加上其作用中宣告前置的最大波次；無前置者 SHALL 為第 1 波。delta 重疊 SHALL NOT 推後波次、SHALL NOT 構成有向邊、SHALL NOT 進入 blockedBy。requirement 級重疊 SHALL 自 delta 內文判定：同一 capability 下同一個 requirement 名，兩個 change 各以 ADDED／MODIFIED／REMOVED／RENAMED（FROM 與 TO 皆計，輸出皆記為 RENAMED）之一動到。每一方對該名稱的角色 SHALL 為下列之一：MODIFIED 為「修改」（封存前後該名稱都在）；REMOVED 與 RENAMED 的 FROM 端為「拿走」（封存前在、封存後不在）；ADDED 與 RENAMED 的 TO 端為「帶進」（封存前不在、封存後在）。角色的先後 SHALL 依該名稱此刻是否在正式規格（該 capability 的 canonical spec）中：在時為「修改 → 拿走 → 帶進」，不在時（含該 capability 尚無正式規格）為「帶進 → 修改 → 拿走」。雙方角色不同時為重疊，角色在後者「等」角色在前者，角色在前者 SHALL 先封存（不論基底順序）；雙方皆為「修改」時為重疊、先後照封存序；雙方皆為「拿走」或皆為「帶進」時 SHALL 標為衝突（conflict 為 true）。archiveAfter SHALL 以一對 change 整體判定：任一同名 requirement 上我方等對方時，對方 SHALL 列入我方 archiveAfter；否則任一同名 requirement 上對方等我方時 SHALL NOT 列；否則有雙方皆為「修改」的同名 requirement 且對方在封存序中在前時才列。封存序 SHALL 為配置順序經「等」修正的全序：沿配置順序反覆取出「它等的 change 皆已取出」的第一個 change；互等而取不出時取配置最前者。衝突 SHALL NOT 使任一方列入 archiveAfter，也 SHALL NOT 改變其餘同名 requirement 的先後；兩個方向都有「等」時雙方 SHALL 互列（封存互卡，須調整拆分）。delta 讀不到或空白 SHALL 視為零觸碰。`--strict-overlap` 時 SHALL 退回本變更前的規則：delta capability 重疊推後波次（波次取已配置重疊者的最大波次加一）並併入 blockedBy，缺 board_rank 者 SHALL 只依 created 升冪（缺 created 殿後）排、不看被依賴數與 task 總數，使 waves、changes 順序、blockedBy、overlaps 與 next 與本變更前逐位元一致；requirementOverlap 與 archiveAfter 照常計算。壞 metadata 的 change SHALL 排除於配置與重疊判定之外並列入 skipped。

#### Scenario: 無依賴無重疊時全部同波

- **WHEN** 三個提案中 change 皆無 depends_on、delta 目錄互不重疊
- **THEN** 三者皆為第 1 波，配置順序依基底順序

#### Scenario: 宣告依賴推後波次

- **WHEN** change c 的 depends_on 含 a，a 為提案中且未封存
- **THEN** c 的波次為 a 的波次加 1，c 的 blockedBy 含 a

#### Scenario: 重疊互斥依基底順序定先後

- **WHEN** change a 與 b 皆含 specs/desktop-app/ 的 delta，各自 MODIFIED 同一個 requirement「看板與任務」，基底順序 a 在 b 前，兩者皆無 depends_on
- **THEN** a 與 b 皆為第 1 波，兩者 blockedBy 皆為空，b 的 archiveAfter 為 [a]，a 的 archiveAfter 為空，雙方 requirementOverlap 各含對方且 conflict 為 false

#### Scenario: 指向已封存的依賴視為滿足

- **WHEN** change c 的 depends_on 含已封存的 old-change，其餘無前置
- **THEN** c 為第 1 波，blockedBy 為空，dependsOn 仍原文列出 old-change

#### Scenario: 已開工者排在未開工者之前

- **WHEN** change a 為進行中、b 為提案中，兩者 MODIFIED 同一個 requirement 且 b 的 created 早於 a
- **THEN** a 配置在 b 之前，b 的 archiveAfter 為 [a]，兩者同為第 1 波

#### Scenario: 同 capability 不同 requirement 不算重疊

- **WHEN** change a 與 b 皆含 specs/desktop-app/ 的 delta，a MODIFIED「Run rewind point」、b MODIFIED「Conversation pin」
- **THEN** 兩者同為第 1 波，requirementOverlap 與 archiveAfter 皆為空

#### Scenario: ADDED 先於動到同名的 MODIFIED

- **WHEN** change a ADDED requirement「匯出」、change b MODIFIED requirement「匯出」，基底順序 b 在 a 前
- **THEN** b 的 archiveAfter 為 [a]，a 的 archiveAfter 為空，兩者同波

#### Scenario: 兩個 ADDED 同名標衝突

- **WHEN** change a 與 b 皆 ADDED 同一 capability 的 requirement「匯出」
- **THEN** 雙方 requirementOverlap 各含對方且 conflict 為 true，雙方 archiveAfter 皆為空

#### Scenario: strict-overlap 退回目錄級推波

- **WHEN** change a 與 b 皆含 specs/desktop-app/ 的 delta 但動到不同 requirement，執行 speclink plan --strict-overlap --json
- **THEN** a 為第 1 波、b 為第 2 波，b 的 blockedBy 為 [a]，與本變更前的輸出一致

#### Scenario: strict-overlap 下缺 rank 者只依 created

- **WHEN** 提案中 a（12 個 task、created 2026-09-01）與 b（5 個 task、created 2026-09-02）皆無 rank 且共用 desktop-app 的 delta，執行 speclink plan --strict-overlap --json
- **THEN** a 為第 1 波、b 為第 2 波且 blockedBy 為 [a]；不帶旗標時 b 配置在 a 前、兩者同為第 1 波

#### Scenario: 帶進名稱的方向優先於基底序

- **WHEN** aa ADDED「R1」並 MODIFIED「R2」，bb MODIFIED「R1」與「R2」，bb 的 created 較早而配置在前
- **THEN** bb 的 archiveAfter 為 [aa]，aa 的 archiveAfter 為空，雙方 requirementOverlap 各含兩項

#### Scenario: 三個 change 的封存順序不繞環

- **WHEN** 提案中 a（3 個 task）MODIFIED「R」「S」、b（10 個 task）MODIFIED「S」「T」、c（20 個 task）ADDED「R」並 MODIFIED「T」，三者皆無 rank、created 相同，配置順序為 a、b、c
- **THEN** a 的 archiveAfter 為 [b, c]、b 的為空、c 的為 [b]（封存序 b、c、a），不形成 a 等 c、c 等 b、b 等 a 的環

#### Scenario: 衝突不改變另一個同名 requirement 的先後

- **WHEN** a 與 b 都 ADDED「R1」、都 MODIFIED「R2」，a 的 created 較早而配置在前
- **THEN** 雙方 requirementOverlap 對「R1」的一項 conflict 為 true，b 的 archiveAfter 為 [a]、a 的為空

#### Scenario: 改名成同名與新增同名標衝突

- **WHEN** a 以 RENAMED 把「舊名」改成「匯出」，b ADDED「匯出」
- **THEN** 雙方 requirementOverlap 各含對方且 conflict 為 true，a 的 ownOperation 為 RENAMED，雙方 archiveAfter 皆為空；若 b 改為 MODIFIED「匯出」，則 b 的 archiveAfter 為 [a]、不論基底順序

#### Scenario: 正式規格已有的名稱先拿走再帶進

- **WHEN** 正式規格 cap 已有 requirement「X」與「Y」；c REMOVED「Y」、d ADDED「Y」，d 的 created 較早而配置在前；e 以 RENAMED 把「X」改成「Z」、f ADDED「X」，f 的 created 較早而配置在前
- **THEN** d 的 archiveAfter 為 [c]、c 的為空；f 的 archiveAfter 為 [e]、e 的為空；四者的 requirementOverlap 皆無 conflict

#### Scenario: 修改者先於拿走者

- **WHEN** 正式規格 cap 已有 requirement「X」；a REMOVED「X」、b MODIFIED「X」，a 的 created 較早而配置在前
- **THEN** a 的 archiveAfter 為 [b]、b 的為空

#### Scenario: 兩個拿走同名標衝突

- **WHEN** 正式規格 cap 已有 requirement「X」；a REMOVED「X」、b 以 RENAMED 把「X」改成「W」
- **THEN** 雙方 requirementOverlap 對「X」的一項 conflict 為 true，雙方 archiveAfter 皆為空

#### Scenario: 沒有任何 task 的 tasks.md 與沒有 tasks.md 同樣殿後

- **WHEN** 提案中 empty（created 2026-08-01，tasks.md 只有標題「## 1. 準備」）與 some（created 2026-09-01，3 個 task）皆無 rank、無人依賴
- **THEN** 基底順序為 some、empty，next 為 some

#### Scenario: 缺 rank 者依被依賴數與 task 數排

- **WHEN** 提案中 x、y、z 皆無 rank，x 被 2 個 change 依賴、y 與 z 無人依賴，y 有 12 個 task、z 有 5 個 task
- **THEN** 基底順序為 x、z、y

##### Example: 五個 change 的基底順序與波次

| change | 階段 | board_rank | created | depends_on | delta 觸碰 | 基底序 | 波次 | blockedBy | archiveAfter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| r1 | 已就緒 | 無 | 2026-09-01 | 無 | tray-status-menu MODIFIED「列首波次」 | 1 | 1 | 無 | 無 |
| p2 | 進行中 | n | 2026-09-03 | 無 | desktop-app MODIFIED「看板與任務」 | 2 | 1 | 無 | 無 |
| n5 | 提案中 | f | 2026-09-02 | 無 | archive-skill ADDED「候選清單」 | 3 | 1 | 無 | 無 |
| n3 | 提案中 | 無 | 2026-09-10 | 無 | desktop-app MODIFIED「看板與任務」 | 4 | 1 | 無 | p2 |
| n4 | 提案中 | 無 | 2026-09-12 | n3 | discuss-skill MODIFIED「輪次」 | 5 | 2 | n3 | 無 |

- **GIVEN** 上表五個未封存 change
- **WHEN** 引擎計算 plan
- **THEN** waves 為 [[r1, p2, n5, n3], [n4]]，next 為 n5（第一個提案中且 blockedBy 為空者），n3 的 archiveAfter 為 [p2]


<!-- @trace
source: plan-requirement-overlap
updated: 2026-09-24T22:20:29+08:00
-->

---
### Requirement: plan 動詞輸出波次與阻擋清單

`speclink plan [--strict-overlap]` SHALL 為唯讀查詢。`--json` 時 stdout SHALL 為單一 JSON 物件：`waves`（陣列，每項含 `index` 整數與 `changes` 字串陣列，陣列內為該波配置順序）、`changes`（陣列，依整體配置順序，每項含 `name` 字串、`wave` 整數、`stage` 字串三值 proposed／in-progress／ready、`dependsOn` 字串陣列、`overlaps` 陣列（目錄級，每項 `change` 字串與 `capabilities` 字串陣列升冪，原樣保留）、`blockedBy` 字串陣列（只含作用中宣告前置；`--strict-overlap` 時另含配置在前的目錄級重疊者）、`ready` 布林、`requirementOverlap` 陣列（每項 `change`、`capability`、`requirement` 字串、`ownOperation` 與 `otherOperation` 字串四值 ADDED／MODIFIED／REMOVED／RENAMED、`conflict` 布林；依對方配置順序、同一對方依 capability 再依 requirement 升冪）、`archiveAfter` 字串陣列（依配置順序））、`next`（字串或 null）、`skipped`（陣列，每項 `change` 與 `reason` 字串，空時為 `[]`）、`unpromotedCuts`（陣列，每項含 `discussion`、`cut`、`title` 字串與 `changes`、`unpromoted` 字串陣列；列出條件、順序與欄位語意依「plan 列出討論結論中尚未轉出的刀」，空時為 `[]`）。人眼輸出 SHALL 逐波印 `Wave N` 標題（同波兩個以上附 `(parallel)`）、每個 change 一行含名稱與階段，尾註依序為有阻擋時的 `blocked by: …`、有封存順序時的 `archive after: …`、有衝突時的 `conflicts with: …`，各自空時不印；有尚未轉出的刀時 SHALL 於 `next:` 行之前印 `Unpromoted cuts` 段（格式依「plan 列出討論結論中尚未轉出的刀」），沒有時 SHALL NOT 印、其餘輸出位元級不變；末行 `next: <name>` 或 `next: none`；`--no-color` 下 SHALL 無 ANSI 序列。無作用中 change 時 `waves` 與 `changes` SHALL 為空陣列、`next` 為 null，`unpromotedCuts` 照常列出。depends_on 成環時 SHALL 以非零 exit code 結束，stderr 為 `dependency cycle: <a> -> <b> -> … -> <a>`，stdout SHALL 為空。在主 checkout 且 worktree 政策開啟時，plan 的階段判定 SHALL 讀取各 worktree 內的開工標記與任務進度，與 list 動詞同一聚合面。remote 模式下的臂 SHALL 依 verb-contract「模式分岔的單點宣告」對 plan 的歸屬決定；`--strict-overlap` 在 remote 模式 SHALL 同樣可用：CLI SHALL 把旗標送到 Server、由 Server 算出結果，人眼輸出與 `--json` 輸出 SHALL 與本機模式同形（verb-contract「動詞人眼輸出的兩模式同形」的同形範圍含 plan 的 `--strict-overlap`），SHALL NOT 讀取本機的規格資料夾。Server 的回應沒有表明它套用了這個旗標時（不認得旗標的舊版 Server），CLI SHALL 以非零 exit code 結束，stdout SHALL 為空，stderr SHALL 含 `this server does not support plan --strict-overlap`，SHALL NOT 把一般的計畫當成嚴格重疊的結果印出。

#### Scenario: JSON 輸出形狀

- **WHEN** 於含兩個提案中 change 的 fs 專案執行 speclink plan --json
- **THEN** stdout 為含 waves、changes、next、skipped、unpromotedCuts 五鍵的物件，changes 每項含 name、wave、stage、dependsOn、overlaps、blockedBy、ready、requirementOverlap、archiveAfter 九鍵，exit code 為 0

#### Scenario: 人眼輸出與 --no-color

- **WHEN** 執行 speclink plan --no-color
- **THEN** stdout 含 `Wave 1` 行與 `next:` 行，不含 ANSI 序列，exit code 為 0

#### Scenario: 依賴成環

- **WHEN** change a 的 depends_on 含 b、b 的 depends_on 含 a，執行 speclink plan --json
- **THEN** exit code 非零，stderr 含 `dependency cycle: a -> b -> a`，stdout 為空

#### Scenario: 壞 metadata 列入 skipped

- **WHEN** 某 change 的 .meta.yaml 無法解析，執行 speclink plan --json
- **THEN** 該 change 不在 waves 與 changes 內，skipped 含其名稱與原因，其餘 change 照常配置，exit code 為 0

#### Scenario: 人眼輸出的封存順序與衝突尾註

- **WHEN** b 的 archiveAfter 為 [a]、c 與 d 互為 ADDED 同名衝突，執行 speclink plan --no-color
- **THEN** b 的行尾含 `archive after: a`，c 的行尾含 `conflicts with: d`，兩者行內皆不含 `blocked by:`

##### Example: 一個 change 三種尾註的順序

- **GIVEN** e 的 depends_on 含 a、與 b MODIFIED 同一 requirement、與 c ADDED 同名 requirement
- **WHEN** 執行 speclink plan --no-color
- **THEN** e 那一行去掉行首縮排後為 `• e [proposed] — blocked by: a — archive after: b — conflicts with: c`（行首的 `• <名稱> [<階段>]` 沿用既有形狀，本變更只追加尾註）

#### Scenario: remote 模式的 --strict-overlap 由 Server 算出

- **WHEN** Server 上有兩個提案中的變更 add-a 與 add-b，兩者的 delta 動到同一個 capability 的不同 requirement，於 remote 模式執行 speclink plan --strict-overlap --json
- **THEN** exit code 為 0；stdout 的 JSON 裡 add-b 在第 2 波、`blockedBy` 為 `["add-a"]`；過程只向 Server 查詢，沒有讀取本機的規格資料夾

#### Scenario: 舊版 Server 不認得 --strict-overlap

- **WHEN** 於 remote 模式分別執行 speclink plan --strict-overlap 與加 --json 的同一指令，Server 回的是一般的計畫、沒有表明套用了旗標
- **THEN** 兩者 exit code 都非零，stdout 為空，stderr 含 `this server does not support plan --strict-overlap`


<!-- @trace
source: fix-stale-spec-claims
updated: 2026-11-19T17:02:52+08:00
-->

---
### Requirement: change depends 動詞寫入宣告依賴

`speclink change depends <name> --on <other>... [--remove] [--json]` SHALL 把前置寫進該 change 的 `.meta.yaml` 頂層 `depends_on` 欄位（逗號清單，以 `, ` 串接），其餘位元組逐字保留、每行沿用自身行尾。守門 SHALL 依序：`<name>` 非作用中 change 即錯；非 `--remove` 時任一 `<other>` 已封存或不存在即錯（訊息分辨兩者），`--remove` 時 SHALL 允許移除指向已封存或不存在名稱的殘留項、只拒絕不合法名稱（空白、含路徑分隔符或 `..`）；`<other>` 等於 `<name>` 即錯；非 `--remove` 時加邊後若有經過 `<name>` 的環即錯並印環（自 `<name>` 起讀），別處既有的環 SHALL NOT 阻擋、由 plan 回報。作用中 change 的判定 SHALL 以 change 名逐字比對，SHALL NOT 依賴檔案系統的存在探針（大小寫不分的檔案系統、`archive` 目錄與空字串皆不得放行）。任一守門失敗 SHALL 以非零 exit code 結束且零寫入。多個 `--on` SHALL 於單次寫入完成；加已存在或移除不存在的邊 SHALL 不改檔且成功。`--remove` 後清單為空時 SHALL 整行移除。成功時 stdout SHALL 為一行 `✓ <name> depends on: …`（`--remove` 時 `✓ <name> no longer depends on: …`）；`--json` 時 stdout SHALL 為 `{ "change": string, "dependsOn": string[] }`（寫入後的完整清單）。壞 metadata 的 `<name>` SHALL 拒絕寫入。在主 checkout 且 worktree 政策開啟時，`<name>` 已映射到 worktree 者 SHALL 以該 worktree 副本為準——守門、成環檢查與寫入皆作用於副本，與 plan 同一聚合面；無映射時作用於 CLI 所在 checkout。remote 模式下的臂 SHALL 依 verb-contract「模式分岔的單點宣告」對 change 的歸屬決定。

#### Scenario: 寫入單一前置

- **WHEN** 對無 depends_on 的 change c 執行 speclink change depends c --on a（a 為作用中）
- **THEN** c 的 .meta.yaml 多一行 `depends_on: a`，其餘行逐位元不變，stdout 為 `✓ c depends on: a`，exit code 為 0

#### Scenario: 追加與移除

- **WHEN** c 已有 `depends_on: a`，依序執行 --on b 再 --on a --remove
- **THEN** 第一次後該行為 `depends_on: a, b`，第二次後為 `depends_on: b`，兩次 exit code 皆為 0

#### Scenario: 移除至空即整行移除

- **WHEN** c 只有 `depends_on: a`，執行 speclink change depends c --on a --remove
- **THEN** c 的 .meta.yaml 不再含 depends_on 行，其餘行逐位元不變

#### Scenario: 守門拒絕零寫入

- **WHEN** 分別執行 --on 指向自己、指向不存在的名稱、指向已封存的名稱，以及會成環的邊
- **THEN** 四次皆 exit code 非零、stderr 說明原因，.meta.yaml 逐位元不變

#### Scenario: 移除指向已封存名稱的殘留項

- **WHEN** c 有 `depends_on: old, ghost`，old 已封存、ghost 不存在，依序執行 speclink change depends c --on old --remove 再 --on ghost --remove
- **THEN** 兩次 exit code 皆為 0，第一次後該行為 `depends_on: ghost`，第二次後整行移除；再執行 --on old（不帶 --remove）仍以 exit code 非零拒絕且零寫入

#### Scenario: 名稱逐字比對

- **WHEN** 作用中 change 為 add-auth 與 c，分別執行 speclink change depends c --on Add-Auth、--on 空字串、--on archive
- **THEN** 三次皆 exit code 非零、stderr 說明沒有該名稱的作用中 change，c 的 .meta.yaml 逐位元不變

#### Scenario: 目標 change 在 worktree 內時寫入副本

- **WHEN** 主 checkout 且 worktree 政策開啟，add-dark-mode 已映射到 worktree，執行 speclink change depends add-dark-mode --on add-auth
- **THEN** worktree 副本的 .meta.yaml 多一行 `depends_on: add-auth`，主副本不變，隨後 speclink plan --json 的 add-dark-mode 之 dependsOn 與 blockedBy 皆含 add-auth

#### Scenario: CRLF meta 檔保留行尾

- **WHEN** c 的 .meta.yaml 以 CRLF 換行，執行 speclink change depends c --on a
- **THEN** 新增的 depends_on 行以 CRLF 結尾，既有各行的位元組不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: rank 移動的依賴檢查

引擎 SHALL 提供 rank 移動檢查：給定 change 名與擬寫入的 board_rank，以新 rank 重算同階段的基底順序，若任一作用中宣告前置會排在該 change 之後、或任一宣告依賴它的 change 會排在它之前，SHALL 回拒絕結果並列出兩組名稱；僅因 delta 重疊而須依序的 change SHALL NOT 構成拒絕理由。檢查 SHALL 不寫入任何檔案。

#### Scenario: 拖到宣告前置之前被拒

- **WHEN** c 的 depends_on 含 a，兩者同為提案中，擬把 c 的 rank 改為排在 a 之前
- **THEN** 檢查回拒絕，must_follow 含 a

#### Scenario: 重疊夥伴翻轉允許

- **WHEN** a 與 b 只因 delta 重疊而依序、無宣告依賴，擬把 b 的 rank 改為排在 a 之前
- **THEN** 檢查通過


<!-- @trace
source: add-change-plan-engine
updated: 2026-09-16T09:24:26+08:00
-->

---
### Requirement: apply 技能以 plan 挑選與守門

內嵌 apply 技能（事實來源 crates/engine/speclink-core/assets/skills/apply.md，apply-with-worktree 與其同源）SHALL 於選擇 change 的第一步規定：先執行 `speclink plan --json`；未指名時 SHALL 取 `next`，`next` 為 null 時 SHALL 列出每個 change 的 blockedBy 並停止；指名時 SHALL 讀該 change 的 blockedBy，非空時 SHALL 印出前置清單並停止、SHALL NOT 執行 review prepare 與 in-progress add；指名的 change 不在 plan 內時沿既有錯誤處理。技能檔 SHALL NOT 再以「只有一個 change 就自動選」繞過 plan。

#### Scenario: 技能檔含 plan 守門指示

- **WHEN** 技能再生後讀取 speclink-apply 與 speclink-apply-with-worktree 的 SKILL.md
- **THEN** 兩者皆含執行 `speclink plan --json`、取 next、blockedBy 非空即停止的指示


<!-- @trace
source: add-change-plan-engine
updated: 2026-09-16T09:24:26+08:00
-->

---
### Requirement: archive 技能以 plan 建議封存順序

內嵌 archive 技能（事實來源 crates/engine/speclink-core/assets/skills/archive.md）SHALL 於封存前規定：執行 `speclink plan --json`，目標 change 的 `archiveAfter` 非空時提醒使用者「plan 建議先封存 <archiveAfter 的名稱>；它們封存後，重讀本 change 對同名 requirement 的 MODIFIED／REMOVED／RENAMED 區塊、對照正式規格重寫（走 ingest）再封存」，並列出 `requirementOverlap` 中對應的 capability 與 requirement 名；`requirementOverlap` 有 `conflict` 為 true 者時 SHALL 提醒「與 <change> 都新增（或改名成）同名的 requirement <名稱>，或都移除（或改名掉）它；後封存的那一個會封存失敗（名字重複，或名字已不存在），先改掉其中一邊」；`blockedBy` 非空時 SHALL 另提「宣告前置 <名稱> 尚未封存」。三者皆為建議，SHALL NOT 阻擋封存，SHALL NOT 依賴引擎新增守門，SHALL NOT 寫「跑 drift 即可」（drift 只查 requirement 名存在，抓不到內文被覆蓋）。技能 SHALL 同時記下 `archiveAfter` 含目標 change 的其他 change（它們排在目標之後、動到同名 requirement）；目標封存成功後 SHALL 提醒它們先重讀同名 requirement 的區塊、對照正式規格重寫（走 ingest）再封存——目標封存後 plan 不再列出它，這是最後一次點名的機會。此提醒僅提醒，SHALL NOT 單獨觸發詢問，SHALL NOT 代跑 ingest。

#### Scenario: 技能檔含封存順序建議

- **WHEN** 技能再生後讀取 speclink-archive 的 SKILL.md
- **THEN** 內文含執行 `speclink plan --json`、archiveAfter 非空時提醒先封存並於其封存後對照正式規格重寫再封存、conflict 時提醒改掉其中一邊、blockedBy 非空時提宣告前置的指示，且明載僅建議不阻擋，且不含「跑 drift 即可」的字面

#### Scenario: 封存後提醒排在後面的 change 重寫

- **WHEN** 目標 change 為 x，plan 中 y 的 archiveAfter 為 [x]，x 封存成功
- **THEN** 技能檔指示封存前記下 y，封存後提醒 y 先對照正式規格重寫（走 ingest）再封存，且不因此詢問使用者


<!-- @trace
source: plan-requirement-overlap
updated: 2026-09-24T22:20:29+08:00
-->

---
### Requirement: plan 與 change depends 的 remote 臂

remote 模式下 `speclink plan` SHALL 呼叫 server 的 GET /plan 並把回應轉回引擎的 plan 報告後以 fs 模式同一渲染輸出，人眼與 --json 的 stdout 形狀 SHALL 與 fs 模式對同一內容一致；server 回 409（成環，reason refused）時 SHALL 以非零 exit code 結束、stderr 為 server 轉發的引擎訊息 `dependency cycle: …`、stdout 為空。remote 模式下 `speclink change depends` SHALL 呼叫 POST /changes/{name}/depends，成功時 stdout 與 fs 模式同一行 `✓ …`（--json 同形），server 的 404 與守門 409 SHALL 以 server 轉發的引擎單行訊息印於 stderr、非零 exit code。兩動詞在 remote 模式 SHALL NOT 讀寫本機 store。remote 拖排的宣告依賴檢查 SHALL 以引擎的純序列檢查函式對拖放後同階段、plan 有配置的名稱序列（plan 略過的壞 meta 卡不列入，與 local 同構）與 plan 回應的 dependsOn 圖執行，只計涉及被拖卡的配對，違反時 SHALL NOT 發出 PUT /board-order、SHALL 以與 local 相同的單行訊息呈現；plan 不可得（舊 server、成環、請求失敗）時 SHALL 略過此檢查。

#### Scenario: remote plan 同形

- **WHEN** 於 remote 模式執行 speclink plan --json，server 回兩個 change 的 plan
- **THEN** stdout 的 JSON 鍵與 fs 模式一致（waves、changes、next、skipped），exit code 為 0，未讀取本機 speclink/

#### Scenario: remote 成環

- **WHEN** 於 remote 模式執行 speclink plan，server 回 HTTP 409、reason 為 refused、message 為 `dependency cycle: add-a -> add-b -> add-a`
- **THEN** exit code 非零，stderr 含 `dependency cycle: add-a -> add-b -> add-a`，stdout 為空

#### Scenario: remote 寫入前置

- **WHEN** 於 remote 模式執行 speclink change depends add-b --on add-a
- **THEN** 對 server 發出 POST /changes/add-b/depends、body `{"on":["add-a"],"remove":false}`，stdout 為 `✓ add-b depends on: add-a`

#### Scenario: remote 拖排違反依賴不發 PUT

- **WHEN** remote 分頁中 add-b 的 dependsOn 含 add-a，使用者把 add-b 拖到 add-a 之前放開
- **THEN** 桌面顯示單行錯誤 `cannot move 'add-b' there: it depends on add-a`、未發出 PUT /board-order、看板刷新回 add-a 在前


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: change rank 動詞寫入看板順序鍵

`speclink change rank <name> (--before <other> | --after <other>) [--force] [--json]` SHALL 把 `<name>` 的 `board_rank` 改寫為排在 `<other>` 之前或之後的位置，使 plan 的配置順序與看板欄內順序同步改變。`--before` 與 `--after` SHALL 互斥且必擇一。守門 SHALL 依序：`<name>` 或 `<other>` 非作用中 change、metadata 壞掉、或兩者相同即錯；兩者階段不同即錯（rank 只在同欄內有意義）；`<name>` 已有 `board_rank` 且未帶 `--force` 即錯，訊息含 `already has a board rank` 與 `--force` 字樣；以新 rank 重跑 rank 移動的依賴檢查被擋即錯並印出 must_follow／must_precede。要寫入的 change（`<name>` 或補章對象）缺 `.meta.yaml` 時即錯，訊息含該檔路徑與 `is missing`。任一守門失敗 SHALL 以非零 exit code 結束且零寫入——所有檢查皆在第一筆寫入之前。新 rank SHALL 以看板排序鍵的中點演算（小寫英文字母、位元組字典序）落在 `<other>` 與其鄰居之間，鄰居與欄序 SHALL 取看板顯示序（plan 配置順序投影到該欄，即經宣告依賴修正後的基底序）；該欄（`<name>` 除外）任一 change 缺 rank、或 rank 序與顯示序不一致時，SHALL 先依顯示序對整欄補章（`<name>` 除外），再寫 `<name>`——欄序、補章、中點與依賴檢查 SHALL 與看板拖排為同一份引擎實作（board-card-order「欄內存在缺 rank 卡時整欄補章」）；寫入順序 SHALL 為補章逐一寫入、最後寫 `<name>`，中途失敗 SHALL 停止並回報、已寫入的補章保留（部分補章的欄仍是合法順序，重跑可續行）。每次寫入 SHALL 沿 depends 動詞的文字手術規則：其餘位元組逐字保留、純量經跳脫。成功時 stdout SHALL 為一行 `✓ <name> ranked before <other>`（或 `after`）；`--json` 時 stdout SHALL 為 `{ "change": string, "anchor": string, "position": "before" | "after" }`，SHALL NOT 含 rank 值。remote 模式 SHALL 把同一個請求（錨點、前或後、是否強制）送到 server 執行：守門、欄序、補章、中點與依賴檢查 SHALL 與本機為同一份引擎實作；順序鍵 SHALL 讀自並寫入該範圍的 board resource 文件，SHALL NOT 改寫任何 change 的 .meta.yaml；一次請求的全部順序鍵（補章與 `<name>`）SHALL 在同一次提交寫入，任一守門失敗或提交失敗時 SHALL 零寫入；stdout 與 `--json` 的形狀 SHALL 與本機相同。board resource 在這次請求讀取之後被另一方改寫時 SHALL 以非零 exit code 回報版本衝突且零寫入。經儲存接口執行引擎命令的內嵌宿主（沒有本機規格檔）SHALL 適用與 remote 模式相同的規則；經儲存接口執行、不帶順序表的 plan 命令 SHALL 以同一份看板順序文件作為順序鍵來源，使排序之後的 plan 順序跟著改變。成功時命令層 SHALL 回報一筆以該 change 為主體的 change-ranked 領域事件。在主 checkout 且 worktree 政策開啟時，欄序與守門 SHALL 讀 plan 同一視角（主 checkout 的 change 名冊，映射到 worktree 者取其副本的值；worktree 分支後才在主 checkout 新建的 change 同樣在欄內），每筆寫入（補章與 `<name>`）SHALL 落在該 change 自己的副本——有映射寫其 worktree 副本、無映射寫主 checkout，與桌面卡片拖排同一路由。

#### Scenario: 無 rank 的 change 排到另一個之前

- **WHEN** 同為提案中的 a（rank: n）與 c（無 rank）之間執行 speclink change rank c --before a，欄內只有這兩個 change
- **THEN** c 的 .meta.yaml 多一行 board_rank，其值字典序小於 n，stdout 為 `✓ c ranked before a`，exit code 為 0，隨後 speclink plan --json 的 changes 順序 c 在 a 前

#### Scenario: 已有 rank 未帶 --force 被拒

- **WHEN** c 已有 board_rank，執行 speclink change rank c --after a
- **THEN** exit code 非零，stderr 含 `already has a board rank` 與 `--force`，c 的檔案逐位元不變

#### Scenario: 帶 --force 覆寫既有 rank

- **WHEN** c 已有 board_rank，執行 speclink change rank c --after a --force
- **THEN** c 的 board_rank 改為字典序大於 a 的值，exit code 為 0

#### Scenario: 跨宣告依賴被拒

- **WHEN** c 的 depends_on 含 a，執行 speclink change rank c --before a
- **THEN** exit code 非零，stderr 含 `cannot move 'c' there` 與 `it depends on a`，零寫入

#### Scenario: 缺 rank 的欄先整欄補章

- **WHEN** 提案中欄內 a、b、c 皆無 rank，基底序為 a、b、c，執行 speclink change rank c --before b
- **THEN** a 與 b 各獲得一個 rank（a 小於 b），c 的 rank 落在 a 與 b 之間，plan 的順序為 a、c、b

#### Scenario: 不同階段被拒

- **WHEN** a 為進行中、c 為提案中，執行 speclink change rank c --before a
- **THEN** exit code 非零，stderr 說明兩者不在同一欄，零寫入

#### Scenario: 缺 .meta.yaml 的 change 零寫入拒絕

- **WHEN** 提案中欄內 p1、p3 有 .meta.yaml 且皆無 rank，p2 的目錄只有 proposal.md，分別執行 speclink change rank p2 --before p1 與 speclink change rank p3 --before p1
- **THEN** 兩次皆 exit code 非零、stderr 含 `speclink/changes/p2/.meta.yaml is missing`，p1 與 p3 皆未被補章

#### Scenario: worktree 內的 change 與主 checkout 新建的錨點

- **WHEN** 主 checkout 且 worktree 政策開啟，x 已映射到 worktree、y 在 worktree 分支後才於主 checkout 新建，兩者同為提案中且皆無 rank，執行 speclink change rank y --after x
- **THEN** exit code 為 0，x 的補章寫入 x 的 worktree 副本、主 checkout 內 x 的 .meta.yaml 逐位元不變，y 的 rank 寫入主 checkout，隨後 plan 的順序 x 在 y 前；反向執行 speclink change rank x --before y 同樣成功

#### Scenario: remote 模式寫入 board resource

- **WHEN** 於 remote 模式，board resource 記有 a 的順序鍵 n、c 沒有順序鍵，兩者同為提案中且欄內只有這兩個 change，執行 speclink change rank c --before a
- **THEN** stdout 為 `✓ c ranked before a`，exit code 為 0；board resource 文件裡 c 的順序鍵字典序小於 n；c 與 a 的 .meta.yaml 逐位元不變；隨後 speclink plan --json 的 changes 順序 c 在 a 前

#### Scenario: remote 模式的 --json 形狀與本機相同

- **WHEN** 於 remote 模式執行 speclink change rank c --after a --json
- **THEN** stdout 為 `{ "change": "c", "anchor": "a", "position": "after" }`，不含順序鍵的值

#### Scenario: remote 模式缺順序鍵的欄一次提交補章

- **WHEN** 於 remote 模式，提案中欄內 a、b、c 在 board resource 皆無順序鍵，基底序為 a、b、c，執行 speclink change rank c --before b
- **THEN** board resource 文件的版本只前進一次，文件裡 a、b、c 都有順序鍵且 a 小於 c、c 小於 b；plan 的順序為 a、c、b

#### Scenario: remote 模式守門失敗零寫入

- **WHEN** 於 remote 模式，c 在 board resource 已有順序鍵，執行 speclink change rank c --after a
- **THEN** exit code 非零，stderr 含 `already has a board rank` 與 `--force`；board resource 文件的內容與版本不變

#### Scenario: remote 模式 board resource 被同時改寫

- **WHEN** 於 remote 模式執行 speclink change rank c --before a 的過程中，另一方在 server 讀取之後、提交之前改寫了 board resource
- **THEN** exit code 非零，stderr 說明版本衝突；board resource 是另一方寫入的內容

#### Scenario: 內嵌宿主經引擎命令排序

- **WHEN** 經儲存接口對一個含 a（有順序鍵）與 c（無順序鍵）的範圍執行「把 c 排到 a 之前」的引擎命令
- **THEN** 儲存收到正好一次提交，內含對看板順序文件的一筆寫入與一筆 change-ranked 事件；沒有任何 change 的 metadata 被寫入

#### Scenario: 內嵌宿主排序後 plan 跟著改變

- **WHEN** 經儲存接口對一個含 a（看板順序文件裡的順序鍵為 n）與 c（沒有順序鍵）的範圍執行「把 c 排到 a 之前」的引擎命令，再經儲存接口執行不帶順序表的 plan 命令
- **THEN** plan 的 changes 順序 c 在 a 前；看板順序文件裡 c 的順序鍵字典序小於 n


<!-- @trace
source: node-retire-legacy-store
updated: 2026-11-15T22:20:32+08:00
-->

---
### Requirement: plan 列出討論結論中尚未轉出的刀

`speclink plan` SHALL 讀取每份未封存討論的結論，解析其 Decision 欄位裡規劃的刀，並在輸出中列出尚未轉出的刀；解析與判定 SHALL 由引擎執行一次，本機 CLI 與 server 的 GET /plan SHALL 共用同一份實作。

Decision 欄位為 Conclusion 內以 `**Decision**:` 起頭的行，到下一個以 `**Rationale**:`、`**Rejected alternatives**:`、`**Deferred**:`、`**Capture to**:` 或 `**Next**:` 起頭的行之前。一把刀 SHALL 為 Decision 內行首為 `- ` 的頂層列點，其首行以成對的粗體開頭，且粗體內去掉反引號片段並壓縮空白後，以下列三種寫法之一起頭：`cut` 加以數字起頭的編號（不分大小寫，例 `cut 2`、`cut 3a`；`cutover` 不算）、`第 <編號> 刀`、`刀` 加編號（例 `刀二`）。刀的各欄位 SHALL 為：`cut` 為上述起頭片段的原文；`changes` 為粗體內不含空白的反引號片段，依出現順序去重；`title` 在粗體內編號之後還有文字時取該文字（去掉前導空白與 `:：、—–-`），否則取粗體之後去掉前導冒號的文字、遇到第一個「——」即截斷。

粗體內沒有任何反引號變更名的刀 SHALL NOT 列出（無從判定是否轉出）。一把刀 SHALL 在至少一個變更名不在該討論 `promoted_to` 時列出；`unpromoted` 為其中不在 `promoted_to` 的變更名，依 `changes` 的順序。列出順序 SHALL 依 `speclink discuss list` 的討論順序，同一討論依結論內的刀序。已封存的討論、沒有 Conclusion 或沒有 Decision 欄位的討論 SHALL NOT 產生項目；一份討論的結論讀不到時 SHALL 略過該討論，SHALL NOT 讓 plan 失敗。plan SHALL NOT 推算刀與刀之間的依賴，也 SHALL NOT 改寫任何討論檔。

JSON 輸出的每一項 SHALL 含 `discussion`（討論 slug）、`cut`、`title`、`changes`、`unpromoted` 五鍵。人眼輸出 SHALL 在有項目時於 `next:` 行之前印粗體標題 `Unpromoted cuts`，每把刀一行：兩格縮排、`•`、空格、`<slug> <cut>: <unpromoted 以 ", " 相接>`，title 非空時再接 ` — <title>`；`--no-color` 下 SHALL 無 ANSI 序列；沒有項目時 SHALL NOT 印這一段。

#### Scenario: 列出尚未轉出的刀

- **WHEN** 未封存討論 talk-a 的結論 Decision 含 ``- **cut 1 `add-a`**: 第一刀``、``- **cut 2 `add-b`**: 第二刀``，promoted_to 為 add-a，執行 speclink plan --json
- **THEN** unpromotedCuts 為 `[{"discussion":"talk-a","cut":"cut 2","title":"第二刀","changes":["add-b"],"unpromoted":["add-b"]}]`，exit code 為 0

#### Scenario: 全部轉出的討論不產生項目

- **WHEN** 上例的 promoted_to 為 add-a, add-b，執行 speclink plan --json
- **THEN** unpromotedCuts 為 `[]`

#### Scenario: 一刀多個變更時只列還沒轉出的

- **WHEN** 結論含 ``- **cut 1 `add-a` `add-c`**: 兩個變更``，promoted_to 為 add-a，執行 speclink plan --json
- **THEN** 該項 changes 為 ["add-a","add-c"]、unpromoted 為 ["add-c"]

#### Scenario: 粗體內沒有變更名的刀不列出

- **WHEN** 結論只含 ``- **cut 2 外殼**（`add-x`、`add-y`）``，promoted_to 為空，執行 speclink plan --json
- **THEN** unpromotedCuts 為 `[]`

#### Scenario: 已封存的討論不產生項目

- **WHEN** 只有已封存的討論含未轉出的刀，執行 speclink plan --json
- **THEN** unpromotedCuts 為 `[]`

#### Scenario: 人眼輸出的 Unpromoted cuts 段

- **WHEN** 有一項尚未轉出的刀（talk-a 的 cut 2，unpromoted 為 add-b，title 為 第二刀）且有一個提案中變更 add-a，執行 speclink plan --no-color
- **THEN** stdout 依序為 `Wave 1`、`  • add-a [proposed]`、`Unpromoted cuts`、`  • talk-a cut 2: add-b — 第二刀`、`next: add-a` 五行，不含 ANSI 序列

#### Scenario: 沒有尚未轉出的刀時人眼輸出不變

- **WHEN** 所有討論的刀都已轉出，執行 speclink plan --no-color
- **THEN** stdout 不含 `Unpromoted cuts`，與加入本需求前的輸出逐位元相同

##### Example: 分刀解析

| Decision 內的頂層列點首行 | cut | changes | title |
| ------------------------- | --- | ------- | ----- |
| ``**cut 2 `plan-unpromoted-cuts`**: 引擎解析討論結論的分刀列`` | cut 2 | plan-unpromoted-cuts | 引擎解析討論結論的分刀列 |
| ``**Cut 3a `add-x`**: 範圍——補充說明`` | Cut 3a | add-x | 範圍 |
| ``**第 2 刀 `add-y`**`` | 第 2 刀 | add-y | （空） |
| ``**刀二 收尾 `add-z`**`` | 刀二 | add-z | 收尾 |
| ``**cut 1 `speclink plan` `add-w`**: 說明`` | cut 1 | add-w | 說明 |
| ``**cutover `add-v`**: 說明`` | 不是刀 | — | — |
| ``**cut 2 外殼**（`add-x`）`` | 是刀，但粗體內沒有變更名，不列出 | — | — |
| `` `add-u` 不以粗體開頭`` | 不是刀 | — | — |

<!-- @trace
source: plan-unpromoted-cuts
updated: 2026-11-03T15:39:49+08:00
-->

---
### Requirement: apply 開工前核對 delta 規格與正式規格

apply 技能（與它共用本體的 apply-with-worktree 亦同）SHALL 在開始第一個任務之前，核對變更的 delta 規格和現在的正式規格是否一致。

核對分兩步：先執行 speclink validate <change>；通過後，逐條看 MODIFIED 的需求在正式規格裡的 `@trace` 註記。`updated` 的日期等於或晚於變更的 `created` 時，SHALL 讀那條需求的正式內文並和 delta 比對；沒有 `@trace` 註記的需求、以及沒有 `created` 的變更，SHALL 一律比對。

結果依下表處理：

| 情況 | 行為 |
| --- | --- |
| 變更沒有 delta 規格 | 略過，不輸出訊息 |
| validate 通過，且比對後沒有遺漏 | 繼續，不輸出訊息 |
| validate 報 MODIFIED 漏掉正式規格的情境 | 把情境原文補進 delta，寫回後用一行報告補了哪幾條 |
| 正式規格多出的內容，delta 沒有寫到，也不和這次的修改矛盾 | 把內容補進 delta，寫回後用一行報告 |
| 正式規格多出的內容和這次的修改矛盾 | 列出兩邊的寫法，問使用者以哪一邊為準 |
| validate 報修改、移除或改名的目標不存在，或要新增的名稱已經存在 | 顯示錯誤原文，讓使用者選擇先走 ingest 更新，或停止 |
| 補寫之後 validate 仍然失敗 | 顯示錯誤原文並停止，不開始任何任務 |

- 補寫 SHALL 走技能既有的寫回方式，SHALL NOT 改動正式規格。
- 每次補寫之後，SHALL 從 speclink validate 重新核對一次；validate 通過而且沒有遺漏，才開始第一個任務。
- 規格資料夾在 checkout 裡而且在 worktree 內執行時，正式規格 SHALL 讀主 checkout 的那一份，因為 worktree 自己的那一份停在建立它的時候；那一份已經沒有這條需求時，視同目標不存在。
- 規格由 Server 持有時 SHALL 用同一組動詞，行為相同。

#### Scenario: 前一刀封存後多了一句

- **GIVEN** 變更 bb 在 2026-12-23 建立，MODIFIED 需求「匯出格式」；變更 aa 在 2026-12-24 封存，讓正式規格的「匯出格式」多了一句「檔名 SHALL 含日期」
- **WHEN** 使用者對 bb 執行 apply，bb 的 delta 沒有這一句，也沒有修改檔名的行為
- **THEN** 技能把這一句補進 bb 的 delta，報告補了「匯出格式」一條，再開始第一個任務

#### Scenario: 同時漏掉情境與內文

- **GIVEN** 別的變更封存後，正式規格的「匯出格式」多了一個情境「沒有資料時」，內文也多了一句「檔名 SHALL 含日期」
- **WHEN** speclink validate bb 報漏掉情境「沒有資料時」
- **THEN** 技能補進那個情境，再執行一次 speclink validate，通過後比對內文並補進那一句，最後才開始第一個任務

#### Scenario: 沿用舊的 worktree

- **WHEN** bb 的 worktree 建立之後，主分支封存了改過「匯出格式」的變更 aa，使用者再次以 apply-with-worktree 接續 bb
- **THEN** 技能讀主 checkout 的「匯出格式」來比對，把 aa 多寫的那一句補進 bb 的 delta

#### Scenario: 兩邊矛盾時詢問

- **WHEN** 正式規格現在寫「檔名 SHALL 含日期」，bb 的 delta 寫「檔名 SHALL NOT 含日期」
- **THEN** 技能列出兩邊的寫法並詢問以哪一邊為準；使用者回答之前不開始任何任務

#### Scenario: 目標需求已經不存在

- **WHEN** speclink validate bb 報 `target requirement no longer exists in the canonical spec`
- **THEN** 技能顯示錯誤原文，提供先走 ingest 更新與停止兩個選項，不自行改寫需求名稱

#### Scenario: 沒有過期時不打擾

- **WHEN** validate 通過，delta 裡每一條 MODIFIED 需求的 `updated` 都早於變更的 `created`
- **THEN** 技能不輸出任何訊息，直接繼續

#### Scenario: 不改規格的變更略過

- **WHEN** 變更的 schema 是 no-spec-change
- **THEN** 技能略過核對，不輸出訊息

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->