## 1. 名稱的來源

- [x] 1.1 名稱來源的失敗測試：在 apps/herd/core/src/rows/tests.rs 把需求「名稱優先取變更或討論」的來源表補上四列（變更與那一句同時有、只有那一句、只有空白、一般終端機帶著那一句），並斷言只有那一句時名稱的種類是一般文字。驗證：`cargo test -p speclink-herd-core rows::` 的新測試失敗 <!-- speclink-task:tsk_01MAPEH59F9TRF4457F7JEKWDM -->
- [x] 1.2 名稱多一個來源：照設計 D1，apps/herd/core/src/rows.rs 在變更與討論之後、回報的標題之前採用標籤 `speclink-herd.task`，一般終端機不看它。驗證：`cargo test -p speclink-herd-core rows::` 通過 <!-- speclink-task:tsk_01MAPEH59F64XX4KAQMKC1ZXB5 -->
- [x] 1.3 交出工作與重新打開的失敗測試：在 apps/herd/core/src/work/tests.rs 為需求「自動貼上工作的標籤」的情境「交給做過別的工作的 agent」、在 apps/herd/core/src/reopen/tests.rs 為需求「重新打開的 agent 帶回那一句話」的兩個情境寫測試，並斷言從終端機卡選「不標記」時不清掉那一句。驗證：`cargo test -p speclink-herd-core` 的新測試失敗 <!-- speclink-task:tsk_01MAPEH59FW8ZV413QBM7HW2QW -->
- [x] 1.4 交出工作時清掉、重新打開時帶回：照設計 D5，apps/herd/core/src/work.rs 交出工作的標籤多一個空的 `speclink-herd.task`，apps/herd/core/src/reopen.rs 帶回的標籤多這一個。驗證：`cargo test -p speclink-herd-core` 通過 <!-- speclink-task:tsk_01MAPEH59F1FWB6M0C5AMNGEXW -->

## 2. 規則第 2 版

- [x] 2.1 規則內容的失敗測試：在 apps/herd/core/src/guide/tests.rs 把需求「內容教 agent 怎麼在 Herdr 裡工作」固定的句子換成設計 D2 的三種寫法（每一種都清掉另外兩種）、「收到工作後，先標記」「討論的名稱一想好就標」與開別的 agent 時帶 `speclink-herd.task`，拿掉「不確定是哪一個就先不標」，並保留 20 行以內的上限。驗證：`cargo test -p speclink-herd-core guide::` 的這個測試失敗 <!-- speclink-task:tsk_01MAPEH59FMPPP2YREX45C9ETP -->
- [x] 2.2 規則第 2 版：照設計 D2 改寫 apps/herd/core/assets/herdr-guide.zh-TW.md，apps/herd/core/src/guide.rs 的版本改成 2，並更新 apps/herd/core/src/guide/tests.rs 記的版本與雜湊。驗證：`cargo test -p speclink-herd-core guide::` 通過，其中從第 1 版自動更新到這一版的既有測試不必修改 <!-- speclink-task:tsk_01MAPEH59FQ7Y7EVDT054NCX3G -->

## 3. hook

- [x] 3.1 hook 判斷名稱的失敗測試：在 scripts/herdr/panel-model.test.mjs 為需求「只有像名稱的字才當成討論名稱」的對照表每一列、需求「換工作時清掉上一件的標籤」的三個情境寫測試，查討論的函式用假的；既有的「slug 可以有中文」改成給得出這場討論時才算。驗證：`node --test scripts/herdr/panel-model.test.mjs` 的新測試失敗 <!-- speclink-task:tsk_01MAPEH59FJAKA2WQ5NPWWWC28 -->
- [x] 3.2 hook 判斷名稱：照設計 D3 與 D4 改 integrations/herdr/mods/speclink/model.js 的 `promptLabels` 與 `hookLabels`，`skillLabels` 不變，面板開新終端機的標籤因此不變。驗證：`node --test scripts/herdr/panel-model.test.mjs` 通過 <!-- speclink-task:tsk_01MAPEH59FXDPE180A7F4NF1DS -->
- [x] 3.3 查討論的失敗測試：在 scripts/herdr/live-discussion.test.mjs 以放在暫存資料夾、排在 PATH 最前面的假 `speclink` 測 `hasDiscussion`：有這場討論、沒有、超過 2 秒、輸出不是 JSON、找不到 `speclink`，後四種都是沒有。驗證：`node --test scripts/herdr/live-discussion.test.mjs` 失敗 <!-- speclink-task:tsk_01MAPEH59FEZXK8XXD0A94KYQZ -->
- [x] 3.4 查討論：照設計 D3 新增 integrations/herdr/mods/speclink/live-discussion.mjs，integrations/herdr/mods/speclink/label-skill.mjs 與 integrations/herdr/mods/speclink/pi-labels.ts 都用它，資料夾取事件的 `cwd`。驗證：`node --test scripts/herdr/live-discussion.test.mjs` 通過；以假的 `hc` 把 `{"hook_event_name":"UserPromptSubmit","prompt":"/speclink-discuss https://example.com/plan"}` 送進 label-skill.mjs，收到的標籤沒有網址，而且沒有任何輸出 <!-- speclink-task:tsk_01MAPEH59F5DDWMXR9GZ7NTXRH -->
- [x] 3.5 排查同類位置：搜尋 `speclink.discussion` 與 `speclink.change` 在 apps/herd、integrations/herdr 與 crates/adapters/speclink-cli 裡被寫入的每一處，逐一寫進 speclink/changes/fix-herd-work-labels/design.md 的「同類位置」一節：值從哪裡來、會不會貼到不像名稱的字、要不要一併修。驗證：那一節列出每一個命中的檔案與結論 <!-- speclink-task:tsk_01MAPEH59FXMGXV6DPPH2C9AHY -->
- [x] 3.6 從指令讀名稱（3.5 查到的同類錯誤）：為需求「從指令讀出的名稱不含 shell 的符號」的兩個情境在 scripts/herdr/panel-model.test.mjs 寫失敗測試，再改 integrations/herdr/mods/speclink/model.js 的名稱比對：後面要接空白、引號或 shell 的符號，讀不出完整的名稱就不貼。驗證：`node --test scripts/herdr/panel-model.test.mjs` 通過 <!-- speclink-task:tsk_01MAPHHCK9Z9QV3MHTMNZQ5HGG -->

## 4. 說明與收尾

- [x] 4.1 面板說明：integrations/herdr/README.md 與 integrations/herdr/README.en.md 的「追蹤直接打的指令」寫明哪些字算討論名稱、網址與題目只標技能、換工作時清掉 `speclink-herd.task`，以及更新 hook 要重新安裝面板。驗證：兩份內容對得上，`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 的中英對照檢查通過 <!-- speclink-task:tsk_01MAPEH59FJ3YZEF3Y7XHNPM5R -->
- [x] 4.2 銳角檢查與整體驗證：對新增的外部輸入（訊息的第一段字、事件的 `cwd`、`speclink` 的輸出、`speclink-herd.task` 的值）套用 audit 清單，結論寫進 speclink/changes/fix-herd-work-labels/design.md 的「銳角檢查的結論」。驗證：`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPEH59FP48H5YETN1AA5T7Y -->
- [ ] [M] 4.3 在自己的電腦上確認：重新安裝 Herdr 面板與 Speclink Herd，看規則檔更新成第 2 版的通知，再試三種工作。驗證：以 `/speclink-discuss <網址>` 開討論後，左欄與右欄的標題都不是網址，討論建立後換成討論名稱；對 agent 說一件和 Speclink 無關的工作，左欄寫出它標的那一句；`/clear` 之後那一句不見 <!-- speclink-task:tsk_01MAPEH59FN5H8NCYZA6JEQ450 -->
