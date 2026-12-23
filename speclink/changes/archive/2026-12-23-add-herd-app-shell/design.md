## Context

討論 `speclink-herd-app` 定案：新 app 分四步做，第一步拆成五個變更，這是第一個。後面四個（終端機、Herdr 用法段落與設定頁、開關 agent、hc 更新）都建在這裡的視窗、hc 連線與左欄上。

目前的狀態：

- repo 已有一個 Tauri app（`apps/desktop`）：`core` 是不依賴 Tauri 的邏輯 crate，`src-tauri` 是殼，前端用 React、Tailwind 與 `@speclink/ui`。新 app 照同樣的分法
- herdr-core 0.1.23 的介面是 JSON-RPC 2.0，在 socket 上一行一則訊息，協定版本（generation）是 1。`terminal.list` 回傳每個終端機的 `address`、`cwd`、`foreground`（目前程式的名稱、argv 與資料夾）、`labels`、`status`（`state`、`kind`、`title`、`msg`、`app`）、`title`、`turn`、`created_ms`；`events.subscribe` 先給一份快照，再送 `created`、`finished`、`status`、`labels`、`title` 等事件，每 15 秒一次心跳。終端機換資料夾時沒有事件
- 任何 `hc` 指令都會啟動已停止的核心，所以讀資料不能靠執行 `hc`
- Speclink Desktop 開過的專案存在它自己 WebView 的 localStorage，其他 app 讀不到

## Goals / Non-Goals

**Goals:**

- 打開 app 就看得到每個專案有哪些 agent、編號、狀態與正在做的事
- 連不上 hc 時，使用者知道原因與下一步
- 後面四個變更可以直接沿用連線、專案清單與左欄，不必重做

**Non-Goals:**

- 終端機的輸入輸出：`add-herd-terminal`。這一刀的主區只顯示最後幾行文字
- 設定頁、寫入 `~/.claude/CLAUDE.md` 與其他 agent 的規則檔：`add-herd-agent-guide`
- 開啟、關閉、重新打開 agent，貼標籤，以及沒有 Speclink 的專案畫面：`add-herd-agent-start`
- 檢查與更新 hc：`add-herd-core-updates`。版本不合時只給指令
- 看板、路線圖、規格與手冊等 Speclink 內容，以及判斷專案有沒有 Speclink：第二步與第三步
- 從 Speclink Desktop 開過的專案帶入清單：討論結論列了這一項，但那份清單存在 Desktop 的 WebView 裡，讀不到。要做的話，得先讓 Desktop 把清單寫成檔案，這次不改 Desktop
- 其他機器上的終端機（位址是 `machine/t7` 的）：左欄只列這台電腦的
- 替使用者記下「看過了」：這一刀只讀其他 app 貼的標籤；要等主區是真正的終端機，看它才算看過，由 `add-herd-terminal` 寫入標籤
- 英文介面、自動更新、公證、第三方授權清單、release 安裝檔、Windows 的連線：第四步
- 把 hc 包進 app：會和使用者自己裝的版本分岔（討論已排除）

## Decisions

### D1：新 app 照 Speclink Desktop 的分層

`apps/herd/core`（crate `speclink-herd-core`）放全部判斷：連線、專案歸類、清單保存、每一列的內容。不依賴 Tauri，可以單獨 `cargo test`。`apps/herd/src-tauri`（crate `speclink-herd`）只接線：把 core 的狀態送給前端、把前端的動作交給 core、開資料夾選擇器、在 Finder 打開。`apps/herd/src` 是 React 前端，只呈現 core 給的狀態。

`speclink-herd-core` 這一刀只從 `speclink-core` 取用存檔的函式（D7）：左欄只需要 git 的資料夾結構與 hc 的資料。第二步要讀看板時再接 `speclink-host`。

macOS 關閉視窗時 app 留在 Dock，只隱藏視窗。視窗在全螢幕時先離開全螢幕，等動畫跑完（0.7 秒）再隱藏；直接隱藏會留下一片黑的桌面空間。

不採用的做法：把新畫面放進 `apps/desktop`，不用 Herdr 的人會多一整套用不到的介面（討論已排除）。

### D2：直接連 hc 的 socket，讀取時不執行 hc

core 用標準函式庫的 Unix socket 連線，先送 `hello`（`generation` 為 1），再確認 `methods` 含 `terminal.list`、`events.subscribe`、`terminal.read`。訂閱用一條連線（訂閱後那條連線只收通知），其他呼叫各開一條短連線，每次呼叫逾時 10 秒。訂閱的連線 40 秒沒有任何訊息（心跳是 15 秒）就視為斷線。

不引入非同步執行環境：一條背景執行緒讀事件、一條執行緒定時重讀，已足夠。

不採用的做法：執行 `hc events` 或 `hc ls` 讀資料，會把使用者停掉的核心叫起來，也要多管子程序。

### D3：事件只當通知，清單一律重讀

收到事件後合併 200 毫秒內的其他事件，再呼叫一次 `terminal.list`，用整份結果重算左欄；心跳與 `doc` 事件（Herdr 存版面用，很頻繁）和終端機無關，不觸發重讀；另外每 10 秒重讀一次，因為換資料夾沒有事件。狀態只有一個來源，不必逐種事件更新局部資料，斷線接回與 `missed` 事件也走同一條路。

不採用的做法：逐一套用事件內容，每多一種事件就多一段更新邏輯，漏一種就會顯示舊資料。

### D4：連線狀態分成五種

core 對外只有五種狀態：`connected`、`notInstalled`、`notRunning`、`incompatible`、`unsupportedPlatform`。

- 連不上 socket 時找 `hc` 執行檔：依序看 `PATH` 的各資料夾、`~/.local/bin`、`/opt/homebrew/bin`、`/usr/local/bin`。從 Finder 打開的 app 拿到的 `PATH` 很短，所以要另外看後三個
- 找得到是 `notRunning`，找不到是 `notInstalled`
- 連得上、但核心給不出 app 能用的內容，是 `incompatible`，附上 `hello` 給的版本（拿得到的話）。包含 `hello` 被拒絕（例如 `unsupported_generation`）、`methods` 少了 D2 列的任何一個，以及訂閱或第一份清單被拒絕、讀不懂。不細分被拒絕的原因：這時核心確實在執行，說「hc 沒在執行」反而是錯的
- 讀到第一份清單之前就斷線或逾時，和連不上 socket 相同：找得到 `hc` 是 `notRunning`，找不到是 `notInstalled`
- 第一份清單讀到了才算 `connected`；之後的重讀失敗就重新連線，由上面的規則決定顯示什麼，不會停在舊的清單
- Windows 的 hc 用另一種管道，這次不做：連線程式以 `cfg(unix)` 包住，Windows 一律回報 `unsupportedPlatform`，讓三個平台的 CI 都能編譯與測試其他部分

「啟動 hc」執行找到的 `hc`，參數是 `ls`，由它叫醒核心。結束碼不是 0 時回傳 stderr 第一個有內容的行；那一行是 JSON 時（hc 的輸出不是終端機時的寫法）取出裡面的 `error.message`；什麼都沒寫時回傳結束碼或訊號。只有使用者按下按鈕才會執行。

不用 `hc server start`（任務 2.1 寫的是這個做法，品質關卡第一輪改掉）：它把呼叫者的環境交給核心，而從 Finder 打開的 app `PATH` 很短，之後開的終端機都會找不到 `claude`。一般的指令叫醒核心時，hc 會讀使用者的登入環境。兩種做法都以隔離的核心實測過（hc 0.1.23）。也不自己呼叫登入 shell：每種 shell 的寫法不同。

### D5：用 .git 判斷 worktree，不執行 git

歸類要對每個終端機的資料夾做，而且每次重讀都做，所以只讀檔案：從資料夾往上找 `.git`。它是資料夾時，所在處就是主資料夾；它是檔案時，讀 `gitdir:` 指到的位置，那裡有 `commondir` 檔才是 worktree，由 `commondir` 得到主資料夾。submodule 的 `.git` 也是檔案，但沒有 `commondir`，當成獨立的 git 專案。

資料夾先解析成真實路徑（macOS 的 `/tmp` 是連結），換成主資料夾的相同位置後，再和清單比對，以完整的路徑片段比較，取最長的符合者。同一個資料夾的結果在一次重讀內共用。

專案可能在斷線的網路磁碟上，讀檔會卡住，所以重算時不鎖住狀態：先複製清單與終端機，算完再確認期間沒有變化才送出。重算之前先送出不讀檔就知道的內容：剛打開 app 時是清單上每個專案的名稱，`reading` 為 true，已連上時左欄在專案底下寫「讀取中…」，不寫「沒有執行中的 agent」；移出專案時是拿掉那個專案後的內容，它的 agent 先歸到清單上包住它的專案，選到的畫面才不會跳掉。檔案讀完再送出完整的一份。資料夾一直沒有回應時，左欄不再更新，直到它回應為止；加入專案本來就要讀資料夾，也會等它。

不採用的做法：執行 `git rev-parse --git-common-dir`，十幾個終端機每 10 秒各開一個程序，而且從 Finder 打開的 app 不一定找得到 git。

### D6：列的內容由 core 算好

core 把 `terminal.list` 的每一筆轉成一列：`address`、`agent`（圖示用的種類）、`state`、`waiting`、`seen`、`doing`、`folder`、`created`。前端只負責翻成文字與排版，不看 hc 的原始欄位。

- agent 的種類：先看 `status.app`，再看 `foreground` 的程式名稱、argv 第一項的檔名（Claude Code 的程式名稱是版本號，名字在 argv 第一項），最後是 argv 第二項的檔名（只在程式是 `node` 或 `bun` 時看，用 node 執行的 agent 名字在這裡；其他程式的第二項是檔案，例如 `vim codex`）。對照表有 Claude Code、Codex、Pi、Antigravity；回報過狀態但不在表上的是「其他 agent」；從沒回報過狀態、也不在表上的是「終端機」
- `doing` 給結構而不是句子：`{ kind: "speclink", skill, name }` 或 `{ kind: "text", text }`，做法的中文名稱放在前端的訊息檔
- 順序依 `created_ms`，相同時依編號。等使用者的 agent 只改顏色、不移到最上面：列會跳動的話，使用者容易點到別的 agent

### D7：專案清單存在 app 自己的設定資料夾

檔案是 app 設定資料夾（macOS 是 `~/Library/Application Support/app.speclink.herd/`）裡的 `projects.json`，內容是 `{ "version": 1, "projects": [{ "path": "/work/acme-web" }] }`，順序就是顯示順序。寫入用 `speclink-core` 的 `util::write_file`，和 Speclink Desktop 的設定檔相同：先寫同資料夾的暫存檔再改名。暫存檔因權限寫不出來，或改名失敗（例如 Windows 上檔案正被佔用）時，它會退回直接寫原檔；磁碟滿等其他失敗不動原檔。寫入失敗時畫面上的清單維持寫入前的樣子，並顯示錯誤。

不採用的做法：另寫一份「改名失敗就放棄」的版本。它能保證舊檔不變，但 repo 會有兩套存檔的寫法；清單只有路徑，壞掉時會留備份、重新加入也很快。

加入與移出之前都重讀檔案，把這次的改動套在檔案現在的內容上：開發版與安裝版用同一個識別碼，共用這個檔。

內容讀不懂時，把原檔改名為 `projects.json.bak`（已有同名備份就覆蓋），以空清單開始並在畫面說明。改不了名，或只是暫時讀不到檔案時，原檔留在原處，畫面說出它的位置；檔案還讀不出來的期間，加入與移出都回報錯誤，不覆蓋它。

專案名稱取資料夾名稱，不存檔。兩個專案同名時，左欄在名稱後面加上層資料夾的名稱。

### D8：左欄與主區沿用 @speclink/ui

沿用的元件：`Wordmark` 旁的圖示與名稱排法、`NavItem`（列的互動樣式）、`StatusPill`（狀態）、`EmptyState`（空清單與四種連不上的說明）、`Callout`（清單檔壞掉、啟動失敗、沒有加入）、`Toaster`（打開資料夾或移出清單失敗，和 Desktop 相同）、`CommandChip`（安裝與更新指令）、`SectionHeader`（專案的標題列）、`Button`、`DropdownMenu`（專案選單，圖示與危險變體和 Desktop 的專案選單相同）、`AlertDialog` 的外框（加入專案對話框，和 Desktop 的專案選擇相同）。現有的元件少了需要的東西時，在 `@speclink/ui` 為它加變體或選填的屬性，不在 `apps/herd` 另寫同用途的元件：`NavItem` 多一種兩行的排法，`SectionHeader` 多截短與標記，`CommandChip` 多複製鈕的名稱。平台判斷從 `apps/desktop` 搬到 `@speclink/ui`，兩個 app 共用。

狀態的顏色照正典「介面狀態語意色分層」：主色不表示狀態，「工作中」用進行中的藍色。

agent 的圖示用各家自己的標誌，放在 `apps/herd/src/agentIcons.tsx`，其餘圖示用 `lucide-react`。根樣式引入 `@speclink/ui` 的主題，並把可點元素的游標設成箭頭，和 Desktop 相同。

介面文字放在 `apps/herd/src/i18n/messages.ts`，語言固定為 `zh-TW`；第四步加英文時只需補另一個語言的字典。

### D9：主區每兩秒讀一次最後 40 行

選到一列後，前端每 2 秒請 core 呼叫 `terminal.read`，去掉結尾的空白行後取最後 40 行。`lines` 固定為 0，只讀目前畫面：`lines` 大於 0 時，herdr-core 對全螢幕程式是用捲動畫面的方式讀歷史，會干擾使用者同時在 Herdr 裡看的畫面。視窗隱藏時停止。輸出改變沒有事件，所以只能定時讀；`add-herd-terminal` 接上原始資料流後，這一段會整個換掉，所以不做顏色與捲動。

選到的終端機從清單消失時，主區改成說明它已經結束，並清掉選取。

### D10：本機安裝用獨立的腳本，版本跟著 workspace

`scripts/desktop/herd-install.mjs` 做三件事：建前端、用 tauri 打包 app、加上 `--install` 時覆蓋安裝。簽章身分的查找與選擇、執行指令、覆蓋安裝都沿用 `scripts/desktop/desktop-install.mjs` 匯出的函式。覆蓋安裝先拷到 `<app>.new`，再把舊版改名成 `<app>.old`、新版改名到位，最後才刪舊版；中途失敗時舊版還在原處。Windows 的 `npm` 是 `npm.cmd`，要經過 shell 才找得到，由共用的執行函式處理。不需要 updater 的簽章金鑰，因為不產生更新包；也沒有內建的 `speclink`，所以沒有引擎版號要比對。

`apps/herd/src-tauri/tauri.conf.json` 不寫 `version`，由 Cargo 的 workspace 版本決定，發版流程不必多改一處。識別碼是 `app.speclink.herd`，產品名稱是「Speclink Herd」，開發用的埠是 1430（Desktop 用 1420）。

`npm run dev:herd` 啟動開發版：它執行 tauri dev，前端由 vite 供應。

### D11：測試鏈與 CI 多一個測試面

`test:all` 在 `apps/desktop` 之後加 `npm test -w apps/herd`。`.github/workflows/ci.yml` 的 build-and-smoke job 加 Herd 的測試步驟，並在 `cargo test --workspace` 之前建 `apps/herd` 的前端，因為 tauri 在編譯時就要內嵌它。phase3-e2e 只編 `speclink-desktop`，不必加。`.dockerignore` 比照 desktop 排除 `apps/herd/dist` 與 `apps/herd/src-tauri/gen`，但不排除整個資料夾，因為 cargo 需要每個成員的 `Cargo.toml`。

`cargo test --workspace` 的本機前置多一行建 `apps/herd` 前端，寫進開發文件的中英兩版。

## Implementation Contract

**行為**

- 打開 app：已連上時左欄列出各專案的 agent；沒有專案時主區引導加入；連不上時主區顯示 D4 的四種說明之一，左欄仍列出專案；還沒讀完各專案的檔案時先列出專案，已連上時在底下寫「讀取中…」
- 結束 app、關閉視窗、把專案移出清單，都不會送出任何會改變終端機的呼叫。這一刀會呼叫的 hc 方法只有 `hello`、`terminal.list`、`events.subscribe`、`terminal.read`（`lines` 為 0），會執行的 hc 指令只有使用者按下按鈕後的 `hc ls`

**core 給前端的狀態**（serde camelCase，前端以事件 `herd-state` 接收整份，也可以主動取一次）

```json
{
  "connection": { "state": "connected", "version": "0.1.23" },
  "projects": [
    {
      "path": "/work/acme-web",
      "name": "acme-web",
      "missing": false,
      "rows": [
        {
          "address": "t17p",
          "agent": "claude",
          "program": "claude",
          "state": "blocked",
          "waiting": "permission",
          "seen": false,
          "doing": { "kind": "speclink", "skill": "speclink-apply", "name": "bulk-export" },
          "folder": "/work/acme-web-worktrees/bulk-export",
          "created": 1798005622324
        }
      ]
    }
  ],
  "found": [{ "path": "/work/acme-api", "name": "acme-api", "terminals": 3 }],
  "notice": null,
  "reading": false
}
```

| 欄位 | 值 |
| --- | --- |
| `connection.state` | `connected`、`notInstalled`、`notRunning`、`incompatible`、`unsupportedPlatform` |
| `connection.version` | hc 的版本；不知道時是 null |
| `agent` | `claude`、`codex`、`pi`、`antigravity`、`other`、`terminal` |
| `state` | `blocked`、`working`、`done`、`error`、`idle`；沒有回報時是 null |
| `waiting` | `permission`、`question`、`auth`；不是 `blocked` 或沒有原因時是 null |
| `seen` | 標籤 `herdr.seen` 或 `flockbell.seen` 等於 `turn` 時是 true |
| `doing` | `{ kind: "speclink", skill, name }` 或 `{ kind: "text", text }` |
| `notice` | 清單檔壞掉時是 `{ kind: "projectsReset", backup }`，否則 null |
| `reading` | 還沒讀完各專案的檔案時是 true：這時 `rows` 與 `found` 是空的，`missing` 是 false，都還不是結論 |

**前端呼叫的 Tauri command**：`herd_state`、`add_project`（`path`，回傳 `added` 或 `alreadyListed` 與實際加入的路徑）、`remove_project`（`path`）、`start_core`、`read_last_lines`（`address`，回傳文字）、`open_folder`（`path`）、`pick_folder`。每個只做接線。

**失敗時**

- 連不上、斷線：狀態改變，不跳出錯誤；每 2 秒重試
- `start_core` 失敗：回傳 hc 的第一行錯誤；hc 什麼都沒寫時回傳結束碼或訊號。顯示在說明畫面
- `add_project` 的路徑不存在或不是資料夾：回傳一行錯誤，清單不變。一次加入好幾個時逐一嘗試，全部試完才列出沒加入的與原因
- `read_last_lines` 的終端機已不存在：回傳錯誤，前端以清單判定它已結束
- 寫入 `projects.json` 失敗，或檔案現在讀不出來：回傳錯誤，畫面上的清單維持原樣

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：歸類範例表的每一列、列內容的兩張對照表、清單檔的讀寫與損壞、以假的 socket 伺服器測連線、斷線接回、版本不合與找不到 hc
- `npm test -w apps/herd`：左欄、加入專案、四種說明畫面、最後幾行
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs`：測試鏈、CI、詞彙守門與安裝腳本
- 使用者在自己的電腦上安裝後，對照 Herdr 看左欄的內容

**範圍**

- 範圍內：`apps/herd`、它的建置與測試接線、兩份開發文件與貢獻說明、詞彙表「專案」詞條
- 範圍外：`apps/desktop` 與 `crates/` 的任何行為（`apps/desktop` 只把平台判斷改成從 `@speclink/ui` 匯入）、`@speclink/ui` 既有元件的外觀、README 與產品說明（公開時才寫）

**圖示原稿**（`apps/herd/src-tauri/icons/source.svg` 的完整內容，其他尺寸由 `tauri icon` 產生）

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<defs>
<path id="s" d="M230 20H465Q500 20 477 51L411 129Q400 143 380 143H245Q233 143 224 153L180 198Q167 211 181 225L279 323H157Q130 323 111 304L51 243Q18 210 18 172Q18 133 51 100L104 47Q131 20 169 20Z"/>
<path id="horn" d="M495.7 194.3L485.4 181.1L474.2 168.9L462.2 157.7L449.4 147.7L436.0 138.9L422.1 131.3L407.7 124.8L393.1 119.7L378.3 115.7L363.3 113.0L348.4 111.6L333.5 111.4L318.9 112.3L304.6 114.4L290.6 117.6L277.1 121.9L264.1 127.2L251.8 133.5L240.1 140.7L229.2 148.6L219.1 157.4L209.9 166.8L201.5 176.8L194.1 187.3L187.6 198.3L182.1 209.6L177.6 221.1L174.0 232.9L171.5 244.7L170.0 256.6L169.4 268.4L169.8 280.1L171.1 291.5L173.3 302.7L176.4 313.5L180.3 323.9L184.9 333.8L190.3 343.2L196.3 352.0L203.0 360.1L210.1 367.6L217.8 374.5L225.9 380.5L234.3 385.9L243.1 390.4L252.0 394.2L261.1 397.2L270.3 399.5L279.5 400.9L288.7 401.6L297.8 401.5L306.7 400.7L315.4 399.2L323.8 397.1L331.9 394.3L339.6 390.9L346.9 386.9L353.8 382.4L360.1 377.4L366.0 372.1L371.3 366.3L376.1 360.2L380.2 353.9L383.8 347.3L386.8 340.6L389.2 333.7L391.0 326.8L392.2 319.9L392.8 313.0L392.8 306.3L392.3 299.6L391.3 293.1L389.7 286.8L387.7 280.8L385.2 275.1L382.3 269.7L379.0 264.6L375.4 260.0L371.5 255.7L367.3 251.8L362.9 248.4L358.3 245.3L353.6 242.8L348.7 240.7L343.8 239.0L338.9 237.8L334.0 237.0L329.1 236.6L324.4 236.7L319.7 237.1A10.44 10.44 0 0 0 316.8 257.8L319.5 258.3L322.2 259.1L324.8 260.0L327.3 261.2L329.7 262.5L332.0 264.0L334.2 265.7L336.3 267.6L338.2 269.6L339.9 271.7L341.5 274.0L342.9 276.4L344.1 278.9L345.1 281.5L346.0 284.2L346.6 286.9L347.0 289.7L347.2 292.5L347.2 295.3L347.0 298.2L346.6 301.0L345.9 303.8L345.0 306.6L343.9 309.3L342.6 311.9L341.1 314.4L339.4 316.9L337.5 319.2L335.4 321.4L333.2 323.4L330.7 325.3L328.2 327.0L325.4 328.5L322.5 329.8L319.6 330.8L316.5 331.7L313.3 332.3L310.0 332.7L306.7 332.9L303.3 332.7L300.0 332.4L296.6 331.7L293.2 330.8L289.9 329.6L286.7 328.2L283.5 326.4L280.4 324.5L277.5 322.2L274.7 319.7L272.1 317.0L269.6 314.0L267.4 310.8L265.4 307.3L263.6 303.7L262.1 299.9L260.9 295.9L260.0 291.8L259.4 287.6L259.1 283.2L259.2 278.8L259.6 274.4L260.4 269.9L261.5 265.4L263.0 260.9L264.9 256.5L267.2 252.2L269.8 248.0L272.9 244.0L276.2 240.2L280.0 236.5L284.1 233.2L288.5 230.1L293.2 227.3L298.2 224.8L303.5 222.7L309.0 221.0L314.8 219.8L320.7 218.9L326.8 218.6L333.0 218.7L339.3 219.3L345.7 220.4L352.0 222.1L358.4 224.3L364.6 227.0L370.7 230.3L376.7 234.2L382.5 238.5L388.0 243.4L393.2 248.8Z"/>
</defs>
<rect x="32" y="32" width="960" height="960" rx="215" fill="#167873"/>
<g fill="#fff">
<g transform="translate(298.8 404) scale(0.82)"><use href="#s" transform="translate(0 -10)"/><use href="#s" transform="translate(520 610) rotate(180)"/></g>
<use href="#horn"/>
<use href="#horn" transform="translate(1024 0) scale(-1 1)"/>
</g>
</svg>
```

**銳角檢查的結論**

| 對象 | 結論 |
| --- | --- |
| socket 訊息的解析 | 一則訊息最多讀 16 MiB，超過就當成連線壞了重新連；讀取與寫入都有逾時（10 秒），訂閱的連線 40 秒沒有任何訊息就視為斷線；JSON 用型別解析，讀不懂就斷線重連，不會顯示一半的資料；重連後第一份清單仍讀不懂時說版本不合，不會停在空白或舊的清單；不認得的狀態、原因與 agent 都不猜，各有明確的落點 |
| `projects.json` 的讀取 | 只認 `version` 1；讀不懂時改名備份；改不了名或暫時讀不到時回報原檔的位置，而且每次保存前都重讀，讀不出來就不寫，所以不會覆蓋原內容；先寫暫存檔再改名，磁碟滿等失敗時舊檔不變，權限或佔用造成的失敗會退回直接寫（見 D7） |
| `add_project` | 只接受這一刻「找到的專案」，或使用者最後一次在選擇器選到的資料夾；其他路徑回 `error.notOffered`，不看檔案系統 |
| `remove_project` | 只從清單移除字串相同的路徑，不碰檔案；不在清單上的路徑沒有作用 |
| `open_folder` | 只接受清單上、而且存在的資料夾；macOS 指定用 Finder 打開，名稱以 `.app` 結尾的資料夾不會被當成程式執行 |
| `read_last_lines` | 只接受目前清單上的終端機編號，其他機器的（`machine/t7`）不在清單上，所以讀不到；`lines` 寫死為 0，前端不能改 |
| `herd_state`、`start_core`、`pick_folder` | 沒有參數。`start_core` 的指令與引數都寫死，不經過 shell |
| `hc` 執行檔的尋找 | 只在 `PATH` 的絕對路徑與三個固定位置找，濾掉相對路徑，不會執行目前資料夾裡的 `hc`；要有執行權限才算找到 |
| 終端機的文字、標題與標籤 | 都當純文字交給 React 顯示，沒有任何一處插入 HTML；沒有把終端機的文字當成連結或指令 |
| 視窗的權限 | capabilities 只開事件的監聽與視窗拖曳；檔案、shell、opener 與 dialog 的權限都沒有給前端，只能經過上面七個 command。CSP 和 Desktop 相同（沒有設定）：前端只載入打包進來的檔案，沒有外部內容 |

## Risks / Trade-offs

- [Windows 與 Linux 的 CI 會編譯這個 app] → 連線程式以 `cfg(unix)` 包住，其餘邏輯與測試不依賴平台；路徑比較用路徑片段而不是字串，測試的路徑用暫存資料夾組出來
- [macOS 與 Windows 的檔案系統不分大小寫，同一個資料夾可能寫法不同] → 專案與終端機的資料夾都先解析成真實路徑再比對；資料夾不存在時用原字串比對，不視為錯誤
- [hc 還在 0.1，介面可能改變] → 只用協定版本 1 的四個方法，`hello` 確認過才往下走；不合時顯示說明，不會顯示錯的資料
- [agent 沒有更新 Speclink 標籤，左欄寫的是上一件事] → 這一刀照標籤顯示；`add-herd-agent-guide` 與 `add-herd-agent-start` 會讓標籤更準
- [每次事件都重讀整份清單] → 200 毫秒內的事件合併成一次；二十個終端機的清單約數十 KB，走本機 socket
- [CI 時間變長：多編一個 Tauri crate、多一次前端建置與測試] → 和 desktop 共用同一份 cargo 快取與相依版本；不新增其他 Rust 相依
- [既有輸出的回歸] → 不碰 `speclink` 的任何輸出、golden 與 CLI 測試；`packages/ui` 若新增變體，既有變體的測試照跑

## Migration Plan

新增的 app，沒有既有使用者與資料要搬移。退回時移除 `apps/herd` 與測試鏈的接線即可；使用者電腦上的 `projects.json` 只含路徑，刪掉 app 後可以一起刪除。

## Open Questions

沒有未決的問題。
