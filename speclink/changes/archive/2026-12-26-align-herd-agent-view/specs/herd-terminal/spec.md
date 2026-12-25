## MODIFIED Requirements

### Requirement: 終端機卡上方和左欄寫同一個名稱
<!-- BEFORE: 上方以圖示開頭，前面沒有返回的按鈕 -->

終端機卡上方在返回的按鈕之後 SHALL 是圖示與粗體的名稱，後面接編號與正在做的事，並顯示狀態圓點與狀態文字。名稱、編號、正在做的事與圓點的顏色 SHALL 和左欄的那一列相同。左欄只寫圓點的狀態，這裡 SHALL 仍然寫出文字。

#### Scenario: 對照左欄

- **WHEN** 左欄的 `t18k` 那一列寫著 `bulk-export` 與「實作」，圓點是藍色，使用者點它
- **THEN** 終端機卡上方在返回的按鈕之後，依序是圖示、`bulk-export`、`t18k` 與「實作」，並有藍色圓點與「工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」

### Requirement: 終端機大小跟著正在操作的視窗
<!-- BEFORE: 沒有提到拖動右欄的分隔線 -->

終端機的欄數與列數 SHALL 填滿終端機的那張卡：旁邊沒有右欄時是整個主區，有右欄時是右欄以外的部分。使用者拖動右欄的分隔線時，SHALL 等放開之後才依新的寬度填滿。同一個終端機在好幾個視窗開著時，大小 SHALL 由使用者正在操作的那個視窗決定，其他視窗 SHALL NOT 搶走。

#### Scenario: 調整視窗大小

- **WHEN** 使用者把 Speclink Herd 的視窗拉寬
- **THEN** 終端機的欄數變多，程式依新的寬度重新排版

#### Scenario: 旁邊出現右欄

- **WHEN** 使用者正在操作 Speclink Herd，`t17p` 標記了變更，右邊出現右欄
- **THEN** `t17p` 的欄數變少，程式依新的寬度重新排版，沒有字被右欄蓋住

#### Scenario: 在背景時不改變大小

- **WHEN** 使用者正在 Herdr 裡操作 `t17p`，Speclink Herd 在背景也開著 `t17p`
- **THEN** `t17p` 維持 Herdr 視窗的大小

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
