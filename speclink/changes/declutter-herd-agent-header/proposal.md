## Why

在 Speclink Herd 裡進入一個 agent 時，終端機卡與右欄的標題列並排在最上面，同一件事寫了好幾次：變更的名稱出現三次（粗體名稱、標籤選單、右欄標題），前兩個還互搶位置，都被截成「engine-…」；「實作」和「工作中」說的都是 agent 的狀況，中間卻隔著三顆按鈕；兩顆複製圖示長得一樣，一顆複製編號、一顆複製名稱。

目標使用者是用 AI agent 開發、以 Speclink Herd 同時看好幾個 agent 的開發者；情境是切到某個 agent、確認它是誰與做到哪裡的時候，實作、品質關卡與寫提案都會遇到（`speclink-apply`、`speclink-quality`、`speclink-propose`）。

## What Changes

- 終端機卡的標題列只講 agent，右欄的標題列只講變更或討論。右欄的標題正在寫 agent 標記的那一個時，終端機卡上方不寫名稱；其他時候照舊寫，和左欄相同
- 換標記的選單併進名稱：名稱後面有小箭頭，按名稱打開選單。名稱在哪一邊，選單就在哪一邊；獨立的標籤按鈕拿掉
- 正在做的事與狀態寫在一起，緊接在編號後面，例如「實作 · 工作中」；放不下時先截短正在做的事，狀態一直完整
- 編號改用和左欄相同的小標籤，按它就複製編號；旁邊的複製圖示拿掉
- 「中斷」只在 agent 工作中時出現，不再一直占著位置
- 在選單選了一項，或拿著焦點的「中斷」消失之後，鍵盤焦點回到終端機

不改的：返回鈕、圖示、工作資料夾什麼時候寫、打開資料夾、打開與收起右欄、關閉，以及右欄的複製名稱、階段標籤與右邊的按鈕。

## Capabilities

### New Capabilities

（無）

### Modified Capabilities

- `herd-terminal`: 名稱在右欄已經寫出時不重複；狀態接在正在做的事後面；編號本身是複製的按鈕；「中斷」只在工作中出現；換標記的選單在名稱上
- `herd-side-detail`: 右欄標題寫 agent 標記的那一個時，名稱是換標記的選單

## Impact

- Affected specs: herd-terminal、herd-side-detail
- 既有規格掃描：終端機卡上方的內容在 `herd-terminal`，右欄在 `herd-side-detail`，都已經有規格，不需要新的 capability。`herd-app` 規定名稱與正在做的事從哪裡來、放不下時不寫資料夾，這些都不變，不必改。`herd-document-pages` 的「在右欄查規格和手冊」與 `herd-board` 卡片上的選單不變；`herd-agent-lifecycle` 的關閉按鈕也不變
- 只影響 apps/herd 的前端。不動 `speclink-herd-core`、`packages/ui`、Speclink Desktop、引擎、CLI、Server、技能與設定欄位
- 相容性：沒有 CLI 指令或 `--json` 輸出改變。使用者的習慣會變：換標記從標籤按鈕改成按名稱，複製編號從圖示改成按編號，狀態從右上角移到編號後面
- 需求來自討論 `herd-terminal-header-declutter`。它改掉 `herd-match-design` 的一項決定（終端機卡的標題列維持原樣）：那次是在決定要不要照設計稿改，之後左邊加了返回鈕、右欄變成預設打開，重複才變得明顯
- Affected code:
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/TerminalRow.tsx
    - apps/herd/src/components/WorkMenu.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/terminalCard.test.tsx
    - apps/herd/src/__tests__/workMenu.test.tsx
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/lookupPanel.test.tsx
  - New: （無）
  - Removed: （無）
