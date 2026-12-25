## MODIFIED Requirements

### Requirement: 沒有 Speclink 的專案可以先只開 agent
<!-- BEFORE: 沒有提到從終端機卡返回時停在哪一頁 -->

專案沒有 Speclink 時，專案頁 SHALL 有「Agent」與「Speclink」兩頁，使用者可以隨時來回。「Agent」旁邊 SHALL 寫出有幾個 agent 與終端機；「Speclink」旁邊 SHALL 標「還沒啟用」。第一次打開 SHALL 停在「Speclink」；使用者選「先不用，只開 agent」後，之後 SHALL 停在「Agent」。從終端機卡按「Agent」返回時一律 SHALL 停在「Agent」，即使是第一次打開。

使用者啟用之前，Speclink Herd SHALL NOT 在專案裡建立或修改任何檔案。

已經有 Speclink 的專案 SHALL NOT 顯示「Speclink」這一頁；剛在這一頁啟用、還沒選從哪裡開始時除外。

#### Scenario: 先只開 agent

- **WHEN** 使用者加入沒有 Speclink 的 `docs-site`，選「先不用，只開 agent」，再按右上角的「開 Claude Code」
- **THEN** agent 正常工作，`docs-site` 的 `git status` 沒有因為 Speclink Herd 多出任何檔案

#### Scenario: 之後再回來

- **WHEN** 使用者一週後打開 `docs-site` 的專案頁
- **THEN** 停在「Agent」，按「Speclink」仍然可以啟用

#### Scenario: 從終端機返回

- **WHEN** 使用者還沒打開過 `docs-site` 的專案頁，直接從左欄進入它的 `t1b8`，再按左上角的「Agent」
- **THEN** 停在「Agent」，按「Speclink」仍然可以啟用
