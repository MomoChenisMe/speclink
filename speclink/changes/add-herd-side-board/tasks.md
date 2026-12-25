## 1. 共用的卡片

- [x] 1.1 卡片新欄位的失敗測試：在 packages/ui/src/__tests__/kanban.test.tsx 與 packages/ui/src/__tests__/discussionColumn.test.tsx 斷言給了 `nameActions` 時按鈕排在複製按鈕後面、按它不會打開卡片；給了 `opensFromName` 時名稱是按鈕，按 Enter 打開；兩個都沒有給時，結構和現在相同。驗證：`npm test -w packages/ui` 的新測試失敗，既有的測試通過 <!-- speclink-task:tsk_01MAPSC6R335H0BTKA5WFWXWYJ -->
- [x] 1.2 卡片新欄位：照設計 D2 的欄位表改 packages/ui/src/components/CardNameRow.tsx、packages/ui/src/components/ChangeCard.tsx 與 packages/ui/src/components/DiscussionColumn.tsx，並由 packages/ui/src/index.ts 匯出 `DiscussionCard` 與 `isCollapsedPromoted`。驗證：`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web` 通過，後兩者的測試沒有為此修改 <!-- speclink-task:tsk_01MAPSC6R34GX2XR93M8TN3162 -->

## 2. 工作交給誰

- [x] 2.1 規則的失敗測試：在 apps/herd/src/__tests__/panelRules.test.ts 為需求「把工作交給旁邊閒著的 agent」的對照表每一列、要在別的資料夾做、接續別人的 worktree，與需求「旁邊的 agent 還在啟動時先等一下」的兩個情境（開好 1 秒、滿 3 秒，加上開啟時間在未來）寫測試。驗證：`npm test -w apps/herd` 的新測試失敗，沒有給 `beside` 的既有測試不必修改就通過 <!-- speclink-task:tsk_01MAPSC6R3JN6S08734K4VK75K -->
- [x] 2.2 規則：照設計 D5 在 apps/herd/src/panelRules.ts 的 `workRules` 加可省略的 `beside`，開工、下一步、「⋯」與寫提案都用同一套判斷，不成立時一律維持開新的；套用 sharp-edges 檢查清單，確認傳錯或漏傳 `beside` 時不會送給別的 agent。驗證：`npm test -w apps/herd` 的 panelRules 測試通過 <!-- speclink-task:tsk_01MAPSC6R3BE4EPCE86XDR6A02 -->
- [x] 2.3 按鈕寫出送給誰：先在 apps/herd/src/__tests__/startWork.test.tsx 斷言「開工」的做法是送給現有的時可以按、沒有標誌、旁邊寫「送給 t21c」，選 worktree 還是主資料夾時也一樣，正在啟動時停用並寫出原因；再照設計 D6 改 apps/herd/src/components/StartWork.tsx、apps/herd/src/components/NextStep.tsx 與 apps/herd/src/i18n/messages.ts。看板上需求「從卡片開工」與「下一步送給正在做的 agent」的既有測試不必修改。驗證：`npm test -w apps/herd` 的 startWork、board、roadmap 測試通過 <!-- speclink-task:tsk_01MAPSC6R37T2DAAVTEDB97346 -->

## 3. 看板清單

- [x] 3.1 清單的失敗測試：新增 apps/herd/src/__tests__/sideBoard.test.tsx，為需求「看板清單依階段分組」「看板清單的分組可以收合」「看板清單的卡片寫出做到哪裡與誰在做」的情境寫測試，加上壞掉的儲存值（空字串、`abc`、`[]`、`{"ready":"x"}`）與儲存區丟出錯誤。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPSC6R3MWJ65BY2DCG3HGV4 -->
- [x] 3.2 清單：照設計 D2 與 D3 新增 apps/herd/src/sideBoard.ts 與 apps/herd/src/components/SideBoard.tsx；「⋯」裡的「退回提案中」和 apps/herd/src/views/BoardView.tsx 用同一份。驗證：`npm test -w apps/herd` 的 sideBoard 與 board 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPSC6R3F7RARZM22MXQFXKB -->
- [x] 3.3 接到右欄的失敗測試：在 apps/herd/src/__tests__/sideDetail.test.tsx 把需求「終端機旁邊顯示正在做的變更或討論」沒有標記時的斷言改成看板清單，並為標記出現與清掉、一般終端機、規格在團隊伺服器上的專案，以及需求「看板清單放大成完整的看板」的三個情境寫測試；斷言右欄換內容時終端機的輸入沒有中斷。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPSC6R38P4GK1449SHPX8TD -->
- [x] 3.4 接到右欄：照設計 D1 改 apps/herd/src/App.tsx、apps/herd/src/components/SideDetail.tsx、apps/herd/src/components/TerminalCard.tsx 與 apps/herd/src/i18n/messages.ts。驗證：`npm test -w apps/herd` 的 sideDetail、sideBoard、terminalCard、lookupPanel 測試通過 <!-- speclink-task:tsk_01MAPSC6R3PB2B4N1894FQKGEE -->
- [x] 3.5 打開一項：先在 apps/herd/src/__tests__/sideBoard.test.tsx 為需求「從看板清單打開一項」的情境寫測試，包含正在看的那一項被封存、回去後焦點在原本那張卡片的名稱、沒有人在做時最下面不寫左邊的 agent；再照設計 D4 改 apps/herd/src/detail.ts、apps/herd/src/components/SideDetail.tsx 與 apps/herd/src/components/WorkBar.tsx。驗證：`npm test -w apps/herd` 的 sideBoard、sideDetail、sendSelection 測試通過 <!-- speclink-task:tsk_01MAPSC6R32PPQBWPDQ4Q1DDHX -->
- [x] 3.6 放進輸入區與交出工作：先在 apps/herd/src/__tests__/sideBoard.test.tsx 為需求「把名稱放進旁邊 agent 的輸入區」的情境，以及從清單按「開工」後只呼叫一次 `send_work`、沒有開新的 agent、標籤出現後右欄換成那一項、斷線時按鈕停用寫測試；再照設計 D7 改 apps/herd/src/components/SideBoard.tsx。驗證：`npm test -w apps/herd` 的 sideBoard 測試通過 <!-- speclink-task:tsk_01MAPSC6R3ZP6ASEAZCXH9KX3J -->
- [x] 3.7 交給剛開好的 agent 時，hc 回答「還在啟動」就由後端再送，最多 3 次；其他的錯誤照舊只送一次。驗證：`cargo test -p speclink-herd-core` 有「第三次才送達」與「一直不行時說出 hc 的原因」的測試 <!-- speclink-task:tsk_01MAQE1H9Y43RF836KT708KD01 -->

## 4. 收尾

- [x] 4.1 真的 agent 上走一次：以隔離的核心與測試用的專案，按「＋」開一個 Claude Code，從右欄按「開工」選「用 worktree」，再開第二個，馬上按另一個變更的「開工」；記下開了幾個終端機、右欄何時出現與換內容、啟動畫面有沒有重複的段落，結論寫進 speclink/changes/add-herd-side-board/design.md 的「實測」一節。驗證：每次開工都沒有多開 agent，指令完整送到右欄左邊的那一個，標籤出現後 1 秒內右欄換成那一項 <!-- speclink-task:tsk_01MAPSC6R3JF4SV3GX73AR1V4S -->
- [x] 4.2 截圖檢查：以 1400×780 的視窗，亮色與深色各拍清單、打開一項、選 worktree 還是主資料夾、有 8 個提案中的變更四種畫面，和看板的卡片並排，把每一個不同的地方與處理方式寫進同一份 design.md 的「並排比對」一節。驗證：那一節寫出字型、顏色、間距與按鈕換行的結論，右欄寬 380px 時沒有被截掉的按鈕 <!-- speclink-task:tsk_01MAPSC6R34SZWBDNM1XDFSC4M -->
- [x] 4.3 整體驗證：agent 畫面與共用元件一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop`、`npm test -w apps/server-web`、`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPSC6R38238SVN42D4QHSV6 -->
- [x] [M] 4.4 在自己的電腦上開一次新的 agent：安裝後在有好幾個變更的專案按「＋」，看右欄的清單，點一項看內容再回來，然後把一個沒有人在做的變更交給它。驗證：不必離開終端機就知道有哪些工作、做到哪裡；按之前看得出會交給誰；按下後沒有多出別的 agent，右欄換成那個變更。實測（2026-12-26，合併後的 main 打包成另一個名稱的測試版，在背景開、連隔離的 hc 0.1.23 核心；沒有安裝到 /Applications，也沒有長時間使用）：拋棄式的專案有 6 個變更與 2 場討論，另一個 Claude Code 標記在做 `bulk-export`。按「＋」開 Claude Code 2.1.358，0.9 秒後右邊是看板清單，看得到每一項的階段、進度、在等誰與誰在做；1.7 秒後按鈕可以按，沒有人做的都寫「送給 t1h」，`bulk-export` 寫「送給 t1g」。點 `rate-limit-login` 看任務與規格再回來，終端機沒有換，清單停在原本的位置。按 `add-export-queue` 的「開工」選「用 worktree」，t1h 只收到一次指令，右欄在標記出現後 0.14 秒換成它；終端機從 1 個變 2 個，多的就是按「＋」開的那一個。另外清掉標記後 0.35 秒回到清單，名稱旁邊的按鈕把 `rate-limit-login` 放進輸入區、沒有送出。亮色與深色的截圖都用眼睛看過 <!-- speclink-task:tsk_01MAPSC6R3E6NC787SVE67WJK5 -->
