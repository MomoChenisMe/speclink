## MODIFIED Requirements

### Requirement: 分成三段列出手動任務
<!-- BEFORE: 不寫任務的編號與變更的階段，agent 只寫在說明的文字裡，變更的名稱不能點 -->

手動驗收 SHALL 依變更分組，列出進行中變更的手動任務，分成三段：

| 段落 | 內容 |
| --- | --- |
| 現在可以試 | 程式任務都完成的變更，還沒通過的手動任務 |
| 還在等程式寫完 | 其他變更的手動任務，寫出程式還沒寫完、還剩幾項、是哪個 agent 在做 |
| 今天通過的 | 今天在這裡按過「通過」的項目 |

每個變更 SHALL 寫出名稱、目前的階段與在做它的 agent，按下 agent SHALL 進入它的終端機；按下名稱 SHALL 和點看板的卡片相同：有 agent 在做時進入它的終端機，沒有時打開那個變更的整頁詳情。每一項 SHALL 寫出任務的編號、標題、做法與怎樣算通過，內容取自任務清單；任務沒有編號時 SHALL NOT 補一個。視窗夠寬時，每一項的按鈕 SHALL 和文字在同一列。

#### Scenario: 兩個變更

- **WHEN** `add-sso-login` 的程式任務都完成，`bulk-export` 還剩 5 項而且 `t17p` 在做
- **THEN** 前者的手動任務在「現在可以試」，後者的在「還在等程式寫完」並寫出還剩 5 項、`t17p` 正在做

#### Scenario: 對照任務清單

- **WHEN** `add-sso-login` 的任務清單有 4.1 與 4.2 兩項手動任務
- **THEN** 兩項前面各寫出 4.1 與 4.2，後面是「通過」「有問題」「請 agent 代測」

#### Scenario: 打開沒有 agent 在做的變更

- **WHEN** `add-sso-login` 沒有 agent 在做，使用者按它的名稱，看完按 Esc
- **THEN** 主區先是它的整頁詳情，按 Esc 後回到手動驗收，捲動位置不變

#### Scenario: 打開有 agent 在做的變更

- **WHEN** `t17p` 在做 `bulk-export`，使用者按 `bulk-export` 的名稱
- **THEN** 主區是 `t17p` 的終端機

#### Scenario: 變更封存之後

- **WHEN** `add-sso-login` 封存了
- **THEN** 三段都沒有它的項目

#### Scenario: 任務清單讀不到

- **WHEN** 其中一個變更的任務清單不能讀取
- **THEN** 寫出是哪個變更讀不到，其他變更照常列出

### Requirement: 看規格並在變更的資料夾開終端機
<!-- BEFORE: 展開之前看不到有幾個情境 -->

每個變更 SHALL 可以展開「規格怎麼寫」，列出它的規格情境；展開之前 SHALL 寫出有幾個情境；沒有規格或規格讀不到時 SHALL NOT 寫數量，展開後說明原因；也 SHALL 可以在它的資料夾開一個終端機，有 worktree 時是 worktree 的資料夾。

#### Scenario: 對照規格

- **WHEN** `add-sso-login` 新增一條需求，有 2 個情境，使用者展開它的「規格怎麼寫」
- **THEN** 展開之前寫著「2 個情境」，展開後看得到這個變更新增與修改的需求與情境

#### Scenario: 自己啟動起來試

- **WHEN** 使用者在有 worktree 的變更按開終端機
- **THEN** 主區是新的終端機，工作資料夾是那個 worktree
