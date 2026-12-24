## Context

2026-12-25 在本機查證的事實：

| agent | 模型 | 思考程度 | 清單 |
| --- | --- | --- | --- |
| Claude Code | `--model` | `--effort`：low、medium、high、xhigh、max | 沒有列出的指令；說明寫可以用 `fable`、`opus`、`sonnet` 這類別名 |
| Codex 0.179 | `-m` | 沒有專用的參數，用 `-c model_reasoning_effort="high"`：low、medium、high、xhigh、max、ultra、persistent | `codex debug models`，約 880 KB 的 JSON，每個模型附支援的思考程度；`visibility` 是 `hide` 的不給使用者選 |
| Pi | `--model` | `--thinking`：off、minimal、low、medium、high、xhigh、max | `pi --list-models`，以空白對齊的六欄：provider、model、context、max-out、thinking、images，後兩欄是 yes 或 no；沒登入時印出一段說明 |
| Antigravity | `--model` | `--effort`：none、low、medium、high、xhigh、max | `agy models`，每行是代號、Tab、名稱 |

- Codex 的說明把 `-c` 標成已淘汰，建議用專用的參數或寫進設定檔；`model_reasoning_effort` 目前仍然接受，不認得的鍵會讓它拒絕啟動
- 開啟的參數由 `launch.rs` 的 `differences` 與 `start_args` 組成，參數各自分開交給 shell，不組成一行字
- 重新打開時由 `resume_args` 組成，手上有它關掉之前執行的指令。Pi 開起來之後會把自己的參數蓋掉，前景程式的指令只剩 `pi`；hc 的 `terminal.list` 另外附有開終端機時的指令 `argv`，那一份不會變
- 設定檔是 `settings.json` 的 `agents`，代號以文字保存
- 模型名稱不存在時：Claude Code 照樣開啟，畫面寫著那個名稱；Codex 與 Antigravity 開啟後在畫面上警告；Pi 遇到沒有供應商前綴的，印出原因就以錯誤結束，終端機跟著結束
- hc 的 `terminal.list` 有終端機的 `pid` 與前景程式的 `foreground.pid`。以 `exec` 開的 agent 兩個相同，Pi 蓋掉自己的參數之後也是

## Goals / Non-Goals

**Goals:**

- 選一次就記住，每一條開新 agent 的路都照著用
- 模型名稱常變，app 不必跟著更新

**Non-Goals:**

- 換掉正在執行的 agent 的模型：在 agent 裡自己切
- 每個專案或每種技能各記一份：需要時另開變更
- 改 agent 自己的設定檔
- 確認模型能不能用、要多少錢
- 替自己加的 agent 列出這兩項：指令裡已經能帶參數

## Decisions

### D1：參數的寫法放在既有的差異表

`differences` 多兩個欄位：`model` 是參數名稱，`effort` 是把值變成參數的寫法與接受的值。Codex 的是 `-c` 加上 `model_reasoning_effort="<值>"`，其他是參數名稱加值。`start_args` 把它們放在既有的固定參數之後、第一個指令之前。

思考程度只接受表裡列出的值，不接受自己填。組成參數之前再檢查一次名稱與值：設定檔可能被手改過，不合規則的不帶。

Codex 的 `-c` 被移除時它會拒絕啟動，畫面說明沒有開起來（見 D5）；那時只要改差異表的一列。

不採用的做法：寫進 `~/.codex/config.toml`。那會改到使用者在別處開的 Codex。

### D2：設定存在 `agents.models`

`AgentChoices` 多 `models`：以 agent 的代號對應 `{ model?, effort? }`。兩項都沒有時移除那一筆。不認得的代號與值原樣保留，不使用；整筆讀不懂的（例如手改成一段文字）當成沒選，其他設定不受影響。

### D3：清單由各家的指令取得

`models.rs` 以 agent 的執行環境執行上表的指令：和開 agent 時一樣經過使用者的 shell，寫在 shell 設定檔裡的金鑰才看得到。設定檔可能印了沒有換行的字，所以由 `/bin/sh` 先換行，再換成那個指令，清單的第一行才不會接在它後面。5 秒沒有結果就放棄，連同它開的程式一起結束。每一種各有一個解析函式，看不懂的那一行略過，一行都看不懂時當成取不到。Codex 標成 `hide` 的不列；思考程度只留表裡有的值。Pi 的 thinking 是 no 的模型沒有思考程度可以選。Claude Code 固定列出四個別名：`fable`、`opus`、`sonnet`、`haiku`。

使用者打開那一種 agent 的選單時才執行，清單在這次執行期間由前端記住，兩個地方共用；重新打開 app 才會再問一次。取不到的不記，下次打開選單再試：使用者可能剛登入。

不採用的做法：把模型清單寫死在 app 裡。各家每個月都在改。

### D4：重新打開時取自原本的指令

`resume_args` 從關掉之前的指令找出這兩項參數帶上，找不到時不帶。看的是前景程式的指令：使用者自己加的 agent 開的時候是一行字，只有這裡拆得開。它看不到參數時（Pi），改看開終端機時的 `argv`，但前景程式要就是開終端機時的那一個（兩個 `pid` 相同）。使用者可能在同一個終端機裡結束了前一個 agent、又執行別的，那時 `argv` 是前一個的；看不出來就不帶，不猜。

同一個參數寫了好幾次時，以最後一個為準。Codex 的 `-c` 也可以寫成 `--config`。

終端機裡的程式改得到自己的指令，所以名稱與值通過和設定相同的檢查才帶。使用者自己加的 `claude --model opus` 重新打開時也會帶上 `opus`，以前不帶。

### D5：畫面

「＋」旁小箭頭的選單（`ProjectMenu`）在每一種 agent 的那一列多一個子選單，內容是 `ModelPicker`：模型的單選清單、「自己填」、思考程度的單選清單。選了之後選單不關，可以接著選另一項。設定的「Agent」頁在每一種 agent 的那一列放一顆按鈕，打開的選單也是 `ModelPicker`。兩處都寫出目前選到的，例如「opus・高」；「＋」的選單裡，兩項都是預設時不寫，只留給螢幕閱讀器。放不下時只截短模型的名稱，思考程度一直看得到。Pi 可能有上百個模型，模型的清單自己捲動，思考程度不必捲到最後才看得到。設定頁的選單往旁邊展開：選項比按鈕上下剩的空間多。

選了之後畫面先換成新的選擇，再一個一個存。還沒存好就接著選另一項時，最後留下的是最後選的；存不起來就恢復成原本的，並說明原因。開新的 agent 之前先等這些存好，畫面寫的和開起來的才會相同。

清單回來時，停在某一項的鍵盤焦點留在原處；那一項不見時，回到目前的思考程度。

選過任何一項的 agent 沒有開起來時，既有的說明後面多一句「也可能是選的模型或思考程度不能用，可以改回『照 agent 的預設』再試」。原本只請使用者開一個終端機自己執行，那樣不會帶上選過的模型，看不到原因。

「自己填」打開一個小對話框，被拒的原因寫在輸入框底下。還沒存好時不能改字，也不能再送一次；這時關掉對話框，之後存不起來仍然說明原因。不把輸入框放進選單：選單會攔下打字與方向鍵，螢幕閱讀器也不預期選單裡有輸入框。

換成不支援目前思考程度的模型時，思考程度回到「照 agent 的預設」。讀取清單期間選了、清單回來才知道不支援的，留著並標示「這個模型不支援」：不替使用者改掉剛選的。

思考程度用中文寫：無（`none` 與 `off`）、最少、低、中、高、很高、最高；不在這張表的原樣顯示。

沿用 `DropdownMenu` 的單選、`AlertDialog`、`Input`、`Button`、`SettingsRow`。`@speclink/ui` 的 `DropdownMenu` 還沒有子選單，補上 Radix 的三個零件（`DropdownMenuSub`、`DropdownMenuSubTrigger`、`DropdownMenuSubContent`），樣式沿用同一組 class；沒有其他新元件。

## Implementation Contract

**Tauri command**

- `list_models`：`{ agent }`，回傳 `{ models: [{ id, name, efforts? }] }`；取不到清單時 `models` 是 null。沒有 `efforts` 的模型支援那一種 agent 的全部
- `set_agent_model`：`{ agent, model: string | null, effort: string | null }`；失敗分 `error.modelName`、`error.effort` 與寫入失敗的原因
- `list_agents` 的每一種多 `model`、`effort`（沒選時是 null）與 `efforts`（接受的思考程度）。`efforts` 不放在 `list_models`：那要等清單回來，讀取期間就不能選思考程度

**設定檔**

`settings.json` 的 `agents` 多 `models: { "claude": { "model": "opus", "effort": "high" } }`。沒有這個欄位時是空的。

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：四種 agent 選了一項、兩項、都沒選時的完整參數；沒選時和以前逐字相同；清單的解析、逾時、看不懂；名稱的檢查；重新打開；舊的設定檔
- 清單：設定檔印了沒有換行的字；重新打開：同一個終端機裡換過 agent、寫了好幾次的參數；設定檔有一筆讀不懂
- 測試以假的執行檔回應，不執行使用者的 agent
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe

**範圍**

- 範圍內：四種認得的 agent 的模型與思考程度
- 範圍外：自己加的 agent、正在執行的 agent、子代理的模型；看板的「開工」按鈕由 `add-herd-start-work` 加上，它用同一個 `start_agent`，這裡只保證從那裡開的都帶上選擇

## 銳角檢查的結論

- 自己填的名稱：在核心檢查，前端沒有另一份規則。含空白或控制字元、以 `-` 開頭、超過 200 個字的拒絕，原本的選擇不變。引號與 `$` 可以填：它是單獨一個參數，經過 `exec "$@"` 不會被 shell 解讀
- 名稱與值不會寫反：兩個都是文字，但思考程度只接受表裡的值，寫反了會得到 `error.effort`，不會安靜地存起來
- 參數的組成：從設定檔、使用者的輸入與之前的指令來的名稱和值，都在 `model_args` 再檢查一次，不合規則的不帶。Codex 的 `-c` 後面只會是固定的設定名稱加表裡的值，使用者的字不會進到那裡
- 重新打開：終端機裡的程式改得到自己的指令，最多只能換成另一個模型名稱，加不了別的參數
- 清單的內容：每個名稱通過同一套檢查才列出來，所以選清單裡的不會比自己填的多做到什麼；畫面只當文字顯示。最多讀 16 MiB
- 執行清單指令的環境：和開那個 agent 時是同一個 shell、同一份 `PATH`，沒有標準輸入，錯誤輸出丟掉。參數是固定的，沒有任何內容來自前端
- 什麼時候執行：使用者打開那一種 agent 的選單時才執行，同一種不會同時執行兩次。Claude Code 完全不執行
- 逾時：5 秒。放在自己的工作階段，逾時連同它開的程式一起結束；shell 設定檔留下的背景程式不會讓它多等
- 沒有的意思：`model` 與 `effort` 是 null 或沒有寫，都是「照 agent 的預設」，不帶參數，和沒有這個功能時逐字相同
- 失敗不會安靜地過去：存不起來會說明並恢復；取不到清單會寫在選單裡，仍然可以自己填。取不到的原因（沒登入、逾時、沒安裝）不分開說
- 測試不執行這台電腦上的 agent：假的 shell 只在暫存資料夾找程式，Claude Code 的測試確認連 shell 都沒有執行
- 已知的限制：電腦很忙時 5 秒可能不夠，那一次會說沒有取得清單，下次打開選單再試

## Risks / Trade-offs

- [各家改了參數或清單的格式] → 差異都在一張表與四個解析函式；清單取不到時仍然可以自己填
- [Codex 移除 `-c`] → 只影響選過思考程度的 Codex；選回「照 agent 的預設」就能開
- [`codex debug models` 是除錯用的指令，隨時會變] → 取不到就當成沒有清單
- [模型名稱變成別的參數] → 拒絕以 `-` 開頭與含有空白的名稱；參數各自分開傳遞
- [Windows 與 Linux] → 執行檔的位置沿用既有的查找；清單的換行以兩種都接受
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
