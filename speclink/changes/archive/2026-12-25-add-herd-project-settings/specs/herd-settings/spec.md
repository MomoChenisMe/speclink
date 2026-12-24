## MODIFIED Requirements

### Requirement: 從左欄下方打開設定

左欄下方 SHALL 有「設定」。打開後主區 SHALL 換成設定頁，左欄 SHALL 維持可見並持續更新。

按「完成」或 Esc SHALL 離開設定。正在輸入文字，或對話框、選單開著時，按 Esc SHALL NOT 離開。

#### Scenario: 打開設定時仍看得到誰在等

- **WHEN** 使用者打開設定，這時某個 agent 開始等使用者回答
- **THEN** 左欄那一列變成橘色，使用者點它就離開設定並進入那個 agent

#### Scenario: 離開設定

- **WHEN** 使用者正在看 `t17p`，打開設定後按「完成」或 Esc
- **THEN** 主區回到 `t17p`

#### Scenario: 打字時按 Esc

- **WHEN** 使用者在設定裡輸入自己的 agent 的名稱，打到一半按 Esc
- **THEN** 仍在設定裡，打到一半的名稱還在
