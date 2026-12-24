## 1. 參數與設定

- [x] 1.1 參數與設定的失敗測試：在 apps/herd/core/src/models/tests.rs 為設計 D1、D2、D4 與需求「開新的 agent 時帶上選擇」「重新打開時沿用原本的模型」寫測試：四種 agent 選一項、兩項、都沒選時的完整參數，都沒選時和以前逐字相同，第一個指令仍在最後，思考程度只接受表裡的值，重新打開取自原本的指令，舊的設定檔與不認得的代號。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMDFPFSZTVSJMCST1GR91KW -->
- [x] 1.2 參數與設定：完成 apps/herd/core/src/models.rs，擴充 apps/herd/core/src/launch.rs、apps/herd/core/src/reopen.rs、apps/herd/core/src/hc.rs 與 apps/herd/core/src/settings.rs。驗證：`cargo test -p speclink-herd-core` 通過，既有的開啟與重新打開測試的結果不變，只有使用者自己加的 `claude --model opus` 重新打開時改為帶上 `opus`（設計 D4） <!-- speclink-task:tsk_01MAMDFPFSS2B172BCNZTT67RG -->
- [x] 1.3 名稱檢查與清單：先為需求「模型的清單」「自己填模型名稱」與設計 D3 寫失敗測試（四種清單的實際輸出、還沒登入、逾時、一行看不懂、全部看不懂、Codex 每個模型的思考程度、空白與 `-` 開頭、200 個字），以假的執行檔回應，再補上解析與檢查；放進自己的工作階段與逾時結束整組程式的做法和 apps/herd/core/src/agents.rs 共用，移到 apps/herd/core/src/programs.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAMDFPFST2NT4A9WYPB8ZTSC -->
- [x] 1.4 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `list_models`、`set_agent_model` 與擴充的 `list_agents`。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMDFPFSMQSSBE580JZC1355 -->

## 2. 畫面

- [x] 2.1 選單與設定：先在 apps/herd/src/__tests__/models.test.tsx 為需求「選模型與思考程度」與設計 D5 寫失敗測試（兩個地方同一份、各記一份、讀取期間可以用、取不到清單、不在清單裡的選擇、自己填被拒、存不起來時恢復、自己加的 agent 沒有這兩項、鍵盤操作、jest-axe），再完成 apps/herd/src/models.ts 與 apps/herd/src/components/ModelPicker.tsx，在 packages/ui/src/components/ui/dropdown-menu.tsx 補上子選單（測試在 packages/ui/src/__tests__/menus.test.tsx），接上 apps/herd/src/components/ProjectMenu.tsx 與 apps/herd/src/views/settings/AgentPage.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 與 `npm test -w packages/ui` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMDFPFSC4NA6ZM7ANP18QAR -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對自己填的名稱、參數的組成、執行清單指令的環境與逾時套用 audit 清單，逐項寫下結論；並確認測試沒有執行使用者的 agent。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMDFPFSW1KR0TTCRKBQK343 -->
- [ ] [M] 3.2 真的開起來看：替 Claude Code 與 Codex 各選一個模型與思考程度，再從「＋」開啟。驗證：兩個 agent 自己的畫面顯示選到的模型；改回「照 agent 的預設」後開的用各自的預設；有安裝 Pi 與 Antigravity 時也各試一次 <!-- speclink-task:tsk_01MAMDFPFST1V9XY8HZKP9FGQN -->
