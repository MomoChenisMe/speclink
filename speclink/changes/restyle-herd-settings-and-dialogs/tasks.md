## 1. 設定與專案設定

- [ ] 1.1 設定的失敗測試：在 apps/herd/src/__tests__/settings.test.tsx 為需求「從左欄下方打開設定」與需求「設定依分類分頁」的情境寫測試：左欄換成分類、沒有 agent 清單、返回與 Esc、搜尋列標籤與找不到、拖資料夾沒有作用、更新的圓點還在。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPFHMHF9AFNG9HB41Z9NF9D -->
- [ ] 1.2 設定：照設計 D1 新增 apps/herd/src/components/SettingsColumn.tsx，改 apps/herd/src/App.tsx、apps/herd/src/components/ProjectColumn.tsx、apps/herd/src/settingsCatalog.ts、apps/herd/src/views/SettingsView.tsx 與 apps/herd/src/i18n/messages.ts，移除「完成」。驗證：`npm test -w apps/herd` 的 settings、shortcuts、dragAndDrop 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPFHMHFXBGTTPN9XPF8J8WD -->
- [ ] 1.3 專案設定的失敗測試：在 apps/herd/src/__tests__/projectSettings.test.tsx 為需求「打開專案設定」的情境寫測試：上方那一列還在且「專案設定」是選取的、按其他頁離開並打開那一頁、有修改時先問、按 Esc 回到原本的終端機、設定檔讀不懂的專案。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPFHMHF4N6AFS3K1DTZE68Z -->
- [ ] 1.4 專案設定：照設計 D2 改 apps/herd/src/App.tsx、apps/herd/src/views/ProjectSettingsPage.tsx 與 apps/herd/src/components/ProjectBar.tsx，移除 apps/herd/src/components/ProjectHeader.tsx。驗證：`npm test -w apps/herd` 的 projectSettings 與 projectView 測試通過 <!-- speclink-task:tsk_01MAPFHMHFN15DEAMWHNQATS3A -->

## 2. 加入專案

- [ ] 2.1 Desktop 寫出最近開啟的路徑：先在 apps/desktop/src/__tests__/recents.test.ts、apps/desktop/src/__tests__/store.test.ts 與新的 apps/desktop/src-tauri/src/recent_projects.rs 裡為需求「最近開啟的本機專案給 Speclink Herd 讀」的五個情境寫失敗的測試，再照設計 D3 實作，接到 apps/desktop/src/store.ts、apps/desktop/src/recents.ts 與 apps/desktop/src-tauri/src/lib.rs。驗證：`npm test -w apps/desktop` 與 `cargo test -p speclink-desktop` 通過，`localStorage` 的格式不變 <!-- speclink-task:tsk_01MAPFHMHFK1SV7P46Z7YSZZBJ -->
- [ ] 2.2 Herd 合併兩種來源：先在 apps/herd/core/src/projects/tests.rs 為設計 D4 的合併規則每一條寫失敗的測試（同一個資料夾只列一次、worktree、已經在清單上、家目錄、不存在的資料夾、不是 git 專案、壞掉的檔案、版本不是 1、排序），再新增 apps/herd/core/src/desktop_projects.rs，改 apps/herd/core/src/projects.rs、apps/herd/core/src/lib.rs 與 apps/herd/src-tauri/src/lib.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAPFHMHF4FM35Z9EGPV5W8Y9 -->
- [ ] 2.3 加入專案的對話框：先在 apps/herd/src/__tests__/addProject.test.tsx 為需求「加入專案」的新情境寫失敗的測試（三種說明、有沒有 Speclink、按鈕寫出個數、沒有勾時停用、只有選資料夾），再改 apps/herd/src/components/AddProjectDialog.tsx 與 apps/herd/src/herdState.ts。驗證：`npm test -w apps/herd` 的 addProject 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPFHMHFQAQEFEY33CGK7BCP -->

## 3. 其他對話框

- [ ] 3.1 搜尋視窗：先在 apps/herd/src/__tests__/searchDialog.test.tsx 為需求「搜尋視窗寫出按鍵」的三個情境、在 packages/ui/src/__tests__/ui.test.tsx 為 `Kbd` 的 `keycap` 寫失敗的測試，再照設計 D5 改 apps/herd/src/components/SearchDialog.tsx、packages/ui/src/components/ui/kbd.tsx 與 apps/herd/src/views/settings/GeneralPage.tsx。驗證：`npm test -w apps/herd` 的 search、searchDialog、settings 測試與 `npm test -w packages/ui` 通過 <!-- speclink-task:tsk_01MAPFHMHFKNA1HE8NKBZF9JC7 -->
- [ ] 3.2 更新的提示卡：先在 apps/herd/src/__tests__/coreUpdates.test.tsx 為需求「有新版時右下角出現提示卡」的五個情境寫失敗的測試，並斷言出現時焦點不動、對話框開著時不出現、略過後一起收起，再照設計 D6 新增 apps/herd/src/components/CoreUpdateCard.tsx，接到 apps/herd/src/App.tsx 與 apps/herd/src/coreUpdate.ts。驗證：`npm test -w apps/herd` 的 coreUpdates 測試通過 <!-- speclink-task:tsk_01MAPFHMHFS3YPXZ57DS5BD0R7 -->
- [ ] 3.3 第一次開啟：先在 apps/herd/src/__tests__/guide.test.tsx 為需求「第一次寫入前先取得同意」的三個情境寫失敗的測試，再照設計 D7 改 apps/herd/src/components/GuideConsentDialog.tsx。驗證：`npm test -w apps/herd` 的 guide 測試通過，之後才裝的 agent 沒有再列一次找到了什麼 <!-- speclink-task:tsk_01MAPFHMHFNVP69DSMA2W2RNC9 -->

## 4. 收尾

- [ ] 4.1 並排比對：以 1400×780 的視窗截圖，和設計稿的「設定」「專案設定」「加入專案」「搜尋」「hc更新」「第一次開啟」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進 speclink/changes/restyle-herd-settings-and-dialogs/design.md 的「並排比對」一節。驗證：那一節寫出六個畫面的尺寸、顏色、圖示、間距的結論，「顯示語言」「終端機字型大小」「伺服器」列為這次不做 <!-- speclink-task:tsk_01MAPFHMHFD56J3T4ABBAMCP21 -->
- [ ] 4.2 整體驗證：六個畫面與兩個 app 一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web`、`cargo test -p speclink-herd-core`、`cargo test -p speclink-desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPFHMHF2FXD5G4277KQZF6M -->
- [ ] [M] 4.3 在自己的電腦上從 Desktop 加入一個專案：安裝新版的 Speclink Desktop 並打開一次，再打開 Speclink Herd 的「加入專案」。驗證：看得到在 Desktop 開過、現在沒有終端機的專案，勾選後加入左欄；設定、專案設定與搜尋的樣子和設計稿一致 <!-- speclink-task:tsk_01MAPFHMHFNNPFTB90XJ6ETNDQ -->
