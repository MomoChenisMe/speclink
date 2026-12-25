# herd-side-detail Specification

## Purpose

進入 agent 後，終端機旁邊的右欄：顯示它正在做的變更或討論，寫出做完接什麼，並可以把選到的文字交給 agent。邊界在於此 capability 不含終端機本身、整頁詳情的版面，也不含開工與下一步的規則。

## Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論

主區是標記了變更或討論的 agent 時，終端機右邊 SHALL 顯示那個變更或討論的詳情。一般終端機、沒有標記的 agent，以及沒有 Speclink、或規格在團隊伺服器上的專案，終端機 SHALL 用整個寬度。

標記改變時，右欄 SHALL 在 1 秒內跟著換。右欄出現、消失或換內容時，終端機的輸入 SHALL NOT 中斷。

#### Scenario: 進入正在實作的 agent

- **WHEN** 使用者點 `t17p`，它標記的是 `bulk-export`
- **THEN** 左邊是 `t17p` 的終端機，右邊是 `bulk-export` 的任務

#### Scenario: 換標記

- **WHEN** 使用者從終端機卡把 `t18k` 換成 `add-team-invites`
- **THEN** 右欄換成 `add-team-invites`，終端機的內容不變

#### Scenario: 標記的變更不存在

- **WHEN** `t18k` 標記的變更已經封存
- **THEN** 右欄說明它已經封存，並提供收起來的按鈕


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 視窗太窄時收起右欄

視窗的寬度放不下終端機 80 欄加上右欄時，SHALL 只顯示終端機，並在終端機卡上方留一顆打開右欄的按鈕。使用者自己收起右欄時，SHALL 在切換 agent 後仍然收著，直到再打開。

以整頁打開還沒寫好的變更，或還沒有記錄的討論時，SHALL 和右欄一樣說明之後才會有，SHALL NOT 說它已經刪除。

#### Scenario: 視窗縮小

- **WHEN** 右欄開著，使用者把視窗縮到放不下兩邊
- **THEN** 右欄收起，終端機用整個寬度；放大視窗後右欄回來

#### Scenario: 在窄視窗打開

- **WHEN** 視窗很窄，使用者按打開右欄的按鈕
- **THEN** 詳情以整頁顯示，左上角的「終端機」可以回來


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 一欄的排法

右欄 SHALL 使用和整頁詳情相同的內容、顏色、字體與標題大小，只有排法不同：

| 部分 | 右欄的排法 |
| --- | --- |
| 文件清單 | 橫放在最上面一排，帶進度的小標籤 |
| 閱讀卡 | 沒有外框 |
| 數字磚 | 只有任務與品質有 |
| 做完的任務群組 | 收成一行，可以打開 |
| 「全部已完成」與「重置任務」 | 在右上角的「⋯」 |
| 本頁目錄、檔名、建立的人、排程 | 放大後才有 |

使用者勾掉群組的最後一項，那一組收成一行時，鍵盤的焦點 SHALL 移到打開它的按鈕。

Speclink Desktop 的詳情頁 SHALL 維持原本的版面。

#### Scenario: 看任務

- **WHEN** `bulk-export` 有三個群組，第一個已經做完
- **THEN** 第一個群組是一行，寫出名稱與 3/3；另外兩個展開

#### Scenario: 切換文件

- **WHEN** 使用者在上面一排按「規格」
- **THEN** 右欄顯示這個變更的規格，終端機不受影響

#### Scenario: 每個 agent 記住看到哪裡

- **WHEN** 使用者在 `t17p` 的右欄看規格，切到 `t18k` 再切回來
- **THEN** `t17p` 的右欄仍是規格


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 任務頁標出正在做的那一項

agent 正在實作時，第一項還沒完成的程式任務 SHALL 標出那個 agent 的編號。agent 停下來或在等使用者時 SHALL NOT 標出。

手動任務的提示 SHALL 只在程式任務都完成之後出現。

#### Scenario: 做到第 4 項

- **WHEN** `t17p` 正在實作 `bulk-export`，前 3 項已經完成
- **THEN** 第 4 項標出 `t17p`；它完成後，標記移到第 5 項

#### Scenario: 還沒輪到使用者

- **WHEN** 還有 2 項程式任務沒完成
- **THEN** 沒有手動任務的提示，手動的那幾項仍有「手動」的標籤


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 品質關卡合成一頁

審查與驗證的紀錄 SHALL 合成「品質」一頁。最新一輪的發現 SHALL 列在前面，嚴重的在最前面，每一項寫出是審查還是驗證；較早的輪次 SHALL 收成一行，可以打開。

這一頁 SHALL 只能看，不提供回答的按鈕，並說明要在終端機裡回答。

#### Scenario: 兩站都有發現

- **WHEN** 審查有 1 個必須修正與 2 個建議，驗證有 1 個必須修正
- **THEN** 前兩項是兩個必須修正，各標出「審查」與「驗證」，建議排在後面

#### Scenario: 只跑過審查

- **WHEN** 變更只有審查的紀錄
- **THEN** 「品質」只有審查的發現，並寫出驗證還沒跑

#### Scenario: 都沒跑過

- **WHEN** 變更還沒有任何品質關卡的紀錄
- **THEN** 上面一排沒有「品質」


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 討論的右欄

agent 標記的是討論時，右欄 SHALL 有結論、過程、背景與變更四份。還沒有結論時 SHALL 先顯示過程；記錄還沒建立時 SHALL 說明談出內容後才會有記錄。

討論時終端機 SHALL 比做變更時寬。

#### Scenario: 討論進行中

- **WHEN** 使用者進入正在討論 `bulk-export-plan` 的 `t20b`，已經記錄兩輪
- **THEN** 右欄顯示過程，最新的一輪在前面；agent 記錄第三輪後自動出現

#### Scenario: 剛開始

- **WHEN** 討論才剛開始，還沒有記錄
- **THEN** 右欄說明談出內容後這裡會有記錄，沒有錯誤訊息


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 最下面寫出做完接什麼

右欄最下面 SHALL 固定一列，寫出誰在做、做完接什麼，並有下一步的按鈕，和卡片上的是同一顆。不能按時 SHALL 停用並寫出原因。看不到變更時（已經封存，或還沒建立）SHALL NOT 有這一列。

「做完接什麼」SHALL 是 agent 手上的技能做完之後，卡片會建議的那一步。手上的技能不做任務時，SHALL 依任務現在的進度決定。正在寫提案時 SHALL 一律寫「開工」。其他時候，封存之後，或討論已經沒有提案要寫時，沒有下一步，SHALL NOT 寫。

左邊的終端機是代測手動任務的 agent（`herd-manual-checks`）時，也 SHALL NOT 寫做完接什麼：測完輪到使用者。做這個變更的另一個 agent 正在忙時也一樣。下一步的按鈕照常，不送給代測的 agent。

#### Scenario: 還在做

- **WHEN** `t17p` 在 worktree 裡實作，還剩 5 項
- **THEN** 那一列寫出「做完接：合併」，按鈕停用，原因是還剩 5 項

#### Scenario: 做完了

- **WHEN** `t17p` 做完最後一項並停下來
- **THEN** 「合併」可以按，按下後 `t17p` 在左邊的終端機開始合併

#### Scenario: 還沒做完時更新文件

- **WHEN** `bulk-export` 還剩 5 項，`t17p` 正在更新它的文件
- **THEN** 那一列寫出「做完接：接著做」

#### Scenario: 還有手動任務時跑品質關卡

- **WHEN** `bulk-export` 只剩手動任務，`t17p` 正在跑品質關卡
- **THEN** 那一列寫出「做完接：接著做」，不寫封存

#### Scenario: 還沒開工時連線中斷

- **WHEN** `bulk-export` 的提案寫好、還沒開工，Speclink Herd 和核心的連線中斷
- **THEN** 「開工」還在，但是停用，原因是現在沒有連線

#### Scenario: 代測的 agent 旁邊

- **WHEN** `bulk-export` 的程式任務都完成，左邊是代測它一項手動任務的 `t22d`，做這個變更的 `t17p` 還在做事
- **THEN** 那一列沒有「做完接」，按鈕停用，原因是 `t17p` 還在做事


<!-- @trace
source: add-herd-manual-checks
updated: 2026-12-25T12:12:23+08:00
-->

---
### Requirement: 放大成整頁再縮回來

右欄的右上角 SHALL 可以放大成整頁詳情，停在同一份文件；整頁的左上角 SHALL 有「終端機」，按下後回到原本的 agent。

沒有連線時 SHALL NOT 離開終端機，並說明原因；從右欄裡的連結打開另一個變更或討論時也一樣。

#### Scenario: 放大規格

- **WHEN** 使用者在右欄看規格時按放大，看完再按「終端機」
- **THEN** 整頁先停在規格；回來後終端機接著之前的內容，右欄仍是規格


<!-- @trace
source: add-herd-side-detail
updated: 2026-12-25T11:06:29+08:00
-->

---
### Requirement: 把選到的文字交給 agent

使用者在右欄選取文字時，SHALL 出現「交給 agent」。按下後 SHALL 把文字與出處放進終端機的輸入區，不送出，並把焦點移到終端機。選取的內容不見了（文件重讀、換到別的文件或收起來）時，SHALL NOT 留著「交給 agent」。選取的內容整段捲出看得見的範圍時，SHALL 先收起「交給 agent」，選取仍然保留；捲回來時 SHALL 再出現。它 SHALL NOT 蓋住內容上方的文件清單。

出處 SHALL 是檔案路徑與所在的標題。選到的文字不在任何檔案裡時，例如分析的結果，SHALL 寫變更或討論的名稱。

agent 在等使用者回答、終端機正在重新連線，或裡面的程式收到換行就會送出時，SHALL NOT 放進去，並說明原因。

#### Scenario: 問一段規格

- **WHEN** 使用者在 `bulk-export` 的規格選了一段情境，按「交給 agent」
- **THEN** 終端機的輸入區出現檔案路徑、所在的標題與那段文字，游標在最後面，agent 還沒有收到

#### Scenario: agent 在問問題

- **WHEN** `t17p` 正在等使用者選一個答案，使用者按「交給 agent」
- **THEN** 終端機沒有收到任何內容，畫面說明要先回答

#### Scenario: 程式分不出貼上的文字

- **WHEN** 終端機裡的程式把貼上的換行當成 Enter，使用者按「交給 agent」
- **THEN** 終端機沒有收到任何內容，畫面說明原因，選取的文字還在

#### Scenario: 選了很長的一段

- **WHEN** 選取的文字超過 4,000 個字
- **THEN** 只放出處與開頭的 4,000 個字，並註明後面省略

#### Scenario: 選取捲到看不見

- **WHEN** 使用者在 `bulk-export` 的規格選了一段情境，往下捲到那一段完全看不見，再捲回來
- **THEN** 看不見時沒有「交給 agent」，文件清單沒有被蓋住；捲回來後它又出現在那一段旁邊


<!-- @trace
source: add-herd-document-pages
updated: 2026-12-25T13:13:26+08:00
-->