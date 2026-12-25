## MODIFIED Requirements

### Requirement: 從卡片開工
<!-- BEFORE: 不論從哪裡按，「開工」都不交給已經開著的 agent -->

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

### Requirement: 下一步送給正在做的 agent
<!-- BEFORE: 不論從哪裡按，下一步都不送給沒有在做這個變更的 agent -->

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

### Requirement: 從討論寫提案
<!-- BEFORE: 沒有 agent 標記這場討論時，不論從哪裡按都開新的 -->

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

## ADDED Requirements

### Requirement: 把工作交給旁邊閒著的 agent

在終端機右邊的看板清單，與從清單打開的詳情，「開工」、下一步與「⋯」裡的技能 SHALL 交給左邊的 agent，不開新的。下列條件 SHALL 全部成立：

- 沒有 agent 在做這個變更或討論，也沒有正在開的
- 左邊的 agent 閒著，而且這一種 agent 能用這個 Speclink 技能
- 它沒有算在別的變更上：工作資料夾不在別的變更的 worktree 裡，最後碰過的也不是別的變更
- 它不是代測手動任務的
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
| `t18k`，閒置 | 閒置 | `t18k` |
| `t18k`，工作中 | 閒置 | 沒有按鈕，等 `t18k` 停下來 |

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
