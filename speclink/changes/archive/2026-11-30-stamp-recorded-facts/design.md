## Context

一枚章住在變更 metadata 的六個鍵（`<prefix>_at`、`_by`、`_with`、`_tasks_total`、`_scope`、`_commit`，`<prefix>` 是 `reviewed` 或 `verified`），另有不隨章清除的 `<prefix>_rounds`。蓋章時引擎先刪工單、再寫這些鍵，所以工單裡的事實（最後一輪留著幾條必修的發現、Scope 聯集裡哪些檔已經不在）在蓋章之後就查不到了。

目前的行為（都在 speclink-core 的 quality/station 模組與 speclink-cli 的 station 動詞）：

- 蓋章守門數出最後一輪非 SUGGESTION 的發現數，只用來決定要不要拒絕，不寫進章。
- 本機蓋章把 Scope 聯集分成「還在工作目錄」與「已經不在」兩組，只替前一組算指紋，後一組直接丟掉。遠端與內嵌由呼叫端宣告 `missing`，引擎檢查「提供的指紋 ∪ missing ＝ Scope 聯集」之後同樣丟掉。
- `<prefix>_at` 寫的是 RFC 3339 的完整時間，但 metadata 的讀取在正規化時把它截成日期，所以每一個輸出點只拿得到 `YYYY-MM-DD`。
- CLI 的兩條蓋章路徑（本機、連到遠端）都直接讀 `git rev-parse HEAD` 交給引擎。正式規格 review-station「蓋章記錄程式碼的 commit」與 verify-station 的對應需求明文要求這個行為。

讀章的人是內嵌引擎的宿主：它在執行前掛鉤裡用 `show --json --detail` 讀章，和正式分支比對。來源是討論 embedded-host-needs-12 的第一刀。

## Goals / Non-Goals

**Goals:**

- 章記下蓋章時殘留的必修發現數，讀的人能分辨帶保留的章。
- 章記下蓋章時已經不在的檔，讀的人能確認刪除。
- 輸出帶時間的蓋章時間，同一天的兩個章排得出先後。
- 章的 `commit` 一出現，就代表那個 commit 上 Scope 聯集的內容等於蓋章時的內容。
- 三種形態（本機、連到遠端、內嵌）對相同的資料輸出相同的關卡物件。

**Non-Goals:**

- 不改 `stampedAt` 的格式：它維持日期，正式規格與 Desktop 都照日期讀。
- 不另外記「是否用了 `--accept`」的布林值：殘留數大於 0 已經回答；殘留數是 0 時帶不帶 `--accept` 沒有差別。
- 不採「commit 照記、另加一個內容一致的旗標」：那要多一個 metadata 鍵、一個連線協定參數與一個內嵌的 stdin 欄位，讀的人還要兩個欄位一起看。
- 不把已經不在的檔放進 `scope`（雜湊留空）：凍結判定逐筆比對 `scope`，每個讀取端都要多判斷一次。
- 凍結判定不檢查 `missing` 的檔是否又出現。
- `change landed` 的程式不改：回報落地時沒有對應的檔案範圍可以比，只在文件寫明它是人回報的值。
- 不回填這次變更之前蓋的章：舊章沒有新記錄，新鍵不出現。
- 不改內嵌蓋章的 stdin 形狀（`scope`、`missing`、`headCommit` 照舊）。
- Desktop 的畫面不改，不在章上標示「帶保留」。

## Decisions

### 章多記殘留的必修發現數

蓋章守門已經算出這個數字（最後一輪 severity 不是 SUGGESTION 的發現數，含行尾帶 `(accepted)` 的行）。把它放進守門的結果，寫章時多寫一個鍵 `<prefix>_outstanding`，值是十進位的非負整數。每次蓋章都寫：乾淨的章是 `0`，帶 `--accept` 而且真的有殘留時大於 0。

這個鍵加入「章的鍵組」（現在的六個鍵變成八個，另一個是下一項的 `<prefix>_missing`），所以清章的每一條既有路徑一併清掉它，重蓋時先移除再寫、不留重複的鍵。`<prefix>_rounds` 照舊不在鍵組裡。

讀取：metadata 多兩個選填的整數欄位（審查、驗證各一）。值不是非負整數時，metadata 視為無法解析，和 `<prefix>_rounds`、`<prefix>_tasks_total` 的既有處理相同。關卡狀態多一個選填的 `outstanding`；`show --json` 與 `list --json --detail` 的已蓋章關卡在有記錄時輸出它。

替代方案：另記布林值 `accepted`。否決，理由見 Non-Goals。

### 章多記蓋章時已經不在的檔

寫章時多寫一個清單鍵 `<prefix>_missing`，每行一條路徑（`  - <path>`，路徑走 `yaml_scalar` 跳脫），順序是 Scope 聯集正規化之後的順序（`\` 換成 `/`、去重、排序）。清單是空的時候不寫這個鍵。

- 本機蓋章：寫入「在 Scope 聯集裡、呼叫端的存在性判定回報不在」的路徑，也就是現在被丟掉的那一組。
- 遠端與內嵌的蓋章（指紋由呼叫端提供的那個入口）：寫入呼叫端宣告的 `missing`，經過既有的檢查之後的那一份。

讀取：metadata 多兩個清單欄位，缺席讀作空。關卡狀態多一個清單 `missing`。只有 `show --json --detail` 輸出它，而且至少有一條時才出現；`show --json` 與 `list --json --detail` 不輸出，和 `scope` 同一條規則。凍結判定不看它。

替代方案：放進 `scope` 並把雜湊留空。否決，理由見 Non-Goals。

### 輸出帶時間的蓋章時間

metadata 正規化時，`<prefix>_at` 的值若能解析成 RFC 3339，先把原樣留在一個不序列化的欄位，再照舊截成日期。關卡狀態多一個選填的 `stamped_at_time`，輸出鍵是 `stampedAtTime`，值是 metadata 的原樣（引擎寫的是帶本機時區、到秒的 RFC 3339）。metadata 只有日期時這個鍵不出現。它出現在 `show --json` 與 `list --json --detail` 的已蓋章關卡。

`stampedAt` 不動。替代方案是直接把 `stampedAt` 改成帶時間；否決，理由見 Non-Goals。

### CLI 只在 Scope 聯集的內容和 HEAD 一致時提供 commit

引擎不讀 git 的規則不變：commit 仍然是呼叫端給的輸入。改的是 CLI 收集這個事實的方式。在 speclink-core 既有的 `head_commit` 旁邊加一個函式（兩者都是「呼叫端收集本機事實」用的工具），輸入是 checkout 的根目錄、還在工作目錄的路徑與已經不在的路徑，回傳「可以記的 commit」或沒有。判定：

1. 讀不到 `HEAD` → 沒有。
2. 對全部路徑執行 `git diff --quiet HEAD -- <路徑>`。有差異 → 沒有。這一步抓到已追蹤檔的未提交修改，以及一般情況下「已經不在工作目錄、但 `HEAD` 上還在」的檔。
3. 對還在工作目錄的路徑執行 `git ls-tree -r --name-only -z HEAD -- <路徑>`，結果必須列出每一條。少任何一條 → 沒有。這一步抓到未追蹤的檔與被忽略的檔（它們不在 `HEAD` 的樹裡，第 2 步看不到）。
4. 對還在工作目錄的路徑執行 `git ls-files -v -z -- <路徑>`，每一筆的標記必須是 `H`。帶 assume-unchanged 或 skip-worktree 標記的檔 → 沒有：git 不看這種檔，第 2 步看不到它在本機的修改。
5. 對已經不在工作目錄的路徑執行 `git ls-tree -r --name-only -z HEAD -- <路徑>`，結果必須是空的。列出任何一條 → 沒有。這一步抓到第 2 步看不到的兩種情況：sparse checkout 排除在工作目錄外、但 `HEAD` 上還在的檔，以及 Scope 寫成目錄的路徑（它不是檔，被歸到這一組）。
6. 任何一個 git 指令執行失敗 → 沒有。

路徑一律以字面比對（git 的 `--literal-pathspecs`），並放在 `--` 之後，Scope 裡的特殊字元不會被當成萬用字元或旗標。路徑多時分批呼叫（每批 200 條），避免超過 Windows 的命令列長度上限。`-z` 讓輸出不受路徑引號規則影響。

CLI 的本機蓋章在呼叫引擎之前先讀工單、算出 Scope 聯集並照存在性分成兩組（連到遠端的那條路徑已經這樣做），再呼叫上面的函式。工單讀不到時不提供 commit，由引擎的蓋章回報找不到工單。

行尾：`git diff` 對只差 CRLF 的檔案照 git 自己的正規化設定判定，指紋的算法也把 CRLF 換成 LF，兩邊對「內容相同」的判定方向一致。

替代方案：commit 照記、另加「內容一致」的旗標。否決，理由見 Non-Goals。

### 連線協定的關卡狀態多三個選填欄位

連線協定的關卡狀態型別多 `outstanding`（整數）、`stampedAtTime`（字串）、`missing`（字串陣列），全部選填、缺席時不序列化。`missing` 和 `scope` 一樣只在單筆變更的回應出現。宿主套件的 HTTP 入口從引擎的關卡狀態回填；用戶端的轉換函式把它們帶回引擎的關卡狀態，所以連到遠端的 CLI 和本機走同一支輸出函式。舊版 Server 不送這些欄位時，鍵不出現、指令不失敗。

唯一的實作落點是引擎的關卡狀態與它的三個 JSON 形狀函式；本機、連到遠端與內嵌都經過它們，不另寫一套。Desktop 只有建構這個型別的地方要補上新欄位，畫面不讀它們。

### 文件同步與 stampedAt 範例修正

動詞參考文件與 SDK 文件（中英兩版）一起改，內容見 Implementation Contract。動詞參考文件裡關卡物件的範例現在把 `stampedAt` 寫成帶時間的值，和實際輸出不符；同一批改成日期，並在範例加上 `stampedAtTime`。

## Implementation Contract

**行為**

- `speclink review stamp <change>` 與 `speclink verify stamp <change>` 成功後，變更的 metadata 多一行 `<prefix>_outstanding: <N>`；Scope 聯集裡有已經不在的檔時，多一個 `<prefix>_missing` 清單。stdout、stderr 與 exit code 和現在逐位元相同。
- CLI 蓋章時，Scope 聯集的內容和 `HEAD` 不一致就不寫 `<prefix>_commit`；一致時寫入完整的 `HEAD`。不是 git checkout 時照舊不寫。
- 守門失敗的蓋章零寫入，新鍵也不寫。
- 清章的每一條既有路徑（重開工單、流程切換清驗證章等）一併清掉 `<prefix>_outstanding` 與 `<prefix>_missing`。

**資料形狀**

已蓋章關卡的 JSON（鍵照字母排序；新鍵以外的規則不變）：

| 鍵 | 型別 | 出現在 | 什麼時候出現 |
| --- | --- | --- | --- |
| `outstanding` | 整數 | `show --json`、`list --json --detail` | 章有這個記錄時 |
| `stampedAtTime` | 字串（RFC 3339） | `show --json`、`list --json --detail` | metadata 的蓋章時間帶時間時 |
| `missing` | 字串陣列 | `show --json --detail` | 章記下至少一條時 |

例：最後一輪留 2 條 WARNING、`src/old.rs` 已刪除、工作目錄有未提交的修改，執行 `speclink review stamp demo --accept` 之後，`speclink show demo --json --detail` 的 `review` 是

```json
{
  "missing": ["src/old.rs"],
  "outstanding": 2,
  "rounds": 2,
  "scope": [{ "hash": "3f9a…", "path": "src/a.rs" }],
  "stampedAt": "2026-11-30",
  "stampedAtTime": "2026-11-30T10:15:00+08:00",
  "state": "stamped",
  "tasksTotal": 5
}
```

沒有 `commit`。同一個章在 `show demo --json` 沒有 `missing` 與 `scope`。

metadata 的寫法：

```yaml
reviewed_outstanding: 2
reviewed_missing:
  - src/old.rs
```

連線協定的關卡狀態：`outstanding`、`stampedAtTime`、`missing` 三個選填欄位，camelCase。

**失敗模式**

- `<prefix>_outstanding` 的值不是非負整數：metadata 視為無法解析，讀取端照既有的壞 metadata 行為處理；蓋章以非零 exit code 拒絕且零寫入。
- git 的一致性檢查執行失敗：不提供 commit，蓋章照常，沒有警告訊息。
- 寫出的章讀不回來（Scope 的路徑帶 YAML 帶不了的字，例如開頭是 `]`）：蓋章以非零 exit code 拒絕且零寫入，工單保留。寫章前先解析一次要寫的 metadata，不讓「工單已刪、metadata 壞掉」的狀態出現。
- 舊版 Server：新鍵不出現，指令不失敗。

**驗收**

- speclink-core 的 station 單元測試：乾淨的章記 0、`--accept` 記殘留數、本機蓋章記下已經不在的檔、指紋由呼叫端提供的蓋章記下宣告的 `missing`、清章清掉新鍵、守門失敗零寫入、重蓋不留重複鍵。
- speclink-core 的 metadata 單元測試：帶時間的 `<prefix>_at` 讀成日期並留下原樣；只有日期時沒有原樣；壞的 `<prefix>_outstanding` 讀不成。
- 一致性判定的單元測試（暫存的 git repo）：內容一致回 `HEAD`；已追蹤檔有修改、有未追蹤的檔、有被忽略的檔、已刪除的檔在 `HEAD` 上還在、不是 git checkout，各回沒有；帶 assume-unchanged 或 skip-worktree 標記的檔在本機改過、被排除在工作目錄外的檔在 `HEAD` 上還在、已不在那一組裡有目錄，也各回沒有。
- speclink-cli 的整合測試（review_verbs、verify_verbs）：兩種情況下 metadata 有沒有 `<prefix>_commit`，以及 `show --json --detail` 的三個新鍵。
- 連線協定的序列化測試與宿主套件的 station_wire 測試：新欄位選填、缺席時不序列化、舊回應照常解析。
- 遠端對照測試（remote_verb_parity）仍然通過：本機與連到遠端的 `show --json --detail` 相同。
- Node SDK 的 host 測試：`dispatch` 的蓋章之後，`show --json --detail` 帶 `outstanding` 與宣告的 `missing`。
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（文件的中英對照與詞彙守門）。

**範圍**

- 範圍內：兩個關卡的蓋章寫入、metadata 讀取、關卡的三個 JSON 形狀、CLI 收集 commit 的方式、連線協定與它的兩端、兩份文件的中英兩版。
- 範圍外：`show` 讀已封存的變更與任務數（第二刀）、archive 技能（第三刀）、執行前掛鉤的回答（第四刀）、Desktop 的畫面、`change landed` 的程式、內嵌蓋章的 stdin 形狀。

## Risks / Trade-offs

- [回歸對照] 關卡物件多了鍵，render golden 與 CLI 測試裡比對整個物件的斷言會紅 → 同批更新 golden，並在測試裡保留「不帶新記錄的舊章輸出不變」的一條。
- [語意改變] 先跑品質關卡再 commit 的流程，新章沒有 `commit`；讀 `commit` 的既有工具可能把「沒有」當成資料缺漏 → 文件寫明「沒有 commit」的意思；舊章的 `commit` 語意不變也寫明。
- [舊章分不出來] 讀的人無法從輸出判斷一個有 `commit` 的章是新規則還是舊規則蓋的 → 有 `outstanding` 的章一定是新規則蓋的，文件寫明用它區分。
- [跨平台] Windows 的命令列長度、路徑分隔與引號 → 路徑分批、一律用 `/`、`-z` 輸出、字面比對；測試在三個平台的 CI 都跑。
- [效能] 每次 CLI 蓋章多兩種 git 呼叫 → 蓋章是低頻操作，Scope 通常是幾十個檔。
- [git 不看的檔] 帶 assume-unchanged 或 skip-worktree 標記的檔即使內容沒變也判定為不一致、不記 commit → 寧可少記：git 的差異比對看不到這種檔的修改，無從證明內容相同。
- [被忽略的檔在 Scope 裡] 這種檔不在 `HEAD`，判定為不一致、不記 commit → 這是正確的結果：沒有 commit 含有它的內容。
- [連到舊版 Server] 新版 CLI 宣告的 `missing` 與殘留數由 Server 端的引擎決定寫不寫；舊版 Server 不寫 → 新鍵不出現，行為和升級前相同。
