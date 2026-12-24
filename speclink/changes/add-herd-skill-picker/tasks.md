## 1. 規則與技能清單

- [x] 1.1 規則的失敗測試：在 apps/herd/src/__tests__/panelRules.test.ts 為設計 D1、D2 寫測試：每個技能都有中文名稱與說明、不能選的變更帶原因、一次好幾個的三種限制、`SKILL_FOLDERS` 和 apps/herd/core/src/skills.rs 的資料夾表相同。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAMDE3T4K51RTW08MB95GBYP -->
- [x] 1.2 掃技能的失敗測試：在 apps/herd/core/src/skills/tests.rs 寫測試：每種 agent 的專案與個人資料夾、外掛的安裝與啟用、專案範圍的外掛、不能手動執行的、讀不懂的檔案、連結、資料夾不存在、清單外的專案。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMDE3T417ATGX3TTYSPX5XP -->
- [x] 1.3 掃技能與 command：完成 apps/herd/core/src/skills.rs，擴充 apps/herd/src/panelRules.ts，並在 apps/herd/src-tauri/src/lib.rs 接上 `read_skills`。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd` 與 `npm test -w apps/herd` 的 panelRules 測試通過 <!-- speclink-task:tsk_01MAMDE3T4PZZ7QPSDT2H4K53H -->

## 2. 畫面

- [x] 2.1 技能與對象：先在 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「依用途分組的 Speclink 技能」「選擇交給哪個 agent」與設計 D4 寫失敗測試（五組、做法、不能選的原因、會送出的文字、忙碌的 agent、送出瞬間變忙、沒有技能、鍵盤操作、輸入法、jest-axe），再用設計 D5 列出的元件完成 apps/herd/src/skillPicker.ts 與 apps/herd/src/components/SkillPicker.tsx。驗證：`npm test -w apps/herd` 的 skillPicker 測試通過 <!-- speclink-task:tsk_01MAMDE3T43KMJ0199CAC6PNHF -->
- [x] 2.2 一次好幾個：先為需求「一次對好幾個變更執行」與設計 D3 寫失敗測試（各開一個、worktree 的等待、主資料夾只能一個、中途失敗、交給現有的只能一個），再接上送出。驗證：`npm test -w apps/herd` 的 skillPicker 與 startAll 測試通過 <!-- speclink-task:tsk_01MAMDE3T47CF5S45GMM0XXEJ9 -->
- [x] 2.3 三個入口：先為需求「從三個地方打開技能跳窗」寫失敗測試（帶進來的內容、⌘⇧N、關閉後的焦點），再接上 apps/herd/src/App.tsx、apps/herd/src/shortcuts.ts、apps/herd/src/views/BoardView.tsx、apps/herd/src/components/NextStep.tsx 與 apps/herd/src/components/StartAll.tsx。驗證：`npm test -w apps/herd` 的 skillPicker 測試通過 <!-- speclink-task:tsk_01MAMDE3T4VV6X9CJMAYR1QQ8W -->
- [x] 2.4 我的技能：先在 apps/herd/src/__tests__/mySkills.test.tsx 為需求「使用者自己的技能」寫失敗測試（分組、搜尋、換 agent、沒有技能、不貼標籤、沒有 Speclink 的專案），再完成 apps/herd/src/components/MySkills.tsx，文字放進 apps/herd/src/i18n/messages.ts；左欄讀同一份名稱，apps/herd/src/__tests__/projectColumn.test.tsx 為修改的需求「正在做的事優先取 Speclink 的標籤」補上新的七個。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMDE3T4HMPZW9BVQFXSP29A -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對送出的文字（技能名稱、變更名稱、補充的一句話）、掃描的範圍與外掛紀錄裡的路徑套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMDE3T43ABCR43557MWW3CJ -->
- [ ] [M] 3.2 和面板對照：在同一個專案打開 Speclink Herd 與 Herdr 面板的技能跳窗，比對技能、能選的變更與原因，再各跑一次：一個不常用的技能、一次兩個變更、一個自己的技能。驗證：兩邊的內容與限制相同；每個 agent 收到的文字和跳窗寫的一樣 <!-- speclink-task:tsk_01MAMDE3T4NZ8RGMDFW3N0ABKP -->
