---
topic: 我希望如果是工作中可以有轉圈圈的效果，另外狀態也要有對應的顏色，例如如果是做task要顯示task進度，品質關卡、worktree 要有圖示，提案的部分也要有呈現的方式，幫我規劃一下，然後工作中、做完了這些希望可以用點點去呈現，這樣就不會太多字在左側了
slug: herd-agent-row-status
status: promoted
created: 2026-12-25
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: restyle-herd-agent-rows
---

# Discussion: 我希望如果是工作中可以有轉圈圈的效果，另外狀態也要有對應的顏色，例如如果是做task要顯示task進度，品質關卡、worktree 要有圖示，提案的部分也要有呈現的方式，幫我規劃一下，然後工作中、做完了這些希望可以用點點去呈現，這樣就不會太多字在左側了

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者對照 Herdr 的 Agent 清單與 Speclink Herd 的設計稿，要求左欄少寫字，改用圖示、顏色與圓點表達狀態與進度。需求清楚，沒有經過釐清階段。看過 2026-12-25 22:52 建置的版本（含已封存的 `restyle-herd-sidebar`）之後，使用者再要求拿掉「實作」「提案」「討論」這些字。
相關的規格與變更：規格 `herd-app`（「每一列顯示編號、狀態與正在做的事」「正在做的事優先取 Speclink 的標籤」）、`herd-roadmap`、`herd-start-work`；進行中 `add-herd-terminal-tree: herd-app`、`restyle-herd-settings-and-dialogs: herd-app`、`restyle-herd-project-view: herd-roadmap`、`restyle-herd-project-view: herd-start-work`、`add-herd-side-board: herd-start-work`；另有 `align-herd-agent-view` 改同一條終端機卡標題列。
Prior discussions: herd-match-design, herd-board-beside-new-agent, speclink-herd-steps-2-to-4, speclink-herd-app, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-25)

**Focus**: 左欄的一列怎麼用最少的字，寫出 agent 的狀態與工作做到哪裡
**Position**: 最右邊只表示 agent 的狀態，第二行用圖示與進度表示工作做到哪裡，「實作」「寫提案」「討論」這些字拿掉。
- 使用者看過安裝版後的修正：做法的名稱不用文字呈現，正在做的事改成任務進度。原本的假設是保留文字、把圖示與進度加在右邊
- 工作中從明暗變化的圓點改成轉圈，其他狀態維持圓點；現況是 `packages/ui/src/components/ui/status-pill.tsx` 的 `StatusDot` 加 `pulse`，在 `apps/herd/src/components/TerminalRow.tsx` 使用。和現有規格衝突（進行中的 `add-herd-terminal-tree` 會改：每一列顯示編號、狀態與正在做的事），規格寫「緩慢明暗變化」
- 轉圈建議用藍色：橘色在這裡代表在等使用者，Herdr 的金色太接近
- 狀態文字已經拿掉、只留圓點：`restyle-herd-sidebar` 已落地，不用再做
- 進度、審查、驗證與 worktree 的資料看板已經有：`packages/ui/src/adapter.ts` 的 `ChangeItem`（`completedTasks`、`totalTasks`、`reviewStatus`、`verifyStatus`、`worktree`）；不在主區的專案由 `apps/herd/src/board.ts` 的 `useFollowedBoard` 讀，現在只有標記了變更的專案才讀（`apps/herd/src/App.tsx`）
- 圖示與顏色和看板同一套：`packages/ui/src/components/KanbanBoard.tsx` 的欄位圖示、`packages/ui/src/stage.ts` 的階段色、`reviewStyle.tsx` 與 `verifyStyle.tsx`
- `add-herd-terminal-tree` 的設計把「在左欄寫任務進度」列為不做，理由是看板上已經有；這次推翻它，因為使用者要在不打開看板時就看得到
- 和前面變更的重疊：`add-herd-terminal-tree` 改同一列與同一條需求；`restyle-herd-project-view` 改 `CardAgent.tsx` 並新增 `AgentChip.tsx`，都會畫圓點；`align-herd-agent-view` 只在終端機卡標題列加返回；`add-herd-side-board` 沿用 `AgentLine`；`restyle-herd-skill-picker` 與 `restyle-herd-settings-and-dialogs` 沒有重疊。兩個有重疊的都已經開了 worktree
**Open**: 拿掉文字後要一行還是兩行；沒有在做變更或討論的 agent 第二行寫什麼；在等使用者與出錯時的文字留不留；轉圈的顏色；圓點與轉圈是否連看板、路線圖、終端機卡一起改；另開變更還是併入 `add-herd-terminal-tree`

### Round 2 — interview (2026-12-25)

**Focus**: 拿掉做法的文字之後，第二行寫什麼；沒有在做變更或討論的 agent 又寫什麼
**Position**: 維持兩行，第二行是階段圖示加進度；沒有變更也沒有討論的 agent，保留它自己寫的那一句話。
- 使用者同意整張對照：討論是對話框（桃紫）加第幾輪；提案是燈泡（青綠）加 `0/7`，任務還沒列出來時只有燈泡；實作是鎚子（藍）加 `4/15`；任務都做完是勾（綠）加 `9/9`；有審查或驗證的狀態時，印章與盾牌取代鎚子或勾；在 worktree 裡時，分支圖示排在進度前面
- 維持兩行：安裝版的截圖裡，兩行時名稱已經被截短，有兩列都只剩相同的開頭
- 「併入新需求」「提交」「封存」「合併」沒有自己的圖示，顯示變更目前的階段；完整名稱留在滑鼠提示、無障礙名稱與終端機卡上方
- 在等使用者與出錯時仍寫出原因，因為只看圓點分不出在等什麼，例如「9/9 · 在問你問題」
- 統籌別人的 agent 沒有進度可寫，那一句話是唯一看得出它在做什麼的地方
- 工作中用藍色的轉圈，看板的卡片、路線圖與終端機卡一起換；另開一個變更，排在有重疊的 `add-herd-terminal-tree` 與 `restyle-herd-project-view` 之後。使用者看過這三項，沒有要改
**Ruled out**: 一行（照 Herdr）— 名稱會更短，更難分辨；轉圈用金色 — 和代表在等使用者的橘色太接近；沒有變更的 agent 只占一行 — 看不出它在做什麼；併入 `add-herd-terminal-tree` — 已經有 agent 在實作，會打斷它
**Open**: 一般終端機能不能像 Herdr 那樣，依執行的程式換圖示

### Round 3 — interview (2026-12-25)

**Focus**: 一般終端機能不能像 Herdr 那樣，依執行的程式換圖示；子 agent 能不能收合
**Position**: 可以換圖示，和狀態、進度放在同一個新變更；收合已經在 `add-herd-terminal-tree` 裡，不用另外做。
- 資料已經有：`apps/herd/core/src/hc.rs` 的 `Foreground` 帶 `name` 與 `argv`，`apps/herd/core/src/rows.rs` 的 `program()` 已經會看 `argv` 認 agent
- Herdr 用一份內建的對照表（124 種），以 node 執行的看它跑的是什麼，例如 `node .../vite` 是 Vite；清單裡畫成單色
- 14 種：Node、npm、pnpm、Bun、Vite、Vitest、TypeScript、Rust、Python、Go、PostgreSQL、Redis、Docker、Git；單色灰，彩色留給 agent；認不出來或停在 shell 時維持現在的終端機圖示
- 實測四個執行中的終端機：`cargo test` 與 `node vite.js` 認得出來；`npm exec vitest run` 的 `argv` 被 npm 改成一整句，拆開就認得出來；Vitest 的子程序把自己的名稱改成測試檔名，認不出來
- `add-herd-terminal-tree` 的設計把「依程式換圖示」列為不做，理由是要另外收集標誌並判斷每個終端機在跑什麼；這次推翻它，因為使用者要求，而且判斷要用的資料已經收得到
- 收合：`add-herd-terminal-tree` 的需求是「底下有其他終端機的列」都有小箭頭，子 agent 與一般終端機都算。查證時做到 10/13
- 新的重疊：`add-herd-lead-button` 改「正在做的事優先取 Speclink 的標籤」，名稱表多一列「統籌」；統籌的 agent 沒有變更與討論，照 Round 2 的規則仍寫文字，兩邊不抵觸
**Ruled out**: 照搬 124 種 — 多半用不到；彩色的程式標誌 — 分不出 agent 與終端機；併入 `add-herd-terminal-tree` — 已經快做完
**Open**: none

## Conclusion

**Decision**: 左欄的一列用圖示、顏色與進度取代文字：最右邊只表示 agent 的狀態，第二行表示工作做到哪裡，一般終端機依執行的程式換圖示；全部放在一個新變更 `restyle-herd-agent-rows`。
- 狀態：工作中是藍色的轉圈，其他狀態維持圓點，顏色不變；系統要求減少動態效果時不轉。看板的卡片、路線圖與終端機卡的「工作中」一起換成轉圈，同一種狀態到處長得一樣
- 維持兩行。有標記變更或討論的 agent，第二行不寫做法的名稱，改成圖示加進度，閒著時也顯示：
  - 討論：對話框（桃紫），接第幾輪，例如「2 輪」
  - 提案中，或正在寫提案：燈泡（青綠），接 `0/7`；任務還沒列出來時只有燈泡
  - 進行中：鎚子（藍），接 `4/15`
  - 已就緒：勾（綠），接 `9/9`
  - 有審查或驗證的狀態時，印章與盾牌取代鎚子或勾，顏色照看板的卡片：檢查中藍、通過紫、之後又有改動琥珀；進度的數字是階段的顏色
  - 變更有 worktree 時，藍色的分支圖示排在進度前面
- 圖示、顏色與資料和看板的卡片同一份；任務打勾後 5 秒內更新
- 沒有自己圖示的做法（併入新需求、提交、封存、合併）顯示變更目前的階段；做法的完整名稱留在滑鼠提示、無障礙名稱與終端機卡上方
- 沒有變更也沒有討論的 agent，第二行照舊寫文字：做法的名稱或它自己寫的那一句話，例如「統籌」
- 在等使用者或出錯時，圖示與進度後面仍寫出原因，整行換成狀態的顏色，例如「9/9 · 在問你問題」
- 一般終端機的圖示依前景程式決定，單色灰，先做 14 種：Node、npm、pnpm、Bun、Vite、Vitest、TypeScript、Rust、Python、Go、PostgreSQL、Redis、Docker、Git
  - 用 node 或 bun 執行的看它跑的是什麼，例如 `node .../vite.js` 是 Vite，不是 Node
  - npm 把參數改成一整句時拆開來看，例如 `npm exec vitest run` 是 Vitest
  - 認不出來、停在 shell 或程式結束後，是現在的終端機圖示；滑鼠提示與無障礙名稱照舊寫程式名稱
  - 圖檔取自授權允許的公開圖示集，寫提案時逐一確認
- 和進行中變更的關係：
  - 排在 `add-herd-terminal-tree` 之後：同一列、同一條需求；它的設計把「在左欄寫任務進度」與「依程式換圖示」列為不做，這次推翻
  - 排在 `restyle-herd-project-view` 之後：它改看板與路線圖上 agent 那一列的圓點
  - `add-herd-lead-button` 改「正在做的事優先取 Speclink 的標籤」的名稱表；這次也會改這一條，寫提案時以它的內容為底，或排定先後
  - 收合子 agent 與終端機、一般終端機只占一行、連接線，都由 `add-herd-terminal-tree` 做，這次不重做
**Rationale**: 使用者開很多 agent 時，左欄連著好幾列都寫「實作」，看不出誰快做完；進度的數字比做法的名稱有用，而圖示與顏色和看板相同，不用另外學。會停住等人處理的狀態仍寫文字，因為只看顏色分不出在等什麼。
**Rejected alternatives**:
- 一行，照 Herdr — 名稱會更短，兩行時已經有列分不出來
- 轉圈用 Herdr 的金色 — 和代表在等使用者的橘色太接近
- 沒有變更的 agent 只占一行 — 看不出它在做什麼
- 併入 `add-herd-terminal-tree` — 已經有 agent 在實作，而且快做完
- 照搬 Herdr 的 124 種程式圖示 — 多半用不到
- 程式圖示用彩色 — 彩色留給 agent，左欄才能一眼分出兩者
**Deferred**: none
**Capture to**: proposal, design, spec, tasks
**Next**: /speclink-propose --from-discussion herd-agent-row-status
