# workspace-chooser Specification

## Purpose

新增 workspace 時的來源選擇流程：本機資料夾與 remote scope 兩種來源的分流、以 scopes 清單選擇取代文字輸入，以及把 checkout 綁定到 remote scope 時的驗證與 marker 寫入。本 capability 保證使用者用選的而不必背識別字串，且已帶 remote marker 的資料夾在探測時被正確分流。

## Requirements

### Requirement: scopes 清單選擇取代文字輸入

server 路徑 SHALL 呈現已登入 connections 供選擇（含就地新增並登入後回流）；選定 server 後 SHALL 以 scopes 端點回應呈現 Project 分組的 Repos 清單供單選——SHALL NOT 要求使用者手動輸入 repo 識別。無任何 membership 時 SHALL 呈現空清單與繁中說明而非錯誤。選定後 SHALL 進入 checkout 分流：略過即以 spec-only 開啟 remote 分頁。

#### Scenario: 清單選擇開出 spec-only 分頁

- **WHEN** 於 chooser 選擇已登入 server，自 scopes 清單選定一個 Project/Repo 並略過 checkout
- **THEN** handshake 成功後 remote 分頁開啟，無任何 repo 識別的手動輸入步驟


<!-- @trace
source: workspace-chooser-onboarding
updated: 2026-07-20
code:
  - Cargo.lock
  - apps/desktop/core/src/project.rs
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/connections.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src/App.tsx
  - apps/desktop/src/__tests__/App.test.tsx
  - apps/desktop/src/__tests__/projectTabs.test.tsx
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - apps/desktop/src/__tests__/remoteOpen.test.ts
  - apps/desktop/src/__tests__/serversPanel.test.tsx
  - apps/desktop/src/__tests__/session.test.ts
  - apps/desktop/src/__tests__/tabs.test.ts
  - apps/desktop/src/__tests__/workspaceChooser.test.tsx
  - apps/desktop/src/adapter/connections.ts
  - apps/desktop/src/adapter/workspace.ts
  - apps/desktop/src/components/ProjectTabs.tsx
  - apps/desktop/src/components/ServersPanel.tsx
  - apps/desktop/src/components/WorkspaceChooser.tsx
  - apps/desktop/src/i18n/messages.ts
  - apps/desktop/src/main.tsx
  - apps/desktop/src/session.ts
  - apps/desktop/src/store.ts
  - apps/desktop/src/tabs.ts
-->

---
### Requirement: checkout 綁定驗證與 marker 寫入

選擇連接 checkout 時 SHALL 先以零寫入檢查資料夾狀態：含 remote marker（`.speclink.yaml` 的 remote section）時，其 URL origin 與 repo SHALL 與所選 scope 一致；不一致 SHALL 以繁中訊息拒絕並指出 marker 指向。無 marker 時資料夾 SHALL 為 Git repository 方可繼續，非 Git repository SHALL 拒絕。檢查成功後，checkout 步驟 SHALL 顯示 Claude／Codex／Copilot／Pi／Cursor checkbox 及資料夾路徑；既有 `.speclink.yaml` 的 built-in tools SHALL 成為選取值，缺少 tools 清單時 SHALL 只依實際工具 footprint 預選且 SHALL NOT 默認 Claude；`.github/` 的存在 SHALL NOT 使 Copilot 被預選，`.pi/`、`.cursor/` 的存在 SHALL NOT 使 Pi、Cursor 被預選。至少一個 built-in 工具與 checkout 路徑齊備前，「開啟 Workspace」SHALL disabled。

提交後 Desktop SHALL 重做 marker 邊界驗證，將 built-in 選集同步至 `.speclink.yaml`，生成或更新所選工具的 Skills、剝除 `AGENTS.md`／`CLAUDE.md` 的遺留 Speclink 區塊（不生成任何指令檔），並清理未選工具的 Speclink 受管產物；custom descriptor、unknown entry、remote／spec_dir／其他設定及指令區塊外的使用者內容 SHALL 保留。無 marker checkout SHALL 寫入與 CLI Remote init 同構的 remote section，既有相符 marker checkout SHALL 仍執行同步，不得提前成功。全部同步成功後 remote locator 的 checkoutRoot SHALL 記錄該資料夾並隨分頁持久化；同步失敗時 SHALL 保持 chooser、路徑與選集供重試，SHALL NOT 建立 remote tab／session 或開始 handshake。分頁 SHALL 以最小面（tooltip）呈現已連接的 checkout 路徑。checkout 綁定 SHALL NOT 改變本階段 capability 可用性。

#### Scenario: marker 不一致拒絕

- **WHEN** 所選資料夾的 remote marker 指向不同 origin 或不同 repo
- **THEN** 唯讀檢查被拒且訊息指出 marker 指向的 origin 與 repo，磁碟內容不變，分頁不建立 checkout 關聯

#### Scenario: 無 marker 的 Git repository 先選工具再綁定

- **WHEN** 使用者選取無 marker 的 Git repository，檢查完成後勾選 Claude 與 Codex並按下「開啟 Workspace」
- **THEN** 按下前資料夾零寫入；提交成功後 `.speclink.yaml` 含兩個 built-in tools 與所選 scope 的 remote section，兩組 Skills 存在且不生成 `AGENTS.md`、`CLAUDE.md`，CLI 可進入相同 Remote 模式，且 Workspace 才開始 handshake

#### Scenario: checkout 不允許空工具選集

- **WHEN** checkout 路徑已檢查成功但 Claude、Codex、Copilot、Pi 與 Cursor 均未選取
- **THEN** 「開啟 Workspace」維持 disabled，資料夾內容不變且沒有 tab／session 建立

#### Scenario: 既有相符 marker 缺少 Skills 時補齊

- **WHEN** checkout 的 remote marker 與 scope 相符、built-in tools 為 `[codex]`，但 Codex Skills 缺少，使用者保持 Codex 選取並提交
- **THEN** 缺少的 Codex 受管產物被補齊，remote section 值不變，不建立 `speclink/`，同步成功後才開啟 Workspace

#### Scenario: 既有 checkout 從 Claude 切換為 Codex

- **WHEN** checkout 原 built-in tools 為 `[claude]`，`CLAUDE.md` 同時含 Speclink 區塊與使用者文字，使用者改為只選 Codex並提交
- **THEN** `.speclink.yaml` built-in tools 成為 `[codex]`，Codex Skills 被補齊且不生成 `AGENTS.md`，Claude Skills 與 `CLAUDE.md` 的遺留 Speclink 區塊被移除，`CLAUDE.md` 使用者文字與 remote section 保留，且不存在本機 `speclink/`

#### Scenario: 同步失敗不開啟且可重試

- **WHEN** checkout 檢查成功，但同步受管產物時遇到檔案系統寫入錯誤
- **THEN** chooser 顯示含失敗階段的單行錯誤並保留路徑與工具選集，remote tab／session／handshake 均未建立；修正檔案系統後以相同選集再次提交可收斂並開啟

#### Scenario: 勾選 Copilot 綁定 checkout

- **WHEN** 使用者選取無 marker 的 Git repository（含 `.github/workflows/ci.yml`），檢查完成後 Copilot 未被預選，使用者勾選 Claude 與 Copilot 並按下「開啟 Workspace」
- **THEN** `.speclink.yaml` 的 built-in tools 為 claude 與 copilot，`.claude/skills/` 與 `.github/skills/` 兩組 Skills 存在，`.github/workflows/ci.yml` 位元級不變，不生成 `.github/copilot-instructions.md`、`AGENTS.md`、`CLAUDE.md`

#### Scenario: 勾選 Cursor 綁定 checkout

- **WHEN** 使用者選取無 marker 的 Git repository（含 `.cursor/rules/style.mdc`），檢查完成後 Cursor 未被預選，使用者勾選 Claude 與 Cursor 並按下「開啟 Workspace」
- **THEN** `.speclink.yaml` 的 built-in tools 為 claude 與 cursor，`.claude/skills/` 與 `.cursor/skills/` 兩組 Skills 存在，`.cursor/rules/style.mdc` 位元級不變，不生成 `.cursor/agents/`、`AGENTS.md`、`CLAUDE.md`


<!-- @trace
source: add-pi-cursor-tools
updated: 2026-11-10T21:23:31+08:00
-->

---
### Requirement: remote marker 資料夾的探測分流

專案探測 SHALL 辨識 remote marker。資料夾僅含 marker 且對應 connection 已登入時，若 `.speclink.yaml` 有至少一個有效 built-in tool，Desktop SHALL 先依該選集 reconciliation，成功後才 handshake 開啟 remote tab並以呼叫端原始 path 作為 checkoutRoot；同步失敗 SHALL 顯示錯誤且不建立 session。marker 缺少有效 built-in tool 選集時 SHALL 導向 chooser 的 checkout 步驟、預填 server／scope／path 並要求明示選擇 Claude／Codex／Copilot／Pi／Cursor，不得直接開啟。無對應 connection 或未登入 SHALL 引導至 chooser 的 server 步驟並預填 server 位址。

marker 與本地 `speclink/` 並存時 SHALL 停下強制選擇，提供三個出口且皆無靜默覆蓋：「繼續本地」（以本地開啟、marker 不動）；「以 server 為準」（本地 `speclink/` 改名為帶日期備份後，資料夾轉為 checkout，完成工具 reconciliation 後開啟 remote tab，不上傳本地內容、不改動 server）；「遷移本地內容」（進入 workspace-migration 的遷移流程、目標為空 scope）。對話文案 SHALL 明說「以 server 為準」為備份後棄用本地、非合併。marker YAML 損壞 SHALL 沿 `.speclink.yaml` 既有 fail-closed 語意呈現錯誤。

「繼續本地」開出的本地分頁 SHALL 延續這個選擇：之後切回這個分頁、以快捷鍵或系統匣切換到它，以及 app 重開時（這個分頁是上次作用中的分頁，或在背景接受啟動時的路徑有效性探測），資料夾仍是本地 `speclink/` 與 marker 並存者 SHALL 照樣以本地開啟並照常計算背景分頁的待收尾數，SHALL NOT 轉錯誤態、SHALL NOT 再次停下強制選擇、SHALL NOT 發出 handshake。這個延續只適用於分頁路徑本身就是並存專案根的分頁：分頁路徑是並存專案根底下的子目錄，或探索命中的專案根不是分頁路徑時，本地分頁 SHALL 轉錯誤態，SHALL NOT 開出上層專案的內容。本地規格資料夾已不存在、只剩 marker 時，本地分頁 SHALL 照舊轉錯誤態。經「新增專案」或最近開啟清單再次開啟同一個並存資料夾時，SHALL 照舊停下強制選擇。

#### Scenario: 有工具選集的 checkout 直達 remote tab

- **WHEN** 開啟僅含 remote marker 的資料夾、built-in tools 為 `[codex]` 且對應 server 已登入
- **THEN** Desktop 先補齊或更新 Codex 受管產物，成功後不經 chooser 完成 handshake，remote tab 開啟且 checkoutRoot 為該資料夾

#### Scenario: 缺少工具選集時導向 checkout 選擇

- **WHEN** 開啟僅含 remote marker 的資料夾、tools 缺席或不含任何內建工具（claude、codex、copilot、pi、cursor），且對應 server 已登入
- **THEN** Desktop 導向 chooser checkout 步驟並預填原 path 與 scope，內建工具選集需由使用者確認，且提交成功前不建立 remote tab／session

#### Scenario: 自動補齊失敗不 handshake

- **WHEN** 有 built-in tools 的既有 checkout 在 reconciliation 時遇到檔案系統錯誤
- **THEN** Desktop 顯示帶路徑與失敗階段的錯誤，remote tab／session 不建立且不發出 handshake

#### Scenario: 並存衝突三出口

- **WHEN** 開啟同時含本地 `speclink/` 與 remote marker 的資料夾
- **THEN** 呈現強制選擇對話含三出口：繼續本地以本地開啟；以 server 為準將本地改名備份後執行工具 reconciliation 再開 remote tab且 server 內容未變；遷移本地內容進入遷移流程；無任何自動覆蓋

#### Scenario: 繼續本地的分頁切回仍以本地開啟

- **WHEN** 對同時含本地 `speclink/` 與 remote marker 的資料夾選「繼續本地」，切到另一個專案後再點回這個分頁的方塊
- **THEN** 這個分頁成為作用中並顯示本地看板，方塊沒有錯誤態，沒有出現強制選擇對話，也沒有發出 handshake

#### Scenario: 重開 app 後繼續本地的分頁不轉錯誤態

- **WHEN** 圖示列有一個「繼續本地」開出的並存資料夾分頁，關掉 app 再開；分別試這個分頁是上次作用中的分頁，與它在背景兩種情況
- **THEN** 兩種情況下這個分頁都沒有錯誤態：上次作用中時以本地看板開啟；在背景時方塊照常呈現，點下去以本地開啟

#### Scenario: 本地規格資料夾移除後切回轉錯誤態

- **WHEN** 「繼續本地」開出的分頁所在資料夾，本地 `speclink/` 被刪除、只剩 remote marker，之後切回這個分頁
- **THEN** 方塊轉為錯誤態，提示「已不是 speclink 專案」，不發出 handshake

#### Scenario: 並存專案子目錄的分頁切回轉錯誤態

- **WHEN** 「繼續本地」開出的分頁路徑是並存專案根底下的子目錄（或是巢狀專案：它的本地 `speclink/` 已刪除，而上層資料夾是並存專案），之後切回這個分頁
- **THEN** 方塊轉為錯誤態，提示「已不是 speclink 專案」，不開出上層專案的內容，不發出 handshake

#### Scenario: 再次開啟並存資料夾仍強制選擇

- **WHEN** 圖示列已有「繼續本地」開出的並存資料夾分頁，使用者再經「新增專案」選取同一個資料夾
- **THEN** Desktop 照舊停下強制選擇並呈現三出口，選擇前不切換作用中專案

#### Scenario: 壞 marker fail-closed

- **WHEN** 選取的 checkout 具有無法解析的 `.speclink.yaml`
- **THEN** Desktop 顯示解析錯誤，不修改資料夾、不建立 tab／session且不發出 handshake

#### Scenario: 只選 Copilot 的 checkout 直達 remote tab

- **WHEN** 開啟僅含 remote marker 的資料夾、built-in tools 為 `[copilot]` 且對應 server 已登入
- **THEN** Desktop 先補齊或更新 `.github/skills/` 下的 Copilot 受管產物，成功後不經 chooser 完成 handshake，remote tab 開啟且 checkoutRoot 為該資料夾

#### Scenario: 只選 Pi 的 checkout 直達 remote tab

- **WHEN** 開啟僅含 remote marker 的資料夾、built-in tools 為 `[pi]` 且對應 server 已登入
- **THEN** Desktop 先補齊或更新 `.pi/skills/` 下的 Pi 受管產物，成功後不經 chooser 完成 handshake，remote tab 開啟且 checkoutRoot 為該資料夾


<!-- @trace
source: continue-local-tab-reactivation
updated: 2026-11-24T11:24:01+08:00
-->

---
### Requirement: 最近開啟清單

「新增專案」對話框的第一步 SHALL 在「本機資料夾」與「Server」兩張來源卡下方列出最近開啟清單;零專案空狀態 SHALL 以同一份清單元件在主區列出同一筆記錄(本機條目顯示資料夾名稱與完整路徑、remote 條目帶「遠端」籤),點條目與移除的語意 SHALL 與對話框內一致,清單為空時 SHALL NOT 顯示該區段。app SHALL 於每次本機或 remote workspace 成功開啟時（經 chooser、分頁點擊、remote marker 探測或本機轉 remote）把該 workspace（locator 與顯示名）記入清單最前；同 locator 的 workspace SHALL 只保留一筆；清單 SHALL 最多保留 20 筆，超過時 SHALL 丟棄最舊的一筆。本機轉 remote 成功時 SHALL 移除該資料夾的本機條目並記入 remote 條目。記錄 SHALL 持久化於 app 本機狀態（localStorage 鍵 `speclink.recentWorkspaces`，JSON `{ version: 1, entries: [{ locator, name }] }`），SHALL NOT 寫入任何專案目錄；關閉分頁與分頁列的上限淘汰 SHALL NOT 改變記錄。

清單顯示時 SHALL 濾掉目前分頁列上已開著的 workspace（以 locator key 比對）；濾後為空時 SHALL NOT 顯示「最近開啟」區段（含標題）。本機條目 SHALL 顯示資料夾名稱與完整路徑；remote 條目 SHALL 顯示連線名稱與 workspace 顯示名（projectName/repoName），連線名稱 SHALL 自連線登錄即時查得。每筆條目 SHALL 提供移除操作(hover 才顯示的 ×),執行後 SHALL 自畫面與持久化記錄移除;remote 條目 SHALL 帶「遠端」籤。

點本機條目時 app SHALL 先探測該路徑，探測成功 SHALL 關閉 chooser 並執行與「本機資料夾」選同一路徑相同的開啟流程（既有專案直接開啟、未初始化資料夾走 init 確認、帶 remote marker 的資料夾走既有分流）；探測失敗 SHALL 把該條目轉為錯誤態並顯示錯誤原因，SHALL NOT 建立分頁或切換專案，記錄 SHALL 保留至使用者移除。點 remote 條目時 app SHALL 先驗證原 checkout 綁定仍與該 scope 一致（無 checkout 綁定的條目 SHALL 跳過此驗證），再執行與 scope 選擇流程相同的 remote 開啟；驗證或 handshake 失敗 SHALL 轉為錯誤態並顯示錯誤原因。

remote 條目的連線狀態 SHALL 於連線清單讀取成功後才判定：連線已自連線登錄移除 SHALL 以錯誤態呈現「連線已移除」，連線仍在但未登入 SHALL 以錯誤態呈現「連線已登出」，兩者 SHALL 停用開啟操作且 SHALL 保留移除操作。連線清單讀取失敗或尚未完成時 SHALL NOT 在顯示面判定為任一錯誤態，開啟操作 SHALL 維持可用；此時使用者點該條目，app SHALL 於開啟流程內以現有清單補判——連線仍解不出且該條目綁有 checkout 時 SHALL 以「連線已移除」轉錯誤態，無 checkout 綁定的條目 SHALL 照常執行 remote 開啟。錯誤態 SHALL 於 chooser 重新開啟、零專案空狀態重新出現時清除。點擊開啟失敗的錯誤態 SHALL NOT 停用該條目:使用者 SHALL 可再點一次重試,重試開始時清除該條目的錯誤態;停用開啟操作只用於連線已移除與連線已登出。

app 升級後首次啟動、localStorage 尚無最近開啟鍵時，app SHALL 以持久化分頁補種清單（最後開啟的分頁在最前）；鍵已存在（含空清單）時 SHALL NOT 補種。鍵內容為壞 JSON、version 不為 1 或形狀不識別時 SHALL 讀為空清單且 app 照常啟動；個別條目形狀不識別時 SHALL 只丟棄該條目。介面文案 SHALL 依介面語言提供：zh-TW 為「最近開啟」／「自最近開啟移除」／「連線已移除」／「連線已登出」，en 為「Recently opened」／「Remove from recently opened」／「Connection removed」／「Connection signed out」。

#### Scenario: 關閉分頁後仍列於最近開啟

- **WHEN** 使用者依序開啟本機專案 A 與 B，關閉 B 的分頁，再開啟「新增專案」
- **THEN** 第一步兩張來源卡下方顯示「最近開啟」區段，列出 B（資料夾名稱與完整路徑）且不列 A；A 與 B 的專案目錄內均無因此新增的檔案

#### Scenario: 記錄全在分頁列上時不顯示區段

- **WHEN** 最近開啟記錄只含 A 與 B，且 A、B 都在分頁列上時開啟「新增專案」
- **THEN** 第一步只顯示兩張來源卡，無「最近開啟」標題與任何條目

#### Scenario: 去重上移與上限截尾

- **WHEN** 使用者依序成功開啟多個 workspace
- **THEN** 記錄依最新在前排列、同 workspace 只留一筆、最多 20 筆

##### Example: 順序、去重與上限

| 開啟順序 | 記錄（最新在前） | 說明 |
| -------- | ---------------- | ---- |
| A, B, A | A, B | A 重複開啟只留一筆並移到最前 |
| A, B, C（B 分頁其後被關閉） | C, B, A | 關閉分頁不動記錄 |
| W1 … W21（21 個相異 workspace） | W21 … W2 | 第 21 筆記入時丟最舊的 W1 |

#### Scenario: 點本機條目直接開啟

- **WHEN** 使用者點最近開啟中的本機專案 B（資料夾仍是 speclink 專案）
- **THEN** chooser 關閉，B 的分頁出現於分頁列並成為活躍分頁，看板呈現 B 的內容，與經「本機資料夾」選同一路徑的結果一致

#### Scenario: 點未初始化資料夾的條目仍走 init 確認

- **WHEN** 使用者點最近開啟中的本機條目，而該資料夾的 speclink 骨架已被移除
- **THEN** app 顯示既有的初始化確認對話框，未經確認前不寫入該資料夾

#### Scenario: 點 remote 條目以原綁定開啟

- **WHEN** 使用者點最近開啟中的 remote 條目（連線仍已登入、原本綁有本機 checkout）
- **THEN** app 以同一 connection、同一 Project／Repo 與同一 checkout 資料夾開啟 remote workspace，分頁列出現該 workspace 並成為活躍分頁，chooser 關閉

#### Scenario: 本機資料夾已消失時轉錯誤態

- **WHEN** 最近開啟中本機專案 B 的資料夾已被刪除，使用者點該條目
- **THEN** 該條目顯示錯誤標記與單行錯誤原因，chooser 保持開啟，分頁列與活躍專案不變；條目仍在清單中，直到使用者以移除操作清除

#### Scenario: remote 連線已移除時直接呈現錯誤態

- **WHEN** 最近開啟中 remote 條目所屬的連線已自「伺服器」頁移除，使用者開啟「新增專案」
- **THEN** 該條目以錯誤態呈現「連線已移除」（en 為「Connection removed」），開啟操作停用，移除操作仍可用

#### Scenario: remote 連線已登出時停用開啟

- **WHEN** 最近開啟中 remote 條目所屬的連線仍在連線登錄但已登出，使用者開啟「新增專案」
- **THEN** 該條目以錯誤態呈現「連線已登出」（en 為「Connection signed out」），開啟操作停用，移除操作仍可用

#### Scenario: 連線清單讀取失敗時不判定錯誤態

- **WHEN** 開啟「新增專案」時連線清單讀取失敗（清單保持為空）
- **THEN** remote 條目 SHALL NOT 呈現「連線已移除」或「連線已登出」，開啟操作維持可用

#### Scenario: 清單未就緒時點條目由開啟流程補判

- **WHEN** 連線清單尚未讀到（讀取失敗或仍在進行中），使用者點一個綁有 checkout 的 remote 條目
- **THEN** 該條目以「連線已移除」轉錯誤態，SHALL NOT 建立分頁；同一情況下點無 checkout 綁定的 remote 條目 SHALL 照常以原 connection 與 scope 開啟

#### Scenario: 點 remote 條目時原 checkout 已失效

- **WHEN** 最近開啟中 remote 條目的 checkout 資料夾已被刪除，使用者點該條目
- **THEN** 該條目顯示錯誤標記與單行錯誤原因，SHALL NOT 建立分頁或切換專案，移除操作仍可用

#### Scenario: 移除條目後重啟不再出現

- **WHEN** 使用者對最近開啟中的條目執行移除，再重啟 app 並開啟「新增專案」
- **THEN** 該條目不再出現於清單，其餘條目順序不變

#### Scenario: 升級後首次啟動自分頁補種

- **WHEN** localStorage 存有分頁 A、B（依序開啟）而無最近開啟鍵時啟動新版 app，隨後關閉 A 的分頁並開啟「新增專案」
- **THEN** 最近開啟列出 A；持久化記錄為 B、A（最新在前）；再次重啟不會重複補種

#### Scenario: 壞資料歸零且不補種

- **WHEN** localStorage 的最近開啟鍵被手改為無法解析的內容後啟動 app
- **THEN** app 照常啟動、不崩潰、不彈錯誤；「新增專案」第一步無「最近開啟」區段；下一次成功開啟 workspace 後該鍵寫回 version 1 的合法內容且只含這一筆

#### Scenario: 零專案空狀態列出同一份最近開啟

- **WHEN** app 於零專案狀態啟動,最近開啟記錄含本機專案 B 與 remote 專案 R
- **THEN** 主區空狀態的「最近開啟」卡列出 B(資料夾名稱與完整路徑)與 R(連線名稱與 Project/Repo 顯示名、「遠端」籤),點 B 即以與對話框本機條目相同的流程開啟,× 移除後持久化記錄同步移除;記錄為空時空狀態不顯示「最近開啟」區段


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 新增專案的來源分流

Desktop 的所有開啟入口(圖示列「＋」、零專案空狀態的「新增專案」與「連線 Server」、macOS 原生選單的「開啟專案…」)SHALL 匯流至單一「新增專案」對話框:第一步 SHALL 分流「本機資料夾」與「Server」兩張可選取的來源卡,選取後頁尾主要鈕才可按——本機為「選擇資料夾…」、Server 為「下一步」,未選取時主要鈕 SHALL 停用;「連線 Server」入口 SHALL 直接進入 Server 步驟;伺服器頁籤入口 SHALL 預選該 server 直達 scope 選擇步驟。本機路徑 SHALL 沿用既有資料夾選擇、專案探測與初始化流程且行為不變。步驟 2–4(Server、Project/Repo、checkout)SHALL 以整列可點的單選列呈現,選定資料與既有流程一致。對話框標題 SHALL 為「新增專案」(en「New project」),使用者可見文案 SHALL NOT 出現「Workspace」。

#### Scenario: 選取來源卡後才可按主要鈕

- **WHEN** 開啟「新增專案」對話框尚未選取來源卡
- **THEN** 頁尾主要鈕停用;選取「本機資料夾」後主要鈕為「選擇資料夾…」,按下即開原生資料夾選擇器;改選「Server」後主要鈕為「下一步」,按下進入 Server 步驟

#### Scenario: 本機開啟行為不變

- **WHEN** 經對話框選擇本機資料夾開啟既有 speclink 專案
- **THEN** 專案方塊建立與看板呈現與改版前一致;未初始化資料夾仍走既有初始化確認流程

#### Scenario: 空狀態的連線 Server 直達 Server 步驟

- **WHEN** 零專案空狀態按「連線 Server」
- **THEN** 對話框開啟並直接呈現 Server 步驟(已登入連線的單選列與「新增 Server」),步驟條顯示第 2 步

<!-- @trace
source: desktop-shell-redesign
updated: 2026-10-09T12:33:58+08:00
-->

---
### Requirement: 資料夾的 remote 設定以伺服器根比對與寫入

Desktop 比對資料夾的 remote marker（`.speclink.yaml` 的 remote section）與連線時 SHALL 比伺服器根（client-protocol「伺服器根由連線網址得出」），寫入 marker 時 SHALL 保留伺服器根的路徑前綴。

- 連接 checkout 的零寫入檢查與提交後的重做：marker 的 url 的伺服器根 SHALL 與所選連線的伺服器根相同。同一主機而路徑前綴不同 SHALL 視為不一致並以繁中訊息拒絕，訊息指出 marker 指向的伺服器根與 repo。
- 無 marker 的 checkout 寫入的 remote section：url SHALL 是 `<所選連線的伺服器根>/api/speclink/v1/projects/<專案代號>`。
- 開啟含 remote marker 的資料夾時，Desktop SHALL 以 marker 的伺服器根找已登入的連線；找不到時，帶入新增連線表單的位址 SHALL 是 marker 的伺服器根。
- marker 的專案代號是 url 在伺服器根之後 `/api/speclink/v1/projects/` 的下一段，做百分比解碼。解碼後的代號 SHALL 是可以原樣接進請求網址的單一路徑區段：是 `.` 或 `..`、含 `/`、反斜線、`?`、`#`、`%` 或控制字元，或不是有效的 UTF-8 時，Desktop SHALL NOT 以這個 marker 連線或寫入，並 SHALL 顯示單行繁中訊息。理由：Desktop 把代號原樣接進請求網址。含 `/` 或 `..` 的代號會讓請求離開 marker 的伺服器根；解碼後仍含 `%` 的代號（例如編碼兩次的 `..`）會被 HTTP 用戶端或 Server 再解碼一次，`?` 與 `#` 會截斷路徑，請求送到的就不是 marker 寫的專案。

Server 掛在網域根時，上述比對的結果與寫入的 url SHALL 與沒有這條需求時相同。

#### Scenario: 同主機不同前綴的 marker 被拒絕

- **WHEN** 所選連線的伺服器根是 `https://host.example.com/team`，資料夾的 remote marker 的 url 是 `https://host.example.com/other/api/speclink/v1/projects/acme`
- **THEN** 唯讀檢查被拒，訊息指出 marker 指向 `https://host.example.com/other` 與它的 repo；磁碟內容不變

#### Scenario: 寫入的 marker 帶路徑前綴

- **WHEN** 所選連線的伺服器根是 `https://host.example.com/team`，使用者把無 marker 的 Git repository 連接到專案 acme 的 repo erp 並提交
- **THEN** `.speclink.yaml` 的 remote section 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme`、repo 是 erp；在這個資料夾執行 `speclink auth status` 使用同一組登入憑證

#### Scenario: 開啟帶前綴 marker 的資料夾對到已登入的連線

- **WHEN** 已登入的連線的伺服器根是 `https://host.example.com/team`，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme` 的資料夾
- **THEN** Desktop 以這個連線開啟專案 acme，沒有顯示尚未登入

#### Scenario: 專案代號解碼後離開伺服器根的 marker 被拒絕

- **WHEN** 伺服器根是 `https://host.example.com/team` 的連線已登入，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/..%2F..%2F..%2F..%2F..%2Fother` 的資料夾
- **THEN** Desktop 顯示開啟失敗的訊息；沒有以任何連線開啟，沒有送出帶憑證的請求，磁碟內容不變

#### Scenario: 解碼後不能原樣接進請求網址的專案代號被拒絕

- **WHEN** 伺服器根是 `https://host.example.com/team` 的連線已登入，使用者開啟一個資料夾，它的 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/` 後面接下表「url 裡的代號」欄的內容
- **THEN** 「結果」欄是「拒絕」的每一列：Desktop 顯示開啟失敗的訊息，沒有以任何連線開啟，沒有送出帶憑證的請求，磁碟內容不變。「結果」欄是「接受」的每一列：Desktop 以這個連線開啟「解碼後」欄的專案

##### Example: 專案代號的判定

| url 裡的代號 | 解碼後 | 結果 | 說明 |
| ------------ | ------ | ---- | ---- |
| `acme` | `acme` | 接受 | 一般的代號 |
| `caf%C3%A9` | `café` | 接受 | 非 ASCII 的文字照常可用 |
| `..%2F..%2Fother` | `../../other` | 拒絕 | 含 `/` |
| `%252e%252e` | `%2e%2e` | 拒絕 | 編碼兩次的 `..`，解碼後仍含 `%` |
| `50%25` | `50%` | 拒絕 | 含 `%` |
| `acme%3Fx` | `acme?x` | 拒絕 | 含 `?` |
| `acme%23x` | `acme#x` | 拒絕 | 含 `#` |
| `a%5Cb` | `a\b` | 拒絕 | 含反斜線 |
| `a%0Ab` | `a`、換行、`b` | 拒絕 | 含控制字元 |
| `%FF` | 不是有效的 UTF-8 | 拒絕 | 解碼失敗 |

#### Scenario: 沒有對應的連線時預填 marker 的伺服器根

- **WHEN** 只有伺服器根是 `https://host.example.com` 的連線已登入，使用者開啟 remote marker 的 url 是 `https://host.example.com/team/api/speclink/v1/projects/acme` 的資料夾
- **THEN** 工作區選擇器開在新增連線，位址欄預填 `https://host.example.com/team`；沒有以 `https://host.example.com` 的連線開啟

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: 最近開啟的本機專案給 Speclink Herd 讀

Speclink Desktop SHALL 把最近開啟清單裡的本機資料夾寫成 app 設定資料夾裡的 `recent-projects.json`，讓同一台電腦上的 Speclink Herd 列出來。內容是 JSON `{ version: 1, projects: [路徑] }`，順序和清單相同，最近開啟的在前。

- 本機的項目 SHALL 寫它的資料夾；遠端而且綁有本機資料夾的 SHALL 寫那個資料夾；沒有本機資料夾的 SHALL NOT 寫
- 檔案 SHALL NOT 包含連線、帳號、憑證或遠端專案的名稱
- 清單改變時與每次打開 app 時 SHALL 更新；內容沒有改變時 SHALL NOT 重寫
- 這個檔案只是副本：app SHALL NOT 從它讀回清單，寫不進去時 SHALL NOT 影響最近開啟清單，也 SHALL NOT 跳出錯誤

#### Scenario: 開啟專案後

- **WHEN** 使用者在 Speclink Desktop 開啟 `/work/mobile-app`，再開啟 `/work/infra`
- **THEN** 檔案裡依序是 `/work/infra`、`/work/mobile-app`

#### Scenario: 移除一筆

- **WHEN** 使用者自最近開啟移除 `/work/infra`
- **THEN** 檔案裡只剩 `/work/mobile-app`

#### Scenario: 遠端專案

- **WHEN** 最近開啟有兩個遠端專案，一個綁有 `/work/acme-api`，另一個沒有本機資料夾
- **THEN** 檔案裡有 `/work/acme-api`，沒有另一個，也看不出伺服器的位址

#### Scenario: 更新 app 之後第一次打開

- **WHEN** 使用者從沒有這個檔案的版本更新上來並打開 Speclink Desktop
- **THEN** 不必再開啟任何專案，檔案就已經有原本的清單

#### Scenario: 寫不進去

- **WHEN** 設定資料夾不能寫入，使用者開啟 `/work/mobile-app`
- **THEN** 專案照常開啟，最近開啟清單也有它，畫面沒有錯誤

<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->