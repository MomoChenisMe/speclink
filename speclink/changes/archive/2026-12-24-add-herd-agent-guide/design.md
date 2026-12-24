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
  hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion=<討論> speclink.skill=<技能>
- 使用者要你開別的 agent 時，開成看得到、能接手的終端機（Codex 要寫成 codex --no-daemon）：
  hc run --bg --outlive-parent --name <名稱> --cwd <專案資料夾> --label speclink.change=<變更> -- <agent> "<第一個指令>"
- 測試、建置、伺服器：hc run --bg --name <名稱> -- <指令>
- 等結果用 hc wait，不寫 sleep 迴圈。
- 不替別的 agent 回答問題或同意權限。
- 不結束不是你開的終端機，不跑 hc server stop 或 hc server restart。
```

實作時對照當時的 `hc --skill` 再確認一次每個參數。2026-12-23 對照 hc 0.1.23 後改了兩處：

- 標記討論時一併清掉 `speclink.change`、寫上 `speclink.skill`：左欄優先顯示變更，而且沒有技能標籤就不顯示名稱，只寫討論標籤的話，左欄會停在舊的變更
- Codex 要加 `--no-daemon`：`hc --skill` 寫明沒有它的話，Codex 的指令會在 hc 之外執行，拿不到 `HC_TERMINAL_ID`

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

「開」但檔案裡沒有這一段，而設定記得以前在同一個檔案看過它，表示使用者自己刪掉了：把開關改成關，不再寫回去。用同一個檔案的其他 agent 也一樣，暫時換到別的資料夾的，換回來時才關。這一段是 app 移除的時不算（用同一個檔案的另一種關掉了，而這一種當時換到別的資料夾），由對話框重新詢問。

使用者改了 `CLAUDE_CONFIG_DIR` 或 `CODEX_HOME` 時，規則檔換了位置，不算刪掉。新的位置還沒有這一段時算「還沒選過」，由對話框列出新的檔案重新詢問；舊位置的那一段留著不動。略過的版本與備份跟著檔案記，不會帶到新的檔案，換回來時也和之前一樣，在別處同意過也不影響。規則檔的連結改指到另一個檔案時也是這樣。取捨：連結換成一般的檔案（有些編輯器存檔時會這樣），或指到的檔案搬走、連結跟著改，都算另一個檔案，按過的「還原」與「保留我的」不算數；換新時照常通知，也可以再還原。

程式碼區塊裡的標記不算，使用者可能在規則檔裡貼了一段範例。前面的區塊忘了收尾時照算，否則 app 會認不出自己寫的段落。後面又有別的區塊時，這兩種情況看起來很像：把後面的圍欄以「在區塊裡」與「不在區塊裡」各讀一次，前者比較正常才算範例，分不出來時照算。先比沒收尾與在區塊裡又打開一個的次數，一樣多時才比用較長圍欄收尾的次數。取捨：檔案裡有好幾個用較長圍欄收尾的區塊時，仍可能認錯；同樣的圍欄順序兩種讀法都說得通，只看圍欄沒有全對的做法。

### D4：寫入時跟著連結走，並防止蓋掉剛改的內容

寫入前先解析到真正的檔案，在同一個資料夾寫暫存檔、沿用原檔的權限、再改名，所以連結仍是連結，中途失敗時原檔不變。改名之前再讀一次原檔，和開始時不同就以新內容重算。換行方式沿用原檔。

寫入的位置：已有段落時就地取代；沒有時加在檔案結尾，和前文隔一個空行。

### D5：備份與選擇存在 app 的設定資料夾

`settings.json` 和 `projects.json` 放在同一個資料夾，寫入方式也相同（暫存檔加改名，壞掉時備份成 `.bak`）。格式是：

```json
{
  "version": 1,
  "guide": {
    "claude": { "enabled": true }
  },
  "guideFiles": {
    "/Users/me/.claude/CLAUDE.md": {
      "agents": ["claude"], "seen": true, "createdFile": false, "skipVersion": null, "backup": null
    }
  }
}
```

- `guide` 是使用者對每種 agent 的選擇：開或關
- `guideFiles` 是每個規則檔的紀錄：在用它的 agent（開著，而且同意寫入或看過這一段）、看過這一段、檔案是 app 建立的、略過的版本，以及更新前的段落（只留最近一份）。跟著檔案記而不跟著 agent 記，因為兩種 agent 可以連到同一個檔案，也可以換到別的檔案

一個真正的檔案只有一筆紀錄，記在連結指到的路徑。檔案搬走、原處改成連結時，紀錄跟著它到新的路徑。連到另一個有紀錄的檔案時，看那個檔案的紀錄；好幾個檔案都改成連到同一個沒有紀錄的檔案時，以有略過版本的那一筆為準。暫時換到別的資料夾的 agent 仍算在用；關掉一種 agent 時，它不再用任何檔案。沒有 agent 用的檔案，只留下是不是 app 建立的。

檔案裡沒有這一段而重新寫入，使用者自己刪掉、app 移除了這一段，或沒有 agent 用這個檔案之後，先前的備份與略過的版本都不算數。更新之前先存好備份，存不進去就不更新。

保存時留著看不懂的欄位：開發版與安裝版共用這個檔案，那可能是較新的版本寫的。

設定檔壞掉時，這次啟動不做任何自動寫入：這時不知道使用者關過哪些。打開 app 之後、連上 herdr-core 之前才變得讀不到，也一樣。

外觀不存在這裡。它和 Desktop 一樣用 `@speclink/ui` 的 `readThemePreference` 與 `writeThemePreference` 存在 localStorage，不另做一套保存。取捨：開發版與安裝版各記各的外觀。

### D6：用登入 shell 找 agent

從 Finder 打開的 app 拿到的 `PATH` 很短。`agents.rs` 執行一次使用者的登入 shell（以 `-` 開頭的名稱執行 `$SHELL -ic`，和終端機打開它的方式相同；不用 `-l`，因為 csh 與 tcsh 的 `-l` 不能和別的參數一起用），由它叫 `/bin/sh` 印出 `PATH`、`CLAUDE_CONFIG_DIR` 與 `CODEX_HOME`，所以各種 shell 用同一句話就能問。前後加上固定的分隔字串，避免被 shell 設定檔自己印的東西干擾。shell 放在自己的工作階段（`setsid`），不會搶走打開 app 的那個終端機；逾時 5 秒就連同它正在執行的程式一起結束。失敗時改看 app 自己的 `PATH` 加上 `~/.local/bin`、`/opt/homebrew/bin`、`/usr/local/bin`。然後在這些資料夾找 `claude`、`codex`、`pi`、`agy`。

結果在這次執行期間沿用，打開設定頁的「Herdr 用法」時重查一次。`add-herd-agent-start` 會用同一份結果開 agent。

### D7：設定頁沿用 @speclink/ui 的設定元件

沿用 `SettingsPageHeader`、`SettingsGroupHeader`、`SettingsCard`、`SettingsRow`、`SettingsLinkRow`、`SettingsChoice`、`Switch`、`NavItem`、`Callout`、`AlertDialog` 與 `sonner` 通知。分類的目錄放在 `apps/herd/src/settingsCatalog.ts`，一個分類一筆（名稱、圖示、頁面），之後的變更只加一筆。

左欄不換成分類欄（Desktop 的做法），因為左欄要持續顯示誰在等；分類列在主區的左側。

差異以「舊的那幾行、新的那幾行」逐行顯示，用既有的文字樣式，不加新的套件。

## Implementation Contract

**Tauri command 與資料**

- `guide_status`：參數 `recheck` 表示重新找一次裝了哪些 agent；回傳版本、完整內容，規則檔的位置是不是確定的（`certain`），以及每種已安裝 agent 的 `{ id, path, enabled, state, edited, reason, shadowedBy, canRestore, kept }`；`state` 是 D3 的六種之一，`edited` 表示使用者改過這一段（比 app 新的也算），關掉之前要先說明，`kept` 表示使用者選了保留檔案裡的內容、不換成這一版。產品名由介面字典提供
- `guide_apply`：參數是 agent 清單與 `replaceEdited`，寫入或換新，回傳寫了哪些檔案與失敗的原因；使用者改過的段落只有 `replaceEdited` 為真時才換掉
- `guide_disable`、`guide_keep_mine`、`guide_restore`、`guide_diff`：各接受一種 agent
- `get_settings`：設定檔壞掉時備份檔的位置
- 事件 `guide-updated`：啟動時自動更新了哪些檔案

**行為**

- 啟動檢查在連上 herdr-core 之後做一次，由畫面開始聽事件後的第一次 `guide_status` 觸發，通知才不會在視窗準備好之前送出而漏掉；檔案存取在背景執行緒
- 登入 shell 沒有回答時，規則檔的位置只是推測：只更新找得到的舊段落，不寫入新的段落，不把找不到當成使用者刪掉了，也不主動詢問；使用者自己在設定頁打開開關時照寫
- 一種 agent 失敗不影響其他種；失敗的列顯示一行原因，可以重試，標記壞掉或檔案讀不到的也一樣；檔案、權限或設定檔變了之後，不再顯示舊的原因
- 兩種 agent 用同一個規則檔（其中一個是連結）時，「還原」「保留我的」與備份對兩種都有效；關著的那一種不能還原
- 詢問的對話框列出每個檔案的完整路徑，內容可以捲動，按鈕是「寫入」與「先不要」

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：六種狀態、三種動作、標記外逐位元組不變（含 CRLF、沒有結尾換行、空檔案）、連結、權限、改名前內容被改過、啟動時的決策表每一列、版本號與雜湊的把關、引擎的移除函式不動新標記
- `npm test -w apps/herd`：對話框、通知、設定頁
- 所有測試都用暫存的家目錄，不碰真正的 `~/.claude`

**範圍**

- 範圍內：上述檔案、設定頁的三個分類、外觀
- 範圍外：專案設定、開 agent、`speclink` 引擎的行為

## Risks / Trade-offs

- [寫壞使用者的規則檔] → 只在同意後寫、暫存檔加改名、標記外逐位元組不變有測試、更新前有備份
- [agent 換了規則檔的位置] → 位置集中在一張表；設定頁顯示完整路徑，使用者看得出寫到哪裡
- [登入 shell 很慢或卡住] → 背景執行、逾時 5 秒、失敗時有備用的資料夾清單
- [規則太長，佔用每次對話的空間] → 第 1 版控制在 20 行以內，第一句讓不在 Herdr 的 agent 略過
- [多台電腦同步 dotfiles，版本不同] → 較舊的 app 不降級；雜湊寫在標記裡，不依賴本機紀錄
- [Windows 路徑與換行] → 家目錄與路徑以標準函式庫組合，換行沿用原檔；登入 shell 的部分以 `cfg(unix)` 包住，Windows 只看 `PATH`
- [既有輸出的回歸] → 引擎只公開兩個既有的函式（`resolve_symlink_target`、`fence_marker`），並把設定檔差異的逐行比較抽成 `compare_lines` 共用；指令的輸出不變，不影響 golden 與 `--json`

## 銳角檢查的結論

實作完成後，以 audit 清單的三種角色（壞蛋、懶惰的開發者、搞混的開發者）逐項檢查：

- **寫入的路徑**：前端只能送 agent 的代號（enum），不能送路徑；路徑只來自 `agents.rs` 的表。`CLAUDE_CONFIG_DIR` 與 `CODEX_HOME` 是空字串或相對路徑時當成沒有設定。不需要修改。
- **連結**：跟到真正的檔案才寫，連結本身不變；指到還不存在的檔案時在那裡建立；繞圈的連結讀取就失敗，回報系統的原因。兩種 agent 連到同一個檔案時只寫一次，關掉其中一個不會移除另一個還在用的段落，略過的版本、備份與「app 建立的」跟著檔案記，對另一個仍然有效；另一個還沒選過、只因為檔案裡有這一段才算開著時，也從此記成開著。
- **權限**：沿用原檔的權限；唯讀的檔案不以改名繞過去。取捨：改名會產生新的檔案，所以原檔的硬連結、擁有者與 macOS 的延伸屬性不會保留。
- **換掉之前的空檔**：改名前再讀一次，和開始時不同就重新決定，最多 5 次。最後一次讀取到改名之間仍有極短的空檔，一般的檔案系統沒有辦法完全消除，接受。
- **登入 shell 的輸出**：只讀兩個固定標記之間的三行，最多 1 MB，標記之間多一行或少一行都不採用；輸出只用來找執行檔與資料夾，不會被執行。沒有回答時位置算不確定，不自動寫入新的段落。
- **壞掉的設定檔**：看不懂的改名成 `.bak`，讀不到的留在原處；這次啟動不自動寫入，也不詢問。讀不到時每一個會寫入的動作都在動規則檔之前停下來。規則檔換好之後設定才存不進去時，仍會說明寫了哪些檔案。
- **預設值**：沒選過就是不寫；`replaceEdited` 是必填參數，畫面只有「換成新的」會送出 `true`。
- **連結與版本的能力**：`opener:allow-open-url` 只放行這個 repo 的網址。
- **測試不碰真正的家目錄**：以 macOS 的 `sandbox-exec` 禁止讀寫 `~/.claude`、`~/.codex`、`~/.pi`、`~/.gemini` 與 app 的設定資料夾，並禁止寫入家目錄的其他地方，`speclink-herd-core` 的測試仍全部通過。

## Open Questions

沒有未決的問題。
