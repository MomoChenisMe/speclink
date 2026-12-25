---
topic: 把「用 /goal 統籌多個 agent，把所有變更做到封存並提交」的指令做成一個技能，可行嗎
slug: agent-coordinator-skill
status: promoted
created: 2026-12-25
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: add-herdr-lead-skill, add-herd-lead-button
---

# Discussion: 把「用 /goal 統籌多個 agent，把所有變更做到封存並提交」的指令做成一個技能，可行嗎

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者反覆用同一份 /goal 指令，叫一個 agent 當統籌者：用 hc 替每個變更開一個 agent，依序走實作、手動測試、品質關卡、封存、提交，直到全部變更做完，並轉出討論剩下的刀。使用者想把這份指令做成技能，問是否可行。需求已有明確目標與步驟，不需要先問清楚需求。

依據是三次真實的統籌（本 repo 兩次、另一個專案一次），指令只差「負責哪些」與「做的順序」。其中一次已完整做完：16 個變更、約 14 小時 47 分，時間主要花在排隊用主資料夾。

正式規格沒有「統籌」這個能力；相鄰的是 herd-agent-guide（Speclink Herd 寫進 agent 個人規則檔的段落）、herd-app、herd-skill-picker、worktree-merge-skill、quality-skill、change-plan。進行中的變更改到其中的：restyle-herd-settings-and-dialogs: herd-agent-guide, herd-app；restyle-herd-sidebar: herd-app；add-herd-terminal-tree: herd-app；restyle-herd-skill-picker: herd-skill-picker。
Prior discussions: herdr-speclink-panel, speclink-herd-app, speclink-herd-steps-2-to-4

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-25)

**Focus**: 這份統籌指令能不能做成技能，內容與規則怎麼定
**Position**: 可行，另做一個新技能（暫名 herdr-speclink-lead），使用者確認五點假設都對。
- 決策樹：A 內容與規則（本回合）；B 誰能用、由誰安裝、什麼時候裝；C 分幾步做、要不要開變更
- 新技能與 integrations/herdr/skills/herdr-speclink/SKILL.md 分開：後者只開分頁，明文規定不替那些分頁回答問題，和統籌相反
- 固定規則寫進技能；個別變更的注意事項由統籌 agent 每次現寫（三次統籌都是一份共同規則加每個變更一小段）
- 啟動用 /goal 加一句話，例如 `/goal 用 herdr-speclink-lead 把 <討論或變更> 做到全部封存並提交`。技能不能自己打開 /goal；技能 frontmatter 的 Stop hook 要到離開對話才移除，做完後仍會繼續檢查，/goal 達成後自動清除、接回對話時會恢復（code.claude.com/docs/en/goal、hooks）
- 每個變更只停兩次等統籌決定：實作提交後等合併、兩站都沒有必修後等封存。合併、[M] 實測、品質關卡一口氣做完，「必修與建議全部修到好，需要時用 ingest」事先講明
- 封存前那一停要保留：2026-12-25 統籌者在那一停發現 restyle-herd-sidebar 改到 Desktop 兩處，和討論 herd-match-design 的結論不符
- 照 speclink plan 的波次同時在 worktree 實作；合併、[M] 實測、品質關卡、封存、提交都用主資料夾，一次一個，擋住最多變更的先收；卡在等使用者時先蓋章提交、讓出主資料夾
- 手上的變更都封存後，看 speclink plan --json 的 unpromotedCuts，開 agent 轉出剩下的刀、先提交提案、再實作，直到沒有刀
- 合併衝突由該 agent 照自己的方式解，兩邊行為都保留，寫進回報；兩邊要求相反才問
- 只有四種事找使用者：系統授權視窗、花錢、要求互相矛盾、結論標了 Waits for 的刀。用文字加手機通知問，不用 AskUserQuestion：它會讓終端機 blocked，收不到其他 agent 的 hc send
- 啟動技能就是授權統籌者回答自己開的 agent 的流程問題；權限視窗一律由使用者按
- 一律不 push；提交後 hc kill 與 hc rm 關掉自己開的 agent，不碰別人的終端機
**Ruled out**: 併進 herdr-speclink — 同一個技能裡會有兩套相反的規則；技能自帶 Stop hook 取代 /goal — 做完後不會自動關掉；每個階段都停下來回報（原指令的寫法）— 主資料夾會多空等，後來的統籌實際上已合併成一段
**Open**: 只有 Herdr 的使用者能用，還是裝了 Speclink Herd 也能用；由誰、在什麼時候把技能裝進使用者的電腦；分幾步做、要不要開變更

### Round 2 — interview (2026-12-25)

**Focus**: 誰能用這個技能、由誰在什麼時候裝進使用者的電腦、要不要先試跑一輪再做進 Speclink Herd
**Position**: 有 herdr-core（`hc`）就能用，Herdr 與 Speclink Herd 擇一即可；使用者裁定直接做進 Speclink Herd，不先試跑一輪，因為同一份指令已經跑過三次、整體滿意，但內容要優化。
- 實際依賴：`$HC_TERMINAL_ID` 有值、`hc`、`speclink`、Claude Code（/goal 是它的指令）。技能一開始先檢查，缺一項就說明原因並停下
- 只有 Herdr 需要的部分：`herdr.space` 標籤與 `herdr-app do tab.rename`，偵測到才做。現有的 herdr-speclink 找不到 herdr-app 就停止，新技能不能照抄這一點。Speclink Herd 依工作資料夾歸專案、依 parent 縮排（herd-app「子終端機縮排在開它的那個底下」），不需要額外標籤
- 安裝沿用 herd-agent-guide 的做法：先給看內容與位置、同意才寫、自動更新、看差異、還原、關掉就移除；程式在 apps/herd/core/src/guide.rs（EDITION 目前是第 2 版）與 guide/files.rs。只用 Herdr 的人照舊跑 scripts/herdr/install-skill.mjs
- 同意過「Herdr 用法」段落的人只同意寫那段文字，裝技能要另外取得同意
- 進行中的 restyle-herd-settings-and-dialogs 也 MODIFIED「第一次寫入前先取得同意」，要排在它後面
- 使用者另外要求：Speclink Herd 有一顆按鈕，按下後開一個 Claude Code，把 /goal 加這個技能的文字填進輸入框
- 2026-12-25 實測（Claude Code 2.1.358、hc）：新開的 claude 回報 idle（turn 0，約 8 秒）後，用 bracketed paste 貼上 `/goal …`，文字留在輸入框、沒有送出；按 Enter 後顯示 Goal set 並達成。前端已有同樣的能力：apps/herd/src/terminal/paste.ts 的 pasteText（沒開 bracketed paste 時拒貼）
**Ruled out**: 跟其他 Speclink 技能一起由 speclink init 裝 — 技能檔會跟著專案進 git，沒有 hc 的同事會拿到不能用的技能；先試跑一輪再做進 Speclink Herd — 使用者已跑過三次；hc send 填文字 — 它一定會按 Enter
**Open**: 按鈕放在哪裡；指令優化成什麼樣子；分成幾個變更

### Round 3 — interview (2026-12-25)

**Focus**: 按鈕放哪裡，以及技能內容照 hc 官方建議還能怎麼優化
**Position**: 使用者同意按鈕放在「變更」頁的標題列、搜尋框旁，先只做這一個；hc 官方的建議採用六項、不採用一項。
- 按鈕「全部做到封存」：看板、路線圖、手動驗收共用同一個標題列，都看得到；文字填進輸入框、不送出，使用者可以先改範圍
- 還沒裝技能的人第一次按這顆按鈕時才詢問要不要裝，取代「打開 app 就問」：用不到的人不會被打擾
- 採用「等待時不佔住自己」：在背景跑一次 `hc wait --children any`，然後結束這一輪。2026-12-25 實測（Claude Code 2.1.358）：背景有指令在跑時 /goal 不評估、不空轉，hc send 的訊息一到就立刻醒來；等待中狀態仍是工作中。前兩個統籌者在前景等，指令裡共出現約 345 次 hc wait
- 採用「長的回報寫成檔案、只傳路徑」：統籌者的對話不會被回報塞滿
- 採用「慢的指令開成終端機」：建置與測試用 `hc run --bg` 再 `hc wait`，agent 才收得到下一步
- 採用「看實際結果，不只看回報」：每次放行前自己看 git log、git status 與 speclink plan
- 採用「開不起來先看畫面，不盲目重送」與「確定沒有要追問才關掉」
- 採用「讓 hc 主動通知」：開 agent 時不加 --no-notify，卡住、出錯、結束時 hc 會通知統籌者（herdr-speclink 為了不打擾而加了它，用途相反）
- 技能不抄 hc 的參數，開頭先跑 `hc --skill`，hc 更新時內容才不會過期；官方自己的技能殼也是這樣寫
- 不採用官方的 template（~/.config/herdr-core/templates）：它把固定說明放在前面、任務接在後面，第一則訊息就不是 `/speclink-…` 開頭；固定訊息改放在技能資料夾裡的檔案
- 來源：`hc --skill`、github.com/herdrdev/herdr-core 的 docs/templates.md 與 crates/herdr-core/src/SKILL.md
- 拆法改成「技能本文」與「Speclink Herd 的安裝和按鈕」：技能本文不碰 app，可以馬上做、用安裝腳本先用；安裝的詢問發生在按按鈕時，兩者分不開
**Ruled out**: 「全部開工」旁邊 — 能同時開工的不到兩個時它會消失，只剩一個變更或只剩沒轉出的刀時就沒有入口；左欄「＋」選單 — 那裡是選 agent 種類；技能跳窗 — 要多按幾步；討論卡片的「⋯」再放一個 — 使用者要先做一個；hc template — 斜線指令不在訊息開頭
**Open**: none

## Conclusion

**Decision**: 把統籌指令做成技能 `herdr-speclink-lead`，並在 Speclink Herd 的「變更」頁加一顆「全部做到封存」，按下後開 Claude Code、把 /goal 那一句填進輸入框；拆成兩個變更。
- 使用條件：在 `hc` 的終端機裡（Herdr 或 Speclink Herd 都可以）、統籌者是 Claude Code、專案有 Speclink。缺一項就說明原因並停下
- 這個技能走 Speclink 變更，和討論 herdr-speclink-panel「Herdr 端不走變更」不同：它會代替使用者放行、關閉 agent，又由 Speclink Herd 分發，規則要有規格；fix-herd-work-labels 已經有 Herdr 端寫規格的先例
- **cut 1 `add-herdr-lead-skill`**: 技能本文與安裝腳本，不改 Speclink Herd
  - 位置：integrations/herdr/skills/herdr-speclink-lead/，英文撰寫、用使用者的語言對話；和 herdr-speclink 分開，不依賴它
  - scripts/herdr/install-skill.mjs 兩個技能都裝；integrations/herdr/README.md 與 README.en.md 補上說明
  - 啟動方式：`/goal 用 herdr-speclink-lead 技能，<範圍>做到封存並提交`；範圍可以是整個專案、幾份討論或幾個變更，沒寫就是整個專案
  - 啟動就是授權統籌者回答自己開的 agent 的流程問題，並核可 [M] 由 agent 實測、自行打勾；權限視窗一律由使用者按
  - 開頭：跑 `hc --skill`；檢查條件；標記自己為 `speclink.skill=herdr-speclink-lead` 與 `speclink-herd.task=<統籌什麼>`；讀 speclink plan
  - 順序：已經做完任務的先收尾 → 照波次開工，同一波每個變更一個 agent、用 speclink-apply-with-worktree；只剩一個或沒開 worktree 流程時在主資料夾做 → 都封存後看 unpromotedCuts，開 agent 轉出剩下的刀、先提交提案、再回到開工
  - 使用者中途加進範圍的變更，每次重讀 plan 時一起納入；別人開的 agent 正在做的變更不搶
  - 每個變更停兩次等統籌者：實作提交後等合併；兩站都沒有必修後等封存。合併、[M] 實測、品質關卡一口氣做完
  - 主資料夾一次只給一個變更，從合併到提交；擋住最多變更的先收
  - 合併衝突由那個 agent 照自己的方式解，兩邊行為都保留並寫進回報；兩邊要求相反才問
  - 品質關卡的必修與建議全部修到好，要改規格、設計或任務時用 ingest
  - 封存前統籌者檢查：成果和討論結論一致、沒有漏提交的檔、最後的修正之後測試跑過
  - 前一個變更封存後，後面的變更開工與合併前先跑 speclink validate，過期的規格差異先補上原文
  - 找使用者只限：系統授權、花錢、要求互相矛盾或要刪減內容、標了 Waits for 的刀。用文字加手機通知問，不用 AskUserQuestion；其他變更繼續。卡住的那一個先蓋章、提交，讓出主資料夾
  - 等待：背景跑一次 `hc wait --children any` 後結束這一輪，不在前景重複等
  - agent 的固定規則：不用 AskUserQuestion，改用 hc send 回報並附建議；長的回報寫成檔案、只傳路徑；建置與測試開成終端機；不 push、不安裝、不再用 hc 開別的 agent、不碰別人的終端機、只改自己變更需要的地方
  - 開 agent 時帶 `speclink.change`、`speclink.skill` 標籤與 --outlive-parent，不加 --no-notify；目前終端機有 `herdr.space` 標籤時才帶上它並改分頁名
  - 放行前看實際的 git log、git status 與 plan，不只看回報
  - 提交後 hc kill 與 hc rm 關掉自己開的 agent；一律不 push
  - 結束時列出 plan 的剩餘清單與每個變更的 commit，因為 /goal 只看對話內容判斷有沒有做完
  - SKILL.md 控制在 5,000 token 以內：對話壓縮後只會重新附上這麼多；給 agent 的固定訊息放在同資料夾的檔案
  - 規則、訊息與範例不寫任何專案的專屬內容，專案的注意事項由統籌者每次補
- **cut 2 `add-herd-lead-button`**: Speclink Herd 的「全部做到封存」按鈕，與第一次按時安裝技能
  - 位置：「變更」頁標題列、搜尋框旁，看板、路線圖、手動驗收都看得到；有還沒封存的變更或還沒轉出的刀時才顯示
  - 按下後在主資料夾開一個新的 Claude Code、主區換成它的終端機，等它準備好再填入文字，不送出。遇到信任資料夾之類的詢問時，等使用者回答完再填
  - 填入：`/goal 用 herdr-speclink-lead 技能，把這個專案還沒封存的變更全部做到封存並提交，討論裡還沒轉出的刀也轉出做完。一律不推送。`
  - 沿用終端機現有的「貼上但不送出」（apps/herd/src/terminal/paste.ts 的 pasteText）；填不進去時說明原因並讓使用者複製那一句
  - 專案已經有統籌者（標籤 `speclink.skill=herdr-speclink-lead`）時，按鈕改成進入它的終端機，不開第二個；左欄第二行寫「統籌」
  - 沒有安裝 Claude Code 時停用並寫出原因
  - 還沒裝技能時先顯示內容與位置，使用者同意後才寫進 Claude Code 的個人技能資料夾（`CLAUDE_CONFIG_DIR` 有值時用它），再接著開；選「先不要」就不開
  - 之後在設定的「Herdr 用法」管理：自動更新並通知、看差異、還原、移除；使用者改過或用腳本裝的檔案不直接覆蓋
  - 順序：排在 cut 1、restyle-herd-project-view（標題列）與 restyle-herd-settings-and-dialogs（設定頁）之後
**Rationale**: 同一份指令三次只差範圍與順序，適合變成技能；真正依賴的是 hc，所以由已經連上 hc 的 Speclink Herd 在使用者第一次要用時安裝，比隨專案散佈準確。先交付不碰 app 的技能本文，可以立刻使用，也不用等介面的變更。
**Rejected alternatives**:
- 併進 herdr-speclink — 它規定不替分頁回答問題，兩套規則相反
- 技能自帶 Stop hook 取代 /goal — 做完後不會自動關掉，同一個對話會一直被檢查
- 每個階段都停下來回報 — 主資料夾會多空等
- 由 speclink init 隨專案安裝 — 沒有 hc 的同事會拿到不能用的技能
- 打開 Speclink Herd 就詢問安裝 — 用不到的人會被打擾
- 按鈕放在「全部開工」旁、左欄「＋」選單或技能跳窗 — 分別是會消失、混淆用途、要多按幾步
- 用 hc template 放固定訊息 — 斜線指令不在訊息開頭，不會執行
- 按下就直接送出 — 使用者要先看到並能改範圍
**Deferred**:
- 討論卡片的「⋯」也放一個入口 — 使用者要先做一個；範圍可以在輸入框裡改
- 由 Codex 或 Pi 當統籌者 — 目前依賴 Claude Code 的 /goal
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion agent-coordinator-skill
