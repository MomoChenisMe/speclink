# herd-roadmap Specification

## Purpose

Speclink Herd「變更」頁裡的路線圖：依波次列出變更與還沒寫的提案，寫出每一列是誰在做，並可以直接從那一列開工、跑下一步或寫提案。邊界在於此 capability 不含看板的內容、開工與下一步本身的規則，也不改變 Speclink Desktop 的路線圖。

## Requirements

### Requirement: 在看板與路線圖之間切換

有 Speclink 的專案，「變更」頁上方 SHALL 有「看板」與「路線圖」的切換。切換 SHALL NOT 重新讀取資料，也 SHALL NOT 影響正在進行的整批開工。

點別的專案、進入 agent 再回來時，SHALL 維持上次選的看法。重開 app 後 SHALL 回到看板。

#### Scenario: 切到路線圖再回來

- **WHEN** 使用者在看板搜尋 `invite`、切到路線圖，再切回看板
- **THEN** 看板仍是搜尋 `invite` 的結果，捲動位置不變

#### Scenario: 從終端機回來

- **WHEN** 使用者在路線圖點 `t17p` 進入終端機，再點左欄的專案名稱
- **THEN** 主區是路線圖


<!-- @trace
source: add-herd-roadmap
updated: 2026-12-25T07:35:41+08:00
-->

---
### Requirement: 路線圖的內容照 Desktop

路線圖的波次、圓點、依賴的線、圖例與尚未轉出的刀 SHALL 和 Speclink Desktop 的路線圖相同，包含停在一列時亮起整條路線，以及依賴成環時的說明。

只有可以做的事不同：尚未轉出的刀 SHALL NOT 顯示要複製的指令，改放「寫提案」；有 agent 正在談的討論，點它的名稱 SHALL 進入那個 agent 的終端機，沒有時 SHALL 打開那場討論的整頁詳情。

#### Scenario: 對照 Desktop

- **WHEN** 使用者在兩個 app 打開同一個專案的路線圖
- **THEN** 兩邊的波次、線與尚未轉出的刀都相同

#### Scenario: 點討論的名稱

- **WHEN** `t20b` 正在談 `bulk-export-plan`，使用者在尚未轉出的刀上點 `bulk-export-plan`
- **THEN** 主區是 `t20b` 的終端機

#### Scenario: 點沒有人在談的討論

- **WHEN** 沒有 agent 在談 `bulk-export-plan`，使用者在尚未轉出的刀上點 `bulk-export-plan`
- **THEN** 主區是 `bulk-export-plan` 的整頁詳情，回去時仍是路線圖

#### Scenario: 依賴成環

- **WHEN** `add-export-queue` 與 `add-export-storage` 互相依賴
- **THEN** 路線圖不畫波次與線，寫出成環的是哪幾個

#### Scenario: 沒有任何變更

- **WHEN** 專案沒有進行中的變更，也沒有尚未轉出的刀
- **THEN** 路線圖說明沒有進行中的變更


<!-- @trace
source: add-herd-detail-pages
updated: 2026-12-25T08:25:21+08:00
-->

---
### Requirement: 路線圖的列寫出誰在做

有 agent 在做的變更，那一列 SHALL 寫出 agent 的圖示、編號、狀態與正在做的那一步，內容和看板的卡片相同。按下它 SHALL 進入那個 agent 的終端機。點那一列的其他地方 SHALL 和點看板的卡片相同：有好幾個 agent 時進入在等使用者的，沒有 agent 時打開那個變更的整頁詳情。

#### Scenario: 三個同時在做

- **WHEN** 第 1 波有三個變更，各有一個 agent
- **THEN** 三列各寫出自己的 agent 與步驟，在等使用者的那一列是橘色

#### Scenario: 點列上的其他地方

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在等使用者），使用者點那一列的名稱
- **THEN** 主區是 `t19a` 的終端機

#### Scenario: 點沒有 agent 的列

- **WHEN** 沒有 agent 在做 `add-export-queue`，使用者點那一列的名稱
- **THEN** 主區是 `add-export-queue` 的整頁詳情

#### Scenario: agent 結束

- **WHEN** `t18k` 結束，`add-team-invites` 還有 3 項程式任務
- **THEN** 那一列的 `t18k` 消失，換成「開工」


<!-- @trace
source: add-herd-detail-pages
updated: 2026-12-25T08:25:21+08:00
-->

---
### Requirement: 從路線圖開工與跑下一步

沒有 agent 在做的列 SHALL 有和看板卡片同一顆的開工或下一步，能不能按、會問什麼與送給誰都 SHALL 相同。在等前面變更的列 SHALL NOT 有按鈕，並寫出在等哪些變更。

能同時開工的變更有兩個以上時，路線圖右上角 SHALL 有「全部開工」，和看板「提案中」標題的那一顆相同。

#### Scenario: 看著順序開工

- **WHEN** 使用者在路線圖按 `add-export-queue` 的「開工」，再選「用 worktree」
- **THEN** 開了一個新的 agent，那一列寫出它的編號與「實作」，主區仍是路線圖

#### Scenario: 前一波封存之後

- **WHEN** `add-export-page` 等的兩個變更都封存了
- **THEN** 它移到第 1 波，並出現「開工」


<!-- @trace
source: add-herd-roadmap
updated: 2026-12-25T07:35:41+08:00
-->

---
### Requirement: 從路線圖寫提案

尚未轉出的刀 SHALL 有「寫提案」，按下後 SHALL 只寫那一刀的提案，送給當初討論的 agent；它已經關掉時 SHALL 開一個新的。

同一份討論有一刀正在寫時，那一列 SHALL 寫出是哪個 agent 在寫，其他刀的按鈕 SHALL 停用並說明要等它寫完。提案寫好後，那一列 SHALL 移到所屬的波次。

#### Scenario: 寫其中一刀

- **WHEN** `bulk-export-plan` 還有 `add-export-page` 與 `add-export-history` 沒轉出，使用者按 `add-export-page` 的「寫提案」
- **THEN** agent 只寫 `add-export-page`；寫的時候 `add-export-history` 的按鈕不能按；寫好後 `add-export-page` 移到所屬的波次

#### Scenario: 寫到一半停下來

- **WHEN** 寫提案的 agent 在寫好之前就結束了
- **THEN** 那一刀留在尚未轉出，「寫提案」可以再按

#### Scenario: 要等條件的刀

- **WHEN** 結論註明 `add-export-history` 要等試用之後才能寫，使用者按它的「寫提案」
- **THEN** 開始寫之前先說明它在等什麼，使用者確認後才送出

<!-- @trace
source: add-herd-roadmap
updated: 2026-12-25T07:35:41+08:00
-->