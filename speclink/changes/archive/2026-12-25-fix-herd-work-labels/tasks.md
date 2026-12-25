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

- [x] 4.1 面板說明：integrations/herdr/README.md 與 integrations/herdr/README.en.md 的「追蹤直接打的指令」寫明哪些字算討論名稱、網址與題目只標技能、換工作時清掉 `speclink-herd.task`，以及更新 hook 要重新安裝面板。驗證：人工逐段比對，兩份內容對得上（自動的中英對照檢查不含這兩份） <!-- speclink-task:tsk_01MAPEH59FJ3YZEF3Y7XHNPM5R -->
- [x] 4.2 銳角檢查與整體驗證：對新增的外部輸入（訊息的第一段字、事件的 `cwd`、`speclink` 的輸出、`speclink-herd.task` 的值）套用 audit 清單，結論寫進 speclink/changes/fix-herd-work-labels/design.md 的「銳角檢查的結論」。驗證：`cargo test -p speclink-herd-core` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPEH59FP48H5YETN1AA5T7Y -->
- [x] [M] 4.3 在自己的電腦上確認：重新安裝 Herdr 面板與 Speclink Herd，看規則檔更新成第 2 版的通知，再試三種工作。驗證：以 `/speclink-discuss <網址>` 開討論後，左欄與右欄的標題都不是網址，討論建立後換成討論名稱；對 agent 說一件和 Speclink 無關的工作，左欄寫出它標的那一句；`/clear` 之後那一句不見。實測（2026-12-25，main fbb688d9）：沒有動使用者真正的規則檔、面板與 app（前後的檔案指紋相同），改在隔離環境裡做：自己打包另一個名稱與識別碼的 Speclink Herd、另開的家目錄、隔離的 hc 核心、拋棄式的專案，agent 是真的 Claude Code（Sonnet、低思考）。面板照 README「更新 mod」的指令複製到隔離的家目錄，`herdr-app check` 通過，agent 的 hook 用那一份；畫面由注入的程式按真的按鈕，左欄、終端機卡與右欄的標題每 0.1 到 0.2 秒記一次。(1) 通知：家目錄先放第 1 版的 CLAUDE.md 與 AGENTS.md，打開 app 後兩份都換成第 2 版，自己寫的規則不變，跳出「已更新 Herdr 用法」；「看差異」「還原」「換成新的」都正常，設定頁寫「已寫入第 2 版」。(2) 討論：`/speclink-discuss <網址>` 開了兩場，左欄先寫 Claude Code 或它自己取的標題，名稱想好就換成 `login-remember-me`、`checkout-promo-code`；標題從頭到尾沒有出現網址，右欄在記錄建立前寫「還沒有記錄」，建立後換成內容（第一場只看了右欄最後的畫面，第二場全程有記）。(3) 變更：請它讀 add-remember-me 的提案，它先標好變更，左欄與右欄都換成變更名稱。(4) 無關的工作：左欄寫出「修正登入頁錯字」；從變更直接換過去時寫出「在登入頁加一行註解」，變更的標籤清掉、右欄關上。(5) `/clear` 後那一句不見，回到 Claude Code。亮色與深色的截圖都看過。規則檔要讀得到才會標：第一次把測試專案放在系統暫存區，Claude Code 沒有讀規則檔，agent 就沒有標，換位置後才正常。沒有做的：長時間使用、用真的 Codex 與 Pi 開工、在 Herdr 的視窗裡看面板。使用者要自己重新安裝面板與 Speclink Herd，新的規則與 hook 才會生效。 <!-- speclink-task:tsk_01MAPEH59FN5H8NCYZA6JEQ450 -->

## 5. 品質關卡的修正

- [x] 5.1 名稱的寫法：先在 scripts/herdr/panel-model.test.mjs 為需求「只有像名稱的字才當成討論名稱」新增的對照列、需求「只有名稱的寫法才當成變更名稱」的兩個情境寫失敗測試，再照設計 D3 改 integrations/herdr/mods/speclink/model.js：變更與討論都只認小寫英數加單一連字號；討論的第一段字後面還有別的字時，要專案裡有這場討論；`--from-discussion=<名稱>` 也認得。驗證：`node --test scripts/herdr/panel-model.test.mjs` 通過 <!-- speclink-task:tsk_01MAPK1HJ31DANBZSXCS6TN638 -->
- [x] 5.2 從指令讀名稱的漏洞：先為需求「從指令讀出的名稱不含 shell 的符號」的情境「名稱後面接著引號裡的變數」「從中文名稱的討論建立變更」寫失敗測試，並加上變數、單引號與以反斜線換行的 `--from-discussion`，再改 integrations/herdr/mods/speclink/model.js 的 `commandLabels`：讀不出討論時只貼變更。驗證：`node --test scripts/herdr/panel-model.test.mjs` 通過 <!-- speclink-task:tsk_01MAPK1HJ3193TDCZFG9CY2YT5 -->
- [x] 5.3 重新打開的 agent 保留標籤：先在 scripts/herdr/panel-model.test.mjs 與 scripts/herdr/live-discussion.test.mjs 為需求「換工作時清掉上一件的標籤」的情境「重新打開剛關掉的 agent」「做過別的事之後換回以前的對話」與 `hc` 查不到的情形寫失敗測試，再照設計 D6 改 integrations/herdr/mods/speclink/model.js 與 integrations/herdr/mods/speclink/label-skill.mjs。驗證：`node --test scripts/herdr/*.test.mjs` 通過；用隔離的 hc 核心、自己打包的 Speclink Herd 與真的 Claude Code，關閉再重新打開一次，左欄仍是那一句 <!-- speclink-task:tsk_01MAPK1HJ3Z8XWAZZKY2K7VPY9 -->
- [x] 5.4 說明與測試的整理：integrations/herdr/README.md 與 integrations/herdr/README.en.md 寫明 5.1 到 5.3 的行為、`speclink-herd.task` 在什麼時候清掉，「開發」一節的測試指令改成涵蓋 scripts/herdr 的每個測試；scripts/herdr/live-discussion.test.mjs 去掉重複的假指令寫法，並改成從符號連結的路徑執行也會過。驗證：人工逐段比對兩份內容；從符號連結的路徑跑 `node --test scripts/herdr/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAPK1HJ328M66BZE9VH1E7MC -->
