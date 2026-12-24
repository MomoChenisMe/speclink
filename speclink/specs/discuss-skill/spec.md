# discuss-skill Specification

## Purpose

/speclink-discuss 技能的訪談行為：以決策樹遍歷提問、每題附上建議答案與支持它的 Evidence、把輸入分診為事實或決策並逐節點查證，以及外部文件作為預填樹來源時的逐條分診與 Source doc 記錄慣例。本 capability 保證討論記錄維持既有的樹狀慣例與格式，使用者面對的是有依據的具體選項而不是空白提問。

## Requirements

### Requirement: interview 模式以決策樹遍歷提問

內嵌 speclink-discuss 技能（事實來源 crates/engine/speclink-core/assets/skills/discuss.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 將 interview 重新定位為兩種提問位置：需求磨利（grill）階段與 assumptions 內的逐節點退路，SHALL NOT 保留以檔案數門檻分流的全域雙模式。分流軸 SHALL 為需求清晰度：需求鈍（無可驗證目標、無門檻、improve 類措辭）時先走 grill 階段一次一題磨需求，需求已利時 grill SHALL 塌縮為零題並直接進 assumptions（唯一預設姿態）。提問紀律 SHALL 維持決策樹遍歷：開場先攤開決策空間（根節點為「這題到底在決定什麼」，展開子決策與依賴邊），提問 SHALL 依依賴順序進行、一次一題，上游決策先解。停止條件 SHALL 維持使用者主導：one nudge maximum 與結論的 Deferred 欄位續留，技能檔 SHALL NOT 要求「所有分支解完才可收斂」。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 渲染產物含決策樹提問紀律

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-discuss 技能檔 SHALL 將提問策略描述為決策樹遍歷（grill 階段與節點退路皆適用）：開場攤開決策空間、依依賴順序一次一題、上游決策先解

#### Scenario: 停止條件維持使用者主導

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的收斂（Convergence）相關段落
- **THEN** one nudge maximum 與 Deferred 機制 SHALL 保留，技能檔 SHALL NOT 含「未走完所有分支即不得收斂」的規定，且 SHALL 規定使用者喊停時未走分支記入結論的 Deferred

#### Scenario: 需求清晰度分流取代檔案數門檻

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的分流規則
- **THEN** 技能檔 SHALL 以需求清晰度分流（需求鈍先 grill 磨需求、需求利直接 assumptions），SHALL NOT 含「相關檔案 3 個以上走 assumptions、不足走 interview」的檔案數門檻，且 SHALL 規定需求已利時 grill 塌縮為零題


<!-- @trace
source: discuss-grounding-and-flow
updated: 2026-08-21
-->

---
### Requirement: interview 每題附建議答案與 Evidence

技能檔 SHALL 對兩類提問分別規定證據義務，SHALL NOT 允許任一類空白提問：grill 意圖題（問目標、範圍、門檻、成功判準）SHALL 附框題脈絡——現況或正式規格證據——或最佳猜測建議；節點退路題（assumptions 中證據撐不起立場的節點）SHALL 附代理人的建議答案並附 Evidence（檔案路徑或查證結果）。兩類皆 SHALL 讓使用者僅需同意或修正。

#### Scenario: 渲染產物將 Evidence 列為 interview 硬規則

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的提問規則
- **THEN** 技能檔 SHALL 規定 grill 題附框題脈絡或最佳猜測建議、節點退路題附建議答案與 Evidence，兩類皆不得空白提問，使用者僅需同意或修正


<!-- @trace
source: discuss-grounding-and-flow
updated: 2026-08-21
-->

---
### Requirement: 事實與決策分診及逐節點查證

技能檔 SHALL 規定每個決策節點解決前先分診：環境（程式碼、檔案系統、工具）查得到的事實 SHALL 由代理人沿樹逐節點自行查證，SHALL NOT 拿去問使用者、SHALL NOT 憑印象作答；僅真正的決策（使用者裁定事項）交由使用者。開場偵察 SHALL 為漏斗式：先跑 speclink list --specs --json（候選 ≤5，候選順序為名稱命中關鍵字數多者優先、同數依指令列出順序；依該順序讀 Purpose ≤3、主題直接動到的 capability 才讀全文、零命中靜默略過）；命中 capability 名後 SHALL 以開場已執行的 speclink list --json 各變更項的 deltaCapabilities 欄位比對（SHALL NOT 以 status 過濾：未封存的變更不論 status，其 delta 皆尚未併入正式規格；SHALL NOT 為比對逐一執行 speclink show），deltaCapabilities 含該 capability 者列為「進行中 delta 命中」並記下該變更名；再以 speclink artifact cat specs/<capability> --change <name> 只讀該 delta 的 Requirement 標題與 ADDED／MODIFIED／REMOVED／RENAMED 區段標記、至多 3 份（依候選順序取前 3 個命中，同一 capability 有多個變更時依 speclink list --json 的回傳順序）、不讀全文；該變更的清單項帶 worktree 物件時 SHALL 於其 worktree.path 下執行 artifact cat（清單的 deltaCapabilities 取自該 worktree 副本，讀到的標題須來自同一副本）；正式規格零命中、沒有進行中變更或沒有變更的 deltaCapabilities 含命中的 capability 時 SHALL 靜默跳過 delta 比對、不提及進行中 delta；技能檔 SHALL NOT 指示直接開啟規格目錄的檔案路徑（remote 模式走同一組動詞，不另闢路徑）。之後以命中的 capability 名與正典詞彙轉譯搜尋詞後再掃原始碼（至多讀 5 檔）；主題已含具體檔名或符號時，程式碼軌 SHALL 直接開跑不等正式規格。偵察三段順序 SHALL 維持「正式規格 → 舊討論查核 → 程式碼」，進行中 delta 規格 SHALL 屬規格段的一部分、SHALL NOT 另立一段。偵察用途 SHALL 為接地與需求清晰度判定；深入查證 SHALL 沿樹逐節點進行（確定會走到的分支才深讀）。

#### Scenario: 渲染產物含事實決策分診規則

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔
- **THEN** 技能檔 SHALL 規定：查得到的事實由代理人自行查證後附為 Evidence，不得提問使用者、不得憑印象作答；決策類問題才交由使用者裁定

#### Scenario: 開場 scout 維持淺掃

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的偵察段落
- **THEN** 偵察 SHALL 維持時間盒（正式規格讀取至多 3 份 Purpose、進行中 delta 規格至多 3 份且只讀 Requirement 標題與區段標記、原始碼至多 5 檔），用途 SHALL 為接地與需求清晰度判定；深入查證 SHALL 規定於決策樹逐節點進行

#### Scenario: 正式規格先行的漏斗偵察

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的偵察順序規定
- **THEN** 技能檔 SHALL 規定先查正式規格（speclink list --specs --json）、以命中詞彙轉譯搜尋詞後再掃原始碼；主題含具體檔名或符號時程式碼軌直接開跑；正式規格零命中時靜默退回關鍵字掃描

#### Scenario: 規格段納入進行中 delta 規格

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的 Canon pass 段落
- **THEN** 技能檔 SHALL 規定命中 capability 名後以 speclink list --json 各變更項的 deltaCapabilities 欄位比對（不以 status 過濾、不逐一執行 speclink show），含該 capability 者列為進行中 delta 命中並記變更名，以 speclink artifact cat specs/<capability> --change <name> 只讀 Requirement 標題與 ADDED／MODIFIED／REMOVED／RENAMED 標記、至多 3 份且依候選順序取前 3 個命中，清單項帶 worktree 物件時於其 worktree.path 下執行 artifact cat；正式規格零命中、沒有進行中變更或沒有變更的 deltaCapabilities 含命中的 capability 時靜默跳過；技能檔 SHALL NOT 含直接開啟 speclink/changes/ 路徑的讀檔指示；三段順序描述仍為「正式規格 → 舊討論查核 → 程式碼」且 SHALL NOT 出現獨立的「進行中變更」偵察段

##### Example: 命中 client-protocol 且有進行中 delta

- **GIVEN** 正式規格 client-protocol 命中，且 speclink list --json 中 add-change-plan-remote 的 deltaCapabilities 含 client-protocol
- **WHEN** 代理人依技能檔執行 Canon pass
- **THEN** 代理人記下「進行中 delta 命中：add-change-plan-remote: client-protocol」與該 delta 的 Requirement 標題清單，不讀該 delta 全文


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論記錄的樹慣例與格式不變

技能檔 SHALL 規定記錄內容慣例：首輪 Position 攤開初始決策空間（得含 ASCII 樹），之後每輪聚焦解掉一個節點，中途發現的新分支記入該輪 Open。討論文件的骨架（Context／Rounds／Conclusion）、輪模板欄位（Focus／Position／Ruled out／Open）與 append-only 規則 SHALL 維持不變，既有討論記錄 SHALL NOT 需要遷移。

技能檔 SHALL 另含一條與「Position bullets over prose」對稱的結論條列規則：Conclusion 的 Decision、Rejected alternatives、Deferred 三個欄位超過一句時 SHALL 條列，以 `- ` 一點一行——Decision 以一句定論起頭、其後條列；Rejected alternatives 與 Deferred 的欄位標頭後 SHALL NOT 接文字，直接一點一行；Rationale、Capture to、Next 三個欄位 SHALL 維持單段。Decision SHALL 保留全部定案細節、SHALL NOT 為了縮短而刪減，其各點（含縮排子項）SHALL NOT 回指輪次；結論規劃多刀轉出時，Decision SHALL 每刀一個 bullet，開頭為 `**cut N \`change-name\`**：一句範圍`，該刀細節 SHALL 為縮排子項、一子項一件事。Rejected alternatives SHALL 每項一行，寫「方案——落敗理由」；Deferred SHALL 每項一行，寫「問題——為何現在不解」，無擱置項時單寫 none。此規則 SHALL 在技能檔中只完整陳述一次，寫在寫入結論（conclude）的步驟、緊鄰 conclude 指令範例；文件規則清單與「Capture decisions」的 Conclusion 摘要 SHALL 以一句話指向該處，SHALL NOT 重抄規則全文，也 SHALL NOT 另抄一份結論樣板。conclude 指令範例 SHALL 與此規則同形（範例本身即為條列形）。此規則 SHALL 只約束新寫入的結論；既有記錄的結論 SHALL NOT 需要改寫。

#### Scenario: 首輪攤樹且每輪一節點

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的記錄規則
- **THEN** 技能檔 SHALL 規定首輪 Position 含初始決策空間、後續每輪解一個節點、新分支記入該輪 Open

#### Scenario: 既有記錄格式沿用

- **WHEN** 以更新後的技能進行討論並經 speclink discuss 動詞寫入記錄
- **THEN** 產出的討論文件 SHALL 維持 Context／Rounds／Conclusion 骨架與 Focus／Position／Ruled out／Open 欄位，與既有記錄格式一致，無需任何遷移

#### Scenario: 技能檔載有結論條列規則且三種渲染目標同源

- **WHEN** 檢視 claude、codex、neutral 三種渲染目標產出的 speclink-discuss 技能檔的 Document rules
- **THEN** 三份技能檔 SHALL 各含同一條結論條列規則：Decision／Rejected alternatives／Deferred 超過一句條列、Rationale／Capture to／Next 單段、多刀每刀一個 bullet；規則全文在技能檔中只出現一次，位於 conclude 步驟；conclude 指令範例為條列形；文件規則清單與 Capture decisions 段以一句話指向 conclude 步驟，不另抄規則全文或結論樣板

#### Scenario: 多刀結論的 Decision 逐刀條列

- **WHEN** agent 依更新後的技能為規劃三刀轉出的討論寫入結論
- **THEN** Decision 第一行為一句總結，其後每刀一個 bullet 以 `**cut N \`change-name\`**：` 起頭、細節為縮排子項；Rejected alternatives 每項一行「方案——落敗理由」；Rationale 為單段；桌面結論分頁依既有「討論結論以欄位標籤呈現」渲染為標籤區塊內的清單

##### Example: 多刀結論的形狀

```
**Decision**: 新版 Server 與團隊管理分三刀轉出。
- **cut 0 `redesign-settings-page`**：設定頁與帳號選單
  - 側欄底部單一帳號列：頭像＋名字＋方案
  - 選單項目：使用情況／設定／登出
- **cut 1 `add-team-server-foundation`**：身分、專案、成員與管理畫面
  - Server：Fastify 5＋PostgreSQL＋Drizzle
  - 登入頁版型：白底、置中 340 px 直欄、間距 32
- **cut 2 `add-shared-byok-gateway`**：共用模型閘道
  - 路由 /api/model-gateway/azure：驗 Bearer→查權限→換真 key→串流轉發
**Rationale**: 登入是所有團隊功能的前提，所以 Server 第一刀只做身分與專案。
**Rejected alternatives**:
- 大場景 SVG 插圖——舊版做法，與現行系統風格不合
- 第二顆實心按鈕——次要動作一律底線文字鈕
**Deferred**: none
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion server-admin-plan
```

#### Scenario: 單刀結論一句即止時不強制條列

- **WHEN** agent 寫入的結論 Decision 只有一句、Rejected alternatives 只有一項
- **THEN** 兩欄位 SHALL 得維持單行；規則只在欄位超過一句時要求條列

#### Scenario: 既有結論不回改

- **WHEN** 更新後的技能落地後，開啟一份規則落地前寫入、Decision 為整段長句的討論記錄
- **THEN** 記錄檔內容 SHALL 逐位元不變；桌面結論分頁依既有「討論結論以欄位標籤呈現」渲染，不報錯


<!-- @trace
source: optimize-skill-prompts
updated: 2026-10-08T16:45:46+08:00
-->

---
### Requirement: 文件作為預填樹來源逐條分診

內嵌 speclink-discuss 技能（事實來源 crates/engine/speclink-core/assets/skills/discuss.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 規定：topic 指定文件路徑（自寫 markdown、plan mode 產出、repo 內 docs 或任意可讀路徑）時，代理人 SHALL 讀取該文件並萃取其主張作為決策樹節點，逐條對 codebase 分診為三類——證實（附程式碼證據）、牴觸（指出文件內容與程式碼實況的差異並附證據）、真決策（送使用者裁定）。文件 SHALL NOT 僅作背景素材一次性閱讀。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 渲染產物含文件分診紀律

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-discuss 技能檔 SHALL 規定：文件主張萃取為決策樹節點，逐條分診為證實／牴觸／真決策三類，且每類附對應證據或裁定去向

#### Scenario: 文件主張與程式碼牴觸時逐條呈現

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔對牴觸類主張的處理規定
- **THEN** 技能檔 SHALL 規定牴觸須逐條指出文件內容與程式碼實況的差異並附程式碼證據，SHALL NOT 允許籠統帶過或僅摘要文件

<!-- @trace
source: discuss-propose-from-docs
updated: 2026-07-31
code:
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - docs/workflow.md
  - docs/workflow.zh-TW.md
-->

---
### Requirement: Source doc 記錄慣例

技能檔 SHALL 規定：以文件為輸入的討論，其記錄的 Context 段 SHALL 含一行 Source doc: <路徑>；輪的 Evidence 引用文件時 SHALL 以段落標題或短句為之；討論記錄 SHALL 只存討論結果，SHALL NOT 內嵌整份規劃文件；代理人 SHALL NOT 修改使用者的原始規劃文件。

#### Scenario: Context 記錄文件來源

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的記錄規則
- **THEN** 技能檔 SHALL 規定 Context 含 Source doc: <路徑> 一行、輪 Evidence 以段落標題或短句引用文件、記錄不內嵌整份文件、不修改原始文件

#### Scenario: 未給文件時記錄照舊

- **WHEN** 討論的 topic 未指定任何文件
- **THEN** 技能檔 SHALL 規定記錄流程與現行相同，Context 無 Source doc 行，無額外文件讀取步驟

<!-- @trace
source: discuss-propose-from-docs
updated: 2026-07-31
code:
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/propose.md
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - docs/workflow.md
  - docs/workflow.zh-TW.md
-->

---
### Requirement: 正式規格接地與三分對照

技能檔 SHALL 規定：偵察命中相關正式規格時，假設清單 SHALL 對使用者需求逐項做三分對照——正式規格已涵蓋（附 spec 證據）、與正式規格衝突（指出衝突內容並附證據）、正式規格沒講（新地盤，順帶檢查 capability 命名鄰近既有規格）。「正式規格已涵蓋」與「與正式規格衝突」兩類在該 capability 有進行中 delta 命中時，該條假設 SHALL 在對照類別標籤後附加標記「（進行中變更 <name> 將改動：<Requirement 名>）」，每個變更一個標記，<Requirement 名> 為自該 delta 讀到的 Requirement 標題、以逗號分隔；超出時間盒而未讀的命中 SHALL 寫為「（進行中變更 <name> 將改動）」、SHALL NOT 猜測 Requirement 名；Evidence SHALL 併列正式規格與該 delta（`<name>: <capability>`）；技能檔 SHALL 明文不得以此擋下討論方向。對照表 SHALL NOT 為進行中 delta 另增一類。紀律 SHALL 明文為「使用者需求是目標，正式規格是證據、不是裁決」：偏離正式規格 SHALL 為允許的結論方向，但 SHALL 記入討論記錄成為有意識的決定。

#### Scenario: 需求與正式規格衝突時列為假設

- **WHEN** 偵察發現使用者需求與正式規格既有承諾衝突
- **THEN** 技能檔 SHALL 規定該衝突以假設形式呈現（附 spec 證據），由使用者裁定改正式規格或改需求，SHALL NOT 逕行擋下或否決討論方向

#### Scenario: 正式規格零命中時流程照舊

- **WHEN** 主題與任何正式規格 capability 無關（工具鏈、依賴選型類主題）
- **THEN** 技能檔 SHALL 規定不提及規格掃描，後續流程與純程式碼偵察相同

#### Scenario: 進行中 delta 命中時附加將改動標記

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的假設清單對照規則
- **THEN** 對照表 SHALL 仍為四列（正式規格已涵蓋、與正式規格衝突、正式規格沒講、舊討論已定案）；前兩列 SHALL 規定 delta 命中時加上進行中標記；技能檔 SHALL 定義該標記寫在對照類別標籤後、帶該 delta 動到的 Requirement 名（逗號分隔）、超出時間盒未讀的命中不帶 Requirement 名、Evidence 併列正式規格與該 delta，並含不得以此擋下討論方向的字句

##### Example: 已涵蓋且將被改動

- **GIVEN** 使用者需求對應正式規格 client-protocol 的既有承諾，且 add-change-plan-remote 帶 client-protocol 的 delta、其 MODIFIED 區段含 Requirement「討論資訊 payload」
- **WHEN** 代理人列假設清單
- **THEN** 該條假設寫為「Covered by canon（進行中變更 add-change-plan-remote 將改動：討論資訊 payload）」，Evidence 同時指向正式規格與該 delta（add-change-plan-remote: client-protocol）


<!-- @trace
source: discuss-scout-in-flight-deltas
updated: 2026-09-17T10:13:18+08:00
-->

---
### Requirement: 多需求 backlog 與恢復摘要

技能檔 SHALL 規定：單一討論載有多個需求時，首輪 Open SHALL 攤開全部需求清單，之後每輪 Open SHALL 復述剩餘未談項；已定案項的去向由該輪 Position 首句承載。續用既有 open 討論時，代理人 SHALL 先呈現恢復摘要——逐輪 Focus 與 Position 首句、最後一輪的 Open 邊界——再接續討論。摘要 SHALL 自既有欄位機械推導，SHALL NOT 引入新記錄格式，既有討論記錄 SHALL NOT 需要遷移。

#### Scenario: 恢復時先呈現摘要

- **WHEN** 開場檢查發現同主題的 open 討論並續用其 slug
- **THEN** 技能檔 SHALL 規定先輸出逐輪「Focus→Position 首句定論」清單與最後一輪 Open 邊界，再接續討論

#### Scenario: 多需求首輪攤清單

- **WHEN** 討論主題含多個需求（一次 5-10 個）
- **THEN** 技能檔 SHALL 規定首輪 Open 列出全部需求清單，後續每輪 Open 復述剩餘項，已定案項去向由該輪 Position 首句承載

<!-- @trace
source: discuss-grounding-and-flow
updated: 2026-08-21
-->

---
### Requirement: 記錄建檔以使用者首次回覆為觸發

技能檔 SHALL 規定：討論記錄的建立時機為第一個實質回合——由使用者的回覆（對假設清單的確認或修正、對提問的回答）使主題實際前進的那一刻；代理人自身的研究產出或首份假設清單 SHALL NOT 單獨構成建檔條件。使用者回覆前 SHALL NOT 在磁碟留下記錄檔，使誤觸發或一輪即答的主題零檔案離場。

#### Scenario: 研究再深也不先建檔

- **WHEN** 代理人完成偵察與線上查證並呈現首份假設清單，使用者尚未回覆
- **THEN** 技能檔 SHALL 規定此時不得執行 speclink discuss new，磁碟上不存在記錄檔

#### Scenario: 使用者首次回覆後建檔

- **WHEN** 使用者對假設清單給出確認或修正，或回答了第一個問題
- **THEN** 技能檔 SHALL 規定於記錄該首輪前執行 speclink discuss new 並補寫 Context，之後每輪照常 add-round

<!-- @trace
source: discuss-grounding-and-flow
updated: 2026-08-21
-->

---
### Requirement: 中途轉出教學

技能檔 SHALL 規定：多需求討論中單項談定、使用者要先立案時，代理人 SHALL 教執行 speclink discuss promote 即刻轉出（引擎於無結論時以 topic 預填提案），討論 SHALL 繼續加輪談剩餘項，SHALL NOT 要求先寫結論。最終 conclude SHALL 照常執行——引擎保留 promoted 狀態、寫入結論、並將已轉出變更標為待重新反映；技能檔 SHALL 註明該標記與最終結論無關時僅需一次確認。技能檔 SHALL 另規定分期轉出：結論規劃「之後回同一份記錄再轉出一個或多個變更」（例：多刀依序立案）時，conclude SHALL 帶 --hold 一次；技能檔 SHALL 說明 hold 不因不帶 --last 的轉出而清除，只由不帶 --hold 的 conclude、speclink discuss archive，或帶 --last 的轉出解除；最後一刀 SHALL 由 /speclink-propose 於 speclink new change --from-discussion 帶 --last 轉出（判定規則在 propose 技能），其後最後一個轉出變更封存時記錄自動隨行封存，SHALL NOT 教執行 speclink discuss archive 作為常態收尾；技能檔 SHALL 註明忘了帶 --last 時記錄留在途、看板標「已轉出・保留中」，執行 speclink discuss archive <slug> 一次即可收尾；未帶 --hold 的記錄會在最後一個轉出變更封存時隨行封存，之後的刀 SHALL 走新討論。技能檔 SHALL NOT 含「旗標由下一次轉出清除」、「discard 後要重跑 conclude --hold」或「最後一刀封存後手動 discuss archive 收尾」作為常態步驟的規定。技能檔 SHALL 另註明救援路徑：討論被誤封存時（含在不是最後一刀的變更上帶了 --last），執行 speclink discuss restore <slug> 把記錄搬回進行中即可續用（引擎對已封存討論的轉出錯誤訊息即指向這個動詞）；技能檔 SHALL NOT 指示以搬動檔案的方式救回，這一點與本規格「正式規格與變更文件一律經動詞讀取」及 discussion-docs「討論以 restore 動詞搬回進行中」一致。conclude 指令範例 SHALL 標示 --hold 的用途。

#### Scenario: 單項談定即中途轉出

- **WHEN** 討論尚未結論，使用者要求先把已談定的需求轉為變更
- **THEN** 技能檔 SHALL 規定直接執行 promote 並繼續討論剩餘項，SHALL NOT 要求先 conclude 整份討論

#### Scenario: 中途轉出後補結論

- **WHEN** 中途轉出過的討論最終執行 conclude
- **THEN** 技能檔 SHALL 說明：狀態保持已轉出、結論照常寫入、先轉出的變更被標為待重新反映，與結論無關時一次確認即可

#### Scenario: 分期轉出帶 --hold

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的中途轉出段與 conclude 指令範例
- **THEN** 內容 SHALL 規定結論規劃之後回同一記錄再轉出時 conclude 帶 --hold 一次、hold 只由不帶 --hold 的 conclude、discuss archive 或帶 --last 的轉出解除、最後一刀由 propose 帶 --last 轉出且最後一個封存自動收尾、忘帶 --last 時執行 discuss archive 一次收尾、未帶 --hold 時後續刀走新討論；SHALL NOT 含「旗標由下一次轉出清除」、「discard 後重跑 conclude --hold」與「最後一刀封存後手動 discuss archive 收尾」的常態敘述；SHALL 含誤封存時執行 speclink discuss restore 的救援路徑，SHALL NOT 含把記錄檔自 speclink/discussions/archive/ 搬回的指示；conclude 範例 SHALL 標示 --hold 的用途；claude 與 codex 兩工具的技能實例與 render golden SHALL 同步反映

#### Scenario: 誤封存的救援路徑是 restore 動詞

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔中談「討論被誤封存」與「在不是最後一刀的變更上帶了 --last」的段落
- **THEN** 內容指示執行 speclink discuss restore <slug>；不含把記錄檔搬出 speclink/discussions/archive/ 的步驟；claude 與 codex 兩工具的技能實例相同


<!-- @trace
source: fix-stale-spec-claims
updated: 2026-11-19T17:02:52+08:00
-->

---
### Requirement: 結論後交棒單推 propose 入口

技能檔的下一步建議段 SHALL 規定：討論已寫入結論且結論值得自己開變更時，出口為 propose 技能的 --from-discussion 入口，SHALL NOT 於該邊並列 promote。討論全部定案時，技能 SHALL 以詢問工具提供「開提案」與「先停在這裡」兩個選項；使用者選了「開提案」，技能 SHALL 於同一個對話執行 propose 的 --from-discussion 入口。全部定案的條件為：結論已寫入，且最後一輪的 Open 沒有未決問題。問題已由結論決定，或列在結論的 Deferred，SHALL NOT 算未決；Open 寫明沒有問題（例如 none 或「無」）或沒有 Open 行，等同沒有未決問題。條件不成立時，技能 SHALL NOT 提供「開提案」，並列出還沒決定的問題。promote 的教學 SHALL 僅保留於中途轉出段（多需求討論中單項談定、討論未完時先立案）。其餘既有出邊（結論併入既有變更走 link 與 ingest、結論為不做仍照常結案後走 archive、無實質內容走 discard）SHALL 維持不變。

#### Scenario: 結論邊僅推 propose 入口

- **WHEN** 檢視 discuss 技能資產的下一步建議段
- **THEN** 「結論值得自己開變更」的邊僅含 propose 的 --from-discussion 入口；promote 僅出現於中途轉出教學段

#### Scenario: 全部定案後提供開提案

- **WHEN** 結論已寫入、規劃了三刀，最後一輪的 Open 為 none
- **THEN** 技能詢問「開提案」或「先停在這裡」，並寫明會一次寫完三個提案；使用者選「開提案」後在同一個對話開始建立

#### Scenario: 還有未決問題時不提供

- **WHEN** 使用者要求先寫結論，而最後一輪的 Open 還列著一個問題，結論沒有決定它，也沒有列入 Deferred
- **THEN** 技能不提供「開提案」，報告列出該問題

#### Scenario: 最後一輪的問題已由結論處理

- **WHEN** 最後一輪的 Open 列著兩個問題，結論決定了其中一個，另一個列在 Deferred
- **THEN** 技能視為全部定案，提供「開提案」與「先停在這裡」

#### Scenario: 結論是不做時不提供

- **WHEN** 結論為「不做」
- **THEN** 技能不提供「開提案」，照既有出邊建議封存這份討論


<!-- @trace
source: workflow-stage-chaining
updated: 2026-12-24T15:59:47+08:00
-->

---
### Requirement: 開場舊討論查核與第四類對照

內嵌 speclink-discuss 技能（事實來源 crates/engine/speclink-core/assets/skills/discuss.md，經 init 與 update 渲染至 claude 與 codex 工具技能目錄）SHALL 將偵察漏斗規定為「正式規格 → 舊討論查核 → 程式碼」三段。舊討論查核 SHALL 規定：以使用者題目的關鍵字加正式規格掃描轉譯出的英文詞執行 speclink discuss search（--json），命中的決定行 SHALL 全數列出；整份 Conclusion 以 speclink discuss show 讀取 SHALL 最多 3 份、topic 命中者優先；此查核 SHALL NOT 依討論的 kind 過濾。假設清單 SHALL 在既有三分對照之外加入第四類「舊討論已定案」，細分曾否決（附當時理由；重開該方向 SHALL 說明當時理由已失效）、曾延後（可接手）、已落地（正式規格會照出，不重列）；技能檔 SHALL 明文不得以此擋下討論方向。Context 段 SHALL 規定加一行 `Prior discussions: <slug 清單>`，零命中時寫 none。既有討論記錄格式與 Context／Rounds／Conclusion 骨架 SHALL 不變。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 渲染產物含舊討論查核

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-discuss 技能檔 SHALL 將偵察描述為「正式規格 → 舊討論查核 → 程式碼」，舊討論查核 SHALL 指示執行 speclink discuss search、命中決定行全列、整份 Conclusion 最多讀 3 份且 topic 命中優先，並 SHALL NOT 含依 kind 過濾的指示

#### Scenario: 曾否決方向重開須說明理由失效

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的假設清單對照規則
- **THEN** 技能檔 SHALL 含第四類「舊討論已定案」及曾否決、曾延後、已落地三種細分，規定重開曾否決方向須說明當時理由已失效，且 SHALL 明文不得以此擋下討論方向

#### Scenario: Context 記錄舊討論來源

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的 Context 撰寫規定
- **THEN** 技能檔 SHALL 規定 Context 加一行 `Prior discussions: <slug 清單>`，零命中時寫 none

<!-- @trace
source: discuss-search-recall
updated: 2026-09-05
-->

---
### Requirement: Context 相關變更句列出進行中 delta

技能檔 SHALL 規定 Context 段既有的「related changes/specs」句同時列出偵察命中的進行中 delta，格式為 `<name>: <capability>`、多筆以逗號分隔；零命中時該句只記正式規格與變更名，SHALL NOT 加任何空標記。`Prior discussions:` 行、Source doc 慣例與 Context／Rounds／Conclusion 骨架 SHALL 不變；SHALL NOT 新增獨立的機械標記行。既有討論記錄 SHALL NOT 需要遷移。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: Context 記錄進行中 delta 命中

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的 Context 撰寫規定
- **THEN** 技能檔 SHALL 規定相關變更句以 `<name>: <capability>` 形式列出 delta 命中，SHALL NOT 規定新增獨立標記行，且 `Prior discussions:` 行的規定 SHALL 逐字不變

#### Scenario: 零 delta 命中時 Context 照舊

- **WHEN** 偵察的正式規格命中皆無進行中 delta
- **THEN** 技能檔 SHALL 規定 Context 相關變更句與今天相同，不出現空的 delta 標記

<!-- @trace
source: discuss-scout-in-flight-deltas
updated: 2026-09-17T10:13:18+08:00
-->

---
### Requirement: 討論記錄的撰寫語言依 locale

渲染產出的 speclink-discuss 技能檔 SHALL 在建立討論記錄的步驟規定記錄的撰寫語言：以 `speclink workflow-config show --json` 讀取 `locale` 欄位，新建記錄的 Context、各輪 Focus／Position／Ruled out／Open 的內容與結論散文 SHALL 以該語言撰寫——`tw` 為繁體中文、`ja` 為日文、`en` 或 null 為英文；指令失敗時 SHALL 以英文撰寫。topic SHALL 維持使用者輸入的原文（沿用「討論技能指示要求英文 slug」的 topic 規定）。欄位標記（`**Focus**:`、`**Position**:`、`**Ruled out**:`、`**Open**:` 與結論的 `**Decision**:`、`**Rationale**:`、`**Rejected alternatives**:`、`**Deferred**:`、`**Capture to**:`、`**Next**:`）、固定標記（`Prior discussions:`、`Source doc:`、單字 `none`、``**cut N `change-name`**:`` 刀頭與 **Capture to** 的值）、slug、指令行與程式碼 SHALL 維持英文。恢復已存在的記錄時 SHALL 沿用該記錄原本的語言，SHALL NOT 依 `locale` 改寫既有內容或在新增的輪次改用另一種語言；恢復流程（Resume ritual）SHALL 以一句話指回此規則。對話本身的語言依共用對話語言段落，SHALL NOT 由 `locale` 決定。

此為刻意變更：變更前技能未規定記錄語言，記錄通常跟著對話語言；變更後新建記錄依 `locale`，未設定 `locale` 時為英文。

#### Scenario: 渲染產物含記錄語言規則

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** speclink-discuss 技能檔在建立記錄的步驟含讀取 `speclink workflow-config show --json` 的 `locale` 欄位、依該語言撰寫記錄散文、欄位標記與固定標記（`Prior discussions:`、`Source doc:`、`none`、cut 刀頭、Capture to 的值）及 slug 維持英文，以及恢復既有記錄沿用原語言的規定；Resume ritual 與結尾自我檢查清單各以一句話指回此規則

#### Scenario: locale 與對話語言不同時記錄依 locale

- **WHEN** 專案 speclink/config.yaml 設 `locale: tw`，使用者以英文開啟一個新討論
- **THEN** Agent 以英文跟使用者對話；新建記錄的 Context、各輪內容與結論為繁體中文，`**Focus**:` 等欄位標記與 slug 為英文，topic 為使用者輸入的英文原文

#### Scenario: 恢復既有記錄沿用原語言

- **WHEN** 專案未設定 `locale`，使用者恢復一份以繁體中文撰寫、status 為 open 的既有記錄並新增一輪
- **THEN** 新增輪次的內容為繁體中文，既有輪次內容不變

##### Example: 新建記錄的散文語言

| locale | `workflow-config show --json` 結果 | 新建記錄的散文 | 欄位標記與 slug |
| ------ | ---------------------------------- | -------------- | --------------- |
| tw | `"locale": "tw"` | 繁體中文 | 英文 |
| ja | `"locale": "ja"` | 日文 | 英文 |
| en | `"locale": "en"` | 英文 | 英文 |
| 未設定 | `"locale": null` | 英文 | 英文 |
| 任一 | 指令失敗 | 英文 | 英文 |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 正式規格與變更文件一律經動詞讀取

discuss 技能 SHALL 以動詞讀取它需要的每一份規格文件，使同一份技能文字在本機專案、連到遠端的 checkout 與沒有本機規格檔的內嵌宿主都能執行。讀取候選正式規格的 Purpose 與全文 SHALL 以 speclink show <capability> --item-type spec 表述；技能 SHALL 寫明規格清單回傳的 path 欄位只供識別，SHALL NOT 指示以它開啟檔案。使用者指名某個變更時，讀取該變更的文件 SHALL 以 speclink show <name> --json 與 speclink artifact cat 表述；該變更在 speclink list --json 的項目帶 worktree 時，技能 SHALL 指示從它的 worktree.path 執行，並寫明 deltaSpecs 列出的 <capability>/spec.md 以 specs/<capability> 讀取。把已封存的討論記錄搬回進行中的復原步驟 SHALL 以 speclink discuss restore <slug> 表述，SHALL NOT 指示搬動規格資料夾裡的檔案，SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。

#### Scenario: 候選規格的 Purpose 以 show 取得

- **WHEN** 檢視生成的 discuss 技能的 canon pass 步驟
- **THEN** 讀取 Purpose 的指示是對每個候選執行 speclink show <capability> --item-type spec；步驟寫明清單的 path 不拿來開檔

#### Scenario: 指名的變更以動詞讀取

- **WHEN** 檢視生成的 discuss 技能中「使用者提到某個變更」的步驟
- **THEN** 讀取該變更文件的指示指名 speclink show 與 speclink artifact cat，並寫明變更帶 worktree 時從它的 worktree.path 執行

#### Scenario: 搬回記錄的步驟用動詞

- **WHEN** 分別以「規格資料夾在這個 checkout」與「規格資料夾不在這個 checkout」渲染 discuss 技能，檢視把已封存的討論記錄搬回進行中的步驟
- **THEN** 兩種渲染的這一步文字相同，都指示執行 speclink discuss restore <slug>；都不含搬動 discussions/archive/ 底下檔案的指示，也不含「到 Server 那一端處理」的指示

#### Scenario: tool-call 形式同樣成立

- **WHEN** 以自訂工具的 tool-call 形式渲染 discuss 技能
- **THEN** 上述三個步驟的文字與 CLI 形式相同，只有開頭的呼叫說明不同


<!-- @trace
source: language-replace-and-discuss-restore
updated: 2026-11-18T23:16:44+08:00
-->

---
### Requirement: 用詞偏移以動詞寫回詞彙表

discuss 技能在結論把用詞偏移記進共用詞彙表的步驟 SHALL 以動詞表述：以 speclink language show 讀出全文（文件不存在時從空白開始），加入或修改詞條後，以 speclink language replace --stdin 整份寫回。技能 SHALL NOT 指示直接編輯規格資料夾裡的檔案，SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法，SHALL NOT 宣稱沒有動詞可以寫入詞彙表。寫回 SHALL 沿用技能既有的「預設記錄、使用者可以拒絕」的規則：使用者拒絕時 SHALL NOT 寫入。Conclusion 的 **Capture to** 值 `LANGUAGE.md` SHALL 維持不變。

#### Scenario: 寫回詞彙表的步驟用動詞

- **WHEN** 分別以「規格資料夾在這個 checkout」與「規格資料夾不在這個 checkout」渲染 discuss 技能，檢視把用詞偏移記進詞彙表的步驟
- **THEN** 兩種渲染的這一步文字相同，都指名 speclink language show 與 speclink language replace --stdin；都不含規格資料夾的路徑，也不含「沒有動詞可以寫入」的說法

#### Scenario: tool-call 形式同樣成立

- **WHEN** 以自訂工具的 tool-call 形式渲染 discuss 技能
- **THEN** 寫回詞彙表的步驟指名同樣的兩個動詞，只有呼叫的寫法不同

<!-- @trace
source: language-replace-and-discuss-restore
updated: 2026-11-18T23:16:44+08:00
-->

---
### Requirement: 結論的刀可寫多個變更名稱並以 set-cut 修正

內嵌 speclink-discuss 技能（事實來源 crates/engine/speclink-core/assets/skills/discuss.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 在結論的寫法說明（「Conclusion bullets over prose」那一段）寫明：一刀預計轉出成多個變更時，那一刀的粗體內 SHALL 寫入每一個變更名稱，各自以反引號包住（``**cut N `change-a` `change-b`**``）。技能檔 SHALL 說明原因：speclink plan 與看板以粗體內的名稱在不在 promoted_to 判斷這一刀有沒有轉出。

技能檔 SHALL 在分期轉出的說明（「Staged cuts」那一段）規定：轉出之後變更名稱和結論粗體內的名稱不同時（改名或拆開），SHALL 執行 speclink discuss set-cut <slug> "<cut>" <change>... 把那一刀的名單改成實際的名稱；SHALL NOT 為了改名稱重新下結論，並說明理由（重新下結論會把這份討論轉出、還在進行中的每一個變更標成待重新反映）。這段文字 SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 結論範本說明多個名稱

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔（claude 與 codex 兩工具）的結論寫法說明
- **THEN** 內容 SHALL 寫明一刀轉出成多個變更時粗體內寫入每一個名稱，並含 ``**cut N `change-a` `change-b`**`` 這種寫法的例子；render golden SHALL 同步反映

#### Scenario: 名稱對不上時指示 set-cut

- **WHEN** 檢視同一份技能檔的分期轉出說明
- **THEN** 內容 SHALL 指示執行 speclink discuss set-cut 修正那一刀的名單；SHALL 規定不以重新下結論修正名稱；兩種渲染（規格在不在這個 checkout）的這段文字相同

<!-- @trace
source: discuss-set-cut
updated: 2026-11-28T20:54:08+08:00
-->

---
### Requirement: 對話範例依對話用語示範

渲染產出的 speclink-discuss 技能檔裡，示範「怎麼對使用者說話」的三類範例 SHALL 以白話示範，並各附一句說明對話用語為 technical 時同一句怎麼講：

| 範例 | 白話的示範 | technical 的說明 |
| ---- | ---------- | ---------------- |
| 假設清單 | 每條的做法、依據、猜錯的後果都不含檔案路徑、函式名與型別名 | 同一條的依據改寫出檔案路徑 |
| 附脈絡的提問 | 用產品現在的行為當脈絡 | 脈絡改寫出程式的位置 |
| 追問含糊回答的好壞對照 | 追問的選項用使用者看得到的差別來講 | 選項改用程式的名稱 |

假設清單的規定：

- 每條假設 SHALL 照舊含三項：做法、依據、猜錯的後果。白話 SHALL NOT 減少假設的條數與項目。
- 依據的定義 SHALL 改為「讓你做出這條假設的發現」：白話時講產品現在怎麼運作，technical 時寫出檔案路徑。
- 三項的標籤 SHALL 用對話的語言書寫（技能檔以英文 Approach、Evidence、If wrong 示範格式）。
- 技能檔 SHALL 規定：不論對話用語是哪一個，精確的位置（檔案路徑、函式名）都寫進討論記錄該輪的內容；plain 時，使用者在對話裡問「在哪裡」才在對話裡講出來（technical 時依據本來就寫出檔案路徑）。

範圍：

- 討論記錄格式的範例（Context、Round、Conclusion 的模板）SHALL NOT 因本需求改變。
- 技能檔的範例文字 SHALL NOT 隨 locale 是 tw、ja、en 或未設定而改變，也 SHALL NOT 隨 conversation 的設定而改變（對話用語在執行時才讀）。
- 此為刻意變更：三類範例的文字改變，技能其餘內容維持既有位元級輸出。

#### Scenario: 假設清單的範例是白話

- **WHEN** 渲染 claude 工具的 speclink-discuss 技能檔，檢視「Presenting assumptions」一節的範例
- **THEN** 範例的每條假設都有做法、依據、猜錯的後果三項；三項的文字不含檔案路徑、副檔名與函式呼叫的寫法；範例之後有一句說明 technical 時依據改寫出檔案路徑

#### Scenario: 依據的定義不再限定檔案路徑

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔對 Evidence 一項的定義
- **THEN** 定義是讓你做出這條假設的發現，並分別寫明 plain 與 technical 兩種講法；技能檔另寫明精確的位置一律寫進討論記錄

#### Scenario: 提問與追問的範例是白話

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔「How to discuss」一節的附脈絡提問範例與三組好壞對照
- **THEN** 這些範例的文字不含檔案路徑與函式名；附脈絡提問的範例之後有一句說明 technical 時的講法

#### Scenario: 記錄格式的範例不變

- **WHEN** 比對本次修訂前後渲染產出的 speclink-discuss 技能檔中建立記錄、追加一輪與寫結論三個步驟的模板
- **THEN** 三個模板逐字相同

##### Example: 範例與設定無關

| locale | conversation | 技能檔的三類範例 |
| ------ | ------------ | ---------------- |
| tw | plain | 與原稿逐字相同 |
| ja | technical | 與原稿逐字相同 |
| en | 未設定 | 與原稿逐字相同 |
| 未設定 | 未設定 | 與原稿逐字相同 |

<!-- @trace
source: skill-plain-conversation-examples
updated: 2026-12-04T09:04:55+08:00
-->

---
### Requirement: 白話時介面深度檢查只回報結論

渲染產出的 speclink-discuss 技能檔 SHALL 在介面深度檢查的步驟規定：

- 觸發條件與四個檢查問題 SHALL NOT 因對話用語而改變；對話用語是哪一個都照樣檢查。
- 觸發條件 SHALL 以專案裡的角色描述，SHALL NOT 指名程式語言、框架或資料夾路徑。四個條件是：新的模組、前後端之間新的指令或訊息格式、跨層的新流程、新的儲存抽象。
- 四個問題的答案 SHALL 寫進討論記錄（該輪的內容或結論），含精確的名稱。
- 對話用語為 plain 時，對話裡 SHALL 只講結論：會不會多出一個新的部分、它負責什麼、不做會怎樣；SHALL NOT 在對話裡逐題念出四個問題與模組名稱。
- 對話用語為 technical 時，照既有做法把四個答案放進假設清單或結論的對話。

#### Scenario: 技能檔寫明白話時只回報結論

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的介面深度檢查步驟
- **THEN** 步驟照舊列出觸發條件與四個問題，並寫明四個答案寫進討論記錄、plain 時對話裡只講結論、technical 時照舊在對話裡列出

#### Scenario: 不觸發時照舊略過

- **WHEN** 檢視同一步驟對「只改文案、樣式或文件用字」這類主題的規定
- **THEN** 步驟照舊規定略過整個檢查，與對話用語無關

#### Scenario: 觸發條件適用任何技術的專案

- **WHEN** 檢視同一步驟列出的四個觸發條件
- **THEN** 條件不含 Rust、Tauri、Svelte 與 `src-tauri/`；用 Python 與 Vue 的專案新增一條從畫面到資料庫的流程時，符合「跨層的新流程」


<!-- @trace
source: skill-stale-instruction-fixes
updated: 2026-12-23T11:17:16+08:00
-->

---
### Requirement: 先等的刀在結論寫明等什麼

討論技能寫多刀的結論時，SHALL 只替內容現在還寫不出來的刀加上先等的標記，並寫明等什麼。

標記的寫法是那一刀細節裡的一個縮排子項 `- **Waits for**: <等什麼>`；`Waits for` 是固定標記，維持英文，冒號後的內容照記錄的語言寫。

哪些情況要標依下表：

| 情況 | 標不標 |
| --- | --- |
| 內容取決於還沒做的實測結果 | 標 |
| 內容取決於使用者試用前一刀之後的決定 | 標 |
| 內容取決於外部套件或服務的發版 | 標 |
| 使用者要求先看前幾刀的提案，再寫後面的 | 標，等什麼寫「使用者看過哪一刀」 |
| 要等前一刀做完才能開工 | 不標 |
| 會改到前一刀也會改的檔案 | 不標 |
| 會改到前一刀也會改的需求 | 不標 |

- 技能 SHALL 說明沒有標記的刀會由 propose 一次寫完。
- 技能向使用者呈現結論時 SHALL 列出先等的刀與各自等什麼；沒有先等的刀時 SHALL NOT 多加說明。
- 分期轉出的說明 SHALL NOT 以「前一刀落地後才轉出下一刀」當作分期的例子。
- 等的條件成立之後，SHALL 指示使用者以 propose 指名那一刀，SHALL NOT 為了移除標記重新下結論。
- 結論規劃了好幾刀，或有先等的刀時，寫結論的指令 SHALL 帶 --hold。

#### Scenario: 依賴前一刀的刀不標先等

- **WHEN** 結論規劃 cut 1 與 cut 2，cut 2 要用 cut 1 新增的指令，兩刀的行為都已談定
- **THEN** cut 2 的細節沒有 `**Waits for**` 標記，前置關係寫成一般的細節

#### Scenario: 等實測結果的刀標明等什麼

- **WHEN** cut 3 的做法取決於 cut 1 上線後量到的回應時間
- **THEN** cut 3 的細節含一行 `- **Waits for**: cut 1 上線後量到的回應時間`，技能呈現結論時把它列為先等的刀

#### Scenario: 使用者要先看前幾刀

- **WHEN** 結論規劃十刀，使用者說「先寫前兩刀，我看過再寫後面的」
- **THEN** cut 3 到 cut 10 各有 `**Waits for**` 標記，內容寫明等使用者看過 cut 1 與 cut 2 的提案

#### Scenario: 沒有先等的刀

- **WHEN** 結論規劃的三刀都寫得出來
- **THEN** 結論沒有任何 `**Waits for**` 標記，技能呈現結論時也不提先等；寫結論的指令帶 --hold

<!-- @trace
source: propose-write-all-cuts
updated: 2026-12-23T21:41:11+08:00
-->