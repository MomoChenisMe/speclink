## Context

`App.tsx` 用 `inSettings` 與 `configuring` 兩種狀態把主區換成設定或專案設定，左欄 `ProjectColumn` 一直是專案清單。設定頁的分類在主區左邊（`SettingsView.tsx`），上方一列寫「設定」與「完成」。專案設定上方一列是返回、標題與 `ProjectHeader`。

2026-12-25 查到的事實：

- Speclink Desktop 的設定模式已經是「左欄換成分類加搜尋」（`SettingsColumn.tsx`、`settingsCatalog.ts` 的 `matchAppSettings`），搜尋比對分類名稱與每一頁的列標籤
- Speclink Desktop 的最近開啟清單存在 WebView 的 `localStorage`（鍵 `speclink.recentWorkspaces`，最多 20 筆），別的程式沒有可靠的讀法。它的設定資料夾裡有一個 `tabs.json`，是 2026 年 7 月的舊版留下的，現在沒有程式在寫
- `Found`（找到的專案）由 Herd 的核心在每次重讀終端機時算，只有路徑、名稱與終端機數量
- `useCoreUpdate` 的 `noticed` 是「要提示有新版」的唯一條件，左欄那一行與設定的圓點都用它；`update()` 會打開對話框顯示進度
- 詢問寫入規則檔的對話框只在連上 hc、而且有沒選過的 agent 時出現。使用者之後才裝的 agent 也用同一個對話框

## Goals / Non-Goals

**Goals:**

- 六個畫面和設計稿並排時，排法、尺寸與顏色相同，亮色與深色都是
- 在 Speclink Desktop 開過的專案，在 Speclink Herd 勾一下就能加入

**Non-Goals:**

- 設計稿「一般」裡的「顯示語言」：定在第四步，另開討論
- 設計稿「一般」裡的「終端機字型大小」：現在沒有這個功能，討論裡也沒有談到，不在重排畫面時順便加
- 「伺服器」分類與「連到伺服器」：定在第四步，沒有內容的分類不列
- 改各設定頁的欄位、儲存方式與檢查
- 讓 Speclink Herd 改 Speclink Desktop 的清單，或反過來：只有單向的讀

## Decisions

### D1：設定打開時整個左欄換掉

`ProjectColumn` 在設定模式不畫，換成新的 `SettingsColumn`：同樣的寬度、底色、標題列與放大鏡，下面依序是返回（`NavItem`，`ArrowLeft`，字是「設定」）、`SearchField`、分類（`NavItem`）。「更新」的圓點照舊。左欄下方的「加入專案」「設定」與 hc 那一行在這時不出現。

`settingsCatalog.ts` 的每個分類加 `rows`（那一頁的列標籤在字典的鍵），比對方式照 Desktop 的 `matchAppSettings`：不分大小寫，分類名稱或任一列標籤包含就列出。找不到時寫「沒有符合的設定」，右邊的內容不變。離開設定時清掉搜尋的字。

目前的分類由 `App.tsx` 保存，`SettingsView` 只畫內容：寬 664、置中，標題用 `SettingsPageHeader`，加上一行說明。右邊沒有上方那一列；最上面留 28px 的空白可以拖動視窗。

離開的方式是返回與 Esc，回到打開前的主區。點系統通知與按 ⌘J 照舊會離開設定並進入那個 agent。拖資料夾進左欄在設定裡沒有作用，因為看不到清單。

不沿用 Desktop 的 `SettingsColumn`：它有自己的分類與分組，而且寬度與標題列不同；共用的零件（`NavItem`、`SearchField`、`SettingsPageHeader`、`SettingsCard`）已經都在 `@speclink/ui`。

### D2：專案設定是專案的一頁

專案設定頁最上面用 `ProjectBar`（`restyle-herd-project-view` 做的）：四頁都沒有選取，右邊的「專案設定」是選取的樣子（`aria-pressed`）。設定檔讀不懂的專案，左邊是「Agent」。

- 按四頁中的一頁：離開專案設定，打開那一頁
- 按「技能」：打開技能跳窗，專案設定留在後面
- 再按一次「專案設定」：沒有作用
- Esc：回到打開前選到的 agent 或專案，和現在相同

這三種離開都先經過現有的「要不要捨棄」。主區左邊是 `ProjectSettingsColumn`，寬 200、底色 `bg-sidebar`、右邊一條線，內容照 Desktop，不改。

`ProjectHeader` 沒有人用了，整個檔案移除。專案的名稱在左欄，選取的是正在設定的那個專案。

### D3：Desktop 另外寫一份路徑清單

最近開啟清單改變時，以及每次打開 app 讀完清單後，Speclink Desktop 把它寫到自己的設定資料夾：

```json
{ "version": 1, "projects": ["/work/mobile-app", "/work/infra"] }
```

檔名 `recent-projects.json`，順序和清單相同（最新在前）。本機的項目寫資料夾，遠端而有本機資料夾的寫那個資料夾，沒有本機資料夾的不寫。不寫名稱、連線、帳號或憑證。內容沒有變時不寫；先寫到暫存檔再換名，讀的人不會讀到一半。寫不進去時只記在 log，Desktop 的其他功能不受影響。

`localStorage` 的清單仍是唯一的來源，這個檔案只是副本，Desktop 自己不讀它。

不採用的做法：

- 直接讀 WebView 的儲存區：檔案格式是各平台 WebView 的內部格式，三個平台不同，app 開著時還會鎖住
- 改成由 Desktop 的後端保存清單：要搬移既有資料，只為了讓另一個 app 讀，不值得
- 讀 `tabs.json`：現在沒有程式在更新它

### D4：Herd 讀出來和找到的合在一起

`apps/herd/core/src/desktop_projects.rs` 讀 `app.speclink.desktop` 設定資料夾裡的那個檔案（和 Speclink Herd 自己的設定資料夾同一層）。檔案不存在、讀不懂或版本不是 1 時當成沒有，不說明。

`Found` 加三個欄位：`agents`（在裡面的 agent 數量，`terminals` 照舊是全部）、`speclink`（有沒有 Speclink：資料夾裡有 `speclink/` 或 `.speclink.yaml`）、`desktop`（Speclink Desktop 開過）。

合併的規則：

- 以實際路徑比對，同一個資料夾只有一筆；worktree 換成主資料夾
- 已經在清單上的、家目錄與已經不存在的資料夾不列
- Desktop 開過的不必是 git 專案
- 有終端機在裡面的在前面，其他的照 Desktop 的順序

這份清單和現在一樣隨狀態推送，對話框開著時會跟著變。

每一項右邊只寫一句，第一個成立的：

| 情況 | 右邊 |
| --- | --- |
| 有 agent | 有 1 個 agent 在跑 |
| 只有終端機 | 有 2 個終端機在跑 |
| 都沒有 | Speclink Desktop 開過 |

名稱下面是路徑（家目錄寫成 `~`）與「已經有 Speclink」或「還沒有 Speclink」。每一項是一張有框的卡，整張都能點。「選資料夾…」移到清單上面，按鈕寫「加入 2 個」，沒有勾時寫「加入」並停用。

### D5：搜尋視窗的下方一列

最下面固定一列寫「↑ ↓ 選擇」「↩ 打開」「esc 關閉」，按鍵用 `Kbd` 的新變體 `keycap`（有框、底色 `bg-muted`）；設定頁的快捷鍵也換成它。讀取中與讀不到的說明在這一列上面。

輸入框沒有外框，高 50，佔滿整列。符合的字用 `@speclink/ui` 的 `HighlightText` 標示，名稱與說明都標。

拿掉關閉按鈕之後，只用滑鼠的人沒有辦法關閉，所以按視窗外面的暗處也會關閉，焦點回到打開前的地方。

### D6：更新的提示卡

`CoreUpdateCard` 用 `noticed` 決定出現，畫在右下角，寬 330，樣子和 app 其他的通知相同（`sonner`，不會自己消失，`role="status"`，不搶焦點）。

| hc 的狀態 | 說明 | 按鈕 |
| --- | --- | --- |
| 可以更新 | 現在是 0.1.23。更新時 agent 和終端機都不會中斷，畫面會短暫重新連線。 | 更新、改了什麼、知道了 |
| 由套件管理程式安裝 | 現在是 0.1.23，要用原本的安裝方式更新。 | 改了什麼、知道了 |
| 要先更新 Speclink Herd | 要先更新 Speclink Herd。 | 改了什麼、知道了 |

- 「更新」直接開始，進度與失敗的原因在現在的對話框
- 「改了什麼」打開現在的對話框，內容不變，「略過這一版」也在裡面
- 「知道了」收起卡片，同一版之後不再出現，重開 app 也一樣。左欄那一行與設定的圓點照舊

「知道了」記在 `localStorage` 的 `speclink-herd.core-update-seen`，內容是版本號。它和「略過這一版」不同：略過會連左欄那一行也收起來，所以存在設定檔。

對話框開著時不出現，關閉後才出現。主區是 agent 而且右欄打開時，卡片往左讓開右欄，不蓋住右欄最下面的按鈕；終端機卡下方的快捷鍵提示也不蓋住。

### D7：第一次開啟

規則檔的詢問在「已安裝的每一種 agent 都還沒選過」時是第一次開啟，其他時候（例如之後才裝了 Pi）維持現在的標題與內容。

第一次開啟時，標題是「第一次開啟 Speclink Herd」，先列三行，每行前面是打勾：

| 行 | 右邊 |
| --- | --- |
| Herdr 核心 hc | 連上的版本 |
| speclink | 內建 |
| 找到的 agent 的名稱 | 找到 4 個 |

再來是說明、每一種 agent 的勾選與檔案位置、要寫入的完整內容，按鈕是「先不要」與「加入並開始」。說明不只寫 `CLAUDE.md`：會寫到哪幾個檔案由勾選決定。

對話框只在連上 hc 之後才問（現在的規則），所以第一行一定有版本。一種 agent 都沒有安裝時沒有東西要寫，和現在一樣不出現。

## Implementation Contract

**行為**：照各規格的需求。

**資料**

- Desktop：`recent-projects.json`，格式見 D3
- Herd 核心推送的 `found`：`{ path, name, terminals, agents, speclink, desktop }`
- Herd 前端：`localStorage` 的 `speclink-herd.core-update-seen`，例如 `0.1.24`；不能用時這次照常收起，下次打開會再出現

**失敗時**

- Desktop 寫不進檔案：只記在 log
- Herd 讀不到或讀不懂：只列有終端機的專案，不說明
- 勾選之後資料夾不見了：沿用現在加入失敗的說明

**怎麼確認完成**

- `npm test -w apps/desktop` 與 Desktop 後端的測試：清單改變時寫檔、遠端沒有資料夾的不寫、內容沒變不寫、寫不進去時不影響清單
- `cargo test -p speclink-herd-core`：D4 的合併規則每一條，包含路徑大小寫不同、worktree、不存在的資料夾、壞掉的檔案與別的版本
- `npm test -w apps/herd`：設定的搜尋、返回與 Esc、專案設定的三種離開、加入專案的三種右邊文字與按鈕、搜尋的三種關閉、提示卡的三種狀態與「知道了」、第一次與之後的詢問，加 jest-axe
- 1400×780 的視窗截圖和設計稿的「設定」「專案設定」「加入專案」「搜尋」「hc更新」「第一次開啟」並排，亮色與深色各一次

**範圍**

- 範圍內：這六個畫面，以及 Desktop 寫出最近開啟的路徑
- 範圍外：各設定頁的欄位、hc 的更新流程、規則檔的內容、Desktop 的畫面

## Risks / Trade-offs

- [設定打開時看不到誰在等] → 設計稿如此，討論裡已經決定；macOS 有系統通知與 Dock 的數字。Windows 與 Linux 還沒有系統通知，要離開設定才看得到
- [Desktop 沒有更新或沒有再打開過，清單就是空的] → 和現在相同，選資料夾仍然可以用。安裝新版的 Desktop 並打開一次之後，檔案就會有原本的清單
- [設定資料夾多了一份路徑清單] → 只有本機路徑，權限和同一個資料夾裡的其他檔案相同；使用者在 Desktop 移除一筆，檔案也跟著移除
- [每次重讀終端機都要讀那個檔案並檢查最多 20 個資料夾] → 都是讀檔案狀態，不執行 git；檔案沒有變時沿用上一次讀到的清單
- [提示卡一直留在右下角] → 按「知道了」就不再出現；它不擋右欄與快捷鍵提示
- [三個平台的設定資料夾位置不同] → 都用 Tauri 給的位置，兩個 app 的資料夾一定在同一層；測試用暫存資料夾，路徑逐段組合
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試；Desktop 的 `localStorage` 格式不變

## Open Questions

沒有未決的問題。
