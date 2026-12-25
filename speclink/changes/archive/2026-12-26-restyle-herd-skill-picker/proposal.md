## Why

技能跳窗的排法和設計稿不同，而且正在看一個 agent 時，不能把指令交給它自己填完再送：現有的做法是按下就直接送出，在忙的 agent 又不能選。使用者想把 `/speclink-…` 先放進眼前的輸入區，自己補幾個字再按 Enter。

目標使用者是用 Speclink Herd 開工、跑品質關卡與收尾的開發者，對應規劃、實作、品質與收尾四個階段。

來源是討論 `herd-match-design` 的 cut 5（使用者 14 點要求的第 8、9 點）。

## What Changes

- 主區是 agent 時，跳窗多一顆「放到輸入框 ↩」：指令放進它的輸入區、不送出，焦點移到終端機，由使用者自己按 Enter。旁邊是「開新的 agent 並開工 ⌘↩」
- 不能放的時候按鈕停用並寫出原因：它在等使用者回答、終端機正在重新連線、裡面的程式收到換行就會送出，或選了好幾個變更。它正在工作時可以放
- 移除「交給現有的 agent」清單。要交給別的 agent，先點進它再打開跳窗
- 上面一列是「Speclink」「我的技能」與給哪一種 agent；左邊用指令名（`discuss`、`apply`）、分組有色點、右邊寫能搭配幾個，「專案」組收成一行；右邊用中文說明用途；下面是會送出的指令與按鈕
- ⌘↩ 一律是開新的 agent，↩ 一律是放到輸入框

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位或技能。跳窗的規則仍用 Herdr 面板的，面板自己的跳窗不變。共用元件只多了可以省略的樣子，Speclink Desktop 與 Server 後台的外觀不變。沒有新增引擎命令、動詞、文件種類或技能步驟，所以沒有三種形態的差別。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-skill-picker`: 「從三個地方打開技能跳窗」補上放進輸入區之後焦點到終端機；「依用途分組的 Speclink 技能」照新的排法；「選擇交給哪個 agent」與「一次對好幾個變更執行」拿掉現有 agent 的清單，選好的那一種不能開時不改開別種；新增「把指令放到目前的 agent」「跳窗的按鍵」
- `herd-terminal`: 「按鍵和在 Herdr 裡一致」補上在別的地方按著、移到終端機才放開的鍵，重複的那幾下不送給程式

## Impact

- Affected specs: `herd-skill-picker`、`herd-terminal`
- Affected code:
  - Modified:
    - apps/herd/src/App.tsx
    - apps/herd/src/panelRules.ts
    - apps/herd/src/skillPicker.ts
    - apps/herd/src/work.ts
    - apps/herd/src/shortcuts.ts
    - apps/herd/src/terminal/keys.ts
    - apps/herd/src/components/SkillPicker.tsx
    - apps/herd/src/components/SkillList.tsx
    - apps/herd/src/components/MySkills.tsx
    - apps/herd/src/components/OptionList.tsx
    - apps/herd/src/components/CheckRow.tsx
    - apps/herd/src/components/StepButton.tsx
    - apps/herd/src/components/ProjectBar.tsx
    - apps/herd/src/components/WriteManual.tsx
    - apps/herd/src/i18n/messages.ts
    - apps/herd/src/__tests__/skillPicker.test.tsx
    - apps/herd/src/__tests__/mySkills.test.tsx
    - apps/herd/src/__tests__/panelRules.test.ts
    - apps/herd/src/__tests__/terminalKeys.test.ts
    - packages/ui/src/components/ui/button.tsx
    - packages/ui/src/components/ui/kbd.tsx
    - packages/ui/src/components/ui/tabs.tsx
    - packages/ui/src/index.ts
    - speclink/LANGUAGE.md
  - New:
    - apps/herd/src/components/TopTabs.tsx
  - Removed: (none)
- Affected crates and apps: 前端 workspace `@speclink/herd` 與 `@speclink/ui`。不新增相依
- 相依：`restyle-herd-sidebar` 先做，跳窗裡的 agent 標誌用它的彩色標誌
