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

`panelRules.ts` 再轉出 `PICKER_ROWS`、`PICKER_VARIANTS`、`pickerGroups`、`skillTargets`、`batchPlan` 與「我的技能」的函式。畫面只決定怎麼排。不能選的原因用規則回傳的文字；句子裡有技能代號的（面板的使用者看得懂指令名稱）換成中文說法。

比面板多擋三種：

- 封存、合併與在主資料夾的提交也不能勾兩個以上，守住「會動到同一個主資料夾的一次只能一個」
- 交給現有的 agent 時，它所在的資料夾要和那個變更所在的相同；放在專案裡面的 worktree 是另一份副本，不算主資料夾，所以 `Row` 多一個 `inWorktree`
- 已經有 agent 正在談的討論不能再開另一個。面板只對變更檢查；兩個 agent 一起談同一場，會寫同一份記錄

另外，搭配變更的技能沒選變更時不能送出；面板會送出不帶變更名稱的指令，讓 agent 自己挑。

左欄「正在做的事」和跳窗讀同一份中文名稱，所以左欄也會寫出跳窗才開得了的七個技能。

`skillTargets` 只回傳能用的變更；不能用的由同一份看板資料扣掉後列在後面。原因先用 `newTabPlan` 的；它不檢查階段，那時由 `panelRules.ts` 依變更的階段說明。

不採用的做法：在 Speclink Herd 另外列一份技能表。面板改了就對不上。

### D2：掃技能放在 Rust

`apps/herd/core/src/skills.rs` 依 agent 種類掃描固定的資料夾：專案的、個人的，Claude Code 另外依安裝紀錄與啟用設定找外掛。每個 `SKILL.md` 只讀開頭的欄位：名稱、說明、能不能手動執行；名稱與能不能手動執行去掉引號與註解，沒寫名稱時用資料夾的名稱。專案的資料夾取自 `Tool::skills_dir` 加上那一種 agent 也會讀的其他專案資料夾；個人的資料夾只寫在這個模組。

這張表和 `model.js` 的 `SKILL_FOLDERS` 內容必須相同，由 `panelRules.test.ts` 讀兩邊比對。

不採用的做法：由前端告訴 Rust 要掃哪些資料夾。前端不該能要求讀取任意位置。

### D3：送出走既有的兩條路

- 開新的：`start_agent`，一次好幾個時照 `batchPlan` 的順序；用 worktree 實作的沿用整批開工的等待，其他的一個接一個開、不等待。看的是實際會送出的做法：選「在主資料夾」時，已經有 worktree 的變更仍是用 worktree 實作。兩種混在一起時，不必等的先開
- 現有的：`send_work`，忙碌時由 core 擋下

需要使用者說明的技能（討論、找改善點）與「我的技能」開新的時，主區換到那個 agent；其他的留在原地。

「我的技能」不貼 `speclink.*` 的標籤，送給現有的 agent 時也不改它原本的標籤：`send_work` 的 `work` 可以省略，省略時不檢查 Speclink 的技能，忙碌與等待照樣擋下。

兩條路失敗時都把原因交回跳窗，由跳窗在裡面說明；卡片上的按鈕維持原本的提示。一次開好幾個時停在開不起來的那一個，已經開的取消勾選，所以再按一次就是把剩下的開完。整批用 worktree 的只等第一個開好，之後由看板上原有的說明接手。每個專案一次只有一批，前一批還在開時不能再開另一批，不然還沒輪到的會被蓋掉。

有沒有技能，看掃到的清單裡有沒有後端送出前會檢查的那個位置，兩邊的答案才會相同。

### D4：跳窗的排法

`SkillPicker.tsx` 用 `AlertDialog`（`@speclink/ui` 沒有 `Dialog`，Speclink Herd 其他的跳窗也用它），寬 760px：左邊是分組的技能，右邊由上到下是做法、搭配的對象、交給誰、補充的一句話，最下面是會送出的文字與按鈕。上面切換「Speclink」與「我的技能」。

右上角的「技能」排在「專案設定」左邊；看板與路線圖共用那一列標題與「全部開工」，所以兩種看法都有。整頁詳情的標題列是它自己的動作，不再放一顆「技能」：⌘⇧N 與詳情「⋯」的「更多技能」都會先選好正在看的那一個。路線圖的列沒有「⋯」，也就沒有「更多技能」。專案設定開著時，⌘⇧N 用正在設定的那個專案，和 ⌘T 相同。

打開時帶進來的內容用一個參數 `{ project, skill?, targets?, agent?, restoreFocus }` 表示，三個入口都用它。`agent` 是主區的那一個，讀到看板之後才決定它在做什麼：沒有標籤時，和看板一樣看它的資料夾與最後碰過的變更。

`restoreFocus` 把焦點還給打開的地方：WKWebView 點按鈕不會給它焦點，選單的項目關閉後又不在畫面上，所以由打開的地方說。主區要換到新的 agent 時先不還，由它的終端機接手；它沒有出現時才還。等的時候打的字才不會送進原本的終端機。

跳窗的看板資料和後面的看板一樣會跟著更新。後端一次只監看一個專案，所以跳窗關閉時，後面的看板還在看同一個就不停止監看。hc 斷線時留著斷線前的 agent 與選好的內容，但不管交給現有的或開新的都不能送出，接回來才可以。連上了、還在讀 agent 清單時也不能送出，因為還不知道誰在做什麼；這時說的是讀取中。送出中畫面固定在按下的那一刻，正在開的才不會被說成別人在做。

「更多技能」放在卡片自己的「⋯」，不是卡片上某個 agent 的「⋯」：沒有 agent 的卡片也要能打開。

方向鍵在左邊的清單移動，Enter 送出，按住不放的不算；輸入法組字中的 Enter 不送出、Esc 不關閉。「我的技能」搜尋時，選好的被濾掉就改選找到的第一個，所以送出的一定看得到。⌘⇧N 加進 `shortcuts.ts`，設定頁的快捷鍵清單跟著多一項；終端機卡下方那一行維持四個。列出快捷鍵的需求還在 `add-herd-waiting-alerts` 的 `herd-settings` delta 裡，那個變更尚未封存，所以直接把那裡的五個改成六個，這個變更不另外寫。

沒有 Speclink 技能時的說明和提示用同一份（`SkillsMissing.tsx`）：前往「AI 工具」的按鈕、要改的檔案與可以複製的指令。按下前往時跳窗關閉，專案設定裡沒儲存的修改照原本的規則保留。

### D5：沿用的元件

`AlertDialog`、`Tabs`、`Checkbox`、`Input`、`SearchField`、`SectionHeader`、`Button`、`Badge`、`Callout`、`CommandChip`、`EmptyState`，以及 `apps/herd` 的 `RowState`。不新增 `@speclink/ui` 元件，只替 `SearchField` 補一個選用的 `autoFocus`；分組的技能清單是 `apps/herd` 自己的 `SkillList.tsx`，兩頁共用。

## Implementation Contract

**Tauri command**

- `read_skills`：`{ project, agent }`，回傳 `{ skills: [{ name, source, path, description, invocable }], folders: [string], failed: number }`；`source` 是 `project`、`personal`、`plugin`，`failed` 是讀不懂的數量
- 送出沿用 `start_agent` 與 `send_work`；`send_work` 的 `work` 可以是 `null`，這時不檢查 Speclink 的技能，也不改標籤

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

## 銳角檢查的結論

- **技能名稱**：來自 `SKILL.md` 的 `name`，可能是別人寫的專案。整行文字送出前把換行與控制字元換成空白，畫面上寫的就是處理過的那一行；`start_agent` 把它當成一個參數，不經過 shell，而且一定以 `/`、`$` 或 `/skill:` 開頭，不會被當成選項。
- **變更與討論的名稱**：來自看板；送出時後端照舊檢查名稱能不能用、變更還在不在，跳窗沒有另一條繞過檢查的路。
- **補充的一句話**：和技能名稱一起處理，換行不會變成第二個指令。
- **省略 `work`**：只略過 Speclink 的技能與標籤，專案在不在清單上、agent 是不是這個專案的、忙碌與等待照樣檢查。前端的型別要明寫 `null`，漏寫會編譯不過，不會不小心少貼標籤。
- **掃描的範圍**：前端只能給專案與 agent 的種類，不能給路徑；不在清單上的專案拒絕。資料夾寫死在 `skills.rs`，每個 `SKILL.md` 最多讀 64 KiB，不是一般檔案的（例如管線）當成讀不懂，不會卡住。
- **外掛紀錄裡的路徑**：紀錄只讀家目錄那一份，專案的設定只能決定已經安裝的外掛要不要啟用，不能指定位置。不是絕對路徑的不用；只讀那裡的 `skills/*/SKILL.md` 開頭的欄位，讀到的內容只顯示名稱與說明。
- **預設值**：沒選技能、沒選變更、不知道有沒有安裝 agent 時都不能送出。掃不了技能時不說成「沒有技能」，由後端送出前的檢查把關。

## Open Questions

沒有未決的問題。
