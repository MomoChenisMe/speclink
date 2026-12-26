# herd-board Specification

## Purpose

點有 Speclink 的專案後，Speclink Herd 主區的看板：變更與討論分四欄列出，卡片寫出哪個 agent 在做、做到哪一步，並可以在卡片上看最後幾行、傳話、中斷與關閉。邊界在於此 capability 不含從卡片開工與下一步、路線圖，也不含變更的詳情。

## Requirements

### Requirement: 點有 Speclink 的專案顯示看板

點專案名稱時，主區的內容 SHALL 由專案的狀態決定：

| 專案的狀態 | 主區 |
| --- | --- |
| 規格在本機 | 變更的頁面，預設是看板 |
| 沒有 Speclink，或只有規格資料夾 | agent 的格子與「Speclink」頁 |
| 規格在團隊的伺服器上 | agent 的格子，並說明還不能顯示看板 |
| 設定檔讀不懂 | agent 的格子，並寫出讀不懂的原因 |

#### Scenario: 打開看板

- **WHEN** 使用者打開 app 後，點左欄有 Speclink 的 `acme-web`
- **THEN** 主區是看板，由左到右是討論、提案中、進行中、已就緒

#### Scenario: 啟用之後

- **WHEN** 使用者在 `docs-site` 的「Speclink」頁啟用，再點一次 `docs-site`
- **THEN** 主區是看板，四欄都是空的，各欄說明沒有項目

#### Scenario: 沒在做變更的 agent

- **WHEN** `acme-web` 有一個 agent 沒有變更或討論的標籤
- **THEN** 看板沒有它，左欄照常列出它


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 看板的欄位與卡片照 Desktop

看板的卡片內容、欄內順序、搜尋框與篩選 SHALL 和 Speclink Desktop 的看板相同。搜尋比對名稱、描述與文件的全文；在文件裡找到時，卡片 SHALL 寫出是哪一份文件與前後文。

#### Scenario: 對照 Desktop

- **WHEN** 使用者在兩個 app 打開同一個專案
- **THEN** 兩邊每一欄的卡片、順序、任務數與章都相同

#### Scenario: 搜尋

- **WHEN** 使用者在搜尋框輸入 `invite`
- **THEN** 只剩名稱、描述或文件內容符合的卡片，清掉後恢復原狀

#### Scenario: 搜尋文件的內容

- **WHEN** `CSV` 只寫在 `bulk-export` 的設計文件裡，使用者在搜尋框輸入 `CSV`
- **THEN** 只剩 `bulk-export` 的卡片，寫出 `design.md` 與那一段的前後文


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 檔案改變時自動更新看板

專案的變更、討論或任務檔案改變時，看板 SHALL 在 2 秒內反映，不必重新點專案。更新時 SHALL NOT 改變捲動位置、展開的卡片或輸入到一半的文字。

#### Scenario: agent 勾了一項任務

- **WHEN** 看板開著，worktree 裡的 agent 完成 `bulk-export` 的一項任務
- **THEN** `bulk-export` 的卡片在 2 秒內從 3/8 變成 4/8

#### Scenario: 輸入到一半

- **WHEN** 使用者正在卡片的輸入框打字，另一個變更的檔案改變
- **THEN** 看板更新，輸入框保留原本的文字與游標

#### Scenario: 讀不到專案

- **WHEN** 看板開著時，專案的設定檔變成讀不懂
- **THEN** 看板上方說明原因，保留最後一次讀到的卡片


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 拖曳調整卡片順序

使用者 SHALL 能在同一欄內拖曳卡片調整順序，結果 SHALL 寫進專案，和在 Desktop 拖曳相同。拖到別的欄位 SHALL NOT 改變任何東西。

#### Scenario: 往上移

- **WHEN** 使用者把提案中的第三張卡片拖到第一張
- **THEN** 它成為提案中的第一張，Desktop 的看板順序也跟著改變

#### Scenario: 違反依賴的位置

- **WHEN** 使用者把卡片拖到它依賴的變更前面
- **THEN** 卡片回到原位，順序不變


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 卡片寫出誰在做

有 agent 在做的變更與討論，卡片 SHALL 多一列，寫出 agent 的圖示、編號、狀態圓點與正在做的那一步。在等使用者的 SHALL 用橘色並寫出在等什麼，出錯的 SHALL 用紅色並寫出狀態文字。其他狀態 SHALL 只有圓點，狀態文字 SHALL 寫在這一列的滑鼠提示與無障礙名稱裡。一張卡片有好幾個 agent 時，SHALL 一個一列，依開啟的先後排列。

agent 屬於哪張卡片 SHALL 先看標籤：`speclink.change` 寫的變更，與 `speclink.discussion` 寫的討論。沒有 `speclink.change` 標籤的 agent，符合下列任何一項時 SHALL 也列在那個變更的卡片上：

- 工作資料夾在這個變更的 worktree 裡
- 標籤 `speclink.focus` 寫著這個變更，也就是它最後一次執行 `speclink` 指令時碰到的變更

有 `speclink.change` 標籤的 agent SHALL NOT 列在別的變更的卡片上，不論它的工作資料夾在哪裡。

算在討論上的 agent（`herd-app`）SHALL 當成沒有 `speclink.change` 與 `speclink.focus` 標籤：列在那場討論的卡片上，工作資料夾在哪個變更的 worktree 裡就也列在那張變更卡上。

標籤寫著這個變更、但寫完提案就停下來的 agent SHALL NOT 因為標籤列在卡片上。它的工作資料夾在這個變更的 worktree 裡，或沒有變更標籤而 `speclink.focus` 寫著這個變更時，仍然列出。

代測手動任務的 agent（`herd-manual-checks`）SHALL NOT 列在卡片上，不論它的標籤與工作資料夾。離開專案資料夾的 agent（`herd-app`）也 SHALL NOT 列在卡片上，不論它的標籤。

#### Scenario: 正在實作

- **WHEN** `t17p` 的標籤是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-apply`，狀態是工作中
- **THEN** `bulk-export` 的卡片有一列，有 agent 的圖示、`t17p`、藍色的轉圈圈與「實作」，沒有寫出「工作中」；滑鼠停在上面看得到「工作中」，螢幕閱讀器也念得出來

#### Scenario: 開始等使用者

- **WHEN** `t17p` 開始問使用者問題
- **THEN** 卡片上那一列在 1 秒內變成橘色，在正在做的那一步後面寫出「在問你問題」

#### Scenario: 只有 worktree 對得上

- **WHEN** `t18k` 沒有變更的標籤，它的工作資料夾在 `add-team-invites` 的 worktree 裡
- **THEN** `add-team-invites` 的卡片列出 `t18k`

#### Scenario: 只碰過這個變更

- **WHEN** `t21c` 沒有變更的標籤，最後一次執行的 `speclink` 指令碰到 `bulk-export`
- **THEN** `bulk-export` 的卡片列出 `t21c`

#### Scenario: 在別的變更的 worktree 裡寫完一部分的提案

- **WHEN** `t20b` 在 `bulk-export` 的 worktree 裡寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，它最後寫的是 `add-export-page`
- **THEN** `export-plan` 與 `bulk-export` 的卡片都列出 `t20b`，`add-export-page` 的卡片沒有

#### Scenario: 在 worktree 裡代測

- **WHEN** `t22d` 在 `bulk-export` 的 worktree 裡代測一項手動任務，還自己貼上 `speclink.change=bulk-export`
- **THEN** `bulk-export` 的卡片沒有 `t22d`，下一步也不送給它

#### Scenario: 離開了專案的資料夾

- **WHEN** `acme-web` 的 `t17p` 在清單以外的 `/work/playground` 裡，標籤是 `speclink.change=bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** `acme-web` 的 `bulk-export` 卡片沒有 `t17p`，下一步也不送給它


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 在卡片上看最後幾行並傳一句話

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


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 從卡片關閉 agent

卡片上每個 agent SHALL 有關閉按鈕，什麼時候要按第二次 SHALL 和左欄相同。關閉後卡片 SHALL 留在原位，只是少了那一列。

#### Scenario: 關掉做完的

- **WHEN** `t18k` 做完了，使用者按卡片上的關閉按鈕
- **THEN** 那一列消失，變更的任務數與檔案都不變

#### Scenario: 按到正在工作的

- **WHEN** `t17p` 在工作，使用者按一次關閉按鈕，之後 3 秒沒有再按
- **THEN** 按鈕恢復原狀，`t17p` 繼續工作


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 卡片上的 agent 選單

卡片上每個 agent SHALL 有「⋯」選單，包含：

- 中斷：只有在工作中時可以按
- 換成別的變更：和終端機卡的選單相同
- 在 Finder 打開它的工作資料夾
- 複製編號

#### Scenario: 換成別的變更

- **WHEN** 使用者在 `bulk-export` 的卡片上，把 `t17p` 換成 `add-team-invites`
- **THEN** `t17p` 移到 `add-team-invites` 的卡片，它的工作沒有中斷

#### Scenario: 在 worktree 裡換成別的變更

- **WHEN** `t17p` 的工作資料夾在 `bulk-export` 的 worktree 裡，使用者把它換成 `add-team-invites`
- **THEN** `t17p` 只列在 `add-team-invites` 的卡片，`bulk-export` 的卡片不再列出它


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 從卡片退回提案中

進行中的變更，卡片的「⋯」選單 SHALL 有「退回提案中」，確認後和在 Desktop 退回相同。已經有做過的痕跡時 SHALL 說明原因，不退回。

#### Scenario: 誤按開工

- **WHEN** `bulk-export` 剛開工、還沒有完成任何任務，使用者選「退回提案中」並確認
- **THEN** 卡片移到提案中

#### Scenario: 已經做了一部分

- **WHEN** `bulk-export` 已經完成 3 項任務，使用者選「退回提案中」並確認
- **THEN** 卡片留在進行中，畫面說明已經完成 3 項任務，不能退回


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 卡片寫出在等什麼

沒有 agent 的卡片 SHALL 寫出它停下來的原因：

- 前面的變更還沒封存：寫出在等哪些變更
- 程式任務都做完、只剩手動任務：寫出有幾個手動任務可以試

兩個都成立時 SHALL 都寫。

#### Scenario: 被擋住

- **WHEN** `add-export-page` 要等 `add-export-queue` 與 `add-export-storage`
- **THEN** 它的卡片寫出「等前面 2 個封存」，滑鼠移上去看得到兩個名稱

#### Scenario: 輪到使用者

- **WHEN** `add-sso-login` 的 11 項程式任務都做完，剩 2 項手動任務
- **THEN** 它的卡片寫出「2 個手動任務，可以試了」

#### Scenario: 被擋住，也輪到使用者

- **WHEN** `add-sso-login` 剩 2 項手動任務，而且要等 `add-export-queue`
- **THEN** 它的卡片寫出「等前面 1 個封存」與「2 個手動任務，可以試了」


<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 看板不提供直接封存

看板上 SHALL NOT 有封存按鈕，也 SHALL NOT 在拖曳時出現封存的落點。這一條只適用 Speclink Herd；Desktop 的看板在使用者可以封存時 SHALL 維持原本的封存按鈕與落點。

#### Scenario: 已就緒的卡片

- **WHEN** `cleanup-api-errors` 在已就緒，使用者拖曳它
- **THEN** 卡片上沒有「封存」，畫面右側沒有出現封存的落點

<!-- @trace
source: add-herd-board
updated: 2026-12-25T04:17:42+08:00
-->

---
### Requirement: 沒有下一步可按時不多占一列

有 agent 在做的卡片，沒有下一步的按鈕、也沒有原因要寫時，SHALL NOT 有下一步那一列。agent 在工作中或在等使用者時就是這樣。變更與討論的卡片 SHALL 相同。

這時卡片「⋯」裡的項目 SHALL 併進 agent 的「⋯」，有哪些項目、能不能按與寫出的原因 SHALL NOT 改變。有好幾個 agent 時，SHALL 併進在等使用者的那一個，都沒有在等時 SHALL 併進最早開的。那一列因此消失時，還在那一列或它的選單裡的鍵盤焦點 SHALL 移到這顆「⋯」。

下列情況 SHALL 仍然有這一列：

- 有下一步的按鈕，或正在開工、排著等開工
- 剛送出建議的下一步，agent 還沒開始
- 有建議的下一步，但 agent 出錯或看不出它在做什麼，要寫出不能送的原因

#### Scenario: agent 正在實作

- **WHEN** `t17p` 正在實作 `bulk-export`，狀態是工作中
- **THEN** `bulk-export` 的卡片最下面是 `t17p` 那一列，沒有「停下來之後才有下一步」，也沒有只放「⋯」的一列

#### Scenario: 停下來之後

- **WHEN** `t17p` 做完 `bulk-export` 的程式任務，停下來閒著
- **THEN** 1 秒內卡片下面出現「品質關卡」與卡片自己的「⋯」，`t17p` 的「⋯」只剩它自己的項目

#### Scenario: 用鍵盤送出別的技能

- **WHEN** 閒著的 `t17p` 在做 `bulk-export`，使用者用鍵盤從卡片的「⋯」選「審查」，`t17p` 開始工作，下一步那一列消失
- **THEN** 鍵盤焦點在 `t17p` 的「⋯」上，按 Enter 就打開同樣的項目

#### Scenario: 要等前面的變更

- **WHEN** `bulk-export` 要等 `add-export-queue` 做完，還沒有下一步可以做，正在做它的 `t17p` 出錯停下來
- **THEN** 卡片沒有下一步那一列，`t17p` 那一列寫出「出錯了」，它的「⋯」裡每個不能按的技能旁邊寫出原因

#### Scenario: 忙的時候看整頁詳情

- **WHEN** `t17p` 正在實作 `bulk-export`，使用者打開 `t17p` 的「⋯」，關掉選單後點卡片
- **THEN** 選單裡有「更多技能」與「退回提案中」，沒有「看整頁詳情」；主區換成 `bulk-export` 的整頁詳情，`t17p` 繼續工作

#### Scenario: 兩個 agent 都在忙

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在問使用者問題）
- **THEN** 「更多技能」在 `t19a` 的「⋯」裡，`t17p` 的「⋯」沒有

#### Scenario: agent 出錯

- **WHEN** 正在做 `bulk-export` 的 `t18k` 遇到錯誤停下來
- **THEN** 卡片仍有下一步那一列，寫出 `t18k` 遇到錯誤，旁邊是卡片的「⋯」


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 點卡片打開整頁詳情，點 agent 進入終端機

點變更或討論的卡片時，主區 SHALL 換成它的整頁詳情，不看有沒有 agent、agent 在做什麼。

點卡片下方 agent 的那一列時，主區 SHALL 換成那個 agent 的終端機。

點卡片時，正在做它的 agent SHALL NOT 受影響。

#### Scenario: 有 agent 在做的變更

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在等使用者），使用者點卡片的名稱或空白處
- **THEN** 主區是 `bulk-export` 的整頁詳情，兩個 agent 照舊

#### Scenario: 點其中一列

- **WHEN** 使用者點 `bulk-export` 卡片上 `t17p` 那一列
- **THEN** 主區是 `t17p` 的終端機

#### Scenario: 還有刀沒轉出的討論

- **WHEN** `export-plan` 已經轉出兩刀、還有一刀沒轉出，寫完提案的 `t20b` 停下來列在它的卡片上，使用者點卡片
- **THEN** 主區是 `export-plan` 的整頁詳情，不是 `t20b` 的終端機

#### Scenario: 正在談的討論

- **WHEN** `t21d` 正在談 `background-exports`，使用者點那張討論卡，再點詳情裡的 `t21d`
- **THEN** 主區先是 `background-exports` 的整頁詳情，再換成 `t21d` 的終端機

<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->