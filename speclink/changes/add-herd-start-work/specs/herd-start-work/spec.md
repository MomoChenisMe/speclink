## Purpose

在 Speclink Herd 裡把工作交給 agent：從卡片開工、整批開工、跑建議的下一步、開始討論與寫提案，並自動貼上標籤、把進度交給 flockbell。邊界在於此 capability 不含看板本身的內容、沒有指定工作的 agent，也不含可以自由組合技能與對象的跳窗。

## ADDED Requirements

### Requirement: 從卡片開工

能開始做的變更，卡片上 SHALL 有「開工」。按下後 SHALL 開一個新的 agent 並交給它這個變更，主區 SHALL 停在看板。「開工」SHALL NOT 交給已經開著的 agent。

下列任一情況 SHALL NOT 有「開工」：

- 前面的變更還沒封存
- 程式任務都做完了
- 來源的討論重新定案，文件還沒更新
- 已經有 agent 在做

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

### Requirement: 開工前選擇在哪裡做

專案有開 worktree 流程、變更還沒有 worktree 時，按「開工」SHALL 先在卡片上顯示「用 worktree」「主資料夾」「取消」三個選項。其他情況 SHALL NOT 問：

| 情況 | 在哪裡做 |
| --- | --- |
| 變更已經有 worktree | 接續原本的 worktree |
| 專案沒有開 worktree 流程 | 主資料夾 |

#### Scenario: 選 worktree

- **WHEN** 使用者按「開工」，再選「用 worktree」
- **THEN** 新的 agent 建立 worktree 並在裡面實作，主資料夾的檔案不變

#### Scenario: 改變主意

- **WHEN** 使用者按「開工」，再按「取消」
- **THEN** 卡片恢復原狀，沒有開 agent

#### Scenario: 接續做到一半的

- **WHEN** `improve-search-ranking` 已經有 worktree，剩 3 項程式任務，原本的 agent 已經關掉
- **THEN** 按「開工」後直接開新的 agent 接續那個 worktree，沒有先問

### Requirement: 主資料夾一次只做一個變更

主資料夾裡有變更還沒做完時，另一個變更的「主資料夾」SHALL 停用，並在旁邊直接寫出是哪個變更還沒做完。不用 worktree 的專案，「開工」SHALL 停用並寫出同樣的原因。

#### Scenario: 已經有人在做

- **WHEN** 主資料夾裡的 agent 正在實作 `improve-search-ranking`，使用者按 `add-export-queue` 的「開工」
- **THEN** 「主資料夾」不能按，旁邊寫出 `improve-search-ranking` 還沒做完；「用 worktree」可以按

#### Scenario: 做完之後

- **WHEN** `improve-search-ranking` 的任務都做完了，那個 agent 還開著
- **THEN** 「主資料夾」可以按

### Requirement: 整批開工

現在能同時開工的變更有兩個以上時，「提案中」的標題 SHALL 有「全部開工」與數量。按下後 SHALL 每個變更各開一個 agent，一律用 worktree，而且前一個的 worktree 建好後才開下一個。

只包含最前面那一波能開工的變更。專案沒有開 worktree 流程時 SHALL NOT 顯示。

#### Scenario: 兩個一起開

- **WHEN** 提案中有 `add-export-queue`、`add-export-storage`，以及要等前兩個的 `add-export-page`，使用者按「全部開工 2」
- **THEN** 先開 `add-export-queue` 的 agent，它的 worktree 出現後再開 `add-export-storage`；`add-export-page` 沒有動

#### Scenario: 中途停下來

- **WHEN** 整批開三個，第二個的 agent 還沒建好 worktree 就結束了
- **THEN** 不再開第三個，畫面寫出 `add-export-storage` 沒有建好 worktree，以及第三個還沒開工

#### Scenario: 只剩一個

- **WHEN** 能開工的只有一個
- **THEN** 標題沒有「全部開工」，那張卡片仍有「開工」

### Requirement: 卡片上的下一步

沒有「開工」可以按的變更，卡片 SHALL 有一顆建議的下一步，由變更的狀態決定，和 Herdr 面板相同：

| 變更的狀態 | 下一步 |
| --- | --- |
| 來源的討論重新定案，文件還沒更新 | 更新文件 |
| 還有程式任務，正在做它的 agent 停下來了 | 接著做 |
| 有 worktree，程式任務都做完 | 合併 |
| 沒有 worktree，程式任務都做完，還沒有兩個有效的章 | 品質關卡 |
| 沒有 worktree，兩個章都有效，任務都做完 | 封存並提交 |

#### Scenario: 從合併做到封存

- **WHEN** `bulk-export` 在 worktree 裡做完所有任務，使用者依序按卡片上建議的按鈕，並在終端機回答 agent 的問題
- **THEN** 依序出現「合併」「品質關卡」「封存並提交」，最後變更已封存並提交，使用者沒有輸入任何指令

#### Scenario: 沒有開 worktree 流程的專案

- **WHEN** `acme-api` 的 `improve-rate-limit` 做完所有任務
- **THEN** 下一步是「品質關卡」，沒有出現「合併」

### Requirement: 下一步送給正在做的 agent

下一步 SHALL 送給正在做這個變更的 agent；沒有時 SHALL 開一個新的，按鈕旁 SHALL 寫出會送給誰或開新的。SHALL NOT 送給沒有在做這個變更的 agent，即使它閒著。

那個 agent 在工作中或在等使用者時，卡片 SHALL NOT 顯示這顆按鈕。

#### Scenario: 旁邊有閒著的 agent

- **WHEN** `cleanup-api-errors` 沒有 agent 在做，同一個專案有一個閒置、沒有標籤的 `t21c`，使用者按「品質關卡」
- **THEN** 開了一個新的 agent，`t21c` 沒有收到任何文字

#### Scenario: 按下的瞬間它開始工作

- **WHEN** 使用者按「品質關卡」時，`t18k` 剛好開始做別的事
- **THEN** `t18k` 沒有收到指令，畫面說明它在忙

### Requirement: 其他技能放在卡片選單

卡片的「⋯」SHALL 列出這個變更現在能用的其他技能，規則和 Herdr 面板相同。不能送出時，那一項 SHALL 停用並寫出原因。

#### Scenario: 只跑審查

- **WHEN** `add-sso-login` 的程式任務都做完，使用者從「⋯」選「審查」
- **THEN** 正在做它的 agent 開始審查，卡片寫出「審查」

#### Scenario: 被擋住的變更

- **WHEN** `add-export-page` 還在等前面的變更
- **THEN** 「⋯」裡的「實作」不能按，寫出在等哪些變更；「檢查文件」可以按

### Requirement: 從看板開始討論

「討論」的標題 SHALL 有「＋」。按下後 SHALL 開一個新的 agent 並執行討論的技能，主區 SHALL 換成它的終端機，因為接下來要由使用者說明題目。

#### Scenario: 開始一場討論

- **WHEN** 使用者按「討論」標題的「＋」
- **THEN** 主區是新 agent 的終端機，它在問要討論什麼

### Requirement: 從討論寫提案

已定案或還有刀沒轉出的討論，卡片上 SHALL 有「寫提案」；還在討論中的 SHALL 有「繼續討論」。兩者 SHALL 送給標記了這場討論的 agent，沒有時開新的；那個 agent 在忙時 SHALL NOT 顯示按鈕。

#### Scenario: 當初的 agent 還開著

- **WHEN** `bulk-export-plan` 已定案，討論它的 `t20b` 還開著而且閒置，使用者按「寫提案」
- **THEN** `t20b` 開始寫提案，寫好的變更出現在「提案中」

#### Scenario: 當初的 agent 已經關掉

- **WHEN** 討論它的 agent 已經關掉，使用者按「寫提案」
- **THEN** 開了一個新的 agent 寫提案，主區停在看板

### Requirement: 沒有技能時不送出

專案裡沒有那一種 agent 的 Speclink 技能時，開工與下一步 SHALL NOT 送出，並 SHALL 說明要替哪一種 agent 安裝技能、要執行什麼指令。

#### Scenario: 專案只裝了 Claude Code 的技能

- **WHEN** 預設的 agent 是 Codex，`acme-web` 只有 Claude Code 的技能，使用者按「開工」
- **THEN** 沒有開 agent，畫面說明 `acme-web` 沒有 Codex 的 Speclink 技能，並附上可以複製的安裝指令

### Requirement: 自動貼上工作的標籤

從看板開的 agent SHALL 在開啟時就帶上標籤：變更是 `speclink.change`，討論是 `speclink.discussion`，技能是 `speclink.skill`。送下一步成功後，那個 agent 的標籤 SHALL 換成新的技能與變更。

#### Scenario: 開工後馬上看得出來

- **WHEN** 使用者按 `bulk-export` 的「開工」
- **THEN** 新的 agent 一出現在左欄，名稱就是 `bulk-export`，第二行是「實作」

#### Scenario: 送出下一步

- **WHEN** 使用者按「品質關卡」，指令送給 `t18k`
- **THEN** `t18k` 的第二行在 1 秒內從「實作」換成「品質關卡」

### Requirement: 把進度交給 flockbell

清單上的專案裡，標記了變更的 agent SHALL 在 flockbell 顯示變更名稱、任務進度，以及卡片上那一顆下一步。任務數改變後，flockbell 的進度 SHALL 在 5 秒內跟著改變。

Speclink Herd 結束或當掉後，進度與按鈕 SHALL 在一分鐘內從 flockbell 消失。

#### Scenario: 任務做到一半

- **WHEN** `bulk-export` 有 8 項任務，`t17p` 完成第 4 項
- **THEN** flockbell 上 `t17p` 的進度是 50%，名稱是 `bulk-export`

#### Scenario: 從 flockbell 按下一步

- **WHEN** `bulk-export` 在 worktree 裡做完，使用者在 flockbell 按「合併」
- **THEN** `t17p` 開始合併，和在看板按相同

#### Scenario: hc 不支援共用文件

- **WHEN** 電腦上的 hc 沒有共用文件的功能
- **THEN** 看板、開工與下一步照常可用，flockbell 只顯示 agent 的狀態
