# improve-skill Specification

## Purpose

/speclink-improve 技能的內容：以六步骨架渲染到 claude 與 codex 兩種工具、掃描精髓段在渲染時逐字保留，以及掃描出的改進候選以討論記錄承載。本 capability 保證改進掃描的結果落成可繼續討論的文件而非一次性輸出，且兩種工具拿到的指引內容一致。

## Requirements

### Requirement: improve 技能以六步骨架渲染至兩工具

內嵌 speclink-improve 技能(事實來源 crates/engine/speclink-core/assets/skills/improve.md,經 init 與 update 渲染至 claude 與 codex 工具技能目錄)SHALL 以六步骨架規定流程:載入詞彙(speclink language show)、防重提檢查、範圍收斂、掃描、建記錄呈現 candidates、grilling 收斂;並 SHALL 標示技能僅由使用者發起、模型 SHALL NOT 自行觸發、SHALL NOT 於流程中實作程式碼。防重提檢查 SHALL 規定:開場以範圍關鍵字執行 speclink discuss search(--json)取得在途與封存討論中 Ruled out 與結論的命中,閱讀順序 SHALL 將 kind 為 improve 且同範圍的舊記錄排前;已否決方案 SHALL NOT 再列為 candidate,除非敘明當時否決理由已失效;並讀取 speclink list 的 in-flight changes,與其重疊區域的 candidate SHALL NOT 提出。技能檔 SHALL NOT 再指示以 speclink discuss list --archived 後逐筆 show 作為防重提的讀取方式。本能力屬 Speclink 自身延伸;渲染產物內容由 speclink-core 的 render_golden 測試(cargo test)保護,golden 快照更新屬刻意變更。

#### Scenario: 渲染產物含六步骨架

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-improve 技能檔 SHALL 依序含載入詞彙、防重提檢查、範圍收斂、掃描、建記錄呈現 candidates、grilling 收斂六步,且含「僅使用者發起」與「不得實作」的限定

#### Scenario: 防重提檢查涵蓋已封存討論與 in-flight changes

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的防重提段落
- **THEN** 內容 SHALL 規定以 speclink discuss search 取得已封存與在途討論的 Ruled out 與結論命中以排除已否決方案、同範圍舊 improve 記錄排前閱讀,並規定避開 in-flight changes 的重疊區域;SHALL NOT 含 speclink discuss list --archived 後逐筆 show 的指示


<!-- @trace
source: discuss-search-recall
updated: 2026-09-05
-->

---
### Requirement: 掃描精髓段逐字保留

渲染產出的 speclink-improve 技能檔 SHALL 完整保留源自 improve-codebase-architecture 的掃描精髓,SHALL NOT 濃縮:(1) 範圍收斂——使用者點名方向(模組/子系統/痛點)時 SHALL 直接採用並跳過推斷;否則 SHALL 以 git log 熱點推斷並加權近期常變區域,輔以 speclink/changes/archive 的 touched 記錄;熱點分散無焦點時 SHALL 放寬網。(2) 掃描 SHALL 列出全部六條 friction 訊號:概念理解需跳多個小模組、interface 複雜度逼近實作的 shallow module、為測試抽純函式但 bug 藏在呼叫端、緊耦合跨 seam 洩漏、難以透過現行 interface 測試的區域、以及分組只靠檔名猜(同一概念的檔案散在平鋪目錄、讀者靠前綴或字母序重拼分組,或目錄與既有設計文件的分層對不上);並 SHALL 保留「有機探索、不逐條打勾」的精神敘述。(3) deletion test SHALL 為前五條訊號的 candidate 准入判準:刪除後複雜度集中才成立,僅搬家不成立。(4) 掃描機制 SHALL 規定 inline 為預設,僅於未指定方向或範圍跨 crate 時派 Explore subagent,且數量硬上限為 2。(5) 第六條訊號 SHALL 帶自己的准入測試,緊接 deletion test 段落敘明:改問讀者預測測試(第一次打開該目錄的人能否不靠搜尋預測功能住哪、哪些檔案是一組),且 candidate 須同時滿足三條件——分組有客觀依據(模組引用方向、既有設計文件的分層、對外連結)、對呼叫者不可見(既有路徑經根層 re-export 維持,無法 re-export 的面以守門測試斷言無殘留舊路徑)、搬移本身即整個變更(需要每個呼叫端改路徑的只是搬家,SHALL NOT 列為 candidate);candidate 同時命中前五條訊號與第六條時 SHALL 先以 deletion test 裁決,刪除後複雜度集中者屬程式碼 candidate、第六訊號只涵蓋原樣搬移者。

#### Scenario: 六條 friction 訊號逐條在列

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的掃描段落
- **THEN** 六條 friction 訊號 SHALL 逐條出現,且 deletion test 以「複雜度集中才算、搬家不算」的判準敘述並限定於前五條

#### Scenario: 第六訊號帶讀者預測測試

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔 deletion test 段落之後的內容
- **THEN** 內容 SHALL 敘明第六訊號不適用 deletion test、改問讀者預測測試,並列出分組有客觀依據、對呼叫者不可見、搬移即整個變更三條件;claude 與 codex 兩工具的技能實例 SHALL 同步含此段

#### Scenario: subagent 上限與觸發判準

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的掃描機制段落
- **THEN** 內容 SHALL 規定 inline 為預設、Explore subagent 僅於未指定方向或跨 crate 時派出、硬上限 2


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: candidates 以討論記錄承載

渲染產出的 speclink-improve 技能檔 SHALL 規定:掃描完成後以 speclink discuss new 帶 --kind improve 與 --slug(慣例 improve-<範圍>)建立討論記錄,candidates 以 Round 1(mode 標籤 scan)記錄,每個 candidate SHALL 含 Files、Problem、Solution、Wins、建議強度(強烈建議/值得探索/尚屬臆測三級)五欄位,結尾 SHALL 含首選建議並詢問使用者深入哪一個。grilling SHALL 沿用一次一題、提案帶證據的紀律,interface depth check SHALL 對每個被挑中的 candidate 無條件執行;對第六訊號(分組只靠檔名猜)的 candidate,四問 SHALL 改為分組邊界的客觀來源、既有路徑靠什麼維持不變、搬移前盤點的路徑風險(內嵌路徑的公開網址、tag 觸發或依路徑篩選的 CI workflow、以相對路徑寫的建置期檔案引入、跨套件 path 相依)、以及回到平鋪讀者失去什麼,並 SHALL 附帶兩條做法:測試鏡射原始碼分組搬移(內嵌測試逾行數門檻時搬至同名子檔)、切刀依路徑相依排序(先動目錄本身的刀、再動目錄內分組的刀,SHALL NOT 以 worktree 平行)。收斂 SHALL 走 conclude,經 promote 或 link 扇出變更;結論規劃分期立案(規劃了好幾刀,或有先等的刀)時 conclude SHALL 帶 --hold 一次,hold 不因不帶 --last 的轉出而清除、只由不帶 --hold 的 conclude、speclink discuss archive 或帶 --last 的轉出解除,最後一刀 SHALL 由 propose 於轉出時帶 --last、其後最後一個轉出變更封存時記錄自動隨行封存,SHALL NOT 教執行 speclink discuss archive 作為常態收尾;忘了帶 --last 時 SHALL 註明執行 speclink discuss archive <slug> 一次收尾;未帶旗標的記錄在最後一個轉出變更封存時隨行封存、之後的刀 SHALL 走新討論;使用者全數否決時 SHALL 仍以 conclude(記明不做與理由)加 archive 收尾,SHALL NOT discard。

#### Scenario: candidates 記錄形式

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的建記錄段落
- **THEN** 內容 SHALL 規定 discuss new 帶 --kind improve、Round 1 以 mode 標籤 scan 記錄、candidate 五欄位與三級建議強度、結尾首選建議

#### Scenario: 全數否決仍留記錄

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的收斂段落
- **THEN** 內容 SHALL 規定全數否決時走 conclude 加 archive,並 SHALL 含禁止 discard 的敘述

#### Scenario: 分期立案帶 --hold

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔的扇出段落
- **THEN** 內容 SHALL 規定結論規劃分期立案時 conclude 帶 --hold 一次、hold 只由不帶 --hold 的 conclude、discuss archive 或帶 --last 的轉出解除、最後一刀由 propose 帶 --last 轉出且最後一個封存自動收尾、忘帶 --last 時執行 discuss archive 一次收尾、未帶旗標時後續刀走新討論;SHALL NOT 含「旗標由下一次轉出清除」與「最後一刀封存後手動 discuss archive 收尾」的常態敘述;claude 與 codex 兩工具的技能實例與 render golden SHALL 同步反映

#### Scenario: 第六訊號的深度四問對應版

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔 grilling 段落的 interface depth check 條目
- **THEN** 內容 SHALL 於既有四問之後規定第六訊號的對應四問(分組來源、路徑維持、路徑風險盤點、讀者預測測試)取代既有四問,並含測試鏡射搬移與切刀依路徑相依排序、不以 worktree 平行的敘述;Guardrails 的 deletion test 一條 SHALL 註明第六訊號改答讀者預測測試


<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->

---
### Requirement: conclude 範例與討論結論條列規則同形

渲染產出的 speclink-improve 技能檔中，兩個 `speclink discuss conclude improve-<scope> --stdin` 指令範例（收斂轉出與全數否決）的 Conclusion 欄位 SHALL 與 discuss-skill「討論記錄的樹慣例與格式不變」的結論條列規則同形：`**Rejected alternatives**:` 標頭後 SHALL 緊接 `- ` 起頭的條列行；收斂轉出範例的 `**Decision**:` 行之後 SHALL 緊接 `- ` 條列行，並含多刀 bullet `**cut N \`change-name\`**：` 與其縮排子項；全數否決範例的 Decision 為一句「不做」定論、SHALL 得維持單行；`**Deferred**:` 行 SHALL 示範 `- ` 一點一行的形狀或單寫 none。claude 與 codex 兩工具的技能實例與 render golden SHALL 同步反映。

#### Scenario: 兩個 conclude 範例為條列形

- **WHEN** 檢視 claude、codex、neutral 三種渲染目標產出的 speclink-improve 技能檔
- **THEN** 收斂轉出範例的 `**Decision**:` 與 `**Rejected alternatives**:` 行之後各緊接一行 `- ` 條列、`- **cut N \`change-name\`**：` 行之後緊接縮排子項；全數否決範例的 `**Rejected alternatives**:` 之後緊接 `- ` 條列、Decision 維持一句單行；兩個範例的 `**Deferred**:` 行示範 `- ` 形狀

#### Scenario: 全數否決仍以一句定論起頭

- **WHEN** agent 依更新後的 improve 技能為全數否決的掃描寫入結論
- **THEN** Decision 為一句「不做」定論而不強制條列；Rejected alternatives 每個 candidate 一行「方案——落敗理由」


<!-- @trace
source: optimize-skill-prompts
updated: 2026-10-08T16:45:46+08:00
-->

---
### Requirement: 改進討論記錄的撰寫語言依 locale

渲染產出的 speclink-improve 技能檔 SHALL 在記錄 candidates 的步驟規定記錄的撰寫語言：以 `speclink workflow-config show --json` 讀取 `locale` 欄位，記錄的 topic、Context、各輪內容與結論散文 SHALL 以該語言撰寫——`tw` 為繁體中文、`ja` 為日文、`en` 或 null 為英文；指令失敗時 SHALL 以英文撰寫。improve 的 topic 由模型撰寫，因此同樣依 `locale`。欄位標記（`**Focus**:`、`**Position**:`、`**Ruled out**:`、`**Open**:` 與結論各欄位標籤）、固定標記（單字 `none`、``**cut N `change-name`**:`` 刀頭與 **Capture to** 的值）、slug（`improve-<scope>`）、mode 標籤 `scan`、指令行與程式碼 SHALL 維持英文。因記錄散文依 `locale` 撰寫，防重提檢查的 `speclink discuss search` SHALL 同時以 `locale` 語言的關鍵字與英文識別字（crate、模組、指令名）搜尋。結尾自我檢查清單 SHALL 以一句話指回此規則。對話本身的語言依共用對話語言段落，SHALL NOT 由 `locale` 決定。

此為刻意變更：變更前技能未規定記錄語言；變更後依 `locale`，未設定 `locale` 時為英文。

#### Scenario: 渲染產物含記錄語言規則

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** speclink-improve 技能檔在記錄 candidates 的步驟含讀取 `speclink workflow-config show --json` 的 `locale` 欄位、依該語言撰寫 topic 與記錄散文、欄位標記與固定標記及 slug 維持英文的規定；防重提檢查步驟含以 `locale` 語言與英文識別字一起搜尋的規定

#### Scenario: 防重提檢查用兩種語言的關鍵字

- **WHEN** 專案設 `locale: tw`，improve 在掃描前執行防重提檢查
- **THEN** 傳給 `speclink discuss search` 的關鍵字同時含繁體中文詞與英文識別字（例如 crate 名），以命中以繁體中文撰寫的既有否決行

#### Scenario: locale ja 時記錄為日文

- **WHEN** 專案設 `locale: ja`，使用者以繁體中文執行 improve 並完成掃描
- **THEN** Agent 以繁體中文跟使用者對話；新建記錄的 topic、Context 與 Round 1 的 candidates 內容為日文，slug 為 `improve-<scope>` 的英文形式

##### Example: 記錄的撰寫語言

| locale | 記錄的 topic 與散文 | 欄位標記、slug 與 mode 標籤 |
| ------ | ------------------- | --------------------------- |
| tw | 繁體中文 | 英文 |
| ja | 日文 | 英文 |
| en | 英文 | 英文 |
| 未設定 | 英文 | 英文 |

<!-- @trace
source: skill-conversation-language
updated: 2026-10-16T23:14:02+08:00
-->

---
### Requirement: 結論的刀可寫多個變更名稱

內嵌 speclink-improve 技能（事實來源 crates/engine/speclink-core/assets/skills/improve.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 在結論範本的說明寫明：一刀預計轉出成多個變更時，那一刀的粗體內 SHALL 寫入每一個變更名稱，各自以反引號包住（``**cut N `change-a` `change-b`**``）。這句說明 SHALL 與 speclink-discuss 技能的同一句規定一致。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: improve 的結論範本說明多個名稱

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔（claude 與 codex 兩工具）的結論範本
- **THEN** 內容 SHALL 寫明一刀轉出成多個變更時粗體內寫入每一個名稱，並含 ``**cut N `change-a` `change-b`**`` 這種寫法的例子；render golden SHALL 同步反映

<!-- @trace
source: discuss-set-cut
updated: 2026-11-28T20:54:08+08:00
-->

---
### Requirement: 改進結論標出先等的刀

improve 技能寫多刀的結論時，SHALL 照討論技能「先等的刀在結論寫明等什麼」的規定標出先等的刀。

- 兩個技能的這段規定 SHALL 由同一份原稿產生，內容相同。
- 結論範本 SHALL 示範 `- **Waits for**: <等什麼>` 這個縮排子項。
- 記錄語言的規定 SHALL 把 `**Waits for**` 列為維持英文的固定標記。
- 分期轉出的說明 SHALL NOT 以「前一刀落地後才轉出下一刀」當作分期的例子。

#### Scenario: 等實測結果的改進標明等什麼

- **WHEN** 掃描的結論規劃兩刀，cut 2 要不要做取決於 cut 1 上線後量到的建置時間
- **THEN** cut 2 的細節含一行 `- **Waits for**: cut 1 上線後量到的建置時間`，接著執行 propose 時 cut 2 沒有被建立

#### Scenario: 只是要等前一刀做完的改進不標

- **WHEN** 掃描的結論規劃先搬目錄的 cut 1 與在新目錄裡分組的 cut 2，兩刀的做法都已談定
- **THEN** cut 2 沒有 `**Waits for**` 標記，先後順序寫成一般的細節

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->