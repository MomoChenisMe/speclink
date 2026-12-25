## MODIFIED Requirements

### Requirement: 從左欄下方打開設定
<!-- BEFORE: 設定頁只換掉主區，左欄維持專案清單；用「完成」離開 -->
<!-- REMOVED-SCENARIO: 打開設定時仍看得到誰在等 -->

左欄下方 SHALL 有「設定」。打開後左欄 SHALL 換成設定的分類，主區 SHALL 換成目前那一類的內容。這時 SHALL NOT 顯示 agent 清單，拖資料夾進左欄也 SHALL NOT 加入專案；搜尋與跳到下一個在等的 agent SHALL 照常可以用。

左欄最上面 SHALL 有返回。按返回或 Esc SHALL 離開設定，回到打開前的畫面。正在輸入文字，或對話框、選單開著時，按 Esc SHALL NOT 離開。

#### Scenario: 設定開著時有 agent 開始等

- **WHEN** 使用者在 macOS 打開設定，這時 `t17p` 開始等使用者回答
- **THEN** 出現系統通知，Dock 的數字多一個；點通知就離開設定並進入 `t17p`

#### Scenario: 離開設定

- **WHEN** 使用者正在看 `t17p`，打開設定後按返回或 Esc
- **THEN** 左欄是專案清單，主區回到 `t17p`

#### Scenario: 打字時按 Esc

- **WHEN** 使用者在設定裡輸入自己的 agent 的名稱，打到一半按 Esc
- **THEN** 仍在設定裡，打到一半的名稱還在

### Requirement: 設定依分類分頁
<!-- BEFORE: 分類在主區的左側，沒有搜尋 -->

設定 SHALL 分成幾頁，左欄列出分類名稱與圖示，一次顯示一頁。沒有內容的分類 SHALL NOT 列出。

分類上方 SHALL 有「搜尋設定」，用分類的名稱與那一頁裡每一列的名稱過濾分類，不分大小寫。一個都沒有時 SHALL 說明沒有符合的設定。搜尋 SHALL NOT 換掉右側的內容。

#### Scenario: 切換分類

- **WHEN** 使用者在「一般」按「Herdr 用法」
- **THEN** 右側換成「Herdr 用法」的內容，左欄標示目前的分類

#### Scenario: 搜尋一項設定

- **WHEN** 使用者在「搜尋設定」輸入「外觀」
- **THEN** 左欄只剩「一般」，因為外觀在那一頁；按下去就看得到

#### Scenario: 找不到

- **WHEN** 使用者輸入「字型」，沒有任何一頁有這一項
- **THEN** 左欄說明沒有符合的設定，右側的內容不變
