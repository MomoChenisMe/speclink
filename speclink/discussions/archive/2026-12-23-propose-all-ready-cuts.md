---
topic: propose 轉刀時，如果全部都可以先轉就一次轉，需要等待的才不轉；目前明明可以轉出卻只轉出幾個，要使用者提醒才會繼續轉
slug: propose-all-ready-cuts
status: promoted
created: 2026-12-23
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: propose-write-all-cuts
---

# Discussion: propose 轉刀時，如果全部都可以先轉就一次轉，需要等待的才不轉；目前明明可以轉出卻只轉出幾個，要使用者提醒才會繼續轉

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者從一份規劃五刀的結論要轉出提案，propose 只開了第一刀就停下，說其他四刀要等第一刀封存；使用者問「剩下的可以轉出了嗎」之後，同一個對話就把四刀全部寫完並通過驗證。使用者要求：可以先轉的一次轉完，需要等待的才不轉；接著再問互不相關的刀能不能交給 subagent 同時建立。目標與界線都明確，沒有經過 grill。
相關變更與規格：propose-skill、discuss-skill、apply-skill、change-plan、spec-validation；進行中的 workflow-stage-chaining: propose-skill, workflow-stage-chaining: discuss-skill（它的 delta 已有「一次開完結論規劃的各刀」與「提案寫完後問一次要不要提交文件」，尚未開工）。
Prior discussions: sdd-workflow-friction, change-execution-order, cut-rename-stays-unpromoted, detail-quality-stamp-dedup, embedded-host-needs-9, analyze-rule-tuning, quality-gate-speed, architecture-improve-flow

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-23)

**Focus**: propose 為什麼只轉出幾刀就停，哪些刀才算真的要等
**Position**: 主因是技能的流程以一個變更為單位，沒有寫「剩下的接著開」，要不要繼續全看模型當下判斷；提出五點假設，等使用者確認。
- 證據（技能）：crates/engine/speclink-core/assets/skills/propose.md 步驟 5 每次只建立一個變更，收尾寫「The propose workflow ENDS here」；assets/skills/discuss.md 的 Staged cuts 以「cut B once A lands」舉例，容易被讀成後面的刀要等前一刀落地
- 證據（對話）：2026-11-23 之後量到 11 份規劃多刀並開始轉出的討論，6 份一次開完、5 份中途停下；停下的理由 1 份是一次只開一刀，4 份是「等前一刀做完或封存」；其中 3 份使用者一催就全部寫完並通過驗證
- 開工順序不等於寫提案的順序：depends_on 只決定何時能開工，不妨礙先寫文件
- 假設 1：能寫的一次寫完，不再詢問；使用者指名哪一刀時只開那一刀（workflow-stage-chaining 的 delta 目前寫直接執行時先問一次，要改）
- 假設 2：只有內容現在還寫不出來的刀才等（等實測結果、等使用者試用後決定、等外部發版）；等什麼由 discuss 寫進結論的那一刀，propose 收尾時列出來，且這時不帶 `--last`；開工順序、改到同一批檔案、改到同一條需求都不算
- 假設 3：後面的刀 MODIFIED 同一條需求時，以前一刀 delta 的內文為底；要改的是前一刀 ADDED 的需求時改寫成獨立的 ADDED 需求，拆不開才算要等。拋棄式專案實測：目標只存在於另一個未封存變更的 ADDED 時，`speclink validate` 報 `target requirement no longer exists in the canonical spec` 並 invalid（lifecycle/archive.rs 的 TARGET_GONE），`speclink plan` 卻已排好封存順序
- 假設 4：apply 開工前先跑 `speclink validate` 並重讀和前置變更同名的需求。同一個實測：兩個變更 MODIFIED 同一條需求，後封存的整塊覆蓋前一個的內文，validate、drift、archive 都通過；目前只有 archive 技能的提醒會點到，那時程式已寫完。現有四個變更中 workflow-stage-chaining 的「兩站時序的編排行為」已以 quality-uninterrupted-loop 的內文為底，沒有這個問題
- 假設 5：併進 workflow-stage-chaining，不另開變更
**Ruled out**: 用開工順序或檔案重疊判斷要不要等 — 會把可以先寫的提案擋下，正是這次的問題
**Open**: 五點假設待使用者確認；分成十批的大型討論要不要也一次寫完；互不相關的刀能不能由 subagent 同時建立

### Round 2 — interview (2026-12-23)

**Focus**: 互不相關的刀交給 subagent 同時寫，能不能加快，要守什麼界線
**Position**: 可以加快，做法是主對話依序建立全部變更，再由 subagent 各自寫一個變更的文件；等使用者確認。
- 時間花在哪裡：14 次轉出的紀錄裡，工具執行合計每次 0.1–2 分鐘（一次 4.5 分鐘），其餘是模型讀與寫；單獨寫一刀需 4.6–10.1 分鐘，其中 1–2.6 分鐘在建立變更之前的查資料
- 估計：三刀依序寫量到 12.0 分鐘，平行約 8–9 分鐘，省三成左右；刀數越多省越多。這是推估，沒有實測；代價是每個 subagent 要自己讀一次背景，用量增加
- 適用範圍：2026-11-15 之後兩個專案共 28 份多刀討論，18 份有兩刀以上落在同一波
- 建立變更不能平行：拋棄式專案同時執行四個 `speclink new change --from-discussion`，15 次全部只在 `promoted_to` 留下一個名稱，其他三個遺失；同時對不同變更執行 `speclink change depends` 沒有問題。所以建立、`--last` 與前置變更都由主對話依序做，每個指令不到一秒
- 誰可以平行：彼此沒有前置關係、沒有動到同一條需求，也不需要對方的設計決定；有前置關係的刀等前一刀寫完再寫，以它的內文為底
- subagent 只寫自己那個變更的文件，遵守同一份 propose 規則，做完自我檢查、analyze 與 validate；不碰討論記錄、不碰其他變更、不提交；不能詢問使用者，遇到要使用者決定的事帶回主對話
- 主對話收回後比對各份提案的名稱與範圍有沒有矛盾，再統一輸出收尾摘要、執行順序，問一次要不要提交
- 一次最多 4 個；環境不能派 subagent 時照舊依序寫
- 其中一份失敗時其他份保留，只有依賴它的刀不寫
- 承載的變更：範圍變大後建議從 workflow-stage-chaining 移出「一次開完結論規劃的各刀」，另開一個變更先做，取代第一輪的假設 5
**Ruled out**: 由 subagent 各自執行 `speclink new change` — 實測會遺失討論與變更的連結；有前置關係的刀也一起平行寫 — 後一刀要以前一刀的內文與命名為底，同時寫會互相矛盾
**Open**: 第一輪的假設 1 到 4；分成十批的大型討論要不要也一次寫完；同時上限 4 個；另開變更先做

### Round 3 — interview (2026-12-23)

**Focus**: 前兩輪的做法能不能定案
**Position**: 全部定案，使用者沒有修改任何一點。
- 第一輪假設 1 到 4 成立；假設 5 改為另開一個變更、排第一個做
- 分成十批的大型討論也一次全部寫完；使用者想先看前幾批時，由討論把後面的刀標成先等
- 同時上限 4 個；建立變更一律由主對話依序做
- 更正第二輪：量測的轉出紀錄是 17 次，不是 14 次；工具執行合計 0–2.3 分鐘，一次 4.5 分鐘
**Open**: none

## Conclusion

**Decision**: propose 從一份結論一次寫完所有現在寫得出來的刀，互不相關的由 subagent 同時寫；只有內容還寫不出來的刀才先等。
- **cut 1 `propose-write-all-cuts`**: 一次寫完結論規劃的各刀、互不相關的平行寫、先等的刀寫進結論，以及開工前和正式規格對一次
  - 範圍：直接執行 `--from-discussion` 或由討論接續時，還沒轉出的刀全部寫完，不先詢問；使用者指名哪一刀時只寫那一刀；已在 `promoted_to` 的刀跳過
  - 先等的刀：只限內容現在還寫不出來——等實測結果、等使用者試用後決定、等外部發版；開工順序、改到同一批檔案、改到同一條需求都不算
  - 先等的標記由 discuss 寫進結論那一刀的細節，寫明等什麼；使用者在討論時要求先看前幾批，也用同一個標記；propose 照標記跳過，收尾時列出每一刀等什麼，且這時不帶 `--last`
  - 沒有標記的刀 propose 不自行判定要等；寫到一半發現缺資料時才停那一刀，並回報缺什麼
  - 建立變更、`--last` 與前置變更由主對話依刀序逐一執行，不平行；文件之後才寫
  - 沒有前置關係、沒有動到同一條需求、也不需要對方設計決定的刀，由 subagent 同時寫，一次最多 4 個；有前置關係的刀等前一刀寫完再寫；環境不能派 subagent 時依序寫
  - subagent 只寫自己那個變更的文件，遵守同一份 propose 規則，自己通過自我檢查、analyze 與 validate；不碰討論記錄與其他變更、不提交；需要使用者決定的事帶回主對話
  - 主對話收回後核對各份的名稱與範圍有沒有矛盾，再輸出每個變更的收尾摘要，最後呈現一次執行順序
  - 一份失敗時其他份保留，依賴它的刀不寫，並回報哪些沒寫
  - 後面的刀 MODIFIED 同一條需求時，以前一刀 delta 的內文為底；要改的是前一刀 ADDED 的需求時改寫成獨立的 ADDED 需求，拆不開才算要等
  - apply 開工前跑 `speclink validate`，並重讀和已封存的前置變更同名的需求；內容不一致時先更新 delta 再開工
- 這個變更排第一個做；`workflow-stage-chaining` 的 delta 移除「一次開完結論規劃的各刀」與對應任務，保留討論的開提案選項、提案文件只問一次要不要提交，以及品質檢查的收尾選項
**Rationale**: 寫提案的時間幾乎都是模型讀與寫，所以同時寫有效；開工順序和寫提案的順序是兩件事，把兩者分開才不會讓可以先寫的提案停下來。提早寫的代價是內容可能過期或互相蓋掉，用「以前一刀的內文為底」與「開工前對一次」補上。
**Rejected alternatives**:
- 直接執行時先問要全部寫完或只寫下一刀 — 使用者每次的答案都是全部寫完
- 由 subagent 各自建立變更 — 實測同時建立四個，15 次都只留下一個連結，其他會被當成還沒轉出
- 有前置關係的刀也同時寫 — 後一刀要以前一刀的內文與命名為底，同時寫會互相矛盾
- 併進 `workflow-stage-chaining` — 範圍變大，而且要排在品質檢查的變更之後才用得到
- 用開工順序或檔案重疊判斷要不要等 — 會擋下可以先寫的提案，正是這次的問題
**Deferred**:
- 引擎讓同時轉出不遺失連結 — 由主對話依序建立就避開了，等有別的情境需要再做
- `speclink validate` 接受以另一個未封存變更新增的需求為修改目標 — 改寫成獨立的需求就能通過，等有拆不開的實例再做
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion propose-all-ready-cuts
