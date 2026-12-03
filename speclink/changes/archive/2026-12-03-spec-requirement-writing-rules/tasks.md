## 1. specs 指示與範本

- [x] 1.1 指示的失敗測試：在 crates/engine/speclink-core/src/workspace/schema.rs 的測試寫出「specs 指示說明需求的四條寫法」的情境——specs instruction 含四條寫法各一行、適用範圍與精確的名稱照樣寫兩句、既有的格式規定與 Purpose 段都還在；規格範本的佔位文字是新的那一句且不含舊的 requirement text；schema fork 的輸出與正典逐位元組相同；no-spec-change 不受影響。驗證：`cargo test -p speclink-core schema::` 新測試失敗 <!-- speclink-task:tsk_01M8X2ZP9P4RZ41TVQHTYN3HY7 -->
- [x] 1.2 寫入四條寫法：照 D1 寫法放在 specs 指示，不放在技能內文、D3 MODIFIED 只管這次動到的文字、D5 範本的佔位文字提示結構，修改 crates/engine/speclink-core/assets/schema/spec-driven/fork.schema.yaml 的 specs instruction 與 crates/engine/speclink-core/assets/schema/spec-driven/specs.template.md。驗證：`cargo test -p speclink-core schema::` 與 `cargo test -p speclink-core instructions::` 通過；`speclink instructions specs --change <任一 spec-driven 變更> --json` 的 `instruction`（字串）含 Writing rules 一段、`template`（字串）含新的佔位文字 <!-- speclink-task:tsk_01M8X2ZP9PSWYD3FZ6XNHXFB18 -->
- [x] 1.3 不成為格式守門：照 D2 指引不做成格式守門，在 crates/adapters/speclink-cli/tests/it 加一項整合測試——把五個行為與一段修訂歷史寫成同一個長句的需求（格式合法）以 new artifact spec 寫入後 exit code 為 0、validate 通過、analyze --json 的 findings 沒有提到長度、句數、清單、表格或歷史；另確認 instructions specs 對不存在的變更照舊非零。驗證：`cargo test -p speclink-cli --test it` 中新加的測試通過，既有的 validate 與 analyze 測試不變 <!-- speclink-task:tsk_01M8X2ZP9PNFEBV82897QC1DAT -->

## 2. baseline 技能

- [x] 2.1 baseline 的失敗測試：在 crates/engine/speclink-core/tests/it/render_golden.rs 既有的 baseline 測試區寫出「基準盤點的需求照規格的寫法撰寫」的情境——撰寫規則含三條寫法、寫明精確的名稱照樣寫與需求內文不寫修訂歷史、既有的規則都還在、驗證步驟沒有新增針對寫法的檢查。驗證：`cargo test -p speclink-core --test it render_golden` 新測試失敗 <!-- speclink-task:tsk_01M8X2ZP9P6ZPJRQNGVDDQBPG0 -->
- [x] 2.2 baseline 的撰寫規則：照 D6 baseline 技能加前三條，修改 crates/engine/speclink-core/assets/skills/baseline.md 的規則清單；不新增全大寫強調字，其餘內容逐字不變。驗證：`cargo test -p speclink-core --test it render_golden` 與 `cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01M8X2ZP9PR7JYNAFRBHV6NVHR -->

## 3. 資產進版、本 repo 規則與文件

- [x] 3.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再重生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 通過，golden 的差異只落在 specs 指示、規格範本與 baseline 技能 <!-- speclink-task:tsk_01M8X2ZP9P7K3V5CPS8QJEMT09 -->
- [x] 3.2 本 repo 的規格規則：照 D4 歷史的去處是設計文件與 BEFORE 註記，把 speclink/config.yaml 的 rules.specs 第九條改成設計文件所列的新文字；先以 speclink workflow-config rules specs 的 --dry-run 確認差異只有那一行，再寫入。驗證：`speclink workflow-config show --json` 的 rules.specs 仍是九條，第九條是新文字，其餘八條逐字不變 <!-- speclink-task:tsk_01M8X2ZP9P10H7D1614MTBS05H -->
- [x] 3.3 流程說明：docs/workflow.md 與 docs/workflow.zh-TW.md 的 propose 一節加一段「規格怎麼寫」，列出四條寫法、只管新寫與修改的需求、不是檢查項、已 fork 的自訂產出流程要自己加這一段、遠端專案要先升級伺服器；baseline 一節補一句它照同樣的寫法。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（中英對照、連結檢查、詞彙守門） <!-- speclink-task:tsk_01M8X2ZP9PTNWQREKJS84S213Y -->
