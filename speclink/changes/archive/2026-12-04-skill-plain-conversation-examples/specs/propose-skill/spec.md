## ADDED Requirements

### Requirement: 收尾摘要回報變更內容

渲染產出的 speclink-propose 技能檔 SHALL 規定：結束工作流的摘要除了既有的項目（變更名稱與位置、選用的 schema、建立的文件清單、驗證結果），再回報下列四項。對話用語是 plain 或 technical 都 SHALL 回報；差別只在說法。

| 項目 | 內容 | 資料來源 | 沒有內容時 |
| ---- | ---- | -------- | ---------- |
| 會改變的行為 | 使用者或呼叫者會看到的不同，一項一行 | 規格差異的每一條新增、修改、移除、改名的需求 | schema 為 no-spec-change 時寫明「不改變任何已承諾的行為」 |
| 不做什麼 | 這個變更明確排除的範圍 | 設計文件的 Non-Goals；沒有設計文件時取提案的 Non-Goals | 寫明沒有列出排除的範圍 |
| 沒決定的問題 | 題數；三題以內逐題列出 | 設計文件的 Open Questions | 寫明沒有未決的問題 |
| 要人親手做的事 | 每一項帶 `[M]` 標記的任務在做什麼 | 任務清單 | 寫明沒有要親手做的事 |

- 四項的資料 SHALL 取自技能在同一次執行裡已經寫入、並以 speclink artifact cat 讀回的文件，SHALL NOT 另外憑記憶重述。讀回之後又寫回的文件 SHALL 以最後一次寫回的全文為準。
- 「會改變的行為」在 plain 時 SHALL 用一句話講行為，SHALL NOT 只列需求名稱；technical 時可以列需求名稱與所屬的規格。
- 摘要 SHALL 仍在工作流結束時輸出一次；技能 SHALL NOT 因為這四項而多問使用者問題，也 SHALL NOT 自動開始實作。
- 技能檔的文字 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變；摘要本身用對話的語言。
- 此為刻意變更：摘要多四項；技能其餘步驟維持既有位元級輸出。

#### Scenario: 技能檔的摘要步驟列出四項

- **WHEN** 渲染 claude 與 codex 工具的 speclink-propose 技能檔，檢視結束工作流的步驟
- **THEN** 摘要的項目含既有四項與新增四項：會改變的行為、不做什麼、沒決定的問題、要人親手做的事；每一項寫明資料來源與沒有內容時的說法；步驟寫明 plain 與 technical 都回報

#### Scenario: no-spec-change 的變更

- **WHEN** 檢視同一步驟對 schema 為 no-spec-change 的規定
- **THEN** 「會改變的行為」一項寫明不改變任何已承諾的行為，其餘三項照常回報

#### Scenario: 摘要不多問也不開始實作

- **WHEN** 檢視同一步驟的結尾
- **THEN** 步驟照舊規定工作流到此結束、不呼叫 apply、不詢問是否開始實作
