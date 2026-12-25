## 1. 寬度

- [x] 1.1 寬度算法的失敗測試：在 apps/herd/src/__tests__/sideWidth.test.tsx 為設計 D4 的表每一列、記住的寬度在視窗變窄後不改、壞掉的儲存值（空字串、`abc`、`-1`、`Infinity`）與儲存區丟出錯誤寫測試；在 apps/herd/src/__tests__/sideDetail.test.tsx 把需求「視窗太窄時收起右欄」與需求「討論的右欄」的寬度改成新的數字。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515JWHSWZ1Z4EYC9M9T4 -->
- [x] 1.2 寬度算法：新增 apps/herd/src/sideWidth.ts，apps/herd/src/components/SideDetail.tsx 的寬度與放不放得下都改用它，移除原本寫死的數字。驗證：`npm test -w apps/herd` 的 sideWidth 與 sideDetail 測試通過 <!-- speclink-task:tsk_01MAPF515J65SG8FVDYXVAVJ85 -->
- [x] 1.3 分隔線的失敗測試：在 apps/herd/src/__tests__/sideWidth.test.tsx 為需求「拖分隔線調整右欄的寬度」的五個情境寫測試：拖動期間終端機容器的寬度不變、放開後只改變一次、Esc 與 `pointercancel` 還原、連按兩下與 Enter、方向鍵、Home 與 End、`aria-valuenow`、拖完焦點仍在終端機。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J988DDN7ZCYJNJF55 -->
- [x] 1.4 分隔線：照設計 D3 新增 apps/herd/src/components/SideResizer.tsx，接到 apps/herd/src/App.tsx 與 apps/herd/src/components/TerminalCard.tsx（拖動期間固定終端機的寬度）。驗證：`npm test -w apps/herd` 的 sideWidth 與 terminalView 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPF515JC1EJADEE1PTXD48W -->

## 2. 排法

- [x] 2.1 返回的失敗測試：在 apps/herd/src/__tests__/terminalCard.test.tsx 為需求「從終端機卡回到專案」的四個情境寫測試，並斷言返回後焦點在正在看的頁籤。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J1P48ZVXQ6827ZX39 -->
- [x] 2.2 返回：照設計 D1 改 apps/herd/src/components/TerminalCard.tsx、apps/herd/src/App.tsx 與 apps/herd/src/i18n/messages.ts，標題列在 566px 寬時不溢出。驗證：`npm test -w apps/herd` 的 terminalCard 測試通過 <!-- speclink-task:tsk_01MAPF515JZJW8VMKQZYYAE5PK -->
- [x] 2.3 貼齊的面板：照設計 D2 改 apps/herd/src/App.tsx、apps/herd/src/components/SideFrame.tsx、apps/herd/src/components/LookupPanel.tsx、apps/herd/src/components/WorkBar.tsx 與 apps/herd/src/components/ShortcutHints.tsx。先在 apps/herd/src/__tests__/sideDetail.test.tsx 與 apps/herd/src/__tests__/lookupPanel.test.tsx 斷言右欄沒有圓角與外距、快捷鍵提示只在終端機那一塊、變更頁的標題列沒有底線。驗證：`npm test -w apps/herd` 的 sideDetail、lookupPanel、sendSelection 測試通過 <!-- speclink-task:tsk_01MAPF515JNR3BKY1NNF468CVQ -->

## 3. 品質頁

- [x] 3.1 品質頁的失敗測試：在 packages/ui/src/__tests__/qualityDoc.test.tsx 為需求「品質關卡合成一頁」的情境「兩站都有發現」「第二輪」「兩站的輪數不同」「只跑過審查」寫測試，斷言路徑在說明後面；在 packages/ui/src/__tests__/ticketView.test.tsx 斷言沒有給 `pathLast` 時路徑仍在第一行。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAPF515J85P9N07ZAWHC0VAM -->
- [x] 3.2 品質頁：照設計 D5 改 packages/ui/src/components/QualityDoc.tsx、packages/ui/src/components/FindingRow.tsx 與 packages/ui/src/components/TicketView.tsx（移除 `RoundBlock` 不再用到的 `station`）。驗證：`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 通過，apps/desktop 的測試沒有為此修改 <!-- speclink-task:tsk_01MAPF515J0S99VMVNG780KD96 -->

## 4. 收尾

- [x] 4.1 真的終端機上拖一次：以隔離的核心開一個 Claude Code，拖動分隔線三次，記下 hc 收到幾次改變大小與畫面有沒有重複的段落，結論寫進 speclink/changes/align-herd-agent-view/design.md 的「實測」一節。驗證：每拖一次只收到一次改變大小，畫面沒有多出重複的段落 <!-- speclink-task:tsk_01MAPF515J9BY7AC0255JFXH12 -->
- [x] 4.2 並排比對：以 1400×780 的視窗截圖，和設計稿的「實作」「品質關卡」「討論」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進同一份 design.md 的「並排比對」一節。驗證：那一節寫出右欄的尺寸、顏色、圖示、間距的結論；終端機卡只有返回不同於現在 <!-- speclink-task:tsk_01MAPF515JA9PG01Y2CY21HAX0 -->
- [x] 4.3 整體驗證：agent 畫面與共用元件一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web`、`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPF515JZB2DFPFTP2APYMWH -->
- [x] [M] 4.4 在自己的電腦上拖一次：安裝後進入正在工作的 agent，把右欄拖寬、拖窄，切到另一個 agent，再重開 app。驗證：拖的時候跟得上滑鼠；放開後終端機的字沒有亂掉；寬度在切換與重開後都還在；按左上角回得到原本的檢視。實測（2026-12-26，main c79cf01d，由 agent 代測，使用者已核可）：打包成另一個名稱與識別碼的測試版，家目錄、設定與 hc 核心都另開，兩個拋棄式的測試專案（一個沒有 Speclink），1440×900 的視窗，兩個真的 Claude Code，亮色與深色都截圖看過。(1) 跟得上滑鼠：`t2` 正在寫 120 段文字時拖四次（往左 180、往右 150、往左到底、往右到底），每次 50 步，分隔線的中心和指標最多差 0.4px，一步最慢 47ms；按住時終端機的寬度不變。(2) 字沒有亂：每次放開後 `t2` 只收到一次改變大小（61、79、60、87 欄）；寫完後再拖兩次，畫面與歷史裡 120 段都在、沒有重複，截圖上每一行都對齊。(3) 切換與重開：拖到 540 後切到 `t3` 再切回來都是 540；結束 app 再打開，`t2` 與 `t3` 仍是 540，兩個 agent 沒有中斷。(4) 返回：從看板、路線圖、手動驗收各進入一次，按鈕寫那個檢視的名稱，按下後回到同一個檢視，焦點在「變更」；手動驗收捲到 700px、展開規格後進入再返回，兩者都還在；沒有 Speclink 的專案寫「Agent」，回到 agent 清單，焦點在「Agent」。(5) 看終端機時改了任務清單、代測的 agent 也印出新的一行：藏在後面的手動驗收沒有更新這兩樣，返回後才補上，最後幾行在 0.1 秒內出現。沒有做到的：沒有安裝到 /Applications，也沒有在平常的工作裡用過；拖動與點擊由注入測試版的程式送出指標事件，不是真的滑鼠。實測時發現並修正：從專案頁再次進入 `t2` 時，終端機先變成 110 欄，約 40 毫秒後才變回 68 欄，agent 每次進入都多重畫；修正後重新打包再測（一個真的 Claude Code），進出五次收到 0 次改變大小，再拖一次仍是一次 <!-- speclink-task:tsk_01MAPF515J4ZYY4BHY256HC2XM -->

## 5. 品質關卡的修正

- [x] 5.1 返回只有一種樣子：照設計 D1 把 apps/herd/src/components/BackButton.tsx 換成設計稿的樣子，終端機卡改用它，無障礙名稱都是「返回…」。先在 apps/herd/src/__tests__/terminalCard.test.tsx 斷言它和整頁詳情的返回相同，截短時圖示不縮小；需求「終端機卡上方和左欄寫同一個名稱」與需求「沒有 Speclink 的專案可以先只開 agent」的修改由同一個檔案的測試涵蓋。驗證：`npm test -w apps/herd` 的 terminalCard、detailPages、projectSettings、lookupPanel 測試通過 <!-- speclink-task:tsk_01MAQ7ED7AZWXRW32M0D7QARKE -->
- [x] 5.2 看板藏在終端機後面時不留下東西：照設計 D1，換到終端機時還開著的選單與對話框一起關掉，看不到卡片時沒有送到的話另外通知，從設定頁進入終端機時後面沒有看板。先在 apps/herd/src/__tests__/terminalCard.test.tsx 與 apps/herd/src/__tests__/board.test.tsx 寫失敗的測試。驗證：`npm test -w apps/herd` 的這兩個檔案通過 <!-- speclink-task:tsk_01MAQ7ED7BR9EEWWRJK9YJTK17 -->
- [x] 5.3 分隔線只跟著開始拖的指標：照設計 D3，右鍵與 Control＋點不開始拖，第二指不算，放開時沒有收到通知也會結束。先在 apps/herd/src/__tests__/sideWidth.test.tsx 寫失敗的測試；需求「終端機大小跟著正在操作的視窗」的修改由同一個檔案「往左拖到底」的測試涵蓋。驗證：`npm test -w apps/herd` 的 sideWidth 測試通過 <!-- speclink-task:tsk_01MAQ7ED7BE40AXYGSHRDYMEYC -->
- [x] 5.4 卡片裡的發現與狀態清單由共用元件決定內距：照設計 D5，`FindingRow` 與 `DetailStatus` 各有可省略的 `inCard`。先在 packages/ui/src/__tests__/detailStatusLayout.test.tsx 斷言沒有給時和現在相同。驗證：`npm test -w packages/ui` 通過，apps/desktop 與 apps/server-web 的測試沒有為此修改 <!-- speclink-task:tsk_01MAQ7ED7B4QTTQM832TYPEAYM -->
