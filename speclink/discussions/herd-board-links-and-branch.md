---
topic: 左欄的提交想重新設計；看板已經沒有 agent，左側 agent 打開的提案卻還是它，兩個對應不起來；右欄也要可以回到看板清單
slug: herd-board-links-and-branch
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: align-herd-board-with-agents, hand-herd-push-to-agent
---

# Discussion: 左欄的提交想重新設計；看板已經沒有 agent，左側 agent 打開的提案卻還是它，兩個對應不起來；右欄也要可以回到看板清單

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者用 Speclink Herd 時提出三件事：左欄專案標題列的「main ↑171」想重新設計；看板的變更卡沒有列出 agent，左欄與右欄卻顯示 `t2wk` 就是在那個變更上；右欄打開變更時沒有路回到看板清單。後兩件目標明確，直接提出假設；第一件沒有說要改成什麼，以假設帶出最可能的方向，再畫成可以點的示意圖（Claude Design 畫布 https://claude.ai/artifact/ERpaxkSou9CGktp2HjcNAm ）讓使用者對著畫面修正。
相關規格：`herd-app`（專案標題列顯示分支與還沒推送的數量、討論還有刀沒轉出時寫完提案的 agent 算在討論上）、`herd-board`（卡片寫出誰在做）、`herd-side-detail`（終端機旁邊顯示正在做的變更或討論、從看板清單打開一項、最下面寫出做完接什麼）、`herd-start-work`（下一步送給正在做的 agent、自動貼上工作的標籤）；進行中的變更：`declutter-herd-agent-header`（declutter-herd-agent-header: herd-side-detail, declutter-herd-agent-header: herd-terminal）。
Prior discussions: herd-promoted-discussion-card, herd-terminal-header-declutter, herd-agent-row-status, herd-board-beside-new-agent, herd-match-design, speclink-herd-steps-2-to-4, speclink-herd-app, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-26)

**Focus**: 三件事各自要改成什麼樣子
**Position**: 五點假設，使用者看過示意圖後修正了第一點與第四點，其餘三點沒有異議。
- 決策樹：左欄的提交數（要不要寫分支、按了做什麼、誰來推送）／看板與左欄的對應（寫完提案停下來的 agent 列不列、「開工」交給誰）／右欄回看板清單（按鈕放哪裡）／切成幾個變更
- 對應不起來的原因：看板用 `integrations/herdr/mods/speclink/model.js` 的 `changeAgents`，其中 `doneProposing` 排除標籤寫著這個變更、技能是 `speclink-propose` 而且停下來的 agent；左欄、右欄與通知照標籤。`open-herd-cards-in-detail` 只處理了討論還有刀沒轉出的情況；刀都轉出後 agent 算在變更上，看板卻仍然排除它。這個 agent 只有變更的標籤時，討論卡也不列它
- 假設一：提交數可以按，打開還沒推送的提交清單；停在主要分支時不寫分支名稱。依據：每個專案都寫 `main`；171 個是 11 天累積的，只能看不能按（`ProjectColumn.tsx` 的 `BranchLabel`）
- 假設二：看板的變更卡也列出寫完提案停下來的 agent，和左欄用同一套「算在誰身上」。這和 `herd-board`「卡片寫出誰在做」的「SHALL NOT 因為標籤列在卡片上」相反，要改規格
- 假設三：「開工」照舊開新的 agent，不交給寫提案的那一個；`panelRules.ts` 的 `aboutOf` 讓有標記的 agent 不算「旁邊閒著的」
- 假設四：有標記的 agent 旁邊，右欄也能回到看板清單，終端機與標籤都不動。`herd-board-beside-new-agent` 延後了這一項，現在可以做
- 假設五：分成兩個變更，都排在 `declutter-herd-agent-header` 之後
**Open**: 右欄回清單的按鈕怎麼放才不會有兩顆「看板」；推送由誰做；推送交給新的還是現有的 agent

### Round 2 — interview (2026-12-26)

**Focus**: 看過示意圖後的兩點修正：一排出現兩顆「看板」；推送要由 hc 交給 agent
**Position**: 右欄改用標題列上的切換圖示，不再有第二顆「‹ 看板」；推送交給 agent 做，app 自己不動 git。
- 右欄標題列的圖示多一顆「看板清單」，排在「查規格和手冊」左邊，和它是同一種切換（`LookupPanel.tsx` 的 `LookupButton`，`aria-pressed`）：按一下換成清單，再按一下回到原本那一項。清單與詳情上這一顆在同一個位置
- 從看板清單打開的一項也改用這一顆，拿掉現在左上角的「‹ 看板」（`SideDetail.tsx` 的 `data-side-back`）；一排永遠只有終端機卡的那一顆「‹ 看板」，它離開終端機、到完整的看板
- 名稱的位置比放「‹ 看板」時多約 40px
- 提交清單的按鈕是「交給 agent 推送」。這和 `restyle-herd-left-column` 的決定「標題列只顯示，不替使用者動 git」一致，也不必在 app 裡處理登入、推送被拒絕與合併
- 交出去之後，清單的按鈕換成「進入」正在推送的那一個 agent，不能再交一次；數量等真的推送出去才消失
- 推送被拒絕時，agent 停下來問使用者，左欄那一列照現有的規則變成橘色
**Ruled out**: 右欄左上角放「‹ 看板」— 和終端機卡那一顆同名、同排、去的地方不同，使用者看示意圖就指出來；右欄那一顆只留「‹」— 仍然是兩顆返回鈕，看不出差別；app 自己執行 `git push` — 使用者要交給 agent，登入與衝突也不必在 app 裡重做一套
**Open**: 推送交給新開的 agent 還是閒著的 agent

### Round 3 — interview (2026-12-26)

**Focus**: 終端機卡左上角的「‹ 看板」要不要改成回到專案
**Position**: 改成寫專案名稱，例如「‹ speclink」；按下後去的地方不變。
- 規格 `herd-terminal`「從終端機卡回到專案」已經寫明按下後和點左欄的專案相同（`App.tsx` 的 `openProject(selected.project, "changes")`），只有按鈕的字是看板、路線圖、手動驗收或 Agent（`TerminalCard.tsx` 的 `BACK_TO`）。寫專案名稱才和它做的事一致
- 到了那一頁有「變更」「已封存」「規格」「手冊」，不只有看板；仍然停在上次選的檢視，捲動位置不變
- 「看板」兩個字只剩右欄在用，不會再和左上角混淆
- 不管上次停在哪個檢視、專案有沒有看板，按鈕的字都相同；滑鼠提示照舊寫出會停在哪裡，例如「回到 speclink 的看板」
- 沿用現有的返回按鈕（`BackButton.tsx`，最寬 40%，放不下就截短）
- 要改 `herd-terminal`「從終端機卡回到專案」的表格與情境，以及 `herd-project-page`「沒有 Speclink 的專案可以先只開 agent」裡寫到的「按左上角的『Agent』」；和右欄的切換放在同一個變更
- 右欄仍然用切換圖示，不因為名稱不再相同就改回「‹ 看板」：右欄預設 420px，放文字按鈕會讓變更的名稱多截掉一段
**Ruled out**: 房子圖示 — 左欄有好幾個專案，看不出回到哪一個，也容易以為是整個 app 的首頁；另外做一個專案首頁 — 規格在本機的專案點名稱就是看板，多一頁只是多按一次
**Open**: 推送交給新開的 agent 還是閒著的 agent

### Round 4 — interview (2026-12-26)

**Focus**: 終端機卡左上角的按鈕要寫專案名稱，還是只放圖示
**Position**: 只放房子圖示，不寫字；取代第 3 輪的「‹ speclink」，由使用者決定。
- 第 3 輪排除房子圖示的理由是看不出回到哪一個專案；左欄已經標出現在選的那一列與它所屬的專案，滑鼠提示也寫出專案與會停在哪裡，例如「回到 speclink 的看板」，所以不必再寫一次
- 去的地方不變：和點左欄的專案相同，停在上次選的檢視
- 樣子和同一排右邊的圖示按鈕相同，圖示用 lucide 的 `House`；停用時（沒有連線）照舊用滑鼠提示說明原因，報讀名稱與滑鼠提示相同
- 終端機卡不再用 `BackButton.tsx`；整頁詳情與「查規格和手冊」的返回按鈕維持寫出上一頁的名稱
- 省下的寬度給名稱與正在做的事
**Ruled out**: 寫專案名稱「‹ speclink」— 使用者只要圖示，左欄已經有專案名稱
**Open**: 推送交給新開的 agent 還是閒著的 agent

### Round 5 — interview (2026-12-26)

**Focus**: 推送交給新開的 agent 還是閒著的 agent，並確認整份結論
**Position**: 每次都開新的 agent 來推送；使用者看過兩個變更的摘要後同意寫下結論。
- 交給閒著的 agent 時，它的標籤會換成推送，看不出原本在做哪個變更，對話裡也會混進不相干的事
- 代價是左欄多一列，推送完由使用者關掉
**Ruled out**: 交給閒著的 agent — 會蓋掉它原本標記的變更

## Conclusion

**Decision**: 看板的變更卡列出寫完提案的 agent，右欄用一顆切換圖示來回看板清單，終端機卡左上角改成房子圖示；還沒推送的提交可以按開來看，推送交給新開的 agent 做。分成兩個變更，都排在 `declutter-herd-agent-header` 之後。
- 示意圖：Claude Design 畫布 https://claude.ai/artifact/ERpaxkSou9CGktp2HjcNAm ，第一張可以點
- **cut 1 `align-herd-board-with-agents`**: 看板與左欄對得起來，在 agent、看板清單與專案之間來回
  - 看板的變更卡列出寫完提案停下來的 agent，和左欄用同一套「算在誰身上」（`herd-app`「討論還有刀沒轉出時寫完提案的 agent 算在討論上」）：討論還有刀沒轉出時算在討論上，否則算在它標記的變更上
  - 改 `herd-board`「卡片寫出誰在做」：拿掉「寫完提案停下來的 agent SHALL NOT 因為標籤列在卡片上」。只改 Speclink Herd（`panelRules.ts`），Herdr 面板共用的 `model.js` 的 `doneProposing` 不動
  - 「開工」照舊開新的 agent，不交給卡片上列出的寫提案的那一個
  - 右欄標題列多一顆「看板清單」的切換圖示，排在「查規格和手冊」左邊，樣子與行為和它相同（`aria-pressed`）；詳情與清單上在同一個位置。按下換成看板清單，再按一下回到原本那一項；終端機與標籤都不動
  - 從看板清單點 agent 自己標記的那一項，等於切回去；點別的項目照「從看板清單打開一項」。標籤換成另一個變更或討論時，右欄自動換成新的那一項
  - 從看板清單打開的一項拿掉左上角的「‹ 看板」，同樣用這顆切換圖示回去
  - 終端機卡左上角改成只有房子圖示，不寫字；按下後和點左欄的專案相同，停在上次選的檢視。滑鼠提示與報讀名稱寫出專案與會停在哪裡，例如「回到 speclink 的看板」；沒有連線時停用並說明原因
  - 要改的規格：`herd-board`、`herd-side-detail`、`herd-terminal`「從終端機卡回到專案」、`herd-project-page`「沒有 Speclink 的專案可以先只開 agent」裡提到「按左上角的『Agent』」的句子
- **cut 2 `hand-herd-push-to-agent`**: 按還沒推送的數量打開提交清單，並把推送交給 agent
  - 專案標題列停在主要分支時不寫分支名稱，只留「↑171」；在別的分支才寫分支名稱。主要分支以遠端的預設分支為準，讀不到時認 `main` 與 `master`
  - 按「↑171」打開清單：標題寫幾個提交還沒推送，下一行寫分支與最後推送的提交在多久以前；提交由新到舊，依日期分組，寫主旨與時間，先列最近幾個，其餘按「還有 N 個」展開
  - 清單上的「交給 agent 推送」每次都開一個新的 agent（和「開工」相同的預設 agent，經由 hc），以 `speclink-herd.task` 寫出「推送 main 的 171 個提交」；app 自己不執行 `git push`
  - 交給它的那句話寫明：遠端有這裡沒有的提交時先停下來問使用者，不要強制推送
  - 有 agent 正在推送時，按鈕換成「進入」那一個 agent，不能再交一次；數量等真的推送出去才消失
  - agent 停下來問使用者時，左欄那一列照現有的規則變成橘色
**Rationale**: 看板多出一條「寫完提案就不列」的例外，讓同一個 agent 在左欄、右欄與看板上說法不同；使用者要的是三處一致。右欄與終端機卡同一排，兩顆「看板」去的地方不同，所以一顆改成切換圖示、一顆改成房子。推送交給 agent 做，登入、衝突與合併不必在 app 裡重做一套，也維持 app 不替使用者動 git 的決定。
**Rejected alternatives**:
- 右欄左上角放「‹ 看板」 — 和終端機卡那一顆同名、同排、去的地方不同
- 右欄那一顆只留「‹」 — 仍然是兩顆返回鈕，看不出差別
- 終端機卡左上角寫專案名稱「‹ speclink」 — 使用者只要圖示，左欄已經有專案名稱
- 另外做一個專案首頁 — 點專案名稱就是看板，多一頁只是多按一次
- app 自己執行 `git push` — 登入、被拒絕與合併都要在 app 裡重做一套
- 推送交給閒著的 agent — 會蓋掉它原本標記的變更
- 把提交數收進「⌄」選單、不做清單 — 看不到是哪些提交，也沒有地方交給 agent
**Deferred**: none
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion herd-board-links-and-branch
