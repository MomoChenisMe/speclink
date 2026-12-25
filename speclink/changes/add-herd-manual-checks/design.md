## Context

2026-12-25 查證的事實：

- 手動任務是任務清單裡標 `[M]` 的項目。看板的 `ChangeItem` 只有數量，沒有每一項的文字；文字要讀任務清單
- `packages/ui` 的 `parseTaskDoc` 與 `splitTaskText` 已能拆出標題、做法與「驗證：」之後的內容
- 任務清單沒有記錄什麼時候勾的
- `add-herd-detail-pages` 有 `set_task_done` 與 `change_document`；`add-herd-start-work` 有 `start_agent` 的 `folder` 與 `work`、`send_work`
- 卡片與 agent 的配對先看變更的標籤，再看工作資料夾在不在 worktree 裡，所以在 worktree 裡代測的 agent 會被當成在做那個變更
- `BoardViewSwitch` 固定兩個選項，Desktop 的 `BoardMode` 也是兩個值

## Goals / Non-Goals

**Goals:**

- 打開一頁就知道現在要試什麼
- 試出問題時，一句話就能交給對的 agent

**Non-Goals:**

- 判斷這台電腦測不了：app 無從得知，由代測的 agent 說明
- 把代測的回報與截圖搬進這一頁：沒有把結果傳回 app 的管道，要另外設計
- 代測後自動打勾：打勾代表使用者看過
- 放進 Desktop

## Decisions

### D1：清單由任務文件推導

`read_manual_checks` 逐一讀進行中、而且有還沒完成的手動任務或今天通過過的變更，回傳任務清單的原文；前端用 `parseTaskDoc` 與 `splitTaskText` 拆，和詳情頁同一份規則。分段用清單已有的程式任務剩餘數，不重算。

沒有手動任務的變更不讀檔。

不採用的做法：在 Rust 再寫一份拆文字的規則。兩邊會不一致。

### D2：今天通過的由 app 記住

app 的設定資料夾多一個 `checks.json`，記下在這裡通過的專案、變更、任務與時間，用既有的 `Saved`。讀取時丟掉不是今天的，也丟掉任務清單上已經不是完成的。

順序是先寫任務清單，成功後才記下；記不下時任務仍然算通過，只是不出現在「今天通過的」。日期以電腦的時區為準。

不採用的做法：把時間寫進任務清單。那是共用的檔案格式。

### D3：用一個標籤記住 agent 在處理哪一項

交給 agent 時多貼一個標籤 `speclink.check`，值是 `fix:<任務>` 或 `test:<任務>`；`<任務>` 是任務的穩定 ID，沒有時是 `<變更>#<序號>`。`Row.work` 多一個欄位 `check`。畫面依標籤與狀態決定要寫「在處理」「在測」「可以再試」或「測完了」。

通過、取消，或同一項重新交給別的 agent 時，清掉舊的標籤：`fix:<任務>` 清成空的，`test:<任務>` 只拿掉任務、留下 `test:`。代測的 agent 可能在變更的 worktree 裡，整個拿掉就會被算成在做那個變更（見 D4）。

agent 接下別的工作時也清掉：一般的下一步，與使用者在選單替它指定變更。重新打開關掉的 agent 時保留。

### D4：代測的 agent 不算在做這個變更

`panelRules.ts` 在呼叫配對規則之前，先拿掉 `check` 以 `test:` 開頭的 agent，所以卡片、下一步與主資料夾的占用都不會算到它。它不貼 `speclink.change`，名稱是 `test-<變更>`，超過 32 個字時截斷。

使用者的規則檔可能要 agent 自己貼 `speclink.change`，所以只看 `check`，貼了也不算；交給 flockbell 的進度也不列它。同一個變更平常只能同時開一個 agent，代測的每一項各算一件事，才能同時請好幾個。

它自己標記了變更時，終端機旁邊仍然看得到那個變更（`herd-side-detail`），但最下面那一列不寫「做完接」：測完輪到使用者。那裡的下一步照規則送給別的或開新的。

交給它的文字由前端組成，包含變更名稱、那一項的全文、只回報不打勾、測不了要說明原因、最後用一句話寫出結論。

### D5：回報問題送給原本的 agent

對象由 `planDelivery` 決定，和下一步相同。內容是那一項的標題、使用者的句子，並寫明先找出原因再修、修好後說明怎麼再試、不要打勾。開新的時加上變更名稱與資料夾，並貼 `speclink.change`。寫到一半的文字和其他還沒送出的話放在一起，去看別頁再回來時還在。

`send_work` 的 `work` 沒有技能時，不改 agent 原本的技能標籤。

### D6：切換多一個選項

`BoardViewSwitch` 多一個可省略的 `extra`（`{ value, label, count }`），畫在最右邊。Desktop 沒有給，仍是兩個選項；`BoardMode` 的兩個值不變，Speclink Herd 自己加第三個值。

### D7：沿用的元件

`Card`、`Badge`、`Button`、`Input`、`Callout`、`EmptyState`、`StatusDot`，情境用詳情頁規格內容的同一個元件（`CapabilityHeader` 與 `DeltaSpecView`），行內程式碼用 `InlineMarks`；後兩個原本只在套件裡用，改成對外匯出。不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**

- `read_manual_checks`：`{ project }`，回傳 `{ changes: [{ name, tasks }], failed: [{ name, reason }], passed: [{ change, task, at }] }`；`tasks` 是任務清單的原文
- `pass_check`：`{ project, change, task, passed }`，寫任務清單並更新 `checks.json`
- `start_agent` 與 `send_work` 的 `work` 多 `check?`，`skill` 改成可省略
- 開終端機沿用 `start_agent` 的 `folder`，agent 選一般終端機

**檔案**

`checks.json`：`{ "version": 1, "passed": [{ "project", "change", "task", "at" }] }`，`at` 是毫秒。檔案壞掉時改名留存，從空的開始，不影響任務清單。

**失敗時**

- 送不出去：保留寫好的文字，說明原因
- 代測的 agent 結束：那一項恢復成沒有人在測

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：讀取、通過與取消只改一行、跨日、`checks.json` 壞掉、清單外的專案、標籤的貼上與清除
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe；代測的 agent 不出現在卡片上
- `npm test -w packages/ui`：切換的第三個選項給與不給
- `npm test -w apps/desktop`：看板切換的測試不變

**範圍**

- 範圍內：手動驗收的清單、通過、回報問題、代測
- 範圍外：`[M]` 的規則、技能的內容、引擎與 CLI

## 銳角檢查的結論

- `pass_check` 的對象：專案要在清單上、變更要還在，任務要是清單裡標了 `[M]` 的那一項；程式任務、已經改掉或刪除的任務都回 `error.checkGone`，檔案不變。不是引擎產生的 ID 會先找到那一項，再用它是第幾項寫入，不會勾到別項
- 交給 agent 的文字：開頭是固定的中文，任務內容與使用者的句子不會變成斜線指令或命令列參數；換行與其他控制字元換成空白，不會被終端機當成按鍵；`{…}` 一次換完，內容裡有同樣的字也照原樣。任務清單是專案自己的檔案，信任程度和技能讀它時相同
- 標籤的值：`fix:` 與 `test:` 以外的值不影響任何判斷；沒有給時貼空的，舊的不會留著。標籤貼不上時指令已經送出，只印在紀錄，畫面少寫一行
- `checks.json`：壞掉時改名留存、從空的開始；不是今天的、任務清單上已經不是完成的都不列。它只決定「今天通過的」列哪些，任務有沒有完成一律以任務清單為準
- 已知的限制：一個 agent 只有一個標籤，它修好第一項後又收到第二項時，第一項不再寫「可以再試」，按鈕仍然可以按；沒有 ID 的舊任務清單，處理途中如果在別處勾了任務、產生了 ID，那一項就不再寫誰在處理

## Risks / Trade-offs

- [代測的 agent 自己打勾] → 內容寫明不要打勾；勾了會出現在任務清單，使用者仍可取消
- [Herdr 面板把代測的 agent 當成在做這個變更] → 只影響在 worktree 裡代測、同時又用面板的人；面板的規則這次不改
- [變更很多時讀很多檔] → 只讀有手動任務的變更，而且只在這一頁打開時讀內容；數字用清單已有的數量
- [Windows 與 Linux] → 日期用系統時區；檔案的寫入沿用既有的函式
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
