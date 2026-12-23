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

## MODIFIED Requirements

### Requirement: 提交後回報落地
<!-- BEFORE: 封存子流程執行過就略過，沒有區分子流程有沒有真的封存 -->

commit 技能 SHALL 在 git commit 成功之後、且不在 worktree 的變更分支上時，指示執行 speclink change landed <change-name> 回報落地（以提交後的 HEAD）。技能 SHALL 指示先以 git 取得提交後的 HEAD，並以 --commit 明確帶上：技能的動詞可能在沒有 checkout 的宿主那一端執行，那裡讀不到 HEAD。在 worktree 的變更分支上提交時 SHALL NOT 回報：落地由合併的技能回報。封存子流程已經封存這個變更時 SHALL NOT 回報：落地回報需要作用中的變更，這時執行只會得到找不到變更的錯誤。封存子流程略過了封存時，變更仍在進行中，SHALL 照常回報。回報被拒絕時（例如連到沒有這個端點的 Server），技能 SHALL 指示把訊息告訴使用者並繼續，SHALL NOT 取消或重做已完成的提交。提交失敗或被使用者取消時 SHALL NOT 回報。規格資料夾在 checkout 裡時，回報會寫進這個變更的資料檔；技能 SHALL 指出該檔在這一步之後有改動、留給這個變更的下一次提交。

#### Scenario: 一般提交後回報

- **WHEN** 檢視產生的 commit 技能中 git commit 成功之後的步驟
- **THEN** 有一步執行 speclink change landed <change-name>，並以 --commit 帶上提交後的 HEAD

#### Scenario: worktree 分支上不回報

- **WHEN** 檢視同一段步驟的條件
- **THEN** 它寫明在 worktree 的變更分支上提交時略過這一步，並指出由合併的技能回報

#### Scenario: 已封存時不回報

- **WHEN** 檢視同一段步驟的條件
- **THEN** 它寫明封存真的執行過才略過這一步；子流程略過封存時照常回報

#### Scenario: 回報被拒絕時繼續

- **WHEN** 檢視回報那一步的失敗處理
- **THEN** 它指示把訊息告訴使用者並繼續，沒有指示還原提交

#### Scenario: 本機專案指出資料檔的改動

- **WHEN** 分別檢視為「規格資料夾在 checkout 裡」與「不在 checkout 裡」產生的 commit 技能
- **THEN** 前者寫明變更的資料檔在回報之後有改動、留給下一次提交；後者沒有這段說明
