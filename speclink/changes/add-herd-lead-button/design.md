## Context

`add-herdr-lead-skill` 讓一個 Claude Code 依技能 `herdr-speclink-lead` 統籌一批變更。它要用 Claude Code 的 `/goal` 開頭，而 `/goal` 只能由使用者輸入，所以 app 能做的是把那一句放進輸入框。

現有可以沿用的東西：

- `launcher.ts` 的 `useLauncher`：開 agent、主區切過去、說明沒有開起來的原因
- `TerminalCard` 的 `giveRef`：把文字貼進正在看的終端機，不送出，並移過焦點。沒有開啟「整段貼上」模式時它會拒絕，免得換行被當成 Enter
- `guide/files.rs`：個人規則檔的同意、自動更新、還原與紀錄，是這次管理技能的樣板，但它處理的是檔案裡的一段文字，這次是一整個資料夾
- `work.rs` 的 `StepWork`：開 agent 時貼的標籤，技能名稱固定加上 `speclink-` 開頭

2026-12-25 用 Claude Code 2.1.358 與 hc 0.1.23 實測：新開的 Claude Code 約 8 秒後回報閒置，這時整段貼上模式已經打開；貼上 `/goal …` 之後文字留在輸入框、沒有送出，按 Enter 就開始。

同時在改相同檔案的變更：`restyle-herd-project-view`（標題列）、`restyle-herd-settings-and-dialogs`（設定頁）、`add-herd-side-board`（新 agent 旁邊的看板清單），所以排在它們之後。

## Goals / Non-Goals

**Goals:**

- 從「變更」頁按一次，就看得到準備好的那一句；使用者只要看過再按 Enter
- 只裝 Speclink Herd 的人也拿得到技能，而且之後不必自己更新

**Non-Goals:**

- 替使用者送出：範圍要由使用者看過，用量也比較大
- 討論卡片「⋯」裡的第二個入口：使用者決定先做一個，範圍可以在輸入框裡改
- 由 Codex 或 Pi 統籌：技能依賴 Claude Code 的 `/goal`
- 在畫面上顯示統籌的進度：看板與左欄已經寫出每個變更誰在做
- 打開 app 時詢問要不要加入技能：用不到的人會被打擾
- 讓 Speclink Desktop 也有這顆按鈕：它不開 agent

## Decisions

### D1：按鈕的位置與三種樣子

`LeadButton` 由 `BoardView` 畫一次，交給三種檢視：

| 檢視 | 放在哪裡 |
| --- | --- |
| 看板 | `KanbanBoard` 新的可省略欄位 `headerAction`，畫在搜尋框左邊；名稱與 `RoadmapView` 現有的相同 |
| 路線圖 | `RoadmapView` 現有的 `headerAction`，在「全部開工」左邊 |
| 手動驗收 | `PageHeader` 的 `actions` |

| 情況 | 樣子 |
| --- | --- |
| 專案有統籌者 | 「進入統籌」，圖示 `CornerDownRight`；`title` 寫出編號 |
| 可以開始 | 「全部做到封存」，前面是 Claude Code 的標誌，和其他會開新 agent 的按鈕相同；`title` 寫會開一個 Claude Code，把要做的事放進輸入框 |
| 沒有安裝 Claude Code | 同上但停用，左邊以灰字寫原因，並用 `aria-describedby` 連起來 |

用 `Button` 的 `outline`、`sm`。條件由 `lead.ts` 的純函式 `leadButton(board, rows, agents)` 決定，回傳上表的一種或 `null`；三個檢視只負責畫。讀不到看板時和「全部開工」一樣不出現。

不採用的做法：放在「提案中」欄的「全部開工」旁邊（沒有提案時整顆消失，路線圖也看不到）；放進左欄的「＋」選單（那裡是開空的 agent，用途會混在一起）；放進技能跳窗（要多按三次）。

### D2：統籌者用標籤認，開的時候就貼

`StepWork` 多一個可省略的 `lead: bool`。成立時標籤是 `speclink.skill=herdr-speclink-lead`，不帶變更、討論與名稱，並用 Claude Code 的 `apply` 技能檢查專案裡有沒有 Speclink 技能；沒有時照現有的 `SkillMissing` 處理。

開的時候就貼，不等技能自己貼：不然使用者還沒按 Enter 之前，再按一次按鈕會開出第二個。技能在全部做完時清掉這個標籤，按鈕就變回「全部做到封存」。使用者把那一句刪掉、改做別的事時，標籤由現有的規則處理：送出 `speclink-` 開頭的技能或 `/clear` 時會換掉或清掉。

前端以 `row.work.skill === LEAD_SKILL` 認出它，只看這個專案的列，不含一般終端機；有好幾個時取 `created` 最小的。

`panelRules.ts` 的「旁邊閒著的 agent」（`add-herd-side-board`）多一條：是統籌者就不算。一項工作交給它，會讓它丟下整批去做那一件。

### D3：等到閒置再填

`useLead` 記住一筆「要填的」：編號與那一句。每次狀態改變時看那一列：

| 那一列 | 做什麼 |
| --- | --- |
| 還沒有狀態，或在等使用者回答 | 等 |
| 閒置，但使用者在看別的 | 等 |
| 閒置，而且正在看它 | 填；成功就結束 |
| 工作中、做完或出錯（還沒填就變成這樣） | 使用者自己送了別的話，放棄 |
| 不見了，或變成一般終端機 | 放棄；開不起來的說明由 `useLauncher` 負責 |

填的時候每 250 毫秒試一次，連續 10 秒都不行才說明原因，附上「複製那一句」（`CopyButton`）。原因用 `giveRef` 回傳的那一句。說明之後不再試。

`useLauncher` 的 `startIn` 改成也回傳編號，開好的時候才知道要填哪一個；現有的呼叫端不受影響。

不採用的做法：

- 用開 agent 的第一個指令直接帶 `/goal`：會立刻送出，使用者來不及改
- 用 `hc send`：它一定會按 Enter
- 固定等幾秒：慢的電腦會填太早，信任資料夾的詢問也會把文字當成答案

### D4：技能的檔案放進執行檔

`lead_skill.rs` 用 `include_str!` 帶著 `integrations/herdr/skills/herdr-speclink-lead/` 的 7 個檔案，以及版本號 `VERSION`。測試比對兩件事：清單和那個資料夾裡的檔案一致；內容的雜湊和記下的相同，改了內容就要把版本號加一。這和「Herdr 用法」的做法相同，之後改技能的人會被測試提醒。

技能的位置取自 `Finder` 找到的 Claude Code 規則檔所在的資料夾，加上 `skills/herdr-speclink-lead`，所以 `CLAUDE_CONFIG_DIR` 的處理和現在一致。

狀態由三個東西算出來：資料夾裡的內容、app 帶的內容、設定檔裡的紀錄。以 `.` 開頭的檔案（例如 Finder 留下的）不算。

| 狀態 | 條件 |
| --- | --- |
| `absent` | 資料夾不存在 |
| `current` | 內容和 app 帶的相同，不論是誰放的 |
| `outdated` | 內容和紀錄相同，紀錄的版本比較舊 |
| `newer` | 內容和紀錄相同，紀錄的版本比較新 |
| `changed` | 其他；`isOurs` 寫出紀錄裡有沒有這個資料夾 |
| `unmanaged` | 資料夾是連結、是檔案，或讀不到；附原因 |

紀錄存在 `settings.json` 的 `leadSkill`：`{ folder, version, digest, skipVersion, backup }`，`backup` 是換新前的 `{ version, files }`。資料夾換了位置時，紀錄不算數。沒有這個欄位時當成沒有紀錄；欄位讀不懂時只有它自己回到沒有紀錄。

不採用的做法：在資料夾裡放一個標記檔記版本。使用者用腳本重裝或自己改檔案後，標記會和內容對不上；用內容的雜湊判斷就不會。

### D5：整個資料夾一次換掉

寫入分成五步，任何一步失敗都回到原樣：

1. 在 `skills` 裡建一個以 `.` 開頭的暫存資料夾，寫好全部的檔案
2. 有舊的資料夾時，先把它的內容存進紀錄的 `backup`
3. 把舊的資料夾改成暫時的名稱
4. 把新的改成正式的名稱；失敗時把舊的改回來
5. 刪掉舊的，再存紀錄

第 5 步之後才發現紀錄存不進去時，技能已經可以用，只是之後不會自動更新；畫面說明原因。移除是先改名再刪，中途失敗時不會留下一半的技能。

還原是把 `backup` 用同樣的步驟寫回去，並把 `skipVersion` 記成 app 帶的版本，這一版就不再自動換。

第一次連上 hc 時檢查一次，`outdated`、沒有略過這一版、而且沒有任何專案有統籌者時才換新，再送出事件 `lead-skill-updated`。統籌做到一半換掉訊息檔，前後的規則會不一致。規則檔的位置只是猜的（登入 shell 沒有回答）時不自動更新。

### D6：同意、設定頁與通知

`LeadSkillDialog` 在按下按鈕、狀態是 `absent` 時出現：說明這是做什麼的、會寫到哪裡、7 個檔案的完整內容（每個檔案一個小標題，可以捲動），按鈕是「先不要」與「加入並開始」。寫入成功才關閉並接著開 agent；失敗時原因寫在對話框裡，兩個按鈕都還能按。

狀態是 `changed`、`outdated` 或 `newer` 時不問，直接用現有的。`unmanaged` 而且裡面沒有 `SKILL.md` 時，說明原因、不開 agent；是連結而且讀得到 `SKILL.md` 時照常使用。

設定的「Herdr 用法」頁最下面加一張卡 `LeadSkillCard`，沿用 `SettingsCard`、`SettingsRow` 與 `ConfirmDialog`。`settingsCatalog.ts` 這一頁的列標籤加上「統籌用的技能」，搜尋設定才找得到。看差異沿用 `GuideDiffDialog` 的畫法，改成可以收好幾個檔案，每個有改變的檔案一段。

更新的通知沿用「已更新 Herdr 用法」那一則的樣子：位置、「看差異」、「還原」。

## Implementation Contract

**行為**：照規格 `herd-lead-agent` 與 `herd-app` 的需求。

**後端命令**（只接線，判斷都在 `speclink-herd-core`）

| 命令 | 參數 | 回傳 |
| --- | --- | --- |
| `lead_skill_status` | 沒有 | `{ state, isOurs, path, version, files: [{ name, text }], reason, canRestore }`；Claude Code 沒有安裝時是 `null` |
| `lead_skill_put` | `replaceChanged: boolean` | 沒有；失敗時是一行原因 |
| `lead_skill_remove` | 沒有 | 沒有；失敗時是一行原因 |
| `lead_skill_restore` | 沒有 | 沒有；失敗時是一行原因 |
| `lead_skill_diff` | 沒有 | `[{ name, lines: [{ kind, text }] }]` |

`start_agent` 的 `work` 多一個可省略的 `lead`。`replaceChanged` 是 false 時，內容改過就不寫，回傳原因。

**共用元件**：`KanbanBoard` 的 `headerAction?: ReactNode`；沒有給時畫面的結構和現在相同。

**失敗時**

- 開不起來：照現有的說明；不留下要填的那一句
- 填不進去：10 秒後說明原因並可以複製，終端機留著
- 技能寫不進去：留在對話框，原資料夾不變
- 設定檔讀不到：狀態照常顯示，不自動更新，也不寫入

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：六種狀態、寫入的每一步失敗、還原與略過、自動更新的六個例外、標籤與技能檢查
- `npm test -w apps/herd`：按鈕的三種樣子與三種檢視、填入的五種情形、對話框、設定的每一種狀態，加 jest-axe
- `npm test -w packages/ui`、`npm test -w apps/desktop`：`headerAction` 與沒有給時不變
- 用自己打包的測試版與真的 Claude Code，從按下到輸入框出現那一句

**範圍**

- 範圍內：按鈕、填入、技能的加入與管理、看板清單的例外、做法名稱
- 範圍外：技能的內容、安裝腳本、統籌者開始之後的行為、Speclink Desktop

## Risks / Trade-offs

- [跨平台：Windows 上改資料夾名稱時，有程式開著裡面的檔案會失敗] → 失敗就回到原樣並說明；測試在三個平台的 CI 都跑，路徑逐段組合
- [`skills` 資料夾是連結（使用者用 dotfiles 管理）] → 連結的是上層時照常寫在連結指到的地方；技能的資料夾自己是連結時不寫
- [Claude Code 之後改了 `/goal` 或閒置的回報] → 填不進去時會說明並可以複製，不會送出錯的東西
- [標成統籌者之後使用者拿它做別的事] → 按鈕會一直是「進入統籌」，直到清掉標籤或關閉；進去就看得出來，關掉即可
- [技能與「Herdr 用法」裡「不替別的 agent 回答問題」看起來相反] → 技能開頭寫明啟動就是授權，而且只對自己開的 agent
- [設定檔多了 7 個檔案的備份，約 30 KB] → 只留最近一份；移除時一起清掉
- [既有輸出的回歸] → 不碰 `speclink` 的輸出與 golden；`KanbanBoard` 沒有給新欄位時的結構由既有測試守著

## Open Questions

沒有未決的問題。
