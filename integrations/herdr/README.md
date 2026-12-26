# speclink：Speclink 的 Herdr mod

[English](README.en.md)

在 [Herdr](https://herdr.dev) 裡開一個面板，看目前專案的變更與討論，按一下就把技能交給對的 agent、開工，或叫 Speclink 開詳情。全程不用手打變更名稱、不用找視窗。

![Herdr 視窗：左邊是階段徽章與 Agent 清單，右邊是 Speclink 面板](../../docs/assets/screenshots/zh-TW/herdr-panel.png)

## 一個變更怎麼走

面板依階段和章建議下一步，所以大多時候只要按列上那一顆鈕：

1. **提案中**：按「開工」，新 agent 開在目前的工作區。有開 worktree 流程時，會先問要用 worktree 還是直接 apply。
2. **進行中**：列上看得到 agent 和任務進度。只剩手動任務時，有 worktree 的建議 `worktree-merge`，沒有的建議 `quality`。
3. **程式任務做完，有 worktree**：按 `worktree-merge` 合併回主分支。沒有 worktree 就跳過這一步。
4. **已就緒**：按 `quality`。跑的時候名稱旁邊是藍色圖示，兩站都蓋章後變成紫色。
5. **兩站都蓋章**：按 `archive+commit` 封存並提交。

要跑別的技能時按 `⋯`。

## 面板有什麼

面板有兩種放法。兩種都不搶鍵盤，專案都跟著目前焦點所在的終端機走，切 space 就換專案。

- **停靠**：用複製出來的 `speclink` 版面（見「安裝」），面板常駐在視窗最右邊一欄，和終端機並排。`⌘⇧S` 開關這一欄，拖動邊界可以改寬度。每個 space 各自記住開或關，切 space 會還原，還沒記過的 space 預設打開，所以用不到 Speclink 的專案關一次就好。
- **彈出**：其他版面按 `⌘⇧S` 開關面板，面板是一個可以拖動的浮動視窗。也可以在指令面板（`⌘⇧P`）選「Speclink：面板」。

面板的內容：

- **頂端**：Logo 和專案名稱，下面一行寫「目前的工作區 · 分支」。右邊是「路線圖」和「技能」兩顆鈕。
- **目前分頁**：目前分頁的 agent 在做某個變更或討論時，那一列左邊有藍色色帶和淡藍的底，agent 那一行標「目前分頁」。那一列捲到畫面外或卡片收起來時看不到標示，要捲動或打開卡片。
- **變更**：提案中、進行中、已就緒三張卡常駐，標題有階段顏色的圓點和數量。每一列有波次、名稱、review 和 verify 的章、worktree 標記、任務進度。被擋住的列會變淡，並寫出在等誰。
- **討論**：討論卡與已轉出卡。已轉出但還有刀沒轉出的討論留在討論卡，因為下一步還要 propose。
- **做這個變更或討論的 agent**：列上顯示 agent 的位置與狀態，點了切過去。狀態和左邊 Agents 清單相同：做事中是轉動的圓弧，閒置是空心圈，做完是實心點，等你回答是一顆膠囊。膠囊寫出 agent 在等什麼：「在等你允許」是要你同意它跑指令或改檔，「在問你問題」是它問了你一個問題，「在等你登入」是要你登入。原因是 agent 自己回報的（Claude Code 會報前兩種）；沒有回報原因的 agent 只寫「在等你回答」。左邊的 Agents 清單不分原因。變更的比對順序是 `speclink.change` 標籤、worktree 路徑、Claude Code 外掛回報的 `speclink.focus` 標籤。討論只看 `speclink.discussion` 標籤。標籤由開工、面板的技能鈕、技能跳窗和下面的 hook 貼上。agent 跑做變更或討論的 speclink 指令時，speclink CLI 自己也會貼，見「追蹤直接打的指令」。寫提案的 agent 停下來後，不算在變更上；從討論提案時，它留在那場討論的列上（討論卡或已轉出卡），實作要另外開工。
- **還沒記錄的討論**：discuss 要先查資料、問完問題，才會建立討論記錄，這段時間可能要幾十分鐘。在那之前，討論卡最上面會先放一列「討論中，還沒記錄」，名稱是 agent 的標題，也看得到 agent 的位置與狀態。記錄建立後，agent 會移到正式的那一列。討論封存後，這個 agent 就不在討論卡上了。
- **技能鈕**：每列放建議的下一步，建議怎麼決定見「各階段的技能」。`⋯` 在列上展開這一列其他能用的技能，按一下就送出，規則和建議的那一顆相同，見「技能會送給誰」。沒有其他技能的列沒有 `⋯`。滑鼠停在鈕上會寫出會送給誰。
- **開工**：變更列上的鈕，在目前的工作區為這個變更開一個專用的新 agent。見下面的「開工」。
- **技能**：頂端的鈕或 `⌘⇧N` 開跳窗，選技能和搭配的變更或討論。要開新分頁、放到輸入框或勾多個變更時用它。見下面的「技能跳窗」。
- **附加鈕**：名稱旁邊的對話圖示，把變更或討論的名稱接到目前分頁的輸入框，不送出。目前分頁沒有 agent，或 agent 在等你回答時，這顆鈕會變灰。
- **叫 Speclink 開頁面**：點變更列或討論列開它的詳情頁，點列首的波次數字或頂端的「路線圖」開路線圖。點左上角的 Logo 切到這個 space 的專案並顯示看板；專案沒初始化或 space 在別台機器上時，只叫出 app。

每張卡可以收合，超過 5 列會摺疊成「還有 N 個…」，每一列都有複製鈕。

### 左邊的側欄

只在 `speclink` 版面。

- **階段徽章**：Spaces 清單的專案列會依階段寫出變更的數量，順序和顏色都和面板的卡片相同：提案中和進行中是圓點加數字，已就緒是綠色的 `✓2`。數量是 0 的階段不顯示。游標移上去會寫出階段名稱。約 30 秒更新一次。
- **Agents 清單**：左下的清單依 space 分組，順序和 Spaces 清單相同。每個 space 裡再分 已完成、執行中、閒置，收起 space 時標題右邊寫各狀態的數量。等你回答的 agent 不分 space，放在最上面的「需要你」。有自己分頁的 agent 不再重複接在開它的 agent 底下。在做變更的 agent，列尾有階段顏色和任務進度，沒取過名的分頁會寫變更名稱，比對規則和面板相同。標題旁的圖示是排序選單，可以切回依狀態排序。

### 終端機的 Cmd+點

在 `speclink` 版面，按住 `⌘` 點終端機裡變更資料夾的路徑（例如 agent 印出的 `speclink/changes/add-a/tasks.md`），桌面 app 會開那個變更的詳情頁。點 `speclink/discussions/<slug>.md` 會開那場討論。worktree 裡的路徑也開主專案的頁面，還沒搬到 `speclink/` 的舊專案（`openspec/`）一樣認得。

封存的變更、規格檔和其他路徑照 Herdr 原本的方式開。終端機在別台機器、沒裝桌面 app，或 app 不認得 `speclink://` 網址時，也照原本的方式開。

第一次複製這一版 mod 時，Herdr 會把它加進當時顯示的個人版面（版面檔的 `link_handlers`）。不想讓那個版面這樣開，就從清單刪掉 `speclink`。

### 語言

介面跟隨系統語系，中文系統用中文，其他系統用英文。改系統語言後要重開 Herdr。

範圍是 Speclink 的面板和技能跳窗，以及 Herdr 內建的畫面：左邊的側欄、分頁列、狀態列、設定頁、檔案和變更面板、右鍵和新增分頁的選單。

內建畫面不用複製就能翻。Herdr 所有 mod 共用同一份 JS 環境，所以面板載入時會讓畫面上的字串先查 `i18n.js` 的對照表，查不到就維持英文。Herdr 更新新增的句子會先是英文，不會壞。檔案樹的名稱和差異內容不經過對照表，資料夾叫 `Settings` 也不會被翻。

### 不是 Speclink 專案時

目前的 space 不是 Speclink 專案時，面板顯示一張提示卡，寫出專案資料夾和「初始化」鈕。沒有「路線圖」。「技能」還在，跳窗會直接開「我的技能」頁，因為自己裝的技能不用初始化也能用。

按「初始化」會開一個新分頁，在專案資料夾執行 `speclink init`。它會逐題問要產生哪些 agent 的檔案，答完才寫入。不想初始化就關掉那個分頁。初始化完成後，面板在 10 秒內換成變更清單。

只有「沒有初始化」會顯示這張卡。其他問題（例如找不到 `speclink`、設定檔壞掉）仍然顯示紅字。

### 各階段的技能

| 狀態 | 能用的技能（粗體是建議的下一步，也是列上顯示的那一顆） |
| --- | --- |
| 提案中，沒被擋 | **apply**、analyze、ingest、drift、commit |
| 提案中，沒被擋，還有程式任務，`worktree` 開啟，還沒有 worktree | 同上，再多一個 apply-with-worktree，放在 apply 旁邊。列上有開工鈕時它收在 ⋯ 裡，因為開工已經能選 worktree |
| 提案中，被擋 | apply（灰掉，列上顯示這一顆）、analyze、ingest、drift、commit |
| 進行中 | **apply**、ingest、drift、verify、quality、review、analyze、commit |
| 進行中，只剩手動任務 | 同上，但建議改成 **quality**，也沒有開工鈕 |
| 進行中，只剩手動任務，兩站都蓋章 | 同上，建議留在 **apply**，由它處理手動任務，不用再跑一次 quality |
| 已就緒 | **quality**、review、verify、archive、archive+commit、ingest、drift、commit |
| 已就緒，兩站都蓋章而且章有效 | 同上，但建議改成 **archive+commit** |
| 任何階段，有 worktree | 多一個 worktree-merge，少了 archive 和 archive+commit（要先合併才能封存）。程式任務做完後，不管有沒有蓋章，建議都是 **worktree-merge**，合併後再跑 quality |
| 討論重新定案，變更還沒更新 | 建議改成 **ingest** |
| 討論中 | **discuss** |
| 已定案，或還有刀沒轉出 | **propose --from-discussion**、discuss |

`archive+commit` 送出的指令和 Claude Code mod 相同：`/speclink-archive + /speclink-commit <變更>`。Claude Code 只把第一個斜線指令當成指令，後面的是它的參數，模型封存後會接著提交。技能跳窗裡它是 `archive` 的一個做法，一次只能開一個，因為同時提交會互相影響。

### 章的圖示

變更列的名稱旁邊有 review 和 verify 的章，圖示和桌面 app 的看板卡片相同。形狀分站別，顏色分狀態。還沒開始的站不顯示。

| 狀態 | review | verify | 顏色 |
| --- | --- | --- | --- |
| 已蓋章，章有效 | 打勾的徽章 | 打勾的盾牌 | 紫色 |
| 已蓋章，其後有變動（要重跑） | 驚嘆號徽章 | 驚嘆號盾牌 | 琥珀色 |
| 工單開著 | 印章 | 盾牌 | 藍色 |
| agent 正在跑 | 印章 | 盾牌 | 藍色，會呼吸 |

判斷方式和 `speclink archive` 相同：工單開著的站不看章；章要任務數沒變、程式任務都做完、範圍內的檔案內容沒變。`quality` 會讓兩站一起顯示「正在跑」，還沒有工單時也一樣。已蓋章的站維持蓋章的樣子。

### 追蹤直接打的指令（選用）

從面板和技能跳窗開始的工作，面板都知道。在 agent 裡直接打字時，面板靠下面兩種方式知道：

- **speclink CLI 自己回報**（0.19.0 之後發布的版本，不用裝）：任何 agent 在 Herdr 的終端機裡跑做變更或討論的 speclink 指令，而且指令成功時，CLI 替那個終端機貼 `speclink.change` 或 `speclink.discussion`。算數的指令是 `new change`、`instructions apply --change`、帶 `--change` 的 `task done`、`in-progress add`、`review prepare`、只帶一個名稱的 `archive`，以及帶 `--slug` 的 `discuss new`、`discuss context`、`discuss add-round`、`discuss conclude`。`show`、`status` 這類查詢不算。CLI 直接連 `HC_TERMINAL_SOCKET`，不執行 `hc`，最多等 0.1 秒，不改變指令的輸出。不在 Herdr 裡時什麼都不做。設 `SPECLINK_TERMINAL_REPORT=false` 就關掉。測過的 hc 版本是 0.1.22。Codex 預設的沙盒會擋住回報，見「已知限制」。
- **hook**（選用）：CLI 不知道是哪個技能在跑，也要等 agent 跑完第一個算數的指令才會貼。hook 補上三件事：貼 `speclink.skill`、送出訊息當下就貼，以及 `/clear` 時清掉標籤。沒裝 hook 時，直接打字開始的工作要等第一個算數的指令跑完，那一列才看得到 agent，在那之前開工鈕也還在。

**Claude Code：** 在 `~/.claude/settings.json` 加上這段，新開的 session 就會生效：

```json
"hooks": {
  "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "node \"$HOME/.config/herdr-app/mods/speclink/label-skill.mjs\"", "timeout": 5 }] }],
  "PostToolUse": [{ "matcher": "Skill|Bash", "hooks": [{ "type": "command", "command": "node \"$HOME/.config/herdr-app/mods/speclink/label-skill.mjs\"", "timeout": 5, "async": true }] }],
  "SessionStart": [{ "matcher": "clear|resume", "hooks": [{ "type": "command", "command": "node \"$HOME/.config/herdr-app/mods/speclink/label-skill.mjs\"", "timeout": 5 }] }]
}
```

三個 hook 各管一件事：

- **`UserPromptSubmit`**：訊息開頭是 `/speclink-…` 時記下技能，以及第一個參數寫的變更或討論。哪些字算名稱見下面。
- **`PostToolUse`**：模型自己叫用技能時，記下技能和參數。叫用 discuss 或 propose 而參數沒寫出名稱時只記下技能，因為 agent 可能剛標好名稱。agent 跑了會動到變更或討論的 speclink 指令時，記下名稱。所以指令沒帶名稱、用一般句子下指令、提案新建的變更、討論新建的 slug 都認得出來。指令帶路徑（`~/.local/bin/speclink`）或先存進變數（`S=…; $S discuss …`）也認得。`show`、`status` 這類查詢不算，可能只是提到。它在背景跑，不會拖慢指令。從討論建立變更（`new change … --from-discussion`）時，討論標籤會留著，指令裡的討論名稱是變數或中文時也一樣。
- **`SessionStart`**：`/clear` 和 `/resume` 換了對話，清掉舊的標籤。在 Speclink Herd 按「重新打開」不算：接回的是同一段對話，標籤留著。

名稱的寫法是小寫英數，以單一連字號分隔，和 speclink 建立變更與討論時收的相同，例如 `export-plan`。變更的技能（例如 `/speclink-ingest plan.md`）第一個參數不是這種寫法時，只記下技能，原本的變更不變。

`/speclink-discuss` 或 `/speclink-propose --from-discussion` 後面的字這樣判斷：

| 後面的字 | 記下什麼 |
| --- | --- |
| 只有一段，而且是名稱的寫法 | 技能和討論名稱 |
| 第一段是名稱的寫法、後面還有別的字，而且專案裡有同名、還沒封存的討論 | 技能和討論名稱 |
| 第一段有中文等非英文的字，而且專案裡有同名、還沒封存的討論 | 技能和討論名稱 |
| 其他，例如網址、檔案路徑、一句題目 | 只有技能 |

第二、三列要查專案時，hook 會跑一次 `speclink discuss list --json`，最多等 2 秒；查不到就當成沒有這場討論。

送出 `/speclink-…` 指令，或以 `/clear`、`/resume` 換了對話時，hook 也會清掉 `speclink-herd.task`。那是 agent 自己寫的一句在做什麼，Speclink Herd 拿來當左欄的名稱；換了工作就不算數。其他訊息不會清掉它。

hook 用的是安裝時複製的檔案。這個 repo 裡的改了之後，要重新安裝面板才會換成新的，見「更新 mod」。

它們不會輸出任何東西，也不會擋住訊息。不在 Herdr 裡時什麼都不做。在 Speclink Herd 以外用 `--resume` 接回的對話，要等下一個指令才認得出來。

**Codex：** 在 `~/.codex/hooks.json` 加上這段，路徑換成你的絕對路徑。開 Codex 時它會問要不要信任這個 hook，選信任才會生效。它認得訊息開頭的 `$speclink-…`。

```json
{
  "hooks": {
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "node /Users/you/.config/herdr-app/mods/speclink/label-skill.mjs", "timeout": 5 }] }]
  }
}
```

**Pi：** 在 `~/.pi/agent/settings.json` 加上這段，路徑換成你的絕對路徑。它認得訊息開頭的 `/skill:speclink-…` 和 Pi 跑的 speclink 指令，新對話和接回的對話會清掉舊的標籤。

```json
{ "extensions": ["/Users/you/.config/herdr-app/mods/speclink/pi-labels.ts"] }
```

### 讓 agent 自己派工（選用）

Claude Code 本身不認得 `hc`。你在 Herdr 裡對它說「開工下一波」時，它只會用自己的子 agent，面板上看不到。裝了 `herdr-speclink` 技能，它才會用 `hc` 開新分頁，並貼上面板認得的標籤：

```bash
node scripts/herdr/install-skill.mjs
```

腳本把 `integrations/herdr/skills/` 裡的兩個技能複製到 `~/.claude/skills/`（設了 `CLAUDE_CONFIG_DIR` 時是它底下的 `skills/`），新開的 session 就會載入。再跑一次就是更新：

| 技能 | 做什麼 | 開了之後 |
| --- | --- | --- |
| `herdr-speclink` | 開分頁派工 | 你自己看每個分頁，回答它的問題，決定下一步 |
| `herdr-speclink-lead` | 一個 agent 統籌一批變更，做到封存並提交 | 它回答其他 agent 對流程的問題、決定順序，只在幾種情況找你 |

**`herdr-speclink`**：可以對 agent 說「開工下一波」「用新分頁對 add-auth 跑 quality」，它會一個變更開一個分頁，不替那些分頁回答問題。工作屬於別的專案時，分頁開在那個專案的 space。你也可以叫它等結果，例如「開工後等它們做完再告訴我」。這個技能只給 Claude Code 用，而且只在 Herdr 的終端機裡有作用。

**`herdr-speclink-lead`**：在 Herdr 或 Speclink Herd 的終端機打開 Claude Code，輸入這一句。範圍可以是整個專案、幾場討論或幾個變更，沒寫就是整個專案：

```
/goal 用 herdr-speclink-lead 技能，全部做到封存並提交
```

也可以從 Speclink Herd 開始：在專案的「變更」頁按「全部做到封存」。它開一個新的 Claude Code，把統籌整個專案的那一句放進輸入框，你看過、改好範圍再按 Enter。還沒有這個技能時會先問要不要加入。由它加入的技能，之後有新版時會自動更新，在設定的「Herdr 用法」可以看差異、還原或移除；用安裝腳本裝的不會自動更新，要重跑腳本，或在同一個地方按「換成新的」。

- **每個變更一個 agent**，照 `speclink plan` 的順序開工。專案開了 worktree 流程時，同一波各自在自己的 worktree 同時做；主資料夾一次只給一個變更。
- **每個變更最多停兩次**，等統籌者看過才往下：在 worktree 做完並提交之後（接著合併、實測手動任務、跑品質關卡），以及兩站都沒有必修之後（接著蓋章、封存、提交）。直接在主資料夾做的只停第二次。
- **啟動就是核可手動任務（`[M]`）由 agent 實測**，通過就自己打勾，並寫下怎麼測的。測不到的不會打勾，會照實寫明。
- **只有這幾種情況會找你**：權限視窗、信任資料夾或系統授權；要花錢；要求互相矛盾，或要刪掉說好的內容；標了 `**Waits for**` 的刀；agent 測不到的手動任務；主資料夾有別的還沒提交的檔案擋住合併（改到既有的檔案、已經 `git add`，或和要合併的檔案占同一個位置）；同一個變更的 agent 連續兩次出錯；前一個統籌者留下、停著的 agent 要不要接手。權限視窗一律由你自己按。專案的資料夾還沒有信任過時，它會在開工前先說，等你按過一次才開其他 agent。
- **提案提交之後才會開工**：還沒提交的當成你還在寫，它不會動，也不會帶進別人的提交，其他變更照常合併。途中隨時可以再加；要它現在就做還沒提交的那一個，在指令裡寫出名稱。
- **你自己開的分頁它不碰**：分頁只是寫完提案、忘了關，那個變更照常開工；其他情況都當成有人在做，不會再開一個，結束時列出是哪個終端機。
- **一律不推送**，也不發版、不安裝。每個變更都只提交在這台電腦上。
- **用量比較大**：每個變更一個 agent，品質關卡還會再開子 agent。想省的話把範圍寫小，例如只寫一場討論。

等待的時候可以隨時對統籌者說話，例如「先不要做 add-chart」。剩下的事都要等你或別人時，`/goal` 會再問它幾次才顯示暫停（Goal paused），那不是出錯；處理好之後對它說一句，它就接著做。

自己寫腳本開 agent 時，貼上這些標籤，面板就認得：

| 標籤 | 值 | 作用 |
| --- | --- | --- |
| `herdr.space` | space 的 id（`hc get $HC_TERMINAL_ID --json` 的 `labels`） | Herdr 在那個 space 開分頁放它。沒有就藏在背景 |
| `speclink.change` | 變更名稱 | agent 出現在那個變更的列上，開工鈕消失 |
| `speclink.discussion` | 討論的 slug | agent 出現在那場討論的列上 |
| `speclink.skill` | 完整的技能名稱，例如 `speclink-apply` | 判斷主資料夾有沒有 apply 在跑，以及哪個 agent 在討論但還沒記錄 |

```bash
hc run --bg --json --no-parent --cwd "$PWD" \
  --label herdr.space="$SPACE" --label speclink.change=add-auth --label speclink.skill=speclink-apply \
  claude "/speclink-apply add-auth"
```

### 技能會送給誰

依序找，找到就停：

1. 正在做這個變更的 agent。
2. 目前分頁的 agent。
3. 都沒有就開新分頁，跑技能跳窗上次選的 agent。沒選過就跑最常用且已安裝的 agent。分頁用 `hc run` 開，標籤在建立時就貼好，畫面切到新分頁。

每一步都會檢查 agent 所在的資料夾。有 worktree 的變更要在 worktree 裡跑技能；archive、worktree-merge、apply-with-worktree 要在主資料夾跑。agent 在別的資料夾就換下一步。有 worktree 但裡面沒有 agent 時，apply 鈕會改送 apply-with-worktree，接續原本的 worktree。按鈕上也會寫 apply-with-worktree。

agent 在做事、在等你回答或出錯時不送，按鈕變灰，滑鼠停在按鈕上會寫出原因。送出後畫面切到那個 agent，`⋯` 展開的列也會收起來。

列上的鈕一定照這個順序。變更有停著的 agent 時，要讓它在新分頁跑，請用頂端的「技能」鈕。

Claude Code、GitHub Copilot 與 Cursor 送 `/speclink-<技能>`，Codex 送 `$speclink-<技能>`，Pi 送 `/skill:speclink-<技能>`。Pi 用 `speclink init --tools pi` 產生的 `.pi/skills`，Cursor 用 `speclink init --tools cursor` 產生的 `.cursor/skills`。專案只有 Codex 的 `.agents/skills` 時，Pi 也讀得到，但那一份寫的是 `$speclink-`，建議改勾 pi。Cursor 也讀 `.claude/skills` 與 `.agents/skills`：專案只有 Claude 或 Codex 的技能時，面板判定 Cursor 有技能、不提示 `--tools cursor`，但 Cursor 用的是 Claude 或 Codex 版（記成 `--agent claude`，或寫 `$speclink-`），建議改勾 cursor。Cursor 沒有 hook 可以接：它在做哪個變更或討論，只靠 speclink CLI 自己回報（Claude Code 和 Codex 另外有 hook，Pi 另外有 extension）。analyze 只有 Claude Code 有，送給其他 agent 時不顯示。其他 agent 沒有 speclink 技能，不會當送達對象。

### 開工

開工和技能鈕不同：技能鈕優先交給現有的 agent，開工一定開新的 agent。新 agent 開在目前工作區的新分頁，分頁名稱會寫出變更，畫面留在原分頁。

| 情況 | 按下開工 |
| --- | --- |
| 工作流設定的 `worktree` 開啟，變更還沒有 worktree | 先問要「用 worktree」（`/speclink-apply-with-worktree <變更>`）還是「直接 apply」（`/speclink-apply <變更>`） |
| 變更已經有 worktree | 不問，跑 `/speclink-apply-with-worktree <變更>` 接續 |
| `worktree` 關閉 | 不問，跑 `/speclink-apply <變更>` |

主資料夾一次只能跑一個 apply。有 apply 還沒做完時，「直接 apply」不能按，游標移上去會寫是哪個變更。那個變更的任務做完或封存後就能按，分頁開著也沒關係。

沒被擋、任務還沒做完、也沒有 agent 的變更才有開工鈕。已經有 agent 時，列上的技能鈕會送給它。提案中的變更已經有 agent 時（例如剛跑完提案的 session），列上有 `apply` 和 `apply-with-worktree` 兩顆，一樣可以選。討論重新定案的變更要先 ingest，所以也沒有開工鈕。

**整波開工**：`worktree` 開啟，而且最前面那一波有兩個以上能開工的變更時，面板頂端會多一列，寫出會開哪些變更。按一次就全部開工，不再多問，一律用 worktree。波次取自 `speclink plan`。

### 技能跳窗

![技能跳窗：左邊是分成五組的技能，右邊是這個技能能搭配的變更](../../docs/assets/screenshots/zh-TW/herdr-skill-picker.png)

按頂端的「技能」或 `⌘⇧N` 開跳窗，或在指令面板（`⌘⇧P`）選「Speclink：技能」。再按一次或按 `Esc` 關閉。所有版面都能用，面板那一欄收起來也一樣。

跳窗有兩頁，點頁名或按 `Tab` 切換：**Speclink** 和**我的技能**。裝了兩個以上的 agent 時，右上角可以選要給哪一個。

**Speclink 頁：**

- **左邊**：技能分成規劃、實作、品質、收尾、專案五組，每組只列現在能做的。沒有變更可搭配的技能先藏起來，整組都沒有就收合；「專案」組預設收合。點組名可以展開全部或收合。用 `↑` `↓` 或滑鼠選，走到收合的組會自動展開。右邊的數字是現在有幾個變更或討論可以搭配。「專案」組用在整個專案，不搭配東西，所以沒有數字。
- **做法**：同一件事的不同做法合成一列，選中後在右邊挑，或按 `⇧←` `⇧→`。`apply` 選主資料夾或 worktree；`quality` 選兩站都跑、只 review 或只 verify；`archive` 選只封存或封存後提交。
- **右邊**：這個技能能搭配的變更或討論，規則和技能鈕相同。用 `←` `→` 或滑鼠選，也可以不指定。打開時不會先選好變更。不搭配變更的技能（discuss、propose 和專案組）有輸入框，可以打主題或補充說明。
- **底部**：寫出會打進去的指令，或為什麼現在不能用。

底部有兩顆鈕，兩種結果都可以直接按：

- **放到輸入框（Enter）。** 把指令貼進目前分頁 agent 的輸入框，不送出。你可以接著打字，再自己按 Enter。agent 在做事也可以放；在等你回答時不放，因為貼上可能答掉對話框。
- **開新分頁並開工（`⌘Enter`）。** 做法和 `herdr-speclink` 技能相同：用 `hc run` 在目前的 space 開新分頁，分頁名稱是「技能 · 變更」，畫面留在原分頁。

技能搭配變更時，每一列前面有勾選框，可以一次開多個分頁，一個變更一個分頁。點框或按 `Space` 勾選，`⌘A` 或「全選」勾全部。點那一列只是選它，不會勾。

- 沒有勾：兩顆鈕都用目前選的那一列。
- 勾一個：兩顆鈕都用勾的那一個。
- 勾兩個以上：左邊的鈕變成「開 N 個分頁並開工」。「放到輸入框」不能用，因為輸入框一次只放一個。

這些變更沒有勾選框，那一列會寫原因：已經有 agent 正在忙（做完停著的不算，所以 apply 做完後可以開新分頁跑 worktree-merge）、被別的變更擋住（apply）、主資料夾有 apply 還沒做完、專案沒開 worktree 流程（apply-with-worktree）。同時勾兩個都要在主資料夾跑的 apply 時，底部會請你改選 apply-with-worktree。`archive+commit` 一次只能勾一個。

**我的技能頁：** 列出你自己裝的技能，選中的列展開完整說明。這些技能不搭配變更，所以只有一個「補充說明」，會接在指令後面。

- **列哪些**：Claude Code 是專案的 `.claude/skills`、`~/.claude/skills` 和已啟用外掛的技能；Codex 是專案的 `.agents/skills`、`~/.agents/skills`、`~/.codex/skills`；Pi 是專案的 `.pi/skills`、`.agents/skills`、`~/.pi/agent/skills`、`~/.agents/skills`；Cursor 是專案的 `.cursor/skills`、`.agents/skills`、`.claude/skills`、`.codex/skills`、`~/.cursor/skills`、`~/.agents/skills`、`~/.claude/skills`、`~/.codex/skills`。
- **不列哪些**：`speclink-*`（在另一頁）、agent 內建的技能、Anthropic 同步來的 `~/.claude/skills/synced`、`~/.codex/skills/.system`、標記 `user-invocable: false` 的技能。
- **分組**：依名稱猜用途，分成開發、設計、提交與發版、影片、動畫、3D、內容、工具、其他，每組有自己的顏色。每一列右邊標來源（專案、個人、外掛）。
- **系列**：同一組裡三個以上開頭相同的技能收成一列，例如 `gsap`，點開才列出來。一組超過 12 列時，整組預設收合。
- **搜尋**：上面的搜尋框比對名稱和說明，有字時全部攤開。`→` 移到補充說明，`←` 移回來。

**給哪個 agent：** 跳窗打開時預設目前分頁的 agent，再來是上次選的，最後是最常用的。你選的 agent 也會用在面板列上的鈕要開新分頁時。「放到輸入框」只能給目前分頁的 agent，選了別的 agent 時這顆鈕不能用，因為指令的寫法和技能都對不上。專案沒有這個 agent 用的 Speclink 技能時，Speclink 頁會寫要執行哪一行。analyze 只有 Claude Code 能用，選別的 agent 時會變淡。

### 叫 Speclink 開頁面

面板用 `open` 送出 `speclink://` 網址，桌面 app 會切到這個專案再開頁面。app 沒開時會自動啟動。網址只能開啟與檢視，不會寫入任何檔案。

Logo 送 `speclink://project` 網址：桌面 app 切到這個 space 的專案，關掉開著的詳情頁，顯示看板的卡片檢視，不開詳情頁也不開路線圖。worktree 裡的 space 會切到主專案的分頁。專案沒初始化、還在載入，或 space 在別台機器上時，Logo 不帶網址，只叫出 app，分頁和畫面不變。

## 需求

- Herdr 0.1.19 以上（以 0.1.20 測試）。`dock-panel.mjs` 接的是 0.1.19 新外觀的側欄，在更舊的版本上會在動手前停下來。只用 `⌘⇧S` 彈出面板、不停靠的話，0.1.17 以上就可以：指令面板的項目和「視窗看不到時不更新」要 0.1.18，終端機的 Cmd+點要 0.1.17。
- `speclink` CLI 在 PATH 上，版本要有 `plan --json` 的 `unpromotedCuts`。面板讀 `speclink list`、`speclink plan`、`speclink discuss list`、`speclink workflow-config show`、`speclink instructions apply` 的 `--json` 輸出。CLI 沒有提供的章，另外讀變更資料夾的 `.meta.yaml`。
- 專案執行過 `speclink init`。沒有的話，面板會給「初始化」鈕。
- 要叫 Speclink 開頁面，或按 Logo 切專案時，桌面 app 要認得 `speclink://` 網址（v0.11.0 之後的版本）。v0.11.0 和更舊的發佈版沒有這個網址，Logo 只叫出 app。2026-11-03 之後自行建置、但還不認得 `speclink://project` 的版本，按 Logo 時 app 會到前景，專案不切換，並跳出「無法開啟這個 speclink 網址」，更新 app 後就不會再出現。
- 要停靠或裝 hook 時需要 Node.js，用來執行複製版面的腳本和 hook。
- 要判斷章有沒有過期、讀「我的技能」時需要 `perl`。macOS 內建。
- 要用 Codex、Pi 或 Cursor 時，`codex`、`pi`、`agent`（Cursor 的 CLI）要在 PATH 上，Herdr 才選得到。專案要有對應的技能檔：Codex 是 `.agents/skills`（`speclink init --tools codex`），Pi 是 `.pi/skills`（`speclink init --tools pi`），Cursor 是 `.cursor/skills`（`speclink init --tools cursor`）。Pi 要先信任專案、登入模型。Codex 內建在 ChatGPT app 裡時，連一個到 PATH：`ln -s /Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex ~/.local/bin/codex`。Pi 用 `npm i -g @earendil-works/pi-coding-agent` 安裝。

## 安裝

在 repo 根目錄操作，Herdr 要開著：

1. 複製 mod。Herdr 會自動載入。

   ```bash
   cp -R integrations/herdr/mods/speclink integrations/herdr/mods/speclink-new ~/.config/herdr-app/mods/
   ```

2. 在 `~/.config/herdr-app/keys.json` 的 `global` 加上前兩行，再加上 `layout:speclink` 這一段（內容和 [keys.json](keys.json) 相同）。`⌘⇧N` 開技能跳窗。在 `speclink` 版面，`⌘⇧S` 開關右邊那一欄；在其他版面，`⌘⇧S` 彈出浮動視窗。

   ```json
   "cmd-shift-s": "mod.open:speclink",
   "cmd-shift-n": "mod.open:speclink-new"
   ```

   ```json
   "layout:speclink": { "cmd-shift-s": "layout.toggle:speclink" }
   ```

3. 要停靠就執行這一行。它把 Herdr 的 `main` 版面複製成 `speclink` 版面，在最右邊加一欄面板，把左邊側欄換成接上 Speclink 的複製版，把終端機的 Cmd+點交給面板，然後切過去。不想停靠就跳過這一步，用 `⌘⇧S` 彈出。

   ```bash
   node scripts/herdr/dock-panel.mjs
   ```

4. speclink CLI 會自己回報變更與討論。要讓面板也知道 Claude Code 裡直接打的技能，並在送出訊息當下就認得，再加上 hook，見「追蹤直接打的指令」。
5. 要讓 Claude Code 會用 `hc` 開分頁派工，再裝技能，見「讓 agent 自己派工」。

用 `⌘⇧L` 切換版面。

### 更新 mod

側欄的複製版裡也有面板檔案的副本，所以要一起複製。Herdr 會立刻重新載入，版面和欄寬都不變：

```bash
M=integrations/herdr/mods/speclink; H=~/.config/herdr-app/mods
cp -R $M integrations/herdr/mods/speclink-new $H/
cp $M/i18n.js $M/model.js $M/shared.js $H/speclink-side/
```

`integrations/herdr/spaces-badge/`、`integrations/herdr/agents-list/` 或 `scripts/herdr/dock-panel.mjs` 有改時，要重做停靠，見下一節。

不要用符號連結安裝：Herdr 載入得到程式，但畫不出連結裡的 SVG 圖示，存檔也不會自動重新載入。

### Herdr 更新後重做停靠

複製版不會跟著 Herdr 更新：Herdr 的 `main` 版面或側欄有新東西時，`speclink` 版面不會有。`~/.config/herdr-app/layouts/speclink.json` 的 `cloned_from.version` 是複製時的 Herdr 版本，和 `herdr-app --version` 不同時就該重做。重做是再執行一次同一行：

```bash
node scripts/herdr/dock-panel.mjs
```

它會做這些事：

1. 切回 `main`。
2. 把舊的複製版改名成 `layouts/speclink.json.old-<時間>`，刪掉舊的 `mods/speclink-side`、`mods/speclink-files`、`mods/speclink-changes`，以及之前版本留下的 `mods/speclink-tabs`、`mods/speclink-spaces`、`mods/speclink-agents`。
3. 用新版的側欄 `sheet-side`、`files`、`changes` 重新複製並接上。Herdr 改了側欄要接的那幾行，或 `main` 版面接不上時，腳本會在動任何東西之前停下來。`files`、`changes` 改不到時，腳本會警告並改用內建的，不擋停靠。
4. 用新版的 `main` 重新複製，加上面板和 Cmd+點，切到新的 `speclink` 版面。

改過 `keys.json` 的話，Herdr 更新不會自動加新的快捷鍵，要自己加。例如 0.1.13 的終端機搜尋，要在 `terminal` 區段加 `"cmd-f": "terminal.search"`。

重做後，Speclink 那一欄回到預設寬度。側欄和檔案那一欄的寬度，Herdr 會照 `speclink` 版面上次記下的還原。每個 space 記住的開關不變。你手改過舊版的話，內容還在 `.old` 檔裡，要自己搬過來。確認沒問題後可以刪掉 `.old` 檔。

### 移除

1. 用 `⌘⇧L` 切回 `main`。
2. 刪掉 `~/.config/herdr-app/layouts/speclink.json`，以及 `~/.config/herdr-app/mods/` 底下的 `speclink`、`speclink-new`、`speclink-side`、`speclink-files`、`speclink-changes`。之前版本留下的 `speclink-spaces`、`speclink-agents`、`speclink-tabs` 也一起刪掉。
3. 刪掉 `keys.json` 裡加的那幾行。
4. Herdr 自動把 Cmd+點加進其他個人版面的話，刪掉那些版面 `link_handlers` 裡的 `speclink`。
5. 裝過技能的話，刪掉 `~/.claude/skills/` 裡的 `herdr-speclink` 與 `herdr-speclink-lead`。

### 為什麼用複製的版面

討論 `herdr-speclink-panel` 的結論否決過「複製 speclink 專用版面」，理由是複製版不會跟著 Herdr 更新。2026-11-04 看過實際畫面後推翻這個否決，接受複製版的維護代價：浮動視窗蓋住終端機，和定案的右邊一欄差太多。

同一份結論也否決過「space 側欄徽章」，理由是要複製並維護 spaces mod。版面既然已經複製，又有多個專案同時進行，同一天也推翻這一條。Herdr 0.1.19 起，左邊整個側欄由內建的 `sheet-side` 畫，它沒有擴充點，所以腳本複製它、放進 `integrations/herdr/spaces-badge/stage-badge.js`，再改幾行接上去。徽章接在 git 資訊後面，固定不縮。

討論的結論本來是開工開一個新 space，預期它會縮排在專案底下。實測不會：技能要先在主資料夾檢查和提交文件，才建立 worktree，終端機也一直留在主資料夾，所以只會多一個同名的 space。同一天改成開在目前的工作區，並先問要用 worktree 還是直接 apply。

Agents 清單也在同一份複製版裡。腳本放進 `integrations/herdr/agents-list/speclink-rows.js` 和面板的 `model.js`、`shared.js`，再改十幾行。這樣清單和面板用同一套規則判斷 agent 在做哪個變更。

檔案和變更面板也各複製一份，只改兩三行，讓檔案名稱和差異內容不會被翻。其他內建畫面不用複製，見「語言」。

Herdr 內建的 `main` 版面不能停靠：`mod.json` 寫 `"place": "right"` 沒有作用，對 `main` 跑 `layout.set` 也會被拒。

## 已知限制

- **複製版不會跟著 Herdr 更新**：`speclink` 版面停在複製當下的 `main`，側欄停在複製當下的 `sheet-side`。Herdr 更新後要重做，方法見「Herdr 更新後重做停靠」。
- **章是面板自己讀的**：CLI 的 `list --json` 刻意不帶章，所以面板讀變更資料夾的 `.meta.yaml`，再用 `perl` 算檔案指紋。有 worktree 的變更讀 worktree 裡的那份。機器上沒有 `perl` 或它的 `Digest::SHA` 時只看任務數。最後的判斷還是在 `speclink archive`，章過期時它會拒絕。
- **範圍內的檔案改了，最多 10 秒才會變色**：那些檔案不在面板監看的資料夾裡，要等計時更新。
- **視窗看不到時不更新**：Herdr 視窗縮小、被完全蓋住或在別的桌面時，面板不問 CLI，回到畫面時才補抓。Agent 的狀態不受影響，那是 Herdr 即時給的。
- **「已轉出」是粗分**：看 `discuss list` 的 `status`，以及 `plan` 有沒有未轉出的刀。
- **Codex 的沙盒擋 CLI 回報**：Codex 預設的沙盒不讓它跑的指令連到 Unix socket，所以照預設設定，CLI 回報對 Codex 沒有效果：指令照常跑完，只是標籤沒貼上，Codex 還是靠 hook。要讓 CLI 回報對 Codex 有效，在 `~/.codex/config.toml` 加上下面這段。代價是 Codex 在沙盒裡跑的每個指令都能連網路。

  ```toml
  [sandbox_workspace_write]
  network_access = true
  ```

- **面板用 Codex 和 Pi 測到哪裡**：在隔離的 Herdr 視窗用真的程式測過狀態回報、貼進輸入框、開工和貼標籤。Codex 只跑一輪就中斷，Pi 沒有登入模型，只看到指令送出。沒有讓它們做完一整個變更。Codex 的 hook 只測過 `UserPromptSubmit`。Cursor 沒有用真的程式測過，只有 `model.js` 的測試。
- **CLI 回報測到哪裡**：在真的 Herdr 裡用暫存專案測過。Codex 用 speclink-apply 做完一個變更、跑了一次討論的指令（打開沙盒網路後標籤都對）；Pi 沒有登入模型，只用輸入框的 `!` 指令跑過；Cursor 沒測。
- **一次開多個分頁可能撞 git 鎖**：和整波開工相同，撞到時那個 agent 會停下來回報。
- **統籌技能測到哪裡**：`herdr-speclink-lead` 只給 Claude Code 用，因為它靠 `/goal` 一直做到完成。只在 macOS 測過；Windows 與遠端專案沒有實測。
- **按鈕和資料夾的名稱不一樣**：按鈕叫「技能」，資料夾還是 `speclink-new`，這樣 `keys.json` 不用改。
- **貼進輸入框只有 macOS，要約 0.7 秒**：Herdr 沒有「只貼上不按 Enter」的指令，所以面板用 `script` 開一個看不見的 `hc attach`，送出貼上的資料後離開。它是一次貼上，不是打字，不碰剪貼簿，也不會改變終端機大小。附加鈕在貼上時顯示轉動的圓弧，貼完顯示勾勾。其他系統的 `script` 用法不同，會失敗並跳通知，這時請改用「開新分頁並開工」。
- **列上的技能鈕不看專案裝了哪些技能**：例如專案沒有 Codex 的技能檔時，鈕還是會送 `$speclink-…`。技能跳窗會看，沒有時會寫要怎麼裝。
- **我的技能的用途是用名稱猜的**：比對 `model.js` 的 `SKILL_USES`，對不到的放「其他」。說明是 `SKILL.md` 的原文，不翻譯。
- **外掛只算 Claude Code**：Codex 外掛的技能不列。
- **開頁面只有 macOS**：面板用 `open`，其他系統會跳通知說開不了。專案在別台機器的 space 不能開，所以那些列點了沒有反應，也沒有「路線圖」鈕。Logo 還是能按，但只叫出這台電腦的 app，不切專案。終端機的 Cmd+點在其他系統照 Herdr 原本的方式開。
- **Cmd+點沒有用真的點擊測過**：Herdr 規定不能在使用者的螢幕上自動點滑鼠，所以只在隔離的 Herdr 視窗直接呼叫 `link.js`，測過送出的網址和交回 Herdr 的情況。
- **不看 `SPECLINK_WORKTREE` 環境變數**：面板只讀工作流設定。環境變數把 worktree 關掉時，開工一樣會問。選「用 worktree」的話，技能會自己停下來並說明。
- **worktree 不會自動出現在左邊**：agent 的終端機留在主資料夾，只在每個指令切到 worktree，所以 Herdr 不會多一列 worktree。要在 worktree 開 shell 或跑測試時，用 Herdr 內建的 Open worktree。
- **第一次開的資料夾會先問信任**：Claude Code 問要不要信任資料夾時還不算 agent，面板看不到它，15 秒後開工鈕會再出現。信任過的資料夾不會問。
- **整波開工可能撞 git 鎖**：每個 agent 都可能在主資料夾 commit 規格或建 worktree。撞到時那個 agent 會停下來回報，再按一次技能鈕即可。
- **Herdr 有些文字沒有翻譯**：指令面板、worktree 和新增機器的對話框、新功能頁維持英文。角落的更新通知是 Herdr 原生畫的，翻不到。
- **內建畫面的翻譯靠文件沒寫的行為**：它假設所有 mod 共用同一份 JS 環境。Herdr 改掉後，內建畫面會回到英文，不會壞。在 `main` 版面要開過面板才會翻。
- **名稱剛好和介面文字相同時會被翻**：例如分頁或工作區叫 `Settings`。檔案樹和差異內容已經排除。
- **Agents 清單的限制**：側欄窄，所以有進度的列不顯示時間。discuss 和 propose 的分頁沒有進度，因為它們不算在做某個變更。
- **徽章只看本機和連得上的機器**：連不上的機器沒有徽章。折疊成窄欄時也不顯示。一列放不下時，space 名字會變短，箭頭和徽章不會被擠掉。

## 開發

```bash
node --test scripts/herdr/*.test.mjs
herdr-app check ~/.config/herdr-app/mods/speclink
herdr-app check ~/.config/herdr-app/mods/speclink-new
```

`model.js` 是純邏輯：資料合併、技能表、章的判斷、送達決策，測試直接跑它。`i18n.js` 是介面文字的對照表。`shared.js` 放面板和跳窗共用、會碰 Herdr API 的小工具，包括讀章。`label-skill.mjs` 是追蹤指令的 hook，`live-discussion.mjs` 替它和 `pi-labels.ts` 查專案裡有沒有某場討論。`main.js` 是面板畫面與 Herdr API，`my-skills.js` 是跳窗的「我的技能」頁，`pi-labels.ts` 是 Pi 用的追蹤標籤 extension。`skill-picker.js` 是技能跳窗（選擇的畫面，放到輸入框和開新分頁的規則在 `model.js`），`column-sync.js` 讓右邊那一欄每個 space 各自記住開關。它放在 `dock-panel.mjs` 加的隱形浮動區塊裡，因為那一欄收起來後面板不會重畫。`speclink-new` 只有設定：一個 mod 只能設定一種 overlay，Herdr 也不讓 mod 引用別的資料夾的程式，所以用它開出 `speclink` mod 的跳窗畫面。`scripts/herdr/panel-model.test.mjs` 也拿技能表對照 `.claude/skills/speclink-*`：speclink 新增或移除技能時，這個測試會提醒你同步。

Speclink Herd 把 `herdr-speclink-lead` 的檔案帶在 app 裡。改了這個技能的內容，要把 `apps/herd/core/src/lead_skill.rs` 的 `VERSION` 加一，已經加入的人才會收到新的；增減檔案時也要改那裡的清單。`cargo test -p speclink-herd-core lead_skill::` 會提醒你。
