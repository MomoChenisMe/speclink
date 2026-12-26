## Why

品質關卡的章記下當時每個檔案的內容。蓋章之後又改了程式碼，本機的封存會拒絕並指出是哪個檔；規格放在 Server 時照樣封存。原因是封存在 Server 執行，Server 看不到使用者的程式碼，只能檢查任務有沒有變動。於是沒有檢查過的程式碼也能帶著有效的章結案，使用者看不出來。

手上有程式碼的是執行指令的 checkout，所以比對要在那裡做。但只補這一項會帶來新的問題：把 worktree 的分支合併回主分支時，主分支常常也改過同一個檔，內容就和章不同，章會全部變成過期。本機有 `speclink review carry` 把章沿用到合併後的內容；遠端今天拒絕這個指令，理由正是「遠端封存時不比對檔案內容」。所以兩件事要一起做。

目標使用者是用 AI 工具開發、規格放在 Server 的團隊裡，手上有 checkout 的人。情境是封存階段（speclink-archive）與合併 worktree（speclink-worktree-merge）。

掃描到的相關規格另有 `review-station` 與 `verify-station`（兩站的章在合併時怎麼沿用、怎麼判定過期）：規則不變，這次讓遠端用得到同一套規則。

這個變更是討論結論第 3 刀的後半。前半（開工前檢查、排序、省略名稱、worktree 守門、worktree 政策）在變更 `remote-checkout-parity`。

## What Changes

- 連到遠端的 checkout 執行 `speclink archive` 時，先拿章記下的檔案內容和這個 checkout 比對。有任何一個檔不同就拒絕，訊息和本機相同，不送出封存請求。
- 章是在這個 checkout 沒有的 commit 上蓋的，而內容不同時，訊息多一行：先把這個 checkout 更新到最新。
- `speclink review carry` 在連到遠端的 checkout 可以執行，判定、輸出與 exit code 都和本機相同。
- Server 多兩條路由：讀取一個變更的章與未結工單涵蓋哪些檔，以及送出判定結果把章沿用。握手回應宣告支援。
- 引擎多一個命令 `stamp-carry` 與一種事件 `stamps-carried`；Node SDK 的 `commandNames` 與 `eventNames` 各多一個名稱。
- worktree-merge 技能為遠端專案產生的內容改成和本機相同的核對步驟；quality 技能的一句說明跟著改。review、verify、quality 三個技能的「合併複查」段落原本只給本機專案，現在也給遠端專案，否則遠端的合併會呼叫一個不存在的步驟。
- 更新使用者文件：`review carry` 不再只限本機，已知缺口「遠端專案不沿用章」移到已解決的清單。

### 三種形態下的結果

| 形態 | 封存前比對內容 | 合併時沿用章 |
| --- | --- | --- |
| 本機 repo | 不變 | 不變 |
| 連到遠端的 checkout | 這次補上 | 這次補上 |
| 沒有本機規格檔的內嵌宿主 | `host.dispatch` 與 `host.handleRequest` 沒有 checkout，只檢查任務，和現在相同 | `host.dispatch` 照舊拒絕 `review carry`；`host.handleRequest` 多兩條路由 |

`createEngine` 目前只開本機資料夾，已經會比對。變更 `engine-remote-store` 讓它連到 Server 之後，會直接得到這次的行為。

### 相容性影響

- 子指令、旗標、stdin 與本機專案的輸出都不變。
- **BREAKING**（遠端）：蓋章後改過程式碼、或 checkout 不是最新的，以前可以封存，現在以 exit code 1 拒絕。重跑該站或更新 checkout 後再封存。
- **BREAKING**（遠端）：在沒有程式碼的資料夾用 CLI 封存已蓋章的變更會被拒絕。沒有程式碼的人用 Speclink Desktop 或內嵌宿主封存。
- **BREAKING**（遠端）：Server 不認得變更的流程、而變更有章時，以前可以封存，現在以 exit code 1 拒絕。先用 `speclink change schema` 換成 Server 認得的流程。
- `speclink review carry` 在遠端由「一律拒絕」改成可以執行。
- 新 CLI 連舊 Server：封存前的比對照常；`review carry` 以 exit code 1 拒絕並說明 Server 不支援。舊 CLI 連新 Server：和現在相同，不比對。
- 只放行已知命令名稱的宿主掛鉤會擋下 `stamp-carry`，要自己加進允許清單。
- Speclink Desktop 封存遠端變更的行為不變：它沒有比對用的程式碼。

### 影響的技能

- speclink-worktree-merge、speclink-quality、speclink-review、speclink-verify，全部 AI 工具。技能範本的版本要往上加，使用者執行 `speclink update` 後生效。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `change-lifecycle`: 「封存的章失效守門」改寫沒有 checkout 的呼叫端怎麼判定；新增「連到遠端的 checkout 封存前比對蓋章後的內容」
- `change-diff-scope`: 「review carry 的指令契約」改為遠端也能執行；「review carry 遇到同時的寫入」加上連到遠端時的規則
- `server-verb-api`: 新增「讀取章與沿用章的端點」
- `client-protocol`: 新增「沿用章的請求與回應」與「握手宣告支援沿用章」
- `command-runtime`: 新增「沿用章的引擎命令」；命令名稱與事件名稱的清單各多一個
- `node-sdk`: `commandNames` 與 `eventNames` 各多一個名稱
- `worktree-merge-skill`: 「合併前核對章」與「合併中途停下後的接續」在遠端專案也適用
- `quality-skill`: 「蓋章前的預防提醒」對兩種專案給同一個理由；「合併複查的編排」在遠端專案也適用
- `review-skill`: 「審查的合併複查呼叫」在遠端專案也適用
- `verify-skill`: 「驗證的合併複查呼叫」在遠端專案也適用
- `workflow-config`: 「workflow-config conversation 動詞」的情境不再寫死命令名稱的數量

## Impact

- Affected specs: `change-lifecycle`、`change-diff-scope`、`server-verb-api`、`client-protocol`、`command-runtime`、`node-sdk`、`worktree-merge-skill`、`quality-skill`、`review-skill`、`verify-skill`、`workflow-config`
- Affected crates: speclink-core、speclink-protocol、speclink-host、speclink-remote、speclink-verbs、speclink-checkout、speclink-cli、speclink-server、speclink-node
- Affected code:
  - New:
    - `crates/engine/speclink-core/src/command/stamp_carry.rs`
    - `crates/adapters/speclink-cli/tests/it/archive_stamp_guard.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_fixtures.rs`
  - Modified:
    - `crates/engine/speclink-core/assets/skills/quality.md`
    - `crates/engine/speclink-core/assets/skills/review.md`
    - `crates/engine/speclink-core/assets/skills/station-shared.md`
    - `crates/engine/speclink-core/assets/skills/verify.md`
    - `crates/engine/speclink-core/assets/skills/worktree-merge.md`
    - `crates/engine/speclink-core/src/command/describe.rs`
    - `crates/engine/speclink-core/src/command/fields.rs`
    - `crates/engine/speclink-core/src/command/mod.rs`
    - `crates/engine/speclink-core/src/command/tests.rs`
    - `crates/engine/speclink-core/src/command/typed.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive/tests.rs`
    - `crates/engine/speclink-core/src/quality/station.rs`
    - `crates/engine/speclink-core/src/quality/station/tests.rs`
    - `crates/engine/speclink-core/src/workspace/init.rs`
    - `crates/engine/speclink-core/tests/golden/assets.lock`
    - `crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/claude.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/codex.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/command-describe.json`
    - `crates/engine/speclink-core/tests/golden/copilot.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/cursor.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md`
    - `crates/engine/speclink-core/tests/golden/pi.snapshot.md`
    - `crates/engine/speclink-core/tests/it/command_describe.rs`
    - `crates/engine/speclink-core/tests/it/skill_verbization.rs`
    - `crates/protocol/speclink-protocol/src/binding.rs`
    - `crates/protocol/speclink-protocol/src/command.rs`
    - `crates/protocol/speclink-protocol/src/query.rs`
    - `crates/protocol/speclink-remote/src/client.rs`
    - `crates/protocol/speclink-remote/src/convert.rs`
    - `crates/protocol/speclink-remote/tests/it/typed_client.rs`
    - `crates/host/speclink-host/src/change_diff.rs`
    - `crates/host/speclink-host/src/commit.rs`
    - `crates/host/speclink-host/src/documents.rs`
    - `crates/host/speclink-host/src/http/coverage.rs`
    - `crates/host/speclink-host/src/http/router.rs`
    - `crates/host/speclink-host/src/http/routes.rs`
    - `crates/host/speclink-host/src/http/wire.rs`
    - `crates/host/speclink-host/src/kit.rs`
    - `crates/host/speclink-host/src/read_only.rs`
    - `crates/host/speclink-host/src/stamp_carry.rs`
    - `crates/host/speclink-host/tests/common/door.rs`
    - `crates/host/speclink-host/tests/common/mod.rs`
    - `crates/host/speclink-host/tests/event_coverage.rs`
    - `crates/host/speclink-host/tests/http_door.rs`
    - `crates/host/speclink-host/tests/station_wire.rs`
    - `crates/host/speclink-server/src/api/events.rs`
    - `crates/host/speclink-server/tests/it/api/write_guard.rs`
    - `crates/host/speclink-server/tests/it/common/mod.rs`
    - `crates/host/speclink-server/tests/it/e2e_cli.rs`
    - `crates/adapters/speclink-checkout/src/remote.rs`
    - `crates/adapters/speclink-checkout/src/verbs/lifecycle.rs`
    - `crates/adapters/speclink-checkout/src/verbs/mod.rs`
    - `crates/adapters/speclink-checkout/src/verbs/station.rs`
    - `crates/adapters/speclink-cli/tests/it/change_landing.rs`
    - `crates/adapters/speclink-cli/tests/it/door.rs`
    - `crates/adapters/speclink-cli/tests/it/main.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_checkout_parity.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_read_verbs.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_write_path.rs`
    - `crates/adapters/speclink-cli/tests/it/stamp_carry.rs`
    - `crates/adapters/speclink-node/__test__/engine.spec.ts`
    - `crates/adapters/speclink-node/__test__/handle-request.spec.ts`
    - `crates/adapters/speclink-node/__test__/workflow-config-verbs.spec.ts`
    - `crates/adapters/speclink-node/index.d.ts`
    - `crates/adapters/speclink-verbs/src/render/mod.rs`
    - `crates/adapters/speclink-verbs/src/render/station.rs`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/workflow.md`
    - `docs/workflow.zh-TW.md`
    - 三個 AI 工具安裝在專案裡的技能檔（由 `speclink update` 重新產生）
  - Removed: (none)
