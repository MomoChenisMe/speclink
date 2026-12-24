## Purpose

Speclink Herd 裡查資料的地方：專案主區上方的四頁導覽、規格、手冊與已封存三頁，以及不離開終端機就能查規格和手冊。邊界在於此 capability 不含「變更」頁的內容、跨專案的搜尋，也不提供任何編輯規格或手冊的功能。

## ADDED Requirements

### Requirement: 專案主區的四頁

有 Speclink 的專案，主區上方 SHALL 依序有「變更」「已封存」「規格」「手冊」四頁，圖示和 Speclink Desktop 相同。沒有 Speclink 的專案 SHALL NOT 有這四頁。

點左欄的專案名稱 SHALL 打開「變更」。在四頁之間切換時，每一頁 SHALL 保留捲動位置與搜尋文字。

#### Scenario: 切換頁面

- **WHEN** 使用者在「規格」搜尋 `export`、切到「手冊」，再切回「規格」
- **THEN** 仍是搜尋 `export` 的結果

#### Scenario: 從終端機回來

- **WHEN** 使用者在「手冊」時點左欄的 `t17p`，再點專案名稱
- **THEN** 主區是「變更」

#### Scenario: 專案沒有手冊

- **WHEN** 使用者打開「手冊」，專案還沒有產生過手冊
- **THEN** 說明還沒有手冊與怎麼產生，並提供「請 agent 產生手冊」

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

### Requirement: 從文件連到相關的內容

變更的詳情裡，已經有正式規格的能力 SHALL 可以打開那一份規格。規格的詳情 SHALL 可以打開改過它的已封存變更。手冊每一頁的出處 SHALL 可以打開對應的規格。回去的按鈕 SHALL 回到上一個看的地方。

#### Scenario: 從手冊查到以前的變更

- **WHEN** 使用者在手冊點出處 `api-rate-limit`，再點改過它的變更，按兩次回去
- **THEN** 主區是原本那一頁手冊，捲動位置不變

### Requirement: 請 agent 重生過期的手冊

手冊的某一頁過期時，提示框 SHALL 有「請 agent 重生這一頁」。按下後 SHALL 開一個新的 agent 執行手冊的技能，範圍是那一頁，主區 SHALL 停在手冊。

重生時提示框 SHALL 寫出是哪個 agent 在做，按鈕 SHALL 停用；寫好後提示框 SHALL 消失。專案沒有手冊的技能時 SHALL 說明要安裝哪一份。

#### Scenario: 重生一頁

- **WHEN** 手冊的「匯出」一頁過期，使用者按「請 agent 重生這一頁」
- **THEN** 開了一個新的 agent，提示框寫出它的編號；寫好後內容更新，提示框消失

#### Scenario: agent 中途停下來

- **WHEN** 重生的 agent 還沒寫好就結束
- **THEN** 提示框還在，按鈕可以再按

### Requirement: 在右欄查規格和手冊

終端機旁邊的右欄 SHALL 有「查規格和手冊」。按下後右欄 SHALL 換成一個搜尋框與這個專案的規格、手冊清單，點其中一份就在右欄顯示它。再按一次 SHALL 回到 agent 正在做的變更或討論，停在原本的文件。

在這裡選取的文字也 SHALL 可以交給 agent。

#### Scenario: 回答問題前查規格

- **WHEN** `t17p` 問到頻率限制，使用者按「查規格和手冊」、輸入 `rate`、點 `api-rate-limit`
- **THEN** 右欄是那份規格，終端機的內容與輸入到一半的文字不變；再按一次後右欄回到 `bulk-export` 的任務

#### Scenario: 找不到

- **WHEN** 輸入的文字沒有符合的規格或手冊
- **THEN** 清單說明沒有符合的項目，並可以清掉文字
