# change-diff-scope Specification

## Purpose

品質關卡審查面的界定語意：Apply 開始前記錄的 host-local baseline、以 git 解析完整 worktree patch 的 discovery scope、把 discovery 與 validation 綁在一起的凍結快照，以及 review scope 的人眼與 --json 兩路契約。本 capability 保證審查面可重現且範圍歧義時 fail closed——只能以 hash-pinned selection 解鎖，remote workspace 與本機共用同一 resolver。

## Requirements

### Requirement: Apply 開始前記錄 host-local baseline

Apply 技能 SHALL 在執行 in-progress add 前呼叫 speclink review prepare <change>（不帶旗標）。該子指令 SHALL 不讀 stdin；不帶旗標時的行為如本條所述，`--base`／`--from` 兩個旗標的行為見「以可信 commit 重設 Apply baseline 並承接快照」。不帶旗標時，prepare 於 `.speclink/review-scopes/<change>/baseline.json` 記錄 version、change、baseCommit、dirtyFilesAtStart、capturedAt、confidence；JSON 欄位 SHALL 為 camelCase。touched v1／v2 記錄、change metadata 與遠端儲存的文件 SHALL NOT 因 baseline 而增欄。

change 尚未帶 started_* 時，prepare SHALL 以當下 Git HEAD、開始前 dirty paths 與 UTC RFC3339 時間原子取代舊 baseline，confidence 為 initial。change 已開始且 baseline 存在時 SHALL 保留首次 baseline；已開始但 baseline 缺失時 SHALL 記 confidence=late；無 Git checkout 時 SHALL 記 confidence=unavailable 且 baseCommit=null。initial 成功 SHALL exit 0 且 stdout 為空；late／unavailable SHALL exit 0、stdout 為空並在 stderr 顯示後續審查需明示 fixed point。寫入失敗或 change 不存在 SHALL 非零結束，且 Apply 技能 SHALL NOT 接著執行 in-progress add。

#### Scenario: 首次 Apply 記錄乾淨 baseline

- **WHEN** 任務尚未開始、HEAD 為 40 字元 commit SHA，worktree 有 `notes/local.txt` 一個既存髒檔，Apply 技能開始執行
- **THEN** prepare exit 0、stdout 為空，baseline 的 baseCommit 為該 SHA、dirtyFilesAtStart 為 ["notes/local.txt"]、confidence 為 initial，touched 記錄不存在

#### Scenario: 已開始但 baseline 缺失

- **WHEN** change 已帶 started_at 且 host-local baseline 不存在時執行 review prepare
- **THEN** command exit 0、stderr 說明 baseline 為 late，記錄不得被 resolver 當成可信自動歸屬

#### Scenario: baseline 寫入失敗停止 Apply 起點

- **WHEN** `.speclink/review-scopes/<change>` 無法寫入
- **THEN** review prepare 非零結束，in-progress add 不執行，change metadata 維持原狀


<!-- @trace
source: retire-teamstore-and-drivers
updated: 2026-11-17T22:53:25+08:00
-->

---
### Requirement: Git-backed discovery scope 解析完整 worktree patch

speclink review scope <change> SHALL 以 touchedFiles 聯集作自動候選路徑，使用可信 baseCommit 到目前 worktree 的 Git diff，涵蓋 staged、unstaged、rename、delete 與 touched untracked additions；SHALL NOT 使用只比較 commit graph 的 `<base>...HEAD`。規格資料夾內的 artifacts 與 `.speclink` work data SHALL NOT 成為 review target。

成功的文字 file delta SHALL 回報 oldPath、newPath、kind、beforeHash、afterHash 與 hunks；每個 hunk SHALL 含 id、oldStart、oldLines、newStart、newLines。addition SHALL 允許 oldStart=0、oldLines=0；deletion SHALL 允許 newStart=0、newLines=0；多段修改 SHALL 保留多筆 hunk。rename SHALL 保留 oldPath 與 newPath。binary SHALL 回報 file hashes 與 kind=binary，hunks 為空。

#### Scenario: 未提交 staged 與 unstaged 內容都在 scope

- **WHEN** touched path 同時有 staged 與 unstaged 修改，baseCommit 等於 Apply 開始時 HEAD
- **THEN** review scope 的 patch 同時含兩部分修改，即使 `git diff <base>...HEAD` 對該 fixture 為空

#### Scenario: untracked touched file 是整檔 addition

- **WHEN** touchedFiles 含一個未追蹤 UTF-8 檔案
- **THEN** resolved payload 將它列為 added，beforeHash 為 null，首個 hunk 的 oldStart=0、oldLines=0

#### Scenario: delete 與 rename 保留雙端語意

- **WHEN** touched scope 含一個刪除檔與一個 Git 可辨識 rename
- **THEN** delete 的 afterHash 為 null 且 newLines=0，rename 同時輸出 oldPath 與 newPath


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: review scope 的 human 與 JSON 契約

speclink review scope <change> SHALL 支援 `--json`、`--base <rev>`、`--candidate-hash <sha256>` 與可重複的 `--include-hunk <id>`，且 SHALL NOT 讀取 stdin。自動歸屬成功時 command SHALL exit 0 並建立 frozen snapshot。

`--json` resolved payload SHALL 含 change:string、phase:"discovery"|"validation"、state:"resolved"、baseCommit:string、candidateHash:string、patchHash:string、paths:string[]、files:array、patch:string、outOfScopeChanged:string[]（恆存在，無範圍外變動時為空陣列）；files 每項 SHALL 含 oldPath:string|null、newPath:string|null、kind:string、beforeHash:string|null、afterHash:string|null、hunks:array；validation phase 的 files 每項 SHALL 另含 attribution:"finding"|"adjacent"|"new"，discovery phase SHALL 缺席該欄位；hunks 每項 SHALL 含 id:string 與四個 number ranges。human 成功路徑 SHALL 將 phase、patchHash、路徑數與 hunk 數寫至 stdout；outOfScopeChanged 非空時 SHALL 另以一行列出範圍外變動路徑。兩條路徑於 `--no-color` 下 SHALL 不含 ANSI。

#### Scenario: JSON resolved payload 可供 reviewer 使用

- **WHEN** 對可自動歸屬的兩檔三 hunk change 執行 review scope --json
- **THEN** exit 0、stdout 為合法 JSON、state 為 resolved、paths 有兩項、hunks 合計三項且 patchHash 以 `sha256:` 開頭

#### Scenario: validation payload 帶出身標記與範圍外註記

- **WHEN** 驗證輪的修復動到一個 findings 檔與一個未點名候選檔，另有一個 discovery 時被排除的檔也變動
- **THEN** resolved payload 的 files 分別帶 attribution "finding" 與 "adjacent"，outOfScopeChanged 含被排除檔的路徑且該檔不在 files 中

#### Scenario: 找不到 change

- **WHEN** 對不存在的 change 執行 review scope
- **THEN** command 非零結束、stderr 說明找不到 change，stdout 為空且不得建立 baseline 或 snapshot


<!-- @trace
source: review-validation-scope-movement
updated: 2026-08-05
-->

---
### Requirement: 歧義 scope 必須 fail closed 並以 hash-pinned selection 解鎖

baseline 缺失／late／unavailable、base commit 不可解析、touched path 已在 dirtyFilesAtStart、另一 active change 的 touched record 重疊時，review scope SHALL 視為 needsInput，不得建立 frozen snapshot。needsInput SHALL 僅發生於 discovery phase——validation phase 的範圍歸因依「frozen snapshot 綁定 discovery 與 validation patch」以內容移動解析，SHALL NOT 產生 needsInput。

human 路徑 SHALL 非零結束並於 stderr 列出 ambiguous paths，以及可信 `--base`、hash-pinned `--include-hunk`、隔離 worktree 三種處置。`--json` 路徑 SHALL 將 state:"needsInput"、candidateHash:string|null、ambiguousPaths:string[]、files:array 寫至 stdout後非零結束；candidate 可計算時 files SHALL 帶可選 hunk IDs。

人工 selection SHALL 同時提供前次 candidateHash 與至少一個 include-hunk。resolver SHALL 重算完整 candidate；hash 不符、hunk ID 不存在、重複 ID、選取 binary delta 或空選擇 SHALL 非零拒絕且零 snapshot effects。成功 selection SHALL 只把選定文字 hunks 納入 frozen patch，仍以實際檔案 before／after hashes 作漂移錨。

touchedFiles 缺失或為空時 SHALL NOT 自動審查全 worktree；使用者明示 `--base` 後，resolver SHALL 只把整個 diff 當 needsInput candidate，仍須 hash-pinned hunk selection 才能凍結。

#### Scenario: 開始前已髒的 touched file 不被靜默認領

- **WHEN** baseline 的 dirtyFilesAtStart 與 touchedFiles 都含 `src/lib.rs`
- **THEN** review scope 非零結束、state 為 needsInput、ambiguousPaths 含 `src/lib.rs`，snapshots 目錄不新增檔案

#### Scenario: candidate 漂移拒絕舊選擇

- **WHEN** 第一次 needsInput 回報 candidateHash A，使用者選 hunk 前 worktree 又改變並以 A 重試
- **THEN** command 非零結束、stderr 說明 candidate 已漂移，不建立 snapshot

#### Scenario: hash-pinned hunk selection 成功

- **WHEN** candidateHash 未變且使用者選取同一文字檔的兩個有效 hunk IDs
- **THEN** command exit 0，resolved patch 僅含該兩個 hunks，files 的 beforeHash／afterHash 仍錨定實際整檔內容


<!-- @trace
source: review-validation-scope-movement
updated: 2026-08-05
-->

---
### Requirement: frozen snapshot 綁定 discovery 與 validation patch

resolved scope SHALL 在 `.speclink/review-scopes/<change>/snapshots/` 原子建立 version 1 snapshot；檔名 SHALL 使用 patchHash 的十六進位 digest，不含 `sha256:` 的冒號。snapshot SHALL 記錄 change、phase、candidateHash、patchHash、baseCommit、createdAt、dirtyFilesAtCapture path/hash、canonical patch、file deltas、hunk ranges，以及 UTF-8 scope 的 beforeText／afterText；binary SHALL 只記 hashes。

工單不存在時 phase SHALL 為 discovery。工單存在時 phase SHALL 為 validation，resolver SHALL 比對上一輪快照 dirtyFilesAtCapture 全部條目的現況雜湊，內容移動者 SHALL 進驗證 patch：在保存 scope（patch deltas 與 carried texts）內的路徑比較 frozen afterText 與目前內容；不在保存 scope 但更早某輪快照收錄過的路徑 SHALL 沿工單各輪 patchHash 鏈（新→舊）回走，以最近收錄該路徑的快照重建凍結後狀態並輸出其差異（attribution "adjacent"）；任何輪皆未收錄的路徑 SHALL NOT 進 patch，SHALL 列入 outOfScopeChanged 註記且不阻擋凍結。再加入上輪 capture 後才變髒的新路徑（attribution "new"）。內容未移動的路徑 SHALL NOT 進驗證 patch。snapshot 缺失（含回走鏈中任一輪）或工單 patchHash 與 snapshot 不符 SHALL 非零結束，不得退回整檔 discovery。

review stamp 或 review discard 成功後 SHALL 清除該 change 的 review snapshots但保留 Apply baseline；清除失敗 SHALL 以 stderr warning 回報，且 SHALL NOT 回滾已完成的工單／metadata mutation。scope 已寫 snapshot但 add-round 失敗形成的 orphan SHALL 在下一次無對應工單的 scope 前清除。

#### Scenario: follow-up 只輸出 remediation patch

- **WHEN** Round 1 snapshot 保存 A 與 B，修正只改 A 並新增一個先前乾淨的 C
- **THEN** validation patch 只含 A 自 frozen afterText 起的差異與 C 的新差異，不重新輸出未修改的 B

#### Scenario: 未點名候選檔的修復以 adjacent 段進驗證 patch

- **WHEN** Round 1 candidate 收錄 A 與 B，findings 只點名 A，修復同時改動 A 與 B
- **THEN** Round 2 validation patch 含 A（attribution "finding"）與 B 自其最近收錄輪凍結後狀態起的差異（attribution "adjacent"），凍結 resolved 而非 needsInput

#### Scenario: 連續多輪修復未點名檔沿雜湊鏈回走

- **WHEN** B 於 Round 2 以 adjacent 段收錄後，Round 2 的修復再次改動 B
- **THEN** Round 3 凍結沿 patchHash 鏈取 Round 2 快照重建 B 的凍結後狀態，正常 resolved 輸出新差異

#### Scenario: 範圍外變動註記不擋凍結

- **WHEN** discovery 時經 hash-pinned selection 排除的檔案於驗證期間變動
- **THEN** 驗證輪凍結照常 resolved，該檔列於 outOfScopeChanged 且不在 patch 中，human 輸出含一行範圍外變動路徑

#### Scenario: snapshot 缺失不退回 discovery

- **WHEN** ticket 的 lastRound.patchHash 存在但 host-local snapshot 已被移除
- **THEN** review scope 非零結束並說明無法精確驗收，不能用 touched 整檔或目前 worktree 重新 discovery

#### Scenario: 成功蓋章後清除 snapshots

- **WHEN** review stamp 成功且 snapshots 存在
- **THEN** canonical review 工單與章依 review-station 契約更新，snapshots 被清除、baseline 保留


<!-- @trace
source: review-validation-scope-movement
updated: 2026-08-05
-->

---
### Requirement: remote workspace 使用同一 host resolver

Remote Store workspace 的 review prepare 與 review scope SHALL 在執行 agent 持有的 local checkout 操作 baseline 與 snapshots；touched 認領 SHALL 自 Store 的 evidence 記錄讀取——fs 模式讀本地 evidence 檔，remote 模式 SHALL 經 typed remote client 的 change evidence 讀取端點取得，SHALL NOT 以本地檔案替代。多 actor 的 evidence entries 其 touched SHALL 取聯集；evidence 內的 head commit SHALL NOT 參與 scope 解析。併行認領守門所需的其他 active change evidence SHALL 同樣自 Store 讀取，無 evidence 的 change 視為零認領。active changes 與 ticket SHALL 透過 typed remote client 讀取。Server SHALL NOT 新增 Git diff endpoint，也 SHALL NOT 保存 host-local baseline／snapshot。

evidence 缺席或 touched 為空時 SHALL 維持 EmptyTouched fail-closed 與 needsInput 手動路徑。離線、認證失效或 remote read 錯誤（含 evidence 讀取失敗）時 command SHALL 非零結束且不寫 baseline／snapshot，SHALL NOT 把讀取失敗靜默降級為空認領。成功 scope 後的 review add-round／stamp／discard SHALL 繼續走既有的遠端文件與 revision 契約；scope 本地 Git 錯誤 SHALL NOT 被包裝成 revision conflict。

#### Scenario: remote scope 仍使用 local checkout

- **WHEN** workspace 連線 Remote Store，server 的 change evidence 帶 touched files，local checkout 有可信 baseline
- **THEN** review scope 自 server evidence 取得 touched 認領，使用 local Git 產生與 fs mode 同欄位的 resolved payload，server 不收到 patch 或 snapshot

#### Scenario: remote 離線時零 sidecar effects

- **WHEN** review scope 取得 remote ticket 前發現連線離線
- **THEN** command 非零結束、stderr 回報連線錯誤，baseline 與 snapshots 內容不變

#### Scenario: remote task done 後 scope 自動解析

- **WHEN** remote workspace 的 change 以 task done 回報 touched files，隨後同一 checkout 執行 review scope 且未帶任何手動旗標
- **THEN** scope 回 resolved payload，touched 認領即 task done 回報的檔案集合，不出現 needsInput

#### Scenario: 多 actor evidence 取聯集

- **WHEN** 同一 change 的 evidence 含兩位 actor 的 entries，touched files 分別為不同檔案集合
- **THEN** scope 的 touched 認領為兩集合的聯集，與 fs 模式 TouchedRecord 語意一致

#### Scenario: remote evidence 缺席維持 fail-closed

- **WHEN** remote workspace 的 change 無任何 evidence 記錄，執行 review scope 且未帶手動旗標
- **THEN** command 以 needsInput 回報 EmptyTouched 理由，手動旗標路徑（--base 或 --candidate-hash 加 --include-hunk）維持可用

#### Scenario: 併行認領守門於 remote 生效

- **WHEN** 同 workspace 另一 active change 的 server evidence 認領了與本 change 重疊的檔案
- **THEN** scope 回報的守門結果與 fs 模式同形，重疊認領不被靜默忽略


<!-- @trace
source: retire-teamstore-and-drivers
updated: 2026-11-17T22:53:25+08:00
-->

---
### Requirement: 以可信 commit 重設 Apply baseline 並承接快照

`speclink review prepare <change> --base <rev> [--from <worktree-path>]` SHALL 不讀 stdin，並依下列順序執行；前三步任一失敗 SHALL 非零結束、stderr 說明原因，且 SHALL NOT 寫入任何檔案：

1. 以 `git rev-parse --verify <rev>^{commit}` 把 `<rev>` 解析成完整 SHA，解析不到即失敗；以 `git merge-base --is-ancestor` 確認該 SHA 是目前 HEAD 的祖先，不是即失敗。
2. 目標 checkout 已有該 change 的 baseline，且審查或驗證任一站工單未結（工單存在而未蓋章）時失敗，stderr 點名哪一站——該站的快照綁著舊基準。目標沒有 baseline 時不做此檢查。
3. 帶 `--from` 時，該路徑不存在即失敗；`--from` 未搭配 `--base` 時失敗。
4. 帶 `--from` 時，把來源 checkout 中該 change 的審查快照與驗證快照（`.speclink/review-scopes/<change>/` 下兩站各自的快照目錄）逐檔複製到目前 checkout 的同一位置；目標已有同名快照檔即略過（檔名為 patchHash digest，同名即同內容）；每個檔案以暫存檔加 rename 原子寫入。來源沒有快照目錄時不複製、不視為錯誤。來源的 baseline.json SHALL NOT 被複製。
5. 最後以原子寫入產生 baseline：baseCommit 為步驟 1 的完整 SHA、dirtyFilesAtStart 為當下的 dirty paths、capturedAt 為 UTC RFC3339、confidence 為 initial；格式與不帶旗標時相同。

成功 SHALL exit 0、stdout 為空。步驟 4 中途失敗時 SHALL 非零結束，已複製的快照留著、baseline 未寫；以同樣參數重跑 SHALL 略過已存在的快照並完成剩餘步驟。remote 模式下 baseline 與快照仍是本機 checkout 的資料，行為與本機相同。不帶旗標的既有行為與輸出 SHALL 維持不變。

#### Scenario: 合併後在主 checkout 寫入基準並承接快照

- **WHEN** 主 checkout 無該 change 的 baseline，HEAD 的父 commit 為 M，來源 worktree 有一份審查快照與一份驗證快照，執行 `speclink review prepare demo --base M --from ../wt-demo`
- **THEN** exit 0、stdout 為空；主 checkout 的 baseline 為 baseCommit=M 的完整 SHA、confidence=initial；兩份快照出現在主 checkout 對應的快照目錄；之後 `speclink review scope demo --json` 不再回報 baseline 缺失

#### Scenario: 指定的 commit 不是 HEAD 的祖先

- **WHEN** `--base` 指向一個不在目前 HEAD 歷史上的 commit
- **THEN** 非零結束、stderr 說明該 commit 不是 HEAD 的祖先，baseline 與快照目錄皆不變

#### Scenario: 解析不到的 rev

- **WHEN** `--base no-such-ref`
- **THEN** 非零結束、stderr 說明解析不到 commit，零寫入

#### Scenario: 有未結工單時拒絕改寫既有基準

- **WHEN** worktree 內已有該 change 的 baseline，且審查工單存在而未蓋章，執行 `speclink review prepare demo --base T`
- **THEN** 非零結束、stderr 點名審查站工單未結，baseline 位元級不變

#### Scenario: 來源沒有快照照常成功

- **WHEN** 來源 worktree 從未跑過品質關卡，執行 `speclink review prepare demo --base M --from ../wt-demo`
- **THEN** exit 0，只寫入 baseline，快照目錄不建立

#### Scenario: --from 單獨使用被拒

- **WHEN** 執行 `speclink review prepare demo --from ../wt-demo`（未帶 --base）
- **THEN** 非零結束、stderr 說明 --from 必須搭配 --base，零寫入

#### Scenario: 複製中途失敗後重跑完成

- **WHEN** 承接快照時第二個檔案寫入失敗，之後以同樣參數重跑
- **THEN** 第一次非零結束且 baseline 未寫；重跑略過已存在的第一個檔案、複製其餘檔案並寫入 baseline，exit 0

<!-- @trace
source: quality-gate-speedup
updated: 2026-10-14T21:31:03+08:00
-->

---
### Requirement: 合併時核對章涵蓋的檔案

`speclink review carry <change> --base <rev> --stamped <rev>` SHALL 逐檔判定章涵蓋的內容在合併後是否仍站得住。`--base` 是合併前主分支的 commit，`--stamped` 是蓋章內容所在的分支 commit。

每個檔的判定依下表由上而下，先符合者為準：

| status | 條件 |
| --- | --- |
| `unchanged` | 工作目錄的內容指紋與章記下的相同 |
| `rechecked` | 指紋不同，且該站未結工單的 Scope 聯集含這個檔 |
| `sameEdit` | 指紋不同，主分支自分岔點以來改過這個檔，且這個變更在該檔加入與刪除的行，在蓋章時與合併後完全相同 |
| `changed` | 以上皆非 |

`sameEdit` 的比較：

- 蓋章時的差異 SHALL 取自 `--stamped` 與 `--base` 的分岔點到 `--stamped`；合併後的差異 SHALL 取自 `--base` 到 HEAD。
- 主分支自分岔點以來沒有改過該檔時 SHALL NOT 判為 `sameEdit`：內容的差異只可能來自這個變更自己，加減的行相同也代表它們換了位置。
- 只比較加入與刪除的行與它們的順序；行號、上下文與行尾的 CR SHALL NOT 影響結果。
- 使用者的 git 設定（差異演算法、外部差異工具、顏色）SHALL NOT 影響結果。
- 二進位檔的指紋不同時 SHALL NOT 判為 `sameEdit`。
- 檔已不在工作目錄時 SHALL NOT 判為 `sameEdit`：沒有內容可以記下新的指紋。

核對 SHALL 也找出章沒涵蓋、合併後才多出來的檔：這個變更從 `--base` 到 HEAD 改過、從分岔點到 `--stamped` 沒改過，而該站的章與未結工單都沒有的檔。這些檔 SHALL 列入該站並判為 `changed`。規格資料夾裡的檔，以及 `speclink task done` 從不記錄的檔，SHALL NOT 列入。

核對 SHALL NOT 寫入任何檔案，也 SHALL NOT 改動 git 的狀態。

#### Scenario: 主分支改了同一個檔的其他行

- **WHEN** 變更在 `app.txt` 改第 5 行並蓋章，主分支改了同檔第 35 行，分支零衝突地 rebase 到主分支後執行 review carry
- **THEN** `app.txt` 判為 `sameEdit`

#### Scenario: 主分支只改了別的檔

- **WHEN** 主分支改的檔都不在章的範圍內，分支 rebase 後執行 review carry
- **THEN** 每個檔都判為 `unchanged`

#### Scenario: 解衝突時改動了本變更的內容

- **WHEN** 解衝突後，這個變更在 `app.txt` 加入的一行被改寫，而兩站都沒有未結工單
- **THEN** `app.txt` 判為 `changed`

#### Scenario: 主分支已經有相同的修改

- **WHEN** 主分支先一步加入了和這個變更相同的一行，rebase 後這一行不再是本變更的差異
- **THEN** 該檔判為 `changed`

#### Scenario: 行尾不同不影響判定

- **WHEN** 蓋章時與合併後的差異只有行尾是 LF 或 CRLF 的不同
- **THEN** 該檔判為 `sameEdit`

#### Scenario: 自己加的行換了位置

- **WHEN** 主分支沒有改過 `app.txt`，這個變更蓋章後把自己加的 `write();` 從 `unlock();` 之前移到之後並提交，再執行 review carry
- **THEN** `app.txt` 判為 `changed`

#### Scenario: 主分支把檔搬走

- **WHEN** 變更改過 `src/c.rs`，主分支把它改名為 `src/moved.rs`，rebase 零衝突地把修改套進 `src/moved.rs`
- **THEN** `src/c.rs` 與 `src/moved.rs` 都判為 `changed`；兩個檔都在該站未結工單的 Scope 裡之後，都判為 `rechecked`

#### Scenario: 合併時多改了章沒涵蓋的檔

- **WHEN** 章不含 `src/y.rs`，變更蓋章時也沒改過它，合併時為了配合主分支的修改而改了它並提交
- **THEN** 每個有章的站都列出 `src/y.rs`，判為 `changed`

#### Scenario: 從不記錄的檔不列入

- **WHEN** 合併後多出來的檔只有 `.claude/skills/demo/SKILL.md` 與規格資料夾裡的檔
- **THEN** 核對的結果不含它們

##### Example: 四種判定

| 主分支對該檔的修改 | 合併後本變更的加減行 | 未結工單含該檔 | status |
| --- | --- | --- | --- |
| 無 | 相同 | 否 | `unchanged` |
| 改了別行 | 相同 | 否 | `sameEdit` |
| 改了同一處，解衝突後保留兩邊 | 相同 | 是 | `rechecked` |
| 改了同一處，解衝突後改寫 | 不同 | 是 | `rechecked` |
| 改了同一處，解衝突後改寫 | 不同 | 否 | `changed` |
| 無 | 相同，但換了位置 | 否 | `changed` |

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: review carry 的指令契約

`speclink review carry <change> --base <rev> --stamped <rev> [--json]` SHALL 由審查與驗證兩站共用，不讀 stdin，在本機專案與連到遠端的 checkout 都可以執行；兩者都需要 git checkout。

下列前置檢查任一不成立時，SHALL 以非零結束、stderr 說明原因、stdout 為空，且零寫入：

- 變更存在，而且至少一站有章；
- 兩個 rev 都解析得到 commit，且 `--base` 是目前 HEAD 的祖先；
- `--stamped` 上每個章內檔案的內容指紋等於章記下的指紋；
- 章與未結工單涵蓋的檔都已提交，工作目錄與 HEAD 相同；
- 寫碼任務全部完成，任務總數等於章記下的總數；
- 有章那一站的未結工單，末輪沒有必修 finding（標為 `(accepted)` 的也算有）。

前置檢查通過後的結果：

| 結果 | exit code | stdout | stderr | 寫入 |
| --- | --- | --- | --- | --- |
| 每個檔都是 `unchanged` 且沒有未結工單 | 0 | 一行說明章仍然有效 | 空 | 無 |
| 沒有任何檔是 `changed` | 0 | 一行說明沿用了幾個檔 | 空 | 更新章、消耗工單 |
| 任一站有 `changed` 的檔 | 1 | 空 | 逐站列出要複查的檔與下一步 | 無 |

帶 `--json` 時，三種結果的 stdout SHALL 都是一個物件：

- `change`（字串）：變更名稱；
- `state`（字串）：依序為 `unchanged`、`carried`、`needsRecheck`；
- `stations`（陣列）：只含有章的站，每項有 `station`（`review` 或 `verify`）與 `files`；
- `files`（陣列）：該站的章與未結工單涵蓋的每個檔，加上合併後才多出來的檔，依路徑排序，每項有 `path`（以 `/` 分隔）與 `status`。

人眼輸出 SHALL 支援 `--no-color`；輸出文字 SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

在連到遠端的 checkout 執行時：

- 章與工單 SHALL 取自 Server，檔案內容與 commit SHALL 取自這個 checkout，判定、三種結果的輸出與 exit code SHALL 和本機相同；寫入落在 Server。
- 結果是 `unchanged` 或 `needsRecheck` 時 SHALL NOT 送出寫入請求。
- 讀取之後章或工單被別人改過時，Server SHALL 拒絕寫入，指令 SHALL 以 exit code 1 結束，stderr 請使用者重跑這個指令，零寫入（見「review carry 遇到同時的寫入」）。
- 送出寫入之後沒有收到 Server 的回答，或 Server 回報 5xx 時，SHALL 以 exit code 1 結束，stdout 為空；stderr SHALL 說明章可能已經沿用，並指出怎麼確認：Server 恢復後以 `--stamped HEAD` 執行同一個指令，結果是 `unchanged` 或 `carried` 就是已經沿用，被拒絕就以原本的 `--stamped` 重跑。
- Server 的握手沒有宣告支援沿用章時，SHALL 以 exit code 1 結束，stderr 說明這台 Server 不支援、合併後要重跑有章的關卡；SHALL NOT 讀取 git，也 SHALL NOT 送出讀取章或寫入章的請求。
- 讀取章之前就無法連線、登入失效，或沒有寫入權限時，SHALL 以非零結束，stderr 說明原因，stdout 為空，零寫入。

#### Scenario: 沿用成功

- **WHEN** 兩站都有章，`app.txt` 判為 `sameEdit`，其餘檔為 `unchanged`，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 0；stdout 的 `state` 是 `carried`，`stations` 有 review 與 verify 兩項，其中 `app.txt` 的 `status` 是 `sameEdit`；之後 `speclink archive demo` 不再因章失效被拒

#### Scenario: 需要複查時零寫入

- **WHEN** `app.txt` 判為 `changed`，不帶 `--json` 執行
- **THEN** exit code 是 1；stdout 為空；stderr 逐站列出 `app.txt`；`.meta.yaml` 位元級不變

#### Scenario: 列出章沒涵蓋的檔

- **WHEN** 兩站都有章，其餘檔都是 `unchanged`，合併時多改了章沒涵蓋的 `src/y.rs` 並提交，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 1；stdout 的 `state` 是 `needsRecheck`，兩站的 `files` 都有 `src/y.rs`，`status` 是 `changed`；`.meta.yaml` 位元級不變

#### Scenario: 沒有章時拒絕

- **WHEN** 變更的兩站都沒有章
- **THEN** 非零結束，stderr 說明沒有章可沿用，零寫入

#### Scenario: stamped 的內容與章不符

- **WHEN** `--stamped` 指向一個內容與章指紋不同的 commit
- **THEN** 非零結束，stderr 點名第一個不符的檔，零寫入

#### Scenario: 有未提交的修改時拒絕

- **WHEN** 章內的 `app.txt` 在工作目錄有未提交的修改
- **THEN** 非零結束，stderr 說明先提交該檔，零寫入

#### Scenario: 找不到變更或 rev

- **WHEN** 變更名稱不存在，或 `--base no-such-ref`
- **THEN** 非零結束，stderr 指出是哪一個，零寫入

#### Scenario: 遠端的沿用

- **WHEN** 在連到遠端的 checkout，兩站都有章，`app.txt` 判為 `sameEdit`，其餘檔為 `unchanged`，執行 `speclink review carry demo --base M --stamped S --json`
- **THEN** exit code 是 0；stdout 和本機專案在相同歷史下逐位元相同，`state` 是 `carried`；Server 上兩站的章記下 `app.txt` 目前的指紋與沿用時間；之後 `speclink archive demo` 不再因章失效被拒

#### Scenario: 遠端需要複查時不寫入

- **WHEN** 在連到遠端的 checkout，`app.txt` 判為 `changed`，不帶 `--json` 執行
- **THEN** exit code 是 1；stdout 為空；stderr 逐站列出 `app.txt`；Server 沒有收到寫入請求

#### Scenario: 遠端的章在途中被重蓋

- **WHEN** 指令讀了章之後，另一個人重新蓋了 review 章，指令接著送出寫入
- **THEN** exit code 是 1；stderr 請使用者重跑；Server 上的章是那個人蓋的內容

#### Scenario: Server 不支援沿用

- **WHEN** Server 的握手沒有宣告支援沿用章，執行 `speclink review carry demo --base M --stamped S`
- **THEN** exit code 是 1；stderr 說明這台 Server 不支援、合併後要重跑有章的關卡；Server 沒有收到讀取章或寫入章的請求

#### Scenario: 寫入沒有收到回答

- **WHEN** 在連到遠端的 checkout，指令送出寫入後連線中斷
- **THEN** exit code 是 1；stdout 為空；stderr 說明章可能已經沿用，並寫出以 `--stamped HEAD` 確認的做法。寫入其實已經完成時，照做的結果是 `unchanged`；沒有完成而章內有檔的內容改過時，指令拒絕，零寫入；沒有完成而章內的檔都沒變、只有章沒涵蓋的檔經過複查時，照做就完成沿用，結果是 `carried`


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: review carry 遇到同時的寫入

`speclink review carry` 更新章之前 SHALL 再讀一次變更的 metadata，以及有章那一站的工單。和前置檢查時讀到的不同時，SHALL 以非零結束、stdout 為空、stderr 說明變更在核對期間被寫入並要求重跑，且零寫入：這段期間別人寫入的章、欄位與工單輪次 SHALL 保留。

結果是 `unchanged` 或 `needsRecheck` 時本來就不寫入，SHALL NOT 因為同時的寫入而拒絕。

連到遠端的 checkout 不重讀 metadata，由 Server 在寫入時比對指令讀到的章與未結工單：

- 章或未結工單和讀到的不同時，SHALL 依上面的規則拒絕。
- 只有其他欄位在途中被改過時，SHALL 照常沿用，那次寫入 SHALL 保留：Server 在目前的內容上更新章，不會蓋掉它。
- 別的寫入和這一次落在 Server 的同一瞬間時，不論改了什麼，SHALL 依上面的規則拒絕。

#### Scenario: 核對期間落下另一站的章

- **WHEN** 變更 demo 只有審查章，review carry 讀完變更之後、寫入之前，另一個程序蓋了驗證章
- **THEN** 非零結束，stdout 為空，stderr 說明 demo 在核對期間被寫入並要求重跑；metadata 留有驗證章，審查章不變

#### Scenario: 核對期間多了一輪工單

- **WHEN** 審查站有章與未結的工單，review carry 讀完工單之後、寫入之前，另一個程序替工單加了一輪
- **THEN** 非零結束，零寫入；工單還在，而且有新加的那一輪

#### Scenario: 遠端的途中寫入沒有碰到章

- **WHEN** 在連到遠端的 checkout，review carry 讀完章之後、寫入之前，別人在 demo 設了自由欄位 `ticket`
- **THEN** exit code 是 0，章已沿用；demo 留有 `ticket`


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->