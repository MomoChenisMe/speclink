## Why

討論結論的一刀在提案時常被拆成幾個變更，或用了和結論不同的名稱。這些變更都已經建立，討論的 `promoted_to` 也有它們的名稱，但是 `speclink plan`、Server 的討論詳情與 Speclink Desktop 的刀卡仍然把那一刀列為尚未轉出，因為判斷只看結論粗體裡的名稱在不在 `promoted_to`。使用者看到「還有兩刀沒有轉出」，其實內容都轉出了。

今天唯一的修法是重新下結論、把粗體改成實際的名稱。這會讓這份討論轉出、還在進行中的每一個變更都被標成待重新反映（實測一次 6 個），之後要對每個變更各執行一次 `speclink discuss seal`，即使決定的內容完全沒有變。進行中的變更在 worktree 時，seal 還寫不到 worktree 的副本。

受影響的人：透過 AI agent 開發、用一份討論分幾刀落地的開發者，以及在看板與 `plan` 上追進度的 PO 與 PM。對應的流程階段是 propose（從討論轉出變更），技能是 propose、discuss 與 improve。來源討論 cut-rename-stays-unpromoted 裁定：判斷規則不變，新增一個只改一刀粗體名稱的動詞，propose 技能在名稱對不上時帶著做完對應。

掃過的相關正式規格：change-plan（「plan 列出討論結論中尚未轉出的刀」規定判斷與解析，這次不改）、discussion-docs（討論動詞、「討論重新結論標記已反映變更待重新反映」，這次不改後者）、server-verb-api（端點）、propose-skill（「從討論轉出最後一刀時帶 --last」，這次不改它）、discuss-skill、improve-skill（結論範本）、client-protocol（分刀各欄，這次不改）。

## What Changes

- 新增動詞 `speclink discuss set-cut <slug> <cut> <change>...`：把結論裡指定那一刀粗體內的變更名稱換成給定的完整名單。
  - `<cut>` 是那一刀的編號，寫法和結論裡的一樣（例如 `"cut 3"`、`"第 2 刀"`、`刀二`）；比對時不分英文大小寫、忽略空白。`<change>` 至少一個，每個都要通過 `new change` 的名稱檢查；重複的名稱只留第一個。
  - 只改寫那一刀列點首行的粗體：拿掉粗體裡原有的變更名稱，在粗體尾端依序寫入新名單。刀編號、範圍句、粗體之後的文字都不動。名稱原本寫在粗體之後的刀也適用，執行後名稱進粗體。兩個被拿掉的名稱之間只有標點與空白時（例如 `、`），這段也一併拿掉；但拿掉會改變那一刀的編號、範圍句或說明時保留（品質關卡之後補上）。
  - 記錄的其他部分逐位元不變（frontmatter、背景、各輪、結論的其他行）。不寫任何變更的 metadata，所以不會把變更標成待重新反映。不動 `hold`、`status`、`promoted_to`。
  - 不要求名稱已在 `promoted_to`：可以先宣告「這一刀是 b、c、d」再逐一建立，建立到一半時 `plan` 列出還沒建立的那幾個。
  - 名單和粗體裡現有的名稱完全相同時不寫入、不發事件，exit code 仍是 0。
  - 人眼輸出兩行：`✓ Set <cut> of discussion <slug>: <名單>` 與 `  Was: <原本的名單>`（原本粗體內沒有名稱時是 `  Was: (none)`）；沒有改動時只有一行 `✓ <cut> of discussion <slug> already lists: <名單>`。`--json` 輸出 `{ "slug", "cut", "changes", "previousChanges", "unpromoted", "changed" }`。
  - 拒絕且零寫入：討論不存在、討論已封存（訊息指向 `speclink discuss restore <slug>`）、結論裡找不到那一刀（訊息列出結論裡有的刀編號）、同一份結論有兩把編號相同的刀、名稱不合格。沒有給任何 `<change>` 是用法錯誤。失敗時訊息走 stderr，exit code 非零。不讀 stdin。
  - 引擎命令名稱 `discuss-set-cut`，事件 `discussion-cut-set`（歸到該討論）。
- 線上格式新增端點 `POST /discussions/{slug}/set-cut`（本文 `{ "cut", "changes" }`）。CLI 連到遠端專案時經這個端點執行。
- 技能的原稿：
  - propose：以 `--from-discussion` 建立變更之前，先比對變更名稱與結論各刀粗體裡的名稱。名稱在某一刀的粗體裡時照現在的做法；名稱取代或拆開某一刀時，先執行 `discuss set-cut` 寫入那一刀的完整名單再建立變更；名稱不屬於任何一刀時照常建立，收尾摘要寫明這是結論以外的變更。結論沒有分刀時不比對。
  - discuss 與 improve：結論範本補一句，一刀預計拆成幾個變更時粗體可以寫多個名稱；discuss 另外說明名稱事後對不上時用 `discuss set-cut` 修正，不重新下結論。
  - 三支技能的原稿改動會讓內嵌資產的版本號前進，golden 與資產鎖定檔同批更新。
- 使用者文件：動詞契約文件補上這個動詞、端點與事件；流程文件補上「一刀拆成不同名稱的變更之後仍被列為尚未轉出」的處理方式；中英兩版同步。舊記錄用同一個動詞補救。

相容性影響：

- 既有動詞的人眼輸出與 `--json` 輸出不變。`plan` 的 `unpromotedCuts`、討論詳情的 `cuts` 與判斷規則都不變；`discuss conclude` 的標記規則不變。
- 引擎新增一個命令與一個事件：命令名稱與參數的 golden 刻意更新；Node SDK 的 `commandNames` 由 61 個變成 62 個，`eventNames` 由 39 個變成 40 個。
- 技能的渲染 golden 與資產版本號刻意更新；使用者執行 `speclink update` 後拿到新的技能文字。影響 propose、discuss、improve 三支技能，全部已支援的工具（claude、codex、copilot、pi、cursor）都一樣。
- 線上只新增端點，不改既有回應。新版 CLI 連到舊版 Server 執行這個動詞時，Server 回 404；CLI 以非零結束，訊息說明這台 Server 不支援這個動詞、請更新 Server（比照 `discuss restore` 的做法）。
- 這個動詞有 `--json` 形式，所以 Node SDK 的 `dispatch` 對它回傳結構化的物件（既有規則）。

三種形態：

- 本機 repo：可用。改寫 `speclink/discussions/<slug>.md` 這一個檔。
- 連到遠端的 checkout：可用，經新的端點執行。
- 沒有本機規格檔的內嵌宿主：可用，經 `host.dispatch` 執行，先問執行前掛鉤。

和來源討論結論不同的地方：動詞的最終名稱定為 `set-cut`（結論的暫定名稱是 `cut-changes`，它會被讀成「砍掉變更」）；結論範本的那一句也補進 improve 技能，因為它有同一個範本。

不涉及設定欄位。

## Non-Goals (optional)

（見 design 的 Goals / Non-Goals。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `discussion-docs`: 新增一條需求——以 set-cut 動詞改寫結論一刀的變更名稱。
- `server-verb-api`: 新增一條需求——改寫結論一刀變更名稱的端點。
- `propose-skill`: 新增一條需求——從討論建立變更前對照結論各刀的名稱。
- `discuss-skill`: 新增一條需求——結論的刀可以寫多個變更名稱，名稱對不上時以 set-cut 修正。
- `improve-skill`: 新增一條需求——結論的刀可以寫多個變更名稱。
- `node-sdk`: 修改兩條需求的數量——「SDK 匯出命令名稱清單」的 `commandNames` 由 61 個變成 62 個，「SDK 匯出事件名稱清單與資源對照」的 `eventNames` 由 39 個變成 40 個；其餘文字不變。

## Impact

- Affected specs: discussion-docs、server-verb-api、propose-skill、discuss-skill、improve-skill、node-sdk
- Affected crates: speclink-core（命令、事件、粗體改寫、技能原稿與資產版本）、speclink-verbs（解析與輸出）、speclink-protocol（請求與回應型別）、speclink-remote（用戶端方法）、speclink-host（路由、事件歸類、讀寫分類）、speclink-server（事件表與寫入路由清單）、speclink-cli（遠端分支）、speclink-node（測試）
- Affected code:
  - New:
    - crates/adapters/speclink-cli/tests/it/discuss_set_cut.rs
  - Modified:
    - crates/engine/speclink-core/src/lifecycle/discuss.rs
    - crates/engine/speclink-core/src/lifecycle/discuss/cuts.rs
    - crates/engine/speclink-core/src/lifecycle/discuss/tests.rs
    - crates/engine/speclink-core/src/lifecycle/newcmd.rs
    - crates/engine/speclink-core/src/command/mod.rs
    - crates/engine/speclink-core/src/command/describe.rs
    - crates/engine/speclink-core/src/command/typed.rs
    - crates/engine/speclink-core/src/command/tests.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/src/teststore.rs
    - crates/engine/speclink-core/assets/skills/propose.md
    - crates/engine/speclink-core/assets/skills/discuss.md
    - crates/engine/speclink-core/assets/skills/improve.md
    - crates/engine/speclink-core/tests/it/command_describe.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/golden/command-describe.json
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
    - crates/adapters/speclink-verbs/src/parse.rs
    - crates/adapters/speclink-verbs/src/inputs.rs
    - crates/adapters/speclink-verbs/src/tool.rs
    - crates/adapters/speclink-verbs/src/families/discuss.rs
    - crates/adapters/speclink-verbs/src/render/discuss.rs
    - crates/adapters/speclink-verbs/src/render/mod.rs
    - crates/protocol/speclink-protocol/src/command.rs
    - crates/protocol/speclink-remote/src/client.rs
    - crates/host/speclink-host/src/commit.rs
    - crates/host/speclink-host/src/kit.rs
    - crates/host/speclink-host/src/read_only.rs
    - crates/host/speclink-host/src/http/router.rs
    - crates/host/speclink-host/src/http/coverage.rs
    - crates/host/speclink-host/src/http/routes.rs
    - crates/host/speclink-host/tests/http_door.rs
    - crates/host/speclink-host/tests/port_dual_path.rs
    - crates/host/speclink-host/tests/event_coverage.rs
    - crates/host/speclink-host/tests/common/mod.rs
    - crates/host/speclink-server/src/api/events.rs
    - crates/host/speclink-server/tests/it/api/write_guard.rs
    - crates/adapters/speclink-cli/src/verbs/discuss.rs
    - crates/adapters/speclink-cli/tests/it/main.rs
    - crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - crates/adapters/speclink-node/__test__/handle-request.spec.ts
    - crates/adapters/speclink-node/__test__/engine.spec.ts
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - docs/workflow.md
    - docs/workflow.zh-TW.md
  - Removed: (none)
  - 另外：`speclink update` 會重新產生本 repo 已安裝的技能檔（`.claude/skills` 與 `.agents/skills` 底下的 propose、discuss、improve 等），這些是衍生物，收尾時一併提交
