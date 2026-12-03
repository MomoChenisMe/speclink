## 1. 引擎：欄位、解析與寫入

- [x] 1.1 解析的失敗測試：在 crates/engine/speclink-core/src/workspace/config/tests.rs 寫出「工作流政策的正典歸屬與三層解析順序」新增的情境（有效值對照表八列、設定檔的值不在合法值內時視為未設定、值不是字串時 fail-closed、.speclink.yaml 的 conversation 不生效）。驗證：`cargo test -p speclink-core config::` 新測試因欄位不存在而失敗 <!-- speclink-task:tsk_01M8X2EZTD59C5KF6S9JTDQGGZ -->
- [x] 1.2 欄位與三層解析：設定結構、環境變數覆寫值與解析後的政策各多一個 conversation，照 D1 鍵名用 conversation，值用 plain 與 technical、D2 讀取寬鬆、寫入嚴格 實作於 crates/engine/speclink-core/src/workspace/config.rs；既有五個欄位的解析結果不變。驗證：`cargo test -p speclink-core config::` 全部通過 <!-- speclink-task:tsk_01M8X2EZTD953T8P3SRD5GHRTE -->
- [x] 1.3 寫入的失敗測試：在 crates/engine/speclink-core/src/command/workflow_config.rs 的測試寫出「workflow-config set 政策欄位寫入」新增的情境（設定對話用語、明寫 plain 保留鍵行、空字串移除鍵、非法值連 --dry-run 都拒絕、未知鍵訊息列六個鍵）。驗證：`cargo test -p speclink-core workflow_config` 新測試失敗 <!-- speclink-task:tsk_01M8X2EZTD7XS5PT5SJFGDVNTC -->
- [x] 1.4 set 寫入與值域：政策鍵列舉多 conversation 並照 D7 新欄位排在政策欄位的最後；值域檢查併入既有的政策值域檢查函式，純量經 yaml_scalar 寫出；流程設定寫入事件的 keys 在變動時含 conversation。驗證：`cargo test -p speclink-core workflow_config` 與 `cargo test -p speclink-core config::` 通過 <!-- speclink-task:tsk_01M8X2EZTDSK23QA8C7TQVKNMR -->

## 2. 動詞與輸出

- [x] 2.1 動詞的失敗測試：在 crates/adapters/speclink-verbs/src/families/workflow_config.rs 與 crates/adapters/speclink-verbs/src/render/workflow_config.rs 的測試寫出「workflow-config show 動詞」的 conversation 行與 --json 欄位（camelCase、字串或 null）、「workflow-config conversation 動詞」的人眼一行與 --json 物件（恰一個字串欄位 conversation）、「workflow-config set 的說明寫出空值的作用」的三段說明文字。驗證：`cargo test -p speclink-verbs workflow_config` 新測試失敗 <!-- speclink-task:tsk_01M8X2EZTD9SNSZEVF2A6WBB2B -->
- [x] 2.2 子指令與呈現：照 D3 有效值由既有的讀流程設定命令帶出，讓 workflow-config conversation 對應到既有的讀流程設定命令、只在呈現層印有效值；show 多一行與一個欄位；set 的說明與未知鍵訊息列六個鍵。涉及 crates/engine/speclink-core/src/command/workflow_config.rs、crates/engine/speclink-core/src/command/mod.rs、crates/adapters/speclink-verbs/src/render/mod.rs。驗證：`cargo test -p speclink-verbs` 通過，既有 show 對照只多出設計列出的行與欄位 <!-- speclink-task:tsk_01M8X2EZTD0884QK02RVGSAVY2 -->
- [x] 2.3 CLI 本機與遠端：照 D4 遠端模式在用戶端套用環境變數，讓 crates/adapters/speclink-cli/src/verbs/config.rs 的遠端臂用同一個解析函式與本機的 SPECLINK_CONVERSATION；在 crates/adapters/speclink-cli/tests/it/workflow_config.rs 加上本機三層解析、遠端套用本機環境變數、遠端離線時非零且不印 plain、多帶參數時拒絕、remote 模式寫入對話用語的四種連線狀況。驗證：`cargo test -p speclink-cli --test it workflow_config` 與 `cargo test -p speclink-cli --test it remote_verb_parity` 通過 <!-- speclink-task:tsk_01M8X2EZTDKDX79J8GM7TQM3AG -->
- [x] 2.4 SDK 的 dispatch：在 crates/adapters/speclink-node/__test__/workflow-config-verbs.spec.ts 斷言 dispatch(['workflow-config','conversation']) 回傳 { conversation: 'plain' | 'technical' }、與 CLI 的 --json 相等，beforeCommand 收到的 command 是 workflow-config-show、其 read 接受這個動詞，commandNames 的數量不變。驗證：`npm --prefix crates/adapters/speclink-node run build` 之後 `npm --prefix crates/adapters/speclink-node test` 通過 <!-- speclink-task:tsk_01M8X2EZTDRNGGF8GEGBCW2A77 -->

## 3. 伺服器寫入與 Desktop 存檔

- [x] 3.1 伺服器值域的失敗測試：在 crates/host/speclink-server/tests/it/api/policy_write.rs 寫出「policy 寫入一律 CAS 且經引擎驗證」新增的情境（conversation 為 casual 時回 invalid_config 且不落盤、technical 照常寫入並回新 revision、非 editor 得 403、過期 revision 得 revision_conflict）。驗證：`cargo test -p speclink-server --test it policy_write` 新測試失敗 <!-- speclink-task:tsk_01M8X2EZTDMW6Q9JG82SKWYRG4 -->
- [x] 3.2 伺服器沿用同一個值域檢查：crates/host/speclink-host/src/http/routes.rs 的流程設定寫入把 conversation 交給 speclink-core 的政策值域檢查，不另寫一套；錯誤沿用既有 envelope。驗證：`cargo test -p speclink-server --test it policy_write` 與 `cargo test -p speclink-host` 通過 <!-- speclink-task:tsk_01M8X2EZTDE21E5SSGQ9CQ8VG1 -->
- [x] 3.3 Desktop 存檔保留欄位：照 D8 Desktop 存檔時保留對話用語的值，在 apps/desktop/core/src/settings.rs 先寫失敗測試（設定檔含 conversation: technical，存一次產出政策後該行逐位元不變），再讓存檔把現值原樣帶回。驗證：`cargo test -p speclink-desktop-core settings` 通過 <!-- speclink-task:tsk_01M8X2EZTDED2H1Z2JPVX88RZ2 -->

## 4. 設定檔範本與共用對話段落

- [x] 4.1 init 範本：先在 crates/engine/speclink-core/src/workspace/init/tests.rs 寫失敗測試，再改 crates/engine/speclink-core/src/workspace/init.rs，使「init 範本的政策寫入位置」成立——註解示例區有 conversation（寫出 plain、technical 與預設）、覆寫提示行有 SPECLINK_CONVERSATION、.speclink.yaml 範本不含這個鍵。驗證：`cargo test -p speclink-core init::` 通過，並同批更新 crates/adapters/speclink-cli/tests/it/init_tools.rs 的對照 <!-- speclink-task:tsk_01M8X2EZTD2KG1K4JPG85ETF8V -->
- [x] 4.2 共用段落的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 寫出「技能共用的對話語言段落」新增的情境（每份產品技能檔恰含一次 Conversation wording 段落且緊接在對話語言段落之後、fork 技能的順序、instructions --skill 的原稿兩段都不含、段落含讀取指令與退路、強調字上限 0）。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗 <!-- speclink-task:tsk_01M8X2EZTDY5WENPNR302WWG8Q -->
- [x] 4.3 段落原稿與資產進版：照 D5 白話規則與對話語言段落同一份原稿、D6 技能在執行時讀有效值，不在渲染時代入，把對話用語段落寫進 crates/engine/speclink-core/assets/skills/conversation-language.md（七件事齊全、沒有全大寫強調字）；ASSET_VERSION 進版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再重生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it skill_authoring` 與 `cargo test -p speclink-core --test it render_golden` 通過，golden 的差異只有多出的那一段 <!-- speclink-task:tsk_01M8X2EZTD4FPS021K8254RB80 -->
- [x] 4.4 記錄照寫精確位置：6.1 首輪實測發現 `plain` 時討論記錄漏寫程式檔位置。先在 crates/engine/speclink-core/tests/it/skill_authoring.rs 的七件事測試加上新句的失敗斷言，再在 crates/engine/speclink-core/assets/skills/conversation-language.md 的第 7 件事補一句：對話省略的名稱照樣寫進記錄，步驟要求依據或位置之處寫出檔案路徑、函式名或行號；ASSET_VERSION 進版到 v1.66.0，同批更新 golden、assets.lock、37 份技能檔、設計的段落原文、規格第 7 件事與 docs/configuration 兩份。驗證：`cargo test -p speclink-core` 通過，重跑 6.1 的白話實測時討論記錄寫出程式檔位置 <!-- speclink-task:tsk_01M8XFVTPAWBPHZXYFYT4GYBJQ -->
  - 完成（2026-12-03）：原稿第 7 件事補上「對話省略的名稱照樣寫進記錄」一句，ASSET_VERSION 升到 v1.66.0；core（1652＋142）、CLI it（845）、Node SDK（423）、scripts（625）通過，validate 通過、analyze 只有既有的 19 條 Suggestion。

## 5. 稽核、文件與詞彙

- [x] 5.1 sharp-edges 稽核：對新的設定欄位、環境變數與子指令套用稽核清單（非法值、大小寫、空字串、壞設定檔、遠端離線、Desktop 存檔），每一項寫明結果與對應的測試。驗證：稽核結論寫進變更記錄，發現的缺口都有測試或列為已知缺口 <!-- speclink-task:tsk_01M8X2EZTDTCX6RBYPWQCX3ZCX -->
- [x] 5.2 設定說明：docs/configuration.md 與 docs/configuration.zh-TW.md 在政策欄位清單、三層解析表、set 的鍵清單、欄位對照表、環境變數表、init 範本示例各補上 conversation 與 SPECLINK_CONVERSATION，寫明預設是 plain、更新後對話會變白話、改回 technical 的一行指令，以及遠端模式下環境變數取自執行 CLI 的電腦。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 的中英對照與連結檢查通過 <!-- speclink-task:tsk_01M8X2EZTDRCENTTG0WJE613A4 -->
- [x] 5.3 SDK 與動詞參考文件：docs/sdk-node.md 與 docs/sdk-node.zh-TW.md 補上政策鍵清單的 conversation、可用 dispatch 讀有效值、beforeCommand 的 read 可用動詞清單，以及「以 instructions --skill 取原稿的宿主要自己套用白話規則」；docs/verb-contract.md 與 docs/verb-contract.zh-TW.md 搜尋 workflow-config show 的欄位與 workflow-config 的子指令出現的每一處，補上 conversation 欄位與 workflow-config conversation。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01M8X2EZTDZNRDBM6Z3XN7M14D -->
- [x] 5.4 詞彙表與總檢：speclink/LANGUAGE.md 新增「對話用語」「白話」「技術」三個詞（定義與 why；avoid 只列 `grep` 在 README、docs 與 apps 的文案中零命中的同義詞）。驗證：`speclink language show` 列出三個詞，`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01M8X2EZTD9B7EB1MGD67T5YSC -->

## 6. 實測

- [x] [M] 6.1 白話對話實測：在一個沒有設定 conversation 的專案用更新後的技能跑一次 /speclink-discuss，確認對話裡沒有函式名、檔案路徑與標記的寫法，而討論記錄照樣寫了精確的位置；執行 speclink workflow-config set conversation technical 後再跑一次，確認講法回到技術用語。驗證：使用者親自看兩次對話並回報結果 <!-- speclink-task:tsk_01M8X2EZTDPXC32BCX8C8Y7MAQ -->
  - 實測結果（2026-12-03，安裝版 Desktop 內附的 CLI；由 Claude 另開 Claude Code session 扮演使用者代跑兩到三回合 /speclink-discuss，使用者授權依結果勾選）：(1) 未設定（plain，引擎 v1.65.0）：對話沒有函式名、檔案路徑與標記，但討論記錄一個程式檔都沒寫（舊記錄每份 2 到 16 個），未通過，修法見 4.4。(2) `speclink workflow-config set conversation technical` 之後：對話改用程式檔名加行號、exit code 與規格代號，假設的標籤改成英文，通過。(3) 4.4 之後（引擎 v1.66.0）以同一題重跑 plain：對話仍沒有程式內部的名稱，記錄寫出 3 個程式檔與函式名，通過。干擾：專案指示與使用者記憶本來就偏好白話，所以 plain 的結果不全是設定的功勞，technical 能蓋過它們才是較強的證據。測試改的設定已還原，測試留下的討論記錄已 discard。
