## 1. 名稱只寫一次，名稱就是選單

- [ ] 1.1 名稱與選單的失敗測試：先寫下新的行為，還沒有實作，所以是紅的。`apps/herd/src/__tests__/sideDetail.test.tsx` 與 `apps/herd/src/__tests__/lookupPanel.test.tsx` 檢查「右欄已經寫出名稱時，終端機卡不再寫一次」的六種情況（標記的那一個、看板清單、從清單打開的一項、查規格和手冊、收起來、沒有右欄），以及「右欄的標題可以換掉標記」的四個情境；`apps/herd/src/__tests__/workMenu.test.tsx` 改成按名稱打開選單，並加上沒有連線、一般終端機、滑鼠提示有全名這三條。驗證：`npm test -w apps/herd -- workMenu sideDetail lookupPanel` 只有新寫與改過的測試失敗，原因是還沒有這個行為 <!-- speclink-task:tsk_01MAS3Y8495XV40WG1A2YHREKJ -->
- [ ] 1.2 終端機卡上方的名稱：照 design 的「D1 名稱寫在哪一邊，由主畫面判斷一次」與「D2 名稱就是換標記的選單，兩邊用同一個元件」，滿足「終端機卡上方顯示身分與在做的變更」與「從終端機卡換掉標記的變更」。右欄的標題寫著 agent 標記的那一個時不畫名稱，其他時候名稱就是選單，獨立的標籤按鈕拿掉；收起右欄時小箭頭馬上就在。位置：`apps/herd/src/App.tsx`、`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/components/WorkMenu.tsx`、`apps/herd/src/i18n/messages.ts`。驗證：`npm test -w apps/herd -- workMenu terminalCard lookupPanel` 裡和名稱、選單有關的測試通過，`grep -rn 'work\.current\|work\.unset' apps/herd/src` 沒有結果 <!-- speclink-task:tsk_01MAS3Y84937ZJGTHHWW73XAM8 -->
- [ ] 1.3 右欄的標題：用 1.2 的同一個元件，照「終端機旁邊顯示正在做的變更或討論」換標記時右欄跟著換；從看板清單打開的一項仍是一般文字；變更清單用右欄已經讀到的資料，不多讀一次看板。「還沒有這個變更」的說明改成按名稱換掉標記。位置：`apps/herd/src/components/SideDetail.tsx`、`apps/herd/src/i18n/messages.ts`。驗證：`npm test -w apps/herd -- sideDetail lookupPanel` 通過，測試裡打開右欄時 `read_board` 的次數和改之前相同 <!-- speclink-task:tsk_01MAS3Y849GDPZXYSEATBNN878 -->

## 2. 狀態、編號與中斷

- [ ] 2.1 標題列其他部分的失敗測試：在 `apps/herd/src/__tests__/terminalCard.test.tsx` 寫下「終端機卡上方和左欄寫同一個名稱」的順序與截短（很長的訊息不會擠掉狀態、沒有狀態時沒有「·」）、「複製編號」的三個情境、「中斷 agent」的四個情境，以及「標題列用完之後焦點回到終端機」的四個情境；用鍵盤選標記的那一條要檢查終端機沒有收到任何輸入。驗證：`npm test -w apps/herd -- terminalCard` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MAS3Y849Q04ARAQ0RK37D8CV -->
- [ ] 2.2 狀態與編號：照 design 的「D3 狀態接在正在做的事後面」與「D4 編號疊上現有的複製按鈕」，編號後面是「實作 · 工作中」，編號是和左欄相同的小標籤，按了就複製，打勾時寬度不變；只有終端機卡在用的 `RowTitle` 刪除。位置：`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/components/TerminalRow.tsx`。驗證：`npm test -w apps/herd -- terminalCard projectColumn` 裡和順序、截短、複製有關的測試通過，`grep -rn 'RowTitle' apps/herd/src` 沒有結果 <!-- speclink-task:tsk_01MAS3Y849HCJA8F6JXVW87XCC -->
- [ ] 2.3 中斷與焦點：照 design 的「D5 「中斷」只在工作中畫出來」與「D6 焦點回到終端機，用現有的那一條路」，「中斷」只在工作中出現，等結果與沒有連線時停用但留著焦點；它帶著焦點消失，或在選單選了一項之後，焦點在終端機。位置：`apps/herd/src/App.tsx`、`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/components/WorkMenu.tsx`、`apps/herd/src/components/SideDetail.tsx`。驗證：`npm test -w apps/herd -- terminalCard workMenu sideDetail` 全部通過，包含使用者在右欄選了文字時「中斷」消失、選取還在的那一條 <!-- speclink-task:tsk_01MAS3Y849YSHGVSV1793HBSQN -->

## 3. 收尾

- [ ] 3.1 整體驗證：前端的測試全部通過，型別檢查沒有多出新的錯誤；依 audit 檢查清單確認貼不上標籤、讀不到變更、剪貼簿不能用與中斷沒有成功時，畫面都沒有假裝成功；`apps/herd/core`、`apps/herd/src-tauri`、`packages/ui` 與 `apps/desktop` 都沒有改動。驗證：`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過，`git status` 只列出 `apps/herd/src` 與這個變更的文件 <!-- speclink-task:tsk_01MAS3Y84926FA1Q3ZNA55QMZX -->
- [ ] [M] 3.2 在自己的電腦上看一次：安裝新版的 Speclink Herd，在 1400×780 的視窗打開一個正在實作的 agent，再把右欄拖到最寬，亮色與深色各看一次。驗證：右欄開著時名稱只出現在右欄，收起來、打開「查規格和手冊」時換到終端機卡上方；按名稱能換標記，按編號能複製；「中斷」只在工作中出現，旁邊的按鈕不跳動；沒有任何文字或按鈕互相蓋住 <!-- speclink-task:tsk_01MAS3Y849DKMJYZ41AHP2DHHY -->
