## Context

討論 non-engineer-stages 決定：AI 在對話裡的說法要能由專案設定決定，預設白話，全部技能生效，只管對話、不管文件。這是五個變更裡的第一個；Desktop 的選項（cut 2）與四個技能的對話範例（cut 3）建在它上面。

現況：

- 政策欄位有五個（locale、spec_locale、tdd、audit、worktree），正典在 speclink/config.yaml，有效值依「環境變數 ＞ 設定檔 ＞ 內建預設」解析。解析的唯一入口在 speclink-core；環境變數由宿主邊界（speclink-host）讀出後注入，引擎本身不讀程序環境。
- workflow-config show 只顯示正典值，不套用環境變數。解析後的有效值只出現在 instructions 的輸出，而 instructions 需要一個變更。discuss、config、baseline 這類還沒有變更的技能，目前拿不到任何有效值。
- 全部產品技能檔在內文前都有一段共用的對話語言段落，原稿只有一份（crates/engine/speclink-core/assets/skills/conversation-language.md），由技能渲染程式統一插入。
- 遠端模式下，CLI 讀流程設定的做法是：向伺服器取設定文件的原文，在用戶端用同一個引擎解析並呈現。

限制：設定只管對話；任何文件、記錄、工單的寫法不變。不新增引擎命令名稱與 HTTP 路由（討論結論：讀寫走既有的流程設定指令）。

## Goals / Non-Goals

**Goals:**

- 一個政策欄位決定對話用語，預設白話，三種形態（本機、遠端、內嵌宿主）都能讀寫。
- 每個技能在執行時都能用一個便宜的讀取拿到有效值，含個人的環境變數覆寫。
- 白話規則只有一份原稿，全部技能、全部 AI 工具生效。
- 既有五個政策欄位的行為與輸出不變。

**Non-Goals:**

- Desktop 專案設定頁的選項與截圖（cut 2）。這次 Desktop 只保證存檔時不洗掉這個欄位。
- 改 discuss、propose、ingest、archive 的對話範例與收尾摘要（cut 3）。
- speclink-config 技能的政策確認表不加這一列；伺服器後台的設定頁不加選項。兩者都能用 CLI 設定，之後有人需要再另開變更。
- instructions 的輸出不加這個欄位：技能統一從 workflow-config conversation 讀，不開第二個來源。
- 遠端專案的個人偏好（存在伺服器、每人一份）；各技能自己的開關。討論已決定延後。
- 不改任何文件、規格、記錄的寫法；不把既有技能內文裡的範例改成白話。
- 不在渲染技能檔時代入設定值（見 D6）。

## Decisions

### D1 鍵名用 conversation，值用 plain 與 technical

設定檔的鍵是 conversation，環境變數是 SPECLINK_CONVERSATION，--json 欄位是 conversation。

- 為什麼不叫 conversation_wording：workflow-config show 的人眼輸出用固定 13 格的標籤欄，20 個字的鍵會把每一行的對齊都改掉，等於打破既有每一行的位元級輸出。12 個字的 conversation 放得進去。
- 為什麼不叫 wording 或 tone：使用者明確要求設定只管對話、不管文件；鍵名要把「對話」說出來，wording 會被誤讀成文件的用詞，tone 會被誤讀成正式或口語。
- 值不用「工程／非工程」：設定管的是說法，不是在標示人（討論結論）。
- 替代方案「布林 plain: true」被否決：兩個值之外若之後要第三種說法，布林無法延伸，而且 false 的語意不直覺。

### D2 讀取寬鬆、寫入嚴格

- 讀取：設定檔的 conversation 是字串但不在合法值內時，解析當成未設定（有效值 plain），不讓任何讀取政策的指令失敗；show 原樣顯示檔案裡的字串。和 locale 的既有做法相同。理由：這個欄位只影響說法，一個打錯的值不該擋住整個工作流程；新舊版本混用時，舊版遇到新值也不會壞。
- 值不是字串（例如清單）時照型別不符處理，沿用既有的 fail-closed。
- 寫入：只收 plain、technical（大小寫敏感），空字串或缺鍵是未設定。值域檢查只管這次寫入會改動的值：
  - workflow-config set 對使用者打的值一律檢查。設定檔裡其他政策鍵的現值不檢查，原樣保留；值域外的現值不能經 set 再寫一次（設定檔已是 casual 時，set conversation casual 照樣被拒）。
  - 整組或整份的寫入（Desktop 的政策存檔與內容存檔、整份取代的命令、伺服器的流程設定寫入）沒有「目標鍵」，改成和現行內容比：某個政策鍵的值和現行內容逐字相同就不檢查，不同才檢查。沒有現行內容、或現行內容無法解析時，視為沒有現值，三個值全部檢查。
  - locale、spec_locale、conversation 三個字串鍵用同一條規則。值域檢查仍只有一個實作落點：speclink-core 的政策值域檢查函式，改成同時收現值與目標值；CLI、遠端的用戶端規劃、伺服器端寫入、Desktop 存檔都經過它。
  - 理由：這個欄位只影響說法，一個打錯的值不該擋住別的設定；新舊版本混用時，舊版遇到新值也不會被鎖住寫入；值域外的值仍然進不來，因為每一次改動都要過檢查。
  - 修訂記錄（2026-12-03，品質關卡第一輪之後）：原本的決定是整份檢查——設定檔被手改成 casual 之後，改別的鍵也被拒，要先執行 set conversation plain。這次 Desktop 沒有這個欄位的畫面，所以 Desktop 的使用者在自己的工具裡修不了，每一次存檔都失敗。locale 與 spec_locale 原本也是整份檢查；一起改的原因是三個鍵共用同一個檢查函式，只改一個鍵會留下兩套規則。
- 環境變數：去頭尾空白、不分大小寫比對 plain 與 technical；其他值當成沒設定，和布林環境變數的既有做法相同。
- serde：設定結構新增一個選填字串欄位，預設缺席。既有的設定檔照樣讀得進來；舊版程式讀到含 conversation 的檔案時當成未知的頂層鍵忽略（既有行為）。
- 文字手術寫入時，純量經 yaml_scalar 跳脫。未變動的值域外字串會原樣帶回（見上面的寫入規則），所以寫出的值不一定是合法值裡的單字：手改成帶冒號、井字號或引號的字串時，不跳脫就會寫出壞掉的 YAML。（修訂 2026-12-03：原本的理由是「值域只有兩個單字，但仍走同一條路」，品質關卡指出那是多餘的防護。寫入規則修訂之後它不再多餘，所以保留，並補一個需要引號的值的測試。）apply 期（任務 7.2）改用同一個檔案裡較嚴的 yaml_roundtrip_scalar：它先做 yaml_scalar 的跳脫，再替「不加引號會讀成別種型別」的字串（true、123、null）補引號。原因相同——未變動的字串原樣帶回，值可以是任何字；沒有這一步時，這種值會讓寫入後的複驗不相等而拒絕寫入。品質關卡第二輪、第三輪之後再補一步：yaml_roundtrip_scalar 寫出的值放在頂層鍵後面讀不回原值時，改用 util.rs 裡一律加引號的 yaml_quoted 寫出。這涵蓋含控制字元的字串（tab、多行區塊帶的換行；yaml_scalar 會把控制字元換成空白），以及含 U+2028、U+2029、U+FFFE、U+FFFF 的字串（YAML 當成換行或帶不了）。判準是讀回的結果，不另列字元清單。這樣「未變動的值原樣保留」對任何字串都成立。

### D3 有效值由既有的讀流程設定命令帶出

不新增引擎命令。既有的「讀流程設定」命令的結果多帶一個欄位：解析後的對話用語。命令執行時本來就拿得到注入的環境變數覆寫值，所以解析仍在 speclink-core 的唯一入口完成。

新的子指令 workflow-config conversation 在動詞層對應到同一個引擎命令，只在呈現層換一種輸出（只印有效值）。呈現層本來就同時收到「使用者下的動詞」與「命令的結果」，所以依動詞選輸出不需要新機制。

- 為什麼不新增引擎命令：宿主的權限對照表以命令名稱為鍵（commandNames）；新名稱會讓每個宿主都要更新對照表，HTTP 入口也要多一條路由。這個讀取和「讀流程設定」是同一份資料、同一種權限，沿用名稱最省。
- 為什麼不把有效值放進 show --json：show 的契約是「只顯示正典值」，Desktop 的設定頁與宿主都靠這一點編輯設定；混進有效值會讓它們把個人的環境變數寫回專案設定。而且 show 的輸出含整份 context 與 rules（本 repo 約 12KB），每個技能為了一個詞讀整份太浪費，也會把規則文字帶進不相關的對話。
- 為什麼不放進 instructions 的輸出：還沒有變更的技能（discuss、config、baseline、improve、manual、trace）不呼叫 instructions，會變成兩個來源。

### D4 遠端模式在用戶端套用環境變數

遠端模式下，workflow-config conversation 沿用 show 的既有路徑：向伺服器取設定文件原文，在用戶端解析，再套用執行 CLI 那台電腦的 SPECLINK_CONVERSATION。伺服器不需要任何新東西。

這和 instructions 的做法（有效值由伺服器計算）不同，是刻意的：對話用語的環境變數是「個人覆寫」，個人指的是跑 AI 工具的那台電腦，不是伺服器。兩條路徑共用 speclink-core 的同一個解析函式，沒有第二套實作；回歸對照沿用 crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs。

### D5 白話規則與對話語言段落同一份原稿

對話用語段落寫在既有的共用原稿裡，成為第二段（以 **Conversation wording**: 開頭）。技能渲染程式照舊把整份原稿插進每個技能檔，插入的邏輯不用改。

- 替代方案「另開一份原稿、渲染時插兩次」被否決：多一個插入點、多一組位置規則，卻沒有任何技能只需要其中一段。
- 兩段都受同一條強調字守門（上限 0）。

### D6 技能在執行時讀有效值，不在渲染時代入

段落的文字不隨設定改變；它叫 AI 在對使用者說第一句話之前執行一次 workflow-config conversation。

- 替代方案「渲染技能檔時把設定值寫進去」被否決：個人的環境變數在渲染時看不到；遠端專案渲染時不一定讀得到伺服器的設定；Desktop 或他人改了設定之後，技能檔要重新渲染才生效，忘了就靜靜地用錯的說法。
- 指令失敗時（設定檔壞掉、連線中斷、CLI 是沒有這個子指令的舊版）段落規定用 plain 並繼續：說法不該擋住流程，流程自己的指令會回報真正的錯誤。
- 使用者在對話裡說的（例如「講技術一點」）優先於讀到的值，只管當次對話。

### D7 新欄位排在政策欄位的最後

正典順序是 locale、spec_locale、tdd、audit、worktree、conversation。這個順序用在三處：set 新增缺鍵時的插入順序、show 人眼輸出的行順序、--json 的欄位位置（worktree 之後）。排在最後，既有五個鍵的插入位置與既有各行都不變。

### D8 Desktop 存檔時保留對話用語的值

Desktop 的產出政策存檔是「整組政策欄位一次寫」：畫面沒有的欄位會被當成未設定而移除。這次 Desktop 還沒有對話用語的選項，所以存檔時把設定檔現有的 conversation 值原樣帶回去，存檔前後那一行逐位元不變。邏輯與測試放在 speclink-desktop-core；Tauri 的 command 不變。cut 2 加上選項後，改成帶畫面的值。

修訂（2026-12-03，品質關卡第一輪之後）：

- 設定檔的值是值域外的字串（例如 casual）時也原樣帶回，存檔照常成功（D2 的寫入規則）。Desktop 不另寫繞過檢查的路，靠的是引擎的檢查函式不檢查未變動的值。
- 值直接從原檔的對應表讀，不經整份的型別解析：別的欄位型別寫錯（例如 tdd: yes）時改寫照樣會進行，這個值不能跟著掉。
- 值不是字串（例如 conversation: true）時存檔拒絕，錯誤點名檔案與 conversation，檔案不動。

## Implementation Contract

**行為**

- speclink workflow-config conversation：stdout 一行 plain 或 technical；--json 是 {"conversation": "<值>"}；exit code 0。設定檔無法解析時非零並指出檔案與原因。
- speclink workflow-config set conversation <值>：只收 plain、technical、空字串。plain 與 technical 寫成鍵行；空字串移除鍵行。非法值：非零、stderr 是 Value for 'conversation' must be one of plain, technical (got '<值>')，錯誤碼與 locale 的非法值相同（invalid_config）；帶 --dry-run 時同樣拒絕且不印 diff。只檢查使用者打的值：設定檔裡其他政策鍵的值域外現值（例如 locale: 繁體中文、conversation: casual）不擋這次寫入，值也不變；值域外的現值不能經 set 再寫一次。
- speclink workflow-config show：人眼輸出在 worktree 行之後多一行，標籤是 conversation，未設定時值是 unset (plain)；--json 在 worktree 之後多 conversation（字串或 null）。
- set 的說明：子指令說明是 Set a policy field: locale, spec_locale, tdd, audit, worktree, conversation；未知鍵的錯誤訊息列同樣六個鍵；VALUE 的說明含 tdd/audit/worktree take true or false、conversation takes plain or technical、an empty value unsets locale, spec_locale or conversation 三段文字。
- 流程設定寫入事件的 keys 在這個欄位有變動時含 conversation；宿主的 changedKeys 同理；不能改流程政策的身分改這個鍵時照既有規則被拒。
- 伺服器的流程設定寫入：提交內容的 locale、spec_locale、conversation 與 store 的現行內容不同、且不在合法值內時回 invalid_config，不落盤；與現行內容逐字相同的值不檢查；store 沒有現行文件或現行文件無法解析時三個值全部檢查。檢查仍在比對版本之前。整份取代的命令照同一條規則。
- init 的設定檔範本：註解示例區多 conversation 的示例（寫出 plain、technical 與預設），覆寫提示行多 SPECLINK_CONVERSATION。
- Desktop 存產出政策與存內容（本機與遠端）：設定檔的 conversation 值不變，值域外的字串也一樣，存檔成功；conversation 不是字串時存檔拒絕並點名檔案與 conversation。

**共用段落的原稿（英文，接在對話語言段落之後，中間空一行）**

> **Conversation wording**: before your first message to the user, run `speclink workflow-config conversation` once; it prints `plain` or `technical`. If the command fails, use `plain` and carry on. When the user tells you how they want you to speak (for example "be more technical"), that wins for this conversation and changes no setting. With `plain`, talk as one person to another: say what a thing does and what changes for the user, and leave out names from inside the program — function, type, hook and callback names, file paths, and markup or tag syntax. Keep a name when the user has to type it (a command), when it is on screen (a button, a menu), when the user said it first, or when it is a file the user has to open themselves; say in a few words what it is. With `technical`, use the program's names. This governs only what you say to the user. Documents, records, tickets and artifacts are written as their steps say, with the exact names. With `plain`, the names you leave out of what you say still go into them: wherever a step asks for evidence or a location, write the file path, the function name or the line, even when you told the user the same thing in plain words. `plain` never drops a question or a reported fact: it changes how you say it.

apply 可以調整字句，但七件事（規格「技能共用的對話語言段落」所列）都要在，且不得出現全大寫的強調字。

6.1 首輪實測（2026-12-03）：`plain` 時對話確實沒有程式內部的名稱，但討論記錄一個程式檔都沒寫（同一天 `technical` 那次寫了 4 個，舊記錄每份 2 到 16 個），只用「人眼清單的同一處呈現程式」帶過。原本「記錄照步驟寫、用精確的名稱」一句擋不住白話漏進記錄，所以第 7 件事補一句明講：對話省略的名稱照樣寫進記錄，步驟要求依據或位置之處寫出檔案路徑、函式名或行號（任務 4.4）。

**資料形狀**

- 設定結構：conversation 為選填字串。
- 環境變數覆寫值、解析後的政策、政策鍵的列舉、整組政策欄位的寫入目標狀態：各多一個 conversation。解析後的值是兩個值的列舉（plain／technical），序列化成小寫字串。
- 「讀流程設定」命令的結果多一個欄位：解析後的對話用語。遠端模式的用戶端自己組這個結果時，用同一個解析函式與本機的環境變數覆寫值。

**驗收**

- 規格三份差異的每個 scenario 都有對應的測試或 CLI 整合測試。修訂新增的三個 scenario（workflow-config「其他政策鍵的值域外現值不擋寫入」「值域外的現值不能經 set 再寫入」、server-policy-write「未變動的值域外值不擋寫入」）各有測試；原本釘住舊規則的 an_out_of_set_conversation_blocks_other_writes_until_it_is_set 改寫成新規則的測試。
- cargo test -p speclink-core、-p speclink-verbs、-p speclink-cli、-p speclink-host、-p speclink-server、-p speclink-desktop-core 中受影響的測試通過；golden 與 assets.lock 在同批刻意更新。
- commandNames 的數量不變；remote_verb_parity 通過。
- node --test scripts/*.test.mjs scripts/*/*.test.mjs 通過（詞彙守門、中英對照、連結檢查）。

**範圍**

- 範圍內：speclink-core（欄位、解析、值域、寫入、範本、共用原稿、資產版本）、speclink-verbs（子指令、說明、呈現）、speclink-cli（遠端臂）、speclink-host（伺服器寫入的值域檢查沿用同一函式）、speclink-desktop-core（存檔保留）、文件與詞彙表。修訂加入：政策值域檢查函式的介面（收現值與目標值）與它的呼叫點；locale 與 spec_locale 在值未變動時的檢查跟著改。
- 範圍外：Desktop 畫面、伺服器後台畫面、speclink-config 技能、instructions 的輸出、任何技能內文的範例、任何文件的寫法。修訂不動的部分：set 對使用者打的值的檢查、讀取的寬鬆規則、錯誤訊息的字面；不新增修復非法值的指令或畫面。

## Risks / Trade-offs

- [回歸對照大量變動] 全部產品技能檔多一段，golden 與 assets.lock 全面更新；show 的人眼與 --json 對照、set 的說明對照也要更新 → 技能資產版本進版；先 cargo build -p speclink-cli 再重生本 repo 的技能檔；golden 的差異只能是「多一段」與本設計列出的行，其他差異視為錯誤。
- [預設行為改變] 沒設定的專案更新技能後對話變白話，習慣原本講法的使用者會覺得突然 → 提案標為 BREAKING（刻意），設定說明與更新日誌寫明一行指令改回 technical。
- [AI 沒有執行讀取指令] 段落要求先讀再說話，AI 可能略過 → 略過的結果是 plain，也就是預設值；只有設成 technical 的專案會受影響，而且使用者在對話裡說一句就能改正。
- [每個技能多一次指令] 輸出只有一行，成本可忽略；遠端模式多一次讀設定的連線 → 接受；離線時段落規定用 plain 繼續。
- [遠端的有效值在用戶端算，和 instructions 不同] 兩條路徑的環境變數來源不同，容易混淆 → D4 寫明理由；設定說明的環境變數表註明這一點。
- [舊版 CLI 配新技能檔] 舊版沒有這個子指令，指令失敗 → 段落規定失敗用 plain。
- [跨平台] 環境變數名稱在 Windows 不分大小寫、值的比對本來就不分大小寫；輸出只有 ASCII 一行，沒有路徑與換行差異的問題。Windows 的 CI 目標照跑 CLI 整合測試。
- [未變動的非法值留在檔案裡] 修訂之後沒有任何寫入會主動指出它 → show 原樣顯示那個字串，有效值照預設；使用者改那個鍵時才檢查。接受：它只影響說法，而且原本就讀成未設定。
- [伺服器的檢查多讀一次現行內容] 檢查要拿 store 的現行設定來比 → 一次讀取；讀到的內容比用戶端的版本新時，後面的版本比對照樣拒絕，不會寫進錯的內容。
- [locale 的行為跟著改] 修訂讓 locale、spec_locale 的值域外現值不再擋住別的寫入，這是既有欄位的行為變動 → 提案的相容性影響寫明；對使用者打的值、對有變動的值的檢查不變，既有的 locale 情境不受影響。
- [Desktop 存檔洗掉欄位] 整組寫入若漏帶新欄位，會在使用者按儲存時靜靜移除 conversation → D8 與一項專門的測試守住。

**sharp-edges 稽核結論（apply 期）**

- 非法值：設定檔裡值域外的字串讀成未設定（plain），不報錯；值不是字串（清單、布林、數字、對應表）時讀取失敗並點名 conversation。寫入一律嚴格：set（含 --dry-run）與 Server 的整份寫入都以 invalid_config 拒絕，Server 在比對版本之前先檢查值。測試：conversation_outside_the_set_reads_as_unset、conversation_that_is_not_a_string_is_a_config_error、conversation_values_follow_the_spec_table、set_conversation_refuses_an_invalid_value_even_on_a_dry_run、invalid_conversation_value_is_rejected_without_writes。
- 寬讀嚴寫的副作用（已知，和 locale 相同）：設定檔被手改成 casual 之後，改別的鍵的 set 會被拒，錯誤點名 conversation；執行一次 set conversation plain（或空值）就修好。測試：an_out_of_set_conversation_blocks_other_writes_until_it_is_set。（2026-12-03 修訂：這一條是修訂前的結論。修訂之後改別的鍵的寫入照常成功、casual 的值不動，三個字串鍵相同；見 D2 的修訂記錄，測試由任務 7.1 到 7.5 補上並在 7.6 寫回這裡。）
- 值域檢查只管有變動的值（2026-12-03 修訂後的結論，取代上一條）：設定檔或 store 的文件裡既有的值域外字串不擋別的鍵的寫入，值不動，locale、spec_locale、conversation 相同；打的值、有變動的值照樣檢查，訊息字面不變；沒有現行文件或現行文件無法解析時全部檢查；帶冒號、井字號的字串與 true、123、null 這類字串寫出後讀得回來。測試：validate_policy_values_checks_only_the_values_that_differ_from_the_current_ones、workflow_update_keeps_an_unchanged_out_of_set_value_and_checks_a_changed_one、workflow_update_writes_an_unchanged_value_that_needs_quotes_so_that_it_reads_back、set_checks_only_the_typed_value、replace_checks_only_the_values_that_differ_from_the_current_document、replace_checks_every_value_when_there_is_no_current_document_to_compare（引擎）；an_out_of_set_value_of_another_key_does_not_block_a_write、an_out_of_set_value_cannot_be_written_again_through_set、remote_set_keeps_an_out_of_set_value_of_another_key（CLI，取代 an_out_of_set_conversation_blocks_other_writes_until_it_is_set）；an_unchanged_out_of_set_value_does_not_block_a_write（Server）；text_rewrite_keeps_an_out_of_set_conversation、content_text_rewrite_keeps_an_out_of_set_conversation、write_workflow_fields_keeps_an_out_of_set_conversation（Desktop）。品質關卡第二輪補上含控制字元的值：workflow_update_writes_an_unchanged_value_that_needs_quotes_so_that_it_reads_back 加上 tab 與帶換行的值，第三輪再加上 U+2028、U+2029、U+FFFE、U+FFFF（引擎）、a_value_with_control_characters_of_another_key_does_not_block_a_write（CLI）、text_rewrite_keeps_a_conversation_with_control_characters（Desktop）。
- 大小寫：環境變數去掉頭尾空白、不分大小寫；設定檔區分大小寫（Technical 讀成 plain，set 拒絕）。測試：conversation_resolves_through_the_three_layers、conversation_env_var_is_trimmed、conversation_parse_and_as_str_are_case_sensitive_inverses、conversation_values_follow_the_spec_table 的 Plain 列。
- 空字串：set 的空值移除鍵行，上方的註解保留；環境變數是空字串時視同未設定；整份寫入沒有「空值＝移除」，conversation: '' 是值域外的值，拒絕（和 locale 相同）。測試：set_conversation_empty_removes_the_key_and_keeps_the_comment_above、set_conversation_plain_keeps_the_line_and_empty_removes_it、三層解析表的空字串列、replace_refuses_invalid_content_and_leaves_the_store_alone。
- 壞設定檔：workflow-config conversation 非零並指出檔案與原因，環境變數有設定時也一樣，不從壞檔猜值；技能段落規定指令失敗時用 plain 並繼續。測試：conversation_fails_closed_on_a_broken_config_even_with_the_env_set、the_wording_paragraph_states_its_seven_points_in_order。
- 遠端離線：離線或未登入時 conversation 非零且不印值，技能改用 plain；寫入在四種連線狀況照既有規則；環境變數取自執行 CLI 的電腦。測試：remote_conversation_offline_or_unauthenticated_fails_without_printing_a_value、remote_set_conversation_under_four_connection_states、remote_conversation_applies_the_local_env_to_the_server_document。
- Desktop 存檔：本機與遠端的政策存檔都從原檔帶回 conversation，內容存檔也保留它。已知限制（既有行為，每個政策鍵都一樣）：存檔把每個還在的政策鍵重寫成「鍵: 值」，所以 conversation 那一行若帶行尾註解或引號，存檔後變成標準寫法，值不變；標準寫法的行逐位元不變。測試：write_workflow_fields_keeps_the_conversation_line_byte_for_byte、text_rewrite_keeps_the_conversation_line_the_page_does_not_send、content_text_rewrite_keeps_the_conversation_value。
- 三個對手視角：壞蛋——conversation 子指令只印 plain 或 technical 兩個固定字，設定檔裡的任意字串不會經它進到技能的對話規則；不能改政策的身分改這個鍵照樣被拒（conversation_writes_follow_roles_revisions_and_authentication）。懶惰的開發者——沒寫、空值、讀不懂的值都落到 plain，預設就是安全值。搞混的開發者——.speclink.yaml 的 conversation 沒有作用（conversation_in_the_app_config_is_inert）；show 顯示設定檔的正典值、conversation 顯示含環境變數的有效值，兩者分開測（show_does_not_apply_the_conversation_env_override、show_echoes_the_canonical_value_not_the_effective_one）。

## Open Questions

沒有未決的問題。
