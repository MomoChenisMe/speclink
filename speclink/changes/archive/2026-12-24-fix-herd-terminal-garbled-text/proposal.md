## Problem

Speclink Herd 的終端機用久了，早先顯示過的字會變成別的字的碎片，新出現的字反而正常。文字內容沒有錯，只是畫錯；要等到之後又重畫，或重新載入視窗才會好。中文多的時候更快出現，因為中文會用到的字遠比英文多。

目標使用者是同時顧好幾個 agent 的開發者。影響最大的是討論階段（`/speclink-discuss`）：對話長、中文多，而且要往回讀先前的內容。

2026-12-24 用 Speclink Herd 真正的終端機程式在 WKWebView 裡重現：輸出約 11,500 個不同的中文字，每輪比對早先畫過的文字，75 輪裡有 34 到 41 輪畫錯，從第一次合併貼圖的那一輪開始。

## Root Cause

終端機用顯示卡繪製，靠的是 `@xterm/addon-webgl` 0.19.0。它把每個字畫一次，存在「字形貼圖」裡重複使用；顏色、粗細、斜體不同，各算一個。

- 一頁貼圖是 512×512，macOS 的 WebView 最多 16 頁。同一個視窗裡設定相同的終端機共用同一份
- 16 頁用完時，它把四頁併成一頁。其他頁往前遞補到新的位置，新增的頁從頭計算版本號
- 它靠「這個位置的版本號和上次傳的一不一樣」決定要不要重新傳給顯示卡。合併之後，換到這個位置的是另一頁，版本號卻可能剛好相同，於是沒有重傳，那一頁上的字就拿到別頁的貼圖

`apps/herd/src/terminal/session.ts` 載入這個外掛時，沒有處理貼圖合併。上游在 0.19.0 之後修正（xterm.js 的 #5883、#6042、#6043、#6055），但到 2026-12-24 為止只有測試版，npm 的正式版仍是 0.19.0。

## Proposed Solution

在貼圖用到一半（8 頁）時，讓這個視窗裡所有的終端機一起換一份新的貼圖，不讓它走到合併。使用者看不出來：畫面不閃，捲動位置、選取的文字與終端機大小都不變。

只用外掛公開的介面，不升級、不改套件，也不拿掉顯示卡繪製。各種做法的取捨見設計。

相容性影響：不改任何 `speclink` 指令、`--json` 輸出、設定欄位、技能或 Speclink Desktop 的行為。沒有新增引擎命令、動詞、文件種類或技能步驟，沒有本機、遠端、內嵌宿主三種形態的差別。

## Success Criteria

- 用真正的終端機程式輸出一萬個以上不同的中文字後，早先顯示過的每一列都和第一次畫出來時相同；同一套比對套在修正前的程式上會抓到畫錯
- 保留 8 個終端機時，切回任何一個，文字都正確
- 更換貼圖的那一刻，畫面沒有空白，捲動位置、選取的文字與終端機大小不變；程式剛好在這時開始更新整個畫面也一樣
- 畫面上有幾千種字與顏色的組合時（例如真彩色的字元圖），沒有新的輸出就不再重畫；約 3,000 種以上的組合一直捲動時，為了維持文字正確的重畫至少間隔 2 秒，停下來 3 秒內文字都正確

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `herd-terminal`: 新增兩條需求：「長時間使用後文字仍然正確」與「維持文字正確時不影響使用者」。這個能力由還沒封存的 `add-herd-terminal` 建立，所以這個變更相依於它。正典規格裡最接近的是 `herd-app` 與 `herd-core-connection`，前者只管視窗與左欄，後者只管讀取清單與事件，都沒有寫到終端機的文字要畫對

## Impact

- Affected specs: `herd-terminal`（只新增需求，不改 `add-herd-terminal` 寫的需求）
- Affected code:
  - New:
    - apps/herd/src/terminal/glyphs.ts
    - apps/herd/src/__tests__/terminalGlyphs.test.ts
    - apps/herd/src/__tests__/terminalGpu.test.tsx
    - apps/herd/src/__tests__/fakeEvent.ts
  - Modified:
    - apps/herd/src/terminal/session.ts
  - Removed: (none)
- Affected crates and apps: 前端 workspace `@speclink/herd`（`apps/herd`）。不動任何 Rust crate，不新增或升級相依
- 相依：`apps/herd/src/terminal/session.ts` 由 `add-herd-terminal` 新增，要等它合併後才能開始實作
