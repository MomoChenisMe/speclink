## MODIFIED Requirements

### Requirement: worktree-merge 技能的收尾流程指示
<!-- BEFORE: rebase 衝突即 abort 並退回一般 merge，merge 再衝突即停下交回使用者；fast-forward 被拒也退回一般 merge；不核對章 -->

生成的技能內文 SHALL 指示執行代理依序收尾指定 change 的 worktree。

1. **preflight**：確認下列三項，任一不成立 SHALL 停止並說明缺什麼，SHALL NOT 代為 stash 或代為提交使用者的變更：
   - 主資料夾當前分支非 speclink/* 且非 detached；合併目標分支 SHALL 於合併前向使用者宣告，SHALL NOT 代為切換分支；
   - 主資料夾工作樹乾淨；
   - 該 change 的 worktree 分支已全數提交。
2. **記下起點**：記下主資料夾的 HEAD（合併前 HEAD）與 worktree 分支目前的 commit，並依「合併中途停下後的接續」保留後者。
3. **rebase**：於 worktree 內將分支 speclink/<change名> rebase 到合併目標分支。發生衝突時依「合併衝突由代理在 worktree 內解決」處理。
4. **核對章**：依「合併前核對章」處理；沒有章時略過。
5. **落地**：於主資料夾以 git merge --ff-only 合併該分支。fast-forward 被拒（合併目標於過程中前進）時 SHALL 以新的合併前 HEAD 從第 2 步重做一次；第二次仍被拒時 SHALL 停下並說明。SHALL NOT 退回一般 merge，SHALL NOT 留下合併節點。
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

<!-- REMOVED-SCENARIO: 守則清單含 rebase 紅線與落地方式標示 -->
<!-- REMOVED-SCENARIO: 內文含衝突即停指示 -->

## ADDED Requirements

### Requirement: 合併衝突由代理在 worktree 內解決

rebase 發生衝突時，技能 SHALL 指示代理在 worktree 內解決，完成後才繼續；SHALL NOT 在主資料夾解衝突。

解決的規則：

1. SHALL 先看兩邊的目的：這個變更的提案與規格，以及合併目標分支上改過該檔的 commit。
2. 兩邊的修改能並存時 SHALL 全部保留。
3. 由指令產生的檔 SHALL 以專案的指令重新產生，SHALL NOT 手動拼接。
4. 衝突標記清空後 SHALL 檢查 git 不會回報的四類問題：一邊改名或刪除而另一邊仍在使用的名稱、改過的函式參數、重複的定義、兩邊都往上加的版號。
5. SHALL 執行建置與受影響的測試，測試的選法與兩站的驗證門相同。
6. SHALL 逐檔向使用者說明兩邊各要什麼、怎麼解的。

只有兩邊對同一個行為的要求互相矛盾、無法並存時，SHALL 停下詢問使用者，並列出兩邊的要求與建議的做法。使用者選擇不繼續時，SHALL 以 git rebase --abort 復原分支。

建置或測試修不好時，SHALL 停下並說明失敗的指令與檔案，SHALL NOT 合併進主分支，並告知 rebase 前的 commit。

#### Scenario: 兩邊都在清單加了一項

- **WHEN** 變更與主分支都在 `src/routes.rs` 的同一處各加了一條匯入
- **THEN** 代理保留兩條、跑建置與受影響的測試，通過後說明該檔的解法並繼續，沒有詢問使用者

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

### Requirement: 合併前核對章

變更至少有一站的章、且規格資料夾在這個 checkout 裡時，技能 SHALL 在合併進主分支之前核對章。

核對的步驟：

1. 沒有衝突、但合併目標分支也改過這個變更改過的檔時，SHALL 先在 worktree 內執行建置與受影響的測試。
2. 複查清單 SHALL 由有衝突的檔、為了讓測試通過而改的檔組成。清單不為空時，SHALL 先提交 worktree 內的修正，再以合併複查呼叫品質關卡：兩站都有章時呼叫 quality 技能，只有一站有章時呼叫該站的技能。合併複查是本技能流程的一步，不是交棒。
3. SHALL 於 worktree 內執行 `speclink review carry <change> --base <合併前 HEAD> --stamped <rebase 前的 commit> --json`。
4. 結果為 `needsRecheck` 時，SHALL 把 `changed` 的檔加入清單，回到第 2 步。
5. 結果為 `carried` 時，SHALL 於 worktree 分支提交章的異動，訊息規則與 commit 技能相同；之後才合併。

出口：

- 指令以有未提交的檔為由拒絕時，SHALL 提交後重跑。
- 指令以其他理由拒絕時，SHALL 原文回報、把章當成無效並繼續合併，交棒時建議於主 checkout 執行品質關卡。
- 合併複查仍有必修項而使用者選擇停下時，SHALL 逐條列出未修的必修項、以 discard 放棄這次複查的工單，然後停下，SHALL NOT 合併。章不受影響。

規格資料夾不在這個 checkout 的渲染 SHALL NOT 含上述核對步驟，SHALL 說明原因；有衝突時，交棒 SHALL 建議對有衝突的檔重跑品質關卡。

#### Scenario: 沒有衝突、主分支沒碰章內的檔

- **WHEN** 兩站都有章，主分支只改過這個變更沒碰的檔
- **THEN** 技能不跑測試、不複查，review carry 回報 `unchanged`，直接以 fast-forward 合併

#### Scenario: 沒有衝突、兩邊改同一個檔

- **WHEN** 兩站都有章，主分支改了 `app.txt` 的其他行，rebase 沒有衝突
- **THEN** 技能先跑建置與受影響的測試，通過後 review carry 回報 `carried`，提交章的異動再合併；沒有任何複查

#### Scenario: 有衝突的檔一律複查

- **WHEN** 兩站都有章，`app.txt` 發生衝突並已解決，其他檔沒有衝突
- **THEN** 技能只對 `app.txt` 做一輪合併複查，通過後執行 review carry，章沿用並合併

#### Scenario: 複查有必修項而使用者停下

- **WHEN** 合併複查在 `app.txt` 找到一筆必修項，使用者選擇停下
- **THEN** 技能列出該必修項、放棄這次複查的工單並停下；主分支的 HEAD 不變，worktree 與原本的章保留

#### Scenario: 合併前章就已失效

- **WHEN** 蓋章之後 worktree 內又改過章內的檔並已提交
- **THEN** review carry 拒絕，技能原文回報並繼續合併，交棒建議於主 checkout 執行品質關卡

#### Scenario: 規格不在這個 checkout

- **WHEN** 檢視為連到遠端的專案產生的 worktree-merge 技能
- **THEN** 內文不含 review carry，含「有衝突時建議對有衝突的檔重跑品質關卡」的交棒

### Requirement: 合併中途停下後的接續

技能 SHALL 讓中途停下的合併可以重新執行同一個技能接著做，且不漏掉該複查的檔。

- rebase 之前，SHALL 把 worktree 分支目前的 commit 記在本機的 git 參照 `refs/speclink/pre-merge/<change名>`。參照已存在時 SHALL NOT 覆寫：它代表上一次的合併沒有做完。
- 參照已存在時，SHALL 以它記下的 commit 作為 `--stamped`；複查清單 SHALL 改為兩邊自分岔點以來都改過的所有檔，因為上一次有哪些衝突已無從得知。
- 參照已存在、而有章的站仍有未結工單時，那是上一次複查中斷留下的：SHALL 先放棄該工單，再從頭複查。參照不存在、而有章的站有未結工單時，SHALL 停下，請使用者先完成或放棄該站。
- 指令回報 `--stamped` 的內容與章不符時，代表章在上次停下之後重新蓋過：SHALL 改以本次 rebase 前的 commit 更新參照並重試一次。
- fast-forward 被拒而重做時，SHALL 以核對後的分支 commit 更新參照。
- worktree 移除後 SHALL 刪除參照。
- 參照只存在本機，SHALL NOT 推送。

#### Scenario: 測試失敗後修好再重跑

- **WHEN** 上一次因測試失敗停下，使用者修好並提交後重新執行技能，rebase 沒有新的衝突
- **THEN** 技能以參照記下的 commit 核對，複查清單含兩邊都改過的所有檔，而不是當成沒有衝突直接沿用

#### Scenario: 複查中途關掉對話

- **WHEN** 合併複查寫入工單後對話中斷，使用者重新執行技能
- **THEN** 技能放棄那張工單，以兩邊都改過的所有檔重新複查

#### Scenario: 停下之後重新蓋過章

- **WHEN** 上一次停下後，使用者在 worktree 內重跑品質關卡並蓋了新的章，再重新執行技能
- **THEN** 第一次核對因內容不符被拒，技能更新參照後重試，以新的章核對

#### Scenario: 完成後清除參照

- **WHEN** 合併與清理都完成
- **THEN** `refs/speclink/pre-merge/<change名>` 不存在
