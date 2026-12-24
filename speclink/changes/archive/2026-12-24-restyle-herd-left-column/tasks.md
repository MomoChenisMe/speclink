## 1. 名稱與步驟

- [x] 1.1 名稱與步驟的失敗測試：在 apps/herd/core/src/rows/tests.rs 為需求「名稱優先取變更或討論」的來源表每一列、需求「正在做的事優先取 Speclink 的標籤」的兩份順序（含訊息和名稱相同、訊息只有空白、有做法但沒有變更名稱、一般終端機帶有 `speclink.change` 標籤、hc 沒有給名字）寫測試，並把列的 JSON 形狀改成設計 D1 的 `name` 與 `step`，斷言沒有 `doing`。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAK2G5T4D6HYBTKJ32N1MX6F -->
- [x] 1.2 名稱與步驟：照設計 D1 在 apps/herd/core/src/hc.rs 讀取 hc 的名字，在 apps/herd/core/src/rows.rs 以 `name` 與 `step` 取代 `doing`，並更新 apps/herd/core/src/tests.rs 的狀態形狀。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2EPGQDYWX53Q4PB8CZ9FC -->
- [x] 1.3 分支的失敗測試：在 apps/herd/core/src/branches/tests.rs 以暫存的 git 專案為需求「專案標題列顯示分支與還沒推送的數量」寫測試：有兩個提交還沒推送、推送之後、沒有對應的遠端分支、還沒有任何提交、沒有停在分支上、不是 git 專案、主資料夾與 worktree 的分支不同；並在 apps/herd/core/src/tests.rs 斷言 `branch` 的 JSON 形狀，以及結果沒變時不重送狀態。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAK2EPGRTFYM9YFB497AVM07 -->
- [x] 1.4 分支與數量：照設計 D5 完成 apps/herd/core/src/branches.rs，在 apps/herd/core/src/lib.rs 啟動背景執行緒並把結果放進 apps/herd/core/src/projects.rs 的 `Project`；macOS 沒有開發者工具時整次都不執行 git。驗證：`cargo test -p speclink-herd-core` 通過，既有的「資料夾卡住不影響其他專案」測試仍通過 <!-- speclink-task:tsk_01MAK2EPGRKXJ819YN68P0BVGQ -->

## 2. 共用元件

- [x] 2.1 共用元件的失敗測試：在 packages/ui/src/__tests__/navItem.test.tsx 為設計 D2（名稱粗體、`title`、第二行放兩段文字、一行排法的樣式類別不變）、packages/ui/src/__tests__/statusPill.test.tsx 為設計 D3（每個色調的圓點與文字、圓點不念出來）、packages/ui/src/__tests__/projectTile.test.tsx 為設計 D4（英文轉大寫、中文、前後空白、空名稱）寫測試。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAK2EPGR5MFW3NMNDA2MGD9N -->
- [x] 2.2 共用元件：完成 packages/ui/src/components/NavItem.tsx 的兩行排法、packages/ui/src/components/ui/status-pill.tsx 的 `StatusDot` 與 `StatusText`、packages/ui/src/components/ProjectTile.tsx，從 packages/ui/src/index.ts 匯出；apps/desktop/src/components/ProjectRail.tsx 與 apps/desktop/src/panel/TrayPanel.tsx 改從 `@speclink/ui` 匯入 `projectInitial`，並從 apps/desktop/src/components/projectTile.ts 移除它。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 通過，後兩者的測試沒有為此修改 <!-- speclink-task:tsk_01MAK2EPGRVY7NBBF8SB36YJ63 -->

## 3. 畫面

- [x] 3.1 左欄的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 把需求「每一列顯示編號、狀態與正在做的事」的狀態表每一列改成新的排法，並加上名稱與訊息都很長、agent 什麼都沒說、需求「專案標題列有字母方塊」的兩個專案、分支與數量的四種情況、圓點和文字同色、無障礙名稱的順序與 jest-axe；apps/herd/src/__tests__/openApp.tsx 的範例列改用 `name`、`step` 與 `branch`。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAK2EPGRN6W68V3ABT8DWC9G -->
- [x] 3.2 左欄的畫面：照設計 D2、D3、D4 完成 apps/herd/src/components/TerminalRow.tsx 與 apps/herd/src/components/ProjectColumn.tsx，更新 apps/herd/src/herdState.ts 的型別與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 的 projectColumn 測試通過 <!-- speclink-task:tsk_01MAK2EPGRQAGPS24J9R2RJ555 -->
- [x] 3.3 終端機卡上方：先在 apps/herd/src/__tests__/terminalCard.test.tsx 為需求「終端機卡上方和左欄寫同一個名稱」「複製編號」的情境寫失敗測試，再照設計 D6 完成 apps/herd/src/components/TerminalCard.tsx。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAK2EPGR3WKJ86JZKY5K25P5 -->
- [x] 3.4 終端機卡上方只有 agent 看標籤：需求「終端機卡上方顯示身分與在做的變更」縮小後，逐一核對它的三個情境都有測試——apps/herd/core/src/rows/tests.rs 斷言取名為 `dev-server`、標籤是 `speclink.change=bulk-export` 的一般終端機名稱仍是 `dev-server`，apps/herd/src/__tests__/terminalCard.test.tsx 斷言上方寫出編號、做法與名稱，以及換了變更時換成新的名稱；缺的補上。驗證：`cargo test -p speclink-herd-core rows::` 與 `npm test -w apps/herd` 的 terminalCard 測試通過 <!-- speclink-task:tsk_01MAKY5BDDA59DA1F7691F0H3H -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對 git 指令的參數與執行時機、來自終端機的名稱與訊息（只當文字顯示、`title` 不含可執行內容）套用 audit 清單，逐項寫進設計的「銳角檢查的結論」。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd`、`npm test -w packages/ui` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAK2EPGRX8BPMCS5VTB2J0P2 -->
- [x] [M] 4.2 在自己的電腦上看一天：安裝後對照 Herdr 與左欄。驗證：不看編號就認得出每一列是什麼；名稱、步驟、狀態和 Herdr 一致；在終端機裡提交與推送後，`↑` 的數量跟著變 <!-- speclink-task:tsk_01MAK2EPGRHGQQG24JJJ4QSKS2 -->

## 5. 品質關卡的修正

- [x] 5.1 還沒推送的數量和同名的遠端分支比：先在 apps/herd/core/src/branches/tests.rs 為需求「專案標題列顯示分支與還沒推送的數量」的情境「功能分支推送到同名的遠端分支」「上游是本機分支」與同名的標籤寫失敗測試，再照設計 D5 改 apps/herd/core/src/branches.rs。驗證：`cargo test -p speclink-herd-core branches` 通過 <!-- speclink-task:tsk_01MAKZ3P9WE5EBE1C58Q4HFV7Q -->
- [x] 5.2 名稱都沒有值時寫種類：先在 apps/herd/src/__tests__/projectColumn.test.tsx 與 apps/herd/src/__tests__/terminalCard.test.tsx 為需求「名稱優先取變更或討論」的情境「剛打開、還不知道程式名稱」寫失敗測試，再照設計 D1 改 apps/herd/src/components/TerminalRow.tsx 與 apps/herd/src/components/TerminalCard.tsx。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAKZ3P9W5A17FPXTJKP60SS5 -->
- [x] 5.3 在所有遠端找同名的分支：先在 apps/herd/core/src/branches/tests.rs 為需求「專案標題列顯示分支與還沒推送的數量」的情境「功能分支推送到自己的 fork」寫失敗測試，fork 叫 `origin` 與叫別的名字各一次，並確認結尾相同的別條分支不會算進去；再照設計 D5 改 apps/herd/core/src/branches.rs。驗證：`cargo test -p speclink-herd-core branches` 通過 <!-- speclink-task:tsk_01MAKZNV3BMMWJKTHTBVFQ3MBR -->
