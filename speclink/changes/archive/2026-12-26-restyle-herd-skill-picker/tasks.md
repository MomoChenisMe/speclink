## 1. 放到輸入框

- [x] 1.1 能不能放的失敗測試：在 apps/herd/src/__tests__/panelRules.test.ts 為設計 D1 與 D2 寫測試：主區的 agent 正在做的變更可以給它自己但不能再開一個、選了好幾個變更、資料夾不對、種類不同；在 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「把指令放到目前的 agent」的五個情境寫測試，並斷言放成功後焦點在終端機、放失敗時選好的內容還在。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF9ZXX8SSF7RVZS6HE0R6D -->
- [x] 1.2 放到輸入框：照設計 D1、D2、D3 改 apps/herd/src/components/SkillPicker.tsx、apps/herd/src/panelRules.ts、apps/herd/src/skillPicker.ts、apps/herd/src/App.tsx 與 apps/herd/src/i18n/messages.ts，用 `App.tsx` 現有的 `giveText`。驗證：`npm test -w apps/herd` 的 skillPicker、panelRules 與 sendSelection 測試通過 <!-- speclink-task:tsk_01MAPF9ZXX1HB6B8VFDCECNJZS -->
- [x] 1.3 拿掉現有 agent 的清單：在 apps/herd/src/__tests__/skillPicker.test.tsx 與 apps/herd/src/__tests__/mySkills.test.tsx 依需求「選擇交給哪個 agent」與需求「一次對好幾個變更執行」改寫「交給現有的」那幾項，再從 apps/herd/src/components/SkillPicker.tsx 移除清單、從 apps/herd/src/skillPicker.ts 移除只有它在用的送出方式與字串。驗證：`npm test -w apps/herd` 的 skillPicker、mySkills、startWork、workMenu 測試通過，下一步按鈕照舊直接送出 <!-- speclink-task:tsk_01MAPF9ZXX684C3F7WXWBX4H1W -->

## 2. 按鍵

- [x] 2.1 按鍵的失敗測試：在 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「跳窗的按鍵」的三個情境與設計 D4 的表寫測試，macOS 與其他平台各一次，包含輸入法選字、按住不放、按鈕停用、送出中按 Esc。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF9ZXX5B69QNRG56CNCZ0D -->
- [x] 2.2 按鍵：照設計 D4 改 apps/herd/src/components/SkillPicker.tsx 與 apps/herd/src/components/SkillList.tsx，按鍵文字用 `@speclink/ui` 的 `modKey` 與 `Kbd`。驗證：`npm test -w apps/herd` 的 skillPicker 與 mySkills 測試通過 <!-- speclink-task:tsk_01MAPF9ZXX2D30EM2FEPZ17NQP -->

## 3. 排法

- [x] 3.1 清單的失敗測試：在 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「依用途分組的 Speclink 技能」寫測試：指令名、選了之後的中文用途、能搭配的個數與 0 不寫、色點、「專案」組收成一行並在點選與方向鍵移到時展開。驗證：`npm test -w apps/herd` 的新測試失敗 <!-- speclink-task:tsk_01MAPF9ZXX1Q9Z8W5435WE6KHX -->
- [x] 3.2 左邊的清單：照設計 D5 改 apps/herd/src/components/SkillList.tsx、apps/herd/src/components/OptionList.tsx 與 apps/herd/src/components/MySkills.tsx；`OptionGroup` 沒有給 `tone` 時和現在相同。驗證：`npm test -w apps/herd` 的 skillPicker、mySkills、searchDialog 測試通過 <!-- speclink-task:tsk_01MAPF9ZXXXDZDZ7835M4DZKDQ -->
- [x] 3.3 上方、右邊與最下面：照設計 D5 改 apps/herd/src/components/SkillPicker.tsx，補充說明在每個技能都還能用。驗證：`npm test -w apps/herd` 的 skillPicker 測試通過，jest-axe 沒有錯誤 <!-- speclink-task:tsk_01MAPF9ZXXGQG82DAR8FY2DV9M -->

## 4. 收尾

- [x] 4.1 真的 agent 上各放一次：以隔離的核心開 Claude Code 與 Codex，各從跳窗放一個不會改檔案的技能到輸入區，再按 Enter，看有沒有被當成技能執行、標籤有沒有貼上，結論寫進 speclink/changes/restyle-herd-skill-picker/design.md 的「實測」一節。驗證：那一節寫出兩種的結果；有一種不認得時，照設計的 Risks 加上原因並補測試 <!-- speclink-task:tsk_01MAPF9ZXXPBSG9N4MV857AEYQ -->
- [x] 4.2 並排比對：以 1400×780 的視窗截圖，和設計稿的「技能」並排，亮色與深色各一次，把每一個還不同的地方與處理方式寫進同一份 design.md 的「並排比對」一節。驗證：那一節寫出尺寸、顏色、圖示、間距的結論 <!-- speclink-task:tsk_01MAPF9ZXXTP39NBXFFHRK2QZQ -->
- [x] 4.3 整體驗證：跳窗與共用它的清單一起通過。驗證：`npm test -w apps/herd`、`npm test -w packages/ui`、`npm test -w apps/desktop` 與 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 全部通過 <!-- speclink-task:tsk_01MAPF9ZXXKSJFN67SN22WP038 -->
- [x] [M] 4.4 在自己的電腦上放一次：安裝後進入一個正在工作的 agent，按 ⌘⇧N、選一個技能、按 Enter。驗證：指令出現在輸入區而且沒有送出，可以接著打字再按 Enter；從看板打開時按 ⌘Enter 會開新的 agent。實測（2026-12-26，main a4e451e8，由 agent 代測，使用者已核可）：打包成另一個名稱與識別碼的測試版，家目錄、設定與 hc 核心都另開，一個拋棄式的測試專案，1440×900 的視窗，真的 Claude Code，亮色與深色都截圖看過。(1) 放進輸入區：進入正在跑 `sleep 110` 的 `t1`，按 ⌘⇧N、選 `lookup`、按 Enter；跳窗關上，焦點在 `t1` 的終端機，輸入區是 `/speclink-lookup`，沒有送出，`t1` 還在做原本的事。(2) 接著打字：輸入「 匯出會先放進佇列嗎」接在指令後面，再按 Enter 才送出；`t1` 做完手上的事後把它當成技能執行。(3) 從看板打開：在 `add-export-queue` 卡片的「⋯」按「更多技能」，選 `analyze`、按 ⌘Enter；開了新的 `t2`，送出 `/speclink-analyze add-export-queue` 並做完，左欄標出變更，主區照規格停在看板，焦點回到「⋯」。沒有做到的：沒有安裝到 /Applications，也沒有在平常的工作裡用過；按鍵與點擊由載入測試版的程式送出系統事件，不是真的鍵盤與滑鼠；中文是逐字送出，沒有經過輸入法 <!-- speclink-task:tsk_01MAPF9ZXXDN68MS32GEV0YHSX -->

## 5. 品質關卡補上的

- [x] 5.1 終端機不收在別處按下的鍵的重複：在 apps/herd/src/__tests__/terminalKeys.test.ts 為需求「按鍵和在 Herdr 裡一致」的「按著的鍵移到終端機」「在終端機裡按住」、在 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「跳窗的按鍵」的「按住 Enter 不放」寫測試，再照設計 D4 改 apps/herd/src/terminal/keys.ts。驗證：`npm test -w apps/herd` 的 terminalKeys、skillPicker、sendSelection 測試通過 <!-- speclink-task:tsk_01MAQAA6YTWQTS7CVEN6WC8S2R -->
- [x] 5.2 它自己正在做的變更與不能開的種類：在 apps/herd/src/__tests__/panelRules.test.ts 與 apps/herd/src/__tests__/skillPicker.test.tsx 為需求「把指令放到目前的 agent」的「它沒有標記正在做的變更」、讀取中與讀不到技能，以及需求「選擇交給哪個 agent」的「選好的那一種不能開」與全部隱藏寫測試，在 apps/herd/src/__tests__/documentPages.test.tsx 為用同一套規則開新 agent 的手冊按鈕寫三種不能開的測試，再照設計 D1、D2 改 apps/herd/src/panelRules.ts、apps/herd/src/components/SkillPicker.tsx 與 apps/herd/src/components/WriteManual.tsx。驗證：`npm test -w apps/herd` 的 panelRules、skillPicker、mySkills、documentPages 測試通過 <!-- speclink-task:tsk_01MAQAA6YT9J39E3PCA7E4BDCT -->
