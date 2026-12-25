## Context

左欄一列的名稱由 `apps/herd/core/src/rows.rs` 的 `name` 決定：agent 先看標籤 `speclink.change`、`speclink.discussion`，再看它回報的標題、終端機的標題、hc 的名字，最後是程式名稱。右欄的標題也用同一組標籤。

標籤有四個來源：

| 來源 | 什麼時候貼 |
| --- | --- |
| Speclink Herd | 從 app 按「開工」、下一步或技能跳窗時 |
| `speclink` CLI | 做變更或討論的指令成功之後（`terminal-activity-report`） |
| Herdr 面板附的 hook | 使用者送出 `/speclink-…`、模型叫用技能、跑 `speclink` 指令時 |
| agent 自己 | 規則檔裡的「Herdr 用法」教它用 `hc label` |

2026-12-25 查到的兩個問題：

- hook 的規則在 `integrations/herdr/mods/speclink/model.js` 的 `promptLabels`。它只檢查變更名稱的格式，討論名稱沒有檢查。實跑 `/speclink-discuss https://claude.ai/x`、`/speclink-discuss 大量匯出要不要放到背景跑？`、`/speclink-discuss docs/plans/a.md`，三個都把第一段字整串貼成 `speclink.discussion`
- 「Herdr 用法」第 1 版只管 Speclink 的工作。一個在統籌三個變更的 Claude Code 沒有標籤，標題又剛好是「Claude Code」，左欄就只剩這三個字

hc 沒有替已經開著的終端機改名的指令，只有 `hc label`。標籤的值可以有空白與中文（2026-12-25 以 `hc label` 實測）。

## Goals / Non-Goals

**Goals:**

- agent 一開始工作，左欄就寫得出它在做什麼，不論是不是 Speclink 的工作
- 左欄與右欄不再出現網址、檔案路徑或整句題目當成的名稱

**Non-Goals:**

- 保證每個 agent 都會標記：規則要靠 agent 照做，仍可能漏標；從 app 按出來的工作照舊由 app 貼
- 從對話內容自動推斷工作：不讀使用者的對話
- 改 `speclink` CLI 回報的標籤：它貼的名稱來自指令列，本來就正確
- 在 Herdr 面板顯示 `speclink-herd.task`：這一句只給 Speclink Herd 的左欄與終端機卡用
- 在 Speclink Herd 過濾已經貼錯的標籤：錯的是貼上去的那一端，兩端都檢查會有兩套規則
- 左欄的顏色、排版與階層：`restyle-herd-sidebar`

## Decisions

### D1：其他工作用新的標籤 `speclink-herd.task`

值是一句話，使用者的語言，一行以內。前綴沿用 `launch.rs` 既有的 `speclink-herd.session`。`rows.rs` 的 `name` 在變更與討論之後、agent 回報的標題之前看它，種類是一般文字（`NameKind::Text`），不是 Speclink 的名稱，所以不用等寬字型，也不會被當成可以點的變更。一般終端機照舊不看標籤。

不採用的做法：

- 用 `speclink.` 開頭的標籤：CLI、面板與看板都會讀那一組，這一句不是變更也不是討論
- 教 agent 改終端機的標題：標題由各家 agent 自己更新，改了會被蓋掉
- 只靠 `hc run --name`：只有開啟時能取，換了工作就過時

### D2：規則第 2 版的寫法

`herdr-guide.zh-TW.md` 裡標記的那一段改成三種寫法，每一種都把另外兩種清掉，換工作時才不會留著舊的：

```text
- 收到工作後，先標記自己在做什麼，再開始做；換了工作就重新標記。使用者的左欄靠它寫出名稱：
  變更：hc label "$HC_TERMINAL_ID" speclink.change=<變更> speclink.discussion= speclink.skill=<技能> speclink-herd.task=
  討論：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion=<討論> speclink.skill=<技能> speclink-herd.task=
  其他：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion= speclink.skill= speclink-herd.task="<一句話>"
- 討論的名稱一想好就標，不等記錄建立。還不知道是哪個變更時，先只標 speclink.skill、清掉其他三個，知道了再補。<一句話>用使用者的語言寫在做什麼，一行以內。
```

開別的 agent 那一行也補上：不是做變更時，`--label` 改用 `speclink-herd.task="<一句話>"`。整段維持 20 行以內的既有上限，因為每一次對話都會讀到它。`EDITION` 的版本號改成 2。

### D3：哪些字算討論名稱

`promptLabels` 判斷 `/speclink-discuss` 與 `/speclink-propose --from-discussion` 後面的第一段字：

| 第一段字 | 結果 |
| --- | --- |
| 只有英數與連字號，而且以英數開頭 | 當成討論名稱 |
| 含有中文等非 ASCII 的字，而且專案裡有這場進行中的討論 | 當成討論名稱 |
| 其他（網址、檔案路徑、題目、沒有寫） | 不當成名稱，只標技能 |

新的討論名稱一定是英文與連字號，但以前的可以是中文，所以中文要查。`/speclink-propose` 沒有寫 `--from-discussion` 時，後面是要做的事，不是討論，所以只標技能。

查的方式是在事件的 `cwd` 執行 `speclink discuss list --json`，比對 `slug` 完全相同；它在連到遠端的專案也能用，直接看檔案則不行。只有第一段字含非 ASCII 字、又沒有 `/` 時才查，所以平常的訊息不會多一個程序。找不到 `speclink`、逾時（2 秒）或讀不懂時，當成沒有這場討論。

`model.js` 維持純邏輯：`promptLabels` 與 `hookLabels` 多一個可省略的參數，是「有沒有這場討論」的函式，沒給時一律當成沒有。執行指令的部分放在新的 `integrations/herdr/mods/speclink/live-discussion.mjs`，`label-skill.mjs` 與 `pi-labels.ts` 都用它。

### D4：認不出名稱時，要不要清掉以前的名稱

- 使用者送出訊息（`UserPromptSubmit`）：這是新的工作，`speclink.change` 與 `speclink.discussion` 都清掉，和現在沒有寫名稱時相同
- 模型自己叫用討論類的技能（`PostToolUse` 的 `Skill`）：只改 `speclink.skill`，不動名稱。規則第 2 版要 agent 先標記再開始做，這時名稱可能剛標好，清掉的話又變回沒有名稱

清掉名稱的事件也一起清掉 `speclink-herd.task`：送出技能指令，以及 `/clear`、`/resume`。這一步加在 `hookLabels`；`skillLabels` 不動，因為面板用它當 `hc run` 開啟時的標籤，新的終端機沒有舊的那一句。

### D5：Speclink Herd 交出工作時也清掉那一句

`work.rs` 的 `StepWork::labels` 是 app 交出工作時貼的標籤，空字串是清掉以前的。加上 `speclink-herd.task` 為空字串，否則交出沒有名稱的技能（例如查規格）時，左欄會寫著上一件工作。`board.rs` 的 `set_work_change`（從終端機卡換標記）不動它：選「不標記」之後，agent 自己寫的那一句仍然是對的。

`reopen.rs` 的 `KEPT` 加上這個標籤，重新打開的 agent 接的是同一段對話，名稱也要相同。

## Implementation Contract

**行為**

- 規則檔的段落換成第 2 版；已經同意過的 agent 由既有的自動更新處理
- 名稱的來源照 `herd-app` 的表
- hook 照 `herdr-work-labels` 的兩條需求

**標籤**

| 標籤 | 值 | 誰寫 | 誰讀 |
| --- | --- | --- | --- |
| `speclink-herd.task` | 一句話；空字串是清掉 | agent（`hc label`） | Speclink Herd 的列與終端機卡 |

**hook 的介面**

- `hookLabels(event, hasDiscussion)`、`promptLabels(prompt, hasDiscussion)`：`hasDiscussion` 是 `(slug) => boolean`，可省略
- `live-discussion.mjs` 匯出 `hasDiscussion(cwd)`，回傳上面那個函式；`cwd` 沒有值時用程序目前的資料夾

**失敗時**

- hook 查不到、逾時或 `hc` 貼不上：不輸出任何東西，也不擋住使用者的訊息，和現在相同
- `speclink-herd.task` 只有空白：當成沒有值，看下一個來源

- hook 從指令讀不出完整的名稱（接著變數、網址）：不貼，和認不得的指令相同

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：名稱來源表的每一列、交出工作與重新打開的標籤、規則的文字與版本
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs`：D3 的每一種第一段字、D4 的兩種事件、`hasDiscussion` 對假的 `speclink` 的四種結果（有、沒有、逾時、輸出不是 JSON）

**範圍**

- 範圍內：規則檔的內容、名稱的來源、hook 的名稱判斷（訊息、技能與指令）與清除、兩份 Herdr 面板說明
- 範圍外：Herdr 面板的畫面、CLI 回報的標籤、左欄的外觀

## Risks / Trade-offs

- [agent 沒有照規則標記] → 名稱退回它回報的標題，和現在相同；從 app 按出來的工作不受影響
- [英文題目的第一個字會被當成名稱，例如 `/speclink-discuss should we use SSE`] → 討論建立時，CLI 回報的標籤會換成真的名稱；規則也要 agent 一想好名稱就標
- [使用者電腦上的 hook 還是舊的] → 重新安裝 Herdr 面板；README 寫明，任務最後由使用者確認
- [中文名稱要多跑一次 `speclink`] → 只在第一段字含非 ASCII 字時執行，2 秒逾時，hook 本身的上限是 5 秒
- [跨平台] → `execFileSync` 不經過 shell，三個平台相同；Windows 的 npm 安裝版是 `speclink.cmd`，`execFileSync` 找不到時當成沒有這場討論，只標技能
- [既有輸出的回歸] → 不碰 CLI 的輸出與 golden；hook 沒有輸出
- [規則變長] → 有測試固定在 20 行以內

## 同類位置

2026-12-25 搜尋 `speclink.discussion` 與 `speclink.change` 在 `apps/herd`、`integrations/herdr`、`crates/adapters/speclink-cli` 裡被寫入的每一處：

| 位置 | 值從哪裡來 | 會不會貼到不像名稱的字 | 結論 |
| --- | --- | --- | --- |
| `integrations/herdr/mods/speclink/model.js` 的 `promptLabels`，使用者的訊息 | 技能指令後面的第一段字 | 會，就是這次回報的錯 | 照 D3 修 |
| 同檔的 `hookLabels`，模型叫用技能 | 技能的參數，走同一個判斷 | 會 | 照 D3、D4 修 |
| 同檔的 `commandLabels`，agent 跑的 `speclink` 指令 | 從指令的文字比對 | 會：`OUT=$(speclink new change add-a)` 貼成 `add-a)`，而且在 CLI 回報之後才貼，會蓋掉正確的名稱；`add-${n}` 與網址也整串貼上 | 一併修：名稱只有英數、`.`、`_`、`-` 與非 ASCII 的字，後面要接空白、引號或 shell 的符號，否則不貼 |
| 同檔的 `skillLabels`，面板與技能跳窗 | 看板上的變更與討論 | 不會 | 不改。交給現有的 agent 時不清 `speclink-herd.task`：那個 agent 收到指令時，它的 hook 或規則會清 |
| 同檔開新分頁的標籤（`change.name`、`discussion.slug`） | 看板上的變更與討論 | 不會 | 不改 |
| `apps/herd/core/src/work.rs` 的 `StepWork::labels`；`launch.rs` 開新的 agent 用同一份 | 前端交來的名稱，貼之前 `check_work` 確認它在專案裡 | 不會 | 只加 D5 的清除 |
| `apps/herd/core/src/board.rs` 的 `set_work_change` | 使用者選的變更，貼之前 `active_change` 確認過 | 不會 | 不改 |
| `apps/herd/core/src/reopen.rs` 的 `KEPT` | 關掉前那個終端機的標籤 | 只有原本就貼錯時 | 不改，錯的來源在上面修 |
| `apps/herd/core/assets/herdr-guide.zh-TW.md` | agent 照規則自己填 | 規則要它填名稱 | 照 D2 改 |
| `integrations/herdr/skills/herdr-speclink/SKILL.md` 開分頁的標籤 | agent 從 `speclink plan` 等指令讀到的名稱 | 不會 | 不改 |
| `crates/adapters/speclink-cli/src/terminal_report.rs` | 解析過的指令列參數，而且指令成功才貼 | 不會 | 不改 |

`apps/herd/src/panelRules.ts` 的 `asPanel` 與 `asComing` 只是把已有的資料排成面板規則讀的形狀，不會寫進終端機。

## 銳角檢查的結論

| 外部輸入 | 檢查 | 結論 |
| --- | --- | --- |
| 訊息的第一段字 | 會不會被當成指令或參數執行 | 不會。`hc` 與 `speclink` 都以 `execFileSync` 的參數陣列執行，不經過 shell；這段字不交給 `speclink`，只拿來比對查到的 `slug`；交給 `hc label` 時一定接在 `speclink.discussion=` 後面，不會變成旗標 |
| 訊息的第一段字 | 每一則訊息都多跑一個程序 | 不會。只有討論類的技能、含非 ASCII 字又沒有 `/` 時才查，有測試固定 |
| 事件的 `cwd` | 沒有值、不存在或不是字串 | 沒有值時用程序目前的資料夾；其他的執行失敗，當成沒有這場討論 |
| 事件的 `cwd` | 在不可信的資料夾執行 `speclink` | `speclink discuss list` 只讀，而 agent 本來就在同一個資料夾執行。macOS 與 Linux 只從 PATH 找執行檔；Windows 會先找目前的資料夾，hook 原本執行 `hc` 時就是如此，這次不另外處理 |
| `speclink` 的輸出 | 不是 JSON、少了欄位、型別不對、結束碼不是 0 | 都當成沒有這場討論，有測試固定 |
| `speclink` 的執行 | 卡住，或不理會結束訊號 | 2 秒後以 `SIGKILL` 結束，有測試固定。加上貼標籤的 3 秒，不超過 hook 的上限 5 秒 |
| `speclink-herd.task` 的值 | 終端機裡的程式都能寫，可能很長或帶標記語言 | 只當成文字顯示：左欄、終端機卡與通知都不解讀它，和 agent 回報的標題相同。它不能冒充變更或討論：排在兩者之後，種類是一般文字，不會變成可以點的變更 |
| `speclink-herd.task` 的值 | 只有空白 | 當成沒有值，看下一個來源 |

沒有新增設定，也沒有新的預設值。`hasDiscussion` 沒有給時當成沒有這場討論，是只標技能的那一邊，漏給不會貼錯。

## Open Questions

沒有未決的問題。
