# herd-search Specification

## Purpose

Speclink Herd 左上角的搜尋：一次找清單上所有專案的 agent、變更、討論、規格、手冊與已封存的變更，並直接打開。邊界在於此 capability 不含各頁自己的搜尋框，也不找文件的全文。

## Requirements

### Requirement: 打開搜尋

左欄標題列的右邊 SHALL 有放大鏡，無障礙名稱是「搜尋」，滑鼠提示寫出快捷鍵。按下它或按 ⌘K SHALL 打開搜尋，焦點在輸入框。焦點在終端機時 ⌘K 也 SHALL 有作用，而且 SHALL NOT 送進終端機。

再按一次 ⌘K 或按 Esc SHALL 關閉，焦點 SHALL 回到打開前的地方。

#### Scenario: 在終端機裡打開

- **WHEN** 使用者在 `t17p` 的終端機打字到一半，按 ⌘K，再按 Esc
- **THEN** 搜尋打開再關閉，焦點回到終端機，打到一半的文字不變

#### Scenario: 用滑鼠打開

- **WHEN** 使用者在 `t17p` 的終端機打字到一半，按左欄標題列的放大鏡，再按 Esc
- **THEN** 搜尋打開再關閉，焦點回到終端機

#### Scenario: 還沒輸入

- **WHEN** 搜尋剛打開，還沒有輸入任何字
- **THEN** 列出所有 agent，在等使用者的排在最前面


<!-- @trace
source: restyle-herd-sidebar
updated: 2026-12-25T22:23:26+08:00
-->

---
### Requirement: 找得到的內容

搜尋 SHALL 涵蓋清單上每個專案，比對的內容如下，不分大小寫：

| 種類 | 比對 |
| --- | --- |
| agent | 名稱、編號、所屬專案 |
| 變更 | 名稱、提案的一行說明 |
| 討論 | 名稱、主題 |
| 規格 | 名稱、用途的一行說明、需求標題 |
| 手冊 | 頁面標題 |
| 已封存 | 變更的名稱 |

輸入好幾個詞時 SHALL 每個詞都要符合。搜尋 SHALL NOT 比對文件的全文。

#### Scenario: 需求標題

- **WHEN** 使用者輸入「超過上限」，`acme-api` 的規格 `api-rate-limit` 有一條需求叫「超過上限時回傳 429」
- **THEN** 結果有 `api-rate-limit`，寫出符合的那一條需求與 `acme-api`

#### Scenario: 兩個詞

- **WHEN** 使用者輸入 `export queue`
- **THEN** 找得到 `add-export-queue`，找不到只有 `export` 的項目

#### Scenario: 只出現在內文

- **WHEN** 使用者輸入的字只出現在某份提案的內文
- **THEN** 沒有那個變更，畫面說明只找名稱、說明與需求標題


<!-- @trace
source: add-herd-search
updated: 2026-12-25T15:03:02+08:00
-->

---
### Requirement: 結果的排列

結果 SHALL 依種類分組，順序是 agent、變更、討論、規格、手冊、已封存。每一項 SHALL 寫出名稱、專案，以及符合的那一行。

同一組裡名稱符合的 SHALL 排在說明符合的前面；目前的專案 SHALL 排在其他專案前面。每組 SHALL 先列 5 項，可以展開其餘的。

#### Scenario: 兩個專案都有

- **WHEN** 主區是 `acme-web`，兩個專案都有符合 `login` 的規格
- **THEN** `acme-web` 的規格排在 `acme-api` 的前面

#### Scenario: 沒有符合的

- **WHEN** 沒有任何項目符合
- **THEN** 說明沒有找到，並寫出找的是哪些內容


<!-- @trace
source: add-herd-search
updated: 2026-12-25T15:03:02+08:00
-->

---
### Requirement: 用鍵盤選並打開

方向鍵 SHALL 在所有組之間移動，Enter 或按一下 SHALL 打開選到的那一項並關閉搜尋：

- agent：進入它的終端機
- 變更與討論：它的整頁詳情，不看有沒有 agent
- 規格、手冊與已封存：那一份的內容

打開別的專案的項目時，主區 SHALL 換到那個專案。hc 沒有連上時，主區 SHALL 先說明連線的狀況，接回來之後顯示那一份。

選到的那一項不見了（例如 agent 結束）時 SHALL NOT 改選別的，Enter SHALL 沒有作用；再按方向鍵時 SHALL 從原本的位置接著選。

#### Scenario: 打開別的專案的規格

- **WHEN** 主區是 `acme-web`，使用者選 `acme-api` 的 `api-rate-limit` 並按 Enter
- **THEN** 主區是 `acme-api` 的那份規格，左上角回到 `acme-api` 的規格清單

#### Scenario: 打開有 agent 在做的變更

- **WHEN** `t17p` 正在做 `bulk-export`，使用者在搜尋選變更 `bulk-export` 並按 Enter
- **THEN** 主區是 `bulk-export` 的整頁詳情；選 agent 那一組的 `t17p` 才進入終端機

#### Scenario: 項目剛好不見

- **WHEN** 使用者按 Enter 時，那個變更剛被封存
- **THEN** 主區說明它已經封存，並可以打開已封存的那一份

#### Scenario: 選到的 agent 結束了

- **WHEN** 搜尋列出四個 agent，使用者選到第三個，它在按 Enter 之前結束
- **THEN** 沒有選到任何一項，Enter 不會打開別的 agent；按一次向下鍵時選到原本的第四個

#### Scenario: 沒有連線時打開規格

- **WHEN** hc 停了，使用者用搜尋打開 `api-rate-limit`
- **THEN** 主區說明 hc 沒在執行；接回來之後是 `api-rate-limit` 的內容


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 專案很多時仍然很快

清單上有 10 個專案、共 3,000 個項目時，每輸入一個字，結果 SHALL 在 100 毫秒內更新。第一次打開還在讀取時，SHALL 先顯示已經讀到的結果，並說明還在讀哪些專案。

#### Scenario: 剛打開 app

- **WHEN** 使用者打開 app 後立刻按 ⌘K 並輸入
- **THEN** agent 的結果馬上出現，其他種類讀完後加進來，選到的那一項不會跳走

#### Scenario: 其中一個專案讀不到

- **WHEN** `docs-site` 的資料夾不見了
- **THEN** 其他專案照常可以找，並說明 `docs-site` 讀不到

<!-- @trace
source: add-herd-search
updated: 2026-12-25T15:03:02+08:00
-->

---
### Requirement: 搜尋視窗寫出按鍵

搜尋視窗最下面 SHALL 固定寫出三個按鍵與用途：↑ ↓ 選擇、Enter 打開、Esc 關閉。視窗裡 SHALL NOT 有關閉的按鈕；按視窗外面 SHALL 也能關閉，焦點回到打開前的地方。

結果的名稱與說明裡，和輸入的字相同的部分 SHALL 標示出來，不分大小寫。

#### Scenario: 用滑鼠關閉

- **WHEN** 使用者在 `t17p` 的終端機按 ⌘K，再用滑鼠按視窗外面
- **THEN** 搜尋關閉，焦點回到 `t17p` 的終端機，主區沒有改變

#### Scenario: 標示符合的字

- **WHEN** 使用者輸入「匯出」，結果有說明是「建立匯出佇列」的變更 `add-export-queue`
- **THEN** 說明裡的「匯出」有底色，名稱沒有

#### Scenario: 結果很多時

- **WHEN** 結果超過視窗的高度，使用者捲動清單
- **THEN** 最下面的按鍵說明還在，沒有跟著捲走

<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->