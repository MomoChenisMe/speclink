# lookup-skill Specification

## Purpose

speclink-lookup 技能的內容契約：從正式規格、進行中的變更與討論記錄回答「規格對某件事怎麼寫、有沒有變更正在改它」，名稱優先比對、讀取有上限、答案逐句標示來源、查不到時照實說明，全程唯讀且不依賴其他技能。本 capability 不管功能的來歷（屬 trace-skill）、不管手冊的生成與導覽（屬 manual-skill），也不管程式碼現在怎麼運作。

## Requirements

### Requirement: 查詢順序與讀取上限

speclink-lookup 技能 SHALL 規定一個固定的查詢順序，先看有哪些文件，再讀內容。技能的事實來源是 crates/engine/speclink-core/assets/skills/lookup.md，經 init 與 update 渲染至各工具的技能目錄。

技能檔 SHALL 依序規定下列步驟：

1. 執行 `speclink list --json`，取得進行中的變更：每個變更的名稱、`deltaCapabilities`（它要新增或修改的 capability；沒有 delta 時這個欄位不存在或是空的）與 `worktree`（變更在 worktree 裡時才有）。
2. 執行 `speclink list --specs --json`，以問題的關鍵字比對正式規格的名稱；同一組關鍵字也比對步驟 1 的變更名稱與 `deltaCapabilities`。名稱命中的 capability 是候選；名稱命中的變更，它的 `deltaCapabilities` 列出的 capability 也是候選。
3. 步驟 2 沒有任何名稱命中時，執行 `speclink list --specs --json --detail`，以每份規格的目的摘要比對。有名稱命中時 SHALL NOT 執行這個指令。
4. 候選的正式規格依「命中最多關鍵字者在前，同分依指令列出的順序」排列；以 `speclink show <capability> --item-type spec` 讀前 3 份，其餘候選只列出名稱，SHALL NOT 讀取。
5. 對 `deltaCapabilities` 含有候選 capability 的每個進行中變更，以 `speclink artifact cat specs/<capability> --change <name>` 讀它的 delta，最多讀 3 份；沒讀的變更 SHALL 仍在答案列出名稱。該變更的清單項目帶有 `worktree` 時，這個指令 SHALL 在 `worktree.path` 執行。
6. 正式規格與進行中的變更沒有回答完問題時，執行 `speclink discuss search <keyword>... --json`，再以 `speclink discuss show <slug>` 讀最多 3 份記錄，主題命中的在前。規格已經回答完問題時 SHALL NOT 搜尋討論。

每一個上限都以「最相關的在前」取捨；技能檔 SHALL 規定被上限擋下、沒有讀取的項目在答案中列出名稱。

#### Scenario: 名稱命中時不讀全部規格的摘要

- **WHEN** 專案有 92 份正式規格，其中 node-sdk 與 skill-routing 的名稱含有問題的關鍵字，模型依渲染出的 speclink-lookup 技能檔回答問題
- **THEN** 模型執行 `speclink list --json` 與 `speclink list --specs --json`，以 `speclink show node-sdk --item-type spec` 與 `speclink show skill-routing --item-type spec` 讀取兩份規格；沒有執行 `speclink list --specs --json --detail`

#### Scenario: 名稱沒有命中時改用目的摘要

- **WHEN** 問題的關鍵字是「登入」，沒有任何正式規格、變更名稱或 `deltaCapabilities` 含有它
- **THEN** 技能檔規定執行 `speclink list --specs --json --detail`，以每份規格的目的摘要找出候選

#### Scenario: 候選超過三份

- **WHEN** 名稱比對得到 5 份候選的正式規格
- **THEN** 技能檔規定只讀排在前面的 3 份，另外 2 份在答案中只列出名稱，並說明它們沒有被讀取

##### Example: 讀取上限

| 項目 | 上限 | 超過時 |
| --- | --- | --- |
| 正式規格全文（`speclink show <capability> --item-type spec`） | 3 份 | 其餘候選只列名稱 |
| 進行中變更的 delta（`speclink artifact cat specs/<capability> --change <name>`） | 3 份 | 其餘變更只列名稱 |
| 討論記錄全文（`speclink discuss show <slug>`） | 3 份 | 其餘命中只列 slug |

#### Scenario: 變更在 worktree 裡

- **WHEN** `speclink list --json` 中變更 add-oauth 的項目帶有 `worktree`，其 `path` 為 /repo/.worktrees/add-oauth，且 `deltaCapabilities` 含 oauth-login
- **THEN** 技能檔規定 `speclink artifact cat specs/oauth-login --change add-oauth` 在 /repo/.worktrees/add-oauth 執行

#### Scenario: 規格已回答時不搜尋討論

- **WHEN** 讀到的正式規格已經回答問題的每一個部分
- **THEN** 技能檔規定不執行 `speclink discuss search`


<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->

---
### Requirement: 答案逐句標示來源

speclink-lookup 技能 SHALL 規定答案的每一句陳述都歸在三種來源之一，並寫出這個來源的名稱。

| 來源 | 答案中的說法 | 必須寫出的名稱 |
| --- | --- | --- |
| 正式規格 | 已生效 | capability 名稱與 Requirement 標題 |
| 進行中的變更 | 還沒生效，封存後才成為正式規格 | 變更名稱與 capability 名稱 |
| 討論記錄 | 已決定但還沒寫成規格；記錄沒有結論時說「還在討論、沒有決定」 | 討論的 slug |

技能檔另 SHALL 規定：

- 正式規格與進行中的變更對同一件事的寫法不同時，答案 SHALL 兩者都寫：現在的規定，以及該變更封存後會變成什麼。
- 找不到來源的陳述 SHALL NOT 出現在答案中。
- 答案在對話中回覆，SHALL NOT 寫成檔案或記錄。

#### Scenario: 同一件事在規格與變更中寫法不同

- **WHEN** 正式規格 node-sdk 的 Requirement「dispatch 的輸入輸出契約」規定 `--help` 以錯誤回傳，進行中的變更 agent-tool-flags-and-help 的 delta 把它改成回傳 `{ output }`
- **THEN** 依技能檔寫出的答案先說明現在的規定並標示來源為正式規格 node-sdk 的「dispatch 的輸入輸出契約」，再說明變更 agent-tool-flags-and-help 封存後的規定並標明還沒生效

#### Scenario: 只有進行中的變更提到

- **WHEN** 沒有任何正式規格涵蓋 OAuth，進行中的變更 add-oauth 的 `deltaCapabilities` 含 oauth-login
- **THEN** 依技能檔寫出的答案說明正式規格目前沒有涵蓋 OAuth，並說明變更 add-oauth 要新增 capability oauth-login、還沒生效；答案不把 delta 的內容說成已生效的規定

#### Scenario: 討論還沒有結論

- **WHEN** `speclink discuss search` 命中的記錄狀態是 open，沒有結論
- **THEN** 依技能檔寫出的答案寫出該記錄的 slug，並說明這件事還在討論、沒有決定


<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->

---
### Requirement: 查不到時照實回答

speclink-lookup 技能 SHALL 規定：查詢步驟全部做完仍沒有來源能回答問題時，答案說明沒有查到，並列出查過的範圍。

技能檔 SHALL 規定下列各項：

- 查過的範圍 SHALL 含：比對過的正式規格份數、看過的進行中變更名稱（沒有時說明沒有）、搜尋討論用的關鍵字。
- 執行 `speclink list --specs --json` 之前，答案 SHALL NOT 說正式規格沒有涵蓋，也 SHALL NOT 說某份文件不是正式規格。
- 答案 SHALL NOT 以程式碼、一般知識或推測補上規格沒有寫的內容。
- 任一個 speclink 指令失敗時，答案 SHALL 寫出失敗的指令與錯誤訊息，並說明哪一部分因此沒有查；SHALL NOT 把沒有查到說成規格沒有涵蓋。

#### Scenario: 三種來源都沒有

- **WHEN** 專案有 92 份正式規格、2 個進行中的變更 add-a 與 add-b，問題的關鍵字是「計費」，名稱、目的摘要與討論搜尋都沒有命中
- **THEN** 依技能檔寫出的答案說明沒有查到計費的規定，並列出：比對了 92 份正式規格的名稱與目的摘要、看了進行中的變更 add-a 與 add-b、以「計費」搜尋了討論記錄

#### Scenario: 指令失敗

- **WHEN** `speclink discuss search` 以錯誤結束
- **THEN** 依技能檔寫出的答案寫出這個指令與它的錯誤訊息，說明討論記錄沒有查；規格與變更已查到的內容照常回答


<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->

---
### Requirement: 唯讀且不依賴其他技能

speclink-lookup 技能 SHALL 只讀取、不寫入，而且只靠讀取動詞就能完成全部步驟。

技能檔 SHALL 符合下列各項：

- 步驟使用的 speclink 動詞只有 `list`、`show`、`artifact cat`、`discuss search`、`discuss show`；SHALL NOT 含建立、修改、封存或蓋章的動詞。
- 步驟 SHALL NOT 要求讀取或搜尋程式碼，SHALL NOT 要求執行 git 指令。
- 編號步驟 SHALL NOT 引用其他技能。對 trace 與 manual 的轉介 SHALL 只出現在結尾段，並明文為建議，SHALL NOT 自動呼叫。
- 技能檔 SHALL NOT 含規格資料夾的路徑，使同一份內容在本機專案、遠端專案與內嵌宿主都能使用。
- 為 Claude 渲染時，frontmatter SHALL 含 `context: fork`、`agent: Explore` 與禁用 Edit、Write 的 `disallowedTools`；其他工具與自訂描述子的渲染 SHALL NOT 含這三項。

#### Scenario: 宿主只提供這一支技能

- **WHEN** 宿主以 `skills.render('lookup', { target: 'neutral', invocation: 'tool-call', checkout: false, skills: ['lookup'] })` 渲染
- **THEN** 渲染成功；`## Harness limits` 段列出的技能只有 `speclink-lookup`；段落之外的內容與不傳 `skills`、`checkout`（`specInCheckout: false`）時的渲染相同；每一個編號步驟都不含其他技能的名稱

#### Scenario: 沒有 checkout 時不少任何步驟

- **WHEN** 檢視以 `checkout: false` 渲染的 speclink-lookup 技能檔
- **THEN** 編號步驟中沒有讀取程式碼檔、搜尋程式碼或執行 git 的步驟，所以 `## Harness limits` 的說明不會讓任何步驟被略過

#### Scenario: Claude 版以唯讀子代理執行

- **WHEN** 於全新目錄以 tools=[claude,codex] 執行 `speclink init`
- **THEN** .claude/skills/speclink-lookup/SKILL.md 的 frontmatter 含 `context: fork`、`agent: Explore` 與 `disallowedTools`；.agents/skills/speclink-lookup/SKILL.md 不含這三項


<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->

---
### Requirement: 技能中的指令受共用解析守門

repo SHALL 備有一個測試，確保 speclink-lookup 技能原稿中寫的每一個 speclink 指令都是引擎認得、而且宿主能執行的寫法。

這個測試隨 `cargo test -p speclink-verbs` 執行，SHALL 依下列方式檢查：

- 從技能原稿取出每一個以 `speclink ` 開頭的行內程式碼與程式碼區塊行。
- 把佔位符（`<capability>`、`<name>`、`<slug>`、`<keyword>...`）換成範例值後，交給 dispatch 使用的共用動詞解析。
- 任一個指令被解析拒絕，或解析後只能在 CLI 執行時，測試 SHALL 失敗（非零 exit code），失敗訊息 SHALL 含技能名稱 lookup、該指令的原文與解析回報的訊息。
- 取出的指令少於 6 個時測試 SHALL 失敗，避免擷取方式失效後測試空轉通過。

#### Scenario: 技能中的指令全部可解析

- **WHEN** 技能原稿的指令是 `speclink list --json`、`speclink list --specs --json`、`speclink list --specs --json --detail`、`speclink show <capability> --item-type spec`、`speclink artifact cat specs/<capability> --change <name>`、`speclink discuss search <keyword>... --json` 與 `speclink discuss show <slug>`，執行 `cargo test -p speclink-verbs`
- **THEN** 測試通過

#### Scenario: 旗標改名後測試失敗

- **WHEN** `list` 的 `--specs` 旗標改名為 `--canon`，技能原稿仍寫 `speclink list --specs --json`，執行 `cargo test -p speclink-verbs`
- **THEN** 測試失敗，exit code 非零；訊息含 lookup、`speclink list --specs --json` 與解析回報的不認得的旗標

#### Scenario: 技能寫了不存在的子指令

- **WHEN** 技能原稿寫著 `speclink list specs --json`
- **THEN** 測試失敗，訊息含 lookup 與 `speclink list specs --json`


<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->

---
### Requirement: 技能資產發佈

speclink-lookup 技能 SHALL 登記在單一的技能清單中，隨 init 與 update 發佈到每個專案與每個工具。

- 清單中的名稱 SHALL 是 `lookup`，描述 SHALL 以 `Use when ` 開頭，先說明觸發情境（有人問規格對某件事怎麼寫，或有沒有變更正在改它），再以一句話說明產出。
- claude、codex、copilot、pi、cursor 五個內建工具與自訂描述子 SHALL 都產生這支技能；它 SHALL NOT 受 worktree 政策控制。
- 本機專案與遠端專案執行 `speclink init`、`speclink update` 的結果 SHALL 相同：技能目錄含 speclink-lookup 技能檔。
- Node SDK 的 `skills.list()` SHALL 含 `lookup`，`skills.render('lookup', …)` SHALL 回傳技能內容。
- 渲染產物由 golden 快照測試保護；快照更新屬刻意變更。

#### Scenario: update 後技能檔存在

- **WHEN** 於已初始化、tools 為 claude 與 codex 的專案執行 `speclink update`
- **THEN** .claude/skills/speclink-lookup/SKILL.md 與 .agents/skills/speclink-lookup/SKILL.md 存在，內容與資產事實來源一致；指令以 exit code 0 結束

#### Scenario: 遠端專案同樣產生

- **WHEN** 於連到遠端的 checkout（規格資料夾不在這個 checkout）執行 `speclink update`
- **THEN** 技能目錄含 speclink-lookup 技能檔，內容不含規格資料夾的路徑

#### Scenario: SDK 列得到這支技能

- **WHEN** 宿主呼叫 `skills.list()`
- **THEN** 回傳的清單含 `name` 為 `lookup` 的項目，其 `description` 以 `Use when ` 開頭

#### Scenario: 不認得的技能名稱照舊被拒絕

- **WHEN** 宿主呼叫 `skills.render('lookups', { target: 'neutral' })`
- **THEN** 呼叫以錯誤拒絕，行為與其他不存在的技能名稱相同

<!-- @trace
source: lookup-skill
updated: 2026-12-04T14:32:06+08:00
-->