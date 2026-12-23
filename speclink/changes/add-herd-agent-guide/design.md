## Context

左欄「正在做的事」優先讀 hc 標籤 `speclink.change`、`speclink.discussion`、`speclink.skill`（`add-herd-app-shell`）。標籤現在有一個來源：`speclink` 指令跑在 hc 終端機裡時會自己回報（`terminal-activity-report`）。使用者中途換題目、還沒跑指令時，只有 agent 自己知道，所以要教 agent 標記自己。

引擎以前也寫過規則檔：成對標記、只在缺少或過期時寫、不降級。後來移除，因為專案裡的規則檔會進版本控制，造成大量雜訊。這次寫的是使用者個人的規則檔，不進專案。

2026-12-23 查證的規則檔位置：Claude Code 是 `~/.claude/CLAUDE.md`；Codex 是 `~/.codex/AGENTS.md`，同資料夾有非空的 `AGENTS.override.md` 時只讀後者（官方文件）；Antigravity 的更新紀錄寫明 `~/.gemini/config/AGENTS.md` 是全域規則；Pi 是 `~/.pi/agent/AGENTS.md`。

## Goals / Non-Goals

**Goals:**

- 使用者同意一次，之後不必再維護這一段
- 使用者自己的規則一個字都不會被動到

**Non-Goals:**

- 安裝 hook 或外掛來標記（討論已排除）
- 寫入專案裡的 `CLAUDE.md`、`AGENTS.md`
- 英文版的內容與介面：第四步
- 設定的「Agent」與「更新」兩個分類：沒有內容的分類不先放，分別由 `add-herd-agent-start` 與 `add-herd-core-updates` 加入
- 保證 agent 一定照做：規則檔只是指示，左欄仍有其他來源

## Decisions

### D1：標記帶版本號與內容的短雜湊

段落的樣子：

```
<!-- SPECLINK-HERD:START v1 3f9a1c07 -->
## 在 Herdr 終端機裡工作
…
<!-- SPECLINK-HERD:END -->
```

`3f9a1c07` 是中間內容（換行統一成 LF、去掉頭尾空白）的 SHA-256 前八碼。讀到的內容重算後和它不同，就是使用者改過。

不採用的做法：在 app 的設定裡記住上次寫了什麼。使用者用 dotfiles 同步到另一台電腦時，那台沒有紀錄，會誤判成改過。

標記名稱用 `SPECLINK-HERD`，和引擎舊版的 `SPECLINK:START` 不同。`speclink update` 會移除舊標記的段落，名稱相同會被一起刪掉；要有一個測試確認引擎的移除函式不會動到新標記。

### D2：內容是一份資產，版本號由測試把關

內容放在 `apps/herd/core/assets/herdr-guide.zh-TW.md`，編譯進程式。版本號是 `guide.rs` 的常數。測試固定「版本號對應的雜湊」：內容改了而版本號沒加一，測試失敗並說明要加一。

第 1 版的內容：

```
## 在 Herdr 終端機裡工作
只在 $HC_TERMINAL_ID 有值時適用，沒有值就略過這一段。
- hc 管終端機和 agent（不是舊的 herdr 指令）。用法不確定時先跑 hc --skill 或 hc <指令> --help，不憑記憶寫參數。
- 開始或換了 Speclink 的工作時，標記自己。不確定是哪一個就先不標：
  hc label "$HC_TERMINAL_ID" speclink.change=<變更> speclink.skill=<技能>
  hc label "$HC_TERMINAL_ID" speclink.discussion=<討論>
- 使用者要你開別的 agent 時，開成看得到、能接手的終端機：
  hc run --bg --outlive-parent --name <名稱> --cwd <專案資料夾> --label speclink.change=<變更> -- <agent> "<第一個指令>"
- 測試、建置、伺服器：hc run --bg --name <名稱> -- <指令>
- 等結果用 hc wait，不寫 sleep 迴圈。
- 不替別的 agent 回答問題或同意權限。
- 不結束不是你開的終端機，不跑 hc server stop 或 hc server restart。
```

實作時對照當時的 `hc --skill` 再確認一次每個參數。

### D3：先算出狀態，再決定動作

`guide.rs` 分兩半，都不依賴 Tauri：

- 讀檔案內容得到狀態的純函式：`absent`、`current`、`outdated`、`newer`、`edited`、`broken`（附原因）
- 給內容與動作（寫入、換新、移除）得到新內容的純函式

app 啟動時每種 agent 只會走下表的一列：

| 使用者的選擇 | 狀態 | 動作 |
| --- | --- | --- |
| 還沒選過 | `absent` | 列入詢問的對話框 |
| 還沒選過 | 其他 | 視為已經同意（例如從另一台電腦同步過來） |
| 開 | `absent` | 寫入並通知（使用者自己刪掉整段時不算，見下） |
| 開 | `outdated` | 備份舊內容、換新、通知；版本號等於「略過的版本」時不動 |
| 開 | `current` | 不動 |
| 開 | `newer`、`edited`、`broken` | 不動，設定頁說明 |
| 關 | 任何 | 不動 |

「開」但檔案裡沒有這一段，而設定記得以前寫過，表示使用者自己刪掉了：把開關改成關，不再寫回去。

### D4：寫入時跟著連結走，並防止蓋掉剛改的內容

寫入前先解析到真正的檔案，在同一個資料夾寫暫存檔、沿用原檔的權限、再改名，所以連結仍是連結，中途失敗時原檔不變。改名之前再讀一次原檔，和開始時不同就以新內容重算。換行方式沿用原檔。

寫入的位置：已有段落時就地取代；沒有時加在檔案結尾，和前文隔一個空行。

### D5：備份與選擇存在 app 的設定資料夾

`settings.json` 和 `projects.json` 放在同一個資料夾，格式是 `{ "version": 1, "appearance": "system", "guide": { "claude": { "enabled": true, "written": 1, "createdFile": false, "skipVersion": null } } }`，寫入方式也相同（暫存檔加改名，壞掉時備份成 `.bak`）。更新前的段落存成 `guide-backup/<agent>.md`，只留最近一份。

設定檔壞掉時，這次啟動不做任何自動寫入：這時不知道使用者關過哪些。

### D6：用登入 shell 找 agent

從 Finder 打開的 app 拿到的 `PATH` 很短。`agents.rs` 執行一次使用者的登入 shell（`$SHELL -lic`），印出 `PATH`、`CLAUDE_CONFIG_DIR` 與 `CODEX_HOME`，前後加上固定的分隔字串，避免被 shell 設定檔自己印的東西干擾；逾時 5 秒，失敗時改看 app 自己的 `PATH` 加上 `~/.local/bin`、`/opt/homebrew/bin`、`/usr/local/bin`。然後在這些資料夾找 `claude`、`codex`、`pi`、`agy`。

結果在這次執行期間沿用，打開設定頁的「Herdr 用法」時重查一次。`add-herd-agent-start` 會用同一份結果開 agent。

### D7：設定頁沿用 @speclink/ui 的設定元件

沿用 `SettingsPageHeader`、`SettingsGroupHeader`、`SettingsCard`、`SettingsRow`、`SettingsLinkRow`、`SettingsChoice`、`Switch`、`NavItem`、`Callout`、`AlertDialog` 與 `sonner` 通知。分類的目錄放在 `apps/herd/src/settingsCatalog.ts`，一個分類一筆（名稱、圖示、頁面），之後的變更只加一筆。

左欄不換成分類欄（Desktop 的做法），因為左欄要持續顯示誰在等；分類列在主區的左側。

差異以「舊的那幾行、新的那幾行」逐行顯示，用既有的文字樣式，不加新的套件。

## Implementation Contract

**Tauri command 與資料**

- `guide_status`：回傳版本、完整內容，以及每種已安裝 agent 的 `{ id, name, path, enabled, state, reason, shadowedBy, canRestore }`；`state` 是 D3 的六種之一
- `guide_apply`：參數是 agent 清單，寫入或換新，回傳寫了哪些檔案與失敗的原因
- `guide_disable`、`guide_keep_mine`、`guide_restore`、`guide_diff`：各接受一種 agent
- `get_settings`、`set_appearance`
- 事件 `guide-updated`：啟動時自動更新了哪些檔案

**行為**

- 啟動檢查在連上 herdr-core 之後做一次；檔案存取在背景執行緒
- 一種 agent 失敗不影響其他種；失敗的列顯示一行原因，可以重試
- 詢問的對話框列出每個檔案的完整路徑，內容可以捲動，按鈕是「寫入」與「先不要」

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：六種狀態、三種動作、標記外逐位元組不變（含 CRLF、沒有結尾換行、空檔案）、連結、權限、改名前內容被改過、啟動時的決策表每一列、版本號與雜湊的把關、引擎的移除函式不動新標記
- `npm test -w apps/herd`：對話框、通知、設定頁
- 所有測試都用暫存的家目錄，不碰真正的 `~/.claude`

**範圍**

- 範圍內：上述檔案、設定頁的三個分類、外觀
- 範圍外：專案設定、開 agent、`speclink` 引擎

## Risks / Trade-offs

- [寫壞使用者的規則檔] → 只在同意後寫、暫存檔加改名、標記外逐位元組不變有測試、更新前有備份
- [agent 換了規則檔的位置] → 位置集中在一張表；設定頁顯示完整路徑，使用者看得出寫到哪裡
- [登入 shell 很慢或卡住] → 背景執行、逾時 5 秒、失敗時有備用的資料夾清單
- [規則太長，佔用每次對話的空間] → 第 1 版控制在 20 行以內，第一句讓不在 Herdr 的 agent 略過
- [多台電腦同步 dotfiles，版本不同] → 較舊的 app 不降級；雜湊寫在標記裡，不依賴本機紀錄
- [Windows 路徑與換行] → 家目錄與路徑以標準函式庫組合，換行沿用原檔；登入 shell 的部分以 `cfg(unix)` 包住，Windows 只看 `PATH`
- [既有輸出的回歸] → 不改引擎與 CLI，不影響 golden 與 `--json`

## Open Questions

沒有未決的問題。
