## Why

內嵌引擎的宿主讓對話裡的 Agent 照 archive 技能封存變更。用兩個模型各跑一輪真實驗收（7 段對話、12 次 `archive`）之後，技能有三個地方對不上實際情況（討論 embedded-host-needs-12 的 J4(a)、J7、J9）：

- 規格不在 checkout 時，技能仍然寫「封存在 main checkout 執行、worktree 裡會被拒絕」那一段，以及整段批次封存（`speclink archive <a> <b>`、`--all`）。那一段只對本機專案成立；批次封存在連到遠端的 CLI 與內嵌宿主都不支援。
- 技能只寫了兩種封存失敗（封存名稱已存在、合併檢查拒絕）。宿主的執行前掛鉤拒絕時，原因完整回到 Agent，但技能沒有說要怎麼轉述：兩個模型都把原因摘要掉，刪了檔案路徑與 commit；宿主改了三版自己的提示詞才讓模型原文轉述。
- 技能第 2 步寫「有文件不是 `done` 就警告並請使用者確認」。`status --json` 把沒有寫的 design 列成 `ready`，沒有說它是不是必要的。design 在產出流程裡本來就是選填，7 段對話卻全部多問了一題「design 還沒完成，仍要封存嗎？」。

目標使用者是用 archive 技能封存變更的開發者與 Agent，包含內嵌宿主的 Agent（工具呼叫）與連到遠端的 checkout；對應的流程階段是封存。

掃過的相關正式規格：archive-skill（技能的敘述，含「worktree 環境的技能敘述」）、skill-authoring（原稿的條件區塊）、verb-contract 與 workflow-schemas（`status --json`、`applyRequires`）、client-protocol（單筆變更回應的文件項目）、user-documentation。沒有一份定義「哪些文件是必要的」或「封存被拒絕時技能怎麼做」。

## What Changes

- **技能拿掉不適用的段落**：archive 技能的「Where to run it」那一段與「Bulk archive」整段，改成只在規格位於 checkout 時出現（用原稿既有的條件區塊）。規格在 checkout 裡的渲染結果不變。
- **技能寫明被拒絕時怎麼做**：第 5 步多一段。封存被拒絕、而且原因不是技能已經寫的那兩種時：把訊息逐字完整放在回答本文的引用區塊（只放在問使用者的問題裡不算），照訊息說的去做，不自己加旗標重試。每一個工具的渲染都有這一段，不分是引擎的拒絕還是宿主掛鉤的拒絕。
- **`status --json` 標出必要的文件**：`speclink status --change <變更> --json` 的每份文件多一個布林值 `required`。文件在 `applyRequires` 裡、或是其中某一份的前置（一路往回推）時是 `true`，否則是 `false`。
- **技能只確認必要的文件**：第 2 步改成只在 `required` 為 `true` 的文件不是 `done` 時警告並請使用者確認。輸出沒有 `required`（舊版 Server）時，照舊把每份文件當成必要。
- **連線協定**：單筆變更回應的文件項目多一個選填的 `required`。
- **文件**：動詞參考文件（中英兩版）的 `status` 一節寫明 `required`。

不做的事：三個旗標（`--skip-specs`、`--mark-tasks-complete`、`--no-validate`）的說明留在技能裡，不新增「宿主宣告禁用旗標」的選項；`archive --help` 的文字不改。

影響的技能與工具：只有 archive 技能；claude、codex、copilot、pi、cursor 與自訂工具（命令列與工具呼叫）的渲染都會變。技能資產的版本要升，已安裝的專案執行 `speclink update` 之後拿到新內容。

指令介面沒有新的子指令、旗標或 stdin；exit code 不變。

三種形態下的結果：

| 項目 | 本機專案 | 連到遠端的 checkout | 內嵌宿主 |
| --- | --- | --- | --- |
| worktree 段與批次封存段 | 照舊出現 | 不出現 | 不出現 |
| 被拒絕時的處理段落 | 出現 | 出現 | 出現 |
| `status --json` 的 `required` | 可用 | 可用；舊版 Server 不回時鍵不出現 | 可用（`dispatch` 與掛鉤的 `read`） |
| 技能只確認必要的文件 | 生效 | 生效；沒有 `required` 時全部當成必要 | 生效 |

相容性影響：

- `--json`：`status --json` 的每份文件多 `required`，其他鍵與既有的順序不變。
- 人眼輸出：`status` 不變。
- 技能：規格在 checkout 裡的渲染多一段被拒絕時的處理、第 2 步的文字改寫，其餘不變；規格不在 checkout 的渲染另外少兩段。
- 回歸對照：技能的 golden 快照、資產版本與資產鎖定檔要同批更新；`status --json` 的輸出測試要更新。

## Non-Goals

（design.md 會寫，這裡不重複。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `archive-skill`: worktree 與批次封存的敘述只在規格位於 checkout 時出現；新增封存被拒絕時的處理；文件完成度的確認只看必要的文件
- `verb-contract`: `status --json` 的每份文件多 `required`
- `client-protocol`: 單筆變更回應的文件項目多選填的 `required`
- `user-documentation`: 動詞參考文件說明 `required`

## Impact

- Affected specs: archive-skill、verb-contract、client-protocol、user-documentation
- Affected crates and apps: speclink-core（技能資產與文件進度的計算）、speclink-verbs、speclink-protocol、speclink-host、speclink-cli（連到遠端的 status 轉換與測試）、speclink-node（測試）
- 相依：show-task-counts-and-archived（都改動詞參考文件與連線協定的同一批檔案，依序做）
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/skills/archive.md
    - crates/engine/speclink-core/src/lifecycle/status.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/engine/speclink-core/tests/golden/claude.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-remote.snapshot.md
    - crates/engine/speclink-core/tests/golden/claude-worktree.snapshot.md
    - crates/engine/speclink-core/tests/golden/codex.snapshot.md
    - crates/engine/speclink-core/tests/golden/copilot.snapshot.md
    - crates/engine/speclink-core/tests/golden/cursor.snapshot.md
    - crates/engine/speclink-core/tests/golden/pi.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-cli.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call.snapshot.md
    - crates/engine/speclink-core/tests/golden/neutral-tool-call-remote.snapshot.md
    - crates/adapters/speclink-verbs/src/render/query.rs
    - crates/protocol/speclink-protocol/src/query.rs
    - crates/host/speclink-host/src/http/wire.rs
    - crates/host/speclink-host/tests/http_door.rs
    - crates/adapters/speclink-cli/src/verbs/query.rs
    - crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
    - crates/adapters/speclink-cli/tests/it/remote_read_path.rs
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - crates/adapters/speclink-node/__test__/render.spec.ts
    - crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
  - New: (none)
  - Removed: (none)
