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

在終端機以外的地方按下、焦點移到終端機時還沒放開的鍵，它重複的那幾下 SHALL NOT 送給程式。在終端機裡按住的鍵 SHALL 照常重複。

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

#### Scenario: 按著的鍵移到終端機

- **WHEN** 使用者在按鈕上按住 Enter，那個動作把一段文字放進 `t17p` 的輸入區並把焦點移過去，兩秒後才放開
- **THEN** 那段文字留在輸入區，沒有送出；放開後再按 Enter 才送出

#### Scenario: 在終端機裡按住

- **WHEN** 焦點在終端機，使用者按住方向鍵
- **THEN** 程式一直收到方向鍵，直到放開


<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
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

終端機的欄數與列數 SHALL 填滿終端機的那張卡：旁邊沒有右欄時是整個主區，有右欄時是右欄以外的部分。使用者拖動右欄的分隔線時，SHALL 等放開之後才依新的寬度填滿。同一個終端機在好幾個視窗開著時，大小 SHALL 由使用者正在操作的那個視窗決定，其他視窗 SHALL NOT 搶走。

#### Scenario: 調整視窗大小

- **WHEN** 使用者把 Speclink Herd 的視窗拉寬
- **THEN** 終端機的欄數變多，程式依新的寬度重新排版

#### Scenario: 旁邊出現右欄

- **WHEN** 使用者正在操作 Speclink Herd，`t17p` 標記了變更，右邊出現右欄
- **THEN** `t17p` 的欄數變少，程式依新的寬度重新排版，沒有字被右欄蓋住

#### Scenario: 在背景時不改變大小

- **WHEN** 使用者正在 Herdr 裡操作 `t17p`，Speclink Herd 在背景也開著 `t17p`
- **THEN** `t17p` 維持 Herdr 視窗的大小


<!-- @trace
source: align-herd-agent-view
updated: 2026-12-26T02:42:10+08:00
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

終端機卡的上方 SHALL 顯示圖示、編號與正在做的事。agent 的標籤上有變更或討論時，上方 SHALL 也顯示它的名稱。

下列情況 SHALL NOT 顯示變更或討論的名稱：

- agent 沒有變更或討論的標籤
- 一般終端機，不論有沒有標籤

#### Scenario: 正在做一個變更

- **WHEN** agent `t18k` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`
- **THEN** 上方寫出 `t18k`、「實作」與變更名稱 `bulk-export`

#### Scenario: 中途換了變更

- **WHEN** 使用者正在看 agent `t18k`，它的標籤從 `bulk-export` 換成 `add-team-invites`
- **THEN** 上方在 1 秒內換成 `add-team-invites`

#### Scenario: 貼了標籤的一般終端機

- **WHEN** 一般終端機 `t24q` 開啟時取名為 `dev-server`，標籤是 `speclink.change=bulk-export`
- **THEN** 上方寫出 `dev-server` 與 `t24q`，沒有 `bulk-export`


<!-- @trace
source: restyle-herd-left-column
updated: 2026-12-24T21:29:21+08:00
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

- **WHEN** 左欄 `t18k` 的圓點是綠色，使用者點進去看了 3 秒
- **THEN** 左欄 `t18k` 的圓點變成灰色，flockbell 的「做完了」裡也不再有它

#### Scenario: 在背景時做完

- **WHEN** 主區開著 `t18k`，但使用者正在用別的 app，這時 `t18k` 做完
- **THEN** `t18k` 維持綠色，直到使用者回到 Speclink Herd


<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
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

---
### Requirement: 長時間使用後文字仍然正確

終端機畫面上的每個字 SHALL 和程式輸出的文字相同，不論先前輸出過多少種不同的字。這也包含：

- 早先顯示過、現在再次出現的字
- 切回保留在背景的終端機時看到的字
- 顯示卡繪製中途失效、改用一般繪製之後的字

例外只有同一個畫面同時需要非常多種字、顏色與樣式的組合時，例如在放大的視窗顯示真彩色的字元圖。種數以 macOS 的 2 倍螢幕為準：

- 約 3,000 種以上，而且內容一直改變：改變期間的字不保證正確，停止改變後 SHALL 在 3 秒內恢復正確
- 約 6,000 種以上，超過顯示卡一次放得下的數量：那個畫面上的字不保證正確，換成一般內容後 SHALL 在 3 秒內恢復正確

#### Scenario: 早先顯示過的字再次出現

- **WHEN** `t17p` 已經輸出過一萬個以上不同的中文字，有粗體、斜體與不同顏色，之後再次輸出先前出現過的一句話
- **THEN** 那句話的每個字都完整正確，和第一次顯示時相同，沒有別的字的碎片

#### Scenario: 切回保留在背景的終端機

- **WHEN** 使用者保留了 8 個終端機，其中 `t18k` 輸出了一萬個以上不同的中文字，使用者再切回 `t17p`
- **THEN** `t17p` 畫面上的每個字都完整正確

#### Scenario: 顯示卡繪製中途失效

- **WHEN** 使用者開著 `t17p` 與 `t18k`，`t17p` 的顯示卡繪製中途失效，之後 `t18k` 繼續輸出好幾千個不同的中文字
- **THEN** `t17p` 改用一般繪製，文字不變；`t18k` 的文字也都正確

#### Scenario: 離開塞滿字與顏色的畫面

- **WHEN** `t17p` 顯示過一張超過顯示卡一次放得下的真彩色字元圖，之後程式清掉它、輸出一般文字
- **THEN** 3 秒內，畫面上的每個字都完整正確

#### Scenario: 捲動很滿的彩色畫面之後停下來

- **WHEN** `t17p` 一直捲動約 4,000 種字與顏色組合的真彩色字元圖，之後停止輸出
- **THEN** 停下來 3 秒內，畫面上的每個字都完整正確

<!-- @trace
source: fix-herd-terminal-garbled-text
updated: 2026-12-24T19:41:16+08:00
-->

---
### Requirement: 維持文字正確時不影響使用者

Speclink Herd 為了維持文字正確而重畫終端機時，使用者 SHALL 看不出來。重畫前後，下列各項 SHALL 維持不變：

- 畫面內容，沒有任何一格是空白
- 捲動位置
- 選取的文字
- 終端機的欄數與列數
- 鍵盤焦點

畫面沒有新的輸出時，Speclink Herd SHALL NOT 為了維持文字正確而一再重畫。

例外是同一個畫面有約 3,000 種以上的字、顏色與樣式的組合，而且有新的輸出時：重畫 MUST 至少間隔 2 秒，每次停頓 MUST 不超過 0.5 秒。

#### Scenario: 往上捲並選取文字時

- **WHEN** 使用者在 `t17p` 往上捲 50 行並選取一段文字，這時 Speclink Herd 重畫終端機
- **THEN** 畫面停在同一個位置，選取的文字不變，按 ⌘C 複製到的是那段文字

#### Scenario: 程式連續輸出時

- **WHEN** `t17p` 正在連續輸出，Speclink Herd 重畫終端機
- **THEN** 畫面沒有閃白，程式沒有收到按鍵或大小改變

#### Scenario: 程式正在更新整個畫面時

- **WHEN** `t17p` 的程式宣告同步更新，這時需要重畫終端機，而程式在 0.3 秒內結束更新
- **THEN** 更新期間維持原本的內容，結束後直接顯示新的內容，中間沒有空白

#### Scenario: 畫面上有幾千種字與顏色的組合

- **WHEN** `t17p` 顯示一張約 4,000 種字與顏色組合、顯示卡一次放得下的真彩色字元圖，之後沒有新的輸出
- **THEN** 圖顯示完成後畫面不再重畫，使用者打字、切換 agent 的反應和平常一樣

#### Scenario: 一直捲動很滿的彩色畫面

- **WHEN** `t17p` 一直捲動約 4,000 種字與顏色組合的真彩色字元圖
- **THEN** 為了維持文字正確的重畫至少間隔 2 秒，每次停頓不超過 0.5 秒，其餘時間捲動順暢

<!-- @trace
source: fix-herd-terminal-garbled-text
updated: 2026-12-24T19:41:16+08:00
-->

---
### Requirement: 終端機卡上方和左欄寫同一個名稱

終端機卡上方在返回的按鈕之後 SHALL 是圖示與粗體的名稱，後面接編號與正在做的事，並顯示狀態圓點與狀態文字。圖示、名稱、編號與狀態圓點 SHALL 和左欄的那一列相同。左欄只用圖示與圓點表示的，這裡 SHALL 仍然寫出文字：正在做的事與狀態。

#### Scenario: 對照左欄

- **WHEN** 左欄的 `t18k` 那一列寫著 `bulk-export` 與 `4/15`，正在「實作」，狀態是藍色的轉圈圈，使用者點它
- **THEN** 終端機卡上方在返回的按鈕之後，依序是圖示、`bulk-export`、`t18k` 與「實作」，並有藍色的轉圈圈與「工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」


<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 複製編號

終端機卡上方的編號旁 SHALL 有複製按鈕，按下後剪貼簿 SHALL 是那個編號。

#### Scenario: 把編號告訴另一個 agent

- **WHEN** 使用者按 `t18k` 旁的複製按鈕，再到另一個終端機貼上
- **THEN** 貼上的文字是 `t18k`，按鈕曾短暫顯示已複製

<!-- @trace
source: restyle-herd-left-column
updated: 2026-12-24T21:29:21+08:00
-->

---
### Requirement: 從終端機卡換掉標記的變更

agent 的終端機卡上方 SHALL 有選單，列出這個專案還沒封存的變更與「不標記」，並勾選目前的。選擇後 SHALL 只改這個 agent 的標籤，SHALL NOT 改變任何檔案，也 SHALL NOT 影響 agent 正在做的事。

離開專案資料夾的 agent（`herd-app`）SHALL NOT 有這個選單。

標記了討論的 agent 換成變更時，SHALL 清掉討論的標籤。

選「不標記」時 SHALL 清掉變更、討論與 `speclink.focus` 的標籤，原本就勾著「不標記」、但還有 `speclink.focus` 時也一樣。工作資料夾在某個變更的 worktree 裡時，那個變更的卡片仍會列出它。

#### Scenario: 標錯了變更

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者從選單選 `add-team-invites`
- **THEN** 左欄與終端機卡的名稱在 1 秒內換成 `add-team-invites`，`t18k` 繼續工作

#### Scenario: 還沒標記

- **WHEN** `t21c` 沒有變更的標籤，使用者打開選單
- **THEN** 勾選的是「不標記」，選一個變更後左欄的名稱換成那個變更

#### Scenario: 不標記

- **WHEN** `t18k` 在專案的主資料夾做 `bulk-export`，使用者從選單選「不標記」
- **THEN** 選單勾選「不標記」，看板上 `bulk-export` 的卡片不再列出 `t18k`，`t18k` 繼續工作

#### Scenario: 專案沒有 Speclink

- **WHEN** agent 屬於沒有 Speclink 的專案
- **THEN** 終端機卡上方沒有這個選單

#### Scenario: 離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的 agent `t17p`，它在清單以外的 `/work/playground` 裡
- **THEN** 終端機卡上方沒有這個選單，名稱、編號與狀態照舊

#### Scenario: 貼不上標籤

- **WHEN** 使用者選了變更，但 herdr-core 回報失敗
- **THEN** 名稱不變，畫面說明原因


<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 把圖片拖進終端機

使用者把圖片拖進終端機卡放開時，Speclink Herd SHALL 把圖片存到那個終端機旁邊，再把檔案路徑貼進去，和貼上圖片相同。支援 PNG、JPEG、GIF 與 WebP，每張上限是 8 MB。一次拖好幾張時 SHALL 依序貼進去。還沒處理完又拖了別的東西，因此沒有貼進去的，畫面 SHALL 說明要再拖一次。

沒有貼成的 SHALL 寫出每一張的檔名與原因。都處理完之後再拖一次時，之前的說明 SHALL 先收起來；還沒處理完就又拖的 SHALL 接著用同一則，同一張只列一次。說明被使用者關掉或換成別的內容之後，SHALL 只列在那之後才處理完的那幾次拖放。

拖著東西經過終端機卡時，卡片 SHALL 標示可以放開。對話框開著時 SHALL NOT 接受拖放。貼進去後 SHALL NOT 代替使用者送出。

#### Scenario: 拖截圖後的縮圖

- **WHEN** 使用者截圖後，把螢幕角落的縮圖拖進 `t17p` 的 Claude Code
- **THEN** 輸入框出現那張圖片的檔案路徑，agent 讀得到，還沒有送出；原本的檔案之後被移走也不影響

#### Scenario: 不是支援的圖片

- **WHEN** 使用者把一個 PDF 拖進終端機
- **THEN** 終端機沒有收到任何內容，畫面說明只能拖這四種圖片

#### Scenario: 圖片太大

- **WHEN** 使用者拖進兩張圖片，其中一張是 9 MB
- **THEN** 另一張的路徑照常貼進去，畫面說明有一張超過 8 MB

#### Scenario: 正在重新連線

- **WHEN** 終端機正在重新連線，使用者把圖片拖進去
- **THEN** 終端機沒有收到任何內容，畫面說明要等連線恢復，並寫出檔名

#### Scenario: 連線恢復後再拖一次

- **WHEN** 畫面還寫著要等連線恢復，連線已經恢復，使用者再把同一張圖片拖進去
- **THEN** 輸入框出現圖片的檔案路徑，之前的說明收起來

<!-- @trace
source: add-herd-drag-and-drop
updated: 2026-12-25T14:13:11+08:00
-->

---
### Requirement: 從終端機卡回到專案

終端機卡上方的最左邊 SHALL 有返回的按鈕，按下後和點左欄的專案相同。按鈕 SHALL 寫出會回到哪裡：

| 專案 | 按鈕的字 |
| --- | --- |
| 有看板，上次選的檢視是看板、路線圖或手動驗收 | 那個檢視的名稱 |
| 沒有看板 | Agent |

沒有看板的專案 SHALL 停在「Agent」，不論使用者有沒有選過「先不用，只開 agent」。

返回時終端機裡的程式 SHALL NOT 中斷。鍵盤焦點 SHALL 移到主區上方正在看的那一頁。

#### Scenario: 回到看板

- **WHEN** 使用者從 `acme-web` 的看板進入 `t17p`，再按左上角的「看板」
- **THEN** 主區是 `acme-web` 的看板，捲動位置不變，`t17p` 繼續工作

#### Scenario: 從路線圖進來

- **WHEN** 使用者在路線圖點 `t18k` 進入它的終端機
- **THEN** 左上角寫「路線圖」，按下後回到路線圖

#### Scenario: 沒有 Speclink 的專案

- **WHEN** 使用者進入 `docs-site` 的 `t1b8`，那個專案沒有 Speclink，也還沒選過「先不用，只開 agent」
- **THEN** 左上角寫「Agent」，按下後是 `docs-site` 的 agent 清單，鍵盤焦點在「Agent」

#### Scenario: 沒有連線時

- **WHEN** Speclink Herd 和核心的連線中斷，使用者正在看 `t17p`
- **THEN** 返回的按鈕停用，滑鼠提示說明現在沒有連線，主區仍是 `t17p` 的終端機

<!-- @trace
source: align-herd-agent-view
updated: 2026-12-26T02:42:10+08:00
-->