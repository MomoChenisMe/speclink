## Problem

2026-12-23 的提示詞稽核在技能原稿裡找到五處互相矛盾或施壓的句子。模型會照字面做，所以矛盾的句子會讓結果不可預期，工具拿不到的步驟則永遠不會發生：

- **commit 的提交訊息**：格式固定寫成 `speclink(<change-name>): <summary>`。使用技能的專案常有自己的提交規範（例如 Conventional Commits 加繁體中文），兩邊衝突時技能沒有說聽誰的。另一個使用 Speclink 的專案實際上已經都改用自己的格式。
- **drift 與 analyze 的提問**：給 Claude 的版本以分叉的對話執行，步驟卻要求用 AskUserQuestion 問使用者。Claude Code 的分叉拿不到這個工具，回覆之後就結束，所以「改用純文字問並等回答」的退路也不成立。使用者看不到選項，或看到一個沒有人在等答案的問題。
- **trace 沒有證據時的說法**：一條要求沒有來源的說法加上保留語氣或拿掉，下一條禁止說「no evidence recorded」這類字，再下一條要求讀者看不出紀錄有缺。全部查完仍沒有答案時，照做的結果是編一個理由，或悄悄略過那一段。
- **propose 的 Codex Plan Mode 提醒**：這句出現在 claude、codex、copilot、pi、cursor 五種版本。Codex 的計畫模式不准寫檔，而 propose 要寫完檔案才走得到這句，所以在 Codex 也用不到。
- **propose 與 apply 的施壓用語**：propose 寫「because you're lazy」，apply 寫「#1 source of rework」與「30s of reading saves 30min of rework」。三句都沒有出處，也沒說要檢查什麼。

排查同類位置時另外找到三處，和上面同一個成因：

- apply-with-worktree 建 worktree 前的提交寫死用 Conventional Commits，收尾的提交只說用專案的語言，兩處和 commit 技能的規定都不同。
- trace 反查提交時只比對主旨裡的變更名。本 repo 已有 29 個變更的名稱只出現在提交內文，其中 16 個沒有證據檔，現在的寫法找不到它們。
- 宿主宣告沒有 git 或沒有 checkout 時，技能檔開頭的限制段要求「說明略過了哪些步驟」，和 trace 的「讀者看不出紀錄有缺」互相矛盾。

第一輪品質關卡另外找到兩處，同樣是兩份說法不一致：

- `CONTRIBUTING.md` 寫「屬於某個變更的提交」都用 `speclink(<change-name>)`，本 repo 的指引檔只要求封存變更的提交這樣寫。照前者寫的一般提交，會被發版技能當成封存的變更。
- commit 與 apply-with-worktree 各寫了一份提交訊息的規則，文字已經有小差異，之後改一份容易漏掉另一份。

## Root Cause

- commit 的格式從引擎第一版就寫死，沒有考慮專案有自己的規範。worktree 技能後來各自寫了一種說法。
- 分叉前言只處理「沒給變更名時不要問」，沒有涵蓋後面步驟的提問。
- trace 的規格「降級不可見原則」把兩件事當成一件：某一種紀錄缺了但別處有答案，以及全部查完都沒有答案。當初的討論（feature-provenance-skill）只裁定了前一種。
- Plan Mode 提醒與施壓用語是第一版留下的內容，之後沒有人回頭檢查。

## Proposed Solution

- **提交訊息**：專案的指引檔（例如 CLAUDE.md、AGENTS.md）寫明提交規範時，主旨的格式與語言照專案的；沒有寫明才用 `speclink(<change-name>): <summary>`。內文固定保留 `Change:` 與 `Tasks:` 兩行，封存時加 `Archived: yes`。apply-with-worktree 的兩處提交用同一條規則。
- **drift 與 analyze**：在 Claude 版的分叉前言加一條規則——遇到要使用者選的步驟，在報告結尾列出選項，由主對話問使用者。技能內文與其他工具的版本不變。
- **trace**：從別處找到答案時照常回答，不描述答案是怎麼找到的；全部查完仍沒有答案的地方，直接說沒有找到並列出查過哪些地方。禁用字清單拿掉。反查提交改成比對整段訊息。
- **propose 的 Plan Mode 提醒**：整句刪除。
- **施壓用語**：改成直接說要檢查什麼。
- **兩個技能共用同一份規則**：主旨與內文的規則各只有一份來源，渲染進 commit 與 apply-with-worktree，兩邊的文字逐字相同。
- **本 repo 的指引檔**：寫明封存變更的提交主旨沿用 `speclink(<變更名>): …`，讓發版技能照舊認得封存的變更。
- **CONTRIBUTING.md**：改成只有封存變更的提交用 `speclink(<change-name>)` 主旨，變更的其他提交照 Conventional Commits。
- 技能資產版本進一版，golden 與 assets.lock 同批更新；流程說明文件（中英兩版）的 commit 與 trace 兩節補上新的行為。

### 目標使用者與使用情境

- 透過 AI agent 開發的開發者，在 commit、apply-with-worktree、drift、analyze、trace、propose、apply 各階段執行對應的技能。
- 有自己提交規範的專案：commit 技能不再和專案規範打架。
- 接手不熟功能的人（含 PO 與 PM）用 trace 問來由：查不到理由時會直接知道，而不是讀到一個猜的理由。

### 三種形態下的結果

| 改動 | 本機 repo | 連到遠端的 checkout | 沒有本機規格檔的內嵌宿主 |
| --- | --- | --- | --- |
| 提交訊息的規則 | 可用 | 可用（提交只含程式碼，訊息規則相同） | 不適用：沒有 checkout 就沒有提交 |
| 分叉只回報選項 | 可用（只有 Claude 版） | 可用（只有 Claude 版） | 不適用：宿主用的 neutral 版本沒有分叉前言，照技能內文提問 |
| trace 說明沒有找到的地方 | 可用 | 可用 | 可用；沒有 git 時略過反查，並照限制段說明略過的步驟 |
| Plan Mode 提醒與施壓用語 | 可用 | 可用 | 施壓用語可用；neutral 版本本來就沒有 Plan Mode 那句 |

### 相容性影響

- CLI 的指令、旗標、exit code、人眼輸出與 `--json` 欄位都不變。
- `instructions <verb> --skill` 印出的技能內文會變，golden 刻意同批更新。
- 有寫提交規範的專案，更新技能後 `/speclink-commit` 產生的主旨會改用專案的格式。用主旨 `speclink(` 篩選提交的腳本要改看內文的 `Change:` 行，或在專案指引檔寫明沿用這個格式。
- 使用者執行 `speclink update` 後拿到新內文，不需要遷移。
- 設定欄位：不新增、不變更。

### 影響的技能與工具

- 技能：speclink-commit、speclink-apply-with-worktree、speclink-trace、speclink-drift、speclink-analyze、speclink-propose、speclink-apply。
- 工具：claude、codex、copilot、pi、cursor 與自訂描述子，由同一份原稿渲染。drift 與 analyze 的改動只出現在 claude。

## Success Criteria

- 專案指引檔寫明 Conventional Commits 加繁體中文時，`/speclink-commit` 的計畫顯示 `feat(auth): 新增 GitHub 登入` 這種主旨，內文仍有 `Change:` 與 `Tasks:`；沒有寫明時主旨維持 `speclink(<change-name>): <summary>`。
- Claude 版的 drift 與 analyze 技能檔寫明在報告結尾列出選項、由主對話問；codex 版的 drift 技能檔除了版號行以外逐字不變。
- trace 技能檔寫明查遍來源仍沒有答案時列出沒有找到的地方，不含禁用字清單，反查提交時比對整段訊息。
- 五種內建工具的 propose 技能檔都不含「Codex Plan Mode」；propose 與 apply 不含上述三句施壓用語。
- 同一個工具的 commit 與 apply-with-worktree 技能檔，主旨規則與內文規則的文字逐字相同。
- `CONTRIBUTING.md` 與 `AGENTS.md` 對提交主旨的說法一致：只有封存變更的提交用 `speclink(…)`。
- `cargo test -p speclink-core --test it` 通過，強調字登記上限不調高。

## Impact

- Affected specs: commit-skill、worktree-apply-skill、trace-skill、skill-authoring（全部是既有規格；技能內容契約已由這四份涵蓋，不需要新規格。另外對照過 release-skill：它以 `speclink(<變更名>): …` 主旨認出封存變更，由本 repo 的指引檔維持，規格不改）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/commit.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-pre.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-post.md
    - crates/engine/speclink-core/assets/skills/trace.md
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/apply.md
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/engine/speclink-core/tests/golden/claude.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md
    - crates/engine/speclink-core/tests/golden/codex.snapshot.md
    - crates/engine/speclink-core/tests/golden/copilot.snapshot.md
    - crates/engine/speclink-core/tests/golden/cursor.snapshot.md
    - crates/engine/speclink-core/tests/golden/pi.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md
    - speclink/specs/trace-skill/spec.md
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - .claude/CLAUDE.md
    - AGENTS.md
    - CONTRIBUTING.md
  - New: (none)
  - Removed: (none)
