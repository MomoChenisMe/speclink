# herd-manual-checks Specification

## Purpose

Speclink Herd「變更」頁裡的手動驗收：把各個變更的手動任務集中成一份清單，讓使用者知道現在可以試什麼，並把問題或代測交給 agent。邊界在於此 capability 不含手動任務怎麼標記、程式任務的進度，也不判斷這台電腦能不能測。

## Requirements

### Requirement: 切換到手動驗收

「變更」頁的切換 SHALL 有「手動驗收」，旁邊寫出現在可以試的項目數量；沒有時 SHALL 不寫數字。數字 SHALL 在程式任務完成或手動任務通過後 2 秒內更新。

專案的變更還沒讀到時 SHALL 寫出正在讀取，讀不到時 SHALL 說明原因；兩者都 SHALL NOT 說成沒有要試的項目。

#### Scenario: 剛好輪到使用者

- **WHEN** `add-sso-login` 的最後一項程式任務完成，它有 2 項手動任務
- **THEN** 切換旁的數字從沒有變成 2

#### Scenario: 專案沒有手動任務

- **WHEN** 進行中的變更都沒有手動任務
- **THEN** 手動驗收說明目前沒有要試的項目

#### Scenario: 專案的變更讀不到

- **WHEN** 停在手動驗收時換到另一個專案，它的變更讀不到
- **THEN** 畫面說明讀不到的原因，沒有「目前沒有要試的項目」


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 分成三段列出手動任務

手動驗收 SHALL 依變更分組，列出進行中變更的手動任務，分成三段：

| 段落 | 內容 |
| --- | --- |
| 現在可以試 | 程式任務都完成的變更，還沒通過的手動任務 |
| 還在等程式寫完 | 其他變更的手動任務，寫出程式還沒寫完、還剩幾項、是哪個 agent 在做 |
| 今天通過的 | 今天在這裡按過「通過」的項目 |

每個變更 SHALL 寫出名稱、目前的階段與在做它的 agent，按下 agent SHALL 進入它的終端機；按下名稱 SHALL 和點看板的卡片相同：打開那個變更的整頁詳情，不看有沒有 agent。每一項 SHALL 寫出任務的編號、標題、做法與怎樣算通過，內容取自任務清單；任務沒有編號時 SHALL NOT 補一個。視窗夠寬時，每一項的按鈕 SHALL 和文字在同一列。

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
- **THEN** 主區是 `bulk-export` 的整頁詳情；按 `t17p` 才進入它的終端機

#### Scenario: 變更封存之後

- **WHEN** `add-sso-login` 封存了
- **THEN** 三段都沒有它的項目

#### Scenario: 任務清單讀不到

- **WHEN** 其中一個變更的任務清單不能讀取
- **THEN** 寫出是哪個變更讀不到，其他變更照常列出


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 通過才打勾

「通過」SHALL 把那一項在任務清單標成完成，並移到「今天通過的」；在那裡按「取消」SHALL 恢復成沒有完成。任務清單 SHALL 只有那一行改變。

同一個變更的項目都通過後，它 SHALL 在看板移到「已就緒」。

#### Scenario: 最後一項通過

- **WHEN** `add-sso-login` 剩一項手動任務，使用者按「通過」
- **THEN** 那一項移到「今天通過的」，看板上 `add-sso-login` 在「已就緒」

#### Scenario: 按錯

- **WHEN** 使用者按「通過」後再按「取消」
- **THEN** 那一項回到「現在可以試」，任務清單恢復成沒有完成

#### Scenario: 寫不進去

- **WHEN** 任務清單不能寫入，使用者按「通過」
- **THEN** 那一項留在原位，畫面說明原因


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 把問題交給 agent

「有問題」SHALL 讓使用者寫一句看到什麼，連同是哪一項一起送給做這個變更的 agent；沒有時 SHALL 開一個新的。那個 agent 在忙或在等使用者時 SHALL NOT 送出，保留寫好的文字並說明原因。

處理期間，那一項 SHALL 寫出是哪個 agent 在處理，在「現在可以試」與「還在等程式寫完」都一樣。它停下來後，現在可以試的 SHALL 寫出可以再試；還在等程式寫完的 SHALL 寫出它自己的狀態。送出 SHALL NOT 改變任務清單。

#### Scenario: 回報問題

- **WHEN** 使用者在「登出後回到登入頁」按「有問題」，寫「登出後是空白頁」並送出
- **THEN** 做這個變更的 `t17p` 收到那一項的標題與這句話，那一項寫出 `t17p` 在處理

#### Scenario: 修好之後

- **WHEN** `t17p` 處理完並停下來
- **THEN** 那一項寫出可以再試，「通過」與「有問題」都可以按

#### Scenario: 修的時候又多了程式任務

- **WHEN** `t17p` 處理途中在任務清單加了一項程式任務，停下來時還沒做完
- **THEN** 那一項在「還在等程式寫完」，寫出 `t17p` 與它的狀態，沒有寫可以再試

#### Scenario: 沒有寫內容

- **WHEN** 使用者沒有寫任何字
- **THEN** 不能送出


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 請 agent 代測

「現在可以試」的每一項 SHALL 有「請 agent 代測」。按下後 SHALL 在這個變更的資料夾開一個新的 agent，請它實際操作那一項並回報結果；用預設的 agent，專案沒有它能用的 Speclink 技能時也能代測。交給它的內容 SHALL 寫明只要回報、不要在任務清單打勾，測不了時說明原因。

代測的 agent SHALL NOT 算成在做這個變更，下一步 SHALL NOT 送給它；它的終端機旁邊顯示變更時，SHALL NOT 寫做完接什麼。那一項 SHALL 寫出誰在測、測完了沒與畫面的最後幾行，最後幾行的取法和看板的卡片相同（`herd-board`）；按它 SHALL 進入終端機。這些在「還在等程式寫完」也一樣。

#### Scenario: 代測完成

- **WHEN** 使用者按「請 agent 代測」，`t22d` 操作完並寫出結果
- **THEN** 那一項寫出 `t22d` 測完了與最後幾行，仍然沒有打勾，等使用者按「通過」

#### Scenario: agent 說測不了

- **WHEN** 那一項要在 Windows 上試，`t22d` 回報這台電腦測不了
- **THEN** 最後幾行看得到它的說明，那一項留在「現在可以試」

#### Scenario: 同時請好幾個

- **WHEN** 使用者對三項各按一次「請 agent 代測」
- **THEN** 開了三個 agent，各自寫在自己的那一項


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 看規格並在變更的資料夾開終端機

每個變更 SHALL 可以展開「規格怎麼寫」，列出它的規格情境；展開之前 SHALL 寫出有幾個情境；沒有規格或規格讀不到時 SHALL NOT 寫數量，展開後說明原因；也 SHALL 可以在它的資料夾開一個終端機，有 worktree 時是 worktree 的資料夾。

#### Scenario: 對照規格

- **WHEN** `add-sso-login` 新增一條需求，有 2 個情境，使用者展開它的「規格怎麼寫」
- **THEN** 展開之前寫著「2 個情境」，展開後看得到這個變更新增與修改的需求與情境

#### Scenario: 自己啟動起來試

- **WHEN** 使用者在有 worktree 的變更按開終端機
- **THEN** 主區是新的終端機，工作資料夾是那個 worktree


<!-- @trace
source: restyle-herd-project-view
updated: 2026-12-26T01:42:58+08:00
-->