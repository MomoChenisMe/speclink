# ingest-skill Specification

## Purpose

/speclink-ingest 技能的收尾行為：artifacts 更新並通過驗證後，重判本變更相對其他作用中變更的軟依賴並以 change depends 落檔，讓中途改需求產生的新前置進入 plan 的守門。邊界：只涵蓋 ingest 收尾的依賴判定；ingest 的來源解析、artifacts 更新與 seal 仍由技能本文承載，propose 側的同一判定屬 propose-skill。

## Requirements

### Requirement: ingest 收尾重判本變更的軟依賴

技能檔 SHALL 規定：ingest 的 artifacts 更新完成並通過 validate 後、給出下一步建議之前，代理人 SHALL 以 list 動詞的 JSON 輸出列出作用中變更名；作用中變更只有本次更新者時 SHALL 跳過本步驟、SHALL NOT 執行 change depends 與 change rank。有兩個以上時 SHALL 只針對本次更新的變更判定軟依賴——以更新後的 artifacts 為準，讀其他變更的 proposal Impact，判定本變更是否建立在某變更的成果上；有則 SHALL 對每個前置各執行一次 `speclink change depends <本變更> --on <前置>` 落檔（動詞對同一次呼叫的多個前置全寫或全不寫，逐一呼叫才不會因一個被拒而連帶遺失其他前置），SHALL NOT 只口頭報告；邊已存在時由動詞冪等處理，動詞拒絕（自依賴、未知或已封存名稱、成環）時 SHALL 回報拒絕訊息並續行下一個前置，SHALL NOT 重試。僅動到同一段程式碼 SHALL NOT 記為前置——本變更若已在進行中，等待尚未開工的變更會卡住它——代理人 SHALL 改為向使用者提出該重疊。落檔段落（每個前置各一次呼叫、拒絕時的處置、硬信號交引擎）SHALL 與 propose 技能收尾的同一段逐字一致。硬信號 SHALL 由引擎計算：requirement 級重疊由 plan 依該名稱此刻是否在正式規格中排出先後、算成 `archiveAfter`，兩個變更都帶進（新增或改名成）或都拿走（移除或改名掉）同名 requirement 算成 `conflict`，代理人 SHALL NOT 自行判定，但本變更被回報 `conflict` 時 SHALL 向使用者提出其中一邊要改。rank 的處置 SHALL 以本變更的階段與有無 rank 分岔：提案中且無 board_rank 者沿 propose 收尾同一套插隊判定（更新後的 task 數少於前面的提案中變更且無人依賴而急）以 `speclink change rank <本變更> --before <其>` 落檔，插隊判定段落 SHALL 與 propose 技能收尾的同一段逐字一致；提案中但動詞以「已有 rank」拒絕時只口頭建議、SHALL NOT 加 --force；進行中或已就緒者 SHALL NOT 執行 change rank。本步驟 SHALL NOT 移除任何既有 depends_on（刪邊是使用者的決定），SHALL NOT 自動呼叫 apply；出邊維持回 apply，由 apply 第 1 步的 plan 守門讀取新宣告。

#### Scenario: 技能檔含重判軟依賴指示

- **WHEN** 技能再生後讀取 speclink-ingest 的 SKILL.md
- **THEN** 技能檔含「更新完成後讀其他作用中變更的 proposal Impact 判定本變更是否建立在其成果上、有則以 speclink change depends 逐一落檔」的指示，且該指示位於 validate 步驟之後、下一步建議之前

#### Scenario: 單一作用中變更時跳過

- **WHEN** ingest 更新的變更是唯一的作用中變更
- **THEN** 技能檔指示跳過重判、不執行 change depends 與 change rank，維持既有下一步建議

#### Scenario: 動詞拒絕時續行

- **WHEN** 代理人判定的前置已封存或會形成依賴環，change depends 以非零 exit code 拒絕
- **THEN** 技能檔指示回報拒絕訊息並續行下一個前置（其餘前置照常各自落檔），不重試、不改寫他方變更的 depends_on

#### Scenario: 僅動到同一段程式碼時不記為前置

- **WHEN** 代理人判定本變更只與另一作用中變更動到同一段程式碼，並未建立在其成果上
- **THEN** 技能檔指示不執行 change depends，改向使用者提出該重疊

#### Scenario: 提案中無 rank 者代寫插隊

- **WHEN** ingest 更新的變更為提案中、無 board_rank，更新後只剩 4 個 task 且無人依賴，前面有 30 個 task 的提案中變更 add-big
- **THEN** 技能檔指示執行 speclink change rank <本變更> --before add-big；動詞以已有 rank 拒絕時只口頭建議、不加 --force

#### Scenario: 已開工者不碰 rank

- **WHEN** ingest 更新的變更為進行中或已就緒
- **THEN** 技能檔指示只重判 depends_on，不執行 change rank

##### Example: 中途改需求後新增前置

| 作用中變更 | 本次 ingest 的變更 | 更新後的判定 | 落檔指令 | 後續 |
| --- | --- | --- | --- | --- |
| add-a、add-b | add-b | 新需求要用 add-a 新增的動詞 | speclink change depends add-b --on add-a | 下一次 /speclink-apply add-b 由 plan 守門擋到 add-a 封存 |
| add-a、add-b | add-b | 新需求與 add-a 無關 | （不執行） | 出邊回 apply，順序不變 |
| add-a、add-b | add-b | 新需求只和 add-a 動到同一段程式碼 | （不執行） | 向使用者提出與 add-a 的重疊，出邊回 apply |
| add-a、add-b、add-c | add-b | 新需求要用 add-a 與 add-c 的成果，但 add-c 已依賴 add-b | speclink change depends add-b --on add-a；speclink change depends add-b --on add-c（成環被拒） | add-a 照常落檔；回報 add-c 的拒絕訊息，不重試 |
| add-a、add-b | add-b（提案中、無 rank） | 新需求把 add-b 縮到 4 個 task，add-a 有 30 個且無人依賴；add-a 已有 board_rank，排在 add-b 前面 | speclink change rank add-b --before add-a | 兩者同波，配置順序 add-b 在前 |
| add-a、add-b | add-b（進行中） | 任何判定 | 只執行 change depends（如有） | 不碰 rank |
| add-b | add-b | （唯一作用中變更） | （跳過本步驟） | 出邊回 apply |


<!-- @trace
source: plan-requirement-overlap
updated: 2026-09-24T22:20:29+08:00
-->

---
### Requirement: ingest 參數可指定要更新的變更

技能檔（事實來源 crates/engine/speclink-core/assets/skills/ingest.md，經 init 與 update 渲染至 claude 與 codex 的技能目錄）SHALL 規定 ingest 參數的解析順序：參數含 `/` 或以 `.md` 結尾時 SHALL 當成計畫檔；否則代理人 SHALL 先以 `speclink list --json` 取得作用中變更名，參數等於其中一個時 SHALL 把該變更當成要更新的變更、以目前的對話內容（與該變更連結的討論結論）為需求來源，SHALL NOT 再當成計畫檔尋找，SHALL NOT 再詢問要更新哪個變更；參數不等於任何作用中變更名時 SHALL 當成計畫檔名稱，找不到計畫檔時 SHALL 回報錯誤並停止，錯誤訊息 SHALL 同時說明「不是作用中的變更名稱」與「找不到同名計畫檔」。不帶參數時 SHALL 維持既有行為。

#### Scenario: 參數是作用中變更名

- **WHEN** 作用中變更有 `add-auth` 與 `add-billing`，使用者執行 `/speclink-ingest add-auth`
- **THEN** 技能檔指示代理人更新 `add-auth`、以對話內容為來源，不尋找 `add-auth.md`、不詢問要更新哪個變更

#### Scenario: 參數是計畫檔路徑

- **WHEN** 使用者執行 `/speclink-ingest <計畫目錄>agile-discovering-rocket.md`
- **THEN** 技能檔指示代理人照既有流程讀取該計畫檔，再詢問或確認要更新的變更

#### Scenario: 參數是計畫檔名稱

- **WHEN** 作用中變更沒有名為 `agile-discovering-rocket` 者，使用者執行 `/speclink-ingest agile-discovering-rocket`，且計畫目錄有 `agile-discovering-rocket.md`
- **THEN** 技能檔指示代理人照既有流程使用該計畫檔

#### Scenario: 兩種都找不到

- **WHEN** 使用者執行 `/speclink-ingest add-ath`（拼錯），作用中變更沒有 `add-ath`，計畫目錄也沒有 `add-ath.md`
- **THEN** 技能檔指示代理人回報錯誤並停止，訊息說明 `add-ath` 不是作用中的變更名稱、也找不到同名計畫檔，不修改任何 artifact

#### Scenario: 技能檔含參數解析指示

- **WHEN** 技能再生後讀取 claude 與 codex 兩份 speclink-ingest 的 SKILL.md
- **THEN** 兩份技能檔都含「參數等於作用中變更名時當成要更新的變更」的指示，且該指示位於選擇變更的步驟之前

<!-- @trace
source: ingest-accepts-change-name
updated: 2026-10-07T20:24:30+08:00
-->

---
### Requirement: 新需求改到承諾行為時切回 spec-driven

ingest 技能 SHALL 在更新 artifact 之前讀取 `speclink status --change <name> --json` 的 `schemaName`。`schemaName` 為 `no-spec-change`，且帶入的新需求會新增、修改或移除正式規格承諾的行為時，技能 SHALL 先執行 `speclink change schema <name> spec-driven`，成功後在 proposal 補上 Capabilities 段、以 `speclink new artifact spec` 寫出 delta spec，再依新需求更新 design 與 tasks；切換被拒（例如有未結的驗證工單）時，技能 SHALL 回報 stderr 原因並停止，不得繞過切換直接寫 delta。帶入的新需求不改承諾的行為時，技能 SHALL 保持 schema 不變。技能 SHALL NOT 自行把 spec-driven 變更切到 no-spec-change；只有使用者明確要求、且變更已沒有 delta spec 時才執行。

#### Scenario: 不改規格變更帶入改行為的需求

- **WHEN** 對 schema 為 no-spec-change 的變更 tidy 執行 ingest，新需求要求 `speclink list --json` 多一個欄位，而正式規格承諾了該輸出的形狀
- **THEN** 技能先執行 `speclink change schema tidy spec-driven`，再在 proposal 補 Capabilities、寫出對應的 delta spec 並更新 tasks，摘要說明 schema 已切換及原因

#### Scenario: 切換被拒時停止

- **WHEN** 同上情境，但 tidy 有未結的驗證工單，`speclink change schema` 以非零 exit code 拒絕
- **THEN** 技能回報 stderr 的原因與 `speclink verify discard tidy` 的提示並停止，沒有寫入任何 delta spec

#### Scenario: 不改行為的需求維持 schema

- **WHEN** 對 schema 為 no-spec-change 的變更執行 ingest，新需求只是再多搬一個內部函式
- **THEN** 技能不執行 `speclink change schema`，只更新 design 與 tasks

<!-- @trace
source: change-schema-verb
updated: 2026-10-22T16:43:20+08:00
-->

---
### Requirement: 既有 artifact 的更新經動詞整份寫回

ingest 技能 SHALL 以動詞讀寫它更新的每一份 artifact：更新前以 speclink artifact cat 讀出全文，在全文上合併新內容，再以 speclink new artifact 帶 --stdin --force 整份寫回；delta spec 以 speclink new artifact spec <capability> 寫回。技能 SHALL 寫明合併時不移除既有內容。被更新的變更在 speclink list --json 的項目帶 worktree 時，讀取、整份寫回與修正的指令 SHALL 指示從它的 worktree.path 執行，使更新落在 apply 讀取的那一份副本。更新任務清單時，技能 SHALL 寫明既有的每一行任務原樣保留——勾選狀態與行尾的識別註解都不變——新任務加在既有任務之外。讀取其他進行中變更的提案與 spec 撰寫語言的說明 SHALL 與 propose 技能相同（含「specs 的指示寫明哪些名稱照正式規格的原文」這一句）。取得指示的步驟 SHALL 寫明 delta 規格的三種寫法：指示以 speclink instructions specs 取得，整個變更只有一份、不帶 capability；讀取以 speclink artifact cat specs/<capability>；寫回以 speclink new artifact spec <capability>。最後的摘要 SHALL 有一項列出這次更新改到的既有需求名稱與情境名稱，每一筆寫成「舊名稱 → 新名稱」；沒有改到任何名稱時 SHALL NOT 列這一項。整份寫回被引擎拒絕時，技能 SHALL 指示停下來告訴使用者原因，SHALL NOT 指示改用直接編輯檔案。技能全文 SHALL NOT 提及 config.yaml。

#### Scenario: 更新以讀出再整份寫回表述

- **WHEN** 檢視生成的 ingest 技能中更新既有提案的步驟
- **THEN** 該步驟指名 speclink artifact cat 與 speclink new artifact 帶 --stdin --force

#### Scenario: 已完成的任務原樣保留

- **WHEN** 依 ingest 技能對一個已完成兩項任務的變更新增一項任務
- **THEN** 寫回的任務清單裡，原有兩項仍是勾選的且行尾的識別註解與寫回前相同；新任務是未勾選的

#### Scenario: 寫回被拒絕時停下來

- **WHEN** 檢視生成的 ingest 技能中整份寫回的說明
- **THEN** 它寫明引擎拒絕覆寫時要停下來告訴使用者，沒有指示直接編輯檔案

#### Scenario: remote 模式下更新提案

- **WHEN** 於 remote 模式依 ingest 技能把新需求併進既有的提案
- **THEN** server 上的提案含原有內容與新內容；過程沒有讀寫 checkout 內的任何規格檔

#### Scenario: worktree 裡的變更寫回 worktree 副本

- **WHEN** 檢視生成的 ingest 技能中讀取既有 artifact 與整份寫回的步驟
- **THEN** 它寫明變更帶 worktree 時，這些指令從該變更的 worktree.path 執行

#### Scenario: 取指示的步驟分清三種寫法

- **WHEN** 檢視生成的 ingest 技能中取得指示的步驟
- **THEN** 它寫明 delta 規格的指示是 speclink instructions specs、不帶 capability，並指名讀取用 speclink artifact cat specs/<capability>、寫回用 speclink new artifact spec <capability>

#### Scenario: 摘要步驟列出改到的名稱

- **WHEN** 檢視生成的 ingest 技能中最後的摘要步驟
- **THEN** 摘要的項目含改到的需求與情境名稱，寫明每一筆是舊名稱到新名稱，並寫明沒有改到名稱時不列

#### Scenario: 把 ADDED 的 delta 規格改成規格語言時回報改名

- **WHEN** 規格語言是繁體中文，變更有一份內文與名稱都是英文的 ADDED delta 規格，依 ingest 技能把它改成規格語言
- **THEN** 寫回的 delta 規格裡需求與情境的名稱是繁體中文；回給使用者的摘要逐一列出每個改掉的名稱，格式是舊名稱 → 新名稱

#### Scenario: MODIFIED 的需求名稱不翻譯

- **WHEN** 規格語言是繁體中文，正式規格有一條名稱是英文的需求，變更的 delta 規格以 MODIFIED 改寫它，依 ingest 技能把這份 delta 規格的內文改成規格語言
- **THEN** 寫回的 delta 規格裡這條需求的名稱與正式規格逐字相同；speclink validate 該變更的結果是 valid；摘要不列這條需求的改名

##### Example: 改名的摘要

- **GIVEN** delta 規格有 ADDED 的需求「Issue tokens at the token endpoint」，底下有情境「Issue a token for a valid client」
- **WHEN** 依 ingest 技能把這份 delta 規格改成繁體中文
- **THEN** 摘要含兩筆：Issue tokens at the token endpoint → 在 Token 端點簽發 Token，以及 Issue a token for a valid client → 為合法的用戶端簽發 Token


<!-- @trace
source: spec-names-and-instructions-ids
updated: 2026-11-24T22:27:56+08:00
-->

---
### Requirement: 收尾摘要回報本次更新的內容

渲染產出的 speclink-ingest 技能檔 SHALL 規定：收尾摘要除了既有的項目（使用的來源、變更名稱與位置、建立或更新的文件、改了名的需求與情境、驗證結果），再回報下列四項。對話用語是 plain 或 technical 都 SHALL 回報；差別只在說法。

| 項目 | 內容 | 資料來源 | 沒有內容時 |
| ---- | ---- | -------- | ---------- |
| 這次更新後會改變的行為 | 和更新前相比，多了、改了、少了哪些使用者或呼叫者看得到的行為，一項一行 | 這次寫回的規格差異與寫回前的內容相比 | 寫明這次更新沒有改到行為 |
| 不做什麼 | 更新後這個變更明確排除的範圍 | 設計文件的 Non-Goals；沒有設計文件時取提案的 Non-Goals | 寫明沒有列出排除的範圍 |
| 沒決定的問題 | 題數；三題以內逐題列出 | 設計文件的 Open Questions | 寫明沒有未決的問題 |
| 要人親手做的事 | 每一項還沒完成、帶 `[M]` 標記的任務在做什麼 | 任務清單 | 寫明沒有要親手做的事 |

- 四項的資料 SHALL 取自以 speclink artifact cat 讀回的文件。讀回之後又寫回的文件 SHALL 以最後一次寫回的全文為準。
- 「這次更新後會改變的行為」在 plain 時 SHALL 用一句話講行為，SHALL NOT 只列需求名稱。
- 摘要之後技能 SHALL 照舊提出下一步的建議並停止，SHALL NOT 自動開始實作。
- 技能檔的文字 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變；摘要本身用對話的語言。
- 此為刻意變更：摘要多四項；技能其餘步驟維持既有位元級輸出。

#### Scenario: 技能檔的摘要步驟列出四項

- **WHEN** 渲染 claude 與 codex 工具的 speclink-ingest 技能檔，檢視收尾摘要的步驟
- **THEN** 摘要的項目含既有五項與新增四項：這次更新後會改變的行為、不做什麼、沒決定的問題、要人親手做的事；每一項寫明資料來源與沒有內容時的說法；步驟寫明 plain 與 technical 都回報

#### Scenario: 這次更新沒有改到行為

- **WHEN** 檢視同一步驟對「只改了任務或設計、規格差異沒有變」的規定
- **THEN** 「這次更新後會改變的行為」一項寫明這次更新沒有改到行為，其餘三項照常回報

#### Scenario: 摘要之後照舊停止

- **WHEN** 檢視同一步驟的結尾
- **THEN** 步驟照舊規定提出下一步建議後停止，不呼叫 apply

<!-- @trace
source: skill-plain-conversation-examples
updated: 2026-12-04T09:04:55+08:00
-->