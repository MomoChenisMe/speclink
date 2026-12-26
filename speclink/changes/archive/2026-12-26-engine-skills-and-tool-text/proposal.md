## Why

Agent 要用 SDK 跑完整個流程，除了執行動詞，還需要兩份文字：技能（每一步怎麼做）與工具說明（有哪些動詞、旗標怎麼寫）。這兩份現在都由宿主自己拼：`skills.render` 要宿主自己選規格在不在 checkout、有沒有 git；`agentTool` 的說明刻意不列需要 checkout 的動詞。前一刀讓 `createEngine` 能在程式碼旁邊、規格在 Server 時執行全部動詞，這兩份文字卻還停在「沒有程式碼的 Agent」：

- 工具說明沒有 `drift`、`review scope` 等動詞，還告訴模型路徑都打不開，所以模型不會用它們。
- 規格在 Server 時，宿主手上的技能來自套件的版本，和 Server 的版本可能不同。CLI 已經改成從 Server 取得。
- 實作技能會叫模型執行 `instructions --skill tdd` 與 `instructions --skill audit`，而 `createEngine` 拒絕它。

目標使用者是用 `createEngine` 給自己的 Agent 當工具的整合者；影響的是每一個階段的技能怎麼送到 Agent 手上，不是技能的內容。

這個變更來自討論 sdk-checkout-side，是最後一刀。它依賴變更 engine-remote-store。相關的正式規格是 host-kit 的「入口提供這個範圍的技能」，它不需要修改。

## What Changes

- `createEngine` 的引擎多一個方法 `engine.skills(options?)`：回傳這個環境該用的整組技能，每支有名稱、描述與全文。規格在 Server 時取自 Server，版本和 Server 相同；規格在本機資料夾時由套件產生。結果和 CLI 在同一個 checkout 安裝的技能相同。
- 引擎多一個方法 `engine.agentTool(options?)`：回傳工具定義，說明列出這個引擎能執行的全部動詞，含需要 checkout 的；不能執行的動詞與旗標不列。
- `createEngine` 的 `dispatch` 接受 `instructions --skill <名稱>`，回傳和 CLI 相同的技能原稿。
- `agentTool`、`agentToolDescription` 與 `skills.render` 不變，留給 Server 端的 Agent 與沒有引擎的呼叫端。

**三種形態下的結果**

| 形態 | 改變 |
| --- | --- |
| 本機專案 | CLI 不變。用 `createEngine` 的呼叫端多兩個方法；`instructions --skill` 從拒絕變成可以執行 |
| 連到 Server | CLI 與 Speclink Desktop 不變。用 `createEngine` 的呼叫端得到和這個專案的 CLI 使用者相同的技能 |
| 內嵌宿主 | `host.dispatch`、`agentTool` 與宿主提供給 CLI 的技能都不變；`host.dispatch` 仍然拒絕 `instructions --skill` |

**相容性影響**

- 只有新增。HTTP 契約、CLI 的輸出與技能的原稿都不變，範本的版本不用往上加。
- 唯一改掉的行為是 `createEngine` 對 `instructions --skill` 的回應：從 `invalid_argv` 的錯誤變成 `{ output }`。

**技能相關**：不改任何一支技能的內文，也不影響 Claude Code、Codex 等工具已安裝的技能檔；改變的只有 SDK 怎麼取得它們。

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `node-sdk`: 引擎提供符合自己環境的技能與工具定義；`dispatch` 的契約改成接受帶 `--skill` 的 `instructions`。
- `user-documentation`: Node SDK 文件要說明兩種角色各用哪一組技能與工具定義。

## Impact

- Affected specs: `node-sdk`、`user-documentation`
- Affected crates: speclink-verbs（工具說明依能執行的動詞產生）、speclink-checkout（由變更 shared-checkout-runner 新增；取得技能、技能原稿）、speclink-node（兩個方法與接線）、speclink-cli（印技能原稿改用共用的函式）、speclink-core（產生一組技能、讀出描述）、speclink-remote（向 Server 要一個工具的技能）、speclink-host（技能端點改用同一個產生函式）
- Affected code:
  - New:
    - `crates/adapters/speclink-node/__test__/engine-skills.spec.ts`
    - `crates/adapters/speclink-node/__test__/remote-host.ts`
    - `crates/adapters/speclink-node/__test__/tool-text.ts`
    - `crates/adapters/speclink-checkout/tests/tool_description.rs`
    - `crates/adapters/speclink-checkout/tests/skills.rs`
    - `crates/adapters/speclink-checkout/tests/skill_text.rs`
  - Modified:
    - `crates/adapters/speclink-verbs/src/tool.rs`
    - `crates/adapters/speclink-checkout/src/lib.rs`
    - `crates/adapters/speclink-checkout/src/skills.rs`
    - `crates/adapters/speclink-checkout/src/verbs/mod.rs`
    - `crates/adapters/speclink-checkout/src/verbs/instructions.rs`
    - `crates/adapters/speclink-checkout/tests/failures.rs`
    - `crates/adapters/speclink-cli/src/main.rs`
    - `crates/host/speclink-host/src/http/skills.rs`
    - `crates/protocol/speclink-remote/src/skills.rs`
    - `crates/engine/speclink-core/src/workspace/init.rs`
    - `crates/engine/speclink-core/src/workspace/skills.rs`
    - `crates/adapters/speclink-node/src/lib.rs`
    - `crates/adapters/speclink-node/src/render.rs`
    - `crates/adapters/speclink-node/src/remote_store.rs`
    - `crates/adapters/speclink-node/index.js`
    - `crates/adapters/speclink-node/index.d.ts`
    - `crates/adapters/speclink-node/__test__/agent-tool.spec.ts`
    - `crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts`
    - `crates/adapters/speclink-node/__test__/remote-engine.spec.ts`
    - `crates/adapters/speclink-node/README.md`
    - `docs/sdk-node.md`
    - `docs/sdk-node.zh-TW.md`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
    - `docs/product-status.md`
    - `docs/product-status.zh-TW.md`
    - `docs/roadmap.md`
    - `docs/roadmap.zh-TW.md`
  - Removed: （無）
