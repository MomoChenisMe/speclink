---
title: 工作流政策與設定
section: SDD 工作流
order: 210
keywords: [config.yaml, 政策, locale, spec_locale, 規格語言, tdd, audit, worktree, 專案說明, 產出規則, 審查規則, review, 子代理模型, subagent_model, subagent-model, 確認表, 提醒分流, dry-run, 對話語言, 對話用語, conversation, plain, technical, 白話, 空行, 空字串, "--help", 遠端專案, 技能同步]
sources: [workflow-config, config-skill, "skill-authoring#技能共用的對話語言段落", "baseline-skill#盤點前取得 workflow config 並套用 specs 產出規則"]
generated: 2026-12-26T20:55:21+08:00
---
# 工作流政策與設定

工作流政策存在 `speclink/config.yaml`。這個檔有五類內容：六個政策欄位、專案說明、產出規則、審查規則，以及品質關卡的子代理模型。你可以用 `speclink workflow-config` 指令讀寫，也可以請 `/speclink-config` 技能幫你整理。桌面 app 的設定頁怎麼編輯這些內容，見 [專案、新增專案與設定頁](desktop-projects.md)。

## 六個政策欄位

| 欄位 | 合法值 | 未設定時 |
| --- | --- | --- |
| locale | tw、ja、en | English |
| spec_locale | tw、ja、en、auto | English |
| tdd | true、false | false |
| audit | true、false | false |
| worktree | true、false | false |
| conversation | plain、technical | plain |

值的比對區分大小寫。TW、Auto、Plain 都不合法。顯示名稱（例如「繁體中文」）也不合法，要寫代碼 tw。

`speclink init` 產生的 config.yaml 範本已含這六個欄位的註解示例，並列出對應的環境變數名。conversation 的示例寫出 plain 與 technical 兩個值，並標明沒寫時是 plain。示例只是註解，所以剛 init 完、不改設定就執行 `speclink workflow-config conversation`，得到的是 plain。`.speclink.yaml` 不放政策鍵。

### locale 管文件，不管對話

locale 決定 AI 產出的文件與報告用哪種語言。技能替自己的產出指定了語言時，就照 locale 寫；例如審查站的回合呈現與提問也照 locale。除此之外，agent 跟你說的話（進度、提問、摘要）都用你跟它說話的語言。

- 技能檔本身是英文寫的，裡面的回報範例只示範格式。agent 會把範例的文字換成你的語言；指令、檔案路徑、程式碼，以及嚴重度標籤、狀態詞這類固定字樣維持原樣。
- agent 修改一份既有文件、而且沒有步驟指定語言時，沿用那份文件原本的語言。
- 技能在看不到對話的獨立情境中執行時，用收到的請求所用的語言。

這段規則每一個技能都有，內容與 locale 的值無關。

### conversation 管 agent 怎麼跟你說

conversation（對話用語）決定技能裡的 agent 用什麼說法跟你說話。它只管對話，不管文件。

| 值 | agent 怎麼說 |
| --- | --- |
| plain（預設） | 像人對人說話：講一件事做什麼、對你有什麼不同。不講程式內部的名稱：函式、型別、hook、callback 的名稱、檔案路徑、標記或標籤的寫法 |
| technical | 照程式的名稱講 |

- plain 時照樣講的名稱：你要親手輸入的指令、畫面上看得到的名稱、你自己先講的詞，以及要你親手打開的檔案的檔名。agent 會用幾個字說明它是什麼。
- 你在對話裡指定說法時（例如要它講技術一點），以你說的為準。這只管當次對話，不會寫進設定。
- 文件、記錄、工單與產出物照各步驟的規定寫，精確的名稱照樣寫進去。plain 時對話裡省略的名稱，在步驟要求寫出依據或位置的地方，照樣寫出檔案路徑、函式名或行號。
- plain 不會讓技能少問一件事或少回報一件事，只改變說法。

每個技能在對你說第一句話之前，執行一次 `speclink workflow-config conversation` 取得有效值；指令失敗時用 plain，流程照常繼續。這段說明每一個技能都有，接在上面那段對話語言的說明之後。技能檔的內容與 conversation 的值無關：改這個設定不會讓技能檔過期，也不用執行 `speclink update`。

### spec_locale 管規格檔

規格檔（變更裡的規格差異）的內文用 spec_locale 的語言寫，不看 locale。提案、設計、任務清單仍照 locale。

| locale | spec_locale | 規格檔的語言 | 提案、設計與任務的語言 |
| --- | --- | --- | --- |
| tw | 未設定 | English | 繁體中文 |
| tw | en | English | 繁體中文 |
| tw | auto | 繁體中文 | 繁體中文 |
| tw | ja | 日文 | 繁體中文 |
| 未設定 | auto | English | English |
| 未設定 | tw | 繁體中文 | English |

- auto 跟著 locale 的有效值。spec_locale 沒設定時是英文，即使 locale 是 tw。
- 不論哪種語言，結構標記（例如 `### Requirement:`、`#### Scenario:`）與 SHALL、MUST 這類規範關鍵字都維持英文。
- 需求與情境的名稱也是內文，跟著規格的語言寫。例外是指向正式規格的四種名稱：`## MODIFIED Requirements` 與 `## REMOVED Requirements` 底下的需求名稱、改名項目的原名稱（`FROM:` 那一行）、MODIFIED 區塊沿用的正式規格情境名稱，以及 REMOVED-SCENARIO 註解裡的名稱。這四種名稱照正式規格的原文寫，不論原文是哪種語言；改掉它們，變更的驗證會失敗。不論規格是哪種語言，都照這個做法寫名稱。
- 規格是繁體中文時，「應該、可能、也許、或許、大概、考慮、盡量、待定」這類模糊用語會被分析標出來，要改寫成 SHALL 或 MUST。
- 環境變數 SPECLINK_SPEC_LOCALE 優先於 config.yaml，順序見下方「有效值怎麼決定」。例如 config.yaml 設 spec_locale: en，而環境變數設 ja，規格就用日文寫。
- agent 不用自己去讀設定：`speclink instructions` 給規格這份產出物的指示，已寫明解析後的語言。

> [!NOTE]
> `/speclink-baseline` 是例外：它還沒有變更可以取得指示，所以讀 `speclink workflow-config show` 顯示的設定值，不套用環境變數。見 [基準盤點：既有專案採用 Speclink](baseline.md)。

### tdd 與 audit 改變任務清單的排法

- tdd 開啟時，提案寫任務清單會照紅、綠、重構（Red-Green-Refactor）的順序排：每一塊工作先有一項寫出會失敗的測試，再有一項讓它通過的實作。
- audit 開啟時，任務會新增 API、設定選項或參數處理的地方，任務清單會有一項套用 sharp-edges 稽核檢查清單的步驟。檢查清單見 [安全稽核：/speclink-audit](audit.md)。
- 完整的 TDD 紀律與稽核檢查清單在實作（apply）時才取用，寫任務清單時用不到。

### 有效值怎麼決定

有效值依下列順序解析，先命中者勝：

1. 環境變數：SPECLINK_LOCALE、SPECLINK_SPEC_LOCALE、SPECLINK_TDD、SPECLINK_AUDIT、SPECLINK_WORKTREE、SPECLINK_CONVERSATION。
2. `speclink/config.yaml` 的值。
3. 內建預設。

布林環境變數只接受 true 或 false。其他值視為未設定，落到下一層，不報錯。`.speclink.yaml` 裡的同名鍵一律不生效，也不會有警告。

conversation 另有兩點不同：

- SPECLINK_CONVERSATION 去掉頭尾空白後只接受 plain 或 technical，不分大小寫。其他值（含空字串）視為未設定，落到下一層，不報錯。
- config.yaml 的 conversation 是字串、但不是 plain 也不是 technical 時（這裡區分大小寫，例如 casual），視為未設定、用預設 plain，讀政策的指令照常執行，也不印警告。值不是字串時（例如寫成清單），照型別不符處理，指令失敗。

| SPECLINK_CONVERSATION | config.yaml 的 conversation | 有效值 |
| --- | --- | --- |
| 未設定 | 沒寫 | plain |
| 未設定 | technical | technical |
| technical | plain | technical |
| plain | technical | plain |
| Technical | 沒寫 | technical |
| casual | technical | technical |
| 空字串 | technical | technical |

> [!WARNING]
> `speclink/config.yaml` 存在但無法解析（YAML 語法錯誤或型別不符）時，所有讀政策的指令都會失敗。錯誤訊息指出檔案路徑與解析原因。指令不會退回預設值繼續跑，設環境變數也繞不過。檔案不存在時才用內建預設。review 區塊或 subagent_model 區塊寫錯也算無法解析，見下方「審查規則」與「子代理模型」。

## 讀設定：workflow-config show

```
speclink workflow-config show
```

顯示 config.yaml 裡的正典內容：專案預設的產出流程（schema）、六個政策欄位（未設定的會標示未設定與其預設語意）、專案說明的有無與行數、各產出規則節的條數，以及審查規則的摘要。它顯示的是檔案裡的值，不套用環境變數覆寫。remote 模式下讀的是 server 上的設定，輸出形狀相同。子代理模型的設定不在這份輸出裡，要加 `--json` 才看得到。

產出流程那一行在最上面，標題空行之後、locale 那一行之前，標籤欄寬與其他行相同：

| config.yaml 的 schema 鍵 | schema 行的值 |
| --- | --- |
| 沒寫 | unset (spec-driven) |
| schema: spec-driven | spec-driven |
| schema: my-flow | my-flow |

產出流程是什麼、怎麼設專案預設，見[產出流程 schema 管理](schemas.md)。

conversation 那一行在 worktree 那一行之後、專案說明那一行之前，標籤欄寬與其他行相同。它顯示的是檔案裡的值：設了 SPECLINK_CONVERSATION 也不會改變這一行；要看有效值，用下一節的 `speclink workflow-config conversation`。

| config.yaml 的 conversation 鍵 | conversation 行的值 |
| --- | --- |
| 沒寫 | unset (plain) |
| conversation: plain | plain |
| conversation: technical | technical |
| conversation: casual | casual |

審查規則那一行接在產出規則那一行之後：

| config.yaml 的 review 區塊 | review 行的值 |
| --- | --- |
| 沒寫 | none |
| critical 兩條、warning 一條、suggestion 一條，沒寫模式 | extend, critical 2, warning 1, suggestion 1 |
| 模式為 replace、三個清單皆空 | replace, critical 0, warning 0, suggestion 0 |

## 讀對話用語：workflow-config conversation

```
speclink workflow-config conversation
```

印出對話用語的有效值，也就是依上面「有效值怎麼決定」解析後的結果：只有一行 plain 或 technical，沒有標籤、沒有色彩。也可以加 `--json`。技能每次開始跟你說話之前，就是用這個指令取得說法。

- 指令只讀，不改任何檔案。輸出不隨 locale 改變。
- 環境變數會覆寫檔案的值：config.yaml 寫 conversation: plain、環境變數設 SPECLINK_CONVERSATION=technical 時，印出 technical，檔案不變。
- config.yaml 無法解析時，指令失敗：錯誤指出檔案與原因，不印 plain。設了環境變數也繞不過。
- 多帶參數時（例如 `speclink workflow-config conversation technical`），指令以用法錯誤拒絕，不會把參數當成要寫入的值。要改設定用下一節的 `set`。
- remote 模式下，指令讀 server 上的設定，再套用你這台電腦的 SPECLINK_CONVERSATION。離線或認證失效時指令失敗，不會用預設的 plain 代替。

## 寫政策：workflow-config set

```
speclink workflow-config set <key> <value>
```

key 只能是六個政策欄位之一。其他 key 被拒絕，不動檔案。值不合法時指令失敗，錯誤訊息指出欄位名、收到的值與合法代碼集合。

| key | value | 結果 |
| --- | --- | --- |
| conversation | plain | 成功 |
| conversation | technical | 成功 |
| conversation | 空字串 | 成功，移除鍵 |
| conversation | Plain | 拒絕（區分大小寫） |
| conversation | 白話 | 拒絕 |
| conversation | true | 拒絕 |

- tdd、audit、worktree 設 false，或 locale、spec_locale、conversation 設空字串，會移除該鍵，回到未設定＝預設。鍵上方的註解行保留。
- conversation 明寫 plain 時保留那一行：檔案原本是 conversation: technical，執行 `speclink workflow-config set conversation plain` 會原位改成 conversation: plain，不移除鍵。要回到未設定，用空字串。
- 值的檢查只看這次指定的鍵。檔案裡其他政策鍵的現值不合法（例如有人手改成 locale: 繁體中文 或 conversation: casual），不會擋下這次寫入，那些值也維持不變。不合法的值也不能經 set 寫入，即使和檔案現值相同：檔案已經是 conversation: casual 時，`speclink workflow-config set conversation casual` 照樣失敗。
- tdd、audit、worktree 不接受空字串：`speclink workflow-config set tdd ''` 失敗，config.yaml 不動。
- `speclink workflow-config set --help` 的值說明寫出空字串的作用，內容含 `an empty value unsets locale, spec_locale or conversation` 與 `conversation takes plain or technical`。這段說明固定是英文，不隨 locale 改變。
- 寫入只動目標鍵所在的行。其他行逐位元保留，包括註解、空行與你自己加的內容。唯一的例外是移除鍵時多出來的一行空行，見下面的「移除時收掉多出來的空行」。
- 加 `--dry-run` 只印出前後差異，不寫檔。沒有變更時差異為空。值不合法時同樣拒絕，不印差異。
- 值沒有變時（例如 tdd 已經是 true 再設一次 true），照常印確認訊息，但本機專案不會重寫 config.yaml；檔案原本不存在時（例如直接執行 `set tdd false`）也不會為此建立。

remote 模式下，指令先讀 server 上的現行設定，套用同樣的改寫再寫回。寫回時發現別人已先改過，指令失敗並提示你重新執行，不會蓋掉別人的寫入。離線或認證失效時指令失敗，不會暫存或排隊。

### worktree 欄位的額外效果

`set worktree true` 寫入成功後會同步技能，範圍同 `speclink update`。各工具的技能目錄多出兩顆 worktree 技能。

值沒有變的寫入不同步技能：worktree 已經是 true 時再執行 `set worktree true`，或沒有 worktree 鍵時執行 `set worktree false`，只印確認訊息（`✓ worktree = true`、`✓ worktree = false`），沒有技能同步的那一行，config.yaml 與技能檔都不動。

`set worktree false` 時，若還有活躍的 worktree 掛著，指令拒絕寫入，列出每個 worktree 的變更名、分支與路徑，並提示先收尾。

設定寫入成功但技能同步失敗時，設定仍成立。錯誤訊息提示重跑 `speclink update` 重建技能。詳見 [平行實作與合回：worktree](worktree.md)。

在連到遠端的 checkout 執行時，順序和本機專案相同：先檢查、再寫入 server 的設定、最後同步這個 checkout 的技能。遠端專案另外有這幾點：

- **關閉時擋下哪些 worktree**：這個 checkout 上分支是 `speclink/<變更名>`、而且變更在 server 上還在進行中的 worktree。變更已經封存，或資料夾已經刪掉的 worktree 不擋；別人 checkout 上的 worktree 看不到，也不會列出。被擋下時，server 的設定與這個 checkout 的技能檔都不變。
- **同步的結果**：和在這個 checkout 執行 `speclink update` 相同，stdout 在寫入的那一行之後多一行同步的結果。
- **server 沒有提供技能時**：改用 CLI 內建的範本，stderr 以一行說明這份範本不跟著 server 的 worktree 政策。這時就算政策開啟，技能資料夾也沒有兩顆 worktree 技能。
- **沒有寫入就不同步**：別人先改過設定、沒有寫入權限、登入失效或連不上時，技能檔不變。

## 寫專案說明與產出規則

```
speclink workflow-config context --stdin
speclink workflow-config rules <artifact> --stdin
```

- context 以 stdin 全文設定專案說明。stdin 只有空白時移除該鍵。
- rules 整節代換指定 artifact 的規則清單：stdin 一行一條，空行忽略。stdin 為空時移除該節。artifact 只能是目前產出流程裡的 artifact id，例如 proposal、specs、design、tasks。未知 id 被拒絕。

兩個指令沒帶 `--stdin` 時失敗並說明用法。保留其他行、`--dry-run`、remote 的版本檢查、壞檔拒寫等行為，與 set 相同。

## 審查規則：review 區塊

審查規則給審查站的 Standards 軸用，怎麼套用見 [審查站](review.md)。它是 config.yaml 的頂層 review 區塊，子鍵只有四個：

- **baseline**：預設清單模式，extend 或 replace（區分大小寫）。省略等於 extend：照常檢查內建的 12 條 code smell，再加上專案規則。replace 只檢查專案規則。
- **critical、warning、suggestion**：三個規則清單，每條一個字串。省略等於空清單。

整個 review 區塊不寫，等於 extend 加三個空清單。審查規則不是政策欄位：沒有環境變數可以覆寫，`.speclink.yaml` 的同名鍵也不讀。

```yaml
review:
  baseline: replace
  critical:
    - 所有 SQL 一律用參數化查詢，不得用字串拼接
  warning:
    - 新增的公開 API 要有對應的測試
```

> [!CAUTION]
> review 區塊寫錯，整份 config.yaml 就當成無法解析：出現不認得的子鍵（例如把 critical 拼成 critcal）、baseline 不是 extend 或 replace（例如寫成 Replace）、或某個清單不是字串陣列時，所有讀設定的指令（含 `speclink workflow-config show` 與 `speclink instructions`）都會失敗，錯誤訊息點名出錯的鍵或值，不會退回預設。remote 模式下 server 用同一套規則拒收，server 上的內容與版本都不變。

### 寫審查規則：workflow-config review

```
speclink workflow-config review <critical|warning|suggestion> --stdin
speclink workflow-config review baseline <extend|replace>
```

- **清單**：stdin 整段代換該清單，一行一條，頭尾空白去掉，空行忽略。stdin 為空或只有空白時移除該清單。沒帶 `--stdin` 時失敗並說明用法，不動檔案。
- **baseline**：寫 replace 會寫入 `baseline: replace`；寫 extend 會移除 baseline 鍵（省略就是預設）。
- 寫完後 baseline 不在、三個清單也都空時，整個 review 區塊會被移除。
- 第一個參數不是這四個之一，或 baseline 的值不是 extend、replace 時拒絕，列出合法值，不動檔案。
- 只代換 review 區塊：其他鍵、註解與空行逐位元保留（移除整個 review 鍵時多出來的一行空行例外，見「移除時收掉多出來的空行」）；review 區塊內的註解不保留。以 YAML 保留字元（反引號、@ 等）開頭的條目會自動加引號，讀回時一字不差。
- `--dry-run`、remote 的讀改寫與版本衝突處理、離線與認證失效、壞檔拒寫，行為都與 set 相同。

成功時印一行訊息：

| 寫入前 | 指令 | 寫入後 | 訊息 |
| --- | --- | --- | --- |
| 沒有 review | review warning --stdin（一行） | warning 一條 | ✓ review.warning = 1 entries |
| warning 一條 | review warning --stdin（空） | review 區塊被移除 | ✓ review.warning removed |
| critical 一條 | review baseline replace | baseline: replace、critical 一條 | ✓ review.baseline = replace |
| baseline: replace、critical 一條 | review baseline extend | critical 一條，沒有 baseline 鍵 | ✓ review.baseline = extend (default) |
| baseline: replace、三個清單皆空 | review baseline extend | review 區塊被移除 | ✓ review.baseline = extend (default) |

### 寫完提醒技能檔過期

審查規則是審查技能自己去讀的，舊版的審查技能可能不會套用。所以 `workflow-config review` 實際寫入成功後，CLI 會檢查本機工作區的技能檔；有工具的技能檔比引擎舊時，stderr 多印一行提醒，列出過期的工具與它的技能版號、引擎版號，請你執行 `speclink update`：

```
speclink: warning: skill files are older than this engine (claude v1.44.0; engine v1.45.0) — an older review skill may not apply these rules; run `speclink update`
```

這行只是提醒：寫入照樣成功、不會回滾，exit code 仍是 0，stdout 仍是那一行成功訊息。一個工具缺技能檔、另一個過期時，只列過期的那個。以下情況不提醒：

- 技能檔都是現版，或整組缺失。
- 工作區的技能檔比引擎新（執行 update 會降級），或判斷不出來。
- 帶 `--dry-run`（沒有寫入，也不檢查）。
- 值沒有變的寫入，例如沒有 review 區塊時執行 `review baseline extend`：確認訊息照印，本機專案不重寫 config.yaml。遠端專案這時仍會送出寫入，但同樣不提醒。
- set、context、rules 的寫入。這些內容由 CLI 在下指令時注入，技能檔新舊不影響生效。

remote 模式寫入成功後，用本機工作區的技能檔判斷，條件相同。檢查本身失敗時不影響寫入結果。

## 子代理模型：subagent_model 區塊

品質關卡的檢查由子代理（主對話另外派出、只讀不改檔的助手）執行，預設沿用主對話的模型。想讓某一站、某個 AI 工具的子代理改用別的模型，寫在 config.yaml 的頂層 subagent_model 區塊。子鍵只有三個：

- **review、verify**：兩站各自的設定，每一格是「AI 工具名稱：模型名稱」。某個工具沒寫，那一站在那個工具上就沿用主對話的模型。
- **choices**：各 AI 工具的自訂清單，每一項是「AI 工具名稱：模型名稱清單」。兩站設的值不必出現在清單裡。

整個區塊不寫（或寫成 null），等於三個子鍵都空：每一站、每一個 AI 工具都沿用主對話的模型。

```yaml
subagent_model:
  review:
    claude: opus
    codex: gpt-6.1-sol
  verify:
    claude: sonnet
  choices:
    codex:
      - gpt-6.1-sol
      - gpt-6-astra
```

- **AI 工具名稱**要是 kebab-case：2 到 50 個字元，只含小寫英文字母、數字與連字號，不以連字號開頭或結尾，也不連寫兩個連字號。同一個子鍵底下，同一個名稱只能出現一次。名稱不限於這個 checkout 啟用的工具，也不限於內建工具，例如 my-agent 也合法。
- **模型名稱**是字串，頭尾空白會去掉。引擎不檢查模型名稱存不存在。
- review 或 verify 的某一格寫成 null 或只有空白，當作那一格沒設定。清單裡的空白條目會被略過，null 清單當作空清單。
- 子代理模型不是政策欄位：沒有環境變數可以覆寫，`.speclink.yaml` 的同名鍵也不讀。
- 還不認得這個區塊的舊版 CLI 讀到它時，會略過整個區塊。

兩站怎麼套用這個設定、模型名稱被 AI 工具拒絕時怎麼處理，見 [審查站](review.md)、[驗證站](verify.md) 與 [品質關卡總覽](quality-stations.md)。桌面 app 的設定頁怎麼編輯這個區塊，見 [專案、新增專案與設定頁](desktop-projects.md)。

> [!CAUTION]
> subagent_model 區塊寫錯，整份 config.yaml 同樣當成無法解析：出現不認得的子鍵（例如把 review 拼成 reveiw）、AI 工具名稱不是 kebab-case（例如 Claude）或在同一個子鍵底下重複、review 或 verify 不是「名稱對值」的對照、某一格的值不是字串（例如寫成數字 3）、choices 的值不是字串清單時，所有讀設定的指令（含 `speclink workflow-config show` 與 `speclink instructions`）都會失敗，錯誤訊息點名出錯的鍵或值，不會退回預設。遠端專案的 server 用同一套規則拒收，server 上的內容與版本都不變。

### 寫子代理模型：workflow-config subagent-model

```
speclink workflow-config subagent-model review <工具> <模型>
speclink workflow-config subagent-model verify <工具> <模型>
speclink workflow-config subagent-model choices <工具> --stdin
```

- **review、verify**：把那一站、那個 AI 工具的模型設成你給的名稱，頭尾空白去掉。名稱給空字串或只有空白時移除那一格，回到沿用主對話。這兩個形式不讀 stdin。
- **choices**：stdin 整段代換那個 AI 工具的自訂清單，一行一條，頭尾空白去掉，空行略過。stdin 為空或只有空白時移除那個工具的清單。沒帶 `--stdin` 時失敗並說明用法，不動檔案。
- 寫完後 review、verify、choices 都空時，整個 subagent_model 區塊會被移除。
- 第一個參數不是 review、verify、choices 之一，或工具名稱不是 kebab-case 時拒絕，列出合法值或名稱規則，不動檔案。工具名稱不必是這個 checkout 啟用的工具。
- 只代換 subagent_model 區塊：其他鍵、註解與空行逐位元保留（移除整個 subagent_model 鍵時多出來的一行空行例外，見「移除時收掉多出來的空行」）；區塊內的註解不保留，AI 工具名稱依字母序寫出。以 YAML 保留字元開頭的模型名稱會自動加引號，讀回時一字不差。
- 寫入結果和原本一樣時（例如移除一格本來就沒設定的、設成現有的值、用空的 stdin 移除一份不存在的清單），config.yaml 逐位元不變，訊息是 `✓ <鍵路徑> unchanged`。
- `--dry-run`、遠端專案的讀改寫與版本衝突處理、離線與認證失效、壞檔拒寫，行為都與 set 相同。

成功時印一行訊息：

| 寫入前 | 指令 | 寫入後 | 訊息 |
| --- | --- | --- | --- |
| 沒有 subagent_model | subagent-model review claude opus | review 的 claude 為 opus | ✓ subagent_model.review.claude = opus |
| review 的 claude 為 opus | subagent-model review claude sonnet | review 的 claude 為 sonnet | ✓ subagent_model.review.claude = sonnet |
| review 的 claude 為 opus、verify 的 codex 為 gpt-6.1-sol | subagent-model verify codex "" | 只剩 review 的 claude 為 opus | ✓ subagent_model.verify.codex removed |
| review 的 claude 為 opus | subagent-model review claude "" | subagent_model 區塊被移除 | ✓ subagent_model.review.claude removed |
| 沒有 subagent_model | subagent-model choices codex --stdin（兩行） | choices 的 codex 兩條 | ✓ subagent_model.choices.codex = 2 entries |
| choices 的 codex 兩條 | subagent-model choices codex --stdin（空） | subagent_model 區塊被移除 | ✓ subagent_model.choices.codex removed |
| review 的 claude 為 opus，verify 沒有 claude | subagent-model verify claude "" | 不變 | ✓ subagent_model.verify.claude unchanged |

實際寫入成功後，CLI 也會檢查本機工作區的技能檔，判定條件與上面「寫完提醒技能檔過期」相同，只有提醒的內容不同：舊版的品質關卡技能可能不套用這個子代理模型。

```
speclink: warning: skill files are older than this engine (claude v1.44.0; engine v1.54.0) — an older quality-station skill may not apply this sub-agent model; run `speclink update`
```

這行同樣只是提醒，stdout 與 exit code 不受影響。帶 `--dry-run`、或值沒有變（訊息是 unchanged）時不提醒。遠端專案一樣用本機工作區的技能檔判斷。

## 移除時收掉多出來的空行

寫入移除鍵或區塊時，會順手收掉因此多出來的一行空行。這樣「新增再移除」同一個鍵之後，檔案回到原樣。例如在 `speclink init` 產生的範本上，先執行 `speclink workflow-config set conversation technical`，再執行 `speclink workflow-config set conversation ""`，config.yaml 與第一次之前逐位元相同。

這個做法適用每一種對 config.yaml 的寫入：set、context、rules、review、subagent-model 五個寫入子指令（含 `--dry-run` 印出的差異）、桌面 app 專案設定各頁的儲存，以及 remote 模式寫回 server 的設定。

收不收，只看被移除的那幾行前後最近、留下來的那一行：

| 被移除的那幾行之前 | 被移除的那幾行之後 | 處理 |
| --- | --- | --- |
| 空行 | 空行 | 收掉後面那一行空行 |
| 沒有（在檔案開頭） | 空行 | 收掉後面那一行空行 |
| 空行 | 沒有（在檔案結尾） | 收掉前面那一行空行 |
| 其他組合（任一側是註解或內容，或兩側都沒有） | — | 不收 |

- 「空行」指只含空白字元的行。
- 一次寫入裡每一段被移除的行，最多多收一行空行；你原本寫的連續兩行空行只會少一行。
- 註解行與內容行不會因此被移除。
- 那一行空行屬於前一個多行文字值的結尾時（例如結尾留了空行的專案說明），這次寫入不收任何空行，照常成功。
- 沒有移除任何東西的寫入（新增鍵、原位改值、代換區塊）不動空行。
- 新增時補的空行不是恰好一行時，來回一次後與原檔差一行空行，之後再來回不再增減。這有兩種情況：插入的位置前後都是內容行（新增時補了兩行，來回一次後多一行）；附加到本來就有一行空行的檔尾（新增時沒有補，來回一次後少一行）。

| 寫入前（依序的各行） | 執行 `set tdd false` 之後 | 說明 |
| --- | --- | --- |
| schema: spec-driven、空行、tdd: true、空行、# 註解 | schema: spec-driven、空行、# 註解 | 兩側都是空行，收掉一行 |
| schema: spec-driven、空行、tdd: true | schema: spec-driven | 在檔案結尾，收掉前面那一行空行 |
| schema: spec-driven、# 說明 tdd、tdd: true、空行、# 註解 | schema: spec-driven、# 說明 tdd、空行、# 註解 | 前一行是註解，不收 |

第一列的情況帶 `--dry-run` 執行時，差異裡恰有兩行以 `-` 開頭（tdd: true 與一行空行），沒有以 `+` 開頭的行，檔案不變。

## 先看差異：--dry-run

所有寫入子指令（set、context、rules、review、subagent-model）帶 `--dry-run` 時，只印差異、不寫檔。差異是單一段的 unified diff：`--- a/…`、`+++ b/…` 兩行開頭，接一行 `@@` 標頭，前後各帶至多三行沒改的內容。

- 沒改動、順序也沒變的行以空白開頭顯示，不會成對出現 `-` 與 `+`。
- 只有被刪、新增或換了位置的行才帶 `-`／`+`；同一處有刪有增時，`-` 在前。
- 沒有變更時輸出空白。

例如 tasks 的產出規則原本依序是「甲」「乙」「丙」，用「甲二、乙、丙、丁」整節代換時，差異裡只有「甲」標 `-`、「甲二」與「丁」標 `+`，「乙」「丙」照原樣當上下文。

## 讓技能幫你整理：/speclink-config

`/speclink-config` 技能從固定的來源推導專案說明與產出規則：workspace 清單與相依 manifest、README、docs 索引、既有的 config.yaml，以及共用詞彙（若有）。它不掃整個 repo 的原始碼。它也管理審查規則，但審查規則只來自你，不從 repo 推導（見「第六問」）。

技能寫內容時守四條判準：

1. 引擎已自動注入的內容，以及品質關卡技能已承載的標準，不重述。判定方式是實際比對指令輸出與生成的技能檔，不憑印象。
2. 只對單一 artifact 有用的內容歸產出規則，不入專案說明。
3. 會過時的內容不寫，例如版本號、計數、統計數字。
4. 引用的驗證手段（指令、測試名、路徑）必須實際存在於 repo，每次執行都核實。核實只用靜態手段，不執行被引用的測試或建置指令。

既有的規則只在兩種情況下被刪：不過四條判準，或你在政策詢問中明確撤回。「無法從固定來源導出」不是刪除理由。

### 政策先列確認表，一題確認

技能先列一張確認表，每列是一個項目的現值，共七項：locale、spec_locale、tdd、audit、worktree、任務驗證的測試範圍（第五問）、審查規則的模式（第六問）。沒設定的項目標成「未設定，預設 X」。確認表沒有對話用語（conversation）；要改它，用 `speclink workflow-config set conversation <plain|technical>`，或桌面 app 專案設定裡「產出流程」頁的「對話用語」列。

| 項目 | config 現況 | 確認表顯示 |
| --- | --- | --- |
| locale | tw | tw |
| spec_locale | 未設定 | 未設定，預設英文 |
| tdd | true | true |
| audit | 未設定 | 未設定，預設 false |
| worktree | 未設定 | 未設定，預設 false |
| 測試範圍 | 產出規則沒有測試範圍規則 | 未設定，預設完整測試 |
| 審查規則 | 沒有 review 區塊 | 未設定，預設不設定（只用內建 12 條 code smell） |

接著只問一題：全部沿用，還是要改其中幾項？

- 選全部沿用：不再逐項問，不改任何政策欄位，review 區塊也不因這題而動。
- 選要改：只逐項問你點名的項目，每題帶出現值。例如你說要改 tdd 與 worktree，就只問這兩題。
- 第一次執行（config 還沒有任何政策欄位）也一樣，先攤開確認表、問一題。

技能不從 repo 推斷任何政策值，例如有測試目錄不代表 tdd 是 true。你用自然語言回答語言（例如「繁體中文」）時，技能換成代碼（tw）再寫入，不會把顯示名稱寫進去。互動提問工具一題放不下所有項目時，「要改哪幾項」改用純文字問；沒有互動提問工具時，整個確認都用純文字。

worktree 的改動同樣走 `speclink workflow-config set worktree <true|false>` 的 `--dry-run` 核准流程。寫入會同步技能檔，有活躍 worktree 時關閉會被拒，遠端專案也一樣（見上方「worktree 欄位的額外效果」）。被拒時，技能只把 CLI 列出的活躍 worktree 轉告你，不會自己收尾或移除 worktree。

> [!NOTE]
> 技能的規格還寫著舊的行為：遠端專案的這個寫入不同步技能檔、也不檢查活躍 worktree，並要技能把這點告訴你。指令的規格較新，本頁照指令的規格寫；差異記在[本手冊的來源](about.md)。

### 寫入的內容用哪種語言

技能起草或改寫的專案說明與產出規則，用確認表確認後的 locale 撰寫：tw 是繁體中文，ja 是日文，en 或未設定是英文。你在確認表改了 locale 時，技能先把已起草的行改寫成新語言，再顯示差異。

- 沒改動的既有行維持原文，不會為了統一語言而翻譯。
- 審查規則照你的原話記錄，不翻譯。
- 指令、檔案路徑、測試名、設定鍵與程式碼識別字維持原樣。

### 第五問：任務驗證的測試範圍

任務清單的驗證步驟要跑完整測試，還是只跑受影響面的測試？現行產出規則裡已有測試範圍的規則時，確認表以它帶出現值；沒有時標為未設定、預設完整測試。

- **沿用現值**：不因這一題改動測試範圍規則。那條規則仍照四條判準檢查，例如引用失效時依判準四移除。
- **改成只跑受影響面**：技能依已讀取的相依 manifest，按專案的組件型態對應各自的測試指令，組出這個專案專用的測試對應規則，寫進 tasks 的產出規則。
- **改成完整測試**：不寫任何測試範圍規則。既有的測試範圍規則視為你明確撤回，經同一個 `--dry-run` 核准流程移除；本來就沒有的話維持原樣。

### 第六問：審查規則的模式

一題三選，預設「不設定」：

- **不設定**：技能不動 review 區塊，不寫模式、不加規則。只適合當審查規則的提醒不會寫進去，最後報告列為「屬審查規則，未寫入」；技能也不會建議把產出規則的句子搬去審查規則。
- **附加**（extend）：審查站照舊檢查內建的 12 條 code smell，再加專案審查規則。
- **覆蓋**（replace）：審查站只檢查專案審查規則；三個清單都空時，Standards 軸只依 repo 文件判斷，這是正當的選擇。

config 已有 review 區塊時，確認表帶出模式與三個清單各自的條數。已有審查規則而你選不設定或沿用時，review 區塊維持原狀，既有規則不會因此被刪（刪除只經你明確撤回），但仍要過下面「會過時的內容」與「引用核實」兩項檢查。

技能不會從 repo 文件（CLAUDE.md、AGENTS.md、CONTRIBUTING、lint 設定等）整理出審查規則。審查站的 Standards 軸本來就會讀這些文件，抄一份會變成第二份正典。審查規則只來自你口述，或你提供的提醒清單。

模式為附加或覆蓋時，技能會問你要不要新增或修改審查規則，並用「有沒有正當例外」建議放哪個清單：違反一定錯、沒有正當例外的建議 critical；通常要修、偶有正當例外的建議 warning；屬偏好的建議 suggestion。「不得」「一律」「要」「宜」「偏好」這類措辭只當提示，不單獨決定分格，最後放哪一格由你確認或改過才寫入。

| 你的規則 | 有沒有正當例外 | 技能建議 |
| --- | --- | --- |
| 公開函式在錯誤路徑不得 panic，一律回傳錯誤 | 沒有 | critical |
| 元件一律使用設計 token 的顏色 | 有：圖表配色需要原始色碼 | warning（措辭雖為「一律」） |
| 新增的公開 API 要有對應的測試 | 有：純 re-export 不需要 | warning |
| 錯誤訊息偏好寫成完整句子 | 屬偏好 | suggestion |

每條既有與新收的審查規則都要過這幾項檢查：

- **重述 smell**：模式為 extend（含未設定）時，和內建 12 條 smell 同義的規則淘汰，例如「變數名稱要能說明用途」就是 Mysterious Name；replace 時不做這項。
- **已有守門**：已經有測試或 lint 守住的規矩不收。核實只用針對性的靜態查找（在 lint 設定裡找該規則、用文字搜尋找釘住該行為的測試），不通讀原始碼；查不到守門才照常收。
- **屬於其他關卡**：audit 開啟時，安全類規矩歸 audit；要求「程式照 artifact 做」的規矩歸驗證站。audit 以本次確認表確認後的值為準；audit 由關改開時，既有的安全類審查規則會在差異裡提出移除，你確認後才寫入。
- **會過時的內容**：版本號、計數、統計數字不寫。
- **引用核實**：引用的路徑、測試名、指令要以靜態手段核實存在。
- **刪除理由**：與產出規則相同，只因不過上面這些檢查，或你明確撤回。

審查規則與模式的寫入，同樣先用 `speclink workflow-config review` 的 `--dry-run` 產出差異給你看，你確認後才不帶 `--dry-run` 重跑。

### 提醒的分流

你可以把希望專案遵守的規矩（提醒）口述給技能，或給一份提醒清單：貼在對話裡，或給一個檔案路徑讓技能讀。提醒清單是你的輸入，不算固定來源的掃描範圍。技能不會自己去翻任何工具的對話紀錄找提醒。

每條提醒依三題判斷去處：違反的證據在程式還是文件？審查員只看差異能不能判斷？太晚發現的代價大不大？結果分到四個去處之一：審查規則、某個 artifact 的產出規則、兩邊都放、或不收。

| 提醒 | 判斷 | 模式為附加時 | 模式為不設定時 |
| --- | --- | --- | --- |
| 呼叫端不得用 className 覆蓋共用元件的顏色 | 證據在程式，只看差異就能判斷 | 審查規則 | 報告列為「屬審查規則，未寫入」 |
| design 要列出這次沿用的既有元件 | 證據在文件 | design 的產出規則 | design 的產出規則 |
| 共通行為要在共用層實作一次 | 計畫要寫出落點、程式要檢查，兩個階段各自有用 | 兩邊都放，兩句描述不同對象 | 只寫 design 的產出規則 |

- **審查規則的出口只在選用時開放**：模式為附加或覆蓋時四個去處都開放；模式為不設定時，分到審查規則的提醒不寫入，分到兩邊都放的只寫產出規則那一句。
- **兩邊都放的條件**：只有兩個階段各自有用時才兩邊放，其餘選一邊，因為產出規則每次產出該 artifact 都會注入。兩句描述不同對象：產出規則要求計畫寫出什麼，審查規則檢查程式本身。
- **審查規則不寫驗證站的工作**：不寫成「程式要照 artifact 做」。
- **搬移建議**：模式為附加或覆蓋時，既有產出規則裡如果有一句其實在檢查程式本身，技能會建議拆到審查規則；你確認才搬，拒絕就原句保留。技能不記被拒絕的建議，下次執行會再提一次，這是預期行為。模式為不設定時不提搬移建議。
- **時機**：提醒依賴的行為還沒進程式（例如討論已定案、對應的變更還沒實作）時先不寫，技能會告訴你並在最後報告列出。查討論或變更的狀態只用 `speclink discuss list --json` 或 `speclink list --json`，不直接讀 speclink/ 目錄。
- **各自的判準**：分到產出規則的提醒照四條判準檢查；分到審查規則的照「第六問」的檢查。

最後報告逐條列出每條提醒的去處；不收或沒寫入的附上理由：不過判準、重述 smell、已有測試或 lint 守門、屬其他關卡、尚未進程式、屬審查規則未寫入。

> [!TIP]
> 技能一律先用 `--dry-run` 產出差異給你看，你確認後才寫入。對同一份沒動過的程式碼連跑兩次，第二次的差異應該是空的，審查規則也算在內。第二次還有差異，表示判準執行不當，技能會回查判準而不是落檔。被拒絕的搬移建議不是差異，下次再提一次不影響這項驗收。

你也可以帶範圍提示呼叫技能。此時前三條判準只重審範圍內的 artifacts，第四條的引用核實仍掃全文件。

**出處**：`workflow-config`、`config-skill`、`skill-authoring`、`baseline-skill`
