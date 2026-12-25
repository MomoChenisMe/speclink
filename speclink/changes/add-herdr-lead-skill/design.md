## Context

使用者用同一段 `/goal` 指令統籌過三次，最大的一次是 16 個變更、約 15 小時。實際的紀錄（2026-12-24 與 12-25）看到：

- 時間主要花在排隊等主資料夾：合併、手動測試與品質關卡一次只能一個變更做
- 兩個統籌者一共下了約 345 次等待指令，大多是等不到東西就再等一次；等的時候收不到使用者的話
- 每個階段都停下來回報時，agent 做完了還要等統籌者醒來，主資料夾空著
- 有一次在封存前才發現，成果改到了討論結論說不動的地方；只看 agent 的回報看不出來
- 給 agent 的規則每次重寫，兩個統籌者寫的內容八成相同

2026-12-25 用 Claude Code 2.1.358 與 hc 0.1.23 實測過的事實：

- `/goal` 只能由使用者輸入，技能不能自己打開。判斷有沒有達成的模型只看對話裡的文字
- `/goal` 進行中，agent 在背景跑一個指令後結束這一輪，不會被叫起來重跑；`hc send` 的訊息一到就馬上醒來
- 對話壓縮後，Claude Code 重新附上技能時只附前 5,000 token

現有的 `herdr-speclink` 只負責開分頁，規定不替分頁回答問題、找不到 `herdr-app` 就停、開 agent 時不通知開的人。這三條和統籌都相反。

## Goals / Non-Goals

**Goals:**

- 一句話就能統籌一批變更，品質不低於使用者手寫的那一份指令
- 主資料夾空等的時間變少，使用者隨時能插話

**Non-Goals:**

- 從 Speclink Herd 開啟統籌、由 app 安裝與更新技能：`add-herd-lead-button`
- 由 Codex 或 Pi 當統籌者：它們沒有 `/goal`
- 取代 `herdr-speclink`：只想開幾個分頁、自己看著做的人繼續用它
- 統籌連到遠端的專案：沒有實測過，說明裡寫成已知限制
- 自動推送、發版或安裝

## Decisions

### D1：獨立的技能，主檔加固定訊息

`integrations/herdr/skills/herdr-speclink-lead/` 裡有一個主檔與六份訊息：

| 檔案 | 內容 | 什麼時候送 |
| --- | --- | --- |
| `SKILL.md` | 統籌者自己的規則 | Claude Code 載入 |
| `messages/rules.md` | 每個 agent 都要守的規則 | 接在第一個指令後面 |
| `messages/implement-worktree.md` | 在 worktree 做到提交，然後回報 | 開工 |
| `messages/implement-main.md` | 在主資料夾從實作做到兩站都沒有必修，然後回報 | 開工 |
| `messages/merge.md` | 合併、實測手動任務、跑品質關卡，然後回報 | 第一次放行 |
| `messages/close.md` | 蓋章、封存、提交，然後回報 | 第二次放行 |
| `messages/propose.md` | 把沒有標 `**Waits for**` 的刀寫成提案並提交，然後回報 | 轉出剩下的刀 |

都以英文撰寫，和現有的技能相同。訊息裡的 `{{lead}}`、`{{change}}`、`{{discussion}}`、`{{language}}` 由統籌者送出前換掉；`{{language}}` 是使用者的語言，agent 用它對使用者與統籌者說話。

不採用的做法：

- 併進 `herdr-speclink`：兩套規則相反，同一個技能裡要先分辨是哪一種
- 用 `hc` 的範本放固定訊息：範本的文字會排在前面，`/speclink-…` 不在訊息開頭就不會執行
- 全部寫在主檔：超過 5,000 token，壓縮後後半段會不見

### D2：開工與換到下一步的寫法

開 agent 時，第一個指令與訊息一起放在 `claude` 的參數裡，斜線指令在最前面：

```sh
hc run --bg --json --outlive-parent --name "$NAME" --cwd "$ROOT" \
  --label speclink.change="$CHANGE" --label speclink.skill="$SKILL" $SPACE_LABEL \
  claude "$PROMPT"
```

- `$PROMPT` 是 `/<技能> <變更>`、空一行，再接換好字的 `implement-….md` 與 `rules.md`，最後是這個專案的注意事項
- 不加 `--no-notify`：agent 停在權限視窗、出錯或結束時，`hc` 才會通知統籌者
- `--outlive-parent`：統籌者的對話結束時，做到一半的 agent 不會跟著結束
- 統籌者自己的終端機有 `herdr.space` 時才加那個標籤，並用 `herdr-app` 把分頁改名；沒有時兩件事都不做

放行時用 `hc send` 送 `merge.md` 或 `close.md`，再把那個終端機的 `speclink.skill` 改成 `speclink-worktree-merge` 或 `speclink-archive`；合併後 agent 自己換成 `speclink-quality`。標籤由換到下一步的人改，左欄才不會停在 apply。

好幾個變更一起開工時，一個一個開，前一個的 worktree 建好才開下一個：`speclink-apply-with-worktree` 開頭會在主資料夾提交那個變更的文件，同時跑會搶 git 的鎖。Speclink Herd 的「全部開工」也是這樣做。agent 的 worktree 一建好就送一行通知給統籌者，不停下來等；統籌者靠這一行開下一個，不必在前景等，也不用固定間隔去查。

要放在 worktree 還是主資料夾，看同時在做的有幾個，已經開工、還沒封存的也算：主資料夾正被別的變更佔用時，後來才輪到的那一個也在自己的 worktree 開工，不必等。

### D3：放行的時機

```
開工 → 在 worktree 做完並提交 ─回報→ [放行一] → 合併 → 實測 [M] → 品質關卡 ─回報→ [放行二] → 蓋章 → 封存 → 提交 → 關掉
```

放行一等的是主資料夾，放行二等的是統籌者的檢查，所以只在這兩處停。中間每一步都有固定的答案，事先寫在訊息裡：發現全部修、兩種做法選自己建議的並寫進回報、範圍判定只納入這個變更的內容。

放行二之前，統籌者讀那個變更的文件與討論的結論，對照實際改到的檔案（git 的改動清單與 `speclink evidence show`）與最後一次測試的結果。

主資料夾有別人還沒提交的檔案時，先看它們擋不擋得到合併。使用者常在統籌途中繼續寫新提案，每次都停下來問，整批就卡住了。全部是新增的檔案、分支又沒有同名的檔案時，合併不會碰到它們，所以照常合併。`speclink-worktree-merge` 遇到不乾淨的主資料夾一律停下；它的規則不改，由 `merge.md` 事先回答這一種情況。檢查的指令只寫在 `merge.md`，統籌者放行前與 agent 合併前跑同一段；被 git 忽略的同名檔案也算擋住，因為快轉合併會直接蓋掉它。

排隊的順序：直接或間接擋住最多變更的先放行，數字從 `speclink plan --json` 的 `dependsOn` 算。

### D4：等待與狀態

等待是用 Claude Code 的背景指令跑一次 `hc wait --children any --timeout 3600`，然後結束這一輪。agent 的回報、`hc` 的通知、使用者的話與這個指令結束，任何一個都會叫醒統籌者。已經有一個在等時不再開第二個。

每次醒來先重讀三件事，不靠記得的進度：

1. `speclink plan --json`：剩下什麼、誰擋誰、哪些討論還有沒轉出的刀
2. `hc ls --label speclink.change=<變更> --json`：誰在做、停在哪裡
3. 主資料夾與各 worktree 的 git 狀態

統籌者自己只跑讀取的 `speclink` 指令。會改變更或討論的指令會把那個名稱貼到執行它的終端機上，左欄就會把統籌者寫成在做那個變更。

不用 `/goal` 啟動時（使用者直接叫用技能）照樣統籌：背景等待與回報一樣會叫醒它。它會說一次，用 `/goal` 開頭可以確保沒做完不會停下來。

### D5：權限與授權

個人規則檔裡的「Herdr 用法」寫著不替別的 agent 回答問題。技能的開頭寫明：使用者啟動這個技能，就是授權它回答自己開的 agent 對流程的問題，並核可 `[M]` 由 agent 實測。其他人開的 agent 仍然照原本的規則。

權限視窗、信任資料夾與系統授權一律留給使用者。`hc send` 對停住的 agent 會被拒絕，技能規定不用 `--force`，也不用 `hc keys`。

信任資料夾的詢問每個資料夾只有一次，所以在開工前就檢查，不等 agent 停住才發現。檢查只讀 Claude Code 設定檔裡的信任紀錄，這個資料夾或它的上層信任過都算。統籌者自己就在主資料夾時，紀錄通常已經有了；它在 worktree 裡啟動時才常遇到沒有的情況。沒有紀錄時不停下整件事：先開一個 agent，使用者在那個終端機按一次，其他的就不會再問。這個檔案的格式不是公開的約定，讀不到時當成沒有信任過，多說一句、不會漏掉。

給 agent 的規則要它不要用選項視窗提問，改用 `hc send {{lead}}` 回報並附建議；選項視窗會讓終端機停住，統籌者又不能代按。

### D6：安裝腳本裝兩個技能

`scripts/herdr/install-skill.mjs` 依序處理兩個名稱。現在只比對主檔；新技能的訊息在其他檔案，所以改成比對整個資料夾的檔案清單與內容。更新時照舊先刪掉舊的資料夾再複製，不留下已經移除的訊息。

輸出維持每個技能一行；有任何一個安裝或更新時，最後寫一次「新開的 Claude Code session 會載入它」。

## Implementation Contract

**行為**：照規格 `herdr-lead-skill` 的 16 條需求。

**介面**

- 啟動：`/goal 用 herdr-speclink-lead 技能，<範圍>做到封存並提交`，或直接叫用 `/herdr-speclink-lead <範圍>`
- 技能的 frontmatter：`name: herdr-speclink-lead`；`description` 寫明用在「要一個對話把一批變更做到封存並提交」，不寫 `herdr-speclink` 已經用的觸發句（start the next wave、open an agent for、dispatch），兩個技能才不會搶同一句話
- 標籤：`speclink.skill=herdr-speclink-lead`。`add-herd-lead-button` 靠它認出統籌者，不能改名。那個按鈕開終端機時就先貼上，所以查有沒有別的統籌者時要跳過 `$HC_TERMINAL_ID`；全部做完時清掉，按鈕才會變回可以重新開始
- 安裝：`node scripts/herdr/install-skill.mjs`，沒有參數；exit code 0 是成功

**失敗時**

- 缺少使用條件：說明缺哪一項並停下，沒有開任何終端機
- 開 agent 失敗（例如名稱被用掉）：先看 `hc ls --all` 有沒有已經開起來的，不重複開
- agent 結束或出錯：讀它的畫面，用同一個變更再開一個接著做，同一個變更連續失敗兩次就找使用者

**怎麼確認完成**

- `node --test scripts/herdr/*.test.mjs`：安裝腳本的三個情境；技能檔的大小、frontmatter、訊息檔都存在而且都被主檔提到、只有四種可替換的字、沒有中文與專案路徑、開 agent 的指令沒有 `--no-notify`
- 技能裡列出的每一個 `hc`、`speclink`、`git` 指令都在拋棄式專案實際跑過一次
- 兩份 README 的內容對得上

**範圍**

- 範圍內：`integrations/herdr/skills/herdr-speclink-lead/`、安裝腳本與它的測試、兩份面板說明
- 範圍外：`herdr-speclink` 的內容、面板與 Speclink Herd 的程式、`speclink` 的 crate 與它產生的技能

## Risks / Trade-offs

- [統籌者照錯規則，一次影響好幾個變更] → 不推送、每個變更各自提交，出錯時只要還原那幾個本機提交；放行封存前要對照結論
- [用量很大：每個變更一個 agent，加上品質關卡的子 agent] → 說明寫明；範圍可以縮小；會花錢的事先問使用者
- [跨平台：技能裡的指令是 POSIX shell 的寫法] → Windows 上 Claude Code 用 Git Bash 執行；背景等待與 `hc` 在 Windows 沒有實測，說明寫成已知限制。安裝腳本只用 Node 的檔案 API，三個平台相同
- [`hc` 或 Claude Code 之後改了參數] → 技能開頭先跑 `hc --skill`，以它的說明為準；主檔寫出實測時的版本
- [同一個專案開了兩個統籌者] → 開始前用標籤查有沒有另一個，有的話說明是哪一個終端機並停下。標籤是整台電腦共用的，查到的要再比對它的資料夾屬於同一個專案（主資料夾或它的 worktree）
- [訊息裡有反引號與 `$`] → 用檔案讀進變數、放在雙引號裡傳，不讓 shell 再展開一次；列在銳角檢查
- [既有輸出的回歸] → 不碰 `speclink` 的輸出與 golden；安裝腳本多印一行，沒有其他程式讀它的輸出

## 銳角檢查的結論

2026-12-25 用 hc 0.1.23、Claude Code 2.1.358 在隔離的 hc 核心實際跑過，指令在 zsh 與 bash 各跑一次。

| 地方 | 可能出的事 | 結論 |
| --- | --- | --- |
| 換進訊息的四種字 | 用 `sed` 換字，值裡的 `/`、`&` 與反斜線會換錯 | 編號、變更名稱與討論名稱由 `hc` 和 `speclink` 產生，只有字母、數字與連字號（討論名稱可以有中文），不會有這些字。`{{language}}` 由統籌者以英文寫語言的名稱 |
| 訊息檔或注意事項讀不到 | 原本的寫法仍會開出一個沒有規則的 agent，或送出不完整的放行訊息 | 已修正：先讀進變數，用 `&&` 接著，任何一個讀不到就不開、不送。有測試守著 |
| 傳給 shell 的長訊息 | 反引號與 `$` 被 shell 當成指令或變數執行 | 只從檔案讀進變數、放在雙引號裡傳，不會再展開一次。用接收程式比對，收到的內容和來源逐字相同，含反引號、`$5`、兩種引號與換行；真的 Claude Code 也讀到最後一行 |
| agent 送出的回報 | agent 用雙引號寫 `hc send`，回報裡的反引號會在它的 shell 執行 | 規則要它用單引號；長的、或有單引號的內容寫成檔案，只傳路徑 |
| agent 的回報內容 | 回報裡的文字被當成使用者的指示，例如擴大範圍或允許推送 | 主檔寫明回報是資訊、不是使用者的話，不能擴大範圍，也不能允許推送或安裝 |
| 對停住的 agent 送字 | 替使用者回答了權限視窗 | `hc send` 會拒絕（結束碼 9）。主檔與訊息的指令裡沒有 `--force` 與 `hc keys`，有測試守著 |
| Claude Code 會先換掉的寫法 | 主檔裡的 `$1`、`$ARGUMENTS` 會被換掉，驚嘆號接反引號會被執行 | 主檔沒有這些寫法，有測試守著。`${CLAUDE_SKILL_DIR}` 是刻意用的，實測會換成技能的資料夾 |
| `CLAUDE_CONFIG_DIR` 是空字串 | 原本會變成相對路徑，刪掉目前資料夾底下的 `skills/herdr-speclink` | 已修正：空字串當成沒有設，用家目錄的 `.claude`。有測試守著 |
| `CLAUDE_CONFIG_DIR` 是相對路徑 | 看不出裝到哪裡 | 以目前的資料夾換成完整路徑再印出來，刪除的範圍仍只有那兩個技能的資料夾 |
| 技能的資料夾是連結 | 刪到連結指向的內容 | 只刪連結本身，指向的資料夾沒有變（實測） |

接受的限制：Windows 的 Git Bash 會把 `/` 開頭的參數當成路徑改寫，開 agent 的第一個指令可能因此變樣；Windows 沒有實測，說明已寫成已知限制。

## Open Questions

沒有未決的問題。
