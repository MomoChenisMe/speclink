## 1. 歸屬

- [ ] 1.1 歸屬的失敗測試：在 apps/herd/core/src/projects/tests.rs 為需求「終端機依工作資料夾歸到專案」的新情境與例子表「資料夾、標籤與開它的終端機」的每一列寫測試，再加上 `parent` 指成一圈、`parent` 不在清單裡、標籤的值不是清單上的路徑，以及移出專案後先送出的那一份不把離開資料夾的列交給外層的專案。驗證：`cargo test -p speclink-herd-core projects::` 的新測試失敗，既有的通過 <!-- speclink-task:tsk_01MAQYXNGY5RXAG38QA6KTBTQV -->
- [ ] 1.2 歸屬：照設計 D1 改 apps/herd/core/src/projects.rs，資料夾優先，其次是標籤 `speclink-herd.project`，最後是開它的終端機；標籤只和清單上的路徑比對，不拿去讀檔案。驗證：`cargo test -p speclink-herd-core projects::` 通過 <!-- speclink-task:tsk_01MAQYXNGY6JZ35YRRBT85KWS2 -->
- [ ] 1.3 離開資料夾的失敗測試：在 apps/herd/core/src/projects/tests.rs 斷言離開專案資料夾的列有 `"away": true`、`work` 每一項是 null、名稱與步驟不變，在 worktree 裡的沒有 `away` 這個欄位；在 apps/herd/core/src/flockbell/tests.rs 為需求「把進度交給 flockbell」的新情境寫測試。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGYTEX9QJYZJBD2V68C -->
- [ ] 1.4 離開資料夾的列：照設計 D2 改 apps/herd/core/src/rows.rs 與 apps/herd/core/src/projects.rs。驗證：`cargo test -p speclink-herd-core` 通過，沒有離開的列 JSON 和原本相同 <!-- speclink-task:tsk_01MAQYXNGYM837K88B5AKSA0PZ -->

## 2. 標籤

- [ ] 2.1 補標籤的失敗測試：新增 apps/herd/core/src/marks/tests.rs，為需求「補上專案與來源的標籤」的例子表每一列測純函式，再以假核心測每個情境：只送出不同的那幾個鍵、都對的時候不呼叫 `terminal.label`、還在讀檔時不呼叫、被拒絕後左欄不變而且到了間隔才再試。驗證：`cargo test -p speclink-herd-core marks::` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGY1GNFFHCMCTHNF218 -->
- [ ] 2.2 補標籤：照設計 D3 新增 apps/herd/core/src/marks.rs，在 apps/herd/core/src/lib.rs 接上，並由 apps/herd/src-tauri/src/lib.rs 啟動背景執行緒。驗證：`cargo test -p speclink-herd-core marks::` 通過，`cargo check -p speclink-herd` 沒有錯誤 <!-- speclink-task:tsk_01MAQYXNGYFRS59GY9698XR9FV -->
- [ ] 2.3 開啟與重新打開：先在 apps/herd/core/src/launch/tests.rs 與 apps/herd/core/src/reopen/tests.rs 為需求「開的 agent 帶上來源標籤」與「重新打開的 agent 回到原本的專案」寫失敗的測試（agent、自己加的 agent、一般終端機都帶 `speclink-herd.project`），再照設計 D4 改 apps/herd/core/src/launch.rs 與 apps/herd/core/src/reopen.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAQYXNGYYQGVBS8TCDM1T7FW -->

## 3. 送出與說明原因

- [ ] 3.1 後端的失敗測試：在 apps/herd/core/src/work/tests.rs 為需求「離開專案資料夾的 agent 不算在做專案的工作」的情境「按下的瞬間它離開了」寫測試，斷言沒有呼叫 `terminal.send` 與 `terminal.label`，原因是 `work.away`；在 apps/herd/core/src/tests.rs 斷言狀態的 `unlisted` 只有不屬於任何專案的，每一筆有 `address` 與 `folder` 兩個字串，家目錄寫成 `~`。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGYZV3F2WKZJ7CCCBQE -->
- [ ] 3.2 後端：照設計 D5 與 D6 改 apps/herd/core/src/work.rs、apps/herd/core/src/projects.rs 與 apps/herd/core/src/lib.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAQYXNGYCMQH2SYSS2B1KBM3 -->

## 4. 畫面

- [ ] 4.1 畫面的失敗測試：在 apps/herd/src/__tests__/terminalCard.test.tsx 與 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「終端機換專案時主區跟著它」的三個情境寫測試（換專案時呼叫 `scrollIntoView`，沒有換時不呼叫；終端機沒有重新掛載）；在 apps/herd/src/__tests__/newAgent.test.tsx 為「只有真的結束才說已經結束」的三個情境寫測試；在 apps/herd/src/__tests__/projectColumn.test.tsx 為「沒有進度可寫時照舊寫文字」的新情境寫測試。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGY0V6TAXWGKM7FP2JD -->
- [ ] 4.2 換專案與說明原因：照設計 D5、D7 與 D8 改 apps/herd/src/herdState.ts、apps/herd/src/App.tsx、apps/herd/src/launcher.ts、apps/herd/src/components/ProjectColumn.tsx 與 apps/herd/src/i18n/messages.ts，刪掉 `main.endedDesc`。驗證：`npm test -w apps/herd` 的 terminalCard、projectColumn、newAgent 測試通過 <!-- speclink-task:tsk_01MAQYXNGYSHA5E6XD10WREC28 -->
- [ ] 4.3 不接工作：先為「終端機旁邊顯示正在做的變更或討論」「把指令放到目前的 agent」「從終端機卡換掉標記的變更」與「卡片寫出誰在做」的新情境在 apps/herd/src/__tests__/sideBoard.test.tsx、apps/herd/src/__tests__/skillPicker.test.tsx 與 apps/herd/src/__tests__/terminalCard.test.tsx 寫失敗的測試，再照設計 D2 改 apps/herd/src/App.tsx、apps/herd/src/panelRules.ts 與 apps/herd/src/components/TerminalCard.tsx。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAQYXNGY0BNTQVBKKM0CMNBM -->

## 5. 收尾

- [ ] 5.1 排查同類位置：在 apps/herd/core/src 搜尋 `terminals_of(`、`project_of(`、`.folder()` 與 `copy_of(`，在 apps/herd/src 搜尋 `.folder`、`isListedProject` 與 `main.ended`，逐一標明離開資料夾的終端機走到那裡會怎樣、一併修正或不修的理由，寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「同類位置」。驗證：每一個命中都有結論，要修的都有測試 <!-- speclink-task:tsk_01MAQYXNGY6HD3HJ3MWB8K5WFE -->
- [ ] 5.2 銳角檢查：對從 hc 標籤讀回來的專案路徑、寫進別的 app 開的終端機的標籤、`parent` 的循環、背景執行緒的重試間隔套用 audit 清單，結論寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「銳角檢查的結論」。驗證：每一項都有結論，發現的問題已修正並有測試 <!-- speclink-task:tsk_01MAQYXNGY0V7H8NTXE6XTE0X9 -->
- [ ] 5.3 走一次真的流程與整體驗證：用測試版 app（另一個名稱與識別碼、另開的家目錄、隔離的 hc 核心）與拋棄式專案，開終端機、切到清單以外的資料夾、執行 agent、把那個資料夾加入清單、再由 agent 以 `hc run --bg` 開另一個，確認左欄、主區、右欄與三個標籤；在 1400×780 與 760×480 各截一次圖。驗證：每一步的結果寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「實測紀錄」；`cargo test -p speclink-herd-core`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAQYXNGYNH537P43MHGYA150 -->
- [ ] [M] 5.4 在自己的電腦試一次：安裝新版的 Speclink Herd，在 speclink 底下開終端機，切到清單以外的專案執行 Claude Code，再到 flockbell 看分類。驗證：畫面沒有消失，可以直接回答信任資料夾的詢問；flockbell 的 Speclink Herd 分頁列得出由 agent 再開的 agent，點下去會到那一個；從「加入專案」加入那個資料夾後，它移到新專案底下 <!-- speclink-task:tsk_01MAQYXNGYD4H78QYVW87Q6BXE -->
