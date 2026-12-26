# verify-skill Specification

## Purpose

/speclink-verify 技能的內容與行為：把規格符合度的檢查結果落成驗證工單、續輪只驗收前一輪的修正而不重跑全面檢查，以及收尾迴圈。本 capability 保證驗證每一輪都往收斂走而不是漫無邊際重來，續輪冒出重大晚發問題時有安全退出。

## Requirements

### Requirement: 驗證技能的工單落地

verify 技能 SHALL 於檢查段(fork)結束時依寫碼任務完成度分流:寫碼任務全數完成時(含僅餘 `[M]` 手動測試任務未勾的情形)先取得 frozen verify scope,再以 `verify add-round` 將相同 phase、patch hash、Scope 與 findings 寫入驗證工單並於報告中告知,僅餘 `[M]` 任務時 SHALL 一併點名尚餘的手動測試任務;寫碼任務未全數完成時維持對話報告(進度盤點),不呼叫 `verify scope`、不落工單。技能模板 SHALL 於 claude 與 codex 兩工具正典化生成,golden 對照涵蓋。Completeness/Correctness/Coherence 三維度的檢查內容與 CRITICAL/WARNING/SUGGESTION 分級 SHALL 不因本需求改變。

#### Scenario: 成品驗證落 structured 工單

- **WHEN** 對任務全數完成的 change 執行 verify 技能,resolved scope 為 discovery 且檢查產出 findings
- **THEN** 檢查段執行 `verify add-round` 成功,Round 1 記錄相同的 Phase/Patch/Scope,報告說明工單已建立與輪次

#### Scenario: 僅餘手動任務走成品驗證

- **WHEN** 對寫碼任務全勾、一個 `[M]` 任務未勾的 change 執行 verify 技能
- **THEN** 檢查段照常取得 frozen scope 並以 `verify add-round` 落工單,報告點名尚餘的手動測試任務

#### Scenario: 中途盤點不落工單

- **WHEN** 對寫碼任務 3/5 的 change 執行 verify 技能
- **THEN** 技能輸出對話報告(含未完成任務),不執行 `verify scope` 或 `verify add-round`,change 目錄無 `verify.md`

#### Scenario: 技能模板生成

- **WHEN** 執行 `speclink update`
- **THEN** claude 與 codex 的 verify 技能檔更新為含 frozen scope、structured 工單與有限續輪流程的版本,且與 golden 對照一致


<!-- @trace
source: manual-task-marker-gates
updated: 2026-08-11
-->

---
### Requirement: 驗證續輪只驗收修正

任務全數完成且無工單時，技能 SHALL 執行唯一一次 discovery：讀取全部 change artifacts，並以 frozen change patch 及判斷直接影響所需的呼叫端／測試作程式碼證據，完整執行 Completeness／Correctness／Coherence。已有 structured 工單時 SHALL 執行 validation，只將上輪未解 findings、accepted 清單、remediation patch 與必要脈絡交給 fork；逐筆判定原 finding 已解／未解，並只回報 remediation patch 直接引入的 regression。

未解 finding SHALL 以原文寫入新輪；已解 finding SHALL 從新輪移除。Validation SHALL NOT 重新掃描整份 change、finding 所在整檔或未修改區域，也 SHALL NOT 新增未修改區域的 smell、SUGGESTION 或既存問題。legacy 工單缺少可對應的 phase／patch snapshot 時 SHALL fail closed，保留工單並等待使用者明示 discard 後重新 discovery，不得以 touched 整檔替代。

#### Scenario: 首輪完整驗證 frozen change

- **WHEN** change 有 12 項 requirements，而 frozen discovery patch 只含 touched 檔案的三個 hunks
- **THEN** fork 對 12 項 requirements 執行完整三維度驗證，程式碼 discovery 面限定於該三個 hunks及必要脈絡，不掃描任意 workspace 既存問題

#### Scenario: 續輪只驗收未解 finding 與修正 patch

- **WHEN** Round 1 有兩筆未解 findings，remediation patch 只修改其中一檔並新增一個呼叫端
- **THEN** validation 只判定兩筆原 findings 與該 patch 的直接 regression，不重新執行整份 change discovery

#### Scenario: 未解 finding 保留原文

- **WHEN** validation 判定一筆上輪 finding 仍未解
- **THEN** 新 round 以原 severity、path 與 text 寫回該 finding，不以改寫文字假裝 blocking set 已縮小

#### Scenario: legacy 工單缺 snapshot 時 fail closed

- **WHEN** 工單有 findings但 lastRound.patchHash 為 null，且 Host 沒有可對應 snapshot
- **THEN** 技能保留工單、說明無法精確重建 remediation delta，等待使用者明示 discard 後重新 discovery，不重驗 touched 整檔


<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 驗證收尾迴圈

技能 SHALL 於主線接手 fork 報告後進行 remediation triage；修正一律回主線依專案 TDD 慣例執行，fork 不得修改任何檔案。triage 的阻斷分界 SHALL 落在嚴重度：必修＝CRITICAL／WARNING 級；可裁事項 SHALL 一律以 SUGGESTION 級記錄、SHALL NOT 以 WARNING 級入單，且 SHALL NOT 進入接受機制——SUGGESTION 級 findings 不擋蓋章、無需任何人批准。

Discovery 有必修 findings 時 SHALL 詢問三選項——修正後重驗／接受現狀蓋章（`verify stamp --accept`）／先不蓋章結束；零 findings 或僅 SUGGESTION 級 findings 時，單站直接呼叫 SHALL 記錄該 discovery round 並由主線執行 `verify stamp`（乾淨蓋章）；於 quality 時序中（由 /speclink-quality 依序呼叫時）SHALL 記錄該 discovery round 後改以「先不蓋章」結束，且必修集合淨空的 validation 輪亦 SHALL 以「先不蓋章」結束，蓋章一律延至 quality 的收尾補蓋；惟編排方明示本次呼叫為收尾補蓋時，此禁蓋例外 SHALL NOT 適用——該呼叫中必修淨空的輪即蓋。收尾補蓋呼叫 SHALL 於入口即分流：末輪必修淨空且凍結點後內容無移動時，跳過檢查 pass 直接執行 `verify stamp`、不另落空輪；有移動時於同一呼叫內先跑 validation 輪至必修淨空再蓋，SHALL NOT 對未驗證的移動直接補蓋。

令 Bn 為第 n 輪 triage 後「未接受且要求修正」的必修集合。每輪 validation 寫入工單後 SHALL 依下列規則收尾：

- Bn 為空且沒有 accepted 必修 findings：執行 `verify stamp`，結果為 passed clean——末輪殘留的 SUGGESTION 級 findings 不擋章、無需批准
- Bn 為空且仍有 accepted 必修 findings：等待使用者明示 `verify stamp --accept`，結果為 passed with reservations
- `0 < |Bn| < |Bn-1|`：允許使用者再次選擇修正後驗收、接受現狀或先不蓋章
- `|Bn| >= |Bn-1|`：立即以 failed 結束自動迴圈，保留工單、不蓋章且不得自動再試

blocking set 的縮小只決定能否繼續自動修正，SHALL NOT 被描述為品質分數或通過。技能 SHALL NOT 設固定最大輪數；每次允許續跑都必須嚴格下降。互動詢問於不支援選單工具的環境 SHALL 以純文字詢問並等待回覆。

#### Scenario: 乾淨首輪蓋章

- **WHEN** 單站直接呼叫且 discovery 的三維度皆零 findings
- **THEN** 技能記錄零 findings 的 discovery round，執行 `verify stamp` 並回報 passed clean

#### Scenario: 僅 SUGGESTION 首輪直接蓋章

- **WHEN** 單站直接呼叫且 discovery 僅記錄 SUGGESTION 級 findings、無任何必修
- **THEN** 技能記錄該 discovery round 後不發三選項詢問，直接執行 `verify stamp` 並回報 passed clean，報告列出 SUGGESTION 清單

#### Scenario: quality 時序中乾淨首輪先不蓋章

- **WHEN** 於 quality 時序中 discovery 的三維度皆零 findings
- **THEN** 技能記錄零 findings 的 discovery round，以「先不蓋章」結束，驗證工單與 verify snapshot 保留，不執行 `verify stamp`

#### Scenario: quality 時序中複驗淨空仍先不蓋章

- **WHEN** 於 quality 時序中（本次呼叫非收尾補蓋）validation 輪後必修集合為空且無 accepted 必修 findings
- **THEN** 技能記錄該輪後以「先不蓋章」結束，不執行 `verify stamp`，蓋章延至 quality 的收尾補蓋

#### Scenario: quality 收尾補蓋於入口分流

- **WHEN** 收尾補蓋呼叫進入 verify 站且末輪必修淨空、凍結點後內容無移動
- **THEN** 技能跳過檢查 pass 直接執行 `verify stamp`，不另落空輪

#### Scenario: quality 收尾補蓋前內容再移動則先驗後蓋

- **WHEN** quality 收尾補蓋時凍結點後仍有內容移動
- **THEN** 技能於同一呼叫內先執行 validation 輪，必修淨空後即執行 `verify stamp`（收尾補蓋呼叫不受禁蓋例外攔截），不對未驗證的移動直接補蓋

#### Scenario: 有進展時允許再驗收

- **WHEN** 上輪有兩筆必修，validation 後剩一筆未解且沒有直接 regression
- **THEN** 技能記錄新輪並允許再次選擇修正，且不得宣稱已通過

#### Scenario: 第一個無進展輪立即停止

- **WHEN** 上輪有一筆必修，validation 後同一筆仍未解
- **THEN** 技能記錄該輪後回報 failed，保留工單、不蓋章且不再啟動 validation

#### Scenario: 只剩保留事項

- **WHEN** validation 已解決所有必修但末輪仍帶 accepted 必修 findings
- **THEN** 技能等待使用者明示 `verify stamp --accept`，不再為 accepted findings 啟動 validation

#### Scenario: 先不蓋章離場

- **WHEN** 使用者於可選擇節點選擇「先不蓋章」
- **THEN** 技能結束，驗證工單與 verify snapshot 保留，metadata 不變


<!-- @trace
source: stamp-blocking-set-alignment
updated: 2026-08-10
-->

---
### Requirement: 驗證續輪重大晚發問題的安全退出

Validation 偶然看見與 remediation patch 無關的新問題時，技能 SHALL NOT 將它加入目前 findings 或重新開啟 discovery。只有問題同時具有現實觸發路徑、重現方式／失敗測試／明確 invariant 破壞之一，且影響安全、資料損失或錯誤行為時，技能 SHALL 以 scope changed／failed 結束本站，保留原工單且不蓋章，並建議另開 discovery 或衍生 change。證據不足或不達門檻的事項 SHALL 僅列為後續提示，不阻斷目前 validation。

#### Scenario: 無關 smell 不加入續輪

- **WHEN** validation 期間注意到未修改鄰檔的 possible Duplicated Code
- **THEN** 該事項不寫入目前 round、不改變 blocking set，也不觸發新的 discovery

#### Scenario: 有證據的資料損失問題終止本站

- **WHEN** validation 期間發現與 remediation patch 無關但有失敗測試可重現的資料損失
- **THEN** 技能回報 scope changed／failed、保留工單且不蓋章，建議另開 discovery 或衍生 change

<!-- @trace
source: verify-station-parity
updated: 2026-08-06
-->

---
### Requirement: 驗證修復迴圈的驗證門

使用者選擇「修正後重驗」(或於 quality 時序中裁示修正)時，技能 SHALL 於修正完成後、派出下一輪檢查之前，執行建置並跑受影響範圍的測試，要求全數通過；未通過時 SHALL 先修復至全綠，不得帶著建置或測試失敗進入下一輪。受影響範圍 SHALL 依序判定：

1. 修正改到的檔案落在某個任務說明列出的路徑內時，跑該任務說明寫的驗證指令（任務原文取自 `speclink instructions apply --change <name> --json` 的 `tasks`）；
2. 任務沒涵蓋的檔案，依專案文件化的測試政策（CLAUDE.md、AGENTS.md 或 workflow config 的產出規則）選擇測試；
3. 專案未寫任何測試政策時，跑 repo 慣例的完整測試指令。

建置 SHALL 照跑，SHALL NOT 因範圍判定而略過。報告 SHALL 列出本次跑了哪些測試指令、略過哪些範圍，並註明略過的範圍交由 CI 守門。

修正動到 artifact（規格、design、tasks）時，技能 SHALL 依三種情況處理：

- 只改程式碼使其符合規格：SHALL NOT 修改 artifact。
- 規格字面要修、意圖不變：主線直接修改 artifact，並在 `speclink validate <change>` 通過後才進下一輪；報告 SHALL 列出改了哪幾段；下一輪的檢查簡報 SHALL 附上改過段落的原文，檢查據此判定原 finding 是否已解——驗證 patch 不含 spec 目錄下的檔案。
- 意圖或範圍改變（修正需要新增任務，或改變某條 Requirement 的意圖）：技能 SHALL 於同一次執行內完成這筆修正，SHALL NOT 要求使用者自行執行 `/speclink-ingest` 或 `/speclink-apply`。沒有任務涵蓋、也沒有實作的 Requirement，視為需要新增任務。

第三種情況有一個例外，且例外優先：變更的 schema 是 `no-spec-change`、verify 工單未結，而修正會改變正式規格承諾的行為時，切換 schema 會被拒，這筆修正無法在同一次執行內完成。技能 SHALL 在詢問前的清單寫明這一點，依下列「被拒」的情況結束，並說明驗證站行為檢查的修法順序（先放棄 verify 工單，再切換 schema、以 `/speclink-ingest` 補 delta 規格、重新驗證）。

第三種情況的步驟 SHALL 依序為：

1. 詢問使用者之前，逐筆列出這類 finding 要新增的任務與要改的 Requirement（名稱與改成什麼）。使用者選擇修正這些 finding，即為修改的授權，SHALL NOT 再另外詢問。
2. 依 `/speclink-ingest` 更新文件、自我檢查、分析與 validate 的步驟修改 artifact，並以 `speclink validate <change>` 通過為準。分析步驟只修這次修正帶出的問題，其餘的列出、不改；finding 寫得不夠清楚時不另外提問，依下列「要由使用者決定」的情況停下。
3. 依 `/speclink-apply` 的任務步驟做完這次新增的非 `[M]` 任務，逐項以 `speclink task done` 勾選；既有任務的勾選狀態 SHALL 不變。做完後直接接第 4 步，不以 apply 的完成回報與後續建議收尾。
4. 通過建置與受影響範圍的測試，才進下一輪；下一輪的簡報 SHALL 附上改過段落的原文與新增任務的原文；修正是先前的 session 做的時，SHALL 從上一輪 finding 指名的 artifact 取回這些原文。patch 中標為 `new` 的檔案（新任務建立的檔案、這次才第一次改到的既有檔案，或其他 session 的修改），簡報 SHALL 要求依 finding 與任務原文判斷是否屬於這次修正。

遇到下列任一情況，技能 SHALL 以「範圍改變」結束本站（保留工單、不寫入新輪、不蓋章），並說明已完成什麼、還缺什麼：

- 修正有兩種以上的做法，或需要改清單以外的 Requirement，要由使用者決定；
- 修正需要使用者親手做的任務：技能 SHALL 先把它以 `[M]` 任務寫進 tasks 並做完其他選定的修正；tasks 已有同一件事的 `[M]` 任務時 SHALL NOT 重複新增；
- 寫回 artifact 或切換 schema 被拒，或 validate 依它回報的錯誤修正後仍不通過：技能 SHALL 原文回報錯誤，SHALL NOT 改以直接編輯檔案繞過。

停在半途的修正，它未完成的任務在使用者決定之前保持未勾。技能 SHALL 依使用者的回答處理：

- 使用者說不要這筆修正，或說不做它的 `[M]` 任務：SHALL 撤回整筆修正。先還原只為它所做的程式與 artifact 修改；它新增過任務時，把這些任務（已勾選的與 `[M]` 任務都包含在內）的文字改寫成「依使用者決定撤回，修改已還原」，再以 `speclink task done` 勾選還沒勾的。
- 使用者選了不含這筆修正的下一步，但沒有說上述的話：只剩 `[M]` 任務未完成時 SHALL 維持原狀，因為 `[M]` 任務不擋複驗與蓋章；還有其他部分未完成時 SHALL 以相同步驟撤回，但它的 `[M]` 任務文字不變、保持未勾。

兩種情況下，原 finding 都留在工單。

#### Scenario: 修正引入的測試失敗被驗證門攔下

- **WHEN** 修正讓同一 package 的另一個測試失敗
- **THEN** 技能於派出下一輪檢查之前發現並修復，下一輪開始時建置與受影響範圍的測試全綠

#### Scenario: 只跑任務寫的驗證指令

- **WHEN** 修正只改了任務 3.2 說明列出的前端檔案，該任務說明寫明以 `npm test -w packages/ui` 驗證
- **THEN** 技能執行建置與 `npm test -w packages/ui`，不執行完整測試；報告列出已跑的指令與略過的範圍，並註明交由 CI 守門

#### Scenario: 規格字面修正後下一輪看得到

- **WHEN** Round 1 的 WARNING 指出 delta 規格的 Scenario 與實作不符，使用者裁示改規格字面、意圖不變
- **THEN** 技能修改 delta 規格並通過 `speclink validate`，Round 2 的檢查簡報附上改過的 Scenario 原文，檢查據此判定該 WARNING 已解

#### Scenario: 需要新增任務的修正於同一次執行內完成

- **WHEN** 某筆 WARNING 的修正需要在 tasks.md 新增一項寫碼任務，使用者看過列出的任務後選擇「修正後重驗」
- **THEN** 技能新增該任務、`speclink validate` 通過、實作並以 `speclink task done` 勾選它、跑過建置與受影響的測試，然後派出下一輪檢查；過程中沒有要求使用者執行其他指令

#### Scenario: 改變需求意圖的修正先列出再執行

- **WHEN** 某筆 finding 的修正需要改變一條 Requirement 的意圖
- **THEN** 報告在詢問之前列出該 Requirement 的名稱與要改成什麼；使用者選擇「修正後重驗」後技能才寫回 delta 規格，下一輪的簡報附上改過的段落原文

#### Scenario: 修正有兩種做法時停下來問

- **WHEN** 更新文件時發現同一筆 finding 可以改程式碼也可以改 Requirement，而列出的清單只寫了其中一種
- **THEN** 技能停下來說明兩種做法與建議，保留工單、不寫入新輪、不蓋章

#### Scenario: 修正需要手動任務時點名並停下

- **WHEN** 使用者選定三筆 finding，其中一筆需要使用者到外部服務建立帳號
- **THEN** 技能把這件事以 `[M]` 任務寫進 tasks、做完另外兩筆修正，然後以「範圍改變」結束本站並點名該任務，不替使用者勾選

#### Scenario: 寫回被拒時原文回報

- **WHEN** 變更的 schema 是 no-spec-change，修正需要改變正式規格承諾的行為，而切換 schema 因工單未結被拒
- **THEN** 技能原文回報引擎的錯誤並停下，說明先放棄 verify 工單的修法順序；delta 規格與 tasks 沒有被直接編輯

#### Scenario: 撤回沒做完的新任務後可以繼續

- **WHEN** 一筆修正新增兩項程式任務，第一項已做完並勾選，做第二項時因為有兩種做法而停下，使用者決定不修這筆 finding，只要其他修正複驗
- **THEN** 技能還原那筆修正的程式與 artifact 修改，把兩項任務都改寫成已撤回，並勾選第二項，然後派出下一輪檢查；原 finding 仍在工單上

#### Scenario: 說不做手動任務時整筆撤回

- **WHEN** 一筆修正新增一項程式任務與一項 `[M]` 任務，程式任務已做完並勾選，技能點名 `[M]` 任務後停下，使用者說不做那件手動工作
- **THEN** 技能還原那筆修正的程式與 artifact 修改，把兩項任務都改寫成已撤回並勾選 `[M]` 任務；原 finding 仍在工單上

#### Scenario: 手動任務不隨之撤回

- **WHEN** 一筆修正因需要 `[M]` 任務而停下，使用者選擇先複驗其他已修好的部分，沒有說不做那件手動工作
- **THEN** 該 `[M]` 任務的文字不變、保持未勾，技能派出下一輪檢查


<!-- @trace
source: quality-uninterrupted-loop
updated: 2026-12-23T22:44:32+08:00
-->

---
### Requirement: 驗證子代理簡報的查找紀律與證據順序

技能派出的驗證檢查子代理簡報 SHALL 遵守下列查找紀律：

- 鎖定 patch 在 25 KB 以內時 SHALL 直接貼入簡報；超過時 SHALL 只給檔案路徑與 hunk 的行號範圍。
- 自動產生的檔案（golden snapshot、assets.lock、由 `speclink update` 再生的技能檔）SHALL 只給路徑，並指示子代理對它們最多搜尋一次。
- SHALL 指示子代理不得整份讀取大檔（以行號範圍讀取），不得做沒有指定目標的遞迴搜尋（只搜尋簡報列出的函式名、型別名與檔案）。
- discovery SHALL NOT 設工具呼叫次數上限；validation SHALL 指示工具呼叫上限 5 次。
- 簡報結尾 SHALL 指示「沒查完就直說，不要猜」；子代理回報未查完的部分 SHALL 原樣列入報告，由使用者決定是否補查。
- finding 指向鎖定 patch 以外的呼叫端時，SHALL 錨定在 patch 內被呼叫的檔案，路徑 SHALL NOT 帶行號（配合 verify-station「驗證 finding 路徑落在工單範圍內」）。
- 於 quality 時序中，簡報照本條組成，由編排方與審查站的簡報於同一則訊息派出。

證據順序：Completeness 與 Correctness 尋找每條 Requirement 的實作證據時，子代理 SHALL 先在鎖定 patch 內尋找；patch 內完全找不到某條 Requirement 的實作時（例如由變更前既有的程式碼滿足），才 SHALL 往 patch 以外搜尋，且只搜尋具體的函式名、型別名或檔名，SHALL NOT 以關鍵字搜尋整個 codebase。

#### Scenario: 證據先在差異內找

- **WHEN** delta 規格有 8 條 Requirement，其中 7 條的實作與測試都在鎖定 patch 內
- **THEN** 子代理只在 patch 內判定這 7 條，僅對剩下 1 條以具體函式名往 patch 外搜尋

#### Scenario: 由既有程式碼滿足的 Requirement

- **WHEN** 某條 Requirement 在鎖定 patch 內找不到實作，因為它由變更前既有的函式滿足
- **THEN** 子代理以該函式名往 patch 外搜尋並確認，報告註明證據位於 patch 外

#### Scenario: 複驗輪限五次工具呼叫

- **WHEN** validation 輪派出檢查子代理
- **THEN** 簡報載明工具呼叫上限 5 次、只附上輪未解 findings 與驗證 patch，以及「沒查完就直說，不要猜」

#### Scenario: 大差異只給範圍

- **WHEN** discovery 的鎖定 patch 為 60 KB
- **THEN** 簡報只給各檔路徑與 hunk 行號範圍，不直接貼入 patch 全文

<!-- @trace
source: quality-gate-speedup
updated: 2026-10-14T21:31:03+08:00
-->

---
### Requirement: 不改規格變更的行為檢查

verify 技能 SHALL 在 `speclink status --change <name> --json` 的 `schemaName` 為 `no-spec-change` 時，以「行為檢查」取代以 delta spec 為準的規格涵蓋與需求對應：從 proposal Why 列出的正式規格出發，再以凍結 patch 裡的具體名稱（指令、旗標、`--json` 欄位、檔名、畫面文案）搜尋涵蓋這些程式區域的正式規格需求，逐一比對 patch 是否改變了需求承諾的可觀察行為。patch 改變了任一承諾的行為時，技能 SHALL 回報 WARNING `Behavior change in a no-spec-change change: <capability> / <requirement>`，建議改用 spec-driven 並為該需求補 delta spec；這條 WARNING 依既有規則屬必修、擋乾淨蓋章。沒有發現行為改變時，驗證報告 SHALL 列出比對過的正式規格。任務完成度與設計遵循的檢查照常執行。`schemaName` 不是 `no-spec-change` 的變更 SHALL 維持現行驗證流程。

#### Scenario: 改到承諾的輸出時回報 WARNING

- **WHEN** 對 no-spec-change 變更執行 verify，凍結 patch 改變了 `speclink list --json` 的一個欄位名稱，而正式規格 cli 相關需求承諾了該欄位
- **THEN** 驗證工單的回合含一條 WARNING `Behavior change in a no-spec-change change: <capability> / <requirement>`，建議改用 spec-driven 並補 delta；`speclink verify stamp` 在未帶 `--accept` 時拒絕蓋章

#### Scenario: 純重構通過並列出比對過的規格

- **WHEN** 對 no-spec-change 變更執行 verify，凍結 patch 只搬移函式與改名內部變數，任務全數完成
- **THEN** 驗證工單沒有行為改變的 finding，報告列出比對過的正式規格名稱

#### Scenario: spec-driven 變更維持現行流程

- **WHEN** 對 schema 為 spec-driven 的變更執行 verify
- **THEN** 技能照現行流程依 delta spec 檢查規格涵蓋、需求對應與情境涵蓋，不執行行為檢查

<!-- @trace
source: no-spec-change-schema
updated: 2026-10-21T23:33:58+08:00
-->

---
### Requirement: 不改規格變更改到行為時的修正步驟

verify 技能對 `no-spec-change` 變更回報 `Behavior change in a no-spec-change change: <capability> / <requirement>` 的 WARNING 時，該 finding 的建議 SHALL 依序寫出修正步驟：執行 `speclink verify discard <name>` 放棄這張驗證工單、執行 `speclink change schema <name> spec-driven` 切回 spec-driven、以 `/speclink-ingest <name>` 補上該需求的 delta spec、再重新執行 verify。驗證報告的下一步 SHALL 指向這組步驟，SHALL NOT 建議以 `--accept` 帶過這條 WARNING。

#### Scenario: 行為改變的建議列出修正步驟

- **WHEN** 對 no-spec-change 變更 tidy 執行 verify，凍結 patch 改變了正式規格承諾的一個輸出欄位
- **THEN** 驗證工單的 WARNING 建議依序含 `speclink verify discard tidy`、`speclink change schema tidy spec-driven`、`/speclink-ingest tidy` 與重新 verify，報告沒有建議使用 `--accept`

#### Scenario: 沒有行為改變時不出現修正步驟

- **WHEN** 對 no-spec-change 變更執行 verify，凍結 patch 沒有改到任何承諾的行為
- **THEN** 驗證報告沒有切換 schema 的建議

<!-- @trace
source: change-schema-verb
updated: 2026-10-22T16:43:20+08:00
-->

---
### Requirement: 驗證子代理的模型設定

技能 SHALL 於讀完 artifacts 與任務進度之後、派出檢查子代理之前，以 speclink workflow-config show --json 取得 subagentModel.verify 物件，SHALL NOT 直接讀取 config 檔；remote 模式經同一動詞取得 server 端設定。該指令失敗（例如 config 無法解析）時技能 SHALL 原樣回報錯誤並停止，SHALL NOT 派出子代理、SHALL NOT 寫工單。生成的技能檔 SHALL 以渲染時代入的工具名稱指出要讀的格子（例：claude 的技能檔讀 subagentModel.verify.claude），技能檔 SHALL NOT 寫入任何模型值；改 subagent_model 設定 SHALL NOT 需要重新生成技能檔即生效。

派出檢查子代理時（成品驗證、中途盤點與 validation 皆同）：

- 該格有值 → 子代理呼叫 SHALL 帶這個模型。
- 該格沒設定 → 子代理呼叫 SHALL NOT 帶模型參數，子代理沿用主對話的模型。
- 該格有值，但工具的子代理呼叫沒有模型參數（例如 Codex 未在 ~/.codex/config.toml 設 expose_spawn_agent_model_overrides = true）→ 技能 SHALL 照常派出子代理、沿用主對話的模型，並在報告中寫明設定沒有套用；工具為 Codex 時 SHALL 附上該設定的開法。
- 該格有值，但工具拒絕這個模型名稱 → 技能 SHALL 停在派子代理那一步：原文回報工具的錯誤，指出要改 speclink/config.yaml 的 subagent_model.verify.<工具名稱>（例如以 speclink workflow-config subagent-model verify <工具名稱> <模型名稱> 改寫），SHALL NOT 改用主對話的模型重派，SHALL NOT 執行 verify add-round、SHALL NOT 蓋章。
- 工具不能派子代理 → 技能依既有退路在主對話裡跑檢查，設定 SHALL NOT 套用，報告中寫明這一點。

派出子代理的那一次，驗證報告開頭（報告標題之後）SHALL 恰有一行子代理模型行，寫明本次子代理用的模型或上述不套用的原因；寫法與審查站的子代理模型行相同，鍵路徑為 subagent_model.verify.<工具名稱>。該行 SHALL 以解析後的 locale 撰寫（tw、ja、en；未設定時為英文），模型名稱、subagent_model 鍵路徑與設定名稱維持原文。該行只出現在報告中，SHALL NOT 寫入工單。

#### Scenario: 有設定時帶模型

- **WHEN** config 的 subagent_model.verify.claude 為 sonnet，在 Claude Code 對程式任務全數完成的變更執行 speclink-verify
- **THEN** 檢查子代理呼叫帶 sonnet；驗證報告標題之後一行寫明子代理模型為 sonnet；工單不含此行

##### Example: 子代理模型行（locale 為 tw）

| 情況 | 子代理模型行 |
| ---- | ------------ |
| subagent_model.verify.claude 為 sonnet | 子代理模型：sonnet（subagent_model.verify.claude） |
| subagent_model.verify.claude 沒有設定 | 子代理模型：沿用主對話（subagent_model.verify.claude 沒有設定） |

#### Scenario: 沒有設定時不帶模型

- **WHEN** config 的 subagent_model 只有 review 的 claude: opus，在 Claude Code 執行 speclink-verify
- **THEN** 檢查子代理呼叫不帶模型參數；報告的子代理模型行寫明 subagent_model.verify.claude 沒有設定、沿用主對話

#### Scenario: 工具拒絕模型名稱時停下

- **WHEN** config 的 subagent_model.verify.claude 為 sonet（拼錯），在 Claude Code 執行 speclink-verify，Agent 工具拒絕這個模型名稱
- **THEN** 技能原文回報工具的錯誤，指出要改 subagent_model.verify.claude，然後停止；不以主對話的模型重派、不執行 verify add-round、不蓋章

#### Scenario: Codex 未開放模型欄位時照常驗證

- **WHEN** config 的 subagent_model.verify.codex 為 gpt-6.1-sol，在未開放 spawn_agent 模型欄位的 Codex 執行 speclink-verify
- **THEN** 技能照常派出檢查子代理並完成本輪；報告的子代理模型行寫明設定沒有套用，並附上 ~/.codex/config.toml 的 expose_spawn_agent_model_overrides = true 開法

#### Scenario: 讀不到設定即停止

- **WHEN** speclink/config.yaml 的 subagent_model 區塊含未知子鍵，執行 speclink-verify
- **THEN** 技能原樣回報錯誤並停止，不派出子代理、不寫工單

<!-- @trace
source: station-subagent-model
updated: 2026-11-10T15:30:10+08:00
-->

---
### Requirement: 驗證報告的總評與擋章規則一致

speclink-verify 技能的報告 SHALL 以最高的嚴重度決定總評，照下表說明下一步。

| 報告中最高的嚴重度 | 總評說的下一步 |
| --- | --- |
| CRITICAL | 封存前必須修正 |
| WARNING | 蓋章前要先修正或接受 |
| 沒有 CRITICAL，也沒有 WARNING | 檢查通過 |

報告有 WARNING 時，總評 SHALL NOT 說變更可以封存。

#### Scenario: 只有 WARNING

- **WHEN** 檢視產生的 speclink-verify 技能中，報告只有 2 個 WARNING 時要用的總評
- **THEN** 總評寫明沒有 CRITICAL、有 2 個 WARNING 要在蓋章前修正或接受；不含「可以封存」的說法

#### Scenario: 有 CRITICAL

- **WHEN** 報告有 1 個 CRITICAL 與 2 個 WARNING
- **THEN** 總評寫明有 1 個 CRITICAL，封存前必須修正

<!-- @trace
source: skill-stale-instruction-fixes
updated: 2026-12-23T11:17:16+08:00
-->

---
### Requirement: 驗證的合併複查呼叫

驗證技能 SHALL 支援「合併複查呼叫」：呼叫端明示這是合併複查、給出檔案清單，且第一輪開始時這一站已有章、沒有工單。規格資料夾在不在這個 checkout 都一樣。

這一次呼叫：

- SHALL 照常凍結範圍並派出檢查子代理；簡報與工單的 Scope SHALL 只含清單內的檔，其餘檔 SHALL NOT 列為檢查面。
- 清單內已不在 worktree 的檔，在凍結的修改裡看不到內容：簡報 SHALL 寫明它在合併時被移除，並要求檢查是否還有東西用到它。
- 沒有必修項時，SHALL 以「先不蓋章」離場、保留工單並回到呼叫端，SHALL NOT 詢問使用者，SHALL NOT 蓋章。
- 有必修項時，SHALL 照既有的方式停下詢問，但 SHALL NOT 提供帶保留蓋章的選項：章的沿用不接受保留。
- 修正後的續輪 SHALL 只檢查清單內的檔與修正動到的檔。
- 凍結範圍回報需要使用者處理，而原因只有「另一個未封存的變更也改過同一個檔」時，SHALL 選取候選修改的全部片段後繼續，SHALL NOT 停下：起點已移到合併前 HEAD，候選只含這個變更自己的修改。有其他原因時，SHALL 照既有規則原文回報並停下。

合併複查留下的工單 SHALL NOT 由一般呼叫接續，否則新的章只會涵蓋清單內的檔。本機的 git 參照 `refs/speclink/recheck/<change名>` 存在，而且兩站之中任一站已有章、又有未結工單時，沒有明示合併複查的呼叫 SHALL 停下，指向 /speclink-worktree-merge。只有另一站有這種工單時也 SHALL 停下：這一站照常記下的工單會被合併技能當成複查留下的而放棄。這個參照存在而兩站都沒有工單時，那次複查已經結束：沒有明示合併複查的呼叫 SHALL 刪除參照後照常執行。

規格資料夾不在這個 checkout 時，看不出未結工單底下有沒有章：參照存在，而且兩站之中任一站有未結工單時，沒有明示合併複查的呼叫 SHALL 停下，不分那一站有沒有章。

其他沒有明示合併複查的呼叫，驗證技能的行為 SHALL 不變。工單的格式 SHALL 不變。

#### Scenario: 只檢查指定的檔

- **WHEN** 變更改過 5 個檔，合併複查呼叫的清單只有 `src/app.rs`
- **THEN** 簡報只含 `src/app.rs` 的修改，工單該輪的 Scope 只列 `src/app.rs`

#### Scenario: 乾淨時不詢問也不蓋章

- **WHEN** 合併複查沒有必修項
- **THEN** 工單保留一輪記錄，技能沒有詢問使用者、沒有執行 `speclink verify stamp`，直接回到呼叫端

#### Scenario: 有必修項時沒有帶保留的選項

- **WHEN** 合併複查找到一筆必修項
- **THEN** 技能停下詢問，選項有修正後重跑與停下，沒有帶保留蓋章

#### Scenario: 一般呼叫不接續複查留下的工單

- **WHEN** 合併複查中斷後留下工單，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，沒有新的一輪、沒有新的章

#### Scenario: 只有另一站留下複查的工單

- **WHEN** 兩站都有章，合併複查只寫完審查的工單就中斷，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，這一站沒有新的工單

#### Scenario: 清單內有合併時移除的檔

- **WHEN** 合併複查的清單含 `old.rs`，而它已不在 worktree
- **THEN** 簡報寫明 `old.rs` 在合併時被移除，並要求檢查是否還有東西用到它

#### Scenario: 另一個未封存的變更也改過同一個檔

- **WHEN** 主分支上未封存的變更 `other` 也改過 `src/app.rs`，合併複查的清單是 `src/app.rs`，凍結範圍回報的原因只有這一項
- **THEN** 技能選取候選修改的全部片段後照常派出檢查，沒有停下詢問

#### Scenario: 一般檢查的工單照常接續

- **WHEN** 合併複查因必修項停下、工單已放棄，使用者改跑一般的 /speclink-verify，第一輪留下必修項後關掉對話，再次執行 /speclink-verify
- **THEN** 技能接續那張工單，沒有要求改跑 /speclink-worktree-merge，工單沒有被放棄

#### Scenario: 一般呼叫不受影響

- **WHEN** 沒有合併複查留下的工單，使用者直接執行 /speclink-verify
- **THEN** 範圍、停頓與蓋章的行為與新增這條需求前相同

#### Scenario: 遠端專案的一般呼叫不接續複查留下的工單

- **WHEN** 規格在 Server，合併複查中斷後 review 站留下一張工單，本機的參照還在，使用者直接執行 /speclink-verify
- **THEN** 技能停下並建議重新執行 /speclink-worktree-merge，沒有讀取變更的資料檔，這一站沒有新的工單


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->