---
topic: 我想要優化一下worktree中完成後，跑quality，然後worktree merge回主tree後，就變成蓋章失效的問題
slug: sdd-workflow-friction
status: promoted
created: 2026-12-23
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: quality-uninterrupted-loop, workflow-stage-chaining, stamp-survives-merge, skill-text-slimming
---

# Discussion: 我想要優化一下worktree中完成後，跑quality，然後worktree merge回主tree後，就變成蓋章失效的問題

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

起因：使用者在 worktree 內跑完品質關卡並蓋章，合併回主分支後章失效，必須重跑兩站。討論中追加兩項需求：品質關卡遇到需要 ingest 的修正時會停下、要使用者自己接著打三個指令；以及評估其他 SDD 工具（spec-kit、OpenSpec、Kiro、Spectra）的流程發展後，依使用者的實際用法提出 speclink 技能的優化提案。
前兩項目標可驗證，沒有經過提問磨利的階段，直接列假設；第三項先研究再列假設。
相關規格與變更：review-station、verify-station、quality-skill、review-skill、verify-skill、worktree-merge-skill、worktree-apply-skill、change-diff-scope、archive-merge；進行中的變更 skill-contradiction-fixes: worktree-apply-skill、move-remote-command-decisions（無 delta）。
Prior discussions: positioning-and-process-cost, quality-gate-speed, cross-station-staleness, quality-skill-pause-and-ui-polish

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-23)

**Focus**: 合併後章失效與品質關卡停在 ingest 這兩個斷點，各自的成因與改法
**Position**: 兩個斷點都改，使用者同意六條假設中的五條；第 1 條要補上「合併有衝突」的情況，另追加第三項需求（評估其他 SDD 工具後優化 discuss、propose、apply 等技能）。
- 決策地圖：A 合併後的章（A1 無衝突、A2 有衝突、A3 影響哪些變更）；B 品質關卡停在 ingest（B1 接著做、B2 單站是否相同）；C 其他技能的優化（C1 外部工具現況、C2 使用者的實際摩擦、C3 提案）；D 拆幾個變更與順序
- 成因 A（已重現）：章記整檔 SHA-256（crates/engine/speclink-core/src/quality/station.rs:1040、1061 `stale_reason`），封存守門逐檔比對（lifecycle/archive.rs:115 `guard_stale_stamps`）；拋棄式 repo 實測：主分支改別的檔→封存通過，主分支改同檔不同行（第 5 行對第 35 行）→零衝突 rebase＋fast-forward 後封存被拒
- 用量 A：10-17 之後兩個專案共 225 個蓋章變更，重蓋 3 個，沒有一個源自 worktree 合併；走 worktree 且蓋過章的 59 個裡 58 個是先合併（landed_at）才蓋章——頻率低是因為使用者繞開了 worktree 內蓋章
- 成因 B：station-shared.md「Verification gate」第三種情況規定以 scope changed 結束並建議 /speclink:ingest，quality.md 第 5 步沿用；102 個跑過品質關卡的對話約 37 個停在這裡，使用者幾乎都回「照你的建議依序做」，之後 ingest → apply → quality 接續都成功
- 使用者同意：無衝突且本變更內容原封不動時沿用章並註明；兩邊改到同檔時先跑相關測試、通過才沿用；只處理正在合併的這個變更；「全修」後自動接著 ingest、apply、複查，停頓時先列出會新增的任務與會改的規格；單站 review／verify 相同；拆成兩個變更、先做 B，兩者都等 skill-contradiction-fixes 封存
- 與 quality-gate-speed 的否決不衝突：當時否決的是「迴圈內一律走完整 ingest」（太重、未完成任務卡住守門），這次只在真的要加任務或改 Requirement 意圖時才走，且任務在下一輪之前做完
- 重開 positioning-and-process-cost 延後的「章失效引擎改動」：當時依據是重蓋低於 10%，現在知道比例低來自迴避，成本轉成 worktree 內不能做完品質關卡
**Ruled out**: 維持現狀只靠「先 rebase 再跑關卡」的提醒——跑關卡期間主分支再動就失效，且使用者實際上選擇不在 worktree 蓋章
**Open**: A2 合併有衝突時怎麼避免整套重跑；C1 其他 SDD 工具的流程現況；C2 使用者在 discuss、propose、apply 的實際摩擦；C3 優化提案與 D 的變更數量

### Round 2 — assumptions (2026-12-23)

**Focus**: 其他 SDD 工具近半年往哪裡走、使用者在各技能的實際停頓，以及據此的優化假設
**Position**: 主軸定為「一次授權，做到下一個真正需要使用者決定的地方」；A2 改為衝突由代理解、只複查有衝突的檔。以下為提出的假設，等使用者確認。
- 使用者修正 A：合併有衝突時也不能整套重跑，這是最花時間的情況；其餘五條同意
- C1 外部現況（一手資料，2026-12-23 讀取）：Kiro Quick Spec 把提問集中在前、三份文件一次產出不設核准關卡，Kiro reviewer（2026-12-01 預覽）有 Fix until clean 模式；spec-kit 以 implement 與 converge 來回，converge 把缺口附加成新任務；OpenSpec 2.2.0 加 `/openspec` 路由可連續跑多個技能、2.4.2 把 Explore 從 3,300 字減到 1,400 字；Spectra 3.0.0 精簡並分段載入技能、不再重複確認已授權的事、移除自管 worktree，3.1.1 加 `spectra commit` 與 `/spectra-map`
- C2 使用者實況（兩個專案約一個月的本機對話）：quality 131 次執行、401 題回答裡全修類 121、蓋章類 91、挑選或停止類 17，其餘多為個別修法；101 個有作答的對話有 86 個從未挑選或停止；291 次等待中位 2.8 分、22 次超過 30 分
- C2 續：commit 102 題與 archive 27 題全部選第一個選項；使用者 17 次直接打 archive+commit；discuss 41 次有 36 次接著 propose；propose 期間約 50 則訊息提到提交
- C2 合併：worktree-merge 57 次執行約 9 次因衝突停下，使用者每次都要代理解；衝突多為 1～3 個檔、常是匯入清單兩邊各加一行；代理解完會再找 git 不報但合併後會壞的地方並跑測試
- A2 假設：在 worktree 內解衝突、跑測試、說明解法，兩邊意圖真的矛盾才問；之後兩站只對有衝突的檔做一輪複查，通過就沿用章（現行 worktree-merge-skill 規定不代解，屬有意偏離）
- C3 假設：quality 停頓處新增「修到乾淨」選項；乾淨輪提供「蓋章＋封存＋提交」一次做完；discuss 結論後可直接接 propose、propose 結束時一併提交文件；精簡最長的技能（discuss 8,047 字、apply-with-worktree 6,990、propose 6,265、review 5,964、verify 5,341，含共用段落）
- D 假設：四個變更依序做——quality 接續與修到乾淨、收尾與階段銜接、合併沿用章與解衝突、技能精簡；都會改技能檔，不平行
**Ruled out**: 單一入口的路由技能——使用者固定打完整技能名或按面板按鈕，用不到；單一變更內的任務平行——使用者已用 worktree 平行跑多個變更；決策地圖（Spectra 的 map）——討論記錄的多輪與分刀已涵蓋
**Open**: A2 與 C3 各條是否成立；「修到乾淨」與「每輪都停」（quality-skill-pause-and-ui-polish）的取捨；D 的四刀範圍與順序

### Round 3 — interview (2026-12-23)

**Focus**: 任務平行與決策地圖能不能加快 apply；討論與提案的銜接時機
**Position**: 決策地圖不影響 apply 速度；任務平行可能有幫助但現有紀錄證明不了，建議這一批不做、先試再決定。銜接改為「全部定案後」才提供。
- 使用者修正 C3 第 5 點：討論通常全數定案才開始提案，所以只有 Open 清空、結論寫好後才提供開提案的選項；有多刀時一次依序開完，全部寫完後再問一次要不要提交（先前對話也常見「開始依序 propose」）
- 決策地圖是把一次談不完的主題拆成多張決策單，屬規劃階段；apply 104 次執行裡有 15 次之後接 ingest，是它唯一可能間接省到的部分
- apply 時間分布（151 次、完成 2 個以上任務的執行）：實際工作時間中位 23 分；模型思考與撰寫 53%、前景測試與建置 21%、等背景工作 20%（背景指令約半數是測試或建置）、其他指令 6%
- 任務平行只能縮短模型那 53%；測試與建置搶同一台機器，同一工作目錄裡別的代理寫到一半會讓建置失敗，tdd 開啟時每個任務都要跑測試，衝突更多
- 平行空間無法從紀錄估計：任務多半不寫會改哪些檔，改檔又多半經由指令而非編輯工具，138 次執行只有 29% 的任務步驟留下改檔紀錄；兩種假設算出的可省時間從 0% 到 65%，不足以下結論
- 既有決定：task-marker-ui-and-parallel-removal（2026-08-10）移除了沒人用的 `[P]` 標記，當時明言啟用需要先設計執行機制，屬獨立大案
- 相較之下 quality 每次中位 39 分，長於 apply 的 25 分，且有 22 次停下來等超過 30 分，本批四刀的收益較確定
**Ruled out**: 這一批就加入任務平行——收益無法證明，且會動到任務格式、propose 與 apply 三處；決策地圖——不加快 apply，使用者又習慣一次談到全數定案
**Open**: 使用者是否同意任務平行延後並以試做決定；其餘各條與四刀順序的最後確認

### Round 4 — interview (2026-12-23)

**Focus**: 任務平行、決策地圖的最後裁定，以及精簡技能的安全界線
**Position**: 任務平行與決策地圖都不做，其餘定案；精簡技能以「規則一條都不能少」為前提。
- 使用者裁定：任務平行不做，已經有 worktree 可以平行跑多個變更
- 決策地圖的來源：取自 Spectra 3.1.1（2026-12-18）的 `/spectra-map`；做法與 Matt Pocock 的 `/wayfinder` 技能高度相似（一張地圖、多張決策單、一次對話處理一張），後者較早出現；Spectra 的 README 與發布說明沒有註明出處，屬推測
- 使用者要求：精簡不得讓既有的步驟、流程、規則、規範跑掉
- 精簡的做法：改寫前逐份列出每條步驟、規則、守門與提問，改寫後逐條對到新位置；只刪重複的陳述、多餘的例子與解釋；對不上或有疑慮的一律保留原文；要刪規則必須先問使用者
- 可用的既有防線：skill-authoring 規格的寫法規範（判斷標準原文不濃縮）、機械守門測試、19 個技能的評測套件（integrations/claude-code/skill-evals，新舊版逐題比分）
**Ruled out**: 為精簡設定字數目標——會逼人刪規則湊數；任務平行——worktree 已提供變更層的平行；決策地圖——使用者習慣一次談到全數定案
**Open**: none

## Conclusion

**Decision**: 以四個依序進行的變更減少流程裡的停頓與重跑，主軸是「一次授權，做到下一個真正需要使用者決定的地方」。
- 順序：cut 1 → cut 2 → cut 3 → cut 4，不平行（四刀都改技能檔與 golden）；全部等進行中的變更 `skill-contradiction-fixes` 封存後才動工
- **cut 1 `quality-uninterrupted-loop`**: 品質關卡遇到要補任務或改規格的修正時不再中斷，並新增「修到乾淨」選項
  - 停頓處先列出每個會動到文件的發現會新增哪些任務、改哪些規格；使用者選「全修」或挑選含這些發現時，即為執行 ingest 的授權
  - 選定後同一次執行內依序完成：更新變更文件、做完新增的寫碼任務、通過驗證門、進下一輪複查，然後照舊停下
  - 單獨執行 /speclink-review 或 /speclink-verify 時採同一規則（共用的驗證門段落只改一處）
  - 仍會中途停下的情況：要使用者選方向、需要手動任務（`[M]`）、ingest 或 schema 切換被拒
  - 新選項「修到乾淨」：自動重複修正與複查，直到兩站都沒有必修項；要選方向、必修項沒有減少、或有最高嚴重度的發現不修時停下；乾淨後仍停一次，由使用者決定收尾
  - 原本每輪停下的做法保留，「修到乾淨」只是其中一個選項
- **cut 2 `workflow-stage-chaining`**: 收尾與階段銜接各以一個選項做完
  - 乾淨輪的收尾選項新增「蓋章＋封存＋提交」：提交清單與訊息直接列在題目裡，選了就不再分別確認；原有的只蓋章與先提交等 CI 的提醒保留
  - 不自動推送；尚有未勾的手動任務時只提供蓋章；在 worktree 內時為「蓋章＋提交」，封存留到合併之後
  - 討論全部定案（最後一輪的 Open 清空、結論已寫）後才提供「開提案」選項；有多刀時依序開完全部提案
  - 提案全部寫完後只問一次要不要提交文件，不逐案詢問
- **cut 3 `stamp-survives-merge`**: worktree 內蓋的章在合併後能沿用，有衝突時只複查有衝突的檔
  - 沒有衝突、主分支也沒改到範圍內的檔：章照舊有效
  - 沒有衝突、但兩邊改到同一個檔：確認本變更加入與刪除的內容合併前後相同，跑相關測試通過後沿用章，並在章裡註明是合併沿用
  - 有衝突：代理在 worktree 內解衝突、跑測試、檢查 git 不會報但合併後會壞的地方，再說明解法；兩邊意圖真的矛盾才問使用者
  - 解完後審查與驗證兩站只對有衝突的檔各做一輪複查，通過就沿用章；有必修項則修完再複查同一範圍
  - 測試失敗或本變更的內容被改動時不沿用，當場說明是哪些檔、要重跑什麼
  - 只處理正在合併的這個變更
  - 介面深度檢查：核對與更新章的責任放在 speclink-host（唯一同時看得到 git 與變更資料的一層），由 speclink-core 寫入；路徑上只有一個轉接；藏在介面後面的是合併前後內容比對與指紋更新；刪掉它，技能就得手改變更資料裡的章
- **cut 4 `skill-text-slimming`**: 精簡最長的技能，既有步驟、流程、規則、規範一條都不能少
  - 對象：discuss、apply-with-worktree（含 apply 本體）、propose、review、verify
  - 改寫前逐份列出每條步驟、規則、守門與提問；改寫後逐條對到新位置，清單隨變更留存
  - 只刪重複的陳述、多餘的例子與解釋；對不上或有疑慮的保留原文；要刪或改任何一條規則，先問使用者
  - 不設字數目標
  - 新舊版各跑技能評測套件，任何一題退步就還原該段；一次改一個技能，方便定位問題
**Rationale**: 近一個月的紀錄顯示，停頓處的回答高度一致（提交與封存的 129 題全選第一項；101 個有作答的品質關卡對話有 86 個從未挑選或停止），37 個左右的對話停在 ingest 後使用者只回「照建議做」，約 9 次合併衝突也都交給代理解；把這些已知答案變成一次授權，省下的是等待而不是檢查。取捨在 cut 3：只複查衝突檔可能漏掉整套重跑才看得到的問題，使用者接受以此換取 worktree 內就能完成品質關卡。
**Rejected alternatives**:
- 維持現狀只靠「先 rebase 再跑關卡」的提醒 — 跑關卡期間主分支再動就失效，實際上走 worktree 的 59 個蓋章變更有 58 個改成先合併才蓋章
- 合併有衝突時整套重跑兩站 — 使用者指出這是最花時間的情況
- 取消每輪停頓 — quality-skill-pause-and-ui-polish 已裁定使用者要能握住每輪，改以選項提供
- 任務平行 — 已有 worktree 的變更層平行；現有紀錄估出的可省時間從 0% 到 65%，無法證明收益
- 決策地圖（Spectra 的 /spectra-map） — 屬規劃階段，不加快 apply；使用者習慣一次談到全數定案
- 單一入口的路由技能（OpenSpec 的 /openspec） — 使用者固定打完整技能名或按面板按鈕
- 為精簡設定字數目標 — 會逼人刪規則湊數
**Deferred**:
- 合併時連帶沿用主分支上其他已蓋章、未封存變更的章 — 能在 worktree 蓋章後合併完即可封存，先看是否還會遇到
- 把少用的段落移到需要時才讀的附檔（OpenSpec 與 Spectra 的做法） — 先精簡原稿並量過評測，再決定是否需要引擎支援
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion sdd-workflow-friction
