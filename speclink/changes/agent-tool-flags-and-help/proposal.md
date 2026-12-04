## Why

內嵌宿主的 Agent 只有一個 `speclink` 工具，給模型看的說明來自 `@speclink/engine` 的 `agentTool.description` 與 `agentToolDescription()`。2026-12-04 一個內嵌宿主的實機記錄：使用者請 Agent 查一份規格，模型呼叫 5 次、3 次被 `invalid_argv` 拒絕。其中兩次是引擎自己造成的：

- 說明裡每個動詞只寫 `[OPTIONS]`（例如 `list [OPTIONS]`），模型只能猜旗標，猜成 `list specs --json`。
- 模型改查 `show --help`，引擎依現行規格以 Error 回傳說明文字，宿主的畫面把這次正常的查詢顯示成失敗。說明的用法段落也明寫「the help text comes back as the error message」。

目標使用者：把引擎內嵌進自己產品、並把 `speclink` 掛成 Agent 工具的宿主開發者，以及透過那個 Agent 操作規格的人（含不寫程式的 PO、PM）。使用情境：每一個經 `host.dispatch` 或 `engine.dispatch` 執行動詞的流程階段，尤其是模型第一次用某個動詞的時候。

掃描既有正式規格的結果：相關的只有 `node-sdk`（「dispatch 的輸入輸出契約」「Agent 工具定義的匯出」「Agent 工具說明的動詞篩選」「beforeCommand 的讀取函式」）；`command-runtime` 規定共用解析「回傳錯誤或說明文字給呼叫端」，與這次的改動相容，不用改。

## What Changes

- **工具說明每個動詞列出旗標**：`agentTool.description` 與 `agentToolDescription()` 的動詞清單，每一行把 `[OPTIONS]` 換成這個動詞的選填旗標，一個旗標一組方括號；要接值的旗標標出值的位置。
  - 例：`- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content`
  - 不列 `--no-color` 與 `--help`（每個動詞都有，對模型沒有用）。
  - 不列「加上它之後這個動詞只能在 CLI 執行」的旗標；目前只有 `instructions` 的 `--skill`。判斷由指令定義自動得出，不手寫排除清單。
  - 隱藏旗標照舊不列；兩個 stamp 的 `--stdin` 照舊顯示。
  - 字數：以 CLI 的說明估算，全部動詞的說明從 7,390 字元變成約 8,270 字元（約多 12%）。
- **經 dispatch 的 `--help` 回傳成功**：`engine.dispatch`、`host.dispatch` 與 `beforeCommand` 的 `read`，argv 要求說明文字（`--help`、`-h`、`help <動詞>`）時，Promise 解析為 `{ output: <說明文字> }`，不再以 `invalid_argv` 拒絕。**BREAKING**（對依賴拒絕的宿主）。
  - 說明文字與 CLI 對同一串 argv 印到 stdout 的內容相同（不含 ANSI 色碼）。
  - 不呼叫 `beforeCommand`、不呼叫 `afterCommit`、不讀寫儲存。
- **說明的用法段落改寫**：「the help text comes back as the error message」改成說明文字在結果的 `output`。
- **文件同步**：docs/sdk-node.md、docs/sdk-node.zh-TW.md 與 index.d.ts 的註解。

不新增或變更 CLI 指令、旗標、stdin 與 exit code；不新增設定欄位；不影響生成的技能（技能文字沒有引用工具說明的格式）。

### 相容性影響

- **CLI**：不變。CLI 用自己的指令樹解析，`--help` 文字、usage 行（仍是 `[OPTIONS]`）、人眼輸出、`--json` 與 exit code 都維持位元級一致。
- **`agentTool.description`、`agentToolDescription()` 的回傳字串**：刻意變更。動詞清單每一行的用法部分改變；動詞的集合、順序、每行的一行說明、`Verbs:` 之前的其餘用法句子不變。自己解析這個字串的宿主（例如以 `[OPTIONS]` 當分隔）要調整；只把它交給模型的宿主不用動。
- **dispatch 的 `--help`**：刻意變更。原本 Promise 以 Error 拒絕（`code` 為 `invalid_argv`、`message` 是說明文字）；現在解析為 `{ output }`。以 `catch` 取說明文字的宿主改成讀結果的 `output`。用法錯誤（不認得的旗標、缺參數、缺子動詞）仍然以 `invalid_argv` 拒絕，訊息不變。
- **回歸對照**：`crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts` 釘住舊行為的一個測試、`crates/adapters/speclink-verbs/src/tool.rs` 與 `crates/adapters/speclink-node/__test__/agent-tool.spec.ts` 解析動詞清單的測試輔助函式，同批更新。render golden 與 CLI 測試不受影響。
- **版號**：`@speclink/engine` 發 minor 版，更新日誌寫明上面兩項。

### 三種形態

| 形態 | 工具說明列出旗標 | dispatch 的 `--help` 回成功 |
| --- | --- | --- |
| 本機 repo | 可用：`agentTool` 與 `agentToolDescription` 與形態無關 | 可用：`engine.dispatch` |
| 連到遠端的 checkout | 不適用：這個形態經 CLI 操作，CLI 不用工具說明 | 不適用：CLI 的 `--help` 本來就印到 stdout、exit code 0，不經 dispatch |
| 沒有本機規格檔的內嵌宿主 | 可用 | 可用：`host.dispatch` 與 `beforeCommand` 的 `read` |

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `node-sdk`: 「dispatch 的輸入輸出契約」的 `--help` 由拒絕改成回傳 `{ output }`；「Agent 工具定義的匯出」的用法說明加上 `--help` 的結果在 `output`；新增兩條需求——dispatch 的說明文字請求（三個入口的行為）、工具說明每個動詞列出旗標

## Impact

- Affected specs: `node-sdk`（修改）
- Affected crates: `speclink-verbs`（工具說明的產生）、`speclink-node`（dispatch 的三個入口）；`speclink-core`、`speclink-host`、`speclink-cli`、`speclink-server`、apps/desktop 不改
- Affected code:
  - Modified:
    - crates/adapters/speclink-verbs/src/tool.rs
    - crates/adapters/speclink-node/src/lib.rs
    - crates/adapters/speclink-node/src/host.rs
    - crates/adapters/speclink-node/index.d.ts
    - crates/adapters/speclink-node/__test__/agent-tool.spec.ts
    - crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
