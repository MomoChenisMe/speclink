## MODIFIED Requirements

### Requirement: apply-with-worktree 技能的收尾指示
<!-- BEFORE: 提交只照任務紀錄挑檔案，不檢查紀錄是否漏了最後一次勾選之後才改的檔案 -->

生成的技能內文 SHALL 指示執行代理於 apply 本體完成後：於 worktree 內完成該 change 的提交（沿用 commit 技能的歸屬慣例），SHALL NOT 執行合併回主分支，SHALL NOT 移除 worktree。

提交之前，技能內文 SHALL 指示比對 `git status --porcelain` 列出的未提交檔案與 `speclink evidence show <change> --json` 的 `files`，並先刪除 agent 自己留下的暫存檔。下列檔案 SHALL 不列入比對：規格資料夾底下的檔案；`speclink task done` 固定不記錄的檔案，也就是專案根目錄的 `.gitignore`，以及 `.claude/`、`.agents/`、`.cursor/`、`.gemini/`、`.speclink/` 底下的檔案。改名的檔案 SHALL 只比對新路徑。比對後照下列規則做：

1. 有檔案屬於這個變更已完成的任務、卻不在 `files` 內時，SHALL 對一項相關的已完成寫碼任務依序執行 `speclink task undone` 與 `speclink task done`，重讀 `files` 確認補上後才提交。
2. 有第 1 點的檔案、同時又有列入比對、但不屬於這個變更的檔案時，SHALL NOT 重新勾選（`speclink task done` 會把列入比對、還沒記過的檔案全部記下），SHALL 列出不屬於的檔案並停下請使用者決定。
3. 沒有第 1 點的檔案時 SHALL 直接提交；不屬於這個變更的檔案 SHALL 維持不動。

已完成的任務改過 `speclink task done` 不記錄的檔案時，技能內文 SHALL 指示把它們和這個變更的其他檔案一起提交，並在交棒時列給使用者；沒有被已完成任務改過的這類檔案 SHALL 維持不動。

提交之後、交棒之前，技能內文 SHALL 指示把分支 rebase 到主分支最新位置並重設品質關卡的起點：

1. 審查與驗證兩站都沒有工單時才進行（以 `speclink review show`、`speclink verify show` 判斷）；任一站已有工單時 SHALL 略過整步——不在品質迴圈中途 rebase。
2. 合併目標取主 checkout 目前所在的分支；該分支為 speclink/* 或 detached 時 SHALL 略過並說明。
3. 記下合併目標當下的 commit，於 worktree 內 rebase 到該 commit 所在的分支；發生衝突時 SHALL 執行 `git rebase --abort`、回報衝突檔案並略過重設起點（分支未變，原起點仍有效），SHALL NOT 代解衝突。
4. rebase 成功後 SHALL 於 worktree 內執行 `speclink review prepare <change> --base <記下的 commit>`。

交棒 SHALL 以明確文字依變更狀態建議兩條路徑之一，由使用者判斷是否執行品質關卡，且交棒句 SHALL 明列三個入口：review（工藝品質）∥ verify（規格符合度），或 quality（兩站合跑）：

- 沒有未勾的 `[M]` 手動任務：於 worktree 內執行品質關卡，蓋章寫入的 meta 變更 SHALL 提示補提交，再以 worktree-merge 技能收尾。
- 尚有未勾的 `[M]` 手動任務（`speclink instructions apply` 的 `remaining` 減 `codeRemaining` 大於零），或使用者想在蓋章前看到 CI 結果（worktree 分支只在本機、從不 push，CI 看不到它）：先以 worktree-merge 技能收尾，再於主 checkout 執行品質關卡、完成手動任務後封存——合併時基準會承接到主 checkout。

#### Scenario: 內文含停點與正典順序交棒指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「不合併、不移除 worktree」的停點指示，交棒段的品質關卡建議明列 review、verify、quality 三個入口，並依有無未勾手動任務分成「worktree 內執行、蓋章後補提交、再 worktree-merge」與「先 worktree-merge、再於主 checkout 執行」兩條路徑，點名 worktree-merge 技能

#### Scenario: 內文含提交後 rebase 與重設起點指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「兩站皆無工單才 rebase」「rebase 衝突即 abort、略過重設起點、不代解」與「成功後執行 `speclink review prepare <change> --base <記下的 commit>`」的指示

#### Scenario: 交棒提及 CI 看不到 worktree 分支

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 交棒段載明想在蓋章前看到 CI 結果時走「先合併」路徑，理由為 worktree 分支只在本機、從不 push

#### Scenario: 內文含提交前補齊任務紀錄的指示

- **WHEN** 技能再生後讀取 SKILL.md 的提交步驟，規格資料夾在這個 checkout 與不在這個 checkout 兩種情況
- **THEN** 內文含「比對未提交的檔案與紀錄」「以 `speclink task undone` 再 `speclink task done` 補進漏記的檔案、確認後才提交」與「混有不屬於這個變更的檔案時停下請使用者決定」的指示，且位於提交之前

##### Example: 提交前的判定

| `files` 內 | 未提交的檔案 | 其中屬於這個變更 | 做法 |
| --- | --- | --- | --- |
| a.rs、b.rs | a.rs、b.rs | a.rs、b.rs | 直接提交 a.rs、b.rs |
| a.rs、b.rs | a.rs、b.rs、late.rs | a.rs、b.rs、late.rs | 重新勾選一項相關任務，確認 `files` 含 late.rs 後提交三個檔 |
| a.rs、b.rs | a.rs、b.rs、other.rs | a.rs、b.rs | 直接提交 a.rs、b.rs，other.rs 不動 |
| a.rs、b.rs | a.rs、b.rs、late.rs、other.rs | a.rs、b.rs、late.rs | 不重新勾選，列出 other.rs 請使用者決定 |
| a.rs、b.rs | a.rs、b.rs、.gitignore | a.rs、b.rs、.gitignore | .gitignore 不列入比對，不重新勾選；提交三個檔，交棒時列出 .gitignore |

#### Scenario: 不記錄的檔案不擋提交

- **WHEN** 技能再生後讀取 SKILL.md 的提交步驟與交棒段
- **THEN** 內文寫明 `speclink task done` 不記錄的檔案不列入比對、被已完成任務改過的這類檔案一起提交，並在交棒時列給使用者
