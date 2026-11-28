## Context

**刀的判斷。** `speclink-core` 的 `lifecycle/discuss/cuts.rs` 解析結論 Decision 欄位裡的刀（`parse_cuts`），`Cut::unpromoted` 列出粗體內不在 `promoted_to` 的名稱。`speclink plan`、Server 的討論詳情（`GET /discussions/{slug}` 的 `cuts`）與 Speclink Desktop 的刀卡都讀這一份結果，前端不另做判定。沒有任何記錄說明「這個變更屬於哪一刀」，所以提案時改了名稱或把一刀拆開之後，那一刀一直被列為尚未轉出。

**重新下結論的副作用。** `lifecycle/discuss.rs` 的 `conclude` 寫入結論後一律執行 `stamp_restale`：這份討論 `promoted_to` 裡每一個進行中的變更，metadata 的 `restale_from` 都累加這個 slug。它不比對新舊結論的內容。只改粗體名稱也會標記全部進行中的變更，之後要逐一 `discuss seal`。

**討論的寫入。** 討論記錄的寫入經儲存介面（`Store` trait）的 `read_live_discussion`、`archived_discussion_exists`、`write_live_discussion`。四個實作（本機檔案、儲存接口上的視圖、worktree 覆蓋層、測試用的記憶體版）都已經有這三個方法；儲存接口上的視圖把寫入收進這次命令的一次提交，沒有寫入也沒有事件的命令不提交。

**新增引擎命令要補的對照。** 每個引擎命令在 `speclink-host` 的 `http/coverage.rs` 要有線上的歸屬、在 `read_only.rs` 要歸為讀取類或寫入類，在 `speclink-core` 的 `command/describe.rs` 要有穩定名稱，在 `command/typed.rs` 要有結果型別的轉換；這些對照都沒有萬用分支。事件在 `speclink-host` 的 `commit.rs` 歸類，在 `speclink-server` 的 `src/api/events.rs` 有事件表。

**技能的原稿。** `assets/skills/propose.md` 在 `--from-discussion` 建立變更那一步只教最後一刀的 `--last`。`assets/skills/discuss.md` 與 `assets/skills/improve.md` 的結論範本各有一行 ``**cut N `change-name`**``，沒有說粗體可以寫多個名稱。原稿改動要連動內嵌資產的版本號（`workspace/init.rs` 的 `ASSET_VERSION`，目前 v1.61.0）、渲染 golden 與資產鎖定檔。

## Goals / Non-Goals

**Goals:**

- 一刀實際轉出的變更名稱和結論不同時，有一個動詞把那一刀的名單改對，不用重新下結論，不把任何變更標成待重新反映。
- 動詞在本機、遠端與內嵌宿主三種形態都可用，結果相同。
- propose 技能在名稱對不上時帶著 agent 做完對應；discuss 與 improve 技能說明粗體可以寫多個名稱。
- 舊記錄用同一個動詞補救。

**Non-Goals:**

- 不改判斷規則：刀有沒有轉出仍然只看粗體內的名稱在不在 `promoted_to`。`plan` 的 `unpromotedCuts` 與討論詳情的 `cuts` 欄位不變。
- 不加「變更屬於哪一刀」的另一份記錄（frontmatter 對照表、變更 metadata 的欄位）。否決理由：三條轉出路徑都要加旗標、協定要加欄位、Desktop 刀卡要顯示兩組名稱，兩份資料還會互相矛盾。
- 不在 `new change`、`discuss promote`、`discuss seal` 加指明刀的旗標。否決理由：加名稱容易，取代舊名稱還要第二個旗標，三條路徑都要改。
- 不改 `discuss conclude` 的標記規則，不加不標記的旗標。否決理由：決定真的變了時 agent 也會帶上旗標，進行中的變更就靜靜過期。
- `plan` 與看板不加新提示（例如列出不在任何粗體內的已轉出名稱）。引擎分不出一刀被拆開和多出來的變更。
- 不做修復專用的動詞；補救和日常用的是同一個動作。
- 不改 Speclink Desktop 的畫面；它沒有改寫刀名單的操作。刀卡照舊讀引擎的結果，名單改對之後自然顯示實際的變更。
- 不改寫刀的範圍句、編號或結論的其他內容；那是決定的內容，要改就重新下結論。
- 不檢查名單內的名稱是否對應到存在的變更；可以先宣告再建立。

## Decisions

### D1 新的引擎命令 DiscussSetCut

落點是 `speclink-core`（領域演算法，不含 ANSI、不直接碰檔案系統）。

- `Command::DiscussSetCut { slug, cut, changes }`，穩定名稱 `discuss-set-cut`。掛鉤看到的參數是 `slug`、`cut`、`changes` 三項，沒有內文。歸為寫入類。
- 結果 `DiscussSetCutOutcome { slug, cut, changes, previous_changes, unpromoted, changed }`。`cut` 是結論裡那一刀編號的原文，不是呼叫端給的寫法。
- 事件 `DomainEvent::DiscussionCutSet { slug, cut, occurred_at }`，名稱 `discussion-cut-set`，內容 `{ slug, cut }`。只有 `changed` 為真時發布（比照 `discuss conclude` 用條件決定要不要發封存事件的寫法）。
- 執行函式 `discuss::set_cut(store, slug, cut, changes)` 放在 `lifecycle/discuss.rs`，步驟依序是：
  1. 檢查 slug 是單一名稱、每個名稱通過 `new change` 的名稱檢查（沿用 `lifecycle/newcmd.rs` 的同一個判定，不另寫一份）；名單去重（保留第一次出現）。
  2. 讀進行中的記錄；讀不到時依 `archived_discussion_exists` 分成「已封存」與「不存在」兩種拒絕。
  3. 解析結論的刀，找出編號相符的那一把（D2）。
  4. 名單與粗體內現有名稱完全相同時直接回傳 `changed: false`，不寫入。
  5. 改寫那一行（D2），以 `write_live_discussion` 寫回整份記錄。這是唯一的一筆寫入，所以沒有半套狀態：寫入失敗時記錄維持原樣。
  6. `unpromoted` 以新名單對照同一次讀到的 `promoted_to` 算出（呼叫既有的 `Cut::unpromoted`）。
- 這個命令不呼叫 `stamp_restale`，不寫任何變更的 metadata，不動 frontmatter。

不需要新增 `Store` 的方法：讀寫都用既有的三個方法，四個實作不用改。

替代方案：在 `conclude` 裡比對新舊結論，只有名稱不同時不標記。否決：要重送整份結論（容易不小心改到其他文字），還要顧慮 `--hold` 的重述；討論 discussion-backlog-spinoff 也否決過選擇性標記。

### D2 粗體改寫是 cuts.rs 的純函式，以解析器回報的列點原文定位

改寫放在 `lifecycle/discuss/cuts.rs`，是不做 I/O 的純函式，和 `parse_cuts` 共用同一套刀的判定，不平行實作第二套解析。

- 編號比對：呼叫端的 `<cut>` 與每把刀的 `id` 各自去掉全部空白、英文字母轉成小寫之後比較。相符的刀不是剛好一把就拒絕（沒有：找不到；兩把以上：編號重複）。
- 定位：用解析器回報的列點原文（`Cut::line`）在記錄的 Conclusion 區段原文裡找出那一行（行首為 `- `、去掉 `- ` 與頭尾空白後等於 `line`）。原文裡剛好一行相符才改寫；有兩行以上相符（例如同一行被抄進 HTML 註解、圍欄或 Rationale 之後）時拒絕，分類與編號重複相同，訊息指出那一行出現不只一次；一行都不相符（刀寫在 `**Decision**:` 標籤行上，或行內夾了 HTML 註解），或改寫後再解析不回同一把刀時也拒絕，訊息指出那一行無法原地改寫。這樣改寫的對象一定是解析器認定的那一把刀，圍欄內、巢狀列點、Decision 欄位以外的行都不會被改到。
- 粗體的新內容：取第一對 `**` 之間的文字；移除每一個不含空白、內容不是空的反引號片段（這正是解析器認定為變更名稱的片段）；把移除後留下的連續空白壓成一個、去掉尾端空白；再接上一個空白與新名單（每個名稱一對反引號、彼此一個空白）。含空白的反引號片段（例如指令）留在原位。
- 名稱之間的標點：兩個被移除的片段之間的文字不含任何文字或數字字元（`char::is_alphanumeric` 都不成立，例如 `、` 或 `, `）時，先試著把這段文字一併移除；移除後再解析，那一刀的 `id`、`title`、`note` 都和執行前相同才採用，否則退回保留這段文字的結果（上一點的做法）。所以下面的不變量在兩種結果下都成立：``**cut 2 `a`、`b`**`` 會得到 ``**cut 2 `x` `y`**``；``**cut 2 `a`, `b`**: 說明`` 的半形逗號原本就是 `title`，所以保留成 ``**cut 2 , `x` `y`**``。成對的括號不處理。替代方案：一律移除標點與變空的括號、讓 `title` 跟著變。否決：Speclink Desktop 刀卡的範圍句會在執行後改變，需求「`title` 與執行前相同」要改成有條件的，規則與測試都變多。
- 那一行粗體以外的部分（行首的 `- `、粗體之後的文字、行尾）原樣保留；記錄其他每一行不經過任何處理，直接沿用原文的位元組，所以換行符號（CRLF 或 LF）不變。
- 不變量（測試的斷言）：改寫後再 `parse_cuts`，刀的數量與順序不變；其他刀的每個欄位不變；被改的那一刀 `id`、`title`、`note` 不變，`names` 等於新名單，`names_in_bold` 為真。

替代方案：改寫時自己再走一次 Decision 欄位的行、算出行號。否決：要複製 `parse_cuts` 的圍欄與欄位邊界規則，兩份會漂移。

### D3 拒絕的分類與代碼

沿用 `discuss::WriteRefusal` 的三種分類，命令層比照 `run_discuss_restore` 把分類轉成各自的代碼（不是其他討論寫入用的一般錯誤），因為這些拒絕是這個動詞契約的一部分：

| 情況 | 分類 | 引擎代碼 | HTTP |
| ---- | ---- | -------- | ---- |
| slug 不是單一名稱、名稱不合格、名單是空的 | Invalid | invalid_argv | 400 invalid_argument |
| 討論不存在 | NotFound | not-found | 404 |
| 結論不存在、結論裡沒有刀、沒有編號相符的刀 | NotFound | not-found | 404 |
| 討論已封存 | Guard | refused | 409 refused |
| 兩把以上編號相符的刀 | Guard | refused | 409 refused |
| 那一刀的列點在結論原文裡出現不只一次 | Guard | refused | 409 refused |
| 那一刀的列點無法原地改寫（不是行首為 `- ` 的一行，或改寫後解析不回同一把刀） | Guard | refused | 409 refused |

訊息的固定部分：已封存時是 `discussion '<slug>' is archived — run` 接上 `speclink discuss restore <slug>` 與 `to change its cuts`（和其他四個已封存訊息同一個句型）；找不到刀時列出結論裡現有的刀編號，以 `, ` 相接；結論裡沒有刀時指出沒有刀。訊息一律英文，不隨 `locale` 改變。

### D4 動詞的解析與輸出落在共用的 speclink-verbs

- `discuss` 新增子動詞 `set-cut <SLUG> <CUT> <CHANGE>...`，旗標 `--json`（與全域的 `--no-color`）。`<CHANGE>` 是一個以上的位置參數，少於一個由解析器回報用法錯誤（比照 `discuss search` 的多個關鍵字）。定義在 `families/discuss.rs`。
- 輸出函式在 `render/discuss.rs`：有寫入時兩行（`✓ Set <cut> of discussion <slug>: <名單>`、`  Was: <原本的名單>`，原本沒有時是 `  Was: (none)`）；沒有寫入時一行（`✓ <cut> of discussion <slug> already lists: <名單>`）。`--json` 用縮排形式（`JsonForm::pretty`），鍵是 `slug`、`cut`、`changes`、`previousChanges`、`unpromoted`、`changed`。
- 本機 CLI、遠端 CLI 與內嵌宿主都把結果交給同一個輸出函式，所以三種形態的人眼輸出逐位元相同。
- Agent 工具的動詞清單由同一份定義產生，自動帶出新動詞；`tool.rs` 的動詞清單測試同批更新。

### D5 線上的端點與遠端的 CLI 分支

- `wire_coverage`：`DiscussSetCut` 對應 `POST /discussions/{slug}/set-cut`。
- 請求與回應型別放在 `speclink-protocol` 的 `command.rs`：`DiscussSetCutRequest { cut: String, changes: Vec<String> }`、`DiscussSetCutResponse { slug, cut, changes, previous_changes, unpromoted, changed }`，以 camelCase 序列化（`previousChanges`）。陣列欄位缺席時讀成空陣列，和既有回應型別的向後相容寫法一致。`changed` 是必填：這個欄位和端點同時出現，沒有「有這個端點、回應卻沒有 `changed`」的 Server；缺席時若讀成 false，CLI 會把已經寫入的結果印成「already lists」。回應沒有 `changed` 時用戶端以非零結束，訊息指出回應無法解析。
- 路由經既有的命令閘道：editor 限定、revision 前置條件、掛鉤、事件都沿用，不另寫權限判斷。`speclink-server` 的寫入路由清單（`tests/it/api/write_guard.rs` 的 `WRITE_ROUTES`）加一列。
- 事件歸類（`speclink-host` 的 `commit.rs`）：`discussion-cut-set` 和其他討論事件同一組（`scope` 是 `discussion`、`resourceId` 是 slug）。Speclink Desktop 收到後重新讀取那份討論，不用改桌面的程式。`speclink-server` 的事件表與 `speclink-host` 的事件涵蓋測試同批補上。
- `speclink-remote` 的用戶端新增 `set_discussion_cut(slug, cut, changes)`；CLI 的遠端分支呼叫它，把回應轉成 D1 的結果後交給 D4 的輸出函式。舊版 Server 回的 404（沒有引擎的 reason）在用戶端轉成「這台 Server 不支援這個動詞」的訊息，比照 `discuss restore`；帶引擎 reason 的 404（討論或刀不存在）照原訊息顯示。slug 是 `.`、`..` 或空字串時由用戶端先擋，訊息和引擎的相同。

### D6 技能原稿改動並前進資產版本

`assets/skills/propose.md`，在 `--from-discussion` 建立變更那一步、「Is this the last cut」那一段之前加一段名稱對照：

- 讀結論 Decision 各刀粗體內的名稱，和要建立的變更名稱比對。
- 三種情況的做法（在粗體內；取代或拆開；不屬於任何一刀）與一個 `speclink discuss set-cut` 的指令範例。
- 一句原因（`plan` 與看板只看粗體內的名稱）、一句禁止（不以重新下結論修正，因為會把進行中的變更標成待重新反映）、一句舊記錄的補救（先前已經以其他名稱轉出的刀用同一個動詞改對）。
- 結論沒有分刀時不比對。

`assets/skills/discuss.md`：「Conclusion bullets over prose」那一段補一句粗體可以寫多個名稱與例子；「Staged cuts」那一段補上名稱對不上時執行 `discuss set-cut`、不重新下結論。

`assets/skills/improve.md`：結論範本的說明補同一句粗體可以寫多個名稱。

連動的衍生物照既有的紀律一次做完：`ASSET_VERSION` 由 v1.61.0 前進到 v1.62.0；先 `cargo build -p speclink-cli` 再重新產生渲染 golden 與 `assets.lock`；用新建的 binary 執行 `speclink update` 重新產生本 repo 已安裝的技能檔。原稿的改動要通過既有的守門：技能不得直接讀寫規格資料夾（`skill_verbization`）、強調字的數量上限（`skill_authoring`）。新增的文字不放在「規格在不在這個 checkout」的條件區塊裡。

### D7 使用者文件

- 動詞契約文件（docs/verb-contract.md 與 docs/verb-contract.zh-TW.md）：動詞一節新增 `speclink discuss set-cut`（參數、兩種輸出、`--json` 的六個鍵、拒絕的情況）；端點表新增 `POST /discussions/{slug}/set-cut`；事件對照表的討論那一列加入 `discussion-cut-set`；`cuts` 欄位的說明處加一句指向這個動詞。
- 流程文件（docs/workflow.md 與 docs/workflow.zh-TW.md）：在討論封存錯了那一條附近新增一條——一刀拆成不同名稱的變更之後仍被列為尚未轉出時，執行 `speclink discuss set-cut`；說明舊記錄也這樣處理，以及不要為了改名稱重新下結論。

## Implementation Contract

**行為**

- `speclink discuss set-cut <slug> <cut> <change>...` 把結論裡那一刀粗體內的變更名稱換成給定的名單。之後 `speclink plan`、討論詳情與 Desktop 刀卡依新名單判斷這一刀有沒有轉出。
- 記錄只有那一行的粗體改變。frontmatter、Context、Rounds、結論的其他行逐位元不變。任何變更的 metadata 都不變。
- 名單與現有名稱相同時不寫入、不發事件，exit code 0。
- 本機、遠端、內嵌宿主三種形態的人眼輸出逐位元相同。
- propose、discuss、improve 三支技能的文字依 D6 更新，不分規格在不在 checkout。

**介面與資料形狀**

- 引擎命令 `discuss-set-cut`（掛鉤參數 `{ slug, cut, changes }`）；事件 `discussion-cut-set`（內容 `{ slug, cut }`）。
- CLI：`speclink discuss set-cut <SLUG> <CUT> <CHANGE>... [--json] [--no-color]`。
- 人眼輸出：`✓ Set <cut> of discussion <slug>: <a, b>` 與 `  Was: <x>`（或 `  Was: (none)`）；沒有寫入時 `✓ <cut> of discussion <slug> already lists: <a, b>`。
- JSON：`{ "slug": string, "cut": string, "changes": string[], "previousChanges": string[], "unpromoted": string[], "changed": boolean }`。
- 線上：`POST /api/speclink/v1/projects/{key}/discussions/{slug}/set-cut`，本文 `{ "cut": string, "changes": string[] }`，回應和 JSON 輸出同樣的六個鍵。

**失敗模式**

- D3 的表列出每一種拒絕的代碼與 HTTP 狀態；每一種都零寫入。
- 沒有給 `<change>`：解析器的用法錯誤，exit code 非零。
- reader：HTTP 403。掛鉤拒絕：`refused` 與宿主給的原因。
- revision 衝突、離線、認證失效：和其他討論寫入動詞相同。
- 舊版 Server：CLI 以非零結束，訊息說明這台 Server 不支援這個動詞。
- 寫入失敗：記錄維持原樣（只有一筆寫入）。

**驗收**

- `cargo test -p speclink-core`：`cuts.rs` 改寫函式的單元測試（規格 Example「粗體的改寫」的五列、D2 的不變量、CRLF、圍欄內與巢狀的同名行不被改）、命令的單元測試（寫入、不寫入、每一種拒絕、不標待重新反映）、命令名稱與參數的 golden（刻意更新）、渲染 golden 與資產鎖定檔（刻意更新）、技能的守門測試。
- `cargo test -p speclink-verbs`：解析與輸出。
- `cargo test -p speclink-host`：端點的情境、事件歸類與涵蓋、每個命令都有線上歸屬的對照、`port_dual_path` 的本機與儲存接口對照。
- `cargo test -p speclink-server --test it`：寫入路由清單與事件表。
- `cargo test -p speclink-cli --test it`：`discuss_set_cut` 與 `remote_verb_parity` 的新情境。
- `npm --prefix crates/adapters/speclink-node run build` 後 `npm --prefix crates/adapters/speclink-node test`：`host.dispatch` 執行新動詞；`commandNames` 62 個、`eventNames` 40 個。
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。

**範圍**

- 範圍內：命令、事件、改寫函式、輸出、端點、遠端分支、三支技能的原稿與衍生物、兩組文件。
- 範圍外：判斷規則與 `cuts`／`unpromotedCuts` 的欄位、`conclude` 的標記規則、轉出動詞的旗標、Speclink Desktop 的畫面、`plan` 的輸出、其他技能的內容。

## Risks / Trade-offs

- [回歸對照] → 既有動詞的人眼輸出與 `--json` 不變。刻意更新的只有命令 golden（多一個命令）、渲染 golden 與資產鎖定檔（三支技能的文字）。`plan_verbs`、`reconclude_restale` 等既有 CLI 測試不改也要通過，用來確認判斷規則與標記規則沒有被動到。
- [引擎新增命令會讓沒有萬用分支的對照編譯不過] → 這是預期的提醒。要補的位置：`speclink-core` 的 `command/describe.rs`、`command/typed.rs`、`tests/it/command_describe.rs`；`speclink-host` 的 `http/coverage.rs`、`http/router.rs`、`read_only.rs`、`tests/common/mod.rs`；`speclink-server` 的 `src/api/events.rs`。任務清單逐一列出。
- [新增寫入路由容易漏掉守門清單] → `speclink-server` 的 `WRITE_ROUTES` 加一列，並跑 speclink-server 完整的 `--test it`（只跑單一篩選測不到）。
- [改寫用字串手術，可能改到不是刀的行] → D2 以解析器回報的列點原文定位，並要求原文裡剛好一行相符；測試涵蓋圍欄內、巢狀列點、Rationale 之後的同名行與 HTML 註解裡的重複行。
- [名單把已經轉出的名稱拿掉] → 動詞不擋。那個變更仍在 `promoted_to`，只是不再算這一刀；輸出的 `Was:` 行與 `previousChanges` 讓呼叫端看得到被換掉的名稱。
- [結論原訂的名稱從記錄消失] → 粗體之後的說明文字不動，各輪的記錄也還在；輸出會印出被換掉的名稱，propose 技能把它寫進收尾摘要。
- [兩個人同時改同一份記錄] → 遠端路徑沿用寫入動詞的 revision 檢查；本機是單一檔案的整份寫回，和其他討論寫入相同。
- [進行中的變更在 worktree] → 這個動詞只寫討論記錄，不寫變更的 metadata，所以沒有「主副本與 worktree 副本不一致」的問題；worktree 覆蓋層把討論的寫入轉給主副本，這是既有行為。
- [跨平台] → 改寫不經過路徑、不呼叫 git；其他行沿用原文的位元組，CRLF 的記錄維持 CRLF。輸出只有名稱與固定文字，沒有平台差異。CI 用 Node 20，Node 的測試不依賴子程序或訊號。
- [資產版本號的連動容易漏] → D6 列出要一起做的事，任務清單把它們放在同一組，並在收尾用 `git status` 盤點重新產生的技能檔。合併前若有另一個改技能原稿的變更先進 main，要重新產生衍生物，不是挑一邊。
- [朝儲存解耦靠攏] → 動詞只經 `Store` 既有的方法讀寫，引擎不直接碰檔案系統；本機事實一項都不需要。
