## MODIFIED Requirements

### Requirement: 審查子代理簡報的查找紀律
<!-- BEFORE: 首輪簡報把回報限制在 400 字以內 -->

技能派出的 Standards 與 Correctness 子代理簡報 SHALL 遵守下列查找紀律：

- 鎖定 patch 在 25 KB 以內時 SHALL 直接貼入簡報；超過時 SHALL 只給檔案路徑與 hunk 的行號範圍。
- 自動產生的檔案（golden snapshot、assets.lock、由 `speclink update` 再生的技能檔）SHALL 只給路徑，並指示子代理對它們最多搜尋一次。
- SHALL 指示子代理不得整份讀取大檔（以行號範圍讀取），不得做沒有指定目標的遞迴搜尋（只搜尋簡報列出的函式名、型別名與檔案）。
- discovery SHALL NOT 設工具呼叫次數上限；validation SHALL 指示工具呼叫上限 5 次。
- 簡報 SHALL NOT 對回報設字數上限；SHALL 指示子代理列出全部發現與沒查完的部分，不重述差異的內容。
- 簡報結尾 SHALL 指示「沒查完就直說，不要猜」；子代理回報未查完的部分 SHALL 原樣列入結果呈現，由使用者決定是否補查。
- finding 指向鎖定 patch 以外的呼叫端時，SHALL 錨定在 patch 內被呼叫的檔案，路徑 SHALL NOT 帶行號（配合 review-station「finding 路徑落在工單範圍內」）。
- 於 quality 時序中，簡報照本條組成，由編排方與驗證站的簡報於同一則訊息派出。

#### Scenario: 小差異直接貼入簡報

- **WHEN** discovery 的鎖定 patch 為 18 KB
- **THEN** 兩軸簡報都直接含該 patch 全文，並列出要查的函式名，不要求子代理自行讀取 patch 檔

#### Scenario: 大差異只給範圍

- **WHEN** discovery 的鎖定 patch 為 60 KB，其中 40 KB 是 golden snapshot
- **THEN** 簡報只給各檔路徑與 hunk 行號範圍，golden snapshot 只給路徑並註明最多搜尋一次

#### Scenario: 複驗輪限五次工具呼叫

- **WHEN** validation 輪派出子代理
- **THEN** 簡報載明工具呼叫上限 5 次與「沒查完就直說，不要猜」

#### Scenario: 未查完的部分照實呈現

- **WHEN** Correctness 子代理回報有兩個呼叫端未查完
- **THEN** 結果呈現原樣列出未查完的兩個呼叫端，不把它們當成已確認無問題

#### Scenario: 回報不設字數上限

- **WHEN** 檢視產生的 speclink-review 技能中，首輪與複驗輪交給子代理的回報規定
- **THEN** 規定不含字數上限，並寫明列出發現與沒查完的部分、不重述差異的內容

