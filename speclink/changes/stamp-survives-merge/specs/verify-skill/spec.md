## ADDED Requirements

### Requirement: 驗證的合併複查呼叫

驗證技能 SHALL 支援「合併複查呼叫」：呼叫端明示這是合併複查、給出檔案清單，且第一輪開始時這一站已有章、沒有工單。

這一次呼叫：

- SHALL 照常凍結範圍並派出檢查子代理；簡報與工單的 Scope SHALL 只含清單內的檔，其餘檔 SHALL NOT 列為檢查面。
- 沒有必修項時，SHALL 以「先不蓋章」離場、保留工單並回到呼叫端，SHALL NOT 詢問使用者，SHALL NOT 蓋章。
- 有必修項時，SHALL 照既有的方式停下詢問，但 SHALL NOT 提供帶保留蓋章的選項：章的沿用不接受保留。
- 修正後的續輪 SHALL 只檢查清單內的檔與修正動到的檔。
- 凍結範圍回報需要使用者處理時，SHALL 照既有規則原文回報並停下。

合併複查留下的工單 SHALL NOT 由一般呼叫接續，否則新的章只會涵蓋清單內的檔。這一站已有章、有未結工單、且本機的 git 參照 `refs/speclink/pre-merge/<change名>` 存在時，沒有明示合併複查的呼叫 SHALL 停下，指向 /speclink-worktree-merge。

其他沒有明示合併複查的呼叫，驗證技能的行為 SHALL 不變。工單的格式 SHALL 不變。

#### Scenario: 只檢查指定的檔

- **WHEN** 變更改過 5 個檔，合併複查呼叫的清單只有 `src/app.rs`
- **THEN** 簡報只含 `src/app.rs` 的修改，工單該輪的 Scope 只列 `src/app.rs`

#### Scenario: 乾淨時不詢問也不蓋章

- **WHEN** 合併複查沒有必修項
- **THEN** 工單保留一輪記錄，技能沒有詢問使用者、沒有執行 `speclink verify stamp`，直接回到呼叫端

#### Scenario: 有必修項時沒有帶保留的選項

- **WHEN** 合併複查找到一筆必修項
- **THEN** 技能停下詢問，選項有修正後重跑與停下，沒有帶保留蓋章

#### Scenario: 一般呼叫不接續複查留下的工單

- **WHEN** 合併複查中斷後留下工單，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，沒有新的一輪、沒有新的章

#### Scenario: 一般呼叫不受影響

- **WHEN** 沒有合併複查留下的工單，使用者直接執行 /speclink-verify
- **THEN** 範圍、停頓與蓋章的行為與新增這條需求前相同
