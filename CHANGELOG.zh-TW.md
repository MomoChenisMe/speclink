# 更新日誌
[English](CHANGELOG.md) · **繁體中文**

## 0.25.0（2026-12-26）

### 新功能

- Node SDK 的 `createEngine` 可以執行全部需要程式碼的動詞（例如 `drift`、`review prepare`、`review scope`），也能一次封存多個變更；規格可以在同一個資料夾，也可以在 Server 上，由你給一個送請求的函式，或給網址與 token，在程式碼旁邊的 Agent 不裝 CLI 就能走完整個流程。不相容改動：靠 `invalid_argv` 錯誤判斷 `createEngine` 不支援這些動詞的程式要改。
- Node SDK 新增 `engine.skills()` 與 `engine.agentTool()`：前者給出適合這個專案的整組技能，規格在 Server 時取自 Server；後者給出列有全部可用動詞的工具定義；`createEngine` 也接受 `instructions --skill`。
- 在 worktree 蓋的章，只要這個變更自己的修改沒有變，合併後照樣有效，主分支改過同一個檔也一樣；`/speclink-worktree-merge` 會自己解衝突、只複查需要的檔，中途停下也能接著做，核對用的是新指令 `speclink review carry`。
- `/speclink-quality` 新增「修到乾淨」選項，自動重複修正與複查，直到沒有必修的發現；修正需要補任務或改需求時，技能在同一次執行裡更新文件並做完，不必再自己接三個指令。
- 一次回答就能做完好幾步：兩道品質關卡都乾淨時可以一次選擇蓋章、封存並提交，討論全部定案時可以直接開提案；技能先列出完整的檔案清單與提交訊息才問你，而且不會推送。
- `/speclink-propose --from-discussion` 一次寫完結論規劃的各刀，只跳過要先等的刀並說明在等什麼；`/speclink-apply` 在第一個任務之前先核對規格差異與現在的正式規格，封存時不會蓋掉別的變更。
- 遠端專案有更多指令和本機專案一致：`speclink instructions apply` 帶出開工前檢查，只有一個進行中的變更時 `speclink archive` 可以不寫名稱，`speclink list` 依最近修改排序並接受 `--sort`，`workflow-config set worktree` 會同步技能檔。不相容改動：在 `speclink/<變更>` 的 worktree 裡封存，以及還有 worktree 開著時關掉 worktree 政策，現在都會被拒絕。

### 修正

- 遠端專案的 `speclink archive` 會先拿蓋過章的檔案和你的 checkout 比對，蓋章後程式碼改過就拒絕，以前會照樣封存；`speclink review carry` 在遠端專案也能用。不相容改動：用 CLI 封存蓋過章的變更，要在已更新到最新的 checkout 裡執行。
- 遠端專案的 `speclink archive` 會照做 `--skip-specs`、`--no-validate` 與 `--mark-tasks-complete`，以前前兩個被默默忽略，規格照樣被改寫。不相容改動：在遠端專案建立新名稱的規格要帶 `--new`，和本機專案相同。
- 指令裡的名稱只代表它自己：遠端專案的 `speclink discard "demo#x"` 不會再刪掉 `demo`，本機專案把路徑當成變更名稱時也不會再把檔案寫到專案外面。不相容改動：遠端專案沒有進行中的變更時，不寫變更名稱的 `artifact cat`、`new artifact`、`task done` 與 `task undone` 改成以 1 結束。
- 修正技能裡幾處過期的說明：你說手動任務 `[M]` 做完了，agent 就替你勾選；審查回報不再有會漏掉發現的字數上限；worktree 收尾提交前會先檢查有沒有漏掉的檔案。
- `/speclink-commit` 的主旨改照專案寫明的提交格式，專案沒寫才用 `speclink(<變更名>)`；`/speclink-trace` 會說明哪些部分沒找到；Claude Code 裡的 drift 與 analyze 把選項列在報告結尾，讓你選得到。不相容改動：用主旨 `speclink(` 找提交的腳本要改看內文的 `Change:` 行。
- Speclink Desktop 的討論頁在同名變更封存過好幾次時，改成打開最近的那一份；遠端專案裡你不能封存時，看板不再顯示按了沒反應的封存鈕。
- Linux 版的 Speclink Desktop 不會再於規格檔變動後一直重新載入；以前連讀取檔案都被當成變動。

### 改善

- discuss、propose、apply、review、verify 五個技能的文字變短，agent 每次讀進的內容比較少，步驟與規則不變。

## 0.24.0（2026-12-07）

### 新功能

- CLI 與 Speclink Desktop 可以連到掛在路徑前綴底下的 Server，例如 `https://host.example.com/team`：網址裡 `/api/speclink/v1` 之前的部分就是 Server 的位址，同一個主機名底下不同的前綴各自登入，替網域根的 Server 存下的憑證照常可用；在 Desktop 新增連線時要連前綴一起填。瀏覽器登入遇到帶路徑的登入服務時，改從正確的位置讀它的說明文件；`speclink auth login --pat` 貼上金鑰按 Enter 就開始登入，不必再按 Ctrl-D，金鑰前面的空行也會被略過；位址上找不到 Speclink 伺服器時，CLI 與 Desktop 都會明說並指出位址；Desktop 會拒絕專案代號不能原樣接進請求網址的 remote 設定。

## 0.23.0（2026-12-04）

### 新功能

- 工作流設定新增對話用語 `conversation`：`plain`（白話，預設）或 `technical`（技術）。白話時技能跟你說話不講函式名與檔案路徑，寫進記錄的內容仍寫出精確的檔案與函式；`speclink workflow-config conversation` 印出目前生效的值，環境變數 `SPECLINK_CONVERSATION` 可以蓋過設定檔。不相容改動：沒有設定這一項的專案，執行 `speclink update` 之後技能改用白話；要維持原本的講法，執行 `speclink workflow-config set conversation technical`。
- Speclink Desktop 專案設定頁的產出政策卡多了「對話用語」列，不用 CLI 就能切換白話或技術；從 Desktop 或用 CLI 移除一項設定時，`config.yaml` 不再留下多出來的空行；存檔不會再改到你沒有改的列，遠端專案存檔也保留原本的 worktree 值。
- discuss、propose、ingest、archive 四個技能的對話範例改成白話，範例不會再把白話拉回技術用語；propose 與 ingest 的收尾摘要多報四項：會改變的行為、不做什麼、還沒決定的問題，以及要你親手做的事；archive 的摘要列出從現在起成為正式規格的行為，四處詢問時也說明每個選項的後果，並標出建議的選項。
- 新增 `speclink-lookup` 技能：回答規格對某件事怎麼寫、有沒有變更正在改它；它讀正式規格、進行中的變更與討論記錄，每一句都標出來源，只讀不寫，查不到時也說明查過哪些範圍。
- Speclink Desktop 的需求文改成一句一列，以「必須」「不可」「說明」標籤取代 SHALL、MUST 等關鍵字，情境預設收起，長的需求也容易掃讀。
- 規格的撰寫指示多了四條寫法，讓需求容易讀：一條需求只講一件事、第一句用短句講行為、條件用清單列且對照用表格、歷史不寫進需求；baseline 技能寫初始規格時照前三條。這些只是指引，不是檢查，validate 與 archive 的結果不變。
- Node SDK 的 Agent 工具說明會列出每個動詞可用的旗標，模型不必再用猜的；`['show', '--help']` 這類說明請求改為回傳 `{ output }`，內容是說明文字，不再以錯誤拒絕。不相容改動：原本從 `invalid_argv` 錯誤讀說明文字的程式碼，要改讀 `output`。
- Herdr 停靠改接 Herdr 0.1.19 新外觀的側欄：工作區的階段徽章與 Agents 清單的 Speclink 資訊回到同一個側欄，Agents 清單的進度也跟面板一致。

## 0.22.0（2026-12-01）

### 新功能

- 設計範本最後多了 `## Open Questions` 段落，提案與設計的指示也請 Agent 二級標題照原樣用英文寫；`speclink list --json --detail` 與 `speclink show --json` 多了 `openQuestions`，回報設計文件裡還沒決定的問題數，宿主不必再自己讀每份設計去數；沒有這一段時不帶這個鍵，有這一段但沒有清單項目時是 0，遠端專案與 HTTP 的變更清單也帶同樣的值。

## 0.21.0（2026-11-30）

### 新功能

- `speclink list --specs --json --detail` 的每一份正式規格多了目的摘要、需求數，以及最後一次改它的變更與日期，這些值取自規格內文，匯入或複製之後不變；Speclink Desktop 遠端專案的規格列也顯示目的摘要。
- `speclink list --archived --json` 的每一個已封存變更多了提案 Why 的第一行，不必只靠名稱認變更，封存前後的值相同；Speclink Desktop 遠端專案的已封存卡片也顯示這一行。
- 新增 `speclink discuss set-cut <slug> <cut> <change>...`：一刀在提案時拆成幾個變更或改了名稱時，用它改寫結論裡那一刀的變更名稱，`speclink plan` 與 Speclink Desktop 就不再把它列為尚未轉出，也不必重新下結論；它只改那一行，propose 技能從討論建立變更前發現名稱對不上時也會先執行它。
- 審查與驗證的章會記下最後一輪留下幾條不是 SUGGESTION 的發現，以及蓋章時已不在的檔，`speclink show --json` 與 `speclink list --json --detail` 也帶出這些資料與精確到秒的蓋章時間；章只在範圍內每個檔都和 HEAD 的內容相同時才記下 commit，宿主不會再把還沒合併的變更當成已合併。
- `speclink show <change> --json` 一律帶出任務數，也讀得到已封存的變更，輸出另有封存名稱、封存時間、封存者與各品質關卡的結局；新路由 `GET /archived/{name}` 提供同樣的資料，連到遠端專案的 CLI 也用它。
- Node SDK 的 `beforeCommand` 掛鉤放行封存時可以回傳 `fields`，Speclink 把它們和封存時間同一次寫進變更，宿主因此能記下放行的依據，之後從已封存清單讀回來；欄位本身寫錯，或變更容不下這些欄位時，封存會停下來，什麼都不寫入。

### 改善

- `speclink status --change <change> --json` 的每份文件多了 `required`，archive 技能只對還沒完成的必要文件提醒；封存被拒絕時，技能會完整引用訊息、照訊息去做，要用旗標前先問你；規格不在 checkout 裡時，技能也不再寫 worktree 與一次封存多個變更的段落。

## 0.20.0（2026-11-26）

### 新功能

- Speclink Desktop 的看板卡片在 meta 列尾端顯示最後更新（今天、昨天、N 天前，以你所在時區的日曆日計算，午夜自動更新；規格頁與變更詳情頁的相對時間也改用同一條規則），變更詳情頁的出身行在全部任務勾完時顯示「就緒 YYYY-MM-DD」，篩選的建立者選單改成以人為單位：改過名的人只有一個選項，同名的兩個人各有一個。
- `speclink list --json --detail` 與 `speclink show --json` 多了提案 Why 的第一行、階段、開工日、建立者的識別與就緒日，討論的輸出多了最後修改時間與建立者的識別，最後一個任務勾完時會記下就緒時間；開啟 worktree 政策時，在主資料夾執行 `speclink show` 也讀變更的 worktree 副本，和 `speclink list` 同一份，內嵌的宿主不必再自己推導這些資料。
- 在 Herdr 的終端機裡，speclink CLI 會自己替所在的終端機貼上正在做的變更或討論，Herdr 面板因此認得出每個 agent，包括你直接打字開始的；把 `SPECLINK_TERMINAL_REPORT` 設成 `false` 可以關掉，不在 Herdr 裡時 CLI 的行為不變。
- 新增 `herdr-speclink` 技能：在 Herdr 裡請 Claude Code「開工下一波」或「替某個變更開一個 agent」，它會用 `hc run` 一個變更開一個分頁，並貼上 Herdr 面板讀的標籤；別的專案的工作開在那個專案的 space，也可以等派出去的分頁做完，用 `node scripts/herdr/install-skill.mjs` 安裝。
- agent 在等人時，Herdr 面板會寫出原因：「在等你允許」「在問你問題」或「在等你登入」，不必切過去就分得出來；技能鈕開新分頁改用 `hc run`，分頁一建立就貼好標籤。

### 改善

- tasks 的指示會請 Agent 每個任務先寫短標題，再寫行為與驗證方式；Speclink Desktop 的任務列除了繁體中文，也認得日文（「検証：」）與英文（「Verify: 」）的標記，切成標題、內文與驗證。

## 0.19.0（2026-11-24）

### 新功能

- Herdr 視窗縮小、被完全蓋住或在別的桌面時，Herdr 面板不再向 CLI 重抓資料，視窗再出現時補抓一次；指令面板（`⌘⇧P`）也多了「Speclink：技能」與「Speclink：面板」兩項，兩者都需要 Herdr 0.1.18。

### 修正

- Agent 用規格語言寫變更的規格差異時，指向正式規格的需求與情境名稱會照正式規格的原文保留，變更的驗證不會因此失敗：`speclink instructions specs` 對每種規格語言都寫明哪些名稱照原文，ingest 的摘要也會逐一列出改掉的名稱（「舊名稱 → 新名稱」）；`speclink instructions` 收到不認得的產出物代號時，錯誤訊息會列出可用的代號，例如 `Use proposal, design, specs, tasks, or apply`。

## 0.18.0（2026-11-24）

### 新功能

- Speclink Desktop 會檢查圖示列上每個遠端專案的連線，包括還沒點開過的專案：啟動時、主視窗取得焦點時，以及之後每 60 秒；Server 連不上或登入失效時，專案方塊會亮琥珀點，系統匣也顯示同一個狀態，不必先點下去才知道。
- `@speclink/engine` 的 `skills.render` 多了 `gitHistory` 選項：宿主的 Agent 讀得到程式碼、但不能執行 git 時設 `gitHistory: false`，技能文字會要模型跳過 git 的步驟、照常讀程式碼。
- 在 Herdr 的終端機裡 Cmd+點變更或討論的路徑，會用 Speclink Desktop 開啟它的詳情頁；worktree 裡的路徑開主專案的頁面。需要 Herdr 0.1.17 以上。

### 修正

- Agent 寫變更的規格差異時會照 `spec_locale` 的語言寫：`speclink instructions specs` 的 `locale` 改為回報規格的語言（沒設定時是英文、`auto` 時跟著 `locale`），propose 與 ingest 技能照這個值寫；開了 `tdd` 或 `audit` 時，任務的指示也不再要 Agent 執行 `host.dispatch` 會拒絕的 `speclink instructions --skill`。
- 同時有本機規格資料夾與 remote 標記的資料夾，在 Speclink Desktop 選「繼續本機」開啟後，切回這個專案或重開 app 時不再變成錯誤態。
- 討論封存後，Herdr 面板不再把做那場討論的 agent 放在「討論中，還沒記錄」底下。

### 改善

- 讀 `speclink instructions specs --json` 的 `locale` 的程式，現在拿到的是規格的語言，不是專案的語言；其他產出物仍是專案的語言。

## 0.17.0（2026-11-23）

### 新功能

- `speclink list --archived --json` 會列出已封存的變更；`list` 與 `show` 帶 `--json --detail` 時多了建立的人、來源討論與進行中關卡的輪數，`review show` 與 `verify show` 帶 `--json --detail` 會輸出工單全文，討論的 `--json` 也多了轉出的變更 `promotedTo`，本機專案、遠端專案與 `host.dispatch` 都讀得到相同的資料。
- `@speclink/engine` 的 `skills.render` 多了 `skills` 與 `checkout` 兩個選項，宿主說明自己的 Agent 有哪些技能、有沒有程式碼的 checkout 後，技能開頭會多一段 `## Harness limits`；新增的 `agentToolDescription({ exclude })` 產生只列宿主開放的動詞的工具說明。
- `createHost` 多了 `reservedFieldPrefixes` 選項：以這些前綴開頭的自由欄位鍵只有宿主自己的程式寫得了，請求要設定或移除這種鍵時，在問 `beforeCommand` 之前就以 `field '<key>' is reserved by the host` 被拒絕。
- `@speclink/engine` 新增 `eventNames` 與 `eventResource`，宿主可以列出全部事件名稱、查出每一筆事件改到哪個變更或討論；一次提交同時改到變更與討論時（例如從討論建立變更、封存時連帶封存討論、廢棄變更），兩邊都會送事件，並新增 `discussion-unlinked` 與 `change-provenance-changed` 兩種事件。

### 修正

- 內嵌宿主的 HTTP 入口裡，讀取流程設定、規格內文、搜尋、看板順序、已封存的變更與文件、文件快照與 drift 的九條路由現在會先問 `beforeCommand`，掛鉤拒絕的身分不再拿得到內容，而是收到 409 與宿主給的原因。

### 改善

- 不相容的變更：`commandNames` 多了 `workspace-search`、`context-snapshot`、`get-board-order`、`spec-drift` 四個名稱，共 61 個；只放行已知名稱的 `beforeCommand` 要把它們加進權限表，否則 Speclink Desktop 的搜尋與看板順序、CLI 的文件快照與 `drift` 會收到 409。
- 不相容的變更：`skills.render` 遇到不認得的選項鍵會拋出錯誤，以前這種鍵會被默默忽略。
- 以整個物件比對 `discuss list`、`discuss show`、`discuss search` 的 `--json` 輸出，或嚴格比對事件名稱與個數的宿主程式要更新：討論的輸出可能多了 `promotedTo`，一次提交也可能多送幾筆事件。

## 0.16.0（2026-11-22）

### 新功能

- `@speclink/engine` 的 `host.importScope` 多了取代模式：`mode: 'replace'` 用一次提交讓已經有文件的範圍等於匯入包，`dryRun: true` 先列出會新增、更新與刪除的鍵、不寫入任何文件，宿主可以用它重新匯入 repo 的規格資料夾。
- `engine.exportScope()` 因為某個變更的產出流程或狀態檔而失敗時，Error 會指出是哪一個變更：新增原因代碼 `change_schema_unusable`，並多帶 `change` 與 `path` 兩個屬性；Speclink Desktop「遷移到 Server」的錯誤訊息也以變更名稱開頭。

### 修正

- 變更的 `.meta.yaml` 裡 `schema` 是空值（例如舊版工具留下的 `schema: ''`）時，改照預設的 `spec-driven` 執行，`show`、`status`、匯出與 Speclink Desktop 的「遷移到 Server」不再以 `Schema not found: Schema ''` 失敗，檔案內容也不會被改寫。

### 改善

- `host.importScope` 的回報在兩種模式都多了 `added`、`changed`、`removed` 三個鍵的清單，`beforeCommand` 收到的 `scope-import` 參數也多了 `mode` 與 `dryRun`；以整個物件比對的宿主程式要改成讀個別的欄位。
- SDK 文件補上用取代模式重新匯入規格資料夾、並保住宿主流程政策的範例，也說明儲存鍵的命名是契約、範圍摘要怎麼取得，以及匯出與匯入大約要多久。

## 0.15.0（2026-11-21）

### 新功能

- 遠端專案的存取被 Server 收回時（例如你被移出專案、或帳號被停用），Speclink Desktop 會在看板上方顯示紅色的「沒有存取權限」橫幅，專案圖示列與系統匣也會標示；已載入的內容仍可讀、寫入停用，存取恢復後自動復原。
- 專案註冊多個 repo 時，`speclink link`、`speclink init --store remote` 與 `speclink auth status` 不再被拒絕；沒有指名 repo 時，`link` 會提示加上 `--repo` 並列出專案的全部 repo。

### 修正

- Server 回 5xx 並說明原因時，CLI 會顯示 `server unavailable — <原因>`，Speclink Desktop 的離線橫幅也會顯示這個原因，不再只提示檢查連接網址。
- Server 回 403、404 這類 500 以下的錯誤時，Speclink Desktop 不再停在離線：這類回應表示 Server 還在服務，連線會回到正常。

### 改善

- `speclink auth status` 對金鑰圈裡的登入憑證改寫 `login session`，不再寫 `device login`，因為金鑰圈不記錄你用的是瀏覽器登入還是裝置登入。

## 0.14.0（2026-11-20）

### 新功能

- `@speclink/engine` 新增匯出 `commandNames`：執行前掛鉤會收到的全部命令名稱，可以用在測試裡檢查自己的權限對照表有沒有漏掉命令。
- `engine.exportScope` 與 `host.importScope` 失敗時，Error 可能多帶 `reason` 屬性，值是穩定的原因代碼（例如 `no_spec_folder`、`scope_not_empty`），宿主不必再比對訊息的開頭。

### 修正

- 內嵌宿主經 `host.dispatch` 執行 `new artifact` 與 `discuss promote` 時，`--json` 輸出的 `path` 改成儲存的鍵（`changes/<name>/…`），不再以 `speclink/` 開頭；CLI 的輸出不變。

### 改善

- `speclink workflow-config set --help` 的說明寫出空值會把 `locale` 與 `spec_locale` 設回未設定。
- SDK 文件與動詞契約文件列出 `--json` 輸出裡使用 snake_case 的欄位，這些欄位是凍結的契約，不會改名。

## 0.13.1（2026-11-20）

### 修正

- 匯入 `@speclink/engine` 的 TypeScript 專案現在能通過編譯：發佈的型別定義檔有一段註解提早結束，造成 91 個語法錯誤。

## 0.13.0（2026-11-19）

### 新功能

- `@speclink/engine` 新增宿主套件：用 `createHost` 把引擎內嵌進自己的後端，你用自己的資料庫實作列出、讀取、提交三個儲存函式，每次呼叫帶上身分與範圍。
- 宿主套件有兩個入口與兩個掛鉤：`host.handleRequest` 掛一條路由就能讓原版的 CLI 與 Speclink Desktop 連上來，`host.dispatch` 搭配現成的 `agentTool` 定義給你自己的 Agent 工具執行動詞；執行前掛鉤可以拒絕命令，提交後掛鉤只能旁觀。
- 新增 `runStoreConformance`：用和 Rust 實作同一組合格測試檢查你寫的三個儲存函式。
- 新增三個用 Rust 寫的儲存接口範例：SQLite、PostgreSQL 與檔案系統，三個都通過合格測試。
- 執行前掛鉤多了一個 `read` 函式：掛鉤可以先執行唯讀的動詞（例如 `show <變更> --json`）讀出資料，再決定放行或拒絕。
- 宿主可以匯出與匯入整個範圍：在程式裡呼叫 `host.exportScope` 與 `host.importScope`，或用 HTTP 入口的 `GET /export` 與 `POST /import`；匯入只進空的範圍，大小上限由宿主設定。
- `engine.exportScope()` 可以把本機專案做成匯入包，宿主的程式就能把本機專案搬進自己的儲存；匯出與 Speclink Desktop 的「遷移到 Server」遇到規格資料夾裡有符號連結時會中止。
- CLI 與 Speclink Desktop 支援瀏覽器登入：用戶端先問 Server 支援哪些登入方式，再依瀏覽器登入、裝置登入、存取金鑰的順序選用；存取金鑰改存進 OS 金鑰圈，登出會清掉該 Server 在本機的全部憑證。
- CLI 與 Speclink Desktop 改用作業系統的信任庫檢查 Server 的 TLS 憑證：組織自己的 CA 裝進作業系統後就能連線，憑證被拒絕時錯誤訊息會指出原因。
- 遠端專案執行 `speclink update` 時改向 Server 取得技能，技能會跟著 Server 的流程設定；CLI 的技能範本比 Server 舊時會提醒你更新。
- 內建的 AI 工具新增 pi 與 Cursor：`speclink init --tools pi` 把技能寫到 `.pi/skills/`（用 `/skill:speclink-*` 呼叫），`--tools cursor` 寫到 `.cursor/skills/`，Speclink Desktop 的工具選項也多了這兩個。
- 品質關卡可以依站與 AI 工具指定子代理的模型：在 `speclink/config.yaml` 加 `subagent_model` 區塊，或執行 `speclink workflow-config subagent-model review <工具> <模型>`；審查與驗證會寫明每一輪用的模型。
- Speclink Desktop 的專案設定新增「品質關卡 › 子代理模型」頁，可以替每一站、每個工具選擇或輸入模型。
- 新增 `speclink evidence show <變更>`，可以看變更的任務證據，封存後也讀得到；`speclink artifact cat` 讀得到已封存變更的文件；`speclink trace` 與 `speclink plan --strict-overlap` 在遠端專案可用。
- discuss、propose、ingest 三支技能改經動詞讀寫，規格在 Server 上時也能用；`speclink change rank` 在遠端專案可用。
- 其餘技能也改經動詞讀寫；`speclink update` 會依規格在不在 checkout 產生對應的技能檔，規格不在 checkout 的專案拿到的技能沒有規格檔的 git 步驟，baseline 與 manual 會說明原因後結束。
- 審查與驗證蓋章時會記下程式碼的 commit；新增 `speclink change landed <變更>` 回報變更的程式碼落在哪個 commit，`/speclink-commit` 與 `/speclink-worktree-merge` 會替你執行；Speclink Desktop 看得到遠端專案變更的審查與驗證狀態，帶著未結工單封存的變更不再顯示為通過。
- 變更與討論可以存你自己的鍵值欄位（例如工單編號）：用 `speclink change field set <變更> <鍵>=<值>`、`speclink discuss field set`，或建立時帶 `--field`，欄位會出現在 `--json` 輸出。
- 遠端專案的認領可以用 `speclink claim <變更> --release` 釋放；`claim` 多了 `--json`，`speclink show <變更> --json` 看得到認領的人。Node SDK 的 `dispatch(['claim', 名稱])` 回傳值改為 `{ change, claimedBy }`，不再是 `{ output }`。
- `speclink list --json --detail` 會替每個變更多帶出審查與驗證狀態、認領的人、分支與落地的 commit；經 `host.dispatch` 執行 `new change` 時不再印 `Path:` 行，因為內嵌的宿主沒有那個資料夾。
- 新增 `speclink language replace --stdin` 整份寫入詞彙表，以及 `speclink discuss restore <slug>` 把封存錯的討論搬回進行中；本機專案、遠端專案與內嵌的宿主都能用。
- 蓋章事件會帶 commit，流程設定的寫入會發出帶變動鍵的 `workflow-config-changed` 事件；Speclink Desktop 改連 Server 宣告的 SSE 網址（要和 Server 同一個 origin）；示範用 server 的 `events.heartbeat_secs` 設成 45 以上時會拒絕啟動。
- `speclink show <變更> --json --detail` 會帶出蓋章時記下的檔案指紋；`engine.exportScope()` 會拒絕沒有規格資料夾的目錄。
- Herdr mod 的技能跳窗新增「我的技能」頁，mod 也支援 Codex 與 Pi 的 agent。
- Herdr 面板裡，提案中而且已經有 agent 的變更也能選用 worktree 開工。
- 討論還沒寫下記錄時，Herdr 面板的討論卡會先列出正在討論的 agent。

### 修正

- Windows 上的用法訊息改為顯示程式名稱 `speclink`，不再是 `speclink.exe`。
- Herdr mod 跟上 Herdr 0.1.14 到 0.1.16。
- 指令裡的 `speclink` 帶路徑或存在變數裡時，Herdr 面板也認得出變更與討論。
- 寫完提案的 agent 在 Herdr 面板歸到它的討論，不再算在變更上。
- Herdr 面板的按鈕會寫出實際送出的技能。
- 在 Herdr 的頁籤列捲動不再切換頁籤。
- Herdr 面板卡片最後一列的底色不再蓋過圓角。
- Herdr 技能跳窗的英文提示縮短了，不再被截斷。
- Herdr mod 英文的「目前分頁」標籤改成大寫開頭。

### 改善

- 不相容的變更：`@speclink/engine` 的 `createEngine` 只接受本機專案資料夾；要把規格存進自己的資料庫，改用 `createHost` 與三個儲存函式。
- 不相容的變更：示範用 server（`speclink-server`）的儲存改用三個儲存接口範例，讀不到 0.12.0 或更早版本建立的資料；升級前先用舊版執行 `speclink-server backup`，再安裝新版、指向空的儲存並執行 `speclink-server restore`，新版遇到舊資料會拒絕啟動並印出這些步驟。
- Node SDK 的 `dispatch` 接受全部有引擎命令的動詞，解析與輸出和 CLI 是同一份；不認得的旗標與多餘的參數會被拒絕。
- 流程設定的寫入如果沒有改變任何值，不再重寫 `config.yaml`，也不同步技能。
- README 與使用者文件改以「把引擎內嵌進自己的系統」說明遠端專案的正式用法；官方 server 定位為示範與試用。

## 0.12.0（2026-11-05）

### 新功能

- `speclink plan` 會列出討論結論中尚未轉出的刀，`plan --json` 也多了 `unpromotedCuts` 欄位。
- 桌面 app 支援 `speclink://` 網址：其他程式可直接打開某專案的變更或討論詳情頁，app 沒在執行時會自動啟動；Windows、Linux 再次啟動 app 時，改為把已開的視窗帶到前景。
- 看板頁新增路線圖檢視：每一波一欄、畫出變更之間的依賴，並列出尚未轉出的刀與複製轉出指令的鈕，也能用 `speclink://roadmap` 網址直接打開。
- 新增 `speclink://project` 網址：桌面 app 會切到該專案並顯示看板，Herdr 面板的 Logo 用它切到目前 space 的專案。
- 新增 Herdr mod（`integrations/herdr/`）：用面板顯示目前專案的變更與討論，可停靠在視窗右邊一欄或開成浮動視窗，並跟著焦點所在的終端機切換專案，需要 Herdr 0.1.13 以上。
- 面板每一列依階段和章建議下一個技能，按一下就送給對的 agent，`⋯` 可展開這一列其他能用的技能，列上也會顯示審查與驗證的章，並在該收尾時建議 `worktree-merge` 或 `archive+commit`。
- 開工鈕會在目前的 space 開新 agent，有開 worktree 流程時先問要用 worktree 還是直接 apply；技能跳窗（`⌘⇧N`）可選技能與搭配的變更，再開新分頁或放到輸入框；列上的附加鈕會把名稱接到目前分頁的輸入框。
- 面板列上會顯示正在做該變更或討論的 agent 與狀態，點了就切過去，另有選用的 Claude Code hook 可追蹤手打的指令。
- Claude Code 的 `speclink-skills` 外掛會即時把目前的變更回報給 Herdr，面板就能保持同步。
- 停靠版面的左側欄也接上 Speclink：Spaces 清單依階段顯示變更數量，Agents 清單依 space 和狀態分組，並顯示階段與任務進度。
- 面板、技能跳窗與 Herdr 內建畫面都跟隨系統語言：中文系統用中文，其他系統用英文。
- 目前的 space 不是 Speclink 專案時，面板會顯示提示卡，按「初始化」就在新分頁執行 `speclink init`。

### 改善

- 討論詳情頁、`speclink plan` 與路線圖改用同一套方式判定分刀：以 `*`、`+`、編號起頭的列點與列點外的粗體段落不再算刀、會留在定案細節，連到舊版 server 時則不顯示分刀區段。

## 0.11.0（2026-10-27）

### 新功能

- 規格資料夾預設改為 `speclink/`、變更資料檔改為 `.meta.yaml`：既有的 `openspec/` 專案升級後執行 `speclink update` 就會搬過來（有其他 worktree 或未提交修改時會暫緩並說明原因，搬完要自己 commit，團隊成員請先升級再 pull），在 OpenSpec 專案執行 `speclink init` 會直接匯入，還沒搬的專案照常可用、只多印一行警告。
- 桌面 app 跟上規格資料夾遷移：開啟舊專案時，技能檔提示會寫明 `openspec/` 將改名為 `speclink/`，按下更新後搬好並照常自動更新；「啟用」OpenSpec 專案時會先匯入；設定頁與對話框都照專案實際使用的資料夾顯示路徑。
- 新增內建產出流程 no-spec-change（不改規格），給不改任何正式規格承諾行為的變更使用：沒有 delta 規格、`speclink validate` 不再警告缺少 delta、封存不必帶 `--skip-specs`，`/speclink-propose` 會替你判斷該用哪一個，`/speclink-verify` 會檢查這類變更真的沒改到承諾的行為。
- 新增 `speclink change schema <變更名> <產出流程>`，可以替還沒封存的變更換產出流程；不改規格的變更後來改到承諾的行為時，`/speclink-ingest` 會先切回 spec-driven 再補 delta 規格，`/speclink-verify` 的建議也會列出切換步驟，沒有 specs 這一步的變更也不會再被誤寫 delta 規格。
- 審查與驗證蓋章時會記下各自跑了幾輪，封存時會記下封存時間，變更的時間欄位改為帶時區的秒級時戳（輸出仍只顯示日期）；桌面 app 的已封存頁新增「流程成本」摘要，列出文件行數、任務數、建立到封存的天數與小時數，以及品質關卡輪數的中位數。
- `/speclink-quality` 在第一輪之前會先比對主分支：主分支改過本變更也改過的檔時，先停下來建議你 rebase，免得蓋章後章失效；repo 有 CI 時，收尾蓋章的選項會提醒你先等 CI 在所有平台通過。

## 0.10.0（2026-10-16）

### 新功能

- 每個技能都會請 agent 用你說話的語言跟你對話，apply、quality 這類長流程不再中途改講英文；locale 仍只決定文件與報告的語言，並擴及討論記錄、`/speclink-config` 寫入的 context 與 rules，以及 `/speclink-audit` 的報告（未設定 locale 時為英文），執行 `speclink update` 即可取得新的技能檔。

## 0.9.0（2026-10-15）

### 新功能

- 桌面 app 換上新的視窗外殼：左側是圖示列（每個專案一個方塊）加上專案欄，三個平台的標題列與麵包屑都由 app 自己畫，「新增 Workspace」改名為「新增專案」。
- 變更與討論的詳情從右側滑出面板改成佔滿主區的詳情頁：麵包屑或 Esc 回看板，看板的捲動、搜尋與篩選原樣保留，‹ n／m › 依看板順序切換上一筆、下一筆。
- 規格與已封存項目也改成佔滿主區的詳情頁，規格逐條需求分段呈現並附需求目錄與溯源；返回鈕、⌘[（Windows 與 Linux 為 Alt+←）與滑鼠側鍵都能回上一頁，macOS 也可以用觸控板兩指向右滑。
- 詳情頁改成手冊式三欄：左欄文件樹、中間閱讀卡、寬視窗時右欄本頁目錄，變更的動作移到標題列右端。
- 變更的六份文件換上各自的呈現方式：提案與設計逐段排版、任務分群成卡、delta 規格標出修改與移除、排程與工單加上數字磚與提示框，手動任務提示框只列還沒勾的項目，原始檔案一個字都不改。
- 討論的結論、討論過程、背景與衍生變更四份文件換上各自的呈現方式：結論拆成決定、分刀卡與否決列，討論過程變成時間軸，衍生變更依分刀分組。
- 規格詳情頁換上同一套三欄骨架，手冊頁的閱讀卡也對齊詳情頁。
- 設定改成設定模式：應用程式設定與專案設定各自在左欄列出分類、每類一頁，並新增淺色／深色／跟隨系統的外觀選項與自動檢查更新的開關。
- 專案設定的專案說明與產出規則改用有行號與上色的程式碼編輯器，專案說明可以切換編輯與預覽，⌘S 儲存。
- 設定新增「關於 Speclink」頁，提供版本資訊與一鍵複製、原始碼與回報問題連結和授權條款，macOS 選單的「關於 Speclink」直接開這一頁。
- macOS 有了跟著介面語言的原生選單列，提供開啟專案、切頁、搜尋看板、檢查更新等快捷鍵，設定頁新增「鍵盤快捷鍵」卡，列出你的平台實際生效的快捷鍵。
- Windows 的系統匣圖示左鍵改開與 macOS 相同的面板，右鍵保留原生選單。
- 專案可以在 openspec/config.yaml 寫下自己的審查規則與嚴重度，`/speclink-review` 依這些規則定級，`/speclink-config` 與桌面設定頁協助維護。
- 審查工單記下首輪套用的審查規則，桌面 app 的「審查」分頁顯示這次依哪些規則判定。
- `speclink init` 與 `speclink update` 可以選 GitHub Copilot，技能寫到 `.github/skills/` 並使用 Copilot 的叫用語法。
- 新增 Claude Code 外掛 speclink-skills（這個 repo 就是它的 marketplace）：彩色的技能列標出目前的步驟與變更，側邊面板分看板、討論、品質三分頁，在輸入框打 # 可以選取提案中的變更，終端機太窄時技能列改成三列。
- 更新日誌改成中英雙語：repo 有英文 CHANGELOG.md 與繁中 CHANGELOG.zh-TW.md，GitHub Release 說明英文在前、繁中收合，桌面 app 依介面語言顯示條目。
- Speclink 改用新的接合 S 標誌，並新增深色背景用的字標。
- server 後台拿掉右側抽屜：使用者與專案改成有自己網址、可以重新整理與分享的詳情頁，邀請、建立與更名改在畫面中央的對話框，邀請連結與金鑰明文直接顯示在對話框裡。

### 修正

- server 一律擋下 reader 角色的寫入（CLI 與桌面遠端看板都一樣），送出格式錯誤的內容時回 400 並說明哪裡不合格式，不再顯示伺服器內部錯誤。
- 英文介面的計數依數量用單數或複數（例如「1 scenario」），詳情頁狀態列的英文標籤不再壓到數值。
- 從系統匣開啟變更或討論時，主視窗上開著的對話框會先關掉，不再和詳情疊在一起。
- `/speclink-ingest` 的參數可以直接指定要更新哪個變更。

### 改善

- 桌面 app、server 後台與共用元件換上新的視覺風格：白底中性灰、細框、扁平的元件，markdown 也改用新的渲染器。
- 看板的欄與卡片換成白底細框的容器卡，搜尋框與篩選移到頁標題區，討論欄記住「已轉出」的展開狀態。
- 規格、已封存與手冊頁換成列式清單與換頁工具列，可以跳頁、選每頁筆數，每頁筆數在重新啟動後保留。
- 技能檔過期的提示改放在專案欄底部的提示卡，有新版本時圖示列出現更新鈕，點開就能下載與安裝。
- 系統匣面板換成與主視窗同一套白卡外觀。
- 系統匣面板把提案中、進行中、已就緒三個分區移到最前面，內容卡可以收合，macOS 的毛玻璃效果也回來了。
- 系統匣面板的已轉出討論改成獨立一張卡，與討論中的清單一眼分得開。
- 可點的元素有一致的游標與滑過回饋：桌面 app 維持箭頭並以底色提示可點，server 後台用手指游標，停用與唯讀的元素沒有滑過效果。
- 詳情頁的審查與驗證章籤只放在左欄狀態區的「品質關卡」列，不再在身分區重複出現。
- 閱讀卡的數字磚依格數平分整列，討論過程改成由新到舊排列。
- 任務文件的任務列依勾選狀態展開：沒勾的展開、勾完的收合。
- 討論詳情頁的步驟列與狀態籤同色同義，結論文件標出還沒轉出的刀。
- server 後台的外殼、頁標題與登入、初始設定、接受邀請、裝置登入四頁改成與桌面 app 相同的樣子。
- server 後台的列表頁、稽核紀錄與設定型頁改用桌面 app 的清單與設定元件，總覽頂端改成四格數字磚，撤銷鈕只在滑鼠移入該列時出現。
- 品質關卡每一輪只跑受影響的測試、三個子代理同時派出，每輪少等約 40 分鐘，worktree 合併後也不再每次被問 `--base`。
- 19 個技能依同一份跨模型的寫法規範重寫，規則更短、不重複，Claude、Codex 與 Copilot 的模型都更容易照做。
- `/speclink-config` 改用一張表確認全部政策，審查規則改成選用，並協助判斷一條規矩該放審查規則還是產出規則。
- 寫入審查規則時，技能檔比引擎舊會提醒你先更新，`--dry-run` 的差異只標出真的改動的行。
- README 改成英文為主的開源首頁，繁中版改名為 README.zh-TW.md，並新增 CONTRIBUTING、SECURITY 與 issue 範本。

## 0.8.0（2026-09-25）

### 新功能

- `speclink plan` 的波次改成只看宣告的依賴，兩個變更動到同一個 capability 不再把其中一個推到後面，沒有依賴的小變更可以馬上開工；兩個變更動到同一個 requirement 時，plan 改為標出封存順序（誰要等誰先封存）與同名衝突，archive 與 commit 技能封存前會提醒、封存後會點名排在後面的變更先對照正式規格重寫；沒有看板順序的變更改依被依賴數、任務數與建立時間排，新增的 `speclink change rank` 可以把變更排到另一個之前或之後，propose 與 ingest 收尾會替小而急的變更插隊；要用舊算法時加 `--strict-overlap`（只限本機）。
- 桌面 app 詳情面板的「排程」分頁改成波次、前置、重疊、封存順序四張卡片：是否被擋住改成前置卡上的徽章，重疊卡列出和哪個變更撞到哪個 requirement、雙方各做了什麼操作，封存順序卡列出封存時要排在誰後面，遇到同名衝突或互相等待時顯示警示；remote 專案也看得到同一份資訊，連到舊版 server 時前置卡會另列 server 依重疊判定的等待。

## 0.7.0（2026-09-22）

### 新功能

- 桌面 app 的變更詳情面板在審查或驗證進行中時，多出「審查」「驗證」分頁，直接看到工單裡卡了哪些 findings：每輪可收合、最後一輪展開，每條 finding 標嚴重度、路徑與描述，已接受的標「已接受」籤；工單蓋章或放棄後分頁自動消失。已封存的變更若曾審查或驗證未通過，也能看到帶走的工單。
- `/speclink-discuss` 寫結論時改用條列：Decision 一句定論起頭、其後一點一行，Rejected alternatives 與 Deferred 每項一行寫方案與理由，分幾刀轉出就每刀一個 bullet；桌面 app 的結論分頁因此不再出現整段長句。舊的討論記錄不會被改寫。

## 0.6.0（2026-09-17）

### 新功能

- `speclink plan` 會算出所有未封存變更的執行順序：分成一波一波（同一波可以並行），列出每個變更被誰擋住，並指出下一個可開工的變更；`speclink change depends` 可以宣告「這個變更要等哪些變更先做完」，apply 技能開工前會先看 plan、被擋住就停下，propose 收尾會把判定出的依賴落檔。
- 桌面 app 的看板、系統匣與詳情面板都照 plan 的順序排列：卡片標出波次、被擋住的變更變淡，詳情面板新增「排程」分頁可以查看與增減前置，拖排不能跨越宣告的依賴，依賴成環時看板會提示。
- remote 模式也有同一套執行順序：server 提供 plan 與前置寫入，桌面連 server 的看板、系統匣與 CLI 的 remote 模式行為與本機一致；排程分頁新增前置的候選改取自該變更所在的名冊，worktree 內的變更不會再選到被引擎拒絕的名字。
- 封存完成後，archive 與 commit 技能會提示「下一個可開工」的變更；commit 技能的「先封存再一起提交」子流程補上封存前的順序建議與手冊過期提醒。
- apply-with-worktree 建 worktree 之前先以 plan 守門：多個變更名時分出可並行與須等前置的，被擋住的變更不會留下空 worktree；ingest 收尾會重判本變更的依賴並落檔。
- `/speclink-discuss` 開場偵察納入進行中變更的 delta 規格：假設清單會標出「進行中變更 X 將改動」哪些需求，避免討論建立在正被改掉的規格上；`speclink list --json` 每筆變更多帶 delta 的 capability 清單。

### 修正

- 技能檔提示（指令檔過期、缺失或較新）出現時，看板、規格頁、手冊頁與已封存頁不再被視窗底緣裁掉，每欄捲到底可以看到最後一張卡與沉底的換頁控制列。
- macOS 從系統匣面板點變更列喚起主視窗後，hover、游標樣式與提示文字不再全部失效；面板會先收合再顯示主視窗。
- 用 Yarn 全域安裝 CLI 時保留轉接檔，安裝後可正常執行；Homebrew formula 的校驗值改自 npm registry 取回，重跑發版不會與 registry 脫節；install.sh 在 musl Linux 上說明只支援 glibc。

## 0.5.0（2026-09-14）

### 新功能

- Release 頁從 21 個檔收成 6 個：macOS 一個 universal dmg 同時跑 Apple Silicon 與 Intel、Windows 安裝器、Linux 兩種架構的 AppImage，加上自動更新用的 .app.tar.gz 與 latest.json；CLI 改由 npm 單一來源供給——`npm i -g @speclink/cli` 裝到的是原生執行檔，Homebrew 與 `install.sh` 抓的是同一份套件，無圖形介面的 Linux 也能 curl 一行裝好；Linux 桌面版不再出 .deb，既有 .deb 使用者請移除後改裝 AppImage。
- 桌面 app 的視窗回到前景時會重新檢查更新，長時間開著 app 也能發現新版本，不必再到設定頁手動按「檢查更新」。

## 0.4.0（2026-09-13）

### 新功能

- 一份討論分多刀轉出變更時，最後一刀帶 `--last`（`discuss promote`、`new change --from-discussion`、`discuss seal` 都收），最後一個變更封存後討論記錄自動隨行封存，不用再手動跑 `speclink discuss archive`。

### 改善

- 封存後合併的規格在繁中統一叫「正式規格」，與變更裡的「delta 規格」成對；桌面 app 的規格頁、手冊、README 與文件同步改字，英文維持 specs。

## 0.3.0（2026-09-11）

### 新功能

- 每個 release 版本都有白話的更新日誌：repo 新增 CHANGELOG.md，桌面 app 更新後首次啟動會彈出「X.Y.Z 更新內容」，之後也能從設定頁的「更新日誌」再看一次。
- `speclink validate` 提早抓出封存時會被拒收的 delta（目標需求不存在、撞名、少宣告移除的 scenario），不用做到封存才發現。
- 手冊頁的出處可以只錨定規格裡的一段需求，別段的封存不會再把整頁標成「可能過期」；重生後內文沒變的頁只換時戳。
- `/speclink-improve` 新增第六條摩擦訊號：資料夾與模組的分組整理有了自己的准入判準。

### 修正

- `speclink analyze` 收斂四條誤報：design 標題不再要求整串抄進 tasks，REMOVED 區塊不再要求 scenario；四個面向的規則正式寫進規格。
- 用 `--hold` 保留在途的討論，轉出下一刀時不再被清掉旗標、也不會被連帶封存；看板上與「已轉出」的討論分開呈現，收尾由 `speclink discuss archive` 明示解除。
- `speclink archive --mark-tasks-complete` 遇到結構不合法的變更時，封存被拒也不會再把 tasks.md 全勾。
- 討論記錄的狀態改寫只動 frontmatter，內文出現相同字串不再被誤改；封存時對 meta 損壞的在途變更改成保守處理，討論不會被誤掃進封存區。
- 發版流程對剛上架的 npm 套件改成輪詢查詢，不再因 registry 延遲可見而誤判失敗。

## 0.2.0（2026-09-08）

### 新功能

- 新增 `/speclink-manual` 技能：一句話就能從正式規格生成 wiki 式的新人手冊，或讓 AI 在對話中帶你導覽系統。
- 桌面 app 新增「手冊」頁：側欄樹、搜尋與上一頁／下一頁由手冊頁自動推導，可能過期的頁面會標示出來。
- 新增 `speclink trace` 動詞與 `/speclink-trace` 技能：沿「規格 → 變更 → 討論 → 程式碼」回答某個功能怎麼來的、為什麼這樣設計。
- 新增 `speclink discuss search`：依關鍵字找出封存討論裡的定案；discuss 與 improve 技能開場會先查舊討論，不再重提已否決的方向。
- 討論可用 `discuss conclude --hold` 保留在途，一份討論可以分期轉出多個變更。
- 討論的生命週期改由結論決定：還沒寫結論的討論不會被連帶封存，看板也分得出「已轉出但未結論」的討論。
- 桌面 app 的「新增 Workspace」記住最近開過的 workspace，分頁關掉之後也能一鍵再開。
- 桌面 app 設定頁新增「產出流程」頁籤：檢視、切換、fork、建立與刪除產出流程。
- 桌面 app 的規格、變更與討論抽屜的溯源籤都可以點：規格 → 變更 → 討論三跳閉環。
- 遠端模式的認領真正落盤：桌面遠端看板可以認領變更，並看到是誰在做。
- 遠端模式勾任務時，觸及檔案的證據會保存到 server，之後 drift、commit 與封存溯源都查得到。
- `@speclink/engine` 發布到 npm：不用自備 Rust 工具鏈，就能把引擎接進自己的腳本。
- Node SDK 的 createEngine 可以注入操作者身分並提供蓋章動詞，多人系統的章不再匿名。
- 新開 capability 時擋下重複命名並建議近似名，不會再產出兩份語意重複的規格。

### 修正

- `speclink init --force` 切換工具時會清掉前一個工具的技能目錄；技能檔過期提示也涵蓋自訂描述子。
- 手冊頁的「可能過期」判定改比到時戳，封存後立刻重生的手冊不再被誤標。
- 討論記錄內文含「## 」開頭的行時，輪次不再錯亂，也不會被誤當成結論。
- 遠端模式的審查與驗證改讀 server 上的證據，不再因本機沒有證據檔而卡住要求手動輸入。
- baseline 技能會套用 config.yaml 裡的 specs 產出規則。
- 遠端看板補齊建立者、開工歸屬、capability 清單與已轉出討論的分區。
- 系統匣面板的變更列補上 worktree 標記。
- 品質關卡的章支援非 UTF-8 的範圍檔。

### 改善

- onboard 技能改名為 baseline（`/speclink-baseline`），與 OpenSpec 的 Onboard 區隔。
- 技能收尾的交棒句更清楚：propose 後盤點執行順序、apply 後可以直接封存、worktree 收尾列出 `/speclink-quality`、archive 後提醒提交。
- 技能路由改由 description 與交棒句承載，不再注入 marker。
- discuss 技能流程重寫：先讀正典再偵察、依需求清晰度分流、多需求討論有固定慣例。
- 內建產出流程收斂為單一正典，驗證強度對齊 OpenSpec。
- apply 指令的 payload 直接帶 TDD 與 audit 的有效值，舊的政策鍵不再相容。
- 桌面「新增 Workspace」的來源卡改稱「Server」，去掉品牌前綴。
