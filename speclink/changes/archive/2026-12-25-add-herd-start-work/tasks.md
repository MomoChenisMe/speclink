## 1. 規則

- [x] 1.1 規則的失敗測試：在 apps/herd/src/__tests__/panelRules.test.ts 為設計 D1、D2 寫測試：看板資料轉成面板的列（四種章的狀態、worktree、重新定案）、能不能開工的每一種情況、建議的下一步逐列對照需求「卡片上的下一步」的表、閒置而且沒有標籤的 agent 永遠不會成為對象、預設的 agent 沒有技能時換成哪一個、隱藏的 agent 不會被選。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAMCVE2CA4RW74X8GC7W9431 -->
- [x] 1.2 規則的轉接：擴充 apps/herd/src/panelRules.ts，並在 speclink/LANGUAGE.md 用 `speclink language replace --stdin` 新增「開工」與「下一步」。驗證：`npm test -w apps/herd` 的 panelRules 測試通過，`speclink language show` 印出兩個新詞條 <!-- speclink-task:tsk_01MAMCVE2C8R32EZZKYACEQWA0 -->

## 2. 開與送

- [x] 2.1 開工與送出的失敗測試：在 apps/herd/core/src/work/tests.rs 為需求「沒有技能時不送出」「自動貼上工作的標籤」「下一步送給正在做的 agent」與設計 D3、D4 寫測試：資料夾是主資料夾、worktree、別的專案、不存在；變更不存在；技能缺一個；標籤在開的時候一次給；名稱被佔用；送出前變成工作中、在等使用者；先送再貼；標籤失敗。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMCVE2CDCA85CAVENZSTQVZ -->
- [x] 2.2 開工與送出：完成 apps/herd/core/src/work.rs，擴充 apps/herd/core/src/launch.rs 與 apps/herd/core/src/link.rs。驗證：`cargo test -p speclink-herd-core` 通過，既有的開 agent 測試不變 <!-- speclink-task:tsk_01MAMCVE2C7JDRQ1T9RJ8HWQDH -->
- [x] 2.3 設定：先寫失敗測試再擴充 apps/herd/core/src/settings.rs 的 `startIn`（沒有欄位、不認得的值、重開後保留、不影響其他設定）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCVE2CBK2HZH2GBC95RMRE -->
- [x] 2.4 交給 flockbell：照設計 D6 先在 apps/herd/core/src/flockbell/tests.rs 為需求「把進度交給 flockbell」寫失敗測試（進度的計算、沒有任務、過期的按鈕、版本衝突、沒有 `doc.set` 的 hc、結束時清掉、監看的專案跟著標籤增減），再完成 apps/herd/core/src/flockbell.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCVE2C2CREEN2MEXMTWW83 -->
- [x] 2.5 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `send_work`、`offer_steps`、`set_start_in` 與擴充的 `start_agent`、`get_settings`。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMCVE2CRGG4YJC8A2496T59 -->

## 3. 畫面

- [x] 3.1 欄標題的位置：照設計 D7 先在 packages/ui/src/__tests__/kanban.test.tsx 寫失敗測試（有給時出現在計數左邊、沒給時和以前相同、討論欄也有），再修改 packages/ui/src/components/BoardColumn.tsx、packages/ui/src/components/KanbanBoard.tsx 與 packages/ui/src/components/DiscussionColumn.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMCVE2C11M8T7PST7AWS3GD -->
- [x] 3.2 開工的畫面：先在 apps/herd/src/__tests__/startWork.test.tsx 為需求「從卡片開工」「開工前選擇在哪裡做」「主資料夾一次只做一個變更」「選擇按開工時在哪裡做」寫失敗測試，再完成 apps/herd/src/work.ts、apps/herd/src/components/NextStep.tsx 與 apps/herd/src/views/settings/AgentPage.tsx 的新設定。驗證：`npm test -w apps/herd` 的 startWork 與 settings 測試通過 <!-- speclink-task:tsk_01MAMCVE2C4F1R76WQPXJM9N3K -->
- [x] 3.3 下一步的畫面：先為需求「卡片上的下一步」「其他技能放在卡片選單」「從看板開始討論」「從討論寫提案」寫失敗測試（含送給誰的說明、在忙時沒有按鈕、缺技能的說明與複製指令），再接上 apps/herd/src/views/BoardView.tsx 與 apps/herd/src/components/NextStep.tsx，並把建議的步驟交給 `offer_steps`。驗證：`npm test -w apps/herd` 的 startWork 與 board 測試通過 <!-- speclink-task:tsk_01MAMCVE2CWFYDWYEPB2SBEDQR -->
- [x] 3.4 整批開工的畫面：先在 apps/herd/src/__tests__/startAll.test.tsx 為需求「整批開工」與設計 D5 寫失敗測試（順序、等 worktree 出現、agent 結束、逾時、在等使用者時不計時、按「停止」、離開看板仍繼續），再完成 apps/herd/src/components/StartAll.tsx 並接上 apps/herd/src/App.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMCVE2C4DG46YHY2KE0SDK4 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對 `start_agent` 的 `folder` 與 `work`、`send_work` 的對象與文字、`offer_steps` 寫進共用文件的內容、安裝指令的組成套用 audit 清單，逐項寫下結論；並確認測試沒有連使用者的 hc。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMCVE2CY0PJY76S1F50T1QW -->
- [x] [M] 4.2 從開工做到封存：在一個有開 worktree 流程的專案，用「全部開工」開兩個小變更，其中一個只按卡片上的按鈕做到封存並提交。驗證：全程沒有輸入指令；主資料夾在合併前沒有改變；過程中沒有別的 agent 收到指令。實測（2026-12-25）：打包的測試版用另一個識別碼、另開的家目錄與隔離的 hc 核心，專案是拋棄式的 git 專案，agent 是真的 Claude Code（Sonnet）。按「全部開工 2」，add-bye 的 worktree 一建好就開 add-thanks；add-bye 依序按「合併」「品質關卡」「封存並提交」，做到封存並提交（e8a485b）。全程沒有輸入指令，在終端機只回答了信任資料夾、品質關卡後直接蓋章、確認提交這三個詢問。主資料夾每秒記錄一次，按「合併」之前提交與檔案都沒有變；同一個專案裡閒著的替身 agent 收到 0 個位元組，add-thanks 的 agent 在這段時間也沒有收到東西。另外在第一個 agent 還沒建好 worktree 時結束它，整批停下來並寫出還沒開工的是 add-thanks。品質關卡修正後用同一套做法重測：「全部開工 2」仍是第一個的 worktree 建好才開第二個；按「合併」到左欄從「實作」換成「合併」是 0.46 秒；只剩一個開在 worktree 裡的 agent 時，按「合併」開了新的 agent 在主資料夾合併，原本那個沒有收到指令；worktree 裡沒有技能時沒有送出，並寫出要到那個 worktree 執行的指令；在主資料夾開工時從「開工中」直接換成「工作中」 <!-- speclink-task:tsk_01MAMCVE2C17289BBBNE7ZKV01 -->
- [x] [M] 4.3 看 flockbell：開著 flockbell 重複一次「合併」。驗證：進度跟著任務改變，在 flockbell 按「合併」和在看板按相同；強制結束 Speclink Herd 後，進度在一分鐘內消失。實測（2026-12-25）：從 flockbell 的原始碼另外建置一份，連到 4.2 的隔離核心；只改了視窗的位置與透明度並關掉音效，使用者正在用的那一份沒有動。按鈕由注入頁面的程式觸發 click，走 flockbell 自己的處理。把 add-thanks 的一項任務改成未完成，進度 100 → 50、按鈕換成「接著做」，改回後恢復；在 flockbell 按「合併」，t4 收到 `/speclink-worktree-merge add-thanks`，和看板送給 add-bye 的是同一種指令，也合併成功。強制結束後第一次量到 61 到 65 秒才消失，超過一分鐘：flockbell 每 7 秒才檢查一次過期，所以把有效期從 60 秒改成 50 秒，重測是 51 秒；正常結束時立刻消失。品質關卡修正後再看 hc 的共用文件：每 30 秒續寫一次、有效期 50 秒，正常結束時清成空的；這次沒有再開 flockbell <!-- speclink-task:tsk_01MAMCVE2CPD1PY30SQ1JJM29X -->

## 5. 品質關卡的修正

- [x] 5.1 還在開與排不出順序：先在 apps/herd/src/__tests__/panelRules.test.ts、apps/herd/src/__tests__/startWork.test.tsx 與 apps/herd/src/__tests__/startAll.test.tsx 為需求「主資料夾一次只做一個變更」「從卡片開工」「整批開工」「卡片上的下一步」寫失敗測試（正在主資料夾開的也算佔用、認得出 agent 之前一直是「開工中」、排不出順序的變更、斷線與睡眠不計時、專案移出清單時停下來），再修改 apps/herd/src/panelRules.ts、apps/herd/src/work.ts 與 apps/herd/src/components/FollowWork.tsx。驗證：`npm test -w apps/herd` 的三個測試檔通過 <!-- speclink-task:tsk_01MAMZGRS7VXWGNMZB8R7RBHJV -->
- [x] 5.2 說得出原因：先為需求「下一步送給正在做的 agent」「其他技能放在卡片選單」「沒有技能時不送出」寫失敗測試（agent 出錯、看不出狀態、剛送出一步、worktree 裡沒有技能），再修改 apps/herd/src/components/NextStep.tsx、apps/herd/core/src/work.rs 與 apps/herd/core/src/projects.rs。驗證：`npm test -w apps/herd` 與 `cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMZGRS7W2YVKVBHW9KM61S1 -->
- [x] 5.3 續寫失敗時早一點再試：照設計 D6 先在 apps/herd/core/src/flockbell/tests.rs 寫失敗測試，再修改 apps/herd/core/src/flockbell.rs，讓舊的進度失效之前還有機會寫進去，app 結束時也會清掉它。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMZGRS7YSG2BSD1KKEX9NZ3 -->
- [x] 5.4 重複的寫法收成一份：留到使用者關掉的提示、說明框的「✕」、標題上的「＋」、讀看板的先後順序、測試的樣本；「開工」與它的選項獨立成 apps/herd/src/components/StartWork.tsx；「退回提案中」一律在變更自己的「⋯」，不再重複列在每個 agent 的選單。行為除此之外不變。驗證：`npm test -w apps/herd` 與 `cargo test -p speclink-herd` 全部通過 <!-- speclink-task:tsk_01MAMZGRS7C72AWYKDRVXY7QXC -->
