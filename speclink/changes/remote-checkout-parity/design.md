## Context

變更 `shared-checkout-runner` 把「在 checkout 裡執行一個動詞」的組裝搬到 `speclink-checkout`，本機與遠端各一半，CLI 與 `createEngine` 都呼叫它。那次的遠端行為逐位元不變，所以遠端落後本機的地方也原樣搬了過去：

- 實作說明：Server 的回應轉成引擎的形狀時，`preflight` 固定填「沒有」。引擎算它只需要三樣：checkout 的根目錄、提案的全文、變更的建立日期。
- 封存：遠端的一半不看目前在不在 worktree，也不接受省略名稱。同一層已經有「沒有給名稱、只有一個變更就選它」的程式，其他動詞都在用，只有封存沒有用。
- 清單：變更清單的端點固定以名稱排序，CLI 只有收到 `--sort name` 才自己重排。引擎排序用三樣資料：名稱、建立日期、儲存回報的修改時間（整秒）。線上的清單項目三樣都有（`name`、`created`、`modifiedAt`），只是 CLI 沒有拿來排序。
- 流程設定：遠端的一半只寫 Server 的設定。本機的一半有三步：先擋、再寫、後同步技能。遠端專案的技能取自 Server，`speclink update` 已經會做，程式在 CLI 裡，和建立連線寫在一起。

## Goals / Non-Goals

**Goals:**

- 上面五項在連到遠端的 checkout 與本機專案有相同的結果；不同的地方只剩「規格在哪裡」必然造成的，並寫進規格。
- 判斷的規則只有一份：缺檔與過期天數、清單的排序、哪個 worktree 擋下政策，都用引擎或宿主套件既有的程式。
- 寫在 `speclink-checkout`，讓變更 `engine-remote-store` 直接得到相同的行為。

**Non-Goals:**

- 封存前比對蓋章後的改動、合併時沿用遠端的章：由變更 `remote-stale-stamp-guard` 處理，它需要 Server 端新的寫入路徑。
- 遠端的批次封存（`archive --all` 與多個名稱）：維持明確拒絕。
- 遠端的 `list` 顯示 worktree 標示：正式規格明定不顯示，維持。
- 封存前確認其他人的 checkout：每個人的 worktree 只有他自己的 checkout 看得到。
- Speclink Desktop 的封存、看板順序與設定頁：不變。
- 提案路徑的「改動過的檔案」：引擎今天在本機也固定回空陣列，這次不替它定義規則。

## Decisions

### D1 開工前檢查由程式碼端補上，算法只有一份

引擎的開工前檢查拆出一個不讀儲存的函式，收提案全文、建立日期與「這個檔案在不在」的判斷，回傳既有的形狀；本機的呼叫改成先讀儲存再呼叫它，結果不變。

遠端的實作說明取得後，狀態是 `ready` 時，`speclink-checkout` 算出檢查結果填進 `preflight`：

- 提案全文取自同一次執行剛同步的規格快照，不另外請求。快照裡沒有提案時當成空的，和本機相同。這次沒有拿到提案時（Context API 失敗，或 Server 回「沒有變」而同步下來的提案已經被同一個 checkout 的另一次執行換掉），直接向 Server 讀這份提案；讀不到就整個失敗，因為拿空的提案去檢查會說「沒有缺檔」。
- 建立日期取自 `GET /changes/{name}` 的 `created`，多一個請求。缺席或解析不了時沒有 `staleness`，和本機相同。變更的 metadata 沒有 `schema` 時 Server 不回報 `created`，遠端因此沒有 `staleness`；經 Server 建立的變更一定有。
- 提案列出網路位置（`//host/share/x.md`）時不去查，直接算缺少。提案現在可能是別人在 Server 上寫的，而 Windows 上光是查這種路徑在不在就會登入那台主機。這條只在遠端這一側；本機的判斷不變。

規格快照的 id 是整個 scope 的版本號，不說明這台機器的磁碟上有什麼。所以只有投影可以原封不動留著時，才帶上已知的 id 請 Server 回「沒有變」；其他情況取完整的快照重寫。四個條件寫成宿主套件的一個函式，它回傳可以帶的 id 或沒有：

- 投影存有這次的變更。沒有這一項，先後對兩個變更執行時，第二次會拿第一個變更的投影。
- manifest 列出的每個檔案都和 Server 給的相同，含這個變更會改動的正式規格。
- 投影沒有標記 stale。技能要使用者重跑同一個指令來清掉標記，而「沒有變」的回答不會重寫投影，標記就清不掉。
- 投影來自同一個 Server 的同一個 scope。manifest 為此多一個選填欄位 `source`，內容是連線位址加上握手給的專案與儲存庫 id：位址可以換給另一個 Server，兩個 Server 也可以用相同的 id。沒有這個欄位的舊投影重新同步一次。

有一種情況仍分不出來：同一個 Server 從備份還原，或把同一個 scope 清掉後重新匯入，之後又有寫入，版本號剛好回到投影記下的那一個，位址與 id 也都沒變。要分辨它，Server 要在快照的 id 之外多給一個這時會改變的值，那是線上格式的改變，不在這次範圍。還原或重新匯入之後，在 checkout 刪掉 `.speclink/context/` 就會重新同步。

同一個 checkout 只有一份投影。兩個 agent 在同一個 checkout 同時對不同的變更執行時，後面那次會換掉前面那次的檔案，`contextFiles` 因此可能指到已經不在的檔案；這是既有的限制，平行工作用各自的 worktree。開工前檢查不受影響。

狀態是 `blocked` 或 `all_done` 時不請求也不算，`preflight` 不出現，和本機相同。

不採用「Server 算」：Server 看不到使用者的檔案。不採用「在實作說明的回應加建立日期」：既有的端點已經有它，多一個請求換來不用改線上格式，連舊 Server 也能用。

### D2 worktree 的判斷共用，拒絕的理由依規格的位置寫

引擎的封存守門改成公開的函式，收 workspace 與一句「在這裡封存會怎麼樣」，拒絕訊息的開頭與指路的那一行由它組出；條件不變（`.git` 是檔案、分支有 `speclink/` 前綴，git 不可用就放行）。

本機的訊息不變。遠端的一半呼叫同一個函式，只換掉理由：本機怕的是解封存備份留在 worktree 裡，遠端怕的是程式碼還沒回到主分支就結案。遠端在解析出變更名稱之後、送出封存之前判斷。

### D3 省略名稱沿用既有的挑選程式，沒有變更時照封存的本機結果

遠端封存沒有名稱時，用同一層「沒有給名稱就挑唯一的變更」的程式。這支程式在沒有任何變更時印一行提示、以 0 結束；本機的封存在同樣情況是以 1 結束、訊息在 stderr。封存照本機的做法，其他動詞不變。

先讀清單再封存之間，別人可能新建了第二個變更。這時封存的仍是讀到的那一個，名稱會印在成功訊息裡；它當時確實是唯一的，所以不重讀。

### D4 清單在 checkout 端排序，比較規則用引擎的同一份

引擎的清單排序拆成兩步：把每個變更整理成排序用的三個值（名稱、建立日期、修改時間的秒數），再用一個不讀儲存的函式比較。本機從儲存取這三個值，結果不變；`speclink-checkout` 從線上的清單項目取，再呼叫同一個函式。

遠端清單用使用者的 `--sort`（預設 `modified`）；一次驗多個變更與挑選唯一的變更都用 `modified`，因為本機在這兩處用的是同一個順序。

Server 沒有回報 `modifiedAt` 時，修改時間當成 0。引擎的規則是時間相同就依名稱，所以整張清單退回名稱順序，和現在相同。

不採用「端點加排序參數」：線上已經有需要的全部欄位，加參數要多改 Server、用戶端與端點文件，而且連舊 Server 時沒有效果。

一個極小的差異：本機的 `created` 排序把 metadata 沒有 `schema` 的變更排到最後，線上看不出這件事，遠端照它的建立日期排。經 Server 建立的變更一定有 `schema`，只有匯入的老變更會遇到。

### D5 切換 worktree 政策：先擋、再寫、後同步

順序和本機相同：

1. 要把政策從開改成關時，先找這個 checkout 還開著的 worktree。`speclink-host` 多一個函式 `teardown_blockers_with_server_specs`，和本機的共用同一份找法：規格不在 checkout 時，不檢查 worktree 裡有沒有變更的資料夾。條件因此是分支名稱是 `speclink/<變更>`、這個變更在 Server 上還在進行中，而且 worktree 的資料夾還在（git 對鎖住的 worktree，資料夾刪掉之後仍列在名冊裡）。有任何一個就拒絕，訊息和本機相同，不寫入。
2. 帶修訂版寫入 Server，和現在相同。衝突時 Server 的設定不變，也不同步技能。
3. 政策真的改變時同步技能，範圍等於在這個 checkout 執行 `speclink update` 的技能部分。

同步的程式從 CLI 的更新動詞拆出來，放進 `speclink-checkout`，收一個已經握手的連線：Server 宣告技能就向它要並安裝；沒有宣告就用內建的範本，並在 stderr 說明原因。CLI 的更新動詞改成建立連線之後呼叫它，輸出不變。

切換政策時的 stderr：

- 沒有宣告技能：`speclink: skills generated from this CLI's templates, which do not follow the server's worktree policy — this server does not provide skills`。內建的範本在遠端專案不產生兩支 worktree 技能（正式規格 workspace-tools 原本就這樣規定），所以要讓使用者知道設定改了而技能沒有跟著變。
- 裝了和原本不同版本的技能、或 Server 對某個工具不提供技能：各一行，內容和 `speclink update` 說的是同一件事。句子由 `speclink-checkout` 的同一組函式產生，兩邊只加自己的前綴。

同步失敗時設定已經在 Server 生效：以 exit code 1 結束，stderr 說明設定已寫入，並指路重跑 `speclink update`，和本機相同。

`--dry-run` 不擋、不寫、不同步。只有 `worktree` 這個鍵會觸發 1 與 3。

### D6 既有的遠端測試改期望值時，逐條寫明理由

順序改變會讓「固定名稱順序」的既有測試變紅；`preflight` 會讓「遠端沒有這個欄位」的比對變紅。這兩類是這次要改的行為。其餘既有測試的期望值不改；改了期望值的測試名稱寫進任務的完成註記。

## Implementation Contract

**行為**（都在連到遠端的 checkout）

- `speclink instructions apply --change demo --json`，狀態是 `ready`：多一個 `preflight` 物件，內容等於本機專案在相同的檔案與提案下的結果。
- `speclink archive`（不寫名稱）：

| Server 上進行中的變更 | exit code | 結果 |
| --- | --- | --- |
| 沒有 | 1 | stderr 和本機相同，沒有封存 |
| 一個 | 0 或引擎拒絕時的 1 | 封存那一個 |
| 兩個以上 | 1 | stderr 列出全部名稱，順序和本機相同，沒有封存 |

- 在 `speclink/<變更>` 分支的 worktree 裡封存：exit code 1，stdout 是空的，stderr 說明原因與下一步，Server 沒有收到封存請求。
- `speclink list`、`speclink list --sort created`、`speclink list --sort name`：stdout 與 `--json` 的順序和本機相同。
- `speclink workflow-config set worktree true`：Server 的設定改變，這個 checkout 的技能資料夾多出兩支 worktree 技能，stdout 有寫入與同步兩行。
- `speclink workflow-config set worktree false`，還有 worktree 開著：exit code 1，stderr 逐列變更、分支與路徑，Server 的設定與技能檔都不變。

**介面**

- 線上的路由、請求與回應都不變。
- `preflight`：`{ status, missingFiles: [{ path, referencedIn }], driftedFiles: [], staleness?: { daysOld, isStale } }`，欄位名稱與型別是既有的。

**失敗**

- `new artifact` 沒帶 `--stdin`，而 Server 不認得這個變更的產出流程時：exit code 1，stderr 是 Server 的原因（`Schema not found: …`），沒有送出寫入。變更不存在時的訊息和本機相同。
- 讀單筆變更失敗（離線、401、403、404），或需要直接讀提案而失敗（離線、401、403；404 是沒有提案，當成空的）時，實作說明整個以非零結束，和同一個動詞的其他請求相同，不會悄悄少一個 `preflight`。
- git 不可用時：封存照常送出，政策照常可以關閉，和本機相同。
- 寫入設定遇到修訂版衝突：訊息和現在相同，技能檔不變。

**驗收**

- `crates/host/speclink-server/tests/it/e2e_cli.rs` 對示範 Server 與內容相同的本機專案執行同一串指令，比對五項的 stdout、stderr、exit code 與檔案。
- 以記錄請求的假 Server 證明被拒絕的封存沒有送出，以及 Server 沒有回報修改時間時清單依名稱排序。
- 本機專案的既有測試全部通過，沒有改期望值。

**範圍**

- 在範圍內：`speclink-core`（三個函式的拆分）、`speclink-host`（找 worktree 的條件、投影可不可以原封不動留著、manifest 的 `source`）、`speclink-remote`（讀出連線的位址）、`speclink-checkout` 的 `src/remote.rs`、`src/verbs/query.rs`、`src/verbs/checks.rs`、`src/verbs/instructions.rs`、`src/verbs/lifecycle.rs`、`src/verbs/station.rs`（蓋章與丟棄後清快照）、`src/verbs/new.rs`（範本取自變更的產出流程）、`src/verbs/workflow_config.rs` 與新的 `src/skills.rs`、`speclink-cli`（更新動詞改呼叫共用的同步）、使用者文件。
- 不在範圍內：Speclink Desktop、Server 的路由與產品程式、技能原稿、線上的請求與回應。

- 排查發現而不改、寫進文件的差異：沒有寫名稱而且沒有進行中的變更時，`artifact cat`、`new artifact`、`task done`、`task undone` 在遠端以 0 結束（D3 決定其他動詞不變）；`new artifact` 沒帶 `--force` 而文件已存在時的訊息。

## Risks / Trade-offs

- [跨平台：Windows 的 worktree 路徑與 `.git` 檔案] → 判斷沿用引擎與宿主套件既有的程式，它們已經在三個平台的 CI 上跑；新測試比對路徑時逐段組出期望值。
- [回歸：不帶 `--sort` 的遠端清單改變順序，依賴名稱順序的腳本會受影響] → 列在相容性影響與文件；`--sort name` 可以維持舊的順序。
- [修改時間的精度與本機不同：Server 的儲存回報的是寫入時間，匯入的專案每個變更可能同一刻] → 引擎的規則是截整秒、同時依名稱，結果固定。文件寫明遠端的修改時間是 Server 收到寫入的時間。
- [關閉政策時看不到別人的 worktree] → 只能擋這個 checkout 的。訊息與文件都說「這個 checkout」。別人的 checkout 在下一次 `speclink update` 才會少掉那兩支技能，所以他們手上的 worktree 還合併得了。
- [封存在 worktree 被擋下，影響習慣在 worktree 封存遠端變更的人] → 訊息直接寫出下一步；本機一直是這樣。
- [實作說明多一個請求] → 只在 `ready` 時發生一次。

## Open Questions

沒有。
