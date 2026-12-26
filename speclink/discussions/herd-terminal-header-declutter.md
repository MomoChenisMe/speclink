---
topic: Speclink Herd 終端機卡與右欄最上面一排：資訊稍微有點擁擠，有一些資訊也有點重複，可以怎麼改善
slug: herd-terminal-header-declutter
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: declutter-herd-agent-header
---

# Discussion: Speclink Herd 終端機卡與右欄最上面一排：資訊稍微有點擁擠，有一些資訊也有點重複，可以怎麼改善

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者在 Speclink Herd 的截圖上圈出終端機卡標題列與右欄標題列這一整排，覺得擁擠、有些資訊重複。截圖裡 `t2wf` 正在實作 `engine-remote-store`，右欄開著。範圍已由截圖圈出，不需要先問清楚需求，直接列出假設。

相關的規格與變更：規格 `herd-terminal`、`herd-side-detail`、`herd-app`；掃描時進行中的 `open-herd-cards-in-detail: herd-app`、`open-herd-cards-in-detail: herd-side-detail`，在第一輪回覆前已經封存（26221f65），沒有改到終端機卡的標題列。

Prior discussions: herd-match-design, herd-agent-row-status, speclink-herd-steps-2-to-4, herd-promoted-discussion-card, herd-board-beside-new-agent, speclink-herd-app

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-26)

**Focus**: 終端機卡與右欄的標題列哪些資訊重複，各自該留什麼
**Position**: 中間只講 agent，右邊只講變更或討論；使用者看過五項假設，全部同意，包括右欄開著時中間不寫名稱。
- 決策樹：名稱寫在哪裡 → 換標記的選單放哪裡 → 正在做的事與狀態怎麼排 → 編號、複製與「中斷」→ 範圍到哪裡
- 現況：變更名稱在這一排出現三次。`TerminalCard.tsx` 的 `RowTitle` 與 `WorkMenu` 各寫一次，`SideDetail.tsx` 的 `Pane` 標題再寫一次；`WorkMenu` 最寬 192px，和名稱互搶位置，兩個都被截短
- 現況：`stepText` 與 `RowState` 說的都是 agent 的狀況，中間隔著中斷、打開資料夾、收起右欄三顆按鈕；`CopyButton` 有兩顆，圖示相同，一顆是編號、一顆是名稱
- （1）和現有規格衝突：`herd-terminal`「終端機卡上方和左欄寫同一個名稱」。名稱改成只寫一次，右欄正在寫它時中間不寫
- （2）換標記的選單併進名稱。`speclink-herd-steps-2-to-4` 的結論原本就是「終端機卡上方的變更名稱變成選單」，`add-herd-board` 做成獨立的一顆
- （3）正在做的事與狀態寫在一起。`herd-agent-row-status` 決定左欄只用圖示與圓點、終端機卡上方寫出文字，這個理由仍然成立，所以文字留著，只換位置
- （4）編號本身就是複製的按鈕；「中斷」只在工作中出現
- （5）只改這一排。`WorkBar.tsx` 的編號與狀態、任務頁的進度也重複，但任務頁的內容和 Speclink Desktop 共用
- 重新打開先前的決定：`herd-match-design` 決定終端機卡的標題列維持原樣，當時是在比對設計稿要不要照改；之後左邊加了返回鈕、右欄成為預設打開，同一排的重複才明顯，那個理由不適用這次
**Ruled out**: 兩邊都留名稱、只拿掉標籤選單 — 同一排仍寫兩次，使用者同意中間不寫；右欄不寫名稱、把文件清單併進標題列 — 右欄約 420px，文件清單加三顆按鈕放不下，看板清單與從清單打開的一項也還是需要標題

## Conclusion

**Decision**: 終端機卡的標題列只講 agent，右欄的標題列只講變更或討論，同一個名稱在這一排只寫一次；全部放在一個變更。
- **cut 1 `declutter-herd-agent-header`**: 重排終端機卡與右欄的標題列，拿掉重複的名稱、標籤選單與複製圖示
  - 名稱只寫一次：右欄的標題正在寫 agent 標記的變更或討論時，終端機卡上方不寫名稱；其他時候照舊寫，和左欄同一個名稱
  - 右欄這些情況不算正在寫：收起來、視窗太窄放不下、在「查規格和手冊」、是看板清單或從清單打開的一項、這個終端機沒有右欄
  - 換標記的選單併進名稱：名稱後面有小箭頭，按名稱打開選單。名稱寫在哪一邊，選單就在哪一邊；獨立的標籤按鈕拿掉
  - 選單的內容、勾選方式與只改標籤的規則不變。沒有選單的情況也不變：一般終端機、專案沒有 Speclink、離開專案資料夾的 agent，這時名稱是一般文字，沒有小箭頭
  - 從看板清單打開的一項，右欄標題沒有這個選單：它不是這個 agent 標記的
  - 還沒有標記的 agent，中間照舊寫它的名稱，按名稱一樣能選變更
  - 正在做的事與狀態寫在一起，緊接在編號後面：「實作 · 工作中」，狀態保留圓點或轉圈與顏色；放不下時先截短正在做的事，狀態一直完整。沒有狀態的終端機只寫正在做的事
  - 編號用和左欄相同的小標籤，本身就是複製的按鈕：按下後複製編號，短暫顯示已複製；旁邊的複製圖示拿掉
  - 右欄標題的複製名稱留著，是這一排唯一的複製圖示
  - 「中斷」只在 agent 工作中時出現；按下後還在等結果，或沒有連線時停用。它消失時，還在上面的焦點移到終端機
  - 最右邊依序是「中斷」、打開資料夾、打開或收起右欄、關閉；「中斷」出現或消失時，右邊的按鈕不移動
  - 返回鈕、圖示、工作資料夾的顯示規則、右欄的階段標籤與右邊三顆按鈕都不變
  - 範例：`t18k` 標記 `bulk-export`、正在實作、右欄開著 → 中間是「‹ 看板」、圖示、`t18k`、「實作 · 工作中」，右欄標題是 `bulk-export` 與小箭頭；收起右欄 → 中間在 `t18k` 前面多出 `bulk-export` 與小箭頭；打開「查規格和手冊」→ 中間也寫 `bulk-export`
  - 要改的規格：`herd-terminal`（終端機卡上方顯示身分與在做的變更、終端機卡上方和左欄寫同一個名稱、中斷 agent、複製編號、從終端機卡換掉標記的變更）、`herd-side-detail`（終端機旁邊顯示正在做的變更或討論）、`herd-app`（主區顯示選到的 agent 畫面、正在做的事優先取 Speclink 的標籤、討論還有刀沒轉出時寫完提案的 agent 算在討論上）
  - 只動 `apps/herd`，不動 `packages/ui` 與 Speclink Desktop
**Rationale**: 兩個標題列緊鄰，右欄放得下全名，左欄選取的那一列也看得到名稱，所以中間再寫一次只會擠掉其他資訊；代價是打開或收起右欄時，名稱會換邊。把 agent 和變更的資訊分到兩邊，也讓「提案中」（變更的階段）和「實作」（agent 在做的事）不再像互相矛盾。
**Rejected alternatives**:
- 兩邊都留名稱，只拿掉標籤選單 — 同一排仍然寫兩次
- 右欄不寫名稱，把文件清單併進標題列 — 約 420px 放不下，看板清單與從清單打開的一項也還是需要標題
- 「中斷」一直留著，不能按時變灰 — 大部分時間都不能按，卻一直占位置
**Deferred**:
- 右欄最下面那一列也寫了編號與狀態，和終端機卡上方重複 — 這次只改使用者圈出的那一排
- 任務頁的分頁、標題與數字磚重複寫進度 — 內容和 Speclink Desktop 共用，要連 Desktop 一起談
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion herd-terminal-header-declutter
