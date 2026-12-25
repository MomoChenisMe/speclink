## 1. 共用元件

- [x] 1.1 看板、路線圖與分頁新欄位的失敗測試：在 packages/ui/src/__tests__/kanban.test.tsx 與 packages/ui/src/__tests__/roadmapView.test.tsx 測設計 D2 的 `titleExtra`（接在標題後面）、`BoardViewSwitch` 的 `variant: "views"`（圖示、34px），在 packages/ui/src/__tests__/tabs.test.tsx 測變體 `views` 與 `countTone`，並各加一條「沒有給時結構不變」；在 roadmapView.test.tsx 把動作的測試改成設計 D5 的排法：動作在變更那一欄、沒有固定在右邊的欄、點名稱以外的地方仍打開變更、停在動作上仍亮起路線、`renderStationNote` 接在狀態後面；在 kanban.test.tsx 測設計 D3 的卡片底部貼齊與分隔線。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAPF041BJRCGPGKRSQEN39XG -->
- [x] 1.2 看板、分頁與卡片底部：完成 packages/ui/src/components/ui/tabs.tsx、packages/ui/src/components/KanbanBoard.tsx 與 packages/ui/src/components/CardFooterSlot.tsx。驗證：`npm test -w packages/ui` 的 kanban 與 tabs 測試通過 <!-- speclink-task:tsk_01MAPF041CHKVS2A8CW5NNB71F -->
- [x] 1.3 路線圖：完成 packages/ui/src/components/RoadmapView.tsx 的切換變體、`titleExtra`、`renderStationNote` 與動作的位置，移除動作欄。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 通過，後兩者的測試沒有為此修改 <!-- speclink-task:tsk_01MAPF041C0XKWW1WV2Y93154A -->

## 2. 上方一列

- [x] 2.1 上方一列的失敗測試：在 apps/herd/src/__tests__/documentPages.test.tsx 為需求「主區上方只有一列」的三個情境與需求「專案主區的四頁」的數量（封存後變 8、讀不到時沒有數量），在 apps/herd/src/__tests__/projectView.test.tsx 為需求「沒有 Speclink 的專案可以先只開 agent」寫測試。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF041C04HBPEDN495VDP5D -->
- [x] 2.2 上方一列：照設計 D1 新增 apps/herd/src/components/ProjectBar.tsx，改 apps/herd/src/components/ProjectTabs.tsx、apps/herd/src/views/ProjectView.tsx、apps/herd/src/views/BoardView.tsx 與 apps/herd/src/App.tsx，並拿掉 apps/herd/src/components/ProjectHeader.tsx 不再用到的 `children`。驗證：`npm test -w apps/herd` 的 documentPages、projectView、detailPages、projectSettings 測試通過 <!-- speclink-task:tsk_01MAPF041CVCFNE2K21PK5XS23 -->

## 3. 看板與路線圖

- [x] 3.1 看板的失敗測試：在 apps/herd/src/__tests__/board.test.tsx 測切換在標題後面、agent 那一段沒有外框、好幾個 agent 的分隔；在 apps/herd/src/__tests__/startWork.test.tsx 為需求「下一步送給正在做的 agent」的情境「看得出會不會開新的」與「原因仍寫在卡片上」寫測試；在 apps/herd/src/__tests__/startAll.test.tsx 為需求「整批開工」測標誌。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF041CF0J0KEK8JPP0FWWQ -->
- [x] 3.2 看板：照設計 D3 與 D4 改 apps/herd/src/components/CardAgent.tsx、apps/herd/src/components/NextStep.tsx、apps/herd/src/components/StartWork.tsx、apps/herd/src/components/StepButton.tsx、apps/herd/src/components/StartAll.tsx、apps/herd/src/components/PlusButton.tsx 與 apps/herd/src/views/BoardView.tsx。驗證：`npm test -w apps/herd` 的 board、startWork、startAll、closeAgent、workMenu、sideDetail 測試通過 <!-- speclink-task:tsk_01MAPF041C7C573V0BB9WXZTS0 -->
- [x] 3.3 路線圖的失敗測試：在 apps/herd/src/__tests__/roadmap.test.tsx 為需求「在看板與路線圖之間切換」「路線圖的列寫出誰在做」的情境「三個同時在做」「一列有兩個 agent」，與需求「從路線圖開工與跑下一步」的情境「從列上跑別的技能」寫測試。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF041CC4734CH3F8KT1J5C -->
- [x] 3.4 路線圖：照設計 D5 新增 apps/herd/src/components/AgentChip.tsx，改 apps/herd/src/views/RoadmapPage.tsx 與 apps/herd/src/components/WriteCut.tsx。驗證：`npm test -w apps/herd` 的 roadmap 與 board 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPF041CN1FX6F8NXW6EB4TP -->

## 4. 手動驗收與專案頁

- [x] 4.1 手動驗收的失敗測試：在 apps/herd/src/__tests__/manualChecks.test.tsx 為需求「分成三段列出手動任務」的情境「兩個變更」「對照任務清單」、需求「看規格並在變更的資料夾開終端機」的情境「對照規格」、沒有編號的任務，與規格讀不到時沒有數量寫測試。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF041CYGTNRDE27YQPSN6Q -->
- [x] 4.2 手動驗收：照設計 D6 改 apps/herd/src/views/ManualChecksPage.tsx、apps/herd/src/components/CheckItem.tsx 與 apps/herd/src/checks.ts。驗證：`npm test -w apps/herd` 的 manualChecks 測試通過；「通過」與回報問題的既有斷言不變，讀 agent 那一段的輔助函式跟著新結構改，代測有一條斷言從「開新的 agent」這行字改成按鈕的滑鼠提示 <!-- speclink-task:tsk_01MAPF041CFNV5F1QVQYEWVXP0 -->
- [x] 4.3 專案頁與啟用頁：先在 apps/herd/src/__tests__/projectView.test.tsx 斷言會建立的檔案仍列出 `speclink/`、`.speclink.yaml`、`.gitignore` 與勾選的技能、沒有安裝的 agent 有標示，再照設計 D7 改 apps/herd/src/views/EnableSpeclink.tsx 與 apps/herd/src/components/AgentCard.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 的 projectView 測試通過 <!-- speclink-task:tsk_01MAPF041CHS97KYZ0XJXZWW7D -->
- [x] 4.4 從手動驗收打開變更：先在 apps/herd/src/__tests__/manualChecks.test.tsx 為需求「分成三段列出手動任務」的情境「打開沒有 agent 在做的變更」「打開有 agent 在做的變更」寫測試，再照設計 D6 改 apps/herd/src/views/ManualChecksPage.tsx 的變更名稱與 apps/herd/src/views/BoardView.tsx，詳情蓋著時清單留著但不重讀。驗證：`npm test -w apps/herd` 的 manualChecks、documentPages、sideDetail、detailPages 測試通過 <!-- speclink-task:tsk_01MAPWZAV7BP2KFPT8V3VBKEG6 -->

## 5. 收尾

- [x] 5.1 並排比對：以 1400×780 的視窗截圖，和設計稿的「看板」「路線圖」「手動驗收」「沒有Speclink」「規格」「手冊」「已封存」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進 speclink/changes/restyle-herd-project-view/design.md 的「並排比對」一節。驗證：那一節七個畫面各有尺寸、顏色、圖示、間距的結論，沒有未處理的落差 <!-- speclink-task:tsk_01MAPF041C4JDVR12SMMPV03ET -->
- [x] 5.2 整體驗證：主區與共用元件一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web`、`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPF041CEKS2P7W982YR5NE9 -->
- [x] [M] 5.3 在自己的電腦上看一次：安裝後打開一個有好幾個變更的專案，依序看看板、路線圖與手動驗收。驗證：不必讀說明就知道哪一顆會開新的 agent；路線圖上看得出誰在做、做到哪一步；手動驗收的按鈕和文字在同一列；Speclink Desktop 的看板與路線圖沒有改變 <!-- speclink-task:tsk_01MAPF041C2FQK42SCVMSXSGSW -->
  - 測法（2026-12-26，agent 代測，使用者已核可）：打包的測試版 Herd（另一個名稱與識別碼、家目錄與設定另開、隔離的 hc 核心）加拋棄式專案，共七個變更與一則討論；用注入的測試程式按真的畫面，沒有安裝到 `/Applications`，也沒有長時間使用。三頁的亮色與深色截圖都用眼睛看過
  - 哪一顆會開新的 agent：「開工」「寫提案」「全部開工」與沒有人在做的「品質關卡」有 Claude 標誌，提示是「開新的 Claude Code」。按 add-hello 的「開工」→「用 worktree」，多出一個真的 Claude Code 終端機。bulk-export 的「品質關卡」沒有標誌，提示是「送給 t12」，按下後文字送到 t12，終端機沒有變多
  - 路線圖：每一列有 agent 的標誌、終端機代號與狀態圓點，旁邊是做到哪一步。真的 agent 做 add-hello 時，該列依序是「0/1・進行中・實作・在等你允許」「0/1・進行中・實作」「1/1・已就緒・實作」。工作中、出錯、在問問題、閒著這四種狀態由替身 agent 演出
  - 手動驗收：三顆按鈕和標題的上緣在同一個高度（視窗寬 1400）；視窗寬 860 時按鈕換到文字下一行。按變更名稱會打開詳情，返回後清單還在。實測抓到返回後捲動位置跳回最上面，已修正並在重新打包的版本確認留在原位
  - Speclink Desktop：同一個測試版 Desktop 與同一個專案，輪流載入合併前（5f4f50a7）與合併後（a961553c）的前端；看板與路線圖、亮色與深色共四組截圖逐點相同。逐個元素比對時，只有「尚未轉出」的列多一層大小相同的外框。故意改一處透明度，比對抓得到
  - 重測（2026-12-26，品質關卡第 1 輪修正之後，同樣的測試版做法，這次的 agent 都是替身）：看板卡片拖起來時，浮動的卡片剛好在滑鼠移動的距離上；視窗寬 900 時標題維持一行，搜尋換到下一列，「手動驗收」整顆按得到；三種看法的標題與切換停在同一個位置；手動驗收點名稱打開詳情再按 Esc，捲動位置不變；沒有 Speclink 的專案兩格一樣高，較矮那格的底部也按得到。寬 1400 看亮色，寬 900 看深色
  - 重測 Speclink Desktop：合併前（5f4f50a7）與修正後的前端，看板與路線圖、亮色與深色共四組逐個元素比對，沒有任何差異；「尚未轉出」多出來的那層外框已經拿掉
