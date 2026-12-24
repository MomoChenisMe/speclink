## 1. 讀寫

- [ ] 1.1 清單與通過的失敗測試：在 apps/herd/core/src/checks/tests.rs 為設計 D1、D2 寫測試：只讀有手動任務的變更、有 worktree 時是副本、其中一份讀不到、通過與取消只改那一行、沒有穩定 ID 的舊任務、跨日後不列、`checks.json` 壞掉、寫入任務失敗時不記錄、清單外的專案。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMD7T4MGSMN8EPX4B6B9XWQ -->
- [ ] 1.2 清單與通過：完成 apps/herd/core/src/checks.rs，從 apps/herd/core/src/lib.rs 公開。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMD7T4MPNPFFTDVCJD08185 -->
- [ ] 1.3 標籤與 command：先寫失敗測試再照設計 D3 擴充 apps/herd/core/src/rows.rs 的 `check` 與 apps/herd/core/src/launch.rs 的 `work`（沒有技能時不改技能標籤、名稱截斷、清掉標籤），並在 apps/herd/src-tauri/src/lib.rs 接上兩個 command。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD7T4M8C2RYXCN3KNMYG0E -->

## 2. 畫面

- [ ] 2.1 切換的第三個選項：先在 packages/ui/src/__tests__/roadmapView.test.tsx 為設計 D6 寫失敗測試（有給時多一個並帶數字、沒給時兩個），再修改 packages/ui/src/components/RoadmapView.tsx 的 `BoardViewSwitch`。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD7T4MPXVCMW9PDP3R2250 -->
- [ ] 2.2 清單與通過的畫面：先在 apps/herd/src/__tests__/manualChecks.test.tsx 為需求「切換到手動驗收」「分成三段列出手動任務」「通過才打勾」寫失敗測試，再用設計 D7 列出的元件完成 apps/herd/src/checks.ts、apps/herd/src/views/ManualChecksPage.tsx 與 apps/herd/src/components/CheckItem.tsx，並接上 apps/herd/src/App.tsx 與 apps/herd/src/views/BoardView.tsx。驗證：`npm test -w apps/herd` 的 manualChecks 測試通過 <!-- speclink-task:tsk_01MAMD7T4MPV0WGFA2AJ656JZV -->
- [ ] 2.3 回報問題與代測：先為需求「把問題交給 agent」「請 agent 代測」與設計 D4、D5 寫失敗測試（交給它的內容、忙碌時保留文字、測完了的顯示、代測的 agent 不出現在卡片與下一步、同時三項），再擴充 apps/herd/src/panelRules.ts 與 apps/herd/src/herdState.ts 並接上畫面。驗證：`npm test -w apps/herd` 的 manualChecks、panelRules 與 board 測試通過 <!-- speclink-task:tsk_01MAMD7T4MHVTVY543HHFVN765 -->
- [ ] 2.4 規格與終端機：先為需求「看規格並在變更的資料夾開終端機」寫失敗測試（沒有規格的變更、worktree 的資料夾），再接上畫面；文字放進 apps/herd/src/i18n/messages.ts，並用 `speclink language replace --stdin` 在 speclink/LANGUAGE.md 新增「手動驗收」。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act`，`speclink language show` 印出新詞條 <!-- speclink-task:tsk_01MAMD7T4M8NDG6W7Z06MGY85J -->

## 3. 收尾

- [ ] 3.1 銳角檢查與整體驗證：對 `pass_check` 的對象、交給 agent 的文字（任務內容與使用者的句子）、標籤的值與 `checks.json` 套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD7T4MQ69CJAP39QKEQPYA -->
- [ ] [M] 3.2 用它驗收一個變更：對一個程式任務都完成的變更，請 agent 代測一項、回報一個問題，等它修好後再試，最後全部按「通過」。驗證：代測的 agent 沒有自己打勾；問題送到做這個變更的 agent；全部通過後它在看板的「已就緒」 <!-- speclink-task:tsk_01MAMD7T4ME0KQYNBCJFGXEKBX -->
