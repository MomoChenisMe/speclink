## Context

2026-12-25 查證的事實：

- `speclink-desktop-core` 的 `search_workspace_at` 只找一個專案，內容是進行中變更的全文與討論記錄，沒有規格、手冊與已封存
- 各種清單都有名稱與一行說明：`list_changes_at`、`list_discussions_at`、`list_specs_at`、`list_manual_pages_at`、`archived_changes_at`。規格的清單只有需求的數量，沒有標題
- 規格的需求標題固定是 `### Requirement: ` 開頭的一行，`speclink-core` 的 `spec_detail` 已經在數它，但沒有交出標題
- 快捷鍵只有 `apps/herd/src/shortcuts.ts` 一張表，設定頁列出的快捷鍵也從這裡來；對話框開著時會擋下快捷鍵
- `packages/ui` 沒有指令面板的元件，也沒有相依 `cmdk`；對話框只有 `AlertDialog`，沒有 `Dialog`
- 變更在 worktree 裡做的，看板靠 worktree 的資料夾認出是哪個 agent 在做，不只看標籤

## Goals / Non-Goals

**Goals:**

- 記得幾個字就到得了，不必先想在哪個專案、哪一頁
- 打字時不卡

**Non-Goals:**

- 找全文：規格、手冊與已封存都要另外建索引；名稱與需求標題已經夠用
- 在搜尋裡執行動作（開工、換主題）
- 找不在清單上的專案
- 放進 Desktop

## Decisions

### D1：先讀成一份名單，在前端比對

`apps/herd/core/src/search.rs` 的 `search_entries` 逐一專案讀出名單：種類、名稱、一行說明；規格另外帶需求標題。不回傳任何文件的全文。

讀取沿用 `speclink-desktop-core` 的清單，和看板、手冊與已封存三頁是同一份資料。規格例外：`list_specs_at` 沒有需求標題，也不能只重讀改過的檔案，所以直接讀檔並依名稱排序；一行說明與需求標題的規則和它相同，都在 `speclink-core`（`spec_detail` 與新增的 `requirement_names`）。變更的一行說明是卡片上那一行，沒有說明的規格不寫佔位的文字。討論只列還沒封存的。名單多帶變更的 worktree 資料夾，打開變更時才能立刻知道有沒有 agent 在做，不必先讀那個專案的看板。

前端拿到後在記憶體裡比對。3,000 個項目逐一比對字串只要幾毫秒，不必做索引。

不採用的做法：每打一個字就請 Rust 重找一次。每次都要重讀檔案。

### D2：打開搜尋時才讀，並記住結果

第一次打開搜尋時逐一專案讀取，一個專案讀完就送回一次。之後再打開時先用記住的名單，同時在背景重讀；規格檔案依修改時間與大小決定要不要重新解析。

結果更新時，選到的那一項以種類、專案與名稱記住，不因為前面多了項目而改變。那一項不見了時不改選別的，免得正要按下的 Enter 打開沒有選的東西；只有剛輸入文字或第一次有結果時才自動選第一項。

不採用的做法：開 app 就讀所有專案。沒用到搜尋時白做，也拖慢啟動。

### D3：agent 直接用既有的狀態

agent 的名單來自 `herd-state` 事件，不經過 `search_entries`，所以打開的瞬間就有。

### D4：比對與排序放在一個純函式

`apps/herd/src/search.ts` 的 `match(entries, query, currentProject)`：以空白切成詞，每個詞都要出現在名稱、說明或需求標題其中之一，用 `@speclink/ui` 的 `matchesQuery` 比對；先比名稱符合，再比目前的專案，最後照原本清單的順序。已封存取最近的在前，資料夾名稱沒有日期的排在最後。

一項只寫一行：說明與需求標題裡符合最多詞的那一個，一樣多時寫說明。agent 寫正在做的事，已封存的寫日期，這兩個不比對。

### D5：對話框用既有的元件

`SearchDialog.tsx` 用 `AlertDialog`、`Input` 與 `Button`，和 Speclink Herd 其他對話框相同，不為它新增 `Dialog`；差別只有點外面不會關閉，所以輸入框旁邊有關閉按鈕。搜尋框和其他頁同一種樣子（`Input` 的 `pill`，放大鏡在框內）。不用 `SearchField`：它不收 `ref`、按鍵事件與 combobox 要的 aria 屬性。

清單依 WAI-ARIA 的 combobox 做法：焦點留在輸入框，按到對話框的空白處或它後面的底色時也一樣，用 `aria-activedescendant` 指出選到的那一項。分組標題、選到的樣子與捲進畫面和技能跳窗的清單共用 `OptionList.tsx`；`SkillList` 本身是表單裡的欄位，選了不會打開東西，所以不直接用它。

對話框開著時終端機不拿焦點（`terminal/session.ts`）：搜尋開著、剛開的 agent 換到主區時，焦點被拿走再搶回來會把已經打的字選起來，下一個字就蓋掉它。

輸入法選字時的方向鍵與 Enter 不處理，沿用終端機那邊判斷輸入法組字中的做法。

不採用的做法：加入 `cmdk`。需要的只有上下選擇，多一個套件要在三個 app 之間維持同一份。

### D6：打開的動作沿用既有的導覽

選到一項後呼叫 `App.tsx` 既有的導覽：進入終端機、詳情堆疊、四頁。換專案時先換專案再推入那一份，所以左上角回到那個專案的清單。變更與討論有好幾個 agent 在做時，進入哪一個和點看板的卡片相同。

手冊停在哪一頁改由 `App.tsx` 記住，搜尋才能指定。打開時請專案頁重新確認狀態，問到之前不收起詳情：主區可能正停在剛剛還沒有 Speclink 的同一個專案。

變更或討論剛被封存時，沿用詳情頁「已經封存」的說明，多一個按鈕打開封存的那一份。變更的名稱可以重複用，封存過好幾次時是最近的那一份，資料夾名稱沒有日期的當成最舊，和引擎的 `archived_change_name` 相同；這條規則放在 `@speclink/ui` 的 `latestArchived`。討論轉出的變更原本取最舊的一份，三處（共用的討論頁、Desktop、Speclink Herd）一起改用它，寫的日期與打開的才會是同一份。

⌘K 加進 `shortcuts.ts`；它在搜尋自己開著時也有作用，在其他對話框開著時沒有。

## Implementation Contract

**Tauri command**

- `search_entries`：參數是一個 `Channel`；每讀完一個專案送出 `{ project, entries: [{ kind, name, line, headings?, worktree? }], failed: string | null }`，全部讀完時結束

`kind` 是 `change`、`discussion`、`spec`、`manual`、`archived`。手冊的 `name` 是檔名、`line` 是標題；已封存的 `name` 是封存目錄的名稱，帶日期；`worktree` 是變更所在的 worktree 資料夾。最後一份名單可能在 command 結束之後才到，所以前端看哪些專案還沒有名單，不看 command 結束了沒。

**失敗時**

- 一個專案讀不到：那一份的 `failed` 是原因，其他專案照常；只有一部分讀不到時，`entries` 仍有讀得到的
- 沒有 Speclink、還沒啟用，或規格在團隊伺服器上的專案：`entries` 是空的，不算失敗
- hc 沒有連上：名單照常讀，因為讀檔案不需要 hc；打開之後主區先是連線的說明，和點左欄的專案一樣，接回來之後是選到的那一份

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：五種名單、需求標題、沒有 Speclink、讀不到、檔案沒改就不重新解析
- `cargo test -p speclink-core`：`requirement_names` 與 `spec_detail` 的數量一致
- `npm test -w apps/herd`：比對與排序的每一種情況、3,000 項的比對時間、每條需求的情境，加 jest-axe
- `npm test -w packages/ui` 與 `npm test -w apps/desktop`：名稱封存過好幾次時取最近的那一份

**範圍**

- 範圍內：搜尋的名單、比對、對話框、快捷鍵；名稱封存過好幾次時打開哪一份
- 範圍外：各頁自己的搜尋框、`speclink discuss search`、Desktop 的搜尋

## 銳角檢查的結論

- 讀取的範圍：`search_entries` 不收路徑，只讀左欄清單上的專案，前端指定不了別的資料夾。每次重讀都重新確認資料夾還在、規格在本機
- 回傳的內容：只有名稱、一行說明與需求標題，沒有全文；名稱與說明都不寫進記錄檔
- 由專案檔案來的文字：名稱、說明、標題與讀不到的原因一律當純文字顯示，不經過 Markdown，裡面的 HTML 或網址不會有作用；太長的截短在一行裡
- 輸入的文字：只在記憶體裡比對子字串，不是正規表示式，也不送到後端；畫面上帶回輸入的文字時不解讀 `$&` 這類替換記號
- 打開的對象：只能是名單裡的一項，用種類、專案與名稱指定，不會因為名單更新而換成別的；真正讀檔時由各頁原本的 command 再檢查一次名稱
- 打開之前剛改變：agent 的名單永遠是最新的，已經結束的不會列出；變更與討論封存或刪除之後，詳情頁說明它到哪裡去了。選到的那一項已經不在名單上時，Enter 沒有作用
- 按鍵：選字的 Enter、按住不放的 Enter 都不會打開；有沒儲存的專案設定時，先問要不要捨棄
- 記住的規格：修改時間或檔案大小變了就重新解析，讀不到內容的不記住。只有內容換了、兩者都相同時才會是舊的，影響的只有搜尋的結果
- 已知的限制：專案一個一個讀，其中一個在沒有回應的網路磁碟上時，排在它後面的會一直顯示還在讀；agent 與已經讀到的照常可以找

## Risks / Trade-offs

- [規格很多，第一次讀得慢] → 一個專案一個專案送回，先用先到的
- [結果更新時選到的那一項跳走] → 以名稱記住選擇，不記位置
- [⌘K 和終端機裡的程式衝突] → ⌘ 的組合鍵本來就由 app 處理，不送進終端機
- [Windows 與 Linux] → 快捷鍵目前只在 macOS 有作用，和其他快捷鍵相同；按鈕在三個平台都能用
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
