## ADDED Requirements

### Requirement: apply 開工前核對 delta 規格與正式規格

apply 技能（與它共用本體的 apply-with-worktree 亦同）SHALL 在開始第一個任務之前，核對變更的 delta 規格和現在的正式規格是否一致。

核對分兩步：先執行 speclink validate <change>；通過後，逐條看 MODIFIED 的需求在正式規格裡的 `@trace` 註記。`updated` 的日期等於或晚於變更的 `created` 時，SHALL 讀那條需求的正式內文並和 delta 比對；沒有 `@trace` 註記的需求、以及沒有 `created` 的變更，SHALL 一律比對。

結果依下表處理：

| 情況 | 行為 |
| --- | --- |
| 變更沒有 delta 規格 | 略過，不輸出訊息 |
| validate 通過，且比對後沒有遺漏 | 繼續，不輸出訊息 |
| validate 報 MODIFIED 漏掉正式規格的情境 | 把情境原文補進 delta，寫回後用一行報告補了哪幾條 |
| 正式規格多出的內容，delta 沒有寫到，也不和這次的修改矛盾 | 把內容補進 delta，寫回後用一行報告 |
| 正式規格多出的內容和這次的修改矛盾 | 列出兩邊的寫法，問使用者以哪一邊為準 |
| validate 報修改、移除或改名的目標不存在，或要新增的名稱已經存在 | 顯示錯誤原文，讓使用者選擇先走 ingest 更新，或停止 |
| 補寫之後 validate 仍然失敗 | 顯示錯誤原文並停止，不開始任何任務 |

- 補寫 SHALL 走技能既有的寫回方式，SHALL NOT 改動正式規格。
- 每次補寫之後，SHALL 從 speclink validate 重新核對一次；validate 通過而且沒有遺漏，才開始第一個任務。
- 規格資料夾在 checkout 裡而且在 worktree 內執行時，正式規格 SHALL 讀主 checkout 的那一份，因為 worktree 自己的那一份停在建立它的時候；那一份已經沒有這條需求時，視同目標不存在。
- 規格由 Server 持有時 SHALL 用同一組動詞，行為相同。

#### Scenario: 前一刀封存後多了一句

- **GIVEN** 變更 bb 在 2026-12-23 建立，MODIFIED 需求「匯出格式」；變更 aa 在 2026-12-24 封存，讓正式規格的「匯出格式」多了一句「檔名 SHALL 含日期」
- **WHEN** 使用者對 bb 執行 apply，bb 的 delta 沒有這一句，也沒有修改檔名的行為
- **THEN** 技能把這一句補進 bb 的 delta，報告補了「匯出格式」一條，再開始第一個任務

#### Scenario: 同時漏掉情境與內文

- **GIVEN** 別的變更封存後，正式規格的「匯出格式」多了一個情境「沒有資料時」，內文也多了一句「檔名 SHALL 含日期」
- **WHEN** speclink validate bb 報漏掉情境「沒有資料時」
- **THEN** 技能補進那個情境，再執行一次 speclink validate，通過後比對內文並補進那一句，最後才開始第一個任務

#### Scenario: 沿用舊的 worktree

- **WHEN** bb 的 worktree 建立之後，主分支封存了改過「匯出格式」的變更 aa，使用者再次以 apply-with-worktree 接續 bb
- **THEN** 技能讀主 checkout 的「匯出格式」來比對，把 aa 多寫的那一句補進 bb 的 delta

#### Scenario: 兩邊矛盾時詢問

- **WHEN** 正式規格現在寫「檔名 SHALL 含日期」，bb 的 delta 寫「檔名 SHALL NOT 含日期」
- **THEN** 技能列出兩邊的寫法並詢問以哪一邊為準；使用者回答之前不開始任何任務

#### Scenario: 目標需求已經不存在

- **WHEN** speclink validate bb 報 `target requirement no longer exists in the canonical spec`
- **THEN** 技能顯示錯誤原文，提供先走 ingest 更新與停止兩個選項，不自行改寫需求名稱

#### Scenario: 沒有過期時不打擾

- **WHEN** validate 通過，delta 裡每一條 MODIFIED 需求的 `updated` 都早於變更的 `created`
- **THEN** 技能不輸出任何訊息，直接繼續

#### Scenario: 不改規格的變更略過

- **WHEN** 變更的 schema 是 no-spec-change
- **THEN** 技能略過核對，不輸出訊息
