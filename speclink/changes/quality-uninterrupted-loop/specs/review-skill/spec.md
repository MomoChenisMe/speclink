## MODIFIED Requirements

### Requirement: 修復迴圈的驗證門
<!-- BEFORE: 修正需要新增任務或改變 Requirement 意圖時，以「範圍改變」結束本站，要使用者自己先跑 /speclink-ingest 再重跑 -->

使用者選擇「修正後重審」(或於 quality 時序中裁示修正)時，技能 SHALL 於修正完成後、派出下一輪 sub-agent 之前，執行建置並跑受影響範圍的測試，要求全數通過；未通過時 SHALL 先修復至全綠，不得帶著建置或測試失敗進入下一輪。受影響範圍 SHALL 依序判定：

1. 修正改到的檔案落在某個任務說明列出的路徑內時，跑該任務說明寫的驗證指令（任務原文取自 `speclink instructions apply --change <name> --json` 的 `tasks`）；
2. 任務沒涵蓋的檔案，依專案文件化的測試政策（CLAUDE.md、AGENTS.md 或 workflow config 的產出規則）選擇測試；
3. 專案未寫任何測試政策時，跑 repo 慣例的完整測試指令。

建置 SHALL 照跑，SHALL NOT 因範圍判定而略過。結果呈現 SHALL 列出本次跑了哪些測試指令、略過哪些範圍，並註明略過的範圍交由 CI 守門。

修正動到 artifact（規格、design、tasks）時，技能 SHALL 依三種情況處理：

- 只改程式碼使其符合規格：SHALL NOT 修改 artifact。
- 規格字面要修、意圖不變：主線直接修改 artifact，並在 `speclink validate <change>` 通過後才進下一輪；結果呈現 SHALL 列出改了哪幾段；下一輪的 sub-agent 簡報 SHALL 附上改過段落的原文——驗證 patch 不含 spec 目錄下的檔案，不附上則下一輪看不到修正。
- 意圖或範圍改變（修正需要新增任務，或改變某條 Requirement 的意圖）：技能 SHALL 於同一次執行內完成這筆修正，SHALL NOT 要求使用者自行執行 `/speclink-ingest` 或 `/speclink-apply`。

第三種情況的步驟 SHALL 依序為：

1. 詢問使用者之前，逐筆列出這類 finding 要新增的任務與要改的 Requirement（名稱與改成什麼）。使用者選擇修正這些 finding，即為修改的授權，SHALL NOT 再另外詢問。
2. 依 `/speclink-ingest` 更新文件、自我檢查、分析與 validate 的步驟修改 artifact，並以 `speclink validate <change>` 通過為準。
3. 依 `/speclink-apply` 的任務步驟做完這次新增的非 `[M]` 任務，逐項以 `speclink task done` 勾選；既有任務的勾選狀態 SHALL 不變。
4. 通過建置與受影響範圍的測試，才進下一輪；下一輪的簡報 SHALL 附上改過段落的原文與新增任務的原文。

遇到下列任一情況，技能 SHALL 以「範圍改變」結束本站（保留工單、不寫入新輪、不蓋章），並說明已完成什麼、還缺什麼：

- 修正有兩種以上的做法，或需要改清單以外的 Requirement，要由使用者決定；
- 修正需要使用者親手做的任務：技能 SHALL 先把它以 `[M]` 任務寫進 tasks 並做完其他選定的修正；
- 寫回 artifact、validate 或切換 schema 被拒：技能 SHALL 原文回報錯誤，SHALL NOT 改以直接編輯檔案繞過。

#### Scenario: 修正引入的編譯錯誤被驗證門攔下

- **WHEN** 修正過程改壞另一呼叫端導致專案建置失敗
- **THEN** 技能於派出下一輪 sub-agent 之前發現並修復，下一輪開始時建置與受影響範圍的測試全綠

#### Scenario: 只跑任務寫的驗證指令

- **WHEN** 修正只改了任務 2.1 說明列出的檔案，該任務說明寫明以 `cargo test -p speclink-core` 驗證
- **THEN** 技能執行建置與 `cargo test -p speclink-core`，不執行 workspace 完整測試；結果呈現列出已跑的指令與略過的其餘 package，並註明交由 CI 守門

#### Scenario: 專案未寫測試政策時跑完整測試

- **WHEN** 修正改到的檔案不在任何任務說明的路徑內，且專案的 CLAUDE.md、AGENTS.md 與 workflow config 都沒有測試政策
- **THEN** 技能執行 repo 慣例的完整測試指令，與本變更前的行為相同

#### Scenario: 規格字面修正後驗證並附上段落

- **WHEN** 使用者裁示的修正把 delta 規格某個 Scenario 的 THEN 改寫成與程式碼一致、意圖不變
- **THEN** 技能修改該 delta 規格、`speclink validate` 通過後才進下一輪，結果呈現列出改過的段落，下一輪簡報附上該段原文

#### Scenario: 需要新增任務的修正於同一次執行內完成

- **WHEN** 某筆 WARNING 的修正需要在 tasks.md 新增一項寫碼任務，使用者看過列出的任務後選擇「修正後重審」
- **THEN** 技能新增該任務、`speclink validate` 通過、實作並以 `speclink task done` 勾選它、跑過建置與受影響的測試，然後派出下一輪檢查；過程中沒有要求使用者執行其他指令

#### Scenario: 改變需求意圖的修正先列出再執行

- **WHEN** 某筆 finding 的修正需要改變一條 Requirement 的意圖
- **THEN** 結果呈現在詢問之前列出該 Requirement 的名稱與要改成什麼；使用者選擇「修正後重審」後技能才寫回 delta 規格，下一輪的簡報附上改過的段落原文

#### Scenario: 修正有兩種做法時停下來問

- **WHEN** 更新文件時發現同一筆 finding 可以改程式碼也可以改 Requirement，而列出的清單只寫了其中一種
- **THEN** 技能停下來說明兩種做法與建議，保留工單、不寫入新輪、不蓋章

#### Scenario: 修正需要手動任務時點名並停下

- **WHEN** 使用者選定三筆 finding，其中一筆需要使用者到外部服務建立帳號
- **THEN** 技能把這件事以 `[M]` 任務寫進 tasks、做完另外兩筆修正，然後以「範圍改變」結束本站並點名該任務，不替使用者勾選

#### Scenario: 寫回被拒時原文回報

- **WHEN** 變更的 schema 是 no-spec-change，修正需要改變正式規格承諾的行為，而切換 schema 因工單未結被拒
- **THEN** 技能原文回報引擎的錯誤並停下，delta 規格與 tasks 沒有被直接編輯

<!-- REMOVED-SCENARIO: 意圖改變時走範圍改變出口 -->
