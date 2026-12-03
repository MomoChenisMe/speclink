# desktop-config Specification

## Purpose

桌面 app 的專案與設定管理面：執行期切換專案 root、未初始化或未啟用的資料夾經確認後補齊、專案分頁列存於 app 本機，以及設定頁對工作流政策、專案說明與產出規則兩層設定的圖形化讀寫。本 capability 保證設定寫入前先做解析驗證、失敗明確浮出，政策下拉遇到未知值時顯性呈現而非靜默改寫，且介面語言支援 zh-TW 與 en。

## Requirements

### Requirement: 執行期切換專案 root

桌面 app SHALL 提供「開啟專案」操作：經原生資料夾選擇器選定目錄後，app SHALL 以該目錄為起點向上探索 speclink 專案根（與啟動時的探索語意一致），命中即於執行期切換專案 root——看板、已封存與設定頁 SHALL 全數改為呈現新專案內容，SHALL NOT 要求重啟；頂欄分頁列 SHALL 以 active 分頁標示目前專案（root 目錄名）。開啟失敗（路徑不存在或不可讀）時 app SHALL 顯示單行錯誤訊息並維持原專案不變。

#### Scenario: 選定既有專案後全視圖切換

- **WHEN** 使用者於專案 A 中經「開啟專案」選定含 speclink/ 的專案 B 根目錄
- **THEN** 看板顯示專案 B 的 change、分頁列新增專案 B 的分頁並標示為 active，過程中 app 未重啟，且專案 A 與 B 的檔案內容均未被此操作改動

#### Scenario: 自子目錄向上探索至專案根

- **WHEN** 使用者選定專案 B 根目錄下的子目錄（子目錄本身不含 speclink/）
- **THEN** app 切換至向上探索命中的專案 B 根目錄，行為與直接選定專案根一致

#### Scenario: 開啟失敗維持原專案

- **WHEN** 使用者嘗試開啟一個已被刪除或不可讀的路徑
- **THEN** app 顯示單行錯誤訊息，目前專案與畫面內容維持不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 未初始化目錄經確認後自動初始化

所選目錄向上探索未命中任何 speclink 專案時，app SHALL NOT 逕行寫入，而 SHALL 顯示初始化確認對話框（含 AI 工具多選 claude／codex／copilot／pi／cursor，預設只勾選 claude；說明文字寫明會建立 `speclink/`）。使用者確認後 app SHALL 執行與 speclink init 等效的初始化（speclink/ 骨架含 specs/、changes/archive/ 與 config.yaml、專案根的 .speclink.yaml 記錄所選 tools、為每個所選工具生成 skills 檔），隨即切換至該專案；使用者取消時 app SHALL 維持原專案，且目標目錄 SHALL NOT 產生任何寫入。初始化失敗時 app SHALL 顯示單行錯誤訊息且 SHALL NOT 切換 root。

#### Scenario: 確認後初始化並切入新專案

- **WHEN** 使用者選定不含任何 speclink 標記的空目錄，於確認對話框保持預設（claude）並確認
- **THEN** 該目錄產生 speclink/（含 specs/、changes/archive/、config.yaml）、.speclink.yaml（tools 含 claude）與 .claude/skills/ 技能檔，不產生 openspec/ 與 CLAUDE.md，且 app 切換至該專案並於看板顯示空清單

#### Scenario: 勾選 codex 時生成對應工具檔

- **WHEN** 使用者於確認對話框加勾 codex 後確認
- **THEN** 目標目錄除 claude 對應檔案外，另產生 .agents/skills/ 技能檔而無 AGENTS.md，.speclink.yaml 的 tools 同時記錄 claude 與 codex

#### Scenario: 取消初始化則零寫入

- **WHEN** 使用者於確認對話框取消
- **THEN** app 維持原專案，所選目錄內容與選擇前完全相同（無任何新檔案或目錄）

#### Scenario: 勾選 copilot 時生成對應工具檔

- **WHEN** 使用者於確認對話框加勾 copilot 後確認
- **THEN** 目標目錄除 claude 對應檔案外，另產生 .github/skills/ 技能檔，不產生 .github/copilot-instructions.md、AGENTS.md，.speclink.yaml 的 tools 同時記錄 claude 與 copilot

#### Scenario: 勾選 pi 與 cursor 時生成對應工具檔

- **WHEN** 使用者於確認對話框加勾 pi 與 cursor 後確認
- **THEN** 目標目錄除 claude 對應檔案外，另產生 .pi/skills/ 與 .cursor/skills/ 技能檔，不產生 .cursor/agents/、.cursor/rules/、AGENTS.md，.speclink.yaml 的 tools 依 claude、pi、cursor 記錄


<!-- @trace
source: add-pi-cursor-tools
updated: 2026-11-10T21:23:31+08:00
-->

---
### Requirement: 專案分頁列存於 app 本機

app SHALL 以圖示列的專案方塊呈現目前開著的專案(每個專案一個 32px 方塊,內容為顯示名首字母;上限 10 個):開著的專案 SHALL 跨啟動持久化於 app 本機狀態(含順序與最後作用中專案),SHALL NOT 寫入任何專案目錄。點擊方塊 SHALL 以該 locator 執行與「開啟專案」相同的切換語意;同一專案再次開啟 SHALL 去重並移至既有方塊;關閉專案(標題列「⋯」或方塊右鍵選單的「關閉專案」)SHALL 將其自持久化清單移除,但 SHALL NOT 改變最近開啟記錄(曾開啟過的專案由 workspace-chooser 的「最近開啟清單」需求另行記憶,專案方塊 SHALL NOT 作為唯一的最近開啟記憶)。方塊 SHALL NOT 顯示待收尾數或其他計數徽章——待收尾狀態由看板欄位計數與系統匣面板分區計數承載。方塊 hover SHALL 以提示顯示完整顯示名與路徑(remote 專案顯示 checkout 路徑,無 checkout 時顯示連線與 Project/Repo)。方塊指向已不存在的路徑時 SHALL 以錯誤態呈現(方塊角落紅點、提示附錯誤原因),點擊 SHALL 開啟含錯誤訊息與「自專案列移除」的選單,SHALL NOT 切換專案;背景 local 專案 SHALL 於 app 啟動時各探測一次路徑有效性,失效即轉錯誤態。remote 專案離線或需重新登入時方塊角落 SHALL 為琥珀點。無任何專案時 app SHALL 不渲染專案欄,主區 SHALL 顯示「開啟一個專案開始」空狀態(字標、標題、說明、「新增專案」與「連線 Server」兩鈕、最近開啟卡)而非空看板。app SHALL 支援 Ctrl+Tab 循環切換與 Ctrl+1..9 直達第 N 個專案。

#### Scenario: 成功開啟後記入分頁並去重上移

- **WHEN** 使用者依序開啟專案 A、B,再次開啟專案 A
- **THEN** 圖示列僅含 A、B 各一個方塊且 A 為作用中(teal 底白字),A 與 B 的專案目錄內均無因此新增的檔案;重啟 app 後圖示列還原為相同內容與順序

#### Scenario: 點擊分頁切換專案

- **WHEN** 使用者於專案 A 為作用中時點擊專案 B 的方塊(或按 Ctrl+Tab 循環至 B)
- **THEN** 看板、已封存、規格、手冊與專案設定頁改為呈現專案 B 內容,B 的方塊轉為作用中、左側標題列與麵包屑的專案名改為 B,行為與經「開啟專案」選定 B 一致

#### Scenario: 分頁不顯示計數徽章

- **WHEN** 圖示列含專案 A(作用中,2 個已就緒變更與 1 份已結論未轉出討論)與背景專案 B
- **THEN** A 與 B 的方塊均只顯示首字母與必要的角落狀態點,無任何計數徽章或待收尾數 hover 說明

#### Scenario: 分頁路徑已消失時轉錯誤態

- **WHEN** 圖示列中專案 B 的目錄已被刪除,使用者點擊該方塊
- **THEN** 該方塊呈現錯誤態(角落紅點),點擊彈出選單首列為單行錯誤訊息、其後只有「自專案列移除」,app 維持原專案;執行移除後該方塊自圖示列與持久化清單消失

#### Scenario: 方塊提示顯示全名與路徑

- **WHEN** 滑鼠停在本機專案 B 的方塊上;另停在無 checkout 的 remote 專案 R 的方塊上
- **THEN** 前者提示顯示 B 的顯示名與完整路徑;後者顯示 R 的顯示名與連線名稱加 Project/Repo

#### Scenario: 零分頁時顯示空狀態引導頁

- **WHEN** app 於無任何持久化專案的狀態下啟動(如首次使用)
- **THEN** 左側只有圖示列(品牌標記、「＋」、設定),無專案欄;主區置中顯示字標、「開啟一個專案開始」標題、說明(含「資料夾還沒有 speclink/ 時會先問你要不要初始化」)、「新增專案」與「連線 Server」兩鈕,而非空白看板


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 設定頁圖形化讀寫兩層設定

設定 SHALL 拆分為兩種模式：**專案設定**（跟隨 active 專案，自專案欄底部「專案設定」進入）與**應用程式設定**（與任何專案無關，自圖示列齒輪進入）。兩種模式 SHALL 以左側分類欄取代頁簽：點分類即切換主區為該分類的單一頁，分類欄 SHALL 記住上次所在分類；每頁 SHALL 以共用設定零件排版——24px 頁標題＋灰字說明＋右側頁級動作、14px 小標＋16px 圓角卡、卡內一列一筆細線分隔（左標籤與說明、右控制項）、列右側下拉。

專案設定的分類欄 SHALL 分兩組，組名與分類名一律用概念名、SHALL NOT 用設定檔檔名（與應用程式設定的分類欄相同）：「工作流程」組依序為專案說明、產出規則、品質關卡、產出流程，其中「品質關卡」是上層分類，底下依序有「審查規則」「子代理模型」兩個子項；「專案」組為 AI 工具；預設落在專案說明。上層分類「品質關卡」SHALL 與其他分類項同一外觀（含圖示），點擊 SHALL 開啟審查規則頁，其本身 SHALL NOT 顯示選中底色——選中底色只落在子項上；子項 SHALL 沒有圖示、高 28px，文字左緣與上層分類的文字左緣對齊，選中與 hover 的配色與其他分類項相同；子項 SHALL 永遠展開，SHALL NOT 提供收合。設定檔的路徑只出現在各頁頁標題下的等寬註記。

- **專案說明**頁 SHALL 含專案說明卡、**產出規則**頁 SHALL 含產出規則卡（行為見需求「設定頁編輯專案說明與產出規則」）。
- **審查規則**頁 SHALL 含預設清單卡與專案規則卡（行為見需求「設定頁編輯審查規則」）。
- **子代理模型**頁 SHALL 含「各站使用的模型」卡與「自訂清單」卡（行為見需求「設定頁編輯子代理模型」）。
- **產出流程**頁 SHALL 含「產出政策」卡——locale、spec_locale（列右側下拉）與 tdd、audit、worktree（列右側開關）——與「產出流程」卡（行為見需求「產出流程頁」）。
- **AI 工具**頁（頁標題「AI 工具」，頁標題下等寬註記 `.speclink.yaml · tools`）SHALL 含「AI 工具」卡——內建工具 claude／codex／copilot／pi／cursor 每個一列附開關，自訂工具描述子原樣呈現為不可編輯列；SHALL NOT 含「設定檔」卡或「檔案」列。

應用程式設定的分類欄 SHALL 為「應用程式」組：一般、更新、CLI、伺服器，其後為「關於」組：關於 Speclink（行為見 desktop-app 需求「關於頁」）；預設落在一般；零專案時 SHALL 照常可進入且分類欄照常呈現。

- **一般**頁 SHALL 含「語言與外觀」卡（顯示語言列、外觀列；行為見需求「UI 介面語言支援 zh-TW 與 en」「外觀偏好」）與「鍵盤快捷鍵」卡，並 SHALL 以頁標題下的註記說明其內容僅存於此裝置、不寫入版本庫；SHALL NOT 含軟體更新卡與 CLI 指令卡。
- **更新**頁行為見 desktop-app 需求「桌面自動更新」「更新日誌彈窗」。
- **CLI**頁行為見 desktop-app 需求「安裝 CLI 指令到 PATH」。
- **伺服器**頁行為見 desktop-connections 需求「伺服器管理最小面」。

應用程式設定的同一個設定列 SHALL 只出現在一個分類頁，SHALL NOT 在其他分類頁重複。

專案設定每頁的頁標題下 SHALL 以等寬字註記對應檔案路徑與鍵（如 `speclink/config.yaml · context`）。讀取時未設定的欄位 SHALL 呈現為預設值狀態；寫入時 SHALL 僅代換目標鍵——未觸及的鍵（remote、spec_dir、自訂工具描述子等）SHALL 原樣保留；政策欄位設回預設值時 SHALL 移除該鍵而非寫入明值。tools 寫入成功後 app SHALL 同步技能檔（新選工具生成、取消工具清理殘留）。自訂工具描述子 SHALL 寫入後保留。任一層設定檔解析失敗時，分類欄中掛該檔的分類項（config.yaml 掛專案說明、產出規則、審查規則、子代理模型、產出流程，上層分類「品質關卡」SHALL NOT 掛；.speclink.yaml 掛 AI 工具）SHALL 帶警示點、頁內 SHALL 浮出解析失敗說明且該頁表單 SHALL 停用；應用程式設定 SHALL NOT 受任何專案設定檔解析失敗影響。

遠端 workspace 為 active 專案時，專案設定的分類欄 SHALL 只有「工作流程」組（專案說明、產出規則、品質關卡及其子項審查規則與子代理模型、產出流程；無「專案」組與 AI 工具——tools 屬本機 checkout 概念），五頁內容來自 server 的 policy 文件，頁標題下的註記 SHALL 以等寬字顯示 policy revision；鍵保留語意與本地一致（未觸及鍵原樣保留、設回預設移除鍵）。儲存 SHALL 帶 expected revision；收到 revision 衝突時 SHALL 原樣保留使用者輸入並於頁頂浮出逐欄位對照（server 現值｜我的輸入），僅提供「以 server 版重載」與「檢視後以最新 revision 重新提交」兩出口——SHALL NOT 提供未經對照的強制覆寫。policy 寫入權為假（reader）時五頁 SHALL 唯讀、儲存停用附繁中角色說明。應用程式設定不受 active 專案種類影響。

#### Scenario: 兩種設定模式與預設分類

- **WHEN** 使用者於 local 專案分別點專案欄「專案設定」與圖示列齒輪
- **THEN** 專案設定的分類欄為「工作流程」組（專案說明、產出規則、品質關卡及其子項審查規則與子代理模型、產出流程）與「專案」組（AI 工具），組名與分類名都不含檔名，預設在專案說明頁（頁標題下等寬註記 `speclink/config.yaml · context`）；切到產出流程頁見產出政策卡與產出流程卡、切到 AI 工具頁見頁標題「AI 工具」、等寬註記 `.speclink.yaml · tools` 與 AI 工具卡，沒有檔案列；應用程式設定的分類欄為「應用程式」組（一般、更新、CLI、伺服器）與「關於」組（關於 Speclink），預設在一般頁（含語言與外觀、鍵盤快捷鍵兩卡與「僅存於此裝置」註記，無軟體更新卡與 CLI 指令卡）

#### Scenario: 點上層分類開審查規則頁

- **WHEN** 使用者於 local 專案的專案設定點分類欄「品質關卡」，再點「子代理模型」，接著點「專案說明」
- **THEN** 第一次點擊後主區為審查規則頁，選中底色落在「審查規則」子項、「品質關卡」沒有選中底色；第二次點擊後主區為子代理模型頁、選中底色移到「子代理模型」子項；第三次點擊後兩個子項仍展開在「品質關卡」之下、都沒有圖示

#### Scenario: 遠端專案的專案設定分類

- **WHEN** active 專案為遠端 workspace 且使用者具 policy 寫入權，開啟專案設定修改產出流程頁的產出政策並儲存
- **THEN** 分類欄只有專案說明、產出規則、品質關卡（子項審查規則、子代理模型）、產出流程（頁標題下等寬顯示 policy revision），儲存成功後 revision 前進，server 端 config 反映新政策且未觸及鍵原樣保留

#### Scenario: 遠端儲存遇 revision 衝突

- **WHEN** 兩個 client 同時編輯同一 scope 的 policy，後儲存者收到 revision 衝突
- **THEN** 後儲存者的輸入原樣保留，頁頂浮出 server 現值與我的輸入的逐欄位對照，可選以 server 版重載或以最新 revision 重新提交；無任何未經對照的強制覆寫路徑

#### Scenario: reader 唯讀

- **WHEN** role 為 reader 的使用者於遠端專案開啟專案設定
- **THEN** 五頁呈現現值但唯讀，儲存停用並附角色說明

#### Scenario: 寫入政策欄位且未觸及鍵原樣保留

- **WHEN** config.yaml 原含 rules 區塊與 context 文字，使用者於產出流程頁將 tdd 開關切為開啟並儲存
- **THEN** 重新讀取 config.yaml 可見 tdd: true，且 rules 與 context 內容與寫入前逐字元一致

#### Scenario: 設回預設值即移除鍵

- **WHEN** config.yaml 原含 locale: tw，使用者於產出流程頁將 locale 改回「未設定（English）」並儲存
- **THEN** 重新讀取 config.yaml 已無 locale 鍵，且引擎解析該檔的有效 locale 為預設 English

##### Example: 政策欄位寫入效果

| 操作前檔案狀態 | 表單操作 | 寫入後檔案效果 |
| -------------- | -------- | -------------- |
| 無 tdd 鍵 | tdd 切開啟 | 新增 tdd: true |
| tdd: true | tdd 切關閉 | tdd 鍵被移除（預設即 false） |
| locale: tw、含 rules 區塊 | spec_locale 選 auto | 新增 spec_locale: auto，locale 與 rules 原樣保留 |

#### Scenario: tools 變更後技能同步

- **WHEN** .speclink.yaml 原 tools 僅 claude，使用者於 AI 工具頁開啟 codex 的開關並儲存
- **THEN** .speclink.yaml 的 tools 記錄 claude 與 codex，且專案根新增 .agents/skills/ 技能檔而無 AGENTS.md

#### Scenario: 加選與取消 copilot 後技能同步

- **WHEN** .speclink.yaml 原 tools 僅 claude，使用者開啟 copilot 並儲存，之後再關閉 copilot 並儲存
- **THEN** 第一次儲存後 tools 記錄 claude 與 copilot、專案根新增 .github/skills/ 技能檔；第二次儲存後 tools 僅含 claude，.github/skills/ 下 speclink- 前綴目錄全數移除，.github/ 下其他檔案位元級不變

#### Scenario: 加選與取消 pi 後技能同步

- **WHEN** .speclink.yaml 原 tools 僅 codex，使用者開啟 pi 並儲存，之後再關閉 pi 並儲存
- **THEN** 第一次儲存後 tools 記錄 codex 與 pi、專案根新增 .pi/skills/ 技能檔；第二次儲存後 tools 僅含 codex，.pi/skills/ 下 speclink- 前綴目錄全數移除，.agents/skills/ 下的 Codex 技能檔仍在

#### Scenario: 自訂工具描述子原樣保留

- **WHEN** .speclink.yaml 的 tools 含一個自訂描述子物件，使用者於 AI 工具頁變更內建工具開關並儲存
- **THEN** 寫入後的 tools 清單仍含該描述子且欄位內容不變，頁內將其呈現為不可編輯列

#### Scenario: 解析失敗分類級警示

- **WHEN** config.yaml 被外部改壞為無法解析，使用者開啟專案設定
- **THEN** 分類欄的專案說明、產出規則、審查規則、子代理模型、產出流程五項帶警示點，上層分類「品質關卡」不帶；進入任一頁可見解析失敗說明，產出政策卡表單與專案說明、產出規則、審查規則、子代理模型四頁的編輯鈕停用；應用程式設定的顯示語言列仍可正常使用


<!-- @trace
source: desktop-subagent-model-page
updated: 2026-11-10T23:06:26+08:00
-->

---
### Requirement: 設定寫入具解析驗證且失敗浮出

設定頁載入 SHALL 區分「檔案缺席或欄位未設定」與「檔案存在但解析失敗」：後者 SHALL 於設定頁顯示警告並停用該檔對應表單，app SHALL NOT 對解析失敗的檔案執行寫入。寫入流程 SHALL 於寫檔前驗證新內容可被對應設定解析器解析且目標欄位值正確，寫檔後 SHALL 回讀再次驗證；任一驗證失敗 SHALL 顯示指明檔案與階段的單行錯誤訊息，且磁碟上的檔案 SHALL 維持原內容——SHALL NOT 留下不可解析的設定檔。

#### Scenario: 解析失敗的檔案拒絕寫入

- **WHEN** 使用者手動將 config.yaml 改壞（YAML 語法錯誤）後開啟設定頁
- **THEN** 設定頁對該檔顯示解析失敗警告、對應表單停用，且儲存操作不可對該檔執行

#### Scenario: 寫入驗證失敗檔案不變

- **WHEN** 設定寫入流程於寫檔前驗證未通過
- **THEN** app 顯示指明檔案與失敗階段的單行錯誤訊息，磁碟上該檔內容與操作前逐字元一致


<!-- @trace
source: desktop-config-multiproject
updated: 2026-07-07
code:
  - CLAUDE.md
  - Cargo.lock
  - apps/desktop/core/Cargo.toml
  - apps/desktop/core/src/lib.rs
  - apps/desktop/core/src/project.rs
  - apps/desktop/core/src/settings.rs
  - apps/desktop/package.json
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/capabilities/default.json
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src/App.tsx
  - apps/desktop/src/__tests__/App.test.tsx
  - apps/desktop/src/__tests__/locale.test.ts
  - apps/desktop/src/__tests__/messages.test.ts
  - apps/desktop/src/__tests__/projectTabs.test.tsx
  - apps/desktop/src/__tests__/settingsView.test.tsx
  - apps/desktop/src/__tests__/tabs.test.ts
  - apps/desktop/src/__tests__/workspace.test.ts
  - apps/desktop/src/adapter/workspace.ts
  - apps/desktop/src/components/ProjectTabs.tsx
  - apps/desktop/src/i18n/locale.ts
  - apps/desktop/src/i18n/messages.ts
  - apps/desktop/src/i18n/runtime.ts
  - apps/desktop/src/main.tsx
  - apps/desktop/src/store.ts
  - apps/desktop/src/tabs.ts
  - apps/desktop/src/views/SettingsView.tsx
  - crates/speclink-core/src/config.rs
  - package-lock.json
  - packages/ui/package.json
  - packages/ui/src/__tests__/archivedList.test.tsx
  - packages/ui/src/__tests__/changeListItem.test.tsx
  - packages/ui/src/__tests__/components.test.tsx
  - packages/ui/src/__tests__/discussionColumn.test.tsx
  - packages/ui/src/__tests__/discussionDrawer.test.tsx
  - packages/ui/src/__tests__/i18n.test.tsx
  - packages/ui/src/__tests__/kanban.test.tsx
  - packages/ui/src/__tests__/richDrawer.test.tsx
  - packages/ui/src/__tests__/taskList.test.tsx
  - packages/ui/src/__tests__/ui.test.tsx
  - packages/ui/src/components/ArchivedList.tsx
  - packages/ui/src/components/ChangeBoard.tsx
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/components/ChangeList.tsx
  - packages/ui/src/components/ChangeListItem.tsx
  - packages/ui/src/components/DetailDrawer.tsx
  - packages/ui/src/components/DiscussionColumn.tsx
  - packages/ui/src/components/DiscussionDrawer.tsx
  - packages/ui/src/components/DocumentViewer.tsx
  - packages/ui/src/components/KanbanBoard.tsx
  - packages/ui/src/components/Markdown.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/components/TaskList.tsx
  - packages/ui/src/components/ui/checkbox.tsx
  - packages/ui/src/components/ui/select.tsx
  - packages/ui/src/components/ui/tooltip.tsx
  - packages/ui/src/i18n.tsx
  - packages/ui/src/index.ts
  - packages/ui/src/stage.ts
-->

---
### Requirement: UI 介面語言支援 zh-TW 與 en

app 的 UI 介面語言 SHALL 支援 zh-TW 與 en:未設定偏好時 SHALL 跟隨系統語言(系統語言以 zh 開頭判為 zh-TW,其餘判為 en);應用程式設定「一般」頁的「顯示語言」列 SHALL 提供「跟隨系統／zh-TW／en」三選下拉,切換 SHALL 即時對全介面生效並持久化於 app 本機;macOS 的原生選單列 SHALL 同樣跟隨 UI 語言,切換時 SHALL 立即重建。UI 語言偏好與 config.yaml 的 locale(AI artifacts 產出語言)SHALL 互不影響。兩語言字典的 key 集合 SHALL 相等;查無 key 時 SHALL 顯示 key 本身而非另一語言的字串。

#### Scenario: 未設定偏好時跟隨系統語言

- **WHEN** app 於 UI 語言偏好未設定的狀態下啟動
- **THEN** 系統語言以 zh 開頭時全介面(含 macOS 選單列)呈現 zh-TW,否則呈現 en

##### Example: 系統語言判定

| 系統語言 | UI 語言 |
| -------- | ------- |
| zh-TW | zh-TW |
| zh-CN | zh-TW |
| en-US | en |
| ja-JP | en |

#### Scenario: 手動切換即時生效並持久化

- **WHEN** 使用者於一般頁的顯示語言列將 UI 語言由 zh-TW 切為 en
- **THEN** 全介面(標題列、圖示列、專案欄、看板、對話框、macOS 選單列)即時改為英文,重啟 app 後仍為英文,且 config.yaml 內容未被此操作改動

#### Scenario: UI 語言與 artifacts 產出語言互不影響

- **WHEN** config.yaml 設定 locale: tw,使用者將 UI 語言切為 en
- **THEN** UI 呈現英文,而 config.yaml 的 locale 仍為 tw(引擎產出 artifacts 的語言政策不受 UI 語言影響)


<!-- @trace
source: desktop-about-page
updated: 2026-10-12T09:12:54+08:00
-->

---
### Requirement: 設定頁編輯專案說明與產出規則


專案設定的「專案說明」頁與「產出規則」頁各 SHALL 呈現一張卡，各頁預設唯讀、各持編輯態——一頁進入編輯 SHALL NOT 影響另一頁的唯讀呈現與可用性。專案說明唯讀 SHALL 以 markdown 渲染呈現 context 全文，SHALL NOT 收合（專案說明自成一頁，收合只會藏起該頁唯一的內容）；未設定時 SHALL 顯示空狀態提示。產出規則唯讀 SHALL 僅列出有條目的 artifact 鍵，鍵名為小節標題、條目為清單。各頁頁標題右側的編輯鈕 SHALL 切換該頁為編輯態並將按鈕列改為取消與儲存（儲存鈕標示 ⌘S／Ctrl+S，該快捷鍵於編輯器內與頁內皆 SHALL 觸發儲存）。兩頁 SHALL 共用同一個程式碼編輯器元件：行號、自動換行、配色取自設計 token、底部狀態列（模式、自動換行、第 N 行第 M 欄）。專案說明為 markdown 模式（標題、行內 code、連結、強調上色），頁標題右側另 SHALL 有「編輯／預覽」分段切換：預覽以共用 Markdown 元件渲染目前草稿，切回編輯 SHALL 保留草稿與游標；儲存 SHALL 把編輯器內容原樣寫入 context——SHALL NOT 去除頭尾空白、SHALL NOT 增刪檔尾換行、SHALL NOT 改動縮排（全為空白時仍視為清空）。產出規則 SHALL 以活躍 schema 的 artifact id 為固定鍵各渲染一張小卡（等寬鍵名＋即時的「N 條」計數）內含純文字模式編輯器，SHALL NOT 提供自由鍵輸入；一行即一條規則，行序 SHALL 即為寫入檔案的條目順序（亦即指令注入順序）。產出規則儲存時 SHALL 逐行去除頭尾空白，空行 SHALL NOT 寫入；專案說明清空儲存 SHALL 移除 context 鍵，某鍵編輯器清空 SHALL 移除該 artifact 鍵，全部鍵皆空 SHALL 移除 rules 鍵。專案說明頁儲存 SHALL 僅寫入 context、產出規則頁儲存 SHALL 僅寫入 rules——各頁儲存 SHALL NOT 改動另一頁對應的鍵。取消 SHALL 還原該頁唯讀呈現且 SHALL NOT 寫入檔案。寫入 SHALL 經與政策欄位相同的雙重解析驗證流程；序列化 SHALL 為以 YAML 保留字元（反引號、at 符號等）開頭的條目自動加引號——寫出檔案 SHALL 可被引擎解析且條目值逐字元還原。config.yaml 解析失敗時，兩頁 SHALL 依分類的解析失敗呈現停用編輯（見需求「設定頁圖形化讀寫兩層設定」）。

#### Scenario: 唯讀優先與各頁獨立編輯

- **WHEN** 使用者開啟專案設定的專案說明頁
- **THEN** 專案說明以 markdown 渲染唯讀（超長時仍呈現全文、無「顯示更多」）；點頁標題右側的編輯後內容卡換成帶行號的 markdown 編輯器、按鈕列為「編輯／預覽」切換、取消與儲存 ⌘S；切到產出規則頁，該頁維持唯讀、只列有條目的鍵，且仍可獨立進入自身的編輯態

#### Scenario: 各頁儲存僅寫對應鍵

- **WHEN** config.yaml 原含 context 與 rules，使用者僅於產出規則頁進入編輯、修改後儲存
- **THEN** 重新讀取 config.yaml 的 rules 依編輯更新，而 context 值與寫入前逐字元一致

#### Scenario: 編輯專案說明並儲存

- **WHEN** 使用者於專案說明頁進入編輯，於編輯器輸入多行 markdown（含兩層縮排的清單與檔尾換行）並按 ⌘S
- **THEN** 重新讀取 config.yaml 解析出的 context 值與輸入逐字元一致（縮排與檔尾換行皆保留）、其餘鍵原樣保留，該頁回唯讀並渲染新內容，重開專案設定呈現同一文字

#### Scenario: 以保留字元開頭的規則條目寫入後仍可解析

- **WHEN** 使用者於產出規則頁某鍵編輯器新增一行以 YAML 保留字元開頭的規則並儲存
- **THEN** 寫出的 config.yaml 可被引擎解析（必要引號由寫入自動加上）、該條目值逐字元還原，整份工作流政策未退回預設

##### Example: 保留字元條目自動加引號

- **GIVEN** rules 原含 proposal 節一條「提案必須列出影響的 crates」
- **WHEN** 於 tasks 編輯器新增一行「@完成後執行全部測試」並儲存
- **THEN** 重讀 config.yaml 可解析，rules 的 tasks 節含值「@完成後執行全部測試」（逐字元一致），proposal 節與 schema 等其餘鍵原樣保留

#### Scenario: 清空即移除鍵

- **WHEN** 使用者於專案說明頁清空編輯器全部行並儲存，再於產出規則頁清空某鍵編輯器並儲存
- **THEN** 重新讀取 config.yaml 已無 context 鍵與該 artifact 鍵；其餘鍵原樣保留

##### Example: 鍵移除語意

| 操作前檔案狀態 | 編輯操作 | 寫入後檔案效果 |
| -------------- | -------- | -------------- |
| context: 舊說明、rules 含 tasks 兩行 | 專案說明頁清空並儲存 | context 鍵被移除，rules.tasks 原樣保留 |
| rules 含 proposal 與 tasks 兩節 | 產出規則頁清空 tasks 編輯器並儲存 | rules 僅餘 proposal 節 |
| rules 僅含 tasks 一節 | 產出規則頁清空該編輯器並儲存 | rules 鍵整個被移除 |

#### Scenario: 行序即寫入順序

- **WHEN** 使用者於產出規則頁某鍵編輯器將第二行搬至第一行並儲存
- **THEN** 重新讀取 config.yaml 該節條目順序對調，後續該 artifact 的指令注入依新順序呈現規則

##### Example: 行對調

- **GIVEN** tasks 節依序含條目「先寫失敗測試」「更新文件」
- **WHEN** 於 tasks 編輯器將「更新文件」一行搬到「先寫失敗測試」之前並儲存
- **THEN** config.yaml 的 tasks 節依序為「更新文件」「先寫失敗測試」

#### Scenario: 固定鍵分節不可自由輸入

- **WHEN** 使用者於使用 spec-driven schema 的專案進入產出規則頁的編輯
- **THEN** 編輯器小卡恰為 proposal、design、specs、tasks 四個固定鍵各一（各帶「N 條」計數），介面不提供自由新增分節鍵的輸入；回唯讀後僅有條目的鍵被列出

#### Scenario: 取消放棄編輯

- **WHEN** 使用者於專案說明頁進入編輯、修改內容後點取消
- **THEN** 該頁還原為編輯前的唯讀呈現，config.yaml 逐字元未變，且產出規則頁全程不受影響

#### Scenario: 解析失敗停用編輯

- **WHEN** config.yaml 被外部改壞為無法解析後使用者開啟專案設定
- **THEN** 專案說明頁與產出規則頁浮出解析失敗說明、編輯鈕停用，不提供任何寫入途徑

#### Scenario: 編輯與預覽切換保留草稿

- **WHEN** 使用者於專案說明頁編輯中輸入三行草稿、切到「預覽」再切回「編輯」
- **THEN** 預覽以 markdown 渲染該三行；切回後編輯器內容仍為該三行且游標位置不變；期間 config.yaml 未被寫入

#### Scenario: 產出規則條數即時計數

- **WHEN** 使用者於產出規則頁的 tasks 編輯器有兩行規則與一個空行，再新增一行
- **THEN** tasks 小卡的計數由「2 條」變為「3 條」（空行不計）；儲存後 config.yaml 的 tasks 節恰為三條


<!-- @trace
source: desktop-settings-editors
updated: 2026-10-11T21:42:42+08:00
-->

---
### Requirement: 設定頁政策下拉的未知值顯性呈現

專案設定產出流程頁的 locale 與 spec_locale 下拉（local 與遠端專案皆適用）在儲存值非空且不在合法選項集（locale：tw／ja／en；spec_locale：tw／ja／en／auto）時，SHALL 於下拉顯示該原始值並帶無效標註與警示樣式，且該欄位下方 SHALL 顯示引導改選合法代碼的提示文字；SHALL NOT 呈現為空白，SHALL NOT 於讀取時自動清空或改寫儲存值（寫入嚴格、讀取寬容）。使用者改選合法選項並儲存後，SHALL 以所選代碼覆蓋原值，下拉 SHALL 恢復正常呈現且提示文字 SHALL 消失。儲存值為空（未設定）或在合法選項集內時，本需求 SHALL NOT 改變既有呈現。

使用者沒有改選該下拉就儲存時（畫面上仍是那個無效的原值），存檔 SHALL NOT 改動該鍵：寫入 SHALL 沿用設定檔（遠端專案為 server 的 policy 文件）在寫入當下的值。該值在頁面載入後被別人改過時，SHALL 保留別人改後的值，SHALL NOT 寫回頁面載入時的無效值，SHALL NOT 因該下拉拒絕儲存。

#### Scenario: 未知儲存值顯性呈現且不被改寫

- **WHEN** 專案的 locale 儲存值為「繁體中文」（合法選項集外的字串），使用者開啟專案設定的產出流程頁
- **THEN** locale 下拉顯示「繁體中文」並帶無效標註與警示樣式，欄位下方出現改選合法代碼的提示文字；未執行任何儲存動作前，儲存端的值仍為「繁體中文」

#### Scenario: 改選合法代碼即修復

- **WHEN** 於上述狀態，使用者將 locale 下拉改選 tw 並儲存
- **THEN** 儲存端的 locale 值成為 tw，下拉正常顯示 tw 選項，無效標註與提示文字消失

#### Scenario: 合法值與未設定不受影響

- **WHEN** 專案的 locale 儲存值為 tw、spec_locale 未設定，使用者開啟專案設定的產出流程頁
- **THEN** locale 下拉正常顯示 tw、spec_locale 顯示未設定預設狀態，無任何無效標註或提示文字

#### Scenario: 沒改選未知值時存檔不動該鍵

- **WHEN** 頁面載入時設定檔的 locale 與 spec_locale 依下表，使用者不改這兩個下拉、把 tdd 切開啟並儲存；儲存當下設定檔的值依下表
- **THEN** 儲存成功，沒有值域錯誤；設定檔的 locale 與 spec_locale 依下表「寫入後」欄，並新增 tdd: true

##### Example: 沒改選時沿用寫入當下的值

| 頁面載入時 | 儲存當下的設定檔 | 寫入後 |
| ---------- | ---------------- | ------ |
| locale: 繁體中文 | locale: 繁體中文 | locale: 繁體中文 逐字元不變 |
| locale: 繁體中文 | locale: ja（別人改過） | locale: ja 逐字元不變 |
| spec_locale: zh | 沒有 spec_locale 鍵（別人移除了） | 仍然沒有 spec_locale 鍵 |


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 未啟用資料夾經確認後補齊啟用

所選目錄向上探索命中 workspace、store mode 為本地檔案、且該 workspace root 不存在 `.speclink.yaml` 時，app SHALL 判定為未啟用 speclink，SHALL NOT 逕行寫入亦 SHALL NOT 直接以既有專案開啟，而 SHALL 顯示啟用確認對話框（含 AI 工具多選 claude／codex／copilot／pi／cursor，預設只勾選 claude；文案為啟用語意，遵循 LANGUAGE.md、不出現工程詞）。規格資料夾為舊佈局的 `openspec/` 時，對話框 SHALL 另寫明確認後資料夾會改名為 `speclink/`、之後 OpenSpec CLI 讀不到這個專案。判定與寫入 SHALL 錨定向上命中的 workspace root，而非使用者所選的子目錄。

使用者確認後 app SHALL 經引擎的工作區補齊入口執行啟用（必要時先把 `openspec/` 匯入為 `speclink/`、補骨架缺件、專案根 `.speclink.yaml` 記錄所選 tools、為每個所選工具生成 skills 檔，不生成指令檔），既有規格文件的內容 SHALL 不被改寫，隨即切換至該專案；使用者取消時 app SHALL 維持原專案，目標目錄 SHALL NOT 產生任何寫入。啟用失敗（包含因有其他 worktree 或未提交修改而拒絕匯入）時 app SHALL 顯示單行錯誤訊息說明原因且 SHALL NOT 切換 root。`.speclink.yaml` 存在的專案 SHALL 照舊直接開啟，SHALL NOT 出現啟用對話框；向上探索完全未命中的目錄 SHALL 照舊走初始化確認流程。

#### Scenario: OpenSpec 專案確認啟用後匯入並切入

- **WHEN** 使用者選定含 openspec/（內有既有規格文件）但無 .speclink.yaml、已 commit 的資料夾，啟用確認對話框寫明資料夾會改名為 speclink/，使用者保持預設（claude）並確認
- **THEN** openspec/ 改名為 speclink/、內容位元級不變，專案根產生 .speclink.yaml（tools 含 claude）與 .claude/skills/ 技能檔、不產生 CLAUDE.md，app 切換至該專案並於看板呈現既有內容

#### Scenario: 取消啟用則零寫入

- **WHEN** 使用者於啟用確認對話框取消
- **THEN** app 維持原專案，所選資料夾內容與選擇前完全相同

#### Scenario: 已啟用專案不出現啟用對話框

- **WHEN** 使用者選定專案根含 .speclink.yaml 的資料夾開啟
- **THEN** app 直接開啟該專案進看板，無啟用對話框

#### Scenario: 子目錄開啟錨定專案根

- **WHEN** 使用者選定未啟用專案的子目錄開啟並確認啟用
- **THEN** .speclink.yaml 與工具檔產生於向上命中的專案根，app 切入該根

#### Scenario: 既有工作流設定不被覆蓋

- **WHEN** 未啟用資料夾的 openspec/config.yaml 已存在且含使用者自訂政策，使用者確認啟用
- **THEN** 匯入後 speclink/config.yaml 與原檔位元級相同，僅補齊其餘缺件

#### Scenario: 啟用時勾選 copilot

- **WHEN** 使用者選定含 openspec/ 但無 .speclink.yaml、已 commit 的資料夾，於啟用確認對話框改為只勾 copilot 並確認
- **THEN** 專案根產生 .speclink.yaml（tools 僅含 copilot）與 .github/skills/ 技能檔，不產生 .claude/、.agents/、CLAUDE.md、AGENTS.md，speclink/ 內既有文件與原 openspec/ 位元級相同

#### Scenario: 啟用時勾選 cursor

- **WHEN** 使用者選定含 openspec/ 與 .cursor/rules/、但無 .speclink.yaml、已 commit 的資料夾，於啟用確認對話框改為只勾 cursor 並確認
- **THEN** 專案根產生 .speclink.yaml（tools 僅含 cursor）與 .cursor/skills/ 技能檔，.cursor/rules/ 下既有檔案位元級不變，不產生 .claude/、.agents/、CLAUDE.md、AGENTS.md

#### Scenario: 有未提交修改時啟用失敗

- **WHEN** 使用者選定的 OpenSpec 資料夾中 openspec/ 有未提交修改，於啟用確認對話框確認
- **THEN** app 顯示單行錯誤說明 openspec/ 有未提交修改，維持原專案，所選資料夾內容不變


<!-- @trace
source: add-pi-cursor-tools
updated: 2026-11-10T21:23:31+08:00
-->

---
### Requirement: 產出政策的 worktree 開關

local workspace 的產出流程頁產出政策卡 SHALL 顯示 worktree 開關（列右側開關），文案於 zh-TW 與 en 介面語言下均直出「worktree」一詞（LANGUAGE.md 明文例外）。存檔 SHALL 以開關的畫面實值寫入 speclink/config.yaml 的 worktree 鍵（汰換「UI 無此欄位時恆回填原值」的保值行為），寫入成功後 SHALL 觸發與 CLI workflow-config set 同一技能足跡同步；設定頁載入時 SHALL 反映 config 現值。由開改關存檔且存在活躍 linked worktree 時，SHALL 拒絕寫入並浮出擋下訊息——列出各活躍 worktree 的 change 名、分支與路徑，提示先執行 worktree-merge 收尾——config 維持不變。remote 工作區的設定頁 SHALL NOT 顯示此開關。

remote 工作區儲存產出政策時 SHALL NOT 改變 server 的 policy 文件的 worktree 值：畫面沒有這個開關，寫入 SHALL 沿用該文件在寫入當下的值。文件含 worktree: true 時該行 SHALL 逐字元不變；文件沒有 worktree 鍵時 SHALL NOT 新增。文件明寫 worktree: false 時，寫入 SHALL 移除該行——與其他政策欄位「設回預設值即移除鍵」同一語意，生效的值仍是關閉。

#### Scenario: 開關顯示且存檔生效

- **WHEN** local workspace 於產出流程頁將 worktree 開關切為開啟並存檔
- **THEN** speclink/config.yaml 的 worktree 鍵為 true，技能足跡出現兩顆 worktree 技能，設定頁重新載入後開關維持開啟

#### Scenario: 關閉遇活躍 worktree 浮出擋下

- **WHEN** 存在活躍 linked worktree 時於設定頁將 worktree 開關切為關閉並存檔
- **THEN** 存檔失敗浮出，訊息列出各 worktree 的 change 名、分支與路徑及先收尾的指引，speclink/config.yaml 不變，開關回復為開啟

#### Scenario: CLI 先行寫入後設定頁不吃鍵

- **WHEN** 以 CLI 將 worktree 設為 true 後，開啟設定頁再存檔
- **THEN** 設定頁載入時開關即呈現開啟，存檔後 speclink/config.yaml 的 worktree 鍵維持 true

#### Scenario: remote 工作區不顯示開關

- **WHEN** remote 工作區開啟產出流程頁的產出政策卡
- **THEN** 不顯示 worktree 開關，其餘政策欄位照常

#### Scenario: remote 工作區存檔不動 worktree 鍵

- **WHEN** server 的 policy 文件含 worktree: true，使用者於 remote 工作區把 tdd 切開啟並儲存產出政策
- **THEN** 儲存成功；server 的 policy 文件仍含 worktree: true，該行逐字元不變，並新增 tdd: true

#### Scenario: remote 工作區存檔收掉明寫的 worktree: false

- **GIVEN** server 的 policy 文件含 worktree: false
- **WHEN** 使用者於 remote 工作區把 tdd 切開啟並儲存產出政策
- **THEN** 儲存成功；server 的 policy 文件新增 tdd: true，不再含 worktree 鍵（生效的值仍是關閉）


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 產出流程的切換寫入

產出流程頁的產出流程卡 SHALL 提供下拉切換專案 schema：選定後把 schema 鍵寫入 speclink/config.yaml，寫入 SHALL 複用引擎的 byte-preserving setter（set_workflow_schema_text）——其餘內容逐位元組保留、無法解析的文件拒寫。local 模式直寫檔案；remote 模式 SHALL 走既有 revision 守門的 config 寫入通道，revision 落後時顯性失敗。切換成功後產出規則分節的固定鍵 SHALL 隨新 schema 的 artifact 圖更新——例外：產出規則正在編輯中時，編輯面 SHALL 凍結在開編輯當下的分節（草稿不因換集而丟棄或清空），固定鍵於該次編輯儲存或取消後才跟上；編輯期間換入的新固定鍵其既有規則 SHALL 在儲存時原樣保留。

#### Scenario: 切換寫入且其餘內容保留
- **WHEN** 使用者把專案 schema 從 spec-driven 切到自訂 schema
- **THEN** config.yaml 的 schema 鍵更新為該名稱，檔內其餘既有內容逐位元組不變，產出規則分節改列新 schema 的 artifact id

#### Scenario: 壞檔拒寫顯性失敗
- **WHEN** config.yaml 無法解析且使用者嘗試切換
- **THEN** 寫入被拒、錯誤浮出於表單，檔案一個位元組不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 產出流程的客製 fork

產出流程頁的產出流程卡 SHALL 提供 fork 動作（僅 local 模式顯示）：把選中的 schema 複製到專案 speclink/schemas/ 下，複用引擎既有的 fork 函式（複本名為引擎預設 <source>-custom，不收自訂名）；成功後清單 SHALL 即時反映新的專案層 schema。同名跨層時 fork 動作 SHALL 只出現在引擎解析會命中的那一層（project→user→內建的第一命中，含壞檔——引擎的層命中只看檔案存在）：被 shadow 的清單項不提供 fork，避免複製到前層內容。remote 模式 SHALL 不顯示 fork 動作。

#### Scenario: fork 產出專案層複本
- **WHEN** 使用者在 local 模式對 spec-driven 按下 fork
- **THEN** speclink/schemas/spec-driven-custom/ 建立（schema.yaml 與 templates 目錄），清單新增該專案層項目

#### Scenario: remote 模式無 fork 入口
- **WHEN** 工作區連線 remote store 且使用者開啟產出流程頁
- **THEN** 介面不出現 fork 動作


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 產出流程的建立

產出流程頁的產出流程卡 SHALL 提供建立動作（僅 local 模式顯示）：收 kebab-case 名稱，呼叫引擎既有的 init_schema 在專案 speclink/schemas/ 下產出預設骨架（schema.yaml 與 templates/ 內每個 artifact 的範本檔）；成功後清單 SHALL 即時反映新的專案層 schema。名稱驗證 SHALL 由引擎承擔（前端不重複規則）：名稱不合法或目標已存在時 SHALL 浮出引擎的錯誤訊息且磁碟不變。建立 SHALL NOT 提供 artifact 佈局輸入——骨架佈局用引擎預設，內容客製交外部編輯器。remote 模式 SHALL 不顯示建立動作。

#### Scenario: 建立產出專案層骨架
- **WHEN** 使用者在 local 模式輸入名稱 my-flow 並送出建立
- **THEN** speclink/schemas/my-flow/ 建立（schema.yaml 與 templates/ 內引擎預設 artifact 的範本檔），清單新增該專案層項目

#### Scenario: 不合法名稱顯性失敗
- **WHEN** 使用者輸入非 kebab-case 名稱（如 My Flow）並送出建立
- **THEN** 引擎的名稱錯誤訊息浮出於表單，speclink/schemas/ 無任何新目錄

##### Example: 建立輸入與結果
| 輸入名稱 | 結果 |
|----------|------|
| my-flow | speclink/schemas/my-flow/ 骨架建立，清單新增專案層項目 |
| My Flow | 拒絕：引擎 kebab-case 錯誤浮出，磁碟不變 |
| my-flow（已存在） | 拒絕：引擎 already exists 錯誤浮出，磁碟不變 |

#### Scenario: remote 模式無建立入口
- **WHEN** 工作區連線 remote store 且使用者開啟產出流程頁
- **THEN** 介面不出現建立動作


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 產出流程的編輯入口

產出流程頁的清單項 SHALL 對有磁碟路徑的 schema（專案層與 user 層）提供「開啟所在資料夾」動作（僅 local 模式顯示）：按下後在系統檔案管理器顯示該 schema 的目錄（schema.yaml 與 templates/ 所在處），內容編輯交外部編輯器。內建 schema（內嵌於程式、無磁碟檔案）SHALL 不顯示此動作。快照的每個清單項 SHALL 帶其 schema 目錄的絕對路徑（內建為空）——user 層路徑由快照組裝端解析，前端不自行拼路徑。remote 模式 SHALL 不顯示此動作。

#### Scenario: 專案層項目開啟所在資料夾
- **WHEN** 使用者在 local 模式對建立出的專案層 schema 按下開啟所在資料夾
- **THEN** 系統檔案管理器顯示 speclink/schemas/<name>/ 目錄

#### Scenario: 內建項無編輯入口
- **WHEN** 使用者在 local 模式檢視內建 spec-driven 的清單項
- **THEN** 該項不出現開啟所在資料夾動作


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 產出流程的刪除

產出流程頁的產出流程卡 SHALL 對專案層項目提供刪除動作（僅 local 模式顯示；內建無檔案、user 層跨專案共用，均不提供）：按下 SHALL 先開確認對話框，取消 SHALL 零變動；確認後移除專案 speclink/schemas/<name>/ 整個目錄，成功後清單 SHALL 即時反映。刪除目標 SHALL 由名稱固定解析為專案層目錄（不接受任意路徑）。config 的 schema 鍵正指著的 schema（使用中）SHALL 拒刪並浮出顯性錯誤、磁碟不變。remote 模式 SHALL 不顯示刪除動作。

#### Scenario: 刪除經確認後移除專案層目錄
- **WHEN** 使用者對非使用中的專案層 schema 按刪除並在確認對話框按下確認
- **THEN** speclink/schemas/<name>/ 整個目錄移除，清單不再列出該項

#### Scenario: 取消確認零變動
- **WHEN** 使用者按刪除後在確認對話框取消
- **THEN** 磁碟與清單皆無任何變動

#### Scenario: 使用中的 schema 拒刪
- **WHEN** config.yaml 的 schema 鍵指著 my-flow 且使用者確認刪除 my-flow
- **THEN** 錯誤浮出於表單、speclink/schemas/my-flow/ 原封不動


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: remote 模式的內建限縮與誤解析修正
remote 模式下產出流程頁 SHALL 只列內建 schema（spec-driven 與 no-spec-change），切換下拉的可選目標 SHALL 只含這兩個內建（config 的名稱非內建時 SHALL 以停用項顯示現值——沿政策下拉未知值顯性呈現的既有模式，不可被選取）。remote 設定快照解析 schema 名稱時 SHALL NOT 讀取 client 本機的 user 層目錄——名稱為內建即以內嵌定義解析；非內建時 SHALL 顯性呈現「遠端自訂尚不支援」的狀態而非猜測，且產出規則分節不呈現猜測的固定鍵。

#### Scenario: remote 快照不讀本機 user 層
- **WHEN** remote 專案的 config 指定 schema 名稱 X，且 client 本機 user 層目錄恰有同名 schema
- **THEN** 設定快照不以本機定義解析 X；X 非內建時產出規則分節為空並顯示遠端自訂尚不支援的狀態

##### Example: remote 解析結果表
| config 的 schema 名稱 | 本機 user 層有同名 | 快照結果 |
|-----------------------|--------------------|----------|
| spec-driven | 否 | 內建定義解析，artifact 圖正常 |
| spec-driven | 是 | 內建定義解析（本機定義不參與） |
| no-spec-change | 是 | 內建定義解析（本機定義不參與），artifact 圖為 proposal、design、tasks |
| my-flow | 是 | 不解析，顯示遠端自訂尚不支援 |

#### Scenario: remote 下拉僅內建
- **WHEN** 工作區連線 remote store 且使用者開啟切換下拉
- **THEN** 可選的切換目標只有內建的 spec-driven 與 no-spec-change；config 的名稱非內建時以停用項顯示現值（沿政策下拉未知值顯性呈現的既有模式），不可被選取


<!-- @trace
source: no-spec-change-schema
updated: 2026-10-21T23:33:58+08:00
-->

---
### Requirement: 產出流程頁

專案設定 SHALL 提供「產出流程」分類頁（分類標籤與頁標題皆為「產出流程」；原頁籤標籤直出「Schema」的例外隨頁籤消失而退場）。頁內第一張卡 SHALL 為「產出政策」，由上而下依序是：locale、spec_locale 與對話用語三列（列右側下拉）、tdd／audit／worktree 三列（列右側開關）、底部的儲存與訊息列（寫入語意見需求「設定頁圖形化讀寫兩層設定」「產出政策的 worktree 開關」「產出政策的對話用語選項」）。第二張卡 SHALL 為「產出流程」：列出每個可解析的 schema（顯示名稱、來源層級、artifact 圖），並可點入唯讀詳情——含每個 artifact 的 description、instruction 與 template 全文。詳情 SHALL 為唯讀；內建 schema 的內容不可在 desktop 編輯。清單資料 SHALL 由 desktop core 以引擎的解析函式在本地組裝，不經 server 端點。專案說明頁與產出規則頁 SHALL NOT 含產出流程內容。

#### Scenario: 產出流程自成一頁

- **WHEN** 使用者開啟專案設定（local 模式）並點分類欄「產出流程」
- **THEN** 頁標題為「產出流程」，頁內依序為產出政策卡（三列下拉、三列開關）與產出流程卡（schema 清單）；專案說明頁與產出規則頁內無此內容

#### Scenario: 清單列出可解析的 schema

- **WHEN** 使用者開啟產出流程頁（local 模式，專案有一個自訂 schema）
- **THEN** 產出流程卡顯示內建 spec-driven 與該自訂 schema，各自帶來源層級與 artifact 圖

#### Scenario: 詳情唯讀呈現內容

- **WHEN** 使用者點入 spec-driven 的詳情
- **THEN** 顯示四個 artifact 各自的 description、instruction 與 template 全文，無任何編輯入口

##### Example: 清單一列的形狀

| 欄位 | 值（內建為例） |
|------|----------------|
| 名稱 | spec-driven |
| 來源層級 | 內建 |
| artifact 圖 | proposal → design → specs → tasks |


<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->

---
### Requirement: 外觀偏好

應用程式設定的「一般」頁 SHALL 提供「外觀」列三選：跟隨系統、淺色、深色。偏好 SHALL 存於 app 本機（與 UI 語言偏好同層），SHALL NOT 寫入任何專案檔案；切換 SHALL 即時生效於主視窗與系統匣面板，重啟後維持。跟隨系統時 SHALL 依系統的淺色／深色偏好；明示淺色時即使系統為深色 SHALL 呈現淺色，明示深色反之。淺色與深色的全部色值 SHALL 取自共用 theme 的同一組 token（深色 token 對系統偏好與明示深色兩種觸發 SHALL 相同）。server-web SHALL NOT 受此偏好影響。

#### Scenario: 明示深色即時生效並持久化

- **WHEN** 系統為淺色，使用者於一般頁把外觀改為「深色」
- **THEN** 主視窗與系統匣面板立即改為深色 token；重啟 app 後仍為深色；config.yaml 與 .speclink.yaml 未被改動

#### Scenario: 跟隨系統

- **WHEN** 外觀為「跟隨系統」且使用者把系統外觀自淺色切為深色
- **THEN** 主視窗與系統匣面板隨之改為深色，無需重啟

#### Scenario: 明示淺色壓過系統深色

- **WHEN** 系統為深色，使用者把外觀改為「淺色」
- **THEN** 主視窗與系統匣面板呈現淺色 token

##### Example: 有效主題判定

| 偏好 | 系統 | 有效主題 |
| ---- | ---- | -------- |
| 跟隨系統 | 淺色 | 淺色 |
| 跟隨系統 | 深色 | 深色 |
| 淺色 | 深色 | 淺色 |
| 深色 | 淺色 | 深色 |


<!-- @trace
source: desktop-about-page
updated: 2026-10-12T09:12:54+08:00
-->

---
### Requirement: 設定頁編輯審查規則

專案設定的「審查規則」頁 SHALL 呈現兩張卡——預設清單卡與專案規則卡——預設唯讀並有自身的編輯態，一頁進入編輯 SHALL NOT 影響其他專案設定頁的唯讀呈現與可用性；頁標題下 SHALL 以等寬字註記 `speclink/config.yaml · review`。介面文案 SHALL 隨 UI 介面語言（zh-TW、en）切換，嚴重度籤 CRITICAL、WARNING、SUGGESTION 與 smell 名稱維持英文。

唯讀呈現：預設清單卡 SHALL 顯示目前模式（「沿用並追加」或「整份換掉」）與一句說明，並 SHALL 提供「查看 12 條」展開鈕，展開後列出 12 條 smell 名稱——名稱 SHALL 取自引擎提供的清單，desktop SHALL NOT 另存一份。專案規則卡 SHALL 依 CRITICAL、WARNING、SUGGESTION 三節列出規則，每節帶嚴重度籤、一行效果說明與條數；效果說明 SHALL 為：CRITICAL「擋蓋章；要接受放行須逐條再確認」、WARNING「擋蓋章；偶有正當例外可接受放行」、SUGGESTION「只記在工單，不擋蓋章」。三節皆空時 SHALL 顯示空狀態。

編輯：頁標題右側的編輯鈕 SHALL 切換本頁為編輯態並將按鈕列改為取消與儲存（儲存鈕標示 ⌘S／Ctrl+S，該快捷鍵於編輯器內與頁內皆觸發儲存）。預設清單 SHALL 為列右側的下拉（與產出流程頁 locale 同一共用元件），選項為「沿用並追加」與「整份換掉」，列說明 SHALL 顯示所選模式的一句說明。專案規則 SHALL 以 CRITICAL、WARNING、SUGGESTION 三個固定節各一張小卡呈現（嚴重度籤＋即時「N 條」計數），小卡內為與產出規則頁同一個程式碼編輯器元件（純文字模式、行號、自動換行、底部狀態列）；SHALL NOT 提供自由新增節的輸入。一行即一條規則，行序 SHALL 即寫入檔案的條目順序；儲存時 SHALL 逐行去除頭尾空白、空行 SHALL NOT 寫入。選擇「整份換掉」且三節皆空時，頁內 SHALL 顯示提示「Standards 軸只依 repo 文件審查」，該提示 SHALL NOT 阻擋儲存。

寫入：儲存 SHALL 僅寫入 review 鍵——context、rules 與政策欄位逐字元不變；移除語意與 CLI 的 workflow-config review 寫入一致：「沿用並追加」不寫 baseline 鍵、某節清空移除該清單鍵、baseline 缺席且三節皆空時移除整個 review 鍵。寫入 SHALL 經與產出規則頁相同的寫入路徑與雙重解析驗證，以 YAML 保留字元開頭的條目自動加引號、讀回逐字元一致。取消 SHALL 還原唯讀呈現且 SHALL NOT 寫入檔案。config.yaml 解析失敗時本頁 SHALL 依分類的解析失敗呈現停用編輯（見需求「設定頁圖形化讀寫兩層設定」）。遠端專案時本頁內容來自 server 的 policy 文件，儲存 SHALL 帶 expected revision，revision 衝突與 reader 唯讀的處理 SHALL 與同需求所述其他各頁一致。

#### Scenario: 唯讀呈現

- **WHEN** config.yaml 的 review 為 critical 兩條、warning 一條、suggestion 一條且未寫 baseline，使用者開啟專案設定的審查規則頁
- **THEN** 預設清單卡顯示「沿用並追加」；專案規則卡依 CRITICAL（2 條）、WARNING（1 條）、SUGGESTION（1 條）三節列出規則與各自的效果說明；頁標題下等寬註記 `speclink/config.yaml · review`

#### Scenario: 展開 12 條名稱

- **WHEN** 使用者於審查規則頁按「查看 12 條」
- **THEN** 預設清單卡列出 Mysterious Name、Duplicated Code、Feature Envy、Data Clumps、Primitive Obsession、Repeated Switches、Shotgun Surgery、Divergent Change、Speculative Generality、Message Chains、Middle Man、Refused Bequest 十二個名稱；遠端專案時同樣可展開，名稱與本機一致

#### Scenario: 編輯並儲存僅寫 review

- **WHEN** config.yaml 原含 context、rules 與 review，使用者於審查規則頁進入編輯，在 WARNING 小卡新增一行規則後按 ⌘S
- **THEN** 重新讀取 config.yaml 的 review.warning 多出該條，context、rules 與政策欄位與寫入前逐字元一致；本頁回唯讀並顯示新內容

#### Scenario: 整份換掉且無規則時提示但可儲存

- **WHEN** 使用者於編輯態選擇「整份換掉」並清空三個小卡
- **THEN** 頁內顯示「Standards 軸只依 repo 文件審查」的提示；按儲存後 config.yaml 的 review 只含 baseline: replace

#### Scenario: 清空即移除鍵

- **WHEN** 使用者於編輯態清空某節或切回「沿用並追加」後儲存
- **THEN** config.yaml 依移除語意更新，其餘鍵原樣保留

##### Example: 移除語意

| 操作前 review 區塊 | 編輯操作 | 寫入後檔案效果 |
| ------------------ | -------- | -------------- |
| critical 一條、warning 一條 | 清空 WARNING 小卡並儲存 | review 只餘 critical 一條 |
| baseline: replace、critical 一條 | 選「沿用並追加」並儲存 | review 只餘 critical 一條（無 baseline 鍵） |
| suggestion 一條 | 清空 SUGGESTION 小卡並儲存 | review 鍵整個被移除 |

#### Scenario: 固定三節不可自由新增

- **WHEN** 使用者進入審查規則頁的編輯
- **THEN** 編輯器小卡恰為 CRITICAL、WARNING、SUGGESTION 三節各一（各帶「N 條」計數），介面不提供新增節的輸入

#### Scenario: 解析失敗時停用編輯

- **WHEN** config.yaml 的 review 區塊含未知子鍵 critcal，使用者開啟專案設定
- **THEN** 分類欄的審查規則項帶警示點；進入審查規則頁可見解析失敗說明（含 critcal），編輯鈕停用

#### Scenario: 遠端專案儲存帶 revision

- **WHEN** active 專案為遠端 workspace 且使用者具 policy 寫入權，於審查規則頁新增一條 CRITICAL 規則並儲存
- **THEN** 儲存帶 expected revision，成功後 revision 前進、server 端 config 的 review.critical 含該條且其他鍵原樣保留；遇 revision 衝突時輸入原樣保留並浮出逐欄位對照


<!-- @trace
source: desktop-subagent-model-page
updated: 2026-11-10T23:06:26+08:00
-->

---
### Requirement: 英文計數文案依數量使用單數或複數

桌面 app 與 `packages/ui` 共用元件的英文介面文案中，凡以數量代入名詞的計數文案（例如 scenario、round、task、day、requirement、change），數量為 1 時 SHALL 使用單數形（含動詞一致，例如「1 requirement has no source change」），數量為 0 或 2 以上時 SHALL 使用複數形。繁中文案不區分單複數，SHALL 維持不變。英文字典新增「`{n}` 之後接複數名詞」的計數文案時 SHALL 同時提供單數形，並 SHALL 以自動化測試守住。

#### Scenario: 數量為 1 時用單數

- **WHEN** 英文介面的規格詳情頁顯示一條只有 1 個 scenario 的需求，以及一則只有 1 輪的討論卡
- **THEN** 需求顯示「1 scenario」，討論卡顯示「1 round」

#### Scenario: 數量為 0 或 2 以上時用複數

- **WHEN** 英文介面顯示 0 個任務與 3 天前的時間
- **THEN** 分別顯示「0 tasks」與「3 days ago」

#### Scenario: 新增只有複數形的計數文案時測試失敗

- **WHEN** 開發者在英文字典新增值為「{n} widgets」的訊息但沒有提供單數形
- **THEN** 字典測試失敗並點名該訊息鍵

<!-- @trace
source: fix-english-status-labels-and-plurals
updated: 2026-10-15T15:31:48+08:00
-->

---
### Requirement: 畫面依實際規格資料夾與資料檔名顯示

桌面 app 畫面上提到規格資料夾或變更資料檔的地方 SHALL 依專案實際使用的資料夾與檔名顯示，SHALL NOT 寫死 `openspec/` 或 `.openspec.yaml`：專案設定各頁標題下的檔案註記（例如 `speclink/config.yaml · context`；舊佈局專案為 `openspec/config.yaml · context`；明寫 `spec_dir` 時為該路徑）、討論詳情顯示的記錄路徑。專案設定分類欄的組名是概念名（「工作流程」），不帶規格資料夾路徑。遷移到遠端與來源選擇對話框 SHALL 以「本機規格資料夾」稱呼本機的規格資料夾。變更資料檔解析失敗的卡片提示 SHALL 以「變更資料檔」稱呼，不帶寫死的檔名。新專案的說明文字（初始化對話框、空狀態與來源選擇）SHALL 寫 `speclink/`。文案 SHALL 跟隨 UI 語言。

#### Scenario: 新佈局專案的檔案註記

- **WHEN** 使用者在規格資料夾為 speclink/ 的專案打開專案設定的專案說明頁
- **THEN** 頁標題下的註記為 `speclink/config.yaml · context`，分類欄組名為「工作流程」

#### Scenario: 暫緩遷移的舊佈局專案

- **WHEN** 使用者在仍是 openspec/ 的專案打開專案設定的產出規則頁
- **THEN** 頁標題下的註記為 `openspec/config.yaml · rules`

#### Scenario: 討論詳情的記錄路徑

- **WHEN** 使用者在 speclink/ 專案打開討論 board-search-bar 的詳情
- **THEN** 顯示的記錄路徑為 `speclink/discussions/board-search-bar.md`

#### Scenario: 資料檔解析失敗的提示

- **WHEN** 某變更的資料檔無法解析，使用者在看板看到該卡片
- **THEN** 卡片提示以「變更資料檔」稱呼並附解析原因，不出現 `.openspec.yaml` 字樣


<!-- @trace
source: add-pi-cursor-tools
updated: 2026-11-10T21:23:31+08:00
-->

---
### Requirement: 設定頁編輯子代理模型

專案設定「品質關卡」底下的「子代理模型」頁 SHALL 讀寫 config.yaml 的 subagent_model 鍵，呈現兩張卡——「各站使用的模型」與「自訂清單」——預設唯讀並有自身的編輯態，一頁進入編輯 SHALL NOT 影響其他專案設定頁的唯讀呈現與可用性；頁標題下 SHALL 以等寬字註記 `speclink/config.yaml · subagent_model`。介面文案 SHALL 隨 UI 介面語言（zh-TW、en）切換，AI 工具的顯示名（Claude Code、Codex、Copilot、pi、Cursor）、工具名稱與模型名稱維持原文。

表格：「各站使用的模型」卡 SHALL 為一張表格，每列一個內建 AI 工具，順序與 AI 工具頁相同（claude、codex、copilot、pi、cursor），工具欄顯示顯示名與等寬的工具名；其餘兩欄固定為「審查」（附註 Standards、Correctness 兩軸共用）與「驗證」。本機專案時，.speclink.yaml 沒勾選的工具 SHALL 照樣列出並在旁加灰色「未啟用」；遠端專案 SHALL NOT 加此標記。pi 列 SHALL 附說明「pi 本身不派子代理；裝了子代理擴充套件，這兩格才會用上」。表格與自訂清單卡 SHALL NOT 列出內建工具以外的工具名稱。

唯讀呈現：有值的格子 SHALL 顯示模型名稱與來源小字——值在該工具的內建清單內為「內建」，否則在該工具的自訂清單內為「自訂清單」，否則為「自行輸入」；沒值的格子 SHALL 顯示「沿用主對話」。內建清單 SHALL 取自引擎提供的清單（只有 claude：sonnet、opus、haiku、fable），desktop SHALL NOT 另存一份。自訂清單卡 SHALL 每個內建工具一列，列出該工具的自訂名稱與「自訂 N 個」計數，沒有名稱時顯示「沒有自訂名稱」；claude 列另顯示四個內建名稱。

編輯：頁標題右側的編輯鈕 SHALL 切換本頁為編輯態並將按鈕列改為取消與儲存（儲存鈕標示 ⌘S／Ctrl+S，該快捷鍵於編輯器內與頁內皆觸發儲存）。每格 SHALL 為一個下拉（與產出流程頁 locale 同一共用元件），選項依序為「沿用主對話」（預設）、「內建」組（只有 claude 有）、「自訂清單」組（取該工具編輯中的自訂清單）、「自行輸入…」；兩組都空時只剩頭尾兩項；同一名稱同時在內建清單與自訂清單時只列在「內建」組。選「自行輸入…」時格子下方 SHALL 出現輸入框，輸入的值 SHALL NOT 自動加進自訂清單。自訂清單卡 SHALL 每個內建工具一個純文字編輯區（與審查規則頁同一個程式碼編輯器元件），一行一個名稱；claude 的四個內建名稱 SHALL 唯讀顯示在旁。從自訂清單刪掉某格已選用的名稱時，該格 SHALL 保留原值並改顯示為「自行輸入」。頁尾 SHALL 說明模型名稱不預先檢查，名稱有誤時品質關卡在派子代理那一步停下並回報工具的錯誤原文。

寫入：儲存 SHALL 僅寫入 subagent_model 鍵——context、rules、review 與政策欄位逐字元不變。模型名稱與清單條目 SHALL 去除頭尾空白；選「沿用主對話」或自行輸入留空的格子 SHALL 從檔案移除，清單的空行 SHALL NOT 寫入、清空的清單移除該清單鍵，整塊沒有內容時移除 subagent_model 鍵（移除語意與 CLI 的 workflow-config subagent-model 一致）。config.yaml 裡內建工具以外的工具名稱的格子與清單 SHALL 原樣保留。儲存內容與現值相同時 SHALL NOT 寫入檔案，頁面直接回到唯讀。寫入 SHALL 經與審查規則頁相同的寫入路徑與雙重解析驗證；寫入失敗時 SHALL 顯示指明檔案與階段的單行錯誤，頁面停在編輯態且輸入保留，檔案維持原內容。取消 SHALL 還原唯讀呈現且 SHALL NOT 寫入檔案。本頁儲存 SHALL NOT 寫入 review 鍵，審查規則頁的儲存也不寫入 subagent_model 鍵。config.yaml 解析失敗時本頁 SHALL 依分類的解析失敗呈現停用編輯（見需求「設定頁圖形化讀寫兩層設定」）。遠端專案時本頁內容來自 server 的 policy 文件，頁標題下的註記顯示 policy revision，儲存 SHALL 帶 expected revision；revision 衝突時的逐欄位對照 SHALL 含 subagent_model 的各格與各清單，衝突與 reader 唯讀的處理 SHALL 與同需求所述其他各頁一致。

#### Scenario: 唯讀呈現

- **WHEN** config.yaml 的 subagent_model 為 review.claude: opus、review.codex: gpt-6.1-sol、verify.claude: sonnet、choices.codex: [gpt-6.1-sol, gpt-6-astra]，.speclink.yaml 只勾 claude 與 codex，使用者開啟專案設定的子代理模型頁
- **THEN** 表格依序列出 Claude Code、Codex、Copilot、pi、Cursor 五列；Claude Code 的審查格為 opus 與「內建」、驗證格為 sonnet 與「內建」；Codex 的審查格為 gpt-6.1-sol 與「自訂清單」、驗證格為「沿用主對話」；Copilot、pi、Cursor 三列旁有「未啟用」且各格為「沿用主對話」；pi 列附子代理擴充套件的說明；自訂清單卡的 Codex 列為 gpt-6.1-sol、gpt-6-astra 與「自訂 2 個」；頁標題下等寬註記 `speclink/config.yaml · subagent_model`

#### Scenario: 下拉選項依工具的清單而定

- **WHEN** 使用者於子代理模型頁進入編輯，打開各工具審查格的下拉
- **THEN** 選項依該工具的內建清單與編輯中的自訂清單組成，依序為「沿用主對話」、內建組、自訂清單組、「自行輸入…」，空的組不出現

##### Example: 各工具的下拉選項

| 工具 | 內建清單 | 自訂清單 | 下拉選項（依序） |
| ---- | -------- | -------- | ---------------- |
| claude | sonnet、opus、haiku、fable | （空） | 沿用主對話；內建：sonnet、opus、haiku、fable；自行輸入… |
| codex | （無） | gpt-6.1-sol、gpt-6-astra | 沿用主對話；自訂清單：gpt-6.1-sol、gpt-6-astra；自行輸入… |
| copilot | （無） | （空） | 沿用主對話；自行輸入… |
| claude | sonnet、opus、haiku、fable | opus、claude-x | 沿用主對話；內建：sonnet、opus、haiku、fable；自訂清單：claude-x；自行輸入… |

#### Scenario: 自行輸入的模型名稱

- **WHEN** 使用者進入編輯，把 copilot 的驗證格選「自行輸入…」，在出現的輸入框輸入「 gpt-5.6 」（前後有空白）後按 ⌘S
- **THEN** config.yaml 的 subagent_model.verify.copilot 為 gpt-5.6，subagent_model.choices 不變；本頁回唯讀，該格顯示 gpt-5.6 與「自行輸入」

#### Scenario: 編輯並儲存僅寫 subagent_model

- **WHEN** config.yaml 原含 context、rules、review 與 subagent_model，使用者於子代理模型頁把 codex 的驗證格選成 gpt-6-astra 後按 ⌘S
- **THEN** 重新讀取 config.yaml 的 subagent_model.verify 多出 codex: gpt-6-astra，context、rules、review 與政策欄位與寫入前逐字元一致；本頁回唯讀並顯示新內容

#### Scenario: 清空即移除鍵

- **WHEN** 使用者於編輯態把格子選回「沿用主對話」或清空某個工具的自訂清單後儲存
- **THEN** config.yaml 依移除語意更新，其餘鍵原樣保留

##### Example: 移除語意

| 操作前 subagent_model 區塊 | 編輯操作 | 寫入後檔案效果 |
| -------------------------- | -------- | -------------- |
| review.claude: opus、verify.claude: sonnet | claude 的驗證格選「沿用主對話」並儲存 | 只餘 review.claude: opus（verify 鍵移除） |
| review.claude: opus、choices.codex 兩個名稱 | 清空 Codex 的自訂清單並儲存 | 只餘 review.claude: opus（choices 鍵移除） |
| 只有 review.claude: opus | 該格選「自行輸入…」並清空輸入框後儲存 | subagent_model 鍵整個被移除 |

#### Scenario: 刪掉已選用的名稱改顯示為自行輸入

- **WHEN** codex 的審查格為 gpt-6.1-sol 且它在 Codex 的自訂清單內，使用者於編輯態從 Codex 的自訂清單刪掉 gpt-6.1-sol 並儲存
- **THEN** 編輯中該格的下拉改為「自行輸入…」、輸入框帶 gpt-6.1-sol；寫入後 subagent_model.review.codex 仍為 gpt-6.1-sol、choices.codex 不再含它；唯讀時該格的來源小字為「自行輸入」

#### Scenario: 內建工具以外的工具名稱原樣保留

- **WHEN** config.yaml 的 subagent_model 含 review.my-agent: model-a 與 choices.my-agent: [model-a]（my-agent 不是內建工具），使用者於子代理模型頁把 claude 的審查格選成 opus 並儲存
- **THEN** 表格與自訂清單卡沒有 my-agent 的列；寫入後檔案的 subagent_model 含 review.claude: opus，且仍含 review.my-agent: model-a 與 choices.my-agent: [model-a]

#### Scenario: 內容未變時不寫入

- **WHEN** config.yaml 的 subagent_model 區塊內有註解，使用者於子代理模型頁進入編輯、未做任何改動就按儲存
- **THEN** config.yaml 逐位元不變（註解仍在），本頁回唯讀

#### Scenario: 取消不寫入

- **WHEN** 使用者於編輯態改了兩格與一份自訂清單後按取消
- **THEN** 本頁回唯讀並顯示原值，config.yaml 逐位元不變

#### Scenario: 解析失敗時停用編輯

- **WHEN** config.yaml 的 subagent_model 區塊含未知子鍵 reveiw，使用者開啟專案設定
- **THEN** 分類欄的審查規則與子代理模型兩個子項帶警示點、上層分類「品質關卡」不帶；進入子代理模型頁可見解析失敗說明（含 reveiw），編輯鈕停用

#### Scenario: 遠端專案儲存帶 revision

- **WHEN** active 專案為遠端 workspace 且使用者具 policy 寫入權，於子代理模型頁把 claude 的審查格選成 opus 並儲存
- **THEN** 表格不顯示「未啟用」標記；儲存帶 expected revision，成功後 revision 前進、server 端 config 的 subagent_model.review.claude 為 opus 且其他鍵原樣保留；遇 revision 衝突時輸入原樣保留，頁頂的逐欄位對照含 subagent_model.review.claude 一列

<!-- @trace
source: desktop-subagent-model-page
updated: 2026-11-10T23:06:26+08:00
-->

---
### Requirement: 產出政策的對話用語選項

產出流程頁的產出政策卡 SHALL 在 spec_locale 列之後、tdd 列之前顯示「對話用語」列，列右側是下拉。local 專案與遠端專案 SHALL 都顯示這一列。

文案：

| 介面語言 | 列標籤 | 兩個選項 | 列說明 |
| -------- | ------ | -------- | ------ |
| zh-TW | 對話用語 | 白話、技術 | 說明 AI 在對話裡的說法：白話不講程式內部的名稱，技術照程式的名稱講；只影響對話，不影響文件 |
| en | Conversation wording | Plain、Technical | 同一段說明的英文 |

- 列標籤 SHALL 用概念名，SHALL NOT 顯示鍵名 conversation；鍵名只出現在頁標題下的等寬註記，該註記所列的鍵 SHALL 含 conversation。
- 下拉 SHALL 恰有「白話」與「技術」兩個可選的選項，SHALL NOT 另有「未設定」選項。
- 這一列 SHALL 只用中性色；只有儲存值無效時用既有的警示樣式。

載入：

- 設定的 conversation 未設定或為 plain 時，下拉 SHALL 選中「白話」。
- conversation 為 technical 時，下拉 SHALL 選中「技術」。
- 下拉 SHALL 顯示設定檔的正典值，SHALL NOT 套用 SPECLINK_CONVERSATION 環境變數。

存檔（與產出政策卡的其他列同一顆儲存鈕）：

- 選「技術」SHALL 寫入 conversation: technical。
- 選「白話」SHALL 移除 conversation 鍵（設回預設即移除鍵）；檔案原本明寫 conversation: plain 時同樣移除。
- 其他鍵（含 context、rules、review、subagent_model 與其他政策欄位）SHALL 逐字元不變。
- 存檔 SHALL NOT 觸發技能檔同步。

儲存值無效（conversation 是字串但不是 plain 也不是 technical）時，SHALL 沿用政策下拉未知值的既有呈現：下拉顯示該原始值並帶無效標註與警示樣式，列下方顯示引導改選的提示文字；SHALL NOT 呈現為空白，SHALL NOT 於讀取時自動改寫儲存值。使用者改選並儲存後 SHALL 以所選的值覆蓋，提示文字 SHALL 消失。

使用者沒有改選這一列就儲存時（畫面上仍是那個無效的原值），存檔 SHALL NOT 改動 conversation 鍵：寫入 SHALL 沿用設定檔（遠端專案為 server 的 policy 文件）在寫入當下的值。該值在頁面載入後被別人改過時，SHALL 保留別人改後的值，SHALL NOT 寫回頁面載入時的無效值，SHALL NOT 因這一列拒絕儲存。

遠端專案：

- 值 SHALL 來自 server 的 policy 文件；儲存 SHALL 帶 expected revision。
- 收到 revision 衝突時，頁頂的逐欄位對照 SHALL 含「對話用語」一列（server 現值｜我的輸入），值以「白話」「技術」顯示；使用者的輸入 SHALL 原樣保留。
- policy 寫入權為假（reader）時這一列 SHALL 唯讀。
- 連線離線或認證失效時，儲存 SHALL 沿用產出政策卡既有的失敗浮出，下拉 SHALL 保留使用者的選擇，SHALL NOT 顯示為已儲存。

設定檔解析失敗時，這一列 SHALL 與產出政策卡的其他列一起停用。

#### Scenario: 產出政策卡顯示對話用語列

- **WHEN** 使用者於 local 專案開啟專案設定的產出流程頁，介面語言分別為 zh-TW 與 en
- **THEN** 產出政策卡在 spec_locale 列之後、tdd 列之前有一列下拉；zh-TW 的列標籤是「對話用語」、選項是「白話」與「技術」；en 的列標籤是 Conversation wording、選項是 Plain 與 Technical；頁標題下的等寬註記所列的鍵含 conversation

#### Scenario: 載入反映設定檔的值

- **WHEN** 設定檔的 conversation 依下表設定，使用者開啟產出流程頁
- **THEN** 下拉選中下表「選中的選項」欄的那一個，沒有無效標註

##### Example: 載入的對照

| speclink/config.yaml 的 conversation | 選中的選項 |
| ------------------------------------ | ---------- |
| 未寫 conversation | 白話 |
| conversation: plain | 白話 |
| conversation: technical | 技術 |

#### Scenario: 存檔的寫入效果

- **WHEN** 使用者依下表改選下拉並按儲存
- **THEN** 重新讀取 speclink/config.yaml 得到下表「寫入後」欄的結果，rules 與 context 的內容與寫入前逐字元一致，技能檔沒有被重新產生

##### Example: 存檔的對照

| 操作前檔案狀態 | 表單操作 | 寫入後 |
| -------------- | -------- | ------ |
| 無 conversation 鍵 | 選「技術」 | 新增 conversation: technical |
| conversation: technical | 選「白話」 | conversation 鍵被移除 |
| conversation: plain | 不改這一列，把 tdd 切開啟 | conversation 鍵被移除，新增 tdd: true |
| conversation: technical | 不改這一列，把 tdd 切開啟 | conversation: technical 逐字元不變，新增 tdd: true |

#### Scenario: 切到技術再切回白話後設定檔回到原狀

- **WHEN** 設定檔沒有 conversation 鍵，使用者把對話用語切到「技術」並儲存，再切回「白話」並儲存
- **THEN** speclink/config.yaml 與第一次儲存前逐位元相同，沒有多出空行（空行的收法依 workflow-config 的需求「移除鍵或區塊時收掉多出來的空行」）

#### Scenario: 環境變數不影響下拉

- **WHEN** 設定 SPECLINK_CONVERSATION=technical 後啟動 Desktop，設定檔未寫 conversation，使用者開啟產出流程頁並直接按儲存
- **THEN** 下拉選中「白話」；儲存後設定檔仍無 conversation 鍵

#### Scenario: 無效的儲存值顯性呈現且不被改寫

- **WHEN** 設定檔寫 conversation: casual，使用者開啟產出流程頁
- **THEN** 下拉顯示 casual 並帶無效標註與警示樣式，列下方出現改選「白話」或「技術」的提示文字；未執行任何儲存動作前，設定檔的值仍為 casual

#### Scenario: 改選合法值即修復

- **WHEN** 於上述狀態，使用者改選「技術」並儲存
- **THEN** 設定檔的 conversation 成為 technical，下拉正常顯示「技術」，無效標註與提示文字消失

#### Scenario: 沒改選無效值時存檔不動這一列

- **WHEN** 頁面載入時設定檔寫 conversation: casual，使用者不改這一列、把 tdd 切開啟並儲存；儲存當下設定檔的 conversation 依下表
- **THEN** 儲存成功，沒有值域錯誤；設定檔的 conversation 依下表「寫入後」欄，並新增 tdd: true

##### Example: 沒改選時沿用寫入當下的值

| 頁面載入時 | 儲存當下的設定檔 | 寫入後 |
| ---------- | ---------------- | ------ |
| conversation: casual | conversation: casual | conversation: casual 逐字元不變 |
| conversation: casual | conversation: technical（別人改過） | conversation: technical 逐字元不變 |
| conversation: casual | 沒有 conversation 鍵（別人移除了） | 仍然沒有 conversation 鍵 |

#### Scenario: 遠端專案的儲存與衝突

- **WHEN** active 專案為遠端 workspace 且使用者具 policy 寫入權，把對話用語改選「技術」並儲存；另一位使用者在這之前已儲存過同一 scope 的 policy
- **THEN** 第一種情況（沒有別人先寫）儲存成功、revision 前進、server 端 config 含 conversation: technical；第二種情況收到 revision 衝突，下拉保留「技術」，頁頂的逐欄位對照含「對話用語」一列，顯示 server 現值與我的輸入

#### Scenario: 遠端專案的 reader 唯讀

- **WHEN** role 為 reader 的使用者於遠端專案開啟產出流程頁
- **THEN** 對話用語列呈現現值但下拉停用，儲存停用並附角色說明

#### Scenario: 遠端離線或認證失效時儲存失敗浮出

- **WHEN** 遠端專案的連線離線或認證失效，使用者把對話用語改選「技術」並儲存
- **THEN** 儲存失敗的訊息浮出，下拉保留「技術」，頁面不顯示為已儲存

#### Scenario: 設定檔解析失敗時停用

- **WHEN** config.yaml 被外部改壞為無法解析，使用者開啟產出流程頁
- **THEN** 頁內浮出解析失敗說明，對話用語列與產出政策卡的其他列一起停用

<!-- @trace
source: desktop-conversation-wording-setting
updated: 2026-12-03T23:27:55+08:00
-->