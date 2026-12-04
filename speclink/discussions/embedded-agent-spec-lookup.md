---
topic: 內嵌宿主的 Agent 查規格時猜錯指令：補查詢技能、工具說明列出參數名稱、--help 經 dispatch 回傳成功
slug: embedded-agent-spec-lookup
status: promoted
created: 2026-12-04
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: agent-tool-flags-and-help, lookup-skill
---

# Discussion: 內嵌宿主的 Agent 查規格時猜錯指令：補查詢技能、工具說明列出參數名稱、--help 經 dispatch 回傳成功

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

2026-12-04 一個內嵌宿主實機回報：使用者在有規格集的團隊專案請 Agent 查 OAuth 的規格，模型經宿主唯一的 speclink 工具呼叫 5 次、3 次被 invalid_argv 拒絕（`list specs --json`、`show --help`、`show --item-type spec --json`），而且始終沒有列出正式規格，就回答「這不是正式規格」。宿主的工具說明來自 agentToolDescription()（每個動詞只寫 [OPTIONS]），技能來自 skills.render()，目前沒有查詢用的技能。需求三項：A 新增查詢用技能、B 工具說明每個動詞列出旗標、C 經 dispatch 的 `--help` 回傳成功。需求已有事件與三個具體要求，不需要 grill 階段，直接列假設。相關的正式規格：node-sdk（agentTool 的說明、dispatch 對 `--help` 的規定、agentToolDescription 的排除）、skill-routing（入口情境清單）、trace-skill、manual-skill、skill-authoring（技能評測涵蓋）；`--help` 以錯誤回傳源自已封存變更 shared-verb-parsing 的設計 D7；目前沒有進行中的變更。宿主端之後自己做的（不在範圍）：升級引擎、把新技能放進不分階段的技能清單、宿主的查規格提示改成指名這支技能。
Prior discussions: embedded-host-needs-7, embedded-host-needs-12, agent-tool-sdk-layering, manual-generation-skill, feature-provenance-skill

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-04)

**Focus**: 三項需求與事件第 3 次被拒各自怎麼處理（首輪七條假設，使用者全數確認）
**Position**: 新增 `lookup` 技能、工具說明每個動詞列出旗標且標出值的位置、`--help` 經 dispatch 回成功、`show` 的名稱這次不改；七條假設使用者全數確認。
- 決策樹：A 查詢技能（A1 名稱與分工、A2 流程、A3 發佈範圍）、B 工具說明列參數（B1 只列名稱或含值、B2 剔除哪些旗標）、C `--help` 回成功（形狀與影響範圍）、觀察 `show [ITEM]`
- 重現：以本機 `engine.dispatch` 重現三次拒絕；`list specs --json` 回 unexpected argument，`show --help` 回 invalid_argv 且訊息是說明文字，`show --item-type spec --json` 回 "Please specify an item name."
- A1：技能名 `lookup`（產生 speclink-lookup），正式規格名 `lookup-skill`（比照 trace-skill、manual-skill）；lookup 答「規格現在怎麼寫、有沒有進行中的變更在改」，trace 答「怎麼來的、為什麼」（走封存變更與 git、fork 執行），manual 導覽先問角色再依手冊順序帶一遍；skill-routing「入口路由由技能描述承載」的入口情境清單加一條
- A2 流程六步：`speclink list --json`（進行中的變更與 deltaCapabilities）；`speclink list --specs --json --detail`（靠 purposeExcerpt 比對名稱不含關鍵字的規格）；`speclink show <capability> --item-type spec` 讀正式規格、`speclink artifact cat specs/<capability> --change <name>` 讀進行中的改動；需要時 `speclink discuss search <keyword>... --json` 再 `speclink discuss show <slug>`；回答逐句標來源並分三類（正式規格、進行中的變更＝尚未生效、討論＝已決定但未寫成規格）；找不到時列出查過的範圍照實說，沒列過正式規格之前不得說「不是正式規格」
- A2 範圍：只讀、不寫、不讀程式碼（沒有 checkout 的宿主也照常運作）
- A2 守門：新增測試，技能裡每一行 speclink 指令（佔位換成合法值）都要被共用解析 `speclink_verbs::parse` 接受；目前沒有任何測試檢查技能文字裡的指令，這是「加指令時跟著更新」能落實的部分
- A2 不硬依賴其他技能（宿主端補充）：流程只用讀取動詞；轉介 trace、manual 只是建議，宿主傳 `skills` 時交給引擎的 `## Harness limits`（crates/engine/speclink-core/src/workspace/skills.rs 的 harness_limits_note）；不寫「要改規格就走 propose」這類硬性下一步；加測試：`skills: ['lookup']` 單獨可渲染，且流程沒有叫用其他技能的步驟；技能內文固定，只有 Harness limits 段隨宿主變
- A3：比照 trace，登記在唯一的技能清單（skills.rs 的 registry），跟著 init／update 裝進每個專案、每種 AI 工具；golden、assets.lock 隨之更新，技能評測補一題（skill-authoring「技能評測套件」要求每支技能至少一題）
- B1：每行列出可見旗標，要接值的旗標標出值的位置，例如 `- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content`；以 CLI 說明實測：全部動詞 7,390 → 只列名稱 8,064（+674）→ 含值 8,288（+898，約 12%）；宿主以 exclude 排除 task、in-progress、claim、review、verify 後 5,928 → 6,569 → 6,759（+831）；CLI 自己的 `--help` 與 usage 不變；node-sdk 只要求每個動詞一行說明，多列旗標不衝突
- B2：剔除每行都有的 `--no-color`、`--help`；剔除會讓動詞變成只在 CLI 執行的旗標（目前只有 `instructions --skill`，原因 CliSkillText），判斷沿用 crates/adapters/speclink-verbs/src/tool.rs 的 converts 檢查，跟著指令定義自動更新
- C：經 dispatch 的 `--help` resolve 成 `{ output: <說明文字> }`，與沒有 `--json` 形式的動詞同形；與正典衝突——node-sdk「argv 是 `--help` 時 SHALL 以 Error 拒絕、code 為 invalid_argv、message 為該動詞的說明文字」要改，工具說明 USAGE 的 "the help text comes back as the error message" 要改寫；源頭 shared-verb-parsing 設計 D7 只是把 ParseError 一律轉成 invalid_argv，沒有寫理由
- C 影響範圍：crates/adapters/speclink-node/src/lib.rs 的 parse_verb 是 engine.dispatch、host.dispatch 與掛鉤 read 共用的唯一落點；CLI 走自己的 clap 指令樹，`speclink show --help` 結束碼本來就是 0，改完兩邊一致；HTTP 入口、Desktop、示範用 server、連遠端的 CLI 不經 parse_verb；`--help` 不呼叫掛鉤、不寫入、不發事件；依賴「--help 會丟錯」的宿主會改收到結果，記在相容性影響、發 minor 版
- 觀察：`show [ITEM]` 經 dispatch 實為必填（CLI 在終端機會讓人挑）；實測 validate、analyze、instructions 省略名稱時有預設行為，只有 show 如此；這次不改，錯誤訊息已清楚，lookup 技能寫出正確用法
**Ruled out**: 把查詢流程寫進工具說明 — 每次呼叫都送，來源標示與照實說的規則太長，而且技能由宿主自選；併進 manual 導覽 — 「查一下 OAuth 的規格」不觸發導覽，導覽還要先問角色；只給宿主的技能 — 要在技能清單加新標記，本機使用者拿不到；工具說明只列旗標名稱 — 分不出哪些旗標要接值，模型仍會組錯；手寫排除旗標清單 — 不會跟著指令定義更新；這次一併改 show 的 [ITEM] — 只有 show 如此、錯誤訊息已清楚
**Open**: 分刀方式——一個變更，或拆成「工具說明列旗標＋--help 回成功」與「查詢技能」兩個

### Round 2 — interview (2026-12-04)

**Focus**: 分刀方式，以及 lookup 技能是否只給遠端團隊模式
**Position**: 拆成兩個變更 `agent-tool-flags-and-help`（B＋C）與 `lookup-skill`（A），可平行實作、同一版發佈；lookup 技能本機、遠端、內嵌宿主都提供。
- 兩刀改的檔案與規格不重疊：第 1 刀是 speclink-verbs、speclink-node 的程式碼與 node-sdk 規格；第 2 刀是技能原稿、技能清單、skill-routing 與新規格 lookup-skill
- 使用者問 lookup 是否只給遠端團隊模式：不是；技能只用讀取動詞，規格在本機、遠端 server 或宿主的儲存，用法都一樣；本機使用者問「查一下 X 的規格」時同樣可能沒列正式規格就下結論
- 三個例子使用者確認：工具說明 `instructions` 那一行沒有 `--skill`；`host.dispatch` 傳入 `['show', '--help']` 回 `{ output: <說明文字> }` 且不呼叫 beforeCommand 掛鉤；找不到時列出查過的範圍照實說
**Ruled out**: 一個變更全包 — 一次審查要同時看程式碼與技能文字；lookup 只給遠端與內嵌宿主 — 要在技能清單加「依模式決定裝不裝」的新標記，本機使用者拿不到
**Open**: 無，進入結論

### Round 3 — interview (2026-12-04)

**Focus**: 結論寫完後的複核：對照程式碼與實際指令，結論有哪些地方不精確或漏掉
**Position**: 方向不變，修正兩處、補充三處，使用者同意全部改進結論；這一輪取代第一輪 B1、B2 的字數與判斷寫法，並補充 A2 的流程。
- 修正 B2 的判斷：不列的條件是「最少參數加上這個旗標後，轉換結果是只在 CLI 執行（CommandTarget::LocalOnly）」，轉換報錯的不算；crates/adapters/speclink-verbs/src/tool.rs 的 converts 把報錯與 LocalOnly 都回 false，照用會誤刪要配別的旗標才合法的旗標（實測 `speclink list --detail` 單獨用是用法錯誤，必須配 `--json`）；符合條件的仍只有 `instructions --skill`
- 修正 B1 的字數：先前的估算把 `--skill <SKILL>` 算進去；正確是全部動詞 7,390 → 8,270（+880，約 12%），排除 task、in-progress、claim、review、verify 後 5,928 → 6,741（+813）
- 補充 A2 第 2 步改兩段：先 `speclink list --specs --json` 用名稱比對；名稱對不上才 `speclink list --specs --json --detail` 看目的摘要；實測本 repo 92 份規格，帶 --detail 是 43,047 字元，不帶是 12,644 字元
- 補充 A2 第 3 步設上限：一次最多讀 3 份最相關的正式規格，其餘只列名稱；實測最大的規格 desktop-app 是 194,037 字元、中位數 9,726 字元；`speclink show <capability> --item-type spec --json --requirements` 回的仍是整份內容，沒有只讀一條需求或搜尋規格內文的動詞
- 補充 A2 的 worktree 規則：`speclink list --json` 的變更項目帶 `worktree` 物件時，讀它的 delta 要在 `worktree.path` 執行（與 discuss 技能同一條規則）；內嵌宿主沒有 worktree，不受影響
- 複核無誤：parse_verb 的呼叫端只有 speclink-node 的 lib.rs 與 host.rs；command-runtime「解析回傳錯誤或說明文字給呼叫端」與 C 不衝突，要改的正式規格只有 node-sdk
**Ruled out**: 第 2 步一律帶 --detail — 每次查詢多約三萬字元，名稱對得上時用不到；新增搜尋規格內文或只讀一條需求的動詞 — 超出這次範圍，技能先用上限控制成本
**Open**: 無，重寫結論

## Conclusion

**Decision**: 拆成兩個變更、可平行實作並在同一版發佈：agentTool 的說明每個動詞列出旗標、`--help` 經 dispatch 回成功，另新增唯讀的查詢技能 `lookup`；`show` 的名稱這次不改。
- **cut 1 `agent-tool-flags-and-help`**: 工具說明每個動詞列出旗標，經 dispatch 的 `--help` 回成功
  - 每行列出可見旗標，要接值的旗標標出值的位置；例：`- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content`
  - 每行剔除 `--no-color`、`--help`
  - 剔除會讓動詞只能在 CLI 執行的旗標：條件是「最少參數加上這個旗標後，轉換結果是只在 CLI 執行（CommandTarget::LocalOnly）」；轉換報錯的不算（`list --detail` 必須配 `--json`，單獨用是用法錯誤，仍要列出）；crates/adapters/speclink-verbs/src/tool.rs 現有的 converts 把報錯與 LocalOnly 都回 false，不能照用；判斷跟著指令定義自動更新，不手寫排除清單；目前符合的只有 `instructions --skill`（原因 CliSkillText）
  - 例：`- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [ARTIFACT]: Get instructions for an artifact`
  - 隱藏旗標維持不列；兩個 stamp 的 `--stdin` 照舊顯示
  - 清單照舊由同一份 clap 定義產生；agentToolDescription({ exclude }) 用同一個產生器，exclude 的語意不變
  - CLI 自己的 `--help` 與 usage 文字不變
  - 字數（以 CLI 說明估算）：全部動詞 7,390 → 8,270 字元（+880，約 12%）；宿主排除 task、in-progress、claim、review、verify 後 5,928 → 6,741（+813）
  - 經 dispatch 的 `--help`（共用解析回報的說明文字）resolve 成 `{ output: <說明文字> }`，與沒有 `--json` 形式的動詞同形；例：`host.dispatch` 傳入 `['show', '--help']` 回 `{ output: "Show change or spec content\n\nUsage: speclink show [OPTIONS] [ITEM]\n…" }`
  - 落點只有 crates/adapters/speclink-node/src/lib.rs 的 parse_verb：engine.dispatch、host.dispatch 與掛鉤 read 共用
  - `--help` 不呼叫 beforeCommand 掛鉤、不寫入、不發事件
  - 不受影響：CLI（走自己的 clap 指令樹，`--help` 本來就印到 stdout、結束碼 0，改完兩邊一致）、HTTP 入口、Desktop、示範用 server、連遠端的 CLI
  - node-sdk 正典改寫：「argv 是 `--help` 時 SHALL 以 Error 拒絕、code 為 invalid_argv」改成回成功；agentTool 說明的規定加上每個動詞的旗標清單；command-runtime「解析回傳錯誤或說明文字給呼叫端」不用改
  - 工具說明用法段落的 "the help text comes back as the error message" 改寫成回傳結果的說法；index.d.ts、docs/sdk-node 同步
  - 相容性影響：依賴「`--help` 會丟錯」的宿主改收到結果，記在提案的相容性影響，發 minor 版
- **cut 2 `lookup-skill`**: 新增唯讀的查詢技能 `lookup`（產生 speclink-lookup），從規格集回答問題並標出來源
  - 分工：lookup 答「規格現在怎麼寫、有沒有進行中的變更在改」；trace 答「怎麼來的、為什麼這樣設計」（封存變更與 git）；manual 導覽先問角色，再依手冊順序帶一遍
  - 流程第 1 步：`speclink list --json` 列出進行中的變更與它們要改的規格（deltaCapabilities）
  - 流程第 2 步分兩段：先 `speclink list --specs --json` 用名稱比對；名稱對不上才 `speclink list --specs --json --detail` 看目的摘要（92 份規格時帶 --detail 是 43,047 字元，不帶是 12,644 字元）
  - 流程第 3 步：`speclink show <capability> --item-type spec` 讀正式規格，一次最多讀 3 份最相關的，其餘只列名稱（最大的規格 194,037 字元、中位數 9,726 字元）；`speclink artifact cat specs/<capability> --change <name>` 讀進行中的改動
  - worktree 規則：`speclink list --json` 的變更項目帶 `worktree` 物件時，讀它的 delta 要在 `worktree.path` 執行（與 discuss 技能同一條規則）；內嵌宿主沒有 worktree，不受影響
  - 流程第 4 步：需要時 `speclink discuss search <keyword>... --json`，再 `speclink discuss show <slug>`
  - 流程第 5 步：回答逐句標來源，分三類——正式規格（規格名與需求標題）、進行中的變更（尚未生效）、討論（已決定但未寫成規格）
  - 流程第 6 步：找不到時列出查過的範圍照實說；沒列過正式規格之前不得說「不是正式規格」；例：「我查了 92 份正式規格的名稱和目的摘要、目前進行中的變更，也用 oauth 搜尋過討論，都沒有提到 OAuth。」只有進行中的變更提到時：「正式規格裡沒有。進行中的變更 X 要新增『…』，這部分還沒生效。」
  - 只讀、不寫、不讀程式碼：沒有 checkout 的宿主照常運作
  - 不硬依賴其他技能：流程只用讀取動詞；轉介 trace、manual 只是建議，宿主傳 `skills` 時交給引擎的 `## Harness limits`；不寫「要改規格就走 propose」這類硬性下一步；技能內文固定，只有 Harness limits 段隨宿主變
  - 發佈範圍：登記在唯一的技能清單，跟著 init／update 裝進每個專案、每種 AI 工具；本機、遠端、內嵌宿主（skills.render）內容相同；不做只給遠端的版本
  - 正式規格：新增 `lookup-skill`；skill-routing「入口路由由技能描述承載」的入口情境清單加一條（從規格集回答問題）
  - 守門測試：技能裡每一行 speclink 指令（佔位換成合法值）都要被共用解析 `speclink_verbs::parse` 接受；`skills: ['lookup']` 單獨可渲染，且流程沒有叫用其他技能的步驟
  - golden、assets.lock、ASSET_VERSION 隨之更新；技能評測補一題 `skill:lookup`
- 不改：`show [ITEM]` 經 dispatch 實為必填（CLI 在終端機會讓人挑）；實測 validate、analyze、instructions 省略名稱時都有預設行為，只有 show 如此；錯誤訊息 "Please specify an item name." 已清楚，lookup 技能寫出正確用法
**Rationale**: 事件的三次拒絕有兩次是引擎自己造成的：工具說明只寫 [OPTIONS]，模型只能猜旗標；用法段落又明說說明文字以錯誤回傳，宿主只能顯示失敗。這兩處改在引擎，每個宿主一升級就受益，成本是說明多約 12% 的字。模型沒列正式規格就下結論，是因為沒有可以照著做的查詢流程；這段流程有來源標示與照實說的規則，寫進每次都送的工具說明太長，做成技能才能讓宿主自選、本機也能用。查詢的成本主要在讀清單與讀整份規格，所以流程先用名稱比對、限制一次讀的份數。兩刀的檔案與規格不重疊，分開做可以各自審查、平行實作。
**Rejected alternatives**:
- 把查詢流程寫進工具說明 — 每次呼叫都送，規則太長，而且技能由宿主自選
- 併進 manual 的導覽模式 — 「查一下 OAuth 的規格」不觸發導覽，導覽還要先問角色
- lookup 只給遠端與內嵌宿主 — 要在技能清單加依模式決定裝不裝的新標記，本機使用者拿不到
- 工具說明只列旗標名稱 — 分不出哪些旗標要接值，模型仍會組錯
- 手寫排除旗標清單 — 不會跟著指令定義更新
- 以「加上旗標後轉換失敗」當作不列的條件 — 會誤刪要配別的旗標才合法的旗標（例如 `list --detail`）
- 查詢第 2 步一律帶 --detail — 每次查詢多約三萬字元，名稱對得上時用不到
- 一個變更全包 — 一次審查要同時看程式碼與技能文字
- 維持 `--help` 以錯誤回傳 — 宿主把正常的查用法顯示成失敗，而且和 CLI 的結束碼 0 不一致；當初的設計沒有寫理由
**Deferred**:
- `show` 的 [ITEM] 在工具說明顯示為可省略 — 只有 show 如此、錯誤訊息已清楚，lookup 技能寫出正確用法；之後仍有 Agent 踩到再處理
- 工具說明列出旗標的可選值（例如 `--item-type` 的 change、spec） — 這次只標值的位置，目前沒有需求
- 搜尋正式規格內文、或只讀一條需求的動詞 — 超出這次範圍；lookup 先用「名稱優先、最多讀 3 份」控制成本，之後大規格的查詢成本成為問題再開
- lookup 技能是否在子代理執行（fork） — 這次沒有討論，propose 寫設計時對照 trace 決定
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion embedded-agent-spec-lookup
