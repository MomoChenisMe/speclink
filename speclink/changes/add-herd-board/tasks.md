## 1. 開工前與共用的部分

- [x] 1.1 接上前一刀的規格：確認 `add-herd-agent-start` 已經封存，再把 `herd-project-page` 的「專案頁列出每個 agent」以 MODIFIED 補進這個變更的 delta，限定在沒有 Speclink、規格在伺服器上或設定檔讀不懂的專案，原有情境全部帶上，並在 proposal 的 Modified Capabilities 列出它。驗證：`speclink validate add-herd-board` 通過，`speclink show add-herd-board --json` 的 deltaSpecs 有 `herd-project-page/spec.md` <!-- speclink-task:tsk_01MAMCR1TRC5BX57BBAJ8N76ZA -->
- [x] 1.2 檔案監看搬家：照設計 D2 把 apps/desktop/src-tauri/src/watch.rs 連同測試移到 apps/desktop/core/src/watch.rs，相依跟著移，Desktop 改用新的位置，並用 `speclink workflow-config rules design --stdin` 改寫 speclink/config.yaml 裡寫明監看歸屬的那一條。驗證：`cargo test -p speclink-desktop-core` 與 `cargo test -p speclink-desktop` 通過，`speclink workflow-config show` 印出改過的規則 <!-- speclink-task:tsk_01MAMCR1TR92NTBX6JYCXTNWG4 -->
- [x] 1.3 共用看板的失敗測試：在 packages/ui/src/__tests__/kanban.test.tsx 為設計 D3 與需求「看板不提供直接封存」寫測試：沒有給 `onArchive` 時已就緒的卡片沒有封存鈕、拖曳時沒有封存落點，討論卡相同；給了時和以前相同；兩個底部欄位畫在卡片裡，在裡面按下與點擊不會開始拖曳或打開卡片。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAMCR1TR9QM8QEPZG605G8WP -->
- [x] 1.4 共用看板：照設計 D3 修改 packages/ui/src/components/KanbanBoard.tsx、packages/ui/src/components/ChangeCard.tsx 與 packages/ui/src/components/DiscussionColumn.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMCR1TR04W9XD0K7CF60GYK -->

## 2. 讀寫

- [x] 2.1 看板資料的失敗測試：在 apps/herd/core/src/board/tests.rs 為設計 D1 寫測試：`read_board` 的欄位和 Desktop 的清單逐一相同、有 worktree 時讀到副本的任務數、清單外的專案被拒、設定檔讀不懂時回報原因、拖曳與退回的成功和失敗、含路徑分隔的名稱被拒。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMCR1TRB8S22JTYSXJP2X33 -->
- [x] 2.2 看板資料與監看：完成 apps/herd/core/src/board.rs，照設計 D2 接上監看並從 apps/herd/core/src/lib.rs 公開，換專案時停掉前一個。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCR1TRS0HE8PB17ZX35B4Z -->
- [x] 2.3 標籤：先寫失敗測試再擴充 apps/herd/core/src/rows.rs 的 `work` 欄位，並照設計 D6 完成換變更（貼上、清掉討論、全部清掉、變更不存在、終端機不屬於任何專案）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMCR1TR3JP5GN4T647K5S5M -->
- [x] 2.4 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上五個 command 與 `project-changed` 事件。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMCR1TRQZB5QS7REA5RPPA7 -->

## 3. 畫面

- [x] 3.1 看板的失敗測試：在 apps/herd/src/__tests__/board.test.tsx 為需求「點有 Speclink 的專案顯示看板」「看板的欄位與卡片照 Desktop」「檔案改變時自動更新看板」「拖曳調整卡片順序」「卡片寫出誰在做」「點卡片進入 agent」「卡片寫出在等什麼」的情境寫測試，含設計 D4 的配對（標籤、worktree、寫完提案的不算）與 jest-axe。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAMCR1TRFYWV5Y7C4BKF7Y5X -->
- [x] 3.2 看板：完成 apps/herd/src/board.ts、apps/herd/src/panelRules.ts、apps/herd/src/views/BoardView.tsx 與設計 D7 的 apps/herd/src/components/ProjectHeader.tsx，接上 apps/herd/src/App.tsx 與 apps/herd/src/views/ProjectView.tsx。驗證：`npm test -w apps/herd` 的 board 測試通過 <!-- speclink-task:tsk_01MAMCR1TRF4XWYRNC9JN6YG1X -->
- [x] 3.3 卡片上的 agent：先為需求「在卡片上看最後幾行並傳一句話」「從卡片關閉 agent」「卡片上的 agent 選單」「從卡片退回提案中」寫失敗測試，再照設計 D5 把 apps/herd/src/components/AgentCard.tsx 的輸入框與最後幾行抽出來，完成 apps/herd/src/components/CardAgent.tsx。驗證：`npm test -w apps/herd` 的 board 與 projectView 測試通過 <!-- speclink-task:tsk_01MAMCR1TRX6G2A4AST26TW7Y3 -->
- [x] 3.4 換變更的選單：先在 apps/herd/src/__tests__/workMenu.test.tsx 為需求「從終端機卡換掉標記的變更」的四個情境寫失敗測試，再完成 apps/herd/src/components/WorkMenu.tsx 並接上 apps/herd/src/components/TerminalCard.tsx 與卡片選單，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMCR1TRXR8GAEWZH37TPESK -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對五個 command 的專案與名稱檢查、傳話與換標籤的對象、卡片上由專案檔案來的文字套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`cargo test -p speclink-desktop-core`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過。結論：（1）五個 command 只接受清單上的專案，讀寫前每次重新確認規格在本機而且讀得懂；（2）排序與退回的名稱先擋掉空的與含路徑分隔的，`speclink-desktop-core` 再擋 `..` 與絕對路徑，卡片種類只認 `change` 與 `discussion`；（3）換標籤的對象必須是清單上某個專案的終端機，變更必須真的在那個專案，所以標籤的值不會是任意文字；傳話沿用既有的檢查，對象不在清單上、在等使用者或只有空白時都不會送；（4）來自專案檔案的文字（名稱、描述、失敗原因）都以純文字畫出，沒有當成 HTML；（5）監看掛不上、貼不上標籤、退回被擋都會說明，不會當成成功 <!-- speclink-task:tsk_01MAMCR1TR55SA65R71JJ8P5RF -->
- [ ] [M] 4.2 和 Desktop 對照同一個專案：安裝後同時打開兩個 app，看一個有 worktree、有討論的專案，讓一個 agent 完成一項任務，再拖曳一張卡片。驗證：兩邊的卡片、順序與任務數相同，都在 2 秒內更新；在卡片上傳一句話，agent 收得到 <!-- speclink-task:tsk_01MAMCR1TR770ETJNNSHHDWKGY -->
