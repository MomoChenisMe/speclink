---
topic: 內嵌宿主第十二輪的九項需求（討論代號 embedded-host-needs-12）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-12.md，接在討論 embedded-host-needs-11 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。
slug: embedded-host-needs-12
status: promoted
created: 2026-11-30
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: stamp-recorded-facts, show-task-counts-and-archived, archive-skill-refusal-and-required-docs, before-command-archive-fields
---

# Discussion: 內嵌宿主第十二輪的九項需求（討論代號 embedded-host-needs-12）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-12.md，接在討論 embedded-host-needs-11 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

宿主在自己的伺服器內嵌引擎 0.20.0，做了兩件和封存有關的事：用執行前掛鉤（`beforeCommand`）擋不合條件的 `archive`，以及讓對話裡的 Agent 照 archive 技能經工具封存。兩邊做完真實驗收之後，整理出九項需求（J1 到 J9）。這場討論把來源文件的每一項當成待檢驗的主張，對照程式碼逐項判定；需求本身已經寫明目標與邊界，沒有需要先磨清楚的階段。相關的正式規格：review-station、verify-station、verb-contract、client-protocol、archive-skill、host-kit、host-runtime、node-sdk、change-landing、free-fields、workflow-schemas、user-documentation；目前沒有進行中的變更。
Source doc: ~/Documents/GitHub/speclink-embedded-host-needs-12.md
Prior discussions: embedded-host-needs-11, embedded-host-needs-10, embedded-host-needs-8, embedded-host-needs-7, embedded-host-needs-3, stamp-blocking-set-alignment, custom-review-rules

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-11-30)

**Focus**: 來源文件九項（J1 到 J9）的現況是否屬實，以及每一項引擎要做什麼
**Position**: 九項的現況描述全部屬實，九項都做，使用者確認十條假設全部成立；暫定分四刀（蓋章的記錄、`show`、archive 技能、掛鉤的回答）。
- J1 屬實：章只有六個鍵（`quality/station.rs` 的 `stamp_keys`），沒有記 `--accept`，蓋章時工單被刪除。做法：蓋章時多記「最後一輪還有幾條必修的發現」，大於 0 就代表用了 `--accept`。`stamp-blocking-set-alignment` 當時延後這件事，條件是「日後需要區分帶保留的章」，現在成立
- J2 屬實：宣告已刪除的路徑只用來檢查，沒有寫進章（`stamp_with_scope`）；本機蓋章跳過消失的檔，同樣不留記錄（`stamp`）。做法：章多記 `missing`，只在 `show --json --detail` 輸出，有宣告才出現
- J3 屬實，但 metadata 其實存了完整時間（`reviewed_at: 2026-11-28T16:41:01+08:00`），是讀取時截成日期（`model.rs` 的 `collapse_time_fields`）。做法：新增一個帶時間的鍵，`stampedAt` 維持日期
- J6 屬實：本機與遠端兩條蓋章路徑都直接取 `HEAD`（`cli/verbs/station.rs`），而且這是正式規格 review-station「蓋章記錄程式碼的 commit」明文要求的。做法：scope 的檔和 `HEAD` 上的內容不同時 CLI 不記 commit，有意識地改掉那句規格。`change landed` 不帶 `--commit` 時也取 `HEAD`、不看工作目錄，有同樣的弱點，只在 SDK 文件寫明；Desktop 沒有用章的 commit 或落地記錄做判斷
- J4(a) 屬實，而且範圍比文件寫的大：連到遠端的 CLI 也不支援批次封存（`remote_archive` 直接拒絕），worktree 的守門只在本機的封存流程裡。做法：技能的 worktree 段與批次封存段包進既有的 `SPEC_IN_CHECKOUT` 條件
- J4(b) 屬實：掛鉤的回答只有放行或拒絕（`host/kit.rs` 的 `Decision`），`fields` 只在建立變更或討論時寫入。做法：掛鉤放行時可以回 `{ allow: true, fields }`，只對 `archive` 生效，和 `archived_at` 同一次提交寫入
- J5 屬實：`show --json` 為了算 `stage` 已經數了任務（`render/query.rs`），只是沒有輸出。做法：`show --json` 一律多回 `completedTasks` 與 `totalTasks`
- J7 屬實：技能只寫兩種失敗；引擎自己的拒絕也是 `refused`，技能分不出來源。做法：多一段不分來源的處理（訊息逐字放在回答本文、照訊息做、不換旗標重試），因為兩種拒絕的正確反應相同
- J8 屬實（實跑：`show 2026-11-30-probe-demo --json` 回 not found）；`artifact cat proposal --change <日期-變更>` 讀得到，只給變更名稱也讀得到；Desktop 遠端走 `GET /archived/{datedName}/artifacts/…`。做法：`show` 認得已封存的變更，解析規則和 `artifact cat` 相同。這一項比文件說的大：本機、遠端、內嵌與連線協定都要動
- J9 屬實（實跑：沒有 design 的變更，`status --json` 列 design 為 `ready`，`applyRequires` 只有 `tasks`）；沒有規格差異的變更 `specs` 也是 `ready`。design 在 spec-driven 產出流程本來就是選填，那段警告是從上游技能繼承的。做法：`status --json` 每份文件多一個 `required`，技能只在必要的文件不是 `done` 時要求確認
**Ruled out**: J6 照記 commit 再加一個「內容一致」的旗標 — 要多一個 metadata 鍵、一個連線協定參數與一個輸出鍵，「不記」都不需要；J3 直接把 `stampedAt` 改成帶時間 — 打破正式規格與 Desktop 的日期格式；J4(a) 讓宿主宣告哪些旗標不能用 — 旗標能不能用是宿主的規則，引擎不知道，掛鉤已經擋住，J7 的新段落會寫「不換旗標重試」；J4(a) 改 `archive --help` — 它是靜態文字，三種形態共用一個解析器；J4(b) 讓 `dispatch` 的 `fields` 對 `archive` 生效 — 通過的依據是掛鉤算出來的，`dispatch` 的欄位在掛鉤之前就定了，而且每次呼叫都帶同一組欄位的宿主會在封存時蓋掉建立時的值；J7 讓技能分辨引擎的拒絕與宿主的拒絕 — 代碼相同，而且正確反應相同；J9 只改技能、用 `applyRequires` 判斷 — `status --json` 沒有給已完成文件的前置關係，技能推不出 proposal 與 specs 也是必要的
**Open**: 無。九項都在這一輪定案；來源文件「其他觀察」的四條與「這一輪確認足夠的部分」沒有逐條再驗，也不列成需求

## Conclusion

**Decision**: 九項全部做，拆成四個變更：蓋章多記四件事實（J1、J2、J3、J6）、`show` 帶任務數並認得已封存的變更（J5、J8）、archive 技能的三處文字與必要文件的標示（J4a、J7、J9）、執行前掛鉤放行封存時可以帶欄位（J4b）。
- **cut 1 `stamp-recorded-facts`**: 蓋章時多記「殘留的必修發現數」「宣告已刪除的檔」，輸出多一個帶時間的鍵，CLI 只在內容和 `HEAD` 一致時記 commit（J1、J2、J3、J6；名稱與鍵名提案時可改）
  - J1：章多一個鍵（暫名 `outstanding`，metadata 是 `<prefix>_outstanding`），值是蓋章時最後一輪非 SUGGESTION 的發現數，算法和蓋章守門相同（含帶 `(accepted)` 的行）；每次蓋章都寫，乾淨的章是 0；大於 0 就代表用了 `--accept`
  - J1：`show --json` 與 `list --json --detail` 的已蓋章關卡帶 `outstanding`；加入這個鍵之前蓋的章沒有它，輸出就不出現
  - J2：章多記 `missing`（metadata 是 `<prefix>_missing`）：遠端與內嵌是蓋章時宣告已刪除的路徑，本機是蓋章時已經不在工作目錄的 scope 路徑；只在 `show --json --detail` 輸出，至少有一條時才出現；章的凍結判定不看它
  - J3：已蓋章的關卡多一個帶時間的鍵（暫名 `stampedAtTime`），值是 metadata 記下的原樣（RFC 3339、帶時區、到秒）；metadata 只有日期的舊章不出現；`stampedAt` 維持日期
  - J6：CLI 的 `review stamp` 與 `verify stamp`（本機與遠端）只在 scope 的每個路徑在工作目錄的內容都和 `HEAD` 上相同時提供 commit：沒有未提交的修改、沒有未追蹤的檔，宣告已刪除的檔在 `HEAD` 上也不存在；否則不提供，蓋章照常成功，stdout 不變
  - J6：這是有意識地改掉正式規格 review-station「蓋章記錄程式碼的 commit」那句「CLI SHALL 以 checkout 目前的 HEAD 提供它」，verify-station 的對應需求一起改
  - J6：SDK 文件寫明內嵌的宿主只在那個 commit 含有蓋章的內容時才給 `headCommit`；同一段寫明 `change landed` 的 commit 是人回報的值，引擎不查，要確定就比對內容。`change landed` 的程式不改
  - 新的三個鍵跟著章一起清除；連線協定的關卡狀態加同名的選填欄位，連到舊版 Server 時鍵不出現、指令不失敗
  - 例：demo 的最後一輪留 2 條 WARNING、scope 裡的 `src/old.rs` 已刪除、還有未提交的修改，執行 `review stamp demo --accept` 之後，`show demo --json --detail` 的 `review` 是 `{"missing":["src/old.rs"],"outstanding":2,"rounds":2,"scope":[{"path":"src/a.rs","hash":"3f9a…"}],"stampedAt":"2026-11-30","stampedAtTime":"2026-11-30T10:15:00+08:00","state":"stamped","tasksTotal":5}`，沒有 `commit`
- **cut 2 `show-task-counts-and-archived`**: `show --json` 帶任務數，`show` 讀得到已封存的變更（J5、J8；相依 cut 1；名稱提案時可改）
  - J5：`show <變更> --json` 一律多回 `completedTasks` 與 `totalTasks`（不限 `--detail`），數法和 `list --json` 相同；數字取自同一份任務文件，連線協定不用改
  - J8：`show` 解析變更名稱的規則和 `artifact cat --change` 相同：先找進行中的，再找同名裡最新的已封存變更；給 `日期-變更` 就是指那一個已封存的變更
  - J8：現在解析得到的名稱（進行中的變更、正式規格）結果不變，已封存的變更排在最後才找
  - J8：已封存變更的輸出和進行中的變更同一組鍵（文件內容、`fields`、兩個關卡的章、`landed`、任務數），另外標明它已封存（封存後的名稱、封存時間、封存的人）；帶著未結工單封存的關卡怎麼表達，提案時對齊 `list --archived --json` 的 `reviewOutcome`
  - J8：本機、連到遠端的 CLI、內嵌的 `dispatch` 與掛鉤的 `read` 都要讀得到；連線協定與 Server 多一條讀取路徑
  - 例：`show 2026-11-30-add-demo --json` 回 `{"completedTasks":3,"fields":{"archive-reason":"程式碼在另一個 repo"},"name":"add-demo","totalTasks":3,…}` 加上已封存的標示，不再回 not found
- **cut 3 `archive-skill-refusal-and-required-docs`**: archive 技能拿掉不適用的段落、寫明被拒絕時怎麼做，`status --json` 標出必要的文件（J4a、J7、J9；名稱提案時可改）
  - J4(a)：技能的「Where to run it」（worktree 與 main checkout）那一段和「Bulk archive」整段包進既有的 `SPEC_IN_CHECKOUT` 條件；規格在 checkout 裡的渲染結果逐位元不變
  - J4(a)：三個旗標（`--skip-specs`、`--mark-tasks-complete`、`--no-validate`）的說明留著，不加「宿主宣告禁用旗標」的選項；`archive --help` 不改
  - J7：第 5 步多一段：封存被拒絕、而且原因不是技能已經寫的那兩種時，把訊息逐字放在回答本文的引用區塊（不能只放在問使用者的問題裡），照訊息說的去做，不換旗標重試；每一個 target 都有這一段，不分引擎的拒絕或宿主的拒絕
  - J9：`status --change <變更> --json` 的每份文件多一個布林值 `required`：這份文件在 `applyRequires` 裡，或是其中某一份的前置（一路往回推）時是 true；spec-driven 產出流程是 proposal、specs、tasks 為 true，design 為 false
  - J9：技能第 2 步改成只在 `required` 的文件不是 `done` 時顯示警告並要求確認；連到舊版 Server 沒有這個鍵時，全部當成必要（和現在的行為相同）
  - 例：沒有 design 的 add-demo，`status --json` 的 design 是 `{"id":"design","outputPath":"design.md","required":false,"status":"ready"}`，技能不問「design 還沒完成」直接往下；宿主的掛鉤回 `refused` 加一段含檔案路徑與 commit 的原因時，Agent 的回答本文用引用區塊逐字列出那段原因
- **cut 4 `before-command-archive-fields`**: 執行前掛鉤放行 `archive` 時可以回傳要寫進變更的欄位（J4b；名稱提案時可改）
  - 掛鉤的回答多一個形狀 `{ allow: true, fields }`；宿主套件的 `Decision::Allow` 帶同一份欄位
  - 命令是 `archive` 時，引擎把這些欄位寫進變更的自由欄位，和 `archived_at` 同一次提交，同名的鍵以掛鉤給的為準；保留前綴底下的鍵可以寫（它來自宿主的程式）
  - 欄位不合自由欄位的規則時，和「回答的形狀不對」同樣處理：這次呼叫以 `internal` 結束，不寫入
  - 其他命令帶 `fields` 時忽略，和 `dispatch` 的 `fields` 同一條規則；`dispatch` 與 `handleRequest` 的 `fields` 行為不變
  - 例：掛鉤對 `archive add-demo` 回 `{ allow: true, fields: { 'host.archive-basis': 'fingerprint' } }`，封存之後 `list --archived --json` 的這一筆有 `"fields":{"host.archive-basis":"fingerprint"}`
- 來源文件九項的現況描述都屬實；不同的地方：章的完整時間本來就在 metadata 裡、批次封存在連到遠端的 CLI 也不支援、引擎自己的拒絕也是 `refused`、`artifact cat` 已經讀得到已封存的文件、沒有規格差異的變更 `specs` 也會被列成 `ready`、J8 的份量比文件估的大
- 順序：cut 1、cut 2、cut 3、cut 4 依序做，不平行（都會改 `docs/verb-contract.md` 與 SDK 文件，cut 1 與 cut 2 還共用關卡狀態的輸出與連線協定）；cut 4 轉出時帶 `--last`
- 要改的正式規格（提案時確認）：review-station、verify-station、verb-contract、client-protocol、user-documentation（cut 1）；verb-contract、client-protocol、server-read-api、host-runtime 或 node-sdk（cut 2）；archive-skill、verb-contract、client-protocol、workflow-schemas（cut 3）；host-kit、node-sdk、free-fields、user-documentation（cut 4）
**Rationale**: 主軸和前幾輪相同：補引擎已經知道、卻沒有說出來或沒有留下來的事實。殘留的必修發現數、宣告已刪除的檔與完整的蓋章時間，蓋章的當下引擎都拿在手上，只是工單一刪就沒了，或讀取時被截掉；任務數與已封存變更的內容也都在儲存裡，只是 `show` 沒有出口。唯一改變既有行為的是 J6：現在的章在「先跑兩個品質關卡、之後才 commit」的流程裡，記下的 commit 一律不含蓋章的內容，宿主因此誤判過一次已合併；選「不記」而不是「照記再加旗標」，是因為讓 commit 一出現就等於「含有蓋章的內容」，讀的人不用多看一個欄位，連線協定與 metadata 也不用多一個鍵，代價是那種流程的章沒有 commit，而那本來就是實情。技能這一刀只收文字與一個標示：宿主的規則留在宿主的掛鉤，技能只負責在被拒絕時原文轉述並照做，所以不替宿主開「禁用旗標」的設定。封存當下的依據由掛鉤回傳，是因為只有掛鉤知道這次是憑什麼放行的。
**Rejected alternatives**:
- J6 照記 commit、另加一個「scope 和 commit 一致」的欄位 — 要多一個 metadata 鍵、一個連線協定參數、一個內嵌的 stdin 欄位與一個輸出鍵，讀的人還要兩個欄位一起看
- J6 讓 `change landed` 也檢查工作目錄 — 回報落地時沒有對應的檔案範圍可以比，而且它本來就是人明說的主張
- J3 把 `stampedAt` 改成帶時間 — 打破正式規格與 Desktop 讀的日期格式
- J1 另外記一個「是否用了 `--accept`」的布林值 — 殘留數大於 0 已經回答了；殘留數是 0 時帶不帶 `--accept` 沒有差別
- J2 把已刪除的檔放進 `scope`、雜湊留空 — 凍結判定逐筆比對 `scope`，空的雜湊會讓每一個讀取端都要多判斷一次
- J4(a) 宿主宣告哪些旗標不能用、技能就不寫 — 旗標能不能用是宿主的規則，掛鉤已經擋住；每支技能都要多一套旗標的對照
- J4(a) 內嵌時改 `archive --help` 的文字 — 三種形態共用一個解析器，說明是靜態文字
- J4(b) `dispatch` 的 `fields` 對 `archive` 也生效 — 欄位在掛鉤之前就定了，帶不出掛鉤算出來的依據；每次呼叫都帶同一組欄位的宿主會在封存時蓋掉建立時的值
- J7 技能分辨引擎的拒絕與宿主的拒絕 — 兩者代碼相同，正確的反應也相同
- J8 只在 not found 的訊息裡提示改用 `list --archived --json` — 已封存變更的章、指紋與落地記錄仍然沒有動詞讀得到
- J9 只改技能、用 `applyRequires` 判斷 — `status --json` 沒有給已完成文件的前置關係，技能推不出 proposal 與 specs 也是必要的
- J9 整段拿掉文件完成度的警告 — 必要的文件沒寫完就封存，仍然值得問一次
**Deferred**:
- Desktop 在章上標示「帶保留」 — 這一輪沒有人提，畫面的改動等使用者決定
- 凍結判定檢查 `missing` 的檔是否又出現 — 宿主只要拿來比對刪除，沒有人要引擎判斷
- `review stamp --help` 寫明內嵌要從 stdin 給的內容、SDK 文件補「scope 必須等於各輪 Scope 的聯集」 — 來源文件列為觀察、不是需求；提案 cut 1 改同一段文件時可以順手補
- `review scope --json` 的 `afterHash` 和章的雜湊是兩種算法 — 來源文件列為觀察，沒有畫面要拿它們互相比對
- `change-archived` 事件列出這次升格的正式規格 — 來源文件列為觀察，宿主現在重讀整個範圍可以用
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion embedded-host-needs-12
