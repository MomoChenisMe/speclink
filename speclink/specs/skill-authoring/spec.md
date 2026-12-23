# skill-authoring Specification

## Purpose

技能原稿的寫法規範與品質量測：規定 speclink-core 內嵌的技能原稿要怎麼寫，才能讓 Claude、Codex、Copilot 與自訂描述子接上的模型都照做；哪些規範由測試機械擋住；以及如何用實跑評測比較技能的新舊版本。本 capability 只管技能文字的寫法與量測，不管單一技能的流程行為（屬各逐技能規格），也不管跨技能的入口與交棒路由（屬 skill-routing）。

## Requirements

### Requirement: 技能原稿的跨模型寫法規範

crates/engine/speclink-core/assets/skills/ 下每一份技能原稿 SHALL 依下列十條撰寫：

1. 每條規則在同一份技能中 SHALL 只完整陳述一次，寫在模型執行該動作的步驟裡；其他位置需要提及時 SHALL 只用一句話指向該處。
2. 規則之間 SHALL NOT 互相矛盾；一條規則有例外時，SHALL 寫明哪一條優先。
3. 全大寫強調字（MUST、NEVER、SHALL、ALWAYS、IMPORTANT、CRITICAL、STOP、NOT）SHALL 只用於鐵律：做錯會毀損資料、無法還原、必須停下等使用者，或引擎會靜默誤讀的固定格式。
4. 同一概念 SHALL 只用一個詞。
5. 依工具而不同的能力 SHALL 附退路：指示使用 AskUserQuestion 時，SHALL 寫明工具不可用時以純文字詢問並等待回覆；指示開子代理時，SHALL 寫明不能開子代理時由主執行緒自己執行。
6. 多步驟流程 SHALL 以編號步驟呈現；判斷點 SHALL 寫成「條件 → 動作」；固定格式的產出 SHALL 附樣板；技能結尾 SHALL 附產出的自我檢查清單。
7. 技能 SHALL NOT 含歷史資訊：design 決策編號、日期、某條規則由哪個變更加入。示範格式用的時間戳放在程式碼區塊或行內程式碼中，不算歷史資訊。
8. 單一原稿檔 SHALL NOT 超過 500 行。由多份原稿組成的技能（apply-with-worktree）以各份原稿分別計算。
9. 判斷標準的原文 SHALL NOT 為了縮短篇幅而濃縮；縮短只能來自刪除重複陳述、刪除歷史資訊與重整結構。
10. 技能之間的引用 SHALL 寫成 `/speclink:<名稱>`，指令中 `--agent` 的值 SHALL 寫成 `{{TOOL}}`，由渲染依工具換成各自的寫法；提到 plan mode 的內容 SHALL 獨立成一行，因為自訂描述子的渲染會整行刪除提到 plan mode 的行。

本規範約束技能文字的寫法，SHALL NOT 改變技能所描述的流程行為；逐技能規格要求技能寫到的內容 SHALL 全部保留。

#### Scenario: 同一規則只完整陳述一次

- **WHEN** 檢視任一份技能原稿中的任一條規則
- **THEN** 該規則的全文在原稿中只出現一次，位於模型執行該動作的步驟；其他提及處只有一句指向該步驟的話

#### Scenario: 有例外的規則寫明優先序

- **WHEN** 一份技能同時要求「持續做完全部任務」與「遇到手動任務時停下」
- **THEN** 技能寫明遇到手動任務時，停下的規則優先

#### Scenario: 工具相依的能力附退路

- **WHEN** 一份技能指示用 AskUserQuestion 詢問使用者
- **THEN** 同一份技能寫明 AskUserQuestion 不可用時，以純文字提出同樣的問題並等待使用者回覆

#### Scenario: 示範用的時間戳不算歷史

- **WHEN** 一份技能需要示範 RFC 3339 時間戳的格式
- **THEN** 時間戳放在程式碼區塊或行內程式碼中；技能的散文不含 design 決策編號，也不含「某條規則由哪個變更加入」的說明

#### Scenario: 技能引用依工具渲染

- **WHEN** 原稿寫著 `/speclink:ingest`，分別以 claude、codex、copilot、pi、cursor 與自訂描述子渲染
- **THEN** 六份技能檔中的引用依序為 `/speclink-ingest`、`$speclink-ingest`、`/speclink-ingest`、`/skill:speclink-ingest`、`/speclink-ingest`、`speclink-ingest`（技能的名稱，和動詞的 `speclink <動詞>` 分得開）；Codex 與 pi 渲染的技能檔不含 `/speclink-` 形式的技能引用

##### Example: 同一個引用在六種渲染目標

| 渲染目標 | 原稿 `/speclink:ingest` 的渲染結果 |
| --- | --- |
| claude | `/speclink-ingest` |
| codex | `$speclink-ingest` |
| copilot | `/speclink-ingest` |
| pi | `/skill:speclink-ingest` |
| cursor | `/speclink-ingest` |
| 自訂描述子 | `speclink-ingest` |

#### Scenario: 判斷標準不濃縮

- **WHEN** 改寫一份含判斷標準清單的技能（例如 improve 的摩擦訊號與刪除測試）
- **THEN** 判斷標準的原文保留；篇幅的減少只來自刪除重複陳述、刪除歷史資訊與重整結構


<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 寫法規範的機械守門

speclink-core 的整合測試（`cargo test -p speclink-core --test it`）SHALL 列出 crates/engine/speclink-core/assets/skills/ 下全部 `.md` 原稿，逐份檢查下列六項；任一項不符時測試 SHALL 失敗（非零 exit code），失敗訊息 SHALL 指名原稿檔名、違反的項目，以及規範出處「skill-authoring 規格『技能原稿的跨模型寫法規範』」：

1. **行數**：原稿行數 SHALL NOT 超過 500。行數以行為單位計算，LF 與 CRLF 結尾 SHALL 得到相同結果。
2. **強調字上限**：以大小寫敏感、字詞邊界比對 MUST、NEVER、SHALL、ALWAYS、IMPORTANT、CRITICAL、STOP、NOT 的出現次數，次數 SHALL NOT 超過測試內登記表為該原稿登記的上限。登記表 SHALL 涵蓋 assets/skills/ 下每一份原稿；出現未登記的原稿時測試 SHALL 失敗，並要求登記上限。上限只在修改登記表時改變。
3. **不寫歷史**：移除 fenced code block 與行內程式碼之後，原稿 SHALL NOT 含 `YYYY-MM-DD` 形式的日期（前後不接數字即算，緊貼中文或後接時間的日期也算）；原稿全文 SHALL NOT 含 `design D` 加數字的決策編號，也 SHALL NOT 含「design 決策」字樣。
4. **工具退路**：原稿含 `AskUserQuestion` 時，SHALL 含 `plain text`（不分大小寫）；原稿含 `sub-agent`、`subagent` 或 `Agent tool` 時，SHALL 含 `cannot spawn` 或 `can't spawn`（不分大小寫）。單獨的 `inline` 不算退路：無關的句子也常含這個字。
5. **渲染記號**：原稿 SHALL NOT 含寫死的技能引用——前一個字元不是英數字、底線、`.`、`/` 或 `:` 的 `/speclink-` 加小寫字母（`.claude/skills/speclink-apply` 這類路徑不算）；原稿 SHALL NOT 含 `$speclink-`，也 SHALL NOT 含 `--agent claude`、`--agent codex`、`--agent copilot`、`--agent pi` 或 `--agent cursor`。
6. **規格路徑只在條件區塊裡**：規格資料夾的佔位符（`{{SPEC_DIR}}`）與 `.evidence.json`、`.meta.yaml` 兩個檔名 SHALL 只出現在「規格資料夾在這個 checkout」的條件區塊內。原稿 SHALL NOT 把規格資料夾的名稱寫死（`speclink/` 或 `openspec/` 後面接 changes、specs、discussions、manual、LANGUAGE.md 或 config.yaml）；工作資料夾 `.speclink/`、`speclink/<變更名稱>` 的分支名稱與技能資料夾的路徑不算。豁免的原稿 SHALL 列在測試內的封閉登記表，每筆附理由；未登記的原稿一律受檢。另外，不論是否豁免，原稿的條件區塊寫壞時（渲染會回報錯誤的情況）測試 SHALL 失敗並帶出原稿與行號；提到 SPEC_IN_CHECKOUT 的行 SHALL 是三種區塊記號之一——多一個空白或寫成小寫的記號會被渲染當成一般文字，兩種情況的內容都會留下。

#### Scenario: 強調字超過登記上限

- **WHEN** 在 review.md 多加一個 MUST，使 review.md 的強調字次數比登記上限多 1，再執行 `cargo test -p speclink-core --test it`
- **THEN** 測試失敗，訊息含 review.md、「強調字上限」、登記上限與實際次數，以及規範出處

#### Scenario: 強調字減少時通過

- **WHEN** 從 review.md 刪掉一個 NEVER，登記表不變
- **THEN** 測試通過

##### Example: 強調字的計次

| 原稿片段 | 計入次數 | 理由 |
| --- | --- | --- |
| `Do NOT stop here` | 1 | NOT 為全大寫的獨立字詞 |
| `This is not optional` | 0 | 小寫不計 |
| `See the NOTE below` | 0 | NOTE 不是 NOT（字詞邊界） |
| `STOP and ask. NEVER guess.` | 2 | STOP 與 NEVER 各 1 |

#### Scenario: 原稿超過 500 行

- **WHEN** 某份原稿有 501 行
- **THEN** 測試失敗，訊息含該原稿檔名、「行數」與實際行數 501

#### Scenario: 程式碼內的時間戳不誤判

- **WHEN** manual.md 的 fenced code block 中有 `generated: 2026-09-05T23:31:00+08:00`，散文中沒有日期
- **THEN** 不寫歷史的檢查通過

#### Scenario: 散文中的日期失敗

- **WHEN** 某份原稿的散文寫著「此規則於 2026-08-10 加入」
- **THEN** 測試失敗，訊息含該原稿檔名、「不寫歷史」與命中的日期

#### Scenario: 缺少工具退路

- **WHEN** 某份原稿含 `AskUserQuestion` 但全文不含 `plain text`
- **THEN** 測試失敗，訊息含該原稿檔名與「工具退路」

#### Scenario: 寫死的技能引用

- **WHEN** 某份原稿寫著「run `/speclink-apply <name>`」
- **THEN** 測試失敗，訊息含該原稿檔名、「渲染記號」與命中的 `/speclink-apply`

#### Scenario: 寫死的 pi 或 cursor agent 值

- **WHEN** 某份原稿寫著「speclink review stamp x --agent cursor」或「--agent pi」
- **THEN** 測試失敗，訊息含該原稿檔名、「渲染記號」與命中的 `--agent cursor` 或 `--agent pi`

#### Scenario: 技能目錄路徑不誤判

- **WHEN** 某份原稿寫著 `.claude/skills/speclink-propose/SKILL.md`，沒有其他寫死的引用
- **THEN** 渲染記號的檢查通過

#### Scenario: 新原稿未登記上限

- **WHEN** assets/skills/ 新增一份 `example.md`，登記表沒有它
- **THEN** 測試失敗，訊息含 `example.md` 並要求在登記表登記強調字上限

#### Scenario: 區塊外的規格路徑

- **WHEN** 一份未豁免的原稿在條件區塊之外含規格資料夾的佔位符
- **THEN** 守門測試失敗，訊息指名該原稿與第六項

#### Scenario: 區塊內的規格路徑通過

- **WHEN** 一份原稿只在「規格資料夾在這個 checkout」的條件區塊內含規格資料夾的佔位符與 `.evidence.json`
- **THEN** 守門測試的第六項通過

#### Scenario: 豁免的原稿不受第六項檢查

- **WHEN** 登記表列有 baseline 與它的理由，baseline 的原稿在區塊外含規格資料夾的佔位符
- **THEN** 守門測試的第六項對 baseline 通過

#### Scenario: 寫死的規格資料夾名稱

- **WHEN** 一份未豁免的原稿寫著「Read `speclink/changes/<name>/tasks.md`」
- **THEN** 守門測試失敗，訊息指名該原稿、第六項與命中的 `speclink/changes`

#### Scenario: 拼錯的區塊記號

- **WHEN** 一份原稿的某一行寫著 `{{ #SPEC_IN_CHECKOUT}}`（多一個空白）
- **THEN** 守門測試失敗，訊息指名該原稿並帶出那一行的內容


<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 技能評測套件

repo SHALL 備有技能評測套件 integrations/claude-code/skill-evals/：一個含 `.claude-plugin/plugin.json` 的 Claude Code plugin，評測題目放在 `evals/<題目名>/`，以 `claude plugin eval` 執行。每題 SHALL 只驗單輪；每題的 prompt.md frontmatter SHALL 以 `tags` 標示 `skill:<技能短名>`。repo 內 `.claude/skills/` 下的每個 `speclink-<短名>` 技能 SHALL 至少有一題標示 `skill:<短名>`；`node --test scripts/claude-code/skill-evals.test.mjs` SHALL 檢查這項涵蓋度，缺題時失敗並列出缺題的技能短名。

評測執行腳本 `scripts/claude-code/skill-evals.mjs` SHALL 提供兩個子指令，輸出皆為不帶顏色的純文字，正常結果寫到 stdout、錯誤寫到 stderr，不讀 stdin：

- `run --speclink <執行檔路徑> --model <模型 ID> --label <名稱> --max-cost-usd <金額>`：SHALL 讓評測工作區內執行的 `speclink` 都是指定的執行檔（同時決定受測的技能版本與 CLI 版本），SHALL 把該執行檔 `--version` 的輸出寫進 `target/skill-evals/<名稱>/speclink-version.txt`，SHALL 以每題 3 次、不跑無技能對照組、指定模型與花費上限執行評測，結果寫進 `target/skill-evals/<名稱>/`。評測工具因花費上限或認證失敗而以 2 結束時，`run` SHALL 以 2 結束。四個參數缺任何一個時，`run` SHALL 以非零 exit code 結束並在 stderr 說明缺少的參數。
- `compare <舊結果目錄> <新結果目錄>`：SHALL 讀兩個目錄的 `aggregate-result.json`，逐題在 stdout 印出題目、舊分數、新分數與差值。任一題新分數低於舊分數時 SHALL 以 1 結束並列出退步的題目；兩邊題目集合不同時 SHALL 以 2 結束並列出缺少的題目；否則 SHALL 以 0 結束。無法比較時 SHALL 以 3 結束、在 stderr 指名該檔案，且 stdout 不印比較結果；無法比較指任一個 `aggregate-result.json` 不存在、不是 JSON，或因花費上限而不完整（頂層 `partial` 為 true，或任一次執行的 `skippedPaidGraders` 為 true：該次略過了付費評分，分數不能和完整結果比）。

執行腳本需要 claude CLI 與使用者的額度，SHALL NOT 在 CI 執行；只有 skill-evals.test.mjs 隨 `node --test` 在 CI 執行。

#### Scenario: 技能缺評測題

- **WHEN** `.claude/skills/` 下有 `speclink-trace`，而 evals 下沒有任何題目的 tags 含 `skill:trace`
- **THEN** `node --test scripts/claude-code/skill-evals.test.mjs` 失敗，訊息列出 `trace`

#### Scenario: 比較結果有退步

- **WHEN** 執行 `node scripts/claude-code/skill-evals.mjs compare target/skill-evals/old-haiku target/skill-evals/new-haiku`，兩邊題目相同且至少一題新分數較低
- **THEN** stdout 逐題列出新舊分數與差值，並列出退步的題目；exit code 為 1

##### Example: 比較的判定

| 題目 | 舊分數 | 新分數 | 判定 |
| --- | --- | --- | --- |
| propose-from-discussion | 0.67 | 1.00 | 進步 |
| apply-leaves-manual-task | 1.00 | 1.00 | 持平 |
| commit-gate-shows-plan | 1.00 | 0.67 | 退步，exit 1 |

#### Scenario: 比較結果沒有退步

- **WHEN** 兩邊題目相同，每題新分數都大於或等於舊分數
- **THEN** stdout 逐題列出新舊分數與差值；exit code 為 0

#### Scenario: 題目集合不同

- **WHEN** 舊結果有 trace-cites-archive 這一題，新結果沒有
- **THEN** stdout 列出缺少的題目 trace-cites-archive；exit code 為 2

#### Scenario: 結果檔不存在

- **WHEN** 執行 compare 時，新結果目錄沒有 aggregate-result.json
- **THEN** stderr 指名缺少的檔案路徑；exit code 為 3

#### Scenario: 結果因花費上限而不完整

- **WHEN** 執行 compare 時，新結果的 aggregate-result.json 頂層 `partial` 為 true
- **THEN** stderr 指名該檔案；stdout 不印比較結果；exit code 為 3

#### Scenario: run 以指定執行檔決定受測版本

- **WHEN** 執行 `node scripts/claude-code/skill-evals.mjs run --speclink target/skill-evals/speclink-old --model claude-haiku-5-5 --label old-haiku --max-cost-usd 20`
- **THEN** `target/skill-evals/old-haiku/speclink-version.txt` 記錄 target/skill-evals/speclink-old 的 `--version` 輸出；評測工作區內 scaffold 與受測模型執行的 `speclink` 都是這個執行檔；評測結果寫進 `target/skill-evals/old-haiku/`

#### Scenario: run 缺少參數

- **WHEN** 執行 `node scripts/claude-code/skill-evals.mjs run --speclink target/debug/speclink --label new-opus`，沒有 --model 與 --max-cost-usd
- **THEN** stderr 說明缺少 --model 與 --max-cost-usd；exit code 非零；不啟動評測

<!-- @trace
source: optimize-skill-prompts
updated: 2026-10-08T16:45:46+08:00
-->

---
### Requirement: 技能共用的對話語言段落

speclink 渲染的每一份產品技能檔（registry 中的全部技能；claude、codex、copilot、pi、cursor 五個內建工具與自訂描述子皆同）SHALL 在 frontmatter 與 fork 前言或 invocation 說明（若有）之後、技能內文之前，恰好含一次共用的對話段落。共用的對話段落 SHALL 由兩段組成，中間隔一個空行：先是對話語言段落，以 `**Conversation language**:` 開頭；緊接著是對話用語段落，以 `**Conversation wording**:` 開頭。兩段在每份技能檔 SHALL 各恰好出現一次。兩段的來源 SHALL 為同一份原稿 crates/engine/speclink-core/assets/skills/conversation-language.md，SHALL NOT 在各技能原稿各存一份複本。

對話語言段落 SHALL 依序規定五件事：

1. 對使用者說的話（進度、提問、摘要）以使用者跟 Agent 講話的語言撰寫。
2. 技能以英文撰寫、回報範例只示範格式：範例的散文要翻譯，指令、檔案路徑、程式碼與固定 token（嚴重度標籤、狀態詞）維持原樣。
3. 步驟規定其自身產出的語言（文件、報告，或呈現結果與提問的方式，例如經 `locale`）時，該產出以該步驟為準，優先於第 1 件。
4. 修改既有文件且沒有步驟規定語言時，沿用該文件原本的語言。
5. 在 fork 情境中執行、看不到對話時，使用收到的請求所用的語言。

對話用語段落 SHALL 依序規定七件事：

1. 對使用者說第一句話之前，執行一次 `speclink workflow-config conversation` 取得對話用語的有效值（`plain` 或 `technical`）。
2. 指令失敗時用 `plain`，SHALL NOT 因此停下技能的流程。
3. 使用者在對話裡指定說法時（例如要求講技術一點），以使用者說的為準，只管當次對話，SHALL NOT 寫入設定。
4. `plain`：對使用者說的話 SHALL NOT 出現程式內部的名稱——函式、型別、hook、callback 的名稱、檔案路徑、標記或標籤的寫法；改講它做什麼、對使用者有什麼不同。
5. `plain` 時照樣講的名稱：使用者要親手輸入的指令、畫面上看得到的名稱、使用者自己先講的詞，以及要使用者親手打開的檔案的檔名。
6. `technical`：照程式的名稱講。
7. 範圍：只管對使用者說的話。文件、記錄、工單與產出物 SHALL 照各步驟的規定寫，精確的名稱照樣寫進去；`plain` 時對話裡省略的名稱，在步驟要求寫出依據或位置之處 SHALL 照樣寫出檔案路徑、函式名或行號；`plain` SHALL NOT 減少技能要問的事與要回報的事。

兩段 SHALL NOT 含全大寫強調字，其原稿在強調字守門的上限表登記為 0。對話語言段落 SHALL NOT 讓 `locale` 決定對話語言，只有步驟明文綁定的產出依 `locale`（例如 review 的回合呈現與提問）；`locale` 為 tw、ja、en 或未設定時，兩段內容逐字相同。對話用語的有效值 SHALL 在技能執行時讀取，SHALL NOT 在渲染技能檔時代入：`conversation` 為 plain、technical 或未設定時，兩段內容逐字相同，改這個設定 SHALL NOT 讓技能檔過期。`speclink instructions --skill <name>` 輸出的原稿 SHALL NOT 含這兩段；內部技能（tdd、clarify、sync）不渲染為技能檔，不在本條範圍。

此為刻意變更：所有產品技能檔在對話語言段落之後多出對話用語段落；對話語言段落的文字與兩段之外的技能內容維持既有位元級輸出（另行變更的技能除外）。

#### Scenario: 每份產品技能檔恰含一次段落

- **WHEN** 在空目錄執行 speclink init 並選 claude 與 codex 兩個工具
- **THEN** .claude/skills 與 .agents/skills 下每一份 speclink-* 技能的 SKILL.md 都恰好含一次 `**Conversation language**:` 與恰好一次 `**Conversation wording**:`，後者緊接在前者那一段之後；兩段的位置在 frontmatter 結尾 `---` 之後、該技能內文第一行之前；exit code 為 0

#### Scenario: fork 技能的前言在段落之前

- **WHEN** 渲染 claude 工具的 speclink-drift 技能檔（fork 技能，帶 fork 前言）
- **THEN** 技能檔依序為 frontmatter、fork 前言、對話語言段落、對話用語段落、drift 技能內文

#### Scenario: 自訂描述子的技能檔同樣帶段落

- **WHEN** .speclink.yaml 宣告一個自訂描述子後執行 speclink update
- **THEN** 該描述子技能目錄下每一份 speclink-* 技能檔都在 invocation 說明之後、技能內文之前恰好含一次對話語言段落與一次對話用語段落

#### Scenario: instructions --skill 的原稿不含段落

- **WHEN** 執行 speclink instructions --skill audit
- **THEN** stdout 為 audit 技能原稿，不含 `**Conversation language**:`，也不含 `**Conversation wording**:`；exit code 為 0

#### Scenario: 段落用了大寫強調字時守門失敗

- **WHEN** 對話語言段落或對話用語段落的原稿含 `NOT` 這類全大寫強調字，執行 cargo test -p speclink-core
- **THEN** 技能原稿守門測試失敗，訊息點名 conversation-language.md 的強調字上限 0 與實際數量

##### Example: 段落與 locale 無關

| speclink/config.yaml 的 locale | 技能檔中的段落 |
| ------------------------------ | -------------- |
| tw | 與原稿逐字相同的英文段落 |
| ja | 與原稿逐字相同的英文段落 |
| en | 與原稿逐字相同的英文段落 |
| 未設定 | 與原稿逐字相同的英文段落 |

#### Scenario: 對話用語段落寫明讀取指令與退路

- **WHEN** 渲染 claude 工具的 speclink-discuss 技能檔
- **THEN** 對話用語段落含 `speclink workflow-config conversation`、`plain` 與 `technical` 三個字面，並寫明指令失敗時用 `plain`

#### Scenario: 對話用語段落寫明白話的規則與例外

- **WHEN** 渲染 codex 工具的 speclink-propose 技能檔
- **THEN** 對話用語段落寫明：`plain` 時對話不出現函式、hook、callback 的名稱、檔案路徑與標記的寫法；使用者要親手輸入的指令、畫面上看得到的名稱、使用者先講的詞與要使用者親手打開的檔名照樣講；規則只管對話，文件與記錄照各步驟的規定寫，`plain` 時對話省略的檔案路徑、函式名或行號照樣寫進步驟要求依據或位置之處

#### Scenario: 改對話用語設定不改變技能檔

- **WHEN** 專案執行 speclink workflow-config set conversation technical 之後執行 speclink update
- **THEN** 兩個指令的 exit code 都是 0；每一份 speclink-* 技能檔與設定前逐位元相同；set 的輸出不含技能檔過期的提示

##### Example: 段落與 conversation 無關

| speclink/config.yaml 的 conversation | 技能檔中的兩段 |
| ------------------------------------ | -------------- |
| plain | 與原稿逐字相同的英文段落 |
| technical | 與原稿逐字相同的英文段落 |
| 未設定 | 與原稿逐字相同的英文段落 |


<!-- @trace
source: conversation-wording-setting
updated: 2026-12-03T17:48:26+08:00
-->

---
### Requirement: 原稿的條件區塊

技能原稿 SHALL 能以條件區塊標示只在一種情況產生的內容：`{{#SPEC_IN_CHECKOUT}}` 到 `{{/SPEC_IN_CHECKOUT}}` 之間的行只在「規格資料夾位於這個 checkout」時留下；`{{^SPEC_IN_CHECKOUT}}` 到 `{{/SPEC_IN_CHECKOUT}}` 之間的行只在不位於時留下。記號 SHALL 各自獨佔一行，記號行 SHALL NOT 出現在渲染結果。區塊 SHALL NOT 巢狀；沒有關閉的區塊、沒有開啟的關閉記號、名稱不是 SPEC_IN_CHECKOUT 的區塊記號 SHALL 讓渲染回報錯誤並指出原稿與行號。條件的名稱 SHALL 只有這一個。區塊的處理 SHALL 先於其他佔位符的取代，並 SHALL 同樣套用於被插入的共用片段。LF 與 CRLF 結尾的原稿 SHALL 得到相同的結果。渲染結果 SHALL NOT 殘留任何 `{{`。

#### Scenario: 兩種情況各留下自己的區塊

- **WHEN** 原稿依序含一行一般文字、一個「在」的區塊（內含一行甲）與一個「不在」的區塊（內含一行乙），分別以「在」與「不在」渲染
- **THEN** 「在」的結果含一般文字與甲、不含乙；「不在」的結果含一般文字與乙、不含甲；兩者都不含區塊記號

#### Scenario: 沒有關閉的區塊

- **WHEN** 原稿有開啟記號而沒有對應的關閉記號
- **THEN** 渲染回報錯誤，指出原稿與開啟記號的行號

#### Scenario: 巢狀的區塊

- **WHEN** 原稿在一個區塊內又開啟另一個區塊
- **THEN** 渲染回報錯誤

#### Scenario: 不認得的條件名稱

- **WHEN** 原稿含 `{{#REMOTE}}` 這樣的區塊記號
- **THEN** 渲染回報錯誤，指出不認得的名稱

#### Scenario: CRLF 的原稿

- **WHEN** 同一份原稿分別以 LF 與 CRLF 結尾渲染
- **THEN** 兩個結果在行結尾正規化後相同

<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 分叉執行的技能把選擇交回主對話

以分叉執行、又有步驟要使用者選擇的技能，SHALL 在分叉裡只回報選項，由主對話問使用者。分叉拿不到詢問使用者的工具，而且回覆之後就結束。

這條規則 SHALL 寫在 Claude 版技能檔的 fork 前言，並 SHALL 寫明它取代技能內文的提問步驟，包含改用純文字詢問並等待回覆的退路。前言 SHALL 規定：

- 分叉裡 SHALL NOT 問使用者，也 SHALL NOT 等待回覆。
- 報告結尾 SHALL 有 `**Decision for the user**` 段，列出該步驟的選項，建議的排第一；步驟有給指令時 SHALL 附上完整指令。
- 該段 SHALL 寫明由主對話問使用者，使用者選擇之前不執行任何一個選項。

| 技能 | 以分叉執行 | 有提問的步驟 | Claude 版帶這條規則 |
| --- | --- | --- | --- |
| drift | 是 | 是 | 是 |
| analyze | 是 | 是 | 是 |
| lookup | 是 | 否 | 否 |
| trace | 是 | 否 | 否 |

其他工具與自訂描述子的技能檔 SHALL NOT 含這條規則；它們在自己的對話裡執行，照技能內文提問。

此為刻意變更：Claude 版 drift 與 analyze 的 fork 前言多出這條規則。非 Claude 版的 drift 技能檔除版號行外維持既有位元級輸出。

#### Scenario: Claude 版的 drift 在報告結尾列出選項

- **WHEN** 使用者在 Claude Code 對停了一陣子的變更 add-auth 執行 drift 技能，漂移程度是 medium
- **THEN** 分叉的報告以 `**Decision for the user**` 段結尾，第一個選項是更新計畫並附 `/speclink-ingest add-auth`，其後是直接開工並附 `/speclink-apply add-auth`、先暫停；分叉沒有提問，也沒有執行任何一個選項

#### Scenario: Claude 版的 analyze 有嚴重發現

- **WHEN** 使用者在 Claude Code 執行 analyze 技能，報告有 CRITICAL 發現
- **THEN** 報告以 `**Decision for the user**` 段結尾，列出先修正與直接實作兩個方向，寫明由主對話問使用者

#### Scenario: 沒有要選的步驟

- **WHEN** 使用者在 Claude Code 執行 analyze 技能，報告沒有任何發現
- **THEN** 報告沒有 `**Decision for the user**` 段，只給出下一步的建議

#### Scenario: 其他工具照內文提問

- **WHEN** 檢視為 codex、copilot、pi、cursor 與自訂描述子產生的 drift 技能檔
- **THEN** 技能檔不含 `**Decision for the user**`，提問的步驟與純文字退路維持不變

#### Scenario: 新增的分叉技能漏掉規則

- **WHEN** 新增一份以分叉執行、原稿含 AskUserQuestion 的技能，Claude 版技能檔沒有這條規則，再執行 `cargo test -p speclink-core --test it`
- **THEN** 測試失敗，訊息指名該技能

<!-- @trace
source: skill-contradiction-fixes
updated: 2026-12-23T14:12:59+08:00
-->