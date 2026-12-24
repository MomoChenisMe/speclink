## Purpose

在 Speclink Herd 裡開啟、關閉與重新打開 agent 和終端機：怎麼選要開哪一種、開在哪裡、帶上哪些標籤，以及關閉時怎麼避免誤關正在工作的 agent。邊界在於此 capability 不含已經開著的終端機的輸入輸出（見 `herd-terminal`），也不含從變更卡片派工。

## ADDED Requirements

### Requirement: 按「＋」開預設的 agent

左欄的每個專案 SHALL 有自己的「＋」。按下後 SHALL 在那個專案的主資料夾開預設的 agent，主區換成它的終端機並取得鍵盤焦點。

預設的 agent SHALL 是 Claude Code，直到使用者另外選擇。預設的 agent 沒有安裝時，SHALL 開清單上第一個已安裝的。

#### Scenario: 開新的 agent

- **WHEN** 使用者在 `acme-web` 按「＋」，預設是 Claude Code
- **THEN** 左欄的 `acme-web` 多一列新的 agent，主區是它的終端機，使用者可以直接打字

#### Scenario: 沒有安裝任何 agent

- **WHEN** 電腦上沒有任何支援的 agent，使用者按「＋」
- **THEN** 畫面列出支援的四種 agent 與安裝說明的連結，仍可以開一般終端機

#### Scenario: 開不起來

- **WHEN** 專案的資料夾已經不見，使用者按「＋」
- **THEN** 畫面說明找不到資料夾，左欄沒有多出一列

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

### Requirement: 自己加一種 agent

設定的「Agent」分類 SHALL 列出找到的 agent 與預設值，並讓使用者加入自己的 agent：一個名稱與一行指令。

#### Scenario: 加入自己的指令

- **WHEN** 使用者加入名稱「審查員」、指令 `claude --model opus`
- **THEN** 每個專案的選單多一項「審查員」，選了就在該專案執行這行指令

#### Scenario: 指令是空的

- **WHEN** 使用者沒有填指令就按「加入」
- **THEN** 沒有加入任何項目，畫面指出要填指令

### Requirement: 把某種 agent 從選單拿掉

設定的「Agent」分類裡，每個找到的 agent SHALL 有一個開關，預設打開。關掉後，它 SHALL NOT 再出現在任何專案的選單。

已經在執行的 agent SHALL NOT 受影響。使用者 SHALL NOT 能關掉目前的預設，要先換預設。

#### Scenario: 不用 Pi

- **WHEN** 使用者關掉 Pi 的開關，這時有一個 Pi 正在執行
- **THEN** 每個專案的選單都沒有 Pi，正在執行的那一個照常列在左欄

#### Scenario: 關掉預設的 agent

- **WHEN** 預設是 Claude Code，使用者打開設定的「Agent」
- **THEN** Claude Code 的開關不能關，旁邊說明要先把預設換成別的

### Requirement: 用快捷鍵開啟與關閉

在 macOS 上，下列快捷鍵 SHALL 有作用，不論鍵盤焦點在終端機或其他地方：

| 按鍵 | 動作 |
| --- | --- |
| ⌘T | 在目前的專案開預設的 agent，和按「＋」相同 |
| ⌘⇧T | 在目前的專案開一般終端機 |
| ⌘W | 關閉主區正在看的 agent 或終端機，和按它的關閉按鈕相同 |

目前的專案是主區正在顯示的 agent 或專案頁所屬的專案；兩個都沒有時，是清單上的第一個。

對話框開著時，這些快捷鍵 SHALL NOT 有作用。主區沒有終端機時，⌘W SHALL 維持 macOS 原本的行為，也就是關閉視窗。

#### Scenario: 在終端機裡按 ⌘T

- **WHEN** 使用者正在 `acme-web` 的 `t17p` 裡打字，按 ⌘T
- **THEN** `acme-web` 多一個預設的 agent，主區換成它，`t17p` 沒有收到任何按鍵

#### Scenario: ⌘W 遇到正在工作的

- **WHEN** 主區是正在工作的 `t17p`，使用者按一次 ⌘W
- **THEN** 終端機卡的關閉按鈕變成「關閉？」，3 秒內再按一次 ⌘W 才關閉

#### Scenario: 主區是設定頁

- **WHEN** 使用者打開設定，按 ⌘W
- **THEN** 視窗關閉，沒有任何 agent 被關閉

### Requirement: agent 使用和終端機相同的環境

從 Speclink Herd 開的 agent SHALL 能使用使用者在終端機裡設定的 `PATH` 與環境變數，不受 app 從哪裡打開影響。

#### Scenario: 從 Finder 打開 app

- **WHEN** 使用者的 `~/.zshrc` 設定了 `PI_TOKEN`，使用者從 Finder 打開 Speclink Herd 並開 Pi
- **THEN** Pi 讀得到 `PI_TOKEN`，和在終端機裡開一樣

### Requirement: 開的 agent 帶上來源標籤

Speclink Herd 開的 agent 與終端機 SHALL 帶上標籤 `flockbell.source=speclink-herd`，以及 `flockbell.open`，值是能回到這一個 agent 的網址。

同一個專案已經有終端機在 Herdr 的某個空間時，SHALL 另外帶上 `herdr.space`，讓它也出現在那個空間；沒有時 SHALL NOT 帶。

#### Scenario: Herdr 也看得到

- **WHEN** `acme-web` 有兩個 agent 開在 Herdr 的同一個空間，使用者在 Speclink Herd 為 `acme-web` 開新的 agent
- **THEN** 新的 agent 也出現在 Herdr 的那個空間

#### Scenario: 專案不在 Herdr 裡

- **WHEN** 沒有任何 `acme-api` 的終端機在 Herdr 的空間裡，使用者為 `acme-api` 開 agent
- **THEN** agent 照常開啟並出現在 Speclink Herd，Herdr 的視窗不變

#### Scenario: 從 flockbell 回來

- **WHEN** 使用者在 flockbell 點 Speclink Herd 開的 agent `t17p`
- **THEN** Speclink Herd 到最前面，主區是 `t17p` 的終端機

#### Scenario: 網址指到不存在的 agent

- **WHEN** 使用者打開的網址指到已經關掉的 `t17p`
- **THEN** Speclink Herd 到最前面並說明 `t17p` 已經結束，沒有開啟或關閉任何東西

### Requirement: 關閉 agent 前先確認它不忙

左欄的每一列、專案頁的每一格與終端機卡 SHALL 有關閉按鈕。左欄的關閉按鈕 SHALL 在滑鼠移到那一列或鍵盤焦點在它上面時，出現在狀態圓點的位置；狀態文字 SHALL 維持可見。agent 做完或閒置時，按一次就關閉。

有下列任一情況時，按鈕 SHALL 先變成「關閉？」，使用者在 3 秒內再按一次才關閉：

- agent 在工作中、在等使用者，或沒有回報狀態
- 終端機裡有 shell 以外的程式在執行
- 它開的其他終端機還在執行；按鈕旁 SHALL 寫出會一起結束幾個

#### Scenario: 關閉做完的

- **WHEN** `t18k` 做完了，使用者按它的關閉按鈕
- **THEN** `t18k` 從左欄消失，它改過的檔案與 worktree 都還在

#### Scenario: 滑鼠移到一列上

- **WHEN** 滑鼠移到 `t17p` 那一列
- **THEN** 圓點的位置換成關閉按鈕，名稱、編號與「工作中」都還看得到；滑鼠移開後變回圓點

#### Scenario: 按到正在工作的

- **WHEN** `t17p` 在工作，使用者按一次關閉按鈕，之後 3 秒沒有再按
- **THEN** 按鈕恢復原狀，`t17p` 繼續工作

#### Scenario: 會一起結束其他的

- **WHEN** `t17p` 做完了，但它開的 `t17q` 與 `t17r` 還在執行，使用者按一次關閉按鈕
- **THEN** 按鈕變成「關閉？」並寫出會一起結束 2 個，再按一次才關閉

### Requirement: 一次關閉做完的 agent

專案選單 SHALL 有「關閉做完的 agent」。按下後 SHALL 先列出會關閉哪幾個，使用者確認後才關閉；只包含回報做完、而且沒有其他執行中子終端機的。

#### Scenario: 關閉三個

- **WHEN** `acme-web` 有三個做完、一個在等使用者、一個閒置的 agent，使用者選「關閉做完的 agent」並確認
- **THEN** 三個做完的關閉，另外兩個不變

#### Scenario: 確認時又開始工作

- **WHEN** 清單列出三個，使用者按確認之前其中一個又開始工作
- **THEN** 只關閉另外兩個，畫面說明有一個因為又開始工作而沒有關閉

### Requirement: 重新打開剛關掉的 agent

關閉 agent 後，畫面 SHALL 顯示「重新打開」；專案選單也 SHALL 有「重新打開剛關掉的」，直到 app 結束。重新打開 SHALL 在原本的資料夾、以原本的標籤開一個新的終端機，並用 agent 自己的接續功能。

知道是哪一段對話時 SHALL 直接接回；不知道時 SHALL 打開 agent 自己的對話清單讓使用者選，SHALL NOT 猜測。沒有這種清單的 agent SHALL NOT 顯示「重新打開」。

#### Scenario: 接回同一段對話

- **WHEN** 使用者關閉一個由 Speclink Herd 開的 Claude Code，再按「重新打開」
- **THEN** 新的終端機是關閉前的那一段對話，變更的標籤也和原本相同

#### Scenario: 不是由 Speclink Herd 開的

- **WHEN** 使用者關閉一個在 Herdr 裡開的 Claude Code，再按「重新打開」
- **THEN** 新的終端機是 Claude Code 在那個資料夾的對話清單

#### Scenario: Antigravity

- **WHEN** 使用者關閉一個 Antigravity
- **THEN** 畫面沒有「重新打開」，並說明對話仍保存在 Antigravity 裡
