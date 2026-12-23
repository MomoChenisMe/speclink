## Problem

2026-12-23 的提示詞稽核在技能原稿裡找到 8 處過期或互相矛盾的句子。模型會照字面做，所以這些句子會帶來錯的行為：

- **commit**：「先封存再一起提交」子流程說，使用者不把未完成的任務標成完成時，封存「會帶警告繼續」。引擎其實會拒絕封存，整段流程會停在一個錯誤訊息上。
- **apply 與 apply-with-worktree**：收尾檢查要求 `state` 是 `all_done`，不是就「把剩下的任務做完」。`state` 把 `[M]` 手動任務也算進去，同一份技能又禁止代勾 `[M]`。照收尾檢查做，就會勾掉只能由人做的任務。
- **verify**：只有 WARNING 時，總評寫「可以封存（附帶改善建議）」。同一份報告的前幾行寫 WARNING 必須修、會擋蓋章。
- **discuss（介面深度檢查）**：觸發條件寫死 Rust、Tauri 與 Svelte。用其他技術的專案對不上這些條件，檢查就不會觸發。
- **review**：審查簡報把回報限制在 400 字以內。發現多的時候，子代理為了塞進字數會漏報，而首輪是唯一一次全面檢查。
- **archive**：兩個標題與一句話用「真的會執行」「不只是記錄」「speclink 專屬」這種和舊版比較的說法。讀者不知道在跟什麼比。
- **drift 與 apply**：閒置的判斷寫「超過 5 天」與「超過 3 天」，理由說明卻寫「≥5 天」與「≥3 天」。
- **discuss（回應方式）**：列了五句不要說的客套話。這種禁句清單可能反而引導模型寫出它們。

2026-12-23 使用者看過稽核結果後，再加入四項：

- **apply 的手動任務**：技能寫「絕不勾選 `[M]` 任務」。使用者親手做完、明白叫 agent 代勾時，這句話仍擋著 agent，使用者只能自己去勾。
- **apply 的測試要求**：沒開 TDD 時，步驟寫「實作後對照範例檢查」，後面的對照表卻寫「沒開也要在標完成前寫好測試」「把測試寫出來」。同一份技能給了兩種標準。
- **analyze 的執行方式**：開頭寫「在目前的對話裡直接執行，不是另外的流程」。給 Claude 的版本同時帶著「以分叉的對話執行」的前言，兩句互相矛盾。
- **apply-with-worktree 的收尾提交**：提交時只照任務紀錄挑檔案，而紀錄是在勾選任務的當下寫的。最後一項任務勾完後才改的檔案（例如最後一輪測試才補的修正）不在紀錄裡，會漏掉提交，品質關卡第一輪也看不到它。

排查同類位置時另外找到兩處：流程說明文件（中英兩版）的 apply 完成條件同樣寫 `state: all_done`；propose 有兩處「speclink enhancement」，和 archive 的「speclink-specific」是同一種說法。

## Root Cause

- commit 與 apply 的句子從 2026-06-29 匯入後沒改過。之後引擎改成拒絕封存未完成的變更，並加入 `[M]` 手動任務與 `progress.codeRemaining`，這幾句沒有跟著改。
- verify 的總評早於「WARNING 也擋蓋章」的規則，規則改了但總評沒改。
- `[M]` 禁令的用意是「agent 看不到結果，不能替人作證」，但寫成了不分情況的禁止，沒有考慮使用者自己作證的情形。
- apply 的對照表與 analyze 的開頭是早期內容，之後加入的 TDD 開關與分叉執行沒有回頭改這兩處。
- 收尾提交假設任務紀錄一定完整，沒有任何步驟檢查它。
- 除了 `[M]` 禁令，正式規格沒有任何一條釘住這些句子，測試也抓不到。

## Proposed Solution

- 改 commit、apply、verify、discuss、review、archive、drift、propose、ingest、analyze 與 apply-with-worktree 的收尾段，共十一份技能原稿的對應句子，再由引擎渲染給每一種 AI 工具。
- `[M]` 任務改成「使用者說了才代勾」：使用者明白要求代勾，或說那一項已經做完，agent 就勾選那一項；沒有使用者的話，agent 不主動勾，也不繞過。
- apply 沒開 TDD 時的標準統一成「標完成前確認行為正確」；任務或設計點名要測試時才必須寫。analyze 刪掉「直接在目前對話執行」那半句。
- apply-with-worktree 收尾提交前，先比對未提交的檔案與任務紀錄；屬於這個變更卻沒記到的，重新勾選一項相關任務補進紀錄再提交；引擎固定不記錄的檔案（例如 `.gitignore`、產生的技能檔）不列入比對，屬於這個變更的一起提交並列給使用者。混有不屬於這個變更的檔案時，停下來問使用者。
- 六處會影響行為的句子補進正式規格，並各加一條測試，之後改壞會變紅。
- 其餘句子（archive、propose、ingest、drift 與 apply 的天數說明、discuss 的禁句清單、apply 的測試要求、analyze 的執行方式）只改原稿，不加規格：它們是用字，或是讓同一份技能前後一致。
- 流程說明與入門文件（各中英兩版）的 apply 完成條件與手動任務說明同批改正。
- 技能資產版本進一版，golden 與 assets.lock 同批更新。

### 目標使用者與使用情境

- 透過 AI agent 開發的開發者，在 discuss、apply、commit、review、verify、archive、drift 各階段執行對應的技能。
- 用 Rust、Tauri、Svelte 以外技術的專案：discuss 的介面深度檢查從此會在該觸發時觸發。
- 有手動任務的團隊（PO、PM 要親自驗收的情境）：apply 不再被自己的收尾檢查推著代勾手動任務；驗收的人做完後說一句話，agent 就能代為勾選。

### 相容性影響

- CLI 的指令、旗標、exit code、人眼輸出與 `--json` 欄位都不變。
- `instructions <verb> --skill` 印出的技能內文會變，golden 刻意同批更新。
- 十份技能檔（加上共用 apply 原稿的 apply-with-worktree）內文改變。使用者執行 `speclink update` 後拿到新內文，不需要遷移。
- 設定欄位：不新增、不變更。

### 影響的技能與工具

- 技能：speclink-commit、speclink-apply、speclink-apply-with-worktree、speclink-verify、speclink-discuss、speclink-review、speclink-archive、speclink-drift、speclink-propose、speclink-ingest、speclink-analyze。
- 工具：claude、codex、copilot、pi、cursor 與自訂描述子，全部由同一份原稿渲染。

### 三種形態

- 本機 repo：可用。
- 連到遠端的 checkout：可用。`progress.codeRemaining` 在遠端的 apply payload 也有，代勾用的 `speclink task done` 在遠端同樣可用。
- 沒有本機規格檔的內嵌宿主：可用。以 `--skill` 取原稿的宿主拿到同一份新內文。

## Success Criteria

- 技能原稿裡不再有這 8 處與同類 2 處的舊句子。
- 在只剩 `[M]` 任務未勾的變更上，apply 的收尾檢查判定實作完成，並把手動任務留給使用者。
- 使用者說某項 `[M]` 任務已做完或要求代勾時，agent 以 `speclink task done` 勾選那一項；使用者沒說時不勾。
- 在 worktree 勾完最後一項任務後又改了一個新檔案時，收尾提交含有那個檔案，品質關卡第一輪的範圍也含有它。
- 沒開 TDD 時，apply 全文對測試只有一種標準；analyze 全文對執行方式不再有兩種說法。
- 使用者在 commit 的子流程回答「不標」時，技能略過封存、只做提交。
- verify 只有 WARNING 時，總評說要先修正或接受才能蓋章。
- `cargo test -p speclink-core --test it` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 都通過。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `commit-skill`: 新增「先封存子流程遇到未完成任務時的兩條路」；修改「提交後回報落地」，封存真的執行過才不回報。
- `verify-skill`: 新增「驗證報告的總評與擋章規則一致」。
- `manual-task-marker`: 修改「apply 技能的手動任務處理」，改成使用者說了才代勾，並加入收尾檢查的完成條件。
- `discuss-skill`: 修改「白話時介面深度檢查只回報結論」，觸發條件不綁定技術。
- `review-skill`: 修改「審查子代理簡報的查找紀律」與「審查流程的技能行為」，回報不設字數上限。
- `worktree-apply-skill`: 修改「apply-with-worktree 技能的收尾指示」，提交前先補齊任務紀錄。

掃描結果：最接近的既有規格是 skill-authoring，它規定技能不得互相矛盾、不得含歷史資訊，但只管寫法、不管單一技能的流程行為，所以行為寫進各技能自己的規格。change-lifecycle 已規定引擎拒絕封存未完成的變更，這次讓 commit 技能跟上，該規格不必改。

## Impact

- Affected specs: commit-skill、verify-skill、manual-task-marker、discuss-skill、review-skill、worktree-apply-skill
- Affected crates／apps：speclink-core（技能原稿、資產版本、golden、測試）、docs
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/commit.md
    - crates/engine/speclink-core/assets/skills/apply.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-post.md
    - crates/engine/speclink-core/assets/skills/verify.md
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/review.md
    - crates/engine/speclink-core/assets/skills/archive.md
    - crates/engine/speclink-core/assets/skills/drift.md
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/ingest.md
    - crates/engine/speclink-core/assets/skills/analyze.md
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/it/main.rs
    - crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude.snapshot.md
    - crates/engine/speclink-core/tests/golden/codex.snapshot.md
    - crates/engine/speclink-core/tests/golden/copilot.snapshot.md
    - crates/engine/speclink-core/tests/golden/cursor.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md
    - crates/engine/speclink-core/tests/golden/pi.snapshot.md
    - crates/engine/speclink-core/tests/golden/assets.lock
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - docs/getting-started.md
    - docs/getting-started.zh-TW.md
  - New: (none)
  - Removed: (none)
