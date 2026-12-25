---
topic: 目前還有一個問題，就是我開一個新的agent頁面後，實際上看不到看板的當前內容
slug: herd-board-beside-new-agent
status: promoted
created: 2026-12-25
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: add-herd-side-board
---

# Discussion: 目前還有一個問題，就是我開一個新的agent頁面後，實際上看不到看板的當前內容

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者在 Speclink Herd 按「＋」開一個新的 agent 後，主區整個換成它的終端機，旁邊沒有任何看板的內容。需求有可驗證的目標，沒有先磨需求。

原因是既有的規定：`herd-side-detail`「終端機旁邊顯示正在做的變更或討論」寫明沒有標記的 agent 用整個寬度，連打開右欄的按鈕也沒有（`apps/herd/src/App.tsx` 的 `beside` 由 `workOf` 決定，沒有標記時是 null）。

相關的規格與變更：`herd-side-detail`、`herd-board`、`herd-start-work`、`herd-skill-picker`、`herd-agent-lifecycle`；進行中的變更 align-herd-agent-view: herd-side-detail, restyle-herd-project-view: herd-start-work, restyle-herd-skill-picker: herd-skill-picker。範例專案用 acme-web。
Prior discussions: speclink-herd-steps-2-to-4, speclink-herd-app, herdr-speclink-panel, herd-match-design

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-25)

**Focus**: 新開的 agent 旁邊要不要有看板，長什麼樣
**Position**: 要有。新開的 agent 預設打開右欄，顯示這個專案的看板，排成一欄，內容與按鈕照 Herdr 的 Speclink 面板。
- 決策樹：要不要顯示 → 長什麼樣（精簡清單或帶按鈕的卡片）→ 按鈕按了交給誰 → 點一項之後 → 哪些終端機有 → 和 align-herd-agent-view 的順序
- 重開 speclink-herd-steps-2-to-4 否決過的「沒在做變更的 agent 也顯示右欄」。當時的理由是沒有內容可以放；看板就是內容，理由不再成立。這和 `herd-side-detail`「終端機旁邊顯示正在做的變更或討論」抵觸，改規格（in-flight change align-herd-agent-view will change: 視窗太窄時收起右欄, 討論的右欄, 品質關卡合成一頁, 拖分隔線調整右欄的寬度）
- 使用者用截圖指定的樣子（`integrations/herdr/mods/speclink/main.js` 的 `body`、`card`、`changeRow`、`discussionRow`）：由上到下是提案中、進行中、已就緒、討論、已轉出，每一張可以收合並寫出數量；變更有波次、名稱、章、worktree、n/m、進度條、正在做的 agent、建議的下一步與「⋯」；討論有題目
- 面板頂端的專案名稱、「路線圖」與「技能」不在使用者框起來的範圍
- 使用者沒有反對的：點一項在右欄打開內容、終端機不動；agent 標記之後右欄換成那一項；另開一個變更，排在 align-herd-agent-view 之後
**Ruled out**: 四欄看板縮小放進右欄 — 右欄約 420px，放不下；每項一行、沒有按鈕的精簡清單 — 使用者要的是 Herdr 面板那樣，看得到進度條、agent 與下一步
**Open**: 按鈕按了交給旁邊這個新的 agent，還是照看板一律開新的；一般終端機旁邊要不要也有

### Round 2 — interview (2026-12-25)

**Focus**: 在新的 agent 旁邊按「開工」或下一步，交給旁邊這個 agent，還是照看板一律開新的
**Position**: 沒有人在做的項目，旁邊的 agent 閒著時交給它；使用者確認。
- 已經有 agent 在做的，照舊交給正在做的那個；旁邊的在忙、在等回答、出錯，或沒有 Speclink 技能時，照舊開新的
- 重開 speclink-herd-steps-2-to-4 的「不送給不相干的 agent」與 `herd-start-work`「下一步送給正在做的 agent」「從卡片開工」。當時的理由是 app 不知道哪一個閒著的才是對的；這裡使用者正看著它，按鈕也寫出會交給誰，理由不成立。規則只在這個右欄改，看板、路線圖與技能跳窗不變
- 做得到：`apps/herd/src/panelRules.ts` 的 `workRules` 用 `focus: { tab: null, terminal: null }` 關掉面板的「目前分頁」，而 `contextFor`、`orderOne` 已經能算出「交給指定的這一個」；`apps/herd/core/src/work.rs` 的 `send_work` 送出後會貼標籤，右欄因此自己換成那一項
- 送出不會蓋掉打到一半的字：`hc send` 會等使用者的草稿打完；狀態不是閒著時不送
- 一般終端機維持整個寬度：第一輪提過，使用者沒有反對，兩次都只說「新的 agent」
**Ruled out**: 照看板一律開新的 agent — 使用者剛開的那一個會空著；旁邊的在忙時停用按鈕 — 看板上同一項還是能開新的，兩邊不一致
**Open**: none

## Conclusion

**Decision**: 新開的 agent 還沒有標記在做什麼時，右欄預設打開，顯示這個專案的看板；排成一欄，內容與按鈕照 Herdr 的 Speclink 面板，按下去的工作交給旁邊這個 agent。
- 什麼時候有：終端機裡是 agent、沒有標記變更或討論，而且專案的規格在本機。標記之後右欄換成那一項，標記清掉後回到看板。一般終端機、沒有 Speclink 的專案與規格在團隊伺服器上的專案，維持整個寬度
- 使用者自己收起右欄時照舊一直收著，直到再打開；視窗放不下時照舊收起，這時按打開右欄的按鈕會到完整的看板
- 由上到下是提案中、進行中、已就緒、討論、已轉出。每一組寫出數量，可以收合，收合的狀態重開 app 後仍在；「已轉出」預設收起、沒有項目時不出現，其他四組預設打開、沒有項目時寫 0。超過 5 項時收成「還有 N 個…」
- 變更的一項有：波次、名稱、審查與驗證的章、worktree、n/m、進度條、正在做它的 agent（編號與狀態，點了進入它）、建議的下一步與「⋯」；在等別的變更時變淡並寫出在等誰。討論的一項有名稱、題目、agent、下一步與「⋯」
- 名稱旁邊有兩顆小圖示：放進旁邊這個 agent 的輸入框、不送出；複製名稱。不能放時的規則和右欄的「交給 agent」相同
- 按鈕用 Speclink Herd 看板上的中文名稱（開工、合併、品質關卡），元件用 `@speclink/ui` 與看板現有的那一套，不照搬 Herdr 面板的外觀
- 標題列寫「看板」，有「查規格和手冊」、放大成完整看板與收起；面板頂端的「路線圖」與「技能」不放
- 點一項在右欄打開它的內容，終端機不動；左上角回到清單，捲動位置不變。在內容裡可以選文字交給旁邊的 agent，最下面的下一步用同一套規則
- 開工、下一步與「⋯」裡的技能交給誰：
  - 已經有 agent 在做這一項：照看板的規則，交給正在做的那個
  - 沒有人在做，旁邊的 agent 閒著：交給它。送出後貼上標籤，右欄換成那一項
  - 沒有人在做，旁邊的在工作、在等使用者、出錯，或沒有 Speclink 技能：照看板的規則開新的 agent
  - 旁邊的 agent 已經算在別的變更上（資料夾在它的 worktree 裡，或最後碰過它），或是代測手動任務的：不交給它
  - 剛開好、還看不出狀態時，按鈕停用並寫出它正在啟動；3 秒後仍看不出來就照看板的規則
  - 按鈕旁邊寫出「交給 t21c」或開新的
- 有開 worktree 流程的專案，按「開工」照舊先問用 worktree 還是主資料夾，選了之後交給旁邊這個 agent
- 例：`acme-web` 沒有人在做 `add-export-queue`，使用者按「＋」開了 `t21c`，在右欄按 `add-export-queue` 的「開工」並選「用 worktree」；沒有多開 agent，`t21c` 開始實作，右欄換成 `add-export-queue` 的任務
- 看板、路線圖、整頁詳情與技能跳窗的規則都不變；「全部開工」與「討論」的「＋」只留在看板
- 新增的一塊是右欄的看板清單，資料用看板現有的讀取與自動更新；「旁邊這個 agent」是 `workRules` 的一個可省略的輸入，不給就和現在一樣，沒有新的後端命令。拿掉它，新的 agent 旁邊就回到沒有內容
- **cut 1 `add-herd-side-board`**: 新的 agent 旁邊顯示看板，並且可以直接把工作交給它
  - 開工排在 `align-herd-agent-view` 之後（右欄的外框、寬度與拖曳），也排在 `restyle-herd-project-view` 之後（按鈕與 agent 那一列的新樣子，也改到「下一步送給正在做的 agent」同一條需求）
  - 改到的規格：`herd-side-detail`「終端機旁邊顯示正在做的變更或討論」、`herd-start-work`「從卡片開工」「下一步送給正在做的 agent」
**Rationale**: 使用者開新的 agent 是為了接下來的工作，這時最需要的是「有哪些工作、做到哪裡」，而以前的規定剛好在這一刻把看板拿掉。面板的排法使用者每天在用，放得進 420px，按鈕也讓新的 agent 一按就有事做。把工作交給旁邊的 agent 看似違反「不送給不相干的 agent」，但那條規則防的是 app 猜錯對象；這裡對象是使用者自己開的、正看著的，按鈕也寫明了。
**Rejected alternatives**:
- 四欄看板縮小放進右欄 — 右欄約 420px，放不下
- 每項一行、沒有按鈕的精簡清單 — 看不到進度條與下一步，新的 agent 旁邊只能看不能用
- 只靠「‹ 看板」返回鈕切換 — 看板和終端機不能同時看
- 照看板一律開新的 agent — 剛開的那一個會空著
- 旁邊的 agent 在忙時停用按鈕 — 同一項在看板上還能開新的，兩邊不一致
- 併進 `align-herd-agent-view` — 它已經有 13 項任務，再加會太大
**Deferred**:
- 有標記的 agent 旁邊也能切回看板 — 使用者只提新的 agent；已經有「‹ 看板」可以回去
- 一般終端機旁邊也顯示看板 — 使用者只提新的 agent
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion herd-board-beside-new-agent
