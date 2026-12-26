---
topic: 目前在A專案的終端機轉去另外一個專案後，speclink herd的畫面就會強制移除但左手邊並不會自動切換到那個專案中
slug: herd-follow-moved-terminal
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: keep-herd-terminals-in-project
---

# Discussion: 目前在A專案的終端機轉去另外一個專案後，speclink herd的畫面就會強制移除但左手邊並不會自動切換到那個專案中

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者在 Speclink Herd 的 speclink 專案底下開了終端機 `t2jf`，切到 `~/lead-skill-test/acme-web` 執行 Claude Code。左欄的那一列消失，主區改寫「t2jf 已經結束」，但查 hc 時它仍在執行，正停在「trust this folder」等使用者允許。`acme-web` 不在 Speclink Herd 的專案清單上，這是消失的原因。需求清楚（畫面不能消失、左欄要跟著換過去），沒有經過釐清階段。

相關的規格：`herd-app`（「左欄依專案列出 agent 與終端機」「終端機依工作資料夾歸到專案」「主區顯示選到的 agent 畫面」）、`herd-core-connection`（終端機換資料夾 10 秒內更新）、`herd-notifications`（不屬於清單上專案的 agent 不通知）；進行中的變更也會改到的有 add-herd-lead-button: herd-app。
Prior discussions: speclink-herd-app, speclink-herd-steps-2-to-4, herd-match-design, herd-agent-row-status, herd-board-beside-new-agent, agent-coordinator-skill

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-26)

**Focus**: 終端機切到清單以外的資料夾之後，左欄把它放在哪裡
**Position**: 左欄多一組「其他」，不屬於清單上任何專案的終端機都列在那裡，主區跟著它換過去，不再消失。
- 要決定的事：
  - 切到清單上的另一個專案 → 已經會移過去，只缺捲動
  - 切到清單以外 → 放進「其他」（這一輪決定）
    - 「其他」裡的 agent 要不要通知、算進 Dock 數字、用 ⌘J 跳到（還沒決定）
    - 怎麼從「其他」把那個專案加入清單
    - 移出清單的專案，它的終端機去哪裡
- 原因：`apps/herd/core/src/projects.rs` 的 `assign` 找不到所屬專案時直接略過那個終端機；`apps/herd/src/App.tsx` 的 `Main` 在清單上找不到選取的列時，一律標成 `ended`，所以活著的終端機也寫成「已經結束」
- 依目前的工作資料夾歸類的規則不變，只是沒有專案時改放「其他」；這推翻 `herd-app`「不屬於任何清單上專案的終端機 SHALL NOT 出現在左欄」（進行中的 add-herd-lead-button 會改同一份規格的「正在做的事優先取 Speclink 的標籤」，不是同一條）
- 清單上的專案之間切換：`herd-core-connection`「終端機清單保持最新」已寫明，`App.tsx` 也會更新選取的專案；但左欄沒有把選取的列捲到看得見的地方（`apps/herd/src` 只有 `OptionList.tsx` 用到 `scrollIntoView`），這次補上
- 只有終端機真的結束時才寫「已經結束」
- 「其他」不是專案：旁邊不顯示看板，也不能接原本專案的工作
- 實際數量：2026-12-26 查 hc，20 個終端機裡有 7 個會進「其他」，包括別的 app 開的 4 個 agent，與 agent 在暫存資料夾裡開的 2 個背景程式
- 介面的檢查：分類的責任在 `apps/herd/core` 的 `projects.rs`，給前端的狀態多一份「其他」的列；只有一條路徑，沒有多層轉接；前端不必知道判斷的規則；拿掉它，清單以外的終端機又會消失
**Ruled out**: 留在原本的專案底下並標出現在的資料夾 — 使用者選擇另設「其他」，也不會讓一列掛在它不在的專案底下；切過去就自動把專案加入清單 — 清單會一直保存，臨時切到下載或測試資料夾也會多出一個專案；從頭到尾都在清單以外的仍不列出 — 使用者要求列出
**Open**: 「其他」裡的 agent 要不要通知、算進 Dock 數字與 ⌘J；怎麼從「其他」加入專案；移出清單的專案，它的終端機要不要改列在「其他」；「其他」的位置與沒有東西時的樣子

### Round 2 — interview (2026-12-26)

**Focus**: 終端機屬於哪個專案，要看現在的資料夾，還是看 hc 上的標記
**Position**: 改成看標記：屬於 Speclink Herd 的 agent 與終端機，不論從哪裡開的，都以 hc 標籤記下它在哪個專案；第一輪「清單以外的放進其他」因此不再是主要做法。
- 改變的原因：使用者更正，從別處開的 agent、終端機，以及從 Speclink Herd 開的，都應該以 hc 標記在 Speclink Herd 底下，現在標得不對
- 歸屬的規則：現在的資料夾屬於清單上某個專案時，就是那個專案，標記跟著換；不屬於任何一個時，照標記留在原本的專案。這樣 `t2jf` 切到 `acme-web` 之後仍在 speclink 底下，畫面不中斷；切到清單上的另一個專案時照舊移過去
- 誰會被標記：從 Speclink Herd 開的；由它們再用 `hc run` 開的，跟著開它的那一個；從 Herdr 或手動用 hc 開的，在清單上某個專案的資料夾裡就算
- 標記由 Speclink Herd 自己補，不靠 agent 記得加參數；標記存在 hc，重開 app 也還在
- 已經有別的 app 來源標籤的不改；`herdr.space` 留著，Herdr 照樣看得到
- 現況（2026-12-26 查 hc 的 21 個終端機）：只有從「＋」開的 `t26r`、`t2jb` 有 `flockbell.source=speclink-herd`（`apps/herd/core/src/launch.rs` 的 `labels`）；`t1t3` 開的 `t26s`、`t2j5` 沒有，左欄看得到它們，flockbell 卻算成 Herdr
- 實測：以 `hc run` 開的子終端機不會繼承標籤，只記下 `parent`
- flockbell 的規則（它的 `src-tauri/src/model.rs` 的 `source`）：先看 `flockbell.source`，再看有沒有 `herdr.space` 或 `herdr.tab`，最後才看開它的那一個。所以只要補上 `flockbell.source`，flockbell 不必改
- 第一輪的「要不要通知」不用另外決定：有標記的都在某個專案底下，照 `herd-notifications` 現有的規則提醒
**Ruled out**: 只看現在的資料夾 — 一離開清單上的專案就找不到歸屬；教 agent 在 `hc run` 自己加標籤 — 規則檔只是指示，漏掉一次就會標錯；改 flockbell 的判斷 — 補標籤就夠，左欄也用得到同一份標記
**Open**: 有了標記之後，「其他」還要不要；專案移出清單後，它的標記與從 flockbell 點進來時怎麼處理；從「其他」或終端機卡把新專案加入清單的入口要不要做

### Round 3 — interview (2026-12-26)

**Focus**: agent 再開的 agent，標記由誰補：改規則檔的提示詞，還是 Speclink Herd 自己補
**Position**: 建議由 Speclink Herd 自己補，規則檔的「Herdr 用法」不用改；等使用者確認。
- 規則檔對電腦上每個 hc 終端機裡的 agent 都有效，不分是哪個 app 開的。別的 app 開的 `t1ng` 就照著它標了 `speclink-herd.task`；提示詞若要求加上來源，它再開的 agent 會被誤標成 Speclink Herd 的
- `flockbell.open` 的網址裡有終端機編號，開好之後才知道，開的時候加不了
- agent 會漏；已經在執行的 agent 讀的也是舊的提示詞
- Speclink Herd 從 `parent` 就看得出是誰開的，看到新的終端機時補上。它沒開著時，等下次打開再補
**Ruled out**: 在規則檔教 agent 加 `flockbell.source` — 會誤標別的 app 的 agent，也不保證每次都加
**Open**: 有了標記之後，「其他」還要不要；專案移出清單後，它的標記與從 flockbell 點進來時怎麼處理；加入新專案的入口要不要做

### Round 4 — interview (2026-12-26)

**Focus**: 有了標記之後，左欄還要不要「其他」，剩下的細節怎麼收
**Position**: 不要「其他」；標記由 Speclink Herd 自己補（使用者都同意），剩下的細節沿用現有的行為。
- 剩下會進「其他」的都不是 Speclink Herd 的：別的 app 開的 agent 與背景程式，以及沒加入清單的資料夾裡的終端機
- 加入新專案不另做入口：`projects.rs` 的 `found` 已經列出有終端機在裡面的 git 專案，`acme-web` 本來就會出現在「加入專案」，加入後依資料夾移過去
- 專案移出清單時標記留著，放回來時連同離開了資料夾的那些一起回來；照 `herd-app`「移出清單不影響檔案與 agent」，不動 agent
- 從 flockbell 或通知點進來、但左欄沒有它時，先分清楚是結束了還是專案不在清單上；現在 `launcher.ts` 與 `App.tsx` 都一律說「已經結束」
- 離開專案資料夾的 agent 不接這個專案的工作：前端的 `isInMain`（`panelRules.ts`）已經擋下旁邊的看板交出工作，但後端的 `copy_of`（`projects.rs`）對專案以外的資料夾會回傳專案本身，`send_work` 擋不住，要補
- 看得到的改變：agent 在暫存資料夾開的背景程式以前不列出，之後會縮排在開它的那個底下
**Ruled out**: 左欄的「其他」 — 使用者決定不要；終端機卡上的「加入這個專案」按鈕 — 現有的「加入專案」已經找得到；移出清單時清掉標記 — 放回來之後，離開資料夾的那些就找不到歸屬
**Open**: 沒有

## Conclusion

**Decision**: 終端機屬於哪個專案，改成同時看現在的資料夾與 hc 上的標記，由 Speclink Herd 自動補上標記，終端機切到清單以外的資料夾時不再從左欄與主區消失；全部放在一個變更。
- 歸屬的順序：
  - 現在的資料夾屬於清單上的某個專案（worktree 換成主資料夾、好幾個符合時取路徑最長的，照現有規則）→ 那個專案，標記跟著換成它
  - 不屬於任何一個 → 標記寫的那個專案，前提是它在清單上
  - 沒有標記，而開它的終端機屬於清單上的某個專案 → 跟著開它的那一個
  - 都沒有 → 不列在左欄
- 例子：在 `speclink` 底下開 `t2jf`，切到清單以外的 `acme-web` 執行 Claude Code → `t2jf` 仍列在 `speclink` 底下、保持選取，畫面不中斷；使用者從「加入專案」加入 `acme-web` → `t2jf` 移到 `acme-web` 底下，主區仍是它
- 標記是 hc 的標籤，補三項：在哪個專案（新的標籤 `speclink-herd.project`）、`flockbell.source=speclink-herd`、`flockbell.open`（能回到它的網址）
  - 從 Speclink Herd 開的，開的時候就帶上
  - 由它們再以 `hc run` 開的，以及從 Herdr 或手動用 hc 開、資料夾在清單上某個專案裡的，Speclink Herd 看到時補上；沒開著時，下次打開再補
  - 自己或開它的那一個已經有別的 app 的 `flockbell.source` 時，來源與網址都不改
  - `herdr.space` 與其他標籤不動，Herdr 照樣看得到
  - 只在值不同時才寫；寫不進去時不影響 agent，左欄照常顯示
- 重新打開剛關掉的 agent 時帶回專案的標記，離開了專案資料夾的才會回到原本的專案底下
- 主區與提示只有在終端機真的結束時才寫「已經結束」；它還在執行、只是專案不在清單上時，說明是專案不在清單上
- 選取的終端機移到另一個專案時，左欄捲到看得見它
- 現在的資料夾不在所屬專案裡的 agent，不接那個專案的工作：旁邊不顯示看板，技能跳窗與卡片不能把工作交給它，看板的卡片也不列出它
- 通知、Dock 數字、⌘J 與搜尋照現有規則，左欄列出的都算
- agent 在別的資料夾開的背景程式會縮排在開它的那個底下，可以用現有的小箭頭收起
- 專案移出清單時標記留著，它的終端機不列出；放回來時一起回來
- 介面：歸屬的判斷放在 `apps/herd/core` 的 `projects.rs`，補標籤走 `link.rs` 現有的 `label`；前端只拿到分好的列，多知道一件事：它現在在不在專案的資料夾裡。拿掉這一層，離開資料夾的終端機又會消失
- 要改的規格：`herd-app`（終端機依工作資料夾歸到專案、左欄依專案列出、主區顯示選到的 agent 畫面）、`herd-agent-lifecycle`（來源標籤、重新打開、網址指到不存在的 agent）、`herd-core-connection`（終端機換資料夾）、`herd-notifications`（agent 已經結束）、`herd-board`、`herd-start-work`、`herd-skill-picker`、`herd-side-detail`（不接原本專案的工作）
- 進行中的 `add-herd-lead-button` 也改 `herd-app`，但是另一條需求，兩者沒有先後
**Rationale**: 只看資料夾時，終端機一離開清單上的專案就沒有歸屬，活著的 agent 會從畫面消失，連它在等使用者都看不到；標記存在 hc，重開 app 也還在，flockbell 又本來就先看來源標籤，所以同一份標記能同時修好左欄與 flockbell 的分類，flockbell 不必改。由 app 補而不靠提示詞，是因為規則檔對每個 app 開的 agent 都有效，會誤標別人的，也不保證每次都做。
**Rejected alternatives**:
- 左欄多一組「其他」 — 有了標記之後，剩下的都不是 Speclink Herd 的
- 切過去就自動把專案加入清單 — 清單會一直保存，臨時切到下載或測試資料夾也會多出一個專案
- 在規則檔教 agent 開別的 agent 時加上來源標籤 — 會誤標別的 app 的 agent，會漏，而且網址要等開好才知道編號
- 改 flockbell 的判斷 — 補標籤就夠
- 終端機卡上的「加入這個專案」按鈕 — 現有的「加入專案」已經列出有終端機在裡面的 git 專案
- 移出清單時清掉標記 — 放回來之後，離開資料夾的那些就找不到歸屬
**Deferred**: none
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion herd-follow-moved-terminal
