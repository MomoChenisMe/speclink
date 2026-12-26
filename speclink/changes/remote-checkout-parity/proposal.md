## Why

規格放在 Server 時，工程師在自己的 checkout 裡用同一個 `speclink` 指令，結果卻和本機專案不同。五個地方落後本機：

- 開始實作前的檢查不見了：提案列出的檔案已經不存在，本機會先說，遠端什麼都不說。
- 在 worktree 裡可以封存：程式碼還沒有合併回主分支，變更就已經在 Server 上結案。
- 只有一個進行中的變更時，本機的 `speclink archive` 可以不寫名字，遠端會拒絕。
- `speclink list` 固定依名稱排序，`--sort modified` 與 `--sort created` 沒有作用，也沒有提示。
- `speclink workflow-config set worktree` 只改 Server 上的設定：這個 checkout 的技能檔不會跟著增減，還有 worktree 開著時也能關掉政策，合併用的技能因此先消失。

正式規格 verb-contract 的「模式分岔的單點宣告」與「動詞人眼輸出的兩模式同形」把兩種模式的差異限制在一張清單裡，這五項都不在清單上。

目標使用者是用 AI 工具開發、規格放在 Server 的團隊裡，手上有 checkout 的人。情境是實作階段（speclink-apply、speclink-apply-with-worktree）與封存階段（speclink-archive）。

掃描到的相關規格另有 `worktree-overlay`（遠端的 `list` 不出現 worktree 標示）與 `context-projection`（規格下載成唯讀投影）：兩者的規定不變。「封存前比對蓋章後的改動」是同一刀結論的另一半，因為它需要 Server 端新的寫入路徑，拆到變更 `remote-stale-stamp-guard`。

## What Changes

- 連到遠端時，`speclink instructions apply` 帶出開工前檢查：提案列出而這個 checkout 沒有的檔案，以及變更放了幾天。形狀和本機相同。
- 連到遠端的 checkout 是分支 `speclink/<變更>` 的 worktree 時，`speclink archive` 拒絕並指路先合併，不送出封存請求。
- 連到遠端時，`speclink archive` 可以省略名稱：只有一個進行中的變更就封存它，多個時列出名稱並拒絕，和本機相同。
- 連到遠端的 `speclink list`、`speclink validate`（一次驗多個變更）與「有多個變更，請指定」的訊息，順序都和本機相同。`--sort` 的三種值都有作用。
- 連到遠端時，`speclink workflow-config set worktree <值>` 在 Server 寫入成功後同步這個 checkout 的技能；要關掉政策而這個 checkout 還有 worktree 開著時拒絕，Server 的設定不變。
- 更新使用者文件裡「兩種模式的輸出差異」的說明。

### 三種形態下的結果

| 形態 | 結果 |
| --- | --- |
| 本機 repo | 輸出與行為逐位元不變 |
| 連到遠端的 checkout | 這次補齊上面五項 |
| 沒有本機規格檔的內嵌宿主 | 沒有 checkout，五項都不變 |

`createEngine` 目前只開本機資料夾，不受影響。變更 `engine-remote-store` 讓它連到 Server 之後，這五項會自動適用，因為它們寫在兩個入口共用的執行層。

### 相容性影響

- 子指令、旗標名稱與 stdin 都不變。
- **BREAKING**（遠端）：在 `speclink/<變更>` 分支的 worktree 裡封存，以前會成功，現在以 exit code 1 拒絕。先合併回主分支再封存。
- **BREAKING**（遠端）：還有 worktree 開著時執行 `workflow-config set worktree false`，以前會成功，現在以 exit code 1 拒絕。
- 遠端的 `speclink list` 不帶 `--sort` 時，順序由依名稱改成依最近修改。要維持名稱順序的腳本加 `--sort name`。
- 遠端的 `speclink instructions apply --json` 多一個選填的 `preflight`；既有的欄位不變。
- Server 的路由、欄位與行為都不變，五項都不需要升級 Server。Server 太舊、沒有回報修改時間時，清單維持依名稱排序，和現在相同。
- 技能原稿不改。speclink-apply 已經寫好收到 `preflight` 時怎麼做；影響全部 AI 工具。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `context-projection`: 新增「連到遠端的 checkout 也有開工前檢查」
- `change-lifecycle`: 新增「連到遠端的 checkout 在 worktree 內拒絕封存」與「遠端封存可以省略變更名稱」
- `verb-contract`: 新增「遠端變更的排列順序和本機相同」
- `workflow-config`: 新增「連到遠端時切換 worktree 政策」
- `reference-server`: 「真實 CLI 端到端一致」不再把開工前檢查當成只有本機有的欄位

## Impact

- Affected specs: `context-projection`、`change-lifecycle`、`verb-contract`、`workflow-config`、`reference-server`
- Affected crates: speclink-core、speclink-checkout（由變更 `shared-checkout-runner` 建立）、speclink-host、speclink-cli
- Affected code:
  - New: (none)
  - Modified:
    - `crates/engine/speclink-core/src/lifecycle/preflight.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive.rs`
    - `crates/engine/speclink-core/src/lifecycle/listing.rs`
    - `crates/host/speclink-host/src/worktree.rs`
    - `crates/adapters/speclink-cli/src/verbs/init.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_write_path.rs`
    - `crates/adapters/speclink-cli/tests/it/workflow_config.rs`
    - `crates/host/speclink-server/tests/it/e2e_cli.rs`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
  - Modified（由前一個變更 `shared-checkout-runner` 建立，現在還不存在）：speclink-checkout 裡負責共用遠端部分、查詢、檢查、實作說明、封存與流程設定的六個模組；路徑見 design
  - Removed: (none)
