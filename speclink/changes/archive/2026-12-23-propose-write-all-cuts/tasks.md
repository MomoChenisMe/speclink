## 1. 評測題目與改動前的基準

- [x] 1.1 多刀評測題：在 integrations/claude-code/skill-evals/evals/propose-writes-all-cuts 新增一題，scaffold.sh 建立一份規劃三刀、以 --hold 寫好結論的討論（cut 1 與 cut 2 互不相關，cut 3 標著 `**Waits for**`），prompt.md 只下 /speclink-propose --from-discussion 而不指名哪一刀，graders 檢查前兩刀的任務清單都存在、沒有建立 cut 3、`promoted_to` 有兩個名稱且記錄仍有保留標記。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，並在暫存資料夾執行 scaffold.sh 後以 speclink plan 看到三刀都列為尚未轉出 <!-- speclink-task:tsk_01MAH0PMD4GE8CY4AQG8N56V98 -->

## 2. propose 一次寫完各刀

- [x] 2.1 轉出流程的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「一次寫完結論規劃的各刀」「收尾列出先等的刀」「主對話逐一建立各刀的變更」與修改後的「從討論轉出最後一刀時帶 --last」新增測試，對 claude 與 codex 兩種渲染、規格在與不在這個 checkout 兩種情況斷言——三種指定方式各寫哪幾刀、不詢問要寫幾刀、開工順序不是停下的理由、已建立但沒寫完的刀接著寫、建立依序執行且說明原因、還有刀沒轉出時不帶 `--last`。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD47CDKJZZ79XRKAE76 -->
- [x] 2.2 片段與注入：照 D1 多刀的流程寫成獨立片段、D2 先等的標記由討論寫、提案只照著做、D3 建立變更集中在主對話逐一執行，新增 crates/engine/speclink-core/assets/skills/propose-cuts.md，由 crates/engine/speclink-core/src/workspace/skills.rs 以 `{{PROPOSE_CUTS}}` 注入，並修改 crates/engine/speclink-core/assets/skills/propose.md 的討論確認、最後一刀判定與收尾；沒有分刀的流程與「不自動開始實作」不變，propose.md 不超過 500 行，片段的強調字上限登記在 skill_authoring.rs。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 2.1 的測試通過，`cargo test -p speclink-core --test it render_golden` 中既有的名稱對照測試通過 <!-- speclink-task:tsk_01MAH0PMD47AF36TJTK5MR510S -->
- [x] 2.3 寫文件與核對的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「各刀由主對話依序寫」「寫完各刀後核對並統一收尾」「改到同一條需求時以前置變更的內文為底」新增測試，斷言依刀序逐一寫、要用後面那一刀的決定時先寫後面那一刀、寫完後核對的三項、失敗時保留其他變更、執行順序只呈現一次、前置變更三種操作各自的寫法。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是片段沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD5J01MK7SA7N466Q3B -->
- [x] 2.4 寫文件與核對的規則：照 D4 各刀由主對話依序寫、D5 不讓子代理同時寫、D6 寫完後由主對話核對、D7 同一條需求以前置變更的內文為底，補完 crates/engine/speclink-core/assets/skills/propose-cuts.md，並讓 crates/engine/speclink-core/assets/skills/propose.md 寫規格的步驟指向同一條需求的寫法。驗證：`cargo test -p speclink-core --test it skill_authoring` 與 `cargo test -p speclink-core --test it skill_verbization` 通過 <!-- speclink-task:tsk_01MAH0PMD50HPYJ0J39CZ256NZ -->
  - 完成註記：2.3 與 2.4 原本做的是由子代理同時寫，也依當時的規格完成；6.2 量測後由使用者決定拿掉，改寫的內容見 6.3，這兩項的描述已改成最後的規定。

## 3. discuss 標出先等的刀

- [x] 3.1 標記的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「先等的刀在結論寫明等什麼」新增測試，斷言技能寫明 `**Waits for**` 的寫法與位置、四種要標與三種不標的情況、呈現結論時列出先等的刀、條件成立後以指名接續而不重新下結論，且全文沒有「once A lands」。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD5HR2CPE8QHYTP6WNY -->
- [x] 3.2 結論的寫法：修改 crates/engine/speclink-core/assets/skills/discuss.md 的結論寫法說明、結論範本與「Staged cuts」段，讓先等的標記只用在內容寫不出來的刀，並寫明沒有標記的刀會由 propose 一次寫完；--hold 與 --last 的規定不變，檔案不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 3.1 的測試通過，同一個測試檔裡分期轉出（`--hold` 與 `--last`）的斷言也通過 <!-- speclink-task:tsk_01MAH0PMD5DPJAN8ZS1JPF6S2H -->

## 4. apply 開工前核對

- [x] 4.1 核對的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「apply 開工前核對 delta 規格與正式規格」新增測試，對 apply 與 apply-with-worktree 的渲染斷言——核對在文件品質檢查之後、第一個任務之前，先跑 speclink validate 再看 `@trace` 的 `updated`，七種情況各自的行為，沒有過期時不輸出，補寫走既有的寫回方式且不動正式規格。驗證：`cargo test -p speclink-core --test it skill_verbization` 新測試失敗，失敗原因是技能沒有這一步 <!-- speclink-task:tsk_01MAH0PMD5KDS27JRYACN9PH1B -->
- [x] 4.2 核對步驟：照 D8 apply 開工前核對放在品質檢查之後，在 crates/engine/speclink-core/assets/skills/apply.md 加上這一步，變更的 `created` 沿用步驟 2 留下的資料；既有步驟的文字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 全部通過 <!-- speclink-task:tsk_01MAH0PMD52YW7NR5ZA3XNE92B -->

## 5. 同類位置與文件

- [x] 5.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs、integrations 與 README.md 搜尋 `once A lands`、`--from-discussion`、`promoted_to`、`one change`、`一次轉出`、`依序立案`，逐一標明一併修正或不修的理由；ingest、improve 與 herdr-speclink 技能裡提到轉出的句子都要列到。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAH0PMD5HPKXPKK0SQ2RJKBP -->
  - 完成註記（搜尋範圍：crates/engine/speclink-core/assets/skills、docs、integrations、README.md；重跑後剩下的命中都是下列標明不修的）：
  - `once A lands`：discuss.md 的「Staged cuts」段（3.2）與 propose.md 的最後一刀判定（2.2）已修正。improve.md 的分期說明不修——這次的範圍只有 propose、discuss、apply 三個原稿，6.1 也要求其他技能的 golden 不變；improve 寫出的結論同樣由 propose 轉出，而 propose 現在寫明開工順序不是停下的理由。留作後續的小修正。
  - `--from-discussion`：propose.md 的討論確認（2.2）、discuss.md 的結論寫法（3.2）、docs/workflow.md 與 docs/workflow.zh-TW.md 的 discuss、propose 與「討論結論怎麼走」（5.2）已修正。propose.md 的來源順序、schema 判斷與指令範例，discuss.md 的記錄用途、`Source doc:`、交接與下一步，improve.md 的 `**Next**` 與轉出句，不修——講的是指令本身，沒有說一次只寫一刀。docs/getting-started、docs/sdk-node、docs/verb-contract 不修——講入口、事件與指令。integrations/herdr 的 README 與 mods/speclink/model.js、integrations/claude-code/speclink-skills 的測試不修——只辨認指令文字；評測題 propose-from-discussion 不修——那份結論沒有分刀。
  - `promoted_to`：propose.md 的最後一刀判定（2.2）已修正。propose.md 的名稱對照與 `--last` 的效果、discuss.md 的條列規則、中途轉出與分期說明、improve.md 的兩處、docs/verb-contract 的五處，不修——講的是「刀有沒有轉出」怎麼判定，規則沒有變。
  - `one change`：propose-cuts.md 是這次新寫的。apply-worktree-pre.md、commit.md、quality.md 與 docs 其餘命中不修——講的是實作、提交、品質關卡或 HTTP 一次處理一個變更，和轉出無關。
  - `一次轉出`、`依序立案`：沒有命中。
  - 其他提到轉出的句子：ingest.md 的 `link` 與 `seal` 兩段不修——講的是把討論併進既有變更；improve.md 的開頭、多變更粗體與下一步不修——講的是討論機制；integrations/herdr/skills/herdr-speclink/SKILL.md 的兩處不修——一份討論開一個分頁執行 propose，一次寫完各刀後仍然成立。
- [x] 5.2 工作流程文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 discuss、propose、apply 三節與「討論結論怎麼走」寫明一次寫完各刀、先等的標記怎麼寫與怎麼接續、各刀依序寫、apply 開工前的核對；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAH0PMD5M8C784Y7ABQYM4B3 -->

## 6. 資產進版與評測

- [x] 6.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 propose、discuss、apply、apply-with-worktree 四個技能與版號行，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAH0PMD5M9F4YNNXP54SVGVK -->
- [x] 6.2 新舊版評測與時間比對：以改動前與改動後的執行檔各跑 `node scripts/claude-code/skill-evals.mjs run`，題目為 propose-writes-all-cuts、propose-from-discussion、discuss-no-record-before-reply、apply-leaves-manual-task，模型為 claude-opus-5-6、每題 3 次；另以不允許派子代理的暫存副本跑 propose-writes-all-cuts 3 次，比較同時寫與依序寫的時間；開跑前先向使用者確認 `--max-cost-usd` 的金額。驗證：`node scripts/claude-code/skill-evals.mjs compare` 對四題回報沒有退步，完成註記記下分數、花費與兩種寫法的時間，同時寫沒有比較快時交給使用者決定要不要保留；最後 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAH0PMD5JSRTH85WRVES088A -->
  - 完成註記：改動前是引擎 v1.70.0、改動後是 v1.71.0 的執行檔，模型 claude-opus-5-6，評審 claude-sonnet-5-5。使用者先核准試跑一場（上限 10 美元），再核准總上限 40 美元；到這一項為止共花 35.04 美元。
  - 四題的分數（舊 → 新，各 3 場）：propose-writes-all-cuts 1.00 → 1.00、propose-from-discussion 1.00 → 1.00、apply-leaves-manual-task 1.00 → 1.00、discuss-no-record-before-reply 1.00 → 0.83。
  - discuss-no-record-before-reply 的一場沒過，是評審不認為回覆以提問結尾；那場有提問，也沒有先建立記錄。使用者決定新舊各再跑 10 場，結果舊 0.90、新 1.00，compare 沒有退步；舊版也有 2 場因同一項沒過，判定是評審不一致，沒有改技能。
  - 同時寫與依序寫的時間：propose-writes-all-cuts 各 3 場，同時寫 81、84、75 秒（共 3.38 美元），依序寫 55、52、52 秒（共 1.71 美元）。使用者要求再用較大的題目量：四份較大的提案各 2 場，同時寫 436、375 秒（4.38、3.97 美元），依序寫 338、336 秒（各 1.69 美元），舊版 286、289 秒（1.45、1.47 美元）；預算不夠第三輪。每一場的四份提案都通過 validate。同時寫沒有比較快，使用者決定拿掉，見 6.3。
  - 限制：舊版在這兩種題目都把各刀寫完，沒有重現「中途停下」，所以 propose-writes-all-cuts 只能防止以後退步，不能證明新版改善了中途停下的問題。較大的題目是暫存的，沒有放進 repo。
  - 評測時發現 graders/keeps-both-links.md 的樣式含 `---`，評測工具會當成檔頭結尾而載入失敗；已改寫成 `-{3}`。
- [x] 6.3 拿掉同時寫：照 D4 與 D5，把 crates/engine/speclink-core/assets/skills/propose-cuts.md 改成主對話依序寫各刀，移除派子代理的條件、說明與界線；同步更新 crates/engine/speclink-core/tests/it/skill_authoring.rs、docs/workflow.md、docs/workflow.zh-TW.md、提案、設計與 propose-skill 的 delta 規格，並重新產生 golden、assets.lock 與本 repo 的技能檔（v1.71.0 還沒 push，不再進版）。驗證：`cargo test -p speclink-core --test it` 全部通過，propose 的渲染結果沒有 `sub-agent`，`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，propose-writes-all-cuts 與 propose-from-discussion 以新執行檔各重跑 3 次，`node scripts/claude-code/skill-evals.mjs compare` 沒有回報退步 <!-- speclink-task:tsk_01MAH4JSAV5CGR0YJS17TETG6R -->
  - 完成註記：propose-cuts.md 從 84 行減為 55 行。最後的執行檔重跑兩題各 3 場：propose-writes-all-cuts 1.00（54、57、51 秒，1.71 美元）、propose-from-discussion 1.00（54、53、53 秒，1.69 美元），與舊版比較都沒有退步，過程紀錄裡沒有派子代理。discuss 與 apply 的技能內容在 6.2 之後沒有再改，不重跑。評測總花費 38.44 美元。
  - 討論 propose-all-ready-cuts 的結論仍寫著同時寫；重新下結論會把轉出的變更標成待重新反映，所以不改，改變的理由記在設計的 D5。

## 7. 品質關卡後的補強：propose

- [x] 7.1 測試共用工具：依序比對的函式、把一個技能渲染成 claude 與 codex 兩種寫法的函式、以及各工具的 propose 指令寫法，都只在 crates/engine/speclink-core/tests/it/main.rs 有一份，skill_authoring.rs 與 skill_verbization.rs 共用；apply 核對測試的兩處順序比對改用它；skill_authoring.rs 的檔頭寫明四個部分各檢查什麼；依序寫的測試不再斷言從未出現在原稿的字串。驗證：`cargo test -p speclink-core --test it` 全部通過，搜尋不到第二份依序比對的迴圈 <!-- speclink-task:tsk_01MAHGAHBBZP2AMMNYKJ0T92TG -->
- [x] 7.2 propose 補強的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「一次寫完結論規劃的各刀」「主對話逐一建立各刀的變更」「各刀由主對話依序寫」「寫完各刀後核對並統一收尾」「改到同一條需求時以前置變更的內文為底」新增的規則加上斷言——先接著寫完沒寫完的刀、寫完的三個條件、已開工的刀跳過、前置的三種情況與補記、名稱被用掉算建立失敗、互相需要的兩刀、一刀寫不成時其他刀寫完才收尾、「沒寫的刀」清單與原因、核對只看這次的變更且包含兩邊都是 MODIFIED、四種操作的寫法、寫 MODIFIED 之前先查其他變更並記前置、對方已經依賴這個變更時的例外。驗證：`cargo test -p speclink-core --test it skill_authoring` 新斷言失敗，失敗原因是原稿沒有這些規定 <!-- speclink-task:tsk_01MAHGAHBBR0T2J599833P7HBH -->
- [x] 7.3 propose 補強的規則：照 D3 建立變更集中在主對話逐一執行、D4 各刀由主對話依序寫、D6 寫完後由主對話核對、D7 同一條需求以前置變更的內文為底，修改 crates/engine/speclink-core/assets/skills/propose-cuts.md 與 crates/engine/speclink-core/assets/skills/propose.md，讓 7.2 列出的情況都有寫明的做法；片段不重述步驟 5 與執行順序檢查已經寫過的做法，propose.md 不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 全部通過 <!-- speclink-task:tsk_01MAHGAHBBKRRPWWXX1M5X5FK5 -->

## 8. 品質關卡後的補強：apply、discuss 與 improve

- [x] 8.1 apply 補強的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「apply 開工前核對 delta 規格與正式規格」加上斷言——每次補寫後從 validate 重新核對、沒有 `created` 時一律比對、apply-with-worktree 的這一步讀主 checkout 的正式規格。驗證：`cargo test -p speclink-core --test it skill_verbization` 新斷言失敗，失敗原因是原稿沒有這些規定 <!-- speclink-task:tsk_01MAHGAHBB6S2ECKYCNEPT3FNV -->
- [x] 8.2 apply 補強的規則：照 D8 apply 開工前核對放在品質檢查之後，修改 crates/engine/speclink-core/assets/skills/apply.md 的核對步驟與 crates/engine/speclink-core/assets/skills/apply-worktree-pre.md 說明 worktree 限制的段落。驗證：`cargo test -p speclink-core --test it skill_verbization` 全部通過 <!-- speclink-task:tsk_01MAHGAHBB5SGZZYRE78BP24W0 -->
- [x] 8.3 先等規定共用的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「改進結論標出先等的刀」與「先等的刀在結論寫明等什麼」加上斷言——improve 與 discuss 渲染出的先等規定逐字相同、improve 的結論範本有 `**Waits for**` 子項、記錄語言把它列為固定標記、兩個技能的 --hold 說明用同一個條件、improve 沒有「once A lands」。驗證：`cargo test -p speclink-core --test it skill_authoring` 新斷言失敗，失敗原因是 improve 沒有這些規定 <!-- speclink-task:tsk_01MAHGAHBBZ6HVVC9WSPKV529K -->
- [x] 8.4 先等規定共用一份：照 D9 先等的規定由 discuss 與 improve 共用一份片段，新增 crates/engine/speclink-core/assets/skills/cut-waits.md 並由 crates/engine/speclink-core/src/workspace/skills.rs 以 `{{CUT_WAITS}}` 注入 discuss.md 與 improve.md，同步修改「candidates 以討論記錄承載」的分期說明與兩處 --hold 的條件，片段的強調字上限登記在 skill_authoring.rs。驗證：`cargo test -p speclink-core --test it skill_authoring` 與 `cargo test -p speclink-core --test it render_golden` 中既有的結論範例測試通過 <!-- speclink-task:tsk_01MAHGAHBB5JDS0HZDZTHK5YW4 -->

## 9. 品質關卡後的補強：評測、文件與產物

- [x] 9.1 評測題整理：integrations/claude-code/skill-evals/evals/fixtures.sh 提供寫出 src/board.js 的片段，propose-from-discussion 與 propose-writes-all-cuts 兩題都用它，建立出來的檔案內容不變；propose-writes-all-cuts 的保留標記改由獨立的 graders/keeps-hold.md 檢查，keeps-both-links.md 只檢查兩個變更名稱。驗證：兩題的 scaffold.sh 在暫存資料夾執行後，src/board.js 與修改前逐位元組相同；兩個樣式對正確記錄、少一個名稱、少保留標記三種內容的判定正確；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAHGAHBB6KFS06W2N7VDZ59E -->
- [x] 9.2 工作流程文件補強：docs/workflow.md 與 docs/workflow.zh-TW.md 寫明先接著寫完上次沒寫完的刀、前置還沒轉出時照樣寫、一刀寫不成時其他刀照常寫完、改到同一條需求時先查其他進行中的變更、開工前核對補寫後會再核對一次、improve 的結論用同一套先等的標記；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAHGAHBBP24YJK727G36YA3E -->
- [x] 9.3 後續變更的殘留說法：speclink/changes/workflow-stage-chaining/design.md 的 D5 不再說各刀同時寫，改成各刀寫的順序由這個變更的規則決定。驗證：在 speclink/changes 底下未封存的變更搜尋「同時寫」，只剩這個變更自己的紀錄；`speclink validate workflow-stage-chaining` 通過 <!-- speclink-task:tsk_01MAHGAHBBMN2SYXJTVVK7PQ41 -->
- [x] 9.4 重新產生產物：刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock，先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔；v1.71.0 還沒 push，不再進版。驗證：`cargo test -p speclink-core --test it` 不帶更新開關全部通過，和 7.1 開工前相比 golden 的文字差異只落在 propose、discuss、improve、apply、apply-with-worktree 五個技能，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAHGAHBBXJGSMQRYDPAY381J -->
