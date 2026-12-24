## Why

在 worktree 內跑完品質關卡、蓋好章，再合併回主分支之後，章可能變成無效，兩道關卡要從第一輪重跑。章記的是整個檔的內容，所以只要主分支也改過同一個檔，即使 git 合併沒有衝突、這個變更自己的修改一個字都沒變，封存仍會被拒絕。已用拋棄式 repo 重現：變更改第 5 行、主分支改第 35 行，零衝突合併後封存被擋。

合併有衝突時更花時間：`/speclink-worktree-merge` 目前遇到衝突就中止並交回給使用者，解完還要整套重跑。近一個月 57 次合併約有 9 次因衝突停下，使用者每次都要 AI 代為解決。

使用者因此繞開這條路：兩個專案裡走 worktree 又蓋過章的 59 個變更，有 58 個是先合併才蓋章，worktree 內就不能把品質關卡做完。

這個變更來自討論 sdd-workflow-friction 的 cut 3。目標使用者是同時推多個變更的開發者，情境是 worktree 內品質關卡已完成、要合併回主分支的階段。

## What Changes

- 新增本機指令 `speclink review carry <change> --base <rev> --stamped <rev> [--json]`：合併時核對章涵蓋的每個檔，把還站得住的章更新到新的內容，並記下這個章是合併時沿用的。
  - 檔案內容沒變：章照舊有效，不寫入。
  - 主分支也改過同一個檔，但這個變更加入與刪除的內容和蓋章時相同：更新該檔的指紋。
  - 檔案已由兩站在合併複查裡重新檢查過：更新該檔的指紋，並消耗複查工單。
  - 合併時多改到章沒涵蓋的檔（例如主分支把檔搬走）：也列為要複查。
  - 其他情況：不寫入任何資料，列出哪些檔要複查，以非零結束。
- `/speclink-worktree-merge` 改為：
  - 有衝突時由代理在 worktree 內解決、跑建置與受影響的測試、檢查 git 不會報但合起來會壞的地方，再說明每個檔怎麼解。兩邊的意圖真的矛盾時才問使用者。
  - 有章時在合併進主分支之前核對；需要時只對指出的檔做一輪複查。
  - 主分支只接受已核對過的結果，一律以 fast-forward 落地；主分支在過程中又前進時重做一次。
- `/speclink-review`、`/speclink-verify`、`/speclink-quality` 新增「合併複查」：只檢查指定的檔，通過就交回合併流程，不停下詢問、不自己蓋章。
- 章的狀態輸出新增選填欄位 `carriedAt`：章在合併時沿用的時間。
- `/speclink-quality` 在 worktree 內開跑前，若主分支也改過相同的檔，不再停下要使用者先 rebase，只列出這些檔並說明合併時會核對。其他分支照舊停下。
- 合併中途停下時，不論停在解衝突、測試、複查或落地之後，重新執行 `/speclink-worktree-merge` 就能接著做；進度記在本機的 git 參照，完成後刪除。重跑時一律先測試。

## Capabilities

### New Capabilities

（無。第 3 步掃描到的相關既有規格是 change-diff-scope、review-station、verify-station、worktree-merge-skill、quality-skill、verb-contract 與 client-protocol；章的有效性、範圍計算與合併流程都已有條文，這次是補上合併這一段。）

### Modified Capabilities

- `change-diff-scope`: 新增 `review carry` 的核對規則與指令契約。
- `review-station`: 審查章可在合併時沿用，記下沿用時間並累加複查輪數。
- `verify-station`: 驗證章的對應規則。
- `verb-contract`: 已蓋章關卡的 `--json` 輸出新增選填的 `carriedAt`。
- `client-protocol`: 線上關卡欄位新增選填的 `carriedAt`。
- `command-runtime`: 只能在 CLI 端執行的動詞清單加上 `review carry`。
- `node-sdk`: dispatch 拒絕的動詞清單加上 `review carry`。
- `worktree-merge-skill`: 衝突改由代理解決；合併前核對章；一律 fast-forward 落地。
- `review-skill`: 新增合併複查呼叫。
- `verify-skill`: 新增合併複查呼叫。
- `quality-skill`: 新增合併複查的編排；worktree 內的主分支比對不再停下。
- `user-documentation`: 工作流程文件寫明 worktree 內蓋的章在合併後的三種結果。

## Impact

- 影響的 crate：
  - speclink-host：以 git 核對合併前後的內容。
  - speclink-core：更新章、章的狀態欄位、技能原稿、資產版號與 golden。
  - speclink-verbs：動詞的參數解析與輸出文字。
  - speclink-cli：收集本機事實並接線。
  - speclink-protocol、speclink-remote：線上欄位 `carriedAt`。
  - speclink-server、桌面 app 不改行為。
- CLI 指令：`speclink review carry <change> --base <rev> --stamped <rev> [--json]`，不讀 stdin。exit 0 是已沿用或不需要更新；非零是需要複查、參數錯誤或沒有章。
- 影響的技能：speclink-worktree-merge、speclink-quality、speclink-review、speclink-verify，所有產生技能檔的工具都適用；`speclink update` 後生效。speclink-worktree-merge 只在 worktree 設定開啟時產生。speclink-apply-with-worktree 只改一句說明（合併時的衝突不再是使用者處理），步驟不變。
- 三種形態：
  - 本機 repo：全部可用。
  - 連到遠端的 checkout：衝突由代理解決可用；`review carry` 這次不做，指令以非零結束並說明原因。遠端專案封存時沒有工作目錄可讀，不比對檔案內容，合併不會讓封存被擋，所以沒有這個斷點。已知缺口：封存前自行比對指紋的宿主仍會看到內容不同。
  - 沒有本機規格檔的內嵌宿主：不適用，`review carry` 需要本機的 git 與工作目錄，經 `host.dispatch` 執行會被拒絕，和 `review prepare` 相同。
- 相容性影響：
  - 沒有沿用過的章，`--json`、人眼輸出與線上回應維持位元級不變；沿用過的章多一個 `carriedAt`。
  - metadata 新增選填的 `reviewed_carried_at` 與 `verified_carried_at`；舊版引擎讀到會忽略。
  - `/speclink-worktree-merge` 不再留下合併節點，也不再在衝突時直接停下。
- 不涉及設定欄位。
- Affected specs: change-diff-scope、review-station、verify-station、verb-contract、client-protocol、command-runtime、node-sdk、worktree-merge-skill、review-skill、verify-skill、quality-skill、user-documentation
- Affected code:
  - New:
    - crates/host/speclink-host/src/stamp_carry.rs
    - crates/adapters/speclink-cli/tests/it/stamp_carry.rs
  - Modified:
    - crates/host/speclink-host/src/lib.rs
    - crates/host/speclink-host/src/change_diff.rs
    - crates/host/speclink-host/src/http/wire.rs
    - crates/host/speclink-host/tests/station_wire.rs
    - crates/engine/speclink-core/src/quality/station.rs
    - crates/engine/speclink-core/src/quality/station/tests.rs
    - crates/engine/speclink-core/src/lifecycle/model.rs
    - crates/engine/speclink-core/src/lifecycle/change_schema.rs
    - crates/engine/speclink-core/src/lifecycle/tasks.rs
    - crates/engine/speclink-core/src/teststore.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/assets/skills/worktree-merge.md
    - crates/engine/speclink-core/assets/skills/apply-worktree-post.md
    - crates/engine/speclink-core/src/workspace/skills.rs
    - crates/engine/speclink-core/assets/skills/quality.md
    - crates/engine/speclink-core/assets/skills/review.md
    - crates/engine/speclink-core/assets/skills/verify.md
    - crates/engine/speclink-core/assets/skills/station-shared.md
    - crates/engine/speclink-core/tests/it/skill_verbization.rs
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/protocol/speclink-protocol/src/query.rs
    - crates/protocol/speclink-remote/src/convert.rs
    - crates/adapters/speclink-verbs/src/families/station.rs
    - crates/adapters/speclink-verbs/src/families/mod.rs
    - crates/adapters/speclink-verbs/src/render/station.rs
    - crates/adapters/speclink-verbs/src/tool.rs
    - crates/adapters/speclink-cli/src/verbs/station.rs
    - crates/adapters/speclink-cli/tests/it/main.rs
    - crates/adapters/speclink-cli/tests/it/show_detail.rs
    - crates/adapters/speclink-node/index.d.ts
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - crates/adapters/speclink-node/__test__/agent-tool.spec.ts
    - crates/adapters/speclink-node/__test__/render.spec.ts
    - docs/workflow.md
    - docs/workflow.zh-TW.md
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
    - docs/product-status.md
    - docs/product-status.zh-TW.md
    - speclink/specs/worktree-merge-skill/spec.md
  - Removed: （無）
- crates/engine/speclink-core/tests/golden 底下的技能快照與本 repo 各工具的技能檔會一併重新產生。
- 前置變更：workflow-stage-chaining 改同一份 quality 原稿。
