## ADDED Requirements

### Requirement: 把資料夾拖進左欄加入專案

使用者把資料夾拖進左欄放開時，Speclink Herd SHALL 把它加入專案清單，結果和在「加入專案」選那個資料夾相同。一次拖好幾個時 SHALL 逐一加入，其中一個失敗 SHALL NOT 影響其他的。還沒處理完又拖了別的東西，因此沒有加入的，畫面 SHALL 說明要再拖一次。

拖著東西經過左欄時，左欄 SHALL 標示可以放開。對話框開著時 SHALL NOT 接受拖放。

#### Scenario: 拖一個資料夾

- **WHEN** 使用者從 Finder 把 `/work/acme-web` 拖進左欄放開
- **THEN** 左欄多一組 `acme-web`，已經在那個資料夾裡的 agent 立刻列在底下

#### Scenario: 已經在清單上

- **WHEN** 使用者拖進兩個資料夾，其中 `/work/acme-web` 已經在清單上
- **THEN** 另一個照常加入，畫面說明 `acme-web` 已經加入過

#### Scenario: 拖的是檔案

- **WHEN** 使用者把一個檔案拖進左欄放開
- **THEN** 清單不變，畫面說明只能拖資料夾

#### Scenario: 拖的是應用程式

- **WHEN** 使用者在 macOS 把 `Acme.app` 拖進左欄放開。Finder 把它顯示成一個檔案，裡面沒有 agent 在工作，也不在清單上
- **THEN** 清單不變，畫面說明只能拖資料夾

### Requirement: 移出清單後可以放回來

把專案移出清單後，畫面 SHALL 說明資料夾與 agent 都沒有動，並提供「放回來」。按下後，專案 SHALL 回到清單上原本的位置。

「放回來」SHALL 留 10 秒。還留著時又移出別的專案，SHALL 合成一則並重新計時，按一次全部放回原本的位置。放不回去時 SHALL 說明原因，並重新留 10 秒讓使用者再按一次。

#### Scenario: 按錯了

- **WHEN** 清單依序是 `acme-web`、`acme-api`、`docs-site`，使用者把 `acme-api` 移出清單，再按「放回來」
- **THEN** 清單仍依序是 `acme-web`、`acme-api`、`docs-site`，`acme-api` 的 agent 列在底下

#### Scenario: 連續移出兩個

- **WHEN** 清單依序是 `acme-web`、`acme-api`、`docs-site`，使用者移出 `acme-api`，3 秒後再移出 `docs-site`，然後按「放回來」
- **THEN** 畫面只有一則說明，列出這兩個專案；按下後清單依序是 `acme-web`、`acme-api`、`docs-site`

#### Scenario: 放不回去

- **WHEN** 使用者移出 `acme-api` 9 秒後按「放回來」，但清單檔寫不進去
- **THEN** 清單不變，畫面說明沒有放回 `acme-api` 與原因，「放回來」再留 10 秒

#### Scenario: 資料夾在這段期間不見了

- **WHEN** 使用者移出 `acme-api` 之後刪掉它的資料夾，再按「放回來」
- **THEN** `acme-api` 回到清單，標示「找不到資料夾」
