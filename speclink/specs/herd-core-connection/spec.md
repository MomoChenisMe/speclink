# herd-core-connection Specification

## Purpose

Speclink Herd 和 herdr-core（指令 `hc`）之間的連線：從哪裡連、清單怎麼保持最新、斷線後怎麼接回，以及連不上時告訴使用者原因與下一步。本 capability 只管讀取終端機清單與事件，不管終端機畫面的輸入輸出，也不管開啟或結束 agent。

## Requirements

### Requirement: 經 socket 讀取終端機清單與事件

Speclink Herd SHALL 直接連 herdr-core 的 socket 取得終端機清單與事件。讀取資料時 SHALL NOT 執行 `hc` 指令，因為 `hc` 指令會啟動已停止的核心。

socket 的位置 SHALL 依下列順序決定，取第一個有值的：

| 順序 | 來源 | 位置 |
| --- | --- | --- |
| 1 | 環境變數 `HC_SOCKET` | 該變數的值 |
| 2 | 環境變數 `XDG_STATE_HOME` | `<XDG_STATE_HOME>/herdr-core/<session>/<session>.sock` |
| 3 | 使用者的家目錄 | `<家目錄>/.local/state/herdr-core/<session>/<session>.sock` |

`<session>` 是環境變數 `HC_SESSION` 的值，沒有設定時是 `default`。

#### Scenario: 開啟 app 時連上執行中的核心

- **WHEN** herdr-core 正在執行，使用者打開 Speclink Herd
- **THEN** 左欄列出屬於清單上各專案的終端機

#### Scenario: 指定的 socket 優先

- **WHEN** 以環境變數 `HC_SOCKET` 指向另一個執行中的核心，並打開 Speclink Herd
- **THEN** 左欄列出的是那個核心的終端機，不是預設核心的


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 終端機清單保持最新

左欄 SHALL 隨 herdr-core 的事件更新，不需要使用者重新整理。更新的時限 SHALL 依變化的種類而定：

| 變化 | 左欄更新的時限 |
| --- | --- |
| 終端機開啟、結束或被移除 | 1 秒 |
| agent 的狀態、標題或標籤改變 | 1 秒 |
| 終端機換到另一個資料夾 | 10 秒 |

#### Scenario: agent 開始等使用者

- **WHEN** 某個 agent 的狀態從工作中變成等使用者回答
- **THEN** 它在左欄的那一列在 1 秒內改成「在等你」的樣子

#### Scenario: 終端機結束

- **WHEN** 左欄上的某個終端機結束
- **THEN** 它的那一列在 1 秒內消失

#### Scenario: 終端機換資料夾

- **WHEN** 使用者在終端機裡從專案甲的資料夾切到專案乙的資料夾，兩個專案都在清單上
- **THEN** 10 秒內，這個終端機的列從專案甲移到專案乙


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 斷線後自動接回

連線中斷後，Speclink Herd SHALL 每 2 秒嘗試連線一次，直到接回為止。接回後 SHALL 重新讀取整份清單，不沿用斷線前的內容。

#### Scenario: 核心重新啟動

- **WHEN** herdr-core 停止後又重新啟動，Speclink Herd 一直開著
- **THEN** 核心可以連線後的 5 秒內，左欄列出目前的終端機，使用者不需要重開 app

#### Scenario: 斷線期間結束的終端機

- **WHEN** 某個終端機在斷線期間結束，之後連線接回
- **THEN** 左欄沒有那個終端機


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 不自動啟動已停止的核心

Speclink Herd SHALL NOT 自動啟動 herdr-core。只有使用者按下「啟動 hc」時，app 才 SHALL 啟動它。

#### Scenario: 打開 app 時核心沒在執行

- **WHEN** hc 已安裝但核心已停止，使用者打開 Speclink Herd 並停留 10 秒
- **THEN** 核心仍然是停止的，主區顯示「hc 沒在執行」與「啟動 hc」按鈕

#### Scenario: 使用者按下啟動

- **WHEN** 使用者按下「啟動 hc」，而且啟動成功
- **THEN** 說明畫面消失，左欄列出目前的終端機

#### Scenario: 啟動失敗

- **WHEN** 使用者按下「啟動 hc」，而 hc 以錯誤結束
- **THEN** 說明畫面顯示 hc 回報的第一行錯誤，按鈕恢復可以按


<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->

---
### Requirement: 連不上時說明原因與下一步

連不上 herdr-core 時，主區 SHALL 顯示原因與使用者的下一步。原因 SHALL 分成下列四種：

| 情況 | 主區顯示的原因 | 下一步 |
| --- | --- | --- |
| 找不到 `hc` 執行檔 | 這台電腦還沒安裝 hc | 官方的安裝指令與複製按鈕 |
| 找得到 `hc`，連不上 socket，或讀到第一份清單之前就斷線、逾時 | hc 沒在執行 | 「啟動 hc」按鈕 |
| 連得上，但協定版本不同、缺少需要的功能，或 hc 拒絕給終端機清單、給的清單讀不懂 | hc 和 Speclink Herd 的版本不合 | 先更新 hc 的指令與複製按鈕；知道 hc 版本時一併寫出 |
| 在 Windows 上執行 | 這個平台還不支援 | 沒有按鈕 |

專案清單在這四種情況下 SHALL 仍然列在左欄。

#### Scenario: 沒有安裝 hc

- **WHEN** 電腦上沒有 `hc`，使用者打開 Speclink Herd
- **THEN** 主區顯示「這台電腦還沒安裝 hc」與官方的安裝指令，按下複製後剪貼簿裡是那一行指令

#### Scenario: 安裝後自動往下走

- **WHEN** 使用者在說明畫面開著的時候裝好 hc 並啟動核心
- **THEN** 5 秒內說明畫面消失，左欄列出終端機，使用者不需要重開 app

#### Scenario: 版本不合

- **WHEN** 核心回報不支援 app 使用的協定版本
- **THEN** 主區顯示版本不合的說明與更新 hc 的指令，左欄不列出終端機

#### Scenario: 專案清單仍然看得到

- **WHEN** 清單上有兩個專案，hc 沒在執行
- **THEN** 左欄列出這兩個專案，各專案底下沒有終端機

<!-- @trace
source: add-herd-app-shell
updated: 2026-12-23T20:41:56+08:00
-->