# worktree-merge-skill Specification

## Purpose

/speclink-worktree-merge 技能的內容：技能檔的生成，以及收尾流程的指示——確認主樹乾淨、在 worktree 內讓分支追上主分支並核對品質章、把分支以 fast-forward 併回主分支，成功後移除 worktree 並刪掉分支。本 capability 保證合併是使用者顯式觸發的一步；衝突由代理在 worktree 內解決並逐檔說明，只有兩邊對同一行為要求相反時才交給使用者決定；主分支在核對與測試通過前不變動。

## Requirements

### Requirement: worktree-merge 技能的生成

技能再生 SHALL 產出 worktree-merge 技能：claude 目標生成 .claude/skills/speclink-worktree-merge/SKILL.md，codex 目標生成對應產物。此技能 SHALL 為獨立完整模板（不組合其他技能本體）。

#### Scenario: claude 目標生成技能檔

- **WHEN** 於已初始化 claude 工具的 workspace 執行技能再生
- **THEN** .claude/skills/speclink-worktree-merge/SKILL.md 存在


<!-- @trace
source: worktree-parallel-apply
updated: 2026-08-04
-->

---
### Requirement: worktree-merge 技能的收尾流程指示

生成的技能內文 SHALL 指示執行代理依序收尾指定 change 的 worktree。開始前 SHALL 先看同一個 change 有沒有上一次沒做完的合併，有的話依「合併中途停下後的接續」接著做。

1. **preflight**：確認下列三項，任一不成立 SHALL 停止並說明缺什麼，SHALL NOT 代為 stash 或代為提交使用者的變更：
   - 主資料夾當前分支非 speclink/* 且非 detached；合併目標分支 SHALL 於合併前向使用者宣告，SHALL NOT 代為切換分支；
   - 主資料夾工作樹乾淨；
   - 該 change 的 worktree 分支已全數提交。唯一的例外：沒提交的檔只有上一次合併複查留下的工單，此時 SHALL 繼續，由「合併中途停下後的接續」放棄它們。
2. **記下起點**：記下主資料夾的 HEAD（合併前 HEAD）與 worktree 分支目前的 commit，並依「合併中途停下後的接續」保留後者。
3. **rebase**：於 worktree 內將分支 speclink/<change名> rebase 到合併目標分支。發生衝突時依「合併衝突由代理在 worktree 內解決」處理。
4. **核對章**：依「合併前核對章」處理；沒有章時略過。
5. **落地**：先依「合併中途停下後的接續」記下合併前 HEAD，再於主資料夾以 git merge --ff-only 合併該分支。fast-forward 被拒（合併目標於過程中前進）時 SHALL 以新的合併前 HEAD 從第 2 步重做一次；第二次仍被拒時 SHALL 停下並說明。SHALL NOT 退回一般 merge，SHALL NOT 留下合併節點。
6. **承接與清理**：合併成功後、移除 worktree 之前，SHALL 於主資料夾執行 `speclink review prepare <change> --base <合併前 HEAD> --from <worktree 路徑>`。該指令失敗時 SHALL 回報並停止，SHALL NOT 移除 worktree；成功後 SHALL 移除該 worktree 並刪除分支。
7. **交棒**：向使用者確認收尾完成，並依變更狀態交棒：
   - 章在合併後仍有效 → 下一步為主 checkout 封存；
   - 品質關卡尚未執行，或章沒有沿用 → 可直接於主 checkout 執行，基準已承接，SHALL NOT 稱之為降級路徑；
   - 尚有未勾 `[M]` 手動任務 → 完成手動任務後再封存；章沒有效時先於主 checkout 執行品質關卡。

第 5 步之前任何一步停下時，主資料夾 SHALL 與開始前相同。技能內文的前提敘述 SHALL NOT 宣稱所有步驟都不在 worktree 內執行。

#### Scenario: 內文含 preflight 停止指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「主樹不乾淨或分支未提交即停止說明」的指示，且明示不代 stash、不代提交

#### Scenario: 內文含合併目標分支確認指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「確認主資料夾當前分支」的指示（branch --show-current），且明示停在 speclink/* 或 detached、不代為切換分支

#### Scenario: 內文含 rebase-first 階梯指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「worktree 內先 rebase 合併目標分支」與「成功後主資料夾以 --ff-only 合併」的指示，且沒有退回一般 merge 的指示

#### Scenario: 內文含 fast-forward 被拒的出口

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「fast-forward 被拒時以新的合併前 HEAD 重做一次，第二次仍被拒即停下說明」的指示，且前提敘述未宣稱所有步驟都不在 worktree 內執行

#### Scenario: 守則清單含主分支只收核對過的結果

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 守則清單含「只以 fast-forward 落地」「核對與測試通過前不動主資料夾」「不強制移除仍有未提交內容的 worktree」三條

#### Scenario: 內文含清理與正典順序交棒指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「合併成功後移除 worktree 並刪除分支」的指示；交棒段依狀態分岔——品質關卡已完成者以主 checkout 封存為下一步、未執行者可直接於主 checkout 執行品質關卡（基準已承接）、有未勾手動任務者先跑品質關卡與手動任務再封存；內文不含「降級路徑」的說法

#### Scenario: 內文含合併後寫入基準指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「合併開始前記下主資料夾 HEAD」與「合併成功後、移除 worktree 前執行 `speclink review prepare <change> --base <合併前 HEAD> --from <worktree 路徑>`」的指示，並明示該指令失敗時停止、不移除 worktree


<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: 合併後回報落地

worktree-merge 技能 SHALL 在變更分支合併進主分支成功之後，指示執行 speclink change landed <change-name> --branch speclink/<change-name> 回報落地（commit 為合併後主分支的 HEAD）。技能 SHALL 指示先以 git 取得合併後主分支的 HEAD，並以 --commit 明確帶上：技能的動詞可能在沒有 checkout 的宿主那一端執行，那裡讀不到 HEAD。合併失敗或中止時 SHALL NOT 回報。回報被拒絕時，技能 SHALL 指示把訊息告訴使用者並繼續收尾，SHALL NOT 還原合併。規格資料夾在 checkout 裡時，回報會寫進這個變更的資料檔；技能 SHALL 指出主 checkout 從這一步起多了這一個改動的檔、不代為提交，並在交棒時點名它。

#### Scenario: 合併成功後回報

- **WHEN** 檢視產生的 worktree-merge 技能中合併成功之後的步驟
- **THEN** 有一步執行 speclink change landed，帶 --branch speclink/<change-name>，並以 --commit 帶上合併後主分支的 HEAD

#### Scenario: 合併失敗不回報

- **WHEN** 檢視合併發生衝突而中止的分支
- **THEN** 該分支沒有回報落地的步驟

#### Scenario: 回報被拒絕時繼續收尾

- **WHEN** 檢視回報那一步的失敗處理
- **THEN** 它指示告訴使用者並繼續，沒有指示還原合併

#### Scenario: 本機專案指出資料檔的改動

- **WHEN** 分別檢視為「規格資料夾在 checkout 裡」與「不在 checkout 裡」產生的 worktree-merge 技能
- **THEN** 前者寫明主 checkout 多了一個改動的資料檔、不代為提交；後者沒有這段說明

<!-- @trace
source: station-status-and-landing
updated: 2026-11-13T09:30:51+08:00
-->

---
### Requirement: 合併衝突由代理在 worktree 內解決

rebase 發生衝突時，技能 SHALL 指示代理在 worktree 內解決，完成後才繼續；SHALL NOT 在主資料夾解衝突。

解決的規則：

1. SHALL 先看兩邊的目的：這個變更的提案與規格，以及合併目標分支上改過該檔的 commit。
2. 兩邊的修改能並存時 SHALL 全部保留。
3. 由指令產生的檔 SHALL 以專案的指令重新產生，SHALL NOT 手動拼接。
4. 衝突標記清空後 SHALL 檢查 git 不會回報的四類問題：一邊改名或刪除而另一邊仍在使用的名稱、改過的函式參數、重複的定義、兩邊都往上加的版號。
5. 沒有衝突的檔也要跟著改時，SHALL 等最後一個 commit 重放完才改，SHALL NOT 併進解衝突的 commit。
6. SHALL 執行建置與受影響的測試，測試的選法與兩站的驗證門相同。
7. SHALL 逐檔向使用者說明兩邊各要什麼、怎麼解的。

繼續 rebase 的指令 SHALL NOT 開啟編輯器，使用者以環境變數設定了 git 的編輯器時也一樣。

只有兩邊對同一個行為的要求互相矛盾、無法並存時，SHALL 停下詢問使用者，並列出兩邊的要求與建議的做法。使用者選擇不繼續時，SHALL 以 git rebase --abort 復原分支。

建置或測試修不好時，SHALL 停下並說明失敗的指令與檔案，SHALL NOT 合併進主分支，並告知 rebase 前的 commit。

#### Scenario: 兩邊都在清單加了一項

- **WHEN** 變更與主分支都在 `src/routes.rs` 的同一處各加了一條匯入
- **THEN** 代理保留兩條、跑建置與受影響的測試，通過後說明該檔的解法並繼續，沒有詢問使用者

#### Scenario: 沒有衝突的檔也要跟著改

- **WHEN** 變更改了函式的參數，主分支新增的 `src/y.rs` 還用舊的參數，`src/y.rs` 沒有衝突
- **THEN** 代理在最後一個 commit 重放完之後才改 `src/y.rs`，並把它放進複查清單

#### Scenario: 兩邊的要求矛盾

- **WHEN** 變更把逾時改成 30 秒，主分支把同一個值改成 5 秒
- **THEN** 代理停下，列出兩邊的要求與建議的做法，等使用者回答；主資料夾沒有任何改動

#### Scenario: 使用者選擇不繼續

- **WHEN** 代理因矛盾停下詢問，使用者選擇不合併
- **THEN** 代理執行 git rebase --abort，worktree 分支回到 rebase 前的 commit

#### Scenario: 測試修不好

- **WHEN** 衝突解完後受影響的測試持續失敗
- **THEN** 技能停下，回報失敗的指令、相關的檔與 rebase 前的 commit；主分支的 HEAD 不變

#### Scenario: 產生檔衝突

- **WHEN** 衝突的檔是由專案指令產生的快照
- **THEN** 代理以該指令重新產生，沒有手動編輯快照內容

<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: 合併前核對章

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


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: 合併中途停下後的接續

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


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->