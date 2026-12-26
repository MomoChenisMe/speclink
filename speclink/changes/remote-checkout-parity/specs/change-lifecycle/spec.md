## ADDED Requirements

### Requirement: 連到遠端的 checkout 在 worktree 內拒絕封存

在連到遠端的 checkout 執行 `speclink archive` 時，SHALL 先用「封存的 linked worktree 環境守門」的同一組條件判斷目前的 checkout：`.git` 是檔案，而且目前的分支有 `speclink/` 前綴。條件成立時 SHALL 拒絕封存。

- 拒絕時 exit code SHALL 是 1，stdout SHALL 是空的。stderr SHALL 說明三件事：封存不得在 worktree 裡執行、目前的分支名稱與它的程式碼還沒有回到主分支、先用 worktree-merge 合併再到主 checkout 封存。
- 拒絕時 SHALL NOT 送出封存請求。Server 上的變更、任務清單與正式規格 SHALL 維持不變，帶 `--mark-tasks-complete` 時也一樣。
- `.git` 是資料夾、分支沒有 `speclink/` 前綴、分支是空的、或 git 不可用時，SHALL 照常封存。
- 沒有 checkout 的呼叫端（`host.dispatch`、`host.handleRequest` 與 Speclink Desktop）SHALL NOT 受這條規定影響。

#### Scenario: 在 worktree 裡封存遠端的變更

- **WHEN** 連到遠端的專案有一個分支 `speclink/demo` 的 worktree，在 worktree 裡執行 `speclink archive demo`
- **THEN** exit code 是 1；stdout 是空的；stderr 含 `speclink/demo` 與 `speclink-worktree-merge`；Server 沒有收到封存請求，demo 仍在進行中的清單裡

#### Scenario: 帶 --mark-tasks-complete 也沒有寫入

- **WHEN** 同一個 worktree 裡對有未勾任務的 demo 執行 `speclink archive demo --mark-tasks-complete`
- **THEN** exit code 是 1；Server 上 demo 的任務清單逐位元不變

#### Scenario: 主 checkout 照常封存

- **WHEN** 在同一個專案的主 checkout（`.git` 是資料夾）執行 `speclink archive demo`，任務全部完成
- **THEN** exit code 是 0，demo 在 Server 的封存區

#### Scenario: 其他分支的 worktree 照常封存

- **WHEN** 在分支 `feature/anything` 的 worktree 裡執行 `speclink archive demo`，任務全部完成
- **THEN** exit code 是 0，demo 在 Server 的封存區

### Requirement: 遠端封存可以省略變更名稱

在連到遠端的 checkout 執行沒有寫名稱的 `speclink archive` 時，SHALL 依 Server 上進行中的變更決定，結果和本機專案執行同一個指令相同：

| 進行中的變更 | 結果 |
| --- | --- |
| 沒有 | exit code 1，stderr 說明沒有進行中的變更，stdout 是空的 |
| 正好一個 | 封存它，和寫了名稱相同 |
| 兩個以上 | exit code 1，stderr 列出全部名稱並請使用者指定，stdout 是空的 |

- 沒有封存任何變更的兩種結果 SHALL NOT 送出封存請求。
- 帶 `--all` 或兩個以上的名稱時 SHALL 維持拒絕：exit code 1，stderr 說明遠端一次封存一個。
- 其他旗標（`--skip-specs`、`--no-validate`、`--mark-tasks-complete`、`--carry-review`、`--carry-verify`）SHALL 照常套用到選中的變更。

#### Scenario: 只有一個變更

- **WHEN** Server 上只有 demo 一個進行中的變更，任務全部完成，執行 `speclink archive`
- **THEN** exit code 是 0；stdout 和 `speclink archive demo` 相同；demo 在 Server 的封存區

#### Scenario: 有兩個變更

- **WHEN** Server 上有 a 與 b 兩個進行中的變更，b 是最近修改的，執行 `speclink archive`
- **THEN** exit code 是 1；stderr 先列 b 再列 a；Server 沒有收到封存請求

#### Scenario: 沒有變更

- **WHEN** Server 上沒有進行中的變更，執行 `speclink archive`
- **THEN** exit code 是 1；stderr 和本機專案沒有變更時相同；Server 沒有收到封存請求
