---
topic: 思考目前的介面設計有沒有什麼可以優化 UI/UX 的部分；另外還有什麼 hc 功能可以整合到介面
slug: herd-ui-and-hc-features
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: give-herd-row-names-full-line, move-herd-next-step-to-terminal-header, add-herd-your-turn-list
---

# Discussion: 思考目前的介面設計有沒有什麼可以優化 UI/UX 的部分；另外還有什麼 hc 功能可以整合到介面

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者看完 `herd-board-links-and-branch` 的結論後，接著問 Speclink Herd 的介面還有哪裡可以改善、hc 還有什麼功能可以放進介面。對照使用者先前附的截圖、Herd 的規格與 hc 0.1.23 的介面說明整理出六項，畫成「現在／改後」與可以點的畫面，放在同一張 Claude Design 畫布 https://claude.ai/artifact/ERpaxkSou9CGktp2HjcNAm （標題以「新」開頭的那幾張），讓使用者對著畫面修正。
相關規格：`herd-app`（每一列顯示編號、狀態與正在做的事、收起一列底下的終端機、收起來時寫出有幾個與誰要處理、連接線畫出是誰開的、跳到下一個在等使用者的 agent）、`herd-side-detail`（最下面寫出做完接什麼、任務頁標出正在做的那一項、一欄的排法）、`herd-terminal`（中斷 agent）、`herd-notifications`（Dock 圖示寫出幾個在等）、`herd-agent-lifecycle`（重新打開剛關掉的 agent）；進行中的變更：`declutter-herd-agent-header`（declutter-herd-agent-header: herd-side-detail, declutter-herd-agent-header: herd-terminal）。
Prior discussions: herd-board-links-and-branch, herd-terminal-header-declutter, herd-match-design, speclink-herd-steps-2-to-4, herd-agent-row-status, speclink-herd-app

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-26)

**Focus**: 介面與 hc 還有哪些值得做
**Position**: 六項，建議先做前三項；使用者看過畫布後對其中四項給了意見（見下一輪）。
- 決策樹：誰在等我（清單收哪些、什麼時候消失）／終端機的中文字距／左欄的名稱被截短（編號放哪裡、小箭頭放哪裡、要不要拖寬）／右欄的任務頁太擠／右欄最下面那一列重複／重開機後接回 agent
- 一「輪到你」清單：agent 用文字問問題時狀態仍是 `done`，左欄只有一個圓點。hc 的 `status.msg`（最後那句話）與 `status_ms`（停了多久）都有，`rows.rs` 只在沒有技能標籤時用 `msg`，沒有用 `status_ms`
- 二 終端機的中文字：字級 14 的中文字寬 14px，兩格是 17px，每個字空約 3px（`session.ts` 的 `FONT_SIZE` 與 `space`）
- 三 左欄的名稱：寬度固定 268（`ColumnFrame.tsx`），編號、小箭頭與圓點和名稱同一行，同系列的變更截短後看不出差別
- 四 右欄的任務頁：「正在做」的標籤和任務文字同一行（`TaskList.tsx`），進度寫了三次，四個數字格占一整排
- 五 右欄最下面：停下來時「做完接：合併」旁邊就是「合併」，編號與狀態和終端機卡上方重複（`WorkBar.tsx`）
- 六 重開機後接回：hc 的 `keep` 要程式自己回報接續指令，Claude Code 與 Codex 的執行檔裡沒找到這種回報；Speclink Herd 開的 agent 有 `speclink-herd.session` 標籤，可以用「重新打開」的做法接回。要先實測重開機後 hc 還留不留著那些記錄
**Ruled out**: 列出失敗的指令 — agent 先寫測試時會故意失敗，多半是雜訊；做完自動接下一步 — 和「全部做到封存」重疊；hc 範本、在另一台電腦上開 agent、單一 agent 的通知 — `speclink-herd-steps-2-to-4` 已確認不做
**Open**: 清單要收哪些、看過就消失還是留到回覆；小箭頭放哪裡；下一步的按鈕放哪裡；第六項的實測

### Round 2 — interview (2026-12-26)

**Focus**: 使用者看過六項的畫面後的四點意見
**Position**: 左欄不加寬，小箭頭移到圖示正下方；右欄拿掉最下面那一列，下一步放到終端機卡上方；中文字距維持現狀；「輪到你」收所有要使用者動手的 agent。
- 左欄：編號與圓點移到第二行，名稱獨占第一行，寬度維持 268、不做拖曳。小箭頭放在第二行、圖示的正下方，那裡本來是空的，也正好是連接線的起點，不占名稱與進度的寬度；收起來時照舊換成「收起 5 個 · 1 個在等你」那一行。一般終端機只有一行，底下有東西時小箭頭留在編號與圓點之間
- 下一步的按鈕：放到終端機卡上方「中斷」的位置。`declutter-herd-agent-header` 之後「中斷」只在工作中出現，停下來時換成下一步，兩顆不會同時出現，右邊的按鈕不移動。右欄拿掉最下面那一列，整欄都給內容
- 不能按時停用，原因寫在滑鼠提示與按鈕旁（放得下時）。「做完接什麼」改寫在「實作 · 工作中」的滑鼠提示
- 從看板清單打開別的變更時，最下面那一列保留：那時要寫出工作會送給誰
- 任務頁：「正在做」的標籤移到任務文字下面一行；四個數字格在右欄改成標題旁的一句「3 組，手動 1 項」
- 中文字距：使用者說「維持，不改」，解讀為維持現在的樣子、這一項不做
- 「輪到你」收：在等允許、回答或登入的；出錯的；停下來而有下一步可按的；停下來而剩手動任務的；停下來在問問題或回報結果的。清單上直接有那一顆下一步，和卡片上的是同一顆
- 不收：剛開、還沒交代事情的；統籌者底下做完或停下來的，由統籌者接手。統籌者底下在等允許、回答、登入或出錯的照樣收
- 留到 agent 又開始工作，或使用者按打勾拿掉；只是看過不會消失
- ⌘J 與 Dock 的數字改用同一份清單，三處的數字一致
**Ruled out**: 左欄拖曳加寬 — 使用者不要；小箭頭留在名稱那一行 — 名稱又會被截短；小箭頭放在圖示左邊 — 內層的列那裡是連接線；右欄最下面只留一顆按鈕 — 一顆按鈕占一整列；看過就從清單消失 — 看過卻忘了回答的會不見
**Open**: 第六項要先實測；切成幾個變更

### Round 3 — interview (2026-12-26)

**Focus**: 改好的畫面與三條先定的規則可不可以，以及怎麼分成變更
**Position**: 使用者看過改後的畫面，同意寫結論；分成三個變更，第六項這次不排。
- 使用者沒有改動先定的三條規則：看過不會從清單消失；統籌者底下做完的不列；⌘J 與 Dock 的數字改用同一份清單
- 不能按的原因只寫在滑鼠提示與報讀名稱，不寫在按鈕旁：終端機卡窄的時候放不下（取代 Round 2 的「與按鈕旁」）
- 清單收的狀態對照 `rows.rs`：`blocked`、`error`、`done`。`idle` 不收：剛開的（`turn` 是 0）與使用者自己中斷的都是 `idle`
- 打勾的記法照「看過」（`link.rs` 的 `mark_seen`）：在終端機貼一個標籤，值是目前的 `turn`；agent 又開始工作後 `turn` 會變，舊的記號自然失效，app 重開也還在
**Ruled out**: 原因寫在按鈕旁 — 終端機卡窄時會擠成兩行
**Open**: none

## Conclusion

**Decision**: 左欄的名稱獨占一行、小箭頭移到圖示正下方；下一步的按鈕搬到終端機卡上方，右欄拿掉最下面那一列；左欄最上面多一列「輪到你」，收所有要使用者動手的 agent。分成三個變更，都排在 `declutter-herd-agent-header` 之後。
- 示意圖：Claude Design 畫布 https://claude.ai/artifact/ERpaxkSou9CGktp2HjcNAm ，標題以「新」開頭的那幾張；「新 1、3、4、5 合在一起的樣子」可以點
- **cut 1 `give-herd-row-names-full-line`**: 左欄的名稱獨占第一行，寬度維持 268
  - agent 的編號與狀態圓點移到第二行的右邊；滑鼠移上去出現的關閉按鈕與「關閉？」跟著圓點移到第二行
  - 小箭頭放在第二行、圖示的正下方；有小箭頭時，連到下層的直線從小箭頭下方開始
  - 一般終端機仍然只有一行；底下有東西時，小箭頭留在編號與圓點之間
  - 收起來時照舊換成「收起 5 個 · 1 個在等你」那一行；收起、展開與鍵盤焦點的規則不變
  - 第二行太窄時先截短正在做的事、圖示與進度；編號、圓點與狀態文字完整顯示
  - 不做拖曳調寬
  - 要改的規格：`herd-app`「每一列顯示編號、狀態與正在做的事」「收起一列底下的終端機」「連接線畫出是誰開的」
- **cut 2 `move-herd-next-step-to-terminal-header`**: 下一步搬到終端機卡上方，右欄整欄都給內容
  - 下一步放在「中斷」的那一格：工作中是「中斷」，停下來換成卡片上的那一顆下一步，兩顆不會同時出現，右邊的按鈕不移動
  - 只剩手動任務時，這一格是「手動驗收」，按下切到專案的手動驗收
  - 不能按時停用，原因寫在滑鼠提示與報讀名稱；沒有下一步、一般終端機與看不到變更時，這一格是空的
  - 「做完接什麼」改寫在「實作 · 工作中」的滑鼠提示，判斷的規則不變；代測手動任務的 agent 照舊不寫
  - 右欄是 agent 自己標記的那一項時，拿掉最下面那一列；從看板清單打開別的項目時保留，寫出誰在做與下一步
  - 任務頁：「t2wf 正在做」移到任務文字下面一行；四個數字格在右欄改成標題旁的一句「3 組，手動 1 項」，標題旁不再重複進度。品質頁的數字格、放大後的整頁與 Speclink Desktop 不變
  - 和 `align-herd-board-with-agents` 都會改 `herd-side-detail`「從看板清單打開一項」，排在它之後
  - 要改的規格：`herd-terminal`「中斷 agent」「終端機卡上方顯示身分與在做的變更」、`herd-side-detail`「最下面寫出做完接什麼」「從看板清單打開一項」「一欄的排法」「任務頁標出正在做的那一項」
- **cut 3 `add-herd-your-turn-list`**: 左欄最上面的「輪到你」清單
  - 那一列寫出有幾個；沒有時寫「沒有」。按下打開清單，每一項寫名稱、專案、停了多久（hc 的 `status_ms`）、最後那句話（hc 的 `status.msg`）與狀態；agent 沒有留下話時只寫狀態
  - 收 `blocked`（允許、回答、登入）、`error` 與 `done`；`done` 的狀態寫成「已就緒」、「剩 2 項要你親自試」或「做完了」
  - 不收 `idle`：剛開的，以及使用者自己中斷的
  - 統籌者底下的每一層，`done` 不收，由統籌者接手；`blocked` 與 `error` 照樣收。統籌者自己照一般的規則
  - 順序：在等的與出錯的在前，再來是停下來的；各自停得最久的在最前面
  - 點一項進入那個 agent；有下一步的直接有那一顆按鈕，和終端機卡上方的是同一顆
  - 只是看過不會消失。agent 又開始工作、結束，或使用者按打勾才拿掉；按清單上的下一步也算處理好，不管工作交給哪一個 agent
  - 打勾只有 `done` 與 `error` 有，在等使用者的沒有。記在那個終端機的標籤，值是目前的 `turn`，app 重開後還在
  - ⌘J 依清單的順序，從目前選到的下一個開始，到底後從頭；清單是空的時說明沒有 agent 在等
  - Dock 的數字改成清單的數量；flockbell 正在執行時照舊不顯示
  - 最後那句話只在 app 裡顯示，系統通知照舊不寫 agent 說的話
  - 排在 cut 2 之後：清單上的下一步和終端機卡上方的共用
  - 要改的規格：`herd-app`「跳到下一個在等使用者的 agent」、`herd-notifications`「Dock 圖示寫出幾個在等」，並新增「輪到你」的需求
**Rationale**: 三件事的取捨相同：不加寬、不多占一整排，把已有的空位用起來。圖示正下方本來是空的，放小箭頭不占名稱的寬度；「中斷」只在工作中出現，停下來時那一格剛好給下一步，右欄就不必為一顆按鈕留一整列。「輪到你」寧可多按一次打勾，也不讓看過卻忘了回答的 agent 不見。
**Rejected alternatives**:
- 左欄拖曳加寬 — 使用者不要加寬
- 小箭頭留在名稱那一行 — 名稱又會被截短
- 小箭頭放在圖示左邊 — 內層的列那裡是連接線
- 右欄最下面只留一顆按鈕 — 一顆按鈕占一整列，看起來單調
- 不能按的原因寫在按鈕旁 — 終端機卡窄時會擠成兩行
- 看過就從清單消失 — 看過卻忘了回答的會不見
- 清單只收在等使用者的 — 使用者要所有等他操作的都納入
- 調整終端機中文字的寬度 — 使用者要維持現在的樣子
- 列出失敗的指令 — agent 先寫測試時會故意失敗，多半是雜訊
- 做完自動接下一步 — 和「全部做到封存」重疊
**Deferred**:
- 重開機後接回原本的 agent — 要先實測重開機後 hc 還留不留著那些終端機的記錄；Claude Code 與 Codex 裡沒找到 hc 的 `keep` 要的接續回報，可能要沿用「重新打開」的做法
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion herd-ui-and-hc-features
