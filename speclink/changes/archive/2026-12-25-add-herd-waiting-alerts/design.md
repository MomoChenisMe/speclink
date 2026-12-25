## Context

`add-herd-app-shell` 的 core 在清單有任何變化時，把整份狀態交給 `speclink-herd` 轉送給前端。`add-herd-agent-start` 會加上快捷鍵的唯一落點 `apps/herd/src/shortcuts.ts`，以及「從外面切換到某個 agent」的事件 `open-agent`（從 flockbell 點回來時用）。

2026-12-24 查證的事實：

- 目前的 Cargo.lock 是 tauri 2.11.5。官方的 `tauri-plugin-notification` 從 2.6.0 起才會回報使用者點了通知，但它需要 tauri 2.12 以上；Desktop 用同一份 Cargo.lock，會一起被升級
- 那個外掛在 macOS 上是用 `notify-rust` 4.18 顯示通知，在自己的執行緒等使用者點它
- `WebviewWindow::set_badge_count` 在 tauri 2.11.5 就有，macOS 上是 Dock 圖示的數字
- flockbell 沒有對外宣告自己在執行；它的識別碼是 `dev.momochenisme.flockbell`

設計頁寫明：沒有開 flockbell 時，Speclink Herd 用系統通知和 Dock 的數字；有開就交給它。

## Goals / Non-Goals

**Goals:**

- 人在別的視窗時，知道哪個 agent 在等、點一下就到
- 不重複：正在看著的、早就知道的、flockbell 會說的，都不再說一次
- Desktop 不受影響

**Non-Goals:**

- 通知的聲音：設計頁的設定沒有這個開關，需要時再加
- 從通知直接回答問題或同意權限：討論已經決定不替使用者回答
- 每個 agent 或每個專案各自的通知開關
- 把任務進度送給 flockbell：要先讀得到變更的任務數，和看板一起放在第二步
- Windows 與 Linux 的通知、Dock 數字與快捷鍵：第四步
- 終端機卡下方的 agent 數量：使用者在 2026-12-24 確認不放，討論已經排除「N 個等你」

## Decisions

### D1：要不要通知由 core 的純函式決定

`apps/herd/core/src/alerts.rs` 的 `Alerts` 記得每個 agent 上一次的狀態與所屬的專案。輸入是新的整份狀態、使用者正在看的編號與兩個開關，輸出是要跳的通知。Dock 數字直接由狀態算出：清單上的專案裡 `blocked` 的列數。

規則：

- 只看已連上、而且已經讀完各專案檔案的狀態；其他的整份略過，記得的內容不變。斷線接回後狀態相同，就不會再通知一次
- 專案第一次出現時，裡面的 agent 只記下，不通知。打開 app 與加入專案都走這一條。例外是上一份清單上就有的 agent：它改列到新加入的專案時，照常比對
- 專案還在、agent 一時不在清單上時，記得的狀態留著，回到已經知道的專案時沒有變就不通知。專案移出清單時一起忘掉
- 已經知道的專案裡新出現的 agent，視為從「沒有狀態」開始，所以開了就馬上問問題的也會通知
- 變成 `blocked` 是「在等使用者」；變成 `done`（還沒看過）或 `error` 是「做完或出錯」
- 開關關著、使用者正在看著、或 flockbell 開著時不通知，但仍記下狀態，之後不補發

通知的文字由 `speclink-herd` 組成：標題是列的名稱，內容是專案名稱與狀態文字，和左欄相同。不放 agent 的訊息，因為鎖定畫面上也看得到；沒有 Speclink 標籤的 agent，名稱是它自己取的標題，和左欄相同。文字因此在 Rust 與前端的 `messages.ts` 各有一份，由 `speclink-herd` 的測試逐句比對，改了一邊沒改另一邊就會失敗。

不採用的做法：在前端判斷。視窗隱藏時，系統會放慢或停掉網頁的執行，通知會晚到。

### D2：直接接 macOS 的通知中心，不加通知套件

`speclink-herd` 在 macOS 用 Cargo.lock 裡已經有的 `objc2-foundation` 呼叫通知中心（`NSUserNotificationCenter`），把 agent 的編號記在通知裡。使用者點了通知，系統把那則通知交回來，就走 `open-agent` 同一條路：視窗打開、到最前面、切到那個編號。沒有等待的執行緒，也沒有數量上限。同一個 agent 只留最新的一則。Speclink Herd 在最前面、但使用者看的是別的 agent 時，照樣跳橫幅。

編譯只在 macOS 納入；其他平台這個模組不做事。沒有打包的開發版沒有識別碼，系統不收它的通知：寫進記錄檔就好，要用打包版確認。

app 已經結束後才點舊的通知時，系統只會打開 app，不會告訴它點了哪一則。

2026-12-25 用獨立的小程式在 macOS 26 實測，才從原本的 `notify-rust` 改成這樣：

| 做法 | 20 則沒有點的通知，閒置時的 CPU | app 在最前面時 | Dock 數字 |
| --- | --- | --- | --- |
| 直接接 `NSUserNotificationCenter` | 26 秒內沒有增加 | 跳橫幅 | 正常 |
| `notify-rust` 4.19，預設的後端 | 約 0.5% | 不跳 | 正常 |
| `notify-rust` 4.19，新的後端 | 約 7.8% | 跳橫幅 | 不見了 |

選 `NSUserNotificationCenter` 而不是 `UNUserNotificationCenter`：Apple 把前者標為過時，但 macOS 26 仍然可用。後者要先向使用者要求權限，連 Dock 數字的權限也要一起要，只收簽章過的打包版，而且 `objc2-user-notifications` 不在 Cargo.lock 裡。這個變更用不到它多出來的功能。

Apple 之後拿掉 `NSUserNotificationCenter` 時，換成 `objc2-user-notifications` 的 `UNUserNotificationCenter`：啟動時要求提示、聲音與標記三種權限，編號放在通知請求的識別碼，由 delegate 的 `didReceiveNotificationResponse` 取回。只有 apps/herd/src-tauri/src/alerts.rs 裡 macOS 的那一段要改，core 與佇列不變。

不採用的做法：

- `notify-rust`：每則通知要一條執行緒等點擊，所以要有上限；使用者不清通知中心就會滿，之後點通知到不了那個 agent。Cargo.lock 會多 8 個套件，還會升級 Desktop 在 Linux 用到的 `futures-lite`
- 升級 tauri 來用官方外掛：會連 Desktop 一起升級，它的系統匣面板用了釘住版本的原生套件，風險和這個變更不成比例
- 用舊版外掛、不處理點擊：使用者點了通知還要自己找是哪一個

### D3：用識別碼看 flockbell 有沒有在執行

macOS 用 `NSRunningApplication` 以識別碼 `dev.momochenisme.flockbell` 查詢，不列出其他程式。每次狀態改變時查一次，另外每 10 秒查一次，才能在 flockbell 開啟或結束後更新 Dock 數字。只有後端查：和上一次不同時送出事件 `flockbell-running`，設定頁的說明跟著它變，前端不另外輪詢。查詢在一條不會結束的執行緒上，每次查完都要清掉系統留下的暫存物件：2026-12-25 量到 flockbell 開著時不清的話，每查一次多留約 290 位元組。

不採用的做法：請 flockbell 在 hc 裡寫下自己在執行。要先改另一個 repo，而且它當掉時記錄會留著。

### D4：通知在自己的執行緒處理

core 的 `on_change` 是鎖著狀態呼叫的，不能在裡面做會等待的事。`speclink-herd` 把狀態送進一條佇列，由一條執行緒依序做：查 flockbell、算通知、跳通知、設定 Dock 數字。佇列等 10 秒沒有新狀態時，再查一次 flockbell，用上一份狀態重算 Dock 數字。還沒有任何狀態時也查 flockbell，設定頁才說得出目前由誰通知。

### D5：前端告訴後端正在看哪一個

新的 command `set_watching` 帶編號或 null：Speclink Herd 是正在操作的視窗、主區是某個終端機時送編號，其他時候送 null。沿用 `App.tsx` 既有的視窗焦點狀態。

### D6：⌘J 與 ⌘, 加進同一張快捷鍵表

`shortcuts.ts` 的表多兩列，行為由 `App.tsx` 傳入。「下一個在等的」是一個純函式，輸入各專案的列與目前選取的編號。沒有人在等時用既有的 `sonner` 通知說明，固定同一個代號，連按不會疊出好幾則。還沒連上或還沒讀完清單時不知道有沒有人在等，⌘J 不攔截。

整張表在對話框或選單（包括展開的下拉選單）開著時都不作用，但仍然攔截，⌘W 才不會關掉視窗。兩者都把鍵盤焦點留在自己裡面，換掉主區的話，接著打的字與 Enter 會被它們收走。

「一般」的快捷鍵列表與終端機卡下方的提示都從這張表產生，所以列出來的一定是有作用的。`add-herd-skill-picker` 之後在表上加了技能 ⌘⇧N，列表共六列。看板與路線圖的 ⌘F、專案設定的 ⌘S 只在那一頁有作用，由 `@speclink/ui` 的元件處理，不在表上。提示列用 `@speclink/ui` 的 `Kbd`，列表用 `SettingsCard` 與 `SettingsRow`；不新增 `@speclink/ui` 元件。macOS 以外這兩處都不顯示。

## Implementation Contract

**Tauri command**

- `set_watching`：`{ address: string | null }`
- `get_settings` 的回應多出 `notify: { "waiting": true, "done": true }`
- `flockbell_running`：沒有參數，回傳最後一次查到的 `true | false`；之後的變化以事件 `flockbell-running` 送出，內容相同
- `set_notify`：`{ kind: "waiting" | "done", on: boolean }`，保存失敗時回傳原因，開關回到原本的位置。保存期間兩個開關都停用，和設定的其他頁相同

**設定檔**

`settings.json` 多出 `notify: { "waiting": true, "done": true }`。整個欄位或其中一項不在時當成 `true`。內容讀不懂時兩項都當成 `true`，其他設定不受影響。

**畫面**

- 「一般」：在「介面」之後多「通知」（兩個 `Switch` 與一行說明：平常寫收不到時要到系統設定允許 Speclink Herd，flockbell 開著時寫目前由它通知）與「快捷鍵」兩張卡片。macOS 以外還沒有通知與快捷鍵，兩張都不顯示
- 終端機卡下方：一行小字，高度約 24px，跟著終端機卡出現與消失

**失敗時**

- 使用者還沒允許、或在系統設定裡關掉 Speclink Herd 的通知：系統不顯示通知，macOS 26 會連 Dock 數字一起藏掉，app 改不了；app 不另外提醒，左欄照常
- 沒有打包的版本：啟動時在記錄寫一行說明收不到通知，其他照常。系統不回報一則通知有沒有顯示，所以送出之後不另外記錄
- 點了已經結束的 agent：和從 flockbell 點回來時相同，說明它已經結束

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：通知的每一條規則、Dock 數字、設定的預設值與舊檔
- `cargo test -p speclink-herd`：通知文字的組成、佇列的順序、通知帶回的編號、flockbell 開啟與結束各說一次
- `npm test -w apps/herd`：⌘J 的順序、⌘,、`set_watching` 送出的時機、兩個開關、快捷鍵列表、提示列，加 jest-axe
- 用打包版實際收到並點開通知；沒有打包的開發版收不到通知

**範圍**

- 範圍內：系統通知、Dock 數字、讓給 flockbell、⌘J、⌘,、「一般」的兩張卡片、終端機卡下方的提示
- 範圍外：flockbell 的任何改動、`@speclink/ui`、Desktop

## Risks / Trade-offs

- [通知太多] → 只有三種狀態會通知，正在看著的不通知，兩個開關可以關
- [Apple 拿掉 `NSUserNotificationCenter`] → 換法寫在 D2，只動一個檔的 macOS 那一段
- [沒有點的通知越積越多] → 沒有等待的執行緒，同一個 agent 只留最新一則；實作後量一次有 20 則時的閒置 CPU
- [flockbell 開著，但使用者在它裡面隱藏了某個來源] → 那些 agent 兩邊都不通知；這是使用者在 flockbell 的選擇，設定頁會說明目前由它通知
- [Windows 與 Linux] → 判斷與快捷鍵的純函式三個平台都測；通知、Dock 與 flockbell 的查詢只在 macOS 編譯，留到第四步
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
