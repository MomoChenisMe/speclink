# herd-lead-agent Specification

## Purpose

從 Speclink Herd 開啟一個統籌者，讓它把專案剩下的變更都做到封存：按鈕什麼時候出現、那一句怎麼放進輸入框，以及統籌要用的技能怎麼加入、更新、還原與移除。邊界在於此 capability 不管統籌者開始之後怎麼做事，也不管用腳本安裝技能。

## Requirements

### Requirement: 從「變更」頁開始統籌

「變更」頁的標題列 SHALL 有「全部做到封存」，在搜尋框旁邊；看板、路線圖與手動驗收三種檢視 SHALL 都看得到。

專案有還沒封存的變更，或討論裡有還沒轉出的刀時，按鈕 SHALL 出現；都沒有時 SHALL NOT 出現。app 還沒讀完各專案裡有哪些 agent 時，SHALL NOT 出現「全部做到封存」，因為還不知道是不是已經有統籌者。

#### Scenario: 有變更還沒封存

- **WHEN** 專案有 3 個還沒封存的變更，使用者打開「變更」頁，再切換到路線圖與手動驗收
- **THEN** 三種檢視的標題列都有「全部做到封存」

#### Scenario: 只剩沒轉出的刀

- **WHEN** 專案的變更都封存了，討論 `export-plan` 還有 1 刀沒有轉出
- **THEN** 按鈕仍然出現

#### Scenario: 沒有事情可以統籌

- **WHEN** 專案沒有還沒封存的變更，也沒有還沒轉出的刀
- **THEN** 標題列沒有這顆按鈕

#### Scenario: 還沒讀完各專案的 agent

- **WHEN** 清單上有一個專案在斷線的網路磁碟上，使用者打開 app 後馬上進入有 3 個變更的 `acme-web`
- **THEN** 讀完之前沒有「全部做到封存」；讀完之後才出現


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 開好 Claude Code 並填好那一句

按下「全部做到封存」後，Speclink Herd SHALL 在專案的主資料夾開一個新的 Claude Code，主區換成它的終端機，並把下面這一句放進輸入框：

`/goal 用 herdr-speclink-lead 技能，把這個專案還沒封存的變更全部做到封存並提交，討論裡還沒轉出的刀也轉出做完。一律不推送。`

app SHALL NOT 替使用者送出。那一句放好後，焦點 SHALL 在終端機，使用者可以先改再按 Enter。

使用者按下之後、還沒開之前就換到別的畫面時，SHALL 照樣開，SHALL NOT 換掉他正在看的。

不論預設的 agent 是哪一種，SHALL 開 Claude Code，並用使用者替它選過的模型與思考程度。這個終端機一開始 SHALL 就標成統籌者（`speclink.skill=herdr-speclink-lead`），SHALL NOT 帶變更或討論的標籤。

#### Scenario: 按下按鈕

- **WHEN** 技能已經加入，使用者在 `acme-web` 按「全部做到封存」
- **THEN** 主區換成新的 Claude Code，輸入框裡有那一句，還沒有送出；使用者按 Enter 後它開始統籌

#### Scenario: 預設的是別種 agent

- **WHEN** 使用者預設的 agent 是 Codex，電腦也裝了 Claude Code
- **THEN** 按下後開的是 Claude Code

#### Scenario: 先改範圍

- **WHEN** 使用者把輸入框裡的「這個專案還沒封存的變更」改成「討論 export-plan 的變更」再按 Enter
- **THEN** 送出的是改過的那一句


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 等它準備好才填

app SHALL 在新開的 Claude Code 回報閒置，而且使用者正在看它的終端機時，才填入那一句，而且只填一次。

- 它還沒起來（登入用的 shell 還在載入）時，SHALL 繼續等
- 它在問是否信任資料夾，或在等使用者做別的決定時，SHALL 等使用者處理完
- 使用者換到別的畫面時，SHALL 等使用者回來
- 使用者正在對話框或別的輸入框裡時，SHALL 等他離開，SHALL NOT 搶走鍵盤焦點
- 使用者已經自己送出別的話時，SHALL NOT 再填
- 它結束了時，SHALL NOT 再填

#### Scenario: 先問是否信任資料夾

- **WHEN** 使用者第一次在 `acme-web` 用 Claude Code，按下後它先問是否信任這個資料夾，使用者想了 1 分鐘才同意
- **THEN** 同意之前沒有任何文字送進終端機；同意之後那一句出現在輸入框

#### Scenario: 等待時去看別的 agent

- **WHEN** 使用者按下後馬上點左欄的 `t9`，10 秒後再回到新開的 Claude Code
- **THEN** `t9` 沒有收到任何文字；回來之後那一句出現在新開的那一個

#### Scenario: 等待時打開搜尋

- **WHEN** 使用者按下後打開搜尋，打字的時候新開的 Claude Code 閒置了
- **THEN** 使用者繼續在搜尋裡打字，沒有被打斷；關掉搜尋之後，那一句才出現在輸入框


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 填不進去時可以複製

Claude Code 閒置、使用者也在看它，但 10 秒內都填不進去時，app SHALL 說明原因，並提供「複製那一句」。終端機 SHALL 留著。使用者在對話框或別的輸入框裡的時間 SHALL NOT 算在 10 秒裡。

#### Scenario: 終端機斷線

- **WHEN** 新開的 Claude Code 閒置之後，和 hc 的連線中斷超過 10 秒
- **THEN** 畫面說明沒有放進去的原因；按「複製那一句」後，剪貼簿裡是完整的一句


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 已經有統籌者時進入它

專案裡有標成統籌者的 agent 時，按鈕 SHALL 改成「進入統籌」，按下後 SHALL 進入它的終端機，SHALL NOT 開第二個。有好幾個時 SHALL 進入最早開的那一個。剛按「全部做到封存」開好的，還沒起來之前 SHALL 也算。

統籌者清掉標籤或關閉後，SHALL 照一般的條件決定按鈕要不要出現。

#### Scenario: 正在統籌

- **WHEN** `t12` 正在統籌 `acme-web`，使用者在看板按「進入統籌」
- **THEN** 主區換成 `t12` 的終端機，沒有多開 agent，也沒有文字放進它的輸入框

#### Scenario: 剛開好就再按一次

- **WHEN** 使用者按「全部做到封存」開好 `t18k` 之後，在 Claude Code 起來之前回到看板
- **THEN** 按鈕是「進入統籌」，按下後進入 `t18k`，沒有開出第二個

#### Scenario: 統籌者切到別的資料夾

- **WHEN** `t12` 正在統籌 `acme-web`，暫時切到清單以外的 `/work/playground`
- **THEN** `acme-web` 的按鈕仍是「進入統籌」

#### Scenario: 別的專案在統籌

- **WHEN** `t12` 正在統籌 `acme-web`，使用者打開 `docs-site` 的「變更」頁
- **THEN** 按鈕是「全部做到封存」

#### Scenario: 統籌完了又有新的變更

- **WHEN** `t12` 做完並清掉了自己的標籤，使用者之後寫了新的提案
- **THEN** 按鈕是「全部做到封存」，按下後開一個新的 Claude Code


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 不能開始時寫出原因

沒有安裝 Claude Code 時，按鈕 SHALL 停用，並在旁邊寫出原因。專案裡沒有 Claude Code 用的 Speclink 技能時，按下後 SHALL 說明要先安裝技能，並提供到「AI 工具」的按鈕，SHALL NOT 開 agent。

個人技能資料夾裡有 `herdr-speclink-lead`、但讀不到裡面的 `SKILL.md` 時，按下後 SHALL 說明原因與位置，SHALL NOT 開 agent。

正在開別的 agent 時，按鈕 SHALL 暫時不能按；按下之後才開始開別的，因此沒有開成時，SHALL 說明。

#### Scenario: 沒有安裝 Claude Code

- **WHEN** 電腦只裝了 Codex，專案有 2 個還沒封存的變更
- **THEN** 「全部做到封存」不能按，旁邊寫沒有安裝 Claude Code

#### Scenario: 專案只有 Codex 的技能

- **WHEN** 專案只替 Codex 裝了 Speclink 技能，使用者按下按鈕
- **THEN** 沒有開 agent；畫面說明專案裡沒有 Claude Code 用的 Speclink 技能，並可以直接去安裝

#### Scenario: 讀不到統籌用的技能

- **WHEN** `~/.claude/skills/herdr-speclink-lead` 裡沒有 `SKILL.md`，使用者按下按鈕
- **THEN** 沒有開 agent，也沒有問要不要加入；畫面說明讀不到技能的 `SKILL.md`，並寫出這個資料夾的位置


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 加入技能前先取得同意

個人技能資料夾裡沒有 `herdr-speclink-lead` 時，按下「全部做到封存」SHALL 先顯示它的完整內容與會寫入的位置。使用者按「加入並開始」後才 SHALL 寫入，再接著開 Claude Code。

位置是 Claude Code 個人設定資料夾裡的 `skills/herdr-speclink-lead`；使用者以 `CLAUDE_CONFIG_DIR` 換了設定資料夾時，SHALL 用換過的。

使用者按「先不要」時，SHALL NOT 寫入，也 SHALL NOT 開 agent；下次按下時 SHALL 再顯示一次。app SHALL NOT 在其他時候主動詢問。

寫入失敗時，SHALL 說明原因並留在同一個對話框，SHALL NOT 開 agent，也 SHALL NOT 留下只寫了一部分的技能。

#### Scenario: 第一次按

- **WHEN** 使用者第一次按「全部做到封存」，看過內容後按「加入並開始」
- **THEN** `~/.claude/skills/herdr-speclink-lead` 有完整的技能，接著開了 Claude Code 並填好那一句

#### Scenario: 先不要

- **WHEN** 使用者按「先不要」
- **THEN** 沒有寫入任何檔案，沒有開 agent，畫面仍是「變更」頁

#### Scenario: 資料夾不能寫入

- **WHEN** 個人技能資料夾是唯讀的，使用者按「加入並開始」
- **THEN** 對話框寫出原因，沒有開 agent，資料夾裡沒有多出不完整的技能


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 自動更新自己加入的技能

打開 app、第一次連上 hc 時，技能如果是 app 加入的、使用者沒有改過、而且比 app 帶的舊，app SHALL 換成新的，並通知更新了哪裡，通知裡 SHALL 可以看差異與還原。

下列情況 SHALL NOT 自動更新：

- 使用者改過技能的內容
- 技能不是 app 加入的，例如用腳本安裝的
- 技能比 app 帶的新
- 使用者還原過這一版
- 有統籌者正在做；下次打開 app 時再檢查
- 技能的資料夾是連結
- 設定檔讀不到，或這次打開時是壞的：不知道使用者以前怎麼選
- 只能猜 Claude Code 的設定資料夾在哪裡，例如登入用的 shell 沒有回答

app 加入過、之後用安裝腳本換成和 app 帶的相同的一版時，SHALL 仍然算是 app 加入的，之後照常自動更新。

換新的途中 app 被強制結束時，下次打開 SHALL 回到換新之前的內容，並和還原一樣，這一版 SHALL NOT 再自動換上。還原的途中被強制結束時，下次打開同一版的 app，換新前的內容 SHALL 還在，可以再還原一次。

上次中斷留下的，有統籌者正在做時 SHALL 照樣收拾。設定檔讀不到、這次打開時是壞的，或只能猜 Claude Code 的設定資料夾在哪裡時，SHALL NOT 收拾，等之後打開 app 時再做。還沒換好就中斷、技能的紀錄又已經不在設定檔裡時，移開的那一份 SHALL 留在原處，不刪也不放回去。

#### Scenario: 新版的 app

- **WHEN** 技能是 Speclink Herd 加入的第 1 版，使用者安裝了帶第 2 版的 app 並打開
- **THEN** 技能換成第 2 版，跳出通知寫出位置；按「還原」後回到第 1 版，之後重開 app 也不再換成第 2 版

#### Scenario: 使用者改過

- **WHEN** 使用者在 `SKILL.md` 加了一條自己的規則，之後打開帶新版的 app
- **THEN** 他加的規則還在，沒有跳出更新通知

#### Scenario: 用腳本安裝的

- **WHEN** 技能是用安裝腳本裝的舊版，使用者打開帶新版的 app
- **THEN** 技能沒有變；「全部做到封存」照常可以用，沒有再問要不要加入

#### Scenario: 用腳本換成同一版

- **WHEN** 技能是 app 加入的第 1 版，使用者重跑安裝腳本換成第 2 版，再依序打開帶第 2 版與第 3 版的 app
- **THEN** 帶第 2 版的 app 不必換；帶第 3 版的 app 自動換成第 3 版

#### Scenario: 換到一半被強制結束

- **WHEN** 技能從第 1 版換成第 2 版的途中電腦斷電，之後再打開 app
- **THEN** 技能是完整的第 1 版，沒有留下多的資料夾；設定裡可以自己換成新的

#### Scenario: 還原到一半被強制結束

- **WHEN** 使用者把改過的技能換成新的，之後按「還原」，途中電腦斷電，再打開 app
- **THEN** 技能是完整的新版，設定裡仍然可以還原，還原之後是使用者改過的內容


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 在設定管理統籌用的技能

設定的「Herdr 用法」SHALL 有「統籌用的技能」，寫出位置、目前的狀態與可以做的事：

| 狀態 | 可以做的 |
| --- | --- |
| 還沒有 | 加入 |
| 和 app 帶的相同 | 移除；有換新前的內容時，看差異與還原 |
| 比 app 帶的舊，由 app 加入 | 看差異、換成新的、移除 |
| 改過，或不是 app 加入的 | 看差異、換成新的、移除 |
| 比 app 帶的新 | 移除 |
| 資料夾是連結、是檔案、讀不到，或裡面有連結或不是文字的檔案 | 沒有；寫出原因 |

內容改過，或不是 app 加入的，「換成新的」與「移除」SHALL 先說明會失去什麼，使用者確認後才做；確認的是按下確認那時的內容。不必先問就直接做的，做之前內容又變了時，SHALL NOT 動它，並說明要再看一次。看差異 SHALL 依檔案列出舊的與新的。

移除之後還有檔案刪不掉時，SHALL 說明留在哪裡；下次打開 app 時，SHALL 和上次中斷留下的一起收拾。

沒有安裝 Claude Code 時，SHALL 寫出沒有安裝，SHALL NOT 提供加入。

#### Scenario: 移除

- **WHEN** 技能由 app 加入而且沒有改過，使用者在設定按「移除」
- **THEN** `herdr-speclink-lead` 資料夾不見了，其他技能都在，狀態是還沒有；之後按「全部做到封存」會再顯示內容並詢問

#### Scenario: 移除改過的技能

- **WHEN** 使用者改過技能，在設定按「移除」
- **THEN** 先說明會連同他改的部分一起移除，按下確認才移除

#### Scenario: 不是 app 加入的

- **WHEN** 技能是用安裝腳本裝的，內容和 app 帶的不同
- **THEN** 設定寫出它不是 Speclink Herd 加入的、不會自動更新，並可以看差異與換成新的


<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->

---
### Requirement: 看板清單不把工作交給統籌者

終端機右邊的看板清單 SHALL NOT 把「開工」、下一步或「⋯」裡的技能交給標成統籌者的 agent，不論它是不是閒著；SHALL 照看板的規則送給正在做的 agent，或開新的。

統籌者讀過某個變更的檔案、在它的 worktree 裡，或帶著它的標籤時，SHALL NOT 算成在做那個變更：看板的卡片、清單與路線圖都一樣。

這一條優先於「把工作交給旁邊閒著的 agent」。

#### Scenario: 統籌者旁邊的看板清單

- **WHEN** `t12` 標成統籌者、還閒著，使用者在它旁邊的清單按 `add-export-queue` 的「開工」
- **THEN** 開了一個新的 agent，`t12` 沒有收到任何文字，它的標籤沒有變

#### Scenario: 統籌者進了變更的 worktree

- **WHEN** `t12` 標成統籌者，為了檢查進了 `bulk-export` 的 worktree，剛做完一輪
- **THEN** `bulk-export` 的卡片沒有把 `t12` 列成在做它的 agent；按下一步時開新的 agent，`t12` 沒有收到任何文字

<!-- @trace
source: add-herd-lead-button
updated: 2026-12-26T13:38:52+08:00
-->