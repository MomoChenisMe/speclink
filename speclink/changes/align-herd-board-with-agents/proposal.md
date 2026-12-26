## Why

在 Speclink Herd 裡，同一個 agent 在三個地方的說法不同：寫完提案停下來的 agent，左欄與右欄都寫著它做的變更，看板上那張變更卡卻沒有它，看起來像沒有人碰過。另外，agent 有標記時右欄只能看那一項，想看別的工作就要離開終端機；終端機卡左上角的返回鈕寫的是「看板」，和右欄從清單打開一項時的「‹ 看板」同名、同一排，去的地方卻不同。

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個 agent 的開發者；情境是寫完提案、決定下一步做哪一個的時候（`speclink-propose`、`speclink-apply`、`speclink-apply-with-worktree`）。

## What Changes

- 看板的變更卡列出寫完提案停下來的 agent，和左欄用同一套歸屬：討論還有刀沒轉出時算在討論上，否則算在它標記的變更上。路線圖、手動驗收與整頁詳情列出的 agent 跟著相同
- 列出來的這種 agent 不算在做那個變更：「開工」照舊開新的 agent，在等哪些變更照舊寫出來
- 右欄的標題列多一顆「看板清單」的切換圖示，排在「查規格和手冊」左邊，樣子與行為相同。按下換成看板清單，再按一下回到按之前的那一項，終端機與標記都不動
- agent 有標記時也看得到看板清單。從清單點它自己標記的那一項等於切回去；點別的項目照原本的做法打開。標記換成別的時，右欄換成新的那一項
- 拿掉右欄左上角的「‹ 看板」，改用同一顆切換圖示回去
- 終端機卡左上角改成只有房子圖示，不寫字；按下後和現在相同，回到專案上次選的檢視。滑鼠提示與報讀名稱寫出專案與會停在哪裡，例如「回到 acme-web 的看板」

不改的：誰會收到下一步、「主資料夾一次只做一個變更」、整批開工，以及看板清單裡的分組、卡片與按鈕。

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `herd-board`: 變更卡列出寫完提案停下來的 agent，並寫明它不算在做這個變更
- `herd-side-detail`: 右欄可以在看板清單與正在看的一項之間切換；agent 有標記時也看得到清單；左上角的返回鈕拿掉
- `herd-document-pages`: 關掉「查規格和手冊」時回到打開之前的內容，也包括 agent 有標記時切換出來的看板清單
- `herd-terminal`: 終端機卡左上角的返回鈕只有房子圖示
- `herd-project-page`: 從終端機卡回到沒有 Speclink 的專案時，寫法跟著改成房子圖示

## Impact

- Affected specs: herd-board、herd-side-detail、herd-document-pages、herd-terminal、herd-project-page
- 既有規格掃描：誰列在卡片上在 `herd-board`「卡片寫出誰在做」，「算在討論上」在 `herd-app`，右欄在 `herd-side-detail`，返回鈕在 `herd-terminal`，都已經有規格，不需要新的 capability。`herd-app` 的歸屬規則、`herd-start-work` 的「把工作交給旁邊閒著的 agent」與 `herd-roadmap`、`herd-manual-checks`、`herd-detail-pages` 的條文都不變
- 只影響 apps/herd 的前端。Herdr 面板共用的 `integrations/herdr/mods/speclink/model.js` 不動，所以 Herdr 裡的面板維持原樣。不動 `speclink-herd-core`、`packages/ui`、Speclink Desktop、引擎、CLI、Server、技能與設定欄位
- 相容性：沒有 CLI 指令或 `--json` 輸出改變。使用者的習慣會變：從清單打開一項之後，回去的按鈕從左上角移到右上角；終端機卡左上角不再有字
- 需求來自討論 `herd-board-links-and-branch`。依賴變更 `declutter-herd-agent-header`：它改了同一段右欄的規格，也讓終端機卡判斷右欄的標題寫的是不是標記的那一個
- Affected code:
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/panelRules.ts
    - apps/herd/src/sideBoard.ts
    - apps/herd/src/work.ts
    - apps/herd/src/components/AgentFooter.tsx
    - apps/herd/src/components/BackButton.tsx
    - apps/herd/src/components/LookupPanel.tsx
    - apps/herd/src/components/SideBoard.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/SideFrame.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/ManualChecksPage.tsx
    - apps/herd/src/views/RoadmapPage.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/board.test.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/roadmap.test.tsx
    - apps/herd/src/__tests__/manualChecks.test.tsx
    - apps/herd/src/__tests__/sideBoard.test.tsx
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/sideWidth.test.tsx
  - New: （無）
  - Removed: （無）
