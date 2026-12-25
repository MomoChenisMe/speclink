# herd-settings Specification

## Purpose

Speclink Herd 的設定頁：從哪裡打開、怎麼分類、外觀的選擇，以及「關於」顯示什麼。邊界在於此 capability 只管 app 自己的設定，不含單一專案的 Speclink 設定；各分類裡屬於特定功能的內容，由那個功能的規格定義。

## Requirements

### Requirement: 從左欄下方打開設定

左欄下方 SHALL 有「設定」。打開後左欄 SHALL 換成設定的分類，主區 SHALL 換成目前那一類的內容。這時 SHALL NOT 顯示 agent 清單，拖資料夾進左欄也 SHALL NOT 加入專案；搜尋與跳到下一個在等的 agent SHALL 照常可以用。

左欄最上面 SHALL 有返回。按返回或 Esc SHALL 離開設定，回到打開前的畫面。正在輸入文字，或對話框、選單開著時，按 Esc SHALL NOT 離開。

#### Scenario: 設定開著時有 agent 開始等

- **WHEN** 使用者在 macOS 打開設定，這時 `t17p` 開始等使用者回答
- **THEN** 出現系統通知，Dock 的數字多一個；點通知就離開設定並進入 `t17p`

#### Scenario: 離開設定

- **WHEN** 使用者正在看 `t17p`，打開設定後按返回或 Esc
- **THEN** 左欄是專案清單，主區回到 `t17p`

#### Scenario: 打字時按 Esc

- **WHEN** 使用者在設定裡輸入自己的 agent 的名稱，打到一半按 Esc
- **THEN** 仍在設定裡，打到一半的名稱還在


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->

---
### Requirement: 設定依分類分頁

設定 SHALL 分成幾頁，左欄列出分類名稱與圖示，一次顯示一頁。沒有內容的分類 SHALL NOT 列出。

分類上方 SHALL 有「搜尋設定」，用分類的名稱與那一頁裡每一列的名稱過濾分類，不分大小寫。一個都沒有時 SHALL 說明沒有符合的設定。搜尋 SHALL NOT 換掉右側的內容。

#### Scenario: 切換分類

- **WHEN** 使用者在「一般」按「Herdr 用法」
- **THEN** 右側換成「Herdr 用法」的內容，左欄標示目前的分類

#### Scenario: 搜尋一項設定

- **WHEN** 使用者在「搜尋設定」輸入「外觀」
- **THEN** 左欄只剩「一般」，因為外觀在那一頁；按下去就看得到

#### Scenario: 找不到

- **WHEN** 使用者輸入「字型」，沒有任何一頁有這一項
- **THEN** 左欄說明沒有符合的設定，右側的內容不變


<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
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

---
### Requirement: 選擇按開工時在哪裡做

設定的「Agent」SHALL 有「按『開工』時在哪裡做」，選項是「每次問我」「worktree」「主資料夾」，預設「每次問我」。選擇 SHALL 立刻生效並在重開後保留。

專案沒有開 worktree 流程時，不論怎麼選都 SHALL 在主資料夾做。這項設定 SHALL NOT 影響「全部開工」，它一律用 worktree。

#### Scenario: 固定用 worktree

- **WHEN** 使用者選「worktree」，再到看板按「開工」
- **THEN** 直接開 agent 並建立 worktree，沒有再問

#### Scenario: 固定用主資料夾但有人在用

- **WHEN** 使用者選「主資料夾」，主資料夾裡的 agent 正在實作一個還沒做完的變更，再按另一個變更的「開工」
- **THEN** 沒有開 agent，卡片寫出是哪個變更還沒做完，並提供「用 worktree」

#### Scenario: 舊的設定檔

- **WHEN** 使用者從沒有這項設定的版本更新上來
- **THEN** 選項是「每次問我」，其他設定不變

<!-- @trace
source: add-herd-start-work
updated: 2026-12-25T05:49:15+08:00
-->

---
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

<!-- @trace
source: add-herd-waiting-alerts
updated: 2026-12-25T11:25:21+08:00
-->

---
### Requirement: 列出快捷鍵

在 macOS 上，「一般」SHALL 列出 Speclink Herd 自己的七個快捷鍵與用途：開 agent、開終端機、關閉、跳到下一個在等的、搜尋、技能、設定。看板與路線圖的 ⌘F、專案設定的 ⌘S 屬於那一頁，和還沒有做的功能一樣 SHALL NOT 列出。

#### Scenario: 查快捷鍵

- **WHEN** 使用者打開「一般」
- **THEN** 頁面列出開 agent ⌘T、開終端機 ⌘⇧T、關閉 ⌘W、跳到下一個在等的 ⌘J、搜尋 ⌘K、技能 ⌘⇧N、設定 ⌘,


<!-- @trace
source: add-herd-search
updated: 2026-12-25T15:03:02+08:00
-->