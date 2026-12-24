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
- [ ] [M] 3.2 看著路線圖做一波：在有兩波以上的專案打開路線圖，從列上開工一個變更、寫一刀的提案，並和 Desktop 的路線圖對照。驗證：兩邊的波次與線相同；寫好的提案自己移到所屬的波次；視窗縮窄時按鈕仍看得到 <!-- speclink-task:tsk_01MAMCYDTXVBN8J71M3HWS5P66 -->
