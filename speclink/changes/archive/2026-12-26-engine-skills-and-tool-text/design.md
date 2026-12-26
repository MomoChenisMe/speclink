## Context

兩份給模型看的文字今天的來源：

- **技能**。原稿在引擎裡，依工具、呼叫形式與「規格在不在 checkout」產生。本機專案由 CLI 的更新動詞直接產生並安裝。遠端專案由 CLI 向 Server 要：Server 依工具、範圍的 worktree 政策與宿主的技能清單決定給哪幾支，全文由 Server 的引擎產生；Server 沒有宣告技能時，CLI 退回自己內建的範本。SDK 只有 `skills.render`，一次產生一支，環境由呼叫端自己描述。
- **工具說明**。`agentTool.description` 走訪和解析相同的動詞定義，只列有引擎命令的動詞。`agentToolDescription({ exclude })` 可以拿掉動詞。

變更 remote-checkout-parity 已經把「向已握手的連線要技能，沒有宣告就用內建範本」移到共用層。變更 shared-checkout-runner 的宣告層提供「這個動詞在遠端會不會被拒絕」的查詢。這一刀把兩者接到 `createEngine`。

實作技能在需要測試先行與安全檢查的步驟，叫模型執行 `instructions --skill tdd` 與 `instructions --skill audit`。這個動詞印的是引擎內建的原稿，不讀規格也不讀 checkout。

## Goals / Non-Goals

**Goals:**

- 用 `createEngine` 的宿主不必描述自己的環境，就拿到正確的技能與工具說明。
- 同一個 checkout 裡，CLI 使用者與 SDK 的 Agent 用同一組技能、同一個版本。
- 技能叫模型執行的動詞，引擎都能執行。

**Non-Goals:**

- 不在 SDK 裡安裝技能檔，也不寫入 `.claude/` 等資料夾；那是 CLI 的更新動詞。
- 不提供自訂或改寫技能文字的入口。
- 不改技能的原稿、範本版本與 Server 的技能端點。
- 不改 `skills.render`、`agentTool`、`agentToolDescription` 與 `host.dispatch`。
- 不提供說明檔（`CLAUDE.md`、`AGENTS.md` 裡那一段）的對應方法：宿主自己的 Agent 有自己的系統提示。
- 不在 SDK 裡快取技能；要不要快取由宿主決定。

## Decisions

### D1 技能由引擎的方法給，一次給整組

`engine.skills(options?)` 回傳 `{ version, source, skills: [{ name, description, content }] }`。

- 一次給整組，不是一支一支要：哪幾支該出現本身就取決於環境（worktree 政策、宿主的清單、只給特定工具的技能）。讓呼叫端先列名稱再逐支取，會讓它自己決定集合。
- `description` 從全文的 frontmatter 取出，和全文是同一個版本。Agent 框架通常先給模型看描述，需要時才載入全文；用 `skills.list()` 的描述會混到套件的版本。
- `source` 是 `'server'` 或 `'builtin'`，讓宿主知道拿到的是不是 Server 的版本。

不採用「讓 `skills.render` 多收一個引擎」：它是同步的，而規格在 Server 時要等請求；它的選項也允許描述一個和引擎不符的環境。

### D2 選項只有工具的形式，環境由引擎決定

| 選項 | 值 | 預設 |
| --- | --- | --- |
| `target` | `claude`、`codex`、`copilot`、`pi`、`cursor`、`neutral` | `neutral` |
| `invocation` | `cli`、`tool-call`；只用於 `neutral` | `tool-call` |
| `toolName` | 2 到 50 個小寫英數與單一連字號，不是內建工具的名稱（含 codex 的別名 `agents`）；只用於 `neutral` | `speclink` |

規格在不在 checkout、規格資料夾的名稱、worktree 政策由引擎自己知道，不是選項。`target` 不是 `neutral` 而給了 `invocation` 或 `toolName` 時拒絕：那兩個值不會有作用，不提示就等於騙人。

`toolName` 的規則就是 Server 對自訂工具名稱的規則，兩種規格位置都用它：同一組選項不會換了規格位置就失敗。

`invocation` 的預設和 `skills.render` 不同（那裡是 `cli`）。理由：手上有引擎的宿主，Agent 是經工具呼叫 `dispatch`，沒有 `speclink` 執行檔。

### D3 來源與過濾和 CLI 安裝時相同

- 規格在本機資料夾：套件內建的範本，規格在 checkout，依這個資料夾的流程設定決定有沒有 worktree 的兩支。
- 規格在 Server、握手宣告了技能：用既有的 `POST /projects/{key}/skills` 要一個工具的全文。`neutral` 送成自訂工具。Server 拒絕或途中失敗時整個失敗，不退回內建範本：退回會讓版本悄悄不同。
- 規格在 Server、握手沒有宣告技能：用內建範本，以「規格不在 checkout」與預設的 worktree 政策產生，不送出請求。CLI 會看 checkout 裡留著的規格資料夾的 worktree 政策，SDK 不看，這是唯一的差別；資料夾的名稱兩者都寫進內文。

向 Server 要內容、檢查回應的那一段和 CLI 的更新動詞共用；技能名稱用安裝時的同一套規則檢查，所以像路徑的名稱不會交給宿主。Server 對這個工具沒有技能時，結果是空陣列。

技能的順序照名稱排序。

### D4 工具說明由引擎能執行的動詞產生

`engine.agentTool(options?)` 同步回傳 `{ name, description, inputSchema }`。`name` 與 `inputSchema` 和 `agentTool` 相同。說明走訪同一份動詞定義，判斷「列不列」改成問這個引擎：

| | 規格在本機資料夾 | 規格在 Server |
| --- | --- | --- |
| 需要 checkout 的動詞 | 列 | 列 |
| `claim` | 不列（本機專案一律拒絕） | 列 |
| `instructions --skill` | 列 | 列 |
| `archive --all`、`instructions --schema` 等在遠端被拒絕的旗標 | 列 | 不列 |
| `archive` 給多個變更 | 寫成 `[CHANGE]...` | 寫成 `[CHANGE]` |
| `review stamp`、`verify stamp` 隱藏的 `--stdin` | 不列 | 不列 |

最後一列的理由：有 checkout 時蓋章由引擎算指紋，模型不該自己填。用法說明舉例哪些內容放 stdin 時，也不提蓋章的範圍。

判斷用共用層既有的查詢，不是手寫清單。`options.exclude` 的規則和 `agentToolDescription` 相同。它只影響說明：引擎沒有掛鉤，要禁止動詞由宿主在交給 `dispatch` 之前檢查，文件寫明這一點。

方法不連線，所以說明不隨 Server 宣告的能力改變。Server 太舊、不支援的動詞與旗標照常列出，執行時由 `dispatch` 以 `refused` 拒絕並說明原因。

用法說明裡關於 `path` 的那一句依引擎改寫：規格在本機資料夾時，文件的 `path` 是專案裡的檔案，可以讀，而變更與討論的文件只能用動詞改；規格在 Server 時，文件的 `path` 是儲存的鍵、打不開，結果提到的程式檔與 `instructions apply` 給的 `contextFiles` 才是可以讀的檔案。

不採用「在 `agentToolDescription` 加一個 `include` 或 `checkout` 選項」：呼叫端要自己知道引擎能做什麼，正是這次要拿掉的負擔。

### D5 `instructions --skill` 在 `createEngine` 執行

`engine.dispatch(['instructions', '--skill', 'tdd'])` 解析為 `{ output }`，`output` 等於 CLI 的 stdout。它不讀規格、不連線，兩種規格位置相同，內容是套件內建的原稿。`name` 不認得時以 `not_found` 拒絕，訊息和 CLI 相同。

規格在 Server 時也用套件的原稿，不向 Server 要：CLI 今天就是這樣做，而技能端點只提供「安裝用的整支技能」，沒有原稿。

`host.dispatch` 照舊拒絕：它的 Agent 用的技能不會走到這個步驟。

## Implementation Contract

**行為。**

- 對同一個 checkout，`engine.skills({ target: 'claude' })` 的每一支全文，等於 CLI 的更新動詞為 Claude Code 寫下的那一份 `SKILL.md`；名稱的集合也相同。兩種規格位置都成立。
- `engine.agentTool().description` 列出的每一個動詞與旗標，`engine.dispatch` 都不會以「不能在這裡執行」拒絕；反過來，`engine.dispatch` 能執行的末端動詞都在清單裡。
- 技能內文裡叫模型執行的每一個 `speclink` 動詞，都在工具說明的清單裡，CLI 專用的安裝與登入動詞除外。

**介面。**

- `engine.skills(options?) => Promise<{ version: string, source: 'server' | 'builtin', skills: { name: string, description: string, content: string }[] }>`
- `engine.agentTool(options?: { exclude?: string[] }) => { name, description, inputSchema }`
- `engine.dispatch(['instructions', '--skill', name]) => Promise<{ output: string }>`

**失敗。** `skills` 的選項不對：以 Error 拒絕，`code` 是 `invalid_argv`，訊息點名那個鍵。連線的失敗：錯誤碼和 `dispatch` 相同。Server 的回應不是技能清單、不是請求的那個工具、技能名稱不合規則或重複、沒有全文、或 frontmatter 沒有描述：`code` 是 `error`，和名稱或內容有關的訊息點名那支技能，不回傳部分結果。`agentTool` 的選項不對：同步拋錯。

**驗收。** 上面三條行為各有一個測試；`agentTool`、`agentToolDescription`、`skills.render` 的既有測試期望值不改；CLI 的測試期望值不改。

**範圍內。** 引擎的兩個方法、`instructions --skill`、型別、文件。

**範圍外。** 見 Non-Goals。

## Risks / Trade-offs

- [動詞清單改由引擎決定時，既有的 `agentTool.description` 走樣] → 既有常數的測試逐位元比對，期望值不改；清單的走訪只多一個「列不列」的判斷函式。
- [兩個預設不同的 `invocation` 讓人混淆] → 文件把兩個入口並排寫清楚，並說明各自給誰用。
- [Server 比套件新，技能提到套件還沒有的動詞] → `version` 與 `source` 讓宿主看得到；文件說明把套件更新到和 Server 相同的版本。CLI 有一樣的情況。
- [Server 比套件舊] → 取自 Server 的技能只會用到套件也有的動詞；`instructions --skill` 的原稿取自套件，和技能可能差一個版本，和 CLI 相同。
- [Windows 的換行] → 技能全文由引擎產生，一律是 `\n`；比對測試在 CI 的 Windows 工作也跑。

## Open Questions

沒有。
