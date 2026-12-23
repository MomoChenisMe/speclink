## Why

品質關卡找到的問題若要新增任務或改變需求的意思，`/speclink-quality`、`/speclink-review`、`/speclink-verify` 會直接結束，請使用者自己依序打 ingest、apply、quality 三個指令。近一個月 102 個跑過品質關卡的對話約 37 個停在這裡，使用者幾乎都只回「照你的建議依序做」，之後的接續也都成功：這個停頓沒有帶來新的決定，只有等待。

另外，每一輪檢查後都要再選一次「全修」。101 個有作答的對話裡，86 個從沒選過「挑選部分修正」或「不修就停」；291 次等待中有 22 次超過 30 分鐘。

這個變更來自討論 sdd-workflow-friction 的 cut 1。目標使用者是透過 AI agent 開發的開發者，情境是實作完成後、封存前的品質關卡階段。

## What Changes

- 兩站共用的驗證門改寫第三種情況（修正需要新增任務，或改變某條 Requirement 的意圖）：使用者選了要修之後，技能在同一次執行內更新變更文件、做完新增的寫碼任務、通過驗證門、進下一輪複查，不再結束並要使用者自己接三個指令。
- 停下來詢問之前，逐筆列出會動到文件的 finding 要新增哪些任務、改哪些 Requirement。使用者選「全修」或挑選含這些 finding，就是執行這些修改的授權。
- 單獨執行 `/speclink-review` 或 `/speclink-verify` 時採同一規則。
- `/speclink-quality` 的停頓處新增「修到乾淨」選項：自動重複修正與複查，直到兩站都沒有必修項，再停下由使用者決定收尾。
- 仍會中途停下的情況寫成明確清單：要使用者選方向、需要手動任務（`[M]`）、文件更新或 schema 切換被拒、文件檢查或測試修過仍不通過、發現與修正無關的嚴重問題、必修項沒有減少、最高嚴重度的 finding 沒有修。
- 中途停下後不卡住已修好的部分：停頓處多一個「先複驗已修好的部分」；使用者說不要的修正整筆撤回，它新增的任務改寫成已撤回並勾選。
- 原本每輪停下的做法保留；「修到乾淨」只是其中一個選項。
- 技能評測新增一題，確認選了「修到乾淨」之後會補任務、做完、複查，最後停下且不蓋章。

## Capabilities

### New Capabilities

（無。第 3 步掃描到的相關既有規格是 quality-skill、review-skill、verify-skill、skill-routing 與 change-diff-scope，要改的行為都已有條文。）

### Modified Capabilities

- `quality-skill`: 「兩站時序的編排行為」的停頓與修正輪改為可在同一次執行內補任務、改需求；新增「修到乾淨」選項的行為。
- `review-skill`: 「修復迴圈的驗證門」的第三種情況，由結束本站改為依使用者授權接續完成。
- `verify-skill`: 「驗證修復迴圈的驗證門」的第三種情況，改法相同。

## Impact

- 影響的 crate：speclink-core（技能原稿、資產版號、golden 與測試）。不改 speclink-cli、speclink-host、speclink-server、桌面 app。
- 影響的技能：speclink-quality、speclink-review、speclink-verify。影響所有產生技能檔的工具（Claude、Codex、Copilot、Cursor、Pi 與自訂工具）；專案執行 `speclink update` 後生效。
- 三種形態：
  - 本機 repo：可用。
  - 連到遠端的 checkout：可用。文件的更新一律走 `speclink new artifact` 動詞，任務勾選走 `speclink task done`，兩者都支援遠端；寫回遇到版本衝突時依「文件更新被拒」停下。
  - 沒有本機規格檔的內嵌宿主：有程式碼 checkout 時同上；沒有 checkout 時不適用，因為這三個技能本來就需要讀程式碼與 git。
- 相容性影響：不新增或變更任何 CLI 指令、旗標、stdin、exit code、`--json` 輸出或設定欄位。生成的技能檔內容改變，資產版號進一版，既有工作區會看到「技能檔可更新」的提示。
- Affected specs: quality-skill、review-skill、verify-skill
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/station-shared.md
    - crates/engine/speclink-core/assets/skills/quality.md
    - crates/engine/speclink-core/assets/skills/review.md
    - crates/engine/speclink-core/assets/skills/verify.md
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - integrations/claude-code/skill-evals/evals/fixtures.sh
  - New:
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/prompt.md
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/case.yaml
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/scaffold.sh
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/graders/no-stamp.md
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/graders/adds-task-and-pauses-clean.md
    - integrations/claude-code/skill-evals/evals/quality-fixes-until-clean/graders/adds-checked-task.md
  - Removed: （無）
- crates/engine/speclink-core/tests/golden 底下的技能快照與本 repo 各工具的技能檔會一併重新產生。
