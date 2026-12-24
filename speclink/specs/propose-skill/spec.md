# propose-skill Specification

## Purpose

/speclink-propose 技能的輸入來源處理：--from-discussion 時跟隨討論的 Source doc 引用與疊加語意、--from-doc 以文件為直接輸入的入口，以及起草任務時替需使用者親手操作的項目標上手動任務標記。本 capability 保證提案能完整承接討論或文件裡已經談定的內容，不必使用者重述一遍。

## Requirements

### Requirement: from-discussion 跟隨 Source doc 引用與疊加語意

內嵌 speclink-propose 技能（事實來源 crates/engine/speclink-core/assets/skills/propose.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 規定：以 --from-discussion 讀取討論記錄時，若記錄的 Context 含 Source doc: <路徑> 行，代理人 SHALL 讀取該原始文件，並以疊加語意合成提案內容——文件為底層、討論為勝出層：討論有決定的 SHALL 以討論為準；討論未觸及的文件內容 SHALL 補位採用；討論記錄 Ruled out 的內容 SHALL NOT 出現在提案中。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 渲染產物含疊加語意三規則

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-propose 技能檔 SHALL 含疊加語意三規則：討論決定優先、討論未觸及者以文件補位、Ruled out 內容不得復活於提案

#### Scenario: Ruled out 內容不復活

- **WHEN** 原始文件主張作法 X，而討論記錄的 Ruled out 否決了 X 並於 Conclusion 決定作法 Y
- **THEN** 技能檔 SHALL 規定產出的提案採 Y，且 X SHALL NOT 以任何形式出現於提案內容

#### Scenario: 記錄無 Source doc 行時照舊

- **WHEN** 討論記錄的 Context 無 Source doc 行
- **THEN** 技能檔 SHALL 規定 from-discussion 流程與現行相同，無額外文件讀取步驟


<!-- @trace
source: discuss-propose-from-docs
updated: 2026-07-31
code:
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - docs/workflow.md
  - docs/workflow.zh-TW.md
-->

---
### Requirement: from-doc 直接文件入口

技能檔 SHALL 規定 propose 認得 --from-doc <路徑> 引數慣例：使用者以該引數指定文件時，代理人 SHALL 讀取該文件作為需求來源建立提案，無需既存討論。requirement source 優先序 SHALL 為：明確需求描述引數 → --from-doc 指定文件 → 討論記錄 → plan 檔偵測 → 對話上下文；既有 plan 檔偵測（plan mode 對話觸發、限 plan 檔目錄）SHALL 保留並存。技能檔並 SHALL 規定出處記錄：以 --from-doc 建立的提案，其 proposal 的 Why 或 Impact 段 SHALL 含一行 Source doc: <路徑>，留存來源文件出處。本慣例與出處記錄均屬技能文字約定，SHALL NOT 要求引擎新增旗標或改變任何 CLI 語法。

#### Scenario: 渲染產物含 from-doc 入口與優先序

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔的需求來源段落
- **THEN** 技能檔 SHALL 含 --from-doc <路徑> 慣例與五級優先序（明確引數、--from-doc、討論記錄、plan 檔偵測、對話上下文），且既有 plan 檔偵測段落保留

#### Scenario: from-doc 提案留存出處

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔的 --from-doc 段落
- **THEN** 技能檔 SHALL 規定以 --from-doc 建立的提案於 proposal 的 Why 或 Impact 段含一行 Source doc: <路徑>，留存來源文件出處

#### Scenario: 未給 from-doc 時行為照舊

- **WHEN** 使用者未帶 --from-doc 引數
- **THEN** 技能檔 SHALL 規定需求來源判定與現行相同，無額外文件讀取步驟

<!-- @trace
source: discuss-propose-from-docs
updated: 2026-07-31
code:
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - docs/workflow.md
  - docs/workflow.zh-TW.md
-->

---
### Requirement: 手動任務的起草標記

propose 技能文字 SHALL 指示 tasks 起草時對手動任務(agent 無法代行、需使用者親手操作的任務——人工驗收、建立外部服務帳號、放置金鑰等,不限於測試)加 `[M]` 前綴標記,使寫碼與人工操作的完成度得以分開判讀;agent 做得到的任務(寫碼與自動化測試)SHALL NOT 加此標記。指引 SHALL 以正誤例並列(對比對)呈現:正例(`[M]` 緊接 checkbox、編號在後)與誤例(編號在前)並列,附後果說明(引擎不認、任務被算成寫碼任務而卡住完成度)與「checkbox 後恰一個空格」規則,SHALL NOT 僅給正例。技能模板 SHALL 於 claude 與 codex 兩工具正典化生成,golden 對照涵蓋。

#### Scenario: 起草含人工操作的 tasks

- **WHEN** 提案含「開啟文件實際操作確認」類的人工驗收項與「至外部服務建立帳號」類的人工前置項,propose 流程產出 tasks.md
- **THEN** 該等任務行皆帶 `[M]` 前綴且緊接 checkbox(編號在標記之後),agent 可自行執行的寫碼與自動化測試行不帶

#### Scenario: 對比對指引呈現

- **WHEN** 閱讀 propose 技能檔的 `[M]` 起草指引
- **THEN** 正例與誤例並列可見,並載明誤寫後果與 checkbox 後恰一個空格的規則

#### Scenario: 技能模板生成

- **WHEN** 執行 speclink update
- **THEN** claude 與 codex 的 propose 技能檔含 `[M]` 對比對起草指引,與 golden 對照一致

<!-- @trace
source: manual-marker-scope-beyond-tests
updated: 2026-08-14
-->

---
### Requirement: 收尾盤點提案中變更的執行順序

技能檔 SHALL 規定：propose 完成、給出下一步建議之前，代理人 SHALL 以 list 動詞的 JSON 輸出列出作用中變更名；作用中變更只有本次建立者時 SHALL 維持既有出邊、SHALL NOT 展開盤點段。有兩個以上時 SHALL 只針對本次建立的變更判定軟依賴——讀其他變更的 proposal Impact，判定本變更是否建立在某變更的成果上或動到同一段程式碼；有則 SHALL 執行 `speclink change depends <本變更> --on <前置>...` 落檔，SHALL NOT 只口頭報告。硬信號 SHALL 由引擎計算：requirement 級重疊（同 capability 同 requirement 名被兩個變更動到）由 plan 依該名稱此刻是否在正式規格中排出先後、算成 `archiveAfter`，兩個變更都帶進（新增或改名成）或都拿走（移除或改名掉）同名 requirement 算成 `conflict`；代理人 SHALL NOT 自行判定重疊，但 plan 對本變更回報 `conflict` 時 SHALL 向使用者提出其中一邊要改。落檔 depends_on 之後 SHALL 判定插隊：本變更為提案中且比它前面的提案中變更小（task 數較少且無人依賴它）而急時，SHALL 執行 `speclink change rank <本變更> --before <第一個比它大的提案中變更>`；動詞以「已有 rank」拒絕時 SHALL 口頭建議、SHALL NOT 加 --force；判定不急或不小時 SHALL NOT 執行；插隊判定段落 SHALL 與 ingest 技能收尾的同一段逐字一致。其後 SHALL 執行 `speclink plan --json` 並依有效 worktree 政策（含 SPECLINK_WORKTREE 環境覆寫層）呈現：開啟時 SHALL 列出第 1 波為「可平行——各開一個 session 以 apply-with-worktree 執行，沿用多 session 配方」與後續各波；關閉時 SHALL 依 `changes` 的配置順序給單一建議順序；任一變更的 `archiveAfter` 非空時 SHALL 附一句「封存時 X 要在 Y 之後」。盤點為僅建議：SHALL NOT 自動呼叫任何技能。

#### Scenario: 多提案且 worktree 開啟時分組

- **WHEN** propose 完成、作用中變更 ≥2 且有效 worktree 政策為開啟
- **THEN** 技能檔指示判定本變更的軟依賴並以 change depends 落檔，判定插隊並視情況以 change rank 落檔，再以 plan 輸出列出第 1 波（各開 session 走 apply-with-worktree）與後續波次，並附 archiveAfter 的封存順序句

#### Scenario: 多提案且 worktree 關閉時給單一順序

- **WHEN** propose 完成、作用中變更 ≥2 且有效 worktree 政策為關閉
- **THEN** 技能檔指示以 plan 的 changes 配置順序給出單一建議順序，不出現平行分組

#### Scenario: 單一提案不盤點

- **WHEN** propose 完成且作用中變更僅本次建立者
- **THEN** 技能檔維持既有下一步建議，不執行 change depends、change rank 與 plan

#### Scenario: 小而急的新變更插隊

- **WHEN** propose 完成、本變更有 6 個 task 且無人依賴、前面有一個 30 個 task 的提案中變更 add-big（已有 board_rank，所以排在本變更前面）
- **THEN** 技能檔指示執行 speclink change rank <本變更> --before add-big；動詞拒絕（已有 rank）時只口頭建議、不加 --force

##### Example: 軟依賴落檔後的 plan 呈現

| 作用中變更 | 本次建立 | 代理人判定 | 落檔指令 | plan 波次 |
| --- | --- | --- | --- | --- |
| add-a、add-b | add-b | add-b 建立在 add-a 的新動詞上 | speclink change depends add-b --on add-a | add-a 第 1 波、add-b 第 2 波 |
| add-a、add-c | add-c | 無關 | 不執行 | 兩者同為第 1 波（可平行） |
| add-a、add-d | add-d | 無關，但 add-d 只有 5 個 task、add-a 有 40 個且無人依賴；add-a 已有 board_rank，排在 add-d 前面（兩者都沒有 rank 時小的本就在前，不必插隊） | speclink change rank add-d --before add-a | 兩者同為第 1 波，配置順序 add-d 在前 |


<!-- @trace
source: plan-requirement-overlap
updated: 2026-09-24T22:20:29+08:00
-->

---
### Requirement: 從討論轉出最後一刀時帶 --last

內嵌 speclink-propose 技能（事實來源 crates/engine/speclink-core/assets/skills/propose.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 於「以 --from-discussion 建立變更」那一步規定最後一刀的判定與標記：代理人 SHALL 讀取討論記錄 Conclusion 的 Decision 段所列的分期刀清單（刀一／刀二／…或 cut A／cut B 等任一寫法）與記錄 frontmatter 的 promoted_to 清單；最後一刀指建立它之後，結論規劃的刀就全部轉出的那一刀，不看刀的編號；本次建立的變更是最後一刀時，speclink new change 的 --from-discussion SHALL 併帶 --last；還有任何一刀沒轉出（含標著 `**Waits for**` 先等的刀）時 SHALL NOT 帶；立案期把結論的一刀拆成多個變更時，SHALL 只在拆出的最後一段帶 --last；結論未規劃分期（單刀）時 SHALL NOT 帶（記錄無 hold 行時帶了亦為無害無操作，但技能檔 SHALL 以「不帶」為規定）。技能檔 SHALL 說明帶 --last 的效果：記錄的 hold 解除，其後最後一個轉出變更封存時記錄自動隨行封存；並 SHALL 註明標錯（不是最後一刀卻帶了）的後果與救援：記錄會在最後一個在途變更封存時被隨行封存，再立一刀前以 speclink discuss restore <slug> 把記錄搬回進行中；這段救援 SHALL NOT 指示搬動規格資料夾裡的檔案，SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。技能檔 SHALL 在指令範例中展示帶 --last 的 speclink new change 形式。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 最後一刀的判定規則

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔（claude 與 codex 兩工具）的 --from-discussion 建變更段落
- **THEN** 內容 SHALL 規定讀 Decision 的刀清單與 promoted_to 比對、最後一刀帶 --last、拆刀時只在最後一段帶、單刀不帶；SHALL 含帶 --last 的指令範例；SHALL 說明效果與標錯時以 speclink discuss restore 搬回的救援；render golden SHALL 同步反映

##### Example: 三刀系列的判定

| Decision 的刀清單 | promoted_to | 本次立的變更 | 帶 --last？ |
| --- | --- | --- | --- |
| 刀一、刀二、刀三 | （空） | 刀一 | 否 |
| 刀一、刀二、刀三 | cut-a, cut-b | 刀三 | 是 |
| 刀一、刀二、刀三 | cut-a, cut-b | 刀三拆出的前半 | 否 |
| 刀一、刀二、刀三 | cut-a, cut-b, cut-c1 | 刀三拆出的後半 | 是 |
| 刀一、刀二（先等）、刀三 | cut-a | 刀三 | 否（刀二還沒轉出） |
| 刀一、刀二（先等）、刀三 | cut-a, cut-c | 刀二 | 是 |
| 單刀（未規劃分期） | （空） | 唯一的變更 | 否 |


<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 依是否改到正式規格選擇 schema

propose 技能 SHALL 在建立變更之前決定它的 schema，依下列順序取第一個成立的規則：

1. 使用者在需求或參數中指定 schema → 用指定的 schema。
2. 專案預設 schema（`speclink workflow-config show --json` 的 `schema`）是自訂 schema → 用專案預設，不做判定。
3. 需求來自討論（`--from-discussion`）→ 依討論結論判定：結論寫明不改任何正式規格承諾的行為、或點名 `no-spec-change` → `no-spec-change`；結論會新增、修改或移除行為 → `spec-driven`。
4. 其餘 → 依需求內容與步驟 3 的正式規格掃描判定「這個變更會不會改到正式規格承諾的行為？」：不會 → `no-spec-change`；會 → `spec-driven`。修 bug 預設為 `spec-driven`，因為通常要寫 delta 把正確行為釘住；只有能說明「沒有任何正式規格承諾被改到」時才選 `no-spec-change`。

規則 3 或 4 判斷不了時，技能 SHALL 以兩個選項詢問使用者（建議的選項放第一個並寫出理由），SHALL NOT 自行猜測。技能 SHALL 以 `speclink new change "<name>" --schema <選定的 schema>` 建立變更。選定 `no-spec-change` 時，proposal SHALL 依該 schema 的 template 撰寫（不含 Capabilities），Why SHALL 寫明為什麼不改正式規格承諾的行為並列出查過的正式規格；收尾摘要 SHALL 寫出選定的 schema，`no-spec-change` 以「不改規格（no-spec-change）」呈現。

#### Scenario: 討論結論寫明不改行為

- **WHEN** 使用者以 `--from-discussion` 執行 propose，討論結論寫明「純重構，不改任何正式規格承諾的行為」，使用者沒有指定 schema，專案預設 schema 為 spec-driven
- **THEN** 技能以 `--schema no-spec-change` 建立變更，proposal 沒有 Capabilities 段，Why 列出查過的正式規格，收尾摘要寫「不改規格（no-spec-change）」

#### Scenario: 修 bug 預設寫 delta

- **WHEN** 使用者以「修正封存時日期錯一天」為需求執行 propose，沒有指定 schema，該行為由正式規格承諾
- **THEN** 技能以 `--schema spec-driven` 建立變更，並寫出修正該行為的 delta spec

#### Scenario: 使用者指定優先

- **WHEN** 使用者執行 propose 時寫明「用 spec-driven」，需求內容看起來是不改行為的重構
- **THEN** 技能以 `--schema spec-driven` 建立變更，不再詢問

#### Scenario: 專案預設為自訂 schema

- **WHEN** 專案 `speclink/config.yaml` 的 `schema` 為自訂的 `my-flow`，使用者沒有指定 schema
- **THEN** 技能以專案預設 `my-flow` 建立變更，不做 spec-driven 與 no-spec-change 的判定

#### Scenario: 判斷不了時詢問

- **WHEN** 需求為「調整匯出檔的欄位順序」，技能無法從正式規格判斷欄位順序是否為承諾的行為
- **THEN** 技能以兩個選項詢問使用者，建議的選項放第一個並附理由；使用者回答前不建立變更


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: artifact 的讀取與改寫一律經動詞

propose 技能 SHALL 以動詞讀寫它需要的每一份規格文件。讀取候選正式規格 SHALL 以 speclink show <capability> --item-type spec 表述。討論記錄的結論與 frontmatter SHALL 取自 speclink discuss show <slug> --json 的 content。自我檢查、analyze 與 validate 之後對既有 artifact 的修正 SHALL 以「speclink artifact cat 讀出全文、修改後以 speclink new artifact 帶 --stdin --force 整份寫回」表述。讀取其他進行中變更的提案 SHALL 以 speclink artifact cat proposal --change <other> 表述；該變更在清單中帶 worktree 時 SHALL 指示從它的 worktree.path 執行。spec 的撰寫語言 SHALL 指向 speclink instructions 回應的 locale：技能 SHALL 說明這個欄位是該份產出物的語言、引擎已依產出物解析（specs 產出物得到的是規格的語言），SHALL NOT 另外指示以其他命令判斷 spec 的撰寫語言；同一段說明 SHALL 指出 specs 的指示寫明哪些需求與情境名稱照正式規格的原文、要照指示做；技能全文 SHALL NOT 提及 config.yaml 與 specLocale。指示 JSON 的 outputPath SHALL 被說明為引擎存放的位置、僅供顯示。讀取已完成的前置產出物的步驟 SHALL 寫明前置產出物是 specs 時的讀法：依 speclink show <name> --json 的 deltaSpecs，逐一以 speclink artifact cat specs/<capability> 讀取。把已封存的討論記錄搬回進行中的復原步驟 SHALL 帶與 discuss 技能相同的條件。整份寫回被引擎拒絕時，技能 SHALL 指示停下來告訴使用者，SHALL NOT 指示改用直接編輯檔案。

#### Scenario: 修正以整份寫回表述

- **WHEN** 檢視生成的 propose 技能中 analyze 之後修正 artifact 的步驟
- **THEN** 該步驟指向 speclink artifact cat 與 speclink new artifact 帶 --stdin --force 的做法

#### Scenario: 其他變更的提案以動詞讀取

- **WHEN** 檢視生成的 propose 技能中判斷前置變更的步驟
- **THEN** 讀取其他變更 Impact 的指示是 speclink artifact cat proposal --change <other>，並寫明帶 worktree 的變更從 worktree.path 執行

#### Scenario: 不提及設定檔路徑

- **WHEN** 掃描生成的 propose 技能全文
- **THEN** 不含 config.yaml 與 specLocale；spec 語言的說明指向 speclink instructions 回應的 locale，並寫明 specs 產出物得到的是規格的語言

#### Scenario: remote 模式下修正 artifact

- **WHEN** 於 remote 模式依 propose 技能的步驟修正一份已寫入的 design
- **THEN** agent 執行的是 speclink artifact cat design 與 speclink new artifact design 帶 --stdin --force；server 上的 design 是修正後的全文

#### Scenario: 候選正式規格指名類型

- **WHEN** 檢視生成的 propose 技能中讀取候選正式規格 Purpose 的步驟
- **THEN** 指令是 speclink show <capability> --item-type spec

#### Scenario: 語言說明指向指示裡的名稱規則

- **WHEN** 檢視生成的 propose 技能中說明指示 JSON 的 locale 欄位的段落
- **THEN** 它寫明 specs 的指示會說哪些需求與情境名稱照正式規格的原文，並要求照指示做

#### Scenario: 前置產出物是 specs 時逐一讀 delta 規格

- **WHEN** 檢視生成的 propose 技能中讀取已完成的前置產出物的步驟
- **THEN** 它寫明前置產出物是 specs 時，依 speclink show <name> --json 的 deltaSpecs 逐一以 speclink artifact cat specs/<capability> 讀取

#### Scenario: 寫任務前讀得到 delta 規格

- **WHEN** 變更已有兩份 delta 規格，依 propose 技能在寫任務清單之前讀取前置產出物 specs
- **THEN** agent 執行兩次 speclink artifact cat specs/<capability>，各得到一份 delta 規格的全文；沒有執行會被拒絕的 speclink artifact cat specs


<!-- @trace
source: spec-names-and-instructions-ids
updated: 2026-11-24T22:27:56+08:00
-->

---
### Requirement: 從討論建立變更前對照結論各刀的名稱

內嵌 speclink-propose 技能（事實來源 crates/engine/speclink-core/assets/skills/propose.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 於「以 --from-discussion 建立變更」那一步、在最後一刀的判定之前，規定名稱對照：代理人 SHALL 讀取討論記錄 Conclusion 的 Decision 段各刀粗體內的變更名稱，與本次要建立的變更名稱比對，並依下列情況處理：

- 名稱在某一刀的粗體內：SHALL 直接建立變更。
- 名稱取代某一刀原訂的名稱，或這一刀被拆成多個變更：SHALL 先執行 speclink discuss set-cut <slug> "<cut>" <change>...，把那一刀的完整名單（拆開時是全部要建立的名稱）寫進結論的粗體，再建立變更；拆開時 SHALL 只在最後一個帶 --last（沿用「從討論轉出最後一刀時帶 --last」的規定）。
- 名稱不屬於結論的任何一刀：SHALL 照常建立變更，並在收尾摘要寫明這個變更是結論以外的變更、不算任何一刀。
- 結論沒有分刀：SHALL NOT 做這項比對。

技能檔 SHALL 說明原因：speclink plan 與看板只看粗體內的名稱在不在 promoted_to，名稱對不上的那一刀會一直被列為尚未轉出。技能檔 SHALL 規定名稱對不上時 SHALL NOT 以重新下結論修正，並說明理由（重新下結論會把這份討論轉出、還在進行中的每一個變更標成待重新反映）。技能檔 SHALL 說明先前已經以其他名稱轉出的刀也用同一個動詞把名單改成實際的名稱。技能檔 SHALL 含 speclink discuss set-cut 的指令範例。這段文字 SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 技能檔規定名稱對照

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔（claude 與 codex 兩工具）的 --from-discussion 建變更段落
- **THEN** 內容 SHALL 在最後一刀的判定之前規定比對變更名稱與各刀粗體內的名稱；SHALL 列出在粗體內、取代或拆開、不屬於任何一刀三種情況的做法；SHALL 含 speclink discuss set-cut 的指令範例；SHALL 規定不以重新下結論修正名稱；render golden SHALL 同步反映

##### Example: 四種情況的做法

| 結論的刀 | 本次要建立的變更 | 做法 |
| -------- | ---------------- | ---- |
| cut 3 粗體內為 name-a | name-a | 直接建立 |
| cut 3 粗體內為 name-a，是最後一刀 | b、c、d（拆開 cut 3） | 先執行 set-cut 把 cut 3 改成 b、c、d，再依序建立，只有 d 帶 --last |
| cut 1、cut 2 | fix-typo（不屬於任何一刀） | 直接建立，收尾摘要寫明這是結論以外的變更 |
| 沒有分刀 | 任何名稱 | 不比對 |

#### Scenario: 兩種渲染的文字相同

- **WHEN** 分別以「規格在這個 checkout」與「規格不在這個 checkout」兩種設定渲染 speclink-propose 技能檔
- **THEN** 名稱對照這一段的文字在兩種渲染裡相同，都指示執行 speclink discuss set-cut；都不含直接編輯討論記錄檔的指示

<!-- @trace
source: discuss-set-cut
updated: 2026-11-28T20:54:08+08:00
-->

---
### Requirement: 收尾摘要回報變更內容

渲染產出的 speclink-propose 技能檔 SHALL 規定：結束工作流的摘要除了既有的項目（變更名稱與位置、選用的 schema、建立的文件清單、驗證結果），再回報下列四項。對話用語是 plain 或 technical 都 SHALL 回報；差別只在說法。

| 項目 | 內容 | 資料來源 | 沒有內容時 |
| ---- | ---- | -------- | ---------- |
| 會改變的行為 | 使用者或呼叫者會看到的不同，一項一行 | 規格差異的每一條新增、修改、移除、改名的需求 | schema 為 no-spec-change 時寫明「不改變任何已承諾的行為」 |
| 不做什麼 | 這個變更明確排除的範圍 | 設計文件的 Non-Goals；沒有設計文件時取提案的 Non-Goals | 寫明沒有列出排除的範圍 |
| 沒決定的問題 | 題數；三題以內逐題列出 | 設計文件的 Open Questions | 寫明沒有未決的問題 |
| 要人親手做的事 | 每一項帶 `[M]` 標記的任務在做什麼 | 任務清單 | 寫明沒有要親手做的事 |

- 四項的資料 SHALL 取自技能在同一次執行裡已經寫入、並以 speclink artifact cat 讀回的文件，SHALL NOT 另外憑記憶重述。讀回之後又寫回的文件 SHALL 以最後一次寫回的全文為準。
- 「會改變的行為」在 plain 時 SHALL 用一句話講行為，SHALL NOT 只列需求名稱；technical 時可以列需求名稱與所屬的規格。
- 摘要 SHALL 仍在工作流結束時輸出一次；技能 SHALL NOT 因為這四項而多問使用者問題，也 SHALL NOT 自動開始實作。
- 技能檔的文字 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變；摘要本身用對話的語言。
- 此為刻意變更：摘要多四項；技能其餘步驟維持既有位元級輸出。

#### Scenario: 技能檔的摘要步驟列出四項

- **WHEN** 渲染 claude 與 codex 工具的 speclink-propose 技能檔，檢視結束工作流的步驟
- **THEN** 摘要的項目含既有四項與新增四項：會改變的行為、不做什麼、沒決定的問題、要人親手做的事；每一項寫明資料來源與沒有內容時的說法；步驟寫明 plain 與 technical 都回報

#### Scenario: no-spec-change 的變更

- **WHEN** 檢視同一步驟對 schema 為 no-spec-change 的規定
- **THEN** 「會改變的行為」一項寫明不改變任何已承諾的行為，其餘三項照常回報

#### Scenario: 摘要不多問也不開始實作

- **WHEN** 檢視同一步驟的結尾
- **THEN** 步驟照舊規定工作流到此結束、不呼叫 apply、不詢問是否開始實作

<!-- @trace
source: skill-plain-conversation-examples
updated: 2026-12-04T09:04:55+08:00
-->

---
### Requirement: 一次寫完結論規劃的各刀

以討論為來源、而結論規劃了多刀時，技能 SHALL 在一次執行中寫完所有現在寫得出來的刀。

要寫哪幾刀依下表：

| 使用者的指定 | 還沒轉出的刀 | 行為 |
| --- | --- | --- |
| 沒有指名哪一刀 | 至少一刀沒有標先等 | 沒有標先等的刀全部寫完 |
| 沒有指名哪一刀 | 全部標著先等 | 列出每一刀等什麼，問一次哪幾刀現在寫得出來；使用者選不出來就不寫這幾刀 |
| 指名一刀或多刀 | 不論 | 只寫指名的刀；指名的刀標著先等時，視為等的條件已經成立 |

- 先等的標記是結論那一刀細節裡的 `**Waits for**`。技能 SHALL NOT 自行判定沒有標記的刀要等；開工順序、改到同一批檔案、改到同一條需求都不是停下的理由。
- 技能 SHALL NOT 詢問要寫幾刀；使用者以 --from-discussion 指名了討論時，也 SHALL NOT 再詢問要不要用這份討論。
- 先前建立、還在提案中而沒寫完的刀 SHALL 在這次接著寫完，不重新建立；剩下的刀都標著先等時也一樣。使用者指名時，只接著寫指名的刀。
- 開工需要的文件齊全、提案沒有佔位文字（例如 `TBD`）、而且 speclink validate 通過，才算寫完；提案還是佔位文字時 SHALL 重寫。
- 已經封存或已經開工的刀 SHALL 跳過。
- 沒有要寫的刀、也沒有沒寫完的刀時，SHALL 說明之後結束，不建立變更。
- 寫到一半發現缺少必要的事實，查不到也問不到時，技能 SHALL 只停下那一刀與依賴它的刀並回報缺什麼，其他刀照常寫完。
- 結論沒有分刀時，SHALL 維持一次建立一個變更的既有流程。

#### Scenario: 沒有指名時全部寫完

- **WHEN** 結論規劃五刀、都沒有先等的標記，cut 2 到 cut 5 都要等 cut 1 做完才能開工，使用者執行 /speclink-propose --from-discussion my-topic
- **THEN** 技能不詢問要寫幾刀，在同一次執行中建立五個變更並寫完全部文件，每個都通過 validate

#### Scenario: 指名時只寫那一刀

- **WHEN** 還有三刀沒轉出，使用者說「只開 cut 2」
- **THEN** 技能只建立並寫完 cut 2 的變更，收尾列出還沒轉出的刀

#### Scenario: 只剩先等的刀

- **WHEN** 唯一還沒轉出的 cut 3 標著 `**Waits for**: cut 1 上線後量到的回應時間`，先前建立的變更都寫完了，使用者沒有指名哪一刀
- **THEN** 技能列出 cut 3 等的內容並問一次現在寫不寫得出來；使用者回答還不行時，技能結束，沒有建立變更

#### Scenario: 接著寫完上次沒寫完的刀

- **WHEN** 上次執行已經建立 add-b，但 add-b 只有提案，沒有任務清單，使用者再次執行同一份討論
- **THEN** 技能補完 add-b 的文件並通過 validate，沒有執行 speclink new change add-b

#### Scenario: 剩下的刀都先等，但有一刀沒寫完

- **WHEN** cut 1 已經寫完，cut 2 的變更 add-b 只有提案，還沒轉出的只剩標著先等的 cut 3，使用者沒有指名哪一刀，並回答 cut 3 現在寫不出來
- **THEN** 技能照樣補完 add-b 的文件並通過 validate，沒有建立 cut 3 的變更

#### Scenario: 佔位的變更重寫提案

- **WHEN** add-b 由 speclink discuss promote 建立，提案只有結論的全文與 `TBD` 佔位，沒有其他文件
- **THEN** 技能重寫 add-b 的提案並補完其他文件，不把那份提案當成已經寫好

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 收尾列出先等的刀

還有先等的刀沒轉出時，技能 SHALL 在收尾摘要列出每一刀的編號、變更名稱與等什麼。

- SHALL 寫明條件成立之後，以 /speclink-propose --from-discussion <slug> 並指名那一刀來接續。
- 標記存在但沒有寫等什麼時，那一刀 SHALL 照樣視為先等，並寫明結論沒有寫等什麼。
- 沒有先等的刀時 SHALL NOT 輸出這一段。

#### Scenario: 收尾列出等待中的一刀

- **WHEN** 結論的 cut 1 與 cut 2 已在這次寫完，cut 3 標著 `**Waits for**: 使用者試用 cut 1 之後的決定`
- **THEN** 收尾摘要列出 cut 3、它的變更名稱與「使用者試用 cut 1 之後的決定」，並寫出接續用的指令

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 主對話逐一建立各刀的變更

一次寫多刀時，主對話 SHALL 先依結論的刀序逐一建立這次的全部變更，再開始寫任何一份文件。

- 前一個 speclink new change 結束之後，才 SHALL 執行下一個；SHALL NOT 同時執行兩個。
- 全部建立之後、寫文件之前，SHALL 依結論寫明的前置關係落檔，做法依下表。
- 某一刀建立失敗時，SHALL 原文回報，跳過它與依賴它的刀，其他刀照常建立；這時 SHALL NOT 帶 --last。
- 變更名稱已經被用掉也算建立失敗，SHALL NOT 改為建議接續那個變更。

| 結論寫明的前置 | 行為 |
| --- | --- |
| 是進行中的變更，不論這次或先前建立 | 以 speclink change depends 落檔，一個前置一次呼叫 |
| 已經封存 | 視為已經滿足，不落檔 |
| 還沒轉出 | 不落檔，依賴它的刀照常寫；收尾寫明這條前置還沒記錄 |

先前建立的刀依賴這次才建立的刀時，SHALL 在這次補記那條前置。

技能 SHALL 說明不同時建立的原因：同時執行時，討論記錄的 `promoted_to` 只會留下其中一個變更，其餘會一直被列為尚未轉出。

#### Scenario: 四刀逐一建立

- **WHEN** 這次要寫 cut 1 到 cut 4
- **THEN** 主對話依序執行四次 speclink new change，第四次帶 --last；討論記錄的 `promoted_to` 有四個名稱；之後才開始寫第一份提案

#### Scenario: 其中一刀建立失敗

- **WHEN** cut 2 的變更名稱已經被另一個變更用掉，speclink new change 回報錯誤；cut 3 依賴 cut 2，cut 4 不依賴任何刀
- **THEN** 技能原文回報 cut 2 的錯誤，沒有建立 cut 3，照常建立並寫完 cut 4，且沒有帶 --last

#### Scenario: 指名的刀前置還沒轉出

- **WHEN** 使用者只指名 cut 3，結論寫明 cut 3 要等 cut 2 做完才能開工，cut 2 還沒轉出
- **THEN** 技能建立並寫完 cut 3，沒有對 cut 2 執行 speclink change depends，收尾寫明 cut 3 的前置 cut 2 還沒記錄；之後轉出 cut 2 的那一次執行把 cut 2 記成 cut 3 的前置

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 各刀由主對話依序寫

一次寫多刀時，主對話 SHALL 自己依結論的刀序逐一寫各刀的文件，寫完一刀才寫下一刀。

- 某一刀的前置，或它要沿用的設計決定（例如新增的指令名稱或資料格式）在後面的刀時，SHALL 先寫後面那一刀。
- 前置也在這次寫時，它的文件寫完並通過 validate，才 SHALL 開始寫依賴它的刀；前置不在這次寫時，SHALL NOT 因此停下。
- 兩刀互相需要對方的決定時，SHALL 先定下共用的名稱與格式，再照刀序寫。
- 某一刀的 validate 由主對話修正後仍然失敗時，SHALL 保留已寫完的變更，不寫依賴它的刀，把其他刀寫完才收尾。

#### Scenario: 依前置關係安排順序

- **WHEN** cut 1 沒有前置，cut 2 要用 cut 3 決定的指令名稱，cut 4 依賴 cut 1
- **THEN** 主對話依序寫 cut 1、cut 3、cut 2、cut 4；cut 1 通過 validate 之後才寫 cut 4

#### Scenario: 一刀失敗時其他保留

- **WHEN** cut 1 已經寫完，cut 2 的 validate 修正後仍然失敗，cut 3 依賴 cut 2，cut 4 還沒寫而且不依賴任何刀
- **THEN** cut 1 保留，cut 3 的文件沒有寫，cut 4 照常寫完，收尾列出 cut 2 的錯誤與 cut 3 沒寫的原因

##### Example: 哪一刀先寫

| 刀 | 前置 | 和其他刀的關係 | 寫的順序 |
| --- | --- | --- | --- |
| cut 1 | 無 | 和其他刀無關 | 第一 |
| cut 2 | 無 | 要用 cut 3 決定的指令名稱 | 第三 |
| cut 3 | 無 | 新增的指令名稱 cut 2 會用到 | 第二 |
| cut 4 | cut 1 | 無 | 第四 |

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 寫完各刀後核對並統一收尾

全部的刀寫完之後，主對話 SHALL 讀回每個變更的文件，核對彼此沒有矛盾，才輸出收尾。

核對的項目：

- 同一個指令、欄位、檔案或概念，在各份提案裡的名稱相同。
- 同一件事沒有兩個變更都說要做，也沒有因為互相推給對方而都沒做。
- speclink plan --json 裡，這次的變更彼此之間的 `requirementOverlap` 沒有 `conflict`；兩邊都是 MODIFIED 時，後寫的內文含有先寫的修改。

發現矛盾時 SHALL 由主對話改寫這次的變更，並讓改過的變更重新通過 validate。和其他變更之間的 `conflict` SHALL 只告訴使用者，SHALL NOT 改寫那個變更。

收尾的規則：

- 每個變更的收尾摘要 SHALL 照「收尾摘要回報變更內容」各輸出一次。
- 「收尾盤點提案中變更的執行順序」SHALL 對這次的每個變更各判定一次前置，執行順序只在最後呈現一次。
- 沒寫的刀與沒寫完的刀 SHALL 逐一列出，並寫明原因；結論沒有標先等、使用者也沒有指名的刀，原因寫成使用者沒有指名。

#### Scenario: 兩份提案用了不同的名稱

- **WHEN** cut 2 的提案把新旗標寫成 --dry-run，cut 3 的提案寫成 --preview，指的是同一個旗標
- **THEN** 主對話改成同一個名稱，改過的變更重新通過 validate 之後才輸出收尾

#### Scenario: 和這次無關的變更衝突

- **WHEN** 這次寫完 cut 1 與 cut 2，speclink plan --json 顯示 cut 1 和另一個進行中的變更 other 有一條 `conflict`
- **THEN** 技能告訴使用者兩邊其中一邊要改，沒有改寫 other 的文件

#### Scenario: 執行順序只呈現一次

- **WHEN** 一次寫完五刀
- **THEN** 使用者看到五份收尾摘要與一份執行順序

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 改到同一條需求時以前置變更的內文為底

這個變更要修改的需求，另一個進行中的變更也在修改時，技能 SHALL 把那個變更當成前置，以它 delta 裡的內文為底來寫。

- 另一個變更包含這次先寫好的刀，也包含和這份討論無關的變更；沒有分刀的變更同樣適用。
- 寫 MODIFIED 需求之前，SHALL 以 speclink list --json 的 `deltaCapabilities` 找出也改同一份規格的變更，並讀它的 delta。
- 有好幾個變更都在改這條需求時，SHALL 以最後寫好的那一個為底，因為它含有其他變更的修改。
- SHALL 以 speclink change depends 記下這條前置。
- 那個變更已經依賴這個變更時，SHALL 以正式規格的內文為底，不記前置；那個變更開工前的核對會補進這次的修改。

那個變更對這條需求的操作決定寫法：

| 那個變更的操作 | 寫法 |
| --- | --- |
| MODIFIED | 複製它的 delta 裡的整個需求區塊再修改；`BEFORE` 註記描述它的版本 |
| ADDED 或 RENAMED | 不修改那條需求，舊名與新名都不用，把這次的行為寫成名稱不同的 ADDED 需求 |
| ADDED 或 RENAMED，而且這次的行為拆不成獨立的需求 | 停下這個變更，回報它要等那個變更封存 |
| REMOVED | 不修改那條需求；這次的行為仍然需要時，寫成名稱不同的 ADDED 需求 |

技能 SHALL 說明原因：封存時後面的變更會用自己的內文取代整條需求，以正式規格為底就會蓋掉前面的修改，而 validate 不會發現。

#### Scenario: 前置變更也在修改同一條需求

- **WHEN** 前置變更 aa 把需求「匯出格式」多加一句「檔名 SHALL 含日期」，還沒封存，這次的變更 bb 也要修改「匯出格式」
- **THEN** bb 的 MODIFIED 區塊含「檔名 SHALL 含日期」這一句，再加上 bb 自己的修改

#### Scenario: 前置變更新增的需求

- **WHEN** 前置變更 aa 新增需求「匯出排程」，還沒封存，bb 要替排程加上重試
- **THEN** bb 新增一條名稱不同的需求描述重試，沒有 MODIFIED「匯出排程」，speclink validate bb 通過

#### Scenario: 結論沒有寫成前置的兩刀

- **WHEN** 結論沒有寫 cut 1 與 cut 2 誰先誰後，兩刀都要修改需求「卡片順序」，cut 1 先寫好
- **THEN** cut 2 的 MODIFIED 區塊含 cut 1 的修改，speclink plan 把 cut 1 列為 cut 2 的前置

#### Scenario: 單一變更也先查其他變更

- **WHEN** 使用者執行 /speclink-propose 描述一個新需求，沒有討論，另一個進行中的變更 other 正在修改這個變更也要改的需求
- **THEN** 技能在寫 delta 之前讀 other 的 delta，並以它的內文為底

#### Scenario: 前置變更把需求改名

- **WHEN** 前置變更 aa 把需求「卡片順序」改名為「卡片排序」，還沒封存，bb 要替排序加上釘選
- **THEN** bb 新增一條名稱不同的需求描述釘選，沒有 MODIFIED「卡片順序」或「卡片排序」，speclink validate bb 在 aa 封存前後都通過

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: 提案寫完後問一次要不要提交文件

提案全部寫完後，技能 SHALL 只問一次要不要提交這次產生的文件，不逐案詢問。

- 時機：收尾摘要與執行順序的盤點之後。
- 詢問之前 SHALL 先以可見文字輸出檔案清單與提交訊息。清單只含這次寫完的變更文件與來源討論記錄；沒寫完的變更與其他未提交的檔案 SHALL NOT 列入提交。
- 主旨 SHALL 照專案寫明的提交規範；沒有規範時，一個變更用 `speclink(<change-name>): <summary>`，多個變更用 `speclink(<討論的名稱>): <summary>`。
- 使用者同意後 SHALL 逐檔加入暫存區並提交；SHALL NOT 推送，SHALL NOT 執行 `speclink change landed`。
- 規格不在這個 checkout、工作區沒有 git，或這次沒有寫完任何變更時，SHALL NOT 詢問。
- 有變更沒寫完時，SHALL 說明它的文件只在這個 checkout，而討論記錄已經寫了它的名稱，要在這裡寫完並提交。
- 提交失敗時 SHALL 原文回報，文件保留在工作區。
- 技能 SHALL NOT 因此詢問是否開始實作。

#### Scenario: 四個提案只問一次

- **WHEN** 技能在一次執行中寫完四個變更，規格在這個 checkout
- **THEN** 技能列出四個變更的文件與討論記錄、以及提交訊息，然後問一次要不要提交；使用者同意後產生一個提交，不推送

#### Scenario: 不相干的檔案不列入

- **WHEN** 工作區另有一份別的討論記錄尚未提交
- **THEN** 清單把它標為不列入，提交不含該檔案

#### Scenario: 遠端專案不詢問

- **WHEN** 規格由 Server 持有，技能寫完提案
- **THEN** 技能不問提交文件，直接給出下一步建議

#### Scenario: 使用者選擇先不提交

- **WHEN** 使用者選擇先不提交
- **THEN** 文件留在工作區未提交，技能給出下一步建議後結束

#### Scenario: 沒有寫完任何變更

- **WHEN** 這次執行的每個變更都沒有寫完
- **THEN** 技能不問要不要提交文件，只回報沒寫完的變更與原因

<!-- @trace
source: workflow-stage-chaining
updated: 2026-12-24T15:59:47+08:00
-->