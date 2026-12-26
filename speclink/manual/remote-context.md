---
title: remote 模式的規格投影
section: Remote 模式
order: 490
keywords: [投影, context, refresh, stale, 唯讀, gitignore, 開工前檢查, 換變更, 換 server]
sources: [context-projection]
generated: 2026-12-26T20:55:37+08:00
---
# remote 模式的規格投影

remote 模式的正式規格在 server 上。為了讓 AI 工具在本機讀得到規格，Speclink 會把 server 的內容投影成一份唯讀的本機副本。這一頁說明投影放在哪裡、什麼時候更新、哪些情況會被拒絕，以及開工前檢查看哪些東西。本地模式不會建立投影。

## 投影長什麼樣

投影位於工作區裡 Speclink 專用工作目錄下的 context 子目錄，內容有三部分：

- 一份清單檔（manifest.json）：記錄這次快照的識別、快照來自哪一台 server 的哪一個範圍、政策版本，以及每份文件的摘要值與版本。
- 一份索引（INDEX.md）。
- 一組鏡像規格資料夾佈局的文件：設定、共用詞彙、正式規格與變更文件。

鏡像的根目錄名照 server 給的文件路徑第一段決定，不寫死。新版 server 的路徑以 `speclink/` 開頭，所以變更 demo 的文件在投影裡的 `speclink/changes/demo/` 底下；舊版 server 的路徑以 `openspec/` 開頭，投影就用 `openspec/changes/demo/`，照常讀得到。`speclink instructions` 指給 AI 讀的檔案，也都指向投影裡實際存在的那一份。

投影可以隨時整個目錄刪掉重建。重建後內容等價。

投影一定在 gitignore 的涵蓋範圍內。工作區的 gitignore 沒涵蓋時，Speclink 會補寫 gitignore 並在錯誤輸出印一行警告。它不會把投影悄悄寫成未被忽略的檔案。

## 投影是唯讀的

技能只讀投影，不寫回。在 remote 模式下，apply 與 verify 技能會指示 AI 從投影讀規格，任何規格修改都必須經 speclink 動詞。直接編輯投影不算遠端寫入。

> [!WARNING]
> 直接改投影裡的檔案，之後的驗證會拒絕，錯誤說「投影已被修改或不完整、需要 refresh」，並指出摘要值不符的文件。遠端正式規格不會被這次修改觸及。清單檔缺失時同樣拒絕。下一次執行會更新投影的 remote 動詞時，被改過的檔案換回 server 的內容。

## 什麼時候更新

投影的來源是 server 的一致快照，不是分次請求拼湊出來的。remote 動詞執行時：

- server 沒有新提交，投影不重寫，檔案不變動。例外見下面的「server 沒有新提交也會重寫的情況」。
- server 有新提交，投影更新為新快照。
- server 的 context 服務失敗（例如回 503），動詞照常完成，錯誤輸出印一行「投影未刷新」的警告，既有投影被標記 stale。

更新一律先在暫存目錄產生完整快照，再一次切換成現行投影，不逐檔覆寫。產生或切換失敗時，既有投影完整保留，錯誤指出失敗的階段。

### server 沒有新提交也會重寫的情況

下列任何一項成立時，remote 動詞會取回完整的快照，重寫投影：

- 投影裡沒有這次要用的變更。例如剛剛做的是變更 a，這次換成變更 b。
- 投影來自另一台 server，或同一台 server 的另一個範圍。例如你把 checkout 的連線改到別的 server，而兩邊剛好都有變更 demo。
- 投影少了檔案，或檔案的內容和 server 給的不同。
- 投影被標記 stale。

### stale 標記與 refresh

投影被標記 stale 時，Speclink 只寫一個固定名稱的標記檔，投影文件本身不變。讀取端看到標記會提示 refresh。refresh 以新快照全部重新建立投影並清除標記。server 恢復之後，再執行同一個 remote 動詞就會重寫投影、清掉標記，不必等 server 有新提交。清單檔裡的快照識別與 server 現值相同，而且沒有上一節列的情況時，refresh 不重寫投影。

## 依流程縮小投影

投影可以依流程只包含需要的文件。沒指定流程時為完整投影。

| 流程 | 投影內容 |
| --- | --- |
| discuss | 設定、共用詞彙、正式規格索引 |
| propose | 討論、相關正式規格、產出流程與 template |
| apply | 該變更的提案、設計、任務、delta 規格與對應的正式規格 |
| verify | apply 的集合，加最新任務與驗證規則 |
| archive | delta 規格、正式規格、任務、版本 |

remote 模式的 instructions 會把要讀的檔案指向投影下的對應路徑。本地模式的 instructions 輸出不受影響。

## 開工前檢查

變更可以開始實作時，遠端專案和本機專案做一樣的開工前檢查。會被提醒的情況有：

- **提案列出、但這個 checkout 沒有的檔案**。檔案在不在，看的是執行指令的那個 checkout；在 worktree 裡執行，看的就是 worktree 裡的檔案。提案寫的路徑是網路位置（以兩個斜線開頭，例如 `//host/share/x.md`）時，直接算成缺少，不會去連那個位置。
- **變更放了多久**。例如建立後已經過了 20 天，檢查會提出警告。server 沒有回報建立日期時，沒有這一項。

檢查用的提案取自 server，不看 checkout 裡的規格資料夾。投影更新失敗時，改為直接向 server 讀這份提案，不會拿舊的投影來判斷。連不上、登入失效或沒有讀取權限，以致讀不到變更或提案時，指令以錯誤結束並說明原因，不會略過檢查繼續。

任務已經全部完成，或變更還不能開始實作時，沒有這項檢查。實作的流程見[實作：完成任務](apply.md)。

remote 模式的整體說明見 [remote 模式總覽](remote-overview.md)。

**出處**：`context-projection`
