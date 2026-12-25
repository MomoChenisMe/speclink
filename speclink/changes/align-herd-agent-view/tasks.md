## 1. 寬度

- [ ] 1.1 寬度算法的失敗測試：在 apps/herd/src/__tests__/sideWidth.test.tsx 為設計 D4 的表每一列、記住的寬度在視窗變窄後不改、壞掉的儲存值（空字串、`abc`、`-1`、`Infinity`）與儲存區丟出錯誤寫測試；在 apps/herd/src/__tests__/sideDetail.test.tsx 把需求「視窗太窄時收起右欄」與需求「討論的右欄」的寬度改成新的數字。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515JWHSWZ1Z4EYC9M9T4 -->
- [ ] 1.2 寬度算法：新增 apps/herd/src/sideWidth.ts，apps/herd/src/components/SideDetail.tsx 的寬度與放不放得下都改用它，移除原本寫死的數字。驗證：`npm test -w apps/herd` 的 sideWidth 與 sideDetail 測試通過 <!-- speclink-task:tsk_01MAPF515J65SG8FVDYXVAVJ85 -->
- [ ] 1.3 分隔線的失敗測試：在 apps/herd/src/__tests__/sideWidth.test.tsx 為需求「拖分隔線調整右欄的寬度」的五個情境寫測試：拖動期間終端機容器的寬度不變、放開後只改變一次、Esc 與 `pointercancel` 還原、連按兩下與 Enter、方向鍵、Home 與 End、`aria-valuenow`、拖完焦點仍在終端機。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J988DDN7ZCYJNJF55 -->
- [ ] 1.4 分隔線：照設計 D3 新增 apps/herd/src/components/SideResizer.tsx，接到 apps/herd/src/App.tsx 與 apps/herd/src/components/TerminalCard.tsx（拖動期間固定終端機的寬度）。驗證：`npm test -w apps/herd` 的 sideWidth 與 terminalView 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPF515JC1EJADEE1PTXD48W -->

## 2. 排法

- [ ] 2.1 返回的失敗測試：在 apps/herd/src/__tests__/terminalCard.test.tsx 為需求「從終端機卡回到專案」的四個情境寫測試，並斷言返回後焦點在正在看的頁籤。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J1P48ZVXQ6827ZX39 -->
- [ ] 2.2 返回：照設計 D1 改 apps/herd/src/components/TerminalCard.tsx、apps/herd/src/App.tsx 與 apps/herd/src/i18n/messages.ts，標題列在 566px 寬時不溢出。驗證：`npm test -w apps/herd` 的 terminalCard 測試通過 <!-- speclink-task:tsk_01MAPF515JZJW8VMKQZYYAE5PK -->
- [ ] 2.3 貼齊的面板：照設計 D2 改 apps/herd/src/App.tsx、apps/herd/src/components/SideFrame.tsx、apps/herd/src/components/LookupPanel.tsx、apps/herd/src/components/WorkBar.tsx 與 apps/herd/src/components/ShortcutHints.tsx。先在 apps/herd/src/__tests__/sideDetail.test.tsx 與 apps/herd/src/__tests__/lookupPanel.test.tsx 斷言右欄沒有圓角與外距、快捷鍵提示只在終端機那一塊、變更頁的標題列沒有底線。驗證：`npm test -w apps/herd` 的 sideDetail、lookupPanel、sendSelection 測試通過 <!-- speclink-task:tsk_01MAPF515JNR3BKY1NNF468CVQ -->

## 3. 品質頁

- [ ] 3.1 品質頁的失敗測試：在 packages/ui/src/__tests__/qualityDoc.test.tsx 為需求「品質關卡合成一頁」的情境「兩站都有發現」「第二輪」「兩站的輪數不同」「只跑過審查」寫測試，斷言路徑在說明後面；在 packages/ui/src/__tests__/ticketView.test.tsx 斷言沒有給 `pathLast` 時路徑仍在第一行。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J85P9N07ZAWHC0VAM -->
- [ ] 3.2 品質頁：照設計 D5 改 packages/ui/src/components/QualityDoc.tsx、packages/ui/src/components/FindingRow.tsx 與 packages/ui/src/components/TicketView.tsx（移除 `RoundBlock` 不再用到的 `station`）。驗證：`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 通過，apps/desktop 的測試沒有為此修改 <!-- speclink-task:tsk_01MAPF515J0S99VMVNG780KD96 -->

## 4. 收尾

- [ ] 4.1 真的終端機上拖一次：以隔離的核心開一個 Claude Code，拖動分隔線三次，記下 hc 收到幾次改變大小與畫面有沒有重複的段落，結論寫進 speclink/changes/align-herd-agent-view/design.md 的「實測」一節。驗證：每拖一次只收到一次改變大小，畫面沒有多出重複的段落 <!-- speclink-task:tsk_01MAPF515J9BY7AC0255JFXH12 -->
- [ ] 4.2 並排比對：以 1400×780 的視窗截圖，和設計稿的「實作」「品質關卡」「討論」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進同一份 design.md 的「並排比對」一節。驗證：那一節寫出右欄的尺寸、顏色、圖示、間距的結論；終端機卡只有返回不同於現在 <!-- speclink-task:tsk_01MAPF515JA9PG01Y2CY21HAX0 -->
- [ ] 4.3 整體驗證：agent 畫面與共用元件一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web`、`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPF515JZB2DFPFTP2APYMWH -->
- [ ] [M] 4.4 在自己的電腦上拖一次：安裝後進入正在工作的 agent，把右欄拖寬、拖窄，切到另一個 agent，再重開 app。驗證：拖的時候跟得上滑鼠；放開後終端機的字沒有亂掉；寬度在切換與重開後都還在；按左上角回得到原本的檢視 <!-- speclink-task:tsk_01MAPF515J4ZYY4BHY256HC2XM -->
