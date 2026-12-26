# herd-skill-picker Specification

## Purpose

Speclink Herd 的技能跳窗：讓使用者挑一個技能、搭配的變更或討論，以及要交給哪個 agent，包含一次開好幾個與使用者自己裝的技能。邊界在於此 capability 不含卡片上建議的下一步、整批開工的順序，也不含技能本身做什麼。

## Requirements

### Requirement: 從三個地方打開技能跳窗

技能跳窗 SHALL 可以從下列地方打開，並先選好相關的內容：

| 從哪裡 | 先選好的 |
| --- | --- |
| 專案主區右上角的「技能」，或 ⌘⇧N | 目前專案；主區是 agent 時，是它在做的變更或討論；主區是整頁詳情時，是正在看的那一個 |
| 看板卡片或整頁詳情「⋯」的「更多技能」 | 那個變更或討論 |
| 看板或路線圖「全部開工」旁的小箭頭 | 用 worktree 實作，並勾好現在能同時做的變更 |

焦點在終端機時 ⌘⇧N 也 SHALL 有作用。關閉後焦點 SHALL 回到打開前的地方，只有兩種例外：指令放進目前 agent 的輸入區時，焦點 SHALL 到它的終端機；主區換到新開的 agent 時，焦點 SHALL 到新的終端機。

#### Scenario: 只開其中兩個

- **WHEN** 現在能同時做的有三個，使用者按「全部開工」的小箭頭、取消勾選其中一個，再按開始
- **THEN** 開了兩個 agent，一個的 worktree 建好後才開下一個

#### Scenario: 從終端機打開

- **WHEN** 主區是在做 `bulk-export` 的 `t17p`，使用者按 ⌘⇧N
- **THEN** 跳窗打開，搭配的變更是 `bulk-export`

#### Scenario: 從整頁詳情打開

- **WHEN** 主區是 `add-export-queue` 的整頁詳情，使用者按 ⌘⇧N，再按 Esc
- **THEN** 跳窗打開時搭配的變更是 `add-export-queue`；按 Esc 只關掉跳窗，詳情還在


<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
-->

---
### Requirement: 依用途分組的 Speclink 技能

跳窗 SHALL 把 Speclink 的技能分成規劃、實作、品質、收尾與專案五組，每一組的標題前有自己顏色的點。清單 SHALL 用指令的名稱列出技能，例如 `discuss`、`apply`；選了之後 SHALL 用中文寫出用途。同一件事的不同做法 SHALL 合成一項，選了之後再挑做法。

需要搭配變更或討論的技能 SHALL 在名稱右邊寫出現在能搭配幾個，一個都沒有時不寫。「專案」組 SHALL 先收成一行並寫出有幾個，選到時展開。

需要搭配變更的技能 SHALL 列出現在能用的變更；不能用的 SHALL 列在後面並寫出原因。規則 SHALL 和 Herdr 面板相同。

已經有 agent 正在做的變更或正在談的討論 SHALL NOT 再開另一個來做，並說明原因；正在談的討論這一項，面板沒有擋。

#### Scenario: 選品質關卡

- **WHEN** 使用者選 `quality`，專案有一個做完的變更與一個還剩 3 項的變更
- **THEN** 做完的可以勾選；另一個不能選，寫出還剩 3 項；做法有兩站都跑、只跑審查、只跑驗證

#### Scenario: 不用搭配的技能

- **WHEN** 使用者展開「專案」組、選 `lookup` 並補上「頻率限制怎麼算」
- **THEN** 不必選變更就可以送出

#### Scenario: 現在沒有能搭配的

- **WHEN** 沒有任何變更可以封存
- **THEN** `archive` 右邊沒有數字，選了之後不能送出，並說明原因

#### Scenario: 討論正在談

- **WHEN** `export-format` 有一個工作中的 agent 在談，使用者從看板打開跳窗，選 `discuss` 與 `export-format`
- **THEN** 不能開新的 agent，說明已經有 agent 在做


<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
-->

---
### Requirement: 選擇交給哪個 agent

跳窗的上方 SHALL 可以選給哪一種 agent，只列出已安裝而且能用技能的；在設定裡隱藏的不列出，除非主區的 agent 就是那一種。主區是 agent 時，先選好的 SHALL 是它的種類，否則是預設的 agent。

選好的那一種不能開時，例如它已經移除，或能用技能的都隱藏了，「開新的 agent 並開工」SHALL 停用並寫出原因，SHALL NOT 改開別種。

跳窗 SHALL 可以開一個新的 agent 來做；主區是 agent 時，也 SHALL 可以把指令放進它的輸入區。跳窗 SHALL NOT 列出其他現有的 agent：要交給它們時，先點進它再打開跳窗。

送出前 SHALL 看得到實際會送出的那一行文字，並可以補一句話。開好後跳窗 SHALL 關閉，主區不變，但需要使用者說明的技能與使用者自己的技能 SHALL 進入那個 agent 的終端機。

#### Scenario: 選種類

- **WHEN** 使用者從看板打開跳窗，選 `ingest`、`add-export-page` 與 Codex，再按「開新的 agent 並開工」
- **THEN** 開了一個新的 Codex 並收到指令，左欄多一列 `add-export-page`

#### Scenario: 主區是 agent

- **WHEN** 主區是 Codex 的 `t21c`，預設的 agent 是 Claude Code，使用者打開跳窗
- **THEN** 上面選好的是 Codex

#### Scenario: 選好的那一種不能開

- **WHEN** 主區是還在執行的 Codex，但電腦上已經找不到 Codex，使用者打開跳窗、選 `lookup`
- **THEN** 「開新的 agent 並開工」停用，寫出找不到 Codex；「放到輸入框」可以按，放進去的是 Codex 的寫法

#### Scenario: 沒有技能

- **WHEN** 使用者選了 Codex，專案沒有 Codex 的 Speclink 技能
- **THEN** 不能送出，說明要安裝哪一份並附上可以複製的指令，也可以從那裡直接打開這個專案的「AI 工具」


<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
-->

---
### Requirement: 一次對好幾個變更執行

需要搭配變更的技能，SHALL 可以勾好幾個變更，每個變更各開一個 agent。勾了好幾個時 SHALL NOT 能放到輸入框，並說明一次只能放一個。

會動到同一個主資料夾的技能 SHALL 一次只能選一個，並說明原因。

#### Scenario: 兩個都跑品質關卡

- **WHEN** 使用者選 `quality` 並勾了兩個變更
- **THEN** 送出的按鈕寫出會開 2 個，按下後各開一個 agent

#### Scenario: 在主資料夾實作兩個

- **WHEN** 使用者選在主資料夾實作並勾了兩個變更
- **THEN** 不能送出，說明主資料夾一次只能做一個，可以改用 worktree

#### Scenario: 其中一個開不起來

- **WHEN** 勾了三個變更，第二個開不起來
- **THEN** 說明是哪一個與原因，已經開的繼續做，還沒開的不再開


<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
-->

---
### Requirement: 使用者自己的技能

跳窗 SHALL 有「我的技能」一頁，列出所選那種 agent 在這個專案能用的其他技能，來源包含專案、個人與外掛，依用途分組，並可以用名稱與說明搜尋。Speclink 的技能與不能手動執行的技能 SHALL NOT 列在這裡。開新的時，主區 SHALL 換成那個 agent 的終端機。

換一種 agent 時，清單 SHALL 換成那一種的。

#### Scenario: 用自己的技能

- **WHEN** 使用者在「我的技能」選 `release-notes`、開新的 Claude Code，並補上「只寫這週的」
- **THEN** 開了一個新的 agent 並收到這個技能與那句話，沒有貼變更的標籤；主區是它的終端機

#### Scenario: 沒有自己的技能

- **WHEN** 那一種 agent 沒有任何其他技能
- **THEN** 說明沒有找到，並寫出找過哪些地方

#### Scenario: 技能檔讀不懂

- **WHEN** 其中一個技能的檔案格式不對
- **THEN** 那一個不列出，其他的照常列出

<!-- @trace
source: add-herd-skill-picker
updated: 2026-12-25T09:47:57+08:00
-->

---
### Requirement: 把指令放到目前的 agent

主區是 agent 時，跳窗 SHALL 有「放到輸入框」。按下後 SHALL 把會送出的那一行放進它的輸入區，不送出，並把焦點移到終端機，由使用者自己按 Enter。輸入區原本的字 SHALL 保留。

agent 正在工作、已完成或閒置時都 SHALL 可以放。它正在做的變更 SHALL 可以放給它自己，也包含它沒有標記、但資料夾在那個變更的 worktree 裡或最後碰過那個變更的。

下列情況 SHALL NOT 放進去，並寫出原因：

- 它在等使用者回答
- 終端機正在重新連線，或它已經結束
- 裡面的程式收到換行就會送出
- 上面選的種類和它不同
- 選了好幾個變更
- 它的工作資料夾不是那個變更所在的地方
- 它離開了專案的資料夾（`herd-app`），包括跳窗開著時換到別的專案，不論選的是哪一個技能
- 專案沒有那種 agent 的這個技能，或還沒讀到、讀不到專案有哪些技能

不能放時，「開新的 agent 並開工」SHALL 照自己的條件判斷，不受影響。跳窗 SHALL NOT 因為放不進去而關閉，選好的內容也 SHALL 留著。

主區不是 agent 時 SHALL NOT 出現「放到輸入框」。

#### Scenario: 補幾個字再送出

- **WHEN** 主區是正在做 `bulk-export` 的 `t17p`，使用者打開跳窗、選 `ingest`，再按「放到輸入框」
- **THEN** 跳窗關閉，`t17p` 的輸入區出現 `/speclink-ingest bulk-export`，還沒有送出；使用者可以直接接著打字

#### Scenario: 它在等使用者回答

- **WHEN** `t17p` 在等使用者選一個答案，使用者打開跳窗
- **THEN** 「放到輸入框」停用並寫出要先回答它，「開新的 agent 並開工」可以按

#### Scenario: 選了別種 agent

- **WHEN** 主區是 Claude Code 的 `t17p`，使用者在跳窗上方改選 Codex
- **THEN** 「放到輸入框」停用，寫出 `t17p` 是 Claude Code；改回來就可以放

#### Scenario: 程式分不出貼上的文字

- **WHEN** 終端機裡的程式把貼上的換行當成 Enter，使用者按「放到輸入框」
- **THEN** 終端機沒有收到任何內容，跳窗留著並寫出原因，選好的技能與變更都還在

#### Scenario: 跳窗開著時它結束了

- **WHEN** 跳窗開著，`t17p` 結束了
- **THEN** 「放到輸入框」停用並寫出原因，選好的內容還在，「開新的 agent 並開工」可以按

#### Scenario: 它沒有標記正在做的變更

- **WHEN** 主區的 `t17p` 正在 `bulk-export` 的 worktree 裡工作，身上沒有標記變更，使用者打開跳窗、選 `ingest`
- **THEN** `bulk-export` 已經勾好，「放到輸入框」可以按

#### Scenario: 它離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的 `t17p`，它在清單以外的 `/work/playground` 裡，使用者打開跳窗、選 `discuss`
- **THEN** 「放到輸入框」停用，寫出 `t17p` 不在這個專案的資料夾裡；「開新的 agent 並開工」可以按，開在 `acme-web`

#### Scenario: 跳窗開著時它換到別的專案

- **WHEN** 使用者在 `acme-web` 的跳窗選好 `ingest`，這時主區的 `t17p` 換到清單上的 `acme-api`
- **THEN** 「放到輸入框」停用，寫出 `t17p` 不在這個專案的資料夾裡，沒有說它已經結束；選好的內容還在，「開新的 agent 並開工」可以按


<!-- @trace
source: keep-herd-terminals-in-project
updated: 2026-12-26T11:54:36+08:00
-->

---
### Requirement: 跳窗的按鍵

跳窗裡的兩個按鍵 SHALL 各自固定做一件事，並寫在按鈕上：

| 按鍵 | 做什麼 |
| --- | --- |
| Enter | 放到輸入框；主區不是 agent 時沒有作用 |
| ⌘Enter，其他平台是 Ctrl+Enter | 開新的 agent 並開工 |

按鈕停用時，它的按鍵 SHALL NOT 有作用。輸入法選字的 Enter 與按住不放的 Enter SHALL NOT 算；放進輸入區之後還按著的 Enter 也 SHALL NOT 把指令送出。Esc SHALL 關閉跳窗；還在送出時 SHALL NOT 關閉。

#### Scenario: 全程用鍵盤

- **WHEN** 主區是 `t17p`，使用者按 ⌘⇧N、用方向鍵選 `drift`，再按 Enter
- **THEN** 指令放進 `t17p` 的輸入區，焦點在終端機

#### Scenario: 從看板打開

- **WHEN** 使用者從看板打開跳窗，選好 `apply` 與 `add-export-queue`，按 Enter，再按 ⌘Enter
- **THEN** 按 Enter 時沒有開 agent；按 ⌘Enter 時開了一個

#### Scenario: 正在選字

- **WHEN** 使用者在補充說明用注音輸入法選字，按 Enter 確認
- **THEN** 只確認選字，沒有放進輸入區，也沒有開 agent

#### Scenario: 按住 Enter 不放

- **WHEN** 主區是 `t17p`，使用者選好 `lookup`，按住 Enter 兩秒才放開
- **THEN** 指令只放進輸入區一次，沒有送出；放開後再按 Enter 才送出

<!-- @trace
source: restyle-herd-skill-picker
updated: 2026-12-26T03:32:32+08:00
-->