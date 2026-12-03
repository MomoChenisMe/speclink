# workflow-schemas Specification

## Purpose

工作流 schema 引擎的正典歸屬與守門：內建 spec-driven 的單一正典載入、instruction 內容的單一來源、schema 的載入時驗證規則，以及 schema 管理指令（which／validate／fork／init）的旗標行為。本 capability 保證內建定義只有一份、fork 輸出與正典逐位元組相同、非法 schema 在載入口被拒絕而非靜默通過。

## Requirements

### Requirement: 單一正典載入
每個內建 schema SHALL 只由一份內嵌的正典 YAML 定義：spec-driven 為 crates/engine/speclink-core/assets/schema/spec-driven/fork.schema.yaml，no-spec-change 為 crates/engine/speclink-core/assets/schema/no-spec-change/fork.schema.yaml。內建名稱 SHALL 只有這兩個；名稱解析順序維持 project → user → 內建。載入時 SHALL 走與自訂 schema 相同的解析與驗證路徑；template 內容由內嵌資產依 template 檔名附掛。引擎 SHALL NOT 另持手寫的內建 schema 定義。schema fork <內建名稱> 產出的 schema.yaml SHALL 與該內建的正典 YAML 逐位元組相同。內建 schema 顯示的 description SHALL 為正典 YAML 的字面值。

#### Scenario: 內建與 fork 同源
- **WHEN** 使用者執行 speclink schema fork spec-driven，以及 speclink schema fork no-spec-change
- **THEN** 兩份產出的 schema.yaml 各自與對應的內嵌正典 YAML 逐位元組相同

#### Scenario: 列表 description 來自正典
- **WHEN** 使用者執行 speclink schemas
- **THEN** spec-driven 的 description 顯示正典 YAML 的字面「Default OpenSpec workflow - proposal → specs → tasks (design optional)」，no-spec-change 的 description 顯示其正典 YAML 的字面「No-spec-change workflow - proposal → tasks (design optional), for changes that alter no promised behavior」

#### Scenario: template 內容附掛
- **WHEN** 引擎載入內建 schema
- **THEN** spec-driven 的四個 artifact 與 no-spec-change 的三個 artifact 各自帶有非空的 template 內容，與對應的內嵌 template 資產逐字相同


<!-- @trace
source: no-spec-change-schema
updated: 2026-10-21T23:33:58+08:00
-->

---
### Requirement: instruction 單一來源
內建 schema 的 instruction 文字 SHALL 只存在於正典 YAML 一處；獨立的 instruction 資產檔 SHALL 全數移除。正典 YAML 的 instruction SHALL 承載現行 instructions payload 的內容——含 specs instruction 的 Purpose 段規則、MODIFIED 工作流的 BEFORE 註記步驟與 REMOVED-SCENARIO 合併門檻段落。收斂後 speclink instructions 各 artifact 的 instruction 欄位輸出 SHALL 與收斂前逐字相同。

#### Scenario: payload 內容維持現行
- **WHEN** 使用者對任一 change 執行 speclink instructions specs
- **THEN** instruction 欄位含「Purpose section (new capabilities only)」段與 REMOVED-SCENARIO 合併門檻文字，與本變更前的輸出逐字相同

#### Scenario: fork 輸出收斂到現行
- **WHEN** 使用者執行 speclink schema fork spec-driven 並讀取產出 schema.yaml 內 specs 的 instruction
- **THEN** 該 instruction 含 Purpose 段規則（本變更前的 fork 輸出缺這一段）


<!-- @trace
source: schema-engine-openspec-parity
updated: 2026-08-20
-->

---
### Requirement: schema 驗證規則
schema 載入 SHALL 執行下列檢查，任一失敗即回錯誤、該 schema 不可被任何動詞使用：

- artifact id 不得重複
- requires SHALL 只指向存在的 artifact id
- requires 圖不得有循環；錯誤訊息 SHALL 印出完整環路徑
- version 鍵必填且 SHALL 為正整數
- 每個 artifact 的 description 鍵必填（值可為空字串）
- 每個 artifact 的 template 鍵必填且非空（移除以 artifact id 推導預設檔名的容錯）

schema fork 與 schema init 的目的名稱 SHALL 符合小寫 kebab-case（正則 ^[a-z][a-z0-9]*(-[a-z0-9]+)*$），不符即以非 0 exit code 拒絕。內嵌正典 YAML 本身 SHALL 通過全部檢查。

#### Scenario: 懸空 requires 被拒
- **WHEN** 自訂 schema 的某 artifact 的 requires 指向不存在的 id
- **THEN** 載入回錯誤並指名該 artifact 與不存在的 id，引用該 schema 的動詞以非 0 exit code 結束

#### Scenario: 循環相依印出環路徑
- **WHEN** 自訂 schema 的 requires 圖含循環
- **THEN** 錯誤訊息含完整環路徑

##### Example: 兩節點循環
- **GIVEN** artifacts: a（requires: b）、b（requires: a）
- **WHEN** 任一動詞解析該 schema
- **THEN** 錯誤訊息含「a → b → a」（或等價起點的同一環）

#### Scenario: 必填欄位缺席被拒
- **WHEN** 自訂 schema 缺 version、artifact 缺 description 鍵或缺 template 鍵
- **THEN** 載入回錯誤並指名缺席欄位

##### Example: 欄位邊界表
| schema 內容 | 結果 |
|-------------|------|
| version 鍵缺席 | 錯誤：version 必填 |
| version: 0 | 錯誤：version 須為正整數 |
| version: 1.5 | 錯誤：version 須為正整數 |
| description 鍵缺席 | 錯誤：description 必填 |
| description 為空字串 | 通過 |
| template 鍵缺席 | 錯誤：template 必填 |
| template 為空字串 | 錯誤：template 必填非空 |

#### Scenario: 非法名稱被拒
- **WHEN** 使用者執行 speclink schema init My_Schema
- **THEN** 指令以非 0 exit code 結束，錯誤訊息說明名稱須為小寫 kebab-case


<!-- @trace
source: schema-engine-openspec-parity
updated: 2026-08-20
-->

---
### Requirement: schema init 產出可載入的骨架

schema init SHALL 產出一份自身即通過載入與 validate 的 schema 骨架：

- schema.yaml 的純量值 SHALL 經 YAML 序列化寫出，不得以字串拼接產生未跳脫的值——含 `: ` 的 description 因此不會使文件無法解析
- 每個 artifact 宣告的 template 檔 SHALL 一併於 templates 目錄產出；骨架 template 的內容為該 artifact id 的標題行

#### Scenario: 預設 description 不破壞文件
- **WHEN** 使用者執行 speclink schema init my-flow（不帶 --description）
- **THEN** 產出的 schema.yaml 可被解析，且 speclink schemas 列得出 my-flow

#### Scenario: init 產出通過自身 validate
- **WHEN** 使用者執行 speclink schema init my-flow 後對它執行 speclink schema validate my-flow
- **THEN** 指令以 exit code 0 結束並回報 schema 合格

##### Example: 骨架檔案樹
| 路徑 | 內容 |
|------|------|
| speclink/schemas/my-flow/schema.yaml | 兩個 artifact（plan、tasks）與 apply 區塊 |
| speclink/schemas/my-flow/templates/plan.md | `# plan` |
| speclink/schemas/my-flow/templates/tasks.md | `# tasks` |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: schema 指令旗標

schema 管理指令的旗標 SHALL 具備下列行為，不得收下後忽略：

- schema which --all SHALL 列出全部可解析的 schema，各自標示解析到的位置與來源層級（project／user／built-in），同名被遮蔽的位置一併列出
- schema validate SHALL 檢查 schema 引用的每個 template 檔存在（內建以內嵌資產計）；--verbose SHALL 逐項印出各驗證步驟與結果
- schema init <名稱> --default SHALL 在骨架建立後把 schema: <名稱> 寫入 speclink/config.yaml；檔案其餘內容 SHALL 逐位元組保留；config.yaml 不存在時 SHALL 建立僅含 schema 鍵的檔案

#### Scenario: which --all 列出全部
- **WHEN** 專案有一個自訂 schema 且使用者執行 speclink schema which --all
- **THEN** 輸出含內建 spec-driven 與該自訂 schema，各自帶解析位置與來源層級

#### Scenario: validate 抓缺席 template 檔
- **WHEN** 自訂 schema 宣告 template: missing.md 但 templates 目錄無該檔，使用者對它執行 speclink schema validate
- **THEN** 指令以非 0 exit code 結束並指名缺席的 template 檔

#### Scenario: init --default 寫入預設
- **WHEN** 使用者執行 speclink schema init my-flow --default
- **THEN** speclink/config.yaml 的 schema 鍵值為 my-flow，檔內其餘既有內容逐位元組不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: no-spec-change 內建 schema 的組成

內建 schema `no-spec-change`（中文「不改規格」）SHALL 給不改任何正式規格承諾行為的變更使用。它的 artifact SHALL 為 proposal（無前置）、design（前置為 proposal，選用）與 tasks（前置為 proposal），applyRequires SHALL 為 tasks，SHALL NOT 含 specs artifact。proposal 的 instruction SHALL 要求 Why 寫明「為什麼這個變更不改正式規格承諾的行為」並列出查過的正式規格；proposal 的 template SHALL 含 Why、What Changes、Non-Goals（選用）與 Impact，SHALL NOT 含 Capabilities。tasks 的 instruction SHALL 要求最後一個任務以既有測試確認相關正式規格的行為未變，SHALL NOT 要求任務引用 requirement 名稱。design 的 instruction 與 template SHALL 與 spec-driven 相同。schema 沒有 specs artifact 的變更執行 `speclink validate` 時 SHALL NOT 產生「No delta specs found」警告；schema 含 specs artifact 的變更維持現行警告。封存 `no-spec-change` 變更 SHALL 不需要 `--skip-specs`，正式規格不變。內建 schema 在本機與遠端工作區 SHALL 皆可解析。

#### Scenario: 建立不改規格變更
- **WHEN** 執行 `speclink new change tidy --schema no-spec-change`，接著執行 `speclink status --change tidy --json`
- **THEN** 兩者 exit code 為 0；`schemaName` 為 `no-spec-change`，`artifacts` 依序為 proposal、design、tasks，`applyRequires` 為 `["tasks"]`，沒有 specs

#### Scenario: proposal 範本不含 Capabilities
- **WHEN** 對 schema 為 no-spec-change 的變更執行 `speclink instructions proposal --change tidy --json`
- **THEN** `template` 含 `## Why`、`## What Changes`、`## Impact`，不含 `## Capabilities`；`instruction` 要求 Why 說明為什麼不改正式規格承諾的行為並列出查過的正式規格

#### Scenario: validate 不警告缺少 delta
- **WHEN** 對沒有 delta spec 的 no-spec-change 變更執行 `speclink validate tidy`，再對沒有 delta spec 的 spec-driven 變更執行 `speclink validate other`
- **THEN** `tidy` 的結果為有效且沒有「No delta specs found」警告；`other` 照現行輸出該警告

#### Scenario: 封存不需要 skip-specs
- **WHEN** no-spec-change 變更的任務全數完成，執行 `speclink archive tidy`（不帶 `--skip-specs`）
- **THEN** exit code 為 0，變更移入封存目錄，`speclink/specs/` 下的正式規格沒有任何變動

#### Scenario: 專案層同名 schema 遮蔽內建
- **WHEN** 專案的 `speclink/schemas/no-spec-change/schema.yaml` 存在且可載入，執行 `speclink schema which no-spec-change`
- **THEN** exit code 為 0，解析結果指向專案層的 schema.yaml、來源層級為 project；`speclink schema which --all` 同時列出被遮蔽的內建位置


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: change schema 動詞切換變更的 schema

`speclink change schema <name> <schema> [--json]` SHALL 把作用中變更 `.meta.yaml` 的 `schema:` 值改為 `<schema>`，其餘位元組逐字保留、每行沿用自身行尾；metadata 沒有 `schema:` 行時 SHALL 新增一行；`schema:` 不是第 0 欄的單行 `schema: <值>`（例如 `schema : x`，或值寫在縮排續行）時 SHALL 拒絕且零寫入，訊息提示先改成單行的 `schema: <name>`。守門 SHALL 依序：`<name>` 不是作用中變更（以名稱逐字比對）即錯；`<name>` 的 metadata 無法解析即拒絕；`<schema>` 不是小寫 kebab-case 名稱（含路徑分隔符、`..`、空白、換行、大寫字母，或為空字串）即拒絕，在解析之前判定，訊息沿用 `schema init`／`schema fork` 的名稱不合法訊息；`<schema>` 在專案層、user 層與內建都解析不到即錯（沿用現行的 schema 找不到訊息）；`<schema>` 沒有 id 為 `specs` 的 artifact 而變更含 delta spec 時即錯，訊息列出這些 capability；變更有未結的驗證工單時即錯，訊息提示先執行 `speclink verify discard <name>`。任一守門失敗 SHALL 以非零 exit code 結束、stderr 一行原因且零寫入。`<schema>` 與現值相同時 SHALL 成功且不寫檔。切換寫入時，若 metadata 帶著驗證章，同一次寫入 SHALL 移除 `verified_at`、`verified_by`、`verified_with`、`verified_tasks_total` 與 `verified_scope`，`verified_rounds` 與審查章欄位 SHALL 保留。成功時 stdout SHALL 為一行 `✓ <name> schema: <舊值> → <新值>`（未寫檔時為 `✓ <name> schema: <值> (unchanged)`，移除驗證章時另一行 `  verify stamp cleared — re-run verify under <新值>`）；`--json` 時 stdout SHALL 為 `{ "change": string, "schema": string, "previous": string, "changed": boolean }`。在主 checkout 且 worktree 政策開啟時，`<name>` 已映射到 worktree 者 SHALL 寫入 worktree 副本，主副本不變。指令在本機與遠端模式 SHALL 同語意、同輸出形狀。

#### Scenario: 切到不改規格
- **WHEN** 作用中變更 tidy 的 `.meta.yaml` 為 `schema: spec-driven`、沒有 delta spec，執行 `speclink change schema tidy no-spec-change`
- **THEN** exit code 為 0，`schema:` 行變為 `schema: no-spec-change`，其餘行逐位元不變，stdout 為 `✓ tidy schema: spec-driven → no-spec-change`

#### Scenario: 切回 spec-driven 並輸出 JSON
- **WHEN** tidy 的 schema 為 no-spec-change，執行 `speclink change schema tidy spec-driven --json`
- **THEN** exit code 為 0，stdout 是 JSON（排版同其他 `--json` 輸出），內容為 `{"change":"tidy","schema":"spec-driven","previous":"no-spec-change","changed":true}`

#### Scenario: 有 delta 時拒絕切到不改規格
- **WHEN** 變更 c 含 `specs/auth/spec.md` 的 delta，執行 `speclink change schema c no-spec-change`
- **THEN** exit code 非零，stderr 說明 c 含 delta spec（列出 auth）而 no-spec-change 沒有 specs，`.meta.yaml` 逐位元不變

#### Scenario: 解析不到的 schema 拒絕
- **WHEN** 執行 `speclink change schema c no-such-flow`
- **THEN** exit code 非零，stderr 為現行的 schema 找不到訊息，`.meta.yaml` 逐位元不變

#### Scenario: 不合法的 schema 名稱在解析前拒絕
- **WHEN** 執行 `speclink change schema c ../evil` 或 `speclink change schema c Spec-Driven`
- **THEN** exit code 非零，stderr 為 schema 名稱不合法的訊息（`must be lowercase kebab-case`），`.meta.yaml` 逐位元不變

#### Scenario: 未結驗證工單時拒絕
- **WHEN** 變更 c 有未結的驗證工單，執行 `speclink change schema c spec-driven`
- **THEN** exit code 非零，stderr 提示先執行 `speclink verify discard c`，`.meta.yaml` 與驗證工單皆不變

#### Scenario: 切換時移除驗證章、保留審查章與輪數
- **WHEN** 變更 c 的 schema 為 no-spec-change，`.meta.yaml` 帶著審查章、驗證章與 `verified_rounds: 2`，沒有未結工單，執行 `speclink change schema c spec-driven`
- **THEN** exit code 為 0，`verified_at`、`verified_by`、`verified_with`、`verified_tasks_total` 與 `verified_scope` 已移除，`verified_rounds: 2` 與所有 `reviewed_*` 欄位不變，stdout 第二行說明驗證章已清除

#### Scenario: 同一個 schema 不寫檔
- **WHEN** c 的 schema 已是 spec-driven，執行 `speclink change schema c spec-driven`
- **THEN** exit code 為 0，stdout 為 `✓ c schema: spec-driven (unchanged)`，`.meta.yaml` 逐位元不變

#### Scenario: 變更不存在
- **WHEN** 執行 `speclink change schema ghost spec-driven`，沒有名為 ghost 的作用中變更
- **THEN** exit code 非零，stderr 說明找不到 ghost，沒有任何檔案被寫入

#### Scenario: 目標變更在 worktree 內時寫入副本
- **WHEN** 主 checkout 且 worktree 政策開啟，tidy 已映射到 worktree，執行 `speclink change schema tidy no-spec-change`
- **THEN** worktree 副本的 `.meta.yaml` 為 `schema: no-spec-change`，主副本不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: schema 沒有 specs 產出時拒絕寫入 delta spec
對 schema 沒有 id 為 `specs` 的 artifact 的變更執行 `speclink new artifact spec <capability> --change <name>`（含 `--stdin` 與 `--force`）時，系統 SHALL 以非零 exit code 拒絕、零寫入，stderr SHALL 說明該變更的 schema 沒有 specs，並提示 `speclink change schema <name> spec-driven`。schema 含 specs artifact 的變更 SHALL 維持現行行為。

#### Scenario: 不改規格變更寫 delta 被拒
- **WHEN** 變更 tidy 的 schema 為 no-spec-change，執行 `speclink new artifact spec auth --change tidy --stdin` 並由 stdin 提供合法的 delta 內容
- **THEN** exit code 非零，stderr 說明 tidy 使用 no-spec-change、沒有 specs，並提示 `speclink change schema tidy spec-driven`；tidy 目錄下沒有出現 specs/

#### Scenario: spec-driven 變更照常寫入
- **WHEN** 變更 c 的 schema 為 spec-driven，執行 `speclink new artifact spec auth --change c --stdin` 並提供合法的 delta 內容（auth 為正式規格已收錄的 capability）
- **THEN** exit code 為 0，`specs/auth/spec.md` 建立

<!-- @trace
source: change-schema-verb
updated: 2026-10-22T16:43:20+08:00
-->

---
### Requirement: tasks 指示說明短標題的任務形狀

內建 schema `spec-driven` 與 `no-spec-change` 的 tasks instruction SHALL 各含一條指引，說明每個任務的形狀為「短標題、分隔符號、行為、最後一段為驗證方式」，並 SHALL 列出三組固定的標記與各自的形狀：繁體中文為全形「：」與「驗證：」，日文為全形「：」與「検証：」，英文為「半形冒號後接一個空白」與「Verify: 」。指引 SHALL 說明：依 instructions JSON 的 `locale` 選用一組，三者以外的語言用英文那一組；標題為短語而非句子，且不含冒號；標記本身不翻譯、不改寫。instruction 的 Example 區塊裡的每個任務 SHALL 符合英文的形狀。兩個 schema 共用的 tasks 範本，其每個任務的佔位文字 SHALL 為 `<!-- Short title: behavior/contract delivered. Verify: verification target -->`，範本開頭的說明 SHALL 提到這個形狀。

這條指引 SHALL NOT 成為格式守門：任務文字不符合這個形狀時，`speclink new artifact tasks`、`speclink validate` 與 `speclink analyze` 的結果 SHALL 與符合時相同。`no-spec-change` 的 tasks instruction 既有的要求（最後一個任務以既有測試確認行為未變、不要求引用 requirement 名稱）SHALL 維持不變。`speclink schema fork` 的輸出 SHALL 仍與正典 YAML 逐位元組相同。專案層與使用者層的自訂 schema SHALL NOT 被改寫。

#### Scenario: spec-driven 的 tasks 指示列出三組標記

- **WHEN** 對 schema 為 spec-driven 的變更 `demo` 執行 `speclink instructions tasks --change demo --json`
- **THEN** exit code 為 0；`instruction` 含「驗證：」「検証：」與「Verify: 」三個驗證標記，以及繁體中文、日文、英文三種形狀各一行；`instruction` 的 Example 區塊裡每個任務都含「: 」與「Verify: 」；`template` 的四個任務佔位文字都是 `<!-- Short title: behavior/contract delivered. Verify: verification target -->`，不含舊的佔位文字 `<!-- Behavior/contract delivered + verification target -->`

#### Scenario: no-spec-change 的 tasks 指示含同一條指引

- **WHEN** 對 schema 為 no-spec-change 的變更 `tidy` 執行 `speclink instructions tasks --change tidy --json`
- **THEN** exit code 為 0；`instruction` 含同樣的三組標記與三種形狀；`instruction` 仍要求最後一個任務以既有測試確認行為未變；`template` 與 spec-driven 的相同

#### Scenario: 不照形狀寫的任務清單照常通過

- **WHEN** 以 `speclink new artifact tasks --change demo --stdin` 寫入只有一個任務「- [ ] 1.1 一句沒有冒號也沒有驗證標記的長句」的任務清單，接著執行 `speclink validate demo`
- **THEN** 寫入的 exit code 為 0；`validate` 的輸出沒有任何一條訊息提到任務的形狀、標題或標記

#### Scenario: fork 的輸出帶著新的指引

- **WHEN** 執行 `speclink schema fork spec-driven my-flow` 並讀取產出的 schema.yaml
- **THEN** tasks 的 instruction 含三組標記的指引，檔案內容與內建的正典 YAML 逐位元組相同

<!-- @trace
source: task-title-convention
updated: 2026-11-26T09:46:44+08:00
-->

---
### Requirement: 設計範本含 Open Questions 段落，提案與設計的說明寫明二級標題不翻譯

內建 schema `spec-driven` 與 `no-spec-change` 共用的設計範本 SHALL 以 `## Open Questions` 作為最後一個二級標題，排在 `## Risks / Trade-offs` 之後。這個標題底下 SHALL 只有一行 HTML 註解，內容為 `<!-- One "- " list item per question that is still open. When no question is open, write one sentence, not a list item. -->`。範本既有的五個二級標題（`## Context`、`## Goals / Non-Goals`、`## Decisions`、`## Implementation Contract`、`## Risks / Trade-offs`）與它們底下的內容 SHALL 不變。

兩個內建 schema 的 proposal instruction 與 design instruction SHALL 各含同一句指引：`Keep each "##" section heading in English, exactly as given: do not translate it. Write the content under the heading in the artifact language.`。這句指引 SHALL 是 instruction 的固定文字，SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變；instructions JSON 的 `locale` 欄位 SHALL 照舊回報這份文件的語言。specs instruction 與 tasks instruction SHALL NOT 含這句指引，兩者的 `instruction` 與 `template` SHALL 維持既有的位元級輸出。

這是刻意的輸出變更：變更前 `speclink instructions design` 的範本沒有 `## Open Questions`，proposal 與 design 的 instruction 沒有這句指引；變更後多出它們，其餘文字不變。人眼輸出（不帶 `--json`）SHALL 印出同一份範本與同一份 instruction；`--no-color` SHALL NOT 改變範本與 instruction 的文字。`speclink schema fork` 對兩個內建 schema 的輸出 SHALL 帶著新的範本與新的 instruction（與正典逐位元組相同的既有規則不變）。已經 fork 出去的自訂 schema SHALL NOT 被改寫。

這條需求是給寫文件的人與 agent 的指引，不是寫入時的檢查：`speclink new artifact design` 與 `speclink new artifact proposal` SHALL NOT 因為文件缺少 `## Open Questions`、或二級標題不是英文而拒絕寫入；`speclink validate` 與 `speclink analyze` SHALL NOT 為此回報任何訊息。既有的寫入檢查（設計文件要有 `## Context`，提案要有 `## Why`、`## Problem` 或 `## Summary`）SHALL 維持不變，這條需求 SHALL NOT 新增其他檢查。這條需求 SHALL NOT 新增子指令或旗標；`speclink instructions` 不讀 stdin，成功時 exit code 為 0、內容印到 stdout，失敗時（例如找不到變更）SHALL 維持既有的非 0 exit code 與 stderr 訊息。它只讀取，SHALL NOT 建立或修改任何檔案。

#### Scenario: spec-driven 的設計範本以 Open Questions 結尾

- **WHEN** 對 spec-driven 的變更 demo 執行 `speclink instructions design --change demo --json`
- **THEN** exit code 為 0；`template` 的二級標題依序是 `## Context`、`## Goals / Non-Goals`、`## Decisions`、`## Implementation Contract`、`## Risks / Trade-offs`、`## Open Questions`；`## Open Questions` 底下只有那一行 HTML 註解；`instruction` 含 `Keep each "##" section heading in English, exactly as given: do not translate it. Write the content under the heading in the artifact language.`

#### Scenario: no-spec-change 的設計範本與說明相同

- **WHEN** 對 no-spec-change 的變更 chore 執行 `speclink instructions design --change chore --json`
- **THEN** exit code 為 0；`template` 與 spec-driven 的設計範本逐字相同；`instruction` 含同一句指引

#### Scenario: 提案的說明含同一句指引，範本不變

- **WHEN** 分別對 spec-driven 的變更 demo 與 no-spec-change 的變更 chore 執行 `speclink instructions proposal --change <名稱> --json`
- **THEN** 兩者 exit code 為 0；兩者的 `instruction` 都含那一句指引；兩者的 `template` 與這條需求加入之前逐位元相同

#### Scenario: specs 與 tasks 的說明不變

- **WHEN** 對 spec-driven 的變更 demo 執行 `speclink instructions specs --change demo --json` 與 `speclink instructions tasks --change demo --json`
- **THEN** 兩者的 `instruction` 都不含那一句指引，`instruction` 與 `template` 和這條需求加入之前逐位元相同

#### Scenario: 指引不隨語言改變

- **WHEN** 專案的 `locale` 分別是 `tw`、`ja`、`en` 與未設定，各執行一次 `speclink instructions design --change demo --json`
- **THEN** 四次的 `template` 逐字相同，四次的 `instruction` 都含同一句英文指引；`locale` 欄位分別回報繁體中文、日文、英文與英文

#### Scenario: 人眼輸出帶同一份範本

- **WHEN** 執行 `speclink instructions design --change demo --no-color`
- **THEN** exit code 為 0；stdout 含 `## Open Questions` 與那一行 HTML 註解，也含那一句指引；輸出沒有 ANSI 控制碼

#### Scenario: fork 的輸出帶新的範本與說明

- **WHEN** 執行 `speclink schema fork spec-driven my-flow`
- **THEN** exit code 為 0；產出的設計範本含 `## Open Questions` 與那一行 HTML 註解；產出的 schema YAML 的 proposal 與 design 的 instruction 含那一句指引

#### Scenario: 寫入不檢查標題與段落

- **WHEN** 以 `speclink new artifact design --change demo --stdin` 寫入一份有 `## Context`、沒有 `## Open Questions`、而且把 `## Decisions` 寫成「## 決策」的設計文件，再執行 `speclink validate demo`
- **THEN** 寫入的 exit code 為 0；`validate` 的輸出沒有任何一條訊息提到 Open Questions 或標題的語言

#### Scenario: 找不到變更時照既有方式失敗

- **WHEN** 沒有名為 missing 的變更，執行 `speclink instructions design --change missing --json`
- **THEN** exit code 不是 0，錯誤訊息印到 stderr，與這條需求加入之前相同；stdout 沒有範本

<!-- @trace
source: design-open-questions-count
updated: 2026-12-01T13:56:51+08:00
-->

---
### Requirement: specs 指示說明需求的四條寫法

內建 schema `spec-driven` 的 specs instruction SHALL 含一段寫法指引，列出四條寫法：

| 寫法 | 內容 |
| ---- | ---- |
| 一條需求只講一件事 | 一條需求陳述一個行為；需要再講第二個行為時，寫成第二條需求 |
| 第一句用短句講行為 | 第一句講誰做什麼；只讀第一句的人就知道這條需求承諾什麼 |
| 條件用清單列，對照用表格 | 三個以上的條件、情況或例外一行一個列成清單；隨情況而不同的值排成表格；不把它們串在同一個句子裡 |
| 歷史不寫進需求 | 行為以前是怎樣、為什麼改，寫在 design.md；MODIFIED 需求提到舊行為的地方只有一行 `<!-- BEFORE: … -->` 註記 |

指引 SHALL 另外寫明兩件事：

- 適用範圍：新增的每一條需求，以及 MODIFIED 需求裡這次新增或改動的文字。沒有要改的需求不重排；不為了第一條寫法去拆既有的需求。
- 精確的名稱照樣寫：指令、旗標、欄位名、檔名與數值維持原樣；四條寫法改的是結構，不是精確度。

既有的格式規定（`### Requirement:`、SHALL／MUST、`#### Scenario:` 與 WHEN／THEN、每條需求至少一個情境）SHALL 照舊留在 instruction 裡。

指引的文字 SHALL 是英文，SHALL NOT 隨 `locale` 或 `spec_locale` 是 `tw`、`ja`、`en` 或未設定而改變；引擎依規格語言附加在 instruction 最後的那一段照舊。

`spec-driven` 的 specs 範本裡，需求內文的佔位文字 SHALL 為 `<!-- One short sentence that states the behavior. Then the conditions, one per line. -->`，SHALL NOT 再是 `<!-- requirement text -->`。

這段指引 SHALL NOT 成為格式守門：規格差異不符合四條寫法時，`speclink new artifact spec`、`speclink validate`、`speclink analyze` 與 `speclink archive` 的結果 SHALL 與符合時相同。

`no-spec-change` 沒有 specs 產出，SHALL NOT 受本需求影響。`speclink schema fork spec-driven` 的輸出 SHALL 仍與正典 YAML 逐位元組相同。專案層與使用者層的自訂 schema SHALL NOT 被改寫。remote 模式下 instruction 由 server 計算，內容 SHALL 是 server 所用引擎版本的指示。

#### Scenario: specs 指示列出四條寫法

- **WHEN** 對 schema 為 spec-driven 的變更 `demo` 執行 `speclink instructions specs --change demo --json`
- **THEN** exit code 為 0；`instruction`（字串）含四條寫法各一行、適用範圍、精確的名稱照樣寫三段文字，並照舊含 `MUST include full updated content` 與 `Scenarios MUST use exactly 4 hashtags`；`template`（字串）含新的佔位文字 `<!-- One short sentence that states the behavior. Then the conditions, one per line. -->`，不含 `<!-- requirement text -->`

#### Scenario: 人眼輸出帶同一段指引

- **WHEN** 執行 `speclink instructions specs --change demo` 與 `speclink instructions specs --change demo --no-color`
- **THEN** 兩次的 exit code 都是 0；stdout 的指示內容含同樣的四條寫法；`--no-color` 的輸出不含 ANSI 色彩

#### Scenario: 指引不隨語言設定改變

- **WHEN** `locale` 與 `spec_locale` 依下表設定，執行 `speclink instructions specs --change demo --json`
- **THEN** 四次的 `instruction` 中寫法指引的那一段逐字相同；只有最後一段（規格語言的說明）依下表不同

##### Example: 指引與語言設定

| locale | spec_locale | 寫法指引的那一段 | 最後一段 |
| ------ | ----------- | ---------------- | -------- |
| 未設定 | 未設定 | 英文，逐字相同 | 規格以英文撰寫 |
| tw | auto | 英文，逐字相同 | 規格以繁體中文撰寫 |
| ja | ja | 英文，逐字相同 | 規格以日文撰寫 |
| en | tw | 英文，逐字相同 | 規格以繁體中文撰寫 |

#### Scenario: 不照寫法寫的規格照常通過

- **WHEN** 以 `speclink new artifact spec demo-cap --change demo --stdin --new` 寫入一條把五個行為與一段修訂歷史寫成同一個長句的需求（格式合法、有一個情境），接著執行 `speclink validate demo` 與 `speclink analyze demo --json`
- **THEN** 寫入的 exit code 為 0；`validate` 通過；`validate` 與 `analyze` 的輸出沒有任何一條訊息提到需求的長度、句數、清單、表格或歷史

#### Scenario: 找不到變更時照舊失敗

- **WHEN** 執行 `speclink instructions specs --change no-such-change --json`
- **THEN** exit code 非 0，stderr 指出找不到這個變更，stdout 不輸出 payload（與本次修訂前相同）

#### Scenario: fork 的輸出帶著寫法指引

- **WHEN** 執行 `speclink schema fork spec-driven my-flow` 並讀取產出的 schema.yaml
- **THEN** specs 的 instruction 含四條寫法的指引，檔案內容與內建的正典 YAML 逐位元組相同

#### Scenario: 既有的自訂 schema 不被改寫

- **WHEN** 專案在本次修訂前已有 fork 出來的自訂 schema `my-flow`，升級後執行 `speclink update`，再對用 `my-flow` 的變更執行 `speclink instructions specs --change demo --json`
- **THEN** `my-flow` 的 schema.yaml 逐位元組不變；`instruction` 是該檔原本的內容，不含四條寫法的指引

<!-- @trace
source: spec-requirement-writing-rules
updated: 2026-12-03T14:17:53+08:00
-->