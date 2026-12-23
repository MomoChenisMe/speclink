## ADDED Requirements

### Requirement: 一次寫完結論規劃的各刀

以討論為來源、而結論規劃了多刀時，技能 SHALL 在一次執行中寫完所有現在寫得出來的刀。

要寫哪幾刀依下表：

| 使用者的指定 | 還沒轉出的刀 | 行為 |
| --- | --- | --- |
| 沒有指名哪一刀 | 至少一刀沒有標先等 | 沒有標先等的刀全部寫完 |
| 沒有指名哪一刀 | 全部標著先等 | 列出每一刀等什麼，問一次哪幾刀現在寫得出來；使用者選不出來就結束，不建立變更 |
| 指名一刀或多刀 | 不論 | 只寫指名的刀；指名的刀標著先等時，視為等的條件已經成立 |

- 先等的標記是結論那一刀細節裡的 `**Waits for**`。技能 SHALL NOT 自行判定沒有標記的刀要等；開工順序、改到同一批檔案、改到同一條需求都不是停下的理由。
- 技能 SHALL NOT 詢問要寫幾刀；使用者以 --from-discussion 指名了討論時，也 SHALL NOT 再詢問要不要用這份討論。
- 已在 `promoted_to` 而且文件齊全的刀 SHALL 跳過；已在 `promoted_to` 但開工需要的文件沒寫完的刀 SHALL 接著寫完，不重新建立。
- 寫到一半發現缺少必要的事實，查不到也問不到時，技能 SHALL 只停下那一刀並回報缺什麼，其他刀照常寫完。
- 結論沒有分刀時，SHALL 維持一次建立一個變更的既有流程。

#### Scenario: 沒有指名時全部寫完

- **WHEN** 結論規劃五刀、都沒有先等的標記，cut 2 到 cut 5 都要等 cut 1 做完才能開工，使用者執行 /speclink-propose --from-discussion my-topic
- **THEN** 技能不詢問要寫幾刀，在同一次執行中建立五個變更並寫完全部文件，每個都通過 validate

#### Scenario: 指名時只寫那一刀

- **WHEN** 還有三刀沒轉出，使用者說「只開 cut 2」
- **THEN** 技能只建立並寫完 cut 2 的變更，收尾列出還沒轉出的刀

#### Scenario: 只剩先等的刀

- **WHEN** 唯一還沒轉出的 cut 3 標著 `**Waits for**: cut 1 上線後量到的回應時間`，使用者沒有指名哪一刀
- **THEN** 技能列出 cut 3 等的內容並問一次現在寫不寫得出來；使用者回答還不行時，技能結束，沒有建立變更

#### Scenario: 接著寫完上次沒寫完的刀

- **WHEN** 上次執行已經建立 add-b，但 add-b 只有提案，沒有任務清單，使用者再次執行同一份討論
- **THEN** 技能補完 add-b 的文件並通過 validate，沒有執行 speclink new change add-b

### Requirement: 收尾列出先等的刀

還有先等的刀沒轉出時，技能 SHALL 在收尾摘要列出每一刀的編號、變更名稱與等什麼。

- SHALL 寫明條件成立之後，以 /speclink-propose --from-discussion <slug> 並指名那一刀來接續。
- 標記存在但沒有寫等什麼時，那一刀 SHALL 照樣視為先等，並寫明結論沒有寫等什麼。
- 沒有先等的刀時 SHALL NOT 輸出這一段。

#### Scenario: 收尾列出等待中的一刀

- **WHEN** 結論的 cut 1 與 cut 2 已在這次寫完，cut 3 標著 `**Waits for**: 使用者試用 cut 1 之後的決定`
- **THEN** 收尾摘要列出 cut 3、它的變更名稱與「使用者試用 cut 1 之後的決定」，並寫出接續用的指令

### Requirement: 主對話逐一建立各刀的變更

一次寫多刀時，主對話 SHALL 先依結論的刀序逐一建立這次的全部變更，再開始寫任何一份文件。

- 前一個 speclink new change 結束之後，才 SHALL 執行下一個；SHALL NOT 同時執行兩個，也 SHALL NOT 交給子代理執行。
- 全部建立之後、寫文件之前，SHALL 依結論寫明的前置關係，以 speclink change depends 落檔，一個前置一次呼叫。
- 某一刀建立失敗時，SHALL 原文回報，跳過它與依賴它的刀，其他刀照常建立；這時 SHALL NOT 帶 --last。

技能 SHALL 說明不同時建立的原因：同時執行時，討論記錄的 `promoted_to` 只會留下其中一個變更，其餘會一直被列為尚未轉出。

#### Scenario: 四刀逐一建立

- **WHEN** 這次要寫 cut 1 到 cut 4
- **THEN** 主對話依序執行四次 speclink new change，第四次帶 --last；討論記錄的 `promoted_to` 有四個名稱；之後才開始寫第一份提案

#### Scenario: 其中一刀建立失敗

- **WHEN** cut 2 的變更名稱已經被另一個變更用掉，speclink new change 回報錯誤；cut 3 依賴 cut 2，cut 4 不依賴任何刀
- **THEN** 技能原文回報 cut 2 的錯誤，沒有建立 cut 3，照常建立並寫完 cut 4，且沒有帶 --last

### Requirement: 互不相關的刀由子代理同時寫

這次有兩刀以上互不相關而且都可以開始寫時，主對話 SHALL 替每一刀派一個子代理同時寫文件，同一時間最多 4 個。

互不相關 SHALL 同時符合下列三項：

- 兩刀之間沒有直接或間接的前置關係。
- 結論沒有要兩刀修改同一條需求。
- 任一刀都不需要另一刀的設計決定，例如另一刀新增的指令名稱或資料格式。

其他情況依下表：

| 情況 | 行為 |
| --- | --- |
| 前置的刀也在這次寫 | 等前置的文件寫完並通過 validate，才開始寫這一刀 |
| 可以開始寫的只有一刀 | 主對話自己寫 |
| 可以同時寫的超過 4 刀 | 先派 4 個，有一個完成再派下一個 |
| 工具不能派子代理 | 主對話依刀序逐一寫完 |

#### Scenario: 依前置關係分批寫

- **WHEN** cut 1 沒有前置，cut 2 與 cut 3 依賴 cut 1、彼此無關，cut 4 依賴 cut 2 與 cut 3
- **THEN** 主對話先寫 cut 1，再同時派兩個子代理寫 cut 2 與 cut 3，兩個都通過 validate 之後，主對話才寫 cut 4

#### Scenario: 不能派子代理的工具

- **WHEN** 使用者用的工具不能派子代理，這次有三刀互不相關
- **THEN** 主對話依刀序寫完三刀，結果和同時寫相同：三個變更都有全部文件並通過 validate

##### Example: 哪幾刀可以同時寫

| 刀 | 前置 | 和其他刀的關係 | 怎麼寫 |
| --- | --- | --- | --- |
| cut 1 | 無 | 和 cut 2、cut 3 無關 | 與 cut 2 同時寫 |
| cut 2 | 無 | 和 cut 1 無關；新增的指令名稱 cut 3 會用到 | 與 cut 1 同時寫 |
| cut 3 | 無 | 要用 cut 2 決定的指令名稱 | 等 cut 2 寫完 |

### Requirement: 子代理只寫自己那個變更的文件

寫提案的子代理 SHALL 只替指定的一個變更寫文件，並遵守和主對話相同的提案規則。

主對話給子代理的說明 SHALL 含下列內容：

- 變更名稱、選定的 schema、討論的 slug 與它是哪一刀。
- 從寫提案到 validate 的步驟照同一份 propose 技能執行，包含自我檢查與 analyze。
- 其他各刀的名稱與範圍，讓它知道界線在哪裡。
- 前置變更的名稱，以及已經定下、它必須沿用的名稱與格式。

子代理 SHALL NOT 做下列任何一件事：

- 建立變更、寫入討論記錄、記錄前置關係或調整順序。
- 改動其他變更的文件或正式規格。
- 寫應用程式碼、提交，或再派子代理。

需要使用者決定的事，子代理 SHALL 帶著建議的答案回報，由主對話詢問使用者；主對話 SHALL 把答案寫進那個變更的文件。

#### Scenario: 子代理遇到要使用者決定的事

- **WHEN** 寫 cut 2 的子代理發現結論沒有寫逾時的秒數，而且這會改變規格的內容
- **THEN** 子代理不自行詢問，回報這個問題與建議的答案；主對話詢問使用者，再把答案寫進 cut 2 的文件

#### Scenario: 子代理的說明寫明界線

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔中派子代理的段落
- **THEN** 內容列出說明要含的四項與不得做的三項，並寫明變更已經建立、從寫提案的步驟開始

### Requirement: 收回各刀後核對並統一收尾

全部的刀寫完之後，主對話 SHALL 讀回每個變更的文件，核對彼此沒有矛盾，才輸出收尾。

核對的項目：

- 同一個指令、欄位、檔案或概念，在各份提案裡的名稱相同。
- 同一件事沒有兩個變更都說要做，也沒有因為互相推給對方而都沒做。
- speclink plan --json 的 `requirementOverlap` 沒有 `conflict`。
- 子代理回報的前置關係已經落檔。

發現矛盾時 SHALL 由主對話改寫，並讓改過的變更重新通過 validate。

收尾的規則：

- 每個變更的收尾摘要 SHALL 照「收尾摘要回報變更內容」各輸出一次。
- 「收尾盤點提案中變更的執行順序」SHALL 對這次的每個變更各判定一次前置，執行順序只在最後呈現一次。
- 某一刀的 validate 由主對話修正後仍然失敗時，SHALL 保留其他已寫完的變更，不寫依賴它的刀，並列出哪幾刀沒寫完與原因。

#### Scenario: 兩份提案用了不同的名稱

- **WHEN** cut 2 的提案把新旗標寫成 --dry-run，cut 3 的提案寫成 --preview，指的是同一個旗標
- **THEN** 主對話改成同一個名稱，改過的變更重新通過 validate 之後才輸出收尾

#### Scenario: 一刀失敗時其他保留

- **WHEN** cut 2 的 validate 修正後仍然失敗，cut 3 依賴 cut 2，cut 4 已經寫完
- **THEN** cut 4 保留，cut 3 的文件沒有寫，收尾列出 cut 2 的錯誤與 cut 3 沒寫的原因

#### Scenario: 執行順序只呈現一次

- **WHEN** 一次寫完五刀
- **THEN** 使用者看到五份收尾摘要與一份執行順序

### Requirement: 改到同一條需求時以前置變更的內文為底

這個變更要修改的需求，前置變更也在修改而且還沒封存時，技能 SHALL 以前置變更 delta 裡的內文為底來寫。

前置變更對那條需求的操作決定寫法：

| 前置變更的操作 | 寫法 |
| --- | --- |
| MODIFIED | 複製前置變更 delta 的整個需求區塊再修改；`BEFORE` 註記描述前置變更的版本 |
| ADDED | 不修改那條需求，把這次的行為寫成名稱不同的 ADDED 需求 |
| ADDED，而且這次的行為拆不成獨立的需求 | 停下這一刀，回報它要等前置變更封存 |

技能 SHALL 說明原因：封存時後面的變更會用自己的內文取代整條需求，以正式規格為底就會蓋掉前置變更的修改，而 validate 不會發現。

#### Scenario: 前置變更也在修改同一條需求

- **WHEN** 前置變更 aa 把需求「匯出格式」多加一句「檔名 SHALL 含日期」，還沒封存，這次的變更 bb 也要修改「匯出格式」
- **THEN** bb 的 MODIFIED 區塊含「檔名 SHALL 含日期」這一句，再加上 bb 自己的修改

#### Scenario: 前置變更新增的需求

- **WHEN** 前置變更 aa 新增需求「匯出排程」，還沒封存，bb 要替排程加上重試
- **THEN** bb 新增一條名稱不同的需求描述重試，沒有 MODIFIED「匯出排程」，speclink validate bb 通過

## MODIFIED Requirements

### Requirement: 從討論轉出最後一刀時帶 --last
<!-- BEFORE: 最後一刀指結論清單上排在最後的那一刀，沒有寫前面還有刀沒轉出時怎麼辦 -->

內嵌 speclink-propose 技能（事實來源 crates/engine/speclink-core/assets/skills/propose.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 於「以 --from-discussion 建立變更」那一步規定最後一刀的判定與標記：代理人 SHALL 讀取討論記錄 Conclusion 的 Decision 段所列的分期刀清單（刀一／刀二／…或 cut A／cut B 等任一寫法）與記錄 frontmatter 的 promoted_to 清單；最後一刀指建立它之後，結論規劃的刀就全部轉出的那一刀，不看刀的編號；本次建立的變更是最後一刀時，speclink new change 的 --from-discussion SHALL 併帶 --last；還有任何一刀沒轉出（含標著 `**Waits for**` 先等的刀）時 SHALL NOT 帶；立案期把結論的一刀拆成多個變更時，SHALL 只在拆出的最後一段帶 --last；結論未規劃分期（單刀）時 SHALL NOT 帶（記錄無 hold 行時帶了亦為無害無操作，但技能檔 SHALL 以「不帶」為規定）。技能檔 SHALL 說明帶 --last 的效果：記錄的 hold 解除，其後最後一個轉出變更封存時記錄自動隨行封存；並 SHALL 註明標錯（不是最後一刀卻帶了）的後果與救援：記錄會在最後一個在途變更封存時被隨行封存，再立一刀前以 speclink discuss restore <slug> 把記錄搬回進行中；這段救援 SHALL NOT 指示搬動規格資料夾裡的檔案，SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。技能檔 SHALL 在指令範例中展示帶 --last 的 speclink new change 形式。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 最後一刀的判定規則

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔（claude 與 codex 兩工具）的 --from-discussion 建變更段落
- **THEN** 內容 SHALL 規定讀 Decision 的刀清單與 promoted_to 比對、最後一刀帶 --last、拆刀時只在最後一段帶、單刀不帶；SHALL 含帶 --last 的指令範例；SHALL 說明效果與標錯時以 speclink discuss restore 搬回的救援；render golden SHALL 同步反映

##### Example: 三刀系列的判定

| Decision 的刀清單 | promoted_to | 本次立的變更 | 帶 --last？ |
| --- | --- | --- | --- |
| 刀一、刀二、刀三 | （空） | 刀一 | 否 |
| 刀一、刀二、刀三 | cut-a, cut-b | 刀三 | 是 |
| 刀一、刀二、刀三 | cut-a, cut-b | 刀三拆出的前半 | 否 |
| 刀一、刀二、刀三 | cut-a, cut-b, cut-c1 | 刀三拆出的後半 | 是 |
| 刀一、刀二（先等）、刀三 | cut-a | 刀三 | 否（刀二還沒轉出） |
| 刀一、刀二（先等）、刀三 | cut-a, cut-c | 刀二 | 是 |
| 單刀（未規劃分期） | （空） | 唯一的變更 | 否 |

