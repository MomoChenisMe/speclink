## Context

設計文件的「Open Questions」現在只出現在產出流程的說明文字裡（spec-driven 與 no-spec-change 的 design instruction 各有一行）。設計範本沒有這一段，引擎沒有任何程式讀它，分析器與封存也不看它。Desktop 的詳情頁認得這個標題，照一般段落顯示。

討論 embedded-host-needs-13 對照程式碼之後的事實：

- 本 repo 302 份已封存的設計文件，170 份有 `## Open Questions`，標題全部是英文，沒有一份被翻譯。這是模型照說明寫出來的結果，引擎沒有保證。
- 這 170 份裡，141 份用一句話寫「無」（寫法很多種），24 份只有清單，5 份清單與文字混用，其中 9 份把「無」寫成清單項目。
- 「結構標記維持英文」的規則只加在 specs 的 instruction（由引擎附加）。提案與設計沒有對應的規則，但引擎已經靠 `## Why` 這個標題產生清單的 `summary` 與 `whyExcerpt`。
- `show --json` 已經帶設計全文（`design` 鍵）。`list --json --detail` 為了 `whyExcerpt` 已經讀每個變更的提案，為了任務數已經讀任務文件。
- 遠端的變更清單由 HTTP 入口用一次批次讀取組出每一筆 ChangeSummary；連到遠端的 CLI 把它轉回引擎的清單項目，再走同一條輸出路徑。

限制：輸出是契約，既有的鍵與值、人眼輸出都不能動；三種形態（本機專案、連到遠端的 checkout、內嵌宿主）要給相同的值；判定只能有一份實作。

利害關係人：把引擎內嵌進自己後端的整合者（要在大綱顯示還有幾個問題）、寫設計文件的 agent 與開發者、讀畫面的 PM 與 PO。

## Goals / Non-Goals

**Goals:**

- 設計範本有固定的 `## Open Questions` 段落，並寫明怎麼寫才數得到。
- 提案與設計的說明寫明二級標題不翻譯，讓引擎靠標題讀文件這件事有明文依據。
- `show --json` 與 `list --json --detail` 回報待決問題數，三種形態的值相同，判定只有一份實作。
- 「沒寫」（鍵不出現）與「0 題」（值是 0）分得出來。
- 文件寫明這個鍵，並寫明文件的歷史由宿主在提交函式保存。

**Non-Goals:**

- 不回每個問題的文字：`show --json` 的 `design` 鍵已經有設計全文。
- 不用字表判讀「無」：引擎只看結構，寫成清單項目的「無」算 1 題。這是討論裡使用者接受的代價。
- 不認翻譯過的標題：標題只認 `## Open Questions`。
- 不檢查文件有沒有這一段、標題是不是英文：寫入、validate 與 analyze 都不為此報任何訊息。
- 分析器與封存不在還有問題時提醒；Desktop 不顯示問題數；不給沒有設計文件的變更另一個寫問題的地方。這三項在討論裡列為延後。
- 不加讀文件歷史的動詞，不改儲存契約，不回報規格差異被誰改過（討論的 J11、J12 結論是不做）。
- 不回改既有的設計文件與示範專案的設計文件；不改任何技能檔，技能的版號不變。
- 不改已經 fork 的自訂產出流程。

## Decisions

### 判定規則是 speclink-core 的一個純函式

在 crates/engine/speclink-core/src/lifecycle/listing.rs 的 `why_excerpt` 旁邊加 `open_question_count(design: &str) -> Option<usize>`。它只吃文字、不碰儲存、不含 ANSI。回傳值：沒有 `## Open Questions` 段落是 `None`，有段落是 `Some(數量)`。規則照規格差異 verb-contract 的需求「show 與清單的詳細輸出帶待決問題數」逐條實作：

- 逐行掃描，圍欄與註解的狀態從文件開頭算起。不在圍欄與註解裡、行首沒有空白或 tab、去掉行尾空白之後等於 `## Open Questions` 的第一行開始段落。
- 段落裡，行首沒有空白或 tab 而且以 `- `、`* `、`+ ` 開頭，或以一到九位數字接 `.` 或 `)` 再接一個空白開頭的行算 1。
- 以三個以上的反引號或波浪號開頭的行開始圍欄，下一個以同一種符號開頭的行結束它；圍欄裡的行不算，不開始段落，也不結束段落。
- 從去掉行首空白之後以 `<!--` 開頭的行到第一個含 `-->` 的行是註解，不算，也不開始段落（和 `why_excerpt` 的註解規則相同）。
- 圍欄與註解之外，以 `## ` 開頭的行結束段落；只算第一個段落。

本機專案、HTTP 入口與輸出層都呼叫這一個函式，不另寫判斷。

考慮過的做法：

- 用字表排除「無」「None」「なし」這類項目：字表要跟著語言長大，而一句話的寫法已經由結構判定涵蓋。不採用。
- 沿用 Desktop 前端的章節切分（`packages/ui/src/docModel.ts`）：那是 TypeScript，引擎與 Server 用不到。不採用。
- 把圍欄與註解的處理省掉：範本的那一行註解本身就在段落裡，註解一定要處理；圍欄裡出現清單符號的設計文件在本 repo 有實例。不採用。

### 清單的詳細輸出在 detail 時才讀設計文件

`ListChangeJson` 加欄位 `open_questions: Option<usize>`，序列化成 `openQuestions`，沒有值時省略。欄位放在 `ready_at` 之後、`worktree` 之前；輸出的鍵照字母排序，所以欄位的位置不影響輸出。

只在 `detail` 為真而且 metadata 讀得出來時，才讀設計文件並呼叫 `open_question_count`。這和 `whyExcerpt` 的出現條件相同。不帶 `--detail` 的清單不讀設計文件，輸出逐位元不變。

detail 已經有一次批次預讀（兩張關卡工單）。把每個變更的設計文件加進同一批，所以按呼叫計價的儲存不會因為這個鍵多出每個變更一次的讀取。

考慮過的做法：不帶 `--detail` 也回這個鍵。三支技能用這份清單查名稱，每次都多讀全部變更的設計文件不值得。不採用。

### show 的問題數在輸出層從設計全文算出

crates/adapters/speclink-verbs/src/render/query.rs 的 show JSON 已經在同一處從提案文字算 `whyExcerpt`。在那裡加：metadata 讀得出來，而且 `design` 有內容時，呼叫 `open_question_count`，有值就寫 `openQuestions`。

本機的 show、連到遠端的 show、宿主的 `dispatch` 與已封存變更的 show 都經過這一支輸出函式，所以一處實作就涵蓋四條路徑。連到遠端的 CLI 本來就讀了設計文件，不用多發請求，也不必等 Server 升級。單一變更的協定回應不加欄位。

### 變更清單的回應在既有的批次讀取裡帶設計文件

協定的 `ChangeSummary`（crates/protocol/speclink-protocol/src/query.rs）加 `open_questions: Option<usize>`：`#[serde(default, skip_serializing_if = "Option::is_none")]`，型別的 `rename_all = "camelCase"` 讓它成為 `openQuestions`。舊回應沒有這個鍵時解析成缺席；舊 client 忽略多出的鍵。

HTTP 入口的變更清單路由（crates/host/speclink-host/src/http/routes.rs）現在用 `documents::change_extras` 一次讀齊 metadata、兩張工單與提案。讓那一次讀取多帶每個變更的設計文件鍵，`wire::change_summary` 用它呼叫 `open_question_count`。`change_extras` 的簽名怎麼改由實作決定，兩個條件不能破：清單路由對儲存的讀取呼叫次數不變；單一變更的路由不多讀設計文件。metadata 讀不出來的變更本來就沒有 extras，所以欄位自然缺席。

連到遠端的 CLI 在 `to_list_change_json`（crates/adapters/speclink-cli/src/verbs/query.rs）把欄位帶回 `ListChangeJson`，條件和其他詳細鍵相同：帶 `--detail` 而且 Server 沒有回報 metadata 損壞。之後走同一條輸出路徑，所以和本機的輸出同形。

Desktop 的 Tauri 殼（apps/desktop/src-tauri/src/remote.rs）與它的測試只補新欄位的字面值，不把它帶進畫面的資料。

### 範本與說明的文字是內建 schema 資產的固定文字

設計範本（crates/engine/speclink-core/assets/schema/spec-driven/design.template.md，兩個內建產出流程共用）在結尾加：

```markdown
## Open Questions

<!-- One "- " list item per question that is still open. When no question is open, write one sentence, not a list item. -->
```

兩份內建 schema 的 YAML（spec-driven 與 no-spec-change 各一份）的 proposal instruction 與 design instruction，在段落清單之後各加同一行：

```text
Keep each "##" section heading in English, exactly as given: do not translate it. Write the content under the heading in the artifact language.
```

這句話寫在 YAML 的 instruction 裡，不由引擎在執行期附加。specs 的語言規則由引擎附加，是因為它要代入規格語言；這一句沒有要代入的值，寫在資產裡就能維持「instruction 單一來源」與「fork 的輸出和正典逐位元組相同」。design instruction 既有的「**Open Questions**: Outstanding decisions or unknowns to resolve」那一行保留。

考慮過的做法：

- 引擎認各語言翻譯過的標題：要維護翻譯表，而明寫規則之後不需要。不採用。
- 用固定的英文字 `None` 當「沒有問題」的標記：繁體中文的專案會寫「無」，結構判定不需要這個標記。不採用。
- tasks 與 specs 的 instruction 也加這一句：任務文件的二級標題是自由命名的分組，不能要求英文；specs 已經有自己的規則。不採用。

### 文件只補兩處

- 動詞參考文件（docs/verb-contract.md 與 docs/verb-contract.zh-TW.md）：`list --json --detail` 的欄位表加一列 `openQuestions`，範例 JSON 加這個鍵，`show` 一節加一句，舊版 Server 的那一條列出這個鍵。
- SDK 文件（docs/sdk-node.md 與 docs/sdk-node.zh-TW.md）：「Record the last write in your `commit` function」那一項之後加一項，說明要回答「誰在什麼時候改了哪份文件、改了什麼」時在同一個提交函式、同一次交易裡存每一版的內容、`actor`、`command` 與時間；引擎不提供文件的歷史，也不回報規格差異被誰改過。

兩份文件的中英兩版要同批改，因為有中英對照的檢查。

## Implementation Contract

- **Behavior**：`speclink instructions design` 的範本以 `## Open Questions` 與一行註解結尾；proposal 與 design 的 instruction 多一句「二級標題照原樣用英文寫」。`speclink show <變更> --json` 與 `speclink list --json --detail` 在設計文件有 `## Open Questions` 段落時多一個整數鍵 `openQuestions`。其餘輸出（不帶 `--detail` 的清單、人眼輸出、正式規格的 show、specs 與 tasks 的 instruction）逐位元不變。
- **Interface / data shape**：
  - 引擎：`speclink_core::listing::open_question_count(&str) -> Option<usize>`；`ListChangeJson` 多 `open_questions: Option<usize>`（JSON 鍵 `openQuestions`）。
  - 協定：`ChangeSummary` 多 `openQuestions`（選填、非負整數、沒有值時省略）。單一變更的回應不變。
  - 沒有新的子指令、旗標、設定欄位、metadata 鍵、引擎命令或 HTTP 路由。
  - 例：add-demo 的設計有兩個清單項目時，清單那一筆含 `"openQuestions": 2`；這一段只寫「無。」時是 `"openQuestions": 0`；沒有設計文件的 add-other 沒有這個鍵。
- **Failure modes**：這個變更不新增任何錯誤。找不到變更、離線、認證失效的訊息與 exit code 不變。設計文件讀不到（不存在，或儲存回報沒有這份文件）等同沒有設計文件：鍵不出現，指令不失敗。metadata 讀不出來：鍵不出現。舊版 Server 不送欄位：清單的鍵不出現，指令不失敗。這些都是刻意安靜的，不印警告。
- **Acceptance criteria**：
  - `open_question_count` 的單元測試涵蓋規格差異 verb-contract「依結構計數」那張表的九列，加上「沒有段落」「只算第一個段落」「標題不是英文」三種。
  - 清單的單元測試：detail 時有值、不帶 detail 時鍵不出現、metadata 損壞時鍵不出現、不帶 detail 的輸出和加入之前逐位元相同。
  - show 的輸出測試：進行中的變更、已封存的變更、正式規格（沒有鍵）。
  - 協定的序列化測試：有值、沒有值、舊回應三種。
  - `cargo test -p speclink-cli --test it remote_verb_parity` 通過，而且其中有一個本機與遠端的清單與 show 都帶 `openQuestions` 的對照。
  - `cargo test -p speclink-host` 的 HTTP 入口測試確認清單回應帶值，而且對儲存的讀取呼叫次數不變。
  - Node 的測試（crates/adapters/speclink-node/__test__/host.spec.ts）確認 `dispatch` 的清單與 show 帶 `openQuestions`。
  - `cargo test -p speclink-core` 通過，含內建 schema 的範本與 instruction 的斷言，以及 `render_golden::` 的回歸對照（刻意變動的部分同批更新）。
  - `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（文件的中英對照）。
- **Scope boundaries**：
  - 範圍內：設計範本、兩份內建 schema 的四段 instruction、引擎的計數函式、清單的詳細輸出、show 的 JSON 輸出、ChangeSummary 的一個欄位、HTTP 入口的清單路由、連到遠端的 CLI 的轉換、四份文件、上面列的測試。
  - 範圍外：技能檔、分析器、封存、Desktop 的畫面與前端型別、單一變更的協定回應、儲存契約、既有的設計文件與示範專案的設計文件、手冊（封存之後照手冊的流程重生）。

## Risks / Trade-offs

- [回歸對照] `show --json` 的 golden 與 CLI 測試、`instructions` 的輸出對照、`schema fork` 的對照會因為刻意的變更而紅 → 逐一確認紅的原因是新的鍵、新的範本段落或新的那一句，再同批更新；其他差異都是 bug。不帶 `--detail` 的清單與人眼輸出要有「逐位元不變」的斷言。
- [跨平台] 設計文件在 Windows 上是 CRLF 換行 → 計數函式用逐行切分並去掉行尾空白來比對標題，測試加一個 CRLF 的案例；清單項目的判定只看行首，不受行尾影響。
- [寫成清單項目的「無」算 1 題] 本 repo 的歷史裡有 9 份這樣寫 → 範本的註解引導新的文件用一句話；文件寫明這個規則；宿主若另外排除這種寫法，兩邊的數字會差在這裡，SDK 的使用者從動詞參考文件看得到。這是接受的代價。
- [模型不照範本寫] 舊的 agent 或自訂的產出流程不會帶這一段 → 鍵不出現，讀的人看得出是「沒寫」而不是「0 題」。
- [清單多讀一份文件] `list --json --detail` 與 HTTP 的變更清單每個變更多讀一份設計文件 → 兩處都併進既有的批次讀取，不會每個變更多一次呼叫。HTTP 的變更清單對儲存的呼叫次數不變；`list --json --detail` 在有開著的工單時呼叫次數不變，沒有任何開著的工單、但有設計文件時多一次批次讀取（原本這種情況不需要批次讀取）。多出的是傳輸量，設計文件通常是幾 KB。
- [ChangeSummary 的字面值散在多處] host 的測試、Desktop 的 Tauri 殼與它的測試都手寫這個型別 → 編譯會指出每一處，任務清單列出已知的五個檔。
- [示範專案的設計文件沒有這一段] `speclink init --demo` 產生的設計文件不會有 `openQuestions` → 不回改，和「既有的設計文件不回改」一致。

## Open Questions

無。範本的註解與那一句指引的確切文字、鍵名、判定規則與出現條件都已在討論 embedded-host-needs-13 與本文件定案。
