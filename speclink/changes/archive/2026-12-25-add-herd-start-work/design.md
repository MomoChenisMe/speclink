## Context

2026-12-24 到 25 查證的事實：

- `integrations/herdr/mods/speclink/model.js` 有全部的規則，純函式，可以在 Herdr 外執行：`startChoices`（能不能開工、有哪些做法）、`waveToStart`（整批開工）、`changeActions`（階段能用的技能與建議的下一步）、`discussionActions`、`planDelivery`（送給誰）、`newTabPlan`（開新的，含主資料夾只能一個的檢查）、`skillLabels`、`commandText`
- `planDelivery` 找不到正在做的 agent 時，最後會退回「目前分頁的 agent」。比對的寫法是 `agent.tab === focus?.tab`，兩邊都沒有值時也相等；在 Herdr 外直接呼叫，會把下一步送給同一個資料夾裡不相干的閒置 agent
- 章的狀態在面板是 `none`、`open`、`stale`、`stamped`；`speclink-desktop-core` 的清單是 `none`、`inReview`／`inVerify`、`reviewedStale`／`verifiedStale`、`reviewed`／`verified`，一對一
- `add-herd-agent-start` 的 `start_agent` 只能在主資料夾開，沒有變更的標籤
- flockbell 讀 hc 共用文件 `flockbell-<來源>`，一筆可以用 `terminal` 補在某個 agent 的列上，帶 `title`、`progress`、最多兩個 `actions`；`send` 只在 agent 有空時顯示。文件以 `doc.set` 寫入，要帶上次讀到的 `version`
- 關掉 Speclink Herd 的視窗只是隱藏，app 還在執行，但系統會放慢看不見的網頁

## Goals / Non-Goals

**Goals:**

- 一個變更從實作做到封存，不用打指令
- 規則只有一份，Herdr 面板與 Speclink Herd 的建議永遠相同

**Non-Goals:**

- 自由選技能、對象與 agent，以及「全部開工」挑其中幾個：`add-herd-skill-picker`
- 開工時交給已經開著的 agent：`speclink-herd-app` 的討論已決定開工一定開新的
- 選模型與思考程度：`add-herd-agent-models`
- 路線圖上的同一顆按鈕：`add-herd-roadmap`
- 還沒有記錄的討論放進看板：左欄看得到那個 agent
- 替使用者回答 agent 的問題或同意權限
- 認領與團隊伺服器上的專案：公開版那一步

## Decisions

### D1：規則直接用 Herdr 面板那一份

`panelRules.ts` 把看板資料轉成 `model.js` 要的列，再呼叫上面那些函式，畫面只負責顯示結果。技能的中文名稱沿用左欄既有的那張表，另外加上按鈕用的說法：合併、品質關卡、封存並提交、接著做、更新文件、寫提案、繼續討論。

`known` 只放已安裝、沒有被隱藏、有 Speclink 技能的 agent，`preferred` 是預設的 agent。

不採用的做法：把 `model.js` 搬到共用的套件。面板是把整個資料夾複製過去安裝的，檔案不能依賴資料夾外的東西。

### D2：沒有「目前分頁」這回事

`panelRules.ts` 一律傳 `focus: { tab: null, terminal: null }`，並把每個 agent 的 `tab` 填成它自己的編號，兩邊永遠不會相等，所以不會退回目前分頁的 agent。回傳的 `where` 只會是 `change`、`discussion` 或 `new`；出現其他值時當成錯誤，不送出。`panelRules.test.ts` 用一個閒置、沒有標籤的 agent 釘住這件事。

不採用的做法：在 `model.js` 加一個開關。面板沒有這個需求，多一個分支要兩邊都測。

面板只看已經開著的 agent。按下「開工」到左欄認得出它之前，以及整批裡排著的，`workRules` 收在 `coming`，當成一個在忙的 agent 交給面板：同一個變更不會再開一次，在主資料夾實作的也擋住別的變更。它們沒有種類，所以不會被選成送出的對象。

面板只看標籤判斷主資料夾有沒有人在實作。工作資料夾在自己那個變更的 worktree 裡的 agent，標籤也可能是 `speclink-apply`，交給面板之前換成 `speclink-apply-with-worktree`，才不會誤擋別的變更。

排不出先後順序的變更（前置互相等待，或資料讀不出來）沒有波次。它們沒有「開工」與「接著做」，選單裡的實作停用並寫出原因；算整批開工時先拿掉，否則面板找不到最前面的那一波。

### D3：開工沿用開 agent 的同一條路

`start_agent` 的參數多兩個可省略的欄位：`folder` 與 `work`（`{ change?, discussion?, skill }`）。沒有給時和以前相同。core 在開之前確認：

- `folder` 是這個專案的主資料夾，或 git 登記在這個專案底下的 worktree
- `work` 的變更或討論存在於這個專案
- agent 工作的那一份資料夾（主資料夾，或變更的 worktree）裡有這種 agent 的 Speclink 技能；專案裡有、worktree 裡沒有時另外說明。檔案是 `<技能資料夾>/speclink-<技能>/SKILL.md`，資料夾取自 `speclink-core` 的 `Tool::skills_dir`；「封存並提交」兩個技能都要有

標籤放在 `terminal.run` 裡一次給，不分兩次，左欄一出現就是對的。hc 的名稱取變更名稱的前 32 個字，已經被佔用時不取，和面板相同。

按下後到左欄認得出它是 agent 之前，卡片顯示「開工中」並停用按鈕。終端機先出現、登入的 shell 還在載入時，左欄列的是一般終端機，這時還不算出現；認得出是 agent 而還沒回報狀態時，頭 3 秒也是。這段時間開的 agent 不搶走主區。

### D4：送下一步前在 core 再確認一次

新的 command `send_work` 先重新讀清單，在等使用者時回報 `blocked`，在工作時回報 `busy`，出錯或看不出狀態時以 `failed` 附上原因，都不送出；閒置時另外帶上和 `hc send --if idle` 相同的條件，由 hc 再擋一次。`terminal.send` 不帶 `force`，重讀之後才開始等使用者的，由 hc 回報 `blocked`。

順序是先送出、成功後再貼標籤。標籤失敗時 agent 仍在做事，只是左欄還是舊的技能，寫進記錄檔。

不採用的做法：先貼標籤再送。送不出去時，左欄會說它在做一件沒有開始的事。

### D5：整批開工一個接一個

整批開工的狀態放在 `App.tsx` 這一層，離開看板也會繼續。每開一個，就等看板資料裡那個變更出現 worktree，再開下一個；同時建立 worktree 會互相搶 git 的鎖。

停下來的條件：那個 agent 結束、5 分鐘內沒有建好、使用者按「停止」。agent 在等使用者回答、hc 斷線或電腦睡眠時不計時。hc 斷線時也不開下一個，接回來再繼續。專案移出清單時當成使用者按了「停止」。停下來時寫出哪一個沒建好、哪些還沒開工；已經開的不關。

不採用的做法：固定間隔幾秒開一個。大型專案建 worktree 可能要更久。

### D6：進度由 core 寫，按鈕由前端給

`flockbell.rs` 每次任務檔案或 agent 清單改變時，重新算每個標記了變更的 agent 的進度，寫進 `flockbell-speclink-herd`。`until_ms` 是 50 秒後，每 30 秒續一次：flockbell 每 7 秒才檢查一次過期，寫滿一分鐘的話，app 當掉後最久要 67 秒才消失。續寫失敗而舊的那一份還在時，每 5 秒再試一次，不讓它先失效。監看的範圍從「主區的專案」擴大到「有 agent 標記了變更的專案」。

「下一步」的文字由前端用 `offer_steps` 交給 core，附上當時的階段與任務數；core 寫入時，任務數或階段已經不同就不放按鈕。視窗隱藏時前端更新得慢，這樣不會留下過期的按鈕。

寫入前先 `doc.get` 取得版本；版本衝突時重讀一次再寫，仍然失敗就等下一次。`doc.get` 與 `doc.set` 不列入連線時必要的方法，舊版 hc 沒有時只是不寫。app 結束時把文件設成 null。

不採用的做法：整份文件由前端寫。視窗隱藏時進度會停住。

### D7：欄標題多一個位置

`BoardColumn` 多一個可省略的 `action`，畫在計數左邊；`KanbanBoard` 多一個可省略的 `columnActions`，以欄位名稱對應。Desktop 沒有給，畫面不變。沿用 `Button`、`DropdownMenu`、`Callout`、`CommandChip`、`SettingsChoice`，不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**

- `start_agent`：參數多 `folder?` 與 `work?`；失敗多一種 `skillMissing`，附 agent 的代號。畫面說明在專案的 `.speclink.yaml` 的 `tools` 加上這個代號，再執行可以複製的 `speclink update`。不寫 `speclink init --tools <名稱>`：已經啟用的專案會拒絕它，加上 `--force` 則會移除其他 agent 的技能、把設定改回預設（2026-12-25 實測）
- `send_work`：`{ project, address, text, work }`；失敗分 `busy`、`blocked`、`skillMissing`、`failed`（附原因）
- 兩者在 worktree 裡沒有技能、專案裡有時，都以 `failed` 附上 `error.worktreeSkills`
- `offer_steps`：`{ project, steps: [{ address, change, stage, completed, total, label, text }] }`，整份取代這個專案上一次給的
- `set_start_in`：`{ value: "ask" | "worktree" | "main" }`
- `get_settings` 的回應多 `startIn`

**事件**

- `work-changed`：有 agent 標記了變更的專案，檔案改變時送出，內容是專案的路徑；開始監看時也送一次。前端以它重讀不在主區的看板，重新算下一步，並等整批開工的 worktree 出現。主區的看板仍然用 `project-changed`

**設定檔**

`settings.json` 多 `startIn`，預設 `"ask"`；沒有這個欄位或值不認得時當成 `"ask"`。

**共用文件**

`flockbell-speclink-herd`：`{ name: "Speclink Herd", color, items }`，每筆 `{ id, terminal, title, progress, until_ms, actions? }`。`id` 是終端機編號，`progress` 是 0 到 100 的整數，沒有任務的變更不放 `progress`。

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：資料夾與技能的檢查、標籤一次給、送出前狀態改變、先送再貼、共用文件的內容、版本衝突、過期的按鈕、舊版 hc
- 以假的 hc 伺服器確認方法與順序，不連使用者的 hc
- `npm test -w apps/herd`：能不能開工的每一種情況、三個選項、主資料夾被佔用、整批開工的順序與三種停止、下一步的每一列、送給誰、討論的兩顆按鈕、設定
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs`：面板的規則測試不變

**範圍**

- 範圍內：看板上的開工、整批開工、下一步、討論、標籤、flockbell 的文件
- 範圍外：`model.js` 的規則內容、技能的內容、flockbell 的任何改動、引擎與 CLI

## 銳角檢查的結論

- `start_agent` 的 `folder`：只接受專案的主資料夾，或 git 登記在它底下、現在還在的 worktree，兩邊都換成實際路徑再比，不比字串前綴。別的專案、不存在的資料夾與一般的子資料夾都回報 `folderMissing`。問不到 git 時只剩主資料夾可以用。沒有給時是主資料夾，和以前相同
- `start_agent` 的 `work`：變更或討論要真的在這個專案而且還沒封存，所以這兩個標籤的值不會是任意文字。技能名稱只拿來確認 agent 工作的那一份資料夾裡有沒有 `speclink-<技能>/SKILL.md`，不讀也不執行；空字串與沒有安裝的名稱回報 `skillMissing`，不會開。自己加的 agent 與一般終端機帶了 `work` 時拒絕，不會安靜地少貼標籤
- `send_work` 的對象：要在清單上、列在這個專案底下，而且是認得的 agent。不接受一般終端機，否則下一步會變成 shell 指令。這只擋得住別的專案的；同一個專案裡該送給誰由 D2 的規則決定，測試釘住閒置的不會被選到
- `send_work` 的時機：送之前重讀清單，不是閒置或做完就不送；閒置時 hc 再擋一次。狀態是做完時，hc 沒有對應的條件，重讀到送出之間仍有很短的空隙，那句話會排在它正在做的事後面。在等使用者時不送，重讀之後才開始等的由 hc 拒絕，那句話不會變成答案
- `send_work` 的文字：只有空白時不送，否則等於替使用者按 Enter。內容由前端組成，後端不解讀；裡面的名稱來自專案的檔案，只當作給 agent 的一句話，不經過 shell
- `offer_steps`：只存在記憶體。每一筆要和 agent 目前標記的變更、階段、任務數都相同才寫進共用文件，寫錯編號或過期的不會出現在別的 agent 上。文件只有變更名稱、進度、按鈕的字與那一行指令，沒有路徑與檔案內容；app 當掉時一分鐘內從 flockbell 消失
- 共用文件：帶著讀到的 `version` 寫，衝突時只重讀一次。只寫自己的那一份，結束時只清自己的。寫不進去時不影響看板與開工
- 安裝指令：固定是 `speclink update`，沒有任何內容來自專案或使用者；要加進 `tools` 的代號是程式裡的四種之一
- `set_start_in`：只接受三個值，其他的在進到核心之前就被拒絕。設定檔裡不認得的值當成每次問，不會自己選一種
- 失敗不會安靜地過去：開不起來、沒送出、沒有技能、整批停下來都有說明。例外是標籤貼不上（已經送出，寫進記錄檔）與寫不進 flockbell 的文件
- 測試不連使用者的 hc：後端每一條都用 `FakeCore` 在暫存資料夾開的 socket，前端沒有真正的後端

## Risks / Trade-offs

- [把指令送給不相干的 agent] → D2 從輸入就排除，加上測試；core 端再確認狀態
- [同時開很多個，git 互相搶] → 一個接一個開
- [使用者改了面板的規則，兩邊一起變] → 這是目的；`panelRules.test.ts` 會先紅
- [技能要等一陣子才建立 worktree] → 停在「正在開第 2 個，共 3 個」，可以停止，也可以先做別的事
- [flockbell 上的按鈕過期] → 帶上當時的任務數，不同就不放；`until_ms` 讓當掉的 app 不留下按鈕
- [Windows 與 Linux] → 規則與決策的測試三個平台都跑；worktree 的判斷用 git 的登記，不比對字串前綴。實際開 agent 目前只在 macOS
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
