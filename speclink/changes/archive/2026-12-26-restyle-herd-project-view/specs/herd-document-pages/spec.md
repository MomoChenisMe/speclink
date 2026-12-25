## MODIFIED Requirements

### Requirement: 專案主區的四頁
<!-- BEFORE: 「已封存」旁邊沒有數量 -->

規格在本機的專案，主區上方 SHALL 依序有「變更」「已封存」「規格」「手冊」四頁，圖示和 Speclink Desktop 相同。「已封存」旁邊 SHALL 寫出已封存的變更數；還沒讀到或讀不到時 SHALL NOT 寫數量。沒有 Speclink 的專案 SHALL NOT 有這四頁。

點左欄的專案名稱 SHALL 打開「變更」。在四頁之間切換時，每一頁 SHALL 保留捲動位置與搜尋文字。

#### Scenario: 切換頁面

- **WHEN** 使用者在「規格」搜尋 `export`、切到「手冊」，再切回「規格」
- **THEN** 仍是搜尋 `export` 的結果

#### Scenario: 從終端機回來

- **WHEN** 使用者在「手冊」時點左欄的 `t17p`，再點專案名稱
- **THEN** 主區是「變更」

#### Scenario: 封存一個變更

- **WHEN** `acme-web` 有 7 個已封存的變更，agent 又封存了 `add-team-invites`
- **THEN** 「已封存」旁邊的數量在 2 秒內從 7 變成 8，不必切到那一頁

#### Scenario: 專案沒有手冊

- **WHEN** 使用者打開「手冊」，專案還沒有產生過手冊
- **THEN** 說明還沒有手冊與怎麼產生，並提供「請 agent 產生手冊」

## ADDED Requirements

### Requirement: 主區上方只有一列

打開專案時，主區上方 SHALL 只有一列：左邊是這個專案的頁面，右邊是這個專案的動作。專案的名稱與路徑 SHALL NOT 寫在這一列；名稱在左欄，路徑在左欄的滑鼠提示裡。

| 專案的狀態 | 左邊 | 右邊 |
| --- | --- | --- |
| 規格在本機 | 變更、已封存、規格、手冊 | 技能、專案設定 |
| 沒有 Speclink，或只有規格資料夾 | Agent、Speclink | 技能、開預設的 agent |
| 規格在團隊的伺服器上，或找不到資料夾 | Agent | 技能、開預設的 agent |
| 設定檔讀不懂 | Agent | 技能、專案設定、開預設的 agent |

打開整頁詳情時，這一列 SHALL 換成返回與詳情的動作。按住這一列的空白處 SHALL 可以拖動視窗。

#### Scenario: 打開有 Speclink 的專案

- **WHEN** 使用者點左欄的 `acme-web`
- **THEN** 主區第一列左邊是四頁、右邊是「技能」「專案設定」，下一列就是「變更」的標題，沒有另一列寫 `acme-web` 與路徑

#### Scenario: 打開詳情再回來

- **WHEN** 使用者在路線圖點 `add-export-queue` 打開整頁詳情，再按返回
- **THEN** 詳情期間上方是返回與詳情的動作；回來後是四頁，停在路線圖

#### Scenario: 規格在團隊的伺服器上

- **WHEN** 使用者點規格在團隊伺服器上的 `acme-api`
- **THEN** 左邊只有「Agent」，右邊有開預設的 agent 的按鈕，沒有「專案設定」
