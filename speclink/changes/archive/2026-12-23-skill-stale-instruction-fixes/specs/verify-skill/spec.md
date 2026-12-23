## ADDED Requirements

### Requirement: 驗證報告的總評與擋章規則一致

speclink-verify 技能的報告 SHALL 以最高的嚴重度決定總評，照下表說明下一步。

| 報告中最高的嚴重度 | 總評說的下一步 |
| --- | --- |
| CRITICAL | 封存前必須修正 |
| WARNING | 蓋章前要先修正或接受 |
| 沒有 CRITICAL，也沒有 WARNING | 檢查通過 |

報告有 WARNING 時，總評 SHALL NOT 說變更可以封存。

#### Scenario: 只有 WARNING

- **WHEN** 檢視產生的 speclink-verify 技能中，報告只有 2 個 WARNING 時要用的總評
- **THEN** 總評寫明沒有 CRITICAL、有 2 個 WARNING 要在蓋章前修正或接受；不含「可以封存」的說法

#### Scenario: 有 CRITICAL

- **WHEN** 報告有 1 個 CRITICAL 與 2 個 WARNING
- **THEN** 總評寫明有 1 個 CRITICAL，封存前必須修正
