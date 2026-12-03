## Context

前一個變更 conversation-wording-setting 在 speclink/config.yaml 新增政策欄位 conversation（plain 或 technical，預設 plain），並讓 Desktop 的產出政策存檔「原樣帶回」這個值（當時畫面還沒有選項）。這個變更把選項做進畫面。

現況：

- 產出政策卡在專案設定「工作流程」組的「產出流程」頁，有 locale、spec_locale 兩列下拉與 tdd、audit、worktree 三列開關，共用一顆儲存鈕。
- 存檔是「整組政策欄位一次寫」：前端把畫面上每一列的值交給 Tauri command，command 單行委派給 speclink-desktop-core，由它呼叫 speclink-core 的文字手術寫入。遠端專案走同一組欄位，改成帶版本比對寫到伺服器。
- 設定值不在合法選項內時，locale 下拉已有一套「顯示原值、標無效、給提示、不自動改寫」的呈現。
- 既有各列的標籤直接用鍵名（locale、tdd 等）。
- 實測發現：speclink-core 的文字手術新增缺少的政策鍵時，會在 schema 之下補一行前置空行（必要時也補後置空行）；context、rules、review、subagent_model 附加到檔尾時也補一行前置空行。移除鍵或區塊時只刪鍵塊本身的行，補的空行留著，所以每來回一次多一行空行。Desktop 各頁、CLI 的寫入子指令與 server 都走同一個改寫，三邊都有這個問題。
- 品質關卡第一輪發現三件事，使用者決定在這個變更一起處理：(1) 兩個寫入 command 把政策欄位一欄一個參數攤開傳，加一個欄位要同步改 command、adapter 與 hook；(2) 使用者沒改選的無效值由畫面送回頁面載入時的原值，設定檔在這期間被別人改過時，speclink-core 把它當成「這次改成無效值」而拒絕；(3) 遠端專案的寫入 command 沒有 worktree 參數、一律當成 false，server 的 policy 文件原有的 worktree: true 存一次就被移除（這是 worktree 開關加入本機設定頁時留下的既有問題）。

## Goals / Non-Goals

**Goals:**

- 在產出政策卡加一列「對話用語」下拉，本機與遠端專案都能讀寫。
- 讀寫、衝突對照、唯讀、無效值的行為都沿用產出政策卡既有的做法，不另起一套。
- 取代前一個變更「原樣帶回」的暫時做法。
- 移除鍵或區塊後不留多餘的空行：以 speclink init 產生的範本為原文時，「新增再移除」回到原文。
- 使用者沒有改的列，存檔不改動它在設定檔裡的值：沒改選的無效值、遠端專案的 worktree。

**Non-Goals:**

- 不改既有各列的標籤（locale、spec_locale、tdd、audit、worktree 仍顯示鍵名）。
- 不顯示環境變數覆寫後的有效值，不提示「你的電腦有設環境變數」。
- 不做每個人各自的偏好；不做伺服器後台的設定頁。
- 不改 speclink-core 的欄位與值域（前一個變更已完成）；寫入邏輯只改 D6 的空行收法，另讓整組政策欄位的型別可以從前端送來的物件直接讀出（D4）。
- 不整理既有設定檔裡已經累積的多行空行：只收被移除段緊鄰的那一行。
- 不讓遠端專案的設定頁顯示或修改 worktree；不改遠端衝突對照表的欄位。
- 存檔成功後不另外重新讀取設定：D7 的「沿用寫入當下的值」發生時，畫面上那一列在下次載入前仍顯示頁面載入時的值（見 Risks）。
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

設定檔的值不是 plain 也不是 technical 時，沿用 locale 下拉的做法：以停用的選項顯示原值並標無效，列轉警示樣式，下方顯示提示。實作上把 WorkflowPage 的三列下拉（locale、spec_locale、對話用語）收成同一個頁內的列函式 PolicyChoiceRow：「值是否在選項集內」只算一次，無效時在選項前加一個停用項、列轉警示、下方顯示提示。提示零件沿用 project-settings 既有的那一個，因為不再只管語系，改名為 InvalidChoiceHint；「（無效值）」的文案鍵同理改名為 settings.choiceInvalid。不新增 @speclink/ui 的元件或變體。

使用者沒有改選就按儲存時，畫面送回它持有的原值；speclink-desktop-core 收到值域外的值時改用設定檔在寫入當下的值（D7），所以存檔照常成功、那一行不動。locale 與 spec_locale 兩列同一套做法。

### D4 資料流沿用產出政策既有的讀寫路徑

唯一的實作落點不變：值域與文字手術在 speclink-core，Desktop 的邏輯在 speclink-desktop-core，Tauri command 只做單行委派。

- 設定快照（本機與遠端）多一個 conversation 欄位：設定檔的原始字串或空值。
- speclink-desktop-core 的整組政策欄位多一個 conversation。
- 本機與遠端兩個寫入 command 以一個 fields 參數接整組政策欄位，前端的 WorkflowFields 物件原樣傳入，不再一欄一個參數（取代任務 1.2 寫的「各多一個參數」；品質關卡第一輪的 Data Clumps／Shotgun Surgery）。為此 speclink-core 的 WorkflowPolicyFields 加上反序列化與 camelCase 鍵名，command 仍是單行委派，不另設轉接型別。之後加政策欄位時 command 不用改；漏帶布林欄位會在反序列化就被拒，不會靜靜寫成 false。
- 前一個變更在 speclink-desktop-core 加的「存檔時原樣帶回現值」隨之移除：寫入的值改由畫面決定。
- 前端：useProjectSettings 多一個狀態與「是否有未儲存的變更」的比對項；遠端的衝突對照多一列。

### D5 沿用的共用元件

沿用 @speclink/ui 的 SettingsCard、SettingsRow、SettingsChoice 與 useI18n，以及 apps/desktop 的 project-settings 既有的無效值提示零件（D3 改名為 InvalidChoiceHint）。沒有需要新增的元件或變體。

### D6 移除後收掉多出來的空行

在 speclink-core 的文字手術裡，所有移除（政策鍵、context、rules、review、subagent_model）都標好之後、組出輸出之前，加一道收尾：逐段看連續被移除的行，依它前後最近的留下來的行決定要不要多移除一行空行（規則與對照表見 workflow-config 的需求「移除鍵或區塊時收掉多出來的空行」）。

- 兩側都是空行時移除「後一行」，並從被收掉的那一行之後繼續往下看：每一段最多收一行，使用者自己寫在後面的第二行空行會留著。
- 往前找「前一行」時跳過前面已經移除的行：相鄰的多個鍵一起被移除時，留下來的前後內容之間仍恰一行空行。
- 被移除段在檔案開頭時收後一行、在檔案結尾時收前一行，對應新增時「插在檔案開頭」與「附加到檔尾」兩種補空行的位置。
- 新增缺少的鍵時，插入邏輯本來就以「下一個留下來的行」判斷要不要補後置空行，所以同一次寫入又刪又加時兩邊相容，不必改插入邏輯。
- 收尾只改標記，不碰純量與跳脫；結果照舊經重新解析並逐鍵比對後才寫檔，所以不會因此寫出值不同的檔案。
- 收掉的空行可能屬於前一個值：serde_yaml 把結尾留空行的多行文字寫成 `|+`，值的最後一行就是一行空行，而區塊掃描把它算在區塊之外。所以收了空行的結果若與目標狀態逐鍵比對不相等，就改用「這次完全不收空行」重做一次，再比對一次才寫出。不另外去認 `|+` 這種寫法：比對本來就要做，用它判斷不會漏掉別種形狀。
- 新增時補的空行不是恰一行時（插入位置前後都是內容行而補了兩行；附加到檔尾而檔尾原本就有空行所以沒有補），來回一次後與原文差一行空行，之後不再增減。程式分不出一行空行是誰加的，所以不追求這兩種情況也回到原文。

考慮過的做法：

- 新增時不補空行：不採用。workflow-config 的需求規定插入的區塊與前後內容之間各恰一空行，改掉會讓新增的結果變難讀。
- 寫入後把整份檔案的連續空行壓成一行：不採用。會改到使用者自己留的空行，違反「其餘行逐位元保留」。
- 只處理六個政策鍵：不採用。context、rules、review、subagent_model 的移除有同一個問題；只處理政策鍵要另外記哪些行來自政策鍵，程式反而比一律處理複雜。使用者選了一律處理。

### D7 沒有改的列沿用設定檔當下的值

存檔是「整組政策欄位一次寫」，但有兩種列不是使用者這次決定的。speclink-desktop-core 在改寫之前先把它們換成設定檔（遠端為剛取回的 server 文件）在寫入當下的值：

- locale、spec_locale、conversation 三個字串欄位：畫面選不到值域外的值（它只以停用項顯示），所以送來的值在值域外，就表示「這一列沒有改」。本機與遠端的寫入都套用。
- 遠端專案的 worktree：遠端的設定頁沒有這個開關，一律沿用 server 文件的值，不看送來的值。只有遠端的改寫入口套用；本機仍以開關的畫面值為準（需求「產出政策的 worktree 開關」）。沿用的是「值」：文件明寫 worktree: false 時，寫入照既有的「設回預設值即移除鍵」收掉那一行，不為遠端另設「完全不碰這一行」的引擎能力（品質關卡第二輪的發現；生效的值不變）。

寫入前後的兩次驗證都以換過的目標狀態比對。值域檢查仍在 speclink-core：換過之後這些值和設定檔相同，所以不會被當成改動。

考慮過的做法：

- 前端多送一個「這一列沒改」的旗標：不採用。要改兩個 command、adapter 與 hook 的資料形狀；「值域外＝沒改」已經足以判斷，不必多一個欄位。
- 在 speclink-core 把值域外的值一律當成「不動」：不採用。CLI 的 workflow-config set 明寫無效值時必須被拒，這條規則只對「選不到無效值」的設定頁成立，所以放在 speclink-desktop-core。
- 遠端的 worktree 改由前端把快照的值送回：不採用。那是頁面載入時的值，不是寫入當下的值；而且遠端頁面沒有這一列，不該靠它帶值。

## Implementation Contract

**行為**

- 產出政策卡的列順序：locale、spec_locale、對話用語、tdd、audit、worktree（遠端專案沒有 worktree）。
- 文案（zh-TW／en）：列標籤「對話用語」／Conversation wording；選項「白話」「技術」／Plain、Technical；列說明講三件事：白話不講程式內部的名稱、技術照程式的名稱講、只影響對話不影響文件。無效值的提示引導改選兩個選項之一。
- 載入：未設定或 plain 選中「白話」；technical 選中「技術」；其他字串顯示原值並標無效。不套用環境變數。
- 存檔：「技術」寫入 conversation: technical；「白話」移除鍵；其他鍵逐字元不變；不同步技能檔。
- 頁標題下的等寬註記所列的鍵多 conversation（本機專案；遠端專案的頁標題下顯示 revision，不列鍵）。
- 遠端：衝突對照多一列「對話用語」，值以「白話」「技術」顯示；reader 唯讀；離線與認證失效沿用既有的失敗浮出。
- 移除鍵或區塊（D6）：被移除段前後都是空行時收掉後一行；在檔案開頭而後一行是空行時收掉後一行；在檔案結尾而前一行是空行時收掉前一行；其他情況不動空行。沒有移除的寫入不動任何空行。收了空行會改到任何鍵的值時，這次寫入完全不收空行，照常成功。CLI、Desktop 與 server 的寫入都套用。
- 沒有改的列（D7）：送來的 locale、spec_locale 或 conversation 在值域外時，寫入沿用設定檔當下的值（含「當下沒有這個鍵」），存檔成功、沒有值域錯誤。遠端專案儲存產出政策不改變 server 文件的 worktree 值（true 的那一行不動、沒有鍵時不新增、明寫的 false 被收掉）。

**資料形狀**

- 設定快照的 workflow 物件：多一個 conversation（字串或 null，camelCase 命名照既有欄位）。
- 寫入產出政策的呼叫：本機與遠端兩個 command 都以一個 fields 物件接整組政策欄位（locale、specLocale、tdd、audit、worktree、conversation），遠端另帶連線定位與 expectedRevision。conversation 是字串或 null（null 表示移除鍵）：選「技術」送 "technical"、選「白話」送 null、沒改選的無效值送回頁面持有的原值（由 D7 處理）。遠端忽略 fields 的 worktree。

**驗收**

- 規格「產出政策的對話用語選項」與「產出流程頁」的每個 scenario 都有對應的測試。
- cargo test -p speclink-desktop-core 與 npm test -w apps/desktop 中受影響的測試通過。
- 使用者在安裝版 Desktop 親手切換一次並確認設定檔內容（任務中的實測項）。
- 規格「設定頁政策下拉的未知值顯性呈現」的「沒改選未知值時存檔不動該鍵」、「產出政策的對話用語選項」的「沒改選無效值時存檔不動這一列」與「產出政策的 worktree 開關」的「remote 工作區存檔不動 worktree 鍵」，各 Example 列都有對應的 speclink-desktop-core 測試；前端有測試斷言兩個 command 收到的是一個 fields 物件。
- 規格「移除鍵或區塊時收掉多出來的空行」的每個 scenario 與 Example 列都有對應的 speclink-core 測試；desktop-core 有一項「切到技術再切回白話，設定檔逐位元回到原文」的測試；cargo test -p speclink-core 與 cargo test -p speclink-cli 中受影響的測試通過。

**範圍**

- 範圍內：apps/desktop 的前端、speclink-desktop-core、Tauri 殼的兩個寫入 command 與遠端寫入呼叫的改寫入口；設定說明文件的一句話；speclink-core 的 speclink/config.yaml 文字手術的移除收尾（D6）與整組政策欄位型別的反序列化（D4）。
- 範圍外：CLI 的指令、旗標與人眼／--json 輸出；speclink-core 的欄位與值域；伺服器與伺服器後台的程式（它們經同一個引擎改寫，不另外改）；.meta.yaml 與 .speclink.yaml 的寫入；技能；截圖。

## Risks / Trade-offs

- [回歸對照] 產出政策卡的前端測試以列的數量與順序斷言，會因多一列而變動 → 同批刻意更新 apps/desktop/src/__tests__/projectSettingsView.test.tsx；不影響 CLI 的 golden。
- [整組寫入漏帶欄位] 本機或遠端任一條寫入路徑漏傳 conversation，存檔就會靜靜移除使用者設的「技術」→ 兩條路徑各有一項測試：設成技術後改別的欄位存檔，conversation 仍在。
- [同一張卡兩種標籤風格] 鍵名與概念名並存 → D1 記為已知取捨。
- [明寫的 plain 被移除] D2 的代價；有效值不變，設定說明寫明「白話等同未設定」。
- [跨平台] 只有文字與下拉，沒有路徑、檔案或平台相關的行為；Windows 與 Linux 的 Desktop 目標照跑同一組前端與 core 測試。D6 判斷空行用「只含空白字元」，CRLF 檔的空行（只有 \r\n）同樣算空行，收掉時整行連行尾一起移除，檔案的行尾不會混用。
- [回歸對照：移除後的檔案內容] speclink-core 與 speclink-cli 的既有測試若以位元比對移除後的檔案或 --dry-run 的 diff，會因少一行空行而變動 → 同批刻意更新，並在任務記下更新了哪些測試；CLI 的人眼與 --json 輸出不變，golden 不受影響。
- [同類位置排查] 任務 4.4 以 `split_inclusive('\n')` 與 `LineOp::Delete` 兩個搜尋找其他逐行改寫：只有 speclink-core 的 workspace/config.rs 的設定檔文字手術會「新增時補空行、移除時不收」（本變更修正）；同檔的 set_workflow_schema_text 只設定 schema、不移除鍵；update_app_config_tools_text、write_remote_section 以整份重新序列化寫 .speclink.yaml；keylines.rs 的 .meta.yaml 與討論 frontmatter 手術插入時不補空行；workspace/skills.rs、lifecycle/discuss.rs、lifecycle/discuss/cuts.rs、speclink-host 的 change_diff.rs、apps/desktop/core/src/manual.rs 只逐行讀取或比對。apply 時多命中 crates/engine/speclink-core/tests/it/main.rs：那是逐行讀技能原稿、略過程式碼區塊的測試輔助函式，不寫設定，不修 → 其餘位置都不會累積空行，不另外修。
- [收掉使用者自己的空行] 使用者手寫的檔案裡，鍵前後剛好各有一行空行時，移除鍵也會少一行空行 → 這是刻意的結果：移除後前後內容之間剩一行空行，而不是兩行；使用者原本就寫的連續多行空行只少一行，不會被壓成一行。
- [沿用當下的值之後畫面沒有跟上] D7 發生「設定檔的值在頁面載入後被別人改過」時，存檔成功、設定檔保留別人的值，但畫面上那一列在重新載入設定前仍顯示頁面載入時的無效值。再存一次也不會寫回無效值（仍是值域外，仍沿用當下的值）。這個情況要「設定檔有手改的無效值、使用者沒修它、同一個鍵又在這期間被別人改掉」三件事同時成立，所以不為它在每次存檔後多讀一次設定。遠端專案在別人改過時會先遇到 revision 衝突，對照表的「我的輸入」顯示頁面持有的無效值；選重送後 server 保留別人的值。
- [送來的無效值不再被拒] 設定頁的兩個寫入入口收到值域外的字串時不報錯、改用當下的值。只有設定頁呼叫這兩個入口，而它選不到無效值；CLI 與其他宿主走 speclink-core，照舊被拒。
- [同類位置：沒改選的列] locale、spec_locale 與 conversation 是同一種「下拉＋無效值原樣送回」，三列一起改（D7）；tdd、audit 是布林，沒有無效值；本機的 worktree 有開關，以畫面值為準。遠端只有 worktree 一個「畫面沒有、寫入卻帶值」的欄位。
- [WKWebView 的下拉行為] SettingsChoice 已用在同卡的另外兩列，行為相同，不另外處理。

## Open Questions

沒有未決的問題。
