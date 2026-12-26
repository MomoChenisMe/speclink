## Why

一批變更要從開工做到封存、提交時，使用者現在要自己寫一大段 `/goal` 指令，叫一個 agent 用 `hc` 替每個變更開 agent，並規定順序、手動測試、品質關卡與不推送。同一段指令已經用過三次，只差範圍與順序，每次都要重寫，也漏過規則。

把它做成技能 `herdr-speclink-lead` 後，使用者只要寫一句 `/goal 用 herdr-speclink-lead 技能，<範圍>做到封存並提交`。

目標使用者是用 AI agent 開發、終端機由 `hc` 管理（Herdr 或 Speclink Herd）的開發者。使用情境是提案都寫好、要一次把好幾個變更做完的時候，涵蓋 apply、合併、手動測試、品質關卡、封存、提交，以及把討論裡剩下的刀轉成變更。

## What Changes

- 新增給 Claude Code 用的技能 `herdr-speclink-lead`：一個主檔，加上同資料夾裡給其他 agent 的固定訊息。以英文撰寫，用使用者的語言對話
- 技能規定統籌的方式：檢查使用條件、決定範圍、依 `speclink plan` 的波次開工、每個變更停兩次等放行、主資料夾一次只給一個變更、全部修完才蓋章、放行前看實際結果、什麼情況才找使用者、怎麼等待、做完怎麼收尾
- 啟動這個技能就是授權：統籌者回答自己開的 agent 的流程問題，`[M]` 手動任務由 agent 實測並打勾。權限視窗仍由使用者按
- 安裝腳本從只裝 `herdr-speclink` 改成兩個技能都裝，並比對整個資料夾，不只比對主檔
- 兩份面板說明補上這個技能：做什麼、怎麼啟動、什麼情況會找你、用量會比較大

形態：

| 形態 | 結果 |
| --- | --- |
| 本機 repo | 可用 |
| 連到遠端的 checkout | 這次不做，是已知缺口：流程以本機的 git 提交當成做完的證據，沒有在遠端專案驗過 |
| 沒有本機規格檔的內嵌宿主 | 不適用：沒有本機 checkout，也沒有 `hc` 的終端機 |

影響的範圍是 `integrations/herdr` 與 `scripts/herdr`。不改 `speclink` 的 crate、輸出與設定欄位，也不改 `speclink init` 產生的技能；只給 Claude Code 用。

## Capabilities

### New Capabilities

- `herdr-lead-skill`: 技能 `herdr-speclink-lead` 怎麼把一批變更統籌到封存與提交，以及它和 `herdr-speclink` 怎麼安裝。既有規格沒有涵蓋：`herdr-work-labels` 只管面板的 hook 怎麼推斷標籤，`herd-start-work` 只管從 Speclink Herd 的看板把工作交給 agent，`herd-agent-guide` 只管寫進個人規則檔的那一段。

### Modified Capabilities

(none)

## Impact

- Affected specs: `herdr-lead-skill`（新增）
- Affected code:
  - New: integrations/herdr/skills/herdr-speclink-lead/SKILL.md
  - New: integrations/herdr/skills/herdr-speclink-lead/state.sh
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/rules.md
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/implement-worktree.md
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/implement-main.md
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/merge.md
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/close.md
  - New: integrations/herdr/skills/herdr-speclink-lead/messages/propose.md
  - New: scripts/herdr/install-skill.test.mjs
  - New: scripts/herdr/lead-skill.test.mjs
  - Modified: scripts/herdr/install-skill.mjs
  - Modified: integrations/herdr/README.md
  - Modified: integrations/herdr/README.en.md
  - Removed: (none)
