## 1. 看板列出寫完提案的 agent

- [ ] 1.1 誰列在卡片上的失敗測試：照「卡片寫出誰在做」新增與改過的情境先寫測試，還沒有實作，所以是紅的。`apps/herd/src/__tests__/panelRules.test.ts` 檢查 design 裡「卡片列出誰」那張表的每一列與排列順序；`apps/herd/src/__tests__/board.test.tsx` 把「寫完提案停下來的不算」改成列得出來而且仍有「開工」，再加上「開工之後兩個都在」與「寫完提案，還不能開始」；`apps/herd/src/__tests__/roadmap.test.tsx` 與 `apps/herd/src/__tests__/manualChecks.test.tsx` 各加一條列出的 agent 和卡片相同。驗證：`npm test -w apps/herd -- panelRules board roadmap manualChecks` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MAS9PZDMMRBDJC9ZCP7KNVAP -->
- [ ] 1.2 畫出來的與規則用的分開：照 design 的「D1 畫出來的與規則用的分成兩份」加上畫面用的那一份，看板、看板清單、路線圖、手動驗收與整頁詳情改用它；開工、下一步、在等哪些變更與整批開工照舊看原本那一份。位置：`apps/herd/src/panelRules.ts`、`apps/herd/src/work.ts`、`apps/herd/src/components/AgentFooter.tsx`、`apps/herd/src/components/SideBoard.tsx`、`apps/herd/src/views/BoardView.tsx`、`apps/herd/src/views/RoadmapPage.tsx`、`apps/herd/src/views/ManualChecksPage.tsx`、`apps/herd/src/views/DetailPage.tsx`。驗證：`npm test -w apps/herd -- panelRules board roadmap manualChecks detailPages startWork startAll sideBoard` 全部通過，`git diff --stat integrations/` 沒有輸出 <!-- speclink-task:tsk_01MAS9PZDM6S6VC4Q3XQFYYTXS -->
- [ ] 1.3 排查同類位置：用 `grep -rn 'changeAgents\|stepsFor' apps/herd/src --include='*.ts' --include='*.tsx'` 列出每一處，逐一寫明它是畫出來還是判斷用，以及改或不改的理由，寫進這一項的完成註記。驗證：清單涵蓋搜尋到的每一個檔案，畫出來的都用畫面那一份 <!-- speclink-task:tsk_01MAS9PZDMKQ9A6JGM3JVD2EZ8 -->

## 2. 右欄在清單與詳情之間切換

- [ ] 2.1 切換的失敗測試：照「在看板清單與正在看的一項之間切換」的七個情境、「從看板清單打開一項」改過的部分，與「在右欄查規格和手冊」的「有標記，正在看清單」，寫在 `apps/herd/src/__tests__/sideBoard.test.tsx`、`apps/herd/src/__tests__/sideDetail.test.tsx` 與 `apps/herd/src/__tests__/lookupPanel.test.tsx`。包含按兩次之後捲動位置與文件不變、終端機的大小沒有改變、焦點一直在圖示上。原本找「返回看板清單」的測試改成按「看板清單」。驗證：`npm test -w apps/herd -- sideBoard sideDetail lookupPanel` 只有新寫與改過的測試失敗 <!-- speclink-task:tsk_01MAS9PZDM3H6FD14B39RQQZCV -->
- [ ] 2.2 記住每個終端機在看什麼：照 design 的「D2 右欄在看什麼，每個終端機記一筆」，標記一換就回到新的那一項，滿足「終端機旁邊顯示正在做的變更或討論」；終端機卡上方寫不寫名稱、打開右欄的按鈕寫什麼，都用同一份結果。位置：`apps/herd/src/sideBoard.ts`、`apps/herd/src/App.tsx`。驗證：`npm test -w apps/herd -- sideBoard terminalCard workMenu` 裡和記住、標記換掉、名稱寫在哪一邊有關的測試通過 <!-- speclink-task:tsk_01MAS9PZDM090ZKSQH0BD0Y8CF -->
- [ ] 2.3 切換圖示與兩層內容：照 design 的「D3 清單與那一項都留在畫面後面」與「D4 兩顆切換圖示用同一個外觀」，拿掉左上角的「‹ 看板」，焦點都接到這顆圖示。位置：`apps/herd/src/components/SideDetail.tsx`、`apps/herd/src/components/SideBoard.tsx`、`apps/herd/src/components/SideFrame.tsx`、`apps/herd/src/components/LookupPanel.tsx`、`apps/herd/src/i18n/messages.ts`。驗證：`npm test -w apps/herd -- sideBoard sideDetail lookupPanel sideWidth` 全部通過，測試裡切換時 `read_board` 的次數沒有增加，`grep -rn 'data-side-back' apps/herd/src` 沒有結果 <!-- speclink-task:tsk_01MAS9PZDM14QFVKSSVC90FRA5 -->

## 3. 終端機卡左上角的房子

- [ ] 3.1 房子的失敗測試：照「從終端機卡回到專案」的四個情境與四句提示，改寫 `apps/herd/src/__tests__/terminalCard.test.tsx` 裡找「返回看板」「返回路線圖」「返回 Agent」的測試，並檢查按鈕上沒有字、斷線時停用而且提示是原因；「沒有 Speclink 的專案可以先只開 agent」的「從終端機返回」也在這裡。`apps/herd/src/__tests__/board.test.tsx`、`apps/herd/src/__tests__/sideDetail.test.tsx` 與 `apps/herd/src/__tests__/sideWidth.test.tsx` 裡從終端機返回的那幾處跟著換名稱。驗證：`npm test -w apps/herd -- terminalCard board sideDetail sideWidth` 只有改過的測試失敗 <!-- speclink-task:tsk_01MAS9PZDMXH652N293278SHYW -->
- [ ] 3.2 換成房子圖示：照 design 的「D5 房子圖示只有終端機卡有」，返回之後停在哪裡、焦點在哪裡都不變；`BackButton` 只有它們在用的兩個選項一併拿掉。位置：`apps/herd/src/App.tsx`、`apps/herd/src/components/TerminalCard.tsx`、`apps/herd/src/components/BackButton.tsx`、`apps/herd/src/i18n/messages.ts`。驗證：`npm test -w apps/herd -- terminalCard board sideDetail sideWidth projectView` 全部通過，`grep -rn 'detail.backToAgents' apps/herd/src` 沒有結果 <!-- speclink-task:tsk_01MAS9PZDMKA8BWT620021DGW3 -->

## 4. 收尾

- [ ] 4.1 整體驗證：前端的測試全部通過，型別檢查沒有多出新的錯誤；依 audit 檢查清單確認讀不到看板、那一項不見了與沒有連線時，畫面都沒有假裝成功；`integrations/herdr`、`apps/herd/core`、`apps/herd/src-tauri`、`packages/ui` 與 `apps/desktop` 都沒有改動。驗證：`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過，`git status` 只列出 `apps/herd/src` 與這個變更的文件 <!-- speclink-task:tsk_01MAS9PZDM00XCQYQYEVNQYHDS -->
- [ ] [M] 4.2 在自己的電腦上看一次：安裝新版的 Speclink Herd，讓一個 agent 寫完提案停下來，再打開一個正在實作的 agent，亮色與深色各看一次。驗證：看板的變更卡上有寫完提案的 agent，也有「開工」；右欄按「看板清單」換成清單，再按一次回到原本的文件與位置，終端機沒有跳動；左上角的房子看得懂，停在上面寫出專案與檢視，按下後回到上次的檢視 <!-- speclink-task:tsk_01MAS9PZDMZ19F7MS5H6V6Z0P0 -->
