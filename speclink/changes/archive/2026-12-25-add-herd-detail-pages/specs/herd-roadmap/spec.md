## MODIFIED Requirements

### Requirement: 路線圖的內容照 Desktop
<!-- BEFORE: 沒有 agent 在談的討論，名稱不能點 -->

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

### Requirement: 路線圖的列寫出誰在做
<!-- BEFORE: 沒有寫沒有 agent 的列點了會怎樣 -->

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
