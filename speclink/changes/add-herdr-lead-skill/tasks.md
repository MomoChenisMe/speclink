## 1. 技能本文

- [ ] 1.1 技能檔的失敗測試：新增 scripts/herdr/lead-skill.test.mjs，檢查需求「對話變長後規則仍然有效」與需求「技能不含任何專案的專屬內容」，以及設計 D1 與 D2 固定的寫法：主檔不超過 17,500 個位元組；frontmatter 的名稱是 herdr-speclink-lead，說明裡沒有 herdr-speclink 的三個觸發句；六份訊息都存在而且都被主檔提到；可替換的字只有 lead、change、discussion、language 四種；全部檔案沒有中文，也沒有本專案的資料夾名稱（`apps/`、`crates/`、`packages/`、`scripts/`）或 `/Users/` 開頭的路徑；開 agent 的指令有 `--bg`、`--outlive-parent` 與兩個標籤，沒有 `--no-notify`；開 agent 與放行的指令裡沒有 `hc keys` 或 `--force`。驗證：`node --test scripts/herdr/lead-skill.test.mjs` 失敗 <!-- speclink-task:tsk_01MAPV1DG9DC6GMWS0GARD601Y -->
- [ ] 1.2 主檔：新增 integrations/herdr/skills/herdr-speclink-lead/SKILL.md，照設計 D2、D3、D4、D5 寫出需求「缺少使用條件時停下並說明」「範圍由啟動的那一句決定」「開工的順序」「主資料夾一次只給一個變更」「啟動就是授權統籌者代為決定流程」「放行前看實際的結果」「只在這幾種情況找使用者」「等待時不佔住對話」「開的 agent 認得出來，做完就關」「不推送也不安裝」「結束時列出成果與剩下的事」，條件與先後用清單和表格。驗證：`node --test scripts/herdr/lead-skill.test.mjs` 中主檔的檢查通過，再逐條對照規格，每一條需求在主檔都指得出對應的段落 <!-- speclink-task:tsk_01MAPV1DGADMS0G6EK13Z9SJ61 -->
- [ ] 1.3 給 agent 的訊息：新增 integrations/herdr/skills/herdr-speclink-lead/messages/ 的 rules.md、implement-worktree.md、implement-main.md、merge.md、close.md 與 propose.md，寫出需求「每個變更最多停兩次等放行」與需求「必修與建議都修完才蓋章」：做到哪裡才回報、衝突兩邊都留、`[M]` 怎麼實測與測不到時怎麼寫、品質關卡的提問事先回答好、長的回報寫成檔案只傳路徑、建置與測試開成終端機、不用選項視窗提問、不推送、不安裝、不再開別的 agent、只改自己變更需要的地方。驗證：`node --test scripts/herdr/lead-skill.test.mjs` 全部通過，再逐份對照設計 D3 的兩個放行點 <!-- speclink-task:tsk_01MAPV1DGAGJPJADW2K2W22ZM0 -->
- [ ] 1.4 指令逐一跑過：在拋棄式的 git 專案（兩個小變更、一場有兩刀的討論）裡，把主檔與訊息列出的每一個 `hc`、`speclink`、`git` 指令實際跑一次，開 agent 的那一條用真的 Claude Code、內容只要它回一句話；把主檔的實測版本寫成當時的 hc 與 Claude Code 版本，查完關掉自己開的終端機。驗證：每一個指令的 exit code 與輸出符合技能的描述，`hc ls --all` 沒有留下自己開的終端機 <!-- speclink-task:tsk_01MAPV1DGAXKXPYCXV6G0BRHEG -->

## 2. 安裝腳本

- [ ] 2.1 裝兩個技能的失敗測試：新增 scripts/herdr/install-skill.test.mjs，以暫存資料夾當 `CLAUDE_CONFIG_DIR` 執行 scripts/herdr/install-skill.mjs，為需求「安裝腳本裝好兩個技能」的三個情境寫測試：第一次安裝印出兩行「已安裝」而且別的技能沒有變、只有固定訊息不同時寫「已更新」並換成新的、再跑一次寫「已是最新」。驗證：`node --test scripts/herdr/install-skill.test.mjs` 失敗 <!-- speclink-task:tsk_01MAPV1DGACCC5Z7VJJD1XSMXT -->
- [ ] 2.2 裝兩個技能：照設計 D6 改 scripts/herdr/install-skill.mjs，兩個名稱各比對整個資料夾的檔案清單與內容，不同時換掉整個資料夾，開頭的註解寫明兩個技能各做什麼。驗證：`node --test scripts/herdr/install-skill.test.mjs` 通過 <!-- speclink-task:tsk_01MAPV1DGA4XJVQ1PBNHW4A0J4 -->

## 3. 說明與收尾

- [ ] 3.1 面板說明：integrations/herdr/README.md 與 integrations/herdr/README.en.md 的「讓 agent 自己派工」一節補上 `herdr-speclink-lead`：和 `herdr-speclink` 差在哪、啟動的那一句、每個變更會停哪兩次、哪些情況會找你、啟動等於核可手動任務由 agent 實測、用量比較大、一律不推送；「已知限制」寫明只給 Claude Code 用、Windows 與連到遠端的專案沒有實測。驗證：人工逐段比對，兩份內容對得上（自動的中英對照檢查不含這兩份） <!-- speclink-task:tsk_01MAPV1DGAP6GZ50DVPRY3D49J -->
- [ ] 3.2 銳角檢查與整體驗證：對換進訊息的四種字、傳給 shell 的長訊息（反引號、`$`、換行）、agent 的回報內容，以及腳本刪除資料夾的路徑（`CLAUDE_CONFIG_DIR` 是空字串或相對路徑時）套用 audit 清單，結論寫進 speclink/changes/add-herdr-lead-skill/design.md 的「銳角檢查的結論」。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPV1DGAFYG7VRGXHH6QG60N -->
- [ ] [M] 3.3 用這個技能統籌一次：安裝技能後，在一個至少有兩個變更、其中一個有手動任務的專案，輸入 `/goal 用 herdr-speclink-lead 技能，全部做到封存並提交`。驗證：兩個變更都封存並提交，中途只在規格列出的情況找你；統籌途中對它說一句話，它馬上回應；左欄或面板看得出每個 agent 在做哪個變更；做完後它開的 agent 都關了，遠端沒有新的提交 <!-- speclink-task:tsk_01MAPV1DGA7HN12MZD1DGS5456 -->
