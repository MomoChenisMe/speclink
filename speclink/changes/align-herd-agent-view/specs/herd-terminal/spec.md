## ADDED Requirements

### Requirement: 從終端機卡回到專案

終端機卡上方的最左邊 SHALL 有返回的按鈕，按下後和點左欄的專案相同。按鈕 SHALL 寫出會回到哪裡：

| 專案 | 按鈕的字 |
| --- | --- |
| 有看板，上次選的檢視是看板、路線圖或手動驗收 | 那個檢視的名稱 |
| 沒有看板 | Agent |

沒有看板的專案 SHALL 停在「Agent」，不論使用者有沒有選過「先不用，只開 agent」。

返回時終端機裡的程式 SHALL NOT 中斷。鍵盤焦點 SHALL 移到主區上方正在看的那一頁。

#### Scenario: 回到看板

- **WHEN** 使用者從 `acme-web` 的看板進入 `t17p`，再按左上角的「看板」
- **THEN** 主區是 `acme-web` 的看板，捲動位置不變，`t17p` 繼續工作

#### Scenario: 從路線圖進來

- **WHEN** 使用者在路線圖點 `t18k` 進入它的終端機
- **THEN** 左上角寫「路線圖」，按下後回到路線圖

#### Scenario: 沒有 Speclink 的專案

- **WHEN** 使用者進入 `docs-site` 的 `t1b8`，那個專案沒有 Speclink，也還沒選過「先不用，只開 agent」
- **THEN** 左上角寫「Agent」，按下後是 `docs-site` 的 agent 清單，鍵盤焦點在「Agent」

#### Scenario: 沒有連線時

- **WHEN** Speclink Herd 和核心的連線中斷，使用者正在看 `t17p`
- **THEN** 返回的按鈕停用，滑鼠提示說明現在沒有連線，主區仍是 `t17p` 的終端機
