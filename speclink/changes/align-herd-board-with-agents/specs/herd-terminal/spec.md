## MODIFIED Requirements

### Requirement: 從終端機卡回到專案

<!-- BEFORE: 返回的按鈕寫出會回到哪裡，例如「‹ 看板」 -->

終端機卡上方的最左邊 SHALL 有一顆房子圖示的按鈕，不寫字。按下後和點左欄的專案相同，停在上次選的檢視。滑鼠提示與螢幕閱讀器念的名稱 SHALL 相同，寫出專案與會停在哪裡：

| 專案 | 滑鼠提示 |
| --- | --- |
| `acme-web` 有看板，上次選的是看板 | 回到 acme-web 的看板 |
| `acme-web` 有看板，上次選的是路線圖 | 回到 acme-web 的路線圖 |
| `acme-web` 有看板，上次選的是手動驗收 | 回到 acme-web 的手動驗收 |
| `docs-site` 沒有看板 | 回到 docs-site 的 agent 清單 |

沒有看板的專案 SHALL 停在「Agent」，不論使用者有沒有選過「先不用，只開 agent」。

返回時終端機裡的程式 SHALL NOT 中斷。鍵盤焦點 SHALL 移到主區上方正在看的那一頁。

#### Scenario: 回到看板

- **WHEN** 使用者從 `acme-web` 的看板進入 `t17p`，再按左上角的房子
- **THEN** 主區是 `acme-web` 的看板，捲動位置不變，`t17p` 繼續工作

#### Scenario: 從路線圖進來

- **WHEN** 使用者在路線圖點 `t18k` 進入它的終端機，滑鼠停在左上角的房子上
- **THEN** 提示是「回到 acme-web 的路線圖」，按下後回到路線圖

#### Scenario: 沒有 Speclink 的專案

- **WHEN** 使用者進入 `docs-site` 的 `t1b8`，那個專案沒有 Speclink，也還沒選過「先不用，只開 agent」
- **THEN** 房子的提示是「回到 docs-site 的 agent 清單」，按下後是 `docs-site` 的 agent 清單，鍵盤焦點在「Agent」

#### Scenario: 沒有連線時

- **WHEN** Speclink Herd 和核心的連線中斷，使用者正在看 `t17p`
- **THEN** 房子停用，滑鼠提示說明現在沒有連線，主區仍是 `t17p` 的終端機
