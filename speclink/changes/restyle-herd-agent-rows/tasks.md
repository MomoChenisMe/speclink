## 1. 共用的圓點與階段圖示

- [ ] 1.1 轉圈圈的失敗測試：packages/ui/src/__tests__/statusPill.test.tsx 把 `pulse` 的案例換成 `busy`，斷言有 `busy` 時是圓環（有框、沒有底色）、帶一個 `animate-spin` 與 `motion-reduce:animate-none`、占的寬度與圓點相同、不念出來；沒有 `busy` 時樣式類別不變。驗證：`npm test -w packages/ui` 只有這些新案例失敗 <!-- speclink-task:tsk_01MAPW2XVNF74T6VK1HT4R2PDB -->
- [ ] 1.2 工作中的圓點轉圈（D1：轉圈圈做在共用的狀態圓點裡）：`StatusDot` 以 `busy` 取代 `pulse`，`StatusPillLabel` 多一個可省略的 `busy`，減少動態效果時是不動的圓環；改 packages/ui/src/components/ui/status-pill.tsx，並讓 apps/herd/src/components/TerminalRow.tsx 改用 `busy`。驗證：`npm test -w packages/ui` 通過，搜尋 `pulse=` 與 `pulse }` 在 apps/herd/src 沒有命中 <!-- speclink-task:tsk_01MAPW2XVN9QAMV8JCK91SJQKW -->
- [ ] 1.3 階段的圖示只留一份對照（D5）：packages/ui/src/stage.ts 匯出 `STAGE_GLYPH`（燈泡、鎚子、勾），packages/ui/src/index.ts 一併匯出，packages/ui/src/components/KanbanBoard.tsx 與 apps/desktop/src/panel/TrayPanel.tsx 改用它並刪掉自己的那一份，兩處畫面不變。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過，沒有為此修改 apps/desktop 的測試 <!-- speclink-task:tsk_01MAPW2XVNBY2GEV4T3Q3XDFFD -->

## 2. 一般終端機的圖示

- [ ] 2.1 認出程式的失敗測試：apps/herd/core/src/tools/tests.rs 逐列斷言規格範例表的 10 種指令，另加對照表裡每一個檔名、帶 `.exe` 與反斜線的 Windows 路徑、`npx vite`、`pnpm exec tsc`、`bunx vitest`，以及空的 `argv` 與只有空字串時回傳 `None`。驗證：`cargo test -p speclink-herd-core tools` 只有這些新案例失敗 <!-- speclink-task:tsk_01MAPW2XVN6V97CQTWS5B15MQ2 -->
- [ ] 2.2 由 core 認出執行的程式（D6）：新的 apps/herd/core/src/tools.rs 依 D6 的三個步驟回傳 14 種之一或 `None`；`Row` 多一個只有一般終端機才有的 `tool`，`None` 時不寫進 JSON，前端型別在 apps/herd/src/herdState.ts；`program` 的意義不變，關閉終端機的判斷不受影響。驗證：`cargo test -p speclink-herd-core` 通過，apps/herd/core/src/rows/tests.rs 斷言 JSON 裡 `tool` 是小寫字串、agent 的列沒有這個欄位 <!-- speclink-task:tsk_01MAPW2XVNX5YBCDTG6JWZMDEN -->
- [ ] 2.3 一般終端機的圖示依執行的程式（D7：程式圖示是寫在程式裡的向量）：新的 apps/herd/src/toolIcons.tsx 有 14 個取自 simple-icons 16.41.0 的向量，檔頭寫出處與 CC0-1.0；apps/herd/src/agentIcons.tsx 的 `AgentIcon` 收可省略的 `tool`，畫成灰色並念出產品名，沒有時照舊是終端機圖示，滿足「agent 的標誌是彩色」；左欄、終端機卡、專案頁的一格與搜尋傳入 `row.tool`，選單不傳。先在 apps/herd/src/__tests__/agentIcons.test.tsx 寫失敗的案例。驗證：`npm test -w apps/herd` 通過，apps/herd/package.json 沒有新的相依 <!-- speclink-task:tsk_01MAPW2XVNV2G6BTWTZVAWSA5H -->

## 3. 進度的資料

- [ ] 3.1 一個函式決定第二行寫什麼（D2）：新的 apps/herd/src/rowProgress.ts 依 D2 的順序回傳四種結果。先在 apps/herd/src/__tests__/rowProgress.test.tsx 寫失敗的案例：變更三個階段、正在寫提案、討論的回合數、同時有變更與討論時以變更為準，以及「沒有進度可寫時照舊寫文字」的四種情況回傳 null。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAPW2XVNQRJRBJGEFMFEE6SZ -->
- [ ] 3.2 後端也監看只有討論的專案（D3）：apps/herd/core/src/flockbell.rs 監看的專案包含只標記了討論的 agent，它的討論多一個回合時送出 `work-changed`；寫給 flockbell 的內容仍只有標記了變更的 agent，代測中的 agent 照舊不算。先在 apps/herd/core/src/flockbell/tests.rs 寫失敗的案例。驗證：`cargo test -p speclink-herd-core flockbell` 通過，既有案例不必修改 <!-- speclink-task:tsk_01MAPW2XVNW7617BT6HKB64ABV -->
- [ ] 3.3 左欄的進度跟著檔案更新（D3：看板的資料由 FollowWork 往上交）：標記變更或討論的專案都掛上 `FollowWork`，它每次讀到新的就把看板交給 `App`，再經 `ProjectColumn` 到每一列；讀不到時保留上一份、不顯示錯誤；沒有標記變更的 agent 時不呼叫 `offerSteps`。改 apps/herd/src/App.tsx、apps/herd/src/work.ts、apps/herd/src/components/FollowWork.tsx 與 apps/herd/src/components/ProjectColumn.tsx。先在 apps/herd/src/__tests__/projectColumn.test.tsx 寫失敗的案例：主區在別的專案時進度也更新、第二次讀取失敗時保留數字、同一份看板沒有多讀一次。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAPW2XVN488EXZWAF33MC0C0 -->

## 4. 左欄與其他畫面

- [ ] 4.1 第二行的失敗測試：apps/herd/src/__tests__/projectColumn.test.tsx 照規格的情境斷言圖示的無障礙名稱、數字、顏色與順序，涵蓋「第二行用圖示與進度寫出做到哪裡」「審查、驗證與 worktree 有自己的圖示」「每一列顯示編號、狀態與正在做的事」，並斷言滑鼠提示有做法的名稱與狀態、等使用者時整行是狀態的顏色、jest-axe 沒有問題。驗證：`npm test -w apps/herd` 只有這些新案例失敗 <!-- speclink-task:tsk_01MAPW2XVNFMVKD9Z6BCK0FZKP -->
- [ ] 4.2 第二行怎麼畫（D4）：新的 apps/herd/src/components/RowProgress.tsx 畫階段圖示（或印章與盾牌）、分支圖示與數字，圖示 14px，顏色與圖示都取自 `@speclink/ui`；apps/herd/src/components/TerminalRow.tsx 在有進度時用它、沒有時照舊寫文字；太窄時截掉的是進度，不是狀態文字。驗證：`npm test -w apps/herd` 通過，4.1 的案例全部變綠 <!-- speclink-task:tsk_01MAPW2XVN1DG3VDGAPAVJJFK3 -->
- [ ] 4.3 每一個狀態圓點都轉（D1）：`stateLabel` 在工作中時給 `busy`，`RowState`、apps/herd/src/components/CardAgent.tsx 的 `AgentLine`、apps/herd/src/components/AgentChip.tsx 與 apps/herd/src/components/CheckItem.tsx 的「正在處理」「代測中」都傳給 `StatusDot`。先在看板、路線圖、手動驗收、終端機卡、搜尋與技能跳窗既有的測試檔各加一個失敗的案例。驗證：`npm test -w apps/herd` 通過，搜尋 `<StatusDot` 逐一確認每處都傳了 `busy` 或不是 agent 的狀態 <!-- speclink-task:tsk_01MAPW2XVNRF80PZGCPGRMJTZN -->
- [ ] 4.4 其他地方仍寫出文字：終端機卡上方寫出做法的名稱與狀態文字（「終端機卡上方和左欄寫同一個名稱」）；專案頁的一格寫出正在做的事（「專案頁列出每個 agent」）；開工與送出下一步後，左欄的滑鼠提示在 1 秒內換成新的做法名稱（「自動貼上工作的標籤」「正在做的事優先取 Speclink 的標籤」）。改 apps/herd/src/__tests__/terminalCard.test.tsx、projectView.test.tsx、startWork.test.tsx 裡仍斷言左欄第二行寫「實作」的案例。驗證：`npm test -w apps/herd` 通過，改掉的斷言逐一對照這次的 delta 規格 <!-- speclink-task:tsk_01MAPW2XVNXR42T01DDSBXZ15T -->

## 5. 收尾

- [ ] 5.1 對外資料與守門：依 audit 檢查清單確認 `argv` 沒有送到前端、也沒有寫進日誌，`tool` 只會是 14 個固定值之一；確認 apps/herd 沒有定義與 `@speclink/ui` 匯出同名的元件，也沒有用 className 覆蓋 `StatusDot` 的顏色或圓角。驗證：`cargo test -p speclink-herd-core`、`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPW2XVNXPBYVHZFM8XY3XKV -->
- [ ] [M] 5.2 看實際的左欄：在安裝好的 Speclink Herd 裡，同時有實作中、品質關卡、寫提案、討論與閒著的 agent，以及跑 cargo、Vite 與停在 shell 的終端機；確認看得出誰在轉、每一列做到哪裡、等使用者的那一列最顯眼，深色與淺色外觀都看得清楚圖示，左欄縮到最窄、第 4 層時不會擠在一起。驗證：使用者看過並同意 <!-- speclink-task:tsk_01MAPW2XVN2MJ8DE5EN6Y58M3V -->
