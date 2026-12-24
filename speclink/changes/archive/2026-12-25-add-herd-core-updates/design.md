## Context

2026-12-23 查證的事實：

- 官方在 `https://releases.herdr.dev/core/latest.json` 提供最新版資訊，欄位有 `version`、`generation`、`notes`（Markdown）與 `targets`
- `hc update` 下載最新版、換掉執行檔並重新啟動 core，執行中的終端機不中斷；`--json` 有機器可讀的輸出。執行檔已經是最新、但執行中的 core 較舊時，它也會重新啟動 core
- `server.status` 回傳執行中的 `version` 與 `installed_by`；後者是套件管理程式的名稱，一般安裝時是 null
- 由套件管理程式安裝時，`hc update` 會拒絕
- 不加 `--force` 時，`hc update` 拒絕換到另一代的版本

app 支援的溝通方式是第 1 代（`add-herd-app-shell`）。

## Goals / Non-Goals

**Goals:**

- 使用者知道有新版，並自己決定時機
- 更新不影響任何正在工作的 agent

**Non-Goals:**

- 自動更新、排程更新（討論已排除）
- 更新 Speclink Herd 自己：第四步
- 更新 Herdr 視窗、Speclink 指令
- 退回舊版、選擇版本
- 替使用者執行 Homebrew 等工具

## Decisions

### D1：直接讀官方的版本檔，不執行 hc

`updates.rs` 以 HTTPS 讀 `latest.json`，逾時 10 秒，內容上限 256 KB，只解析 `version`、`generation`、`notes`。請求只帶一般的 User-Agent `speclink-herd`，不帶版本、作業系統或任何識別資料。

不採用的做法：執行 `hc update` 看結果。它沒有「只檢查」的選項，執行了就會更新。

HTTP 用戶端用 workspace 已經有的 `ureq`，版本比較用 `semver`，比較網域用 `url`。重新導向只接受同一個網域的 HTTPS，最多轉 3 次；`ureq` 自己不跟，由 `updates.rs` 看過要轉到哪裡再跟。

檢查失敗時不更新上次檢查的時間，所以下一次每小時的查看就會再試，直到成功。

版本比較不看加號後面的建置資訊。官方的版本讀不懂時當成這次檢查失敗；執行中的版本讀不懂時比不出新舊，不說有新版。

### D2：比較的是執行中的版本

目前版本取 `server.status` 的 `version`，不執行 `hc --version`。執行檔已經換新、但 core 還是舊的時，也會顯示可以更新，按下後 `hc update` 會重新啟動 core，結果就是使用者要的。

連上之後問不到 `server.status`（core 太忙，或正在重新啟動）時，每 2 秒再問一次，直到問到或連線又變了。已經知道的版本只在斷線時作廢，不因為有一次問不到就當成沒連上。

### D3：能不能按「更新」由一張表決定

依序判斷，取第一個符合的：

| 條件 | 畫面 |
| --- | --- |
| 沒連上 | 連上之後才能比較 |
| 還沒有任何成功的檢查 | 還沒檢查 |
| 最新版不比執行中的新 | 已經是最新 |
| 最新版的 `generation` 大於 1 | 先更新 Speclink Herd |
| `installed_by` 有值 | 用原本的方式更新，附指令 |
| 其他 | 「更新」按鈕 |

`installed_by` 對應的指令：`homebrew` 是 `brew upgrade herdr-core`，`mise` 是 `mise upgrade herdr-core`；`nix` 說明要改自己的 Nix 設定；其他名稱不給指令。這和 `hc update` 拒絕時給的說明相同（herdr-core 的 cli/update.rs，2026-12-23 查證）。

這張表是純函式，輸入是狀態與檢查結果，輸出是上面六種之一。正在更新，或等太久而還在背景更新時（D4），不看這張表。

### D4：更新交給獨立的程序

按下後執行 `hc update --json`，`hc` 用 `add-herd-app-shell` 找到的那一個。程序放在自己的程序群組，app 結束時不會被一起結束。不加 `--force`。

更新期間連線會中斷一次，左欄既有的自動接回會處理。更新的對話框這時維持開啟、不能關閉並顯示進行中，蓋住後面「hc 沒有在執行」的說明，所以使用者按不到「啟動 hc」；從設定頁按更新也是打開同一個對話框。結束後重讀 `server.status`，以實際的版本判斷成功或失敗，不只看結束碼；問不到版本時說明等不到 core 回來，不說還是原本的版本。成功時顯示的是實際換成的版本，它比上次檢查到的新時再檢查一次。換成新版之後，最多再等 10 秒讓左欄也接回來才算結束，否則對話框一關，使用者會短暫看到「啟動 hc」。

`hc` 的錯誤輸出寫到暫存檔，標準輸出丟掉，都不用管線：app 先結束時管線會斷，更新會停在換到一半。

逾時 10 分鐘。逾時只是不再擋住畫面：對話框說明更新還在背景進行，可以關閉。不結束那個程序，因為換檔換到一半被結束更危險。那個程序還在執行時不能再開始一次；`update_core` 一直等到它結束，所以逾時之後的成功與失敗都看得到，失敗時寫在對話框與設定頁。

### D5：檢查結果存在設定檔

`settings.json` 多出 `coreUpdate: { "checkedAt": 0, "version": null, "generation": null, "notes": null, "skipped": null }`。時間以系統時間計算；上次的時間在未來時（使用者改過時鐘）視為需要檢查。

app 開著時每小時看一次是否已滿 24 小時，所以電腦睡眠後也會補上。開發版與安裝版共用設定檔，還不用檢查時也重讀一次，另一邊查到的新版才看得到。

`coreUpdate` 只是檢查的紀錄，內容讀不懂時當成還沒檢查過，其他設定不受影響。

### D6：更新說明是不可信的內容

`notes` 是外部來源的 Markdown，用 `@speclink/ui` 既有的 `Markdown` 元件顯示：不執行 HTML、不載入圖片，連結只接受 `https`，以預設瀏覽器打開。超過 20,000 字時截斷並附上官方更新紀錄（herdr-core 儲存庫的 `CHANGELOG.md`）的連結。

`Markdown` 元件會載入圖片，所以交給它之前先把圖片的寫法改成連結。連結的點擊由外層攔下，只有 `https` 開頭的交給預設瀏覽器，其他的不做事；連結上的右鍵選單也關掉，它的「打開連結」會讓視窗自己換頁。

## Implementation Contract

**Tauri command**

- `core_update_state`：`{ kind, current, latest, notes, installedBy, command, checkedAt, lastError, skipped }`，`kind` 是 `notConnected`、`notChecked`、`upToDate`、`needsNewerHerd`、`managed`、`available`、`updating`、`overdue` 之一；`overdue` 是等太久、還在背景更新。`checkedAt` 是毫秒，0 是還沒有成功檢查過；`skipped` 是有沒有略過目前的最新版
- `check_core_update`：立刻檢查一次，回傳同樣的內容
- `skip_core_update { version }`：略過畫面上的這一版；記得的最新版已經不是它時不略過，使用者還沒看過新的那一版
- `update_core`：只在 `kind` 是 `available` 時執行，其他情況回傳錯誤；同時只能有一個。等到有結果才回傳，成功時是換成了哪一版
- 事件 `core-update-state`：狀態改變時送出

**畫面**

- 左欄下方：只在 `available`、`managed`、`needsNewerHerd`、`updating`、`overdue`，而且沒有略過時出現
- 設定的分類「更新」：和左欄下方同一個條件時，旁邊有圓點。用 `NavItem` 的 `badge` 放 `StatusDot`，另有給螢幕閱讀器的文字；`settingsCatalog.ts` 的分類多一個選填的判斷，由 `SettingsView` 決定要不要顯示，不寫死分類名稱
- 按下後打開對話框（沿用 `AlertDialog` 的外框），設定的「更新」頁用同一份內容
- 沿用 `SettingsCard`、`SettingsRow`、`Callout`、`CopyButton`、`Button`、`Markdown`、`StatusDot`，不加新元件到 `@speclink/ui`

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：決策表每一列、版本比較（含預先發佈版）、壞掉或過大的 `latest.json`、非同網域的重新導向、24 小時的計算（含時鐘往回）、更新成功、失敗、逾時與逾時之後才失敗（以假的 `hc` 腳本），並確認沒有任何路徑會加上 `--force`
- `npm test -w apps/herd`：左欄的提示、對話框、設定頁
- 測試不連官方網址，也不碰使用者的 hc

**範圍**

- 範圍內：檢查、提示、更新 herdr-core、設定的「更新」分類
- 範圍外：第一次安裝、Speclink Herd 自己的更新

## 銳角檢查的結論

- 外部的版本檔：最多讀 256 KB（解壓縮之後），讀到第 256 KB 加一個位元組就放棄；整個檢查最多 10 秒。解不開、少欄位、版本讀不懂都算檢查失敗，留著上次的結果。系統查網域名稱的時間不受 10 秒限制，但檢查在背景做，不影響畫面
- 轉址：比對通訊協定、網域與連接埠三者，不能從 HTTPS 換成 HTTP，也不能轉到別的網站
- 送出的資料：請求只有固定的 User-Agent，沒有查詢參數；測試比對整個請求的標頭
- 更新說明：HTML 丟掉、圖片改成連結、只有 `https` 能打開。版本號要能解析才會顯示
- 執行的指令：參數固定是 `update --json`，沒有任何內容來自版本檔或前端。`hc` 只從 `PATH` 的絕對路徑與固定的幾個位置找
- 什麼時候能執行：`update_core` 自己重新判斷是不是 `available`，不相信前端；已經有一個在執行時拒絕
- 失敗不會安靜地過去：找不到 `hc`、結束碼不是 0、結束碼是 0 但版本沒變、結束了但等不到 core 回來、等太久，各有自己的說明；等太久之後才失敗的也說
- 設定檔的檢查紀錄被改壞或手動改過：最多讓提示出現或不出現，不會讓其他設定回到預設值。下載哪一版由 `hc update` 決定，它也不會換到另一代
- 時鐘：上次檢查的時間在未來時當成需要檢查，不會因為往回調就永遠不查
- 已知的限制：HTTPS 的憑證用 `ureq` 內建的清單，公司網路若以自己的憑證攔截連線，檢查會失敗，設定頁寫出連不到發佈網站；其他功能不受影響

## Risks / Trade-offs

- [更新後 agent 中斷] → 依賴 hc 官方的保證；手動任務在有 agent 工作時實際更新一次
- [官方網址或格式改變] → 檢查失敗不出聲，設定頁看得到原因；其他功能不受影響
- [更新到一半 app 被結束] → 更新是獨立的程序，下次打開以實際版本為準
- [官方版本檔被竄改] → 只用來顯示與比較；下載與驗證由 `hc update` 負責，app 不使用 `targets` 裡的網址
- [Windows 與 Linux] → 決策與解析三個平台都測；執行更新的部分以 `cfg(unix)` 包住，Windows 留到第四步
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
