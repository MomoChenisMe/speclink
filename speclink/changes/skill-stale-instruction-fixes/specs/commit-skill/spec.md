## ADDED Requirements

### Requirement: 先封存子流程遇到未完成任務時的兩條路

speclink-commit 技能的「先封存再一起提交」子流程 SHALL 在封存前問使用者未完成的任務怎麼處理，並照下表執行。

| 使用者的回答 | 技能指示的動作 |
| --- | --- |
| 全部標成完成 | 以 `speclink archive <change> --mark-tasks-complete` 封存 |
| 不標 | 略過封存、只做提交；SHALL NOT 執行 `speclink archive` |

「不標」的選項 SHALL 寫明理由：有未完成的任務時，`speclink archive` 會拒絕封存。任務全部完成時，子流程 SHALL NOT 問這一題。

#### Scenario: 使用者不標未完成的任務

- **WHEN** 變更 demo 有 5 個任務、完成 3 個，使用者選「先封存再一起提交」，並回答不把任務標成完成
- **THEN** 技能指示略過封存並回到提交步驟，提交使用者原本確認過的檔案與訊息；不執行 `speclink archive demo`

#### Scenario: 使用者把任務全部標成完成

- **WHEN** 同一個變更，使用者回答全部標成完成
- **THEN** 技能指示執行 `speclink archive demo --mark-tasks-complete`

#### Scenario: 任務都完成時不問

- **WHEN** 變更的 `completedTasks` 等於 `totalTasks`
- **THEN** 子流程不問這一題，直接進入規格差異的檢查
