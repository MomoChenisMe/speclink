---
topic: 內嵌宿主第十一輪的四項需求（討論代號 embedded-host-needs-11）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-11.md，接在討論 embedded-host-needs-10 之後；請把文件裡的每一項當成待檢驗的主張，對照 0.20.0 的程式碼確認。
slug: embedded-host-needs-11
status: promoted
created: 2026-11-28
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: spec-list-detail-fields, archived-list-why-excerpt
---

# Discussion: 內嵌宿主第十一輪的四項需求（討論代號 embedded-host-needs-11）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-11.md，接在討論 embedded-host-needs-10 之後；請把文件裡的每一項當成待檢驗的主張，對照 0.20.0 的程式碼確認。

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

一個內嵌引擎的宿主升到 0.20.0 之後，在自己的用戶端做了全頁的規格模式（進度、正式規格、已封存三組畫面），逐項檢查動詞給的資料夠不夠用，提出四項不足：I1 正式規格的清單只有 id 與 path、I2 匯入的文件最後修改時間都是匯入那一刻、I3 已封存變更的清單沒有說明那一行、I4 既有的項目沒有建立者的識別也補不上。那個宿主是私有的，這份記錄不寫它的名稱與內部細節。
主題是一份文件，所以沒有 grill 階段，也不另列假設：文件的每一條主張直接對照 0.20.0（engine v1.61.0）的程式碼分診。
相關的正式規格：verb-contract（「清單的詳細輸出」的情境「--detail 與 --specs 並用被拒絕」、「已封存變更的清單」、「建立者識別的輸出」）、client-protocol（「已封存清單的呈現輔助欄位」、匯入包）、server-verb-api、host-kit（「匯入的取代模式與試跑」）、free-fields、trace-verb、desktop-app、user-documentation。開場時沒有進行中的變更，所以沒有在途的 delta。
Source doc: ~/Documents/GitHub/speclink-embedded-host-needs-11.md
Prior discussions: embedded-host-needs-10, embedded-host-needs-6, spec-archive-drawer-ux, spec-manual-page-alignment

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-11-28)

**Focus**: 來源文件四項主張的分診：現況是否屬實、需求是否合理、各自怎麼做
**Position**: 四項的現況都屬實；I1 與 I3 做，I2 改用規格內文的 `@trace` 當來源後併進 I1，I4 不改引擎。使用者確認「上次修改」取自 `@trace`，其餘三項照建議。
- I1 屬實：`list --specs --json` 每一筆是 `SpecSummary { id, path }`（`crates/protocol/speclink-protocol/src/query.rs:651`、`speclink-core/src/lifecycle/listing.rs:465`）；`show <能力> --item-type spec --json` 只回全文，沒有摘要
- I1 的對照：Desktop 本機自己讀每一份全文再數（`apps/desktop/core/src/query.rs:349`，欄位 `requirementCount`、`purposeExcerpt`、`purposeTbd`、`traceCount`）；Desktop 遠端只拿到 id 與 path（`apps/desktop/src-tauri/src/lib.rs:1396`），和宿主是同一個缺口
- I1 與正式規格衝突：verb-contract 的情境「--detail 與 --specs 並用被拒絕」；決定解除這個衝突，`list --specs --json --detail` 每一筆多 `purposeExcerpt`（Purpose 段第一個非空行、不截斷）與 `requirementCount`，不帶 `--detail` 的輸出不變
- I2 屬實：一次提交只有一個時間（`speclink-store-port/src/types.rs:307`），匯入包的文件沒有時間欄位（`speclink-protocol/src/query.rs:41`）
- I2 文件漏掉的事實：封存在每一條 ADDED／MODIFIED 的需求後寫 `@trace`（來源變更與 `updated`，`lifecycle/archive.rs:635`），它在規格內文裡、匯入後還在；Desktop 的規格詳情頁已經用它算「最近更新」（`packages/ui/src/specSummary.ts` 的 `traceSpan`）。本機實測 92 份規格、889 條需求、882 段 `@trace`，每一份都算得出最後更新日；`updated` 有兩種寫法（只有日期 270 段、完整時間 612 段）
- I2 的決定：`--detail` 再多回最後一個改到它的變更名稱與日期，取 `updated` 最大的那一段 `@trace`，日期只給 YYYY-MM-DD；`trace <能力> --json` 的 `changes` 是同一種倒查，但一次只算一個能力；引擎沒有能力改名的機制，`@trace` 跟著內文走所以不受影響
- I3 屬實：`list --archived --json` 沒有 `whyExcerpt`（`listing.rs:417`）；「241 次讀取」的代價不成立，引擎已經替每一筆批次預取 4 份文件（`listing.rs:398`），提案是同一批的第 5 份。決定直接加 `whyExcerpt`，用 `listing::why_excerpt`，沒有就不出現，不加旗標
- I4 屬實：識別只在建立時寫入（`lifecycle/newcmd.rs:49`、`lifecycle/discuss.rs:576`），沒有修改的動詞；自由欄位只有進行中的變更與討論能寫。Desktop 在讀取時合併：沒有識別的卡片，名稱只對應到一個識別時併進那個人（`packages/ui/src/search.ts:113`）
- I4 的決定：引擎不改；宿主在讀取時對應（有 `createdById` 用它，沒有時取 `createdBy` 的信箱和自己的使用者名冊比對），SDK 文件寫明這個做法
**Ruled out**: Purpose 整段合成一行 — 和 `whyExcerpt`、Desktop 的「第一個非空行」規則分歧；不帶 `--detail` 就多回新欄位 — 三個技能用這份清單查能力名稱，每次多出全部能力的目的；「上次修改」用封存記錄倒查 — 要列出全部已封存的變更、沒有封存記錄的範圍沒有值、能力改名後舊歷史算不到；變更次數 — 宿主畫面的欄位沒有它，`@trace` 也只數得出現存需求的來源；匯入包帶各文件的時間 — 要改匯入包格式、提交的契約與每一個儲存的實作，而沒有 git 歷史的下載給不出有意義的時間；封存時把說明寫進 `.meta.yaml` — 已封存的項目沒有這一行，還是要回頭讀提案，變成兩條路徑；`list --archived --json --detail` — 兩個旗標現在互斥，一個欄位不值得多一個旗標；匯入時給「名字或信箱對應識別」的表 — 匯入之後才有帳號的人對不上，而且取代模式的比對會把改寫過的 metadata 報成有變動；設定建立者識別的管理動詞 — 「誰建立的」變成可以改的屬性，已封存的項目有三百多筆要逐一寫；用自由欄位記建立者 — 已封存的項目不能寫
**Open**: 欄位名稱與拆成幾個變更；Desktop 規格清單的「上次修改」要不要跟著改用 `@trace` 的日期

## Conclusion

**Decision**: 四項裡引擎做兩項半，拆成兩個變更：正式規格清單的詳細輸出（I1 加 I2 的「上次修改」）、已封存清單的說明那一行（I3）加一段給宿主的建立者對應說明（I4）；匯入包不帶文件的時間，引擎不提供回填建立者識別的動詞或匯入對應表。
- **cut 1 `spec-list-detail-fields`**: `list --specs --json --detail` 每一筆多回目的、需求數與最後一個改到它的變更（I1、I2；名稱提案時可改）
  - 解除 `--detail` 與 `--specs` 的互斥：verb-contract 的情境「--detail 與 --specs 並用被拒絕」改掉；不帶 `--detail` 的 `list --specs --json` 與人眼的 `list --specs` 逐位元不變
  - `purposeExcerpt`：正式規格 Purpose 段第一個非空行、不截斷；沒有 Purpose 段或段落是空的就不出現。封存流程留下的佔位文字照原樣輸出，引擎不另給「待補」的鍵
  - `requirementCount`：`### Requirement:` 標題的數量，一定出現，讀不到文件時是 0
  - `lastChange` 與 `lastChangeDate`（鍵名提案時可改）：取全文 `@trace` 裡 `updated` 最大的那一段，前者是它的 `source`，後者是 `updated` 的日期部分 YYYY-MM-DD；沒有任何 `@trace` 時兩個鍵都不出現。比較規則沿用 Desktop 詳情頁的 `traceSpan`（`packages/ui/src/specSummary.ts`）
  - 規則放進 speclink-core：Desktop 本機的 `purpose_excerpt` 與 `requirement_count`（`apps/desktop/core/src/query.rs`）改成呼叫 core 的函式；Desktop 自己的 `purposeTbd`、`traceCount` 與檔案時間的 `modifiedAt` 不動
  - 協定的 `SpecSummary` 加同名的選填欄位，`GET /specs` 的回應帶上它們；連到遠端的 CLI 執行 `list --specs --json --detail` 的輸出與本機相同，連到舊版 Server 時鍵不出現、指令不失敗；Desktop 遠端專案的規格卡片因此有目的與需求數
  - 例：`list --specs --json --detail` 的一筆 `{"id":"auth","lastChange":"add-sso","lastChangeDate":"2026-11-20","path":"specs/auth","purposeExcerpt":"登入與工作階段的行為契約。","requirementCount":7}`；同一份規格不帶 `--detail` 時仍是 `{"id":"auth","path":"specs/auth"}`
- **cut 2 `archived-list-why-excerpt`**: `list --archived --json` 每一筆多回 `whyExcerpt`，SDK 文件寫明沒有識別的項目怎麼歸人（I3、I4；相依 cut 1 只因為改同一批檔案；名稱提案時可改）
  - `whyExcerpt`：已封存變更的提案 Why 段第一個非空行，用既有的 `listing::why_excerpt`，和 `list --json --detail` 同一個算法；沒有提案或沒有 Why 段就不出現
  - 不加旗標；提案加進 `archived_json` 既有的批次預取，成為每一筆的第 5 份文件；實作時量一次加入前後的耗時並寫進設計
  - 協定的已封存清單項與 `GET /archived` 的回應帶上同一個欄位；Desktop 遠端專案的已封存卡片因此有描述列
  - SDK 文件（`docs/sdk-node.md` 與繁體中文版）加一段：`createdById` 只在建立時寫入、不回填；宿主要以人為單位歸類時，有 `createdById` 用它，沒有時從 `createdBy` 的「名字 <信箱>」取信箱和自己的使用者名冊比對，在讀取時做，不改寫文件；只有名字的進行中項目可以用宿主保留前綴的自由欄位記
  - 例：`list --archived --json` 的一筆多 `"whyExcerpt":"看板搜尋列缺席，跨卡找東西只能逐欄翻。"`；一筆匯入的已封存變更 `"createdBy":"Ann <ann@example.com>"`、沒有 `createdById`，宿主的名冊裡 ann@example.com 是使用者 u_1，這一筆就算在 u_1 的「我建立的」裡
- 來源文件四項的現況描述都屬實；不同的地方：`@trace` 已經把「上次是哪一個變更改的」記在規格內文裡（文件沒有提到）、已封存清單多讀提案是同一批預取而不是每筆一次讀取、Desktop 遠端專案的規格清單和宿主有同一個缺口
- 順序：先 cut 1 再 cut 2，不平行做（兩個都改 `lifecycle/listing.rs`、協定的 `query.rs`、verb-contract 與 `docs/verb-contract.md`）；cut 2 轉出時帶 `--last`
- 要改的正式規格（提案時確認）：verb-contract「清單的詳細輸出」、client-protocol 與 server-verb-api 的規格清單欄位、desktop-app 或 client-protocol 的桌面規格清單、user-documentation（cut 1）；verb-contract「已封存變更的清單」、client-protocol「已封存清單的呈現輔助欄位」、server-verb-api 的已封存清單、user-documentation 的 SDK 文件（cut 2）
- 來源文件「這一輪確認足夠的部分」不要求改動，沒有逐條再驗證
**Rationale**: 主軸和第十輪相同：只補引擎已經知道、動詞卻沒有說出來的事實，不新增要人維護的資料，也不讓事實變成可以事後改寫的屬性。目的、需求數與最後一個改到規格的變更都在規格內文裡，Desktop 本機已經在算，內嵌的宿主與 Desktop 遠端卻只拿得到名稱，所以缺口是出口不對等。「上次修改」選 `@trace` 而不是文件的寫入時間或封存記錄倒查，因為它跟著內文走：匯入、複製、改名之後都還在，而且不用多讀任何文件；代價是只刪除需求的變更不會被算到，使用者接受這個代價。已封存清單的說明在第十輪延後時的條件是「等總覽真的要用」，現在條件成立，而且代價只是同一批預取多一份文件。建立者的識別不回填，是因為對應關係屬於宿主的使用者名冊，而名冊會變：在讀取時對應，之後才有帳號的人也對得上，匯入的內容也維持和來源逐字相同。
**Rejected alternatives**:
- Purpose 整段合成一行 — 和 `whyExcerpt` 與 Desktop 的「第一個非空行」分歧，會有兩套摘要規則
- 不帶 `--detail` 就多回新欄位 — 三個技能用這份清單查能力名稱，每次都要多付全部能力的目的
- 「上次修改」用封存記錄倒查（`deltaCapabilities` 反查） — 要列出全部已封存的變更，沒有封存記錄的範圍沒有值，能力改名後舊名稱的歷史算不到
- 規格清單帶儲存的 `modifiedAt` — 匯入之後每一份都是同一個時間，正是這一項要解決的問題
- 變更次數 — 宿主畫面的欄位沒有它；`@trace` 只數得出現存需求的來源，完整的次數要倒查封存記錄
- 匯入包的文件帶各自的最後修改時間 — 要改匯入包的格式、提交的契約與每一個儲存的實作；沒有 git 歷史的下載給不出有意義的時間
- 封存時把說明那一行寫進 `.meta.yaml` — 已經封存的項目沒有這一行，還是要回頭讀提案，變成兩條路徑
- `list --archived --json --detail` — 兩個旗標現在互斥，一個欄位不值得多一個旗標
- 匯入時給「名字或信箱對應識別」的表 — 匯入之後才有帳號的人對不上；取代模式的比對會把改寫過的 metadata 報成有變動
- 設定建立者識別的管理動詞 — 第十輪否決回填的理由是舊項目沒有可靠的來源，宿主現在願意提供來源，但「誰建立的」會變成可以改的屬性，已封存的項目也要逐一寫入；讀取時對應不需要它
- 用自由欄位記全部舊項目的建立者 — 已封存的變更與討論不能寫自由欄位
**Deferred**:
- Desktop 規格清單的「上次修改」改用 `lastChangeDate` — 本機專案的檔案時間在 checkout 或複製後也會失真，但這一輪沒有人提，畫面的改動等使用者決定
- 進行中的變更與討論在匯入之後的 `modifiedAt` — 這次的資料沒有匯入的進行中變更，是照機制推出來的；和第十輪的延後理由相同
- 引擎輸出 `purposeTbd` 或 `traceCount` — 宿主沒有要；Desktop 自己算得出來
- `show <能力> --item-type spec --json` 加同一組摘要 — 清單已經給了，沒有畫面要單筆的摘要
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion embedded-host-needs-11
