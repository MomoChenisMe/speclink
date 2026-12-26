# herd-agent-lifecycle Specification

## Purpose

在 Speclink Herd 裡開啟、關閉與重新打開 agent 和終端機：怎麼選要開哪一種、開在哪裡、帶上哪些標籤，以及關閉時怎麼避免誤關正在工作的 agent。邊界在於此 capability 不含已經開著的終端機的輸入輸出（見 `herd-terminal`），也不含從變更卡片派工。

## Requirements

### Requirement: 按「＋」開預設的 agent

左欄的每個專案 SHALL 有自己的「＋」。按下後 SHALL 在那個專案的主資料夾開預設的 agent，主區換成它的終端機並取得鍵盤焦點。

預設的 agent SHALL 是 Claude Code，直到使用者另外選擇。預設的 agent 沒有安裝時，SHALL 開清單上第一個已安裝的。

不論從「＋」、選單、快捷鍵或「重新打開」開，開了 3 秒後還沒有出現在左欄，或 3 秒內以錯誤結束時，畫面 SHALL 說明沒有開起來。出現過之後，使用者關掉的、自己正常結束的，或仍在執行、只是專案移出清單的，SHALL NOT 這樣說明；hc 停了而看不出來時也一樣。

#### Scenario: 開新的 agent

- **WHEN** 使用者在 `acme-web` 按「＋」，預設是 Claude Code
- **THEN** 左欄的 `acme-web` 多一列新的 agent，主區是它的終端機，使用者可以直接打字

#### Scenario: 沒有安裝任何 agent

- **WHEN** 電腦上沒有任何支援的 agent，使用者按「＋」
- **THEN** 畫面列出支援的四種 agent 與安裝說明的連結，仍可以開一般終端機

#### Scenario: 開不起來

- **WHEN** 專案的資料夾已經不見，使用者按「＋」
- **THEN** 畫面說明找不到資料夾，左欄沒有多出一列

#### Scenario: 一開就結束

- **WHEN** 使用者自己加的 agent 指令打錯字，從選單選它
- **THEN** 不論左欄有沒有短暫出現過它，3 秒後畫面都說明沒有開起來，並請使用者開一個終端機執行看看；之後可以再開別的

#### Scenario: 一開就結束，同時又開了另一個

- **WHEN** 使用者選了指令打錯字的 agent，左欄短暫出現它，接著馬上再開 Claude Code
- **THEN** 畫面仍說明有一個沒有開起來，Claude Code 照常開啟並選取

#### Scenario: 開了馬上把專案移出清單

- **WHEN** 使用者按「＋」開了 agent，左欄出現它之後，3 秒內把這個專案移出清單
- **THEN** agent 仍在執行，畫面沒有說沒有開起來


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 選擇要開哪一種

「＋」旁的小箭頭 SHALL 列出已安裝而且沒有被隱藏的 agent、使用者自己加的，以及「終端機」，並標示目前的預設。使用者 SHALL 能在同一個選單改預設。

支援的 agent 是 Claude Code、Codex、Antigravity 與 Pi。

#### Scenario: 開 Codex

- **WHEN** 使用者從 `acme-web` 的選單選「Codex」
- **THEN** 開的是 Codex，預設仍是 Claude Code

#### Scenario: 改預設

- **WHEN** 使用者在選單把預設改成 Codex，再到另一個專案按「＋」
- **THEN** 開的是 Codex

#### Scenario: 開一般終端機

- **WHEN** 使用者選「終端機」
- **THEN** 左欄多一列終端機，主區是使用者的 shell，位置在專案的主資料夾


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 自己加一種 agent

設定的「Agent」分類 SHALL 列出找到的 agent 與預設值，並讓使用者加入自己的 agent：一個名稱與一行指令。

#### Scenario: 加入自己的指令

- **WHEN** 使用者加入名稱「審查員」、指令 `claude --model opus`
- **THEN** 每個專案的選單多一項「審查員」，選了就在該專案執行這行指令

#### Scenario: 指令是空的

- **WHEN** 使用者沒有填指令就按「加入」
- **THEN** 沒有加入任何項目，畫面指出要填指令


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 把某種 agent 從選單拿掉

設定的「Agent」分類裡，每個找到的 agent SHALL 有一個開關，預設打開。關掉後，它 SHALL NOT 再出現在任何專案的選單。

已經在執行的 agent SHALL NOT 受影響。使用者 SHALL NOT 能關掉目前的預設，要先換預設。

#### Scenario: 不用 Pi

- **WHEN** 使用者關掉 Pi 的開關，這時有一個 Pi 正在執行
- **THEN** 每個專案的選單都沒有 Pi，正在執行的那一個照常列在左欄

#### Scenario: 關掉預設的 agent

- **WHEN** 預設是 Claude Code，使用者打開設定的「Agent」
- **THEN** Claude Code 的開關不能關，旁邊說明要先把預設換成別的


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 用快捷鍵開啟與關閉

在 macOS 上，下列快捷鍵 SHALL 有作用，不論鍵盤焦點在終端機或其他地方：

| 按鍵 | 動作 |
| --- | --- |
| ⌘T | 在目前的專案開預設的 agent，和按「＋」相同 |
| ⌘⇧T | 在目前的專案開一般終端機 |
| ⌘W | 關閉主區正在看的 agent 或終端機，和按它的關閉按鈕相同 |

目前的專案是主區正在顯示的 agent、專案頁、看板、整頁詳情或專案設定所屬的專案；都沒有時，是清單上的第一個。

對話框或選單（包括展開的下拉選單）開著時，這些快捷鍵 SHALL NOT 有作用，⌘W 也 SHALL NOT 關閉視窗。其他時候主區沒有終端機，⌘W SHALL 維持 macOS 原本的行為，也就是關閉視窗。

#### Scenario: 在終端機裡按 ⌘T

- **WHEN** 使用者正在 `acme-web` 的 `t17p` 裡打字，按 ⌘T
- **THEN** `acme-web` 多一個預設的 agent，主區換成它，`t17p` 沒有收到任何按鍵

#### Scenario: 在看板按 ⌘T

- **WHEN** 主區是清單上第二個專案 `acme-api` 的看板，使用者按 ⌘T
- **THEN** `acme-api` 多一個預設的 agent，清單上第一個專案沒有改變

#### Scenario: ⌘W 遇到正在工作的

- **WHEN** 主區是正在工作的 `t17p`，使用者按一次 ⌘W
- **THEN** 終端機卡的關閉按鈕變成「關閉？」，3 秒內再按一次 ⌘W 才關閉

#### Scenario: 主區是設定頁

- **WHEN** 使用者打開設定，按 ⌘W
- **THEN** 視窗關閉，沒有任何 agent 被關閉

#### Scenario: 對話框開著時按 ⌘W

- **WHEN** 「加入專案」的對話框開著，使用者按 ⌘W
- **THEN** 對話框與視窗都還在，沒有任何 agent 被關閉

#### Scenario: 選單開著時按 ⌘T

- **WHEN** `acme-web` 的選單開著，使用者按 ⌘T
- **THEN** 選單還開著，沒有多出任何 agent

#### Scenario: 下拉選單展開時按 ⌘W

- **WHEN** 使用者打開設定，展開「外觀」的下拉選單，按 ⌘W
- **THEN** 下拉選單與視窗都還在，沒有任何 agent 被關閉


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: agent 使用和終端機相同的環境

從 Speclink Herd 開的 agent SHALL 能使用使用者在終端機裡設定的 `PATH` 與環境變數，不受 app 從哪裡打開影響。登入 shell 不是 zsh、bash、sh、ksh 或 fish 時（例如 tcsh、nu），SHALL 至少能使用使用者設定的 `PATH`；其他環境變數不保證。

#### Scenario: 從 Finder 打開 app

- **WHEN** 使用者的 `~/.zshrc` 設定了 `PI_TOKEN`，使用者從 Finder 打開 Speclink Herd 並開 Pi
- **THEN** Pi 讀得到 `PI_TOKEN`，和在終端機裡開一樣

#### Scenario: 登入 shell 是 tcsh

- **WHEN** 使用者的登入 shell 是 tcsh，選了自己加的「審查員」
- **THEN** 指令照常執行，找得到使用者 `PATH` 裡的程式


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 開的 agent 帶上來源標籤

Speclink Herd 開的 agent 與終端機 SHALL 帶上標籤 `flockbell.source=speclink-herd`、`speclink-herd.project`，以及 `flockbell.open`。`speclink-herd.project` 的值是在哪個專案開的，寫專案在清單上的路徑；`flockbell.open` 的值是能回到這一個 agent 的網址。

同一個專案已經有終端機在 Herdr 的某個空間時，SHALL 另外帶上 `herdr.space`，讓它也出現在那個空間；沒有時 SHALL NOT 帶。

#### Scenario: Herdr 也看得到

- **WHEN** `acme-web` 有兩個 agent 開在 Herdr 的同一個空間，使用者在 Speclink Herd 為 `acme-web` 開新的 agent
- **THEN** 新的 agent 也出現在 Herdr 的那個空間

#### Scenario: 專案不在 Herdr 裡

- **WHEN** 沒有任何 `acme-api` 的終端機在 Herdr 的空間裡，使用者為 `acme-api` 開 agent
- **THEN** agent 照常開啟並出現在 Speclink Herd，Herdr 的視窗不變

#### Scenario: 開好就切到別的資料夾

- **WHEN** 使用者在 `acme-web` 開了終端機 `t17p`，立刻切到清單以外的 `/work/playground`
- **THEN** `t17p` 一直列在 `acme-web` 底下，沒有消失過

#### Scenario: 從 flockbell 回來

- **WHEN** 使用者在 flockbell 點 Speclink Herd 開的 agent `t17p`
- **THEN** Speclink Herd 到最前面，主區是 `t17p` 的終端機

#### Scenario: 網址指到不存在的 agent

- **WHEN** 使用者打開的網址指到已經關掉的 `t17p`
- **THEN** Speclink Herd 到最前面並說明 `t17p` 已經結束，沒有開啟或關閉任何東西


<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 關閉 agent 前先確認它不忙

左欄的每一列、專案頁的每一格與終端機卡 SHALL 有關閉按鈕。左欄的關閉按鈕 SHALL 在滑鼠移到那一列或鍵盤焦點在它上面時，出現在狀態圓點的位置；第二行 SHALL 維持可見。agent 做完或閒置時，按一次就關閉。

有下列任一情況時，按鈕 SHALL 先變成「關閉？」，使用者在 3 秒內再按一次才關閉：

- agent 在工作中、在等使用者、出錯了，或沒有回報狀態
- 終端機裡有 shell 以外的程式在執行
- 它開的其他終端機還在執行；按鈕旁 SHALL 寫出會一起結束幾個

連按兩下 SHALL 只算一次，第二下 SHALL NOT 變成確認。

#### Scenario: 關閉做完的

- **WHEN** `t18k` 做完了，使用者按它的關閉按鈕
- **THEN** `t18k` 從左欄消失，它改過的檔案與 worktree 都還在

#### Scenario: 滑鼠移到一列上

- **WHEN** 滑鼠移到 `t17p` 那一列
- **THEN** 圓點的位置換成關閉按鈕，名稱、編號與正在做的事都還看得到；滑鼠移開後變回圓點

#### Scenario: 按到正在工作的

- **WHEN** `t17p` 在工作，使用者按一次關閉按鈕，之後 3 秒沒有再按
- **THEN** 按鈕恢復原狀，`t17p` 繼續工作

#### Scenario: 會一起結束其他的

- **WHEN** `t17p` 做完了，但它開的 `t17q` 與 `t17r` 還在執行，使用者按一次關閉按鈕
- **THEN** 按鈕變成「關閉？」並寫出會一起結束 2 個，再按一次才關閉


<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 一次關閉做完的 agent

專案選單 SHALL 有「關閉做完的 agent」。按下後 SHALL 先列出會關閉哪幾個，使用者確認後才關閉；只包含回報做完、而且沒有其他執行中子終端機的。

#### Scenario: 關閉三個

- **WHEN** `acme-web` 有三個做完、一個在等使用者、一個閒置的 agent，使用者選「關閉做完的 agent」並確認
- **THEN** 三個做完的關閉，另外兩個不變

#### Scenario: 確認時又開始工作

- **WHEN** 清單列出三個，使用者按確認之前其中一個又開始工作
- **THEN** 只關閉另外兩個，畫面說明有一個因為又開始工作而沒有關閉

#### Scenario: 關閉的途中又開始工作

- **WHEN** 使用者確認關閉三個，關第一個的時候第二個又開始工作
- **THEN** 第二個繼續工作，畫面說明有一個因為又開始工作而沒有關閉


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 重新打開剛關掉的 agent

關閉 agent 後，畫面 SHALL 顯示「重新打開」；專案選單也 SHALL 有「重新打開剛關掉的」，直到用過它或 app 結束。每個專案只記最後關掉、而且可以重新打開的那一個；之後再關掉不能重新打開的，SHALL NOT 影響它。重新打開 SHALL 在原本的資料夾、以原本的標籤開一個新的終端機，並用 agent 自己的接續功能。

知道是哪一段對話時 SHALL 直接接回；還沒說過話、沒有對話可以接回時，SHALL 重新開一個新的。不知道是哪一段，或看不出那段對話在不在時，SHALL 打開 agent 自己的對話清單讓使用者選，SHALL NOT 猜測。沒有這種清單的 agent SHALL NOT 顯示「重新打開」。

#### Scenario: 接回同一段對話

- **WHEN** 使用者關閉一個由 Speclink Herd 開的 Claude Code，再按「重新打開」
- **THEN** 新的終端機是關閉前的那一段對話，變更的標籤也和原本相同

#### Scenario: 不是由 Speclink Herd 開的

- **WHEN** 使用者關閉一個在 Herdr 裡開的 Claude Code，再按「重新打開」
- **THEN** 新的終端機是 Claude Code 在那個資料夾的對話清單

#### Scenario: 誤開之後還沒說話

- **WHEN** 使用者按「＋」開了 Claude Code，等到可以輸入時還沒說話就關掉，再按「重新打開」
- **THEN** 新的終端機是可以開始說話的 Claude Code，沒有顯示找不到對話的錯誤

#### Scenario: 從清單選了別段對話

- **WHEN** 重新打開時出現 Claude Code 的對話清單，使用者選了另一段，之後關掉它，再按「重新打開」
- **THEN** 新的終端機仍是對話清單，沒有接回最早關掉的那一段

#### Scenario: 接著關掉一般終端機

- **WHEN** 使用者先關閉一個 Claude Code，再關閉同一個專案的一般終端機
- **THEN** 專案選單仍有「重新打開剛關掉的」，打開的是那個 Claude Code

#### Scenario: Antigravity

- **WHEN** 使用者關閉一個 Antigravity
- **THEN** 畫面沒有「重新打開」，並說明對話仍保存在 Antigravity 裡

<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 重新打開的 agent 帶回那一句話

重新打開剛關掉的 agent 時，Speclink Herd SHALL 帶回它關掉前的標籤 `speclink-herd.task`。

#### Scenario: 名稱和關掉前相同

- **WHEN** `t21c` 的標籤是 `speclink-herd.task=修登入頁的錯字`，使用者關閉它，再按「重新打開」
- **THEN** 新的終端機在左欄的名稱是「修登入頁的錯字」

#### Scenario: 關掉前沒有寫

- **WHEN** 使用者關閉一個沒有 `speclink-herd.task` 的 agent，再按「重新打開」
- **THEN** 新的終端機也沒有這個標籤，名稱取下一個有值的來源

<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->

---
### Requirement: 選單寫出每一項的快捷鍵與說明

「＋」旁小箭頭的選單 SHALL 在最上面寫出會在哪個專案開，並在各項的右邊寫出下表的說明。

| 項目 | 右邊的說明 |
| --- | --- |
| 預設的 agent | 「預設」與 ⌘T |
| 終端機 | ⌘⇧T |
| 關閉做完的 agent | 有幾個 |
| 在 Finder 打開 | 專案的路徑，家目錄寫成 `~`（Windows 照原樣），太長時截短；滑鼠提示是完整的路徑 |
| 移出清單 | 「不刪檔案」 |

支援的 agent SHALL 依 Claude Code、Codex、Antigravity、Pi 的順序列出，設定的「Agent」也是這個順序。

「專案設定」在這裡寫成「專案設定…」，和主區的「專案設定」是同一個動作。

沒有快捷鍵的平台 SHALL NOT 寫出按鍵。選單最下面 SHALL 有「＋ 預設開」，寫出目前的預設，並可以在那裡改。選了 SHALL 立刻寫出新的預設；還沒存好就接著選另一個時，SHALL 留下最後選的。之後開的 agent SHALL 等選擇存好才開。

#### Scenario: 打開選單

- **WHEN** 使用者在 macOS 按 `acme-web` 的小箭頭，預設是 Claude Code，有一個做完的 agent
- **THEN** 最上面是「在 acme-web 開」，Claude Code 右邊是「預設 ⌘T」，「關閉做完的 agent」右邊是「1 個」，最下面的「＋ 預設開」寫著 Claude Code

#### Scenario: 連續改預設

- **WHEN** 使用者在「＋ 預設開」選 Codex，還沒存好就再選 Pi
- **THEN** 選單立刻寫出 Pi，存好之後預設是 Pi

#### Scenario: 專案在家目錄裡

- **WHEN** 家目錄是 `/Users/me`，使用者在 macOS 按 `/Users/me/work/acme-web` 的小箭頭
- **THEN** 「在 Finder 打開」右邊是「~/work/acme-web」，滑鼠停在上面時寫出 `/Users/me/work/acme-web`

#### Scenario: 在 Windows 打開選單

- **WHEN** 使用者在 Windows 按 `acme-web` 的小箭頭，預設是 Claude Code
- **THEN** Claude Code 右邊只有「預設」，「終端機」右邊沒有文字

<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 補上專案與來源的標籤

左欄列出的終端機，不論從哪裡開的，Speclink Herd SHALL 讓它帶著下表的標籤，缺少或不同時補上：

| 標籤 | 值 |
| --- | --- |
| `speclink-herd.project` | 它所屬的專案，寫專案在清單上的路徑 |
| `flockbell.source` | `speclink-herd` |
| `flockbell.open` | 能回到它的網址 |

- 從它自己開始，沿著開它的終端機往上找，第一個 `flockbell.source` 是別的 app 時，SHALL 只補 `speclink-herd.project`
- 其他標籤 SHALL NOT 改變，包括 `herdr.space`
- 左欄列出終端機、把它改列到另一個專案底下，或 app 打開之後，SHALL 在 5 秒內補上
- 寫不進去時 SHALL 在 10 秒後再試，左欄 SHALL 照常顯示，SHALL NOT 跳出錯誤
- 終端機不再列在左欄時，已經有的標籤 SHALL 留著

Speclink Herd 沒有開著時不補，下次打開時才補。

#### Scenario: agent 再開 agent

- **WHEN** Speclink Herd 開的 `t26r` 用 `hc run --bg` 在同一個專案開了 `t2k1`，沒有加任何來源的標籤
- **THEN** 5 秒內 flockbell 把 `t2k1` 列在 Speclink Herd，點它會到 Speclink Herd 的 `t2k1`

#### Scenario: 從 Herdr 開的

- **WHEN** 使用者在 Herdr 的空間裡為 `acme-web` 開了 `t1t3`，`acme-web` 在 Speclink Herd 的清單上
- **THEN** 5 秒內 flockbell 把 `t1t3` 列在 Speclink Herd；Herdr 仍在原本的空間裡顯示它

#### Scenario: 別的 app 開的

- **WHEN** 別的 app 在 `acme-web` 的資料夾開了 `t1ng`，標籤是 `flockbell.source=acme-studio`
- **THEN** 左欄列出 `t1ng`，flockbell 仍把它列在那個 app，點它也到那個 app

#### Scenario: 換到另一個專案

- **WHEN** `t17p` 從 `acme-web` 換到清單上的 `acme-api`，之後再換到清單以外的 `/work/playground`
- **THEN** `t17p` 留在 `acme-api` 底下，沒有回到 `acme-web`

#### Scenario: 打開之前就在執行的

- **WHEN** Speclink Herd 沒有開著時，`acme-web` 的 agent 開了 `t2k2`，之後使用者打開 Speclink Herd
- **THEN** 5 秒內 `t2k2` 帶著三個標籤

#### Scenario: herdr-core 拒絕寫標籤

- **WHEN** herdr-core 拒絕第一次寫 `t2k1` 的標籤
- **THEN** 左欄照常列出 `t2k1`，沒有錯誤訊息，10 秒後再寫一次

##### Example: 要補哪些

| 自己的 `flockbell.source` | 開它的那一個的 `flockbell.source` | 補上 |
| --- | --- | --- |
| （沒有） | （沒有開它的） | 三個 |
| （沒有） | `speclink-herd` | 三個 |
| （沒有） | `acme-studio` | 只有 `speclink-herd.project` |
| `acme-studio` | `speclink-herd` | 只有 `speclink-herd.project` |
| `speclink-herd` | `acme-studio` | 三個 |

---

<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 重新打開的 agent 回到原本的專案

重新打開剛關掉的 agent 時，它 SHALL 列在關掉前所屬的專案底下，即使它的資料夾不在那個專案裡。

#### Scenario: 關掉時不在專案的資料夾裡

- **WHEN** `acme-web` 的 Claude Code `t17p` 在 `/work/playground` 裡，使用者關掉它，再按「重新打開」
- **THEN** 新的終端機在 `/work/playground` 裡，列在 `acme-web` 底下，主區換成它

<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->