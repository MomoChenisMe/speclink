## 1. 名稱獨占第一行

- [ ] 1.1 排法的失敗測試：在 `apps/herd/src/__tests__/projectColumn.test.tsx` 為「每一列顯示編號、狀態與正在做的事」寫測試：編號與圓點在第二行、排在最右邊，第一行只有名稱；無障礙名稱仍是「Claude Code bulk-export t17p 實作 工作中」；名稱、正在做的事可以截短，編號、圓點與狀態文字不會；一般終端機仍是一行。驗證：`npm test -w apps/herd -- projectColumn` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MASA0TKQ3MGTBYF638M8ET38 -->
- [ ] 1.2 編號與圓點移到第二行：照 design 的「D1 編號與圓點放進第二行，念的順序不變」。位置：`apps/herd/src/components/TerminalRow.tsx`。驗證：1.1 的測試通過 <!-- speclink-task:tsk_01MASA0TKQH9GRZBHHRRPMVWY2 -->

## 2. 小箭頭、連接線與關閉按鈕

- [ ] 2.1 位置的失敗測試：在 `apps/herd/src/__tests__/projectColumn.test.tsx` 為「收起一列底下的終端機」寫測試（agent 的小箭頭在第二行、和圖示同一條中線；一般終端機的留在編號與圓點之間；按圖示換主區而不收起），為「連接線畫出是誰開的」寫測試（agent 的直線從小箭頭下方開始、一般終端機的從圖示下方開始、收起之後仍接到「收起 5 個」那一行）；在 `apps/herd/src/__tests__/closeAgent.test.tsx` 為「關閉 agent 前先確認它不忙」改寫位置（agent 的關閉按鈕與「關閉？」在第二行，名稱、正在做的事與小箭頭都還看得到；一般終端機的小箭頭在「關閉？」時照舊隱藏）。驗證：`npm test -w apps/herd -- projectColumn closeAgent` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MASA0TKQNN0EFK35CPC9P9CR -->
- [ ] 2.2 小箭頭、直線與關閉按鈕：照 design 的「D2 小箭頭與關閉按鈕各自對齊」與「D3 直線從小箭頭下方開始」。位置：`apps/herd/src/components/TerminalRow.tsx`、`apps/herd/src/components/TreeLines.tsx`、`apps/herd/src/components/CloseButton.tsx`。驗證：`npm test -w apps/herd -- projectColumn closeAgent terminalTree` 全部通過，收起、展開、焦點與連按兩下的既有測試一條都沒有改 <!-- speclink-task:tsk_01MASA0TKQZFV9Q7BW1ZQAJ7ZF -->

## 3. 收尾

- [ ] 3.1 整體驗證：排查還有哪些地方寫著編號或圓點在第一行（元件的註解、`apps/herd/src/__tests__`、`packages/ui` 的 `NavItem` 說明），只改左欄 agent 的那些；依 audit 檢查清單確認沒有吞掉的錯誤，並確認專案頁、看板的卡片與「收起 5 個」那一行沒有改變。驗證：`npm test -w apps/herd`、`npm test -w packages/ui` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過，型別檢查沒有多出新的錯誤，`git status` 只列出 `apps/herd/src` 與這個變更的文件 <!-- speclink-task:tsk_01MASA0TKQBYPP6PDMXVNFWQAG -->
- [ ] [M] 3.2 在真的視窗裡看左欄：安裝新版的 Speclink Herd，在同一個專案開三個做不同變更的 agent，名稱都在 27 個字以內，讓其中一個再開兩個終端機。驗證：三個名稱都看得到全名；小箭頭在圖示正下方，直線沒有穿過它；滑鼠移到列上時圓點變成關閉按鈕，按小箭頭能收起與展開，不容易誤按到圖示 <!-- speclink-task:tsk_01MASA0TKQ8E883JDDA9KEGXJ8 -->
