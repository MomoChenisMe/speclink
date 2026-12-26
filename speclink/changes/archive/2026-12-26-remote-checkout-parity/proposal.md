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
- 連到遠端時，先後對兩個變更執行 `speclink instructions apply`，第二次會同步第二個變更的規格。以前期間 Server 沒有寫入時，同步下來的規格停在第一個變更，開工前檢查會看錯提案。同樣的情況還有三種，也會重新同步：連線換到另一個 Server、同步下來的檔案被改過、上一次同步失敗而留下「過期」標記。
- 連到遠端時，品質關卡蓋章或丟棄工單後清掉這個 checkout 的凍結快照，和本機相同。正式規格原本就這樣規定，遠端漏了做。
- 連到遠端時，沒有帶 `--stdin` 的 `speclink new artifact` 改用這個變更自己的產出流程的範本，和本機相同。以前用的是專案設定的產出流程，變更用別的流程時範本是錯的。Server 不認得變更的產出流程時，指令以錯誤結束並說明原因，不送出文件；要用自己的內容就加 `--stdin`。
- 更新使用者文件裡「兩種模式的輸出差異」的說明，並補上排查時發現、這次不改的兩項差異。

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

- `context-projection`: 新增「連到遠端的 checkout 也有開工前檢查」；「遠端投影以 Context API 為來源」改為投影可以原封不動留著時才免重寫；「投影佈局與 manifest」的 manifest 多一個選填的 `source`
- `change-lifecycle`: 新增「連到遠端的 checkout 在 worktree 內拒絕封存」與「遠端封存可以省略變更名稱」
- `verb-contract`: 新增「遠端變更的排列順序和本機相同」
- `workflow-config`: 新增「連到遠端時切換 worktree 政策」
- `reference-server`: 「真實 CLI 端到端一致」不再把開工前檢查當成只有本機有的欄位

## Impact

- Affected specs: `context-projection`、`change-lifecycle`、`verb-contract`、`workflow-config`、`reference-server`
- Affected crates: speclink-core、speclink-checkout（由變更 `shared-checkout-runner` 建立）、speclink-host、speclink-remote、speclink-cli；speclink-server 只有測試
- Affected code:
  - New:
    - `crates/adapters/speclink-checkout/src/skills.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_checkout_parity.rs`
  - Modified:
    - `crates/engine/speclink-core/src/lifecycle/preflight.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive.rs`
    - `crates/engine/speclink-core/src/lifecycle/listing.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive/tests.rs`
    - `crates/engine/speclink-core/src/testkit.rs`
    - `crates/host/speclink-host/src/projection.rs`
    - `crates/host/speclink-host/src/worktree.rs`
    - `crates/protocol/speclink-remote/src/client.rs`
    - `crates/adapters/speclink-checkout/src/lib.rs`
    - `crates/adapters/speclink-checkout/src/remote.rs`
    - `crates/adapters/speclink-checkout/src/verbs/checks.rs`
    - `crates/adapters/speclink-checkout/src/verbs/instructions.rs`
    - `crates/adapters/speclink-checkout/src/verbs/lifecycle.rs`
    - `crates/adapters/speclink-checkout/src/verbs/new.rs`
    - `crates/adapters/speclink-checkout/src/verbs/query.rs`
    - `crates/adapters/speclink-checkout/src/verbs/station.rs`
    - `crates/adapters/speclink-checkout/src/verbs/workflow_config.rs`
    - `crates/adapters/speclink-cli/src/verbs/init.rs`
    - `crates/adapters/speclink-cli/tests/it/door.rs`
    - `crates/adapters/speclink-cli/tests/it/main.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_read_verbs.rs`
    - `crates/adapters/speclink-cli/tests/it/workflow_config.rs`
    - `crates/host/speclink-server/Cargo.toml`
    - `crates/host/speclink-server/tests/it/common/mod.rs`
    - `crates/host/speclink-server/tests/it/e2e_cli.rs`
    - `crates/host/speclink-server/tests/it/phase2_chain.rs`
    - `docs/configuration.md`
    - `docs/configuration.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/remote-getting-started.md`
    - `docs/remote-getting-started.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
  - Removed: (none)
