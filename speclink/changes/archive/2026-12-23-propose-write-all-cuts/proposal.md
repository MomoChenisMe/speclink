## Why

一份討論的結論規劃了好幾刀時，`/speclink-propose` 常常只開出一部分就停下，使用者要再開口才會繼續。2026-11-23 之後開始轉出的 11 份多刀討論裡，有 5 份中途停下；其中 3 份使用者一催就全部寫完並通過驗證，表示停下的當時就寫得出來。

原因有兩個。技能的流程以一個變更為單位，沒有寫剩下的要接著開。技能也把「開工要等前一刀」和「寫提案要等前一刀」混在一起，模型就自己決定先不寫。

這個變更來自討論 propose-all-ready-cuts 的 cut 1。目標使用者是透過 AI agent 開發的開發者，情境是討論有了結論、要用 `/speclink-propose --from-discussion` 把各刀轉成提案的時候。

## What Changes

- `/speclink-propose --from-discussion` 沒有指名哪一刀時，一次寫完所有還沒轉出的刀，不先詢問要寫幾刀；指名時只寫指名的刀。
- 只有內容現在還寫不出來的刀才先等。等什麼由 `/speclink-discuss` 寫進結論，propose 照標記跳過，收尾時列出每一刀在等什麼。
- 建立變更、記錄前置關係與最後一刀的 `--last` 都由主對話逐一執行。
- 各刀的文件由主對話依序寫；要沿用後面那一刀的決定時，先寫後面那一刀。
- 全部寫完後核對各份提案有沒有互相矛盾，再輸出每個變更的收尾摘要與一次執行順序。
- 要改的需求，另一個進行中的變更也在改時，以那個變更的新內文為底，避免封存時互相蓋掉；沒有分刀的提案也先查。
- `/speclink-apply` 開工前核對 delta 規格與正式規格，內容過期時先補上再開始第一個任務；補寫之後重新核對一次。
- 上次已建立變更、文件卻沒寫完的刀，下次執行時接著寫完；剩下的刀都先等時也一樣。
- 指名的刀前置還沒轉出時照樣寫完；某一刀寫不成時，不相關的刀照常寫完。
- `/speclink-improve` 的結論用同一套先等的標記。

## Capabilities

### New Capabilities

（無。第 3 步掃描到的相關既有規格是 propose-skill、discuss-skill、change-plan、skill-routing 與 spec-validation。前三份已經涵蓋轉出、結論的寫法與 apply 開工前的守門，這次在裡面加需求；後兩份不變。）

### Modified Capabilities

- `propose-skill`: 新增一次寫完各刀、逐一建立、依序寫文件、寫完核對與同一條需求的寫法；最後一刀的判定改看還有沒有刀沒轉出。
- `discuss-skill`: 新增先等的刀在結論裡的標記。
- `change-plan`: 新增 apply 開工前核對 delta 規格與正式規格。
- `improve-skill`: 新增改進結論標出先等的刀；分期立案的說明不再寫成前一刀封存後才轉出下一刀。

## Impact

- 影響的 crate：speclink-core（技能原稿、渲染、資產版號、golden 與測試）。不改 speclink-cli、speclink-verbs、speclink-host、speclink-server 與桌面 app。
- 影響的技能：speclink-propose、speclink-discuss、speclink-improve、speclink-apply，以及和 apply 共用本體的 speclink-apply-with-worktree。影響所有產生技能檔的工具（Claude、Codex、Copilot、Cursor、Pi 與自訂工具）；專案執行 speclink update 後生效。
- 三種形態：
  - 本機 repo：全部可用。
  - 連到遠端的 checkout：全部可用。建立變更、寫文件、驗證與讀正式規格都走既有的遠端動詞。
  - 沒有本機規格檔的內嵌宿主：一次寫完各刀與先等的標記可用，improve 的標記也可用；apply 開工前的核對在沒有程式碼 checkout 時不適用，因為 apply 本身就不在那裡執行。
- 相容性影響：不新增或變更任何 CLI 指令、旗標、stdin、exit code、`--json` 輸出或設定欄位。生成的技能檔內容改變，資產版號進一版。既有的討論結論沒有先等的標記，會被當成全部可以寫。
- Affected specs: propose-skill、discuss-skill、change-plan、improve-skill
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/apply.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-pre.md
    - crates/engine/speclink-core/assets/skills/improve.md
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/it/main.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - integrations/claude-code/skill-evals/evals/fixtures.sh
    - integrations/claude-code/skill-evals/evals/propose-from-discussion/scaffold.sh
    - speclink/changes/workflow-stage-chaining/design.md
  - New:
    - crates/engine/speclink-core/assets/skills/propose-cuts.md
    - crates/engine/speclink-core/assets/skills/cut-waits.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/case.yaml
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/prompt.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/scaffold.sh
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/graders/writes-first-cut.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/graders/writes-second-cut.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/graders/leaves-waiting-cut.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/graders/keeps-both-links.md
    - integrations/claude-code/skill-evals/evals/propose-writes-all-cuts/graders/keeps-hold.md
  - Removed: （無）
- crates/engine/speclink-core/tests/golden 底下的技能快照與本 repo 各工具的技能檔會一併重新產生。
- 這個變更排第一個做。workflow-stage-chaining 原本也規劃了一次開完各刀，那一段移到這裡，它的文件同步改掉；quality-uninterrupted-loop 與它動到同一批測試、文件與資產版號，排在這個變更之後。
