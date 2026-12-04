## Why

前一個變更 conversation-wording-setting 讓全部技能有了「白話」的共用規則，但 discuss、propose、ingest、archive 四個技能內文裡示範「怎麼對使用者說話」的範例，全是函式名與檔案路徑；AI 照範例學，白話規則會被範例拉回去。另外，這四個技能的收尾摘要只報變更名稱、文件清單與驗證結果，使用者（尤其不寫程式的 PO、PM）看完不知道「這個變更到底會改變什麼」。

這是討論 non-engineer-stages 結論的第三個變更（cut 3），建在 conversation-wording-setting 之上。

## What Changes

- **discuss 的對話範例改成白話**：假設清單、提問、追問三類範例改用白話示範，並附一句說明「技術用語時同一條怎麼講」。假設清單照樣每條都有做法、依據、猜錯的後果；精確的位置照樣寫進討論記錄。標籤用對話的語言。記錄格式的範例不動。
- **discuss 的介面深度檢查在白話時安靜地做**：四個問題照樣檢查，答案照樣寫進記錄；對話裡只回報結論。
- **propose 與 ingest 的收尾摘要多報四件事**：會改變哪些行為、不做什麼、還有幾個沒決定的問題、哪些事要人親手做。白話與技術都適用。
- **archive 的收尾摘要多報一件事**：哪些行為從現在起是正式規格。白話與技術都適用。
- **archive 問使用者的每一組選項**：每個選項加一句後果，並標出建議的選項。
- **同批更新文件**：流程說明（中英兩版）裡 discuss、propose、ingest、archive 四節對「會問什麼、完成時回報什麼」的描述；入門文件（中英兩版）對應的段落。

### 目標使用者與使用情境

- 團隊裡的 PO、PM：在 discuss 回答假設與提問、在 propose／ingest／archive 看收尾摘要並做選擇。
- 透過 AI agent 開發的開發者：收尾摘要直接講出行為的改變，不用自己打開文件比對。
- 對應的階段：discuss、propose、ingest、archive 四個技能。

### CLI 與設定欄位

- CLI：不新增、不變更任何指令、旗標、stdin 與 exit code。
- 設定欄位：不新增。白話或技術由前一個變更的 conversation 決定。

### 影響的技能與工具

- 技能：speclink-discuss、speclink-propose、speclink-ingest、speclink-archive。其他技能的內文不動。
- 工具：claude、codex、copilot、pi、cursor 與自訂描述子，全部一起變（同一份原稿渲染）。

### 相容性影響

- 四個技能檔的內文改變，技能資產版本要進版，golden 與 assets.lock 同批更新。使用者執行 speclink update 後拿到新內文。
- CLI 的人眼與 --json 輸出都不變。
- 技能的步驟、會執行的指令、會寫入的記錄格式都不變；只改「對使用者怎麼說」與「收尾報什麼」。
- 既有使用者不需要遷移。

### 三種形態

- 本機 repo：可用。
- 連到遠端的 checkout：可用。四個技能的摘要要用到的資料（規格差異、設計的未決問題、任務清單）都經既有的動詞讀取，遠端模式同樣讀得到。
- 沒有本機規格檔的內嵌宿主：可用。以 instructions --skill 取原稿的宿主拿到同一份新內文。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `discuss-skill`: 新增「對話範例依對話用語示範」與「白話時介面深度檢查只回報結論」。
- `propose-skill`: 新增收尾摘要要回報的四件事。
- `ingest-skill`: 新增收尾摘要要回報的四件事。
- `archive-skill`: 新增收尾摘要列出成為正式規格的行為，以及詢問的選項附後果與建議。

掃描結果：四個技能的規格都已存在。它們現有的需求沒有任何一條規定對話範例的字面或收尾摘要的項目（最接近的是 discuss-skill「interview 每題附建議答案與 Evidence」與 archive-skill「封存完成後的收尾提交提醒」，兩者都不必改），所以全部用新增需求，不修改既有需求。

## Impact

- Affected specs: discuss-skill、propose-skill、ingest-skill、archive-skill
- Affected crates／apps：speclink-core（技能原稿、資產版本、golden）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/ingest.md
    - crates/engine/speclink-core/assets/skills/archive.md
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - docs/getting-started.md
    - docs/getting-started.zh-TW.md
  - New: (none)
  - Removed: (none)
