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
- Desktop 的外觀、行為與測試不變；唯一的例外是本機重讀的規則，見 D4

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

`.speclink.yaml` 有語法錯誤時照樣讀得到設定，原因放在快照的 `parseError`，「AI 工具」以外的頁仍看得到；其他讀不到的情形整個拒絕。

檔案在打開期間被別人改變：`ProjectSettingsProvider` 多一個可省略的 `watch`，`useProjectSettings` 收到通知後重讀。沒改過的欄位換成檔案現在的值，改過的留著：子代理模型逐格、逐份清單比對，AI 工具逐個比對。和畫面上的內容不同、又有沒儲存的修改時，每一頁上方說明檔案改變了；自己剛存好的不算，比對時照存檔的規矩去掉每一條的頭尾空白，也包含別的產出流程的規則。

檔案一時讀不懂時，後端給的欄位都是預設值，所以只記下原因，畫面上的內容與比對的基準都不動，修好之後再換。`.speclink.yaml` 讀不懂時連規格在哪個資料夾都不知道，流程設定也維持原樣。

本機的重讀都走這同一條規則：收到改變的通知、工作流程儲存失敗之後、產出流程動作之後。只有收到通知時才說明檔案改變了；後兩種是使用者自己的動作。Desktop 的本機專案也適用後兩種，這是這次唯一的行為差異：以前儲存失敗只換掉比對的基準；產出流程動作之後，流程設定的表單有沒儲存的修改時整組欄位不換，AI 工具一律不換。這些沒改過的欄位會留著舊的，下次儲存時寫回檔案。伺服器上的專案照舊，用版本衝突的對照。

Speclink Herd 的讀寫排成一列，一次只做一件：重讀到一半時存檔，晚到的舊內容不會蓋掉剛存好的。它用看板既有的監看（`board.ts` 的 `followProject`：`watch_board` 與 `project-changed`）提供 `watch`，範圍已經包含 `config.yaml`、`.speclink.yaml` 與技能資料夾；Desktop 不提供，打開期間不會自己更新，和以前一樣。

### D5：放在主區裡

`ProjectSettingsPage` 左邊是共用的分類欄（200px），右邊是目前那一頁。它是疊在主區上的一層，按左上角的按鈕或 Esc 回去。app 的設定頁也是這樣的一層，兩層用同一個 `useEscape`（`shortcuts.ts`）；正在輸入文字時不離開，和 Desktop 相同。標題列沿用看板的 `ProjectHeader`。

專案設定疊在主區原本的內容上，不改變選到的 agent 或專案，所以回去時是同一個地方，終端機也不必重新連線；從設定頁打開的，回去時是設定頁底下的畫面。hc 停掉時設定還在；專案被移出清單時，沒有修改就離開，有修改就留著。

第一次讀取由 `ProjectSettingsPage` 自己做：讀不到時整頁說明原因並可以重試，讀到之後才畫共用的頁面。

哪些專案有「專案設定」：`useSettingsProjects` 在清單改變、打開專案選單與看專案頁時問 `project_speclink`，`ready` 與 `broken` 的才有。讀不懂設定檔的也有，因為原因寫在裡面。

離開前的詢問只有一個落點：`App.tsx` 換主區內容的那一個函式。正在問要不要結束 app 時，正在開的 agent 出現也不切過去，免得換掉正在問的事。

結束 app 時，前端先用 `hold_quit` 告訴後端有沒有沒儲存的修改；後端要結束時若有，就取消結束、把視窗帶到前面並送出 `quit-asked`，使用者選「捨棄」後前端才呼叫 `quit_app`。macOS 的「結束」選單、⌘Q、Dock 與登出都會先問 app 的 delegate，而 Tauri 的 delegate 沒有回答 `applicationShouldTerminate:`，會直接結束，所以啟動時用 `objc2` 補上這個方法。macOS 關閉視窗只是隱藏，修改還在，不問；Windows 與 Linux 關閉視窗就是結束，要問。

不採用的做法：把選單裡的「結束」換成自己的項目。從 Dock 結束與登出時仍然不會問。

### D6：請 agent 更新

走既有的 `start_agent`，第一個指令和啟用後的「從哪裡開始」一樣，由 agent 清單裡的技能前綴組成，參數是「只更新專案說明」。有沒有技能由 core 檢查：用「開工」的 `has_skills`，看 `speclink-config/SKILL.md` 在不在。

用哪一種 agent：預設的那一種有這個技能就用它，沒有時用另一種裝了、沒有隱藏、也有技能的。都沒有時按鈕停用，說明專案沒有哪一種 agent 的技能，並帶使用者到「AI 工具」那一頁：在那裡打開它並儲存就會安裝。這台電腦找不到能用這個技能的 agent 時（沒有安裝、隱藏了，或是不支援 Speclink 技能的 agent）只說明這一點，和看板的「開工」用同一句，因為裝了技能也沒有用。

看板上「沒有技能時不送出」的提示用同一句說法，也有同一顆「到「AI 工具」安裝」；原本的安裝指令留著，因為 `herd-start-work` 要求附上。不附 `speclink init --tools <名稱>`，因為已經啟用過的專案執行它會被拒絕。

這一刀不依賴 `add-herd-start-work`，所以不貼技能的標籤，左欄的那一步沿用既有的判斷。

### D7：沿用的元件

`SettingsCard`、`SettingsRow`、`SettingsPageHeader`、`ConfirmDialog`、`Button`，以及 Speclink Herd 的 `ProjectHeader`、`StepNote`。搬到 `@speclink/ui` 的元件都是原本在 Desktop 的，搬完後 `apps/desktop` 不留同名的。

## Implementation Contract

**`@speclink/ui` 新增的匯出**

- `ProjectSettingsView`、`ProjectSettingsColumn`、`ProjectSettingsProvider`（型別）、`PROJECT_SETTINGS_CATEGORIES`、`projectSettingsTrail`、`BUILTIN_TOOLS`、`CodeEditor`、`modKey`
- `ProjectSettingsView` 多一個可省略的 `contextAction`，畫在專案說明的標題右邊；Desktop 不給
- `ProjectSettingsProvider` 多一個可省略的 `watch(onChange)`，檔案改變時呼叫，回傳停止；Desktop 不給

**Tauri command**（都帶 `project`）

- 讀：`read_project_settings`（和 Desktop 的快照相同，另加 `configAgents`：有更新設定技能的 agent 代號）、`read_schemas`
- 寫：`write_workflow_fields`、`write_workflow_content`、`write_tools`、`write_schema`、`fork_schema`、`create_schema`、`delete_schema`
- `reveal_schema`

**結束 app**（不帶 `project`）

- `hold_quit { hold }`：有沒有沒儲存的修改；`quit_app`：直接結束
- 事件 `quit-asked`：要結束但被攔住了，由前端問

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

## 銳角檢查的結論

- 寫入的對象：每一個 command 都先確認專案在清單上、規格在本機，才交給 `speclink-desktop-core`；清單外、沒有啟用、規格在團隊伺服器上的專案，十種讀寫全部被拒，檔案不變，有測試逐一比對
- 要存的卡片：沒帶的那幾塊不動；欄位名稱寫錯時整個拒絕，不會看起來存好了卻什麼都沒寫
- 設定檔讀不懂時：拒絕寫入 `config.yaml`，內容不變；「AI 工具」寫的是另一份檔案，照常可用
- 產出流程的名稱：建立、複製與刪除都只收小寫字母、數字與連字號，`..`、`/` 與空字串到不了檔案系統；使用中的與內建的不能刪除
- 顯示資料夾：只接受讀取時回傳過的路徑，剛刪掉的、專案自己的與 `/` 都被拒
- 請 agent 更新：第一個指令是固定的文字加上清單裡的技能前綴，沒有使用者輸入的內容；寫入前由技能給使用者看差異
- 監看：掛不上時照樣能看，只是不會自己更新；重讀失敗、或檔案讀不懂時維持原樣，下次改變再讀
- 結束 app：沒有收到前端的通知時預設直接結束，不會卡住；前端重新載入時會清掉記號。前端當掉、又剛好有沒儲存的修改時，要用強制結束
- 已知的限制：同一個欄位兩邊都改時，儲存以畫面上的為準，畫面先說明檔案改變過，除非別人的修改剛好在通知到之前，先被使用者自己的動作讀到；換 AI 工具時 `.speclink.yaml` 的註解不會保留、規則整塊重寫時縮排會改變，都是引擎既有的寫法，和 Desktop 相同
- `apps/desktop/src` 沒有和 `@speclink/ui` 同名的元件，由 `uiSingleSource.test.ts` 把關

## Risks / Trade-offs

- [搬兩千多行，弄壞 Desktop] → 只搬不改，重讀的規則（D4）另外加上測試；測試跟著搬；先單獨提交這一步
- [編輯器在兩個版本的套件之間出錯] → 五個套件只留 `packages/ui` 一處相依，安裝後確認 `@codemirror/state` 只有一份
- [替 delegate 補方法的做法隨 Tauri 改版失效] → 補不上時寫進紀錄，app 照常能用，只是結束前不會問；Tauri 自己實作之後就可以拿掉
- [server-web 變大] → 建置後檢查檔案內容
- [兩個 app 同時改同一份設定] → 只寫入那一張卡的內容，其他鍵不動，和 Desktop 現在相同
- [Windows 與 Linux] → 儲存的快捷鍵文字依平台顯示，沿用 Desktop 的判斷
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
