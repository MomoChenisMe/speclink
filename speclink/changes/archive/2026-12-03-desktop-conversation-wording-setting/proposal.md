## Why

對話用語的設定（conversation，白話或技術）在前一個變更 conversation-wording-setting 做出來之後，只能用 CLI 改。不寫程式的人（PO、PM）管理專案設定時用的是 Desktop，他們需要在設定頁直接看到並切換這個選項。

這是討論 non-engineer-stages 結論的第二個變更（cut 2），建在 conversation-wording-setting 之上。

在安裝版 Desktop 實測時發現：把對話用語切到「技術」再切回「白話」，設定檔會多出一行空行，每來回一次就多一行。CLI 的 workflow-config set、context、rules、review、subagent-model 也一樣（新增時補了空行，移除時沒收掉）。使用者決定在這個變更裡一起修，讓「新增再移除」回到原文。

品質關卡第一輪另外發現兩個「存檔改到使用者沒有改的列」的問題，使用者決定一起修：沒改選的無效值在設定檔被別人改過時會讓存檔被拒；遠端專案存一次產出政策，伺服器設定裡的 worktree: true 會被移除（既有問題）。

## What Changes

- **產出政策卡多一列「對話用語」**：位置在 Desktop 專案設定「工作流程」組的「產出流程」頁、產出政策卡內，spec_locale 列之後、tdd 列之前。列右側是下拉，兩個選項：「白話」與「技術」（英文介面是 Plain 與 Technical）。
- **讀寫沿用產出政策既有的路徑**：載入時反映設定檔的 conversation；存檔時「技術」寫成 conversation: technical，「白話」移除該鍵（設回預設即移除鍵，和其他政策欄位一致）。
- **本機與遠端專案都顯示**：遠端專案的值來自伺服器的流程設定文件，儲存帶版本比對；衝突對照表多一列；沒有寫入權的角色唯讀。
- **設定檔的值不在合法值內時**：下拉顯示原值並帶無效標註與提示，不自動改寫（沿用 locale 下拉的既有呈現）。
- **取代前一個變更的暫時做法**：前一個變更讓 Desktop 存檔時「原樣帶回」設定檔的值；這次改成帶畫面上的值。
- **移除設定後不再留下多餘的空行**：speclink/config.yaml 的寫入移除鍵或區塊時，一併收掉因此多出來的一行空行（被移除段的前後一行都是空行，或在檔案開頭、結尾緊鄰空行時）。適用於 CLI 的五個寫入子指令、Desktop 設定頁的各頁儲存與 remote 模式的寫入。
- **沒有改的列不被存檔改動**：locale、spec_locale、對話用語三列的值不在合法值內而使用者沒有改選時，存檔沿用設定檔在寫入當下的值，不寫回頁面載入時的值、不因此被拒。遠端專案儲存產出政策時不改動伺服器設定的 worktree。
- **寫入產出政策的內部呼叫改成整組傳遞**：本機與遠端兩個呼叫都以一個物件接整組政策欄位，之後加欄位不用再改呼叫的參數。
- **同批更新文件**：設定說明（中英兩版）補一句「Desktop 的哪一頁可以改」。現有的文件截圖沒有任何一張拍到產出政策卡，所以不重拍截圖。

### 目標使用者與使用情境

- 團隊裡的 PO、PM 與專案負責人：在 Desktop 專案設定決定這個專案的 AI 對話用白話還是技術用語。
- 透過 AI agent 開發的開發者：不必記 CLI 指令也能切換。
- 對應的階段：專案設定；影響全部技能的對話（規則本身在前一個變更）。

### CLI、設定欄位與技能

- CLI：不新增、不變更任何指令、旗標、stdin 與 exit code。寫入的檔案內容有一處改變：移除鍵或區塊時一併收掉多出來的一行空行（見「相容性影響」）。
- 設定欄位：不新增。讀寫的是前一個變更新增的 speclink/config.yaml 的 conversation（預設 plain）。
- 技能與 Agent 指令：不影響。改這個設定不需要重新產生技能檔（技能在執行時才讀設定）。

### 相容性影響

- CLI 的人眼與 --json 輸出都不變。
- 寫出的 speclink/config.yaml 刻意變更：移除鍵或區塊後少一行空行；--dry-run 的 diff 因此可能多一行以 `-` 開頭的空行。以位元比對移除後檔案內容的既有測試若因此改變，同批刻意更新。
- 已經累積多行空行的既有設定檔不會被自動整理：只有被移除段緊鄰的那一行會收掉。
- Desktop 前後端之間的內部介面：設定快照多一個 conversation 欄位；寫入產出政策的兩個呼叫改成以一個 fields 物件接整組欄位。前後端一起出版，沒有對外契約。
- Desktop 存檔的兩處行為刻意變更：沒改選的無效值在設定檔被別人改過時，以前存檔被拒，現在成功並保留別人的值；遠端專案存檔以前會移除伺服器設定的 worktree 鍵，現在不動它。
- 既有使用者不需要遷移：沒設定的專案，下拉顯示「白話」。

### 三種形態

- 本機 repo：可用。讀寫 speclink/config.yaml。
- 連到遠端的專案（Desktop 的遠端 workspace）：可用。讀寫伺服器的流程設定文件，帶版本比對；衝突、離線、認證失效沿用產出政策卡既有的處理。
- 沒有本機規格檔的內嵌宿主：對話用語列不適用。Desktop 不是內嵌宿主的一部分；宿主用前一個變更提供的 dispatch 讀寫同一個欄位，畫面由宿主自己做。空行的收法在引擎的同一個改寫裡，宿主經 dispatch 寫入時同樣套用。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-config`: 產出流程頁的產出政策卡多一列「對話用語」下拉（兩個選項、存檔語意、未知值呈現、遠端專案的衝突對照與唯讀）；切到技術再切回白話後設定檔回到原狀；「設定頁政策下拉的未知值顯性呈現」與對話用語列補上「沒改選無效值時存檔不動該鍵」；「產出政策的 worktree 開關」補上「remote 工作區存檔不動 worktree 鍵」。
- `workflow-config`: 新增需求「移除鍵或區塊時收掉多出來的空行」；「workflow-config set 政策欄位寫入」「workflow-config review 寫入」「workflow-config subagent-model 寫入」三條需求的「空行逐位元保留」加上這個例外。

掃描結果：相關的既有規格是 desktop-config（設定頁的版面與讀寫）、workflow-config（欄位本身，前一個變更已改）、ui-copy-vocabulary 與 speclink/LANGUAGE.md（介面用詞；「對話用語」「白話」「技術」三個詞由前一個變更加入）。原本只有 desktop-config 的需求要改；實測發現的空行問題落在 workflow-config 的寫入需求，所以 workflow-config 也要改。

## Impact

- Affected specs: desktop-config、workflow-config
- Affected crates／apps：apps/desktop（前端、speclink-desktop-core、Tauri 殼）；speclink-core（speclink/config.yaml 的文字手術）
- Affected code:
  - Modified:
    - apps/desktop/core/src/settings.rs
    - apps/desktop/src-tauri/src/lib.rs
    - apps/desktop/src-tauri/src/remote.rs
    - apps/desktop/src/adapter/workspace.ts
    - apps/desktop/src/views/project-settings/useProjectSettings.ts
    - apps/desktop/src/views/project-settings/WorkflowPage.tsx
    - apps/desktop/src/views/project-settings/parts.tsx
    - apps/desktop/src/i18n/messages.ts
    - apps/desktop/src/__tests__/projectSettingsView.test.tsx
    - apps/desktop/src/__tests__/remoteDataSource.test.ts
    - apps/desktop/src/__tests__/session.test.ts
    - docs/configuration.md
    - docs/configuration.zh-TW.md
    - crates/engine/speclink-core/src/workspace/config.rs
    - crates/engine/speclink-core/src/workspace/config/tests.rs
    - crates/adapters/speclink-cli/tests/it/workflow_config.rs
    - crates/engine/speclink-core/src/workspace/init.rs（init 範本常數開放給 crate 內的測試使用）
  - New: (none)
  - Removed: (none)
