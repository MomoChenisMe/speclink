## Why

進入 agent 之後只看得到終端機。agent 問「這樣改可以嗎」時，使用者要看提案、規格或品質關卡的發現才答得出來，卻得離開終端機去找。

目標使用者是在終端機和 agent 對話的開發者，影響討論、實作與品質關卡三個階段：一邊看內容一邊回答，不必切換畫面。

## What Changes

- agent 在做變更或討論時，終端機右邊顯示它的詳情；換標籤時右欄跟著換。其他終端機維持整個寬度
- 右欄用 Desktop 詳情頁的元件，只重排成一欄：文件清單橫放在上面、拿掉閱讀卡的外框、數字磚只留在任務與品質、做完的任務群組收成一行
- 任務頁標出 agent 正在做哪一項；手動任務的提示輪到使用者時才出現
- 審查與驗證合成「品質」一頁，嚴重的在前面
- 討論的右欄是結論、過程、背景、變更四份
- 最下面固定一列：誰在做、做完接什麼、下一步的按鈕
- 右上角放大成整頁詳情，左上角縮回來
- 選一段文字，可以連同出處放進終端機的輸入區，由使用者補一句話再送出
- 視窗打開時改成 1440×900，不必調整就看得到右欄；螢幕放不下時縮到可用的範圍內，最小尺寸不變

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。Desktop 詳情頁的版面、外觀與行為不變；一欄的排法是同一個元件的第二種版面，Desktop 不使用。沒有新增引擎命令、動詞、文件種類或技能步驟；只支援規格在本機的專案，規格在團隊伺服器上的專案這次不做（已知缺口，屬於公開版那一步）。

## Capabilities

### New Capabilities

- `herd-side-detail`: Speclink Herd 終端機旁邊的右欄：什麼時候出現、一欄的排法、品質合成一頁、下一步的那一列、放大，以及把選到的文字交給 agent。`herd-terminal` 只管終端機本身；`herd-detail-pages` 只管整頁詳情；`desktop-app` 的詳情頁是三欄的版面；都沒有涵蓋。

### Modified Capabilities

- `herd-app`: 新增「預設視窗的大小」：打開時 1440×900，螢幕放不下時縮到可用的範圍內；「主區顯示選到的 agent 畫面」：終端機卡放不下時不寫工作資料夾
- `herd-detail-pages`: 「回到原本的地方」：從終端機旁邊打開的整頁，左上角寫「終端機」，回到那個 agent
- `herd-terminal`: 「終端機大小跟著正在操作的視窗」：旁邊有右欄時，終端機填滿右欄以外的部分

## Impact

- Affected specs: 新增 `herd-side-detail`；修改 `herd-app`、`herd-detail-pages`、`herd-terminal`
- Affected code:
  - New:
    - packages/ui/src/components/QualityDoc.tsx
    - packages/ui/src/components/FindingRow.tsx
    - packages/ui/src/components/QualityStamp.tsx
    - packages/ui/src/components/DetailMenu.tsx
    - packages/ui/src/__tests__/qualityDoc.test.tsx
    - packages/ui/src/__tests__/detailColumn.test.tsx
    - apps/herd/src/components/SideDetail.tsx
    - apps/herd/src/components/WorkBar.tsx
    - apps/herd/src/components/SendSelection.tsx
    - apps/herd/src/components/RevertChange.tsx
    - apps/herd/src/__tests__/openBeside.tsx
    - apps/herd/src/__tests__/sideDetail.test.tsx
    - apps/herd/src/__tests__/sendSelection.test.tsx
  - Modified:
    - packages/ui/src/index.ts
    - packages/ui/src/i18n.tsx
    - packages/ui/src/components/DetailShell.tsx
    - packages/ui/src/components/ChangeDetailPage.tsx
    - packages/ui/src/components/DiscussionDetailPage.tsx
    - packages/ui/src/components/SpecDetailPage.tsx
    - packages/ui/src/components/ArchivedDetailPage.tsx
    - packages/ui/src/components/TaskList.tsx
    - packages/ui/src/components/TicketView.tsx
    - packages/ui/src/components/RoundsDoc.tsx
    - packages/ui/src/components/changeDocSummary.tsx
    - packages/ui/src/components/ui/tabs.tsx
    - packages/ui/src/__tests__/taskList.test.tsx
    - apps/herd/src/App.tsx
    - apps/herd/src/detail.ts
    - apps/herd/src/work.ts
    - apps/herd/src/board.ts
    - apps/herd/src/panelRules.ts
    - apps/herd/src/components/TerminalCard.tsx
    - apps/herd/src/components/TerminalView.tsx
    - apps/herd/src/components/NextStep.tsx
    - apps/herd/src/components/DetailHeader.tsx
    - apps/herd/src/views/BoardView.tsx
    - apps/herd/src/views/ChangePage.tsx
    - apps/herd/src/views/DetailPage.tsx
    - apps/herd/src/views/DiscussionPage.tsx
    - apps/herd/src/__tests__/openTerminal.ts
    - apps/herd/src/terminal/paste.ts
    - apps/herd/src/terminal/session.ts
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src-tauri/tauri.conf.json
    - scripts/release/delivery-gate.test.mjs
  - Removed: (none)
