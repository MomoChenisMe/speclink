# herd-agent-models Specification

## Purpose

Speclink Herd 開新的 agent 時要用哪個模型與思考程度：從「＋」的選單或設定選，每種 agent 各記一份，之後開的都照著用。邊界在於此 capability 不含開哪一種 agent、已經開著的 agent 要不要換模型，也不含專案設定裡子代理的模型。

## Requirements

### Requirement: 選模型與思考程度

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


<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 開新的 agent 時帶上選擇

從「＋」、快捷鍵、專案頁或看板開的 agent SHALL 使用選過的模型與思考程度。沒選的那一項 SHALL NOT 帶任何參數。改變選擇 SHALL NOT 影響已經開著的 agent。

選過任何一項的 agent 沒有開起來時，說明 SHALL 提到可能是選的模型或思考程度不能用。

#### Scenario: 只選了模型

- **WHEN** 使用者只選了 Pi 的模型，再按「＋」開 Pi
- **THEN** 它用選到的模型開啟，思考程度是 Pi 自己的預設

#### Scenario: 都沒選

- **WHEN** 使用者沒有選過 Codex 的任何一項
- **THEN** 開啟的指令和沒有這個功能時相同

#### Scenario: 從看板開工

- **WHEN** 預設的 agent 是 Claude Code，選了 `opus`，使用者按卡片的「開工」
- **THEN** 新的 agent 用 `opus` 開始實作

#### Scenario: agent 不認得這個模型

- **WHEN** 使用者自己填的模型名稱不存在，agent 仍然開著
- **THEN** 終端機裡看得到那個 agent 自己的說明，Speclink Herd 不更動使用者的選擇

#### Scenario: agent 因為選的模型一開就結束

- **WHEN** 使用者替 Pi 填的模型名稱不存在，Pi 一開就以錯誤結束
- **THEN** 畫面說明沒有開起來，並提到可能是選的模型或思考程度不能用；Speclink Herd 不更動使用者的選擇


<!-- @trace
source: add-herd-agent-models
updated: 2026-12-25T03:30:55+08:00
-->

---
### Requirement: 模型的清單

可以選的模型 SHALL 向那一種 agent 取得；它沒有提供清單時，SHALL 列出它公開的別名。思考程度 SHALL 只列出那一種 agent 接受的值；清單有寫明模型支援哪些值時，SHALL 只列出那幾個；已經選了、而模型不支援的那一個 SHALL 仍然列出，並標示這個模型不支援。

取得清單時 SHALL 先可以使用其他選項。取不到時 SHALL 說明，並仍然可以自己填。

#### Scenario: 打開選單

- **WHEN** 使用者第一次打開 Codex 的模型選單
- **THEN** 列出 Codex 回報的模型；讀取期間「照 agent 的預設」與「自己填」可以用

#### Scenario: 還沒登入

- **WHEN** Pi 還沒登入任何服務，沒有回報模型
- **THEN** 說明沒有取得清單，並可以自己填

#### Scenario: 選過的模型不在清單裡

- **WHEN** 使用者選過的模型已經從清單消失
- **THEN** 它仍然顯示為目前的選擇，並標示不在清單裡

#### Scenario: 選過的思考程度，模型不支援

- **WHEN** Codex 已經選了只支援到「最高」的模型，使用者在讀取清單期間選了 `ultra`，之後清單回來
- **THEN** `ultra` 仍然顯示為目前的選擇，並標示這個模型不支援；沒有選的其他不支援的值不列出


<!-- @trace
source: add-herd-agent-models
updated: 2026-12-25T03:30:55+08:00
-->

---
### Requirement: 自己填模型名稱

每一種 agent 的模型 SHALL 可以自己填名稱。空白的 SHALL 當成「照 agent 的預設」；含有空白字元、以 `-` 開頭，或超過 200 個字的 SHALL 拒絕並說明原因。

#### Scenario: 剛推出的模型

- **WHEN** 使用者替 Claude Code 填 `claude-next-preview` 並確認
- **THEN** 之後開的 Claude Code 都用這個名稱

#### Scenario: 填了參數

- **WHEN** 使用者填 `--dangerously-skip-permissions`
- **THEN** 不接受，說明這裡只能填模型名稱


<!-- @trace
source: add-herd-agent-models
updated: 2026-12-25T03:30:55+08:00
-->

---
### Requirement: 重新打開時沿用原本的模型

重新打開剛關掉的 agent 時，SHALL 使用它當初開啟時的模型與思考程度，不使用後來改過的選擇。

#### Scenario: 中途改了選擇

- **WHEN** `t17p` 用 `opus` 開啟，使用者改選 `sonnet` 後關掉它再重新打開
- **THEN** 重新打開的用 `opus`，之後按「＋」開的用 `sonnet`

<!-- @trace
source: add-herd-agent-models
updated: 2026-12-25T03:30:55+08:00
-->