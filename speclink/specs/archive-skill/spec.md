# archive-skill Specification

## Purpose

/speclink-archive 技能的敘述內容：封存時 trace 與 evidence 如何運作的說明，以及在 linked worktree 環境下封存會被引擎拒絕、必須回主 checkout 執行的指示。本 capability 保證技能文字與引擎的實際行為一致，使用者不會照著技能跑出當場被擋下的動作。

## Requirements

### Requirement: trace 與 evidence 的技能敘述

內嵌 speclink-archive 技能（事實來源 crates/engine/speclink-core/assets/skills/archive.md，經 init 與 update 渲染至工具技能目錄）SHALL 敘明：@trace 僅含 source 與 updated、於 ADDED／MODIFIED 物化時一律注入、不含檔案清單。技能檔 SHALL NOT 要求 bulk 封存前工作樹整潔，SHALL NOT 指示刪除 evidence 記錄，SHALL NOT 敘述任何 evidence 守門、拒絕情形或放行旗標。技能檔 SHALL 敘明零證據提示行的意義：封存無任何任務證據記錄的 change 時 stderr 會出現一行提示，見到提示應確認該 change 是否漏走 apply 流程（純規格或文件變更的零證據屬正常）。渲染產物內容由 speclink-core 的 render_golden 測試保護，golden 快照更新屬刻意變更。

#### Scenario: 技能檔無刪除步驟、整潔要求與守門敘述殘留

- **WHEN** 檢視渲染產出的 speclink-archive 技能檔全文
- **THEN** 不含刪除 evidence／touched 記錄的指示，不含 bulk 封存前工作樹必須整潔的要求，亦不含任何 evidence 守門拒絕或 waive-evidence 放行旗標的敘述

#### Scenario: trace 與提示敘述到位

- **WHEN** 檢視渲染產出的 speclink-archive 技能檔對 @trace 與零證據提示的敘述
- **THEN** @trace 敘述為 source 與 updated 兩欄一律注入、無檔案清單；零證據提示段敘明提示出現的條件與應對（確認是否漏走 apply；純規格變更屬正常）

<!-- @trace
source: evidence-home-and-trace-slim
updated: 2026-08-04
-->

---
### Requirement: worktree 環境的技能敘述

內嵌 speclink-archive 技能（事實來源 crates/engine/speclink-core/assets/skills/archive.md，經 init 與 update 渲染至工具技能目錄）在規格位於 checkout 的渲染裡 SHALL 敘明：封存於主 checkout 執行；於 linked worktree（speclink/ 分支）內執行封存會被引擎拒絕，應先以 worktree-merge 技能收尾合回主分支再封存。規格不位於 checkout 的渲染（連到遠端的專案、內嵌宿主）SHALL NOT 含這一段：那裡沒有本機的規格資料夾，worktree 的守門不適用。

批次封存的段落（一次給多個名稱、`speclink archive --all`）SHALL 同樣只出現在規格位於 checkout 的渲染；規格不位於 checkout 的渲染 SHALL NOT 含 `speclink archive --all`，因為批次封存在那兩種形態不支援。兩段 SHALL 用原稿既有的條件區塊控制，SHALL NOT 新增渲染選項。這是刻意的變更：變更前兩段出現在每一種渲染；變更後規格位於 checkout 的渲染在這兩段上逐位元不變，規格不位於 checkout 的渲染少了這兩段。

#### Scenario: 技能檔含主 checkout 限定敘述

- **WHEN** 檢視規格位於 checkout 時渲染產出的 speclink-archive 技能檔全文
- **THEN** 內文含「封存於主 checkout 執行」與「worktree 內封存會被引擎拒絕」的敘述，且指路 worktree-merge 技能；批次封存的段落也在

#### Scenario: 規格不位於 checkout 的渲染沒有這兩段

- **WHEN** 以規格不位於 checkout 的設定渲染 speclink-archive 技能（例如內嵌宿主以 `specInCheckout: false` 呼叫 `skills.render('archive', …)`）
- **THEN** 輸出不含主 checkout 與 worktree 的那一段，不含批次封存的段落，也不含字串 `speclink archive --all`


<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
### Requirement: 封存完成後的收尾提交提醒

內嵌 speclink-archive 技能（事實來源 crates/engine/speclink-core/assets/skills/archive.md，經 init 與 update 渲染至工具技能目錄）SHALL 於結尾敘明：封存完成後提醒使用者以一般提交收尾本次封存產生的異動（delta 併入正式規格、變更目錄搬移至 archive）——commit 技能的變更選檔流程不適用於封存後，SHALL NOT 導向之。此提醒 SHALL 涵蓋所有進入封存的路徑（apply 直達、review、verify、quality、worktree-merge 之後），且 SHALL 明文為僅提醒——SHALL NOT 代跑提交。技能檔 SHALL 另敘明：工作區存在 speclink/manual/ 時，提醒使用者可跑 manual 技能檢查手冊是否因本次封存而過期——條件僅為該目錄存在（不判斷本次封存動到哪些規格），且 SHALL 明文為僅提醒、SHALL NOT 代跑 manual 技能。技能檔 SHALL 再敘明「下一個可開工」提示：封存完成後執行 speclink plan --json，`next` 非 null 時提一句「plan 的下一個可開工：<next>，執行 /speclink-apply <next>」；有效 worktree 政策（含 SPECLINK_WORKTREE 環境覆寫層）開啟且第 1 波（waves[0].changes）中 blockedBy 為空且未開工的 change 有兩個以上時，SHALL 列出該名單為可並行（各開一個 session 走 apply-with-worktree）；`next` 為 null 或 plan 失敗（依賴成環）時 SHALL NOT 提及順序。此提示 SHALL 明文為僅提醒、SHALL NOT 代跑 apply。

#### Scenario: 技能檔結尾含提交提醒

- **WHEN** 檢視渲染產出的 speclink-archive 技能檔結尾段
- **THEN** 內文含封存完成後提醒提交的指示，且明文僅提醒、不代跑提交

#### Scenario: 手冊存在時的過期檢查提醒

- **WHEN** 檢視渲染產出的 speclink-archive 技能檔結尾段對手冊的敘述
- **THEN** 內文含「工作區有 speclink/manual/ 時建議跑 manual 技能檢查手冊是否過期」，條件為目錄存在，且明文僅提醒、不代跑

#### Scenario: 封存後提示下一個可開工

- **WHEN** 檢視渲染產出的 speclink-archive 技能檔結尾段對 plan 的敘述
- **THEN** 內文含執行 speclink plan --json、next 非 null 時提「下一個可開工：<next>」、worktree 政策開啟且第 1 波兩個以上可開工時列可並行名單、next 為 null 或 plan 失敗時不提的指示，且明文僅提醒、不代跑

##### Example: 提示的分岔

| plan 結果 | worktree 政策 | 提示 |
| --- | --- | --- |
| next = add-a，第 1 波可開工只有 add-a | 開或關 | 「下一個可開工：add-a，執行 /speclink-apply add-a」 |
| next = add-a，第 1 波可開工為 add-a、add-b | 開 | 上句加「add-a、add-b 可並行，各開 session 走 apply-with-worktree」 |
| next = add-a，第 1 波可開工為 add-a、add-b | 關 | 只提 add-a |
| next = null | 開或關 | 不提順序 |
| plan 回成環錯誤 | 開或關 | 不提順序 |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 未指名時的候選清單依 plan 順序

內嵌 speclink-archive 技能 SHALL 於未指名 change 時以 speclink plan --json 的 `changes` 陣列列出候選（依配置順序），每個候選 SHALL 標出其 `archiveAfter`（空時標「可封存」，非空時標「等 <名稱> 封存」），`blockedBy` 非空時 SHALL 再標「前置 <名稱> 未封存」；SHALL 仍由使用者選擇、SHALL NOT 自動選。plan 失敗（依賴成環）時 SHALL 退回 speclink list --json 列候選。其他技能（commit、review、verify、drift、analyze）的候選清單 SHALL 維持 list --json，不受本需求影響。

#### Scenario: 候選依 plan 順序並標阻擋

- **WHEN** 未指名執行 speclink-archive 技能，plan 的 changes 依序為 add-a（archiveAfter 空）、add-b（archiveAfter ["add-a"]）
- **THEN** 候選清單依 add-a、add-b 順序呈現，add-a 標「可封存」、add-b 標「等 add-a 封存」，並由使用者選擇

#### Scenario: plan 失敗退回 list

- **WHEN** 未指名執行 speclink-archive 技能且 plan 回依賴成環錯誤
- **THEN** 候選清單改以 speclink list --json 的順序呈現，不標阻擋


<!-- @trace
source: plan-requirement-overlap
updated: 2026-09-24T22:20:29+08:00
-->

---
### Requirement: 封存前的讀取與 delta 改寫經動詞

archive 技能在封存前的每一個讀取 SHALL 指名動詞：任務的完成數取自 speclink list --json；變更有哪些 delta 取自同一輸出的 deltaCapabilities；delta 的內容以 speclink artifact cat specs/<capability> 讀取；正式規格以 speclink show <capability> --item-type spec 讀取。需要改寫 delta 時 SHALL 以共用的寫回做法（讀出全文、以 speclink new artifact spec 帶 --stdin --force 整份寫回）進行，SHALL NOT 指示就地編輯檔案；技能 SHALL 維持「只改 delta、不改正式規格」的規則。封存完成後 SHALL 以封存動詞回傳的封存名稱告知使用者。封存名稱衝突時改名或刪除既有封存資料夾的步驟、收尾的 git commit 提醒與手冊資料夾的提醒 SHALL 只在規格資料夾位於這個 checkout 時產生；不位於時技能 SHALL 指示停下來並告訴使用者這一步要在持有規格的 Server 上處理。

#### Scenario: delta 的檢查不用路徑

- **WHEN** 檢視產生的 archive 技能中檢查 delta 與正式規格是否一致的步驟
- **THEN** 該步驟以 deltaCapabilities、speclink artifact cat 與 speclink show 表述，不含規格資料夾的路徑

#### Scenario: 改寫 delta 經整份寫回

- **WHEN** 檢視產生的 archive 技能中修正 delta 的步驟
- **THEN** 該步驟指向共用的寫回做法，並保留「不改正式規格」的規則

#### Scenario: remote 專案封存後的告知

- **WHEN** 以「規格資料夾不在這個 checkout」產生 archive 技能，檢視封存成功後的輸出範本
- **THEN** 範本以封存名稱告知結果，不含規格資料夾的路徑，也不含 git commit 的提醒

#### Scenario: remote 專案遇到封存名稱衝突

- **WHEN** 以「規格資料夾不在這個 checkout」產生 archive 技能，檢視封存名稱已存在時的步驟
- **THEN** 步驟指示停下來並告訴使用者要在 Server 上處理，不含改名或刪除資料夾的指示

<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: 封存被拒絕時的技能敘述

speclink-archive 技能的每一種渲染（每一個工具、規格是否位於 checkout、命令列或工具呼叫）SHALL 在執行封存的步驟裡敘明：封存被拒絕，而且原因不是技能已經寫明處理方式的兩種（封存名稱已存在、合併檢查拒絕）時，Agent SHALL 把拒絕的訊息逐字完整放在回答的本文，以引用區塊呈現；只把訊息放進問使用者的問題裡 SHALL NOT 算完成這一步。Agent SHALL 照訊息說的去做，SHALL NOT 自己加上旗標（`--skip-specs`、`--no-validate`、`--mark-tasks-complete`、`--carry-review`、`--carry-verify`）重試來繞過拒絕；旗標只在使用者選了它的時候使用。技能 SHALL NOT 要求分辨拒絕來自引擎的守門還是執行它的宿主的規則：兩者的處理相同。技能的 Guardrails 清單 SHALL 有一條對應的檢查項。這一段的文字 SHALL NOT 使原稿超過既有的強調詞上限。

#### Scenario: 每一種渲染都有這一段

- **WHEN** 檢視 claude、codex 與工具呼叫（規格不位於 checkout）三種渲染產出的 speclink-archive 技能全文
- **THEN** 三者在執行封存的步驟裡都敘明：訊息逐字放在回答本文的引用區塊、照訊息去做、不自己加旗標重試

#### Scenario: 宿主的掛鉤拒絕封存

- **WHEN** Agent 照技能執行封存，工具回 `speclink refused: <一段含檔案路徑、分支與 commit 的原因，以及要先執行的指令>`
- **THEN** Agent 的回答本文以引用區塊逐字列出那段原因，接著照原因裡的指示去做；它沒有改用其他旗標再封存一次

#### Scenario: 引擎的守門拒絕封存

- **WHEN** Agent 照技能執行封存，引擎因為還有未蓋章的工單而拒絕
- **THEN** Agent 以同樣的方式原文轉述訊息並照訊息處理，沒有自己加上 `--carry-review` 或 `--carry-verify`

<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
### Requirement: 文件完成度的確認只看必要的文件

speclink-archive 技能檢查文件完成度的步驟 SHALL 讀 `speclink status --change <name> --json` 每份文件的 `required`（見 verb-contract「status 標示必要的文件」）：`required` 為 `true` 的文件不是 `done` 時，技能 SHALL 列出它們、顯示警告並請使用者確認後才繼續；`required` 為 `false` 的文件不是 `done` 時，技能 SHALL NOT 顯示警告，SHALL NOT 提問。輸出的文件都沒有 `required` 時（連到舊版 Server），技能 SHALL 把每份文件當成必要，行為與變更前相同。完成摘要裡未完成文件的警告 SHALL 只數必要的文件。Guardrails 清單的對應項 SHALL 同步改寫。這是刻意的變更：變更前任何一份不是 `done` 的文件都會觸發確認。

#### Scenario: 沒有 design 的變更不多問

- **WHEN** spec-driven 的變更 add-demo 沒有 design，`status --json` 列 design 為 `status` `ready`、`required` `false`，其餘文件都是 `done`，Agent 照技能封存它
- **THEN** Agent 沒有顯示關於 design 的警告，也沒有問「design 還沒完成，仍要封存嗎？」，直接進到下一步

#### Scenario: 必要的文件沒寫完時照舊確認

- **WHEN** 變更的 `specs` 是 `status` `ready`、`required` `true`
- **THEN** Agent 列出 specs、顯示警告並請使用者確認

##### Example: 各種文件狀態下技能的行為

| 文件 | `status` | `required` | 技能的行為 |
| --- | --- | --- | --- |
| design | `ready` | `false` | 不警告、不問 |
| design | `done` | `false` | 不警告、不問 |
| specs | `ready` | `true` | 警告並請使用者確認 |
| tasks | `blocked` | `true` | 警告並請使用者確認 |
| design | `ready` | 沒有這個鍵 | 警告並請使用者確認（舊版 Server） |

#### Scenario: 舊版 Server 沒有 required

- **WHEN** `status --json` 的文件都沒有 `required`，design 是 `ready`
- **THEN** Agent 照變更前的行為，為 design 顯示警告並請使用者確認

<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
### Requirement: 收尾摘要列出成為正式規格的行為

渲染產出的 speclink-archive 技能檔 SHALL 規定：封存成功的摘要除了既有的項目（變更名稱、schema、封存後的名稱、規格同步狀態、警告），再回報「從現在起是正式規格的行為」。對話用語是 plain 或 technical 都 SHALL 回報；差別只在說法。

- 內容 SHALL 依規格分組，一條需求一行，並標出它是新增、修改、移除或改名。
- 資料 SHALL 取自封存前已讀過的規格差異（speclink artifact cat specs/<capability> --change <name>），SHALL NOT 在封存後重新掃描規格目錄。讀過之後又改寫的規格差異（寫回的修正，或封存被擋下後的修正）SHALL 以封存當時的內容為準。
- plain 時每一行 SHALL 用一句話講行為；technical 時可以只列需求名稱。
- 變更沒有規格差異時，這一項 SHALL 寫明「這次封存沒有改變正式規格」。
- 使用者選擇略過規格同步時，這一項 SHALL 寫明規格沒有被更新，SHALL NOT 列出行為。
- 技能檔裡三個成功的輸出範本（有規格差異、沒有規格差異、帶警告）SHALL 各自含這一項的位置。
- 封存失敗的輸出 SHALL NOT 含這一項。
- 技能檔的文字 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變；摘要本身用對話的語言。
- 此為刻意變更：成功的摘要多一項；封存的步驟與既有的收尾提醒維持既有位元級輸出。

#### Scenario: 成功的範本含正式規格的行為

- **WHEN** 渲染 claude 工具的 speclink-archive 技能檔，檢視顯示摘要的步驟與三個成功的輸出範本
- **THEN** 步驟寫明回報從現在起是正式規格的行為、依規格分組、一條需求一行並標出新增、修改、移除或改名、資料取自封存前讀過的規格差異；三個範本各有這一項

#### Scenario: 沒有規格差異或略過同步

- **WHEN** 檢視同一步驟對沒有規格差異的變更，以及使用者略過規格同步的規定
- **THEN** 前者寫明這次封存沒有改變正式規格；後者寫明規格沒有被更新且不列行為

#### Scenario: 失敗的輸出不含這一項

- **WHEN** 檢視技能檔的封存失敗輸出範本
- **THEN** 範本不含正式規格的行為清單

<!-- @trace
source: skill-plain-conversation-examples
updated: 2026-12-04T09:04:55+08:00
-->

---
### Requirement: 詢問的選項附後果與建議

渲染產出的 speclink-archive 技能檔 SHALL 規定：技能在下列四處向使用者提出選擇時，每個選項附一句「選了之後會發生什麼」，並標出一個建議的選項：

| 詢問的時機 | 選項 | 建議的選項 |
| ---------- | ---- | ---------- |
| 必要的文件還沒完成 | 先停下來補完；照樣封存 | 先停下來補完 |
| 還有任務沒完成 | 先停下來做完；照樣封存 | 先停下來做完 |
| 封存順序的提示（前置變更還沒封存、與其他變更改到同一條需求） | 先停下來處理；照樣封存 | 先停下來處理 |
| 規格差異不完整 | 修好規格差異再封存；從程式現況重新整理；取消 | 修好規格差異再封存 |

- 後果 SHALL 講使用者看得到的結果：會不會封存、哪些文件會被改、之後還能不能補。例如任務沒完成時，「照樣封存」的後果要講明：封存會因任務沒做完而停下，使用者另外同意把全部任務標成完成之後才會封存，這些任務在封存裡顯示為已完成。
- 建議的選項 SHALL 排在第一個並標明是建議。
- 選項的數量與各選項之後執行的步驟 SHALL 維持不變；本需求只增加說明文字。選了不封存的選項（先停下來、從程式現況重新整理、取消）時，技能檔 SHALL 寫明這次執行到此結束。
- 其他的詢問（未指名變更時的候選清單、封存被拒絕後的詢問）SHALL 維持既有的規定，不受本需求影響。
- 沒有詢問工具可用、改用文字詢問時，SHALL 同樣帶出後果與建議。
- plain 時後果 SHALL NOT 出現程式內部的名稱；指令名稱（例如使用者之後要自己執行的技能指令）照樣講。

#### Scenario: 四處詢問都附後果與建議

- **WHEN** 渲染 claude 與 codex 工具的 speclink-archive 技能檔，檢視必要文件未完成、任務未完成、封存順序提示、規格差異不完整四處的詢問
- **THEN** 每一處的每個選項都有一句後果，每一處恰有一個選項標為建議且排在第一個；四處建議的選項與上表相同

#### Scenario: 選項之後的步驟不變

- **WHEN** 比對本次修訂前後技能檔在四處詢問之後的處理
- **THEN** 選項的數量相同，使用者選了之後技能執行的步驟相同

#### Scenario: 文字詢問同樣帶後果

- **WHEN** 檢視技能檔對沒有詢問工具時的規定
- **THEN** 技能檔規定改用文字詢問時列出同樣的選項、後果與建議，並等使用者回覆

<!-- @trace
source: skill-plain-conversation-examples
updated: 2026-12-04T09:04:55+08:00
-->