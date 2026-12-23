---
topic: 技能原稿還有五個互相矛盾或施壓的句子要處理：提交訊息格式、分叉裡的提問、trace 沒有證據時的說法、Codex Plan Mode 提醒、施壓用語
slug: skill-contradiction-fixes
status: promoted
created: 2026-12-23
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: skill-contradiction-fixes
---

# Discussion: 技能原稿還有五個互相矛盾或施壓的句子要處理：提交訊息格式、分叉裡的提問、trace 沒有證據時的說法、Codex Plan Mode 提醒、施壓用語

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

2026-12-23 在另一個使用 Speclink 的專案做了提示詞稽核（目標模型 Claude Opus 5.6），在技能原稿（`crates/engine/speclink-core/assets/skills/`）找到一批互相矛盾、過期或施壓的句子。大部分已由變更 `skill-stale-instruction-fixes` 修正，本討論處理剩下五項；discuss 的觸發條件與 verify 的總評已修好，不在範圍內。

目標與範圍一開始就清楚，所以沒有先追問，直接列出判斷請使用者挑錯。

相關規格：commit-skill（沒有規定訊息格式）、trace-skill（「降級不可見原則」與第 3 項衝突）、skill-authoring（寫法規範第 2、5 條；「原稿的條件區塊」只准一種條件）、release-skill（以 `speclink(<變更名>): …` 主旨認出封存變更）。相關變更：`skill-stale-instruction-fixes`（任務做完、還沒封存），進行中的 delta 有 skill-stale-instruction-fixes: commit-skill。
Prior discussions: feature-provenance-skill, skill-prompt-optimization, embedded-host-needs-7, release-changelog-whats-new, commit-plan-visibility

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-23)

**Focus**: 稽核列出的五項是否成立，各自要怎麼改
**Position**: 五項都成立，使用者全部同意下列做法；第 2、4 項比稽核寫的嚴重。
- 第 1 項，提交訊息：`commit.md:76,115,257,342` 固定寫 `speclink(<change-name>): <summary>`，沒說專案有自己的規範時聽誰的。改成先照專案寫明的規範，沒有才用這個格式；`Change:`、`Tasks:`、`Archived: yes` 幾行固定保留
- 第 1 項的證據：commit-skill 規格沒有規定格式；`apply-worktree-pre.md:104` 寫死 conventional commit，`apply-worktree-post.md:39,42` 只說用專案的語言，三處說法不同
- 第 1 項的連帶影響：`trace.md:35` 用 `git log --oneline` 只比對主旨，本 repo 已有 29 個變更的名稱只出現在提交內文，其中 16 個沒有 evidence；`.claude/skills/release/SKILL.md:100` 與 release-skill 規格靠 `speclink(<變更名>): …` 主旨認封存變更
- 第 2 項，分叉裡的提問：`drift.md:78` 與 `analyze.md:56` 要求用 AskUserQuestion。Claude Code 官方文件（code.claude.com/docs/en/sub-agents.md 的 Available tools）寫明每個子代理都拿不到 AskUserQuestion，列在 tools 也一樣；`context: fork` 的技能就是子代理，結果在結束時回到主對話，所以「改用文字問並等回答」的退路也不成立
- 第 2 項的作法：現有的分叉前言（`skills.rs` 的 `fork_context`）只管沒給變更名時不要問，要補上其他選擇步驟的規則
- 第 3 項，沒有證據時的說法：`trace.md:69-71` 與 trace-skill 規格「降級不可見原則」把兩件事混在一起。某一種紀錄缺了但別處有答案時不必說；全部查完仍沒有答案時要說
- 第 3 項的證據：feature-provenance-skill 第 3 輪只裁定前一種（分期與降級是內部處理，不寫進答案），後一種沒談過；`lookup.md:53,74` 已經是沒找到就說並列出查過什麼；禁用字含 fallback，問的功能剛好叫這個名字時無法作答
- 第 4 項，Codex Plan Mode 提醒：`propose.md:435` 出現在 claude、codex、copilot、pi、cursor 五種渲染結果。本機 Codex 執行檔內建的計畫模式指示把「Editing or writing files」列為不允許，propose 要寫檔才走得到這句，所以在 Codex 也用不到（讀指示得知，沒有實跑）
- 第 5 項，施壓用語：`propose.md:447` 的「because you're lazy」、`apply.md:302` 的「#1 source of rework」沒有出處，`apply.md:303` 的「30s of reading saves 30min of rework」是同一類；三句都沒有規格或測試綁著
**Ruled out**: 提交格式固定不動——和專案規範衝突時沒有答案，實際使用的專案已經自行改用自己的格式；從舊提交推測專案規範——舊提交裡混著 `speclink(…)`，會猜錯；drift 與 analyze 取消分叉——檢查過程會佔用主對話；設 `background: false`——子代理仍拿不到 AskUserQuestion；Plan Mode 那句只渲染給 Codex——要新增依工具顯示的條件，規格目前只准一種條件，而且這句在 Codex 也用不到
**Open**: 無

## Conclusion

**Decision**: 開一個變更 `skill-contradiction-fixes`，一次修正技能原稿裡五個互相矛盾或施壓的地方，並同步改三份規格。
- 開工順序：等 `skill-stale-instruction-fixes` 封存後再開工，兩邊會改到 commit、drift、propose、apply 同幾份原稿
- 提交訊息的格式：專案的指引檔（例如 CLAUDE.md、AGENTS.md）寫明提交規範時，主旨的格式與語言照專案的；沒有寫明才用 `speclink(<change-name>): <summary>`；不從舊提交推測規範
- 提交訊息的固定行：不論用哪種主旨，內文都保留 `Change: <change-name>`、`Tasks: <completed>/<total> complete`，封存時加 `Archived: yes`
- 提交訊息的例子：專案規定 Conventional Commits 加繁體中文，變更 add-github-login 完成 8 個任務 → 主旨 `feat(auth): 新增 GitHub 登入`，內文 `Change: add-github-login` 與 `Tasks: 8/8 complete`
- worktree 技能的兩處提交（`apply-worktree-pre.md` 的 P3、`apply-worktree-post.md` 的收尾提交）改用同一條規則，不再各說各話
- trace 反查提交時連內文一起找變更名（例如 `git log --grep`），不只比對主旨
- 本 repo 的 `.claude/CLAUDE.md` 與 `AGENTS.md` 各加一行：封存變更的提交主旨沿用 `speclink(<變更名>): …`，讓 `/release` 照舊認得封存變更；release 技能與它的規格不改
- drift 與 analyze 在 Claude 的分叉裡不問使用者：遇到要使用者選的步驟，在報告結尾列出選項，建議的排第一、各附完整指令，然後結束；由主對話問使用者，使用者選之前不執行任何一個
- 這條規則寫在 Claude 版的分叉前言（`skills.rs` 的 `fork_context`），共用內文與其他工具的渲染結果不變
- trace 的說法分兩種：某一種紀錄缺了但從別處找到答案 → 照常回答，不提過程；全部查完仍找不到某一點 → 直接說沒找到，並列出查過哪些地方，不補一個理由
- trace 的例子：問「為什麼封存要蓋 @trace」，討論、提案、提交與程式碼都沒寫理由 → 答案寫出現在的行為與來源，並說明找不到當初的理由、查過哪些地方
- trace 的禁用字清單改成一句「不要描述答案是怎麼找到的」，不再列字
- propose 的 Codex Plan Mode 提醒整句刪掉，不新增依工具顯示的機制
- 施壓用語改成直接說要檢查什麼：propose 那句改為目標、範圍、怎樣算完成都講清楚才跳過討論，缺一項就先問；apply 的「#1 source of rework」改為改動沒有涵蓋任務的每一部分就不勾選；apply 的「30s of reading saves 30min of rework」一併拿掉；表裡其他有講理由的句子不動
- 規格：commit-skill 新增訊息格式的需求；trace-skill 修改「降級不可見原則」與「evidence 缺失的靜默補查」，Purpose 的「對使用者不可見」一起對齊；skill-authoring 新增分叉技能不問使用者的需求；施壓用語與 Plan Mode 那句只改原稿、不加規格
- 測試：`render_golden.rs` 的 `trace_skill_keeps_degradations_invisible_and_archaeology_in_format` 釘住兩句舊文字，要跟著改；改到規格的三處各加一條測試；golden 與 assets.lock 同批更新
**Rationale**: 模型會照字面做，所以兩句互相矛盾時結果不可預期，工具拿不到的步驟則永遠不會發生。修法選改動最小又不必新增機制的一種，並保留 `Change:` 行，讓提交格式放開之後追溯仍然找得到變更。
**Rejected alternatives**:
- 提交格式固定用 `speclink(…)` — 和專案規範衝突時沒有答案，實際使用的專案已經自行改用自己的格式
- 從舊提交推測專案的提交規範 — 舊提交裡混著 `speclink(…)`，會猜錯
- 新增設定欄位指定提交格式 — 專案指引檔已經寫了，再加一份設定會有兩個來源
- 改 release 技能去認 `Archived: yes` — 本 repo 加一行指引就能維持現狀，不必動技能與規格
- drift 與 analyze 取消分叉 — 檢查過程會佔用主對話的篇幅
- 分叉改成前景執行（`background: false`） — 子代理在前景也拿不到 AskUserQuestion
- trace 一律不提紀錄有缺 — 沒有答案時，模型會編一個理由或悄悄略過；2026-08-22 的裁定只針對已從別處找到答案的情況，這部分照舊
- Plan Mode 那句只渲染給 Codex — 要新增依工具顯示的條件，而且 Codex 的計畫模式不准寫檔，走不到這句
**Deferred**:
- `fork_context` 裡 verify 那一支已經用不到（verify 不再是分叉技能） — 原本就在的死碼，不屬於這次改動
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion skill-contradiction-fixes
