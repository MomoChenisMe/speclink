---
topic: 內嵌宿主第十三輪的三項需求（討論代號 embedded-host-needs-13）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-13.md，接在討論 embedded-host-needs-12 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。
slug: embedded-host-needs-13
status: promoted
created: 2026-12-01
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: design-open-questions-count
---

# Discussion: 內嵌宿主第十三輪的三項需求（討論代號 embedded-host-needs-13）。來源文件：~/Documents/GitHub/speclink-embedded-host-needs-13.md，接在討論 embedded-host-needs-12 之後；請把文件裡的每一項當成待檢驗的主張，對照程式碼確認。

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

內嵌引擎的宿主做了「提案的人看得到工程師端的回饋」之後，提出第十三輪的三項需求：J10 設計文件的待決問題沒有結構化的資料、J11 讀不到文件的修改記錄、J12 分不出規格差異被建立的人以外的人改過。三項都有繞法，不擋使用。輸入是一份文件，所以沒有 grill 階段：把文件的每一項主張對照程式碼分類，只有真正要決定的事才問使用者。相關的正式規格：store-port-contract、workflow-schemas、verb-contract、host-kit、client-protocol、desktop-app、change-analysis；目前沒有進行中的變更。
Prior discussions: embedded-host-needs, embedded-host-needs-6, embedded-host-needs-10, embedded-host-needs-11, embedded-host-needs-12, feature-provenance-skill, 桌面即時刷新與封存瀏覽
Source doc: ~/Documents/GitHub/speclink-embedded-host-needs-13.md

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-01)

**Focus**: 文件三項主張的分類，以及 J11（讀文件的修改記錄）要不要重開「歷史由宿主保存」
**Position**: 來源文件「J10」「J11」「J12」三段的現況描述全部屬實；J11 定案為不做：不加讀歷史的動詞、不改儲存契約。
- J11 不做的理由和本機模式相同：本機的歷史靠 git，speclink 自己不存任何一版；規格離開 repo 之後，儲存契約只補上 git 的兩件事（一次提交改多份文件、兩個人不互相覆蓋），歷史刻意留給宿主
- J11 屬實：`commandNames` 是 62 個，沒有讀歷史的名稱（實際執行 Node 套件確認）；契約只有列出、讀取、提交（`crates/store/speclink-store-port/src/lib.rs` 的 `StorePort`）；提交帶 `actor` 與 `command`（`types.rs` 的 `Commit`），引擎不讀回；`show` 與 `list` 只有變更層級的 `modifiedAt`
- J11 和正式規格衝突：store-port-contract 寫明契約 SHALL NOT 包含「讀回事件、歷史查詢」的操作
- J11 的現成做法已在 SDK 文件：`docs/sdk-node.md` 的「Record the last write in your `commit` function」；提交已經帶齊宿主存每一版需要的東西（鍵、內容、`actor`、`command`、`at`）
- J11 文件請確認的事：SQLite、Postgres 兩個範例儲存每份文件只留一列，事件表沒有 `actor` 與 `command`；Desktop 只有討論輪次的時間軸，沒有文件歷史的畫面；speclink 沒有任何技能或畫面要讀歷史
- J10 屬實：`design.template.md` 只有 Context、Goals / Non-Goals、Decisions、Implementation Contract、Risks / Trade-offs；只有 `spec-driven/fork.schema.yaml` 第 173 行與 `no-spec-change/fork.schema.yaml` 第 55 行提到 Open Questions；「結構標記維持英文」的規則只加在 specs（`workspace/instructions.rs`）；`show` 與 `list --detail` 沒有問題的欄位
- J10 文件請確認的事：Open Questions 只是提示，引擎沒有程式讀它；archive 與 analyze 都不看；Desktop 的 `packages/ui/src/docModel.ts` 認得這個標題，照一般段落顯示，不計數
- J10 文件沒寫到：本 repo 302 份已封存的設計有 170 份有這一段，標題全部是英文；141 份用一句話寫「無」（寫法很多種），9 份寫成清單項目「- 無。」，只數清單項目會把這 9 份算成 1 題；設計文件是選填的，沒有設計的變更沒有地方寫問題
- J12 屬實：`show` 與 `list --detail` 對規格差異只有檔名（`deltaSpecs`、`deltaCapabilities`）；`createdById` 只在變更層級（`lifecycle/listing.rs`）
- 「其他觀察」屬實：提案時與 ingest 時寫規格差異都經 `speclink new artifact`，命令都是 `new-artifact`
**Ruled out**: J11 加讀歷史的動詞與選填的儲存函式 — 討論 embedded-host-needs 已定「歷史保存由宿主負責」，這次沒有新的理由，而且契約、合格測試與三個範例都要跟著改；J11 本機模式用 git 的記錄供應 — 討論 feature-provenance-skill 已否決引擎呼叫 `git log`；引擎自己在 metadata 記每一版 — 討論「桌面即時刷新與封存瀏覽」已否決（兩份真相、無上限成長）
**Open**: J12 規格差異「被建立的人以外的人改過」要不要由引擎提供；J10 範本加 Open Questions、標題不翻譯的規則、`show` 與 `list --detail` 的問題數（含「無」的判定方式）

### Round 2 — interview (2026-12-01)

**Focus**: J12（規格差異被建立的人以外的人改過）要不要由引擎提供
**Position**: J12 定案為不放進引擎，由宿主用自己的每版記錄計算。
- 道理和 J11 相同：「被誰改過」是從歷史算出來的答案；本機模式要知道同一件事，也是對規格差異的檔案執行 `git log` 或 `git blame`，引擎不提供
- 這套規則是宿主的產品規則：建立的人再寫一次就消失、重新匯入重新起算、同名重建重新起算、沒有 `createdById` 不標示；來源文件「J12」的「請確認」自己也列出基準可以改用接手的時間
- 引擎省不了宿主的記錄：宿主要顯示前後的逐行差異，必須有舊版的內容，引擎最多只能給雜湊或布林值
- 來源文件問「J12 如果做了，J11 是不是還需要」：兩項都不做，宿主現有的每版記錄同時回答兩項
**Ruled out**: 引擎在 `.meta.yaml` 記「建立的人最後寫的那一版」的雜湊，由 `show` 與 `list --detail` 回布林值 — 每次寫規格差異都要多寫一筆 metadata，連線協定、Desktop 的型別與匯入都要跟著改，而宿主仍然要自己存舊版的內容才能顯示差異；讀取與列出的回傳值多帶「最後寫的人」 — 要改儲存契約與每一個儲存的實作
**Open**: J10 範本加 Open Questions、標題不翻譯的規則、`show` 與 `list --detail` 的問題數（含「無」的判定方式）

### Round 3 — interview (2026-12-01)

**Focus**: J10（設計文件的待決問題）要做成什麼形狀，以及「無」怎麼判定
**Position**: J10 定案為要做，收成一個變更：範本加一段、說明加「二級標題不翻譯」、`show` 與 `list --detail` 回問題數。
- 範本：兩種內建的產出流程共用同一份設計範本（`workspace/schema.rs` 的 `A_DESIGN_TMPL`），結尾加 `## Open Questions` 與一行註解：一題一個清單項目；沒有問題時寫一句話，不寫清單項目
- 說明：設計與提案的說明各加一句「範本的二級標題照原樣寫，內文才用專案的語言」；提案一起加，因為引擎本來就靠 `## Why` 讀提案（`lifecycle/listing.rs` 的 `why_excerpt`），同樣沒有明文保證
- 問題數：新的鍵 `openQuestions`，位置和既有的 `completedTasks`、`totalTasks` 相同；找設計文件第一個 `## Open Questions` 段落，只數最上層的清單項目，巢狀的子項目、程式碼區塊與註解裡的內容不算；沒有設計文件或沒有這一段時鍵不出現
- 只回數量：`show --json` 的 `design` 鍵已經有設計全文，問題的文字從那裡取；數量的價值在大綱，宿主不必再讀每個變更的設計全文
- 「無」用結構判定：一句話不是清單項目，所以是 0；這和來源文件「J10」的「宿主現在的替代做法」相同
- 使用者接受的代價：寫成「- 無。」會算成 1 題（本 repo 的歷史裡有 9 份這樣寫），由範本的註解引導，引擎不保證
**Ruled out**: 引擎用字表排除各語言的「無」 — 字表要跟著語言長大，而結構判定已經涵蓋一句話的寫法；回每個問題的文字 — `show --json` 已經有設計全文；引擎認得各語言翻譯過的標題 — 本 repo 170 份有這一段的設計標題全部是英文，明寫規則比維護翻譯表簡單；用固定的英文字 `None` 當「沒有問題」的標記 — 繁體中文的專案會寫「無」，結構判定不需要這個標記
**Open**: 無

## Conclusion

**Decision**: 三項需求只做 J10，收成一個變更；J11 與 J12 不做，由宿主用自己的每版記錄處理。
- **cut 1 `design-open-questions-count`**: 設計範本加 Open Questions 段落，說明加「二級標題不翻譯」，`show` 與 `list --detail` 回還沒決定的問題數（J10；名稱與鍵名提案時可改）
  - 範本：兩種內建的產出流程共用的設計範本，結尾加 `## Open Questions` 與一行註解：一題一個清單項目；沒有問題時寫一句話，不寫清單項目
  - 說明：spec-driven 與 no-spec-change 的設計說明、提案說明各加一句：範本與說明列出的二級標題照原樣用英文寫，標題底下的內文才用專案的語言；寫在兩份內建 schema 的說明文字裡，`schema fork` 的輸出跟著變
  - 提案一起加的原因：引擎本來就靠 `## Why` 產生 `whyExcerpt` 與清單的摘要，同樣沒有明文保證
  - 新的鍵 `openQuestions`（整數）：出現在 `show <變更> --json` 與 `list --json --detail`，位置和既有的 `completedTasks`、`totalTasks` 相同；`show` 用名稱讀到已封存的變更時照同一規則
  - 判定規則：找設計文件第一個標題是 `## Open Questions` 的段落，數最上層的清單項目（`- `、`* ` 與編號清單）；巢狀的子項目、程式碼區塊與 HTML 註解裡的內容不算
  - 沒有設計文件，或設計文件沒有這一段時，`openQuestions` 這個鍵不出現，不用 null；有這一段而沒有清單項目時是 0
  - 只回數量，不回問題的文字：`show --json` 的 `design` 鍵已經有設計全文
  - 連到遠端的 CLI 輸出與本機相同；連到舊版 Server 時鍵不出現、指令不失敗
  - 既有的設計文件不回改；已知的代價：寫成「- 無。」的段落會算成 1 題，由範本的註解引導，引擎不排除
  - SDK 文件（`docs/sdk-node.md` 與繁體中文版）在「Record the last write in your `commit` function」那一段補一句：要回答「誰在什麼時候改了哪份文件、改了什麼」時，在同一個 `commit` 函式存每一版的內容、`actor`、`command` 與時間；引擎不提供歷史，也不提供「規格差異被誰改過」
  - 例：add-demo 的設計有 `## Open Questions`，底下是「- 匯出要不要分頁？」「- 權限跟誰走？」兩個清單項目，`list --json --detail` 的那一筆多 `"openQuestions":2`；這一段只寫「無。」時是 `"openQuestions":0`；沒有設計文件的 add-other 沒有這個鍵
- J11（讀文件的修改記錄）不做：不加讀歷史的動詞，不改儲存契約；正式規格 store-port-contract「契約 SHALL NOT 包含歷史查詢的操作」維持不變
- J11 的理由和本機模式相同：本機的歷史靠 git，speclink 自己不存任何一版；宿主在 `commit` 存每一版就是正式的做法，它依賴的鍵的形狀、`actor` 的形狀與 `command` 的穩定名稱都在契約之內
- J12（規格差異被建立的人以外的人改過）不放進引擎：由宿主用自己的每版記錄計算；基準用建立的人、`scope-import` 與同名重建重新起算，都是宿主的產品規則
- 來源文件三項的現況描述全部屬實；文件沒寫到的地方：本 repo 170 份有 Open Questions 的設計標題全部是英文、141 份用一句話寫「無」、9 份寫成清單項目「- 無。」，以及設計文件是選填的，沒有設計的變更沒有地方寫問題
- 文件請確認的事：Open Questions 只是提示，引擎沒有程式讀它；archive 與 analyze 都不看；Desktop 認得這個標題，照一般段落顯示，不計數；Desktop 沒有文件歷史的畫面
**Rationale**: 判斷的界線是「這件事在本機模式由誰回答」。問題數是文件內容的摘要，和任務數、提案的第一句說明同一類，引擎本來就在算這一類的東西，所以 J10 放進引擎，而且用結構（清單項目）判定就不需要各語言的字表。修改記錄與「被誰改過」在本機由 git 回答，speclink 從來不存任何一版；儲存契約當初只從 git 拿了「一次提交改多份文件」與「兩個人不互相覆蓋」兩件事，歷史刻意留給宿主，這次沒有出現新的使用端或新的理由去推翻它。宿主要顯示前後差異本來就必須自己存舊版，引擎多給一個雜湊或布林值省不了這份記錄。
**Rejected alternatives**:
- J11 加讀歷史的動詞與選填的儲存函式 — 討論 embedded-host-needs 已定「歷史保存由宿主負責」，這次沒有新的理由；契約、合格測試與三個範例都要跟著改，而 speclink 沒有任何技能或畫面要讀歷史
- J11 本機模式用 git 的記錄供應 — 討論 feature-provenance-skill 已否決引擎呼叫 `git log`
- 引擎自己在 metadata 記每一版 — 討論「桌面即時刷新與封存瀏覽」已否決：兩份真相、無上限成長
- J12 引擎在 `.meta.yaml` 記「建立的人最後寫的那一版」的雜湊並回布林值 — 每次寫規格差異都要多寫一筆 metadata，連線協定、Desktop 的型別與匯入都要跟著改，宿主仍然要自己存舊版才能顯示差異
- J12 讀取與列出的回傳值多帶「最後寫的人」 — 要改儲存契約與每一個儲存的實作
- J10 引擎用字表排除各語言的「無」 — 字表要跟著語言長大，結構判定已經涵蓋一句話的寫法
- J10 回每個問題的文字 — `show --json` 已經有設計全文
- J10 引擎認得各語言翻譯過的標題 — 明寫「標題不翻譯」比維護翻譯表簡單
- J10 用固定的英文字 `None` 當「沒有問題」的標記 — 繁體中文的專案會寫「無」，結構判定不需要這個標記
**Deferred**:
- analyze 或 archive 在還有待決問題時提醒 — 來源文件沒有要求，目前沒有人因為漏看問題而出事
- Desktop 在卡片或詳情頁顯示問題數 — 沒有畫面要它；鍵有了之後要加不用再改引擎
- 沒有設計文件的變更在哪裡寫問題 — 設計是選填的；這次的宿主流程都有設計文件，沒有實際的例子
- 提交的 `command` 分不出提案階段與實作階段（都是 `new-artifact`） — 來源文件「其他觀察」自己寫明不當成需求
**Capture to**: proposal | design | spec
**Next**: /speclink-propose --from-discussion embedded-host-needs-13
