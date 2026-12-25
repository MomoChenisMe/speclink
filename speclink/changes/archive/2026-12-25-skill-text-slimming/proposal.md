## Why

最長的五個技能每次叫用都要讀進數千字。同一條規則用不同的話講了兩三次，讀的人與模型都要自己判斷哪一處才算數，之後修改也容易漏改其中一處。其他規格驅動工具近期的方向也是精簡技能文字。

這個變更來自討論 sdd-workflow-friction 的 cut 4。使用者的條件是：希望的步驟、流程、規則、規範不能因為精簡而跑掉。目標使用者是每天使用這五個技能的開發者，情境是技能的行為完全照舊、只有文字變短。

這個變更不改變正式規格承諾的任何行為：只刪重複的陳述、多餘的例子與解釋，每一條步驟、規則、守門與提問都保留。規格逐字釘住的文字不動；要刪改任何一條規則都先問使用者。已檢查的正式規格：

- speclink/specs/skill-authoring/spec.md（寫法規範第 1 條要求每條規則只完整陳述一次，第 9 條禁止為縮短而濃縮判斷標準；這次是照它執行）
- speclink/specs/skill-routing/spec.md
- speclink/specs/discuss-skill/spec.md
- speclink/specs/propose-skill/spec.md
- speclink/specs/worktree-apply-skill/spec.md
- speclink/specs/manual-task-marker/spec.md
- speclink/specs/review-skill/spec.md
- speclink/specs/verify-skill/spec.md
- speclink/specs/verb-contract/spec.md
- speclink/specs/change-plan/spec.md（apply 挑選變更與守門）
- speclink/specs/discussion-docs/spec.md（discuss 的 slug 與關聯）
- speclink/specs/capability-naming-guard/spec.md（propose 的名稱對照）
- speclink/specs/context-projection/spec.md（apply 與 verify 讀投影）

## What Changes

- 精簡五個技能的原稿：discuss、propose、apply-with-worktree（含 apply 本體）、review、verify。
- 每份改過的原稿附一份對照清單，列出沒有逐字留下的內容去了哪裡：新稿的哪一句、或刪除的理由；其餘由檢查指令確認逐字保留。清單隨變更封存。
- 刪除的內容在升版前一次列給使用者確認。
- 評測套件為 discuss、propose、apply、review、verify 各補一題，守住目前沒有題目涵蓋的停下點。

技能的叫用方式、參數、停下點、選項、產出格式都不變。

## Impact

- 影響的 crate：speclink-core 的技能原稿、資產版號與 golden。沒有程式邏輯的改動。
- 沒有 CLI 指令、旗標、stdin、exit code 或設定欄位的改動。
- 影響的技能：speclink-discuss、speclink-propose、speclink-apply、speclink-apply-with-worktree、speclink-review、speclink-verify，所有產生技能檔的工具都適用；`speclink update` 後生效。
- 三種形態：
  - 本機 repo：技能文字變短，行為不變。
  - 連到遠端的 checkout：相同，條件區塊的兩種渲染都要核對。
  - 沒有本機規格檔的內嵌宿主：相同，宿主更新套件後取得新的技能文字。
- 相容性影響：沒有。逐字比對技能內文的外部工具會看到文字不同。
- Affected code:
  - New:
    - speclink/changes/skill-text-slimming/inventory/check.mjs
    - speclink/changes/skill-text-slimming/inventory/check.test.mjs
    - speclink/changes/skill-text-slimming/inventory/review.md
    - speclink/changes/skill-text-slimming/inventory/verify.md
    - speclink/changes/skill-text-slimming/inventory/propose.md
    - speclink/changes/skill-text-slimming/inventory/discuss.md
    - speclink/changes/skill-text-slimming/inventory/apply.md
    - speclink/changes/skill-text-slimming/inventory/apply-worktree-post.md
    - speclink/changes/skill-text-slimming/inventory/removed.md
    - speclink/changes/skill-text-slimming/inventory/unsure.md
    - integrations/claude-code/skill-evals/evals/discuss-document-triage/prompt.md
    - integrations/claude-code/skill-evals/evals/propose-asks-when-vague/prompt.md
    - integrations/claude-code/skill-evals/evals/apply-stops-when-blocked/prompt.md
    - integrations/claude-code/skill-evals/evals/review-refuses-unfinished-tasks/prompt.md
    - integrations/claude-code/skill-evals/evals/verify-midflight-no-ticket/prompt.md
  - Modified:
    - integrations/claude-code/skill-evals/evals/fixtures.sh
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/apply.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-post.md
    - crates/engine/speclink-core/assets/skills/review.md
    - crates/engine/speclink-core/assets/skills/verify.md
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
  - Removed: （無）
- 每個新評測題目的資料夾另含 case.yaml、scaffold.sh 與 graders；crates/engine/speclink-core/tests/golden 底下的技能快照與本 repo 各工具的技能檔會重新產生。
- 前置變更：stamp-survives-merge 改 review、verify 與共用段落；workflow-stage-chaining 改 discuss 與 propose。
