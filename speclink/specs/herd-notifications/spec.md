# herd-notifications Specification

## Purpose

Speclink Herd 在視窗以外提醒使用者的方式：什麼時候跳系統通知、通知寫什麼、點了去哪裡、Dock 數字怎麼算，以及 flockbell 開著時讓給它。邊界在於此 capability 不含左欄與終端機卡裡的狀態顯示，也不含 flockbell 自己的行為。

## Requirements

### Requirement: agent 開始等使用者時通知

清單上某個專案的 agent 開始等使用者時，Speclink Herd SHALL 跳出一則系統通知，寫出那一列的名稱、專案，以及在等什麼。

名稱和左欄相同，可能是 agent 自己取的標題。除此之外，通知 SHALL NOT 包含 agent 說的話或終端機的內容，因為鎖定畫面上也看得到。

#### Scenario: 人在瀏覽器時

- **WHEN** 使用者在看瀏覽器，`acme-web` 的 agent `bulk-export` 開始等使用者允許
- **THEN** 出現一則通知，標題是 `bulk-export`，內容是 `acme-web` 與「在等你允許」

#### Scenario: 回答後又再問

- **WHEN** 使用者回答了 `bulk-export`，它繼續工作，之後又問了另一個問題
- **THEN** 再出現一則通知


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: agent 做完或出錯時通知

清單上某個專案的 agent 從其他狀態變成做完或出錯時，Speclink Herd SHALL 跳出一則系統通知，寫出那一列的名稱、專案與狀態。做完的結果，使用者已經在別的 app 看過時 SHALL NOT 通知；出錯不看有沒有看過。

#### Scenario: 做完

- **WHEN** `bulk-export` 從工作中變成做完，使用者還沒看過
- **THEN** 出現一則通知，標題是 `bulk-export`，內容是 `acme-web` 與「做完了」


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 不重複打擾

下列情況 SHALL NOT 跳出通知：

- 使用者正在看著那個 agent：Speclink Herd 是正在操作的視窗，而且主區是它的終端機
- 打開 app 或加入專案時，agent 早就在那個狀態
- 和 herdr-core 斷線後接回，agent 的狀態和斷線前相同
- agent 一時不在清單上，回來時的狀態和離開前相同
- agent 不屬於清單上的任何專案

#### Scenario: 正在看著它

- **WHEN** 主區是 `bulk-export` 的終端機，Speclink Herd 是正在操作的視窗，它開始問使用者問題
- **THEN** 沒有通知

#### Scenario: 打開 app 時已經有人在等

- **WHEN** 有三個 agent 在等使用者，使用者這時才打開 Speclink Herd
- **THEN** 沒有通知，Dock 數字是 3

#### Scenario: 斷線後接回

- **WHEN** `bulk-export` 在等使用者，herdr-core 重新啟動，10 秒後接回，它仍在等
- **THEN** 沒有第二則通知

#### Scenario: 一時不在清單上

- **WHEN** `bulk-export` 在等使用者，它從左欄消失後又出現，仍在等
- **THEN** 沒有第二則通知


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 點通知到那個 agent

點通知時，Speclink Herd SHALL 到最前面，主區換成那個 agent 的終端機。視窗關著時 SHALL 先打開視窗。專案設定有沒儲存的修改時，換掉主區之前 SHALL 先問要不要捨棄，和點左欄的 agent 相同。

Speclink Herd 已經結束時，點舊的通知只會打開它，不會換到那個 agent。

#### Scenario: 點下通知

- **WHEN** 使用者關掉了 Speclink Herd 的視窗，但 app 還在執行，點 `bulk-export` 的通知
- **THEN** 視窗出現在最前面，主區是 `bulk-export` 的終端機，可以直接打字

#### Scenario: agent 已經結束

- **WHEN** 使用者點一則舊的通知，那個 agent 已經關掉
- **THEN** Speclink Herd 到最前面並說明它已經結束，沒有開啟或關閉任何東西


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: Dock 圖示寫出幾個在等

macOS 的 Dock 圖示 SHALL 顯示清單上的專案裡有幾個 agent 在等使用者。沒有任何一個在等時 SHALL NOT 顯示數字。

使用者還沒允許、或在系統設定裡不允許 Speclink Herd 的通知時，macOS 會把這個數字一起藏起來，不在這條需求的保證內。

#### Scenario: 兩個在等

- **WHEN** `acme-web` 有一個、`acme-api` 有一個 agent 在等使用者
- **THEN** Dock 圖示的數字是 2；使用者回答其中一個後變成 1

#### Scenario: 連不上 herdr-core

- **WHEN** 有兩個 agent 在等，herdr-core 停止
- **THEN** Dock 圖示沒有數字


<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: flockbell 開著時由它通知

flockbell 正在執行時，Speclink Herd SHALL NOT 跳出通知，也 SHALL NOT 顯示 Dock 數字。flockbell 結束後，Speclink Herd SHALL 在 15 秒內恢復，SHALL NOT 補發這段期間的通知。

#### Scenario: 兩個 app 都開著

- **WHEN** flockbell 正在執行，`bulk-export` 開始等使用者
- **THEN** 只有 flockbell 提醒，Speclink Herd 沒有通知，Dock 沒有數字

#### Scenario: 結束 flockbell

- **WHEN** 有一個 agent 在等使用者，使用者結束 flockbell
- **THEN** 15 秒內 Dock 出現 1，沒有補發通知

<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->