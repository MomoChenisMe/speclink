# herdr-lead-skill Specification

## Purpose

技能 `herdr-speclink-lead` 怎麼讓一個 Claude Code 當統籌者，用 `hc` 替每個變更開一個 agent，把一批變更做到封存並提交，以及它和 `herdr-speclink` 兩個技能怎麼安裝。邊界在於此 capability 不管每一步自己的規則（由各個 `speclink-` 技能決定），也不管 Speclink Herd 的畫面。

## Requirements

### Requirement: 缺少使用條件時停下並說明

統籌者 SHALL 在開任何 agent 之前檢查使用條件。缺少任何一項時，它 SHALL 說明缺少哪一項並停下，SHALL NOT 開 agent，也 SHALL NOT 改檔案。

- 在 `hc` 的終端機裡（`HC_TERMINAL_ID` 有值）
- 找得到 `hc`、`speclink`、`claude`、`git` 與 `jq`
- 目前的資料夾是用了 Speclink 的 git 專案，而且裡面有 Claude Code 用的 Speclink 技能
- 這個專案沒有別的終端機在統籌；自己已經標成統籌者時不算

Herdr 與 Speclink Herd 的終端機 SHALL 都可以用；找不到 `herdr-app` 不算缺少條件。

#### Scenario: 不在 hc 的終端機裡

- **WHEN** 使用者在一般的終端機打開 Claude Code，輸入 `/goal 用 herdr-speclink-lead 技能，全部做到封存並提交`
- **THEN** 它說明這個對話不在 Herdr 或 Speclink Herd 的終端機裡，所以沒有辦法開其他 agent，然後停下；沒有開任何終端機

#### Scenario: 在 Speclink Herd 裡、沒有裝 Herdr

- **WHEN** 電腦沒有 `herdr-app`，使用者在 Speclink Herd 的終端機啟動統籌
- **THEN** 它照常開始

#### Scenario: 已經有一個統籌者

- **WHEN** 終端機 `t3` 正在統籌這個專案，使用者在 `t8` 又啟動一次
- **THEN** `t8` 說明 `t3` 已經在統籌並停下，沒有開任何 agent


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 範圍由啟動的那一句決定

統籌者 SHALL 只統籌啟動時寫的範圍：整個專案、幾場討論，或幾個變更。沒有寫範圍時，SHALL 當成整個專案還沒封存的變更與討論裡還沒轉出的刀。

文件還沒提交、也還沒開工的提案，SHALL 當成使用者還在寫，不管它在啟動前就有，還是途中才加進來。統籌者 SHALL 讓它原封不動：不替它開 agent，也不帶進任何提交。啟動時就有的，SHALL 在開場的說明寫出來；結束時還沒提交的，SHALL 寫在清單裡。它提交之後，統籌者下一次重讀 `speclink plan` 時 SHALL 納入；使用者點名要做的，不必等它提交。

別人開的終端機標著某個變更，或正在替某場討論寫提案時，統籌者 SHALL NOT 對它送字，並取下面第一個符合的：

1. 它做完了（狀態是 `done`），最後用的技能是寫提案或提交（`speclink-propose` 或 `speclink-commit`），而且變更還沒開工、文件已經提交，三點都符合：它只寫過提案，變更 SHALL 照常開工
2. 開它的統籌者已經不在，它也不是正在做：統籌者 SHALL 問使用者要不要接手；使用者同意後，它關掉那個 agent，另開一個接著做
3. 其他情況一律當成有人在做：統籌者 SHALL NOT 替這個變更（或那場討論剩下的刀）再開一個 agent，並在結束時的清單寫出是哪個終端機

#### Scenario: 沒有寫範圍

- **WHEN** 專案有 3 個還沒封存的變更，文件都提交了，討論 `export-plan` 還有 1 刀沒有轉出，使用者只寫「全部做到封存並提交」
- **THEN** 3 個變更與那一刀都在範圍內

#### Scenario: 只做一場討論

- **WHEN** 使用者寫「把討論 export-plan 的變更做到封存並提交」，專案裡另有不屬於它的變更 `add-login`
- **THEN** 統籌者沒有替 `add-login` 開 agent

#### Scenario: 中途多了一個變更

- **WHEN** 統籌整個專案的途中，使用者在另一個對話提交了新的提案 `add-search`
- **THEN** 統籌者下一次重讀 `speclink plan` 後，把 `add-search` 排進去

#### Scenario: 新提案還沒提交

- **WHEN** 統籌整個專案的途中，使用者正在寫提案 `add-chart`，檔案還沒提交；`add-login` 這時封存並提交
- **THEN** 統籌者沒有替 `add-chart` 開 agent，`add-login` 的提交裡也沒有 `add-chart` 的檔案；`add-chart` 提交之後才排進去

#### Scenario: 別人已經在做

- **WHEN** 終端機 `t9` 是使用者自己開的，標籤是 `speclink.change=add-login`
- **THEN** 統籌者不替 `add-login` 開第二個 agent，也不對 `t9` 送字

#### Scenario: 啟動時就有沒提交的提案

- **WHEN** 使用者啟動統籌整個專案，`add-login` 的文件已經提交，`add-chart` 的還沒有
- **THEN** 開場的說明寫出 `add-chart` 還沒提交、先不做；只有 `add-login` 開工

#### Scenario: 寫提案的分頁還開著

- **WHEN** 使用者在 `t9` 寫完 `add-login` 的提案並提交，分頁停著沒有關，接著啟動統籌
- **THEN** 統籌者替 `add-login` 另開一個 agent，`t9` 沒有收到任何字

#### Scenario: 分頁停在提問

- **WHEN** `add-login` 的提案已經提交、還沒開工，使用者在 `t9` 要改它的需求，`t9` 停在提問的視窗
- **THEN** 統籌者當成有人在做：沒有替 `add-login` 開 agent，結束時的清單寫出 `t9`

#### Scenario: 前一個統籌者不在了

- **WHEN** 前一個統籌者的終端機已經關掉，它開的 agent 做完 `add-login`、停著等放行，使用者在新的終端機啟動統籌
- **THEN** 新的統籌者問使用者要不要接手；使用者同意後，它關掉舊的 agent，另開一個從留下的進度接著做


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 開工的順序

統籌者 SHALL 照下面的先後決定下一步，並在每個變更封存後重讀一次 `speclink plan`：

1. 任務已經做完的變更先收尾
2. 沒有被其他變更擋住的，全部一起開工，每個變更一個 agent
3. 範圍內的變更都封存了，或沒有封存的都在等使用者、別人或範圍外的變更時，替還有未轉出的刀的討論開一個 agent 寫提案；提案提交後回到第 1 步

兩個以上同時開工，而且專案開了 worktree 流程時，SHALL 各自在自己的 worktree 做；已經開工、還沒封存的也算在內。只有一個要開工，或專案沒有開 worktree 流程時，SHALL 在主資料夾一次做一個。已經有 worktree 的變更 SHALL 回到原本的 worktree 繼續。

agent 中途結束或換手時，統籌者 SHALL 依留下的狀態決定接手的 agent 從哪裡開始：

- 程式任務都打勾了，但 worktree 還有沒提交的檔案：先收尾並提交，才合併
- 合併做到一半：接著合併
- 變更已經封存，但它的檔案還沒提交：只補提交

標了 `**Waits for**` 的刀，統籌者 SHALL NOT 自己決定轉出。

#### Scenario: 一波三個

- **WHEN** 專案開了 worktree 流程，`speclink plan` 的第一波是 `add-login`、`add-search`、`fix-export`，第二波的 `add-report` 等 `add-search`
- **THEN** 統籌者同時開 3 個 agent，各自在自己的 worktree；`add-search` 封存後才開 `add-report` 的

#### Scenario: 後來才輪到的變更

- **WHEN** 專案開了 worktree 流程，`add-search` 封存後只有 `add-report` 可以開工，`add-login` 還在等合併
- **THEN** `add-report` 在自己的 worktree 開工，不必等主資料夾空出來

#### Scenario: 沒有開 worktree 流程

- **WHEN** 專案沒有開 worktree 流程，第一波有 3 個變更
- **THEN** 同一時間只有一個 agent 在主資料夾做，它的變更提交後才開下一個

#### Scenario: 轉出剩下的刀

- **WHEN** 範圍內的變更都封存了，討論 `export-plan` 還有 2 刀沒有轉出，其中一刀標了 `**Waits for**`
- **THEN** 一個 agent 把沒有標的那一刀寫成提案並提交，統籌者接著替它開工；標了的那一刀交給使用者決定

#### Scenario: 封存之後、提交之前 agent 結束

- **WHEN** 做 `add-login` 的 agent 封存之後自己結束，`speclink plan` 已經沒有 `add-login`，主資料夾還有它沒提交的檔案
- **THEN** 統籌者開一個 agent 只提交那些檔案，提交之後才把主資料夾給下一個變更；它沒有把 `add-login` 當成已經做完


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 每個變更最多停兩次等放行

agent SHALL 只在下表的地方停下來回報，等統籌者放行；中間的步驟 SHALL 一口氣做完。

| 在哪裡做 | 停下來回報 | 放行後做什麼 |
| --- | --- | --- |
| worktree | 程式任務做完並提交在分支 | 合併回主資料夾、實測手動任務、跑品質關卡 |
| worktree | 兩站都沒有必修 | 蓋章、封存、提交 |
| 主資料夾 | 程式任務、手動任務與品質關卡都做完，兩站都沒有必修 | 蓋章、封存、提交 |

在 worktree 做的變更 SHALL 先合併回主資料夾，才實測手動任務與跑品質關卡。程式任務要先有某一項手動任務才能做，而且那一項不需要人時，agent SHALL 在 worktree 裡先做那一項。

合併有衝突時，那個 agent SHALL 自己解，兩邊的行為都保留，並在回報裡寫出解了哪些。兩邊的要求相反時，它 SHALL 先停下來問。

#### Scenario: 在 worktree 做完一個變更

- **WHEN** `add-login` 在 worktree 做完並回報，統籌者放行
- **THEN** 同一個 agent 接著合併、實測手動任務、跑完品質關卡，途中沒有停下來等；兩站都沒有必修時才回報第二次

#### Scenario: 合併有衝突

- **WHEN** `add-search` 合併時，和剛封存的 `add-login` 改到同一段文字，兩邊各加了一項
- **THEN** agent 兩項都留，重新跑受影響的測試，並在回報寫出這一處；它沒有停下來問


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 主資料夾一次只給一個變更

從合併回主資料夾（或在主資料夾開工）到封存提交為止，主資料夾 SHALL 只給一個變更用。

好幾個變更都在等時，統籌者 SHALL 先放行擋住最多其他變更的那一個；一樣多時照 `speclink plan` 的順序。

前一個變更封存後，後面的變更在開工前與合併前 SHALL 先跑 `speclink validate`，規格差異過期的先補上正式規格現在的原文。

主資料夾有不屬於這次範圍、又還沒提交的檔案時，統籌者與 agent SHALL NOT 提交、還原或暫存那些檔案。

- 它們全部是新增、還沒有用 `git add` 加進去的檔案，而且要合併的分支不會在同一個位置放檔案時，合併 SHALL 照常進行，那些檔案原封不動
- 有任何一個改到既有的檔案、已經用 `git add` 加進去，或和分支的檔案占同一個位置時，SHALL 當成擋住合併：統籌者告訴使用者是哪些檔案，並讓其他還在 worktree 的變更繼續。占同一個位置，包括同名，也包括一邊是檔案、另一邊是同名的資料夾；被 git 忽略的檔案也一樣

#### Scenario: 三個都在等合併

- **WHEN** `add-login`、`add-search`、`fix-export` 都做完、在等合併，`add-report` 與 `add-chart` 等 `add-search`
- **THEN** 統籌者先放行 `add-search`，它封存提交後才放行下一個

#### Scenario: 主資料夾有使用者正在寫的新提案

- **WHEN** 要合併 `add-search` 時，主資料夾有使用者還沒提交的新提案 `add-chart`，分支裡沒有同名的檔案
- **THEN** `add-search` 照常合併，統籌者沒有去問使用者；`add-chart` 的檔案內容沒有變，也沒有被提交

#### Scenario: 主資料夾有使用者改到一半的檔案

- **WHEN** 要合併 `add-search` 時，主資料夾的 `README.md` 有使用者還沒提交的修改
- **THEN** 統籌者說明是 `README.md` 擋住合併，沒有合併；那個檔案的內容沒有變，也沒有被提交

#### Scenario: 新增的檔案和分支同名

- **WHEN** 要合併 `add-search` 時，主資料夾有使用者新增、還沒提交的 `docs/search.md`，分支也新增了 `docs/search.md`
- **THEN** 統籌者說明是 `docs/search.md` 擋住合併，沒有合併；使用者的那一份內容沒有變


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 啟動就是授權統籌者代為決定流程

啟動這個技能，SHALL 當成使用者授權下面兩件事，而且只對統籌者自己開的 agent 有效：

- 統籌者回答 agent 對流程的提問，例如接著做哪一步、選哪一種做法
- 手動任務（`[M]`）由 agent 實測，通過就自己打勾，並寫下怎麼測、測到什麼

agent 要求執行指令、改檔案的權限視窗，以及信任資料夾的詢問，SHALL 由使用者自己按；統籌者 SHALL NOT 代按，也 SHALL NOT 用送字的方式回答。

第一次在一個資料夾開 Claude Code 時，它會問要不要信任這個資料夾。統籌者 SHALL 在開第一個 agent 之前檢查主資料夾有沒有信任過，SHALL NOT 改 Claude Code 的設定檔。沒有信任過時，它 SHALL 先告訴使用者要按這一次，只開一個 agent；使用者按過之後，才開其他的。

agent 測不到的手動任務 SHALL NOT 打勾，任務裡 SHALL 照實寫明沒有測哪一部分。

#### Scenario: agent 停在權限視窗

- **WHEN** 做 `add-login` 的 agent 停在「要不要允許執行這個指令」
- **THEN** 統籌者告訴使用者是哪一個終端機、它要做什麼；它沒有替使用者按，其他 agent 照常繼續

#### Scenario: 主資料夾還沒有信任過

- **WHEN** 統籌者在 `acme-web` 的 worktree 裡啟動，主資料夾 `/work/acme-web` 沒有信任過，第一波有 3 個變更
- **THEN** 它先說明要使用者在哪一個終端機按信任，只開第一個 agent；使用者按過之後，才開另外 2 個

#### Scenario: 測不到的手動任務

- **WHEN** `fix-export` 有一項手動任務要在 Windows 上確認，電腦是 Mac
- **THEN** 那一項沒有打勾，任務裡寫明沒有在 Windows 測過，統籌者把它交給使用者決定


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 必修與建議都修完才蓋章

品質關卡找到的必修與建議，agent SHALL 全部修，修到兩站都沒有必修為止，不必每一輪停下來問。修正要改規格、設計或任務時，SHALL 一起更新變更的文件。只剩建議時，agent SHALL 修完再跑一輪；那一輪如果又只有建議，SHALL 留著並列在回報裡。

修正動到手動任務測過的行為時，agent SHALL 重測那一部分，並更新任務裡的測法。

只有規格的要求互相矛盾，或同一個地方連續三次被自己的修正帶出新問題時，agent SHALL 中途停下來回報，並附上建議的做法。

#### Scenario: 第一輪有必修與建議

- **WHEN** 第一輪找到 3 個必修與 2 個建議
- **THEN** agent 修完 5 個再跑下一輪，沒有先停下來問

#### Scenario: 修正動到測過的行為

- **WHEN** `add-login` 的手動任務已經測過並打勾，品質關卡的一個修正改了登入失敗時的畫面
- **THEN** agent 重測登入失敗的那一部分，任務寫的是修正之後的測法與結果


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 放行前看實際的結果

統籌者 SHALL 依實際的狀態決定要不要放行，SHALL NOT 只憑 agent 的回報。

放行封存之前，它 SHALL 確認：

- 成果和討論的結論一致，沒有改到結論說不動的地方
- 屬於這個變更的檔案都提交了，或都在這次要提交的清單裡
- 最後一次修正之後，受影響的測試跑過
- 手動任務寫了怎麼測的，而且是在最後一次動到它的修正之後測的

封存並提交之後，它 SHALL 再看一次：提交在本機、變更的檔案沒有漏掉，才關掉 agent。

每一次放行或關掉之前，有一項不成立時，SHALL 交回同一個 agent 處理，再重看一次。

#### Scenario: 改到結論說不動的地方

- **WHEN** 討論的結論寫「匯出的格式不變」，做 `add-report` 的 agent 回報完成，但它的改動改了匯出的格式
- **THEN** 統籌者不放行封存，把這一點交回那個 agent 修正

#### Scenario: 漏了一個檔案

- **WHEN** agent 回報已經提交，而主資料夾還有一個它改過、沒有提交的檔案
- **THEN** 統籌者要它補提交，確認之後才關掉它


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 只在這幾種情況找使用者

統籌者 SHALL 只在下面的情況找使用者：

- 權限視窗、信任資料夾或作業系統的授權
- 要花錢的事
- 要求互相矛盾，或要刪減已經說好的內容
- 標了 `**Waits for**` 的刀
- agent 測不到的手動任務
- 主資料夾裡有不屬於這次範圍、又還沒提交的檔案，擋住合併
- 同一個變更的 agent 連續兩次出錯或自己結束
- 前一個統籌者留下、不是正在做的 agent，要不要接手

它 SHALL 以文字寫出問題與建議的做法，並在可以時送手機通知。它 SHALL NOT 用會讓終端機停住的選項視窗提問。

等使用者回答時，不受影響的變更 SHALL 繼續。已經合併、只差使用者決定的變更，SHALL 先蓋章並提交，讓出主資料夾。還有必修沒清掉時不蓋章，只在受影響的測試通過後提交；使用者回答後，兩站從第一輪重跑。

#### Scenario: 一個在等使用者，其他繼續

- **WHEN** `fix-export` 已經合併，品質關卡也過了，只剩一項 agent 測不到的手動任務；`add-login` 在等合併
- **THEN** `fix-export` 先蓋章並提交、不封存；`add-login` 接著合併；問題與建議寫在統籌者的對話裡

#### Scenario: 還有必修時讓出主資料夾

- **WHEN** `fix-export` 的品質關卡找到兩條互相矛盾的要求，停下來等使用者決定；`add-login` 在等合併
- **THEN** `fix-export` 提交但不蓋章、不封存；`add-login` 接著合併；使用者回答後，`fix-export` 重跑兩站，才蓋章與封存


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 等待時不佔住對話

統籌者等 agent 時，SHALL 在背景等一次、結束這一輪，由回報或下一個消息叫醒。它 SHALL NOT 在前景反覆等待，也 SHALL NOT 用固定間隔去查。

沒有 agent 在做，也沒有事情可以開始或放行時（剩下的都在等使用者、別人或範圍外的變更），它 SHALL 寫出結束的訊息並說明使用者傳一句話就會繼續。還留著一個等使用者回答的 agent 時，背景的等待 SHALL 照樣開著。這時 `/goal` 再叫它繼續，它 SHALL 只用一行回答在等什麼，不重讀狀態、不用工具，`/goal` 才會早點暫停。

#### Scenario: 等待途中使用者說話

- **WHEN** 3 個 agent 都在做，統籌者在等，使用者對它說「先不要做 add-chart」
- **THEN** 它馬上收到並照做，不必等任何一個 agent 做完

#### Scenario: 剩下的都在等使用者

- **WHEN** `add-login` 已經封存並提交，agent 都關了，只剩使用者還沒提交的提案 `add-chart`，`/goal` 又叫統籌者繼續
- **THEN** 它用一行回答在等 `add-chart` 提交，沒有再跑任何指令；`/goal` 暫停後，使用者說「add-chart 提交了」，它重讀狀態並把 `add-chart` 排進去


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 開的 agent 認得出來，做完就關

統籌者 SHALL 替自己與每個 agent 標記正在做的事：

| 終端機 | 標籤 |
| --- | --- |
| 統籌者自己 | `speclink.skill=herdr-speclink-lead`，與 `speclink-herd.task=<統籌什麼>`；沒有變更與討論的標籤 |
| 做變更的 agent | `speclink.change=<變更>` 與 `speclink.skill=<目前的技能>`，換到下一步時更新 |
| 寫提案的 agent | `speclink.discussion=<討論>` 與 `speclink.skill=speclink-propose` |

統籌者的終端機有 `herdr.space` 標籤時，開的 agent SHALL 帶同一個值，Herdr 才會在同一個 space 開分頁；沒有時 SHALL NOT 帶。

統籌者結束時，還在做的 agent SHALL 繼續。變更封存並提交後，統籌者 SHALL 關閉並移除做它的 agent。agent 出錯而且接不下去時，統籌者 SHALL 先關閉並移除它，才替同一個變更開新的。它 SHALL NOT 關閉或操作不是自己開的終端機；使用者同意接手的除外。

#### Scenario: 在 Speclink Herd 的左欄

- **WHEN** 統籌者在 Speclink Herd 裡替 `add-login` 與 `add-search` 開了 agent
- **THEN** 左欄這個專案下面有兩列，名稱分別是 `add-login` 與 `add-search`；統籌者那一列的名稱是它統籌的事

#### Scenario: 封存後

- **WHEN** `add-login` 封存並提交
- **THEN** 做它的 agent 從清單上消失，使用者自己開的終端機都還在

#### Scenario: agent 出錯

- **WHEN** 做 `add-login` 的 agent 因為連不上服務而停在出錯的狀態
- **THEN** 統籌者先叫它接著做；它接不下去時，統籌者關掉它再開一個，任何時候都只有一個 agent 在做 `add-login`


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 不推送也不安裝

統籌者與它開的 agent SHALL NOT 推送、發版、部署，或安裝到使用者正在用的程式。每個變更 SHALL 只在本機提交。

它開的 agent SHALL NOT 再用 `hc` 開別的 agent，也 SHALL NOT 對別的終端機送字；回報給統籌者除外。

#### Scenario: 全部做完

- **WHEN** 5 個變更都封存並提交
- **THEN** 遠端的分支沒有變，提交都在本機


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 結束時列出成果與剩下的事

統籌者 SHALL 在範圍內的事都做完，或剩下的都在等使用者、別人或範圍外的變更時，才結束。結束的訊息 SHALL 列出：

- `speclink plan` 裡這個範圍還剩下什麼；沒有剩下時照實寫沒有
- 每個封存的變更與它的 commit
- 在等使用者的事，與建議的做法
- 別人在做、在等範圍外的變更，或文件還沒提交的變更
- 沒有推送

範圍內的事都做完時，統籌者 SHALL 清掉自己的 `speclink.skill` 標籤；還有事在等使用者時 SHALL 留著。

#### Scenario: 全部封存

- **WHEN** 範圍是 2 個變更，都封存並提交了
- **THEN** 結束的訊息寫出兩個變更的名稱與各自的 commit、範圍內沒有剩下的變更、沒有推送；它的終端機不再有 `speclink.skill` 標籤


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 對話變長後規則仍然有效

技能的主檔 SHALL 不超過 17,500 個位元組，給 agent 的固定訊息 SHALL 放在同一個資料夾的其他檔案。

統籌者每一次被回報、通知或使用者的話叫醒時，SHALL 從 `speclink plan`、`hc` 與 git 重新讀出現在的狀態，SHALL NOT 依賴記得的進度。

#### Scenario: 對話壓縮過之後

- **WHEN** 統籌到一半，Claude Code 把前面的對話壓縮成摘要，接著 `add-login` 回報做完了
- **THEN** 統籌者仍依同一套順序放行，沒有替已經有 agent 的變更再開一個


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 技能不含任何專案的專屬內容

技能的主檔與固定訊息 SHALL NOT 寫出任何專案的名稱、路徑、測試指令或注意事項。專案自己的注意事項，SHALL 由統籌者開 agent 時從該專案的規則檔與使用者的話補上。

#### Scenario: 用在別的專案

- **WHEN** 使用者在一個只有前端的專案 `acme-web` 統籌
- **THEN** 開出來的 agent 收到的規則，沒有提到其他專案的檔案或指令


<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->

---
### Requirement: 安裝腳本裝好兩個技能

`node scripts/herdr/install-skill.mjs` SHALL 把 `herdr-speclink` 與 `herdr-speclink-lead` 都複製到 Claude Code 的個人技能資料夾。`CLAUDE_CONFIG_DIR` 有值時 SHALL 用它底下的 `skills`，否則用 `~/.claude/skills`。

每個技能 SHALL 印出一行：已安裝、已更新或已是最新，以及它的資料夾。資料夾裡任何一個檔案的內容或有無和來源不同時，SHALL 算不是最新。成功時 exit code 是 0。

腳本 SHALL NOT 動其他技能的資料夾。

#### Scenario: 第一次安裝

- **WHEN** 個人技能資料夾裡只有使用者自己的 `my-notes`，使用者執行腳本
- **THEN** 多了 `herdr-speclink` 與 `herdr-speclink-lead` 兩個資料夾，印出兩行「已安裝」；`my-notes` 沒有變

#### Scenario: 只有固定訊息改了

- **WHEN** 兩個技能都裝過，新版只改了 `herdr-speclink-lead` 的一份固定訊息，使用者再執行一次
- **THEN** `herdr-speclink` 寫「已是最新」，`herdr-speclink-lead` 寫「已更新」，那份訊息換成新的

#### Scenario: 用了別的設定資料夾

- **WHEN** `CLAUDE_CONFIG_DIR` 是 `/work/claude`，使用者執行腳本
- **THEN** 兩個技能在 `/work/claude/skills` 裡，`~/.claude/skills` 沒有變

<!-- @trace
source: add-herdr-lead-skill
updated: 2026-12-26T10:15:13+08:00
-->