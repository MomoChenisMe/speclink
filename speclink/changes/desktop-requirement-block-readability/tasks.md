## 1. 斷句與分類的純函式

- [x] 1.1 斷句的失敗測試：在 packages/ui/src/__tests__/specSections.test.ts 寫出「需求區塊的逐句排列與關鍵字顯示」的斷句與標籤案例——Example「一段切成三列」「斷句的邊界」五列全部、清單一項一列、表格與程式碼區塊成為無標籤的一列、標籤看該列的第一個關鍵字、行內程式碼裡的關鍵字不算、引號不成對時整段一列、含不含中日文字元的判定。驗證：`npm test -w packages/ui` 新測試失敗 <!-- speclink-task:tsk_01M8X37BN3FAEXVVQKDX168WZP -->
- [x] 1.2 斷句函式：照 D2 斷句在純函式裡做，先切區塊再切句、D3 標籤由該列第一個關鍵字決定，在 packages/ui/src/specSections.ts 實作輸出「種類、markdown、段落序號」的函式與中日文判定函式；不碰 DOM。驗證：`npm test -w packages/ui` 通過；另寫一個只在測試跑的檢查，把 speclink/specs 底下每一條需求的需求文餵給函式，確認沒有例外、沒有空的列 <!-- speclink-task:tsk_01M8X37BN3C1TFCK79KRP977ER -->

## 2. 需求區塊

- [x] 2.1 元件的失敗測試：在 packages/ui/src/__tests__/specDetailPage.test.tsx 與 packages/ui/src/__tests__/deltaSpecView.test.tsx 寫出——需求文一句一列並帶標籤（zh-TW 與 en 的標籤文字）；Example「四種組合」的句中關鍵字顯示與 title；程式碼區塊裡的關鍵字不替換；小標「情境 · N」與每個 Scenario 一列且預設收起、點擊展開成兩欄、Enter 與空白鍵切換並標示展開狀態、切換文件後回到收起；規格差異沒有「還有 N 個 scenario」鈕、保留左色條與三段收合；Purpose、REMOVED 區段與沒有需求標題的規格不套用。同批更新「桌面 app 呈現 change 與 spec 的清單與內容」與「規格分頁 delta 區段以色標呈現」既有測試裡對需求文與 Scenario 畫法的斷言。驗證：`npm test -w packages/ui` 新測試失敗 <!-- speclink-task:tsk_01M8X37BN3KK5H487SRMHEXKWE -->
- [x] 2.2 共用的排列：照 D1 一個共用的需求區塊承擔兩個頁面、D6 Scenario 一列一個、預設收起、D7 沿用的共用元件，改 packages/ui/src/components/RequirementBlock.tsx，兩條畫法共用需求文與 Scenario 的實作（packages/ui/src/components/SpecDetailPage.tsx 已經經由同一個需求區塊畫需求段，不用改）。驗證：`npm test -w packages/ui` 中排列與 Scenario 的測試通過 <!-- speclink-task:tsk_01M8X37BN3MDV8594WJJSVMGZW -->
- [x] 2.3 句中關鍵字的顯示：照 D4 句中關鍵字依介面語言與該列文字替換，讓 packages/ui/src/components/Markdown.tsx 標關鍵字的外掛可以把關鍵字換成指定的詞並收掉前後各一個半形空白、以 title 帶原關鍵字；由需求區塊依介面語言與該列文字決定要不要替換。驗證：`npm test -w packages/ui` 全部通過 <!-- speclink-task:tsk_01M8X37BN3TM0AFX6MKP5F25QA -->
- [x] 2.4 樣式與介面文字：照 D5 標籤與關鍵字只用中性色，在需求區塊加三種標籤的樣式（亮色與暗色都用主題的中性色），apps/desktop/src/index.css 補上替換後粗體詞的樣式，packages/ui/src/i18n.tsx 的 zh-TW 與 en 各加三個標籤與情境小標的文字。驗證：`npm test -w packages/ui` 與 `npm test -w apps/desktop` 通過；測試斷言標籤的樣式類別不含紅色與琥珀色的語意色 <!-- speclink-task:tsk_01M8X37BN3E8ZMXH16EGDZSFH9 -->

## 3. Desktop 整合

- [x] 3.1 整合測試：在 apps/desktop/src/__tests__/App.test.tsx 更新規格詳情頁與變更詳情頁規格文件的斷言——「搜尋需求」輸入 shall 命中標題含 SHALL 的需求、輸入「必須」不命中；替換後規格檔案內容不變；遠端專案的規格詳情頁呈現與本機相同。驗證：`npm test -w apps/desktop` 通過 <!-- speclink-task:tsk_01M8X37BN3YMKSF9FNJQBFSAP6 -->

## 4. 截圖與實測

- [x] 4.1 重拍截圖：照 D8 重拍規格詳情頁的截圖，以含這個變更的 Desktop 重拍 docs/assets/screenshots/zh-TW/desktop-spec.png 與 docs/assets/screenshots/en/desktop-spec.png（示範專案、視窗大小與既有的那兩張相同），清除圖檔的中繼資料並以文字辨識掃過使用者名稱與路徑；確認 README.md、README.zh-TW.md、docs/getting-started.md、docs/getting-started.zh-TW.md 的圖說仍然符合畫面，不符合就改圖說。驗證：兩張圖顯示新的需求區塊且隱私檢查無命中；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01M8X37BN3NK5K08N9GKCS7SN5 -->
- [ ] [M] 4.2 畫面實測：在安裝版 Desktop 開一份需求很密的規格，確認一句一列、三種標籤、句中「必須」「不可」與滑鼠停留顯示原關鍵字；切到英文介面確認標籤與原文顯示；切暗色主題確認只有中性色；展開與收起情境；到一個變更的規格文件確認排法相同。驗證：使用者親自看畫面並回報結果 <!-- speclink-task:tsk_01M8X37BN3R798TKYHGEDH6JFK -->
