## MODIFIED Requirements

### Requirement: 在卡片上看最後幾行並傳一句話
<!-- BEFORE: 不分 agent，都是畫面最下面的 6 行 -->

卡片上每個 agent SHALL 有箭頭，展開後顯示目前畫面的最後 6 行與輸入框。內容 SHALL 在 3 秒內反映新的輸出；沒有展開時 SHALL NOT 讀取那個終端機，讀取時 SHALL NOT 捲動它。

Claude Code 與 Codex 的最後 6 行 SHALL 從它自己的輸入框上方算起，不含輸入框與下面的狀態列。它在等使用者時、認不出輸入框時，以及其他 agent 與一般終端機，SHALL 是畫面最下面的 6 行。

輸入框送出後 SHALL 把那句話交給 agent。agent 在等使用者回答時，輸入框 SHALL 停用並說明要進入終端機回答。

#### Scenario: 請它補測試

- **WHEN** `t18k` 做完了，使用者展開它、輸入「補上空資料的測試」並送出
- **THEN** `t18k` 收到這句話並開始工作，主區仍是看板

#### Scenario: 送出的瞬間開始等使用者

- **WHEN** 使用者送出時，`t18k` 剛好開始問問題
- **THEN** 那句話沒有送進去，輸入框保留原本的文字，並說明 `t18k` 在等使用者回答

#### Scenario: 狀態列佔滿下方

- **WHEN** `t18k` 是 Claude Code，寫完結論後停下來，輸入框下面有 3 行狀態列
- **THEN** 最後 6 行看得到結論，沒有輸入框與狀態列

#### Scenario: 停下來等允許

- **WHEN** `t18k` 在問能不能執行一個指令
- **THEN** 最後 6 行是畫面最下面的選項

### Requirement: 卡片寫出誰在做
<!-- BEFORE: 沒有寫代測手動任務的 agent，工作資料夾在 worktree 裡就會列出 -->

有 agent 在做的變更與討論，卡片 SHALL 多一列，寫出 agent 的圖示、編號、狀態與正在做的那一步。在等使用者的 SHALL 用橘色並寫出在等什麼。一張卡片有好幾個 agent 時，SHALL 一個一列，依開啟的先後排列。

agent 屬於哪張卡片 SHALL 先看標籤：`speclink.change` 寫的變更，與 `speclink.discussion` 寫的討論。沒有 `speclink.change` 標籤的 agent，符合下列任何一項時 SHALL 也列在那個變更的卡片上：

- 工作資料夾在這個變更的 worktree 裡
- 標籤 `speclink.focus` 寫著這個變更，也就是它最後一次執行 `speclink` 指令時碰到的變更

有 `speclink.change` 標籤的 agent SHALL NOT 列在別的變更的卡片上，不論它的工作資料夾在哪裡。

標籤寫著這個變更、但寫完提案就停下來的 agent SHALL NOT 因為標籤列在卡片上。它的工作資料夾在這個變更的 worktree 裡，或沒有變更標籤而 `speclink.focus` 寫著這個變更時，仍然列出。

代測手動任務的 agent（`herd-manual-checks`）SHALL NOT 列在卡片上，不論它的標籤與工作資料夾。

#### Scenario: 正在實作

- **WHEN** `t17p` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`，狀態是工作中
- **THEN** `bulk-export` 的卡片有一列，寫出 agent 的圖示、`t17p`、「實作」與「工作中」

#### Scenario: 開始等使用者

- **WHEN** `t17p` 開始問使用者問題
- **THEN** 卡片上那一列在 1 秒內變成橘色，寫出「在問你問題」

#### Scenario: 只有 worktree 對得上

- **WHEN** `t18k` 沒有變更的標籤，它的工作資料夾在 `add-team-invites` 的 worktree 裡
- **THEN** `add-team-invites` 的卡片列出 `t18k`

#### Scenario: 只碰過這個變更

- **WHEN** `t21c` 沒有變更的標籤，最後一次執行的 `speclink` 指令碰到 `bulk-export`
- **THEN** `bulk-export` 的卡片列出 `t21c`

#### Scenario: 在 worktree 裡代測

- **WHEN** `t22d` 在 `bulk-export` 的 worktree 裡代測一項手動任務，還自己貼上 `speclink.change=bulk-export`
- **THEN** `bulk-export` 的卡片沒有 `t22d`，下一步也不送給它
