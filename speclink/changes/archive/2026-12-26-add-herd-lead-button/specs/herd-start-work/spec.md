## MODIFIED Requirements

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
