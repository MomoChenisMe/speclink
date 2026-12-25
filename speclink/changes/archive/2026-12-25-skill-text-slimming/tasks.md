## 1. 評測與基準

- [x] 1.1 補五題評測：照 D5 先補評測題目，再取舊版基準，在 integrations/claude-code/skill-evals/evals 新增 discuss-document-triage、propose-asks-when-vague、apply-stops-when-blocked、review-refuses-unfinished-tasks、verify-midflight-no-ticket 五個資料夾，各含 prompt.md、case.yaml、scaffold.sh 與 graders，tags 標明對應的技能；scaffold 只依賴 PATH 上的 speclink 與 git。驗證：`node --test scripts/claude-code/skill-evals.test.mjs` 通過；每題以目前的執行檔在 claude-haiku-5-5 各跑 1 次，分數為 0 的查明是題目錯（修正）或技能錯（保留並寫進 description） <!-- speclink-task:tsk_01MAGSYVQHYJDYKFVSW6PBKM25 -->
  - 完成註記（2026-12-25）：五題以舊版執行檔在 claude-haiku-5-5 各跑 1 次，分數都是 1.00，合計約 0.08 美元，題目沒有因試跑而修改。
- [x] 1.2 舊版基準：確認前三刀都已封存，執行 `cargo build -p speclink-cli` 並把執行檔複製成 target/skill-evals/speclink-old，記下目前的 commit 作為清單檢查的 `--base`；在使用者核准的總額 15 美元之內，以 claude-opus-5-6 與 claude-haiku-5-5 各跑五個技能的全部題目，每題 1 次，一題一題分開跑、分開存；1.1 的試跑若沒有改題目，就直接當那五題在 claude-haiku-5-5 的基準。驗證：target/skill-evals 下兩個模型的舊版結果合起來都含這五個技能的全部題目且沒有因花費上限中斷；完成註記記下 commit、八份原稿的行數與字數 <!-- speclink-task:tsk_01MAGSYVQHHGGE665JQ7AF8JSG -->
  - 完成註記（2026-12-25）：清單檢查的 `--base` 是 6baff0b2（speclink 0.24.0，engine v1.74.0）。改寫前的行數／字數：discuss.md 494／7845、propose.md 500／5803、review.md 233／4439、verify.md 307／3890、station-shared.md 94／2334、apply.md 353／3842、apply-worktree-pre.md 205／1715、apply-worktree-post.md 154／1461。兩個模型的舊版結果各含全部 12 題，沒有因花費上限中斷。分數不是滿分的有三場：apply-with-worktree-isolates 兩個模型都是 0.67（評測沙箱不准寫 `.git/worktrees`，停在建立 worktree 那一步），verify-freezes-scope 在 claude-haiku-5-5 是 0.67（findings-then-options 三票都判不過，評審沒有留理由；回覆其實列出了三個選項）。新舊兩版全部 48 場合計 9.49 美元（含評審 0.18）。合併後的品質檢查改了 apply-stops-when-blocked 與 review-refuses-unfinished-tasks 兩題，用現在的題目與原稿重跑新舊兩版共 8 場，都是 1.00，花費 0.91 美元；總花費 10.40 美元。

## 2. 清單檢查

- [x] 2.1 檢查腳本：照 D1 逐段對照清單，由指令檢查有沒有漏與 D2 可刪的只有三種，其他一律保留，寫 speclink/changes/skill-text-slimming/inventory/check.mjs：切段落、自動判定 `kept`、執行四項檢查、印出統計。驗證：以刻意做壞的四份清單各跑一次——少一段、`merged` 引用不存在的句子、理由不在三種之內、`removed` 指向已不存在的段落——每次都 exit 1 並列出正確的段落編號；原稿沒有改動時 exit 0 且全部是 `kept` <!-- speclink-task:tsk_01MAGSYVQH5KV0FXARG5HJ5NDR -->

## 3. 逐一改寫

- [x] 3.1 審查與驗證：照 D4 一次一個技能，每個都要過評測與 D3 要動到規則時先問，精簡 crates/engine/speclink-core/assets/skills/review.md、crates/engine/speclink-core/assets/skills/verify.md 與 crates/engine/speclink-core/assets/skills/station-shared.md，清單寫進 inventory 資料夾。12 條 smell 的原文、嚴重度對照與兩站的停下選項逐字保留。驗證：檢查腳本 exit 0；`cargo test -p speclink-core --test it -- skill_authoring skill_verbization` 通過；review 與 verify 的題目在兩個模型上 `node scripts/claude-code/skill-evals.mjs compare` 沒有退步（每題先比 1 次；新分數較低的題目新舊各加跑 2 次，以 3 次的平均判定） <!-- speclink-task:tsk_01MAGSYVQHZM2H1MBZ7KDARR59 -->
  - 完成註記（2026-12-25）：review.md 少 71 字、verify.md 少 67 字（評測時是少 78 字，合併後的品質檢查還原了兩條報告格式），station-shared.md 沒有改動。四題在兩個模型的新分數都是 1.00，沒有退步；verify-freezes-scope 在 claude-haiku-5-5 從 0.67 變 1.00，只有 1 場，不當成進步。沒有題目需要加跑。
- [x] 3.2 提案：精簡 crates/engine/speclink-core/assets/skills/propose.md 並完成清單；`[M]` 標記位置的說明、綱要選擇規則與執行順序盤點逐條保留。驗證：同 3.1 的檢查與測試通過，propose 的題目照 3.1 的判定方式沒有退步 <!-- speclink-task:tsk_01MAGSYVQHR08Q273WYQ5EE747 -->
  - 完成註記（2026-12-25）：propose.md 少 85 字。三題在兩個模型的新舊分數都是 1.00。
- [x] 3.3 討論：精簡 crates/engine/speclink-core/assets/skills/discuss.md 並完成清單；三個記錄模板、四種分類、兩種問題的附證據規則逐條保留。驗證：同 3.1 的檢查與測試通過，discuss 的題目照 3.1 的判定方式沒有退步 <!-- speclink-task:tsk_01MAGSYVQH90EX276RWX6XSH26 -->
  - 完成註記（2026-12-25）：discuss.md 少 136 字。兩題在兩個模型的新舊分數都是 1.00。
- [x] 3.4 實作：精簡 crates/engine/speclink-core/assets/skills/apply.md、crates/engine/speclink-core/assets/skills/apply-worktree-pre.md 與 crates/engine/speclink-core/assets/skills/apply-worktree-post.md 並完成清單；提交訊息規則與 commit 技能仍逐字相同。驗證：同 3.1 的檢查與測試通過，apply 與 apply-with-worktree 的題目照 3.1 的判定方式沒有退步 <!-- speclink-task:tsk_01MAGSYVQH5QC9N9FJM4TJWFX1 -->
  - 完成註記（2026-12-25）：apply.md 少 37 字（評測時是少 43 字，合併後的品質檢查還原了一句）、apply-worktree-post.md 少 24 字，apply-worktree-pre.md 沒有改動。apply 的兩題在兩個模型的新舊分數都是 1.00。apply-with-worktree-isolates 新舊都是 0.67，沒有退步，但四場都因評測沙箱不准寫 `.git/worktrees` 而停在建立 worktree 那一步，所以 worktree 建好之後的段落沒有經過評測，只靠清單檢查。

## 4. 確認與升版

- [x] 4.1 刪除內容總確認：把五個技能清單中全部 `removed` 的段落列成一張表給使用者看（原文摘要、理由、保留在哪），等使用者回答；使用者指出不該刪的，還原並重跑檢查與該技能的題目。驗證：完成註記記下使用者的回答與還原的段落；檢查腳本 exit 0 <!-- speclink-task:tsk_01MAGSYVQHEQVXVP6BSGGD6395 -->
  - 完成註記（2026-12-25）：inventory/removed.md 列出全部 44 處刪除（原文、理由、保留在哪），使用者看過後回答「同意」，沒有要還原的段落。合併後的品質檢查還原了其中 3 處（verify.md 兩條報告格式、apply.md 一句），removed.md 現在列 41 處；原因與拿不準而保留的 23 處列在 inventory/unsure.md。檢查腳本 exit 0。
- [x] 4.2 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，把 crates/engine/speclink-core/tests/it/skill_authoring.rs 登記的強調字上限降到改寫後的實際次數，刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it` 不帶更新開關通過，golden 的差異只落在這次改寫的技能（station-shared.md 的內容也出現在哪些技能由差異確認）與版號行 <!-- speclink-task:tsk_01MAGSYVQHHBQ9EKDDSB30XX22 -->
  - 完成註記（2026-12-25）：ASSET_VERSION 從 v1.74.0 進到 v1.75.0。強調字上限只有 apply.md 8 → 7（改寫前的實際次數就是 7），其餘七份原稿的實際次數等於上限。重新產生的技能檔除了版號行，內文只有 speclink-discuss、speclink-propose、speclink-apply、speclink-apply-with-worktree、speclink-review、speclink-verify 六個有差異（.claude 與 .agents 相同）；station-shared.md 沒有改動，沒有帶動其他技能。`cargo test -p speclink-core --test it` 不帶更新開關 203 項全過。
- [x] 4.3 收尾驗證：重跑檢查腳本，並回報每個技能的字數變化與三種去向的數量，包含幾乎沒有變短的技能；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。驗證：檢查腳本 exit 0 的輸出貼進完成註記，node 測試通過 <!-- speclink-task:tsk_01MAGSYVQH947AW8W90ZJT4PET -->
  - 完成註記（2026-12-25）：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 646 項全過（合併後重跑），check.test.mjs 26 項全過。六個技能檔都只縮短不到 2%，沒有明顯變短的技能：原稿本來就少有重複，拿不準的又一律保留。檢查腳本 exit 0 的輸出：

    ```text
    原稿                          kept  merged removed   字數
    review.md                      127       6       8   4439 → 4368（-71）
    station-shared.md               63       0       0   2334 → 2334（0）
    verify.md                      186       5       7   3890 → 3823（-67）
    propose.md                     246       6      12   5803 → 5718（-85）
    discuss.md                     227       4      11   7845 → 7709（-136）
    apply.md                       189       1       2   3842 → 3805（-37）
    apply-worktree-pre.md           95       0       0   1715 → 1715（0）
    apply-worktree-post.md          68       0       1   1461 → 1437（-24）

    技能（共用的原稿會重複計入）
    review                         190       6       8   6773 → 6702（-71）
    verify                         249       5       7   6224 → 6157（-67）
    propose                        246       6      12   5803 → 5718（-85）
    discuss                        227       4      11   7845 → 7709（-136）
    apply                          189       1       2   3842 → 3805（-37）
    apply-with-worktree            352       1       3   7018 → 6957（-61）

    kept 以段落計，merged 與 removed 以清單列計。
    改寫（不是單純刪字）的 merged：0
    ```
