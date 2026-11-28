---
topic: 結論裡的一刀在提案時拆成不同名稱的變更之後，一直被列為還沒轉出
slug: cut-rename-stays-unpromoted
status: promoted
created: 2026-11-28
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: discuss-set-cut
---

# Discussion: 結論裡的一刀在提案時拆成不同名稱的變更之後，一直被列為還沒轉出

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者回報（speclink CLI 0.20.0、engine v1.61.0）：討論結論的一刀在提案時被拆成幾個變更，名稱和結論粗體寫的不同。這些變更都在 `promoted_to` 裡，但是 `plan --json` 的 `unpromotedCuts`、server 的 `GET /discussions/{slug}` 的 `cuts[].unpromoted` 和 Desktop 刀卡一直把那一刀列為尚未轉出。目前唯一的修法是重新下結論並改粗體裡的名稱，副作用是這份討論轉出、還在進行中的每一個變更都被標上待重新反映，之後要逐一 `discuss seal`。
需求已經明確（現象、原因、要決定的四件事都寫明），沒有先問問題，直接列假設；開始前在暫存專案重現了現象與副作用。
相關規格：change-plan（plan 列出討論結論中尚未轉出的刀）、discussion-docs（討論重新結論標記已反映變更待重新反映、seal 清除變更的 restale 旗標）、propose-skill（從討論轉出最後一刀時帶 --last）、discuss-skill。相關變更：archived-list-why-excerpt（已完成、尚未封存，它改 client-protocol、server-verb-api、verb-contract、user-documentation，這次的動詞也會改到這幾份）。
Prior discussions: discussion-stage-and-unpromoted-cuts, discussion-backlog-spinoff, hold-countdown-auto-close, multi-cut-discussion-hold, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-11-28)

**Focus**: 一刀實際轉出成哪些變更要記在哪裡，以及入口、conclude 的標記規則、技能、舊記錄補救、分幾個變更這五個下游決定
**Position**: 來源維持結論粗體裡的名稱，新增一個只改一刀粗體名稱的動詞，其餘四個決定都跟著它定；使用者確認六條假設全部成立。
- 決策樹：根節點「這一刀實際轉出成哪些變更，記在哪裡」分成 A 結論粗體（現在的唯一來源）與 B 另一份記錄；選 A 之後才有入口形式、conclude 規則、技能、舊記錄、分刀這五個節點
- 事實（已重現）：`crates/engine/speclink-core/src/lifecycle/discuss/cuts.rs` 的 `Cut::unpromoted` 只列出粗體裡不在 `promoted_to` 的名稱；結論寫 `cut 2 two-a`、`cut 3 name-a`，實際建立 two-x、two-y、b、c、d 之後 `plan --json` 仍列出 cut 2 與 cut 3
- 事實（已重現）：`lifecycle/discuss.rs` 的 `conclude` 每次都執行 `stamp_restale`，不比對結論內容；只改粗體名稱重新下結論，6 個進行中的變更全部被標上 `restaleFrom`，已封存的變更不被標
- 事實：本機 `discuss show --json` 只有 `content` 與 `info`，`cuts` 只在 server 的 `GET /discussions/{slug}` 與 Desktop；回報裡這一處與程式不符
- 事實：`change-plan` 規格的情境「一刀多個變更時只列還沒轉出的」已經允許粗體寫多個名稱，但 propose 與 discuss 兩個技能都沒有說
- 假設 1（來源不變）：`plan`、server 討論詳情、Desktop 刀卡共用同一份解析結果，不加「變更屬於哪一刀」的記錄
- 假設 2（新動詞，名稱暫定 `speclink discuss cut-changes <slug> "<cut>" <change>...`）：只改寫那一行粗體裡的變更名稱；背景、各輪、結論其他文字不變；不寫任何變更的 metadata，所以不標待重新反映；不動 hold；不要求名稱已在 `promoted_to`，可以先宣告完整名單再逐一建立；找不到那一刀、刀編號重複、記錄已封存時拒絕
- 假設 3：`conclude` 的標記規則不改，也不加不標記的旗標
- 假設 4：propose 技能建立變更前比對名稱與各刀粗體，分三種情況（在粗體裡照舊；取代或拆開某一刀時先執行新動詞寫完整名單再建立、最後一個帶 `--last`；不屬於任何一刀時照常建立並在收尾摘要寫明）；discuss 技能的結論範本補一句粗體可以寫多個名稱
- 假設 5：舊記錄用同一個動詞補救，不加修復專用動詞，`plan` 與看板不加新提示
- 假設 6：一個變更做完（引擎、CLI、remote 路由、內嵌宿主命令、兩個技能、使用文件）；先封存 archived-list-why-excerpt 再提案
**Ruled out**: B 另一份記錄（frontmatter 對照表或變更 metadata 記所屬的刀）— 三條轉出路徑都要加旗標、協定要加欄位、Desktop 刀卡要顯示兩組名稱，兩份資料還可能互相矛盾；在 `new change`／`promote`／`seal` 加 `--cut` — 加名稱容易，取代舊名稱還要第二個旗標，三條路徑都要改；`conclude` 加不標記的旗標或只改名稱時自動不標 — 決定真的變了時 agent 也可能帶上旗標，進行中的變更會靜靜過期，而且 discussion-backlog-spinoff 否決過選擇性標記；`plan` 列出「不在任何粗體裡的已轉出名稱」當提示 — 引擎分不出一刀被拆開和多出來的變更，discussion-stage-and-unpromoted-cuts 已決定不推算，還要改 plan 的契約、remote 與 Desktop；動詞與技能分兩刀 — 技能依賴動詞，分開會有一段時間技能教了不存在的指令
**Open**: 動詞的最終名稱與刀編號的比對方式（提案時定）

## Conclusion

**Decision**: 刀有沒有轉出仍然只看結論粗體裡的名稱；新增一個只改一刀粗體名稱的動詞，propose 技能在名稱對不上時帶著做完對應，一個變更做完。
- 判斷規則不變：粗體裡不在 `promoted_to` 的名稱就是尚未轉出；不加「變更屬於哪一刀」的另一份記錄，`plan`、server 討論詳情、Desktop 刀卡照舊共用同一份解析結果，協定的欄位不變
- 新動詞（名稱暫定 `speclink discuss cut-changes <slug> "<cut>" <change>...`）把指定那一刀粗體裡的變更名稱換成給定的完整名單
  - 只改寫那一刀列點首行的粗體：拿掉粗體裡原有的變更名稱（不含空白的反引號片段），在粗體尾端依序寫入新名單；刀編號、範圍句、粗體之後的文字、含空白的反引號片段都不動
  - 名稱原本寫在粗體之後的刀（粗體內沒有名稱）也適用：執行後名稱進粗體，這一刀開始能判定
  - 背景、各輪、結論的其他文字逐位元不變；不寫任何變更的 metadata，所以不標待重新反映；不動 `hold`、`status`、`promoted_to`
  - 不要求名稱已在 `promoted_to`：可以先宣告完整名單再逐一建立，建立到一半時 `plan` 列出還沒建立的那幾個
  - 找不到那一刀、同一份結論有兩把同編號的刀、記錄已封存、沒有結論、名單為空時拒絕並零寫入
  - 本機 CLI、remote 路由、內嵌宿主的引擎命令三條路徑行為一致
- `conclude` 的標記規則不改，不加不標記的旗標；只是刀的名稱對不上時改用新動詞，不重新下結論
- propose 技能在以 `--from-discussion` 建立變更之前，先比對變更名稱與結論各刀粗體裡的名稱
  - 名稱在某一刀的粗體裡：照現在的做法
  - 名稱取代或拆開某一刀：先執行新動詞寫入那一刀的完整名單，再建立變更，拆出的最後一個才帶 `--last`
  - 名稱不屬於任何一刀：照常建立，收尾摘要寫明這是結論以外的變更、不算任何一刀
  - 結論沒有分刀時不做比對
- discuss 技能的結論範本補一句：一刀預計拆成幾個變更時，粗體可以寫多個名稱
- 舊記錄用同一個動詞補救；不加修復專用的動詞，`plan` 與看板不加新提示；使用文件說明這個動詞與補救方式
- 範圍：一個變更（建議名稱 discuss-cut-changes），含引擎、CLI、remote 路由、內嵌宿主命令、propose 與 discuss 兩個技能、使用文件；會動到 discussion-docs、propose-skill、discuss-skill，以及動詞清單與路由相關的 client-protocol、server-verb-api、verb-contract、user-documentation；先封存 archived-list-why-excerpt 再提案
- 例：討論 talk-a 的結論第三刀粗體寫 name-a，`promoted_to` 為 b。執行 `speclink discuss cut-changes talk-a "cut 3" b c d` 之後，那一行的粗體變成 cut 3 加上 b、c、d 三個名稱；`plan --json` 列出 cut 3、`unpromoted` 為 c 與 d；再建立 c 與 d 之後 `unpromotedCuts` 不再有 talk-a；整個過程沒有任何變更多出 `restaleFrom`
**Rationale**: 粗體名稱是計畫的標籤，不是決定的內容，所以改它不應該讓進行中的變更變成待重新反映。把來源留在粗體，三個讀取端和協定都不用改，Desktop 刀卡直接顯示真實的變更；一個只能改名稱的動詞不會被用來略過真的需要重新對照的情況，也不用重送整份結論或顧慮 hold。
**Rejected alternatives**:
- 另一份記錄（frontmatter 對照表，或在變更的 metadata 記所屬的刀） — 三條轉出路徑都要加旗標、協定要加欄位、Desktop 刀卡要顯示兩組名稱，兩份資料還可能互相矛盾
- 在 `new change`／`discuss promote`／`discuss seal` 加 `--cut` — 加名稱容易，取代舊名稱還要第二個旗標，三條路徑都要改
- `conclude` 加不標記的旗標，或只改名稱時自動不標 — 決定真的變了時 agent 也可能帶上旗標，進行中的變更會靜靜過期；discussion-backlog-spinoff 否決過選擇性標記
- `plan` 列出不在任何粗體裡的已轉出名稱當提示 — 引擎分不出一刀被拆開和多出來的變更，discussion-stage-and-unpromoted-cuts 已決定不推算，還要改 plan 的契約、remote 與 Desktop
- 修復專用的動詞 — 補救就是把那一刀的名稱改對，和日常用的是同一個動作
- 動詞與技能分兩個變更 — 技能依賴動詞，分開會有一段時間技能教了不存在的指令
- 只改技能、教 agent 重新下結論後逐一 seal — 就是現在的做法，進行中的變更在 worktree 時 seal 還寫不到 worktree 的副本
**Deferred**:
- 動詞的最終名稱 — 提案時對照既有動詞的命名決定，暫定 cut-changes
- 刀編號的比對方式（是否區分大小寫、空白怎麼正規化） — 屬於實作細節，設計時依解析器現有的刀編號規則決定
- 這個動詞要不要發事件、事件名稱 — 設計時對照其他討論動詞的做法決定
**Capture to**: proposal | design | spec
**Next**: /speclink-propose --from-discussion cut-rename-stays-unpromoted
