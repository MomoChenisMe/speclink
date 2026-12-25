## MODIFIED Requirements

### Requirement: 詳情的內容照 Desktop
<!-- BEFORE: 已經封存時只提供回到看板的按鈕，沒有打開封存那一份的 -->

整頁詳情的文件清單、內容、狀態與本頁目錄 SHALL 和 Speclink Desktop 的詳情頁相同。檔案改變時內容 SHALL 在 2 秒內更新，捲動位置不變。

#### Scenario: 對照 Desktop

- **WHEN** 使用者在兩個 app 打開同一個變更的任務
- **THEN** 群組、任務、數字與手動任務的提示都相同

#### Scenario: 變更在這段期間封存了

- **WHEN** 詳情開著時，agent 把這個變更封存了
- **THEN** 畫面說明它已經封存，並提供回到看板的按鈕，與打開已封存那一份的按鈕；從路線圖打開的則回到路線圖

#### Scenario: 文件還沒寫

- **WHEN** 變更還沒有設計文件，使用者點「設計」
- **THEN** 內容說明這個變更沒有設計文件
