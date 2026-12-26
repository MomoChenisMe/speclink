## Context

遠端的封存走 `POST /changes/{name}/archive`。這條路由只讀 `carryReview` 與 `carryVerify`，組出引擎的封存命令時把 `skip_specs`、`no_validate`、`mark_tasks_complete` 寫死成 false。CLI 的遠端封存也只把前兩個旗標交給用戶端，另外三個沒有任何提示就被丟掉。

遠端的文件寫入走 `PUT /changes/{name}/artifacts/{artifact}`。這條路由組出引擎的 `new-artifact` 命令時把 `new_capability` 寫死成 true，所以引擎的命名主閘在這條路上永遠放行。CLI 的 `new artifact spec` 有 `--new` 旗標，但遠端那一半沒有讀它。不經 CLI、自己送出這條 PUT 的用戶端沒有地方說這是不是新的 capability。Speclink Desktop 不寫入變更的文件，不走這條路由。

Server 端的引擎已經支援這些參數；`host.dispatch` 也一直照做。缺的只有「把 CLI 收到的旗標送過去」。

舊版 Server 對不認得的 query 與 body 欄位是忽略，不是拒絕。只是把旗標加進請求，連到舊 Server 時會和今天一樣改寫規格並回報成功。

## Goals / Non-Goals

**Goals:**

- 連到遠端時，三個封存旗標與 `new artifact spec` 的 `--new` 和本機有相同的效果與拒絕。
- 連到不認得封存旗標的 Server 時，明確拒絕，不誤封存。
- 判斷留在引擎：Server 端與 CLI 端都不另寫一份規則。

**Non-Goals:**

- 遠端的批次封存（`archive --all` 與多個名稱）：維持明確拒絕。
- 在 worktree 裡拒絕封存、省略變更名稱：由變更 `remote-checkout-parity` 處理。封存前比對蓋章後的程式碼：由變更 `remote-stale-stamp-guard` 處理。
- Speclink Desktop 新增封存旗標或「宣告新 capability」的介面。
- 不讓 CLI 在本機先查一次規格清單來模擬命名主閘：那是第二份規則，而且查完到寫入之間會有別人改變清單。
- 不改 `If-Match` 的語意，也不新增錯誤代碼。

## Decisions

### D1 封存旗標走封存端點的 query，握手宣告支援

封存端點加三個選填的 query：`skipSpecs`、`noValidate`、`markTasksComplete`，值是 `true` 或 `false`，缺席讀作 false。沿用這條路由既有的 `carryReview`、`carryVerify` 寫法。

握手的 `capabilities` 加一個布林欄位 `archiveFlags`，形狀和既有的 `fields` 相同：新 Server 一律給 true，缺席讀作 false。CLI 收到三個旗標中的任何一個，而 Server 沒有宣告時，在送出封存請求之前就拒絕。

不採用「送出後看回應」：封存寫入之後才知道旗標被忽略，已經來不及。不採用「比較引擎版本號」：引擎版本和這條路由支援什麼沒有對應關係，既有的欄位宣告也都不靠版本號。

### D2 用戶端的封存方法收一個具名的參數結構

`speclink-remote` 的封存方法目前收兩個相鄰的布林值。再加三個會變成五個連在一起的布林值，寫反時編譯器擋不住。改成收一個具名欄位的結構（`carry_review`、`carry_verify`、`skip_specs`、`no_validate`、`mark_tasks_complete`，全部預設 false）。CLI、Speclink Desktop 與測試的呼叫端一起改。Speclink Desktop 只填前兩個，行為不變。

### D3 命名確認走文件寫入請求的選填欄位

`PutArtifactRequest` 加選填的布林欄位 `newCapability`：

| 請求 | Server 的處理 |
| --- | --- |
| 沒有這個欄位 | 和現在相同：不經命名主閘 |
| `true` | 不經命名主閘（使用者帶了 `--new`） |
| `false` | 引擎的命名主閘判斷；名稱沒有收錄、這個變更也還沒有同名的 delta spec 時拒絕 |

只有 `specs/<capability>` 讀這個欄位，其他文件忽略它。CLI 的 `new artifact spec` 一律帶這個欄位，值等於有沒有帶 `--new`。直接寫入的用戶端與舊版 CLI 不帶，所以它們的行為不變。

判斷的順序維持這條路由既有的順序：先問執行前掛鉤，再比對 `If-Match`，再執行引擎命令。命名主閘在引擎命令裡，所以掛鉤看得到真正的 `newCapability`。

這個欄位不另外加握手宣告：舊 Server 忽略它，結果和今天相同（照常建立），由 `speclink validate` 的近似名稱警告當第二道檢查。這裡沒有「誤改正式規格」的風險，不需要為此拒絕連到舊 Server 的寫入。

### D4 拒絕的訊息一律用引擎的原文

兩種拒絕（任務未完成、名稱沒有收錄）都是引擎的 `refused`，HTTP 狀態碼 409，CLI 既有的錯誤轉譯會把訊息原文印到 stderr。CLI 不另外組訊息，所以本機與遠端的文字相同。唯一新增的訊息是 D1 的「Server 不認得這些旗標」，由 CLI 產生。

沒有帶 `--force` 重寫已存在的 delta spec 不在此列：遠端的這個拒絕來自 `If-Match` 的版本比對，訊息維持 verb-contract「樂觀並行控制與 409 語意」規定的版本衝突說明，和本機的 already-exists 不同。這是既有的行為，這次不改。

### D5 文件不合格的封存拒絕在 HTTP 是 409

封存有三種拒絕不是 `refused`，而是引擎的一般錯誤：結構檢查不通過、delta 沒有任何操作、同一天同名的變更已經封存過。HTTP 入口把一般錯誤當成伺服器故障回 500，而用戶端不顯示 500 的內容，所以遠端使用者只看到「伺服器無法使用」，不知道是文件不合格，也不知道可以帶 `--no-validate`。

引擎給這三種拒絕一個具名的錯誤型別，HTTP 入口認這個型別並回 409 `refused`，訊息是引擎的原文。作法和計畫的循環相依相同（同樣是入口依錯誤的型別改回 409）。引擎命令層的錯誤碼不變，所以 `host.dispatch` 的錯誤碼、本機的輸出與 exit code 都不變。

不採用「把這三種直接改成 `refused`」：那會改變 `host.dispatch` 的錯誤碼，提案沒有列這個改變。

其他寫入路由也有拒絕原因被 500 蓋掉的情形（建立變更、任務勾選、討論的寫入）。這次只處理封存：那些路由的旗標沒有被丟掉，不是這個問題的一部分；每一種該回哪個狀態碼要各自決定，而且會改變自己接 HTTP 的宿主看到的回應，需要自己的規格與相容性說明。清單與理由寫在任務 1.4 的完成註記。

## Implementation Contract

**Behavior**

- 連到宣告 `archiveFlags` 的 Server：
  - `speclink archive demo --skip-specs`：變更移進封存區，正式規格不變。
  - `speclink archive demo --no-validate`：略過結構檢查；合併檢查照舊拒絕。
  - `speclink archive demo --mark-tasks-complete`：任務全部勾選後封存。
- 連到沒有宣告的 Server 並帶任何一個旗標：exit code 1；stdout 是空的；stderr 一行，點名帶了哪些旗標，並說明這台 Server 不支援；Server 沒有收到封存請求。
- 連到遠端、名稱沒有收錄：`speclink new artifact spec <capability> --change demo --stdin` 以 exit code 1 結束，stderr 和本機相同，Server 沒有寫入。

**Interface / data shape**

- `POST /changes/{name}/archive` 的 query：`carryReview`、`carryVerify`、`skipSpecs`、`noValidate`、`markTasksComplete`（全部是選填的布林）。回應的形狀不變。
- 握手 `capabilities.archiveFlags`：布林，缺席讀作 false。
- `PUT /changes/{name}/artifacts/{artifact}` 的 body：`{ content: string, newCapability?: boolean }`。回應的形狀不變。
- 執行前掛鉤收到的 `archive` 參數含 `skipSpecs`、`noValidate`、`markTasksComplete`；`new-artifact` 的參數含 `newCapability`。鍵的名稱是既有的。

**Failure modes**

- 未認證是 401，沒有寫入權限是 403，找不到變更是 404，引擎或掛鉤拒絕是 409 `refused`（含 D5 的三種），版本衝突是 409 `revision_conflict`，query 的值不是布林是 400 `invalid_argument`。
- 封存是一次提交：任何一步被拒絕時 Server 沒有寫入，帶 `markTasksComplete` 時任務清單也維持原樣。

**Acceptance criteria**

- 同一份規格與同一串指令，在本機專案與連到遠端的 checkout 各執行一次，stdout、stderr、exit code 與寫進規格的內容相同（路徑與日期前綴除外）。
- 以記錄請求的假 Server 證明：連到沒有宣告的 Server 時，封存請求沒有送出。
- 沒有帶新旗標時，`speclink archive` 的輸出與送出的行為不變。

**Scope boundaries**

- 在範圍內：HTTP 的封存與文件寫入兩條路由、封存拒絕的 HTTP 狀態碼（D5）、握手宣告、用戶端方法、CLI 遠端的封存與建立規格、使用者文件。
- 不在範圍內：引擎的封存規則與命名主閘本身、`host.dispatch` 的行為、Speclink Desktop 的介面。

## Risks / Trade-offs

- [跨平台] 這次沒有檔案路徑或 git 的行為，Windows、macOS、Linux 沒有差別 → 不需要平台專屬的處理。
- [既有輸出] 成功的封存輸出不能改變 → 既有的 `remote_write_path.rs` 與 `e2e_cli.rs` 逐位元比對照跑，不更新期望值。
- [使用者已經習慣不帶 `--new`] 遠端的自動化腳本會開始被拒絕 → 拒絕訊息本來就寫明補上 `--new`；提案的相容性影響列為 BREAKING。
- [跳過檢查的權限變大] 有寫入權限的人能在遠端跳過封存檢查 → 執行前掛鉤看得到旗標並可拒絕；文件寫明這一點。

## Open Questions

沒有待決問題。
