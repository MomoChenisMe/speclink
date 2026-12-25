## 1. 後端

- [x] 1.1 拖放來源的失敗測試：在 apps/herd/core/src/tests.rs 為設計 D2 寫測試：剛拖進來的資料夾可以加入、上一批的被拒、沒有拖過的被拒、四種圖片、副檔名是圖片但內容不是、超過 8 MB 時不讀檔、資料夾、檔案不見、終端機不在清單上。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAK2NRDS4X101CQW2X8W8RRB -->
- [x] 1.2 拖放來源：照設計 D2 擴充 apps/herd/core/src/lib.rs，記下最近一次拖進來的路徑，`add_project` 與存圖片都以它為準。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2NRDSTFJH8XMB2DQEZ2A4 -->
- [x] 1.3 放回來：先在 apps/herd/core/src/projects/tests.rs 為需求「移出清單後可以放回來」與設計 D4 的五種位置、資料夾已經不見、寫入失敗時清單不變寫失敗測試，再完成 apps/herd/core/src/projects.rs。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAK2NRDSDZR6BK5B77SGA5B8 -->
- [x] 1.4 command：照 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 `drop_image`、`restore_project`、`remove_project` 的新回應，並在放開的事件發生時把路徑交給 core。驗證：`cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAK2NRDSJ2RG3941B598GERZ -->

## 2. 畫面

- [x] 2.1 畫面的失敗測試：在 apps/herd/src/__tests__/dragAndDrop.test.tsx 為需求「把資料夾拖進左欄加入專案」「把圖片拖進終端機」的每個情境，以及設計 D1 的位置換算、經過時的標示、對話框開著時不接受、放到其他地方沒有反應寫測試；在 apps/herd/src/__tests__/projectColumn.test.tsx 為「放回來」寫測試，並加 jest-axe 檢查。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAK2NRDSHZTV9E4Q5XSKWBQD -->
- [x] 2.2 拖資料夾與放回來：照設計 D1、D4 完成 apps/herd/src/dropZone.ts，接上 apps/herd/src/App.tsx 與 apps/herd/src/components/ProjectColumn.tsx，更新 apps/herd/src/herdState.ts 與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 的資料夾與放回來測試通過 <!-- speclink-task:tsk_01MAK2NRDSMCQV7QVYQ35V0832 -->
- [x] 2.3 拖圖片：照設計 D3 在 apps/herd/src/terminal/session.ts 抽出貼上檔案路徑的部分，貼上圖片與拖圖片共用，再接上 apps/herd/src/components/TerminalCard.tsx 與 apps/herd/src/components/TerminalView.tsx。驗證：`npm test -w apps/herd` 全部通過，既有的貼上圖片測試沒有修改，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAK2NRDSFS3AAPAHRKXN51V0 -->

## 3. 收尾

- [x] 3.1 銳角檢查與整體驗證：對拖進來的路徑、讀檔的大小與種類、`restore_project` 的路徑與位置套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAK2NRDS383DB1PZQSSAWKCW -->
- [x] [M] 3.2 實際拖一次：把螢幕角落的截圖縮圖、Finder 裡的圖片各拖進 Claude Code，把兩個資料夾一起拖進左欄，再移出其中一個並放回來。驗證：agent 讀得到圖片，縮圖消失後也讀得到；專案回到原本的位置。2026-12-25 代測通過（使用者核可並授權操作螢幕）：用 main c1a9d033 打包的 app，設定指到暫存家目錄、連真的 hc，只操作測試用的 agent 與資料夾。Finder 的圖片變成 `[Image #1]`、沒有自動送出，agent 讀出圖上的「K7Q-52」與綠底；`screencapture -u` 叫出的縮圖變成 `[Image #2]`，縮圖消失後 agent 讀出圖裡的三個專案名稱；`acme-web`、`docs-site` 一起拖進左欄都加入，移出中間的 `acme-web` 再按「放回來」，順序不變。另外試過圖片拖到左欄、資料夾拖到終端機，都說明了原因。品質關卡的修正動到放回來與沒貼成的說明，2026-12-25 用含這些修正的打包版重測（隔離的 hc 核心、暫存的設定）：這次沒有人在場授權操作螢幕，所以沒有從 Finder 真的拖，由注入測試版的程式按選單、送和系統相同的拖放事件。連續移出 `acme-web`、`docs-site` 合成一則，按一次放回原本的位置；資料夾不見時照樣放回並標示找不到；清單檔寫不進去時說明原因，7 秒多之後再按一次就放回；沒貼成的說明再拖一次會換掉，關掉後只列新的；後端不收沒有真的拖進來的路徑。圖片真的貼進終端機、8 MB 上限、應用程式與兩次拖放重疊，由自動測試確認（`npm test -w apps/herd`、`cargo test -p speclink-herd-core` 通過） <!-- speclink-task:tsk_01MAK2NRDST8MC92D4Z2WZXYQ6 -->

## 4. 品質關卡發現的修正

- [x] 4.1 後端：先在 apps/herd/core/src/tests.rs 為需求「把資料夾拖進左欄加入專案」的情境「拖的是應用程式」（已經有 agent 在裡面工作的套件仍可加入）與設計「D5：移出再放回時，其他畫面要接得上」的分支標示寫失敗測試，再改 apps/herd/core/src/lib.rs、apps/herd/core/src/projects.rs 與 apps/herd/core/Cargo.toml；在 apps/herd/core/src/projects/tests.rs 測連續移出兩個、由後往前放回後順序不變。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過，Cargo.lock 沒有多出第三方套件 <!-- speclink-task:tsk_01MANVSTJ7FKXWXNFR6B11Y72S -->
- [x] 4.2 放回來：照設計 D4 把移出與放回搬到 apps/herd/src/removeProject.ts，由 apps/herd/src/components/ProjectColumn.tsx 使用、apps/herd/src/components/ProjectMenu.tsx 只通知要移出；照 D5 在 apps/herd/src/views/ProjectSettingsPage.tsx 與 apps/herd/src/projectSettings.ts 重新監看。先在 apps/herd/src/__tests__/projectColumn.test.tsx 為情境「連續移出兩個」「放不回去」、在 apps/herd/src/__tests__/projectSettings.test.tsx 為放回來之後的設定頁寫失敗測試。驗證：`npm test -w apps/herd` 通過 <!-- speclink-task:tsk_01MANVSTJ7QS8M7BFSS3C0Y4NV -->
- [x] 4.3 拖放的說明：照設計 D3 與 Implementation Contract 改 apps/herd/src/components/TerminalView.tsx、apps/herd/src/components/TerminalCard.tsx、apps/herd/src/App.tsx、apps/herd/src/dropZone.ts、apps/herd/src/herdState.ts、apps/herd/src/components/AddProjectDialog.tsx、apps/herd/src/terminal/paste.ts、apps/herd/src/terminal/session.ts 與 apps/herd/src/i18n/messages.ts：失敗用失敗的樣式、再拖一次時收起之前的說明、兩次沒貼成的合成一則、被下一次拖放取代的說明要再拖一次。先在 apps/herd/src/__tests__/dragAndDrop.test.tsx 寫失敗測試，並測對話框的遮罩與右欄；照新的行為更新設計「銳角檢查的結論」。驗證：`npm test -w apps/herd` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MANVSTJ7XYEBF44BEWYZ0J8Q -->
