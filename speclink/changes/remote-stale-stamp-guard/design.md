## Context

引擎的封存有三道和品質關卡有關的守門，順序是：未結工單、任務完成度、章失效。章失效看兩件事：任務數量有沒有變（任務錨），以及章記下的每個檔案內容有沒有變（內容錨）。Server 執行封存時沒有工作樹，內容錨直接略過，正式規格把它記為已知限制。

判斷內容錨需要的資料，連到遠端的 checkout 今天都拿得到：`GET /changes/{name}` 回報每一站的狀態，已蓋章時附上每個檔的路徑與指紋；任務清單可以讀文件取得。

`speclink review carry` 分成三步：引擎的守門讀章與未結工單；宿主套件用 git 逐檔判定；引擎依判定一次寫入兩站的章並消耗工單。中間那一步只需要工作樹，前後兩步只需要儲存。遠端缺兩樣東西：

- 讀取：某一站有未結工單時，線上的狀態是「進行中」，不帶章的內容。合併複查正好就是這個情況，所以既有的端點讀不到要沿用的章。
- 寫入：沒有一條路由可以把判定結果寫進章。

技能範本 `worktree-merge.md` 為「規格不在 checkout」的專案另寫了一套步驟，理由是封存不比對檔案內容。這個理由在這次之後不成立。

## Goals / Non-Goals

**Goals:**

- 連到遠端的 checkout 封存已蓋章的變更時，內容不同就拒絕；訊息、順序與放行的旗標和本機相同。
- 遠端的 `review carry` 和本機有相同的判定、輸出、exit code 與寫進章的內容。
- 合併 worktree 之後，遠端的章和本機一樣能沿用。

**Non-Goals:**

- 讓 Server 自己比對程式碼：Server 不讀 git，也不接收程式碼或 patch。
- 在沒有 checkout 的入口（`host.dispatch`、`host.handleRequest`、Speclink Desktop）比對內容：它們沒有比對的對象，維持只檢查任務。
- 強制每個用戶端都比對：舊版 CLI 與直接呼叫端點的程式仍能封存，和現在相同。
- 改動沿用的規則、章的欄位或指紋的算法。
- 遠端的批次封存。

## Decisions

### D1 守門的判斷改成收事實，本機與遠端用同一個函式

引擎把三道守門（未結工單、任務完成度、章失效）合成一個函式，收下列事實，回傳第一個拒絕的理由或沒有：

- 每一站有沒有未結工單、章的內容（指紋清單、蓋章時的任務總數）；
- 目前的任務計數；
- 讀取檔案內容的函式，或「沒有工作樹」；
- 旗標 `--carry-review`、`--carry-verify`、`--mark-tasks-complete`。

本機的封存從儲存組出事實再呼叫它，訊息與順序不變。`speclink-checkout` 從 Server 的回應組出同樣的事實再呼叫它。

不採用「checkout 只看內容，其他交給 Server」：任務未完成而且內容也變了的時候，兩邊會說出不同的理由；而且讀取之後、封存之前別人把任務勾完的話，這次封存就會跳過內容比對。

### D2 遠端封存的順序

解析名稱、檢查 worktree（變更 `remote-checkout-parity`）之後：

1. 讀 `GET /changes/{name}`。兩站都沒有章，就直接送出封存，不多讀。
2. 有任何一站蓋了章：再讀任務清單，在 checkout 計算指紋，呼叫 D1 的函式。有拒絕的理由就以 exit code 1 結束，不送出封存請求。
3. 送出封存。Server 仍會執行它做得到的全部守門。

讀取失敗（離線、401、403、5xx）時整個指令失敗，不會略過比對就封存。

`GET /changes/{name}` 要解析變更的流程，所以 Server 不認得流程時也回 `not_found`，和變更不存在同一個代碼；封存與蓋章卻不需要流程。只看代碼會讓這種變更略過比對，所以得到 `not_found` 時再讀一次變更清單：清單沒有它，就照常送出封存，由那個請求回報找不到；清單有它而且有章，就拒絕，並請使用者先用 `speclink change schema` 換成 Server 認得的流程。清單只有章的狀態，沒有涵蓋的檔與指紋，所以不能直接拿來比對；不改用讀取章的端點，因為流程不認得的變更連進度都查不到，換流程本來就是要做的事。

某一站有未結工單時，線上的狀態是「進行中」，那一站沒有章可比對，和 D1 的規則相同（有未結工單的站不判章失效）。唯一的章被工單蓋住時，請求照樣送出，由 Server 的未結工單守門拒絕。

Server 太舊、回應裡沒有關卡狀態時，checkout 沒有東西可以比對：照常送出封存，並在 stderr 印一行說明這台 Server 沒有回報章，所以沒有比對內容。

讀取到送出之間，別人可能重新蓋了章。這個時間差留著：新的章是別人剛檢查過的內容，影響是這次封存用的比對結果舊了幾百毫秒。

### D3 checkout 不是最新時，訊息說清楚

遠端有一種本機沒有的情況：章是同事蓋的，而這個 checkout 還沒有拿到他的程式碼。內容當然不同，但該做的是更新 checkout，不是重跑關卡。

章記下了 commit、而它不是目前 HEAD 的祖先（或這個 checkout 根本沒有這個 commit）時，在引擎的訊息後面加一行：章是在哪個 commit 蓋的、這個 checkout 沒有它、先把 checkout 更新到最新。只在已經判定內容不同時才加；git 不可用時不加。

### D4 沿用章：讀一次、判定、寫一次

兩條新路由：

- `GET /changes/{name}/stamps`：引擎守門的結果。只列有完整章的站；每站附章的檔案與指紋，以及未結工單涵蓋的檔與輪數。守門不過（沒有章、寫碼任務沒完成、任務總數變了、工單末輪還有必修）時回 409 `refused`，訊息就是引擎的原文。執行前掛鉤收到的命令是 `show`，參數是這個變更：它只讀一個變更的事實，和已封存變更的讀取端點同一個做法。
- `POST /changes/{name}/stamps/carry`：送出 HEAD 與每站每個檔的判定，引擎一次寫入。

checkout 的流程：讀 → 用既有的宿主套件函式判定 → 有 `changed` 就照本機輸出要複查的檔並以 exit code 1 結束，不送出寫入 → 全部 `unchanged` 而且沒有工單時也不送出 → 其餘送出寫入。

寫入送出之後斷線或得到 5xx 時，checkout 不知道有沒有寫成。原樣重跑會說「`--stamped` 的內容不是蓋章的內容」，把人導向不必要的重跑關卡，所以訊息直接寫出確認的方法：以 `--stamped HEAD` 執行同一個指令。已經寫成時，章的指紋就是 HEAD 的內容，結果是 `unchanged`；沒有寫成而章內有檔的內容改過時，指令拒絕。沒有寫成而章內的檔都沒變、只有章沒涵蓋的檔經過複查時，照做就完成沿用，結果是 `carried`：判定和原指令相同。所以訊息只分「成功」與「失敗」。不在程式裡自動重讀：剛斷線的 Server 多半還沒恢復。

不採用「擴充 `GET /changes/{name}` 的進行中狀態」：那個欄位的意義是目前的狀態，也直接流進 `show --json --detail`；塞進被工單蓋住的舊章會讓所有讀它的人多一種情況要分辨。

### D5 Server 驗證判定是針對目前的章做的

判定在 checkout 做，寫入在 Server 做，中間章可能被重蓋、工單可能多了一輪。寫入的請求因此帶著「判定時看到的指紋」與「判定時看到的工單輪數」，由新的引擎命令 `stamp-carry` 先重跑守門，再逐項核對：

| 核對 | 不符時 |
| --- | --- |
| 請求的站等於目前有章的站 | 409 `refused`，請使用者重跑 |
| 每站的 `ticketRounds` 等於目前未結工單的輪數（沒有工單時缺席） | 409 `refused` |
| 每站的檔正好是章與未結工單涵蓋的檔 | 409 `refused` |
| 章裡的檔，請求的 `recorded` 等於目前章記下的指紋 | 409 `refused` |
| `unchanged` 的檔，`hash` 等於 `recorded` | 400 `invalid_argument` |
| `rechecked` 的檔在未結工單裡 | 400 `invalid_argument` |
| `sameEdit` 的檔有 `hash` 也有 `recorded` | 400 `invalid_argument` |
| 同一站、同一站裡的同一個檔只出現一次 | 400 `invalid_argument` |
| `hash` 是 64 個小寫十六進位字元，HEAD 是 7 到 64 個十六進位字元 | 400 `invalid_argument` |

有任何一個檔是 `changed` 時，引擎回 `needsRecheck`，不寫入。章與工單沒涵蓋的檔只有判為 `changed` 才收：那是合併後才多改的檔。

核對輪數是為了工單：沿用會消耗未結工單，判定之後別人在同樣的檔上開了工單或加了一輪，只比對檔與指紋看不出來，那份工作會被默默刪掉。本機的指令在寫入前重讀工單，同樣的情況會拒絕；工單只能往後加輪，所以輪數就足以認出它變過。剩下一種認不出來的情況：工單被放棄，再開一張範圍與輪數都相同、也沒有必修的工單；影響是新工單的建議被消耗，不另外處理。

指紋本身由 checkout 說了算，和今天的遠端蓋章相同：Server 沒有程式碼可以重算。有寫入權限的人因此可以送出不實的判定，這和他可以直接送出不實的蓋章是同一件事，沒有新增能力。

寫入用引擎既有的沿用函式，所以欄位、順序（先刪工單再寫章）與失敗時的狀態和本機相同；在 Server 上兩步在同一次提交裡。

### D6 握手宣告支援，沒有宣告時先拒絕

握手的 `capabilities` 加布林欄位 `stampCarry`，缺席讀作 false。沒有宣告時，`review carry` 在讀 git 之前就拒絕，說明這台 Server 不支援沿用章，合併後要重跑有章的關卡。這是 worktree-merge 技能既有的「其他理由的拒絕」，技能會原文回報並繼續合併。

### D7 新的事件，不借用蓋章的事件

沿用寫入成功時回報一筆 `stamps-carried`，內容是變更名稱、HEAD 與更新了哪幾站；資源歸在 `change`。不用 `review-stamped`／`verify-stamped`：它們代表「有人做了一次檢查」，宿主會拿來計數或通知，沿用不是一次檢查。本機的 `review carry` 不經命令執行層，不受影響。

### D8 技能：遠端走同一套核對步驟，差別只剩「沒有檔案要提交」

`worktree-merge.md` 把核對章的步驟從「規格在 checkout」的條件裡拿出來。遠端的章、工單與完成紀錄都在 Server，所以遠端版本沒有「提交章的異動」「提交完成紀錄」這類步驟。

一處要用保守的做法：本機從變更的資料檔看得出「未結工單底下還有沒有章」；遠端看不到。遠端版本改成：有未結工單、而且沒有複查中斷的記號時，就停下來請使用者先完成或放棄工單，不分有沒有章。

指令的回答來自 Server，所以遠端版本多四條規則：複查之前先問 Server 支不支援沿用章，免得複查完才被拒絕；核對期間有別的寫入時重跑一次，而多出來的是別人的工單時，收回自己的複查與記號再停下，免得下一次執行把那張工單當成中斷的複查；Server 沒有回答時停下，不當成「章沒有沿用」；工單放棄成功之後才刪掉複查的記號。本機的指令也會因為核對期間的寫入要求重跑，但本機版本的內文這次不改，照「其他理由的拒絕」處理：結果是多跑一次關卡，不會留下錯的章。

合併複查是 worktree-merge 呼叫 quality、review、verify 三個技能做的事。這三個技能的「合併複查」段落原本只在本機專案的渲染裡，理由同樣是「遠端的合併不核對章」，所以也一起給遠端專案。段落裡唯一依賴資料檔的一處，是一般呼叫怎麼認出複查留下的工單：遠端看不出工單底下有沒有章，改成「參照存在、任一站有未結工單」就停下。

補完成紀錄途中中斷時，本機用 `git restore` 把任務清單一起還原；遠端的任務清單在 Server，改成把那個被取消勾選的任務重新勾起來。

`quality.md` 那句「封存在 Server 執行、不比對檔案內容」刪掉，兩種專案用同一句理由。技能範本的版本往上加，渲染的黃金檔與鎖檔重新產生。

## Implementation Contract

**行為**（都在連到遠端的 checkout）

- `speclink archive demo`，章記下的 `src/a.rs` 已經改過：exit code 1；stdout 是空的；stderr 和本機相同，含 `'src/a.rs' changed after the stamp`；Server 沒有收到封存請求。
- 章的 commit 不在這個 checkout：同上，stderr 多一行，含那個 commit 與「先更新 checkout」的說明。
- `speclink review carry demo --base M --stamped S --json`：stdout、stderr、exit code 與本機專案在相同的 git 歷史與章之下相同；`carried` 之後 Server 上的章含新的指紋、commit 與沿用時間。

**介面**

- `GET /changes/{name}/stamps` → `{ change, stations: [{ station, scope: [{ path, hash }], ticket?: { rounds, paths: [...] } }] }`。`station` 是 `review` 或 `verify`；`rounds` 是整數；沒有未結工單時 `ticket` 缺席。
- `POST /changes/{name}/stamps/carry`，body `{ headCommit, stations: [{ station, ticketRounds?, files: [{ path, status, hash?, recorded? }] }] }` → `{ change, state }`。`status` 是 `unchanged`、`rechecked`、`sameEdit` 或 `changed`；檔已不在工作目錄時 `hash` 缺席；章沒有記下這個檔時 `recorded` 缺席；判定時沒有未結工單的站 `ticketRounds` 缺席；`state` 是 `unchanged`、`carried` 或 `needsRecheck`。
- 握手 `capabilities.stampCarry`：布林，缺席讀作 false。
- 引擎命令 `stamp-carry`，參數鍵 `change`、`headCommit`、`stations`。事件 `stamps-carried`，內容 `{ change, commit, stations: ["review", "verify"] }`。

**失敗**

- 未認證 401、讀取的不是成員 403、寫入的不是 editor 403、找不到變更 404，都沒有寫入。
- 沿用成功之後清理 checkout 的快照失敗：只有警告，不復原，和本機相同。
- 兩個人同時沿用：後到的那一個因為 `recorded` 或工單輪數不符得到 409，沒有寫入，重跑指令即可。
- 寫入沒有收到回答：exit code 1，stderr 寫出確認的方法；重跑不會重複寫入。
- 兩個寫入落在 Server 的同一瞬間：儲存的版本檢查擋下後到的那一個（409 `revision_conflict`），指令同樣請使用者重跑。

**驗收**

- `crates/host/speclink-server/tests/it/e2e_cli.rs` 對示範 Server 與本機專案各跑一次「蓋章、主分支前進、rebase、沿用、封存」，比對輸出與章的內容。
- `crates/adapters/speclink-cli/tests/it/stamp_carry.rs` 的本機案例期望值不改，遠端案例用同一組 git 歷史。
- 渲染測試確認遠端版的 worktree-merge 技能含核對步驟，不含提交規格檔的指示。

**範圍**

- 在範圍內：引擎的守門函式與新命令、protocol 型別、兩條路由與握手、用戶端、`speclink-checkout` 的 `src/verbs/lifecycle.rs` 與 `src/verbs/station.rs`、兩支技能範本、使用者文件。
- 不在範圍內：Speclink Desktop、沿用的判定規則、章的欄位、遠端批次封存。

## Risks / Trade-offs

- [跨平台：Windows 的換行讓指紋不同] → 指紋的算法已經把 CRLF 正規化成 LF，這次不改；遠端案例加一個 CRLF 的檔。路徑一律用 `/` 分隔，讀檔時逐段接到 checkout 的根目錄。
- [回歸：本機守門的訊息或順序改變] → D1 只搬判斷，既有的本機測試期望值不改。
- [Server 回傳的路徑離開 checkout，例如含 `..` 或絕對路徑] → 這種項目不讀檔，直接當成內容不同，封存因此被拒。
- [同事蓋章後，我的 checkout 沒有更新就被擋] → 這是要的行為；D3 的訊息說明怎麼做。
- [舊 Server 不能沿用章，合併後要重跑關卡] → 文件寫明；升級 Server 後就能沿用。
- [三個變更都會改命令名稱的清單或技能範本的版本] → 依相依順序做，後做的在前一個的結果上加。

## Open Questions

沒有。
