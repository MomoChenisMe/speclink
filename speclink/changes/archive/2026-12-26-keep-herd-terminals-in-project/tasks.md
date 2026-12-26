## 1. 歸屬

- [x] 1.1 歸屬的失敗測試：在 apps/herd/core/src/projects/tests.rs 為需求「終端機依工作資料夾歸到專案」的新情境與例子表「資料夾、標籤與開它的終端機」的每一列寫測試，再加上 `parent` 指成一圈、`parent` 不在清單裡、標籤的值不是清單上的路徑，以及移出專案後先送出的那一份不把離開資料夾的列交給外層的專案。驗證：`cargo test -p speclink-herd-core projects::` 的新測試失敗，既有的通過 <!-- speclink-task:tsk_01MAQYXNGY5RXAG38QA6KTBTQV -->
- [x] 1.2 歸屬：照設計 D1 改 apps/herd/core/src/projects.rs，資料夾優先，其次是標籤 `speclink-herd.project`，最後是開它的終端機；標籤只和清單上的路徑比對，不拿去讀檔案。驗證：`cargo test -p speclink-herd-core projects::` 通過 <!-- speclink-task:tsk_01MAQYXNGY6JZ35YRRBT85KWS2 -->
- [x] 1.3 離開資料夾的失敗測試：在 apps/herd/core/src/projects/tests.rs 斷言離開專案資料夾的列有 `"away": true`、`work` 每一項是 null、名稱與步驟不變，在 worktree 裡的沒有 `away` 這個欄位；在 apps/herd/core/src/flockbell/tests.rs 為需求「把進度交給 flockbell」的新情境寫測試。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGYTEX9QJYZJBD2V68C -->
- [x] 1.4 離開資料夾的列：照設計 D2 改 apps/herd/core/src/rows.rs 與 apps/herd/core/src/projects.rs。驗證：`cargo test -p speclink-herd-core` 通過，沒有離開的列 JSON 和原本相同 <!-- speclink-task:tsk_01MAQYXNGYM837K88B5AKSA0PZ -->

## 2. 標籤

- [x] 2.1 補標籤的失敗測試：新增 apps/herd/core/src/marks/tests.rs，為需求「補上專案與來源的標籤」的例子表每一列測純函式，再以假核心測每個情境：只送出不同的那幾個鍵、都對的時候不呼叫 `terminal.label`、還在讀檔時不呼叫、被拒絕後左欄不變而且到了間隔才再試。驗證：`cargo test -p speclink-herd-core marks::` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGY1GNFFHCMCTHNF218 -->
- [x] 2.2 補標籤：照設計 D3 新增 apps/herd/core/src/marks.rs，在 apps/herd/core/src/lib.rs 接上，並由 apps/herd/src-tauri/src/lib.rs 啟動背景執行緒。驗證：`cargo test -p speclink-herd-core marks::` 通過，`cargo check -p speclink-herd` 沒有錯誤 <!-- speclink-task:tsk_01MAQYXNGYFRS59GY9698XR9FV -->
- [x] 2.3 開啟與重新打開：先在 apps/herd/core/src/launch/tests.rs 與 apps/herd/core/src/reopen/tests.rs 為需求「開的 agent 帶上來源標籤」與「重新打開的 agent 回到原本的專案」寫失敗的測試（agent、自己加的 agent、一般終端機都帶 `speclink-herd.project`），再照設計 D4 改 apps/herd/core/src/launch.rs 與 apps/herd/core/src/reopen.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAQYXNGYYQGVBS8TCDM1T7FW -->

## 3. 送出與說明原因

- [x] 3.1 後端的失敗測試：在 apps/herd/core/src/work/tests.rs 為需求「離開專案資料夾的 agent 不算在做專案的工作」的情境「按下的瞬間它離開了」寫測試，斷言沒有呼叫 `terminal.send` 與 `terminal.label`，原因是 `work.away`；在 apps/herd/core/src/tests.rs 斷言狀態的 `unlisted` 只有不屬於任何專案的，每一筆有 `address` 與 `folder` 兩個字串，家目錄寫成 `~`。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGYZV3F2WKZJ7CCCBQE -->
- [x] 3.2 後端：照設計 D5 與 D6 改 apps/herd/core/src/work.rs、apps/herd/core/src/projects.rs 與 apps/herd/core/src/lib.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAQYXNGYCMQH2SYSS2B1KBM3 -->

## 4. 畫面

- [x] 4.1 畫面的失敗測試：在 apps/herd/src/__tests__/terminalCard.test.tsx 與 apps/herd/src/__tests__/projectColumn.test.tsx 為需求「終端機換專案時主區跟著它」的三個情境寫測試（換專案時呼叫 `scrollIntoView`，沒有換時不呼叫；終端機沒有重新掛載）；在 apps/herd/src/__tests__/newAgent.test.tsx 為「只有真的結束才說已經結束」的三個情境寫測試；在 apps/herd/src/__tests__/projectColumn.test.tsx 為「沒有進度可寫時照舊寫文字」的新情境寫測試。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAQYXNGY0V6TAXWGKM7FP2JD -->
- [x] 4.2 換專案與說明原因：照設計 D5、D7 與 D8 改 apps/herd/src/herdState.ts、apps/herd/src/App.tsx、apps/herd/src/launcher.ts、apps/herd/src/components/ProjectColumn.tsx 與 apps/herd/src/i18n/messages.ts，刪掉 `main.endedDesc`。驗證：`npm test -w apps/herd` 的 terminalCard、projectColumn、newAgent 測試通過 <!-- speclink-task:tsk_01MAQYXNGYSHA5E6XD10WREC28 -->
- [x] 4.3 不接工作：先為「終端機旁邊顯示正在做的變更或討論」「把指令放到目前的 agent」「從終端機卡換掉標記的變更」與「卡片寫出誰在做」的新情境在 apps/herd/src/__tests__/sideBoard.test.tsx、apps/herd/src/__tests__/skillPicker.test.tsx 與 apps/herd/src/__tests__/terminalCard.test.tsx 寫失敗的測試，再照設計 D2 改 apps/herd/src/App.tsx、apps/herd/src/panelRules.ts 與 apps/herd/src/components/TerminalCard.tsx。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MAQYXNGY0BNTQVBKKM0CMNBM -->

## 5. 收尾

- [x] 5.1 排查同類位置：在 apps/herd/core/src 搜尋 `terminals_of(`、`project_of(`、`.folder()` 與 `copy_of(`，在 apps/herd/src 搜尋 `.folder`、`isListedProject` 與 `main.ended`，逐一標明離開資料夾的終端機走到那裡會怎樣、一併修正或不修的理由，寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「同類位置」。驗證：每一個命中都有結論，要修的都有測試 <!-- speclink-task:tsk_01MAQYXNGY6HD3HJ3MWB8K5WFE -->
- [x] 5.2 銳角檢查：對從 hc 標籤讀回來的專案路徑、寫進別的 app 開的終端機的標籤、`parent` 的循環、背景執行緒的重試間隔套用 audit 清單，結論寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「銳角檢查的結論」。驗證：每一項都有結論，發現的問題已修正並有測試 <!-- speclink-task:tsk_01MAQYXNGY0V7H8NTXE6XTE0X9 -->
- [x] 5.3 走一次真的流程與整體驗證：用測試版 app（另一個名稱與識別碼、另開的家目錄、隔離的 hc 核心）與拋棄式專案，開終端機、切到清單以外的資料夾、執行 agent、把那個資料夾加入清單、再由 agent 以 `hc run --bg` 開另一個，確認左欄、主區、右欄與三個標籤；在 1400×780 與 760×480 各截一次圖。驗證：每一步的結果寫進 speclink/changes/keep-herd-terminals-in-project/design.md 的「實測紀錄」；`cargo test -p speclink-herd-core`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAQYXNGYNH537P43MHGYA150 -->
- [x] [M] 5.4 在自己的電腦試一次：安裝新版的 Speclink Herd，在 speclink 底下開終端機，切到清單以外的專案執行 Claude Code，再到 flockbell 看分類。驗證：畫面沒有消失，可以直接回答信任資料夾的詢問；flockbell 的 Speclink Herd 分頁列得出由 agent 再開的 agent，點下去會到那一個；從「加入專案」加入那個資料夾後，它移到新專案底下 <!-- speclink-task:tsk_01MAQYXNGYD4H78QYVW87Q6BXE -->
  - 測法（2026-12-26，main e26c062d，agent 代測，使用者已核可）：從合併後的主資料夾打包測試版 Herd（另一個名稱、識別碼與網址，家目錄與設定另開，隔離的 hc 核心 0.1.23），拋棄式專案加上使用者已信任的 `~/lead-skill-test/acme-web`，真的 Claude Code 2.1.358（Haiku）。視窗留在最底層。1400×780 與 760×480、亮色與深色的截圖都用眼睛看過
  - 畫面沒有消失：從 `acme-api` 的選單開終端機，切到清單以外的 `playground` 執行 Claude Code，停在「Trust this folder?」。那一列仍在 `acme-api` 底下、仍選著它，左欄與終端機卡寫「在等你允許」，問題完整看得到
  - 可以直接回答：同樣切到清單以外的 `acme-web`，讓 agent 停在「Do you want to proceed?」，在 app 的終端機按 Enter，它接著做完。信任資料夾那一題只看畫面，沒有按，因為信任要由使用者決定；兩題走同一條輸入路徑
  - flockbell 的分類：用 flockbell 0.1.1 自己讀取與分類的程式（原始碼副本，沒有改）讀隔離的核心，只有一個分頁「Speclink Herd」，列出那三個 agent，包含由 agent 以 `hc run --bg` 再開的 `t15`，網址是 `speclink-herd://agent/t15`
  - 點下去會到那一個：在測試版的程序裡照 macOS 開網址的方式送進同一個網址，主區從 `t5` 換成 `t15`
  - 加入那個資料夾後移過去：正在看 `t14` 時從「加入專案」加入 `acme-web`，它和它開的 `t15` 一起移到 `acme-web` 底下，專案標籤跟著改，主區是同一個終端機畫面，沒有拿掉過。這次有 10 個以上的終端機，760×480 的左欄放不下；它從可見範圍的下方捲到剛好看得見（捲了 113px）
  - 沒有做到的：沒有安裝到 `/Applications`，也沒有在平常的專案清單上長時間使用；沒有打開 flockbell 的視窗，所以分頁的樣子與真的用滑鼠點那一列沒有看到

## 6. 品質關卡第 1 輪的修正

- [x] 6.1 問不到目前的資料夾，與換到裡層的專案：先在 apps/herd/core/src/projects/tests.rs 為例子表「問不到目前的資料夾」的每一列、在標籤的測試裡為情境「執行需要管理者權限的程式」、在 apps/herd/core/src/work/tests.rs 為情境「按下的瞬間它換到裡層的專案」寫失敗的測試，再照設計 D1 與 D6 改 apps/herd/core/src/hc.rs、apps/herd/core/src/projects.rs 與 apps/herd/core/src/work.rs，讓歸屬與送出前的檢查共用取最長路徑的規則。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAR6JBRBTGJVA4ECECZTF4ZP -->
- [x] 6.2 還在執行的一律不說已經結束：先為「只有真的結束才說已經結束」的新情境、「跳窗開著時它換到別的專案」、「換專案時設定頁開著」在 apps/herd/src/__tests__ 的 newAgent、skillPicker 與 projectColumn，以及在 apps/herd/core/src/board/tests.rs 寫失敗的測試，再照設計 D5 與 D7 改 apps/herd/src/App.tsx、apps/herd/src/components/SkillPicker.tsx、apps/herd/src/components/ProjectColumn.tsx、apps/herd/src/i18n/messages.ts 與 apps/herd/core/src/board.rs。驗證：`cargo test -p speclink-herd-core board::` 與 `npm test -w apps/herd` 通過，和起點相比沒有新增的型別錯誤 <!-- speclink-task:tsk_01MAR6JBRBM5T6D338MNBAGQA1 -->
- [x] 6.3 用字與守門：補標籤的模組由 marks 改名成 labels（apps/herd/core/src/labels.rs 與 apps/herd/core/src/labels/tests.rs），主區與提示共用的說明改名成 apps/herd/src/notShown.ts；補上三條守門的測試：以正式的 10 秒間隔仍在 5 秒內補上標籤、離開資料夾的終端機在專案移出再放回來之後回到原處、重新打開時不抄關掉的那一個的專案標籤。驗證：`cargo test -p speclink-herd-core` 通過，故意改壞對應的程式時這三條會失敗 <!-- speclink-task:tsk_01MAR6JBRBN0Y9QHMG5E45CRJG -->
