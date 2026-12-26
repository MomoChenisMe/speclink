## MODIFIED Requirements

### Requirement: 開的 agent 帶上來源標籤
<!-- BEFORE: 只帶 flockbell.source 與 flockbell.open，沒有記下在哪個專案開的 -->

Speclink Herd 開的 agent 與終端機 SHALL 帶上標籤 `flockbell.source=speclink-herd`、`speclink-herd.project`，以及 `flockbell.open`。`speclink-herd.project` 的值是在哪個專案開的，寫專案在清單上的路徑；`flockbell.open` 的值是能回到這一個 agent 的網址。

同一個專案已經有終端機在 Herdr 的某個空間時，SHALL 另外帶上 `herdr.space`，讓它也出現在那個空間；沒有時 SHALL NOT 帶。

#### Scenario: Herdr 也看得到

- **WHEN** `acme-web` 有兩個 agent 開在 Herdr 的同一個空間，使用者在 Speclink Herd 為 `acme-web` 開新的 agent
- **THEN** 新的 agent 也出現在 Herdr 的那個空間

#### Scenario: 專案不在 Herdr 裡

- **WHEN** 沒有任何 `acme-api` 的終端機在 Herdr 的空間裡，使用者為 `acme-api` 開 agent
- **THEN** agent 照常開啟並出現在 Speclink Herd，Herdr 的視窗不變

#### Scenario: 開好就切到別的資料夾

- **WHEN** 使用者在 `acme-web` 開了終端機 `t17p`，立刻切到清單以外的 `/work/playground`
- **THEN** `t17p` 一直列在 `acme-web` 底下，沒有消失過

#### Scenario: 從 flockbell 回來

- **WHEN** 使用者在 flockbell 點 Speclink Herd 開的 agent `t17p`
- **THEN** Speclink Herd 到最前面，主區是 `t17p` 的終端機

#### Scenario: 網址指到不存在的 agent

- **WHEN** 使用者打開的網址指到已經關掉的 `t17p`
- **THEN** Speclink Herd 到最前面並說明 `t17p` 已經結束，沒有開啟或關閉任何東西

## ADDED Requirements

### Requirement: 補上專案與來源的標籤

左欄列出的終端機，不論從哪裡開的，Speclink Herd SHALL 讓它帶著下表的標籤，缺少或不同時補上：

| 標籤 | 值 |
| --- | --- |
| `speclink-herd.project` | 它所屬的專案，寫專案在清單上的路徑 |
| `flockbell.source` | `speclink-herd` |
| `flockbell.open` | 能回到它的網址 |

- 從它自己開始，沿著開它的終端機往上找，第一個 `flockbell.source` 是別的 app 時，SHALL 只補 `speclink-herd.project`
- 其他標籤 SHALL NOT 改變，包括 `herdr.space`
- 左欄列出終端機、把它改列到另一個專案底下，或 app 打開之後，SHALL 在 5 秒內補上
- 寫不進去時 SHALL 在 10 秒後再試，左欄 SHALL 照常顯示，SHALL NOT 跳出錯誤
- 終端機不再列在左欄時，已經有的標籤 SHALL 留著

Speclink Herd 沒有開著時不補，下次打開時才補。

#### Scenario: agent 再開 agent

- **WHEN** Speclink Herd 開的 `t26r` 用 `hc run --bg` 在同一個專案開了 `t2k1`，沒有加任何來源的標籤
- **THEN** 5 秒內 flockbell 把 `t2k1` 列在 Speclink Herd，點它會到 Speclink Herd 的 `t2k1`

#### Scenario: 從 Herdr 開的

- **WHEN** 使用者在 Herdr 的空間裡為 `acme-web` 開了 `t1t3`，`acme-web` 在 Speclink Herd 的清單上
- **THEN** 5 秒內 flockbell 把 `t1t3` 列在 Speclink Herd；Herdr 仍在原本的空間裡顯示它

#### Scenario: 別的 app 開的

- **WHEN** 別的 app 在 `acme-web` 的資料夾開了 `t1ng`，標籤是 `flockbell.source=acme-studio`
- **THEN** 左欄列出 `t1ng`，flockbell 仍把它列在那個 app，點它也到那個 app

#### Scenario: 換到另一個專案

- **WHEN** `t17p` 從 `acme-web` 換到清單上的 `acme-api`，之後再換到清單以外的 `/work/playground`
- **THEN** `t17p` 留在 `acme-api` 底下，沒有回到 `acme-web`

#### Scenario: 打開之前就在執行的

- **WHEN** Speclink Herd 沒有開著時，`acme-web` 的 agent 開了 `t2k2`，之後使用者打開 Speclink Herd
- **THEN** 5 秒內 `t2k2` 帶著三個標籤

#### Scenario: herdr-core 拒絕寫標籤

- **WHEN** herdr-core 拒絕第一次寫 `t2k1` 的標籤
- **THEN** 左欄照常列出 `t2k1`，沒有錯誤訊息，10 秒後再寫一次

##### Example: 要補哪些

| 自己的 `flockbell.source` | 開它的那一個的 `flockbell.source` | 補上 |
| --- | --- | --- |
| （沒有） | （沒有開它的） | 三個 |
| （沒有） | `speclink-herd` | 三個 |
| （沒有） | `acme-studio` | 只有 `speclink-herd.project` |
| `acme-studio` | `speclink-herd` | 只有 `speclink-herd.project` |
| `speclink-herd` | `acme-studio` | 三個 |

---
### Requirement: 重新打開的 agent 回到原本的專案

重新打開剛關掉的 agent 時，它 SHALL 列在關掉前所屬的專案底下，即使它的資料夾不在那個專案裡。

#### Scenario: 關掉時不在專案的資料夾裡

- **WHEN** `acme-web` 的 Claude Code `t17p` 在 `/work/playground` 裡，使用者關掉它，再按「重新打開」
- **THEN** 新的終端機在 `/work/playground` 裡，列在 `acme-web` 底下，主區換成它
