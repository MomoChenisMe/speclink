## MODIFIED Requirements

### Requirement: 選模型與思考程度
<!-- BEFORE: 「＋」的小箭頭可以替每一種認得的 agent 選 -->

設定的「Agent」SHALL 可以替列在那裡的每一種認得的 agent 選模型與思考程度；「＋」的小箭頭 SHALL 可以替預設的那一種選。兩個地方改的是同一份。選擇 SHALL 立刻保存，並在重開後保留。

兩項都 SHALL 有「照 agent 的預設」，這是一開始的選擇。使用者自己加的 agent 與一般終端機 SHALL NOT 列出這兩項；預設的是使用者自己加的 agent 時，「＋」的小箭頭也 SHALL NOT 列出。

「＋」的小箭頭裡兩項各有自己的子選單。模型的清單還在讀取或取不到時，只打開「思考程度」也 SHALL 說明。

#### Scenario: 從「＋」選

- **WHEN** 預設的是 Claude Code，使用者在「＋」的小箭頭把模型選成 `opus`、思考程度選成「高」
- **THEN** 設定的「Agent」也是這兩個值，重開 app 後不變

#### Scenario: 各記一份

- **WHEN** Claude Code 選了 `opus`，再看 Codex
- **THEN** Codex 仍是「照 agent 的預設」

#### Scenario: 換了預設

- **WHEN** Claude Code 選了 `opus`、Codex 沒有選過，使用者在「＋」的小箭頭把預設改成 Codex
- **THEN** 同一個選單的「模型」換成「照 agent 的預設」，Claude Code 仍記著 `opus`

#### Scenario: 清單還在讀取時打開「思考程度」

- **WHEN** 預設的是 Codex、選的模型只支援部分思考程度，模型的清單還沒讀過，使用者在「＋」的小箭頭直接打開「思考程度」
- **THEN** 選單寫「讀取中…」；讀到之後說明消失，只留下那個模型支援的

#### Scenario: 存不起來

- **WHEN** 設定檔不能寫入
- **THEN** 選擇恢復成原本的值，畫面說明原因
