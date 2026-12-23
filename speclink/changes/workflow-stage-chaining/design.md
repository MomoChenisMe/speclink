## Context

- `/speclink-quality` 的停頓處目前只提供「進入收尾補蓋」；封存以建議提出，提交要另外執行 `/speclink-commit`。
- `/speclink-commit` 已有「先封存再一起提交」子流程（步驟 7a）：未完成任務、規格差異完整度、封存順序提示、執行封存、更新計畫、再次確認。
- `/speclink-commit` 的確認閘門規定「所見即所簽」：計畫與訊息必須先輸出才能問。這條規定要保留。
- `/speclink-discuss` 結論後只建議 `/speclink-propose --from-discussion`。`/speclink-propose` 一次建立一個變更。
- skill-routing 規定流程鏈技能「SHALL NOT 自動呼叫任何後續技能」。
- 使用者說過：討論通常會全數定案才開始提案。

## Goals / Non-Goals

**Goals:**

- 品質關卡乾淨之後，一個答案做完蓋章、封存與提交。
- 討論全部定案之後，一個答案開完全部提案。
- 使用者簽核的內容仍然是看得到的完整清單與訊息。

**Non-Goals:**

- 不自動推送，也不查詢 CI 狀態。
- 不改單獨執行 `/speclink-commit` 或 `/speclink-archive` 時的確認。
- 不改單獨執行 `/speclink-review` 或 `/speclink-verify` 的收尾。
- 不在提案寫完後詢問是否開始實作。
- 不新增單一入口的路由技能。
- 合併後的章是否沿用屬於 cut 3（stamp-survives-merge）。

## Decisions

### D1 收尾選項沿用提交技能的先封存子流程

quality 不自己寫封存與提交的步驟。選項被選之後：第 7 步蓋兩章，接著照 `/speclink:commit` 的步驟執行，主 checkout 走步驟 7a（先封存再提交），worktree 內不走 7a。這樣封存前檢查、提交訊息規則、逐檔加入暫存區、回報落地都只有一份規則。

替代方案：quality 呼叫 `/speclink:archive` 再呼叫 `/speclink:commit`——封存後變更已不在作用中清單，提交技能的選檔流程不適用，不採用。

### D2 停頓前先算出封存後的清單

詢問之前，quality 依提交技能步驟 2 到 6 產生計畫，並把封存與蓋章造成的檔案異動算進去：

- 變更資料夾搬到封存區；
- `deltaCapabilities` 列出的正式規格會被更新；
- 蓋章會改變更的資料檔並刪掉兩張工單；
- 來源討論若會隨行封存，也列入。

清單與訊息以可見文字輸出後才詢問。執行封存之後，以 `git status` 的實際結果對照：只要多出、少了檔案，或訊息的主旨不同，就回到提交技能的再次確認。

替代方案：選項只寫「之後會提交」，不列清單——違反所見即所簽，不採用。

### D3 封存前檢查有提示就不提供合併選項

quality 在詢問之前先跑提交技能步驟 7a 的三項檢查（未完成任務、規格差異完整度、封存順序）。任一項有需要使用者決定的提示時，不提供「蓋章＋封存＋提交」，並用一句話說明原因；「只蓋章」照常提供。這讓合併選項的答案永遠只有一個意思。

### D4 討論的開提案選項以全部定案為條件

全部定案的判定：最後一輪的 Open 是 `none` 或沒有 Open 行，而且結論已經寫入。Deferred 的題目不算未決。符合時以詢問工具提供兩個選項：開提案、先停在這裡。不符合時只報告還有哪些未決問題。

選了開提案就在同一個對話裡執行 `/speclink:propose --from-discussion <slug>`，propose 不再確認要不要用這份討論。

### D5 一次開完各刀的順序與停止條件

propose 讀結論規劃的各刀與記錄的 `promoted_to`，依序為每個還沒轉出的刀建立變更並寫完全部文件，最後一刀帶 `--last`。每個變更都各自通過自我檢查、analyze 與 validate；前置關係在建立後立刻以 `speclink change depends` 落檔。

- 從討論的開提案選項進來 → 全部開完。
- 直接執行 `/speclink-propose --from-discussion <slug>`，沒有指名哪一刀，且還沒轉出的刀有兩個以上 → 問一次：全部依序開完（建議），或只開下一刀。
- 某一刀的 validate 修不好 → 停在那一刀並回報，不開後面的刀，也不帶 `--last`。

每個變更的收尾摘要照舊輸出；執行順序的盤點只在最後做一次。

### D6 文件提交只問一次

提案全部寫完後，若規格在這個 checkout 且有 git，列出這次建立的變更文件與討論記錄、以及提交訊息，再問要不要提交。訊息主旨照專案寫明的規範，沒有規範時用 `speclink(<change-name>): <summary>`，多個變更時改用討論的名稱。只加入列出的檔案，不推送，也不回報落地（文件提交不是程式碼落地）。

主旨規則以 crates/engine/speclink-core/src/workspace/skills.rs 既有的共用文字注入，不另寫一份。

### D7 交棒規則只放寬使用者選過的接續

skill-routing 的「不自動呼叫」維持不變，只加一個例外：使用者在同一次執行中，從技能列出的選項明確選了接續，技能才執行該選項寫明的後續步驟。目前只有兩處：quality 的收尾選項與 discuss 的開提案選項。

## Implementation Contract

**行為**

- quality 乾淨輪的選項：

| 位置 | 未勾的 `[M]` | 封存前檢查有提示 | 提供的收尾選項 |
| --- | --- | --- | --- |
| 主 checkout | 無 | 無 | 蓋章＋封存＋提交；只蓋章 |
| 主 checkout | 無 | 有 | 只蓋章（說明原因） |
| 主 checkout | 有 | 不論 | 只蓋章（點名手動任務） |
| worktree | 無 | 不檢查 | 蓋章＋提交；只蓋章 |
| worktree | 有 | 不檢查 | 只蓋章（點名手動任務） |

- 選了合併選項後，過程中不再詢問，除非實際內容與列出的不同，或任一步失敗。
- discuss 在全部定案時提供開提案；propose 開完全部未轉出的刀，最後問一次要不要提交文件。

**介面與資料形狀**

- 不新增 CLI 指令、旗標或 `--json` 欄位。
- 技能原稿中選項的英文名稱：`Stamp, archive and commit`、`Stamp and commit`、`Open the proposals`、`Commit the documents`。

**失敗情況**

- 蓋章被拒：不封存、不提交，原文回報。
- 蓋章成功但封存被拒：章保留，不提交，原文回報引擎訊息與可走的路。
- 封存成功但提交失敗（例如提交前檢查腳本擋下）：不復原封存，回報錯誤，列出尚未提交的檔案；使用者修好後可以用一般提交收尾。
- 提案寫到一半失敗：已完成的變更保留，討論維持在途，下一次從還沒轉出的刀接續。

**驗收**

- `cargo test -p speclink-core --test it` 的 skill_authoring、skill_verbization、render_golden 三組通過，斷言含上表的五種組合與「內容不同時重新確認」。
- 既有的評測題 commit-gate-shows-plan、quality-pauses-after-round、discuss-no-record-before-reply、propose-from-discussion 分數不低於改動前。

**範圍**

- 在範圍內：quality、commit、discuss、propose 四個技能的原稿與測試、golden、資產版號、工作流程文件中英兩版。
- 不在範圍內：引擎指令、archive 技能內文、桌面 app 的按鈕與排程、推送與 CI。

## Risks / Trade-offs

- [使用者一次授權後，提交了沒看過的檔案] → 詢問前列出完整清單與訊息；實際結果有任何不同就重新確認。
- [蓋章後 CI 失敗，變更已經封存] → 選項說明保留「先提交並推送、等 CI 通過再蓋章」的建議；已封存後要修就另開變更。這是使用者在討論中接受的代價。
- [一次開多個提案，後面的提案建立在前面還沒實作的內容上] → 前置關係立刻落檔，delta 以前一刀封存後的內容為底；實作前由 `speclink validate` 與漂移檢查把關。
- [提交技能與品質技能的步驟編號互相引用，日後改一邊忘了另一邊] → 測試斷言被引用的步驟標題存在。
- [跨平台] → 只改技能文字，git 指令都是既有技能已在用的；Windows、macOS、Linux 行為相同。
- [propose 原稿已有 491 行，單一原稿上限 500 行] → 「一次開完各刀」寫成獨立片段 crates/engine/speclink-core/assets/skills/propose-cuts.md，照 artifact-write-back.md 的方式在渲染時注入，並登記它的強調字上限；渲染後的技能內容不分檔。
- [golden 變動範圍大] → 任務要求確認差異只落在 quality、commit、discuss、propose 四個技能與版號行。

## Open Questions

沒有待決問題。
