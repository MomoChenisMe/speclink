## Context

規格的撰寫說明（spec-driven 產出流程的 specs 指示）目前只規定格式：標題層級、SHALL／MUST、情境的 WHEN／THEN、Purpose 段、MODIFIED 的整條重寫與 BEFORE 註記。它沒有一句話講一條需求寫多大、怎麼排。結果是條文越寫越密（本 repo：68% 的需求含五個以上的規範關鍵字，7% 用清單，13% 帶修訂歷史）。

指示文字的唯一來源是 speclink-core 內建的正典 YAML（spec-driven 的 schema 定義）；speclink instructions specs 的輸出與 speclink schema fork 的輸出都從它來。規格範本是同一個資料夾裡的另一個資產檔。baseline 技能不經過 specs 指示（它沒有變更），寫法規則寫在技能原稿裡。

先例：tasks 指示在先前的變更加過「短標題的任務形狀」，做法是「加一段指引、不做成格式守門、fork 輸出仍與正典逐位元組相同、不改寫自訂 schema」。這次比照。

## Goals / Non-Goals

**Goals:**

- 新寫的與修改的需求照四條寫法寫，讓人第一句就讀到承諾、條件一行一個。
- 對所有專案生效，不需要任何設定。
- 既有的規格、進行中的變更、已 fork 的自訂產出流程都不受影響。

**Non-Goals:**

- 不回頭改寫既有的需求（925 條都不動）。
- 不把四條寫法做成 validate 或 analyze 的檢查；不新增任何警告。
- 不拿掉規格裡精確的名稱，不把規格改成白話：驗證、審查與任務都靠名稱對照。
- 不提供開關；不依 conversation 設定切換（那個設定只管對話）。
- 不改 propose 與 ingest 技能的內文；不改 no-spec-change（它沒有規格產出）。
- 不改 Desktop 的需求區塊怎麼顯示（那是 cut 5）。

## Decisions

### D1 寫法放在 specs 指示，不放在技能內文

四條寫法寫進正典 YAML 的 specs instruction，propose 與 ingest 寫規格差異時都會經 speclink instructions specs 拿到。

- 為什麼不寫在 propose、ingest 兩個技能裡：會有兩份文字要同步；內嵌宿主與自己組提示詞的工具只取指示、不取技能。
- 位置：接在「Format requirements」之後、「Purpose section」之前，自成一段，標題 Writing rules。格式規定先講、寫法後講。

### D2 指引不做成格式守門

不照寫法寫的規格，寫入、validate、analyze、封存的結果都不變。

- 理由：四條都是判斷題（什麼算「一件事」、多短算「短句」），機器檢查只會製造誤報，逼人把合理的長條文硬拆。品質關卡的審查可以依專案的審查規則去看它，但那不在這個變更裡。
- 這和 tasks 指示「短標題的任務形狀」的先例一致。

### D3 MODIFIED 只管這次動到的文字

修改既有需求時，只有這次新增或改動的文字要照寫法；不重排沒動的部分，不為了「一條只講一件事」去拆既有的需求。

- 理由：討論結論是「既有的需求不回頭改」。拆需求等於改名加新增，會讓一個小修改變成大差異，也會和其他進行中的變更撞同一條需求。
- 第四條（歷史不寫進需求）對 MODIFIED 的意思是：這次不再往條文裡加「本次修訂為刻意變更…」這類句子；條文裡既有的歷史句子不必清。

### D4 歷史的去處是設計文件與 BEFORE 註記

「以前是怎樣」留在既有的一行 BEFORE 註記（封存時會自動拿掉）；「為什麼改」寫在 design.md。兩者都已存在，不新增機制。

本 repo 的 rules.specs 有一條「動到既有輸出的規格須標明是維持既有位元級輸出，或屬刻意變更（並敘明變更前後的差異）」，後半句要求把前後差異寫在規格裡，和第四條衝突。同批把它改成：規格標明哪些輸出維持不變、哪些會變；變更前的樣子寫在 BEFORE 註記，原因寫在設計文件。寫入用 speclink workflow-config rules specs 的核准流程（先 --dry-run 看差異），其他八條規則逐字不變。

### D5 範本的佔位文字提示結構

規格範本裡需求內文的佔位文字從「requirement text」改成「一句短句講行為，然後條件一行一個」。範本是 AI 下筆時最後看到的東西，一句提示比一段說明更有效。範本的其他部分不動。

### D6 baseline 技能加前三條

baseline 技能寫的是第一批正式規格，沒有經過 specs 指示，所以在它既有的撰寫規則清單加上前三條，並寫明需求內文不寫修訂歷史（它只記錄現況，本來就沒有歷史）。

- 這一項超出討論結論字面列的範圍（結論只寫「規格的撰寫說明」）。加它的理由：結論同時寫了「對所有專案生效」，而新導入的專案第一批規格正是 baseline 寫的；不加的話，新專案一開始拿到的就是舊寫法的規格。
- 文字各自維護兩份（指示一份、baseline 一份）是已知的代價；兩份都由測試釘住四條（或三條）的存在。

## Implementation Contract

**行為**

- speclink instructions specs（spec-driven）：instruction 在 Format requirements 之後多一段 Writing rules，含四條寫法、適用範圍、精確的名稱照樣寫。template 的需求內文佔位文字是 `<!-- One short sentence that states the behavior. Then the conditions, one per line. -->`。
- speclink schema fork spec-driven：輸出含同一段，與正典逐位元組相同。
- speclink-baseline 技能檔：撰寫規則多三條與三句說明。
- validate、analyze、new artifact spec、archive：行為不變。

**指示段落的原稿（英文；apply 可以調整字句，四條與兩件事都要在；既有的格式規定照舊留著）**

> Writing rules — apply them to every requirement you add, and to the text you add or change in a MODIFIED requirement:
> - One requirement, one thing. A requirement states one behavior. When a second behavior needs its own "and also", write a second requirement.
> - Open with the behavior. The first sentence is short and says who does what. A reader who stops after it knows what the requirement promises.
> - Conditions as a list, comparisons as a table. Put three or more conditions, cases or exceptions in a bullet list, one per line. Put values that differ by case in a table. Do not chain them inside one sentence.
> - No history in the requirement. What the behavior was before, and why it changed, goes in design.md. In a MODIFIED requirement the one-line `<!-- BEFORE: … -->` note is the only mention of the old behavior.
>
> Keep the exact names: commands, flags, field names, file names and values stay as they are. The rules change the structure, not the precision.
> Leave a requirement you are not changing as it is, and do not split an existing requirement only to meet the first rule.

**本 repo 的規則（rules.specs 第九條的新文字）**

> 動到既有輸出的規格須標明哪些輸出維持既有位元級輸出、哪些是刻意變更；變更前的樣子寫在 BEFORE 註記，原因寫在設計文件

**驗收**

- crates/engine/speclink-core/src/workspace/schema.rs 的測試斷言 specs instruction 含四條寫法與兩句說明、既有的格式規定都還在、fork 輸出與正典相同。
- 規格範本的佔位文字有測試；baseline 的三條有 render_golden 的斷言。
- 一項 CLI 整合測試：不照寫法寫的規格差異，new artifact spec 與 validate 都通過，analyze 沒有新的訊息。
- cargo test -p speclink-core 中 schema、instructions、skill_authoring、render_golden 通過；node --test scripts/*.test.mjs scripts/*/*.test.mjs 通過。

**範圍**

- 範圍內：正典 YAML 的 specs instruction、規格範本、baseline 技能原稿、資產版本與 golden、本 repo 的 rules.specs 一條、流程說明文件。
- 範圍外：validate／analyze 的規則、既有規格的內容、其他技能、Desktop、no-spec-change。

## Risks / Trade-offs

- [回歸對照] instruction 的逐字對照、fork 輸出的對照、baseline 技能的 golden、assets.lock 都會變 → 資產版本進版，同批刻意更新；差異只能落在 specs 指示、規格範本與 baseline 技能。
- [與其他變更搶資產版號] cut 1 與 cut 3 也要進版，四者誰先合併誰先用掉版號 → apply 開工時以當時的版號為基準；若平行實作，合併時 assets.lock 需要重生一次。
- [AI 為了第一條把需求拆得太碎] → 指示寫明「一個行為一條」，不是「一個句子一條」；情境仍然掛在需求下面，拆太碎會讓每條都要補情境，這個成本本身會抑制過度拆分。
- [第四條讓審查的人看不到前後差異] → BEFORE 註記仍在規格差異裡，審查時看得到；封存後由 trace 與設計文件追。
- [遠端專案拿不到新寫法] 指示由伺服器計算 → 提案的三種形態已寫明要先升級伺服器。
- [已 fork 的自訂產出流程拿不到] → 刻意不改寫使用者的檔案；流程說明寫明要自己加。
- [跨平台] 只改資產文字；fork 輸出與正典的逐位元組比對在 Windows 的 CI 目標沿用既有的換行處理。

## Open Questions

沒有未決的問題。
