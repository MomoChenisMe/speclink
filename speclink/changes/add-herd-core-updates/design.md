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

HTTP 用戶端用 workspace 已經有的 `ureq`，版本比較用 `semver`。重新導向只接受同一個網域的 HTTPS。

### D2：比較的是執行中的版本

目前版本取 `server.status` 的 `version`，不執行 `hc --version`。執行檔已經換新、但 core 還是舊的時，也會顯示可以更新，按下後 `hc update` 會重新啟動 core，結果就是使用者要的。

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

這張表是純函式，輸入是狀態與檢查結果，輸出是上面六種之一。

### D4：更新交給獨立的程序

按下後執行 `hc update --json`，`hc` 用 `add-herd-app-shell` 找到的那一個。程序放在自己的程序群組，app 結束時不會被一起結束。不加 `--force`。

更新期間連線會中斷一次，左欄既有的自動接回會處理。更新的對話框這時維持開啟、不能關閉並顯示進行中，蓋住後面「hc 沒有在執行」的說明，所以使用者按不到「啟動 hc」；從設定頁按更新也是打開同一個對話框。結束後重讀 `server.status`，以實際的版本判斷成功或失敗，不只看結束碼。

逾時 10 分鐘。逾時只是停止等待、讓對話框可以關閉並說明，不結束那個程序，因為換檔換到一半被結束更危險。

### D5：檢查結果存在設定檔

`settings.json` 多出 `coreUpdate: { "checkedAt": 0, "version": null, "generation": null, "notes": null, "skipped": null }`。時間以系統時間計算；上次的時間在未來時（使用者改過時鐘）視為需要檢查。

app 開著時每小時看一次是否已滿 24 小時，所以電腦睡眠後也會補上。

### D6：更新說明是不可信的內容

`notes` 是外部來源的 Markdown，用 `@speclink/ui` 既有的 `Markdown` 元件顯示：不執行 HTML、不載入圖片，連結只接受 `https`，以預設瀏覽器打開。超過 20,000 字時截斷並附上官方頁面的連結。

## Implementation Contract

**Tauri command**

- `core_update_state`：`{ kind, current, latest, notes, installedBy, command, checkedAt, lastError, skipped }`，`kind` 是 `notConnected`、`notChecked`、`upToDate`、`needsNewerHerd`、`managed`、`available`、`updating` 之一
- `check_core_update`：立刻檢查一次，回傳同樣的內容
- `skip_core_update`：略過目前的最新版
- `update_core`：只在 `kind` 是 `available` 時執行，其他情況回傳錯誤；同時只能有一個
- 事件 `core-update-state`：狀態改變時送出

**畫面**

- 左欄下方：只在 `available`、`managed`、`needsNewerHerd`、`updating`，而且沒有略過時出現
- 設定的分類「更新」：和左欄下方同一個條件時，旁邊有圓點。用 `NavItem` 的 `badge` 放 `StatusDot`，另有給螢幕閱讀器的文字；`settingsCatalog.ts` 的分類多一個選填的判斷，由 `SettingsView` 決定要不要顯示，不寫死分類名稱
- 按下後打開對話框（沿用 `AlertDialog` 的外框），設定的「更新」頁用同一份內容
- 沿用 `SettingsCard`、`SettingsRow`、`Callout`、`CopyButton`、`Button`、`Markdown`、`StatusDot`，不加新元件到 `@speclink/ui`

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：決策表每一列、版本比較（含預先發佈版）、壞掉或過大的 `latest.json`、非同網域的重新導向、24 小時的計算（含時鐘往回）、更新成功、失敗與逾時（以假的 `hc` 腳本），並確認沒有任何路徑會加上 `--force`
- `npm test -w apps/herd`：左欄的提示、對話框、設定頁
- 測試不連官方網址，也不碰使用者的 hc

**範圍**

- 範圍內：檢查、提示、更新 herdr-core、設定的「更新」分類
- 範圍外：第一次安裝、Speclink Herd 自己的更新

## Risks / Trade-offs

- [更新後 agent 中斷] → 依賴 hc 官方的保證；手動任務在有 agent 工作時實際更新一次
- [官方網址或格式改變] → 檢查失敗不出聲，設定頁看得到原因；其他功能不受影響
- [更新到一半 app 被結束] → 更新是獨立的程序，下次打開以實際版本為準
- [官方版本檔被竄改] → 只用來顯示與比較；下載與驗證由 `hc update` 負責，app 不使用 `targets` 裡的網址
- [Windows 與 Linux] → 決策與解析三個平台都測；執行更新的部分以 `cfg(unix)` 包住，Windows 留到第四步
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
