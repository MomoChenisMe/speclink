## Context

正式規格的清單由 speclink-core 的 `listing::specs_json_items` 產生，每一筆只有 `id` 與 `path`。三個出口都用它：CLI 與宿主套件執行 `list` 命令，Server 的 `GET /specs` 也執行同一個命令再轉成線上的 `SpecSummary`。

Desktop 本機另外在 speclink-desktop-core 的 `list_specs_at` 把每一份規格全文讀回來，自己算需求數、Purpose 摘要、佔位標記與溯源變更數。Desktop 遠端只拿到 `SpecSummary`，沒有這些資料。內嵌引擎的宿主經 `dispatch` 執行動詞，處境與 Desktop 遠端相同。

`Command::List` 已經有 `specs` 與 `detail` 兩個欄位，只是 speclink-verbs 的參數定義讓兩者互斥。

封存在每一條新增或修改的需求後寫下 `@trace` 區塊（`source:` 與 `updated:`）。`updated` 有兩種寫法：舊的只有日期，新的是完整時間。Desktop 的規格詳情頁（`packages/ui` 的 `traceSpan`）已經用它算「最近更新」。

來源：討論 `embedded-host-needs-11` 的 cut 1。

## Goals / Non-Goals

**Goals:**

- `list --specs --json --detail` 每一筆帶 `purposeExcerpt`、`requirementCount`、`lastChange`、`lastChangeDate`，三種執行方式的值相同。
- 規則只有一份，在 speclink-core；Desktop 本機改成呼叫它。
- Desktop 遠端的規格列有 Purpose 摘要與需求數。
- 不帶 `--detail` 的輸出逐位元不變。

**Non-Goals:**

- 變更次數的鍵：讀取端的畫面沒有這一欄，`@trace` 也只數得出現存需求的來源。
- 用封存記錄倒查「上次修改」：要列出全部已封存的變更，沒有封存記錄的範圍沒有值。
- 匯入包帶各文件的修改時間：要改匯入包的格式、提交的契約與每一個儲存的實作。
- 引擎輸出 `purposeTbd` 或 `traceCount`：Desktop 自己算得出來，宿主沒有要。
- Desktop 規格清單的「上次修改」改用 `lastChangeDate`：討論裡列為延後，這個變更不動 Desktop 的排序與相對時間。
- `show <能力> --item-type spec --json` 加同一組摘要。
- Purpose 整段合成一行：會有兩套摘要規則。

## Decisions

### 摘要規則放在 speclink-core 的 listing 模組

在 `crates/engine/speclink-core/src/lifecycle/listing.rs` 加一個純函式 `spec_detail(text: &str) -> SpecDetail`，一次算出四個值。它只吃文字，不碰儲存，也不含 ANSI。`SpecDetail` 自己帶序列化規則（鍵名與「沒有值就不輸出」），`specs_json_items` 直接序列化它，不逐鍵手寫。

- `requirement_count` 與 `purpose_excerpt` 是 Desktop 現有兩個函式的規則原樣搬過來：需求數是去掉前後空白後以 `### Requirement:` 開頭的行數；Purpose 摘要是 `## Purpose` 段第一個非空行（去掉前後空白）。
- 考慮過改用和 `why_excerpt` 相同的規則（略過 `#` 開頭的行與 HTML 註解）。沒有採用：desktop-app 的正式規格寫的是「首個非空行」，改規則會讓 Desktop 本機的值在邊角情況改變，而正式規格的 Purpose 段實際上沒有這些內容。
- 考慮過沿用 `model::purpose_content` 取第一行。沒有採用：它在 Purpose 段是空的時候回傳「沒有」，行為相同，但多組一次整段的字串；直接搬 Desktop 的函式最少改動。

### 最後一個變更取自全文的 @trace 區塊

`spec_detail` 掃過全文的 `<!-- @trace` 區塊（到含 `-->` 的行為止），讀區塊裡的 `source:` 與 `updated:`。區塊的走訪是同一個模組的私有函式 `trace_blocks`。只收兩者都有、且 `updated` 以 `YYYY-MM-DD` 開頭的區塊。比較規則與 `packages/ui` 的 `compareUpdated` 相同：先比前 10 個字元，同一天再比整個字串；仍相同時保留先出現的。輸出的日期是 `updated` 的前 10 個字元，不做時區換算。

- 掃全文而不是逐條需求（`trace::requirement_sources` 的做法），因為不需要知道區塊屬於哪一條需求，而且與 Desktop 的溯源變更數（全文去重）同一個範圍。
- 不檢查日期是否真實存在（例如 2 月 30 日），只檢查形狀：四位數字、連字號、兩位數字、連字號、兩位數字。

### list 命令不加欄位，只解除旗標互斥

`Command::List` 既有的 `specs` 與 `detail` 已經夠用。改動有兩處：

- speclink-verbs 的 `ListArgs`：`--detail` 拿掉對 `--specs` 的互斥；對 `--archived` 的互斥與「要和 `--json` 一起用」不變。
- speclink-core 的 `run_list`：把 `detail` 傳給 `specs_json_items(store, detail)`。`detail` 為假時輸出與現在相同；為真時每一筆多四個鍵（沒有值的不放）。

`ListOutcome::Sections` 的 `specs` 仍然是不透明的 JSON 值，所以命令的描述、對照表與手寫 `Command::List` 的地方都不用改。鍵的順序由 `serde_json` 決定（字母順序）。

### 規格全文以一次批次讀取取得

`Store::prefetch` 的提示 `DocRef` 加一個種類 `CanonicalSpec { capability }`。`specs_json_items` 在 `detail` 為真時，先把全部能力的這個提示交給 `prefetch` 一次，再逐份呼叫 `read_canonical_spec`。

- 本機的儲存（speclink-fs）不覆寫 `prefetch`，行為不變。
- 宿主套件的 `PortView::prefetch` 把新種類對應到正式規格文件的鍵，併進同一次批次讀取；之後的 `read_canonical_spec` 由記憶體回答。
- 不這樣做的話，經儲存接口時每一份規格各讀一次，130 份就是 130 次呼叫。

### 線上的 SpecSummary 加選填欄位，GET /specs 一律帶上

`crates/protocol/speclink-protocol/src/query.rs` 的 `SpecSummary` 在 JSON 上加四個選填的鍵，沒有值的鍵不序列化。Rust 型別是 `purpose_excerpt: Option<String>`、`requirement_count: Option<u64>`，以及一個攤平的選填值 `last_change: Option<SpecLastChange>`：它序列化成 `lastChange` 與 `lastChangeDate` 兩個鍵，所以這兩個鍵在型別上就是同時有或同時沒有；回應只帶其中一個時，兩個都當成沒有。舊的回應照樣讀得進來；舊的讀取端忽略多出來的欄位（這個型別沒有拒絕不認得的欄位）。

`GET /specs` 的路由改成以 `detail: true` 執行 `list` 命令，再照舊反序列化成 `SpecSummary`。

- 考慮過加查詢參數（例如 `?detail=1`）。沒有採用：變更清單的回應本來就一律帶詳細欄位，再多一種形狀只會讓兩個讀取端各走一條路；重複讀取由既有的輪詢處理：讀取端拿回應的 ETag 問 `GET /sync-state`，範圍沒有變動時回 304、不讀任何文件。`GET /specs` 本身不看 `If-None-Match`，這個變更不改這一點。
- 執行前掛鉤收到的參數 `detail` 因此從 false 變成 true。這是刻意的，寫進 server-verb-api 的 delta。

連到遠端的 CLI（`crates/adapters/speclink-cli/src/verbs/query.rs` 的遠端分支）：帶 `--detail` 時把回應原樣交給共用的渲染；不帶時以 `SpecSummary::without_detail` 清掉詳細欄位（清除的寫法放在型別旁邊），輸出才會與本機逐位元相同。不對每一份規格另外發請求。

### Desktop 本機呼叫 core 的規則，遠端補上佔位標記

- 本機：`list_specs_at` 繼續以 `detail` 為假呼叫 `specs_json_items`，再用 `listing::spec_detail` 取需求數與 Purpose 摘要；自己的 `requirement_count` 與 `purpose_excerpt` 兩個函式刪掉。`traceCount`、`modifiedAt` 與 `purposeTbd` 的算法不變。清單項的鍵與值都不變，也不多出 `lastChange`。
- 佔位標記的判斷抽成 speclink-desktop-core 的一個小函式（Purpose 摘要以 `PURPOSE_TBD_PREFIX` 開頭），本機與遠端共用。
- 遠端：`apps/desktop/src-tauri/src/remote.rs` 的 `list_specs` 把回應轉成清單項時，在回應有 `purposeExcerpt` 或 `requirementCount` 的項目上呼叫那個函式補 `purposeTbd`。回應兩者都沒有（舊版 Server）時不補，清單項只有名稱。
- 前端（`packages/ui` 的 `SpecList`）不用改：它已經讀 `purposeExcerpt`、`requirementCount` 與 `purposeTbd`。沿用既有的 `ListRow`、`ListCard` 元件，不新增元件。

### 動詞參考文件同步兩種語言

`docs/verb-contract.md` 與 `docs/verb-contract.zh-TW.md` 的 `list` 一節：拿掉「`--detail` 不能和 `--specs` 一起用」，加一小段說明四個鍵、來源、不出現的條件、`@trace` 的限制（只刪除需求的變更不會被算到）與一筆例子。

## Implementation Contract

**行為**

- `speclink list --specs --json --detail` 成功（exit code 0），stdout 是 `{ "specs": [ … ] }`，每一筆有 `id`、`path`、`requirementCount`，以及有值才出現的 `purposeExcerpt`、`lastChange`、`lastChangeDate`。
- `speclink list --specs --changes --json --detail` 同時有兩個區段，兩個都是詳細輸出。
- `speclink list --specs --json` 與 `speclink list --specs` 逐位元不變。
- `GET /specs` 的每一筆帶同樣的欄位。
- Desktop 遠端專案的規格列顯示 Purpose 摘要與需求數；佔位文字顯示成「Purpose 待補」。

**介面與資料形狀**

- 一筆的例子：`{"id":"auth","lastChange":"add-sso","lastChangeDate":"2026-11-20","path":"specs/auth","purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":2}`。
- core：`listing::spec_detail(text)`；`listing::specs_json_items(store, detail)`；`DocRef::CanonicalSpec { capability }`。
- 線上：`SpecSummary` 的四個選填欄位，JSON 鍵是 camelCase。

**失敗與退路**

- 規格文件讀不到：`requirementCount` 是 0，其他三個鍵不出現，清單照常輸出。
- 沒有 `@trace`、或沒有一段同時有 `source` 與形狀正確的 `updated`：`lastChange` 與 `lastChangeDate` 都不出現。
- 連到舊版 Server：四個鍵都不出現，指令成功。
- `--detail` 不帶 `--json`、`--detail` 與 `--archived` 並用：照舊是用法錯誤（宿主套件與 Node SDK 是 `invalid_argv`）。
- 離線、認證失效：與不帶 `--detail` 的 `list --specs --json` 相同。

**驗收**

- speclink-core 的單元測試涵蓋 verb-contract delta 兩張表的每一列（各種內文對應的鍵、取最新一段的規則）。
- speclink-verbs 的參數測試：`--specs --json --detail` 被接受；另外兩種用法錯誤仍被拒絕。
- `crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs`：本機與連到遠端的輸出相同；不帶 `--detail` 的輸出只有 `id` 與 `path`；連到只回 `id` 與 `path` 的 Server 時成功。
- speclink-host 的測試：`GET /specs` 帶欄位、掛鉤收到 `detail: true`、經儲存接口時讀取只有一次批次。
- Node SDK 的測試：`dispatch(['list','--specs','--json','--detail'])` 回傳清單，不再是 `invalid_argv`。
- speclink-desktop-core 與 src-tauri 的測試：本機清單項的鍵集合與值不變；遠端清單項帶 `purposeTbd`。

**範圍**

- 範圍內：上面列的動詞輸出、線上欄位、`GET /specs`、Desktop 本機改用共用規則、Desktop 遠端的清單項、兩份動詞參考文件。
- 範圍外：Desktop 的畫面元件、規格清單的排序與相對時間、已封存變更的清單（下一個變更 `archived-list-why-excerpt`）、SDK 文件的建立者對應說明（同上）、手冊頁的重生。

## Risks / Trade-offs

- [釘住舊行為的測試會紅] → 三個地方釘著「`--detail` 與 `--specs` 並用被拒絕」：speclink-verbs 的參數測試、CLI 的 `remote_verb_parity.rs`、Node SDK 的 `host.spec.ts`。任務裡逐一改寫成新行為，另外兩種用法錯誤的斷言保留。
- [`GET /specs` 每次都讀全部規格全文] → 以一次批次讀取完成。量測（2026-11-28，debug 版 CLI，本 repo 92 份規格，各三次）：`list --specs --json` 是 27.7、24.1、24.0 ms；`list --specs --json --detail` 是 34.2、35.3、34.6 ms（輸出 12.6 KB 對 43.0 KB）。經儲存接口讀三份規格（speclink-host 的 `port_cost.rs`）：帶 `--detail` 是 1 次列出、1 次讀取（一次含 3 個鍵）；不帶是 1 次列出、0 次讀取。重複請求由既有的輪詢處理（拿回應的 ETag 問 `GET /sync-state`，沒變就回 304）。
- [經儲存接口的讀取次數測試] → `crates/host/speclink-host/tests/port_cost.rs` 與 `port_view.rs` 測試區塊的對照表釘著每個儲存方法的呼叫；新增 `DocRef` 種類後要補一列檢查。
- [只刪除需求的變更不會成為 `lastChange`] → 已在討論中接受；文件寫明這個限制。
- [`updated` 的時區] → 日期取字面的前 10 個字元，不換算。同一天內兩段不同時區的時間以字串比較決定先後，結果只影響同一天內選哪一個變更名稱。
- [跨平台] → 規則只處理文字行；`str::lines` 同時接受 LF 與 CRLF，沒有路徑處理。Windows、macOS、Linux 的行為相同。
- [回歸對照] → 不帶 `--detail` 的輸出由既有的 golden 與 CLI 測試守住；這個變更不改任何 golden。技能原稿不動，`ASSET_VERSION` 不變。
- [舊版 Desktop 連到新版 Server] → 多出來的欄位會被忽略或原樣帶到前端；前端已經會讀 `purposeExcerpt` 與 `requirementCount`，所以舊版 Desktop 的遠端規格列也會出現摘要，但沒有 `purposeTbd`，佔位文字會原樣顯示。接受：佔位文字只存在於封存守門之前建立的舊規格。

## Audit

對 `spec_detail` 的文字解析與 `--specs --json --detail` 的參數組合套用 sharp-edges 稽核清單（任務 5.2）。每一項的結論：

- **超長的行**：不修。`purposeExcerpt` 不截斷是規格的要求，輸出的大小上限就是規格文件本身。單行 200,000 個字元的測試通過（`spec_detail_does_not_cut_a_very_long_line_and_reads_a_very_large_text`）。本 repo 最長的一行是 1,967 個字元。
- **巨大的規格文件**：不修。解析只掃一遍、只借用原文的切片，除了摘要與結果的字串不另外配置；50,000 條需求的測試通過。本 repo 最大的規格是 362 KB。
- **區塊內重複的 `source:` 或 `updated:`**：已修。規則定為「取第一個有值的行，沒有值的行不算欄位」，與 `packages/ui` 的解析相同。原本的實作讓空的 `source:` 佔住位置，整段因此不被計入；補了測試 `spec_detail_takes_the_first_field_line_with_a_value_in_a_block`。本 repo 的 882 段 `@trace` 沒有重複的欄位。
- **沒有關閉的區塊**：不修。沒有 `-->` 的區塊不計入；它會一路延伸到下一個含 `-->` 的行，這時保留它自己先寫下的欄位。同一個測試涵蓋。
- **位元組切片落在多位元組字元中間**：不修。只有前 10 個位元組通過「數字與連字號」的形狀檢查之後才切片，通過檢查的 10 個位元組一定是 ASCII。全形數字、中文日期等 8 種值的測試通過（`spec_detail_refuses_an_updated_value_whose_first_ten_characters_are_not_a_date`）。
- **`--changes` 同時給**：不修。兩個區段各自是詳細輸出，`specs` 與單獨給 `--specs` 時相同（`list_specs_detail_with_changes_gives_both_sections_their_detail`）。
- **`--sort` 的值**：不修。`--sort` 只排 `changes`；`specs` 一律依名稱，任何值（含不認得的值）都不改變 `specs`。同一個測試涵蓋。
- **值來自規格內文**：不修，記下限制。`lastChange` 是 `source:` 那一行的字面值，不保證是存在的變更名稱；讀取端應該把它當成顯示用的文字，不要拿去組路徑。JSON 由 serde 輸出，沒有注入的問題。
- **欄位與 `-->` 寫在同一行**：已修（品質關卡第 1 輪）。`source: add-a -->` 原本讓 `lastChange` 變成 `add-a -->`；現在欄位的值只取 `-->` 之前的文字（`a_field_on_the_line_that_closes_the_block_has_no_comment_end_in_its_value`）。
- **型別**：來源變更與日期合成一個值（引擎與線上各有一個 `SpecLastChange`），所以兩個鍵不會只出現一個，也不會對調。`specs_json_items` 的 `detail` 是布林參數，寫法與既有的 `changes_json_detail` 相同；false 時不讀任何規格全文。
- **圍欄內的 `<!-- @trace`**：不修，記下差異。`spec_detail` 不分辨 code fence，與 Desktop 的溯源變更數是同一個範圍；規格詳情頁（`packages/ui` 的 `specSections`）會略過圍欄內的區塊，所以遇到這種內容時兩邊的「最近更新」可能不同。本 repo 的 92 份規格沒有這種內容。

## Migration Plan

沒有資料遷移。欄位都是選填、只增不改；回復時還原這個變更的 commit 即可，沒有寫入任何文件。
