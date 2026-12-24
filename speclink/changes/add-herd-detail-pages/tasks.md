## 1. 共用元件

- [x] 1.1 詳情頁新欄位的失敗測試：在 packages/ui/src/__tests__/changeDetailPage.test.tsx 與 packages/ui/src/__tests__/discussionDetailPage.test.tsx 為設計 D1 寫測試：`primaryAction` 出現在最右邊、`hideArchive` 時已就緒的按鈕與選單都沒有封存、都沒有給時和以前相同。驗證：`npm test -w packages/ui` 的新測試失敗 <!-- speclink-task:tsk_01MAMD0MDXA1NDTSN8150PN1HA -->
- [x] 1.2 詳情頁新欄位：照設計 D1 修改 packages/ui/src/components/ChangeDetailPage.tsx 與 packages/ui/src/components/DiscussionDetailPage.tsx。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01MAMD0MDX5B2NDDNQAY3B5XTW -->
- [x] 1.3 「開啟」選單搬家：照設計 D2 把選單與測試移到 packages/ui/src/components/DocumentActionsMenu.tsx 與 packages/ui/src/__tests__/documentActionsMenu.test.tsx，文字移到 packages/ui/src/i18n.tsx，並改 apps/desktop/src/App.tsx 的引用。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過，apps/desktop/src/components 裡沒有同名元件 <!-- speclink-task:tsk_01MAMD0MDX4CJ89RHQ5ZCR2H8B -->

## 2. 讀寫

- [x] 2.1 讀寫的失敗測試：在 apps/herd/core/src/detail/tests.rs 為設計 D3 寫測試：每一種讀取的欄位和 Desktop 相同、有 worktree 時是副本、勾選用穩定 ID 而且不影響別的行、全部已完成與重置、移動、前置成環時被拒、刪除已開工的被拒、清單外的專案與含路徑分隔的名稱被拒、文件位置查不到。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAMD0MDXS52YZPEZHF4QFM97 -->
- [x] 2.2 讀寫與 command：完成 apps/herd/core/src/detail.rs，照設計的 Implementation Contract 在 apps/herd/src-tauri/src/lib.rs 接上 command。驗證：`cargo test -p speclink-herd-core` 與 `cargo test -p speclink-herd` 通過 <!-- speclink-task:tsk_01MAMD0MDXTPJTWSG9TSMAB6N9 -->

## 3. 畫面

- [x] 3.1 進入與返回：先在 apps/herd/src/__tests__/detailPages.test.tsx 為需求「從看板與路線圖打開整頁詳情」「回到原本的地方」寫失敗測試（含 Esc 遇到對話框、從討論連回變更、左欄點別的就清空），再照設計 D4 修改 apps/herd/src/App.tsx 與 apps/herd/src/views/BoardView.tsx。驗證：`npm test -w apps/herd` 的 detailPages 測試通過 <!-- speclink-task:tsk_01MAMD0MDX8N9YCZBFXFN60KDD -->
- [x] 3.2 內容與動作：先為需求「詳情的內容照 Desktop」「在詳情裡開工與跑下一步」「詳情裡的其他動作」「用別的 app 打開文件」與設計 D5 寫失敗測試（已封存、已刪除、寫入失敗恢復、沒有封存鈕、被擋的說明），再用設計 D6 列出的元件完成 apps/herd/src/detail.ts、apps/herd/src/views/ChangePage.tsx 與 apps/herd/src/views/DiscussionPage.tsx，文字放進 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAMD0MDXGJDBBEK0GTDJTQRA -->
- [x] 3.3 接上路線圖：先在 apps/herd/src/__tests__/detailPages.test.tsx 與 apps/herd/src/__tests__/roadmap.test.tsx 寫測試（沒有 agent 的列與討論名稱打開詳情、左上角與 Esc 回到路線圖而且捲動位置不變、詳情開著時 ⌘F 不換看法、已封存時的按鈕寫路線圖、打開專案設定再回來是同一頁詳情），再照設計 D4 修改 apps/herd/src/views/RoadmapPage.tsx、apps/herd/src/views/DetailPage.tsx、apps/herd/src/components/DetailHeader.tsx 與 apps/herd/src/shortcuts.ts。驗證：`npm test -w apps/herd` 全部通過，輸出不含 `not wrapped in act` <!-- speclink-task:tsk_01MAN6RWX1EZQ9GP5349PXYWC7 -->

## 4. 收尾

- [x] 4.1 銳角檢查與整體驗證：對寫入與刪除的對象、打開文件的位置、文件內容的顯示（Markdown 裡的連結與 HTML）套用 audit 清單，逐項寫下結論。驗證：`cargo test -p speclink-herd-core`、`cargo test -p speclink-herd`、`npm test -w packages/ui`、`npm test -w apps/herd`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAMD0MDXH6MGGKB259Z58CYT -->
- [ ] [M] 4.2 和 Desktop 對照詳情：在兩個 app 打開同一個有 worktree 的變更與一場討論，逐頁比對，再從 Speclink Herd 的詳情開工一個變更。驗證：每一頁的內容與版面相同；「在 Finder 顯示」選到 worktree 裡的檔案；開工後右上角寫出 agent <!-- speclink-task:tsk_01MAMD0MDXWSB14J789S1H9RGX -->
