## ADDED Requirements

### Requirement: 分叉執行的技能把選擇交回主對話

以分叉執行、又有步驟要使用者選擇的技能，SHALL 在分叉裡只回報選項，由主對話問使用者。分叉拿不到詢問使用者的工具，而且回覆之後就結束。

這條規則 SHALL 寫在 Claude 版技能檔的 fork 前言，並 SHALL 寫明它取代技能內文的提問步驟，包含改用純文字詢問並等待回覆的退路。前言 SHALL 規定：

- 分叉裡 SHALL NOT 問使用者，也 SHALL NOT 等待回覆。
- 報告結尾 SHALL 有 `**Decision for the user**` 段，列出該步驟的選項，建議的排第一；步驟有給指令時 SHALL 附上完整指令。
- 該段 SHALL 寫明由主對話問使用者，使用者選擇之前不執行任何一個選項。

| 技能 | 以分叉執行 | 有提問的步驟 | Claude 版帶這條規則 |
| --- | --- | --- | --- |
| drift | 是 | 是 | 是 |
| analyze | 是 | 是 | 是 |
| lookup | 是 | 否 | 否 |
| trace | 是 | 否 | 否 |

其他工具與自訂描述子的技能檔 SHALL NOT 含這條規則；它們在自己的對話裡執行，照技能內文提問。

此為刻意變更：Claude 版 drift 與 analyze 的 fork 前言多出這條規則。非 Claude 版的 drift 技能檔除版號行外維持既有位元級輸出。

#### Scenario: Claude 版的 drift 在報告結尾列出選項

- **WHEN** 使用者在 Claude Code 對停了一陣子的變更 add-auth 執行 drift 技能，漂移程度是 medium
- **THEN** 分叉的報告以 `**Decision for the user**` 段結尾，第一個選項是更新計畫並附 `/speclink-ingest add-auth`，其後是直接開工並附 `/speclink-apply add-auth`、先暫停；分叉沒有提問，也沒有執行任何一個選項

#### Scenario: Claude 版的 analyze 有嚴重發現

- **WHEN** 使用者在 Claude Code 執行 analyze 技能，報告有 CRITICAL 發現
- **THEN** 報告以 `**Decision for the user**` 段結尾，列出先修正與直接實作兩個方向，寫明由主對話問使用者

#### Scenario: 沒有要選的步驟

- **WHEN** 使用者在 Claude Code 執行 analyze 技能，報告沒有任何發現
- **THEN** 報告沒有 `**Decision for the user**` 段，只給出下一步的建議

#### Scenario: 其他工具照內文提問

- **WHEN** 檢視為 codex、copilot、pi、cursor 與自訂描述子產生的 drift 技能檔
- **THEN** 技能檔不含 `**Decision for the user**`，提問的步驟與純文字退路維持不變

#### Scenario: 新增的分叉技能漏掉規則

- **WHEN** 新增一份以分叉執行、原稿含 AskUserQuestion 的技能，Claude 版技能檔沒有這條規則，再執行 `cargo test -p speclink-core --test it`
- **THEN** 測試失敗，訊息指名該技能
