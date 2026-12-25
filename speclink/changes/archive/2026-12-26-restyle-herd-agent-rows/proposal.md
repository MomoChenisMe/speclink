## Why

同時開很多 agent 的開發者，在 Speclink Herd 的左欄看不出誰快做完：連著好幾列的第二行都寫「實作」，進度要另外打開看板才看得到。工作中的藍點只有明暗變化，不容易看出它還在動；一般終端機又全部用同一個圖示，分不出哪個在跑測試、哪個是資料庫。

使用情境是實作、品質關卡與寫提案同時進行的時候：使用者只看左欄，就要知道每個 agent 做到哪裡、誰在等他。需求來自討論 `herd-agent-row-status`，使用者看過安裝版後決定拿掉做法的文字，改用圖示與進度。看板的卡片有同樣的問題：每張都寫「工作中」與「停下來之後才有下一步」，轉圈圈已經說明了，使用者決定看板也照左欄的規則。

## What Changes

- 工作中的圓點改成藍色的轉圈圈；左欄、看板的卡片、路線圖、手動驗收、終端機卡與搜尋都一樣。其他狀態維持圓點，顏色不變
- 有在做變更或討論的 agent，左欄的第二行不寫「實作」「寫提案」「討論」，改成圖示加進度，例如鎚子與 `4/15`；閒著時也顯示
  - 討論是對話框與第幾輪，提案是燈泡，實作是鎚子，任務都做完是勾
  - 有審查或驗證的狀態時，印章與盾牌取代鎚子或勾；變更有 worktree 時多一個分支圖示
  - 圖示與顏色和看板的卡片相同；任務打勾後 5 秒內更新
- 在等使用者或出錯時，進度後面仍寫出原因，例如「9/9 · 在問你問題」，整行換成狀態的顏色
- 做法的完整名稱留在滑鼠提示、無障礙名稱與終端機卡上方
- 沒有變更也沒有討論的 agent、讀不到看板的專案，第二行照舊寫文字
- 看板卡片上的 agent 也只用轉圈圈或圓點表示狀態，文字移到滑鼠提示；在等使用者或出錯時才寫出來，例如「品質關卡 · 在問你問題」
- 看板卡片上的 agent 還在忙時，不再有「停下來之後才有下一步」那一列；它的「⋯」裡的項目併進 agent 的「⋯」，一項都沒有少
- 一般終端機依執行的程式換圖示，單色灰，共 14 種；認不出來時維持現在的終端機圖示

不改的：兩行的排法、編號、列的順序、收合與連接線（由 `add-herd-terminal-tree` 做）、看板卡片上寫的做法名稱（卡片已經有進度條與審查的章，不重複放圖示與數字）、路線圖的排版（由 `restyle-herd-project-view` 做）、專案頁與手動驗收寫出的狀態文字。

這次推翻 `add-herd-terminal-tree` 的兩項「不做」：在左欄寫任務進度、依程式換圖示。前者是因為使用者要不打開看板就看得到；後者是因為判斷要用的資料 herdr-core 已經給了。

查過的相關規格：`herd-app`（左欄的列、agent 的標誌）、`herd-terminal`（終端機卡上方）、`herd-start-work`（開工後左欄寫什麼、進度多久更新）、`herd-project-page`（沒有 Speclink 的專案）、`herd-board`（卡片寫出誰在做、agent 的選單）、`herd-detail-pages`（有 agent 在做的卡片要能從「⋯」看整頁詳情，這次仍然可以）、路線圖的規格（只寫「狀態圓點」，圓點的樣子由 `herd-app` 規定，不必改）。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 左欄第二行改成圖示與進度、工作中的圓點改成轉圈圈、一般終端機依程式換圖示
- `herd-terminal`: 終端機卡上方仍寫出做法的文字，不再和左欄的第二行相同
- `herd-start-work`: 開工與送出下一步之後，做法的名稱在滑鼠提示裡，不在第二行
- `herd-project-page`: 專案頁的一格仍寫出正在做的事的文字
- `herd-board`: 卡片上的 agent 只在要使用者處理時寫出狀態文字；沒有下一步可按時不多占一列

## Impact

- Affected specs: `herd-app`、`herd-terminal`、`herd-start-work`、`herd-project-page`、`herd-board`
- 影響的 app 與套件：apps/herd（前端與 `speclink-herd-core`）、packages/ui、apps/desktop（只換成共用的圖示對照，畫面不變）
- Affected code:
  - New:
    - apps/herd/src/rowProgress.ts
    - apps/herd/src/components/RowProgress.tsx
    - apps/herd/src/toolIcons.tsx
    - apps/herd/core/src/tools.rs
    - apps/herd/core/src/tools/tests.rs
    - apps/herd/src/components/CardFooter.tsx
    - apps/herd/src/__tests__/rowProgress.test.tsx
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/agentIcons.tsx
    - apps/herd/src/board.ts
    - apps/herd/src/herdState.ts
    - apps/herd/src/skillPicker.ts
    - apps/herd/src/work.ts
    - apps/herd/src/components/FollowWork.tsx
    - apps/herd/src/components/ProjectColumn.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/CardAgent.tsx
    - apps/herd/src/components/AgentCard.tsx
    - apps/herd/src/components/AgentChip.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/panelRules.ts
    - apps/herd/src/components/CheckItem.tsx
    - apps/herd/core/src/lib.rs
    - apps/herd/core/src/rows.rs
    - apps/herd/core/src/rows/tests.rs
    - apps/herd/core/src/reopen/tests.rs
    - apps/herd/core/src/flockbell.rs
    - apps/herd/core/src/flockbell/tests.rs
    - apps/herd/src/__tests__/agentIcons.test.tsx
    - apps/herd/src/__tests__/projectColumn.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/startWork.test.tsx
    - apps/herd/src/__tests__/openBoard.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/detailPages.test.tsx
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/searchDialog.test.tsx
    - apps/herd/src/__tests__/skillPicker.test.tsx
    - packages/ui/src/stage.ts
    - packages/ui/src/index.ts
    - packages/ui/src/components/ui/status-pill.tsx
    - packages/ui/src/components/KanbanBoard.tsx
    - packages/ui/src/__tests__/statusPill.test.tsx
    - packages/ui/src/__tests__/kanban.test.tsx
    - apps/desktop/src/panel/TrayPanel.tsx
  - Removed: (none)
- 相依：`add-herd-terminal-tree` 先做（同一列、同一條需求）；`restyle-herd-project-view` 先做（它重畫 agent 那一列，並新增 apps/herd/src/components/AgentChip.tsx，這次把裡面的圓點也換成轉圈圈）
- `add-herd-side-board` 可以同時做：它的看板清單也用 `AgentLine`，狀態文字會跟著這次的規則；兩個都改 apps/herd/src/components/NextStep.tsx，後合併的那個要處理衝突
- `add-herd-lead-button` 排在這次之後：它也改「正在做的事優先取 Speclink 的標籤」，開工前要把這次的內容併進去
- 圖檔：取自 simple-icons 16.41.0（CC0-1.0），把用到的 14 個向量寫進程式，不新增套件
- 三種形態：沒有新增或改變引擎命令、CLI 動詞、文件種類與技能步驟，所以本機、遠端與內嵌宿主都不受影響
