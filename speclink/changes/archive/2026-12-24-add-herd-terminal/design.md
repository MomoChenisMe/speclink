## Context

`add-herd-app-shell` 完成後，app 已經有左欄、hc 連線與一個唯讀的文字畫面。這一刀把主區換成終端機。

herdr-core 0.1.23 提供兩種連線模式。左欄用的是一行一則 JSON；終端機要用另一種：連上後送 `hello` 帶 `framed: true`，之後每個訊框是 `[頻道 u32 小端][種類 u8][長度 u32 小端][內容]`。頻道 0 是 JSON-RPC，`terminal.attach` 會回一個新頻道，上面是終端機的原始位元組。訊框種類：

| 種類 | 名稱 | 方向與內容 |
| --- | --- | --- |
| 0 | DATA | 雙向，終端機的位元組 |
| 1 | CREDIT | 告訴對方已經收下多少位元組，可以再送 |
| 2 | CLOSE | 頻道結束，core 送出時帶原因 |
| 3 | RESIZE | 欄數與列數，各 u16 小端 |
| 4 | FOCUS | 1 是取得焦點，0 是失去 |
| 5 | FACTS | JSON：底色、文字色、游標色、每一格的像素大小 |
| 6 | AUTOMATIC_INPUT | 終端機自動產生的回覆，不算人在打字 |
| 7 | SIZE_CONTROL | core 送來：目前的欄列數，以及這個視窗是不是決定大小的那一個。0.1.23 還沒有，見 D8 |

2026-12-23 在隔離的核心上實測：不經虛擬終端機也不執行 `hc attach`，直接用 socket 可以收送位元組、改大小，中文有正確回顯。

前端的終端機元件用 xterm.js 6.0.0。它在 macOS 的 WebView（WebKit）裡有幾個已知缺口，要在這一刀補上，見 D4 與 D5。

## Goals / Non-Goals

**Goals:**

- 使用者可以整段討論都在 Speclink Herd 裡進行，不必切回 Herdr
- 中文輸入、快捷鍵、捲動的手感和 Herdr 一致

**Non-Goals:**

- 分頁、分割畫面：左欄已經能切換（討論已排除）
- 開啟、關閉、重新打開 agent：`add-herd-agent-start`
- 右欄的 Speclink 內容、把選取的文字交給 agent：第二步與第三步
- 終端機內搜尋、字型與字級的設定：需要時另開變更；字級固定 14
- 其他機器上的終端機、Windows 的按鍵與字型：第四步
- 點檔案路徑打開檔案：終端機的文字不可信，只開 `http` 與 `https`

## Decisions

### D1：每個開著的終端機各用一條 framed 連線

`apps/herd/core` 新增串流模組：開連線、送 `hello`（`framed: true`）、呼叫 `terminal.attach`（`history` 為 2000，帶欄列數與顏色），然後一條執行緒讀訊框、一條依序寫出。關掉就是關閉那條連線。

訊框的編碼與解碼是純函式，和 socket 分開測試。長度超過 16 MB 的訊框視為協定錯誤，中斷連線。

不採用的做法：一條連線開很多頻道。省下的只有幾條本機連線，卻要多管頻道編號，而且一個終端機卡住會連帶影響其他的。

### D2：位元組不轉文字，收下多少才還多少額度

core 收到的位元組經 Tauri 的 `Channel` 以原始位元組送到前端，前端交給 xterm.js 的 `write`；寫完的回呼再通知 core 送出等量的 CREDIT。前端來不及畫時，core 會自動停送，不會把記憶體撐大。

位元組、大小改變與結束共用同一個回呼，照發生的順序交給前端；分開送的話，大小改變可能早於它之前的輸出。

使用者的輸入由前端以位元組送回，每個畫面一條先進先出的佇列，保證順序。連線中斷後到接回之前不收輸入，所以斷線期間打的字不會在接回後送出。第一次打開、還沒接上時打的字會留著，接上後依序送出。

`write` 解析期間 xterm.js 自己產生的回覆（例如裝置查詢）以 AUTOMATIC_INPUT 送出，其他以 DATA 送出。焦點的回報（`CSI I` 與 `CSI O`）不送：core 收到 FOCUS 時會自己告訴程式，再送就會重複。分開送，hc 才不會把自動回覆當成人在打字，而延後送給 agent 的訊息。

### D3：xterm.js 加 WebGL，失敗時退回一般繪製

固定版本 `@xterm/xterm` 6.0.0、`@xterm/addon-fit` 0.11.0、`@xterm/addon-webgl` 0.19.0、`@xterm/addon-web-links` 0.12.0。取得不到 WebGL 或中途失去時，移除該外掛，xterm.js 會改用一般繪製，內容不變。

字型隨 app 打包 JetBrains Mono，字級 14、字重 500，行高 1；符號與中文用系統字型補。xterm.js 只在打開時量一次字寬，所以要等字型載入（最多等 1.5 秒）再打開。WebGL 會把字寬取整數像素，需要時補一個像素的字距，避免字擠在一起。

沒有顯示的畫面不量大小，否則程式會被縮成幾欄寬。

### D4：補上 WebKit 輸入法的三個缺口

- 輸入法開著時按 Shift 加符號，WebKit 送出 input 事件與 keyCode 229 的 keydown，xterm.js 會丟掉那個字（xterm.js 的 issue 5374 與 5887）。做法：記下 xterm.js 送出的內容，input 事件 30 毫秒後仍沒送出的文字，由我們送出一次
- 在長行結尾選字時，選字的文字會超出右緣並把整張卡往左推。做法：觀察選字元素的位置，超出時往左移；外層容器被捲動時立刻歸零
- 選字期間不攔截任何按鍵，交給輸入法

這三件事放在 `apps/herd/src/terminal/ime.ts`，以模擬事件測試。

2026-12-23 在 macOS 的 WKWebView 上以系統的拼音輸入法實測（當時沒有啟用注音；兩者走同一套選字事件），測試照這個順序模擬：

| 輸入 | 事件順序 |
| --- | --- |
| 選字過程的每一鍵 | compositionstart（第一鍵）、compositionupdate、input `insertCompositionText`、keydown 229 |
| 選定 | input `deleteCompositionText`、input `insertFromComposition`、compositionend、keydown 229 |
| Shift 加符號 | keydown Shift、input `insertText`、keydown 229 |

三種都是文字先到、keydown 在後，和 issue 裡寫的 keydown 先到不同；兩種順序都有測試。

### D5：自己追蹤鍵盤模式並編碼組合鍵

xterm.js 6.0.0 不認得 kitty 鍵盤協定（`CSI > 旗標 u`、`CSI < u`、`CSI = 旗標 ; 模式 u`）與 modifyOtherKeys（`CSI > 4 ; 等級 m`），所以 Ctrl+Enter、Shift+Enter 會變成一般的 Enter。做法：註冊這幾個序列的處理器，一般畫面與替代畫面各記一份堆疊；按鍵依目前的模式編碼，`apps/herd/src/terminal/keys.ts` 是「按鍵加模式得到位元組」的純函式。

攔下的按鍵要標記為已處理，否則 macOS 會把 Ctrl+Enter 當成打開選單。Option 當成 Alt。

程式沒有要求延伸模式時，Shift+Enter 與 Ctrl+Enter 也要和一般的 Enter 不同。2026-12-23 在隔離的核心上用 `hc keys` 量到的位元組如下，實作照這張表：

| 按鍵 | 沒有要求 | kitty 模式 |
| --- | --- | --- |
| Shift+Enter | `CSI 27;2;13~` | `CSI 13;2u` |
| Ctrl+Enter | `CSI 27;5;13~` | `CSI 13;5u` |
| Option+P | `ESC p` | `CSI 112;3u` |
| Esc | `ESC` | `CSI 27u` |

modifyOtherKeys 等級 1 和沒有要求時相同；等級 2 時 Option+Enter 是 `CSI 27;3;13~`。

⌘ 開頭的組合鍵不送進程式：⌘C、⌘V 由 app 處理，其他留給選單。

### D6：滾輪以列為單位交給程式

程式開啟滑鼠回報時，xterm.js 每個滾輪事件最多只送一次回報，捲動會跟不上手指。做法：累計移動距離，每滿一列就送一次，方向相反時歸零。沒有開啟滑鼠回報時，維持 xterm.js 的捲動。

滑鼠以像素回報時（`?1016`），座標換算成 FACTS 裡告訴 core 的格子大小，兩邊用同一把尺，點選才不會偏移。

### D7：圖片經 hc 存檔後貼路徑

貼上事件帶圖片時，前端把位元組交給 core，core 呼叫 `terminal.put`（上限 8 MB），得到路徑後以貼上的形式送進終端機。超過上限時在前端就擋下。檔案由 hc 管理，終端機移除時一起刪除，不寫進專案。

文字一律以貼上標記（`ESC [ 200 ~` 與 `ESC [ 201 ~`）包住送出，只在程式開啟該模式時加。內容只留換行與定位字元，其他控制字元先移除：這樣貼上的文字不能自己結束貼上，再當成按鍵執行。

### D8：保留 8 個，取得焦點才決定大小

前端保留最近 8 個畫面，超過時關掉最久沒看的那一個；只關畫面，不影響程式。切回來時送 FOCUS 1 與目前大小，切走或視窗失去焦點時送 FOCUS 0。收到 SIZE_CONTROL 說大小由別的視窗決定時，畫面改用那個大小顯示，不送 RESIZE。

SIZE_CONTROL 在 herdr-core 0.1.23 還沒有，之後的版本才有。`terminal.attach` 帶 `size_control: true`，回應說支援時照上面的做法。不支援時，比對 `terminal.list` 的欄列數：不是使用者正在操作的畫面發現大小變了，就重新接上，並說明自己不是正在操作的視窗，不搶大小。重新接上時不顯示「正在重新連線」，新的畫面到了才換掉舊的。

2026-12-23 以隔離的 core 0.1.23、Herdr 0.1.21 與打包好的 Speclink Herd 開同一個 Claude Code 實測：

- 大小：在 Speclink Herd 打字時是 107×40，在 Herdr 打字時變成 88×28，來回三次都跟著改。兩邊輪流打的 `1122334455` 依序到齊。Speclink Herd 取得焦點就改大小，Herdr 要等使用者在裡面打字才改，在那之前 Herdr 會用自己的欄數顯示較寬的畫面，看起來是折行的
- 大量輸出：`seq 1 100000` 約 0.3 秒結束；輸出一百萬行時切換終端機約 0.4 秒，結束後照常打字
- 已知限制：core 重送畫面時，把上色文字後面沒有寫過的空格也塗成同一個底色（`ESC[41mAB ESC[0m ESC[5C X` 重送成 `ESC[41mAB` 加五個空格）。所以 Herdr 在用、Speclink Herd 只是看著時，有些底色會多出幾格；收到的內容分不出是不是真的有底色，這裡不修，程式重畫或回到這個視窗就正常

### D9：看過的記錄用 flockbell 的標籤

使用 `flockbell.seen`，值是 `turn`：這是 flockbell 公開的約定，使用者有沒有裝 flockbell 都不影響。左欄已經會讀它（`add-herd-app-shell`），所以貼上後顏色自己會變。條件是視窗在最前面、主區顯示它滿 1 秒。

不寫 `herdr.seen`：那是 Herdr 自己的標籤，由它自己維護。

### D10：移除唯讀的文字畫面，保留讀取函式

`LastLines` 元件與測試移除。core 讀取最後幾行的函式與它的 command 保留，`add-herd-agent-start` 的 agent 格子會用到。

### D11：自己畫 Kitty 協定的縮圖

2026-12-23 使用者實機發現：貼上截圖後，Claude Code 畫的縮圖變成一排方框，還蓋到外框外面。錄下的輸出是 Kitty 圖片協定：

- `ESC _ G a=T,U=1,q=2,f=100,i=<編號>,c=<欄>,r=<列>,p=1 ; <PNG 的 base64> ESC \` 送出圖片；`a=p,U=1` 改大小或放回畫面，`a=d,d=I` 連內容一起刪除，`a=d,d=i` 只收起來、內容要留著
- 要顯示的每一格寫 U+10EEEE，後面兩個組合字元是圖片的第幾列與第幾欄，文字顏色是圖片的編號

xterm.js 6.0.0 不認得這個協定；`@xterm/addon-image` 0.9.0 只有 Sixel 與 iTerm 的格式，測試版（0.10.0-beta）加了 Kitty，但沒有 U+10EEEE 這一種，也要搭配測試版的 xterm.js。所以自己做這一小塊，放在 `apps/herd/src/terminal/pictures.ts`：

- 程式的輸出交給 xterm.js 之前先取出圖片指令，把記號換成一個空白加兩個看不見的字元（U+E0100 起），列與欄就記在格子裡，捲動與重排由 xterm.js 處理
- 每次畫面更新後，掃描看得到的格子，把圖片畫在疊於文字上面的畫布
- 圖片留在畫面裡，重新接上時不清掉，因為 core 只重送文字，不重送圖片
- 只收直接送來的 PNG；給檔案路徑的不收，因為輸出不可信，不該照它讀檔
- 上限：一張的 base64 16 MB，全部合計 32 M 像素，超過時先丟最舊的

大張的截圖由 Claude Code 先縮小，再以 `m=1` 分成每段 4096 個字元送出（2200×1419 的截圖縮成 447×288，共 12 段），2026-12-23 以錄下的輸出在 WKWebView 重播確認。

2026-12-23 使用者裝上後又遇到一次空白的外框：系統紀錄顯示圖片已收到並開始解碼。原因是把 `d=i` 當成 `d=I`，連內容一起刪了，接著的 `a=p` 沒有東西可以放回。Claude Code 重排畫面時會送這兩個指令。

程式詢問「支不支援圖片」時不回答：這裡只做了縮圖這一種，回答支援的話，其他程式會改用我們沒做的方式畫圖。影響是只有 Speclink Herd 開著時啟動的 Claude Code 不畫縮圖，只顯示 `[Image #1]`；在 Herdr 裡啟動的由 Herdr 回答，兩邊都看得到。

## Implementation Contract

**core 對外**（`speclink-herd-core`，不依賴 Tauri）

- 開啟：輸入終端機編號、欄數、列數、顏色與格子大小、依序收位元組、大小改變與結束的回呼；回傳可以送位元組、送自動回覆、改大小、改焦點、改顏色、還額度、關閉的控制代碼
- 結束的原因分三種：`ended`（程式結束）、`lost`（連線中斷，會重試）、`failed`（附一行說明）
- 中斷：呼叫 `terminal.interrupt`，逾時 10 秒，回傳 `stopped`、`exited`、`stillWorking`、`unknown`
- 存圖片：呼叫 `terminal.put`，回傳路徑
- 標記看過：呼叫 `terminal.label`

**Tauri command**：`terminal_open`（回傳畫面代號，位元組走 `Channel`）、`terminal_input`、`terminal_reply`、`terminal_resize`、`terminal_focus`、`terminal_facts`、`terminal_ack`、`terminal_close`、`terminal_interrupt`、`terminal_put_image`、`mark_seen`、`open_url`。`open_url` 只接受 `http` 與 `https`，在 Rust 端檢查。

**失敗時**

- 開啟時終端機已不存在：主區說明它已經結束，和左欄移除那一列一致
- 連線中斷：保留最後的畫面，上面蓋一行「正在重新連線」；接回後清空並重畫
- 中斷沒有效果、圖片太大、存檔失敗：終端機卡下緣顯示一行說明，不影響打字

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：訊框的編碼解碼（含切成好幾段收到、長度超過上限）、以假的 framed 伺服器測開啟、額度、斷線、三種結束原因、中斷與存圖片
- `npm test -w apps/herd`：按鍵編碼表、輸入法三個缺口、滾輪累計、貼上標記、縮圖、終端機卡的動作、8 個上限、看過的條件
- 使用者在自己的電腦上實際討論一次

**範圍**

- 範圍內：主區的終端機、終端機卡、上述 command、移除唯讀畫面
- 範圍外：左欄的版面、設定頁、開關 agent、`packages/ui` 的元件

## Risks / Trade-offs

- [jsdom 測不出真正的輸入法、WebGL 與觸控板] → 純函式先測到底，真正的手感列為手動任務，並以本機 WKWebView 實測輸入法事件的順序
- [xterm.js 升版後缺口可能已修好或改變] → 版本固定；補丁各自獨立成檔，升版時逐一關掉重測
- [終端機輸出是不可信的內容] → 只開 `http`、`https`；不實作由程式寫入剪貼簿的序列；貼上內容移除換行與定位以外的控制字元
- [同一個終端機在兩個視窗開著，大小來回跳] → 只有取得焦點的視窗送 RESIZE，依 SIZE_CONTROL 決定
- [Windows 與 Linux] → 串流模組以 `cfg(unix)` 包住，訊框編解碼與前端邏輯三個平台都測；⌘ 在其他平台對應 Ctrl+Shift，留到第四步確認
- [大量輸出時畫面卡住] → 額度機制限制在途位元組；手動任務以連續輸出十萬行確認視窗仍可操作
- [既有輸出的回歸] → 不碰 `speclink` 的任何輸出、golden 與 CLI 測試

### 銳角檢查的結論

| 項目 | 結論 |
| --- | --- |
| 訊框長度 | 先看長度才配置記憶體，超過 16 MB 就中斷並說明；不認得的種類與長度不對的 SIZE_CONTROL 略過；欄數或列數是 0 時不送 |
| 輸出觸發的動作 | 能觸發的只有自動回覆（走 AUTOMATIC_INPUT）與鍵盤模式（堆疊最多 100 層）。沒有註冊寫入剪貼簿的 OSC 52，視窗操作的序列維持關閉，連結要使用者按住 ⌘ 點 |
| 貼上內容 | C0 與 C1 控制字元都移除，只留換行與定位；hc 回傳的檔案路徑走同一條路。程式沒有開啟貼上模式時不加標記，多行文字會逐行執行，和一般終端機相同 |
| `open_url` | 在 Rust 端檢查，只收 `http://` 與 `https://`，含空白或控制字元的拒絕；不經過 shell |
| 程式畫的圖片 | 不讀它給的檔案路徑；先看 PNG 檔頭的寬高再解碼；內容、總像素與沒有結束的指令都有上限 |
| 圖片大小與檔名 | 前端與 core 都擋 8 MB；檔名只由檔頭判斷的格式決定，不採用剪貼簿的名稱；不是 PNG、JPEG、GIF、WebP 的拒絕；終端機要在清單上 |

## Open Questions

沒有未決的問題。
