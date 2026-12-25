# herd-document-pages Specification

## Purpose

Speclink Herd 裡查資料的地方：專案主區上方的四頁導覽、規格、手冊與已封存三頁，以及不離開終端機就能查規格和手冊。邊界在於此 capability 不含「變更」頁的內容、跨專案的搜尋，也不提供任何編輯規格或手冊的功能。

## Requirements

### Requirement: 專案主區的四頁

規格在本機的專案，主區上方 SHALL 依序有「變更」「已封存」「規格」「手冊」四頁，圖示和 Speclink Desktop 相同。「已封存」旁邊 SHALL 寫出已封存的變更數；還沒讀到或讀不到時 SHALL NOT 寫數量。沒有 Speclink 的專案 SHALL NOT 有這四頁。

點左欄的專案名稱 SHALL 打開「變更」。在四頁之間切換時，每一頁 SHALL 保留捲動位置與搜尋文字。

#### Scenario: 切換頁面

- **WHEN** 使用者在「規格」搜尋 `export`、切到「手冊」，再切回「規格」
- **THEN** 仍是搜尋 `export` 的結果

#### Scenario: 從終端機回來

- **WHEN** 使用者在「手冊」時點左欄的 `t17p`，再點專案名稱
- **THEN** 主區是「變更」

#### Scenario: 封存一個變更

- **WHEN** `acme-web` 有 7 個已封存的變更，agent 又封存了 `add-team-invites`
- **THEN** 「已封存」旁邊的數量在 2 秒內從 7 變成 8，不必切到那一頁

#### Scenario: 專案沒有手冊

- **WHEN** 使用者打開「手冊」，專案還沒有產生過手冊
- **THEN** 說明還沒有手冊與怎麼產生，並提供「請 agent 產生手冊」


<!-- @trace
source: restyle-herd-project-view
updated: 2026-12-26T01:42:58+08:00
-->

---
### Requirement: 三頁的內容照 Desktop

規格、手冊與已封存的清單、順序、搜尋框、分頁與點進去的詳情 SHALL 和 Speclink Desktop 相同。檔案改變時 SHALL 在 2 秒內更新。

三頁 SHALL 只能看。

#### Scenario: 找一份規格

- **WHEN** 使用者在「規格」搜尋 `rate`，點 `api-rate-limit`
- **THEN** 主區是它的詳情，列出每條需求與情境；左上角回到清單，搜尋文字還在

#### Scenario: 看以前的變更

- **WHEN** 使用者在「已封存」點一個變更
- **THEN** 看得到它的提案、設計、任務、規格與品質關卡的紀錄，沒有任何可以按的寫入動作

#### Scenario: 剛封存

- **WHEN** 「已封存」開著時，agent 封存了 `cleanup-api-errors`
- **THEN** 它出現在清單最上面

#### Scenario: 讀不到一份規格

- **WHEN** 規格的檔案不能讀取
- **THEN** 那一份的詳情說明原因，其他規格照常可看


<!-- @trace
source: add-herd-document-pages
updated: 2026-12-25T13:13:26+08:00
-->

---
### Requirement: 從文件連到相關的內容

變更的詳情裡，已經有正式規格的能力 SHALL 可以打開那一份規格。規格的詳情 SHALL 可以打開改過它的已封存變更。手冊每一頁的出處 SHALL 可以打開對應的規格。回去的按鈕 SHALL 回到上一個看的地方：是四頁之一時，捲動位置與搜尋文字 SHALL 不變，中途打開過設定或專案設定時 MAY 從頭開始；是另一份詳情時 SHALL 回到那一份，並 MAY 從頭顯示。

#### Scenario: 從手冊查到以前的變更

- **WHEN** 使用者在手冊點出處 `api-rate-limit`，再點改過它的變更，按兩次回去
- **THEN** 主區是原本那一頁手冊，捲動位置不變


<!-- @trace
source: add-herd-document-pages
updated: 2026-12-25T13:13:26+08:00
-->

---
### Requirement: 請 agent 重生過期的手冊

手冊的某一頁過期時，提示框 SHALL 有「請 agent 重生這一頁」。按下後 SHALL 開一個新的 agent 執行手冊的技能，範圍是那一頁，主區 SHALL 停在手冊。交給它的指令 SHALL 寫明其他頁都不要改，包括首頁與「本手冊的來源」：手冊的技能平常會連帶更新這兩頁。

重生時提示框 SHALL 寫出是哪個 agent 在做，按鈕 SHALL 停用；寫好後提示框 SHALL 消失。專案沒有手冊的技能時 SHALL 說明要安裝哪一份。

新開的 agent 還沒開始做時閒著，SHALL NOT 當成停下來；過了 30 秒還沒開始時，按鈕 SHALL 可以再按。不知道 agent 在寫哪一頁時，例如 app 重開之後，提示框 SHALL 只寫出是哪個 agent 在寫手冊，按鈕 SHALL 照常可以按。

agent 開不起來時 SHALL 在按鈕旁邊說明原因；使用者已經換到別的地方時，SHALL 以提示說明。

#### Scenario: 重生一頁

- **WHEN** 手冊的「匯出」一頁過期，使用者按「請 agent 重生這一頁」
- **THEN** 開了一個新的 agent，它收到的指令是只重生這一頁、其他頁都不要改，提示框寫出它的編號；寫好後內容更新，提示框消失

#### Scenario: agent 中途停下來

- **WHEN** 重生的 agent 還沒寫好就結束
- **THEN** 提示框還在，按鈕可以再按

#### Scenario: 剛開好，還沒開始做

- **WHEN** 重生的 agent 剛開好，正在啟動而顯示閒著
- **THEN** 提示框仍寫出它正在重生這一頁，按鈕停用；它開始做之後閒下來，按鈕才可以再按

#### Scenario: 換到別頁之後才開不起來

- **WHEN** 使用者按「請 agent 重生這一頁」、馬上換到手冊的另一頁，agent 之後開不起來
- **THEN** 出現提示說明原因


<!-- @trace
source: add-herd-document-pages
updated: 2026-12-25T13:13:26+08:00
-->

---
### Requirement: 在右欄查規格和手冊

終端機旁邊的右欄 SHALL 有「查規格和手冊」。按下後右欄 SHALL 換成一個搜尋框與這個專案的規格、手冊清單，點其中一份就在右欄顯示它。再按一次 SHALL 回到 agent 正在做的變更或討論，停在原本的文件；agent 沒有標記時 SHALL 回到看板清單，或從清單打開的那一項。

搜尋 SHALL 比對規格的名稱與說明，以及手冊的標題、分區與關鍵字。從手冊的出處打開規格後，回去的按鈕 SHALL 回到那一頁手冊，並 MAY 從頭顯示。正在看的那一頁手冊不在了時，SHALL 說明找不到，SHALL NOT 換成別的頁。

右欄因為視窗變窄而收起、變寬後再出現時，SHALL NOT 把輸入焦點從終端機移走。

在這裡選取的文字也 SHALL 可以交給 agent。

#### Scenario: 回答問題前查規格

- **WHEN** `t17p` 問到頻率限制，使用者按「查規格和手冊」、輸入 `rate`、點 `api-rate-limit`
- **THEN** 右欄是那份規格，終端機的內容與輸入到一半的文字不變；再按一次後右欄回到 `bulk-export` 的任務

#### Scenario: 找不到

- **WHEN** 輸入的文字沒有符合的規格或手冊
- **THEN** 清單說明沒有符合的項目，並可以清掉文字

#### Scenario: 正在看的手冊頁被刪除

- **WHEN** 右欄開著手冊的「匯出」一頁，那一頁的檔案被刪除
- **THEN** 右欄說明找不到這一頁手冊，回去的按鈕回到清單

#### Scenario: 旁邊是看板清單

- **WHEN** `t21c` 還沒有標記，右邊是看板清單，使用者按「查規格和手冊」，看完再按一次
- **THEN** 右欄回到看板清單，停在原本的捲動位置


<!-- @trace
source: add-herd-side-board
updated: 2026-12-26T07:05:31+08:00
-->

---
### Requirement: 主區上方只有一列

打開專案時，主區上方 SHALL 只有一列：左邊是這個專案的頁面，右邊是這個專案的動作。專案的名稱與路徑 SHALL NOT 寫在這一列；名稱在左欄，路徑在左欄的滑鼠提示裡。

| 專案的狀態 | 左邊 | 右邊 |
| --- | --- | --- |
| 規格在本機 | 變更、已封存、規格、手冊 | 技能、專案設定 |
| 沒有 Speclink，或只有規格資料夾 | Agent、Speclink | 技能、開預設的 agent |
| 規格在團隊的伺服器上，或找不到資料夾 | Agent | 技能、開預設的 agent |
| 設定檔讀不懂 | Agent | 技能、專案設定、開預設的 agent |

打開整頁詳情時，這一列 SHALL 換成返回與詳情的動作。按住這一列的空白處 SHALL 可以拖動視窗。

#### Scenario: 打開有 Speclink 的專案

- **WHEN** 使用者點左欄的 `acme-web`
- **THEN** 主區第一列左邊是四頁、右邊是「技能」「專案設定」，下一列就是「變更」的標題，沒有另一列寫 `acme-web` 與路徑

#### Scenario: 打開詳情再回來

- **WHEN** 使用者在路線圖點 `add-export-queue` 打開整頁詳情，再按返回
- **THEN** 詳情期間上方是返回與詳情的動作；回來後是四頁，停在路線圖

#### Scenario: 規格在團隊的伺服器上

- **WHEN** 使用者點規格在團隊伺服器上的 `acme-api`
- **THEN** 左邊只有「Agent」，右邊有開預設的 agent 的按鈕，沒有「專案設定」

<!-- @trace
source: restyle-herd-project-view
updated: 2026-12-26T01:42:58+08:00
-->