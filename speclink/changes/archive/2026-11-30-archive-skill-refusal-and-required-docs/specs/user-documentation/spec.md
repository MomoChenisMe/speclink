## ADDED Requirements

### Requirement: 動詞參考文件說明 status 的必要標示

動詞參考文件（中英兩版）的 `status` 一節與單筆變更回應的欄位表 SHALL 列出文件項目的 `required`，並 SHALL 寫明：它是布林值；文件在 `applyRequires` 裡或是其中某一份的前置時為 `true`；它只由流程定義決定、不隨文件是否已寫而改變；內建的兩個流程裡 design 是 `false`；舊版 Server 不回報時這個鍵不出現。文件裡 `status --json` 的範例 SHALL 與實際輸出一致，含 `required` 與鍵的順序。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 讀者照文件判斷文件是否必要

- **WHEN** 讀者查動詞參考文件，要知道一個變更沒有寫 design 能不能封存
- **THEN** 文件說明 design 的 `required` 是 `false`，並說明 `required` 的算法

#### Scenario: 範例與實際輸出一致

- **WHEN** 比對動詞參考文件（中英兩版）的 `status --json` 範例與實際輸出
- **THEN** 範例的每份文件都有 `required`，鍵的順序與實際輸出相同

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過
