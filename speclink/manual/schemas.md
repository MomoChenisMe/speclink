---
title: 產出流程 schema 管理
section: SDD 工作流
order: 220
keywords: [schema, 產出流程, spec-driven, no-spec-change, 不改規格, change schema, schema init, schema validate, 寫法指引, 一條需求只講一件事]
sources: [workflow-schemas]
generated: 2026-12-04T09:19:15+08:00
---
# 產出流程 schema 管理

產出流程（schema）定義一個變更會產出哪些文件、什麼順序。內建的產出流程有兩個：spec-driven，以及 no-spec-change（不改規格）。你可以列出、檢查、複製或新建產出流程，也可以替一個進行中的變更換產出流程。

## 內建的兩個產出流程

執行 `speclink schemas` 會列出可用的產出流程。內建的只有這兩個：

| 名稱 | 說明文字 | 產出的文件 |
| --- | --- | --- |
| spec-driven | 「Default OpenSpec workflow - proposal → specs → tasks (design optional)」 | 提案、規格差異（delta）、任務，設計選用 |
| no-spec-change | 「No-spec-change workflow - proposal → tasks (design optional), for changes that alter no promised behavior」 | 提案、任務，設計選用。沒有規格差異 |

每個 artifact 各自帶有 template。名稱的解析順序是專案層 → user 層 → 內建：專案裡有同名的產出流程時，它會遮蔽內建的那一個。`speclink schema which --all` 會同時列出被遮蔽的內建位置。

每個內建流程的定義都只有一份。`speclink schema fork spec-driven` 與 `speclink schema fork no-spec-change` 複製出來的 schema.yaml，各自與對應的內建定義逐位元組相同。spec-driven 的 specs 指引含 Purpose 段規則、MODIFIED 工作流的 BEFORE 註記步驟，以及 REMOVED-SCENARIO 合併門檻段落。

兩個內建流程的 tasks 指引都建議每條任務寫成「短標題、分隔符號、行為，最後一段是驗證方式」，並依產出語言用一組固定的標記：繁體中文是全形「：」與「驗證：」，日文是全形「：」與「検証：」，英文是半形冒號加一個空白與「Verify: 」；其他語言用英文那一組。標題是短語、不含冒號，標記不翻譯。這只是建議，不是格式檢查：任務不照這個形狀寫，寫入任務、`speclink validate` 與 `speclink analyze` 的結果都一樣。桌面 app 依這些標記把任務列切成標題、內文與驗證，見[看板與任務](desktop-board.md)。

spec-driven 的 specs 指引另有一段英文的寫法指引，列出寫需求的四條寫法。執行 `speclink instructions specs --change <變更名>` 看得到它：

| 寫法 | 內容 |
| --- | --- |
| 一條需求只講一件事 | 一條需求陳述一個行為；要再講第二個行為時，寫成第二條需求 |
| 第一句用短句講行為 | 第一句講誰做什麼；只讀第一句的人就知道這條需求承諾什麼 |
| 條件用清單列，對照用表格 | 三個以上的條件、情況或例外一行一個列成清單；隨情況而不同的值排成表格；不把它們串在同一個句子裡 |
| 歷史不寫進需求 | 行為以前是怎樣、為什麼改，寫在設計文件；MODIFIED 需求提到舊行為的地方只有一行 BEFORE 註記 |

- 適用範圍：新增的每一條需求，以及 MODIFIED 需求裡這次新增或改動的文字。沒有要改的需求不重排，也不為了第一條寫法去拆既有的需求。
- 精確的名稱照樣寫：指令、旗標、欄位名、檔名與數值維持原樣。四條寫法改的是結構，不是精確度。
- 原本的格式規定照舊：`### Requirement:`、SHALL／MUST、`#### Scenario:` 與 WHEN／THEN、每條需求至少一個情境。
- specs 範本裡需求內文的佔位文字改成一句提示：先用一句短句講行為，再一行一個列出條件。
- 這段指引不隨 locale 或 spec_locale 改變；指引最後那一段（規格用哪種語言寫）照舊跟著規格語言。
- 這也只是指引，不是檢查：規格差異不照四條寫法寫，`speclink new artifact spec`、`speclink validate`、`speclink analyze` 與 `speclink archive` 的結果都一樣。
- no-spec-change 沒有規格差異，不受影響。`speclink schema fork spec-driven` 的輸出仍與內建定義逐位元組相同，所以帶著這段指引；在這之前就 fork 出去的自訂流程不會被改寫，沒有這段指引。remote 專案的指示由 server 產生，內容是 server 所用引擎版本的指示。

基準盤點寫規格時照其中三條，見[基準盤點：既有專案採用 Speclink](baseline.md)。

兩個內建流程共用同一份設計範本。範本的最後一個二級標題是 `## Open Questions`，排在 `## Risks / Trade-offs` 之後，底下只有一行註解：每個還沒決定的問題寫成一個「- 」開頭的清單項目；沒有待決的問題時寫一句話，不寫清單項目。

提案與設計的指引各有同一句英文提示：每個「##」二級標題照範本原樣用英文寫、不翻譯，標題底下的內容才用產出語言寫。這句提示不隨語言設定改變；specs 與 tasks 的指引沒有這一句。這也只是指引，不是檢查：設計文件少了 `## Open Questions`，或把標題寫成中文，寫入文件、`speclink validate` 與 `speclink analyze` 的結果都一樣。寫入時仍會檢查：設計文件要有 `## Context`，提案要有 `## Why`、`## Problem` 或 `## Summary`。桌面 app 認得這些英文的章節標題，並各自套用畫法，見[規格、討論、已封存與搜尋](desktop-browse.md)。

`speclink schema fork` 複製出來的產出流程帶著這份設計範本與這句提示。在範本加上這一段之前就 fork 出去的產出流程不會被改寫，所以沒有這一段。

兩個內建流程在本機與 remote 專案都可以用。

## 不改規格：no-spec-change

no-spec-change 給「不改任何正式規格承諾的行為」的變更用，例如純重構、搬檔、換內部名稱。它和 spec-driven 的差別：

- **提案**：範本有 Why、What Changes、Non-Goals（選用）與 Impact，沒有 Capabilities 段。Why 要寫明「為什麼這個變更不改正式規格承諾的行為」，並列出你查過的正式規格。
- **任務**：最後一個任務要用既有測試確認相關正式規格的行為沒變。任務不必引用需求名稱。
- **設計**：指引與範本和 spec-driven 相同。
- **檢查**：`speclink validate` 不會出「No delta specs found」警告。spec-driven 的變更沒有 delta 時照舊會出這條警告。
- **封存**：不必帶 `--skip-specs`，正式規格不會有任何變動。

建立時指定：`speclink new change tidy --schema no-spec-change`。`/speclink-propose` 會自己判斷要用哪一個，見[提案](propose.md)。驗證站對這類變更改做「行為檢查」，見[驗證站](verify.md)。

### 不改規格的變更不能寫 delta

對 no-spec-change 的變更執行 `speclink new artifact spec <capability> --change <名稱>`（帶 `--stdin` 或 `--force` 也一樣）會被拒絕，什麼都不寫。錯誤訊息說明這個變更的產出流程沒有 specs，並提示 `speclink change schema <名稱> spec-driven`。只要產出流程裡沒有 specs 這個 artifact，規則都相同；有 specs 的照常寫入。

## 替變更換產出流程：speclink change schema

```
speclink change schema <變更名> <產出流程名>
speclink change schema <變更名> <產出流程名> --json
```

這個指令只改變更狀態檔裡 `schema:` 那一行，其他內容逐位元組保留。狀態檔沒有這一行時，指令會新增一行。成功時 stdout 印一行 `✓ <變更名> schema: <舊值> → <新值>`。新舊相同時印 `✓ <變更名> schema: <值> (unchanged)`，不寫檔。

例：變更 tidy 目前是 spec-driven、沒有 delta，執行 `speclink change schema tidy no-spec-change`，stdout 是 `✓ tidy schema: spec-driven → no-spec-change`。

下列情況會被拒絕。拒絕時 stderr 印一行原因，任何檔案都不改：

| 情況 | 結果 |
| --- | --- |
| 變更名不是進行中的變更（名稱逐字比對） | 找不到該變更 |
| 變更的狀態檔解析不了 | 拒絕 |
| 產出流程名不是小寫 kebab-case（含路徑分隔符、`..`、空白、大寫字母，或空字串），例如 `../evil`、`Spec-Driven` | 名稱不合法（`must be lowercase kebab-case`），在找產出流程之前就擋下 |
| 專案層、user 層與內建都找不到這個產出流程 | 與其他指令相同的「找不到 schema」訊息 |
| 新產出流程沒有 specs，而變更已有 delta | 列出這些 delta 的 capability，例如有 `specs/auth/spec.md` 時列出 auth |
| 變更有未結的驗證工單 | 提示先執行 `speclink verify discard <變更名>` |
| 狀態檔的 `schema:` 不是寫在行首的單行（例如 `schema : x`，或值寫在下一行） | 提示先改成單行的 `schema: <名稱>` |

**驗證章會被清掉**：變更已有驗證章時，切換會在同一次寫入裡移除驗證章，stdout 第二行印 `  verify stamp cleared — re-run verify under <新值>`。驗證站記下的輪數與審查章保留不動。換了產出流程，驗證要依新流程重跑。

**worktree**：在主 checkout、worktree 政策開啟，而且這個變更已綁定 worktree 時，指令寫的是 worktree 裡的那一份，主副本不變。

這個指令在本機與 remote 模式的效果與輸出形狀相同。

## 指令

| 指令 | 作用 |
| --- | --- |
| `speclink schemas` | 列出可用的產出流程與說明 |
| `speclink schema which --all` | 列出全部可解析的產出流程，各自標示解析到的位置與來源層級（project／user／built-in）。同名被遮蔽的位置一併列出 |
| `speclink schema validate <名稱>` | 檢查該產出流程，含它引用的每個 template 檔是否存在。加 `--verbose` 逐項印出驗證步驟與結果 |
| `speclink schema fork <名稱>` | 複製一份產出流程供專案修改 |
| `speclink schema init <名稱>` | 建立新的產出流程骨架。加 `--default` 把它設為專案預設 |
| `speclink change schema <變更名> <名稱>` | 替一個進行中的變更換產出流程，見上方說明 |

### schema init 產出什麼

`speclink schema init my-flow` 產出三個檔：

| 路徑 | 內容 |
| --- | --- |
| speclink/schemas/my-flow/schema.yaml | 兩個 artifact（plan、tasks）與 apply 區塊 |
| speclink/schemas/my-flow/templates/plan.md | `# plan` |
| speclink/schemas/my-flow/templates/tasks.md | `# tasks` |

骨架自身就通過載入與 validate。沒帶 `--description` 也不會產出無法解析的檔案。

加 `--default` 時，指令把 `schema: my-flow` 寫進 `speclink/config.yaml`，檔內其餘內容逐位元組保留。config.yaml 不存在時，建立只含 schema 鍵的檔案。

### 名稱規則

fork 與 init 的目的名稱必須是小寫 kebab-case：小寫字母開頭，只含小寫字母、數字與連字號。不符合時指令失敗，錯誤訊息說明名稱須為小寫 kebab-case。例如 `speclink schema init My_Schema` 會被拒絕。

## 載入時的檢查

任何動詞載入產出流程時都做下列檢查。任一失敗即回錯誤，該產出流程不能被任何動詞使用：

- artifact id 不得重複。
- requires 只能指向存在的 artifact id。錯誤訊息指名該 artifact 與不存在的 id。
- requires 不得循環。錯誤訊息印出完整環路徑，例如「a → b → a」。
- version 鍵必填，且須為正整數。0 與 1.5 都不合法。
- 每個 artifact 的 description 鍵必填，值可為空字串。
- 每個 artifact 的 template 鍵必填且非空。

validate 檢查 template 檔是否存在。自訂產出流程宣告了 templates 目錄裡沒有的檔，validate 失敗並指名缺席的檔。

**出處**：`workflow-schemas`
