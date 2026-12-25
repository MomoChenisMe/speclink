# herd-agent-guide Specification

## Purpose

Speclink Herd 寫進各種 agent 個人規則檔的「Herdr 用法」段落：什麼時候寫、寫到哪裡、怎麼更新、使用者怎麼看差異、還原與移除。邊界在於此 capability 只管成對標記中間的那一段，不管規則檔的其他內容，也不管專案裡的技能檔。

## Requirements

### Requirement: 第一次寫入前先取得同意

規則檔裡沒有「Herdr 用法」段落時，Speclink Herd SHALL 先顯示完整的內容與會寫入的檔案，使用者按下確認後才寫。使用者 SHALL 能逐一取消不想寫的 agent。

每一種已安裝的 agent 都還沒選過時，這是第一次開啟：對話框 SHALL 先列出找到了什麼，再列要寫入的內容，確認的按鈕是「加入並開始」。找到的 SHALL 包含連上的 herdr-core 版本、內建的 speclink，以及找到的 agent 名稱與數量。

使用者選「先不要」後，app SHALL NOT 再主動詢問那幾種 agent。還沒連上 herdr-core 時，app SHALL NOT 詢問。

#### Scenario: 同意寫入

- **WHEN** 電腦裝了 Claude Code 與 Codex，使用者第一次打開 Speclink Herd、連上 herdr-core 0.1.23，並在對話框按「加入並開始」
- **THEN** 對話框先寫出 hc 0.1.23、speclink 內建與找到 2 個 agent；按下後兩種 agent 的規則檔都多了這一段，畫面列出寫了哪兩個檔案

#### Scenario: 先不要

- **WHEN** 使用者在對話框選「先不要」，之後重開 app 三次
- **THEN** 沒有任何規則檔被建立或修改，對話框沒有再出現，設定頁仍可以打開開關

#### Scenario: 之後才裝了另一種 agent

- **WHEN** 使用者同意過 Claude Code，一週後安裝了 Pi 再打開 app
- **THEN** 對話框只詢問 Pi，沒有再列一次找到了什麼


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->

---
### Requirement: 寫到各 agent 的個人規則檔

app SHALL 只處理電腦上已安裝的 agent，並寫到下表的檔案。檔案或資料夾不存在時 SHALL 建立。

| Agent | 檔案 |
| --- | --- |
| Claude Code | `~/.claude/CLAUDE.md` |
| Codex | `~/.codex/AGENTS.md` |
| Pi | `~/.pi/agent/AGENTS.md` |
| Antigravity | `~/.gemini/config/AGENTS.md` |

使用者以 `CLAUDE_CONFIG_DIR` 或 `CODEX_HOME` 換了位置時，SHALL 使用換過的資料夾。

#### Scenario: 檔案不存在

- **WHEN** 電腦裝了 Claude Code 但沒有 `~/.claude/CLAUDE.md`，使用者同意寫入
- **THEN** app 建立該檔案，內容只有這一段

#### Scenario: 沒有安裝的 agent

- **WHEN** 電腦沒有安裝 Pi
- **THEN** app 不詢問 Pi，也不建立 `~/.pi`

#### Scenario: 規則檔是連結

- **WHEN** `~/.claude/CLAUDE.md` 是指向 `~/dotfiles/CLAUDE.md` 的連結，使用者同意寫入
- **THEN** 內容寫進 `~/dotfiles/CLAUDE.md`，`~/.claude/CLAUDE.md` 仍然是連結

#### Scenario: Codex 另有優先的規則檔

- **WHEN** `~/.codex/AGENTS.override.md` 有內容，Codex 因此不讀 `AGENTS.md`
- **THEN** 設定頁的 Codex 那一列說明這一段目前不會生效，以及是哪個檔案造成的


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 只動成對標記中間的文字

段落 SHALL 以一對標記包住，開頭的標記帶版本號。寫入、更新與移除時，標記以外的內容 SHALL 逐位元組不變。

#### Scenario: 保留使用者自己的規則

- **WHEN** 規則檔原本有 40 行使用者自己的內容，app 寫入後又更新了一次
- **THEN** 那 40 行的內容、順序與換行方式都和原本相同


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 有新內容時自動更新並通知

使用者同意過的 agent，檔案裡的版本比 app 帶的舊時，app 打開後 SHALL 自動換成新內容並通知使用者。通知 SHALL 提供「看差異」與「還原」。

內容沒有改變時，版本號 SHALL NOT 增加，app 也 SHALL NOT 通知。

#### Scenario: 自動更新

- **WHEN** 檔案裡是第 1 版，使用者打開帶著第 2 版的 app
- **THEN** 段落換成第 2 版，畫面通知更新了哪些檔案

#### Scenario: 還原

- **WHEN** 使用者在更新成第 2 版之後按「還原」
- **THEN** 段落回到更新前的內容；之後重開 app 也不會再換成第 2 版，直到 app 帶著第 3 版


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 不覆蓋不該動的段落

下列情況 app SHALL NOT 修改檔案，並在設定頁說明原因與可以怎麼做：

| 情況 | 說明 |
| --- | --- |
| 檔案裡的版本比 app 新 | 提示更新 Speclink Herd |
| 使用者改過這一段 | 讓使用者選「保留我的」或「換成新的」，並可以看差異 |
| 標記只剩一半、重複，或讀不出版本 | 指出是哪一種問題 |
| 檔案不是 UTF-8 文字，或沒有權限讀寫 | 說明讀寫失敗的原因 |

#### Scenario: 舊版 app 不蓋掉新內容

- **WHEN** 檔案裡是第 3 版，使用者打開帶著第 2 版的 app
- **THEN** 檔案不變，設定頁提示更新 Speclink Herd

#### Scenario: 使用者改過內容

- **WHEN** 使用者在這一段加了一行自己的規則，之後 app 帶來第 2 版
- **THEN** 檔案不變，app 請使用者選擇；選「保留我的」之後，同一版不再詢問

#### Scenario: 少了結尾的標記

- **WHEN** 規則檔裡有開頭標記，沒有結尾標記
- **THEN** 檔案不變，設定頁說明少了結尾的標記


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 每種 agent 各有開關

設定頁的「Herdr 用法」SHALL 列出已安裝的 agent、檔案位置、狀態與開關，並顯示目前的完整內容與版本。

打開開關 SHALL 寫入這一段；關掉 SHALL 移除這一段。關掉時，若檔案是 app 建立的而且沒有其他內容，SHALL 一併刪除檔案。

#### Scenario: 關掉其中一個

- **WHEN** 使用者關掉 Codex 的開關
- **THEN** `~/.codex/AGENTS.md` 不再有這一段，其他內容不變；Claude Code 的規則檔不受影響

#### Scenario: 關掉改過的段落

- **WHEN** 使用者改過這一段，然後關掉開關
- **THEN** app 先說明改過的內容也會移除，使用者確認後才移除


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 內容教 agent 怎麼在 Herdr 裡工作

寫入的內容 SHALL 是繁體中文，開頭 SHALL 說明只在 `HC_TERMINAL_ID` 有值時適用，並包含下列各項：

- 收到工作後先用 `hc label` 標記自己在做什麼，再開始做；換了工作就重新標記，並清掉上一件的標籤
- Speclink 的工作標技能與變更或討論；討論的名稱一想好就標，不等記錄建立；還不知道是哪個變更時先只標技能
- 其他工作在 `speclink-herd.task` 寫一句在做什麼，用使用者的語言，一行以內
- 開別的 agent 與長時間執行的指令時，用 `hc run` 開成看得到的終端機；開 agent 時就帶上它要做什麼的標籤
- 用 `hc wait` 等結果
- 不替其他 agent 回答問題或同意權限
- 不結束不是自己開的終端機，不停止或重新啟動 herdr-core

#### Scenario: agent 換了變更

- **WHEN** 使用者在 Herdr 裡的 Claude Code 說「改做 `add-team-invites`」，規則檔已有這一段
- **THEN** 規則指示 agent 先執行 `hc label`，把 `speclink.change` 換成 `add-team-invites` 並清掉 `speclink-herd.task`，再開始做；左欄的那一列隨之改變

#### Scenario: 沒有用 Speclink 的工作

- **WHEN** 使用者在 Herdr 裡的 Claude Code 說「把登入頁的錯字改掉」，規則檔已有這一段
- **THEN** 規則指示 agent 先執行 `hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion= speclink.skill= speclink-herd.task="修登入頁的錯字"`，再開始改；左欄的名稱是「修登入頁的錯字」

#### Scenario: 還沒有討論記錄

- **WHEN** 使用者送出 `/speclink-discuss 大量匯出要不要放到背景跑？`，agent 決定這場討論叫 `export-plan`，記錄還沒建立
- **THEN** 規則指示 agent 這時就標 `speclink.discussion=export-plan`，左欄的名稱是 `export-plan`

#### Scenario: 不在 Herdr 裡

- **WHEN** 使用者在一般的終端機打開 Claude Code，沒有 `HC_TERMINAL_ID`
- **THEN** 這一段的第一句就指示 agent 略過其餘內容


<!-- @trace
source: fix-herd-work-labels
updated: 2026-12-25T21:03:56+08:00
-->