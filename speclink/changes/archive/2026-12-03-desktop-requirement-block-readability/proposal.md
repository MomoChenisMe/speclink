## Why

Desktop 的規格詳情頁把一條需求的內文排成一整段。本 repo 的需求有 68% 含五個以上的 SHALL／MUST（最多 121 個），一段裡十幾個等寬灰底的關鍵字連在一起，讀的人分不出哪一句是一個承諾、哪一句是禁止、哪一句只是說明。使用者實際看畫面後的回饋是「不太好理解，SHALL 也沒有分出來」。

既有的 925 條需求不會回頭改寫（寫法由另一個變更 spec-requirement-writing-rules 管新寫的需求），所以畫面要能把既有的密集條文排成好掃讀的樣子。這是討論 non-engineer-stages 結論的第五個變更（cut 5），也是最後一個。

## What Changes

- **需求文一句一列**：以句號或分號為界，一句一列；括號、引號與行內程式碼裡的標點不切。清單項目一項一列；表格與程式碼區塊照原樣。
- **左欄標籤標出每一列的種類**：「必須」（淺灰底）、「不可」（深底白字）、「說明」（沒有關鍵字的句子，無底灰字）。全部用中性色，不用紅色。英文介面的標籤是 Must、Must not、Note。
- **句中的關鍵字換成介面語言的詞**：介面語言是繁體中文、而且那一句是中日文時，SHALL、MUST 顯示成粗體「必須」，SHALL NOT、MUST NOT 顯示成粗體「不可」，前後的空白一起收掉；滑鼠停在上面顯示原本的關鍵字。英文介面、或那一句是英文時，照原文顯示。
- **替換只發生在畫面**：檔案裡仍然是 SHALL；「搜尋需求」照樣比對檔案的原文；「開啟」開的是原檔。
- **情境一列一個、預設全部收起**：點開後用 WHEN／THEN 兩欄（沿用變更詳情頁規格差異已有的排法）。
- **兩個頁面一起改**：規格詳情頁，以及變更詳情頁與已封存變更檢視的規格差異，共用同一個需求區塊。規格差異原本「情境超過三個只展開前三個」的做法，改成全部列出、各收成一列。
- **同批更新文件**：規格詳情頁有入鏡的截圖重拍（中英各一張，README 與入門文件共用）。

### 目標使用者與使用情境

- 讀規格的人：PO、PM、審查者、接手的開發者，在 Desktop 的規格詳情頁與變更詳情頁讀需求。
- 對應的階段：讀正式規格；propose、ingest 之後看規格差異；封存後回頭查。

### CLI、設定欄位與技能

- CLI：不新增、不變更任何指令、旗標、stdin 與 exit code；人眼與 --json 輸出都不變。
- 設定欄位：不新增。顯示方式跟著 Desktop 的介面語言（繁體中文或英文），沒有開關。
- 技能與 Agent 指令：不影響。

### 相容性影響

- 只改 Desktop 的畫面；規格檔案、CLI 輸出、伺服器、SDK 都不變，不影響任何 CLI 的回歸對照。
- 前端元件的測試（需求區塊的結構、情境的展開狀態）要同批更新。
- 行為上的改變：規格詳情頁的情境從「展開的需求底下全部攤開」變成「預設收起，要點一下」；規格差異的情境不再有「還有 N 個 scenario」鈕。
- 既有使用者不需要遷移。

### 三種形態

- 本機 repo：可用。
- 連到遠端的專案（Desktop 的遠端 workspace）：可用。這個變更只管呈現，資料來源不變。
- 沒有本機規格檔的內嵌宿主：不適用。內嵌宿主不使用 Desktop；共用的畫面元件在 @speclink/ui，宿主要用可以自己接，但這次不為它做任何事。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-app`: 新增「需求區塊的逐句排列與關鍵字顯示」；修改「桌面 app 呈現 change 與 spec 的清單與內容」與「規格分頁 delta 區段以色標呈現」中描述需求文與情境怎麼畫的句子。

掃描結果：相關的既有規格是 desktop-app（規格詳情頁與規格差異的畫法、「介面狀態語意色分層」的用色規則）、ui-copy-vocabulary（介面用詞）、desktop-manual-page（手冊頁用的是一般的 Markdown 閱讀卡，不用需求區塊，不受影響）。只有 desktop-app 的需求要改。

## Impact

- Affected specs: desktop-app
- Affected crates／apps：packages/ui（共用元件、純函式與介面文字）、apps/desktop（樣式、整合測試）
- Affected code:
  - Modified:
    - packages/ui/src/specSections.ts
    - packages/ui/src/components/RequirementBlock.tsx
    - packages/ui/src/components/Markdown.tsx
    - packages/ui/src/components/ui/badge.tsx
    - packages/ui/src/__tests__/specSections.test.ts
    - packages/ui/src/__tests__/specDetailPage.test.tsx
    - packages/ui/src/__tests__/deltaSpecView.test.tsx
    - packages/ui/src/__tests__/ui.test.tsx
    - packages/ui/src/i18n.tsx
    - apps/desktop/src/index.css
    - apps/desktop/src/__tests__/App.test.tsx
    - docs/assets/screenshots/zh-TW/desktop-spec.png
    - docs/assets/screenshots/en/desktop-spec.png
  - New:
    - packages/ui/src/__tests__/requirementBlockDom.ts
  - Removed: (none)
