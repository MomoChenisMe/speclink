## 1. 評測題目與改動前的基準

- [ ] 1.1 多刀評測題：在 integrations/claude-code/skill-evals/evals/propose-writes-all-cuts 新增一題，scaffold.sh 建立一份規劃三刀、以 --hold 寫好結論的討論（cut 1 與 cut 2 互不相關，cut 3 標著 `**Waits for**`），prompt.md 只下 /speclink-propose --from-discussion 而不指名哪一刀，graders 檢查前兩刀的任務清單都存在、沒有建立 cut 3、`promoted_to` 有兩個名稱且記錄仍有保留標記。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，並在暫存資料夾執行 scaffold.sh 後以 speclink plan 看到三刀都列為尚未轉出 <!-- speclink-task:tsk_01MAH0PMD4GE8CY4AQG8N56V98 -->

## 2. propose 一次寫完各刀

- [ ] 2.1 轉出流程的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「一次寫完結論規劃的各刀」「收尾列出先等的刀」「主對話逐一建立各刀的變更」與修改後的「從討論轉出最後一刀時帶 --last」新增測試，對 claude 與 codex 兩種渲染、規格在與不在這個 checkout 兩種情況斷言——三種指定方式各寫哪幾刀、不詢問要寫幾刀、開工順序不是停下的理由、已建立但沒寫完的刀接著寫、建立依序執行且說明原因、還有刀沒轉出時不帶 `--last`。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD47CDKJZZ79XRKAE76 -->
- [ ] 2.2 片段與注入：照 D1 多刀的流程寫成獨立片段、D2 先等的標記由討論寫、提案只照著做、D3 建立變更集中在主對話逐一執行，新增 crates/engine/speclink-core/assets/skills/propose-cuts.md，由 crates/engine/speclink-core/src/workspace/skills.rs 以 `{{PROPOSE_CUTS}}` 注入，並修改 crates/engine/speclink-core/assets/skills/propose.md 的討論確認、最後一刀判定與收尾；沒有分刀的流程與「不自動開始實作」不變，propose.md 不超過 500 行，片段的強調字上限登記在 skill_authoring.rs。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 2.1 的測試通過，`cargo test -p speclink-core --test it render_golden` 中既有的名稱對照測試通過 <!-- speclink-task:tsk_01MAH0PMD47AF36TJTK5MR510S -->
- [ ] 2.3 同時寫的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「互不相關的刀由子代理同時寫」「子代理只寫自己那個變更的文件」「收回各刀後核對並統一收尾」「改到同一條需求時以前置變更的內文為底」新增測試，斷言三項條件、最多 4 個、只有一刀時主對話自己寫、不能派子代理時依序寫、說明含的四項與不得做的三項、收回後核對的四項、失敗時保留其他變更、執行順序只呈現一次、前置變更三種操作各自的寫法。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是片段沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD5J01MK7SA7N466Q3B -->
- [ ] 2.4 同時寫的規則：照 D4 以前置關係與設計依賴決定哪幾刀同時寫、D5 子代理的說明與界線、D6 收回後由主對話核對、D7 同一條需求以前置變更的內文為底，補完 crates/engine/speclink-core/assets/skills/propose-cuts.md，並讓 crates/engine/speclink-core/assets/skills/propose.md 寫規格的步驟指向同一條需求的寫法。驗證：`cargo test -p speclink-core --test it skill_authoring` 與 `cargo test -p speclink-core --test it skill_verbization` 通過 <!-- speclink-task:tsk_01MAH0PMD50HPYJ0J39CZ256NZ -->

## 3. discuss 標出先等的刀

- [ ] 3.1 標記的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「先等的刀在結論寫明等什麼」新增測試，斷言技能寫明 `**Waits for**` 的寫法與位置、四種要標與三種不標的情況、呈現結論時列出先等的刀、條件成立後以指名接續而不重新下結論，且全文沒有「once A lands」。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAH0PMD5HR2CPE8QHYTP6WNY -->
- [ ] 3.2 結論的寫法：修改 crates/engine/speclink-core/assets/skills/discuss.md 的結論寫法說明、結論範本與「Staged cuts」段，讓先等的標記只用在內容寫不出來的刀，並寫明沒有標記的刀會由 propose 一次寫完；--hold 與 --last 的規定不變，檔案不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 3.1 的測試通過，`cargo test -p speclink-core --test it render_golden` 中既有的分期轉出測試通過 <!-- speclink-task:tsk_01MAH0PMD5DPJAN8ZS1JPF6S2H -->

## 4. apply 開工前核對

- [ ] 4.1 核對的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「apply 開工前核對 delta 規格與正式規格」新增測試，對 apply 與 apply-with-worktree 的渲染斷言——核對在文件品質檢查之後、第一個任務之前，先跑 speclink validate 再看 `@trace` 的 `updated`，七種情況各自的行為，沒有過期時不輸出，補寫走既有的寫回方式且不動正式規格。驗證：`cargo test -p speclink-core --test it skill_verbization` 新測試失敗，失敗原因是技能沒有這一步 <!-- speclink-task:tsk_01MAH0PMD5KDS27JRYACN9PH1B -->
- [ ] 4.2 核對步驟：照 D8 apply 開工前核對放在品質檢查之後，在 crates/engine/speclink-core/assets/skills/apply.md 加上這一步，變更的 `created` 沿用步驟 2 留下的資料；既有步驟的文字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 全部通過 <!-- speclink-task:tsk_01MAH0PMD52YW7NR5ZA3XNE92B -->

## 5. 同類位置與文件

- [ ] 5.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs、integrations 與 README.md 搜尋 `once A lands`、`--from-discussion`、`promoted_to`、`one change`、`一次轉出`、`依序立案`，逐一標明一併修正或不修的理由；ingest、improve 與 herdr-speclink 技能裡提到轉出的句子都要列到。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAH0PMD5HPKXPKK0SQ2RJKBP -->
- [ ] 5.2 工作流程文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 discuss、propose、apply 三節與「討論結論怎麼走」寫明一次寫完各刀、先等的標記怎麼寫與怎麼接續、互不相關的刀同時寫、apply 開工前的核對；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAH0PMD5M8C784Y7ABQYM4B3 -->

## 6. 資產進版與評測

- [ ] 6.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 propose、discuss、apply、apply-with-worktree 四個技能與版號行，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAH0PMD5M9F4YNNXP54SVGVK -->
- [ ] 6.2 新舊版評測與時間比對：以改動前與改動後的執行檔各跑 `node scripts/claude-code/skill-evals.mjs run`，題目為 propose-writes-all-cuts、propose-from-discussion、discuss-no-record-before-reply、apply-leaves-manual-task，模型為 claude-opus-5-6、每題 3 次；另以不允許派子代理的暫存副本跑 propose-writes-all-cuts 3 次，比較同時寫與依序寫的時間；開跑前先向使用者確認 `--max-cost-usd` 的金額。驗證：`node scripts/claude-code/skill-evals.mjs compare` 對四題回報沒有退步，完成註記記下分數、花費與兩種寫法的時間，同時寫沒有比較快時交給使用者決定要不要保留；最後 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAH0PMD5JSRTH85WRVES088A -->
