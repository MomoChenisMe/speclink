## ADDED Requirements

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
