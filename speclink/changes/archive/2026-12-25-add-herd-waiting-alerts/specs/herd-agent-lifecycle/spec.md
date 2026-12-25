## MODIFIED Requirements

### Requirement: 用快捷鍵開啟與關閉

在 macOS 上，下列快捷鍵 SHALL 有作用，不論鍵盤焦點在終端機或其他地方：

| 按鍵 | 動作 |
| --- | --- |
| ⌘T | 在目前的專案開預設的 agent，和按「＋」相同 |
| ⌘⇧T | 在目前的專案開一般終端機 |
| ⌘W | 關閉主區正在看的 agent 或終端機，和按它的關閉按鈕相同 |

目前的專案是主區正在顯示的 agent、專案頁、看板、整頁詳情或專案設定所屬的專案；都沒有時，是清單上的第一個。

對話框或選單（包括展開的下拉選單）開著時，這些快捷鍵 SHALL NOT 有作用，⌘W 也 SHALL NOT 關閉視窗。其他時候主區沒有終端機，⌘W SHALL 維持 macOS 原本的行為，也就是關閉視窗。

#### Scenario: 在終端機裡按 ⌘T

- **WHEN** 使用者正在 `acme-web` 的 `t17p` 裡打字，按 ⌘T
- **THEN** `acme-web` 多一個預設的 agent，主區換成它，`t17p` 沒有收到任何按鍵

#### Scenario: 在看板按 ⌘T

- **WHEN** 主區是清單上第二個專案 `acme-api` 的看板，使用者按 ⌘T
- **THEN** `acme-api` 多一個預設的 agent，清單上第一個專案沒有改變

#### Scenario: ⌘W 遇到正在工作的

- **WHEN** 主區是正在工作的 `t17p`，使用者按一次 ⌘W
- **THEN** 終端機卡的關閉按鈕變成「關閉？」，3 秒內再按一次 ⌘W 才關閉

#### Scenario: 主區是設定頁

- **WHEN** 使用者打開設定，按 ⌘W
- **THEN** 視窗關閉，沒有任何 agent 被關閉

#### Scenario: 對話框開著時按 ⌘W

- **WHEN** 「加入專案」的對話框開著，使用者按 ⌘W
- **THEN** 對話框與視窗都還在，沒有任何 agent 被關閉

#### Scenario: 選單開著時按 ⌘T

- **WHEN** `acme-web` 的選單開著，使用者按 ⌘T
- **THEN** 選單還開著，沒有多出任何 agent

#### Scenario: 下拉選單展開時按 ⌘W

- **WHEN** 使用者打開設定，展開「外觀」的下拉選單，按 ⌘W
- **THEN** 下拉選單與視窗都還在，沒有任何 agent 被關閉
