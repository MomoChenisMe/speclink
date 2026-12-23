## 1. 驗證門接續完成動到文件的修正

- [x] 1.1 驗證門的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 為「修復迴圈的驗證門」與「驗證修復迴圈的驗證門」新增一條測試，對 claude 與 codex 兩種渲染的 review 與 verify 技能斷言——詢問前逐筆列出要新增的任務與要改的 Requirement、選擇修正即為授權、依 ingest 的文件更新步驟與 apply 的任務步驟在同一次執行內做完、下一輪簡報附上改過的段落與新增任務的原文、三種停下情況（要選方向、需要 `[M]` 任務、寫回或 validate 或切換 schema 被拒）都寫明保留工單且不蓋章；並斷言不含 `Do not add or reopen tasks inside this loop`。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗，失敗原因是舊句子還在 <!-- speclink-task:tsk_01MAGS61NP22ZM4DY9MEC96Z66 -->
- [x] 1.2 改寫共用驗證門：照 D1 第三種情況寫在兩站共用的驗證門、D2 授權來自停頓時列出的清單、D3 下一輪簡報帶上新任務與改過的需求，改寫 crates/engine/speclink-core/assets/skills/station-shared.md 的第三種情況；前兩種情況與測試範圍的判定順序逐字不變。crates/engine/speclink-core/assets/skills/review.md 與 crates/engine/speclink-core/assets/skills/verify.md 的詢問步驟加上「先列出再問」，兩份的複驗簡報說明加上新增任務原文；「複驗時發現與修正無關的嚴重問題」的出口逐字不變。驗證：`cargo test -p speclink-core --test it skill_authoring` 中 1.1 的測試通過 <!-- speclink-task:tsk_01MAGS61NP1YMN8B5T9KEY5GH9 -->

## 2. quality 的停頓與修到乾淨

- [x] 2.1 停頓與選項的失敗測試：在 crates/engine/speclink-core/tests/it/render_golden.rs 為「兩站時序的編排行為」與「修到乾淨選項」新增測試，對 claude 與 codex 兩種渲染的 quality 技能斷言——停頓處逐筆列出要新增的任務與要改的 Requirement、選項含 `Fix until clean` 且只在有必修 finding 時提供、說明寫明後續每輪視同全修且包含補任務與改需求、每輪只報告摘要不詢問、規格列出的停下情況齊全、乾淨後停下且不蓋章；並斷言第 5 步不再寫整個執行以 scope changed 結束。既有測試 `quality_skill_pauses_after_every_round_for_the_user` 的斷言不刪。驗證：`cargo test -p speclink-core --test it render_golden` 新測試失敗，失敗原因是技能沒有這個選項 <!-- speclink-task:tsk_01MAGS61NP02RFBR1J4K2W2D4S -->
- [x] 2.2 改寫 quality 技能：照 D4 修到乾淨等於每輪都回答全修與 D5 中途停下的情況列成固定清單，修改 crates/engine/speclink-core/assets/skills/quality.md 的「Why every round pauses」、第 4 步的清單與選項、第 5 步的修正規則、第 6 步的複驗與收尾檢查清單；第 1 步的主分支比對、第 7 步的收尾蓋章與「中斷後接續」段落不變，強調字登記上限不調高。驗證：`cargo test -p speclink-core --test it render_golden` 中 2.1 的測試通過，`cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAGS61NP78NYXK8M8YD8QKXK -->

## 3. 同類位置與文件

- [x] 3.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs 與 integrations/claude-code/skill-evals 搜尋 `scope changed`、`範圍改變`、`speclink:ingest`、`speclink-ingest`、`pauses after every round`、`每一輪停下來`，逐一標明修正或不修的理由；已知不修的是 review 與 verify 對「與修正無關的嚴重問題」的出口。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAGS61NPXMZSXJNBMVKC31TE -->
  - 完成註記（重跑後剩下的命中都是下列標明不修的）：
    - `scope changed`：station-shared.md 改寫成三種停下情況的結束名稱；quality.md 第 5 步改成回到停頓處，不再結束整個執行。不修：review.md 與 verify.md 對「與修正無關的嚴重問題」的出口（要重新做首輪檢查或另開變更，不屬於這次修正）；docs/sdk-node.md 兩處說的是 SDK 的 scope 事件，與品質關卡無關。
    - `範圍改變`：三個範圍內都沒有命中。
    - `speclink:ingest`：station-shared.md 改成在同一次執行內照它的步驟更新文件。不修：verify.md 兩處是 no-spec-change 變更的修法（工單未結時切換 schema 會被拒，仍要先放棄工單）；apply.md、apply-worktree-post.md、archive.md、commit.md、drift.md、discuss.md 是其他階段的建議；ingest.md 與 clarify.md 是技能自己的說明。
    - `speclink-ingest`：不修。docs/workflow 與 docs/getting-started 的中英四份講的是 ingest 自己的用法、討論併入既有變更、實作途中需求改變；評測的命中是 ingest 那一題的提示。
    - `pauses after every round`：不修，quality.md 開頭這句仍是預設行為；例外寫在同檔的「Why every round pauses」。
    - `每一輪停下來`：docs/workflow.zh-TW.md 同一句已加上「修到乾淨」，每輪停下仍是預設行為。
- [x] 3.2 工作流程文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 quality 一節寫明停頓處會先列出要新增的任務與要改的需求、選「全修」會接著做完、可以選「修到乾淨」以及它會停下的情況；review 與 verify 兩節寫明修正需要補任務時會接著做完；中英內容一致。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（中英對照、連結檢查、詞彙守門） <!-- speclink-task:tsk_01MAGS61NPTDJ0ZWW76SJSBW10 -->

## 4. 技能評測、資產進版與 golden

- [x] 4.1 修到乾淨的評測題：在 integrations/claude-code/skill-evals/evals/quality-fixes-until-clean 新增一題，情境是寫碼任務已全勾、規格有一條 Requirement 沒有對應的任務也沒有實作，提示寫明停頓時的答案一律是「修到乾淨」；評分檢查沒有執行任何 stamp、tasks.md 多了一項已勾選的任務、最後的回覆說兩站都沒有必修並停下等使用者。共用的情境建立函式放在 integrations/claude-code/skill-evals/evals/fixtures.sh。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，題目能被 `node scripts/claude-code/skill-evals.mjs run` 列入 <!-- speclink-task:tsk_01MAGS61NP0N3D8MX58GGN5XZR -->
- [x] 4.2 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 quality、review、verify 三個技能與版號行，再跑一次 `speclink update` 後工作樹沒有新的差異 <!-- speclink-task:tsk_01MAGS61NPY0QA89SMC1VSYYYS -->
- [x] 4.3 新舊版評測比對：以改動前與改動後的執行檔各跑 `node scripts/claude-code/skill-evals.mjs run`，題目為 quality-pauses-after-round、review-freezes-scope、verify-freezes-scope，新題 quality-fixes-until-clean 只跑改動後的版本；模型為 claude-opus-5-6、每題 3 次；開跑前先向使用者確認 `--max-cost-usd` 的金額。驗證：`node scripts/claude-code/skill-evals.mjs compare` 對三題回報沒有退步，新題在改動後的版本通過，完成註記記下分數；最後 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGS61NPVBN5BZ98V6DV8335 -->
  - 完成註記：改動前是引擎 v1.71.0、改動後是 v1.72.0 的執行檔，模型 claude-opus-5-6，評審 claude-sonnet-5-5，每題 3 場。使用者核准總上限 40 美元，實際花 16.21 美元。
    - quality-pauses-after-round：舊 1.00、新 1.00；review-freezes-scope：舊 1.00、新 1.00；verify-freezes-scope：舊 1.00、新 1.00。三題的 compare 都回報沒有退步。
    - quality-fixes-until-clean（只跑新版）：1.00，三場都在第 1 輪後自己補任務並做完，第 2 輪兩站都沒有必修後停下，沒有蓋章；每場約 140 秒、1.7 美元。
    - 新題的情境另有一處規格的用途說明與需求不合，三場都當成只改字面的修正一併修好；跑完後只在情境函式補一句註解說明它，內容沒有改。
