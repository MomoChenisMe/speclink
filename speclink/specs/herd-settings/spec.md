# herd-settings Specification

## Purpose

Speclink Herd 的設定頁：從哪裡打開、怎麼分類、外觀的選擇，以及「關於」顯示什麼。邊界在於此 capability 只管 app 自己的設定，不含單一專案的 Speclink 設定；各分類裡屬於特定功能的內容，由那個功能的規格定義。

## Requirements

### Requirement: 從左欄下方打開設定

左欄下方 SHALL 有「設定」。打開後主區 SHALL 換成設定頁，左欄 SHALL 維持可見並持續更新。

#### Scenario: 打開設定時仍看得到誰在等

- **WHEN** 使用者打開設定，這時某個 agent 開始等使用者回答
- **THEN** 左欄那一列變成橘色，使用者點它就離開設定並進入那個 agent

#### Scenario: 離開設定

- **WHEN** 使用者正在看 `t17p`，打開設定後按「完成」或 Esc
- **THEN** 主區回到 `t17p`


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 設定依分類分頁

設定 SHALL 分成幾頁，左側列出分類名稱與圖示，一次顯示一頁。沒有內容的分類 SHALL NOT 列出。

#### Scenario: 切換分類

- **WHEN** 使用者在「一般」按「Herdr 用法」
- **THEN** 右側換成「Herdr 用法」的內容，左側標示目前的分類


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 選擇外觀

「一般」SHALL 讓使用者選擇外觀：跟隨系統、亮色或深色，預設跟隨系統。選擇 SHALL 立刻生效並在重開後保留。

#### Scenario: 固定用亮色

- **WHEN** 系統是深色，使用者選「亮色」，結束 app 再打開
- **THEN** Speclink Herd 是亮色

#### Scenario: 設定檔壞掉

- **WHEN** 保存設定的檔案內容無法解讀
- **THEN** app 以預設值打開，畫面說明原因與備份檔的位置，而且不自動寫入任何 agent 的規則檔


<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->

---
### Requirement: 關於頁顯示版本與來源

「關於」SHALL 顯示 Speclink Herd 的版本、連上的 herdr-core 版本、授權，以及原始碼與回報問題的連結。

#### Scenario: 回報問題前查版本

- **WHEN** 使用者打開「關於」，app 已連上 herdr-core 0.1.23
- **THEN** 頁面寫出 Speclink Herd 的版本與 herdr-core 0.1.23，可以一次複製兩個版本

<!-- @trace
source: add-herd-agent-guide
updated: 2026-12-24T10:58:17+08:00
-->