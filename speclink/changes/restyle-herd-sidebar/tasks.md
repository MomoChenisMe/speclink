## 1. 階層

- [x] 1.1 階層的失敗測試：在 apps/herd/core/src/rows/tests.rs 為需求「列的順序不隨狀態改變」與「子終端機縮排在開它的那個底下」寫測試：四個終端機的例子、開它的結束、`parent` 在別的專案、`parent` 互相指成一圈時一列都不少、狀態改變時順序不變；在 apps/herd/core/src/tests.rs 斷言列的 JSON 有整數的 `depth`、沒有 `parent`，以及移出裡層的專案後併進外層的順序。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAPERSB1XVCDW2WH65HH80FB -->
- [x] 1.2 階層：照設計 D5，apps/herd/core/src/rows.rs 的列記下 `parent` 與 `depth`，排序改成由最外層逐層往下；apps/herd/core/src/projects.rs 的兩個呼叫點不必各自處理。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAPERSB2K6CW9EEK2AMRR8YQ -->
- [x] 1.3 看板上的順序：先在 apps/herd/src/__tests__/panelRules.test.ts 斷言同一個變更有兩個 agent、清單順序和開啟先後不同時，`changeAgents` 與 `discussionAgents` 仍依開啟先後，再照設計 D5 改 apps/herd/src/panelRules.ts，並把 `depth` 加進 apps/herd/src/herdState.ts 與 apps/herd/src/__tests__/openApp.tsx 的範例列。驗證：`npm test -w apps/herd` 的 panelRules 與 board 測試通過 <!-- speclink-task:tsk_01MAPERSB2WB6P4BCNCGE30TRK -->

## 2. 共用元件

- [x] 2.1 共用元件的失敗測試：在 packages/ui/src/__tests__/navItem.test.tsx 測設計 D2 的 `variant: "group"`（高度、粗體、作用中只換底色）與 `action`（按 `action` 裡的按鈕不觸發這一列、外層才有底色、沒有按鈕包按鈕），在 packages/ui/src/__tests__/projectTile.test.tsx 測白底有框與 `active` 的主色，在 packages/ui/src/__tests__/statusPill.test.tsx 測設計 D4 的 `pulse` 與減少動態效果；各加一條「沒有給新欄位時樣式類別不變」。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAPERSB27R4JRZK0KE4SMSXS -->
- [x] 2.2 共用元件：完成 packages/ui/src/components/NavItem.tsx、packages/ui/src/components/ProjectTile.tsx 與 packages/ui/src/components/ui/status-pill.tsx。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 通過，後兩者的測試沒有為此修改 <!-- speclink-task:tsk_01MAPERSB22QC1FE1953DBPVTK -->

## 3. 左欄的畫面

- [x] 3.1 彩色標誌：先在 apps/herd/src/__tests__/agentIcons.test.tsx 為需求「agent 的標誌是彩色」寫失敗測試（三家是 `<img>`、`alt` 是產品名、Pi 用文字的顏色、認不得的是線條圖示），再照設計 D1 加入 apps/herd/src/icons/claude.svg、apps/herd/src/icons/codex.svg、apps/herd/src/icons/antigravity.svg 並改 apps/herd/src/agentIcons.tsx，檔頭註明來源、版本與授權。驗證：`npm test -w apps/herd` 通過；`npm run build -w apps/herd` 之後 dist 裡找得到三個標誌 <!-- speclink-task:tsk_01MAPERSB2ZWQRNADJT43DV1MH -->
- [x] 3.2 專案列、標題列與底部的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「專案整列都可以點」的三個情境、底部兩項的圖示與 ⌘,，在 apps/herd/src/__tests__/searchDialog.test.tsx 為需求「打開搜尋」的情境「用滑鼠打開」寫測試；apps/herd/src/__tests__/dragAndDrop.test.tsx 的左欄寬度改成 268。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPERSB22JEKBB80S52F2G4Y -->
- [x] 3.3 專案列、標題列與底部：照設計 D2 與 D3 改 apps/herd/src/components/ProjectColumn.tsx 與 apps/herd/src/components/NewAgentButton.tsx，並從 packages/ui/src/components/SectionHeader.tsx 與 packages/ui/src/__tests__/emptyState.test.tsx 移除只有左欄用過的 `title`、`onClick`、`active`、`note`。驗證：`npm test -w apps/herd` 與 `npm test -w packages/ui` 通過，搜尋整個 repo 沒有其他地方傳這四個欄位給 `SectionHeader` <!-- speclink-task:tsk_01MAPERSB2HQ30KN75BPS1950E -->
- [x] 3.4 一列的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 把需求「每一列顯示編號、狀態與正在做的事」的狀態表每一列與需求「正在做的事優先取 Speclink 的標籤」的情境改成新的寫法，加上縮排、停在第 4 層與「由 t218 開啟」的無障礙名稱；在 apps/herd/src/__tests__/closeAgent.test.tsx 改需求「關閉 agent 前先確認它不忙」的情境「滑鼠移到一列上」；在 apps/herd/src/__tests__/waiting.test.tsx 斷言 ⌘J 照新的順序。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPERSB26ZMRCXRWB963B5M1 -->
- [x] 3.5 一列：照設計 D4 與 D5 改 apps/herd/src/components/TerminalRow.tsx（含 `RowNumber`）與 apps/herd/src/components/CloseButton.tsx 的位置，並確認需求「終端機卡上方和左欄寫同一個名稱」：終端機卡仍然寫出狀態文字。驗證：`npm test -w apps/herd` 的 projectColumn、closeAgent、waiting、terminalCard 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPERSB2YP7T4RH4HA9DQXK8 -->

## 4. 專案選單

- [x] 4.1 選單的失敗測試：在 apps/herd/src/__tests__/newAgent.test.tsx 為需求「選單寫出每一項的快捷鍵與說明」的兩個情境、在 apps/herd/src/__tests__/models.test.tsx 為需求「選模型與思考程度」的四個情境寫測試，並加上預設是使用者自己加的 agent 時沒有「模型」與「思考程度」。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPERSB2RJ78GMBVTM3EHPBP -->
- [x] 4.2 選單：照設計 D6 改 apps/herd/src/components/ProjectMenu.tsx，把 apps/herd/src/components/ModelPicker.tsx 拆成模型與思考程度兩段，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 通過，設定頁選模型的既有測試不必修改 <!-- speclink-task:tsk_01MAPERSB2FW1BXDNHWY0X3J7A -->
- [x] 4.3 選單的順序與路徑：先為需求「選單寫出每一項的快捷鍵與說明」的 agent 順序與情境「專案在家目錄裡」寫失敗的測試（apps/herd/core/src/projects/tests.rs、apps/herd/core/src/agents/tests.rs、apps/herd/src/__tests__/newAgent.test.tsx），再照設計 D6 改 `AgentKind::ALL` 的順序、讓「Herdr 用法」的清單維持原本的順序、加上 `Project` 的 `shortPath`，選單改寫它。驗證：`cargo test -p speclink-herd-core` 與 `npm test -w apps/herd` 通過，設定「Herdr 用法」的既有測試不必修改 <!-- speclink-task:tsk_01MAPM2F5M7TN279T9SPQ09ZJK -->

## 5. 收尾

- [x] 5.1 並排比對：以 1400×780 的視窗截圖，和設計稿的「看板」「加號選單」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進 speclink/changes/restyle-herd-sidebar/design.md 的「並排比對」一節。驗證：那一節列出尺寸、顏色、圖示、間距四項的結論，沒有未處理的落差 <!-- speclink-task:tsk_01MAPERSB2Y9K98202SH2BATPA -->
- [x] 5.2 整體驗證：左欄、共用元件與 core 一起通過。驗證：`cargo test -p speclink-herd-core`、`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPERSB2Y1PQBZSRA2J20TQ9 -->
- [ ] [M] 5.3 在自己的電腦上看一天：安裝後照平常的方式顧好幾個 agent。驗證：不看編號就認得出每一個專案與 agent；分得出哪個終端機是哪個 agent 開的；深色外觀下四家的標誌都看得見，十幾個 agent 時捲動左欄不會變慢 <!-- speclink-task:tsk_01MAPERSB2MPP4426WCJ51065T -->
