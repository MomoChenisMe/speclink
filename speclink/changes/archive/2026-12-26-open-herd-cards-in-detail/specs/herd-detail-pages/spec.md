## MODIFIED Requirements

### Requirement: 從看板與路線圖打開整頁詳情

<!-- BEFORE: 只有沒有 agent 在做的才打開整頁詳情；有 agent 的進入終端機，要從「⋯」選「看整頁詳情」 -->

點看板的變更卡片或路線圖的變更，主區 SHALL 顯示那個變更的整頁詳情。點討論卡或路線圖上討論的名稱，SHALL 顯示那場討論的整頁詳情。有沒有 agent 在做 SHALL NOT 影響打開的是哪一頁。

有 agent 在做的，整頁詳情 SHALL 有每個 agent 的按鈕，按下後進入它的終端機。

#### Scenario: 看還沒開工的變更

- **WHEN** 使用者點提案中的 `add-export-queue`
- **THEN** 主區是它的整頁詳情，先顯示提案

#### Scenario: 有人在做的

- **WHEN** `bulk-export` 有 `t17p` 在做，使用者點它的卡片，再按詳情裡的 `t17p`
- **THEN** 主區先是 `bulk-export` 的整頁詳情，`t17p` 繼續工作；按下後主區換成 `t17p` 的終端機
