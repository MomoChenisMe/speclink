## MODIFIED Requirements

### Requirement: 每個專案只有一個選單

專案標題列 SHALL 只有一個選單，由「＋」旁的小箭頭打開。所有和專案有關的動作 SHALL 都在這個選單裡，包含開 agent 與終端機、關閉做完的 agent、重新打開剛關掉的、「專案設定」、「在 Finder 打開」與「移出清單」。哪些專案有「專案設定」見 `herd-project-settings`。

#### Scenario: 打開選單

- **WHEN** 使用者按 `acme-web` 的小箭頭，它的規格在本機，有兩個做完的 agent
- **THEN** 選單列出可以開的 agent、「終端機」、「關閉做完的 agent」與數量 2、「專案設定」、「在 Finder 打開」與「移出清單」，標題列沒有其他選單按鈕

#### Scenario: 專案的資料夾不見了

- **WHEN** `acme-web` 標示為「找不到資料夾」，使用者打開它的選單
- **THEN** 開 agent、「終端機」與「在 Finder 打開」不能按，「移出清單」可以按
