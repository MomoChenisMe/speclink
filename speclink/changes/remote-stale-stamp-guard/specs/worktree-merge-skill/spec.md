## MODIFIED Requirements

### Requirement: 合併前核對章

<!-- BEFORE: 原本只有規格在 checkout 的專案核對章，遠端專案跳過並說明封存不比對內容；現在兩種專案都核對。 -->

變更至少有一站的章時，技能 SHALL 在合併進主分支之前核對章。規格資料夾在不在這個 checkout 都一樣。

核對的步驟：

1. 沒有衝突、但合併目標分支也改過這個變更改過的檔時，SHALL 先在 worktree 內執行建置與受影響的測試；這次已經跑過就不重跑。
2. 複查清單 SHALL 由下列的檔組成：有衝突的檔、為了讓測試通過而改的檔、rebase 後這個變更多改到而蓋章時沒改過的檔，以及兩邊都改過而已不在工作目錄的檔。規格資料夾裡的檔與 `speclink task done` 從不記錄的檔 SHALL NOT 進清單。清單不為空時，SHALL 先提交 worktree 內的修正；清單中還在工作目錄、完成紀錄卻沒有的檔，SHALL 先補進完成紀錄並提交，因為兩站只看得到紀錄裡的檔。然後以合併複查呼叫品質關卡：兩站都有章時呼叫 quality 技能，只有一站有章時呼叫該站的技能。合併複查是本技能流程的一步，不是交棒。
3. SHALL 於 worktree 內執行 `speclink review carry <change> --base <合併前 HEAD> --stamped <rebase 前的 commit> --json`。
4. 結果為 `needsRecheck` 時，SHALL 把 `changed` 的檔加入清單，回到第 2 步。
5. 結果為 `carried` 時，SHALL 於 worktree 分支提交章的異動，訊息規則與 commit 技能相同；之後才合併。

出口：

- 指令以有未提交的檔為由拒絕時，SHALL 提交後重跑。
- 指令以其他理由拒絕時，SHALL 原文回報、把章當成無效並繼續合併，交棒時建議於主 checkout 執行品質關卡。
- 合併複查仍有必修項而使用者選擇停下時，SHALL 逐條列出未修的必修項、以 discard 放棄這次複查的工單，然後停下，SHALL NOT 合併。章不受影響。

規格資料夾不在這個 checkout 的渲染 SHALL 含上述每一個步驟與出口，有兩處不同。

第一，章、工單與完成紀錄存在 Server，worktree 裡沒有它們的檔案，所以 SHALL NOT 指示提交章的異動、完成紀錄或工單的刪除；worktree 內對程式碼的修正照常提交。

第二，指令的回答來自 Server，所以多下列規則：

- 複查清單不為空時，呼叫複查之前 SHALL 先以 `speclink review carry <change> --base HEAD --stamped HEAD --json` 問 Server 支不支援沿用章；這兩個 commit 讓指令不會寫入。Server 不支援時 SHALL 略過複查，依「以其他理由拒絕」的出口處理。這一次詢問沒有得到 Server 的回答時，SHALL 重跑一次；仍沒有回答時 SHALL 停下，SHALL NOT 複查、刪除參照或合併。
- 指令說核對期間有別的寫入並要求重跑時，SHALL 再讀一次兩站的狀態。有這次沒有記錄過的工單時，SHALL 放棄這次複查自己的工單、刪除 `refs/speclink/recheck/<change名>`、指出那一站並停下，SHALL NOT 放棄那張工單：記號留著，下一次執行會把它當成中斷的複查而放棄。沒有時 SHALL 重跑一次指令。第二次仍要求重跑時，依「以其他理由拒絕」的出口處理。
- Server 沒有回答時，SHALL 重跑一次指令；訊息說章可能已經沿用時，那一次 SHALL 以 `--stamped HEAD` 執行，結果是 `unchanged` 或 `carried` 都當成已經沿用，被拒絕則以原本的 commit 重跑。仍沒有回答時 SHALL 停下，SHALL NOT 放棄工單、刪除參照或合併，並 SHALL 請使用者在 Server 恢復後重新執行本技能。
- SHALL 在複查的每一張工單都放棄成功之後，才刪除 `refs/speclink/recheck/<change名>`。放棄失敗時 SHALL 保留它、原文回報並停下：少了它，一般的檢查會把那張工單當成自己的。

#### Scenario: 沒有衝突、主分支沒碰章內的檔

- **WHEN** 兩站都有章，主分支只改過這個變更沒碰的檔
- **THEN** 技能不跑測試、不複查，review carry 回報 `unchanged`，直接以 fast-forward 合併

#### Scenario: 沒有衝突、兩邊改同一個檔

- **WHEN** 兩站都有章，主分支改了 `app.txt` 的其他行，rebase 沒有衝突
- **THEN** 技能先跑建置與受影響的測試，通過後 review carry 回報 `carried`，提交章的異動再合併；沒有任何複查

#### Scenario: 有衝突的檔一律複查

- **WHEN** 兩站都有章，`app.txt` 發生衝突並已解決，其他檔沒有衝突
- **THEN** 技能只對 `app.txt` 做一輪合併複查，通過後執行 review carry，章沿用並合併

#### Scenario: 主分支把檔搬走

- **WHEN** 兩站都有章，主分支把章內的 `src/c.rs` 改名為 `src/moved.rs`，rebase 沒有衝突
- **THEN** 技能把 `src/moved.rs` 補進完成紀錄，對 `src/c.rs` 與 `src/moved.rs` 做合併複查；章沿用後涵蓋 `src/moved.rs`

#### Scenario: 複查有必修項而使用者停下

- **WHEN** 合併複查在 `app.txt` 找到一筆必修項，使用者選擇停下
- **THEN** 技能列出該必修項、放棄這次複查的工單並停下；主分支的 HEAD 不變，worktree 與原本的章保留

#### Scenario: 合併前章就已失效

- **WHEN** 蓋章之後 worktree 內又改過章內的檔並已提交
- **THEN** review carry 拒絕，技能原文回報並繼續合併，交棒建議於主 checkout 執行品質關卡

#### Scenario: 規格不在這個 checkout

- **WHEN** 檢視為連到遠端的專案產生的 worktree-merge 技能
- **THEN** 內文含 `speclink review carry`、複查清單與三種結果的處理；不含提交章、完成紀錄或工單的指示，也不含「封存不比對檔案內容」的說法

#### Scenario: 遠端專案兩邊改同一個檔

- **WHEN** 規格在 Server，兩站都有章，主分支改了 `app.txt` 的其他行，rebase 沒有衝突
- **THEN** 技能先跑建置與受影響的測試，通過後 review carry 回報 `carried`，直接以 fast-forward 合併；沒有任何複查，worktree 分支沒有多一個提交章的 commit

#### Scenario: Server 不支援沿用章

- **WHEN** 規格在不支援沿用章的 Server，兩站都有章，`app.txt` 發生衝突並已解決
- **THEN** 技能在呼叫複查之前就得知 Server 不支援，原文回報訊息、沒有任何複查；它把章當成無效並繼續合併，交棒建議於主 checkout 執行品質關卡

#### Scenario: 沿用的寫入沒有收到回答

- **WHEN** 規格在 Server，`app.txt` 複查通過，review carry 送出寫入後連線中斷；章其實已經沿用，Server 隨後恢復
- **THEN** 技能以 `--stamped HEAD` 再執行一次，得到 `unchanged`，刪除複查的記號並合併；沒有要求重跑兩站

#### Scenario: 核對期間別人開了工單

- **WHEN** 規格在 Server，只有 review 站有章並複查通過；沿用的寫入被別的寫入擋下，重讀後 verify 站多了一張工單
- **THEN** 技能放棄這次複查的 review 工單、刪除複查的記號、指出 verify 站並停下，沒有合併；verify 站的工單還在。重新執行時，技能依「一般檢查的工單」停下，仍不放棄它

#### Scenario: Server 一直沒有回答

- **WHEN** 規格在 Server，`app.txt` 複查通過，執行 review carry 時 Server 連不上，重跑一次仍連不上
- **THEN** 技能停下；工單與本機的參照都還在，主分支的 HEAD 不變；技能請使用者在 Server 恢復後重新執行

### Requirement: 合併中途停下後的接續

<!-- BEFORE: 加上遠端專案怎麼處理未結工單：看不出底下有沒有章，所以一律停下。 -->

技能 SHALL 讓中途停下的合併可以重新執行同一個技能接著做，且不漏掉該複查的檔。

- rebase 之前，SHALL 把 worktree 分支目前的 commit 記在本機的 git 參照 `refs/speclink/pre-merge/<change名>`。參照已存在時 SHALL NOT 覆寫：它代表上一次的合併沒有做完。
- 參照已存在時，SHALL 以它記下的 commit 作為 `--stamped`；複查清單 SHALL 改為兩邊自分岔點以來都改過的所有檔，因為上一次有哪些衝突已無從得知。
- 參照已存在時，rebase 完成後 SHALL 一律執行建置與受影響的測試，不論有沒有章、有沒有衝突：上一次有沒有通過已無從得知。規格資料夾不在這個 checkout 的渲染也 SHALL 含這一條。
- 上一次停在 rebase 途中時，worktree 沒有目前分支：技能 SHALL 從 git 記下的 rebase 狀態認出它，SHALL NOT 回報找不到 worktree；SHALL 先照「合併衝突由代理在 worktree 內解決」把這次 rebase 做完，再從 preflight 開始。參照不存在時，這個 rebase 不是本技能開始的，SHALL 停下請使用者先完成或放棄它。
- 呼叫合併複查之前，SHALL 建立本機的 git 參照 `refs/speclink/recheck/<change名>`；複查的工單被沿用消耗或被放棄之後 SHALL 刪除它。
- 有章的站有未結工單時，SHALL 以 `refs/speclink/recheck/<change名>` 判斷它的來源。參照存在：那是上一次複查中斷留下的，SHALL 先放棄該工單，再從頭複查。參照不存在：那是一般檢查的工單，SHALL NOT 放棄它，SHALL 停下請使用者先完成或放棄該站。
- 規格資料夾不在這個 checkout 時，看不出未結工單底下有沒有章：上一條 SHALL 對每一張未結工單適用，不分那一站有沒有章。
- 每次嘗試 fast-forward 之前，SHALL 把合併前 HEAD 記在本機的 git 參照 `refs/speclink/merge-onto/<change名>`；fast-forward 被拒時 SHALL 刪除它。
- 開始時 `refs/speclink/merge-onto/<change名>` 存在、而且主資料夾的 HEAD 已含這個分支的 commit 時，代表上一次已經落地：SHALL 以它記下的 commit 當合併前 HEAD，只做還沒做完的承接與清理，SHALL NOT 重新 rebase、核對或複查。這個判斷 SHALL 在 preflight 之前做，因為落地紀錄會讓主資料夾有一個未提交的檔。
- 開始時 `refs/speclink/merge-onto/<change名>` 存在、而主資料夾的 HEAD 不含這個分支的 commit 時，SHALL 比較它記下的 commit 與分支和主資料夾 HEAD 的共同祖先。兩者相同：上一次沒有落地，SHALL 刪除它再繼續。兩者不同：分支落地之後又有新的 commit，SHALL 照常再合併一次；這時 SHALL NOT 覆寫這個參照，fast-forward 被拒時也 SHALL NOT 刪除它，並 SHALL 以它記下的 commit 承接品質關卡的起點，否則起點之後只剩最後加上的那幾筆。
- 指令回報 `--stamped` 的內容與章不符時，代表章在上次停下之後重新蓋過：SHALL 改以本次 rebase 前的 commit 更新參照並重試一次。
- fast-forward 被拒而重做時，SHALL 以核對後的分支 commit 更新參照。
- worktree 移除後 SHALL 刪除上述每一個參照。
- 這些參照只存在本機，SHALL NOT 推送。

#### Scenario: 測試失敗後修好再重跑

- **WHEN** 上一次因測試失敗停下，使用者修好並提交後重新執行技能，rebase 沒有新的衝突
- **THEN** 技能先跑建置與受影響的測試，再以參照記下的 commit 核對；複查清單含兩邊都改過的所有檔與停下後才多改到的檔，而不是當成沒有衝突直接沿用

#### Scenario: 沒有章的變更重跑時也先測試

- **WHEN** 變更沒有任何章，上一次因測試失敗停下，使用者沒有修就重新執行技能
- **THEN** 技能再跑一次建置與受影響的測試，失敗就停下；主分支的 HEAD 不變

#### Scenario: 解衝突途中關掉對話

- **WHEN** rebase 停在 `app.txt` 的衝突時對話中斷，使用者重新執行技能
- **THEN** 技能認出這個 worktree，解完 `app.txt` 並把 rebase 做完，再從 preflight 開始；沒有回報找不到 worktree

#### Scenario: 落地後、清理前中斷

- **WHEN** fast-forward 成功後對話中斷，使用者重新執行技能
- **THEN** 技能以上次記下的合併前 HEAD 承接品質關卡的起點，再移除 worktree、分支與參照；沒有重新 rebase，也沒有複查

#### Scenario: 落地之後又在 worktree 提交

- **WHEN** fast-forward 成功後、清理之前，使用者在 worktree 又提交了一筆，再重新執行技能
- **THEN** 技能把新的一筆也併入主分支，品質關卡的起點仍是第一次落地前的主分支 commit

#### Scenario: 記下合併前 HEAD 之後、落地之前中斷

- **WHEN** 技能記下合併前 HEAD、還沒 fast-forward 時對話中斷，主分支又前進一個 commit，使用者重新執行技能
- **THEN** 技能刪除上次記下的 commit，品質關卡的起點是這一次的合併前 HEAD

#### Scenario: 一般檢查的工單不會被放棄

- **WHEN** 合併複查有必修項而使用者停下，之後使用者在 worktree 內執行 /speclink-quality，第一輪留下必修項，再重新執行合併技能
- **THEN** 技能停下請使用者先完成或放棄那一站，工單與其中的必修項都還在

#### Scenario: 遠端專案有未結工單而沒有記號

- **WHEN** 規格在 Server，verify 站有一張未結工單，`refs/speclink/recheck/<change名>` 不存在，執行合併技能
- **THEN** 技能停下請使用者先完成或放棄 verify 站，沒有 rebase，工單還在

#### Scenario: 複查中途關掉對話

- **WHEN** 合併複查寫入工單後對話中斷，使用者重新執行技能
- **THEN** 技能放棄那張工單，以兩邊都改過的所有檔重新複查

#### Scenario: 停下之後重新蓋過章

- **WHEN** 上一次停下後，使用者在 worktree 內重跑品質關卡並蓋了新的章，再重新執行技能
- **THEN** 第一次核對因內容不符被拒，技能更新參照後重試，以新的章核對

#### Scenario: 完成後清除參照

- **WHEN** 合併與清理都完成
- **THEN** `refs/speclink/pre-merge/<change名>`、`refs/speclink/merge-onto/<change名>` 與 `refs/speclink/recheck/<change名>` 都不存在
