## Why

技能 `herdr-speclink-lead`（`add-herdr-lead-skill`）可以把一批變更統籌到封存與提交，但使用者要先從 repo 跑安裝腳本，再自己開一個 Claude Code、記得並輸入那一句 `/goal`。只裝 Speclink Herd、沒有這個 repo 的人拿不到技能。

在「變更」頁放一顆「全部做到封存」，按下就開好 Claude Code、把那一句放進輸入框，使用者看過再按 Enter。技能在第一次需要時才問要不要加入，沒用到的人不會被打擾。

目標使用者是用 Speclink Herd 帶著一個以上 agent 工作的開發者，情境是提案都寫好、要一次做完的時候。

來源是討論 `agent-coordinator-skill` 的 cut 2。

## What Changes

- 「變更」頁的標題列在搜尋框旁多一顆「全部做到封存」，看板、路線圖與手動驗收都看得到。沒有事情可以統籌時不出現
- 按下後在主資料夾開一個新的 Claude Code，主區換成它的終端機；它準備好之後，把統籌整個專案的那一句放進輸入框，不送出。填不進去時說明原因，並可以複製那一句
- 專案已經有統籌者時，按鈕改成「進入統籌」，不開第二個。左欄第二行寫「統籌」
- 沒有安裝 Claude Code 時按鈕停用並寫出原因
- 還沒有技能時，先列出完整的內容與位置，使用者同意才加入，再接著開；選「先不要」就不開
- 設定的「Herdr 用法」多一張「統籌用的技能」：加入、看差異、換成新的、還原、移除。app 自己加入的會自動更新並通知；使用者改過或用腳本裝的不直接覆蓋
- 終端機旁邊的看板清單不把工作交給統籌者

既有規格的查核：`herd-start-work` 的整批開工只開第一步，不往下做；`herd-agent-guide` 只管規則檔裡的一段文字；`herd-skill-picker` 只列專案的技能與使用者自己的技能。

相容性影響：

- 不改任何 `speclink` 指令、`--json` 輸出、專案的設定欄位或 `speclink init` 產生的技能，所以沒有三種形態的差別
- app 自己的設定檔多一個可省略的欄位 `leadSkill`，舊的設定檔照常讀得懂
- `@speclink/ui` 的看板多一個可省略的位置，Speclink Desktop 與 server 後台的外觀不變

影響的是 `speclink-herd-core`、`apps/herd` 與 `packages/ui`。只給 Claude Code 用。

## Capabilities

### New Capabilities

- `herd-lead-agent`: 從 Speclink Herd 開啟統籌者、把那一句放進輸入框，以及加入與管理它要用的技能。既有規格沒有涵蓋：`herd-start-work` 是把一件工作交給一個 agent，`herd-agent-guide` 的邊界明寫只管規則檔的那一段，`herdr-lead-skill` 只管技能本身怎麼做事與用腳本安裝。

### Modified Capabilities

- `herd-app`: 「正在做的事優先取 Speclink 的標籤」的名稱表加上統籌
- `herd-start-work`: 「把工作交給旁邊閒著的 agent」的條件加上不是統籌者

## Impact

- Affected specs: `herd-lead-agent`（新增）、`herd-app`、`herd-start-work`
- Affected code:
  - New: apps/herd/core/src/lead_skill.rs
  - New: apps/herd/core/src/lead_skill/tests.rs
  - New: apps/herd/src/lead.ts
  - New: apps/herd/src/leadSkill.ts
  - New: apps/herd/src/components/LeadButton.tsx
  - New: apps/herd/src/components/LeadNotices.tsx
  - New: apps/herd/src/components/LeadSkillDialog.tsx
  - New: apps/herd/src/components/LeadSkillCard.tsx
  - New: apps/herd/src/components/LeadSkillDiffDialog.tsx
  - New: apps/herd/src/components/UpdatedFile.tsx
  - New: apps/herd/src/components/ItemStatus.tsx
  - New: apps/herd/src/components/WrittenContent.tsx
  - New: apps/herd/src/dialogFocus.ts
  - New: apps/herd/src/startupCheck.ts
  - New: apps/herd/src/__tests__/lead.test.tsx
  - New: apps/herd/src/__tests__/leadSkill.test.tsx
  - Modified: apps/herd/core/src/lib.rs
  - Modified: apps/herd/core/src/settings.rs
  - Modified: apps/herd/core/src/agents.rs
  - Modified: apps/herd/core/src/guide/files.rs
  - Modified: apps/herd/core/src/work.rs
  - Modified: apps/herd/core/src/work/tests.rs
  - Modified: apps/herd/core/src/launch/tests.rs
  - Modified: apps/herd/src-tauri/src/lib.rs
  - Modified: apps/herd/src/App.tsx
  - Modified: apps/herd/src/launcher.ts
  - Modified: apps/herd/src/panelRules.ts
  - Modified: apps/herd/src/settingsCatalog.ts
  - Modified: apps/herd/src/i18n/messages.ts
  - Modified: apps/herd/src/components/GuideDiffDialog.tsx
  - Modified: apps/herd/src/components/GuideUpdated.tsx
  - Modified: apps/herd/src/components/GuideConsentDialog.tsx
  - Modified: apps/herd/src/components/CoreUpdateNotice.tsx
  - Modified: apps/herd/src/components/SendSelection.tsx
  - Modified: apps/herd/src/components/SideBoard.tsx
  - Modified: apps/herd/src/components/SkillPicker.tsx
  - Modified: apps/herd/src/components/TerminalCard.tsx
  - Modified: apps/herd/src/guide.ts
  - Modified: apps/herd/src/terminal/session.ts
  - Modified: apps/herd/src/views/BoardView.tsx
  - Modified: apps/herd/src/views/ProjectView.tsx
  - Modified: apps/herd/src/views/RoadmapPage.tsx
  - Modified: apps/herd/src/views/ManualChecksPage.tsx
  - Modified: apps/herd/src/views/settings/GuidePage.tsx
  - Modified: apps/herd/src/__tests__/panelRules.test.ts
  - Modified: apps/herd/src/__tests__/board.test.tsx
  - Modified: apps/herd/src/__tests__/openApp.tsx
  - Modified: packages/ui/src/components/KanbanBoard.tsx
  - Modified: packages/ui/src/__tests__/kanban.test.tsx
  - Modified: integrations/herdr/README.md
  - Modified: integrations/herdr/README.en.md
  - Removed: (none)
