# herd-start-work Specification

## Purpose

在 Speclink Herd 裡把工作交給 agent：從卡片開工、整批開工、跑建議的下一步、開始討論與寫提案，並自動貼上標籤、把進度交給 flockbell。邊界在於此 capability 不含看板本身的內容、沒有指定工作的 agent，也不含可以自由組合技能與對象的跳窗。

## Requirements

### Requirement: 從卡片開工

能開始做的變更，卡片上 SHALL 有「開工」。按下後 SHALL 開一個新的 agent 並交給它這個變更，主區 SHALL 停在看板。「開工」SHALL NOT 交給已經開著的 agent；終端機右邊的看板清單，與從清單打開的詳情，是唯一的例外，照「把工作交給旁邊閒著的 agent」。

下列任一情況 SHALL NOT 有「開工」：

- 前面的變更還沒封存
- 程式任務都做完了
- 來源的討論重新定案，文件還沒更新
- 已經有 agent 在做
- 變更的前置互相等待，排不出先後順序

按下後到左欄認得出那個 agent 之前，卡片 SHALL 停在「開工中」，不能再按。

按鈕上 SHALL 顯示會開的那一種 agent 的圖示：預設的 agent；它沒有 Speclink 技能時，是第一個已安裝而且有技能的。

#### Scenario: 沒有開 worktree 流程

- **WHEN** `acme-api` 沒有開 worktree 流程，使用者按 `improve-rate-limit` 的「開工」
- **THEN** 開了一個新的 agent 在主資料夾實作它，卡片多一列寫出編號與「實作」，主區仍是看板

#### Scenario: 開不起來

- **WHEN** 使用者按「開工」，但專案的資料夾已經不見
- **THEN** 卡片恢復原狀，畫面說明找不到資料夾，沒有多出 agent

#### Scenario: 連按兩次

- **WHEN** 使用者很快地按兩次「開工」
- **THEN** 只開了一個 agent

#### Scenario: 終端機開了但 agent 還沒起來

- **WHEN** 新的終端機已經出現在左欄，裡面的 agent 還在啟動
- **THEN** 卡片仍是「開工中」，認得出 agent 之後才換成它的那一列


<!-- @trace
source: add-herd-side-board
updated: 2026-12-26T07:05:31+08:00
-->

---
### Requirement: 開工前選擇在哪裡做

專案有開 worktree 流程、變更還沒有 worktree 時，按「開工」SHALL 先在卡片上顯示「用 worktree」「主資料夾」「取消」三個選項。使用者在設定選好其中一種時 SHALL 直接用它，它現在不能用時才問。其他情況 SHALL NOT 問：

| 情況 | 在哪裡做 |
| --- | --- |
| 變更已經有 worktree | 接續原本的 worktree |
| 變更已經有 worktree，專案後來關掉 worktree 流程 | 不能開工：「開工」停用，並寫出原因 |
| 變更沒有 worktree，專案沒有開 worktree 流程 | 主資料夾 |

#### Scenario: 選 worktree

- **WHEN** 使用者按「開工」，再選「用 worktree」
- **THEN** 新的 agent 建立 worktree 並在裡面實作，主資料夾的檔案不變

#### Scenario: 改變主意

- **WHEN** 使用者按「開工」，再按「取消」
- **THEN** 卡片恢復原狀，沒有開 agent

#### Scenario: 接續做到一半的

- **WHEN** `improve-search-ranking` 已經有 worktree，剩 3 項程式任務，原本的 agent 已經關掉
- **THEN** 按「開工」後直接開新的 agent 接續那個 worktree，沒有先問


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 主資料夾一次只做一個變更

有 agent 在主資料夾實作一個變更，而那個變更還有任務沒做完時，另一個變更的「主資料夾」SHALL 停用，並在旁邊直接寫出是哪個變更還沒做完。不用 worktree 的專案，「開工」SHALL 停用並寫出同樣的原因。

正在開、左欄還看不到的也算。那個 agent 關掉，或改做別的技能之後 SHALL NOT 再擋。

#### Scenario: 已經有人在做

- **WHEN** 主資料夾裡的 agent 正在實作 `improve-search-ranking`，使用者按 `add-export-queue` 的「開工」
- **THEN** 「主資料夾」不能按，旁邊寫出 `improve-search-ranking` 還沒做完；「用 worktree」可以按

#### Scenario: 做完之後

- **WHEN** `improve-search-ranking` 的任務都做完了，那個 agent 還開著
- **THEN** 「主資料夾」可以按

#### Scenario: 前一個還在開

- **WHEN** 沒有開 worktree 流程的專案，使用者按 `add-export-queue` 的「開工」，在它的 agent 出現之前再看 `add-export-storage`
- **THEN** `add-export-storage` 的「開工」不能按，寫出 `add-export-queue` 還沒做完


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 整批開工

現在能同時開工的變更有兩個以上時，「提案中」的標題 SHALL 有「全部開工」與數量，並帶會開的那一種 agent 的標誌；欄太窄、放不下標題時 SHALL 省略標誌。按下後 SHALL 每個變更各開一個 agent，一律用 worktree，而且前一個的 worktree 建好後才開下一個。

只包含最前面那一波能開工的變更；資料讀不出來的變更 SHALL NOT 影響其他的。專案沒有開 worktree 流程時 SHALL NOT 顯示。

進行到一半時專案移出清單，SHALL 停下來；再加回來時 SHALL NOT 自己接著開。

#### Scenario: 兩個一起開

- **WHEN** 提案中有 `add-export-queue`、`add-export-storage`，以及要等前兩個的 `add-export-page`，使用者按「全部開工 2」
- **THEN** 先開 `add-export-queue` 的 agent，它的 worktree 出現後再開 `add-export-storage`；`add-export-page` 沒有動

#### Scenario: 中途停下來

- **WHEN** 整批開三個，第二個的 agent 還沒建好 worktree 就結束了
- **THEN** 不再開第三個，畫面寫出 `add-export-storage` 沒有建好 worktree，以及第三個還沒開工

#### Scenario: 中途把專案移出清單

- **WHEN** 整批開三個，第一個還沒建好 worktree，使用者把專案移出清單，之後再加回來
- **THEN** 沒有再開第二個，畫面寫出後面兩個還沒開工

#### Scenario: 只剩一個

- **WHEN** 能開工的只有一個
- **THEN** 標題沒有「全部開工」，那張卡片仍有「開工」


<!-- @trace
source: restyle-herd-project-view
updated: 2026-12-26T01:42:58+08:00
-->

---
### Requirement: 卡片上的下一步

沒有「開工」可以按的變更，卡片 SHALL 有一顆建議的下一步，由變更的狀態決定，和 Herdr 面板相同：

| 變更的狀態 | 下一步 |
| --- | --- |
| 來源的討論重新定案，文件還沒更新 | 更新文件 |
| 還有程式任務，正在做它的 agent 停下來了 | 接著做 |
| 有 worktree，程式任務都做完 | 合併 |
| 沒有 worktree，程式任務都做完，還沒有兩個有效的章 | 品質關卡 |
| 沒有 worktree，兩個章都有效，任務都做完 | 封存並提交 |
| 沒有 worktree，兩個章都有效，只剩手動任務 | 接著做 |

接下來是實作，但前面的變更還沒封存，或排不出先後順序時，SHALL NOT 有這顆按鈕。

#### Scenario: 從合併做到封存

- **WHEN** `bulk-export` 在 worktree 裡做完所有任務，使用者依序按卡片上建議的按鈕，並在終端機回答 agent 的問題
- **THEN** 依序出現「合併」「品質關卡」「封存並提交」，最後變更已封存並提交，使用者沒有輸入任何指令

#### Scenario: 沒有開 worktree 流程的專案

- **WHEN** `acme-api` 的 `improve-rate-limit` 做完所有任務
- **THEN** 下一步是「品質關卡」，沒有出現「合併」


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 下一步送給正在做的 agent

下一步 SHALL 送給正在做這個變更的 agent；沒有時 SHALL 開一個新的。

看板的卡片與路線圖上，會開新的時按鈕 SHALL 帶那一種 agent 的標誌，送給現有的時 SHALL NOT 帶標誌；會送給誰或開哪一種 SHALL 寫在按鈕的滑鼠提示與無障礙說明裡。按「開工」後選在哪裡做的按鈕 SHALL NOT 重複標誌與提示。

整頁詳情與終端機右邊的詳情上，能按的下一步旁邊 SHALL 寫出會送給誰或開新的；能按的「開工」SHALL 只帶那一種 agent 的標誌，旁邊與滑鼠提示都不寫；不能按時 SHALL 直接寫出原因。終端機右邊的看板清單，與從清單打開的詳情，SHALL 在「開工」旁邊也寫出會送給誰或開新的。

下一步 SHALL NOT 送給沒有在做這個變更的 agent，即使它閒著；終端機右邊的看板清單，與從清單打開的詳情，是唯一的例外，照「把工作交給旁邊閒著的 agent」。

那個 agent 的工作資料夾在變更的 worktree 裡，而下一步是「合併」時，SHALL 開一個新的：合併要在主資料夾做。

那個 agent 在工作中、在等使用者、出錯停下來，或看不出它在做什麼時，卡片 SHALL NOT 顯示這顆按鈕。後兩種 SHALL 在卡片上寫出原因，不能只放在滑鼠提示裡。

#### Scenario: 看得出會不會開新的

- **WHEN** 沒有 agent 在做 `add-sso-login`，而 `t18k` 剛做完 `bulk-export`，兩張卡片的下一步都是「品質關卡」
- **THEN** `add-sso-login` 的按鈕帶 Claude Code 的標誌，滑鼠提示寫會開新的；`bulk-export` 的按鈕沒有標誌，滑鼠提示寫送給 `t18k`

#### Scenario: 原因仍寫在卡片上

- **WHEN** 專案不用 worktree，`t18k` 做 `bulk-export` 時出錯停下來，`t17p` 正在主資料夾做 `improve-search-ranking`
- **THEN** `bulk-export` 的卡片寫出 `t18k` 遇到錯誤，`add-export-queue` 的卡片寫出 `improve-search-ranking` 還沒做完，都不必移動滑鼠

#### Scenario: 旁邊有閒著的 agent

- **WHEN** `cleanup-api-errors` 沒有 agent 在做，同一個專案有一個閒置、沒有標籤的 `t21c`，使用者按「品質關卡」
- **THEN** 開了一個新的 agent，`t21c` 沒有收到任何文字

#### Scenario: 按下的瞬間它開始工作

- **WHEN** 使用者按「品質關卡」時，`t18k` 剛好開始做別的事
- **THEN** `t18k` 沒有收到指令，畫面說明它在忙

#### Scenario: agent 在 worktree 裡

- **WHEN** `t18k` 的工作資料夾在 `bulk-export` 的 worktree 裡，程式任務都做完了，使用者按「合併」
- **THEN** 開了一個新的 agent 在主資料夾合併，`t18k` 沒有收到指令

#### Scenario: agent 出錯停下來

- **WHEN** 正在做 `bulk-export` 的 `t18k` 遇到錯誤停下來
- **THEN** 卡片沒有下一步的按鈕，寫出 `t18k` 遇到錯誤，要進入終端機處理


<!-- @trace
source: add-herd-side-board
updated: 2026-12-26T07:05:31+08:00
-->

---
### Requirement: 其他技能放在卡片選單

卡片的「⋯」SHALL 列出這個變更現在能用的其他技能，規則和 Herdr 面板相同。不能送出時，那一項 SHALL 停用並寫出原因；排不出先後順序時的「實作」，與剛送出一步、那個 agent 還沒開始時的每一項也是。

#### Scenario: 只跑審查

- **WHEN** `add-sso-login` 的程式任務都做完，使用者從「⋯」選「審查」
- **THEN** 正在做它的 agent 開始審查，卡片寫出「審查」

#### Scenario: 被擋住的變更

- **WHEN** `add-export-page` 還在等前面的變更
- **THEN** 「⋯」裡的「實作」不能按，寫出在等哪些變更；「檢查文件」可以按

#### Scenario: 剛送出一步

- **WHEN** 使用者按「品質關卡」送給 `t18k`，它還沒開始，使用者打開「⋯」
- **THEN** 每一項都不能按，寫出剛送出、在等 `t18k` 開始


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 從看板開始討論

「討論」的標題 SHALL 有「＋」。按下後 SHALL 開一個新的 agent 並執行討論的技能，主區 SHALL 換成它的終端機，因為接下來要由使用者說明題目。

#### Scenario: 開始一場討論

- **WHEN** 使用者按「討論」標題的「＋」
- **THEN** 主區是新 agent 的終端機，它在問要討論什麼


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 從討論寫提案

已定案的討論，與保留在途、還有刀沒轉出的討論，卡片上 SHALL 有「寫提案」；狀態是討論中的 SHALL 有「繼續討論」。已轉出、還沒有結論的，「繼續討論」在「⋯」裡；收進欄底「已轉出」清單的沒有按鈕。兩者 SHALL 送給標記了這場討論的 agent，沒有時開新的；終端機右邊的看板清單，與從清單打開的詳情，是唯一的例外，照「把工作交給旁邊閒著的 agent」。那個 agent 在忙時 SHALL NOT 顯示按鈕。

#### Scenario: 當初的 agent 還開著

- **WHEN** `bulk-export-plan` 已定案，討論它的 `t20b` 還開著而且閒置，使用者按「寫提案」
- **THEN** `t20b` 開始寫提案，寫好的變更出現在「提案中」

#### Scenario: 當初的 agent 已經關掉

- **WHEN** 討論它的 agent 已經關掉，使用者按「寫提案」
- **THEN** 開了一個新的 agent 寫提案，主區停在看板

#### Scenario: 還有刀沒轉出

- **WHEN** `bulk-export-plan` 已經轉出一刀、保留在途，還有一刀沒轉出
- **THEN** 卡片上有「寫提案」


<!-- @trace
source: add-herd-side-board
updated: 2026-12-26T07:05:31+08:00
-->

---
### Requirement: 沒有技能時不送出

專案裡沒有那一種 agent 的 Speclink 技能時，開工與下一步 SHALL NOT 送出，並 SHALL 說明要替哪一種 agent 安裝技能、要執行什麼指令。

專案裡有技能，但 agent 工作的那個 worktree 裡沒有時（技能沒有提交進 git），同樣 SHALL NOT 送出，並 SHALL 說明要到那個 worktree 執行什麼指令。

#### Scenario: 專案只裝了 Claude Code 的技能

- **WHEN** 預設的 agent 是 Codex，`acme-web` 只有 Claude Code 的技能，使用者按「開工」
- **THEN** 沒有開 agent，畫面說明 `acme-web` 沒有 Codex 的 Speclink 技能，並附上可以複製的安裝指令

#### Scenario: worktree 裡沒有技能

- **WHEN** `acme-web` 的技能沒有提交進 git，`bulk-export` 的 worktree 裡沒有技能，使用者按要在那個 worktree 裡做的「審查」
- **THEN** 沒有送出，畫面說明 worktree 裡沒有技能，要到它的資料夾執行 `speclink update`


<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
### Requirement: 自動貼上工作的標籤

從看板開的 agent SHALL 在開啟時就帶上標籤：變更是 `speclink.change`，討論是 `speclink.discussion`，技能是 `speclink.skill`。送下一步成功後，那個 agent 的標籤 SHALL 換成新的技能與變更，並清掉它以前寫的 `speclink-herd.task`。

#### Scenario: 開工後馬上看得出來

- **WHEN** 使用者按 `bulk-export` 的「開工」
- **THEN** 新的 agent 一出現在左欄，名稱就是 `bulk-export`，滑鼠停在第二行上看得到「實作」

#### Scenario: 送出下一步

- **WHEN** 使用者按「品質關卡」，指令送給 `t18k`
- **THEN** 送出成功後 1 秒內，`t18k` 第二行的滑鼠提示與終端機卡上方的「實作」都換成「品質關卡」

#### Scenario: 交給做過別的工作的 agent

- **WHEN** 閒著的 `t21c` 標籤是 `speclink-herd.task=修登入頁的錯字`，回報的標題是「登入頁」，使用者從 Speclink Herd 交給它沒有指定變更或討論的「找改善點」
- **THEN** 送出成功後 1 秒內，`t21c` 的名稱從「修登入頁的錯字」換成「登入頁」，第二行是「找改善點」


<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 把進度交給 flockbell

清單上的專案裡，標記了變更的 agent SHALL 在 flockbell 顯示變更名稱、任務進度，以及卡片上那一顆下一步；要開新的 agent 才能做的那一步 SHALL NOT 放上去。任務數改變後，flockbell 的進度 SHALL 在 5 秒內跟著改變。離開專案資料夾的 agent 與算在討論上的 agent（`herd-app`）SHALL NOT 交出這三項，flockbell 只顯示它們的狀態。

Speclink Herd 結束或當掉後，進度與按鈕 SHALL 在一分鐘內從 flockbell 消失。

在 flockbell 按下一步時，指令由 flockbell 直接送出，所以 Speclink Herd 不換那個 agent 的標籤。

#### Scenario: 任務做到一半

- **WHEN** `bulk-export` 有 8 項任務，`t17p` 完成第 4 項
- **THEN** flockbell 上 `t17p` 的進度是 50%，名稱是 `bulk-export`

#### Scenario: 從 flockbell 按下一步

- **WHEN** `bulk-export` 在 worktree 裡做完，使用者在 flockbell 按「合併」
- **THEN** `t17p` 收到和在看板按相同的指令，開始合併

#### Scenario: hc 不支援共用文件

- **WHEN** 電腦上的 hc 沒有共用文件的功能
- **THEN** 看板、開工與下一步照常可用，flockbell 只顯示 agent 的狀態

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出
- **THEN** flockbell 上的 `t20b` 有狀態，沒有它最後寫的那個變更的名稱、進度與下一步

#### Scenario: 離開了專案的資料夾

- **WHEN** `acme-web` 的 `t17p` 在清單以外的 `/work/playground` 裡，標籤是 `speclink.change=bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** flockbell 上的 `t17p` 仍列在 Speclink Herd，有狀態，沒有 `acme-web` 那一個的進度與下一步


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 把工作交給旁邊閒著的 agent

在終端機右邊的看板清單，與從清單打開的詳情，「開工」、下一步與「⋯」裡的技能 SHALL 交給左邊的 agent，不開新的。下列條件 SHALL 全部成立：

- 沒有 agent 在做這個變更或討論，也沒有正在開的
- 左邊的 agent 閒著，而且這一種 agent 能用這個 Speclink 技能
- 它沒有算在別的變更上：工作資料夾不在別的變更的 worktree 裡，最後碰過的也不是別的變更
- 它不是代測手動任務的，也不是統籌者（見 `herd-lead-agent` 的「看板清單不把工作交給統籌者」）
- 它的工作資料夾就是這一步要做的地方

有一項不成立時 SHALL 照看板的規則：送給正在做的那個 agent，或開新的。按鈕旁邊 SHALL 寫出會送給誰，或會開新的。

按「開工」時 SHALL 照「開工前選擇在哪裡做」與「主資料夾一次只做一個變更」。送出成功後 SHALL 照「自動貼上工作的標籤」，右欄 SHALL 換成那一項。

從按下到標籤出現之前，這一項 SHALL 當成已經有人在做：看板、路線圖、別的 agent 旁邊的清單與技能跳窗都 SHALL NOT 再把它交出去，「主資料夾一次只做一個變更」也算它；按鈕停用，旁邊寫剛送出、在等哪一個 agent 開始。沒有送出，或送出後 5 秒仍沒有標籤時，SHALL 恢復成可以按。

#### Scenario: 剛開的 agent 直接開工

- **WHEN** `acme-web` 沒有人在做 `add-export-queue`，使用者按「＋」開了 `t21c`，在右欄按 `add-export-queue` 的「開工」，再選「用 worktree」
- **THEN** 沒有多開 agent；`t21c` 開始實作 `add-export-queue`，右欄換成它的任務

#### Scenario: 已經有人在做

- **WHEN** `t18k` 剛做完 `bulk-export` 而且閒著，使用者在 `t21c` 旁邊的清單按 `bulk-export` 的「品質關卡」
- **THEN** 按鈕旁邊寫送給 `t18k`；`t18k` 收到指令，`t21c` 沒有收到任何文字

#### Scenario: 旁邊的 agent 在忙

- **WHEN** 沒有標記的 `t21c` 正在回答使用者的問題，使用者在它旁邊的清單按 `add-export-queue` 的「開工」
- **THEN** 按鈕旁邊寫開新的 agent；按下後開了一個新的，`t21c` 沒有收到任何文字，主區仍是 `t21c`

#### Scenario: 要在別的資料夾做

- **WHEN** `cleanup-api-errors` 的 worktree 還沒合併、沒有人在做，`t21c` 開在主資料夾而且閒著，使用者打開「⋯」
- **THEN** 要在主資料夾做的「合併」寫送給 `t21c`，要在 worktree 裡做的「品質關卡」寫開新的 agent

#### Scenario: 接續別人的 worktree

- **WHEN** `improve-search-ranking` 已經有 worktree 而沒有人在做，`t21c` 開在主資料夾而且閒著，使用者按它的「開工」
- **THEN** 沒有再問要在哪裡做；`t21c` 接續原本的 worktree

#### Scenario: 按下的瞬間它開始工作

- **WHEN** 使用者按「開工」時，`t21c` 剛好開始做別的事
- **THEN** `t21c` 沒有收到指令，也沒有開新的 agent，畫面說明它在忙

#### Scenario: 送出的途中換到別的地方

- **WHEN** 使用者在 `t21c` 旁邊按 `add-export-queue` 的「開工」，指令還沒送進去，就換到同一個專案裡另一個沒有標記的 `t22d`，再到看板
- **THEN** 兩個地方的 `add-export-queue` 都不能按「開工」，寫著剛送出、等 `t21c` 開始；沒有多開 agent

#### Scenario: 寫提案

- **WHEN** `bulk-export-plan` 已定案，討論它的 agent 已經關掉，使用者在閒著的 `t21c` 旁邊按「寫提案」
- **THEN** `t21c` 開始寫提案，右欄換成 `bulk-export-plan`

##### Example: 工作交給誰

| 誰在做這個變更 | 旁邊的 `t21c` | 交給 |
| --- | --- | --- |
| 沒有人 | 閒置 | `t21c` |
| 沒有人 | 剛完成別的事，沒有標記 | `t21c` |
| 沒有人 | 工作中、在等使用者、出錯 | 新的 agent |
| 沒有人 | 自己加的 agent，沒有 Speclink 技能 | 新的 agent |
| 沒有人 | 工作資料夾在 `bulk-export` 的 worktree 裡 | 新的 agent |
| 沒有人 | 正在代測一項手動任務 | 新的 agent |
| 沒有人 | 標成統籌者，閒置 | 新的 agent |
| `t18k`，閒置 | 閒置 | `t18k` |
| `t18k`，工作中 | 閒置 | 沒有按鈕，等 `t18k` 停下來 |


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 旁邊的 agent 還在啟動時先等一下

左邊的 agent 剛開好、還看不出狀態時，會交給它的按鈕 SHALL 停用，並在旁邊寫出它正在啟動。看得出狀態之後 SHALL 馬上可以按。開好滿 3 秒仍看不出狀態時，SHALL 照看板的規則開新的 agent。

交給它時它的畫面還在啟動、什麼都還沒打進去的話，SHALL 自己再送，使用者 SHALL NOT 需要再按一次，指令 SHALL 只送進去一次。再送之前它已經開始做別的事時 SHALL NOT 再送，並說明它在忙。一直送不進去時 SHALL 說明原因，標記不變。

#### Scenario: 很快就想按

- **WHEN** `t21c` 開好 1 秒，還沒有回報狀態
- **THEN** 清單上的「開工」不能按，旁邊寫 `t21c` 正在啟動；它回報閒置之後就可以按，旁邊寫送給 `t21c`

#### Scenario: 一直看不出狀態

- **WHEN** `t21c` 開好滿 3 秒，仍然沒有回報狀態
- **THEN** 「開工」可以按，旁邊寫開新的 agent

#### Scenario: 說自己閒置，畫面還在動

- **WHEN** `t21c` 剛回報閒置，開場動畫還沒停，使用者按「開工」
- **THEN** 旁邊寫剛送出、等 `t21c` 開始；動畫停下來後 `t21c` 收到一次指令並開始做，沒有另外開 agent

<!-- @trace
source: add-herd-side-board
updated: 2026-12-26T07:05:31+08:00
-->