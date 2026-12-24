# herd-terminal Specification

## Purpose

Speclink Herd 主區的終端機：使用者在這裡直接和 agent 或 shell 對話，包含輸入、顯示、貼上、連結、大小、斷線接回，以及終端機卡上方的動作。邊界在於此 capability 不含開啟與結束 agent，也不含左欄的內容。

## Requirements

### Requirement: 點 agent 進入它的終端機

使用者點左欄的一列時，主區 SHALL 顯示那個終端機並取得鍵盤焦點，使用者打的字直接送進去。它和 Herdr 或其他視窗開著的 SHALL 是同一個終端機，不是另外開的一個。

打開時 SHALL 帶出先前的輸出，最多 2000 行，可以往上捲。

#### Scenario: 回答 agent 的問題

- **WHEN** `t17p` 在問使用者問題，使用者點左欄的 `t17p`、按 `1` 再按 Enter
- **THEN** agent 收到答案並繼續工作，左欄那一列變成「工作中」

#### Scenario: 看得到先前的輸出

- **WHEN** 某個終端機已經輸出 500 行，使用者第一次在 Speclink Herd 打開它
- **THEN** 畫面停在最新的輸出，往上捲看得到先前的 500 行

#### Scenario: 同時在 Herdr 打開

- **WHEN** `t17p` 同時在 Herdr 開著，使用者在 Speclink Herd 打字
- **THEN** 兩個視窗出現相同的文字


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 中文輸入法正常運作

使用輸入法時，選字過程的文字 SHALL 顯示在游標的位置，選定後只送出一次，不漏字也不重複。

選字過程的文字超出終端機右緣時，SHALL 往左移到看得見的地方，整張終端機卡 SHALL NOT 跟著位移。

#### Scenario: 注音輸入

- **WHEN** 使用者以注音輸入「把匯出改成背景執行」並按 Enter 選定
- **THEN** 終端機出現一次「把匯出改成背景執行」，沒有注音符號留在畫面上

#### Scenario: 輸入法開著時打符號

- **WHEN** 輸入法開著，使用者按一次 Shift+1
- **THEN** 終端機收到一個「！」或「!」，不需要按第二次

#### Scenario: 在行尾選字

- **WHEN** 游標在很長一行的結尾，使用者開始輸入中文
- **THEN** 選字過程的文字完整顯示在終端機右緣以內，終端機左側的內容沒有被推出畫面


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 按鍵和在 Herdr 裡一致

程式要求延伸的鍵盤模式時，按鍵 SHALL 依該模式編碼送出；沒有要求時，SHALL 依傳統編碼送出。

#### Scenario: 在 agent 裡用組合鍵

- **WHEN** Claude Code 正在執行，使用者按下組合鍵
- **THEN** 結果和在 Herdr 裡按相同的鍵一樣

##### Example: 組合鍵

| 按鍵 | 結果 |
| --- | --- |
| Shift+Enter | 換行，不送出 |
| Ctrl+Enter | 程式收到 Ctrl+Enter，不跳出系統選單 |
| Option+P | 程式收到 Alt+P，不輸入「π」 |
| Esc | 程式收到 Esc |
| ⌘C（有選取文字） | 複製選取的文字，程式收不到按鍵 |
| ⌘V | 貼上剪貼簿 |


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 捲動與選取

程式自己處理滑鼠時，終端機 SHALL 把捲動與點選交給程式；否則 SHALL 捲動終端機自己的歷史。觸控板移動一列的距離時 SHALL 捲動一列。

#### Scenario: 在全螢幕的 agent 裡捲動

- **WHEN** 全螢幕的 Claude Code 正在執行，使用者用觸控板往上滑動十列的距離
- **THEN** 對話往上捲十列，輸入框裡先前打過的內容不會被換掉

#### Scenario: 在 shell 裡捲動

- **WHEN** 終端機裡只有 shell，使用者往上捲
- **THEN** 看得到先前的輸出，shell 的歷史指令不變

#### Scenario: 選取並複製

- **WHEN** 使用者選取一段文字並按 ⌘C
- **THEN** 剪貼簿是那段文字，自動換行的地方沒有多出換行


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 貼上文字與圖片

貼上文字時，終端機 SHALL 把它標示為貼上的內容送進程式，多行文字 SHALL NOT 逐行執行。

貼上圖片時，Speclink Herd SHALL 把圖片存到那個終端機旁邊，再把檔案路徑貼進去。圖片上限是 8 MB。

#### Scenario: 貼上多行文字

- **WHEN** 使用者在 Claude Code 裡貼上三行文字
- **THEN** 輸入框裡是三行文字，還沒有送出

#### Scenario: 貼上截圖

- **WHEN** 剪貼簿是一張 400 KB 的截圖，使用者在 Claude Code 裡按 ⌘V
- **THEN** 輸入框出現那張圖片的檔案路徑，agent 讀得到那個檔案

#### Scenario: 圖片太大

- **WHEN** 剪貼簿的圖片是 9 MB
- **THEN** 終端機沒有收到任何內容，畫面說明圖片超過 8 MB


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 顯示 agent 畫的縮圖

agent 在終端機裡畫圖片的縮圖時，Speclink Herd SHALL 把圖片畫在 agent 指定的位置，維持圖片的比例，SHALL NOT 顯示成方框，也 SHALL NOT 蓋住或推開旁邊的文字。

Speclink Herd 沒有收到圖片內容時（例如圖片送出之後才打開這個終端機），那個位置 SHALL 是空白。

#### Scenario: 貼上截圖後看到縮圖

- **WHEN** `t17p` 的 Claude Code 是在 Herdr 裡開的，使用者在 Speclink Herd 貼上一張截圖
- **THEN** Claude Code 畫的外框裡是那張截圖的縮圖，外框的四邊完整

#### Scenario: 圖片送出之後才打開

- **WHEN** 使用者先在 Herdr 貼上截圖，再第一次在 Speclink Herd 打開那個終端機
- **THEN** 外框裡是空白，沒有方框，外框的四邊完整

#### Scenario: 重排畫面時收起再放回

- **WHEN** Claude Code 重排畫面，先把縮圖收起來再放回去，沒有重送圖片內容
- **THEN** 外框裡仍是那張縮圖

#### Scenario: 移除圖片

- **WHEN** 使用者在 Claude Code 的輸入框刪掉那張圖片
- **THEN** 縮圖跟著消失


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 以 ⌘ 點開網址

按住 ⌘ 點終端機裡的網址時，Speclink Herd SHALL 用預設瀏覽器打開它。只有 `http` 與 `https` 的網址 SHALL 能打開。

#### Scenario: 打開網址

- **WHEN** 使用者按住 ⌘ 點 `https://example.com/docs`
- **THEN** 預設瀏覽器打開該網址

#### Scenario: 沒有按住 ⌘

- **WHEN** 使用者直接點同一個網址
- **THEN** 不打開網址

#### Scenario: 其他種類的連結

- **WHEN** 程式輸出一個指向 `file:///etc/hosts` 的連結，使用者按住 ⌘ 點它
- **THEN** 不打開任何東西


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 終端機大小跟著正在操作的視窗

終端機的欄數與列數 SHALL 填滿主區。同一個終端機在好幾個視窗開著時，大小 SHALL 由使用者正在操作的那個視窗決定，其他視窗 SHALL NOT 搶走。

#### Scenario: 調整視窗大小

- **WHEN** 使用者把 Speclink Herd 的視窗拉寬
- **THEN** 終端機的欄數變多，程式依新的寬度重新排版

#### Scenario: 在背景時不改變大小

- **WHEN** 使用者正在 Herdr 裡操作 `t17p`，Speclink Herd 在背景也開著 `t17p`
- **THEN** `t17p` 維持 Herdr 視窗的大小


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 切換時保留最近的終端機

Speclink Herd SHALL 讓最近看過的 8 個終端機保持連線。切回其中一個時，SHALL 立刻顯示原本的畫面與捲動位置。

#### Scenario: 來回切換

- **WHEN** 使用者在 `t17p` 往上捲，切到 `t18k`，再切回 `t17p`
- **THEN** `t17p` 停在剛才捲到的位置，沒有重新載入

#### Scenario: 超過 8 個

- **WHEN** 使用者依序看過 9 個終端機，再切回第一個
- **THEN** 第一個重新載入並停在最新的輸出，它的程式一直在執行，沒有中斷


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 連線中斷後接回原本的終端機

和 herdr-core 的連線中斷時，終端機卡 SHALL 說明正在重新連線；接回後 SHALL 顯示最新的畫面。中斷期間打的字 SHALL NOT 在接回後送出。

#### Scenario: 核心重新啟動

- **WHEN** 使用者正在看 `t17p`，herdr-core 重新啟動而 `t17p` 仍在執行
- **THEN** 終端機卡先顯示「正在重新連線」，接回後是 `t17p` 目前的畫面

#### Scenario: 中斷期間打字

- **WHEN** 連線中斷時使用者打了「刪除」，之後連線接回
- **THEN** 程式沒有收到「刪除」


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 終端機卡上方顯示身分與在做的變更

終端機卡的上方 SHALL 顯示圖示、編號、正在做的事，以及標籤上的變更或討論名稱。沒有標籤時，SHALL NOT 顯示變更或討論。

#### Scenario: 正在做一個變更

- **WHEN** `t18k` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`
- **THEN** 上方寫出 `t18k`、「實作」與變更名稱 `bulk-export`

#### Scenario: 中途換了變更

- **WHEN** 使用者正在看 `t18k`，它的標籤從 `bulk-export` 換成 `add-team-invites`
- **THEN** 上方在 1 秒內換成 `add-team-invites`


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 中斷 agent

終端機卡 SHALL 有「中斷」按鈕，只在 agent 工作中時可以按。按下後 SHALL 告訴使用者 agent 有沒有真的停下來。

#### Scenario: 中斷成功

- **WHEN** agent 正在工作，使用者按「中斷」，agent 停了下來
- **THEN** 左欄的狀態不再是「工作中」，按鈕變成不能按

#### Scenario: 沒有停下來

- **WHEN** 使用者按「中斷」，10 秒內 agent 仍在工作
- **THEN** 畫面說明它還沒停下來，按鈕可以再按一次


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 在 Finder 打開 agent 的資料夾

終端機卡 SHALL 有按鈕，打開那個終端機目前的工作資料夾。agent 在 worktree 裡時，打開的 SHALL 是 worktree，不是主資料夾。

#### Scenario: 打開 worktree 的資料夾

- **WHEN** `t18k` 在 `/work/acme-web-worktrees/bulk-export` 裡工作，使用者按「在 Finder 打開」
- **THEN** Finder 顯示 `/work/acme-web-worktrees/bulk-export`


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 看過做完的 agent 時記下來

Speclink Herd 的視窗在最前面，而且主區正在顯示一個回報 `done` 的 agent 滿 1 秒時，SHALL 在那個終端機貼上標籤 `flockbell.seen`，值是它目前的 `turn`。

#### Scenario: 看過之後變灰

- **WHEN** 左欄的 `t18k` 是綠色的「做完了」，使用者點進去看了 3 秒
- **THEN** 左欄的 `t18k` 變成灰色，flockbell 的「做完了」裡也不再有它

#### Scenario: 在背景時做完

- **WHEN** 主區開著 `t18k`，但使用者正在用別的 app，這時 `t18k` 做完
- **THEN** `t18k` 維持綠色，直到使用者回到 Speclink Herd


<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->

---
### Requirement: 終端機配合亮色與深色

終端機的底色與文字顏色 SHALL 跟著 app 的亮色或深色切換，切換時 SHALL NOT 清掉畫面。

#### Scenario: 切換外觀

- **WHEN** 使用者正在看 `t17p`，系統外觀從亮色變成深色
- **THEN** 終端機換成深色的底，畫面上的文字都還在

<!-- @trace
source: add-herd-terminal
updated: 2026-12-24T13:02:06+08:00
-->