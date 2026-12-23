## MODIFIED Requirements

### Requirement: apply 技能的手動任務處理
<!-- BEFORE: [M] 任務一律不由 agent 代勾，使用者明說也一樣；收尾檢查以 state 為 all_done 當完成條件，state 把 [M] 任務也算進去 -->

apply 技能文字 SHALL 指示:`[M]` 任務由使用者親自執行,不限於測試,agent SHALL NOT 自行判斷它已完成而勾選。使用者明白要求代勾,或說某一項 `[M]` 任務已經做完時,agent SHALL 以 `speclink task done` 勾選使用者所指的項目,SHALL NOT 勾選其他 `[M]` 任務;看不出所指的是哪一項時 SHALL 先問清楚。寫碼任務全數完成時 SHALL 回報 apply 完成、向使用者點名尚餘的 `[M]` 任務,並說明做完後告訴 agent 即可代勾。技能文字 SHALL 另含前置手動任務的處理指示:某寫碼任務依賴未勾的 `[M]` 任務時(如外部服務帳號尚未建立),agent SHALL 停下並請使用者先完成該手動任務,使用者回覆做完之前 SHALL NOT 勾選、SHALL NOT 繞過;使用者回覆做完後 SHALL 勾選該任務並接著做寫碼任務。技能模板 SHALL 於 claude 與 codex 兩工具正典化生成,golden 對照涵蓋。

收尾檢查 SHALL 以寫碼任務的剩餘數判定實作完成：`speclink instructions apply --json` 的 `progress.codeRemaining` 為 0 即完成，大於 0 就繼續做剩下的寫碼任務。技能 SHALL NOT 以 `state` 為 `all_done` 當作完成條件，並 SHALL 說明還有 `[M]` 任務未勾時 `state` 會停在 `ready`。

#### Scenario: 寫碼任務完成即回報

- **WHEN** apply 進行至寫碼任務全數勾選、僅餘一個 `[M]` 任務未勾
- **THEN** 技能回報實作完成,點名該手動任務留待使用者執行,說明做完後告訴 agent 即可代勾;使用者沒說之前該任務維持未勾

#### Scenario: 前置手動任務擋住寫碼任務

- **WHEN** apply 進行至某寫碼任務,其實作依賴一個未勾的 `[M]` 任務
- **THEN** 技能指示停下並請使用者先完成該手動任務,使用者回覆做完之前不勾選、不繞過

#### Scenario: 使用者說做完後代為勾選

- **WHEN** 變更有兩項未勾的 `[M]` 任務，使用者說其中一項已經做完，或要求 agent 代勾那一項
- **THEN** 技能指示以 `speclink task done` 勾選那一項，另一項維持未勾

#### Scenario: 看不出所指的手動任務時先問

- **WHEN** 變更有兩項未勾的 `[M]` 任務，使用者只說「做好了」，從對話看不出是哪一項
- **THEN** 技能指示先問清楚是哪一項，得到答案之前兩項都維持未勾

#### Scenario: 技能模板生成

- **WHEN** 執行 speclink update
- **THEN** claude 與 codex 的 apply 技能檔含手動任務處理原則(含前置擋路即停),與 golden 對照一致

#### Scenario: 只剩手動任務時收尾檢查通過

- **WHEN** 檢視產生的 speclink-apply 與 speclink-apply-with-worktree 技能的收尾檢查步驟
- **THEN** 步驟以 `progress.codeRemaining` 為 0 判定完成，並寫明未勾的 `[M]` 任務留給使用者；步驟不要求 `state` 是 `all_done`

##### Example: 收尾檢查的判定

| 任務總數 | 已完成 | 未勾的 `[M]` | `state` | `progress.codeRemaining` | 判定 |
| --- | --- | --- | --- | --- | --- |
| 5 | 4 | 1 | `ready` | 0 | 實作完成，點名剩下的手動任務 |
| 5 | 3 | 1 | `ready` | 1 | 未完成，繼續做寫碼任務 |
| 5 | 5 | 0 | `all_done` | 0 | 實作完成 |

