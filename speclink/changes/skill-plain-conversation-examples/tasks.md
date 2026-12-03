## 1. discuss 技能

- [x] 1.1 discuss 的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 寫出「對話範例依對話用語示範」與「白話時介面深度檢查只回報結論」的情境——假設清單範例三項齊全且不含檔案路徑與函式呼叫的寫法、範例後有 technical 的補充句、Evidence 的定義含 plain 與 technical 兩種講法、精確位置寫進記錄的規定、提問與追問範例不含路徑與函式名、介面深度檢查寫明 plain 時只講結論、三個記錄模板逐字不變。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗 <!-- speclink-task:tsk_01M8X2TQ7NVCVV9H04CGV1Q114 -->
- [x] 1.2 改寫 discuss 的範例：照 D1 範例以白話為主，技術用語用一句話補充、D2 依據的定義改成「發現」，位置寫進記錄、D3 介面深度檢查照做，白話時對話只講結論，修改 crates/engine/speclink-core/assets/skills/discuss.md；不新增全大寫強調字，記錄模板不動。驗證：`cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01M8X2TQ7NQT5WADQ2T2EQ15KX -->

## 2. propose 與 ingest 技能

- [x] 2.1 摘要的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 寫出 propose 的「收尾摘要回報變更內容」與 ingest 的「收尾摘要回報本次更新的內容」的情境——摘要步驟含新增四項、每項的資料來源與沒有內容時的說法、no-spec-change 與「這次更新沒有改到行為」的說法、結尾照舊不呼叫 apply。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗 <!-- speclink-task:tsk_01M8X2TQ7NSA5EJ9X5Q01Z2W2D -->
- [x] 2.2 改寫兩個摘要步驟：照 D4 propose 與 ingest 的摘要多四項，資料取自已寫入的文件，修改 crates/engine/speclink-core/assets/skills/propose.md 與 crates/engine/speclink-core/assets/skills/ingest.md 的收尾步驟；其他步驟逐字不變。驗證：`cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01M8X2TQ7NY0JZ0QAZS290CREZ -->

## 3. archive 技能

- [x] 3.1 archive 的失敗測試：在 crates/engine/speclink-core/tests/it/skill_authoring.rs 寫出「收尾摘要列出成為正式規格的行為」與「詢問的選項附後果與建議」的情境——三個成功範本各含正式規格的行為一項、失敗範本不含、沒有規格差異與略過同步的說法、四處詢問每個選項有後果且恰一個建議排第一、文字詢問同樣帶後果。驗證：`cargo test -p speclink-core --test it skill_authoring` 新測試失敗 <!-- speclink-task:tsk_01M8X2TQ7N1X4RTN5M4RRK57Y1 -->
- [x] 3.2 改寫 archive 的摘要與選項：照 D5 archive 的摘要多一項，資料取自封存前讀過的規格差異、D6 archive 的選項附後果，建議保守的那一個，修改 crates/engine/speclink-core/assets/skills/archive.md；選項的數量與之後的步驟不變，原稿不出現直接讀規格目錄的指示。驗證：`cargo test -p speclink-core --test it skill_authoring` 與 `cargo test -p speclink-core --test it skill_verbization` 通過 <!-- speclink-task:tsk_01M8X2TQ7NY5GDGC2Q7BCHJDQY -->

## 4. 資產進版、文件與實測

- [x] 4.1 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再重生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 通過，golden 的差異只落在 discuss、propose、ingest、archive 四個技能 <!-- speclink-task:tsk_01M8X2TQ7N5MXM13GC8TDVK5E0 -->
- [x] 4.2 流程說明與入門文件：docs/workflow.md 與 docs/workflow.zh-TW.md 的 discuss、propose、ingest、archive 四節寫明——discuss 的假設在白話時怎麼呈現、三個收尾摘要各回報哪些項目、archive 的選項會附後果與建議；docs/getting-started.md 與 docs/getting-started.zh-TW.md 中第一次跑 propose 與 archive 的段落同步補上摘要會報的內容。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（中英對照、連結檢查、詞彙守門） <!-- speclink-task:tsk_01M8X2TQ7N58VG8DQYQZ4XYMFE -->
- [ ] [M] 4.3 四個技能實測：在一個示範專案（conversation 未設定）依序跑 /speclink-discuss、/speclink-propose、/speclink-ingest、/speclink-archive，確認——discuss 的假設清單三項齊全且沒有檔案路徑、討論記錄裡有精確位置；propose 與 ingest 的摘要有新增的四項；archive 的摘要列出成為正式規格的行為、選項有後果與建議。驗證：使用者親自看對話並回報結果 <!-- speclink-task:tsk_01M8X2TQ7N4KBB0YVBS9MTS2KY -->
