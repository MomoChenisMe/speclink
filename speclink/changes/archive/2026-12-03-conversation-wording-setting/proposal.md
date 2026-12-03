## Why

Speclink 的 discuss、propose、ingest、archive 這些階段，團隊裡不寫程式的人（PO、PM）也會用，但 AI 在對話裡常直接講函式名、檔案路徑與標記的寫法，連工程師也要停下來想那是什麼。現在沒有任何設定能決定「對話用白話還是技術用語」，所以每個人只能每次自己交代。

這是討論 non-engineer-stages 結論的第一個變更（cut 1）。它先把設定與共用規則做出來；Desktop 的選項（cut 2）與四個技能的對話範例（cut 3）建在它上面。

## What Changes

- **新增政策欄位 conversation（對話用語）**：放在 speclink/config.yaml，和 locale、tdd 同一類。值是 plain（白話，預設）或 technical（技術）。有效值照既有的三層解析：環境變數 SPECLINK_CONVERSATION ＞ speclink/config.yaml ＞ 內建預設 plain。
- **寫入走既有的 workflow-config set**：鍵集合從五個變六個；值只收 plain、technical，空字串移除鍵。伺服器端的流程設定寫入也照同一個值域檢查。
- **值域檢查只管這次寫入會改動的值**（品質關卡第一輪之後加入）：set 只檢查使用者打的值；Desktop 的存檔與伺服器的流程設定寫入只檢查與現行內容不同的值。設定檔裡既有的值域外字串（例如手改成 casual）不再擋住別的設定的寫入，也不會被改動。locale 與 spec_locale 用同一條規則，一起改。
- **讀取**：workflow-config show（人眼與 --json）多顯示這個欄位的正典值。另外多一個唯讀的子指令 workflow-config conversation，只印解析後的有效值，給技能在對話開始時讀。
- **白話規則寫進技能共用的對話段落**：原稿仍只有一份，全部產品技能、全部 AI 工具（claude、codex、copilot、pi、cursor 與自訂描述子）都生效。規則只管對話裡怎麼說，不管任何文件、記錄與工單的寫法。
- **BREAKING（刻意）**：沒有設定這個欄位的專案，更新技能檔之後對話預設變成白話。要維持原本的講法，設成 technical。
- **同批更新文件**：設定說明、SDK 文件、動詞參考文件（各中英兩版）、init 產生的設定檔範本、詞彙表新增「對話用語」「白話」「技術」三個詞。

### 目標使用者與使用情境

- 透過 AI agent 開發的開發者：預設就得到白話的對話；想要原本的講法時，在專案設定改成 technical，或在自己的電腦設環境變數。
- 團隊裡的 PO、PM：用 discuss、propose、ingest、archive 時，對話不出現程式內部的名稱。
- 內嵌引擎的宿主開發者：用既有的 dispatch 讀寫這個欄位，拿有效值決定自己的提示詞。
- 涵蓋全部技能的對話；任何技能步驟的流程都不變。

### CLI 介面

- speclink workflow-config set conversation <plain|technical|空字串>：旗標 --dry-run、--no-color，不讀 stdin。成功 exit code 0、stdout 一行成功訊息；值不合法時 exit code 非 0、stderr 指出欄位名、收到的值與合法值，檔案不變。
- speclink workflow-config conversation：旗標 --json、--no-color，不讀 stdin。成功 exit code 0，stdout 是一行 plain 或 technical；帶 --json 時是只有 conversation 一個欄位的物件。設定檔無法解析時 exit code 非 0（沿用既有的 fail-closed）。
- speclink workflow-config show：人眼輸出在 worktree 行之後多一行；--json 多一個 conversation 欄位（字串，未設定為 null）。

### 設定欄位

- speclink/config.yaml 新增 conversation，合法值 plain、technical；沒寫等同 plain。
- 環境變數 SPECLINK_CONVERSATION：只認 plain、technical（不分大小寫）；其他值當成沒設定，落到下一層。
- .speclink.yaml 不新增任何鍵；寫了同名鍵也不生效（與其他政策鍵一致）。

### 相容性影響

- workflow-config show 的人眼輸出多一行、--json 多一個欄位；既有的行與欄位不變。逐位元比對 show 輸出的回歸對照要更新。
- workflow-config set 的 --help、未知鍵的錯誤訊息所列的鍵由五個變六個；既有五個鍵的行為不變。
- locale、spec_locale 的值域外現值原本會擋住其他鍵的寫入（set、Desktop 存檔、伺服器的流程設定寫入），現在不擋，值原樣保留。set 對使用者打的值的檢查、伺服器對有變動的值的檢查、錯誤訊息的字面都不變。
- init 產生的 speclink/config.yaml 範本多一段註解示例，覆寫提示行多一個環境變數名；既有專案的設定檔不會被改寫。
- 全部產品技能檔在共用對話段落多一段文字（技能資產版本要進版，golden 與 assets.lock 跟著更新）；段落之外的技能內容不變。
- 引擎命令的名稱清單不變：新的子指令沿用既有的「讀流程設定」命令，沒有新的命令名稱、沒有新的 HTTP 路由。
- 遷移：不需要動作。想維持原本講法的專案執行一次 set conversation technical。

### 三種形態

- 本機 repo：可用。set、show、conversation 三個動詞都讀寫 speclink/config.yaml。
- 連到遠端的 checkout：可用。set 與 show 走既有的讀寫路徑（伺服器端的設定文件，寫入帶版本比對）；conversation 讀伺服器端的設定文件，再套用執行 CLI 那台電腦的環境變數。
- 沒有本機規格檔的內嵌宿主：可用。宿主以 dispatch 呼叫同三個動詞；createEngine 的 dispatch 套用 Node 程序的環境變數，宿主套件（createHost）的 dispatch 不讀環境變數。已知缺口：以 instructions --skill 取技能原稿的宿主拿不到共用對話段落（既有規則），白話規則要由宿主自己依有效值套用，這次只在 SDK 文件寫明。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `workflow-config`: 政策欄位從五個變六個（新增 conversation）：三層解析、set 的鍵集合與值域、set 的說明文字、show 的輸出、init 範本；新增唯讀子指令 workflow-config conversation。set 的值域檢查只及於指定的鍵，其他政策鍵的值域外現值不擋寫入。
- `skill-authoring`: 技能共用的對話段落原稿多一段「對話用語」規則，並規定技能怎麼讀有效值。
- `server-policy-write`: 流程設定寫入的值域檢查多涵蓋 conversation；值域檢查只及於與現行內容不同的政策值。

掃描結果：相關的既有規格是 workflow-config（政策欄位與讀寫動詞）、skill-authoring（共用對話段落）、server-policy-write（伺服器端寫入的值域檢查）。desktop-config 與 config-skill 也列出政策欄位，但它們的改動屬於 cut 2 與本次的 Non-Goals，這次不改。

## Impact

- Affected specs: workflow-config、skill-authoring、server-policy-write
- Affected crates／apps：speclink-core、speclink-verbs、speclink-cli、speclink-host、speclink-node（測試）、apps/desktop（只有存檔時保留欄位值，不加畫面）
- Affected skills：全部產品技能（共用對話段落）；工具：claude、codex、copilot、pi、cursor 與自訂描述子。資產版本進版後，crates/engine/speclink-core/tests/golden 的 11 份快照與本 repo 的 .claude/skills、.agents/skills 共 37 份技能檔同批重生
- Affected code:
  - Modified:
    - crates/engine/speclink-core/src/workspace/config.rs
    - crates/engine/speclink-core/src/workspace/config/tests.rs
    - crates/engine/speclink-core/src/workspace/init.rs
    - crates/engine/speclink-core/src/workspace/init/tests.rs
    - crates/engine/speclink-core/src/command/workflow_config.rs
    - crates/engine/speclink-core/src/command/mod.rs
    - crates/engine/speclink-core/assets/skills/conversation-language.md
    - crates/engine/speclink-core/tests/golden/assets.lock
    - crates/engine/speclink-core/tests/it/render_golden.rs
    - crates/engine/speclink-core/tests/it/skill_authoring.rs
    - crates/adapters/speclink-verbs/src/families/workflow_config.rs
    - crates/adapters/speclink-verbs/src/render/workflow_config.rs
    - crates/adapters/speclink-verbs/src/render/mod.rs
    - crates/adapters/speclink-cli/src/verbs/config.rs
    - crates/adapters/speclink-cli/tests/it/workflow_config.rs
    - crates/adapters/speclink-cli/tests/it/init_tools.rs
    - crates/adapters/speclink-node/__test__/workflow-config-verbs.spec.ts
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - crates/adapters/speclink-node/index.d.ts
    - crates/host/speclink-host/src/http/routes.rs
    - crates/host/speclink-host/src/context.rs
    - crates/host/speclink-host/src/port_view.rs
    - crates/host/speclink-host/tests/common/mod.rs
    - crates/host/speclink-host/tests/http_door.rs
    - crates/host/speclink-server/tests/it/api/policy_write.rs
    - apps/desktop/core/src/settings.rs
    - apps/desktop/src-tauri/src/lib.rs
    - docs/configuration.md
    - docs/configuration.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - speclink/LANGUAGE.md
  - New: (none)
  - Removed: (none)
