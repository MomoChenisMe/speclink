## Purpose

Speclink Herd 主區的終端機：使用者在這裡直接和 agent 或 shell 對話，包含輸入、顯示、貼上、連結、大小、斷線接回，以及終端機卡上方的動作。邊界在於此 capability 不含開啟與結束 agent，也不含左欄的內容。

## ADDED Requirements

### Requirement: 終端機卡上方和左欄寫同一個名稱

終端機卡的上方 SHALL 以圖示與粗體的名稱開頭，後面接編號與正在做的事，並顯示狀態圓點與狀態文字。名稱、正在做的事與狀態 SHALL 和左欄的那一列相同。

#### Scenario: 對照左欄

- **WHEN** 左欄的 `t18k` 那一列寫著 `bulk-export`、「實作」與「工作中」，使用者點它
- **THEN** 終端機卡上方依序是圖示、`bulk-export`、`t18k` 與「實作」，並有藍色圓點與「工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」

### Requirement: 複製編號

終端機卡上方的編號旁 SHALL 有複製按鈕，按下後剪貼簿 SHALL 是那個編號。

#### Scenario: 把編號告訴另一個 agent

- **WHEN** 使用者按 `t18k` 旁的複製按鈕，再到另一個終端機貼上
- **THEN** 貼上的文字是 `t18k`，按鈕曾短暫顯示已複製
