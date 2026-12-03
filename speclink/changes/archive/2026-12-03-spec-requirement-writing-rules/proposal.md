## Why

規格是給人讀的：PO、PM、審查的人、之後接手的人都靠它確認「系統承諾了什麼」。但本 repo 的統計顯示，現在的需求很難掃讀：925 條需求裡，68% 一條含五個以上的 SHALL／MUST（中位數 7、最多 121），條文長度的中位數是 433 字（最長 5119 字），只有 7% 用清單、1% 用表格，13% 把「以前是怎樣、為什麼改」的歷史寫在條文裡。難讀的原因不是用詞太專業，而是一條塞了很多事、沒有結構。

規格的撰寫說明現在只講格式（標題層級、SHALL、情境的寫法），沒有任何一句講「一條需求寫多大、怎麼排」。這是討論 non-engineer-stages 結論的第四個變更（cut 4）。

## What Changes

- **規格的撰寫說明加四條寫法**（spec-driven 產出流程的 specs 指示）：
  1. 一條需求只講一件事。
  2. 第一句用短句講行為。
  3. 條件用清單列，對照用表格。
  4. 「以前是怎樣、為什麼改」移到設計文件，不寫在需求裡。
- **精確的名稱照樣寫**：指令、旗標、欄位名、檔名與數值都不拿掉。改的是結構，不是用詞。
- **只管新寫的與修改的需求**：既有的需求不回頭改；修改既有需求時，只把這次新增或改動的文字照寫法寫，不為了第一條去拆既有的需求。
- **這是指引，不是格式守門**：不照寫法寫的規格，寫入、validate、analyze 的結果都和照寫法寫的相同。
- **規格範本的佔位文字**改成提示這個結構。
- **baseline 技能**寫第一批正式規格時照同樣的寫法（前三條；它只記錄現況，沒有歷史可寫）。
- **本 repo 自己的規格規則**有一條要求在規格裡「敘明變更前後的差異」，和第四條衝突；同批改成「變更前的樣子寫在 BEFORE 註記，原因寫在設計文件」。
- **同批更新文件**：流程說明（中英兩版）的 propose 一節加一段「規格怎麼寫」。

### 目標使用者與使用情境

- 讀規格的人：PO、PM、審查者、接手的開發者。新寫的需求第一句就看得出承諾什麼，條件一行一個。
- 寫規格的 AI agent：propose、ingest 透過 specs 指示拿到寫法；baseline 透過技能內文拿到。
- 對應的階段：propose、ingest（寫規格差異）與 baseline（寫第一批正式規格）。

### CLI 與設定欄位

- CLI：不新增指令與旗標。speclink instructions specs 的輸出內容改變（見相容性影響）。
- 設定欄位：不新增。四條寫法對所有專案生效，不能用設定關掉；全團隊只有一種寫法（討論結論）。
- 本 repo 的 speclink/config.yaml：只改 rules.specs 的一條規則文字，不新增鍵。

### 影響的技能與工具

- 技能：speclink-baseline 的內文改變；speclink-propose 與 speclink-ingest 的內文不變（它們照 specs 指示寫）。
- 工具：claude、codex、copilot、pi、cursor 與自訂描述子。

### 相容性影響

- speclink instructions specs（人眼與 --json）的 instruction 與 template 內容多出寫法的段落與新的佔位文字；欄位名稱與結構不變。逐字比對 instruction 的回歸對照要更新。
- speclink schema fork spec-driven 的輸出跟著變（仍與內建的正典 YAML 逐位元組相同）。專案已經 fork 出去的自訂產出流程不會被改寫，拿不到新寫法；要用的專案自己把段落加進去。
- 不照寫法寫的既有規格與進行中的變更照常通過 validate、analyze 與封存。
- 技能資產版本進版，golden 與 assets.lock 同批更新。
- 遷移：不需要動作。

### 三種形態

- 本機 repo：可用。
- 連到遠端的 checkout：可用，但 specs 指示由伺服器計算；伺服器升級到含這個變更的版本之後，遠端專案才會拿到新寫法。
- 沒有本機規格檔的內嵌宿主：可用。宿主以 dispatch 取 instructions 時，拿到的是宿主所用引擎版本的指示。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `workflow-schemas`: 新增「specs 指示說明需求的四條寫法」。
- `baseline-skill`: 新增「基準盤點的需求照規格的寫法撰寫」。

掃描結果：workflow-schemas 管內建產出流程的指示文字與 fork 輸出，最接近的既有需求是「tasks 指示說明短標題的任務形狀」（同樣是「指引、不是守門」），這次比照它新增一條，不修改既有需求。baseline-skill 管 baseline 技能的寫法指示。spec-validation 與 change-analysis 不改：四條寫法不做成檢查。

## Impact

- Affected specs: workflow-schemas、baseline-skill
- Affected crates／apps：speclink-core（產出流程的正典 YAML、規格範本、baseline 技能原稿、資產版本、golden）、speclink-cli（整合測試）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/schema/spec-driven/fork.schema.yaml
    - crates/engine/speclink-core/assets/schema/spec-driven/specs.template.md
    - crates/engine/speclink-core/assets/skills/baseline.md
    - crates/engine/speclink-core/src/workspace/schema.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/src/workspace/instructions.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/engine/speclink-core/tests/golden/claude.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md
    - crates/engine/speclink-core/tests/golden/codex.snapshot.md
    - crates/engine/speclink-core/tests/golden/copilot.snapshot.md
    - crates/engine/speclink-core/tests/golden/cursor.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/pi.snapshot.md
    - crates/adapters/speclink-cli/tests/it/instructions_policy.rs
    - crates/adapters/speclink-cli/tests/it/new_artifact.rs
    - speclink/config.yaml
    - docs/workflow.md
    - docs/workflow.zh-TW.md
  - New: (none)
  - Removed: (none)
