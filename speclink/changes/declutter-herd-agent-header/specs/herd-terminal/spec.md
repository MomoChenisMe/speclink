## ADDED Requirements

### Requirement: 右欄已經寫出名稱時，終端機卡不再寫一次

右欄的標題寫著 agent 標記的變更或討論時，終端機卡上方 SHALL NOT 寫名稱。其他時候 SHALL 寫出名稱：

| 右欄 | 終端機卡上方的名稱 |
| --- | --- |
| 是 agent 標記的變更或討論，包括已經封存或還沒建立的 | 不寫 |
| 是看板清單，或從清單打開的一項 | 寫 |
| 是「查規格和手冊」 | 寫 |
| 收起來，或視窗放不下 | 寫 |
| 這個終端機沒有右欄 | 寫 |

圖示、編號、正在做的事與狀態 SHALL 一直都在，不受右欄影響。

#### Scenario: 收起再打開右欄

- **WHEN** `t18k` 標記的是 `bulk-export`，右欄開著；使用者收起右欄，再打開
- **THEN** 開著時終端機卡上方沒有 `bulk-export`，右欄的標題是 `bulk-export`；收起時終端機卡上方在編號前面寫出 `bulk-export`；再打開後又只有右欄寫

#### Scenario: 查規格的時候

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者在右欄按「查規格和手冊」
- **THEN** 終端機卡上方寫出 `bulk-export`；再按一次回到 `bulk-export` 之後，終端機卡上方不寫

#### Scenario: 旁邊是看板清單

- **WHEN** `t21c` 還沒有標記，名稱是「Claude Code」，使用者在右邊的看板清單打開 `docs-links`
- **THEN** 終端機卡上方寫「Claude Code」，右欄的標題是 `docs-links`

#### Scenario: 開始做之後

- **WHEN** `t21c` 旁邊是看板清單，它標記了 `add-export-queue`
- **THEN** 1 秒內右欄的標題是 `add-export-queue`，終端機卡上方不寫名稱，輸入沒有中斷

#### Scenario: 視窗縮小

- **WHEN** `t18k` 標記的是 `bulk-export`，右欄開著，使用者把視窗縮到放不下兩邊
- **THEN** 右欄收起，終端機卡上方寫出 `bulk-export`

---
### Requirement: 標題列用完之後焦點回到終端機

下列情況之後，鍵盤焦點 SHALL 移到終端機的輸入區，SHALL NOT 落到頁面的最前面：

- 使用者在名稱的選單選了一項，不論選單在終端機卡上方或右欄的標題
- 「中斷」因為 agent 停下來而消失，而焦點還在它上面

使用者關掉選單、沒有選任何一項時，焦點 SHALL 回到名稱。選單的按鍵 SHALL NOT 送進終端機。

#### Scenario: 用鍵盤換標記

- **WHEN** 使用者用鍵盤打開 `t18k` 的名稱選單，移到 `add-team-invites` 後按 Enter
- **THEN** 標記換成 `add-team-invites`，焦點在 `t18k` 的終端機，終端機沒有收到任何按鍵

#### Scenario: 沒有選就關掉

- **WHEN** 使用者打開名稱的選單，再按 Esc
- **THEN** 選單關閉，標記不變，焦點在名稱上

#### Scenario: 用鍵盤中斷

- **WHEN** 焦點在「中斷」上，使用者按 Enter，agent 停了下來
- **THEN** 「中斷」消失，焦點在終端機

#### Scenario: 焦點在別的地方

- **WHEN** 使用者在右欄選取了一段文字，agent 自己做完了，「中斷」消失
- **THEN** 選取的文字與「交給 agent」都還在

## MODIFIED Requirements

### Requirement: 終端機卡上方顯示身分與在做的變更

<!-- BEFORE: 有變更或討論的標籤時，上方一律顯示它的名稱 -->

終端機卡的上方 SHALL 顯示圖示、編號與正在做的事。agent 的標籤上有變更或討論時，上方 SHALL 也顯示它的名稱；右欄已經寫出時，照「右欄已經寫出名稱時，終端機卡不再寫一次」。

下列情況 SHALL NOT 顯示變更或討論的名稱：

- agent 沒有變更或討論的標籤
- 一般終端機，不論有沒有標籤

#### Scenario: 正在做一個變更

- **WHEN** 右欄收著，agent `t18k` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`
- **THEN** 上方寫出 `t18k`、「實作」與變更名稱 `bulk-export`

#### Scenario: 中途換了變更

- **WHEN** 右欄收著，使用者正在看 agent `t18k`，它的標籤從 `bulk-export` 換成 `add-team-invites`
- **THEN** 上方在 1 秒內換成 `add-team-invites`

#### Scenario: 貼了標籤的一般終端機

- **WHEN** 一般終端機 `t24q` 開啟時取名為 `dev-server`，標籤是 `speclink.change=bulk-export`
- **THEN** 上方寫出 `dev-server` 與 `t24q`，沒有 `bulk-export`

---
### Requirement: 中斷 agent

<!-- BEFORE: 「中斷」一直都在，agent 沒有在工作時不能按 -->

agent 工作中時，終端機卡 SHALL 有「中斷」按鈕；其他時候 SHALL NOT 有。按下後 SHALL 告訴使用者 agent 有沒有真的停下來。

- 按下之後等結果時，以及沒有連線時，按鈕 SHALL 停用
- 按鈕出現或消失時，它右邊的按鈕 SHALL NOT 移動

#### Scenario: 中斷成功

- **WHEN** agent 正在工作，使用者按「中斷」，agent 停了下來
- **THEN** 左欄的狀態不再是「工作中」，終端機卡上沒有「中斷」

#### Scenario: 沒有停下來

- **WHEN** 使用者按「中斷」，10 秒內 agent 仍在工作
- **THEN** 畫面說明它還沒停下來，按鈕可以再按一次

#### Scenario: 閒著的 agent

- **WHEN** 使用者打開一個閒著的 agent，之後它開始工作
- **THEN** 一開始沒有「中斷」；開始工作後 1 秒內出現在「打開資料夾」的左邊，「打開資料夾」與關閉的位置不變

#### Scenario: 一般終端機

- **WHEN** 使用者打開一般終端機
- **THEN** 終端機卡上沒有「中斷」

---
### Requirement: 終端機卡上方和左欄寫同一個名稱

<!-- BEFORE: 狀態寫在最右邊、關閉按鈕的左邊，和正在做的事分開 -->

終端機卡上方在返回的按鈕之後 SHALL 依序是圖示、粗體的名稱、編號、正在做的事與狀態。正在做的事與狀態 SHALL 寫在一起，中間以「·」隔開；沒有狀態的終端機 SHALL 只寫正在做的事。

圖示、名稱、編號與狀態圓點 SHALL 和左欄的那一列相同。左欄只用圖示與圓點表示的，這裡 SHALL 仍然寫出文字：正在做的事與狀態。右欄已經寫出名稱時不寫名稱，照「右欄已經寫出名稱時，終端機卡不再寫一次」。

放不下時 SHALL 截短名稱與正在做的事，滑鼠停在上面 SHALL 看得到全文；編號與狀態 SHALL NOT 截短。

#### Scenario: 對照左欄

- **WHEN** 右欄收著，左欄的 `t18k` 那一列寫著 `bulk-export` 與 `4/15`，正在「實作」，狀態是藍色的轉圈圈，使用者點它
- **THEN** 終端機卡上方在返回的按鈕之後，依序是圖示、`bulk-export`、`t18k`、「實作」、「·」、藍色的轉圈圈與「工作中」

#### Scenario: 旁邊寫了名稱

- **WHEN** `t18k` 正在「實作」`bulk-export`，右欄開著，標題是 `bulk-export`
- **THEN** 終端機卡上方在返回的按鈕之後，依序是圖示、`t18k` 與「實作 · 工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」

#### Scenario: agent 回報很長的訊息

- **WHEN** `t21c` 沒有標記，回報的訊息比標題列還長，狀態是工作中
- **THEN** 訊息被截短，後面的「工作中」、編號與右邊的按鈕都完整

#### Scenario: 沒有狀態的終端機

- **WHEN** 使用者打開一般終端機 `dev-server`，它正在執行 `zsh`
- **THEN** 上方寫出 `dev-server`、編號與 `zsh`，沒有「·」、圓點與狀態文字

---
### Requirement: 複製編號

<!-- BEFORE: 編號是文字，複製按鈕是它旁邊的圖示 -->

終端機卡上方的編號 SHALL 本身就是複製的按鈕，按下後剪貼簿 SHALL 是那個編號。編號的樣子 SHALL 和左欄的相同，旁邊 SHALL NOT 另外有複製圖示。滑鼠提示與無障礙名稱 SHALL 是「複製編號」。

複製成功時，編號的位置 SHALL 短暫換成打勾，它的寬度 SHALL NOT 改變。

#### Scenario: 把編號告訴另一個 agent

- **WHEN** 使用者按 `t18k`，再到另一個終端機貼上
- **THEN** 貼上的文字是 `t18k`，按鈕曾短暫顯示已複製

#### Scenario: 複製失敗

- **WHEN** 剪貼簿不能用，使用者按 `t18k`
- **THEN** 編號不變，沒有顯示已複製

#### Scenario: 換到別的終端機

- **WHEN** 使用者按 `t18k` 複製編號，打勾還在時換到 `t21c`
- **THEN** 上方寫 `t21c`，沒有打勾

---
### Requirement: 從終端機卡換掉標記的變更

<!-- BEFORE: 選單是名稱與編號後面另一顆寫著變更名稱的按鈕，一直在終端機卡上方 -->

agent 的名稱 SHALL 是換標記的選單：名稱後面有小箭頭，按名稱就打開。選單 SHALL 列出這個專案還沒封存的變更與「不標記」，並勾選目前的。名稱寫在右欄的標題時，選單 SHALL 在那裡（`herd-side-detail`）；SHALL NOT 另外有一顆標記的按鈕。

選擇後 SHALL 只改這個 agent 的標籤，SHALL NOT 改變任何檔案，也 SHALL NOT 影響 agent 正在做的事。

下列情況 SHALL NOT 有這個選單，名稱是一般文字，沒有小箭頭：

- 一般終端機
- 專案沒有 Speclink，或讀不到它的變更
- agent 離開了專案的資料夾（`herd-app`）
- 沒有連線

標記了討論的 agent 換成變更時，SHALL 清掉討論的標籤。

選「不標記」時 SHALL 清掉變更、討論與 `speclink.focus` 的標籤，原本就勾著「不標記」、但還有 `speclink.focus` 時也一樣。工作資料夾在某個變更的 worktree 裡時，那個變更的卡片仍會列出它。

#### Scenario: 標錯了變更

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者從選單選 `add-team-invites`
- **THEN** 左欄與選單所在的名稱在 1 秒內換成 `add-team-invites`，`t18k` 繼續工作

#### Scenario: 還沒標記

- **WHEN** `t21c` 沒有變更的標籤，使用者按終端機卡上方的名稱
- **THEN** 勾選的是「不標記」，選一個變更後左欄的名稱換成那個變更

#### Scenario: 不標記

- **WHEN** `t18k` 在專案的主資料夾做 `bulk-export`，使用者從選單選「不標記」
- **THEN** 選單勾選「不標記」，看板上 `bulk-export` 的卡片不再列出 `t18k`，`t18k` 繼續工作

#### Scenario: 專案沒有 Speclink

- **WHEN** agent 屬於沒有 Speclink 的專案
- **THEN** 終端機卡上方沒有這個選單，名稱是一般文字

#### Scenario: 離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的 agent `t17p`，它在清單以外的 `/work/playground` 裡
- **THEN** 終端機卡上方沒有這個選單，名稱、編號與狀態照舊

#### Scenario: 連線中斷

- **WHEN** 使用者正在看 `t18k`，Speclink Herd 和核心的連線中斷，之後接回來
- **THEN** 中斷時名稱還在，沒有小箭頭，按了沒有反應；接回來後又可以打開選單

#### Scenario: 貼不上標籤

- **WHEN** 使用者選了變更，但 herdr-core 回報失敗
- **THEN** 名稱不變，畫面說明原因
