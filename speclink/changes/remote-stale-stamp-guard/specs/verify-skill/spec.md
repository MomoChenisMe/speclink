## MODIFIED Requirements

### Requirement: 驗證的合併複查呼叫

<!-- BEFORE: 遠端專案的渲染原本不含這一段，理由是那裡的合併不核對章；現在兩種專案的合併都核對章。 -->

驗證技能 SHALL 支援「合併複查呼叫」：呼叫端明示這是合併複查、給出檔案清單，且第一輪開始時這一站已有章、沒有工單。規格資料夾在不在這個 checkout 都一樣。

這一次呼叫：

- SHALL 照常凍結範圍並派出檢查子代理；簡報與工單的 Scope SHALL 只含清單內的檔，其餘檔 SHALL NOT 列為檢查面。
- 清單內已不在 worktree 的檔，在凍結的修改裡看不到內容：簡報 SHALL 寫明它在合併時被移除，並要求檢查是否還有東西用到它。
- 沒有必修項時，SHALL 以「先不蓋章」離場、保留工單並回到呼叫端，SHALL NOT 詢問使用者，SHALL NOT 蓋章。
- 有必修項時，SHALL 照既有的方式停下詢問，但 SHALL NOT 提供帶保留蓋章的選項：章的沿用不接受保留。
- 修正後的續輪 SHALL 只檢查清單內的檔與修正動到的檔。
- 凍結範圍回報需要使用者處理，而原因只有「另一個未封存的變更也改過同一個檔」時，SHALL 選取候選修改的全部片段後繼續，SHALL NOT 停下：起點已移到合併前 HEAD，候選只含這個變更自己的修改。有其他原因時，SHALL 照既有規則原文回報並停下。

合併複查留下的工單 SHALL NOT 由一般呼叫接續，否則新的章只會涵蓋清單內的檔。本機的 git 參照 `refs/speclink/recheck/<change名>` 存在，而且兩站之中任一站已有章、又有未結工單時，沒有明示合併複查的呼叫 SHALL 停下，指向 /speclink-worktree-merge。只有另一站有這種工單時也 SHALL 停下：這一站照常記下的工單會被合併技能當成複查留下的而放棄。這個參照存在而兩站都沒有工單時，那次複查已經結束：沒有明示合併複查的呼叫 SHALL 刪除參照後照常執行。

規格資料夾不在這個 checkout 時，看不出未結工單底下有沒有章：參照存在，而且兩站之中任一站有未結工單時，沒有明示合併複查的呼叫 SHALL 停下，不分那一站有沒有章。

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

#### Scenario: 只有另一站留下複查的工單

- **WHEN** 兩站都有章，合併複查只寫完審查的工單就中斷，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，這一站沒有新的工單

#### Scenario: 清單內有合併時移除的檔

- **WHEN** 合併複查的清單含 `old.rs`，而它已不在 worktree
- **THEN** 簡報寫明 `old.rs` 在合併時被移除，並要求檢查是否還有東西用到它

#### Scenario: 另一個未封存的變更也改過同一個檔

- **WHEN** 主分支上未封存的變更 `other` 也改過 `src/app.rs`，合併複查的清單是 `src/app.rs`，凍結範圍回報的原因只有這一項
- **THEN** 技能選取候選修改的全部片段後照常派出檢查，沒有停下詢問

#### Scenario: 一般檢查的工單照常接續

- **WHEN** 合併複查因必修項停下、工單已放棄，使用者改跑一般的 /speclink-verify，第一輪留下必修項後關掉對話，再次執行 /speclink-verify
- **THEN** 技能接續那張工單，沒有要求改跑 /speclink-worktree-merge，工單沒有被放棄

#### Scenario: 一般呼叫不受影響

- **WHEN** 沒有合併複查留下的工單，使用者直接執行 /speclink-verify
- **THEN** 範圍、停頓與蓋章的行為與新增這條需求前相同

#### Scenario: 遠端專案的一般呼叫不接續複查留下的工單

- **WHEN** 規格在 Server，合併複查中斷後 review 站留下一張工單，本機的參照還在，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，沒有讀取變更的資料檔，這一站沒有新的工單
