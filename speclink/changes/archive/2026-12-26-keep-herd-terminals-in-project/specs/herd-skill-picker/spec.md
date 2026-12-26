## MODIFIED Requirements

### Requirement: 把指令放到目前的 agent
<!-- BEFORE: 只有搭配變更的技能會看它的工作資料夾 -->

主區是 agent 時，跳窗 SHALL 有「放到輸入框」。按下後 SHALL 把會送出的那一行放進它的輸入區，不送出，並把焦點移到終端機，由使用者自己按 Enter。輸入區原本的字 SHALL 保留。

agent 正在工作、已完成或閒置時都 SHALL 可以放。它正在做的變更 SHALL 可以放給它自己，也包含它沒有標記、但資料夾在那個變更的 worktree 裡或最後碰過那個變更的。

下列情況 SHALL NOT 放進去，並寫出原因：

- 它在等使用者回答
- 終端機正在重新連線，或它已經結束
- 裡面的程式收到換行就會送出
- 上面選的種類和它不同
- 選了好幾個變更
- 它的工作資料夾不是那個變更所在的地方
- 它離開了專案的資料夾（`herd-app`），包括跳窗開著時換到別的專案，不論選的是哪一個技能
- 專案沒有那種 agent 的這個技能，或還沒讀到、讀不到專案有哪些技能

不能放時，「開新的 agent 並開工」SHALL 照自己的條件判斷，不受影響。跳窗 SHALL NOT 因為放不進去而關閉，選好的內容也 SHALL 留著。

主區不是 agent 時 SHALL NOT 出現「放到輸入框」。

#### Scenario: 補幾個字再送出

- **WHEN** 主區是正在做 `bulk-export` 的 `t17p`，使用者打開跳窗、選 `ingest`，再按「放到輸入框」
- **THEN** 跳窗關閉，`t17p` 的輸入區出現 `/speclink-ingest bulk-export`，還沒有送出；使用者可以直接接著打字

#### Scenario: 它在等使用者回答

- **WHEN** `t17p` 在等使用者選一個答案，使用者打開跳窗
- **THEN** 「放到輸入框」停用並寫出要先回答它，「開新的 agent 並開工」可以按

#### Scenario: 選了別種 agent

- **WHEN** 主區是 Claude Code 的 `t17p`，使用者在跳窗上方改選 Codex
- **THEN** 「放到輸入框」停用，寫出 `t17p` 是 Claude Code；改回來就可以放

#### Scenario: 程式分不出貼上的文字

- **WHEN** 終端機裡的程式把貼上的換行當成 Enter，使用者按「放到輸入框」
- **THEN** 終端機沒有收到任何內容，跳窗留著並寫出原因，選好的技能與變更都還在

#### Scenario: 跳窗開著時它結束了

- **WHEN** 跳窗開著，`t17p` 結束了
- **THEN** 「放到輸入框」停用並寫出原因，選好的內容還在，「開新的 agent 並開工」可以按

#### Scenario: 它沒有標記正在做的變更

- **WHEN** 主區的 `t17p` 正在 `bulk-export` 的 worktree 裡工作，身上沒有標記變更，使用者打開跳窗、選 `ingest`
- **THEN** `bulk-export` 已經勾好，「放到輸入框」可以按

#### Scenario: 它離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的 `t17p`，它在清單以外的 `/work/playground` 裡，使用者打開跳窗、選 `discuss`
- **THEN** 「放到輸入框」停用，寫出 `t17p` 不在這個專案的資料夾裡；「開新的 agent 並開工」可以按，開在 `acme-web`

#### Scenario: 跳窗開著時它換到別的專案

- **WHEN** 使用者在 `acme-web` 的跳窗選好 `ingest`，這時主區的 `t17p` 換到清單上的 `acme-api`
- **THEN** 「放到輸入框」停用，寫出 `t17p` 不在這個專案的資料夾裡，沒有說它已經結束；選好的內容還在，「開新的 agent 並開工」可以按
