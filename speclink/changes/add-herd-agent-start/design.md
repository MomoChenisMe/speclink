## Context

前面的變更提供了：左欄與 hc 連線（`add-herd-app-shell`）、終端機卡（`add-herd-terminal`）、設定頁與找 agent 的函式（`add-herd-agent-guide`）。這一刀加上會改變狀態的動作。

2026-12-23 查證的事實：

- `terminal.run` 接受 `argv`、`cwd`、`env`、`labels`、`name`、`no_parent`、`display`，成功後回傳編號；程式執行的環境是 core 啟動時的環境，不是呼叫者的
- `terminal.kill` 依序送出掛斷、終止、強制結束，並一律連它開的子終端機一起結束；子終端機在 Herdr 有窗格或帶 `herdr.space` 標籤時除外，以 `--outlive-parent` 開的（清單上的 `die_with_parent` 是 false）也除外（2026-12-24 實測）
- `terminal.rm` 只接受已經結束的終端機
- `terminal.send` 會等使用者打完草稿；agent 在等使用者回答時拒絕，回報 `blocked`
- Herdr 只顯示帶 `herdr.space` 標籤的外來終端機
- `terminal.list` 沒有提供接續指令；Claude Code 2.1.354 與本機的 Codex 都沒有向 hc 回報接續指令
- 各 agent 的接續方式：

| Agent | 開的時候指定對話 | 接回指定的對話 | 對話清單 |
| --- | --- | --- | --- |
| Claude Code | `--session-id <uuid>` | `--resume <uuid>` | `--resume` |
| Pi | `--session-id <id>` | `--session-id <id>` | `--resume` |
| Codex | 沒有 | `resume <id>` | `resume` |
| Antigravity | 沒有 | `--conversation <id>` | 沒有，只能接最近一段 |

## Goals / Non-Goals

**Goals:**

- 開、關、重開都在 Speclink Herd 裡完成，不需要 Herdr 的視窗
- 不會因為一次誤按而失去正在進行的工作

**Non-Goals:**

- 從變更卡片派工、一次開整批、挑技能：第二步與第三步
- 建立 worktree：由 Speclink 的技能負責
- 看板與文件頁：第二步；已經有 Speclink 的專案，專案頁先只有 agent 的格子
- 連到團隊的伺服器、在其他機器上開 agent：第四步
- hc 的範本（`hc templates`）、模型與思考程度的選項：自己加的指令已經能帶參數
- 「關閉做完的 agent」一併關掉閒著的、不列清單就關：設計頁這樣畫，使用者在 2026-12-24 確認維持先列出、只關回報做完的，避免關掉剛開、還沒開始用的
- ⌘J、⌘,、設定頁的快捷鍵列表與終端機卡下方的提示：`add-herd-waiting-alerts`
- macOS 以外的快捷鍵：第四步和 Windows、Linux 的按鍵一起決定
- 電腦重開後自動接回 agent：agent 沒有向 hc 回報接續指令，hc 只能換成一個 shell

## Decisions

### D1：經 socket 開，並套上使用者的 shell

開 agent 用 `terminal.run`，不執行 `hc run`，和其他動作走同一條連線。參數：`cwd` 是專案的主資料夾，`no_parent` 是 true，`display` 帶終端機卡目前的顏色與格子大小。

core 的環境可能是登入時留下的，沒有使用者在 shell 設定檔裡加的變數，所以 `argv` 套上使用者的 shell：

| shell | argv |
| --- | --- |
| zsh、bash、sh、ksh | `[$SHELL, "-lic", "exec \"$@\"", "speclink-herd", <agent 的 argv…>]` |
| fish | `[$SHELL, "-lic", "exec $argv", <agent 的 argv…>]` |
| 其他 | 直接執行 agent 的絕對路徑，`env` 帶 `add-herd-agent-guide` 從登入 shell 查到的 `PATH` |

參數以陣列傳遞，不組成字串，所以第一個指令裡的引號與換行不會被 shell 解讀。一般終端機是 `[$SHELL, "-l"]`。自己加的 agent 是使用者寫的一行指令，交給 `[$SHELL, "-lic", <那一行>]`。

`exec` 讓 agent 取代 shell，agent 結束時終端機也結束，左欄不會留下一個空的 shell。

### D2：agent 的差異集中在一張表

`launch.rs` 有一張表，每種 agent 一列：執行檔、開的參數、技能的前綴、接續的方式。這是唯一知道各家差異的地方。

| Agent | 開 | 技能前綴 |
| --- | --- | --- |
| Claude Code | `claude --session-id <uuid>` | `/speclink-` |
| Codex | `codex --no-daemon` | `$speclink-` |
| Pi | `pi --session-id <uuid>` | `/skill:speclink-` |
| Antigravity | `agy` | 沒有 |

Codex 一定要加 `--no-daemon`，否則它的指令會在 hc 之外執行。要帶第一個指令時，接在最後一個參數；Antigravity 前面要多一個 `--prompt-interactive`，它不接受直接寫在後面的指令（2026-12-24 以 `agy --help` 查證）。

實作時以當時的 `--help` 重新確認每一列；Pi 的 `--session-id` 在本機的說明是「不存在就建立」。

### D3：對話編號存成標籤

開 Claude Code 與 Pi 時產生一個 UUID，除了給 agent，也貼成標籤 `speclink-herd.session`。關閉時從標籤讀出，不需要另外的檔案，app 重開後也還在。終端機裡執行的程式也能改自己的標籤，所以只收 UUID；其他值當成不知道是哪一段對話，改開 agent 自己的清單。

使用者在 agent 裡清空對話後，agent 會換成新的編號，標籤仍是舊的，重新打開會回到清空前的那一段。這時使用者可以在 agent 裡再開清單。不讀 agent 自己的內部檔案來追蹤，因為格式沒有公開保證。

### D4：標籤分兩次貼

`terminal.run` 時帶 `flockbell.source`、`speclink-herd.session`、`herdr.space`（有的話）；拿到編號後再用 `terminal.label` 貼 `flockbell.open=speclink-herd://agent/<編號>`，因為網址裡有編號。第二次失敗不影響 agent，只是從 flockbell 點不回來，寫進記錄檔。

`herdr.space` 的值取自同一個專案其他終端機的同名標籤，取數量最多的；同數量時取最近開的那一個。不讀 Herdr 的版面文件，因為那是 Herdr 的內部格式。

### D5：網址只能切換畫面

`speclink-herd://agent/<編號>` 由 `tauri-plugin-deep-link` 接收，再次啟動時由 `tauri-plugin-single-instance` 轉給執行中的 app，和 Desktop 的做法相同。編號只接受 `t` 加英數字；其他網址一律忽略。網址只會切換主區，不會開啟、關閉或送出任何東西，因為任何網頁都能觸發網址。

### D6：關閉前在 core 端再確認一次

前端傳「要關閉哪些」與「使用者看到的狀態」。core 重新讀清單：狀態已經從做完或閒置變成其他時，回報 `changed` 而不關閉，除非這次帶著第二次確認。子終端機以 `parent` 欄位往下數，帶 `herdr.space` 的與 `die_with_parent` 是 false 的不算，因為 hc 不會結束它們。

順序是 `terminal.kill`，結束後再 `terminal.rm`。`kill` 失敗時保留那一列並顯示原因；`rm` 失敗只寫記錄檔，因為程式已經結束。

3 秒的倒數在前端，切換到別的列時取消。

### D7：剛關掉的清單只在記憶體

core 記住這次執行期間每個專案最後關掉的一個：agent 種類、資料夾、對話編號、標籤。重新打開時，知道編號就接回指定的對話，不知道就開 agent 自己的清單；資料夾已經不在（例如 worktree 合併後移除）時說明原因，不開。

自己加的 agent 沒有編號，依終端機裡實際執行的是哪一種 agent 打開它的清單；認不出來的，以及一般終端機，沒有「重新打開」。

標籤帶回 `speclink.change`、`speclink.discussion`、`speclink.skill` 與 D4 的標籤，不帶 `flockbell.seen`、`herdr.seen`、`herdr.tab`。

### D8：專案頁的格子沿用讀取函式

`add-herd-terminal` 保留了讀取最後幾行的函式（`terminal.read` 帶 `lines: 0`，不捲動）。專案頁顯示時每 3 秒依序讀一次每一格，取最後 6 行有文字的；視窗在背景或離開專案頁時停止。

傳一句話用 `terminal.send`，不帶 `force`。逾時 70 秒，因為 hc 最多等使用者的草稿 60 秒；等待期間格子顯示「送出中」。

### D9：啟用時呼叫引擎，不執行指令

`enable.rs` 呼叫 `speclink-core` 的 `init` 或 `adopt`（規格資料夾已存在但沒有 `.speclink.yaml`），和 Speclink Desktop 相同。判斷專案的狀態用引擎的 `Workspace::discover`，結果必須就是專案的主資料夾，避免把上層資料夾的 Speclink 算進來。

技能會執行 `speclink` 指令，所以啟用前先確認找得到它，找不到時提供 `npm i -g @speclink/cli`。

不採用的做法：執行 `speclink init`。它不處理「只有規格資料夾」的情況，錯誤也只有文字可以解讀。

「先不用」存在 `projects.json` 的那一個專案上（`"speclink": "later"`），讀不認得的欄位時略過，所以舊版 app 仍讀得懂。

### D10：每個專案只有一個選單

現有的「⋯」選單併進小箭頭打開的選單，標題列右邊是分支、「＋」與小箭頭。由上到下：可以開的 agent、「終端機」、「關閉做完的 agent」與「重新打開剛關掉的」、「在 Finder 打開」與「移出清單」、改預設。沒有可以關閉或重新打開的時，那一項不出現。

「＋」、小箭頭和分支一樣一直顯示；現有的「⋯」只在滑鼠移上去時出現，但「＋」是最常用的動作，不該藏起來。

不採用的做法：保留「⋯」，另外放小箭頭。同一行有兩個選單，使用者要記住哪個動作在哪一個裡，設計頁也只有一個。

### D11：快捷鍵只有一個落點

`apps/herd/src/shortcuts.ts` 有一張表（按鍵、動作的名稱）與一個 hook。hook 在視窗層只登記一個 `keydown` 監聽，由 `App.tsx` 呼叫並傳入每個動作的函式；沒有傳入的動作不攔截，按鍵留給系統。其他元件不自己聽快捷鍵，要顯示按鍵時從同一張表取文字，用 `@speclink/ui` 的 `Kbd` 與 `MenuShortcut`。

終端機已經把 ⌘ 開頭的按鍵留給 app（`add-herd-terminal` 的 D5），所以焦點在終端機時，事件也會到視窗層。攔截時呼叫 `preventDefault`，系統選單就不會再收到，⌘W 才不會同時關掉視窗。長按造成的重複事件一律略過，才不會按住 ⌘T 就開出好幾個。

⌘W 呼叫的是終端機卡關閉按鈕的同一個動作，二次確認與倒數都在那裡，不另外寫一份。

只在 macOS 啟用。其他平台的 app 組合鍵是 Ctrl+Shift，⌘T 與 ⌘⇧T 會變成同一組按鍵，留到第四步決定。

### D12：左欄的關閉按鈕疊在列上

`NavItem` 的整列是一個按鈕，裡面不能再放按鈕。關閉按鈕是它的兄弟元素，疊在圓點的位置；滑鼠移到列上或焦點在按鈕上時，圓點隱藏、按鈕出現。變成「關閉？」時按鈕變寬，蓋住編號，不蓋住名稱與第二行。

## Implementation Contract

**Tauri command**

- `list_agents`：回傳四種 agent 的 `{ id, name, installed, skills }`、自己加的清單與預設值
- `start_agent`：`{ project, agent?, prompt? }`，沒有寫 `agent` 時開預設的，成功回傳編號；失敗分 `folderMissing`、`notInstalled`、`notConnected`、`failed`（附一行原因）
- `close_agents`：`{ terminals: [{ address, seenState }], confirmed }`，回傳每一個的結果：`closed`、`needsConfirm`（附會一起結束的數量）、`changed`、`failed`
- `reopen_agent`、`send_text`、`read_cards`
- `project_speclink`：`ready`、`none`、`needsAdopt`、`remote`、`broken`（附原因）
- `enable_speclink`：`{ project, tools }`
- `set_default_agent`、`set_agent_hidden`、`add_custom_agent`、`remove_custom_agent`；隱藏目前的預設時回傳錯誤，設定不變
- 事件 `open-agent`：網址要求切換到哪個 agent

`settings.json` 多出 `agents: { "default": "claude", "hidden": [], "custom": [{ "id", "name", "command" }] }`。`list_agents` 的每一筆多一個 `hidden`。預設的 agent 沒有安裝、要改開第一個已安裝的時，略過隱藏的。

**行為**

- `start_agent` 回傳後，前端等清單出現該編號就選取它，最多 3 秒；這段時間按鈕顯示進行中，不能重複按
- 專案頁的 `remote` 與 `ready` 相同，只顯示 agent 的格子
- 支援技能的 agent 由引擎的工具名稱決定：Claude Code、Codex、Pi
- 「從哪裡開始」用預設的 agent；預設沒有技能時，用第一個已勾選的

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：每種 agent 與每種 shell 的 `argv`、標籤、空間的選擇、關閉的決策、子終端機的計算、重新打開的四種 agent、網址解析、啟用前後的檔案和 `init` 相同、專案狀態五種
- 以假的 hc 伺服器確認送出的方法與順序，不連使用者的 hc
- `npm test -w apps/herd`：選單、快捷鍵、二次確認與倒數、專案頁、啟用頁、設定的「Agent」

**範圍**

- 範圍內：上述動作、專案頁、設定的「Agent」分類、網址
- 範圍外：引擎與 CLI 的任何改動、看板、伺服器專案

## Risks / Trade-offs

- [誤關正在工作的 agent] → 前端二次確認，core 端再讀一次狀態；關掉後可以重新打開
- [⌘W 誤關] → 和按鈕走同一個二次確認；在忙的要按兩次，做完的可以重新打開
- [關閉時連帶結束子終端機] → 關閉前計算並寫出數量，不讓使用者事後才發現
- [shell 設定檔很慢，agent 晚出現] → 先切到終端機卡並顯示啟動中，不凍結畫面
- [agent 改了參數] → 差異集中在一張表，有測試；開不起來時顯示 agent 印出的錯誤，因為終端機看得到
- [任何網頁都能打開網址] → 網址只切換畫面，編號格式嚴格檢查
- [Windows 與 Linux] → 組 `argv`、決策與解析的函式三個平台都測；Windows 的 shell 與網址註冊留到第四步
- [引擎相依讓 app 變大、技能版本和使用者的 CLI 不同] → 和 Desktop 相同的取捨；既有的版本檢查會提示使用者執行 `speclink update`
- [既有輸出的回歸] → 只呼叫引擎既有的函式，golden 與 `--json` 不變

### 銳角檢查的結論

| 項目 | 結論 |
| --- | --- |
| `argv` 的組成 | 每個參數各自一格交給 shell 的 `exec "$@"`，不組成一行字，引號、空白與換行都不會被解讀；以真正的 shell 測過參數原樣送達。Codex 一定帶 `--no-daemon`，由測試把關 |
| 第一個指令 | 只有啟用頁會帶，由固定的技能前綴加上 `discuss` 或 `baseline` 組成，以 `/` 或 `$` 開頭，不會被當成選項；不含使用者或專案的文字 |
| 重新打開時的對話編號 | 發現一個問題並已修正：編號讀自標籤，終端機裡的程式可以把它改成 `--dangerously-skip-permissions` 之類的參數，重新打開時就會帶進去。現在只收 UUID |
| 重新打開時的其他標籤 | 只帶回固定的四個鍵，只當成標籤貼回去，不進入 `argv` |
| 自己加的指令 | 本來就是交給使用者的 shell 執行的一行，等同自己在終端機輸入。只來自設定頁的輸入框，不從專案、標籤或網址取得；設定頁寫明選了會執行。名稱只當文字顯示 |
| 網址 | 只接受 `speclink-herd://agent/` 後面接 `t` 加 1 到 15 個英數字，其他一律忽略。只把視窗帶到最前面並切換主區，不開啟、關閉或送出任何東西 |
| 關閉的條件 | 每次重新讀取狀態再決定。讀不到清單就不關；看不出狀態、會連帶結束別的終端機，都要再按一次；使用者按下時已做完、之後又開始工作的不關。略過確認只有一個明確的參數，只在使用者按第二次時帶上 |
| 啟用時的寫入位置 | 只寫入清單上、而且還在的專案資料夾，由引擎寫入，和 `speclink init` 的結果相同。寫入前重新判斷一次狀態，已經啟用、設定讀不懂或工具名稱不認得時不寫任何東西。打開專案頁與選「先不用」都不寫入專案 |
| 傳一句話 | 只送使用者輸入的文字，空白不送。不帶 hc 的 `force`，agent 在等使用者回答時由 hc 拒絕，不會被當成答案；失敗不自動重送 |
| 格子裡的畫面文字 | 由 React 當成文字寫入，沒有直接寫入 HTML 的地方，也不觸發任何動作 |
| 安裝說明的網址 | 寫死在 agent 的差異表裡，和其他網址一樣經過只接受網頁位址的檢查 |
| 設定的先後 | 發現一個問題並已修正：較早送出的重讀比改設定晚回來時，畫面會退回舊的預設。現在這種回應不採用 |
| 測試與使用者的 hc | 測試都連到各自的假核心。2026-12-24 把 `HC_SOCKET` 指到一個只記錄連線的 socket，跑完核心、前端與腳本的全部測試，沒有收到任何連線；對照的一次連線有記到 |

## Open Questions

沒有未決的問題。
