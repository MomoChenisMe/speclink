## 1. 收尾一次做完

- [ ] 1.1 收尾選項的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「收尾一次做完蓋章、封存與提交」與「commit 確認閘門所見即所簽」新增測試，對規格在與不在這個 checkout 兩種情況、claude 與 codex 兩種渲染斷言——quality 技能寫明五種組合各提供哪些選項、詢問前先跑三項封存前檢查並輸出完整清單與訊息、實際檔案不同時重新確認、任一步失敗就停且不復原、不推送；commit 技能寫明由 quality 轉交的確認不再詢問、內容不同時重新確認、直接執行時流程不變；並斷言 quality 引用的提交技能步驟標題都存在。驗證：`cargo test -p speclink-core --test it skill_verbization` 新測試失敗，失敗原因是兩份技能沒有這些規定 <!-- speclink-task:tsk_01MAGSB8VJC522Q6578Y38XH81 -->
- [ ] 1.2 quality 的收尾選項：照 D1 收尾選項沿用提交技能的先封存子流程、D2 停頓前先算出封存後的清單、D3 封存前檢查有提示就不提供合併選項，修改 crates/engine/speclink-core/assets/skills/quality.md 的停頓選項、收尾步驟、封存建議、收尾檢查清單與下一步建議，並讓「兩站時序的編排行為」的收尾敘述與之一致；「只蓋章」的行為與 CI 附註的文字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 中 quality 的新斷言通過，`cargo test -p speclink-core --test it render_golden` 中既有的 quality 停頓測試通過 <!-- speclink-task:tsk_01MAGSB8VJE6HB49QB1Y9ZE0EG -->
- [ ] 1.3 commit 接受轉交的確認：修改 crates/engine/speclink-core/assets/skills/commit.md 的使用者確認步驟、先封存子流程的再次確認與收尾檢查清單，讓 quality 轉交且內容相同時不再詢問；直接執行提交技能時的選項與步驟逐字不變。驗證：`cargo test -p speclink-core --test it skill_verbization` 與 `cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAGSB8VJZHKEAVJVX6NQQRSR -->

## 2. 討論到提案的接續

- [ ] 2.1 接續的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「結論後交棒單推 propose 入口」「提案寫完後問一次要不要提交文件」「出口交棒由技能結尾承載」新增測試，對 claude 與 codex 兩種渲染斷言——discuss 技能寫明全部定案的條件、兩個選項、有未決問題時不提供；propose 技能寫明文件提交只問一次、沒寫完的變更不列入且先列清單與訊息、不推送、不回報落地；規格不在這個 checkout 的渲染不含文件提交的詢問；quality 與 discuss 以外的流程鏈技能沒有接續選項。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAGSB8VJWRTPBTXMWVHESM3S -->
- [ ] 2.2 discuss 的開提案選項：照 D4 討論的開提案選項以全部定案為條件、D5 開提案選項沿用 propose 的多刀流程與 D7 交棒規則只放寬使用者選過的接續，修改 crates/engine/speclink-core/assets/skills/discuss.md 的結論後交棒、收尾檢查清單與下一步建議；中途轉出、分期轉出與「不寫應用程式碼」的規定逐字不變，檔案不超過 500 行。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 discuss 的新斷言通過 <!-- speclink-task:tsk_01MAGSB8VJHP5CQRH7X4Q82QHW -->
- [ ] 2.3 propose 的文件提交詢問：照 D6 文件提交只問一次，在 crates/engine/speclink-core/assets/skills/propose.md 的收尾加上詢問，主旨規則由 crates/engine/speclink-core/src/workspace/skills.rs 既有的共用文字注入，用規格在 checkout 的條件區塊控制。驗證：`cargo test -p speclink-core --test it skill_authoring` 全部通過 <!-- speclink-task:tsk_01MAGSB8VJCHJWH33W9K47AZ80 -->

## 3. 同類位置與文件

- [ ] 3.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs 與 integrations 搜尋 `Archive — a recommendation`、`never invokes any`、`Only on the user's say-so`、`Archive first, then commit together`、`from-discussion`、`由使用者執行`，逐一標明修正或不修的理由；已知不修的是 archive 技能的收尾提醒與 worktree-merge 的交棒句。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAGSB8VJJTSNG4P0QWVTDGDE -->
- [ ] 3.2 工作流程文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 quality、commit、discuss、propose 四節寫明新的收尾選項與它不提供的情況、討論全部定案後可以直接開提案，以及提案寫完後只問一次要不要提交文件；都寫明不會自動推送；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGSB8VJGA19SVH25WQN480N -->

## 4. 資產進版與評測

- [ ] 4.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 quality、commit、discuss、propose 四個技能與版號行，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAGSB8VJ4M48ZP2WEW166QP1 -->
- [ ] 4.2 新舊版評測比對：以改動前與改動後的執行檔各跑 `node scripts/claude-code/skill-evals.mjs run`，題目為 commit-gate-shows-plan、quality-pauses-after-round、discuss-no-record-before-reply、propose-from-discussion，模型為 claude-opus-5-6、每題 3 次；開跑前先向使用者確認 `--max-cost-usd` 的金額。驗證：`node scripts/claude-code/skill-evals.mjs compare` 對四題回報沒有退步，完成註記記下分數；最後 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGSB8VJ0X0Q0RFMRVZJ5SMQ -->
