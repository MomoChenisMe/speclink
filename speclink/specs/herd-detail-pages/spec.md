# herd-detail-pages Specification

## Purpose

Speclink Herd 裡變更與討論的整頁詳情：看提案、規格、設計、任務、排程與品質關卡的紀錄，並在同一頁開工或跑下一步。邊界在於此 capability 不含終端機旁邊的右欄、規格與手冊的頁面，也不含開工與下一步的規則。

## Requirements

### Requirement: 從看板與路線圖打開整頁詳情

點看板的變更卡片或路線圖的變更，主區 SHALL 顯示那個變更的整頁詳情。點討論卡或路線圖上討論的名稱，SHALL 顯示那場討論的整頁詳情。有沒有 agent 在做 SHALL NOT 影響打開的是哪一頁。

有 agent 在做的，整頁詳情 SHALL 有每個 agent 的按鈕，按下後進入它的終端機。

#### Scenario: 看還沒開工的變更

- **WHEN** 使用者點提案中的 `add-export-queue`
- **THEN** 主區是它的整頁詳情，先顯示提案

#### Scenario: 有人在做的

- **WHEN** `bulk-export` 有 `t17p` 在做，使用者點它的卡片，再按詳情裡的 `t17p`
- **THEN** 主區先是 `bulk-export` 的整頁詳情，`t17p` 繼續工作；按下後主區換成 `t17p` 的終端機


<!-- @trace
source: open-herd-cards-in-detail
updated: 2026-12-26T16:40:12+08:00
-->

---
### Requirement: 回到原本的地方

整頁詳情的左上角 SHALL 有回去的按鈕，寫出會回到看板、路線圖、手動驗收、「已封存」、「規格」還是「手冊」；上一頁是另一頁詳情時，SHALL 寫出它的名稱；從終端機旁邊打開時，SHALL 寫「終端機」。按下它或按 Esc SHALL 回到進入前的看法，捲動位置與搜尋文字不變；上一頁是另一頁詳情時 SHALL 回到那一份，並 MAY 從頭顯示；從終端機旁邊打開的回到那個 agent 的終端機。中途打開過設定或專案設定時，「變更」「已封存」「規格」「手冊」四頁的搜尋、捲動位置與手冊停在哪一頁 MAY 從頭開始。選單或對話框開著時，Esc SHALL 只關掉它。

#### Scenario: 從路線圖進入

- **WHEN** 使用者從路線圖點 `add-export-queue`，看完按 Esc
- **THEN** 主區是路線圖，捲動位置和離開時相同

#### Scenario: 從相關的討論一路點過去

- **WHEN** 使用者從 `add-export-queue` 點它的來源討論，再按左上角的按鈕
- **THEN** 回到 `add-export-queue` 的詳情，再按一次才回到看板

#### Scenario: 從終端機旁邊打開

- **WHEN** 使用者在 `t17p` 旁邊把 `add-export-queue` 放大成整頁，看完按 Esc
- **THEN** 回到 `t17p` 的終端機，內容接著離開時的地方

#### Scenario: 從規格清單進入

- **WHEN** 使用者在「規格」點 `api-rate-limit`
- **THEN** 左上角的按鈕寫「返回規格」，按下後回到規格的清單


<!-- @trace
source: add-herd-document-pages
updated: 2026-12-25T13:13:26+08:00
-->

---
### Requirement: 詳情的內容照 Desktop

整頁詳情的文件清單、內容、狀態與本頁目錄 SHALL 和 Speclink Desktop 的詳情頁相同。檔案改變時內容 SHALL 在 2 秒內更新，捲動位置不變。

#### Scenario: 對照 Desktop

- **WHEN** 使用者在兩個 app 打開同一個變更的任務
- **THEN** 群組、任務、數字與手動任務的提示都相同

#### Scenario: 變更在這段期間封存了

- **WHEN** 詳情開著時，agent 把這個變更封存了
- **THEN** 畫面說明它已經封存，並提供回到看板的按鈕，與打開已封存那一份的按鈕；從路線圖打開的則回到路線圖

#### Scenario: 文件還沒寫

- **WHEN** 變更還沒有設計文件，使用者點「設計」
- **THEN** 內容說明這個變更沒有設計文件


<!-- @trace
source: add-herd-search
updated: 2026-12-25T15:03:02+08:00
-->

---
### Requirement: 在詳情裡開工與跑下一步

整頁詳情的右上角 SHALL 有和卡片相同的開工或下一步，能不能按、會問什麼與送給誰都 SHALL 相同。按下後主區 SHALL 停在詳情，並寫出是哪個 agent 在做；按它 SHALL 進入終端機。

#### Scenario: 看完就開工

- **WHEN** 使用者在 `add-export-queue` 的詳情按「開工」，再選「用 worktree」
- **THEN** 開了一個新的 agent，右上角寫出它的編號與「實作」，主區仍是詳情

#### Scenario: 被擋住

- **WHEN** `add-export-page` 在等前面兩個變更
- **THEN** 右上角沒有「開工」，寫出在等哪兩個


<!-- @trace
source: add-herd-detail-pages
updated: 2026-12-25T08:25:21+08:00
-->

---
### Requirement: 詳情裡的其他動作

變更的詳情 SHALL 有分析、退回提案中、刪除、勾選任務、移動任務、全部已完成、重置任務與修改前置，行為和 Desktop 相同；退回與刪除 SHALL 先確認。

變更與討論的詳情 SHALL NOT 有直接封存。這一條只適用 Speclink Herd。

#### Scenario: 刪除提案

- **WHEN** 使用者在提案中的 `add-export-history` 選「刪除」並確認
- **THEN** 它的資料夾被刪除，主區回到看板，看板上沒有它

#### Scenario: agent 正在改同一份任務

- **WHEN** agent 剛完成第 4 項，使用者同時勾了第 7 項
- **THEN** 兩項都是完成，沒有一項被蓋掉

#### Scenario: 寫不進去

- **WHEN** 任務檔案不能寫入，使用者勾了一項
- **THEN** 那一項恢復成沒有勾，畫面說明原因


<!-- @trace
source: add-herd-detail-pages
updated: 2026-12-25T08:25:21+08:00
-->

---
### Requirement: 用別的 app 打開文件

整頁詳情 SHALL 有「開啟」選單，對象是目前那一份文件：用預設的 app 打開、在 Finder 顯示、複製路徑。變更在 worktree 裡時，SHALL 是 worktree 裡的那一份。

#### Scenario: 打開 worktree 裡的規格

- **WHEN** `bulk-export` 有 worktree，使用者在它的規格按「在 Finder 顯示」
- **THEN** Finder 選到的是 worktree 裡的檔案

#### Scenario: 檔案不見了

- **WHEN** 文件在打開之前被刪除
- **THEN** 選單的項目停用，沒有打開別的檔案

<!-- @trace
source: add-herd-detail-pages
updated: 2026-12-25T08:25:21+08:00
-->