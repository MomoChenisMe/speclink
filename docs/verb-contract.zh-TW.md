# 動詞與旗標契約

**繁體中文** · [English](verb-contract.md)

## <a id="audience"></a>這份文件給誰

要自己寫用戶端、把 Speclink 內嵌進自己的系統，或想用 HTTP 直接接 Speclink 的開發者看這份。只用桌面 app 或 CLI 的話可以跳過，日常操作看[完整 SDD 工作流](workflow.zh-TW.md)就夠。

這份文件回答四件事：

- CLI 的每個動詞在本機專案與遠端專案能不能用、輸出哪裡不同。本機專案的文件存在 repo 裡的 `speclink/`（或舊版建立的 `openspec/`）。遠端專案的文件由一台 Server 持有，`.speclink.yaml` 有 `remote:` 區段。下文的「本機模式」「遠端模式」指 CLI 在這兩種專案裡的行為。
- 落地回報、自由欄位與 evidence 這幾個動詞怎麼用，`--json` 多了哪些欄位。
- 遠端 HTTP API 的共同規則、錯誤碼與全部端點。
- 需要送 body 的端點，請求與回應長什麼樣子。

這些端點由宿主套件的 HTTP 入口提供。內嵌了引擎的宿主把請求交給入口，就有同一組端點。官方的示範用 server（`speclink-server`）用的是同一套宿主套件，所以 CLI 與 Speclink Desktop 對兩者的用法相同。怎麼把入口接進自己的後端，見 [Node SDK 的「服務 CLI 與 Speclink Desktop」](sdk-node.zh-TW.md#http-entry)與 README 的[把 Speclink 內嵌進你的系統](../README.zh-TW.md#embedding)。

這份文件與正式規格有出入時，以正式規格為準：

- [動詞契約正式規格](../speclink/specs/verb-contract/spec.md)
- [用戶端協定正式規格](../speclink/specs/client-protocol/spec.md)

啟動示範用 server、建立存取金鑰（PAT）的步驟見 [Remote 入門](remote-getting-started.zh-TW.md)。

## <a id="mode-assignment"></a>動詞的模式歸屬

除了下表「只限本機」與「只限遠端」兩列，其他動詞在本機專案與遠端專案都能用。

| 歸屬 | 動詞 | 在不支援的模式下執行 |
| --- | --- | --- |
| 只限本機 | `demo` | 遠端模式直接拒絕、非零結束，連一個請求都不送（離線也一樣拒絕） |
| 只限遠端 | `claim`（含 `--release`） | 本機模式直接拒絕、非零結束，stderr 說明這個動詞需要遠端專案 |
| 兩種模式都可用 | `list`、`show`、`validate`、`analyze`、`drift`、`trace`、`plan`（含 `--strict-overlap`）、`change`（`depends`、`schema`、`rank`、`landed`、`field`）、`archive`、`discard`、`artifact`、`evidence`、`language`、`status`、`instructions`、`new`、`workflow-config`、`task`、`in-progress`、`discuss`、`review`、`verify` | 不適用。遠端模式只讀寫 Server，不會偷偷改用本機檔案 |
| 不分模式 | `init`、`update`、`link`、`unlink`、`auth`、`schemas`、`templates`、`feedback`、`schema`、`config`、`completion` | 不適用。這些動詞不讀寫規格文件 |

`demo` 只限本機，因為它把示範變更寫進本機的規格資料夾。`claim` 只限遠端，因為「認領」記錄的是團隊裡誰在做這個變更，本機專案沒有這個狀態。

`trace`、`change rank` 與 `plan --strict-overlap` 在遠端專案由 Server 執行，輸出和本機相同：

- `trace`：Server 用同一份引擎組出溯源鏈（`GET /trace/{capability}`）。
- `change rank`：順序寫進 Server 的看板順序（`POST /changes/{name}/rank`）。
- `plan --strict-overlap`：Server 算出嚴格重疊的計畫（`GET /plan?strictOverlap=true`）。

連到還沒有這些路由的舊版 Server 時，三者都以非零結束。`trace` 與 `change rank` 得到 404。`plan --strict-overlap` 的回應少了 `strictOverlap` 標記，CLI 會說明這台 Server 不支援，不會把一般的計畫當成嚴格重疊的計畫印出來。

有五個子指令要讀你電腦上的 git 與工作目錄：`drift`、`review prepare`、`review scope`、`verify scope`、`review carry`。用 CLI 在遠端專案的 checkout 裡執行，五個都可用；`review carry` 要 Server 支援，見[在遠端專案](#review-carry-remote)。沒有 checkout 的宿主經呼叫入口（`host.dispatch`）執行它們會被拒絕。帶 `--skill` 的 `instructions` 印的是引擎內建的技能文字，經呼叫入口同樣被拒絕，所以被拒絕的一共六個。Node SDK 的 `createEngine` 在有程式碼的資料夾裡執行：這六個它和 CLI 一樣都可以執行，規格在那個資料夾或在 Server 都一樣。所以規格在 Server 的宿主，可以在有程式碼的那台機器上用 `createEngine` 連到 Server，見[規格在 Server、程式碼在本機](sdk-node.zh-TW.md#remote-specs)。它的回傳值見[`createEngine` 在專案資料夾裡做的事](sdk-node.zh-TW.md#checkout-verbs)。見專案能力狀態的[已知缺口](product-status.zh-TW.md#known-gaps)。

**CLI 與 `createEngine` 的行為變更：** 下列動詞會拒絕不是變更名稱的名稱：exit code 是 1，什麼都不寫。

- `review prepare`、`review scope`、`verify scope`、`task done`、`task undone`、`discuss link`、`discuss seal` 拒絕路徑，也就是含 `/`、`\`、`:` 或 `..` 的名稱，訊息是 `invalid change name: <名稱>`。`review add-round`、`review stamp` 等工單動詞本來就這樣做。以前路徑指到存在的資料夾時，CLI 會照樣執行：`review prepare` 可能把快照寫到專案外面，`task done` 可能改到已封存的變更。路徑什麼都指不到時，訊息和以前相同，例如 `change not found: <名稱>`。
- `review` 與 `verify` 的全部動詞拒絕空字串、`.` 與 `archive`，訊息是 `change not found: <名稱>`。以前這些名稱指到放全部變更的資料夾，或封存資料夾。

這幾條規則不影響遠端專案：Server 沒有資料夾。遠端專案裡含特殊字元的名稱見下面。

**遠端專案的行為變更（不相容）：** `artifact cat`、`new artifact`、`task done`、`task undone` 沒有寫變更名稱，也沒有進行中的變更時，現在和本機相同：把 `Error: No active changes. …` 印到 stderr，以 1 結束。以前把那句話印到 stdout、以 0 結束，腳本會把它當成文件內容，或以為任務勾好了。只查看的動詞（例如 `status`）不變，照舊印出那句話、以 0 結束。

沒有進行中的變更、文件種類也寫錯時，例如 `artifact cat notes`，現在印的是上面那一句，和本機相同。`new artifact spec` 沒有寫 capability 的名稱時，現在也印出和本機相同的訊息。

**遠端專案的行為變更（不相容）：** 含 `/`、`?`、`#` 或 `%` 的名稱現在只代表它自己。Server 收到你寫的那個名稱，找不到，CLI 以 1 結束，和本機相同。以前這種名稱會變成網址的一部分，可能指到別的東西：`speclink discard "demo#x"` 會丟棄變更 `demo` 並回報成功。正常的變更、討論與 capability 名稱沒有這些字元。

## <a id="output-differences"></a>兩種模式的輸出差異

兩種模式都可用的動詞，給人看的輸出（含 `--no-color`）應該一字不差。已知的差異只有下表。

| # | 動詞 | 遠端模式的不同 |
| --- | --- | --- |
| 1 | `new change` | 不印 `Path:` 行（Server 上的路徑對你沒有意義） |
| 2 | `list` | 不出現 worktree 標示（worktree 屬於本機 checkout） |
| 3 | `status --schema` | 拒絕；schema 由 Server 的工作流設定決定 |
| 4 | `workflow-config` | 文件標籤固定是 `config.yaml` |
| 5 | `discuss promote` | 不印 `Path:` 行，也不印它下一行的提示 |
| 6 | `instructions --schema` | 拒絕，原因同第 3 項 |
| 7 | `archive` | 一次只封存一個；`--all` 或多個名字會被拒絕。在 `speclink/<變更>` 分支的 worktree 裡，兩種模式都拒絕封存，但訊息寫的原因不同：本機是解封存用的備份會跟著 worktree 消失，遠端是程式碼還沒回到主分支，變更就在 Server 上結案。Server 上的封存不留本機備份，所以不印 `Snapshot created for unarchive support.`。`--skip-specs`、`--no-validate`、`--mark-tasks-complete` 的效果和本機相同，舊版 Server 例外，見[下面的說明](#remote-archive-flags)。封存之前，CLI 會拿章涵蓋的檔和你的 checkout 比對，見[遠端封存與章](#remote-archive-stamps) |
| 8 | `new artifact`，文件已經存在而沒有帶 `--force` | 說內容在你讀取之後改變了，請重新讀取。本機說檔案已經存在，請加 `--force`。兩種模式都以 1 結束，什麼都不寫 |
| 9 | `new artifact` 與 `discuss new` 成功時 | 印 Server 上的文件名稱，例如 `specs/auth`；本機印這台電腦上的檔案路徑 |
| 10 | `new change`，名稱已經存在或不合格 | 說伺服器無法使用，並請你檢查連線網址，但真正的原因是名稱；本機會說出真正的原因。兩種模式都以 1 結束，什麼都不建立 |

正式規格的差異清單有六項：第 1–5 項，加上第 7 項的本機備份那一行。第 7 項的其他內容也由正式規格規定。其餘（第 6、8、9、10 項）是目前程式的實際行為，正式規格還沒列入。

<a id="remote-order"></a>**清單的順序相同。** `list`、`validate`（一次驗多個變更）與「有多個變更，請指定」的訊息，兩種模式都預設依最近修改排列；`list --sort` 的三種值也都有作用。遠端的修改時間是 Server 收到寫入的時間，不是檔案的時間。舊版 Server 沒有回報修改時間，這時依名稱排列。

<a id="remote-preflight"></a>**開工前的檢查相同。** `instructions apply --json` 的狀態是 `ready` 時，兩種模式都帶 `preflight`：提案列出而這個 checkout 沒有的檔案，以及變更放了幾天。遠端看的也是執行指令的那個 checkout 裡的檔案。提案寫的是網路路徑（例如 `//主機/資料夾/檔案.md`）時，遠端不去那台主機查，直接算缺少。

<a id="remote-worktree-policy"></a>**切換 worktree 政策的步驟相同。** `workflow-config set worktree <值>` 在兩種模式都先檢查、再寫入、最後同步這個 checkout 的技能檔。遠端有兩點要知道：

- 只看得到這個 checkout 的 worktree。別人的 checkout 還有 worktree 開著時，不會擋下 `false`；別人的技能檔要等那個 checkout 執行 `speclink update` 才會跟著改。
- 舊版 Server 不提供技能時，改用 CLI 內建的範本，並在 stderr 說明。這份範本不產生兩支 worktree 技能。

<a id="remote-archive-flags"></a>有兩個動詞的旗標要 Server 認得才有效果。連到舊版 Server 時：

- **`archive` 帶 `--skip-specs`、`--no-validate` 或 `--mark-tasks-complete`**：CLI 不送出封存，以 exit code 1 結束，訊息寫出你帶的旗標與「這台 Server 不支援」。變更與正式規格都不變。不帶這三個旗標的封存照常可用。
- **`new artifact spec` 沒有帶 `--new`**：舊版 Server 不檢查 capability 名稱，照樣建立。新版 Server 和本機一樣拒絕沒有收錄的名稱。`speclink validate` 對近似的名稱仍會警告。

<a id="remote-archive-stamps"></a>**遠端封存與章。** Server 沒有程式碼，看不出檔案在蓋章後改過。CLI 手上有 checkout，所以由它在送出封存之前比對：

- 章涵蓋的檔內容不同或已經不在時，`archive` 以 exit code 1 結束，不把封存送到 Server。stderr 的文字和本機相同，會點名那個檔與要重跑的關卡。
- 檢查的順序和本機相同：未結的工單、沒做完的任務、失效的章。`--carry-review` 與 `--carry-verify` 照舊能帶著未結的工單封存。`--mark-tasks-complete` 不會略過章的檢查。
- 章記下的 commit 不在你這份 checkout 的歷史裡時，stderr 多一行寫出那個 commit。常見的原因是章是同事蓋的，而你還沒有拿到他的程式碼：先把 checkout 更新到最新，再封存一次。
- 兩站都沒有章時，不比對任何檔。
- 在沒有程式碼的資料夾封存已蓋章的變更會被拒絕，因為章涵蓋的檔不在那裡。沒有程式碼的人用 Speclink Desktop 或內嵌引擎的宿主封存。
- 舊版 Server 可能不回報關卡的狀態。這時 CLI 照常封存，並在 stderr 說明沒有比對程式碼。
- Server 不認得已蓋章變更的 schema 時，說不出章涵蓋哪些檔。`archive` 以 exit code 1 結束，不送出封存。先用 `speclink change schema` 把變更換成 Server 認得的 schema，再封存一次。
- 沒有 checkout 的入口只檢查任務：`host.dispatch`、`host.handleRequest` 與 Speclink Desktop。它們沒有檔案可以比對。

**行為變更：** 以前遠端的封存不比對檔案，沒有人檢查過的程式碼也能結案。

`--json` 的欄位集合與欄位名稱是凍結的契約：不改名、不刪除既有欄位。欄位名稱大多是 camelCase；少數在這條規則之前就有的欄位是 snake_case，[下表](#snake-case-fields)列出全部。工單原文不會出現在不帶 `--detail` 的任何 `--json` 輸出裡；只有 `review show --json --detail` 與 `verify show --json --detail` 以 `content` 帶出它（見[工單全文](#ticket-detail)）。新欄位只會以選填的方式加入，名稱是 camelCase，見[下一節](#verb-reference)。

### <a id="snake-case-fields"></a>snake_case 的欄位

下列 `--json` 欄位的名稱是 snake_case。它們和 camelCase 的欄位一樣屬於凍結的契約：名稱維持不變，不會改成 camelCase，也不會消失。其他動詞沒有 snake_case 的欄位。

| 動詞 | snake_case 的欄位 |
| --- | --- |
| `task done`、`task undone` | `task_id`、`task_desc` |
| `discuss archive` | `archived_to` |
| `analyze` | `change_id`、`artifacts_analyzed`、`artifacts_missing`、`finding_count`，以及每一條發現的 `summary_msg`、`recommendation_msg` |
| `drift` | `change_id`、`last_commit`、`commits_since_created`、`broken_anchors`、`tasks_maybe_resolved`、`tasks_blocked_external`、`spec_assumptions`、`total_score`、`primary_recommendation`、`contributes_to_total` |

## <a id="verb-reference"></a>動詞、旗標與 `--json` 欄位

這一節列出認領、共用詞彙文件的寫入、討論搬回、落地回報、自由欄位與 evidence 的動詞、`auth login` 的登入方式旗標，以及 `list --json` 與 `show --json` 的選填欄位。除了 `auth login` 與 `claim`（它們只用在遠端專案），這些動詞與旗標在本機專案與遠端專案都能用，輸出相同。每個動詞都接受 `--no-color`。

### `speclink evidence show <變更>`

印出這個變更每個已完成任務動到的檔案。這份記錄由 `speclink task done` 寫入，`evidence show` 只讀不寫。

- `<變更>` 先找在途的變更；沒有時找已封存的變更。已封存的變更可以寫帶日期的封存名稱，也可以只寫變更名稱（取最新封存的那一筆）。
- 旗標：`--json`。
- 變更存在但沒有任何記錄：印一行說明，exit code 是 0。名稱找不到：非零結束。
- `--json` 的欄位：

| 欄位 | 內容 |
| --- | --- |
| `change` | 變更名稱 |
| `archivedAs` | 帶日期的封存名稱；只有記錄來自已封存的變更時才出現 |
| `entries` | 每筆一個任務：`taskId`、`taskDesc`、`touchedFiles`、`recordedAt`，以及有值才出現的 `actor`、`repo`、`headCommit` |
| `files` | 全部任務動到的檔案，去重複並排序 |

### `speclink claim <變更>`

記下「這個變更我在做」，別人就不會重複開工。只有遠端專案有認領；本機專案會拒絕這個動詞，帶不帶 `--release` 都一樣。

- 旗標：`--release`、`--json`。
- 不帶 `--release` 是認領。同一個人重複認領照樣成功、不重寫；別人已經認領時以非零結束，stderr 寫出持有人。
- `--release` 是釋放認領。釋放之後，任何人都可以再認領。
- **有寫入權限的人都可以釋放，不必是認領的人。** 引擎不管誰可以釋放。「只有認領的人可以釋放」這類規則由宿主自己加，寫在執行前掛鉤（`beforeCommand`）裡，見 [Node SDK 的範例](sdk-node.zh-TW.md#release-hook)。
- 釋放成功時輸出 `✓ Released claim on change: <變更> (was claimed by <持有人>)`。
- 對沒有被認領的變更執行 `--release` 不是錯誤：輸出 `Change '<變更>' is not claimed — nothing to release`，什麼都不寫，exit code 是 0。
- `claim --json` 輸出 `{"change":"add-login","claimedBy":"Demo <demo@example.com>"}`。
- `claim --release --json` 輸出 `{"change":"add-login","released":true,"previousHolder":"Demo <demo@example.com>"}`。變更本來就沒有被認領時，`released` 是 `false`。`previousHolder` 只在釋放前的認領有寫持有人時出現。
- 認領被拒絕、變更不存在、在本機專案執行，都以非零結束。訊息寫到 stderr，stdout 沒有 JSON。
- 在 Node SDK，`dispatch(['claim', name])` 現在回傳 `--json` 的物件，和其他有 JSON 形式的動詞一樣。`claim` 有 JSON 形式之前，它回傳 `{ output }`；讀 `output` 的宿主要改讀 `claimedBy`。

掛鉤收到的釋放，命令名稱是 `claim-release`，變更名稱在 `params.name`。這個名稱不是 `claim`：只擋 `claim` 的掛鉤擋不到釋放。只讓認領的人與管理者釋放的掛鉤，見 [Node SDK](sdk-node.zh-TW.md#release-hook)。

要知道誰認領了一個變更，讀 `speclink show <變更> --json` 的 `claimed`，見[下面的欄位說明](#verb-reference)。

### `speclink language replace --stdin`

把 stdin 的內容整份寫成專案的共用詞彙文件（`LANGUAGE.md`）。文件不存在時建立，存在時整份取代，不做合併。

- 旗標：`--stdin`（必填）、`--json`。沒有 `--stdin` 是用法錯誤。
- 要改一個詞條：先用 `speclink language show` 讀出全文，修改後整份寫回。讀出、修改、寫回之間不要隔著其他步驟。
- 取代成功時輸出 `✓ Replaced the LANGUAGE document`。這次呼叫建立了原本不存在的文件時，輸出 `✓ Created the LANGUAGE document`。
- `--json` 輸出 `{"created":true}`。`created` 表示這次呼叫是否建立了原本不存在的文件。
- 內容是空的或只有空白時拒絕，以非零結束，文件不變。訊息寫到 stderr，stdout 沒有輸出。
- 有寫入權限就能用，不需要改工作流政策的權限。
- 掛鉤收到的命令名稱是 `language-replace`。`params` 只有內文的位元組數（`bytes`），沒有內文。成功後的事件是 `language-replaced`。
- 連到還沒有這個端點的舊版 Server 時以非零結束，訊息說明這台 Server 不支援這個動詞。

### `speclink discuss restore <slug>`

把已封存的討論記錄搬回進行中。用在討論封存錯了的時候，例如最後一刀的旗標下錯，記錄跟著變更一起被封存。

- 旗標：`--json`。
- 同一個 slug 有多份封存時，搬回最新的一份，也就是 `speclink discuss show <slug>` 讀到的那一份。其他的留在封存。記錄的內容不變。
- 成功時輸出兩行：`✓ Restored discussion: <slug>` 與 `  From: <封存時的檔名>`。
- `--json` 輸出 `{"slug":"board-search-bar","restoredFrom":"2026-11-10-board-search-bar.md"}`。
- 同一個 slug 已經有進行中的記錄時拒絕；沒有封存的記錄時回報找不到。兩種情況都以非零結束，什麼都不寫。
- 搬回不改記錄的內容，保留旗標也不會補回來。搬回之後接著做原本被擋住的那一步：再轉出一個變更，或繼續討論。
- 繼續討論、轉出變更、`discuss link` 與 `discuss seal` 遇到已封存的討論時，錯誤訊息會指向這個動詞。
- 掛鉤收到的命令名稱是 `discuss-restore`，slug 在 `params.slug`。成功後的事件是 `discussion-restored`。
- 連到還沒有這個端點的舊版 Server 時以非零結束，訊息說明這台 Server 不支援這個動詞。

### `speclink discuss set-cut <slug> <刀編號> <變更>...`

改寫結論裡某一刀的變更名稱。用在一刀轉出時用了別的名稱的時候：提案時變更改了名，或一刀拆成了好幾個變更。`speclink plan`、討論回應的 `cuts` 與 Speclink Desktop 的刀卡，只看那一刀列點粗體裡的名稱（``**cut 3 `name-a`**``）在不在 `promoted_to`，來判斷這一刀有沒有轉出。粗體裡寫的不是實際的名稱時，這一刀會一直被列為尚未轉出。

- 參數：討論的 slug、結論裡寫的刀編號（例如 `"cut 3"`、`"第 2 刀"`、`刀二`；不分英文大小寫、忽略空白，所以 `cut3` 也指同一刀），以及一個以上的變更名稱。旗標：`--json`。不讀 stdin。沒有給任何變更名稱是用法錯誤。
- 拿掉那一刀粗體裡原有的變更名稱，在粗體尾端依序寫入給定的名稱；重複的名稱只留第一個。刀編號、範圍句與粗體之後的文字都不變。名稱原本寫在粗體之後的刀，執行後名稱會進到粗體裡。兩個被拿掉的名稱之間只有標點與空白時，這段也一併拿掉：``**cut 2 `a`、`b`**`` 改成 x、y 之後是 ``**cut 2 `x` `y`**``。但拿掉會改變刀的編號、範圍句或說明時，這段會留著。
- 記錄的其他部分不變：frontmatter（含 `status`、`hold`、`promoted_to`）、Context、各輪與結論的其他行。不寫任何變更的 metadata，所以不會把變更標成待重新反映。不要為了改名稱重新下結論：重新下結論會把這份討論轉出、還在進行中的每一個變更都標成待重新反映。
- 名稱不必已在 `promoted_to`：可以先寫好名單，再逐一建立變更；`speclink plan` 會列出還沒轉出的名稱。
- 有寫入時輸出兩行：`✓ Set cut 3 of discussion talk-a: b, c, d` 與 `  Was: name-a`。粗體裡原本沒有名稱時，第二行是 `  Was: (none)`。粗體裡已經是同樣的名稱、同樣的順序時，不寫入，只輸出一行 `✓ cut 3 of discussion talk-a already lists: b, c, d`。輸出不隨 `locale` 改變。
- `--json` 輸出 `{"slug":"talk-a","cut":"cut 3","changes":["b","c","d"],"previousChanges":["name-a"],"unpromoted":["c","d"],"changed":true}`。`cut` 是結論裡刀編號的原文；`previousChanges` 是執行前粗體裡的名稱（沒有時是空陣列）；`unpromoted` 是 `changes` 中不在 `promoted_to` 的名稱；`changed` 表示有沒有寫入。
- 以下情況拒絕、什麼都不寫，以非零結束：變更名稱不是 kebab-case；討論不存在；討論已封存（訊息指向 `speclink discuss restore <slug>`）；結論裡沒有這個編號的刀（訊息列出結論裡有的刀）；有兩把刀是這個編號；那一刀的列點在結論裡出現不只一次（抄在圍欄或 HTML 註解裡的也算）；那一刀的列點不是能原地改寫的頂層 `- ` 行（例如刀寫在 `**Decision**:` 那一行，或行內夾了 HTML 註解）。訊息走 stderr。
- 掛鉤收到的命令名稱是 `discuss-set-cut`，`params` 有 `slug`、`cut` 與 `changes`。有寫入時的事件是 `discussion-cut-set`，內容有 `slug` 與 `cut`。
- 連到還沒有這個端點的舊版 Server 時以非零結束，訊息說明這台 Server 不支援這個動詞。

### `speclink change landed <變更>`

回報這個變更的程式碼落在哪個 commit。

- 旗標：`--commit <sha>`、`--branch <名稱>`、`--json`。
- 不帶 `--commit` 時，CLI 用目前 checkout 的 HEAD。不在 git checkout 裡又沒帶 `--commit`，就以非零結束。
- `--branch` 會取代變更上記錄的分支；不帶就不動它。
- **它只記錄，不檢查。** 引擎存下 commit、分支（有給時）、回報的時間與回報的人，不讀 git，也不查這個 commit 存不存在、在不在主分支。「沒有落地就不能封存」這類規則由宿主自己加，寫在執行前掛鉤（`beforeCommand`）裡。
- `--commit` 只看形狀：7 到 64 個十六進位字元。分支名稱是 1 到 255 個字元，不含空白與控制字元。形狀不對就拒絕，什麼都不寫。
- 重複回報會覆寫上一次的記錄。變更還在提案中也可以回報，階段不會因此改變。
- `--json` 輸出 `{"change":"add-login","commit":"<sha>","branch":"speclink/add-login"}`；`branch` 只在這次有帶 `--branch` 時出現。

`commit` 與 `worktree-merge` 兩支技能會在提交或合併之後替你執行它，見[工作流](workflow.zh-TW.md#commit)。

### <a id="review-carry"></a>`speclink review carry <變更>`

分支追上主分支（rebase）之後，核對兩道品質關卡的章還算不算數，能沿用就更新章。審查與驗證共用這一個指令。

- 用法：`speclink review carry <變更> --base <rev> --stamped <rev> [--json]`。不讀 stdin。`--base` 是主分支在合併前的 commit，`--stamped` 是分支在 rebase 前的 commit，兩個都必填。
- 在 rebase 之後的分支上執行。`--base` 要是 HEAD 的祖先，章涵蓋的檔都要已經提交。
- 章涵蓋的每個檔得到四種判定之一：

  | `status` | 意思 |
  | --- | --- |
  | `unchanged` | 內容和蓋章時相同 |
  | `rechecked` | 內容變了，而這一站未結的工單檢查過這個檔 |
  | `sameEdit` | 主分支也改過這個檔，而這個變更對它增刪的每一行都和蓋章時相同，變的是主分支的部分 |
  | `changed` | 內容變了，而且不屬於上面兩種，要先複查 |

  清單也會列出章沒有涵蓋的檔：這個變更在 rebase 之後改到、蓋章時卻沒改的檔，例如主分支把檔案改了名。這種檔對每個有章的站都是 `changed`，直到那一站的工單檢查過它。規格資料夾裡的檔，以及 `task done` 從不記錄的檔，不會列入。

- 結果看 `state`：

  | `state` | exit code | 寫入 |
  | --- | --- | --- |
  | `unchanged` | 0 | 不寫任何東西 |
  | `carried` | 0 | 有章的站一次更新：章記下目前的內容、commit 與沿用的時間，未結的工單用掉、輪數加進章裡。蓋章的時間與蓋章的人不變 |
  | `needsRecheck` | 1 | 不寫任何東西。stderr 逐站列出要複查的檔 |

- `--json` 輸出如下。`stations` 只列有章的站，順序是審查在前；`needsRecheck` 時同一份 JSON 仍印在 stdout：

  ```json
  { "change": "add-login", "state": "carried", "stations": [{ "station": "review", "files": [{ "path": "src/login.rs", "status": "sameEdit" }] }] }
  ```

- 以下情況拒絕、什麼都不寫，以非零結束，訊息走 stderr：變更不存在；兩站都沒有章；還有程式任務沒做完，或任務總數和蓋章時不同；未結的工單最後一輪還有必須修的發現；`--stamped` 那個 commit 上的內容不是蓋章的內容；章涵蓋的檔還沒提交；`--base` 或 `--stamped` 找不到對應的 commit，或以 `-` 開頭；`--base` 不是 HEAD 的祖先；專案根目錄不是 git checkout；核對檔案期間，變更的 metadata 或工單被別的寫入改了（重跑一次即可）。**行為變更：** 最後一種是新的，以前這個動詞可能蓋掉那次寫入。

<a id="review-carry-remote"></a>在遠端專案：

- 章與工單在 Server，檔案與 commit 取自你的 checkout。判定、輸出與 exit code 和本機專案相同。
- 結果是 `unchanged` 或 `needsRecheck` 時，CLI 不送出寫入。
- 核對檔案期間有人改了章或工單時，Server 拒絕寫入，什麼都不變，訊息請你重跑這個動詞。metadata 的其他改動（例如自由欄位）不會擋下它，也會保留。
- 寫入途中斷線時，CLI 無從得知有沒有寫成，stderr 會說明。Server 恢復後，把 `--stamped` 改成 `HEAD` 再執行一次：結果是 `unchanged` 或 `carried` 就表示章已經沿用；被拒絕的話，用原本的 `--stamped` commit 重跑。
- 舊版 Server 不支援。CLI 在讀 git 之前就說明並以 exit code 1 結束；合併之後要重跑有章的關卡。

`worktree-merge` 技能在合併前替你執行它，見[合併後章還算不算數](workflow.zh-TW.md#stamps-after-merge)。

### 自由欄位：`change field` 與 `discuss field`

自由欄位是你自己的鍵值資料，例如對應的工單編號。Speclink 只存不讀：沒有任何動詞會依欄位改變行為。不要把密碼或金鑰放進去。

| 動詞 | 做什麼 |
| --- | --- |
| `speclink change field set <變更> <鍵>=<值>...` | 設定變更的一個或多個欄位 |
| `speclink change field unset <變更> <鍵>...` | 移除變更的欄位 |
| `speclink discuss field set <討論代號> <鍵>=<值>...` | 設定討論的一個或多個欄位 |
| `speclink discuss field unset <討論代號> <鍵>...` | 移除討論的欄位 |

- 四個動詞都接受 `--json`。
- `set` 的值是第一個 `=` 之後的全部文字。一次給多組時，全部寫入或全部不寫。
- `unset` 一個不存在的鍵不算錯誤。
- 鍵：小寫英文字母開頭，之後是小寫字母、數字、`_`、`.`、`-`，最長 64 個字元。
- 值：單行文字，最長 1024 個位元組，不含控制字元。值一律是字串。
- 每個變更或討論最多 32 個鍵。
- 變更或討論不存在、鍵或值不合規則、超過 32 個鍵：非零結束，什麼都不寫。已封存的變更與討論不能改欄位。
- `--json` 輸出寫入後的全部欄位：`{"change":"add-login","fields":{"ticket":"PROJ-1"}}`；討論的鍵名是 `discussion`。

建立時就帶上欄位，用 `--field <鍵>=<值>`（可以重複）：

```bash
speclink new change add-login --field ticket=PROJ-1 --field source=portal
speclink discuss new "看板搜尋列" --field owner=alice
```

欄位和建立在同一次寫入。連到還不認得自由欄位的舊版 Server 時，建立照樣成功、欄位被忽略，CLI 會印一行警告。

### `auth login` 的登入方式旗標

`speclink auth login` 不帶旗標時，先問 Server 支援哪些登入方式（`GET /api/speclink/v1/auth-methods`），再依固定順序選第一個：瀏覽器登入、裝置登入、存取金鑰。Server 沒有宣告時，照舊先試裝置登入。四個旗標用來指定方式：

| 旗標 | 做什麼 |
| --- | --- |
| `--browser` | 用 Server 宣告的登入服務，在瀏覽器登入。Server 沒有宣告瀏覽器登入時非零結束 |
| `--device` | 用一組代碼授權這台裝置 |
| `--pat` | 貼上一把存取金鑰 |
| `--token-stdin` | 從 stdin 讀存取金鑰，給 CI 與腳本用 |

登入的完整步驟見 [Remote 入門](remote-getting-started.zh-TW.md#cli)。

### <a id="status-json"></a>`speclink status --change <change> --json`

報告有 `changeName`、`schemaName`、`isComplete`、`applyRequires` 與 `artifacts`。每份文件依序有 `id`、`outputPath`、`status`、`required`，被擋住時最後多 `missingDeps`。鍵照報告的順序輸出，不照字母排序。

`required` 是布林值。文件在流程定義的 `applyRequires` 裡，或是其中某一份文件的前置（沿流程定義的 `requires` 一路往回推）時是 `true`，其餘是 `false`。它只由流程定義決定，寫了文件之後值也不變。內建的兩個流程裡 `design` 是 `false`：

| 流程 | `true` | `false` |
| --- | --- | --- |
| `spec-driven` | `proposal`、`specs`、`tasks` | `design` |
| `no-spec-change` | `proposal`、`tasks` | `design` |
| 自訂流程 | `applyRequires` 與它們的全部前置 | 其餘文件 |

自訂流程的 `applyRequires` 是空的時，每份文件都是 `false`。

本機專案、連到遠端的 CLI 與宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）對相同的資料給出相同的 `required`。舊版 Server 不送 `required`，這時文件項目沒有這個鍵，指令照常成功。人眼輸出（不帶 `--json`）不顯示 `required`。

```json
{
  "changeName": "add-demo",
  "schemaName": "spec-driven",
  "isComplete": false,
  "applyRequires": [
    "tasks"
  ],
  "artifacts": [
    {
      "id": "proposal",
      "outputPath": "proposal.md",
      "status": "done",
      "required": true
    },
    {
      "id": "design",
      "outputPath": "design.md",
      "status": "ready",
      "required": false
    },
    {
      "id": "specs",
      "outputPath": "specs/**/*.md",
      "status": "done",
      "required": true
    },
    {
      "id": "tasks",
      "outputPath": "tasks.md",
      "status": "done",
      "required": true
    }
  ]
}
```

### `list --json` 與 `show --json` 新增的欄位

下列欄位除了 `show --json` 的 `completedTasks` 與 `totalTasks` 以外都是選填的：變更一定有這兩個鍵；選填的欄位沒有值時整個鍵不出現，所以沒有用到這些功能的專案，除了這兩個鍵以外，輸出和以前逐位元相同。

`speclink list --json` 的每個變更一定有 `completedTasks`、`name`、`status` 與 `totalTasks`；摘要不是空字串時才有 `summary`。每個變更新增的欄位：

| 欄位 | 內容 |
| --- | --- |
| `deltaCapabilities` | 這個變更的 delta spec 的 capability 名稱，依名稱遞增。變更有 delta spec 時才出現。舊版 Server 不送這個欄位時，鍵不出現，指令不失敗 |
| `created` | 建立日期，格式 `YYYY-MM-DD` |
| `modifiedAt` | 這個變更底下的文件最後一次被修改的時間，RFC 3339 的 UTC 時間。儲存答不出來時不出現。本機專案的值取自檔案時間，checkout 或複製也會改到它，只適合拿來估「閒置多久」 |
| `fields` | 自由欄位 |

`status` 只有兩個值：至少有一個任務而且全部勾完時是 `done`，其他情況是 `in-progress`。`status` 是 `done` 的變更，`--detail` 的 `stage` 一定是 `ready`。要分出「還沒開工」和「做到一半」，請看 `stage`。

不帶 `--detail` 的 `list --json` 沒有品質關卡的欄位，遠端專案也一樣。

#### <a id="list-detail"></a>`speclink list --json --detail`

`--detail` 讓每個變更多帶出它記下的狀態：兩個品質關卡、認領、分支、落地、建立的人與來源討論，以及階段、提案 Why 的第一行、開工日、建立者的識別、就緒日與設計文件裡還沒決定的問題數。這樣一次呼叫就能回答「哪些變更已經通過審查」「我認領了哪些」。

- `--detail` 只能和 `--json` 一起用，也不能和 `--archived` 一起用。`speclink list --detail` 會以用法錯誤結束：exit code 不是 0、訊息在 stderr、stdout 沒有輸出。經呼叫入口（`host.dispatch`）執行時，錯誤代碼是 `invalid_argv`。
- 不帶 `--detail` 時，`list --json` 的輸出和以前逐位元相同。
- `--detail` 不改變原有的欄位與項目的順序。和 `--specs` 一起用時，它替 `specs` 區段的每一項多加幾個鍵，見 [`speclink list --specs --json --detail`](#list-specs-detail)。

除了 `stage`，下面每個鍵都只在變更有那一筆記錄時出現：

| 欄位 | 什麼時候出現 | 內容 |
| --- | --- | --- |
| `stage` | metadata 讀得出來的每個變更 | `proposed`、`in-progress` 或 `ready`，和 `plan --json` 對同一個變更的 `stage` 相同。這個值不經 `plan` 計算，所以宣告的依賴成環、`plan` 失敗時照樣有值 |
| `whyExcerpt` | 提案第一個 `## Why` 段落裡有一行有內容 | 那一行的原文（去掉前後空白），不截斷。空行、`#` 開頭的行（例如 `### 子標題`）與 HTML 註解（`<!--` 開頭的行到第一個含 `-->` 的行）不算內容；第一個 Why 段落沒有內容時，後面的 `## Why` 不遞補。`summary` 照舊截到 30 個字元 |
| `startedAt` | metadata 記下了開工 | 開工日期，格式 `YYYY-MM-DD` |
| `createdById` | metadata 記下了建立者的識別 | 原樣。經宿主套件建立的變更記著呼叫者的識別；本機 CLI 建立的變更沒有。讀得到專案的人都看得到它，所以宿主不要拿機密的值當識別 |
| `readyAt` | metadata 記下了就緒時間，而且這個變更目前至少有一個任務、全部勾完 | 任務全部完成的日期，格式 `YYYY-MM-DD`。`task done` 勾完最後一個任務時記下，而且先記下時間、再寫回任務清單：記不下來時任務不會被勾上，重試會再記一次。取消勾選不清掉記錄，但這時鍵不出現。直接編輯 tasks.md 勾完不會記下 |
| `review`、`verify` | 這個關卡有未結的工單，或已經蓋章 | 和下面 `show --json` 的同名物件相同：已蓋章的關卡在章有記錄時帶 `outstanding`、`stampedAtTime` 與 `carriedAt`，不帶 `scope` 與 `missing`。進行中的關卡（`inProgress`）另有 `rounds`：工單目前的輪數 |
| `claimed` | 有人認領了這個變更 | 和下面 `show --json` 的同名物件相同：`by`，以及認領時有記下才出現的 `byId` 與 `at` |
| `branch` | 開工或落地回報時記下了分支 | 分支名稱 |
| `landed` | 有落地回報 | 只有 `commit`。要看回報時間與回報的人，請用 `show --json` |
| `createdBy` | metadata 記下了建立的人 | 建立的人，照 metadata 記的原樣 |
| `fromDiscussions` | 這個變更由討論轉出 | 來源討論的 slug，順序和 `show --json` 的 `fromDiscussions` 相同 |
| `openQuestions` | 設計文件有 `## Open Questions` 段落 | 設計文件裡還沒決定的問題數：第一個 `## Open Questions` 段落裡最上層清單項目的數量。最上層的清單項目是行首沒有空白或 tab，並且以 `- `、`* `、`+ ` 開頭，或以一到九位數字接 `.` 或 `)` 再接一個空白開頭的行。巢狀的子項目、圍欄程式碼區塊裡的行與 HTML 註解裡的行不算。圍欄程式碼區塊與 HTML 註解裡的標題不開始段落。下一個以 `## ` 開頭的行結束這個段落。引擎不判讀項目的文字：清單項目 `- 無。` 算 1，一句話 `無。` 是 0。所以 0 表示這個段落沒有清單項目；鍵不出現表示沒有設計文件、設計文件沒有這個段落，或 metadata 損壞。標題要照原樣用英文寫，並且從行首開始：翻譯過的標題與縮排的標題都認不到。這個鍵只回數量，問題的文字從 `show --json` 的 `design` 鍵讀 |

```json
{
  "changes": [
    {
      "completedTasks": 5,
      "name": "add-login",
      "status": "done",
      "totalTasks": 5,
      "created": "2026-11-01",
      "review": { "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab" },
      "verify": { "state": "inProgress", "rounds": 1 },
      "claimed": { "by": "Demo <demo@example.com>", "byId": "u_42", "at": "2026-11-18T10:00:00+08:00" },
      "branch": "speclink/add-login",
      "landed": { "commit": "0123456789ab" },
      "createdBy": "Demo <demo@example.com>",
      "fromDiscussions": ["login-flow"],
      "whyExcerpt": "登入需要第二道規則，才能擋下重複送出的請求。",
      "stage": "ready",
      "startedAt": "2026-11-01",
      "createdById": "u_42",
      "readyAt": "2026-11-02",
      "openQuestions": 0
    },
    { "completedTasks": 0, "name": "add-search", "status": "in-progress", "totalTasks": 3, "created": "2026-11-10", "stage": "proposed", "openQuestions": 2 }
  ]
}
```

- 同樣的資料在本機專案、遠端專案與 `host.dispatch` 會得到相同的鍵與值。本機專案沒有認領，所以不會出現 `claimed`。
- 在遠端專案，CLI 用一次 `GET /changes` 的回應組出這些鍵，不會對每個變更另外發請求。
- 鍵不出現，代表這個變更沒有那一筆記錄。舊版 Server 不提供其中一些欄位，這時對應的鍵同樣不出現，指令不會失敗。請不要把缺少 `review` 或 `verify` 讀成「這個關卡沒跑過」。
- metadata 損壞的變更帶 `metaError`，這些鍵一個都沒有。
- 清單不判斷蓋章之後檔案有沒有再改過。`review` 與 `verify` 只反映記下的狀態，和 `show --json` 相同。
- `claimed.byId` 與 `createdById` 是宿主給這個人的識別。讀得到這個專案的人都看得到它們。
- 舊版 Server 不送 `stage`、`whyExcerpt`、`createdById`、`readyAt` 與 `openQuestions`，這時這些鍵不出現，指令不失敗。`show --json` 用已經讀到的設計文件算出 `openQuestions`，不必等 Server 升級。
- 工單解析不了的關卡沒有 `rounds`，清單照常成功。不送 `rounds` 的舊版 Server 給的是 `{ "state": "inProgress" }`。
- 經 `host.dispatch` 執行時，`--detail` 會讀未結的工單來數輪數，也會讀設計文件來數待決問題：全部合成一次儲存讀取；沒有任何變更有未結的工單或設計文件時不多讀。

#### <a id="list-specs-detail"></a>`speclink list --specs --json --detail`

和 `--specs` 一起用時，`--detail` 讓每一份正式規格多帶出一小段摘要：

- 這份規格是做什麼的
- 它有幾條需求
- 上次是哪一個變更改的

列出正式規格的宿主畫面因此不用把每一份規格全文讀回來。

| 欄位 | 型別 | 什麼時候出現 | 內容 |
| --- | --- | --- | --- |
| `requirementCount` | 整數 | 每一份規格都有 | 這份規格裡以 `### Requirement:` 開頭的行數。規格文件讀不到時是 0 |
| `purposeExcerpt` | 字串 | `## Purpose` 段落有一行有內容 | `## Purpose` 段落第一個非空行的原文（去掉前後空白），不截斷。段落到下一個以 `## ` 開頭的行為止。封存流程寫進新規格的佔位文字會原樣出現，沒有另外的鍵標示它 |
| `lastChange` | 字串 | 規格有一段 `@trace`，同時有 `source` 與以日期開頭的 `updated` | 最後一個新增或修改這份規格的需求的變更名稱 |
| `lastChangeDate` | 字串 | `lastChange` 出現時 | 那一次更新的日期，格式 `YYYY-MM-DD` |

```json
{
  "specs": [
    {
      "id": "auth",
      "lastChange": "add-sso",
      "lastChangeDate": "2026-11-20",
      "path": "specs/auth",
      "purposeExcerpt": "登入與工作階段的行為契約。",
      "requirementCount": 2
    }
  ]
}
```

- `lastChange` 與 `lastChangeDate` 取自規格內文的 `@trace` 註解：封存時，每一條新增或修改的需求後面都會寫下一段 `@trace`。指令取 `updated` 最新的那一段。兩個鍵同時出現，或同時不出現。
- 這兩個鍵不是取自檔案或儲存的修改時間，所以匯入、複製或 clone 之後值不變。
- 只刪除需求的變更不留 `@trace`，所以它不會成為 `lastChange`。
- `updated` 可能只有日期，也可能是完整時間。指令先比日曆日（前 10 個字元），同一天再比整個值；兩段的值相同時，保留文件裡先出現的那一段。`lastChangeDate` 是字面上的前 10 個字元，不做時區換算。
- 沒有值的鍵不出現，不會是 `null` 或空字串。
- 不帶 `--detail` 時，每一項只有 `id` 與 `path`；`list --specs --json` 與 `list --specs` 的輸出和以前逐位元相同。
- 可以同時給 `--changes`：`speclink list --specs --changes --json --detail` 有兩個區段，兩個都是詳細輸出。
- `id`、`path` 與項目的順序，帶不帶 `--detail` 都相同。
- 遠端專案裡，CLI 用 `GET /specs` 的那一份回應組出這些鍵，不會對每一份規格另外發請求。舊版 Server 不送這些欄位時，四個鍵（含 `requirementCount`）都不出現，指令不失敗。
- 經 `host.dispatch` 執行時，全部規格文件合成一次儲存讀取。

#### <a id="list-archived"></a>`speclink list --archived --json`

`--archived` 改成列出已封存的變更，最新的在前。顯示封存區的宿主畫面因此能用動詞讀到它。

- `--archived` 只能和 `--json` 一起用，也不能和 `--specs`、`--changes`、`--detail` 一起用。`speclink list --archived` 與例如 `speclink list --archived --json --detail` 會以用法錯誤結束：exit code 不是 0、訊息在 stderr、stdout 沒有輸出。經 `host.dispatch` 執行時，錯誤代碼是 `invalid_argv`。
- 輸出是 `{ "archived": [ … ] }`，沒有 `changes` 也沒有 `specs`。沒有任何已封存的變更時是 `{ "archived": [] }`。
- 項目依 `datedName` 由大到小排列，`--sort` 不影響這個順序。
- 不帶 `--archived` 時，`list` 與 `list --json` 的輸出和以前逐位元相同。

| 欄位 | 什麼時候出現 | 內容 |
| --- | --- | --- |
| `datedName` | 一定出現 | 封存後帶日期的名稱，例如 `2026-11-22-add-two` |
| `date` | 一定出現 | `datedName` 開頭的日期，格式 `YYYY-MM-DD`；名稱沒有日期時是空字串 |
| `name` | 一定出現 | 去掉日期的名稱；名稱沒有日期時等於整個 `datedName` |
| `reviewOutcome`、`verifyOutcome` | 一定出現 | `none`、`stamped` 或 `notPassed`，和 [`GET /archived`](#archived-items) 相同 |
| `tasksTotal`、`tasksDone` | 封存的文件有任務清單時，兩個都出現 | 任務總數與已勾選的任務數 |
| `createdBy` | metadata 記下了建立的人 | 建立的人 |
| `createdById` | metadata 記下了建立者的識別 | 原樣 |
| `fromDiscussions` | 這個變更由討論轉出 | 來源討論的 slug |
| `deltaCapabilities` | 封存的文件裡有 delta spec | capability 名稱，依名稱遞增 |
| `fields` | 這個變更有自由欄位 | 自由欄位 |
| `whyExcerpt` | 封存的提案第一個 `## Why` 段落裡有一行有內容 | 那一行的原文（去掉前後空白），不截斷。規則和 [`list --json --detail`](#list-detail) 的同名鍵相同，所以同一個變更封存前後的值相同 |

```json
{
  "archived": [
    {
      "createdBy": "Ann <ann@example.com>",
      "date": "2026-11-22",
      "datedName": "2026-11-22-add-two",
      "deltaCapabilities": ["auth"],
      "fromDiscussions": ["two"],
      "name": "add-two",
      "reviewOutcome": "stamped",
      "tasksDone": 3,
      "tasksTotal": 3,
      "verifyOutcome": "stamped",
      "whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"
    },
    { "date": "2026-11-10", "datedName": "2026-11-10-old-one", "name": "old-one", "reviewOutcome": "none", "verifyOutcome": "none" }
  ]
}
```

- metadata 解析不了的已封存變更照常列出：沒有 `createdBy`、`createdById`、`fromDiscussions`、`fields`，兩個結局以「沒有章」判定。它照樣帶 `whyExcerpt`，因為這個鍵只取自提案。`list --json --detail` 不一樣：metadata 損壞的變更沒有 `whyExcerpt`。
- 已封存的變更沒有提案、提案沒有 `## Why` 段落，或第一個 Why 段落沒有內容時，`whyExcerpt` 不出現。值是提案的原文，不隨 `locale` 設定改變。
- 要讀已封存變更的文件，用 `speclink artifact cat <文件> --change <datedName>`，例如 `speclink artifact cat specs/auth --change 2026-11-22-add-two`。
- 同樣的資料在本機專案、遠端專案與 `host.dispatch` 得到相同的項目。遠端專案的 CLI 用一次 `GET /archived` 的回應組出輸出。不送 `deltaCapabilities` 或 `whyExcerpt` 的舊版 Server，項目沒有那個鍵，指令不失敗。連不到 Server 或登入失效時，和 `list --json` 相同地失敗。
- 經 `host.dispatch` 執行時，`beforeCommand` 收到的命令名稱是 `list`，參數裡 `archived` 是 true。這份清單對儲存的成本是一次列出封存區加一次讀取，全部已封存變更的提案也在那一次讀取裡。

`speclink show <變更> --json`：

| 欄位 | 內容 |
| --- | --- |
| `review`、`verify` | 審查站與驗證站的狀態。`state` 是 `inProgress`（有未結的工單）或 `stamped`（已蓋章）。已蓋章時另有 `stampedAt`（蓋章的日期，`YYYY-MM-DD`）、`rounds`、`tasksTotal`，以及章有記錄才出現的 `stampedBy`、`stampedWith`、`commit`、`outstanding`、`stampedAtTime`、`carriedAt`。`outstanding` 是蓋章時最後一輪還留著的必須修的發現數（CRITICAL／WARNING），大於 0 代表這個章是帶 `--accept` 蓋的。`stampedAtTime` 是蓋章的時間，RFC 3339、帶時區、到秒。`carriedAt` 是章在合併時沿用的時間（見 [`review carry`](#review-carry)），RFC 3339、帶時區；沒有沿用過就不出現，`stampedAt` 與 `stampedAtTime` 仍是當初蓋章的時間。`commit` 是蓋章時 checkout 的 HEAD，沿用時改記沿用當下的 HEAD；CLI 只在工單 Scope 聯集的每個檔在 HEAD 上的內容都和工作目錄相同時才記下它，所以先蓋章、之後才 commit 的章沒有 `commit`。這些記錄之前蓋的章沒有 `outstanding`；蓋章時間只記了日期時沒有 `stampedAtTime`。`missing`（蓋章時已不在的檔）只在帶 `--detail` 時出現，見[下方](#show-detail)。沒有工單也沒有章的站，整個鍵不出現 |
| `branch` | 開工時記下的分支，或落地回報給的分支 |
| `landed` | 落地記錄：`commit`、`at`（回報時間，RFC 3339），以及有回報人時才出現的 `by` |
| `claimed` | 認領記錄：`by`（認領的人），以及有記錄才出現的 `byId`（認領人的識別）與 `at`（認領的時間，照變更資料記的原樣）。沒有被認領的變更，整個鍵不出現。連到不提供識別與時間的舊版 Server 時，只有 `by` |
| `fields` | 自由欄位 |
| `stage`、`whyExcerpt`、`startedAt`、`readyAt` | 規則和 [`list --json --detail`](#list-detail) 的同名鍵相同，值也相同。`stage`、`whyExcerpt` 與 `readyAt` 由輸出裡的 `proposal` 與 `tasks` 全文算出，所以沒有任務清單的變更 `stage` 是 `proposed`。metadata 損壞時這三個鍵不出現 |
| `createdBy` | metadata 記下的建立者；沒有記錄時不出現 |
| `createdById` | 建立者的識別，規則和 `list --json --detail` 的相同 |
| `openQuestions` | 規則和 [`list --json --detail`](#list-detail) 的同名鍵相同，值也相同，由輸出裡的 `design` 全文算出，帶不帶 `--detail` 都有。`show` 以名稱讀到的已封存變更照同一規則。正式規格沒有這個鍵。metadata 損壞時不出現。遠端專案的 CLI 用已經讀到的設計文件算出它，不另外發請求，也不必等 Server 升級 |
| `completedTasks`、`totalTasks` | 已勾的任務數與任務總數，數法和 `list --json` 對同一個變更的數法相同。變更一定有這兩個鍵，帶不帶 `--detail` 都有，metadata 損壞時也有；沒有任務清單的變更是 0 與 0。正式規格沒有這兩個鍵。遠端專案的 CLI 用已經讀到的任務清單算出它們，不另外發請求 |

```json
{
  "name": "add-login",
  "review": { "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab" },
  "verify": { "state": "inProgress" },
  "branch": "speclink/add-login",
  "landed": { "commit": "0123456789ab", "at": "2026-11-03T10:10:00+08:00", "by": "Demo <demo@example.com>" },
  "claimed": { "by": "Demo <demo@example.com>", "byId": "u_42", "at": "2026-11-18T10:00:00+08:00" },
  "fields": { "ticket": "PROJ-1" },
  "stage": "ready",
  "whyExcerpt": "登入需要第二道規則，才能擋下重複送出的請求。",
  "startedAt": "2026-11-01",
  "readyAt": "2026-11-02",
  "openQuestions": 0,
  "completedTasks": 5,
  "totalTasks": 5,
  "createdBy": "Demo <demo@example.com>",
  "createdById": "u_42"
}
```

這是刻意的輸出變更：每個 `show --json` 都多出 `stage`，有記錄時多出其他鍵。變更的 `show --json` 也都多出 `completedTasks` 與 `totalTasks`，這同樣是刻意的變更，既有的鍵與值不變。人眼的 `show` 不變。

上面的範例省略了 `schema`、`proposal`、`tasks` 等既有欄位。`tasks` 是 tasks.md 的全文，一個任務行怎麼切成標題、內文與驗證，見[任務行的切分](#task-line-shape)。自由欄位也出現在 `discuss list --json`、`discuss show --json` 與 `discuss search --json` 的討論資訊裡。

#### <a id="show-detail"></a>`speclink show <變更> --json --detail`

`--detail` 帶出每個章的範圍：蓋章時涵蓋的每個檔的路徑與指紋；也帶出未結工單的輪數。宿主因此能比對正式分支上的檔案和通過關卡的檔案，squash 或 rebase 換掉 commit 編號之後也一樣。

- `--detail` 只能和 `--json` 一起用。`speclink show <變更> --detail` 以用法錯誤結束：非零 exit code、stderr 的訊息指出 `--json`、stdout 沒有輸出。經 `host.dispatch`、掛鉤的 `read` 與 `engine.dispatch` 執行時，錯誤代碼是 `invalid_argv`。
- 已蓋章的關卡（`state` 是 `stamped` 的 `review` 或 `verify`）另有 `scope`：陣列，每個檔一項 `{ "path", "hash" }`，順序照記錄的順序。`path` 是相對 repo 根目錄、以正斜線分隔的路徑；`hash` 是蓋章時的指紋（小寫十六進位）。沒有記下任何指紋的章是 `"scope": []`。
- 已蓋章的關卡在章記下至少一個蓋章時已不在工作目錄的檔時，另有 `missing`：相對 repo 根目錄、以正斜線分隔的路徑陣列，順序照記錄的順序。沒有這種檔時不出現這個鍵，不會輸出空的 `missing`。不帶 `--detail` 的 `show --json` 與 `list --json --detail` 不帶 `missing`，和 `scope` 同一條規則。
- `scope` 只在已蓋章的關卡出現。有未結工單的關卡改帶 `rounds`：工單目前的輪數，例如 `{ "state": "inProgress", "rounds": 2 }`；工單解析不了、或舊版 Server 沒有送時不出現這個鍵。沒有記錄的關卡不出現，和不帶 `--detail` 時相同。
- 不帶 `--detail` 時，`show --json` 沒有上面這些鍵：`--detail` 只多出 `scope`、`missing` 與未結工單的 `rounds`。`list --json --detail` 不帶 `scope`。對象是正式規格時（`--item-type spec`，或名稱是正式規格），帶不帶 `--detail` 輸出都相同。
- 相同的資料在本機專案、遠端專案與 `host.dispatch` 得到相同的 `review` 與 `verify`。遠端專案的 CLI 從 `GET /changes/{name}` 的那一次回應取得 `scope`、`missing` 與 `rounds`，不另外發請求。不回報關卡的舊版 Server 不給 `review` 與 `verify`，指令不失敗。不送 `outstanding`、`stampedAtTime`、`carriedAt` 或 `missing` 的舊版 Server，給出的關卡就沒有那個鍵，指令不失敗。
- `scope` 是蓋章時記下的內容。這個輸出不判斷檔案在蓋章後有沒有改過。蓋章時已不在的檔不在 `scope` 裡，而在 `missing`。算指紋的函式與比對檔案的掛鉤，見 [Node SDK](sdk-node.zh-TW.md#stamp-scope)。

```json
{
  "name": "add-login",
  "review": {
    "state": "stamped",
    "stampedAt": "2026-11-02",
    "stampedAtTime": "2026-11-02T14:03:44+08:00",
    "outstanding": 0,
    "rounds": 2,
    "tasksTotal": 5,
    "commit": "0123456789ab",
    "scope": [
      { "path": "src/auth.ts", "hash": "42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0" },
      { "path": "src/login.ts", "hash": "e9024f1a07d29d52ad3aa5e1a18e94db1f3a9fd32b89e39d47c472cd99071e13" }
    ],
    "missing": ["src/session.ts"]
  },
  "verify": { "state": "inProgress", "rounds": 2 }
}
```

#### <a id="show-archived"></a>`speclink show <已封存的變更>`

`show` 也讀得到已封存的變更。宿主因此能用封存前用的同一個動詞確認封存的結果。

- `show <名稱>` 找名稱的順序是：進行中的變更，再來是正式規格（帶 `--item-type change` 時跳過），最後是已封存的變更。`--item-type spec` 只找正式規格。前面的步驟找得到的名稱，結果和以前相同。
- 已封存的變更可以用封存名稱（`2026-11-30-add-login`）找，也可以用變更原本的名稱（`add-login`）找：原本的名稱取那個名稱最新的一筆封存。這和 `artifact cat --change`、`evidence show` 是同一條規則。名稱不是單一路徑段時視為找不到。
- 變更和正式規格同名時，`show <名稱>` 讀正式規格；加 `--item-type change` 才讀到已封存的變更。
- 每一步都找不到時，錯誤代碼、訊息與 exit code 和以前相同：`Item '<name>' not found as a change or spec.`；帶 `--item-type change` 時是 `Change '<name>' not found.`；帶 `--item-type spec` 時是 `Spec '<name>' not found.`。
- `--json` 輸出有進行中變更的同一組鍵，規則也相同。`name` 是變更原本的名稱，不帶日期。輸出另有 `archivedAs`（封存名稱）、`archivedAt`，以及 metadata 有記錄才出現的 `archivedBy`（封存的人）。`archivedAt` 是 metadata 記下的封存時間原樣；沒有這筆記錄的舊封存給封存名稱開頭的日期，名稱不帶日期時是空字串，和 `list --archived --json` 的 `date` 相同。輸出沒有 `stage`：已封存的變更不在任何階段。進行中的變更沒有這三個封存鍵。
- `review` 與 `verify` 照封存時關卡的結局輸出，不重新判定章。封存時帶著這一站未結的工單，關卡是 `{ "state": "notPassed" }`，帶 `--detail` 而且工單解析得成時另有 `rounds`；否則 metadata 有章時是 `stamped` 與章的全部鍵，帶 `--detail` 時另有 `scope`。兩種記錄都沒有的關卡不出現。`notPassed` 的拼法和 `list --archived --json` 的 `reviewOutcome` 相同；進行中的變更不會有這個值。
- 人眼的 `show` 用進行中變更的同一種排版，內容取自已封存的文件。
- 相同的資料在本機專案、遠端專案，以及 `host.dispatch`、掛鉤的 `read` 與 `engine.dispatch` 得到相同的結果。遠端專案的 CLI 在 `GET /changes/{name}` 回 404、名稱也不是正式規格時改問 [`GET /archived/{name}`](#archived-change)，文件從 `GET /archived/{datedName}/artifacts/{path}` 讀。沒有這條路由的舊版 Server，照以前的訊息回報找不到。

```json
{
  "name": "add-login",
  "archivedAs": "2026-11-30-add-login",
  "archivedAt": "2026-11-30T10:20:00+08:00",
  "archivedBy": "Demo <demo@example.com>",
  "completedTasks": 5,
  "totalTasks": 5,
  "fields": { "archive-reason": "程式碼在另一個 repo" },
  "review": { "state": "stamped", "stampedAt": "2026-11-29", "outstanding": 0, "rounds": 2, "tasksTotal": 5 },
  "verify": { "state": "notPassed" }
}
```

#### <a id="ticket-detail"></a>`speclink review show <變更> --json --detail`

`--detail` 帶出工單的全文。顯示審查或驗證進行中的宿主畫面因此能用動詞讀到整份工單。`speclink verify show <變更> --json --detail` 對驗證工單做同樣的事。

- `--detail` 只能和 `--json` 一起用。`speclink review show <變更> --detail` 以用法錯誤結束：非零 exit code、stderr 的訊息指出 `--json`、stdout 沒有輸出。經 `host.dispatch` 執行時，錯誤代碼是 `invalid_argv`。
- 輸出在 `change`、`rounds`、`lastRound` 之外多一個 `content`：工單的全文，和 `speclink review show <變更>` 印出的原文相同。鍵照字母順序排列，所以 `content` 在 `change` 之後。其餘三個鍵和不帶 `--detail` 時相同。
- 不帶 `--detail` 時，`review show --json` 與 `verify show --json` 的輸出和以前逐位元相同，沒有 `content`。審查與驗證技能讀的是這個形式，所以工單全文不會進到它們的上下文。
- 變更沒有工單、或變更不存在時，和不帶 `--detail` 時相同地失敗。
- 同一張工單在本機專案、遠端專案與 `host.dispatch` 得到相同的輸出。遠端專案的 CLI 從 `GET /changes/{name}/{station}` 的那一次回應取得 `content`。不送 `content` 的舊版 Server，輸出沒有這個鍵，指令不失敗。

```json
{
  "change": "add-login",
  "content": "# Review — add-login\n\n## Round 1\n\n**Scope**: src/login.rs\n",
  "lastRound": { "index": 1, "phase": null, "patchHash": null, "rules": null, "scope": ["src/login.rs"], "findings": [] },
  "rounds": [{ "index": 1, "phase": null, "patchHash": null, "rules": null, "scope": ["src/login.rs"], "findings": [] }]
}
```

#### <a id="discussion-promoted-to"></a>`discuss list --json`、`discuss show --json` 與 `discuss search --json` 的 `promotedTo`

討論轉出或併入了變更時，`discuss list --json` 的每一項（帶 `--archived` 也一樣）、`discuss show <slug> --json` 的 `info` 與 `discuss search --json` 的每一筆命中有 `promotedTo`：變更名稱，順序和討論記錄 `promoted_to` 的順序相同。搜尋的命中項是清單的項目加上 `matches`，所以它的 `promotedTo` 和清單相同。

- 這是刻意的輸出變更。沒有轉出的討論，輸出和以前逐位元相同。鍵照字母順序排列，所以 `promotedTo` 在 `path` 與 `rounds` 之間；其他鍵的名稱、順序與值不變。
- 三個動詞的人眼輸出不變。
- 同樣的資料在本機專案、遠端專案與 `host.dispatch` 得到相同的 `promotedTo`。遠端專案的 CLI 從 Server 本來就送的討論資訊與搜尋命中取得它。不送這個欄位的舊版 Server，輸出沒有 `promotedTo`，指令不失敗。

```json
{ "archived": false, "created": "2026-10-07", "path": "discussions/board-search-bar.md", "promotedTo": ["add-search-bar"], "rounds": 1, "slug": "board-search-bar", "status": "promoted", "topic": "看板搜尋列" }
```

#### <a id="discussion-modified-at"></a>`discuss list --json`、`discuss show --json` 與 `discuss search --json` 的 `modifiedAt` 與 `createdById`

`discuss list --json` 的每一項（帶 `--archived` 也一樣）、`discuss show <slug> --json` 的 `info` 與 `discuss search --json` 的每一筆命中多出兩個選填的鍵：

| 欄位 | 什麼時候出現 | 內容 |
| --- | --- | --- |
| `modifiedAt` | 儲存答得出這份記錄的修改時間 | 這份討論記錄最後一次被修改的時間，RFC 3339 的 UTC 時間、整秒，格式和 `list --json` 的變更 `modifiedAt` 相同 |
| `createdById` | 討論記錄記下了建立者的識別 | 原樣。經宿主套件執行 `discuss new` 時記下呼叫者的識別；本機 CLI 建立的討論沒有 |

- 這是刻意的輸出變更：本機專案與經儲存接口都答得出修改時間，所以每一筆都多出 `modifiedAt`。`created` 不變，人眼輸出也不變。
- `modifiedAt` 和變更的 `modifiedAt` 一樣只是提示：本機專案的值取自檔案時間，checkout 或複製也會改到它；從別處匯入的文件，時間是匯入的時間。只適合拿來估「閒置多久」。
- `createdById` 讀得到專案的人都看得到，所以宿主不要拿機密的值當識別。
- 搜尋的命中項是清單的項目加上 `matches`，所以這兩個鍵和清單相同。
- 遠端專案的 CLI 從 Server 本來就送的討論資訊與搜尋命中取得它們，不另外發請求。不送這兩個欄位的舊版 Server，輸出沒有這兩個鍵，指令不失敗。

```json
{ "archived": false, "created": "2026-11-20", "createdBy": "Ann", "createdById": "u_1", "modifiedAt": "2026-11-25T14:50:00Z", "path": "discussions/auth-flow.md", "rounds": 2, "slug": "auth-flow", "status": "open", "topic": "登入流程" }
```

### <a id="task-line-shape"></a>任務行的切分

`show --json` 的 `tasks` 是 tasks.md 的全文。自己畫任務頁的程式，照這一節把一個任務行切成序號、標題、內文與驗證。Speclink Desktop 與網頁後台的任務列用的是同一套規則。

一個任務行依序這樣切：

1. 行首的勾選框先拿掉：前面可以有縮排，寫法是 `- [ ] `、`- [x] ` 或 `- [X] `，括號後面恰好一個空白。之後的手動任務標記 `[M] ` 與舊版留下的 `[P] `（順序不限，各至多一個）也先拿掉；`[P]` 沒有任何意義，只是拿掉。
2. 行尾的 stable ID 註解（`<!-- speclink-task:… -->`）先拿掉。
3. 開頭的序號是數字，數字之間可以用一個點隔開（例如 `1`、`1.2`、`1.2.3`），後面接空白。`1.2.` 這種結尾帶點的寫法不是序號，整段照下面的步驟切。
4. 驗證標記有三個：`驗證：`、`検証：` 與 `Verify: `（大寫 V、半形冒號、一個空白）。依這個順序取第一個有出現在文字裡的標記，在它首次出現的位置切：之前是前段，之後是驗證。三個都沒有時，沒有驗證。舊版只認得 `驗證：`，所以它排第一，原本切得開的任務切法不變。
5. 前段有全形冒號 `：` 時，在第一個全形冒號切成標題與內文。沒有全形冒號時，才在第一個「半形冒號後接一個空白」（`: `）切。兩種都沒有時，整段是標題，沒有內文。
6. `Verify: ` 與 `: ` 落在行內程式碼（成對的反引號之間）裡時不算標記。全形的標記不看行內程式碼。
7. 標題尾的 `（design D1、D3）` 或 `(design D1, D3)` 括號從標題拿掉。括號裡到第一個 `；` 或 `;` 為止的那一段，取出其中的 `D` 編號；其餘的段落接到內文的最前面。Desktop 把 D 編號畫成可以點的籤。

切分只看文字裡出現哪一個標記，不看專案的 `locale`，所以同一份任務清單可以混用三種語言。

| 任務行 | 序號 | 標題 | 內文 | 驗證 |
| --- | --- | --- | --- | --- |
| `- [ ] 1.1 匯出 CSV：export --csv 寫出含標題列的檔案。驗證：cargo test -p demo export_csv` | `1.1` | 匯出 CSV | export --csv 寫出含標題列的檔案。 | cargo test -p demo export_csv |
| `- [ ] 1.2 CSV エクスポート：ヘッダー行つきのファイルを書き出す。検証：cargo test -p demo export_csv` | `1.2` | CSV エクスポート | ヘッダー行つきのファイルを書き出す。 | cargo test -p demo export_csv |
| `- [ ] 1.3 Export CSV: the command writes a file with a header row. Verify: cargo test -p demo export_csv` | `1.3` | Export CSV | the command writes a file with a header row. | cargo test -p demo export_csv |
| `- [x] [M] 3.1 Board check: open the board by hand. Verify: each card shows its date <!-- speclink-task:tsk_01EXAMPLE -->` | `3.1` | Board check | open the board by hand. | each card shows its date |
| `- [ ] 2.1 確認輸出為 status: ok：補上欄位` | `2.1` | 確認輸出為 status: ok | 補上欄位 | （無） |
| ``- [ ] 2.2 Handle `a: b` keys`` | `2.2` | Handle `a: b` keys | （無） | （無） |
| `- [ ] 2.3 Run the whole suite` | `2.3` | Run the whole suite | （無） | （無） |
| `- [ ] 2.4 說明「Verify: 」標記：補測試。驗證：npm test` | `2.4` | 說明「Verify: 」標記 | 補測試。 | npm test |
| `- [ ] 2.5 補日文標記：處理「検証：」。驗證：npm test` | `2.5` | 補日文標記 | 處理「検証：」。 | npm test |

第四列是手動任務，勾選框、`[M]` 與 stable ID 註解都先拿掉。第五列的前段有全形冒號，所以不在 `status: ok` 的半形冒號切。第六列的半形冒號在行內程式碼裡，所以不切。第八列與第九列有 `驗證：`，所以不在一般文字裡的 `Verify: ` 或 `検証：` 切。

這個形狀是 tasks 指示給寫入端的建議：`speclink instructions tasks` 的 `instruction` 會請 agent 照專案的 `locale` 寫成「短標題、分隔符號、行為、最後是驗證」。`validate` 與 `analyze` 不檢查任務有沒有照這個形狀寫，所以既有的任務不保證符合；切不開的任務整段是標題。

## <a id="request-rules"></a>請求的共同規則

### 網址

每個專案的 API 都在這個網址底下：

```text
https://<server>/api/speclink/v1/projects/<專案代號>
```

下文端點表的路徑都接在它後面。CLI 的 `.speclink.yaml` 裡 `remote.url` 存的就是這個網址（由 `speclink link <url>` 寫入）。

### 每個請求都要帶的標頭

| 標頭 | 值 | 缺少或錯誤時 |
| --- | --- | --- |
| `Authorization` | `Bearer <憑證>` | 401 `permission_denied` |
| `X-Speclink-Api-Version` | `1` | 409 `refused`（版本不相容） |
| `X-Speclink-Repo` | 儲存庫代號 | 專案只有一個 repo 時可省略；有多個 repo 卻省略回 409 `refused`，訊息寫出兩種指定方式（這個標頭，或 `.speclink.yaml` 的 `remote.repo`）；寫了沒註冊的 repo 回 404 `not_found`。專案底下的 `/whoami` 是例外：不看這個標頭，一律列出專案的全部 repo |
| `Content-Type` | `application/json`（有 body 時） | 415，回應是純文字 |

憑證由 Server 決定。示範用 server 接受兩種：存取金鑰（PAT，`spk_pat_` 開頭，在 server 的帳號頁建立），或 `speclink auth login` 取得的裝置登入憑證（`spk_at_` 開頭）；憑證有效但帳號不是這個專案的成員，回 403。內嵌的宿主自己驗用戶端送來的 token，再把身分交給入口；驗不出身分時傳空值，入口就回 401。宿主宣告了瀏覽器登入時，憑證是它的登入服務發的 access token。

### 角色

示範用 server 的專案成員有 `reader` 與 `editor` 兩種角色。reader 只能讀：所有寫入端點（方法不是 GET 的端點）都要 editor，reader 呼叫會收到 403 `permission_denied`，`message` 為 `your role in project '<代號>' is reader; this action needs the editor role`，Server 什麼都不寫。有三個例外：

- `POST /context` 與 `POST /skills` 用 POST 傳送查詢條件，但只讀資料，reader 照常可用。
- `GET /export` 一次交出整個範圍的全部文件，所以要 editor。

內嵌的宿主沒有這兩個角色名稱：宿主的範圍函式對每個 repo 回答「這個人能不能寫入」，入口照它把關。下文端點表的「最低角色」寫 `editor`，就是指需要寫入的能力。

### 握手

連上之後先呼叫 `GET /binding`。它告訴你目前是誰、綁到哪個專案與 repo、Server 版本，以及依角色開放的能力：

```json
{
  "actor": { "id": "usr_…", "name": "Demo" },
  "project": { "id": "prj_acme", "key": "acme", "name": "acme" },
  "repo": { "id": "repo_backend", "key": "backend", "name": "backend" },
  "apiVersion": "1",
  "engineVersion": "0.25.0",
  "capabilities": {
    "contextSnapshots": true,
    "policyWrite": true,
    "validate": true,
    "analyze": true,
    "deleteChange": true,
    "moveTask": true,
    "authentication": [],
    "events": {
      "transports": [{ "type": "sse", "url": "/events", "resume": true }],
      "polling": { "url": "/sync-state", "etag": true }
    },
    "skills": { "version": "v1.76.0" },
    "fields": true,
    "archiveFlags": true,
    "stampCarry": true
  }
}
```

- `apiVersion` 與你送出的版本不同時，用戶端應該停下來，不要繼續呼叫其他端點。
- `policyWrite`、`deleteChange`、`moveTask` 只有 editor 是 `true`；`validate`、`analyze` 對所有角色都是 `true`。
- `events.transports` 列出 Server 提供的推送串流。上面是示範用 server 的回應。沒有自己提供串流的宿主回空陣列，用戶端就只用 `polling` 的 `GET /sync-state` 輪詢。
- `skills.version` 是 Server 提供的技能版本，技能本身用 `POST /skills` 取得。`fields` 為 `true` 表示 Server 會存自由欄位。`archiveFlags` 為 `true` 表示封存端點認得 `skipSpecs`、`noValidate` 與 `markTasksComplete`。`stampCarry` 為 `true` 表示 Server 有沿用章的兩條端點（`/changes/{name}/stamps`）。舊版 Server 沒有這四個鍵。沒有 `archiveFlags` 的 Server 會忽略那三個參數、照一般的封存執行：帶 `skipSpecs=true` 也會改寫正式規格。用戶端要用它們之前先看這個鍵。
- `capabilities` 只是讓畫面停用按鈕的提示。真正的權限檢查發生在每個請求上。

### ETag 與寫入前的版本檢查

ETag 是 HTTP 回應標頭，用來判斷資料有沒有變。

- 成功回應大多帶 `ETag`，值是專案修訂號，例如 `"16"`。專案裡任何一次寫入都會讓它變大。`GET /binding` 與 `GET /events` 不帶 `ETag`。
- 想知道資料有沒有變：呼叫 `GET /sync-state` 並帶 `If-None-Match: <ETag>`，沒變回 304。`POST /context` 也接受 `If-None-Match`。
- 寫入前要附版本的端點只有三個，而且帶法不同：

| 端點 | 版本放在哪裡 | 版本從哪裡來 |
| --- | --- | --- |
| `PUT /changes/{name}/artifacts/{artifact}` | `If-Match: <數字>`，不加引號 | 同一份 artifact 的 `GET` 回應裡的 `version`；`0` 代表「只能新建」 |
| `PUT /board-order` | `If-Match: <ETag>`，引號可有可無 | 任一回應的 `ETag`，例如 `GET /board-order` |
| `PUT /config` | body 的 `expectedRevision` | `GET /config` 回應裡的 `revision` |

版本對不上時回 409 `revision_conflict`，什麼都不寫。前兩個端點缺 `If-Match` 時回 400 `invalid_argument`。其他寫入端點不檢查版本。

## <a id="repo-ownership"></a>變更的 repo 歸屬

每個變更恰好屬於一個 repo；同時牽涉兩個 repo 的需求，要拆成多個變更。

- 遠端模式建立變更（`POST /changes`）時，歸屬取自請求的 `X-Speclink-Repo`。專案只有一個 repo 時自動用那一個。回應的 `repo` 欄位會回報歸屬。
- 列舉變更（`GET /changes`）只回請求那個 repo 的變更，其他 repo 的變更不會出現。
- 一個需求要同時改兩個 repo（例如 backend 與 frontend）時，拆成兩個變更，各自在自己的 repo 建立。契約沒有「跨 repo 的變更」。
- 不只變更：討論、正式規格、封存、工作流設定與看板順序也都分 repo 存放。
- CLI 送出的 repo 名稱來自 `.speclink.yaml` 的 `remote.repo`，用 `speclink link <url> --repo <名稱>` 設定。

## <a id="errors"></a>錯誤封套與錯誤碼

非 2xx 的回應都是同一個 JSON 形狀，叫作錯誤封套：

```json
{ "status": 409, "reason": "refused", "message": "change 'add-login' has started work (started_at set or tasks checked) — discard refuses to delete it; pass --force to discard anyway" }
```

- `reason` 給程式判斷，`message` 給人看（與本機 CLI 印的是同一句）。
- `reason` 只有下表八個值。收到不認得的值，當成一般錯誤、顯示 `message` 即可。
- `DELETE /changes/{name}/in-progress` 被拒時，封套會多帶 `checkedTasks` 與 `touchedFiles` 兩個欄位。
- 例外：請求 body 本身格式錯誤時，回應是純文字而不是封套。例如缺 `Content-Type: application/json` 回 415，缺必填欄位回 422。

| `reason` | HTTP | 什麼時候發生 |
| --- | --- | --- |
| `permission_denied` | 401 | 沒帶憑證，或憑證無效、過期、已撤銷，或帳號已停用 |
| `permission_denied` | 403 | 帳號不是這個專案的成員；reader 呼叫寫入端點 |
| `not_found` | 404 | 專案或 repo 沒有註冊；變更、討論、artifact、規格或 capability 不存在 |
| `invalid_argument` | 400 | 參數值不對：slug 格式錯、缺 `If-Match`、`If-Match` 不是數字、未知的 artifact、搜尋關鍵字是空的；或寫入的內容格式不對：`tasks.md` 沒有 `- [ ]` 核取方塊、proposal 缺 `## Why`／`## Problem`／`## Summary`、design 缺 `## Context`、delta spec 沒有操作區段、審查站或驗證站的輪缺 `**Scope**:` 行、輪的 `**Phase**:` 與工單狀態不符，或套用規則記錄有誤（`**Rules**:`／`**Rule**:` 行格式錯誤，或出現在首輪以外的輪） |
| `invalid_config` | 422 | 變更的 metadata 壞掉；工作流設定文件解析不了 |
| `refused` | 409 | 前置條件不成立：API 版本不符、多 repo 卻沒指定 repo、需要 `force`、任務序號超出範圍、變更已被別人認領、依賴成環、匯入的目標不是空的、匯入的包是不認得的格式版本 |
| `refused` | 413 | 請求 body 超過大小上限（匯入的上限由宿主設定，預設 32 MiB），或看板順序內容超過 1 MiB |
| `revision_conflict` | 409 | 寫入時附的版本已經不是最新（見[請求的共同規則](#request-rules)） |
| `unavailable` | 503 | 儲存暫時無法服務，或匯出期間 repo 一直被改動 |
| `internal` | 500 | 其他失敗 |

## <a id="endpoints"></a>端點總表

路徑都接在[專案網址](#request-rules)後面。`{name}` 是變更名稱，`{slug}` 是討論代號，`{artifact}` 是 `proposal`、`design`、`tasks` 或 `specs/<capability>`。「最低角色」寫 `reader` 代表所有成員都能呼叫。

除了特別註明的幾條，下面的路由都在宿主套件的 HTTP 入口裡，內嵌的宿主與示範用 server 都有。

內嵌引擎的宿主的入口，對讀寫範圍文件的每一條路由先問宿主的執行前掛鉤，不執行引擎命令的讀取也一樣：`GET /config`、`GET /board-order`、`GET /specs/{capability}/document`、`GET /search`、`GET /archived` 與它底下的兩條、`POST /context`、`GET /changes/{name}/drift`、`GET /changes/{name}/stamps`。掛鉤拒絕時回 409 `refused` 與宿主的原因。示範用 server 沒有掛鉤。掛鉤收到的命令名稱見 Node SDK 的[「服務 CLI 與 Speclink Desktop」](sdk-node.zh-TW.md#http-entry)。

### 連線與同步

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| GET | `/binding` | reader | 握手：身分、專案、repo、版本與能力 |
| GET | `/whoami` | reader | 目前使用者，以及這個專案的所有 repo。不需要 `X-Speclink-Repo`，回應沒有 ETag |
| GET | `/sync-state` | reader | 只回 `ETag`；帶 `If-None-Match` 且沒變時回 304 |
| GET | `/events` | reader | SSE 事件流，見下方[事件流](#events)。這一條是示範用 server 自己的，不在宿主套件的入口裡 |
| POST | `/context` | reader | 一次取回一致的文件快照；body 可帶 `change` 縮小範圍 |
| POST | `/skills` | reader | 取得這個專案的技能檔（`speclink update` 在遠端專案使用） |

### 變更

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| GET | `/changes` | reader | 列出這個 repo 的變更（`speclink list`） |
| POST | `/changes` | editor | 建立變更（`speclink new change`） |
| GET | `/changes/{name}` | reader | 單一變更的狀態與 metadata（`speclink status`、`show`） |
| DELETE | `/changes/{name}?force=<bool>` | editor | 捨棄變更（`speclink discard`） |
| GET | `/changes/{name}/drift` | reader | 規格那一側的偏移資料（`speclink drift`） |
| GET | `/changes/{name}/validate` | reader | 驗證單一變更（`speclink validate`） |
| GET | `/changes/{name}/analyze` | reader | 交叉分析報告（`speclink analyze`） |
| GET | `/changes/{name}/instructions/{kind}` | reader | 產出指示；`{kind}` 是 `proposal`、`design`、`specs` 或 `tasks`，寫 `apply` 時回實作進度（`speclink instructions`） |
| GET | `/changes/{name}/artifacts/{artifact}` | reader | 讀 artifact 內容與 `version`（`speclink artifact cat`） |
| PUT | `/changes/{name}/artifacts/{artifact}` | editor | 寫 artifact，需帶 `If-Match` |
| GET | `/changes/{name}/evidence` | reader | 完成證據：勾選任務時記下的檔案（`speclink evidence show`）。`{name}` 也可以是已封存變更的名稱 |
| POST | `/changes/{name}/in-progress` | editor | 標記開工（`speclink in-progress add`） |
| DELETE | `/changes/{name}/in-progress` | editor | 移除開工標記（`speclink in-progress remove`） |
| POST | `/changes/{name}/claim` | editor | 認領（`speclink claim`） |
| DELETE | `/changes/{name}/claim` | editor | 釋放認領（`speclink claim --release`） |
| POST | `/changes/{name}/depends` | editor | 宣告或移除前置變更（`speclink change depends`） |
| POST | `/changes/{name}/schema` | editor | 切換變更的 schema（`speclink change schema`） |
| POST | `/changes/{name}/rank` | editor | 把變更排到同一欄另一個變更的前面或後面（`speclink change rank`） |
| POST | `/changes/{name}/landed` | editor | 回報程式碼落在哪個 commit（`speclink change landed`） |
| PUT | `/changes/{name}/fields` | editor | 設定與移除變更的自由欄位（`speclink change field set`、`unset`） |
| POST | `/changes/{name}/archive?carryReview=<bool>&carryVerify=<bool>&skipSpecs=<bool>&noValidate=<bool>&markTasksComplete=<bool>` | editor | 封存（`speclink archive`）。五個參數都是選填 |

### 任務

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| POST | `/changes/{name}/tasks/{taskId}/done` | editor | 勾選任務（`speclink task done`）；`{taskId}` 是序號或 `tsk_` 開頭的穩定 ID |
| POST | `/changes/{name}/tasks/{taskId}/undone` | editor | 取消勾選（`speclink task undone`） |
| POST | `/changes/{name}/tasks/move` | editor | 搬移任務並重排編號（桌面 app 的拖曳） |

### 品質關卡

`{station}` 是 `review`（審查）或 `verify`（驗證），兩站的端點與 payload 相同。

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| GET | `/changes/{name}/{station}` | reader | 讀工單（`speclink review show`） |
| POST | `/changes/{name}/{station}/rounds` | editor | 新增一輪（`speclink review add-round`） |
| POST | `/changes/{name}/{station}/stamp` | editor | 蓋章（`speclink review stamp`） |
| DELETE | `/changes/{name}/{station}` | editor | 丟棄工單（`speclink review discard`） |
| GET | `/changes/{name}/stamps` | reader | 讀兩站的章涵蓋哪些檔（`speclink review carry`） |
| POST | `/changes/{name}/stamps/carry` | editor | 沿用章（`speclink review carry`） |

### 討論

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| GET | `/discussions?archived=<bool>` | reader | 列出討論；`archived=true` 列出封存的討論 |
| POST | `/discussions` | editor | 建立討論（`speclink discuss new`） |
| GET | `/discussions/search?q=<關鍵字>` | reader | 搜尋討論，多個關鍵字以空白分隔（`speclink discuss search`） |
| GET | `/discussions/{slug}` | reader | 讀單一討論與全文（`speclink discuss show`） |
| DELETE | `/discussions/{slug}?force=<bool>` | editor | 刪除討論（`speclink discuss discard`） |
| PUT | `/discussions/{slug}/context` | editor | 寫背景段（`speclink discuss context`） |
| PUT | `/discussions/{slug}/fields` | editor | 設定與移除討論的自由欄位（`speclink discuss field set`、`unset`） |
| POST | `/discussions/{slug}/rounds` | editor | 新增一輪（`speclink discuss add-round`） |
| POST | `/discussions/{slug}/conclude` | editor | 寫結論（`speclink discuss conclude`） |
| POST | `/discussions/{slug}/archive` | editor | 封存討論（`speclink discuss archive`） |
| POST | `/discussions/{slug}/restore` | editor | 把已封存的討論搬回進行中（`speclink discuss restore`） |
| POST | `/discussions/{slug}/set-cut` | editor | 改寫結論裡某一刀的變更名稱（`speclink discuss set-cut`） |
| POST | `/discussions/{slug}/promote` | editor | 轉為變更（`speclink discuss promote`） |
| POST | `/discussions/{slug}/link` | editor | 把既有變更連到這個討論（`speclink discuss link`） |
| POST | `/discussions/{slug}/seal` | editor | 內容寫好後，把討論標為已轉出變更（`speclink discuss seal`） |

### 專案層資料

| 方法 | 路徑 | 最低角色 | 用途 |
| --- | --- | --- | --- |
| GET | `/plan` | reader | 變更的執行順序（`speclink plan`） |
| GET | `/plan?strictOverlap=true` | reader | 嚴格重疊的執行順序（`speclink plan --strict-overlap`）；回應多帶 `strictOverlap: true` |
| GET | `/trace/{capability}` | reader | 一個 capability 的溯源鏈（`speclink trace`） |
| GET | `/specs` | reader | 正式規格清單。每一項一律帶 [`list --specs --json --detail`](#list-specs-detail) 的摘要鍵，值也相同。內嵌引擎的宿主的執行前掛鉤收到的命令是 `list`，參數 `specs` 與 `detail` 都是 `true` |
| GET | `/specs/{capability}/document` | reader | 一份正式規格的全文 |
| GET | `/archived` | reader | 已封存變更清單 |
| GET | `/archived/{name}` | reader | 一個已封存變更的 metadata（`speclink show` 讀已封存的變更）。`{name}` 是封存名稱，或變更原本的名稱（取最新的一筆封存）。見[回應](#archived-change) |
| GET | `/archived/{datedName}/artifacts/{path}` | reader | 已封存變更裡的一份文件，`{path}` 例如 `proposal.md` |
| GET | `/archived/{datedName}/capabilities` | reader | 該次封存動到的 capability 名稱 |
| GET | `/search?q=<文字>` | reader | 桌面 app 的全文搜尋（只搜在途的變更與討論） |
| GET | `/language` | reader | 共用詞彙文件（`speclink language show`） |
| PUT | `/language` | editor | 整份寫入共用詞彙文件（`speclink language replace`） |
| GET | `/config` | reader | 工作流設定原文與修訂號（`speclink workflow-config show` 與 `speclink workflow-config conversation`；`conversation` 由 CLI 在自己的電腦上套用 `SPECLINK_CONVERSATION`） |
| PUT | `/config` | editor | 寫工作流設定（`speclink workflow-config set`） |
| GET | `/board-order` | reader | 看板順序 |
| PUT | `/board-order` | editor | 整份取代看板順序，需帶 `If-Match` |
| GET | `/export` | editor | 匯出這個 repo 的全部文件，回一個第 2 版的包（見[匯出與匯入的包](#bundles)） |
| POST | `/import` | editor | 把一個包整批寫進這個 repo（桌面 app 搬本機專案時使用）；目標 repo 必須是空的 |

CLI 目前沒有匯出與匯入的動詞，這兩條路由由桌面 app 與宿主自己的程式使用。

### 專案網址以外的端點

這幾個端點直接接在 `https://<server>` 後面。前三條在宿主套件的入口裡：

| 方法 | 路徑 | 需要什麼 | 用途 |
| --- | --- | --- | --- |
| GET | `/api/speclink/v1/auth-methods` | 不需要 | Server 支援的登入方式。用戶端在登入前呼叫它，不用帶憑證，也不用帶版本標頭 |
| GET | `/api/speclink/v1/whoami` | 只需憑證 | 憑證屬於誰（還沒選專案時用） |
| GET | `/api/speclink/v1/scopes` | 只需憑證 | 這個帳號看得到的專案與 repo |

`GET /api/speclink/v1/auth-methods` 的回應：

```json
{ "methods": ["browser", "device", "token"], "browser": { "issuer": "https://id.example.com", "clientId": "speclink", "scopes": ["openid"] } }
```

- `methods` 的值是 `browser`（瀏覽器登入）、`device`（裝置登入）與 `token`（存取金鑰）。用戶端依這個固定順序選 Server 有列的第一個。看不懂的值不算錯誤。
- `browser` 物件只在支援瀏覽器登入時出現：`issuer` 是登入服務的網址，`clientId` 是用戶端識別，`scopes` 選填。
- 宿主沒有宣告登入方式時回 404，用戶端照舊先試裝置登入、不行再問存取金鑰。示範用 server 回 `device` 與 `token`。

下面幾條是示範用 server 自己的路由，不在宿主套件的入口裡：

| 方法 | 路徑 | 需要什麼 | 用途 |
| --- | --- | --- | --- |
| GET | `/healthz` | 不需要 | 程序在執行就回 200 |
| GET | `/readyz` | 不需要 | 儲存後端可用才回 200，否則 503 |
| GET | `/auth/whoami` | 只需憑證 | 憑證屬於誰；較早的路徑，新的用戶端先問 `/api/speclink/v1/whoami` |

`/auth/device`、`/auth/device/token`、`/auth/refresh` 與 `/auth/revoke` 是示範用 server 的裝置登入流程，`speclink auth login` 的裝置登入使用它們。

### <a id="events"></a>事件流

每一次寫入的提交都帶著事件。Server 把事件推給用戶端的方式由它自己決定，並在握手的 `events.transports` 宣告。示範用 server 提供 `GET /events`，它是 SSE（Server-Sent Events：Server 透過一條長連線持續推送事件）。用 Node 內嵌的宿主目前沒有現成的串流，用戶端靠 `GET /sync-state` 輪詢。

事件只指出哪個資源變了，不帶新的內容，這是刻意的設計：收到事件後重新讀取那個資源。這樣用戶端顯示的永遠是 Server 上的內容；漏掉一筆事件也不會遺失什麼，因為下一次讀取就拿到目前的狀態。

`sse` transport 的 `url` 有兩種寫法：

- 以 `/` 開頭的路徑，例如 `/events`。它接在專案網址之後，和 `polling` 的 url 相同：`/events` 就是 `{伺服器根}/api/speclink/v1/projects/{project}/events`。伺服器根是連線網址在 `/api/speclink/v1` 之前的部分；Server 掛在路徑前綴底下時，它帶著那段前綴。
- 以 `http://` 或 `https://` 開頭的完整網址。它必須和 Server 是同一個 origin：協定、主機、埠都相同。

Speclink Desktop 使用第一個 `sse` transport。網址是別的 origin 時，Desktop 不連線，也不把你的憑證送過去，改用 `GET /sync-state` 輪詢，而且不顯示錯誤。握手沒有宣告 `sse` transport 時（例如只宣告 `websocket`）也一樣輪詢。

- `invalidate` 事件：某個資源變了。`data` 例如 `{"eventId":"42","scope":"change","resourceId":"add-login","revision":42}`。收到後重新讀取對應資源。
- `reset` 事件：你的續傳位置已被清掉，請重新讀取全部資料。
- 斷線重連時帶 `Last-Event-ID`，可以補收中間漏掉的事件。
- 串流閒置時，Server 送一行註解當作心跳（heartbeat）。示範用 server 預設每 15 秒送一次（設定檔的 `events.heartbeat_secs`，必須小於 45）。
- 用戶端 45 秒沒有收到任何資料（心跳也算）時，把連線視為中斷：先用 `GET /sync-state` 確認有沒有漏掉的變更，再重新訂閱。自己提供串流的宿主，心跳的間隔必須小於 45 秒。

`scope` 與 `resourceId` 由事件的種類決定。內嵌的宿主自己推送事件時，用同一張對照：

| 事件種類 | `scope` | `resourceId` |
| --- | --- | --- |
| `change-created`、`artifact-created`、`task-completed`、`task-uncompleted`、`task-moved`、`change-claimed`、`change-claim-released`、`change-marked-in-progress`、`change-in-progress-removed`、`change-depends-changed`、`change-schema-changed`、`change-ranked`、`change-fields-changed`、`change-landed`、`change-discarded`、`change-provenance-changed` | `change` | 變更名稱 |
| `review-round-added`、`review-stamped`、`review-discarded`、`verify-round-added`、`verify-stamped`、`verify-discarded`、`stamps-carried` | `change` | 變更名稱 |
| `change-archived` | `spec` | 變更名稱 |
| `discussion-created`、`discussion-context-set`、`discussion-round-added`、`discussion-concluded`、`discussion-promoted`、`discussion-linked`、`discussion-sealed`、`discussion-unlinked`、`discussion-archived`、`discussion-restored`、`discussion-cut-set`、`discussion-fields-changed`、`discussion-discarded` | `discussion` | 討論代號 |
| 其他（例如匯入的 `scope-imported`、寫入看板排序的 `board-order-updated`、寫入共用詞彙文件的 `language-replaced`、寫入工作流設定的 `workflow-config-changed`） | `unknown` | 空字串 |

- 審查站與驗證站的七種事件都歸到變更：新增一輪、蓋章、丟棄工單，以及合併後沿用章，`resourceId` 是變更名稱。用戶端收到後重新讀取那個變更，就拿得到新的關卡狀態。
- `review-stamped` 與 `verify-stamped` 的 payload 有 `change`；這次蓋章有記下 commit 時（蓋章請求帶了 `headCommit`），還有 `commit`，值和變更 metadata 記下的相同。
- `stamps-carried` 來自真的更新了章的 `POST /changes/{name}/stamps/carry`。一次請求只有一筆，兩站都更新時也一樣。payload 有 `change`、`commit` 與 `stations`（`review`、`verify` 或兩者）。沿用不是一次新的檢查，所以不會送 `review-stamped` 或 `verify-stamped`。
- `change-landed` 的 payload 有 `change`、`commit`，以及這次有回報分支時才出現的 `branch`。
- 兩種自由欄位的事件，payload 只有名稱與動到的鍵（`keys`），沒有值。
- `workflow-config-changed` 來自真的寫入了文件的工作流設定寫入；dry-run、內容相同的寫入與被拒絕的寫入都沒有事件。payload 是 `{"keys": [...]}`：值有變動的鍵，順序與這次寫入相同；只改了排版或註解時是空陣列。payload 沒有值。這筆事件歸在 `unknown`，用戶端收到後重新讀取全部資料。
- 推送給用戶端的訊息不帶 payload，沒有 `commit` 也沒有 `keys`；只有宿主的儲存與 `afterCommit` 掛鉤拿得到它們。
- 收到 `unknown` 時重新讀取全部資料。匯入一次改動整個範圍，所以刻意歸在這一類。

#### <a id="multi-event-commits"></a>一次提交的多筆事件

一筆事件只指一個資源。一次提交寫到不只一個進行中的變更或討論時，每個資源各有一筆事件：命令原本的事件在前，為其他資源補的事件在後。事件只為真的發生的寫入送：另一個資源這次沒有改變時，它沒有事件。

| 動詞與情況 | 事件（依序） |
| --- | --- |
| `new change --from-discussion` | `change-created`，接著 `discussion-promoted`（`slug`、`change`） |
| `archive`，來源討論隨變更一起封存 | `change-archived`，接著每份討論一筆 `discussion-archived`（`slug`） |
| `discuss conclude`，同一次執行把討論封存 | `discussion-concluded`，接著 `discussion-archived`（`slug`） |
| `discard`，來源討論被解開 | `change-discarded`，接著每份討論一筆 `discussion-unlinked`（`slug`、`change`） |
| 再次 `discuss conclude`，已反映這份討論的變更被記上「待重新反映」 | `discussion-concluded`，接著這次新記上標記的每個變更一筆 `change-provenance-changed`（`change`） |
| `discuss link`，第一次連結這個變更 | `discussion-linked`，接著 `change-provenance-changed`（`change`） |
| `discuss seal`，清掉變更的「待重新反映」 | `discussion-sealed`，接著 `change-provenance-changed`（`change`） |
| `discuss promote` | `discussion-promoted`，接著 `change-created`（和以前相同） |

- `discussion-unlinked` 與 `change-provenance-changed` 是為這些情況新增的兩種事件，payload 只有名稱：`{"slug", "change"}` 與 `{"change"}`。
- 同一組再 `discuss link` 一次、沒有標記可清的 `discuss seal`、變更已經帶著標記的重新結論，都只送命令原本的那一筆事件。
- 示範用 server 為每一筆事件各推一筆 `invalidate`，順序和提交裡相同。每一筆都有自己的事件識別，所以用 `Last-Event-ID` 續傳是以事件為單位，不是以提交為單位。

## <a id="payload-examples"></a>請求與回應範例

以下範例的欄位形狀取自示範用 server 的實際回應。請求 body 欄寫「無」的端點，送 `{}` 或不送都可以；其他端點一定要送 JSON body，並帶 `Content-Type: application/json`。

### 變更與任務

| 端點 | 請求 body | 成功回應 |
| --- | --- | --- |
| `POST /changes` | `{"name":"add-login","agent":"claude"}` | `{"name":"add-login","schema":"spec-driven","repo":"backend"}` |
| `DELETE /changes/{name}?force=true` | 無 | `{"change":"add-search-bar","unlinkedDiscussions":[{"slug":"board-search-bar","status":"concluded"}]}` |
| `POST /changes/{name}/claim` | 無 | `{"claimedBy":"Demo <demo@example.com>"}` |
| `DELETE /changes/{name}/claim` | 無 | `{"released":true,"previousHolder":"Demo <demo@example.com>"}`；變更沒有被認領時是 `{"released":false}` |
| `POST /changes/{name}/depends` | `{"on":["add-login"],"remove":false}` | `{"change":"add-logout","dependsOn":["add-login"]}` |
| `POST /changes/{name}/schema` | `{"schema":"no-spec-change"}` | `{"change":"tidy","schema":"no-spec-change","previous":"spec-driven","changed":true,"verifyStampCleared":false}` |
| `POST /changes/{name}/rank` | `{"anchor":"add-login","position":"before"}` | `{"change":"add-logout","anchor":"add-login","position":"before"}` |
| `POST /changes/{name}/landed` | `{"commit":"0123456789ab","branch":"speclink/add-login"}` | `{"change":"add-login","commit":"0123456789ab","branch":"speclink/add-login"}` |
| `PUT /changes/{name}/fields` | `{"set":{"ticket":"PROJ-1"},"unset":["source"]}` | `{"fields":{"ticket":"PROJ-1"},"changed":["source","ticket"]}` |
| `POST /changes/{name}/in-progress` | 無，或 `{"branch":"speclink/add-login"}` | `{}` |
| `DELETE /changes/{name}/in-progress` | 無 | `{"removed":true}`；本來就沒開工時是 `{"removed":false}` |
| `POST /changes/{name}/archive` | 無 | `{"specs":[],"datedName":"2026-10-07-fix-typo","snapshotCreated":false,"archivedDiscussions":[],"evidenceRecorded":false}` |
| `POST /changes/{name}/tasks/{taskId}/done` | `{"touchedFiles":["src/login.rs"],"headCommit":"0123…"}` | `{"taskDesc":"1.1 Add the login form","alreadyDone":false}` |
| `POST /changes/{name}/tasks/{taskId}/undone` | 無 | `{"taskDesc":"1.1 Add the login form","alreadyUndone":false}` |
| `POST /changes/{name}/tasks/move` | `{"from":2,"to":1}` | `{"change":"add-login","description":"1.1 Add the session check"}` |

補充：

- `POST /changes` 的選填欄位：`schema`、`description`、`agent`、`fromDiscussion`（來源討論代號）、`last`（搭配 `fromDiscussion`，表示這是結論規劃的最後一個變更）、`fields`（建立時就帶上的自由欄位，和建立在同一次寫入）。
- `DELETE /changes/{name}` 的 `force` 預設 `false`。變更已開工（有開工標記或任一任務已勾）時，不帶 `force=true` 會回 409 `refused`，什麼都不刪。metadata 壞掉時，即使 `force=true` 也回 422 `invalid_config`。回應的 `unlinkedDiscussions` 列出被解除連結的來源討論，以及解除後的狀態。
- `POST /changes/{name}/claim`：同一個人重複認領，照樣成功、不重寫；別人已認領時回 409 `refused`，`message` 寫出目前的持有人。
- `DELETE /changes/{name}/claim`：editor 都可以釋放，不必是認領的人。要更嚴格的宿主在掛鉤裡拒絕命令 `claim-release`，這時 Server 回 409 `refused`，`message` 是宿主給的原因。`previousHolder` 是釋放前的持有人名稱，只在那次認領有寫持有人時出現。變更沒有被認領時回 200、`released` 是 `false`，什麼都不寫。變更不存在回 404；還沒有這個端點的舊版 Server 也回 404，這時 CLI 會說這個 Server 不支援 `claim --release`、要更新 Server。
- `POST /changes/{name}/depends`：`on` 必填，`remove` 預設 `false`。自己依賴自己、目標不存在或已封存、依賴成環，都回 409 `refused`。
- `POST /changes/{name}/schema`：Server 只解析內建的 schema。schema 找不到、要切到沒有 specs 的 schema 而變更帶著 delta spec、有未結的驗證工單，都回 409 `refused`。切到同一個 schema 時回 200、`changed` 為 `false`，Server 不寫入。這次切換移除了驗證章時，`verifyStampCleared` 為 `true`。
- `POST /changes/{name}/rank`：`anchor` 是同一欄的另一個變更，`position` 是 `before` 或 `after`，其他值回 400 `invalid_argument`。選填的 `force` 為 `true` 時，已經手動排過順序的變更也照樣移動。
- `POST /changes/{name}/landed`：`commit` 必填，`branch` 選填。Server 只檢查兩者的形狀，不查 commit 存不存在。回應的 `branch` 只在請求有帶時出現。
- `PUT /changes/{name}/fields`：`set` 是要設定的鍵值，`unset` 是要移除的鍵，兩者至少要有一個不是空的，否則回 400。回應的 `fields` 是寫入後的全部欄位，`changed` 是這次真的改到的鍵；什麼都沒改到時不寫入，`ETag` 不變。`PUT /discussions/{slug}/fields` 的請求與回應相同。
- `POST /changes/{name}/in-progress`：重複呼叫，或變更名稱不存在，照樣回 200 `{}`，什麼都不寫。body 可以帶 `branch`，記下這個 checkout 目前的分支。
- `DELETE /changes/{name}/in-progress`：還有勾選的任務或記錄過的檔案時回 409 `refused`，封套多帶 `"checkedTasks":1,"touchedFiles":["src/login.rs"]`。
- `POST /changes/{name}/archive`：`specs` 的每一項有 `capability`，以及 `added`、`modified`、`removed`、`renamed` 四個 requirement 數量。`carryReview=true`、`carryVerify=true` 表示即使該站還有未結的工單也封存，工單跟著變更一起搬進封存區。另外三個參數和 CLI 的同名旗標相同：`skipSpecs=true` 不合併 delta spec，正式規格不變；`noValidate=true` 略過結構檢查，合併檢查照做；`markTasksComplete=true` 先勾完全部任務再封存。五個參數都是選填，不寫就是 `false`；值不是 `true` 或 `false` 時回 400 `invalid_argument`。封存被拒絕時什麼都不寫，任務也不會被勾選。Server 沒有程式碼，對章只檢查任務；有 checkout 的用戶端要先比對檔案，見[遠端封存與章](#remote-archive-stamps)。
- 結構檢查不通過、delta spec 沒有任何操作，或同一天已經封存過同名的變更時，封存回 409 `refused`，`message` 是引擎的原文。
- 有寫入權限的人都能用 `skipSpecs`、`noValidate` 與 `markTasksComplete` 跳過封存的檢查。宿主要限制時，在[執行前掛鉤](sdk-node.zh-TW.md#four-steps)看 `archive` 的參數 `skipSpecs`、`noValidate`、`markTasksComplete`，值是 `true` 就拒絕。示範用 server 沒有掛鉤，所有 editor 都能用。
- `tasks/{taskId}/done`：`touchedFiles` 是這個任務動到的檔案，`headCommit` 是你看到那些檔案時的 commit；兩者都可省略，但 body 至少要送 `{}`。任務已勾時照樣回 200，`alreadyDone` 為 `true`。
- `tasks/move`：`from`、`to` 是從 1 起算的任務序號；選填的 `before` 為 `true` 時插在目標任務之前，`false` 插在之後，省略時依搬移方向判斷。序號超出範圍回 409 `refused`。

### 寫入 artifact

先讀，拿到 `version`：

```text
GET /changes/add-login/artifacts/tasks
→ {"artifact":"tasks","content":"## 1. Login\n\n- [ ] 1.1 Add the login form <!-- speclink-task:tsk_01M4… -->\n…","version":2}
```

再帶著 `version` 寫回：

```text
PUT /changes/add-login/artifacts/tasks
If-Match: 2
{"content":"## 1. Login\n\n- [ ] 1.1 Add the login form\n…"}
→ {"artifact":"tasks","version":<新的版本號>}
```

- 新建一份還不存在的 artifact 時用 `If-Match: 0`。
- 寫 `specs/<capability>` 時，body 可以帶選填的布林 `newCapability`，例如 `{"content":"…","newCapability":false}`。`false` 表示這不是新的 capability：名稱不在正式規格裡、這個變更也還沒有這份 delta spec 時，Server 回 409 `refused`，`message` 列出近似的既有名稱，什麼都不寫。`true` 表示確實要新建。不帶這個欄位時不檢查名稱。CLI 的 `new artifact spec` 一律帶這個欄位，值等於有沒有寫 `--new`。值不是布林（`null` 也算）時回 400 `invalid_argument`。其他 artifact 忽略它。
- 寫入 `tasks.md` 時，Server 會在每個任務行尾補上穩定 ID 註解（`<!-- speclink-task:tsk_… -->`）。

### 品質關卡

| 端點 | 請求 body | 成功回應 |
| --- | --- | --- |
| `POST /changes/{name}/review/rounds` | `{"content":"<一輪工單的 Markdown>"}` | `{"round":1}` |
| `POST /changes/{name}/review/stamp` | `{"accept":false,"agent":"claude-code","scope":[{"path":"src/login.rs","hash":"<64 字元>"}],"missing":[]}` | `{"change":"add-login"}` |
| `DELETE /changes/{name}/review` | 無 | `{"change":"add-login"}` |
| `GET /changes/{name}/stamps` | 無 | `{"change":"add-login","stations":[{"station":"review","scope":[{"path":"src/login.rs","hash":"<64 字元>"}],"ticket":{"rounds":1,"paths":["src/login.rs"]}}]}` |
| `POST /changes/{name}/stamps/carry` | `{"headCommit":"<commit>","stations":[{"station":"review","ticketRounds":1,"files":[{"path":"src/login.rs","status":"rechecked","hash":"<64 字元>","recorded":"<64 字元>"}]}]}` | `{"change":"add-login","state":"carried"}` |

- 一輪的內容格式與 `speclink review add-round` 從 stdin 收的內容相同，必須有 `**Scope**:` 行。
- `GET /changes/{name}/stamps` 只列有章的站，審查在前。那一站有未結的工單時，也照樣給出底下的章。`ticket` 是未結的工單：輪數，以及各輪涵蓋的檔；沒有未結的工單時沒有這個鍵。變更不存在時回 404 `not_found`。兩站都沒有章、還有程式任務沒做完、任務總數和蓋章時不同，或工單最後一輪還有必須修的發現時，回 409 `refused`。
- `POST /changes/{name}/stamps/carry` 送出你在 checkout 比對的結果，每個有章的站、每個檔都要有：
  - `headCommit` 是你比對檔案時的 commit。
  - `status` 是 `unchanged`、`rechecked`、`sameEdit` 或 `changed`，意思和 [`review carry`](#review-carry) 相同。`hash` 是檔案現在的指紋，檔案已經不在時省略。`recorded` 是你在章裡讀到的指紋，章沒有涵蓋這個檔時省略。`ticketRounds` 是你讀到的輪數，當時沒有未結的工單時省略。
  - 回應的 `state` 是 `carried`、`unchanged` 或 `needsRecheck`，只有 `carried` 會寫入。一次提交更新兩站的章並移除工單。
  - Server 拿 `recorded`、`ticketRounds`、站的清單與檔的清單和目前的比對。不同就表示你讀取之後有人改過章或工單：回 409 `refused`，什麼都不寫。重新讀取、重新比對即可。檔的清單必須是章與未結的工單涵蓋的檔；兩者都沒涵蓋的檔，只有 `status` 是 `changed` 才收。
  - 請求不對時回 400 `invalid_argument`：不是 commit 或指紋的值、不認得的 `station` 或 `status`、重複的站或檔、和兩個指紋矛盾的 `status`，或未結的工單沒有涵蓋的檔標成 `rechecked`。
  - Server 沒有程式碼，不會檢查比對的結果是不是真的。能送出不實結果的 editor，本來就能不檢查就蓋章。
- `GET /changes/{name}/review` 回 `change`、`rounds`、`lastRound` 與 `content`（工單原文）。每一輪有 `index`、`phase`、`patchHash`、`rules`、`scope` 與 `findings`（每項 `severity`、`path`、`text`）。`rules` 為 null，或是帶 `baseline`（`extend` 或 `replace`）與 `critical`、`warning`、`suggestion` 三個清單的物件；只有記錄了套用規則的首輪才有物件。
- 蓋章的 `scope` 是工單各輪 Scope 列過的檔案，在你工作目錄裡的內容指紋。`hash` 是檔案內容的 SHA-256（小寫十六進位）；UTF-8 文字檔先把 CRLF 換成 LF 再算。
- 工作目錄裡已經不存在的檔案放進 `missing`。`scope` 加 `missing` 必須剛好等於工單列過的檔案；Server 不重算指紋，只檢查檔案集合。
- 蓋章前，變更的寫碼任務必須全部完成。`accept: true` 表示最後一輪還有必須修的發現（CRITICAL／WARNING）也照樣蓋章。
- 蓋章的 body 可以帶選填的 `headCommit`：你的 checkout 目前的 commit。Server 只檢查形狀，把它記在章上；之後出現在變更回應的 `review.commit`（或 `verify.commit`）。只在那個 commit 含有你蓋章的內容時才送：`scope` 的每個檔在它上面的內容相同，`missing` 的檔都不在它上面；`speclink` CLI 只在這種情況送它。Server 也把 `missing` 記在章上，並由它的引擎數出最後一輪還留著的必須修的發現數（`outstanding`）。

### 討論

| 端點 | 請求 body | 成功回應 |
| --- | --- | --- |
| `POST /discussions` | `{"topic":"看板搜尋列","slug":"board-search-bar"}` | `{"slug":"board-search-bar","topic":"看板搜尋列","path":"discussions/board-search-bar.md"}` |
| `PUT /discussions/{slug}/context` | `{"content":"…"}` | `{}` |
| `POST /discussions/{slug}/rounds` | `{"mode":"interview","content":"…"}` | `{"round":1}` |
| `POST /discussions/{slug}/conclude` | `{"content":"…","hold":true}` | `{"restaleFlagged":[],"held":true}` |
| `POST /discussions/{slug}/promote` | `{"name":"add-search-bar"}` | `{"change":"add-search-bar"}` |
| `POST /discussions/{slug}/link` | `{"change":"add-auth"}` | `{"slug":"auth-scope","change":"add-auth"}` |
| `POST /discussions/{slug}/seal` | `{"change":"add-auth"}` | `{"slug":"auth-scope","change":"add-auth"}` |
| `POST /discussions/{slug}/archive` | 無 | `{"archivedTo":"discussions/archive/<檔名>"}` |
| `POST /discussions/{slug}/restore` | 無 | `{"slug":"board-search-bar","restoredFrom":"2026-11-10-board-search-bar.md"}` |
| `POST /discussions/{slug}/set-cut` | `{"cut":"cut 3","changes":["b","c"]}` | `{"slug":"talk-a","cut":"cut 3","changes":["b","c"],"previousChanges":["name-a"],"unpromoted":["c"],"changed":true}` |
| `DELETE /discussions/{slug}?force=true` | 無 | `{"slug":"board-search-bar"}` |

- `POST /discussions`：`slug` 選填，省略時由 `topic` 推導；必須是小寫英數字以單一連字號分隔，不合格回 400 `invalid_argument`。選填 `kind` 目前只接受 `improve`。選填 `fields` 是建立時就帶上的自由欄位。
- `conclude`：`hold: true` 表示結論之後記錄保留在途，還欠尚未建立的變更。回應的 `restaleFlagged` 列出因重寫結論而被打回的變更；`autoArchived: true` 只在結論順便封存了記錄時出現。
- `promote`：`name` 選填；選填的 `fields` 是新變更一開始就帶的自由欄位。`promote` 與 `seal` 都接受選填的 `last: true`，表示這是結論規劃的最後一個變更，會解除記錄的保留旗標。
- `seal`：變更必須先用 `link` 連到這個討論，否則回 409 `refused`。
- `POST /discussions/{slug}/restore`：搬回同一個 slug 最新的一份封存記錄，內容不變；`restoredFrom` 是它封存時的檔名。同一個 slug 已有進行中的記錄時回 409 `refused`；沒有封存的記錄時回 404 `not_found`。
- `POST /discussions/{slug}/set-cut`：`cut` 是刀編號，`changes` 至少一個名稱。回應和 `speclink discuss set-cut --json` 一樣有六個鍵。`changes` 是空的、或有名稱不是 kebab-case 時回 400 `invalid_argument`；討論不存在、或結論裡沒有這個編號的刀時回 404 `not_found`；討論已封存、有兩把刀是這個編號、或那一刀的列點無法原地改寫時回 409 `refused`。名稱和粗體裡的相同時回 200、`changed` 為 `false`，不寫入也不發事件。寫入之後，`GET /discussions/{slug}` 的 `content` 與 `cuts` 就是新的名稱。
- `DELETE /discussions/{slug}`：`force` 預設 `false`。已有輪的討論不帶 `force=true` 會回 409 `refused`；封存的討論不能刪，也回 409 `refused`。

### 專案層資料

| 端點 | 請求 body | 成功回應 |
| --- | --- | --- |
| `PUT /language` | `{"content":"# Language\n"}` | `{"created":true}` |
| `PUT /config` | `{"content":"schema: spec-driven\n","expectedRevision":16}` | `{"revision":17}` |
| `PUT /board-order`（加 `If-Match: "16"`） | `{"content":"{\"changes\":{\"add-logout\":\"a\"}}"}` | `{"revision":17}` |

- `PUT /language` 收整份共用詞彙文件，整份取代；`created` 表示這次是否建立了原本不存在的文件。`content` 是空的或只有空白時回 400 `invalid_argument`，文件不變。有寫入權限就能寫，不需要改工作流政策的權限。
- `PUT /config` 收整份設定文件；Server 先解析，解析不了回 422 `invalid_config`。`locale`、`spec_locale` 或 `conversation` 的值不在可用範圍內時（例如 `conversation: casual`），也回 422 `invalid_config`，而且在比對修訂號之前就回。
- `POST /context` 的 body 可帶 `change`，只取這個變更的文件；送 `{}` 就取全部。回應有 `snapshotId`、`digest` 與 `documents`，每份文件有 `path`、`content`、`revision` 與 `digest`。CLI 用它把 Server 上的文件鏡像到本機的唯讀目錄 `.speclink/context/`。
- 看板順序的 `content` 是一段 JSON 文字，形如 `{"changes":{"<變更>":"<排序鍵>"},"discussions":{…}}`。`PUT /board-order` 原樣存下內容。`GET /plan` 與 `POST /changes/{name}/rank` 會讀它，看不懂的那一段當作沒有排序；`rank` 寫回時只保留在途變更的排序鍵，討論那一段原樣帶回。

`GET /changes/{name}/validate` 的回應：

```json
{ "change": "add-login", "valid": true, "errors": [], "warnings": ["No delta specs found"] }
```

端點一次只驗一個變更。想一次驗多個，先 `GET /changes` 再逐一呼叫，CLI 的 `validate --all` 就是這樣做。

`GET /plan` 的回應：

```json
{
  "waves": [{ "index": 1, "changes": ["add-login"] }, { "index": 2, "changes": ["add-logout"] }],
  "changes": [
    { "name": "add-login", "wave": 1, "stage": "in-progress", "dependsOn": [], "overlaps": [], "blockedBy": [], "ready": true, "requirementOverlap": [], "archiveAfter": [] },
    { "name": "add-logout", "wave": 2, "stage": "proposed", "dependsOn": ["add-login"], "overlaps": [], "blockedBy": ["add-login"], "ready": false, "requirementOverlap": [], "archiveAfter": [] }
  ],
  "next": null,
  "skipped": []
}
```

依賴成環時回 409 `refused`，`message` 例如 `dependency cycle: add-login -> add-logout -> add-login`。

`GET /plan?strictOverlap=true` 回同一個形狀，另外多一個 `"strictOverlap": true`。這個標記只在嚴格重疊的計畫出現。舊版 Server 不認得這個查詢參數，會回一般的計畫而且沒有標記；用戶端看到沒有標記，就要當成「這台 Server 不支援」，不要把它當成嚴格重疊的計畫。

`GET /trace/{capability}` 的回應和 `speclink trace --json` 相同：

```json
{
  "capability": "csv-export",
  "requirements": [{ "name": "Export report as CSV", "source": "add-csv-export" }],
  "changes": [
    { "name": "add-csv-export", "archivedDir": "2026-10-07-add-csv-export", "fromDiscussion": "csv-export-scope", "evidence": [{ "taskId": "tsk_01M4…", "files": ["src/export.rs"] }] }
  ],
  "discussions": [{ "slug": "csv-export-scope", "archived": true, "promotedTo": [{ "change": "add-csv-export", "capabilities": ["csv-export"] }] }]
}
```

- `changes` 是動過這個 capability 的已封存變更，由舊到新。`fromDiscussion` 沒有來源討論時是 `null`；`evidence` 沒有記錄時是 `null`。
- capability 不存在時回 404 `not_found`，`message` 會列出名稱相近的 capability。

`GET /changes/{name}/evidence` 的回應：

```json
{ "change": "add-login", "entries": [{ "taskId": "tsk_01M4…", "taskDesc": "1.1 Add the login form", "touchedFiles": ["src/login.rs"], "recordedAt": "2026-10-07T03:12:45Z" }] }
```

- `{name}` 先找在途的變更，沒有時找已封存的變更（封存名稱，或變更名稱取最新一筆）。讀到已封存的變更時多一個 `archivedAs`。
- 變更存在但沒有記錄：`entries` 是空陣列。在途與已封存都沒有這個名稱：404 `not_found`。
- 每筆的 `actor`、`repo`、`headCommit` 有值才出現。
- 回應一定帶 `change`。較早的 Server 只讀在途的變更而且不帶這個鍵；CLI 的 `evidence show` 沒看到它就以非零結束，不會把空集合印成「沒有記錄」。

### 技能

`POST /skills` 回這個專案的 checkout 該安裝的技能。它只讀資料，reader 也能呼叫。

```text
POST /skills
{"targets":[{"tool":"claude"},{"tool":"my-agent","custom":{"invocation":"tool-call"}}],"contents":true}
→ {"version":"v1.76.0","targets":[{"tool":"claude","skills":[{"name":"apply","digest":"<摘要>","content":"…"}]},{"tool":"my-agent","skills":[…]}]}
```

- `targets` 列出要哪些工具的技能，至少一個、最多 32 個。內建工具只寫 `tool`；自訂工具另外帶 `custom.invocation`。不認得的工具回 400 `invalid_argument`。
- `contents` 為 `true` 才回每支技能的全文（`content`）；省略時只回 `name` 與 `digest`，用來比對本機的技能檔是不是最新的。
- `version` 是技能的版本，和握手的 `skills.version` 相同。
- 技能的文字是給「checkout 裡沒有規格檔」的專案用的版本：讀寫規格都經動詞，不寫規格資料夾的路徑。兩支 worktree 技能只在工作流設定開啟 `worktree` 時出現。宿主設定了技能清單時，只回清單裡的技能。

### <a id="bundles"></a>匯出與匯入的包

`GET /export` 回一個包，裡面是這個 repo 的全部文件。`POST /import` 把一個包整批寫進空的 repo。包有兩個版本，用 `formatVersion` 區分：

| | 第 1 版 | 第 2 版 |
| --- | --- | --- |
| 每份文件怎麼標示 | 文件種類（`document` 物件） | 字串鍵（`key`） |
| 誰產生 | 較早的桌面 app | `GET /export`、現在的桌面 app |
| `POST /import` 收不收 | 收 | 收 |
| 匯入的回應 | 每份文件各一筆結果 | 範圍版本號與文件數 |

第 2 版：

```json
{
  "formatVersion": 2,
  "scopeVersion": 16,
  "documents": [
    { "key": "changes/add-login/proposal.md", "content": "## Why\n…", "digest": "sha256:<64 個十六進位字元>" },
    { "key": "config.yaml", "content": "schema: spec-driven\n", "digest": "sha256:<…>" }
  ]
}
```

- `key` 是文件在儲存裡的鍵，例如 `changes/<變更>/.meta.yaml`、`changes/<變更>/<artifact 路徑>`、`changes/<變更>/.evidence.json`、`specs/<capability>/spec.md`、`discussions/<代號>.md`、`config.yaml`、`LANGUAGE.md`、`board/order`，以及 `archive/changes/<封存名稱>/<文件>` 與 `archive/discussions/<建立日期>-<代號>.md`。
- `digest` 是 `sha256:` 加上 `content` 的 SHA-256（小寫十六進位）。
- `scopeVersion` 是匯出當時的範圍版本號，也是回應的 `ETag`。匯入時會忽略它，所以匯出的回應可以原封不動拿去匯入。
- 匯出的文件依鍵排序。匯出期間 repo 一直被改動時回 503 `unavailable`，稍後再試。
- 匯入成功回 `{"scopeVersion":17,"documents":2}`。

第 1 版：

```json
{
  "formatVersion": 1,
  "scope": { "project": "acme", "repo": "backend" },
  "projectRevision": 0,
  "documents": [
    { "document": { "type": "changeArtifact", "change": "add-login", "artifact": "proposal.md" }, "content": "## Why\n…", "digest": "sha256:<…>" }
  ]
}
```

- `document.type` 是 `changeMeta`、`changeArtifact`、`changeEvidence`、`canonicalSpec`、`discussion`、`workflowConfig`、`archivedChange`、`language` 或 `boardOrder`，各自帶該種類需要的名稱欄位。入口把它換成鍵再匯入。
- `scope` 必須等於請求綁定的專案與 repo，否則回 409 `refused`。
- 匯入成功回 `{"projectRevision":17,"documents":[{"document":{…},"outcome":"created"}]}`。

兩個版本共同的規則：

- 目標 repo 必須是空的，否則回 409 `refused`，什麼都不寫。
- `POST /import` 只收空的 repo。取代模式（讓已經有文件的範圍等於包）與試跑只在宿主的程式呼叫 `host.importScope` 時提供，見 [Node SDK](sdk-node.zh-TW.md#export-import)。body 帶 `mode` 或 `dryRun` 欄位時不是包的形狀，回 422。
- 全部文件在一次提交寫入：全部成功，或全部不寫。提交帶一筆 `scope-imported` 事件，payload 是 `documents`（寫入的份數）。宿主的程式以取代模式匯入時，這筆事件多一個 `removed`（刪除的份數）。
- 每份文件都會檢查：鍵要符合引擎的命名規則、`digest` 要等於內容的摘要、同一個鍵不能出現兩次。任何一項不過回 400 `invalid_argument`，`message` 指出第一份有問題的文件。
- body 不是 JSON 回 400；是 JSON 但不是包的形狀回 422；`formatVersion` 不是 1 也不是 2 回 409 `refused`，`message` 以 `unsupported bundle format version` 開頭。
- body 超過匯入的大小上限回 413。上限由宿主設定，預設 32 MiB。宿主的 Web 框架自己的本文上限不能比它小。

## <a id="response-fields"></a>清單與詳情的選填欄位

下列選填欄位沒有值時，整個鍵都不出現。用戶端遇到缺席的欄位，不要自己補預設值。

### `GET /changes` 的每一項

必定出現：`name`、`summary`、`status`、`completedTasks`、`totalTasks`。

選填：

| 欄位 | 內容 |
| --- | --- |
| `startedAt` | 開工日期，格式 `YYYY-MM-DD`；沒開工就不出現 |
| `createdBy`、`created` | 建立者與建立日期 |
| `fromDiscussions` | 來源討論代號清單 |
| `claimedBy` | 認領人；沒人認領就不出現 |
| `claimedById`、`claimedAt` | 認領人的識別，以及認領的時間（照變更資料記的原樣）。各自有記錄才出現：沒有識別的認領就沒有 `claimedById`。識別是宿主給這個人的那一個，讀得到專案的人都看得到，所以宿主不要拿機密的值當識別 |
| `deltaCapabilities` | 這個變更的 delta 規格動到的 capability |
| `restaleFrom` | 重寫了結論、需要這個變更重新吸收內容的來源討論代號 |
| `metaError` | metadata 壞掉時的原因 |
| `modifiedAt` | 這個變更底下的文件最後一次被修改的時間，RFC 3339 的 UTC 時間；儲存答不出來時不出現 |
| `review`、`verify` | 審查站與驗證站的狀態，見下方[品質關卡的狀態物件](#station-state)。清單項不帶 `scope` 與 `missing` |
| `branch` | 開工時記下的分支，或落地回報給的分支 |
| `landedCommit` | 落地回報的 commit |
| `fields` | 自由欄位；沒有欄位時不出現 |
| `whyExcerpt` | 提案第一個 Why 段落裡第一個有內容的行的原文，不截斷；規則和 [`list --json --detail`](#list-detail) 的同名鍵相同 |
| `stage` | `proposed`、`in-progress` 或 `ready`，用引擎的同一條階段規則算出。metadata 壞掉時不出現 |
| `createdById` | 建立者的識別，照 metadata 記的原樣。和 `claimedById` 一樣，宿主不要拿機密的值當識別 |
| `readyAt` | 任務全部完成的日期，格式 `YYYY-MM-DD`；只在這個變更目前至少有一個任務、而且全部勾完時出現 |
| `openQuestions` | 設計文件裡還沒決定的問題數；規則和 [`list --json --detail`](#list-detail) 的同名鍵相同。沒有設計文件、設計文件沒有 `## Open Questions` 段落，或 metadata 損壞時不出現。舊版 Server 不送這個欄位 |

```json
{ "name": "add-login", "summary": "", "status": "in-progress", "completedTasks": 0, "totalTasks": 2, "startedAt": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "created": "2026-10-07", "modifiedAt": "2026-10-07T03:12:45Z", "review": { "state": "inProgress" }, "verify": { "state": "none" }, "branch": "speclink/add-login", "whyExcerpt": "登入需要第二道規則。", "stage": "in-progress" }
```

`speclink list --json` 只輸出其中的 `restaleFrom`、`metaError`、`deltaCapabilities`、`created`、`modifiedAt` 與 `fields`，不輸出 `review`、`verify`、`branch` 與 `landedCommit`。帶上 `--detail` 時，它另外輸出 `review`、`verify`、`branch`、`createdBy`、`fromDiscussions`、`whyExcerpt`、`stage`、`startedAt`、`createdById`、`readyAt` 與 `openQuestions`，用 `landedCommit` 組出 `landed`，用 `claimedBy`、`claimedById`、`claimedAt` 組出 `claimed`。見 [`speclink list --json --detail`](#list-detail)。`GET /changes` 一定帶 `summary`，空字串也照送；`list --json` 遇到空字串就不輸出 `summary`。

### `GET /changes/{name}`

必定出現：`changeName`、`schemaName`、`isComplete`、`applyRequires`、`artifacts`（每項 `id`、`outputPath`、`status`，被擋住時多 `missingDeps`）。每份文件另有 `required`，意義和 [`speclink status --change <change> --json`](#status-json) 相同。舊版 Server 不送它：缺少 `required` 時讀作沒有資料，不是 `false`。

選填欄位：

- `created`（只有 metadata 同時記了 schema 與建立日期時才出現）、`fromDiscussions`、`deltaCapabilities`、`createdBy`、`createdWith`、`startedAt`、`startedBy`、`claimedBy`。
- `claimedById`、`claimedAt`：認領人的識別與認領的時間，規則和上面變更清單的相同。
- `createdById`、`readyAt`：建立者的識別與就緒日，規則和上面變更清單的相同。
- `review`、`verify`：品質關卡的狀態物件。已蓋章的站在這裡多帶 `scope`，章有記下時另有 `missing`。
- `branch`：開工時記下的分支，或落地回報給的分支。
- `landedCommit`、`landedAt`、`landedBy`：落地回報的 commit、回報時間（RFC 3339）與回報的人。
- `fields`：自由欄位。

CLI 遠端模式的 `show` 與桌面 app 的詳情頁都靠這些欄位。

```json
{ "changeName": "add-login", "schemaName": "spec-driven", "isComplete": false, "applyRequires": ["tasks"], "artifacts": [{ "id": "tasks", "outputPath": "tasks.md", "status": "done", "required": true }], "created": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "createdWith": "claude", "startedAt": "2026-10-07", "startedBy": "Demo <demo@example.com>", "branch": "speclink/add-login", "landedCommit": "0123456789ab", "landedAt": "2026-10-08T10:10:00+08:00", "landedBy": "Demo <demo@example.com>", "fields": { "ticket": "PROJ-1" } }
```

### <a id="station-state"></a>品質關卡的狀態物件

變更清單項與單筆變更的 `review`、`verify` 是同一個形狀：

| 欄位 | 內容 |
| --- | --- |
| `state` | `none`（沒有工單也沒有章）、`inProgress`（有未結的工單）或 `stamped`（已蓋章）。遇到不認得的值，當成沒有資料 |
| `stampedAt`、`stampedBy`、`stampedWith` | 蓋章的日期（`YYYY-MM-DD`）、蓋章的人與使用的 agent；只在已蓋章時出現 |
| `stampedAtTime` | 變更資料記下的蓋章時間：RFC 3339、帶時區、到秒。資料只記了日期時不出現 |
| `carriedAt` | 變更資料記下的沿用時間：章在合併時沿用過才有，RFC 3339、帶時區。沒有沿用過就不出現 |
| `rounds` | 已蓋章：蓋章前工單走了幾輪。有未結的工單：工單目前的輪數；工單解析不了時不出現 |
| `tasksTotal` | 蓋章時的任務總數 |
| `outstanding` | 蓋章時最後一輪還留著的必須修的發現數（CRITICAL／WARNING）。大於 0 代表蓋章時帶了 `accept: true`。這個記錄之前蓋的章沒有 |
| `commit` | 蓋章的用戶端回報的 commit。Server 不檢查它。`speclink` CLI 只在章涵蓋的檔在 HEAD 上的內容和工作目錄相同時才回報 HEAD |
| `scope` | 蓋章涵蓋的每個檔案的 `path` 與 `hash`。只在單筆變更的回應出現 |
| `missing` | 蓋章時已不在工作目錄的路徑，也就是蓋章請求的 `missing`。只在單筆變更的回應出現，而且至少有一條時才出現 |

```json
{ "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "stampedBy": "Demo <demo@example.com>", "stampedWith": "claude-code", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab", "scope": [{ "path": "src/login.rs", "hash": "<64 字元>" }] }
```

- Server 只回報事實。「蓋章後檔案有沒有變」要由有 checkout 的用戶端自己判斷：拿 `scope` 的指紋比對工作目錄，再比對 `tasksTotal` 與目前的任務總數。
- 變更的 metadata 壞掉時，或 Server 還不回報關卡狀態時，`review` 與 `verify` 兩個鍵都不出現。用戶端把這兩種情況都當成沒有資料。
- 舊版 Server 不送 `outstanding`、`stampedAtTime`、`carriedAt` 與 `missing`；用戶端把沒有的鍵讀作沒有記錄。

### <a id="archived-items"></a>`GET /archived` 的每一項

必定出現：`datedName`、`date`、`name`、`specCount`、`fromDiscussions`。

選填：`tasksTotal`、`tasksDone`、`createdBy`、`createdById`、`fields`、`deltaCapabilities`（delta spec 的 capability，依名稱遞增，個數等於 `specCount`）、`whyExcerpt`（封存的提案第一個 Why 段落裡第一個有內容的行的原文，不截斷；值和 [`list --archived --json`](#list-archived) 的同名鍵相同），以及兩個關卡的結局 `reviewOutcome` 與 `verifyOutcome`。結局的值是 `none`（沒跑這一站）、`stamped`（已蓋章）或 `notPassed`（帶著未結的工單封存）。封存的文件裡有工單就是 `notPassed`，章還留在 metadata 也一樣。

### <a id="archived-change"></a>`GET /archived/{name}` 的回應

`{name}` 照 `artifact cat --change` 的規則找：封存名稱就是那一筆封存，變更原本的名稱取它最新的一筆封存。同名的進行中變更不會擋住它的封存：這條路由不回進行中的變更。沒有已封存的變更叫這個名稱時，Server 回 404 `not_found`。`GET /changes/{name}` 對已封存的名稱照舊回 404。這條路由只讀取。內嵌引擎的宿主裡，這條路由先以 `show` 問執行前掛鉤。

必定出現：`name`（變更原本的名稱）、`archivedAs`、`archivedAt`（值和 `show --json` 的相同）。

選填：`archivedBy`、`schemaName` 與 `created`（成對出現）、`fromDiscussions`、`restaleFrom`、`deltaCapabilities`、`review`、`verify`、`branch`、`landedCommit`、`landedAt`、`landedBy`、`fields`、`createdBy`、`createdById`、`claimedBy`、`claimedById`、`claimedAt`、`startedAt`、`readyAt`、`metaUnreadable`。這些鍵的名稱與意思和 `GET /changes/{name}` 及變更清單裡的相同。關卡的 `state` 是 `stamped` 或 `notPassed`，已蓋章的關卡帶它的 `scope`。`metaUnreadable` 只在已封存的 metadata 無法解析時出現，值是 `true`，這時回應沒有 `review`、`verify` 與 `readyAt`。回應沒有文件內容：文件從 `GET /archived/{datedName}/artifacts/{path}` 讀。不認得 `notPassed` 的用戶端把該關卡讀作未知。

```json
{ "name": "add-login", "archivedAs": "2026-11-30-add-login", "archivedAt": "2026-11-30T10:20:00+08:00", "schemaName": "spec-driven", "created": "2026-11-01", "deltaCapabilities": ["auth"], "fields": { "archive-reason": "程式碼在另一個 repo" }, "review": { "state": "stamped", "stampedAt": "2026-11-29", "rounds": 2, "tasksTotal": 5, "scope": [{ "path": "src/login.rs", "hash": "<64 字元>" }] }, "verify": { "state": "notPassed" } }
```

### `GET /discussions` 的每一項

必定出現：`slug`、`topic`、`status`、`rounds`、`created`、`path`、`archived`。示範用 server 也一定會填 `concluded`（結論段是否已寫）與 `hold`（是否保留在途）。

選填：`createdBy`、`createdById`（建立者的識別）、`modifiedAt`（儲存回報的最後修改時間，RFC 3339 的 UTC 時間）、`kind`（改進討論為 `improve`）、`fields`（自由欄位），以及 `promotedTo`——這則討論已轉出的變更名稱，依轉出先後排列。`promotedTo` 直接取自討論記錄，沒有轉出過就不出現。`GET /discussions/{slug}` 的 `info` 與 `GET /discussions/search` 的命中項用同一組欄位。

```json
{ "slug": "board-search-bar", "topic": "看板搜尋列", "status": "promoted", "rounds": 1, "created": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "modifiedAt": "2026-10-08T02:00:00Z", "promotedTo": ["add-search-bar"], "concluded": true, "hold": true, "path": "discussions/board-search-bar.md", "archived": false }
```

### `speclink list --json` 的本機 `worktree` 欄位

本機模式的 `list --json` 可能在某個變更上多一個 `worktree` 物件，表示這個變更正在某個 git worktree 裡實作：

```json
{ "completedTasks": 3, "name": "add-dark-mode", "status": "in-progress", "totalTasks": 5, "worktree": { "path": "/path/to/speclink.worktrees/add-dark-mode", "branch": "speclink/add-dark-mode" } }
```

- `path` 是 worktree 目錄的絕對路徑，`branch` 是完整分支名（`speclink/<變更>`）。
- 只在這些條件都成立時出現：本機模式、從主 checkout 執行、工作流設定開啟 `worktree`，而且找得到這個變更對應的 worktree。其他情況整個鍵都不出現。
- 遠端模式的 `list` 永遠不帶這個欄位，因為 Server 不知道你本機的 checkout。所以沒有 worktree 時，兩種模式的輸出逐欄一致。
- 欄位出現時，這一項的值全部取自 worktree 裡的副本，不是主 checkout 的，例如 `completedTasks`、`totalTasks`、`status`、`metaError` 與 `deltaCapabilities`。`show` 也讀同一份 worktree 副本，所以兩者的 `deltaSpecs`、`deltaCapabilities`、`stage` 等值相同；`show` 的輸出不帶 `worktree` 物件。`artifact cat` 仍然讀主 checkout。
