## MODIFIED Requirements

### Requirement: 整批開工
<!-- BEFORE: 「全部開工」沒有 agent 的標誌 -->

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

### Requirement: 下一步送給正在做的 agent
<!-- BEFORE: 會送給誰或開新的寫在按鈕旁邊 -->

下一步 SHALL 送給正在做這個變更的 agent；沒有時 SHALL 開一個新的。

看板的卡片與路線圖上，會開新的時按鈕 SHALL 帶那一種 agent 的標誌，送給現有的時 SHALL NOT 帶標誌；會送給誰或開哪一種 SHALL 寫在按鈕的滑鼠提示與無障礙說明裡。按「開工」後選在哪裡做的按鈕 SHALL NOT 重複標誌與提示。

整頁詳情與終端機右邊的詳情上，能按的下一步旁邊 SHALL 寫出會送給誰或開新的；能按的「開工」SHALL 只帶那一種 agent 的標誌，旁邊與滑鼠提示都不寫；不能按時 SHALL 直接寫出原因。

下一步 SHALL NOT 送給沒有在做這個變更的 agent，即使它閒著。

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
