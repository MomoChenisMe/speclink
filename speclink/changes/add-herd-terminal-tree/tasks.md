## 1. 階層的規則

- [x] 1.1 階層的失敗測試：新增 apps/herd/src/__tests__/terminalTree.test.ts，測設計 D1 的 `treeOf` 與 `openersOf`。涵蓋設計「資料」一節的三種收起情況、6 層時超過 4 層的 `lines` 長度是 4、收起的數量包含每一層與在等和出錯各幾個、收起的編號不在清單上或底下已經沒有終端機、開它的不見了之後移到最外層。驗證：`npm test -w apps/herd -- terminalTree` 執行後這些測試失敗，原因是模組還不存在 <!-- speclink-task:tsk_01MAPM6J1BMZ2WDZJD9JWSV3TG -->
- [x] 1.2 階層的規則：照設計 D1 新增 apps/herd/src/terminalTree.ts，apps/herd/src/components/ProjectColumn.tsx 改用 `treeOf` 排出要畫的列，畫面不變。驗證：`npm test -w apps/herd -- terminalTree projectColumn` 通過 <!-- speclink-task:tsk_01MAPM6J1BJQCB6260W2NGFK1S -->

## 2. 一行的終端機與連接線

- [x] 2.1 一行的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「每一列顯示編號、狀態與正在做的事」的「一般的終端機」寫測試：沒有第二行、名稱是一般粗細、滑鼠提示有程式名稱、無障礙名稱含程式名稱與由誰開啟、最外層的 `zsh` 也是一行、回報過狀態的不明程式仍是兩行；在 apps/herd/src/__tests__/closeAgent.test.tsx 測一行的列也能關閉、「關閉？」照舊要按第二次。驗證：`npm test -w apps/herd -- projectColumn closeAgent` 執行後新的斷言失敗 <!-- speclink-task:tsk_01MAPM6J1BA3S10WKZSNMZCXNA -->
- [x] 2.2 一行的終端機：照設計 D3 改 apps/herd/src/components/TerminalRow.tsx 與 apps/herd/src/components/CloseButton.tsx，一般終端機高 28px，關閉按鈕垂直置中；agent 的兩行不變。驗證：`npm test -w apps/herd -- projectColumn closeAgent` 通過 <!-- speclink-task:tsk_01MAPM6J1BV17VX6S1SFD03177 -->
- [x] 2.3 連接線的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「連接線畫出是誰開的」的三個情境寫測試：每一列有幾條直線與橫線、最外層沒有、`aria-hidden`、點橫線的位置會選取那一列；把縮排的斷言從 14px 改成 18px。驗證：`npm test -w apps/herd -- projectColumn` 執行後新的斷言失敗 <!-- speclink-task:tsk_01MAPM6J1B9M472X1EW71P5Y47 -->
- [x] 2.4 連接線：照設計 D2 新增 apps/herd/src/components/TreeLines.tsx，並在 apps/herd/src/components/TerminalRow.tsx 與 apps/herd/src/components/ProjectColumn.tsx 使用，一層縮排 18px，展開著的列從自己的圖示下方接出直線。驗證：`npm test -w apps/herd -- projectColumn` 通過，jest-axe 沒有新的問題 <!-- speclink-task:tsk_01MAPM6J1B0VQCXM5EZHKMRHVS -->

## 3. 收起與展開

- [x] 3.1 收起的失敗測試：在 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「收起一列底下的終端機」與「收起來時寫出有幾個與誰要處理」的每個情境寫測試，包含摘要四種文字與顏色、`aria-expanded`、按摘要展開後焦點在小箭頭、打開設定再回來仍是收起的；在 apps/herd/src/__tests__/closeAgent.test.tsx 測「關閉？」出現時小箭頭隱藏。驗證：`npm test -w apps/herd -- projectColumn closeAgent` 執行後新的斷言失敗 <!-- speclink-task:tsk_01MAPM6J1BYM188QCVS1T0EPRX -->
- [x] 3.2 收起與展開：照設計 D4、D5 與 D6 改 apps/herd/src/App.tsx、apps/herd/src/components/ProjectColumn.tsx、apps/herd/src/components/TerminalRow.tsx 與 apps/herd/src/i18n/messages.ts，按小箭頭不換主區、不拿走終端機的焦點。驗證：`npm test -w apps/herd -- projectColumn closeAgent` 通過，jest-axe 在展開與收起時都沒有問題 <!-- speclink-task:tsk_01MAPM6J1BTZJFER3N7V17ESAX -->
- [x] 3.3 自動展開的失敗測試：為需求「換到收起來的終端機時展開」寫測試：在 apps/herd/src/__tests__/waiting.test.tsx 測 ⌘J 只展開需要的那幾層；在 apps/herd/src/__tests__/projectSettings.test.tsx 測專案設定有沒儲存的修改而沒有選「捨棄」時不展開；在 apps/herd/src/__tests__/searchDialog.test.tsx 測從搜尋選兩層都收起來的終端機。驗證：`npm test -w apps/herd -- waiting projectSettings searchDialog` 執行後新的測試失敗 <!-- speclink-task:tsk_01MAPM6J1BMTTTYMB6R47RCDFJ -->
- [x] 3.4 自動展開：照設計 D7 在 apps/herd/src/App.tsx 的 `select` 展開它上面的每一層。驗證：`npm test -w apps/herd -- waiting projectSettings searchDialog` 通過 <!-- speclink-task:tsk_01MAPM6J1BKWAMN484SKTR9XYS -->

## 4. 收尾

- [x] 4.1 看實際畫面：以 1400×780 的視窗截圖，一個 agent 開兩個 agent、各自再開 1 個與 4 個終端機，展開、收起、收起後有一個在等，亮色與深色各一次，把線的位置、名稱剩下的寬度與修正過的地方寫進 speclink/changes/add-herd-terminal-tree/design.md 的「畫面檢查」一節。驗證：那一節寫出每張截圖的結論；直線接得到每個子項、不蓋到文字，小箭頭不和關閉按鈕重疊 <!-- speclink-task:tsk_01MAPM6J1B0WRT24VBG1RBHHCW -->
- [x] 4.2 整體驗證：左欄與其他畫面一起通過，`speclink-herd-core` 與 `@speclink/ui` 沒有被修改。驗證：`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過；`git diff --stat` 裡沒有 apps/herd/core 與 packages/ui <!-- speclink-task:tsk_01MAPM6J1BERGMA1EDTGVV2BWY -->
- [ ] [M] 4.3 在自己的電腦上用一次：安裝後讓一個 agent 開幾個測試用的終端機，看左欄、收起、展開，再按 ⌘J 跳到收起來的 agent。驗證：不看編號就分得出哪個終端機是哪個 agent 開的；收起後找得到其他 agent；收起來的 agent 在等你時，不展開也看得到 <!-- speclink-task:tsk_01MAPM6J1BSB176PD1KTH80WFS -->
