## MODIFIED Requirements

### Requirement: 關閉 agent 前先確認它不忙
<!-- BEFORE: 關閉按鈕出現時，左欄的狀態文字維持可見 -->

左欄的每一列、專案頁的每一格與終端機卡 SHALL 有關閉按鈕。左欄的關閉按鈕 SHALL 在滑鼠移到那一列或鍵盤焦點在它上面時，出現在狀態圓點的位置；第二行 SHALL 維持可見。agent 做完或閒置時，按一次就關閉。

有下列任一情況時，按鈕 SHALL 先變成「關閉？」，使用者在 3 秒內再按一次才關閉：

- agent 在工作中、在等使用者、出錯了，或沒有回報狀態
- 終端機裡有 shell 以外的程式在執行
- 它開的其他終端機還在執行；按鈕旁 SHALL 寫出會一起結束幾個

連按兩下 SHALL 只算一次，第二下 SHALL NOT 變成確認。

#### Scenario: 關閉做完的

- **WHEN** `t18k` 做完了，使用者按它的關閉按鈕
- **THEN** `t18k` 從左欄消失，它改過的檔案與 worktree 都還在

#### Scenario: 滑鼠移到一列上

- **WHEN** 滑鼠移到 `t17p` 那一列
- **THEN** 圓點的位置換成關閉按鈕，名稱、編號與正在做的事都還看得到；滑鼠移開後變回圓點

#### Scenario: 按到正在工作的

- **WHEN** `t17p` 在工作，使用者按一次關閉按鈕，之後 3 秒沒有再按
- **THEN** 按鈕恢復原狀，`t17p` 繼續工作

#### Scenario: 會一起結束其他的

- **WHEN** `t17p` 做完了，但它開的 `t17q` 與 `t17r` 還在執行，使用者按一次關閉按鈕
- **THEN** 按鈕變成「關閉？」並寫出會一起結束 2 個，再按一次才關閉

## ADDED Requirements

### Requirement: 選單寫出每一項的快捷鍵與說明

「＋」旁小箭頭的選單 SHALL 在最上面寫出會在哪個專案開，並在各項的右邊寫出下表的說明。

| 項目 | 右邊的說明 |
| --- | --- |
| 預設的 agent | 「預設」與 ⌘T |
| 終端機 | ⌘⇧T |
| 關閉做完的 agent | 有幾個 |
| 在 Finder 打開 | 專案的路徑，家目錄寫成 `~`（Windows 照原樣），太長時截短；滑鼠提示是完整的路徑 |
| 移出清單 | 「不刪檔案」 |

支援的 agent SHALL 依 Claude Code、Codex、Antigravity、Pi 的順序列出，設定的「Agent」也是這個順序。

「專案設定」在這裡寫成「專案設定…」，和主區的「專案設定」是同一個動作。

沒有快捷鍵的平台 SHALL NOT 寫出按鍵。選單最下面 SHALL 有「＋ 預設開」，寫出目前的預設，並可以在那裡改。選了 SHALL 立刻寫出新的預設；還沒存好就接著選另一個時，SHALL 留下最後選的。之後開的 agent SHALL 等選擇存好才開。

#### Scenario: 打開選單

- **WHEN** 使用者在 macOS 按 `acme-web` 的小箭頭，預設是 Claude Code，有一個做完的 agent
- **THEN** 最上面是「在 acme-web 開」，Claude Code 右邊是「預設 ⌘T」，「關閉做完的 agent」右邊是「1 個」，最下面的「＋ 預設開」寫著 Claude Code

#### Scenario: 連續改預設

- **WHEN** 使用者在「＋ 預設開」選 Codex，還沒存好就再選 Pi
- **THEN** 選單立刻寫出 Pi，存好之後預設是 Pi

#### Scenario: 專案在家目錄裡

- **WHEN** 家目錄是 `/Users/me`，使用者在 macOS 按 `/Users/me/work/acme-web` 的小箭頭
- **THEN** 「在 Finder 打開」右邊是「~/work/acme-web」，滑鼠停在上面時寫出 `/Users/me/work/acme-web`

#### Scenario: 在 Windows 打開選單

- **WHEN** 使用者在 Windows 按 `acme-web` 的小箭頭，預設是 Claude Code
- **THEN** Claude Code 右邊只有「預設」，「終端機」右邊沒有文字
