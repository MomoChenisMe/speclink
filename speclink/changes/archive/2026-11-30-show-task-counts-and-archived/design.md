## Context

`show` 的引擎命令先找進行中的變更，再找正式規格，兩者都沒有就回 not found。引擎已經有一份「進行中的變更，否則已封存的變更」的名稱解析（`artifact cat --change` 與 `evidence show` 共用），`show` 沒有接上它。儲存介面本來就能讀已封存變更的 metadata、文件與規格差異的能力清單，所以引擎這一層不缺資料。

連到遠端的 CLI 不把 `show` 送給 Server：它用單筆變更的回應（`GET /changes/{name}`）加上文件端點自己組出和本機相同的輸出。文件端點已經會改讀已封存的變更；單筆變更的回應對已封存的名稱回 404，而且它的形狀是「進行中的變更的文件進度」，不適合拿來裝已封存的變更。

`show --json` 的輸出函式（speclink-verbs 的 render 模組）為了算 `stage` 已經解析任務文件並數出完成數與總數，本機與連到遠端都經過這一支函式。

這個變更排在 stamp-recorded-facts 之後：兩者改同一批關卡輸出與連線協定的檔案，而且已封存變更的章要帶出那個變更新增的 `outstanding`、`stampedAtTime` 與 `missing`。來源是討論 embedded-host-needs-12 的第二刀。

## Goals / Non-Goals

**Goals:**

- `show <變更> --json` 一次給齊掛鉤判斷封存要用的資料，含任務數。
- 已封存變更的章、指紋、落地記錄、自由欄位與文件，有一個動詞讀得到。
- `show`、`artifact cat --change`、`evidence show` 三個動詞對名稱的解析一致。
- 本機、連到遠端、內嵌三種形態輸出相同。

**Non-Goals:**

- 不改 `status`：它回報文件進度，對已封存的名稱照舊回 not found。
- 不讓單筆變更的端點（`GET /changes/{name}`）改讀已封存的變更：Desktop 與 `status` 都用它，對已封存的名稱回 404 是既有的契約。
- 不只在 not found 的訊息裡提示改用 `list --archived --json`：章與落地記錄仍然讀不到。
- 不改 `list --archived --json` 的形狀。
- 已封存的變更不輸出 `stage`：它不在任何階段。
- Desktop 不改：已封存詳情頁照舊用既有的三個端點。
- 不新增引擎命令：`show` 仍然是同一個命令，命令名稱清單不變。

## Decisions

### show --json 一律帶任務數

在 `show --json` 的輸出函式裡，把已經數出來的完成數與總數輸出成 `completedTasks` 與 `totalTasks`（整數）。兩個鍵對每一個變更都出現，不管帶不帶 `--detail`、metadata 讀不讀得成；沒有任務文件時兩個都是 0。數法就是 `list --json` 用的那一份，所以兩個動詞對同一個變更的數字一定相同。連到遠端的 CLI 經過同一支函式，連線協定不用改。

替代方案：只在 `--detail` 時輸出。否決：`list --json` 不帶 `--detail` 就有這兩個鍵，`show` 沒有理由比清單少。

### show 的名稱解析加上已封存的變更

引擎的 `show` 命令在既有的兩步之後多一步，順序固定：

1. 進行中的變更。
2. 正式規格（沒有給 `--item-type change` 時）。
3. 已封存的變更，用既有的名稱解析：名稱等於封存名稱就是那一筆；否則取「封存名稱去掉開頭日期後等於這個名稱」裡最新的一筆。

`--item-type change` 跳過第 2 步；`--item-type spec` 只做第 2 步，行為不變。名稱不是單一路徑段時不查封存，和 `artifact cat` 相同。三步都沒有時，訊息與錯誤代碼和現在相同。因為已封存的變更排在最後，現在解析得到的名稱結果不變。

### 已封存變更的輸出形狀

`show` 的結果型別多一個選填的封存記錄，裡面是封存名稱、封存時間，以及有記錄才有的封存的人。`--json` 輸出：

- 和進行中的變更同名、同規則的鍵：`name`（變更原本的名稱，不帶日期）、`schema` 與 `created`（成對）、`proposal`、`design`、`tasks`、`deltaSpecs`、`fromDiscussions`、`restaleFrom`、`completedTasks`、`totalTasks`，以及有記錄才出現的 `branch`、`landed`、`claimed`、`fields`、`createdBy`、`createdById`、`whyExcerpt`、`startedAt`、`readyAt`。
- 只有已封存的變更才有：`archivedAs`（字串，封存名稱）、`archivedAt`（字串，metadata 記下的封存時間原樣）、`archivedBy`（字串，有記錄才出現）。鍵名沿用 `evidence show --json` 的 `archivedAs`。
- 不輸出 `stage`。

文件內容用儲存介面讀已封存變更的那一組方法；`deltaSpecs` 來自已封存變更的能力清單。人眼輸出用同一支函式，內容取自已封存的文件。

### 已封存變更的關卡物件

封存即定格，不重算凍結度。判定沿用已封存清單的結局（工單先於章）：

| 封存時的記錄 | `review`／`verify` |
| --- | --- |
| 沒有章、沒有工單 | 不輸出 |
| 有章、沒有工單 | `state` 為 `stamped`，加上章的全部欄位；`--detail` 時含 `scope`（與 `missing`） |
| 帶著未結的工單 | `{ "state": "notPassed" }`；`--detail` 而且工單解析得成時另有 `rounds` |

`notPassed` 的拼法和已封存清單的 `reviewOutcome` 相同。進行中的變更不會有這個值。

替代方案：帶著工單時照進行中的規則輸出 `inProgress`。否決：已封存的變更不會再有下一輪，讀的人會誤以為還在審。

### 連到遠端時的讀取端點

宿主套件的 HTTP 入口多一條 `GET /archived/{name}`：`{name}` 照同一份已封存名稱解析（封存名稱或變更原本的名稱），只找已封存的變更：同名的進行中變更不擋住它。回應是已封存變更的 metadata 欄位（和單筆變更回應同名的欄位：建立與開工資訊、兩個關卡、分支與落地記錄、自由欄位、來源討論、規格差異的能力清單）加上 `archivedAs`、`archivedAt`、`archivedBy`。文件內容不在這個回應裡，用戶端照舊從既有的文件端點讀。執行前掛鉤被問的命令是 `show`。找不到時是 404。

連到遠端的 CLI 在「單筆變更回 404、名稱也不是正式規格」時問這條端點；它回 404（或舊版 Server 沒有這條路徑）時，照現在的訊息回 not found。因此舊版 Server 的行為和升級前相同。

關卡的 `state` 多一個值 `notPassed`；連線協定既有的規則是用戶端把不認得的 state 讀作未知，所以舊版用戶端不會壞。

唯一的實作落點：名稱解析與結果的組裝在引擎的 `show` 命令；本機 CLI 與內嵌（`dispatch`、掛鉤的 `read`）直接執行它；HTTP 入口的新端點先以 `show` 問執行前掛鉤，再用引擎組出已封存變更結果的同一支函式（只找已封存的變更）轉成回應；連到遠端的 CLI 把回應轉回同一個結果型別，再走同一支輸出函式。

### 文件同步

動詞參考文件與 SDK 文件（中英兩版）一起改，內容見 Implementation Contract。

## Implementation Contract

**行為**

- `speclink show demo --json` 對進行中的 demo 多回 `"completedTasks": <整數>` 與 `"totalTasks": <整數>`。
- demo 已封存為 `2026-11-30-demo`、沒有同名的進行中變更也沒有同名的正式規格時，`speclink show demo`、`speclink show 2026-11-30-demo` 與兩者加 `--json`、`--json --detail` 都成功，exit code 是 0。
- 有同名的進行中變更時，`speclink show demo` 讀進行中的那一份，輸出除了多兩個任務數的鍵以外不變。
- 有同名的正式規格、沒有進行中的變更時，`speclink show demo` 照舊讀正式規格；`speclink show demo --item-type change` 讀已封存的變更。

**資料形狀**

已封存變更的 `show --json`（節錄；鍵照字母排序）：

```json
{
  "archivedAs": "2026-11-30-add-demo",
  "archivedAt": "2026-11-30T10:20:00+08:00",
  "archivedBy": "Ann <ann@example.com>",
  "completedTasks": 3,
  "deltaSpecs": ["auth/spec.md"],
  "fields": { "archive-reason": "程式碼在另一個 repo" },
  "name": "add-demo",
  "review": { "outstanding": 0, "rounds": 2, "stampedAt": "2026-11-29", "state": "stamped", "tasksTotal": 3 },
  "totalTasks": 3,
  "verify": { "state": "notPassed" }
}
```

HTTP：`GET /archived/{name}` 回 200 與上述 metadata 欄位（不含文件內容），或 404。

**失敗模式**

- 三步都找不到：`not_found`，訊息和現在逐字相同（`Item '<name>' not found as a change or spec.`、`Change '<name>' not found.`、`Spec '<name>' not found.`）。
- 已封存變更的 metadata 無法解析：照進行中變更的既有處理（關卡物件與衍生的鍵不輸出），指令不失敗。
- 連到舊版 Server：新端點回 404，CLI 回 not found，和升級前相同。
- 離線或認證失效：和現在的 `show` 相同地失敗。

**驗收**

- speclink-core 的命令測試：三步的順序（進行中優先、正式規格其次、已封存最後）、`--item-type` 的兩個值、封存名稱與原本名稱兩種給法、同名多筆取最新、找不到時訊息不變。
- speclink-verbs 的輸出測試：進行中的變更有兩個任務數的鍵；已封存的變更有三個封存鍵、沒有 `stage`；關卡物件照上表三種情況。
- speclink-host 的 http_door 測試：新端點的 200 與 404、掛鉤被問的命令是 `show`、路由涵蓋表更新。
- speclink-cli 的遠端對照測試（remote_verb_parity）：本機與連到遠端對同一個已封存變更的 `show --json --detail` 相同；舊版 Server（沒有新端點）回 not found。
- Node SDK 的 host 測試：封存之後 `dispatch(['show', <封存名稱>, '--json'])` 成功，`fields` 含封存前寫入的自由欄位。
- `cargo test -p speclink-core --test it render_golden::` 通過或同批刻意更新。
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。

**範圍**

- 範圍內：引擎的 `show` 命令與它的結果型別、`show` 的輸出函式、連到遠端的 `show`、HTTP 入口的一條新端點與它的回應型別、兩份文件的中英兩版。
- 範圍外：`status`、`list`、`artifact cat`、`evidence show` 的行為；Desktop；archive 技能（第三刀）；執行前掛鉤的回答（第四刀）。

## Risks / Trade-offs

- [回歸對照] `show --json` 每一個變更都多兩個鍵，比對整個輸出的 golden 與 CLI 測試會紅 → 同批更新，並在測試裡保留「進行中的變更除了兩個新鍵以外不變」的斷言。
- [名稱撞到正式規格] 變更與能力同名的專案裡，`show <名稱>` 仍然讀正式規格，不會讀到已封存的變更 → 文件寫明這時加 `--item-type change`。
- [多一次列出封存] 找不到名稱時多查一次已封存的清單 → 只發生在原本就要回 not found 的路徑。
- [連到遠端多一次請求] 已封存的名稱要三次請求（單筆變更 404、正式規格清單、新端點） → 只在這條路徑；進行中的變更請求數不變。
- [跨平台] 新邏輯不碰檔案路徑與 git，名稱解析沿用既有的單一路徑段檢查 → 三個平台行為相同。
- [stamp-recorded-facts 未封存時的規格差異] 這個變更的規格差異提到的 `outstanding` 等鍵由前一個變更定義 → apply 開工前先跑 validate，前一個變更封存後對照正式規格再確認一次。
