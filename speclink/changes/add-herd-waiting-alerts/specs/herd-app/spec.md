## ADDED Requirements

### Requirement: 跳到下一個在等使用者的 agent

在 macOS 上按 ⌘J 時，主區 SHALL 換成下一個在等使用者的 agent，並取得鍵盤焦點。順序 SHALL 是左欄由上到下，從目前選取的那一列之後開始，到底後從頭繼續。

沒有任何 agent 在等時，主區 SHALL 不變，畫面 SHALL 短暫說明沒有 agent 在等。

#### Scenario: 依序處理三個

- **WHEN** 左欄由上到下有 `t11`、`t12`、`t13` 在等使用者，主區是 `t12`，使用者按兩次 ⌘J
- **THEN** 主區先換成 `t13`，再換成 `t11`

#### Scenario: 沒有人在等

- **WHEN** 沒有任何 agent 在等使用者，使用者按 ⌘J
- **THEN** 主區不變，畫面短暫寫出「沒有 agent 在等你」

### Requirement: 用快捷鍵打開設定

在 macOS 上按 ⌘, 時，Speclink Herd SHALL 打開設定頁，和按左欄下方的「設定」相同。

#### Scenario: 在終端機裡按

- **WHEN** 使用者正在 `t17p` 裡打字，按 ⌘,
- **THEN** 主區換成設定頁，`t17p` 沒有收到按鍵

### Requirement: 終端機卡下方提示快捷鍵

在 macOS 上，終端機卡下方 SHALL 有一行小字列出開 agent、開終端機、關閉與跳到下一個在等的四個快捷鍵。這一行 SHALL NOT 顯示 agent 的數量。

#### Scenario: 看著終端機

- **WHEN** 主區是 `t17p` 的終端機
- **THEN** 卡片下方寫出 ⌘T、⌘⇧T、⌘W、⌘J 與各自的用途，沒有任何數量
