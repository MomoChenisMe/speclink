## 1. 段落的規則

- [ ] 1.1 狀態與改寫的失敗測試：在 apps/herd/core/src/guide.rs 的測試模組，為需求「只動成對標記中間的文字」「不覆蓋不該動的段落」與設計 D1、D3 寫測試：六種狀態、寫入／換新／移除三種動作、標記外逐位元組不變（LF、CRLF、沒有結尾換行、空檔案）、少一半或重複的標記、讀不出版本、雜湊不符算改過。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAGT0KVBXHR32GJQ5Z7TQ1X4 -->
- [ ] 1.2 內容與版本把關：照設計 D2 建立 apps/herd/core/assets/herdr-guide.zh-TW.md，逐條對照當時的 `hc --skill` 與 `hc run --help`；先寫測試固定版本號與雜湊、檢查需求「內容教 agent 怎麼在 Herdr 裡工作」列的每一項都在、總行數不超過 20，並確認 speclink-core 的 `strip_legacy_marker` 不動 `SPECLINK-HERD` 段落。驗證：`cargo test -p speclink-herd-core` 的內容測試通過 <!-- speclink-task:tsk_01MAGT0KVB08NDH5QCK8M05638 -->
- [ ] 1.3 狀態與改寫：完成 apps/herd/core/src/guide.rs 的純函式。驗證：`cargo test -p speclink-herd-core` 通過 1.1 的測試 <!-- speclink-task:tsk_01MAGT0KVBFQNRTMYKYK6MMZBT -->
- [ ] 1.4 設定檔：照設計 D5 先寫失敗測試再完成 apps/herd/core/src/settings.rs（預設值、保存、壞掉時備份並回報、寫入失敗時維持原樣）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT0KVB17TBG03ABN354V1F -->
- [ ] 1.5 找 agent：照設計 D6 先以假的 shell 腳本寫失敗測試（正常、印出雜訊、逾時、失敗後改用備用清單、`CLAUDE_CONFIG_DIR` 與 `CODEX_HOME`），再完成 apps/herd/core/src/agents.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT0KVB5K195JCFR3YM22NP -->
- [ ] 1.6 讀寫檔案與啟動檢查：照設計 D3 的決策表與 D4，先為需求「寫到各 agent 的個人規則檔」「有新內容時自動更新並通知」「每種 agent 各有開關」在暫存家目錄寫失敗測試（決策表每一列、連結仍是連結、權限不變、改名前內容被改過、還原後略過該版本、使用者自己刪掉整段後不寫回、關掉時刪除 app 建立的空檔、設定檔壞掉時不寫入），再完成實作。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT0KVBE0EZS86VCBXYJXH0 -->

## 2. 畫面

- [ ] 2.1 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 command 與 `guide-updated` 事件，檔案存取在背景執行緒。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAGT0KVBJ9470JZ0TA2HKJE9 -->
- [ ] 2.2 畫面的失敗測試：在 apps/herd/src/__tests__/guide.test.tsx 為需求「第一次寫入前先取得同意」的三個情境、更新通知的「看差異」與「還原」、改過時的兩個選擇、關掉改過的段落要先確認寫測試；在 apps/herd/src/__tests__/settings.test.tsx 為「從左欄下方打開設定」「設定依分類分頁」「選擇外觀」「關於頁顯示版本與來源」的情境寫測試，並加 jest-axe 檢查。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAGT0KVB88KSGCJ1M6C7QWCW -->
- [ ] 2.3 設定頁：照設計 D7 完成 apps/herd/src/settingsCatalog.ts、apps/herd/src/views/SettingsView.tsx 與「一般」「關於」兩頁，在 apps/herd/src/components/ProjectColumn.tsx 下方加入口，外觀在畫面出現前套用（apps/herd/src/main.tsx）。驗證：`npm test -w apps/herd` 的 settings 測試通過 <!-- speclink-task:tsk_01MAGT0KVBVJST91P9GB1AXA1D -->
- [ ] 2.4 詢問、通知與「Herdr 用法」頁：完成 apps/herd/src/components/GuideConsentDialog.tsx、apps/herd/src/components/GuideDiffDialog.tsx 與 apps/herd/src/views/settings/GuidePage.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAGT0KVBTZGV7JDCKDRCNKWZ -->

## 3. 收尾

- [ ] 3.1 銳角檢查與整體驗證：對寫入家目錄的路徑、連結、權限、登入 shell 的輸出、壞掉的設定檔套用 audit 清單，逐項寫下結論；並確認測試沒有讀寫真正的家目錄。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAGT0KVB4N6QC1RJGV2737PN -->
- [ ] [M] 3.2 在自己的電腦上同意寫入：看過對話框的內容後按「寫入」，打開 `~/.claude/CLAUDE.md` 確認，再關掉、打開 Codex 的開關各一次。驗證：檔案內容和對話框相同，Codex 原本的規則不變 <!-- speclink-task:tsk_01MAGT0KVBH69EBC6DSYKGHRNN -->
- [ ] [M] 3.3 確認 agent 會照做：在 Herdr 的終端機新開一個 Claude Code，請它改做另一個變更。驗證：它回覆完成時，左欄那一列已經是新的變更名稱 <!-- speclink-task:tsk_01MAGT0KVBNHCWWYZWWBVCPGRR -->
