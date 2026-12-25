# Language — 共用詞彙

專案的正典詞彙。GUI 文案、artifacts 散文、skills 說明遵循此表；Rust 識別符、CLI 輸出（英文）、
結構標記（### Requirement: 等）不在此範圍。

## 原則

- 動詞直說結果：使用者看到動詞就能推出「按下去會發生什麼」。
- 一個概念一個詞：同義詞在 avoid 列出，舊文案陸續汰換；歷史 artifacts（已封存的討論／變更）不回改。
- 工程詞（meta 欄位名、kebab-case、slug 等）不出現在使用者可見文案，只出現在給 agent 的文件。
  - **明文例外（已退場）**：設定檔檔名（config.yaml、.speclink.yaml）得直出作為設定頁的頁簽標籤——與本原則刻意抵觸，經使用者裁定：開發者工具中檔案即最直觀的心智模型，人話標籤（如「專案設定／整合」）反而多一層對應。僅限頁簽標籤；其他使用者可見文案仍禁工程詞（desktop-window-and-settings-polish，2026-07-08）。此例外已退場：使用者改為與應用程式設定統一，專案設定分類欄的組名與分類名一律用概念名（「工作流程」組、「專案」組的「AI 工具」），設定檔檔名只出現在專案設定各頁標題下的等寬註記（如 `.speclink.yaml · tools`）（add-pi-cursor-tools，2026-11-10）。
  - **明文例外**：討論（discuss）的識別錨點得以 slug（kebab-case 檔名）直出——與本原則刻意抵觸，經使用者裁定：slug 是執行 CLI 動詞（如 `--from-discussion <slug>`）的把手，開發者工具中檔名即最直觀且可複製的識別，與 change 卡以名稱為題對稱；topic 一律降為描述／副標。僅限討論識別錨點（討論全卡標題、已轉出細列首行、討論詳情頁標題、系統匣討論項父標籤、變更詳情頁與已封存詳情頁的來源討論籤及其溢出浮層）與其複製鈕／複製動作（含系統匣的「複製 slug」）；其他使用者可見文案仍禁工程詞（desktop-card-identity，2026-07-09；範圍擴充：desktop-ux-polish，2026-07-11；範圍擴充：tray-copy-and-panel-mode，2026-07-16；範圍擴充：change-drawer-header-redesign，2026-08-04）。
  - **明文例外**：「worktree」得直出於 worktree 流程的使用者可見文案——與本原則刻意抵觸，經使用者裁定：worktree 是 git 的原生概念，本專案的使用者就是 git 使用者，直出即最短且無歧義的心智模型；任何中譯（「工作樹」「副本工作區」）都要多一層對應，且與使用者實際輸入的 `git worktree` 指令對不上。先例為 config.yaml 頁簽與討論 slug（同一條「開發者工具中原生詞即最直觀」的裁定線）。適用範圍：worktree 流程的使用者可見文案，含 `speclink list` 的 `[worktree]` 標示、兩個 worktree 技能的說明與輸出，以及後續 desktop 的卡片 worktree 標示與詳情頁分支資訊；其他使用者可見文案仍禁工程詞（討論 worktree-parallel-apply，2026-08-04）。

## 詞彙

### 轉為變更

- **definition**: 把討論中已談定的項目轉出成一個新的變更（change）——建立變更卡、提案的 Why 以結論（無結論時以 topic）預填、討論記為已轉出。不限已結論的討論：主場是討論未完時的中途轉出。對應引擎動詞 `discuss promote`。
- **avoid**: 促轉、promote（中文散文中）
- **why**: 「促轉」是自造縮譯，無法從字面推出結果；「轉為變更」與看板「變更」頁名直接呼應。定義自「已結論的討論」放寬：已結論的討論收尾單推 propose 的 --from-discussion 入口一次到位，轉為變更的主場改為中途轉出（propose-apply-handoff-updates，2026-08-27）。

### 已轉出變更

- **definition**: 討論的 promoted 狀態——至少連結一個變更（轉出新變更，或以引擎動詞 `discuss link` 併入既有變更）。看板上以「已轉出變更的討論」群組收合呈現。
- **avoid**: 已促轉
- **why**: 同上；名詞化後仍可讀。定義自「轉出過至少一個變更」放寬：ingest 型結論經 link 併入既有變更也走同一狀態與生命週期（discuss-link-verb，2026-07-08）。

### 再轉出一個變更

- **definition**: 對同一份討論再次轉為變更（一份討論可扇出多個變更）。
- **avoid**: 再促轉
- **why**: 扇出語意明確。

### 封存

- **definition**: 把完成的變更或收尾的討論移入 archive（`speclink/changes/archive/`、`speclink/discussions/archive/`），於「已封存」頁唯讀檢視。對應引擎動詞 `archive`。
- **avoid**: 歸檔
- **why**: 「封存」是 change 側與已封存頁的既定詞；同概念兩詞（歸檔/封存）曾在討論卡按鈕上並存。

### 退回提案中

- **definition**: 把誤開工的變更自「進行中」退回「提案中」——移除開工戳記（started_* 欄位），僅零工作痕跡（無已勾任務、無 touched 記錄）時可行。對應引擎動詞 `in-progress remove`。
- **avoid**: 撤回開工、取消開工、unstart（中文散文中）
- **why**: 動詞直說結果——按下去卡片回到哪一欄一目了然，與看板欄名「提案中」直接呼應。

### 衍生變更

- **definition**: 一份討論轉出的變更清單（討論詳情頁的分頁名；引擎欄位 `promoted_to`）。抽屜出身列的標籤縮寫為「衍生」，與「來自」「同源」同為兩字關係詞（drawer-provenance-links，2026-09-03）。
- **avoid**: 促轉分頁、子 change（使用者可見文案中）
- **why**: 分頁內容是「生出來的變更們」，不是動作本身。

### 輪

- **definition**: 討論的推進單位（引擎的 round）。文案寫「N 輪」「討論 N 輪」。
- **avoid**: 回合、N 回合
- **why**: 口語、更短。

### 背景

- **definition**: 討論記錄的 Context 區段（討論詳情頁分頁名）。
- **avoid**: 脈絡（分頁名中）
- **why**: 較常用的日常詞。

### 專案說明

- **definition**: `speclink/config.yaml` 的 `context` 欄位——注入 AI 指令的專案自由文字說明（專案設定的分類名）。
- **avoid**: context（使用者可見文案中）、背景（此概念上）
- **why**: 「背景」已被討論記錄的 Context 區段佔用，同詞兩義會混淆；對齊 Spectra 用詞。2026-07-07 討論「config-context-與-rules-gui-編輯」定案。

### 產出規則

- **definition**: `speclink/config.yaml` 的 `rules` 欄位——依 artifact 注入產出指令的規則清單（專案設定的分類名）。
- **avoid**: rules（使用者可見文案中）、規則（單獨使用時）
- **why**: 「產出」點明規則作用於 artifacts 的產出過程；對齊 Spectra 用詞。2026-07-07 討論「config-context-與-rules-gui-編輯」定案。

### 產出流程

- **definition**: `speclink/config.yaml` 的 `schema` 鍵概念——一個變更會產出哪些文件、什麼順序的定義（設定頁的檢視／切換／複製為專案版區段名）。
- **avoid**: schema（使用者可見文案中）
- **why**: 與「產出規則」「產出政策」同族，字面可推出「這個變更會產出哪些文件、什麼順序」；schema 僅留於技術 token（鍵名、CLI 指令、識別符如 spec-driven）。經使用者裁定用譯詞（desktop-schema-panel，2026-08-20）。
- **明文例外（已退場）**：設定頁產出流程頁籤直出「Schema」的例外（desktop-schema-panel，2026-08-22）已隨設定分類欄取代頁籤而退場（desktop-settings-mode，2026-10-10）；分類名與頁標題皆為「產出流程」，不再有例外。

### 審查規則

- **definition**: `speclink/config.yaml` 的 `review` 區塊——審查關卡 Standards 軸的預設清單模式（`extend` 沿用並追加、`replace` 整份換掉）與依嚴重度（critical、warning、suggestion）分組的專案規則（專案設定「品質關卡」底下的頁名）。
- **avoid**: review rules（中文散文中）、自訂規則（指此概念時）
- **why**: 與「產出規則」同族，字面即可推出用途——一個管產出、一個管審查。2026-10-14 討論「custom-review-rules」定案。

### 待收尾

- **definition**: 等使用者執行動詞的卡片——已就緒（任務全數完成、等待封存）的變更＋已結論未轉出（等待轉為變更或封存）的討論。專案分頁徽章顯示的即為待收尾數。
- **avoid**: 進行中（此概念上）、待處理、pending（使用者可見文案中）
- **why**: 「進行中」代表 agent 在做事、不需要人；徽章要傳達的是「有事等你動手」的行動訊號，兩者混用會讓徽章失去催辦意義。2026-07-11 討論「spec-archive-drawer-ux」定案。

### 換頁

- **definition**: 清單分批瀏覽（pagination）。artifacts 散文稱「換頁」；UI 文案不出現「換頁／分頁」名詞，僅用「上一頁」「下一頁」「第 N／M 頁」。詳情頁的 tab 稱「分頁」（提案／設計／任務／規格／排程／審查／驗證分頁），不稱「頁籤」（drawer-quality-ticket-tab，2026-09-22 補註）。
- **avoid**: 分頁（pagination 語意上）
- **why**: 「分頁」已被詳情頁 tabs 語意佔用（提案／設計／任務／規格分頁），同詞兩義會使規格與討論記錄歧義。2026-07-11 討論「specs-archive-pagination」定案。

### 專案代號

- **definition**: project key——建立專案時指定、之後不可變更的識別字串。介面以唯讀文字呈現並標示「建立後不可變更」，與可更名的「專案名稱」分離。
- **avoid**: Project key、project key、專案 key、專案 ID（使用者可見文案中）
- **why**: 「key」在中文文案裡會與「金鑰」混淆（同一個介面上還有存取金鑰）；「代號」點明它是識別而非密鑰。2026-07-25 變更「admin-console-redesign」定案。

### 儲存庫代號

- **definition**: repo key——建立儲存庫時指定、之後不可變更的識別字串。與「專案代號」同一語彙，同樣以唯讀文字呈現。
- **avoid**: Repo key、repo key、儲存庫 key
- **why**: 同「專案代號」。2026-07-25 變更「admin-console-redesign」定案。

### 建立專案

- **definition**: 新增一個專案（含指定專案代號與名稱）的動作，管理面「專案與儲存庫」頁的 primary action。
- **avoid**: 建立 project、新增 project
- **why**: 中英夾雜的動作名無法與頁名「專案與儲存庫」呼應；工程詞不出現在使用者可見文案。2026-07-25 變更「admin-console-redesign」定案。

### 存取金鑰

- **definition**: Personal Access Token（PAT）——使用者自助建立、供遠端工作流程以其身分連線的長效憑證。明文只在建立時顯示一次。
- **avoid**: Personal Access Tokens、PAT、權杖、token（使用者可見文案中）
- **why**: 「PAT」是縮寫工程詞，使用者無法從字面推出用途；「存取金鑰」同時說明了「拿來存取」與「是機密」。2026-07-25 變更「admin-console-redesign」定案。

### 登入工作階段

- **definition**: Web session——瀏覽器登入後持有的 cookie 工作階段，帳號頁以唯讀清單呈現其建立與到期。
- **avoid**: Web Sessions、session（使用者可見文案中）
- **why**: 「session」未譯時與「裝置登入」難以區分；「登入工作階段」明示它是這一次瀏覽器登入的存續期。2026-07-25 變更「admin-console-redesign」定案。

### 資料結構版本

- **definition**: identity schema version——識別資料庫的結構版本，呈現於系統頁的執行環境與總覽的系統健康摘要。
- **avoid**: Schema 版本、schema version、識別 schema
- **why**: 「schema」對非開發者無意義，且遷移動作的文案（「執行資料結構遷移」）本來就用「資料結構」，兩處必須同詞。2026-07-25 變更「admin-console-redesign」定案。

### 待送佇列

- **definition**: outbox backlog——某個範圍尚未同步出去的事件筆數，呈現於系統頁的儲存狀態。
- **avoid**: Outbox backlog、outbox、backlog
- **why**: 「backlog」在中文語境常被讀成「待辦事項」，與總覽的「需要處理」撞義；「待送佇列」點明是「還沒送出去的東西排著」。2026-07-25 變更「admin-console-redesign」定案。

### 儲存後端

- **definition**: 示範用 server 用來存規格文件的儲存——三個儲存接口範例之一（sqlite、postgres、serverfs）與它是否可用，統一以「儲存後端」為主詞，呈現於系統頁。
- **avoid**: Store、Store 狀態、store driver（使用者可見文案中）
- **why**: 「Store」單獨出現時看不出是什麼的儲存；統一主詞後，「儲存後端目前無法使用」這類降級訊息才讀得通。2026-07-25 變更「admin-console-redesign」定案。定義原本寫的是舊儲存層的實作與它的契約版本、等級、能力；舊儲存層已移除，示範用 server 改用三個儲存接口的範例，系統頁只顯示種類與是否可用，定義跟著改（docs-embedded-host，2026-11-18）。

### 審查

- **definition**: 對 change 實作的 code review——工藝品質檢查（repo 慣例＋code smells＋bug 獵捕），與「驗證」並行的可選品質關卡。對應 skill `/speclink-review` 與引擎動詞 `review`。狀態詞：審查中（工單未結）、已審查（蓋章）、已審查·其後有變動（失效降級）、曾審查未通過（封存時工單無章）。
- **avoid**: code review、代碼審查、覆審（使用者可見文案中）
- **why**: 「審查」單詞直說動作，與「驗證」形成對仗的兩個品質關卡——一管工藝、一管合規。2026-07-31 討論「code-review-stage」定案。

### 驗證

- **definition**: 對 change 實作的 spec 合規檢查（verify 三維度：完整、正確、一致），與「審查」並行的可選品質關卡。對應 skill `/speclink-verify`。狀態詞同構：驗證中、已驗證、已驗證·其後有變動、曾驗證未通過。
- **avoid**: verify（中文散文中）、校驗
- **why**: 與「審查」對仗；兩站在看板上的章與狀態詞必須同構，使用者才能以同一心智模型讀懂兩種標示。2026-07-31 討論「code-review-stage」定案。

### 首輪

- **definition**: 工單的 discovery 輪——第一輪、唯一的全面盤點，對整個變更範圍逐檔檢查。詳情頁的工單分頁以「首輪」標示 phase 為 discovery 的輪次；沒有 phase 的舊工單輪次不標階段詞。
- **avoid**: 發現輪、discovery 輪（中文散文中）
- **why**: 「發現」在繁中讀不出「第一次全面看過」的意思；「首輪」直說它是第一輪，且與「複驗」對仗。2026-09-22 變更「drawer-quality-ticket-tab」定案。

### 複驗

- **definition**: 工單的 validation 輪——只判前輪 findings 是否修好與修補 patch 的直接回歸，不重新全面盤點。詳情頁的工單分頁以「複驗」標示 phase 為 validation 的輪次。審查站與驗證站的工單都有這種輪，詞通用。
- **avoid**: 驗證輪、複審、validation 輪（中文散文中）
- **why**: 「驗證輪」與驗證站撞名——審查工單也有 validation 輪，叫它「驗證輪」會被讀成驗證站的輪；「複審」又只像審查站的詞。「複驗」兩站通用、直說「再驗一次前輪的結果」。2026-09-22 變更「drawer-quality-ticket-tab」定案。

### 手動任務

- **definition**: agent 無法代行、需使用者親手操作的任務——不限於測試,人工驗收、建立外部服務帳號、放置金鑰等人工操作皆屬之;tasks.md 以 `[M]` 前綴標記,任務列以「手動」徽章呈現。品質關卡與失效判定的寫碼任務計數把這類任務排除在外。
- **avoid**: 手動測試(此概念上)、人工測試、手工測試、手動驗證(標記語境中)、manual test(中文散文中)
- **why**: 「手動」點出誰動手(使用者不是 agent),「任務」不預設做什麼——原詞「手動測試」把標記綁死在測試上,使用者看到徽章會以為只有測試能標 `[M]`,起草時漏標需人親手操作的前置項。徽章只出「手動」二字,與看板的「待手動」章共用同一個詞根,兩處標示才讀得成同一件事;「手動測試」帶「此概念上」的語境限定退出機械守門——指真測試的正當用法(如「每日手動測試」)不因此被誤判。2026-08-11 討論「task-marker-ui-and-parallel-removal」定案為「手動測試」,2026-08-14 討論「manual-marker-scope-beyond-tests」放寬語意並改名。

### 待手動

- **definition**: 寫碼任務全部完成、僅餘未勾的手動任務未完成的變更狀態——看板卡片以行內小章標示,tooltip 載明剩餘項數。這是「輪到使用者了」的訊號,與「寫碼寫到一半」的同分數進度明確區分。
- **avoid**: 待手測、等待驗收、待人工、待手動測試、awaiting manual(中文散文中)
- **why**: 三字短語塞得進卡片 tooltip,且與「手動任務」同詞根;「待手動」讀起來就是「輪到你動手」,原詞「待手測」隨標記語意放寬而詞根斷裂——章說「手測」、徽章說「手動」,使用者得自己對應兩個詞。「等待驗收」聽起來像流程關卡,實際只是還有幾個手動任務沒勾。2026-08-11 討論「task-marker-ui-and-parallel-removal」定案為「待手測」,2026-08-14 討論「manual-marker-scope-beyond-tests」改名。

### 改進討論

- **definition**: kind 為 improve 的討論——由 `/speclink-improve` 掃描 codebase 主動提出 candidates 的討論記錄。與一般討論的差別只在誰帶題目：一般討論由使用者帶題，改進討論由模型提案；下游的輪、結論、轉出、封存完全相同。看板卡片與討論詳情頁以小章標示。
- **avoid**: improve 討論、架構討論
- **why**: 名詞直說內容——「改進」點出討論在談什麼，「討論」點出它是哪種記錄；與卡片 tooltip 及詳情頁標示文案一致。2026-08-01 討論「architecture-improve-flow」定案。

### 詳情頁

- **definition**: 點卡片或列後主區整個換成該項目的頁（變更／討論／規格／已封存四種），麵包屑與 Esc 回原頁。
- **avoid**: 抽屜、詳情面板
- **why**: 「抽屜」是元件模式的內部代稱，不是台灣使用者的說法（2026-08-14 變更「zh-tw-vocabulary-drawer-and-quality-station」定案）。2026-10-09 討論「desktop-ui-redesign」cut 3b 裁定詳情不再從右側滑出、改為佔滿主區的頁，「面板」隨之失準；「詳情頁」直說裝什麼（單一項目的詳情）與是什麼（一頁）。程式碼識別符（`SpecDrawer`、`ArchivedDrawer` 等）與 CSS 類名不在本表範圍，不隨之更名。

### 品質關卡

- **definition**: 封存前的兩道可選實作品質檢查——「審查」（工藝品質）與「驗證」（spec 合規），兩者並行、由使用者判斷是否執行。對應 skill `/speclink-review`、`/speclink-verify` 與兩站合跑的 `/speclink-quality`。也是桌面 app 專案設定分類欄的上層分類，底下有審查規則、子代理模型兩頁。
- **avoid**: 品質站
- **why**: 「站」在繁中讀起來像停靠的地點，「關卡」才有「要過得了才放行」的語感，與這兩道檢查擋在封存之前的實際作用相符。2026-08-14 變更「zh-tw-vocabulary-drawer-and-quality-station」定案。

### 子代理模型

- **definition**: 品質關卡派出子代理時用的模型，依站（審查、驗證）與 AI 工具設定（`speclink/config.yaml` 的 `subagent_model`），沒設定時沿用主對話的模型（專案設定「品質關卡」底下的頁名）。
- **avoid**: subagent model（中文散文中）
- **why**: 「子代理」與技能說明的 sub-agent 對應，「模型」直說設定的是什麼；不叫「審查模型」，因為驗證站也用同一個設定。2026-11-10 討論「station-subagent-model」定案。

### 溯源

- **definition**: 沿「規格 → 變更 → 討論 → 程式碼」的鏈回答某功能怎麼來的、為什麼這樣設計——列出動過該 capability 的封存變更、來源討論與其扇出、逐任務觸及檔案，最後以現行程式碼確認現況。對應引擎動詞 `trace` 與 skill `/speclink-trace`。
- **avoid**: 追溯、trace（中文散文中）
- **why**: 「追溯」偏司法與稽核語感且不成對；「溯源」直說結果——找到源頭，與動詞名 trace、技能名 speclink-trace 對齊，使用者在指令與答案裡看到的是同一個詞。2026-08-22 變更「feature-provenance-skill」定案。

### 規格基準

- **definition**: baseline 技能（`/speclink-baseline`）的產出——依既有 code 與 tests 的目前行為建立的第一批正式 specs，作為後續變更比較與疊加的基準。與「Apply baseline」（品質關卡的凍結點：開工前記錄的 HEAD 與初始 dirty 檔）是兩個概念，各自帶修飾詞並存、互不取代。
- **why**: baseline 一詞在專案內已有多個帶修飾詞的複合用法（Apply baseline、smell baseline、交付基線）；技能 id 直用 baseline（舊稱 onboard），其產出以「規格基準」稱呼並與 Apply baseline 明文分立，避免同詞兩義。2026-09-01 變更「rename-onboard-to-baseline」定案。

### 手冊

- **definition**: 由正式規格生成、給人閱讀的 wiki 式操作文件，存於 speclink/manual/。生成與導覽對應 skill `/speclink-manual`；頁格式契約為 capability `manual-pages`。
- **avoid**: 說明書、指南、使用文件
- **why**: 一個概念一個詞，與技能名 manual 與 desktop 頁名對齊；「說明書／指南／使用文件」三詞在專案內同時指向手寫的 docs 與規格衍生的手冊，讀者分不出來源。2026-09-02 變更「manual-skill」定案。

### 導覽

- **definition**: manual 技能的對話內互動模式——AI 以手冊（無手冊時以規格）為索引帶使用者走旅程，隨問隨答，每個回答附出處。以 `/speclink-manual 導覽`（或 tour）觸發，過程零寫檔。
- **avoid**: 教學、tour（中文散文中）
- **why**: 動詞直說結果——「導覽」讀起來就是有人帶著走一遍；「教學」預設有課程與練習，與實際行為不符。2026-09-02 變更「manual-skill」定案。

### 可能過期

- **definition**: 手冊頁 sources 任一項所指的規格範圍內，任一 @trace updated 時戳「在該頁 generated 之後」的狀態。一項只寫 capability 名時範圍是整份規格；寫成 `capability#Requirement 名` 錨定時範圍只有該條 Requirement 段落，錨定找不到（Requirement 改名或刪除）也算過期。兩邊都是帶時區偏移量的 RFC 3339 時戳時，規格時戳嚴格晚於頁時戳才算（同秒不算）；任一邊只有純日期時，規格的日曆日不早於（晚於或同日）頁的日曆日即算。生成模式只重生這種頁（內文不變者只推進 generated）；desktop 手冊頁以同一基準標示（manual-stale-time-granularity，2026-09-07；粒度降到 Requirement：manual-stale-requirement-anchor，2026-09-11）。
- **avoid**: 過時、stale（中文散文中）
- **why**: 與規格的「過期」章語意平行——都是「源頭比衍生物新」；加「可能」是因為日期比對只證明來源動過，不證明內容真的變了。2026-09-02 變更「manual-skill」定案。

### 專案（開啟的工作目錄）

- **definition**: 桌面 app 開著的一個工作目錄——本機資料夾或 server 上的 Project／Repo；圖示列一個方塊＝一個專案，專案欄的四頁與專案設定都屬於它。Speclink Herd 左欄的一組也是一個專案：使用者加入的一個本機資料夾，底下列出在裡面工作的 agent 與終端機。
- **avoid**: Workspace、workspace、工作區、專案分頁（使用者可見文案中）
- **why**: 「新增 Workspace」「加入專案」「專案分頁」三處指同一件事，依「一個概念一個詞」收斂為「專案」；與 server 端的 Project 詞義分層——server 的 Project 是 scope 的上層分組，中文一律寫「Project／Repo」。Workspace 與 workspace 為純 ASCII，依 `ui-copy-vocabulary` 的既有設計不入機械守門集，由撰稿時人工判斷。討論「desktop-ui-redesign」第 5 回合提出詞彙漂移、結論定案，2026-10-08 變更「desktop-shell-redesign」落地。

### Server

- **definition**: speclink server 服務端——桌面 app 連線的那一端（`speclink-server`）。桌面「新增專案」第一步的來源卡、其下一步標題與伺服器連線說明皆以此稱之。
- **avoid**: Speclink Server
- **why**: 使用者要選的是「哪一台 server」，不是「哪一個品牌的 server」；品牌前綴綁死了通用概念，且同一個 chooser 內既有的「遷移到 Server…」「以 Server 為準」早已不帶前綴，前後不一致。直出英文而非中譯，沿用既有的「開發者工具中原生詞即最直觀」裁定線（先例：config.yaml 頁籤、討論 slug、worktree 直出）——本專案的使用者就是會 curl 自己那台 server 的開發者。此 avoid 詞為純 ASCII，依 `ui-copy-vocabulary` 的既有設計不入機械守門集，由撰稿時人工判斷。「Server」與「伺服器」的中英用詞統一是另一個待決問題，本詞條不預判其結果。2026-09-03 變更「server-wording-debrand」定案。

### 更新日誌

- **definition**: 每個 release 版本的白話更新內容——`apps/desktop/src/release-notes/release-notes.json` 為唯一真相，repo 根的 CHANGELOG.md 與 GitHub Release 說明的更新內容片段都由它衍生。桌面設定頁「軟體更新」卡的按鈕與對話框瀏覽模式的標題皆以此稱之；自動彈出模式的標題「X.Y.Z 更新內容」是其中某一版的內容，同族不同層、不另立詞條。
- **avoid**: 更新資訊、release notes（使用者可見文案中）、changelog（使用者可見文案中）
- **why**: 與「軟體更新」卡同族，「日誌」點明是逐版紀錄而不是單次通知；「更新資訊」讀不出逐版，release notes／changelog 是工程詞。2026-09-09 變更「release-changelog-whats-new」定案。

### 正式規格

- **definition**: `speclink/specs/<capability>/spec.md`——封存後的現況唯一真相，對照 OpenSpec 的 specs。與變更裡的「delta 規格」（`speclink/changes/<name>/specs/`，封存時合併進正式規格）成對；英文維持 specs／canonical specs。
- **avoid**: 正典規格、正典 spec、正典 specs、規格正典、正典（指這個規格集合時）
- **why**: 「正典」讀不出「合併後的定案」，與 delta 對著看才分得清哪個是草稿、哪個是定案。「正典」在專案內另有正典詞彙、正典值、正典化、正典 YAML 等別義，那些不改。2026-09-12 討論「canonical-spec-zh-wording」定案。

### 文件樹

- **definition**: 詳情頁（變更、討論、已封存）的左欄——身分區、「文件」節點與「狀態」列，與手冊頁的側欄樹對稱；一個節點是一整份文件，點擊即切換閱讀卡。
- **avoid**: 文件分頁列
- **why**: 節點是整份文件、不是分頁；左欄管頁與頁之間、右欄管頁內，與手冊頁同一套分工。2026-10-12 變更「desktop-detail-doc-tree」定案。

### 本頁目錄

- **definition**: 閱讀卡右側、自渲染後標題推導的錨點列——點擊捲至該段、捲動時高亮目前段；手冊頁與詳情頁共用。
- **avoid**: 右欄目錄
- **why**: 手冊頁既有詞（i18n `manual.toc`），詳情頁沿用同一詞，學一次就通。2026-10-12 變更「desktop-detail-doc-tree」定案。

### 數字磚

- **definition**: 閱讀卡標題下、由文件結構推出的計數格，最多四格；推不出時整列缺席。
- **avoid**: KPI 磚
- **why**: 不是指標儀表，是文件本身的計數。2026-10-12 變更「desktop-detail-doc-tree」定案。

### 完整測試

- **definition**: repo 慣例的整套測試——本 repo 為 root `npm run test:all`，CI 守門跑同一組；對照詞「只跑受影響面的測試」（config-skill 與 speclink/config.yaml 的既有寫法）。英文維持 full test suite。
- **avoid**: 全量
- **why**: 「全量」不是台灣慣用詞。專案內它另有四種意思，依「修飾動作用『全部』、指一整套東西用『完整』」改寫：全部重新載入／查詢／收斂、全部任務計數、全部重新產生、完整投影。2026-10-15 討論「test-speed-and-wording」定案。

### 不改規格

- **definition**: 內建 schema `no-spec-change`，給不改任何正式規格承諾行為的變更（重構、用詞修正、平台小調整）：只有 proposal、design（選用）與 tasks，沒有 delta spec。判準只有一個——「這個變更會不會改到正式規格承諾的行為？」不會才選它；會就用 spec-driven。
- **avoid**: quick-fix、小修正 schema
- **why**: 名字講判準，不講大小或速度：修 bug 多半要寫 delta 把正確行為釘住（52 個修 bug 的變更有 51 個寫了 delta），所以修 bug 不等於不改規格，「小修正」「quick-fix」會讓人把修 bug 歸到這裡。`skip-specs` 不列入 avoid：它是 `speclink archive --skip-specs` 的真實旗標，docs 有合法存量。2026-10-21 討論「positioning-and-process-cost」定案。

### 本機專案

- **definition**: 規格放在 repo 的規格資料夾（預設 `speclink/`）、用 Git 協作的專案。一個人用它就夠。英文是 local project。
- **avoid**: （無）
- **why**: 使用者要選的是「規格放在哪裡」，不是一種技術。和「遠端專案」成對，取代 README 原本的「Local Repo」說法；「本地」「Local Repo」的存量不追討，新寫的段落用這個詞。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 遠端專案

- **definition**: 規格由一台 Server 持有的專案；checkout 裡沒有規格檔，CLI 與 Speclink Desktop 經 HTTP 讀寫。Server 可以是內嵌了引擎的宿主，也可以是官方的示範用 server。英文是 remote project。
- **avoid**: 團隊模式、Remote Store
- **why**: 「Remote Store」把儲存的實作當成使用者要認識的東西，「團隊模式」讓人以為是一個開關。使用者看到的只有「這個專案的規格在遠端」。「遠端模式」不列入 avoid：它不違反這個用詞，存量也大，新寫的段落用「遠端專案」。Remote Store 是純 ASCII，不入機械守門集，由文件的中英對照檢查直接禁止。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 宿主

- **definition**: 把引擎內嵌進自己後端程序的系統。帳號、登入、權限與儲存都由它自己負責；speclink 只提供引擎與宿主套件。英文是 host。
- **avoid**: （無）
- **why**: 整合者需要一個詞指「接 speclink 的那個系統」，並和 speclink 提供的部分分開。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 內嵌

- **definition**: 在宿主的程序裡執行引擎，相對於連到另一台 server。英文是 embed。
- **avoid**: （無）
- **why**: 講「怎麼蓋出 Server」時用這個詞；講「規格在哪裡」時用本機與遠端。兩組詞不混用。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### SDK

- **definition**: npm 套件 `@speclink/engine` 這個工具箱；引擎是裡面的一件，另外有宿主套件、儲存接口的契約與合格測試。
- **avoid**: （無）
- **why**: SDK 是工具的名字，不用它統稱整塊遠端功能：連到官方 server 的遠端專案沒有用到它。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 宿主套件

- **definition**: speclink 提供給宿主的那一層——每次呼叫帶身分與範圍、兩個掛鉤（執行前可以拒絕、提交後只能旁觀），以及給 CLI 與 Speclink Desktop 的 HTTP 入口。官方的示範用 server 也用它組成。英文是 host kit。
- **avoid**: 主機套件
- **why**: 「主機」讀起來像一台機器；這一層是給宿主的程式用的，和「宿主」同一個詞根才對得上。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 儲存接口

- **definition**: 宿主實作的三個函式——列出、讀取、提交。引擎的全部讀寫都經過它們；一次提交全部成功或全部不做。英文是 store port。
- **avoid**: （無）
- **why**: 和「儲存後端」分開：儲存接口是契約，儲存後端是示範用 server 選用的那一個實作。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 入口

- **definition**: 宿主套件接收請求的地方，有兩個：給 CLI 與 Speclink Desktop 的 HTTP 入口，與給宿主 Agent 工具的呼叫入口。英文是 entry point。
- **avoid**: （無）
- **why**: 宿主只要知道「請求交到哪裡」；兩個入口共用同一個儲存與同一組掛鉤。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 合格測試

- **definition**: 檢查一個儲存接口的實作是否符合契約的那一組檢查；Rust 的實作與 JavaScript 的實作跑同一份。英文是 conformance tests。
- **avoid**: （無）
- **why**: 宿主寫完三個函式之後要有一個明確的「過了沒」。2026-11-10 討論「embedded-host-needs」定案，2026-11-18 變更「docs-embedded-host」落地。

### 對話用語

- **definition**: 技能跟使用者說話的方式，是工作流程設定的一個政策欄位（`conversation`），有「白話」與「技術」兩個值，沒設定時是白話。只管技能對使用者說的話；討論記錄、提案、工單等寫下來的文件照各步驟的規定寫，不跟著切換。個人可用環境變數 `SPECLINK_CONVERSATION` 覆寫，也可以在對話裡直接要求換個說法（只管那一次對話）。英文是 conversation wording。
- **avoid**: 對話風格、說話風格、口吻
- **why**: 這個設定改的是用詞，不是語氣或風格；「用語」直接說出它改的是哪些字。2026-12-03 討論「non-engineer-stages」定案，2026-12-03 變更「conversation-wording-setting」落地。

### 白話

- **definition**: 對話用語的預設值（`plain`）。技能講一件事做什麼、對使用者有什麼不同，不講程式內部的名稱（函式、型別、hook、callback 的名稱、檔案路徑、標記的寫法）；使用者要親手輸入的指令、畫面上看得到的名稱、使用者自己先講的詞，以及要使用者親手打開的檔案照樣講名稱。白話不減少技能要問的事與要回報的事。
- **avoid**: 非工程模式、口語模式、新手模式
- **why**: 選項名稱標示的是說法，不是人：寫程式的人也會選白話，所以不用「工程／非工程」或「新手」這類標示人的詞。2026-12-03 討論「non-engineer-stages」定案，2026-12-03 變更「conversation-wording-setting」落地。

### 技術

- **definition**: 對話用語的另一個值（`technical`）。技能照程式的名稱講，也就是加入白話之前的講法。
- **avoid**: 工程模式、專業模式、進階模式
- **why**: 同「白話」：標示說法，不標示人，也不暗示比白話高一級。2026-12-03 討論「non-engineer-stages」定案，2026-12-03 變更「conversation-wording-setting」落地。

### 開工

- **definition**: 在 Speclink Herd 裡開一個新的 agent，並立刻交給它一件事。看板卡片上的「開工」是替一個還沒做完、前面沒有變更要等的變更實作；「全部開工」是把現在能一起做的各開一個；技能跳窗的「開新的 agent 並開工」是執行選好的那個技能。開工一律開新的 agent，交給已經開著的 agent 是「下一步」。例外是終端機右邊的看板清單與從那裡打開的詳情：沒有人在做、左邊的 agent 閒著時，開工交給它。
- **avoid**: 動工、啟動實作
- **why**: 使用者看到的是「有人開始做這件事」，不是某個技能的名稱；做法（worktree 或主資料夾）在按下之後才選，所以不寫在按鈕上。2026-12-25 討論「speclink-herd-steps-2-to-4」定案，變更「add-herd-start-work」落地。定義自「只有實作」放寬到技能跳窗的每一個技能：按下去一樣是有人開始做（restyle-herd-skill-picker，2026-12-26）。看板清單的例外：使用者自己開的 agent 就在旁邊，再開一個會讓它空著（add-herd-side-board，2026-12-26）。

### 下一步

- **definition**: 卡片依變更或討論的狀態建議的那一個動作，例如合併、品質關卡、封存並提交。送給正在做它的 agent，沒有時開一個新的；規則和 Herdr 面板相同。終端機右邊的看板清單與從那裡打開的詳情例外：沒有人在做、左邊的 agent 閒著時，交給它。
- **avoid**: 下個步驟
- **why**: 一張卡片同一時間只建議一個，使用者照著按就能從實作做到封存；其他能用的技能放在卡片的選單，不叫下一步。2026-12-25 討論「speclink-herd-steps-2-to-4」定案，變更「add-herd-start-work」落地。看板清單的例外同「開工」（add-herd-side-board，2026-12-26）。

### 手動驗收

- **definition**: 在 Speclink Herd「變更」頁裡，把各個變更要使用者自己試的手動任務集中成一份清單；試過沒問題按「通過」才打勾，有問題就交給 agent 處理，也可以先請 agent 代測。
- **avoid**: 人工驗收、手動測試頁
- **why**: 手動任務不只有測試，也有看結果決定收不收的，所以叫驗收；「手動」和任務清單上的「手動任務」同一個詞，看得出是同一件事。2026-12-25 討論「speclink-herd-steps-2-to-4」定案，變更「add-herd-manual-checks」落地。
