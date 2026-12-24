## Why

階段之間的停頓大多得到同一個答案。近一個月兩個專案的 129 題提交與封存確認全部選了第一個選項；使用者有 17 次直接把封存與提交兩個指令打在一起；41 次討論有 36 次接著開提案；提案寫完後約有 50 則訊息在處理提交文件。這些停頓沒有帶來新的決定，只有等待。

這個變更把「已知會接著做」的步驟收成一個選項：使用者看得到完整內容、答一次，技能就做到下一個真正需要決定的地方。

這個變更來自討論 sdd-workflow-friction 的 cut 2。目標使用者是透過 AI agent 開發的開發者，情境有兩段：品質關卡乾淨之後的收尾，以及討論有了結論之後到提案寫完。

## What Changes

- `/speclink-quality` 的乾淨輪新增一個收尾選項：
  - 主 checkout：「蓋章＋封存＋提交」。
  - worktree 內：「蓋章＋提交」，封存留到合併之後。
  - 詢問之前先把封存後的提交清單與提交訊息完整列出；選了就不再分別確認。
  - 還有未勾的手動任務、封存前檢查有需要使用者決定的提示，或收尾後沒有檔案要提交時，只提供「只蓋章」並說明原因。
- 實際的檔案與列出的不同時，技能停下來重新確認，不逕自提交。
- `/speclink-commit` 的確認閘門接受由品質關卡停頓處轉交的確認，前提是計畫與訊息已在那裡完整輸出。提交只含使用者確認過的檔案，先前已暫存的其他檔案不會被帶進去；直接執行時也一樣。
- `/speclink-discuss` 在討論全部定案、結論已寫好之後，提供「開提案」選項；還有結論沒處理的問題時不提供。
- 提案全部寫完後，只問一次要不要提交這次產生的文件（變更文件與討論記錄），清單與訊息先列出。
- 不自動推送。原有的「只蓋章」、先提交等 CI 的提醒，以及單獨使用提交或封存技能時的確認都保留。

## Capabilities

### New Capabilities

（無。第 3 步掃描到的相關既有規格是 quality-skill、commit-skill、discuss-skill、propose-skill、archive-skill 與 skill-routing，要改的行為都已有條文。）

### Modified Capabilities

- `quality-skill`: 收尾新增一次做完蓋章、封存與提交的選項。
- `commit-skill`: 確認閘門可由品質關卡停頓處的確認滿足；內容不同時重新確認。
- `discuss-skill`: 結論後的交棒由「只建議」改為全部定案時提供開提案選項。
- `propose-skill`: 新增提案寫完後問一次要不要提交文件。
- `skill-routing`: 交棒規則補上「使用者在同一次執行中明確選擇接續」的例外。

## Impact

- 影響的 crate：speclink-core（技能原稿、資產版號、golden 與測試）。不改 speclink-cli、speclink-host、speclink-server、桌面 app。
- 影響的技能：speclink-quality、speclink-commit、speclink-discuss、speclink-propose。影響所有產生技能檔的工具（Claude、Codex、Copilot、Cursor、Pi 與自訂工具）；專案執行 `speclink update` 後生效。
- 三種形態：
  - 本機 repo：全部可用。
  - 連到遠端的 checkout：「蓋章＋封存＋提交」可用，封存在 Server 上執行，提交只含程式碼；程式碼都已提交時只提供「只蓋章」；提案寫完後不問要不要提交文件，因為文件不在這個 checkout。
  - 沒有本機規格檔的內嵌宿主：討論到提案的接續可用；提交相關的選項在沒有程式碼 checkout 時不適用，因為沒有可以提交的檔案。
- 相容性影響：不新增或變更任何 CLI 指令、旗標、stdin、exit code、`--json` 輸出或設定欄位。生成的技能檔內容改變，資產版號進一版。
- Affected specs: quality-skill、commit-skill、discuss-skill、propose-skill、skill-routing
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/quality.md
    - crates/engine/speclink-core/assets/skills/commit.md
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/propose-cuts.md
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - docs/workflow.md
    - docs/workflow.zh-TW.md
  - New:
    - crates/engine/speclink-core/assets/skills/propose-commit.md
  - Removed: （無）
- crates/engine/speclink-core/tests/golden 底下的技能快照與本 repo 各工具的技能檔會一併重新產生。
- 前置變更：propose-write-all-cuts 讓 propose 一次寫完結論規劃的各刀，本變更的「開提案」選項直接用它；原本規劃在這裡的「一次開完各刀」已移到該變更（討論 propose-all-ready-cuts）。
- 前置變更：quality-uninterrupted-loop 改同一份 quality 原稿與同一條「兩站時序的編排行為」，本變更的 delta 以它封存後的內容為底。
