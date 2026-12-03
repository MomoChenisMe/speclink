## MODIFIED Requirements

### Requirement: 技能共用的對話語言段落
<!-- BEFORE: 共用的對話段落只有對話語言一段；技能沒有白話或技術用語的規則 -->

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
