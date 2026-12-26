## 1. 終端機卡上方的下一步

- [ ] 1.1 規則的失敗測試：在 `apps/herd/src/__tests__/headerStep.test.tsx` 為「終端機卡上方的下一步」的表格每一列與十一個情境寫測試，包括只剩手動任務時有沒有 worktree、有沒有兩個章的三種結果，另一個 agent 在做、代測的 agent、右欄收著與看別的項目時不變，以及送出的內容和卡片相同。驗證：`npm test -w apps/herd -- headerStep` 失敗，原因是終端機卡上方沒有下一步 <!-- speclink-task:tsk_01MASA89KJH3RZ0MDM76542Y4R -->
- [ ] 1.2 決定畫哪一種：照 design 的「D1 一個 agent 的下一步，由一個函式決定」與「D3 「手動驗收」只取代「接著做」」。位置：`apps/herd/src/agentStep.ts`、`apps/herd/src/components/WorkBar.tsx`。驗證：1.1 裡只看規則的測試通過，`npm test -w apps/herd -- sideBoard startWork panelRules` 通過 <!-- speclink-task:tsk_01MASA89KJZTWADEJQT1MVGXEC -->
- [ ] 1.3 畫出來並接上看板：照 design 的「D2 看板用左欄已經在讀的那一份」與「D5 原因與對象都在提示裡，開工的做法用選單」。位置：`apps/herd/src/components/HeaderStep.tsx`、`apps/herd/src/components/NextStep.tsx`、`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/App.tsx`、`apps/herd/src/i18n/messages.ts`。驗證：1.1 的測試除了誤按與焦點以外都通過，無障礙檢查沒有違規 <!-- speclink-task:tsk_01MASA89KJ0PRVFQY0DGSKDT53 -->
- [ ] 1.4 誤按與焦點：在 `apps/herd/src/__tests__/headerStep.test.tsx` 與 `apps/herd/src/__tests__/terminalCard.test.tsx` 先寫失敗測試（「中斷 agent」換成下一步後 1 秒內按下沒有送出、1 秒後送得出去、反過來按下一步後 1 秒內不會中斷、兩種情況的焦點都回到終端機、焦點在別處時不動），再照 design 的「D4 剛換上來的按鈕先不接受按下」與「D6 焦點和「中斷」走同一條路」實作。位置：`apps/herd/src/components/HeaderStep.tsx`、`apps/herd/src/components/TerminalCard.tsx`。驗證：`npm test -w apps/herd -- headerStep terminalCard` 全部通過 <!-- speclink-task:tsk_01MASA89KJR134RSN3W7FY2KNQ -->

## 2. 做完接什麼與右欄最下面

- [ ] 2.1 失敗測試：在 `apps/herd/src/__tests__/headerStep.test.tsx` 為「正在做的事提示做完接什麼」的六個情境寫測試；在 `apps/herd/src/__tests__/sideDetail.test.tsx` 把「最下面寫出做完接什麼」那一組改成標記的那一項沒有那一列，在 `apps/herd/src/__tests__/sideBoard.test.tsx` 確認「從看板清單打開一項」時那一列仍寫出誰在做、做完接什麼、下一步與原因；`apps/herd/src/__tests__/sendSelection.test.tsx` 跟著改。驗證：`npm test -w apps/herd -- headerStep sideDetail sideBoard sendSelection` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MASA89KJE9TRVEHG98D8HMAM -->
- [ ] 2.2 搬到提示並拿掉那一列：照 design 的「D7 右欄只在看別的項目時有最下面那一列」；`herd-start-work` 的「下一步送給正在做的 agent」與 `herd-app` 的「討論還有刀沒轉出時，寫完提案的 agent 算在討論上」裡改到的情境各有一條測試。位置：`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/components/SideDetail.tsx`、`apps/herd/src/components/WorkBar.tsx`。驗證：2.1 的測試與 `npm test -w apps/herd -- startWork projectColumn` 通過 <!-- speclink-task:tsk_01MASA89KJAFSBHGAHDG2JD41X -->

## 3. 右欄的任務頁

- [ ] 3.1 失敗測試：在 `packages/ui/src/__tests__/detailColumn.test.tsx` 為「一欄的排法」寫測試（標題旁的一句有、沒有手動任務、沒有分組、都沒有四種，沒有任務的數字磚，品質仍有，整頁仍有四格），在 `packages/ui/src/__tests__/taskList.test.tsx` 與 `apps/herd/src/__tests__/sideDetail.test.tsx` 為「任務頁標出正在做的那一項」寫測試（右欄在標題下面一行，整頁在標題右邊）。驗證：`npm test -w packages/ui -- detailColumn taskList` 只有新寫的測試失敗 <!-- speclink-task:tsk_01MASA89KJAH9TBNG9FJG4N9J5 -->
- [ ] 3.2 改一欄的排法：照 design 的「D8 任務頁只改一欄的排法」。位置：`packages/ui/src/components/changeDocSummary.tsx`、`packages/ui/src/components/ChangeDetailPage.tsx`、`packages/ui/src/components/TaskList.tsx`、`packages/ui/src/i18n.tsx`。驗證：3.1 的測試、`npm test -w packages/ui` 與 `npm test -w apps/desktop` 全部通過，整頁的既有測試一條都沒有改 <!-- speclink-task:tsk_01MASA89KJD4K9KBP0HT3Y3QP6 -->

## 4. 收尾

- [ ] 4.1 整體驗證：排查還有哪些文字、註解或規格說下一步在右欄最下面（例如 `apps/herd/src/i18n/messages.ts`、`speclink/specs/herd-core-updates/spec.md`），只剩從看板清單打開的那一項符合；依 audit 檢查清單確認送出失敗都有說明、沒有會誤送的按鈕。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過，型別檢查沒有多出新的錯誤，`git status` 只列出 `apps/herd/src`、`packages/ui/src` 與這個變更的文件 <!-- speclink-task:tsk_01MASA89KJRJ9ZR37BYK2EHKZ4 -->
- [ ] [M] 4.2 在真的視窗裡走一次：安裝新版的 Speclink Herd，讓一個 agent 做完一個有 worktree 的變更，收起右欄，按終端機卡上方的「合併」，再依序按到封存；途中按一次「中斷」並馬上再按一次。驗證：每一步都不必打開右欄；連按「中斷」沒有送出下一步；按鈕換掉時右邊的圖示沒有移動；右欄的任務一直到最下面，標題旁寫著幾組與手動幾項 <!-- speclink-task:tsk_01MASA89KJKPWCGESJ5GCKDVER -->
