## ADDED Requirements

### Requirement: 需求區塊的逐句排列與關鍵字顯示

規格詳情頁「規格」文件的需求段，以及變更詳情頁與已封存變更檢視的規格文件中 ADDED 與 MODIFIED 區段的需求段，SHALL 用同一個需求區塊，依本需求呈現需求文與 Scenario。

適用範圍：

- 套用：上述需求段的需求文與 Scenario。
- 不套用：Purpose 段、REMOVED 與 RENAMED 區段的內文、不含任何 `### Requirement:` 而整篇以 markdown 退回的規格。
- 本機專案與遠端專案的呈現 SHALL 相同。
- 呈現只跟著 Desktop 的介面語言（zh-TW 或 en），SHALL NOT 跟著專案的 `locale` 或 `spec_locale`。

需求文的排列：

- 每個段落 SHALL 切成數列，一列一句。斷句點是句號（「。」，以及後面接空白或段尾的半形「.」）與分號（「；」，以及後面接空白的半形「;」）；斷句的標點留在前一列的句尾。
- 圓括號、方括號、引號（「」『』與成對的英文引號）、行內程式碼、成對的強調標記（粗體、斜體、刪除線）與 HTML 註解裡的標點 SHALL NOT 當成斷句點。
- 下列半形標點 SHALL NOT 當成斷句點：
  - 縮寫 `e.g.`、`i.e.`、`vs.`、`cf.` 的句點（不分大小寫）。
  - 句中編號的句點：一串數字後面的句點，而這串數字在段落開頭、前一個斷句點之後或冒號之後。
  - HTML 字元參照結尾的分號（例如 `&lt;`）。
- 只含 HTML 註解的一列 SHALL NOT 呈現；項目符號之後只有 HTML 註解的清單項目亦同。
- 清單的每個項目 SHALL 自成一列，項目內不再切；項目符號或編號留在內容欄。
- 表格、程式碼區塊與其他區塊 SHALL 照原樣呈現，橫跨內容欄，左欄留空。
- 同一段落的各列之間以細線分隔；段落與段落之間留較大的間距。
- 段落切不出第二句時 SHALL 整段成為一列。

左欄的標籤由該列第一個規範關鍵字決定（行內程式碼裡的關鍵字不算）：

| 該列的第一個關鍵字 | zh-TW 的標籤 | en 的標籤 | 外觀 |
| ------------------ | ------------ | --------- | ---- |
| SHALL 或 MUST | 必須 | Must | 淺灰底、一般字色 |
| SHALL NOT 或 MUST NOT | 不可 | Must not | 深底、反白字 |
| 沒有關鍵字 | 說明 | Note | 無底、灰字 |

- 標籤與句中的關鍵字 SHALL 只用中性色，SHALL NOT 用紅色、琥珀色或其他語意色（見需求「介面狀態語意色分層」）。亮色與暗色主題都依主題的中性色呈現。

句中關鍵字的顯示：

| 介面語言 | 該列的文字 | SHALL、MUST | SHALL NOT、MUST NOT |
| -------- | ---------- | ----------- | ------------------- |
| zh-TW | 含中日文字元 | 粗體「必須」 | 粗體「不可」 |
| zh-TW | 不含中日文字元 | 照原文，等寬灰底 | 照原文，等寬灰底 |
| en | 任何文字 | 照原文，等寬灰底 | 照原文，等寬灰底 |

- 換成「必須」「不可」時，關鍵字前後緊鄰的各一個半形空白 SHALL 一併不顯示。
- 滑鼠停在換過的詞上 SHALL 顯示檔案裡原本的關鍵字。
- 行內程式碼與程式碼區塊裡的關鍵字 SHALL NOT 被替換。
- Scenario 內文與清單項目裡的關鍵字 SHALL 照同一張表顯示。
- 替換只發生在畫面：規格檔案 SHALL NOT 被改動；「搜尋需求」SHALL 照舊以檔案原文的需求標題比對；「開啟 ▾」開的是原檔。

Scenario 的排列：

- 需求文之後 SHALL 有一個小標：zh-TW 為「情境 · N」、en 為「Scenarios · N」（N 為這條需求的 Scenario 數）。需求沒有 Scenario 時小標缺席。
- 每個 Scenario SHALL 是一列，只顯示標題，預設全部收起。點擊該列 SHALL 切換展開；用鍵盤聚焦後按 Enter 或空白鍵 SHALL 有相同效果，該列 SHALL 標示目前是展開或收起。
- 展開後，「- **WHEN**」「- **THEN**」（含 **AND**／**GIVEN**）列點 SHALL 成「標籤／內容」兩欄；其餘內容（如 `##### Example` 區塊）照 prose 接在兩欄之下；沒有這類列點時整段照 prose。
- 展開狀態 SHALL NOT 持久化：重新開啟詳情頁或切換文件後全部回到收起。
- 需求段本身的展開與收合規則不變；收合成一列時照舊顯示 Scenario 數籤。

此為刻意變更：需求文由整段改為一句一列並加左欄標籤；Scenario 由攤開改為預設收起；zh-TW 介面的句中關鍵字改以「必須」「不可」顯示。

#### Scenario: 需求文一句一列並帶標籤

- **WHEN** 介面語言為 zh-TW，使用者開啟一份規格的詳情頁，第一條需求的需求文是下表「原文」欄的一段
- **THEN** 該段呈現為三列，各列的標籤與顯示文字如下表；三列都沒有紅色或琥珀色

##### Example: 一段切成三列

原文：`設定檔無法解析時，讀取政策的指令 SHALL 以非零 exit code 失敗；SHALL NOT 以內建預設繼續執行。此行為為刻意設計。`

| 列 | 標籤 | 顯示的文字 |
| -- | ---- | ---------- |
| 1 | 必須 | 設定檔無法解析時，讀取政策的指令**必須**以非零 exit code 失敗； |
| 2 | 不可 | **不可**以內建預設繼續執行。 |
| 3 | 說明 | 此行為為刻意設計。 |

#### Scenario: 括號、引號與行內程式碼裡的標點不切

- **WHEN** 需求文是下表「原文」欄的句子
- **THEN** 各自呈現為下表的列數

##### Example: 斷句的邊界

| 原文 | 列數 | 理由 |
| ---- | ---- | ---- |
| `欄位 SHALL 儲存於設定檔（經儲存介面讀取；不直接讀檔）。` | 1 | 分號在圓括號裡 |
| `錯誤訊息 SHALL 為「找不到變更。請先建立。」並以非零結束。` | 1 | 句號在引號裡 |
| ``指令 SHALL 印出 `a; b.` 這一行。之後 SHALL 結束。`` | 2 | 行內程式碼裡的標點不切，之後的句號才切 |
| `版本 SHALL 為 1.63.0 以上。` | 1 | 半形句點後面不是空白 |
| `The file SHALL exist. The command SHALL NOT write it.` | 2 | 半形句點後面接空白 |
| `**整句都是粗體。**` | 1 | 句號在粗體裡 |
| `Clients, e.g. the CLI, SHALL retry.` | 1 | 縮寫的句點不切 |
| `步驟：1. 先做 A。2. 再做 B。` | 2 | 句中編號的句點不切 |
| `數值 SHALL &lt; 10 且不為零。` | 1 | 字元參照的分號不切 |

#### Scenario: 清單、表格與程式碼區塊

- **WHEN** 需求文含一句以冒號結尾的引導句、其後三個清單項目（第二項含 SHALL NOT）、再接一張表格與一個程式碼區塊
- **THEN** 引導句是一列；三個清單項目各是一列，項目符號留在內容欄，第二項的標籤是「不可」；表格與程式碼區塊照原樣橫跨內容欄、左欄留空；程式碼區塊裡的 SHALL 沒有被替換

#### Scenario: 標籤看該列的第一個關鍵字

- **WHEN** 需求文的一列是 `指令 SHALL 失敗且 SHALL NOT 寫入任何檔案。`，另一列是 ``說明文字提到 `SHALL` 這個字。``
- **THEN** 第一列的標籤是「必須」，句中兩個關鍵字分別顯示為粗體「必須」與粗體「不可」；第二列的標籤是「說明」，行內程式碼裡的 SHALL 照原文

#### Scenario: 句中關鍵字依介面語言與文字顯示

- **WHEN** 同一份規格含一句中文需求 `系統 SHALL 回應 404。` 與一句英文需求 `The system SHALL return 404.`，分別以 zh-TW 與 en 介面開啟詳情頁
- **THEN** 顯示如下表；滑鼠停在粗體「必須」上顯示 SHALL

##### Example: 四種組合

| 介面語言 | 句子 | 標籤 | 句中關鍵字 |
| -------- | ---- | ---- | ---------- |
| zh-TW | 系統 SHALL 回應 404。 | 必須 | 粗體「必須」，前後空白不顯示：系統**必須**回應 404。 |
| zh-TW | The system SHALL return 404. | 必須 | 照原文 SHALL，等寬灰底 |
| en | 系統 SHALL 回應 404。 | Must | 照原文 SHALL，等寬灰底 |
| en | The system SHALL return 404. | Must | 照原文 SHALL，等寬灰底 |

#### Scenario: 顯示不跟著專案的語言設定

- **WHEN** 介面語言為 zh-TW，專案的 `spec_locale` 分別為 tw、ja、en 與未設定，開啟同一份以中文撰寫的規格
- **THEN** 四種設定下的呈現相同：標籤是「必須」「不可」「說明」，中文句子裡的關鍵字顯示為粗體「必須」「不可」

#### Scenario: 替換不影響檔案與搜尋

- **WHEN** 介面語言為 zh-TW，使用者在一份需求標題含「SHALL 動詞」字樣的規格詳情頁，於「搜尋需求」輸入 shall，之後輸入「必須」
- **THEN** 輸入 shall 時命中該需求；輸入「必須」時沒有命中並顯示「沒有符合的需求」；規格檔案的內容與開啟前逐位元相同

#### Scenario: 情境預設收起並可展開

- **WHEN** 使用者開啟規格詳情頁，展開的第一條需求有兩個 Scenario，各含 WHEN 與 THEN 列點，第二個另有一個 `##### Example` 表格
- **THEN** 需求文之後有小標「情境 · 2」與兩列 Scenario 標題，兩列都收起；點第二列後該列展開，WHEN／THEN 成標籤與內容兩欄、Example 表格接在兩欄之下，第一列維持收起；再點一次收起

#### Scenario: 情境列可用鍵盤操作

- **WHEN** 使用者以 Tab 鍵把焦點移到一個收起的 Scenario 列並按 Enter，再按空白鍵
- **THEN** 按 Enter 後該列展開並標示為展開；按空白鍵後收起並標示為收起

#### Scenario: 展開狀態不保留

- **WHEN** 使用者展開一個 Scenario 後切到「溯源」文件再切回「規格」，或關閉詳情頁後重新開啟
- **THEN** 全部 Scenario 回到收起

#### Scenario: 規格差異用同一個需求區塊

- **WHEN** 使用者於變更詳情頁開啟規格文件，MODIFIED 區段的第一條需求有一段含三句的需求文與四個 Scenario
- **THEN** 該需求段左緣有修改的色條；需求文呈現為三列並帶標籤；小標「情境 · 4」之下四個 Scenario 各一列且全部收起，沒有「還有 N 個 scenario」鈕

#### Scenario: 不套用的內容照舊

- **WHEN** 使用者檢視規格的 Purpose 段、規格差異的 REMOVED 區段，以及一份不含任何需求標題的規格
- **THEN** 三者都照既有的 markdown 排版呈現，沒有左欄標籤，也沒有情境小標

#### Scenario: 暗色主題同樣只用中性色

- **WHEN** 外觀為暗色時開啟規格詳情頁
- **THEN** 「必須」「不可」「說明」三種標籤與句中的詞都以暗色主題的中性色呈現，「不可」仍是三者中對比最強的一個，沒有紅色或琥珀色

## MODIFIED Requirements

### Requirement: 桌面 app 呈現 change 與 spec 的清單與內容
<!-- BEFORE: 需求文是一整段、關鍵字以等寬灰底標示；展開的需求底下每個 Scenario 都攤開成左線縮排區塊 -->

桌面 app SHALL 呈現當前專案的 change 清單（含每個 change 的 proposal 與 tasks 完成度狀態）與 spec 清單，並 SHALL 於使用者選定任一 change 或 spec 時顯示其對應 markdown 文件內容（change 的 proposal/design/tasks、spec 的 spec.md）。spec 的選定 SHALL 開啟規格詳情頁——宿主頁（規格頁或手冊頁）維持不變、頁覆蓋主區，開啟期間內容隨外部檔案變更反映；規格清單 SHALL NOT 提供行內展開。

規格詳情頁 SHALL 採「詳情頁的文件樹、閱讀卡與本頁目錄」的三欄骨架（以引用共用，本需求只敘述規格詳情頁放進各欄的內容）。左欄身分區 SHALL 為：capability 名（等寬字型，其後緊跟複製名稱鈕，複製後 SHALL 有已複製回饋）、「正式規格」籤、一行出身「N 條需求 · M 個 scenario」與「最近更新 YYYY-MM-DD」（N 為 `### Requirement:` 段數、M 為各需求段 Scenario 數加總、最近更新取全部 `@trace` 的最大 updated；缺席段整段缺席），其下「溯源」關聯列呈現首顆來源變更籤與其餘數「+N」（來源為零時該列缺席），點擊 SHALL 切到溯源文件。「文件」節點依序 SHALL 為「規格」（徽章為需求數）與「溯源」（徽章為 `@trace` 來源變更去重數），預設開啟「規格」。「狀態」列 SHALL 為「需求」N、「溯源」M、「最近更新」日期與變更名（無 `@trace` 時最近更新列缺席）。主區標題列 SHALL NOT 有變更層動作。

「規格」文件的閱讀卡 SHALL 由上而下為：標題區（標題「規格」、需求數籤、同列右端的「搜尋需求」輸入與「開啟 ▾」）、出處行（`<spec.md 路徑> · 正式規格 · 最近更新 YYYY-MM-DD（<變更>）`：路徑為 spec.md 相對所在 checkout 根的實際位置，spec 目錄名依專案設定、預設為 `speclink/specs/<capability>/spec.md`，remote 專案無本機 checkout 時路徑段缺席；無 `@trace` 時最近更新段缺席）、數字磚「需求」「Scenario」「溯源變更」「最近更新 · <變更>」（值為最近更新的日曆日；無 `@trace` 時該格缺席）、提示框、內文。「搜尋需求」SHALL 以大小寫不敏感子字串比對需求標題、只呈現命中的需求段（Purpose 段恆在），無命中時顯示「沒有符合的需求」，字串 SHALL NOT 持久化。內文 SHALL 先呈現 Purpose（標題「Purpose」為本頁目錄錨點、內文為灰底引言段），其後每條需求一段：「Requirement」小標＋需求標題（本頁目錄錨點）＋右端錨點「來自 <變更> · <日期>」（取該需求段尾的 `@trace` source 與 updated；該變更在封存清單中時錨點可點、點擊開啟該封存變更的已封存詳情頁；無 `@trace` 時錨點缺席）、需求文與 Scenario（兩者的畫法見需求「需求區塊的逐句排列與關鍵字顯示」；`##### Example` 歸屬所在 Scenario）；命中的第一條需求段 SHALL 預設展開、其餘 SHALL 預設收合為一列（小標、標題、錨點與 Scenario 數籤），點擊列 SHALL 切換展開。本頁目錄（右欄，頁寬 ≥1200px 時顯示）SHALL 列出 Purpose 與全部呈現中的需求標題，點擊 SHALL 捲至該段、捲動時 SHALL 高亮目前段；搜尋過濾後目錄只列命中段。需求段之外的內容（`## Requirements` 下的引言、需求之間或之後的其他 `## ` 區段）SHALL 照原文呈現、SHALL NOT 丟棄：引言在 Purpose 段之後、其他區段在全部需求段之後。辨認結構時 fenced code block 內的行一律是內容，收尾圍欄 SHALL 與開頭同字元且不短於開頭（巢狀圍欄內的 `### Requirement:` 不是需求）。規格全文不含任何 `### Requirement:` 標題時 SHALL 整篇以單一 markdown 檢視退回、無數字磚、無提示框、無本頁目錄錨點，不報錯。

「規格」文件的提示框只放推得出的事實：Purpose 段內文以引擎封存流程的佔位前綴「TBD - created by archiving」起頭時 SHALL 有 warning 提示框「Purpose 待補」，內文指引直接編輯正式規格的 Purpose 段、不走 delta；有需求段缺 `@trace` 時 SHALL 有 note 提示框「N 條需求沒有來源變更」，內文列出這些需求的標題並說明溯源文件與「溯源變更」磚不含它們；兩者皆無時 SHALL NOT 有提示框。

「溯源」文件的閱讀卡 SHALL 為：標題區（標題「溯源」、來源變更數籤；無「開啟 ▾」）、出處行「自全文的 @trace 註解推導，不是檔案 · 封存清單命中者在前、依封存日期升冪」、數字磚「來源變更」「最早 · <變更>」「最近 · <變更>」（分別為最早與最近 `@trace` updated 的日曆日與其 source）、「有來源的需求」（`有 @trace 的需求數 ／ 需求數`；全文無 `@trace` 時數字磚整列缺席），其後列出正式規格全文 `@trace` 來源變更名的去重清單，一列一個變更：封存清單中有對應者為可點列、副標為封存日期、依封存日期升冪在前，點擊 SHALL 開啟該封存變更的已封存詳情頁（規格詳情頁依「詳情頁互斥」關閉、宿主頁 SHALL 維持不變）；無對應者為不可點列、副標「無封存記錄」，排在所有可點列之後、依文件首次出現序。全文無 `@trace` 來源時節點徽章為 0 且卡內顯示「此規格沒有來源變更」。清單與狀態資料的欄位與值 SHALL 與對應 CLI `--json` 輸出一致；自檔案系統衍生的呈現層輔助欄位（如 spec 的最後修改時間、需求數、Purpose 摘要、溯源變更數）不屬此對齊範圍，SHALL NOT 出現在 CLI 輸出對照要求中。

#### Scenario: 顯示 change 清單與狀態

- **WHEN** app 於含多個 active change 的專案啟動
- **THEN** 每個 change 以其名稱與 proposal/tasks 狀態呈現，欄位與值對應 speclink list 與 speclink status 的 --json 輸出

#### Scenario: 選定 change 顯示其文件內容

- **WHEN** 使用者在清單中選定一個 change
- **THEN** app 顯示該 change 的 proposal 內容，並可切換檢視其 design 與 tasks（若存在）

#### Scenario: 選定 spec 以詳情頁顯示需求分段

- **WHEN** 使用者於規格頁點一列含 Purpose、三條需求（各帶兩個 Scenario 與 `@trace`）的規格
- **THEN** 主區換成三欄骨架的規格詳情頁：左欄身分區為等寬名稱＋複製鈕、「正式規格」籤、「3 條需求 · 6 個 scenario」與「最近更新 …」、「溯源」關聯列；「文件」節點為規格 3／溯源 2、「規格」作用中；閱讀卡依序為 Purpose 引言段與三個需求段，第一段展開（「Requirement」小標、標題、右端「來自 <變更> · 日期」錨點、需求文一句一列並帶左欄標籤、「情境 · 2」小標與兩個各收成一列的 Scenario）、第二與第三段收合為一列並帶「2 個 scenario」籤；規格頁清單無行內展開、宿主維持規格頁

#### Scenario: 需求目錄與搜尋需求

- **WHEN** 視窗寬 1600px 時使用者於規格詳情頁閱讀卡標題列的「搜尋需求」輸入只命中一條需求標題的字串
- **THEN** 右欄本頁目錄只列 Purpose 與該條需求，閱讀卡只呈現 Purpose 段與該需求段且該段展開；清空後全部還原（第一條展開、其餘收合）；視窗縮至 1100px 時本頁目錄缺席、閱讀卡照常

#### Scenario: 溯源分頁依封存日期排序

- **WHEN** 使用者開啟一份正式規格全文含三個 `@trace` 來源變更、且三者皆在封存清單中的規格詳情頁並點左欄的「溯源」節點
- **THEN** 節點徽章為 3，閱讀卡標題「溯源」帶籤 3，三列依封存日期升冪排列，每列主行為變更名、副標為封存日期

##### Example: 三個來源變更的排序

| 正式規格全文出現序 | 變更名 | 封存日期 | 呈現位置 |
| --- | --- | --- | --- |
| 1 | drawer-polish | 2026-08-04 | 第 2 列 |
| 2 | spec-archive-drawer | 2026-07-11 | 第 1 列 |
| 3 | desktop-archived-parity | 2026-08-11 | 第 3 列 |

#### Scenario: 點擊溯源列開啟已封存詳情頁且宿主不切頁

- **WHEN** 使用者於手冊頁經出處開啟規格詳情頁，再於「溯源」文件點一個可點列
- **THEN** 規格詳情頁關閉、該封存變更的已封存詳情頁開啟，宿主頁面維持手冊頁；按 Esc 回到手冊頁

#### Scenario: 無封存記錄的來源變更不可點

- **WHEN** 使用者開啟一份正式規格全文含兩個 `@trace` 來源變更、其中一個不在封存清單中的規格詳情頁並點「溯源」節點
- **THEN** 有對應者為第一列可點，無對應者排在其後、副標「無封存記錄」且不可點，點擊無任何效果

#### Scenario: 無溯源來源時溯源分頁空態

- **WHEN** 使用者開啟一份正式規格全文不含任何 `@trace` 註解的規格詳情頁
- **THEN** 身分區出身行無「最近更新」段且無「溯源」關聯列，「狀態」列無最近更新列；「規格」文件的出處行無最近更新段、數字磚無「最近更新」格、各需求段無錨點，note 提示框「N 條需求沒有來源變更」列出全部需求；「溯源」節點徽章為 0、文件無數字磚且顯示「此規格沒有來源變更」

#### Scenario: 需求段之外的內容照樣呈現

- **WHEN** 使用者開啟一份規格詳情頁，其 `## Requirements` 下有一段引言、最後一條需求之後另有 `## 附錄` 區段
- **THEN** 「規格」文件依序為 Purpose 段、引言、需求段、附錄區段，引言與附錄的內文都可見，「附錄」列入本頁目錄

#### Scenario: 無需求標題的規格整篇退回

- **WHEN** 使用者開啟一份不含任何 `### Requirement:` 標題的規格
- **THEN** 「規格」文件整篇以單一 markdown 檢視呈現、無數字磚、無提示框、右欄無本頁目錄、無錯誤訊息

#### Scenario: 複製名稱鈕

- **WHEN** 使用者於規格詳情頁點擊左欄身分區標題旁的複製名稱鈕
- **THEN** capability 名寫入剪貼簿並短暫顯示已複製回饋

#### Scenario: 規格文件的出處行、數字磚與狀態列

- **WHEN** 使用者開啟 tray-status-menu（15 條需求、74 個 scenario、9 個 `@trace` 來源變更、最近更新 2026-10-12 來自 tray-panel-restyle）的規格詳情頁
- **THEN** 「規格」文件出處行為 `speclink/specs/tray-status-menu/spec.md · 正式規格 · 最近更新 2026-10-12（tray-panel-restyle）`；數字磚依序為 15「需求」、74「Scenario」、9「溯源變更」、2026-10-12「最近更新 · tray-panel-restyle」；左欄「狀態」列為需求 15、溯源 9、最近更新 2026-10-12；無提示框

#### Scenario: 溯源關聯列切到溯源文件

- **WHEN** 使用者於上述規格詳情頁點左欄「溯源」關聯列的首顆變更籤或「+8」籤
- **THEN** 「溯源」節點作用中、閱讀卡換成溯源文件，出處行為「自全文的 @trace 註解推導，不是檔案 · 封存清單命中者在前、依封存日期升冪」，數字磚為 9「來源變更」、最早與最近的日曆日各附變更名、「15 ／ 15」「有來源的需求」

#### Scenario: Purpose 待補提示框

- **WHEN** 使用者開啟一份 Purpose 段內文以「TBD - created by archiving」起頭的規格詳情頁
- **THEN** 「規格」文件的數字磚之下有 warning 提示框「Purpose 待補」，內文含該規格 spec.md 的實際相對路徑（預設 spec 目錄下為 `speclink/specs/<capability>/spec.md`；remote 無本機 checkout 時不列路徑、改指引直接編輯這份規格檔）並指引直接編輯 Purpose 段；Purpose 引言段仍呈現佔位原文

#### Scenario: 缺來源變更的需求提示框

- **WHEN** 使用者開啟一份 15 條需求中「選單內容與看板同源」「分區溢出摺疊」兩條沒有 `@trace` 的規格詳情頁
- **THEN** note 提示框標題「2 條需求沒有來源變更」、內文列出兩個標題；兩條需求段無錨點；溯源文件的「有來源的需求」磚為「13 ／ 15」

#### Scenario: 收合的需求段展開

- **WHEN** 使用者於規格詳情頁點第二條（收合中）需求段的列
- **THEN** 該段展開呈現需求文與 Scenario 區塊、列的 `aria-expanded` 為 true，第一段維持展開；再點一次收合；右欄本頁目錄的錨點數不變

### Requirement: 規格分頁 delta 區段以色標呈現
<!-- BEFORE: Scenario 以左線縮排攤開，超過三個時只展開前三個並以「還有 N 個 scenario」鈕收合其餘；關鍵字以等寬灰底標示 -->

變更詳情頁規格文件與已封存變更檢視的規格文件 SHALL 每個能力一段：能力頭為等寬能力名、delta 計數徽章（DeltaBadges）與「看正式規格」鈕（宿主提供開規格詳情頁的回呼時渲染，點擊開該能力的規格詳情頁；未提供時不渲染；作用中變更的提案把該能力列在 New Capabilities 時 SHALL NOT 渲染——封存前它沒有正式規格）；能力頭 SHALL 帶本頁目錄錨點。delta spec 的區段標題（ADDED／MODIFIED／REMOVED／RENAMED Requirements）SHALL 呈現為色標區段標頭，原始區段標題行 SHALL NOT 以標題文字直出；色標配色 SHALL 與 delta 計數徽章一致。ADDED 與 MODIFIED 區段內每條「### Requirement:」SHALL 以規格詳情頁同一個需求段呈現（「Requirement」等寬小標、16px 粗體標題帶本頁目錄錨點、需求文、Scenario；需求文與 Scenario 的畫法見需求「需求區塊的逐句排列與關鍵字顯示」）並加該操作色的左色條；MODIFIED 區段內「<!-- REMOVED-SCENARIO: 名稱 -->」宣告 SHALL 自內文取出，於該需求的需求文之前以 caution 提示框「本變更移除 N 個 scenario」列出各名稱（刪除線），並說明封存時正式規格的這些 scenario 會被拿掉；「<!-- BEFORE: … -->」註解 SHALL NOT 直出。需求文超過三段時 SHALL 只展開前三段並以「展開其餘 N 段需求文」鈕收合其餘（段的算法不變，展開的每一段再各自一句一列）；Scenario SHALL 全部列出、各收成一列，SHALL NOT 再有「還有 N 個 scenario」鈕；每個 ADDED／MODIFIED 區段的第一條需求預設展開，其餘需求預設收合為一列（Requirement 小標、標題、Scenario 數籤、有移除 scenario 時「移除 N 個 scenario」籤），點列展開。REMOVED 與 RENAMED 區段內文（**Reason**／**Migration**、FROM:／TO:）SHALL 照 prose 排版於色標標頭之下。不含 delta 區段標題的規格文件 SHALL 整篇照常渲染。

閱讀卡的籤槽 SHALL 為各操作的計數籤（用詞與配色同色標標頭，如「修改 5」；為零的操作不出籤）；數字磚依序 SHALL 為「觸及的能力」（能力數）、「修改的需求」（MODIFIED 需求總數）、「移除的 scenario」（REMOVED-SCENARIO 宣告總數）、「新增／更名」（ADDED 與 RENAMED 需求數，顯示為「a ／ b」）；沒有任何 delta 規格時籤槽與數字磚缺席。

#### Scenario: delta 區段呈現色標標頭

- **WHEN** 檢視含 ADDED 與 MODIFIED 區段的 delta spec，MODIFIED 區段有三條需求
- **THEN** 能力頭顯示等寬能力名、計數徽章與「看正式規格」鈕；呈現綠色「新增」與琥珀色「修改」區段標頭，原始「ADDED Requirements」「MODIFIED Requirements」標題文字不出現在渲染結果；「修改」標頭之下第一條需求展開為需求段且左緣為琥珀色條，其餘兩條收合為一列

##### Example: 四種 delta 區段的色標對應

| 來源區段標題 | 標頭文字 | 色系 |
| ------------ | -------- | ---- |
| ## ADDED Requirements | 新增 | 綠（emerald） |
| ## MODIFIED Requirements | 修改 | 琥珀（amber） |
| ## REMOVED Requirements | 移除 | 紅（red） |
| ## RENAMED Requirements | 更名 | 藍（sky） |

#### Scenario: 新能力不出看正式規格

- **WHEN** 作用中變更的提案在 New Capabilities 列出 `doc-views`、Modified Capabilities 列出 `desktop-app`，兩者的 delta 規格都已載入，宿主提供開規格詳情頁的回呼
- **THEN** `desktop-app` 段的能力頭有「看正式規格」鈕，`doc-views` 段的能力頭沒有

#### Scenario: 無 delta 標記的規格照常渲染

- **WHEN** 檢視不含任何 delta 區段標題的規格文件
- **THEN** 內容整篇照現行 markdown 渲染呈現，無色標標頭、無需求段、無數字磚

#### Scenario: 移除 scenario 的提示框與計數

- **WHEN** 檢視 delta spec，其 MODIFIED 區段的需求「面板樣式（macOS）」內含兩行「<!-- REMOVED-SCENARIO: ready workspace 的區塊順序與分割線 -->」「<!-- REMOVED-SCENARIO: 進度條依階段深淺 -->」
- **THEN** 該需求段的需求文之前有 caution 提示框「本變更移除 2 個 scenario」，內列兩個刪除線名稱；註解原文不出現在渲染結果；數字磚「移除的 scenario」為 2；該需求收合時列上帶「移除 2 個 scenario」籤

#### Scenario: WHEN／THEN 兩欄與收合

- **WHEN** 檢視 delta spec 的一條需求，其需求文有五段、Scenario 五個，每個 Scenario 為「- **WHEN** …」「- **THEN** …」兩列點
- **THEN** 需求文只展開前三段並顯示「展開其餘 2 段需求文」鈕；「情境 · 5」小標之下五個 Scenario 各為一列且全部收起，沒有「還有 2 個 scenario」鈕；點其中一列後該 Scenario 展開，WHEN／THEN 為標籤欄與內容欄兩欄，其餘四列維持收起

#### Scenario: 規格的籤槽與數字磚

- **WHEN** 檢視本變更的規格文件，delta 涵蓋兩個能力：desktop-app（MODIFIED 5 條、REMOVED-SCENARIO 2 個）與 client-protocol（ADDED 1 條）
- **THEN** 籤槽為「修改 5」「新增 1」；數字磚為「觸及的能力 2」「修改的需求 5」「移除的 scenario 2」「新增／更名 1 ／ 0」；點 desktop-app 能力頭的「看正式規格」開 desktop-app 的規格詳情頁
