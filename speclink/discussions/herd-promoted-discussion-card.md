---
topic: Speclink Herd 看板：討論還有刀沒轉出時，agent 被標成已提案的變更，點討論卡也直接跳到 agent，而不是打開討論頁
slug: herd-promoted-discussion-card
status: promoted
created: 2026-12-26
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: open-herd-cards-in-detail
---

# Discussion: Speclink Herd 看板：討論還有刀沒轉出時，agent 被標成已提案的變更，點討論卡也直接跳到 agent，而不是打開討論頁

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者在 Speclink Herd 的看板看到兩件事：一場保留在途、還有刀沒轉出的討論，寫完提案停下來的 agent 在左欄顯示成其中一個已提案的變更；點這張討論卡直接進入那個 agent 的終端機，看不到討論頁。目標明確，沒有先追問需求，直接列出看法。
查證的現況：agent 同時有 `speclink.discussion` 與 `speclink.change` 兩個標籤（從討論寫提案時一起貼上，每寫一個變更就換成那一個），名稱、進度與右欄都以變更為準；看板的規則則把寫完提案停下來的 agent 從變更卡排除、留在討論卡。
相關規格：`herd-board`（卡片寫出誰在做、點卡片進入 agent）、`herd-detail-pages`（從看板與路線圖打開整頁詳情）、`herd-roadmap`、`herd-search`、`herd-manual-checks`、`herd-app`（名稱優先取變更或討論、第二行用圖示與進度寫出做到哪裡）、`herd-side-detail`、`herdr-work-labels`。進行中的變更都沒有改這些規格。
Prior discussions: speclink-herd-steps-2-to-4, herd-board-beside-new-agent, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-26)

**Focus**: 點看板的卡片應該到哪裡：正在做的 agent，還是詳情
**Position**: 點看板的卡片一律打開詳情，和 Speclink Desktop 相同；點卡片下方的 agent 那一列才進入它的終端機。
- 使用者推翻了原本的看法（只有「有結論而且 agent 停下來」的討論卡才打開詳情、變更卡不動），改成變更卡與討論卡都一樣，不看有沒有 agent、agent 在做什麼
- 和現有規格衝突，要改：`herd-board`「點卡片進入 agent」、`herd-detail-pages`「從看板與路線圖打開整頁詳情」；這兩條來自討論 speclink-herd-steps-2-to-4 的「點有 agent 的卡片進入它的終端機」
- 依據一：Speclink Herd 終端機旁邊的看板清單已經是這樣（`herd-side-detail`「從看板清單打開一項」：點卡片開詳情，點 agent 進入終端機），現在同一張卡片在兩個地方的點法相反
- 依據二：進入 agent 的路不會少。卡片上每個 agent 已經是自己的按鈕（`apps/herd/src/components/CardAgent.tsx` 的 `AgentLine`），整頁詳情也有每個 agent 的按鈕（`apps/herd/src/views/DetailPage.tsx` 的 `AgentButton`）
- 落點：`apps/herd/src/views/BoardView.tsx` 的 `enter`、`openChange`、`openDiscussion`；路線圖的列與手動驗收的變更名稱用同一份，搜尋是 `apps/herd/src/App.tsx` 的 `openFound`
- 卡片「⋯」裡的「看整頁詳情」變成多餘，看板頁的說明文字也要改寫
- 其餘看法使用者沒有提出異議：討論還有刀沒轉出時，寫完提案停下來的 agent 在左欄、終端機卡上方與右欄算在討論上；正在寫時照舊顯示它在寫的變更；全部轉出後照舊顯示變更；Herdr 的面板不改
**Ruled out**: 依 agent 的狀態決定開詳情或進終端機 — 同一個動作有兩種結果，使用者要先看卡片上有沒有 agent、在不在忙才猜得到會到哪裡；在卡片上另加「進入」按鈕 — agent 那一列本身已經是按鈕，右邊也已經有三個小按鈕
**Open**: 路線圖的列、手動驗收的變更名稱與搜尋的結果，要不要一起改成打開詳情

### Round 2 — interview (2026-12-26)

**Focus**: 路線圖、手動驗收與搜尋，要不要跟看板一起改成打開詳情
**Position**: 一起改：不論從哪裡點變更或討論的名稱，都打開詳情；要進終端機就點 agent。
- 三個地方的正式規格現在都寫「和點看板的卡片相同」或同樣的規則（`herd-roadmap`、`herd-manual-checks`、`herd-search`），只改看板會讓同一個變更從不同地方點到不同畫面
- 進終端機都還有路：路線圖的列與手動驗收的變更標題有 agent 的按鈕（`apps/herd/src/components/AgentChip.tsx`），搜尋把 agent 列成自己的一類
- agent 算在討論上的判斷，查證後要注意：列的名稱由後端只看標籤決定（`apps/herd/core/src/rows.rs` 的 `name`），那裡不知道討論還有沒有刀沒轉出；系統通知的標題也用這個名稱（`apps/herd/src-tauri/src/alerts.rs`），而 `herd-notifications` 要求通知和左欄同名
**Ruled out**: 只改看板 — 同一個變更從不同地方點會到不同畫面
**Open**: 沒有

## Conclusion

**Decision**: Speclink Herd 裡點變更或討論一律打開詳情，點 agent 才進入終端機；討論還有刀沒轉出時，寫完提案停下來的 agent 算在那場討論上；全部放在一個變更。
- **cut 1 `open-herd-cards-in-detail`**: 點卡片開詳情，與寫完提案的 agent 算在誰身上
  - 看板的變更卡與討論卡，點卡片 SHALL 打開整頁詳情，不看有沒有 agent、agent 在做什麼，和 Speclink Desktop 相同
  - 點卡片下方 agent 的那一列進入它的終端機，和現在相同；不另外加「進入」按鈕。整頁詳情裡每個 agent 的按鈕照舊
  - 路線圖的列與討論的名稱、手動驗收的變更名稱、搜尋結果裡的變更與討論，都改成打開詳情；路線圖與手動驗收上 agent 的按鈕，以及搜尋結果的 agent，照舊進入終端機
  - 終端機右邊的看板清單已經是這個點法，不動
  - 拿掉卡片「⋯」裡的「看整頁詳情」；「變更」頁標題下的說明文字改成新的點法
  - agent 同時標記了變更與討論、在寫提案的技能上停下來（閒著或做完），而且那場討論還有刀沒轉出時，SHALL 算在討論上：左欄與終端機卡上方的名稱是討論，左欄第二行是討論的圖示與第幾輪，右欄顯示討論，系統通知的名稱也相同
  - 正在寫提案或在等使用者時，照舊顯示它在寫的那個變更；討論的刀全部轉出後，照舊顯示變更，方便接著按「開工」
  - 例子：`export-plan` 規劃三刀，`t20b` 寫完前兩刀 `add-export-queue`、`add-export-page` 後停下來，左欄寫 `export-plan`；使用者按「寫提案」寫第三刀時換成第三刀的變更；寫完停下來，沒有刀剩下，名稱留在第三刀的變更
  - 算在誰身上的判斷只有一份，名稱、進度、右欄與通知都用它
  - 不改標籤怎麼貼（`herdr-work-labels`），也不改 Herdr 的面板與它的規則檔
  - 要改的規格：`herd-board`（點卡片進入 agent）、`herd-detail-pages`（從看板與路線圖打開整頁詳情）、`herd-roadmap`、`herd-manual-checks`、`herd-search`、`herd-app`（名稱優先取變更或討論、第二行用圖示與進度寫出做到哪裡）、`herd-side-detail`（終端機旁邊顯示正在做的變更或討論）
**Rationale**: 同一個動作只有一種結果，比省下一次點擊重要：依有沒有 agent 決定去哪裡時，使用者要先看卡片才猜得到。代價是 agent 在等回答時要點準它那一列；那一列會變成橘色，左欄與通知也進得去。算在討論上則和看板現有的規則一致：寫完提案停下來的 agent 本來就只列在討論卡，不列在變更卡。
**Rejected alternatives**:
- 依 agent 的狀態決定開詳情或進終端機 — 同一張卡片有兩種結果，使用者難以預期
- 只改討論卡，或只改看板 — 同一個變更或討論從不同地方點會到不同畫面
- 在卡片上另加「進入」按鈕 — agent 那一列本身就是按鈕，右邊已經有三個小按鈕
- 寫提案的整段期間都顯示討論的名稱 — 正在寫時看不出寫到哪一個變更
**Deferred**:
- 「算在誰身上」放在後端還是前端判斷 — 寫設計時再定：列的名稱與通知由後端決定，但是討論剩下的刀目前只有前端每個專案的看板資料拿得到
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion herd-promoted-discussion-card
