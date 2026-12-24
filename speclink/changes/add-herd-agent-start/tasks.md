## 1. 開 agent

- [x] 1.1 開的參數與標籤的失敗測試：在 apps/herd/core/src/launch.rs 的測試模組，為需求「agent 使用和終端機相同的環境」「開的 agent 帶上來源標籤」與設計 D1、D2、D3、D4 寫測試：四種 agent 乘三類 shell 的 `argv`（含帶引號與換行的第一個指令）、一般終端機、自己加的指令、標籤內容、`herdr.space` 的選擇（最多、同數量、沒有）、Codex 一定有 `--no-daemon`。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAGT5C6DE66K7ACJC7VB7NPK -->
- [x] 1.2 開 agent：以當時的 `--help` 重新確認設計 D2 的表，完成 apps/herd/core/src/launch.rs 與 apps/herd/core/src/link.rs 的 `terminal.run`、`terminal.label` 呼叫，對假的 hc 伺服器測試順序與四種失敗。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6DD1QF6B4ZGDNWGFAV -->
- [x] 1.3 預設與自己加的 agent：先寫失敗測試再擴充 apps/herd/core/src/settings.rs（預設值、沒安裝時的替代會略過隱藏的、需求「把某種 agent 從選單拿掉」的隱藏與不能隱藏預設、空名稱與空指令被拒、舊的設定檔仍可讀）。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6DJHMD8MTVD7X5C0E3 -->
- [x] 1.4 網址：照設計 D5 先為網址解析寫失敗測試（正確的編號、其他主機、路徑跳脫、過長、空的），再在 apps/herd/src-tauri 加入 deep-link 與 single-instance、註冊 `speclink-herd`、發出 `open-agent` 事件。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAGT5C6DCXQ2JM2086D041W4 -->

## 2. 關閉與重新打開

- [x] 2.1 關閉：照設計 D6 先為需求「關閉 agent 前先確認它不忙」「一次關閉做完的 agent」寫失敗測試（每種狀態、子終端機的數量、帶 `herdr.space` 的不算、按下前狀態改變、`kill` 失敗、`rm` 失敗），再完成 apps/herd/core/src/close.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6DHWW2CW5TVK3DDTYB -->
- [x] 2.2 重新打開：照設計 D7 先為需求「重新打開剛關掉的 agent」寫失敗測試（知道編號、不知道編號、自己加的指令、一般終端機、Antigravity、資料夾不見、帶回哪些標籤），再完成實作。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6D3YD0KE5G861KKMD0 -->

## 3. 專案頁與啟用

- [x] 3.1 專案狀態與啟用：照設計 D9 先寫失敗測試（五種狀態、上層資料夾有 Speclink 時不算、啟用後的檔案和引擎 `init` 逐一相同、未知的工具名稱在寫入前被拒、「先不用」保存後舊格式仍可讀），再完成 apps/herd/core/src/enable.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6DY76G5N6408RV2ZYT -->
- [x] 3.2 格子的內容與傳話：照設計 D8 先寫失敗測試（取最後 6 行有文字的、`lines` 是 0、`terminal.send` 不帶 `force`、`blocked` 時回報而不重試、逾時 70 秒），再完成實作。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAGT5C6DEPT6MG0MMPFWWA5T -->
- [x] 3.3 command：照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 command 與事件。apps/herd/src-tauri/capabilities/default.json 不變：app 自己的 command 不需要權限，事件的權限已經有了，網址由 Rust 端接收。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAGT5C6D1EMYEDSR69MVTMTK -->

## 4. 畫面

- [x] 4.1 開與關的失敗測試：在 apps/herd/src/__tests__/newAgent.test.tsx 為需求「按「＋」開預設的 agent」「選擇要開哪一種」「自己加一種 agent」「把某種 agent 從選單拿掉」「每個專案只有一個選單」的情境，在 apps/herd/src/__tests__/closeAgent.test.tsx 為關閉（含左欄滑鼠移上去時的按鈕，設計 D12）、3 秒倒數、批次關閉與「重新打開」的情境寫測試，並加 jest-axe 檢查。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAGT5C6DG209CD0GCDXMTYND -->
- [x] 4.2 開與關的畫面：完成 apps/herd/src/components/NewAgentButton.tsx、apps/herd/src/components/CloseButton.tsx 與 apps/herd/src/views/settings/AgentPage.tsx，接上左欄的列、終端機卡，並照設計 D10 把現有的專案選單併進小箭頭的選單、更新 apps/herd/src/__tests__/projectColumn.test.tsx 的選單測試，在 apps/herd/src/settingsCatalog.ts 加入「Agent」。驗證：`npm test -w apps/herd` 的 newAgent、closeAgent 與 projectColumn 測試通過 <!-- speclink-task:tsk_01MAGT5C6DVNMX1Q7457AXF093 -->
- [x] 4.3 快捷鍵：先在 apps/herd/src/__tests__/shortcuts.test.tsx 為需求「用快捷鍵開啟與關閉」寫失敗測試（焦點在終端機與在別處、目前的專案怎麼決定、對話框開著、長按不重複、⌘W 的二次確認、主區是設定頁時不攔截、macOS 以外不啟用），再照設計 D11 完成 apps/herd/src/shortcuts.ts 並接上 apps/herd/src/App.tsx，選單項目右邊顯示對應的按鍵。驗證：`npm test -w apps/herd` 的 shortcuts 測試通過 <!-- speclink-task:tsk_01MAK2G63KYD1H8GVY9W07D33M -->
- [x] 4.4 專案頁的畫面：先在 apps/herd/src/__tests__/projectView.test.tsx 為需求「專案頁列出每個 agent」「不進入終端機就傳一句話」「沒有 Speclink 的專案可以先只開 agent」「在專案裡啟用 Speclink」的情境寫失敗測試（含每一格的名稱和左欄相同、格子上的關閉按鈕），再完成 apps/herd/src/views/ProjectView.tsx、apps/herd/src/components/AgentCard.tsx 與 apps/herd/src/views/EnableSpeclink.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAGT5C6DAVGCZRS1R1KTW8AA -->

## 5. 收尾

- [x] 5.1 銳角檢查與整體驗證：對 `argv` 的組成、網址、關閉的條件、啟用時的寫入位置、自己加的指令套用 audit 清單，逐項寫下結論；並確認測試沒有連使用者的 hc。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAGT5C6DJPS5B7HCFMC2XQJM -->
- [ ] [M] 5.2 開、關、重新打開四種 agent：各開一次、說一句話、關掉、重新打開，其中一次用 ⌘T 與 ⌘W，再從 flockbell 點回來。驗證：⌘W 只關 agent、視窗還在；Claude Code 與 Pi 直接回到原本的對話，Codex 出現清單，Antigravity 沒有「重新打開」；從 flockbell 能回到正確的 agent <!-- speclink-task:tsk_01MAGT5C6D8N36B28P7AZQM7T7 -->
- [ ] [M] 5.3 在一個沒有 Speclink 的專案試用：先選「先不用」開 agent 工作，再回來啟用並開一個討論。驗證：啟用前 `git status` 沒有多出檔案，啟用後討論正常開始 <!-- speclink-task:tsk_01MAGT5C6DS2ADP9S44A7TYKEY -->
