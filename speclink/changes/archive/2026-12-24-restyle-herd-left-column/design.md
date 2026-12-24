## Context

`add-herd-app-shell` 做出左欄，`add-herd-terminal` 做出終端機卡。兩處都由 `apps/herd/core/src/rows.rs` 算出一列的內容，前端只翻成文字與排版。

目前的狀態：

- 一列的資料是 `doing`，一個欄位同時裝「做法」與「名稱」，沒有單獨的名稱
- hc 的 `terminal.list` 每一筆都有 `name`（開啟時取的名字，沒取時是 null），但 app 沒有讀它。2026-12-24 以 hc 0.1.23 的 socket 確認
- 各家 agent 目前只設定終端機的標題，`status.title` 是空的；`status.msg` 有它最後說的一句話
- `@speclink/ui` 的 `NavItem` 有兩行的排法（傳 `detail` 時），只有 Speclink Herd 使用；Desktop 的專案欄與 server 後台用一行的排法
- 判斷終端機屬於哪個專案時不執行 git，因為每次重讀都要對每個終端機做一次

2026-12-24 對照設計頁後，使用者定案了列的排法，並決定分支名稱與還沒推送的數量現在就做。設計頁把「還沒推送的數量」排在第三步，這裡依使用者的決定提前。

## Goals / Non-Goals

**Goals:**

- 掃一眼左欄就認得出每一列是哪個變更、哪個題目，不用記編號
- 左欄、終端機卡，以及之後的專案頁用同一份名稱、步驟與狀態
- 看得到每個專案停在哪個分支、有沒有還沒推送的提交

**Non-Goals:**

- 把設計頁「只有圓點」的狀態照搬：正典規格要求狀態同時用文字和顏色表示，所以保留狀態文字
- 列上的關閉按鈕、專案的「＋」與小箭頭選單：`add-herd-agent-start`
- 快捷鍵、通知與 Dock 數字：`add-herd-agent-start` 與 `add-herd-waiting-alerts`
- 從終端機卡換變更的標籤：要先讀得到專案的變更清單，和看板一起放在第二步
- 推送按鈕、落後遠端的數量、自動 fetch：標題列只顯示，不替使用者動 git
- 在左欄的列上直接複製編號：整列已經是一個按鈕，裡面不能再放按鈕；複製放在終端機卡上方
- 改變列的順序：順序仍依開啟的先後

## Decisions

### D1：core 分開給名稱與步驟

`Row` 拿掉 `doing`，改成兩個欄位：

- `name`：`{ "kind": "speclink" | "text", "text": "bulk-export" }`。`speclink` 表示來自標籤，前端用等寬字型
- `step`：`{ "kind": "skill", "skill": "speclink-apply" }`、`{ "kind": "text", "text": "測試都通過了" }` 或 null。null 時前端寫 agent 的種類（既有的介面字典 `agent.*`）

來源的順序寫在規格的兩條需求裡，由 `rows.rs` 的兩個函式決定。都沒有值時 `name.text` 是空字串，前端寫種類（同一份 `agent.*`），左欄與終端機卡都不會有空白的名稱。「一般終端機」沿用既有的判斷：`agent` 是 `terminal`。

一般終端機不看標題與標籤：shell 會把標題設成路徑或指令，`speclink` 指令也會自動貼上變更的標籤，兩者都會蓋掉使用者自己取的名字。`herd-terminal` 原本要求有標籤就在終端機卡上方顯示變更名稱，沒有分 agent 與一般終端機；使用者在 2026-12-24 決定把它縮小成只適用於 agent，左欄和終端機卡才會寫同一個名稱。

不採用的做法：前端自己從 `doing` 拆出名稱。同樣的判斷會在左欄、終端機卡與專案頁各寫一次，而且 `doing` 沒有 hc 的名字。

### D2：兩行的排法改在 NavItem

`NavItem` 的兩行排法改成：第一行的 `label` 粗體，`badge` 靠右；第二行的 `detail` 接受 ReactNode。`label` 也接受 ReactNode，另加選填的 `title`，滑鼠停在被截短的名稱上時顯示全文。沒有傳 `detail` 時，輸出的樣式類別和現在完全相同，所以 Desktop 與 server 後台不變。

第二行由前端組成：步驟可以截短，狀態文字不能。無障礙名稱依序是圖示、名稱、編號、步驟、狀態文字。

### D3：狀態圓點與狀態文字放進 @speclink/ui

`status-pill.tsx` 新增 `StatusDot`（8px 圓點，`aria-hidden`）與 `StatusText`（只有字色），和 `StatusPill` 共用同一張色調表。Speclink Herd 的一個小元件把一列的狀態轉成文字與色調，左欄與終端機卡都用它。

不採用的做法：在 `apps/herd` 用 className 蓋掉 `StatusPill` 的底色與圓角。專案規定外觀的變化要做成共用元件的變體。

### D4：字母方塊共用 Desktop 的算法

取第一個字的函式 `projectInitial` 從 `apps/desktop/src/components/projectTile.ts` 搬到 `@speclink/ui`，並新增 `ProjectTile`（20px、灰底、灰字）。Desktop 的圖示列與系統匣改從 `@speclink/ui` 匯入 `projectInitial`；那兩處 32px 的方塊是按鈕，尺寸與選取樣式的常數留在原處。

### D5：分支與數量由另一條執行緒讀

新的模組 `branches.rs` 有一條背景執行緒，對清單上的每個專案各執行四到六個 git 指令（一個遠端時；每多一個遠端，或位置改過，多一個），用 `speclink-core` 既有的 `util::git`：

| 指令 | 用途 | 失敗時 |
| --- | --- | --- |
| `git symbolic-ref --quiet HEAD` | 分支；還沒有任何提交時也讀得到。名稱由程式去掉 `refs/heads/`，不用 `--short`：有同名的標籤時它會給 `heads/main` | 不顯示分支（不是 git 專案，或沒有停在分支上） |
| `git config --null --get-regexp ^remote\..*\.(url\|fetch)$` | 有哪些遠端，和 `fetch` 設定把分支記在本機的哪裡，例如 `+refs/heads/*:refs/remotes/origin/*` | 當成沒有遠端 |
| `git show-ref --verify --hash <遠端分支>` | 那條遠端分支在哪個提交；每個可能的位置各一次，和上游比時再一次 | 當成那條遠端分支不存在 |
| `git for-each-ref --format=%(upstream) <分支>` | 上游；沒有同名的遠端分支時才執行 | 只顯示分支（沒有上游，或上游是本機分支） |
| `git rev-list --count <分支> --not <提交…> --` | 還沒推送的數量；前面一個提交都沒查到時不執行 | 只顯示分支 |

同名的遠端分支在所有遠端找，不只找上游的那個遠端或 `origin`：用 fork 時，分支從原專案的 `main` 開出來、推送到自己的 fork，兩者是不同的遠端，fork 也不一定叫 `origin`。同名的遠端分支可能記在兩個地方，兩個都查：遠端名稱底下（`refs/remotes/<遠端>/<名稱>`），和 `fetch` 設定寫的位置。位置可以改，所以不能只看遠端名稱；`fetch` 設定可以只涵蓋某幾條分支，其他的仍可能留在本機，所以也不能只看設定。兩個位置通常相同，相同時只查一次。查的時候用完整名稱，不用這兩種寫法：

- `for-each-ref refs/remotes/*/<名稱>`：`*` 比不到名稱含 `/` 的遠端；樣式也分大小寫，在不分大小寫的磁碟上，git 會把 `Feature/x` 記在既有的 `feature` 資料夾裡，樣式找不到它
- `rev-list --ignore-missing`：找不到 `v1.0-3-g5fbd1c6` 這種名稱時，會把結尾當成提交的代號

`rev-list` 結尾的 `--` 不能省：專案裡有檔案剛好叫 `refs/heads/main` 時，git 會分不清分支和檔案。

已知的限制：

- 只差大小寫的分支，在 git 把遠端分支打包之後（例如 `git gc`）就找不到，數量改和上游比。這時 git 自己也找不到它
- `fetch` 設定沒有涵蓋的分支，推送時 git 不更新本機的紀錄，要等使用者自己抓取之後數量才會歸零

不直接用 `@{upstream}`：從 `origin/main` 開出來的功能分支，上游就是 `origin/main`，推送到同名的遠端分支之後數量仍不會歸零；上游也可能是本機分支，那和有沒有推送無關。

這些指令都只讀本機，不連網路，不執行 hook。每 10 秒讀一輪（`link.rs` 的 `Timing::branches`，和其他等待的長度放在一起，測試才能縮短），清單改變時立刻讀一輪。結果和上次不同才更新狀態。

放在另一條執行緒，不放進重算左欄的流程：重算在每個 hc 事件之後都會跑，不能為每個事件啟動 git，也不能讓卡住的網路磁碟拖住左欄。

macOS 沒有開發者工具時，`/usr/bin/git` 只是一個會跳出安裝視窗的空殼。所以在 macOS 上，執行緒開始前先執行一次 `xcode-select -p`；失敗時這次執行期間都不讀 git，標題列不顯示分支。

`Project` 多一個欄位 `branch`：`{ "name": "main", "ahead": 2 }` 或 null；`ahead` 沒有對應的遠端分支時是 null。

不採用的做法：

- 自己解析 `.git/HEAD` 與 refs：數量一定要走訪提交，而且新的 refs 格式（reftable）讀不到
- `git status --branch`：它會掃描整個工作資料夾，大專案很慢，也可能觸發使用者設定的檔案監看程式

### D6：終端機卡上方的順序

由左到右：圖示、名稱、編號與複製鈕、步驟、工作資料夾、「中斷」、Finder、狀態圓點與狀態文字。名稱、步驟與資料夾可以截短，其他不縮。複製鈕用 `@speclink/ui` 的 `CopyButton`。

「中斷」維持一直顯示、只在工作中時可以按：`add-herd-terminal` 的需求這樣寫，按鈕也不會在狀態改變時跳動。

## Implementation Contract

**行為**

- 左欄：每一列兩行，內容照 `herd-app` 的三條需求；選取的那一列名稱用主色，其他不變
- 專案標題列：字母方塊、名稱、「找不到資料夾」的標記（有的話）、分支與數量、滑鼠移上去才出現的選單。分支名稱太長時截短，`title` 有全文
- 終端機卡：照 D6

**core 給前端的狀態**（其他欄位不變）

```json
{
  "path": "/work/acme-web",
  "name": "acme-web",
  "missing": false,
  "branch": { "name": "main", "ahead": 2 },
  "rows": [
    {
      "address": "t17p",
      "agent": "claude",
      "program": "claude",
      "name": { "kind": "speclink", "text": "bulk-export" },
      "step": { "kind": "skill", "skill": "speclink-apply" },
      "state": "working",
      "waiting": null,
      "seen": false,
      "folder": "/work/acme-web-worktrees/bulk-export",
      "created": 1798005622324
    }
  ]
}
```

**失敗時**

- 找不到 git、讀不到、資料夾不見：`branch` 是 null，不出聲
- 某個專案在很慢的磁碟上：只有分支晚更新，左欄其他內容不受影響
- 舊版 hc 沒有給 `name`：當成沒取名字

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：名稱與步驟的來源表每一列、列的 JSON 形狀、分支與數量（真的建立暫存的 git 專案：有遠端、沒有遠端、推送到同名的遠端分支、推送到 fork、兩個遠端都有同名的分支、名稱含 `/` 的遠端、改過 `fetch` 設定的遠端、`fetch` 設定沒有涵蓋的分支、只差大小寫、名稱像 `git describe` 的輸出、有和分支同名的檔案、上游是本機分支、有同名的標籤、沒有提交、沒有停在分支、不是 git 專案、worktree）
- `npm test -w packages/ui`：兩行排法、一行排法的樣式類別不變、圓點與文字的色調、字母方塊
- `npm test -w apps/herd`：左欄、專案標題列、終端機卡，加 jest-axe
- `npm test -w apps/desktop` 與 `npm test -w apps/server-web`：不必修改測試就通過

**範圍**

- 範圍內：左欄的列與專案標題列、終端機卡上方、`@speclink/ui` 的四個元件、Desktop 的一個匯入來源
- 範圍外：列的順序、專案選單的內容、設定頁、Desktop 與 server 後台的任何外觀

## Risks / Trade-offs

- [改 `NavItem` 影響 Desktop 與 server 後台] → 一行排法的樣式類別有測試固定；兩個前端的測試都要跑
- [agent 的訊息很長或含換行] → 第二行單行截短，狀態文字不縮
- [使用者習慣找編號] → 編號仍在同一行的右邊，終端機卡上方也有，而且可以複製
- [每 10 秒啟動 git] → 一個專案四到六個指令（一個遠端時），不掃工作資料夾；2026-12-24 在這個 repo 實測，每個約 15 到 20 毫秒
- [網路磁碟讓 git 卡住] → 只卡住讀分支的執行緒，其他專案的分支會停在上次的值，左欄與終端機照常
- [Windows 與 Linux] → 名稱、步驟與 git 的讀取三個平台都測；`util::git` 在 Windows 已經避免跳出主控台視窗；`xcode-select` 只在 macOS 執行
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

### 銳角檢查的結論

| 項目 | 結論 |
| --- | --- |
| git 指令的參數 | 不經過 shell。會變的只有三種（提交是 git 給的代號，不算在內）：資料夾以 `-C` 的值傳入，來自使用者加入的清單；分支的名稱來自 git 自己的輸出，以 `refs/` 開頭傳入；遠端分支的位置由專案的設定組成，不是以 `refs/remotes/` 開頭就不用。`-` 開頭都不會被當成選項 |
| 專案設定裡夾帶的程式 | 2026-12-24 在專案設定放入 `core.fsmonitor`、`core.pager`、`core.sshCommand`、`gpg.program`、同名的別名、`ext::` 遠端與四種 hook，這些指令都沒有執行其中任何一個；對照的 `git status` 會執行 |
| 執行的時機 | 只在自己的執行緒，每 10 秒一輪，或清單改變時；同時最多一個 git。不寫入專案，不連網路。macOS 沒有開發者工具時完全不執行 |
| git 的輸出 | 數量只收數字，讀不懂就當成沒有數量；分支名稱只當文字顯示 |
| 名稱與訊息 | 都由 React 當成文字與 `title` 屬性寫入，沒有直接寫入 HTML 的地方；`title` 只會顯示成提示文字。頭尾空白去掉，只有空白時換下一個來源 |
| 標籤 `speclink.skill` 的值 | 只用來查介面字典，查不到就照原樣當文字顯示 |
| 一般終端機的標籤 | 不採用。別的程式貼上 `speclink.change` 也換不掉使用者自己取的名字 |
| 複製編號 | 只在使用者按下時寫入剪貼簿，內容是 herdr-core 給的編號，不含名稱與訊息 |

## Open Questions

沒有未決的問題。
