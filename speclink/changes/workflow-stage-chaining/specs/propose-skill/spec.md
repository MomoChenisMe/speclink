## ADDED Requirements

### Requirement: 提案寫完後問一次要不要提交文件

提案全部寫完後，技能 SHALL 只問一次要不要提交這次產生的文件，不逐案詢問。

- 時機：收尾摘要與執行順序的盤點之後。
- 詢問之前 SHALL 先以可見文字輸出檔案清單與提交訊息。清單只含這次寫完的變更文件與來源討論記錄；沒寫完的變更與其他未提交的檔案 SHALL NOT 列入提交。
- 主旨 SHALL 照專案寫明的提交規範；沒有規範時，一個變更用 `speclink(<change-name>): <summary>`，多個變更用 `speclink(<討論的名稱>): <summary>`。
- 使用者同意後 SHALL 逐檔加入暫存區並提交；SHALL NOT 推送，SHALL NOT 執行 `speclink change landed`。
- 規格不在這個 checkout，或工作區沒有 git 時，SHALL NOT 詢問。
- 提交失敗時 SHALL 原文回報，文件保留在工作區。
- 技能 SHALL NOT 因此詢問是否開始實作。

#### Scenario: 四個提案只問一次

- **WHEN** 技能在一次執行中寫完四個變更，規格在這個 checkout
- **THEN** 技能列出四個變更的文件與討論記錄、以及提交訊息，然後問一次要不要提交；使用者同意後產生一個提交，不推送

#### Scenario: 不相干的檔案不列入

- **WHEN** 工作區另有一份別的討論記錄尚未提交
- **THEN** 清單把它標為不列入，提交不含該檔案

#### Scenario: 遠端專案不詢問

- **WHEN** 規格由 Server 持有，技能寫完提案
- **THEN** 技能不問提交文件，直接給出下一步建議

#### Scenario: 使用者選擇先不提交

- **WHEN** 使用者選擇先不提交
- **THEN** 文件留在工作區未提交，技能給出下一步建議後結束
