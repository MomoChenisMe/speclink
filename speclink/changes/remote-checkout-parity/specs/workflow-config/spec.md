## ADDED Requirements

### Requirement: 連到遠端時切換 worktree 政策

在連到遠端的 checkout 執行 `speclink workflow-config set worktree <值>` 時，SHALL 依下列順序執行，和本機專案相同：先檢查、再寫入 Server 的設定、最後同步這個 checkout 的技能。

檢查：

- 要把政策從 true 改成 false，而這個 checkout 的 git 名冊裡有分支 `speclink/<變更>` 的 worktree，且該變更在 Server 上還在進行中時，SHALL 拒絕：exit code 1，stdout 是空的，stderr 逐列每個 worktree 的變更名稱、分支與路徑並提示先合併。
- 拒絕時 Server 的設定與這個 checkout 的技能檔 SHALL 不變。
- 其他人的 checkout 上的 worktree 看不到，SHALL NOT 列入。資料夾已經不在、只剩 git 名冊還記著的 worktree 也 SHALL NOT 列入。git 不可用時 SHALL 當成沒有 worktree。

同步：

- 設定寫入成功而且政策的值有改變時，SHALL 同步技能，結果 SHALL 等於在這個 checkout 執行 `speclink update` 對技能檔的結果；stdout SHALL 在寫入的那一行之後多一行同步的結果。
- Server 沒有宣告技能時 SHALL 使用 CLI 內建的範本，並在 stderr 以一行說明：這份範本不跟著 Server 的 worktree 政策，原因是 Server 不提供技能。exit code 是 0。
- 同步失敗時設定已經生效：SHALL 以 exit code 1 結束，stderr 說明設定已寫入，並提示重跑 `speclink update`。
- 修訂版衝突、沒有寫入權限、登入失效或無法連線而沒有寫入時，SHALL NOT 同步，技能檔不變，訊息和加入這條規定之前相同。

帶 `--dry-run` 時 SHALL NOT 檢查、寫入或同步。其他鍵的寫入 SHALL NOT 檢查 worktree，也 SHALL NOT 同步技能。

#### Scenario: 打開政策後出現技能

- **WHEN** Server 宣告技能、設定的 worktree 是 false，checkout 的 `.speclink.yaml` 的 tools 是 claude，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 true；`.claude/skills` 多出 speclink-apply-with-worktree 與 speclink-worktree-merge；stdout 有寫入與同步兩行

#### Scenario: 還有 worktree 開著時不能關

- **WHEN** 政策是 true，checkout 有分支 `speclink/add-auth` 的 worktree，add-auth 在 Server 上還在進行中，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 1；stderr 含 add-auth、`speclink/add-auth` 與 worktree 的路徑；Server 沒有收到寫入設定的請求；技能檔逐位元不變

#### Scenario: 變更已經封存的 worktree 不擋

- **WHEN** 政策是 true，checkout 有分支 `speclink/old` 的 worktree，old 已經封存，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 false；兩支 worktree 技能的資料夾被移除

#### Scenario: 資料夾已經刪掉的 worktree 不擋

- **WHEN** 政策是 true，checkout 的 git 名冊有分支 `speclink/add-auth` 的 worktree 而它的資料夾已經刪掉，add-auth 在 Server 上還在進行中，執行 `speclink workflow-config set worktree false`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 false

#### Scenario: 別人先改了設定

- **WHEN** 讀取設定之後、寫入之前，另一個人改了 Server 的設定，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 1；stderr 請使用者重跑這個指令；這個 checkout 的技能檔逐位元不變

#### Scenario: 同步失敗

- **WHEN** 設定寫入成功，取得技能的請求回 500
- **THEN** exit code 是 1；Server 的設定已經是新的值；stderr 說明設定已寫入，並提示重跑 `speclink update`；技能檔逐位元不變

#### Scenario: Server 沒有宣告技能

- **WHEN** Server 沒有宣告技能、設定的 worktree 是 false，執行 `speclink workflow-config set worktree true`
- **THEN** exit code 是 0；Server 的設定的 worktree 是 true；stderr 有一行說明技能取自 CLI 內建的範本；技能資料夾沒有兩支 worktree 技能

#### Scenario: 改其他的鍵

- **WHEN** checkout 有分支 `speclink/add-auth` 的 worktree，執行 `speclink workflow-config set tdd true`
- **THEN** exit code 是 0，輸出和加入這條規定之前逐位元相同，技能檔不變
