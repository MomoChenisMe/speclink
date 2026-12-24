## Context

2026-12-25 查證的事實：

- Desktop 的六頁在 `apps/desktop/src/views/project-settings/`，共約 2,300 行，不含 Tauri；資料從 `WorkspaceSettingsProvider` 這個介面來，本機與遠端各有一份實作
- 它們引用 Desktop 自己的四樣東西：`WorkspaceSettingsProvider` 與相關型別、`builtinTools.ts`、`CodeEditor`、`settingsCatalog.ts` 的一個函式
- 文字編輯器用五個 `@codemirror` 套件，只有 `apps/desktop` 相依；`packages/ui` 標了 `sideEffects: false`
- 用到的文字在 Desktop 的字典，約一百個鍵，中英各一份
- 讀寫在 `speclink-desktop-core` 的 `settings` 模組：讀取、流程欄位、專案說明、產出規則、審查規則、子代理模型、AI 工具與產出流程
- 更新設定的技能是 `speclink-config`，接受範圍說明，寫入前一定先給使用者看差異

## Goals / Non-Goals

**Goals:**

- 六頁只有一份，兩個 app 一起更新
- Desktop 的外觀、行為與測試不變

**Non-Goals:**

- 新增或改變任何設定
- 把 Desktop 的應用程式設定也搬過去
- 替產出規則、審查規則也加「請 agent 更新」：技能一次可以處理全部，先放在最常用的一頁
- 規格在團隊伺服器上的專案

## Decisions

### D1：整組搬到 packages/ui 的一個資料夾

六頁、共用的零件、狀態與編輯器搬到 `packages/ui/src/project-settings/`，連同測試。介面與型別放在 `types.ts`，名稱改成 `ProjectSettingsProvider`；Desktop 的 `session.ts` 改成引用它。六頁的清單（名稱、圖示、分組）放在 `categories.ts`。畫出這份清單的分類欄 `ProjectSettingsColumn` 也搬過去：Speclink Herd 要的是一模一樣的一欄（同樣 200px、同樣有品質關卡的兩層與讀不懂時的警示點），各寫一份就會重複。底部放提示卡的位置只有 Desktop 用。修飾鍵的文字（`modKey`）跟著移到 `packages/ui/src/platform.ts`。

先原樣搬、只改引用，測試全部通過後再接 Speclink Herd，兩步分開提交。

不採用的做法：在 `apps/herd` 複製一份。以後每次改設定都要改兩次。

### D2：編輯器跟著搬，不影響其他 app

五個 `@codemirror` 套件從 `apps/desktop` 移到 `packages/ui` 的相依，版本不變。`packages/ui` 沒有副作用標記，沒有引用設定頁的 app 不會打包到編輯器；以 server-web 建置後的檔案不含 `codemirror` 確認。

不採用的做法：由 app 把編輯器傳進來。兩個 app 會各寫一份一樣的設定。

### D3：字典的鍵名不變

設定頁用到的鍵從 Desktop 的字典移到共用字典，名稱與內容不變。留在 Desktop 的只有應用程式設定用的鍵。

### D4：Speclink Herd 的讀寫

`apps/herd/core/src/project_settings.rs` 確認專案在清單上，再呼叫 `speclink-desktop-core` 的同名函式。前端用它們做出一個 `kind: "local"` 的 `ProjectSettingsProvider`。

產出流程頁的「在 Finder 顯示」只接受讀取時回傳過的資料夾。

### D5：放在主區裡

`ProjectSettingsPage` 左邊是共用的分類欄（200px），右邊是目前那一頁。它是主區的一層，和詳情一樣可以回去。

離開前的詢問只有一個落點：`App.tsx` 換主區內容的那一個函式。結束 app 時，由視窗關閉以外的「結束」選單觸發；關閉視窗只是隱藏，修改還在，不問。

### D6：請 agent 更新

走既有的 `start_agent`，第一個指令由 `panelRules.ts` 的 `commandText` 依 agent 種類組成，參數是「只更新專案說明」。有沒有技能由 core 檢查：資料夾取自 `speclink-core` 的 `Tool::skills_dir`，看 `speclink-config/SKILL.md` 在不在；不在時按鈕停用，說明要替哪一種 agent 安裝，並附上可以複製的 `speclink init --tools <名稱>`。這一刀不依賴 `add-herd-start-work`，所以不貼技能的標籤，左欄的那一步沿用既有的判斷。

### D7：沿用的元件

`SettingsCard`、`SettingsRow`、`SettingsPageHeader`、`ConfirmDialog`、`Button`。搬到 `@speclink/ui` 的元件都是原本在 Desktop 的，搬完後 `apps/desktop` 不留同名的。

## Implementation Contract

**`@speclink/ui` 新增的匯出**

- `ProjectSettingsView`、`ProjectSettingsColumn`、`ProjectSettingsProvider`（型別）、`PROJECT_SETTINGS_CATEGORIES`、`projectSettingsTrail`、`BUILTIN_TOOLS`、`CodeEditor`、`modKey`
- `ProjectSettingsView` 多一個可省略的 `contextAction`，畫在專案說明的標題右邊；Desktop 不給

**Tauri command**（都帶 `project`）

- 讀：`read_project_settings`（和 Desktop 的快照相同，另加 `configAgents`：有更新設定技能的 agent 代號）、`read_schemas`
- 寫：`write_workflow_fields`、`write_workflow_content`、`write_tools`、`write_schema`、`fork_schema`、`create_schema`、`delete_schema`
- `reveal_schema`

**失敗時**

- 寫入失敗：內容留在畫面上，顯示原因；檔案不變
- 讀取失敗：整頁說明原因並可以重試

**怎麼確認完成**

- `npm test -w packages/ui`：搬過來的四組測試全部通過
- `npm test -w apps/desktop`：其餘測試不變；`npm run build -w apps/desktop` 成功
- `cargo test -p speclink-herd-core`：每一種讀寫、清單外的專案、設定檔讀不懂、註解與其他內容不變
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe

**範圍**

- 範圍內：六頁的搬移、Speclink Herd 的專案設定、請 agent 更新
- 範圍外：設定的欄位與意義、技能的內容、引擎與 CLI

## Risks / Trade-offs

- [搬兩千多行，弄壞 Desktop] → 只搬不改；測試跟著搬；先單獨提交這一步
- [編輯器在兩個版本的套件之間出錯] → 五個套件只留 `packages/ui` 一處相依，安裝後確認 `@codemirror/state` 只有一份
- [server-web 變大] → 建置後檢查檔案內容
- [兩個 app 同時改同一份設定] → 只寫入那一張卡的內容，其他鍵不動，和 Desktop 現在相同
- [Windows 與 Linux] → 儲存的快捷鍵文字依平台顯示，沿用 Desktop 的判斷
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
