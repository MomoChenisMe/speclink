## ADDED Requirements

### Requirement: 基準盤點的需求照規格的寫法撰寫

渲染產出的 speclink-baseline 技能檔 SHALL 在撰寫規格的規則裡加上三條寫法：

- 一條需求只講一件事：盤點到的每個行為各寫一條，不把同一個區域的多個行為併成一條。
- 第一句用短句講行為。
- 三個以上的條件、情況或例外用清單一行一個；隨情況而不同的值用表格。

技能檔 SHALL 另外寫明：

- 精確的名稱（指令、旗標、欄位名、數值）照樣寫；既有的「只寫行為，不寫實作細節」規則不變。
- 基準盤點只記錄現況，需求內文 SHALL NOT 寫修訂歷史。
- 專案的 `rules.specs` 照舊逐條遵守；`rules.specs` 與這三條寫法都要滿足。

這三條是寫法的指引：技能最後的 strict validation 檢查的是結構，SHALL NOT 因為寫法而新增或改變任何檢查。技能檔的文字 SHALL NOT 隨 `locale` 或 `specLocale` 是 `tw`、`ja`、`en`、`auto` 或未設定而改變；規格的散文語言照舊由 `specLocale` 決定。此為刻意變更：撰寫規則多三條與三句說明；技能其餘內容維持既有位元級輸出。

#### Scenario: 技能檔的撰寫規則含三條寫法

- **WHEN** 渲染 claude 與 codex 工具的 speclink-baseline 技能檔，檢視撰寫規格的規則
- **THEN** 規則含一條需求只講一件事、第一句用短句講行為、條件用清單而對照用表格三條，並寫明精確的名稱照樣寫、需求內文不寫修訂歷史；既有的規則（每條需求要有依據、只寫行為、四個井號的情境、遵守每一條 rules.specs）都還在

#### Scenario: 規則與語言設定無關

- **WHEN** 專案的 `specLocale` 分別為 null、auto、tw，渲染 speclink-baseline 技能檔
- **THEN** 三次渲染的撰寫規則逐字相同

#### Scenario: 驗證不檢查寫法

- **WHEN** 檢視技能檔最後的驗證步驟
- **THEN** 步驟照舊執行 strict validation 並修正結構問題，沒有新增針對需求長度、句數、清單或表格的檢查
