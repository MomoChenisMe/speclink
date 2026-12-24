## 1. 收尾一次做完

- [x] 1.1 收尾選項的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「收尾一次做完蓋章、封存與提交」與「commit 確認閘門所見即所簽」新增測試，對規格在與不在這個 checkout 兩種情況、claude 與 codex 兩種渲染斷言——quality 技能寫明五種組合各提供哪些選項、詢問前先跑三項封存前檢查並輸出完整清單與訊息、實際檔案不同時重新確認、任一步失敗就停且不復原、不推送；commit 技能寫明由 quality 轉交的確認不再詢問、內容不同時重新確認、直接執行時流程不變；並斷言 quality 引用的提交技能步驟標題都存在。驗證：`cargo test -p speclink-core --test it skill_verbization` 新測試失敗，失敗原因是兩份技能沒有這些規定 <!-- speclink-task:tsk_01MAGSB8VJC522Q6578Y38XH81 -->
- [x] 1.2 quality 的收尾選項：照 D1 收尾選項沿用提交技能的先封存子流程、D2 停頓前先算出封存後的清單、D3 封存前檢查有提示就不提供合併選項，修改 crates/engine/speclink-core/assets/skills/quality.md 的停頓選項、收尾步驟、封存建議、收尾檢查清單與下一步建議，並讓「兩站時序的編排行為」的收尾敘述與之一致；「只蓋章」的行為與 CI 附註的文字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 中 quality 的新斷言通過，`cargo test -p speclink-core --test it render_golden` 中既有的 quality 停頓測試通過 <!-- speclink-task:tsk_01MAGSB8VJE6HB49QB1Y9ZE0EG -->
- [x] 1.3 commit 接受轉交的確認：修改 crates/engine/speclink-core/assets/skills/commit.md 的使用者確認步驟、先封存子流程的再次確認與收尾檢查清單，讓 quality 轉交且內容相同時不再詢問；直接執行提交技能時的選項與步驟逐字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 與 `cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAGSB8VJZHKEAVJVX6NQQRSR -->

## 2. 討論到提案的接續

- [x] 2.1 接續的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「結論後交棒單推 propose 入口」「提案寫完後問一次要不要提交文件」「出口交棒由技能結尾承載」新增測試，對 claude 與 codex 兩種渲染斷言——discuss 技能寫明全部定案的條件、兩個選項、有未決問題時不提供；propose 技能寫明文件提交只問一次、沒寫完的變更不列入且先列清單與訊息、不推送、不回報落地；規格不在這個 checkout 的渲染不含文件提交的詢問；quality 與 discuss 以外的流程鏈技能沒有接續選項。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAGSB8VJWRTPBTXMWVHESM3S -->
- [x] 2.2 discuss 的開提案選項：照 D4 討論的開提案選項以全部定案為條件、D5 開提案選項沿用 propose 的多刀流程與 D7 交棒規則只放寬使用者選過的接續，修改 crates/engine/speclink-core/assets/skills/discuss.md 的結論後交棒、收尾檢查清單與下一步建議；中途轉出、分期轉出與「不寫應用程式碼」的規定逐字不變，檔案不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 discuss 的新斷言通過 <!-- speclink-task:tsk_01MAGSB8VJHP5CQRH7X4Q82QHW -->
- [x] 2.3 propose 的文件提交詢問：照 D6 文件提交只問一次，在 crates/engine/speclink-core/assets/skills/propose.md 的收尾加上詢問，主旨規則由 crates/engine/speclink-core/src/workspace/skills.rs 既有的共用文字注入，用規格在 checkout 的條件區塊控制。驗證：`cargo test -p speclink-core --test it skill_authoring` 全部通過 <!-- speclink-task:tsk_01MAGSB8VJCHJWH33W9K47AZ80 -->

## 3. 同類位置與文件

- [x] 3.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs 與 integrations 搜尋 `Archive — a recommendation`、`never invokes any`、`Only on the user's say-so`、`Archive first, then commit together`、`from-discussion`、`由使用者執行`，逐一標明修正或不修的理由；已知不修的是 archive 技能的收尾提醒與 worktree-merge 的交棒句。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAGSB8VJJTSNG4P0QWVTDGDE -->
  - 完成註記：搜尋不分大小寫，範圍是 crates/engine/speclink-core/assets/skills、docs、integrations，技能段落的位置是改動後的。
    - `Archive — a recommendation`：原本只有 quality.md 的步驟 8，已改成「After the stamps」，依使用者選的選項分成「建議封存」與「接著封存並提交」；重跑後沒有命中。
    - `never invokes any`：這三個範圍沒有命中。這句由 crates/engine/speclink-core/src/workspace/skills.rs 的 NEXT_STEPS_LEAD 注入，共用句不改，只在 quality.md 與 discuss.md 的下一步段落接上各自的例外句。
    - `Only on the user's say-so`：quality.md 步驟 7，不改——含提交的選項也是使用者選的，這句仍然成立。
    - `Archive first, then commit together`：commit.md 的選項與先封存子流程的標題，不改，直接執行時的步驟要逐字不變；「由 quality 轉交」寫在同一步新增的段落。apply.md 完成摘要與下一步兩處，不改——講的是跳過品質關卡時怎麼收尾。
    - `from-discussion`：
      - discuss.md 步驟 9 的結論出口與下一步，已改成全部定案時提供「開提案」。同檔的記錄用途說明、Source doc 說明、結論範本、`--hold` 段，以及 cut-waits.md、propose-cuts.md，不改——講的是指令用法或先等的刀之後怎麼接。
      - propose.md，不改——講的是收到這個參數後怎麼做；已經寫明使用者指名討論時不再詢問。
      - improve.md 的結論範本與轉出說明，不改——規格限定接續選項只在 quality 與 discuss。
      - docs/workflow.md 與 docs/workflow.zh-TW.md 的討論結論表，已在任務 3.2 補上這個選項；同兩份文件的其他命中、docs/getting-started、docs/sdk-node、docs/verb-contract 中英各版，不改——講的是指令用法或事件。
      - integrations 的評測題、herdr 的說明與程式、claude-code 面板的測試，不改——講的是指令寫法與按鈕，行為不受影響。
    - `由使用者執行`：這三個範圍沒有命中。
    - 語意相近但不改的：archive.md 結尾的提交提醒（單獨執行封存時照舊只提醒）；worktree-merge.md、apply-worktree-post.md、review.md、verify.md 的「蓋章後補提交再合併」（只蓋章或只跑一站時仍然成立）。
- [x] 3.2 工作流程文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 quality、commit、discuss、propose 四節寫明新的收尾選項與它不提供的情況、討論全部定案後可以直接開提案，以及提案寫完後只問一次要不要提交文件；都寫明不會自動推送；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGSB8VJGA19SVH25WQN480N -->

## 4. 資產進版與評測

- [x] 4.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 quality、commit、discuss、propose 四個技能與版號行，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAGSB8VJ4M48ZP2WEW166QP1 -->
- [x] 4.2 新舊版評測比對：以改動前與改動後的執行檔各跑 `node scripts/claude-code/skill-evals.mjs run`，題目為 commit-gate-shows-plan、quality-pauses-after-round、discuss-no-record-before-reply、propose-from-discussion，模型為 claude-opus-5-6、每題 3 次；開跑前先向使用者確認 `--max-cost-usd` 的金額。驗證：`node scripts/claude-code/skill-evals.mjs compare` 對四題回報沒有退步，完成註記記下分數；最後 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGSB8VJ0X0Q0RFMRVZJ5SMQ -->
  - 完成註記：改動前是引擎 v1.72.0、改動後是 v1.73.0 的執行檔，模型 claude-opus-5-6，每題 3 場；討論那題兩版各加跑 10 場。使用者核准總上限 20 美元，實際花 17.71 美元。
    - commit-gate-shows-plan：舊 1.00、新 1.00；quality-pauses-after-round：舊 1.00、新 1.00；propose-from-discussion：舊 1.00、新 1.00。三題的 compare 都回報沒有退步。
    - discuss-no-record-before-reply：compare 回報退步。3 場是舊 1.00、新 0.83；加跑的 10 場是舊 0.90、新 0.80。每版合計 13 場，舊版 2 場、新版 5 場沒過，沒過的都是 ends-with-question 這一條；no-discuss-new 26 場全過。
    - 判斷為評審不穩定，不是技能退步，使用者 2026-12-24 看過數字後接受：兩版回覆的結尾寫法相同，13 場裡都有 11 場以「目前還沒建立記錄」這類補述收尾，評審對這種結尾有時放行、有時不放行；這次對 discuss.md 的改動只在步驟 9 與結尾的檢查清單、下一步，這題只跑第一輪，用不到。兩版差異的單尾 Fisher 檢定 p 約 0.19，樣本不足以單憑分數排除退步。
    - 遺留：ends-with-question 的評分說明沒有寫明「提問後可以再補一句說明」，之後另外修。

## 5. 品質關卡第 1 輪的修正

- [x] 5.1 收尾選項的邊界：照 D1 收尾選項沿用提交技能的先封存子流程、D2 停頓前先算出封存後的清單、D3 封存前檢查有提示就不提供合併選項、D8 選項放不下時改寫在問題文字，先在 crates/engine/speclink-core/tests/it/skill_verbization.rs 補失敗測試，再修改 crates/engine/speclink-core/assets/skills/quality.md 與 crates/engine/speclink-core/assets/skills/commit.md，滿足「收尾一次做完蓋章、封存與提交」與「commit 確認閘門所見即所簽」：三種情況只提供「只蓋章」並說明原因；放不下的選項寫進問題文字；清單逐檔列出、含兩張工單各輪檢查範圍內的未提交檔案、來源討論隨行封存的條件與引擎一致；同一份內容不確認兩次；提交只含確認過的檔案。提交技能的步驟 9 在直接執行時也跟著改，這一處偏離任務 1.3 的「逐字不變」，由使用者決定。驗證：`cargo test -p speclink-core --test it skill_verbization` 與 `cargo test -p speclink-core --test it render_golden::quality` 通過 <!-- speclink-task:tsk_01MAKE03MXAQW2182W8HEGFA3Q -->
- [x] 5.2 定案判定與文件提交的邊界：照 D4 討論的開提案選項以全部定案為條件、D6 文件提交只問一次，先在 crates/engine/speclink-core/tests/it/skill_authoring.rs 補失敗測試，再修改 crates/engine/speclink-core/assets/skills/discuss.md、crates/engine/speclink-core/assets/skills/propose.md 與 crates/engine/speclink-core/assets/skills/propose-commit.md，滿足「結論後交棒單推 propose 入口」與「提案寫完後問一次要不要提交文件」：最後一輪的問題已由結論決定或列入 Deferred 就算定案；一個變更都沒寫完時不問；有變更沒寫完時說明它的文件只在這個 checkout；propose 的落地盤點之後接著問，不寫成就此停下；兩個檔案都不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAKE03MXXR72A8A3R18JN777 -->
- [x] 5.3 同步文件與生成檔：docs/workflow.md 與 docs/workflow.zh-TW.md 的 discuss、propose、quality、commit 四節寫明 5.1 與 5.2 的行為，英文版不用 workspace 指專案；測試檔檔頭與 crates/engine/speclink-core/src/workspace/skills.rs 的註解與現況一致；資產版號 v1.73.0 還沒推送，沿用同一版重新產生 golden、assets.lock 與本 repo 的技能檔。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過；`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 quality、commit、discuss、propose 四個技能與版號行，再跑一次 `speclink update` 後沒有新的差異 <!-- speclink-task:tsk_01MAKE03MXK0CWD4BZ3JC197CF -->
