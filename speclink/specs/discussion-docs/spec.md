# discussion-docs Specification

## Purpose

討論記錄文件的語意：檔名 slug 的指定與自主題衍生、以 link 動詞併入既有變更、以 seal 標記內容已轉出、重新結論時把變更標為待重新反映，以及 from_discussion 鏈的可觀測性與隨變更廢棄時的解鏈。本 capability 保證討論與變更之間的鏈結雙向可查、討論記錄蓋建立者章，空內容與壞 change metadata 一律拒絕寫入，且動詞在 remote 模式與本機同語意。

## Requirements

### Requirement: 討論記錄以 --slug 覆寫檔名

speclink discuss new SHALL 接受選配旗標 --slug,用於覆寫討論記錄的檔名與 frontmatter slug 欄位;topic SHALL 維持使用者輸入原文不受影響。--slug 的值 SHALL 僅接受純 ASCII kebab-case:小寫英文字母與數字組成的段落以單一連字號串接(不得為空、不得含大寫、空白、底線或非 ASCII 字元、不得以連字號開頭或結尾、不得出現連續連字號)。非法值時指令 SHALL 以非零 exit code 結束、於 stderr 說明原因,且 SHALL NOT 建立任何檔案。合法時 SHALL 於 speclink/discussions/ 下以該值為檔名建立記錄,人眼輸出與 --json 的 slug 欄位 SHALL 反映覆寫值;--slug 與既有討論同名時 SHALL 沿用現行已存在錯誤行為。本旗標為 Speclink 自有延伸,未帶 --slug 的既有輸出 SHALL 逐位元不變,回歸對照不受影響。

#### Scenario: 帶合法 --slug 以中文主題建立討論

- **WHEN** 執行 speclink discuss new 並給定中文主題「看板搜尋列」與 --slug board-search-bar
- **THEN** 建立 speclink/discussions/board-search-bar.md,frontmatter 的 topic 為「看板搜尋列」、slug 為 board-search-bar;stdout 顯示建立訊息含 board-search-bar;帶 --json 時 payload 的 slug 欄位為 board-search-bar、topic 欄位為原文

#### Scenario: 非法 --slug 值被拒且不落檔

- **WHEN** 執行 speclink discuss new 且 --slug 的值不符合純 ASCII kebab-case
- **THEN** 指令以非零 exit code 結束,stderr 說明 slug 格式要求,speclink/discussions/ 下不新增任何檔案

##### Example: 非法值一覽

| --slug 值 | 結果 | 原因 |
| --------- | ---- | ---- |
| Board-Search | 拒絕 | 含大寫字母 |
| 看板搜尋 | 拒絕 | 含非 ASCII 字元 |
| board_search | 拒絕 | 含底線 |
| board search | 拒絕 | 含空白 |
| -board | 拒絕 | 以連字號開頭 |
| board--search | 拒絕 | 連續連字號 |
| (空字串) | 拒絕 | 不得為空 |
| board-search-2 | 接受 | 合法 kebab-case |

#### Scenario: --slug 與既有討論同名

- **WHEN** 執行 speclink discuss new 且 --slug 的值等於一份既有討論的 slug
- **THEN** 指令以非零 exit code 結束並回報該討論已存在,不覆寫既有檔案


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 未帶 --slug 時自主題衍生檔名

未提供 --slug 時,speclink discuss new SHALL 維持既有衍生規則自主題產生 slug:前後空白修剪、ASCII 英數字轉小寫、空白與底線轉為連字號、ASCII 標點滌除、非 ASCII 字母(如 CJK)原樣保留、結尾連字號移除。衍生結果為空時 SHALL 以非零 exit code 報錯。此為後備行為的正典化,SHALL 與本變更前逐位元一致。

#### Scenario: 中英混合主題衍生 slug

- **WHEN** 執行 speclink discuss new 並給定主題且未帶 --slug
- **THEN** 以衍生規則產生 slug 並建立 speclink/discussions/ 下的對應檔案

##### Example: 衍生規則對照

| 主題 | 衍生 slug |
| ---- | --------- |
| Board Search | board-search |
| config context 與 rules GUI 編輯 | config-context-與-rules-gui-編輯 |
| 看板 搜尋列 | 看板-搜尋列 |
| !?! | (空,報錯) |


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論技能指示要求英文 slug

speclink 生成的 discuss 技能內容 SHALL 指示 agent 在建立討論記錄時,從主題自行衍生英文 kebab-case slug 並以 --slug 傳入;主題(topic)維持使用者語言原文。內嵌技能資產與 render golden 基準 SHALL 同步反映此指示。

#### Scenario: 生成的技能含 --slug 指引

- **WHEN** 執行 speclink init 或 speclink update 生成 claude 與 codex 的 discuss 技能
- **THEN** 生成的技能檔內容包含「衍生英文 kebab-case slug 並以 --slug 傳入」的指示,render golden 測試以更新後基準通過

---
### Requirement: 討論以 link 動詞併入既有變更

speclink discuss link SHALL 接受兩個位置參數（討論 slug 與既有變更名），鑄造變更側連結：變更 meta 檔（speclink/changes/<change>/.meta.yaml）的 from_discussion 欄位 SHALL 為逗號分隔清單——尚無該欄位時增寫為單值；已指向其他討論時 SHALL 於既有值尾端以逗號累加本 slug、既有值保留不覆蓋；清單已含本 slug 時 SHALL 為冪等成功不改檔。討論記錄（speclink/discussions/<slug>.md）SHALL 逐位元不變——link SHALL NOT 標記 status: promoted、SHALL NOT 寫 promoted_to；「已轉出」的標記職責移交 speclink discuss seal。open 與 concluded 狀態的討論皆 SHALL 可併入；已封存討論 SHALL NOT 可併入。指令不吃 stdin，旗標僅 --json。成功時 exit code 0，stdout 輸出單行成功訊息（含討論 slug 與變更名；--no-color 下無 ANSI 色彩）；帶 --json 時輸出含 slug 與 change 欄位（camelCase）的 payload。守衛失敗（討論不存在、討論已封存、變更不存在）時 SHALL 以非零 exit code 結束、stderr 說明原因，且兩側檔案 SHALL 逐位元不變。同一組合重跑 SHALL 為冪等成功：exit code 0 且兩側檔案內容不變。變更封存時，其 from_discussion 清單中的每份討論 SHALL 各自檢查三個條件皆成立才隨行封存：無其他在途變更的 from_discussion 清單引用該討論、該討論的 Conclusion 段已寫入內文（scaffold 佔位註解不算內文；判準 SHALL NOT 依 frontmatter status——promoted 討論寫入結論後 status 仍為 promoted）、且該討論的 frontmatter 不帶 `hold: true` 行；三條件皆成立時既有自動封存機制 SHALL 將該記錄移入 speclink/discussions/archive/。Conclusion 未寫入或帶 hold 的討論 SHALL 維持在途、SHALL NOT 隨行封存、SHALL NOT 出現於封存輸出的隨行封存清單，其後 discuss add-round、discuss conclude 與轉出動詞 SHALL 照常可用；討論記錄讀取失敗時 SHALL 視同未寫入結論（留在途，不吞進封存區）。「無其他在途變更引用」的判定 SHALL 對 meta 損壞的在途變更 fail-closed：任一在途變更的 .meta.yaml 存在但解析失敗時，SHALL 視同該變更仍引用此討論（無論其 from_discussion 實際內容為何），該討論 SHALL 維持在途、SHALL NOT 隨行封存、SHALL NOT 出現於封存輸出的隨行封存清單；變更本身照常封存。此判定與 speclink discuss conclude 閉環步的「壞 meta 視為仍引用」為同一條規則。僅單一來源討論且該討論已有結論、無 hold 之變更，其封存的人眼輸出 SHALL 與變更前逐位元一致。本指令為 Speclink 自有延伸；既有指令的人眼與 --json 輸出 SHALL 逐位元不變。

#### Scenario: 成功併入既有變更

- **WHEN** 執行 speclink discuss link 並給定一份未封存討論的 slug 與一個尚無 from_discussion 的既有變更名
- **THEN** exit code 0；stdout 單行成功訊息含該 slug 與變更名；speclink/changes/<change>/.meta.yaml 增寫 from_discussion: <slug>；討論記錄逐位元不變（status 與 promoted_to 皆不變）；帶 --json 時 payload 的 slug 與 change 欄位分別為兩參數值

#### Scenario: link 不改討論記錄

- **WHEN** 對任一狀態（open、concluded、或已由 seal 標記 promoted）的討論執行 speclink discuss link 指向既有變更
- **THEN** exit code 0；變更 meta 的 from_discussion 累加該 slug；討論記錄 frontmatter 與內文逐位元不變

#### Scenario: 出身自討論的變更再併入新討論

- **WHEN** 對 meta 已有 from_discussion 指向其他討論的變更執行 speclink discuss link 給定另一份討論的 slug
- **THEN** exit code 0；變更 meta 的 from_discussion 於既有值尾端累加本 slug、既有值保留；本討論與先前連結的討論記錄皆逐位元不變

##### Example: 累加後的 meta 欄位

- **GIVEN** 變更 cut-a 的 meta 含 from_discussion: alpha-search
- **WHEN** 執行 speclink discuss link beta-cache cut-a
- **THEN** cut-a 的 meta 欄位為 from_discussion: alpha-search, beta-cache；alpha-search 的記錄逐位元不變

#### Scenario: 同一組合重跑為冪等

- **WHEN** 對已互相連結的同一組討論與變更再次執行 speclink discuss link
- **THEN** exit code 0；變更 meta 檔與討論記錄內容逐位元不變

#### Scenario: 守衛拒絕且不落檔

- **WHEN** 執行 speclink discuss link 且命中任一守衛：討論不存在、討論已封存、變更不存在
- **THEN** 指令以非零 exit code 結束，stderr 說明原因，speclink/changes/ 與 speclink/discussions/ 下任何檔案逐位元不變

#### Scenario: 併入後隨變更自動封存

- **WHEN** 已 link 且 Conclusion 段已寫入內文、無 hold 行的討論，其變更執行封存，且無其他在途變更引用同一討論
- **THEN** 討論記錄自動移入 speclink/discussions/archive/，與 promote 型討論的既有封存行為一致

#### Scenario: 未有結論的討論不隨變更封存

- **WHEN** 討論中途轉出（或併入）的變更執行封存，該討論的 Conclusion 段仍為 scaffold 佔位註解、無其他在途變更引用它
- **THEN** 變更照常封存（exit code 0），該討論維持於 speclink/discussions/、SHALL NOT 移入 speclink/discussions/archive/，封存輸出的隨行封存清單不含該討論；其後對該討論執行 discuss add-round 與 discuss conclude 皆照常成功

#### Scenario: 帶 hold 的討論不隨變更封存

- **WHEN** 討論轉出的唯一變更執行封存，該討論 Conclusion 已寫入、frontmatter 帶 `hold: true`、無其他在途變更引用它
- **THEN** 變更照常封存（exit code 0），該討論維持於 speclink/discussions/、SHALL NOT 移入 speclink/discussions/archive/，封存輸出的隨行封存清單不含該討論；其後對該討論執行 speclink discuss promote 照常成功

#### Scenario: 多來源討論的變更封存逐一共行

- **WHEN** 封存 from_discussion 清單含兩份討論的變更
- **THEN** 清單中每份討論各自檢查存活引用、結論與 hold：無其他在途變更引用、已有結論且無 hold 者移入 speclink/discussions/archive/、人眼輸出逐討論各一行共行訊息；仍被引用、未有結論或帶 hold 者維持在途不動

#### Scenario: 在途變更 meta 損壞時討論不隨變更封存

- **WHEN** 封存一個 from_discussion 指向某討論的變更，該討論 Conclusion 已寫入、無 hold 行，且另有一個在途變更的 speclink/changes/<other>/.meta.yaml 存在但 YAML 解析失敗（其 from_discussion 內容不論）
- **THEN** 本變更照常封存（exit code 0）；該討論維持於 speclink/discussions/、SHALL NOT 移入 speclink/discussions/archive/，封存輸出的隨行封存清單不含該討論；人眼輸出與 --json payload 的其餘部分與變更前逐位元一致；修復該 meta 後再封存任一引用此討論的變更，三條件成立時討論照常隨行封存

##### Example: 壞 meta 的在途變更擋住隨行封存

- **GIVEN** 討論 d1 已有結論、無 hold；變更 cut 的 meta 含 from_discussion: d1，tasks 全數完成；另一在途變更 broken 的 .meta.yaml 內容為 `schema: [unclosed`（解析失敗）
- **WHEN** 執行 speclink archive cut
- **THEN** exit code 0，cut 移入 speclink/changes/archive/；d1 仍在 speclink/discussions/d1.md；封存輸出不含 d1 的隨行封存行


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 技能指示引導 ingest 型結論先鑄鏈

speclink 生成的 discuss 技能內容 SHALL 指示 agent：討論結論的 Capture to 指向既有變更時，先執行 speclink discuss link 鑄鏈、再導向 /speclink-ingest 更新該變更的 artifacts。生成的 ingest 技能內容 SHALL 指示 agent：目標變更 meta 帶 from_discussion 時，經 speclink discuss show 讀取該討論結論作為一等來源、併入既有對話脈絡或 plan（不取代），並於 artifacts 更新完成時執行 speclink discuss seal 標記已轉出。內嵌技能資產、repo 技能實例（claude 與 codex 兩工具）與 render golden 基準 SHALL 同步反映此指示。

#### Scenario: 生成的 discuss 技能含 link 指引

- **WHEN** 執行 speclink init 或 speclink update 生成 claude 與 codex 的 discuss 技能
- **THEN** 生成的技能檔內容包含「Capture to 指向既有變更時先執行 speclink discuss link 再走 /speclink-ingest」的指示，render golden 測試以更新後基準通過

#### Scenario: 生成的 ingest 技能含讀討論與封印指引

- **WHEN** 執行 speclink init 或 speclink update 生成 claude 與 codex 的 ingest 技能
- **THEN** 生成的技能檔內容包含「目標變更帶 from_discussion 時經 speclink discuss show 讀結論併入來源，並於完成時執行 speclink discuss seal」的指示，render golden 測試以更新後基準通過


<!-- @trace
source: discussion-reflection-seal
updated: 2026-07-09
code:
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_seal.rs
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/ingest.md
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
-->

---
### Requirement: 討論隨變更廢棄解鏈

speclink discard 廢棄變更時，對變更 meta 的 from_discussion 清單中每份討論 SHALL 解鏈：自記錄 frontmatter 的 promoted_to 逗號清單移除該變更名、其餘值保留；清單仍有值時狀態 SHALL 維持 promoted；清單因此變空時 SHALL 移除 promoted_to 行並回退狀態——記錄的 Conclusion 區非空時回 concluded、為空時回 open。記錄的 Context、Rounds 與 Conclusion 區內容 SHALL 逐位元不變。slug 無對應記錄時 SHALL 跳過且不視為錯誤。解鏈 SHALL 於刪除變更目錄前完成；對已解鏈的討論重跑 SHALL 冪等（變更名已不在 promoted_to 即不改檔）。

#### Scenario: 最後連結死亡回退 concluded

- **WHEN** 廢棄的變更名是某份有結論討論 promoted_to 的唯一值
- **THEN** 該記錄的 promoted_to 行消失、status 回 concluded；Context、Rounds 與 Conclusion 逐位元不變

##### Example: 回退前後的 frontmatter

- **GIVEN** 討論 alpha-search 的 frontmatter 含 status: promoted 與 promoted_to: cut-a，Conclusion 區非空
- **WHEN** 執行 speclink discard cut-a
- **THEN** frontmatter 變為 status: concluded 且無 promoted_to 行

#### Scenario: 仍有其他變更時維持 promoted

- **WHEN** 廢棄的變更名只是某討論 promoted_to 逗號清單的其中一員
- **THEN** 清單移除該名、其餘值保留；status 維持 promoted

#### Scenario: 無結論的討論回退 open

- **WHEN** 廢棄的變更名是某份 Conclusion 區為空的討論（open 狀態經 link 併入）promoted_to 的唯一值
- **THEN** 該記錄的 promoted_to 行消失、status 回 open

#### Scenario: 多來源討論逐一解鏈

- **WHEN** 廢棄 from_discussion 清單含兩份討論的變更
- **THEN** 兩份記錄各自依上述規則處理：一份因清單空而回退、另一份仍被其他變更引用則僅縮減清單並維持 promoted

#### Scenario: 缺失記錄跳過

- **WHEN** 廢棄的變更 from_discussion 指向的某 slug 無對應記錄（live 與 archive 皆無）
- **THEN** 該 slug 跳過、其餘討論照常解鏈；指令不因此失敗

<!-- @trace
source: discard-change-verb
updated: 2026-07-09
code:
  - README.en.md
  - README.md
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-core/src/discard.rs
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/lib.rs
  - crates/speclink-core/src/store.rs
  - crates/speclink-core/src/teststore.rs
  - crates/speclink-fs/src/lib.rs
  - crates/speclink-fs/tests/store_fs.rs
  - crates/speclink-node/src/store_bridge.rs
-->

---
### Requirement: 內容落地以 seal 動詞標記已轉出

speclink discuss seal SHALL 接受兩個位置參數（討論 slug 與變更名）。前置守衛 SHALL 全數通過方可寫入：討論 SHALL 存在且未封存、變更 SHALL 存在、且變更 meta 的 from_discussion 清單 SHALL 含該 slug（鏈須先由 link／promote／new change 鑄妥）——任一不滿足時 SHALL 以非零 exit code 結束、stderr 說明原因，且兩側檔案逐位元不變。守衛通過時：討論記錄 frontmatter 的 status SHALL 標記 promoted（由 open 或 concluded 轉入），promoted_to SHALL 以逗號累加該變更名、既有值保留不覆蓋。指令不吃 stdin，旗標僅 --json 與 --no-color。成功時 exit code 0、stdout 單行成功訊息（--no-color 下無 ANSI 色彩）；帶 --json 時輸出含 slug 與 change 欄位（camelCase）的 payload。同一組合重跑 SHALL 為冪等成功：promoted_to 已含該變更名時不改檔、exit code 0。本指令為 Speclink 自有延伸。

#### Scenario: 成功封印標記已轉出

- **WHEN** 對一份 concluded 討論執行 speclink discuss seal，且目標變更 meta 的 from_discussion 已含該 slug
- **THEN** exit code 0；討論 frontmatter 變為 status: promoted 且 promoted_to 含該變更名；stdout 單行成功訊息；帶 --json 時 payload 的 slug 與 change 欄位分別為兩參數值

#### Scenario: 鏈未鑄妥守衛拒絕

- **WHEN** 執行 speclink discuss seal 但目標變更 meta 的 from_discussion 不含該 slug
- **THEN** 指令以非零 exit code 結束、stderr 說明鏈未存在；討論記錄與變更 meta 皆逐位元不變

#### Scenario: 重跑封印為冪等

- **WHEN** 對 promoted_to 已含該變更名的討論再次執行 speclink discuss seal
- **THEN** exit code 0；討論記錄逐位元不變

##### Example: seal 守衛一覽

| 情境 | 結果 |
| ---- | ---- |
| slug 無對應討論記錄 | 拒絕：討論不存在 |
| slug 僅存在於 discussions/archive/ | 拒絕：討論已封存 |
| 變更名無對應目錄 | 拒絕：變更不存在 |
| 變更 meta 的 from_discussion 未含該 slug | 拒絕：鏈未鑄妥 |
| promoted_to 已含該變更名 | 冪等成功，不改檔 |


<!-- @trace
source: spectra-legacy-cleanup
updated: 2026-07-27
code:
  - README.en.md
  - README.md
  - apps/desktop/src/App.tsx
  - apps/desktop/src/components/ProjectTabs.tsx
  - apps/desktop/src/index.css
  - crates/speclink-cli/src/color.rs
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/tests/discuss_promote_snapshot.rs
  - crates/speclink-cli/tests/task_done_stamps.rs
  - crates/speclink-core/assets/skills/archive.md
  - crates/speclink-core/src/analyzer.rs
  - crates/speclink-core/src/archive.rs
  - crates/speclink-core/src/command/mod.rs
  - crates/speclink-core/src/config.rs
  - crates/speclink-core/src/demo.rs
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/drift.rs
  - crates/speclink-core/src/init.rs
  - crates/speclink-core/src/instructions.rs
  - crates/speclink-core/src/lib.rs
  - crates/speclink-core/src/listing.rs
  - crates/speclink-core/src/model.rs
  - crates/speclink-core/src/newcmd.rs
  - crates/speclink-core/src/preflight.rs
  - crates/speclink-core/src/schema.rs
  - crates/speclink-core/src/skills.rs
  - crates/speclink-core/src/status.rs
  - crates/speclink-core/src/tasks.rs
  - crates/speclink-core/src/validate.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - crates/speclink-host/src/context.rs
  - docs/platform-architecture.zh-TW.md
  - packages/ui/src/__tests__/delta.test.ts
  - packages/ui/src/__tests__/taskList.test.tsx
  - packages/ui/src/components/ChangeList.tsx
  - packages/ui/src/components/DeltaBadges.tsx
  - packages/ui/src/components/RichDetailDrawer.tsx
  - packages/ui/src/delta.ts
  - packages/ui/src/index.ts
  - packages/ui/src/theme.css
-->

---
### Requirement: from_discussion 鏈可經 show --json 觀察

speclink show <change> --json 的 payload SHALL 含 fromDiscussions 欄位（camelCase），值為變更 meta from_discussion 逗號清單解析後去除空白的有序字串陣列；變更無 from_discussion 時 SHALL 為空陣列。既有 payload 欄位 SHALL 逐位元不變。

#### Scenario: 有連結時列出討論 slug

- **WHEN** 對 meta 含 from_discussion: alpha-search, beta-cache 的變更執行 speclink show <change> --json
- **THEN** payload 的 fromDiscussions 為 ["alpha-search", "beta-cache"]（順序與 meta 一致）

#### Scenario: 無連結時為空陣列

- **WHEN** 對 meta 無 from_discussion 的變更執行 speclink show <change> --json
- **THEN** payload 的 fromDiscussions 為空陣列 []；其餘欄位不變

<!-- @trace
source: discussion-reflection-seal
updated: 2026-07-09
code:
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_seal.rs
  - crates/speclink-core/assets/skills/discuss.md
  - crates/speclink-core/assets/skills/ingest.md
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
-->

---
### Requirement: 討論重新結論標記已反映變更待重新反映

speclink discuss conclude 寫入結論後 SHALL 檢查討論記錄 frontmatter 的 promoted_to：非空時 SHALL 對其中每個變更名判存活——僅 speclink/changes/<name>/ 存在（active）者納入蓋章，僅存在於 speclink/changes/archive/ 者 SHALL 跳過。對每個納入的 active 變更，其 meta 檔（speclink/changes/<name>/.meta.yaml）的 restale_from 欄位 SHALL 以逗號累加本討論 slug——尚無該欄位時增寫為單值、已有其他值時於尾端累加、已含本 slug 時 SHALL 冪等不改該檔；既有 meta 欄位 SHALL 逐字保留。判存活的鍵 SHALL 為 promoted_to 非空（曾被反映），SHALL NOT 綁 status 欄位值。promoted_to 為空、或其項全為已歸檔變更時，SHALL NOT 寫入任何變更 meta。討論記錄的 Context、Rounds 區 SHALL 逐位元不變（僅 Conclusion 區依既有 conclude 行為改寫）。成功時 stdout SHALL 於既有結論訊息後，另報告被標記待重新反映的 active 變更清單（無則不報告）；帶 --json 時 payload SHALL 含被標記變更名的陣列。本行為為 Speclink 自有延伸；未觸發蓋章時（promoted_to 空）既有 conclude 的人眼與 --json 輸出 SHALL 逐位元不變。

#### Scenario: 重新結論已反映討論蓋章其 active 變更

- **WHEN** 對 promoted_to 含一個 active 變更名的討論執行 speclink discuss conclude
- **THEN** 該變更 meta 的 restale_from 累加本討論 slug；討論記錄除 Conclusion 區外逐位元不變；stdout 報告該變更被標記待重新反映

#### Scenario: 蓋章跳過已歸檔變更

- **WHEN** 對 promoted_to 同時含一個 active 變更與一個已歸檔變更的討論執行 speclink discuss conclude
- **THEN** 僅 active 變更 meta 的 restale_from 累加本 slug；已歸檔變更目錄下任何檔案逐位元不變

#### Scenario: promoted_to 空的結論不蓋章

- **WHEN** 對 promoted_to 為空（尚未 seal）的討論執行 speclink discuss conclude
- **THEN** 不寫入任何變更 meta；既有 conclude 的人眼與 --json 輸出逐位元不變

#### Scenario: 重複重新結論為冪等

- **WHEN** 對已因先前結論而使某 active 變更 restale_from 含本 slug 的討論再次執行 speclink discuss conclude
- **THEN** 該變更 meta 逐位元不變（restale_from 已含本 slug 不重複累加）

##### Example: 蓋章後的變更 meta

- **GIVEN** 討論 alpha-search 的 promoted_to 含 active 變更 cut-a，cut-a 的 meta 無 restale_from
- **WHEN** 執行 speclink discuss conclude alpha-search 帶新結論
- **THEN** cut-a 的 meta 增寫 restale_from: alpha-search


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: seal 清除變更的 restale 旗標

speclink discuss seal 通過既有守衛並標記討論 promoted 後 SHALL 額外自目標變更 meta 檔的 restale_from 逗號清單移除本討論 slug：清單移除後仍有值時保留其餘值、變空時 SHALL 移除 restale_from 行；本 slug 不在清單（或無該欄位）時 SHALL 冪等不改該檔。清除 SHALL 僅動 restale_from 欄位，變更 meta 其餘欄位與討論記錄 SHALL 逐位元不變。此清除使 re-conclude → re-ingest → seal 成閉環：seal 作為誠實的「內容落地」動作，清掉對應該討論的過期標記。既有 seal 的守衛、promoted 標記、輸出與冪等行為 SHALL 不變。

#### Scenario: seal 清除對應 slug 的 restale 旗標

- **WHEN** 對 restale_from 含本討論 slug 的目標變更執行 speclink discuss seal
- **THEN** 該變更 meta 的 restale_from 移除本 slug；其餘 restale_from 值與所有其他欄位逐位元不變；討論如常標記 promoted

#### Scenario: restale_from 變空移除整行

- **WHEN** seal 移除的 slug 是目標變更 restale_from 的唯一值
- **THEN** 該變更 meta 的 restale_from 行消失；其他欄位逐位元不變

#### Scenario: 無對應旗標時清除為冪等

- **WHEN** 對 restale_from 不含本 slug（或無該欄位）的目標變更執行 speclink discuss seal
- **THEN** 變更 meta 逐位元不變（除既有 seal 的 from_discussion／promoted 相關行為外）

##### Example: 多討論過期時 per-slug 清除

- **GIVEN** 變更 cut-a 的 meta 含 restale_from: alpha-search, beta-cache
- **WHEN** 執行 speclink discuss seal alpha-search cut-a
- **THEN** cut-a 的 restale_from 變為 beta-cache（beta-cache 仍待其各自 re-seal）

<!-- @trace
source: reconclude-restale
updated: 2026-07-09
code:
  - apps/desktop/core/src/query.rs
  - apps/desktop/src/__tests__/tauriDataSource.test.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/reconclude_restale.rs
  - crates/speclink-core/assets/skills/ingest.md
  - crates/speclink-core/src/analyzer.rs
  - crates/speclink-core/src/discuss.rs
  - crates/speclink-core/src/listing.rs
  - crates/speclink-core/src/model.rs
  - crates/speclink-core/tests/golden/claude.snapshot.md
  - crates/speclink-core/tests/golden/codex.snapshot.md
  - crates/speclink-core/tests/golden/neutral-cli.snapshot.md
  - crates/speclink-core/tests/golden/neutral-tool-call.snapshot.md
  - packages/ui/src/__tests__/kanban.test.tsx
  - packages/ui/src/adapter.ts
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/i18n.tsx
-->

---
### Requirement: 討論內容寫入動詞拒絕空內容

討論內容寫入動詞（context、add-round、conclude）SHALL 在其內容去除前後空白後為空時以錯誤中止，SHALL NOT 靜默寫入空的 Context／Round／Conclusion；conclude 遇空內容 SHALL NOT 將討論 status 翻為 concluded。錯誤訊息 SHALL 指出內容為空並提醒可能漏帶 --stdin。此空內容檢查 SHALL 置於引擎（core::discuss）以覆蓋所有前門（本地 CLI、遠端 CLI、桌面）。CLI SHALL 於標準輸入為管線（非互動終端）時讀取其內容作為動詞內容，不論是否帶 --stdin 旗標；--stdin 旗標 SHALL 維持被接受以相容既有腳本。add-round SHALL 維持純附加，SHALL NOT 提供改寫既有輪的動詞；context 與 conclude SHALL 維持重跑即覆寫該區段的既有行為。

#### Scenario: add-round 空內容中止且不新增輪

- **WHEN** 對某討論執行 add-round，而提供的內容去除前後空白後為空（例如漏帶 --stdin 且無管線輸入）
- **THEN** 指令以錯誤中止、不新增任何 Round，錯誤訊息指出內容為空並提醒 --stdin

#### Scenario: conclude 空內容中止且不翻狀態

- **WHEN** 對某討論執行 conclude，而內容去除前後空白後為空
- **THEN** 指令以錯誤中止、不寫入空 Conclusion，且該討論 status 不翻為 concluded

#### Scenario: context 空內容中止且不覆寫

- **WHEN** 對某討論執行 context，而內容去除前後空白後為空
- **THEN** 指令以錯誤中止、不以空內容覆寫既有 Context 區段

#### Scenario: 管線內容於未帶 --stdin 時仍被寫入

- **WHEN** 以管線將非空內容送入 add-round，但未帶 --stdin 旗標
- **THEN** 該內容被當作輪內容寫入，不因漏帶旗標而靜默成空

#### Scenario: 空內容 guard 覆蓋桌面前門

- **WHEN** 桌面經內嵌引擎對某討論以空內容執行任一內容寫入動詞
- **THEN** 該寫入以與 CLI 相同的 core guard 被拒，不產生空區段

<!-- @trace
source: discuss-content-guard
updated: 2026-07-09
code:
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/main.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_content_guard.rs
  - crates/speclink-core/src/discuss.rs
-->

---
### Requirement: 討論記錄蓋建立者章

建立討論記錄（discuss new）時，引擎 SHALL 於記錄 frontmatter 蓋建立者 created_by，取自 git 身分（user.name 與 email）；git 身分不可得時 SHALL 省略該欄位。discuss list 與 show 的 --json 輸出 SHALL 以 camelCase createdBy 曝露該值，缺席時省略。既有無 created_by 的討論記錄 SHALL 照常運作，其 createdBy 缺席、不報錯。

#### Scenario: discuss new 於有 git 身分時蓋建立者

- **WHEN** 於設有 git user.name 與 email 的專案執行 discuss new
- **THEN** 產生的討論記錄 frontmatter 含 created_by 為該 git 身分，且 discuss show --json 的 createdBy 為同值

#### Scenario: 無 git 身分時省略建立者

- **WHEN** 於無可解析 git 身分的環境執行 discuss new
- **THEN** 討論記錄不含 created_by，--json 的 createdBy 缺席，記錄仍正常建立

#### Scenario: 既有無建立者記錄照常運作

- **WHEN** list 或 show 一筆 frontmatter 無 created_by 的既有討論
- **THEN** 指令正常輸出、其 createdBy 缺席，不報錯

<!-- @trace
source: desktop-card-identity
updated: 2026-07-09
code:
  - apps/desktop/core/src/discussions.rs
  - apps/desktop/core/src/query.rs
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-core/src/discuss.rs
  - packages/ui/src/__tests__/discussionColumn.test.tsx
  - packages/ui/src/__tests__/discussionDrawer.test.tsx
  - packages/ui/src/__tests__/kanban.test.tsx
  - packages/ui/src/adapter.ts
  - packages/ui/src/components/ChangeCard.tsx
  - packages/ui/src/components/DiscussionColumn.tsx
  - packages/ui/src/components/DiscussionDrawer.tsx
  - packages/ui/src/i18n.tsx
-->

---
### Requirement: 討論鏈結動詞對壞 change metadata 拒絕

speclink discuss link 與 speclink discuss seal 在對象 change 的 `.meta.yaml` 存在但 YAML 解析失敗時 SHALL 以帶檔案位置與解析原因的錯誤拒絕：SHALL NOT 寫入該 change 的 metadata，也 SHALL NOT 改動討論記錄。壞 metadata SHALL NOT 被解讀為「無 from_discussion 鏈」或「無 restale 旗標」——拒絕原因 SHALL 是 metadata 損壞，而非既有守衛的「鏈不存在」誤導訊息。

#### Scenario: link 對壞 metadata 拒絕且兩側皆不寫

- **WHEN** 執行 speclink discuss link 給定一份未封存討論的 slug 與一個 `.meta.yaml` 為壞 YAML 的既有變更名
- **THEN** 以非零 exit code 結束；該 `.meta.yaml` 與 discussions/ 下該討論記錄皆逐位元不變

#### Scenario: seal 對壞 metadata 拒絕且不誤報鏈缺失

- **WHEN** 對壞 metadata 的變更執行 speclink discuss seal（兩個位置參數：討論 slug 與該變更名）
- **THEN** 以非零 exit code 結束；stderr 指出 metadata 檔損壞（而非 from_discussion 不含該 slug）；兩側檔案逐位元不變


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論動詞於 remote 模式與本機同語意

remote 模式下 speclink discuss new 的 --slug 覆寫、speclink discuss discard（含 --force）、speclink discuss link 與 speclink discuss seal SHALL 可用，語意與 fs 模式一致。slug 的 ASCII kebab-case 驗證與 discard 的有輪 guard SHALL 由引擎於 server 端執行（單一事實來源），CLI 與 server 路由 SHALL NOT 重複實作驗證邏輯；引擎拒絕 SHALL 映射為語義化錯誤訊息與非零 exit code。未升級的舊 server 對新動詞回應找不到端點時，CLI SHALL 呈現語義化錯誤訊息並以非零 exit code 結束，SHALL NOT panic。

#### Scenario: remote 帶 --slug 以中文主題建立討論

- **WHEN** 於 remote 模式執行 speclink discuss new 並給定中文主題「看板搜尋列」與 --slug board-search-bar
- **THEN** server 端建立 slug 為 board-search-bar 的討論記錄，topic 保留中文原文；stdout 顯示建立訊息含 board-search-bar，--json 的 slug 欄位為 board-search-bar

#### Scenario: remote 非法 --slug 被拒且 server 不落檔

- **WHEN** 於 remote 模式執行 speclink discuss new 並帶 --slug「中文slug」
- **THEN** exit code 非 0，stderr 說明 slug 格式要求，server 端未建立任何討論記錄

#### Scenario: remote discard 的輪數 guard 與本機一致

- **WHEN** 於 remote 模式對 server 上一筆 0 輪討論執行 speclink discuss discard，再對一筆已有 2 輪的討論執行同指令（無 --force）
- **THEN** 0 輪記錄被刪除且 exit code 為 0；2 輪記錄保留、exit code 非 0 且 stderr 提示需 --force；對 2 輪記錄帶 --force 重試則刪除成功

#### Scenario: remote link 鑄鏈可經 show 觀察

- **WHEN** 於 remote 模式執行 speclink discuss link 某已結論討論與某既有 change，隨後執行 speclink show 該 change --json
- **THEN** link 指令 exit code 為 0，show 的 payload 中 from_discussion 鏈含該討論 slug，與 fs 模式同欄位形狀

#### Scenario: remote seal 標記已轉出

- **WHEN** 於 remote 模式對已 link 的討論執行 speclink discuss seal
- **THEN** exit code 為 0，該討論於 server 端標記為已轉出（promoted），speclink discuss list --json 反映該狀態

<!-- @trace
source: remote-cli-parity
updated: 2026-07-31
code:
  - apps/desktop/src-tauri/src/remote.rs
  - apps/desktop/src-tauri/tests/remote_data.rs
  - apps/desktop/src/__tests__/remoteDataSource.test.ts
  - crates/speclink-cli/src/commands.rs
  - crates/speclink-cli/src/remote_commands.rs
  - crates/speclink-cli/tests/discuss_slug.rs
  - crates/speclink-cli/tests/remote_verb_parity.rs
  - crates/speclink-cli/tests/remote_write_path.rs
  - crates/speclink-protocol/src/command.rs
  - crates/speclink-protocol/src/query.rs
  - crates/speclink-remote/src/client.rs
  - crates/speclink-remote/tests/typed_client.rs
  - crates/speclink-server/src/app.rs
  - crates/speclink-server/src/routes.rs
  - crates/speclink-server/tests/backup_e2e.rs
  - crates/speclink-server/tests/discussion_routes.rs
  - crates/speclink-server/tests/e2e_cli.rs
  - crates/speclink-server/tests/query_routes.rs
  - crates/speclink-server/tests/verb_api.rs
  - docs/verb-contract.md
  - docs/verb-contract.zh-TW.md
-->

---
### Requirement: 討論記錄以 --kind 標記改進討論

speclink discuss new SHALL 接受選配旗標 --kind,白名單僅接受 improve。合法值時 SHALL 於 frontmatter 增 kind 欄位,--json payload SHALL 增 kind 欄位,人眼輸出 SHALL 沿用既有建立訊息格式、SHALL NOT 新增行。非白名單值時指令 SHALL 以非零 exit code 結束、於 stderr 說明僅接受 improve,且 SHALL NOT 建立任何檔案。未帶 --kind 時人眼輸出與 --json SHALL 逐位元不變,回歸對照不受影響。無 kind 欄位的既有記錄 SHALL 視為一般討論,SHALL NOT 要求遷移。speclink discuss list --json 與 speclink discuss show --json SHALL 於記錄有 kind 時曝露該欄位、無 kind 時省略該鍵。本旗標為 Speclink 自有延伸。

#### Scenario: 帶 --kind improve 建立改進討論

- **WHEN** 執行 speclink discuss new 並給定主題、合法 --slug 與 --kind improve
- **THEN** 建立的記錄 frontmatter 含 kind: improve;帶 --json 時 payload 的 kind 欄位為 improve;人眼輸出與未帶 --kind 時的建立訊息格式一致

#### Scenario: 非法 kind 值被拒且不落檔

- **WHEN** 執行 speclink discuss new 且 --kind 的值不是 improve
- **THEN** 指令以非零 exit code 結束,stderr 說明僅接受 improve,speclink/discussions/ 下不新增任何檔案

#### Scenario: 未帶 --kind 輸出不變

- **WHEN** 執行 speclink discuss new 未帶 --kind
- **THEN** 人眼輸出與 --json payload 與本旗標引入前逐位元一致,frontmatter 無 kind 欄位

#### Scenario: list 與 show 曝露 kind

- **WHEN** 對含 kind: improve 的記錄執行 speclink discuss list --json 與 speclink discuss show --json
- **THEN** 兩者 payload 均含 kind 欄位且值為 improve;對無 kind 的記錄則 payload 不含該鍵


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論記錄結構錨定與撞名內容跳脫

引擎解析討論記錄時 SHALL 只把整行為「## Context」「## Rounds」「## Conclusion」的行視為結構標題，並保留 pre-scaffold 容忍：未經跳脫、行首為「## Round 」的行亦視為區段邊界（pre-scaffold 版面的既有輪與結論不得因區段替換而遺失）；輪內文中其他以「## 」開頭的行 SHALL NOT 截斷區段、SHALL NOT 改變 add-round 的插入點。討論內容寫入動詞（context、add-round、conclude）SHALL 在落盤前把撞名內容行（整行為結構標題，或行首為「### Round 」「## Round 」前綴）以 markdown 反斜線跳脫；成對 fenced code block（``` 或 ~~~ 圍欄）內的行 SHALL NOT 跳脫、SHALL NOT 視為結構或輪標題，且寫入動詞 SHALL 使落盤內容的圍欄行成對——內容含奇數個圍欄行時，最後一個落單的圍欄行一併以反斜線跳脫。輪計數 SHALL 只認合法輪標題形狀（「### Round <編號> — <mode> (<日期>)」，與 UI 輪切分同形；並保留 pre-scaffold「## Round 」前綴的容忍），SHALL NOT 因內文撞名而膨脹或跳號。桌面與 Web 的區段切分 SHALL 與引擎採同一結構標題白名單與容忍規則。

#### Scenario: 輪內文含二級標題行時新輪仍落於既有輪之後

- **WHEN** 既有 Round 1 的內文含一行「## 背景」，執行 add-round 追加第二輪
- **THEN** Round 2 標題插在 Round 1 完整內文之後、Conclusion 結構標題之前；Round 1 的內文（含該「## 背景」行）完整留在 Round 1 標題之下

##### Example: 兩輪順序與內文歸屬

- **GIVEN** Round 1 內文兩行——「## 背景」與「首輪本文」
- **WHEN** add-round 追加內文為「次輪本文」的 Round 2
- **THEN** 文件順序為：Round 1 標題、「## 背景」、「首輪本文」、Round 2 標題、「次輪本文」、Conclusion 結構標題

#### Scenario: 結論寫入不落入輪內

- **WHEN** 某輪內文原始輸入含整行「## Conclusion」，其後執行 conclude
- **THEN** 該內容行以跳脫形式留在該輪內文中；結論內容寫入文件的結構 Conclusion 區段；既有輪內文不被改寫

#### Scenario: 撞名輪標題行不膨脹輪計數

- **WHEN** 某輪內文含行首為「### Round 」的行，隨後 add-round 追加新輪
- **THEN** 新輪編號等於既有合法輪數加一，無跳號；discuss list 回報的輪數等於合法輪標題數

#### Scenario: 區段切分不被輪內文截斷

- **WHEN** 桌面或 Web 檢視的討論記錄，其某輪內文含以「## 」開頭的行
- **THEN** Rounds 區段完整切分至 Conclusion 結構標題為止，該輪內文完整顯示於該輪之下

<!-- @trace
source: fix-discuss-section-anchor
updated: 2026-08-27
-->

---
### Requirement: conclude 於全數轉出變更已封存時順手封存討論

speclink discuss conclude 寫入結論後 SHALL 檢查閉環條件：討論 frontmatter 的 promoted_to 清單非空、無任何在途變更的 from_discussion 清單引用本討論，且本次寫入後記錄不帶 `hold: true` 行。三條件皆成立時 SHALL 於結論寫入後將討論記錄移入 speclink/discussions/archive/（沿用既有討論封存的檔名與同日撞名解法），stdout 於既有輸出之後 SHALL 多一行告知已順手封存（--no-color 下無 ANSI 色彩），帶 --json 時 payload SHALL 增 autoArchived 欄位（camelCase 布林）且僅於觸發時出現。任一條件不成立時 SHALL NOT 封存，不帶 --hold 時人眼與 --json 輸出 SHALL 與變更前逐位元一致（不出現 autoArchived 鍵）。寫入順序為兩步：先寫結論（含 hold 行的寫入或移除）、再嘗試封存；封存步失敗時結論寫入 SHALL NOT 回滾——可觀察狀態為「已結論、記錄仍在 speclink/discussions/」，指令以非零 exit code 結束、stderr 說明封存步失敗原因，其後執行 speclink discuss archive SHALL 可收尾。此閉環與連帶封存守門互補：conclude 時仍有轉出變更在途則交由最後一個變更封存時隨行封存；帶 hold 的記錄則等待帶 --last 的轉出清掉旗標後，由最後一個轉出變更封存時隨行封存，或由使用者以 speclink discuss archive 收尾。

#### Scenario: 全數轉出變更已封存時 conclude 順手封存

- **WHEN** 對 promoted_to 含一個變更名、該變更已封存、無在途變更引用的討論執行不帶 --hold 的 speclink discuss conclude 寫入結論
- **THEN** exit code 0；結論寫入記錄且 status 保持 promoted；記錄移入 speclink/discussions/archive/；stdout 多一行告知順手封存；帶 --json 時 payload 含 autoArchived: true

#### Scenario: 仍有轉出變更在途時 conclude 不封存

- **WHEN** 對 promoted_to 非空、但仍有一個在途變更的 from_discussion 引用本討論的討論執行 speclink discuss conclude
- **THEN** exit code 0；結論寫入，記錄維持於 speclink/discussions/；人眼與 --json 輸出與本變更前的 conclude 行為逐位元一致，無 autoArchived 鍵

#### Scenario: 帶 --hold 時 conclude 不封存

- **WHEN** 對 promoted_to 含一個已封存變更名、無在途變更引用的討論執行 speclink discuss conclude --hold
- **THEN** exit code 0；結論寫入、frontmatter 含 `hold: true`；記錄維持於 speclink/discussions/；stdout 無順手封存行、有保留在途行；帶 --json 時 payload 含 held: true 且無 autoArchived 鍵

#### Scenario: 未曾轉出的討論 conclude 行為不變

- **WHEN** 對 promoted_to 缺席的 open 討論執行 speclink discuss conclude
- **THEN** exit code 0；status 轉為 concluded，記錄維持在途；人眼與 --json 輸出與本變更前逐位元一致

#### Scenario: 閉環封存步失敗保留結論

- **WHEN** conclude 的閉環條件成立、結論寫入成功、但封存步因儲存層錯誤失敗
- **THEN** 指令以非零 exit code 結束，stderr 說明封存步失敗原因；結論已寫入且不回滾，記錄仍於 speclink/discussions/；其後執行 speclink discuss archive 該 slug 成功收尾


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論定案以 search 動詞可查

speclink discuss search SHALL 接受一個以上的位置參數作為關鍵字，旗標僅 --json 與 --no-color，不吃 stdin。比對 SHALL 為不分大小寫的子字串比對，多個關鍵字任一命中即算命中。比對範圍 SHALL 限於記錄的 topic、slug 與四種決定行：各輪內以 `**Ruled out**:` 起頭的行，以及 Conclusion 區內以 `**Decision**:`、`**Rejected alternatives**:`、`**Deferred**:` 起頭的行；每個決定行 SHALL 連同其後緊接的條列行（以 `- `、`* `、`+ ` 或 `N. ` 起頭、直到第一個非條列行為止）一併參與比對，每個命中的條列行各為一筆 match，kind 與 where 同其標記行。其他行（Focus、Position、Open、Evidence 與散文）SHALL NOT 參與比對。搜尋範圍 SHALL 預設同時涵蓋在途（speclink/discussions/）與封存（speclink/discussions/archive/）記錄，無旗標可縮減。每筆命中 SHALL 帶該記錄的既有列表欄位（slug、topic、status、rounds、created、createdBy 有才出、kind 有才出、path、archived）與 matches 陣列；每個 match SHALL 帶 kind（topic、slug、ruled-out、decision、rejected、deferred 之一）、where（frontmatter、round-N 或 conclusion）與 text（該行原文去前後空白）。排序 SHALL 為 topic 或 slug 命中者排前、其餘其後；兩群內各依 created 由新到舊、同日依 slug 字典序；同一記錄的 matches 依文件順序。人眼輸出：零命中 SHALL 於 stdout 印 `No discussions match "<關鍵字以空白接起>".`；有命中 SHALL 以標題行 `Discussions matching "<關鍵字>":` 起頭，每筆一行 `  • <slug> [<status>, archived|live] (<created>) — <topic>`，其下每個 match 各一行縮排的 `<where> <kind>: <text>`；--no-color 下 SHALL 無 ANSI 色彩。--json SHALL 輸出 `{ "hits": [...] }`（欄位 camelCase），零命中為空陣列。成功（含零命中）exit code SHALL 為 0；未帶任何關鍵字 SHALL 以非零 exit code 結束、stderr 說明用法、stdout 無輸出。記錄缺輪標題或 Conclusion 區時 SHALL 仍以 topic 與 slug 參與比對，缺的區段視為無決定行，SHALL NOT 使整個查詢失敗。本動詞 SHALL NOT 寫入任何檔案。既有 discuss list 與 discuss show 的人眼與 --json 輸出 SHALL 逐位元不變。remote 模式下本動詞 SHALL 可用且人眼與 --json 輸出與本機同形（path 缺席與 promotedTo、concluded 增欄沿用 discuss list 的既定分歧）；離線、認證失效與 revision 衝突的可觀察行為 SHALL 沿既有 remote 讀取動詞的錯誤分類與訊息，不另立訊息。人眼輸出為英文，與既有 discuss 動詞一致，不隨 locale 設定變動。本動詞為 Speclink 自有延伸。

#### Scenario: 決定行命中回傳輪號與原文

- **WHEN** 某封存記錄第 2 輪含一行 `**Ruled out**: RichDetailDrawer 加 readOnly 旗標（分支地獄）`，執行 speclink discuss search drawer --json
- **THEN** exit code 0；hits 含該記錄，其 archived 為 true，matches 含一筆 kind 為 ruled-out、where 為 round-2、text 為該行原文（去前後空白）的項目

#### Scenario: 標記獨占一行時其下條列行命中

- **WHEN** 某封存記錄第 1 輪的 `**Ruled out**:` 獨占一行，其下兩行條列 `- 只在 tray.ts 修落頁` 與 `- 把 drawer 拿掉`，接著空行與 `**Open**: drawer naming`，執行 speclink discuss search drawer --json
- **THEN** 該記錄的 matches 恰含一筆 kind 為 ruled-out、where 為 round-1、text 為 `- 把 drawer 拿掉` 的項目；`**Open**:` 行不命中

#### Scenario: 非決定行不命中且零命中回空

- **WHEN** 唯一含關鍵字 sidecar 的記錄只在 Evidence 行提到它，執行 speclink discuss search sidecar 與 speclink discuss search sidecar --json
- **THEN** 人眼輸出恰為一行 `No discussions match "sidecar".`、exit code 0；--json 輸出 `{ "hits": [] }`、exit code 0

#### Scenario: 多關鍵字任一命中並依 topic 命中優先排序

- **WHEN** 記錄 A（created 2026-07-01）的 topic 含 golden、記錄 B（created 2026-08-01）只在 Conclusion 的 `**Deferred**:` 行含 SSE，執行 speclink discuss search golden sse --json
- **THEN** hits 依序為 A、B：A 的 matches 含 kind 為 topic、where 為 frontmatter 的項目；B 的 matches 含 kind 為 deferred、where 為 conclusion 的項目；大小寫差異（SSE 對 sse）不影響命中

##### Example: 排序規則

| 記錄 | 命中位置 | created | 輸出順位 |
| ---- | -------- | ------- | -------- |
| A | topic | 2026-07-01 | 1 |
| C | slug | 2026-06-01 | 2 |
| B | conclusion Deferred | 2026-08-01 | 3 |
| D | round-1 Ruled out | 2026-05-01 | 4 |

#### Scenario: 人眼輸出格式與 --no-color

- **WHEN** 對前述 A、B 兩筆命中執行 speclink discuss search golden sse --no-color
- **THEN** stdout 第一行為 `Discussions matching "golden sse":`，接著每筆一行 `  • <slug> [<status>, archived|live] (<created>) — <topic>`，其下每個 match 各一行縮排的 `<where> <kind>: <text>`；全程無 ANSI 色彩；exit code 0

#### Scenario: 未帶關鍵字

- **WHEN** 執行 speclink discuss search 不帶任何位置參數
- **THEN** 以非零 exit code 結束、stderr 說明用法、stdout 無輸出；不建立或改動任何檔案

#### Scenario: 記錄缺區段時不使查詢失敗

- **WHEN** 某在途記錄尚無任何輪與 Conclusion 內文，其 topic 含關鍵字，執行 speclink discuss search 該關鍵字 --json
- **THEN** exit code 0；該記錄出現在 hits，matches 僅含 kind 為 topic 的項目

#### Scenario: remote 模式輸出同形

- **WHEN** workspace 綁定 server 後執行 speclink discuss search drawer --json，與本機對同一組記錄執行同指令
- **THEN** 兩者 hits 的順序、每筆的 slug 與 matches 陣列相同；差異僅限 path 缺席與 promotedTo、concluded 增欄（與 discuss list 的既定分歧一致）

#### Scenario: 既有 list 與 show 輸出不變

- **WHEN** 於本變更前後對同一 workspace 執行 speclink discuss list、speclink discuss list --archived 與 speclink discuss show 某 slug（人眼與 --json）
- **THEN** stdout、stderr 與 exit code 逐位元一致


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: conclude 以 --hold 保留討論在途

speclink discuss conclude SHALL 接受布林旗標 --hold，表示「本討論還欠至少一個尚未建立的變更」。帶 --hold 時 SHALL 於同一次寫入將結論內文與 frontmatter 的 `hold: true` 行一併落盤（hold 行為 frontmatter 的獨立一行；記錄已有該行時 SHALL NOT 重複），status 的轉換規則（open 轉 concluded、promoted 保持）與待重新反映蓋章 SHALL 與不帶旗標時相同。不帶 --hold 的 conclude SHALL 移除記錄既有的任何 `hold:` 行（含手改的 `hold: false` 等變體）；帶 --hold 而記錄已有 `hold:` 行時 SHALL 原位改寫為 `hold: true`、不留重複鍵。記錄無 frontmatter 而帶 --hold 時 SHALL 以非零 exit code 拒絕、stderr 說明原因、記錄逐位元不變（不帶 --hold 時沿既有路徑照常結論）。帶 --hold 的 conclude SHALL NOT 觸發閉環封存。人眼輸出 SHALL 於既有各行之後多一行告知記錄保留在途（--no-color 下無 ANSI 色彩）；帶 --json 時 payload SHALL 增 held 欄位（camelCase 布林），且僅於本次寫入後記錄帶 hold 時出現；不帶 --hold 且記錄無 hold 行時，人眼與 --json 輸出 SHALL 與本變更前逐位元一致。轉出動詞（speclink discuss promote、speclink new change --from-discussion、speclink discuss seal）SHALL 各接受布林旗標 --last，表示「本次轉出的是結論規劃的最後一刀」；new change 的 --last SHALL 與 --from-discussion 綁定，缺 --from-discussion 時 SHALL 以 exit code 2 拒絕、stderr 說明相依、不建立任何檔案。不帶 --last 的轉出累加 promoted_to 時 SHALL NOT 改動 `hold:` 行——旗標逐字保留，不論累加的是新變更名或已在清單的名字。帶 --last 的轉出 SHALL 於累加 promoted_to 的同一次寫入移除記錄的 `hold:` 行；名字已在清單（重複轉出、re-ingest 的 seal）時 SHALL 同樣移除；記錄無 hold 行時 SHALL 為無害的無操作、記錄逐位元不變。hold SHALL 只由不帶 --hold 的 conclude、speclink discuss archive，或帶 --last 的轉出解除。轉出動詞帶或不帶 --last 的人眼與 --json 輸出 SHALL 與本變更前逐位元一致（轉出不報告 hold）。speclink discuss link SHALL 維持討論記錄逐位元不變、SHALL NOT 接受 --last 以外的旗標變動。speclink discuss archive SHALL 無視 hold 照常封存。帶 hold 而未以 --last 轉出的討論在其所有轉出變更封存後 SHALL 維持在途（隨行封存三條件之「無 hold」不成立），封存輸出的隨行封存清單 SHALL NOT 列它；以 --last 轉出過的討論 SHALL 在其最後一個轉出變更封存時（不論封存順序）由既有隨行封存機制移入 speclink/discussions/archive/，封存輸出列它。remote 模式下 --hold、--last 與轉出保留或解除旗標的可觀察行為 SHALL 與本機一致。

#### Scenario: 帶 --hold 的 conclude 寫入旗標且不閉環

- **WHEN** 對 promoted_to 含一個已封存變更名、無在途變更引用的討論執行 speclink discuss conclude --hold 並自 stdin 給定結論
- **THEN** exit code 0；結論寫入且 frontmatter 含 `hold: true` 行、status 保持 promoted；記錄維持於 speclink/discussions/；stdout 於既有各行後多一行告知保留在途；帶 --json 時 payload 含 held: true 且無 autoArchived 鍵

#### Scenario: 不帶 --hold 的 conclude 輸出不變並清除旗標

- **WHEN** 對一份 frontmatter 帶 `hold: true` 的討論執行不帶 --hold 的 speclink discuss conclude；再對一份無 hold 行的 open 討論執行同指令
- **THEN** 前者 exit code 0、hold 行消失、結論改寫；後者人眼與 --json 輸出與本變更前逐位元一致（無 held 鍵）

#### Scenario: 轉出保留旗標

- **WHEN** 對 frontmatter 帶 `hold: true` 的討論執行不帶 --last 的 speclink discuss promote；對第二份帶 hold 的討論執行不帶 --last 的 speclink new change --from-discussion；對第三份帶 hold 的討論先 link 至既有變更再執行不帶 --last 的 speclink discuss seal
- **THEN** 三份記錄的 promoted_to 皆累加對應變更名、status 為 promoted，且 `hold: true` 行逐字保留；三個動詞的人眼與 --json 輸出與本變更前逐位元一致；link 當下記錄逐位元不變

#### Scenario: 帶 --last 的轉出解除旗標

- **WHEN** 對 frontmatter 帶 `hold: true` 的討論執行 speclink discuss promote --last；對第二份帶 hold 的討論執行 speclink new change --from-discussion --last；對第三份帶 hold 的討論先 link 至既有變更再執行 speclink discuss seal --last；再對一份無 hold 行的討論執行 speclink discuss promote --last
- **THEN** 前三份記錄的 promoted_to 皆累加對應變更名、status 為 promoted，且 `hold:` 行消失、其餘位元組不變；第四份記錄除 promoted_to 累加外逐位元不變；四次動詞的人眼與 --json 輸出與不帶 --last 時逐位元一致

##### Example: 分期三刀的生命週期

- **GIVEN** 討論 alpha 尚未轉出任何變更，結論以 --hold 寫入
- **WHEN** 對 alpha 執行 speclink discuss promote --name cut-a；封存 cut-a；再 promote --name cut-b；封存 cut-b；再 promote --name cut-c --last；封存 cut-c
- **THEN** 三次 promote 後 alpha 的 promoted_to 依序累加 cut-a、cut-b、cut-c；前兩次 promote 後 `hold: true` 行保留，第三次後消失；封存 cut-a 與 cut-b 後 alpha 皆留在 speclink/discussions/ 且封存輸出不列它；封存 cut-c 後 alpha 移入 speclink/discussions/archive/ 且封存輸出列它；全程未執行 speclink discuss archive

#### Scenario: 已在清單的名字帶 --last 仍解除旗標

- **WHEN** 對 promoted_to 已含 cut-c、frontmatter 帶 `hold: true`、cut-c 仍在途的討論執行 speclink discuss seal <slug> cut-c --last
- **THEN** exit code 0；promoted_to 不變、`hold:` 行消失；人眼與 --json 輸出與不帶 --last 的 seal 逐位元一致；其後封存 cut-c 時記錄隨行封存

#### Scenario: new change 的 --last 缺 --from-discussion 被拒

- **WHEN** 執行 speclink new change beta --last 而不帶 --from-discussion
- **THEN** exit code 2；stderr 說明 --last 需要 --from-discussion；speclink/changes/beta 不存在、任何討論記錄逐位元不變

#### Scenario: 無 frontmatter 的記錄拒絕 --hold

- **WHEN** 對一份沒有 frontmatter 的討論記錄執行 speclink discuss conclude --hold；再對同一記錄執行不帶 --hold 的 speclink discuss conclude
- **THEN** 前者以非零 exit code 結束、stderr 說明原因、記錄逐位元不變；後者 exit code 0、結論寫入（沿 pre-scaffold 既有路徑）

#### Scenario: 手動封存無視旗標

- **WHEN** 對 frontmatter 帶 `hold: true` 的討論執行 speclink discuss archive
- **THEN** exit code 0；記錄移入 speclink/discussions/archive/，人眼與 --json 輸出與既有 archive 動詞相同


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 討論以 restore 動詞搬回進行中

speclink discuss restore SHALL 接受一個位置參數（討論 slug），把該 slug 已封存的討論記錄搬回進行中：記錄離開封存、成為以 slug 命名的進行中記錄，內容 SHALL 逐字元不變（frontmatter、Context、Rounds、Conclusion 都不改寫）。同一個 slug 有多份封存的記錄時 SHALL 搬回最新的一份——封存名稱的日期最新者；同一天重複封存（名稱帶 -N 序號）時取序號最大者，也就是 discuss show 在沒有進行中記錄時讀到的那一份——其餘 SHALL 留在封存裡。搬回之後，discuss show、add-round、conclude、promote、link、seal 等動詞 SHALL 把它當成進行中的記錄處理，discuss list SHALL 列出它，discuss list --archived SHALL 不再列出被搬回的那一份。

拒絕條件：slug 不是單一名稱（空字串、. 與 ..，或含路徑分隔字元）時 SHALL 在任何讀寫之前拒絕；該 slug 已有進行中的記錄時 SHALL 拒絕且零寫入，訊息 SHALL 指出進行中的記錄已存在；該 slug 沒有任何封存的記錄時 SHALL 以 not-found 拒絕。搬回 SHALL 是一次原子的寫入：不是「進行中有、封存沒有」，就是什麼都沒變；SHALL NOT 留下兩邊都有或兩邊都沒有的狀態。成功時 SHALL 發布事件 `discussion-restored`，歸到該討論。

動詞 SHALL 於本機、remote 與宿主套件三種執行方式同語意：本機專案把檔案自 speclink/discussions/archive/ 搬回 speclink/discussions/ 並拿掉檔名的日期前綴；remote 模式經契約端點；宿主套件經引擎命令（穩定名稱 `discuss-restore`），執行前 SHALL 先問執行前掛鉤。

輸出：成功時 stdout SHALL 是兩行——`✓ Restored discussion: <slug>` 與 `  From: <封存時的名稱>`；exit code 0；`--no-color` 下文字相同、不含色碼。`--json` SHALL 輸出一個物件：`slug`（字串）與 `restoredFrom`（字串，封存時的名稱，不含資料夾）。失敗時訊息走 stderr、exit code 非零。人眼輸出在三種執行方式 SHALL 逐位元一致，且 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。remote 路徑撞上 revision 衝突、離線或認證失效時 SHALL 與其他討論寫入動詞相同地失敗。

討論已封存時拒絕的四個動詞（add-round 等續寫動詞、promote、link、seal）的訊息 SHALL 改為指向本動詞：訊息 SHALL 含 `speclink discuss restore <slug>`，SHALL NOT 再指示使用者搬動 discussions/archive/ 底下的檔案。這是刻意變更的輸出：變更前訊息的後半句是「move it out of discussions/archive/ to …」，變更後是「run `speclink discuss restore <slug>` to …」；exit code 與拒絕的條件 SHALL 不變。

#### Scenario: 搬回被隨行封存的討論

- **WHEN** 討論 demo-topic 已被封存為 `2026-11-10-demo-topic.md`，沒有同 slug 的進行中記錄，執行 `speclink discuss restore demo-topic`
- **THEN** exit code 0，stdout 是 `✓ Restored discussion: demo-topic` 與 `  From: 2026-11-10-demo-topic.md` 兩行；`speclink discuss show demo-topic` 的內容與封存時逐字元相同；`speclink discuss list` 列出它，`speclink discuss list --archived` 不再列出它；之後 `speclink discuss add-round demo-topic` 成功

#### Scenario: 多份封存時搬回最新的一份

- **WHEN** 同一個 slug demo-topic 有兩份封存：`2026-09-01-demo-topic.md` 與 `2026-11-10-demo-topic.md`，執行 `speclink discuss restore demo-topic --json`
- **THEN** stdout 是 `{"slug":"demo-topic","restoredFrom":"2026-11-10-demo-topic.md"}`（鍵的順序不拘）；`2026-09-01-demo-topic.md` 仍在封存裡

#### Scenario: 已有進行中的記錄時拒絕

- **WHEN** demo-topic 有一份封存的記錄，同時有一份進行中的同 slug 記錄，執行 `speclink discuss restore demo-topic`
- **THEN** 指令以非零 exit code 結束，stderr 指出進行中的記錄已存在；兩份記錄都逐位元不變

#### Scenario: 沒有封存的記錄

- **WHEN** 對一個沒有任何封存記錄的 slug 執行 `speclink discuss restore ghost`
- **THEN** 指令以非零 exit code 結束，stderr 指出找不到 ghost 的封存記錄，零寫入

#### Scenario: remote 模式與宿主套件同語意

- **WHEN** Server 上有一份封存的討論 demo-topic，分別以連到該 Server 的 CLI 執行 `speclink discuss restore demo-topic`，以及在另一個內容相同的範圍經宿主套件執行同一個動詞
- **THEN** 兩者的 stdout 逐位元相同；兩邊的討論都回到進行中的清單；各有一筆 discussion-restored 事件

#### Scenario: 已封存的拒絕訊息指向 restore

- **WHEN** 討論 demo-topic 已封存，執行 `speclink discuss promote demo-topic`
- **THEN** 指令以非零 exit code 結束，stderr 含 `speclink discuss restore demo-topic`，不含 `move it out of`

<!-- @trace
source: language-replace-and-discuss-restore
updated: 2026-11-18T23:16:44+08:00
-->

---
### Requirement: 討論的 JSON 輸出帶出轉出的變更

`speclink discuss list --json` 的每一項、`speclink discuss show <slug> --json` 的 `info` 與 `speclink discuss search --json` 的每一筆命中 SHALL 增列 `promotedTo`：字串陣列，這份討論轉出或併入的變更名稱，順序 SHALL 與討論記錄 frontmatter 的 `promoted_to` 累加順序相同。清單是空的時候 SHALL 不輸出這個鍵。輸出的鍵照字母順序排列，所以 `promotedTo` SHALL 排在 `path` 與 `rounds` 之間；既有鍵的名稱、相對順序與值 SHALL 不變。`discuss list --archived --json` 的項目 SHALL 適用同一條規則。搜尋的命中項是清單的項目加上 `matches`，所以在途與已封存討論的命中項 SHALL 帶出與清單相同的 `promotedTo`。

這是刻意的輸出變更：在這條需求之前，這三個動詞的 `--json` 輸出沒有 `promotedTo`。沒有轉出也沒有併入任何變更的討論，輸出 SHALL 維持既有的位元級輸出。三個動詞的人眼輸出 SHALL 維持既有的位元級輸出，`--no-color` 的行為不變。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這條需求 SHALL NOT 改變任何寫入：討論記錄與變更的 metadata SHALL 不變。成功時 exit code SHALL 是 0，輸出走 stdout；找不到討論時 `discuss show` SHALL 與既有行為相同地失敗（非零 exit code、訊息走 stderr）。

三種執行方式對相同的資料 SHALL 輸出相同的 `promotedTo`：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以討論資訊回應與搜尋回應既有的 `promotedTo` 組出這個鍵，SHALL NOT 另外發請求。連到不送這個欄位的舊版 Server 時，這個鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與這條需求之前相同地失敗。這三個動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 已轉出的討論帶出變更名稱

- **WHEN** 討論 two 先轉出變更 add-two、再併入變更 add-three，執行 `speclink discuss list --json`
- **THEN** exit code 是 0；two 這一項含 `"promotedTo": ["add-two", "add-three"]`，位置在 `path` 與 `rounds` 之間

#### Scenario: discuss show 的 info 帶出同一份清單

- **WHEN** 對同一份討論執行 `speclink discuss show two --json`
- **THEN** 輸出的 `info` 含 `"promotedTo": ["add-two", "add-three"]`，`content` 與這條需求之前相同

#### Scenario: 搜尋的命中項帶出同一份清單

- **WHEN** 討論 two 已轉出 add-two、再併入 add-three，討論 idea 沒有轉出也沒有併入任何變更，執行 `speclink discuss search two idea --json`
- **THEN** two 的命中項含 `"promotedTo": ["add-two", "add-three"]`；idea 的命中項沒有 `promotedTo` 鍵，與這條需求之前逐位元相同；兩筆命中的 `matches` 不變

#### Scenario: 沒有轉出的討論輸出不變

- **WHEN** 討論 idea 沒有轉出也沒有併入任何變更，執行 `speclink discuss list --json` 與 `speclink discuss show idea --json`
- **THEN** idea 的輸出沒有 `promotedTo` 鍵，與這條需求之前逐位元相同

#### Scenario: 已封存的討論也帶出

- **WHEN** 討論 old 轉出變更 first-cut 後已封存，執行 `speclink discuss list --archived --json`
- **THEN** old 這一項含 `"promotedTo": ["first-cut"]`

#### Scenario: 人眼輸出不變

- **WHEN** 對含已轉出討論的專案執行 `speclink discuss list`、`speclink discuss show two` 與 `speclink discuss search two`
- **THEN** 三個輸出與這條需求之前逐位元相同

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的討論 two（已轉出 add-two），分別執行 `speclink discuss list --json`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果裡 two 的 `promotedTo` 都是 `["add-two"]`

#### Scenario: 連到舊版 Server 時不失敗

- **WHEN** CLI 連到一台討論資訊回應沒有 `promotedTo` 的 Server，執行 `speclink discuss list --json`
- **THEN** 指令成功，每一項都沒有 `promotedTo`

#### Scenario: 找不到討論

- **WHEN** 沒有 slug 為 ghost 的討論，執行 `speclink discuss show ghost --json`
- **THEN** exit code 非零，stderr 是既有的找不到訊息，stdout 沒有輸出

<!-- @trace
source: archived-list-and-detail-reads
updated: 2026-11-23T13:33:38+08:00
-->

---
### Requirement: 討論記錄記下建立者的識別

執行環境帶有呼叫者的識別（宿主套件的身分識別）時，`speclink discuss new` SHALL 在討論記錄的 frontmatter 寫入 `created_by_id`，值為那個識別，寫出時 SHALL 經 YAML 純量跳脫；讀回的值 SHALL 與寫入的識別逐字相同，YAML 會讀成別種值的字（例如 `null`、`true`、`123`）也一樣。frontmatter 的 `created_by_id:` 沒有值時 SHALL 讀作沒有記錄，SHALL NOT 輸出空字串。執行環境沒有識別時（本機 CLI 以 git 身分執行）SHALL NOT 寫入這個鍵。`created_by` 既有的寫入 SHALL 不變。`discuss list` 與 `discuss show` 的 `--json` 輸出 SHALL 以 camelCase `createdById` 帶出這個值，沒有記錄時省略；`discuss search --json` 的命中項是清單的項目加上 `matches`，所以每一筆命中 SHALL 帶出與清單相同的 `createdById`。既有沒有 `created_by_id` 的討論記錄 SHALL 照常運作；系統 SHALL NOT 事後補上。封存與還原討論 SHALL NOT 改動這個鍵。

#### Scenario: 經宿主套件建立的討論記下識別

- **WHEN** 宿主以識別為 `u_1`、顯示名稱為 `Ann` 的呼叫者執行 `discuss new "登入流程" --slug auth-flow`，再執行 `discuss show auth-flow --json`
- **THEN** 討論記錄的 frontmatter 含 `created_by: Ann` 與 `created_by_id: u_1`；`info` 的 `createdBy` 是 `Ann`、`createdById` 是 `u_1`

#### Scenario: 識別讀回原值、空值讀作沒有

- **WHEN** 宿主以識別為 `true` 的呼叫者執行 `discuss new "旗標" --slug flag-talk`；另有一份手寫的討論 hand-talk，frontmatter 有一行 `created_by_id:` 但沒有值；執行 `discuss list --json`
- **THEN** flag-talk 的 frontmatter 含 `created_by_id: "true"`，清單裡這一筆的 `createdById` 是字串 `"true"`；hand-talk 這一筆沒有 `createdById` 這個鍵

#### Scenario: 本機 CLI 建立的討論沒有識別

- **WHEN** 在設有 git 身分的本機專案執行 `speclink discuss new "登入流程" --slug auth-flow`，再執行 `speclink discuss list --json`
- **THEN** 兩個指令的 exit code 都是 0；frontmatter 不含 `created_by_id`，清單裡這一筆沒有 `createdById` 這個鍵

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 討論的清單與單項輸出最後修改時間

`speclink discuss list --json`（含 `--archived`）的每一筆與 `speclink discuss show <slug> --json` 的 `info` SHALL 輸出 `modifiedAt`：這份討論記錄最後一次被修改的時間，RFC 3339 的 UTC 時間、整秒，格式 SHALL 與 `speclink list --json` 的變更 `modifiedAt` 相同。值 SHALL 取自儲存回報的修改時間：本機專案為記錄檔案的修改時間，經儲存接口時為該鍵的修改時間。儲存答不出來時 SHALL 不輸出這個鍵，SHALL NOT 輸出 0、空字串或 null，指令 SHALL NOT 失敗。搜尋的命中項是清單的項目加上 `matches`，所以 `speclink discuss search --json` 的每一筆命中 SHALL 帶出與清單相同的 `modifiedAt`。`created` 既有的輸出 SHALL 不變。人眼輸出 SHALL 不變。連到遠端的 CLI SHALL 以討論清單回應與單一討論回應帶出這個值，SHALL NOT 對每一筆另外發一次請求；連到不提供這個欄位的舊版 Server 時鍵 SHALL 不出現。

#### Scenario: 加了一輪之後修改時間更新

- **WHEN** 討論 auth-flow 建立於較早的日期，今天執行 `speclink discuss add-round auth-flow --stdin` 加了一輪，再執行 `speclink discuss list --json`
- **THEN** exit code 為 0；auth-flow 這一筆的 `modifiedAt` 是符合 RFC 3339、以 `Z` 結尾、整秒的時間，日期是今天；`created` 仍是建立的日期

#### Scenario: 單項與已封存的清單同樣帶出

- **WHEN** 執行 `speclink discuss show auth-flow --json`，之後封存該討論並執行 `speclink discuss list --archived --json`
- **THEN** `info` 有 `modifiedAt`；已封存清單裡這一筆也有 `modifiedAt`

#### Scenario: 搜尋的命中項同樣帶出

- **WHEN** 討論 auth-flow 的 topic 含「登入」、frontmatter 有 `created_by_id: u_1`，執行 `speclink discuss search 登入 --json`
- **THEN** exit code 為 0；auth-flow 這一筆命中有 `modifiedAt` 與 `"createdById": "u_1"`，值與 `discuss list --json` 的同一筆相同

#### Scenario: 儲存答不出來時省略

- **WHEN** 儲存對討論 auth-flow 的修改時間回報「不知道」，執行 `discuss list --json`
- **THEN** exit code 為 0；auth-flow 這一筆沒有 `modifiedAt` 這個鍵，其他鍵照常輸出

<!-- @trace
source: change-and-discussion-list-fields
updated: 2026-11-26T12:03:40+08:00
-->

---
### Requirement: 以 set-cut 動詞改寫結論一刀的變更名稱

speclink discuss set-cut SHALL 接受三組位置參數：討論 slug、刀編號 `<cut>`、一個以上的變更名稱 `<change>...`，把該討論結論裡指定那一刀粗體內的變更名稱換成給定的完整名單。動詞 SHALL NOT 讀取 stdin。刀的解析 SHALL 沿用 change-plan「plan 列出討論結論中尚未轉出的刀」的規則（Decision 欄位內行首為 `- ` 的頂層列點、粗體開頭的刀編號）。`<cut>` 與結論裡某一刀的編號在去掉全部空白、英文字母轉成小寫之後相同時，SHALL 視為指定那一刀（`"cut 3"`、`"Cut 3"` 與 `cut3` 指同一刀）。名單內重複的名稱 SHALL 只保留第一次出現的那一個。

改寫 SHALL 只動那一刀列點首行的粗體：粗體內每一個不含空白的反引號片段（該刀原有的變更名稱）SHALL 被移除；新名單 SHALL 依給定的順序，各以一對反引號包住、彼此以一個空白分隔，接在粗體內剩餘文字的尾端，與剩餘文字之間隔一個空白。粗體內其餘文字（刀編號、範圍句、含空白的反引號片段）的內容與順序 SHALL 不變，只有一個例外：兩個被移除的片段之間的文字不含任何文字或數字字元（只有標點、符號與空白，例如 `、`）時，這段文字 SHALL 一併移除；但移除它會讓該刀的 `cut`、`title` 或 `note` 與執行前不同時，這段文字 SHALL 保留。該行粗體之外的文字（列點記號、粗體之後的說明）SHALL 逐位元不變。名稱原本寫在粗體之後、粗體內沒有名稱的刀 SHALL 同樣適用：執行後名稱在粗體內。執行後，該刀在討論詳情回應的 `cut`、`title`、`note` SHALL 與執行前相同，`changes` SHALL 是新名單，`changesInBold` SHALL 為 true。

記錄的其餘部分 SHALL 逐位元不變：frontmatter（含 `status`、`hold`、`promoted_to`）、Context、Rounds，以及 Conclusion 內其他每一行。動詞 SHALL NOT 寫入任何變更的 metadata，SHALL NOT 把任何變更標記為待重新反映（`restale_from` 不變）。動詞 SHALL NOT 要求名單內的名稱已在 `promoted_to`：名單內不在 `promoted_to` 的名稱，之後 SHALL 依既有規則被 `speclink plan` 與討論詳情列為尚未轉出。名單與粗體內現有的變更名稱（含順序）完全相同時，動詞 SHALL NOT 寫入記錄、SHALL NOT 發布事件，exit code SHALL 為 0。有寫入時 SHALL 發布事件 `discussion-cut-set`，歸到該討論。

拒絕條件（全部零寫入，訊息走 stderr，exit code 非零）：沒有給任何 `<change>` 時 SHALL 是用法錯誤；slug 不是單一名稱、或任何一個 `<change>` 不通過 speclink new change 的名稱檢查（kebab-case）時 SHALL 在任何讀寫之前拒絕；討論不存在時 SHALL 以 not-found 拒絕；討論已封存時 SHALL 拒絕，訊息 SHALL 含 `speclink discuss restore <slug>`；結論不存在、結論裡沒有刀、或沒有編號相符的刀時 SHALL 以 not-found 拒絕，訊息 SHALL 列出該結論裡現有的刀編號（沒有刀時 SHALL 指出結論裡沒有刀）；有兩把以上的刀編號相符時 SHALL 拒絕，訊息 SHALL 指出編號重複；那一刀的列點在結論原文裡出現不只一次（例如同一行另抄在 HTML 註解或圍欄裡）、該列點不是原文裡行首為 `- ` 的一行、或改寫後再解析不回同一把刀時 SHALL 拒絕，訊息 SHALL 指出那一行無法原地改寫。

輸出：有寫入時 stdout SHALL 是兩行——`✓ Set <cut> of discussion <slug>: <名單>` 與 `  Was: <原本的名單>`；名單以 `, ` 相接；`<cut>` 是結論裡那一刀編號的原文；粗體內原本沒有變更名稱時第二行 SHALL 是 `  Was: (none)`。沒有寫入時 stdout SHALL 只有一行 `✓ <cut> of discussion <slug> already lists: <名單>`。`--no-color` 下文字相同、不含色碼。`--json` SHALL 輸出一個物件：`slug`（字串）、`cut`（字串，刀編號的原文）、`changes`（字串陣列，新名單）、`previousChanges`（字串陣列，執行前粗體內的變更名稱，沒有時為空陣列）、`unpromoted`（字串陣列，`changes` 之中不在 `promoted_to` 的名稱，依 `changes` 的順序）、`changed`（布林，是否寫入）。人眼輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

動詞 SHALL 於本機、remote 與宿主套件三種執行方式同語意，人眼輸出 SHALL 逐位元一致：本機專案改寫 speclink/discussions/<slug>.md；remote 模式經契約端點；宿主套件經引擎命令（穩定名稱 `discuss-set-cut`），執行前 SHALL 先問執行前掛鉤。remote 路徑撞上 revision 衝突、離線或認證失效時 SHALL 與其他討論寫入動詞相同地失敗；連到不支援這個動詞的舊版 Server 時 SHALL 以非零 exit code 結束，stderr SHALL 指出這台 Server 不支援這個動詞。

#### Scenario: 拆開的一刀改成實際的名稱

- **WHEN** 討論 talk-a 的結論 Decision 含 ``- **cut 3 `name-a`**: 第三刀``，promoted_to 為 b, c, d，執行 `speclink discuss set-cut talk-a "cut 3" b c d`
- **THEN** exit code 0，stdout 是 `✓ Set cut 3 of discussion talk-a: b, c, d` 與 `  Was: name-a` 兩行；記錄裡那一行變成 ``- **cut 3 `b` `c` `d`**: 第三刀``，其餘每一行逐位元不變；之後 `speclink plan --json` 的 unpromotedCuts 沒有 talk-a 的 cut 3

#### Scenario: 先宣告名單再逐一建立

- **WHEN** 上例的 promoted_to 只有 b，執行 `speclink discuss set-cut talk-a "cut 3" b c d --json`
- **THEN** stdout 的物件是 `{"slug":"talk-a","cut":"cut 3","changes":["b","c","d"],"previousChanges":["name-a"],"unpromoted":["c","d"],"changed":true}`（鍵的順序不拘）；之後 `speclink plan --json` 的 unpromotedCuts 含 talk-a 的 cut 3，其 changes 為 ["b","c","d"]、unpromoted 為 ["c","d"]

#### Scenario: 進行中的變更不被標成待重新反映

- **WHEN** 討論 talk-a 的 promoted_to 含兩個進行中的變更 b 與 c，執行 `speclink discuss set-cut talk-a "cut 3" b c`
- **THEN** b 與 c 的 metadata 逐位元不變；`speclink show b --json` 與 `speclink show c --json` 的 restaleFrom 都是空的；記錄 frontmatter 的 status、hold、promoted_to 三行逐位元不變

#### Scenario: 名單相同時不寫入

- **WHEN** 那一刀的粗體已經是 ``**cut 3 `b` `c` `d`**``，執行 `speclink discuss set-cut talk-a "cut 3" b c d`
- **THEN** exit code 0，stdout 只有一行 `✓ cut 3 of discussion talk-a already lists: b, c, d`；記錄逐位元不變；沒有 discussion-cut-set 事件；帶 `--json` 時物件的 changed 為 false

#### Scenario: 找不到那一刀

- **WHEN** 討論 talk-a 的結論只有 cut 1 與 cut 2，執行 `speclink discuss set-cut talk-a "cut 9" add-x`
- **THEN** 指令以非零 exit code 結束，stderr 指出 talk-a 的結論沒有 cut 9，並列出 cut 1 與 cut 2；記錄逐位元不變

#### Scenario: 已封存的討論與不合格的名稱

- **WHEN** 對已封存的討論 old-talk 執行 `speclink discuss set-cut old-talk "cut 1" add-x`，以及對進行中的討論 talk-a 執行 `speclink discuss set-cut talk-a "cut 1" "Add X"`
- **THEN** 兩者都以非零 exit code 結束且零寫入；前者的 stderr 含 `speclink discuss restore old-talk`；後者的 stderr 指出變更名稱不合格

#### Scenario: remote 模式與宿主套件同語意

- **WHEN** Server 上的討論 talk-a 的結論含 ``- **cut 3 `name-a`**: 第三刀``，分別以連到該 Server 的 CLI 執行 `speclink discuss set-cut talk-a "cut 3" b c d`，以及在另一個內容相同的範圍經宿主套件執行同一個動詞
- **THEN** 兩者的 stdout 逐位元相同；兩邊的記錄都只有那一行改變；各有一筆 discussion-cut-set 事件；宿主套件的執行前掛鉤收到命令名稱 discuss-set-cut

##### Example: 粗體的改寫

| 執行前的列點首行 | 名單 | 執行後的列點首行 |
| ---------------- | ---- | ---------------- |
| ``**cut 3 `name-a`**: 第三刀`` | b c d | ``**cut 3 `b` `c` `d`**: 第三刀`` |
| ``**刀二 收尾 `add-z`**`` | add-y | ``**刀二 收尾 `add-y`**`` |
| ``**cut 2 外殼**（拆兩個 change：`x` 外殼、`y` 選單）`` | x y | ``**cut 2 外殼 `x` `y`**（拆兩個 change：`x` 外殼、`y` 選單）`` |
| ``**cut 1 `speclink plan` `add-w`**: 說明`` | add-v | ``**cut 1 `speclink plan` `add-v`**: 說明`` |
| ``**第 2 刀 `add-y` `add-y2`**`` | add-y | ``**第 2 刀 `add-y`**`` |
| ``**cut 2 `a`、`b`**: 說明`` | x y | ``**cut 2 `x` `y`**: 說明`` |
| ``**cut 2 `a`, `b`**: 說明`` | x y | ``**cut 2 , `x` `y`**: 說明`` |
| ``**cut 2 `a` 與 `b`**`` | x y | ``**cut 2 與 `x` `y`**`` |

<!-- @trace
source: discuss-set-cut
updated: 2026-11-28T20:54:08+08:00
-->