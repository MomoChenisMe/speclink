## 1. 共用元件

- [x] 1.1 路線圖新位置的失敗測試：在 packages/ui/src/__tests__/roadmapView.test.tsx 為設計 D1 寫測試：三個欄位都沒有給時 DOM 和以前相同；有給時動作在列的按鈕外面、點動作不會開啟那一列、停在動作上時路線亮起、刀的指令被動作取代、列變高後線重新量測。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAMCYDTXJEXD37YCYY2SCSY3 -->
- [x] 1.2 路線圖的新位置：照設計 D1 修改 packages/ui/src/components/RoadmapView.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMCYDTX4VGPZ7RADY60678G -->

## 2. 畫面

- [x] 2.1 切換與內容：先在 apps/herd/src/__tests__/roadmap.test.tsx 為需求「在看板與路線圖之間切換」「路線圖的內容照 Desktop」寫失敗測試（切換後搜尋與捲動不變、從終端機回來、成環、空的），再照設計 D2 完成 apps/herd/src/views/RoadmapPage.tsx 並接上 apps/herd/src/App.tsx 與 apps/herd/src/views/BoardView.tsx。驗證：`npm test -w apps/herd` 的 roadmap 測試通過 <!-- speclink-task:tsk_01MAMCYDTX0M2ERZJQ9WYVBXGZ -->
- [x] 2.2 列上的 agent 與按鈕：先為需求「路線圖的列寫出誰在做」「從路線圖開工與跑下一步」寫失敗測試（橘色、結束後換成開工、被擋的列、右上角的全部開工、和看板同一顆按鈕的結果相同），再接上設計 D4 列出的元件。驗證：`npm test -w apps/herd` 的 roadmap 測試通過 <!-- speclink-task:tsk_01MAMCYDTXPKTFKYWRAGQFR3S7 -->
- [x] 2.3 等待的條件：先在 apps/herd/core/src/board/tests.rs 為設計 D3 的 `cut_waits` 寫失敗測試（有那一行、沒有、找不到那一刀、討論不存在、清單外的專案），再擴充 apps/herd/core/src/board.rs 並接上 apps/herd/src-tauri/src/lib.rs。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD21E1FCD9VD4SMT0T8DRY -->
- [x] 2.4 寫一刀的提案：先在 apps/herd/src/__tests__/panelRules.test.ts 與 apps/herd/src/__tests__/roadmap.test.tsx 為需求「從路線圖寫提案」與設計 D3 寫失敗測試（指令帶上變更名稱、一刀兩個名稱、同一場討論的其他刀停用、agent 中途結束、重開後的顯示、等待條件的確認），再擴充 apps/herd/src/panelRules.ts、apps/herd/src/work.ts 與 apps/herd/src/board.ts，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMCYDTX518758KZ5536Z6YN -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對寫提案指令的組成（討論與變更名稱來自專案檔案）與等待條件的顯示套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMCYDTXJ8Q7F1NCZ7MJQCD5 -->
- [x] [M] 3.2 看著路線圖做一波：在有兩波以上的專案打開路線圖，從列上開工一個變更、寫一刀的提案，並和 Desktop 的路線圖對照。驗證：兩邊的波次與線相同；寫好的提案自己移到所屬的波次；視窗縮窄時按鈕仍看得到。實測（2026-12-25，main 6327dd82 加上下述修正）：打包另一個名稱與識別碼的 Herd 與 Desktop 測試版，家目錄、設定與 hc 核心都另開，用注入的程式按真的按鈕，專案是拋棄式的（三波四個變更，加一份還有兩刀沒寫的討論）。(1) 開工：在 add-footer 那一列按「開工」→「用 worktree」，真的 Claude Code 在 t1 做完並提交，那一列依序寫出「實作」工作中、在等你允許、做完了與「合併」，主區一直停在路線圖。(2) 寫一刀：帶 Waits for 的 cut 3 先跳出確認框並寫出等待條件，按取消不會開 agent；cut 2 按「寫提案」後由 t2 寫，期間 cut 3 停用並寫「要等 cut 2 寫完」，寫好後 add-contact 自己從「尚未轉出」移到第 2 波，cut 3 恢復可按。(3) 對照 Desktop：同一時刻兩邊的波次、欄頭、四條線（含顏色與兩端位置）、圓點、列上的字、剩下的刀與圖例逐項比對相同。(4) 視窗實際縮到 900 與最小寬度 760：每顆按鈕都在視窗內且點得到，表左右捲到底時動作欄仍固定在右側。實測發現並修正一個問題：從列上開工後，有焦點的按鈕被拿掉而瀏覽器不發 blur，路線一直亮著；RoadmapView 改成重畫後檢查焦點還在不在那一列，補了測試，重新打包後在真的視窗確認已恢復。沒有實測的：合併與封存沒有從路線圖按下去 <!-- speclink-task:tsk_01MAMCYDTXVBN8J71M3HWS5P66 -->
