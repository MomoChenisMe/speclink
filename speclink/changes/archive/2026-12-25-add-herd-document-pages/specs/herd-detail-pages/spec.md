## MODIFIED Requirements

### Requirement: 回到原本的地方

整頁詳情的左上角 SHALL 有回去的按鈕，寫出會回到看板、路線圖、手動驗收、「已封存」、「規格」還是「手冊」；上一頁是另一頁詳情時，SHALL 寫出它的名稱；從終端機旁邊打開時，SHALL 寫「終端機」。按下它或按 Esc SHALL 回到進入前的看法，捲動位置與搜尋文字不變；上一頁是另一頁詳情時 SHALL 回到那一份，並 MAY 從頭顯示；從終端機旁邊打開的回到那個 agent 的終端機。中途打開過設定或專案設定時，「變更」「已封存」「規格」「手冊」四頁的搜尋、捲動位置與手冊停在哪一頁 MAY 從頭開始。選單或對話框開著時，Esc SHALL 只關掉它。

#### Scenario: 從路線圖進入

- **WHEN** 使用者從路線圖點 `add-export-queue`，看完按 Esc
- **THEN** 主區是路線圖，捲動位置和離開時相同

#### Scenario: 從相關的討論一路點過去

- **WHEN** 使用者從 `add-export-queue` 點它的來源討論，再按左上角的按鈕
- **THEN** 回到 `add-export-queue` 的詳情，再按一次才回到看板

#### Scenario: 從終端機旁邊打開

- **WHEN** 使用者在 `t17p` 旁邊把 `add-export-queue` 放大成整頁，看完按 Esc
- **THEN** 回到 `t17p` 的終端機，內容接著離開時的地方

#### Scenario: 從規格清單進入

- **WHEN** 使用者在「規格」點 `api-rate-limit`
- **THEN** 左上角的按鈕寫「返回規格」，按下後回到規格的清單
