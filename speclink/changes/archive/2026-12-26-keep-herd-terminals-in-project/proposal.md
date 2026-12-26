## Why

透過 AI agent 開發的人在 Speclink Herd 裡開終端機，切到清單以外的資料夾執行 agent 時，那一列會從左欄消失，主區改寫「已經結束」。agent 其實還在執行，常常正停在信任資料夾的詢問等使用者回答，卻再也看不到它。

原因是終端機屬於哪個專案只看目前的資料夾。同一個原因也讓 flockbell 分錯類：只有從「＋」開的帶著 Speclink Herd 的來源標籤，由 agent 再開的、從 Herdr 開的都沒有，左欄看得到，flockbell 卻算成 Herdr。

## What Changes

- 終端機離開清單上的專案時，留在原本的專案底下，主區與選取不變。資料夾在清單上的另一個專案時，照舊移過去，左欄多捲到看得見它
- 左欄列出的終端機，不論從哪裡開的，Speclink Herd 都補上三個 hc 標籤：屬於哪個專案（新的 `speclink-herd.project`）、`flockbell.source`、`flockbell.open`。別的 app 的來源標籤不改
- 由專案裡的終端機在別的資料夾開的背景程式，縮排在開它的那個底下；以前不列出
- 只有終端機真的結束時才說「已經結束」；它還在執行、只是專案不在清單上時，照實說明並寫出它在哪個資料夾
- 暫時問不到終端機在哪個資料夾時（例如正在執行 `sudo`），留在標籤寫的專案，不會跳回最早開啟的那一個
- 目前的資料夾不在所屬專案裡的 agent，不算在做那個專案的工作：右欄不出現，看板的卡片不列它，指令不能放給它，進度不交給 flockbell
- 重新打開剛關掉的 agent 時，回到原本的專案底下

使用情境是 `/speclink-apply` 等實作階段同時開好幾個 agent 時，以及在新的資料夾試用 agent 時。

相容性影響：

- 不改任何 `speclink` 指令、`--json` 輸出、專案的設定欄位或產生的技能，所以沒有三種形態的差別
- 專案清單的檔案格式不變；既有的終端機在下次打開 app 時補上標籤
- 從 Herdr 開、資料夾在清單的專案裡的 agent，flockbell 會改列在 Speclink Herd，點下去打開 Speclink Herd；`herdr.space` 不動，Herdr 仍看得到它們
- flockbell 不必改：它本來就先看 `flockbell.source`

既有規格的查核：`herd-app` 的「左欄依專案列出 agent 與終端機」、`herd-core-connection` 的「終端機清單保持最新」與 `herd-notifications` 只提到「清單上的專案的終端機」，歸屬的定義改了之後仍然成立，不必修改。`herd-agent-lifecycle` 的「重新打開剛關掉的 agent」已寫明以原本的標籤打開。`herdr-work-labels` 的邊界是 Herdr 面板的 hook，不管這三個標籤。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-app`: 歸屬的判定加上標記與開它的終端機；新增終端機換專案時主區跟著它、只有真的結束才說已經結束、離開專案資料夾的 agent 不算在做專案的工作
- `herd-agent-lifecycle`: 開的時候多帶專案的標籤；新增為左欄列出的終端機補上標籤、重新打開的 agent 回到原本的專案
- `herd-board`: 卡片不列出離開專案資料夾的 agent
- `herd-side-detail`: 離開專案資料夾的 agent 旁邊沒有右欄
- `herd-skill-picker`: 指令不能放給離開專案資料夾的 agent
- `herd-terminal`: 離開專案資料夾的 agent 沒有換變更的選單
- `herd-start-work`: 離開專案資料夾的 agent 不把進度交給 flockbell

## Impact

- Affected specs: `herd-app`、`herd-agent-lifecycle`、`herd-board`、`herd-side-detail`、`herd-skill-picker`、`herd-terminal`、`herd-start-work`
- Affected code（`speclink-herd-core` 與 `apps/herd`；不動引擎、CLI、`packages/ui` 與 Speclink Desktop）：
  - New: apps/herd/core/src/labels.rs
  - New: apps/herd/core/src/labels/tests.rs
  - New: apps/herd/src/notShown.ts
  - Modified: apps/herd/core/src/alerts/tests.rs
  - Modified: apps/herd/core/src/board.rs
  - Modified: apps/herd/core/src/board/tests.rs
  - Modified: apps/herd/core/src/flockbell/tests.rs
  - Modified: apps/herd/core/src/hc.rs
  - Modified: apps/herd/core/src/launch.rs
  - Modified: apps/herd/core/src/launch/tests.rs
  - Modified: apps/herd/core/src/lib.rs
  - Modified: apps/herd/core/src/link.rs
  - Modified: apps/herd/core/src/link/tests.rs
  - Modified: apps/herd/core/src/projects.rs
  - Modified: apps/herd/core/src/projects/tests.rs
  - Modified: apps/herd/core/src/reopen.rs
  - Modified: apps/herd/core/src/reopen/tests.rs
  - Modified: apps/herd/core/src/rows.rs
  - Modified: apps/herd/core/src/tests.rs
  - Modified: apps/herd/core/src/work.rs
  - Modified: apps/herd/core/src/work/tests.rs
  - Modified: apps/herd/src-tauri/src/lib.rs
  - Modified: apps/herd/src/__tests__/newAgent.test.tsx
  - Modified: apps/herd/src/__tests__/openApp.tsx
  - Modified: apps/herd/src/__tests__/panelRules.test.ts
  - Modified: apps/herd/src/__tests__/projectColumn.test.tsx
  - Modified: apps/herd/src/__tests__/sideBoard.test.tsx
  - Modified: apps/herd/src/__tests__/sideDetail.test.tsx
  - Modified: apps/herd/src/__tests__/skillPicker.test.tsx
  - Modified: apps/herd/src/__tests__/startWork.test.tsx
  - Modified: apps/herd/src/__tests__/terminalCard.test.tsx
  - Modified: apps/herd/src/App.tsx
  - Modified: apps/herd/src/components/ProjectColumn.tsx
  - Modified: apps/herd/src/components/SkillPicker.tsx
  - Modified: apps/herd/src/components/TerminalCard.tsx
  - Modified: apps/herd/src/components/TerminalRow.tsx
  - Modified: apps/herd/src/herdState.ts
  - Modified: apps/herd/src/i18n/messages.ts
  - Modified: apps/herd/src/launcher.ts
  - Modified: apps/herd/src/panelRules.ts
  - Removed: (none)
