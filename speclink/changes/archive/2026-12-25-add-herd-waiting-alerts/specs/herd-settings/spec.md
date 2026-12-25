## ADDED Requirements

### Requirement: 選擇要收到哪些通知

在 macOS 上，「一般」SHALL 有兩個開關，預設都打開，選擇 SHALL 立刻生效並在重開後保留：

- agent 在等使用者時：管系統通知與 Dock 數字
- agent 做完或出錯時：只管系統通知

flockbell 正在執行時，這兩個開關旁 SHALL 說明目前由它通知；開關 SHALL 仍可以調整。頁面開著時 flockbell 開啟或結束，說明 SHALL 在 15 秒內跟著改變。其他平台還沒有系統通知，SHALL NOT 顯示這兩個開關。

#### Scenario: 關掉做完的通知

- **WHEN** 使用者關掉「agent 做完或出錯時」，之後 `t17p` 做完、`t18k` 開始等使用者
- **THEN** 只有 `t18k` 的通知

#### Scenario: 關掉等待的通知

- **WHEN** Dock 數字是 2，使用者關掉「agent 在等使用者時」
- **THEN** Dock 數字立刻消失，之後 agent 開始等使用者也沒有通知

#### Scenario: 舊的設定檔

- **WHEN** 使用者從沒有通知設定的版本更新上來
- **THEN** 兩個開關都是打開的，其他設定不變

### Requirement: 列出快捷鍵

在 macOS 上，「一般」SHALL 列出 Speclink Herd 自己的六個快捷鍵與用途：開 agent、開終端機、關閉、跳到下一個在等的、技能、設定。看板與路線圖的 ⌘F、專案設定的 ⌘S 屬於那一頁，和還沒有做的功能一樣 SHALL NOT 列出。

#### Scenario: 查快捷鍵

- **WHEN** 使用者打開「一般」
- **THEN** 頁面列出開 agent ⌘T、開終端機 ⌘⇧T、關閉 ⌘W、跳到下一個在等的 ⌘J、技能 ⌘⇧N、設定 ⌘,
