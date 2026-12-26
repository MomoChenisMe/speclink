## Why

「在 checkout 裡執行一個動詞」有兩份實作：一份在 CLI，一份在 Node SDK 的 `createEngine`。兩份已經走散：同一個資料夾有一個進行中的 worktree 時，`speclink list --json` 有 `worktree` 欄位，`createEngine` 的 `list` 沒有；`drift`、`review prepare`、`review carry`、`review scope`、`verify scope` 在 CLI 可以執行，`createEngine` 指著同一個有程式碼的資料夾卻全部拒絕。

逐個動詞補進 `createEngine` 只會再走散一次。這次把 CLI 的執行程式搬到共用處，兩個入口呼叫同一份，一致性由結構保證。

目標使用者是把引擎內嵌進自己系統的開發者，以及在那套系統裡用 Agent 跑完整個 SDD 流程的 PM、SA 與工程師。情境涵蓋全部階段，實作與品質關卡（speclink-apply、speclink-review、speclink-verify、speclink-quality、speclink-worktree-merge）受益最多，因為它們要用需要 checkout 的動詞。

掃描到的相關規格另有 `change-diff-scope`（審查範圍的規則）、`worktree-overlay`（worktree 觀察面的規則）與 `verb-contract`（兩種模式的分岔集中在一處）：三者既有的規定不變，這次讓 `createEngine` 也照它們做。`change-diff-scope` 另外多一條：沿用章時遇到別人同時寫入。

## What Changes

- CLI 裡「有 checkout 時執行一個動詞」的程式（本機專案與連到遠端兩種）搬到一個共用的 crate。CLI 只留參數解析、登入與連線設定、印出；CLI 自己的指令（`init`、`update`、`link`、`auth` 等）不動。
- `createEngine` 改用同一份執行程式。它因此能執行 `drift`、`review prepare`、`review carry`、`review scope`、`verify scope`，也能一次封存多個變更。
- `createEngine` 的 `list`、`show`、`plan` 讀 worktree 的副本；`change depends`、`change schema`、`change field` 寫到 worktree 的副本，和 CLI 相同。
- `createEngine` 蓋章時可以不帶 `--stdin`：範圍指紋與 commit 由資料夾算出，和 CLI 相同。帶 `--stdin` 的寫法照常可用。
- 工作目錄、環境變數、stdin 與上色由呼叫端交給共用的程式；它不讀程序的目前目錄，也不直接印出任何內容。相對的 `--from` 路徑，CLI 從目前目錄算，`createEngine` 從 `root` 算。
- `createHost` 與 `host.dispatch` 不變：沒有 checkout 的一端仍然拒絕需要 checkout 的動詞。

### 三種形態下的結果

| 形態 | 結果 |
| --- | --- |
| 本機 repo | CLI 不變，例外見「相容性影響」；`createEngine` 這次補齊 |
| 連到遠端的 checkout | CLI 不變，例外相同；`createEngine` 這次不做，由變更 `engine-remote-store` 加上 |
| 沒有本機規格檔的內嵌宿主 | 不適用：`host.dispatch` 沒有 checkout，照舊拒絕需要 checkout 的動詞 |

### 相容性影響

- CLI 的子指令、旗標、stdin、人眼輸出、`--json`、stderr 與 exit code 逐位元不變。既有的 CLI 測試不改期望值。
- 只有兩個例外，都是安全修正，真正的變更名稱與單獨執行的指令不受影響：
  - 變更名稱其實不是一個變更時，下列動詞拒絕、exit code 1、不寫檔。以前名稱剛好指到存在的資料夾時會執行，可以把檔案寫到專案之外，或改到封存資料夾裡的變更。
    - `review prepare`、`review scope`、`verify scope`、`task done`、`task undone`、`discuss link`、`discuss seal`：名稱是一段路徑（含 `/`、`\`、`:` 或 `..`）時，訊息是 `invalid change name: <名稱>`。其他的工單動詞（例如 `review stamp`）本來就會拒絕。
    - `review` 與 `verify` 的全部子指令：名稱是空字串、`.` 或 `archive` 時，和其他不存在的變更一樣，訊息是 `change not found: <名稱>`。
  - `review carry` 核對期間，變更的 metadata 或工單被其他的寫入改了時，以非零結束並要求重跑、不寫檔。以前會用先讀到的內容蓋掉那次寫入。
- 連到遠端與 `host.dispatch` 不受影響：那裡沒有資料夾，這些名稱本來就找不到變更，訊息照舊。
- `createEngine` 的行為會變，都是往 CLI 靠齊：
  - 以前以 `invalid_argv` 拒絕的五個動詞與批次封存現在會執行。靠這個錯誤判斷「不支援」的程式要改。
  - 新的欄位：需要決定的結果帶 `failure`，批次封存中途失敗的 Error 帶 `output`；那時 CLI 已經印了 stderr 的提示時，另帶 `stderr`。
  - 有進行中的 worktree 時，`list` 多出 `worktree` 欄位，任務數取自 worktree 的副本；`show` 與 `plan` 讀 worktree 的副本，沒有新的欄位。
  - `review add-round` 與 `verify add-round` 會檢查 finding 的檔案路徑；路徑不在範圍內時拒絕，以前會寫入。
  - `workflow-config set worktree` 會同步專案裡已設定工具的技能檔；還有 worktree 開著時拒絕關閉。以前只寫設定檔。
  - 不帶 `--stdin` 的蓋章以前在範圍有檔案時被拒絕，現在由資料夾算出指紋；蓋章與丟棄工單會清掉這一站的快照。
  - `in-progress add` 會記下分支；`change landed` 不帶 `--commit` 時用 HEAD 的 commit，以前拒絕。
  - 專案沒有任何變更、又沒給名稱時，`analyze` 與 `instructions` 和 CLI 一樣回傳 `{ output }` 的一行提示，以前以 `not_found` 拒絕。
  - 變更的 metadata 無法解析時，`claim` 改回 CLI 的拒絕文字（需要遠端專案），以前是 metadata 的解析錯誤。
- 套件的匯出名稱與 `createEngine` 的選項不變。`agentTool` 的說明不變（它描述的是 `host.dispatch`）。
- 帶 `--skill` 的 `instructions` 仍然被 `createEngine` 拒絕，由變更 `engine-skills-and-tool-text` 處理。
- 原生檔會變大，因為共用的程式包含連到 Server 的部分。實際增加的大小在任務裡量測並記下。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `command-runtime`: 新增「有 checkout 時執行動詞的程式只有一份」；「動詞文字的解析只有一份」與「動詞的輸出只有一份」改寫需要 checkout 的動詞在兩個入口的結果
- `node-sdk`: 新增 `createEngine` 執行需要 checkout 的動詞、讀寫 worktree 的副本、一次封存多個變更三條需求；「dispatch 的輸入輸出契約」「dispatch 的蓋章動詞」「dispatch 的流程設定動詞」改成和 CLI 相同
- `change-diff-scope`: 新增「review carry 遇到同時的寫入」

## Impact

- Affected specs: `command-runtime`、`node-sdk`、`change-diff-scope`
- Affected crates: speclink-checkout（新）、speclink-cli、speclink-node、speclink-verbs、speclink-host、speclink-core（speclink-verbs 只開放既有的函式給共用的 crate 用；speclink-host 的 `--from` 可以指定從哪個資料夾算；speclink-core 的新行為只有名稱檢查與沿用章寫入前的重讀，兩者對沒有資料夾的儲存都不改變結果的文字）
- Affected code:
  - New:
    - `crates/adapters/speclink-checkout/Cargo.toml`
    - `crates/adapters/speclink-checkout/src/lib.rs`
    - `crates/adapters/speclink-checkout/src/facts.rs`
    - `crates/adapters/speclink-checkout/src/remote.rs`
    - `crates/adapters/speclink-checkout/src/verbs/mod.rs`
    - `crates/adapters/speclink-checkout/src/verbs/workflow_config.rs`
    - `crates/adapters/speclink-checkout/tests/no_process_state.rs`
    - `crates/adapters/speclink-checkout/tests/failures.rs`
    - `crates/adapters/speclink-cli/tests/it/checkout_entry_parity.rs`
    - `crates/adapters/speclink-node/__test__/checkout-verbs.spec.ts`
  - Modified:
    - `Cargo.toml`
    - `Cargo.lock`
    - `crates/adapters/speclink-cli/Cargo.toml`
    - `crates/adapters/speclink-cli/src/main.rs`
    - `crates/adapters/speclink-cli/src/common.rs`
    - `crates/adapters/speclink-cli/src/remote_base.rs`
    - `crates/adapters/speclink-cli/src/verbs/mod.rs`
    - `crates/adapters/speclink-cli/src/verbs/config.rs`
    - `crates/adapters/speclink-cli/tests/it/main.rs`
    - `crates/adapters/speclink-cli/tests/it/no_raw_wire_json.rs`
    - `crates/adapters/speclink-verbs/src/families/lifecycle.rs`
    - `crates/adapters/speclink-verbs/src/families/station.rs`
    - `crates/adapters/speclink-verbs/src/inputs.rs`
    - `crates/adapters/speclink-verbs/src/parse.rs`
    - `crates/adapters/speclink-verbs/src/render/mod.rs`
    - `crates/adapters/speclink-verbs/src/tool.rs`
    - `crates/engine/speclink-core/src/command/mod.rs`
    - `crates/engine/speclink-core/src/command/typed.rs`
    - `crates/engine/speclink-core/src/command/tests.rs`
    - `crates/engine/speclink-core/src/lifecycle/model.rs`
    - `crates/engine/speclink-core/src/lifecycle/inprogress.rs`
    - `crates/engine/speclink-core/src/lifecycle/plan.rs`
    - `crates/engine/speclink-core/src/lifecycle/discuss.rs`
    - `crates/engine/speclink-core/src/lifecycle/discuss/tests.rs`
    - `crates/engine/speclink-core/src/quality/drift.rs`
    - `crates/engine/speclink-core/src/quality/station.rs`
    - `crates/engine/speclink-core/src/quality/station/tests.rs`
    - `crates/host/speclink-host/src/change_diff.rs`
    - `crates/host/speclink-host/src/policy.rs`
    - `crates/adapters/speclink-node/Cargo.toml`
    - `crates/adapters/speclink-node/src/lib.rs`
    - `crates/adapters/speclink-node/src/host.rs`
    - `crates/adapters/speclink-node/index.js`
    - `crates/adapters/speclink-node/index.d.ts`
    - `crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts`
    - `crates/adapters/speclink-node/__test__/helpers.ts`
    - `crates/adapters/speclink-node/__test__/host.spec.ts`
    - `crates/adapters/speclink-node/__test__/review-verify-verbs.spec.ts`
    - `scripts/docs/docs-screenshots.mjs`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/development.md`
    - `docs/development.zh-TW.md`
    - `speclink/config.yaml`
  - Removed（搬到共用的 crate）:
    - `crates/adapters/speclink-cli/src/verbs/checks.rs`
    - `crates/adapters/speclink-cli/src/verbs/discuss.rs`
    - `crates/adapters/speclink-cli/src/verbs/documents.rs`
    - `crates/adapters/speclink-cli/src/verbs/evidence.rs`
    - `crates/adapters/speclink-cli/src/verbs/instructions.rs`
    - `crates/adapters/speclink-cli/src/verbs/lifecycle.rs`
    - `crates/adapters/speclink-cli/src/verbs/new.rs`
    - `crates/adapters/speclink-cli/src/verbs/plan.rs`
    - `crates/adapters/speclink-cli/src/verbs/progress.rs`
    - `crates/adapters/speclink-cli/src/verbs/query.rs`
    - `crates/adapters/speclink-cli/src/verbs/station.rs`
    - `crates/adapters/speclink-cli/src/verbs/trace.rs`
