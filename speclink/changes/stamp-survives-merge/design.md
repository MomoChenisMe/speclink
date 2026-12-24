## Context

- 章（stamp）以 `reviewed_scope`／`verified_scope` 記錄範圍內每個檔的整檔 SHA-256（`content_fingerprint_bytes`）。`stale_reason` 逐檔比對，任一檔不同即失效；封存守門據此拒絕，沒有略過的旗標。
- 蓋章時刪除工單，所以失效後沒有舊工單可以續跑，只能從第一輪開始。
- `/speclink-worktree-merge` 目前的順序是：rebase → 有衝突就 abort → 退回一般 merge → 再有衝突就停下交回使用者。
- 審查與驗證的範圍凍結、快照與 git 操作都在 speclink-host 的 `change_diff`；章的寫入在 speclink-core 的 `quality::station`；CLI 收集本機事實再呼叫兩者。`review prepare`、`review scope`、`verify scope` 是既有的「只在有 checkout 的一端執行」的動詞。
- 討論 positioning-and-process-cost 曾延後「章失效的引擎改動」，依據是重蓋比例低於 10%。這次查到比例低是因為使用者改成先合併才蓋章，那個依據不成立。
- 使用者已接受的取捨：只複查有衝突的檔，可能漏掉整套重跑才看得到的問題（過去 12 次整套重跑有 5 次抓到新問題）。

## Goals / Non-Goals

**Goals:**

- worktree 內蓋好的章，在合併後能直接封存，除非這個變更自己的內容被改動。
- 合併有衝突時，使用者不必自己解，也不必整套重跑兩站。
- 章被沿用這件事看得出來。
- 主分支不會收到還沒核對過的結果。

**Non-Goals:**

- 不處理主分支上其他已蓋章、未封存的變更，因為這次合併而失效的情況（討論已延後）。
- 不改失效判定本身：章仍然逐檔比對整檔指紋，封存守門不變。
- 不做遠端模式的沿用（見 D7）。
- 不讓引擎或指令替使用者解決衝突；解衝突是代理依技能做的事。
- 不改 `/speclink-apply-with-worktree` 收尾時的 rebase（那時還沒有章）。

## Decisions

### D1 在 worktree 內核對完才合併進主分支

核對、測試與複查都在 worktree 的分支上做，全部通過才以 fast-forward 合併。這樣主分支永遠不會出現「合併了但章失效」的中間狀態，失敗時使用者只要處理 worktree。

替代方案：先合併再在主 checkout 核對——複查若抓到必修項，主分支上已經有未通過的內容，不採用。

### D2 以加入與刪除的行判斷本變更的內容是否原封不動

設 M 是合併前主分支的 commit（`--base`），S 是蓋章內容所在的分支 commit（`--stamped`），HEAD 是 rebase 之後的分支。對章內每個指紋不同的檔，比較兩份差異：

- 蓋章時：從 `git merge-base S M` 到 S；
- 合併後：從 M 到 HEAD。

兩份差異以零行上下文產生，只取加入與刪除的行（去掉行尾的 CR），忽略行號。兩個序列完全相同，就是「這個變更的修改原封不動，只是周圍被主分支改過」。任何不同都視為需要複查，寧可多查也不放過。

git 參數固定為 `diff --unified=0 --no-renames --no-ext-diff --no-textconv --no-color --diff-algorithm=myers --indent-heuristic`，不受使用者的 git 設定影響；路徑以 `--literal-pathspecs` 傳入。二進位檔沒有可比的行，指紋不同就需要複查。檔已不在工作目錄時也一樣：沒有內容可以記下新的指紋。

替代方案：`git patch-id`——會把上下文算進去，主分支只改鄰近的行就不相等，不採用。替代方案：章改記「行」而不是「檔」——會改變所有既有章的意義與封存守門，範圍太大，不採用。

### D3 核對的唯一實作在 speclink-host，寫入在 speclink-core

- 新模組 crates/host/speclink-host/src/stamp_carry.rs 只做一件事：給定章的範圍、兩個 commit 與複查過的檔，回傳每個檔的判定。它讀 git 與工作目錄，不寫任何檔案。
- speclink-core 的 `quality::station` 新增一個寫入函式：收到「檔案、新指紋、判定」後更新兩站的章。它不讀 git，也不讀工作目錄。
- speclink-verbs 負責參數解析與輸出文字；speclink-cli 把三者接起來。

介面深度檢查：接縫在 host，路徑上只有 CLI 一個轉接；藏在介面後面的是兩份差異的產生與比對、指紋計算與工單涵蓋範圍的判斷；刪掉它，技能就得自己比對差異並手改變更資料。

### D4 每個檔的四種判定

| 判定 | `--json` 的 status | 條件 | 結果 |
| --- | --- | --- | --- |
| 沒變 | `unchanged` | 指紋與章相同 | 保留原指紋 |
| 已複查 | `rechecked` | 指紋不同，該站未結工單的 Scope 聯集含這個檔 | 更新指紋 |
| 本變更的內容相同 | `sameEdit` | 指紋不同，不在工單內，D2 的兩個序列相同 | 更新指紋 |
| 有變動 | `changed` | 以上皆非 | 不寫入，要複查 |

已複查的檔若已不在工作目錄，從章的範圍移除並記進 `reviewed_missing`／`verified_missing`。工單 Scope 裡原本不在章內的檔（複查時的修正動到的新檔）加入章的範圍。兩站中任何一站有 `changed`，整個指令零寫入。

判定順序照上表由上而下，先符合者為準。指令成功時，有章那一站的未結工單一律消耗，即使每個檔都是 `unchanged`。

有衝突的檔一律要複查，即使解完之後本變更的內容相同：這是討論的決定，由技能把衝突檔放進複查清單，指令不判斷有沒有發生過衝突。

### D5 兩站的章一次寫入

兩站的章在同一份 metadata，所以一次寫入更新兩站：更新 `*_scope` 與 `*_missing`、把 `*_commit` 改成目前的 HEAD、寫入 `*_carried_at`、把複查工單的輪數累加進 `*_rounds`。`*_at`、`*_by`、`*_with`、`*_tasks_total`、`*_outstanding` 不變——它們描述的是當初那次檢查。

寫入順序沿用既有的蓋章規則：先刪複查工單，再寫 metadata。

- 刪第一張工單失敗：零寫入。
- 刪第二張工單失敗，或寫 metadata 失敗：章維持舊指紋，封存守門會拒絕；重跑合併複查即可補救。不會出現「章已更新但工單還在」。

`*_carried_at` 併入清章的欄位組，所以重新蓋章或清章時會一併移除。metadata 的寫出沿用 `KeyLines` 與 `yaml_scalar`。

### D6 衝突由代理在 worktree 內解決

技能寫明固定做法：

1. 先看兩邊的目的：這個變更的提案與規格，以及主分支上碰過該檔的提交。
2. 兩邊的修改能並存時全部保留；清單、匯入與附加在檔尾的內容屬於這一類。
3. 產生出來的檔（例如快照與鎖定檔）用專案的指令重新產生，不手動拼接。
4. 檢查 git 不會報但會壞的地方：一邊改名或刪除而另一邊還在用的名稱、改過的函式參數、重複的定義、兩邊都往上加的版號。
5. 跑建置與受影響的測試，選法沿用驗證門的三條規則。
6. 逐檔說明兩邊各要什麼、怎麼解的。

兩邊對同一個行為給出互相矛盾的要求、無法並存時才停下來問。測試修不好時停下，主分支沒有被動到，並告訴使用者 rebase 前的 commit，方便回到原狀。

### D7 遠端模式這次不做沿用

遠端專案封存時由 Server 執行，沒有工作目錄可讀，只比對任務數，不比對檔案內容，所以合併不會讓封存被擋。為它做沿用需要新的線上端點與修訂衝突處理，收益卻只有「宿主自己比對指紋」這一種用法。`review carry` 在遠端 checkout 以非零結束並說明原因；遠端渲染的合併技能不含核對與複查的步驟，但會在有衝突時建議重跑品質關卡。這列為已知缺口。

### D8 複查只看指定的檔，沿用兩站的規則

合併複查是一種呼叫方式，不是第三套規則：

- quality 收到「合併複查」與檔案清單後，先以 `speclink review prepare <change> --base <M>` 重設起點，再照平常的方式凍結範圍並派出三個子代理，但簡報與工單的 Scope 只含指定的檔。
- 只有一站有章時，直接呼叫那一站。
- 乾淨時不停頓，把工單留著交回合併流程，由 `review carry` 消耗。
- 有必修項時照一般停頓處停下，不提供蓋章選項；修正後的複驗也只看同一範圍與修正動到的檔。
- 使用者選擇停下時，合併技能列出未修的必修項並放棄複查工單。工單留著的話，之後一般的品質關卡會接續它，蓋出只涵蓋幾個檔的章。
- 對話中斷而留下的工單由共用段落的守門擋下：有章、有未結工單、且 D10 的參照存在時，一般呼叫停下並指向合併技能。

替代方案：讓 `review stamp` 支援只蓋部分檔——會讓一般蓋章也能縮小範圍，破壞「章涵蓋整個變更」的意義，不採用。

### D9 主分支在過程中又前進時重做一次

fast-forward 被拒代表主分支又動了。這時以新的主分支重跑 rebase、測試與核對；`--stamped` 改用這次核對後的分支 commit。連續兩次被拒就停下並說明，不退回一般 merge：一般 merge 會繞過核對，並在主分支留下沒檢查過的合併結果。

### D10 以本機 git 參照記住上一次沒做完的合併

核對需要「蓋章內容所在的 commit」，但 rebase 之後分支已經改寫，中途停下再重跑就找不到它。技能在 rebase 前把該 commit 記在 `refs/speclink/pre-merge/<change名>`，worktree 移除後刪除。這個參照同時保護舊 commit 不被 git 回收，也是使用者想回到原狀時的位置。

重跑時不知道上一次哪些檔有過衝突，所以複查清單改用「兩邊都改過的所有檔」，寧可多查。參照指向的內容與章不符，代表使用者在停下之後重新蓋過章，改用目前的 commit 重試一次。

替代方案：從 git 的 reflog 找——會過期，也無法確定是哪一筆，不採用。替代方案：寫進變更的 metadata——會進入提交，而這是本機的暫時狀態，不採用。

### D11 worktree 內開跑前不再要求先 rebase

原本停下的理由是「之後再 rebase 會讓章失效」。有了 D1 到 D4，這個理由在會用合併技能收尾的分支上不成立，所以只在 linked worktree 的 `speclink/<change名>` 分支改成列出檔案後直接繼續。其他分支沒有合併技能幫忙核對，照舊停下。

## Implementation Contract

**行為**

- worktree 內蓋過章的變更，合併後可以直接封存，除非技能明確回報要複查且尚未完成。
- 有衝突時使用者會看到每個衝突檔的解法說明，不需要自己動手。
- `speclink show <change> --json` 看得到章在什麼時候被沿用。

**介面與資料形狀**

- 指令：`speclink review carry <change> --base <rev> --stamped <rev> [--json]`，兩站共用，不讀 stdin。
- 前置檢查，任一不成立即非零結束且零寫入：
  1. 變更存在，且至少一站有章；
  2. 兩個 rev 都解析得到 commit，`--base` 是 HEAD 的祖先；
  3. `--stamped` 上每個章內檔案的內容指紋等於章記下的指紋；
  4. 章與工單涵蓋的檔在工作目錄都已提交（與 HEAD 相同）；
  5. 寫碼任務全部完成，任務總數與章記下的相同；
  6. 有章那一站的未結工單，末輪沒有必修 finding（標為 `(accepted)` 的也算有）：要帶保留就重跑完整的品質關卡。
- `--json` 的 payload：

```json
{
  "change": "add-login",
  "state": "carried",
  "stations": [
    { "station": "review", "files": [{ "path": "src/app.rs", "status": "sameEdit" }] },
    { "station": "verify", "files": [{ "path": "src/app.rs", "status": "sameEdit" }] }
  ]
}
```

  `state` 為 `unchanged`、`carried` 或 `needsRecheck`。`stations` 只列有章的站；`files` 列該站的全部檔，依路徑排序。

| state | exit code | stdout | stderr | 寫入 |
| --- | --- | --- | --- | --- |
| `unchanged` | 0 | 一行說明或 payload | 空 | 無 |
| `carried` | 0 | 一行說明或 payload | 空 | 章；消耗複查工單 |
| `needsRecheck` | 1 | `--json` 時為 payload，否則空 | 逐站列出要複查的檔與下一步 | 無 |

- metadata：選填的 `reviewed_carried_at`、`verified_carried_at`，值為帶時區的 RFC 3339。
- 狀態輸出：已蓋章的 `review`／`verify` 物件多一個選填的 `carriedAt`，本機、遠端與宿主相同。

**失敗情況**

- 工單存在但沒有章：以「沒有章可沿用」拒絕。
- 工單未涵蓋全部要複查的檔：仍是 `needsRecheck`，列出缺的檔，工單保留。
- 工單末輪仍有必修 finding：拒絕，stderr 點名那一站，工單保留。
- git 指令失敗：原文回報，零寫入。

**驗收**

- `cargo test -p speclink-host`、`cargo test -p speclink-core`、`cargo test -p speclink-verbs`、`cargo test -p speclink-cli --test it stamp_carry`、`cargo test -p speclink-protocol`、`cargo test -p speclink-remote` 通過。
- CLI 測試以真實 git repo 重現討論中的情境：變更改第 5 行、主分支改第 35 行，rebase 後封存被拒；執行 `review carry` 後封存通過。

**範圍**

- 在範圍內：核對指令、章的沿用欄位與輸出、四個技能、文件中英兩版。
- 不在範圍內：失效判定規則、封存守門、遠端端點、桌面畫面、其他變更的章。

## Risks / Trade-offs

- [兩邊改不同行、合起來卻出錯] → 主分支改過章內檔案時，先跑受影響的測試，通過才核對；這是使用者接受的取捨。
- [代理解錯衝突] → 逐檔說明解法、跑測試、兩站複查衝突檔；主分支在通過之前不動；保留 rebase 前的 commit。
- [差異演算法在不同周圍內容下切法不同，把原封不動判成有變動] → 結果只會多複查，不會少查；git 參數固定。
- [使用者傳錯 commit] → 前置檢查第 3 項要求 `--stamped` 的內容真的等於章。
- [Windows 的行尾與路徑] → 比較前去掉行尾 CR；路徑一律用正斜線；指紋沿用既有的 CRLF 正規化；命令列長度限制沿用既有的分批做法。
- [使用 smudge 過濾器的 repo，git 物件內容與工作目錄不同] → 前置檢查第 3 項會拒絕，退回重跑品質關卡，不會誤放行。
- [回歸對照：沒有沿用過的章輸出要維持位元級不變] → `carriedAt` 缺席時不序列化；既有的 golden 與 CLI 測試不改期望值。
- [不再退回一般 merge，主分支很忙時可能連續被拒] → 重做一次；第二次仍被拒才停下，由使用者挑時間再跑。

## Open Questions

沒有待決問題。
