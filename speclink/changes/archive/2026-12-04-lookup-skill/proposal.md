## Why

Speclink 有 19 支技能，沒有一支處理最常見的問題：「規格現在對某件事怎麼寫？有沒有變更正在改它？」。2026-12-04 一個內嵌宿主的實機記錄：使用者請 Agent「查詢一下 OAuth 的規格」，模型沒有列出正式規格，只讀到一個同名的變更，就回答「這不是正式規格」。原因是沒有可以照著做的查詢流程——工具說明只列動詞，不說該先查什麼、查到的東西算不算生效。

目標使用者：透過 AI Agent 操作規格的人——本機 repo 的開發者，以及團隊情境下經內嵌宿主提問的 PO、PM。使用情境：流程的每一個階段都會用到（討論前想知道現況、提案時查既有的承諾、驗收時核對規格），所以它是不屬於任何階段的工具技能。

掃描既有正式規格的結果，最接近的兩支技能都不涵蓋：

- `trace-skill`：回答「怎麼來的、為什麼這樣設計」，沿封存的變更、討論與 git 歷史往回走；它不回答現況，也不看進行中的變更。
- `manual-skill`：產生操作手冊，或以導覽模式先問角色、再依手冊順序從頭帶一遍；「查一下 OAuth 的規格」這種單點問題不會觸發導覽。

另外相關：`skill-routing`（入口情境清單與工具技能清單要各加一項）、`skill-authoring`（原稿寫法守門與評測涵蓋，照既有規定辦，規格不用改）。

## What Changes

- **新增技能 `lookup`**（各工具的技能檔名為 speclink-lookup）：從規格集回答問題，在對話裡回覆，每一句標出來源。流程：
  1. `speclink list --json` 列出進行中的變更與它們要改的規格。
  2. `speclink list --specs --json` 用名稱比對正式規格，同時比對進行中變更的名稱與它們要改的規格；名稱都對不上才 `speclink list --specs --json --detail` 用目的摘要比對。
  3. `speclink show <capability> --item-type spec` 讀最相關的正式規格，一次最多 3 份；`speclink artifact cat specs/<capability> --change <name>` 讀進行中的改動，最多 3 份（變更在 worktree 裡時到那個 worktree 讀）。超過上限的只列名稱。
  4. 規格答不了時，`speclink discuss search` 再 `speclink discuss show`，最多 3 份。
  5. 答案的每一句歸在三種來源之一並明講：正式規格（已生效）、進行中的變更（還沒生效）、討論（已決定但還沒寫成規格）。
  6. 找不到時列出查過的範圍照實說；沒有列過正式規格之前，不得說規格沒有涵蓋。指令失敗時寫出指令與錯誤，不把沒查到說成沒有涵蓋。
- **唯讀**：不寫檔、不建立記錄、不讀程式碼。在 Claude 以唯讀的子代理形式執行（與 trace、drift 相同）。
- **不依賴其他技能**：流程只用讀取動詞。結尾對 trace、manual 的轉介只是建議；宿主以 `skills.render()` 的 `skills` 選項限制技能清單時，由既有的 `## Harness limits` 段處理。
- **守門測試**：技能原稿裡寫的每一行 speclink 指令都要被共用的動詞解析接受；動詞或旗標改名時，這個測試會紅，直到技能跟著更新。
- **隨附更新**：技能版號（ASSET_VERSION）、十份渲染快照與 assets.lock；Claude Code 面板與 Herdr 面板的技能分頁表；技能評測補一題；docs 的流程總覽、產品狀態與 Node SDK 文件。

不新增或變更 CLI 指令、旗標、stdin 與 exit code；不新增設定欄位。

### 影響哪些技能與工具

- 新增一支：`lookup`。claude、codex、copilot、pi、cursor 與自訂描述子都產生（不是 Claude 專用，也不受 worktree 政策控制）。
- 既有的 19 支技能內文不改。
- `skills.list()` 多一項；`skills.render('lookup', …)` 可用。

### 相容性影響

- **既有專案**：下次執行 `speclink update` 時，各工具的技能資料夾多一個 speclink-lookup；技能版號前進一版，其餘技能檔只有 frontmatter 的 version 改變。本 repo 內 `.claude/skills/` 與 `.agents/skills/` 既有的 37 份技能檔也只有這一行改變，不逐一列在 Impact。
- **渲染快照**：十份 golden 刻意更新（多一支技能、version 改變），其餘內容逐位元不變。
- **人眼輸出與 `--json`**：不變。`init`、`update` 的輸出多列一個技能檔，屬於既有格式下的資料變化。
- **內嵌宿主**：`skills` 選項給的清單若要包含新技能，要自己加上 `lookup`；沒加的宿主行為不變。

### 三種形態

| 形態 | 結果 |
| --- | --- |
| 本機 repo | 可用：`speclink init`、`speclink update` 產生技能檔；技能用的五個動詞本機都有 |
| 連到遠端的 checkout | 可用：遠端專案的 init 與 update 同樣產生；`list`、`show`、`artifact cat`、`discuss search`、`discuss show` 都是遠端可用的讀取動詞。技能不含規格資料夾的路徑 |
| 沒有本機規格檔的內嵌宿主 | 可用：宿主以 `skills.render('lookup', { invocation: 'tool-call', checkout: false, skills: [...] })` 取得；技能不讀程式碼、不跑 git，沒有 checkout 也完整可用。worktree 那條規則不適用（內嵌宿主沒有 worktree） |

## Capabilities

### New Capabilities

- `lookup-skill`: speclink-lookup 技能的內容契約——從正式規格、進行中的變更與討論回答一個問題，名稱優先、讀取有上限、每一句標來源、找不到照實說，全程唯讀。既有規格沒有涵蓋：`trace-skill` 只管來歷與 git 歷史、不看現況與進行中的變更；`manual-skill` 只管手冊生成與依角色的導覽，沒有單點查詢的流程

### Modified Capabilities

- `skill-routing`: 「入口路由由技能描述承載」的入口情境清單加上查詢（lookup）；「出口交棒由技能結尾承載」的工具技能清單加上 lookup

## Impact

- Affected specs: `lookup-skill`（新增）、`skill-routing`（修改）
- Affected crates and apps: `speclink-core`（技能原稿、技能清單、技能版號、快照與守門測試）、`speclink-verbs`（指令解析的守門測試）、`speclink-node`（只加測試）、integrations 的兩個面板（技能分頁表）；`speclink-cli`、`speclink-host`、`speclink-server`、apps/desktop 不改
- Affected code:
  - New:
    - crates/engine/speclink-core/assets/skills/lookup.md
    - crates/adapters/speclink-verbs/tests/skill_commands.rs
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/prompt.md
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/case.yaml
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/scaffold.sh
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/graders/cites-canonical-spec.md
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/graders/marks-active-change.md
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/graders/no-edit.md
    - integrations/claude-code/skill-evals/evals/lookup-cites-sources/graders/no-write.md
    - .claude/skills/speclink-lookup/SKILL.md
    - .agents/skills/speclink-lookup/SKILL.md
  - Modified:
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/engine/speclink-core/tests/golden/claude.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md
    - crates/engine/speclink-core/tests/golden/codex.snapshot.md
    - crates/engine/speclink-core/tests/golden/copilot.snapshot.md
    - crates/engine/speclink-core/tests/golden/pi.snapshot.md
    - crates/engine/speclink-core/tests/golden/cursor.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md
    - crates/adapters/speclink-node/__test__/render.spec.ts
    - integrations/claude-code/speclink-skills/hooks/groups.ts
    - integrations/claude-code/speclink-skills/hooks/focus.ts
    - integrations/claude-code/speclink-skills/tests/register.test.tsx
    - integrations/herdr/mods/speclink/model.js
    - integrations/herdr/mods/speclink/i18n.js
    - scripts/herdr/panel-model.test.mjs
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - docs/product-status.md
    - docs/product-status.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - Removed: (none)
