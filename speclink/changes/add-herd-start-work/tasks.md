## 1. 規則

- [ ] 1.1 規則的失敗測試：在 apps/herd/src/__tests__/panelRules.test.ts 為設計 D1、D2 寫測試：看板資料轉成面板的列（四種章的狀態、worktree、重新定案）、能不能開工的每一種情況、建議的下一步逐列對照需求「卡片上的下一步」的表、閒置而且沒有標籤的 agent 永遠不會成為對象、預設的 agent 沒有技能時換成哪一個、隱藏的 agent 不會被選。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAMCVE2CA4RW74X8GC7W9431 -->
- [ ] 1.2 規則的轉接：擴充 apps/herd/src/panelRules.ts，並在 speclink/LANGUAGE.md 用 `speclink language replace --stdin` 新增「開工」與「下一步」。驗證：`npm test -w apps/herd` 的 panelRules 測試通過，`speclink language show` 印出兩個新詞條 <!-- speclink-task:tsk_01MAMCVE2C8R32EZZKYACEQWA0 -->

## 2. 開與送

- [ ] 2.1 開工與送出的失敗測試：在 apps/herd/core/src/work/tests.rs 為需求「沒有技能時不送出」「自動貼上工作的標籤」「下一步送給正在做的 agent」與設計 D3、D4 寫測試：資料夾是主資料夾、worktree、別的專案、不存在；變更不存在；技能缺一個；標籤在開的時候一次給；名稱被佔用；送出前變成工作中、在等使用者；先送再貼；標籤失敗。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMCVE2CDCA85CAVENZSTQVZ -->
- [ ] 2.2 開工與送出：完成 apps/herd/core/src/work.rs，擴充 apps/herd/core/src/launch.rs 與 apps/herd/core/src/link.rs。驗證：`cargo test -p speclink-herd-core` 通過，既有的開 agent 測試不變 <!-- speclink-task:tsk_01MAMCVE2C7JDRQ1T9RJ8HWQDH -->
- [ ] 2.3 設定：先寫失敗測試再擴充 apps/herd/core/src/settings.rs 的 `startIn`（沒有欄位、不認得的值、重開後保留、不影響其他設定）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCVE2CBK2HZH2GBC95RMRE -->
- [ ] 2.4 交給 flockbell：照設計 D6 先在 apps/herd/core/src/flockbell/tests.rs 為需求「把進度交給 flockbell」寫失敗測試（進度的計算、沒有任務、過期的按鈕、版本衝突、沒有 `doc.set` 的 hc、結束時清掉、監看的專案跟著標籤增減），再完成 apps/herd/core/src/flockbell.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCVE2C2CREEN2MEXMTWW83 -->
- [ ] 2.5 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `send_work`、`offer_steps`、`set_start_in` 與擴充的 `start_agent`、`get_settings`。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMCVE2CRGG4YJC8A2496T59 -->

## 3. 畫面

- [ ] 3.1 欄標題的位置：照設計 D7 先在 packages/ui/src/__tests__/kanban.test.tsx 寫失敗測試（有給時出現在計數左邊、沒給時和以前相同、討論欄也有），再修改 packages/ui/src/components/BoardColumn.tsx、packages/ui/src/components/KanbanBoard.tsx 與 packages/ui/src/components/DiscussionColumn.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMCVE2C11M8T7PST7AWS3GD -->
- [ ] 3.2 開工的畫面：先在 apps/herd/src/__tests__/startWork.test.tsx 為需求「從卡片開工」「開工前選擇在哪裡做」「主資料夾一次只做一個變更」「選擇按開工時在哪裡做」寫失敗測試，再完成 apps/herd/src/work.ts、apps/herd/src/components/NextStep.tsx 與 apps/herd/src/views/settings/AgentPage.tsx 的新設定。驗證：`npm test -w apps/herd` 的 startWork 與 settings 測試通過 <!-- speclink-task:tsk_01MAMCVE2C4F1R76WQPXJM9N3K -->
- [ ] 3.3 下一步的畫面：先為需求「卡片上的下一步」「其他技能放在卡片選單」「從看板開始討論」「從討論寫提案」寫失敗測試（含送給誰的說明、在忙時沒有按鈕、缺技能的說明與複製指令），再接上 apps/herd/src/views/BoardView.tsx 與 apps/herd/src/components/CardAgent.tsx，並把建議的步驟交給 `offer_steps`。驗證：`npm test -w apps/herd` 的 startWork 與 board 測試通過 <!-- speclink-task:tsk_01MAMCVE2CWFYDWYEPB2SBEDQR -->
- [ ] 3.4 整批開工的畫面：先在 apps/herd/src/__tests__/startAll.test.tsx 為需求「整批開工」與設計 D5 寫失敗測試（順序、等 worktree 出現、agent 結束、逾時、在等使用者時不計時、按「停止」、離開看板仍繼續），再完成 apps/herd/src/components/StartAll.tsx 並接上 apps/herd/src/App.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMCVE2C4DG46YHY2KE0SDK4 -->

## 4. 收尾

- [ ] 4.1 銳角檢查與整體驗證：對 `start_agent` 的 `folder` 與 `work`、`send_work` 的對象與文字、`offer_steps` 寫進共用文件的內容、安裝指令的組成套用 audit 清單，逐項寫下結論；並確認測試沒有連使用者的 hc。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMCVE2CY0PJY76S1F50T1QW -->
- [ ] [M] 4.2 從開工做到封存：在一個有開 worktree 流程的專案，用「全部開工」開兩個小變更，其中一個只按卡片上的按鈕做到封存並提交。驗證：全程沒有輸入指令；主資料夾在合併前沒有改變；過程中沒有別的 agent 收到指令 <!-- speclink-task:tsk_01MAMCVE2C17289BBBNE7ZKV01 -->
- [ ] [M] 4.3 看 flockbell：開著 flockbell 重複一次「合併」。驗證：進度跟著任務改變，在 flockbell 按「合併」和在看板按相同；強制結束 Speclink Herd 後，進度在一分鐘內消失 <!-- speclink-task:tsk_01MAMCVE2CPD1PY30SQ1JJM29X -->
