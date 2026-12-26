## MODIFIED Requirements

### Requirement: Dock 圖示寫出幾個在等

<!-- BEFORE: 只算在等使用者的 -->

macOS 的 Dock 圖示 SHALL 顯示有幾個 agent 輪到使用者，和左欄的「輪到你」（`herd-your-turn`）是同一個數字。一個都沒有時 SHALL NOT 顯示數字。

關掉「agent 在等使用者時」的通知（`herd-settings`）時 SHALL NOT 顯示數字；左欄的「輪到你」不受影響。

使用者還沒允許、或在系統設定裡不允許 Speclink Herd 的通知時，macOS 會把這個數字一起藏起來，不在這條需求的保證內。

#### Scenario: 兩個在等

- **WHEN** `acme-web` 有一個、`acme-api` 有一個 agent 在等使用者
- **THEN** Dock 圖示的數字是 2；使用者回答其中一個，它繼續工作後變成 1

#### Scenario: 連不上 herdr-core

- **WHEN** 有兩個 agent 在等，herdr-core 停止
- **THEN** Dock 圖示沒有數字

#### Scenario: 做完的也算

- **WHEN** `t12` 在等使用者，`t11` 做完了，統籌者底下的 `t31` 也做完了
- **THEN** Dock 圖示的數字是 2；使用者在「輪到你」把 `t11` 打勾後變成 1
