---
title: 續作與需求變更：drift 與 ingest
section: SDD 工作流
order: 130
keywords: [drift, ingest, 漂移, 閒置, 需求變更, 過期, validate, no-spec-change, change schema, 收尾摘要]
sources: [drift-computation, archive-merge, "skill-routing#出口交棒由技能結尾承載", "user-documentation#完整工作流指南說明用途與使用時機", "user-documentation#討論結論後的轉出與併入分流完整", ingest-skill]
generated: 2026-12-04T09:19:15+08:00
---

# 續作與需求變更：drift 與 ingest

兩種情況會用到這一頁：

- **變更閒置了一陣子，現在要撿回來做**：先跑 drift，看程式碼和規格離當初的假設有多遠。
- **實作到一半需求變了**：走 ingest，把新的需求併進這個變更的產物，再回去實作。

> [!NOTE]
> drift 技能的內文行為規格未載；ingest 技能只有參數的解讀、不改規格變更的產出流程切換、更新產物時保留既有內容、收尾的依賴判定，以及收尾摘要有規格。本頁只寫規格有寫的部分：drift 報告的內容、它與封存守門的關係、ingest 怎麼解讀你帶的參數、什麼時候切回 spec-driven、更新產物時保留什麼、收尾怎麼重判依賴、收尾摘要回報什麼，以及兩個技能的交棒方向。

## drift：看漂移了多少

```
speclink drift <變更名>
```

drift 只是診斷。它不會寫回正式規格，也不會動任何規格文件。同一個工作區狀態跑兩次，結果一樣。

報告分五個維度：

| 維度 | 看什麼 |
| --- | --- |
| Specs | 規格面：這個變更的 delta 相對正式規格有沒有過期 |
| Time | 工作區面 |
| Structure | 工作區面 |
| Tasks | 工作區面 |
| Environment | 工作區面 |

規格面只看規格事實。後面四個維度看你本機的工作區，需要有 code checkout。

沒有 checkout 時，四個工作區維度標為「unavailable」，不給分數，也不算乾淨。整份報告的涵蓋範圍標為 spec-only。有 checkout 但 git 不能用，是另一種狀態，報告沿用既有的 git 不可用回退文字與分數。

drift 以一份固定的基準運算。如果運算到合併前，你又改了這個變更的 tasks.md 之類的檔案，報告會標 stale，並列出哪些基準對不上。它不會靜默給你一份混用兩個時點的報告。

## 規格面過期，代表封存會被拒

變更驗證（`speclink validate <變更名>`）、drift 的 Specs 維度、批次封存的預檢、單筆封存的合併守門，四處用同一套過期判定。同一條過期的 delta 操作，四處會指向同一個 capability 與需求名：validate 列為 error、drift 列為規格面的假設、批次預檢列為未就緒、單筆封存拒絕。validate、drift 與批次預檢的文字寫的是「archive 將拒絕」，不是「跳過」。

兩類過期各有不同的補救路線：

- **一般過期**（delta 裡的需求名對不上正式規格，例如 ADDED 的名字已存在、MODIFIED 的來源不存在）：先 drift，再以 ingest 更新 delta。
- **新 capability 缺 Purpose**（delta 新開的 capability 沒有合格的 `## Purpose` 區段）：drift 的主建議指向 validate 的 Purpose 指引，不是 ingest。補寫 `## Purpose`，再跑 `speclink validate` 拿完整指引。

完整的拒絕清單見 [封存](archive.md)。

## drift 之後往哪走

drift 技能結尾依結果給建議，只建議、不代跑：

- 檢出 delta 的假設已過期：走 `/speclink-ingest`。
- 沒有漂移：回 `/speclink-apply` 繼續。

## ingest：把新需求併進變更

實作途中收到會改變產物的新需求時，用 `/speclink-ingest`。它把新的脈絡併進這個變更既有的提案、設計、規格與任務，讓 apply 可以接著做。做完之後，ingest 建議回 `/speclink-apply`。檢查結果可能讓你回 apply，也可能需要再 ingest 一次。

有一種 ingest 來自討論：討論的結論要修正一個已存在的變更時，依序做三件事。

1. `speclink discuss link <slug> <變更名>`：在變更這一側建立來源鏈。
2. `/speclink-ingest`：把討論的結論反映進變更的產物。
3. 執行討論的 seal 動詞：內容反映完之後，把討論標成已轉出。

link 只建立變更側的來源鏈；seal 只在內容已經反映後才做。討論的完整流程與 seal 的指令寫法見 [討論：需求還模糊時](discuss.md)。

### 呼叫時帶的參數

`/speclink-ingest` 可以帶一個參數。技能依這個順序判斷它是什麼：

1. 參數含 `/`，或以 `.md` 結尾：當成計畫檔。agent 照原本的流程讀這份計畫檔，再詢問或確認要更新哪個變更。
2. 其他情況，agent 先執行 `speclink list --json` 取得作用中的變更名。參數剛好等於其中一個時，就更新這個變更，需求來源是目前的對話內容（以及與這個變更連結的討論結論）。這時不會再去找同名的計畫檔，也不會再問你要更新哪個變更。
3. 參數不等於任何作用中的變更名：當成計畫檔的名稱去找。找不到時，agent 回報錯誤並停止，訊息同時說明「這不是作用中的變更名稱」與「找不到同名的計畫檔」，不修改任何產物。

不帶參數時，行為與以前相同。

| 你輸入的 | 當下的狀況 | 結果 |
| --- | --- | --- |
| `/speclink-ingest add-auth` | 作用中變更有 add-auth 與 add-billing | 更新 add-auth，以對話內容為來源；不找 add-auth.md、不問要更新哪個 |
| `/speclink-ingest <計畫目錄>agile-discovering-rocket.md` | 任何 | 讀這份計畫檔，再詢問或確認要更新的變更 |
| `/speclink-ingest agile-discovering-rocket` | 沒有同名的作用中變更；計畫目錄有 agile-discovering-rocket.md | 使用這份計畫檔 |
| `/speclink-ingest add-ath`（拼錯） | 沒有叫 add-ath 的作用中變更，也沒有 add-ath.md | 回報錯誤並停止，不改任何產物 |

計畫檔放在哪個目錄，規格未載。

### 新需求改到行為時，切回 spec-driven

ingest 更新產物之前，先讀這個變更的產出流程。變更是 no-spec-change（不改規格），而新需求會新增、修改或移除正式規格承諾的行為時，ingest 依序：

1. 執行 `speclink change schema <變更名> spec-driven`。
2. 成功後，在提案補上 Capabilities 段，用 `speclink new artifact spec` 寫出 delta。
3. 再依新需求更新設計與任務。摘要會說明產出流程已切換，以及原因。

切換被拒時（例如有未結的驗證工單），ingest 回報拒絕的原因並停止，例如提示先執行 `speclink verify discard <變更名>`。它不會繞過切換直接寫 delta。

新需求不改承諾的行為時（例如只是再多搬一個內部函式），產出流程不變，ingest 只更新設計與任務。

> [!NOTE]
> ingest 不會自己把 spec-driven 的變更切成 no-spec-change。只有你明確要求、而且變更已經沒有 delta 時才會切。切換指令的規則見[產出流程 schema 管理](schemas.md)。

### 更新產物時保留既有內容

ingest 更新每一份產物（提案、設計、delta、任務）時，都是先讀出全文、在全文上併入新內容，再整份寫回。你會看到這幾個結果：

- 合併時不移除既有內容。
- 任務清單裡既有的每一行原樣保留，已勾選的仍是勾選的。新任務加在既有任務之外，是未勾選的。
- 變更在 worktree 裡時，更新落在 worktree 的那一份，也就是 apply 會讀的那一份。
- 遠端專案也照同一套做：更新直接落在 Server 上，不讀寫 checkout 裡的任何規格檔。
- 這次更新改到既有的需求或情境名稱時（例如把英文寫的 delta 規格改成規格的語言），最後的摘要逐一列出每個改掉的名稱，寫成「舊名稱 → 新名稱」，例如「Issue tokens at the token endpoint → 在 Token 端點簽發 Token」。沒有改到任何名稱時，摘要不列這一項。
- 指向正式規格的名稱不翻譯：例如 delta 以 MODIFIED 改寫一條英文名稱的正式規格需求，內文改成規格的語言，名稱仍與正式規格逐字相同，摘要也不列它。哪些名稱照原文寫，見[工作流政策與設定](policy-config.md)的「spec_locale 管規格檔」。
- 整份寫回被引擎拒絕時，ingest 停下來告訴你原因，不會改成直接編輯檔案。

### ingest 收尾：重判這個變更的依賴

需求變了，這個變更可能開始依賴別的變更。所以 ingest 在產物更新完、通過 `speclink validate` 之後、給下一步建議之前，多做一步：

1. 用 `speclink list --json` 列出作用中的變更。只有這一個作用中變更時，這一步整個跳過，不執行 `speclink change depends` 與 `speclink change rank`。
2. 有兩個以上時，只針對這次更新的變更判定：以更新後的產物為準，讀其他變更提案的 Impact 段，看這個變更是不是建立在某個變更的成果上。
3. 是，就對每個前置各執行一次 `speclink change depends <這個變更> --on <前置>` 落檔，不只口頭報告。邊已經存在時指令直接成功。指令拒絕（指向自己、名稱不存在或已封存、會成環）時，agent 回報拒絕訊息，接著處理下一個前置，不重試。
4. 只是動到同一段程式碼、不是建立在對方成果上的，不記為前置。這個變更如果已經在進行中，等一個還沒開工的變更會把它卡住。agent 改為向你提出這個重疊。

硬信號由引擎在 plan 裡算，agent 不自己判：兩個變更動到同一個 capability 的同一個 requirement 名時，plan 依這個名稱此刻在不在正式規格裡排出封存的先後；兩邊都帶進（新增或改名成）、或都拿走（移除或改名掉）同一個名稱時，plan 標為衝突。plan 回報這個變更有衝突時，agent 會向你提出其中一邊要改。

接著處理看板順序，依這個變更的階段與有沒有順序鍵分成三種：

- **提案中、沒有順序鍵**：沿用 propose 收尾同一套插隊判定。更新後的任務數比排在它前面的提案中變更少、沒人依賴它，而且急，agent 就執行 `speclink change rank <這個變更> --before <那個變更>` 落檔。
- **提案中、但指令以「已有順序鍵」拒絕**：agent 只口頭建議，不加 `--force`。
- **進行中或已就緒**：不執行 `speclink change rank`。

這一步不會移除任何既有的前置（刪邊是你的決定），也不會自動呼叫 apply。出邊仍是回 apply；apply 第一步的 plan 守門會讀到新宣告的前置。落檔的段落與插隊判定的段落，都與 propose 技能收尾的寫法相同，見[提案：建立變更與產物](propose.md)。

| 作用中變更 | 這次 ingest 的變更 | 更新後的判定 | agent 的動作 | 後續 |
| --- | --- | --- | --- | --- |
| add-a、add-b | add-b | 新需求要用 add-a 新增的動詞 | `speclink change depends add-b --on add-a` | 下次 `/speclink-apply add-b` 被 plan 擋到 add-a 封存 |
| add-a、add-b | add-b | 新需求與 add-a 無關 | 不執行 | 回 apply，順序不變 |
| add-a、add-b | add-b | 只和 add-a 動到同一段程式碼 | 不執行，向你提出重疊 | 回 apply |
| add-a、add-b、add-c | add-b | 要用 add-a 與 add-c 的成果，但 add-c 已經依賴 add-b | add-a 照常落檔；add-c 因成環被拒，回報訊息、不重試 | 回 apply |
| add-a、add-b | add-b（提案中、沒有順序鍵） | 新需求把 add-b 縮到 4 個任務；add-a 有 30 個任務；兩者都沒人依賴；add-a 已有順序鍵，排在 add-b 前面 | `speclink change rank add-b --before add-a` | 兩者同波，配置順序 add-b 在前 |
| add-a、add-b | add-b（進行中） | 任何判定 | 只執行 `speclink change depends`（如果有前置） | 不碰順序鍵 |
| add-b | add-b | 唯一的作用中變更 | 跳過這一步 | 回 apply |

順序、波次與依賴怎麼算，見[執行順序：plan 與依賴](plan.md)。

### ingest 的收尾摘要

ingest 最後的摘要，除了原本的項目（用了哪些來源、變更名稱與位置、建立或更新的文件、改了名的需求與情境、驗證結果），再回報四項。對話用語是白話或技術都會回報，差別只在說法：

| 項目 | 內容 | 從哪裡取 | 沒有內容時 |
| --- | --- | --- | --- |
| 這次更新後會改變的行為 | 和更新前相比，多了、改了、少了哪些使用者或呼叫者看得到的行為，一項一行 | 這次寫回的規格差異，與寫回前的內容相比 | 寫明這次更新沒有改到行為 |
| 不做什麼 | 更新後這個變更明確排除的範圍 | 設計文件的 Non-Goals；沒有設計文件時取提案的 Non-Goals | 寫明沒有列出排除的範圍 |
| 沒決定的問題 | 題數；三題以內逐題列出 | 設計文件的 Open Questions | 寫明沒有未決的問題 |
| 要人親手做的事 | 每一項還沒完成、帶 `[M]` 標記的任務在做什麼 | 任務清單 | 寫明沒有要親手做的事 |

- 四項取自讀回的文件；讀回之後又寫回的文件，以最後一次寫回的全文為準。
- 白話時，「這次更新後會改變的行為」每一項用一句話講行為，不只列需求名稱。
- 只改了任務或設計、規格差異沒有變時，第一項寫明這次更新沒有改到行為，其餘三項照常回報。
- 摘要之後照舊給下一步建議並停下，不會自動開始實作。

`[M]` 標記見[提案：建立變更與產物](propose.md)的「手動任務標記」。

## 分清楚兩個入口

| 你的情況 | 走哪裡 |
| --- | --- |
| 變更閒置後要續作 | 先 drift |
| 實作中需求改變 | ingest |

變更曾反映的討論又重新下了結論，是第三種情況，見 [實作：完成任務](apply.md) 的「需求中途變更」一節。

**出處**：`drift-computation`、`archive-merge`、`skill-routing`、`user-documentation`、`ingest-skill`
