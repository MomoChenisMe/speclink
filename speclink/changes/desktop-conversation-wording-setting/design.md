## Context

前一個變更 conversation-wording-setting 在 speclink/config.yaml 新增政策欄位 conversation（plain 或 technical，預設 plain），並讓 Desktop 的產出政策存檔「原樣帶回」這個值（當時畫面還沒有選項）。這個變更把選項做進畫面。

現況：

- 產出政策卡在專案設定「工作流程」組的「產出流程」頁，有 locale、spec_locale 兩列下拉與 tdd、audit、worktree 三列開關，共用一顆儲存鈕。
- 存檔是「整組政策欄位一次寫」：前端把畫面上每一列的值交給 Tauri command，command 單行委派給 speclink-desktop-core，由它呼叫 speclink-core 的文字手術寫入。遠端專案走同一組欄位，改成帶版本比對寫到伺服器。
- 設定值不在合法選項內時，locale 下拉已有一套「顯示原值、標無效、給提示、不自動改寫」的呈現。
- 既有各列的標籤直接用鍵名（locale、tdd 等）。

## Goals / Non-Goals

**Goals:**

- 在產出政策卡加一列「對話用語」下拉，本機與遠端專案都能讀寫。
- 讀寫、衝突對照、唯讀、無效值的行為都沿用產出政策卡既有的做法，不另起一套。
- 取代前一個變更「原樣帶回」的暫時做法。

**Non-Goals:**

- 不改既有各列的標籤（locale、spec_locale、tdd、audit、worktree 仍顯示鍵名）。
- 不顯示環境變數覆寫後的有效值，不提示「你的電腦有設環境變數」。
- 不做每個人各自的偏好；不做伺服器後台的設定頁。
- 不改 speclink-core 的欄位、值域與寫入邏輯（前一個變更已完成）。
- 不重拍文件截圖：現有的 docs/assets/screenshots 沒有任何一張拍到產出政策卡（desktop-settings.png 拍的是應用程式設定的「一般」頁）。

## Decisions

### D1 列標籤用概念名「對話用語」

這一列的標籤是「對話用語」（英文介面 Conversation wording），不是鍵名 conversation。鍵名照既有做法出現在頁標題下的等寬註記。

- 理由：這個選項的使用者包含不寫程式的人，而 speclink/LANGUAGE.md 的原則是工程詞不出現在使用者看得到的文案。
- 既有各列用鍵名當標籤是先前的狀態，這次不動，避免把一個小變更擴大成整張卡的文案改版。同一張卡會同時有鍵名與概念名兩種標籤，這個不一致是已知的取捨。

### D2 兩個選項，白話存成未設定

下拉只有「白話」與「技術」，沒有「未設定」。選「白話」時移除 conversation 鍵。

- 理由：預設就是白話，「未設定」與「白話」對使用者是同一件事；多一個選項只會讓人問兩者差在哪。
- 這也符合設定頁既有的規則「政策欄位設回預設值時移除該鍵」（和 tdd 關閉時移除鍵相同）。
- 代價：檔案原本明寫 conversation: plain 的專案，在 Desktop 存一次產出政策後那一行會被移除。有效值不變。

### D3 無效值沿用政策下拉的既有呈現

設定檔的值不是 plain 也不是 technical 時，沿用 locale 下拉的做法：以停用的選項顯示原值並標無效，列轉警示樣式，下方顯示提示。實作上把 WorkflowPage 既有的「組選項」小函式改成也能用在這一列，並沿用 project-settings 的 InvalidLocaleHint 零件；不新增元件。

使用者沒有改選就按儲存時，畫面送回原值；speclink-core 的值域檢查只檢查這次改動的值，所以存檔照常成功、那一行不動（與 locale 下拉的既有行為相同）。

### D4 資料流沿用產出政策既有的讀寫路徑

唯一的實作落點不變：值域與文字手術在 speclink-core，Desktop 的邏輯在 speclink-desktop-core，Tauri command 只做單行委派。

- 設定快照（本機與遠端）多一個 conversation 欄位：設定檔的原始字串或空值。
- speclink-desktop-core 的整組政策欄位多一個 conversation；本機與遠端兩個寫入 command 各多一個參數，原樣傳入。
- 前一個變更在 speclink-desktop-core 加的「存檔時原樣帶回現值」隨之移除：寫入的值改由畫面決定。
- 前端：useProjectSettings 多一個狀態與「是否有未儲存的變更」的比對項；遠端的衝突對照多一列。

### D5 沿用的共用元件

沿用 @speclink/ui 的 SettingsCard、SettingsRow、SettingsChoice 與 useI18n，以及 apps/desktop 的 project-settings 既有零件 InvalidLocaleHint。沒有需要新增的元件或變體。

## Implementation Contract

**行為**

- 產出政策卡的列順序：locale、spec_locale、對話用語、tdd、audit、worktree（遠端專案沒有 worktree）。
- 文案（zh-TW／en）：列標籤「對話用語」／Conversation wording；選項「白話」「技術」／Plain、Technical；列說明講三件事：白話不講程式內部的名稱、技術照程式的名稱講、只影響對話不影響文件。無效值的提示引導改選兩個選項之一。
- 載入：未設定或 plain 選中「白話」；technical 選中「技術」；其他字串顯示原值並標無效。不套用環境變數。
- 存檔：「技術」寫入 conversation: technical；「白話」移除鍵；其他鍵逐字元不變；不同步技能檔。
- 頁標題下的等寬註記所列的鍵多 conversation（本機專案；遠端專案的頁標題下顯示 revision，不列鍵）。
- 遠端：衝突對照多一列「對話用語」，值以「白話」「技術」顯示；reader 唯讀；離線與認證失效沿用既有的失敗浮出。

**資料形狀**

- 設定快照的 workflow 物件：多一個 conversation（字串或 null，camelCase 命名照既有欄位）。
- 寫入產出政策的呼叫：多一個 conversation（字串或 null；null 表示移除鍵）。前端只會送 null 或 "technical"。

**驗收**

- 規格「產出政策的對話用語選項」與「產出流程頁」的每個 scenario 都有對應的測試。
- cargo test -p speclink-desktop-core 與 npm test -w apps/desktop 中受影響的測試通過。
- 使用者在安裝版 Desktop 親手切換一次並確認設定檔內容（任務中的實測項）。

**範圍**

- 範圍內：apps/desktop 的前端、speclink-desktop-core、Tauri 殼的兩個寫入 command；設定說明文件的一句話。
- 範圍外：speclink-core、CLI、伺服器、伺服器後台、技能、截圖。

## Risks / Trade-offs

- [回歸對照] 產出政策卡的前端測試以列的數量與順序斷言，會因多一列而變動 → 同批刻意更新 apps/desktop/src/__tests__/projectSettingsView.test.tsx；不影響 CLI 的 golden。
- [整組寫入漏帶欄位] 本機或遠端任一條寫入路徑漏傳 conversation，存檔就會靜靜移除使用者設的「技術」→ 兩條路徑各有一項測試：設成技術後改別的欄位存檔，conversation 仍在。
- [同一張卡兩種標籤風格] 鍵名與概念名並存 → D1 記為已知取捨。
- [明寫的 plain 被移除] D2 的代價；有效值不變，設定說明寫明「白話等同未設定」。
- [跨平台] 只有文字與下拉，沒有路徑、檔案或平台相關的行為；Windows 與 Linux 的 Desktop 目標照跑同一組前端與 core 測試。
- [WKWebView 的下拉行為] SettingsChoice 已用在同卡的另外兩列，行為相同，不另外處理。

## Open Questions

沒有未決的問題。
