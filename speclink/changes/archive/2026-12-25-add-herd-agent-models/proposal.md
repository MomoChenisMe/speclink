## Why

按「＋」或「開工」開的 agent 一律用它自己的預設模型。想用別的模型或思考程度時，使用者要在每個新的 agent 裡再切一次，或另外加一個自己的 agent 把參數寫死。

目標使用者是依工作輕重選不同模型的開發者，影響開新 agent 的每個階段：選一次就記住，之後開的都照著用。

## What Changes

- 「＋」的小箭頭與設定的「Agent」可以選模型與思考程度，每種 agent 各記一份
- 之後開新的 agent 都帶上選過的，包含從看板開工；沒選過時不帶任何參數，照 agent 自己的預設
- 模型的清單向各家的 agent 取得；清單以外的名稱可以自己填
- 重新打開剛關掉的 agent 時，沿用它當初的模型與思考程度
- 選過模型或思考程度的 agent 沒有開起來時，說明會提到可能是這個選擇

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、`speclink/config.yaml` 欄位或技能；和專案設定的「子代理模型」無關。Speclink Herd 自己的設定檔多一個欄位 `models`，預設是空的，舊的設定檔照常可讀。不改 Claude Code、Codex、Pi 與 Antigravity 自己的設定檔。沒有新增引擎命令、動詞、文件種類或技能步驟；和專案的形態無關，本機與團隊伺服器上的專案都適用。

## Capabilities

### New Capabilities

- `herd-agent-models`: Speclink Herd 開新 agent 時用的模型與思考程度：在哪裡選、怎麼記住、清單從哪裡來。`herd-agent-lifecycle` 只管開哪一種與怎麼開；`herd-settings` 只管設定頁的分類與外觀；都沒有涵蓋。

### Modified Capabilities

(none)

## Impact

- Affected specs: 新增 `herd-agent-models`
- Affected code:
  - New:
    - apps/herd/core/src/models.rs
    - apps/herd/core/src/models/tests.rs
    - apps/herd/core/src/programs/fake.rs
    - apps/herd/src/models.ts
    - apps/herd/src/components/ModelPicker.tsx
    - apps/herd/src/components/ExactInput.tsx
    - apps/herd/src/__tests__/models.test.tsx
  - Modified:
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/launch.rs
    - apps/herd/core/src/reopen.rs
    - apps/herd/core/src/hc.rs
    - apps/herd/core/src/agents.rs
    - apps/herd/core/src/programs.rs
    - apps/herd/core/src/settings.rs
    - apps/herd/src-tauri/src/lib.rs
    - apps/herd/src/agents.ts
    - apps/herd/src/launcher.ts
    - apps/herd/src/App.tsx
    - apps/herd/src/components/ProjectMenu.tsx
    - apps/herd/src/views/settings/AgentPage.tsx
    - apps/herd/src/i18n/messages.ts
    - packages/ui/src/components/ui/dropdown-menu.tsx
    - packages/ui/src/index.ts
  - Removed: (none)
