# worktree-apply-skill Specification

## Purpose

/speclink-apply-with-worktree 技能的內容：技能檔如何由 apply 本體加上 worktree 前後段組合生成、前置指示（政策檢查、變更存在性、產物入 HEAD、worktree 路徑與分支慣例），以及收尾指示（在 worktree 內提交、不自行合併、交棒給 worktree-merge）。本 capability 保證平行作業的每個變更各自待在自己的 worktree 裡，主 checkout 全程不被動到。

## Requirements

### Requirement: apply-with-worktree 技能的生成與組合

技能再生（speclink 的技能同步機制）SHALL 產出 apply-with-worktree 技能：claude 目標生成 .claude/skills/speclink-apply-with-worktree/SKILL.md，codex 目標生成對應產物。生成內容 SHALL 為自包含文件：worktree 前置段、完整的 apply 本體流程（與 apply 技能同源的全文，非摘要亦非引用）、worktree 收尾段，三段依序組合。既有 apply 技能的生成輸出 SHALL 維持位元級不變。

#### Scenario: claude 目標生成技能檔

- **WHEN** 於已初始化 claude 工具的 workspace 執行技能再生
- **THEN** .claude/skills/speclink-apply-with-worktree/SKILL.md 存在，內容含 worktree 前置段與 apply 本體流程的既有段落標記

#### Scenario: apply 本體同源不走樣

- **WHEN** 技能再生後比對 speclink-apply-with-worktree 與 speclink-apply 的生成內容
- **THEN** 前者完整包含後者的本體流程段落（逐段可對應），且後者的輸出與本能力導入前位元級一致


<!-- @trace
source: worktree-parallel-apply
updated: 2026-08-04
-->

---
### Requirement: apply-with-worktree 技能的前置指示

生成的技能內文 SHALL 指示執行代理依序完成前置：(0) 解析輸入——偵測到多於一個 change 名時 SHALL 先執行 `speclink plan --json`，把 `blockedBy` 為空的名字列成並行配方（其餘 change 各開一個新 session 執行本技能）、`blockedBy` 非空的名字逐一列出其前置並說明須等前置落地後再開，然後停下請使用者自並行名單擇一；恰有一個可並行時 SHALL 改為請使用者確認是否在此執行該 change（不印配方），沒有可並行者時 SHALL 列出須等與不可用的名字並停止；SHALL NOT 靜默依序批次執行多個 change；(1) 讀取有效 worktree 政策（含 SPECLINK_WORKTREE 環境覆寫層），值非 true 時 SHALL 拒絕執行並向使用者說明「本專案未啟用 worktree 流程」與啟用方式（workflow-config set worktree true），SHALL NOT 逕行在主資料夾執行 apply 本體；(2) 以 plan 選 change 並守門——於主 checkout 執行 `speclink plan --json`：未指名時 SHALL 取 `next`，`next` 為 null 時 SHALL 列出每個 change 的 `blockedBy` 並停止；指名時 SHALL 讀該 change 的 `blockedBy`，非空時 SHALL 印出前置清單並停止；指名的 change 不在 `changes` 內（已封存、不存在、或列於 `skipped`）時 SHALL 停止並列出可用的 change 名；plan 失敗（依賴成環、專案未初始化）時 SHALL 顯示錯誤並停止；本步驟 SHALL 位於產物提交與建立 worktree 之前，任一停止情況 SHALL NOT 提交產物、SHALL NOT 建立 worktree；(3) 確認該 change 的產物目錄已提交進 HEAD——未提交時僅提交該 change 目錄本身，SHALL NOT 夾帶其他髒檔（worktree 由 HEAD 具現化，產物不在 HEAD 的 worktree 不含該 change）；(3.5) 讀取該 change 目錄 .evidence.json 的 touched 檔清單並對主樹查 git 狀態——evidence 檔不存在或清單為空時靜默續行；任一 touched 檔於主樹為髒時 SHALL 停下列出髒檔，以推薦序提供三選項：「先執行 speclink-commit 將本 change 的程式碼提交進 HEAD 再回來」「照樣繼續（明知 worktree 缺這些實作）」「停止」，SHALL NOT 未經使用者選擇逕行建立 worktree；(4) 以分支 speclink/<change名> 於 sibling 巢 <repo資料夾名>.worktrees/<change名>/ 建立 worktree（該分支或 worktree 已存在時沿用既有者續作，SHALL NOT 重複建立）；(5) 向使用者印出建置成本提示（worktree 為完整原始碼副本，須自備依賴安裝與建置產物）；(6) 其後的 apply 本體流程 SHALL 於該 worktree 資料夾內執行，且內文 SHALL 明寫：本體第 1 步在 worktree 內執行的 plan 查詢只是複查——worktree 內的 plan 讀不到其他 worktree 的進度與主線後續的封存——其結果與 (2) 不同時 SHALL 以主 checkout 的判定為準，且本體第 2 步（含 review prepare 與 in-progress add）SHALL 照常執行。apply 本體資產 SHALL NOT 因本要求而改動，speclink-apply 的生成輸出除 frontmatter 的 version 行外 SHALL 維持位元級不變。

#### Scenario: 內文含政策拒跑指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「政策非 true 即拒絕並說明啟用方式」的指示，且指示中含 workflow-config set worktree true 字面

#### Scenario: 內文含建立慣例與續作指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含分支慣例 speclink/<change名>、sibling 巢路徑慣例，與「已存在即沿用續作」的指示

#### Scenario: 內文含產物先進 HEAD 指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「change 產物提交進 HEAD」的指示，且該指示位於建立 worktree 步驟之前

#### Scenario: 內文含多 change 拒收指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「多個 change 名時先以 plan 分出可並行與須等前置者，請使用者自並行名單擇一並印出多 session 配方；恰有一個可並行時改為確認是否在此執行；沒有可並行者時列出須等與不可用的名字並停止」與「禁止靜默依序批次」的指示，且位於政策檢查步驟之前

#### Scenario: 內文含進度與程式碼分家偵測指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「讀 .evidence.json 的 touched 清單對主樹查 git 狀態」的指示與三選項推薦序（speclink-commit 為首選、其次照樣繼續、最後停止），且位於產物進 HEAD 步驟之後、建立 worktree 步驟之前

#### Scenario: 內文含 plan 選擇與守門指示

- **WHEN** 技能再生後讀取 speclink-apply-with-worktree 的 SKILL.md
- **THEN** 前置段含執行 `speclink plan --json`、未指名取 `next`、`blockedBy` 非空即停止、不在 `changes` 即停止並列可用名單的指示，且該指示位於政策檢查步驟之後、產物進 HEAD 步驟之前，並含「不提交產物、不建立 worktree」字面

#### Scenario: 內文含本體複查以主 checkout 為準指示

- **WHEN** 技能再生後讀取 speclink-apply-with-worktree 的 SKILL.md
- **THEN** 前置段含「本體第 1 步的 plan 在 worktree 內只是複查、結果不同時以主 checkout 的判定為準、第 2 步照常執行」的指示，且 speclink-apply 的 SKILL.md 除 frontmatter 的 version 行外與本變更前位元級一致

##### Example: 多 change 名依 plan 分組

| 輸入的 change 名 | plan 的 blockedBy | 代理人的處置 |
| --- | --- | --- |
| add-a、add-b、add-c | add-a：空；add-b：空；add-c：[add-a] | 並行配方列 add-a、add-b；add-c 說明「等 add-a 落地再開」；請使用者自 add-a、add-b 擇一 |
| add-a、add-c | add-a：空；add-c：[add-a] | add-c 說明「等 add-a 落地再開」；不印配方，請使用者確認是否在此執行 add-a |
| add-b、add-c | add-b：[add-a]；add-c：[add-a] | add-b、add-c 各說明「等 add-a 落地再開」；沒有可選的 change，停止；不提交產物、不建立 worktree |
| add-c | add-c：[add-a] | 印出前置 add-a 並停止；不提交產物、不建立 worktree |
| （未指名） | next 為 add-a | 選 add-a，宣告「Using change: add-a」後續行 (3) |
| （未指名） | next 為 null | 列出每個 change 的 blockedBy 並停止 |


<!-- @trace
source: worktree-apply-plan-preflight
updated: 2026-09-17T15:45:03+08:00
-->

---
### Requirement: apply-with-worktree 技能的收尾指示

生成的技能內文 SHALL 指示執行代理於 apply 本體完成後：於 worktree 內完成該 change 的提交（沿用 commit 技能的歸屬慣例），SHALL NOT 執行合併回主分支，SHALL NOT 移除 worktree。

提交之前，技能內文 SHALL 指示比對 `git status --porcelain` 列出的未提交檔案與 `speclink evidence show <change> --json` 的 `files`，並先刪除 agent 自己留下的暫存檔。下列檔案 SHALL 不列入比對：規格資料夾底下的檔案；`speclink task done` 固定不記錄的檔案，也就是專案根目錄的 `.gitignore`，以及 `.claude/`、`.agents/`、`.cursor/`、`.gemini/`、`.speclink/` 底下的檔案。改名的檔案 SHALL 只比對新路徑。比對後照下列規則做：

1. 有檔案屬於這個變更已完成的任務、卻不在 `files` 內時，SHALL 對一項相關的已完成寫碼任務依序執行 `speclink task undone` 與 `speclink task done`，重讀 `files` 確認補上後才提交。
2. 有第 1 點的檔案、同時又有列入比對、但不屬於這個變更的檔案時，SHALL NOT 重新勾選（`speclink task done` 會把列入比對、還沒記過的檔案全部記下），SHALL 列出不屬於的檔案並停下請使用者決定。
3. 沒有第 1 點的檔案時 SHALL 直接提交；不屬於這個變更的檔案 SHALL 維持不動。

已完成的任務改過 `speclink task done` 不記錄的檔案時，技能內文 SHALL 指示把它們和這個變更的其他檔案一起提交，並在交棒時列給使用者；沒有被已完成任務改過的這類檔案 SHALL 維持不動。

提交之後、交棒之前，技能內文 SHALL 指示把分支 rebase 到主分支最新位置並重設品質關卡的起點：

1. 審查與驗證兩站都沒有工單時才進行（以 `speclink review show`、`speclink verify show` 判斷）；任一站已有工單時 SHALL 略過整步——不在品質迴圈中途 rebase。
2. 合併目標取主 checkout 目前所在的分支；該分支為 speclink/* 或 detached 時 SHALL 略過並說明。
3. 記下合併目標當下的 commit，於 worktree 內 rebase 到該 commit 所在的分支；發生衝突時 SHALL 執行 `git rebase --abort`、回報衝突檔案並略過重設起點（分支未變，原起點仍有效），SHALL NOT 代解衝突。
4. rebase 成功後 SHALL 於 worktree 內執行 `speclink review prepare <change> --base <記下的 commit>`。

交棒 SHALL 以明確文字依變更狀態建議兩條路徑之一，由使用者判斷是否執行品質關卡，且交棒句 SHALL 明列三個入口：review（工藝品質）∥ verify（規格符合度），或 quality（兩站合跑）：

- 沒有未勾的 `[M]` 手動任務：於 worktree 內執行品質關卡，蓋章寫入的 meta 變更 SHALL 提示補提交，再以 worktree-merge 技能收尾。
- 尚有未勾的 `[M]` 手動任務（`speclink instructions apply` 的 `remaining` 減 `codeRemaining` 大於零），或使用者想在蓋章前看到 CI 結果（worktree 分支只在本機、從不 push，CI 看不到它）：先以 worktree-merge 技能收尾，再於主 checkout 執行品質關卡、完成手動任務後封存——合併時基準會承接到主 checkout。

#### Scenario: 內文含停點與正典順序交棒指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「不合併、不移除 worktree」的停點指示，交棒段的品質關卡建議明列 review、verify、quality 三個入口，並依有無未勾手動任務分成「worktree 內執行、蓋章後補提交、再 worktree-merge」與「先 worktree-merge、再於主 checkout 執行」兩條路徑，點名 worktree-merge 技能

#### Scenario: 內文含提交後 rebase 與重設起點指示

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 內文含「兩站皆無工單才 rebase」「rebase 衝突即 abort、略過重設起點、不代解」與「成功後執行 `speclink review prepare <change> --base <記下的 commit>`」的指示

#### Scenario: 交棒提及 CI 看不到 worktree 分支

- **WHEN** 技能再生後讀取 SKILL.md
- **THEN** 交棒段載明想在蓋章前看到 CI 結果時走「先合併」路徑，理由為 worktree 分支只在本機、從不 push

#### Scenario: 內文含提交前補齊任務紀錄的指示

- **WHEN** 技能再生後讀取 SKILL.md 的提交步驟，規格資料夾在這個 checkout 與不在這個 checkout 兩種情況
- **THEN** 內文含「比對未提交的檔案與紀錄」「以 `speclink task undone` 再 `speclink task done` 補進漏記的檔案、確認後才提交」與「混有不屬於這個變更的檔案時停下請使用者決定」的指示，且位於提交之前

##### Example: 提交前的判定

| `files` 內 | 未提交的檔案 | 其中屬於這個變更 | 做法 |
| --- | --- | --- | --- |
| a.rs、b.rs | a.rs、b.rs | a.rs、b.rs | 直接提交 a.rs、b.rs |
| a.rs、b.rs | a.rs、b.rs、late.rs | a.rs、b.rs、late.rs | 重新勾選一項相關任務，確認 `files` 含 late.rs 後提交三個檔 |
| a.rs、b.rs | a.rs、b.rs、other.rs | a.rs、b.rs | 直接提交 a.rs、b.rs，other.rs 不動 |
| a.rs、b.rs | a.rs、b.rs、late.rs、other.rs | a.rs、b.rs、late.rs | 不重新勾選，列出 other.rs 請使用者決定 |
| a.rs、b.rs | a.rs、b.rs、.gitignore | a.rs、b.rs、.gitignore | .gitignore 不列入比對，不重新勾選；提交三個檔，交棒時列出 .gitignore |

#### Scenario: 不記錄的檔案不擋提交

- **WHEN** 技能再生後讀取 SKILL.md 的提交步驟與交棒段
- **THEN** 內文寫明 `speclink task done` 不記錄的檔案不列入比對、被已完成任務改過的這類檔案一起提交，並在交棒時列給使用者


<!-- @trace
source: skill-stale-instruction-fixes
updated: 2026-12-23T11:17:16+08:00
-->

---
### Requirement: worktree 技能的規格檔步驟依 checkout 產生

apply-with-worktree 技能的前置指示中，「變更的 artifact 尚未 commit 時先 commit」的步驟與其 git 指令 SHALL 只在規格資料夾位於這個 checkout 時產生；不位於時 SHALL 以一句說明取代：規格文件在 Server 上，沒有東西要先 commit。前置指示檢查「這個變更已經改到的檔案在主 checkout 是否乾淨」時，檔案清單 SHALL 取自 speclink evidence show <change> --json 的 files。收尾指示要 stage 的檔案 SHALL 是 evidence 的檔案；規格資料夾位於這個 checkout 時 SHALL 另外加上這個變更在規格資料夾底下的檔案。對應的守則句子 SHALL 在兩種情況各自與步驟一致。

#### Scenario: 本機專案保留先 commit 的步驟

- **WHEN** 以「規格資料夾在這個 checkout」產生 apply-with-worktree 技能
- **THEN** 前置指示含先 commit 變更的 artifact 的步驟與對規格資料夾的 git 指令

#### Scenario: remote 專案沒有先 commit 的步驟

- **WHEN** 以「規格資料夾不在這個 checkout」產生 apply-with-worktree 技能
- **THEN** 前置指示不含對規格資料夾的 git 指令，並含一句說明規格文件在 Server 上

#### Scenario: 已改到的檔案以動詞取得

- **WHEN** 檢視兩種情況產生的前置指示中讀取變更記錄的步驟
- **THEN** 步驟以 speclink evidence show 表述，不含 cat 檔案的指令

#### Scenario: 收尾的 stage 範圍

- **WHEN** 檢視兩種情況產生的收尾指示
- **THEN** 「不在」的版本只 stage evidence 的檔案；「在」的版本另外 stage 這個變更在規格資料夾底下的檔案

<!-- @trace
source: skills-verbs-second-wave
updated: 2026-11-12T16:54:51+08:00
-->

---
### Requirement: apply-with-worktree 的提交訊息規則

apply-with-worktree 技能的兩處提交 SHALL 用和 commit 技能相同的訊息規則。兩處是建立 worktree 之前的規格提交，與 apply 本體完成之後的收尾提交。

- 主旨：專案的指引檔寫明提交規範時照規範的格式與語言；沒有寫明時用 `speclink(<change-name>): <summary>`。
- 內文：固定含 `Change: <change-name>` 與 `Tasks: <completed>/<total> complete`。
- 技能 SHALL NOT 指定特定的提交規範，例如 Conventional Commits。

主旨規則與內文規則的文字 SHALL 和同一個工具的 commit 技能檔逐字相同。

完整的規則 SHALL 只在收尾提交的步驟寫一次；規格提交的步驟 SHALL 指向它。規格資料夾位於與不位於這個 checkout 的兩種渲染 SHALL 都含完整的規則。

#### Scenario: 專案寫明提交規範

- **WHEN** 專案的 CLAUDE.md 寫明描述用繁體中文的 Conventional Commits，使用者對變更 add-auth 執行 apply-with-worktree，規格文件還沒提交
- **THEN** 規格提交與收尾提交的主旨都照該規範，兩者的內文都含 `Change: add-auth`

#### Scenario: 專案沒有寫明規範

- **WHEN** 專案的指引檔沒有提到提交訊息
- **THEN** 兩處提交的主旨都是 `speclink(<change-name>): <summary>`，不是 Conventional Commits 格式

#### Scenario: 兩個技能的規則逐字相同

- **WHEN** 檢視為同一個工具產生的 commit 與 apply-with-worktree 技能檔，規格資料夾位於或不位於這個 checkout
- **THEN** 兩份技能檔的主旨規則逐字相同，內文規則也逐字相同

#### Scenario: 規格不在這個 checkout

- **WHEN** 以「規格資料夾不在這個 checkout」產生 apply-with-worktree 技能
- **THEN** 收尾提交的步驟含完整的訊息規則；技能檔沒有規格提交的步驟，也沒有指向不存在步驟的句子

<!-- @trace
source: skill-contradiction-fixes
updated: 2026-12-23T14:12:59+08:00
-->