## 1. 技能的檔案

- [x] 1.1 技能狀態的失敗測試：新增 apps/herd/core/src/lead_skill/tests.rs，以暫存資料夾為設計 D4 的六種狀態各寫一條測試，再加上：帶著的檔案清單和 integrations/herdr/skills/herdr-speclink-lead 一致、內容的雜湊與 `VERSION` 固定、`.DS_Store` 不算、`CLAUDE_CONFIG_DIR` 換了位置時紀錄不算數、舊的 settings.json 沒有 `leadSkill` 時讀得懂。驗證：`cargo test -p speclink-herd-core lead_skill::` 失敗 <!-- speclink-task:tsk_01MAPV5M3N4HBPTH2ZTX4CYW2Q -->
- [x] 1.2 技能狀態：照設計 D4 新增 apps/herd/core/src/lead_skill.rs，改 apps/herd/core/src/settings.rs 與 apps/herd/core/src/lib.rs。驗證：`cargo test -p speclink-herd-core lead_skill::` 通過 <!-- speclink-task:tsk_01MAPV5M3NA2MHXN1PQTZ1XEES -->
- [x] 1.3 寫入、更新與還原的失敗測試：在 apps/herd/core/src/lead_skill/tests.rs 為需求「加入技能前先取得同意」的情境「資料夾不能寫入」、需求「自動更新自己加入的技能」的三個情境與六個例外寫測試，並讓設計 D5 的每一步各失敗一次，斷言原本的資料夾不變、沒有留下暫存資料夾、其他技能不變。驗證：`cargo test -p speclink-herd-core lead_skill::` 的新測試失敗 <!-- speclink-task:tsk_01MAPV5M3NY3YVZG711Q6X91EF -->
- [x] 1.4 寫入、更新與還原：照設計 D5 完成 apps/herd/core/src/lead_skill.rs 的寫入、移除、還原、差異與啟動時的檢查，在 apps/herd/src-tauri/src/lib.rs 接上設計表列的五個命令與事件 `lead-skill-updated`。驗證：`cargo test -p speclink-herd-core lead_skill::` 通過，`cargo check -p speclink-herd` 沒有錯誤 <!-- speclink-task:tsk_01MAPV5M3NH94KZWT7VHCKD69X -->

## 2. 開統籌者

- [x] 2.1 標籤的失敗測試：在 apps/herd/core/src/work/tests.rs 與 apps/herd/core/src/launch/tests.rs 為設計 D2 寫測試：`lead` 成立時只有 `speclink.skill=herdr-speclink-lead`、沒有變更與討論、沒有名稱；專案沒有 Claude Code 的 Speclink 技能時回傳缺少技能；沒有 `lead` 的既有呼叫不變。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAPV5M3NB80CC4AQVTYA1XW8 -->
- [x] 2.2 標籤：照設計 D2 改 apps/herd/core/src/work.rs 與 apps/herd/core/src/launch.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAPV5M3N0FNVDAVBS7TFJ6MJ -->
- [x] 2.3 按鈕與填入的失敗測試：新增 apps/herd/src/__tests__/lead.test.tsx，為需求「從「變更」頁開始統籌」「開好 Claude Code 並填好那一句」「等它準備好才填」「填不進去時可以複製」「已經有統籌者時進入它」「不能開始時寫出原因」的每個情境寫測試；在 packages/ui/src/__tests__/kanban.test.tsx 測 `headerAction` 在搜尋框左邊，沒有給時結構不變。驗證：`npm test -w apps/herd` 與 `npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAPV5M3NS2320P0GA7ZWJ3SA -->
- [x] 2.4 按鈕：照設計 D1 新增 apps/herd/src/components/LeadButton.tsx 與 apps/herd/src/lead.ts 的 `leadButton`，改 packages/ui/src/components/KanbanBoard.tsx、apps/herd/src/views/BoardView.tsx、apps/herd/src/views/RoadmapPage.tsx、apps/herd/src/views/ManualChecksPage.tsx 與 apps/herd/src/i18n/messages.ts。驗證：lead 測試中按鈕的部分與 `npm test -w packages/ui`、`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAPV5M3NCVRYMTWPHWR8N145 -->
- [x] 2.5 填入：照設計 D3 完成 apps/herd/src/lead.ts 的 `useLead`，改 apps/herd/src/App.tsx、apps/herd/src/launcher.ts 與 apps/herd/src/agents.ts。驗證：`npm test -w apps/herd` 的 lead、newAgent、startWork 測試通過，後兩者不必修改 <!-- speclink-task:tsk_01MAPV5M3NKZWM3FWHHQAC1MVA -->
- [x] 2.6 名稱與看板清單：先在 apps/herd/src/__tests__/lead.test.tsx 為需求「正在做的事優先取 Speclink 的標籤」的情境「正在統籌的 agent」、在 apps/herd/src/__tests__/panelRules.test.ts 為需求「看板清單不把工作交給統籌者」寫失敗的測試，再改 apps/herd/src/i18n/messages.ts 與 apps/herd/src/panelRules.ts。驗證：`npm test -w apps/herd` 的 lead、panelRules 與 sideBoard 測試通過 <!-- speclink-task:tsk_01MAPV5M3NFZY9XYY1MVWXCSBP -->

## 3. 同意與設定

- [x] 3.1 對話框與設定的失敗測試：新增 apps/herd/src/__tests__/leadSkill.test.tsx，為需求「加入技能前先取得同意」的三個情境、需求「在設定管理統籌用的技能」的狀態表每一列與三個情境、更新的通知寫測試，並加 jest-axe。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPV5M3N9EGKEGERNRA4R3G1 -->
- [x] 3.2 對話框與設定：照設計 D6 新增 apps/herd/src/leadSkill.ts、apps/herd/src/components/LeadSkillDialog.tsx 與 apps/herd/src/components/LeadSkillCard.tsx，改 apps/herd/src/components/GuideDiffDialog.tsx、apps/herd/src/views/settings/GuidePage.tsx、apps/herd/src/settingsCatalog.ts、apps/herd/src/App.tsx 與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 的 leadSkill、guide、settings 測試通過，guide 的既有測試不必修改 <!-- speclink-task:tsk_01MAPV5M3NDJVWQPY2Z0X4WJGW -->

## 4. 收尾

- [x] 4.1 看過畫面：用自己打包的測試版（另一個名稱與識別碼、另開的家目錄、隔離的 hc 核心）與真的 Claude Code，在拋棄式專案按一次「全部做到封存」：先問要不要加入技能、信任資料夾的詢問、輸入框出現那一句而沒有送出、按鈕變成「進入統籌」。在 1400×780 與 760×480 各截三種檢視、對話框與設定頁，亮色與深色都看。驗證：把每一步的結果與看到的落差寫進 speclink/changes/add-herd-lead-button/design.md 的「實測紀錄」，標題列在最窄的視窗沒有重疊或被切掉 <!-- speclink-task:tsk_01MAPV5M3NJ55H24JNHQDYVVBP -->
- [x] 4.2 說明：integrations/herdr/README.md 與 integrations/herdr/README.en.md 在 `herdr-speclink-lead` 的段落寫明從 Speclink Herd 也可以開始、技能由 app 加入時會自動更新、用腳本裝的不會，以及改了技能內容要把 apps/herd/core/src/lead_skill.rs 的版本號加一。驗證：人工逐段比對，兩份內容對得上 <!-- speclink-task:tsk_01MAPV5M3N6EZPY7F8WWCC0NPQ -->
- [x] 4.3 銳角檢查與整體驗證：對寫入與刪除的路徑（連結、`CLAUDE_CONFIG_DIR` 是相對路徑或不存在）、放進終端機的文字、設定檔裡讀回來的備份內容與檔名套用 audit 清單，結論寫進 speclink/changes/add-herd-lead-button/design.md 的「銳角檢查的結論」。驗證：`cargo test -p speclink-herd-core`、`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPV5M3NDEH4W51K1GGSPVJA -->
- [x] [M] 4.4 在自己的專案按一次：安裝新版的 Speclink Herd，打開一個還有變更沒封存的專案，按「全部做到封存」。驗證：看得懂要加入什麼、寫到哪裡；輸入框的那一句可以先改再送出；開始後左欄看得出誰在統籌、誰在做哪個變更；全部做完後按鈕變回「全部做到封存」或不見。代測結果（2026-12-26，合併後的 f721a060，自己打包的測試版、假的家目錄、隔離的 hc 核心）：對話框寫出用途、位置與 8 個檔案的全文，按「加入並開始」後 8 個檔案寫進假的家目錄；真的 Claude Code（Haiku）的輸入框 0.5 秒後出現那一句，在後面加字再按 Enter，送出的是改過的那一句，它接著讀技能，這時停掉；左欄用假的 agent 貼上技能會貼的標籤來看，第二行是「統籌」，底下兩列寫出各自的變更與進度，亮色與深色都看過；清掉統籌的標籤後，還有變更的專案變回「全部做到封存」，沒有變更的專案按鈕不見。不同之處：用的是拋棄式專案與測試版，沒有安裝到使用者的電腦，也沒有讓真的統籌者整批做到封存 <!-- speclink-task:tsk_01MAPV5M3NYEA6F3YPXD8MJHRT -->
