## ADDED Requirements

### Requirement: 最近開啟的本機專案給 Speclink Herd 讀

Speclink Desktop SHALL 把最近開啟清單裡的本機資料夾寫成 app 設定資料夾裡的 `recent-projects.json`，讓同一台電腦上的 Speclink Herd 列出來。內容是 JSON `{ version: 1, projects: [路徑] }`，順序和清單相同，最近開啟的在前。

- 本機的項目 SHALL 寫它的資料夾；遠端而且綁有本機資料夾的 SHALL 寫那個資料夾；沒有本機資料夾的 SHALL NOT 寫
- 檔案 SHALL NOT 包含連線、帳號、憑證或遠端專案的名稱
- 清單改變時與每次打開 app 時 SHALL 更新；內容沒有改變時 SHALL NOT 重寫
- 這個檔案只是副本：app SHALL NOT 從它讀回清單，寫不進去時 SHALL NOT 影響最近開啟清單，也 SHALL NOT 跳出錯誤

#### Scenario: 開啟專案後

- **WHEN** 使用者在 Speclink Desktop 開啟 `/work/mobile-app`，再開啟 `/work/infra`
- **THEN** 檔案裡依序是 `/work/infra`、`/work/mobile-app`

#### Scenario: 移除一筆

- **WHEN** 使用者自最近開啟移除 `/work/infra`
- **THEN** 檔案裡只剩 `/work/mobile-app`

#### Scenario: 遠端專案

- **WHEN** 最近開啟有兩個遠端專案，一個綁有 `/work/acme-api`，另一個沒有本機資料夾
- **THEN** 檔案裡有 `/work/acme-api`，沒有另一個，也看不出伺服器的位址

#### Scenario: 更新 app 之後第一次打開

- **WHEN** 使用者從沒有這個檔案的版本更新上來並打開 Speclink Desktop
- **THEN** 不必再開啟任何專案，檔案就已經有原本的清單

#### Scenario: 寫不進去

- **WHEN** 設定資料夾不能寫入，使用者開啟 `/work/mobile-app`
- **THEN** 專案照常開啟，最近開啟清單也有它，畫面沒有錯誤
