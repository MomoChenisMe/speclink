## Context

2026-12-25 查證的事實：

- Herdr 面板的跳窗規則都在 `integrations/herdr/mods/speclink/model.js`：`PICKER_ROWS`（技能、組別、說明）、`PICKER_VARIANTS`（同一件事的做法）、`pickerGroups`、`skillTargets`（能搭配哪些變更與討論）、`newTabPlan`、`batchPlan`（一次好幾個，含主資料夾與提交的限制）、`missingSkillsPlan`
- 「我的技能」的規則也在那裡：`skillEntries`（過濾、去掉重複、取說明）、`skillRows`（分組、搜尋）、`customTabPlan`；掃資料夾的那一段在面板的介面層，用 shell 執行
- 面板可以「放到輸入框」，因為它就在終端機裡；Speclink Herd 是把文字送給 agent
- `add-herd-start-work` 已有 `start_agent` 的 `folder` 與 `work`、`send_work`、整批開工的等待，以及送出前的技能檢查，資料夾取自 `speclink-core` 的 `Tool::skills_dir`

## Goals / Non-Goals

**Goals:**

- 面板能做的，在 Speclink Herd 都能做，寫法與限制相同
- 不必記技能的名稱

**Non-Goals:**

- 新增或安裝技能
- 記住常用的組合或排程執行
- 改變面板的跳窗
- 一次把同一件事交給好幾個現有的 agent

## Decisions

### D1：規則沿用面板那一份

`panelRules.ts` 再轉出 `PICKER_ROWS`、`PICKER_VARIANTS`、`pickerGroups`、`skillTargets`、`batchPlan` 與「我的技能」的函式。畫面只決定怎麼排。不能選的原因直接用規則回傳的文字。

`skillTargets` 只回傳能用的變更；不能用的由同一份看板資料扣掉後列在後面，原因來自 `newTabPlan`。

不採用的做法：在 Speclink Herd 另外列一份技能表。面板改了就對不上。

### D2：掃技能放在 Rust

`apps/herd/core/src/skills.rs` 依 agent 種類掃描固定的資料夾：專案的、個人的，Claude Code 另外依安裝紀錄與啟用設定找外掛。每個 `SKILL.md` 只讀開頭的欄位：名稱、說明、能不能手動執行。專案的資料夾取自 `Tool::skills_dir` 加上那一種 agent 也會讀的其他專案資料夾；個人的資料夾只寫在這個模組。

這張表和 `model.js` 的 `SKILL_FOLDERS` 內容必須相同，由 `panelRules.test.ts` 讀兩邊比對。

不採用的做法：由前端告訴 Rust 要掃哪些資料夾。前端不該能要求讀取任意位置。

### D3：送出走既有的兩條路

- 開新的：`start_agent`，一次好幾個時照 `batchPlan` 的順序；用 worktree 實作的沿用整批開工的等待，其他的一個接一個開、不等待
- 現有的：`send_work`，忙碌時由 core 擋下

需要使用者說明的技能（討論、找改善點）與「我的技能」開新的時，主區換到那個 agent；其他的留在原地。

「我的技能」不貼 `speclink.*` 的標籤，送給現有的 agent 時也不改它原本的標籤。

### D4：跳窗的排法

`SkillPicker.tsx` 用 `Dialog`，寬 760px：左邊是分組的技能，右邊由上到下是做法、搭配的對象、交給誰、補充的一句話，最下面是會送出的文字與按鈕。上面切換「Speclink」與「我的技能」。

打開時帶進來的內容用一個參數 `{ project, skill?, targets? }` 表示，三個入口都用它。

方向鍵在左邊的清單移動，Enter 送出；輸入法組字中的 Enter 不送出。⌘⇧N 加進 `shortcuts.ts`。

### D5：沿用的元件

`Dialog`、`Tabs`、`Checkbox`、`Input`、`Button`、`Badge`、`Callout`、`CopyButton`、`EmptyState`。不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**

- `read_skills`：`{ project, agent }`，回傳 `{ skills: [{ name, source, path, description, invocable }], folders: [string], failed: number }`；`source` 是 `project`、`personal`、`plugin`，`failed` 是讀不懂的數量
- 送出沿用 `start_agent` 與 `send_work`

**行為**

- 會送出的文字和實際送出的完全相同；補充的一句話裡的換行與控制字元換成空白
- 同一次打開期間，每種 agent 的技能只掃一次

**失敗時**

- 掃不到資料夾：當成沒有技能，寫出找過的位置
- 送不出去：跳窗留著，內容不變，說明原因

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：每種 agent 的資料夾、外掛的啟用與範圍、讀不懂的檔案、連結、清單外的專案
- `npm test -w apps/herd`：每條需求的情境、資料夾表和面板相同，加 jest-axe
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs`：面板的規則測試不變

**範圍**

- 範圍內：技能跳窗、三個入口、我的技能
- 範圍外：`model.js` 的規則內容、技能的內容、Herdr 面板

## Risks / Trade-offs

- [面板改了技能表，跳窗跟著變] → 這是目的；`panelRules.test.ts` 會檢查每個技能都有中文名稱
- [個人技能的資料夾很大] → 只讀 `SKILL.md` 的開頭；打開那一頁才掃
- [補充的一句話變成別的指令] → 換行與控制字元都換成空白，整段放在技能名稱後面
- [Windows 與 Linux] → 家目錄與路徑分隔由 Rust 處理；外掛紀錄裡的路徑照原樣使用
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
