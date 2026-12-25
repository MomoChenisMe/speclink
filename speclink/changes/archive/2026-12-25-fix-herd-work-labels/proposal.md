## Why

使用者在 Speclink Herd 同時顧好幾個 agent 時，靠左欄的名稱認出誰在做什麼，但現在有兩種情況認不出來：以 `/speclink-discuss <網址>` 開討論後，左欄與右欄的標題變成那串網址；在統籌別人、沒有對應變更的 agent，名稱只有「Claude Code」。

前者是錯誤：Herdr 面板附的 hook 把技能後面的第一段字直接當成討論名稱貼上去。後者是規則沒有涵蓋：寫進個人規則檔的「Herdr 用法」只教 agent 標記 Speclink 的工作，而且寫「不確定是哪一個就先不標」。

目標使用者是用 Speclink Herd 同時顧好幾個 agent 的開發者，影響討論、提案到封存的每個階段：每個階段都靠名稱認人。

來源是討論 `herd-match-design` 的 cut 1（使用者 14 點要求的第 13、14 點）。

## What Changes

- 「Herdr 用法」改成第 2 版：agent 收到工作後先標記，再開始做；換了工作就重新標記
- Speclink 的工作照舊標技能與變更或討論；討論名稱一想好就標，不等記錄建立；還不知道是哪個變更時先只標技能
- 其他工作用新的標籤 `speclink-herd.task` 寫一句在做什麼
- 左欄與終端機卡的名稱多一個來源：`speclink-herd.task` 排在變更與討論之後、agent 回報的標題之前
- 從 Speclink Herd 交出新工作時，清掉那個 agent 以前寫的那一句；重新打開剛關掉的 agent 時，把那一句帶回來
- Herdr 面板附的 hook 不再把網址、檔案路徑或題目當成討論名稱，只標技能
- 同一個 hook 從 agent 跑的 `speclink` 指令讀名稱時，不再把後面的 shell 符號一起貼上（`OUT=$(speclink new change add-a)` 以前貼成 `add-a)`）
- 同一個 hook 不再把檔名等字當成變更名稱（`/speclink-ingest plan.md` 以前貼成 `plan.md`）；從討論建立變更而讀不出討論名稱時，不再清掉討論的標籤；在 Speclink Herd 重新打開 Claude Code 時，不再清掉剛帶回來的標籤

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或產生的技能。以前同意過「Herdr 用法」的使用者，打開新版後規則檔裡的那一段會自動換成第 2 版並通知，可以看差異與還原，這是既有的行為。使用者電腦上的 hook 是安裝的副本，要重新安裝 Herdr 面板才會換成新的。

三種形態：沒有新增引擎命令、動詞、文件種類或技能步驟。hook 查討論是否存在時用既有的 `speclink discuss list --json`，本機 repo 與連到遠端的 checkout 都可用；內嵌宿主沒有 Herdr 的終端機，不適用。

## Capabilities

### New Capabilities

- `herdr-work-labels`: Herdr 面板附的 hook 從使用者送出的訊息、技能與 `speclink` 指令推斷名稱時，哪些字算名稱、不算時貼什麼，以及換工作時清掉哪些標籤。現有規格沒有涵蓋：`terminal-activity-report` 管的是 `speclink` CLI 自己回報的標籤，並寫明面板不在範圍內；`herd-start-work` 只管從 Speclink Herd 按出來的工作；`herd-agent-guide` 管規則檔的文字，不管 hook

### Modified Capabilities

- `herd-agent-guide`: 「內容教 agent 怎麼在 Herdr 裡工作」改成收到工作先標記，涵蓋沒有用 Speclink 的工作
- `herd-app`: 「名稱優先取變更或討論」多一個來源 `speclink-herd.task`
- `herd-start-work`: 「自動貼上工作的標籤」在交出新工作時清掉以前的 `speclink-herd.task`
- `herd-agent-lifecycle`: 新增一條，重新打開的 agent 帶回 `speclink-herd.task`

## Impact

- Affected specs: `herdr-work-labels`（新增）、`herd-agent-guide`、`herd-app`、`herd-start-work`、`herd-agent-lifecycle`
- Affected code:
  - New:
    - integrations/herdr/mods/speclink/live-discussion.mjs
    - scripts/herdr/live-discussion.test.mjs
  - Modified:
    - apps/herd/core/assets/herdr-guide.zh-TW.md
    - apps/herd/core/src/guide.rs
    - apps/herd/core/src/guide/tests.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/work.rs
    - apps/herd/core/src/work/tests.rs
    - apps/herd/core/src/board/tests.rs
    - apps/herd/core/src/reopen.rs
    - apps/herd/core/src/reopen/tests.rs
    - integrations/herdr/mods/speclink/model.js
    - integrations/herdr/mods/speclink/label-skill.mjs
    - integrations/herdr/mods/speclink/pi-labels.ts
    - integrations/herdr/README.md
    - integrations/herdr/README.en.md
    - scripts/herdr/panel-model.test.mjs
  - Removed: (none)
- Affected crates and apps: `speclink-herd-core`、Herdr 面板的 hook（integrations/herdr）。不影響 `speclink-core`、CLI、Server、Node SDK 與 Speclink Desktop，不新增相依
- 相依：沒有。這個變更和同一場討論的其他五個變更互不相依，可以先做
